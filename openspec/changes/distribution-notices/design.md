## 1. Current evidence

The audit found no NOTICE files in the repository and no instruction in the root
`AGENTS.md`. ADR-007 already records that distributions need license text and
attribution, but packaging did not implement that consequence.

A strict `cargo-about` 0.9.3 evaluation succeeded for 615 runtime crates across the
six release targets. It retrieved license files missing from published crate
packages from the crates' original repositories. Build-only and dev-only
dependencies were excluded. The generated data contained 172 distinct license-text
variants. This makes a pinned `cargo-about` plus a small deterministic renderer a
better fit than a hand-maintained list or a new Rust dependency.

The first independent review found that NOTICE-prefixed collection alone was not
enough: `rav1e` ships an AOM patent license in `PATENTS`, and
`epaint_default_fonts` ships Hack, DejaVu/Bitstream Vera, emoji-icon, and egui-icons
attribution under nonstandard font filenames. It also found unreviewed canonical
SPDX fallbacks, symlink escape risk, multi-application archive checks that could
accept one good archive while missing another, an incomplete CI aggregate, and
installer formats not covered by the original verification.

## 2. Generated root NOTICE

`packaging/generate_notices.py` uses Python 3.11+ and `cargo-about` 0.9.3 to produce
the root `NOTICE`. The generated file is committed so every local and CI release can
package it offline.

Inputs are:

- `Cargo.lock` and the workspace manifests through `cargo-about`.
- `about.toml`, which pins accepted licenses, all six release targets, and the
  exclusion of build-only and dev-only dependency branches.
- `packaging/notices.toml`, which records the tool versions, bundled
  attribution/source/files, explicit crate files, and reviewed canonical fallbacks.
- Standard `LICENSE`, `LICENCE`, `COPYING`, `NOTICE`, `PATENTS`, and `COPYRIGHT`
  files in runtime crate package roots, exact additional files such as the epaint
  font notices, and every validated `cargo-about` source path, including
  nonstandard filenames such as `fonts/OFL.txt` and `fonts/UFL.txt`.

The renderer sorts packages, license variants, and crate files; hashes source bytes
and rendered texts; and emits no absolute developer paths. It includes:

1. Generation and scope instructions.
2. Bundled asset attribution and complete listed license/notice files.
3. Crate license, patent, copyright, and attribution files labeled with crate,
   version, and package-relative path.
4. Every license-text variant returned by `cargo-about`, with its complete text and
   the crates using it, linked to the upstream repository or crates.io.

The generator supports `--check`, which regenerates in memory and fails if the
committed `NOTICE` differs. Generation requires network access when a published
crate omitted its license file and `cargo-about` must retrieve it from the original
repository. Packaging the committed file does not require network access.

Unknown license expressions, unreadable texts, tool-version mismatches, missing
crate coverage, and generation failures are fatal. Crate file reads reject absolute
paths, `..`, symlink components, and resolved paths outside the package root.
Non-UTF-8 files require an explicit reviewed encoding; `rav1e`’s CP1252 `PATENTS`
file is transcoded to UTF-8 without newline conversion and its original bytes are
hashed. Clarifications belong in `about.toml` or `packaging/notices.toml` and must be
reviewed rather than bypassed.

Every non-null `source_path` must have one unambiguous owning crate, remain inside
that crate's package root without symlink components, and match the harvested text
after the reviewed decoding. Its safe crate-relative record and source-byte hash
are emitted in `NOTICE`. External or fetched paths without that validated ownership
are rejected pending explicit reviewed provenance; no exception is currently
configured.

Fallback approval is evaluated per crate, not just per aggregated variant. Every
used crate needs a matching safe source record or an exact reviewed
`[[canonical_fallbacks]]` entry matching the variant's SPDX id and text SHA-256.
Sourceless variants require the complete crate set; mixed variants require exactly
the unsourced subset and a nonempty review reason. Missing, extra, or changed
fallback crates fail generation, so one crate's source cannot lend provenance to a
new crate in an aggregated variant.

## 3. Guidance and dependency records

