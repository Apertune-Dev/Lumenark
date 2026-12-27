# Proposal: Lumenark Hub

**Status: proposed.** The questions about permissions, files, and encryption are decided (see [Decisions](#decisions)).

## Summary

Connect Lumenark to a [Lumenark Hub](https://github.com/Apertune-Dev/Lumenark-Hub), a server that users run
themselves. It adds two things, both off until the user turns them on:

- **Galleries:** publish photos from the Export module, with the usual size, metadata, and watermark, and get a
  link for clients. The user decides what visitors may do, and what of it comes back into Lumenark.
- **Shared projects:** mark a project for collaboration, or join one that somebody else shares. New photos and edits
  appear on the other computers right away. An icon marks these projects.

## Why

Reviews with clients and work on two computers currently need exported files, sidecars, and a third-party service.
The Hub already has the server for this. What is missing is the client, and the Hub leaves these parts to Lumenark:
the connection settings, publishing, the sync client, and the dialog for conflicts.

Lumenark stays local-first. Without a Hub nothing changes, and with one the catalog of each computer remains complete
and usable offline.

## What Changes

1. **Connection** (Settings → Collaboration): a switch, the server address, an optional port, and setup as the first
   computer, as another computer of the same person, or with a recovery code
2. **Publish to a gallery** as a destination of the Export module, with a question about permissions and an expiration
3. **Feedback of visitors** in the Library, separate from the user's own ratings, labels, and comments until adopted
4. **Shared projects:** share, invite, join, leave, and stop sharing
5. **Sync** of photos, edits, and metadata in the background, with an offline queue and live updates
6. **Conflicts** are decided by the user, one by one or all at once
7. **Status icons** for shared projects in the sidebar

## Decisions

- **Permissions (decided by the user).** Members of projects: *View*, *Comment and rate*, or *Edit*, as soon as the Hub
  supports it (H3). Visitors of galleries: *View*, *Comment*, or *Comment and rate*, and never *Edit*
- **Files (decided by the user).** Shared projects send the original files by default. Whoever shares sees this in the dialog
  and can choose previews instead. Galleries only get reduced pictures, with the watermark if one is set
- **Received files are kept (decided by the user).** They have no expiration. Only if the owner turns on *Delete files for
  everyone* does removing a photo also delete the received files on other computers. Whoever has no access any more can
  delete what they received
- **Encryption (decided by the user).** HTTPS only, except for a Hub on the same computer
- **Changes in the Hub (decided by the user).** They are written as a proposal for the Hub's repository
- **Off means off.** While the switch is off, Lumenark makes no connection to the Hub and shows no Hub functions
  outside of the settings. Turning it off keeps the shared projects and everything in them on this computer
- **A new ADR** ([ADR-056](../../../../docs/decisions/056-sharing-through-a-lumenark-hub.md)) allows sending photos to a
  Hub, because the present rule only allows hosted AI providers. Only what the user published or shared is sent
- **The key of this computer is only in the keychain** (like ADR-054), and never sent without encryption, except to
  this computer
- **Published photos are ordinary exports.** They use the same code as files, so watermarks cannot be forgotten
- **Visitors never change the user's data.** Their stars, colors, and comments are shown next to it (Hub ADR-007)
- **Joining never changes photos that are already in the library.** A photo that is there gets a virtual copy
- **Nothing is overwritten silently.** Conflicting edits wait for a decision, and the replaced ones stay in the history
- **The app does the sync, not the MCP server.** Assistants cannot publish or share. Edits that they make in a shared
  project are synced like all others, because the user shared the project

## What the Hub must change first

The Hub was checked at version `4d38b7a`. These points cannot be solved in Lumenark. Details and proposals are in the
[design](design.md#changes-needed-in-the-hub).

| # | Problem | Blocks |
|---|---|---|
| H1 | Another person cannot get a key. Keys come from the first setup, or from pairing, which gives all rights of the owner | Working with other people |
| H2 | 10 requests per minute for each address, and for everyone together behind a proxy. Publishing one photo needs 2 | "Right away", and large galleries |
| H3 | Members of a project have no permission levels. Everyone can change everything | Permissions in projects |
| H4 | Changes are limited to 2 MiB per request, and painted masks can be larger | Some edits |
| H5 | Members are not told when a file was requested or is ready | Fast delivery of photos |
| H6 | A replaced gallery photo keeps its address, which browsers store for a year | Updating published photos |
| H7 | The recovery code works once, and there is no way to get another | Losing all computers a second time |
| H8 | Received files must be deleted after 30 days at most, and there is no setting for deleting them for everyone | Keeping originals, and *Delete files for everyone* |

Without them, galleries work (slowly for many photos), and so do projects on several computers of **one** person.

## Scope Boundary

- No server that the project runs, and no account at Lumenark
- No editing by visitors of a gallery. They can only view, comment, rate, and mark colors
- No merging inside one photo's edits. Two people who edit the same photo at the same time get a conflict
- No live cursors, chat, or view of what others are doing
- No sync of the whole library, or of folders that are not projects
- No videos in galleries
- No Hub tools for MCP
- Looks, camera profiles, and plugins that an edit uses are not sent. They are shown as missing, as today

## Impact

- **New crate:** `lumenark-hub` (requests and types, without catalog or UI). It is approved with this change
- **Dependencies:** probably none. Own certificates need another feature of `reqwest` (see the design)
- **Catalog:** new tables and triggers, appended as migrations
- **Specs:** `platform`, `export`, `library`, `ui-framework`
- **Docs:** AGENTS.md ("Never send photos anywhere"), `docs/vision.md`, `docs/architecture.md`, a guide `docs/hub.md`
