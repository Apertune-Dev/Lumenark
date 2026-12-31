#!/usr/bin/env python3
"""Starts the app on a screen of its own, so that an agent can use it and see it.

    python3 scripts/try_app.py start             # Build it, and start it with an empty library
    python3 scripts/try_app.py start --on x11    # Not on Wayland, or on weston
    python3 scripts/try_app.py shot library      # Save a screenshot, and print its path
    python3 scripts/try_app.py do mousemove 400 300 click 1
    python3 scripts/try_app.py do key ctrl+z
    python3 scripts/try_app.py run nautilus target/try-app/photos    # Another program next to it
    python3 scripts/try_app.py stop              # Close it, but keep the library
    python3 scripts/try_app.py start --keep      # Start it again with that library
    python3 scripts/try_app.py stop --force      # End it like a crash, if it does not close

`start` without `--keep` deletes only the library of the last try. Screenshots stay in target/try-app/, and photos for
trying belong into target/try-app/photos/.

`do` passes everything on to xdotool. Its coordinates are those of the screenshots.

Linux only. The app runs on Wayland, in GNOME's window manager Mutter, whose own window fills an invisible X11 screen.
Versions of Mutter without --nested cannot do that, and Weston takes its place. It is not GNOME, so say so in reports.
On Ubuntu, this needs:
    apt-get install xvfb mutter dbus-daemon xdotool imagemagick zenity mesa-vulkan-drivers
and `weston`, `openbox` (for x11), or `nautilus` if they are used.

Drags between programs work as on a real desktop. Pens, graphics cards, the colors of screens, KDE, Windows, and macOS
are different, so this proves nothing about them.
"""

import argparse
import json
import os
import shutil
import signal
import subprocess
import sys
import tempfile
import time
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
# Below target/, which git ignores
FOLDER = ROOT / "target/try-app"
STATE = FOLDER / "state.json"
LOG = FOLDER / "app.log"
HOME = FOLDER / "home"
PROGRAMS = {
    "Xvfb": "xvfb",
    "dbus-daemon": "dbus-daemon",
    "xdotool": "xdotool",
    "import": "imagemagick",
    "zenity": "zenity",
}
# A bus without services, so that nothing starts a keychain or a file window that belongs to the user.
BUS = """<busconfig>
  <type>session</type>
  <listen>unix:path={}/bus</listen>
  <policy context="default">
    <allow send_destination="*" eavesdrop="true"/>
    <allow eavesdrop="true"/>
    <allow own="*"/>
  </policy>
</busconfig>
"""


def environment(home, runtime, **screen):
    """The environment for the app: never the home folder of the user, and never their desktop."""
    result = {
        name: value
        for name, value in os.environ.items()
        if not name.startswith("XDG_") and name not in ("DISPLAY", "WAYLAND_DISPLAY", "WAYLAND_SOCKET")
    }
    result.update(
        HOME=str(home),
        XDG_DATA_HOME=str(home / ".local/share"),
        XDG_CONFIG_HOME=str(home / ".config"),
        XDG_CACHE_HOME=str(home / ".cache"),
        XDG_RUNTIME_DIR=str(runtime),
        # It must be set: without an address, programs look for the bus of the user.
        DBUS_SESSION_BUS_ADDRESS=f"unix:path={runtime}/bus",
        GSETTINGS_BACKEND="memory",
        RUST_LOG=os.environ.get("RUST_LOG", "info,wgpu_core=warn,wgpu_hal=warn"),
        **screen,
    )
    return result


def tools(state):
    """The environment for xdotool and screenshots, which use the invisible screen below the desktop."""
    return environment(HOME, state["runtime"], DISPLAY=state["display"])


def programs(state):
    """The environment for the app and others. On Wayland without X11, so that none can use that by mistake."""
    if state["wayland"]:
        screen = {"WAYLAND_DISPLAY": "wayland-try", "XDG_SESSION_TYPE": "wayland"}
    else:
        screen = {"DISPLAY": state["display"], "XDG_SESSION_TYPE": "x11"}
    return environment(HOME, state["runtime"], **screen)


