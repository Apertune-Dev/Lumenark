# Tasks: Trusted Certificate of a Hub

## Spec phase

- [x] Proposal, design, and delta specs for the `platform` spec
- [x] ADR-070, amending the certificate consequence of ADR-056, with its row in `docs/decisions/README.md` and the amended status of ADR-056
- [x] AGENTS.md reading table names ADR-070 for the Lumenark Hub task

## 1. Certificate capture in `lumenark-hub`

- [ ] Add the direct dependencies `rustls` (0.23, matching reqwest 0.12), `rustls-native-certs`, `x509-parser`, and `sha2`; check their licenses against the Apache-2.0 policy and add them to `docs/dependencies.md` with `NOTICE` entries
- [ ] `CertificateInfo` type: subject and issuer common names, validity period, DNS names, SHA-256 fingerprint as hex
- [ ] `TrustedCertificate` type: server origin and SHA-256 fingerprint, with serde
- [ ] Build the reqwest client with `use_preconfigured_tls` and a custom `ServerCertVerifier`: native roots first, saved fingerprint for the origin second, capture the offered leaf certificate and reject otherwise
- [ ] `ConnectionProblem::Certificate` carries the `CertificateInfo` of the offered certificate; the display text stays unchanged
- [ ] Tests: a certificate signed by a native root is accepted; a certificate with a saved fingerprint is accepted; an unknown certificate is rejected and its `CertificateInfo` is captured; a different certificate than the saved one is rejected

## 2. Connection flow in `lumenark-services`

- [ ] `HubConnection` receives the saved certificates and passes them to `HubClient::new`
- [ ] `check()` and `set_up()` surface the certificate error with its `CertificateInfo`
- [ ] Tests: the saved fingerprint reaches the client; the certificate error carries the offered certificate

## 3. Settings and dialog in `lumenark-app`

- [ ] `HubSettings` gains `trusted_certificates`; `test_settings_contain_no_secret` is extended; a test proves settings profiles exclude them
- [ ] Modal on the Collaboration page: server, subject, issuer, validity period, fingerprint as grouped selectable monospace text with a copy button, warning that trust applies until the certificate changes, buttons to trust and to decline
- [ ] Trusting saves the fingerprint, saves the settings, and repeats the failed request; declining shows the current error and saves nothing
- [ ] A changed certificate says so in the modal; trusting replaces the saved fingerprint, declining keeps it
- [ ] New texts in `crates/lumenark-app/src/locales/en.ftl` and `de.ftl` (read `docs/translating.md` first)
- [ ] Tests: trusting persists across a restart of the settings; declining saves nothing; a changed certificate replaces the fingerprint only when trusted

## 4. Documentation

- [ ] Rewrite "Encryption and certificates" in `docs/hub.md`: operating-system trust first, explicit trust per certificate with its fingerprint, changed certificates ask again
- [ ] Note the change in `docs/roadmap.md` if it lists known gaps about Hub certificates

## 5. Review

- [ ] `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace --all-targets`, `python3 scripts/check_docs.py`
- [ ] Try the app with the `try-app` skill against a Hub with a self-signed certificate: trust, restart, reconnect; decline; changed certificate
- [ ] Review with the `review-change` skill by an agent that did not write the change
