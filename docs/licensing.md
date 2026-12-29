# Licenses and Notices

Read this before you add or update a dependency, bundle an asset or model, change the packaging, or release. Which
libraries are used, and which licenses are accepted, is in [`dependencies.md`](dependencies.md).

## Rules

- **Review two things separately** for every dependency and bundled asset: whether works made with it can be used and
  sold commercially, and whether the software itself can be redistributed. Record the authoritative source, license,
  attribution, and obligations in `dependencies.md`.
- **Keep all upstream notices:** NOTICE, patent, copyright, font, and other attributions. Apache-2.0 does not make them
  optional. Check each component instead of assuming that it needs none.
- **Regenerate `NOTICE`** after changing dependencies, features, release targets, bundled assets, or inputs of the
  generator. Review the result and include it in the change. Never edit it by hand.
- **Never leave out a component silently.** Missing or unclear license information needs a reviewed clarification.
- **Keep these aligned:** `about.toml`, `packaging/notices.toml`, the target list of cargo-dist, and the version of the
  tool in CI.
- **A person reviews** code that is embedded while building, native libraries, and licenses with obligations about
  source, share-alike, fonts, patents, or data. Automation does not replace this.

## Before a release

1. `python3 packaging/generate_notices.py --check`, and the unit tests in `packaging/tests`
2. `dist plan`
3. After `dist build --artifacts=global`: `python3 packaging/customize_installers.py`, then the same with `--check`
4. `packaging/check_package_notices.py` for every package, each at its exact path
5. Everything in [`release-checklist.md`](release-checklist.md)

## How `NOTICE` is made and packaged

The root `NOTICE` is generated; do not edit it manually. It contains complete license
and attribution texts for normal runtime dependencies across all six release targets,
bundled assets listed in `packaging/notices.toml`, and standard license, copying,
NOTICE, patent, and copyright files found in runtime crate packages, plus every
validated `cargo-about` source path (including nonstandard filenames such as
`fonts/OFL.txt` and `fonts/UFL.txt`). Additional files and legacy encodings can be
declared with reviewed `[[crate_files]]` entries. Workspace crates are covered by
the root `LICENSE`. Build-only and dev-only dependency branches are excluded, but
any build script that embeds third-party source or data requires a separate review.

The collector rejects symlinks, external or ambiguous source ownership, and paths
outside crate package roots. Every harvested source must match its crate-relative
file bytes and decoded text. A canonical SPDX fallback is fatal unless
`packaging/notices.toml` pins its exact text hash, a review reason, and the reviewed
crate set: the complete set for sourceless variants or the exact unsourced subset
for mixed variants. This prevents a new crate from silently inheriting another
crate's source or an unreviewed fallback. External fetched-source paths are
rejected pending explicit reviewed provenance; no such exception is currently
configured.

After changing relevant inputs, regenerate and review it:

```bash
cargo install cargo-about --version 0.9.3 --locked --features cli
python3 packaging/generate_notices.py
python3 packaging/generate_notices.py --check
python3 -m unittest discover -s packaging/tests -p 'test_*.py' -v
# After dist build --artifacts=global:
python3 packaging/customize_installers.py
python3 packaging/customize_installers.py --check
```

Generation can use the network to retrieve license files omitted from published
crates, but the renderer accepts only validated package-contained source paths;
external fetched paths fail for explicit review rather than being trusted. The
committed `NOTICE` is packaged offline. `about.toml` records accepted license
expressions and release targets; unknown expressions and unreadable or missing
texts fail generation and need a reviewed clarification.

Acceptance in `about.toml` does not remove license obligations. In particular:

- **MPL-2.0** (`option-ext`) requires its license and source-availability obligations
  to be reviewed for each distribution model. The generated notice includes its text
  and upstream repository link.
