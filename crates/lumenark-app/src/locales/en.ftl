# lumenark: tag = en
# lumenark: autonym = English
# lumenark: script = Latn
# lumenark: direction = ltr
# lumenark: origin = english-source
# lumenark: review = reviewed
# lumenark: technical = validated

# The main window title. The product name is not translated.
main-window-title = Lumenark

# The main window title of a development build, which uses its own catalog and
# settings. The suffix tells development builds apart.
main-window-title-development = Lumenark (development)

# The title of the app-owned startup error dialog. Native buttons and window
# chrome follow the operating system, not this catalog.
startup-error-title = Lumenark

# The message wrapper of the app-owned startup error dialog.
# { $technical-details } is the raw, untranslated diagnostic of the operating
# system or a library. It is identified as technical details and is never
# claimed as translated.
startup-error-description = Lumenark had to close: { $technical-details }

# Application shell and status foundation. Product names, credit names,
# license identifiers, URLs, paths, and raw diagnostics are not translated.
status-ready = Ready
status-with-technical-details = { $status } — { $technical-details }
app-version = Version { $version }
settings-label = Settings
shortcut-hint = { $action } ({ $shortcut })
menu-settings = Settings…
menu-plugins = Plugins…
menu-galleries = Galleries…
menu-shared-projects = Shared projects…
menu-import-history = Import history…
menu-assistant-changes = Changes by assistants…
menu-catalog-backup = Catalog backup…
menu-about = About…
menu-exit = Exit
menu-tooltip = Menu
module-library = Library
module-develop = Develop
module-export = Export
module-print = Print
module-export-hint-library = Select the photos to export first
module-export-hint-photo = Open a photo first
about-title = About Lumenark
about-credits = Credits
about-license = License:
about-home-page = Home page
device-lost-saved = The graphics card stopped responding, and Lumenark must close. Your edits are saved. Please start Lumenark again.
device-lost-unsaved = The graphics card stopped responding, and Lumenark must close. Your latest edits could not be saved. Please start Lumenark again.
exit-save-error = Your latest edits could not be saved: { $technical-details }
status-photo-count = { $count ->
    [one] { $count } photo
   *[other] { $count } photos
}
# Temporary shared count messages; the parent integration deduplicates these
# with the Library increment.
status-video-count = { $count ->
    [one] { $count } video
   *[other] { $count } videos
}
status-photo-and-video-count = { $photos ->
    [one] { $photos } photo
   *[other] { $photos } photos
} and { $videos ->
    [one] { $videos } video
   *[other] { $videos } videos
}
status-video-opened = The video is open in the default player
error-video-play = Failed to play the video: { $technical-details }
error-thumbnail-create = Failed to create thumbnail: { $technical-details }
error-catalog-read = Failed to read the catalog: { $technical-details }
status-other-edits = { $author } edited this photo as well. Those edits are in the history
status-other-edits-assistant = An assistant edited this photo as well. Those edits are in the history
status-edits-saved-again = Edits are saved again
error-edits-save-retry = Failed to save edits, trying again: { $technical-details }
status-shared-photo-read-only = You may not edit this photo of a shared project. Create a virtual copy to edit it
error-edits-read = Failed to read the edits: { $technical-details }
error-soft-proof = Soft proof is off: { $technical-details }

