# Tasks: Lumenark Hub

Each part is one pull request. Parts 1 to 4 work with the Hub as it is. Parts 5 and 6 need changes there.

## 0. Before starting

- [x] Answer D2 (permissions of members and visitors)
- [ ] Answer D1, D3, and D4 in the proposal and update the specs
- [ ] Accept ADR-056
- [ ] Propose H1 to H7 in the repository of the Hub

## 1. Connection

- [ ] Crate `lumenark-hub`: address, version, errors, limits, setup requests, and tests with a local server
- [ ] Certificates of the operating system, with `docs/dependencies.md` and `NOTICE` if a crate is added
- [ ] Key in the keychain, sharing the code for AI keys
- [ ] Settings → Collaboration: switch, server, port, test, setup, recovery code, computers, pairing code, disconnect
- [ ] Leave the Hub out of settings profiles, and test that the key is in no file
- [ ] Update "Never send photos anywhere" in AGENTS.md and `docs/vision.md`, and add `docs/hub.md`

## 2. Publish to a gallery

- [ ] Export into memory with the same steps as files, including the watermark
- [ ] Tables and a queue that survives a restart, with waiting for 429
- [ ] Destination in the Export module, and the dialog for permissions, feedback, end, and metadata
- [ ] Galleries: list, copy the link, change permissions and end, take a photo out, end the link
- [ ] Test that metadata and location that were not chosen are neither in the request nor in the file

## 3. Feedback of visitors

- [ ] Get and store it, and mark what is new
- [ ] Show it in the comment thread and next to stars and colors, and adopt single values with undo
- [ ] Hide contributions of visitors
- [ ] Test that sidecars and exports do not contain it

## 4. Shared projects on the user's own computers

- [ ] Record types, `hub_records`, `hub_dirty` with triggers, `hub_outbox`, and `hub_conflicts`
- [ ] Sync in the order of the design, events, offline, and restart
- [ ] Apply edits through the history, and reload the open photo
- [ ] Dialog for conflicts, one or all
- [ ] Share a project, join it from a list, stop sharing
- [ ] Previews and originals through file requests, with the folder for files of others
- [ ] Icons in the sidebar
- [ ] Test random edits of two catalogs against a simulated Hub

## 5. Other people (needs H1, H2, and H3)

- [ ] Invitation codes, and setup with an invitation
- [ ] Permissions of members, also for functions that are not available with them
- [ ] List and remove members, and leave a project

## 6. Faster files (needs H4 and H5)

- [ ] Events for requested and ready files, and for feedback
- [ ] Larger changes for painted masks

## 7. Finish

- [ ] Checks by hand in `docs/release-checklist.md`, known gaps in `docs/roadmap.md`
- [ ] Update `docs/architecture.md` and the reading table in AGENTS.md
- [ ] Merge the specs and archive the change
