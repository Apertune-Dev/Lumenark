# Design

- **The content decides, not the time.** A longer wait would delay every photo, and a pause can always be longer
- **How the end is found:** RAW photos are unpacked by the decoder with its strict rules, which know the differences between
  cameras. JPEG, PNG, TIFF, WebP, HEIC, AVIF, and JPEG XL files say where their parts end, so their pixels are not decoded
- **JPEG files without an end mark** look the same whether a program left it out or the copy is not finished. They are not
  imported, and the user sees why. An ordinary import still takes them
- **Three answers:** complete, incomplete, and unknown. Only missing pixels count as incomplete. Anything else that looks wrong,
  such as a preview that is missing because another program changed the file, only makes the app wait longer, so that no
  usable photo is left out forever
- **Reserved space:** Some programs give a file its size first, and fill it then. Such a file ends with zeros, but so can a dark
  photo without compression. It is unknown, and waits for 30 seconds. Less than 512 zeros do not count, because cameras fill up
  the last block of a file, and their photos must not wait
- **Each file is read once more**, after it stayed the same for two seconds, and again only if it changes. Each batch of 20 is
  imported before the next one is looked at, so that a folder with many photos shows the first ones soon
- **A JPEG waits for its RAW file** for 30 seconds, as before, also if the RAW file is incomplete
- **Tethered sessions do not check**, because the app saves these files itself, and knows when they are complete
- **Ordinary imports do not check.** Users choose the files there, and may want to keep a damaged photo
