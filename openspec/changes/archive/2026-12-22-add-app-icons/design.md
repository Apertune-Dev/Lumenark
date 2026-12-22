# Design: Application Icons

- **Dark tile behind the mark.** The mark has light and grey parts that would
  disappear on a light taskbar.
- **Separate drawing at 32 px and below.** The gaps in the mark blur at those
  sizes, so the small version closes them and fills more of the tile.
- **macOS has its own artwork.** Apple's icon grid needs a margin and a shadow.
- **`winresource` embeds the Windows icon.** Windows reads the icon of a file from
  its resources, which Rust cannot write without a resource compiler. It is a
  build dependency only and does nothing for other targets.
- **App ID `apertune`.** Wayland ignores icons set by the window and looks up a
  desktop entry with the same name as the app ID.
