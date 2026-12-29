# Design: Projects With Their Own Folder on Disk

## What exists already

| Part | Today |
|---|---|
| Project | A top-level virtual folder, with a develop preset, an export preset, and a watermark in `project_settings` |
| Import | Leaves files where they are, or copies them to one folder that is remembered for all imports |
| Tethered session | Creates `<parent>/<name of the session>`. The parent is remembered for all sessions |
| Export | One folder, folders like in the library, or next to the originals. Remembered for all exports, and an export preset can contain it |
| Export queue | Knows one project, that of its first photo, and is stored for the next start |
| Missing files | The user chooses the new place of a file, or of a disk folder for all photos in it |

## The folder

```
Wedding Smith/            the folder of the project
  Originals/              imports, and one folder for each tethered session
  Exports/                exported files
```

- The user chooses the folder in the project settings, or when creating a project. An existing folder can be used, also one
  with photos. Nothing is imported or changed in it because of that
- `Originals` and `Exports` are suggestions. Their names are stored with the project and can be changed, so changing the
  language of the app does not create a second set. They are created when the first file goes there
- In the app it is always called "Folder on disk", because "folder" alone means a virtual one

**Rules for a folder.** It must be an absolute path, and not on a camera. It must not be the folder of another project, inside of
one, or around one. Otherwise it would not be clear to which project a file belongs.

**The project and its folder are independent.** Renaming a project does not rename the folder. Deleting a project never
deletes files, and undo brings the setting back as well.

## Where new files go

The first line that applies wins:

| | Import and session | Export |
|---|---|---|
| 1 | What the user chooses in the dialog this time | What the user chooses in the Export tab this time |
| 2 | Folder of the project | Folder in the export preset, if it has one |
| 3 | What was remembered | Folder of the project |
| 4 | | What was remembered |

Choices that come from a project are **not** remembered for others. Today the settings of an import and an export are also
what is remembered, and an export preset writes into them. The suggestion of a project therefore needs a place of its own,
or the folder of one client would be suggested for the next one.

**Imports.** If photos come from outside of the folder, copying is preselected, because a project folder without its photos
would be of no use. The user can still leave them where they are. Files that are in the folder already are not copied.
Deleting the source files is never turned on by a project.

**Exports.** The queue has one project, which already decides the watermark. It decides the folder in the same way, and the app
says so if photos of other projects are added. "Folders like in the Library" is used inside of `Exports`.

**Exports are not photos to import.** If the folder of a project is imported or watched, its `Exports` folder is left out,
unless the user chooses exactly that folder. This closes a part of the known gap about exports into watched folders.

## Photos that are elsewhere

The project settings show how many photos of the project are in its folder and how many are not, with a button that shows
the others in the grid. This is information and not a warning: a photo can be in several projects, but its file is in
one place only.

The check compares paths and does not read files. It runs in the background, because comparing them correctly needs the real
path on systems with links or without a difference between upper and lower case.

## If the folder is not there

A drive can be disconnected, or the folder moved with another program.

- The project shows this, and everything else in it still works
- Before an import, session, or export, the app says which folder is missing. It does **not** create the folder again
  at the old place, and does not silently use another one. An empty folder on the wrong drive is hard to notice
- The user can choose the new place. It is used for the project and for its photos, with the same check of the content as
  for missing files

To tell a new folder from a lost one, the folder is created when it is chosen, and only `Originals` and `Exports` later.

## Storage

- `project_settings` gets columns for the path and the two names. The schema has 27 versions, so this is probably 28.
  The checklist "Changing the database" applies: the columns are copied by the repair, and need no further rule
- The path is only valid on this computer. After restoring a backup on another one, the folder is missing and can be
  chosen again
- `lumenark-services` decides where files go, so that the app and the MCP server do the same. The app shows it

## Shared projects

- The folder is a setting of each computer. The Hub and the other members do not see it
- Files that others send stay in the folder `shared` next to the library, as now. Rules for deleting them depend on that
  place
- Imports into a shared project are copied to the folder of this computer, and then shared as before

## Assistants

`import_folder` uses the folder of the project like the app: its `copy` is off by default today, and would be on for
projects with a folder. An assistant can see that a project has a folder, but cannot
set or change it, because the MCP server must not write to folders that a client names.

## Later: a project as a package

This change makes it possible, but does not contain it. The folder would also get a file with the edits, ratings, and
keywords of the project. Another computer would add it to its library, similar to joining a shared project. Open are
photos outside of the folder, conflicts if both sides kept working, and looks and plugins that are missing there.

## Alternatives

| Alternative | Why not |
|---|---|
| A library file in each project folder, as in Capture One | Search, keywords, and duplicates would only work inside of one project, and the Hub, backups, and assistants expect one library |
| Virtual folders that are the folders on disk | Rejected in ADR-015: organizing would move files, and a photo could only be in one project |
| Rules for file names and folders for all imports, such as `{project}/{date}` | Helpful, but it does not say where the exports of a project go, and it can be added later |

## Decisions for the project owner

1. **Copying is preselected** for imports into a project with a folder. *Suggested: yes.* It uses more space on the disk
2. **A folder in an export preset wins** over the folder of the project. *Suggested: yes,* because somebody chose it on
   purpose
3. **New projects have no folder** until the user chooses one. *Suggested: yes.* A setting for a parent folder, in which each
   new project gets one, can follow
4. **Names** `Originals` and `Exports`. *Suggested: yes.* Capture One uses `Capture` and `Output`

## Risks

- **Two meanings of "folder":** the texts and the icon must make clear which one is meant
- **False trust in a copy of the folder:** it contains the files, but not the edits, which are in the library. The project
  settings say this, and that sidecars can be turned on for other programs
- **Full disks:** copying needs space. Files that cannot be copied are reported as now, and their
  sources stay
