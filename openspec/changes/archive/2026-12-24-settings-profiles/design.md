# Design: Settings Profiles

- Profiles are stored in `settings-profiles.json` next to the presets, and are part of catalog backups. They
  contain the settings as JSON, so that those of another version of the app are not lost.
- A profile is applied setting by setting. One that this version cannot read keeps its current value and is
  reported.
- Changes are not written to the profile by themselves. The name shows "(changed)", and "Update" saves
  them. The layout of the panels does not count as a change, because it varies all the time, but it is saved.
- The settings before the last switch are kept until the app closes, to undo it.
- The app starts with the last settings, or with the default profile if there is one.
- `.lumprofile` is a JSON file with a format name and version. It leaves out the settings for backups,
  references to API keys, and the permission to send photos to another computer, which nobody can give for
  someone else. They are ignored as well if a file contains them.
- When importing, files and folders that do not exist keep the current value and are reported.
- The new setting "Start with" is the default module from the specification.
