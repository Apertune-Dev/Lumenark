# Proposal: History Says What Changed on a Layer

## Why
The project owner tested 1.0.0-alpha5 and changed the colors of a masked layer. The history only listed "Layer “…”" for each of
these steps, so it looked as if edits were missing. All steps were saved and could be undone, but nobody could tell them apart.

## What Changes
- A step that changed one layer names the layer and the change, such as "“Sky”: Color", "“Sky”: Exposure", or "“Sky”: Mask"
- Steps in the history of existing photos get these names as well, because names are found by comparing the saved states
