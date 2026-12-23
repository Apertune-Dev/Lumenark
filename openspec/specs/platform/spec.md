# Platform Spec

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
  (Linux: `~/.config/lumenark/`, macOS: `~/Library/Application Support/lumenark/`,
  Windows: `%APPDATA%\lumenark\`)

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

#### Scenario: Export settings profile
- **WHEN** a user exports a settings profile as a `.lumprofile` file
- **THEN** another user SHALL be able to import it
- **THEN** compatible settings SHALL be applied; incompatible ones SHALL be
  reported (e.g. file paths that don't exist on the target machine)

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
