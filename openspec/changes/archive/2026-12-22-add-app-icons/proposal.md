# Add Application Icons

## Why

The app showed the default egui icon, and the Windows executable and the Fedora
package had no icon at all.

## What

- Add icons for Windows, macOS and Linux, drawn from the logo in `assets/logo/`
- Show the icon on the running window, taskbar and Dock
- Embed the icon in `apertune.exe`
- Install a desktop entry and theme icons with the Fedora RPM

## Out of Scope

- A macOS `.app` bundle, which Finder needs to show the icon. The `.icns` is ready for it
- A Windows installer
- Installing the desktop entry from the shell, npm and Homebrew installers
