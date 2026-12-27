# Proposal: Add to the Export Queue from Develop

## Why

- The export button in Develop left Develop and replaced the queue, so photos could not be collected while editing
- Exported photos stayed in the queue, so opening the Export module did not take the photo that is selected now

## What Changes

- The button adds the open photo to the queue and stays in Develop, also while an export runs
- If no photo waits in the queue, opening the Export module queues the selected photos or the open one
- If exporting a selection from the Library replaces photos that wait in the queue, the user is told

## Impact

- `lumenark-app` only
