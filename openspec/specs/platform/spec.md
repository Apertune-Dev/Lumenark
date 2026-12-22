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
  (Linux: `~/.config/apertune/`, macOS: `~/Library/Application Support/apertune/`,
  Windows: `%APPDATA%\apertune\`)

### Requirement: Frontend-Independent Application Logic

Import, edit, and export workflows SHALL be implemented in a crate without UI
dependencies, so that every frontend (desktop, CLI, MCP) shares the same behavior.

#### Scenario: Second frontend
- **WHEN** a non-UI frontend opens, edits, or exports an image
- **THEN** it SHALL use the same application-layer operations as the desktop app
- **THEN** the same safety checks for original files SHALL apply
