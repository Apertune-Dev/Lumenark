# Feature Map

What photographers do with Lumenark, from where they start to what they must see. Use it to choose what to try after a
change: the rows that the change touches, and one row that shares code with them. How to do that is in the skill
[`try-app`](../.agents/skills/try-app/SKILL.md).

It says neither what works ([roadmap](roadmap.md)) nor what still needs real hardware
([release checklist](release-checklist.md)). **Bold** names are texts of the app, and the last column names requirements
in [`openspec/specs/`](../openspec/specs/). `check_docs.py` finds names that do not exist any more, but not
whether a name is at that place in the app. Correct the row if it is not. It has only
the main tasks, so a change adds a row only for something that users would start Lumenark for. Otherwise, a row that is
there may need another word, or nothing. If a text changes, replace it in its row, which `check_docs.py` names.

"After a restart" always means: close the window, start the app again, and look at the same photo.

## Bring photos in

| The user wants to | Starts at | Must see in the end | Requirements |
|---|---|---|---|
| Import a folder | **Import photos…** in the Library | Thumbnails to choose from, then the photos in the grid, also after a restart. The files are unchanged | `image-import`: Import from Disk, Non-Destructive Guarantee; `ui-framework`: Import View |
| Look at a photo before the import | Double-click it in the import view, or click the magnifying glass on it | The photo large. **Skip** and **Import** go on to the next one, and Esc back to the grid, which has the same choices | `ui-framework`: Import View |
| Find bursts before the import | **Import photos…** with a folder that has a burst | One stack for the burst, without turning anything on | `library`: Duplicate Photo Detection |
| Choose the photo of a group with sharp faces and open eyes | **Review groups…** in the import view, or **Find similar photos…**, then **Faces** | Marks for closed eyes and sharper faces, and the faces of both photos side by side | `library`: Faces in Similar Photos |
| Drag files in | A file browser, dropped on a folder of the Library | The import view with exactly these files and that folder | `image-import`: Drag and Drop Import |
| Not import a photo twice | Importing the same folder again | The photos are recognized, and the user decides | `image-import`: Duplicate Detection on Import, Comparing Duplicates |
| Eject the memory card | **Eject the memory card after the import** in the import view, with a card as source | The summary says that the card can be removed, and it is gone from the file browser. The reader stays | `image-import`: Import from Camera |
| Interrupt an import | **Stop import**, or closing the app | A question, and the rest can be continued without duplicates | `image-import`: Confirm Stopping an Import, Continue Interrupted Imports |
| See new photos at once | **Watch a folder…** | A file that is copied into the folder appears large | `image-import`: Watch Folder (Auto-Import) |
| Let a client watch new photos | **Second window**, then **Latest capture** in it | Each new photo of a session or a watched folder in that window, while another photo is edited in the main one. The choice after a restart | `tethering`: Latest Capture in the Second Window; `ui-framework`: Multi-Monitor Support |
| Shoot with a cable | **Tethered session…** | Each new photo appears, with the edits of the one before if chosen | `tethering`: Tethered Capture, Next-Capture Adjustments |

## Find and organize

| The user wants to | Starts at | Must see in the end | Requirements |
|---|---|---|---|
| Rate and sort out photos | The grid, with the mouse and with the keyboard | Stars, colors, and flags on the photos, the filter finds them, and undo takes them back | `library`: Star Ratings, Color Labels, Flags (Pick / Reject), Library Filter Bar, Undo Changes in the Library |
| Order photos | A new folder in the sidebar, then dragging photos onto it | The folder has them, and the files did not move on disk | `library`: Virtual Folders, Assign Photos to Folders and Keywords |
| Find a photo again | The search field, and **Save as smart folder** while something is searched or filtered | Only photos that fit, and the smart folder finds new ones as well | `library`: Full-Text Search, Smart Folders |
| Sort the photos | The menu above the grid that says **Capture time**, and the two directions in it | The grid in this order, the same order in the loupe and the filmstrip, and both after a restart | `library`: Order of the Library |
| See how a photo was taken | Selecting one photo in the grid | Camera, lens, exposure, and place beside the grid, without opening it | `library`: Shot Details of the Selected Photo |
| Describe photos | The details of one and of several selected photos | The texts after a restart, and in the search | `library`: Editing Descriptions, Search in Descriptions |
| Clean up similar photos | **Find similar photos…** | Photos side by side, a choice for each, and undo | `library`: Duplicate Photo Detection |
| Remove a photo | The menu of a photo | It is gone from the grid, its file stays, and undo brings it back with its edits | `library`: Remove Photos from the Library, Undo Removing Photos |
| Discuss a photo | **Comments** of a selected photo | The comment with its author, after a restart as well | `library`: Photo Comment Threads |

## Edit

