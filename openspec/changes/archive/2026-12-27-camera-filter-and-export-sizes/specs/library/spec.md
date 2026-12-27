# Library Delta

## MODIFIED Requirements

### Requirement: Library Filter Bar

The library SHALL provide a filter bar above the grid view with quick-access
controls for the most common filters.

#### Scenario: Filter by rating
- **WHEN** a user clicks a star rating in the filter bar
- **THEN** the grid SHALL show only photos with that rating or higher
- **THEN** clicking again SHALL clear the filter

#### Scenario: Filter by color label
- **WHEN** a user clicks a color label dot in the filter bar
- **THEN** the grid SHALL show only photos with that color label

#### Scenario: Filter by flag
- **WHEN** a user clicks the pick/reject flag icons in the filter bar
- **THEN** the grid SHALL show only photos with that flag state

#### Scenario: Combined filters
- **WHEN** a user applies multiple filters (e.g. 4+ stars AND green label)
- **THEN** the grid SHALL show only photos matching ALL active filters
- **THEN** the active filter count SHALL be displayed
- **THEN** a "clear all filters" button SHALL reset the view

#### Scenario: Filter by date range
- **WHEN** a user selects a date range in the filter bar
- **THEN** the grid SHALL show only photos captured within that range

#### Scenario: Filter by camera and lens
- **WHEN** a user chooses one or more cameras or lenses in the filter bar
- **THEN** the menus SHALL offer those of the photos in the library
- **THEN** the grid SHALL show only photos taken with any of the chosen ones, compared by the complete name

#### Scenario: A rule with a camera that is not in the library
- **WHEN** the rule of a smart folder contains a camera without photos in the library
- **THEN** the menu SHALL still show it, so that the user can remove it
