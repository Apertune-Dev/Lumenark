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
# { $path } is a file with technical details, in English.
startup-error-log = If you report this problem, add the file { $path }. First delete what others should not see in it, such as your name.

# Application shell and status foundation. Product names, credit names,
# license identifiers, URLs, paths, and raw diagnostics are not translated.
status-ready = Ready
# { $technical-details } is why the graphics card cannot be used.
status-uses-cpu = Using the slower CPU renderer ({ $technical-details })
status-without-effect = The effect “{ $name }” cannot be used: { $technical-details }
error-folder-open = Failed to open the folder: { $technical-details }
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
menu-report-problem = Report a problem…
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
# After Lumenark crashed, at its next start.
crash-title = Lumenark did not close normally
crash-text = If it crashed, a report helps us to fix that. You see it before you send it. If you shut down the computer or ended Lumenark yourself, you can ignore this.
crash-show-report = Show report
crash-not-now = Not now
report-title = Report a problem
report-introduction = Lumenark sends nothing by itself. Read the report, which is in English for the developers, and delete what others should not see, such as names of photos and folders.
# What the report is about.
report-current-session = This session
# { $time } is when Lumenark was started.
report-crashed-session = Before it closed unexpectedly (started { $time })
report-form-hint = The form is on GitHub, where everybody can read it, and needs an account. Describe there what you did, and paste the report.
report-copy-and-open-form = Copy and open the form
report-copied = Copied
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

# A damaged library. Paths and raw diagnostics are values.
recovery-checking = Checking the library…
recovery-repairing = Repairing the library. This can take a few minutes…
recovery-replacing = Opening the library…
# { $kind } is a stable structured-kind key from BackupErrorInfo. The raw
# branch is an unstructured diagnostic and remains verbatim technical details.
# Every branch keeps the legacy "Details: " wrapper byte-identical.
recovery-reason = { $kind ->
    [restore-from-itself] Details: This file is the catalog itself. Choose a backup
    [backup-missing] Details: The backup disappeared: { $path }
    [damaged-copy] Details: The copy differs from the original file
    [catalog-unsupported-version] Details: Catalog schema version { $found } is newer than supported version { $supported }
    [catalog-not-found] Details: Catalog not found at path: { $path }
    [catalog-in-use] Details: The catalog is in use
    [catalog-damaged] Details: The catalog is damaged: { $technical-details }
   *[raw] Details: { $technical-details }
}
recovery-damaged-title = Your library is damaged
recovery-damaged-text = A part of the file with your library and edits cannot be read. Your photos are not affected. Lumenark can try to repair it, and keeps the damaged file.
recovery-damaged-open = You can continue without repairing it, but photos can be missing, the damage can get worse, and what you change now can be lost.
recovery-wait = To repair it, wait until imports, exports, and other tasks have ended.
recovery-repair = Try to repair
recovery-show-backups = Show backups…
recovery-not-now = Not now
recovery-close = Close Lumenark
recovery-try-again = Try again
recovery-incomplete-title = The library can only be repaired in part
recovery-saved-photos = { $count ->
    [one] { $count } photo can be saved.
   *[other] { $count } photos can be saved.
}
recovery-lost-photos = { $count ->
    [one] At least { $count } photo is lost from the library. Its file is not affected, and you can import it again.
   *[other] At least { $count } photos are lost from the library. Their files are not affected, and you can import them again.
}
recovery-lost-edits = { $count ->
    [one] { $count } photo goes back to earlier edits, or has none.
   *[other] { $count } photos go back to earlier edits, or have none.
}
recovery-lost-others = { $count ->
    [one] At least { $count } other entry is lost, such as a step of the history, a folder, or a keyword.
   *[other] At least { $count } other entries are lost, such as steps of the history, folders, or keywords.
}
recovery-left-projects = Shared projects are disconnected, so that nothing is removed for the others. You can join them again.
recovery-lost-files = Files of the lost photos
recovery-copy-files = Copy list
recovery-backup = The latest good backup is from { $time }, with { $count ->
    [one] { $count } photo.
   *[other] { $count } photos.
}
recovery-no-backup = There is no good backup in the backup folder.
recovery-kept = The damaged file is kept, whatever you choose.
recovery-use-repaired = Use the repaired library
recovery-restore = Restore this backup
recovery-failed-title = The library cannot be repaired
recovery-empty = Start with an empty library…
recovery-empty-title = Start with an empty library?
recovery-empty-text = Photos stay where they are, and you can import them again. The new library does not have your edits, ratings, folders, and keywords. The damaged file is kept.
recovery-empty-accept = Start empty
recovery-status-repaired = The library is repaired, and no loss was found. It has { $count ->
    [one] { $count } photo.
   *[other] { $count } photos.
} The damaged file is kept as { $path }
recovery-status-replaced = The library is ready. The damaged file is kept as { $path }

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
settings-page-content-credentials = Content Credentials

# Content Credentials: updating the trust lists (ADR-065). Updates are off by
# default; the request contains nothing about photos, the user, or the library.
content-credentials-updates-description = Content Credentials say who signed a photo and what was changed. Checking them happens on this computer, without a connection. The list of trusted signers comes with the app; updates download a newer list from the address where C2PA publishes it, over an encrypted connection. Nothing about photos, you, or your library is sent.
content-credentials-updates = Update the list of signers
content-credentials-update-now = Update now
# { $date } is the issue date of the trust list that is used, as YYYY-MM-DD.
content-credentials-list-date = List in use, from { $date }
# { $error } is the raw, untranslated reason why an update failed.
content-credentials-update-failed = The update failed: { $error }. The list from before is still used.
# { $date } is the issue date of the new list, as YYYY-MM-DD.
content-credentials-updated = The list of signers was updated to { $date }
# { $date } is the issue date of the list in use, as YYYY-MM-DD.
content-credentials-already-newest = The list in use is already the newest (from { $date }); nothing was changed
# { $error } is the problem that kept the downloaded lists from being removed.
content-credentials-remove-failed = The downloaded lists could not be removed: { $error }. They are still used.

# Content Credentials of a photo. Names, times, and edit labels come from the
# file and stay raw values, shown as plain text. The app never says that
# content is "real" or "authentic": a signature says who signed, not whether
# the content is true.
# { $signer } is the name the signer gave, from the file.
credentials-mark-signed = Signed by { $signer }
credentials-mark-signed-no-name = Signed
credentials-mark-unknown-signer = Signed by an unknown signer
credentials-mark-changed = Changed after it was signed
credentials-mark-unreadable = The credentials cannot be read
credentials-mark-stored-elsewhere = The credentials are stored elsewhere
credentials-details-title = Content Credentials
credentials-details-state-trusted = The signature fits, and the signer is on the trust list
credentials-details-state-unknown = The signature fits, but the signer is not on the trust list. The name it gives is not confirmed
credentials-details-state-changed = The photo or its credentials were changed after they were signed
credentials-signer = Signer
credentials-signer-issuer = Issued by
credentials-signing-time = Signed at
credentials-generator = Device or program
credentials-actions = Edits
credentials-ai-used = AI was used
credentials-ingredients = Earlier versions
credentials-ingredient-valid = signature fits
credentials-ingredient-changed = changed after it was signed
credentials-ingredient-unknown = could not be checked
# { $date } is the issue date of the trust list that was used, as YYYY-MM-DD.
credentials-trust-list-date = Trust list from { $date }

# Codec settings. Provider/library names and versions stay raw at call sites.
# Availability and operation use stable domain keys.
codec-availability = { $status ->
    [built-in] Built in
    [installed] Installed
    [fallback] Compatibility fallback
    [not-offered] Not offered
   *[missing] Missing
}
codec-operation = { $operation ->
    [opening] Opening
   *[exporting] Exporting
}
codec-provider-built-in = Built in
codec-provider-original-file-copy = Original file copy
# { $provider } is a raw technical library name, never translated.
codec-provider-bundled = Bundled { $provider }
# This registry hint was historically the same bytes on every OS. Do not
# substitute the Library's intentionally OS-specific HEIC guidance.
codec-missing-heic-registry = HEIC photos need libheif with a decoder for HEVC. On Fedora, install libheif-freeworld from RPM Fusion; on Ubuntu and Debian, libheif1 and libheif-plugin-libde265. Then restart the app
# Known non-missing capability details. Missing guidance reuses the shared
# LibraryMissingCodec messages and their stable MissingCodecKind mapping.
codec-detail = { $detail ->
    [always-available] Always available
    [installed] Installed
    [jxl-installed] Installed. Animation, CMYK, and spot colors are not supported
    [avif-installed] Installed. 10-bit HDR export uses the bundled encoder
    [avif-fallback] Compatibility fallback: no system AV1 encoder was found. 10-bit HDR export always uses the bundled encoder
    [dng-copy] DNG export copies the original file
    [not-offered] This operation is not offered
    [jxl-export-not-offered] JPEG XL export is not offered
    [heic-export-not-offered] HEIC export is not offered
    [raw-export-not-offered] RAW export is not offered; export to JPEG, PNG, TIFF, WebP, or AVIF
    [video-opening-not-offered] Videos are kept next to photos; other programs play them
   *[video-export-not-offered] Video export is not offered
}
codec-format-video = Video
# The legacy English description contains literal backslash-n sequences, not
# newline characters. The Fluent string literals preserve those exact bytes.
codec-settings-description = JPEG, PNG, TIFF, and RAW photos are built in. HEIC, AVIF, WebP, and JPEG XL use the codec libraries installed on this computer, so what opens depends on what is installed. Apple ProRAW has its own JPEG XL decoder inside Lumenark and does not need libjxl. After installing a codec, press Rescan.
codec-settings-rescan = Rescan
codec-settings-rescan-hint = Load the codec libraries again, for example after installing one
codec-settings-rescan-status = The codec libraries were scanned again
codec-settings-format-header = Format
codec-settings-operation-header = Operation
codec-settings-status-header = Status
codec-settings-provider-header = Provider and guidance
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
# The button opens the folder where users put language files.
language-open-folder = Open language folder
language-open-folder-hint = Put language files (.ftl) into this folder to add or correct a language, then choose the language again
language-progress = { $translated } of { $total } texts are translated. English is used for the others.
# { $file } is the name of a language file, and { $technical-details } the untranslated reason.
language-file-broken = “{ $file }” cannot be used: { $technical-details }
language-file-says-english = “{ $file }” still says that it is English. Change the lines at its top that start with “# lumenark:”
language-file-right-to-left = “{ $file }” cannot be used: Lumenark cannot show text from right to left yet
language-file-outdated = { $count ->
    [one] “{ $file }” has 1 text that does not fit this version of Lumenark. English is used for it.
   *[other] “{ $file }” has { $count } texts that do not fit this version of Lumenark. English is used for them.
}
language-system-effective = Effective language: { $active-name } ({ $active-tag }).
settings-profiles-title = Settings profile
settings-profiles-description = Different sets of settings, for example for home and for a studio.
settings-start-with = Start with
settings-show-filmstrip = Show the filmstrip below the photo
settings-read-ahead = Read the next and previous photo in advance
settings-read-ahead-hint = They open faster, but need up to 1 GB of memory
settings-histogram = Histogram
histogram-brightness = Light
settings-show-photo-map = Show a map for photos with a location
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
# Settings-profile import missing-path problems. { $kind } is the stable
# MissingPathKind key selecting the branch; { $path } is the raw user path,
# never translated. Each branch renders "{label}: { $path }" byte-identical
# to the previous services Display format.
profile-import-missing-path = { $kind ->
    [screen-profile] Color profile of the screen: { $path }
    [soft-proof-profile] Profile for soft proofing: { $path }
    [export-color-profile] Color profile for exports: { $path }
    [export-folder] Folder for exports: { $path }
    [import-folder] Folder for imports: { $path }
    [watched-folder] Watched folder: { $path }
    [watched-destination] Folder for photos of the watched folder: { $path }
    [tether-folder] Folder for tethering: { $path }
   *[profile-import-missing-path-raw] { $path }
}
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
settings-watermark-opacity = Opacity
settings-watermark-color = Color
settings-watermark-kind = Content
settings-watermark-logo = Logo
settings-watermark-text-hint = Your name or studio
settings-watermark-font = Font
settings-watermark-font-standard = Standard
settings-watermark-choose-logo = Choose logo…
settings-watermark-choose-logo-hint = A PNG, JPEG, WebP, or TIFF file. Transparent parts stay transparent. Lumenark keeps a copy of it.
settings-watermark-no-logo = No logo yet
settings-watermark-copying-logo = Copying the logo…
settings-watermark-logo-filter = Pictures
settings-watermark-size-hint = The height of a line of text, or the width of a logo, compared with the width of the photo
settings-watermark-move-sideways = Move sideways
settings-watermark-move-upright = Move up or down
settings-watermark-move-hint = Drag to move the watermark
settings-watermark-unknown-characters = This font does not have all characters of the text. Choose another font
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
settings-assistants-description = Assistants with MCP, such as Claude, can import photos, search your library, and rate and edit photos. This also works while Lumenark is open.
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
error-watermark-logo = The logo could not be added: { $technical-details }
error-watermark-preview = The watermark cannot be shown: { $technical-details }
error-watermark-logo-missing = The logo “{ $name }” is missing. Choose it again
error-watermark-logo-not-chosen = The watermark has no logo yet. Choose one, or turn the watermark off
error-watermark-logo-invisible = “{ $name }” is completely transparent. Choose another logo
error-watermark-logo-format = “{ $name }” cannot be a logo. Choose a PNG, JPEG, WebP, or TIFF file
error-watermark-logo-too-large = “{ $name }” is too large for a logo. It can have up to 20 MB
error-watermark-font-missing = The font “{ $font }” is not on this computer. Choose another one
error-photo-missing = The photo is missing, or its drive is not connected
error-file-changed = The file was changed by another program after its import: { $path }
error-project-folder-not-found = The folder on disk of the project “{ $project }” was not found: { $path }. Connect its drive, or choose another folder in the project settings
error-image-not-in-catalog = The photo is not in the catalog: { $image }

# Structured service errors: file operations, backup, destination, camera, and
# import/job state. Paths, camera names, and version numbers are values.
error-backup-missing = The backup disappeared: { $path }
error-restore-from-itself = This file is the catalog itself. Choose a backup
error-damaged-copy = The copy differs from the original file
error-would-overwrite-original = Refusing to overwrite an original image: { $path }
error-destination-exists = Destination file already exists: { $path }
error-destination-required = Photos on a camera or memory card must be copied to a folder
error-folder-missing = This folder does not exist: { $path }
error-source-missing = The source folder is missing, or its drive is not connected: { $path }
error-destination-missing = The destination folder is missing, or its drive is not connected: { $path }
error-copy-changed = The library has this photo, but its file is missing or was changed: { $path }
error-camera-locked = The camera shows no photos. Unlock it, and allow access to files if it asks
error-camera-in-use = Another program uses the camera. Close programs that show its photos, then connect it again
error-camera-not-allowed = The system does not allow access to the camera
error-camera-disconnected = The connection to the camera was lost
error-camera-missing = This camera is not connected: { $camera }. Connect it and turn it on, then continue
error-photo-not-on-camera = The photo is not on the camera any more
error-job-missing = This import does not exist any more
error-job-running = This import is running already
error-job-not-startable = This import is complete
error-job-version = This import was stored by another version of the app (format { $version })

# Remaining structured service errors. Paths, preset/camera names, and
# pre-formatted numbers are values. { $technical-details } is the raw,
# untranslated diagnostic payload of a mixed variant; it is identified as
# technical details and is never claimed as translated.
error-still-shared = The project is still shared
error-no-camera-jpeg = This photo has no JPEG of the camera
error-destination-on-camera = The destination folder is on a camera or memory card
error-camera-not-watchable = Only folders can be watched, not cameras
error-relative-destination = The destination folder needs a complete path
error-nested-rule = A smart folder cannot be based on another smart folder
error-no-repair-source = There is no other part of the photo that is large enough. Use a smaller size
error-repair-not-found = The repair does not exist anymore
error-unknown-denoise-network = The noise of this photo was removed with a newer version of the app
error-unknown-enlargement-network = This photo was enlarged with a newer version of the app
error-cancelled = Cancelled
error-no-subject = No subject stands out there. Draw the box closer around it, or use the brush
error-no-people = This was not found in the photo. People have to be big enough and visible
error-no-faces = No faces were found in the photo. They have to be big enough and visible
error-no-sky = No sky was found in this photo. Use the brush or a gradient instead
error-lens-profile-library-full = The lens profile library reached its file or decoded-size limit
error-no-lines = There are not enough clear lines. Draw some along walls or edges
error-nothing-to-group = No layers to group
error-reimport-changed = The sidecar or catalog state changed after the re-import preview: { $path }. Preview again
error-file-of-other-photo = This file belongs to another photo of the library: { $path }
error-different-file = This is not the same photo, because its content is different: { $path }
error-different-kind = A RAW file and another format cannot replace each other: { $path }
error-preset-missing = The develop preset "{ $preset }" does not exist any more
error-camera-ambiguous = Several cameras of this model are connected: { $camera }. Connect only the right one
error-not-a-brush = Mask component { $index } is not a brush
error-mask-index-out-of-bounds = Mask component index { $index } out of bounds
error-layer-not-found = Layer not found: { $layer }
error-not-a-group = Layer { $layer } is not a group
error-merged-not-added = The merged photo is saved, but could not be added to the library: { $technical-details } ({ $path })
error-camera-reported = The camera reported an error: { $technical-details }
error-job-store = The progress of the import could not be stored: { $technical-details }
error-job-damaged = The file of this import is damaged: { $technical-details }
error-network = The AI network failed: { $technical-details }
# Layer-template file problems. problem-kind selects the branch; problem-index,
# problem-name-debug (Rust {:?} format), problem-version, problem-expected,
# mask-kind, mask-width, and mask-height are raw payloads; technical-details is
# the raw wrapped diagnostic. The wrapper prefix "The template file cannot be
# used: " matches the previous ServiceError Display. The problem() prefix
# "template {index} {name:?}: " is baked into each applicable branch,
# byte-identical to the previous flattened strings.
error-template-file = The template file cannot be used: { $problem-kind ->
    [no-templates-to-export] there are no templates to export
    [export-serialization] { $technical-details }
    [import-json-parse] { $technical-details }
    [import-deserialization] { $technical-details }
    [not-json-object] the file is not a JSON object
    [no-valid-format] the file has no valid format
    [wrong-file-kind] it is another kind of file
    [no-valid-version] the file has no valid version
    [unsupported-version] unsupported layer-template file version { $problem-version }; expected { $problem-expected }
    [no-template-array] the file has no template array
    [no-templates] the file contains no templates
    [template-not-object] template { $problem-index } is not a JSON object
    [template-unknown-fields] template { $problem-index } has unknown or missing fields
    [name-empty-or-whitespace] template { $problem-index } { $problem-name-debug }: the name is empty or has surrounding whitespace
    [source-size-invalid] template { $problem-index } { $problem-name-debug }: the source size must be finite and positive
    [mask-image] template { $problem-index } { $problem-name-debug }: { $mask-kind ->
        [no-image] a subject mask has no image
        [not-an-object] a subject mask image is not an object
        [no-valid-width] a subject mask has no valid width
        [no-valid-height] a subject mask has no valid height
        [invalid-dimensions] invalid subject mask dimensions { $mask-width }×{ $mask-height }
        [no-valid-runs] a subject mask has no valid runs
        [incomplete-run] a subject mask has an incomplete run
        [invalid-value] a subject mask has an invalid value
        [invalid-run-length] a subject mask has an invalid run length
        [too-large] a subject mask is too large
        [runs-dont-match-dimensions] a subject mask's runs do not match its dimensions
        [expanded-masks-too-large] the expanded masks are too large
        [expanded-masks-exceed-limit] the expanded subject masks exceed 64 MiB
       *[mask-image-raw] { $technical-details }
    }
    [edit-graph-parse] template { $problem-index } { $problem-name-debug }: { $technical-details }
    [settings-outside-layers] template { $problem-index } { $problem-name-debug }: the edit graph contains settings outside the layer stack
    [no-layers] template { $problem-index } { $problem-name-debug }: the template contains no layers
    [layer-count-mismatch] template { $problem-index } { $problem-name-debug }: the layer count does not match its edit graph
    [edit-graph-validation] template { $problem-index } { $problem-name-debug }: { $technical-details }
   *[template-file-raw] { $technical-details }
}
error-look-file = “{ $name }” cannot be used: { $technical-details }
error-lens-profile-file = “{ $name }” cannot be used as a lens profile: { $technical-details }
error-invalid-parameter = Invalid parameter: { $technical-details }

# UI-displayed ImageError variants. Paths, format/operation names, and
# pre-formatted numbers are values. { $technical-details } is the raw,
# untranslated diagnostic payload of a mixed variant; it is identified as
# technical details and is never claimed as translated. Only variants with a
# verified mapper-routed UI display path are mapped; internal/log-only/MCP-only
# diagnostics keep the raw fallback. error-image-raw is displayed through the
# ServiceError::Merge delegation (MergeError::Image first-phase);
# ServiceError::Image does not display Raw directly today.
error-image-decode = Failed to decode image at { $path }: { $technical-details }
error-image-heif = Failed to open { $path }: { $technical-details }
error-image-codec = Failed to { $operation } { $format } at { $path }: { $technical-details }
error-image-unsupported-format = Unsupported image format: { $format }
error-image-lens-correction = Lens correction is outside the supported numeric range
error-image-io = IO error: { $technical-details }
error-image-invalid-dimensions = Invalid image dimensions: { $width }x{ $height }
error-image-raw = Failed to read RAW file { $path }: { $technical-details }

# UI-displayed MergeError variants. { $name } is the file name only, with the
# same file_name fallback as the previous Display (merge.rs:101-103), so the
# output stays byte-identical. { $technical-details } is the raw, untranslated
# diagnostic payload of a mixed variant. Only variants with a verified
# mapper-routed UI display path are mapped; Cancelled keeps the raw fallback
# because the app guard at merge_window.rs:210-212 discards the error when the
# same progress object is cancelled and shows library-status-merging-stopped
# instead. MergeError::Image delegates to the ImageError messages above.
error-merge-count = Choose from 2 to { $count } photos
error-merge-not-raw = Only RAW photos can be merged. { $name } is none
error-merge-other-camera = { $name } is from another camera
error-merge-other-size = { $name } has another size
error-merge-unknown-exposure = { $name } does not say how it was exposed
error-merge-other-scene = { $name } shows something else than the other photos
error-merge-same-exposure = The photos have the same exposure
error-merge-other-focal-length = { $name } was taken with another focal length
error-merge-no-overlap = { $name } does not overlap enough with the other photos
error-merge-moved = The photos do not fit together. The camera may have moved to another place between them
error-merge-write = The merged photo could not be saved: { $technical-details }

# UI-displayed CatalogError variants. { $path } and { $name } are raw values;
# { $found } and { $supported } are pre-formatted numbers; { $technical-details }
# is the raw, untranslated diagnostic payload of a mixed variant. Only variants
# with a verified mapper-routed UI display path are mapped; AlreadyExists,
# InUse, Io, and Audit keep the raw fallback. The five custom-metadata variants
# stay owned by the custom-metadata messages. CatalogError::Edits(CoreError)
# messages bake in the "Cannot read or write edits: " wrapper prefix.
error-catalog-database = Database error: { $technical-details }
error-catalog-not-found = Catalog not found at path: { $path }
error-catalog-unsupported-version = Catalog schema version { $found } is newer than supported version { $supported }
error-catalog-name-exists = The name { $name } is already used here
error-catalog-entry-not-found = Folder or keyword not found in catalog
error-catalog-inside-itself = Nothing can be moved into itself
error-catalog-smart-folder = A smart folder contains the photos that match its rule, nothing else
error-catalog-project-nesting = A project must stay at the top level, it cannot be moved into a folder
error-catalog-rule = Cannot read or write the rule of a smart folder: { $technical-details }
error-catalog-invalid-keyword = A keyword needs a name without /
error-catalog-damaged = The catalog is damaged: { $technical-details }
error-catalog-invalid-comment = Invalid comment: { $technical-details }
error-catalog-edits-serialization = Cannot read or write edits: Serialization error: { $technical-details }
error-catalog-edits-unsupported-edit-version = Cannot read or write edits: Edits use format version { $found }, but this app supports up to { $supported }
error-catalog-edits-unsupported-capture-time-version = Cannot read or write edits: Capture-time details use version { $found }, but this app supports { $supported }
error-catalog-edits-invalid-capture-time-details = Cannot read or write edits: Invalid capture-time details: { $technical-details }

# UI-displayed CoreError variants arriving through ServiceError::Template(CoreError).
# These messages bake in the "The template cannot be used: " wrapper prefix.
# Only Serialization and UnsupportedEditVersion have verified mapper-routed UI
# paths (layer_templates.rs:339, :429, :492); all other inner variants keep the
# raw fallback.
error-template-serialization = The template cannot be used: Serialization error: { $technical-details }
error-template-unsupported-edit-version = The template cannot be used: Edits use format version { $found }, but this app supports up to { $supported }

# UI-displayed PeopleError variants. PeopleError has a single variant,
# Model(String): the outer structure maps here and { $technical-details } is
# the raw, untranslated payload string, identified as technical details and
# never claimed as translated. Only variants with a verified mapper-routed UI
# display path are mapped (develop/people_tool.rs:261,
# develop/repair_search.rs:332, develop/area_tools.rs:428,
# develop/layer_templates.rs:460, all via show_task_error); the services-side
# batch template path (develop/layer_template.rs:832-834) is log-only and
# stays raw.
error-people-model = Searching the photo failed: { $technical-details }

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
error-printer-list = Failed to list printers: { $technical-details }
# The question when the app is closed while a print is prepared.
closing-print-title = A print is still being prepared
closing-print-waiting = Lumenark closes after the print
closing-print-hint = If you stop now, nothing is printed or saved.

# Backup, restore, add-on reports, and Backup-owned closing dialogs. Paths,
# filenames, backup/add-on names, timestamps, and diagnostics are raw values.
backup-window-title = Catalog backups
backup-contents = A backup contains your library, all edits, presets, and settings. Also imported looks, camera and lens profiles, plugins, logos for watermarks, and the color profiles that you chose, but not the photos themselves.
backup-file-filter-catalogs = Catalogs
# { $interval } is a stable BackupInterval key.
backup-interval-name = { $interval ->
    [always] Every time
    [daily] Once a day
    [weekly] Once a week
   *[never] Never
}
backup-interval-hint = Only if something changed since the last backup
# { $kind } is a stable BackupKind key.
backup-kind-name = { $kind ->
    [on-exit] When closing
    [manual] Manual
    [before-restore] Before restoring
   *[before-update] Before an update
}
# { $kind } is a stable AddOnKind key.
backup-add-on-kind-name = { $kind ->
    [look] Look
    [camera-profile] Camera profile
   *[plugin] Plugin
}
# { $size } is the raw numeric readout, formatted before localization.
backup-size-kilobytes = { $size } KB
backup-size-megabytes = { $size } MB
backup-ask-when-closing = Ask when closing
backup-ask-me = Ask me
backup-and-keep = and keep
backup-keep-hint = Older ones are deleted, except for those you create here
backup-folder-button = Folder…
backup-folder-hint = Choose one on another drive, in case this one fails
backup-default-folder = Default
backup-back-up-now = Back up now
backup-no-backups = No backups in this folder.
backup-restore-button = Restore…
backup-restore-from-file = Restore from file…
backup-restore-from-file-hint = For example after moving to another computer
backup-restore-page-button = Restore a backup…
backup-progress = Backing up the catalog…
backup-restoring-progress = Restoring the catalog…
backup-update-progress = Backing up the library before it is updated…
backup-status-backed-up = Backed up to { $path }
backup-status-updated = The library was updated for this version. A backup is in { $path }
backup-close-hub-recovery = Save the recovery code of the Hub before you close Lumenark
backup-catalog-restore-hint = Restore a backup to continue. A damaged catalog is kept.
# Error messages use stable structured-kind keys. The raw branch is an
# unstructured diagnostic and remains verbatim technical details. Path,
# version, and diagnostic arguments are raw values, never translated prose.
backup-error-update = { $kind ->
    [restore-from-itself] This file is the catalog itself. Choose a backup
    [backup-missing] The backup disappeared: { $path }
    [damaged-copy] The copy differs from the original file
    [catalog-unsupported-version] Catalog schema version { $found } is newer than supported version { $supported }
    [catalog-not-found] Catalog not found at path: { $path }
    [catalog-in-use] The catalog is in use
    [catalog-damaged] The catalog is damaged: { $technical-details }
   *[raw] { $technical-details }
}
backup-error-closing = { $kind ->
    [restore-from-itself] This file is the catalog itself. Choose a backup
    [backup-missing] The backup disappeared: { $path }
    [damaged-copy] The copy differs from the original file
    [catalog-unsupported-version] Catalog schema version { $found } is newer than supported version { $supported }
    [catalog-not-found] Catalog not found at path: { $path }
    [catalog-in-use] The catalog is in use
    [catalog-damaged] The catalog is damaged: { $technical-details }
   *[raw] { $technical-details }
}
backup-error-create = { $kind ->
    [restore-from-itself] Failed to back up the catalog: This file is the catalog itself. Choose a backup
    [backup-missing] Failed to back up the catalog: The backup disappeared: { $path }
    [damaged-copy] Failed to back up the catalog: The copy differs from the original file
    [catalog-unsupported-version] Failed to back up the catalog: Catalog schema version { $found } is newer than supported version { $supported }
    [catalog-not-found] Failed to back up the catalog: Catalog not found at path: { $path }
    [catalog-in-use] Failed to back up the catalog: The catalog is in use
    [catalog-damaged] Failed to back up the catalog: The catalog is damaged: { $technical-details }
   *[raw] Failed to back up the catalog: { $technical-details }
}
backup-error-list = { $kind ->
    [restore-from-itself] Failed to read the backup folder: This file is the catalog itself. Choose a backup
    [backup-missing] Failed to read the backup folder: The backup disappeared: { $path }
    [damaged-copy] Failed to read the backup folder: The copy differs from the original file
    [catalog-unsupported-version] Failed to read the backup folder: Catalog schema version { $found } is newer than supported version { $supported }
    [catalog-not-found] Failed to read the backup folder: Catalog not found at path: { $path }
    [catalog-in-use] Failed to read the backup folder: The catalog is in use
    [catalog-damaged] Failed to read the backup folder: The catalog is damaged: { $technical-details }
   *[raw] Failed to read the backup folder: { $technical-details }
}
backup-error-restore = { $kind ->
    [restore-from-itself] The catalog was not restored: This file is the catalog itself. Choose a backup
    [backup-missing] The catalog was not restored: The backup disappeared: { $path }
    [damaged-copy] The catalog was not restored: The copy differs from the original file
    [catalog-unsupported-version] The catalog was not restored: Catalog schema version { $found } is newer than supported version { $supported }
    [catalog-not-found] The catalog was not restored: Catalog not found at path: { $path }
    [catalog-in-use] The catalog was not restored: The catalog is in use
    [catalog-damaged] The catalog was not restored: The catalog is damaged: { $technical-details }
   *[raw] The catalog was not restored: { $technical-details }
}
backup-catalog-open-status = { $kind ->
    [restore-from-itself] Catalog unavailable, edits will not be saved: This file is the catalog itself. Choose a backup
    [backup-missing] Catalog unavailable, edits will not be saved: The backup disappeared: { $path }
    [damaged-copy] Catalog unavailable, edits will not be saved: The copy differs from the original file
    [catalog-unsupported-version] Catalog unavailable, edits will not be saved: Catalog schema version { $found } is newer than supported version { $supported }
    [catalog-not-found] Catalog unavailable, edits will not be saved: Catalog not found at path: { $path }
    [catalog-in-use] Catalog unavailable, edits will not be saved: The catalog is in use
    [catalog-damaged] Catalog unavailable, edits will not be saved: The catalog is damaged: { $technical-details }
   *[raw] Catalog unavailable, edits will not be saved: { $technical-details }
}
backup-catalog-open-problem = { $kind ->
    [restore-from-itself] The catalog cannot be opened: This file is the catalog itself. Choose a backup
    [backup-missing] The catalog cannot be opened: The backup disappeared: { $path }
    [damaged-copy] The catalog cannot be opened: The copy differs from the original file
    [catalog-unsupported-version] The catalog cannot be opened: Catalog schema version { $found } is newer than supported version { $supported }
    [catalog-not-found] The catalog cannot be opened: Catalog not found at path: { $path }
    [catalog-in-use] The catalog cannot be opened: The catalog is in use
    [catalog-damaged] The catalog cannot be opened: The catalog is damaged: { $technical-details }
   *[raw] The catalog cannot be opened: { $technical-details }
}
closing-backup-question = Back up the catalog before closing?
closing-backup-accept = Back up and close
closing-backup-without = Close without backup
closing-backup-failed-title = The catalog was not backed up
closing-backup-close-anyway = Close anyway
closing-export-title = Photos are still being exported
closing-export-waiting-current = Lumenark closes after the current photo
closing-export-waiting = Lumenark closes after the export
closing-export-hint = If you stop now, you can continue with the rest the next time.
closing-work-finish = Finish, then close
closing-work-stop = Stop and close
closing-work-cancel-hint = Do not close
updating-failed-title = The library was not backed up
updating-warning = This version of Lumenark has to update your library. Older versions cannot open it afterwards, and without a backup you cannot go back.
updating-continue = Update without backup
updating-close = Close Lumenark
# { $name } is a raw chosen filename; { $time } is a raw formatted timestamp.
backup-restore-file-question = Restore { $name }?
backup-restore-list-question = Restore the backup from { $time }?
backup-restore-question-text = The library and all edits go back to how they were then. Changes since then are lost, unless you restore the backup that is created now. Photo files do not change. The import history is cleared, also of imports that are not finished.
backup-restore-accept = Restore
backup-restore-with-settings = Also restore settings and presets
backup-restore-with-settings-hint = Also adds missing color profiles (ICC). The settings of backups stay as they are
backup-restore-adds-missing = Missing looks, camera profiles, plugins, and logos are always added.
# One complete message owns all restore-report punctuation and word order.
# Presence keys are stable: zero/nonzero, missing/other, and none/present.
# { $count } and { $added } are numeric plural operands. { $added } is only an
# aggregate count: these legacy aggregate branches do not claim per-kind counts.
# { $damaged } is a raw path; { $problem } is rendered from its own stable status.
backup-restore-result = Catalog restored, with { $count ->
    [one] { $count } photo
   *[other] { $count } photos
}{ $damaged-kind ->
    [zero] { "" }
   *[nonzero] . The damaged one is kept as { $damaged }
}{ $settings-kind ->
    [missing] . The backup contains no settings and presets
   *[other] { "" }
}{ $problem-kind ->
    [none] { "" }
   *[present] . { $problem }
}{ $added-kind ->
    [zero] { "" }
   *[nonzero] . Added { $added ->
        [one] { $added } look, profile, plugin, or logo
       *[other] { $added } looks, profiles, plugins, or logos
    }
}
backup-settings-restore-failed = The settings and presets were not restored: { $technical-details }
backup-add-ons-title = Some photos can look different
backup-add-ons-missing-label = Photos use these, but they are not on this computer:
backup-add-ons-missing-help = Import looks and camera profiles under “Looks” in Develop, and install plugins in the settings. The photos keep their edits, and look as before afterwards.
backup-add-ons-failed-label = These are damaged in the backup, or could not be saved:
backup-add-ons-other-versions-label = These plugins are installed in another version, which was kept:
backup-add-on-failure-look-list = the list of looks
backup-add-on-failure-plugin-disabled-list = the list of plugins that are switched off
# Raw names and freshly rendered stable failure descriptions use these complete
# list messages. The recursive `rest` value is never cached.
backup-add-on-list-one = { $name }
backup-add-on-list-two = { $first }, { $second }
backup-add-on-list-many = { $first }, { $rest }

