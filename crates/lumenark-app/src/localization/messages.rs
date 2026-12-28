//! The registered app messages: stable IDs and their named argument shapes.
//!
//! UI code requests text through [`MessageId`], so a call site cannot invent an
//! unregistered ID. Catalogs are validated against these shapes: a present
//! translation must reference exactly the registered arguments of its message,
//! no more and no fewer (see [`super::catalog`]).

use std::collections::HashMap;

/// The named argument of [`MessageId::StartupErrorDescription`]: the raw,
/// untranslated diagnostic. It is identified as technical details and is never
/// claimed as translated.
pub const TECHNICAL_DETAILS: &str = "technical-details";

/// Define the typed message IDs, their stable catalog IDs, and their argument
/// shapes in one place. Keeping these representations together prevents a new
/// message from accidentally missing from registry construction or validation.
macro_rules! define_messages {
    ($(
        $(#[$meta:meta])*
        $variant:ident => $id:literal [$($argument:expr),* $(,)?]
    ),* $(,)?) => {
        /// A registered app message. New app-owned UI text is registered here and in
        /// `locales/en.ftl`; a test checks that both stay in sync.
        #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
        pub enum MessageId {
            $($(#[$meta])* $variant),*
        }

        impl MessageId {
            /// Every registered message, for registry construction and tests.
            pub const ALL: &'static [MessageId] = &[$(Self::$variant),*];

            /// The stable catalog ID of the message.
            pub fn as_str(self) -> &'static str {
                match self {
                    $(Self::$variant => $id),*
                }
            }

            /// The named arguments a catalog message must accept, no more and no fewer.
            pub fn argument_names(self) -> &'static [&'static str] {
                match self {
                    $(Self::$variant => &[$($argument),*]),*
                }
            }
        }
    };
}

define_messages! {
    /// The main window title.
    MainWindowTitle => "main-window-title" [],
    /// The main window title of a development build, with its suffix.
    MainWindowTitleDevelopment => "main-window-title-development" [],
    /// The title of the app-owned startup error dialog.
    StartupErrorTitle => "startup-error-title" [],
    /// The message wrapper of the app-owned startup error dialog.
    StartupErrorDescription => "startup-error-description" [TECHNICAL_DETAILS],

    // Application shell and status foundation.
    StatusReady => "status-ready" [],
    StatusWithTechnicalDetails => "status-with-technical-details" ["status", TECHNICAL_DETAILS],
    AppVersion => "app-version" ["version"],
    SettingsLabel => "settings-label" [],
    ShortcutHint => "shortcut-hint" ["action", "shortcut"],
    MenuSettings => "menu-settings" [],
    MenuPlugins => "menu-plugins" [],
    MenuGalleries => "menu-galleries" [],
    MenuSharedProjects => "menu-shared-projects" [],
    MenuImportHistory => "menu-import-history" [],
    MenuAssistantChanges => "menu-assistant-changes" [],
    MenuCatalogBackup => "menu-catalog-backup" [],
    MenuAbout => "menu-about" [],
    MenuExit => "menu-exit" [],
    MenuTooltip => "menu-tooltip" [],
    ModuleLibrary => "module-library" [],
    ModuleDevelop => "module-develop" [],
    ModuleExport => "module-export" [],
    ModulePrint => "module-print" [],
    ModuleExportHintLibrary => "module-export-hint-library" [],
    ModuleExportHintPhoto => "module-export-hint-photo" [],
    AboutTitle => "about-title" [],
    AboutCredits => "about-credits" [],
    AboutLicense => "about-license" [],
    AboutHomePage => "about-home-page" [],
    DeviceLostSaved => "device-lost-saved" [],
    DeviceLostUnsaved => "device-lost-unsaved" [],
    ExitSaveError => "exit-save-error" [TECHNICAL_DETAILS],
    StatusPhotoCount => "status-photo-count" ["count"],
    /// Temporary shared count messages; the parent integration deduplicates
    /// these with the Library increment.
    StatusVideoCount => "status-video-count" ["count"],
    StatusPhotoAndVideoCount => "status-photo-and-video-count" ["photos", "videos"],
    StatusVideoOpened => "status-video-opened" [],
    ErrorVideoPlay => "error-video-play" [TECHNICAL_DETAILS],
    ErrorThumbnailCreate => "error-thumbnail-create" [TECHNICAL_DETAILS],
    ErrorCatalogRead => "error-catalog-read" [TECHNICAL_DETAILS],
    StatusOtherEdits => "status-other-edits" ["author"],
    StatusOtherEditsAssistant => "status-other-edits-assistant" [],
    StatusEditsSavedAgain => "status-edits-saved-again" [],
    ErrorEditsSaveRetry => "error-edits-save-retry" [TECHNICAL_DETAILS],
    StatusSharedPhotoReadOnly => "status-shared-photo-read-only" [],
    ErrorEditsRead => "error-edits-read" [TECHNICAL_DETAILS],
    ErrorSoftProof => "error-soft-proof" [TECHNICAL_DETAILS],

    // Settings window, language selector, and the literals owned by window.rs.
    SettingsWindowTitle => "settings-window-title" [],
    SettingsPageGeneral => "settings-page-general" [],
    SettingsPageAppearance => "settings-page-appearance" [],
    SettingsPageImport => "settings-page-import" [],
    SettingsPageMetadata => "settings-page-metadata" [],
    SettingsPageCollaboration => "settings-page-collaboration" [],
    SettingsPageColor => "settings-page-color" [],
    SettingsPagePen => "settings-page-pen" [],
    SettingsPageExport => "settings-page-export" [],
    SettingsPageCodecs => "settings-page-codecs" [],
    SettingsPageBackup => "settings-page-backup" [],
    SettingsPageAi => "settings-page-ai" [],
    SettingsPagePlugins => "settings-page-plugins" [],
    SettingsPageShortcuts => "settings-page-shortcuts" [],
    SettingsMetadataCreator => "settings-metadata-creator" [],
    SettingsMetadataCustomFields => "settings-metadata-custom-fields" [],
    SettingsMetadataCustomTemplates => "settings-metadata-custom-templates" [],
    SettingsMetadataSidecars => "settings-metadata-sidecars" [],
    SettingsColorScreen => "settings-color-screen" [],
    SettingsColorHdr => "settings-color-hdr" [],
    SettingsColorSoftProof => "settings-color-soft-proof" [],
    SettingsExportDefaultsHint => "settings-export-defaults-hint" [],
    LanguageTitle => "language-title" [],
    LanguageSystemDefault => "language-system-default" [],
    CatalogLabelSource => "catalog-label-source" ["autonym"],
    CatalogLabelAiDraft => "catalog-label-ai-draft" ["autonym"],
    CatalogLabelAiAssistedReviewed => "catalog-label-ai-assisted-reviewed" ["autonym"],
    CatalogLabelUnreviewed => "catalog-label-unreviewed" ["autonym"],
    CatalogLabelReviewed => "catalog-label-reviewed" ["autonym"],
    LanguageCatalogNotLoaded => "language-catalog-not-loaded" ["requested"],
    LanguageExplicitFallback => "language-explicit-fallback" ["requested", "active-name", "active-tag"],
    LanguageExplicitMatched => "language-explicit-matched" ["requested", "active-name", "active-tag"],
    LanguageSystemFallback => "language-system-fallback" ["active-name", "active-tag"],
    LanguageSystemEffective => "language-system-effective" ["active-name", "active-tag"],
    SettingsProfilesTitle => "settings-profiles-title" [],
    SettingsProfilesDescription => "settings-profiles-description" [],
    SettingsStartWith => "settings-start-with" [],
    SettingsShowFilmstrip => "settings-show-filmstrip" [],
    SettingsReadAhead => "settings-read-ahead" [],
    SettingsReadAheadHint => "settings-read-ahead-hint" [],
    SettingsHistogram => "settings-histogram" [],
    HistogramBrightness => "histogram-brightness" [],
    SettingsShowMap => "settings-show-map" [],
    SettingsMapPrivacy => "settings-map-privacy" [],
    SettingsRestorePanelLayout => "settings-restore-panel-layout" [],
    SettingsRestorePanelLayoutHint => "settings-restore-panel-layout-hint" [],
    StatusPanelsRestored => "status-panels-restored" [],
    SettingsInterfaceTitle => "settings-interface-title" [],
    SettingsResetInterface => "settings-reset-interface" [],
    SettingsResetInterfaceHint => "settings-reset-interface-hint" [],
    SettingsResetConfirmation => "settings-reset-confirmation" [],
    SettingsResetPreserved => "settings-reset-preserved" [],
    SettingsResetConfirm => "settings-reset-confirm" [],
    DialogCancel => "dialog-cancel" [],
    StatusInterfaceReset => "status-interface-reset" [],
    SettingsImportDescription => "settings-import-description" [],
    SettingsImportPhotos => "settings-import-photos" [],
    SettingsNewRaw => "settings-new-raw" [],
    SettingsSharpenNewRaw => "settings-sharpen-new-raw" [],
    SettingsSharpenNewRawHint => "settings-sharpen-new-raw-hint" [],
    SettingsCorrectLensNewRaw => "settings-correct-lens-new-raw" [],
    SettingsCorrectLensNewRawHint => "settings-correct-lens-new-raw-hint" [],
    SettingsWatchedFolder => "settings-watched-folder" [],
    SettingsFiles => "settings-files" [],
    SettingsTetheredSessions => "settings-tethered-sessions" [],

    // Settings profiles and their app-supplied native file-dialog labels.
    ProfileSaveAsMenu => "profile-save-as-menu" [],
    ProfileNone => "profile-none" [],
    ProfileSelectedChanged => "profile-selected-changed" ["name"],
    ProfileNoProfiles => "profile-no-profiles" [],
    ProfileSaveAs => "profile-save-as" [],
    ProfileSaveAsHint => "profile-save-as-hint" [],
    ProfileImport => "profile-import" [],
    ProfileImportHint => "profile-import-hint" [],
    ProfileUndoSwitch => "profile-undo-switch" [],
    ProfileUndoSwitchHint => "profile-undo-switch-hint" [],
    ProfileAlwaysStart => "profile-always-start" [],
    ProfileAlwaysStartHint => "profile-always-start-hint" [],
    ProfileNameHint => "profile-name-hint" [],
    ProfileRename => "profile-rename" [],
    ProfileRenameMenu => "profile-rename-menu" [],
    ProfileReplace => "profile-replace" [],
    ProfileSave => "profile-save" [],
    StatusProfilePreviousRestored => "status-profile-previous-restored" [],
    StatusProfileRenamed => "status-profile-renamed" ["name"],
    StatusProfileDeleted => "status-profile-deleted" ["name"],
    StatusProfileStartWith => "status-profile-start-with" ["name"],
    StatusProfileStartLast => "status-profile-start-last" [],
    ErrorProfileUse => "error-profile-use" [TECHNICAL_DETAILS],
    ProfileRejectedSettings => "profile-rejected-settings" ["names"],
    StatusProfileApplied => "status-profile-applied" ["name"],
    ErrorProfileSave => "error-profile-save" [TECHNICAL_DETAILS],
    StatusProfileSaved => "status-profile-saved" ["name"],
    ErrorProfilesSave => "error-profiles-save" [TECHNICAL_DETAILS],
    StatusProfileExported => "status-profile-exported" ["path"],
    ErrorProfileExport => "error-profile-export" [TECHNICAL_DETAILS],
    ErrorProfileImport => "error-profile-import" [TECHNICAL_DETAILS],
    StatusProfileImported => "status-profile-imported" ["name"],
    ProfileImportMissingHeader => "profile-import-missing-header" [],
    ProfileUpdate => "profile-update" [],
    ProfileUpdateHint => "profile-update-hint" ["name"],
    ProfileUpdateDisabledHint => "profile-update-disabled-hint" [],
    ProfileMore => "profile-more" [],
    ProfileExportMenu => "profile-export-menu" [],
    ProfileExportHint => "profile-export-hint" [],
    ProfileDelete => "profile-delete" [],
    ProfileDeleteHint => "profile-delete-hint" [],
    ProfileFileFilter => "profile-file-filter" [],

    // Common black-point, soft-proof, and watermark controls.
    SettingsBlackPointCompensation => "settings-black-point-compensation" [],
    SettingsBlackPointCompensationHint => "settings-black-point-compensation-hint" [],
    SettingsSoftProofEnabled => "settings-soft-proof-enabled" [],
    SettingsSoftProofNoProfile => "settings-soft-proof-no-profile" [],
    SettingsSoftProofProfile => "settings-soft-proof-profile" ["file-name"],
    SettingsSoftProofProfileHint => "settings-soft-proof-profile-hint" [],
    FileFilterColorProfiles => "file-filter-color-profiles" [],
    SettingsSoftProofIntent => "settings-soft-proof-intent" [],
    RenderingIntent => "rendering-intent" ["intent"],
    SettingsGamutWarning => "settings-gamut-warning" [],
    SettingsGamutWarningHint => "settings-gamut-warning-hint" [],
    SettingsWatermarkEnabled => "settings-watermark-enabled" [],
    SettingsWatermarkEnabledHint => "settings-watermark-enabled-hint" [],
    SettingsWatermarkText => "settings-watermark-text" [],
    SettingsWatermarkPosition => "settings-watermark-position" [],
    SettingsWatermarkSize => "settings-watermark-size" [],
    SettingsWatermarkSizeValue => "settings-watermark-size-value" ["scale"],
    SettingsWatermarkOpacity => "settings-watermark-opacity" [],
    SettingsWatermarkColor => "settings-watermark-color" [],
    WatermarkPosition => "watermark-position" ["position"],
    WatermarkColor => "watermark-color" ["color"],

    // Assistant and before/after compare feedback.
    StatusAssistantChangedLibrary => "status-assistant-changed-library" [],
    StatusAssistantChanged => "status-assistant-changed" ["count"],
    StatusAssistantEditedPhoto => "status-assistant-edited-photo" ["author"],
    StatusAssistantEditedPhotoDefault => "status-assistant-edited-photo-default" [],
    ErrorAssistantReadEdits => "error-assistant-read-edits" [TECHNICAL_DETAILS],
    ErrorEditedElsewhere => "error-edited-elsewhere" [],
    SettingsAssistantsTitle => "settings-assistants-title" [],
    SettingsAssistantsDescription => "settings-assistants-description" [],
    SettingsAssistantsAllowChanges => "settings-assistants-allow-changes" [],
    SettingsAssistantsAllowChangesHint => "settings-assistants-allow-changes-hint" [],
    SettingsAssistantsInstallInstructions => "settings-assistants-install-instructions" [],
    ActionCopy => "action-copy" [],
    StatusAssistantSettingsCopied => "status-assistant-settings-copied" [],
    SettingsAssistantsPrivacy => "settings-assistants-privacy" [],
    SettingsAssistantsShowChangesHint => "settings-assistants-show-changes-hint" [],
    SettingsAssistantsShowChanges => "settings-assistants-show-changes" [],
    StatusCompareOn => "status-compare-on" [],
    StatusCompareOff => "status-compare-off" [],

    // Opening photos, loaded-photo descriptors, and opening reports.
    FileFilterPhotos => "file-filter-photos" [],
    ErrorOpenPhoto => "error-open-photo" [TECHNICAL_DETAILS],
    StatusOpeningPhoto => "status-opening-photo" ["path"],
    StatusNeedsOriginal => "status-needs-original" [],
    ErrorOpenImage => "error-open-image" [TECHNICAL_DETAILS],
    StatusPhotoLoaded => "status-photo-loaded" ["filename", "width", "height"],
    StatusPhotoLoadedForeignEdits => "status-photo-loaded-foreign-edits" ["filename", "width", "height", "fields"],
    OpeningReportTitle => "opening-report-title" ["report-kind", "filename"],
    StatusProjectPresetApplied => "status-project-preset-applied" ["preset-name"],
    ErrorOpenComparePhoto => "error-open-compare-photo" [TECHNICAL_DETAILS],
    DialogEditsSaveConfirm => "dialog-edits-save-confirm" [TECHNICAL_DETAILS],
    ErrorFileMissing => "error-file-missing" ["path"],
    ErrorPhotoMissing => "error-photo-missing" [],
    ErrorFileChanged => "error-file-changed" ["path"],
    ErrorImageNotInCatalog => "error-image-not-in-catalog" ["image"],

    // Enlargement and progress of prints. Other parts of Print are not migrated yet.
    PrintEnlarge => "print-enlarge" [],
    PrintEnlargeHint => "print-enlarge-hint" [],
    PrintEnlargeCount => "print-enlarge-count" ["count"],
    PrintEnlargeNone => "print-enlarge-none" [],
    PrintProgressPhoto => "print-progress-photo" ["current", "total"],
    PrintProgressPhotoPart => "print-progress-photo-part" ["current", "total", "percent"],
    PrintProgressPages => "print-progress-pages" [],
    PrintCancel => "print-cancel" [],
    PrintCancelHint => "print-cancel-hint" [],
    PrintStop => "print-stop" [],
    PrintStopping => "print-stopping" [],
    StatusPrintSaved => "status-print-saved" ["path"],
    StatusPrintSent => "status-print-sent" ["printer"],
    StatusPrintStopped => "status-print-stopped" [],
    ErrorPrint => "error-print" [TECHNICAL_DETAILS],
    ClosingPrintTitle => "closing-print-title" [],
    ClosingPrintWaiting => "closing-print-waiting" [],
    ClosingPrintHint => "closing-print-hint" [],
    // Import progress, reports, generated summaries, and history. Optional
    // summary sections use stable zero/nonzero keys so one complete Fluent
    // message preserves the sentence without assembling translated fragments.
    ImportSummary => "import-summary" ["state", "added", "combined", "combined-kind", "duplicates", "duplicates-kind", "found-again", "found-again-kind", "replaced", "replaced-kind", "with-sidecar", "with-sidecar-kind", "unsupported", "unsupported-kind", "failed", "failed-kind", "not-removed", "not-removed-kind", "developed", "developed-kind", "left", "left-kind"],
    ImportReportTitle => "import-report-title" [],
    ImportReportNotImported => "import-report-not-imported" [],
    ImportReportNotRemoved => "import-report-not-removed" [],
    ImportReportFailedSidecars => "import-report-failed-sidecars" [],
    ImportReportCommentIssues => "import-report-comment-issues" [],
    ImportReportForeignEditsTitle => "import-report-foreign-edits-title" [],
    ImportReportForeignEditsDescription => "import-report-foreign-edits-description" [],
    ImportReportForeignEditCount => "import-report-foreign-edit-count" ["name", "count"],
    ImportReportDevelopTitle => "import-report-develop-title" [],
    ImportReportDevelopSummary => "import-report-develop-summary" ["image", "source", "mapping-version", "process-kind", "process"],
    ImportReportDevelopCounts => "import-report-develop-counts" ["mapped", "changed", "applied"],
    DevelopFieldIssue => "develop-field-issue" ["property", "kind", "value", "value-kind"],
    TechnicalDetails => "technical-details" [TECHNICAL_DETAILS],
    StatusImportingPhotos => "status-importing-photos" [],
    StatusImportStopping => "status-import-stopping" [],
    ImportActionStop => "import-action-stop" [],
    ImportProgress => "import-progress" ["done", "total"],
    ImportJobProblem => "import-job-problem" ["state", TECHNICAL_DETAILS],
    ErrorImportNotFinished => "error-import-not-finished" [TECHNICAL_DETAILS],
    ErrorImportHistoryRead => "error-import-history-read" [TECHNICAL_DETAILS],
    ErrorImportHistory => "error-import-history" [TECHNICAL_DETAILS],
    ImportInterrupted => "import-interrupted" [],
    ImportLeftToImport => "import-left-to-import" ["count"],
    ImportActionShow => "import-action-show" [],
    ImportActionContinue => "import-action-continue" [],
    ImportActionContinueImport => "import-action-continue-import" [],
    ImportContinueHint => "import-continue-hint" [],
    ImportInterruptedCount => "import-interrupted-count" ["count"],
    ImportHistoryTitle => "import-history-title" [],
    ImportHistoryPreserved => "import-history-preserved" [],
    ImportHistoryEmpty => "import-history-empty" [],
    ImportHistoryRunning => "import-history-running" [],
    ImportHistoryUnreadable => "import-history-unreadable" [],
    ImportActionRetryFailed => "import-action-retry-failed" [],
    ImportRetryHint => "import-retry-hint" [],
    ImportActionShowReport => "import-action-show-report" [],
    ImportReportHint => "import-report-hint" [],
    ImportActionRemove => "import-action-remove" [],
    ImportRemoveHint => "import-remove-hint" [],
    ImportWaitFinished => "import-wait-finished" [],

    // Import source, folder, filter, and file choices. Dynamic values are
    // named arguments; stable select keys never contain translated labels.
    ImportNone => "import-none" [],
    ImportButton => "import-button" ["photos", "videos", "skipped", "files-kind", "skipped-kind"],
    ImportFolderInLibrary => "import-folder-in-library" [],
    ImportCreateFolderInside => "import-create-folder-inside" [],
    ImportCreateFolder => "import-create-folder" [],
    ImportFolderNameHint => "import-folder-name-hint" [],
    ImportMissingSelectPhotos => "import-missing-select-photos" [],
    ImportMissingDestination => "import-missing-destination" [],
    ImportMissingFolderName => "import-missing-folder-name" [],
    ImportFrom => "import-from" [],
    ImportFolderWithPhotos => "import-folder-with-photos" [],
    ImportMemoryCard => "import-memory-card" ["name"],
    ImportCamera => "import-camera" ["name"],
    ImportLookingForDevices => "import-looking-for-devices" [],
    ImportNoDevices => "import-no-devices" [],
    ImportSearchAgain => "import-search-again" [],
    ImportIncludeSubfolders => "import-include-subfolders" [],
    ImportCreateSourceFolders => "import-create-source-folders" [],
    ImportOnlyNewPhotos => "import-only-new-photos" [],
    ImportOnlyShowNewPhotos => "import-only-show-new-photos" [],
    ImportAllFormats => "import-all-formats" [],
    ImportSelectAll => "import-select-all" [],
    ImportSelectNone => "import-select-none" [],
    ImportPhotoSizeHint => "import-photo-size-hint" [],
    ImportCompareLibrary => "import-compare-library" ["count"],
    ImportCompareLibraryHint => "import-compare-library-hint" [],
    ImportCompareNew => "import-compare-new" ["count"],
    ImportCompareNewHint => "import-compare-new-hint" [],
    ImportFilterShown => "import-filter-shown" ["shown", "all", "selected"],
    ImportComparingLibrary => "import-comparing-library" ["checked", "all"],
    ImportLookingSimilar => "import-looking-similar" ["count"],
    ImportLibraryNotCompared => "import-library-not-compared" ["count"],
    ImportUnsupportedCount => "import-unsupported-count" ["count"],
    ImportUnreadableFolders => "import-unreadable-folders" ["count"],
    ImportNotRead => "import-not-read" [],
    ImportLookingForPhotos => "import-looking-for-photos" [],
    ImportChooseSource => "import-choose-source" [],
    ImportNoPhotos => "import-no-photos" [],
    ImportNoFilterMatch => "import-no-filter-match" [],
    ImportCompareWithLibrary => "import-compare-with-library" [],
    ImportCompareWithSimilarNew => "import-compare-with-similar-new" [],
    ImportCompareWithSimilarNewEllipsis => "import-compare-with-similar-new-ellipsis" [],
    ImportCompareWithLibraryEllipsis => "import-compare-with-library-ellipsis" [],
    ImportChoose => "import-choose" [],
    ImportCombineRawJpeg => "import-combine-raw-jpeg" [],
    ImportCombineRawJpegHint => "import-combine-raw-jpeg-hint" [],
    ImportIncludeVideos => "import-include-videos" [],
    ImportIncludeVideosHint => "import-include-videos-hint" [],
    ImportLookForSimilar => "import-look-for-similar" [],
    ImportLookForSimilarHint => "import-look-for-similar-hint" [],
    ImportSimilarLibraryHint => "import-similar-library-hint" [],
    ImportSimilarDisabledCamera => "import-similar-disabled-camera" [],
    ImportLeaveFiles => "import-leave-files" [],
    ImportCameraCopyDisabledHint => "import-camera-copy-disabled-hint" [],
    ImportCopyToFolder => "import-copy-to-folder" [],
    ImportSourceStays => "import-source-stays" [],
    ImportMoveToFolder => "import-move-to-folder" [],
    ImportMoveHint => "import-move-hint" [],
    ImportDestinationFolder => "import-destination-folder" [],
    ImportByDate => "import-by-date" [],
    ImportBackToLibraryHint => "import-back-to-library-hint" [],
    ImportFolderMissing => "import-folder-missing" ["path"],

    // New-photo presets, edits, keywords, and metadata.
    ImportNewPhotos => "import-new-photos" [],
    ImportPreset => "import-preset" [],
    ImportEdits => "import-edits" [],
    ImportKeywords => "import-keywords" [],
    ImportKeywordsExampleHint => "import-keywords-example-hint" [],
    ImportKeywordsSeparatorHint => "import-keywords-separator-hint" [],
    ImportMetadata => "import-metadata" [],
    ImportTemplateDeleted => "import-template-deleted" [],
    ImportCustomTemplateHint => "import-custom-template-hint" [],
    ImportSameAsPrevious => "import-same-as-previous" [],
    ImportPreviousEditsHint => "import-previous-edits-hint" [],
    ImportNoDevelopPresets => "import-no-develop-presets" [],
    ImportOnlyWatchedFolder => "import-only-watched-folder" [],
    ImportDelete => "import-delete" [],
    ImportDeletePresetHint => "import-delete-preset-hint" [],
    ImportSaveEllipsis => "import-save-ellipsis" [],
    ImportSavePresetHint => "import-save-preset-hint" [],
    ImportPresetNameHint => "import-preset-name-hint" [],
    ImportActionSave => "import-action-save" [],
    ImportActionReplace => "import-action-replace" [],
    ImportSavePresetsError => "import-save-presets-error" [TECHNICAL_DETAILS],
    ImportEditsAsImported => "import-edits-as-imported" [],
    ImportEditsFromLibrary => "import-edits-from-library" [],

    // Duplicate and similar-photo review. Choice, badge, side, and fact keys
    // are stable app values, not English text.
    ImportChoiceName => "import-choice-name" ["choice"],
    ImportChoiceDescription => "import-choice-description" ["choice"],
    ImportBadge => "import-badge" ["kind"],
    ImportReviewTitle => "import-review-title" ["side"],
    ImportFactsLabel => "import-facts-label" ["field"],
    ImportEditsText => "import-edits-text" ["state", "rating", "rating-kind", "variant", "variant-kind"],
    ImportLoading => "import-loading" [],
    ImportOnlySmallPreview => "import-only-small-preview" [],
    ImportAllPhotos => "import-all-photos" [],
    ImportBackToAllPhotosHint => "import-back-to-all-photos-hint" [],
    ImportPreviousPhotoHint => "import-previous-photo-hint" [],
    ImportNextPhotoHint => "import-next-photo-hint" [],
    ImportReviewSimilarLook => "import-review-similar-look" [],
    ImportReviewSameShot => "import-review-same-shot" [],
    ImportReviewCameraSame => "import-review-camera-same" [],
    ImportReviewIdentical => "import-review-identical" [],
    ImportCopyNumber => "import-copy-number" ["number"],
    ImportChoiceShortcutHint => "import-choice-shortcut-hint" ["choice", "number"],
    ImportChoiceDisabledHint => "import-choice-disabled-hint" [],
    ImportUseChoiceForAll => "import-use-choice-for-all" ["choice", "kind", "count"],
    ImportDuplicateCounts => "import-duplicate-counts" ["skip", "replace", "keep-both", "skip-kind", "replace-kind", "keep-both-kind"],
    ImportNewCounts => "import-new-counts" ["skip", "keep-both", "undecided", "skip-kind", "keep-both-kind", "undecided-kind"],
    ImportGroupText => "import-group-text" ["number", "total", "count"],
    ImportNewReviewIdentical => "import-new-review-identical" [],
    ImportNewReviewSimilar => "import-new-review-similar" [],
    ImportNewSkipDescription => "import-new-skip-description" [],
    ImportNewSkipHint => "import-new-skip-hint" [],
    ImportNewKeepBothDescription => "import-new-keep-both-description" [],
    ImportNewKeepBothHint => "import-new-keep-both-hint" [],
    ImportSwapHint => "import-swap-hint" [],
    ImportSwapButton => "import-swap-button" [],
    ImportKeepOthersHint => "import-keep-others-hint" [],
    ImportKeepOthersButton => "import-keep-others-button" [],

    // Watched-folder dialog, settings, progress, and statuses.
    ImportWatchFolderWithNewPhotos => "import-watch-folder-with-new-photos" [],
    ImportWatchCombineHint => "import-watch-combine-hint" [],
    ImportWatchShowEachLarge => "import-watch-show-each-large" [],
    ImportWatchDescription => "import-watch-description" [],
    ImportWatchFolderToWatch => "import-watch-folder-to-watch" [],
    ImportWatchImportExisting => "import-watch-import-existing" [],
    ImportWatchMissingFolder => "import-watch-missing-folder" [],
    ImportWatchTitle => "import-watch-title" [],
    ImportWatchStart => "import-watch-start" [],
    ImportWatching => "import-watching" ["folder"],
    ImportWatchSessionEnded => "import-watch-session-ended" ["count"],
    ImportWatchStopped => "import-watch-stopped" ["count"],
    ImportWatchInternalError => "import-watch-internal-error" [],
    ImportWatchNewPhotos => "import-watch-new-photos" ["count"],
    ImportWatchStop => "import-watch-stop" [],
    ImportWatchShowNewPhotos => "import-watch-show-new-photos" [],
    ImportWatchShowNewPhotosHint => "import-watch-show-new-photos-hint" [],
    ImportWatchNotImported => "import-watch-not-imported" ["count"],
    ImportWatchRetryHint => "import-watch-retry-hint" [],
    ImportWatchUnavailable => "import-watch-unavailable" [],
    ImportWatchSessionCount => "import-watch-session-count" ["name", "count"],
    ImportWatchFolderCount => "import-watch-folder-count" ["name", "count"],
}

/// One named argument value of a message request.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ArgValue<'a> {
    /// Text, inserted as the argument's value.
    Text(&'a str),
    /// A number, so that plural/select expressions can switch on it.
    Number(f64),
}

impl<'a> From<&'a str> for ArgValue<'a> {
    fn from(value: &'a str) -> Self {
        Self::Text(value)
    }
}

