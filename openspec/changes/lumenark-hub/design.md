# Design: Lumenark Hub

Facts about the Hub are from its repository at `4d38b7a` (`docs/api.md`, specs, and the code of the routes).

## Structure

| Place | Contents |
|---|---|
| `lumenark-hub` (new) | Address, requests, errors, version check, event stream, record types. No catalog, no UI |
| `lumenark-catalog` | Tables for galleries, feedback, shared projects, and sync, and triggers that mark changes |
| `lumenark-services`, area `hub` | `connection.rs`, `gallery.rs`, `feedback.rs`, `project.rs`, `sync.rs`, `conflicts.rs`, `files.rs` |
| `lumenark-app` | `settings/collaboration.rs` (existing page), `export` (destination), `library` (sidebar, dialogs, feedback) |

Requests are written with `reqwest` like those for AI providers: no redirects, a limit for the size of answers, a
timeout, and cancellation. Unknown fields in answers are ignored, as the Hub's versioning asks for.

## Connection

**Address.** Two fields: server and port. The port is empty for 443. A pasted `https://hub.example.com:8443` fills
both. Paths, user names, and queries are refused, because the Hub lives at the root of its server. `http` is only
accepted for this computer (`localhost`, `127.0.0.1`, `::1`), where the default port is 8080.

**Certificates.** `reqwest` is built with a fixed list of authorities, so a Hub with an own certificate would fail. Use
the certificates that the operating system trusts instead. This may add a crate, which then needs its entry in
`docs/dependencies.md` and `NOTICE`. There is no switch to ignore certificates.

**Check.** `GET /api/v1/version` needs no key. The app requires `api_version` `1`, and otherwise says whether Lumenark or
the Hub is too old. It checks again after each start.

**Setup.** The app creates 32 random bytes as the key and sends it once:

| Choice | Request | Then |
|---|---|---|
| This is the first computer | `POST /enroll` | Shows the recovery code once. Continuing needs a confirmation that it was saved |
| Add this computer | `POST /pair` with a code | The code comes from Settings on a computer that is connected (20 characters, 10 minutes) |
| I lost my computers | `POST /recover` with the recovery code | All other computers lose access. The code is used up, and the Hub returns no new one (H7), so the dialog says so |
| Somebody invited me | Needs H1 | Joins the project at the same time |

Pairing gives the **same rights as the owner**. The dialog says that the code is only for the user's own computers.

**Key.** Stored like the keys for AI (`ai/api_keys.rs`), as a separate kind of entry. The part that is general moves to
a shared place. Without a keychain the key would be lost at exit, and with it the access. So setup then stops
before anything is sent, and says why. A key belongs to one server. Another address needs a new setup.

**Settings.** The address, the port, and the switch are saved with the settings of this computer. They are not part of
settings profiles, like the name for comments. The name is sent with `PATCH /identity/display-name` after setup and
whenever it changes.

**Off.** All tasks stop and running transfers are canceled. Changes are still marked in the catalog, so turning it on
again sends them. "Disconnect this computer" is separate: it revokes the key and removes it from the keychain.

## Galleries

### Publishing

The destination of an export is *Files*, *Gallery*, or *both*. `ExportJob` gets a second kind of destination that
returns the encoded bytes instead of writing a file. Everything before it (render, resize, sharpen, watermark, choice of
metadata) is the same code.

The gallery has its own format, size, and quality, because files may be TIFF: JPEG (default) or WebP, long edge 2560,
quality 85, sRGB, without HDR. The Hub accepts at most 10 MiB and 10,000 pixels per side. A larger photo fails with this
reason. The app does not reduce quality on its own.

A dialog asks before the first photo is sent. The answers of the last gallery are the start values, except for location:

| Question | Values |
|---|---|
| Gallery | New with a name, or an existing one |
| Visitors may | View · Comment · Comment and rate (`read`, `comment`, `comment+rate`). The Hub counts color marks as rating |
| Bring back into Lumenark | Comments · Stars and colors. Only what visitors may do can be chosen |
| Link ends | 7 days, 30 days (default), 90 days, 1 year, or a date. The Hub requires one |
| Send with the photos | Title, caption, capture time, camera and exposure, creator and copyright. Location is off |
| Watermark | A line that says which one is used, or that there is none, with a link to change it |

Only the chosen metadata is **sent**, not merely hidden by the Hub. The file contains
only this as well, no matter what the export settings say.

### Requests and queue

`POST /collections` → for each photo `POST /collections/{id}/photos` and `PUT /photos/{id}/rendition` → `POST /shares`.
The share is created last, so that a link never shows half a gallery. The Hub returns only `/s/<token>`, and only once.
The app adds the server address and stores the link in the catalog.