# Shared with the parent Import session; integration keeps one copy of each.
# { $technical-details } is a raw, untranslated diagnostic, identified as
# technical details and never claimed as translated.
technical-details = Technical details: { $technical-details }

# One foreign develop field issue. { $property } and { $value } are raw,
# untranslated values. { $kind } is a stable app-side key. { $value-kind } is
# "zero" without a value and "nonzero" with one; the punctuation is in
# placeables so no quotation marks render literally.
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

# Shared count messages; integration keeps one copy of each. Photo-only counts
# use status-photo-count above.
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

# Generic action labels shared by several Library dialogs.
action-save = Save
action-add = Add
action-delete = Delete
action-edit = Edit
action-remove = Remove
action-replace = Replace
action-rename = Rename
action-change = Change
action-stop = Stop
action-merge = Merge
library-stopping = Stopping…

# Library module: the view, grid, loupe, and compare. Filenames, paths, and
# raw diagnostics are values, not translated fragments.
library-error-read = Failed to read the library: { $technical-details }
library-error-change = Failed to change the library: { $technical-details }
library-status-opening-video = Opening { $filename } in the video player…
library-status-removed-from-folder = Removed from the folder: { $count ->
    [one] { $count } photo
   *[other] { $count } photos
}
library-status-keyword-removed = Keyword removed: { $count ->
    [one] { $count } photo
   *[other] { $count } photos
}
library-not-available = The library is not available. You can still open single photos.
library-open-photo = Open photo…
library-no-match = No photo matches the filter.
library-no-photos-here = No photos here. Drag some onto a folder to add them.
library-empty = Your library is empty
library-import-photos = Import photos…
library-copy-badge = Copy { $variant }
library-new-feedback-badge = 💬 { $count } new
library-missing = Missing
library-open = Open
library-export = Export…
library-export-hint = Export the selected photos
library-edits-menu = Edits
library-edits-menu-hint = Copy and paste edits, use presets, or reset
library-folders-menu = Folders
library-change-capture-time = Change capture time…
library-change-capture-time-hint = If the clock of the camera was wrong
library-remove-from-library = Remove from the library…
library-delete-from-disk = ⚠ Delete from disk…
library-delete-from-disk-hint = Move originals, XMP sidecars, and RAW+JPEG companions to the OS trash. This is not catalog-only removal
library-open-hint-video = Play this video in the default player of the system
library-open-hint-awaited = Show the preview of this photo
library-open-hint-edit = Edit this photo
library-no-preview = No preview
library-missing-codec-heic = { $os ->
    [linux] HEIC photos need libheif with a decoder for HEVC. On Fedora, install libheif-freeworld from RPM Fusion; on Ubuntu and Debian, libheif1 and libheif-plugin-libde265. Then restart the app
    [windows] HEIC photos need “HEIF Image Extensions” and “HEVC Video Extensions” from the Microsoft Store. Then restart the app
    [macos] HEIC photos need a system HEVC decoder. Then restart the app
   *[other] HEIC photos cannot be opened on this system
}
library-missing-codec-avif = { $os ->
    [linux] AVIF photos need libheif with an AV1 decoder. Install libheif and its AV1 decoder plugin (package names differ by distribution). Then restart the app
    [windows] AVIF photos need libheif with an AV1 decoder installed. Then restart the app
    [macos] AVIF photos need libheif with an AV1 decoder installed. Then restart the app
   *[other] AVIF photos need libheif with an AV1 decoder installed. Then restart the app
}
library-missing-codec-jxl = { $os ->
    [linux] JPEG XL photos need libjxl. On Fedora, install libjxl; on Ubuntu and Debian, libjxl0.7 or libjxl0.11. Then restart the app
    [windows] JPEG XL photos need libjxl. Install the JPEG XL library for your operating system, for example with Homebrew on macOS. Then restart the app
    [macos] JPEG XL photos need libjxl. Install the JPEG XL library for your operating system, for example with Homebrew on macOS. Then restart the app
   *[other] JPEG XL photos need libjxl. Install the JPEG XL library for your operating system, for example with Homebrew on macOS. Then restart the app
}
library-missing-codec-webp-decode = { $os ->
    [linux] WebP photos need libwebp. On Fedora, install libwebp; on Ubuntu and Debian, libwebp7. Then restart the app
    [windows] WebP photos need libwebp. Install the WebP library for your operating system, for example with Homebrew on macOS. Then restart the app
    [macos] WebP photos need libwebp. Install the WebP library for your operating system, for example with Homebrew on macOS. Then restart the app
   *[other] WebP photos need libwebp. Install the WebP library for your operating system, for example with Homebrew on macOS. Then restart the app
}
library-missing-codec-webp-export = { $os ->
    [linux] WebP export needs libwebp and libwebpmux. On Fedora, install libwebp; on Ubuntu and Debian, libwebp7 and libwebpmux3. Then restart the app
    [windows] WebP export needs libwebp and libwebpmux. Install both WebP libraries for your operating system, for example with Homebrew on macOS. Then restart the app
    [macos] WebP export needs libwebp and libwebpmux. Install both WebP libraries for your operating system, for example with Homebrew on macOS. Then restart the app
   *[other] WebP export needs libwebp and libwebpmux. Install both WebP libraries for your operating system, for example with Homebrew on macOS. Then restart the app
}
library-not-for-videos = This works only with photos. Double-click a video to play it
library-back-to-grid = Back to the grid (Esc)
library-no-reference-photo = No reference photo
library-loading = Loading…
library-reference = Reference
library-candidate = Candidate
library-previous-candidate = Previous candidate (left arrow key)
library-next-candidate = Next candidate (right arrow key)
library-right-filename = Right: { $filename }
library-no-photo-selected = No photo selected
library-back-to-grid-button = Back to grid
library-previous-photo = Previous photo (left arrow key)
library-next-photo = Next photo (right arrow key)
library-position-of = { $position } of { $total }
library-grid = Grid
library-error-compare-preview = Failed to update compare preview: { $technical-details }
library-error-preview-update = Failed to update preview: { $technical-details }

# Library sidebar: places, folder and keyword trees, and their menus. Node
# names are user content and stay raw. { $shared } is "yes" or "no".
library-watch-folder = Watch a folder…
library-watch-folder-hint = Import new photos as soon as they appear in a folder, for example while taking photos with a connected camera
library-find-similar = Find similar photos…
library-find-similar-hint = Compares how the photos that are shown now look, for example to find smaller copies. This reads each photo once, which can take long, but nothing changes until you decide
library-all-photos = All photos
library-unsorted = In no folder
library-projects = Projects
library-folders = Folders
library-keywords = Keywords
library-projects-empty = Create a project to group a body of work.
library-folders-empty = Create a folder, then drag photos onto it.
library-keywords-empty = Select photos to add keywords to them.
library-project-settings-title = Project settings
library-default-develop-preset = Default develop preset
library-default-develop-preset-hint = Applied when a photo without edits is opened within this project
library-export-preset = Export preset
library-export-preset-hint = Applied when photos of this project are exported
library-project-disk-folder = Folder on disk
library-project-disk-folder-hint = For the files of this project, such as new photos and exports. Files that exist stay where they are
library-project-disk-folder-none = None. Choose a folder or enter its path
library-project-disk-folder-note = It contains files only. Edits, ratings, and keywords stay in the library, so a copy of the folder does not contain them.
library-project-originals-name = Subfolder for new photos
library-project-exports-name = Subfolder for exports
library-project-folder-used = This folder belongs to the project “{ $project }”, is inside of its folder, or contains it. Choose another one.
library-project-folder-names = The subfolders need two different names without characters such as / or :
library-project-folder-missing = This folder and the one around it do not exist, or their drive is not connected.
library-project-folder-relative = Enter the whole path of the folder.
library-project-folder-on-camera = This folder is on a camera or memory card. Choose one on this computer or another drive.
library-project-folder-failed = The folder could not be created: { $technical-details }
library-project-folder-lost = The folder of this project is not there. Its drive may not be connected. If it was moved or renamed, choose its new place and save: photos with the same content are found there again.
library-project-all-inside = All photos of this project are stored in it
library-project-elsewhere = { $count } of { $total } photos are stored elsewhere
library-show-them = Show them
library-only-elsewhere = Only photos outside of the folder on disk of the project are shown
library-show-all-again = Show all
library-status-already-in = Already in { $name }
library-status-added-to = Added { $count ->
    [one] { $count } photo
   *[other] { $count } photos
} to { $name }
library-delete-smart-folder-title = Delete the smart folder { $name }?
library-delete-smart-folder-text = { $shared ->
    [yes] All photos stay in the library. It is not synced here any more, but stays in the Hub and on other computers. You can undo this until you close Lumenark.
   *[no] All photos stay in the library. You can undo this until you close Lumenark.
}
library-delete-folder-title = Delete the folder { $name }?
library-delete-folder-text = { $shared ->
    [yes] Its subfolders are deleted as well. All photos stay in the library. It is not synced here any more, but stays in the Hub and on other computers. You can undo this until you close Lumenark.
   *[no] Its subfolders are deleted as well. All photos stay in the library. You can undo this until you close Lumenark.
}
library-delete-keyword-title = Delete the keyword { $name }?
library-delete-keyword-text = It is removed from all photos, with the keywords inside of it. The photos stay in the library. You can undo this until you close Lumenark.
library-folders-hint = Folders exist only in Lumenark. A photo can be in several of them, and its file is never moved
library-keywords-hint = A photo with a keyword is also found by the keywords around it
library-header-menu-hint = Change what is selected below
library-header-menu-disabled-hint = Select something below first
library-new-folder-hint = New folder
library-new-keyword-hint = New keyword
library-shared-project-locked = You may not change this shared project
library-shared-project-menu = Shared project…
library-invite-members = Invite and members…
library-members = Members…
library-sync-now = Sync now
library-stop-sharing = Stop sharing…
library-leave = Leave…
library-share = Share…
library-edit-rule = Edit rule
library-project-settings-menu = Project settings…
library-import-into-folder = Import into folder…
library-new-subfolder = New subfolder
library-new-keyword-inside = New keyword inside
library-move-to = Move to
library-top-level = Top level
library-merge-into = Merge into
library-merge-into-hint = Replace this keyword by another one on all photos
library-delete-menu = Delete…
library-none-choice = — none —

# Library filter bar and smart-folder rule editing. { $color } is a stable
# app-side key (the canonical catalog value), not translated data.
library-search-hint = Search
library-at-least = At least
library-flag-picks = Picks
library-flag-none = No flag
library-flag-rejects = Rejects
library-flag-pick = Pick
library-flag-reject = Reject
library-date-from = From
library-date-to = to
library-any-time = Any time
library-last-days = Last { $days } days
library-any-camera = Any camera
library-any-lens = Any lens
library-selected-cameras = { $count } cameras
library-selected-lenses = { $count } lenses
library-clear-filter = Clear filter
# What photos are sorted by, and in which direction
library-sort-chosen = { $key } · { $direction }
library-sort-hint = The order of the photos, also in the filmstrip. Choose it again to sort after changing ratings or labels
library-sort-capture-time = Capture time
library-sort-import-time = Import time
library-sort-file-name = File name
library-sort-rating = Rating
library-sort-color-label = Color label
library-sort-latest = Latest first
library-sort-oldest = Oldest first
library-sort-a-to-z = A to Z
library-sort-z-to-a = Z to A
library-sort-highest = Highest first
library-sort-lowest = Lowest first
library-sort-red = Red first
library-sort-magenta = Magenta first
library-shown-selected = { $shown } of { $total } shown, { $selected } selected
library-select-all = Select all
library-select-none = Select none
library-save-as-smart-folder = Save as smart folder
library-save-as-smart-folder-hint = A folder that always contains the photos that are shown now, and new ones that match
library-rule-of = Rule of { $name }:
library-rule-hint = Choose a folder or keyword on the left, and a filter above.
library-save-rule = Save rule
library-save-rule-disabled-hint = A smart folder cannot be based on another smart folder
library-match-all = All
library-match-all-hint = All conditions must be met (AND)
library-match-any = Any
library-match-any-hint = Any condition can be met (OR)
library-photo-size-hint = Size of the photos
library-second-window-hint = Show the selected photo large on another screen
library-second-window = Second window
library-focus-mode-hint = Show only the photo, without panels
library-focus-mode = Focus mode
library-select-photo-first = Select a photo first
library-compare = Compare
library-compare-hint = Compare two photos side by side
library-loupe = Loupe
library-loupe-hint = Show the selected photo large
library-grid-hint = Show small photos
library-date-hint = Year-month-day
library-color-label = { $color ->
    [red] Red
    [orange] Orange
    [yellow] Yellow
    [green] Green
    [blue] Blue
    [purple] Purple
   *[magenta] Magenta
}

# Library details panel. Keyword paths and file names are user content.
library-select-photo-hint = Select a photo to rate it or to add it to folders.
library-double-click-hint = Double-click a photo to edit it, or a video to play it.
library-edits-menu-button = Edits ⏷
library-folders-menu-button = Folders ⏷
library-shared-no-edit = You may not edit some of these photos of shared projects.
library-suggest-keywords = Suggest keywords
library-suggest-keywords-hint = Let AI find keywords for the selected photos
library-file-missing = The file is missing
library-file = File
library-jpeg = JPEG
library-taken = Taken
library-size = Size
# An example of a keyword below another one.
library-keyword-example-hint = Places/Italy
library-keyword-remove-hint = { $path }{ "\u000A" }Click to remove
library-keyword-removable = { $name } ✖
library-keyword-removable-count = { $name } ({ $count }) ✖
library-new-folder-button = + New folder
library-remove-from-folder = Remove from this folder
library-remove-from-folder-hint = The photo stays in the library and in its other folders

# Library capture-time dialog. Dates, offsets, and zone names are raw values;
# EXIF and XMP are technical tokens.
library-capture-time-title = Change the capture time of { $count ->
    [one] { $count } photo
   *[other] { $count } photos
}
library-capture-time-originals-stay = The original files stay as they are.
library-capture-time-local-unchanged = Local date and time values stay unchanged.
library-unknown = Unknown
library-new-utc-offset = New UTC offset: { $offset }
library-capture-time-restore-original = Restore the original file value, including its offset and zone.
library-capture-time-offset-error = Enter an offset like +02:00 or -05:30, or leave it empty
library-capture-time-exact-error = Enter a date and time like 2025-12-31 18:30:00
library-reset-to-original = Reset to original
library-move-by-amount = Move by an amount
library-move-by-amount-hint = For example after a trip with the wrong time zone
library-later = Later
library-earlier = Earlier
library-days = Days
library-hours = Hours
library-minutes = Minutes
library-seconds = Seconds
library-exact-time-of-photo = Enter the exact time of a photo
library-exact-time-hint = For example of a clock in the photo, or from another camera
library-others-move-same = The others move by the same amount.
library-year-month-day-hours-minutes = Year-month-day hours:minutes
library-change-utc-offset = Change the UTC offset
library-change-utc-offset-hint = For example +02:00 or -05:30. Named zones are not converted.
library-offset-empty-hint = Leave empty when the offset is unknown. Local times stay unchanged.
library-same-offset-all = The same offset is applied to every selected photo.
library-previous-photo-hint = Previous photo
library-next-photo-hint = Next photo
library-photo = Photo
library-now = Now
library-new = New
library-stays-as-it-is = Stays as it is
library-and-more = And { $count } more
library-no-time-to-change = Without a time to change, so they stay as they are: { $count ->
    [one] { $count } photo
   *[other] { $count } photos
}
library-status-capture-time-changed = Capture time changed: { $count ->
    [one] { $count } photo
   *[other] { $count } photos
}
library-status-capture-time-offset-changed = Capture time offset changed: { $count ->
    [one] { $count } photo
   *[other] { $count } photos
}
library-status-capture-time-reset = Capture time reset: { $count ->
    [one] { $count } photo
   *[other] { $count } photos
}

# The capture-time description is one complete message: the catalog controls
# the wording, punctuation, separators, and order. { $time }, { $offset }, and
# { $zone } are raw formatted values and stay verbatim; { $suffix-kind } and
# { $provenance-kind } are stable select keys computed from the actual optional
# values, never display text. EXIF and XMP are raw technical tokens.
library-capture-time-description = { $suffix-kind ->
    [none] { $time }
    [offset] { $time } — { $offset }
    [zone] { $time } — { $zone }
    [offset-zone] { $time } — { $offset }, { $zone }
    [provenance] { $time } — { $provenance-kind ->
        [none] { "" }
        [exif] EXIF
        [xmp] XMP
        [estimated] estimated from file modification
        [edited] edited
       *[legacy] legacy
    }
    [offset-provenance] { $time } — { $offset }, { $provenance-kind ->
        [none] { "" }
        [exif] EXIF
        [xmp] XMP
        [estimated] estimated from file modification
        [edited] edited
       *[legacy] legacy
    }
    [zone-provenance] { $time } — { $zone }, { $provenance-kind ->
        [none] { "" }
        [exif] EXIF
        [xmp] XMP
        [estimated] estimated from file modification
        [edited] edited
       *[legacy] legacy
    }
   *[offset-zone-provenance] { $time } — { $offset }, { $zone }, { $provenance-kind ->
        [none] { "" }
        [exif] EXIF
        [xmp] XMP
        [estimated] estimated from file modification
        [edited] edited
       *[legacy] legacy
    }
}

# Library comment thread. Author names and comment bodies are user content.
library-comments = Comments
library-comments-multiple = Comments are edited one photo at a time. Select one photo to read and write its comments.
library-comments-video = Videos do not have comments in this version.
library-no-comments-yet = No comments yet.
library-comment-signed-hint = New comments are signed “{ $author }”. Change the name in the Collaboration settings.
library-write-comment = Write a comment
library-delete-comment-question = Delete this comment?
library-status-comment-added = Comment added
library-status-comment-saved = Comment saved
library-status-comment-deleted = Comment deleted

# Library description and custom-field editors. { $field } and { $name } are
# stable keys or raw user content; custom field labels are user content.
library-description-field = { $field ->
    [title] Title
    [caption] Caption
    [creator] Creator
   *[copyright] Copyright
}
library-description-field-in-text = { $field ->
    [title] title
    [caption] caption
    [creator] creator
   *[copyright] copyright
}
library-gps-location-in-text = GPS location
library-custom-field = Custom field
library-custom-field-in-text = “{ $name }”
library-remove-field-hint = Remove the { $field }
library-status-description-changed = { $field-kind ->
    [fixed] { $field ->
        [title] Title
        [caption] Caption
        [creator] Creator
        [location] GPS
       *[copyright] Copyright
    }
    [custom] { $name }
   *[custom-missing] Custom field
} changed: { $count ->
    [one] { $count } photo
   *[other] { $count } photos
}
library-remove-field-question = Remove the { $field } of { $count ->
    [one] { $count } photo
   *[other] { $count } photos
}?
library-replace-field-question = Replace the { $field } of { $count ->
    [one] { $count } photo
   *[other] { $count } photos
}?
library-description-question-text = Some of them have one already.
library-fill-creator-copyright = Fill in creator and copyright
library-fill-creator-copyright-hint = Use the texts of the settings where they are missing
library-status-creator-copyright-changed = Creator and copyright: { $count ->
    [one] { $count } photo
   *[other] { $count } photos
} changed
library-custom-fields-button = Custom fields…
library-custom-fields-hint = Add fields for other information, such as a client or a job number
library-fill-in-menu = Fill in ⏷
library-fill-in-hint = Use a template for custom fields that have no value yet
library-status-template-nothing = { $name }: there was nothing to fill in
library-status-template-changed = { $name }: { $count ->
    [one] { $count } photo
   *[other] { $count } photos
} changed
library-error-gps-location = This is not a GPS location: use degrees like 48.505, 2.26
library-different-values = Different values
library-location-hint = Like 48.505, 2.26
library-error-find-photos-without-metadata = Failed to find photos without metadata: { $technical-details }
library-error-read-photos-metadata = Failed to read metadata of photos: { $technical-details }
library-template-added-hint = Added to imported photos that have no creator or copyright.
library-your-name-hint = Your name
library-copyright-hint = © { "{year}" } Your name
library-year-hint = { "{year}" } is the year in which a photo was taken.

# Library photo merging. { $kind } and { $projection } are stable app-side
# keys; file names are raw values.
library-merge-to-hdr = Merge to HDR…
library-merge-to-hdr-hint = Makes one photo from RAW photos of the same scene with different exposures. It has details in bright and dark parts, and can be edited like a RAW photo
library-merge-to-panorama = Merge to Panorama…
library-merge-to-panorama-hint = Makes one wide photo from RAW photos that overlap. It can be edited like a RAW photo
library-status-merge-wait = Wait until the other photos are merged
library-status-merge-select-two = Select at least two different photos
library-merge-title = Merge { $count ->
    [one] { $count } photo
   *[other] { $count } photos
} to { $kind ->
    [hdr] HDR
   *[panorama] a panorama
}
library-merge-saved-as = It is saved as a DNG file next to the photos. They stay as they are.
library-merge-problem-raw-only = Only RAW photos can be merged
library-merge-problem-too-many = Select at most { $max } photos
library-merge-problem-cameras = The photos are from different cameras
library-status-merging = Merging photos…
library-status-merging-stopped = Merging was stopped
library-error-merge = Failed to merge the photos: { $technical-details }
library-merge-progress = Merging photos
library-hdr-description = The new photo looks like the one with the middle exposure, but keeps details in bright and dark parts. In Develop, lower Exposure and raise Shadows to show them.
library-hdr-align = Align photos
library-hdr-align-hint = For photos that were taken without a tripod
library-hdr-remove-movement = Remove movement
library-hdr-remove-movement-hint = Uses only one photo where something moved, for example people or leaves
library-panorama-description = The photos must overlap, best by a third, and be taken from the same place. Their order does not matter.
library-projection = Projection
library-projection-name = { $projection ->
    [automatic] Automatic
    [perspective] Perspective
    [cylinder] Cylinder
   *[sphere] Sphere
}
library-projection-hint = { $projection ->
    [automatic] Chooses the projection by how much the photos show
    [perspective] All straight lines stay straight. For narrow views
    [cylinder] Upright lines stay straight. For wide views
   *[sphere] For views that are wide and high, up to all around
}
library-panorama-crop = Crop empty edges
library-panorama-crop-hint = The edges of a panorama are not straight. Without this, the parts around it are black
library-status-merged = Merged to { $name }{ $not-aligned-kind ->
    [zero] { "" }
   *[nonzero] { ". " }{ $not-aligned ->
        [one] { $not-aligned } photo
       *[other] { $not-aligned } photos
    } could not be aligned
}

# Library missing-file search. Paths and reasons are raw values. { $state } is
# "stopped" or "finished"; the *-kind arguments are "zero" or "nonzero".
library-find-missing-file = Find missing file…
library-find-missing-file-hint = Choose where the file is now. Other missing photos that were moved in the same way are found as well
library-search-folder-button = Search a folder for missing files…
library-search-folder-hint = Looks for all missing files of the library in a folder and its subfolders, by name and content
library-missing-files = Missing files: { $count }
library-missing-files-hint = Their files were moved, renamed, or deleted, or their disk is not connected
library-show-only-these = Show only these
library-status-wait-search-import = Wait until the current search or import is finished
library-status-looking-for-missing = Looking for missing files…
library-error-check-files = Failed to check the files: { $technical-details }
library-error-no-file-found = No file was found again: { $technical-details }
library-stop-search = Stop search
library-progress-of = { $done } of { $total }
library-status-search-result = { $state ->
    [stopped] Search stopped
   *[finished] Search finished
}: { $found ->
    [one] { $found } photo
   *[other] { $found } photos
} found again{ $companions-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $companions } JPEG of RAW photos
}{ $missing-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $missing } still missing
}{ $failed-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $failed } not read
}{ $details-kind ->
    [zero] { "" }
   *[nonzero] { ": " }{ $technical-details }
}
library-find-file-dialog-title = Find { $name }
library-search-folder-dialog-title = Search a folder for missing files

# Library RAW+JPEG pairs.
library-combine-pairs = Combine RAW and JPEG
library-combine-pairs-hint = Selected RAW and JPEG or HEIC photos with the same name become one photo, if they are in the same folder or were taken at the same time. The files stay where they are
library-separate-pairs = Separate RAW and JPEG
library-separate-pairs-hint = The JPEG becomes a photo of its own, with the same metadata but without edits
library-error-find-pairs = Failed to find RAW and JPEG pairs: { $technical-details }
library-status-pairs-not-combined-copies = Not combined, because the JPEG has virtual copies. Remove them first
library-status-pairs-none-selected = No RAW and JPEG photos with the same name are selected
library-status-pairs-combined = RAW and JPEG combined: { $count ->
    [one] { $count } photo
   *[other] { $count } photos
}
library-error-combine-pairs = Failed to combine RAW and JPEG: { $technical-details }
library-pair-question-title = Combine RAW and JPEG of { $count ->
    [one] { $count } photo
   *[other] { $count } photos
}?
library-pair-question-text = The RAW and the JPEG photo have different ratings, labels, flags, or texts, or the JPEG has edits. Which ones do you want to keep? Keywords and folders of both are kept.
action-combine = Combine
library-pair-raw-choice = Those of the RAW photo
library-pair-raw-hint = Edits of the JPEG photo are deleted. This cannot be undone.
library-pair-jpeg-choice = Those of the JPEG photo
library-pair-jpeg-hint = If it has edits, they replace those of the RAW photo, which stay in the history. They can look different on a RAW photo.
library-error-separate-pairs = Failed to separate RAW and JPEG: { $technical-details }
library-status-pairs-separated = RAW and JPEG separated: { $count ->
    [one] { $count } photo
   *[other] { $count } photos
}{ $failed-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $failed } failed
}{ $details-kind ->
    [zero] { "" }
   *[nonzero] { ": " }{ $technical-details }
}