| The user wants to | Starts at | Must see in the end | Requirements |
|---|---|---|---|
| Correct light and color | A double-click on a photo, then **Light** and **Color** | The photo changes while a slider moves, and the thumbnail in the Library follows. The same after a restart | `develop`: Exposure and Tone Adjustments, White Balance, Color Hints on Sliders |
| Take edits back | Undo, and **History** | Each step backward and forward, named after what it changed, also for a change of a layer. Below the steps what is known about the photo, with a map if it has a location | `develop`: Undo and Redo, History Stack and Snapshots; `ui-framework`: Names of History Steps, Info Panel Location |
| Crop and straighten | **Crop** | The new crop in Develop, the Library, and an export | `develop`: Crop and Straighten |
| Edit a part of a photo | **Mask**, with a gradient and the brush on the photo | Only that part changes, also zoomed in, and the mask follows the pointer | `masking`: Drawing Gradients, Brush Mask, Mask Editing on the Photo |
| Select along an edge | **Mask**, the brush, and **Edge-aware**. Start on the sky and paint over a roof, then hold Alt to erase | Only the sky is selected, while painting too, and the same after a restart | `masking`: Edge-Aware Brush |
| Select a color in one place | **Mask**, the brush, and **Similarity**. Start on a red jacket and paint over the wall behind it, then hold Alt to erase. Change **Tolerance** | Each part of the mask shows its color. Only the jacket below the stroke is selected, and nothing else that is red. The same after a restart | `masking`: Similarity Brush |
| Work with layers | The layers in Develop | Order, opacity, blend mode, and visibility change the photo | `layers`: Layer Stack, Layer Opacity and Blend Modes, Layer Visibility Toggle |
| Remove dust and spots | The repair tool, and **Find dust** | The spots are gone, and nothing else changed | `develop`: Spot Removal, Dust Detection |
| Retouch a portrait | **People**, then **Remove dark circles**, **Contour faces**, and **Remove stray hairs** | One layer, two layers, and repairs along single hairs. Each click is one step of undo, and everything can be changed | `develop`: Retouching Portraits, Dark Circles, Contouring, Stray Hair |
| Correct a lens | **Lens** | Straight lines are straight, and masks stay where they were | `develop`: Lens Corrections, Masks Follow the Lens Correction |
| Remove noise | **AI noise removal** in **Detail** | Progress, a clean photo, and an app that stays usable | `develop`: AI Noise Removal |
| Enlarge a photo | **AI enlargement** in **Detail**, then zooming in, then **Export** | Progress, more details in the visible part, and a file with the size that Develop shows | `develop`: AI Enlargement in Develop; `export`: Exports and Prints of Enlarged Edits |
| Edit many photos alike | Copying the edits of a photo, then pasting them to a selection | All of them changed, and undo works | `presets`: Copy and Paste Adjustments, Edits of Several Photos |
| Use an own preset | **Looks**, then **Save as preset…**, then another photo | The same adjustments there, and the preset after a restart | `presets`: Develop Presets, Apply Preset |
| Render without a graphics card | Starting on a computer without one | The same photo, only slower, and a hint in the status bar | `gpu-compute`: CPU Fallback, Matching Renderers |

## Give photos away

| The user wants to | Starts at | Must see in the end | Requirements |
|---|---|---|---|
| Export photos | Selected photos, then **Export** | Files that other programs open with the edits, the chosen size, and the metadata. The originals are unchanged | `export`: Export Formats, Export Resize, Metadata Control, Non-Destructive Export |
| Add a watermark | **Export**, **Watermark**, then **Logo** and **Choose logo…**, or the same in **Project settings…** | The logo in the preview, moved by dragging, and at the same place in the files, also after the chosen file was deleted | `export`: Watermarking |
| Close during an export | Closing the window | A question, and the rest after the next start | `export`: Close during an Export, Keep the Export Queue |
| Print | **Print**, then **Save as PDF…** | A page with the photos as in the preview, with their latest edits, and the chosen text below them | `export`: Prints in the Background, Print Layouts, Captions in Prints |
| Publish a gallery | **Export and publish…** with a Lumenark Hub | A link that opens in a browser, and stops working when it ends | `export`: Publish to a Gallery, Permissions of a Gallery |

## Set up and stay safe

| The user wants to | Starts at | Must see in the end | Requirements |
|---|---|---|---|
| Change a setting | **Settings…** | The effect at once, and after a restart | `ui-framework`: Settings Window, Settings Persist |
| Use another language | **Language** in the settings | All texts in it, and no cut or missing letters | `ui-framework`: Settings Window |
| Work with the keyboard | A shortcut from the settings, also while a text field has the focus | The action, or the letter in the text field, but never both | `ui-framework`: Keyboard Shortcut System, Shortcuts and Text Input |
| Go back to a backup | **Catalog backup…**, then **Restore…** | The library as it was | `library`: Catalog Backup and Restore |
| Update Lumenark | The first start of a new version, with the library of the version before | The library as it was, and a backup “Before an update” in **Catalog backup…** if the catalog or the format of saved edits changed. None at the second start | `library`: Catalog Backup and Restore |
| Get keywords from an AI | **Suggest keywords** | Fitting keywords on the photos, and nothing sent to another computer without permission | `ai-integration`: Auto-Tagging UI, Remote Operation Warning |
| Let an assistant work | The settings from **Assistants**, in an MCP client | The changes in the open app, and in **Changes by assistants…** | `mcp-server`: Simultaneous Use, Changes by Assistants in the Application |
| Install a plugin | **Plugins…** | A new effect for layers, and a plugin with an error does not stop the app | `plugins`: Managing Plugins, Isolation |
| Report a problem | **Report a problem…** in the menu, and the start after a crash | A report to read and change, without the name of the user. It is in the clipboard, and the form opens in the browser | `platform`: Question After a Crash, Problem Report |
| Install Lumenark | A download for the own system | It starts, with its icon, and keeps the library of the version before | `platform`: Complete Releases, Cross-Platform Support |
