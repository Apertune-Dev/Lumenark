# Design: Masks of People

See ADR-045 for the choice of the models.

## Finding people

1. The photo, with corrected lens and repairs, is reduced to 1536 pixels. Dark RAW photos are made brighter for the
   search only
2. The first model searches for faces in the whole photo and in overlapping parts of a half and a quarter of its size. It gets the photo turned as the
   user sees it. If there is no face, it also tries the photo lying on its sides
3. The second model finds 478 points in each face. It also says whether this is a face at all
4. The third model looks at the whole photo, at each upper body, and at each head, which replace each other from
   coarse to fine. A guided filter then moves the edges to those in the photo

## Parts

- Hair, clothes, and skin come from the third model. Eyes, irises, eyebrows, lips, and teeth are drawn from the points,
  and hands or hair in front of them are left out
- Face skin leaves out eyes, eyebrows, and the mouth, because it is mostly used for smoothing
- The head includes hats, glasses, and face masks, but not the neck

## Several people

Areas grow from each face over the body, and slowly over everything else and
across edges in the photo. That separates people who do not touch each other, and is a good guess for others. The mask stores where the chosen faces are, not a number, so that it fits after another search.

## Not in this change

- Masks of the sky, animals, and objects, and finding the background by itself (inverting the mask of people does that)
- Using the graphics card
- Commands for assistants (MCP), which cannot create subjects either