# Library similar-photo search and review. { $state } is "stopped", "no-new",
# "none", or "found"; { $choice } is "skip", "replace", or "keep-both"; the
# *-kind and sep-* arguments are stable app-side keys.
library-status-looking-for-similar = Looking for similar photos…
library-error-find-similar = Failed to find similar photos: { $technical-details }
library-similar-photos-button = Similar photos: { $count ->
    [one] { $count } group
   *[other] { $count } groups
}…
library-show-kept-button = Show { $count ->
    [one] { $count } photo
   *[other] { $count } photos
} kept before…
library-show-kept-hint = Decide again about similar photos that you wanted to keep
library-similar-stop-hint = Photos that were compared already are not read again the next time
library-similar-progress-hint = Looking for similar photos
library-status-similar-found = { $state ->
    [stopped] Search for similar photos stopped. The next one continues there
    [no-new] No new similar photos among { $count ->
        [one] { $count } photo
       *[other] { $count } photos
    }
    [none] No similar photos among { $count ->
        [one] { $count } photo
       *[other] { $count } photos
    }
   *[found] { $groups ->
        [one] { $groups } group
       *[other] { $groups } groups
    } of similar photos among { $count ->
        [one] { $count } photo
       *[other] { $count } photos
    }
}{ $kept-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $kept } kept before
}{ $left-out-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $left-out } could not be compared
}
library-similar-choice-name = { $choice ->
    [skip] Remove
    [replace] Replace
   *[keep-both] Keep both
}
library-similar-choice-description = { $choice ->
    [skip] Keep only the photo on the left
    [replace] File of the right photo, edits of the left one
   *[keep-both] Both stay, and are not found together again
}
library-similar-choice-key-hint = { $choice ->
    [skip] The photo on the right is removed from the library when you apply it.
    [replace] The left photo keeps everything but its file. The entry on the right is removed with its own edits. The previous file stays on disk.
   *[keep-both] Until one of them gets another file.
} Also key { $number }
library-similar-choice-disabled-hint = A RAW file and another format cannot replace each other, and neither can photos that consist of a RAW and a JPEG file
library-similar-kept-before = Kept before
library-similar-undecided = Undecided
library-similar-stays = Stays
library-similar-similar = Similar
library-similar-better-hint = It stays instead of the photo on the left, and you decide about that one later
library-similar-remove-rest = Remove the rest
library-similar-remove-rest-hint = Remove all photos of this group that you did not decide about. Nothing happens before you apply your choices
library-similar-measuring = Comparing the sharpness…
library-similar-undecided-count = { $count } undecided
library-similar-apply = Apply choices
library-similar-apply-confirm = Apply choices…
library-similar-apply-disabled-hint = There are no choices yet. Undecided photos stay
library-similar-decisions-summary = Remove: { $removed } · Replace: { $replaced } · Keep: { $kept }
library-status-similar-applied = Similar photos: { $replaced-kind ->
    [zero] { "" }
   *[nonzero] { $replaced } replaced
}{ $removed-kind ->
    [zero] { "" }
   *[nonzero] { $sep-removed ->
        [yes] { ", " }
       *[no] { "" }
    }{ $removed } removed
}{ $kept-kind ->
    [zero] { "" }
   *[nonzero] { $sep-kept ->
        [yes] { ", " }
       *[no] { "" }
    }{ $kept } kept
}
library-similar-question-text = { $replaced-kind ->
    [zero] { "" }
   *[nonzero] { $replaced ->
        [one] { $replaced } photo
       *[other] { $replaced } photos
    } will use another file and keep the edits.
}{ $removed-kind ->
    [zero] { "" }
   *[nonzero] { $sep-removed ->
        [yes] { " " }
       *[no] { "" }
    }{ $removed ->
        [one] { $removed } photo
       *[other] { $removed } photos
    } will be removed, with virtual copies, edits, ratings, and keywords.
}{ $kept-kind ->
    [zero] { "" }
   *[nonzero] { $sep-kept ->
        [yes] { " " }
       *[no] { "" }
    }{ $kept ->
        [one] { $kept } photo
       *[other] { $kept } photos
    } will be kept, and not found as similar again.
}
library-similar-close-question = Close without applying { $count ->
    [one] { $count } choice
   *[other] { $count } choices
}?
library-similar-close-text = All photos stay as they are.
action-close = Close
library-similar-apply-question = Apply { $count ->
    [one] { $count } choice
   *[other] { $count } choices
}?
action-apply = Apply
library-similar-undo-hint = You can undo this until you close Lumenark.
library-similar-undo-hover-hint = You can undo this until you close Lumenark
library-similar-show-kept-button = Show { $count } kept before…
library-similar-show-kept-hint = Search again, with similar photos that you wanted to keep
library-similar-keep-files = Keep the removed files on disk
library-similar-trash-files = Move the removed files to the trash
library-similar-trash-warning = ⚠ Originals, XMP sidecars, and JPEG files of RAW photos leave their folders. You cannot undo this, and earlier changes of the library cannot be undone afterwards either
library-status-similar-wait-loaded = Wait until both photos are loaded, then try again
library-error-similar-save-edits = Nothing changed, because saving the edits failed: { $technical-details }
library-similar-all-photos = All photos
library-similar-all-photos-hint = Back to all photos (Esc)
library-similar-group-of = Group { $group } of { $groups }, { $count ->
    [one] { $count } photo
   *[other] { $count } photos
}
library-similar-identical = The files are identical
library-similar-look-alike = They look similar. This can be a copy, or another photo of the same subject
library-similar-not-compared = Not compared: { $count ->
    [one] { $count } photo
   *[other] { $count } photos
}
library-similar-missing-files = Files that are missing: { $count }
library-similar-not-read = Not read
library-similar-apply-first = Apply your choices first
library-similar-video = Video

# Library undo and redo. { $step } is the stable LibraryStepKind key; { $verb } and
# { $travel } are the stable keys "undo" or "redo".
library-undo = Undo
library-redo = Redo
library-undo-hint = { $travel ->
    [undo] Undo
   *[redo] Redo
}: { $step ->
    [add-to-folder] Adding to a folder
    [remove-from-folder] Removing from a folder
    [create-folder] Creating a folder
    [create-smart-folder] Creating a smart folder
    [create-project] Creating a project
    [project-settings] Project settings
    [change-smart-folder] Changing a smart folder
    [move-folder] Moving a folder
    [rename-folder] Renaming a folder
    [delete-folder] Deleting a folder
    [add-keyword] Adding a keyword
    [create-keyword] Creating a keyword
    [remove-keyword] Removing a keyword
    [rename-keyword] Renaming a keyword
    [move-keyword] Moving a keyword
    [merge-keywords] Merging keywords
    [delete-keyword] Deleting a keyword
    [custom-field] Custom field
    [metadata-template] Metadata template
    [remove-from-library] Removing from the library
    [resolve-similar] Deciding about similar photos
    [rating] Rating
    [label] Label
    [flag] Flag
    [title] Title
    [caption] Caption
    [creator] Creator
    [copyright] Copyright
    [location] Location
    [creator-and-copyright] Creator and copyright
    [capture-time] Capture time
    [capture-time-offset] Capture time offset
    [import] Import
   *[reset-capture-time] Reset capture time
}
library-nothing-to-undo = { $travel ->
    [undo] Nothing to undo
   *[redo] Nothing to redo
}
library-status-nothing-to-travel = { $travel ->
    [undo] Nothing to undo in the library
   *[redo] Nothing to redo in the library
}
library-status-travel = { $verb ->
    [undo] Undone
   *[redo] Redone
}: { $step ->
    [add-to-folder] Adding to a folder
    [remove-from-folder] Removing from a folder
    [create-folder] Creating a folder
    [create-smart-folder] Creating a smart folder
    [create-project] Creating a project
    [project-settings] Project settings
    [change-smart-folder] Changing a smart folder
    [move-folder] Moving a folder
    [rename-folder] Renaming a folder
    [delete-folder] Deleting a folder
    [add-keyword] Adding a keyword
    [create-keyword] Creating a keyword
    [remove-keyword] Removing a keyword
    [rename-keyword] Renaming a keyword
    [move-keyword] Moving a keyword
    [merge-keywords] Merging keywords
    [delete-keyword] Deleting a keyword
    [custom-field] Custom field
    [metadata-template] Metadata template
    [remove-from-library] Removing from the library
    [resolve-similar] Deciding about similar photos
    [rating] Rating
    [label] Label
    [flag] Flag
    [title] Title
    [caption] Caption
    [creator] Creator
    [copyright] Copyright
    [location] Location
    [creator-and-copyright] Creator and copyright
    [capture-time] Capture time
    [capture-time-offset] Capture time offset
    [import] Import
   *[reset-capture-time] Reset capture time
}{ $count-kind ->
    [nodes] { "" }
    [nothing] { ", " }nothing left to change
   *[count] { ", " }{ $count ->
        [one] { $count } photo
       *[other] { $count } photos
    }
}

# Library removal and trash. Paths and reasons are raw values. { $note-kind } is
# "zero", "told", or "told-and-deleted".
library-undo-import-question = Undo the import of { $count ->
    [one] { $count } photo
   *[other] { $count } photos
}?
library-undo-import-text = They are removed from the library, with everything that you changed since the import. Their files stay on disk, and photos that the library had before stay as they are. Redo brings everything back, until you change something else in the library or close Lumenark.{ $note-kind ->
    [zero] { "" }
    [told] { " " }Others with a shared project are told, and their files stay as well.
   *[told-and-deleted] { " " }Others with the shared project are told, and the files that they received go to their trash.
}
library-undo-import-confirm = Undo import
library-undo-import-decline = Keep the photos
library-remove-question = Remove { $count ->
    [one] { $count } photo
   *[other] { $count } photos
} from the library?
library-remove-text = Their edits, ratings, and keywords are deleted. You can undo this until you close Lumenark. The files stay on disk. To hide photos only here, remove them from the folder instead.{ $note-kind ->
    [zero] { "" }
    [told] { " " }Others with a shared project are told, and their files stay as well.
   *[told-and-deleted] { " " }Others with the shared project are told, and the files that they received go to their trash.
}
library-remove-confirm = Remove from the library
library-status-removed-from-library = Removed { $count ->
    [one] { $count } photo
   *[other] { $count } photos
} from the library
library-error-save-edits = Failed to save the edits: { $technical-details }
library-trash-question = Move { $count ->
    [one] { $count } photo
   *[other] { $count } photos
} to the trash?
library-trash-text = The original photos, existing XMP sidecars (both naming conventions), and RAW+JPEG companions with their sidecars will be moved to the OS trash/recycle bin, not permanently erased. After all files of a photo move successfully, its catalog entries, edits, ratings, and keywords are removed. Shared originals with unselected virtual copies are skipped. If imports, watched folders, exports, sidecar writing, or photo loads are active, Lumenark asks you to wait and retry. Lumenark cannot undo this action and clears library undo/redo history. If a file fails, earlier files may already be in the trash; the report lists them. Recover through the OS and reimport{ $note-kind ->
    [zero] { "" }
    [told] { " " }Others with a shared project are told, and their files stay as well.
   *[told-and-deleted] { " " }Others with the shared project are told, and the files that they received go to their trash.
}
action-move-to-trash = Move to trash
library-trash-warning = ⚠ Files leave their current folders. This is separate from catalog-only removal
library-error-trash-save-edits = Files were not moved because saving the edits failed: { $technical-details }
library-error-files-not-moved-busy = Files were not moved: Wait for imports, watched folders, exports, sidecar writing, and photo loads to finish, then try again
library-status-trash = { $removed-kind ->
    [zero] No photos removed from the library
   *[nonzero] Moved { $removed ->
        [one] { $removed } photo
       *[other] { $removed } photos
    } to the trash
}{ $failed-kind ->
    [zero] { " (" }{ $files } files{ ")" }
   *[nonzero] { "; " }{ $failed ->
        [one] { $failed } photo
       *[other] { $failed } photos
    } failed
}{ $details-kind ->
    [zero] { "" }
   *[nonzero] { ": " }{ $problem-kind ->
        [refresh-failed] Files were moved, but refreshing the library failed: { $technical-details }
        [recheck-photo-failed] Could not recheck the photo before processing: { $technical-details }
        [changed-before-processing] The catalog or files changed before processing. Its entries were kept; retry the trash action
        [catalog-changed-during-move] The catalog changed while files were being moved. Its entries were kept; no further files were moved
        [recheck-catalog-failed] Could not recheck the catalog while files were being moved: { $technical-details }. Its entries were kept; no further files were moved
        [move-failed] Could not move { $problem-path } to the trash: { $technical-details }
        [catalog-changed-retry] The catalog changed while files were being moved. Its entries were kept; retry the trash action
        [catalog-remove-failed] Files were moved to the trash, but removing the catalog entries failed: { $technical-details }
        [same-file-as-companion] The original and its companion are the same file
        [compare-companion-failed] Could not compare the original and its companion: { $technical-details }
        [inspect-sidecars-failed] Could not inspect sidecars for { $problem-path }: { $technical-details }
        [sidecar-cataloged-as-photo] Sidecar { $problem-path } is also cataloged as photo { $problem-other }
        [check-sidecar-cataloged-failed] Could not check whether sidecar { $problem-path } is cataloged: { $technical-details }
        [check-sidecar-ownership-failed] Could not check sidecar ownership for { $problem-path }: { $technical-details }
        [sidecar-shared] Sidecar { $problem-path } is also used by { $problem-other }; select every photo that shares it
        [file-shared] { $problem-path } is also used by { $problem-other } (catalog ID { $problem-catalog-id }). Select every virtual copy and reference before moving it to trash
        [not-regular-file] { $problem-path } is not a regular file
        [file-missing] { $problem-path } is missing
        [file-inaccessible] { $problem-path } cannot be accessed: { $technical-details }
        [check-shared-failed] Could not check whether { $problem-path } is shared: { $technical-details }
        [duplicate-path-in-plan] { $problem-path } has more than one path in the delete plan; no file was moved for the affected units
        [same-file-check-failed] Could not check whether { $problem-path } and { $problem-other } are the same file: { $technical-details }; no file was moved for the affected units
       *[raw] { $technical-details }
    }
}
library-trash-report-title = ⚠ Trash action needs attention
library-trash-report-text = Failed photos remain in the library. Already-moved files are in the OS trash and cannot be rolled back by Lumenark
library-trash-failure = { $path }{ "\u000A" }Technical details: { $problem-kind ->
    [refresh-failed] Files were moved, but refreshing the library failed: { $technical-details }
    [recheck-photo-failed] Could not recheck the photo before processing: { $technical-details }
    [changed-before-processing] The catalog or files changed before processing. Its entries were kept; retry the trash action
    [catalog-changed-during-move] The catalog changed while files were being moved. Its entries were kept; no further files were moved
    [recheck-catalog-failed] Could not recheck the catalog while files were being moved: { $technical-details }. Its entries were kept; no further files were moved
    [move-failed] Could not move { $problem-path } to the trash: { $technical-details }
    [catalog-changed-retry] The catalog changed while files were being moved. Its entries were kept; retry the trash action
    [catalog-remove-failed] Files were moved to the trash, but removing the catalog entries failed: { $technical-details }
    [same-file-as-companion] The original and its companion are the same file
    [compare-companion-failed] Could not compare the original and its companion: { $technical-details }
    [inspect-sidecars-failed] Could not inspect sidecars for { $problem-path }: { $technical-details }
    [sidecar-cataloged-as-photo] Sidecar { $problem-path } is also cataloged as photo { $problem-other }
    [check-sidecar-cataloged-failed] Could not check whether sidecar { $problem-path } is cataloged: { $technical-details }
    [check-sidecar-ownership-failed] Could not check sidecar ownership for { $problem-path }: { $technical-details }
    [sidecar-shared] Sidecar { $problem-path } is also used by { $problem-other }; select every photo that shares it
    [file-shared] { $problem-path } is also used by { $problem-other } (catalog ID { $problem-catalog-id }). Select every virtual copy and reference before moving it to trash
    [not-regular-file] { $problem-path } is not a regular file
    [file-missing] { $problem-path } is missing
    [file-inaccessible] { $problem-path } cannot be accessed: { $technical-details }
    [check-shared-failed] Could not check whether { $problem-path } is shared: { $technical-details }
    [duplicate-path-in-plan] { $problem-path } has more than one path in the delete plan; no file was moved for the affected units
    [same-file-check-failed] Could not check whether { $problem-path } and { $problem-other } are the same file: { $technical-details }; no file was moved for the affected units
   *[raw] { $technical-details }
}{ $moved-kind ->
    [zero] { "" }
   *[nonzero] { "\u000A" }Already moved to trash:{ $moved }
}
library-trash-see-report = See the report
# problem-kind is a stable TrashProblem key; problem-path, problem-other, and
# problem-catalog-id are raw payloads; technical-details is the raw OS or
# service diagnostic. The "Technical details: " prefix matches the previous
# TechnicalDetails wrapper used at the refresh-error display site.
trash-problem-text = Technical details: { $problem-kind ->
    [refresh-failed] Files were moved, but refreshing the library failed: { $technical-details }
    [recheck-photo-failed] Could not recheck the photo before processing: { $technical-details }
    [changed-before-processing] The catalog or files changed before processing. Its entries were kept; retry the trash action
    [catalog-changed-during-move] The catalog changed while files were being moved. Its entries were kept; no further files were moved
    [recheck-catalog-failed] Could not recheck the catalog while files were being moved: { $technical-details }. Its entries were kept; no further files were moved
    [move-failed] Could not move { $problem-path } to the trash: { $technical-details }
    [catalog-changed-retry] The catalog changed while files were being moved. Its entries were kept; retry the trash action
    [catalog-remove-failed] Files were moved to the trash, but removing the catalog entries failed: { $technical-details }
    [same-file-as-companion] The original and its companion are the same file
    [compare-companion-failed] Could not compare the original and its companion: { $technical-details }
    [inspect-sidecars-failed] Could not inspect sidecars for { $problem-path }: { $technical-details }
    [sidecar-cataloged-as-photo] Sidecar { $problem-path } is also cataloged as photo { $problem-other }
    [check-sidecar-cataloged-failed] Could not check whether sidecar { $problem-path } is cataloged: { $technical-details }
    [check-sidecar-ownership-failed] Could not check sidecar ownership for { $problem-path }: { $technical-details }
    [sidecar-shared] Sidecar { $problem-path } is also used by { $problem-other }; select every photo that shares it
    [file-shared] { $problem-path } is also used by { $problem-other } (catalog ID { $problem-catalog-id }). Select every virtual copy and reference before moving it to trash
    [not-regular-file] { $problem-path } is not a regular file
    [file-missing] { $problem-path } is missing
    [file-inaccessible] { $problem-path } cannot be accessed: { $technical-details }
    [check-shared-failed] Could not check whether { $problem-path } is shared: { $technical-details }
    [duplicate-path-in-plan] { $problem-path } has more than one path in the delete plan; no file was moved for the affected units
    [same-file-check-failed] Could not check whether { $problem-path } and { $problem-other } are the same file: { $technical-details }; no file was moved for the affected units
   *[raw] { $technical-details }
}

# Library sidecar writing and re-import. Paths, property names, values, and
# reasons are raw. The *-kind arguments are "zero" or "nonzero".
library-save-sidecars = Save edits and metadata to sidecar
library-save-sidecars-hint = Creates or updates an XMP file next to each photo. Other applications can read ratings, keywords, titles, and more from it. Edits are included, but only Lumenark understands them
library-reimport-sidecars = Re-import metadata from sidecar…
library-error-find-sidecar-changes = Failed to find changes for sidecars: { $technical-details }
library-error-write-sidecars = Failed to write sidecars: { $technical-details }
library-status-sidecars-not-written = { $count ->
    [one] { $count } sidecar not written, see the settings
   *[other] { $count } sidecars not written, see the settings
}{ $details-kind ->
    [zero] { "" }
   *[nonzero] { ": " }{ $technical-details }
}
library-status-sidecars-unread = { $count ->
    [one] { $count } sidecar with other metadata not overwritten, see the settings
   *[other] { $count } sidecars with other metadata not overwritten, see the settings
}
library-error-sidecars-save-edits = Sidecars not saved, because saving the edits failed: { $technical-details }
library-status-saving-sidecars = Saving sidecars…
library-error-save-sidecars = Failed to save sidecars: { $technical-details }
library-status-sidecars-saved = Sidecars: { $saved } saved{ $empty-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $empty } without anything to save
}{ $copies-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $copies } not saved, because virtual copies have no sidecar
}{ $unread-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $unread } with other metadata not overwritten
}{ $failed-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $failed } failed
}{ $details-kind ->
    [zero] { "" }
   *[nonzero] { ": " }{ $technical-details }
}
library-overwrite-question = Overwrite the sidecars of { $count ->
    [one] { $count } photo
   *[other] { $count } photos
}?
library-overwrite-text = These files contain ratings, keywords, titles, or edits that are not in the library. Those standard values can be lost if you overwrite the files. To keep them, cancel and re-import the metadata first. Edits of other applications stay in the files. Unknown or newer comments still block overwriting; re-import them explicitly so the threads can be merged.
action-overwrite = Overwrite
library-error-overwrite-sidecars = Failed to overwrite the sidecars: { $technical-details }
library-overwrite-sidecars-question = Overwrite the sidecars?
library-overwrite-sidecars-text = Ratings, keywords, titles, and other standard values that exist only in these files can be lost. Edits of other applications stay in the files. Unknown or newer comments still block overwriting and require an explicit re-import so the threads can be merged.
library-reimport-question = Re-import metadata from sidecars?
library-reimport-text = Standard metadata in the library, such as ratings and keywords, is replaced with those in the XMP sidecars. This cannot be undone. Edits are replaced only if Lumenark wrote them, and stay in the history. Comments are merged by stable ID and revision instead of replaced; unreadable comment envelopes are reported and are not partially imported.
action-reimport = Re-import
library-reimport-preview-question = Re-import { $count ->
    [one] { $count } photo
   *[other] { $count } photos
}?
library-reimport-preview-text = Standard and custom metadata are replaced by this re-import. Comments are merged by stable ID and revision, so entries unique to either side survive; an unreadable envelope is reported without partially importing its entries. Review the foreign develop mappings and all compatibility issues. Confirmed foreign mappings change only their corresponding global controls; unrelated develop edits and foreign XMP are preserved.
library-error-preview-reimport = Failed to preview re-import: { $technical-details }
library-error-reimport = Failed to re-import metadata: { $technical-details }
library-status-reimport = Metadata: { $replaced } re-imported{ $without-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $without } without a sidecar
}{ $orphaned-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $orphaned } without edits, which belong to a removed copy
}{ $developed-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $developed } foreign develop mappings
}{ $comments-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $comments } with comments not imported
}{ $failed-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $failed } failed
}{ $details-kind ->
    [zero] { "" }
   *[nonzero] { ": " }{ $technical-details }
}
library-sidecar-native-graph = The native Lumenark graph takes precedence over foreign settings.
library-sidecar-custom-metadata = Custom metadata
library-sidecar-custom-metadata-issue = { $field }: { $kind ->
    [invalid-envelope] Invalid custom-metadata envelope
    [unsupported-version] Unsupported custom-metadata version
    [invalid-definition] Invalid custom-field definition
    [unsupported-definition] Unsupported custom-field definition
    [definition-conflict] Conflicting custom-field definition
    [duplicate-field] Duplicate custom field
   *[invalid-value] Invalid custom-field value
}
library-sidecar-comments-not-imported = Comments not imported: { $reason }
library-sidecar-assumed-process = assumed Process 2012
library-sidecar-unknown-process = unknown
library-sidecar-mapping-summary = { $source } — mapping v{ $mapping-version }, process { $process }. Parameter mappings are not a pixel-identity guarantee.
library-sidecar-not-read = Sidecars not read
library-sidecar-settings-text = Write XMP sidecars next to the photos
library-sidecar-settings-hint = Other applications can read ratings, keywords, titles, and more from them. Edits are included, but only Lumenark understands them. This also creates files for photos that are in the library already.
library-sidecar-naming = Names of new files
library-sidecar-naming-with-extension = photo.cr3.xmp (darktable, digiKam)
library-sidecar-naming-without-extension = photo.xmp (Lightroom, Capture One)
library-sidecar-writing = Writing sidecars…
library-sidecar-missing-photos = { $count ->
    [one] { $count } photo not found. Connect their drive to write the sidecars.
   *[other] { $count } photos not found. Connect their drive to write the sidecars.
}
library-sidecar-not-written = Not written
library-sidecar-unread-title = Contain metadata that is not in the library
library-sidecar-unread-hint = To keep it, select the photos in the library and re-import their metadata.
action-try-again = Try again
library-sidecar-overwrite = Overwrite…

# Library gallery feedback. Author and gallery names are user content.
library-feedback-new = New feedback from galleries: { $count ->
    [one] { $count } photo
   *[other] { $count } photos
}
library-error-feedback-ask = Failed to ask for the feedback of galleries: { $technical-details }
library-error-feedback-store = Failed to store a change: { $technical-details }
library-status-feedback-hidden = Visitors do not see it any more
library-status-feedback-shown = Visitors see it again
library-error-feedback-change-visible = Failed to change what visitors see: { $technical-details }
library-error-feedback-change-visible-not-found = Failed to change what visitors see: The Hub could not do this: The Hub does not know it
library-status-feedback-one-new = One new comment or rating in your galleries
library-status-feedback-new = { $count } new comments or ratings in your galleries
library-error-feedback-store-gallery = Failed to store the feedback of a gallery: { $technical-details }
library-error-feedback-read = Failed to read the feedback of galleries: { $technical-details }
library-error-feedback-store-seen = Failed to store what you have seen: { $technical-details }
library-status-feedback-busy = Lumenark is asking the Hub. Try again in a moment
library-status-feedback-connect-hub = Connect to the Hub first, in Settings on the page Collaboration
library-feedback-from-galleries = From galleries
library-feedback-average = ★ { $average } from { $count } visitors
action-use = Use
library-feedback-use-hint = Give the photo the same yourself
library-feedback-used-hint = The photo has the same from you
library-feedback-visitor = Visitor
library-feedback-author-hint = “{ $author }”, a visitor of the gallery “{ $gallery }”, { $time }
library-feedback-new-badge = New
library-feedback-gallery = Gallery “{ $gallery }”
library-feedback-hidden = Hidden
action-show-again = Show again
library-feedback-show-again-hint = All visitors of the gallery see it again
action-hide = Hide
library-feedback-hide-hint = No visitor of the gallery sees it any more

# Library shared projects. Project, member, and author names are user content;
# { $problem } and { $reason } are raw service diagnostics. { $rights } is a
# stable app-side key; the *-kind arguments are stable app-side keys.
library-status-shared-no-access = You have no access to “{ $name }” any more. It stays on this computer until you delete it
library-status-received-changes = Received changes of { $count ->
    [one] { $count } photo
   *[other] { $count } photos
} in “{ $name }”
library-status-removed-for-everyone = Somebody removed { $count ->
    [one] { $count } photo
   *[other] { $count } photos
} for everyone. The files are in the trash
library-error-read-shared-projects = Failed to read the shared projects: { $technical-details }
library-error-shared-not-synced = Shared projects are not synced: { $technical-details }
library-shared-removed-by = { $by } removed this photo from the shared project
library-shared-removed-note = It is still on this computer. What you do with it is not sent to others.
library-shared-removed-hint = Its shared edits, ratings, and descriptions were reset
library-shared-bring-back = Bring back edits
library-shared-remove-here = Remove here as well…
library-shared-newer-edits = Somebody edited this photo with a newer version of Lumenark. Update Lumenark to see it. Until then, your edits stay on this computer.
library-error-bring-edits-back = Failed to bring the edits back: { $technical-details }
library-status-edits-back = The edits are back. You can undo them in the history
library-shared-limits-view = You can only view this photo of a shared project. To edit it, create a virtual copy, which others do not see, or ask the owner of the project for the permission.
library-shared-limits-comment = You can comment on this photo of a shared project, and rate it. To edit it, create a virtual copy, which others do not see, or ask the owner of the project for the permission.
library-note-for-others-delete =  Others with the shared project are told, and the files that they received go to their trash.
library-note-for-others-keep =  Others with a shared project are told, and their files stay as well.
library-error-retry-sync = Failed to try again: { $technical-details }
library-sign-synced = Shared, synced
library-sign-busy = Shared, syncing
library-sign-off = Shared, offline
library-sign-attention = Shared, needs attention
library-sign-ended = You have no access to this project any more. It stays on this computer until you delete it
library-sign-conflict-one = You and somebody else changed the same value. Click to decide
library-sign-conflicts = You and others changed the same { $count } values. Click to decide
library-sign-refused = { $count ->
    [one] The Hub did not accept one change
   *[other] The Hub did not accept { $count } changes
}
library-sign-too-new = Somebody edited photos with a newer version of Lumenark. Update it to see them
library-sign-hub-off = The Lumenark Hub is off, or this project is on another one{ $waiting-kind ->
    [zero] { "" }
    [one] { ". One photo or folder waits for being sent" }
   *[many] { ". " }{ $waiting } photos or folders wait for being sent
}
library-sign-problem = { $problem }{ $waiting-kind ->
    [zero] { "" }
    [one] { ". One photo or folder waits for being sent" }
   *[many] { ". " }{ $waiting } photos or folders wait for being sent
}
library-sign-trash-problem = Somebody removed photos for everyone, but { $problem-kind ->
    [refresh-failed] Files were moved, but refreshing the library failed: { $technical-details }
    [recheck-photo-failed] Could not recheck the photo before processing: { $technical-details }
    [changed-before-processing] The catalog or files changed before processing. Its entries were kept; retry the trash action
    [catalog-changed-during-move] The catalog changed while files were being moved. Its entries were kept; no further files were moved
    [recheck-catalog-failed] Could not recheck the catalog while files were being moved: { $technical-details }. Its entries were kept; no further files were moved
    [move-failed] Could not move { $problem-path } to the trash: { $technical-details }
    [catalog-changed-retry] The catalog changed while files were being moved. Its entries were kept; retry the trash action
    [catalog-remove-failed] Files were moved to the trash, but removing the catalog entries failed: { $technical-details }
    [same-file-as-companion] The original and its companion are the same file
    [compare-companion-failed] Could not compare the original and its companion: { $technical-details }
    [inspect-sidecars-failed] Could not inspect sidecars for { $problem-path }: { $technical-details }
    [sidecar-cataloged-as-photo] Sidecar { $problem-path } is also cataloged as photo { $problem-other }
    [check-sidecar-cataloged-failed] Could not check whether sidecar { $problem-path } is cataloged: { $technical-details }
    [check-sidecar-ownership-failed] Could not check sidecar ownership for { $problem-path }: { $technical-details }
    [sidecar-shared] Sidecar { $problem-path } is also used by { $problem-other }; select every photo that shares it
    [file-shared] { $problem-path } is also used by { $problem-other } (catalog ID { $problem-catalog-id }). Select every virtual copy and reference before moving it to trash
    [not-regular-file] { $problem-path } is not a regular file
    [file-missing] { $problem-path } is missing
    [file-inaccessible] { $problem-path } cannot be accessed: { $technical-details }
    [check-shared-failed] Could not check whether { $problem-path } is shared: { $technical-details }
    [duplicate-path-in-plan] { $problem-path } has more than one path in the delete plan; no file was moved for the affected units
    [same-file-check-failed] Could not check whether { $problem-path } and { $problem-other } are the same file: { $technical-details }; no file was moved for the affected units
   *[raw] { $technical-details }
}
library-sign-waiting-files = Shared. Waiting for the files of { $count ->
    [one] { $count } photo
   *[other] { $count } photos
} from another computer
library-sign-synced-time = Shared. Everything is synced{ $time-kind ->
    [zero] { "" }
   *[nonzero] { ", last at " }{ $time }
}
library-sign-syncing = Shared. Syncing{ $waiting-kind ->
    [zero] { "" }
    [one] { ". One photo or folder waits for being sent" }
   *[many] { ". " }{ $waiting } photos or folders wait for being sent
}

# Library awaited-photo previews.
library-awaited-video-short = Not on this computer
library-awaited-video-long = This video is on another computer. Only previews of photos are shared in this project
library-awaited-no-file-short = File not here yet
library-awaited-no-file-long = The file is on another computer. It arrives when Lumenark is open there
library-awaited-outdated-short = Waiting for a new preview
library-awaited-outdated-long = Somebody edited this photo after the preview was made. A new one arrives when Lumenark is open on a computer with the original
library-awaited-preview-short = Preview
library-awaited-preview-original-long = The original is on its way. You can edit the photo when it is here
library-awaited-preview-only-long = Only previews are shared in this project. You can rate and describe the photo, but not edit it