impl From<f64> for ArgValue<'_> {
    fn from(value: f64) -> Self {
        Self::Number(value)
    }
}

impl From<i64> for ArgValue<'_> {
    fn from(value: i64) -> Self {
        Self::Number(value as f64)
    }
}

impl From<u64> for ArgValue<'_> {
    fn from(value: u64) -> Self {
        Self::Number(value as f64)
    }
}

impl From<usize> for ArgValue<'_> {
    fn from(value: usize) -> Self {
        Self::Number(value as f64)
    }
}

/// The named arguments of one message request, checked against the registered
/// shape when the message is formatted.
#[derive(Clone, Debug, Default)]
pub struct MessageArgs<'a> {
    entries: Vec<(&'a str, ArgValue<'a>)>,
}

impl<'a> MessageArgs<'a> {
    /// No arguments.
    pub fn new() -> Self {
        Self::default()
    }

    /// Add a named argument. The name must be registered for the message.
    pub fn with(mut self, name: &'a str, value: impl Into<ArgValue<'a>>) -> Self {
        self.entries.push((name, value.into()));
        self
    }

    /// The value of a named argument, if present.
    pub fn get(&self, name: &str) -> Option<ArgValue<'a>> {
        self.entries
            .iter()
            .find(|(entry, _)| *entry == name)
            .map(|(_, value)| *value)
    }

    /// The names of the supplied arguments, in order.
    pub fn names(&self) -> impl Iterator<Item = &'a str> + '_ {
        self.entries.iter().map(|(name, _)| *name)
    }

    /// The supplied arguments, for formatting.
    pub fn entries(&self) -> impl Iterator<Item = (&'a str, ArgValue<'a>)> + '_ {
        self.entries.iter().map(|(name, value)| (*name, *value))
    }

    /// Copy the arguments into owned storage for a localization-dependent
    /// cache, such as the status bar. The cached value can then be formatted
    /// again after the active catalog changes.
    pub fn to_owned(&self) -> OwnedMessageArgs {
        OwnedMessageArgs {
            entries: self
                .entries
                .iter()
                .map(|(name, value)| {
                    let value = match value {
                        ArgValue::Text(text) => OwnedArgValue::Text((*text).to_string()),
                        ArgValue::Number(number) => OwnedArgValue::Number(*number),
                    };
                    ((*name).to_string(), value)
                })
                .collect(),
        }
    }
}

