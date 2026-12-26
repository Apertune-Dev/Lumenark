# Develop Spec Changes

## MODIFIED Requirements

### Requirement: Soft Proof Matches the Export

A soft proof SHALL convert photos to the RGB or CMYK profile of the printer in the same way as an
export with this profile, intent, and black point compensation. It SHALL show the colors that the
profile tells for paper, relative to its white.

#### Scenario: Export after a soft proof
- **WHEN** a user exports a photo with the same settings as the soft proof
- **THEN** the file SHALL look like the soft proof in another color-managed app

#### Scenario: Black on matte paper
- **WHEN** a soft proof shows a black area for a paper on which black is dark gray
- **THEN** the area SHALL be dark gray

#### Scenario: Gamut warning
- **WHEN** the gamut warning is on
- **THEN** the same colors SHALL be marked for every intent