The queue is in the catalog and survives a restart. Creating a photo is not repeatable in the Hub, so an unknown outcome
(connection lost before the answer) can leave an entry without a picture. The app retries, and the Hub does not show
photos without a rendition. For 429 it waits as long as the Hub says and continues, with the reason in the status bar. Until H2, a
gallery of 100 photos takes about 20 minutes. The estimate is shown before starting.

Publishing a photo again in the same gallery replaces its picture and keeps the feedback. Because of H6, visitors who
saw the old one may still see it for some time, and the app says so. The format of a gallery stays the same, because the
Hub shows WebP first and an old one would hide a new JPEG. Title and metadata cannot be changed afterwards.

### Tables

```sql
CREATE TABLE hub_galleries (id TEXT PRIMARY KEY, server TEXT, created_at TEXT, details TEXT, state TEXT, problem TEXT,
    collection_id TEXT, share_id TEXT, link TEXT);
CREATE TABLE hub_gallery_photos (gallery_id TEXT, image_id TEXT, label TEXT, position INTEGER, photo_id TEXT, state TEXT,
    problem TEXT, is_shown INTEGER, watermark TEXT, revision INTEGER, PRIMARY KEY (gallery_id, image_id));
CREATE TABLE hub_feedback (id TEXT PRIMARY KEY, gallery_id TEXT, image_id TEXT, kind TEXT, author TEXT, value TEXT,
    time TEXT, is_hidden INTEGER, is_hidden_by_user INTEGER, is_seen INTEGER);
```

The Hub cannot list the collections or photos of a gallery, so these tables are the only connection. A gallery made on
another computer is listed with its share (`GET /shares`), but its feedback cannot be assigned to photos there.

### Feedback

`GET /shares/{id}/contributions` returns everything of a gallery. There are no events for it, so the app asks when the
window with the galleries is opened, and every 10 minutes while the app is in front, for galleries that have not ended.

Feedback is **not** written into `photo_comments`, ratings, or labels. That would send words of visitors into sidecars and
exports. The Hub's specification calls this merging into the thread, with a mark that it came through the Hub. For the user it
is the same thread. Only the storage differs. The Library shows comments there with "Gallery" and the name, and stars and colors as a list
with an average. *Use this* copies one of them as the user's own change, with undo. Lumenark also has magenta, which the
Hub does not have, but only the other direction would need it.

## Shared projects

### Records

The Hub stores changes as `(record_id, field)` with a payload that it does not read. This is version 1 of the payloads:

| `record_type` | `record_id` | `field` | Payload |
|---|---|---|---|
| `project` | Folder | `name`, `folder` | Name. Folder that it is in |
| `photo` | Photo | empty | File name, content hash, size, format, and camera data. A tombstone says that a member removed it |
| `photo` | Photo | `in:<folder>`, `flag` | In this folder or not. Value |
| `edit_graph` | Photo | `edits` | The whole edit graph, with its version |
| `rating`, `color_tag` | Photo | `rating`, `color` | Value |
| `keyword` | Photo | `keyword:<path>` | Present or removed |
| `metadata_field` | Photo | `title`, `caption`, …, `custom:<field>` | Value, and the definition of a custom field |
| `comment` | Photo | `comment:<comment>` | As in ADR-049 |

The Hub compares changes by `(record_id, field)` and ignores the type. So `field` says what it is, and all values of a
photo have its record. The project itself is a folder with the ID of the project. Folders of a photo are one value each,
so two people who add it to different folders do not disagree.

Each photo variant gets a random `record_id` when it is shared. The ID of the catalog is not used, because it is
different on each computer. Smart folders and the settings of the project are not synced. The watermark and the presets
of a project are choices of each person.

An edit graph is one record, so two people who change different sliders of a photo at the same time get a conflict.
Splitting it would allow mixtures that nobody has seen, such as a mask that belongs to a deleted layer.

### Marking and sending

Triggers mark a photo or a project for each change, like those for sidecars. This works for the app, for the MCP
server, and while the Hub is off. The sync compares marked ones with `hub_records` and writes the differences as changes
with fixed IDs into `hub_outbox`. `hub_records` has two values: the last one of the Hub, and the one that was here at that
time. Only a difference from the second one is a change of the user.

Changes are sent 1 second after the last one, so dragging a slider sends one change. Repeating a request is safe,
because the Hub recognizes the ID. If an answer was lost, the next pull has the change with that ID. A further change of the
same value waits until the first one came back.

### Order of a sync

