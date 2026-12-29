## MODIFIED Requirements

### Requirement: AI Tools

The MCP server SHALL offer the AI features that the application has, and only those:

- `ai_denoise` — remove noise with the built-in network
- `ai_mask_sky` — add a layer for the sky
- `ai_mask_subject` — add a layer for what stands out in a box
- `ai_mask_people` — add a layer for parts of people
- `ai_auto_tag` — suggest keywords, and add them if the client asks for it

Features that need a provider SHALL use the one that the user chose in the application. Results that change a photo SHALL
be edits that can be undone, with one history step for each call and photo.

#### Scenario: Mask of the sky
- **WHEN** an MCP client calls `ai_mask_sky` for a photo with a sky
- **THEN** the photo SHALL get a layer that only changes the sky, and the result SHALL have the ID of the layer
- **THEN** other requests SHALL be possible during the search

#### Scenario: Nothing is found
- **WHEN** there is no sky, subject, or person in the photo
- **THEN** the tool SHALL return an error with `data.kind` = `nothing_found`, and the edits SHALL stay the same

#### Scenario: The photo changes during the search
- **WHEN** the lens correction, repairs, or rotation change before the mask is found
- **THEN** no layer SHALL be added, because the mask would not fit

#### Scenario: Keywords
- **WHEN** an MCP client calls `ai_auto_tag` without `apply`
- **THEN** the result SHALL have the keywords for each photo, and the catalog SHALL stay the same except for the audit log
- **THEN** the call SHALL be in the audit log before the first photo is sent

### Requirement: Import Tools

The MCP server SHALL expose import operations:

- `import_folder` — import a folder into the catalog
- `import_stop` — stop an import that this server runs
- `import_status` — show the state of imports

Files SHALL stay where they are or be copied to the folder that the user chose for imports in the application. The server
SHALL NOT delete source files, and SHALL NOT write to a folder that the client names. It SHALL run one import at a time.

#### Scenario: State of an import
- **WHEN** an MCP client calls `import_status` with the `id` of an import
- **THEN** the server SHALL return its state, progress, and result, and a limited number of its photos

#### Scenario: Import a folder
- **WHEN** an MCP client calls `import_folder` with a folder that contains photos
- **THEN** the server SHALL return the ID of the import at once
- **THEN** the photos SHALL be imported by the same workflow as in the desktop application
- **THEN** `import_status` SHALL show this import

#### Scenario: The user has source files deleted
- **WHEN** the application is set to delete source files after an import, and an MCP client imports a folder
- **THEN** the source files SHALL stay

#### Scenario: The client disconnects
- **WHEN** the server ends during an import
- **THEN** the import SHALL be interrupted, imported photos SHALL stay, and the application SHALL be able to continue it

## ADDED Requirements

### Requirement: Permission for Assistants to Send Photos

The server SHALL send a photo to another computer only if the user allowed this provider for their own requests and also
for assistants. The second permission SHALL be off at first, SHALL count for one server address, and SHALL NOT be
changeable through MCP. Settings profiles SHALL NOT contain it.

#### Scenario: Only the user's own requests are allowed
- **WHEN** an MCP client calls `ai_auto_tag`, and the provider is on another computer that is not allowed for assistants
- **THEN** no photo SHALL be sent
- **THEN** the error SHALL name the server and where the user can allow it
