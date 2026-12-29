# Platform Spec Changes

## ADDED Requirements

### Requirement: Ubuntu Package

Releases SHALL contain a `.deb` package for Ubuntu 22.04 and later, for x86_64 and
aarch64. It SHALL contain the same program as the archive for that platform, and
require all system libraries that the application needs to open its window. Libraries
for optional features SHALL only be recommended.

#### Scenario: Install on Ubuntu
- **WHEN** the package is installed without its recommended packages on a supported version of Ubuntu that has a graphics driver
- **THEN** the application SHALL start and open its window
- **THEN** the package SHALL install a menu entry, the icons, and the included languages

#### Scenario: Update from a version for testing
- **WHEN** a final version is installed over an alpha version of it
- **THEN** the package manager SHALL treat it as newer

#### Scenario: Package does not work
- **WHEN** the package cannot be installed or the application does not start on one of the tested versions of Ubuntu
- **THEN** no release SHALL be published

## MODIFIED Requirements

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

#### Scenario: Ubuntu package installation
- **WHEN** the `.deb` package is installed
- **THEN** `/usr/share/doc/lumenark/LICENSE` and `/usr/share/doc/lumenark/NOTICE` SHALL exist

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
