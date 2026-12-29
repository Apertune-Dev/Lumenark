# ADR-065: Content Credentials Are Checked Offline, and Signed Only with a Key of the User

**Status:** Accepted (decided by project owner)
**Date:** 2026-12

## Context
Photos can contain signed information about their origin and edits (C2PA). Showing it needs a library, a list of trusted
signers, and answers about revoked certificates. Signing needs a key, and checking tools only recognize those of products that
C2PA approved. The source of Lumenark is public, so it cannot keep a secret.

## Decision
1. **The released `c2pa` crate reads and writes credentials,** without its features for connections. Only one module of
   `lumenark-services` knows it
2. **Checking never uses the internet.** The app does not ask whether a certificate was revoked, and does not open
   addresses in a photo
3. **The list of trusted signers is a part of each release.** If the user turns it on in the settings, the app also downloads
   newer lists of C2PA. This is off by default, happens independently of photos, and sends nothing about them
4. **The app never says that a photo is real.** It says who signed it, and if that signer is known
5. **Exports are only signed with a certificate of the user.** The app contains no key, and creates no certificates
6. **No RSA keys for signing.** `rsa` 0.9 can reveal them. It is accepted for checking, which needs only public keys
7. **Credentials of the original are left out** of a signed export if the user leaves out any metadata

## Rationale
- **Private:** Nobody learns which photos somebody looks at, also if lists are downloaded
- **Honest:** A key in a public program would let everybody sign as Lumenark
- **No surprises:** Credentials can contain a location, or a picture from before a crop

## Alternatives Considered
- **Always downloading the list of signers:** The app would connect without being asked
- **Never downloading it:** New signers would be unknown until the next release, also for users who accept the connection
- **OpenSSL instead of `rsa`:** A C library that all installers would have to contain
- **Certificates made by the app:** Everybody can make one with any name, so they prove nothing

## Consequences
- Without the setting, new signers are unknown until the user updates the app
- Revoked certificates are not noticed, except if their issuer is taken off the list
- The lists are not signed. The app relies on the encrypted connection to the place where C2PA publishes them
- `deny.toml` has an exception for RUSTSEC-2023-0071 until `c2pa` uses a corrected `rsa`
- Public checking tools do not recognize most users who sign. Changing that needs an approval by C2PA and a service for
  certificates, and another decision