# Settings window, language selector, and literals owned by settings/window.rs.
# Text inside child settings pages is migrated with those pages.
settings-window-title = Settings
settings-page-general = General
settings-page-appearance = Appearance
settings-page-import = Import
settings-page-metadata = Metadata
settings-page-collaboration = Collaboration
settings-page-color = Screen and print
settings-page-pen = Pen and tablet
settings-page-export = Export
settings-page-codecs = Codecs
settings-page-backup = Backup
settings-page-ai = AI
settings-page-plugins = Plugins
settings-page-shortcuts = Shortcuts
settings-metadata-creator = Creator and copyright
settings-metadata-custom-fields = Custom fields
settings-metadata-custom-templates = Templates for custom fields
settings-metadata-sidecars = XMP sidecars
settings-color-screen = Colors of the screen
settings-color-hdr = High dynamic range
settings-color-soft-proof = Soft proof
settings-export-defaults-hint = These are the same choices as in Export. They are used for every photo that is exported without a preset.
language-title = Language
language-system-default = System default
catalog-label-source = { $autonym } · Source
catalog-label-ai-draft = { $autonym } · AI draft
catalog-label-ai-assisted-reviewed = { $autonym } · AI-assisted · reviewed
catalog-label-unreviewed = { $autonym } · Unreviewed
catalog-label-reviewed = { $autonym } · Reviewed
language-catalog-not-loaded = The catalog “{ $requested }” could not be loaded.
language-explicit-fallback = “{ $requested }” is unavailable; using { $active-name } ({ $active-tag }).
language-explicit-matched = “{ $requested }” is matched by { $active-name } ({ $active-tag }).
language-system-fallback = No system language matches an installed catalog; using { $active-name } ({ $active-tag }).
language-system-effective = Effective language: { $active-name } ({ $active-tag }).
settings-profiles-title = Settings profile
settings-profiles-description = Different sets of settings, for example for home and for a studio.
settings-start-with = Start with
settings-show-filmstrip = Show the filmstrip below the photo
settings-read-ahead = Read the next and previous photo in advance
settings-read-ahead-hint = They open faster, but need up to 1 GB of memory
settings-histogram = Histogram
histogram-brightness = Light
settings-show-map = Show a map in the Info tab for photos with a location
settings-map-privacy = The map comes from OpenStreetMap, which can see which area you look at. Without the map, Lumenark does not contact it, and still shows the coordinates and the place.
settings-restore-panel-layout = Restore panel layout
settings-restore-panel-layout-hint = Put the panels beside the photo back to where they were at first
status-panels-restored = The panels are back at their first places
settings-interface-title = Interface
settings-reset-interface = Reset interface…
settings-reset-interface-hint = Go back to how Lumenark looked when you started it for the first time
settings-reset-confirmation = This resets the theme, the text size, the panels and their sizes, the filmstrip, the histogram, the size of thumbnails, what Lumenark starts with, and the language to System default. Changes of the theme that you did not save are lost.
settings-reset-preserved = Photos, edits, saved themes, settings profiles, shortcuts, and all other settings stay.
settings-reset-confirm = Reset
dialog-cancel = Cancel
status-interface-reset = The interface looks as it did at first
settings-import-description = What is suggested when you import photos. You can change it every time.
settings-import-photos = Import photos
settings-new-raw = New RAW photos
settings-sharpen-new-raw = Start with sharpening and noise reduction
settings-sharpen-new-raw-hint = Cameras do the same to their JPEG photos. The noise reduction depends on the ISO value. Photos that are in the library already do not change.
settings-correct-lens-new-raw = Start with a corrected lens
settings-correct-lens-new-raw-hint = Uses the lens database, or what the camera stored in the photo. Photos that are in the library already do not change.
settings-watched-folder = Watched folder
settings-files = Files
settings-tethered-sessions = Tethered sessions

# Settings profiles. Profile names, setting names, paths, and missing-item
# diagnostics are values, not translated fragments.
profile-save-as-menu = Save as profile…
profile-none = None
profile-selected-changed = { $name } (changed)
profile-no-profiles = No profiles yet
profile-save-as = Save as…
profile-save-as-hint = Save all settings and the layout of the panels under a name
profile-import = Import…
profile-import-hint = Add a profile from a file, and use it
profile-undo-switch = Undo switch
profile-undo-switch-hint = Get the settings back that you had before
profile-always-start = Always start with this profile
profile-always-start-hint = Changes of the settings are then only kept if you update the profile
profile-name-hint = Name
profile-rename = Rename
profile-rename-menu = Rename…
profile-replace = Replace
profile-save = Save
status-profile-previous-restored = The previous settings are back
status-profile-renamed = Renamed the profile to “{ $name }”
status-profile-deleted = Deleted the profile “{ $name }”
status-profile-start-with = Lumenark starts with the profile “{ $name }”
status-profile-start-last = Lumenark starts with the last settings
error-profile-use = Failed to use the profile: { $technical-details }
profile-rejected-settings = This version of Lumenark cannot use: { $names }
error-profile-save = Failed to save the profile: { $technical-details }
status-profile-applied = Settings of “{ $name }” are used
status-profile-saved = Saved the profile “{ $name }”
error-profiles-save = Failed to save the profiles: { $technical-details }
status-profile-exported = Exported to { $path }
error-profile-export = Failed to export the profile: { $technical-details }
error-profile-import = Failed to import the profile: { $technical-details }
status-profile-imported = Imported the profile “{ $name }”
profile-import-missing-header = Not on this computer, so your own setting stays:
profile-update = Update
profile-update-hint = Save the current settings in “{ $name }”
profile-update-disabled-hint = The settings are the same as in the profile
profile-more = More
profile-export-menu = Export…
profile-export-hint = Save it as a file for another computer. It contains your creator and copyright texts, and the names of folders, but not the settings for backups
profile-delete = Delete
profile-delete-hint = The current settings stay as they are
profile-file-filter = Settings profiles

