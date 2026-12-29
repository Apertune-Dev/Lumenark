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
- [ ] One place in the services that decides where files go, with the order of `design.md`
- [ ] Imports: suggestion, files that are in the folder already, and nothing is remembered for other projects
- [ ] Continue an interrupted import with its own destination after the folder of the project changed
- [ ] Tethered sessions
- [ ] `import_folder` of the MCP server
- [ ] Leave out the folder for exports when importing and watching

## 3. Exports
- [ ] Suggestion for exports of a project, and order with export presets
- [ ] The queue after a restart, and photos of several projects
- [ ] Say where the files go before the export starts

## 4. Find and check
- [ ] Number of photos outside of the folder, and show them
- [ ] Missing folder: tell it before writing, and never create it again at the old place
- [ ] Choose the new place for the project and its photos

## 5. Finish
- [ ] Try with a USB drive that is removed, on Windows, macOS, and Linux
- [ ] Add a column for Lumenark to `docs/feature-comparison.md`, or explain there how projects differ from sessions
- [ ] Merge the specs, archive the change, and update the roadmap and the release checklist

## Notes
- Part 1 stores the folder, but nothing uses it before part 2. There should be no release between them
- A new folder is only created if the one around it exists, so that a drive that is not connected is noticed
- The folder is checked if it or its names change. Other settings can be saved while its drive is not connected
