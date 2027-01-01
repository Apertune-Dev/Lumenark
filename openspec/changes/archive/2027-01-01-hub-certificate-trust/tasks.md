# Tasks: Trusted Certificate of a Hub

## Spec phase

- [x] Proposal, design, and delta specs for the `platform` spec
- [x] ADR-070, amending the certificate consequence of ADR-056, with its row in `docs/decisions/README.md` and the amended status of ADR-056
- [x] AGENTS.md reading table names ADR-070 for the Lumenark Hub task

## 1. Certificate capture in `lumenark-hub`

- [x] Added the direct dependencies `rustls` (0.23, matching reqwest 0.12), `rustls-native-certs`, `x509-parser`, and `sha2`, plus `rcgen` for tests; licenses checked against the Apache-2.0 policy, listed in `docs/dependencies.md`, and `NOTICE` regenerated (`python3 packaging/generate_notices.py`; only `x509-parser` was new to the runtime graph, `rcgen` is dev-only)
- [x] `CertificateInfo` type: subject and issuer common names, validity period, SHA-256 fingerprint as hex
- [x] `TrustedCertificate` type: server origin and SHA-256 fingerprint, with serde
- [x] The reqwest client is built with `use_preconfigured_tls` and a custom `ServerCertVerifier`: native roots first, saved fingerprint for the origin second, capture the offered leaf certificate and reject otherwise. The ring provider matches the one reqwest itself uses (`#[allow(deprecated)]` with the reason, because rustls 0.23.48 deprecates it for missing post-quantum key exchange). Handshake signatures are verified with `rustls::crypto::verify_tls12/13_signature` even for saved certificates. Without any system certificate, only saved fingerprints count (`NoRootAnchors` is not fatal)
- [x] `ConnectionProblem::Certificate` carries the `CertificateInfo` of the offered certificate, boxed so that `HubError` stays small (`result_large_err`); the display text is unchanged
- [x] Tests: 7 unit tests in `certificate/tests.rs` (system CA accepted, saved fingerprint accepted, unknown rejected and captured, different certificate than saved rejected, fingerprint filtering by server, SHA-256 known value, info parsing) and the end-to-end `test_offered_certificate_is_shown_and_can_be_trusted` in `client/tests.rs` against a real TLS server with a self-signed certificate: untrusted fails with the offered certificate in the error, the saved fingerprint connects, a wrong fingerprint or another server's fingerprint does not

## 2. Connection flow in `lumenark-services`

- [x] `HubConnection` receives the saved certificates and passes them to `HubClient::new`
- [x] `check()` and `set_up()` surface the certificate error with its `CertificateInfo` (it travels inside `HubError`; the app routes it to the dialog)
- [x] Tests: proven at the client level by `test_offered_certificate_is_shown_and_can_be_trusted` in `lumenark-hub`, which covers the verifier, the capture, and the error; the services hop is the direct parameter pass, and all services tests pass the list through

## 3. Settings and dialog in `lumenark-app`

- [x] `HubSettings` gains `trusted_certificates`; `test_settings_contain_no_secret` is extended; `test_collaboration_is_not_a_profile_setting` proves settings profiles exclude them (the whole collaboration section is excluded)
- [x] Modal on the Collaboration page: server, subject, issuer, validity period, fingerprint as grouped selectable monospace text with a copy button, warning that trust applies until the certificate changes, buttons to trust and to decline
- [x] Trusting saves the fingerprint, saves the settings, and repeats the failed request; declining shows the current error and saves nothing
- [x] A changed certificate says so in the modal; trusting replaces the saved fingerprint, declining keeps it
- [x] New texts in `crates/lumenark-app/src/locales/en.ftl` and `de.ftl`; the localization tests pass
- [x] Tests: `test_trusting_a_certificate_replaces_the_one_for_the_same_server`, `test_trusted_certificates_survive_saving_the_settings` (serde roundtrip and loading settings from an earlier version without the field), `certificate_changed`

## 4. Documentation

- [x] Rewrote "Encryption and certificates" in `docs/hub.md`: operating-system trust first, explicit trust per certificate with its fingerprint, changed certificates ask again
- [x] Known gap in `docs/roadmap.md`: tried only on Linux (X11 on Xvfb) with a self-signed certificate and without a working keychain; not tried on Windows/macOS, with an OS-trusted certificate, or through the MCP server

## 5. Review

- [x] `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace --all-targets` (26 suites, all pass), `python3 scripts/check_docs.py`
- [x] Try the app with the `try-app` skill against a Hub with a self-signed certificate: 10 scenarios work (dialog with matching fingerprint and nothing sent before the decision, trust saves and proceeds, no dialog after restart, changed certificate asks and replaces, decline saves nothing and asks again after restart, cancel, plain-HTTP refusal, plain-HTTP local without question). One defect found: the validity row leaked the raw key `hub-certificate-valid`; fixed in 58f0c5da with an own label message, a `debug_assert` in `Localizer::text()`, and a test; re-verified in the running app. Not reachable in that sandbox (no keychain, so setup fails before TLS): trusting mid-setup with an entered code, and trusting while a watch syncs — both are manual checks in `docs/release-checklist.md`
- [x] Review with the `review-change` skill by an agent that did not write the change, two rounds: round 1 found the foreign commits on the branch (rebased onto origin/main), 26 wrong ADR-069 references (corrected to ADR-070), the running watch keeping the old fingerprint (the trust branch now stops it), and the setup form losing the entered code (trust now repeats the setup); round 2 verified all fixes and asked for proof or documentation of the two corrected behaviors, which are named as untried in the pull request and covered by the checklist line