# Library shared-projects window. { $rights } and { $field } are stable
# app-side keys.
library-rights-name = { $rights ->
    [owner] Yours
    [edit] You can edit
    [comment-and-rate] You can comment and rate
   *[view] You can view
}
library-connect-hub = Connect to the Hub first, in Settings on the page Collaboration
library-connect-hub-page = Connect to the Hub first, in Settings on the page Collaboration.
library-shared-projects-title = Shared projects
library-shared-on-this-computer = On this computer
library-shared-none-can-share = None. To share a project, choose “Share…” in its menu.
library-shared-none-cannot-share = None. To take part in a project, enter the code of an invitation.
library-waiting-for-hub = Waiting for the Hub…
library-shared-too-large = { $count ->
    [one] { $count } photo
   *[other] { $count } photos
} cannot be sent, because the Hub does not take files of this size
library-shared-show-photos = Show photos
library-shared-decide = Decide…
library-shared-delete-received = Delete received files…
library-shared-keep-normal = Keep as a normal project…
library-shared-keep-only-here = Keep only here
library-shared-keep-only-here-hint = Do not send the changes that the Hub did not accept. Others do not see them
library-shared-only-in-hub = Only in the Hub
library-shared-none-other = None. Projects that you share or join on another computer appear here.
library-shared-add-to-computer = Add to this computer
library-shared-join-with-code = Join with a code
library-shared-code-hint = Code of an invitation
library-shared-join = Join
library-share-question = Share “{ $name }”?
library-share-question-text = { $count ->
    [one] { $count } photo
   *[other] { $count } photos
} with their edits, ratings, keywords, descriptions, locations, and comments are sent to { $server }, and later changes as well. Whoever runs this Hub can see them.
library-share-send-originals = Send original files
library-share-originals-hint = Others can edit the photos, and see all edits right away.
library-share-previews-hint = Others only get smaller pictures, which they can rate and describe.
library-share-files-hint = Files are sent while Lumenark is open on this computer.
action-share = Share
library-stop-sharing-question = Stop sharing?
library-stop-sharing-text = It becomes a normal project on this computer, with all photos and edits. Changes that were not sent yet stay here only.{ $without-kind ->
    [zero] { "" }
   *[nonzero] { "\u000A\u000A" }The originals of { $without ->
        [one] { $without } photo
       *[other] { $without } photos
    } are not on this computer. They will not arrive any more, and there is no preview of them after this.
}
library-stop-sharing-accept = Stop sharing
library-stop-for-everybody = For everybody
library-stop-for-everybody-hint = Others keep what they have, but get no more changes.
library-leave-question = Leave the project?
library-leave-text = You get no more changes, on none of your computers. The owner can invite you again. Your changes that were not sent yet stay here only.
action-leave = Leave
library-leave-delete-received = Delete what I received
library-leave-delete-hint = The files of others go to the trash, and their photos and your edits of them are removed from the library. You cannot undo that in Lumenark. Photos that you added stay.
library-leave-keep-hint = It becomes a normal project on this computer, with all photos and edits.
library-delete-received-question = Delete received files?
library-delete-received-text = The files of { $count ->
    [one] { $count } photo
   *[other] { $count } photos
} from others go to the trash. The photos and your edits of them are removed from the library. You cannot undo that in Lumenark. Photos that you added stay.
library-keep-normal-question = Keep it as a normal project?
library-keep-normal-text = All photos and edits stay. It is not connected with the shared project any more.
action-keep = Keep
library-status-project-shared = “{ $name }” is shared
library-error-share-project = Failed to share the project: { $technical-details }
library-status-project-not-shared = The project is not shared any more on this computer
library-error-stop-sharing = Failed to stop sharing: { $technical-details }
library-status-project-already-here = This project is on this computer already
library-status-receiving-project = Receiving “{ $name }”
library-error-add-project = Failed to add the project: { $technical-details }
library-error-leave-project = Failed to leave the project: { $technical-details }
library-status-moving-received-files = Moving received files to the trash…
library-error-delete-received-files = Failed to delete the received files: { $technical-details }
library-error-received-not-deleted = { $count ->
    [one] { $count } photo
   *[other] { $count } photos
} could not be deleted and stay in the library: { $problem-kind ->
    [refresh-failed] Files were moved, but refreshing the library failed: { $technical-details }
    [recheck-photo-failed] Could not recheck the photo before processing: { $technical-details }
    [changed-before-processing] The catalog or files changed before processing. Its entries were kept; retry the trash action
    [catalog-changed-during-move] The catalog changed while files were being moved. Its entries were kept; no further files were moved
    [recheck-catalog-failed] Could not recheck the catalog while files were being moved: { $technical-details }. Its entries were kept; no further files were moved
    [move-failed] Could not move { $problem-path } to the trash: { $technical-details }
    [catalog-changed-retry] The catalog changed while files were being moved. Its entries were kept; retry the trash action
    [catalog-remove-failed] Files were moved to the trash, but removing the catalog entries failed: { $technical-details }
    [same-file-as-companion] The original and its companion are the same file
    [compare-companion-failed] Could not compare the original and its companion: { $technical-details }
    [inspect-sidecars-failed] Could not inspect sidecars for { $problem-path }: { $technical-details }
    [sidecar-cataloged-as-photo] Sidecar { $problem-path } is also cataloged as photo { $problem-other }
    [check-sidecar-cataloged-failed] Could not check whether sidecar { $problem-path } is cataloged: { $technical-details }
    [check-sidecar-ownership-failed] Could not check sidecar ownership for { $problem-path }: { $technical-details }
    [sidecar-shared] Sidecar { $problem-path } is also used by { $problem-other }; select every photo that shares it
    [file-shared] { $problem-path } is also used by { $problem-other } (catalog ID { $problem-catalog-id }). Select every virtual copy and reference before moving it to trash
    [not-regular-file] { $problem-path } is not a regular file
    [file-missing] { $problem-path } is missing
    [file-inaccessible] { $problem-path } cannot be accessed: { $technical-details }
    [check-shared-failed] Could not check whether { $problem-path } is shared: { $technical-details }
    [duplicate-path-in-plan] { $problem-path } has more than one path in the delete plan; no file was moved for the affected units
    [same-file-check-failed] Could not check whether { $problem-path } and { $problem-other } are the same file: { $technical-details }; no file was moved for the affected units
   *[raw] { $technical-details }
}
library-status-removed-others = Removed { $count ->
    [one] { $count } photo
   *[other] { $count } photos
} of others from this computer
library-status-changes-stay-here = These changes stay on this computer only
library-error-keep-changes = Failed to keep the changes: { $technical-details }
library-error-store-project-settings = Failed to store the settings of the project: { $technical-details }
library-member-rights = { $rights ->
    [view] View
    [comment-and-rate] Comment and rate
    [edit] Edit
   *[owner] Owner
}
library-member-rights-hint = { $rights ->
    [view] They see the photos with all edits, and get the files.
    [comment-and-rate] They can also write comments, give stars, and set color labels.
   *[edit] They can change everything, and also add and remove photos.
}
library-members-owner-only = Only the owner of the project can invite and remove people.
library-members-delete-files = Delete files for everyone
library-members-delete-files-hint = If somebody removes a photo from the project, the file that others received goes to their trash. Files that they added themselves always stay, and so do photos with changes that were not sent yet. Without this, received files are never deleted.
library-members-header = Members
action-refresh = Refresh
library-members-nobody = Nobody else has access.
library-members-since = since { $date }
library-members-remove = Remove…
library-members-invite = Invite somebody
library-members-no-permissions = This version of the Hub has no permissions, so everybody you invite can change everything. Update the Hub to choose what they may do.
library-members-they-can = They can
library-members-create-code = Create a code
library-members-invitation-text = For one person, with the permission “{ $rights }”. It works for { $minutes } more minutes.
library-members-invitation-hint = They also need the address of the Hub. They enter both in Settings, on the page Collaboration, or only the code in “Shared projects” if they use this Hub already.
library-members-title = People in “{ $name }”
library-members-remove-question = Remove { $name } from the project?
library-members-remove-text = They get no more changes, on none of their computers. The files and edits that they already received stay with them, and nobody can take those back.
library-conflict-field = { $field ->
    [edits] Edits
    [rating] Rating
    [color] Color label
    [flag] Flag
    [title] Title
    [caption] Caption
    [creator] Creator
    [copyright] Copyright
    [location] Location
    [capture-time] Capture time
    [custom] Custom field
    [name] Name
   *[value] Value
}
library-conflict-value-none = None
library-conflict-value-rating = { $value } of 5 stars
library-conflict-value-rejected = Rejected
library-conflict-value-picked = Picked
library-conflict-value-removed = Removed
library-conflicts-title = Changed by you and others
library-conflicts-text = You and somebody else changed these values at the same time. Your photos keep your values until you decide, and others keep theirs.
library-conflicts-keep-mine = Keep all of mine…
library-conflicts-use-theirs = Use all of theirs…
library-conflicts-field-of = { $field } of { $name }
library-conflicts-you = You
library-conflicts-keep-mine-button = Keep mine
library-conflicts-use-theirs-button = Use theirs
library-conflicts-use-all-question = Use { $count } values of others?
library-conflicts-keep-all-question = Keep { $count } of your values?
library-conflicts-use-all-text = Yours are replaced. Your edits stay in the history of the photos, but your ratings, labels, and descriptions cannot be brought back.
library-conflicts-keep-all-text = They replace those of others on all computers. Edits stay in the history of the photos.
library-conflicts-use-for-all = Use for all
library-error-read-conflicts = Failed to read what you have to decide: { $technical-details }
library-error-store-decision = Failed to store your decision: { $technical-details }

# Import progress, reports, views, and history merged from the parent branch.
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

# $problem is the complete import-summary.
import-summary-with-card = { $problem-kind ->
    [none] { "" }
   *[present] { $problem }.{ " " }
}{ $card ->
    [ejected] You can remove the memory card now
   *[not-ejected] The memory card was not ejected
}

import-report-title = Import report

import-report-not-imported = Not imported

import-report-not-removed = Imported, but still on the camera or card

import-report-not-ejected = Not ejected. Close programs that use the card, also windows of your file browser that show it. Then eject it in your file browser before you remove it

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

status-importing-photos = Importing photos…

status-import-stopping = Stopping…

import-action-stop = Stop import
import-stop-question = Stop this import?
import-stop-text = { $done } of { $total } files are done. Photos that are imported already stay in the library, and you can continue with the others later. The import goes on until you decide.
import-stop-decline = Keep importing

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

import-dropped-files = { $count ->
    [one] 1 dropped file
   *[other] { $count } dropped files
}

import-drop-mixed = Drop either files or a single folder to import them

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

import-filter-shown = { $shown } of { $all } shown, { $selected } selected

import-comparing-library = Comparing with the library: { $checked } of { $all }

import-looking-similar = Looking for similar photos: { $count } left

import-library-not-compared = { $count ->
    [one] { $count } photo
   *[other] { $count } photos
} of the library not compared yet

import-unsupported-count = In other formats: { $count }

import-exports-left-out = Folders with exports, not shown: { $count }

import-exports-left-out-hint = Exports of projects are not photos to import. Choose such a folder itself to import them.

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

import-find-similar-hint = Shows new photos that look similar as one stack, and marks those that look like photos of the library. This reads each photo, so it takes longer. Similar photos are imported unless you decide otherwise

import-similar-library-hint = Similar photos are only found if the library was compared before. Use “Find similar photos…” in the Library for that

import-leave-files = Leave them where they are

import-camera-copy-disabled-hint = Photos on a camera or memory card must be copied, because it will not always be connected

import-copy-to-folder = Copy them to a folder

import-source-stays = The source stays as it is

import-move-to-folder = Move them to a folder

import-move-hint = Each photo is deleted from the source after checking its copy

import-destination-folder = Folder for the photos

import-by-date = Use subfolders for year, month, and day

import-eject-card = Eject the memory card after the import

import-eject-card-hint = You can then remove the card, and its reader stays ready for the next one. Cameras connected by USB have nothing to eject

import-back-to-library-hint = Back to the library (Esc)

import-folder-missing = This folder does not exist: { $path }

import-project-folder = In the folder on disk of the project

import-project-folder-hint = Suggested because the photos are for this project. Files that are in its folder already stay where they are. Another choice only counts this time.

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
    [keep] Keep
    [in-library] In library
    [same-shot] Same shot in library
    [similar-in-library] Similar in library
    [similar-new] Similar new photo
    [sharpest] Sharper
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

import-watching-without-exports = Watching { $folder }, without the exports of projects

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

# Tethered sessions. Session names, camera models, firmware versions, setting
# values of the camera, and raw diagnostics are values and remain verbatim.
# Select keys are stable app values, not English text. The storage keys match
# the stable capturetarget values of the camera contract.
import-tether-folder-hint = Folder for all sessions
import-tether-subfolders = { $subfolders ->
    [none] No subfolders
    [by-hour] A subfolder for each hour
   *[by-shot-number] A subfolder for every 100 shots
}
import-tether-missing-library = Install libgphoto2 first
import-tether-missing-session-name = Enter a name for the session first
import-tether-missing-folder = Choose where to save the photos first
import-tether-install-macos = Install it with Homebrew: brew install libgphoto2
import-tether-install-linux = Install the package libgphoto2 (Fedora) or libgphoto2-6 (Debian and Ubuntu)
import-tether-library-missing = Controlling cameras needs the free library libgphoto2, which was not found.
import-tether-error-library-missing = libgphoto2 is not installed: { $technical-details }
import-tether-error-in-use = Another program uses the camera. Close programs that show its photos
import-tether-error-disconnected = The connection to the camera was lost
import-tether-error-busy = The camera is busy
import-tether-error-not-supported = The camera does not support this
import-tether-check-again = Check again
import-tether-watch-works = “Watch a folder…” works without it.
import-tether-description = The photos of a session are saved in a folder of their own, and imported.
import-tether-session-label = Session
import-tether-session-name-hint = Name of the session
import-tether-save-folder-in = Save its folder in
import-tether-session-exists = This session exists already, and is continued.
import-tether-session-title = Tethered session
import-tether-start-session = Start session
import-tether-next-photos-title = Next photos
import-tether-next-photos-description = What the next photos of this session get when they are imported.
import-tether-use-for-next = Use for next photos
import-tether-setting-name = { $kind ->
    [shutter-speed] Shutter speed
    [aperture] Aperture
    [iso] ISO
    [exposure-compensation] Exposure compensation
    [white-balance] White balance
    [focus-mode] Focus mode
   *[storage] Save photos on
}
import-tether-setting-short-name = { $kind ->
    [iso] ISO
    [exposure-compensation] ±
    [white-balance] WB
    [focus-mode] Focus
   *[storage] Save on
}
import-tether-setting-fixed-hint = { $name }, chosen by the camera
import-tether-storage-choice = { $storage ->
    [internal-ram] This computer only
   *[memory-card] Also the memory card
}
import-tether-capturing = Capturing…
import-tether-capture = Capture
import-tether-take-photo = Take a photo
import-tether-firmware = Firmware { $version }
import-tether-firmware-unknown = Firmware not known
import-tether-live-view = Live view
import-tether-connecting = Connecting…
import-tether-disconnect = Disconnect
import-tether-session-ellipsis = Tethered session…
import-tether-button-hint = Control a camera that is connected by USB, and import its photos at once
import-tether-session-started = Started “{ $name }”
import-tether-camera-lost = { $model }: { $technical-details }
import-tether-saving = Saving the last photos…
import-tether-connect-hint = Connect a camera with a USB cable, and switch it on.
import-tether-connect-camera = Connect { $model }
import-tether-next-photos-hint = Choose the edits and keywords that the next photos get
import-tether-next-photos-ellipsis = Next photos…
import-tether-end-session = End session
import-tether-live-view-of = Live view of { $model }
import-tether-close-live-view = Close live view

# Stacks in the import view: new photos that look similar are shown as one photo
# until the user opens them. "Decided" groups have a choice for each photo.
import-stacks-toggle = Stack similar photos
import-stacks-toggle-hint = Show new photos that look similar as one. They are all imported unless you decide otherwise
import-groups-decided = { $groups ->
    [one] { $groups } group, { $decided } decided
   *[other] { $groups } groups, { $decided } decided
}
import-groups-review = Review groups…
import-groups-review-hint = Compare similar new photos side by side, and choose which ones to import
# Short labels on a small photo.
import-stack-identical = Identical files
import-stack-burst = Burst · { $seconds } s
import-stack-same-time = Same time
import-stack-similar = Similar
# The same for the title of an open stack.
import-stack-title-identical = { $count ->
    [one] { $count } identical file
   *[other] { $count } identical files
}
import-stack-title-burst = { $count ->
    [one] Burst · { $count } photo in { $seconds } s
   *[other] Burst · { $count } photos in { $seconds } s
}
import-stack-title-same-time = { $count ->
    [one] { $count } similar photo with the same time
   *[other] { $count } similar photos with the same time
}
import-stack-title-similar = { $count ->
    [one] { $count } similar photo
   *[other] { $count } similar photos
}
# How many photos of a stack are imported.
import-stack-imported = { $imported } of { $count }
import-stack-library = { $count } similar in library
import-stack-open-hint = Click to show all of them
import-stack-close-hint = Click to hide them again
import-stack-compare = Compare…
import-stack-compare-hint = Compare these photos side by side (space bar)
import-stack-keep-all = Keep all
import-stack-keep-all-hint = Import all of them, also identical files, and do not find them together again
import-stack-collapse = Collapse
import-stack-collapse-hint = Show them as one stack again (Esc)

import-open-large = Open large
import-open-large-hint = See this photo large (double-click)
import-open-large-tip = Double-click a photo to see it large
import-large-import = Import
import-large-import-text = Import this photo
import-large-skip-text = Do not import this photo
import-large-in-library-hint = The library uses this file already
import-large-copying = Copying from the camera to show it large…
import-large-video = Videos can be played after the import

# Comparing the photos of a group with the best one so far. The best photo is on
# the left, and the photo to decide about is on the right.
import-group-best = Best so far
import-group-number = Group { $number } of { $total }
import-group-counts = { $kept } kept · { $skipped } skipped · { $undecided } undecided
import-group-previous-hint = Previous group (up arrow key)
import-group-next-hint = Next group (down arrow key)
import-group-skip = Skip
import-group-skip-text = Do not import the photo on the right
import-group-skip-hint = The file stays where it is
import-group-keep = Keep
import-group-keep-text = Import both, and do not find them together again
import-group-keep-hint = Photos without a decision are imported as well, but the Library finds them again
import-group-better = Better
import-group-better-text = Compare the others with the photo on the right
import-group-better-hint = It becomes the best photo so far. You decide about the previous one later
import-group-undecided = Undecided
import-group-skip-rest = Skip the rest
import-group-skip-rest-hint = Import only the best photo of this group, and those that you kept
import-group-keep-rest = Keep the rest
import-group-keep-rest-hint = Keep all photos of this group that you did not decide about
import-group-undo = Undo
import-group-undo-hint = Take back the last decision (Ctrl+Z, or Cmd+Z on a Mac)
# A button with the key that does the same, like "Skip (X)".
import-group-with-key = { $action } ({ $key })
# The title of a photo that is clearly sharper than others of its group.
import-group-sharpest = { $title } · Sharper
import-sharpest-hint = Clearly sharper than other photos of this group. Check faces yourself, because a sharp background counts as well
# Faces in similar photos. These are only guesses, so the texts say "seem".
faces-sharper = Sharper faces
faces-sharper-hint = The faces are clearly sharper than in other photos of this group
faces-closed-eyes = Closed eyes: { $count }
faces-closed-eyes-hint = { $count ->
    [one] One person seems to have closed eyes
   *[other] { $count } people seem to have closed eyes
}
# The title of a photo, and something that is known about it.
faces-title = { $title } · { $hint }
# On the face of somebody who seems to have closed eyes.
faces-closed = Closed eyes?
faces-large = Faces
faces-large-hint = Show the faces large instead of the photos, or the photos again
faces-measuring = Comparing sharpness and faces…
import-find-faces = Compare faces in similar photos
import-find-faces-hint = Marks photos with sharper faces or closed eyes, also in the Library. This happens on your computer, and nobody is recognized
import-group-identical-hint = Only one of these files is imported unless you keep more
import-groups-all-decided = You decided about all groups
# Develop shell: the tool tabs beside the photo. Widget and scroll identities
# use the stable DevelopTab key, never these labels.
develop-tab-looks = Looks
develop-tab-light = Light
develop-tab-color = Color
develop-tab-detail = Detail
develop-tab-mask = Mask
develop-tab-lens = Lens
develop-tab-crop = Crop
develop-tab-history = History
develop-tab-looks-help = Camera profile, looks, and presets
develop-tab-light-help = Exposure, contrast, and curves
develop-tab-color-help = White balance, saturation, black and white, single colors, and color grading
develop-tab-detail-help = Sharpening, noise reduction, smooth skin, vignette, and grain
develop-tab-mask-help = Opacity, blend mode, and area of the selected layer
develop-tab-lens-help = Correct distortion, color fringes, and dark corners
develop-tab-crop-help = Crop, straighten, correct perspective, turn, or flip the photo
develop-tab-history-photo-help = Snapshots, edit steps, and photo info

# Develop photo info, in the History tab. The values are raw data: filenames, camera and lens
# metadata, coordinates, and dimensions stay verbatim.
develop-info-title = Info
develop-info-file = File
develop-info-format = Format
develop-info-size = Size
develop-info-cropped = Cropped
develop-info-enlarged = Enlarged
develop-info-hdr = HDR
# { $stops } is the raw number of stops, formatted by the app.
develop-info-hdr-value = Highlights up to { $stops } stops above white
develop-info-taken = Taken
develop-info-camera = Camera
develop-info-lens = Lens
develop-info-focal-length = Focal length
develop-info-aperture = Aperture
develop-info-iso = ISO
develop-info-shutter = Shutter
develop-info-location = Location
develop-info-focus-area = Focus area
develop-info-focus-distance = Focus distance

# Develop history panel chrome.
develop-history-snapshot-name-hint = Snapshot name
develop-history-new-snapshot = New snapshot
develop-history-rename-snapshot = Rename snapshot
develop-history-snapshots-section = Snapshots
develop-history-steps-section = Steps

# Develop history step descriptors. Services deliver presentation-neutral
# descriptors, and these complete messages format them. Snapshot names, author
# names, look names, and layer names are raw values and stay verbatim in their
# arguments. Summaries take each part as a complete message in a named
# argument, so translations can reorder them.
develop-history-unedited = Unedited
develop-history-first-edits = First edits
develop-history-back = Back to an earlier step
develop-history-one-part = { $part }
develop-history-two-parts = { $first }, { $second }
develop-history-count = { $count ->
    [one] { $count } change
   *[other] { $count } changes
}
develop-history-author = { $author }: { $step }
develop-history-part-camera-profile = Camera profile
develop-history-part-ai-noise-removal = AI noise removal
develop-history-part-ai-enlargement = AI enlargement
develop-history-part-repair = Repair
develop-history-part-lens-correction = Lens correction
develop-history-part-crop = Crop
# { $kind } is a stable select key of the adjustment group, not display text.
# Shared with the adjustments panels through the same stable mapping.
develop-adjustment-name = { $kind ->
    [noise-reduction] Noise reduction
    [skin] Skin
    [white-balance] White balance
    [light] Light
    [curves] Curves
    [mixer] Color mixer
    [black-white] Black & white
    [color] Color
    [grading] Color grading
    [sharpening] Sharpening
    [vignette] Vignette
   *[grain] Grain
}
# { $slider } is a stable select key of the light slider, not display text.
develop-light-slider-name = { $slider ->
    [exposure] Exposure
    [brightness] Brightness
    [contrast] Contrast
    [highlights] Highlights
    [shadows] Shadows
    [whites] Whites
   *[blacks] Blacks
}
# { $name } is the raw look name.
develop-history-part-look = Look “{ $name }”
develop-history-part-no-look = No look
# { $name } is the raw layer name.
develop-history-part-layer-added-one = Add “{ $name }”
develop-history-part-layer-added-count = { $count ->
    [one] Add { $count } layer
   *[other] Add { $count } layers
}
develop-history-part-layer-removed-one = Delete “{ $name }”
develop-history-part-layer-removed-count = { $count ->
    [one] Delete { $count } layer
   *[other] Delete { $count } layers
}
develop-history-part-layers-changed = Layers
# { $change } is what changed about the layer, such as "Color" or "3 changes". The five texts below can be there.
develop-history-part-layer-changed = “{ $name }”: { $change }
develop-history-part-layer-shown = Shown
develop-history-part-layer-hidden = Hidden
develop-history-part-layer-name = Name
develop-history-part-layer-color-tag = Color tag
develop-history-part-layer-effect = Effect
develop-history-part-layer-order = Order of layers

# Develop editor shell: dock titles, the variant selector, and statuses.
# Variant numbers, missing add-on names, and diagnostics are raw values and
# stay verbatim in their arguments. Mixer colors use stable select keys.
develop-dock-layers = Layers
develop-variant-original = Original
develop-variant-copy = Copy { $number }
develop-variant-new-copy = New virtual copy
develop-variant-new-copy-hint = Edit the same photo in another way. The file is not copied
develop-status-variant-created = Created virtual copy { $number }
develop-error-variant-create = Failed to create a virtual copy: { $technical-details }
# { $kind } is a stable select key, not display text; { $number } is the raw
# variant number, supplied for both branches. The status keeps only these
# stable values, so it rerenders after a language change.
develop-status-variant-shown = { $kind ->
    [original] Shown: Original
   *[copy] Shown: Copy { $number }
}
develop-error-variant-open = Failed to open the copy: { $technical-details }
develop-error-histogram = Failed to calculate histogram: { $technical-details }
develop-no-photo-open = No photo is open
develop-background-title = Background
develop-background-hint = Changes the whole photo. Add a layer to change a part of it.
develop-dust-repair-count = { $count ->
    [one] { $count } repair
   *[other] { $count } repairs
}
develop-error-preview-update = Failed to update preview: { $technical-details }
develop-error-preview-before-update = Failed to update before preview: { $technical-details }
develop-error-mask-edit = Failed to edit mask: { $technical-details }
develop-status-no-mixer-color = There is no color to change. Click on something less gray
develop-error-mixer-color-pick = Failed to pick a mixer color: { $technical-details }
# { $color } is a stable select key of the mixer color, not display text, so
# the whole status is localized.
develop-status-mixer-color-chosen = { $color ->
    [red] Red chosen in the color mixer
    [orange] Orange chosen in the color mixer
    [yellow] Yellow chosen in the color mixer
    [green] Green chosen in the color mixer
    [aqua] Aqua chosen in the color mixer
    [blue] Blue chosen in the color mixer
    [purple] Purple chosen in the color mixer
   *[magenta] Magenta chosen in the color mixer
}
# { $names } are the raw missing add-on names, joined only at render.
develop-missing-add-ons-warning = This photo looks different where it was edited. Not on this computer: { $names }

# Adjustments panel. Section titles reuse develop-adjustment-name and the seven
# light sliders reuse develop-light-slider-name. Kelvin values, pixel and degree
# units, and the numeric curve readout are raw values and stay verbatim.
develop-wb-pick-gray = Pick gray
develop-wb-pick-gray-hint = Click on something in the photo that should be gray
develop-wb-kelvin = Kelvin
develop-wb-presets = Presets:
# { $preset } is a stable select key of a white-balance preset, not display
# text. { $name } is the raw preset name, shown verbatim by the `other` branch
# so an unknown future preset is never mislabeled as a known one.
develop-wb-preset-name = { $preset ->
    [daylight] Daylight
    [cloudy] Cloudy
    [shade] Shade
    [tungsten] Tungsten
    [fluorescent] Fluorescent
    [flash] Flash
   *[other] { $name }
}
develop-wb-temperature = Temperature
develop-wb-tint = Tint
# { $channel } is a stable select key of a curve channel. RGB is a technical
# token and stays unchanged in every catalog.
develop-channel-name = { $channel ->
    [rgb] RGB
    [red] Red
    [green] Green
   *[blue] Blue
}
# { $name } is a complete channel-name message.
develop-channel-edited = { $name } •
develop-curve-remove-point = Remove point
develop-curve-remove-point-hint = Click the curve to add or select a point
# { $region } is a stable select key of a range of tones that a slider below the
# curve makes brighter or darker, not display text. From bright to dark.
develop-curve-region-name = { $region ->
    [highlights] Highlights
    [lights] Lights
    [darks] Darks
   *[shadows] Shadows
}
develop-mixer-not-used-bw = Not used in black and white
develop-sharpening-amount = Amount
develop-sharpening-radius = Radius
develop-sharpening-threshold = Threshold
develop-sharpening-hint = Radius: size of the details. Threshold: leaves out noise and smooth areas.
develop-noise-luminance = Luminance
develop-noise-keep-detail = Keep detail
develop-noise-color = Color
develop-skin-smoothness = Smoothness
develop-skin-even-color = Even color
develop-skin-keep-pores = Keep pores
develop-skin-size = Size
develop-skin-hint = For a layer that selects skin. Even color: weakens red areas. Size: of the largest unevenness in the photo, about the width of a pimple.
develop-vignette-amount = Amount
develop-vignette-midpoint = Midpoint
develop-vignette-roundness = Roundness
develop-vignette-feather = Feather
develop-vignette-hint = Midpoint: distance from the center. Roundness: left is a rectangle, right a circle. Feather: how soft the edge is.
develop-grain-amount = Amount
develop-grain-size = Size
develop-grain-roughness = Roughness
develop-grain-hint = Zoom to 100% to judge it. Small pictures show less of it.
develop-color-vibrance = Vibrance
develop-color-saturation = Saturation
develop-slider-reset-hint = Double-click to reset

# Color tools: the color mixer, color grading, and black and white.
# { $color } is a stable select key of a mixer color, not display text.
develop-mixer-color-name = { $color ->
    [red] Red
    [orange] Orange
    [yellow] Yellow
    [green] Green
    [aqua] Aqua
    [blue] Blue
    [purple] Purple
   *[magenta] Magenta
}
develop-pick-from-photo = Pick from photo
develop-mixer-pick-hint = Click on a color in the photo to choose it here
develop-mixer-hue = Hue
# { $before } and { $after } are stable select keys of the neighboring mixer
# colors. English lowercases the color names here, unlike the standalone labels.
develop-mixer-hue-hint = Left: more { $before ->
    [red] red
    [orange] orange
    [yellow] yellow
    [green] green
    [aqua] aqua
    [blue] blue
    [purple] purple
   *[magenta] magenta
}. Right: more { $after ->
    [red] red
    [orange] orange
    [yellow] yellow
    [green] green
    [aqua] aqua
    [blue] blue
    [purple] purple
   *[magenta] magenta
}.
develop-mixer-saturation = Saturation
develop-mixer-luminance = Luminance
# { $tone } is a stable select key of a grading tone, not display text.
develop-tone-name = { $tone ->
    [shadows] Shadows
    [midtones] Midtones
   *[highlights] Highlights
}
develop-grading-wheel-hint = Drag in the wheel to add a color. Double-click removes it
develop-grading-hue = Hue
develop-grading-saturation = Saturation
develop-grading-luminance = Luminance
develop-grading-blending = Blending
develop-grading-balance = Balance
develop-grading-hint = Blending: how far the tones overlap. Balance: left counts more tones as shadows, right as highlights.
develop-bw-remove-color = Remove color
develop-bw-remove-color-hint = Color grading still works, for example for sepia
develop-bw-filter = Filter
# { $filter } is a stable select key of a black-and-white filter, not display
# text. { $name } is the raw filter name, shown verbatim by the `other` branch
# so an unknown value is never mislabeled as a known filter.
develop-bw-filter-name = { $filter ->
    [none] None
    [yellow] Yellow
    [orange] Orange
    [red] Red
    [green] Green
    [blue] Blue
   *[other] { $name }
}
develop-bw-filter-custom = Custom
develop-bw-filter-hint = Like a colored filter in front of the lens

