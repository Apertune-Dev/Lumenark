# Design: Undo for Folders and Keywords

This extends [Undo in the Library](../2026-12-25-library-undo/design.md).

## Steps

A step contains the folders or keywords that are different, before and after, and which photos were
added to them or removed from them. Undoing a deletion restores the whole tree inside of a folder or
keyword, its photos, and the settings of a project. Undoing a merge separates the keywords again.

Creating something and putting photos into it is one step, for example with a new keyword.

## IDs are not used again

SQLite gave a new folder the ID of a deleted one, so steps had to forget deleted folders. An import
could also have taken the ID before the deletion was undone. Migration 12 rebuilds both tables with
`AUTOINCREMENT`. A restored folder has its previous ID, and all steps before it stay valid.

Foreign keys are off during migrations. Dropping the old table would delete the content of all
folders otherwise.

## Changes by something else

Imports and sidecars can create folders and keywords in the meantime:

- **The name is taken:** the restored folder or keyword gets a number
- **Undoing a creation:** a folder or keyword stays if it is not empty, so that nothing is lost
- **Other values:** only those that the step changed are set back
