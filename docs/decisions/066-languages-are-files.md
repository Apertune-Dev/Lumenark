# ADR-066: Languages Are Files That Users Can Add

**Status:** Accepted (decided by project owner)
**Date:** 2026-12

## Context
The texts of the app come from Fluent files, but these were a part of the program. Adding or correcting a language needed a
build. The rules for new languages asked for separate approvals of safety, rights, and quality with a hash for each version
of a file, so that no language was ever added.

## Decision
1. **English is a part of the program.** It is complete, and is used for every text that a language does not have
2. **Every other language is a file next to the program.** All packages contain the folder `locales`
3. **Users have a folder for their own files.** They have precedence over shipped ones
4. **All files are untrusted.** They pass the same safety checks as before. A text that does not fit this version of the app
   is replaced by the English one, and an unsafe file is not used at all
5. **German is the sample.** It is always complete
6. **The project owner accepts a language by merging it.** The tests check the file. A review by somebody who speaks the
   language only changes its label

## Rationale
- **Easy to help:** Translators see their work in the app without tools for developers
- **Robust:** Files from an older or newer version keep working, and the app starts without any files
- **Honest:** The label still says that an AI wrote a language, and if somebody read it

## Alternatives Considered
- **Languages in the program:** Nothing to install, but translators need a build
- **Downloading languages:** The app would connect without need
- **Rejecting files with unknown texts:** Each update of the app would break the files of users

## Consequences
- Packages must install the folder. The release tests check that it is there
- `cargo install` installs only the program, and therefore only English
- Languages from right to left are not offered until the app can show them