# Hue-range wheel for masks. The degree unit and the color readout are raw.
develop-hue-pick-hint = Click on a color in the photo to move the range there
develop-hue-wheel-hint = Drag the range to other colors, its sides to make it wider, and its curves to choose how saturated the colors are.{ "\u000A" }Gray is in the middle. Click outside to move the range there
develop-hue-hue = Hue
develop-hue-width = Width
develop-hue-least-saturated = Least saturated
develop-hue-most-saturated = Most saturated
develop-hue-smoothness = Smoothness
develop-error-hue-pick = Failed to pick a color: { $technical-details }
develop-status-hue-gray = This is gray. Click on something with a color

# Grey picker for the white balance. The RGB percent readout is a raw technical
# value and stays verbatim.
develop-error-grey-pick = Failed to pick white balance: { $technical-details }
develop-status-grey-too-dark = Too dark to see a color there. Click on a brighter gray
develop-status-grey-too-bright = Too bright there, so its color is lost. Click on a darker gray
develop-status-grey-out-of-range = This color is too strong to become gray. The white balance is at its limit
develop-status-grey-set = White balance set
develop-grey-hint-too-dark = Too dark
develop-grey-hint-too-bright = Too bright
develop-grey-hint-gray = Gray already
develop-grey-hint-colorful = Too colorful
develop-grey-hint-click = Click to make gray

# Histogram. The style choices reuse histogram-brightness and the raw RGB token.
develop-histogram-hint = Click to switch between colors and brightness
# { $stops } is the raw number of stops above white.
develop-histogram-hint-hdr = Click to switch between colors and brightness{ "\u000A" }Right of the bright line: highlights brighter than white, up to { $stops ->
    [one] { $stops } stop
   *[other] { $stops } stops
}
# { $kind } is a stable select key (shadows/highlights); { $percent } is the raw
# formatted percentage or dash.
develop-histogram-clipping = { $kind ->
    [shadows] Shadows
   *[highlights] Highlights
} { $percent }
develop-histogram-clipping-shadows-hint = Shadows: part of the photo with lost detail in at least one color channel
develop-histogram-clipping-highlights-hint = Highlights: part of the photo with lost detail in at least one color channel
develop-histogram-clipping-highlights-hdr-hint = Highlights: part of the photo that is brighter than this screen can show

# AI noise removal. The raw fallback problem text goes only through
# technical-details in the localized wrapper.
develop-denoise-toggle = AI noise removal
develop-denoise-toggle-hint = For photos taken with little light. A neural network on this computer removes the noise and keeps the details. The photo is not sent anywhere
develop-denoise-amount = Amount
# { $percent } is the raw formatted progress percentage.
develop-denoise-progress = Removing noise… { $percent }%
develop-error-denoise = Failed to remove the noise: { $technical-details }
develop-status-denoise-fallback = Removed noise without the graphics card, which is slower ({ $technical-details })

# AI enlargement as an edit. { $times } is how many times larger the width and height become.
develop-enlarge-toggle = AI enlargement
develop-enlarge-toggle-hint = For large prints and strong crops. A neural network on this computer adds pixels with new details, after all other edits. Exports and prints use it too, which takes minutes for each photo without a graphics card. The photo is not sent anywhere
develop-enlarge-times = { $times }×
develop-enlarge-size = { $width } × { $height } pixels
develop-enlarge-too-large = Too large to export in full size. Choose a smaller size here or in the export
develop-enlarge-zoom-in = Zoom in to see the new details
# { $percent } is the raw formatted progress percentage.
develop-enlarge-progress = Enlarging… { $percent }%
develop-status-enlarge-fallback = Enlarged without the graphics card, which is slower ({ $technical-details })

# Dodge and burn choices. The stored layer names are raw persisted values and
# are never localized; only the choice labels are.
develop-dodge-burn-title = Dodge and burn
# { $change } is a stable select key (dodge/burn), not display text.
develop-dodge-burn-change = { $change ->
    [dodge] Dodge
   *[burn] Burn
}
develop-dodge-burn-dodge-hint = Make parts of the photo lighter
develop-dodge-burn-burn-hint = Make parts of the photo darker
develop-dodge-burn-change-label = Change
# { $tones } is a stable select key of the reacting brightness range.
develop-dodge-burn-tones = { $tones ->
    [all] All tones
    [shadows] Shadows
    [midtones] Midtones
   *[highlights] Highlights
}
develop-dodge-burn-tones-hint = Which parts react, by their brightness in the unedited photo
develop-dodge-burn-hint = Paint over a place again to make it stronger. Alt removes some of it.

# Color chart camera profiles. The editable default profile name and the made
# profile's name are raw persisted values and stay verbatim. Unknown chart
# diagnostics appear only as technical details.
develop-chart-new-profile = New profile from a color chart…
develop-chart-new-profile-hint = Make a profile for your camera from a photo of a color chart with 24 patches, such as the Calibrite ColorChecker Passport Photo 2
develop-chart-not-found = No color chart was found. Move the corners to its patches
develop-error-chart-search = Failed to look for a color chart: { $technical-details }
develop-chart-title = Profile from a color chart
develop-chart-searching = Looking for the chart…
# { $before } and { $after } are the raw formatted average color differences.
develop-chart-difference = Average color difference in this photo: { $before } without and { $after } with the profile
develop-chart-difference-hint = Measured on the 24 patches with the white balance corrected (CIEDE2000). About 1 is hardly visible
# { $best } is the raw formatted achievable difference.
develop-chart-cast-warning = ⚠ The white balance of the camera does not fit to this light. If you set it in the camera and take the photos again, the difference can be { $best }
# { $kind } is a stable select key of the chart problem, not display text. The
# four domain branches keep the exact warning messages; `other` is for
# unstructured errors and shows the raw diagnostic as technical details.
develop-chart-problem = { $kind ->
    [not-found] ⚠ The chart is not in this place. Move the corners to those of the 24 color patches
    [too-bright] ⚠ The white patch is too bright to be measured. Take the photo with less exposure
    [too-dark] ⚠ The chart is too dark. Take the photo with more exposure
    [unusable] ⚠ No profile fits to these colors. Take the photo in even light without reflections
   *[other] ⚠ { $technical-details }
}
develop-chart-move-corners = Move the corners to those of the 24 color patches
develop-chart-name = Name
develop-chart-set-wb = Set the white balance
develop-chart-set-wb-hint = Makes the gray patches gray in this photo
develop-chart-set-exposure = Set the exposure
develop-chart-set-exposure-hint = Gives the gray patches the light that they reflect, 18% for middle gray
develop-chart-make-profile = Make profile
develop-chart-find-again = Find again
# { $name } is the raw made-profile name.
develop-chart-profile-made = Made the profile “{ $name }”. You can copy it to the other photos in this light
# { $kind } is a stable select key of the chart problem, not display text. The
# four domain branches keep "Failed to make the profile: <problem>" exactly;
# `other` shows the raw diagnostic as technical details. This is the status-bar
# operation error, distinct from the canvas warning develop-chart-problem.
develop-error-chart-profile = { $kind ->
    [not-found] Failed to make the profile: The chart is not in this place. Move the corners to those of the 24 color patches
    [too-bright] Failed to make the profile: The white patch is too bright to be measured. Take the photo with less exposure
    [too-dark] Failed to make the profile: The chart is too dark. Take the photo with more exposure
    [unusable] Failed to make the profile: No profile fits to these colors. Take the photo in even light without reflections
   *[other] Failed to make the profile: { $technical-details }
}
# Raw fallback when a non-chart ServiceError has no shared structured mapping.
develop-error-chart-profile-fallback = Failed to make the profile: { $technical-details }

# Develop presets, layer templates, and shared camera-profile text. Preset,
# template, and profile names, camera names, paths, and diagnostics are raw
# values and stay verbatim. The *-kind arguments are stable select keys
# ("zero"/"nonzero"), so each status is one complete message whose clauses a
# translation can reorder; no preformatted count or translated clause is
# embedded in a cached status.

# Shared camera-profile presentation (develop/profile_text.rs). { $profile } is
# a stable select key; { $name } is the raw stored name, shown verbatim by the
# file branch so an imported profile is never mislabeled as a built-in one.
develop-profile-name = { $profile ->
    [standard] Standard
    [neutral] Neutral
    [flat] Flat
    [linear] Linear
    [embedded] From the photo
   *[file] { $name }
}
develop-profile-hint = { $profile ->
    [standard] The colors and contrast that fit to the camera
    [neutral] Less contrast, with more details in dark and bright areas
    [flat] Little contrast, as a start for your own edits
    [linear] The light as it was measured, which looks dark
    [embedded] The profile that the camera or another application stored
   *[file] An imported profile
}
# { $camera-kind } is "known" with the raw camera name in { $camera }, or "any".
develop-profile-imported-hint = { $camera-kind ->
    [known] An imported profile for { $camera }
   *[any] An imported profile for any camera
}

# Copy, paste, reset, and profile choice in the Develop toolbar and the Library
# edits menu. RAW is a technical token.
develop-copy-edits = Copy edits
develop-copy-edits-hint = Copy the adjustments, the look, and the camera profile of this photo. Not its layers, crop, lens correction, and repairs
develop-paste-edits = Paste edits
develop-paste-edits-hint = Use the copied adjustments for this photo
develop-paste-edits-disabled-hint = Copy the edits of another photo first
develop-paste-edits-hint-selection = Use the copied edits for all selected photos
develop-paste-edits-disabled-hint-selection = Copy the edits of a photo first
develop-paste-repairs = Paste repairs
develop-use-preset-menu = Use preset
develop-reset-edits = Reset edits…
develop-camera-profile-menu = Camera profile
develop-camera-profile-disabled-hint = Only RAW photos have a camera profile
# { $count } is the numeric number of copied settings.
develop-status-copied-settings = Copied { $count ->
    [one] { $count } setting
   *[other] { $count } settings
}
develop-status-nothing-to-copy = This photo has no adjustments to copy
develop-error-copy-edits = Failed to copy the adjustments: { $technical-details }
develop-status-nothing-to-paste = Nothing to paste. Copy the edits of a photo first
develop-error-change-edits = Failed to change the edits: { $technical-details }
# { $count } is the numeric number of photos being checked.
develop-status-checking-profile = Checking the camera profile for { $count ->
    [one] { $count } photo
   *[other] { $count } photos
}…
develop-error-check-profile = Failed to check the camera profile: { $technical-details }

# The result of a change of edits, mapped from the owned PendingOperation
# descriptor in edit_presets.rs. { $changed }, { $unfit }, and { $failed } are
# numeric arguments with their own plurals; { $unfit-kind } and { $failed-kind }
# are stable select keys ("zero"/"nonzero") that include or omit the complete
# clauses. { $settings } is the numeric number of pasted settings; { $name } is
# the raw camera-profile or preset name.
develop-status-pasted = Pasted { $settings ->
    [one] { $settings } setting
   *[other] { $settings } settings
} into { $changed ->
    [one] { $changed } photo
   *[other] { $changed } photos
}{ $unfit-kind ->
    [zero] { "" }
   *[nonzero] { ". " }{ $unfit ->
        [one] { $unfit } photo
       *[other] { $unfit } photos
    } cannot use the camera profile
}{ $failed-kind ->
    [zero] { "" }
   *[nonzero] { ". " }{ $failed ->
        [one] { $failed } photo
       *[other] { $failed } photos
    } failed
}
develop-status-profile-used = Used the camera profile “{ $name }” for { $changed ->
    [one] { $changed } photo
   *[other] { $changed } photos
}{ $unfit-kind ->
    [zero] { "" }
   *[nonzero] { ". " }{ $unfit ->
        [one] { $unfit } photo
       *[other] { $unfit } photos
    } cannot use the camera profile
}{ $failed-kind ->
    [zero] { "" }
   *[nonzero] { ". " }{ $failed ->
        [one] { $failed } photo
       *[other] { $failed } photos
    } failed
}
develop-status-preset-used = Used “{ $name }” for { $changed ->
    [one] { $changed } photo
   *[other] { $changed } photos
}{ $unfit-kind ->
    [zero] { "" }
   *[nonzero] { ". " }{ $unfit ->
        [one] { $unfit } photo
       *[other] { $unfit } photos
    } cannot use the camera profile
}{ $failed-kind ->
    [zero] { "" }
   *[nonzero] { ". " }{ $failed ->
        [one] { $failed } photo
       *[other] { $failed } photos
    } failed
}
develop-status-reset = Reset { $changed ->
    [one] { $changed } photo
   *[other] { $changed } photos
}{ $unfit-kind ->
    [zero] { "" }
   *[nonzero] { ". " }{ $unfit ->
        [one] { $unfit } photo
       *[other] { $unfit } photos
    } cannot use the camera profile
}{ $failed-kind ->
    [zero] { "" }
   *[nonzero] { ". " }{ $failed ->
        [one] { $failed } photo
       *[other] { $failed } photos
    } failed
}
# When nothing changed, the operation does not appear. { $unfit-kind } chooses
# between the two bases; the failed clause follows either.
develop-status-nothing-changed = { $unfit-kind ->
    [zero] Nothing changed. The photos already look like that
   *[nonzero] Nothing changed. { $unfit ->
        [one] { $unfit } photo
       *[other] { $unfit } photos
    } cannot use the camera profile
}{ $failed-kind ->
    [zero] { "" }
   *[nonzero] { ". " }{ $failed ->
        [one] { $failed } photo
       *[other] { $failed } photos
    } failed
}

# The reset confirmation, with complete title, text, and accept messages.
# { $count } is the numeric number of photos to reset.
develop-reset-question = Reset the edits of { $count ->
    [one] { $count } photo
   *[other] { $count } photos
}?
develop-reset-text = Adjustments, layers, crop, and repairs are removed. The history of each photo in Develop keeps the earlier edits.
develop-reset-accept = Reset edits

# The presets panel and its save and manage dialogs. DialogCancel is shared;
# the action labels are scoped to the Develop dialogs.
develop-presets-title = Presets
develop-save-as-preset = Save as preset…
develop-save-as-preset-hint = Save the adjustments and the look for other photos
develop-save-as-preset-disabled-hint = This photo has no adjustments to save
develop-rename-or-delete = Rename or delete…
develop-no-presets = No saved presets
develop-save-preset-title = Save as preset
develop-preset-name-hint = Name
develop-preset-replace-warning = This replaces the preset with the same name
develop-action-save = Save
develop-action-replace = Replace
develop-action-rename = Rename
develop-action-delete = Delete
develop-action-close = Close
develop-action-import = Import…
develop-action-export = Export…
develop-action-export-all = Export all…
# { $name } is the raw preset name.
develop-status-preset-saved = Saved the preset “{ $name }”
# { $name } is the raw new preset name.
develop-status-preset-renamed = Renamed the preset to “{ $name }”
develop-status-preset-name-taken = There already is a preset with this name
develop-error-preset-rename = Failed to rename the preset: { $technical-details }
# { $name } is the raw deleted preset name.
develop-status-preset-deleted = Deleted the preset “{ $name }”
develop-error-import-presets-save = Failed to save the import presets: { $technical-details }
develop-error-presets-save = Failed to save the presets: { $technical-details }
# A standalone count label beside a preset name in the manage list, formatted
# immediately for that widget, never embedded in a status sentence.
develop-setting-count = { $count ->
    [one] { $count } setting
   *[other] { $count } settings
}

# The shared manage list of preset_dialog.rs.
develop-manage-empty = Nothing is saved
develop-rename-disabled-hint = Enter a name that is not used yet

# Layer templates: the toolbar menu, the dialogs, the reports, and the
# mask-doubt signs. Template names and paths are raw values; raw name lists are
# joined only as raw list values when the status is rendered.
develop-add-layer-template-menu = Add layer template
develop-templates-menu = Templates
develop-templates-menu-hint = Use the same layers in several photos
develop-no-templates = No templates yet
develop-save-as-template = Save as template…
develop-save-as-template-hint = Save the layers with their masks to use them in other photos
develop-save-as-template-disabled-hint = This photo has no layers
develop-manage-templates = Manage templates…
# { $count } is the numeric number of layers the template adds.
develop-template-add-hint = Add { $count ->
    [one] { $count } layer
   *[other] { $count } layers
}
# A standalone count label beside a template name in the manage list, formatted
# immediately for that widget, never embedded in a status sentence.
develop-layer-count = { $count ->
    [one] { $count } layer
   *[other] { $count } layers
}
# { $doubt } is a stable select key of the mask doubt; the click instruction is
# part of the complete hint message, after the line break.
develop-mask-doubt-hint = { $doubt ->
    [painted] This mask was painted for another photo. Check whether it fits
    [found-subject] This was searched for again in this photo. Check whether it is the right area
   *[missing-subject] Nothing suitable was found in this photo, so the layer is hidden. Choose its area, then show the layer
}.{ "\u000A" }Click to remove this sign.
# { $added } and { $missing } are numeric; { $missing-kind } and { $check-kind }
# are stable select keys ("zero"/"nonzero") for the complete clauses.
develop-status-layers-added = Added { $added ->
    [one] { $added } layer
   *[other] { $added } layers
}{ $missing-kind ->
    [zero] { "" }
   *[nonzero] { ". " }{ $missing ->
        [one] { $missing } layer without a matching area is hidden
       *[other] { $missing } layers without a matching area are hidden
    }
}{ $check-kind ->
    [zero] { "" }
   *[nonzero] { ". " }Check the masks marked with ⚠
}
develop-layer-templates-title = Layer templates
# { $name } is the raw template name.
develop-status-template-saved = Saved the template “{ $name }”
# { $name } is the raw new template name.
develop-status-template-renamed = Renamed the template to “{ $name }”
# { $name } is the raw deleted template name.
develop-status-template-deleted = Deleted the template “{ $name }”
develop-status-no-layers-to-save = There are no layers to save
develop-error-template-save = Failed to save the template: { $technical-details }
develop-error-templates-save = Failed to save the templates: { $technical-details }
develop-error-templates-import = Failed to import layer templates: { $technical-details }
# { $count } is the numeric number of imported templates; { $path } is the raw
# path; { $renamed-kind } and { $mask-check-kind } are stable select keys;
# { $names } are the raw final template names, joined only at render.
develop-status-templates-imported = Imported { $count ->
    [one] { $count } template
   *[other] { $count } templates
} from { $path }{ $renamed-kind ->
    [zero] { "" }
   *[nonzero] { ". " }Conflicts renamed; final names: { $names }
}{ $mask-check-kind ->
    [zero] { "" }
   *[nonzero] { ". " }Check masks marked ⚠ after applying them
}
develop-status-template-gone = A template is not saved any more
# { $count } is the numeric number of exported templates; { $path } is raw.
develop-status-templates-exported = Exported { $count ->
    [one] { $count } template
   *[other] { $count } templates
} to { $path }
develop-error-templates-export = Failed to export layer templates: { $technical-details }
# { $name } is the raw template name.
develop-status-adding-template = Adding “{ $name }”…
# { $name } is the raw template name; { $count } is the numeric photo count.
develop-status-adding-template-to = Adding “{ $name }” to { $count ->
    [one] { $count } photo
   *[other] { $count } photos
}…
develop-error-add-layers = Failed to add the layers: { $technical-details }
# { $changed }, { $check }, and { $failed } are numeric; { $check-kind } and
# { $failed-kind } are stable select keys ("zero"/"nonzero").
develop-status-templates-added = Added layers to { $changed ->
    [one] { $changed } photo
   *[other] { $changed } photos
}{ $check-kind ->
    [zero] { "" }
   *[nonzero] { ". " }Check the masks of { $check ->
        [one] { $check } photo
       *[other] { $check } photos
    } in Develop, marked with ⚠
}{ $failed-kind ->
    [zero] { "" }
   *[nonzero] { ". " }{ $failed ->
        [one] { $failed } photo
       *[other] { $failed } photos
    } failed
}
# The app-supplied filter name of the native template file dialogs. The default
# filename payloads stay unchanged raw values.
develop-template-file-filter = Layer templates
develop-save-template-title = Save layers as a template
develop-template-name-hint = Name, like Portrait
# { $count } is the raw numeric number of selected layers.
develop-template-only-selected = Only the selected ones ({ $count })
# { $count } is the raw numeric number of all layers.
develop-template-whole-stack = The whole stack ({ $count })
develop-template-masks-note = Masks are saved as well. Subjects, people, the sky, and the edges for the edge-aware brush are searched for again in every photo.
develop-template-replace-warning = This replaces the template with the same name

# The lens panel. Lens names, camera names, and diagnostics are raw values and
# stay verbatim. Unit suffixes (" mm", "f/…") and the numeric slider formats
# stay raw, like the other Develop units. The *-kind arguments are stable
# select keys, so each text is one complete message whose branches a
# translation can reword.
develop-lens-correct = Correct the lens
develop-lens-correct-hint = Turn off to compare. The settings are kept.
develop-lens-profile-title = Profile
develop-lens-manual-title = Manual
develop-lens-reset = Reset
develop-lens-fringes-title = Fringes at bright edges
develop-lens-zoom-hint = Zoom to 100% to judge it.
develop-lens-applies-hint = Applies to the whole photo, before all layers.
# Slider labels shared by the manual group and the profile amounts.
develop-lens-distortion = Distortion
develop-lens-corners = Corners
develop-lens-red-cyan = Red / Cyan
develop-lens-blue-yellow = Blue / Yellow
develop-lens-purple = Purple
develop-lens-green = Green
develop-lens-use-profile = Use lens profile
develop-lens-use-profile-hint = From Lensfun, an imported XML profile, or the photo itself
develop-lens-choose = Choose lens…
# The hover text of the Import… button (develop-action-import).
develop-lens-import-hint = Import Lensfun XML or XML.GZ lens profiles
develop-lens-source-database = Database
develop-lens-source-database-hint = From Lensfun, or from a profile that you imported
develop-lens-source-embedded = From the photo
# Also the weak text below an embedded profile; same words, one message.
develop-lens-source-embedded-hint = Stored in the photo by the camera
# { $name } is the raw detected lens name.
develop-lens-found = Found: { $name }
develop-lens-photo-contains-profile = The photo contains a profile.
# { $stored-kind } is "known" with the raw stored lens name in { $lens }, or
# "unknown" without one.
develop-lens-not-found = { $stored-kind ->
    [known] Not found for sure: { $lens }
   *[unknown] The photo does not contain the name of the lens.
}
develop-lens-finished-photo-hint = Many cameras correct finished photos already. Check straight lines first.
develop-lens-search-hint = Search, for example: 24-70 2.8
# { $source } is a stable select key ("imported"/"lensfun"); { $name } is the
# raw lens name, shown verbatim by both branches.
develop-lens-choice-name = { $source ->
    [imported] { $name } (imported)
   *[lensfun] { $name }
}
# { $found-kind } is a stable select key ("none"/"some"/"capped"); { $count }
# and { $shown } are numeric.
develop-lens-search-count = { $found-kind ->
    [none] No lens found
    [some] { $count } found
   *[capped] { $shown } of { $count } shown
}
develop-lens-focal-length-hint = Focal length
develop-lens-aperture-hint = Aperture. Needed to correct dark corners
# { $profile-kind } is a stable select key ("embedded"/"database").
develop-lens-amount-missing-hint = { $profile-kind ->
    [embedded] The photo does not contain this, or not in a known form
   *[database] Not measured for this lens
}
develop-lens-remove-fringes = Remove color fringes
develop-error-lens-correction = This lens correction cannot be used: { $technical-details }
develop-status-lens-profile-unusable = This lens profile cannot be used for this photo
develop-error-lens-profiles-import = Failed to import lens profiles: { $technical-details }
# The app-supplied filter name of the native lens-profile file dialog.
develop-lens-file-filter = Lensfun XML profiles
develop-status-lens-profile-already-imported = This lens profile file is already imported
# The structured import report. { $added } and { $more } are numeric;
# { $renamed-shape } is a stable select key ("none"/"one"/"two"/"three"/
# "more") that selects how many raw old/new name pairs the message shows, so
# no renamed list is flattened into an English string. The string literals
# keep the exact spaces and punctuation of the previous status.
develop-status-lens-profiles-imported = Imported { $added ->
    [one] { $added } lens profile entry
   *[other] { $added } lens profile entries
}{ $renamed-shape ->
    [none] { "" }
    [one] { "; renamed " }“{ $old-1 }” → “{ $new-1 }”
    [two] { "; renamed " }“{ $old-1 }” → “{ $new-1 }”, “{ $old-2 }” → “{ $new-2 }”
    [three] { "; renamed " }“{ $old-1 }” → “{ $new-1 }”, “{ $old-2 }” → “{ $new-2 }”, “{ $old-3 }” → “{ $new-3 }”
   *[more] { "; renamed " }“{ $old-1 }” → “{ $new-1 }”, “{ $old-2 }” → “{ $new-2 }”, “{ $old-3 }” → “{ $new-3 }”, and { $more } more
}

# The look panel. Look and profile names, camera names, and diagnostics are
# raw values and stay verbatim. Camera-profile presentation reuses the shared
# develop-profile-* messages through develop::profile_text.
develop-look-profile-label = Camera profile
develop-look-profile-label-hint = How the light that the camera measured becomes colors
# The raw file diagnostic is identified as technical details.
develop-look-profile-not-used = ⚠ The profile is not used: { $technical-details }
# { $camera } is the raw camera name.
develop-look-default-for-camera = Use for new photos from { $camera }
# { $group } is a stable select key ("color"/"film"/"cinema"/"black-white"/
# "imported") of the look group, never the translated label.
develop-look-group = { $group ->
    [color] Color
    [film] Film
    [cinema] Cinema
    [black-white] B&W
   *[imported] Imported
}
develop-look-empty-hint = Import color tables (.cube) to use them here.
# The hover text of the Import… button (develop-action-import).
develop-look-import-button-hint = Color tables (.cube) and camera profiles (.dcp)
# { $name } is the raw look name; the raw file diagnostic is identified as
# technical details.
develop-look-not-used = ⚠ “{ $name }” is not used: { $technical-details }
develop-look-amount = Amount
# The display name of the tile that stands for the photo without a look. The
# functional name of that synthetic look stays unchanged.
develop-look-none = None
# { $look-kind } is "none" or "some" with the raw look name in { $name }.
develop-look-section-title = { $look-kind ->
    [none] Looks
   *[some] Looks: { $name }
}
develop-look-remove-from-list = Remove from list
# { $name } is the raw shown name of the imported file. This text came from a
# Rust line-continuation literal; the whitespace is byte-identical.
develop-look-remove-hint = Remove “{ $name }” from the list. Photos that use it stay as they are, and you can import it again
develop-error-look-previews = Failed to show the looks: { $technical-details }
develop-error-look-list-store = Failed to store the list of looks: { $technical-details }
develop-error-look-import = Failed to import the look: { $technical-details }
# The structured import status. { $kind } is a stable select key
# ("look"/"profile-camera"/"profile"); { $name } and { $camera } are raw
# values shown verbatim by the branches that use them.
develop-status-look-imported = { $kind ->
    [look] Imported the look “{ $name }”
    [profile-camera] Imported the profile “{ $name }” for { $camera }
   *[profile] Imported the profile “{ $name }”
}
# The app-supplied filter name of the native look file dialog.
develop-look-file-filter = Looks and camera profiles

# The Layers panel, the area tools, the people tool, and the node view.
# Layer, group, and default names, retouch and effect names, look names, and
# diagnostics are raw values and stay verbatim. shape_name and parts_name
# keep their raw functional names for stored layer names; the display
# mappings here are presentation only. Unit-like readouts (exposure, opacity
# percent) and icons stay raw. The select arguments are stable keys, never
# display text.

# The layer stack, its toolbar, and the layer menu. Rename and Delete reuse
# develop-action-rename and develop-action-delete; "No photo is open" reuses
# develop-no-photo-open; "Background" reuses develop-background-title.
develop-layers-add-menu = + Layer
develop-layers-add-question = Which area should it change?
develop-layers-whole-photo = Whole photo
develop-layers-add-menu-hint = Add a layer with all adjustments, for the whole photo or a part of it
develop-layers-action-group = Group
develop-layers-action-duplicate = Duplicate
develop-layers-action-ungroup = Ungroup
develop-layers-save-as-template = Save as template…
# The toolbar button hints, combined with their shortcut by shortcut-hint.
develop-layers-group-hint = Group the selected layers
develop-layers-duplicate-hint = Duplicate the selected layers
develop-layers-delete-hint = Delete the selected layers
develop-layers-select-first-hint = Select a layer first
develop-layers-nodes-toggle = Nodes
develop-layers-nodes-toggle-hint = Show the layers and masks as connected nodes, to move masks between layers
# Also the hover text of the background node in the node view.
develop-layers-background-hint = Adjust the whole photo
# Also the plain hover text of the eye button in the node view.
develop-layers-show-hide = Show or hide
# { $collapsed-kind } is a stable select key ("collapsed"/"expanded").
develop-layers-group-visibility-hint = { $collapsed-kind ->
    [collapsed] Show the layers in this group
   *[expanded] Hide the layers in this group
}
develop-layers-color-tag-hint = Change color
develop-layers-move-down-hint = Move down
develop-layers-move-up-hint = Move up
# { $modifiers } is the raw formatted command modifier of the platform. The
# newline is byte-identical to the previous literal.
develop-layers-name-hint = Double-click to rename, right-click for more.{ "\u000A" }{ $modifiers }+click and Shift+click select several layers.
develop-layers-opacity = Opacity
develop-layers-blend-mode = Blend mode
# { $count } is the numeric number of layers in the group.
develop-layers-group-count = Group with { $count ->
    [one] { $count } layer
   *[other] { $count } layers
}
develop-layers-add-for = Add a layer for

# The mask section, the mask shape settings, and the brush settings.
develop-layers-add-area-menu = + Area
develop-layers-add-area-hint = Add an area to the mask of this layer
develop-layers-show-mask = Show mask
develop-layers-show-mask-hint = Color the masked area red. Layers without any changes always show it
develop-layers-whole-photo-mask-note = The layer changes the whole photo.
develop-layers-edit-mask-hint = Edit this mask
develop-layers-remove-hint = Remove
develop-layers-feather = Feather
develop-layers-edge-smoothness = Edge smoothness
develop-layers-edge-smoothness-hint = Ignore noise and fine texture in brightness and color ranges
develop-layers-density = Density
develop-layers-invert = Invert
develop-layers-linear-gradient-note = Drag the handles on the photo. Full effect starts at green.
develop-layers-radial-gradient-note = Drag the handles on the photo: green moves, red resizes, blue rotates.
develop-layers-brush-round = Round
develop-layers-brush-round-hint = Paint everything below the brush
develop-layers-brush-edge-aware = Edge-aware
develop-layers-brush-edge-aware-hint = Stop at edges, such as a roof against the sky. Start a stroke with the cross on what you want to select.
develop-layers-brush-similarity = Similarity
develop-layers-brush-similarity-hint = Select only similar colors below the brush, such as a red jacket. Start a stroke with the cross on the color to select.
develop-layers-brush-edge-strength = Edge strength
develop-layers-brush-edge-strength-hint = How strong an edge must be to stop the brush. Lower it if the brush paints across an edge, and raise it if the brush stops too early.
develop-layers-brush-edge-softness = Edge softness
develop-layers-brush-edge-softness-hint = How gradually the mask ends at edges
develop-layers-brush-paint = Paint
develop-layers-brush-paint-hint = Add to the mask
develop-layers-brush-erase = Erase
develop-layers-brush-erase-hint = Remove from the mask (or hold Alt while painting)
develop-layers-brush-clear = Clear
develop-layers-darkest = Darkest
develop-layers-brightest = Brightest
# Also the smoothness slider of the color range in the area tools.
develop-layers-smoothness = Smoothness
# Also the pick label of the color range in the area tools.
develop-layers-pick-from-photo = Pick from photo
develop-layers-pick-luminance-hint = Click on the photo to select its brightness there
# This text came from a Rust line-continuation literal; the whitespace is
# byte-identical to the previous text.
develop-layers-subject-note = Selected by color. If something is missing, draw another box with the Subject tool, or paint with the brush.
# Also the weak note of the people mask in the people tool.
develop-layers-sky-note = If something is missing or too much, add a brush.
develop-layers-brush-size = Size
develop-layers-brush-hardness = Hardness
develop-layers-brush-strength = Strength
develop-layers-pen-pressure = Pen pressure
develop-layers-brush-note = Drag on the photo to paint. [ and ] change the size.

