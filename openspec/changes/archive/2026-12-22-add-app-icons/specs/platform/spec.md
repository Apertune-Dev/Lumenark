# Platform Spec Delta

## ADDED Requirements

### Requirement: Application Icon

The application SHALL show the Apertune icon wherever the operating system
represents the application, using artwork that is readable on light and dark
backgrounds.

#### Scenario: Running application
- **WHEN** the application window is open
- **THEN** the taskbar or Dock SHALL show the Apertune icon instead of a framework default

#### Scenario: Windows executable
- **WHEN** `apertune.exe` is shown in File Explorer
- **THEN** it SHALL show the icon embedded in the executable

#### Scenario: Linux package
- **WHEN** the application is installed from a Linux package
- **THEN** the package SHALL install a desktop entry and hicolor theme icons
- **THEN** the window's app ID SHALL match the name of the desktop entry
