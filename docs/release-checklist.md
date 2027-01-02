# Checking a Build by Hand

What automatic checks cannot see: real screens, graphics cards, cameras, and system windows. It takes
about half an hour per computer. Work on copies of photos, and note the system and graphics card.

## Get the files

The release workflow starts the Intel package and cross-builds the Apple Silicon package on an
Intel runner. It verifies both app signatures and checks the architecture of packages it cannot
start. The **macOS** workflow runs tests on Intel for every pull request and merge. After a merge, it
also builds both architectures and checks the signed Apple Silicon app without starting it. Before a
release, make sure that these jobs have passed for the last commit, and always try the packages on
real Macs too.

Without a release: on GitHub, open **Actions → Release → Run workflow**, wait until it is done, and
download from **Artifacts** at the bottom of the run. Pushing a version tag publishes a release, which GitHub
locks: its files and name can never be changed or used again. The text at its top is
[`release-introduction.md`](../.github/release-introduction.md). Its parts **What is new** and **Before you
update** are about one version, so write them again for each release.

| System | File | First start |
|---|---|---|
| Windows | `lumenark-app-x86_64-pc-windows-msvc.zip` | If Windows warns: **More info → Run anyway** |
| macOS, Apple Silicon | `Lumenark-aarch64-apple-darwin.app.zip` | Ad-hoc signed; if macOS blocks it: **System Settings → Privacy & Security → Open Anyway** |
| macOS, Intel | `Lumenark-x86_64-apple-darwin.app.zip` | Ad-hoc signed; same |
| Fedora 44 or later | `lumenark-….x86_64.rpm` | `sudo dnf install ./lumenark-….rpm` |
| Ubuntu 22.04 or later | `lumenark_…_amd64.deb`, `lumenark_…_arm64.deb` for ARM | `sudo apt install ./lumenark_…_amd64.deb` |
| Other Linux | `lumenark-app-x86_64-unknown-linux-gnu.tar.xz` | Start `lumenark` in it |

### macOS signing

Both macOS downloads are `.app.zip` archives, not `.dmg` files. `packaging/macos/bundle.sh`
already runs `codesign --force --sign -` on the app. This creates an ad-hoc signature without an
Apple account and satisfies the local Apple Silicon signature requirement. It is not Developer ID
signing or notarization, so a downloaded, quarantined app can still produce a Gatekeeper warning;
only choose **Open Anyway** for a build you trust from the official project.

The current bundle contains one executable and resources, with no nested frameworks or helper
executables, so the script does not use `--deep`. If nested code is added later, sign each nested
bundle before signing the enclosing app.

## Licenses and installers

- [ ] Every downloaded application, source, and npm archive contains the expected `LICENSE` and `NOTICE` bytes at its documented root
- [ ] The macOS app has both files in `Contents/Resources`, the Fedora RPM has them in
      `/usr/share/licenses/lumenark`, and the Ubuntu package in `/usr/share/doc/lumenark`
- [ ] On Ubuntu, the `.deb` package installs also with a double-click, Lumenark is in the applications menu with its icon, and
      the package of a newer version replaces it and keeps the library
- [ ] The Fedora SRPM's embedded source tarball has both files at its single source root
- [ ] Shell and PowerShell installations have both files in `share/doc/lumenark` under the installation prefix
- [ ] Homebrew installations have `NOTICE` in pkgshare and retain the expected license file
- [ ] German can be chosen in Settings → General in each kind of installation: archive, RPM, `.deb`, macOS app, Homebrew, and the
      shell and PowerShell installers
- [ ] Simplified and Traditional Chinese show Chinese characters and no boxes on Linux, Windows, and macOS, also if
      the system is in English. In Traditional Chinese, full stops (。) are in the middle and not at the bottom
- [ ] **Open language folder** shows the folder on Linux, Windows, and macOS, and a file that is put there can be chosen

## Start and window

- [ ] The app starts, with the right icon in the task bar or Dock, and without a console window
- [ ] The status bar does not say "Using the slower CPU renderer"
- [ ] When nothing runs, the right end of the status bar is empty. While noise is removed from a photo, only the moving circle is there, without a number
- [ ] Text is sharp, also on a screen with 150% or 200% scaling, and after moving the window to another screen
- [ ] Making the window larger, smaller, and full screen does not flicker or crash
- [ ] The app still works after the computer was asleep
- [ ] End Lumenark in the task manager (Windows) or with **Force Quit** (macOS). The next start asks about it, and the report
      names the right system and graphics card, and not the user. **Copy and open the form** opens the browser
