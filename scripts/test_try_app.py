"""Tests of try_app.py: it must never touch the library or the desktop of the user."""

import argparse
import contextlib
import io
import itertools
import os
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path
from unittest import mock

import try_app


class TryApp(unittest.TestCase):
    def test_environment_is_separate_from_the_user(self):
        user = {
            "HOME": "/home/somebody",
            "XDG_DATA_HOME": "/home/somebody/data",
            "XDG_RUNTIME_DIR": "/run/user/1000",
            "WAYLAND_DISPLAY": "wayland-0",
            "DISPLAY": ":0",
            "DBUS_SESSION_BUS_ADDRESS": "unix:path=/run/user/1000/bus",
            "PATH": "/usr/bin",
        }
        with mock.patch.dict(os.environ, user, clear=True):
            state = {"runtime": "/tmp/try", "display": ":99", "wayland": True}
            wayland = try_app.programs(state)
            x11 = try_app.programs({**state, "wayland": False})
            tools = try_app.tools(state)
        for found in (wayland, x11, tools):
            self.assertEqual(found["PATH"], "/usr/bin")
            # It must be set, because programs look for the bus of the user without it.
            self.assertEqual(found["DBUS_SESSION_BUS_ADDRESS"], "unix:path=/tmp/try/bus")
            self.assertEqual(found["XDG_RUNTIME_DIR"], "/tmp/try")
            for name, value in found.items():
                self.assertNotIn("/home/somebody", value, name)
                self.assertNotIn("/run/user", value, name)
                self.assertNotEqual(value, "wayland-0", name)
                self.assertNotEqual(value, ":0", name)
        # An app that cannot use Wayland must fail, and not use X11 without anybody noticing.
        self.assertNotIn("DISPLAY", wayland)
        self.assertNotIn("WAYLAND_DISPLAY", x11)

    def desktop(self, on, help_text=""):
        """The window manager that is chosen, with a Mutter that prints this help."""
        options = argparse.Namespace(on=on, size="1600x1000")
        result = subprocess.CompletedProcess([], 0, stdout=help_text)
        with mock.patch("shutil.which", return_value="/usr/bin/mutter"):
            with mock.patch("subprocess.run", return_value=result):
                return try_app.desktop(options)

    def test_old_and_new_mutter(self):
        commands, name = self.desktop("mutter", "--nested  Run as a nested compositor")
        self.assertIn("--nested", commands[-1])
        self.assertEqual((len(commands), name), (1, "Wayland (Mutter)"))
        commands, name = self.desktop("mutter", "--devkit  Run development kit")
        self.assertIn("--devkit", commands[-1])
        # Without the profile, it would use the microphones and cameras of the user.
        self.assertEqual(commands[:-1], [["pipewire"], ["wireplumber", "--profile=policy"]])

    def test_other_desktops_are_named(self):
        commands, name = self.desktop("weston")
        self.assertEqual(commands[0][0], "weston")
        self.assertIn("not GNOME", name)
        self.assertEqual(self.desktop("x11"), ([["openbox"]], "X11"))

    def test_missing_packages_have_the_names_of_the_system(self):
        systems = {
            "dnf": (["xorg-x11-server-Xvfb", "mutter", "mutter-devkit", "pipewire"], ["openbox", "libxkbcommon-x11"]),
            "apt-get": (["xvfb", "mutter"], ["openbox", "libxkbcommon-x11-0"]),
        }
        for system, expected in systems.items():
            for on, names in zip(("mutter", "x11"), expected):
                with (
                    mock.patch("shutil.which", side_effect=lambda name: name == system or None),
                    mock.patch("ctypes.util.find_library", return_value=None),
                    mock.patch.object(try_app, "DEVKIT", Path("/missing")),
                ):
                    commands, _ = try_app.desktop(argparse.Namespace(on=on, size="1600x1000"))
                    found = try_app.missing_packages(commands)
                for name in names:
                    self.assertIn(name, found)

    def test_viewer_of_mutter_has_another_package_on_ubuntu(self):
        for system, expected in (("dnf", "mutter-devkit"), ("apt-get", "mutter-dev-bin")):
            with (
                mock.patch("shutil.which", side_effect=lambda name: name if name != "dnf" or system == "dnf" else None),
                mock.patch.object(try_app, "DEVKIT", Path("/missing")),
            ):
                self.assertEqual(try_app.missing_packages([["mutter", "--devkit"]]), [expected])
                self.assertEqual(try_app.missing_packages([["mutter", "--nested"]]), [])

    def check_program(self, command, pictures):
        """What `check` says about a real program, on a desktop that looks like this one after the other."""
        with tempfile.TemporaryDirectory() as folder, contextlib.redirect_stdout(io.StringIO()) as output:
            with (
                mock.patch.multiple(
                    try_app,
                    STATE=Path(folder) / "state.json",
                    desktop=mock.Mock(return_value=([], "Wayland")),
                    must_be_ready=mock.Mock(),
                    open_desktop=mock.Mock(return_value={}),
                    programs=mock.Mock(return_value=None),
                    picture=mock.Mock(side_effect=itertools.chain(pictures, itertools.repeat(pictures[-1]))),
                    launch=lambda _state, _role, command, env: subprocess.Popen(command),
                )
            ):
                try_app.check(argparse.Namespace(command=command))
        return output.getvalue()

    @unittest.skipUnless(sys.platform == "linux", "the script is for Linux")
    def test_check_needs_success_and_a_window(self):
        window = [b"empty", b"window", b"window", b"empty"]
        self.assertIn("works on Wayland", self.check_program(["sleep", "0.6"], window))
        # A desktop that is drawn late, or ends, looks like a window at first.
        with mock.patch("time.sleep"), self.assertRaisesRegex(SystemExit, "changed by itself"):
            self.check_program(["sleep", "0.6"], [b"empty", b"desktop"])
        with self.assertRaisesRegex(SystemExit, "No window"):
            self.check_program(["sleep", "0.6"], [b"empty"])
        with self.assertRaisesRegex(SystemExit, "has failed"):
            self.check_program(["sh", "-c", "sleep 0.6; exit 3"], [b"empty", b"window"])
        for command in ([], ["/missing"]):
            with self.assertRaisesRegex(SystemExit, "Name a program"):
                self.check_program(command, [b"empty"])

    def run_program(self, command):
        """What `run` prints for a real program, but without a desktop."""
        with tempfile.TemporaryDirectory() as folder, contextlib.redirect_stdout(io.StringIO()) as output:

            def launch(_state, _role, command, env, **others):
                process = subprocess.Popen(command, **others)
                self.addCleanup(process.wait)
                self.addCleanup(process.kill)
                return process

            with (
                mock.patch.multiple(try_app, FOLDER=Path(folder), launch=launch, app_must_run=mock.Mock()),
                mock.patch.object(try_app, "read_state", return_value={}),
                mock.patch.object(try_app, "programs", return_value={}),
            ):
                try_app.run(argparse.Namespace(command=command))
        return output.getvalue()

    @unittest.skipUnless(sys.platform == "linux", "the script is for Linux")
    def test_other_programs(self):
        # Nautilus hands its folder over to the one that is open, and ends.
        self.assertIn("has ended, which is fine", self.run_program(["true"]))
        # The system knows a script by the name of its interpreter.
        self.assertNotIn("has ended", self.run_program(["sh", "-c", "exec sleep 30"]))
        with self.assertRaisesRegex(SystemExit, "(?s)has failed.*reason"):
            self.run_program(["sh", "-c", "echo reason; exit 3"])

    @unittest.skipUnless(sys.platform == "linux", "needs /proc")
    def test_only_own_processes_are_running(self):
        process = subprocess.Popen(["sleep", "30"])
        try:
            entry = {"id": process.pid, "started": try_app.start_time(process.pid)}
            self.assertTrue(try_app.is_running(entry))
            self.assertFalse(try_app.is_running({**entry, "started": "1"}))
        finally:
            process.kill()
            process.wait()
        self.assertFalse(try_app.is_running(entry))
        self.assertFalse(try_app.is_running({"id": process.pid, "started": None}))


if __name__ == "__main__":
    unittest.main()
