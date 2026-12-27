# ADR-054: Hosted AI Providers Use Our Own Requests, and Keys Stay in the Keychain

**Status:** Accepted
**Date:** 2026-12

## Context
Users can already get keywords from Ollama on their own computer. Not everybody has a computer that can run such models, so
Mistral AI, Anthropic Claude, and servers with the interface of OpenAI should work as well. For that, photos leave the
computer, and the app has to keep an API key that costs money if others get it.

## Decision
1. **Hosted providers are normal providers** (ADR-010). They get the same reduced photos as Ollama, without metadata, and only
   when the user asks for keywords. Ollama stays the local choice, and the default is off
2. **Keys are only in the keychain of the operating system**: Keychain on macOS, Credential Manager on Windows, and the Secret
   Service on Linux. Without one, a key is kept in memory until the app is closed. It is never written to a file, a log, a
   message, a backup, or a settings profile. The settings only contain where it is
3. **A key and a permission belong to one server.** After the address was changed, for example by an imported settings
   profile, the user must enter the key and allow sending photos again. The app does not follow redirects
4. **A key is never sent without encryption**, except to this computer
5. **The requests are written with `reqwest`**, like those for Ollama, and not with the libraries of the providers

## Rationale
One request per photo and a list of models is all that is needed, and it is almost the same for all providers. Canceling, limits,
redirects, and error messages then work the same everywhere, and tests can use a small local server.

## Alternatives Considered
- **The Rust library of Anthropic (`anthropic`):** Official, but a beta with frequent changes. It would bring a second version of
  `reqwest` and a cryptography library in C, for one of three providers. Worth another look if the app needs long conversations or
  tools
- **`keyring` with its usual parts:** Uses `zbus` 5 on Linux, which another program can cut off (RUSTSEC-2026-0724). We use its parts
  directly (`keyring-core` and one store for each system), with the fixed `zbus` 6.9
- **An encrypted file for keys:** The app would need a password for it, or could only hide the key

## Consequences
- Linux builds contain two versions of `zbus` until `accesskit` uses version 6
- On Linux without a keychain service, users enter the key after every start
- The model names that the app suggests become outdated and must be checked before each release