`AGENTS.md` requires agents to review both commercial-output and redistribution
obligations, preserve upstream NOTICE/patent/font/attribution files, regenerate
`NOTICE` after relevant changes, and run the freshness and package-content checks.

`docs/dependencies.md` records the generator versions, command, scope, accepted
license families, explicit font and AOM patent obligations, and special obligations
such as MPL-2.0 source availability and asset attribution. It also explains that
build-time code embedding and unusual licenses need human review.

## 4. Release inclusion

The required readable locations are:

| Format | Required `LICENSE` and `NOTICE` location |
|---|---|
| cargo-dist Unix archive | Exact top-level archive directory |
| cargo-dist Windows zip | Exact zip root |
| Source archive | Its single safe source root; the committed `NOTICE` is tracked so cargo-dist includes it |
| npm package | `package/LICENSE` and `package/NOTICE`; the npm installer also extracts the full archive |
| macOS application | `Lumenark.app/Contents/Resources` before signing |
| Fedora RPM | `/usr/share/licenses/lumenark/` |
| Fedora SRPM | Its embedded source tarball at the single safe source root |
| Homebrew | Existing license handling plus explicit `pkgshare.install "NOTICE"` |
| Shell installer | `<install-prefix>/share/doc/lumenark/` |
| PowerShell installer | `<install-prefix>/share/doc/lumenark/` |

`include = ["NOTICE"]` adds the generated notice to cargo-dist binary and npm
archives. `packaging/macos/bundle.sh` copies both files into application resources.
The RPM workflow installs and lists the nested binary-RPM pair and also stages a
root pair in the source tarball embedded in the SRPM.

`packaging/customize_installers.py` post-processes the pinned cargo-dist 0.34.0
shell, PowerShell, and Homebrew outputs using exact markers. It is idempotent, has a
`--check` mode, and fails if an expected upstream marker changes or a complete
customized block is duplicated, altered, or mixed with an original marker. Shell and
PowerShell installers copy the files from the downloaded archive into
`share/doc/lumenark`; Homebrew excludes `NOTICE` from implicit leftovers and installs
it explicitly. Archive checks reject non-canonical aliases, duplicates, unsafe paths,
and non-regular required files. Checksum sidecars remain integrity metadata for their
corresponding archives, not standalone software packages.

## 5. Verification

- Python unit tests cover deterministic rendering, exact text and CRLF preservation,
  standard and additional crate files, missing files, per-crate fallback approval
  and aggregated-variant attacks, legacy encodings, nonstandard-source symlink
  escapes, exact directory/archive paths, alias and duplicate members, non-regular
  ZIP members, file/directory collisions, SRPM root and nested layouts, nested-pair
  rejection, one-good/one-bad archives, mixed installer markers, and installer
  template customization, plus a temporary global-artifact fixture
  covering both applications, every archive branch (including custom macOS), and
  installer template customization. Actual shell, PowerShell, and Homebrew runtime
  execution remains a platform/manual item in `docs/release-checklist.md`; the
  current workflow performs static artifact checks and does not claim runtime coverage.
- A dedicated CI job installs the pinned `cargo-about`, runs the unit tests, and runs
  `python3 packaging/generate_notices.py --check`. The required `all` aggregate
  includes this job.
- `dist plan` verifies archive inclusion. Every cargo-dist application archive is
  checked independently immediately after the build and before custom macOS
  bundling. Linux and Windows extraction uses an isolated directory per archive.
- The custom macOS zip is checked at `Lumenark.app/Contents/Resources`, both as an
  archive and after extraction. The installed RPM is checked at its exact license
  directory, and the Fedora job extracts the SRPM and checks its embedded source
  tarball with `--single-root`.
- After global artifact generation, `packaging/customize_installers.py` verifies the
  customized installer markers, npm and source archives, and every downloaded
  application archive, including the custom macOS zip when present.
- The required Rust formatting, clippy, workspace tests, and OpenSpec structural
  checks remain mandatory.

Automation does not decide whether a license is legally compatible or whether all
obligations are satisfied. MPL-2.0, CDLA-Permissive-2.0, font and patent licenses,
native libraries, and any build-time code embedding still require documented human
review.
