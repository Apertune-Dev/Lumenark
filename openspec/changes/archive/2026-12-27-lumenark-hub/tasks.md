# Tasks: Lumenark Hub

Each part is one pull request. Parts 1 to 4 work with the Hub as it is. Parts 5 and 6 need changes there.

## 0. Before starting

- [x] Decide permissions, files, encryption, and who prepares the changes in the Hub
- [x] Accept ADR-056
- [x] Write the proposal for H1 to H8
- [x] Add it to the repository of the Hub

## 1. Connection

- [x] Crate `lumenark-hub`: address, version, errors, limits, setup requests, and tests with a local server
- [x] Certificates of the operating system, with `docs/dependencies.md` and `NOTICE` if a crate is added
- [x] Key in the keychain, sharing the code for AI keys
- [x] Settings → Collaboration: switch, server, port, test, setup, recovery code, computers, pairing code, disconnect
- [x] Leave the Hub out of settings profiles, and test that the key is in no file
- [x] Update "Never send photos anywhere" in AGENTS.md and `docs/vision.md`, and add `docs/hub.md`

Decisions:

- `ApiKey` moved to `lumenark-core`, and the store for keys to `api_keys.rs` in the services, because AI and the Hub use both
- The key is stored in the keychain **before** the Hub gets it. If the answer of the Hub is lost, the key stays and is tried
  first the next time. Otherwise a lost answer to `/enroll` would lock the user out of a new Hub. The recovery code is then
  lost, and the page recommends connecting a second computer
- The app cannot be closed while it sets up a Hub or shows a recovery code that was not confirmed
- Only the client for the Hub trusts the certificates of the system. AI providers and downloads keep the built-in list
- Codes are cleaned before they are sent (spaces, lower case, O for 0, I and L for 1), because the Hub compares them exactly
- Restoring a backup keeps the current connection, because the key is not in the backup
- Requests have a time limit of 20 seconds instead of a button to cancel them. Transfers in part 2 need one

## 2. Publish to a gallery

- [x] Export into memory with the same steps as files, including the watermark
- [x] Tables and a queue that survives a restart, with waiting for 429
- [x] Destination in the Export module, and the dialog for permissions, feedback, end, and metadata
- [x] Galleries: list, copy the link, change permissions and end, take a photo out, end the link
- [x] Test that metadata and location that were not chosen are neither in the request nor in the file

Decisions:

- A new version of the design's tables: everything the user chose is JSON in `details`, and only what is searched or what the
  Hub answers has its own columns, so an answer cannot overwrite a change of the user. Photos keep a revision for the same reason
- The watermark is stored for each photo, not for the gallery. Otherwise, photos added from another project could replace the
  watermark of those that still wait
- The metadata of the export does not count for galleries. The dialog alone decides, so nothing is in the picture that the
  user did not turn on there. The parts of files are coarser, so title and caption, and camera and capture time, are only in
  the picture if both are chosen. Keywords, ratings, comments, custom fields, and edits are never in it
- *Creator and copyright* is one more choice than in the design. It is only in the picture, because the Hub does not show it
- The capture time is sent with its zone if that is known, because the Hub shows it in UTC. Otherwise it is sent as text
- Before the link is created, other links of the same photos are ended. The answer with an earlier one was lost, so nobody
  knows its address
- A lost connection never fails a photo. Lumenark tries again after 5 seconds, and then less often, up to every 5 minutes.
  If the Hub has a problem of its own, it stops after 5 tries and says so
- *Stop publishing* waits for the user. Closing the app does not, and continues at the next start. Restoring a backup pauses
  what was not finished, because the photos may have been sent long ago
- Galleries have a window in the menu instead of a place in the sidebar. Feedback (part 3) can add one there
- The Hub 0.1 marks removed photos and ended links, but keeps the picture files. The guide says so, because users would expect
  otherwise
- Photos that were removed from the library stay in the tables, so that they can still be taken out of a gallery

## 3. Feedback of visitors

- [x] Get and store it, and mark what is new
- [x] Show it in the comment thread and next to stars and colors, and adopt single values with undo
- [x] Hide contributions of visitors
- [x] Test that sidecars and exports do not contain it

Decisions:

- *Use* is for stars and colors. Comments are in the thread already, and changing comments has no undo
- Feedback is not stored as taken over. *Use* is off while the photo has the same value from the user, which says the same and is
  right after undo
- New means that the value changed, not the revision of the Hub, because hiding could change that as well
- The Hub does not say whether the owner or the visitor hid something. Only what the user hid in this catalog can be shown
  again, so that nobody brings back what a visitor deleted
- After the end of a gallery, or after visitors may only view, the Hub is asked once more. Otherwise, what came last would be lost
- Kinds that the user does not bring back are removed here. Restricting visitors later keeps them
- The app does not ask while it publishes, because the Hub limits the requests of both together. After 429, it goes on with the
  galleries that it has not asked about
- Something is seen when it was on the screen while the app was in front. *Show only these* keeps the photos until it is off

## 4. Shared projects on the user's own computers

