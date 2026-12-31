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

Never use the button that prints in the Print module, because it can reach a real printer. Use **Save as PDF…**.

Only use copies of photos, in `target/try-app/photos/`. `crates/lumenark-services/tests/fixtures/lens.dng` is a small RAW photo,
and ImageMagick can make JPEG files.

The script uses X11 and a software renderer. Say so in the report, and never conclude anything from it about Wayland,
Windows, macOS, real graphics cards, cameras, pens, or HDR. For a change that depends on one of these, try it there, or
report it as not tried.

If you can look at the app only on the computer of the user, ask them to try it, with exact steps and what they must see.

## 3. Report

One line for each thing you chose:

| Tried | Expected | Seen | Result |
|---|---|---|---|

The result is **works**, **fails**, or **not tried** with the reason. **Works** needs a picture or output that shows it.
For **fails**, add the steps. Stop the app when you are done.
