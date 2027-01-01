# C2PA trust lists

`C2PA-TRUST-LIST.pem` and `C2PA-TSA-TRUST-LIST.pem` are the trust lists of the
[C2PA conformance program](https://opensource.contentauthenticity.org/docs/conformance/trust-lists):
the signers whose Content Credentials the app calls trusted, and the time-stamp
authorities. They are built into the app (`include_str!` in
`crates/lumenark-services/src/credentials.rs`) and shown with their date.

- **License:** [CC BY 4.0](LICENSE-CC-BY-4.0.txt), by the C2PA - Coalition for
  Content Provenance and Authenticity. This applies to the lists only, not to
  Lumenark, which is under Apache-2.0
- **Source:** <https://github.com/c2pa-org/conformance-public/tree/main/trust-list>
- **List issue date of this copy:** 2026-12-21 (signers and time stamps alike),
  downloaded on 2026-12-31
- **Changes:** none, the files are used as published

Update them before a release, and note the new date here and in
`crates/lumenark-services/src/credentials.rs`:

```bash
assets/c2pa/update.sh
```

Users can turn on updates of the lists in the settings (off by default, ADR-065);
downloaded lists are stored next to the settings of the computer and are not
part of this folder. See `docs/dependencies.md` and the Content Credentials
change in `openspec/changes/content-credentials/`.
