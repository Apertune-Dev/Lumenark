# Layers Spec Delta

## MODIFIED Requirements

### Requirement: Layer Types

The system SHALL support the following layer types:

- **Fill layer** — applies an adjustment to the entire image (equivalent to a
  global develop operation, but as a layer)
- **Adjustment layer** — applies an adjustment through a mask
- **Image layer** — overlays another image (for compositing)
- **Text layer** — overlays text (for watermarking workflows)

Clone and heal SHALL NOT be layers. They repair the photo below all layers.

#### Scenario: Adjustment layer with mask
- **WHEN** a user creates an exposure adjustment layer and paints a brush mask
- **THEN** the exposure adjustment SHALL only affect the painted region
