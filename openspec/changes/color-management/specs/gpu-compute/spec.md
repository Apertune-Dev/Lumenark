# GPU Compute Spec Changes

## MODIFIED Requirements

### Requirement: Matching Renderers

The GPU and CPU renderers SHALL produce the same image from the same edit graph,
within 1/255 per channel in 8-bit sRGB output, or 3/255 in channels that are nearly black
while another one is bright.

#### Scenario: Export without a GPU
- **WHEN** the same edit is exported once on the GPU and once on the CPU
- **THEN** no visible difference SHALL exist between them
