# Design: UI Consistency

## Settings

A list of pages is at the left, and the chosen page at the right: General, Import, Metadata, Screen and print, Export,
Backup, AI, Plugins, and Shortcuts. Choices that are also in a dialog, such as those for importing, are drawn by the
same function and stored once, so both always show the same.

## Shortcuts

Each action works in the Library, in Develop, or everywhere. Two actions conflict only if both can be used at the same
time, so C can mean "compare" in the Library and "crop" in Develop. An action can have no key. Settings files from
earlier versions still load, and new actions get their default key.

The window system reports Ctrl+C, X, and V as copy, cut, and paste. These events count as the keys. Pasting is only
reported if the clipboard of the system contains something, so copying edits puts a short text there.

## Edits of several photos

`lumenark-services` applies a paste, a preset, or a reset to photos that are not open. Each one is a step in the history
of the photo, so it can be undone in Develop. The open photo is changed in its session instead.

## Names of history steps

The log stores states, not what the user did. The name of a step is found by comparing it with the most similar earlier
state, because after undoing, the previous entry is not the one that was edited. No change to the catalog is needed.
