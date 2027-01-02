# Plugins Spec

## Purpose

Effects that users install as files. Plugins run in a WebAssembly sandbox. See
`docs/plugins.md` for how to write one.

## Requirements

### Requirement: Managing Plugins

The system SHALL let users install plugins from a file, switch them on and off, and remove them.

#### Scenario: Install
- **WHEN** a user chooses a file with a plugin
- **THEN** the system SHALL check that it can run, copy it, and offer its effect right away and after a restart

#### Scenario: Another version
- **WHEN** a user installs a plugin that is installed already
- **THEN** it SHALL replace the installed one, and photos with it SHALL be shown with the new version

#### Scenario: Unusable file
- **WHEN** a file is not a plugin, is damaged, or needs a newer version of the app
- **THEN** it SHALL NOT be installed, and the user SHALL see the reason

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

### Requirement: Effect Layers

The system SHALL offer the effects of plugins as layers, with the same opacity, blend modes, and masks as other
layers.

#### Scenario: Settings
- **WHEN** a user selects a layer with an effect
- **THEN** the system SHALL show a control for each setting that the plugin describes

#### Scenario: Same result
- **WHEN** a photo with an effect is exported
- **THEN** the result SHALL look like the preview at 100%

#### Scenario: Missing plugin
- **WHEN** a photo has an effect whose plugin is missing, switched off, or failed
- **THEN** the photo SHALL be shown without it, and the layer SHALL say so and keep its settings

#### Scenario: Export with a missing plugin
- **WHEN** such a photo is exported and the layer is visible
- **THEN** the export of this photo SHALL fail with the name of the effect
