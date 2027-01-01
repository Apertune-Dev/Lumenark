# Design: Trusted Certificate of a Hub

## How other applications do it

| Application | Mechanism | Property |
|---|---|---|
| SSH | Trust on first use: the host key fingerprint is shown, the user compares it out of band, and it is pinned in `known_hosts` | Explicit, persisted, per host; a changed key warns loudly |
| Syncthing | Device IDs are certificate fingerprints; a new device is accepted by the user and then pinned | Explicit, persisted, per device |
| Browsers | Exception per certificate after showing issuer and fingerprint | Explicit, persisted, but easy to click through |
| Lumenark today | Only the trust store of the operating system | No way to connect to a Hub with its own certificate authority without administering the system |

This change follows the SSH model: show the fingerprint, let the user decide,
pin the certificate per server, and ask again loudly when it changes.

## Capturing the offered certificate

`reqwest` 0.12 with the `rustls-tls` feature verifies certificates inside
rustls, so a failed handshake does not expose the certificate through reqwest.
The client is therefore built with `ClientBuilder::use_preconfigured_tls` and a
`rustls::ClientConfig` of its own, whose `ServerCertVerifier` is custom:

1. **Operating system trust first.** The verifier wraps a
   `WebPkiServerVerifier` built from the native roots (`rustls-native-certs`),
   which keeps the current behavior exactly: `tls_built_in_webpki_certs(false)`
   today means the bundled WebPKI roots are not used, only the system store.
2. **Saved fingerprint second.** If WebPKI verification fails, the SHA-256
   fingerprint of the leaf certificate is compared with the fingerprints saved
   for this server origin. A match is accepted.
3. **Capture and reject otherwise.** The leaf certificate (DER) is parsed and
   stored in a shared slot (`Arc<Mutex<Option<CertificateInfo>>>`) that
   `HubClient` reads after the failed request, and the verifier returns an
   error so the handshake fails. Nothing is sent at the HTTP layer; the TLS
   handshake itself only carries what any client sends.

The rustls version must match the one reqwest 0.12 uses (rustls 0.23), so the
preconfigured client config type fits.

## Types

- `CertificateInfo` in `lumenark-hub`: subject common name, issuer common
  name, validity period (`not_before`, `not_after`), DNS names of the subject
  alternative names, and the SHA-256 fingerprint as hexadecimal text. Parsed
  from the DER with `x509-parser`; the fingerprint with `sha2`.
- `TrustedCertificate` in `lumenark-hub` (serde, no I/O of its own): the
  server origin (scheme, host, port, like `HubAddress::origin()`) and the
  SHA-256 fingerprint of the leaf certificate. Pinning the leaf certificate,
  not a CA, means a renewed certificate asks again instead of being silently
  accepted.
- `ConnectionProblem::Certificate` gains the `CertificateInfo` of the offered
  certificate (`Option`, because a failure can also happen before a
  certificate is seen). The display text stays as it is today.
- `HubSettings` in `lumenark-app` gains `trusted_certificates: Vec<TrustedCertificate>`.
  The existing test `test_settings_contain_no_secret` lists the settings keys
  and must be extended; a fingerprint is not a secret, like the server address.

## Flow

- `HubConnection` (services) receives the saved certificates next to the
  address and the key store, and passes them to `HubClient::new`, which hands
  them to the verifier. All frontends (app, MCP server) go through this path.
- The app maps `HubError::Connection { problem: Certificate { .. } }` with a
  `CertificateInfo` to a modal on the Collaboration page, next to the existing
  questions. The modal shows the server, subject, issuer, validity period, and
  the fingerprint as grouped monospace text that can be selected and copied,
  with a warning that trusting applies to this server until the certificate
  changes, and the buttons "Trust certificate" and "Cancel".
- Trusting saves the `TrustedCertificate`, saves the settings, and repeats the
  request that failed. Declining shows the current error message and saves
  nothing.
- When the offered certificate differs from the saved one, the modal says that
  the certificate has changed. Trusting replaces the saved fingerprint for
  that origin; declining keeps the old one.
- The MCP server has no user interface: it uses the operating system trust and
  the saved fingerprints, and reports the certificate error otherwise. It never
  asks and never saves.

## New dependencies

Direct dependencies of `lumenark-hub`, all to be checked against the
Apache-2.0 policy and listed in `docs/dependencies.md` with `NOTICE` entries:

- `rustls` 0.23 (Apache-2.0 OR ISC OR MIT) and `rustls-native-certs`
  (Apache-2.0 OR ISC OR MIT) — the custom verifier and the system roots.
  `rustls-native-certs` is already used transitively through reqwest.
- `x509-parser` (MIT OR Apache-2.0) — subject, issuer, validity, and SANs of
  the offered certificate.
- `sha2` (MIT OR Apache-2.0) — the SHA-256 fingerprint.

## Alternatives Considered

- **Keep operating-system trust only (status quo):** Works, but excludes users
  who cannot administer their system, and is the rule this change replaces
  (ADR-070).
- **Accept any certificate after a one-time warning:** No persistence and no
  identity check; a man in the middle would be accepted after the same click.
- **Pin the certificate authority instead of the leaf certificate:** A
  renewed or replaced certificate would be accepted silently, which hides
  exactly the change the user should see.
- **Save the fingerprint in the keychain:** The keychain is for secrets (the
  key of the computer, ADR-054/056). A fingerprint is public information and
  belongs in the settings, next to the server address.
- **Save the trust in the catalog:** The catalog belongs to a library, not to
  this computer; the Hub settings live in the settings file.

## Consequences

- Users must compare the fingerprint out of band (on the Hub, or with the
  person who runs it) for the trust to mean anything; the dialog says so.
- A renewed Hub certificate interrupts syncing until the user trusts it again.
  This is intended: a silent swap would defeat the pin.
- `docs/hub.md` ("Encryption and certificates") must be rewritten during
  implementation; it currently states that there is no way to trust a
  certificate outside the operating system.
- Settings profiles must exclude the saved certificates, like the address and
  the key; this needs a test.
