## MODIFIED Requirements

### Requirement: AI Operations as Layers

AI operations that modify images SHALL be non-destructive parts of the edit graph, not destructive pixel operations.
Sharpening and content-aware remove SHALL be applied as layers. Noise removal SHALL be a setting for the whole
photo, before all other edits.

#### Scenario: AI denoise is not destructive
- **WHEN** a user applies AI denoise
- **THEN** the edit graph SHALL contain its amount, and not the pixels of the result
- **THEN** it SHALL be possible to turn it off, change its amount, and undo it

## ADDED Requirements

### Requirement: Built-in Noise Removal Network

The system SHALL contain a neural network that removes noise. It SHALL work without configuration, provider, download,
or network connection. It SHALL run on the graphics card, and on the processor if there is none or if the card
fails. The user SHALL be told if the card failed.

#### Scenario: Computer without a graphics card
- **WHEN** a user removes noise on a computer without a graphics card
- **THEN** the processor SHALL do it, with the progress shown

#### Scenario: Stopping
- **WHEN** a user turns noise removal off or opens another photo while the network runs
- **THEN** it SHALL stop within 3 seconds

#### Scenario: Better network
- **WHEN** a later version of the app has a better network
- **THEN** photos that were edited before SHALL still look the same
