# ADR-056: Photos Can Be Shared Through a Lumenark Hub That the User Chose

**Status:** Accepted, amended by ADR-070 (the user can trust the certificate of a Hub by its fingerprint)
**Date:** 2026-12

## Context
Users want to show photos to clients, and to work on a project from several computers or with others. Until now, photos
only leave the computer for a hosted AI provider. [Lumenark Hub](https://github.com/Apertune-Dev/Lumenark-Hub) is a server
that users run themselves, with galleries and a log of changes for projects.

## Decision
1. **The Hub is optional and off by default.** While it is off, there are no connections to it. The catalog of each computer
   stays complete, so nothing that works today needs a Hub
2. **Only what the user published or shared is sent.** Assistants cannot publish or share
3. **The key of the computer is only in the keychain**, belongs to one server, and is never sent without encryption, except
   to this computer. This is the rule of ADR-054
4. **Published photos are normal exports**, with the watermark and the choice of metadata
5. **Feedback of visitors is separate from the user's data** until they take over a value
6. **The sync never decides about conflicts, and never deletes photos that the user added.** Edits of others are steps in the
   history. Files from others are copies in a folder of their own and are kept. Another member can only delete them if the
   owner of the project turned on *Delete files for everyone*
7. **An edit graph is synced as a whole**, with its version. Edits of a newer version are kept and not replaced

## Rationale
A server of the user keeps the photos under their control, and the project does not need to run a service. With complete
catalogs, a lost connection or a closed Hub never costs work. Whole edit graphs avoid mixtures of two edits that nobody
has seen.

## Alternatives Considered
- **Sync the catalog file with a cloud folder:** Two computers that write to it damage it, and it cannot share one project
- **Only sidecars in a shared folder:** Works without a server, but has no galleries, no immediate updates, and no
  detection of conflicts
- **Merge edits automatically (CRDT):** Convenient, but the result can be a picture that neither person made
- **Ready services of others:** Need an account, and the photos are with a company

## Consequences
- The rule in AGENTS.md that photos are only sent to AI providers must name the Hub as well
- Whoever runs the Hub can read what is shared. There is no encryption between members
- Users who want a Hub at home need a certificate for it
- The payloads in the change log become a format that must stay readable, like the edit graph
