# Platform Spec Delta

## ADDED Requirements

### Requirement: Complete Releases

A release SHALL only be published if it contains the programs for all supported
platforms. macOS programs SHALL be available as an app that Finder can open.

#### Scenario: One platform fails to build
- **WHEN** the build fails for one platform
- **THEN** no release SHALL be published
