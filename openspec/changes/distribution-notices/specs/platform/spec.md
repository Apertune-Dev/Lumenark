## ADDED Requirements

### Requirement: Third-Party Notice Inventory

The project SHALL maintain a deterministic, generated root `NOTICE` containing
redistribution attribution and license texts for runtime dependencies across all
supported release targets and bundled assets. Relevant upstream NOTICE, patent,
copyright, font, and attribution files SHALL be preserved with their component and
package-relative path. The generated file SHALL NOT contain developer-specific
absolute paths.

#### Scenario: Dependency or bundled asset changes
- **WHEN** a dependency, feature, release target, or bundled third-party asset is added or updated
- **THEN** its commercial-output and redistribution obligations SHALL be reviewed and recorded
- **THEN** the root `NOTICE` SHALL be regenerated and the resulting changes reviewed

#### Scenario: Upstream NOTICE, patent, or font file exists
- **WHEN** a distributed dependency or asset includes a NOTICE, patent, copyright, font, or other required attribution text
- **THEN** its relevant text SHALL be preserved in the generated root `NOTICE` or another readable distribution document
- **THEN** the source component and original relative path SHALL be identified

#### Scenario: License information is missing or invalid
- **WHEN** a license expression, license text, required attribution, or crate coverage cannot be determined
- **THEN** generation SHALL fail and require an explicit reviewed clarification
- **THEN** the component SHALL NOT be silently omitted from the notice inventory

### Requirement: Crate Notice Provenance and Safety

Crate collection SHALL reject symlinks, external or ambiguous source ownership, and
paths outside package roots. Every harvested source SHALL match its owning crate's
bytes and decoded text and SHALL be emitted with crate-relative provenance and a
source-byte hash. Missing or unclear license information SHALL fail generation.
Legacy encodings SHALL require explicit reviewed entries and preserve line endings.
Canonical fallbacks SHALL require exact reviewed provenance for every unsourced crate.

#### Scenario: Canonical SPDX fallback has no packaged source
- **WHEN** a license variant has no packaged source path
- **THEN** generation SHALL require a reviewed fallback entry matching the exact SPDX id and text hash
- **THEN** the entry SHALL contain a review reason and the exact complete crate set, and any crate-set change SHALL fail generation

#### Scenario: Aggregated license variant gains an unsourced crate
- **WHEN** one crate supplies a variant's source text and another used crate has no matching safe source
- **THEN** generation SHALL require a reviewed fallback entry for exactly the unsourced subset
- **THEN** the sourced crate's path SHALL NOT satisfy the other crate's provenance

#### Scenario: Harvested source is external or ambiguous
- **WHEN** a cargo-about source path is outside its owning package root, has ambiguous ownership, or contains a symlink
- **THEN** generation SHALL reject the source pending explicit reviewed provenance
- **THEN** its text SHALL NOT be emitted as validated crate provenance

#### Scenario: Crate notice path is unsafe or legacy encoded
- **WHEN** a crate notice path contains a symlink, escapes its package root, or uses a non-UTF-8 encoding
- **THEN** generation SHALL reject the unsafe path
- **THEN** a legacy encoding SHALL require an explicit reviewed entry and SHALL preserve the source-byte hash and line endings

### Requirement: Release License Inclusion

Every distributed release package and every enabled installer SHALL include or
install readable copies of the project `LICENSE` and the generated root `NOTICE` at
the exact documented location for that format. Checksum sidecars SHALL be treated as
integrity metadata for a checked archive and SHALL NOT substitute for the archive's
notice files.

#### Scenario: cargo-dist archive
- **WHEN** a Linux, macOS, or Windows release archive is built
- **THEN** the archive SHALL contain `LICENSE` and `NOTICE` at its exact documented top-level directory or Windows zip root

#### Scenario: Source or npm archive
- **WHEN** a source or npm package archive is built
- **THEN** the archive SHALL contain `LICENSE` and `NOTICE` at its single package root

#### Scenario: macOS application bundle
- **WHEN** the macOS application bundle is packaged
- **THEN** `Contents/Resources` SHALL contain `LICENSE` and `NOTICE` before code signing

#### Scenario: RPM installation
- **WHEN** the Fedora RPM is installed
- **THEN** `/usr/share/licenses/lumenark/LICENSE` and `/usr/share/licenses/lumenark/NOTICE` SHALL exist

#### Scenario: Source RPM is published
- **WHEN** the Fedora SRPM is built for distribution
- **THEN** its embedded source tarball SHALL contain `LICENSE` and `NOTICE` at its single safe source root
- **THEN** release verification SHALL extract and check the embedded tarball before upload

#### Scenario: Homebrew, shell, or PowerShell installation
- **WHEN** an enabled Homebrew, shell, or PowerShell installer installs an application
- **THEN** the installer SHALL make both files readable in its documented pkgshare or `share/doc/lumenark` location
- **THEN** the installer SHALL obtain the bytes from the checked release archive rather than omitting them

#### Scenario: Platform installer runtime is verified
- **WHEN** a shell, PowerShell, or Homebrew installer is executed on its supported platform
- **THEN** the exact installed `LICENSE` and `NOTICE` pair SHALL be checked and the result recorded in the release checklist
- **THEN** static template and archive checks SHALL NOT be treated as the sole runtime evidence

### Requirement: Notice Freshness and Package Verification

CI SHALL verify committed `NOTICE` freshness, release-package `LICENSE` and `NOTICE`
bytes, and installer-template copying from checked archives. Each application archive
SHALL be checked independently at exact paths, and customization SHALL fail on pinned
marker changes. Static checks SHALL NOT be represented as platform installer runtime
evidence.

#### Scenario: Generated NOTICE is stale
- **WHEN** dependency, feature, target, tool, provenance, or bundled-asset inputs change without regenerating `NOTICE`
- **THEN** the dedicated freshness check SHALL fail and request regeneration

#### Scenario: Release content is missing or different
- **WHEN** a release artifact lacks `LICENSE` or `NOTICE`, or either file differs from the reviewed repository copy
- **THEN** the corresponding release verification SHALL fail

#### Scenario: Multiple application archives are produced
- **WHEN** one build produces more than one application archive and any archive is missing or has different notice bytes
- **THEN** each archive SHALL be checked independently and the presence of one valid archive SHALL NOT hide the failure

#### Scenario: Nested, aliased, or duplicate notice paths are present
- **WHEN** an archive or extracted package contains a nested, non-canonical, aliased, duplicate, or non-regular `LICENSE` or `NOTICE` candidate
- **THEN** verification SHALL reject unsafe aliases and require exactly one regular file pair at the required exact path
- **THEN** verification SHALL NOT recursively accept a substitute

#### Scenario: Global installer template changes
- **WHEN** global artifacts are generated or checked with a changed cargo-dist installer template
- **THEN** customization or its `--check` mode SHALL fail on missing, duplicate, altered, or mixed exact markers and customized blocks
- **THEN** npm, source, application, SRPM source, and custom macOS archives SHALL be verified before release upload
