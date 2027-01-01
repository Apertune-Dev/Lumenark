# Design: Problem Reports

## Finding Crashes

A session locks its log while it runs, and writes a last line when it ends. A log that is neither locked nor has that line
is from a session that crashed. A panic hook alone would miss crashes in graphics drivers and libraries such as libheif,
which are the most likely ones on computers that nobody tried.

This cannot tell a crash from a shutdown of the computer while the app is open, so the question says when to ignore it. The
app writes the last line when `eframe` says that it ends, and not after that, because `run_native` does not return on macOS.

If the system closes the connection to the window, for example when the user logs out on Linux, `eframe` ends normally and then
returns an error. It is added to the log, but the next start does not ask.

Other photos are read in the background as well. Then the log names the format of each, but the report only the open one.

If the graphics card stops responding, the app closes with a message. That counts as a crash, so that it is reported.

## The Report

It is text that users can change, and in English like the form. GitHub allows 65536 characters, so the log is shortened to
its start, which has the version and the graphics card of that session, and its end, which has the problem.

The form could be filled in by its address. That would send the report to GitHub before the user agrees, and is too short
for a log, so the report goes into the clipboard.

## Privacy

The home folder becomes `~`, and the name of the user is hidden in paths. Names of photos and folders can stay, because
errors need them, and the window says so. Opening a photo logs its format, camera, and size, but not its name.

## Dependencies

None are new. `lumenark-services` now uses `whoami` too, for the name of the system and of the user.