# The area tools: the color range and the canvas note of the active tool.
develop-areas-remove-color-hint = Click to remove
develop-areas-pick-color-hint = Click on a color in the photo. Shift+click adds another color
develop-areas-tolerance = Tolerance
# { $note } is a stable select key of the canvas note.
develop-canvas-note = { $note ->
    [camera-jpeg] JPEG of the camera
    [before] Before
    [guides] Draw lines along edges that should be vertical or horizontal
    [repair] Click on a spot or a red eye, or paint over it
    [brush-dodge] Paint to make it lighter. Alt takes it back
    [brush-burn] Paint to make it darker. Alt takes it back
    [brush] Paint. Alt erases
    [linear] Drag from the full effect to where it ends
    [radial] Drag from the center to the edge
    [luminance] Click on the brightness to select
    [range-color] Click on the color to select. Shift+click adds another color
    [hue] Click on a color, or choose it in the color wheel
    [subject] Drag a box around the whole subject
    [mixer-color] Click on the color to change
    [grey] Click on something that should be gray
   *[color-chart] Move the corners to those of the 24 color patches
}
develop-canvas-note-edge-brush = Start on what you want to select. Alt erases
develop-canvas-note-color-brush = Start on the color to select. Alt erases

# The people tool and the retouch menu. The part and retouch names that are
# stored as layer names stay raw through parts_name and Step::name; these
# selects are the display mapping with stable keys.
# { $part } is a stable select key of a person part.
develop-person-part-name = { $part ->
    [person] Whole person
    [head] Head
    [hair] Hair
    [clothes] Clothes
    [face-skin] Face skin
    [body-skin] Body skin
    [eyes] Eyes
    [irises] Irises
    [eyebrows] Eyebrows
    [lips] Lips
   *[teeth] Teeth
}
# { $part } is a stable select key of a person part.
develop-person-part-hint = { $part ->
    [person] With clothes and what they hold
    [head] Hair, face, hats, and glasses, without the neck
    [hair] Also beards, if they are long
    [clothes] Everything they wear
    [face-skin] Without eyes, eyebrows, and the mouth, for example to smooth it
    [body-skin] Neck, arms, hands, and legs
    [eyes] Everything between the eyelids of both eyes
    [irises] The colored part of both eyes, with the pupils
    [eyebrows] Both eyebrows
    [lips] Without the inside of the mouth
   *[teeth] The inside of an open mouth
}
develop-person-part-under-eyes = Below the eyes
develop-person-part-under-eyes-hint = The skin where dark circles are, without the eyelids
develop-person-part-face-highlights = Face highlights
develop-person-part-face-highlights-hint = What stands out: forehead, cheekbones, nose, and chin
develop-person-part-face-shadows = Face shadows
develop-person-part-face-shadows-hint = What lies back: temples, hollows of the cheeks, sides of the nose, and jaw
# Also the "People" menu button of the layers panel.
develop-people-name = People
develop-people-retouch-label = Retouch
develop-people-remove-blemishes = Remove blemishes
develop-people-remove-blemishes-hint = Repair pimples and small spots on faces. Then you can change each repair
develop-people-remove-red-eyes = Remove red eyes
develop-people-remove-red-eyes-hint = Make pupils dark that are red from a flash
develop-people-remove-stray-hairs = Remove stray hairs
develop-people-remove-stray-hairs-hint = Repair single hairs that stick out from the hair. Then you can change each repair
# { $retouch } is a stable select key. The English branches are
# byte-identical to Step::name, which stays the stored layer name.
develop-retouch-name = { $retouch ->
    [smooth-skin] Smooth skin
    [brighten-eyes] Brighten eyes
   *[whiten-teeth] Whiten teeth
}
# { $retouch } is a stable select key, shared with develop-retouch-name. The
# smooth-skin text came from a Rust line-continuation literal; the whitespace
# is byte-identical.
develop-retouch-hint = { $retouch ->
    [smooth-skin] Add a layer that makes skin more even and keeps its pores. Change it in the Detail tab
    [brighten-eyes] Add a layer that makes all eyes brighter and clearer
   *[whiten-teeth] Add a layer that makes teeth brighter and less yellow
}
develop-retouch-dark-circles = Remove dark circles
develop-retouch-dark-circles-hint = Add a layer that makes the skin below all eyes brighter and more even
develop-retouch-contour = Contour faces
develop-retouch-contour-hint = Add two layers, one with light and one with shadow, that make the shape of faces clearer. Nothing moves
develop-people-choose = Choose people…
develop-people-choose-hint = Find the people in this photo again, to select only some of them
develop-people-everyone = Everyone
develop-people-everyone-hint = Select these parts of all people
develop-people-person-hint = Select only this person. Click on others to add them
# { $number } is the numeric 1-based index of the portrait.
develop-people-person-number = Person { $number }

# The node view. The window title is display-only; the window keeps the
# stable identity salt "Nodes" in node_view.rs.
develop-nodes-title = Nodes
develop-nodes-photo = Photo
develop-nodes-look = Look
develop-nodes-result = Result
develop-nodes-mask = Mask
develop-nodes-drag-layer-hint = Drag it onto another layer to change the order
develop-nodes-drag-mask-hint = Drag it onto another layer to use it there. If that has a mask, they are exchanged
# The node summary wrappers take each part as a complete message or raw value
# in a named argument, so translations reorder the parts instead of
# assembling fragments; a single part needs no wrapper.
develop-nodes-summary-two = { $first } · { $second }
develop-nodes-summary-three = { $first } · { $second } · { $third }
# { $count } is the numeric number of layers in the group.
develop-nodes-layer-count = { $count ->
    [one] { $count } layer
   *[other] { $count } layers
}
develop-nodes-mask-empty = Empty
# { $shape } is the display name of the first mask component, formatted as a
# complete message; { $count } is the numeric number of the other ones.
develop-nodes-mask-summary = { $shape } + { $count }

# Shared selects of the layers and mask UI. The English branches are
# byte-identical to the previous Debug and literal texts.
# { $mode } is a stable select key of a blend mode.
develop-blend-mode-name = { $mode ->
    [normal] Normal
    [multiply] Multiply
    [screen] Screen
    [overlay] Overlay
    [soft-light] SoftLight
    [hard-light] HardLight
    [color] Color
    [luminosity] Luminosity
    [hue] Hue
    [saturation] Saturation
    [difference] Difference
    [lighter-color] LighterColor
   *[darker-color] DarkerColor
}
# { $combine } is a stable select key of a mask combine mode.
develop-mask-combine-name = { $combine ->
    [add] Add
    [subtract] Subtract
   *[intersect] Intersect
}
# { $shape } is a stable select key of a mask shape or area tool; { $parts }
# is the display name of the people parts, formatted as a complete message
# and used only by the people branch. The English branches are byte-identical
# to shape_name, which stays the stored functional name.
develop-mask-shape-name = { $shape ->
    [linear-gradient] Linear gradient
    [radial-gradient] Radial gradient
    [brightness-range] Brightness range
    [color-range] Color range
    [color-wheel] Color wheel
    [brush] Brush
    [subject] Subject
    [people] { $parts }
    [sky] Sky
    [ai-subject] AI Subject
   *[ai-sky] AI Sky
}
develop-mask-shape-edge-brush = Edge-aware brush
develop-mask-shape-color-brush = Similarity brush

# Statuses of the layers, areas, people, and nodes. Counts are numeric
# arguments with plurals or stable select keys; names are raw values.
# { $count } is the numeric number of deleted layers.
develop-status-layers-deleted = Deleted { $count ->
    [one] { $count } layer
   *[other] { $count } layers
}
# { $count } is the numeric number of duplicated layers.
develop-status-layers-duplicated = Duplicated { $count ->
    [one] { $count } layer
   *[other] { $count } layers
}
# { $count } is the numeric number of grouped layers.
develop-status-layers-grouped = Grouped { $count ->
    [one] { $count } layer
   *[other] { $count } layers
}
develop-status-group-dissolved = Group dissolved
# { $name } is the raw name of the added layer.
develop-status-layer-added = Added layer: { $name }
develop-status-looking-for-subject = Looking for the subject…
develop-status-subject-selected = Subject selected. Improve it with more boxes or the brush
develop-status-looking-for-sky = Looking for the sky…
develop-status-sky-selected = Sky selected. Improve it with the brush
# Also the label while the people mask searches in the people tool.
develop-status-looking-for-people = Looking for people…
# { $found-kind } is a stable select key ("none"/"one"/"many"); { $count } is
# the numeric number of faces and is used only by the many branch.
develop-status-faces-found = { $found-kind ->
    [none] No faces found
    [one] One face found
   *[many] { $count } faces found
}
develop-status-no-face-found = No face was found. Check whether the right things are selected
# { $name } is the raw stored name of the selected parts.
develop-status-parts-selected = Selected: { $name }. Choose more parts on the right
# { $moved-kind } is a stable select key ("exchanged"/"moved").
develop-status-mask-moved = { $moved-kind ->
    [exchanged] Exchanged the masks of both layers
   *[moved] Moved the mask to the other layer
}

# Errors of the layers, areas, people, and nodes. Structured service and task
# errors map at the app boundary; unmapped diagnostics stay raw technical
# details after the colon, byte-identical to the old contexts.
develop-error-layers-delete = Failed to delete layers: { $technical-details }
develop-error-layers-duplicate = Failed to duplicate layers: { $technical-details }
develop-error-layers-toggle = Failed to toggle layers: { $technical-details }
develop-error-layers-group = Failed to group layers: { $technical-details }
develop-error-layers-ungroup = Failed to ungroup: { $technical-details }
# Shared by the layers panel and the node view.
develop-error-layer-toggle = Failed to toggle layer: { $technical-details }
# Shared by the layers panel and the node view.
develop-error-layer-move = Failed to move layer: { $technical-details }
develop-error-layer-color-tag = Failed to set color tag: { $technical-details }
develop-error-layer-thumbnail = Failed to render layer thumbnail: { $technical-details }
develop-error-layer-rename = Failed to rename layer: { $technical-details }
develop-error-layer-opacity = Failed to set opacity: { $technical-details }
develop-error-layer-blend-mode = Failed to set blend mode: { $technical-details }
develop-error-layer-adjustments = Failed to change adjustments: { $technical-details }
develop-error-mask-combine = Failed to set combine mode: { $technical-details }
develop-error-mask-remove = Failed to remove mask: { $technical-details }
develop-error-mask-feather = Failed to set feather: { $technical-details }
develop-error-mask-edge-smoothness = Failed to set edge smoothness: { $technical-details }
develop-error-mask-density = Failed to set density: { $technical-details }
develop-error-mask-invert = Failed to invert mask: { $technical-details }
# Shared by the layers panel, the area tools, and the people tool.
develop-error-mask-change = Failed to change mask: { $technical-details }
develop-error-mask-clear-strokes = Failed to clear strokes: { $technical-details }
develop-error-mask-add = Failed to add mask: { $technical-details }
develop-error-layer-add = Failed to add layer: { $technical-details }
develop-error-range-color-pick = Failed to pick a range color: { $technical-details }
# Shared by the area tools and the people tool.
develop-error-nothing-selected = Nothing selected: { $technical-details }
develop-error-nothing-changed = Nothing changed: { $technical-details }
develop-error-mask-move = Failed to move the mask: { $technical-details }

# The crop tool. Fixed ratio names are raw numeric readouts in Rust
# ("{long} : {short}"), so only the worded ones are catalog messages.
develop-crop-ratio-label = Ratio
develop-crop-ratio-free = Free
develop-crop-ratio-free-hint = Hold Shift while dragging to keep the ratio of the crop
develop-crop-ratio-original = Original
develop-crop-swap = Swap
develop-crop-swap-hint = Swap width and height
develop-crop-straighten = Straighten
develop-crop-perspective-vertical = Vertical
develop-crop-perspective-horizontal = Horizontal
# The turn buttons keep their icons in the catalog message, so Rust does not
# assemble the icon and the word from fragments.
develop-crop-turn-left = ⟲ Left
develop-crop-turn-left-hint = Turn by 90° counterclockwise
develop-crop-turn-right = ⟳ Right
develop-crop-turn-right-hint = Turn by 90° clockwise
develop-crop-flip = Flip
develop-crop-flip-hint = Swap left and right
develop-crop-reset = Reset
develop-crop-reset-hint = Show the whole photo as it was taken
# Shared by the crop and the repair tool.
develop-done = Done
develop-crop-done-hint = Close the crop tool (Enter)
develop-crop-straighten-by-lines = Straighten by lines
# { $upright } is a stable select key ("level"/"vertical"/"full"). The hints
# are complete messages: the previous ", by lines that are found in it" suffix
# is part of each branch, not assembled in Rust.
develop-crop-upright-name = { $upright ->
    [level] Level
    [vertical] Vertical
   *[full] Full
}
develop-crop-upright-hint = { $upright ->
    [level] Only rotate the photo, by lines that are found in it
    [vertical] Make walls and other vertical lines parallel, by lines that are found in it
   *[full] Make vertical and horizontal lines parallel, by lines that are found in it
}
develop-crop-draw-lines = Draw lines
# The previous Rust line-continuation literal is byte-identical here.
develop-crop-draw-lines-hint = Draw along edges that should be vertical or horizontal. One line rotates the photo. Two of a kind also correct the perspective
develop-crop-remove-lines = Remove lines
develop-crop-remove-lines-hint = The photo stays as it is
develop-status-crop-line-too-strong = This line would need a correction that is too strong
develop-status-looking-for-lines = Looking for lines…
develop-status-photo-straightened = Photo straightened

# The repair tool.
develop-error-repairs-place = Failed to place repairs: { $technical-details }
develop-error-repair-move = Failed to move repair: { $technical-details }
develop-error-repair-source-move = Failed to move source: { $technical-details }
develop-error-nothing-repaired = Nothing repaired: { $technical-details }
develop-error-repair-delete = Failed to delete repair: { $technical-details }
develop-status-repair-deleted = Deleted repair
develop-error-repair-change = Failed to change repair: { $technical-details }
# { $number } is the raw 1-based index of the selected repair, { $count } the
# raw total number of repairs.
develop-repair-selected = Repair { $number } of { $count }
develop-repair-new = New repairs
# { $kind } is a stable select key ("heal"/"clone"/"red-eye").
develop-repair-kind-name = { $kind ->
    [heal] Heal
    [clone] Clone
   *[red-eye] Red eye
}
develop-repair-kind-hint = { $kind ->
    [heal] Use the structure of another part, with the color and brightness around the spot
    [clone] Copy another part as it is
   *[red-eye] Make a red pupil dark. Everything else in the circle stays
}
develop-repair-size = Size
develop-repair-softness = Softness
develop-repair-other-source = Other source
develop-repair-other-source-hint = Use another part of the photo. You can also drag the white circle
# Combined with its shortcut by shortcut-hint, like the toolbar hints.
develop-repair-delete-hint = Delete this repair
develop-repair-delete-all = Delete all
develop-error-repairs-delete = Failed to delete repairs: { $technical-details }
# { $count } is the raw number of deleted repairs. The previous English used
# the plural for every count, also for one; that output stays byte-identical.
develop-status-repairs-deleted = Deleted { $count } repairs
develop-repair-note = Repairs change the photo below all layers and adjustments.

# The repair search.
develop-repair-search-dust = Dust
develop-repair-search-sensitivity = Sensitivity
develop-repair-search-dust-hint = Repair small dark spots on smooth areas, for example in the sky
develop-repair-search-find-dust = Find dust
develop-repair-search-skin = Skin
# The previous Rust line-continuation literal is byte-identical here.
develop-repair-search-blemishes-hint = Repair pimples and small spots on faces. Dark moles stay. Click on a circle to change or delete a repair
develop-repair-search-find-blemishes = Find blemishes
develop-repair-search-eyes = Eyes
develop-repair-search-red-eyes-hint = Make pupils dark that are red from a flash. To correct one by hand, choose Red eye above and click on it
develop-repair-search-find-red-eyes = Find red eyes
develop-repair-search-hair = Hair
develop-repair-search-stray-hairs-hint = Repair single hairs in front of the background around heads. Click on a line to change or delete a repair
develop-repair-search-find-stray-hairs = Find stray hairs
develop-repair-search-all = All repairs
develop-repair-search-copy = Copy
develop-repair-search-copy-hint = For other photos with the same dust. To paste into several photos, select them in the Library and right-click one of them
develop-repair-search-paste = Paste
develop-repair-search-paste-hint = Repair the same places of the camera sensor in this photo
develop-status-looking-for-dust = Looking for dust…
develop-status-looking-for-blemishes = Looking for blemishes…
develop-status-looking-for-red-eyes = Looking for red eyes…
develop-status-looking-for-stray-hairs = Looking for stray hairs…
develop-status-pasting-repairs = Pasting repairs…
develop-status-no-repairs-to-copy = Nothing to copy. Red eyes are at another place in other photos
# { $count } is the raw number of copied repairs.
develop-status-repairs-copied = { $count ->
    [one] Copied { $count } repair
   *[other] Copied { $count } repairs
}
develop-error-repairs-find = Failed to find repairs: { $technical-details }
# The search results are complete messages with raw numeric arguments, so a
# cached status renders again in another catalog. { $outside } is the raw
# number of found repairs without a source; the previous English used no noun
# for it, and that stays byte-identical.
develop-status-no-red-eyes-found = No red eyes found
develop-status-no-red-eyes-found-with-outside = No red eyes found. { $outside } did not fit into this photo
develop-status-nothing-new-to-repair = Nothing new to repair
develop-status-nothing-new-to-repair-with-outside = Nothing new to repair. { $outside } did not fit into this photo
develop-status-repairs-added = { $count ->
    [one] Added { $count } repair
   *[other] Added { $count } repairs
}
develop-status-repairs-added-with-outside = { $count ->
    [one] Added { $count } repair. { $outside } did not fit into this photo
   *[other] Added { $count } repairs. { $outside } did not fit into this photo
}
# { $count } is the raw number of photos to repair.
develop-status-repairing-photos = { $count ->
    [one] Repairing { $count } photo…
   *[other] Repairing { $count } photos…
}
# Shared by pasting into the open photo and into library photos.
develop-error-repairs-paste = Failed to paste repairs: { $technical-details }
# The copy report for library photos. { $changed } is the raw number of
# changed photos, { $outside } of repairs without a source, { $failed } of
# failed photos. Each combination is a complete message; the previous English
# assembled them from fragments.
develop-status-repairs-pasted = { $changed ->
    [one] Repaired { $changed } photo
   *[other] Repaired { $changed } photos
}
develop-status-repairs-pasted-with-outside = { $changed ->
    [one] Repaired { $changed } photo
   *[other] Repaired { $changed } photos
}. { $outside ->
    [one] { $outside } repair
   *[other] { $outside } repairs
} did not fit
develop-status-repairs-pasted-with-failed = { $changed ->
    [one] Repaired { $changed } photo
   *[other] Repaired { $changed } photos
}. { $failed ->
    [one] { $failed } photo
   *[other] { $failed } photos
} failed
develop-status-repairs-pasted-with-outside-and-failed = { $changed ->
    [one] Repaired { $changed } photo
   *[other] Repaired { $changed } photos
}. { $outside ->
    [one] { $outside } repair
   *[other] { $outside } repairs
} did not fit. { $failed ->
    [one] { $failed } photo
   *[other] { $failed } photos
} failed

# The canvas and its zoom. { $kind } is a stable select key ("fit"/"scale");
# { $percent } is the raw numeric readout, formatted in Rust ("{:.0}") so it
# stays byte-identical; the catalog supplies the wording around it.
develop-canvas-zoom = { $kind ->
    [fit] Fit { $percent }%
   *[scale] { $percent }%
}
develop-canvas-zoom-in-hint = Zoom in (scroll wheel)
develop-canvas-fit-hint = Fit to window (double-click the photo)
develop-canvas-zoom-out-hint = Zoom out (scroll wheel)
# The empty canvas reuses develop-no-photo-open for its label.
develop-canvas-choose-in-library = Choose one in the library

# The focus mode. { $name } is the raw stored filename of the shown photo.
# The separator and wording come from the catalog, not from Rust fragments.
develop-focus-opening = { $name }  ·  Opening…
# { $zoom } is the complete zoom message, formatted as a named argument.
develop-focus-zoom = { $name }  ·  { $zoom }
develop-focus-before = Before
develop-focus-before-hint = Show the photo without edits
develop-focus-compare-hint = Unedited left, edited right
# Combined with its shortcut by shortcut-hint, like the toolbar hints.
develop-focus-show-panels = Show the panels again
# { $hint } is the complete shortcut hint, formatted as a named argument; the
# previous Rust concatenation appended " or Esc" to it.
develop-focus-exit = Exit
develop-focus-exit-hint = { $hint } or Esc

# The focus points.
develop-focus-points-name = Focus points
develop-focus-points-hint = Show where the camera focused
develop-focus-points-unavailable = The camera stored no focus points in this photo

# The camera JPEG.
develop-camera-jpeg-name = Camera JPEG
develop-camera-jpeg-hint = Show the JPEG that the camera made, without your edits
develop-camera-jpeg-opening = Opening the JPEG…
develop-error-camera-jpeg-cannot-show = The JPEG cannot be shown: { $technical-details }
develop-error-camera-jpeg-show = Failed to show the JPEG: { $technical-details }

# The loupe. The "100%" corner label is a pure numeric readout and stays raw.
develop-loupe-hint = Drag to see another part, or click the photo
develop-error-loupe-update = Failed to update the 100% view: { $technical-details }

# The filmstrip. All counts and dimensions are raw numbers.
develop-filmstrip-empty = The library shows no photos
# { $position } is the raw 1-based position, { $count } the raw number of photos.
develop-filmstrip-position = { $position } of { $count }
# { $name } is the raw filename, { $variant } the raw copy number.
develop-filmstrip-variant = { $name }, copy { $variant }
# { $cropped } is a stable select key ("cropped"/"neutral"); { $width } and
# { $height } are the raw pixel dimensions.
develop-filmstrip-size = { $cropped ->
    [cropped] { $width } × { $height }, cropped
   *[neutral] { $width } × { $height }
}

# The Develop tool bar. { $tool } is a stable select key of the button name.
# Names with their own messages reuse them: People (develop-people-name),
# Before (develop-focus-before), Compare (library-compare), Undo and Redo
# (library-undo, library-redo).
develop-tool-name = { $tool ->
    [cursor] Cursor
    [repair] Repair
    [gray] Gray
    [brush] Brush
    [linear] Linear
    [radial] Radial
    [brightness] Brightness
    [color] Color
    [wheel] Wheel
    [subject] Subject
    [dodge] Dodge
    [sky] Sky
   *[filmstrip] Filmstrip
}
# Plain help messages, combined with their shortcut by shortcut-hint.
develop-tool-cursor-help = Select layers and drag mask handles
develop-tool-repair-help = Remove dust, blemishes, and thin lines
develop-tool-grey-help = Click on something that should be neutral gray to set the white balance
develop-tool-dodge-help = Dodge and burn: paint parts of the photo lighter or darker, little by little
develop-tool-compare-hint = Split view: unedited left, edited right. Drag the divider
develop-tool-filmstrip-hint = Show the photos of the library below
develop-tool-export-hint = Add the open photo to the export queue
develop-tool-export-name = Export
develop-tool-mask-name = Mask
develop-tool-people-select-label = Select
# Help messages with the mask suffix. { $command } is the raw formatted COMMAND
# modifier; { $shortcut } is the raw formatted key of the action. The bound and
# unbound variants are separate complete messages, so no prelocalized fragment
# is passed into another sentence. The line break after the first line is part
# of the message, byte-identical to the previous Rust "\n".
develop-tool-brush-help = Paint the area that a layer changes ({ $shortcut }).
    Adds to the mask of the selected layer. If the background is selected, it creates a layer ({ $command }+Z removes it).
develop-tool-brush-help-no-shortcut = Paint the area that a layer changes.
    Adds to the mask of the selected layer. If the background is selected, it creates a layer ({ $command }+Z removes it).
develop-tool-linear-help = Drag on the photo for a gradient from one side to another.
    Adds to the mask of the selected layer. If the background is selected, it creates a layer ({ $command }+Z removes it).
develop-tool-radial-help = Drag on the photo for a round gradient.
    Adds to the mask of the selected layer. If the background is selected, it creates a layer ({ $command }+Z removes it).
develop-tool-brightness-help = Click on the photo to select everything with that brightness.
    Adds to the mask of the selected layer. If the background is selected, it creates a layer ({ $command }+Z removes it).
develop-tool-color-help = Click on the photo to select everything with that color.
    Adds to the mask of the selected layer. If the background is selected, it creates a layer ({ $command }+Z removes it).
develop-tool-wheel-help = Select a range of colors in a color wheel.
    Adds to the mask of the selected layer. If the background is selected, it creates a layer ({ $command }+Z removes it).
develop-tool-subject-help = Draw a box around something to select it.
    Adds to the mask of the selected layer. If the background is selected, it creates a layer ({ $command }+Z removes it).
develop-tool-sky-help = Select the sky, without its reflections.
    Adds to the mask of the selected layer. If the background is selected, it creates a layer ({ $command }+Z removes it).
develop-tool-people-help = Retouch people, or select their hair, skin, eyes, or other parts.
    Selecting adds to the mask of the selected layer. If the background is selected, it creates a layer ({ $command }+Z removes it).
develop-tool-mask-help = Color the mask of the selected layer red ({ $shortcut }).
    Layers without any changes always show it.
develop-tool-mask-help-no-shortcut = Color the mask of the selected layer red.
    Layers without any changes always show it.

# Print module. Product names, printer names, paper and photo size names,
# units, and symbolic glyphs are not translated.
print-no-photos = Select photos in the Library or open one in Develop to print.
print-photos-not-loaded = Could not load the selected photos.
print-photos-to-print = Photos to print:
print-photos-missing = { $count ->
    [one] { $count } photo could not be loaded and will not be printed
   *[other] { $count } photos could not be loaded and will not be printed
}
print-photo-number = Photo { $number }
print-save-as-pdf = Save as PDF…
print-print = Print
print-presets-title = Presets
print-my-presets = My presets
print-save-as-preset = Save as preset…
print-save-as-preset-hint = Save the current settings to use them again
# { $name } is the raw preset name.
status-print-preset-deleted = Deleted the print preset "{ $name }"
error-print-presets-save = Failed to save presets: { $technical-details }
status-print-preset-saved = Saved the print preset "{ $name }"
print-preset-new-name = New name of "{ $name }"
print-preset-name-label = Name of the preset
print-preset-name-taken = Another preset has this name
status-print-preset-renamed = Renamed the print preset to "{ $name }"
print-printer = Printer
print-no-printers = No printers found. Save as PDF instead.
print-choose-printer = Choose a printer
print-printer-default = { $name } (default)
print-copies = Copies:
print-layout = Layout
print-template = Template
print-layout-template = { $template ->
    [single-image] Single Image
    [contact-sheet] Contact Sheet
   *[picture-package] Picture Package
}
print-rotate-to-fit = Rotate to fit
# What is printed below each photo.
print-caption = Text below
print-caption-value = { $text ->
   *[none] None
    [title] Title
    [caption] Caption
    [file-name] File name
}
print-caption-size-prefix = { "Size: " }
print-caption-missing = { $count ->
    [one] { $count } photo does not have this text
   *[other] { $count } photos do not have this text
}
print-caption-no-room = { $count ->
    [one] The text of { $count } photo is too large for the page and is left out
   *[other] The texts of { $count } photos are too large for the page and are left out
}
print-caption-unknown-characters = { $count ->
    [one] The text of { $count } photo has characters that cannot be printed. They are left out.
   *[other] The texts of { $count } photos have characters that cannot be printed. They are left out.
}
print-alignment = Alignment
print-alignment-value = { $alignment ->
   *[center] Center
    [top-left] Top left
}
# Widget prefixes keep their trailing space inside a string literal.
print-rows-prefix = { "Rows: " }
print-columns-prefix = { "Columns: " }
print-spacing-prefix = { "Spacing: " }
print-cells = Cells:
print-cell-size = { $width }×{ $height } mm
print-add-cell = + Add cell
print-page = Page
print-paper = Paper
print-paper-custom = Custom
print-paper-width-prefix = { "Width: " }
print-paper-height-prefix = { "Height: " }
print-orientation = Orientation
print-orientation-value = { $orientation ->
   *[portrait] Portrait
    [landscape] Landscape
}
print-margins = Margins (mm):
print-margin-side = { $side ->
    [top] { "T " }
    [right] { "R " }
    [bottom] { "B " }
   *[left] { "L " }
}
print-output = Output
print-dpi-prefix = { "DPI: " }
print-colors = Colors
print-colors-hint = Keep sRGB if the printer takes care of the colors. With a profile, turn off the color correction of the printer.
print-profile-hint = Use an ICC file for your printer and paper
error-print-cmyk-profile = This profile is for CMYK. Printing needs one for RGB
print-sharpening = Sharpening
print-sharpening-value = { $preset ->
    [none] None
    [print-glossy] Print glossy
    [print-matte] Print matte
   *[screen] Screen
}
print-sharpening-amount = Amount
print-nothing-to-preview = Nothing to preview.
print-page-of = Page { $current } of { $total }
print-guides = Guides
print-choose-printer-first = Choose a printer first.
print-printer-gone = The printer is gone. Choose another.
print-file-filter-pdf = PDF
print-preset-changed-label = { "* " }{ $name }
print-preset-update = Update with current settings
print-preset-rename-menu = Rename…
print-preset-changed-hint = The settings changed since. Click to use the preset again.
print-preset-apply-hint = Click to apply this preset

