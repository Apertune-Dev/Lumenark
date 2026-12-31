#!/usr/bin/env python3
"""Starts the app on a screen of its own, so that an agent can use it and see it.

    python3 scripts/try_app.py start             # Build it, and start it with an empty library
    python3 scripts/try_app.py shot library      # Save a screenshot, and print its path
    python3 scripts/try_app.py do mousemove 400 300 click 1
    python3 scripts/try_app.py do key ctrl+z
    python3 scripts/try_app.py stop              # Close it, but keep the library
    python3 scripts/try_app.py start --keep      # Start it again with that library
    python3 scripts/try_app.py stop --delete     # Close it, and delete library and screenshots

`do` passes everything on to xdotool. Its coordinates are those of the screenshots.

Linux only. It needs Xvfb, openbox, xdotool, ImageMagick, and Mesa's software driver for Vulkan. On Ubuntu:
    apt-get install xvfb openbox xdotool imagemagick mesa-vulkan-drivers

The app runs on X11 here. What a desktop does itself, such as dragging files from another program, pens, or the colors
of screens, is different on Wayland, Windows, and macOS, so this proves nothing about it there.
"""

import argparse
import json
import os
import shutil
import signal
import subprocess
import sys
import time
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
# Below target/, which git ignores
FOLDER = ROOT / "target/try-app"
STATE = FOLDER / "state.json"
LOG = FOLDER / "app.log"
PROGRAMS = {"Xvfb": "xvfb", "openbox": "openbox", "xdotool": "xdotool", "import": "imagemagick"}


def environment(folder, display):
    """The environment for the app: never the home folder of the user, and never their desktop."""
    home = folder / "home"
    result = {
        name: value
        for name, value in os.environ.items()
        if not name.startswith("XDG_") and name not in ("WAYLAND_DISPLAY", "DBUS_SESSION_BUS_ADDRESS")
    }
    result.update(
        HOME=str(home),
        XDG_DATA_HOME=str(home / ".local/share"),
        XDG_CONFIG_HOME=str(home / ".config"),
        XDG_CACHE_HOME=str(home / ".cache"),
        DISPLAY=display,
        RUST_LOG=os.environ.get("RUST_LOG", "info,wgpu_core=warn,wgpu_hal=warn"),
    )
    return result


def is_running(process):
    """Whether a process that this script started still runs, and not another one with its number."""
    try:
        name = Path(f"/proc/{process['id']}/cmdline").read_bytes().split(b"\0")[0]
        state = Path(f"/proc/{process['id']}/stat").read_text().rpartition(")")[2].split()[0]
    except OSError:
        return False
    return state != "Z" and Path(os.fsdecode(name)).name == process["name"]


def read_state():
    if not STATE.is_file():
        sys.exit("The app was not started. Use: python3 scripts/try_app.py start")
    return json.loads(STATE.read_text(encoding="utf-8"))


def app_must_run(state):
    if not is_running(state["processes"][-1]):
        end = "\n".join(LOG.read_text(encoding="utf-8", errors="replace").splitlines()[-20:])
        sys.exit(f"The app does not run any more. The end of {LOG}:\n{end}")


def start(options):
    missing = [package for program, package in PROGRAMS.items() if not shutil.which(program)]
    if missing:
        sys.exit(f"Install these packages first: {' '.join(missing)}")
    if STATE.is_file() and any(is_running(process) for process in read_state()["processes"]):
        sys.exit("The app already runs. Stop it first")
    subprocess.run(["cargo", "build", "-p", "lumenark-app"], cwd=ROOT, check=True)
    if FOLDER.exists() and not options.keep:
        shutil.rmtree(FOLDER)
    (FOLDER / "home").mkdir(parents=True, exist_ok=True)

    processes = []

    def run(command, **others):
        process = subprocess.Popen(command, start_new_session=True, stdin=subprocess.DEVNULL, **others)
        processes.append({"id": process.pid, "name": Path(command[0]).name})
        state = {"display": display, "processes": processes}
        STATE.write_text(json.dumps(state), encoding="utf-8")
        return process

    display = ""
    read, write = os.pipe()
    size = f"{options.size}x24"
    quiet = {"stdout": subprocess.DEVNULL, "stderr": subprocess.DEVNULL}
    # Xvfb chooses a free number for the display and writes it into the pipe.
    run(["Xvfb", "-displayfd", str(write), "-screen", "0", size], pass_fds=[write], **quiet)
    os.close(write)
    with os.fdopen(read) as pipe:
        display = f":{pipe.readline().strip()}"
    if display == ":":
        sys.exit("Xvfb did not start")
    env = environment(FOLDER, display)
    run(["openbox"], env=env, **quiet)
    with LOG.open("w", encoding="utf-8") as log:
        run([str(ROOT / "target/debug/lumenark")], env=env, stdout=log, stderr=log)

    state = read_state()
    for _ in range(60):
        app_must_run(state)
        search = ["xdotool", "search", "--onlyvisible", "--name", "Lumenark"]
        found = subprocess.run(search, env=env, capture_output=True, text=True).stdout.split()
        if found:
            subprocess.run(["xdotool", "windowsize", found[0], "100%", "100%"], env=env, check=True)
            subprocess.run(["xdotool", "windowmove", found[0], "0", "0"], env=env, check=True)
            time.sleep(2)
            print(f"The app runs on {display}. Its files and its log are in {FOLDER}")
            return
        time.sleep(0.5)
    sys.exit(f"No window after 30 seconds. See {LOG}")


def shot(options):
    state = read_state()
    app_must_run(state)
    file = FOLDER / f"{Path(options.name).stem}.png"
    env = environment(FOLDER, state["display"])
    subprocess.run(["import", "-window", "root", str(file)], env=env, check=True)
    print(file)


def do(options):
    state = read_state()
    app_must_run(state)
    env = environment(FOLDER, state["display"])
    subprocess.run(["xdotool", *options.action], env=env, check=True)
    # The app needs a moment to show what happened.
    time.sleep(0.5)
    app_must_run(state)


def stop(options):
    state = read_state()
    app = state["processes"][-1]
    if is_running(app) and app["name"] == "lumenark":
        # Like a click on the button that closes the window, so that the app can save.
        env = environment(FOLDER, state["display"])
        subprocess.run(["xdotool", "key", "alt+F4"], env=env, check=False)
        for _ in range(20):
            if not is_running(app):
                break
            time.sleep(0.25)
        else:
            print("The app did not close by itself. It may be asking something, so it was ended")
    for process in reversed(state["processes"]):
        if is_running(process):
            os.kill(process["id"], signal.SIGTERM)
    STATE.unlink()
    if options.delete:
        shutil.rmtree(FOLDER)


def main():
    parser = argparse.ArgumentParser(
        description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter
    )
    commands = parser.add_subparsers(required=True)
    command = commands.add_parser("start")
    command.add_argument("--keep", action="store_true", help="keep the library of the last start")
    command.add_argument("--size", default="1600x1000", help="size of the screen")
    command.set_defaults(run=start)
    command = commands.add_parser("shot")
    command.add_argument("name")
    command.set_defaults(run=shot)
    command = commands.add_parser("do")
    command.add_argument("action", nargs=argparse.REMAINDER)
    command.set_defaults(run=do)
    command = commands.add_parser("stop")
    command.add_argument("--delete", action="store_true", help="delete the library and screenshots")
    command.set_defaults(run=stop)
    options = parser.parse_args()
    options.run(options)


if __name__ == "__main__":
    main()
