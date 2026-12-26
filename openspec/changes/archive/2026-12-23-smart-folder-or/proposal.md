# Proposal: Smart Folder OR Conditions

## Why

Smart folder rules currently combine all filter conditions with AND. A user
cannot create a smart folder like "rated 3+ OR labeled red" — both conditions
must be met. The roadmap lists this as a known gap: "Rules of smart folders
combine all conditions with AND."

## What Changes

- Add `match_any: bool` to `PhotoFilter` (default: `false` = AND)
- When `match_any` is true, any active filter condition matches (OR)
- The place/membership check remains ANDed (a photo must be in the place)
- UI toggle in the filter bar: "Match all" / "Match any"
- Persisted as part of smart folder rules

## Decisions

- Empty filter in OR mode matches everything (same as AND mode) — no active
  conditions means no filtering
- Only "active" conditions participate in OR (e.g., `min_rating = 0` is
  inactive and doesn't match everything)
- The place check (folder/keyword membership) is always ANDed — OR applies
  only to filter conditions (rating, labels, flag, dates, text)

## Not in this change

- Multiple places in one rule (e.g., "folder A OR folder B") — separate gap
- Nested AND/OR groups — flat OR only