# Common black-point, soft-proof, and watermark controls. ICC/RGB/CMYK and
# "version 4" are technical tokens. Enum keys are stable app-side values.
settings-black-point-compensation = Black point compensation
settings-black-point-compensation-hint = Makes shadows a little lighter, because no print is as dark as a screen. Without it, details in very dark shadows are lost. Perceptual tables of newer profiles (version 4) always do this.
settings-soft-proof-enabled = Show the photo as it would look printed
settings-soft-proof-no-profile = Profile: No profile
settings-soft-proof-profile = Profile: { $file-name }
settings-soft-proof-profile-hint = The ICC profile of the printer and paper, for RGB or CMYK
file-filter-color-profiles = Color profiles
settings-soft-proof-intent = Intent
rendering-intent = { $intent ->
   *[perceptual] Perceptual
    [relative-colorimetric] Relative colorimetric
}
settings-gamut-warning = Gamut warning
settings-gamut-warning-hint = Highlight colors the printer cannot reproduce.
settings-watermark-enabled = Watermark on export
settings-watermark-enabled-hint = Applied to every export. A project watermark overrides this.
settings-watermark-text = Text
settings-watermark-position = Position
settings-watermark-size = Size
settings-watermark-size-value = { $scale } of width
settings-watermark-opacity = Opacity
settings-watermark-color = Color
watermark-position = { $position ->
   *[top-center] Top center
    [top-left] Top left
    [top-right] Top right
    [center-left] Center left
    [center] Center
    [center-right] Center right
    [bottom-left] Bottom left
    [bottom-center] Bottom center
    [bottom-right] Bottom right
}
watermark-color = { $color ->
   *[white] White
    [black] Black
}

# Assistant and before/after compare feedback. Zero uses a separate complete
# message because English plural rules have no numeric zero category.
status-assistant-changed-library = An assistant changed the library
status-assistant-changed = { $count ->
    [one] An assistant changed a photo
   *[other] An assistant changed { $count } photos
}
status-assistant-edited-photo = { $author } edited this photo. You can undo it
status-assistant-edited-photo-default = An assistant edited this photo. You can undo it
error-assistant-read-edits = Failed to read edits that were made elsewhere: { $technical-details }
error-edited-elsewhere = The photo was edited somewhere else at the same time
settings-assistants-title = Assistants
settings-assistants-description = Assistants with MCP, such as Claude, can search your library, rate photos, and edit them. This also works while Lumenark is open.
settings-assistants-allow-changes = Allow changes
settings-assistants-allow-changes-hint = Assistants can never delete photos or change the original files
settings-assistants-install-instructions = Add this to the MCP settings of your assistant, and start it again:
action-copy = Copy
status-assistant-settings-copied = Copied the settings for your assistant
settings-assistants-privacy = Assistants can send what they see to their provider, also previews of photos.
settings-assistants-show-changes-hint = What assistants did in this library
settings-assistants-show-changes = Show changes…
status-compare-on = Before/after compare on — drag the divider
status-compare-off = Before/after compare off