/// An owned argument value for localization-dependent cached text.
#[derive(Clone, Debug, PartialEq)]
enum OwnedArgValue {
    Text(String),
    Number(f64),
}

/// Owned named arguments that can be borrowed again for formatting.
#[derive(Clone, Debug, Default)]
pub struct OwnedMessageArgs {
    entries: Vec<(String, OwnedArgValue)>,
}

impl OwnedMessageArgs {
    /// Borrow these owned values as arguments for one formatting call.
    pub fn as_args(&self) -> MessageArgs<'_> {
        let entries = self
            .entries
            .iter()
            .map(|(name, value)| {
                let value = match value {
                    OwnedArgValue::Text(text) => ArgValue::Text(text),
                    OwnedArgValue::Number(number) => ArgValue::Number(*number),
                };
                (name.as_str(), value)
            })
            .collect();
        MessageArgs { entries }
    }
}

/// The registered shape of one message: its stable ID and named arguments.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MessageShape {
    /// The stable catalog ID.
    pub id: String,
    /// The named arguments a catalog message must accept.
    pub arguments: Vec<String>,
}

impl MessageShape {
    /// A shape with the given ID and argument names.
    pub fn new(id: &str, arguments: &[&str]) -> Self {
        Self {
            id: id.to_string(),
            arguments: arguments.iter().map(|name| (*name).to_string()).collect(),
        }
    }
}