- [x] Record types, `hub_records`, marks with triggers, `hub_outbox`, and `hub_conflicts`
- [x] Requests for projects, changes, and events
- [x] Sync in the order of the design, offline, and restart
- [x] Run it in the background, with events
- [x] Apply edits through the history
- [x] Reload the open photo, and show who has edited it
- [x] Dialog for conflicts, one or all
- [x] Share a project, join it from a list, stop sharing
- [x] Previews and originals through file requests, with the folder for files of others
- [x] Icons in the sidebar
- [x] Test random edits of several catalogs against a simulated Hub

Decisions:

- The sync is built and tested before anything in the app uses it, because a mistake there could lose edits
- Marks are columns of the tables for projects and photos instead of a `hub_dirty` table
- Deleting the folder of a shared project only stops the sync here. Undo goes on with it. Otherwise, one click could remove the
  photos of everybody
- The author of a step is a column of the history, not the name of a snapshot, so that these steps
  are cleaned up like others
- The random test checks after each sync that an edit or a title of the user is still here, or that the Hub has it. More of
  them can be run with `FIRST_SEED` and `SEEDS`
- One window lists the shared projects of this computer and those that are only in the Hub. Sharing is in the menu of a
  project, because it is about that one
- A project that the Hub does not know any more is not ended by itself. The Hub can also have been set up again, so the user
  decides. Only `membership_ended` ends it
- Files of others that have not arrived are not counted as missing files
- Files have a thread of their own, so that an edit never waits for a large file
- The Hub does not tell the other computers of the same person that a file is needed (H11). So each computer also asks every 10
  seconds
- The Hub gets 32 requests of a project at a time, because it has to store the files. If nobody answers one for an hour, others
  take its place
- A computer only sends a preview if it knows all changes and has no conflict about the edits. It only sends an original if its
  hash is the one that everybody knows, and never one if the project only shares previews
- Photos without their original open in the Library, not in Develop. The catalog refuses edits of them, also those of
  assistants
- Tried with two copies of the app and a real Hub: sharing, joining, edits in both directions, conflicts after working
  offline, a removed photo, and stopping for everybody

## 5. Other people (needs H1, H2, H3, and H8)

- [x] Invitation codes, and setup with an invitation
- [x] Permissions of members, also for functions that are not available with them
- [x] List and remove members, and leave a project
- [x] The setting *Delete files for everyone*, and the offer to delete received files after the access has ended. Until then, no
  received file is ever deleted

Decisions:

- The catalog refuses changes that a member may not make, and not only the user interface. So assistants, pasted edits, and
  undo are covered as well. Values that only change here for another reason, such as a renamed keyword, are not sent
- What was changed with earlier rights is still sent after a downgrade. The Hub refuses it and the user sees that, instead of
  losing it silently. *Keep only here* ends it
- A virtual copy of a locked photo is not added to the folders of the project
- Removing a photo from the library is always possible. Without the right to edit, it is only removed here
- Only the owner of a Hub can create projects and galleries there. Others do not see *Share…* and the destination *Gallery*
- *Delete files for everyone* is a mark on the change, set by the Hub when somebody removes the photo. Turning the setting on
  later deletes nothing. Before a file goes to the trash, the photo must be as the others know it, and not be open for editing
- A received file stays if something else in the library uses it, such as a virtual copy of the user
- If the trash does not work, the photo stays in the library, and it is tried again. A file is never erased directly
- After leaving, the received files are only deleted once the project has ended in the catalog. Otherwise, the others could be
  told that the user removed the photos
- A Hub without permissions of members says so before somebody is invited, because everybody could change everything there

## 6. Faster files (needs H4 and H5)

- [x] Events for requested and ready files
- [x] Events for feedback
- [x] Larger changes for painted masks

Decisions:

- One connection tells about projects and feedback. It is also open without a shared project if a gallery can have feedback
- After an event, the app asks at once, also behind other windows, but only every 10 seconds for the same gallery. Asking every
  10 minutes stays, for Hubs without these events
- Sending and receiving changes has no fixed time limit. It depends on the size, or only breaks count
- If a request is too large for the Hub or a server in front of it, it is halved until it fits, and only a single change that
  is too large is refused. Changes above 32 MiB are never sent, because other computers could not receive them
- A page of changes that is too large is not received at all, and the app asks for fewer
- After sending, the next changes of the user wait four times as long as that took, up to 30 seconds. All strokes of a mask are
  one value, so each version of it would be sent and stored completely
- Transactions of background work stay in memory until they are finished. Otherwise, the library could not even be read
  while large edits are stored
- The Hub has a limit for each key now, so publishing 100 photos takes no 20 minutes any more. The estimate and the note about
  old pictures in browsers (H6) are updated

## 7. Finish

- [x] Checks by hand in `docs/release-checklist.md`, known gaps in `docs/roadmap.md`
- [x] Update `docs/architecture.md` and the reading table in AGENTS.md
- [x] Merge the specs and archive the change

Decisions:

- Since 0.1.1, the Hub returns a new recovery code after the earlier one was used (H7), but the app did not show it. It does now
- *New recovery code…* is in the settings of the owner. Before, a lost answer left the user without any code
- The specs were compared with the app before they were merged. Joining is in the window for shared projects, not in a menu for
  new projects. Only the owner of a Hub can publish and share. What was shared stays visible while the Hub is off
- What later changes need from the design is in `docs/architecture.md`: the records of the change log and the order of a sync