# Opening photos and reports. Paths, filenames, preset names, author/field
# names, and raw diagnostics are values. Report keys are stable app values.
file-filter-photos = Photos
error-open-photo = Failed to open the photo: { $technical-details }
status-opening-photo = Opening { $path }…
status-needs-original = This needs the original, which is on another computer and not here yet
error-open-image = Failed to open image: { $technical-details }
status-photo-loaded = Loaded: { $filename } ({ $width }x{ $height })
status-photo-loaded-foreign-edits = Loaded: { $filename } ({ $width }x{ $height }). Foreign edits found: { $fields }. Supported global fields are imported when compatible
opening-report-title = { $report-kind ->
   *[develop] Develop compatibility for { $filename }
    [combined] Import reports for { $filename }
    [comments] Comment import problems for { $filename }
}
status-project-preset-applied = Applied project preset "{ $preset-name }"
error-open-compare-photo = Failed to open compare photo: { $technical-details }
dialog-edits-save-confirm = Your latest edits could not be saved: { $technical-details }{ "\u000A\u000A" }Continue and lose them?
error-file-missing = The file is missing, or its drive is not connected: { $path }
error-photo-missing = The photo is missing, or its drive is not connected
error-file-changed = The file was changed by another program after its import: { $path }
error-image-not-in-catalog = The photo is not in the catalog: { $image }

# Enlargement and progress of prints. "Print" is the module that puts photos on
# pages, for a printer or a PDF file. Paths and printer names are values.
print-enlarge = Enlarge with AI
print-enlarge-hint = Photos with fewer pixels than their print get new details from a network on this computer, up to four times the width. Takes seconds for each photo with a graphics card, and minutes without one. The preview does not show it
print-enlarge-count = { $count ->
    [one] Enlarges { $count } photo
   *[other] Enlarges { $count } photos
}
print-enlarge-none = All photos have enough pixels for this print
print-progress-photo = Photo { $current } of { $total }
print-progress-photo-part = Photo { $current } of { $total }, { $percent }%
print-progress-pages = Preparing the pages
print-cancel = Cancel
print-cancel-hint = Stop without printing or writing a file
# A button in the status bar. It stops preparing the current print.
print-stop = Stop printing
print-stopping = Stopping…
status-print-saved = Saved to { $path }
status-print-sent = Sent to { $printer }
status-print-stopped = Printing was stopped
error-print = Printing failed: { $technical-details }
# The question when the app is closed while a print is prepared.
closing-print-title = A print is still being prepared
closing-print-waiting = Lumenark closes after the print
closing-print-hint = If you stop now, nothing is printed or saved.
# Import progress, reports, generated summaries, and history. Counts, paths,
# property names, product names, and raw diagnostics are values. The optional
# sections of import-summary live in this one complete message so translators
# control the whole sentence and its ordering.
import-summary = { $state ->
    [pending] Import not started
    [running] Import running
    [interrupted] Import interrupted
    [failed] Import failed
    [cancelled] Import stopped
   *[completed] Import finished
}: { $added } added{ $combined-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $combined } JPEG combined with RAW
}{ $duplicates-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $duplicates } already in the library
}{ $found-again-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $found-again } found again
}{ $replaced-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $replaced } replaced
}{ $with-sidecar-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $with-sidecar } with an XMP sidecar
}{ $unsupported-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $unsupported } in other formats skipped
}{ $failed-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $failed } failed
}{ $not-removed-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $not-removed } not removed from the source
}{ $developed-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $developed } with foreign develop mappings
}{ $left-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $left } left
}
import-report-title = Import report
import-report-not-imported = Not imported
import-report-not-removed = Imported, but still on the camera or card
import-report-failed-sidecars = Imported without their XMP sidecar
import-report-comment-issues = Imported without comments (standard metadata was kept)
import-report-foreign-edits-title = Edits of other applications were found
import-report-foreign-edits-description = Supported global fields are imported when possible. Foreign XMP stays in the files.
import-report-foreign-edit-count = { $name }: { $count ->
    [one] { $count } photo
   *[other] { $count } photos
}
import-report-develop-title = Foreign develop compatibility
import-report-develop-summary = { $image } — { $source } (mapping v{ $mapping-version }, process { $process-kind ->
    [version] { $process }
    [assumed-2012] assumed Process 2012
   *[unknown] unknown
})
import-report-develop-counts = { $mapped } mapped, { $changed } changed; { $applied ->
    [applied] applied
   *[not-applied] not applied
}
develop-field-issue = { $property }: { $kind ->
    [invalid-value] invalid value
    [out-of-range] outside the supported range
    [duplicate-property] duplicate property
    [unsupported-process-version] unsupported process version
    [missing-process-version] process version is missing
    [conflicting-settings] conflicting settings
    [native-graph-present] native Lumenark edit graph takes precedence
    [catalog-conflict] catalog edits require explicit confirmation
   *[unsupported-field] unsupported develop field
}{ $value-kind ->
    [zero] { "" }
   *[nonzero] { " (" }{ $value }{ ")" }
}
technical-details = Technical details: { $technical-details }
status-importing-photos = Importing photos…
status-import-stopping = Stopping…
import-action-stop = Stop import
import-progress = { $done } of { $total }
import-job-problem = { $state ->
    [pending] Import not started
    [running] Import running
    [interrupted] Import interrupted
    [failed] Import failed
    [cancelled] Import stopped
   *[completed] Import finished
}: { $technical-details }
error-import-not-finished = The import is not finished: { $technical-details }
error-import-history-read = Failed to read the last imports: { $technical-details }
error-import-history = Failed to update the import history: { $technical-details }
import-interrupted = An import was interrupted
import-left-to-import = { $count ->
    [one] { $count } photo left to import
   *[other] { $count } photos left to import
}
import-action-show = Show
import-action-continue = Continue
import-action-continue-import = Continue import
import-continue-hint = Import the rest with the same choices
import-interrupted-count = { $count ->
    [one] { $count } import was interrupted
   *[other] { $count } imports were interrupted
}
import-history-title = Import history
import-history-preserved = Photos stay in the library if you remove an import from this list.
import-history-empty = No imports yet
import-history-running = Importing now. The status bar shows the progress
import-history-unreadable = These cannot be read
import-action-retry-failed = Try failed files again
import-retry-hint = Import the failed files again, for example after you made space on the disk
import-action-show-report = Show report
import-report-hint = List the files with problems
import-action-remove = Remove
import-remove-hint = Forget this import. Photos stay in the library
import-wait-finished = Wait until the current import is finished

