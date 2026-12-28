# AI Integration Spec Changes

## ADDED Requirements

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
