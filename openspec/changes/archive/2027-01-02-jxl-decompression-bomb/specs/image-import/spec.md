## MODIFIED Requirements

### Requirement: WebP and Standalone JPEG XL Photos

The system SHALL open and import still WebP and standalone JPEG XL (`.jxl`) photos when
their installed providers are available, preserving dimensions, orientation, ICC color,
EXIF, and XMP metadata as stored by the format. WebP pixels SHALL use libwebp. JPEG XL
pixels SHALL use libjxl; `jxl-oxide` SHALL be used only for header and metadata parsing.
The original file SHALL NOT change. JPEG XL photos SHALL have at most 65535 pixels per
side, and the decoder SHALL NOT allocate more than 1 GiB of memory.

#### Scenario: Installed WebP provider
- **WHEN** a user imports a still WebP photo and libwebp is installed
- **THEN** the photo SHALL be decoded with its metadata and orientation
- **THEN** its thumbnail SHALL be generated

#### Scenario: Installed JPEG XL provider
- **WHEN** a user imports a supported still JPEG XL photo and libjxl is installed
- **THEN** libjxl SHALL decode the pixels and the photo SHALL retain its color and metadata
- **THEN** ProRAW decoding SHALL remain independent through `flashraw`

#### Scenario: Missing provider
- **WHEN** the required libwebp or libjxl provider is unavailable
- **THEN** the import SHALL report the missing provider and recovery guidance
- **THEN** the photo SHALL NOT be silently replaced by another decoder or preview

#### Scenario: Unsupported JPEG XL variant
- **WHEN** a JPEG XL file is animated, uses an unsupported color model, or requests JPEG reconstruction
- **THEN** the import SHALL explain the unsupported variant rather than presenting a partial image

#### Scenario: JPEG XL with excessive dimensions
- **WHEN** a JPEG XL file declares width or height greater than 65535 pixels
- **THEN** the import SHALL reject the file with an explanation before any pixel decoding
- **THEN** no large allocation SHALL be attempted

#### Scenario: JPEG XL exceeding memory limit
- **WHEN** the decoder reports an output buffer or ICC profile size greater than 1 GiB
- **THEN** the decode SHALL fail with an error rather than attempting the allocation