# Import source, folder, filter, and file choices. Paths, camera names, and
# format names are values and are not translated.
import-none = None
import-button = Import { $files-kind ->
    [photos] { $photos ->
    [one] { $photos } photo
   *[other] { $photos } photos
}
    [videos] { $videos ->
    [one] { $videos } video
   *[other] { $videos } videos
}
   *[both] { $photos ->
    [one] { $photos } photo
   *[other] { $photos } photos
} and { $videos ->
    [one] { $videos } video
   *[other] { $videos } videos
}
}{ $skipped-kind ->
    [zero] { "" }
   *[nonzero] { ", " }skip { $skipped }
}
import-folder-in-library = Folder in the library
import-create-folder-inside = Create a new folder in it
import-create-folder = Create a new folder
import-folder-name-hint = Name of the folder
import-missing-select-photos = Select the photos to import first
import-missing-destination = Choose the folder for the photos first
import-missing-folder-name = Enter a name for the new folder first
import-from = From
import-folder-with-photos = Folder with photos
import-memory-card = Memory card: { $name }
import-camera = Camera: { $name }
import-looking-for-devices = Looking for cameras and memory cards…
import-no-devices = No camera or memory card is connected.
import-search-again = Search again
import-include-subfolders = Include subfolders
import-create-source-folders = Create the folders of the source
import-only-new-photos = Only new photos
import-only-show-new-photos = Only show new photos
import-all-formats = All formats
import-select-all = Select all
import-select-none = Select none
import-photo-size-hint = Size of the photos
import-compare-library = Compare { $count ->
    [one] { $count } photo
   *[other] { $count } photos
} with the library…
import-compare-library-hint = The library may have these photos already. Choose whether to skip them, to replace the photo in the library, or to keep both
import-compare-new = Compare { $count ->
    [one] { $count } photo
   *[other] { $count } photos
} with each other…
import-compare-new-hint = These new photos look similar, like copies or photos of a burst. Choose which ones to import
import-filter-shown = { $shown } of { $all } shown, { $selected } selected
import-comparing-library = Comparing with the library: { $checked } of { $all }
import-looking-similar = Looking for similar photos: { $count } left
import-library-not-compared = { $count ->
    [one] { $count } photo
   *[other] { $count } photos
} of the library not compared yet
import-unsupported-count = In other formats: { $count }
import-unreadable-folders = Folders that could not be read: { $count }
import-not-read = Not read
import-looking-for-photos = Looking for photos…
import-choose-source = Choose a camera or a folder with photos.
import-no-photos = There are no photos here.
import-no-filter-match = No photo matches the filter.
import-compare-with-library = Compare with the library
import-compare-with-similar-new = Compare with similar new photos
import-compare-with-similar-new-ellipsis = Compare with similar new photos…
import-compare-with-library-ellipsis = Compare with the library…
import-choose = Choose…
import-combine-raw-jpeg = Combine RAW and JPEG
import-combine-raw-jpeg-hint = A RAW and a JPEG or HEIC file with the same name in the same folder become one photo. Lumenark edits the RAW file and keeps the other one with it
import-include-videos = Include videos
import-include-videos-hint = Videos get ratings, keywords, and folders like photos. They open in the default player of the system
import-look-for-similar = Look for similar photos
import-look-for-similar-hint = Compares how new photos look with those of the library, for example to find smaller copies. This reads each photo completely, so it takes longer. Similar photos are imported unless you decide otherwise
import-similar-library-hint = Similar photos are only found if the library was compared before. Use “Find similar photos…” in the Library for that
import-similar-disabled-camera = Not for cameras, because their previews are too small
import-leave-files = Leave them where they are
import-camera-copy-disabled-hint = Photos on a camera or memory card must be copied, because it will not always be connected
import-copy-to-folder = Copy them to a folder
import-source-stays = The source stays as it is
import-move-to-folder = Move them to a folder
import-move-hint = Each photo is deleted from the source after checking its copy
import-destination-folder = Folder for the photos
import-by-date = Use subfolders for year, month, and day
import-back-to-library-hint = Back to the library (Esc)
import-folder-missing = This folder does not exist: { $path }