- [ ] On Windows and macOS, if the window cannot open, for example in a virtual machine without a graphics driver, the message names the
      log, and that file exists
- [ ] On Windows and macOS, the start after a normal end does not ask about a crash, also after Cmd+Q and **Quit** in the Dock

## Library

- [ ] **Import photos…** shows thumbnails of a folder, a memory card, and a camera connected by USB
- [ ] RAW files of your camera open with natural colors, the right way up
- [ ] Photos can be dragged onto folders and keywords, and selected with Shift and Ctrl (Cmd on macOS)
- [ ] Undo brings back a deleted folder and a removed photo
- [ ] Undo after an import asks first. It removes only the new photos and their new folders, the files stay on disk, and Redo brings back the photos with their edits. **Stop import** asks as well, and the import goes on until then
- [ ] **Find similar photos…** in the Library shows a smaller copy next to its original. Replacing it keeps the edits, undo brings both back, and files only reach the trash if that was chosen. A burst that was kept is not found again, but **Show … kept before…** does. Each choice goes on to the next photo, Ctrl+Z takes it back, and Enter after the last one only opens the question. If some photos of a burst are blurred, the others are marked as **Sharper**, and one of them stays
- [ ] A camera connected by USB: a burst becomes one stack in the import view, and a double click shows a photo large after a moment. The camera works with other programs again after the view was closed
- [ ] The import view finds a burst and a renamed copy on the same memory card and shows each as one stack that opens below its row. If some photos of a burst are blurred, the others are marked as **Sharper**, and the comparison starts with one of them. **Review groups…** compares them: X, P, and B go on to the next photo, Enter skips the rest, and Ctrl+Z takes it back. Skipped photos are not imported, and the Library does not find those again that were kept together
- [ ] Own bursts of people, with somebody who blinks, and one that is focused on the background: **Closed eyes** and **Sharper faces** are on the right photos, before the import and with **Find similar photos…**. Also with glasses, sunglasses, narrow eyes, children, and laughing people, and with a group of ten. **F** shows the faces large without waiting noticeably. The import view stays usable during the search, and no photo is marked with **Compare faces in similar photos** turned off. In German and in a window with half the width of the screen, all buttons of both comparisons and the marks on the small photos are readable, and the mark of a photo in an open stack explains itself when the pointer is on it

## Develop

