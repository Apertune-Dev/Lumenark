# Design: Content Credentials (C2PA)

## What the standard needs

| Part | Situation |
|---|---|
| Definitions | Public and free ([C2PA 2.4](https://c2pa.org/specifications/specifications/2.4/specs/C2PA_Specification.html)) |
| Server | Not needed. The credentials are in the photo |
| Library | [`c2pa`](https://github.com/contentauth/c2pa-rs) of the Content Authenticity Initiative, in Rust |
| Time stamp | Optional, from a service on the internet. Without it, a signature cannot be shown to be older than the end of the certificate |
| Certificate | Anyone can sign, but checking tools only recognize signers whose certificate comes from the trust list of C2PA |

## The library

**Version.** The release on crates.io, which comes from the branch `stable`. The branch `main` is under development and not
published, so neither its code nor its documentation counts for this change. The two differ: `main` can read credentials in Sony
ARW and Nikon NEF files, and 0.92.10 does not list them. They follow with the release that supports them.

**Features.** Without the default ones, and with `rust_native_crypto`. OpenSSL is not needed then, and the library contains no
program code for connections, so it cannot load something from an address that a photo names.

**Tried** on 2026-12-29 with 0.92.10, a separate program, and certificates made for the test:

| Test | Result |
|---|---|
| Sign JPEG, PNG, TIFF, WebP, and AVIF | Works, and each file is about 4 KB larger |
| Certificate that is not on the trust list | "Valid", with the note that the signer is not trusted |
| The same, after adding its root to the trusted ones | "Trusted" |
| One changed byte in the photo | "Invalid" |
| Certificate that is signed by itself | Accepted, and as untrusted as the others. The documentation says that it is not allowed |
| Original with credentials | Both are in the export, which is about 10 KB larger |
| Original that was changed after it was signed | Can be used, and the export itself is valid. The app must look at the state of the original as well |
| Sony ARW without credentials as original | Works. There was no RAW file with credentials to try |
| JPEG with a second picture, as in exports with HDR | The second picture is found, but the list of pictures (MPF) has a wrong length for the first one |

**HDR.** The last line must be solved before such files are signed: the length has to be right after signing, and a signed file
cannot be corrected later. If that is not possible, HDR exports as JPEG are not signed, and the app says so before.

**Dependencies.** The workspace gets about 100 more crates. All have licenses that the project allows. `cargo deny` stops at one
of them: `rsa` 0.9 can reveal a private key by the time that its calculations take
([RUSTSEC-2023-0071](https://rustsec.org/advisories/RUSTSEC-2023-0071)), and `c2pa` does not allow the corrected version yet.
Checking a signature uses only public keys, so it is not affected. That is why this app would never sign with RSA keys,
only with ECDSA (P-256, P-384, P-521) and Ed25519, and why the exception in `deny.toml` is acceptable. It ends when `c2pa`
uses `rsa` 0.10.

**Size.** A program that only signs and reads has about 13 MB as a release build. In the app it is less, because it has some of the crates
already.

The library is a beta, and changes that break something come about every two months. Only one module uses it, in
`lumenark-services`, with types of its own.

## Part 1: See credentials

- They are read in the background when the information of a photo is shown, and not during an import, so that imports
  stay as fast as they are. Nothing is stored in the catalog
- A mark in the info panel, and a window with the details: signer, time, device or program, edits, use of AI, and earlier
  versions
- Everything in the file comes from somebody else. Texts are shown as plain text with a limited length, and links are not
  opened. The size that is read is limited

| State | Text |
|---|---|
| Signature fits, and signer is on the trust list | "Signed by …" |
| Signature fits, but signer is not on it | "Signed by an unknown signer", with the name that it gives |
| Photo or credentials were changed afterwards | "Changed after it was signed" |
| Cannot be read | "The credentials cannot be read" |
| None | Nothing. Most photos have none, and that does not mean that something is wrong |

The app never says "real" or "authentic". A signature says who signed, and not that the content is true.

**Trust list.** The app contains the trust list of C2PA and its list for time stamps, from the time of its release, and shows
their date. "Update the list of signers" in the settings gets newer ones, see below. Older credentials were signed with certificates of an earlier list, which was closed at the start of 2026. They are
shown as "unknown signer". Whether a certificate was revoked is not asked, because this would tell its issuer which photos
somebody looks at.

**Updating the lists.** This is off by default, because the app should not connect without being asked.

- If it is on, the app downloads both lists when they are older than a week, and when the user presses "Update now". This
  happens in the background, and never because a photo is shown
- They come from the address where C2PA publishes them, only with HTTPS. The settings name this place. The request contains
  nothing about photos, the user, or the library, but the server sees the address of the computer, as with every download
- A new list is checked before it is used: its size, and that all entries are certificates. It replaces the old one
  completely, so that signers that were taken off are not trusted any more. If something fails, the old list stays, and
  the settings say so
- The app uses the newest list that it has, no matter if it is from the release or downloaded. Turning the setting off stops
  the downloads, and goes back to the list of the release
- Downloaded lists are next to the settings of this computer. A settings profile does not contain them, and does not turn the
  setting on, so that another person's profile does not cause connections
- `lumenark-services` downloads them with `reqwest`, which the app has already. `c2pa` still gets no features for connections

**Export.** The Export tab says how many of the photos have credentials that will not be in the exports, and the
report says it again. DNG exports are copies, so they keep them.

## Part 2: Sign exports

**The certificate.** The user chooses files with a certificate and its key in the settings. The app checks them, shows the name,
issuer, and end, and says whether checking tools will recognize the signer.

- The key goes to the keychain, like keys for AI providers. Without a keychain, it is only kept until the app is closed. The
  file that was chosen is not changed, and the app says that it still contains the key
- Settings profiles, backups, logs, and shared projects contain neither the key nor the certificate
- No key is a part of the app. Its source is public, so anybody could sign as Lumenark with it

**What is signed.** "Sign with Content Credentials" is a choice in the Export tab and in export presets.

| In the credentials | Not in them |
|---|---|
| Lumenark and its version | Values of sliders, masks, and layers |
| Kinds of edits, for example color, crop, repair, size, watermark | Names of files, folders, projects, and people in the photo |
| Edits that use AI | Keywords, ratings, comments, location |
| The original, with its credentials if it has some | Pictures of earlier versions made by this app |

- The list of edits comes from the edits that are active in the export. An edit without a fitting name in the standard is
  "edited", and nothing is left out silently
- If the original has no credentials, the app only says that a photo was opened. It does **not** claim that a camera made it,
  because it cannot know that
- Edits by AI are masks of people and the sky, noise removal, and enlargement. The first only chooses where something changes, the others change
  the photo. The standard has different names for these, and which ones fit is found out before the implementation

**Credentials of the original.** They can contain a location, names, and a small picture of the photo before it was cropped or
repaired. If the user leaves out any metadata, they are therefore not included, and the app says so. Taking single parts
out of them can follow later.

**Order.** Signing is the last step, after size, sharpening, watermark, and metadata. The new file is written next to its place,
signed, checked, and only then moved there. If signing fails, the photo is reported as failed. It is not written without a signature,
because the user would not notice.

**Galleries.** Published photos can be signed too, but with a choice of their own that is off for each new gallery: the
certificate can show the name of the photographer to visitors.

**Time stamps.** They need a service on the internet, which gets a hash and not the photo, but learns when and from where
somebody signs. They are off, and the user enters the address of a service. Without them, the app says that signatures can only be
checked until the certificate ends.

## Later: a signature that everybody recognizes

Certificates on the trust list only go to products that passed the
[conformance program](https://opensource.contentauthenticity.org/docs/conformance/), and not to a photographer. According to the
[requirements](https://github.com/c2pa-org/conformance-public/blob/main/docs/v0.2/C2PA%20Generator%20Product%20Security%20Requirements.md)
(version 0.2) and the
[certificate policy](https://github.com/c2pa-org/conformance-public/blob/main/docs/v0.2/C2PA%20Certificate%20Policy.md):

- Somebody applies for Lumenark, describes its security, and signs a contract with C2PA
- Each installation gets its own certificate, or a service signs for all of them. Programs must not contain a secret for
  getting certificates, so both need a server that somebody runs and pays for
- Certificates are valid for up to 366 days, and those with the higher level of security for up to 90
- Builds that others make from the source are not the approved product

Until then, certificates that most users can get lead to "unknown signer" in public checking tools. This is the main limit of
part 2, and the settings must say it before somebody buys a certificate.

## Alternatives

| Alternative | Why not |
|---|---|
| Own implementation of the standard | Large, and mistakes would be hard to notice in something that is about trust |
| Calling `c2patool` | A second program to install, and the key would have to be given to it |
| OpenSSL instead of `rust_native_crypto` | Avoids the exception for `rsa`, but is a C library that all installers would have to contain |
| Creating a certificate for each user | Everybody can create one with any name, so it proves nothing |
| Signing with the key of a Hub | Its owner is not always the photographer, and it has the same problem with the trust list |
| Only a note in XMP about edits and AI | Simple, but anybody can change it. It can be added independently |

## Decisions of the project owner

1. **There is an exception for `rsa` 0.9** in `deny.toml`, because it is only used for checking
2. **The trust list is a part of each release.** Users can turn on updates for it in the settings. They are off by default,
   because the app should not connect on its own
3. **The credentials of the original are left out** as soon as the user leaves out any metadata
4. **Part 2 starts after part 1 was released, if users ask for signing.** Its use is limited as long as checking tools say
   "unknown signer"

## Risks

- **False trust:** people can take a signature for a proof of the content. The texts avoid this, and need a review
- **Lost credentials:** most websites remove them, and users may blame the app
- **Old trust list:** in an old version of the app without updates, new signers are unknown. Its date is shown for that reason
- **Wrong list:** whoever controls the place of the lists can make signers known. They are not signed, so HTTPS is the only
  protection. The version of the release is reviewed, and used if updates are off
- **Damaged files:** the library reads data that others wrote. It runs in the background, with limits, and a failure
  only means that there is no information
