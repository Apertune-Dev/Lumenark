# Tasks: Content Credentials (C2PA)

## 0. Before the start
- [x] The project owner decides the four points in `design.md`
- [x] ADR: what is signed, with whose key, and that nothing is asked on the internet for checking (ADR-065)
- [ ] Use the newest release of `c2pa` from crates.io, and repeat the tests of `design.md` with it
- [ ] `docs/dependencies.md`, `NOTICE`, and `deny.toml`, with the reason and the end of the exception
- [ ] Measure how much larger the app gets, and how much longer builds take

## 1. See credentials
- [ ] Read them in `lumenark-services`, with own types, limits for the size, and without connections
- [ ] Trust lists with their date and license, and a script that updates them for a release
- [ ] Setting for updating the lists, off by default, with "Update now", the date, and the last problem
- [ ] Download with HTTPS only, limits, and a check before a list is used. Tests with a local server: damaged, too large, and
  interrupted lists, a signer that was taken off, and no request while the setting is off
- [ ] The states of `design.md`, also for credentials of earlier versions
- [ ] Info panel and window with the details, in the background
- [ ] Damaged, very large, and misleading credentials as tests
- [ ] Export tab and report: number of photos whose credentials are not kept
- [ ] Try files of real cameras and other programs, and note which ones

## 2. Certificate
- [ ] Part 1 was released, and users asked for signing
- [ ] Choose certificate and key, check them, and explain each reason for a refusal, such as RSA or an end in the past
- [ ] Key in the keychain, and tests that it is not in profiles, backups, logs, and shared projects
- [ ] Say before whether checking tools will recognize the signer
- [ ] Remove the certificate and its key

## 3. Sign exports
- [ ] Find the names in the standard for all edits, also those of AI and plugins, with a test that finds edits without one
- [ ] Sign as the last step, check the result, and replace an existing file only after that
- [ ] Original with and without credentials, and without them if metadata is left out
- [ ] HDR in JPEG: a correct list of pictures, or no signature with a hint before
- [ ] Export tab, export presets, and the queue after a restart
- [ ] Galleries with their own choice
- [ ] Time stamps with an address of the user
- [ ] Check signed files of each format with a public checking tool

## 4. Finish
- [ ] Merge the specs, archive the change, and update the roadmap and the release checklist
