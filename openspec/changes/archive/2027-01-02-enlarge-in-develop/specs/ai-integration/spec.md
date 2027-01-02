## MODIFIED Requirements

### Requirement: AI Operations as Layers

AI operations that modify images SHALL be non-destructive parts of the edit graph, not destructive pixel operations.
Sharpening and content-aware remove SHALL be applied as layers. Noise removal SHALL be a setting for the whole
photo, before all other edits. Enlargement SHALL be a setting for the whole photo, after all other edits.

#### Scenario: AI denoise is not destructive
- **WHEN** a user applies AI denoise
- **THEN** the edit graph SHALL contain its amount, and not the pixels of the result
- **THEN** it SHALL be possible to turn it off, change its amount, and undo it

### Requirement: Built-in Enlargement Network

The system SHALL contain a neural network that doubles the size of a photo. It SHALL work without configuration, provider, download, or
network connection. It SHALL run on the graphics card, and on the processor if there is none or if the card
fails. It SHALL keep light that is brighter than white and colors outside of sRGB. It SHALL be trained only with photos whose license allows
commercial use and changes, and SHALL NOT restrict what users do with the results.

#### Scenario: Without a graphics card
- **WHEN** a user enlarges a photo on a computer without a graphics card
- **THEN** the processor SHALL do it, with visible progress

#### Scenario: Borders of the calculated squares
- **WHEN** a photo is larger than what the network gets at once
- **THEN** the places where two squares meet SHALL NOT be visible

#### Scenario: Better network for edits
- **WHEN** a later version of the app has a better network
- **THEN** photos whose edits enlarged them before SHALL still look the same
