## Summary

Assistants that use Lumenark through MCP can start and stop imports, and use the AI features that the app has: noise
removal, masks of the sky, a subject, and people, and keywords from the provider that the user chose.

## Why

The specification requires both since the start, but assistants could only look at imports. A photographer could not say
"import the card and darken the skies".

## Decisions

- **Imports leave files alone.** They stay where they are, or are copied to the folder that the user chose for imports in
  the app. An assistant cannot name another folder to write to, and source files are never deleted, even if the user has
  the app delete them
- **Only features that exist.** The specification listed tools for sharpening, culling, and edits by instruction. The app
  has no such features, so these tools are removed from it. Assistants edit by instruction with the develop tools already
- **People** are added to the masks, because the app finds them
- **A permission of its own for assistants.** The app promised that photos are only sent when the user asks. Sending
  photos that an assistant chose to another computer therefore needs a second switch, which is off. Providers on this
  computer need none
- **Results are edits.** Masks become layers and noise removal an amount, each as one step of the history

## Out of scope

- Exports by assistants
- Continuing imports, because one from the app can have been set to delete its source files
- Undoing an import of an assistant in the app
- Enlargement, which only exists in exports and prints
