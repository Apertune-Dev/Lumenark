# Tasks: Projects With Their Own Folder on Disk

## 0. Before the start
- [x] The project owner decides how copying, export presets, new projects, and names work (see `design.md`)
- [x] ADR that adds to ADR-015: a project can say where new files go, and existing files are not moved (ADR-064)

## 1. Store and choose the folder
- [x] Schema: path and names of the folders in `project_settings`, with the checklist "Changing the database"
- [x] Check a folder: absolute, not on a camera, and separate from those of other projects
- [x] Project settings: choose, change, and remove the folder. New projects have only a name, so theirs is chosen there as well
- [x] Undo and redo, deleting and renaming a project
- [x] Shared projects and settings profiles do not contain it
- [x] Say that a copy of the folder does not contain the edits

## 2. New files
- [x] One place in the services that decides where files go, with the order of `design.md`
- [x] Imports: suggestion, files that are in the folder already, and nothing is remembered for other projects
- [x] Continue an interrupted import with its own destination after the folder of the project changed
- [x] Tethered sessions
- [x] `import_folder` of the MCP server
- [x] Leave out the folder for exports when importing and watching

## 3. Exports
- [x] Suggestion for exports of a project, and order with export presets
- [x] The queue after a restart, and photos of several projects
- [x] Say where the files go before the export starts

## 4. Find and check
- [x] Number of photos outside of the folder, and show them
- [x] Missing folder: tell it before writing, and never create it again at the old place
- [x] Choose the new place for the project and its photos

## 5. Finish
- [x] Trying a USB drive that is removed, and Windows and macOS, is in `docs/release-checklist.md`
- [x] Add a column for Lumenark to `docs/feature-comparison.md`, or explain there how projects differ from sessions
- [x] Merge the specs, archive the change, and update the roadmap and the release checklist

## Notes
- Part 1 stores the folder, and part 2 uses it. There should be no release between them
- A new folder is only created if the one around it exists, so that a drive that is not connected is noticed
- The folder is checked if it or its names change. Other settings can be saved while its drive is not connected
- The suggestion also applies to watched folders whose photos go to a project
- Files that are in the folder of the project are not deleted either, if the user moves photos and the library has the same
  one elsewhere
- The queue stores where the files of a project go. Another folder that is chosen for the project counts for it only as long as
  no photo was exported
- Saving "next to the originals" is not suggested for a project with a folder, but can be chosen
- Which photos are elsewhere is found out when the project settings are opened. Showing them ends when the user leaves the
  project or its folder changes
- After the folder of a project changed, missing photos of the old one are looked for in the new one. Photos whose files
  are still in the old folder stay there. A search that found nothing missing is not mentioned
