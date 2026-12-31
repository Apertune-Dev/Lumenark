"""Tests of try_app.py: it must never touch the library or the desktop of the user."""

import argparse
import os
import subprocess
import sys
import unittest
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

    def desktop(self, on, help_text):
        """The window manager that is chosen, with a Mutter that prints this help, or without one."""
        options = argparse.Namespace(on=on, size="1600x1000")
        result = subprocess.CompletedProcess([], 0, stdout=help_text)
        with mock.patch("shutil.which", return_value=help_text and "/usr/bin/mutter"):
            with mock.patch("subprocess.run", return_value=result):
                return try_app.desktop(options)

    def test_newer_mutter_is_replaced_and_named(self):
        command, name = self.desktop(None, "--nested  Run as a nested compositor")
        self.assertEqual((command[0], name), ("mutter", "Wayland (Mutter)"))
        command, name = self.desktop(None, "--headless  Run as a headless display server")
        self.assertEqual(command[0], "weston")
        self.assertIn("not GNOME", name)

    def test_chosen_desktop(self):
        self.assertEqual(self.desktop(None, None)[0][0], "mutter")  # Names what to install
        for on, program in (("mutter", "mutter"), ("weston", "weston"), ("x11", "openbox")):
            self.assertEqual(self.desktop(on, "--nested")[0][0], program)

    @unittest.skipUnless(sys.platform == "linux", "needs /proc")
    def test_only_own_processes_are_running(self):
        process = subprocess.Popen(["sleep", "30"])
        try:
            try_app.wait_for_start({"id": process.pid, "name": "sleep"})
            self.assertTrue(try_app.is_running({"id": process.pid, "name": "sleep"}))
            self.assertFalse(try_app.is_running({"id": process.pid, "name": "lumenark"}))
        finally:
            process.kill()
            process.wait()
        self.assertFalse(try_app.is_running({"id": process.pid, "name": "sleep"}))


if __name__ == "__main__":
    unittest.main()