/// Errors of a message registry.
#[derive(Debug, thiserror::Error)]
pub enum MessageRegistryError {
    /// Two shapes share one ID.
    #[error("duplicate message ID `{0}` in the message registry")]
    DuplicateId(String),
    /// A shape has no ID.
    #[error("the message registry contains an empty message ID")]
    EmptyId,
    /// A shape lists one argument name twice.
    #[error("message `{message}` registers the argument `{argument}` twice")]
    DuplicateArgument { message: String, argument: String },
}

/// All registered message shapes. Catalogs are validated against this registry.
#[derive(Clone, Debug, Default)]
pub struct MessageRegistry {
    by_id: HashMap<String, MessageShape>,
}

impl MessageRegistry {
    /// Build a registry, rejecting duplicate IDs and duplicate argument names.
    pub fn new(
        shapes: impl IntoIterator<Item = MessageShape>,
    ) -> Result<Self, MessageRegistryError> {
        let mut by_id = HashMap::new();
        for shape in shapes {
            if shape.id.is_empty() {
                return Err(MessageRegistryError::EmptyId);
            }
            let mut seen = std::collections::HashSet::new();
            for argument in &shape.arguments {
                if !seen.insert(argument) {
                    return Err(MessageRegistryError::DuplicateArgument {
                        message: shape.id.clone(),
                        argument: argument.clone(),
                    });
                }
            }
            let id = shape.id.clone();
            if by_id.insert(id.clone(), shape).is_some() {
                return Err(MessageRegistryError::DuplicateId(id));
            }
        }
        Ok(Self { by_id })
    }

