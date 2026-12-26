# Library Spec Changes

## MODIFIED Requirements

### Requirement: Smart Folder Rules

Smart folder rules SHALL support both AND and OR combination of filter
conditions. The `PhotoFilter.match_any` field SHALL control the combination
mode: `false` (default) requires all active conditions to be met (AND);
`true` requires any active condition to be met (OR). The place/membership
check SHALL always be ANDed with the filter result.

#### Scenario: OR mode matches any condition
- **WHEN** a smart folder rule has `match_any = true`, `min_rating = 3`, and `labels = [Red]`
- **THEN** photos rated 3+ SHALL be included (even without the red label)
- **THEN** photos labeled red SHALL be included (even with rating < 3)
- **THEN** photos with rating < 3 and no red label SHALL be excluded

#### Scenario: Empty filter in OR mode
- **WHEN** a filter has `match_any = true` and no active conditions
- **THEN** all photos in the place SHALL be included

#### Scenario: Backward compatibility
- **WHEN** an existing smart folder rule is loaded (no `match_any` field)
- **THEN** it SHALL default to AND mode (`match_any = false`)
