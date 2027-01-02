## MODIFIED Requirements

### Requirement: Watermarking

The system SHALL support text and image watermarks with adjustable position
(9-grid + custom offset), opacity, scale, and font selection for text. A
watermark in the settings SHALL apply to every export. The watermark of a
project SHALL replace it for exports from this project.

#### Scenario: Text watermark
- **WHEN** a user applies a "© 2025 Name" text watermark at bottom-right
- **THEN** the watermark SHALL be rendered onto the exported image
- **THEN** the original and the catalog edit SHALL NOT include the watermark

#### Scenario: Logo
- **WHEN** a user chooses a PNG, JPEG, WebP, or TIFF file as the logo and exports a photo
- **THEN** the logo SHALL be rendered onto the exported image with its colors and proportions, and its transparent parts
  SHALL stay invisible
- **THEN** the same SHALL happen after the user moved or deleted that file

#### Scenario: Something of the watermark is missing
- **WHEN** the logo or the font of a watermark is not on the computer, and the user exports a photo
- **THEN** the export of this photo SHALL fail with a message that names what is missing, and there SHALL be no file
  without the watermark
- **THEN** the same SHALL happen if the user wants a logo but did not choose one yet

#### Scenario: Several lines and other fonts
- **WHEN** a user enters a text with two lines, chooses a font of the system, and a position at the right
- **THEN** both lines SHALL have this font and end at the same place at the right

#### Scenario: Characters that the font does not have
- **WHEN** the text has characters that the chosen font does not have
- **THEN** the application SHALL tell the user to choose another font

#### Scenario: Custom offset
- **WHEN** a user drags the watermark in the preview, or changes its offset
- **THEN** it SHALL be at this place in exported images, at any place of the image, and SHALL NOT leave it

#### Scenario: Larger than the image
- **WHEN** the text or the logo does not fit into an exported image
- **THEN** it SHALL be made smaller until it fits

#### Scenario: Preview
- **WHEN** a user changes a watermark
- **THEN** the application SHALL show it on the first photo that is exported or in the project, or on a gray picture
  without one, and as it will be in the file
- **THEN** the preview SHALL follow later edits of this photo
- **THEN** the window SHALL stay responsive

#### Scenario: Global watermark
- **WHEN** a user enables a global watermark in Settings and exports a photo
- **THEN** the watermark SHALL be rendered onto the exported image

#### Scenario: Project overrides global
- **WHEN** a user exports within a project that has its own watermark, and a
  global watermark is also configured
- **THEN** the project watermark SHALL be rendered, not the global one

#### Scenario: No watermark
- **WHEN** a user exports and neither the project nor the global settings
  have a watermark enabled
- **THEN** the exported image SHALL have no watermark

#### Scenario: Watermark configuration
- **WHEN** a user edits a project's watermark in the project settings dialog
- **THEN** they SHALL be able to choose a text or a logo, and to set the 9-grid position, offset, scale, and
  opacity, and for a text the font and color (white or black)
- **THEN** switching between text and logo SHALL NOT lose the other one
