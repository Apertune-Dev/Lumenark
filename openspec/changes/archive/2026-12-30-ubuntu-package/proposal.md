# Proposal: Ubuntu Package

## Why
Releases have an RPM for Fedora, but Ubuntu users have to unpack an archive. It has no menu entry, and does not install the
libraries that Lumenark needs. The project owner asked for a `.deb` package in future releases.

## What Changes
- Releases contain a `.deb` package for x86_64 and aarch64, for Ubuntu 22.04 and later
- The release workflow installs and starts it on Ubuntu before it publishes anything