1. Pull with `since = cursor` until there are no more changes
2. Apply those of fields without local changes, and store the new cursor in the same transaction
3. Fields with changes on both sides become conflicts. The rest is pushed with `base_cursor = cursor`
4. Pull again

Step 4 matters: the Hub compares with *all* changes after `base_cursor`, including our own. Without it, the second edit
of the same photo would conflict with our first one. The cursor from the answer to a push must not be stored, because
changes of others may be before it that were not pulled yet.

The Hub can give a change a lower number than one that was already pulled, if two computers send at the same time. So the
sync every 10 minutes also reads the 200 numbers before the cursor. Changes that are known are ignored.

The first sync uses pages of `changes` and not `snapshot`, which returns the entire log at once.

`GET /events` stays open for all projects and only says that something is new. The app then pulls. It reconnects with
increasing pauses of up to a minute. The Hub then sends the last number of each project, which shows what was missed.
Other events say that a file is requested or ready, that the access changed, and that a gallery has feedback. Without
the stream it asks each minute. While it is connected, it asks every 10 minutes.

### Applying edits of others

Edits go through `History`, as with those of assistants (ADR-055), with a step like "Edited by Anna". The user can go back
to their own. The app already reloads the open photo when another process changed it, and the same code is used.
If the user is changing it at that moment, theirs is not replaced, and it becomes a conflict.

A payload of a newer version than this app knows is stored but not applied. The photo then says that Lumenark must be
updated. Edits of the user stay on this computer until then and are never sent. After the update, the user chooses
between both, so nothing is lost. Values of a kind that this
version does not know, or for something that has not arrived yet, are kept and tried again.

Looks, camera profiles, and plugins are not sent. The photo says which of them are not on this computer, because it looks
different without them.

Folders with the same name get a number, on all computers the same one. If two people move folders into each other, the
folder goes to the top of the project. Photos of a folder that was deleted stay in the project.

### Removed photos

The Hub's specification says what happens when a member deletes a photo: the others keep the photo in the project, no file
is deleted unless *Delete files for everyone* is on, and its shared edits and metadata are reset. The app does the reset as a step in the history with the name of
the member, so that nobody loses their own work, and offers to bring the values back or to remove the photo here as well. If the file never
arrived, there is nothing to keep, and the photo disappears.

If the member takes the removal back after it was sent, the photo is a new record. Others could still have changed the
removed one. Computers that kept the photo use it for the new record.

### Conflicts

`hub_conflicts` has both values until the user decides. The photo keeps the local one. The dialog shows both as
pictures for edits, or as text, with name and time:

| Choice | Result |
|---|---|
| Keep mine | Mine is sent as a new change. If somebody has changed the value again, the user is asked again. The other stays in their history |
| Take theirs | Theirs is applied, for edits as a step in the history |
| Decide later | Nothing is sent for this value until the user decides |

If the user makes both the same, the conflict ends. The Hub also has `overwrite` and a request for the outcome of a conflict. They are not
used: the first could replace a change that nobody here has seen, and the second changes nothing.

Keywords, folders of a photo, and names of folders do not get conflicts. The last change counts. Comments are merged by revision, as
ADR-049 defines.

### Files

Every member has the records. Files come from another member through the Hub, which deletes its copy after the download.
The default is originals. The Hub's own default is previews, and it asks for an explicit choice of the owner. So the share
dialog names it, and the app sets `original_sync_enabled` when the owner confirms.

- **Previews.** The app requests a `rendition` for each new photo and after each edit of a photo without its
  original. A member with the original answers with a rendered JPEG (long edge 2560). These photos can be rated,
  commented, and described, but not edited, because edits need the data of the original
- **Originals (default).** Every new photo is also requested as `original`. After the download the hash must match the record.
  From then on the photo is rendered here, so edits of others are visible without another file

Edits appear right away with originals. With previews, they need a member with the original who is online, and the
photo says "Waiting for a new preview" until then.

Members answer requests in the background while the app is open, one file at a time and previews first. At most one member
should answer, but the Hub does not assign one. The app waits for a random time up to 3 seconds, asks again before it uploads,
and chooses a random one of the open requests.

Files from others are in a folder of their own (`shared/<project>` in the data folder), and never next to the user's
photos. They are copies, so ADR-036 does not apply. They have no expiration. The app only deletes them in these cases:

- *Delete files for everyone* is on in the project, and a member with edit rights removes a photo. The Hub marks that change
  with `delete_files`. The mark counts, and not the present setting, so turning it on later does not delete anything for
  earlier changes
- The user has no access any more, and chooses to delete what they received. The app offers this, and never does it alone.
  It relies on the answer `membership_ended`. A missing connection, `401`, or `404` is not a proof of it

