# Design: Resumable Imports

## Files

The folder `import-jobs` next to the catalog has three files for each job:

| File | Content |
|---|---|
| `<id>.json` | The whole job: version, options, files with their states, times, and attempts |
| `<id>.log` | Changes of single files since then, one per line |
| `<id>.lock` | Empty, and locked while the job runs |

The export queue is one file that is replaced after changes. That does not work here: a card with
5000 photos has a job of about one megabyte, and it changes several times for each photo. So the
whole job is only replaced when it starts, stops, or gets its list of files. Everything else is one
line in the journal. A line contains the complete new state of a file, so reading it twice does no
harm. It also has the revision of the job. If the application ends after the job was replaced and
before the journal was cleared, the old lines are ignored. So is an incomplete last line.

The lock ends with the process, also after a crash. A job that says "running" without a lock was
interrupted. With a lock, it belongs to another window of the application and is left alone.

The paths are only useful on this computer, so the folder is not a part of backups. Files that are
damaged or from another version are listed as unreadable and never changed.

## States

| From | To | When |
|---|---|---|
| Pending | Running | Started by the user |
| Running | Completed | All files were handled. Some may have failed |
| Running | Cancelled | The user stopped it |
| Running | Interrupted | The application ended, a drive is missing, or the progress cannot be stored |
| Running | Failed | The source cannot be searched |
| Interrupted, Cancelled, Failed | Running | Continued by the user |
| Any but Running | Pending | The user wants to try the failed files again |

Files are pending, running, interrupted, done, or failed. The report is calculated from them, so it
always covers all attempts.

## What is recorded before it is done

Two things must not happen twice, so they are recorded and written to the disk first:

- **Storing:** the file is copied to a path, and the library uses it from then on. The step has the
  path, the hash, and what the file becomes.
- **Removing:** the library has the file, and the source is deleted.

If this cannot be written, the step is not done, and the import stops.

## Continuing

The catalog and the files decide what happened. The record only says where to look.

| Found | What happens |
|---|---|
| Nothing recorded | Import the file |
| Storing, and the library does not have that file | Delete the copy if it is incomplete, then import the file |
| Storing, and the library has the file with this hash | Add it to the folders and copy its sidecars, which may be missing. Then continue with removing |
| Storing, and the library has it, but the copy is missing or changed | The file fails. The source stays |
| Removing | Delete the source only if the library has the file, and the copy and the source both still have the recorded content. Otherwise, the source stays and is listed in the report |

An incomplete copy is only deleted if this import created it, no photo uses it, and it is the
beginning of the source. After a power failure, a file can have the right length and wrong content.
It stays then, and the photo gets a number after its name.

An import continues only if its source and destination are there. The folder in which a drive appears
can stay without the drive, and is empty then. Otherwise, photos would be copied to the wrong drive.

## Known limits

- If the application ends between creating a copy and recording it, an empty file stays in the
  destination folder.
- Whether an interrupted photo had metadata in a sidecar is missing in the report. The library has
  the metadata.
- Restoring a backup of the catalog must clear the jobs, because finished files may be missing in the
  older catalog. This belongs to the second part, which uses the store in the application.