- **CDLA-Permissive-2.0** (`webpki-roots`) and **Unicode-3.0** data terms remain
  applicable to their respective data (`webpki-roots`, and `tinystr` 0.8.5, pulled in by `unic-langid`
  for the localization kernel's language tags).
- **Apache-2.0 OR GPL-2.0-only** (`self_cell` 1.3.0) was already locked through `epaint` and is now
  also used by `fluent-bundle`. **Human review approved the Apache-2.0 election on 2026-12-28**, recorded
  through the priority in `about.toml`; GPL-2.0-only is not elected or added as a `deny.toml` exception.
  Both upstream license texts remain in `NOTICE`.
- `unicode-general-category` 1.1.0 is Apache-2.0 and supplies the Unicode 16.0.0
  general-category data used to validate untrusted catalogs. It was already locked
  through the UI text stack and its license text is already in `NOTICE`; direct app
  use adds no new license family or distribution obligation.
- `fluent-langneg` 0.13.1 and `intl_pluralrules` 7.0.2 omit license files from their published crates.
  Their exact canonical Apache-2.0 fallback texts and crate versions are pinned in `packaging/notices.toml`.
  **Human review approved those exact fallbacks on 2026-12-28**; generating `NOTICE` successfully is not
  a substitute for that recorded review.
- **OFL-1.1** and **Ubuntu-font-1.0** font terms included through
  `epaint_default_fonts` remain applicable. The same crate also bundles Hack,
  DejaVu/Bitstream Vera, emoji-icon, and egui-icons notices; these files and the
  harvested `OFL.txt`/`UFL.txt` sources are preserved with crate-relative paths and
  source hashes in `NOTICE`, including the Bitstream Vera reserved-name terms.
- **AOM Patent License 1.0** in `rav1e`’s `PATENTS` file requires reproduction in
  documentation or legal notices for binary and other non-source distributions.
  Its upstream file is CP1252; the generator records the source-byte hash and
  transcodes the text to UTF-8 without newline conversion.
- **CC BY-SA 3.0** Lensfun data requires attribution and share-alike compliance;
  its license, changes, and source are included in `NOTICE`.
- Native libraries and build-time code embedding need human review even when their
  license expression is accepted.

Every release package and enabled installer must include or install the root
`LICENSE` and `NOTICE`:

- cargo-dist Unix archives contain them at the archive’s top-level directory;
  cargo-dist Windows zip archives contain them at the zip root.
- Source and npm archives contain them at their single package root (`package/` for
  npm). The published SRPM's embedded source tarball is checked the same way.
  Checksum sidecars are integrity metadata for those archives, not standalone
  software packages.
- macOS application resources contain them under `Contents/Resources` before signing.
- RPM installs them under `/usr/share/licenses/lumenark/`; the SRPM staging tree
  also has a root pair, and the Fedora release job extracts the source package and
  verifies its embedded tarball with `--single-root`.
- The `.deb` package installs them under `/usr/share/doc/lumenark/`, with the `copyright` file
  that Debian expects.
- Homebrew installs `NOTICE` explicitly in pkgshare and retains the existing license
  handling. Shell and PowerShell installers copy both files from the downloaded
  archive into `share/doc/lumenark` under the installation prefix.

Packages also contain the languages (ADR-066): in `locales` next to the program in archives, in `Contents/Resources` of the
macOS app, and in `share/lumenark/locales` for the RPM, the `.deb` package, Homebrew, and the installers.

`dist plan` checks archive inclusion. `packaging/customize_installers.py` applies
exact, pinned cargo-dist 0.34.0 template edits and verifies every global archive;
`--check` performs the verification without writing and rejects incomplete, mixed,
or duplicate customized blocks. After extracting or installing a package, run the
checker against the exact directory, or against an archive with its exact member
prefix:

```bash
python3 packaging/check_package_notices.py /path/to/package-or-prefix
python3 packaging/check_package_notices.py /path/to/archive.tar.xz --prefix package-root
python3 packaging/check_package_notices.py /path/to/windows.zip
python3 packaging/check_package_notices.py /path/to/source.tar.gz --single-root
```

The checker compares packaged files byte-for-byte with the reviewed repository
copies. It rejects non-canonical or aliased member paths, duplicate members, and
non-regular required files. It does not recursively accept a nested pair as a
substitute for the required location, and each application archive is checked
independently.