- [ ] Sliders react without delay, also with three layers with masks
- [ ] The bars in the Color tab show the colors of each direction, in dark and light themes, and the handle and the mark at zero are easy to see
- [ ] Brush and gradients follow the pointer exactly, also after zooming in
- [ ] The **Edge-aware** brush stops at a roof against the sky in an own RAW photo with a graphics card, and the mask follows a quick stroke without a long delay
- [ ] The **Similarity** brush selects a colored piece of clothing in an own RAW photo with a graphics card, in light and in shadow, and follows a quick stroke without a delay
- [ ] Crop, perspective, repair, and lens correction look right and stay after a restart
- [ ] Looks change the photo as their previews show, and stay after a restart
- [ ] The **History** tab shows the camera data below the steps, and for a photo with a location a map with pictures of the area. Focus area and distance are there for a photo of a Nikon or another camera that stores them. For a locked photo of a shared project, the steps cannot be clicked, but the data can be read
- [ ] The map in the **History** tab shows an area that was seen before also without a network, after a restart. With **Show a map for photos with a location** turned off in the settings, only the coordinates and the name of the place are there
- [ ] A photo with Content Credentials shows a mark below the camera data in the **History** tab of Develop, and clicking the mark opens the window with the details. A photo without credentials shows no mark
- [ ] A camera profile (`.dcp`) from another app gives the same colors as there
- [ ] A profile made from a photo of a Calibrite ColorChecker Passport Photo 2: the chart is found, its colors look right, other photos in the same light too, and another app can open the file
- [ ] Colors look like in another color-managed app. On a wide-gamut screen, saturated colors are visible without choosing anything
- [ ] With two screens, colors are right on both, in the main and in the second window
- [ ] On Macs, colors do not flicker while the size of the window changes
- [ ] On Windows, colors stay the same when HDR is turned on, and Settings > Screen and print explains why there is no choice
- [ ] On an HDR screen (Fedora with GNOME and with KDE, Ubuntu, Windows, macOS), **HDR** in Develop makes highlights brighter than white. Buttons, panels, and ordinary parts of photos stay as they are
- [ ] HDR stays right after moving the window to another screen, changing its size, opening the second window, and turning HDR off in the system
- [ ] A HEIC photo of an iPhone and one of a Canon or Sony camera open on macOS and on Windows, upright and with the same colors as in other apps. The same for an AVIF photo
- [ ] Without the extensions of the Microsoft Store (Windows), or without a decoder for HEVC (Fedora without RPM Fusion), importing a HEIC photo says what to install
- [ ] A WebP photo and a standalone JPEG XL photo open on macOS and on Windows when libwebp and libjxl are installed, upright and with the same colors as in other apps. Without those libraries, they show the missing-codec icon with installation guidance, and importing says what to install
- [ ] WebP and AVIF exports work on macOS and on Windows, with their metadata. The Settings Codecs page lists every format with its provider, and Rescan finds a codec installed while the app was open
- [ ] Apple ProRAW photos of an iPhone 12 to 15, and of a newer one with JPEG XL, open with similar brightness as on the phone
- [ ] Importing from a camera or phone and from a memory card (with videos of a Sony or Panasonic camera, if possible) also imports the videos. A double-click opens them in the default player on Windows, macOS, and Linux
- [ ] Lens profile stored in a RAW photo (Sony, Fujifilm, Nikon Z, Panasonic, or Olympus): straight lines are straight, and color fringes at the corners disappear
- [ ] Drawing tablet on Wayland (GNOME and KDE): the pen clicks, drags, and paints, its other end erases, the lower button moves the photo, and the upper one opens menus in the Library. The same in the second window
- [ ] Tablet with a screen: the second window opens on the chosen screen, also after a restart, closes when the tablet is unplugged, and comes back with it. Strokes and the pen appear in the main window
- [ ] Keys and dial of a tablet on Wayland (GNOME and KDE): they are listed in **Settings > Pen and tablet**, pressing one shows its line, and the chosen actions work in both windows
- [ ] Touch: one finger moves the photo, two zoom it, and the palm does nothing while the pen is used
- [ ] Drawing tablet on Wayland and Windows: pressing harder changes the brush as chosen in **Settings > Pen and tablet**, without visible steps, and the field there shows the pressure. A finger on a touch screen paints with full strength
- [ ] **People** in Develop finds everyone in a group photo and in a RAW portrait. Hair, face skin, and eyes fit, and choosing one face selects only that person
- [ ] **Sky** in Develop selects the sky of own landscapes, also with clouds, trees, a lake, at night, and of a RAW photo, and says so if there is none
- [ ] **Wheel** in Develop selects the colors that the wheel shows, also in a RAW photo. Its range can be turned, made wider, and limited to strong or pale colors, and a click on the photo moves it
- [ ] **Dodge and burn** in Develop makes own portraits and landscapes lighter and darker little by little, without visible edges of the strokes, also with the pressure of a pen. Shadows, midtones, and highlights react as expected, also in RAW photos, and painting stays smooth after about a hundred strokes
- [ ] **AI noise removal** in the Detail tab makes own photos with a high ISO value clean without losing details, for each camera and also for a JPEG. It uses the graphics card on Windows, macOS, and Linux, takes a few seconds, and the app stays usable. Exports, also of several photos that got the edits pasted, look the same
- [ ] **AI enlargement** in the Detail tab shows more details in own photos when zoomed in, at 2×, 3×, and 4×, and an export looks like it at 100%. With a graphics card on Windows, macOS, and Linux it takes about a second after moving the photo, and the app stays usable. On an HDR screen and with a soft proof, colors and highlights do not change when the details appear
- [ ] Zoomed in on a photo with **AI enlargement**, **Compare** in the Library opens both photos at the same zoom. Focus mode, the second window (also with **Latest capture**), and the Library show the details, their progress, and the same percentage for the same size. An export at 4× of a photo with more than 25 megapixels says within seconds that it is too large, and stopping the upload of a gallery stops the network
- [ ] **Enlarge with AI** in Export makes own photos larger with sharp edges and natural skin, leaves, and letters, at 200%, 400%, and 400 megapixels, also from a RAW photo and a strong crop. It uses the graphics card on Windows, macOS, and Linux and takes seconds, the app stays usable, and **Cancel** stops it. A print of the result looks better than one of the normal export
- [ ] **Enlarge with AI** in Print makes a strong crop on A4 sharper than without it, on paper and in a PDF file. The app stays usable meanwhile, and **Cancel** stops it without a print. Turned and cropped photos keep their shape, and the page has the chosen size on Windows, macOS, and Linux
- [ ] **Print** on a real printer, on Linux, Windows, and macOS each: the default printer is chosen, a photo on A4 has the margins of the preview on all sides, a page in landscape format fills the paper and is not squeezed, paper of 10 × 15 cm works, two copies of two pages come out as often as chosen, and with two-sided printing turned on in the printer, two copies of one page come out on two sheets
- [ ] **Print** with the ICC profile of a real printer and paper, and the color correction of the printer turned off, looks like the soft proof
- [ ] In Print, **Text below** shows a new title after typing one for several photos in the Library and confirming the question. Undo with Ctrl+Z changes the preview
- [ ] **Text below** in Print is sharp and easy to read on paper, also below a photo that was turned
- [ ] The middle mouse button moves a zoomed photo in Develop
- [ ] HDR photos (JPEG and HEIC) of an Android phone and an iPhone are about as bright as on the phone while **HDR** is on, and the histogram continues above white
- [ ] Without an HDR screen, the **HDR** button is gray and explains why

