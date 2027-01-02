## MODIFIED Requirements

### Requirement: AI Operations as Layers

AI operations that modify images SHALL be non-destructive parts of the edit graph, not destructive pixel operations.
Sharpening SHALL be an adjustment of the whole photo or of a layer. Content-aware remove SHALL be applied as layers. Noise removal
SHALL be a setting for the whole photo, before all other edits. Enlargement SHALL be a setting for the whole photo, after all other edits.

#### Scenario: AI denoise is not destructive
- **WHEN** a user applies AI denoise
- **THEN** the edit graph SHALL contain its amount, and not the pixels of the result
- **THEN** it SHALL be possible to turn it off, change its amount, and undo it

## ADDED Requirements

### Requirement: Built-in Sharpening Network

The system SHALL contain a neural network that makes photos sharper that are a little out of focus, moved, or soft because of the
lens. It SHALL work without configuration, provider, download, or network connection. It SHALL run on the graphics card, and on the
processor if there is none or if the card fails. The user SHALL be told if the card failed. It SHALL only change how bright the
pixels of a photo are, so that it adds no colors. It SHALL be trained only with photos whose license allows commercial use and
changes, and SHALL NOT restrict what users do with the results.

#### Scenario: Computer without a graphics card
- **WHEN** a user sharpens a photo on a computer without a graphics card
- **THEN** the processor SHALL do it, with the progress shown

#### Scenario: Photo that is already sharp
- **WHEN** a user sharpens a photo that is already sharp
- **THEN** it SHALL stay almost the same, without bright or dark lines along its edges

#### Scenario: Borders of the calculated squares
- **WHEN** a photo is larger than what the network gets at once
- **THEN** the places where two squares meet SHALL NOT be visible

#### Scenario: Stopping
- **WHEN** a user turns the sharpening off or opens another photo while the network runs
- **THEN** it SHALL stop within 3 seconds

#### Scenario: Better network
- **WHEN** a later version of the app has a better network
- **THEN** photos that were edited before SHALL still look the same
