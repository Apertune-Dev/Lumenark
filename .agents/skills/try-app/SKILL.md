---
name: try-app
description: Use Lumenark like a photographer would, in the running app, and report what works. Use after a change that users can see or touch, before calling it done, and to reproduce a bug.
---

# Try the app

You find out whether a photographer gets what the change promises. You do not fix anything, and you do not look for
reasons why it should work. Best, somebody who did not write the change does this, without the explanations of the
author.

## 1. Choose what to try

Read the spec scenarios of the change (`openspec/`) and [`docs/feature-map.md`](../../../docs/feature-map.md). Choose:

- each row and scenario that the change touches,
- one row that shares code with it, to find what broke,
- one thing that goes wrong: cancel, a missing file, an empty selection, the same action twice.

Write down for each what must be visible in the end, **before** you start the app.

Begin where the user begins. In #349, all tests started with the list of dropped files. Nobody dropped a file, so nobody
saw that this list is always empty on Wayland.

## 2. Use the app

On Linux, also without a screen:

```bash
python3 scripts/try_app.py start         # Its own empty library, never the one of the user
python3 scripts/try_app.py shot start    # Then look at the picture
python3 scripts/try_app.py do mousemove 400 300 click 1
python3 scripts/try_app.py do key ctrl+z
python3 scripts/try_app.py stop
```

`--help` lists the packages that it needs. Take a picture after each step and look at it: a click that hits nothing
looks like success otherwise. Click what a user would click, and do not call functions, change the catalog, or edit
settings files instead.

To check "after a restart", use `stop` and then `start --keep`. With photos in the library, the app asks for a backup
when it closes, and `stop` says that it still runs: answer the question like a user, and use `stop` again. `stop --force`
is a crash, not a restart.

In a file window, GTK completes a path while it is typed, which can add letters. Use `do key shift+End Delete` before
`do key Return`, and check the path in a picture.

`do type` loses letters like ö without a message. That is not a mistake of the app: only type ASCII.

Never use the button that prints in the Print module, because it can reach a real printer. Use **Save as PDF…**.

Only use copies of photos, in `target/try-app/photos/`. `crates/lumenark-services/tests/fixtures/lens.dng` is a small RAW photo,
and ImageMagick can make JPEG files.

The app runs on Wayland, in GNOME's window manager, as for most users of Fedora, Ubuntu, and Debian. On Fedora and other
systems with GNOME 49 or later, the desktop has a second title bar named "Mutter Development Kit" above it, which is not
a part of the app: never use its buttons. For changes of windows, the clipboard, drags, or pens, also use `start --on
x11`. To drag files into the app, start a file browser next to it, which must not run as root on newer systems, and move
the pointer in steps from the place of the file in a picture:

```bash
python3 scripts/try_app.py run nautilus target/try-app/photos
python3 scripts/try_app.py do mousemove 450 117 mousedown 1 sleep 0.2 mousemove 470 130 sleep 0.2 \
    mousemove 1000 650 sleep 0.2 mousemove 1005 655 sleep 0.5 mouseup 1
```

Say in the report which desktop `start` named, and that a software renderer was used. Never conclude anything from it
about KDE, Windows, macOS, real graphics cards, cameras, pens, or HDR. For a change that depends on one of these, try it
there, or report it as not tried.

If you can look at the app only on the computer of the user, ask them to try it, with exact steps and what they must see.

## 3. Report

One line for each thing you chose:

| Tried | Expected | Seen | Result |
|---|---|---|---|

The result is **works**, **fails**, or **not tried** with the reason. **Works** needs a picture or output that shows it.
For **fails**, add the steps. Stop the app when you are done.
