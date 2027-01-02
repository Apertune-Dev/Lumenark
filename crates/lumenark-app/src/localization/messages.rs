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
    /// Where the log is, because the app has no window to show it.
    StartupErrorLog => "startup-error-log" ["path"],

    // Application shell and status foundation.
    StatusReady => "status-ready" [],
    StatusUsesCpu => "status-uses-cpu" [TECHNICAL_DETAILS],
    StatusWithoutEffect => "status-without-effect" ["name", TECHNICAL_DETAILS],
    ErrorFolderOpen => "error-folder-open" [TECHNICAL_DETAILS],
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
    MenuReportProblem => "menu-report-problem" [],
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
    CrashTitle => "crash-title" [],
    CrashText => "crash-text" [],
    CrashShowReport => "crash-show-report" [],
    CrashNotNow => "crash-not-now" [],
    ReportTitle => "report-title" [],
    ReportIntroduction => "report-introduction" [],
    ReportCurrentSession => "report-current-session" [],
    ReportCrashedSession => "report-crashed-session" ["time"],
    ReportFormHint => "report-form-hint" [],
    ReportCopyAndOpenForm => "report-copy-and-open-form" [],
    ReportCopied => "report-copied" [],
    DeviceLostSaved => "device-lost-saved" [],
    DeviceLostUnsaved => "device-lost-unsaved" [],
    ExitSaveError => "exit-save-error" [TECHNICAL_DETAILS],
    StatusPhotoCount => "status-photo-count" ["count"],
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

    // A damaged library: repairing it, restoring a backup, or starting again.
    RecoveryChecking => "recovery-checking" [],
    RecoveryRepairing => "recovery-repairing" [],
    RecoveryReplacing => "recovery-replacing" [],
    RecoveryReason => "recovery-reason" ["kind", "path", "found", "supported", TECHNICAL_DETAILS],
    RecoveryDamagedTitle => "recovery-damaged-title" [],
    RecoveryDamagedText => "recovery-damaged-text" [],
    RecoveryDamagedOpen => "recovery-damaged-open" [],
    RecoveryWait => "recovery-wait" [],
    RecoveryRepair => "recovery-repair" [],
    RecoveryShowBackups => "recovery-show-backups" [],
    RecoveryNotNow => "recovery-not-now" [],
    RecoveryClose => "recovery-close" [],
    RecoveryTryAgain => "recovery-try-again" [],
    RecoveryIncompleteTitle => "recovery-incomplete-title" [],
    RecoverySavedPhotos => "recovery-saved-photos" ["count"],
    RecoveryLostPhotos => "recovery-lost-photos" ["count"],
    RecoveryLostEdits => "recovery-lost-edits" ["count"],
    RecoveryLostOthers => "recovery-lost-others" ["count"],
    RecoveryLeftProjects => "recovery-left-projects" [],
    RecoveryLostFiles => "recovery-lost-files" [],
    RecoveryCopyFiles => "recovery-copy-files" [],
    RecoveryBackup => "recovery-backup" ["time", "count"],
    RecoveryNoBackup => "recovery-no-backup" [],
    RecoveryKept => "recovery-kept" [],
    RecoveryUseRepaired => "recovery-use-repaired" [],
    RecoveryRestore => "recovery-restore" [],
    RecoveryFailedTitle => "recovery-failed-title" [],
    RecoveryEmpty => "recovery-empty" [],
    RecoveryEmptyTitle => "recovery-empty-title" [],
    RecoveryEmptyText => "recovery-empty-text" [],
    RecoveryEmptyAccept => "recovery-empty-accept" [],
    RecoveryStatusRepaired => "recovery-status-repaired" ["count", "path"],
    RecoveryStatusReplaced => "recovery-status-replaced" ["path"],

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
    SettingsPageContentCredentials => "settings-page-content-credentials" [],
    // Content Credentials: updating the trust lists (ADR-065).
    /// Where the lists come from, that nothing about photos is sent, and that
    /// updates are off by default.
    ContentCredentialsUpdatesDescription => "content-credentials-updates-description" [],
    /// The toggle for updating the lists.
    ContentCredentialsUpdates => "content-credentials-updates" [],
    /// The button that downloads the lists now.
    ContentCredentialsUpdateNow => "content-credentials-update-now" [],
    /// The issue date of the list that is used.
    ContentCredentialsListDate => "content-credentials-list-date" ["date"],
    /// The last problem with an update.
    ContentCredentialsUpdateFailed => "content-credentials-update-failed" ["error"],
    /// Status message after a successful update.
    ContentCredentialsUpdated => "content-credentials-updated" ["date"],
    /// Status message when the list in use is already the newest.
    ContentCredentialsAlreadyNewest => "content-credentials-already-newest" ["date"],
    /// Status message when turning updates off could not remove the lists.
    ContentCredentialsRemoveFailed => "content-credentials-remove-failed" ["error"],
    // Content Credentials of a photo: the mark in the info panel and the
    // window with the details. All names and texts come from the file and
    // stay raw values, shown as plain text.
    /// The mark when the signature fits and the signer is trusted.
    CredentialsMarkSigned => "credentials-mark-signed" ["signer"],
    /// The mark when the signature fits but the signer gave no name.
    CredentialsMarkSignedNoName => "credentials-mark-signed-no-name" [],
    /// The mark when the signer is not on the trust list.
    CredentialsMarkUnknownSigner => "credentials-mark-unknown-signer" [],
    /// The mark when the photo was changed after it was signed.
    CredentialsMarkChanged => "credentials-mark-changed" [],
    /// The mark when the credentials cannot be read.
    CredentialsMarkUnreadable => "credentials-mark-unreadable" [],
    /// The mark when the photo names an address for its credentials.
    CredentialsMarkStoredElsewhere => "credentials-mark-stored-elsewhere" [],
    /// The title of the window with the details.
    CredentialsDetailsTitle => "credentials-details-title" [],
    /// The state line when the signer is trusted.
    CredentialsDetailsStateTrusted => "credentials-details-state-trusted" [],
    /// The state line when the signer is not on the trust list.
    CredentialsDetailsStateUnknown => "credentials-details-state-unknown" [],
    /// The state line when the photo was changed after signing.
    CredentialsDetailsStateChanged => "credentials-details-state-changed" [],
    /// Row label for the name of the signer.
    CredentialsSigner => "credentials-signer" [],
    /// Row label for the issuer of the certificate.
    CredentialsSignerIssuer => "credentials-signer-issuer" [],
    /// Row label for the time of the signature.
    CredentialsSigningTime => "credentials-signing-time" [],
    /// Row label for the device or program that made the credentials.
    CredentialsGenerator => "credentials-generator" [],
    /// Row label for the kinds of edits in the credentials.
    CredentialsActions => "credentials-actions" [],
    /// Shown when the credentials say that AI was used.
    CredentialsAiUsed => "credentials-ai-used" [],
    /// Heading for the earlier versions in the credentials.
    CredentialsIngredients => "credentials-ingredients" [],
    /// State of an earlier version whose signature fits.
    CredentialsIngredientValid => "credentials-ingredient-valid" [],
    /// State of an earlier version that was changed after signing.
    CredentialsIngredientChanged => "credentials-ingredient-changed" [],
    /// State of an earlier version that could not be checked.
    CredentialsIngredientUnknown => "credentials-ingredient-unknown" [],
    /// The issue date of the trust list that was used.
    CredentialsTrustListDate => "credentials-trust-list-date" ["date"],
    // Codec settings and neutral capability/guidance descriptors.
    /// Stable keys: built-in, installed, fallback, not-offered, missing.
    CodecAvailability => "codec-availability" ["status"],
    /// Stable keys: opening, exporting.
    CodecOperation => "codec-operation" ["operation"],
    CodecProviderBuiltIn => "codec-provider-built-in" [],
    CodecProviderOriginalFileCopy => "codec-provider-original-file-copy" [],
    /// `provider` is the raw technical library name, such as rav1e.
    CodecProviderBundled => "codec-provider-bundled" ["provider"],
    /// The registry's legacy platform-independent HEIC guidance. This is
    /// deliberately distinct from the Library's OS-specific HeicDecode message.
    CodecMissingHeicRegistry => "codec-missing-heic-registry" [],
    /// Stable keys for known non-missing details; missing guidance reuses the
    /// LibraryMissingCodec messages through their shared MissingCodecKind mapping.
    CodecDetail => "codec-detail" ["detail"],
    CodecFormatVideo => "codec-format-video" [],
    CodecSettingsDescription => "codec-settings-description" [],
    CodecSettingsRescan => "codec-settings-rescan" [],
    CodecSettingsRescanHint => "codec-settings-rescan-hint" [],
    CodecSettingsRescanStatus => "codec-settings-rescan-status" [],
    CodecSettingsFormatHeader => "codec-settings-format-header" [],
    CodecSettingsOperationHeader => "codec-settings-operation-header" [],
    CodecSettingsStatusHeader => "codec-settings-status-header" [],
    CodecSettingsProviderHeader => "codec-settings-provider-header" [],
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
    LanguageOpenFolder => "language-open-folder" [],
    LanguageOpenFolderHint => "language-open-folder-hint" [],
    LanguageProgress => "language-progress" ["translated", "total"],
    LanguageFileBroken => "language-file-broken" ["file", TECHNICAL_DETAILS],
    LanguageFileSaysEnglish => "language-file-says-english" ["file"],
    LanguageFileRightToLeft => "language-file-right-to-left" ["file"],
    LanguageFileOutdated => "language-file-outdated" ["file", "count"],
    LanguageSystemEffective => "language-system-effective" ["active-name", "active-tag"],
    SettingsProfilesTitle => "settings-profiles-title" [],
    SettingsProfilesDescription => "settings-profiles-description" [],
    SettingsStartWith => "settings-start-with" [],
    SettingsShowFilmstrip => "settings-show-filmstrip" [],
    SettingsReadAhead => "settings-read-ahead" [],
    SettingsReadAheadHint => "settings-read-ahead-hint" [],
    SettingsHistogram => "settings-histogram" [],
    HistogramBrightness => "histogram-brightness" [],
    SettingsShowPhotoMap => "settings-show-photo-map" [],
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
    ProfileImportMissingPath => "profile-import-missing-path" ["kind", "path"],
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
    SettingsWatermarkOpacity => "settings-watermark-opacity" [],
    SettingsWatermarkColor => "settings-watermark-color" [],
    SettingsWatermarkKind => "settings-watermark-kind" [],
    SettingsWatermarkLogo => "settings-watermark-logo" [],
    SettingsWatermarkTextHint => "settings-watermark-text-hint" [],
    SettingsWatermarkFont => "settings-watermark-font" [],
    SettingsWatermarkFontStandard => "settings-watermark-font-standard" [],
    SettingsWatermarkChooseLogo => "settings-watermark-choose-logo" [],
    SettingsWatermarkChooseLogoHint => "settings-watermark-choose-logo-hint" [],
    SettingsWatermarkNoLogo => "settings-watermark-no-logo" [],
    SettingsWatermarkCopyingLogo => "settings-watermark-copying-logo" [],
    SettingsWatermarkLogoFilter => "settings-watermark-logo-filter" [],
    SettingsWatermarkSizeHint => "settings-watermark-size-hint" [],
    SettingsWatermarkMoveSideways => "settings-watermark-move-sideways" [],
    SettingsWatermarkMoveUpright => "settings-watermark-move-upright" [],
    SettingsWatermarkMoveHint => "settings-watermark-move-hint" [],
    SettingsWatermarkUnknownCharacters => "settings-watermark-unknown-characters" [],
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
    ErrorWatermarkLogo => "error-watermark-logo" ["technical-details"],
    ErrorWatermarkPreview => "error-watermark-preview" ["technical-details"],
    ErrorWatermarkLogoMissing => "error-watermark-logo-missing" ["name"],
    ErrorWatermarkLogoNotChosen => "error-watermark-logo-not-chosen" [],
    ErrorWatermarkLogoInvisible => "error-watermark-logo-invisible" ["name"],
    ErrorWatermarkLogoFormat => "error-watermark-logo-format" ["name"],
    ErrorWatermarkLogoTooLarge => "error-watermark-logo-too-large" ["name"],
    ErrorWatermarkFontMissing => "error-watermark-font-missing" ["font"],
    ErrorPhotoMissing => "error-photo-missing" [],
    ErrorFileChanged => "error-file-changed" ["path"],
    ErrorProjectFolderNotFound => "error-project-folder-not-found" ["project", "path"],
    ErrorImageNotInCatalog => "error-image-not-in-catalog" ["image"],

    // Structured service errors: file operations, backup, destination, camera,
    // and import/job state. Paths, camera names, and version numbers are values.
    ErrorBackupMissing => "error-backup-missing" ["path"],
    ErrorRestoreFromItself => "error-restore-from-itself" [],
    ErrorDamagedCopy => "error-damaged-copy" [],
    ErrorWouldOverwriteOriginal => "error-would-overwrite-original" ["path"],
    ErrorDestinationExists => "error-destination-exists" ["path"],
    ErrorDestinationRequired => "error-destination-required" [],
    ErrorFolderMissing => "error-folder-missing" ["path"],
    ErrorSourceMissing => "error-source-missing" ["path"],
    ErrorDestinationMissing => "error-destination-missing" ["path"],
    ErrorCopyChanged => "error-copy-changed" ["path"],
    ErrorCameraLocked => "error-camera-locked" [],
    ErrorCameraInUse => "error-camera-in-use" [],
    ErrorCameraNotAllowed => "error-camera-not-allowed" [],
    ErrorCameraDisconnected => "error-camera-disconnected" [],
    ErrorCameraMissing => "error-camera-missing" ["camera"],
    ErrorPhotoNotOnCamera => "error-photo-not-on-camera" [],
    ErrorJobMissing => "error-job-missing" [],
    ErrorJobRunning => "error-job-running" [],
    ErrorJobNotStartable => "error-job-not-startable" [],
    ErrorJobVersion => "error-job-version" ["version"],

    // Remaining structured service errors: sharing, camera rules, repairs,
    // layers/masks, people/sky/lines detection, export, presets, and mixed
    // variants whose raw payloads stay identified technical details.
    // Paths, names, IDs, and pre-formatted numbers are values; raw diagnostic
    // payloads are never claimed as translated.
    ErrorStillShared => "error-still-shared" [],
    ErrorNoCameraJpeg => "error-no-camera-jpeg" [],
    ErrorDestinationOnCamera => "error-destination-on-camera" [],
    ErrorCameraNotWatchable => "error-camera-not-watchable" [],
    ErrorRelativeDestination => "error-relative-destination" [],
    ErrorNestedRule => "error-nested-rule" [],
    ErrorNoRepairSource => "error-no-repair-source" [],
    ErrorRepairNotFound => "error-repair-not-found" [],
    ErrorUnknownEnlargementNetwork => "error-unknown-enlargement-network" [],
    ErrorUnknownDenoiseNetwork => "error-unknown-denoise-network" [],
    ErrorCancelled => "error-cancelled" [],
    ErrorNoSubject => "error-no-subject" [],
    ErrorNoPeople => "error-no-people" [],
    ErrorNoFaces => "error-no-faces" [],
    ErrorNoSky => "error-no-sky" [],
    ErrorLensProfileLibraryFull => "error-lens-profile-library-full" [],
    ErrorNoLines => "error-no-lines" [],
    ErrorNothingToGroup => "error-nothing-to-group" [],
    ErrorReimportChanged => "error-reimport-changed" ["path"],
    ErrorFileOfOtherPhoto => "error-file-of-other-photo" ["path"],
    ErrorDifferentFile => "error-different-file" ["path"],
    ErrorDifferentKind => "error-different-kind" ["path"],
    ErrorPresetMissing => "error-preset-missing" ["preset"],
    ErrorCameraAmbiguous => "error-camera-ambiguous" ["camera"],
    ErrorNotABrush => "error-not-a-brush" ["index"],
    ErrorMaskIndexOutOfBounds => "error-mask-index-out-of-bounds" ["index"],
    ErrorLayerNotFound => "error-layer-not-found" ["layer"],
    ErrorNotAGroup => "error-not-a-group" ["layer"],
    ErrorMergedNotAdded => "error-merged-not-added" [TECHNICAL_DETAILS, "path"],
    ErrorCameraReported => "error-camera-reported" [TECHNICAL_DETAILS],
    ErrorJobStore => "error-job-store" [TECHNICAL_DETAILS],
    ErrorJobDamaged => "error-job-damaged" [TECHNICAL_DETAILS],
    ErrorNetwork => "error-network" [TECHNICAL_DETAILS],
    ErrorTemplateFile => "error-template-file" ["problem-kind", "problem-index", "problem-name-debug", "problem-version", "problem-expected", "mask-kind", "mask-width", "mask-height", TECHNICAL_DETAILS],
    ErrorLookFile => "error-look-file" ["name", TECHNICAL_DETAILS],
    ErrorLensProfileFile => "error-lens-profile-file" ["name", TECHNICAL_DETAILS],
    ErrorInvalidParameter => "error-invalid-parameter" [TECHNICAL_DETAILS],

    // UI-displayed ImageError variants mapped at the app boundary through the
    // ServiceError::Image delegation. Only variants with a verified
    // mapper-routed UI display path are included; internal/log-only/MCP-only
    // diagnostics keep the raw fallback. Mixed variants keep raw payloads as
    // identified technical details. Paths, format/operation names, and
    // pre-formatted numbers are values; raw diagnostic payloads are never
    // claimed as translated.
    ErrorImageDecode => "error-image-decode" ["path", TECHNICAL_DETAILS],
    ErrorImageHeif => "error-image-heif" ["path", TECHNICAL_DETAILS],
    ErrorImageCodec => "error-image-codec" ["operation", "format", "path", TECHNICAL_DETAILS],
    ErrorImageUnsupportedFormat => "error-image-unsupported-format" ["format"],
    ErrorImageLensCorrection => "error-image-lens-correction" [],
    ErrorImageIo => "error-image-io" [TECHNICAL_DETAILS],
    ErrorImageInvalidDimensions => "error-image-invalid-dimensions" ["width", "height"],
    // Raw is mapped in image_error_message and displayed through the
    // ServiceError::Merge delegation (MergeError::Image first-phase at
    // merge_window.rs:213); ServiceError::Image does not display Raw directly
    // today, so the ServiceError::Image delegation keeps the raw fallback for
    // Raw.
    ErrorImageRaw => "error-image-raw" ["path", TECHNICAL_DETAILS],

    // UI-displayed MergeError variants mapped at the app boundary through the
    // ServiceError::Merge delegation. Only variants with a verified
    // mapper-routed UI display path are included; Cancelled keeps the raw
    // fallback (the app guard at merge_window.rs:210-212 shows
    // StatusMergingStopped instead). File-name payloads use the same
    // file_name fallback as the previous Display (merge.rs:101-103); raw
    // diagnostic payloads stay identified technical details. MergeError::Image
    // delegates to image_error_message.
    ErrorMergeCount => "error-merge-count" ["count"],
    ErrorMergeNotRaw => "error-merge-not-raw" ["name"],
    ErrorMergeOtherCamera => "error-merge-other-camera" ["name"],
    ErrorMergeOtherSize => "error-merge-other-size" ["name"],
    ErrorMergeUnknownExposure => "error-merge-unknown-exposure" ["name"],
    ErrorMergeOtherScene => "error-merge-other-scene" ["name"],
    ErrorMergeSameExposure => "error-merge-same-exposure" [],
    ErrorMergeOtherFocalLength => "error-merge-other-focal-length" ["name"],
    ErrorMergeNoOverlap => "error-merge-no-overlap" ["name"],
    ErrorMergeMoved => "error-merge-moved" [],
    ErrorMergeWrite => "error-merge-write" [TECHNICAL_DETAILS],

    // UI-displayed CatalogError variants mapped at the app boundary through
    // the ServiceError::Catalog delegation. Only variants with a verified
    // mapper-routed UI display path are included; AlreadyExists, InUse, Io,
    // and Audit keep the raw fallback. The five custom-metadata variants stay
    // owned by custom_metadata_error_message. The four already-mapped arms
    // (EditedElsewhere, NoOriginal, NotAllowed, ImageNotFound) are handled
    // before the delegation arm. CatalogError::Edits(CoreError) delegates to
    // core_error_edits_message, whose messages bake in the "Cannot read or
    // write edits: " wrapper prefix. Paths, names, and pre-formatted numbers
    // are values; raw diagnostic payloads stay identified technical details.
    ErrorCatalogDatabase => "error-catalog-database" [TECHNICAL_DETAILS],
    ErrorCatalogNotFound => "error-catalog-not-found" ["path"],
    ErrorCatalogUnsupportedVersion => "error-catalog-unsupported-version" ["found", "supported"],
    ErrorCatalogNameExists => "error-catalog-name-exists" ["name"],
    ErrorCatalogEntryNotFound => "error-catalog-entry-not-found" [],
    ErrorCatalogInsideItself => "error-catalog-inside-itself" [],
    ErrorCatalogSmartFolder => "error-catalog-smart-folder" [],
    ErrorCatalogProjectNesting => "error-catalog-project-nesting" [],
    ErrorCatalogRule => "error-catalog-rule" [TECHNICAL_DETAILS],
    ErrorCatalogInvalidKeyword => "error-catalog-invalid-keyword" [],
    ErrorCatalogDamaged => "error-catalog-damaged" [TECHNICAL_DETAILS],
    ErrorCatalogInvalidComment => "error-catalog-invalid-comment" [TECHNICAL_DETAILS],
    // CoreError variants arriving through CatalogError::Edits(CoreError),
    // with the "Cannot read or write edits: " wrapper prefix baked into each
    // message (mirroring the PR #305 plugin pattern). InvalidCustomMetadata
    // and InvalidComment are excluded as CoreError values (flattened before
    // display) and keep the raw fallback.
    ErrorCatalogEditsSerialization => "error-catalog-edits-serialization" [TECHNICAL_DETAILS],
    ErrorCatalogEditsUnsupportedEditVersion => "error-catalog-edits-unsupported-edit-version" ["found", "supported"],
    ErrorCatalogEditsUnsupportedCaptureTimeVersion => "error-catalog-edits-unsupported-capture-time-version" ["found", "supported"],
    ErrorCatalogEditsInvalidCaptureTimeDetails => "error-catalog-edits-invalid-capture-time-details" [TECHNICAL_DETAILS],
    // CoreError variants arriving through ServiceError::Template(CoreError),
    // with the "The template cannot be used: " wrapper prefix baked into each
    // message. Only Serialization and UnsupportedEditVersion have verified
    // mapper-routed UI paths (layer_templates.rs:339, :429, :492); all other
    // inner variants keep the raw fallback.
    ErrorTemplateSerialization => "error-template-serialization" [TECHNICAL_DETAILS],
    ErrorTemplateUnsupportedEditVersion => "error-template-unsupported-edit-version" ["found", "supported"],

    // UI-displayed PeopleError variants mapped at the app boundary through the
    // ServiceError::People delegation. PeopleError has a single variant,
    // Model(String), whose outer structure maps here while the raw payload
    // string stays an identified technical detail. Verified mapper-routed UI
    // display paths: develop/people_tool.rs:261, develop/repair_search.rs:332,
    // develop/area_tools.rs:428, develop/layer_templates.rs:460 (all via
    // show_task_error). The services-side batch template path
    // (develop/layer_template.rs:832-834) is log-only and stays raw.
    ErrorPeopleModel => "error-people-model" [TECHNICAL_DETAILS],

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
    ErrorPrinterList => "error-printer-list" [TECHNICAL_DETAILS],
    ClosingPrintTitle => "closing-print-title" [],
    ClosingPrintWaiting => "closing-print-waiting" [],
    ClosingPrintHint => "closing-print-hint" [],

    // Backup, restore, add-on reports, and Backup-owned closing dialogs.
    BackupWindowTitle => "backup-window-title" [],
    BackupContents => "backup-contents" [],
    BackupFileFilterCatalogs => "backup-file-filter-catalogs" [],
    /// `interval` is a stable BackupInterval key.
    BackupIntervalName => "backup-interval-name" ["interval"],
    BackupIntervalHint => "backup-interval-hint" [],
    /// `kind` is a stable BackupKind key.
    BackupKindName => "backup-kind-name" ["kind"],
    /// `kind` is a stable AddOnKind key.
    BackupAddOnKindName => "backup-add-on-kind-name" ["kind"],
    /// `size` is the raw, previously formatted numeric readout; units stay exact.
    BackupSizeKilobytes => "backup-size-kilobytes" ["size"],
    BackupSizeMegabytes => "backup-size-megabytes" ["size"],
    BackupAskWhenClosing => "backup-ask-when-closing" [],
    BackupAskMe => "backup-ask-me" [],
    BackupAndKeep => "backup-and-keep" [],
    BackupKeepHint => "backup-keep-hint" [],
    BackupFolderButton => "backup-folder-button" [],
    BackupFolderHint => "backup-folder-hint" [],
    BackupDefaultFolder => "backup-default-folder" [],
    BackupBackUpNow => "backup-back-up-now" [],
    BackupNoBackups => "backup-no-backups" [],
    BackupRestoreButton => "backup-restore-button" [],
    BackupRestoreFromFile => "backup-restore-from-file" [],
    BackupRestoreFromFileHint => "backup-restore-from-file-hint" [],
    BackupRestorePageButton => "backup-restore-page-button" [],
    BackupProgress => "backup-progress" [],
    BackupRestoringProgress => "backup-restoring-progress" [],
    BackupUpdateProgress => "backup-update-progress" [],
    /// `path` is the raw backup path.
    BackupStatusBackedUp => "backup-status-backed-up" ["path"],
    /// `path` is the raw backup path.
    BackupStatusUpdated => "backup-status-updated" ["path"],
    BackupCloseHubRecovery => "backup-close-hub-recovery" [],
    BackupCatalogRestoreHint => "backup-catalog-restore-hint" [],
    /// Stable `kind` keys select structured failures; `path`, `found`,
    /// `supported`, and `technical-details` are raw values. Unknown errors use
    /// the `raw` branch and retain their diagnostic verbatim.
    BackupErrorUpdate => "backup-error-update" ["kind", "path", "found", "supported", TECHNICAL_DETAILS],
    BackupErrorClosing => "backup-error-closing" ["kind", "path", "found", "supported", TECHNICAL_DETAILS],
    BackupErrorCreate => "backup-error-create" ["kind", "path", "found", "supported", TECHNICAL_DETAILS],
    BackupErrorList => "backup-error-list" ["kind", "path", "found", "supported", TECHNICAL_DETAILS],
    BackupErrorRestore => "backup-error-restore" ["kind", "path", "found", "supported", TECHNICAL_DETAILS],
    BackupCatalogOpenStatus => "backup-catalog-open-status" ["kind", "path", "found", "supported", TECHNICAL_DETAILS],
    BackupCatalogOpenProblem => "backup-catalog-open-problem" ["kind", "path", "found", "supported", TECHNICAL_DETAILS],
    ClosingBackupQuestion => "closing-backup-question" [],
    ClosingBackupAccept => "closing-backup-accept" [],
    ClosingBackupWithout => "closing-backup-without" [],
    ClosingBackupFailedTitle => "closing-backup-failed-title" [],
    ClosingBackupCloseAnyway => "closing-backup-close-anyway" [],
    ClosingExportTitle => "closing-export-title" [],
    ClosingExportWaitingCurrent => "closing-export-waiting-current" [],
    ClosingExportWaiting => "closing-export-waiting" [],
    ClosingExportHint => "closing-export-hint" [],
    ClosingWorkFinish => "closing-work-finish" [],
    ClosingWorkStop => "closing-work-stop" [],
    ClosingWorkCancelHint => "closing-work-cancel-hint" [],
    UpdatingFailedTitle => "updating-failed-title" [],
    UpdatingWarning => "updating-warning" [],
    UpdatingContinue => "updating-continue" [],
    UpdatingClose => "updating-close" [],
    /// `name` is the raw chosen filename.
    BackupRestoreFileQuestion => "backup-restore-file-question" ["name"],
    /// `time` is the raw, previously formatted backup timestamp.
    BackupRestoreListQuestion => "backup-restore-list-question" ["time"],
    BackupRestoreQuestionText => "backup-restore-question-text" [],
    BackupRestoreAccept => "backup-restore-accept" [],
    BackupRestoreWithSettings => "backup-restore-with-settings" [],
    BackupRestoreWithSettingsHint => "backup-restore-with-settings-hint" [],
    BackupRestoreAddsMissing => "backup-restore-adds-missing" [],
    /// Presence arguments use stable zero/nonzero, missing/other, and
    /// none/present keys. `count` and `added` are numeric plural operands;
    /// `added` is only an aggregate count, never a per-kind breakdown.
    /// `damaged` and `problem` are raw path/complete problem values.
    BackupRestoreResult => "backup-restore-result" ["count", "damaged-kind", "damaged", "settings-kind", "problem-kind", "problem", "added-kind", "added"],
    /// `technical-details` is the raw I/O diagnostic from RestoredSettings::Failed.
    BackupSettingsRestoreFailed => "backup-settings-restore-failed" [TECHNICAL_DETAILS],
    BackupAddOnsTitle => "backup-add-ons-title" [],
    BackupAddOnsMissingLabel => "backup-add-ons-missing-label" [],
    BackupAddOnsMissingHelp => "backup-add-ons-missing-help" [],
    BackupAddOnsFailedLabel => "backup-add-ons-failed-label" [],
    BackupAddOnsOtherVersionsLabel => "backup-add-ons-other-versions-label" [],
    BackupAddOnFailureLookList => "backup-add-on-failure-look-list" [],
    BackupAddOnFailurePluginDisabledList => "backup-add-on-failure-plugin-disabled-list" [],
    /// Complete one/two/many list messages. `rest` is freshly rendered for
    /// each call and is never cached as a prelocalized nested fragment.
    BackupAddOnListOne => "backup-add-on-list-one" ["name"],
    BackupAddOnListTwo => "backup-add-on-list-two" ["first", "second"],
    BackupAddOnListMany => "backup-add-on-list-many" ["first", "rest"],

    // Shared with the parent Import session (coordinated 2026-12-28): these two
    // IDs are owned by that session. Identical copies live here so this branch
    // compiles and tests independently; integration keeps exactly one copy of
    // each and resolves the overlap.
    /// A raw, unstructured diagnostic, identified as technical details.
    TechnicalDetails => "technical-details" [TECHNICAL_DETAILS],
    /// One foreign develop field issue: the raw property name, a stable kind
    /// key, the raw value, and whether a value exists (zero/nonzero).
    DevelopFieldIssue => "develop-field-issue" ["property", "kind", "value", "value-kind"],

    // Shared count messages (coordinated with the parent session; integration
    // keeps one copy of each). StatusPhotoCount above covers photo-only counts.
    /// A count of videos alone.
    StatusVideoCount => "status-video-count" ["count"],
    /// A combined count of photos and videos, as one complete message.
    StatusPhotoAndVideoCount => "status-photo-and-video-count" ["photos", "videos"],

    // Generic action labels shared by several Library dialogs.
    ActionSave => "action-save" [],
    ActionAdd => "action-add" [],
    ActionDelete => "action-delete" [],
    ActionEdit => "action-edit" [],
    ActionRemove => "action-remove" [],
    ActionReplace => "action-replace" [],
    ActionRename => "action-rename" [],
    ActionChange => "action-change" [],
    ActionStop => "action-stop" [],
    ActionMerge => "action-merge" [],
    LibraryStopping => "library-stopping" [],

    // Library module: the view, grid, loupe, and compare.
    ErrorLibraryRead => "library-error-read" [TECHNICAL_DETAILS],
    ErrorLibraryChange => "library-error-change" [TECHNICAL_DETAILS],
    StatusOpeningVideo => "library-status-opening-video" ["filename"],
    StatusRemovedFromFolder => "library-status-removed-from-folder" ["count"],
    StatusKeywordRemoved => "library-status-keyword-removed" ["count"],
    LibraryNotAvailable => "library-not-available" [],
    LibraryOpenPhoto => "library-open-photo" [],
    LibraryNoMatch => "library-no-match" [],
    LibraryNoPhotosHere => "library-no-photos-here" [],
    LibraryEmpty => "library-empty" [],
    LibraryImportPhotos => "library-import-photos" [],
    LibraryCopyBadge => "library-copy-badge" ["variant"],
    LibraryNewFeedbackBadge => "library-new-feedback-badge" ["count"],
    LibraryMissing => "library-missing" [],
    LibraryOpen => "library-open" [],
    LibraryExport => "library-export" [],
    LibraryExportHint => "library-export-hint" [],
    LibraryEditsMenu => "library-edits-menu" [],
    LibraryEditsMenuHint => "library-edits-menu-hint" [],
    LibraryFoldersMenu => "library-folders-menu" [],
    LibraryChangeCaptureTime => "library-change-capture-time" [],
    LibraryChangeCaptureTimeHint => "library-change-capture-time-hint" [],
    LibraryRemoveFromLibrary => "library-remove-from-library" [],
    LibraryDeleteFromDisk => "library-delete-from-disk" [],
    LibraryDeleteFromDiskHint => "library-delete-from-disk-hint" [],
    LibraryOpenHintVideo => "library-open-hint-video" [],
    LibraryOpenHintAwaited => "library-open-hint-awaited" [],
    LibraryOpenHintEdit => "library-open-hint-edit" [],
    LibraryNoPreview => "library-no-preview" [],
    LibraryMissingCodecHeic => "library-missing-codec-heic" ["os"],
    LibraryMissingCodecAvif => "library-missing-codec-avif" ["os"],
    LibraryMissingCodecJxl => "library-missing-codec-jxl" ["os"],
    LibraryMissingCodecWebpDecode => "library-missing-codec-webp-decode" ["os"],
    LibraryMissingCodecWebpExport => "library-missing-codec-webp-export" ["os"],
    LibraryNotForVideos => "library-not-for-videos" [],
    LibraryBackToGrid => "library-back-to-grid" [],
    LibraryNoReferencePhoto => "library-no-reference-photo" [],
    LibraryLoading => "library-loading" [],
    LibraryReference => "library-reference" [],
    LibraryCandidate => "library-candidate" [],
    LibraryPreviousCandidate => "library-previous-candidate" [],
    LibraryNextCandidate => "library-next-candidate" [],
    LibraryRightFilename => "library-right-filename" ["filename"],
    LibraryNoPhotoSelected => "library-no-photo-selected" [],
    LibraryBackToGridButton => "library-back-to-grid-button" [],
    LibraryPreviousPhoto => "library-previous-photo" [],
    LibraryNextPhoto => "library-next-photo" [],
    LibraryPositionOf => "library-position-of" ["position", "total"],
    LibraryGrid => "library-grid" [],
    ErrorComparePreview => "library-error-compare-preview" [TECHNICAL_DETAILS],
    ErrorPreviewUpdate => "library-error-preview-update" [TECHNICAL_DETAILS],

    // Library sidebar: places, folder and keyword trees, and their menus.
    LibraryWatchFolder => "library-watch-folder" [],
    LibraryWatchFolderHint => "library-watch-folder-hint" [],
    LibraryFindSimilar => "library-find-similar" [],
    LibraryFindSimilarHint => "library-find-similar-hint" [],
    LibraryAllPhotos => "library-all-photos" [],
    LibraryUnsorted => "library-unsorted" [],
    LibraryProjects => "library-projects" [],
    LibraryFolders => "library-folders" [],
    LibraryKeywords => "library-keywords" [],
    LibraryProjectsEmpty => "library-projects-empty" [],
    LibraryFoldersEmpty => "library-folders-empty" [],
    LibraryKeywordsEmpty => "library-keywords-empty" [],
    LibraryProjectSettingsTitle => "library-project-settings-title" [],
    LibraryDefaultDevelopPreset => "library-default-develop-preset" [],
    LibraryDefaultDevelopPresetHint => "library-default-develop-preset-hint" [],
    LibraryExportPreset => "library-export-preset" [],
    LibraryExportPresetHint => "library-export-preset-hint" [],
    LibraryProjectDiskFolder => "library-project-disk-folder" [],
    LibraryProjectDiskFolderHint => "library-project-disk-folder-hint" [],
    LibraryProjectDiskFolderNone => "library-project-disk-folder-none" [],
    LibraryProjectDiskFolderNote => "library-project-disk-folder-note" [],
    LibraryProjectOriginalsName => "library-project-originals-name" [],
    LibraryProjectExportsName => "library-project-exports-name" [],
    LibraryProjectFolderUsed => "library-project-folder-used" ["project"],
    LibraryProjectFolderNames => "library-project-folder-names" [],
    LibraryProjectFolderMissing => "library-project-folder-missing" [],
    LibraryProjectFolderRelative => "library-project-folder-relative" [],
    LibraryProjectFolderOnCamera => "library-project-folder-on-camera" [],
    LibraryProjectFolderFailed => "library-project-folder-failed" [TECHNICAL_DETAILS],
    LibraryProjectFolderLost => "library-project-folder-lost" [],
    LibraryProjectAllInside => "library-project-all-inside" [],
    LibraryProjectElsewhere => "library-project-elsewhere" ["count", "total"],
    LibraryShowThem => "library-show-them" [],
    LibraryOnlyElsewhere => "library-only-elsewhere" [],
    LibraryShowAllAgain => "library-show-all-again" [],
    StatusAlreadyInNode => "library-status-already-in" ["name"],
    StatusAddedToNode => "library-status-added-to" ["count", "name"],
    LibraryDeleteSmartFolderTitle => "library-delete-smart-folder-title" ["name"],
    LibraryDeleteSmartFolderText => "library-delete-smart-folder-text" ["shared"],
    LibraryDeleteFolderTitle => "library-delete-folder-title" ["name"],
    LibraryDeleteFolderText => "library-delete-folder-text" ["shared"],
    LibraryDeleteKeywordTitle => "library-delete-keyword-title" ["name"],
    LibraryDeleteKeywordText => "library-delete-keyword-text" [],
    LibraryFoldersHint => "library-folders-hint" [],
    LibraryKeywordsHint => "library-keywords-hint" [],
    LibraryHeaderMenuHint => "library-header-menu-hint" [],
    LibraryHeaderMenuDisabledHint => "library-header-menu-disabled-hint" [],
    LibraryNewFolderHint => "library-new-folder-hint" [],
    LibraryNewKeywordHint => "library-new-keyword-hint" [],
    LibrarySharedProjectLocked => "library-shared-project-locked" [],
    LibrarySharedProjectMenu => "library-shared-project-menu" [],
    LibraryInviteMembers => "library-invite-members" [],
    LibraryMembers => "library-members" [],
    LibrarySyncNow => "library-sync-now" [],
    LibraryStopSharing => "library-stop-sharing" [],
    LibraryLeave => "library-leave" [],
    LibraryShare => "library-share" [],
    LibraryEditRule => "library-edit-rule" [],
    LibraryProjectSettingsMenu => "library-project-settings-menu" [],
    LibraryImportIntoFolder => "library-import-into-folder" [],
    LibraryNewSubfolder => "library-new-subfolder" [],
    LibraryNewKeywordInside => "library-new-keyword-inside" [],
    LibraryMoveTo => "library-move-to" [],
    LibraryTopLevel => "library-top-level" [],
    LibraryMergeInto => "library-merge-into" [],
    LibraryMergeIntoHint => "library-merge-into-hint" [],
    LibraryDeleteMenu => "library-delete-menu" [],
    LibraryNoneChoice => "library-none-choice" [],

    // Library filter bar and smart-folder rule editing.
    LibrarySearchHint => "library-search-hint" [],
    LibraryAtLeast => "library-at-least" [],
    LibraryFlagPicks => "library-flag-picks" [],
    LibraryFlagNone => "library-flag-none" [],
    LibraryFlagRejects => "library-flag-rejects" [],
    LibraryFlagPick => "library-flag-pick" [],
    LibraryFlagReject => "library-flag-reject" [],
    LibraryDateFrom => "library-date-from" [],
    LibraryDateTo => "library-date-to" [],
    LibraryAnyTime => "library-any-time" [],
    LibraryLastDays => "library-last-days" ["days"],
    LibraryAnyCamera => "library-any-camera" [],
    LibraryAnyLens => "library-any-lens" [],
    LibrarySelectedCameras => "library-selected-cameras" ["count"],
    LibrarySelectedLenses => "library-selected-lenses" ["count"],
    LibraryClearFilter => "library-clear-filter" [],
    LibrarySortChosen => "library-sort-chosen" ["key", "direction"],
    LibrarySortHint => "library-sort-hint" [],
    LibrarySortCaptureTime => "library-sort-capture-time" [],
    LibrarySortImportTime => "library-sort-import-time" [],
    LibrarySortFileName => "library-sort-file-name" [],
    LibrarySortRating => "library-sort-rating" [],
    LibrarySortColorLabel => "library-sort-color-label" [],
    LibrarySortLatest => "library-sort-latest" [],
    LibrarySortOldest => "library-sort-oldest" [],
    LibrarySortAToZ => "library-sort-a-to-z" [],
    LibrarySortZToA => "library-sort-z-to-a" [],
    LibrarySortHighest => "library-sort-highest" [],
    LibrarySortLowest => "library-sort-lowest" [],
    LibrarySortRed => "library-sort-red" [],
    LibrarySortMagenta => "library-sort-magenta" [],
    LibraryShownSelected => "library-shown-selected" ["shown", "total", "selected"],
    LibrarySelectAll => "library-select-all" [],
    LibrarySelectNone => "library-select-none" [],
    LibrarySaveAsSmartFolder => "library-save-as-smart-folder" [],
    LibrarySaveAsSmartFolderHint => "library-save-as-smart-folder-hint" [],
    LibraryRuleOf => "library-rule-of" ["name"],
    LibraryRuleHint => "library-rule-hint" [],
    LibrarySaveRule => "library-save-rule" [],
    LibrarySaveRuleDisabledHint => "library-save-rule-disabled-hint" [],
    LibraryMatchAll => "library-match-all" [],
    LibraryMatchAllHint => "library-match-all-hint" [],
    LibraryMatchAny => "library-match-any" [],
    LibraryMatchAnyHint => "library-match-any-hint" [],
    LibraryPhotoSizeHint => "library-photo-size-hint" [],
    LibrarySecondWindowHint => "library-second-window-hint" [],
    LibrarySecondWindow => "library-second-window" [],
    LibraryFocusModeHint => "library-focus-mode-hint" [],
    LibraryFocusMode => "library-focus-mode" [],
    LibrarySelectPhotoFirst => "library-select-photo-first" [],
    LibraryCompare => "library-compare" [],
    LibraryCompareHint => "library-compare-hint" [],
    LibraryLoupe => "library-loupe" [],
    LibraryLoupeHint => "library-loupe-hint" [],
    LibraryGridHint => "library-grid-hint" [],
    LibraryDateHint => "library-date-hint" [],
    LibraryColorLabel => "library-color-label" ["color"],

    // Library details panel.
    LibrarySelectPhotoHint => "library-select-photo-hint" [],
    LibraryDoubleClickHint => "library-double-click-hint" [],
    LibraryEditsMenuButton => "library-edits-menu-button" [],
    LibraryFoldersMenuButton => "library-folders-menu-button" [],
    LibrarySharedNoEdit => "library-shared-no-edit" [],
    LibrarySuggestKeywords => "library-suggest-keywords" [],
    LibrarySuggestKeywordsHint => "library-suggest-keywords-hint" [],
    LibraryFileMissing => "library-file-missing" [],
    LibraryFile => "library-file" [],
    LibraryJpeg => "library-jpeg" [],
    LibraryTaken => "library-taken" [],
    LibrarySize => "library-size" [],
    LibraryKeywordExampleHint => "library-keyword-example-hint" [],
    LibraryKeywordRemoveHint => "library-keyword-remove-hint" ["path"],
    LibraryKeywordRemovable => "library-keyword-removable" ["name"],
    LibraryKeywordRemovableCount => "library-keyword-removable-count" ["name", "count"],
    LibraryNewFolderButton => "library-new-folder-button" [],
    LibraryRemoveFromFolder => "library-remove-from-folder" [],
    LibraryRemoveFromFolderHint => "library-remove-from-folder-hint" [],

    // Library capture-time dialog and the capture-time description.
    LibraryCaptureTimeTitle => "library-capture-time-title" ["count"],
    LibraryCaptureTimeOriginalsStay => "library-capture-time-originals-stay" [],
    LibraryCaptureTimeLocalUnchanged => "library-capture-time-local-unchanged" [],
    LibraryUnknown => "library-unknown" [],
    LibraryNewUtcOffset => "library-new-utc-offset" ["offset"],
    LibraryCaptureTimeRestoreOriginal => "library-capture-time-restore-original" [],
    LibraryCaptureTimeOffsetError => "library-capture-time-offset-error" [],
    LibraryCaptureTimeExactError => "library-capture-time-exact-error" [],
    LibraryResetToOriginal => "library-reset-to-original" [],
    LibraryMoveByAmount => "library-move-by-amount" [],
    LibraryMoveByAmountHint => "library-move-by-amount-hint" [],
    LibraryLater => "library-later" [],
    LibraryEarlier => "library-earlier" [],
    LibraryDays => "library-days" [],
    LibraryHours => "library-hours" [],
    LibraryMinutes => "library-minutes" [],
    LibrarySeconds => "library-seconds" [],
    LibraryExactTimeOfPhoto => "library-exact-time-of-photo" [],
    LibraryExactTimeHint => "library-exact-time-hint" [],
    LibraryOthersMoveSame => "library-others-move-same" [],
    LibraryYearMonthDayHoursMinutes => "library-year-month-day-hours-minutes" [],
    LibraryChangeUtcOffset => "library-change-utc-offset" [],
    LibraryChangeUtcOffsetHint => "library-change-utc-offset-hint" [],
    LibraryOffsetEmptyHint => "library-offset-empty-hint" [],
    LibrarySameOffsetAll => "library-same-offset-all" [],
    LibraryPreviousPhotoHint => "library-previous-photo-hint" [],
    LibraryNextPhotoHint => "library-next-photo-hint" [],
    LibraryPhoto => "library-photo" [],
    LibraryNow => "library-now" [],
    LibraryNew => "library-new" [],
    LibraryStaysAsItIs => "library-stays-as-it-is" [],
    LibraryAndMore => "library-and-more" ["count"],
    LibraryNoTimeToChange => "library-no-time-to-change" ["count"],
    StatusCaptureTimeChanged => "library-status-capture-time-changed" ["count"],
    StatusCaptureTimeOffsetChanged => "library-status-capture-time-offset-changed" ["count"],
    StatusCaptureTimeReset => "library-status-capture-time-reset" ["count"],
    /// The capture-time description as one complete message. `time`, `offset`,
    /// and `zone` are raw formatted values; `suffix-kind` and
    /// `provenance-kind` are stable select keys computed from the actual
    /// optional values, so the catalog controls wording, separators, and order.
    LibraryCaptureTimeDescription => "library-capture-time-description" ["time", "offset", "zone", "suffix-kind", "provenance-kind"],

    // Library comment thread.
    LibraryComments => "library-comments" [],
    LibraryCommentsMultiple => "library-comments-multiple" [],
    LibraryCommentsVideo => "library-comments-video" [],
    LibraryNoCommentsYet => "library-no-comments-yet" [],
    LibraryCommentSignedHint => "library-comment-signed-hint" ["author"],
    LibraryWriteComment => "library-write-comment" [],
    LibraryDeleteCommentQuestion => "library-delete-comment-question" [],
    StatusCommentAdded => "library-status-comment-added" [],
    StatusCommentSaved => "library-status-comment-saved" [],
    StatusCommentDeleted => "library-status-comment-deleted" [],

    // Library description and custom-field editors.
    LibraryDescriptionField => "library-description-field" ["field"],
    LibraryDescriptionFieldInText => "library-description-field-in-text" ["field"],
    LibraryGpsLocationInText => "library-gps-location-in-text" [],
    LibraryCustomField => "library-custom-field" [],
    LibraryCustomFieldInText => "library-custom-field-in-text" ["name"],
    LibraryRemoveFieldHint => "library-remove-field-hint" ["field"],
    StatusDescriptionChanged => "library-status-description-changed" ["field-kind", "field", "name", "count"],
    LibraryRemoveFieldQuestion => "library-remove-field-question" ["field", "count"],
    LibraryReplaceFieldQuestion => "library-replace-field-question" ["field", "count"],
    LibraryDescriptionQuestionText => "library-description-question-text" [],
    LibraryFillCreatorCopyright => "library-fill-creator-copyright" [],
    LibraryFillCreatorCopyrightHint => "library-fill-creator-copyright-hint" [],
    StatusCreatorCopyrightChanged => "library-status-creator-copyright-changed" ["count"],
    LibraryCustomFieldsButton => "library-custom-fields-button" [],
    LibraryCustomFieldsHint => "library-custom-fields-hint" [],
    LibraryFillInMenu => "library-fill-in-menu" [],
    LibraryFillInHint => "library-fill-in-hint" [],
    StatusTemplateNothingToFill => "library-status-template-nothing" ["name"],
    StatusTemplateChanged => "library-status-template-changed" ["name", "count"],
    ErrorGpsLocation => "library-error-gps-location" [],
    LibraryDifferentValues => "library-different-values" [],
    LibraryLocationHint => "library-location-hint" [],
    ErrorFindPhotosWithoutMetadata => "library-error-find-photos-without-metadata" [TECHNICAL_DETAILS],
    ErrorReadPhotosMetadata => "library-error-read-photos-metadata" [TECHNICAL_DETAILS],
    LibraryTemplateAddedHint => "library-template-added-hint" [],
    LibraryYourNameHint => "library-your-name-hint" [],
    LibraryCopyrightHint => "library-copyright-hint" [],
    LibraryYearHint => "library-year-hint" [],

    // Library photo merging (HDR and panorama).
    LibraryMergeToHdr => "library-merge-to-hdr" [],
    LibraryMergeToHdrHint => "library-merge-to-hdr-hint" [],
    LibraryMergeToPanorama => "library-merge-to-panorama" [],
    LibraryMergeToPanoramaHint => "library-merge-to-panorama-hint" [],
    StatusMergeWait => "library-status-merge-wait" [],
    StatusMergeSelectTwo => "library-status-merge-select-two" [],
    LibraryMergeTitle => "library-merge-title" ["count", "kind"],
    LibraryMergeSavedAs => "library-merge-saved-as" [],
    LibraryMergeProblemRawOnly => "library-merge-problem-raw-only" [],
    LibraryMergeProblemTooMany => "library-merge-problem-too-many" ["max"],
    LibraryMergeProblemCameras => "library-merge-problem-cameras" [],
    StatusMerging => "library-status-merging" [],
    StatusMergingStopped => "library-status-merging-stopped" [],
    ErrorMerge => "library-error-merge" [TECHNICAL_DETAILS],
    LibraryMergeProgress => "library-merge-progress" [],
    LibraryHdrDescription => "library-hdr-description" [],
    LibraryHdrAlign => "library-hdr-align" [],
    LibraryHdrAlignHint => "library-hdr-align-hint" [],
    LibraryHdrRemoveMovement => "library-hdr-remove-movement" [],
    LibraryHdrRemoveMovementHint => "library-hdr-remove-movement-hint" [],
    LibraryPanoramaDescription => "library-panorama-description" [],
    LibraryProjection => "library-projection" [],
    LibraryProjectionName => "library-projection-name" ["projection"],
    LibraryProjectionHint => "library-projection-hint" ["projection"],
    LibraryPanoramaCrop => "library-panorama-crop" [],
    LibraryPanoramaCropHint => "library-panorama-crop-hint" [],
    StatusMerged => "library-status-merged" ["name", "not-aligned-kind", "not-aligned"],

    // Library missing-file search.
    LibraryFindMissingFile => "library-find-missing-file" [],
    LibraryFindMissingFileHint => "library-find-missing-file-hint" [],
    LibrarySearchFolderButton => "library-search-folder-button" [],
    LibrarySearchFolderHint => "library-search-folder-hint" [],
    LibraryMissingFiles => "library-missing-files" ["count"],
    LibraryMissingFilesHint => "library-missing-files-hint" [],
    LibraryShowOnlyThese => "library-show-only-these" [],
    StatusWaitSearchImport => "library-status-wait-search-import" [],
    StatusLookingForMissing => "library-status-looking-for-missing" [],
    ErrorCheckFiles => "library-error-check-files" [TECHNICAL_DETAILS],
    ErrorNoFileFound => "library-error-no-file-found" [TECHNICAL_DETAILS],
    LibraryStopSearch => "library-stop-search" [],
    LibraryProgressOf => "library-progress-of" ["done", "total"],
    StatusSearchResult => "library-status-search-result" ["state", "found", "companions-kind", "companions", "missing-kind", "missing", "failed-kind", "failed", "details-kind", TECHNICAL_DETAILS],
    LibraryFindFileDialogTitle => "library-find-file-dialog-title" ["name"],
    LibrarySearchFolderDialogTitle => "library-search-folder-dialog-title" [],

    // Library RAW+JPEG pairs.
    LibraryCombinePairs => "library-combine-pairs" [],
    LibraryCombinePairsHint => "library-combine-pairs-hint" [],
    LibrarySeparatePairs => "library-separate-pairs" [],
    LibrarySeparatePairsHint => "library-separate-pairs-hint" [],
    ErrorFindPairs => "library-error-find-pairs" [TECHNICAL_DETAILS],
    StatusPairsNotCombinedCopies => "library-status-pairs-not-combined-copies" [],
    StatusPairsNoneSelected => "library-status-pairs-none-selected" [],
    StatusPairsCombined => "library-status-pairs-combined" ["count"],
    ErrorCombinePairs => "library-error-combine-pairs" [TECHNICAL_DETAILS],
    LibraryPairQuestionTitle => "library-pair-question-title" ["count"],
    LibraryPairQuestionText => "library-pair-question-text" [],
    ActionCombine => "action-combine" [],
    LibraryPairRawChoice => "library-pair-raw-choice" [],
    LibraryPairRawHint => "library-pair-raw-hint" [],
    LibraryPairJpegChoice => "library-pair-jpeg-choice" [],
    LibraryPairJpegHint => "library-pair-jpeg-hint" [],
    ErrorSeparatePairs => "library-error-separate-pairs" [TECHNICAL_DETAILS],
    StatusPairsSeparated => "library-status-pairs-separated" ["count", "failed-kind", "failed", "details-kind", TECHNICAL_DETAILS],

    // Library similar-photo search and review.
    StatusLookingForSimilar => "library-status-looking-for-similar" [],
    ErrorFindSimilar => "library-error-find-similar" [TECHNICAL_DETAILS],
    LibrarySimilarPhotosButton => "library-similar-photos-button" ["count"],
    LibraryShowKeptButton => "library-show-kept-button" ["count"],
    LibraryShowKeptHint => "library-show-kept-hint" [],
    LibrarySimilarStopHint => "library-similar-stop-hint" [],
    LibrarySimilarProgressHint => "library-similar-progress-hint" [],
    StatusSimilarFound => "library-status-similar-found" ["state", "count", "groups", "kept-kind", "kept", "left-out-kind", "left-out"],
    LibrarySimilarChoiceName => "library-similar-choice-name" ["choice"],
    LibrarySimilarChoiceDescription => "library-similar-choice-description" ["choice"],
    LibrarySimilarChoiceKeyHint => "library-similar-choice-key-hint" ["choice", "number"],
    LibrarySimilarChoiceDisabledHint => "library-similar-choice-disabled-hint" [],
    LibrarySimilarKeptBefore => "library-similar-kept-before" [],
    LibrarySimilarUndecided => "library-similar-undecided" [],
    LibrarySimilarStays => "library-similar-stays" [],
    LibrarySimilarSimilar => "library-similar-similar" [],
    LibrarySimilarBetterHint => "library-similar-better-hint" [],
    LibrarySimilarRemoveRest => "library-similar-remove-rest" [],
    LibrarySimilarRemoveRestHint => "library-similar-remove-rest-hint" [],
    LibrarySimilarMeasuring => "library-similar-measuring" [],
    LibrarySimilarUndecidedCount => "library-similar-undecided-count" ["count"],
    LibrarySimilarApply => "library-similar-apply" [],
    LibrarySimilarApplyConfirm => "library-similar-apply-confirm" [],
    LibrarySimilarApplyDisabledHint => "library-similar-apply-disabled-hint" [],
    LibrarySimilarDecisionsSummary => "library-similar-decisions-summary" ["removed", "replaced", "kept"],
    StatusSimilarApplied => "library-status-similar-applied" ["replaced-kind", "replaced", "removed-kind", "removed", "sep-removed", "kept-kind", "kept", "sep-kept"],
    LibrarySimilarQuestionText => "library-similar-question-text" ["replaced-kind", "replaced", "removed-kind", "removed", "sep-removed", "kept-kind", "kept", "sep-kept"],
    LibrarySimilarCloseQuestion => "library-similar-close-question" ["count"],
    LibrarySimilarCloseText => "library-similar-close-text" [],
    ActionClose => "action-close" [],
    LibrarySimilarApplyQuestion => "library-similar-apply-question" ["count"],
    ActionApply => "action-apply" [],
    LibrarySimilarUndoHint => "library-similar-undo-hint" [],
    LibrarySimilarUndoHoverHint => "library-similar-undo-hover-hint" [],
    LibrarySimilarShowKeptButton => "library-similar-show-kept-button" ["count"],
    LibrarySimilarShowKeptHint => "library-similar-show-kept-hint" [],
    LibrarySimilarKeepFiles => "library-similar-keep-files" [],
    LibrarySimilarTrashFiles => "library-similar-trash-files" [],
    LibrarySimilarTrashWarning => "library-similar-trash-warning" [],
    StatusSimilarWaitLoaded => "library-status-similar-wait-loaded" [],
    ErrorSimilarSaveEdits => "library-error-similar-save-edits" [TECHNICAL_DETAILS],
    LibrarySimilarAllPhotos => "library-similar-all-photos" [],
    LibrarySimilarAllPhotosHint => "library-similar-all-photos-hint" [],
    LibrarySimilarGroupOf => "library-similar-group-of" ["group", "groups", "count"],
    LibrarySimilarIdentical => "library-similar-identical" [],
    LibrarySimilarLookAlike => "library-similar-look-alike" [],
    LibrarySimilarNotCompared => "library-similar-not-compared" ["count"],
    LibrarySimilarMissingFiles => "library-similar-missing-files" ["count"],
    LibrarySimilarNotRead => "library-similar-not-read" [],
    LibrarySimilarApplyFirst => "library-similar-apply-first" [],
    LibrarySimilarVideo => "library-similar-video" [],

    // Library undo and redo.
    LibraryUndo => "library-undo" [],
    LibraryRedo => "library-redo" [],
    LibraryUndoHint => "library-undo-hint" ["travel", "step"],
    LibraryNothingToUndo => "library-nothing-to-undo" ["travel"],
    StatusNothingToTravel => "library-status-nothing-to-travel" ["travel"],
    StatusTravel => "library-status-travel" ["verb", "step", "count-kind", "count"],

    // Library removal and trash.
    LibraryUndoImportQuestion => "library-undo-import-question" ["count"],
    LibraryUndoImportText => "library-undo-import-text" ["note-kind"],
    LibraryUndoImportConfirm => "library-undo-import-confirm" [],
    LibraryUndoImportDecline => "library-undo-import-decline" [],
    LibraryRemoveQuestion => "library-remove-question" ["count"],
    LibraryRemoveText => "library-remove-text" ["note-kind"],
    LibraryRemoveConfirm => "library-remove-confirm" [],
    StatusRemovedFromLibrary => "library-status-removed-from-library" ["count"],
    ErrorSaveEdits => "library-error-save-edits" [TECHNICAL_DETAILS],
    LibraryTrashQuestion => "library-trash-question" ["count"],
    LibraryTrashText => "library-trash-text" ["note-kind"],
    ActionMoveToTrash => "action-move-to-trash" [],
    LibraryTrashWarning => "library-trash-warning" [],
    ErrorTrashSaveEdits => "library-error-trash-save-edits" [TECHNICAL_DETAILS],
    ErrorFilesNotMovedBusy => "library-error-files-not-moved-busy" [],
    StatusTrash => "library-status-trash" ["removed-kind", "removed", "failed-kind", "failed", "files", "details-kind", "problem-kind", "problem-path", "problem-other", "problem-catalog-id", TECHNICAL_DETAILS],
    LibraryTrashReportTitle => "library-trash-report-title" [],
    LibraryTrashReportText => "library-trash-report-text" [],
    LibraryTrashFailure => "library-trash-failure" ["path", "problem-kind", "problem-path", "problem-other", "problem-catalog-id", TECHNICAL_DETAILS, "moved-kind", "moved"],
    LibraryTrashSeeReport => "library-trash-see-report" [],
    /// The standalone reason text of a trash problem descriptor.
    TrashProblemText => "trash-problem-text" ["problem-kind", "problem-path", "problem-other", "problem-catalog-id", TECHNICAL_DETAILS],

    // Library sidecar writing and re-import.
    LibrarySaveSidecars => "library-save-sidecars" [],
    LibrarySaveSidecarsHint => "library-save-sidecars-hint" [],
    LibraryReimportSidecars => "library-reimport-sidecars" [],
    ErrorFindSidecarChanges => "library-error-find-sidecar-changes" [TECHNICAL_DETAILS],
    ErrorWriteSidecars => "library-error-write-sidecars" [TECHNICAL_DETAILS],
    StatusSidecarsNotWritten => "library-status-sidecars-not-written" ["count", "details-kind", TECHNICAL_DETAILS],
    StatusSidecarsUnread => "library-status-sidecars-unread" ["count"],
    ErrorSidecarsSaveEdits => "library-error-sidecars-save-edits" [TECHNICAL_DETAILS],
    StatusSavingSidecars => "library-status-saving-sidecars" [],
    ErrorSaveSidecars => "library-error-save-sidecars" [TECHNICAL_DETAILS],
    StatusSidecarsSaved => "library-status-sidecars-saved" ["saved", "empty-kind", "empty", "copies-kind", "copies", "unread-kind", "unread", "failed-kind", "failed", "details-kind", TECHNICAL_DETAILS],
    LibraryOverwriteQuestion => "library-overwrite-question" ["count"],
    LibraryOverwriteText => "library-overwrite-text" [],
    ActionOverwrite => "action-overwrite" [],
    ErrorOverwriteSidecars => "library-error-overwrite-sidecars" [TECHNICAL_DETAILS],
    LibraryOverwriteSidecarsQuestion => "library-overwrite-sidecars-question" [],
    LibraryOverwriteSidecarsText => "library-overwrite-sidecars-text" [],
    LibraryReimportQuestion => "library-reimport-question" [],
    LibraryReimportText => "library-reimport-text" [],
    ActionReimport => "action-reimport" [],
    LibraryReimportPreviewQuestion => "library-reimport-preview-question" ["count"],
    LibraryReimportPreviewText => "library-reimport-preview-text" [],
    ErrorPreviewReimport => "library-error-preview-reimport" [TECHNICAL_DETAILS],
    ErrorReimport => "library-error-reimport" [TECHNICAL_DETAILS],
    StatusReimport => "library-status-reimport" ["replaced", "without-kind", "without", "orphaned-kind", "orphaned", "developed-kind", "developed", "comments-kind", "comments", "failed-kind", "failed", "details-kind", TECHNICAL_DETAILS],
    LibrarySidecarNativeGraph => "library-sidecar-native-graph" [],
    LibrarySidecarCustomMetadata => "library-sidecar-custom-metadata" [],
    LibrarySidecarCustomMetadataIssue => "library-sidecar-custom-metadata-issue" ["field", "kind"],
    LibrarySidecarCommentsNotImported => "library-sidecar-comments-not-imported" ["reason"],
    LibrarySidecarAssumedProcess => "library-sidecar-assumed-process" [],
    LibrarySidecarUnknownProcess => "library-sidecar-unknown-process" [],
    LibrarySidecarMappingSummary => "library-sidecar-mapping-summary" ["source", "mapping-version", "process"],
    LibrarySidecarNotRead => "library-sidecar-not-read" [],
    LibrarySidecarSettingsText => "library-sidecar-settings-text" [],
    LibrarySidecarSettingsHint => "library-sidecar-settings-hint" [],
    LibrarySidecarNaming => "library-sidecar-naming" [],
    LibrarySidecarNamingWithExtension => "library-sidecar-naming-with-extension" [],
    LibrarySidecarNamingWithoutExtension => "library-sidecar-naming-without-extension" [],
    LibrarySidecarWriting => "library-sidecar-writing" [],
    LibrarySidecarMissingPhotos => "library-sidecar-missing-photos" ["count"],
    LibrarySidecarNotWritten => "library-sidecar-not-written" [],
    LibrarySidecarUnreadTitle => "library-sidecar-unread-title" [],
    LibrarySidecarUnreadHint => "library-sidecar-unread-hint" [],
    ActionTryAgain => "action-try-again" [],
    LibrarySidecarOverwrite => "library-sidecar-overwrite" [],

    // Library gallery feedback.
    LibraryFeedbackNew => "library-feedback-new" ["count"],
    LibraryFeedbackNewBadge => "library-feedback-new-badge" [],
    ErrorFeedbackAsk => "library-error-feedback-ask" [TECHNICAL_DETAILS],
    ErrorFeedbackStore => "library-error-feedback-store" [TECHNICAL_DETAILS],
    StatusFeedbackHidden => "library-status-feedback-hidden" [],
    StatusFeedbackShown => "library-status-feedback-shown" [],
    ErrorFeedbackChangeVisible => "library-error-feedback-change-visible" [TECHNICAL_DETAILS],
    ErrorFeedbackChangeVisibleNotFound => "library-error-feedback-change-visible-not-found" [],
    StatusFeedbackOneNew => "library-status-feedback-one-new" [],
    StatusFeedbackNew => "library-status-feedback-new" ["count"],
    ErrorFeedbackStoreGallery => "library-error-feedback-store-gallery" [TECHNICAL_DETAILS],
    ErrorFeedbackRead => "library-error-feedback-read" [TECHNICAL_DETAILS],
    ErrorFeedbackStoreSeen => "library-error-feedback-store-seen" [TECHNICAL_DETAILS],
    StatusFeedbackBusy => "library-status-feedback-busy" [],
    StatusFeedbackConnectHub => "library-status-feedback-connect-hub" [],
    LibraryFeedbackFromGalleries => "library-feedback-from-galleries" [],
    LibraryFeedbackAverage => "library-feedback-average" ["average", "count"],
    ActionUse => "action-use" [],
    LibraryFeedbackUseHint => "library-feedback-use-hint" [],
    LibraryFeedbackUsedHint => "library-feedback-used-hint" [],
    LibraryFeedbackVisitor => "library-feedback-visitor" [],
    LibraryFeedbackAuthorHint => "library-feedback-author-hint" ["author", "gallery", "time"],
    LibraryFeedbackGallery => "library-feedback-gallery" ["gallery"],
    LibraryFeedbackHidden => "library-feedback-hidden" [],
    ActionShowAgain => "action-show-again" [],
    LibraryFeedbackShowAgainHint => "library-feedback-show-again-hint" [],
    ActionHide => "action-hide" [],
    LibraryFeedbackHideHint => "library-feedback-hide-hint" [],

    // Library shared projects: state signs, sync reports, and photo notes.
    StatusSharedNoAccess => "library-status-shared-no-access" ["name"],
    StatusReceivedChanges => "library-status-received-changes" ["count", "name"],
    StatusRemovedForEveryone => "library-status-removed-for-everyone" ["count"],
    ErrorReadSharedProjects => "library-error-read-shared-projects" [TECHNICAL_DETAILS],
    ErrorSharedNotSynced => "library-error-shared-not-synced" [TECHNICAL_DETAILS],
    LibrarySharedRemovedBy => "library-shared-removed-by" ["by"],
    LibrarySharedRemovedNote => "library-shared-removed-note" [],
    LibrarySharedRemovedHint => "library-shared-removed-hint" [],
    LibrarySharedBringBack => "library-shared-bring-back" [],
    LibrarySharedRemoveHere => "library-shared-remove-here" [],
    LibrarySharedNewerEdits => "library-shared-newer-edits" [],
    ErrorBringEditsBack => "library-error-bring-edits-back" [TECHNICAL_DETAILS],
    StatusEditsBack => "library-status-edits-back" [],
    LibrarySharedLimitsView => "library-shared-limits-view" [],
    LibrarySharedLimitsComment => "library-shared-limits-comment" [],
    LibraryNoteForOthersDelete => "library-note-for-others-delete" [],
    LibraryNoteForOthersKeep => "library-note-for-others-keep" [],
    ErrorRetrySync => "library-error-retry-sync" [TECHNICAL_DETAILS],
    LibrarySignSynced => "library-sign-synced" [],
    LibrarySignBusy => "library-sign-busy" [],
    LibrarySignOff => "library-sign-off" [],
    LibrarySignAttention => "library-sign-attention" [],
    LibrarySignEnded => "library-sign-ended" [],
    LibrarySignConflictOne => "library-sign-conflict-one" [],
    LibrarySignConflicts => "library-sign-conflicts" ["count"],
    LibrarySignRefused => "library-sign-refused" ["count"],
    LibrarySignTooNew => "library-sign-too-new" [],
    LibrarySignHubOff => "library-sign-hub-off" ["waiting-kind", "waiting"],
    LibrarySignProblem => "library-sign-problem" ["problem", "waiting-kind", "waiting"],
    LibrarySignTrashProblem => "library-sign-trash-problem" ["problem-kind", "problem-path", "problem-other", "problem-catalog-id", TECHNICAL_DETAILS],
    LibrarySignWaitingFiles => "library-sign-waiting-files" ["count"],
    LibrarySignSyncedTime => "library-sign-synced-time" ["time-kind", "time"],
    LibrarySignSyncing => "library-sign-syncing" ["waiting-kind", "waiting"],

    // Library awaited-photo previews (originals on other computers).
    LibraryAwaitedVideoShort => "library-awaited-video-short" [],
    LibraryAwaitedVideoLong => "library-awaited-video-long" [],
    LibraryAwaitedNoFileShort => "library-awaited-no-file-short" [],
    LibraryAwaitedNoFileLong => "library-awaited-no-file-long" [],
    LibraryAwaitedOutdatedShort => "library-awaited-outdated-short" [],
    LibraryAwaitedOutdatedLong => "library-awaited-outdated-long" [],
    LibraryAwaitedPreviewShort => "library-awaited-preview-short" [],
    LibraryAwaitedPreviewOriginalLong => "library-awaited-preview-original-long" [],
    LibraryAwaitedPreviewOnlyLong => "library-awaited-preview-only-long" [],

    // Library shared-projects window, members, and conflicts.
    LibraryRightsName => "library-rights-name" ["rights"],
    LibraryConnectHub => "library-connect-hub" [],
    LibraryConnectHubPage => "library-connect-hub-page" [],
    LibrarySharedProjectsTitle => "library-shared-projects-title" [],
    LibrarySharedOnThisComputer => "library-shared-on-this-computer" [],
    LibrarySharedNoneCanShare => "library-shared-none-can-share" [],
    LibrarySharedNoneCannotShare => "library-shared-none-cannot-share" [],
    LibraryWaitingForHub => "library-waiting-for-hub" [],
    LibrarySharedTooLarge => "library-shared-too-large" ["count"],
    LibrarySharedShowPhotos => "library-shared-show-photos" [],
    LibrarySharedDecide => "library-shared-decide" [],
    LibrarySharedDeleteReceived => "library-shared-delete-received" [],
    LibrarySharedKeepNormal => "library-shared-keep-normal" [],
    LibrarySharedKeepOnlyHere => "library-shared-keep-only-here" [],
    LibrarySharedKeepOnlyHereHint => "library-shared-keep-only-here-hint" [],
    LibrarySharedOnlyInHub => "library-shared-only-in-hub" [],
    LibrarySharedNoneOther => "library-shared-none-other" [],
    LibrarySharedAddToComputer => "library-shared-add-to-computer" [],
    LibrarySharedJoinWithCode => "library-shared-join-with-code" [],
    LibrarySharedCodeHint => "library-shared-code-hint" [],
    LibrarySharedJoin => "library-shared-join" [],
    LibraryShareQuestion => "library-share-question" ["name"],
    LibraryShareQuestionText => "library-share-question-text" ["count", "server"],
    LibraryShareSendOriginals => "library-share-send-originals" [],
    LibraryShareOriginalsHint => "library-share-originals-hint" [],
    LibrarySharePreviewsHint => "library-share-previews-hint" [],
    LibraryShareFilesHint => "library-share-files-hint" [],
    ActionShare => "action-share" [],
    LibraryStopSharingQuestion => "library-stop-sharing-question" [],
    LibraryStopSharingText => "library-stop-sharing-text" ["without-kind", "without"],
    LibraryStopSharingAccept => "library-stop-sharing-accept" [],
    LibraryStopForEverybody => "library-stop-for-everybody" [],
    LibraryStopForEverybodyHint => "library-stop-for-everybody-hint" [],
    LibraryLeaveQuestion => "library-leave-question" [],
    LibraryLeaveText => "library-leave-text" [],
    ActionLeave => "action-leave" [],
    LibraryLeaveDeleteReceived => "library-leave-delete-received" [],
    LibraryLeaveDeleteHint => "library-leave-delete-hint" [],
    LibraryLeaveKeepHint => "library-leave-keep-hint" [],
    LibraryDeleteReceivedQuestion => "library-delete-received-question" [],
    LibraryDeleteReceivedText => "library-delete-received-text" ["count"],
    LibraryKeepNormalQuestion => "library-keep-normal-question" [],
    LibraryKeepNormalText => "library-keep-normal-text" [],
    ActionKeep => "action-keep" [],
    StatusProjectShared => "library-status-project-shared" ["name"],
    ErrorShareProject => "library-error-share-project" [TECHNICAL_DETAILS],
    StatusProjectNotShared => "library-status-project-not-shared" [],
    ErrorStopSharing => "library-error-stop-sharing" [TECHNICAL_DETAILS],
    StatusProjectAlreadyHere => "library-status-project-already-here" [],
    StatusReceivingProject => "library-status-receiving-project" ["name"],
    ErrorAddProject => "library-error-add-project" [TECHNICAL_DETAILS],
    ErrorLeaveProject => "library-error-leave-project" [TECHNICAL_DETAILS],
    StatusMovingReceivedFiles => "library-status-moving-received-files" [],
    ErrorDeleteReceivedFiles => "library-error-delete-received-files" [TECHNICAL_DETAILS],
    ErrorReceivedNotDeleted => "library-error-received-not-deleted" ["count", "problem-kind", "problem-path", "problem-other", "problem-catalog-id", TECHNICAL_DETAILS],
    StatusRemovedOthers => "library-status-removed-others" ["count"],
    StatusChangesStayHere => "library-status-changes-stay-here" [],
    ErrorKeepChanges => "library-error-keep-changes" [TECHNICAL_DETAILS],
    ErrorStoreProjectSettings => "library-error-store-project-settings" [TECHNICAL_DETAILS],
    LibraryMemberRights => "library-member-rights" ["rights"],
    LibraryMemberRightsHint => "library-member-rights-hint" ["rights"],
    LibraryMembersOwnerOnly => "library-members-owner-only" [],
    LibraryMembersDeleteFiles => "library-members-delete-files" [],
    LibraryMembersDeleteFilesHint => "library-members-delete-files-hint" [],
    LibraryMembersHeader => "library-members-header" [],
    ActionRefresh => "action-refresh" [],
    LibraryMembersNobody => "library-members-nobody" [],
    LibraryMembersSince => "library-members-since" ["date"],
    LibraryMembersRemove => "library-members-remove" [],
    LibraryMembersInvite => "library-members-invite" [],
    LibraryMembersNoPermissions => "library-members-no-permissions" [],
    LibraryMembersTheyCan => "library-members-they-can" [],
    LibraryMembersCreateCode => "library-members-create-code" [],
    LibraryMembersInvitationText => "library-members-invitation-text" ["rights", "minutes"],
    LibraryMembersInvitationHint => "library-members-invitation-hint" [],
    LibraryMembersTitle => "library-members-title" ["name"],
    LibraryMembersRemoveQuestion => "library-members-remove-question" ["name"],
    LibraryMembersRemoveText => "library-members-remove-text" [],
    LibraryConflictField => "library-conflict-field" ["field"],
    LibraryConflictValueNone => "library-conflict-value-none" [],
    LibraryConflictValueRating => "library-conflict-value-rating" ["value"],
    LibraryConflictValueRejected => "library-conflict-value-rejected" [],
    LibraryConflictValuePicked => "library-conflict-value-picked" [],
    LibraryConflictValueRemoved => "library-conflict-value-removed" [],
    LibraryConflictsTitle => "library-conflicts-title" [],
    LibraryConflictsText => "library-conflicts-text" [],
    LibraryConflictsKeepMine => "library-conflicts-keep-mine" [],
    LibraryConflictsUseTheirs => "library-conflicts-use-theirs" [],
    LibraryConflictsFieldOf => "library-conflicts-field-of" ["field", "name"],
    LibraryConflictsYou => "library-conflicts-you" [],
    LibraryConflictsKeepMineButton => "library-conflicts-keep-mine-button" [],
    LibraryConflictsUseTheirsButton => "library-conflicts-use-theirs-button" [],
    LibraryConflictsUseAllQuestion => "library-conflicts-use-all-question" ["count"],
    LibraryConflictsKeepAllQuestion => "library-conflicts-keep-all-question" ["count"],
    LibraryConflictsUseAllText => "library-conflicts-use-all-text" [],
    LibraryConflictsKeepAllText => "library-conflicts-keep-all-text" [],
    LibraryConflictsUseForAll => "library-conflicts-use-for-all" [],
    ErrorReadConflicts => "library-error-read-conflicts" [TECHNICAL_DETAILS],
    ErrorStoreDecision => "library-error-store-decision" [TECHNICAL_DETAILS],

    // Import progress, reports, views, and history merged from the parent branch.
    ImportBadge => "import-badge" ["kind"],
    ImportProgress => "import-progress" ["done", "total"],
    ImportPresetNameHint => "import-preset-name-hint" [],
    ImportHistoryUnreadable => "import-history-unreadable" [],
    ImportLeftToImport => "import-left-to-import" ["count"],
    ImportReportForeignEditsTitle => "import-report-foreign-edits-title" [],
    ImportChoiceDisabledHint => "import-choice-disabled-hint" [],
    ImportWatchRetryHint => "import-watch-retry-hint" [],
    ErrorImportNotFinished => "error-import-not-finished" [TECHNICAL_DETAILS],
    ImportReviewSameShot => "import-review-same-shot" [],
    ImportCompareWithSimilarNew => "import-compare-with-similar-new" [],
    ImportActionRemove => "import-action-remove" [],
    ImportUseChoiceForAll => "import-use-choice-for-all" ["choice", "kind", "count"],
    ImportWatchNotImported => "import-watch-not-imported" ["count"],
    ImportSearchAgain => "import-search-again" [],
    ImportWatchStop => "import-watch-stop" [],
    ImportSaveEllipsis => "import-save-ellipsis" [],
    ImportIncludeSubfolders => "import-include-subfolders" [],
    ImportRetryHint => "import-retry-hint" [],
    ImportWatchFolderToWatch => "import-watch-folder-to-watch" [],
    ImportWatchSessionEnded => "import-watch-session-ended" ["count"],
    ImportActionContinueImport => "import-action-continue-import" [],
    ImportEditsAsImported => "import-edits-as-imported" [],
    ImportMoveToFolder => "import-move-to-folder" [],
    ImportReportForeignEditsDescription => "import-report-foreign-edits-description" [],
    ImportReportDevelopCounts => "import-report-develop-counts" ["mapped", "changed", "applied"],
    ImportOnlyWatchedFolder => "import-only-watched-folder" [],
    ImportFrom => "import-from" [],
    ImportFolderInLibrary => "import-folder-in-library" [],
    ImportReportCommentIssues => "import-report-comment-issues" [],
    ImportSummary => "import-summary" ["state", "added", "combined", "combined-kind", "duplicates", "duplicates-kind", "found-again", "found-again-kind", "replaced", "replaced-kind", "with-sidecar", "with-sidecar-kind", "unsupported", "unsupported-kind", "failed", "failed-kind", "not-removed", "not-removed-kind", "developed", "developed-kind", "left", "left-kind"],
    ImportSummaryWithCard => "import-summary-with-card" ["problem", "problem-kind", "card"],
    ImportLoading => "import-loading" [],
    ImportLookingForPhotos => "import-looking-for-photos" [],
    ImportWatchCombineHint => "import-watch-combine-hint" [],
    ImportCompareLibraryHint => "import-compare-library-hint" [],
    ImportWatchInternalError => "import-watch-internal-error" [],
    ImportTemplateDeleted => "import-template-deleted" [],
    ImportLookForSimilar => "import-look-for-similar" [],
    ImportFilterShown => "import-filter-shown" ["shown", "all", "selected"],
    ImportActionShow => "import-action-show" [],
    ImportFolderWithPhotos => "import-folder-with-photos" [],
    ImportCombineRawJpeg => "import-combine-raw-jpeg" [],
    ImportWatchImportExisting => "import-watch-import-existing" [],
    ImportKeywordsExampleHint => "import-keywords-example-hint" [],
    ImportFactsLabel => "import-facts-label" ["field"],
    ImportReportTitle => "import-report-title" [],
    ImportInterruptedCount => "import-interrupted-count" ["count"],
    ImportPreviousPhotoHint => "import-previous-photo-hint" [],
    ImportWatchDescription => "import-watch-description" [],
    ImportMetadata => "import-metadata" [],
    ImportChooseSource => "import-choose-source" [],
    ImportSelectNone => "import-select-none" [],
    ImportFolderMissing => "import-folder-missing" ["path"],
    ImportProjectFolder => "import-project-folder" [],
    ImportProjectFolderHint => "import-project-folder-hint" [],
    ImportCreateFolder => "import-create-folder" [],
    ImportLeaveFiles => "import-leave-files" [],
    ImportOnlyShowNewPhotos => "import-only-show-new-photos" [],
    ImportNoDevices => "import-no-devices" [],
    ImportOnlyNewPhotos => "import-only-new-photos" [],
    ImportUnreadableFolders => "import-unreadable-folders" ["count"],
    ImportWatching => "import-watching" ["folder"],
    ImportWatchingWithoutExports => "import-watching-without-exports" ["folder"],
    ImportReportNotImported => "import-report-not-imported" [],
    ImportFindSimilarHint => "import-find-similar-hint" [],
    ImportDuplicateCounts => "import-duplicate-counts" ["skip", "replace", "keep-both", "skip-kind", "replace-kind", "keep-both-kind"],
    ImportCreateFolderInside => "import-create-folder-inside" [],
    ImportActionShowReport => "import-action-show-report" [],
    ImportSameAsPrevious => "import-same-as-previous" [],
    ImportNewPhotos => "import-new-photos" [],
    ImportWatchUnavailable => "import-watch-unavailable" [],
    ImportWatchShowNewPhotos => "import-watch-show-new-photos" [],
    ImportActionSave => "import-action-save" [],
    ImportSavePresetHint => "import-save-preset-hint" [],
    ImportActionRetryFailed => "import-action-retry-failed" [],
    ImportHistoryEmpty => "import-history-empty" [],
    ImportIncludeVideos => "import-include-videos" [],
    ImportOnlySmallPreview => "import-only-small-preview" [],
    ImportIncludeVideosHint => "import-include-videos-hint" [],
    ImportNoPhotos => "import-no-photos" [],
    ImportCopyNumber => "import-copy-number" ["number"],
    ImportReportFailedSidecars => "import-report-failed-sidecars" [],
    ImportDeletePresetHint => "import-delete-preset-hint" [],
    ImportEdits => "import-edits" [],
    ImportMissingDestination => "import-missing-destination" [],
    ImportHistoryRunning => "import-history-running" [],
    ImportStopQuestion => "import-stop-question" [],
    ImportStopText => "import-stop-text" ["done", "total"],
    ImportStopDecline => "import-stop-decline" [],
    ImportActionStop => "import-action-stop" [],
    ImportInterrupted => "import-interrupted" [],
    ImportEditsFromLibrary => "import-edits-from-library" [],
    ImportAllPhotos => "import-all-photos" [],
    ImportComparingLibrary => "import-comparing-library" ["checked", "all"],
    ImportReviewSimilarLook => "import-review-similar-look" [],
    ImportCopyToFolder => "import-copy-to-folder" [],
    ImportActionContinue => "import-action-continue" [],
    ImportCombineRawJpegHint => "import-combine-raw-jpeg-hint" [],
    ImportNextPhotoHint => "import-next-photo-hint" [],
    ErrorImportHistory => "error-import-history" [TECHNICAL_DETAILS],
    ImportWatchFolderWithNewPhotos => "import-watch-folder-with-new-photos" [],
    ImportSavePresetsError => "import-save-presets-error" [TECHNICAL_DETAILS],
    ImportKeywords => "import-keywords" [],
    ImportContinueHint => "import-continue-hint" [],
    ImportWaitFinished => "import-wait-finished" [],
    ImportDroppedFiles => "import-dropped-files" ["count"],
    ImportDropMixed => "import-drop-mixed" [],
    ImportLookingForDevices => "import-looking-for-devices" [],
    ImportActionReplace => "import-action-replace" [],
    ImportHistoryPreserved => "import-history-preserved" [],
    ImportCameraCopyDisabledHint => "import-camera-copy-disabled-hint" [],
    ImportLibraryNotCompared => "import-library-not-compared" ["count"],
    ImportMissingFolderName => "import-missing-folder-name" [],
    ImportNone => "import-none" [],
    ImportMoveHint => "import-move-hint" [],
    ImportDelete => "import-delete" [],
    ImportCompareWithSimilarNewEllipsis => "import-compare-with-similar-new-ellipsis" [],
    StatusImportStopping => "status-import-stopping" [],
    ImportReviewTitle => "import-review-title" ["side"],
    ImportPreset => "import-preset" [],
    ImportSourceStays => "import-source-stays" [],
    ImportChoiceName => "import-choice-name" ["choice"],
    ImportWatchNewPhotos => "import-watch-new-photos" ["count"],
    ImportCompareLibrary => "import-compare-library" ["count"],
    ImportFolderNameHint => "import-folder-name-hint" [],
    ImportReportDevelopSummary => "import-report-develop-summary" ["image", "source", "mapping-version", "process-kind", "process"],
    ImportPhotoSizeHint => "import-photo-size-hint" [],
    ImportDestinationFolder => "import-destination-folder" [],
    ImportBackToAllPhotosHint => "import-back-to-all-photos-hint" [],
    ImportUnsupportedCount => "import-unsupported-count" ["count"],
    ImportExportsLeftOut => "import-exports-left-out" ["count"],
    ImportExportsLeftOutHint => "import-exports-left-out-hint" [],
    ImportWatchMissingFolder => "import-watch-missing-folder" [],
    ImportNoFilterMatch => "import-no-filter-match" [],
    ImportWatchTitle => "import-watch-title" [],
    ImportChoose => "import-choose" [],
    ImportReviewIdentical => "import-review-identical" [],
    ImportReportDevelopTitle => "import-report-develop-title" [],
    ImportWatchStart => "import-watch-start" [],
    ImportReportForeignEditCount => "import-report-foreign-edit-count" ["name", "count"],
    ImportNotRead => "import-not-read" [],
    ImportReviewCameraSame => "import-review-camera-same" [],
    ImportSelectAll => "import-select-all" [],
    ErrorImportHistoryRead => "error-import-history-read" [TECHNICAL_DETAILS],
    ImportEditsText => "import-edits-text" ["state", "rating", "rating-kind", "variant", "variant-kind"],
    ImportHistoryTitle => "import-history-title" [],
    ImportCompareWithLibrary => "import-compare-with-library" [],
    ImportMemoryCard => "import-memory-card" ["name"],
    ImportByDate => "import-by-date" [],
    ImportBackToLibraryHint => "import-back-to-library-hint" [],
    ImportSimilarLibraryHint => "import-similar-library-hint" [],
    ImportReportNotEjected => "import-report-not-ejected" [],
    ImportEjectCard => "import-eject-card" [],
    ImportEjectCardHint => "import-eject-card-hint" [],
    ImportReportNotRemoved => "import-report-not-removed" [],
    ImportAllFormats => "import-all-formats" [],
    ImportMissingSelectPhotos => "import-missing-select-photos" [],
    ImportChoiceDescription => "import-choice-description" ["choice"],
    ImportJobProblem => "import-job-problem" ["state", TECHNICAL_DETAILS],
    ImportLookingSimilar => "import-looking-similar" ["count"],
    ImportKeywordsSeparatorHint => "import-keywords-separator-hint" [],
    ImportChoiceShortcutHint => "import-choice-shortcut-hint" ["choice", "number"],
    ImportWatchFolderCount => "import-watch-folder-count" ["name", "count"],
    ImportPreviousEditsHint => "import-previous-edits-hint" [],
    ImportCompareWithLibraryEllipsis => "import-compare-with-library-ellipsis" [],
    ImportWatchStopped => "import-watch-stopped" ["count"],
    ImportCustomTemplateHint => "import-custom-template-hint" [],
    ImportWatchShowEachLarge => "import-watch-show-each-large" [],
    ImportWatchSessionCount => "import-watch-session-count" ["name", "count"],
    ImportWatchShowNewPhotosHint => "import-watch-show-new-photos-hint" [],
    ImportCamera => "import-camera" ["name"],
    ImportNoDevelopPresets => "import-no-develop-presets" [],
    StatusImportingPhotos => "status-importing-photos" [],
    ImportCreateSourceFolders => "import-create-source-folders" [],
    ImportReportHint => "import-report-hint" [],
    ImportRemoveHint => "import-remove-hint" [],
    ImportButton => "import-button" ["photos", "videos", "skipped", "files-kind", "skipped-kind"],

    // Tethered sessions: settings, start/next-photo dialogs, the camera panel,
    // live view, and errors. Select keys are stable app values, not English
    // text. Session names, camera models, firmware versions, and raw
    // diagnostics are values and remain verbatim.
    ImportTetherFolderHint => "import-tether-folder-hint" [],
    ImportTetherSubfolders => "import-tether-subfolders" ["subfolders"],
    ImportTetherMissingLibrary => "import-tether-missing-library" [],
    ImportTetherMissingSessionName => "import-tether-missing-session-name" [],
    ImportTetherMissingFolder => "import-tether-missing-folder" [],
    ImportTetherInstallMacos => "import-tether-install-macos" [],
    ImportTetherInstallLinux => "import-tether-install-linux" [],
    ImportTetherLibraryMissing => "import-tether-library-missing" [],
    ImportTetherErrorLibraryMissing => "import-tether-error-library-missing" [TECHNICAL_DETAILS],
    ImportTetherErrorInUse => "import-tether-error-in-use" [],
    ImportTetherErrorDisconnected => "import-tether-error-disconnected" [],
    ImportTetherErrorBusy => "import-tether-error-busy" [],
    ImportTetherErrorNotSupported => "import-tether-error-not-supported" [],
    ImportTetherCheckAgain => "import-tether-check-again" [],
    ImportTetherWatchWorks => "import-tether-watch-works" [],
    ImportTetherDescription => "import-tether-description" [],
    ImportTetherSessionLabel => "import-tether-session-label" [],
    ImportTetherSessionNameHint => "import-tether-session-name-hint" [],
    ImportTetherSaveFolderIn => "import-tether-save-folder-in" [],
    ImportTetherSessionExists => "import-tether-session-exists" [],
    ImportTetherSessionTitle => "import-tether-session-title" [],
    ImportTetherStartSession => "import-tether-start-session" [],
    ImportTetherNextPhotosTitle => "import-tether-next-photos-title" [],
    ImportTetherNextPhotosDescription => "import-tether-next-photos-description" [],
    ImportTetherUseForNext => "import-tether-use-for-next" [],
    ImportTetherSettingName => "import-tether-setting-name" ["kind"],
    ImportTetherSettingShortName => "import-tether-setting-short-name" ["kind"],
    ImportTetherSettingFixedHint => "import-tether-setting-fixed-hint" ["name"],
    ImportTetherStorageChoice => "import-tether-storage-choice" ["storage"],
    ImportTetherCapturing => "import-tether-capturing" [],
    ImportTetherCapture => "import-tether-capture" [],
    ImportTetherTakePhoto => "import-tether-take-photo" [],
    ImportTetherFirmware => "import-tether-firmware" ["version"],
    ImportTetherFirmwareUnknown => "import-tether-firmware-unknown" [],
    ImportTetherLiveView => "import-tether-live-view" [],
    ImportTetherConnecting => "import-tether-connecting" [],
    ImportTetherDisconnect => "import-tether-disconnect" [],
    ImportTetherSessionEllipsis => "import-tether-session-ellipsis" [],
    ImportTetherButtonHint => "import-tether-button-hint" [],
    ImportTetherSessionStarted => "import-tether-session-started" ["name"],
    ImportTetherCameraLost => "import-tether-camera-lost" ["model", TECHNICAL_DETAILS],
    ImportTetherSaving => "import-tether-saving" [],
    ImportTetherConnectHint => "import-tether-connect-hint" [],
    ImportTetherConnectCamera => "import-tether-connect-camera" ["model"],
    ImportTetherNextPhotosHint => "import-tether-next-photos-hint" [],
    ImportTetherNextPhotosEllipsis => "import-tether-next-photos-ellipsis" [],
    ImportTetherEndSession => "import-tether-end-session" [],
    ImportTetherLiveViewOf => "import-tether-live-view-of" ["model"],
    ImportTetherCloseLiveView => "import-tether-close-live-view" [],
    // Stacks of similar photos in the import view.
    ImportStacksToggle => "import-stacks-toggle" [],
    ImportStacksToggleHint => "import-stacks-toggle-hint" [],
    ImportGroupsDecided => "import-groups-decided" ["groups", "decided"],
    ImportGroupsReview => "import-groups-review" [],
    ImportGroupsReviewHint => "import-groups-review-hint" [],
    ImportStackIdentical => "import-stack-identical" [],
    ImportStackBurst => "import-stack-burst" ["seconds"],
    ImportStackSameTime => "import-stack-same-time" [],
    ImportStackSimilar => "import-stack-similar" [],
    ImportStackTitleIdentical => "import-stack-title-identical" ["count"],
    ImportStackTitleBurst => "import-stack-title-burst" ["count", "seconds"],
    ImportStackTitleSameTime => "import-stack-title-same-time" ["count"],
    ImportStackTitleSimilar => "import-stack-title-similar" ["count"],
    ImportStackImported => "import-stack-imported" ["imported", "count"],
    ImportStackLibrary => "import-stack-library" ["count"],
    ImportStackOpenHint => "import-stack-open-hint" [],
    ImportStackCloseHint => "import-stack-close-hint" [],
    ImportStackCompare => "import-stack-compare" [],
    ImportStackCompareHint => "import-stack-compare-hint" [],
    ImportStackKeepAll => "import-stack-keep-all" [],
    ImportStackKeepAllHint => "import-stack-keep-all-hint" [],
    ImportStackCollapse => "import-stack-collapse" [],
    ImportStackCollapseHint => "import-stack-collapse-hint" [],
    // One photo of the import view as large as possible.
    ImportOpenLarge => "import-open-large" [],
    ImportOpenLargeHint => "import-open-large-hint" [],
    ImportOpenLargeTip => "import-open-large-tip" [],
    ImportLargeImport => "import-large-import" [],
    ImportLargeImportText => "import-large-import-text" [],
    ImportLargeSkipText => "import-large-skip-text" [],
    ImportLargeInLibraryHint => "import-large-in-library-hint" [],
    ImportLargeCopying => "import-large-copying" [],
    ImportLargeVideo => "import-large-video" [],
    // Comparing the photos of a group.
    ImportGroupBest => "import-group-best" [],
    ImportGroupNumber => "import-group-number" ["number", "total"],
    ImportGroupCounts => "import-group-counts" ["kept", "skipped", "undecided"],
    ImportGroupPreviousHint => "import-group-previous-hint" [],
    ImportGroupNextHint => "import-group-next-hint" [],
    ImportGroupSkip => "import-group-skip" [],
    ImportGroupSkipText => "import-group-skip-text" [],
    ImportGroupSkipHint => "import-group-skip-hint" [],
    ImportGroupKeep => "import-group-keep" [],
    ImportGroupKeepText => "import-group-keep-text" [],
    ImportGroupKeepHint => "import-group-keep-hint" [],
    ImportGroupBetter => "import-group-better" [],
    ImportGroupBetterText => "import-group-better-text" [],
    ImportGroupBetterHint => "import-group-better-hint" [],
    ImportGroupUndecided => "import-group-undecided" [],
    ImportGroupSkipRest => "import-group-skip-rest" [],
    ImportGroupSkipRestHint => "import-group-skip-rest-hint" [],
    ImportGroupKeepRest => "import-group-keep-rest" [],
    ImportGroupKeepRestHint => "import-group-keep-rest-hint" [],
    ImportGroupUndo => "import-group-undo" [],
    ImportGroupUndoHint => "import-group-undo-hint" [],
    ImportGroupWithKey => "import-group-with-key" ["action", "key"],
    ImportGroupSharpest => "import-group-sharpest" ["title"],
    ImportSharpestHint => "import-sharpest-hint" [],
    FacesSharper => "faces-sharper" [],
    FacesSharperHint => "faces-sharper-hint" [],
    FacesClosedEyes => "faces-closed-eyes" ["count"],
    FacesClosedEyesHint => "faces-closed-eyes-hint" ["count"],
    /// The title of a photo, with one thing that is known about it.
    FacesTitle => "faces-title" ["title", "hint"],
    /// On the face of somebody who seems to have closed eyes.
    FacesClosed => "faces-closed" [],
    FacesLarge => "faces-large" [],
    FacesLargeHint => "faces-large-hint" [],
    FacesMeasuring => "faces-measuring" [],
    ImportFindFaces => "import-find-faces" [],
    ImportFindFacesHint => "import-find-faces-hint" [],
    ImportGroupIdenticalHint => "import-group-identical-hint" [],
    ImportGroupsAllDecided => "import-groups-all-decided" [],

    // Develop shell: the tool tabs, the history panel, and the photo info
    // chrome. Tab identities use the stable DevelopTab key, never these labels.
    DevelopTabLooks => "develop-tab-looks" [],
    DevelopTabLight => "develop-tab-light" [],
    DevelopTabColor => "develop-tab-color" [],
    DevelopTabDetail => "develop-tab-detail" [],
    DevelopTabMask => "develop-tab-mask" [],
    DevelopTabLens => "develop-tab-lens" [],
    DevelopTabCrop => "develop-tab-crop" [],
    DevelopTabHistory => "develop-tab-history" [],
    DevelopTabLooksHelp => "develop-tab-looks-help" [],
    DevelopTabLightHelp => "develop-tab-light-help" [],
    DevelopTabColorHelp => "develop-tab-color-help" [],
    DevelopTabDetailHelp => "develop-tab-detail-help" [],
    DevelopTabMaskHelp => "develop-tab-mask-help" [],
    DevelopTabLensHelp => "develop-tab-lens-help" [],
    DevelopTabCropHelp => "develop-tab-crop-help" [],
    DevelopTabHistoryPhotoHelp => "develop-tab-history-photo-help" [],

    // Develop photo info. Filenames, camera and lens metadata, coordinates, and
    // dimensions are raw values and stay verbatim in their arguments.
    DevelopInfoTitle => "develop-info-title" [],
    DevelopInfoFile => "develop-info-file" [],
    DevelopInfoFormat => "develop-info-format" [],
    DevelopInfoSize => "develop-info-size" [],
    DevelopInfoEnlarged => "develop-info-enlarged" [],
    DevelopInfoCropped => "develop-info-cropped" [],
    DevelopInfoHdr => "develop-info-hdr" [],
    /// The HDR value sentence; `stops` is the raw number, formatted by the app.
    DevelopInfoHdrValue => "develop-info-hdr-value" ["stops"],
    DevelopInfoTaken => "develop-info-taken" [],
    DevelopInfoCamera => "develop-info-camera" [],
    DevelopInfoLens => "develop-info-lens" [],
    DevelopInfoFocalLength => "develop-info-focal-length" [],
    DevelopInfoAperture => "develop-info-aperture" [],
    DevelopInfoIso => "develop-info-iso" [],
    DevelopInfoShutter => "develop-info-shutter" [],
    DevelopInfoLocation => "develop-info-location" [],
    DevelopInfoFocusArea => "develop-info-focus-area" [],
    DevelopInfoFocusDistance => "develop-info-focus-distance" [],

    // Develop history panel chrome.
    DevelopHistorySnapshotNameHint => "develop-history-snapshot-name-hint" [],
    DevelopHistoryNewSnapshot => "develop-history-new-snapshot" [],
    DevelopHistoryRenameSnapshot => "develop-history-rename-snapshot" [],
    DevelopHistorySnapshotsSection => "develop-history-snapshots-section" [],
    DevelopHistoryStepsSection => "develop-history-steps-section" [],

    // Develop history step descriptors. Services deliver presentation-neutral
    // descriptors; these complete messages format them in the active catalog.
    // Snapshot names, author names, look names, and layer names are raw values.
    DevelopHistoryUnedited => "develop-history-unedited" [],
    DevelopHistoryFirstEdits => "develop-history-first-edits" [],
    /// A step that returned to an earlier state (no changed parts).
    DevelopHistoryBack => "develop-history-back" [],
    /// A summary of one changed part; `part` is a complete part message.
    DevelopHistoryOnePart => "develop-history-one-part" ["part"],
    /// A summary of two changed parts; each is a complete part message.
    DevelopHistoryTwoParts => "develop-history-two-parts" ["first", "second"],
    /// More changes than are listed, as a count.
    DevelopHistoryCount => "develop-history-count" ["count"],
    /// The author wrapper; `author` is a raw name, `step` a complete message.
    DevelopHistoryAuthor => "develop-history-author" ["author", "step"],
    DevelopHistoryPartCameraProfile => "develop-history-part-camera-profile" [],
    DevelopHistoryPartAiEnlargement => "develop-history-part-ai-enlargement" [],
    DevelopHistoryPartAiNoiseRemoval => "develop-history-part-ai-noise-removal" [],
    DevelopHistoryPartRepair => "develop-history-part-repair" [],
    DevelopHistoryPartLensCorrection => "develop-history-part-lens-correction" [],
    DevelopHistoryPartCrop => "develop-history-part-crop" [],
    /// An adjustment group name; `kind` is a stable select key. Shared with
    /// the adjustments panels through `history_format::adjustment_key`.
    DevelopAdjustmentName => "develop-adjustment-name" ["kind"],
    /// One light slider name; `slider` is a stable select key from
    /// `LightSliderKind::key`. Shared with the adjustments panels.
    DevelopLightSliderName => "develop-light-slider-name" ["slider"],
    /// `name` is the raw look name.
    DevelopHistoryPartLook => "develop-history-part-look" ["name"],
    DevelopHistoryPartNoLook => "develop-history-part-no-look" [],
    /// One added layer; `name` is the raw layer name.
    DevelopHistoryPartLayerAddedOne => "develop-history-part-layer-added-one" ["name"],
    /// Several added layers, as a count.
    DevelopHistoryPartLayerAddedCount => "develop-history-part-layer-added-count" ["count"],
    /// One removed layer; `name` is the raw layer name.
    DevelopHistoryPartLayerRemovedOne => "develop-history-part-layer-removed-one" ["name"],
    /// Several removed layers, as a count.
    DevelopHistoryPartLayerRemovedCount => "develop-history-part-layer-removed-count" ["count"],
    /// Several layers changed, or layers were added and removed.
    DevelopHistoryPartLayersChanged => "develop-history-part-layers-changed" [],
    /// What changed about one layer; `name` is the raw layer name.
    DevelopHistoryPartLayerChanged => "develop-history-part-layer-changed" ["name", "change"],
    DevelopHistoryPartLayerShown => "develop-history-part-layer-shown" [],
    DevelopHistoryPartLayerHidden => "develop-history-part-layer-hidden" [],
    DevelopHistoryPartLayerName => "develop-history-part-layer-name" [],
    DevelopHistoryPartLayerColorTag => "develop-history-part-layer-color-tag" [],
    DevelopHistoryPartLayerEffect => "develop-history-part-layer-effect" [],
    DevelopHistoryPartLayerOrder => "develop-history-part-layer-order" [],

    // Develop editor shell: dock titles, the variant selector, and statuses.
    DevelopDockLayers => "develop-dock-layers" [],
    DevelopVariantOriginal => "develop-variant-original" [],
    /// `number` is the raw variant number.
    DevelopVariantCopy => "develop-variant-copy" ["number"],
    DevelopVariantNewCopy => "develop-variant-new-copy" [],
    DevelopVariantNewCopyHint => "develop-variant-new-copy-hint" [],
    /// `number` is the raw variant number.
    DevelopStatusVariantCreated => "develop-status-variant-created" ["number"],
    DevelopErrorVariantCreate => "develop-error-variant-create" [TECHNICAL_DETAILS],
    /// `kind` is a stable select key (original/copy), and `number` is the raw
    /// variant number, supplied for both branches. The cached status keeps
    /// only these stable values, never a preformatted name, so it rerenders
    /// after a language change.
    DevelopStatusVariantShown => "develop-status-variant-shown" ["kind", "number"],
    DevelopErrorVariantOpen => "develop-error-variant-open" [TECHNICAL_DETAILS],
    DevelopErrorHistogram => "develop-error-histogram" [TECHNICAL_DETAILS],
    DevelopNoPhotoOpen => "develop-no-photo-open" [],
    DevelopBackgroundTitle => "develop-background-title" [],
    DevelopBackgroundHint => "develop-background-hint" [],
    DevelopDustRepairCount => "develop-dust-repair-count" ["count"],
    DevelopErrorPreviewUpdate => "develop-error-preview-update" [TECHNICAL_DETAILS],
    DevelopErrorPreviewBeforeUpdate => "develop-error-preview-before-update" [TECHNICAL_DETAILS],
    DevelopErrorMaskEdit => "develop-error-mask-edit" [TECHNICAL_DETAILS],
    DevelopStatusNoMixerColor => "develop-status-no-mixer-color" [],
    DevelopErrorMixerColorPick => "develop-error-mixer-color-pick" [TECHNICAL_DETAILS],
    /// `color` is a stable select key of the mixer color, so the whole status
    /// is localized; it is not raw text.
    DevelopStatusMixerColorChosen => "develop-status-mixer-color-chosen" ["color"],
    /// `names` are the raw missing add-on names, joined only at render.
    DevelopMissingAddOnsWarning => "develop-missing-add-ons-warning" ["names"],

    // Adjustments panel: the white-balance, curves, and detail controls. Section
    // titles reuse DevelopAdjustmentName and the seven light sliders reuse
    // DevelopLightSliderName. Kelvin values, pixel and degree units, and the
    // numeric curve readout are raw values and stay verbatim.
    DevelopWbPickGray => "develop-wb-pick-gray" [],
    DevelopWbPickGrayHint => "develop-wb-pick-gray-hint" [],
    DevelopWbKelvin => "develop-wb-kelvin" [],
    DevelopWbPresets => "develop-wb-presets" [],
    /// `preset` is a stable select key of a white-balance preset (by index);
    /// `name` is the raw preset name, shown verbatim by the `other` branch so an
    /// unknown future preset is never mislabeled as a known one.
    DevelopWbPresetName => "develop-wb-preset-name" ["preset", "name"],
    DevelopWbTemperature => "develop-wb-temperature" [],
    DevelopWbTint => "develop-wb-tint" [],
    /// `channel` is a stable select key of a curve channel. RGB is a technical
    /// token and stays unchanged.
    DevelopChannelName => "develop-channel-name" ["channel"],
    /// A channel with unsaved changes; `name` is a complete channel-name message.
    DevelopChannelEdited => "develop-channel-edited" ["name"],
    DevelopCurveRemovePoint => "develop-curve-remove-point" [],
    DevelopCurveRemovePointHint => "develop-curve-remove-point-hint" [],
    /// `region` is a stable select key of a range of tones that bends a curve.
    DevelopCurveRegionName => "develop-curve-region-name" ["region"],
    DevelopMixerNotUsedBw => "develop-mixer-not-used-bw" [],
    DevelopSharpeningAmount => "develop-sharpening-amount" [],
    DevelopSharpeningRadius => "develop-sharpening-radius" [],
    DevelopSharpeningThreshold => "develop-sharpening-threshold" [],
    DevelopSharpeningHint => "develop-sharpening-hint" [],
    DevelopNoiseLuminance => "develop-noise-luminance" [],
    DevelopNoiseKeepDetail => "develop-noise-keep-detail" [],
    DevelopNoiseColor => "develop-noise-color" [],
    DevelopSkinSmoothness => "develop-skin-smoothness" [],
    DevelopSkinEvenColor => "develop-skin-even-color" [],
    DevelopSkinKeepPores => "develop-skin-keep-pores" [],
    DevelopSkinSize => "develop-skin-size" [],
    DevelopSkinHint => "develop-skin-hint" [],
    DevelopVignetteAmount => "develop-vignette-amount" [],
    DevelopVignetteMidpoint => "develop-vignette-midpoint" [],
    DevelopVignetteRoundness => "develop-vignette-roundness" [],
    DevelopVignetteFeather => "develop-vignette-feather" [],
    DevelopVignetteHint => "develop-vignette-hint" [],
    DevelopGrainAmount => "develop-grain-amount" [],
    DevelopGrainSize => "develop-grain-size" [],
    DevelopGrainRoughness => "develop-grain-roughness" [],
    DevelopGrainHint => "develop-grain-hint" [],
    DevelopColorVibrance => "develop-color-vibrance" [],
    DevelopColorSaturation => "develop-color-saturation" [],
    /// The hover text of every adjustment slider label.
    DevelopSliderResetHint => "develop-slider-reset-hint" [],

    // Color tools: the color mixer, color grading, and black and white. Mixer
    // colors, tones, and filters use stable select keys; the swatch colors
    // themselves are pixels and never localized.
    /// `color` is a stable select key of a mixer color, from `mixer_color_key`.
    DevelopMixerColorName => "develop-mixer-color-name" ["color"],
    /// Shared by the mixer and the hue-range wheel.
    DevelopPickFromPhoto => "develop-pick-from-photo" [],
    DevelopMixerPickHint => "develop-mixer-pick-hint" [],
    DevelopMixerHue => "develop-mixer-hue" [],
    /// `before` and `after` are stable select keys of the neighboring mixer
    /// colors, so the whole hint is one complete message.
    DevelopMixerHueHint => "develop-mixer-hue-hint" ["before", "after"],
    DevelopMixerSaturation => "develop-mixer-saturation" [],
    DevelopMixerLuminance => "develop-mixer-luminance" [],
    /// `tone` is a stable select key of a grading tone.
    DevelopToneName => "develop-tone-name" ["tone"],
    DevelopGradingWheelHint => "develop-grading-wheel-hint" [],
    DevelopGradingHue => "develop-grading-hue" [],
    DevelopGradingSaturation => "develop-grading-saturation" [],
    DevelopGradingLuminance => "develop-grading-luminance" [],
    DevelopGradingBlending => "develop-grading-blending" [],
    DevelopGradingBalance => "develop-grading-balance" [],
    DevelopGradingHint => "develop-grading-hint" [],
    DevelopBwRemoveColor => "develop-bw-remove-color" [],
    DevelopBwRemoveColorHint => "develop-bw-remove-color-hint" [],
    DevelopBwFilter => "develop-bw-filter" [],
    /// `filter` is a stable select key of a black-and-white filter; `name` is
    /// the raw filter name, shown verbatim by the `other` branch so an unknown
    /// value is never mislabeled as a known filter.
    DevelopBwFilterName => "develop-bw-filter-name" ["filter", "name"],
    DevelopBwFilterCustom => "develop-bw-filter-custom" [],
    DevelopBwFilterHint => "develop-bw-filter-hint" [],

    // Hue-range wheel for masks. The degree unit and the color readout are raw.
    DevelopHuePickHint => "develop-hue-pick-hint" [],
    DevelopHueWheelHint => "develop-hue-wheel-hint" [],
    DevelopHueHue => "develop-hue-hue" [],
    DevelopHueWidth => "develop-hue-width" [],
    DevelopHueLeastSaturated => "develop-hue-least-saturated" [],
    DevelopHueMostSaturated => "develop-hue-most-saturated" [],
    DevelopHueSmoothness => "develop-hue-smoothness" [],
    DevelopErrorHuePick => "develop-error-hue-pick" [TECHNICAL_DETAILS],
    DevelopStatusHueGray => "develop-status-hue-gray" [],

    // Grey picker for the white balance. The RGB percent readout is a raw
    // technical value and stays verbatim.
    DevelopErrorGreyPick => "develop-error-grey-pick" [TECHNICAL_DETAILS],
    DevelopStatusGreyTooDark => "develop-status-grey-too-dark" [],
    DevelopStatusGreyTooBright => "develop-status-grey-too-bright" [],
    DevelopStatusGreyOutOfRange => "develop-status-grey-out-of-range" [],
    DevelopStatusGreySet => "develop-status-grey-set" [],
    DevelopGreyHintTooDark => "develop-grey-hint-too-dark" [],
    DevelopGreyHintTooBright => "develop-grey-hint-too-bright" [],
    DevelopGreyHintGray => "develop-grey-hint-gray" [],
    DevelopGreyHintColorful => "develop-grey-hint-colorful" [],
    DevelopGreyHintClick => "develop-grey-hint-click" [],

    // Histogram. The style choices reuse HistogramBrightness and the raw RGB
    // token; HistogramStyle serialization is unchanged.
    DevelopHistogramHint => "develop-histogram-hint" [],
    /// The HDR hint; `stops` is the raw number of stops above white.
    DevelopHistogramHintHdr => "develop-histogram-hint-hdr" ["stops"],
    /// `kind` is a stable select key (shadows/highlights); `percent` is the raw
    /// formatted percentage or dash.
    DevelopHistogramClipping => "develop-histogram-clipping" ["kind", "percent"],
    DevelopHistogramClippingShadowsHint => "develop-histogram-clipping-shadows-hint" [],
    DevelopHistogramClippingHighlightsHint => "develop-histogram-clipping-highlights-hint" [],
    DevelopHistogramClippingHighlightsHdrHint => "develop-histogram-clipping-highlights-hdr-hint" [],

    // AI noise removal. The raw fallback problem text goes only through
    // technical-details in the localized wrapper.
    DevelopEnlargeToggle => "develop-enlarge-toggle" [],
    DevelopEnlargeToggleHint => "develop-enlarge-toggle-hint" [],
    // $times is the raw factor of the width and height.
    DevelopEnlargeTimes => "develop-enlarge-times" ["times"],
    DevelopEnlargeSize => "develop-enlarge-size" ["width", "height"],
    DevelopEnlargeTooLarge => "develop-enlarge-too-large" [],
    DevelopEnlargeZoomIn => "develop-enlarge-zoom-in" [],
    DevelopEnlargeProgress => "develop-enlarge-progress" ["percent"],
    DevelopStatusEnlargeFallback => "develop-status-enlarge-fallback" [TECHNICAL_DETAILS],
    DevelopDenoiseToggle => "develop-denoise-toggle" [],
    DevelopDenoiseToggleHint => "develop-denoise-toggle-hint" [],
    DevelopDenoiseAmount => "develop-denoise-amount" [],
    /// `percent` is the raw formatted progress percentage.
    DevelopDenoiseProgress => "develop-denoise-progress" ["percent"],
    DevelopErrorDenoise => "develop-error-denoise" [TECHNICAL_DETAILS],
    DevelopStatusDenoiseFallback => "develop-status-denoise-fallback" [TECHNICAL_DETAILS],

    // Dodge and burn choices. The stored layer names (DodgeBurn::name) are raw
    // persisted values and are never localized; only the choice labels are.
    DevelopDodgeBurnTitle => "develop-dodge-burn-title" [],
    /// `change` is a stable select key (dodge/burn).
    DevelopDodgeBurnChange => "develop-dodge-burn-change" ["change"],
    DevelopDodgeBurnDodgeHint => "develop-dodge-burn-dodge-hint" [],
    DevelopDodgeBurnBurnHint => "develop-dodge-burn-burn-hint" [],
    DevelopDodgeBurnChangeLabel => "develop-dodge-burn-change-label" [],
    /// `tones` is a stable select key of the reacting brightness range.
    DevelopDodgeBurnTones => "develop-dodge-burn-tones" ["tones"],
    DevelopDodgeBurnTonesHint => "develop-dodge-burn-tones-hint" [],
    DevelopDodgeBurnHint => "develop-dodge-burn-hint" [],

    // Color chart camera profiles. The editable default profile name and the
    // made profile's name are raw persisted values and stay verbatim. Chart
    // reading errors keep their structured ServiceError and are mapped at
    // render; unknown diagnostics appear only as technical details.
    DevelopChartNewProfile => "develop-chart-new-profile" [],
    DevelopChartNewProfileHint => "develop-chart-new-profile-hint" [],
    DevelopChartNotFound => "develop-chart-not-found" [],
    DevelopErrorChartSearch => "develop-error-chart-search" [TECHNICAL_DETAILS],
    DevelopChartTitle => "develop-chart-title" [],
    DevelopChartSearching => "develop-chart-searching" [],
    /// `before` and `after` are the raw formatted average color differences.
    DevelopChartDifference => "develop-chart-difference" ["before", "after"],
    DevelopChartDifferenceHint => "develop-chart-difference-hint" [],
    /// `best` is the raw formatted achievable difference.
    DevelopChartCastWarning => "develop-chart-cast-warning" ["best"],
    /// A chart reading problem. `kind` is a stable select key of the domain
    /// problem (not-found/too-bright/too-dark/unusable) from
    /// `ServiceError::Chart`, or `other` for unstructured errors, which show
    /// the raw diagnostic as technical details.
    DevelopChartProblem => "develop-chart-problem" ["kind", TECHNICAL_DETAILS],
    DevelopChartMoveCorners => "develop-chart-move-corners" [],
    DevelopChartName => "develop-chart-name" [],
    DevelopChartSetWb => "develop-chart-set-wb" [],
    DevelopChartSetWbHint => "develop-chart-set-wb-hint" [],
    DevelopChartSetExposure => "develop-chart-set-exposure" [],
    DevelopChartSetExposureHint => "develop-chart-set-exposure-hint" [],
    DevelopChartMakeProfile => "develop-chart-make-profile" [],
    DevelopChartFindAgain => "develop-chart-find-again" [],
    /// `name` is the raw made-profile name.
    DevelopChartProfileMade => "develop-chart-profile-made" ["name"],
    /// Making a profile from a chart failed. `kind` is a stable select key of
    /// the chart domain problem, and the branches keep the whole "Failed to
    /// make the profile: ..." sentence. This status-bar message is distinct
    /// from the canvas warning DevelopChartProblem. Non-chart errors use the
    /// shared ServiceError mapping with DevelopErrorChartProfileFallback.
    DevelopErrorChartProfile => "develop-error-chart-profile" ["kind", TECHNICAL_DETAILS],
    /// Fallback for a non-chart profile-creation error whose structured
    /// ServiceError variant has no shared mapping; raw diagnostic only.
    DevelopErrorChartProfileFallback => "develop-error-chart-profile-fallback" [TECHNICAL_DETAILS],

    // Develop presets, layer templates, and shared camera-profile text.
    // Preset, template, and profile names, camera names, paths, and diagnostics
    // are raw values and stay verbatim. The `*-kind` arguments are stable
    // select keys ("zero"/"nonzero"), so each status is one complete message
    // whose clauses a translation can reorder; no preformatted count or
    // translated clause is embedded in a cached status.

    // Shared camera-profile presentation, from develop::profile_text.
    /// `profile` is a stable select key of the camera profile; `name` is the
    /// raw stored name, shown verbatim by the `file` branch so an imported
    /// profile is never mislabeled as a built-in one.
    DevelopProfileName => "develop-profile-name" ["profile", "name"],
    /// `profile` is a stable select key of the camera profile.
    DevelopProfileHint => "develop-profile-hint" ["profile"],
    /// `camera-kind` is "known" with the raw camera name in `camera`, or "any".
    DevelopProfileImportedHint => "develop-profile-imported-hint" ["camera-kind", "camera"],

    // Copy, paste, reset, and profile choice in the Develop toolbar and the
    // Library edits menu.
    DevelopCopyEdits => "develop-copy-edits" [],
    DevelopCopyEditsHint => "develop-copy-edits-hint" [],
    DevelopPasteEdits => "develop-paste-edits" [],
    /// The toolbar paste hint, combined with its shortcut by ShortcutHint.
    DevelopPasteEditsHint => "develop-paste-edits-hint" [],
    DevelopPasteEditsDisabledHint => "develop-paste-edits-disabled-hint" [],
    /// The Library menu paste hint for all selected photos.
    DevelopPasteEditsHintSelection => "develop-paste-edits-hint-selection" [],
    DevelopPasteEditsDisabledHintSelection => "develop-paste-edits-disabled-hint-selection" [],
    DevelopPasteRepairs => "develop-paste-repairs" [],
    DevelopUsePresetMenu => "develop-use-preset-menu" [],
    DevelopResetEdits => "develop-reset-edits" [],
    DevelopCameraProfileMenu => "develop-camera-profile-menu" [],
    DevelopCameraProfileDisabledHint => "develop-camera-profile-disabled-hint" [],
    /// `count` is the numeric number of copied settings.
    DevelopStatusCopiedSettings => "develop-status-copied-settings" ["count"],
    DevelopStatusNothingToCopy => "develop-status-nothing-to-copy" [],
    DevelopErrorCopyEdits => "develop-error-copy-edits" [TECHNICAL_DETAILS],
    DevelopStatusNothingToPaste => "develop-status-nothing-to-paste" [],
    DevelopErrorChangeEdits => "develop-error-change-edits" [TECHNICAL_DETAILS],
    /// `count` is the numeric number of photos being checked.
    DevelopStatusCheckingProfile => "develop-status-checking-profile" ["count"],
    DevelopErrorCheckProfile => "develop-error-check-profile" [TECHNICAL_DETAILS],

    // The result of a change of edits, mapped from the owned PendingOperation
    // descriptor in edit_presets.rs. `changed`, `unfit`, and `failed` are
    // numeric arguments with their own plurals; `unfit-kind` and `failed-kind`
    // are stable select keys that include or omit the complete clauses.
    /// Nothing changed; this shape does not name the operation.
    DevelopStatusNothingChanged => "develop-status-nothing-changed" ["unfit-kind", "unfit", "failed-kind", "failed"],
    /// `settings` is the numeric number of pasted settings.
    DevelopStatusPasted => "develop-status-pasted" ["settings", "changed", "unfit-kind", "unfit", "failed-kind", "failed"],
    /// `name` is the raw camera-profile name.
    DevelopStatusProfileUsed => "develop-status-profile-used" ["name", "changed", "unfit-kind", "unfit", "failed-kind", "failed"],
    /// `name` is the raw preset name.
    DevelopStatusPresetUsed => "develop-status-preset-used" ["name", "changed", "unfit-kind", "unfit", "failed-kind", "failed"],
    DevelopStatusReset => "develop-status-reset" ["changed", "unfit-kind", "unfit", "failed-kind", "failed"],

    // The reset confirmation, with complete title, text, and accept messages.
    /// `count` is the numeric number of photos to reset.
    DevelopResetQuestion => "develop-reset-question" ["count"],
    DevelopResetText => "develop-reset-text" [],
    DevelopResetAccept => "develop-reset-accept" [],

    // The presets panel and its save and manage dialogs. DialogCancel is
    // shared; the action labels are scoped to the Develop dialogs.
    DevelopPresetsTitle => "develop-presets-title" [],
    DevelopSaveAsPreset => "develop-save-as-preset" [],
    DevelopSaveAsPresetHint => "develop-save-as-preset-hint" [],
    DevelopSaveAsPresetDisabledHint => "develop-save-as-preset-disabled-hint" [],
    DevelopRenameOrDelete => "develop-rename-or-delete" [],
    DevelopNoPresets => "develop-no-presets" [],
    DevelopSavePresetTitle => "develop-save-preset-title" [],
    DevelopPresetNameHint => "develop-preset-name-hint" [],
    DevelopPresetReplaceWarning => "develop-preset-replace-warning" [],
    DevelopActionSave => "develop-action-save" [],
    DevelopActionReplace => "develop-action-replace" [],
    DevelopActionRename => "develop-action-rename" [],
    DevelopActionDelete => "develop-action-delete" [],
    DevelopActionClose => "develop-action-close" [],
    DevelopActionImport => "develop-action-import" [],
    DevelopActionExport => "develop-action-export" [],
    DevelopActionExportAll => "develop-action-export-all" [],
    /// `name` is the raw preset name.
    DevelopStatusPresetSaved => "develop-status-preset-saved" ["name"],
    /// `name` is the raw new preset name.
    DevelopStatusPresetRenamed => "develop-status-preset-renamed" ["name"],
    DevelopStatusPresetNameTaken => "develop-status-preset-name-taken" [],
    DevelopErrorPresetRename => "develop-error-preset-rename" [TECHNICAL_DETAILS],
    /// `name` is the raw deleted preset name.
    DevelopStatusPresetDeleted => "develop-status-preset-deleted" ["name"],
    DevelopErrorImportPresetsSave => "develop-error-import-presets-save" [TECHNICAL_DETAILS],
    DevelopErrorPresetsSave => "develop-error-presets-save" [TECHNICAL_DETAILS],
    /// A standalone count label beside a preset name in the manage list,
    /// formatted immediately for that widget, never embedded in a status.
    DevelopSettingCount => "develop-setting-count" ["count"],

    // The shared manage list of preset_dialog.rs.
    DevelopManageEmpty => "develop-manage-empty" [],
    DevelopRenameDisabledHint => "develop-rename-disabled-hint" [],

    // Layer templates: the toolbar menu, the dialogs, the reports, and the
    // mask-doubt signs. Template names and paths are raw values; raw name lists
    // are joined only as raw list values when the status is rendered.
    DevelopAddLayerTemplateMenu => "develop-add-layer-template-menu" [],
    DevelopTemplatesMenu => "develop-templates-menu" [],
    DevelopTemplatesMenuHint => "develop-templates-menu-hint" [],
    DevelopNoTemplates => "develop-no-templates" [],
    DevelopSaveAsTemplate => "develop-save-as-template" [],
    DevelopSaveAsTemplateHint => "develop-save-as-template-hint" [],
    DevelopSaveAsTemplateDisabledHint => "develop-save-as-template-disabled-hint" [],
    DevelopManageTemplates => "develop-manage-templates" [],
    /// `count` is the numeric number of layers the template adds.
    DevelopTemplateAddHint => "develop-template-add-hint" ["count"],
    /// A standalone count label beside a template name in the manage list,
    /// formatted immediately for that widget, never embedded in a status.
    DevelopLayerCount => "develop-layer-count" ["count"],
    /// `doubt` is a stable select key of the mask doubt (painted/found-subject/
    /// missing-subject); the click instruction is part of the complete hint.
    DevelopMaskDoubtHint => "develop-mask-doubt-hint" ["doubt"],
    /// `added` and `missing` are numeric; `missing-kind` and `check-kind` are
    /// stable select keys ("zero"/"nonzero").
    DevelopStatusLayersAdded => "develop-status-layers-added" ["added", "missing-kind", "missing", "check-kind"],
    DevelopLayerTemplatesTitle => "develop-layer-templates-title" [],
    /// `name` is the raw template name.
    DevelopStatusTemplateSaved => "develop-status-template-saved" ["name"],
    /// `name` is the raw new template name.
    DevelopStatusTemplateRenamed => "develop-status-template-renamed" ["name"],
    /// `name` is the raw deleted template name.
    DevelopStatusTemplateDeleted => "develop-status-template-deleted" ["name"],
    DevelopStatusNoLayersToSave => "develop-status-no-layers-to-save" [],
    DevelopErrorTemplateSave => "develop-error-template-save" [TECHNICAL_DETAILS],
    DevelopErrorTemplatesSave => "develop-error-templates-save" [TECHNICAL_DETAILS],
    DevelopErrorTemplatesImport => "develop-error-templates-import" [TECHNICAL_DETAILS],
    /// `count` is the numeric number of imported templates; `path` is the raw
    /// path; `renamed-kind` and `mask-check-kind` are stable select keys;
    /// `names` are the raw final template names, joined only at render.
    DevelopStatusTemplatesImported => "develop-status-templates-imported" ["count", "path", "renamed-kind", "names", "mask-check-kind"],
    DevelopStatusTemplateGone => "develop-status-template-gone" [],
    /// `count` is the numeric number of exported templates; `path` is raw.
    DevelopStatusTemplatesExported => "develop-status-templates-exported" ["count", "path"],
    DevelopErrorTemplatesExport => "develop-error-templates-export" [TECHNICAL_DETAILS],
    /// `name` is the raw template name.
    DevelopStatusAddingTemplate => "develop-status-adding-template" ["name"],
    /// `name` is the raw template name; `count` is the numeric photo count.
    DevelopStatusAddingTemplateTo => "develop-status-adding-template-to" ["name", "count"],
    DevelopErrorAddLayers => "develop-error-add-layers" [TECHNICAL_DETAILS],
    /// `changed`, `check`, and `failed` are numeric; `check-kind` and
    /// `failed-kind` are stable select keys ("zero"/"nonzero").
    DevelopStatusTemplatesAdded => "develop-status-templates-added" ["changed", "check-kind", "check", "failed-kind", "failed"],
    /// The app-supplied filter name of the native template file dialogs. The
    /// default filename payloads stay unchanged raw values.
    DevelopTemplateFileFilter => "develop-template-file-filter" [],
    DevelopSaveTemplateTitle => "develop-save-template-title" [],
    DevelopTemplateNameHint => "develop-template-name-hint" [],
    /// `count` is the raw numeric number of selected layers.
    DevelopTemplateOnlySelected => "develop-template-only-selected" ["count"],
    /// `count` is the raw numeric number of all layers.
    DevelopTemplateWholeStack => "develop-template-whole-stack" ["count"],
    DevelopTemplateMasksNote => "develop-template-masks-note" [],
    DevelopTemplateReplaceWarning => "develop-template-replace-warning" [],

    // The lens panel. Lens names, camera names, and diagnostics are raw values
    // and stay verbatim. Unit suffixes (" mm", "f/…") and the numeric slider
    // formats stay raw, like the other Develop units. The `*-kind` arguments
    // are stable select keys, so each text is one complete message.
    DevelopLensCorrect => "develop-lens-correct" [],
    DevelopLensCorrectHint => "develop-lens-correct-hint" [],
    DevelopLensProfileTitle => "develop-lens-profile-title" [],
    DevelopLensManualTitle => "develop-lens-manual-title" [],
    DevelopLensReset => "develop-lens-reset" [],
    DevelopLensFringesTitle => "develop-lens-fringes-title" [],
    DevelopLensZoomHint => "develop-lens-zoom-hint" [],
    DevelopLensAppliesHint => "develop-lens-applies-hint" [],
    // Slider labels shared by the manual group and the profile amounts.
    DevelopLensDistortion => "develop-lens-distortion" [],
    DevelopLensCorners => "develop-lens-corners" [],
    DevelopLensRedCyan => "develop-lens-red-cyan" [],
    DevelopLensBlueYellow => "develop-lens-blue-yellow" [],
    DevelopLensPurple => "develop-lens-purple" [],
    DevelopLensGreen => "develop-lens-green" [],
    DevelopLensUseProfile => "develop-lens-use-profile" [],
    DevelopLensUseProfileHint => "develop-lens-use-profile-hint" [],
    DevelopLensChoose => "develop-lens-choose" [],
    /// The hover text of the Import… button, which reuses DevelopActionImport.
    DevelopLensImportHint => "develop-lens-import-hint" [],
    DevelopLensSourceDatabase => "develop-lens-source-database" [],
    DevelopLensSourceDatabaseHint => "develop-lens-source-database-hint" [],
    DevelopLensSourceEmbedded => "develop-lens-source-embedded" [],
    /// Also the weak text below an embedded profile; same words, one message.
    DevelopLensSourceEmbeddedHint => "develop-lens-source-embedded-hint" [],
    /// `name` is the raw detected lens name.
    DevelopLensFound => "develop-lens-found" ["name"],
    DevelopLensPhotoContainsProfile => "develop-lens-photo-contains-profile" [],
    /// `stored-kind` is "known" with the raw stored lens name in `lens`, or
    /// "unknown" without one.
    DevelopLensNotFound => "develop-lens-not-found" ["stored-kind", "lens"],
    DevelopLensFinishedPhotoHint => "develop-lens-finished-photo-hint" [],
    DevelopLensSearchHint => "develop-lens-search-hint" [],
    /// `source` is a stable select key ("imported"/"lensfun"); `name` is the
    /// raw lens name, shown verbatim by both branches.
    DevelopLensChoiceName => "develop-lens-choice-name" ["source", "name"],
    /// `found-kind` is a stable select key ("none"/"some"/"capped"); `count`
    /// and `shown` are numeric.
    DevelopLensSearchCount => "develop-lens-search-count" ["found-kind", "count", "shown"],
    DevelopLensFocalLengthHint => "develop-lens-focal-length-hint" [],
    DevelopLensApertureHint => "develop-lens-aperture-hint" [],
    /// `profile-kind` is a stable select key ("embedded"/"database").
    DevelopLensAmountMissingHint => "develop-lens-amount-missing-hint" ["profile-kind"],
    DevelopLensRemoveFringes => "develop-lens-remove-fringes" [],
    DevelopErrorLensCorrection => "develop-error-lens-correction" [TECHNICAL_DETAILS],
    DevelopStatusLensProfileUnusable => "develop-status-lens-profile-unusable" [],
    DevelopErrorLensProfilesImport => "develop-error-lens-profiles-import" [TECHNICAL_DETAILS],
    /// The app-supplied filter name of the native lens-profile file dialog.
    DevelopLensFileFilter => "develop-lens-file-filter" [],
    DevelopStatusLensProfileAlreadyImported => "develop-status-lens-profile-already-imported" [],
    /// The structured import report. `added` and `more` are numeric;
    /// `renamed-shape` is a stable select key ("none"/"one"/"two"/"three"/
    /// "more") that selects how many raw old/new name pairs the message
    /// shows, so no renamed list is flattened into an English string.
    DevelopStatusLensProfilesImported => "develop-status-lens-profiles-imported" ["added", "renamed-shape", "old-1", "new-1", "old-2", "new-2", "old-3", "new-3", "more"],

    // The look panel. Look and profile names, camera names, and diagnostics
    // are raw values and stay verbatim. Camera-profile presentation reuses
    // the shared develop-profile-* messages through develop::profile_text.
    DevelopLookProfileLabel => "develop-look-profile-label" [],
    DevelopLookProfileLabelHint => "develop-look-profile-label-hint" [],
    /// The raw file diagnostic is identified as technical details.
    DevelopLookProfileNotUsed => "develop-look-profile-not-used" [TECHNICAL_DETAILS],
    /// `camera` is the raw camera name.
    DevelopLookDefaultForCamera => "develop-look-default-for-camera" ["camera"],
    /// `group` is a stable select key ("color"/"film"/"cinema"/"black-white"/
    /// "imported") of the look group, never the translated label.
    DevelopLookGroup => "develop-look-group" ["group"],
    DevelopLookEmptyHint => "develop-look-empty-hint" [],
    /// The hover text of the Import… button, which reuses DevelopActionImport.
    DevelopLookImportButtonHint => "develop-look-import-button-hint" [],
    /// `name` is the raw look name; the raw file diagnostic is identified as
    /// technical details.
    DevelopLookNotUsed => "develop-look-not-used" ["name", TECHNICAL_DETAILS],
    DevelopLookAmount => "develop-look-amount" [],
    /// The display name of the tile that stands for the photo without a look.
    /// The functional name of that synthetic look stays unchanged.
    DevelopLookNone => "develop-look-none" [],
    /// `look-kind` is "none" or "some" with the raw look name in `name`.
    DevelopLookSectionTitle => "develop-look-section-title" ["look-kind", "name"],
    DevelopLookRemoveFromList => "develop-look-remove-from-list" [],
    /// `name` is the raw shown name of the imported file.
    DevelopLookRemoveHint => "develop-look-remove-hint" ["name"],
    DevelopErrorLookPreviews => "develop-error-look-previews" [TECHNICAL_DETAILS],
    DevelopErrorLookListStore => "develop-error-look-list-store" [TECHNICAL_DETAILS],
    DevelopErrorLookImport => "develop-error-look-import" [TECHNICAL_DETAILS],
    /// The structured import status. `kind` is a stable select key
    /// ("look"/"profile-camera"/"profile"); `name` and `camera` are raw.
    DevelopStatusLookImported => "develop-status-look-imported" ["kind", "name", "camera"],
    /// The app-supplied filter name of the native look file dialog.
    DevelopLookFileFilter => "develop-look-file-filter" [],

    // The Layers panel, the area tools, the people tool, and the node view.
    // Layer, group, and default names, retouch and effect names, look names,
    // and diagnostics are raw values and stay verbatim. shape_name and
    // parts_name keep their raw functional names for stored layer names; the
    // display mappings here are presentation only. Unit-like readouts
    // (exposure, opacity percent) and icons stay raw. The select arguments
    // (`collapsed-kind`, `found-kind`, `moved-kind`, `note`, `part`,
    // `retouch`, `mode`, `combine`, `shape`) are stable keys, never display
    // text.

    // The layer stack, its toolbar, and the layer menu. Rename and Delete
    // reuse DevelopActionRename and DevelopActionDelete; "No photo is open"
    // reuses DevelopNoPhotoOpen; "Background" reuses DevelopBackgroundTitle.
    DevelopLayersAddMenu => "develop-layers-add-menu" [],
    DevelopLayersAddQuestion => "develop-layers-add-question" [],
    DevelopLayersWholePhoto => "develop-layers-whole-photo" [],
    DevelopLayersAddMenuHint => "develop-layers-add-menu-hint" [],
    DevelopLayersActionGroup => "develop-layers-action-group" [],
    DevelopLayersActionDuplicate => "develop-layers-action-duplicate" [],
    DevelopLayersActionUngroup => "develop-layers-action-ungroup" [],
    DevelopLayersSaveAsTemplate => "develop-layers-save-as-template" [],
    /// The toolbar button hints, combined with their shortcut by ShortcutHint.
    DevelopLayersGroupHint => "develop-layers-group-hint" [],
    DevelopLayersDuplicateHint => "develop-layers-duplicate-hint" [],
    DevelopLayersDeleteHint => "develop-layers-delete-hint" [],
    DevelopLayersSelectFirstHint => "develop-layers-select-first-hint" [],
    DevelopLayersNodesToggle => "develop-layers-nodes-toggle" [],
    DevelopLayersNodesToggleHint => "develop-layers-nodes-toggle-hint" [],
    /// Also the hover text of the background node in the node view.
    DevelopLayersBackgroundHint => "develop-layers-background-hint" [],
    /// Also the plain hover text of the eye button in the node view.
    DevelopLayersShowHide => "develop-layers-show-hide" [],
    /// `collapsed-kind` is a stable select key ("collapsed"/"expanded").
    DevelopLayersGroupVisibilityHint => "develop-layers-group-visibility-hint" ["collapsed-kind"],
    DevelopLayersColorTagHint => "develop-layers-color-tag-hint" [],
    DevelopLayersMoveDownHint => "develop-layers-move-down-hint" [],
    DevelopLayersMoveUpHint => "develop-layers-move-up-hint" [],
    /// `modifiers` is the raw formatted command modifier of the platform.
    DevelopLayersNameHint => "develop-layers-name-hint" ["modifiers"],
    DevelopLayersOpacity => "develop-layers-opacity" [],
    DevelopLayersBlendMode => "develop-layers-blend-mode" [],
    /// `count` is the numeric number of layers in the group.
    DevelopLayersGroupCount => "develop-layers-group-count" ["count"],
    DevelopLayersAddFor => "develop-layers-add-for" [],

    // The mask section, the mask shape settings, and the brush settings.
    DevelopLayersAddAreaMenu => "develop-layers-add-area-menu" [],
    DevelopLayersAddAreaHint => "develop-layers-add-area-hint" [],
    DevelopLayersShowMask => "develop-layers-show-mask" [],
    DevelopLayersShowMaskHint => "develop-layers-show-mask-hint" [],
    DevelopLayersWholePhotoMaskNote => "develop-layers-whole-photo-mask-note" [],
    DevelopLayersEditMaskHint => "develop-layers-edit-mask-hint" [],
    DevelopLayersRemoveHint => "develop-layers-remove-hint" [],
    DevelopLayersFeather => "develop-layers-feather" [],
    DevelopLayersEdgeSmoothness => "develop-layers-edge-smoothness" [],
    DevelopLayersEdgeSmoothnessHint => "develop-layers-edge-smoothness-hint" [],
    DevelopLayersDensity => "develop-layers-density" [],
    DevelopLayersInvert => "develop-layers-invert" [],
    DevelopLayersLinearGradientNote => "develop-layers-linear-gradient-note" [],
    DevelopLayersRadialGradientNote => "develop-layers-radial-gradient-note" [],
    DevelopLayersBrushRound => "develop-layers-brush-round" [],
    DevelopLayersBrushRoundHint => "develop-layers-brush-round-hint" [],
    DevelopLayersBrushEdgeAware => "develop-layers-brush-edge-aware" [],
    DevelopLayersBrushEdgeAwareHint => "develop-layers-brush-edge-aware-hint" [],
    DevelopLayersBrushSimilarity => "develop-layers-brush-similarity" [],
    DevelopLayersBrushSimilarityHint => "develop-layers-brush-similarity-hint" [],
    DevelopLayersBrushEdgeStrength => "develop-layers-brush-edge-strength" [],
    DevelopLayersBrushEdgeStrengthHint => "develop-layers-brush-edge-strength-hint" [],
    DevelopLayersBrushEdgeSoftness => "develop-layers-brush-edge-softness" [],
    DevelopLayersBrushEdgeSoftnessHint => "develop-layers-brush-edge-softness-hint" [],
    DevelopLayersBrushPaint => "develop-layers-brush-paint" [],
    DevelopLayersBrushPaintHint => "develop-layers-brush-paint-hint" [],
    DevelopLayersBrushErase => "develop-layers-brush-erase" [],
    DevelopLayersBrushEraseHint => "develop-layers-brush-erase-hint" [],
    DevelopLayersBrushClear => "develop-layers-brush-clear" [],
    DevelopLayersDarkest => "develop-layers-darkest" [],
    DevelopLayersBrightest => "develop-layers-brightest" [],
    /// Also the smoothness slider of the color range in the area tools.
    DevelopLayersSmoothness => "develop-layers-smoothness" [],
    /// Also the pick label of the color range in the area tools.
    DevelopLayersPickFromPhoto => "develop-layers-pick-from-photo" [],
    DevelopLayersPickLuminanceHint => "develop-layers-pick-luminance-hint" [],
    DevelopLayersSubjectNote => "develop-layers-subject-note" [],
    /// Also the weak note of the people mask in the people tool.
    DevelopLayersSkyNote => "develop-layers-sky-note" [],
    DevelopLayersBrushSize => "develop-layers-brush-size" [],
    DevelopLayersBrushHardness => "develop-layers-brush-hardness" [],
    DevelopLayersBrushStrength => "develop-layers-brush-strength" [],
    DevelopLayersPenPressure => "develop-layers-pen-pressure" [],
    DevelopLayersBrushNote => "develop-layers-brush-note" [],

    // The area tools: the color range and the canvas note of the active tool.
    DevelopAreasRemoveColorHint => "develop-areas-remove-color-hint" [],
    DevelopAreasPickColorHint => "develop-areas-pick-color-hint" [],
    DevelopAreasTolerance => "develop-areas-tolerance" [],
    /// `note` is a stable select key of the canvas note (camera-jpeg, before,
    /// guides, repair, brush-dodge, brush-burn, brush, linear, radial,
    /// luminance, range-color, hue, subject, mixer-color, grey, color-chart).
    DevelopCanvasNote => "develop-canvas-note" ["note"],
    DevelopCanvasNoteEdgeBrush => "develop-canvas-note-edge-brush" [],
    DevelopCanvasNoteColorBrush => "develop-canvas-note-color-brush" [],

    // The people tool and the retouch menu. The part and retouch names that
    // are stored as layer names stay raw through parts_name and Step::name;
    // these selects are the display mapping with stable keys.
    /// `part` is a stable select key of a person part.
    DevelopPersonPartName => "develop-person-part-name" ["part"],
    /// `part` is a stable select key of a person part.
    DevelopPersonPartHint => "develop-person-part-hint" ["part"],
    DevelopPersonPartUnderEyes => "develop-person-part-under-eyes" [],
    DevelopPersonPartUnderEyesHint => "develop-person-part-under-eyes-hint" [],
    DevelopPersonPartFaceHighlights => "develop-person-part-face-highlights" [],
    DevelopPersonPartFaceHighlightsHint => "develop-person-part-face-highlights-hint" [],
    DevelopPersonPartFaceShadows => "develop-person-part-face-shadows" [],
    DevelopPersonPartFaceShadowsHint => "develop-person-part-face-shadows-hint" [],
    /// Also the "People" menu button of the layers panel.
    DevelopPeopleName => "develop-people-name" [],
    DevelopPeopleRetouchLabel => "develop-people-retouch-label" [],
    DevelopPeopleRemoveBlemishes => "develop-people-remove-blemishes" [],
    DevelopPeopleRemoveBlemishesHint => "develop-people-remove-blemishes-hint" [],
    DevelopPeopleRemoveRedEyes => "develop-people-remove-red-eyes" [],
    DevelopPeopleRemoveRedEyesHint => "develop-people-remove-red-eyes-hint" [],
    DevelopPeopleRemoveStrayHairs => "develop-people-remove-stray-hairs" [],
    DevelopPeopleRemoveStrayHairsHint => "develop-people-remove-stray-hairs-hint" [],
    /// `retouch` is a stable select key ("smooth-skin"/"brighten-eyes"/"whiten-teeth").
    DevelopRetouchName => "develop-retouch-name" ["retouch"],
    /// `retouch` is a stable select key, shared with DevelopRetouchName.
    DevelopRetouchHint => "develop-retouch-hint" ["retouch"],
    DevelopRetouchDarkCircles => "develop-retouch-dark-circles" [],
    DevelopRetouchDarkCirclesHint => "develop-retouch-dark-circles-hint" [],
    DevelopRetouchContour => "develop-retouch-contour" [],
    DevelopRetouchContourHint => "develop-retouch-contour-hint" [],
    DevelopPeopleChoose => "develop-people-choose" [],
    DevelopPeopleChooseHint => "develop-people-choose-hint" [],
    DevelopPeopleEveryone => "develop-people-everyone" [],
    DevelopPeopleEveryoneHint => "develop-people-everyone-hint" [],
    DevelopPeoplePersonHint => "develop-people-person-hint" [],
    /// `number` is the numeric 1-based index of the portrait.
    DevelopPeoplePersonNumber => "develop-people-person-number" ["number"],

    // The node view. The window title is display-only; the window keeps the
    // stable identity salt "Nodes" in node_view.rs.
    DevelopNodesTitle => "develop-nodes-title" [],
    DevelopNodesPhoto => "develop-nodes-photo" [],
    DevelopNodesLook => "develop-nodes-look" [],
    DevelopNodesResult => "develop-nodes-result" [],
    DevelopNodesMask => "develop-nodes-mask" [],
    DevelopNodesDragLayerHint => "develop-nodes-drag-layer-hint" [],
    DevelopNodesDragMaskHint => "develop-nodes-drag-mask-hint" [],
    /// The node summary wrappers take each part as a complete message or raw
    /// value in a named argument, so translations reorder the parts instead
    /// of assembling fragments; a single part needs no wrapper.
    DevelopNodesSummaryTwo => "develop-nodes-summary-two" ["first", "second"],
    DevelopNodesSummaryThree => "develop-nodes-summary-three" ["first", "second", "third"],
    /// `count` is the numeric number of layers in the group.
    DevelopNodesLayerCount => "develop-nodes-layer-count" ["count"],
    DevelopNodesMaskEmpty => "develop-nodes-mask-empty" [],
    /// `shape` is the display name of the first mask component, formatted as
    /// a complete message; `count` is the numeric number of the other ones.
    DevelopNodesMaskSummary => "develop-nodes-mask-summary" ["shape", "count"],

    // Shared selects of the layers and mask UI. The English branches are
    // byte-identical to the previous Debug and literal texts.
    /// `mode` is a stable select key of a blend mode.
    DevelopBlendModeName => "develop-blend-mode-name" ["mode"],
    /// `combine` is a stable select key of a mask combine mode.
    DevelopMaskCombineName => "develop-mask-combine-name" ["combine"],
    /// `shape` is a stable select key of a mask shape or area tool; `parts`
    /// is the display name of the people parts, formatted as a complete
    /// message and used only by the `people` branch.
    DevelopMaskShapeName => "develop-mask-shape-name" ["shape", "parts"],
    DevelopMaskShapeEdgeBrush => "develop-mask-shape-edge-brush" [],
    DevelopMaskShapeColorBrush => "develop-mask-shape-color-brush" [],

    // Statuses of the layers, areas, people, and nodes. Counts are numeric
    // arguments with plurals or stable select keys; names are raw values.
    /// `count` is the numeric number of deleted layers.
    DevelopStatusLayersDeleted => "develop-status-layers-deleted" ["count"],
    /// `count` is the numeric number of duplicated layers.
    DevelopStatusLayersDuplicated => "develop-status-layers-duplicated" ["count"],
    /// `count` is the numeric number of grouped layers.
    DevelopStatusLayersGrouped => "develop-status-layers-grouped" ["count"],
    DevelopStatusGroupDissolved => "develop-status-group-dissolved" [],
    /// `name` is the raw name of the added layer.
    DevelopStatusLayerAdded => "develop-status-layer-added" ["name"],
    DevelopStatusLookingForSubject => "develop-status-looking-for-subject" [],
    DevelopStatusSubjectSelected => "develop-status-subject-selected" [],
    DevelopStatusLookingForSky => "develop-status-looking-for-sky" [],
    DevelopStatusSkySelected => "develop-status-sky-selected" [],
    /// Also the label while the people mask searches in the people tool.
    DevelopStatusLookingForPeople => "develop-status-looking-for-people" [],
    /// `found-kind` is a stable select key ("none"/"one"/"many"); `count` is
    /// the numeric number of faces and is used only by the `many` branch.
    DevelopStatusFacesFound => "develop-status-faces-found" ["found-kind", "count"],
    DevelopStatusNoFaceFound => "develop-status-no-face-found" [],
    /// `name` is the raw stored name of the selected parts.
    DevelopStatusPartsSelected => "develop-status-parts-selected" ["name"],
    /// `moved-kind` is a stable select key ("exchanged"/"moved").
    DevelopStatusMaskMoved => "develop-status-mask-moved" ["moved-kind"],

    // Errors of the layers, areas, people, and nodes. Structured service and
    // task errors map at the app boundary; unmapped diagnostics stay raw
    // technical details after the colon, byte-identical to the old contexts.
    DevelopErrorLayersDelete => "develop-error-layers-delete" [TECHNICAL_DETAILS],
    DevelopErrorLayersDuplicate => "develop-error-layers-duplicate" [TECHNICAL_DETAILS],
    DevelopErrorLayersToggle => "develop-error-layers-toggle" [TECHNICAL_DETAILS],
    DevelopErrorLayersGroup => "develop-error-layers-group" [TECHNICAL_DETAILS],
    DevelopErrorLayersUngroup => "develop-error-layers-ungroup" [TECHNICAL_DETAILS],
    /// Shared by the layers panel and the node view.
    DevelopErrorLayerToggle => "develop-error-layer-toggle" [TECHNICAL_DETAILS],
    /// Shared by the layers panel and the node view.
    DevelopErrorLayerMove => "develop-error-layer-move" [TECHNICAL_DETAILS],
    DevelopErrorLayerColorTag => "develop-error-layer-color-tag" [TECHNICAL_DETAILS],
    DevelopErrorLayerThumbnail => "develop-error-layer-thumbnail" [TECHNICAL_DETAILS],
    DevelopErrorLayerRename => "develop-error-layer-rename" [TECHNICAL_DETAILS],
    DevelopErrorLayerOpacity => "develop-error-layer-opacity" [TECHNICAL_DETAILS],
    DevelopErrorLayerBlendMode => "develop-error-layer-blend-mode" [TECHNICAL_DETAILS],
    DevelopErrorLayerAdjustments => "develop-error-layer-adjustments" [TECHNICAL_DETAILS],
    DevelopErrorMaskCombine => "develop-error-mask-combine" [TECHNICAL_DETAILS],
    DevelopErrorMaskRemove => "develop-error-mask-remove" [TECHNICAL_DETAILS],
    DevelopErrorMaskFeather => "develop-error-mask-feather" [TECHNICAL_DETAILS],
    DevelopErrorMaskEdgeSmoothness => "develop-error-mask-edge-smoothness" [TECHNICAL_DETAILS],
    DevelopErrorMaskDensity => "develop-error-mask-density" [TECHNICAL_DETAILS],
    DevelopErrorMaskInvert => "develop-error-mask-invert" [TECHNICAL_DETAILS],
    /// Shared by the layers panel, the area tools, and the people tool.
    DevelopErrorMaskChange => "develop-error-mask-change" [TECHNICAL_DETAILS],
    DevelopErrorMaskClearStrokes => "develop-error-mask-clear-strokes" [TECHNICAL_DETAILS],
    DevelopErrorMaskAdd => "develop-error-mask-add" [TECHNICAL_DETAILS],
    DevelopErrorLayerAdd => "develop-error-layer-add" [TECHNICAL_DETAILS],
    DevelopErrorRangeColorPick => "develop-error-range-color-pick" [TECHNICAL_DETAILS],
    /// Shared by the area tools and the people tool.
    DevelopErrorNothingSelected => "develop-error-nothing-selected" [TECHNICAL_DETAILS],
    DevelopErrorNothingChanged => "develop-error-nothing-changed" [TECHNICAL_DETAILS],
    DevelopErrorMaskMove => "develop-error-mask-move" [TECHNICAL_DETAILS],

    // The crop tool. Fixed ratio names stay raw numeric readouts in Rust;
    // only the worded ones come from the catalog.
    DevelopCropRatioLabel => "develop-crop-ratio-label" [],
    DevelopCropRatioFree => "develop-crop-ratio-free" [],
    DevelopCropRatioFreeHint => "develop-crop-ratio-free-hint" [],
    DevelopCropRatioOriginal => "develop-crop-ratio-original" [],
    DevelopCropSwap => "develop-crop-swap" [],
    DevelopCropSwapHint => "develop-crop-swap-hint" [],
    DevelopCropStraighten => "develop-crop-straighten" [],
    DevelopCropPerspectiveVertical => "develop-crop-perspective-vertical" [],
    DevelopCropPerspectiveHorizontal => "develop-crop-perspective-horizontal" [],
    DevelopCropTurnLeft => "develop-crop-turn-left" [],
    DevelopCropTurnLeftHint => "develop-crop-turn-left-hint" [],
    DevelopCropTurnRight => "develop-crop-turn-right" [],
    DevelopCropTurnRightHint => "develop-crop-turn-right-hint" [],
    DevelopCropFlip => "develop-crop-flip" [],
    DevelopCropFlipHint => "develop-crop-flip-hint" [],
    DevelopCropReset => "develop-crop-reset" [],
    DevelopCropResetHint => "develop-crop-reset-hint" [],
    /// Shared by the crop and the repair tool.
    DevelopDone => "develop-done" [],
    DevelopCropDoneHint => "develop-crop-done-hint" [],
    DevelopCropStraightenByLines => "develop-crop-straighten-by-lines" [],
    /// `upright` is a stable select key ("level"/"vertical"/"full").
    DevelopCropUprightName => "develop-crop-upright-name" ["upright"],
    /// `upright` is a stable select key, shared with DevelopCropUprightName.
    DevelopCropUprightHint => "develop-crop-upright-hint" ["upright"],
    DevelopCropDrawLines => "develop-crop-draw-lines" [],
    DevelopCropDrawLinesHint => "develop-crop-draw-lines-hint" [],
    DevelopCropRemoveLines => "develop-crop-remove-lines" [],
    DevelopCropRemoveLinesHint => "develop-crop-remove-lines-hint" [],
    DevelopStatusCropLineTooStrong => "develop-status-crop-line-too-strong" [],
    DevelopStatusLookingForLines => "develop-status-looking-for-lines" [],
    DevelopStatusPhotoStraightened => "develop-status-photo-straightened" [],

    // The repair tool. The kind selects use stable keys ("heal"/"clone"/"red-eye").
    DevelopErrorRepairsPlace => "develop-error-repairs-place" [TECHNICAL_DETAILS],
    DevelopErrorRepairMove => "develop-error-repair-move" [TECHNICAL_DETAILS],
    DevelopErrorRepairSourceMove => "develop-error-repair-source-move" [TECHNICAL_DETAILS],
    DevelopErrorNothingRepaired => "develop-error-nothing-repaired" [TECHNICAL_DETAILS],
    DevelopErrorRepairDelete => "develop-error-repair-delete" [TECHNICAL_DETAILS],
    DevelopStatusRepairDeleted => "develop-status-repair-deleted" [],
    DevelopErrorRepairChange => "develop-error-repair-change" [TECHNICAL_DETAILS],
    /// `number` is the raw 1-based index of the selected repair, `count` the raw total.
    DevelopRepairSelected => "develop-repair-selected" ["number", "count"],
    DevelopRepairNew => "develop-repair-new" [],
    /// `kind` is a stable select key of a repair kind.
    DevelopRepairKindName => "develop-repair-kind-name" ["kind"],
    /// `kind` is a stable select key, shared with DevelopRepairKindName.
    DevelopRepairKindHint => "develop-repair-kind-hint" ["kind"],
    DevelopRepairSize => "develop-repair-size" [],
    DevelopRepairSoftness => "develop-repair-softness" [],
    DevelopRepairOtherSource => "develop-repair-other-source" [],
    DevelopRepairOtherSourceHint => "develop-repair-other-source-hint" [],
    /// Combined with its shortcut by ShortcutHint, like the toolbar hints.
    DevelopRepairDeleteHint => "develop-repair-delete-hint" [],
    DevelopRepairDeleteAll => "develop-repair-delete-all" [],
    DevelopErrorRepairsDelete => "develop-error-repairs-delete" [TECHNICAL_DETAILS],
    /// `count` is the raw number of deleted repairs.
    DevelopStatusRepairsDeleted => "develop-status-repairs-deleted" ["count"],
    DevelopRepairNote => "develop-repair-note" [],

    // The repair search. Result statuses are complete messages with raw numeric
    // arguments, so a cached status renders again in another catalog.
    DevelopRepairSearchDust => "develop-repair-search-dust" [],
    /// Shared by the dust and the blemish sensitivity sliders.
    DevelopRepairSearchSensitivity => "develop-repair-search-sensitivity" [],
    DevelopRepairSearchDustHint => "develop-repair-search-dust-hint" [],
    DevelopRepairSearchFindDust => "develop-repair-search-find-dust" [],
    DevelopRepairSearchSkin => "develop-repair-search-skin" [],
    DevelopRepairSearchBlemishesHint => "develop-repair-search-blemishes-hint" [],
    DevelopRepairSearchFindBlemishes => "develop-repair-search-find-blemishes" [],
    DevelopRepairSearchEyes => "develop-repair-search-eyes" [],
    DevelopRepairSearchRedEyesHint => "develop-repair-search-red-eyes-hint" [],
    DevelopRepairSearchFindRedEyes => "develop-repair-search-find-red-eyes" [],
    DevelopRepairSearchHair => "develop-repair-search-hair" [],
    DevelopRepairSearchStrayHairsHint => "develop-repair-search-stray-hairs-hint" [],
    DevelopRepairSearchFindStrayHairs => "develop-repair-search-find-stray-hairs" [],
    DevelopRepairSearchAll => "develop-repair-search-all" [],
    DevelopRepairSearchCopy => "develop-repair-search-copy" [],
    DevelopRepairSearchCopyHint => "develop-repair-search-copy-hint" [],
    DevelopRepairSearchPaste => "develop-repair-search-paste" [],
    DevelopRepairSearchPasteHint => "develop-repair-search-paste-hint" [],
    DevelopStatusLookingForDust => "develop-status-looking-for-dust" [],
    DevelopStatusLookingForBlemishes => "develop-status-looking-for-blemishes" [],
    DevelopStatusLookingForRedEyes => "develop-status-looking-for-red-eyes" [],
    DevelopStatusLookingForStrayHairs => "develop-status-looking-for-stray-hairs" [],
    DevelopStatusPastingRepairs => "develop-status-pasting-repairs" [],
    DevelopStatusNoRepairsToCopy => "develop-status-no-repairs-to-copy" [],
    /// `count` is the raw number of copied repairs.
    DevelopStatusRepairsCopied => "develop-status-repairs-copied" ["count"],
    DevelopErrorRepairsFind => "develop-error-repairs-find" [TECHNICAL_DETAILS],
    DevelopStatusNoRedEyesFound => "develop-status-no-red-eyes-found" [],
    /// `outside` is the raw number of found repairs without a source.
    DevelopStatusNoRedEyesFoundWithOutside => "develop-status-no-red-eyes-found-with-outside" ["outside"],
    DevelopStatusNothingNewToRepair => "develop-status-nothing-new-to-repair" [],
    /// `outside` is the raw number of found repairs without a source.
    DevelopStatusNothingNewToRepairWithOutside => "develop-status-nothing-new-to-repair-with-outside" ["outside"],
    /// `count` is the raw number of added repairs.
    DevelopStatusRepairsAdded => "develop-status-repairs-added" ["count"],
    /// `count` is the raw number of added repairs, `outside` of those without a source.
    DevelopStatusRepairsAddedWithOutside => "develop-status-repairs-added-with-outside" ["count", "outside"],
    /// `count` is the raw number of photos to repair.
    DevelopStatusRepairingPhotos => "develop-status-repairing-photos" ["count"],
    /// Shared by pasting into the open photo and into library photos.
    DevelopErrorRepairsPaste => "develop-error-repairs-paste" [TECHNICAL_DETAILS],
    /// `changed` is the raw number of changed photos.
    DevelopStatusRepairsPasted => "develop-status-repairs-pasted" ["changed"],
    /// `changed` is the raw number of changed photos, `outside` of repairs without a source.
    DevelopStatusRepairsPastedWithOutside => "develop-status-repairs-pasted-with-outside" ["changed", "outside"],
    /// `changed` is the raw number of changed photos, `failed` of failed photos.
    DevelopStatusRepairsPastedWithFailed => "develop-status-repairs-pasted-with-failed" ["changed", "failed"],
    /// All three counts are raw numbers of photos or repairs.
    DevelopStatusRepairsPastedWithOutsideAndFailed => "develop-status-repairs-pasted-with-outside-and-failed" ["changed", "outside", "failed"],

    // The canvas and its zoom. { $kind } is a stable select key
    // ("fit"/"scale"); { $percent } is the raw numeric readout, formatted in
    // Rust so it stays byte-identical.
    DevelopCanvasZoom => "develop-canvas-zoom" ["kind", "percent"],
    DevelopCanvasZoomInHint => "develop-canvas-zoom-in-hint" [],
    DevelopCanvasFitHint => "develop-canvas-fit-hint" [],
    DevelopCanvasZoomOutHint => "develop-canvas-zoom-out-hint" [],
    DevelopCanvasChooseInLibrary => "develop-canvas-choose-in-library" [],

    // The focus mode. The photo name is a raw stored filename; the zoom is a
    // complete message formatted as a named argument for immediate display.
    /// { $name } is the raw filename of the shown photo.
    DevelopFocusOpening => "develop-focus-opening" ["name"],
    /// { $name } is the raw filename, { $zoom } the complete zoom message.
    DevelopFocusZoom => "develop-focus-zoom" ["name", "zoom"],
    DevelopFocusBefore => "develop-focus-before" [],
    DevelopFocusBeforeHint => "develop-focus-before-hint" [],
    DevelopFocusCompareHint => "develop-focus-compare-hint" [],
    /// Combined with its shortcut by ShortcutHint, like the toolbar hints.
    DevelopFocusShowPanels => "develop-focus-show-panels" [],
    /// { $hint } is the complete shortcut hint, formatted as a named argument.
    DevelopFocusExit => "develop-focus-exit" [],
    DevelopFocusExitHint => "develop-focus-exit-hint" ["hint"],

    // The focus points.
    DevelopFocusPointsName => "develop-focus-points-name" [],
    /// Combined with its shortcut by ShortcutHint.
    DevelopFocusPointsHint => "develop-focus-points-hint" [],
    DevelopFocusPointsUnavailable => "develop-focus-points-unavailable" [],

    // The camera JPEG.
    DevelopCameraJpegName => "develop-camera-jpeg-name" [],
    /// Combined with its shortcut by ShortcutHint.
    DevelopCameraJpegHint => "develop-camera-jpeg-hint" [],
    DevelopCameraJpegOpening => "develop-camera-jpeg-opening" [],
    DevelopErrorCameraJpegCannotShow => "develop-error-camera-jpeg-cannot-show" [TECHNICAL_DETAILS],
    DevelopErrorCameraJpegShow => "develop-error-camera-jpeg-show" [TECHNICAL_DETAILS],

    // The loupe. The "100%" corner label is a pure numeric readout and stays
    // raw in Rust.
    DevelopLoupeHint => "develop-loupe-hint" [],
    DevelopErrorLoupeUpdate => "develop-error-loupe-update" [TECHNICAL_DETAILS],

    // The filmstrip. All counts and dimensions are raw numbers.
    DevelopFilmstripEmpty => "develop-filmstrip-empty" [],
    /// `position` is the raw 1-based position, `count` the raw number of photos.
    DevelopFilmstripPosition => "develop-filmstrip-position" ["position", "count"],
    /// `name` is the raw filename, `variant` the raw copy number.
    DevelopFilmstripVariant => "develop-filmstrip-variant" ["name", "variant"],
    /// `cropped` is a stable select key ("cropped"/"neutral"); `width` and
    /// `height` are the raw pixel dimensions.
    DevelopFilmstripSize => "develop-filmstrip-size" ["cropped", "width", "height"],

    // The Develop tool bar. `tool` is a stable select key of the button name.
    DevelopToolName => "develop-tool-name" ["tool"],
    /// Plain help messages, combined with their shortcut by ShortcutHint.
    DevelopToolCursorHelp => "develop-tool-cursor-help" [],
    DevelopToolRepairHelp => "develop-tool-repair-help" [],
    DevelopToolGreyHelp => "develop-tool-grey-help" [],
    DevelopToolDodgeHelp => "develop-tool-dodge-help" [],
    DevelopToolCompareHint => "develop-tool-compare-hint" [],
    DevelopToolFilmstripHint => "develop-tool-filmstrip-hint" [],
    DevelopToolExportHint => "develop-tool-export-hint" [],
    DevelopToolExportName => "develop-tool-export-name" [],
    DevelopToolMaskName => "develop-tool-mask-name" [],
    DevelopToolPeopleSelectLabel => "develop-tool-people-select-label" [],
    /// Help messages with the mask suffix. `command` is the raw formatted
    /// COMMAND modifier; `shortcut` is the raw formatted key of the action.
    /// The bound and unbound variants are separate complete messages, so no
    /// prelocalized fragment is passed into another sentence.
    DevelopToolBrushHelp => "develop-tool-brush-help" ["shortcut", "command"],
    DevelopToolBrushHelpNoShortcut => "develop-tool-brush-help-no-shortcut" ["command"],
    DevelopToolLinearHelp => "develop-tool-linear-help" ["command"],
    DevelopToolRadialHelp => "develop-tool-radial-help" ["command"],
    DevelopToolBrightnessHelp => "develop-tool-brightness-help" ["command"],
    DevelopToolColorHelp => "develop-tool-color-help" ["command"],
    DevelopToolWheelHelp => "develop-tool-wheel-help" ["command"],
    DevelopToolSubjectHelp => "develop-tool-subject-help" ["command"],
    DevelopToolSkyHelp => "develop-tool-sky-help" ["command"],
    DevelopToolPeopleHelp => "develop-tool-people-help" ["command"],
    DevelopToolMaskHelp => "develop-tool-mask-help" ["shortcut"],
    DevelopToolMaskHelpNoShortcut => "develop-tool-mask-help-no-shortcut" [],

    // Print module: views, presets, printer, layout, page setup, and output.
    PrintNoPhotos => "print-no-photos" [],
    PrintPhotosNotLoaded => "print-photos-not-loaded" [],
    PrintPhotosToPrint => "print-photos-to-print" [],
    PrintPhotosMissing => "print-photos-missing" ["count"],
    /// `number` is the 1-based position of the photo in the filmstrip.
    PrintPhotoNumber => "print-photo-number" ["number"],
    PrintSaveAsPdf => "print-save-as-pdf" [],
    PrintPrint => "print-print" [],
    PrintPresetsTitle => "print-presets-title" [],
    PrintMyPresets => "print-my-presets" [],
    PrintSaveAsPreset => "print-save-as-preset" [],
    PrintSaveAsPresetHint => "print-save-as-preset-hint" [],
    /// `name` is the raw preset name, quoted in the message.
    StatusPrintPresetDeleted => "status-print-preset-deleted" ["name"],
    ErrorPrintPresetsSave => "error-print-presets-save" [TECHNICAL_DETAILS],
    StatusPrintPresetSaved => "status-print-preset-saved" ["name"],
    PrintPresetNewName => "print-preset-new-name" ["name"],
    PrintPresetNameLabel => "print-preset-name-label" [],
    PrintPresetNameTaken => "print-preset-name-taken" [],
    StatusPrintPresetRenamed => "status-print-preset-renamed" ["name"],
    PrintPrinter => "print-printer" [],
    PrintNoPrinters => "print-no-printers" [],
    PrintChoosePrinter => "print-choose-printer" [],
    /// `name` is the raw operating-system printer name.
    PrintPrinterDefault => "print-printer-default" ["name"],
    PrintCopies => "print-copies" [],
    PrintLayout => "print-layout" [],
    PrintTemplate => "print-template" [],
    /// Stable keys: single-image, contact-sheet, picture-package.
    PrintLayoutTemplate => "print-layout-template" ["template"],
    PrintRotateToFit => "print-rotate-to-fit" [],
    PrintAlignment => "print-alignment" [],
    /// Stable keys: center, top-left.
    PrintAlignmentValue => "print-alignment-value" ["alignment"],
    PrintCaption => "print-caption" [],
    /// Stable keys: none, title, caption, file-name.
    PrintCaptionValue => "print-caption-value" ["text"],
    PrintCaptionSizePrefix => "print-caption-size-prefix" [],
    PrintCaptionMissing => "print-caption-missing" ["count"],
    PrintCaptionNoRoom => "print-caption-no-room" ["count"],
    PrintCaptionUnknownCharacters => "print-caption-unknown-characters" ["count"],
    PrintRowsPrefix => "print-rows-prefix" [],
    PrintColumnsPrefix => "print-columns-prefix" [],
    PrintSpacingPrefix => "print-spacing-prefix" [],
    PrintCells => "print-cells" [],
    /// `width` and `height` are the raw cell dimensions in millimeters.
    PrintCellSize => "print-cell-size" ["width", "height"],
    PrintAddCell => "print-add-cell" [],
    PrintPage => "print-page" [],
    PrintPaper => "print-paper" [],
    PrintPaperCustom => "print-paper-custom" [],
    PrintPaperWidthPrefix => "print-paper-width-prefix" [],
    PrintPaperHeightPrefix => "print-paper-height-prefix" [],
    PrintOrientation => "print-orientation" [],
    /// Stable keys: portrait, landscape.
    PrintOrientationValue => "print-orientation-value" ["orientation"],
    PrintMargins => "print-margins" [],
    /// Stable keys: top, right, bottom, left; the variants are the raw
    /// single-letter margin prefixes with their trailing space.
    PrintMarginSide => "print-margin-side" ["side"],
    PrintOutput => "print-output" [],
    PrintDpiPrefix => "print-dpi-prefix" [],
    PrintColors => "print-colors" [],
    PrintColorsHint => "print-colors-hint" [],
    PrintProfileHint => "print-profile-hint" [],
    ErrorPrintCmykProfile => "error-print-cmyk-profile" [],
    PrintSharpening => "print-sharpening" [],
    /// Stable keys: none, print-glossy, print-matte, screen.
    PrintSharpeningValue => "print-sharpening-value" ["preset"],
    PrintSharpeningAmount => "print-sharpening-amount" [],
    PrintNothingToPreview => "print-nothing-to-preview" [],
    PrintPageOf => "print-page-of" ["current", "total"],
    PrintGuides => "print-guides" [],
    PrintChoosePrinterFirst => "print-choose-printer-first" [],
    PrintPrinterGone => "print-printer-gone" [],
    PrintFileFilterPdf => "print-file-filter-pdf" [],
    /// `name` is the raw preset name; the variant adds the changed marker.
    PrintPresetChangedLabel => "print-preset-changed-label" ["name"],
    PrintPresetUpdate => "print-preset-update" [],
    PrintPresetRenameMenu => "print-preset-rename-menu" [],
    PrintPresetChangedHint => "print-preset-changed-hint" [],
    PrintPresetApplyHint => "print-preset-apply-hint" [],

    // Export module: queue, file and color choices, size, metadata, and destination.
    ExportFormatDng => "export-format-dng" [],
    ExportFormatUnknown => "export-format-unknown" [],
    /// Stable keys: ask, rename, skip, overwrite.
    ExportOverwritePolicy => "export-overwrite-policy" ["policy"],
    ExportStatusWaitFinished => "export-status-wait-finished" [],
    ExportStatusDropped => "export-status-dropped" ["count"],
    /// `name` is the raw preset name of the project.
    ExportStatusPresetMissing => "export-status-preset-missing" ["name"],
    /// `filename` is raw; `copy-kind` is zero/nonzero with the raw `copy`
    /// variant number; `project-kind` is same/different.
    ExportStatusQueued => "export-status-queued" ["filename", "copy-kind", "copy", "count", "project-kind"],
    ExportStatusQueuedAlready => "export-status-queued-already" ["filename", "copy-kind", "copy"],
    ExportStatusLeftOver => "export-status-left-over" ["count"],
    ExportQueueHeader => "export-queue-header" ["count"],
    ExportQueueClear => "export-queue-clear" [],
    ExportQueueEmpty => "export-queue-empty" [],
    ExportQueueRemoveHint => "export-queue-remove-hint" [],
    /// `filename` is raw; `number` is the raw variant number of a virtual copy.
    ExportQueuePhotoLabelCopy => "export-queue-photo-label-copy" ["filename", "number"],
    ExportActionPublish => "export-action-publish" [],
    ExportActionExportAndPublish => "export-action-export-and-publish" [],
    ExportActionPublishHint => "export-action-publish-hint" [],
    ExportActionNotReadyHint => "export-action-not-ready-hint" [],
    ExportActionExport => "export-action-export" [],
    ExportActionExportHint => "export-action-export-hint" [],
    /// Warning before an export that does not keep the Content Credentials
    /// of queued photos. { $count } is how many photos have credentials.
    ExportCredentialsLost => "export-credentials-lost" ["count"],
    ExportCameraJpeg => "export-camera-jpeg" [],
    ExportCameraJpegPublishHint => "export-camera-jpeg-publish-hint" [],
    ExportCameraJpegHint => "export-camera-jpeg-hint" [],
    ExportCameraJpegDisabledHint => "export-camera-jpeg-disabled-hint" [],
    ExportWatermark => "export-watermark" [],
    ExportFile => "export-file" [],
    ExportFormat => "export-format" [],
    ExportQuality => "export-quality" [],
    ExportLossless => "export-lossless" [],
    ExportLosslessHint => "export-lossless-hint" [],
    ExportBitDepth => "export-bit-depth" [],
    /// Stable keys: bits-8, bits-16.
    ExportBitDepthValue => "export-bit-depth-value" ["depth"],
    ExportHdrColorSpaceHint => "export-hdr-color-space-hint" [],
    ExportHdrJpegHint => "export-hdr-jpeg-hint" [],
    ExportHdrAvifHint => "export-hdr-avif-hint" [],
    ExportHdr => "export-hdr" [],
    ExportHdrDisabledHint => "export-hdr-disabled-hint" [],
    ExportColorSpace => "export-color-space" [],
    ExportProfile => "export-profile" [],
    ExportProfileHint => "export-profile-hint" [],
    ExportIntent => "export-intent" [],
    ExportIntentHint => "export-intent-hint" [],
    ExportStatusCmykProfile => "export-status-cmyk-profile" [],
    ErrorExportProfile => "error-export-profile" [TECHNICAL_DETAILS],
    ExportSize => "export-size" [],
    ExportResize => "export-resize" [],
    ExportEnlargeHint => "export-enlarge-hint" [],
    ExportEnlargeNoSize => "export-enlarge-no-size" [],
    ExportSharpenFor => "export-sharpen-for" [],
    /// Stable keys: off, screen, print-glossy, print-matte.
    ExportSharpenPreset => "export-sharpen-preset" ["preset"],
    ExportAmount => "export-amount" [],
    ExportMetadata => "export-metadata" [],
    ExportMetadataCopyHint => "export-metadata-copy-hint" [],
    ErrorExportMetadataFields => "error-export-metadata-fields" [TECHNICAL_DETAILS],
    ExportMetadataInclude => "export-metadata-include" [],
    /// Stable keys: all, none, custom.
    ExportMetadataChoice => "export-metadata-choice" ["choice"],
    ExportMetadataCamera => "export-metadata-camera" [],
    ExportMetadataLocation => "export-metadata-location" [],
    ExportMetadataDescription => "export-metadata-description" [],
    ExportMetadataComments => "export-metadata-comments" [],
    ExportMetadataCopyright => "export-metadata-copyright" [],
    ExportMetadataKeywords => "export-metadata-keywords" [],
    ExportMetadataRating => "export-metadata-rating" [],
    ExportMetadataEdits => "export-metadata-edits" [],
    ExportMetadataEditsHint => "export-metadata-edits-hint" [],
    ExportMetadataCustomFields => "export-metadata-custom-fields" [],
    ExportMetadataNoCustomFields => "export-metadata-no-custom-fields" [],
    ExportMetadataSelectAll => "export-metadata-select-all" [],
    ExportMetadataSelectNone => "export-metadata-select-none" [],
    ExportWatermarkCopyHint => "export-watermark-copy-hint" [],
    ExportWatermarkProjectHint => "export-watermark-project-hint" [],
    ExportSaveTo => "export-save-to" [],
    /// Stable keys: folder, library-folders, originals.
    ExportDestination => "export-destination" ["destination"],
    ExportDestinationLibraryFoldersHint => "export-destination-library-folders-hint" [],
    ExportDestinationOriginalsHint => "export-destination-originals-hint" [],
    ExportIfFileExists => "export-if-file-exists" [],
    ExportFolder => "export-folder" [],
    ExportChooseFolder => "export-choose-folder" [],
    ExportNoFolderChosen => "export-no-folder-chosen" [],
    ExportOnlyForProject => "export-only-for-project" [],
    /// Stable keys: full, long-edge, width, height, percent. `pixels` and
    /// `percent` are raw numbers; unused ones are 0.
    ExportResizeLabel => "export-resize-label" ["kind", "pixels", "percent"],
    /// `megapixels` is a formatted number, such as 2.5.
    ExportResizeMegapixels => "export-resize-megapixels" ["megapixels"],
    ExportOwnSizeLongEdge => "export-own-size-long-edge" [],
    ExportOwnSizeWidth => "export-own-size-width" [],
    ExportOwnSizeHeight => "export-own-size-height" [],
    ExportOwnSizeMegapixels => "export-own-size-megapixels" [],
    ExportOwnSizePercent => "export-own-size-percent" [],
    ExportResizeDragHintEnlarged => "export-resize-drag-hint-enlarged" [],
    ExportResizeDragHintNotEnlarged => "export-resize-drag-hint-not-enlarged" [],

    // Export run: photo states, progress, summaries, and errors.
    ExportStateWaiting => "export-state-waiting" [],
    ExportStateNotExported => "export-state-not-exported" [],
    ExportStateStoppedHint => "export-state-stopped-hint" [],
    ExportStateExporting => "export-state-exporting" [],
    ExportStateExported => "export-state-exported" [],
    /// `path` is the raw path of the existing file.
    ExportStateSkippedHint => "export-state-skipped-hint" ["path"],
    ExportStateSkipped => "export-state-skipped" [],
    ExportStateFailed => "export-state-failed" [],
    /// `path` is the raw path of the written file.
    ExportStatusExportedFile => "export-status-exported-file" ["path"],
    ExportStatusSkippedFile => "export-status-skipped-file" ["path"],
    /// `start` is stopped/finished; the `*-kind` arguments are zero/nonzero
    /// and gate their raw count argument.
    ExportStatusSummary => "export-status-summary" ["start", "written", "skipped-kind", "skipped", "failed-kind", "failed", "remaining-kind", "remaining"],
    /// The same summary, repeated with how many exported photos had Content
    /// Credentials that the export did not keep. Used only when that number
    /// is above zero; `credentials-kind` gates the raw `credentials` count.
    ExportStatusSummaryCredentialsLost => "export-status-summary-credentials-lost" ["start", "written", "skipped-kind", "skipped", "failed-kind", "failed", "remaining-kind", "remaining", "credentials-kind", "credentials"],
    ExportProgressPhotos => "export-progress-photos" ["done", "total"],
    /// `percent` is the raw formatted enlargement percentage.
    ExportProgressEnlarging => "export-progress-enlarging" ["done", "total", "percent"],
    ErrorExportFailed => "error-export-failed" [TECHNICAL_DETAILS],
    /// `path` is the raw path of the missing folder.
    ErrorExportFolderMissing => "error-export-folder-missing" ["path"],
    ExportStatusExporting => "export-status-exporting" ["count"],
    ExportStopping => "export-stopping" [],
    ExportStop => "export-stop" [],
    ExportShow => "export-show" [],
    ExportContinue => "export-continue" [],
    ExportContinueHint => "export-continue-hint" [],
    ExportLeftToExport => "export-left-to-export" ["count"],
    ErrorExportQueueSave => "error-export-queue-save" [TECHNICAL_DETAILS],
    ExportStoppingAfterCurrent => "export-stopping-after-current" [],
    ExportCancelHint => "export-cancel-hint" [],
    ExportRetryFailed => "export-retry-failed" ["count"],
    ExportRetryRemaining => "export-retry-remaining" ["count"],
    ExportRetryHint => "export-retry-hint" [],

    // Export presets: list, dialog, and summary hover lines.
    /// Stable keys: original, instagram, web, web-webp, print, print-jpeg,
    /// email, dng-archive. Raw persisted preset names are separate values.
    ExportBuiltinPresetName => "export-builtin-preset-name" ["preset"],
    /// The same stable built-in preset keys as ExportBuiltinPresetName.
    ExportBuiltinPresetDescription => "export-builtin-preset-description" ["preset"],
    ExportPresetSummaryCameraJpeg => "export-preset-summary-camera-jpeg" [],
    ExportPresetSummaryEnlarges => "export-preset-summary-enlarges" [],
    /// `text` is the raw watermark text.
    ExportPresetSummaryWatermark => "export-preset-summary-watermark" ["text"],
    /// Stable keys: folder, library-folders, originals.
    ExportPresetSummaryDestination => "export-preset-summary-destination" ["destination"],
    /// `folder` is the raw folder path.
    ExportPresetSummaryFolder => "export-preset-summary-folder" ["folder"],
    ExportPresetsTitle => "export-presets-title" [],
    ExportMyPresets => "export-my-presets" [],
    ExportNoPresets => "export-no-presets" [],
    ExportSaveAsPreset => "export-save-as-preset" [],
    ExportSaveAsPresetHint => "export-save-as-preset-hint" [],
    StatusExportPresetDeleted => "status-export-preset-deleted" ["name"],
    ErrorExportPresetsSave => "error-export-presets-save" [TECHNICAL_DETAILS],
    StatusExportPresetSaved => "status-export-preset-saved" ["name"],
    ExportPresetNewName => "export-preset-new-name" ["name"],
    ExportPresetNameLabel => "export-preset-name-label" [],
    /// Stable keys: folder, library-folders, originals; `folder` is raw.
    ExportPresetDestinationHover => "export-preset-destination-hover" ["destination", "folder"],
    ExportPresetIncludeDestination => "export-preset-include-destination" [],
    ExportPresetNameTaken => "export-preset-name-taken" [],
    StatusExportPresetRenamed => "status-export-preset-renamed" ["name"],
    ErrorExportPresetRename => "error-export-preset-rename" [TECHNICAL_DETAILS],
    ExportPresetUpdate => "export-preset-update" [],
    ExportPresetRenameMenu => "export-preset-rename-menu" [],
    ExportPresetChangedLabel => "export-preset-changed-label" ["name"],
    ExportPresetChangedHint => "export-preset-changed-hint" [],

    // Galleries: terms, publish dialog, and picture settings.
    /// Stable keys: week, month, three-months, year, date.
    GalleryLinkEnd => "gallery-link-end" ["end"],
    GalleryVisitorsMay => "gallery-visitors-may" [],
    /// Stable keys: view, comment, comment-and-rate.
    GalleryRights => "gallery-rights" ["rights"],
    GalleryRightsViewHint => "gallery-rights-view-hint" [],
    GalleryRightsCommentHint => "gallery-rights-comment-hint" [],
    GalleryRightsCommentAndRateHint => "gallery-rights-comment-and-rate-hint" [],
    GalleryBringBack => "gallery-bring-back" [],
    GalleryBringBackComments => "gallery-bring-back-comments" [],
    GalleryBringBackCommentsDisabled => "gallery-bring-back-comments-disabled" [],
    GalleryBringBackRatings => "gallery-bring-back-ratings" [],
    GalleryBringBackRatingsDisabled => "gallery-bring-back-ratings-disabled" [],
    GalleryLinkEnds => "gallery-link-ends" [],
    GalleryDateHint => "gallery-date-hint" [],
    GalleryDateInvalid => "gallery-date-invalid" [],
    GalleryPublishHeading => "gallery-publish-heading" ["count"],
    /// `text` is the raw watermark text, quoted in the message.
    GalleryWatermarkValue => "gallery-watermark-value" ["text"],
    GalleryWatermarkNone => "gallery-watermark-none" [],
    GalleryPublish => "gallery-publish" [],
    GalleryPublishDisabledHint => "gallery-publish-disabled-hint" [],
    GallerySection => "gallery-section" [],
    GalleryNewGallery => "gallery-new-gallery" [],
    GalleryName => "gallery-name" [],
    GalleryNameHint => "gallery-name-hint" [],
    GallerySendWith => "gallery-send-with" [],
    GallerySendWithHint => "gallery-send-with-hint" [],
    GalleryMetadataTitle => "gallery-metadata-title" [],
    GalleryMetadataCaption => "gallery-metadata-caption" [],
    GalleryMetadataCaptureTime => "gallery-metadata-capture-time" [],
    GalleryMetadataCamera => "gallery-metadata-camera" [],
    GalleryMetadataCopyright => "gallery-metadata-copyright" [],
    GalleryMetadataCopyrightHint => "gallery-metadata-copyright-hint" [],
    GalleryMetadataLocation => "gallery-metadata-location" [],
    GalleryMetadataLocationHint => "gallery-metadata-location-hint" [],
    /// `rights` is a stable key (view/comment/comment-and-rate); `end` is the
    /// raw formatted end date.
    GalleryExistingTerms => "gallery-existing-terms" ["rights", "end"],
    GalleryExistingLocationShown => "gallery-existing-location-shown" [],
    GalleryExistingLocationNotShown => "gallery-existing-location-not-shown" [],
    GalleryExistingPhotosHint => "gallery-existing-photos-hint" [],
    GalleryEstimateNow => "gallery-estimate-now" [],
    GalleryEstimateMinutes => "gallery-estimate-minutes" ["minutes"],
    GalleryExportTo => "gallery-export-to" [],
    /// Stable keys: files, gallery, both.
    GalleryExportToChoice => "gallery-export-to-choice" ["choice"],
    GalleryShowGalleries => "gallery-show-galleries" [],
    GalleryPictures => "gallery-pictures" [],
    GalleryColorsHint => "gallery-colors-hint" [],
    GalleryStatusWatermarkLocation => "gallery-status-watermark-location" [],
    ErrorGalleryEditsSave => "error-gallery-edits-save" [TECHNICAL_DETAILS],
    GalleryStatusConnectHub => "gallery-status-connect-hub" [],
    ErrorGalleryPublish => "error-gallery-publish" [TECHNICAL_DETAILS],
    /// `count` is the number of photos; `name` is the raw gallery name.
    StatusGalleryAdded => "status-gallery-added" ["count", "name"],

    // Gallery window: state text, rows, questions, and shares.
    GalleryStatePublishing => "gallery-state-publishing" ["count"],
    GalleryStateNotFinished => "gallery-state-not-finished" [],
    GalleryStateEnded => "gallery-state-ended" [],
    /// `end` is the raw formatted end date.
    GalleryStateLinkEndedOn => "gallery-state-link-ended-on" ["end"],
    GalleryStateLinkWorksUntil => "gallery-state-link-works-until" ["end"],
    /// `photos` and `feedback` are raw counts; `rights` is a stable key;
    /// `feedback-kind` is zero/nonzero.
    GalleryRowSummary => "gallery-row-summary" ["photos", "rights", "feedback-kind", "feedback"],
    GalleryCopyLink => "gallery-copy-link" [],
    GalleryOpen => "gallery-open" [],
    GalleryStopPublishing => "gallery-stop-publishing" [],
    GalleryContinue => "gallery-continue" [],
    GalleryChangeTerms => "gallery-change-terms" [],
    GalleryChangeTermsHint => "gallery-change-terms-hint" [],
    GalleryChangeTermsDisabledHint => "gallery-change-terms-disabled-hint" [],
    GalleryEndLink => "gallery-end-link" [],
    GalleryGiveUp => "gallery-give-up" [],
    GalleryHidePhotos => "gallery-hide-photos" [],
    GalleryPhotos => "gallery-photos" [],
    GalleryRetryFailed => "gallery-retry-failed" ["count"],
    GalleryRetryHint => "gallery-retry-hint" [],
    GalleryTakeOut => "gallery-take-out" [],
    GalleryTakeOutDisabledHint => "gallery-take-out-disabled-hint" [],
    GalleryStatusEnded => "gallery-status-ended" [],
    ErrorGalleryStoreChange => "error-gallery-store-change" [TECHNICAL_DETAILS],
    GalleryWindowTitle => "gallery-window-title" [],
    GalleryNoGalleries => "gallery-no-galleries" [],
    GalleryNoGalleriesHint => "gallery-no-galleries-hint" [],
    /// `server` is the raw Hub address.
    GalleryOnServer => "gallery-on-server" ["server"],
    GalleryOtherComputers => "gallery-other-computers" [],
    GalleryOtherComputersHint => "gallery-other-computers-hint" [],
    /// `created` and `ends` are raw formatted dates.
    GalleryShareDates => "gallery-share-dates" ["created", "ends"],
    /// `name` is the raw gallery name, quoted in the message.
    GalleryQuestionEndTitle => "gallery-question-end-title" ["name"],
    GalleryQuestionEndBody => "gallery-question-end-body" [],
    GalleryQuestionEndAccept => "gallery-question-end-accept" [],
    GalleryQuestionEndShareTitle => "gallery-question-end-share-title" [],
    GalleryQuestionEndShareBody => "gallery-question-end-share-body" [],
    GalleryQuestionEndShareAccept => "gallery-question-end-share-accept" [],
    GalleryQuestionTakeOutTitle => "gallery-question-take-out-title" [],
    GalleryQuestionTakeOutBody => "gallery-question-take-out-body" [],
    GalleryQuestionTakeOutAccept => "gallery-question-take-out-accept" [],
    GalleryChangeTitle => "gallery-change-title" [],

    // Publishing: notices, progress, and errors.
    /// `name` is the raw gallery name, quoted in the message.
    PublishingNoticePublished => "publishing-notice-published" ["name"],
    PublishingNoticeNotFinished => "publishing-notice-not-finished" ["name"],
    ErrorGalleriesRead => "error-galleries-read" [TECHNICAL_DETAILS],
    ErrorGalleryRead => "error-gallery-read" [TECHNICAL_DETAILS],
    ErrorPublishingFailed => "error-publishing-failed" [TECHNICAL_DETAILS],
    ErrorPublishingStop => "error-publishing-stop" [TECHNICAL_DETAILS],
    ErrorPublishingPauseBackup => "error-publishing-pause-backup" [TECHNICAL_DETAILS],
    PublishingStopHint => "publishing-stop-hint" [],
    PublishingProgress => "publishing-progress" ["done", "total"],
    /// `seconds` is the raw remaining seconds.
    PublishingContinuesIn => "publishing-continues-in" ["seconds"],
    PublishingPublishing => "publishing-publishing" [],
    PublishingHideMessage => "publishing-hide-message" [],

    // Shared shell controls and Settings child pages in this increment.
    ActionReset => "action-reset" [],
    ActionExport => "action-export" [],
    ActionImport => "action-import" [],
    /// `name` is the freshly rendered section title, not a cached fragment.
    SectionResetHint => "section-reset-hint" ["name"],
    SettingsNameLabel => "settings-name-label" [],

    // Appearance and theme settings. Theme names, paths, and file values are raw.
    ThemeTitle => "theme-title" [],
    ThemeSaveAs => "theme-save-as" [],
    ThemeSaveAsHint => "theme-save-as-hint" [],
    /// `name` is the raw built-in or user theme name.
    ThemeResetHint => "theme-reset-hint" ["name"],
    ThemeUpdate => "theme-update" [],
    /// `name` is the raw built-in or user theme name.
    ThemeUpdateHint => "theme-update-hint" ["name"],
    ThemeRename => "theme-rename" [],
    ThemeDeleteHint => "theme-delete-hint" [],
    ThemeExportHint => "theme-export-hint" [],
    ThemeImportHint => "theme-import-hint" [],
    ThemeNameHint => "theme-name-hint" [],
    ThemeSaveAnyway => "theme-save-anyway" [],
    ThemeNameDisabledHint => "theme-name-disabled-hint" [],
    ThemeFaintWarning => "theme-faint-warning" [],
    /// `name` is the raw built-in or user theme name.
    StatusThemeSaved => "status-theme-saved" ["name"],
    /// `name` is the raw new theme name.
    StatusThemeRenamed => "status-theme-renamed" ["name"],
    /// `name` is the raw deleted theme name.
    StatusThemeDeleted => "status-theme-deleted" ["name"],
    ErrorThemesSave => "error-themes-save" [TECHNICAL_DETAILS],
    /// `path` is the raw export destination.
    StatusThemeExported => "status-theme-exported" ["path"],
    ErrorThemeExport => "error-theme-export" [TECHNICAL_DETAILS],
    ErrorThemeImport => "error-theme-import" [TECHNICAL_DETAILS],
    /// `name` is the raw imported theme name.
    StatusThemeImported => "status-theme-imported" ["name"],
    ThemeFileFilter => "theme-file-filter" [],
    ThemeAccentColor => "theme-accent-color" [],
    ThemeChooseColorHint => "theme-choose-color-hint" [],
    ThemeOtherColor => "theme-other-color" [],
    ThemeAroundPhoto => "theme-around-photo" [],
    ThemeAroundPhotoHint => "theme-around-photo-hint" [],
    ThemeSpacing => "theme-spacing" [],
    /// `density` is a stable select key, not display text.
    ThemeDensity => "theme-density" ["density"],
    ThemeTextSize => "theme-text-size" [],
    /// `size` is the raw base-10 percentage, without locale-specific grouping.
    ThemeTextSizeValue => "theme-text-size-value" ["size"],
    /// `key` is the technical platform modifier token.
    ThemeTextSizeShortcut => "theme-text-size-shortcut" ["key"],
    ThemeLegibility => "theme-legibility" [],
    /// `ratio` is pre-rounded by the app to preserve the legacy display exactly.
    ThemeContrastRatio => "theme-contrast-ratio" ["ratio"],
    ThemeContrastGood => "theme-contrast-good" [],
    ThemeContrastTooFaint => "theme-contrast-too-faint" [],
    ThemeContrastMinimum => "theme-contrast-minimum" [],
    /// `accent` is a stable service descriptor key, not display text.
    ThemeAccentName => "theme-accent-name" ["accent"],
    /// `gray` is a stable app descriptor key, not display text.
    ThemeGrayName => "theme-gray-name" ["gray"],
    /// `contrast` is a stable service descriptor key, not display text.
    ThemeContrastName => "theme-contrast-name" ["contrast"],

    // Custom metadata fields and templates. Names, namespaces, and values are raw.
    CustomFieldsDescription => "custom-fields-description" [],
    CustomFieldsLibraryUnavailable => "custom-fields-library-unavailable" [],
    CustomFieldNewNameHint => "custom-field-new-name-hint" [],
    CustomFieldDeleteHint => "custom-field-delete-hint" [],
    CustomFieldDeleteDisabledHint => "custom-field-delete-disabled-hint" [],
    CustomFieldNotUsed => "custom-field-not-used" [],
    /// `source` is the raw field namespace.
    CustomFieldNotUsedFromSource => "custom-field-not-used-from-source" ["source"],
    /// `count` is numeric and `source` is the raw field namespace.
    CustomFieldUsedFromSource => "custom-field-used-from-source" ["count", "source"],
    /// `id` is the raw stable custom-field identifier in a diagnostic.
    ErrorCustomFieldNotFound => "error-custom-field-not-found" ["id"],
    /// `id` is the raw stable custom-field identifier in a diagnostic.
    ErrorCustomFieldInUse => "error-custom-field-in-use" ["id"],
    /// `id` is the raw stable custom-template identifier in a diagnostic.
    ErrorCustomTemplateNotFound => "error-custom-template-not-found" ["id"],
    /// `name` is the raw conflicting custom-metadata name.
    ErrorCustomMetadataNameExists => "error-custom-metadata-name-exists" ["name"],
    /// Raw inner diagnostic from the structured invalid-metadata variant.
    ErrorCustomMetadataInvalid => "error-custom-metadata-invalid" [TECHNICAL_DETAILS],
    /// Compatibility for an unstructured error; the complete value is raw details.
    ErrorCustomMetadataRaw => "error-custom-metadata-raw" [TECHNICAL_DETAILS],
    CustomTemplatesDescription => "custom-templates-description" [],
    CustomTemplatesAddFieldFirst => "custom-templates-add-field-first" [],
    CustomTemplateNameHint => "custom-template-name-hint" [],
    CustomTemplateValueHint => "custom-template-value-hint" [],
    CustomTemplateSave => "custom-template-save" [],
    CustomTemplateSaveDisabledHint => "custom-template-save-disabled-hint" [],
    CustomTemplateEdit => "custom-template-edit" [],
    CustomTemplateEditHint => "custom-template-edit-hint" [],
    CustomTemplateDeleteHint => "custom-template-delete-hint" [],
    CustomTemplateNew => "custom-template-new" [],

    // Collaboration name editing. The persisted fallback attribution stays raw.
    CollaborationNameDescription => "collaboration-name-description" [],
    CollaborationNameTitle => "collaboration-name-title" [],
    CollaborationSaveName => "collaboration-save-name" [],
    CollaborationResetOsName => "collaboration-reset-os-name" [],
    CollaborationResetOsNameHint => "collaboration-reset-os-name-hint" [],
    StatusCollaborationNameOs => "status-collaboration-name-os" [],
    StatusCollaborationNameSaved => "status-collaboration-name-saved" [],
    CollaborationNameErrorEmpty => "collaboration-name-error-empty" [],
    /// `max` is the raw Unicode-scalar limit from the core validation rule.
    CollaborationNameErrorTooLong => "collaboration-name-error-too-long" ["max"],
    CollaborationNameErrorControl => "collaboration-name-error-control" [],

    // Shortcut settings. Action/category/context arguments are stable select keys.
    /// `action` is a stable ShortcutAction key, never a translated label.
    ShortcutActionName => "shortcut-action-name" ["action"],
    /// `category` is a stable ShortcutCategory key, never a translated label.
    ShortcutCategoryName => "shortcut-category-name" ["category"],
    /// `context` is a stable shortcut-context key.
    ShortcutContext => "shortcut-context" ["context"],
    ShortcutSearch => "shortcut-search" [],
    ShortcutResetAll => "shortcut-reset-all" [],
    ShortcutExportHint => "shortcut-export-hint" [],
    ShortcutSameKeyHint => "shortcut-same-key-hint" [],
    ShortcutNothingFound => "shortcut-nothing-found" [],
    ShortcutPressKey => "shortcut-press-key" [],
    ShortcutNoKey => "shortcut-no-key" [],
    ShortcutNoBinding => "shortcut-no-binding" [],
    ShortcutChooseKeyHint => "shortcut-choose-key-hint" [],
    /// `names` is rendered on demand from neutral actions by complete list messages.
    ShortcutConflictAlsoUsed => "shortcut-conflict-also-used" ["names"],
    /// `binding` is a technical key token; `names` is a freshly rendered list.
    ShortcutConflictDescription => "shortcut-conflict-description" ["binding", "names"],
    /// `names` is rendered on demand from neutral actions by complete list messages.
    ShortcutConflictTakeHint => "shortcut-conflict-take-hint" ["names"],
    /// `action` is the freshly rendered action label.
    ShortcutConflictTake => "shortcut-conflict-take" ["action"],
    ShortcutChooseAnotherKey => "shortcut-choose-another-key" [],
    /// One quoted action name; `name` is freshly rendered, not cached.
    ShortcutListOne => "shortcut-list-one" ["name"],
    /// Two quoted action names; both values are freshly rendered, not cached.
    ShortcutListTwo => "shortcut-list-two" ["first", "second"],
    /// A complete recursive list message; `rest` is rendered on demand, not cached.
    ShortcutListMany => "shortcut-list-many" ["first", "rest"],
    ShortcutFileFilter => "shortcut-file-filter" [],
    /// `path` is the raw export destination.
    StatusShortcutsExported => "status-shortcuts-exported" ["path"],
    ErrorShortcutsExport => "error-shortcuts-export" [TECHNICAL_DETAILS],
    StatusShortcutsImported => "status-shortcuts-imported" [],
    ErrorShortcutsImport => "error-shortcuts-import" [TECHNICAL_DETAILS],

    // Screen colors on the Settings Color page. Color-space names, ICC file
    // names, physical screen names, and screen IDs stay raw technical values.
    SettingsScreenColorsAutomatic => "settings-screen-colors-automatic" [],
    SettingsScreenColorsHint => "settings-screen-colors-hint" [],
    SettingsScreenColorsProfileButton => "settings-screen-colors-profile-button" [],
    SettingsScreenColorsProfileHint => "settings-screen-colors-profile-hint" [],
    SettingsScreenColorsEachScreen => "settings-screen-colors-each-screen" [],
    /// `kind` is a stable app-side key of where the screen colors come from.
    SettingsScreenColorsNote => "settings-screen-colors-note" ["kind"],

    // High dynamic range of a window. "HDR", "nits", and version numbers are
    // technical tokens; `peak` and `headroom` are raw values formatted in Rust.
    ScreensHdrButtonName => "screens-hdr-button-name" [],
    ScreensHdrShowHighlights => "screens-hdr-show-highlights" [],
    /// `kind` is a stable app-side key of why a window has no HDR.
    ScreensHdrProblem => "screens-hdr-problem" ["kind"],
    ScreensHdrPeakLabel => "screens-hdr-peak-label" [],
    ScreensHdrPeakUnknown => "screens-hdr-peak-unknown" [],
    /// `peak` is the raw base-10 brightness in nits, without locale grouping.
    ScreensHdrPeakNits => "screens-hdr-peak-nits" ["peak"],
    ScreensHdrPeakHint => "screens-hdr-peak-hint" [],
    /// `headroom` is pre-rounded by the app to preserve the legacy display exactly.
    ScreensHdrHeadroomNote => "screens-hdr-headroom-note" ["headroom"],

    // The color profile of a screen.
    ErrorScreenColorProfile => "error-screen-color-profile" [TECHNICAL_DETAILS],

    // The screen of the second window. Screen names, connectors, and sizes are
    // raw values; the app owns only their presentation.
    ScreensSecondScreenDesktop => "screens-second-screen-desktop" [],
    /// `screen` is the raw label of the chosen screen.
    ScreensSecondScreenMissing => "screens-second-screen-missing" ["screen"],
    /// `name` and `connector` are raw values of the physical screen.
    ScreensSecondScreenLabel => "screens-second-screen-label" ["name", "connector"],
    /// `screen` is the raw label; `width` and `height` are raw pixel counts.
    ScreensSecondScreenSize => "screens-second-screen-size" ["screen", "width", "height"],
    ScreensSecondScreenHint => "screens-second-screen-hint" [],
    StatusSecondScreenDisconnected => "status-second-screen-disconnected" [],

    // The second window. The button label reuses LibrarySecondWindow and the
    // empty canvas reuses DevelopNoPhotoOpen; titles keep the product name raw.
    ScreensSecondWindowButtonHint => "screens-second-window-button-hint" [],
    /// `filename` is the raw file name of the open photo.
    ScreensSecondWindowTitlePhoto => "screens-second-window-title-photo" ["filename"],
    ScreensSecondWindowTitleNoPhoto => "screens-second-window-title-no-photo" [],
    ErrorSecondWindowUpdate => "error-second-window-update" [TECHNICAL_DETAILS],
    ScreensSecondWindowFullScreenHint => "screens-second-window-full-screen-hint" [],
    ScreensSecondWindowFullScreen => "screens-second-window-full-screen" [],
    ScreensSecondWindowLeaveFullScreen => "screens-second-window-leave-full-screen" [],
    ScreensSecondWindowSource => "screens-second-window-source" [],
    ScreensSecondWindowSourceSelection => "screens-second-window-source-selection" [],
    ScreensSecondWindowSourceLatest => "screens-second-window-source-latest" [],
    ScreensSecondWindowSourceHint => "screens-second-window-source-hint" [],
    ScreensSecondWindowWaiting => "screens-second-window-waiting" [],
    /// `filename` is the raw file name of the photo.
    ScreensSecondWindowNotShown => "screens-second-window-not-shown" ["filename"],

    // Pen pressure and the Settings Pen page. PressureUse variants map through
    // their stable `key()` at the app boundary; the services crate keeps only
    // its neutral English `name()`. Device and tablet names stay raw.
    /// `use` is a stable PressureUse key.
    PenPressureUse => "pen-pressure-use" ["use"],
    PenPressureUseHint => "pen-pressure-use-hint" [],
    PenSettingsBrushTitle => "pen-settings-brush-title" [],
    PenSettingsPressureChanges => "pen-settings-pressure-changes" [],
    PenSettingsFeel => "pen-settings-feel" [],
    PenSettingsFeelSoft => "pen-settings-feel-soft" [],
    PenSettingsFeelFirm => "pen-settings-feel-firm" [],
    PenSettingsFeelHint => "pen-settings-feel-hint" [],
    PenSettingsSmallestSize => "pen-settings-smallest-size" [],
    PenSettingsSmallestSizeHint => "pen-settings-smallest-size-hint" [],
    PenSettingsSmallestSizeDisabled => "pen-settings-smallest-size-disabled" [],
    PenSettingsSmallestStrength => "pen-settings-smallest-strength" [],
    PenSettingsSmallestStrengthHint => "pen-settings-smallest-strength-hint" [],
    PenSettingsSmallestStrengthDisabled => "pen-settings-smallest-strength-disabled" [],
    PenSettingsSmoothStrokes => "pen-settings-smooth-strokes" [],
    PenSettingsSmoothStrokesHint => "pen-settings-smooth-strokes-hint" [],
    PenSettingsTryTitle => "pen-settings-try-title" [],
    PenSettingsSecondWindowTitle => "pen-settings-second-window-title" [],
    PenSettingsTouchTitle => "pen-settings-touch-title" [],
    PenSettingsFingersMove => "pen-settings-fingers-move" [],
    PenSettingsFingersMoveHint => "pen-settings-fingers-move-hint" [],
    PenSettingsFoundTabletsTitle => "pen-settings-found-tablets-title" [],
    PenSettingsTabletKeysTitle => "pen-settings-tablet-keys-title" [],

    // The tablets and the current pen state. Device names are raw; the
    // capability set and the pen-button names are app-owned display text.
    /// `platform` is a stable key: windows, macos, or other.
    PenNoTabletsHelp => "pen-no-tablets-help" ["platform"],
    /// `capabilities` is a stable key of the reported capability set.
    PenDeviceCapabilities => "pen-device-capabilities" ["capabilities"],
    PenNowLabel => "pen-now-label" [],
    PenNowAway => "pen-now-away" [],
    PenNowTip => "pen-now-tip" [],
    PenNowEraser => "pen-now-eraser" [],
    /// `button` is a stable PenButton key.
    PenButtonName => "pen-button-name" ["button"],
    /// Held pen buttons, rendered as complete messages so Rust never joins
    /// translated fragments. There are at most three buttons.
    PenNowButtonsOne => "pen-now-buttons-one" ["first"],
    PenNowButtonsTwo => "pen-now-buttons-two" ["first", "second"],
    PenNowButtonsThree => "pen-now-buttons-three" ["first", "second", "third"],

    // The field to try the pen. `percent` is pre-formatted in Rust to preserve
    // the legacy display exactly, without locale grouping.
    PenTrialDrawHere => "pen-trial-draw-here" [],
    PenTrialClear => "pen-trial-clear" [],
    PenTrialPressure => "pen-trial-pressure" ["percent"],
    PenTrialNoPressure => "pen-trial-no-pressure" [],
    /// `platform` is a stable key: windows, macos, or other.
    PenNoPressureHelp => "pen-no-pressure-help" ["platform"],

    // The tablet toolbar of the second window. The repair, undo, redo, and
    // full-screen hints reuse DevelopToolRepairHelp, LibraryUndo, LibraryRedo,
    // and ScreensSecondWindowFullScreen (same concept and exact English).
    /// `tools` is a stable TabletTools key.
    PenTabletTools => "pen-tablet-tools" ["tools"],
    PenTabletMovePhotoHint => "pen-tablet-move-photo-hint" [],
    PenTabletBrushHint => "pen-tablet-brush-hint" [],
    PenTabletEraseHint => "pen-tablet-erase-hint" [],
    PenTabletSliderSize => "pen-tablet-slider-size" [],
    PenTabletSliderStrength => "pen-tablet-slider-strength" [],
    PenTabletMaskHint => "pen-tablet-mask-hint" [],

    // The second-window settings on the Pen page. Screen names stay raw.
    PenSecondWindowPurpose => "pen-second-window-purpose" [],
    PenSecondWindowScreen => "pen-second-window-screen" [],
    PenSecondWindowTools => "pen-second-window-tools" [],
    PenSecondWindowToolsHint => "pen-second-window-tools-hint" [],
    PenSecondWindowSideLabel => "pen-second-window-side-label" [],
    PenSecondWindowSideLeft => "pen-second-window-side-left" [],
    PenSecondWindowSideRight => "pen-second-window-side-right" [],
    PenSecondWindowOpenWithApp => "pen-second-window-open-with-app" [],
    PenSecondWindowOpenWithAppDisabled => "pen-second-window-open-with-app-disabled" [],
    PenSecondWindowShowPen => "pen-second-window-show-pen" [],
    PenSecondWindowMainFollows => "pen-second-window-main-follows" [],
    PenSecondWindowMainFollowsHint => "pen-second-window-main-follows-hint" [],
    PenSecondWindowClose => "pen-second-window-close" [],
    PenSecondWindowOpen => "pen-second-window-open" [],

    // The keys and dials of a tablet. Tablet names are raw and stay the
    // serialization keys; only their display labels are app-owned. `number`
    // is pre-formatted in Rust to preserve the legacy display exactly.
    /// `use` is a stable DialUse key.
    PenDialUse => "pen-dial-use" ["use"],
    /// `platform` is a stable key: linux or other.
    PenNoKeysHelp => "pen-no-keys-help" ["platform"],
    PenTabletKeysShortcutsButton => "pen-tablet-keys-shortcuts-button" [],
    PenTabletKeysHint => "pen-tablet-keys-hint" [],
    /// Fallback label when the desktop reports an empty tablet name.
    PenTabletFallbackName => "pen-tablet-fallback-name" [],
    /// `kind` is a stable DialKind key: dial, ring, or strip.
    PenDialKindName => "pen-dial-kind-name" ["kind"],
    /// `kind` is a stable DialKind key; `number` is the raw 1-based count.
    PenDialKindNameNumbered => "pen-dial-kind-name-numbered" ["kind", "number"],
    /// `number` is the raw 1-based key number.
    PenKeyName => "pen-key-name" ["number"],
    PenKeyActionNothing => "pen-key-action-nothing" [],

    // AI capabilities, provider settings, and app-boundary errors. Display
    // keys are stable app-side values, never AiCapability routing/serde keys.
    /// `capability` is a stable AiCapability::display_key value.
    AiCapabilityName => "ai-capability-name" ["capability"],
    AiFeatureSuggestKeywords => "ai-feature-suggest-keywords" [],
    /// `provider` is a stable provider ID for the built-in choices.
    AiProviderChoice => "ai-provider-choice" ["provider"],
    AiProviderOff => "ai-provider-off" [],
    AiSettingsEmptyHint => "ai-settings-empty-hint" [],
    AiIntroductionOllama => "ai-introduction-ollama" [],
    AiIntroductionMistral => "ai-introduction-mistral" [],
    AiIntroductionAnthropic => "ai-introduction-anthropic" [],
    AiIntroductionOpenAiCompatible => "ai-introduction-openai-compatible" [],
    AiSettingsAddress => "ai-settings-address" [],
    AiSettingsModel => "ai-settings-model" [],
    AiSettingsEndpointHint => "ai-settings-endpoint-hint" [],
    AiSettingsModelHint => "ai-settings-model-hint" [],
    AiPermissionLocal => "ai-permission-local" [],
    /// `server` is the raw provider origin.
    AiPermissionRemote => "ai-permission-remote" ["server"],
    AiPermissionExplanation => "ai-permission-explanation" [],
    AiPermissionAllow => "ai-permission-allow" [],
    AiPermissionAssistants => "ai-permission-assistants" [],
    AiPermissionAssistantsHint => "ai-permission-assistants-hint" [],
    AiApiKeyLabel => "ai-api-key-label" [],
    AiApiKeyTemporary => "ai-api-key-temporary" [],
    AiApiKeyKeychain => "ai-api-key-keychain" [],
    AiApiKeyRemove => "ai-api-key-remove" [],
    AiApiKeySave => "ai-api-key-save" [],
    AiCheckConnection => "ai-check-connection" [],
    AiCheckNoPhotoHint => "ai-check-no-photo-hint" [],
    /// Complete health presentation. `works-kind` is healthy/unavailable and
    /// `health-kind` is a stable ProviderHealthDisplay key. Raw fallback text
    /// is identified as technical details; model/list/status values are raw.
    AiCheckHealth => "ai-check-health" ["works-kind", "health-kind", "provider", "model", "installed-kind", "installed", "status", TECHNICAL_DETAILS],
    AiChooseProviderFirst => "ai-choose-provider-first" [],
    AiAllowPhotosFirst => "ai-allow-photos-first" [],
    AiNoCatalogOpen => "ai-no-catalog-open" [],
    /// The inner problem retains its own stable source and is reloaded.
    AiKeywordsProviderError => "ai-keywords-provider-error" ["problem-kind", "problem"],
    /// `kind` is a stable keychain key; `technical-details` is raw for the
    /// raw/unknown branch and for a task-origin removal failure.
    AiKeyRemoveFailed => "ai-key-remove-failed" ["kind", TECHNICAL_DETAILS],
    /// Raw-only compatibility for an unstructured task diagnostic.
    AiProblemRaw => "ai-problem-raw" [TECHNICAL_DETAILS],
    /// Raw-only compatibility for an unstructured configuration diagnostic.
    AiErrorNotConfigured => "ai-error-not-configured" [TECHNICAL_DETAILS],
    AiConfigEnterAddress => "ai-config-enter-address" [],
    AiConfigInvalidAddress => "ai-config-invalid-address" [],
    /// `endpoint` is the raw rejected endpoint.
    AiConfigInvalidEndpoint => "ai-config-invalid-endpoint" ["endpoint"],
    AiConfigEnterModel => "ai-config-enter-model" [],
    AiConfigInvalidModel => "ai-config-invalid-model" [],
    AiConfigEnterApiKey => "ai-config-enter-api-key" [],
    AiConfigInsecureApiKeyAddress => "ai-config-insecure-api-key-address" [],
    AiConfigInvalidApiKeyCharacters => "ai-config-invalid-api-key-characters" [],
    /// `provider` is the raw provider ID.
    AiConfigProviderNotSetUp => "ai-config-provider-not-set-up" ["provider"],
    AiKeychainMissing => "ai-keychain-missing" [],
    AiKeychainLocked => "ai-keychain-locked" [],
    AiKeychainNotWorking => "ai-keychain-not-working" [],
    /// Raw-only compatibility for an unknown keychain diagnostic.
    AiKeychainRaw => "ai-keychain-raw" [TECHNICAL_DETAILS],
    AiErrorNoPhoto => "ai-error-no-photo" [],
    /// Complete hosted/Ollama operation presentation. `kind` and
    /// `detail-kind` are stable keys; all other values are raw diagnostics.
    AiOperationError => "ai-operation-error" ["kind", "provider", "server", "endpoint", "model", "status", "detail-kind", TECHNICAL_DETAILS],
    /// `provider` is raw; `capability` is a stable display key.
    AiErrorUnsupportedCapability => "ai-error-unsupported-capability" ["provider", "capability"],
    /// Raw-only compatibility for a provider diagnostic.
    AiErrorProvider => "ai-error-provider" [TECHNICAL_DETAILS],
    AiErrorNoKeywords => "ai-error-no-keywords" [],
    /// Raw-only compatibility for an unusable-provider diagnostic.
    AiErrorUnusable => "ai-error-unusable" [TECHNICAL_DETAILS],
    AiErrorCancelled => "ai-error-cancelled" [],
    /// Raw-only compatibility for a health-check diagnostic.
    AiErrorHealthCheck => "ai-error-health-check" [TECHNICAL_DETAILS],
    /// `capability` is a stable display key.
    AiErrorNoProvider => "ai-error-no-provider" ["capability"],

    // AI auto-tagging progress and its complete, re-renderable summary.
    AiKeywordWait => "ai-keyword-wait" [],
    /// `count` is numeric; `provider` is the raw provider display name.
    AiKeywordStart => "ai-keyword-start" ["count", "provider"],
    /// All summary punctuation and plurals belong to this one message.
    /// `tagged-kind` is zero/nonzero, `stopped-kind` is running/stopped,
    /// and `problem-kind` is none/present. `total` is pre-formatted raw text;
    /// `tagged` and `failed` are numeric plural operands. The inner `problem`
    /// is rendered from its own stable source on every rebuild.
    AiTagSummary => "ai-tag-summary" ["tagged-kind", "tagged", "stopped-kind", "total", "failed", "problem-kind", "problem"],
    /// `provider` is the raw provider display name.
    AiKeywordProgressHint => "ai-keyword-progress-hint" ["provider"],
    /// `done` and `total` are pre-formatted raw numbers.
    AiKeywordProgressCount => "ai-keyword-progress-count" ["done", "total"],
    /// `provider` is the raw provider display name.
    AiKeywordCloudProvider => "ai-keyword-cloud-provider" ["provider"],
    /// `server` is the raw provider origin.
    AiKeywordCloudHint => "ai-keyword-cloud-hint" ["server"],

    // AI model downloads: curated catalog, consent, progress, and cancellation.
    AiModelsHeading => "ai-models-heading" [],
    AiModelsExplanation => "ai-models-explanation" [],
    AiModelDownloaded => "ai-model-downloaded" [],
    AiModelCapability => "ai-model-capability" [],
    AiModelSize => "ai-model-size" [],
    AiModelLicense => "ai-model-license" [],
    AiModelDisabled => "ai-model-disabled" [],
    AiModelDownload => "ai-model-download" [],
    AiModelConsentTitle => "ai-model-consent-title" [],
    AiModelConsentSource => "ai-model-consent-source" [],
    AiModelConsentRedirects => "ai-model-consent-redirects" [],
    AiModelConsentLicense => "ai-model-consent-license" [],
    AiModelConsentSize => "ai-model-consent-size" [],
    AiModelConsentVerified => "ai-model-consent-verified" [],
    AiModelConsentDestination => "ai-model-consent-destination" [],
    AiModelConsentNeedsFolder => "ai-model-consent-needs-folder" [],
    AiModelConsentPrivacy => "ai-model-consent-privacy" [],
    AiModelConsentConfirm => "ai-model-consent-confirm" [],
    AiModelConsentCancel => "ai-model-consent-cancel" [],
    AiModelStateValidating => "ai-model-state-validating" [],
    AiModelStateDownloading => "ai-model-state-downloading" [],
    AiModelStateVerifying => "ai-model-state-verifying" [],
    AiModelStateCheckingHealth => "ai-model-state-checking-health" [],
    AiModelStateFinalizing => "ai-model-state-finalizing" [],
    AiModelStateComplete => "ai-model-state-complete" [],
    AiModelStateFailed => "ai-model-state-failed" [],
    AiModelStateCancelled => "ai-model-state-cancelled" [],
    /// `technical-details` is a message in English.
    AiModelDownloadFailed => "ai-model-download-failed" ["technical-details"],
    AiModelCancelDownload => "ai-model-cancel-download" [],

    // The assistant audit-log window. Known tools and outcomes use stable
    // keys; unknown tool/detail values remain raw MCP/audit contract data.
    AssistantLogWindowTitle => "assistant-log-window-title" [],
    AssistantLogDescription => "assistant-log-description" [],
    /// Raw catalog read diagnostic, identified as technical details.
    AssistantLogReadError => "assistant-log-read-error" [TECHNICAL_DETAILS],
    AssistantLogEmpty => "assistant-log-empty" [],
    /// `count` is the pre-formatted raw row limit.
    AssistantLogOnlyLast => "assistant-log-only-last" ["count"],
    /// `tool` is a stable known-tool key.
    AssistantLogTitle => "assistant-log-title" ["tool"],
    /// `tool` is a stable known-tool key; `value` is raw audit data.
    AssistantLogTitleValue => "assistant-log-title-value" ["tool", "value"],
    /// `times` is raw audit data.
    AssistantLogEnlargement => "assistant-log-enlargement" ["times"],
    /// `outcome` is a stable AuditOutcome key.
    AssistantLogOutcome => "assistant-log-outcome" ["outcome"],
    /// `count` is numeric and uses the complete plural message.
    AssistantLogPhotosMore => "assistant-log-photos-more" ["count"],
    AssistantLogShow => "assistant-log-show" [],
    AssistantLogShowHint => "assistant-log-show-hint" [],
    AssistantLogDisabledImport => "assistant-log-disabled-import" [],
    AssistantLogDisabledMissing => "assistant-log-disabled-missing" [],
    AssistantLogNoPhotos => "assistant-log-no-photos" [],
    /// Raw MCP/audit tool and detail values, separated by an escaped LF.
    AssistantLogDetails => "assistant-log-details" ["tool", "detail"],

    // Lumenark Hub settings, connection, setup, and recovery (ADR-056).
    // Raw server addresses, versions, computer names, dates, codes, and
    // unstructured diagnostics stay raw named values. Stable select keys are
    // app-side values, never English display text.
    HubSettingsTitle => "hub-settings-title" [],
    HubSettingsDescription => "hub-settings-description" [],
    HubSettingsToggle => "hub-settings-toggle" [],
    HubStatusWaiting => "hub-status-waiting" [],
    HubFieldServer => "hub-field-server" [],
    HubFieldPort => "hub-field-port" [],
    HubAddressHttpsHint => "hub-address-https-hint" [],
    HubButtonConnect => "hub-button-connect" [],
    /// `version` is the raw Hub version string.
    HubSetupFound => "hub-setup-found" ["version"],
    HubSetupKindFirst => "hub-setup-kind-first" [],
    HubSetupKindAdd => "hub-setup-kind-add" [],
    HubSetupKindJoin => "hub-setup-kind-join" [],
    HubSetupKindRecover => "hub-setup-kind-recover" [],
    HubSetupDescFirst => "hub-setup-desc-first" [],
    HubSetupDescAdd => "hub-setup-desc-add" [],
    HubSetupDescJoin => "hub-setup-desc-join" [],
    HubSetupDescRecover => "hub-setup-desc-recover" [],
    HubFieldRecoveryCode => "hub-field-recovery-code" [],
    HubFieldCode => "hub-field-code" [],
    HubFieldComputerName => "hub-field-computer-name" [],
    HubFieldYourName => "hub-field-your-name" [],
    HubFieldYourNameHint => "hub-field-your-name-hint" [],
    HubButtonSetUp => "hub-button-set-up" [],
    HubButtonConnectComputer => "hub-button-connect-computer" [],
    HubButtonJoinProject => "hub-button-join-project" [],
    HubButtonRecover => "hub-button-recover" [],
    /// `server` is the raw Hub origin.
    HubConnectedServer => "hub-connected-server" ["server"],
    HubButtonChangeServer => "hub-button-change-server" [],
    /// `version` is the raw Hub version string.
    HubStatusConnected => "hub-status-connected" ["version"],
    HubGuestDescription => "hub-guest-description" [],
    HubComputersGuest => "hub-computers-guest" [],
    HubComputersOwner => "hub-computers-owner" [],
    /// `date` is the pre-formatted raw creation date.
    HubComputerSince => "hub-computer-since" ["date"],
    HubComputerThis => "hub-computer-this" [],
    HubWarningLostCode => "hub-warning-lost-code" [],
    HubButtonAddComputer => "hub-button-add-computer" [],
    HubButtonAddComputerHint => "hub-button-add-computer-hint" [],
    HubButtonNewRecoveryCode => "hub-button-new-recovery-code" [],
    HubButtonNewRecoveryCodeHint => "hub-button-new-recovery-code-hint" [],
    HubButtonDisconnect => "hub-button-disconnect" [],
    HubButtonDisconnectLocal => "hub-button-disconnect-local" [],
    HubButtonDisconnectLocalHint => "hub-button-disconnect-local-hint" [],
    HubPairingCodeLabel => "hub-pairing-code-label" [],
    /// `minutes` is the pre-formatted raw remaining minutes.
    HubPairingCodeExpiry => "hub-pairing-code-expiry" ["minutes"],
    HubPairingCodeWarning => "hub-pairing-code-warning" [],
    /// `name` is the raw computer label.
    HubQuestionRemoveTitle => "hub-question-remove-title" ["name"],
    HubQuestionRemoveText => "hub-question-remove-text" [],
    HubQuestionDisconnectTitle => "hub-question-disconnect-title" [],
    /// `only-kind` is "only" when this is the last computer, else "other".
    HubQuestionDisconnectText => "hub-question-disconnect-text" ["only-kind"],
    HubQuestionChangeServerTitle => "hub-question-change-server-title" [],
    HubQuestionChangeServerText => "hub-question-change-server-text" [],
    HubQuestionNewRecoveryCodeTitle => "hub-question-new-recovery-code-title" [],
    HubQuestionNewRecoveryCodeText => "hub-question-new-recovery-code-text" [],
    HubButtonDisconnectConfirm => "hub-button-disconnect-confirm" [],
    HubButtonCreateConfirm => "hub-button-create-confirm" [],
    HubRecoveryCodeTitle => "hub-recovery-code-title" [],
    HubRecoveryCodeDescription => "hub-recovery-code-description" [],
    HubRecoveryCodeSavedToggle => "hub-recovery-code-saved-toggle" [],
    HubButtonDone => "hub-button-done" [],
    HubStatusDisconnected => "hub-status-disconnected" [],
    HubStatusDisconnectedRemoval => "hub-status-disconnected-removal" [],
    HubStatusConnectedSuccess => "hub-status-connected-success" [],
    /// `problem` is the freshly rendered inner error, never a cached fragment.
    HubProblemUncertainSetup => "hub-problem-uncertain-setup" ["problem"],
    /// `problem` is the freshly rendered inner error, never a cached fragment.
    HubProblemNameNotSaved => "hub-problem-name-not-saved" ["problem"],
    HubProblemKeyRefusedAccessLost => "hub-problem-key-refused-access-lost" [],
    // The certificate that a Hub offered and that this computer does not trust (ADR-070).
    HubCertificateTitle => "hub-certificate-title" [],
    /// `server` is the raw Hub origin.
    HubCertificateDescription => "hub-certificate-description" ["server"],
    HubCertificateSubject => "hub-certificate-subject" [],
    HubCertificateIssuer => "hub-certificate-issuer" [],
    HubCertificateValidity => "hub-certificate-validity" [],
    /// `from` and `until` are the pre-formatted raw validity dates.
    HubCertificateValid => "hub-certificate-valid" ["from", "until"],
    HubCertificateFingerprint => "hub-certificate-fingerprint" [],
    HubCertificateChanged => "hub-certificate-changed" [],
    HubCertificateWarning => "hub-certificate-warning" [],
    HubButtonTrustCertificate => "hub-button-trust-certificate" [],

    // Structured HubError variants mapped at the app boundary. String
    // payloads are classified by their production origin, never by matching
    // English display text. Raw payloads stay technical details.
    /// `kind` is a stable AddressProblem key; `server` and `host` are raw.
    HubErrorAddress => "hub-error-address" ["kind", "server", "host"],
    /// `kind` is a stable ConnectionProblem key; `server` is the raw origin.
    HubErrorConnection => "hub-error-connection" ["kind", "server", TECHNICAL_DETAILS],
    /// `server` is the raw Hub origin.
    HubErrorNotAHub => "hub-error-not-a-hub" ["server"],
    /// `version` is the raw Hub version.
    HubErrorHubIsNewer => "hub-error-hub-is-newer" ["version"],
    /// `version` is the raw Hub version.
    HubErrorHubIsOlder => "hub-error-hub-is-older" ["version"],
    HubErrorKeyRefused => "hub-error-key-refused" [],
    HubErrorAlreadySetUp => "hub-error-already-set-up" [],
    HubErrorInvalidCode => "hub-error-invalid-code" [],
    HubErrorNotAllowed => "hub-error-not-allowed" [],
    HubErrorNeedsHttps => "hub-error-needs-https" [],
    /// `seconds` is the pre-formatted raw retry delay.
    HubErrorBusy => "hub-error-busy" ["seconds"],
    HubErrorNotFound => "hub-error-not-found" [],
    HubErrorAccessEnded => "hub-error-access-ended" [],
    HubErrorNotReady => "hub-error-not-ready" [],
    HubErrorTooLarge => "hub-error-too-large" [],
    /// Raw Hub refusal text, identified as technical details.
    HubErrorRefused => "hub-error-refused" [TECHNICAL_DETAILS],
    /// Raw Hub diagnostic, identified as technical details.
    HubErrorHub => "hub-error-hub" [TECHNICAL_DETAILS],
    /// Raw local diagnostic, identified as technical details.
    HubErrorLocal => "hub-error-local" [TECHNICAL_DETAILS],

    // App-owned Plugin window and effect chrome. Manifest and parameter
    // values are raw named arguments, never messages to translate.
    PluginSettingsHint => "plugin-settings-hint" [],
    PluginInstall => "plugin-install" [],
    PluginInstallHint => "plugin-install-hint" [],
    PluginNoneInstalled => "plugin-none-installed" [],
    /// `name` is the raw file name; the diagnostic stays technical details.
    PluginFileProblem => "plugin-file-problem" ["name", TECHNICAL_DETAILS],
    /// `name` is the raw manifest name supplied by the plugin.
    PluginStatusInstalled => "plugin-status-installed" ["name"],
    /// `name` is the raw manifest name supplied by the plugin.
    PluginStatusUpdated => "plugin-status-updated" ["name"],
    PluginEffectMenu => "plugin-effect-menu" [],
    PluginEffectMenuEmpty => "plugin-effect-menu-empty" [],
    /// The raw effect diagnostic is identified as technical details.
    PluginEffectWarning => "plugin-effect-warning" [TECHNICAL_DETAILS],
    /// `name` and `id` are the raw saved effect name and plugin ID.
    PluginEffectMissing => "plugin-effect-missing" ["name", "id"],
    PluginErrorChangeEffect => "plugin-error-change-effect" [TECHNICAL_DETAILS],
    PluginEnabledHint => "plugin-enabled-hint" [],
    PluginRemoveConfirmation => "plugin-remove-confirmation" [],
    PluginRemoveConfirm => "plugin-remove-confirm" [],
    /// `kind` selects the complete raw author/license/ID list layout. All
    /// three values are plugin-provided and remain verbatim arguments.
    PluginDetails => "plugin-details" ["kind", "author", "license", "id"],
    PluginFileFilter => "plugin-file-filter" [],
    /// A pass-through complete message lets the localized slider retain its
    /// localized reset hint without translating the raw parameter name.
    PluginParameterName => "plugin-parameter-name" ["name"],
    /// An unstructured app/OS/task diagnostic, retained verbatim.
    PluginErrorRaw => "plugin-error-raw" [TECHNICAL_DETAILS],
    // Structured PluginError kinds mapped at the app boundary. String
    // payloads, including runtime and plugin diagnostics, stay raw technical
    // details; the stable kind, never English display text, selects the ID.
    PluginErrorNotAPlugin => "plugin-error-not-a-plugin" [],
    PluginErrorManifest => "plugin-error-manifest" [TECHNICAL_DETAILS],
    PluginErrorTooNew => "plugin-error-too-new" [],
    PluginErrorTooLarge => "plugin-error-too-large" [],
    PluginErrorAccess => "plugin-error-access" [TECHNICAL_DETAILS],
    PluginErrorIncomplete => "plugin-error-incomplete" [TECHNICAL_DETAILS],
    PluginErrorDamaged => "plugin-error-damaged" [TECHNICAL_DETAILS],
    PluginErrorTooSlow => "plugin-error-too-slow" [],
    PluginErrorStopped => "plugin-error-stopped" [TECHNICAL_DETAILS],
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
    fn shared_messages_preserve_the_exact_english_output() {
        use crate::localization::Localizer;

        let localization = Localizer::bootstrap();
        // DevelopFieldIssue: "property: kind" and only with a value " (value)".
        let issue = |kind: &str, value: &str, value_kind: &str| {
            let args = MessageArgs::new()
                .with("property", "exposure")
                .with("kind", kind)
                .with("value", value)
                .with("value-kind", value_kind);
            localization.format(MessageId::DevelopFieldIssue, &args)
        };
        assert_eq!(
            issue("invalid-value", "", "zero"),
            "exposure: invalid value"
        );
        assert_eq!(
            issue("unsupported-field", "abc", "nonzero"),
            "exposure: unsupported develop field (abc)"
        );
        assert_eq!(
            issue("native-graph-present", "", "zero"),
            "exposure: native Lumenark edit graph takes precedence"
        );
        assert_eq!(
            issue("catalog-conflict", "7", "nonzero"),
            "exposure: catalog edits require explicit confirmation (7)"
        );
        let args = MessageArgs::new().with(TECHNICAL_DETAILS, "disk failure");
        assert_eq!(
            localization.format(MessageId::TechnicalDetails, &args),
            "Technical details: disk failure"
        );
        // Counts: singular, plural, and the combined photo+video message.
        let count = |id: MessageId, name: &str, value: i64| {
            let args = MessageArgs::new().with(name, value);
            localization.format(id, &args)
        };
        assert_eq!(count(MessageId::StatusVideoCount, "count", 1), "1 video");
        assert_eq!(count(MessageId::StatusVideoCount, "count", 2), "2 videos");
        assert_eq!(count(MessageId::StatusVideoCount, "count", 0), "0 videos");
        let combined = |photos: i64, videos: i64| {
            let args = MessageArgs::new()
                .with("photos", photos)
                .with("videos", videos);
            localization.format(MessageId::StatusPhotoAndVideoCount, &args)
        };
        assert_eq!(combined(1, 1), "1 photo and 1 video");
        assert_eq!(combined(3, 2), "3 photos and 2 videos");
        assert_eq!(combined(1, 5), "1 photo and 5 videos");
        assert_eq!(combined(4, 1), "4 photos and 1 video");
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

    /// Format an arg-less message in the bootstrapped English catalog.
    fn english_text(id: MessageId) -> String {
        crate::localization::Localizer::bootstrap().text(id)
    }

    /// Format a select message with its stable key argument.
    fn english_key(id: MessageId, name: &str, key: &str) -> String {
        let localization = crate::localization::Localizer::bootstrap();
        let args = MessageArgs::new().with(name, key);
        localization.format(id, &args)
    }

    /// Format a count message with its numeric argument.
    fn english_count(id: MessageId, name: &str, count: usize) -> String {
        let localization = crate::localization::Localizer::bootstrap();
        let args = MessageArgs::new().with(name, count);
        localization.format(id, &args)
    }

    #[test]
    fn print_messages_preserve_the_exact_english_output() {
        let localization = crate::localization::Localizer::bootstrap();
        assert_eq!(
            english_key(MessageId::PrintSharpeningValue, "preset", "none"),
            "None"
        );
        assert_eq!(
            english_key(MessageId::PrintSharpeningValue, "preset", "print-glossy"),
            "Print glossy"
        );
        assert_eq!(
            english_key(MessageId::PrintSharpeningValue, "preset", "print-matte"),
            "Print matte"
        );
        assert_eq!(
            english_key(MessageId::PrintSharpeningValue, "preset", "screen"),
            "Screen"
        );
        assert_eq!(
            english_key(MessageId::PrintLayoutTemplate, "template", "single-image"),
            "Single Image"
        );
        assert_eq!(
            english_key(MessageId::PrintLayoutTemplate, "template", "contact-sheet"),
            "Contact Sheet"
        );
        assert_eq!(
            english_key(
                MessageId::PrintLayoutTemplate,
                "template",
                "picture-package"
            ),
            "Picture Package"
        );
        assert_eq!(
            english_key(MessageId::PrintAlignmentValue, "alignment", "center"),
            "Center"
        );
        assert_eq!(
            english_key(MessageId::PrintAlignmentValue, "alignment", "top-left"),
            "Top left"
        );
        assert_eq!(
            english_key(MessageId::PrintOrientationValue, "orientation", "portrait"),
            "Portrait"
        );
        assert_eq!(
            english_key(MessageId::PrintOrientationValue, "orientation", "landscape"),
            "Landscape"
        );
        for (key, expected) in [
            ("top", "T "),
            ("right", "R "),
            ("bottom", "B "),
            ("left", "L "),
        ] {
            assert_eq!(
                english_key(MessageId::PrintMarginSide, "side", key),
                expected
            );
        }
        assert_eq!(english_text(MessageId::PrintRowsPrefix), "Rows: ");
        assert_eq!(english_text(MessageId::PrintColumnsPrefix), "Columns: ");
        assert_eq!(english_text(MessageId::PrintSpacingPrefix), "Spacing: ");
        assert_eq!(english_text(MessageId::PrintDpiPrefix), "DPI: ");
        let args = MessageArgs::new()
            .with("width", 50_u64)
            .with("height", 75_u64);
        assert_eq!(
            localization.format(MessageId::PrintCellSize, &args),
            "50×75 mm"
        );
        let args = MessageArgs::new()
            .with("current", 2_usize)
            .with("total", 5_usize);
        assert_eq!(
            localization.format(MessageId::PrintPageOf, &args),
            "Page 2 of 5"
        );
        let args = MessageArgs::new().with("name", "Office");
        assert_eq!(
            localization.format(MessageId::PrintPrinterDefault, &args),
            "Office (default)"
        );
        let args = MessageArgs::new().with("number", 3_usize);
        assert_eq!(
            localization.format(MessageId::PrintPhotoNumber, &args),
            "Photo 3"
        );
        let args = MessageArgs::new().with("name", "Client");
        assert_eq!(
            localization.format(MessageId::PrintPresetChangedLabel, &args),
            "* Client"
        );
        assert_eq!(
            localization.format(MessageId::StatusPrintPresetDeleted, &args),
            "Deleted the print preset \"Client\""
        );
        assert_eq!(
            localization.format(MessageId::StatusPrintPresetSaved, &args),
            "Saved the print preset \"Client\""
        );
        assert_eq!(
            localization.format(MessageId::StatusPrintPresetRenamed, &args),
            "Renamed the print preset to \"Client\""
        );
        assert_eq!(
            localization.format(MessageId::PrintPresetNewName, &args),
            "New name of \"Client\""
        );
        let args = MessageArgs::new().with(TECHNICAL_DETAILS, "No default printer");
        assert_eq!(
            localization.format(MessageId::ErrorPrinterList, &args),
            "Failed to list printers: No default printer"
        );
    }

    #[test]
    fn export_select_messages_preserve_the_exact_english_output() {
        let localization = crate::localization::Localizer::bootstrap();
        for (key, expected) in [
            ("ask", "Ask"),
            ("rename", "Rename"),
            ("skip", "Skip"),
            ("overwrite", "Overwrite"),
        ] {
            assert_eq!(
                english_key(MessageId::ExportOverwritePolicy, "policy", key),
                expected
            );
        }
        assert_eq!(
            english_key(MessageId::ExportBitDepthValue, "depth", "bits-8"),
            "8 bits"
        );
        assert_eq!(
            english_key(MessageId::ExportBitDepthValue, "depth", "bits-16"),
            "16 bits"
        );
        for (key, expected) in [
            ("off", "Off"),
            ("screen", "Screen"),
            ("print-glossy", "Print glossy"),
            ("print-matte", "Print matte"),
        ] {
            assert_eq!(
                english_key(MessageId::ExportSharpenPreset, "preset", key),
                expected
            );
        }
        for (key, expected) in [("all", "All"), ("none", "None"), ("custom", "Custom")] {
            assert_eq!(
                english_key(MessageId::ExportMetadataChoice, "choice", key),
                expected
            );
        }
        for (key, expected) in [
            ("folder", "One folder"),
            ("library-folders", "Folders like in the Library"),
            ("originals", "Next to the originals"),
        ] {
            assert_eq!(
                english_key(MessageId::ExportDestination, "destination", key),
                expected
            );
        }

        // Resize labels: all five kinds with their exact previous text.
        let resize = |kind: &str, pixels: u64, percent: u64| {
            let args = MessageArgs::new()
                .with("kind", kind)
                .with("pixels", pixels)
                .with("percent", percent);
            localization.format(MessageId::ExportResizeLabel, &args)
        };
        assert_eq!(resize("full", 0, 0), "Full resolution");
        assert_eq!(resize("long-edge", 2048, 0), "Long edge 2048 px");
        assert_eq!(resize("width", 1920, 0), "Width 1920 px");
        assert_eq!(resize("height", 1080, 0), "Height 1080 px");
        assert_eq!(resize("percent", 0, 50), "50% of the size");
    }

    #[test]
    fn export_queue_statuses_preserve_the_exact_english_output() {
        let localization = crate::localization::Localizer::bootstrap();
        let queued = |filename: &str, copy: u64, count: usize, project: &str| {
            let args = MessageArgs::new()
                .with("filename", filename)
                .with("copy-kind", if copy == 0 { "zero" } else { "nonzero" })
                .with("copy", copy)
                .with("count", count)
                .with("project-kind", project);
            localization.format(MessageId::ExportStatusQueued, &args)
        };
        assert_eq!(
            queued("a.jpg", 0, 1, "same"),
            "a.jpg added to the export queue: 1 photo"
        );
        assert_eq!(
            queued("a.jpg", 2, 3, "different"),
            "a.jpg, copy 2 added to the export queue: 3 photos. The project of the first photo decides the watermark"
        );
        let already = |filename: &str, copy: u64| {
            let args = MessageArgs::new()
                .with("filename", filename)
                .with("copy-kind", if copy == 0 { "zero" } else { "nonzero" })
                .with("copy", copy);
            localization.format(MessageId::ExportStatusQueuedAlready, &args)
        };
        assert_eq!(already("a.jpg", 0), "a.jpg is in the export queue already");
        assert_eq!(
            already("a.jpg", 2),
            "a.jpg, copy 2 is in the export queue already"
        );
        let args = MessageArgs::new()
            .with("filename", "a.jpg")
            .with("number", 2_u64);
        assert_eq!(
            localization.format(MessageId::ExportQueuePhotoLabelCopy, &args),
            "a.jpg, copy 2"
        );
        assert_eq!(
            english_count(MessageId::ExportStatusDropped, "count", 1),
            "1 photo from before, without a file yet: not queued any more"
        );
        assert_eq!(
            english_count(MessageId::ExportStatusDropped, "count", 2),
            "2 photos from before, without a file yet: not queued any more"
        );
        assert_eq!(
            english_count(MessageId::ExportStatusLeftOver, "count", 1),
            "1 photo left from the last export. Clear the queue to export others"
        );
        assert_eq!(
            english_count(MessageId::ExportStatusLeftOver, "count", 3),
            "3 photos left from the last export. Clear the queue to export others"
        );
        assert_eq!(
            english_count(MessageId::ExportQueueHeader, "count", 1),
            "1 photo queued"
        );
        assert_eq!(
            english_count(MessageId::ExportQueueHeader, "count", 0),
            "0 photos queued"
        );
        assert_eq!(
            english_count(MessageId::ExportQueueHeader, "count", 4),
            "4 photos queued"
        );
        assert_eq!(
            english_count(MessageId::ExportStatusExporting, "count", 1),
            "Exporting 1 photo…"
        );
        assert_eq!(
            english_count(MessageId::ExportStatusExporting, "count", 3),
            "Exporting 3 photos…"
        );
        assert_eq!(
            english_count(MessageId::ExportLeftToExport, "count", 1),
            "1 photo left to export"
        );
        assert_eq!(
            english_count(MessageId::ExportLeftToExport, "count", 2),
            "2 photos left to export"
        );
    }

    #[test]
    fn export_run_messages_preserve_the_exact_english_output() {
        let localization = crate::localization::Localizer::bootstrap();
        let args = MessageArgs::new().with("path", "/tmp/a.jpg");
        assert_eq!(
            localization.format(MessageId::ExportStateSkippedHint, &args),
            "The file exists: /tmp/a.jpg"
        );
        assert_eq!(
            localization.format(MessageId::ExportStatusExportedFile, &args),
            "Exported: /tmp/a.jpg"
        );
        assert_eq!(
            localization.format(MessageId::ExportStatusSkippedFile, &args),
            "Not exported, file exists: /tmp/a.jpg"
        );
        let args = MessageArgs::new()
            .with("done", 2_usize)
            .with("total", 5_usize);
        assert_eq!(
            localization.format(MessageId::ExportProgressPhotos, &args),
            "2 of 5"
        );
        let args = args.with("percent", "40");
        assert_eq!(
            localization.format(MessageId::ExportProgressEnlarging, &args),
            "2 of 5, enlarging 40%"
        );
        let summary =
            |start: &str, written: usize, skipped: usize, failed: usize, remaining: usize| {
                let kind = |count: usize| if count == 0 { "zero" } else { "nonzero" };
                let args = MessageArgs::new()
                    .with("start", start)
                    .with("written", written)
                    .with("skipped-kind", kind(skipped))
                    .with("skipped", skipped)
                    .with("failed-kind", kind(failed))
                    .with("failed", failed)
                    .with("remaining-kind", kind(remaining))
                    .with("remaining", remaining);
                localization.format(MessageId::ExportStatusSummary, &args)
            };
        assert_eq!(
            summary("finished", 1, 0, 1, 0),
            "Export finished: 1 exported, 1 failed"
        );
        assert_eq!(
            summary("stopped", 1, 0, 1, 3),
            "Export stopped: 1 exported, 1 failed, 3 not exported"
        );
        assert_eq!(
            summary("finished", 0, 0, 0, 0),
            "Export finished: 0 exported"
        );
        assert_eq!(
            summary("finished", 2, 1, 0, 0),
            "Export finished: 2 exported, 1 skipped"
        );
        let summary_lost = |start: &str, written: usize, credentials: usize| {
            let kind = |count: usize| if count == 0 { "zero" } else { "nonzero" };
            let args = MessageArgs::new()
                .with("start", start)
                .with("written", written)
                .with("skipped-kind", "zero")
                .with("skipped", 0_usize)
                .with("failed-kind", "zero")
                .with("failed", 0_usize)
                .with("remaining-kind", "zero")
                .with("remaining", 0_usize)
                .with("credentials-kind", kind(credentials))
                .with("credentials", credentials);
            localization.format(MessageId::ExportStatusSummaryCredentialsLost, &args)
        };
        assert_eq!(
            summary_lost("finished", 2, 1),
            "Export finished: 2 exported, Content Credentials not kept (1)"
        );
        assert_eq!(
            summary_lost("stopped", 1, 3),
            "Export stopped: 1 exported, Content Credentials not kept (3)"
        );
        let args = MessageArgs::new().with(TECHNICAL_DETAILS, "disk full");
        assert_eq!(
            localization.format(MessageId::ErrorExportFailed, &args),
            "Export failed: disk full"
        );
        let args = MessageArgs::new().with("path", "/media/usb");
        assert_eq!(
            localization.format(MessageId::ErrorExportFolderMissing, &args),
            "Export failed: the folder /media/usb was not found. Connect its drive or choose another"
        );
        assert_eq!(
            english_count(MessageId::ExportRetryFailed, "count", 2),
            "Retry 2 failed"
        );
        assert_eq!(
            english_count(MessageId::ExportRetryRemaining, "count", 3),
            "Export the remaining 3"
        );
    }

    #[test]
    fn export_preset_messages_preserve_the_exact_english_output() {
        let localization = crate::localization::Localizer::bootstrap();
        let args = MessageArgs::new().with("text", "© 2026 Henri");
        assert_eq!(
            localization.format(MessageId::ExportPresetSummaryWatermark, &args),
            "Watermark: © 2026 Henri"
        );
        for (key, expected) in [
            ("folder", "Save to: One folder"),
            ("library-folders", "Save to: Folders like in the Library"),
            ("originals", "Save to: Next to the originals"),
        ] {
            assert_eq!(
                english_key(
                    MessageId::ExportPresetSummaryDestination,
                    "destination",
                    key
                ),
                expected
            );
        }
        let args = MessageArgs::new()
            .with("destination", "folder")
            .with("folder", "/tmp/out");
        assert_eq!(
            localization.format(MessageId::ExportPresetDestinationHover, &args),
            "One folder: /tmp/out"
        );
        let args = MessageArgs::new().with("folder", "/tmp/out");
        assert_eq!(
            localization.format(MessageId::ExportPresetSummaryFolder, &args),
            "Folder: /tmp/out"
        );
        let args = MessageArgs::new().with("name", "Client");
        assert_eq!(
            localization.format(MessageId::StatusExportPresetDeleted, &args),
            "Deleted the export preset \"Client\""
        );
        assert_eq!(
            localization.format(MessageId::ExportPresetChangedLabel, &args),
            "* Client"
        );
    }

    #[test]
    fn gallery_messages_preserve_the_exact_english_output() {
        let localization = crate::localization::Localizer::bootstrap();
        for (key, expected) in [
            ("week", "In 7 days"),
            ("month", "In 30 days"),
            ("three-months", "In 90 days"),
            ("year", "In a year"),
            ("date", "On a date"),
        ] {
            assert_eq!(english_key(MessageId::GalleryLinkEnd, "end", key), expected);
        }
        for (key, expected) in [
            ("view", "View"),
            ("comment", "Comment"),
            ("comment-and-rate", "Comment and rate"),
        ] {
            assert_eq!(
                english_key(MessageId::GalleryRights, "rights", key),
                expected
            );
        }
        for (key, expected) in [("files", "Files"), ("gallery", "Gallery"), ("both", "Both")] {
            assert_eq!(
                english_key(MessageId::GalleryExportToChoice, "choice", key),
                expected
            );
        }
        assert_eq!(
            english_count(MessageId::GalleryPublishHeading, "count", 1),
            "Publish 1 photo"
        );
        assert_eq!(
            english_count(MessageId::GalleryPublishHeading, "count", 3),
            "Publish 3 photos"
        );
        assert_eq!(
            english_count(MessageId::GalleryEstimateMinutes, "minutes", 1),
            "This takes about a minute if the Hub has the usual limit of requests. You can go on working, and close Lumenark. It continues at the next start."
        );
        assert_eq!(
            english_count(MessageId::GalleryEstimateMinutes, "minutes", 3),
            "This takes about 3 minutes if the Hub has the usual limit of requests. You can go on working, and close Lumenark. It continues at the next start."
        );
        let args = MessageArgs::new()
            .with("rights", "comment")
            .with("end", "2027-01-31");
        assert_eq!(
            localization.format(MessageId::GalleryExistingTerms, &args),
            "Visitors may: Comment. The link ends on 2027-01-31."
        );
        let row = |photos: usize, rights: &str, feedback: usize| {
            let args = MessageArgs::new()
                .with("photos", photos)
                .with("rights", rights)
                .with(
                    "feedback-kind",
                    if feedback == 0 { "zero" } else { "nonzero" },
                )
                .with("feedback", feedback);
            localization.format(MessageId::GalleryRowSummary, &args)
        };
        assert_eq!(
            row(3, "comment-and-rate", 0),
            "3 photos · Visitors may: Comment and rate"
        );
        assert_eq!(
            row(1, "view", 1),
            "1 photo · Visitors may: View · One comment or rating"
        );
        assert_eq!(
            row(3, "comment-and-rate", 2),
            "3 photos · Visitors may: Comment and rate · 2 comments and ratings"
        );
        assert_eq!(
            english_count(MessageId::GalleryStatePublishing, "count", 1),
            "Publishing, 1 photo left"
        );
        assert_eq!(
            english_count(MessageId::GalleryStatePublishing, "count", 4),
            "Publishing, 4 photos left"
        );
        let args = MessageArgs::new().with("end", "2027-01-31");
        assert_eq!(
            localization.format(MessageId::GalleryStateLinkEndedOn, &args),
            "The link ended on 2027-01-31"
        );
        assert_eq!(
            localization.format(MessageId::GalleryStateLinkWorksUntil, &args),
            "The link works until 2027-01-31"
        );
        let args = MessageArgs::new()
            .with("created", "2026-12-01")
            .with("ends", "2026-12-31");
        assert_eq!(
            localization.format(MessageId::GalleryShareDates, &args),
            "Created on 2026-12-01, ends on 2026-12-31"
        );
        let args = MessageArgs::new().with("server", "https://hub.example");
        assert_eq!(
            localization.format(MessageId::GalleryOnServer, &args),
            "On https://hub.example"
        );
        let args = MessageArgs::new().with("name", "Trip");
        assert_eq!(
            localization.format(MessageId::GalleryQuestionEndTitle, &args),
            "End “Trip”?"
        );
        let args = MessageArgs::new().with("text", "Trip");
        assert_eq!(
            localization.format(MessageId::GalleryWatermarkValue, &args),
            "“Trip”"
        );
        let added = |count: usize| {
            let args = MessageArgs::new().with("count", count).with("name", "Trip");
            localization.format(MessageId::StatusGalleryAdded, &args)
        };
        assert_eq!(added(1), "1 photo added to the gallery “Trip”");
        assert_eq!(added(2), "2 photos added to the gallery “Trip”");
        assert_eq!(
            english_count(MessageId::GalleryRetryFailed, "count", 2),
            "Retry 2 failed"
        );
    }

    #[test]
    fn publishing_messages_preserve_the_exact_english_output() {
        let localization = crate::localization::Localizer::bootstrap();
        let args = MessageArgs::new().with("name", "Trip");
        assert_eq!(
            localization.format(MessageId::PublishingNoticePublished, &args),
            "“Trip” is published"
        );
        assert_eq!(
            localization.format(MessageId::PublishingNoticeNotFinished, &args),
            "“Trip” is not finished"
        );
        let args = MessageArgs::new()
            .with("done", 2_usize)
            .with("total", 5_usize);
        assert_eq!(
            localization.format(MessageId::PublishingProgress, &args),
            "2 of 5"
        );
        let args = MessageArgs::new().with("seconds", 30_u64);
        assert_eq!(
            localization.format(MessageId::PublishingContinuesIn, &args),
            "Continues in 30 s"
        );
    }

    #[test]
    fn shell_settings_static_messages_preserve_the_exact_english_output() {
        let localization = crate::localization::Localizer::bootstrap();
        let cases = [
            (MessageId::ActionReset, "Reset"),
            (MessageId::ActionExport, "Export…"),
            (MessageId::ActionImport, "Import…"),
            (MessageId::SettingsNameLabel, "Name"),
            (MessageId::ThemeTitle, "Theme"),
            (MessageId::ThemeSaveAs, "Save as…"),
            (
                MessageId::ThemeSaveAsHint,
                "Save the current look under a name",
            ),
            (MessageId::ThemeUpdate, "Update"),
            (MessageId::ThemeRename, "Rename…"),
            (MessageId::ThemeDeleteHint, "The current look stays"),
            (
                MessageId::ThemeExportHint,
                "Save the current look as a file for another computer",
            ),
            (
                MessageId::ThemeImportHint,
                "Add a theme from a file, and use it",
            ),
            (MessageId::ThemeNameHint, "Name"),
            (MessageId::ThemeSaveAnyway, "Save anyway"),
            (
                MessageId::ThemeNameDisabledHint,
                "Choose a name that no other theme has",
            ),
            (
                MessageId::ThemeFaintWarning,
                "⚠ Some text is too faint to read easily. See the list below.",
            ),
            (MessageId::ThemeFileFilter, "Themes"),
            (MessageId::ThemeAccentColor, "Accent color"),
            (MessageId::ThemeChooseColorHint, "Choose any color"),
            (MessageId::ThemeOtherColor, "Other"),
            (MessageId::ThemeAroundPhoto, "Around the photo"),
            (
                MessageId::ThemeAroundPhotoHint,
                "Only gray, because a tint would change how you see the colors",
            ),
            (MessageId::ThemeSpacing, "Spacing"),
            (MessageId::ThemeTextSize, "Text size"),
            (MessageId::ThemeLegibility, "Legibility"),
            (MessageId::ThemeContrastGood, "Good"),
            (MessageId::ThemeContrastTooFaint, "⚠ Too faint"),
            (
                MessageId::ThemeContrastMinimum,
                "The contrast should be at least 4.5 to 1.",
            ),
            (
                MessageId::CustomFieldsDescription,
                "Fields for information that has no other place, such as a client or a job number. Fill them in next to the photos in the Library. They are also part of XMP sidecars, and of exports with all metadata.",
            ),
            (
                MessageId::CustomFieldsLibraryUnavailable,
                "The library is not available.",
            ),
            (MessageId::CustomFieldNewNameHint, "Name of a new field"),
            (MessageId::CustomFieldDeleteHint, "Delete this field"),
            (
                MessageId::CustomFieldDeleteDisabledHint,
                "Photos or templates use this field, or did once. You can only rename it.",
            ),
            (MessageId::CustomFieldNotUsed, "Not used"),
            (
                MessageId::CustomTemplatesDescription,
                "Texts that are often the same, such as those for one client. Use a template next to the photos in the Library, or when you import photos. It never replaces a value.",
            ),
            (
                MessageId::CustomTemplatesAddFieldFirst,
                "Add a custom field first.",
            ),
            (MessageId::CustomTemplateNameHint, "Client X"),
            (MessageId::CustomTemplateValueHint, "Not filled in"),
            (MessageId::CustomTemplateSave, "Save template"),
            (
                MessageId::CustomTemplateSaveDisabledHint,
                "Enter a name, and a text for at least one field",
            ),
            (MessageId::CustomTemplateEdit, "Edit…"),
            (
                MessageId::CustomTemplateEditHint,
                "Change this template. Photos keep their values",
            ),
            (
                MessageId::CustomTemplateDeleteHint,
                "Delete this template. Photos keep their values",
            ),
            (MessageId::CustomTemplateNew, "New template…"),
            (
                MessageId::CollaborationNameDescription,
                "The display name that new comments are signed with. Changing it does not change existing comments. The name is local to this user and computer; settings profiles and exported profile files do not contain it. If you connect a Lumenark Hub, others see this name there.",
            ),
            (MessageId::CollaborationNameTitle, "Name for new comments"),
            (MessageId::CollaborationSaveName, "Save name"),
            (MessageId::CollaborationResetOsName, "Reset to OS name"),
            (
                MessageId::CollaborationResetOsNameHint,
                "Use the name of this computer's user account again",
            ),
            (
                MessageId::StatusCollaborationNameOs,
                "The name is the OS account name again",
            ),
            (
                MessageId::StatusCollaborationNameSaved,
                "The collaboration name is saved",
            ),
            (
                MessageId::CollaborationNameErrorEmpty,
                "Invalid comment: a comment author cannot be empty",
            ),
            (
                MessageId::CollaborationNameErrorControl,
                "Invalid comment: a comment author contains an unsupported control character",
            ),
            (MessageId::ShortcutSearch, "Search"),
            (MessageId::ShortcutResetAll, "Reset all"),
            (
                MessageId::ShortcutExportHint,
                "Save the shortcuts as a file for another computer",
            ),
            (
                MessageId::ShortcutSameKeyHint,
                "The same key can do different things in Library and in Develop.",
            ),
            (MessageId::ShortcutNothingFound, "Nothing found"),
            (MessageId::ShortcutPressKey, "Press a key…"),
            (MessageId::ShortcutNoKey, "No key"),
            (MessageId::ShortcutNoBinding, "None"),
            (
                MessageId::ShortcutChooseKeyHint,
                "Click to choose another key",
            ),
            (MessageId::ShortcutChooseAnotherKey, "Choose another key"),
            (MessageId::ShortcutFileFilter, "Keyboard shortcuts"),
            (MessageId::StatusShortcutsImported, "Imported the shortcuts"),
        ];
        for (id, expected) in cases {
            assert_eq!(localization.text(id), expected, "{}", id.as_str());
        }
    }

    #[test]
    fn shell_settings_theme_metadata_dynamic_messages_preserve_the_exact_english_output() {
        let localization = crate::localization::Localizer::bootstrap();
        let text_arg = |id: MessageId, name: &str, value: &str| {
            let args = MessageArgs::new().with(name, value);
            localization.format(id, &args)
        };
        assert_eq!(
            text_arg(MessageId::SectionResetHint, "name", "Title"),
            "Undo the changes in Title"
        );
        assert_eq!(
            text_arg(MessageId::ThemeResetHint, "name", "Studio Pro"),
            "Go back to “Studio Pro”"
        );
        assert_eq!(
            text_arg(MessageId::ThemeUpdateHint, "name", "Mine"),
            "Save the current look in “Mine”"
        );
        assert_eq!(
            text_arg(MessageId::StatusThemeSaved, "name", "Mine"),
            "Saved the theme “Mine”"
        );
        assert_eq!(
            text_arg(MessageId::StatusThemeRenamed, "name", "Mine"),
            "Renamed the theme to “Mine”"
        );
        assert_eq!(
            text_arg(MessageId::StatusThemeDeleted, "name", "Mine"),
            "Deleted the theme “Mine”"
        );
        assert_eq!(
            text_arg(MessageId::StatusThemeImported, "name", "Mine"),
            "Imported the theme “Mine”"
        );
        assert_eq!(
            text_arg(MessageId::StatusThemeExported, "path", "/tmp/Mine.lumtheme"),
            "Exported to /tmp/Mine.lumtheme"
        );
        assert_eq!(
            text_arg(
                MessageId::ErrorThemesSave,
                TECHNICAL_DETAILS,
                "disk failure"
            ),
            "Failed to save the themes: disk failure"
        );
        assert_eq!(
            text_arg(
                MessageId::ErrorThemeExport,
                TECHNICAL_DETAILS,
                "disk failure"
            ),
            "Failed to export the theme: disk failure"
        );
        assert_eq!(
            text_arg(
                MessageId::ErrorThemeImport,
                TECHNICAL_DETAILS,
                "disk failure"
            ),
            "Failed to import the theme: disk failure"
        );
        assert_eq!(
            text_arg(MessageId::ThemeTextSizeValue, "size", "100"),
            "100 %"
        );
        assert_eq!(
            text_arg(MessageId::ThemeTextSizeShortcut, "key", "Ctrl"),
            "Or press Ctrl with +, −, or 0"
        );
        assert_eq!(
            text_arg(MessageId::ThemeContrastRatio, "ratio", "4.5"),
            "4.5 to 1"
        );
        assert_eq!(
            text_arg(
                MessageId::CustomFieldNotUsedFromSource,
                "source",
                "com.example"
            ),
            "Not used, from com.example"
        );
        assert_eq!(
            text_arg(MessageId::CollaborationNameErrorTooLong, "max", "128"),
            "Invalid comment: a comment author cannot exceed 128 characters"
        );
    }

    #[test]
    fn shell_settings_shortcut_dynamic_messages_preserve_the_exact_english_output() {
        let localization = crate::localization::Localizer::bootstrap();
        let text_arg = |id: MessageId, name: &str, value: &str| {
            let args = MessageArgs::new().with(name, value);
            localization.format(id, &args)
        };
        assert_eq!(
            text_arg(MessageId::ShortcutContext, "context", "everywhere"),
            ""
        );
        assert_eq!(
            text_arg(MessageId::ShortcutContext, "context", "library"),
            "in Library"
        );
        assert_eq!(
            text_arg(MessageId::ShortcutContext, "context", "develop"),
            "in Develop"
        );
        assert_eq!(
            text_arg(MessageId::ShortcutConflictAlsoUsed, "names", "“Crop tool”"),
            "Also used for “Crop tool”"
        );
        assert_eq!(
            text_arg(MessageId::ShortcutConflictTakeHint, "names", "“Crop tool”"),
            "Then there is no key for “Crop tool”"
        );
        assert_eq!(
            text_arg(MessageId::ShortcutConflictTake, "action", "Grid"),
            "Use it for “Grid”"
        );
        assert_eq!(
            text_arg(MessageId::ShortcutListOne, "name", "Crop tool"),
            "“Crop tool”"
        );
        assert_eq!(
            text_arg(
                MessageId::StatusShortcutsExported,
                "path",
                "/tmp/shortcuts.json"
            ),
            "Exported to /tmp/shortcuts.json"
        );
        assert_eq!(
            text_arg(
                MessageId::ErrorShortcutsExport,
                TECHNICAL_DETAILS,
                "disk failure"
            ),
            "Failed to export the shortcuts: disk failure"
        );
        assert_eq!(
            text_arg(
                MessageId::ErrorShortcutsImport,
                TECHNICAL_DETAILS,
                "disk failure"
            ),
            "Failed to import the shortcuts: disk failure"
        );

        let args = MessageArgs::new()
            .with("binding", "C")
            .with("names", "“Crop tool” and “Compare two photos”");
        assert_eq!(
            localization.format(MessageId::ShortcutConflictDescription, &args),
            "C is already used for “Crop tool” and “Compare two photos”."
        );
        let args = MessageArgs::new()
            .with("first", "Crop tool")
            .with("second", "Compare two photos");
        assert_eq!(
            localization.format(MessageId::ShortcutListTwo, &args),
            "“Crop tool” and “Compare two photos”"
        );
        let args = MessageArgs::new()
            .with("first", "Crop tool")
            .with("rest", "“Compare two photos” and “Undo”");
        assert_eq!(
            localization.format(MessageId::ShortcutListMany, &args),
            "“Crop tool” and “Compare two photos” and “Undo”"
        );
        for (count, expected) in [
            (1_usize, "1 photo, from com.example"),
            (2_usize, "2 photos, from com.example"),
            (1000_usize, "1000 photos, from com.example"),
        ] {
            let args = MessageArgs::new()
                .with("count", count)
                .with("source", "com.example");
            assert_eq!(
                localization.format(MessageId::CustomFieldUsedFromSource, &args),
                expected
            );
        }
    }

    #[test]
    fn hub_settings_static_messages_preserve_the_exact_english_output() {
        let localization = crate::localization::Localizer::bootstrap();
        let cases = [
            (MessageId::HubSettingsTitle, "Lumenark Hub"),
            (
                MessageId::HubSettingsDescription,
                "A server that you or somebody you know runs, for galleries and shared projects. Lumenark works fully without it.",
            ),
            (MessageId::HubSettingsToggle, "Use a Lumenark Hub"),
            (MessageId::HubStatusWaiting, "Waiting for the Hub…"),
            (MessageId::HubFieldServer, "Server"),
            (MessageId::HubFieldPort, "Port"),
            (
                MessageId::HubAddressHttpsHint,
                "Lumenark connects with HTTPS. Leave the port empty if you do not know it.",
            ),
            (MessageId::HubButtonConnect, "Connect"),
            (MessageId::HubSetupKindFirst, "The Hub is new"),
            (MessageId::HubSetupKindAdd, "I have another computer"),
            (MessageId::HubSetupKindJoin, "I was invited"),
            (MessageId::HubSetupKindRecover, "I lost my computers"),
            (
                MessageId::HubSetupDescFirst,
                "This becomes the first computer of the Hub. You get a recovery code that you need to keep in a safe place.",
            ),
            (
                MessageId::HubSetupDescAdd,
                "Open this page on a computer that is connected already, choose “Add a computer”, and enter the code here. This computer then gets all of your rights.",
            ),
            (
                MessageId::HubSetupDescJoin,
                "Enter the code that somebody gave you for their project. Codes work once, and for 15 minutes.",
            ),
            (
                MessageId::HubSetupDescRecover,
                "Enter your recovery code. All your other computers lose their access. The code only works once, and you get a new one.",
            ),
            (MessageId::HubFieldRecoveryCode, "Recovery code"),
            (MessageId::HubFieldCode, "Code"),
            (MessageId::HubFieldComputerName, "Name of this computer"),
            (MessageId::HubFieldYourName, "Your name"),
            (MessageId::HubFieldYourNameHint, "Others see it"),
            (MessageId::HubButtonSetUp, "Set up the Hub"),
            (MessageId::HubButtonConnectComputer, "Connect this computer"),
            (MessageId::HubButtonJoinProject, "Join the project"),
            (MessageId::HubButtonRecover, "Recover access"),
            (MessageId::HubButtonChangeServer, "Change…"),
            (
                MessageId::HubGuestDescription,
                "This Hub belongs to somebody else. You can take part in their projects, but not share your own or publish galleries.",
            ),
            (MessageId::HubComputersGuest, "Your computers with access:"),
            (MessageId::HubComputersOwner, "Computers with access:"),
            (MessageId::HubComputerThis, "This computer"),
            (
                MessageId::HubWarningLostCode,
                "You have no recovery code that works, because the answer of the Hub with it was lost. Create a new one, so that you do not lose your access.",
            ),
            (MessageId::HubButtonAddComputer, "Add a computer"),
            (
                MessageId::HubButtonAddComputerHint,
                "For another person, share a project and invite them there",
            ),
            (MessageId::HubButtonNewRecoveryCode, "New recovery code…"),
            (
                MessageId::HubButtonNewRecoveryCodeHint,
                "If you do not find yours, or somebody else has seen it",
            ),
            (MessageId::HubButtonDisconnect, "Disconnect this computer"),
            (
                MessageId::HubButtonDisconnectLocal,
                "Disconnect without telling the Hub",
            ),
            (
                MessageId::HubButtonDisconnectLocalHint,
                "Deletes the key from this computer. The Hub still lists the computer until you remove it on another one",
            ),
            (
                MessageId::HubPairingCodeLabel,
                "Enter this code on the other computer:",
            ),
            (
                MessageId::HubPairingCodeWarning,
                "Only for your own computers: whoever has this code gets all of your rights.",
            ),
            (
                MessageId::HubQuestionRemoveText,
                "It loses its access to the Hub immediately. Its photos and edits stay on it.",
            ),
            (
                MessageId::HubQuestionDisconnectTitle,
                "Disconnect this computer?",
            ),
            (
                MessageId::HubQuestionChangeServerTitle,
                "Change the server?",
            ),
            (
                MessageId::HubQuestionChangeServerText,
                "Another server needs its own setup, and shared projects stop syncing. This computer keeps its access to the current one. If you do not want that, disconnect it first.",
            ),
            (
                MessageId::HubQuestionNewRecoveryCodeTitle,
                "Create a new recovery code?",
            ),
            (
                MessageId::HubQuestionNewRecoveryCodeText,
                "The one that you have now stops working immediately. All computers keep their access.",
            ),
            (MessageId::HubButtonDisconnectConfirm, "Disconnect"),
            (MessageId::HubButtonCreateConfirm, "Create"),
            (MessageId::HubRecoveryCodeTitle, "Save your recovery code"),
            (
                MessageId::HubRecoveryCodeDescription,
                "If you ever lose all your computers, this code is the only way back to your Hub. Earlier ones do not work any more. It is not shown again, and Lumenark does not store it.",
            ),
            (
                MessageId::HubRecoveryCodeSavedToggle,
                "I saved the code in a safe place",
            ),
            (MessageId::HubButtonDone, "Done"),
            (
                MessageId::HubStatusDisconnected,
                "This computer is disconnected from the Hub",
            ),
            (
                MessageId::HubStatusDisconnectedRemoval,
                "Disconnected. Remove this computer from the list on another one as well",
            ),
            (
                MessageId::HubStatusConnectedSuccess,
                "This computer is connected to the Hub",
            ),
            (
                MessageId::HubProblemKeyRefusedAccessLost,
                "The Hub does not accept the key of this computer any more. Connect it again. Your photos and edits are still here",
            ),
        ];
        for (id, expected) in cases {
            assert_eq!(localization.text(id), expected, "{}", id.as_str());
        }
    }

    #[test]
    fn hub_settings_dynamic_messages_preserve_the_exact_english_output() {
        let localization = crate::localization::Localizer::bootstrap();
        let text_arg = |id: MessageId, name: &str, value: &str| {
            let args = MessageArgs::new().with(name, value);
            localization.format(id, &args)
        };
        assert_eq!(
            text_arg(MessageId::HubSetupFound, "version", "0.1.1"),
            "✔ Found Hub 0.1.1. How do you want to connect this computer?"
        );
        assert_eq!(
            text_arg(
                MessageId::HubConnectedServer,
                "server",
                "https://hub.example.com"
            ),
            "Server: https://hub.example.com"
        );
        assert_eq!(
            text_arg(MessageId::HubStatusConnected, "version", "0.1.1"),
            "✔ Connected, version 0.1.1"
        );
        assert_eq!(
            text_arg(MessageId::HubComputerSince, "date", "2026-12-29"),
            "since 2026-12-29"
        );
        assert_eq!(
            text_arg(MessageId::HubPairingCodeExpiry, "minutes", "10"),
            "It works once, and for 10 more minutes."
        );
        assert_eq!(
            text_arg(MessageId::HubQuestionRemoveTitle, "name", "Office"),
            "Remove “Office”?"
        );

        // The disconnect question owns the conditional sentence and its space.
        let args = MessageArgs::new().with("only-kind", "only");
        assert_eq!(
            localization.format(MessageId::HubQuestionDisconnectText, &args),
            "This computer loses its access to the Hub. Your photos and edits stay here. It is the only computer with access, so you can only get back with the recovery code."
        );
        let args = MessageArgs::new().with("only-kind", "other");
        assert_eq!(
            localization.format(MessageId::HubQuestionDisconnectText, &args),
            "This computer loses its access to the Hub. Your photos and edits stay here."
        );

        // Problem wrappers compose through complete Fluent messages.
        assert_eq!(
            text_arg(MessageId::HubProblemUncertainSetup, "problem", "Timeout"),
            "Timeout. It may have worked anyway, so try again"
        );
        assert_eq!(
            text_arg(MessageId::HubProblemNameNotSaved, "problem", "Offline"),
            "The Hub did not get your name. Save it again. Offline"
        );
    }

    #[test]
    fn hub_error_messages_preserve_the_exact_english_output() {
        let localization = crate::localization::Localizer::bootstrap();

        // Simple variants without payloads.
        let simple = [
            (
                MessageId::HubErrorKeyRefused,
                "The Hub does not accept the key of this computer any more. Connect it again",
            ),
            (
                MessageId::HubErrorAlreadySetUp,
                "This Hub is already set up. Add this computer with a code from a connected one",
            ),
            (
                MessageId::HubErrorInvalidCode,
                "The code is wrong, was used, or has expired. Ask for a new one",
            ),
            (
                MessageId::HubErrorNotAllowed,
                "You do not have the permission to do this. Ask the owner of the Hub",
            ),
            (
                MessageId::HubErrorNeedsHttps,
                "The Hub does not accept connections without HTTPS",
            ),
            (
                MessageId::HubErrorNotFound,
                "The Hub does not have this any more",
            ),
            (
                MessageId::HubErrorAccessEnded,
                "You have no access to this project any more",
            ),
            (
                MessageId::HubErrorNotReady,
                "The file is not in the Hub yet",
            ),
            (
                MessageId::HubErrorTooLarge,
                "The Hub does not accept files of this size",
            ),
        ];
        for (id, expected) in simple {
            assert_eq!(localization.text(id), expected, "{}", id.as_str());
        }

        // Variants with raw payload arguments.
        let text_arg = |id: MessageId, name: &str, value: &str| {
            let args = MessageArgs::new().with(name, value);
            localization.format(id, &args)
        };
        assert_eq!(
            text_arg(
                MessageId::HubErrorNotAHub,
                "server",
                "https://hub.example.com"
            ),
            "There is no Lumenark Hub at https://hub.example.com. Check the address and the port"
        );
        assert_eq!(
            text_arg(MessageId::HubErrorHubIsNewer, "version", "0.2.0"),
            "This Hub is too new for this version of Lumenark. Update Lumenark (Hub 0.2.0)"
        );
        assert_eq!(
            text_arg(MessageId::HubErrorHubIsOlder, "version", "0.1.0"),
            "This Hub is too old for this version of Lumenark. Update the Hub (Hub 0.1.0)"
        );
        assert_eq!(
            text_arg(MessageId::HubErrorBusy, "seconds", "60"),
            "The Hub got too many requests. Try again in 60 seconds"
        );
        assert_eq!(
            text_arg(MessageId::HubErrorRefused, TECHNICAL_DETAILS, "bad code"),
            "The Hub could not do this: bad code"
        );
        assert_eq!(
            text_arg(MessageId::HubErrorHub, TECHNICAL_DETAILS, "database error"),
            "The Hub has a problem: database error"
        );
        assert_eq!(
            text_arg(
                MessageId::HubErrorLocal,
                TECHNICAL_DETAILS,
                "keychain locked"
            ),
            "keychain locked"
        );
    }

    #[test]
    fn hub_error_select_messages_preserve_the_exact_english_output() {
        let localization = crate::localization::Localizer::bootstrap();

        // Address problems: every stable key maps to its exact English text.
        let address_cases = [
            ("empty", "", "", "Enter the address of the server"),
            (
                "invalid",
                "two words",
                "",
                "“two words” is not the address of a server",
            ),
            (
                "has-credentials",
                "",
                "",
                "The address must not contain a user name or password",
            ),
            (
                "has-extra",
                "",
                "hub.example.com",
                "Enter only the server, like hub.example.com, without what comes after it",
            ),
            (
                "needs-https",
                "",
                "",
                "Lumenark only connects with HTTPS, because others in the network could read the key otherwise. The Hub needs a certificate",
            ),
            ("invalid-port", "", "", "The port must be from 1 to 65535"),
        ];
        for (kind, server, host, expected) in address_cases {
            let args = MessageArgs::new()
                .with("kind", kind)
                .with("server", server)
                .with("host", host);
            assert_eq!(
                localization.format(MessageId::HubErrorAddress, &args),
                expected,
                "kind={kind}"
            );
        }

        // Connection problems: every stable key maps to its exact English text.
        let connection_cases = [
            (
                "disconnected",
                "https://hub.example.com",
                "",
                "https://hub.example.com has ended the connection",
            ),
            (
                "certificate",
                "https://hub.example.com",
                "",
                "This computer does not trust the certificate of https://hub.example.com. Install the certificate in the operating system, or check the address",
            ),
            (
                "timeout",
                "https://hub.example.com",
                "",
                "https://hub.example.com did not answer in time",
            ),
            (
                "unreachable",
                "https://hub.example.com",
                "",
                "https://hub.example.com cannot be reached. Check the address and the connection",
            ),
            ("raw", "", "Offline", "Offline"),
        ];
        for (kind, server, details, expected) in connection_cases {
            let args = MessageArgs::new()
                .with("kind", kind)
                .with("server", server)
                .with(TECHNICAL_DETAILS, details);
            assert_eq!(
                localization.format(MessageId::HubErrorConnection, &args),
                expected,
                "kind={kind}"
            );
        }
    }
}