def is_running(process):
    """Whether a process that this script started still runs, and not another one with its number."""
    try:
        name = Path(f"/proc/{process['id']}/cmdline").read_bytes().split(b"\0")[0]
        state = Path(f"/proc/{process['id']}/stat").read_text().rpartition(")")[2].split()[0]
    except OSError:
        return False
    return state != "Z" and Path(os.fsdecode(name)).name == process["name"]


def wait_for_start(process):
    """Waits until the system shows a new process under its name, which takes a moment."""
    for _ in range(100):
        if is_running(process):
            return
        time.sleep(0.01)


def read_state():
    if not STATE.is_file():
        sys.exit("The app was not started. Use: python3 scripts/try_app.py start")
    return json.loads(STATE.read_text(encoding="utf-8"))


def app_must_run(state):
    if not state["app"]:
        sys.exit(f"The last start failed. See {FOLDER}/desktop.log, and use stop before the next one")
    if not is_running(state["app"]):
        end = "\n".join(LOG.read_text(encoding="utf-8", errors="replace").splitlines()[-20:])
        sys.exit(f"The app does not run any more. The end of {LOG}:\n{end}")


def build():
    """Builds the app, and returns the path of its program, which settings of cargo can change."""
    command = ["cargo", "build", "-p", "lumenark-app", "--message-format=json-render-diagnostics"]
    output = subprocess.run(command, cwd=ROOT, check=True, stdout=subprocess.PIPE, text=True).stdout
    messages = [json.loads(line) for line in output.splitlines() if line.startswith("{")]
    return next(message["executable"] for message in messages if message.get("executable"))


def launch(state, role, command, **others):
    """Starts a program that `stop` will end."""
    process = subprocess.Popen(command, start_new_session=True, stdin=subprocess.DEVNULL, **others)
    entry = {"id": process.pid, "name": Path(command[0]).name}
    if role == "app":
        state["app"] = entry
    else:
        state["others"].append(entry)
    STATE.write_text(json.dumps(state), encoding="utf-8")
    wait_for_start(entry)


def picture(state):
    command = ["import", "-window", "root", "rgb:-"]
    return subprocess.run(command, env=tools(state), check=True, stdout=subprocess.PIPE).stdout


def wait_for(condition, seconds, problem):
    for _ in range(seconds * 4):
        if condition():
            return
        time.sleep(0.25)
    sys.exit(problem)


def desktop(options):
    """The command for the window manager, and how the report must call it."""
    width, height = options.size.split("x")
    if options.on == "x11":
        return ["openbox"], "X11"
    mutter = ["mutter", "--nested", "--wayland", "--no-x11", "--wayland-display=wayland-try"], "Wayland (Mutter)"
    if options.on == "mutter" or (options.on is None and not shutil.which("mutter")):
        return mutter
    if options.on is None:
        text = subprocess.run(["mutter", "--help"], capture_output=True, text=True).stdout
        if "--nested" in text:
            return mutter
    size = [f"--width={width}", f"--height={height}"]
    return ["weston", "--backend=x11", "--no-config", "--socket=wayland-try", *size], "Wayland (Weston, not GNOME)"


def start(options):
    command, name = desktop(options)
    needed = {**PROGRAMS, command[0]: command[0]}
    missing = [package for program, package in needed.items() if not shutil.which(program)]
    if missing:
        sys.exit(f"Install these packages first: {' '.join(missing)}")
    if STATE.is_file():
        sys.exit("The app was started already. Use stop first, or stop --force")
    program = build()
    if HOME.exists() and not options.keep:
        shutil.rmtree(HOME)
    HOME.mkdir(parents=True, exist_ok=True)

    # Not below target/, because the path of a socket must be short
    runtime = tempfile.mkdtemp(prefix="lumenark-try-")
    state = {"runtime": runtime, "display": "", "wayland": options.on != "x11", "app": None, "others": []}
    quiet = {"stdout": subprocess.DEVNULL, "stderr": subprocess.DEVNULL}
    read, write = os.pipe()
    # Xvfb chooses a free number for the display and writes it into the pipe.
    screen = ["-screen", "0", f"{options.size}x24"]
    launch(state, "other", ["Xvfb", "-displayfd", str(write), *screen], pass_fds=[write], **quiet)
    os.close(write)
    with os.fdopen(read) as pipe:
        state["display"] = f":{pipe.readline().strip()}"
    if state["display"] == ":":
        sys.exit("Xvfb did not start")
    bus = Path(runtime) / "bus.conf"
    bus.write_text(BUS.format(runtime), encoding="utf-8")
    launch(state, "other", ["dbus-daemon", f"--config-file={bus}", "--nofork"], env=tools(state), **quiet)
    wait_for((Path(runtime) / "bus").exists, 10, "The bus did not start")
    with (FOLDER / "desktop.log").open("w", encoding="utf-8") as log:
        env = {**tools(state), "MUTTER_DEBUG_DUMMY_MODE_SPECS": options.size}
        launch(state, "other", command, env=env, stdout=log, stderr=log)
    if state["wayland"]:
        wait_for((Path(runtime) / "wayland-try").exists, 20, f"{name} did not start. See {FOLDER}/desktop.log")
    time.sleep(2)

    before = picture(state)
    with LOG.open("w", encoding="utf-8") as log:
        launch(state, "app", [program], cwd=HOME, env=programs(state), stdout=log, stderr=log)

    def is_visible():
        app_must_run(state)
        return picture(state) != before

    wait_for(is_visible, 30, f"No window after 30 seconds. See {LOG}")
    time.sleep(2)
    print(f"The app runs on {name}. Its files and its log are in {FOLDER}")


