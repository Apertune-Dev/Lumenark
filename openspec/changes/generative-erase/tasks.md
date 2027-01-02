# Tasks: Generative Erase

## 1. Before continuing

- [x] Compare ready-made networks with a license that fits
- [x] Write down the requirements
- [ ] Decide about the network and how users get it, and record it in `docs/decisions/`

## 2. Network

- [ ] Add the network with its source, conversion, and measurements, and with entries in `docs/dependencies.md` and `NOTICE`
- [ ] Run it on the graphics card, and on the processor without one or if the card fails

## 3. Edits and pixels

- [ ] Save erased objects as repairs in a new version of the edit format, with an upgrade from the version before
- [ ] Show them in previews and exports, with and without a graphics card, and in HDR photos
- [ ] Erase in the background, with progress and a way to stop

## 4. Interface and assistants

- [ ] Mode **Erase** in the repair tool, with texts in English and German
- [ ] MCP tool `ai_erase`

## 5. Proof and documents

- [ ] Try it in the running app with people, signs, and power lines in large RAW photos
- [ ] Update the documents, and archive this change

## Notes

- "Non-destructive, for the whole picture" was understood like this: an erased object is part of the edits of the photo
  and is not limited to a layer. It was a wish for AI sharpening, object removal, and more masks together. The other two are not
  part of this change, and are not specified here.
- `ai-integration` says that content-aware remove is applied as a layer. This change makes it a repair, because masks,
  pickers, and the lens correction must see the photo without the object.
