# GPU Compute Spec Changes

## MODIFIED Requirements

### Requirement: Matching Renderers

The GPU and CPU renderers SHALL produce the same image from the same edit graph,
within 1/255 per channel in 8-bit sRGB output.

#### Scenario: Export without a GPU
- **WHEN** the same edit is exported once on the GPU and once on the CPU
- **THEN** no channel of any pixel SHALL differ by more than 1/255 before encoding