# Export module. Format and color space names, paths, and units are not translated.
export-format-dng = DNG (copy original)
export-format-unknown = Unknown
export-overwrite-policy = { $policy ->
   *[ask] Ask
    [rename] Rename
    [skip] Skip
    [overwrite] Overwrite
}
export-status-wait-finished = Wait until the current export is finished, or stop it
export-status-dropped = { $count ->
    [one] { $count } photo from before, without a file yet: not queued any more
   *[other] { $count } photos from before, without a file yet: not queued any more
}
export-status-preset-missing = The export preset "{ $name }" of the project does not exist any more
# { $filename } is raw. { $copy-kind } is zero or nonzero and gates the raw
# { $copy } variant number. { $project-kind } is same or different.
export-status-queued = { $filename }{ $copy-kind ->
    [zero] { "" }
   *[nonzero] , copy { $copy }
} added to the export queue: { $count ->
    [one] { $count } photo
   *[other] { $count } photos
}{ $project-kind ->
    [same] { "" }
    [folder] . The project of the first photo decides the folder and the watermark
   *[different] . The project of the first photo decides the watermark
}
export-status-queued-already = { $filename }{ $copy-kind ->
    [zero] { "" }
   *[nonzero] , copy { $copy }
} is in the export queue already
export-status-left-over = { $count ->
    [one] { $count } photo left from the last export. Clear the queue to export others
   *[other] { $count } photos left from the last export. Clear the queue to export others
}
export-queue-header = { $count ->
    [one] { $count } photo queued
   *[other] { $count } photos queued
}
export-queue-clear = Clear
export-queue-empty = No photos queued. Choose Export in Develop or the Library.
export-queue-remove-hint = Remove from the queue. The photo stays in the library
export-queue-photo-label-copy = { $filename }, copy { $number }
export-action-publish = Publish…
export-action-export-and-publish = Export and publish…
export-action-publish-hint = Asks for the gallery and what visitors may do first
export-action-not-ready-hint = Queue photos and choose where to save them first
export-action-export = Export
export-action-export-hint = Export the queued photos
# { $count } is how many queued photos have Content Credentials.
# DNG exports are copies and keep them, so they get no warning.
export-credentials-lost = { $count ->
    [one] This export does not keep the Content Credentials of one photo
   *[other] This export does not keep the Content Credentials of { $count } photos
}
export-camera-jpeg = Camera JPEG of RAW+JPEG pairs
export-camera-jpeg-publish-hint = Publishes the JPEG that the camera made, without your edits
export-camera-jpeg-hint = Exports the JPEG that the camera made, without your edits, but with all settings below. Other photos are exported as usual.
export-camera-jpeg-disabled-hint = Copies of the original are always the RAW file
export-watermark = Watermark
export-file = File
export-format = Format
export-quality = Quality
export-lossless = Lossless
export-lossless-hint = Keeps every pixel as it is. The files are much larger
export-bit-depth = Bit depth
export-bit-depth-value = { $depth ->
    [bits-8] 8 bits
   *[bits-16] 16 bits
}
export-hdr-color-space-hint = Color space: Rec. 2020, 10 bits
export-hdr-jpeg-hint = The file also contains the usual photo, so it looks right everywhere. Apps and screens with HDR show the brighter highlights (Ultra HDR, ISO 21496-1).
export-hdr-avif-hint = The file only contains the brighter photo (HDR10). Apps without HDR can show it too dark or too bright. JPEG files look right everywhere.
export-hdr = HDR: highlights brighter than white
export-hdr-disabled-hint = Choose a color space instead of your own profile first
export-color-space = Color space
export-profile = Profile…
export-profile-hint = Use an ICC file for RGB or CMYK, for example the one of your print lab.
export-intent = Intent
export-intent-hint = What happens to colors that cannot be printed. Perceptual compresses all colors to make room for them, and relative colorimetric only cuts them off. Profiles without tables always do the latter.
export-status-cmyk-profile = This profile is for CMYK. It works with JPEG and TIFF files
error-export-profile = The profile cannot be used: { $technical-details }
export-size = Size
export-resize = Resize
export-enlarge-hint = Photos that are smaller than the chosen size get new details from a network on this computer, up to four times the width. Takes seconds for each photo with a graphics card, and minutes without one
export-enlarge-no-size = Choose a size to enlarge photos
export-sharpen-for = Sharpen for
export-sharpen-preset = { $preset ->
    [off] Off
    [screen] Screen
    [print-glossy] Print glossy
   *[print-matte] Print matte
}
export-amount = Amount
export-metadata = Metadata
export-metadata-copy-hint = A copy of the original keeps all of its metadata, including custom fields and location. Export metadata choices are not applied.
error-export-metadata-fields = Failed to list custom metadata fields: { $technical-details }
export-metadata-include = Include
export-metadata-choice = { $choice ->
   *[all] All
    [none] None
    [custom] Custom
}
export-metadata-camera = Camera, exposure, and date
export-metadata-location = Location (GPS)
export-metadata-description = Title and caption
export-metadata-comments = Comments
export-metadata-copyright = Copyright and creator
export-metadata-keywords = Keywords
export-metadata-rating = Rating and color label
export-metadata-edits = Edits of Lumenark
export-metadata-edits-hint = Others could see how you edited the photo
export-metadata-custom-fields = Custom metadata fields
export-metadata-no-custom-fields = There are no custom fields yet. You can add them in Settings, on the page Metadata.
export-metadata-select-all = Select all
export-metadata-select-none = Select none
export-watermark-copy-hint = A copy of the original has no watermark.
export-watermark-project-hint = The project of these photos has its own watermark, which is used instead.
export-save-to = Save to
export-destination = { $destination ->
    [folder] One folder
    [library-folders] Folders like in the Library
   *[originals] Next to the originals
}
export-destination-library-folders-hint = Each photo goes into a folder like its virtual one, inside of the chosen folder. A photo in several virtual folders is exported once.
export-destination-originals-hint = Each photo goes into the folder of its original. Files there are never replaced.
export-if-file-exists = If the file exists
export-folder = Folder
export-choose-folder = Choose…
export-no-folder-chosen = No folder chosen
export-only-for-project = Only for these photos, because their project has its own folder on disk.
# { $kind } is full, long-edge, width, height, or percent. { $pixels } and
# { $percent } are raw numbers; the unused one is 0.
export-resize-label = { $kind ->
    [full] Full resolution
    [long-edge] Long edge { $pixels } px
    [width] Width { $pixels } px
    [height] Height { $pixels } px
   *[percent] { $percent }% of the size
}
export-resize-megapixels = { $megapixels } MP
export-own-size-long-edge = Long edge…
export-own-size-width = Width…
export-own-size-height = Height…
export-own-size-megapixels = Megapixels…
export-own-size-percent = Percentage…
export-resize-drag-hint-enlarged = Click to enter a number, or drag. Smaller photos are enlarged with AI
export-resize-drag-hint-not-enlarged = Click to enter a number, or drag. Smaller photos are not enlarged

# Export run: photo states, progress, summaries, and errors. Paths and stored
# failure reasons are raw data and are not translated.
export-state-waiting = Waiting
export-state-not-exported = Not exported
export-state-stopped-hint = The export was stopped
export-state-exporting = Exporting…
export-state-exported = Exported
export-state-skipped-hint = The file exists: { $path }
export-state-skipped = Skipped
export-state-failed = Failed
export-status-exported-file = Exported: { $path }
export-status-skipped-file = Not exported, file exists: { $path }
# { $start } is stopped or finished. Each *-kind is zero or nonzero and gates
# its raw count argument.
export-status-summary = { $start ->
    [stopped] Export stopped
   *[finished] Export finished
}: { $written } exported{ $skipped-kind ->
    [zero] { "" }
   *[nonzero] , { $skipped } skipped
}{ $failed-kind ->
    [zero] { "" }
   *[nonzero] , { $failed } failed
}{ $remaining-kind ->
    [zero] { "" }
   *[nonzero] , { $remaining } not exported
}
# Like export-status-summary, repeated with the Content Credentials that the
# export did not keep. { $credentials } is how many photos had them; the
# parenthetical count needs no plural.
# { $credentials-kind } is zero or nonzero and gates the clause.
export-status-summary-credentials-lost = { $start ->
    [stopped] Export stopped
   *[finished] Export finished
}: { $written } exported{ $skipped-kind ->
    [zero] { "" }
   *[nonzero] , { $skipped } skipped
}{ $failed-kind ->
    [zero] { "" }
   *[nonzero] , { $failed } failed
}{ $remaining-kind ->
    [zero] { "" }
   *[nonzero] , { $remaining } not exported
}{ $credentials-kind ->
    [zero] { "" }
   *[nonzero] , Content Credentials not kept ({ $credentials })
}
export-progress-photos = { $done } of { $total }
export-progress-enlarging = { $done } of { $total }, enlarging { $percent }%
error-export-failed = Export failed: { $technical-details }
error-export-folder-missing = Export failed: the folder { $path } was not found. Connect its drive or choose another
export-status-exporting = { $count ->
    [one] Exporting { $count } photo…
   *[other] Exporting { $count } photos…
}
export-stopping = Stopping…
export-stop = Stop export
export-show = Show
export-continue = Continue export
export-continue-hint = Export the rest with the same settings and names
export-left-to-export = { $count ->
    [one] { $count } photo left to export
   *[other] { $count } photos left to export
}
error-export-queue-save = Failed to keep the export queue: { $technical-details }
export-stopping-after-current = Stopping after the current photo…
export-cancel-hint = Stop after the current photo, or while it is enlarged. Files that are exported already stay
export-retry-failed = Retry { $count } failed
export-retry-remaining = Export the remaining { $count }
export-retry-hint = Leaves out the photos that are finished. Uses the settings above

# Export presets. Preset names, watermark text, and folder paths are raw data.
export-preset-summary-camera-jpeg = JPEG of RAW+JPEG pairs
export-preset-summary-enlarges = Smaller photos are enlarged with AI
export-preset-summary-watermark = Watermark: { $text }
export-preset-summary-destination = { $destination ->
    [folder] Save to: One folder
    [library-folders] Save to: Folders like in the Library
   *[originals] Save to: Next to the originals
}
export-preset-summary-folder = Folder: { $folder }
# Service-owned built-in Export presets use stable owner-side kinds. The raw
# persisted names and descriptions are not these display messages.
export-builtin-preset-name = { $preset ->
    [original] Original
    [instagram] Instagram
    [web] Web
    [web-webp] Web (WebP)
    [print] Print
    [print-jpeg] Print (JPEG)
    [email] Email
   *[dng-archive] DNG (Archive)
}
export-builtin-preset-description = { $preset ->
    [original] Full resolution, minimal compression
    [instagram] 1080px JPEG, optimized for social media
    [web] 2048px JPEG for web galleries
    [web-webp] 2048px WebP for modern browsers
    [print] Full-resolution 16-bit TIFF in Adobe RGB
    [print-jpeg] Full-resolution JPEG q95 in Adobe RGB
    [email] 1024px JPEG for sharing
   *[dng-archive] Copy the original RAW file as DNG
}
export-presets-title = Presets
export-my-presets = My presets
export-no-presets = None yet. Choose the settings on the right and save them.
export-save-as-preset = Save as preset…
export-save-as-preset-hint = Save the settings on the right to use them again
status-export-preset-deleted = Deleted the export preset "{ $name }"
error-export-presets-save = Failed to save presets: { $technical-details }
status-export-preset-saved = Saved the export preset "{ $name }"
export-preset-new-name = New name of "{ $name }"
export-preset-name-label = Name of the preset
export-preset-destination-hover = { $destination ->
    [folder] One folder
    [library-folders] Folders like in the Library
   *[originals] Next to the originals
}: { $folder }
export-preset-include-destination = Include where to save
export-preset-name-taken = Another preset has this name
status-export-preset-renamed = Renamed the export preset to "{ $name }"
error-export-preset-rename = Failed to rename the preset: { $technical-details }
export-preset-update = Update with current settings
export-preset-rename-menu = Rename…
export-preset-changed-label = { "* " }{ $name }
export-preset-changed-hint = The settings changed since. Click to use the preset again.

# Galleries and publishing. Gallery names, Hub addresses, links, dates, and
# watermark text are raw data and are not translated.
gallery-link-end = { $end ->
    [week] In 7 days
    [month] In 30 days
    [three-months] In 90 days
    [year] In a year
   *[date] On a date
}
gallery-visitors-may = Visitors may
gallery-rights = { $rights ->
   *[view] View
    [comment] Comment
    [comment-and-rate] Comment and rate
}
gallery-rights-view-hint = See the photos. Nobody can edit them.
gallery-rights-comment-hint = See the photos and write comments. Nobody can edit them.
gallery-rights-comment-and-rate-hint = See the photos, write comments, and give stars and color marks. Nobody can edit them.
gallery-bring-back = Bring back into Lumenark
gallery-bring-back-comments = Comments
gallery-bring-back-comments-disabled = Visitors may not comment
gallery-bring-back-ratings = Stars and colors
gallery-bring-back-ratings-disabled = Visitors may not rate
gallery-link-ends = The link ends
# The order of year, month, and day must stay.
gallery-date-hint = YYYY-MM-DD
gallery-date-invalid = Enter a day in the future, like 2027-01-31
gallery-publish-heading = { $count ->
    [one] Publish { $count } photo
   *[other] Publish { $count } photos
}
gallery-watermark-value = “{ $text }”
gallery-watermark-none = None. Visitors can download the pictures without one
gallery-publish = Publish
gallery-publish-disabled-hint = Enter a name and the end of the link first
gallery-section = Gallery
gallery-new-gallery = New gallery
gallery-name = Name
gallery-name-hint = Visitors see it
gallery-send-with = Send with the photos
gallery-send-with-hint = Everything else stays on this computer. This cannot be changed later.
gallery-metadata-title = Title
gallery-metadata-caption = Caption
gallery-metadata-capture-time = Capture time
gallery-metadata-camera = Camera and exposure
gallery-metadata-copyright = Creator and copyright
gallery-metadata-copyright-hint = Inside of the pictures. The gallery does not show it
gallery-metadata-location = Location
gallery-metadata-location-hint = Visitors can see where the photos were taken
# { $rights } is a stable key: view, comment, or comment-and-rate. { $end } is
# the raw formatted end date.
gallery-existing-terms = Visitors may: { $rights ->
    [view] View
    [comment] Comment
   *[comment-and-rate] Comment and rate
}. The link ends on { $end }.
gallery-existing-location-shown = This gallery shows the location of its photos.
gallery-existing-location-not-shown = This gallery does not show the location of its photos.
gallery-existing-photos-hint = Photos that are in this gallery already get their new picture and keep the comments. Titles and other metadata stay as they were published.
gallery-estimate-now = You can go on working while the photos are sent.
gallery-estimate-minutes = { $minutes ->
    [one] This takes about a minute if the Hub has the usual limit of requests. You can go on working, and close Lumenark. It continues at the next start.
   *[other] This takes about { $minutes } minutes if the Hub has the usual limit of requests. You can go on working, and close Lumenark. It continues at the next start.
}
gallery-export-to = Export to
gallery-export-to-choice = { $choice ->
   *[files] Files
    [gallery] Gallery
    [both] Both
}
gallery-show-galleries = Show galleries
gallery-pictures = Gallery pictures
gallery-colors-hint = Colors are sRGB. Originals are never sent to a gallery.
gallery-status-watermark-location = The watermark is in the Export module on the right
error-gallery-edits-save = The photos were not published, because edits cannot be saved: { $technical-details }
gallery-status-connect-hub = Connect to a Lumenark Hub first
error-gallery-publish = The photos were not published: { $technical-details }
status-gallery-added = { $count ->
    [one] { $count } photo
   *[other] { $count } photos
} added to the gallery “{ $name }”

# Gallery window. Dates and server addresses are raw data.
gallery-state-publishing = { $count ->
    [one] Publishing, { $count } photo left
   *[other] Publishing, { $count } photos left
}
gallery-state-not-finished = Not finished
gallery-state-ended = The link was ended
gallery-state-link-ended-on = The link ended on { $end }
gallery-state-link-works-until = The link works until { $end }
# { $photos } and { $feedback } are raw counts. { $rights } is a stable key:
# view, comment, or comment-and-rate. { $feedback-kind } is zero or nonzero.
gallery-row-summary = { $photos ->
    [one] { $photos } photo
   *[other] { $photos } photos
} · Visitors may: { $rights ->
    [view] View
    [comment] Comment
   *[comment-and-rate] Comment and rate
}{ $feedback-kind ->
    [zero] { "" }
   *[nonzero] { " · " }{ $feedback ->
        [one] One comment or rating
       *[other] { $feedback } comments and ratings
    }
}
gallery-copy-link = Copy link
gallery-open = Open
gallery-stop-publishing = Stop publishing
gallery-continue = Continue
gallery-change-terms = Change…
gallery-change-terms-hint = What visitors may do, and when the link ends
gallery-change-terms-disabled-hint = Possible once the link exists
gallery-end-link = End link…
gallery-give-up = Give up…
gallery-hide-photos = Hide photos
gallery-photos = Photos
gallery-retry-failed = Retry { $count } failed
gallery-retry-hint = Uses the current edits
gallery-take-out = Take out…
gallery-take-out-disabled-hint = Stop publishing first
gallery-status-ended = The gallery was ended. Visitors cannot open it any more
error-gallery-store-change = Failed to store a change of a gallery: { $technical-details }
gallery-window-title = Galleries
gallery-no-galleries = No galleries yet.
gallery-no-galleries-hint = Choose “Gallery” in the Export module to publish photos.
gallery-on-server = On { $server }
gallery-other-computers = From other computers
gallery-other-computers-hint = Their names, links, and photos are only known there.
gallery-share-dates = Created on { $created }, ends on { $ends }
gallery-question-end-title = End “{ $name }”?
gallery-question-end-body = Visitors cannot open the gallery any more. This cannot be undone, but you can publish the photos again with a new link.
gallery-question-end-accept = End
gallery-question-end-share-title = End this link?
gallery-question-end-share-body = Visitors cannot open the gallery any more. This cannot be undone.
gallery-question-end-share-accept = End link
gallery-question-take-out-title = Take this photo out of the gallery?
gallery-question-take-out-body = Visitors do not see it any more. The photo stays in your library.
gallery-question-take-out-accept = Take out
gallery-change-title = Change the gallery

# Publishing notices, progress, and errors. Gallery names and Hub reasons are
# raw data.
publishing-notice-published = “{ $name }” is published
publishing-notice-not-finished = “{ $name }” is not finished
error-galleries-read = Failed to read the galleries: { $technical-details }
error-gallery-read = Failed to read a gallery: { $technical-details }
error-publishing-failed = Publishing failed: { $technical-details }
error-publishing-stop = Failed to stop publishing: { $technical-details }
error-publishing-pause-backup = Failed to pause the galleries of the backup: { $technical-details }
publishing-stop-hint = You can continue later, under “Galleries” in the menu
publishing-progress = { $done } of { $total }
publishing-continues-in = Continues in { $seconds } s
publishing-publishing = Publishing
publishing-hide-message = Hide this message

# Shared shell controls and Settings child pages in this increment.
action-reset = Reset
action-export = Export…
action-import = Import…
# { $name } is the freshly rendered section title, not a cached fragment.
section-reset-hint = Undo the changes in { $name }
settings-name-label = Name

# Appearance and theme settings. Theme names, paths, and file values are raw data.
theme-title = Theme
theme-save-as = Save as…
theme-save-as-hint = Save the current look under a name
# { $name } is the raw built-in or user theme name.
theme-reset-hint = Go back to “{ $name }”
theme-update = Update
# { $name } is the raw built-in or user theme name.
theme-update-hint = Save the current look in “{ $name }”
theme-rename = Rename…
theme-delete-hint = The current look stays
theme-export-hint = Save the current look as a file for another computer
theme-import-hint = Add a theme from a file, and use it
theme-name-hint = Name
theme-save-anyway = Save anyway
theme-name-disabled-hint = Choose a name that no other theme has
theme-faint-warning = ⚠ Some text is too faint to read easily. See the list below.
# { $name } is the raw built-in or user theme name.
status-theme-saved = Saved the theme “{ $name }”
# { $name } is the raw new theme name.
status-theme-renamed = Renamed the theme to “{ $name }”
# { $name } is the raw deleted theme name.
status-theme-deleted = Deleted the theme “{ $name }”
error-themes-save = Failed to save the themes: { $technical-details }
# { $path } is the raw export destination.
status-theme-exported = Exported to { $path }
error-theme-export = Failed to export the theme: { $technical-details }
error-theme-import = Failed to import the theme: { $technical-details }
# { $name } is the raw imported theme name.
status-theme-imported = Imported the theme “{ $name }”
theme-file-filter = Themes
theme-accent-color = Accent color
theme-choose-color-hint = Choose any color
theme-other-color = Other
theme-around-photo = Around the photo
theme-around-photo-hint = Only gray, because a tint would change how you see the colors
theme-spacing = Spacing
# { $density } is a stable select key, not display text.
theme-density = { $density ->
    [comfortable] Comfortable
   *[compact] Compact
}
theme-text-size = Text size
# { $size } is the raw base-10 percentage, without locale-specific grouping.
theme-text-size-value = { $size } %
# { $key } is the technical platform modifier token.
theme-text-size-shortcut = Or press { $key } with +, −, or 0
theme-legibility = Legibility
# { $ratio } is pre-rounded by the app to preserve the legacy display exactly.
theme-contrast-ratio = { $ratio } to 1
theme-contrast-good = Good
theme-contrast-too-faint = ⚠ Too faint
theme-contrast-minimum = The contrast should be at least 4.5 to 1.
# { $accent } is a stable service descriptor key, not display text.
theme-accent-name = { $accent ->
    [orange] Orange
    [yellow] Yellow
    [green] Green
    [teal] Teal
    [blue] Blue
    [violet] Violet
   *[pink] Pink
}
# { $gray } is a stable app descriptor key, not display text.
theme-gray-name = { $gray ->
    [black] Black
    [near-black] Near black
    [dark-gray] Dark gray
    [middle-gray] Middle gray
    [light-gray] Light gray
   *[white] White
}
# { $contrast } is a stable service descriptor key, not display text.
theme-contrast-name = { $contrast ->
    [text-on-panels] Text on panels
    [secondary-text-on-panels] Secondary text on panels
    [accent-on-panels] Accent color on panels
   *[text-on-accent] Text on the accent color
}

# Custom metadata fields and templates. Names, namespaces, and values are raw data.
custom-fields-description = Fields for information that has no other place, such as a client or a job number. Fill them in next to the photos in the Library. They are also part of XMP sidecars, and of exports with all metadata.
custom-fields-library-unavailable = The library is not available.
custom-field-new-name-hint = Name of a new field
custom-field-delete-hint = Delete this field
custom-field-delete-disabled-hint = Photos or templates use this field, or did once. You can only rename it.
custom-field-not-used = Not used
# { $source } is the raw field namespace.
custom-field-not-used-from-source = Not used, from { $source }
# { $count } is numeric and { $source } is the raw field namespace.
custom-field-used-from-source = { $count ->
    [one] { $count } photo
   *[other] { $count } photos
}, from { $source }
# { $id } is the raw stable custom-field identifier in a diagnostic.
error-custom-field-not-found = Custom field not found in catalog: { $id }
# { $id } is the raw stable custom-field identifier in a diagnostic.
error-custom-field-in-use = Custom field is still used by values or templates: { $id }
# { $id } is the raw stable custom-template identifier in a diagnostic.
error-custom-template-not-found = Custom metadata template not found in catalog: { $id }
# { $name } is the raw conflicting custom-metadata name.
error-custom-metadata-name-exists = The custom metadata name { $name } is already used here
# Raw inner diagnostic from the structured invalid-metadata variant.
error-custom-metadata-invalid = Invalid custom metadata: { $technical-details }
# Compatibility for an unstructured error; the complete value is raw details.
error-custom-metadata-raw = { $technical-details }
custom-templates-description = Texts that are often the same, such as those for one client. Use a template next to the photos in the Library, or when you import photos. It never replaces a value.
custom-templates-add-field-first = Add a custom field first.
custom-template-name-hint = Client X
custom-template-value-hint = Not filled in
custom-template-save = Save template
custom-template-save-disabled-hint = Enter a name, and a text for at least one field
custom-template-edit = Edit…
custom-template-edit-hint = Change this template. Photos keep their values
custom-template-delete-hint = Delete this template. Photos keep their values
custom-template-new = New template…

# Collaboration name editing. The persisted fallback attribution stays raw.
collaboration-name-description = The display name that new comments are signed with. Changing it does not change existing comments. The name is local to this user and computer; settings profiles and exported profile files do not contain it. If you connect a Lumenark Hub, others see this name there.
collaboration-name-title = Name for new comments
collaboration-save-name = Save name
collaboration-reset-os-name = Reset to OS name
collaboration-reset-os-name-hint = Use the name of this computer's user account again
status-collaboration-name-os = The name is the OS account name again
status-collaboration-name-saved = The collaboration name is saved
collaboration-name-error-empty = Invalid comment: a comment author cannot be empty
# { $max } is the raw Unicode-scalar limit from the core validation rule.
collaboration-name-error-too-long = Invalid comment: a comment author cannot exceed { $max } characters
collaboration-name-error-control = Invalid comment: a comment author contains an unsupported control character

# Shortcut settings. Action/category/context arguments are stable select keys.
# { $action } is a stable ShortcutAction key, never a translated label.
shortcut-action-name = { $action ->
    [undo] Undo
    [redo] Redo
    [copy-adjustments] Copy adjustments
    [paste-adjustments] Paste adjustments
    [new-layer] New layer
    [group-layers] Group layers
    [ungroup-layers] Ungroup layers
    [duplicate-layer] Duplicate layer
    [toggle-layer] Show or hide layer
    [brush-size-down] Brush size down
    [brush-size-up] Brush size up
    [previous-photo] Previous photo
    [next-photo] Next photo
    [show-before] Show before
    [toggle-compare] Compare before and after
    [toggle-filmstrip] Filmstrip
    [toggle-mask-overlay] Mask overlay
    [toggle-focus-points] Focus points
    [show-camera-jpeg] Camera JPEG
    [toggle-focus-mode] Focus mode
    [toggle-second-window] Second window
    [tool-cursor] Cursor tool
    [tool-crop] Crop tool
    [tool-brush] Brush tool
    [tool-dodge-burn] Dodge and burn
    [tool-repair] Repair tool
    [tool-grey] Pick neutral gray
    [show-grid] Grid
    [show-loupe] Loupe
    [compare-photos] Compare two photos
    [select-all] Select all photos
    [open-photo] Open photo
    [rating-0] Rating: no stars
    [rating-1] Rating: 1 star
    [rating-2] Rating: 2 stars
    [rating-3] Rating: 3 stars
    [rating-4] Rating: 4 stars
    [rating-5] Rating: 5 stars
    [flag-pick] Flag: pick
    [flag-reject] Flag: reject
    [flag-none] Flag: none
    [label-red] Label: red
    [label-orange] Label: orange
    [label-yellow] Label: yellow
    [label-green] Label: green
    [label-blue] Label: blue
    [label-purple] Label: purple
    [label-magenta] Label: magenta
    [capture] Take a photo with the camera
    [delete] Delete (layer, repair, or photo)
    [cancel] Cancel or close
    [import] Import photos
    [export] Export photos
   *[settings] Settings
}
# { $category } is a stable ShortcutCategory key, never a translated label.
shortcut-category-name = { $category ->
    [general] General
    [library] Library
    [rating-flags-labels] Rating, flags, and labels
    [edit] Edit
    [tools] Tools
    [layers] Layers
   *[view] View
}
# { $context } is a stable shortcut-context key.
shortcut-context = { $context ->
    [library] in Library
    [develop] in Develop
   *[everywhere] { "" }
}
shortcut-search = Search
shortcut-reset-all = Reset all
shortcut-export-hint = Save the shortcuts as a file for another computer
shortcut-same-key-hint = The same key can do different things in Library and in Develop.
shortcut-nothing-found = Nothing found
shortcut-press-key = Press a key…
shortcut-no-key = No key
shortcut-no-binding = None
shortcut-choose-key-hint = Click to choose another key
# { $names } is rendered on demand from neutral actions by complete list messages.
shortcut-conflict-also-used = Also used for { $names }
# { $binding } is a technical key token; { $names } is a freshly rendered list.
shortcut-conflict-description = { $binding } is already used for { $names }.
# { $names } is rendered on demand from neutral actions by complete list messages.
shortcut-conflict-take-hint = Then there is no key for { $names }
# { $action } is the freshly rendered action label.
shortcut-conflict-take = Use it for “{ $action }”
shortcut-choose-another-key = Choose another key
# One quoted action name; { $name } is freshly rendered, not cached.
shortcut-list-one = “{ $name }”
# Two quoted action names; both values are freshly rendered, not cached.
shortcut-list-two = “{ $first }” and “{ $second }”
# A complete recursive list message; { $rest } is rendered on demand, not cached.
shortcut-list-many = “{ $first }” and { $rest }
shortcut-file-filter = Keyboard shortcuts
# { $path } is the raw export destination.
status-shortcuts-exported = Exported to { $path }
error-shortcuts-export = Failed to export the shortcuts: { $technical-details }
status-shortcuts-imported = Imported the shortcuts
error-shortcuts-import = Failed to import the shortcuts: { $technical-details }

# Screen colors on the Settings Color page. Color-space names (sRGB, Display
# P3, Adobe RGB), ICC file names, physical screen names, and screen IDs are
# raw technical values and never translated. { $kind } is a stable app-side key.
settings-screen-colors-automatic = Automatic
settings-screen-colors-hint = The colors your screen can show
settings-screen-colors-profile-button = Profile…
settings-screen-colors-profile-hint = Use the profile of a calibrated screen (ICC file)
settings-screen-colors-each-screen = Each screen has its own choice. For another one, move the window of Lumenark there first.
settings-screen-colors-note = { $kind ->
    [from-display-p3] macOS converts the colors for each of your screens, so there is nothing to choose. It gets them in Display P3, which contains more colors than sRGB.
    [from-srgb-macos] macOS converts the colors for each of your screens, so there is nothing to choose.
    [from-srgb] HDR or automatic color management is on for this screen, so Windows converts the colors. Your own choice is used again when both are off.
    [own-choice] This is your own choice, whatever is set in the system.
    [probably-from-srgb] Your desktop converts the colors for the screen and expects sRGB. Only choose something else if you know that yours does not do that.
    [no-profile] No color profile is set for this screen in the system, so sRGB is used.
    [unusable] The color profile that is set in the system cannot be used, so sRGB is used.
   *[system-profile] The color profile that is set for this screen in the system is used.
}

# High dynamic range of a window. "HDR", "nits", "DisplayHDR 600", and version
# numbers are technical tokens. { $kind } is a stable app-side key; { $peak }
# is the raw base-10 brightness in nits; { $headroom } is pre-rounded by the
# app to preserve the legacy display exactly.
screens-hdr-button-name = HDR
screens-hdr-show-highlights = Show highlights brighter than white
screens-hdr-problem = { $kind ->
    [no-brighter] This screen does not show anything brighter than white.
    [off-windows] This screen has no HDR, or it is off in the settings of Windows, under System > Display.
    [needs-wayland] On Linux this needs a desktop with Wayland, for example GNOME 48 or KDE Plasma 6.3 and later.
    [desktop-unsupported] Your desktop does not support this. It needs GNOME 48 or KDE Plasma 6.3 and later.
    [driver-too-old] HDR is off for this screen, or the driver of the graphics card is too old. It needs Mesa 25.1 and later, or a recent one from NVIDIA.
   *[off-system] HDR is off in the settings of the system, under Displays, or the screen has none.
}
screens-hdr-peak-label = Brightest highlights of the screen
screens-hdr-peak-unknown = Unknown
screens-hdr-peak-nits = { $peak } nits
screens-hdr-peak-hint = Your desktop does not tell this. It is in the technical data of the screen, for example 600 for DisplayHDR 600.
screens-hdr-headroom-note = Highlights are up to { $headroom } times as bright as white. Soft proofs, thumbnails, and files for ordinary screens have no brighter highlights.

# The color profile of a screen. { $technical-details } is the raw, untranslated
# diagnostic of the image or operating-system library.
error-screen-color-profile = The color profile of the screen cannot be used: { $technical-details }

# The screen of the second window. Screen names, connectors, and pixel sizes
# are raw values; the app owns only their presentation. { $screen } is the raw
# label of a screen, { $name } and { $connector } its raw name and connector,
# and { $width }/{ $height } raw pixel counts without locale grouping.
screens-second-screen-desktop = Where the desktop puts it
screens-second-screen-missing = { $screen }, not connected
screens-second-screen-label = { $name } ({ $connector })
screens-second-screen-size = { $screen }, { $width } × { $height }
screens-second-screen-hint = The window fills this screen when it opens
status-second-screen-disconnected = The screen of the second window was disconnected

