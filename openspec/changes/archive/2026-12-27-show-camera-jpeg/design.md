# Design: JPEG of RAW and JPEG Pairs

- The JPEG still has no edits of its own (ADR-028). `open_camera_jpeg` makes a session with the information of the RAW photo
  and the pixels of the JPEG, which is never saved. Previews and exports use the same code as for other photos
- The view stays on for the next photos, to compare what the camera made of many of them. Changing an edit, choosing a tool,
  "Before", and another module switch it off. Only one JPEG is in memory
- The second window, the 100% view, and the histogram keep showing the edited photo
- The export encodes the JPEG again, so that size, watermark, metadata, and color space are what the user chose. The file name
  follows the RAW photo as usual. The preview in Export shows the JPEG as well
- A missing JPEG is an error and not replaced by the RAW photo, because nobody would notice
