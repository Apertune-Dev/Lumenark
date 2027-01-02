# Delta: AI Integration

## ADDED Requirements

### Requirement: Network for Erasing

Erasing objects SHALL work without a provider, and SHALL NOT send the photo anywhere. The network SHALL run on the graphics
card, and on the processor if there is none or if the card fails. The user SHALL be told if the card failed.

#### Scenario: Computer without a graphics card
- **WHEN** a user erases an object on a computer without a graphics card
- **THEN** the processor SHALL do it, and the user SHALL see that it is running

## MODIFIED Requirements

### Requirement: AI Operations as Layers

AI operations that modify images SHALL be non-destructive parts of the edit graph, not destructive pixel operations.
Sharpening SHALL be an adjustment of the whole photo or of a layer. Noise removal SHALL be a setting for the whole
photo, before all other edits. Enlargement SHALL be a setting for the whole photo, after all other edits. Content-aware remove SHALL be a repair, below all layers.

#### Scenario: AI denoise is not destructive
- **WHEN** a user applies AI denoise
- **THEN** the edit graph SHALL contain its amount, and not the pixels of the result
- **THEN** it SHALL be possible to turn it off, change its amount, and undo it

#### Scenario: Erasing is not destructive
- **WHEN** a user erases an object
- **THEN** the edit graph SHALL contain what was painted and what replaces it
- **THEN** it SHALL be possible to delete and undo it
