# Proposal: Content Credentials (C2PA)

**Status:** accepted by the project owner, with the decisions in `design.md`. Part 2 waits for the release of part 1.

## Why

- More and more cameras and editors store signed information in photos about where they come from and what was changed.
  C2PA is the open standard for it, and it is shown to people as "Content Credentials".
- Lumenark does not show this information. An export loses it without saying so, because the photo is written as a
  new file.
- Photographers who deliver to agencies and news media are asked how a photo was made, and whether AI was used.

## What changes

1. **See credentials:** the information of a photo shows who signed it, with which device or program, what was changed, and
   whether the file was changed afterwards. The list of known signers comes with the app, and users can turn on updates for it
2. **Know what gets lost:** the Export tab says if photos have credentials that the export does not keep
3. **Sign exports:** users who have a certificate can sign their exports. The credentials say what kinds of edits were made,
   and whether AI was used. This is off by default
4. **Keep the history:** a signed export contains the credentials of the original, unless this would reveal metadata that the
   user left out

Part 1 is points 1 and 2, needs no certificate, and is useful alone. Part 2 is points 3 and 4.

## Out of scope

- **A signature of Lumenark that every checking tool recognizes.** It needs an approval of the app by C2PA, a contract, and a
  service that gives out certificates. `design.md` says what is needed, so that it can be decided later
- Creating certificates in the app. Nobody would recognize them, and they would look more trustworthy than they are
- A verified identity of a person (CAWG)
- Invisible watermarks that find credentials again after a website removed them
- Finding out whether a photo was made with AI. Credentials only say what somebody signed
- Signing files that are copied unchanged, such as DNG exports. Files next to photos that contain the credentials
- Signing and checking by assistants (MCP)

## Impact

- **Specs:** `library`, `export`, and `platform`
- **Decisions:** ADR-065 about checking without a connection, and whose key signs
- **Dependencies:** `c2pa` from crates.io (MIT OR Apache-2.0), with about 100 more crates, and the trust list of C2PA
  (CC BY 4.0). One of the crates needs an exception in `deny.toml`. See `design.md`
- **Catalog:** none. Credentials are read from the file when they are shown
- **Privacy:** nothing is sent for checking. Updates of the list of signers are off by default, and say nothing about photos. A signature shows who made a photo, so each user decides about it