    /// The registered shape of a message ID.
    pub fn get(&self, id: &str) -> Option<&MessageShape> {
        self.by_id.get(id)
    }

    /// Every registered message ID.
    pub fn ids(&self) -> impl Iterator<Item = &str> + '_ {
        self.by_id.keys().map(String::as_str)
    }

    /// How many messages are registered.
    ///
    /// Exercised by tests; formatting looks shapes up by ID.
    #[cfg_attr(not(test), allow(dead_code))]
    pub fn len(&self) -> usize {
        self.by_id.len()
    }
}

/// The registry of the app messages ([`MessageId::ALL`]).
///
/// `MessageId::ALL` cannot contain duplicates, so this cannot fail; a test
/// asserts that the registry covers every variant. The error path only logs.
pub fn app_message_registry() -> MessageRegistry {
    let shapes = MessageId::ALL
        .iter()
        .map(|id| MessageShape::new(id.as_str(), id.argument_names()));
    MessageRegistry::new(shapes).unwrap_or_else(|error| {
        tracing::error!(%error, "Invalid app message registry");
        MessageRegistry::default()
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn app_registry_covers_every_message_id() {
        let registry = app_message_registry();
        assert_eq!(registry.len(), MessageId::ALL.len());
        for id in MessageId::ALL {
            let shape = registry.get(id.as_str());
            let arguments =
                shape.map(|s| s.arguments.iter().map(String::as_str).collect::<Vec<_>>());
            assert_eq!(arguments, Some(id.argument_names().to_vec()));
        }
    }

    #[test]
    fn message_ids_are_stable_and_unique() {
        let mut seen = std::collections::HashSet::new();
        for id in MessageId::ALL {
            assert!(seen.insert(id.as_str()), "duplicate ID {}", id.as_str());
        }
        assert_eq!(MessageId::MainWindowTitle.as_str(), "main-window-title");
        assert_eq!(
            MessageId::MainWindowTitleDevelopment.as_str(),
            "main-window-title-development"
        );
        assert_eq!(MessageId::StartupErrorTitle.as_str(), "startup-error-title");
        assert_eq!(
            MessageId::StartupErrorDescription.as_str(),
            "startup-error-description"
        );
    }

    #[test]
    fn startup_error_description_takes_technical_details() {
        assert_eq!(
            MessageId::StartupErrorDescription.argument_names(),
            &[TECHNICAL_DETAILS]
        );
        assert_eq!(TECHNICAL_DETAILS, "technical-details");
        assert!(MessageId::MainWindowTitle.argument_names().is_empty());
    }

    #[test]
    fn registry_rejects_duplicate_ids_and_arguments() {
        let duplicate =
            MessageRegistry::new([MessageShape::new("a", &[]), MessageShape::new("a", &[])]);
        assert!(matches!(
            duplicate,
            Err(MessageRegistryError::DuplicateId(id)) if id == "a"
        ));
        let duplicate_argument = MessageRegistry::new([MessageShape::new("a", &["x", "x"])]);
        assert!(matches!(
            duplicate_argument,
            Err(MessageRegistryError::DuplicateArgument { .. })
        ));
        assert!(matches!(
            MessageRegistry::new([MessageShape::new("", &[])]),
            Err(MessageRegistryError::EmptyId)
        ));
    }

    #[test]
    fn message_args_collect_named_values() {
        let args = MessageArgs::new()
            .with("count", 2_i64)
            .with("name", "photo");
        assert_eq!(args.get("count"), Some(ArgValue::Number(2.0)));
        assert_eq!(args.get("name"), Some(ArgValue::Text("photo")));
        assert_eq!(args.get("missing"), None);
        assert_eq!(args.names().collect::<Vec<_>>(), vec!["count", "name"]);
        assert!(MessageArgs::new().names().next().is_none());
    }

    #[test]
    fn owned_message_args_preserve_names_values_and_order() {
        let name = String::from("photo");
        let args = MessageArgs::new()
            .with("name", name.as_str())
            .with("count", 2_i64);
        let owned = args.to_owned();
        drop(args);
        drop(name);

        let borrowed = owned.as_args();
        assert_eq!(borrowed.names().collect::<Vec<_>>(), vec!["name", "count"]);
        assert_eq!(borrowed.get("name"), Some(ArgValue::Text("photo")));
        assert_eq!(borrowed.get("count"), Some(ArgValue::Number(2.0)));
    }
}
