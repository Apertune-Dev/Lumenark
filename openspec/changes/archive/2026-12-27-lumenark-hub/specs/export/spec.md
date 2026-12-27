# Export Delta

## ADDED Requirements

### Requirement: Publish to a Gallery

While the owner of a Hub is connected, the Export module SHALL offer a gallery as a destination, instead of files or in
addition to them. Published photos SHALL go through the same steps as exported files, with the edits, size, output sharpening,
metadata, and watermark. They SHALL be reduced JPEG or WebP pictures in sRGB, with a size and quality of their own.
Originals SHALL NOT be sent to a gallery.

#### Scenario: Watermark of the project
- **WHEN** a user publishes photos from a project with a watermark
- **THEN** the published photos SHALL have this watermark

#### Scenario: No watermark
- **WHEN** neither the project nor the settings have a watermark
- **THEN** the photos SHALL be published without one
- **AND** the dialog SHALL have said so before

#### Scenario: Files and gallery
- **WHEN** a user exports TIFF files and publishes the same photos
- **THEN** the files SHALL be TIFF, and the gallery SHALL get JPEG or WebP

#### Scenario: Photo is too large
- **WHEN** an encoded photo is larger than the Hub accepts
- **THEN** it SHALL be reported with the reason and what to change
- **AND** the other photos SHALL still be published

### Requirement: Permissions of a Gallery

Before a gallery is created, the application SHALL ask what visitors may do: "View", "Comment", or "Comment and rate".
Each one includes those before it, and rating includes stars and color marks. Visitors SHALL NOT be able to edit. It SHALL also ask which of these come back into Lumenark, and when the link ends. The user SHALL be
able to change the permissions and the end later, and to end the link at once.

#### Scenario: View only
- **WHEN** a user chooses that visitors may only view
- **THEN** the choices for what comes back SHALL be disabled

#### Scenario: Comments but no ratings come back
- **WHEN** visitors may comment and rate, and the user only brings back comments
- **THEN** ratings of visitors SHALL NOT be shown on the photos in the Library

#### Scenario: End of the link
- **WHEN** a user creates a gallery
- **THEN** it SHALL have an end, with 30 days as the suggestion

#### Scenario: End the link now
- **WHEN** a user ends the link of a gallery
- **THEN** visitors SHALL NOT be able to open it any more
- **AND** feedback that was received SHALL stay in the Library

### Requirement: Metadata of a Gallery

The user SHALL choose which metadata visitors see. Metadata that is not chosen SHALL NOT be sent. The location SHALL be off
for each new gallery, no matter what was chosen for the last one.

#### Scenario: Location is off
- **WHEN** a user publishes a photo with a location and does not turn the location on
- **THEN** neither the request nor the published file SHALL contain it

### Requirement: Publishing in the Background

Publishing SHALL run in the background with progress, and SHALL be able to be canceled. It SHALL continue after a lost
connection, after a restart, and when the Hub limits the number of requests. The link SHALL only be created after the
photos were sent.

#### Scenario: Hub limits requests
- **WHEN** the Hub answers that there were too many requests
- **THEN** the application SHALL wait and continue, and show that it waits
- **AND** no photo SHALL count as failed because of it

#### Scenario: Restart
- **WHEN** the application is closed while photos are published, and started again
- **THEN** the remaining photos SHALL be published

#### Scenario: Finished
- **WHEN** all photos were sent
- **THEN** the user SHALL be able to copy and open the link, also later

#### Scenario: Publish a photo again
- **WHEN** a user publishes a photo in a gallery that already has it
- **THEN** its picture SHALL be replaced, and the feedback SHALL be kept
