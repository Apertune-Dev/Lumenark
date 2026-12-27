# Platform Delta

## MODIFIED Requirements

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
