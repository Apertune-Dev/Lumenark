## ADDED Requirements

### Requirement: Process-2012 Tone and White-Balance Mapping

Mapping version 1 SHALL map finite, in-range `crs:Exposure2012`, `crs:Contrast2012`, `crs:Highlights2012`, `crs:Shadows2012`, `crs:Whites2012`, `crs:Blacks2012`, `crs:Temperature`, and `crs:Tint` values into the corresponding base adjustments. Values outside Lumenark's representable ranges SHALL be reported and skipped rather than silently clamped.

#### Scenario: Independent golden tone mapping
- **WHEN** a golden fixture contains known Process-2012 tone and white-balance values
- **THEN** the resulting base adjustments SHALL equal independently calculated expected values
- **THEN** absent properties SHALL retain their starting values and present neutral values SHALL be applied intentionally

#### Scenario: Unrepresentable white balance
- **WHEN** a Camera Raw temperature or tint is outside Lumenark's representable adjustment range
- **THEN** that property SHALL remain unapplied and be reported
- **THEN** other valid supported properties SHALL remain eligible for mapping

### Requirement: Process-2012 Color and Detail Mapping

Mapping version 1 SHALL map finite, in-range `crs:Vibrance`, `crs:Saturation`, `crs:Sharpness`, `crs:SharpenRadius`, `crs:LuminanceNoiseReduction`, `crs:LuminanceNoiseReductionDetail`, and `crs:ColorNoiseReduction` values into the corresponding base adjustments. Invalid, duplicate, and out-of-range values SHALL be reported per property and skipped.

#### Scenario: Independent golden color and detail mapping
- **WHEN** a golden fixture contains known Process-2012 color, sharpening, and noise-reduction values
- **THEN** the resulting base adjustments SHALL equal independently calculated expected values

#### Scenario: Invalid and duplicate values
- **WHEN** a recognized property is non-numeric, non-finite, out of range, or duplicated across RDF descriptions
- **THEN** that property SHALL NOT be applied
- **THEN** the report SHALL identify the property and issue while other valid supported fields remain eligible for mapping

### Requirement: Unsupported Develop Semantics

Geometry, local masks, curves, named white-balance presets, color mixer/grading, darktable history, and unknown develop properties SHALL NOT be applied by mapping version 1. Each unsupported property SHALL be reported and preserved in the source XMP.

#### Scenario: Unsupported develop semantics
- **WHEN** a sidecar contains geometry, local masks, curves, named white-balance presets, color mixer/grading, darktable history, or unknown develop properties
- **THEN** those settings SHALL NOT be applied by mapping version 1
- **THEN** each unsupported property SHALL be reported and preserved in the source XMP

### Requirement: Mapping Does Not Claim Pixel Identity

Third-party parameter mappings SHALL be presented as compatibility mappings, not as guaranteed pixel-identical rendering. White-balance Kelvin conversion SHALL use Lumenark's existing representation and SHALL reject values that would require clamping.

#### Scenario: Approximation is explicit
- **WHEN** a user reviews a foreign develop compatibility report
- **THEN** the report SHALL identify the mapping version and any assumptions or unsupported fields
- **THEN** the report SHALL NOT claim that different applications render identically
