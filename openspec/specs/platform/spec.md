# Platform Spec

## Purpose

Cross-platform targets, licensing, and distribution requirements.

## Requirements

### Requirement: Cross-Platform Support

The application SHALL run natively on Linux, macOS, and Windows from a single
Rust codebase without platform-specific forks.

#### Scenario: Linux support
- **WHEN** the application is built on a Linux target (x86_64, aarch64)
- **THEN** all features SHALL be available at parity with other platforms

#### Scenario: macOS support
- **WHEN** the application is built on macOS (x86_64 Apple Intel, aarch64 Apple Silicon)
- **THEN** the application SHALL run natively on Apple Silicon without Rosetta
- **THEN** the application SHALL use native macOS window decorations and file dialogs

#### Scenario: Windows support
- **WHEN** the application is built on Windows (x86_64)
- **THEN** all features SHALL be available at parity with other platforms

### Requirement: Permissive Open-Source License

The project SHALL be released under Apache-2.0.

#### Scenario: License compatibility
- **WHEN** a dependency is considered for inclusion
- **THEN** its license SHALL be compatible with Apache-2.0 distribution
- **THEN** copyleft dependencies (GPL/AGPL) SHALL NOT be accepted
- **THEN** LGPL dependencies SHALL only be accepted behind dynamic linking with
  documented justification in `docs/dependencies.md`

### Requirement: HiDPI and Display Scaling

The application SHALL render correctly on HiDPI/Retina displays and respect OS
display scaling settings.

#### Scenario: Retina display on macOS
- **WHEN** the application runs on a 2x scale factor display
- **THEN** image previews SHALL render at full device pixel density
- **THEN** UI text and icons SHALL be crisp without blur

### Requirement: No Telemetry

The application SHALL NOT collect, transmit, or phone home any usage data,
telemetry, or analytics.

#### Scenario: Network audit
- **WHEN** the application is running with default settings
- **THEN** no network connections SHALL be made except those explicitly
  configured by the user (e.g. hosted AI provider API calls, update checks)

### Requirement: Session Log

The application SHALL store what it logs in a file for each session, in the local data folder of the user. It SHALL
keep the logs of the last five sessions, and limit the size of each. A panic SHALL be logged with its place and its stack.
The log SHALL NOT contain API keys or other secrets.

#### Scenario: Crash in the app
- **WHEN** the application ends because of a panic
- **THEN** the log of that session SHALL contain its message, its place in the code, and its stack, with names as far as the
  package has them

#### Scenario: Very long session
- **WHEN** a log gets longer than its limit
- **THEN** its start with the version and the graphics card, and its latest lines SHALL be kept

#### Scenario: No space for the log
- **WHEN** the log cannot be stored
- **THEN** the application SHALL work as usual

#### Scenario: Failed start on Windows and macOS
- **WHEN** the window cannot be opened
- **THEN** the message about it SHALL say where the log is

### Requirement: Question After a Crash

The application SHALL ask at its start whether to report a problem if the previous session did not end normally, also if
the cause was a driver or a library of the system. It SHALL ask once for each such session.

#### Scenario: Start after a crash
- **WHEN** the application starts after a crash
- **THEN** it SHALL ask whether to show a report, and say when that is not needed
- **THEN** the report SHALL have the version and the graphics card of the session that crashed

#### Scenario: The user does not want to report it
- **WHEN** the user declines
- **THEN** the next start SHALL NOT ask about the same crash
- **THEN** the report about it SHALL stay available from the menu as long as its log exists

#### Scenario: Normal end
- **WHEN** the user closes the application and starts it again
- **THEN** it SHALL NOT ask

#### Scenario: Two windows
- **WHEN** the application starts while another one is still running
- **THEN** the running one SHALL NOT be taken for a crash

### Requirement: Problem Report