## Export

- [ ] The folder window opens, and exported files open in other apps with the same colors
- [ ] An export of a photo with Content Credentials warns above the export button that the credentials are not kept, and the report after the export says so; a DNG export shows no warning
- [ ] An HDR JPEG is bright in Chrome on an HDR screen, and looks like the ordinary photo elsewhere
- [ ] A folder with letters like "ä" or "日本" in its name works
- [ ] Closing during an export asks what to do, and the rest can be continued after the next start

## Never tried by hand

These features only passed automatic tests, or were tried on Linux without a graphics card. Unless a line
says more, check them on Windows and macOS, with a graphics card. Remove a line once somebody did.

**Library and import**

- [ ] Import from a real camera by USB and from a memory card, on Linux, Windows, and macOS, also with RAW and JPEG pairs, presets, duplicates, and videos. Only an ordinary import from a memory card on Fedora is done
- [ ] Files and a single folder dragged from the file browser of the system onto the Library open the import view with exactly them, and dropping them while an import runs asks to wait
- [ ] The same on Wayland (GNOME and KDE), X11, Windows, and macOS: the folder under the pointer is highlighted on Wayland, and suggested in the import view. Copying and pasting text still works afterwards, also with the second window open
- [ ] Show the camera JPEG of RAW and JPEG pairs (J) in the Library and in Develop, also HEIC and photos in portrait
      format, and export it
- [ ] While more than 10,000 photos are imported, with the catalog on a hard disk if possible, the window stays responsive in Library and Develop, and no error about the catalog appears
- [ ] **Eject the memory card after the import** on Windows, macOS, and Linux, with a USB card reader, a card slot built into a computer, and, if possible, a camera that appears as a drive, and once with the folder of the card chosen with **Choose…**: the card is gone from the file browser (on Linux, not with a built-in slot or a USB reader that cannot eject), the next card in the same reader is recognized, and with a file of the card open in another program, or the card open in the file browser, either it is ejected or the report says why not
- [ ] An import that was interrupted (app closed, card or camera removed) continues without copying or deleting anything twice
- [ ] A watched folder with the software of a camera manufacturer. Tethering with real cameras on Linux and macOS
- [ ] RAW photos of real cameras, one of each that is at hand, and HEIC photos appear a few seconds after copying them into a watched
      folder, and none is listed as not complete
- [ ] On Windows and macOS, a large RAW photo that is copied into a watched folder from a slow drive or over the network appears once,
      and is complete
- [ ] During a tethered session, the second window with **Latest capture** in full screen on another screen: each new photo
      appears there with the preset of the session, while another photo is edited in the main window. Ending the session
      keeps the last photo. On Linux with Wayland, also while another application covers the main window
- [ ] The same with AI noise removal in the preset, and with a pen in the second window, which must not draw there
- [ ] Finding missing files after a disk was disconnected
- [ ] A project whose folder on disk is on a USB drive: an import, a tethered session, and an export go there. After removing
      the drive, each of them names the missing folder and creates nothing
- [ ] After moving the folder of a project with the file manager, choosing the new place in the project settings finds its photos.
      On Windows, also with other upper and lower case in the path
