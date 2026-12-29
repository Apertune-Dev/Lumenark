# Proposal: Projects With Their Own Folder on Disk

**Status:** proposal. Nothing is implemented. The open decisions in `design.md` are for the project owner.

## Why

- A project groups photos in the library only. Where its files go has to be chosen again for each import, each tethered
  session, and each export, and it is the same for all projects. The files of one job easily end up in several places.
- Photographers who come from Capture One sessions expect that everything of a job is in one folder, so that they can find
  it, copy it to another drive, and archive it.
- A tethered session already creates such a folder, but does not know the project, and imports and exports do not use it.

## What changes

1. **A folder for a project:** a project can have one folder on disk. It is optional, and projects without one work as now
2. **Photos go there:** imports into the project suggest copying to it, and tethered sessions are saved in it
3. **Exports go there:** photos that are exported from the project go to its folder for exports, unless the user chooses
   another place
4. **See what is elsewhere:** the project shows how many of its photos are stored outside of its folder
5. **Find it again:** if the user moved or renamed the folder, they choose the new place once for all photos in it

The folder is only a suggestion for where **new** files go. The library stays the place for edits, and files that exist
are never moved.

## Out of scope

- Moving or copying the photos that a project already has into its folder
- Folders for picks and rejected photos whose content follows the flags. This would move originals. Flags and smart
  folders do the same without that
- A library file inside of the folder, or several libraries that are open at the same time
- Showing folders on disk without importing their photos
- Taking a project to another computer as one package, with its edits. This is a change of its own that builds on this
  one, and `design.md` says how. Until then, a Lumenark Hub shares projects between computers

## Impact

- **Specs:** `library` (new requirements, and "Project Settings", which still says that watermarks are not implemented),
  `image-import`, `tethering`, `export`, and `mcp-server`
- **Decisions:** a new ADR that adds to ADR-015. Virtual folders stay independent of files on disk
- **Catalog:** one new version of the schema, see "Changing the database" in `docs/architecture.md`
- **Dependencies:** none
- **Privacy:** the path stays on this computer. It is not part of shared projects or settings profiles