def run(options):
    state = read_state()
    app_must_run(state)
    if not shutil.which(options.command[0]):
        sys.exit(f"{options.command[0]} is not installed")
    with (FOLDER / "other.log").open("a", encoding="utf-8") as log:
        launch(state, "other", options.command, env=programs(state), stdout=log, stderr=log)
    print("It can take half a minute until its window appears. Take a screenshot to see it")


def shot(options):
    state = read_state()
    app_must_run(state)
    file = FOLDER / f"{Path(options.name).stem}.png"
    env = tools(state)
    subprocess.run(["import", "-window", "root", str(file)], env=env, check=True)
    print(file)


def do(options):
    state = read_state()
    app_must_run(state)
    env = tools(state)
    subprocess.run(["xdotool", *options.action], env=env, check=True)
    # The app needs a moment to show what happened.
    time.sleep(0.5)
    if not is_running(state["app"]):
        print(f"The app has ended. If nothing asked it to close, look for the reason in {LOG}")


def wait_for_end(process, seconds):
    for _ in range(seconds * 4):
        if not is_running(process):
            return True
        time.sleep(0.25)
    return False


def stop(options):
    state = read_state()
    app = state["app"]
    if app and is_running(app) and not options.force:
        # Like a click on the button that closes the window, so that the app can save.
        subprocess.run(["xdotool", "key", "alt+F4"], env=tools(state), check=False)
        if not wait_for_end(app, 5):
            sys.exit("The app still runs. Take a screenshot: it may ask whether to make a backup, or another window "
                     "was in front. Answer or close it like a user, and use stop again. Or end it with stop --force")
    for process in [app, *reversed(state["others"])]:
        for kind in (signal.SIGTERM, signal.SIGKILL):
            if process and is_running(process):
                os.kill(process["id"], kind)
                wait_for_end(process, 5)
    shutil.rmtree(state["runtime"], ignore_errors=True)
    STATE.unlink()


def main():
    parser = argparse.ArgumentParser(
        description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter
    )
    commands = parser.add_subparsers(required=True)
    command = commands.add_parser("start")
    command.add_argument("--keep", action="store_true", help="keep the library of the last start")
    command.add_argument("--size", default="1600x1000", help="size of the screen")
    command.add_argument("--on", choices=["mutter", "weston", "x11"], help="instead of Mutter if it can, or else Weston")
    command.set_defaults(run=start)
    command = commands.add_parser("run")
    command.add_argument("command", nargs=argparse.REMAINDER)
    command.set_defaults(run=run)
    command = commands.add_parser("shot")
    command.add_argument("name")
    command.set_defaults(run=shot)
    command = commands.add_parser("do")
    command.add_argument("action", nargs=argparse.REMAINDER)
    command.set_defaults(run=do)
    command = commands.add_parser("stop")
    command.add_argument("--force", action="store_true", help="end the app without closing it")
    command.set_defaults(run=stop)
    options = parser.parse_args()
    options.run(options)


if __name__ == "__main__":
    main()
