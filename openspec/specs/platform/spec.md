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

The application SHALL only connect to a Hub with HTTPS, except to one on the same computer. It SHALL accept certificates
that the operating system trusts, SHALL NOT follow redirects, and SHALL NOT offer to ignore invalid certificates.

#### Scenario: Unencrypted server in the network
- **WHEN** a user enters `http://192.168.1.10`
- **THEN** the application SHALL refuse it and explain that the Hub needs a certificate

#### Scenario: Hub on the same computer
- **WHEN** a user enters `http://localhost` with port 8080
- **THEN** the application SHALL connect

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
