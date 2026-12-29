# Design: Undo Imports

- **What is undone:** an import knows which files it added, and which of them earlier runs of the same import added. Only the photos of the last run are a step, because an earlier one was a step of its own.
- **Like removing photos:** undoing uses the same temporary tables as removing photos, so Redo brings back all edits. As with other steps, another change in the library ends the possibility to redo. The question says so.
- **Folders and keywords:** compared before and after the import. Only those with imported photos count, because the user can create others during the import. They stay if something else is in them.
- **Virtual copies** are included when the import is undone. Otherwise their file would stay in the library, and Redo would add the photo as another copy.
- **Questions:** both have buttons that say what happens, because "Cancel" could be understood as cancelling the import. No key accepts them. The import goes on while the user is asked.
- **Speed:** removing and restoring many photos read all removed photos again for each one with a JPEG. Restoring 5,500 pairs took 18 seconds, and undoing or redoing 11,000 pairs takes about 1.3 seconds now. The window does not react during that time, because temporary tables belong to one connection.