# New-photo presets, edits, keywords, and metadata. Preset and template names
# are user values and remain verbatim.
import-new-photos = New photos
import-preset = Preset
import-edits = Edits
import-keywords = Keywords
import-keywords-example-hint = Client X, Places/Italy
import-keywords-separator-hint = Separated by commas. A / puts a keyword into another one
import-metadata = Metadata
import-template-deleted = A template that was deleted
import-custom-template-hint = Fills in custom fields that the photos have no value for
import-same-as-previous = Same as the previous photo
import-previous-edits-hint = Its adjustments, without layers, repairs, and the crop
import-no-develop-presets = Save presets in Develop to choose them here
import-only-watched-folder = Only for a watched folder
import-delete = Delete
import-delete-preset-hint = The library does not change
import-save-ellipsis = Save…
import-save-preset-hint = Save the choices below to use them again
import-preset-name-hint = Preset name
import-action-save = Save
import-action-replace = Replace
import-save-presets-error = Failed to save presets: { $technical-details }
import-edits-as-imported = As it is imported
import-edits-from-library = Those of the photo in the library

# Duplicate and similar-photo review. The select keys are stable app values;
# filenames, paths, ratings, and other photo values remain verbatim.
import-choice-name = { $choice ->
    [skip] Skip
    [replace] Replace
    [keep-both] Keep both
   *[undecided] Undecided
}
import-choice-description = { $choice ->
    [skip] Keep only the photo in the library
    [replace] Use the new file, with the edits and rating of the library
   *[keep-both] Import the new file as another photo
}
import-badge = { $kind ->
    [replaces] Replaces
    [keep-both] Keep both
    [in-library] In library
    [same-shot] Same shot in library
    [similar-in-library] Similar in library
    [similar-new] Similar new photo
    [stays] Stays
   *[similar] Similar
}
import-review-title = { $side ->
    [new-file] New file
    [in-library] In the library
    [stays] Stays
   *[similar] Similar
}
import-facts-label = { $field ->
    [name] Name
    [pixels] Pixels
    [file-size] File size
    [taken] Taken
    [folder] Folder
   *[edits] Edits
}
import-edits-text = { $state ->
    [edited] Edited
   *[not-edited] Not edited
}{ $rating-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $rating }
}{ $variant-kind ->
    [zero] { "" }
   *[nonzero] { ", " }virtual copy { $variant }
}
import-loading = Loading…
import-only-small-preview = Only the small preview, until it is imported
import-all-photos = All photos
import-back-to-all-photos-hint = Back to all photos (Esc)
import-previous-photo-hint = Previous photo (left arrow key)
import-next-photo-hint = Next photo (right arrow key)
import-review-similar-look = Looks similar. It can be a copy, or another photo of the same subject
import-review-same-shot = Same name and time, but another file
import-review-camera-same = Same name, size, and time
import-review-identical = The files are identical
import-copy-number = Copy { $number }
import-choice-shortcut-hint = { $choice ->
    [skip] Key { $number }
    [replace] The previous file is not deleted. Virtual copies use the new file as well. Key { $number }
   *[keep-both] The photo in the library does not change. Key { $number }
}
import-choice-disabled-hint = The library has this file as the JPEG of a RAW photo, or only one of both is a RAW file. The same edits would not fit
import-use-choice-for-all = Use “{ $choice ->
    [skip] Skip
    [replace] Replace
   *[keep-both] Keep both
}” for all { $count } { $kind ->
    [identical] identical
   *[matching] matching
} photos
import-duplicate-counts = { $skip-kind ->
    [zero] { "" }
   *[nonzero] Skip: { $skip }
}{ $replace-kind ->
    [zero] { "" }
   *[nonzero] { $skip-kind ->
    [zero] { "" }
   *[nonzero] { " · " }
}Replace: { $replace }
}{ $keep-both-kind ->
    [zero] { "" }
   *[nonzero] { $skip-kind ->
    [zero] { $replace-kind ->
    [zero] { "" }
   *[nonzero] { " · " }
}
   *[nonzero] { " · " }
}Keep both: { $keep-both }
}
import-new-counts = { $skip-kind ->
    [zero] { "" }
   *[nonzero] Skip: { $skip }
}{ $keep-both-kind ->
    [zero] { "" }
   *[nonzero] { $skip-kind ->
    [zero] { "" }
   *[nonzero] { " · " }
}Keep both: { $keep-both }
}{ $undecided-kind ->
    [zero] { "" }
   *[nonzero] { $skip-kind ->
    [zero] { $keep-both-kind ->
    [zero] { "" }
   *[nonzero] { " · " }
}
   *[nonzero] { " · " }
}Undecided: { $undecided }
}
import-group-text = Group { $number } of { $total }, { $count ->
    [one] { $count } photo
   *[other] { $count } photos
}
import-new-review-identical = The files are identical. Only one of them is imported unless you keep both
import-new-review-similar = They look similar. This can be a copy, or another photo of the same subject
import-new-skip-description = Do not import the photo on the right
import-new-skip-hint = The file stays where it is. Key 1
import-new-keep-both-description = Import both, and do not find them together again
import-new-keep-both-hint = Photos without a choice are imported as well, but the Library finds them again. Key 3
import-swap-hint = Compare the others of this group with the photo on the right instead. Your choices about them stay
import-swap-button = Swap: keep the right photo
import-keep-others-hint = Keep all photos of this group that you did not decide about. Key 4
import-keep-others-button = Keep the others

