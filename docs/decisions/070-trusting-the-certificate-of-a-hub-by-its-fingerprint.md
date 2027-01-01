# ADR-070: The User Can Trust the Certificate of a Hub by Its Fingerprint

**Status:** Accepted (requested by project owner), amends ADR-056 (certificate consequence)
**Date:** 2027-01

## Context
ADR-056 assumes that users who run a Hub at home install its certificate in the operating system, and the
`platform` spec requirement "Encrypted Connection" says that the application SHALL NOT offer to ignore invalid
certificates. In practice, a Hub at home or in a small office usually has a self-signed certificate or one from
its own certificate authority, and users who cannot administer their system have no way to connect. The project
owner asked for a way to look at the offered certificate and to trust or decline it, with the decision remembered
after a restart.

## Decision
1. **The operating system trust store stays the first check.** Certificates it trusts connect as before, without
   a question
2. **An untrusted certificate is shown before connecting.** The application shows the server, the subject and
   issuer, the validity period, and the SHA-256 fingerprint of the offered certificate. Nothing is sent,
   including the key of the computer, before the user decides
3. **Trust is explicit and pinned per server origin and leaf certificate.** Trusting saves the SHA-256
   fingerprint for that origin (scheme, host, port) in the settings, and the certificate is accepted after a
   restart without asking. Declining saves nothing
4. **A changed certificate asks again.** A certificate that is trusted neither by the operating system nor saved
   raises the question again, saying that the certificate has changed. Trusting replaces the saved fingerprint,
   declining keeps the old one
5. **The fingerprint is not a secret.** It lives in the settings file, next to the server address, not in the
   keychain. Settings profiles contain neither it nor changes to it, like the address and the key
6. **Frontends without a user interface never ask.** The MCP server uses the operating system trust and the saved
   fingerprints, and fails with the certificate error otherwise

## Rationale
- Trust on first use, as SSH does with host keys, lets users connect to their own Hub without administering the
  system, while the shown fingerprint allows an out-of-band check
- Pinning the leaf certificate, not a certificate authority, means a renewed certificate is seen by the user
  instead of being silently accepted
- Nothing is sent before the decision, so declining costs nothing and the key never reaches an untrusted server

## Alternatives Considered
- **Operating-system trust only (ADR-056 as written):** Excludes users who cannot change the trust store of their
  system
- **Accept any certificate after a one-time warning:** No persistence and no identity check; a man in the middle
  would be accepted with the same click
- **Pin the certificate authority:** A replaced certificate would be accepted silently
- **Save the fingerprint in the keychain or the catalog:** The keychain is for secrets, and the catalog belongs
  to a library, not to this computer

## Consequences
- Users should compare the fingerprint out of band for the trust to mean anything; the dialog says so
- A renewed Hub certificate interrupts syncing until the user trusts it again. This is intended
- The `platform` spec requirement "Encrypted Connection" is modified, and "Trusted Certificate of a Hub" is
  added (change `hub-certificate-trust`)
- `docs/hub.md` ("Encryption and certificates") must be rewritten when this is implemented
