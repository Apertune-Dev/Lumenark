# Proposal: Mark Sharper Photos in the Library

## Why

The import view marks the sharper photos of a group, and starts with one of them. In the Library, a burst could start with
a blurred photo as the one that stays, and **Remove the rest** then chose the sharp ones.

## What changes

1. Similar photos of the Library that are clearly sharper than others have the mark **Sharper**
2. One of them stays by default, instead of simply the first one with the most pixels

It is only a hint, with the same measurement and limits as in the import view
([evaluation](../2026-12-28-import-sharpest/evaluation.md)).

## Out of scope

- Storing the sharpness in the catalog
- Faces and closed eyes ([change](../2027-01-01-faces-and-eyes/))
