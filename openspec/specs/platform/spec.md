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
application-level settings across all modules.

#### Scenario: Save settings profile
- **WHEN** a user saves the current configuration as profile "Retouching Studio"
- **THEN** the profile SHALL capture: theme, panel/dock layout, keyboard
  shortcuts, default module, import defaults (destination, mode, organize by
  date), export defaults (format, quality, destination), and all other
  application-level settings
- **THEN** the profile SHALL appear in the settings profile selector

#### Scenario: Switch settings profile
- **WHEN** a user switches from profile "Retouching Studio" to "Culling"
- **THEN** all application settings SHALL update immediately to match the
  new profile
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
  keys, or the permission to send photos to other computers

#### Scenario: Default profile on startup
- **WHEN** a user sets a profile as the default
- **THEN** the application SHALL start with that profile's settings
- **THEN** the default profile SHALL persist across restarts

#### Scenario: Profile-scoped vs. catalog-scoped settings
- **WHEN** a settings profile is applied
- **THEN** application-level settings (UI, defaults, shortcuts) SHALL change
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