# Watched-folder dialog, settings, progress, and statuses. Folder names and
# paths are values; raw diagnostics stay identified as technical details.
import-watch-folder-with-new-photos = Folder with new photos
import-watch-combine-hint = The RAW and the JPEG file of a shot become one photo
import-watch-show-each-large = Show each new photo large
import-watch-description = New photos in this folder are imported at once. Choose the folder where the software of your camera saves its photos.
import-watch-folder-to-watch = Folder to watch
import-watch-import-existing = Import the photos that are there already
import-watch-missing-folder = Choose the folder to watch first
import-watch-title = Watch a folder
import-watch-start = Start watching
import-watching = Watching { $folder }
import-watch-session-ended = The session has ended: { $count ->
    [one] { $count } photo
   *[other] { $count } photos
} added
import-watch-stopped = Stopped watching the folder: { $count ->
    [one] { $count } photo
   *[other] { $count } photos
} added
import-watch-internal-error = Stopped watching the folder: there was an internal error
import-watch-new-photos = New photos: { $count ->
    [one] { $count } photo
   *[other] { $count } photos
}
import-watch-stop = Stop watching
import-watch-show-new-photos = Show new photos
import-watch-show-new-photos-hint = Show each new photo large while the Library is open
import-watch-not-imported = { $count } not imported
import-watch-retry-hint = Tried again automatically
import-watch-unavailable = Watched folder not available
import-watch-session-count = { $name }: { $count } new
import-watch-folder-count = Watching { $name }: { $count } new
