# Masking Spec Changes

## ADDED Requirements

### Requirement: Dodging and Burning

The system SHALL offer a tool that makes parts of the photo lighter (dodge) or darker (burn) by painting, for all tones, or only for
shadows, midtones, or highlights. The first stroke SHALL create a normal layer for the chosen direction and tones, and later ones SHALL
use the same layer. Each stroke SHALL add to earlier ones, up to the full strength of the layer. One stroke SHALL be even, also where it
crosses itself. The tool SHALL keep its own brush settings. Strokes of other masks SHALL NOT add up.

#### Scenario: Painting a place several times
- **WHEN** a user dodges the same place with several weak strokes
- **THEN** it SHALL become lighter with each of them

#### Scenario: Only shadows
- **WHEN** a user burns shadows with a stroke over dark and bright parts
- **THEN** only parts that are dark in the unedited photo SHALL become darker

#### Scenario: Another choice
- **WHEN** a user changes the direction or the tones
- **THEN** new strokes SHALL go to another layer, and earlier ones SHALL stay as they are

#### Scenario: Removing some of it
- **WHEN** a user holds Alt when starting a stroke
- **THEN** the stroke SHALL make the change weaker there

#### Scenario: Continue later
- **WHEN** a user opens the photo again and chooses the tool
- **THEN** it SHALL continue on the layer for the same choice, unless the user renamed it
