# Design: Red Eyes

See ADR-052 for the main decisions.

## What is red

- Red has to be much stronger than green and blue, and these two have to be similar. Brown eyes and skin have more green than
  blue
- The change grows gradually with these differences, so there is no visible edge around the pupil
- A red pixel gets the brightness of its green and blue, made darker. Reflections of lamps are white, so they stay

## Finding them

1. People are searched as for masks, which gives the center and the size of each iris
2. Both are looked at in the photo with enough pixels for small faces
3. An eye counts if a good part of it is red, and much more than the skin around it. Red light on the whole face is not a red eye

## In the app

- A red eye has no source, so there is no second circle, and "Other source" is disabled
- Changing a red eye to Heal or Clone finds a source for it

## Not in this change

- The eyes of animals
- Commands for assistants (MCP), which cannot create repairs either