Files go to the trash of the system, and not while their photo has changes that were not sent. Photos that the user added are
never deleted by others, also not with *Delete files for everyone*.

### Joining

Photos are compared with the library by hash. If one is there, the project gets a virtual copy of it, and no file is
requested. The user's version and its edits stay as they are.

### Leaving and stopping

| Action | Here | Others |
|---|---|---|
| Stop sharing (owner) | Becomes a normal project with everything in it | Told on the next sync. They keep their copies, and can delete them |
| Leave (member) | The user chooses: keep as a normal project, or remove what came from others | Nothing changes |
| Remove a member (owner) | — | No access from then on. They keep what they received, and can delete it. The dialog says so |

### Status

| Icon | Meaning |
|---|---|
| Cloud with a check | Shared, everything is synced |
| Cloud with arrows | Sending or receiving, with the number in the tooltip |
| Cloud, crossed out | Offline or turned off. Changes wait here |
| Cloud with an exclamation mark | A decision or an error needs attention. Clicking opens it |

Each has a different shape, so color is not needed. The name for screen readers says the state.

## Changes needed in the Hub

The complete proposal is the change `desktop-client-support`, written for the repository of the Hub. H1 to H8 are
done there. H9 to H11 came up while building the sync. H9 is accepted and planned there. The complete question every
10 minutes stays, for Hubs without it.

| # | Today | Proposal |
|---|---|---|
| H1 | `POST /projects/invitations/redeem` requires an active key. `/pair` adds a key of the owner | A public request that redeems an invitation *with a new key* and creates a user that can only see this project. Also a request to leave |
| H2 | `HUB_RATE_LIMIT_PER_MIN=10` for each IP address on all routes. A proxy makes all clients one address | Keep it for requests without a key. Limit those with a key by key, 600 per minute (decided by the user), and send `Retry-After` |
| H3 | Membership only | `role` of `view`, `comment`, or `edit` for each invitation and member, checked in `push_changes` by record type |
| H4 | `/projects/{id}/changes` has the default limit of 2 MiB of the web framework | An own limit of 32 MiB, reported by `/version` or in the error |
| H5 | Requested files are only listed in a pull, and only the requester sees when one is ready, by asking | Events `file_requested` and `file_ready`. Also one for new feedback in galleries |
| H6 | `/s/{token}/renditions/{id}.jpeg` with `immutable` for a year | Part of the hash in the address |
| H7 | `POST /recover` uses the code up and only returns the ID of the key | Return a new recovery code, and let a connected computer create one |
| H8 | `file_cache_ttl_seconds` is between 60 seconds and 30 days, 1 day by default | No expiration, a setting `propagate_file_deletion` (off by default), `delete_files` in changes, and `membership_ended` for former members |
| H9 | A change gets its number before it is stored, and conflicts are checked before the transaction. Two computers that send at the same moment can hide a change from a third one, or replace each other's value without a conflict | Lock the project in the transaction of a push, before the check |
| H10 | A Hub that is told to stop waits for open event streams, which never end. Until it is killed, connected clients hear nothing of its successor | End the streams when the Hub stops |
| H11 | `file_requested` goes to all members except the user who asks. If the photo is on another computer of the same person, that one hears nothing | Send it to all keys except the one that asks. Until then, the app asks every 10 seconds |

Smaller ones that can wait: list and rename collections, change the metadata of a photo, an ID from the client for
photos so that creating them can be repeated, and compacting the log.

## Risks

- **Large files and videos.** The Hub passes on files of up to 512 MiB. Larger ones are listed with the reason and not sent.
  Videos cannot be published, and in projects they are only shared with originals
- **Two catalogs that disagree.** A backup that is restored has an old cursor and an old outbox. It pulls everything
  since then, and sent IDs are recognized. Fields changed on both sides become conflicts, not losses
- **A copied catalog on two computers.** The key is not in the catalog, so the second one needs its own setup
- **The owner of the server can read everything.** There is no encryption between members. The guide and the share
  dialog say it
- **Links in the catalog.** Whoever has the catalog can open the galleries. It has the photos as well
- **Large projects.** The log is never compacted, so joining an old project takes long. Progress is shown

## Tests

- `lumenark-hub`: a small local server, as for the AI providers: each request, 401, 404, 426, 429, broken answers, limits
- `lumenark-services`: two catalogs with a simulated Hub that has the conflict rule of the real one. Random edits, lost
  answers, restarts, and offline times must end in the same state or in conflicts, and never lose an edit
- The key never appears in settings, profiles, backups, logs, or errors
- With the switch off, a listening server gets no connection
- By hand with a real Hub in a container: two computers, setup, publish, invite, conflict