# The second window. The button label reuses library-second-window and the
# empty canvas reuses develop-no-photo-open. The product name in the titles is
# not translated; { $filename } is the raw file name of the open photo, and
# { $technical-details } a raw, untranslated diagnostic. The dash in the titles
# is an en dash with a space on each side, as before.
screens-second-window-button-hint = Show the photo in a window for another screen
screens-second-window-title-photo = { $filename } – Lumenark
screens-second-window-title-no-photo = Second window – Lumenark
error-second-window-update = Failed to update the second window: { $technical-details }
screens-second-window-full-screen-hint = Without a frame
screens-second-window-full-screen = Full screen
screens-second-window-leave-full-screen = Leave full screen
# What the second window shows: the selected photo, or each new photo of a
# tethered session or a watched folder.
screens-second-window-source = Photo
screens-second-window-source-selection = Selected photo
screens-second-window-source-latest = Latest capture
screens-second-window-source-hint = “Latest capture” shows each new photo of a tethered session or a watched folder, whatever the main window shows
screens-second-window-waiting = Waiting for a new photo
screens-second-window-not-shown = { $filename } cannot be shown

# Pen pressure and the Settings Pen page. { $use } is a stable PressureUse
# key; the services crate keeps only its neutral English name, and the app
# maps the key to this message at its boundary. Device and tablet names stay
# raw.
pen-pressure-use = { $use ->
    [nothing] Nothing
    [size] Size
    [strength] Strength
   *[both] Size and strength
}
pen-pressure-use-hint = What pressing the pen harder changes. Finished strokes stay as they are.
pen-settings-brush-title = Brush
pen-settings-pressure-changes = Pressure changes
pen-settings-feel = Feel
pen-settings-feel-soft = Soft
pen-settings-feel-firm = Firm
pen-settings-feel-hint = How hard you have to press. Double-click for the middle.
pen-settings-smallest-size = Smallest size
pen-settings-smallest-size-hint = Size of the brush with very light pressure
pen-settings-smallest-size-disabled = Pressure does not change the size
pen-settings-smallest-strength = Smallest strength
pen-settings-smallest-strength-hint = Strength of the brush with very light pressure
pen-settings-smallest-strength-disabled = Pressure does not change the strength
pen-settings-smooth-strokes = Smooth strokes
pen-settings-smooth-strokes-hint = Evens out a shaking hand. The line follows the pen later.
pen-settings-try-title = Try the pen
pen-settings-second-window-title = Second window
pen-settings-touch-title = Touch
pen-settings-fingers-move = Fingers move and zoom the photo
pen-settings-fingers-move-hint = Otherwise, they paint. The palm is ignored while a pen is used.
pen-settings-found-tablets-title = Found tablets
pen-settings-tablet-keys-title = Keys and dial of the tablet

# The tablets and the current pen state. { $platform } is a stable key:
# windows, macos, or other. Device names are raw. { $capabilities } is a
# stable key of the reported capability set, in the fixed order pressure,
# tilt, eraser. { $button } is a stable PenButton key. The held-button
# messages are complete, so Rust never joins translated fragments; there are
# at most three buttons.
pen-no-tablets-help = { $platform ->
    [windows] No tablets found. Pens work like a mouse on Windows; pressure needs "Windows Ink" in the tablet driver.
    [macos] No tablets found. On macOS, Lumenark cannot read pens yet; they work like a mouse.
   *[other] No tablets found. On Wayland, the desktop must support the tablet protocol. On X11, pens work like a mouse. If the desktop shows no tablet in its settings, the driver may present the pen as a mouse.
}
pen-device-capabilities = { $capabilities ->
    [none] no capabilities reported
    [pressure] pressure
    [tilt] tilt
    [eraser] eraser
    [pressure-tilt] pressure, tilt
    [pressure-eraser] pressure, eraser
    [tilt-eraser] tilt, eraser
   *[pressure-tilt-eraser] pressure, tilt, eraser
}
pen-now-label = Pen now:
pen-now-away = away
pen-now-tip = tip
pen-now-eraser = eraser
pen-button-name = { $button ->
    [tip] Tip
    [lower] Lower button
   *[upper] Upper button
}
pen-now-buttons-one = ({ $first })
pen-now-buttons-two = ({ $first }, { $second })
pen-now-buttons-three = ({ $first }, { $second }, { $third })

# The field to try the pen. { $percent } is pre-formatted in Rust to preserve
# the legacy display exactly, without locale grouping. { $platform } is a
# stable key: windows, macos, or other.
pen-trial-draw-here = Draw here. No photo changes.
pen-trial-clear = Clear
pen-trial-pressure = Pressure { $percent } %
pen-trial-no-pressure = No pressure found
pen-no-pressure-help = { $platform ->
    [windows] This was a mouse, or a pen without pressure. For a pen, turn on "Windows Ink" in the settings of the tablet driver.
    [macos] On macOS, Lumenark cannot read the pressure of pens yet.
   *[other] This was a mouse, or a pen without pressure. Lumenark reads the pressure on Wayland, not on X11 yet. If the desktop shows no tablet in its settings, the driver may present the pen as a mouse.
}

# The tablet toolbar of the second window. { $tools } is a stable TabletTools
# key. The repair, undo, redo, and full-screen hints reuse
# develop-tool-repair-help, library-undo, library-redo, and
# screens-second-window-full-screen (same concept and exact English).
pen-tablet-tools = { $tools ->
    [with-pen] When a pen is used there
    [always] Always
   *[never] Never
}
pen-tablet-move-photo-hint = Move the photo
pen-tablet-brush-hint = Paint the mask of the layer
pen-tablet-erase-hint = Erase from the mask
pen-tablet-slider-size = Size
pen-tablet-slider-strength = Strength
pen-tablet-mask-hint = Color the mask of the selected layer red

# The second-window settings on the Pen page. Screen names stay raw.
pen-second-window-purpose = Shows a photo on a tablet with a screen or on any other one. The desktop has to extend the main screen, not mirror it.
pen-second-window-screen = Screen
pen-second-window-tools = Tools
pen-second-window-tools-hint = Brush, eraser, and repair in the second window
pen-second-window-side-label = Side of the tools
pen-second-window-side-left = Left
pen-second-window-side-right = Right
pen-second-window-open-with-app = Open it with the app if the screen is connected
pen-second-window-open-with-app-disabled = Choose a screen first
pen-second-window-show-pen = Show the pen in the main window as well
pen-second-window-main-follows = The main window shows the same part of the photo
pen-second-window-main-follows-hint = Zooming and moving in the second window does the same in the main one
pen-second-window-close = Close the second window
pen-second-window-open = Open the second window

# The keys and dials of a tablet. Tablet names are raw and stay the
# serialization keys; only their display labels are app-owned. { $use } is a
# stable DialUse key. { $platform } is a stable key: linux or other. { $kind }
# is a stable DialKind key: dial, ring, or strip. { $number } is pre-formatted
# in Rust to preserve the legacy display exactly.
pen-dial-use = { $use ->
    [nothing] Nothing
    [brush-size] Brush size
    [brush-strength] Brush strength
    [zoom] Zoom
    [photos] Next and previous photo
   *[history] Redo and undo
}
pen-no-keys-help = { $platform ->
    [linux] The desktop reports no keys or dial. It does so on Wayland for tablets that it knows, as long as they have no other use in its settings. If a driver sends keyboard shortcuts for them, choose these in the driver, and look them up or change them here:
   *[other] On this system, the driver of the tablet sends keyboard shortcuts for its keys and dial. Choose these in the driver, and look them up or change them here:
}
pen-tablet-keys-shortcuts-button = Shortcuts…
pen-tablet-keys-hint = Press a key or turn the dial to find it here. Meanwhile, they do nothing else.
pen-tablet-fallback-name = Tablet
pen-dial-kind-name = { $kind ->
    [dial] Dial
    [ring] Ring
   *[strip] Strip
}
pen-dial-kind-name-numbered = { $kind ->
    [dial] Dial { $number }
    [ring] Ring { $number }
   *[strip] Strip { $number }
}
pen-key-name = Key { $number }
pen-key-action-nothing = Nothing

# AI capabilities and provider settings. Display keys are stable app-side
# values and are deliberately different from routing/serde keys. Product names,
# endpoints, model names, and provider origins remain raw values.
ai-capability-name = { $capability ->
    [denoise] Denoise
    [sharpen] Sharpen
    [super-resolution] Super Resolution
    [subject-masking] Subject Masking
    [sky-masking] Sky Masking
    [background-masking] Background Masking
    [auto-tagging] Auto-Tagging
    [culling-assist] Culling Assist
    [content-aware-remove] Content-Aware Remove
    [natural-language-edit] Natural Language Edit
   *[other] { $capability }
}
ai-feature-suggest-keywords = Suggest keywords
ai-provider-choice = { $provider ->
    [ollama-local] With Ollama
    [mistral-cloud] With Mistral AI ☁
    [claude-cloud] With Anthropic Claude ☁
    [openai-compatible] With another server (OpenAI-compatible) ☁
   *[other] { $provider }
}
ai-provider-off = Off
ai-settings-empty-hint = Suggested keywords are added with “Suggest keywords” in the Library.
ai-introduction-ollama = Ollama is a free app that runs AI models on your computer. Install it from ollama.com, and then a model that can see photos, such as llava.
ai-introduction-mistral = You need an account at Mistral AI, a company in France, and an API key from console.mistral.ai. Mistral AI can charge you for each photo.
ai-introduction-anthropic = You need an account at Anthropic, a company in the USA, and an API key from platform.claude.com. Anthropic charges you for each photo. The model claude-haiku-5-5 costs much less than the default.
ai-introduction-openai-compatible = OpenAI and many other providers, and also programs for your own computer like LM Studio. Most providers need an API key and charge you for each photo.
ai-settings-address = Address
ai-settings-model = Model
ai-settings-endpoint-hint = Like https://api.openai.com/v1
ai-settings-model-hint = A model that can see photos
ai-permission-local = Photos stay on this computer.
ai-permission-remote = ☁ Photos are sent to { $server }
ai-permission-explanation = Only when you ask for keywords, or an assistant that you allow below. They are reduced copies without location and other metadata. The provider decides how long it keeps them.
ai-permission-allow = Allow sending photos there
ai-permission-assistants = Assistants may also send photos there
ai-permission-assistants-hint = For assistants that you connected under Assistants. They choose the photos, and the provider can charge you for each one
ai-api-key-label = API key
ai-api-key-temporary = ✔ Kept until you close Lumenark
ai-api-key-keychain = ✔ In the keychain of this computer
ai-api-key-remove = Remove key
ai-api-key-save = Save key
ai-check-connection = Check connection
ai-check-no-photo-hint = Sends no photo
# Complete health presentation. App-owned health prose is selected by stable
# keys; raw fallback diagnostics, model names, statuses, and installed-model
# lists remain named raw values. The healthy branch owns the check and space.
ai-check-health = { $works-kind ->
    [healthy] { "✔ " }
   *[unavailable] { "" }
}{ $health-kind ->
    [ready] Ready to use the model { $model }
    [reachable-unknown] { $provider } can be reached, but does not say if it has { $model }
    [model-missing] { $provider } does not have the model { $model }
    [model-cannot-see] The model { $model } cannot see photos
    [ollama-status] Ollama returned status { $status }
    [ollama-missing] Ollama does not have the model { $model }. Install it with: ollama pull { $model }{"\u000A"}Installed models: { $installed-kind ->
        [none] none
       *[present] { $installed }
    }
   *[raw] { $technical-details }
}
ai-choose-provider-first = Choose how to suggest keywords in the settings first
ai-allow-photos-first = Allow sending photos to the provider in the settings first
ai-no-catalog-open = No catalog open
# The problem is rendered from its own stable source on every rebuild.
ai-keywords-provider-error = Keywords cannot be suggested: { $problem-kind ->
    [none] { "" }
   *[present] { $problem }
}
ai-key-remove-failed = The API key could not be deleted from the keychain: { $kind ->
    [missing] The API key is not on this computer. Enter it again in the settings
    [locked] The keychain of this computer is locked or not available
    [not-working] The keychain of this computer does not work
   *[raw] { $technical-details }
}
# Stable app-owned configuration and keychain failures.
ai-config-enter-address = Enter the address first
ai-config-invalid-address = This is not an address
ai-config-invalid-endpoint = { $endpoint } is not an address
ai-config-enter-model = Enter the name of a model that can see photos
ai-config-invalid-model = This is not the name of a model
ai-config-enter-api-key = Enter your API key first
ai-config-insecure-api-key-address = The address must start with https://, because others could read the API key otherwise
ai-config-invalid-api-key-characters = The API key contains invalid characters
ai-config-provider-not-set-up = The provider { $provider } is not set up
ai-keychain-missing = The API key is not on this computer. Enter it again in the settings
ai-keychain-locked = The keychain of this computer is locked or not available
ai-keychain-not-working = The keychain of this computer does not work
ai-keychain-raw = { $technical-details }
ai-error-no-photo = There is no photo
# Complete hosted/Ollama operation errors. App-owned wrappers are selected by
# stable operation keys. Provider/reqwest payloads stay raw technical details;
# optional-detail punctuation and all other wording belong to this message.
ai-operation-error = { $kind ->
    [timeout] { $server } did not answer in time
    [unreachable] { $server } cannot be reached. Check the address and the internet connection
    [too-much-data] { $server } sent too much data
    [no-usable-answer] { $provider } sent no usable answer
    [declined] { $provider } declined this photo
    [key-required] { $provider } needs an API key. Enter it in the settings
    [key-rejected] { $provider } does not accept the API key. Check it in the settings
    [no-credit] Your account at { $provider } has no credit{ $detail-kind ->
        [none] { "" }
       *[present] { ": " }{ $technical-details }
    }
    [not-allowed] { $provider } does not allow this with your API key{ $detail-kind ->
        [none] { "" }
       *[present] { ": " }{ $technical-details }
    }
    [model-or-address-wrong] { $provider } does not have the model { $model }, or the address is wrong{ $detail-kind ->
        [none] { "" }
       *[present] { ": " }{ $technical-details }
    }
    [too-many-requests] { $provider } got too many requests, or your credit is used up{ $detail-kind ->
        [none] { "" }
       *[present] { ": " }{ $technical-details }
    }
    [moved] { $provider } has moved. Enter its new address in the settings
    [server-problem] { $provider } has a problem at the moment ({ $status }){ $detail-kind ->
        [none] { "" }
       *[present] { ": " }{ $technical-details }
    }
    [rejected-photo] { $provider } rejected the photo ({ $status }){ $detail-kind ->
        [none] { "" }
       *[present] { ": " }{ $technical-details }
    }
    [ollama-health-unreachable] Cannot reach Ollama at { $endpoint }. Install it from ollama.com and start it
    [ollama-health-invalid-response] Invalid response from Ollama: { $technical-details }
    [ollama-generate-unreachable] Failed to reach Ollama at { $endpoint }: { $technical-details }. Is `ollama serve` running?
    [ollama-model-missing] Ollama error { $status }: { $technical-details }
    [ollama-provider-status] Ollama error { $status }: { $technical-details }
    [ollama-invalid-json] Invalid JSON from Ollama: { $technical-details }
   *[raw] { $technical-details }
}
# Raw-only compatibility messages keep the previous inline English byte-identical.
# Their argument is explicitly technical details and is never claimed as translated.
ai-problem-raw = { $technical-details }
ai-error-not-configured = { $technical-details }
ai-error-provider = { $technical-details }
ai-error-unusable = { $technical-details }
ai-error-health-check = { $technical-details }
# Structured app-owned errors use stable capability display keys, not routing keys.
ai-error-unsupported-capability = provider '{ $provider }' does not support capability { $capability ->
    [denoise] Denoise
    [sharpen] Sharpen
    [super-resolution] Super Resolution
    [subject-masking] Subject Masking
    [sky-masking] Sky Masking
    [background-masking] Background Masking
    [auto-tagging] Auto-Tagging
    [culling-assist] Culling Assist
    [content-aware-remove] Content-Aware Remove
    [natural-language-edit] Natural Language Edit
   *[other] { $capability }
}
ai-error-no-keywords = The answer has no keywords
ai-error-cancelled = operation cancelled
ai-error-no-provider = no provider assigned for capability { $capability ->
    [denoise] Denoise
    [sharpen] Sharpen
    [super-resolution] Super Resolution
    [subject-masking] Subject Masking
    [sky-masking] Sky Masking
    [background-masking] Background Masking
    [auto-tagging] Auto-Tagging
    [culling-assist] Culling Assist
    [content-aware-remove] Content-Aware Remove
    [natural-language-edit] Natural Language Edit
   *[other] { $capability }
}

# AI auto-tagging. The summary is one complete message: Rust supplies stable
# presence keys and numeric operands, never translated fragments or punctuation.
ai-keyword-wait = Wait for the other photos, or stop looking for keywords
ai-keyword-start = Looking for keywords for { $count ->
    [one] { $count } photo
   *[other] { $count } photos
} with { $provider }…
ai-tag-summary = { $tagged-kind ->
    [zero] No keywords were added
   *[nonzero] Added keywords to { $tagged ->
        [one] { $tagged } photo
       *[other] { $tagged } photos
    }
}{ $stopped-kind ->
    [stopped] , and stopped before all { $total } were done
   *[running] { "" }
}{ $problem-kind ->
    [none] { "" }
   *[present] . { $failed ->
        [one] { $failed } photo
       *[other] { $failed } photos
    } failed: { $problem }
}
ai-keyword-progress-hint = Looking for keywords with { $provider }
ai-keyword-progress-count = { $done } of { $total }
ai-keyword-cloud-provider = ☁ { $provider }
ai-keyword-cloud-hint = Photos are sent to { $server }

# AI model downloads: curated catalog, explicit consent, verified storage.
ai-models-heading = AI models
ai-models-explanation = Download verified AI models for local features. Each model is reviewed for license and safety before it is offered here.
ai-model-downloaded = ✓ Downloaded
ai-model-capability = For:
ai-model-size = Size:
ai-model-license = License:
ai-model-disabled = Not yet available
ai-model-download = Download…
ai-model-consent-title = Download AI model
ai-model-consent-source = Source:
ai-model-consent-redirects = This address can forward to another one, but only to an encrypted one.
ai-model-consent-license = License:
ai-model-consent-size = Download size:
ai-model-consent-verified = verified by hash
ai-model-consent-destination = Save to folder:
ai-model-consent-needs-folder = Enter the complete path of a folder
ai-model-consent-privacy = Only the model file is downloaded. No photos or catalog data leave this computer.
ai-model-consent-confirm = Download
ai-model-consent-cancel = Cancel
ai-model-state-validating = Validating…
ai-model-state-downloading = Downloading…
ai-model-state-verifying = Verifying hash…
ai-model-state-checking-health = Checking model…
ai-model-state-finalizing = Finalizing…
ai-model-state-complete = Download complete
ai-model-state-failed = Download failed
ai-model-state-cancelled = Download cancelled
ai-model-download-failed = Download failed: { $technical-details }
ai-model-cancel-download = Cancel

# The assistant audit-log window. Known tool and outcome keys are app-owned;
# unknown tool names and detail payloads stay raw MCP/audit contract data.
assistant-log-window-title = Changes by assistants
assistant-log-description = What assistants did in this library, the latest first. Edits of a photo can be undone in Develop.
assistant-log-read-error = Failed to read the changes: { $technical-details }
assistant-log-empty = Assistants did not change anything yet
assistant-log-only-last = Only the last { $count } are shown.
assistant-log-title = { $tool ->
    [rating] Rating
    [color-label] Color label
    [flag] Flag
    [keywords] Keywords
    [new-folder] New folder
    [custom-fields] Custom fields
    [preset] Preset
    [new-layer] New layer
    [layer] Layer
    [import-started] Import started
    [import-stopped] Import stopped
    [import-ended] Import ended
    [asked-for-keywords] Asked for keywords
    [ai-keywords] AI keywords
    [ai-denoise] AI noise removal
    [server-settings] Settings of the server
   *[other] { $tool }
}
assistant-log-title-value = { $tool ->
    [rating] Rating: { $value }
    [color-label] Color label: { $value }
    [flag] Flag: { $value }
    [keywords] Keywords: { $value }
    [new-folder] New folder: { $value }
    [preset] Preset: { $value }
    [new-layer] New layer: { $value }
    [layer] Layer: { $value }
    [import-started] Import started: { $value }
    [import-ended] Import ended: { $value }
    [asked-for-keywords] Asked for keywords: { $value }
    [ai-keywords] AI keywords: { $value }
    [ai-denoise] AI noise removal: { $value }
   *[other] { $tool }: { $value }
}
# { $times } is how many times larger the width and height are now.
assistant-log-enlargement = AI enlargement: { $times }
assistant-log-outcome = { $outcome ->
    [started] Not finished yet
    [partial] Only a part of it worked
    [error] Failed
    [rejected] Refused, nothing changed
    [unknown] Interrupted, it may have changed something
   *[other] { $outcome }
}
assistant-log-photos-more = { $count ->
    [one] { $count } photo or more
   *[other] { $count } photos or more
}
assistant-log-show = Show
assistant-log-show-hint = Select these photos in the Library
assistant-log-disabled-import = Finish the import or the comparison first
assistant-log-disabled-missing = The library does not have these photos any more
assistant-log-no-photos = No photos
assistant-log-details = { $tool}{ "\u000A" }{ $detail }

# Lumenark Hub settings, connection, setup, and recovery. Raw server addresses,
# versions, computer names, dates, codes, and unstructured diagnostics stay raw
# named values. Stable select keys are app-side values, never English text.
hub-settings-title = Lumenark Hub
hub-settings-description = A server that you or somebody you know runs, for galleries and shared projects. Lumenark works fully without it.
hub-settings-toggle = Use a Lumenark Hub
hub-status-waiting = Waiting for the Hub…
hub-field-server = Server
hub-field-port = Port
hub-address-https-hint = Lumenark connects with HTTPS. Leave the port empty if you do not know it.
hub-button-connect = Connect
hub-setup-found = ✔ Found Hub { $version }. How do you want to connect this computer?
hub-setup-kind-first = The Hub is new
hub-setup-kind-add = I have another computer
hub-setup-kind-join = I was invited
hub-setup-kind-recover = I lost my computers
hub-setup-desc-first = This becomes the first computer of the Hub. You get a recovery code that you need to keep in a safe place.
hub-setup-desc-add = Open this page on a computer that is connected already, choose “Add a computer”, and enter the code here. This computer then gets all of your rights.
hub-setup-desc-join = Enter the code that somebody gave you for their project. Codes work once, and for 15 minutes.
hub-setup-desc-recover = Enter your recovery code. All your other computers lose their access. The code only works once, and you get a new one.
hub-field-recovery-code = Recovery code
hub-field-code = Code
hub-field-computer-name = Name of this computer
hub-field-your-name = Your name
hub-field-your-name-hint = Others see it
hub-button-set-up = Set up the Hub
hub-button-connect-computer = Connect this computer
hub-button-join-project = Join the project
hub-button-recover = Recover access
hub-connected-server = Server: { $server }
hub-button-change-server = Change…
hub-status-connected = ✔ Connected, version { $version }
hub-guest-description = This Hub belongs to somebody else. You can take part in their projects, but not share your own or publish galleries.
hub-computers-guest = Your computers with access:
hub-computers-owner = Computers with access:
hub-computer-since = since { $date }
hub-computer-this = This computer
hub-warning-lost-code = You have no recovery code that works, because the answer of the Hub with it was lost. Create a new one, so that you do not lose your access.
hub-button-add-computer = Add a computer
hub-button-add-computer-hint = For another person, share a project and invite them there
hub-button-new-recovery-code = New recovery code…
hub-button-new-recovery-code-hint = If you do not find yours, or somebody else has seen it
hub-button-disconnect = Disconnect this computer
hub-button-disconnect-local = Disconnect without telling the Hub
hub-button-disconnect-local-hint = Deletes the key from this computer. The Hub still lists the computer until you remove it on another one
hub-pairing-code-label = Enter this code on the other computer:
hub-pairing-code-expiry = It works once, and for { $minutes } more minutes.
hub-pairing-code-warning = Only for your own computers: whoever has this code gets all of your rights.
hub-question-remove-title = Remove “{ $name }”?
hub-question-remove-text = It loses its access to the Hub immediately. Its photos and edits stay on it.
hub-question-disconnect-title = Disconnect this computer?
# The only-kind select owns the conditional sentence and its leading space.
hub-question-disconnect-text = This computer loses its access to the Hub. Your photos and edits stay here.{ $only-kind ->
    [only] { " " }It is the only computer with access, so you can only get back with the recovery code.
   *[other] { "" }
}
hub-question-change-server-title = Change the server?
hub-question-change-server-text = Another server needs its own setup, and shared projects stop syncing. This computer keeps its access to the current one. If you do not want that, disconnect it first.
hub-question-new-recovery-code-title = Create a new recovery code?
hub-question-new-recovery-code-text = The one that you have now stops working immediately. All computers keep their access.
hub-button-disconnect-confirm = Disconnect
hub-button-create-confirm = Create
# The certificate that a Hub offered and that this computer does not trust (ADR-070).
hub-certificate-title = The Hub offered a certificate that this computer does not trust
hub-certificate-description = { $server } offered the certificate below. Nothing has been sent yet. Check that it is the certificate of your Hub, for example by comparing the fingerprint with the one shown on the Hub or with the person who runs it.
hub-certificate-subject = Issued to
hub-certificate-issuer = Issued by
hub-certificate-validity = Validity
hub-certificate-valid = Valid from { $from } to { $until }
hub-certificate-fingerprint = Fingerprint (SHA-256):
hub-certificate-changed = This certificate is different from the one you trusted before for this server.
hub-certificate-warning = If you trust it, Lumenark saves the fingerprint for this server and accepts this certificate after a restart, until the certificate changes. Whoever swaps the certificate could otherwise read what is sent.
hub-button-trust-certificate = Trust certificate
hub-recovery-code-title = Save your recovery code
hub-recovery-code-description = If you ever lose all your computers, this code is the only way back to your Hub. Earlier ones do not work any more. It is not shown again, and Lumenark does not store it.
hub-recovery-code-saved-toggle = I saved the code in a safe place
hub-button-done = Done
hub-status-disconnected = This computer is disconnected from the Hub
hub-status-disconnected-removal = Disconnected. Remove this computer from the list on another one as well
hub-status-connected-success = This computer is connected to the Hub
# Problem wrappers. The inner problem is rendered fresh from its own stable
# source on every display, never cached as a prelocalized fragment.
hub-problem-uncertain-setup = { $problem }. It may have worked anyway, so try again
hub-problem-name-not-saved = The Hub did not get your name. Save it again. { $problem }
hub-problem-key-refused-access-lost = The Hub does not accept the key of this computer any more. Connect it again. Your photos and edits are still here

# Structured HubError variants mapped at the app boundary. String payloads are
# classified by their production origin, never by matching English display
# text. Raw payloads stay technical details.
# kind is a stable AddressProblem key; server and host are raw values.
hub-error-address = { $kind ->
    [empty] Enter the address of the server
    [invalid] “{ $server }” is not the address of a server
    [has-credentials] The address must not contain a user name or password
    [has-extra] Enter only the server, like { $host }, without what comes after it
    [needs-https] Lumenark only connects with HTTPS, because others in the network could read the key otherwise. The Hub needs a certificate
    [invalid-port] The port must be from 1 to 65535
   *[other] { $kind }
}
# kind is a stable ConnectionProblem key; server is the raw origin.
hub-error-connection = { $kind ->
    [disconnected] { $server } has ended the connection
    [certificate] This computer does not trust the certificate of { $server }. Install the certificate in the operating system, or check the address
    [timeout] { $server } did not answer in time
    [unreachable] { $server } cannot be reached. Check the address and the connection
   *[raw] { $technical-details }
}
hub-error-not-a-hub = There is no Lumenark Hub at { $server }. Check the address and the port
hub-error-hub-is-newer = This Hub is too new for this version of Lumenark. Update Lumenark (Hub { $version })
hub-error-hub-is-older = This Hub is too old for this version of Lumenark. Update the Hub (Hub { $version })
hub-error-key-refused = The Hub does not accept the key of this computer any more. Connect it again
hub-error-already-set-up = This Hub is already set up. Add this computer with a code from a connected one
hub-error-invalid-code = The code is wrong, was used, or has expired. Ask for a new one
hub-error-not-allowed = You do not have the permission to do this. Ask the owner of the Hub
hub-error-needs-https = The Hub does not accept connections without HTTPS
hub-error-busy = The Hub got too many requests. Try again in { $seconds } seconds
hub-error-not-found = The Hub does not have this any more
hub-error-access-ended = You have no access to this project any more
hub-error-not-ready = The file is not in the Hub yet
hub-error-too-large = The Hub does not accept files of this size
hub-error-refused = The Hub could not do this: { $technical-details }
hub-error-hub = The Hub has a problem: { $technical-details }
hub-error-local = { $technical-details }

# App-owned Plugin window and effect chrome. Plugin manifest and parameter
# values are raw named arguments, never text for the catalog to translate.
plugin-settings-hint = Plugins add effects, which you use as layers. They cannot read your files or use the network.
plugin-install = Install…
plugin-install-hint = Choose a .wasm file
plugin-none-installed = No plugins are installed.
# name is the raw file name; technical-details is the raw file diagnostic.
plugin-file-problem = { $name }: { $technical-details }
# name is the raw manifest name supplied by the plugin.
plugin-status-installed = Installed the plugin “{ $name }”
plugin-status-updated = Updated the plugin “{ $name }”
plugin-effect-menu = Effect
plugin-effect-menu-empty = Effects come from plugins
# technical-details is the raw effect diagnostic, not a translated fragment.
plugin-effect-warning = This effect does not work: { $technical-details }. The photo is shown without it. To export the photo, hide this layer.
# name and id are the raw saved effect name and plugin ID.
plugin-effect-missing = { $name } ({ $id })
plugin-error-change-effect = Failed to change the effect: { $technical-details }
plugin-enabled-hint = Whether the plugin can be used
plugin-remove-confirmation = Photos with this effect are then shown without it. They can only be exported if the layer is hidden.
plugin-remove-confirm = Remove plugin
# kind is a stable presence key. Each branch is a complete list; Rust never
# joins translated fragments. author, license, and id remain raw plugin values.
plugin-details = { $kind ->
    [author-license-id] { $author } · { $license } · { $id }
    [author-license] { $author } · { $license }
    [author-id] { $author } · { $id }
    [author] { $author }
    [license-id] { $license } · { $id }
    [license] { $license }
    [id] { $id }
   *[none] { $id }
}
plugin-file-filter = Plugins
# The raw parameter name passes through unchanged; the slider owns the hint.
plugin-parameter-name = { $name }
# Unstructured app, OS, and task diagnostics remain verbatim technical details.
plugin-error-raw = { $technical-details }
# Structured PluginError kinds. The English text includes the legacy
# ServiceError::Plugin wrapper; payloads remain raw technical details.
plugin-error-not-a-plugin = The plugin cannot be used: this is not a plugin for Lumenark
plugin-error-manifest = The plugin cannot be used: the description of the plugin is wrong: { $technical-details }
plugin-error-too-new = The plugin cannot be used: the plugin needs a newer version of Lumenark
plugin-error-too-large = The plugin cannot be used: the plugin file is too large
plugin-error-access = The plugin cannot be used: the plugin wants access to something that Lumenark does not allow: { $technical-details }
plugin-error-incomplete = The plugin cannot be used: the plugin is incomplete: { $technical-details }
plugin-error-damaged = The plugin cannot be used: the plugin is damaged: { $technical-details }
plugin-error-too-slow = The plugin cannot be used: the plugin took too long
plugin-error-stopped = The plugin cannot be used: the plugin stopped with an error: { $technical-details }
