# Delta: MCP Server

## MODIFIED Requirements

### Requirement: AI Tools

The MCP server SHALL offer the AI features that the application has, and only those:

- `ai_denoise` — remove noise with the built-in network
- `ai_mask_sky` — add a layer for the sky
- `ai_mask_subject` — add a layer for what stands out in a box
- `ai_mask_people` — add a layer for parts of people
- `ai_erase` — replace an object with what is probably behind it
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

#### Scenario: Erase an object
- **WHEN** an MCP client calls `ai_erase` with the strokes that cover an object
- **THEN** the photo SHALL get one repair that replaces it
- **THEN** other requests SHALL be possible while the network runs

#### Scenario: The file changes while erasing
- **WHEN** the file of the photo is replaced before the network is done
- **THEN** no repair SHALL be added
