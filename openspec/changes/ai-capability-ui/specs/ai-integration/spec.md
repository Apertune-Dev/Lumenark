# AI Integration Spec Changes

## ADDED Requirements

### Requirement: Auto-Tagging UI

The system SHALL provide an "Auto-Tag" button in the Library details panel
that sends selected photos to the AI provider assigned to the AutoTagging
capability and applies the returned keywords to the photos in the catalog.

#### Scenario: Auto-tag selected photos
- **WHEN** a user selects photos and clicks "Auto-Tag"
- **THEN** each photo SHALL be sent to the assigned provider
- **THEN** returned keywords SHALL be created (if needed) and assigned to each photo
- **THEN** progress SHALL be visible in the status bar

#### Scenario: No provider assigned
- **WHEN** a user clicks "Auto-Tag" with no provider assigned to AutoTagging
- **THEN** an error SHALL direct the user to configure a provider in Settings

#### Scenario: Remote provider warning
- **WHEN** the assigned provider is remote and the user has not acknowledged
  the cloud warning
- **THEN** the operation SHALL NOT proceed
- **THEN** an error SHALL direct the user to acknowledge the warning in Settings
