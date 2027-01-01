# Proposal: Trusted Certificate of a Hub

**Status: draft**

## Why

Lumenark only connects to a Hub over HTTPS and today trusts exactly the
certificates that the operating system trusts (ADR-056). A Hub at home or in a
small office usually has a self-signed certificate or one from its own
certificate authority, so connecting fails with "This computer does not trust
the certificate of …" and the only way forward is to install the certificate
in the operating system. That is difficult for users who do not administer
their system, and impossible on systems where they may not change the trust
store.

The user should be able to look at the certificate the Hub offers, decide
whether to trust it, and have that decision remembered, the way SSH remembers
the host key of a server after the first connection.

This changes a binding rule: the `platform` spec requirement "Encrypted
Connection" says the application "SHALL NOT offer to ignore invalid
certificates", and `docs/hub.md` tells users there is no switch to ignore
certificates. This proposal replaces that rule with explicit, informed trust
per certificate (see ADR-070), it does not silently deviate from it.

## What Changes

1. **Certificate details on rejection** — when the certificate of a Hub is
   trusted neither by the operating system nor by the user, the application
   shows the offered certificate before connecting: the server, the subject
   and issuer, the validity period, and the SHA-256 fingerprint. Nothing is
   sent to the server, including the key of this computer, before the user
   decides.
2. **Trust or decline** — the user can trust the certificate or decline.
   Declining changes nothing: the connection fails with the current error
   message. Trusting saves the SHA-256 fingerprint of the certificate for that
   server origin in the settings, so the certificate is accepted after a
   restart without asking again.
3. **Changed certificates ask again** — if the server later presents a
   different certificate that is neither trusted by the operating system nor
   saved, the application says that the certificate has changed and asks
   again. Trusting replaces the saved fingerprint, declining keeps the old one.
4. **No change for trusted certificates** — certificates the operating system
   trusts connect as today, without a question. A Hub on the same computer
   over plain HTTP is unchanged. Settings profiles contain neither the saved
   certificates nor changes to them, like the address and the key.

## Impact

- **Specs:** modifies the requirement "Encrypted Connection" and adds the
  requirement "Trusted Certificate of a Hub" to the `platform` spec.
- **Decisions:** adds ADR-070, which amends the certificate consequence of
  ADR-056. The operating system trust store remains the first thing checked;
  the saved fingerprint is an additional, explicit trust per server.
- **Security model:** trust on first use, pinned per server origin
  (scheme, host, port) and per leaf certificate. The fingerprint is shown so
  the user can compare it out of band. No silent acceptance, no wildcard, no
  pinning of a certificate authority. The key of this computer is never sent
  before the user has decided.
- **Dependencies:** new direct dependencies of `lumenark-hub` are expected:
  `rustls` and `rustls-native-certs` (to build the client configuration with a
  custom verifier), `x509-parser` (to show subject, issuer, and validity), and
  `sha2` (for the fingerprint). All must be checked against the Apache-2.0
  policy and added to `docs/dependencies.md` with a `NOTICE` entry. See
  `design.md`.
- **Settings:** `HubSettings` gains a list of trusted certificates (server
  origin and fingerprint). A fingerprint is not a secret, so the settings file
  is the right place; the key stays in the keychain (ADR-056).
- **Documentation:** `docs/hub.md` ("Encryption and certificates") must be
  rewritten when this is implemented; it currently says there is no way to
  trust a certificate outside the operating system.
- **Other frontends:** the MCP server uses the same connection code. It has no
  user interface, so it uses the operating system trust and saved
  fingerprints, and never asks a question.
