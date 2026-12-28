# Delta: Platform

## ADDED Requirements

### Requirement: Local UI Language Preference

The desktop UI language preference SHALL be explicitly local to the current user/computer for the Application Settings Profiles requirement. Settings profiles and `.lumprofile` files SHALL NOT capture, export, import, or apply it. Every apply path, including legacy or hand-edited profile data, default startup, profile switches, changed-profile checks, and Undo, SHALL preserve the local preference.

An in-process profile-only switch or Undo SHALL also preserve the current effective catalog without re-reading OS preferences. Startup with a default profile SHALL preserve the stored preference but resolve the effective catalog normally from that preference and the then-current OS language.

#### Scenario: Save and switch profile
- **WHEN** a user saves, applies, or undoes a settings profile
- **THEN** the profile SHALL NOT contain or apply the UI language preference
- **AND** the current local preference and effective language SHALL remain unchanged

#### Scenario: Default profile on startup
- **WHEN** the application starts with a default settings profile
- **THEN** the profile SHALL NOT override the stored local language preference
- **AND** an explicit language or **System default** choice SHALL survive the restart
- **AND** **System default** SHALL resolve the then-current OS language normally

#### Scenario: Export and import profile
- **WHEN** a user exports or imports a `.lumprofile` file
- **THEN** the file SHALL NOT contain the UI language preference
- **AND** a language field in an imported file SHALL be ignored without changing the current local preference

#### Scenario: Legacy profile and Undo
- **WHEN** an existing profile contains a language field, or the user changes language between a profile switch and Undo
- **THEN** apply-time filtering or explicit preservation SHALL ignore the profile value
- **AND** Undo SHALL preserve the then-current local preference and effective catalog