The application menu SHALL have an entry to report a problem. It SHALL show a report with the version, the system, the
graphics card with its driver, the language, the format, camera, and size of the photo that is or was open, and the log. The user SHALL be
able to read and change the report before copying it. The application SHALL NOT send it, and SHALL NOT put any of it into
the address of the form that it opens.

#### Scenario: Report a problem
- **WHEN** the user chooses to copy the report and open the form
- **THEN** the report with the changes of the user SHALL be in the clipboard
- **THEN** the form for bugs on GitHub SHALL open in the browser, without data of the report

#### Scenario: Photo before a crash
- **WHEN** a photo was open at the crash, also if the log was shortened
- **THEN** the report about it SHALL have the format, camera, and size of that photo
- **WHEN** the crash happened while the photo that the user opens was read
- **THEN** the report SHALL have its format instead

#### Scenario: Report about the other session
- **WHEN** the user changes a report, shows the one about the other session, and comes back, or chooses the menu entry while it is open
- **THEN** the report SHALL still have the changes

#### Scenario: Private names
- **WHEN** the log contains paths in the home folder or on a drive of the user
- **THEN** the report SHALL NOT show the home folder and the name of the user in them
- **THEN** it SHALL say that names of photos and folders can still be in it

#### Scenario: Private places
- **WHEN** the log says that parts of the map for a photo with a location could not be loaded
- **THEN** the report SHALL NOT say which area they show

#### Scenario: Long log
- **WHEN** the log is longer than an issue on GitHub can be
- **THEN** the report SHALL have its start and its end, and say that lines are left out

### Requirement: Portable Configuration

User settings, catalog files, and presets SHALL be stored in
platform-appropriate locations using the `directories` crate conventions.

