## MODIFIED Requirements

### Requirement: Isolation

A plugin SHALL NOT have access to anything but its own memory and the pixels and settings that it
gets. Compiling a plugin SHALL be limited like running it: a file larger than 8 MiB SHALL be
refused, and waiting for a compilation SHALL stop after 10 seconds.

#### Scenario: Access to the computer
- **WHEN** a plugin needs a function from outside, such as reading a file
- **THEN** the system SHALL refuse to install it

#### Scenario: Endless loop
- **WHEN** a plugin does not finish within 10 seconds, uses too much memory, or crashes
- **THEN** the system SHALL stop it, continue without it, and tell the user

#### Scenario: Too large to compile
- **WHEN** a plugin file is larger than 8 MiB
- **THEN** the system SHALL refuse it with the reason, before compiling anything

#### Scenario: Slow compilation
- **WHEN** compiling a plugin takes longer than 10 seconds
- **THEN** the system SHALL stop waiting, treat the plugin as too slow, and tell the user