- [ ] Undo for photos, folders, and keywords
- [ ] Changing capture times and time zones, with photos of two cameras and with sidecars
- [ ] Metadata and sidecars exchanged with Lightroom and darktable
- [ ] The camera, lens, exposure, and place beside the grid, with RAW photos, a missing file, and a narrow panel. Holding an
      arrow key stays smooth, also with photos on a slow or network drive
- [ ] Focus points of Nikon and other cameras
- [ ] Similar photos with photos of other cameras and of people: the limits fit, and different photos are rarely suggested
- [ ] Suggesting keywords with a real Ollama server
- [ ] **Changes by assistants…** in the menu lists what an assistant did, also while the window is open, and **Show**
      selects the photos
- [ ] An assistant, such as Claude Desktop, with the settings from **Settings > AI > Assistants** on Windows, macOS, and Linux: it finds, rates, and edits photos while the app is open and closed, no console window appears, and changes show up in the app
- [ ] An assistant imports a folder with 1,000 photos while the app is open, and stops another import. It darkens a sky, brightens faces, and removes noise, and the masks fit. The settings then allow it to suggest keywords with a provider on another computer, which it cannot before
- [ ] Suggesting keywords with real accounts at Mistral AI, Anthropic, and OpenAI: the suggested models still exist, **Check connection** works, a wrong key and an account without credit are explained, and stopping works
- [ ] API keys on Windows, macOS, GNOME, and KDE: the key is in the keychain, still works after a restart, and is gone after **Remove key**
- [ ] A gallery ([guide](hub.md)) with 20 photos of a project with a watermark: turn off the network for a minute, close Lumenark, and start it again. All photos arrive, the link opens in a browser, and it does not after ending it
- [ ] Feedback for that gallery from another computer: a comment, stars, and a color appear in the Library with a badge. **Use** and undo work, and **Hide** removes the comment from the page
- [ ] A shared project ([guide](hub.md)) on two computers: a rating and an edit appear on the other one within seconds, also in the open photo. Change the same photo on both without a network: after that, one of them asks which edits to use. With **Send original files**, a RAW photo arrives and can be edited there. Without it, only a preview does, and a new one after an edit
- [ ] Feedback of a gallery ([guide](hub.md)): a visitor rates a photo while Lumenark is behind another window. The badge is there within seconds, also without any shared project
- [ ] A Hub on another computer behind nginx, with HTTPS: changes and feedback still arrive within seconds after an hour, and a RAW photo and a large painted mask arrive
- [ ] A shared project with several hundred photos: joining it shows progress, and the app stays usable meanwhile
- [ ] A shared project with another person ([guide](hub.md)), who joins with a code: with **Comment and rate**, stars work and the tools in Develop are disabled. With **Delete files for everyone**, a removed photo goes to their trash (Linux, Windows, and macOS). After they were removed, everything stays until they choose **Delete received files…**
- [ ] A Lumenark Hub on Windows, macOS, GNOME, and KDE ([guide](hub.md)): setting it up, adding a second computer, still connected after a restart, and disconnecting. **I lost my computers** works with the recovery code and shows a new one, and so does **New recovery code…**. A Hub with its own certificate authority works after that is installed in the system, and is refused before
- [ ] A Hub with a self-signed certificate ([guide](hub.md)): connecting shows the certificate with its fingerprint before anything is sent, trusting it connects and still works after a restart, declining asks again, and a changed certificate asks again. While a shared project syncs in the background, trusting a changed certificate lets the sync continue without restarting the app. Trusting while the setup form holds an entered code keeps the code in the form, and the setup proceeds with it

**Develop**

