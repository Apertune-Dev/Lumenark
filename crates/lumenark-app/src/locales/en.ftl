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