#### Scenario: Config location
- **WHEN** the application needs to read or write configuration
- **THEN** it SHALL use the platform config directory
  (Linux: `~/.config/lumenark/`, macOS: `~/Library/Application Support/dev.lumenark.lumenark/`,
  Windows: `%APPDATA%\lumenark\lumenark\config\`)

#### Scenario: Development build
- **WHEN** a developer starts a build without optimizations
- **THEN** it SHALL use a catalog, settings, a cache, and API keys of its own, named `lumenark-dev`
- **THEN** its window title SHALL say that it is a development build
- **THEN** it SHALL NOT read or change those of an installed release

### Requirement: Application Settings Profiles

The system SHALL support saving the complete application configuration as
named, switchable settings profiles. A profile SHALL capture all
application-level settings across all modules, except settings explicitly
identified as local to one user or computer, including the Collaboration
display name.

#### Scenario: Save settings profile
- **WHEN** a user saves the current configuration as profile "Retouching Studio"
- **THEN** the profile SHALL capture: theme, panel/dock layout, keyboard
  shortcuts, default module, import defaults (destination, mode, organize by
  date), export defaults (format, quality, destination), and all other
  application-level settings except explicitly local or private settings
- **THEN** the profile SHALL NOT capture the Collaboration display name
- **THEN** the profile SHALL appear in the settings profile selector

#### Scenario: Switch settings profile
- **WHEN** a user switches from profile "Retouching Studio" to "Culling"
- **THEN** all application settings SHALL update immediately to match the
  new profile, except explicitly local or private settings
- **THEN** the current Collaboration display name SHALL remain unchanged
- **THEN** open images and their edit graphs SHALL NOT be affected
- **THEN** the catalog SHALL NOT be changed
- **THEN** the user SHALL be able to get the previous settings back

#### Scenario: Change settings while a profile is used
- **WHEN** a user changes a setting after switching to a profile
- **THEN** the profile SHALL stay as it is and be shown as changed
- **THEN** the user SHALL be able to save the change in the profile

#### Scenario: Export settings profile
- **WHEN** a user exports a settings profile as a `.lumprofile` file
- **THEN** another user SHALL be able to import it
- **THEN** compatible settings SHALL be applied; incompatible ones SHALL be
  reported (e.g. file paths that don't exist on the target machine)
- **THEN** the file SHALL NOT contain settings for backups, references to API
  keys, the permission to send photos to other computers, or the Collaboration
  display name

#### Scenario: Default profile on startup
- **WHEN** a user sets a profile as the default
- **THEN** the application SHALL start with that profile's settings, except
  explicitly local or private settings
- **THEN** the default profile SHALL persist across restarts

#### Scenario: Profile-scoped vs. catalog-scoped settings
- **WHEN** a settings profile is applied
- **THEN** application-level settings (UI, defaults, shortcuts) SHALL change,
  except explicitly local or private settings
- **THEN** catalog-level data (images, edits, collections, keywords) SHALL
  NOT change
- **THEN** image-level data (ratings, labels, edit graphs) SHALL NOT change

### Requirement: Frontend-Independent Application Logic

Import, edit, and export workflows SHALL be implemented in a crate without UI
dependencies, so that every frontend (desktop, CLI, MCP) shares the same behavior.

#### Scenario: Second frontend
- **WHEN** a non-UI frontend opens, edits, or exports an image
- **THEN** it SHALL use the same application-layer operations as the desktop app
- **THEN** the same safety checks for original files SHALL apply

### Requirement: Application Icon

The application SHALL show the Lumenark icon wherever the operating system
represents the application, using artwork that is readable on light and dark
backgrounds.

#### Scenario: Running application
- **WHEN** the application window is open
- **THEN** the taskbar or Dock SHALL show the Lumenark icon instead of a framework default

#### Scenario: Windows executable
- **WHEN** `lumenark.exe` is shown in File Explorer
- **THEN** it SHALL show the icon embedded in the executable

#### Scenario: Linux package
- **WHEN** the application is installed from a Linux package
- **THEN** the package SHALL install a desktop entry and hicolor theme icons
- **THEN** the window's app ID SHALL match the name of the desktop entry

### Requirement: Complete Releases

A release SHALL only be published if it contains the programs for all supported
platforms. macOS programs SHALL be available as an app that Finder can open.

#### Scenario: One platform fails to build
- **WHEN** the build fails for one platform
- **THEN** no release SHALL be published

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

### Requirement: Commercial Use of User Works

Licenses for third-party software libraries and other components that Lumenark
bundles or automatically downloads SHALL allow users to create, edit, export,
and commercially use their own works, including selling photographs and other
images produced with Lumenark. This applies to Rust crates, native libraries,
AI model weights, fonts, and data assets. These licenses SHALL NOT prohibit or
restrict commercial use of the resulting works.

This requirement concerns commercial use of user output. It does not itself
require permission to sell or redistribute Lumenark or the third-party
component; software distribution rights are governed separately by the existing
project policy.

#### Scenario: Commercial-output license review
- **WHEN** a third-party library or bundled component is considered for inclusion
- **THEN** its license review SHALL confirm that resulting works may be used and
  sold commercially
- **THEN** its license and commercial-output permission SHALL be documented in
  `docs/dependencies.md`
- **THEN** the existing software distribution requirements SHALL be satisfied
  separately

#### Scenario: Commercial output is restricted or unclear
- **WHEN** a component's license prohibits or restricts commercial use of works
  produced with it, or commercial-output permission cannot be confirmed
- **THEN** the component SHALL NOT be bundled or automatically downloaded by
  Lumenark
- **THEN** an alternative that permits commercial use of the resulting works
  SHALL be sought

#### Scenario: Software redistribution is reviewed
- **WHEN** a license is reviewed for permission to sell or redistribute Lumenark
  or the component itself
- **THEN** that permission SHALL be evaluated under the existing software
  distribution policy
- **THEN** it SHALL NOT replace the commercial-output review

### Requirement: Lumenark Hub Is Optional

The application SHALL be able to connect to a Lumenark Hub that the user names. The connection SHALL be off by default.
While it is off, the application SHALL NOT contact the Hub. Outside of the settings, it SHALL then only show what the user
already published or shared, so that shared projects and galleries can still be found.
Everything except publishing and syncing SHALL work without a Hub and without a network.

#### Scenario: Default settings
- **WHEN** the application runs and the Hub was never turned on
- **THEN** it SHALL NOT make any connection for the Hub
- **AND** the Export module, the Library, and the menus SHALL NOT show functions of the Hub

#### Scenario: Turn the Hub off
- **WHEN** a user turns the Hub off while photos are sent
- **THEN** the transfers SHALL stop
- **AND** shared projects SHALL stay complete and editable on this computer

#### Scenario: Turn the Hub on again
- **WHEN** a user turns the Hub on after editing photos of a shared project while it was off
- **THEN** these changes SHALL be synced

### Requirement: Hub Address

The user SHALL be able to enter the address of the server and, if necessary, a port. Without a port, the usual one SHALL
be used. The application SHALL check the version of the Hub before it sends a key.

#### Scenario: Address without a port
- **WHEN** a user enters `hub.example.com` and leaves the port empty
- **THEN** the application SHALL connect to `https://hub.example.com` with port 443

#### Scenario: Paste a complete address
- **WHEN** a user pastes `https://hub.example.com:8443` as the server
- **THEN** the port SHALL be moved to its own field

#### Scenario: Unknown version
- **WHEN** the Hub uses a version of its interface that the application does not know
- **THEN** the application SHALL say whether Lumenark or the Hub must be updated, and SHALL NOT send a key

#### Scenario: Not a Hub
- **WHEN** another server or no server answers
- **THEN** the application SHALL say so in plain words, and the setting SHALL stay editable

### Requirement: Encrypted Connection

The application SHALL only connect to a Hub with HTTPS, except to one on the same computer. It SHALL accept
certificates that the operating system trusts, and certificates that the user has explicitly trusted for that
server (see "Trusted Certificate of a Hub"). It SHALL NOT follow redirects, and SHALL NOT accept a certificate
silently: a certificate that is trusted neither by the operating system nor by the user SHALL only be accepted
after the user has seen its details and explicitly trusted it.

#### Scenario: Unencrypted server in the network
- **WHEN** a user enters `http://192.168.1.10`
- **THEN** the application SHALL refuse it and explain that the Hub needs a certificate

#### Scenario: Hub on the same computer
- **WHEN** a user enters `http://localhost` with port 8080
- **THEN** the application SHALL connect

### Requirement: Trusted Certificate of a Hub

When the certificate of a Hub is trusted neither by the operating system nor by the user, the application SHALL
show the offered certificate before connecting: the server, the subject and the issuer, the validity period, and
the SHA-256 fingerprint. Nothing SHALL be sent to the server, including the key of this computer, before the user
decides. The user SHALL be able to trust the certificate or to decline.

Trusting SHALL save the SHA-256 fingerprint of the certificate for that server origin (scheme, host, and port) in
the settings, so that the certificate is accepted after a restart without asking again. Declining SHALL save
nothing, and the connection SHALL fail with the message that this computer does not trust the certificate.

A certificate that the operating system trusts SHALL NOT raise the question. If the server later presents a
different certificate that is trusted neither by the operating system nor saved, the application SHALL say that
the certificate has changed and SHALL ask again; trusting SHALL replace the saved fingerprint, and declining
SHALL keep the old one. Settings profiles SHALL NOT contain or change trusted certificates. A Hub on the same
computer over plain HTTP SHALL NOT raise the question. A frontend without a user interface, such as the MCP
server, SHALL use the operating system trust and the saved fingerprints, and SHALL NOT ask or save.

#### Scenario: Untrusted certificate when connecting
- **WHEN** a user connects to a Hub whose certificate the operating system does not trust and that is not saved
- **THEN** the application SHALL show the server, the subject and issuer, the validity period, and the SHA-256 fingerprint of the certificate
- **AND** it SHALL NOT send the key or any other request before the user decides

#### Scenario: User trusts the certificate
- **WHEN** the user trusts the shown certificate
- **THEN** its fingerprint SHALL be saved for that server origin in the settings
- **AND** the connection SHALL proceed
- **AND** after a restart the certificate SHALL be accepted without asking again

#### Scenario: User declines the certificate
- **WHEN** the user declines the shown certificate
- **THEN** nothing SHALL be saved
- **AND** the connection SHALL fail with the message that this computer does not trust the certificate

#### Scenario: Certificate trusted by the operating system
- **WHEN** the operating system trusts the certificate of the Hub
- **THEN** no question SHALL appear, and the connection SHALL proceed as before

#### Scenario: Certificate has changed
- **WHEN** the server presents a different certificate that is trusted neither by the operating system nor saved
- **THEN** the application SHALL say that the certificate has changed and SHALL show the new certificate
- **AND** trusting SHALL replace the saved fingerprint for that server origin
- **AND** declining SHALL keep the old fingerprint, and the connection SHALL fail

#### Scenario: Settings profile
- **WHEN** a user saves, exports, or switches a settings profile
- **THEN** it SHALL NOT contain or change trusted certificates

#### Scenario: Hub on the same computer over HTTP
- **WHEN** a user connects to a Hub on the same computer over plain HTTP
- **THEN** no certificate question SHALL appear

#### Scenario: Frontend without a user interface
- **WHEN** the MCP server connects to a Hub whose certificate is trusted neither by the operating system nor saved
- **THEN** it SHALL fail with the certificate error, and SHALL NOT ask or save anything

### Requirement: Key of the Computer

Each computer SHALL have its own key for the Hub, created on it. The key SHALL only be in the keychain of the operating
system, and SHALL belong to one server. It SHALL NOT be in settings, profiles, backups, logs, or messages.

#### Scenario: First computer
- **WHEN** a user sets up a new Hub
- **THEN** the recovery code SHALL be shown once
- **AND** the user SHALL confirm that they saved it before continuing

#### Scenario: All computers were lost
- **WHEN** a user gets access again with the recovery code
- **THEN** all other computers SHALL lose their access
- **AND** the new recovery code SHALL be shown like the first one

#### Scenario: New recovery code
- **WHEN** the owner of the Hub creates a new recovery code
- **THEN** the application SHALL have said before that the earlier one stops working

#### Scenario: Answer with the recovery code is lost
- **WHEN** the connection is lost before the recovery code arrives
- **THEN** the computer SHALL keep its access
- **AND** the application SHALL say that there is no code that works, and offer to create one

#### Scenario: Another computer of the same person
- **WHEN** a user creates a code on a connected computer and enters it on another
- **THEN** the other one SHALL be connected with its own key
- **AND** the application SHALL have warned that the code gives all rights of the user

#### Scenario: No keychain
- **WHEN** the system has no keychain
- **THEN** the setup SHALL stop before a key is sent, and say why

#### Scenario: Key was revoked
- **WHEN** the Hub refuses the key of this computer
- **THEN** the application SHALL stop syncing, keep all data, and offer to connect again

#### Scenario: Settings profile
- **WHEN** a user saves, exports, or switches a settings profile
- **THEN** it SHALL NOT contain or change the address, the key, or whether the Hub is on

### Requirement: Only Shared Photos Are Sent

The application SHALL only send photos and metadata to a Hub that the user published in a gallery or that are in a
project that they shared or joined. The MCP server SHALL NOT offer to publish or share.

#### Scenario: Photo outside of shared projects
- **WHEN** a user edits a photo that is neither published nor in a shared project
- **THEN** nothing about it SHALL be sent

#### Scenario: Edit by an assistant
- **WHEN** an assistant changes a photo of a shared project
- **THEN** the change SHALL be synced by the application like one of the user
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