- [ ] **People > Retouch** with own portraits: blemishes are repaired and moles stay, smooth skin looks natural at 100%, and eyes and teeth look right, for light and dark skin, a beard, a group, and a RAW photo
- [ ] **Remove dark circles**, **Contour faces**, and **Remove stray hairs** with own portraits, for light and dark skin, glasses, a beard, a turned head, a group, and a RAW photo: the result looks natural at 100%, no edges or gray spots are visible on the skin, and single hairs are gone without marks in the background
- [ ] **Remove red eyes** with own photos taken with a flash: pupils look natural, the reflection stays, and normal eyes, also brown ones, do not change. The same by hand with **Red eye** in the repair tool
- [ ] **Merge to HDR…** with own photos, taken from a tripod and by hand, with people or leaves that move, and with a camera of each manufacturer: edges are sharp, nothing appears twice, and colors are like in the photo with the middle exposure. The DNG file opens in another application
- [ ] **Merge to Panorama…** with own photos taken by hand, in one row, in two rows, and all around, also with automatic exposure and people who walk: the horizon is level, and no seam is visible at 100%
- [ ] The strength of the sliders, sharpening, noise reduction, color mixer, grading, black and white, vignette, and grain, with own photos
- [ ] RAW photos of other cameras, also with X-Trans sensors and more than 40 megapixels
- [ ] Profiles of real cameras, also copied to many photos on a slow drive
- [ ] Masks for color ranges, people, and the sky, and masks on photos with a corrected lens
- [ ] Lens correction with photos of straight lines, repairs, and perspective
- [ ] Layer templates with real photos, and the node view with many layers
- [ ] Previews while moving a slider, with a soft proof and with plugins
- [ ] Lightroom/Camera Raw develop import with real, properly licensed sidecars on Linux, Windows, and macOS: global tone and color mappings apply on initial import, the per-field report is correct, catalog-wins and confirmed re-import preserve unrelated edits, and unsupported fields stay in the source XMP

**Window and settings**

- [ ] Focus mode, especially the title bar, and the second window with screens of different scale
- [ ] Themes, settings profiles, and backups with looks and plugins, exchanged between two systems
- [ ] Collaboration name: OS-default fallback, valid and invalid saves, reset, and persistence after restart on Linux, macOS, and Windows
- [ ] Switching and exporting settings profiles neither changes nor contains the local Collaboration name
- [ ] The About dialog: version, licenses, and links
- [ ] A backup of a large catalog

**Library and photo comments**

- [ ] Add, edit, cancel, and confirmed-delete a multiline Unicode comment; author and UTC time stay correct, and the thread survives restart
- [ ] Selection changes never leak drafts or edit targets; multi-select and video explanations are shown; comment operations are not presented as Library undo
- [ ] A virtual copy starts with the same IDs and revisions, then changes independently; removal and undo restore active comments and tombstones
- [ ] With two catalogs sharing a sidecar, unknown and newer comments block automatic writing without changing the file; explicit re-import merges both sides and a deletion tombstone travels
- [ ] A malformed or newer comment envelope is reported while standard metadata still imports; no partial comment thread appears

**Export**

- [ ] Watermarks on Windows and macOS: a logo chosen in the file window, and a text in a font of the system, look in the files as in the preview. The list of fonts has no strange names
- [ ] A watermark with a variable font that is thin by default, such as Raleway from Google Fonts: the text has the regular weight
- [ ] Watermarks: after choosing a file that cannot be a logo, and then one that can, the status bar does not show the error any more
- [ ] Every built-in preset, for one photo and for several
- [ ] WebP with a low and a high quality, and lossless
- [ ] Exports into folders like in the Library, with names like "a/b" and "日本", and next to the originals on Windows and macOS
- [ ] Comments follow All, None, and Custom; tombstones stay out, comments-only XMP re-imports stable IDs, and DNG copies stay byte-identical
- [ ] ICC profiles of a real print lab, for RGB and CMYK, compared with the soft proof
- [ ] The export queue after closing and starting the app again

**Controls in Develop**

- [ ] A click on the title of a panel collapses it, dragging the title still moves it, and the layout is the same after a restart
- [ ] The tool bar in the smallest window, and in one that is wide enough for names, with every text size

## Closing

- [ ] The first start with a library from the previous release creates a backup "Before an update", also if only the format
      of saved edits is newer. The previous release can open that backup, and its photos
- [ ] **Custom fields…** below the metadata of a photo: add a field, fill it in for several photos, find them with the
      search, and undo it
- [ ] A template for custom fields fills in only fields without a value, with **Fill in** below the metadata and at import
- [ ] **Catalog backup…** creates a backup, and restoring it brings back the library
- [ ] With a copy of a large library: overwrite some places in the middle of the `.lumcat` file with a hex editor. Lumenark
      asks after the start, repairs it, and shows what is lost and the latest backup. Overwrite the first page, and it offers the
      backup. Without backups, it offers an empty library. A `damaged` file is next to the catalog each time
- [ ] Shortcuts work as shown in **Settings…**, with Cmd in place of Ctrl on macOS

Report what fails with the system, the graphics card, and the steps. What was tried goes into the table
[Checked by hand](roadmap.md#checked-by-hand).
