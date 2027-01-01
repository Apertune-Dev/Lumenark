# lumenark: tag = ta
# lumenark: autonym = தமிழ்
# lumenark: script = Taml
# lumenark: direction = ltr
# lumenark: origin = ai-assisted
# lumenark: review = unreviewed
# lumenark: technical = validated

# The main window title. The product name is not translated.
main-window-title = Lumenark

# The main window title of a development build, which uses its own catalog and
# settings. The suffix tells development builds apart.
main-window-title-development = Lumenark (மேம்பாடு)

# The title of the app-owned startup error dialog. Native buttons and window
# chrome follow the operating system, not this catalog.
startup-error-title = Lumenark

# The message wrapper of the app-owned startup error dialog.
# { $technical-details } is the raw, untranslated diagnostic of the operating
# system or a library. It is identified as technical details and is never
# claimed as translated.
startup-error-description = Lumenark மூட வேண்டியதாயிற்று: { $technical-details }

# Application shell and status foundation. Product names, credit names,
# license identifiers, URLs, paths, and raw diagnostics are not translated.
status-ready = தயார்
# { $technical-details } is why the graphics card cannot be used.
status-uses-cpu = மெதுவான CPU ரெண்டரர் பயன்படுத்தப்படுகிறது ({ $technical-details })
status-without-effect = “{ $name }” விளைவைப் பயன்படுத்த முடியவில்லை: { $technical-details }
error-folder-open = கோப்புறையைத் திறக்க முடியவில்லை: { $technical-details }
status-with-technical-details = { $status } — { $technical-details }
app-version = பதிப்பு { $version }
settings-label = அமைப்புகள்
shortcut-hint = { $action } ({ $shortcut })
menu-settings = அமைப்புகள்…
menu-plugins = செருகிகள்…
menu-galleries = காட்சியகங்கள்…
menu-shared-projects = பகிரப்பட்ட திட்டங்கள்…
menu-import-history = இறக்குமதி வரலாறு…
menu-assistant-changes = உதவியாளர்களின் மாற்றங்கள்…
menu-catalog-backup = பட்டியல் காப்புப்பிரதி…
menu-about = பற்றி…
menu-exit = வெளியேறு
menu-tooltip = பட்டி
module-library = நூலகம்
module-develop = மேம்பாடு
module-export = ஏற்றுமதி
module-print = அச்சிடு
module-export-hint-library = முதலில் ஏற்றுமதி செய்ய வேண்டிய புகைப்படங்களைத் தேர்ந்தெடுக்கவும்
module-export-hint-photo = முதலில் ஒரு புகைப்படத்தைத் திறக்கவும்
about-title = Lumenark பற்றி
about-credits = பங்களிப்புகள்
about-license = உரிமம்:
about-home-page = முகப்புப் பக்கம்
device-lost-saved = வரைகலை அட்டை பதிலளிப்பதை நிறுத்திவிட்டது, எனவே Lumenark மூடப்பட வேண்டும். உங்கள் திருத்தங்கள் சேமிக்கப்பட்டுள்ளன. Lumenark-ஐ மீண்டும் தொடங்கவும்.
device-lost-unsaved = வரைகலை அட்டை பதிலளிப்பதை நிறுத்திவிட்டது, எனவே Lumenark மூடப்பட வேண்டும். உங்கள் சமீபத்திய திருத்தங்களைச் சேமிக்க முடியவில்லை. Lumenark-ஐ மீண்டும் தொடங்கவும்.
exit-save-error = உங்கள் சமீபத்திய திருத்தங்களைச் சேமிக்க முடியவில்லை: { $technical-details }
status-photo-count = { $count ->
    [one] { $count } புகைப்படம்
   *[other] { $count } புகைப்படங்கள்
}
status-video-opened = வீடியோ இயல்புநிலை பிளேயரில் திறக்கப்பட்டுள்ளது
error-video-play = வீடியோவை இயக்க முடியவில்லை: { $technical-details }
error-thumbnail-create = சிறுபடத்தை உருவாக்க முடியவில்லை: { $technical-details }
error-catalog-read = பட்டியலைப் படிக்க முடியவில்லை: { $technical-details }
status-other-edits = { $author } இந்தப் புகைப்படத்தையும் திருத்தியுள்ளார். அந்தத் திருத்தங்கள் வரலாற்றில் உள்ளன
status-other-edits-assistant = ஒரு உதவியாளர் இந்தப் புகைப்படத்தையும் திருத்தியுள்ளார். அந்தத் திருத்தங்கள் வரலாற்றில் உள்ளன
status-edits-saved-again = திருத்தங்கள் மீண்டும் சேமிக்கப்படுகின்றன
error-edits-save-retry = திருத்தங்களைச் சேமிக்க முடியவில்லை, மீண்டும் முயற்சிக்கிறது: { $technical-details }
status-shared-photo-read-only = பகிரப்பட்ட திட்டத்தின் இந்தப் புகைப்படத்தை நீங்கள் திருத்த முடியாது. அதைத் திருத்த மெய்நிகர் நகலை உருவாக்கவும்
error-edits-read = திருத்தங்களைப் படிக்க முடியவில்லை: { $technical-details }
error-soft-proof = சாஃப்ட் ப்ரூஃப் முடக்கப்பட்டுள்ளது: { $technical-details }

# A damaged library. Paths and raw diagnostics are values.
recovery-checking = நூலகத்தைச் சரிபார்க்கிறது…
recovery-repairing = நூலகத்தைச் சரிசெய்கிறது. இதற்கு சில நிமிடங்கள் ஆகலாம்…
recovery-replacing = நூலகத்தைத் திறக்கிறது…
# { $kind } is a stable structured-kind key from BackupErrorInfo. The raw
# branch is an unstructured diagnostic and remains verbatim technical details.
# Every branch keeps the legacy "Details: " wrapper byte-identical.
recovery-reason = { $kind ->
    [restore-from-itself] Details: இந்த கோப்பே பட்டியலாகும். ஒரு காப்புப்பிரதியைத் தேர்ந்தெடுக்கவும்
    [backup-missing] Details: காப்புப்பிரதி காணாமல் போய்விட்டது: { $path }
    [damaged-copy] Details: நகல் அசல் கோப்பிலிருந்து வேறுபடுகிறது
    [catalog-unsupported-version] Details: பட்டியல் வடிவப் பதிப்பு { $found }, ஆதரிக்கப்படும் பதிப்பு { $supported }-ஐ விட புதியதாக உள்ளது
    [catalog-not-found] Details: பட்டியல் இந்தப் பாதையில் கண்டறியப்படவில்லை: { $path }
    [catalog-in-use] Details: பட்டியல் பயன்பாட்டில் உள்ளது
    [catalog-damaged] Details: பட்டியல் சேதமடைந்துள்ளது: { $technical-details }
   *[raw] Details: { $technical-details }
}
recovery-damaged-title = உங்கள் நூலகம் சேதமடைந்துள்ளது
recovery-damaged-text = உங்கள் நூலகம் மற்றும் திருத்தங்கள் உள்ள கோப்பின் ஒரு பகுதியைப் படிக்க முடியவில்லை. உங்கள் புகைப்படங்கள் பாதிக்கப்படவில்லை. Lumenark அதைச் சரிசெய்ய முயற்சிக்கலாம், மேலும் சேதமடைந்த கோப்பை வைத்திருக்கும்.
recovery-damaged-open = சரிசெய்யாமல் தொடரலாம், ஆனால் புகைப்படங்கள் காணாமல் போகலாம், சேதம் மோசமாகலாம், இப்போது நீங்கள் மாற்றுவது இழக்கப்படலாம்.
recovery-wait = அதைச் சரிசெய்ய, இறக்குமதிகள், ஏற்றுமதிகள் மற்றும் பிற பணிகள் முடியும் வரை காத்திருக்கவும்.
recovery-repair = சரிசெய்ய முயற்சிக்கவும்
recovery-show-backups = காப்புப்பிரதிகளைக் காட்டு…
recovery-not-now = இப்போது வேண்டாம்
recovery-close = Lumenark-ஐ மூடு
recovery-try-again = மீண்டும் முயற்சிக்கவும்
recovery-incomplete-title = நூலகத்தை பகுதியாக மட்டுமே சரிசெய்ய முடியும்
recovery-saved-photos = { $count ->
    [one] { $count } புகைப்படத்தைச் சேமிக்க முடியும்.
   *[other] { $count } புகைப்படங்களைச் சேமிக்க முடியும்.
}
recovery-lost-photos = { $count ->
    [one] குறைந்தது { $count } புகைப்படம் நூலகத்திலிருந்து இழக்கப்பட்டுள்ளது. அதன் கோப்பு பாதிக்கப்படவில்லை, நீங்கள் அதை மீண்டும் இறக்குமதி செய்யலாம்.
   *[other] குறைந்தது { $count } புகைப்படங்கள் நூலகத்திலிருந்து இழக்கப்பட்டுள்ளன. அவற்றின் கோப்புகள் பாதிக்கப்படவில்லை, நீங்கள் அவற்றை மீண்டும் இறக்குமதி செய்யலாம்.
}
recovery-lost-edits = { $count ->
    [one] { $count } புகைப்படம் முந்தைய திருத்தங்களுக்குத் திரும்பச் செல்கிறது, அல்லது எதுவும் இல்லை.
   *[other] { $count } புகைப்படங்கள் முந்தைய திருத்தங்களுக்குத் திரும்பச் செல்கின்றன, அல்லது எதுவும் இல்லை.
}
recovery-lost-others = { $count ->
    [one] குறைந்தது { $count } பிற பதிவு இழக்கப்பட்டுள்ளது, அதாவது வரலாற்றின் ஒரு படி, ஒரு கோப்புறை அல்லது ஒரு திறவுச்சொல் போன்றவை.
   *[other] குறைந்தது { $count } பிற பதிவுகள் இழக்கப்பட்டுள்ளன, அதாவது வரலாற்றின் படிகள், கோப்புறைகள் அல்லது திறவுச்சொற்கள் போன்றவை.
}
recovery-left-projects = பகிரப்பட்ட திட்டங்கள் துண்டிக்கப்பட்டுள்ளன, எனவே மற்றவர்களுக்கு எதுவும் நீக்கப்படாது. நீங்கள் அவற்றில் மீண்டும் சேரலாம்.
recovery-lost-files = இழந்த புகைப்படங்களின் கோப்புகள்
recovery-copy-files = பட்டியலை நகலெடு
recovery-backup = சமீபத்திய நல்ல காப்புப்பிரதி { $time } இருந்து, உடன் { $count ->
    [one] { $count } புகைப்படம்.
   *[other] { $count } புகைப்படங்கள்.
}
recovery-no-backup = காப்புப்பிரதி கோப்புறையில் நல்ல காப்புப்பிரதி எதுவும் இல்லை.
recovery-kept = நீங்கள் எதைத் தேர்ந்தெடுத்தாலும், சேதமடைந்த கோப்பு வைக்கப்படும்.
recovery-use-repaired = சரிசெய்யப்பட்ட நூலகத்தைப் பயன்படுத்து
recovery-restore = இந்த காப்புப்பிரதியை மீட்டெடு
recovery-failed-title = நூலகத்தைச் சரிசெய்ய முடியவில்லை
recovery-empty = வெற்று நூலகத்துடன் தொடங்கு…
recovery-empty-title = வெற்று நூலகத்துடன் தொடங்கவா?
recovery-empty-text = புகைப்படங்கள் அவற்றின் இடத்திலேயே இருக்கும், நீங்கள் அவற்றை மீண்டும் இறக்குமதி செய்யலாம். புதிய நூலகத்தில் உங்கள் திருத்தங்கள், மதிப்பீடுகள், கோப்புறைகள் மற்றும் திறவுச்சொற்கள் இருக்காது. சேதமடைந்த கோப்பு வைக்கப்படும்.
recovery-empty-accept = வெறுமையாகத் தொடங்கு
recovery-status-repaired = நூலகம் சரிசெய்யப்பட்டது, எந்த இழப்பும் கண்டறியப்படவில்லை. இதில் { $count ->
    [one] { $count } புகைப்படம் உள்ளது.
   *[other] { $count } புகைப்படங்கள் உள்ளன.
} சேதமடைந்த கோப்பு { $path } என்ற பெயரில் வைக்கப்பட்டுள்ளது
recovery-status-replaced = நூலகம் தயாராக உள்ளது. சேதமடைந்த கோப்பு { $path } என்ற பெயரில் வைக்கப்பட்டுள்ளது

# Settings window, language selector, and literals owned by settings/window.rs.
# Text inside child settings pages is migrated with those pages.
settings-window-title = அமைப்புகள்
settings-page-general = பொது
settings-page-appearance = தோற்றம்
settings-page-import = இறக்குமதி
settings-page-metadata = மெட்டாடேட்டா
settings-page-collaboration = ஒத்துழைப்பு
settings-page-color = திரை மற்றும் அச்சு
settings-page-pen = பேனா மற்றும் டேப்லெட்
settings-page-export = ஏற்றுமதி
settings-page-codecs = கோடெக்குகள்

# Codec settings. Provider/library names and versions stay raw at call sites.
# Availability and operation use stable domain keys.
codec-availability = { $status ->
    [built-in] உள்ளமைந்தவை
    [installed] நிறுவப்பட்டவை
    [fallback] இணக்க மாற்று
    [not-offered] வழங்கப்படவில்லை
   *[missing] இல்லை
}
codec-operation = { $operation ->
    [opening] திறக்கிறது
   *[exporting] ஏற்றுமதி செய்கிறது
}
codec-provider-built-in = உள்ளமைந்தவை
codec-provider-original-file-copy = அசல் கோப்பு நகல்
# { $provider } is a raw technical library name, never translated.
codec-provider-bundled = தொகுக்கப்பட்ட { $provider }
# This registry hint was historically the same bytes on every OS. Do not
# substitute the Library's intentionally OS-specific HEIC guidance.
codec-missing-heic-registry = HEIC புகைப்படங்களுக்கு HEVC-க்கான டிகோடருடன் libheif தேவை. Fedora-வில், RPM Fusion-இலிருந்து libheif-freeworld-ஐ நிறுவவும்; Ubuntu மற்றும் Debian-இல், libheif1 மற்றும் libheif-plugin-libde265. பிறகு பயன்பாட்டை மீண்டும் தொடங்கவும்
# Known non-missing capability details. Missing guidance reuses the shared
# LibraryMissingCodec messages and their stable MissingCodecKind mapping.
codec-detail = { $detail ->
    [always-available] எப்போதும் கிடைக்கும்
    [installed] நிறுவப்பட்டது
    [jxl-installed] நிறுவப்பட்டது. அனிமேஷன், CMYK மற்றும் ஸ்பாட் வண்ணங்கள் ஆதரிக்கப்படவில்லை
    [avif-installed] நிறுவப்பட்டது. 10-பிட் HDR ஏற்றுமதி தொகுக்கப்பட்ட என்கோடரைப் பயன்படுத்துகிறது
    [avif-fallback] இணக்க மாற்று: கணினி AV1 என்கோடர் எதுவும் கண்டறியப்படவில்லை. 10-பிட் HDR ஏற்றுமதி எப்போதும் தொகுக்கப்பட்ட என்கோடரைப் பயன்படுத்துகிறது
    [dng-copy] DNG ஏற்றுமதி அசல் கோப்பை நகலெடுக்கிறது
    [not-offered] இந்தச் செயல் வழங்கப்படவில்லை
    [jxl-export-not-offered] JPEG XL ஏற்றுமதி வழங்கப்படவில்லை
    [heic-export-not-offered] HEIC ஏற்றுமதி வழங்கப்படவில்லை
    [raw-export-not-offered] RAW ஏற்றுமதி வழங்கப்படவில்லை; JPEG, PNG, TIFF, WebP அல்லது AVIF-க்கு ஏற்றுமதி செய்யவும்
    [video-opening-not-offered] வீடியோக்கள் புகைப்படங்களுக்கு அருகில் வைக்கப்படும்; பிற நிரல்கள் அவற்றை இயக்கும்
   *[video-export-not-offered] வீடியோ ஏற்றுமதி வழங்கப்படவில்லை
}
codec-format-video = வீடியோ
# The legacy English description contains literal backslash-n sequences, not
# newline characters. The Fluent string literals preserve those exact bytes.
codec-settings-description = JPEG, PNG, TIFF மற்றும் RAW புகைப்படங்கள் உள்ளமைந்தவை. HEIC, AVIF, WebP மற்றும் JPEG XL இந்த கணினியில் நிறுவப்பட்டுள்ள கோடெக் நூலகங்களைப் பயன்படுத்துகின்றன, எனவே என்ன திறக்கப்படும் என்பது என்ன நிறுவப்பட்டுள்ளது என்பதைப் பொறுத்தது. Apple ProRAW-க்கு அதன் சொந்த JPEG XL டிகோடர் Lumenark-க்குள் உள்ளது, அதற்கு libjxl தேவையில்லை. ஒரு கோடெக்கை நிறுவிய பிறகு, மீண்டும் ஸ்கேன் செய்யவும்.
codec-settings-rescan = மீண்டும் ஸ்கேன் செய்
codec-settings-rescan-hint = கோடெக் நூலகங்களை மீண்டும் ஏற்றவும், எடுத்துக்காட்டாக ஒன்றைப் நிறுவிய பிறகு
codec-settings-rescan-status = கோடெக் நூலகங்கள் மீண்டும் ஸ்கேன் செய்யப்பட்டன
codec-settings-format-header = வடிவம்
codec-settings-operation-header = செயல்
codec-settings-status-header = நிலை
codec-settings-provider-header = வழங்குநர் மற்றும் வழிகாட்டுதல்
settings-page-backup = காப்புப்பிரதி
settings-page-ai = AI
settings-page-plugins = செருகிகள்
settings-page-shortcuts = குறுக்குவழிகள்
settings-metadata-creator = உருவாக்குநர் மற்றும் பதிப்புரிமை
settings-metadata-custom-fields = தனிப்பயன் புலங்கள்
settings-metadata-custom-templates = தனிப்பயன் புலங்களுக்கான வார்ப்புருக்கள்
settings-metadata-sidecars = XMP துணைக்கோப்புகள்
settings-color-screen = திரையின் வண்ணங்கள்
settings-color-hdr = உயர் இயங்கு வரம்பு
settings-color-soft-proof = சாஃப்ட் ப்ரூஃப்
settings-export-defaults-hint = இவை ஏற்றுமதியில் உள்ள அதே தேர்வுகள். ஒரு முன்னமைவு இல்லாமல் ஏற்றுமதி செய்யப்படும் ஒவ்வொரு புகைப்படத்திற்கும் அவை பயன்படுத்தப்படும்.
language-title = மொழி
language-system-default = கணினி இயல்புநிலை
catalog-label-source = { $autonym } · மூலம்
catalog-label-ai-draft = { $autonym } · AI வரைவு
catalog-label-ai-assisted-reviewed = { $autonym } · AI-உதவியுடன் · மதிப்பாய்வு செய்யப்பட்டது
catalog-label-unreviewed = { $autonym } · மதிப்பாய்வு செய்யப்படாதது
catalog-label-reviewed = { $autonym } · மதிப்பாய்வு செய்யப்பட்டது
language-catalog-not-loaded = “{ $requested }” பட்டியலை ஏற்ற முடியவில்லை.
language-explicit-fallback = “{ $requested }” கிடைக்கவில்லை; { $active-name } ({ $active-tag }) பயன்படுத்தப்படுகிறது.
language-explicit-matched = “{ $requested }” என்பது { $active-name } ({ $active-tag }) உடன் பொருந்துகிறது.
language-system-fallback = கணினி மொழியுடன் பொருந்தும் நிறுவப்பட்ட பட்டியல் எதுவும் இல்லை; { $active-name } ({ $active-tag }) பயன்படுத்தப்படுகிறது.
# The button opens the folder where users put language files.
language-open-folder = மொழி கோப்புறையைத் திற
language-open-folder-hint = ஒரு மொழியைச் சேர்க்க அல்லது திருத்த, மொழி கோப்புகளை (.ftl) இந்த கோப்புறையில் இடவும், பிறகு மொழியை மீண்டும் தேர்ந்தெடுக்கவும்
language-progress = { $total } உரைகளில் { $translated } மொழிபெயர்க்கப்பட்டுள்ளன. மற்றவற்றுக்கு ஆங்கிலம் பயன்படுத்தப்படும்.
# { $file } is the name of a language file, and { $technical-details } the untranslated reason.
language-file-broken = “{ $file }”-ஐப் பயன்படுத்த முடியவில்லை: { $technical-details }
language-file-says-english = “{ $file }” இன்னும் தான் ஆங்கிலம் என்று கூறுகிறது. அதன் மேலே “# lumenark:” என்று தொடங்கும் வரிகளை மாற்றவும்
language-file-right-to-left = “{ $file }”-ஐப் பயன்படுத்த முடியவில்லை: Lumenark-ஆல் இன்னும் வலமிருந்து இடமாகச் செல்லும் உரையைக் காட்ட முடியாது
language-file-outdated = { $count ->
    [one] “{ $file }” இல் Lumenark-இன் இந்தப் பதிப்புக்குப் பொருந்தாத 1 உரை உள்ளது. அதற்கு ஆங்கிலம் பயன்படுத்தப்படும்.
   *[other] “{ $file }” இல் Lumenark-இன் இந்தப் பதிப்புக்குப் பொருந்தாத { $count } உரைகள் உள்ளன. அவற்றுக்கு ஆங்கிலம் பயன்படுத்தப்படும்.
}
language-system-effective = நடைமுறையில் உள்ள மொழி: { $active-name } ({ $active-tag }).
settings-profiles-title = அமைப்புகள் சுயவிவரம்
settings-profiles-description = வெவ்வேறு அமைப்புத் தொகுப்புகள், எடுத்துக்காட்டாக வீட்டிற்கும் ஸ்டுடியோவிற்கும்.
settings-start-with = உடன் தொடங்கு
settings-show-filmstrip = புகைப்படத்தின் கீழே ஃபிலிம்ஸ்ட்ரிப்பைக் காட்டு
settings-read-ahead = அடுத்த மற்றும் முந்தைய புகைப்படத்தை முன்கூட்டியே படி
settings-read-ahead-hint = அவை விரைவாகத் திறக்கும், ஆனால் 1 GB வரை நினைவகம் தேவைப்படும்
settings-histogram = ஹிஸ்டோகிராம்
histogram-brightness = ஒளி
settings-show-photo-map = இருப்பிடம் உள்ள புகைப்படங்களுக்கு வரைபடத்தைக் காட்டு
settings-map-privacy = வரைபடம் OpenStreetMap-இலிருந்து வருகிறது, நீங்கள் பார்க்கும் பகுதியை அது காண முடியும். வரைபடம் இல்லாமல், Lumenark அதை தொடர்புகொள்வதில்லை, மேலும் ஆயங்கள் மற்றும் இடத்தைக் காட்டுகிறது.
settings-restore-panel-layout = பேனல் தளவமைப்பை மீட்டெடு
settings-restore-panel-layout-hint = புகைப்படத்தின் பக்கத்தில் உள்ள பேனல்களை முதலில் இருந்த இடத்திற்கே கொண்டு செல்
status-panels-restored = பேனல்கள் அவற்றின் முதல் இடங்களுக்குத் திரும்பிவிட்டன
settings-interface-title = இடைமுகம்
settings-reset-interface = இடைமுகத்தை மறுஅமை…
settings-reset-interface-hint = நீங்கள் Lumenark-ஐ முதலில் தொடங்கியபோது இருந்த தோற்றத்திற்கே செல்
settings-reset-confirmation = இது தீம், உரை அளவு, பேனல்கள் மற்றும் அவற்றின் அளவுகள், ஃபிலிம்ஸ்ட்ரிப், ஹிஸ்டோகிராம், சிறுபடங்களின் அளவு, Lumenark எதனுடன் தொடங்குகிறது மற்றும் மொழியை கணினி இயல்புநிலைக்கு மாற்றுகிறது. நீங்கள் சேமிக்காத தீம் மாற்றங்கள் இழக்கப்படும்.
settings-reset-preserved = புகைப்படங்கள், திருத்தங்கள், சேமிக்கப்பட்ட தீம்கள், அமைப்புகள் சுயவிவரங்கள், குறுக்குவழிகள் மற்றும் பிற அனைத்து அமைப்புகளும் இருக்கும்.
settings-reset-confirm = மறுஅமை
dialog-cancel = ரத்துசெய்
status-interface-reset = இடைமுகம் முதலில் இருந்தது போலவே தோற்றமளிக்கிறது
settings-import-description = நீங்கள் புகைப்படங்களை இறக்குமதி செய்யும்போது என்ன பரிந்துரைக்கப்படும். ஒவ்வொரு முறையும் இதை மாற்றலாம்.
settings-import-photos = புகைப்படங்களை இறக்குமதி செய்
settings-new-raw = புதிய RAW புகைப்படங்கள்
settings-sharpen-new-raw = கூர்மையாக்கல் மற்றும் இரைச்சல் குறைப்புடன் தொடங்கு
settings-sharpen-new-raw-hint = கேமராக்கள் தங்கள் JPEG புகைப்படங்களுக்கு இதையே செய்கின்றன. இரைச்சல் குறைப்பு ISO மதிப்பைப் பொறுத்தது. ஏற்கனவே நூலகத்தில் உள்ள புகைப்படங்கள் மாறாது.
settings-correct-lens-new-raw = சரிசெய்யப்பட்ட லென்ஸுடன் தொடங்கு
settings-correct-lens-new-raw-hint = லென்ஸ் தரவுத்தளம் அல்லது கேமரா புகைப்படத்தில் சேமித்ததைப் பயன்படுத்துகிறது. ஏற்கனவே நூலகத்தில் உள்ள புகைப்படங்கள் மாறாது.
settings-watched-folder = கண்காணிக்கப்படும் கோப்புறை
settings-files = கோப்புகள்
settings-tethered-sessions = டெதரிங் அமர்வுகள்

# Settings profiles. Profile names, setting names, paths, and missing-item
# diagnostics are values, not translated fragments.
profile-save-as-menu = சுயவிவரமாக சேமி…
profile-none = எதுவும் இல்லை
profile-selected-changed = { $name } (மாற்றப்பட்டது)
profile-no-profiles = இன்னும் சுயவிவரங்கள் இல்லை
profile-save-as = ஆக சேமி…
profile-save-as-hint = அனைத்து அமைப்புகளையும் பேனல்களின் தளவமைப்பையும் ஒரு பெயரின்கீழ் சேமி
profile-import = இறக்குமதி…
profile-import-hint = ஒரு கோப்பிலிருந்து சுயவிவரத்தைச் சேர், அதைப் பயன்படுத்து
profile-undo-switch = மாற்றத்தை செயல்தவிர்
profile-undo-switch-hint = முன்பு இருந்த அமைப்புகளைத் திரும்பப் பெறு
profile-always-start = எப்போதும் இந்த சுயவிவரத்துடன் தொடங்கு
profile-always-start-hint = அமைப்புகளின் மாற்றங்கள் சுயவிவரத்தைப் புதுப்பித்தால் மட்டுமே வைக்கப்படும்
profile-name-hint = பெயர்
profile-rename = மறுபெயரிடு
profile-rename-menu = மறுபெயரிடு…
profile-replace = மாற்று
profile-save = சேமி
status-profile-previous-restored = முந்தைய அமைப்புகள் திரும்ப வந்துவிட்டன
status-profile-renamed = சுயவிவரத்தின் பெயர் “{ $name }” என மாற்றப்பட்டது
status-profile-deleted = “{ $name }” சுயவிவரம் நீக்கப்பட்டது
status-profile-start-with = Lumenark “{ $name }” சுயவிவரத்துடன் தொடங்குகிறது
status-profile-start-last = Lumenark கடைசியான அமைப்புகளுடன் தொடங்குகிறது
error-profile-use = சுயவிவரத்தைப் பயன்படுத்த முடியவில்லை: { $technical-details }
profile-rejected-settings = Lumenark-இன் இந்தப் பதிப்பு பயன்படுத்த முடியாது: { $names }
error-profile-save = சுயவிவரத்தைச் சேமிக்க முடியவில்லை: { $technical-details }
status-profile-applied = “{ $name }” அமைப்புகள் பயன்படுத்தப்படுகின்றன
status-profile-saved = “{ $name }” சுயவிவரம் சேமிக்கப்பட்டது
error-profiles-save = சுயவிவரங்களைச் சேமிக்க முடியவில்லை: { $technical-details }
status-profile-exported = { $path } க்கு ஏற்றுமதி செய்யப்பட்டது
error-profile-export = சுயவிவரத்தை ஏற்றுமதி செய்ய முடியவில்லை: { $technical-details }
error-profile-import = சுயவிவரத்தை இறக்குமதி செய்ய முடியவில்லை: { $technical-details }
status-profile-imported = “{ $name }” சுயவிவரம் இறக்குமதி செய்யப்பட்டது
profile-import-missing-header = இந்த கணினியில் இல்லை, எனவே உங்கள் சொந்த அமைப்பு இருக்கும்:
# Settings-profile import missing-path problems. { $kind } is the stable
# MissingPathKind key selecting the branch; { $path } is the raw user path,
# never translated. Each branch renders "{label}: { $path }" byte-identical
# to the previous services Display format.
profile-import-missing-path = { $kind ->
    [screen-profile] திரையின் வண்ண சுயவிவரம்: { $path }
    [soft-proof-profile] சாஃப்ட் ப்ரூஃபிங்கிற்கான சுயவிவரம்: { $path }
    [export-color-profile] ஏற்றுமதிகளுக்கான வண்ண சுயவிவரம்: { $path }
    [export-folder] ஏற்றுமதிகளுக்கான கோப்புறை: { $path }
    [import-folder] இறக்குமதிகளுக்கான கோப்புறை: { $path }
    [watched-folder] கண்காணிக்கப்படும் கோப்புறை: { $path }
    [watched-destination] கண்காணிக்கப்படும் கோப்புறையின் புகைப்படங்களுக்கான கோப்புறை: { $path }
    [tether-folder] டெதரிங்கிற்கான கோப்புறை: { $path }
   *[profile-import-missing-path-raw] { $path }
}
profile-update = புதுப்பி
profile-update-hint = தற்போதைய அமைப்புகளை “{ $name }” இல் சேமி
profile-update-disabled-hint = அமைப்புகள் சுயவிவரத்தில் உள்ளதைப் போலவே உள்ளன
profile-more = மேலும்
profile-export-menu = ஏற்றுமதி…
profile-export-hint = இதை மற்றொரு கணினிக்கான கோப்பாக சேமி. இதில் உங்கள் உருவாக்குநர் மற்றும் பதிப்புரிமை உரைகள், கோப்புறைகளின் பெயர்கள் உள்ளன, ஆனால் காப்புப்பிரதிகளுக்கான அமைப்புகள் இல்லை
profile-delete = நீக்கு
profile-delete-hint = தற்போதைய அமைப்புகள் அப்படியே இருக்கும்
profile-file-filter = அமைப்புகள் சுயவிவரங்கள்

# Common black-point, soft-proof, and watermark controls. ICC/RGB/CMYK and
# "version 4" are technical tokens. Enum keys are stable app-side values.
settings-black-point-compensation = கரும்புள்ளி ஈடுசெய்தல்
settings-black-point-compensation-hint = எந்த அச்சும் திரை போன்ற கருமையாக இல்லாததால், நிழல்களை சற்று இலேசாக்குகிறது. இது இல்லாமல், மிக இருண்ட நிழல்களில் விவரங்கள் இழக்கப்படும். புதிய சுயவிவரங்களின் (பதிப்பு 4) உணர்வு அட்டவணைகள் எப்போதும் இதைச் செய்கின்றன.
settings-soft-proof-enabled = புகைப்படம் அச்சிடப்பட்டால் எப்படி இருக்குமோ அப்படிக் காட்டு
settings-soft-proof-no-profile = சுயவிவரம்: சுயவிவரம் இல்லை
settings-soft-proof-profile = சுயவிவரம்: { $file-name }
settings-soft-proof-profile-hint = அச்சுப்பொறி மற்றும் காகிதத்தின் ICC சுயவிவரம், RGB அல்லது CMYK-க்கு
file-filter-color-profiles = வண்ண சுயவிவரங்கள்
settings-soft-proof-intent = நோக்கம்
rendering-intent = { $intent ->
   *[perceptual] உணர்வுசார்
    [relative-colorimetric] சார்பு வண்ணவியல்
}
settings-gamut-warning = நிற வரம்பு எச்சரிக்கை
settings-gamut-warning-hint = அச்சுப்பொறியால் உருவாக்க முடியாத வண்ணங்களை முன்னிலைப்படுத்து.
settings-watermark-enabled = ஏற்றுமதியில் வாட்டர்மார்க்
settings-watermark-enabled-hint = ஒவ்வொரு ஏற்றுமதிக்கும் பயன்படுத்தப்படும். ஒரு திட்ட வாட்டர்மார்க் இதை மீறும்.
settings-watermark-text = உரை
settings-watermark-position = நிலை
settings-watermark-size = அளவு
settings-watermark-size-value = அகலத்தில் { $scale }
settings-watermark-opacity = ஒளிபுகாமை
settings-watermark-color = வண்ணம்
watermark-position = { $position ->
   *[top-center] மேல் மையம்
    [top-left] மேல் இடது
    [top-right] மேல் வலது
    [center-left] மைய இடது
    [center] மையம்
    [center-right] மைய வலது
    [bottom-left] கீழ் இடது
    [bottom-center] கீழ் மையம்
    [bottom-right] கீழ் வலது
}
watermark-color = { $color ->
   *[white] வெள்ளை
    [black] கருப்பு
}

# Assistant and before/after compare feedback. Zero uses a separate complete
# message because English plural rules have no numeric zero category.
status-assistant-changed-library = ஒரு உதவியாளர் நூலகத்தை மாற்றினார்
status-assistant-changed = { $count ->
    [one] ஒரு உதவியாளர் ஒரு புகைப்படத்தை மாற்றினார்
   *[other] ஒரு உதவியாளர் { $count } புகைப்படங்களை மாற்றினார்
}
status-assistant-edited-photo = { $author } இந்தப் புகைப்படத்தைத் திருத்தினார். நீங்கள் அதை செயல்தவிர்க்கலாம்
status-assistant-edited-photo-default = ஒரு உதவியாளர் இந்தப் புகைப்படத்தைத் திருத்தினார். நீங்கள் அதை செயல்தவிர்க்கலாம்
error-assistant-read-edits = வேறு இடத்தில் செய்யப்பட்ட திருத்தங்களைப் படிக்க முடியவில்லை: { $technical-details }
error-edited-elsewhere = புகைப்படம் வேறு இடத்தில் அதே நேரத்தில் திருத்தப்பட்டது
settings-assistants-title = உதவியாளர்கள்
settings-assistants-description = Claude போன்ற MCP உள்ள உதவியாளர்கள் புகைப்படங்களை இறக்குமதி செய்யலாம், உங்கள் நூலகத்தைத் தேடலாம், புகைப்படங்களை மதிப்பிடலாம் மற்றும் திருத்தலாம். Lumenark திறந்திருக்கும்போதும் இது வேலை செய்யும்.
settings-assistants-allow-changes = மாற்றங்களை அனுமதி
settings-assistants-allow-changes-hint = உதவியாளர்களால் ஒருபோதும் புகைப்படங்களை நீக்கவோ அசல் கோப்புகளை மாற்றவோ முடியாது
settings-assistants-install-instructions = இதை உங்கள் உதவியாளரின் MCP அமைப்புகளில் சேர், பிறகு அதை மீண்டும் தொடங்கு:
action-copy = நகலெடு
status-assistant-settings-copied = உங்கள் உதவியாளருக்கான அமைப்புகள் நகலெடுக்கப்பட்டன
settings-assistants-privacy = உதவியாளர்கள் தாங்கள் பார்ப்பதை தங்கள் வழங்குநருக்கு அனுப்பலாம், புகைப்படங்களின் முன்னோட்டங்களும் உட்பட.
settings-assistants-show-changes-hint = இந்த நூலகத்தில் உதவியாளர்கள் செய்தது
settings-assistants-show-changes = மாற்றங்களைக் காட்டு…
status-compare-on = முன்பு/பின்பு ஒப்பீடு இயக்கத்தில் — பிரிப்பானை இழுக்கவும்
status-compare-off = முன்பு/பின்பு ஒப்பீடு அணைக்கப்பட்டுள்ளது

# Opening photos and reports. Paths, filenames, preset names, author/field
# names, and raw diagnostics are values. Report keys are stable app values.
file-filter-photos = புகைப்படங்கள்
error-open-photo = புகைப்படத்தைத் திறக்க முடியவில்லை: { $technical-details }
status-opening-photo = { $path } திறக்கப்படுகிறது…
status-needs-original = இதற்கு அசல் தேவை, அது வேறொரு கணினியில் உள்ளது, இன்னும் இங்கே இல்லை
error-open-image = படத்தைத் திறக்க முடியவில்லை: { $technical-details }
status-photo-loaded = ஏற்றப்பட்டது: { $filename } ({ $width }x{ $height })
status-photo-loaded-foreign-edits = ஏற்றப்பட்டது: { $filename } ({ $width }x{ $height }). வெளித் திருத்தங்கள் கண்டறியப்பட்டன: { $fields }. பொருந்தும்போது ஆதரிக்கப்படும் உலகளாவிய புலங்கள் இறக்குமதி செய்யப்படுகின்றன
opening-report-title = { $report-kind ->
   *[develop] { $filename }-க்கான மேம்பாட்டு இணக்கம்
    [combined] { $filename }-க்கான இறக்குமதி அறிக்கைகள்
    [comments] { $filename }-க்கான கருத்து இறக்குமதி சிக்கல்கள்
}
status-project-preset-applied = திட்ட முன்னமைவு "{ $preset-name }" பயன்படுத்தப்பட்டது
error-open-compare-photo = ஒப்பீட்டுப் புகைப்படத்தைத் திறக்க முடியவில்லை: { $technical-details }
dialog-edits-save-confirm = உங்கள் சமீபத்திய திருத்தங்களைச் சேமிக்க முடியவில்லை: { $technical-details }{ "\u000A\u000A" }தொடர்ந்து அவற்றை இழக்கவா?
error-file-missing = கோப்பு இல்லை, அல்லது அதன் இயக்கி இணைக்கப்படவில்லை: { $path }
error-photo-missing = புகைப்படம் இல்லை, அல்லது அதன் இயக்கி இணைக்கப்படவில்லை
error-file-changed = இறக்குமதிக்குப் பிறகு கோப்பு வேறு நிரலால் மாற்றப்பட்டது: { $path }
error-project-folder-not-found = “{ $project }” திட்டத்தின் வட்டில் உள்ள கோப்புறை கண்டறியப்படவில்லை: { $path }. அதன் இயக்கியை இணைக்கவும், அல்லது திட்ட அமைப்புகளில் வேறு கோப்புறையைத் தேர்ந்தெடுக்கவும்
error-image-not-in-catalog = புகைப்படம் பட்டியலில் இல்லை: { $image }

# Structured service errors: file operations, backup, destination, camera, and
# import/job state. Paths, camera names, and version numbers are values.
error-backup-missing = காப்புப்பிரதி காணாமல் போய்விட்டது: { $path }
error-restore-from-itself = இந்த கோப்பே பட்டியலாகும். ஒரு காப்புப்பிரதியைத் தேர்ந்தெடுக்கவும்
error-damaged-copy = நகல் அசல் கோப்பிலிருந்து வேறுபடுகிறது
error-would-overwrite-original = அசல் படத்தை மேலெழுத மறுக்கிறது: { $path }
error-destination-exists = இலக்கு கோப்பு ஏற்கனவே உள்ளது: { $path }
error-destination-required = கேமரா அல்லது நினைவக அட்டையில் உள்ள புகைப்படங்கள் ஒரு கோப்புறைக்கு நகலெடுக்கப்பட வேண்டும்
error-folder-missing = இந்த கோப்புறை இல்லை: { $path }
error-source-missing = மூல கோப்புறை இல்லை, அல்லது அதன் இயக்கி இணைக்கப்படவில்லை: { $path }
error-destination-missing = இலக்கு கோப்புறை இல்லை, அல்லது அதன் இயக்கி இணைக்கப்படவில்லை: { $path }
error-copy-changed = நூலகத்தில் இந்தப் புகைப்படம் உள்ளது, ஆனால் அதன் கோப்பு இல்லை அல்லது மாற்றப்பட்டது: { $path }
error-camera-locked = கேமரா புகைப்படங்களைக் காட்டவில்லை. அதைத் திறக்கவும், கேட்டால் கோப்புகளுக்கான அணுகலை அனுமதிக்கவும்
error-camera-in-use = வேறு நிரல் கேமராவைப் பயன்படுத்துகிறது. அதன் புகைப்படங்களைக் காட்டும் நிரல்களை மூடி, பிறகு அதை மீண்டும் இணைக்கவும்
error-camera-not-allowed = கேமராவுக்கான அணுகலை கணினி அனுமதிக்கவில்லை
error-camera-disconnected = கேமராவுடனான இணைப்பு துண்டிக்கப்பட்டது
error-camera-missing = இந்த கேமரா இணைக்கப்படவில்லை: { $camera }. அதை இணைத்து இயக்கவும், பிறகு தொடரவும்
error-photo-not-on-camera = புகைப்படம் இனி கேமராவில் இல்லை
error-job-missing = இந்த இறக்குமதி இனி இல்லை
error-job-running = இந்த இறக்குமதி ஏற்கனவே இயங்குகிறது
error-job-not-startable = இந்த இறக்குமதி முடிந்துவிட்டது
error-job-version = இந்த இறக்குமதி பயன்பாட்டின் வேறு பதிப்பால் சேமிக்கப்பட்டது (வடிவம் { $version })

# Remaining structured service errors. Paths, preset/camera names, and
# pre-formatted numbers are values. { $technical-details } is the raw,
# untranslated diagnostic payload of a mixed variant; it is identified as
# technical details and is never claimed as translated.
error-still-shared = திட்டம் இன்னும் பகிரப்பட்டுள்ளது
error-no-camera-jpeg = இந்தப் புகைப்படத்திற்கு கேமராவின் JPEG இல்லை
error-destination-on-camera = இலக்கு கோப்புறை ஒரு கேமரா அல்லது நினைவக அட்டையில் உள்ளது
error-camera-not-watchable = கோப்புறைகளை மட்டுமே கண்காணிக்க முடியும், கேமராக்களை அல்ல
error-relative-destination = இலக்கு கோப்புறைக்கு முழுமையான பாதை தேவை
error-nested-rule = ஒரு ஸ்மார்ட் கோப்புறை வேறு ஸ்மார்ட் கோப்புறையை அடிப்படையாகக் கொண்டிருக்க முடியாது
error-no-repair-source = புகைப்படத்தின் வேறு பகுதி போதுமான அளவு பெரிதாக இல்லை. சிறிய அளவைப் பயன்படுத்து
error-repair-not-found = பழுதுநீக்கம் இனி இல்லை
error-unknown-denoise-network = இந்தப் புகைப்படத்தின் இரைச்சல் பயன்பாட்டின் புதிய பதிப்பால் நீக்கப்பட்டது
error-cancelled = ரத்துசெய்யப்பட்டது
error-no-subject = அங்கே எந்த பொருளும் தனித்து நிற்கவில்லை. அதைச் சுற்றி பெட்டியை நெருக்கமாக வரையவும், அல்லது தூரிகையைப் பயன்படுத்து
error-no-people = இது புகைப்படத்தில் கண்டறியப்படவில்லை. நபர்கள் போதுமான அளவு பெரியதாகவும் தெரியும்படியாகவும் இருக்க வேண்டும்
error-no-faces = புகைப்படத்தில் முகங்கள் எதுவும் கண்டறியப்படவில்லை. அவை போதுமான அளவு பெரியதாகவும் தெரியும்படியாகவும் இருக்க வேண்டும்
error-no-sky = இந்தப் புகைப்படத்தில் வானம் எதுவும் கண்டறியப்படவில்லை. அதற்குப் பதிலாக தூரிகை அல்லது சாய்வைப் பயன்படுத்து
error-lens-profile-library-full = லென்ஸ் சுயவிவர நூலகம் அதன் கோப்பு அல்லது டிகோட் செய்யப்பட்ட அளவு வரம்பை அடைந்துவிட்டது
error-no-lines = போதுமான தெளிவான கோடுகள் இல்லை. சுவர்கள் அல்லது விளிம்புகளுடன் சிலவற்றை வரையவும்
error-nothing-to-group = குழுவாக்க அடுக்குகள் எதுவும் இல்லை
error-reimport-changed = மறு-இறக்குமதி முன்னோட்டத்திற்குப் பிறகு துணைக்கோப்பு அல்லது பட்டியல் நிலை மாற்றப்பட்டது: { $path }. மீண்டும் முன்னோட்டம் பார்
error-file-of-other-photo = இந்த கோப்பு நூலகத்தின் வேறு புகைப்படத்திற்குரியது: { $path }
error-different-file = இது அதே புகைப்படம் அல்ல, ஏனெனில் அதன் உள்ளடக்கம் வேறுபடுகிறது: { $path }
error-different-kind = ஒரு RAW கோப்பும் வேறு வடிவமும் ஒன்றுக்கொன்று மாற்றாக இருக்க முடியாது: { $path }
error-preset-missing = மேம்பாட்டு முன்னமைவு "{ $preset }" இனி இல்லை
error-camera-ambiguous = இந்த மாடலின் பல கேமராக்கள் இணைக்கப்பட்டுள்ளன: { $camera }. சரியான ஒன்றை மட்டும் இணைக்கவும்
error-not-a-brush = முகமூடி கூறு { $index } ஒரு தூரிகை அல்ல
error-mask-index-out-of-bounds = முகமூடி கூறு குறியீடு { $index } வரம்பிற்கு வெளியே உள்ளது
error-layer-not-found = அடுக்கு கண்டறியப்படவில்லை: { $layer }
error-not-a-group = அடுக்கு { $layer } ஒரு குழு அல்ல
error-merged-not-added = இணைந்த புகைப்படம் சேமிக்கப்பட்டது, ஆனால் நூலகத்தில் சேர்க்க முடியவில்லை: { $technical-details } ({ $path })
error-camera-reported = கேமரா ஒரு பிழையைப் தெரிவித்தது: { $technical-details }
error-job-store = இறக்குமதியின் முன்னேற்றத்தைச் சேமிக்க முடியவில்லை: { $technical-details }
error-job-damaged = இந்த இறக்குமதியின் கோப்பு சேதமடைந்துள்ளது: { $technical-details }
error-network = AI நெட்வொர்க் தோல்வியடைந்தது: { $technical-details }
# Layer-template file problems. problem-kind selects the branch; problem-index,
# problem-name-debug (Rust {:?} format), problem-version, problem-expected,
# mask-kind, mask-width, and mask-height are raw payloads; technical-details is
# the raw wrapped diagnostic. The wrapper prefix "The template file cannot be
# used: " matches the previous ServiceError Display. The problem() prefix
# "template {index} {name:?}: " is baked into each applicable branch,
# byte-identical to the previous flattened strings.
error-template-file = வார்ப்புரு கோப்பைப் பயன்படுத்த முடியாது: { $problem-kind ->
    [no-templates-to-export] ஏற்றுமதி செய்ய வார்ப்புருக்கள் எதுவும் இல்லை
    [export-serialization] { $technical-details }
    [import-json-parse] { $technical-details }
    [import-deserialization] { $technical-details }
    [not-json-object] கோப்பு ஒரு JSON பொருள் அல்ல
    [no-valid-format] கோப்பில் செல்லுபடியாகும் வடிவம் இல்லை
    [wrong-file-kind] இது வேறு வகையான கோப்பு
    [no-valid-version] கோப்பில் செல்லுபடியாகும் பதிப்பு இல்லை
    [unsupported-version] ஆதரிக்கப்படாத அடுக்கு-வார்ப்புரு கோப்பு பதிப்பு { $problem-version }; எதிர்பார்க்கப்பட்டது { $problem-expected }
    [no-template-array] கோப்பில் வார்ப்புரு அணி இல்லை
    [no-templates] கோப்பில் வார்ப்புருக்கள் எதுவும் இல்லை
    [template-not-object] வார்ப்புரு { $problem-index } ஒரு JSON பொருள் அல்ல
    [template-unknown-fields] வார்ப்புரு { $problem-index } இல் தெரியாத அல்லது காணாமல் போன புலங்கள் உள்ளன
    [name-empty-or-whitespace] வார்ப்புரு { $problem-index } { $problem-name-debug }: பெயர் காலியாக உள்ளது அல்லது சுற்றி வெற்று இடம் உள்ளது
    [source-size-invalid] வார்ப்புரு { $problem-index } { $problem-name-debug }: மூல அளவு முடிவுள்ளதாகவும் நேர்மறையாகவும் இருக்க வேண்டும்
    [mask-image] வார்ப்புரு { $problem-index } { $problem-name-debug }: { $mask-kind ->
        [no-image] ஒரு பொருள் முகமூடிக்கு படம் இல்லை
        [not-an-object] ஒரு பொருள் முகமூடி படம் ஒரு பொருள் அல்ல
        [no-valid-width] ஒரு பொருள் முகமூடிக்கு செல்லுபடியாகும் அகலம் இல்லை
        [no-valid-height] ஒரு பொருள் முகமூடிக்கு செல்லுபடியாகும் உயரம் இல்லை
        [invalid-dimensions] செல்லாத பொருள் முகமூடி பரிமாணங்கள் { $mask-width }×{ $mask-height }
        [no-valid-runs] ஒரு பொருள் முகமூடிக்கு செல்லுபடியாகும் ரன்கள் இல்லை
        [incomplete-run] ஒரு பொருள் முகமூடியில் முழுமையடையாத ரன் உள்ளது
        [invalid-value] ஒரு பொருள் முகமூடியில் செல்லாத மதிப்பு உள்ளது
        [invalid-run-length] ஒரு பொருள் முகமூடியில் செல்லாத ரன் நீளம் உள்ளது
        [too-large] ஒரு பொருள் முகமூடி மிகப் பெரியது
        [runs-dont-match-dimensions] ஒரு பொருள் முகமூடியின் ரன்கள் அதன் பரிமாணங்களுடன் பொருந்தவில்லை
        [expanded-masks-too-large] விரிவாக்கப்பட்ட முகமூடிகள் மிகப் பெரியவை
        [expanded-masks-exceed-limit] விரிவாக்கப்பட்ட பொருள் முகமூடிகள் 64 MiB-ஐ மீறுகின்றன
       *[mask-image-raw] { $technical-details }
    }
    [edit-graph-parse] வார்ப்புரு { $problem-index } { $problem-name-debug }: { $technical-details }
    [settings-outside-layers] வார்ப்புரு { $problem-index } { $problem-name-debug }: திருத்து வரைபடத்தில் அடுக்கு அடுக்குக்கு வெளியே அமைப்புகள் உள்ளன
    [no-layers] வார்ப்புரு { $problem-index } { $problem-name-debug }: வார்ப்புருவில் அடுக்குகள் எதுவும் இல்லை
    [layer-count-mismatch] வார்ப்புரு { $problem-index } { $problem-name-debug }: அடுக்கு எண்ணிக்கை அதன் திருத்து வரைபடத்துடன் பொருந்தவில்லை
    [edit-graph-validation] வார்ப்புரு { $problem-index } { $problem-name-debug }: { $technical-details }
   *[template-file-raw] { $technical-details }
}
error-look-file = “{ $name }”-ஐப் பயன்படுத்த முடியாது: { $technical-details }
error-lens-profile-file = “{ $name }”-ஐ லென்ஸ் சுயவிவரமாகப் பயன்படுத்த முடியாது: { $technical-details }
error-invalid-parameter = செல்லாத அளவுரு: { $technical-details }

# UI-displayed ImageError variants. Paths, format/operation names, and
# pre-formatted numbers are values. { $technical-details } is the raw,
# untranslated diagnostic payload of a mixed variant; it is identified as
# technical details and is never claimed as translated. Only variants with a
# verified mapper-routed UI display path are mapped; internal/log-only/MCP-only
# diagnostics keep the raw fallback. error-image-raw is displayed through the
# ServiceError::Merge delegation (MergeError::Image first-phase);
# ServiceError::Image does not display Raw directly today.
error-image-decode = { $path } இல் படத்தை டிகோட் செய்ய முடியவில்லை: { $technical-details }
error-image-heif = { $path }-ஐத் திறக்க முடியவில்லை: { $technical-details }
error-image-codec = { $path } இல் { $format }-ஐ { $operation } செய்ய முடியவில்லை: { $technical-details }
error-image-unsupported-format = ஆதரிக்கப்படாத பட வடிவம்: { $format }
error-image-lens-correction = லென்ஸ் திருத்துதல் ஆதரிக்கப்படும் எண் வரம்பிற்கு வெளியே உள்ளது
error-image-io = IO பிழை: { $technical-details }
error-image-invalid-dimensions = செல்லாத பட பரிமாணங்கள்: { $width }x{ $height }
error-image-raw = RAW கோப்பு { $path }-ஐப் படிக்க முடியவில்லை: { $technical-details }

# UI-displayed MergeError variants. { $name } is the file name only, with the
# same file_name fallback as the previous Display (merge.rs:101-103), so the
# output stays byte-identical. { $technical-details } is the raw, untranslated
# diagnostic payload of a mixed variant. Only variants with a verified
# mapper-routed UI display path are mapped; Cancelled keeps the raw fallback
# because the app guard at merge_window.rs:210-212 discards the error when the
# same progress object is cancelled and shows library-status-merging-stopped
# instead. MergeError::Image delegates to the ImageError messages above.
error-merge-count = 2 முதல் { $count } புகைப்படங்களிலிருந்து தேர்ந்தெடுக்கவும்
error-merge-not-raw = RAW புகைப்படங்களை மட்டுமே இணைக்க முடியும். { $name } அவ்வாறு இல்லை
error-merge-other-camera = { $name } வேறு கேமராவிலிருந்து வந்தது
error-merge-other-size = { $name } வேறு அளவைக் கொண்டுள்ளது
error-merge-unknown-exposure = { $name } எப்படி வெளிப்பட்டது என்று கூறவில்லை
error-merge-other-scene = { $name } மற்ற புகைப்படங்களிலிருந்து வேறொன்றைக் காட்டுகிறது
error-merge-same-exposure = புகைப்படங்கள் அதே வெளிப்பாட்டைக் கொண்டுள்ளன
error-merge-other-focal-length = { $name } வேறு குவிய தூரத்துடன் எடுக்கப்பட்டது
error-merge-no-overlap = { $name } மற்ற புகைப்படங்களுடன் போதுமான அளவு மேலொட்டி இல்லை
error-merge-moved = புகைப்படங்கள் ஒன்றாகப் பொருந்தவில்லை. அவற்றுக்கு இடையில் கேமரா வேறு இடத்திற்கு நகர்ந்திருக்கலாம்
error-merge-write = இணைந்த புகைப்படத்தைச் சேமிக்க முடியவில்லை: { $technical-details }

# UI-displayed CatalogError variants. { $path } and { $name } are raw values;
# { $found } and { $supported } are pre-formatted numbers; { $technical-details }
# is the raw, untranslated diagnostic payload of a mixed variant. Only variants
# with a verified mapper-routed UI display path are mapped; AlreadyExists,
# InUse, Io, and Audit keep the raw fallback. The five custom-metadata variants
# stay owned by the custom-metadata messages. CatalogError::Edits(CoreError)
# messages bake in the "Cannot read or write edits: " wrapper prefix.
error-catalog-database = தரவுத்தள பிழை: { $technical-details }
error-catalog-not-found = பட்டியல் இந்தப் பாதையில் கண்டறியப்படவில்லை: { $path }
error-catalog-unsupported-version = பட்டியல் வடிவப் பதிப்பு { $found }, ஆதரிக்கப்படும் பதிப்பு { $supported }-ஐ விட புதியதாக உள்ளது
error-catalog-name-exists = { $name } என்ற பெயர் இங்கே ஏற்கனவே பயன்படுத்தப்பட்டுள்ளது
error-catalog-entry-not-found = கோப்புறை அல்லது திறவுச்சொல் பட்டியலில் கண்டறியப்படவில்லை
error-catalog-inside-itself = எதையும் அதற்குள்ளேயே நகர்த்த முடியாது
error-catalog-smart-folder = ஒரு ஸ்மார்ட் கோப்புறை அதன் விதியுடன் பொருந்தும் புகைப்படங்களை மட்டுமே கொண்டுள்ளது, வேறெதையும் அல்ல
error-catalog-project-nesting = ஒரு திட்டம் மேல் மட்டத்தில் இருக்க வேண்டும், அதை ஒரு கோப்புறைக்குள் நகர்த்த முடியாது
error-catalog-rule = ஸ்மார்ட் கோப்புறையின் விதியைப் படிக்க அல்லது எழுத முடியாது: { $technical-details }
error-catalog-invalid-keyword = ஒரு திறவுச்சொல்லுக்கு / இல்லாமல் ஒரு பெயர் தேவை
error-catalog-damaged = பட்டியல் சேதமடைந்துள்ளது: { $technical-details }
error-catalog-invalid-comment = செல்லாத கருத்து: { $technical-details }
error-catalog-edits-serialization = திருத்தங்களைப் படிக்க அல்லது எழுத முடியாது: தொடர் பிழை: { $technical-details }
error-catalog-edits-unsupported-edit-version = திருத்தங்களைப் படிக்க அல்லது எழுத முடியாது: திருத்தங்கள் வடிவப் பதிப்பு { $found }-ஐப் பயன்படுத்துகின்றன, ஆனால் இந்த பயன்பாடு { $supported } வரை ஆதரிக்கிறது
error-catalog-edits-unsupported-capture-time-version = திருத்தங்களைப் படிக்க அல்லது எழுத முடியாது: பதிவு-நேர விவரங்கள் பதிப்பு { $found }-ஐப் பயன்படுத்துகின்றன, ஆனால் இந்த பயன்பாடு { $supported }-ஐ ஆதரிக்கிறது
error-catalog-edits-invalid-capture-time-details = திருத்தங்களைப் படிக்க அல்லது எழுத முடியாது: செல்லாத பதிவு-நேர விவரங்கள்: { $technical-details }

# UI-displayed CoreError variants arriving through ServiceError::Template(CoreError).
# These messages bake in the "The template cannot be used: " wrapper prefix.
# Only Serialization and UnsupportedEditVersion have verified mapper-routed UI
# paths (layer_templates.rs:339, :429, :492); all other inner variants keep the
# raw fallback.
error-template-serialization = வார்ப்புருவைப் பயன்படுத்த முடியாது: தொடர் பிழை: { $technical-details }
error-template-unsupported-edit-version = வார்ப்புருவைப் பயன்படுத்த முடியாது: திருத்தங்கள் வடிவப் பதிப்பு { $found }-ஐப் பயன்படுத்துகின்றன, ஆனால் இந்த பயன்பாடு { $supported } வரை ஆதரிக்கிறது

# UI-displayed PeopleError variants. PeopleError has a single variant,
# Model(String): the outer structure maps here and { $technical-details } is
# the raw, untranslated payload string, identified as technical details and
# never claimed as translated. Only variants with a verified mapper-routed UI
# display path are mapped (develop/people_tool.rs:261,
# develop/repair_search.rs:332, develop/area_tools.rs:428,
# develop/layer_templates.rs:460, all via show_task_error); the services-side
# batch template path (develop/layer_template.rs:832-834) is log-only and
# stays raw.
error-people-model = புகைப்படத்தைத் தேட முடியவில்லை: { $technical-details }

# Enlargement and progress of prints. "Print" is the module that puts photos on
# pages, for a printer or a PDF file. Paths and printer names are values.
print-enlarge = AI உடன் பெரிதாக்கு
print-enlarge-hint = அச்சிடுவதை விட குறைவான பிக்சல்கள் உள்ள புகைப்படங்களுக்கு இந்த கணினியில் உள்ள ஒரு நெட்வொர்க்கிலிருந்து புதிய விவரங்கள் கிடைக்கும், அகலத்தின் நான்கு மடங்கு வரை. வரைகலை அட்டையுடன் ஒவ்வொரு புகைப்படத்திற்கும் வினாடிகள் ஆகும், இல்லாமல் நிமிடங்கள் ஆகும். முன்னோட்டம் அதைக் காட்டாது
print-enlarge-count = { $count ->
    [one] { $count } புகைப்படத்தைப் பெரிதாக்குகிறது
   *[other] { $count } புகைப்படங்களைப் பெரிதாக்குகிறது
}
print-enlarge-none = அனைத்து புகைப்படங்களும் இந்த அச்சுக்கு போதுமான பிக்சல்களைக் கொண்டுள்ளன
print-progress-photo = புகைப்படம் { $current } / { $total }
print-progress-photo-part = புகைப்படம் { $current } / { $total }, { $percent }%
print-progress-pages = பக்கங்களைத் தயாரிக்கிறது
print-cancel = ரத்துசெய்
print-cancel-hint = அச்சிடாமலோ கோப்பை எழுதாமலோ நிறுத்து
# A button in the status bar. It stops preparing the current print.
print-stop = அச்சிடுவதை நிறுத்து
print-stopping = நிறுத்துகிறது…
status-print-saved = { $path } இல் சேமிக்கப்பட்டது
status-print-sent = { $printer } க்கு அனுப்பப்பட்டது
status-print-stopped = அச்சிடுதல் நிறுத்தப்பட்டது
error-print = அச்சிடுதல் தோல்வியடைந்தது: { $technical-details }
error-printer-list = அச்சுப்பொறிகளைப் பட்டியலிட முடியவில்லை: { $technical-details }
# The question when the app is closed while a print is prepared.
closing-print-title = ஒரு அச்சு இன்னும் தயாராகிறது
closing-print-waiting = அச்சுக்குப் பிறகு Lumenark மூடும்
closing-print-hint = இப்போது நிறுத்தினால், எதுவும் அச்சிடப்படாது அல்லது சேமிக்கப்படாது.

# Backup, restore, add-on reports, and Backup-owned closing dialogs. Paths,
# filenames, backup/add-on names, timestamps, and diagnostics are raw values.
backup-window-title = பட்டியல் காப்புப்பிரதிகள்
backup-content = ஒரு காப்புப்பிரதியில் உங்கள் நூலகம், அனைத்து திருத்தங்கள், முன்னமைவுகள் மற்றும் அமைப்புகள் உள்ளன. இறக்குமதி செய்யப்பட்ட லுக்குகள், கேமரா மற்றும் லென்ஸ் சுயவிவரங்கள், செருகிகள் மற்றும் நீங்கள் தேர்ந்தெடுத்த வண்ண சுயவிவரங்களும் உள்ளன, ஆனால் புகைப்படங்கள் தானே இல்லை.
backup-file-filter-catalogs = பட்டியல்கள்
# { $interval } is a stable BackupInterval key.
backup-interval-name = { $interval ->
    [always] ஒவ்வொரு முறையும்
    [daily] ஒரு நாளைக்கு ஒருமுறை
    [weekly] ஒரு வாரத்திற்கு ஒருமுறை
   *[never] ஒருபோதும் இல்லை
}
backup-interval-hint = கடைசி காப்புப்பிரதிக்குப் பிறகு ஏதாவது மாறியிருந்தால் மட்டும்
# { $kind } is a stable BackupKind key.
backup-kind-name = { $kind ->
    [on-exit] மூடும்போது
    [manual] கைமுறை
    [before-restore] மீட்டெடுப்பதற்கு முன்
   *[before-update] புதுப்பிப்புக்கு முன்
}
# { $kind } is a stable AddOnKind key.
backup-add-on-kind-name = { $kind ->
    [look] லுக்
    [camera-profile] கேமரா சுயவிவரம்
   *[plugin] செருகி
}
# { $size } is the raw numeric readout, formatted before localization.
backup-size-kilobytes = { $size } KB
backup-size-megabytes = { $size } MB
backup-ask-when-closing = மூடும்போது கேள்
backup-ask-me = என்னிடம் கேள்
backup-and-keep = மற்றும் வை
backup-keep-hint = நீங்கள் இங்கே உருவாக்குபவை தவிர பழையவை நீக்கப்படும்
backup-folder-button = கோப்புறை…
backup-folder-hint = இது தோல்வியடைந்தால் என்பதற்காக வேறு இயக்ககத்தில் ஒன்றைத் தேர்ந்தெடு
backup-default-folder = இயல்புநிலை
backup-back-up-now = இப்போது காப்புப்பிரதி எடு
backup-no-backups = இந்த கோப்புறையில் காப்புப்பிரதிகள் இல்லை.
backup-restore-button = மீட்டெடு…
backup-restore-from-file = கோப்பிலிருந்து மீட்டெடு…
backup-restore-from-file-hint = எடுத்துக்காட்டாக வேறு கணினிக்கு நகர்ந்த பிறகு
backup-restore-page-button = ஒரு காப்புப்பிரதியை மீட்டெடு…
backup-progress = பட்டியலை காப்புப்பிரதி எடுக்கிறது…
backup-restoring-progress = பட்டியலை மீட்டெடுக்கிறது…
backup-update-progress = புதுப்பிக்கப்படுவதற்கு முன் நூலகத்தை காப்புப்பிரதி எடுக்கிறது…
backup-status-backed-up = { $path } க்கு காப்புப்பிரதி எடுக்கப்பட்டது
backup-status-updated = நூலகம் இந்தப் பதிப்புக்காக புதுப்பிக்கப்பட்டது. ஒரு காப்புப்பிரதி { $path } இல் உள்ளது
backup-close-hub-recovery = Lumenark-ஐ மூடுவதற்கு முன் Hub-இன் மீட்பு குறியீட்டை சேமி
backup-catalog-restore-hint = தொடர ஒரு காப்புப்பிரதியை மீட்டெடு. சேதமடைந்த பட்டியல் வைக்கப்படும்.
# Error messages use stable structured-kind keys. The raw branch is an
# unstructured diagnostic and remains verbatim technical details. Path,
# version, and diagnostic arguments are raw values, never translated prose.
backup-error-update = { $kind ->
    [restore-from-itself] இந்த கோப்பே பட்டியலாகும். ஒரு காப்புப்பிரதியைத் தேர்ந்தெடுக்கவும்
    [backup-missing] காப்புப்பிரதி காணாமல் போய்விட்டது: { $path }
    [damaged-copy] நகல் அசல் கோப்பிலிருந்து வேறுபடுகிறது
    [catalog-unsupported-version] பட்டியல் வடிவப் பதிப்பு { $found }, ஆதரிக்கப்படும் பதிப்பு { $supported }-ஐ விட புதியதாக உள்ளது
    [catalog-not-found] பட்டியல் இந்தப் பாதையில் கண்டறியப்படவில்லை: { $path }
    [catalog-in-use] பட்டியல் பயன்பாட்டில் உள்ளது
    [catalog-damaged] பட்டியல் சேதமடைந்துள்ளது: { $technical-details }
   *[raw] { $technical-details }
}
backup-error-closing = { $kind ->
    [restore-from-itself] இந்த கோப்பே பட்டியலாகும். ஒரு காப்புப்பிரதியைத் தேர்ந்தெடுக்கவும்
    [backup-missing] காப்புப்பிரதி காணாமல் போய்விட்டது: { $path }
    [damaged-copy] நகல் அசல் கோப்பிலிருந்து வேறுபடுகிறது
    [catalog-unsupported-version] பட்டியல் வடிவப் பதிப்பு { $found }, ஆதரிக்கப்படும் பதிப்பு { $supported }-ஐ விட புதியதாக உள்ளது
    [catalog-not-found] பட்டியல் இந்தப் பாதையில் கண்டறியப்படவில்லை: { $path }
    [catalog-in-use] பட்டியல் பயன்பாட்டில் உள்ளது
    [catalog-damaged] பட்டியல் சேதமடைந்துள்ளது: { $technical-details }
   *[raw] { $technical-details }
}
backup-error-create = { $kind ->
    [restore-from-itself] பட்டியலை காப்புப்பிரதி எடுக்க முடியவில்லை: இந்த கோப்பே பட்டியலாகும். ஒரு காப்புப்பிரதியைத் தேர்ந்தெடுக்கவும்
    [backup-missing] பட்டியலை காப்புப்பிரதி எடுக்க முடியவில்லை: காப்புப்பிரதி காணாமல் போய்விட்டது: { $path }
    [damaged-copy] பட்டியலை காப்புப்பிரதி எடுக்க முடியவில்லை: நகல் அசல் கோப்பிலிருந்து வேறுபடுகிறது
    [catalog-unsupported-version] பட்டியலை காப்புப்பிரதி எடுக்க முடியவில்லை: பட்டியல் வடிவப் பதிப்பு { $found }, ஆதரிக்கப்படும் பதிப்பு { $supported }-ஐ விட புதியதாக உள்ளது
    [catalog-not-found] பட்டியலை காப்புப்பிரதி எடுக்க முடியவில்லை: பட்டியல் இந்தப் பாதையில் கண்டறியப்படவில்லை: { $path }
    [catalog-in-use] பட்டியலை காப்புப்பிரதி எடுக்க முடியவில்லை: பட்டியல் பயன்பாட்டில் உள்ளது
    [catalog-damaged] பட்டியலை காப்புப்பிரதி எடுக்க முடியவில்லை: பட்டியல் சேதமடைந்துள்ளது: { $technical-details }
   *[raw] பட்டியலை காப்புப்பிரதி எடுக்க முடியவில்லை: { $technical-details }
}
backup-error-list = { $kind ->
    [restore-from-itself] காப்புப்பிரதி கோப்புறையைப் படிக்க முடியவில்லை: இந்த கோப்பே பட்டியலாகும். ஒரு காப்புப்பிரதியைத் தேர்ந்தெடுக்கவும்
    [backup-missing] காப்புப்பிரதி கோப்புறையைப் படிக்க முடியவில்லை: காப்புப்பிரதி காணாமல் போய்விட்டது: { $path }
    [damaged-copy] காப்புப்பிரதி கோப்புறையைப் படிக்க முடியவில்லை: நகல் அசல் கோப்பிலிருந்து வேறுபடுகிறது
    [catalog-unsupported-version] காப்புப்பிரதி கோப்புறையைப் படிக்க முடியவில்லை: பட்டியல் வடிவப் பதிப்பு { $found }, ஆதரிக்கப்படும் பதிப்பு { $supported }-ஐ விட புதியதாக உள்ளது
    [catalog-not-found] காப்புப்பிரதி கோப்புறையைப் படிக்க முடியவில்லை: பட்டியல் இந்தப் பாதையில் கண்டறியப்படவில்லை: { $path }
    [catalog-in-use] காப்புப்பிரதி கோப்புறையைப் படிக்க முடியவில்லை: பட்டியல் பயன்பாட்டில் உள்ளது
    [catalog-damaged] காப்புப்பிரதி கோப்புறையைப் படிக்க முடியவில்லை: பட்டியல் சேதமடைந்துள்ளது: { $technical-details }
   *[raw] காப்புப்பிரதி கோப்புறையைப் படிக்க முடியவில்லை: { $technical-details }
}
backup-error-restore = { $kind ->
    [restore-from-itself] பட்டியல் மீட்டெடுக்கப்படவில்லை: இந்த கோப்பே பட்டியலாகும். ஒரு காப்புப்பிரதியைத் தேர்ந்தெடுக்கவும்
    [backup-missing] பட்டியல் மீட்டெடுக்கப்படவில்லை: காப்புப்பிரதி காணாமல் போய்விட்டது: { $path }
    [damaged-copy] பட்டியல் மீட்டெடுக்கப்படவில்லை: நகல் அசல் கோப்பிலிருந்து வேறுபடுகிறது
    [catalog-unsupported-version] பட்டியல் மீட்டெடுக்கப்படவில்லை: பட்டியல் வடிவப் பதிப்பு { $found }, ஆதரிக்கப்படும் பதிப்பு { $supported }-ஐ விட புதியதாக உள்ளது
    [catalog-not-found] பட்டியல் மீட்டெடுக்கப்படவில்லை: பட்டியல் இந்தப் பாதையில் கண்டறியப்படவில்லை: { $path }
    [catalog-in-use] பட்டியல் மீட்டெடுக்கப்படவில்லை: பட்டியல் பயன்பாட்டில் உள்ளது
    [catalog-damaged] பட்டியல் மீட்டெடுக்கப்படவில்லை: பட்டியல் சேதமடைந்துள்ளது: { $technical-details }
   *[raw] பட்டியல் மீட்டெடுக்கப்படவில்லை: { $technical-details }
}
backup-catalog-open-status = { $kind ->
    [restore-from-itself] பட்டியல் கிடைக்கவில்லை, திருத்தங்கள் சேமிக்கப்படாது: இந்த கோப்பே பட்டியலாகும். ஒரு காப்புப்பிரதியைத் தேர்ந்தெடுக்கவும்
    [backup-missing] பட்டியல் கிடைக்கவில்லை, திருத்தங்கள் சேமிக்கப்படாது: காப்புப்பிரதி காணாமல் போய்விட்டது: { $path }
    [damaged-copy] பட்டியல் கிடைக்கவில்லை, திருத்தங்கள் சேமிக்கப்படாது: நகல் அசல் கோப்பிலிருந்து வேறுபடுகிறது
    [catalog-unsupported-version] பட்டியல் கிடைக்கவில்லை, திருத்தங்கள் சேமிக்கப்படாது: பட்டியல் வடிவப் பதிப்பு { $found }, ஆதரிக்கப்படும் பதிப்பு { $supported }-ஐ விட புதியதாக உள்ளது
    [catalog-not-found] பட்டியல் கிடைக்கவில்லை, திருத்தங்கள் சேமிக்கப்படாது: பட்டியல் இந்தப் பாதையில் கண்டறியப்படவில்லை: { $path }
    [catalog-in-use] பட்டியல் கிடைக்கவில்லை, திருத்தங்கள் சேமிக்கப்படாது: பட்டியல் பயன்பாட்டில் உள்ளது
    [catalog-damaged] பட்டியல் கிடைக்கவில்லை, திருத்தங்கள் சேமிக்கப்படாது: பட்டியல் சேதமடைந்துள்ளது: { $technical-details }
   *[raw] பட்டியல் கிடைக்கவில்லை, திருத்தங்கள் சேமிக்கப்படாது: { $technical-details }
}
backup-catalog-open-problem = { $kind ->
    [restore-from-itself] பட்டியலைத் திறக்க முடியாது: இந்த கோப்பே பட்டியலாகும். ஒரு காப்புப்பிரதியைத் தேர்ந்தெடுக்கவும்
    [backup-missing] பட்டியலைத் திறக்க முடியாது: காப்புப்பிரதி காணாமல் போய்விட்டது: { $path }
    [damaged-copy] பட்டியலைத் திறக்க முடியாது: நகல் அசல் கோப்பிலிருந்து வேறுபடுகிறது
    [catalog-unsupported-version] பட்டியலைத் திறக்க முடியாது: பட்டியல் வடிவப் பதிப்பு { $found }, ஆதரிக்கப்படும் பதிப்பு { $supported }-ஐ விட புதியதாக உள்ளது
    [catalog-not-found] பட்டியலைத் திறக்க முடியாது: பட்டியல் இந்தப் பாதையில் கண்டறியப்படவில்லை: { $path }
    [catalog-in-use] பட்டியலைத் திறக்க முடியாது: பட்டியல் பயன்பாட்டில் உள்ளது
    [catalog-damaged] பட்டியலைத் திறக்க முடியாது: பட்டியல் சேதமடைந்துள்ளது: { $technical-details }
   *[raw] பட்டியலைத் திறக்க முடியாது: { $technical-details }
}
closing-backup-question = மூடும் முன் பட்டியலை காப்புப்பிரதி எடுக்கவா?
closing-backup-accept = காப்புப்பிரதி எடுத்து மூடு
closing-backup-without = காப்புப்பிரதி இல்லாமல் மூடு
closing-backup-failed-title = பட்டியல் காப்புப்பிரதி எடுக்கப்படவில்லை
closing-backup-close-anyway = எப்படியும் மூடு
closing-export-title = புகைப்படங்கள் இன்னும் ஏற்றுமதி செய்யப்படுகின்றன
closing-export-waiting-current = தற்போதைய புகைப்படத்திற்குப் பிறகு Lumenark மூடும்
closing-export-waiting = ஏற்றுமதிக்குப் பிறகு Lumenark மூடும்
closing-export-hint = இப்போது நிறுத்தினால், மீதமுள்ளவற்றை அடுத்த முறை தொடரலாம்.
closing-work-finish = முடி, பிறகு மூடு
closing-work-stop = நிறுத்தி மூடு
closing-work-cancel-hint = மூடாதே
updating-failed-title = நூலகம் காப்புப்பிரதி எடுக்கப்படவில்லை
updating-warning = Lumenark-இன் இந்தப் பதிப்பு உங்கள் நூலகத்தைப் புதுப்பிக்க வேண்டும். அதற்குப் பிறகு பழைய பதிப்புகள் அதைத் திறக்க முடியாது, மேலும் காப்புப்பிரதி இல்லாமல் உங்களால் திரும்பச் செல்ல முடியாது.
updating-continue = காப்புப்பிரதி இல்லாமல் புதுப்பி
updating-close = Lumenark-ஐ மூடு
# { $name } is a raw chosen filename; { $time } is a raw formatted timestamp.
backup-restore-file-question = { $name }-ஐ மீட்டெடுக்கவா?
backup-restore-list-question = { $time } இருந்து காப்புப்பிரதியை மீட்டெடுக்கவா?
backup-restore-question-text = நூலகம் மற்றும் அனைத்து திருத்தங்களும் அப்போது இருந்தபடியே திரும்பச் செல்லும். அப்போதிலிருந்து மாற்றங்கள் இழக்கப்படும், இப்போது உருவாக்கப்படும் காப்புப்பிரதியை மீட்டெடுத்தால் தவிர. புகைப்பட கோப்புகள் மாறாது. இறக்குமதி வரலாறு அழிக்கப்படும், முடிக்கப்படாத இறக்குமதிகளுடையதும் உட்பட.
backup-restore-accept = மீட்டெடு
backup-restore-with-settings = அமைப்புகள் மற்றும் முன்னமைவுகளையும் மீட்டெடு
backup-restore-with-settings-hint = காணாமல் போன வண்ண சுயவிவரங்களையும் (ICC) சேர்க்கிறது. காப்புப்பிரதிகளின் அமைப்புகள் அப்படியே இருக்கும்
backup-restore-missing-add-ons = காணாமல் போன லுக்குகள், கேமரா சுயவிவரங்கள் மற்றும் செருகிகள் எப்போதும் சேர்க்கப்படும்.
# One complete message owns all restore-report punctuation and word order.
# Presence keys are stable: zero/nonzero, missing/other, and none/present.
# { $count } and { $added } are numeric plural operands. { $added } is only an
# aggregate count: these legacy aggregate branches do not claim per-kind counts.
# { $damaged } is a raw path; { $problem } is rendered from its own stable status.
backup-restore-summary = பட்டியல் மீட்டெடுக்கப்பட்டது, உடன் { $count ->
    [one] { $count } புகைப்படம்
   *[other] { $count } புகைப்படங்கள்
}{ $damaged-kind ->
    [zero] { "" }
   *[nonzero] . சேதமடைந்தது { $damaged } என்ற பெயரில் வைக்கப்படுகிறது
}{ $settings-kind ->
    [missing] . காப்புப்பிரதியில் அமைப்புகள் மற்றும் முன்னமைவுகள் இல்லை
   *[other] { "" }
}{ $problem-kind ->
    [none] { "" }
   *[present] . { $problem }
}{ $added-kind ->
    [zero] { "" }
   *[nonzero] . சேர்க்கப்பட்டது { $added ->
        [one] { $added } லுக், சுயவிவரம் அல்லது செருகி
       *[other] { $added } லுக்குகள், சுயவிவரங்கள் அல்லது செருகிகள்
    }
}
backup-settings-restore-failed = அமைப்புகள் மற்றும் முன்னமைவுகள் மீட்டெடுக்கப்படவில்லை: { $technical-details }
backup-add-ons-title = சில புகைப்படங்கள் வேறுபட்டுத் தோற்றமளிக்கலாம்
backup-add-ons-missing-label = புகைப்படங்கள் இவற்றைப் பயன்படுத்துகின்றன, ஆனால் அவை இந்த கணினியில் இல்லை:
backup-add-ons-missing-help = மேம்பாட்டில் “லுக்குகள்” என்பதன் கீழ் லுக்குகள் மற்றும் கேமரா சுயவிவரங்களை இறக்குமதி செய், அமைப்புகளில் செருகிகளை நிறுவு. புகைப்படங்கள் அவற்றின் திருத்தங்களை வைத்திருக்கும், அதற்குப் பிறகு முன்பு போலவே தோற்றமளிக்கும்.
backup-add-ons-failed-label = இவை காப்புப்பிரதியில் சேதமடைந்துள்ளன, அல்லது சேமிக்க முடியவில்லை:
backup-add-ons-other-versions-label = இந்த செருகிகள் வேறு பதிப்பில் நிறுவப்பட்டுள்ளன, அது வைக்கப்பட்டது:
backup-add-on-failure-look-list = லுக்குகளின் பட்டியல்
backup-add-on-failure-plugin-disabled-list = அணைக்கப்பட்ட செருகிகளின் பட்டியல்
# Raw names and freshly rendered stable failure descriptions use these complete
# list messages. The recursive `rest` value is never cached.
backup-add-on-list-one = { $name }
backup-add-on-list-two = { $first }, { $second }
backup-add-on-list-many = { $first }, { $rest }

# Shared with the parent Import session; integration keeps one copy of each.
# { $technical-details } is a raw, untranslated diagnostic, identified as
# technical details and never claimed as translated.
technical-details = தொழில்நுட்ப விவரங்கள்: { $technical-details }

# One foreign develop field issue. { $property } and { $value } are raw,
# untranslated values. { $kind } is a stable app-side key. { $value-kind } is
# "zero" without a value and "nonzero" with one; the punctuation is in
# placeables so no quotation marks render literally.
develop-field-issue = { $property }: { $kind ->
    [invalid-value] செல்லாத மதிப்பு
    [out-of-range] ஆதரிக்கப்படும் வரம்பிற்கு வெளியே
    [duplicate-property] நகல் பண்பு
    [unsupported-process-version] ஆதரிக்கப்படாத செயல்முறை பதிப்பு
    [missing-process-version] செயல்முறை பதிப்பு இல்லை
    [conflicting-settings] முரண்படும் அமைப்புகள்
    [native-graph-present] இயல்பான Lumenark திருத்து வரைபடம் முன்னுரிமை பெறுகிறது
    [catalog-conflict] பட்டியல் திருத்தங்களுக்கு வெளிப்படையான உறுதிப்படுத்தல் தேவை
   *[unsupported-field] ஆதரிக்கப்படாத மேம்பாட்டுப் புலம்
}{ $value-kind ->
    [zero] { "" }
   *[nonzero] { " (" }{ $value }{ ")" }
}

# Shared count messages; integration keeps one copy of each. Photo-only counts
# use status-photo-count above.
status-video-count = { $count ->
    [one] { $count } வீடியோ
   *[other] { $count } வீடியோக்கள்
}
status-photo-and-video-count = { $photos ->
    [one] { $photos } புகைப்படம்
   *[other] { $photos } புகைப்படங்கள்
} மற்றும் { $videos ->
    [one] { $videos } வீடியோ
   *[other] { $videos } வீடியோக்கள்
}

# Generic action labels shared by several Library dialogs.
action-save = சேமி
action-add = சேர்
action-delete = நீக்கு
action-edit = திருத்து
action-remove = அகற்று
action-replace = மாற்று
action-rename = மறுபெயரிடு
action-change = மாற்று
action-stop = நிறுத்து
action-merge = இணை
library-stopping = நிறுத்துகிறது…

# Library module: the view, grid, loupe, and compare. Filenames, paths, and
# raw diagnostics are values, not translated fragments.
library-error-read = நூலகத்தைப் படிக்க முடியவில்லை: { $technical-details }
library-error-change = நூலகத்தை மாற்ற முடியவில்லை: { $technical-details }
library-status-opening-video = வீடியோ பிளேயரில் { $filename } திறக்கப்படுகிறது…
library-status-removed-from-folder = கோப்புறையிலிருந்து அகற்றப்பட்டது: { $count ->
    [one] { $count } புகைப்படம்
   *[other] { $count } புகைப்படங்கள்
}
library-status-keyword-removed = திறவுச்சொல் அகற்றப்பட்டது: { $count ->
    [one] { $count } புகைப்படம்
   *[other] { $count } புகைப்படங்கள்
}
library-not-available = நூலகம் கிடைக்கவில்லை. நீங்கள் தனிப்பட்ட புகைப்படங்களை இன்னும் திறக்கலாம்.
library-open-photo = புகைப்படத்தைத் திற…
library-no-match = வடிப்பானுடன் எந்த புகைப்படமும் பொருந்தவில்லை.
library-no-photos-here = இங்கே புகைப்படங்கள் இல்லை. அவற்றைச் சேர்க்க சிலவற்றை ஒரு கோப்புறையின் மீது இழுத்துச் செல்.
library-empty = உங்கள் நூலகம் காலியாக உள்ளது
library-import-photos = புகைப்படங்களை இறக்குமதி செய்…
library-copy-badge = நகல் { $variant }
library-new-feedback-badge = 💬 { $count } புதியவை
library-missing = இல்லை
library-open = திற
library-export = ஏற்றுமதி…
library-export-hint = தேர்ந்தெடுக்கப்பட்ட புகைப்படங்களை ஏற்றுமதி செய்
library-edits-menu = திருத்தங்கள்
library-edits-menu-hint = திருத்தங்களை நகலெடு மற்றும் ஒட்டு, முன்னமைவுகளைப் பயன்படுத்து, அல்லது மறுஅமை
library-folders-menu = கோப்புறைகள்
library-change-capture-time = பதிவு நேரத்தை மாற்று…
library-change-capture-time-hint = கேமராவின் கடிகாரம் தவறாக இருந்தால்
library-remove-from-library = நூலகத்திலிருந்து அகற்று…
library-delete-from-disk = ⚠ வட்டிலிருந்து நீக்கு…
library-delete-from-disk-hint = அசல்கள், XMP துணைக்கோப்புகள் மற்றும் RAW+JPEG துணைகளை OS குப்பைக்கு நகர்த்து. இது பட்டியல்-மட்டுமே அகற்றல் அல்ல
library-open-hint-video = இந்த வீடியோவை கணினியின் இயல்புநிலை பிளேயரில் இயக்கு
library-open-hint-awaited = இந்தப் புகைப்படத்தின் முன்னோட்டத்தைக் காட்டு
library-open-hint-edit = இந்தப் புகைப்படத்தைத் திருத்து
library-no-preview = முன்னோட்டம் இல்லை
library-missing-codec-heic = { $os ->
    [linux] HEIC புகைப்படங்களுக்கு HEVC-க்கான டிகோடருடன் libheif தேவை. Fedora-வில், RPM Fusion-இலிருந்து libheif-freeworld-ஐ நிறுவவும்; Ubuntu மற்றும் Debian-இல், libheif1 மற்றும் libheif-plugin-libde265. பிறகு பயன்பாட்டை மீண்டும் தொடங்கவும்
    [windows] HEIC புகைப்படங்களுக்கு Microsoft Store-இலிருந்து “HEIF Image Extensions” மற்றும் “HEVC Video Extensions” தேவை. பிறகு பயன்பாட்டை மீண்டும் தொடங்கவும்
    [macos] HEIC புகைப்படங்களுக்கு கணினி HEVC டிகோடர் தேவை. பிறகு பயன்பாட்டை மீண்டும் தொடங்கவும்
   *[other] HEIC புகைப்படங்களை இந்த கணினியில் திறக்க முடியாது
}
library-missing-codec-avif = { $os ->
    [linux] AVIF புகைப்படங்களுக்கு AV1 டிகோடருடன் libheif தேவை. libheif மற்றும் அதன் AV1 டிகோடர் செருகியை நிறுவவும் (தொகுப்பு பெயர்கள் விநியோகத்தைப் பொறுத்து வேறுபடும்). பிறகு பயன்பாட்டை மீண்டும் தொடங்கவும்
    [windows] AVIF புகைப்படங்களுக்கு நிறுவப்பட்ட AV1 டிகோடருடன் libheif தேவை. பிறகு பயன்பாட்டை மீண்டும் தொடங்கவும்
    [macos] AVIF புகைப்படங்களுக்கு நிறுவப்பட்ட AV1 டிகோடருடன் libheif தேவை. பிறகு பயன்பாட்டை மீண்டும் தொடங்கவும்
   *[other] AVIF புகைப்படங்களுக்கு நிறுவப்பட்ட AV1 டிகோடருடன் libheif தேவை. பிறகு பயன்பாட்டை மீண்டும் தொடங்கவும்
}
library-missing-codec-jxl = { $os ->
    [linux] JPEG XL புகைப்படங்களுக்கு libjxl தேவை. Fedora-வில், libjxl-ஐ நிறுவவும்; Ubuntu மற்றும் Debian-இல், libjxl0.7 அல்லது libjxl0.11. பிறகு பயன்பாட்டை மீண்டும் தொடங்கவும்
    [windows] JPEG XL புகைப்படங்களுக்கு libjxl தேவை. உங்கள் இயக்க முறைமைக்கான JPEG XL நூலகத்தை நிறுவவும், எடுத்துக்காட்டாக macOS-இல் Homebrew உடன். பிறகு பயன்பாட்டை மீண்டும் தொடங்கவும்
    [macos] JPEG XL புகைப்படங்களுக்கு libjxl தேவை. உங்கள் இயக்க முறைமைக்கான JPEG XL நூலகத்தை நிறுவவும், எடுத்துக்காட்டாக macOS-இல் Homebrew உடன். பிறகு பயன்பாட்டை மீண்டும் தொடங்கவும்
   *[other] JPEG XL புகைப்படங்களுக்கு libjxl தேவை. உங்கள் இயக்க முறைமைக்கான JPEG XL நூலகத்தை நிறுவவும், எடுத்துக்காட்டாக macOS-இல் Homebrew உடன். பிறகு பயன்பாட்டை மீண்டும் தொடங்கவும்
}
library-missing-codec-webp-decode = { $os ->
    [linux] WebP புகைப்படங்களுக்கு libwebp தேவை. Fedora-வில், libwebp-ஐ நிறுவவும்; Ubuntu மற்றும் Debian-இல், libwebp7. பிறகு பயன்பாட்டை மீண்டும் தொடங்கவும்
    [windows] WebP புகைப்படங்களுக்கு libwebp தேவை. உங்கள் இயக்க முறைமைக்கான WebP நூலகத்தை நிறுவவும், எடுத்துக்காட்டாக macOS-இல் Homebrew உடன். பிறகு பயன்பாட்டை மீண்டும் தொடங்கவும்
    [macos] WebP புகைப்படங்களுக்கு libwebp தேவை. உங்கள் இயக்க முறைமைக்கான WebP நூலகத்தை நிறுவவும், எடுத்துக்காட்டாக macOS-இல் Homebrew உடன். பிறகு பயன்பாட்டை மீண்டும் தொடங்கவும்
   *[other] WebP புகைப்படங்களுக்கு libwebp தேவை. உங்கள் இயக்க முறைமைக்கான WebP நூலகத்தை நிறுவவும், எடுத்துக்காட்டாக macOS-இல் Homebrew உடன். பிறகு பயன்பாட்டை மீண்டும் தொடங்கவும்
}
library-missing-codec-webp-export = { $os ->
    [linux] WebP ஏற்றுமதிக்கு libwebp மற்றும் libwebpmux தேவை. Fedora-வில், libwebp-ஐ நிறுவவும்; Ubuntu மற்றும் Debian-இல், libwebp7 மற்றும் libwebpmux3. பிறகு பயன்பாட்டை மீண்டும் தொடங்கவும்
    [windows] WebP ஏற்றுமதிக்கு libwebp மற்றும் libwebpmux தேவை. உங்கள் இயக்க முறைமைக்கான இரண்டு WebP நூலகங்களையும் நிறுவவும், எடுத்துக்காட்டாக macOS-இல் Homebrew உடன். பிறகு பயன்பாட்டை மீண்டும் தொடங்கவும்
    [macos] WebP ஏற்றுமதிக்கு libwebp மற்றும் libwebpmux தேவை. உங்கள் இயக்க முறைமைக்கான இரண்டு WebP நூலகங்களையும் நிறுவவும், எடுத்துக்காட்டாக macOS-இல் Homebrew உடன். பிறகு பயன்பாட்டை மீண்டும் தொடங்கவும்
   *[other] WebP ஏற்றுமதிக்கு libwebp மற்றும் libwebpmux தேவை. உங்கள் இயக்க முறைமைக்கான இரண்டு WebP நூலகங்களையும் நிறுவவும், எடுத்துக்காட்டாக macOS-இல் Homebrew உடன். பிறகு பயன்பாட்டை மீண்டும் தொடங்கவும்
}
library-not-for-videos = இது புகைப்படங்களுடன் மட்டுமே வேலை செய்யும். ஒரு வீடியோவை இயக்க இருமுறை சொடுக்கவும்
library-back-to-grid = கட்டத்திற்குத் திரும்பு (Esc)
library-no-reference-photo = குறிப்பு புகைப்படம் இல்லை
library-loading = ஏற்றுகிறது…
library-reference = குறிப்பு
library-candidate = வேட்பாளர்
library-previous-candidate = முந்தைய வேட்பாளர் (இடது அம்பு விசை)
library-next-candidate = அடுத்த வேட்பாளர் (வலது அம்பு விசை)
library-right-filename = வலது: { $filename }
library-no-photo-selected = எந்த புகைப்படமும் தேர்ந்தெடுக்கப்படவில்லை
library-back-to-grid-button = கட்டத்திற்குத் திரும்பு
library-previous-photo = முந்தைய புகைப்படம் (இடது அம்பு விசை)
library-next-photo = அடுத்த புகைப்படம் (வலது அம்பு விசை)
library-position-of = { $position } / { $total }
library-grid = கட்டம்
library-error-compare-preview = ஒப்பீட்டு முன்னோட்டத்தைப் புதுப்பிக்க முடியவில்லை: { $technical-details }
library-error-preview-update = முன்னோட்டத்தைப் புதுப்பிக்க முடியவில்லை: { $technical-details }

# Library sidebar: places, folder and keyword trees, and their menus. Node
# names are user content and stay raw. { $shared } is "yes" or "no".
library-watch-folder = ஒரு கோப்புறையைக் கவனி…
library-watch-folder-hint = ஒரு கோப்புறையில் தோன்றியவுடன் புதிய புகைப்படங்களை இறக்குமதி செய், எடுத்துக்காட்டாக இணைக்கப்பட்ட கேமராவுடன் புகைப்படம் எடுக்கும்போது
library-find-similar = ஒத்த புகைப்படங்களைக் கண்டுபிடி…
library-find-similar-hint = இப்போது காட்டப்படும் புகைப்படங்கள் எப்படி தோற்றமளிக்கின்றன என்பதை ஒப்பிடுகிறது, எடுத்துக்காட்டாக சிறிய நகல்களைக் கண்டுபிடிக்க. இது ஒவ்வொரு புகைப்படத்தையும் ஒருமுறை படிக்கிறது, இதற்கு நீண்ட நேரம் ஆகலாம், ஆனால் நீங்கள் தீர்மானிக்கும் வரை எதுவும் மாறாது
library-all-photos = அனைத்து புகைப்படங்கள்
library-unsorted = எந்த கோப்புறையிலும் இல்லை
library-projects = திட்டங்கள்
library-folders = கோப்புறைகள்
library-keywords = திறவுச்சொற்கள்
library-projects-empty = ஒரு பணி தொகுப்பை குழுவாக்க ஒரு திட்டத்தை உருவாக்கு.
library-folders-empty = ஒரு கோப்புறையை உருவாக்கு, பிறகு புகைப்படங்களை அதன் மீது இழுத்துச் செல்.
library-keywords-empty = அவற்றுக்கு திறவுச்சொற்களைச் சேர்க்க புகைப்படங்களைத் தேர்ந்தெடு.
library-project-settings-title = திட்ட அமைப்புகள்
library-default-develop-preset = இயல்புநிலை மேம்பாட்டு முன்னமைவு
library-default-develop-preset-hint = திருத்தங்கள் இல்லாத புகைப்படம் இந்த திட்டத்திற்குள் திறக்கப்படும்போது பயன்படுத்தப்படும்
library-export-preset = ஏற்றுமதி முன்னமைவு
library-export-preset-hint = இந்த திட்டத்தின் புகைப்படங்கள் ஏற்றுமதி செய்யப்படும்போது பயன்படுத்தப்படும்
library-project-disk-folder = வட்டில் உள்ள கோப்புறை
library-project-disk-folder-hint = இந்த திட்டத்தின் கோப்புகளுக்காக, அதாவது புதிய புகைப்படங்கள் மற்றும் ஏற்றுமதிகள். இருக்கும் கோப்புகள் அவற்றின் இடத்திலேயே இருக்கும்
library-project-disk-folder-none = எதுவுமில்லை. ஒரு கோப்புறையைத் தேர்ந்தெடு அல்லது அதன் பாதையை உள்ளிடு
library-project-disk-folder-note = இதில் கோப்புகள் மட்டுமே உள்ளன. திருத்தங்கள், மதிப்பீடுகள் மற்றும் திறவுச்சொற்கள் நூலகத்தில் இருக்கும், எனவே கோப்புறையின் நகலில் அவை இருக்காது.
library-project-originals-name = புதிய புகைப்படங்களுக்கான துணைகோப்புறை
library-project-exports-name = ஏற்றுமதிகளுக்கான துணைகோப்புறை
library-project-folder-used = இந்த கோப்புறை “{ $project }” திட்டத்திற்குரியது, அதன் கோப்புறைக்குள் உள்ளது, அல்லது அதைக் கொண்டுள்ளது. வேறொன்றைத் தேர்ந்தெடு.
library-project-folder-names = துணைகோப்புறைகளுக்கு / அல்லது : போன்ற எழுத்துகள் இல்லாத இரண்டு வெவ்வேறு பெயர்கள் தேவை
library-project-folder-missing = இந்த கோப்புறையும் அதைச் சுற்றி உள்ளதும் இல்லை, அல்லது அவற்றின் இயக்கி இணைக்கப்படவில்லை.
library-project-folder-relative = கோப்புறையின் முழு பாதையையும் உள்ளிடு.
library-project-folder-on-camera = இந்த கோப்புறை ஒரு கேமரா அல்லது நினைவக அட்டையில் உள்ளது. இந்த கணினி அல்லது வேறு இயக்ககத்தில் ஒன்றைத் தேர்ந்தெடு.
library-project-folder-failed = கோப்புறையை உருவாக்க முடியவில்லை: { $technical-details }
library-project-folder-lost = இந்த திட்டத்தின் கோப்புறை அங்கே இல்லை. அதன் இயக்கி இணைக்கப்படாமல் இருக்கலாம். அது நகர்த்தப்பட்டிருந்தால் அல்லது மறுபெயரிடப்பட்டிருந்தால், அதன் புதிய இடத்தைத் தேர்ந்தெடு மற்றும் சேமி: அதே உள்ளடக்கம் உள்ள புகைப்படங்கள் அங்கே மீண்டும் கண்டறியப்படும்.
library-project-all-inside = இந்த திட்டத்தின் அனைத்து புகைப்படங்களும் இதில் சேமிக்கப்பட்டுள்ளன
library-project-elsewhere = { $total } புகைப்படங்களில் { $count } வேறெங்கோ சேமிக்கப்பட்டுள்ளன
library-show-them = அவற்றைக் காட்டு
library-only-elsewhere = திட்டத்தின் வட்டில் உள்ள கோப்புறைக்கு வெளியே உள்ள புகைப்படங்கள் மட்டுமே காட்டப்படுகின்றன
library-show-all-again = அனைத்தையும் காட்டு
library-status-already-in = ஏற்கனவே { $name } இல் உள்ளது
library-status-added-to = { $name } க்கு சேர்க்கப்பட்டது { $count ->
    [one] { $count } புகைப்படம்
   *[other] { $count } புகைப்படங்கள்
}
library-delete-smart-folder-title = ஸ்மார்ட் கோப்புறை { $name }-ஐ நீக்கவா?
library-delete-smart-folder-text = { $shared ->
    [yes] அனைத்து புகைப்படங்களும் நூலகத்தில் இருக்கும். இது இங்கே இனி ஒத்திசைக்கப்படாது, ஆனால் Hub-இலும் மற்ற கணினிகளிலும் இருக்கும். Lumenark-ஐ மூடும் வரை இதை செயல்தவிர்க்கலாம்.
   *[no] அனைத்து புகைப்படங்களும் நூலகத்தில் இருக்கும். Lumenark-ஐ மூடும் வரை இதை செயல்தவிர்க்கலாம்.
}
library-delete-folder-title = கோப்புறை { $name }-ஐ நீக்கவா?
library-delete-folder-text = { $shared ->
    [yes] அதன் துணைகோப்புறைகளும் நீக்கப்படும். அனைத்து புகைப்படங்களும் நூலகத்தில் இருக்கும். இது இங்கே இனி ஒத்திசைக்கப்படாது, ஆனால் Hub-இலும் மற்ற கணினிகளிலும் இருக்கும். Lumenark-ஐ மூடும் வரை இதை செயல்தவிர்க்கலாம்.
   *[no] அதன் துணைகோப்புறைகளும் நீக்கப்படும். அனைத்து புகைப்படங்களும் நூலகத்தில் இருக்கும். Lumenark-ஐ மூடும் வரை இதை செயல்தவிர்க்கலாம்.
}
library-delete-keyword-title = திறவுச்சொல் { $name }-ஐ நீக்கவா?
library-delete-keyword-text = இது அதனுள் உள்ள திறவுச்சொற்களுடன் அனைத்து புகைப்படங்களிலிருந்தும் அகற்றப்படும். புகைப்படங்கள் நூலகத்தில் இருக்கும். Lumenark-ஐ மூடும் வரை இதை செயல்தவிர்க்கலாம்.
library-folders-hint = கோப்புறைகள் Lumenark-இல் மட்டுமே உள்ளன. ஒரு புகைப்படம் அவற்றில் பலவற்றில் இருக்கலாம், மேலும் அதன் கோப்பு ஒருபோதும் நகர்த்தப்படாது
library-keywords-hint = ஒரு திறவுச்சொல் உள்ள புகைப்படம் அதைச் சுற்றியுள்ள திறவுச்சொற்களாலும் கண்டறியப்படும்
library-header-menu-hint = கீழே என்ன தேர்ந்தெடுக்கப்பட்டுள்ளது என்பதை மாற்று
library-header-menu-disabled-hint = முதலில் கீழே ஏதாவது ஒன்றைத் தேர்ந்தெடு
library-new-folder-hint = புதிய கோப்புறை
library-new-keyword-hint = புதிய திறவுச்சொல்
library-shared-project-locked = இந்த பகிரப்பட்ட திட்டத்தை நீங்கள் மாற்ற முடியாது
library-shared-project-menu = பகிரப்பட்ட திட்டம்…
library-invite-members = அழைப்பு மற்றும் உறுப்பினர்கள்…
library-members = உறுப்பினர்கள்…
library-sync-now = இப்போது ஒத்திசை
library-stop-sharing = பகிர்வதை நிறுத்து…
library-leave = வெளியேறு…
library-share = பகிர்…
library-edit-rule = விதியைத் திருத்து
library-project-settings-menu = திட்ட அமைப்புகள்…
library-import-into-folder = கோப்புறையில் இறக்குமதி செய்…
library-new-subfolder = புதிய துணைகோப்புறை
library-new-keyword-inside = உள்ளே புதிய திறவுச்சொல்
library-move-to = நகர்த்து
library-top-level = மேல் மட்டம்
library-merge-into = உள்ளே இணை
library-merge-into-hint = அனைத்து புகைப்படங்களிலும் இந்த திறவுச்சொல்லை வேறொன்றால் மாற்று
library-delete-menu = நீக்கு…
library-none-choice = — எதுவுமில்லை —

# Library filter bar and smart-folder rule editing. { $color } is a stable
# app-side key (the canonical catalog value), not translated data.
library-search-hint = தேடு
library-at-least = குறைந்தது
library-flag-picks = தேர்வுகள்
library-flag-none = கொடி இல்லை
library-flag-rejects = நிராகரிப்புகள்
library-flag-pick = தேர்வு
library-flag-reject = நிராகரி
library-date-from = இருந்து
library-date-to = வரை
library-any-time = எந்த நேரமும்
library-last-days = கடைசி { $days } நாட்கள்
library-any-camera = எந்த கேமராவும்
library-any-lens = எந்த லென்ஸும்
library-selected-cameras = { $count } கேமராக்கள்
library-selected-lenses = { $count } லென்ஸ்கள்
library-clear-filter = வடிப்பானை அழி
library-shown-selected = { $shown } / { $total } காட்டப்படுகின்றன, { $selected } தேர்ந்தெடுக்கப்பட்டன
library-select-all = அனைத்தையும் தேர்ந்தெடு
library-select-none = எதையும் தேர்ந்தெடுக்காதே
library-save-as-smart-folder = ஸ்மார்ட் கோப்புறையாக சேமி
library-save-as-smart-folder-hint = இப்போது காட்டப்படும் புகைப்படங்களையும் பொருந்தும் புதியவற்றையும் எப்போதும் கொண்டிருக்கும் ஒரு கோப்புறை
library-rule-of = { $name }-இன் விதி:
library-rule-hint = இடதுபுறம் ஒரு கோப்புறை அல்லது திறவுச்சொல்லையும் மேலே ஒரு வடிப்பானையும் தேர்ந்தெடு.
library-save-rule = விதியை சேமி
library-save-rule-disabled-hint = ஒரு ஸ்மார்ட் கோப்புறை வேறு ஸ்மார்ட் கோப்புறையை அடிப்படையாகக் கொண்டிருக்க முடியாது
library-match-all = அனைத்தும்
library-match-all-hint = அனைத்து நிபந்தனைகளும் பூர்த்தி செய்யப்பட வேண்டும் (AND)
library-match-any = எதுவும்
library-match-any-hint = எந்த நிபந்தனையும் பூர்த்தி செய்யப்படலாம் (OR)
library-photo-size-hint = புகைப்படங்களின் அளவு
library-second-window-hint = தேர்ந்தெடுக்கப்பட்ட புகைப்படத்தை வேறு திரையில் பெரிதாகக் காட்டு
library-second-window = இரண்டாவது சாளரம்
library-focus-mode-hint = பேனல்கள் இல்லாமல் புகைப்படத்தை மட்டும் காட்டு
library-focus-mode = கவன முறை
library-select-photo-first = முதலில் ஒரு புகைப்படத்தைத் தேர்ந்தெடு
library-compare = ஒப்பிடு
library-compare-hint = இரண்டு புகைப்படங்களை பக்கவாட்டில் ஒப்பிடு
library-loupe = லூப்
library-loupe-hint = தேர்ந்தெடுக்கப்பட்ட புகைப்படத்தைப் பெரிதாகக் காட்டு
library-grid-hint = சிறிய புகைப்படங்களைக் காட்டு
library-date-hint = ஆண்டு-மாதம்-நாள்
library-color-label = { $color ->
    [red] சிவப்பு
    [orange] ஆரஞ்சு
    [yellow] மஞ்சள்
    [green] பச்சை
    [blue] நீலம்
    [purple] ஊதா
   *[magenta] மெஜந்தா
}

# Library details panel. Keyword paths and file names are user content.
library-select-photo-hint = அதற்கு மதிப்பிட அல்லது கோப்புறைகளில் சேர்க்க ஒரு புகைப்படத்தைத் தேர்ந்தெடு.
library-double-click-hint = அதைத் திருத்த ஒரு புகைப்படத்தை, அல்லது இயக்க ஒரு வீடியோவை இருமுறை சொடுக்கவும்.
library-edits-menu-button = திருத்தங்கள் ⏷
library-folders-menu-button = கோப்புறைகள் ⏷
library-shared-no-edit = பகிரப்பட்ட திட்டங்களின் இந்தப் புகைப்படங்களில் சிலவற்றை நீங்கள் திருத்த முடியாது.
library-suggest-keywords = திறவுச்சொற்களைப் பரிந்துரை
library-suggest-keywords-hint = தேர்ந்தெடுக்கப்பட்ட புகைப்படங்களுக்கு AI திறவுச்சொற்களைக் கண்டுபிடிக்க விடு
library-file-missing = கோப்பு இல்லை
library-file = கோப்பு
library-jpeg = JPEG
library-taken = எடுக்கப்பட்டது
library-size = அளவு
# An example of a keyword below another one.
library-keyword-example-hint = இடங்கள்/இத்தாலி
library-keyword-remove-hint = { $path }{ "\u000A" }அகற்ற சொடுக்கவும்
library-keyword-removable = { $name } ✖
library-keyword-removable-count = { $name } ({ $count }) ✖
library-new-folder-button = + புதிய கோப்புறை
library-remove-from-folder = இந்த கோப்புறையிலிருந்து அகற்று
library-remove-from-folder-hint = புகைப்படம் நூலகத்திலும் அதன் மற்ற கோப்புறைகளிலும் இருக்கும்

# Library capture-time dialog. Dates, offsets, and zone names are raw values;
# EXIF and XMP are technical tokens.
library-capture-time-title = { $count ->
    [one] { $count } புகைப்படத்தின்
   *[other] { $count } புகைப்படங்களின்
} பதிவு நேரத்தை மாற்று
library-capture-time-originals-stay = அசல் கோப்புகள் அப்படியே இருக்கும்.
library-capture-time-local-unchanged = உள்ளூர் தேதி மற்றும் நேர மதிப்புகள் மாறாமல் இருக்கும்.
library-unknown = தெரியாதது
library-new-utc-offset = புதிய UTC நேர வேறுபாடு: { $offset }
library-capture-time-restore-original = அதன் நேர வேறுபாடு மற்றும் நேர மண்டலம் உட்பட, அசல் கோப்பு மதிப்பை மீட்டெடு.
library-capture-time-offset-error = +02:00 அல்லது -05:30 போன்ற வேறுபாட்டை உள்ளிடு, அல்லது காலியாக விடு
library-capture-time-exact-error = 2025-12-31 18:30:00 போன்ற தேதி மற்றும் நேரத்தை உள்ளிடு
library-reset-to-original = அசலுக்கு மறுஅமை
library-move-by-amount = ஒரு அளவால் நகர்த்து
library-move-by-amount-hint = எடுத்துக்காட்டாக தவறான நேர மண்டலத்துடன் ஒரு பயணத்திற்குப் பிறகு
library-later = பிறகு
library-earlier = முன்பு
library-days = நாட்கள்
library-hours = மணிகள்
library-minutes = நிமிடங்கள்
library-seconds = வினாடிகள்
library-exact-time-of-photo = ஒரு புகைப்படத்தின் சரியான நேரத்தை உள்ளிடு
library-exact-time-hint = எடுத்துக்காட்டாக புகைப்படத்தில் உள்ள கடிகாரத்தின், அல்லது வேறு கேமராவிலிருந்து
library-others-move-same = மற்றவை அதே அளவால் நகரும்.
library-year-month-day-hours-minutes = ஆண்டு-மாதம்-நாள் மணி:நிமிடங்கள்
library-change-utc-offset = UTC நேர வேறுபாட்டை மாற்று
library-change-utc-offset-hint = எடுத்துக்காட்டாக +02:00 அல்லது -05:30. பெயரிடப்பட்ட மண்டலங்கள் மாற்றப்படாது.
library-offset-empty-hint = வேறுபாடு தெரியாதபோது காலியாக விடு. உள்ளூர் நேரங்கள் மாறாமல் இருக்கும்.
library-same-offset-all = அதே வேறுபாடு ஒவ்வொரு தேர்ந்தெடுக்கப்பட்ட புகைப்படத்திற்கும் பயன்படுத்தப்படும்.
library-previous-photo-hint = முந்தைய புகைப்படம்
library-next-photo-hint = அடுத்த புகைப்படம்
library-photo = புகைப்படம்
library-now = இப்போது
library-new = புதியது
library-stays-as-it-is = அப்படியே இருக்கும்
library-and-more = மற்றும் மேலும் { $count }
library-no-time-to-change = மாற்ற நேரம் இல்லாமல், எனவே அவை அப்படியே இருக்கும்: { $count ->
    [one] { $count } புகைப்படம்
   *[other] { $count } புகைப்படங்கள்
}
library-status-capture-time-changed = பதிவு நேரம் மாற்றப்பட்டது: { $count ->
    [one] { $count } புகைப்படம்
   *[other] { $count } புகைப்படங்கள்
}
library-status-capture-time-offset-changed = பதிவு நேர வேறுபாடு மாற்றப்பட்டது: { $count ->
    [one] { $count } புகைப்படம்
   *[other] { $count } புகைப்படங்கள்
}
library-status-capture-time-reset = பதிவு நேரம் மறுஅமைந்தது: { $count ->
    [one] { $count } புகைப்படம்
   *[other] { $count } புகைப்படங்கள்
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
        [estimated] கோப்பு மாற்றத்திலிருந்து மதிப்பிடப்பட்டது
        [edited] திருத்தப்பட்டது
       *[legacy] மரபு
    }
    [offset-provenance] { $time } — { $offset }, { $provenance-kind ->
        [none] { "" }
        [exif] EXIF
        [xmp] XMP
        [estimated] கோப்பு மாற்றத்திலிருந்து மதிப்பிடப்பட்டது
        [edited] திருத்தப்பட்டது
       *[legacy] மரபு
    }
    [zone-provenance] { $time } — { $zone }, { $provenance-kind ->
        [none] { "" }
        [exif] EXIF
        [xmp] XMP
        [estimated] கோப்பு மாற்றத்திலிருந்து மதிப்பிடப்பட்டது
        [edited] திருத்தப்பட்டது
       *[legacy] மரபு
    }
   *[offset-zone-provenance] { $time } — { $offset }, { $zone }, { $provenance-kind ->
        [none] { "" }
        [exif] EXIF
        [xmp] XMP
        [estimated] கோப்பு மாற்றத்திலிருந்து மதிப்பிடப்பட்டது
        [edited] திருத்தப்பட்டது
       *[legacy] மரபு
    }
}

# Library comment thread. Author names and comment bodies are user content.
library-comments = கருத்துகள்
library-comments-multiple = கருத்துகள் ஒரு நேரத்தில் ஒரு புகைப்படமாக திருத்தப்படுகின்றன. அதன் கருத்துகளைப் படித்து எழுத ஒரு புகைப்படத்தைத் தேர்ந்தெடு.
library-comments-video = இந்த பதிப்பில் வீடியோக்களுக்கு கருத்துகள் இல்லை.
library-no-comments-yet = இன்னும் கருத்துகள் இல்லை.
library-comment-signed-hint = புதிய கருத்துகள் “{ $author }” என கையொப்பமிடப்படும். ஒத்துழைப்பு அமைப்புகளில் பெயரை மாற்று.
library-write-comment = ஒரு கருத்தை எழுது
library-delete-comment-question = இந்த கருத்தை நீக்கவா?
library-status-comment-added = கருத்து சேர்க்கப்பட்டது
library-status-comment-saved = கருத்து சேமிக்கப்பட்டது
library-status-comment-deleted = கருத்து நீக்கப்பட்டது

# Library description and custom-field editors. { $field } and { $name } are
# stable keys or raw user content; custom field labels are user content.
library-description-field = { $field ->
    [title] தலைப்பு
    [caption] விளக்கம்
    [creator] உருவாக்குநர்
   *[copyright] பதிப்புரிமை
}
library-description-field-in-text = { $field ->
    [title] தலைப்பு
    [caption] விளக்கம்
    [creator] உருவாக்குநர்
   *[copyright] பதிப்புரிமை
}
library-gps-location-in-text = GPS இருப்பிடம்
library-custom-field = தனிப்பயன் புலம்
library-custom-field-in-text = “{ $name }”
library-remove-field-hint = { $field }-ஐ அகற்று
library-status-description-changed = { $field-kind ->
    [fixed] { $field ->
        [title] தலைப்பு
        [caption] விளக்கம்
        [creator] உருவாக்குநர்
        [location] GPS
       *[copyright] பதிப்புரிமை
    }
    [custom] { $name }
   *[custom-missing] தனிப்பயன் புலம்
} மாற்றப்பட்டது: { $count ->
    [one] { $count } புகைப்படம்
   *[other] { $count } புகைப்படங்கள்
}
library-remove-field-question = { $field }-ஐ அகற்று, { $count ->
    [one] { $count } புகைப்படத்திலிருந்து
   *[other] { $count } புகைப்படங்களிலிருந்து
}?
library-replace-field-question = { $field }-ஐ மாற்று, { $count ->
    [one] { $count } புகைப்படத்தில்
   *[other] { $count } புகைப்படங்களில்
}?
library-description-question-text = அவற்றில் சிலவற்றுக்கு ஏற்கனவே ஒன்று உள்ளது.
library-fill-creator-copyright = உருவாக்குநர் மற்றும் பதிப்புரிமையை நிரப்பு
library-fill-creator-copyright-hint = அவை இல்லாத இடங்களில் அமைப்புகளின் உரைகளைப் பயன்படுத்து
library-status-creator-copyright-changed = உருவாக்குநர் மற்றும் பதிப்புரிமை: { $count ->
    [one] { $count } புகைப்படம்
   *[other] { $count } புகைப்படங்கள்
} மாற்றப்பட்டன
library-custom-fields-button = தனிப்பயன் புலங்கள்…
library-custom-fields-hint = வாடிக்கையாளர் அல்லது பணி எண் போன்ற பிற தகவலுக்கான புலங்களைச் சேர்
library-fill-in-menu = நிரப்பு ⏷
library-fill-in-hint = இன்னும் மதிப்பு இல்லாத தனிப்பயன் புலங்களுக்கு ஒரு வார்ப்புருவைப் பயன்படுத்து
library-status-template-nothing = { $name }: நிரப்ப எதுவும் இல்லை
library-status-template-changed = { $name }: { $count ->
    [one] { $count } புகைப்படம்
   *[other] { $count } புகைப்படங்கள்
} மாற்றப்பட்டன
library-error-gps-location = இது GPS இருப்பிடம் அல்ல: 48.505, 2.26 போன்ற டிகிரிகளைப் பயன்படுத்து
library-different-values = வெவ்வேறு மதிப்புகள்
library-location-hint = 48.505, 2.26 போல
library-error-find-photos-without-metadata = மெட்டாடேட்டா இல்லாத புகைப்படங்களைக் கண்டுபிடிக்க முடியவில்லை: { $technical-details }
library-error-read-photos-metadata = புகைப்படங்களின் மெட்டாடேட்டாவைப் படிக்க முடியவில்லை: { $technical-details }
library-template-added-hint = உருவாக்குநர் அல்லது பதிப்புரிமை இல்லாத இறக்குமதி செய்யப்பட்ட புகைப்படங்களில் சேர்க்கப்பட்டது.
library-your-name-hint = உங்கள் பெயர்
library-copyright-hint = © { "{year}" } உங்கள் பெயர்
library-year-hint = { "{year}" } என்பது ஒரு புகைப்படம் எடுக்கப்பட்ட ஆண்டு.

# Library photo merging. { $kind } and { $projection } are stable app-side
# keys; file names are raw values.
library-merge-to-hdr = HDR-க்கு இணை…
library-merge-to-hdr-hint = வெவ்வேறு வெளிப்பாடுகளுடன் அதே காட்சியின் RAW புகைப்படங்களிலிருந்து ஒரு புகைப்படத்தை உருவாக்குகிறது. இதில் பிரகாசமான மற்றும் இருண்ட பகுதிகளில் விவரங்கள் உள்ளன, மேலும் இதை RAW புகைப்படம் போல திருத்தலாம்
library-merge-to-panorama = அகலக்காட்சிக்கு இணை…
library-merge-to-panorama-hint = மேலொட்டும் RAW புகைப்படங்களிலிருந்து ஒரு அகலமான புகைப்படத்தை உருவாக்குகிறது. இதை RAW புகைப்படம் போல திருத்தலாம்
library-status-merge-wait = மற்ற புகைப்படங்கள் இணைக்கப்படும் வரை காத்திரு
library-status-merge-select-two = குறைந்தது இரண்டு வெவ்வேறு புகைப்படங்களைத் தேர்ந்தெடு
library-merge-title = { $count ->
    [one] { $count } புகைப்படத்தை
   *[other] { $count } புகைப்படங்களை
} { $kind ->
    [hdr] HDR
   *[panorama] அகலக்காட்சி
}-ஆக இணை
library-merge-saved-as = இது புகைப்படங்களுக்கு அருகில் ஒரு DNG கோப்பாக சேமிக்கப்படுகிறது. அவை அப்படியே இருக்கும்.
library-merge-problem-raw-only = RAW புகைப்படங்களை மட்டுமே இணைக்க முடியும்
library-merge-problem-too-many = அதிகபட்சம் { $max } புகைப்படங்களைத் தேர்ந்தெடு
library-merge-problem-cameras = புகைப்படங்கள் வெவ்வேறு கேமராக்களிலிருந்து வந்தவை
library-status-merging = புகைப்படங்களை இணைக்கிறது…
library-status-merging-stopped = இணைப்பு நிறுத்தப்பட்டது
library-error-merge = புகைப்படங்களை இணைக்க முடியவில்லை: { $technical-details }
library-merge-progress = புகைப்படங்களை இணைக்கிறது
library-hdr-description = புதிய புகைப்படம் நடு வெளிப்பாடு உள்ளதைப் போல தோற்றமளிக்கிறது, ஆனால் பிரகாசமான மற்றும் இருண்ட பகுதிகளில் விவரங்களை வைத்திருக்கிறது. அவற்றைக் காட்ட, மேம்பாட்டில் வெளிப்பாட்டைக் குறைத்து நிழல்களை அதிகரிக்கவும்.
library-hdr-align = புகைப்படங்களை சீரமை
library-hdr-align-hint = முக்காலி இல்லாமல் எடுக்கப்பட்ட புகைப்படங்களுக்கு
library-hdr-remove-movement = இயக்கத்தை நீக்கு
library-hdr-remove-movement-hint = ஏதாவது நகர்ந்த ஒரு புகைப்படத்தை மட்டுமே பயன்படுத்துகிறது, எடுத்துக்காட்டாக நபர்கள் அல்லது இலைகள்
library-panorama-description = புகைப்படங்கள் மேலொட்ட வேண்டும், மூன்றில் ஒரு பங்கு சிறந்தது, மேலும் அதே இடத்திலிருந்து எடுக்கப்பட்டிருக்க வேண்டும். அவற்றின் வரிசை முக்கியமில்லை.
library-projection = வீச்சு
library-projection-name = { $projection ->
    [automatic] தானியங்கி
    [perspective] நேர்க்கோட்டு
    [cylinder] உருளை
   *[sphere] கோளம்
}
library-projection-hint = { $projection ->
    [automatic] புகைப்படங்கள் எவ்வளவு காட்டுகின்றன என்பதைப் பொறுத்து வீச்சைத் தேர்ந்தெடுக்கிறது
    [perspective] அனைத்து நேர்கோடுகளும் நேராக இருக்கும். குறுகிய காட்சிகளுக்கு
    [cylinder] செங்குத்து கோடுகள் நேராக இருக்கும். அகலமான காட்சிகளுக்கு
   *[sphere] அகலமாகவும் உயரமாகவும் உள்ள காட்சிகளுக்கு, சுற்றி முழுவதும் வரை
}
library-panorama-crop = வெற்று விளிம்புகளை வெட்டு
library-panorama-crop-hint = அகலக்காட்சியின் விளிம்புகள் நேராக இல்லை. இது இல்லாமல், அதைச் சுற்றியுள்ள பகுதிகள் கருப்பாக இருக்கும்
library-status-merged = { $name }-ஆக இணைக்கப்பட்டது{ $not-aligned-kind ->
    [zero] { "" }
   *[nonzero] { ". " }{ $not-aligned ->
        [one] { $not-aligned } புகைப்படம்
       *[other] { $not-aligned } புகைப்படங்கள்
    } சீரமைக்க முடியவில்லை
}

# Library missing-file search. Paths and reasons are raw values. { $state } is
# "stopped" or "finished"; the *-kind arguments are "zero" or "nonzero".
library-find-missing-file = காணாமல் போன கோப்பைக் கண்டுபிடி…
library-find-missing-file-hint = கோப்பு இப்போது எங்கே உள்ளது என்பதைத் தேர்ந்தெடு. அதே போல நகர்த்தப்பட்ட மற்ற காணாமல் போன புகைப்படங்களும் கண்டறியப்படும்
library-search-folder-button = காணாமல் போன கோப்புகளுக்கு ஒரு கோப்புறையைத் தேடு…
library-search-folder-hint = ஒரு கோப்புறையிலும் அதன் துணைகோப்புறைகளிலும் நூலகத்தின் அனைத்து காணாமல் போன கோப்புகளையும் பெயர் மற்றும் உள்ளடக்கத்தால் தேடுகிறது
library-missing-files = காணாமல் போன கோப்புகள்: { $count }
library-missing-files-hint = அவற்றின் கோப்புகள் நகர்த்தப்பட்டன, மறுபெயரிடப்பட்டன அல்லது நீக்கப்பட்டன, அல்லது அவற்றின் வட்டு இணைக்கப்படவில்லை
library-show-only-these = இவற்றை மட்டும் காட்டு
library-status-wait-search-import = தற்போதைய தேடல் அல்லது இறக்குமதி முடியும் வரை காத்திரு
library-status-looking-for-missing = காணாமல் போன கோப்புகளைத் தேடுகிறது…
library-error-check-files = கோப்புகளைச் சரிபார்க்க முடியவில்லை: { $technical-details }
library-error-no-file-found = கோப்பு எதுவும் மீண்டும் கண்டறியப்படவில்லை: { $technical-details }
library-stop-search = தேடலை நிறுத்து
library-progress-of = { $done } / { $total }
library-status-search-result = { $state ->
    [stopped] தேடல் நிறுத்தப்பட்டது
   *[finished] தேடல் முடிந்தது
}: { $found ->
    [one] { $found } புகைப்படம்
   *[other] { $found } புகைப்படங்கள்
} மீண்டும் கண்டறியப்பட்டது{ $companions-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $companions } RAW புகைப்படங்களின் JPEG
}{ $missing-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $missing } இன்னும் இல்லை
}{ $failed-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $failed } படிக்கப்படவில்லை
}{ $details-kind ->
    [zero] { "" }
   *[nonzero] { ": " }{ $technical-details }
}
library-find-file-dialog-title = { $name }-ஐக் கண்டுபிடி
library-search-folder-dialog-title = காணாமல் போன கோப்புகளுக்கு ஒரு கோப்புறையைத் தேடு

# Library RAW+JPEG pairs.
library-combine-pairs = RAW மற்றும் JPEG-ஐ இணை
library-combine-pairs-hint = அதே பெயரில் உள்ள தேர்ந்தெடுக்கப்பட்ட RAW மற்றும் JPEG அல்லது HEIC புகைப்படங்கள் ஒரே கோப்புறையில் இருந்தால் அல்லது ஒரே நேரத்தில் எடுக்கப்பட்டிருந்தால் ஒரு புகைப்படமாக மாறும். கோப்புகள் அவற்றின் இடத்திலேயே இருக்கும்
library-separate-pairs = RAW மற்றும் JPEG-ஐ பிரி
library-separate-pairs-hint = JPEG அதே மெட்டாடேட்டாவுடன் ஆனால் திருத்தங்கள் இல்லாமல் தனிப் புகைப்படமாக மாறும்
library-error-find-pairs = RAW மற்றும் JPEG ஜோடிகளைக் கண்டுபிடிக்க முடியவில்லை: { $technical-details }
library-status-pairs-not-combined-copies = இணைக்கப்படவில்லை, ஏனென்றால் JPEG-க்கு மெய்நிகர் நகல்கள் உள்ளன. முதலில் அவற்றை அகற்று
library-status-pairs-none-selected = அதே பெயர் உள்ள RAW மற்றும் JPEG புகைப்படங்கள் எதுவும் தேர்ந்தெடுக்கப்படவில்லை
library-status-pairs-combined = RAW மற்றும் JPEG இணைக்கப்பட்டன: { $count ->
    [one] { $count } புகைப்படம்
   *[other] { $count } புகைப்படங்கள்
}
library-error-combine-pairs = RAW மற்றும் JPEG-ஐ இணைக்க முடியவில்லை: { $technical-details }
library-pair-question-title = { $count ->
    [one] { $count } புகைப்படத்தின்
   *[other] { $count } புகைப்படங்களின்
} RAW மற்றும் JPEG-ஐ இணைக்கவா?
library-pair-question-text = RAW மற்றும் JPEG புகைப்படத்திற்கு வெவ்வேறு மதிப்பீடுகள், லேபிள்கள், கொடிகள் அல்லது உரைகள் உள்ளன, அல்லது JPEG-க்கு திருத்தங்கள் உள்ளன. எவற்றை வைக்க விரும்புகிறீர்கள்? இரண்டின் திறவுச்சொற்களும் கோப்புறைகளும் வைக்கப்படும்.
action-combine = இணை
library-pair-raw-choice = RAW புகைப்படத்தின் அவை
library-pair-raw-hint = JPEG புகைப்படத்தின் திருத்தங்கள் நீக்கப்படும். இதை செயல்தவிர்க்க முடியாது.
library-pair-jpeg-choice = JPEG புகைப்படத்தின் அவை
library-pair-jpeg-hint = அதற்கு திருத்தங்கள் இருந்தால், அவை RAW புகைப்படத்தின் திருத்தங்களை மாற்றும், அவை வரலாற்றில் இருக்கும். அவை RAW புகைப்படத்தில் வேறுபட்டுத் தோற்றமளிக்கலாம்.
library-error-separate-pairs = RAW மற்றும் JPEG-ஐ பிரிக்க முடியவில்லை: { $technical-details }
library-status-pairs-separated = RAW மற்றும் JPEG பிரிக்கப்பட்டன: { $count ->
    [one] { $count } புகைப்படம்
   *[other] { $count } புகைப்படங்கள்
}{ $failed-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $failed } தோல்வியடைந்தன
}{ $details-kind ->
    [zero] { "" }
   *[nonzero] { ": " }{ $technical-details }
}

# Library similar-photo search and review. { $state } is "stopped", "no-new",
# "none", or "found"; { $choice } is "skip", "replace", or "keep-both"; the
# *-kind and sep-* arguments are stable app-side keys.
library-status-looking-for-similar = ஒத்த புகைப்படங்களைத் தேடுகிறது…
library-error-find-similar = ஒத்த புகைப்படங்களைக் கண்டுபிடிக்க முடியவில்லை: { $technical-details }
library-similar-photos-button = ஒத்த புகைப்படங்கள்: { $count ->
    [one] { $count } குழு
   *[other] { $count } குழுக்கள்
}…
library-show-kept-button = முன்பு வைத்த { $count ->
    [one] { $count } புகைப்படத்தை
   *[other] { $count } புகைப்படங்களை
}காட்டு…
library-show-kept-hint = வைக்க விரும்பிய ஒத்த புகைப்படங்களைப் பற்றி மீண்டும் தீர்மானி
library-similar-stop-hint = ஏற்கனவே ஒப்பிடப்பட்ட புகைப்படங்கள் அடுத்த முறை மீண்டும் படிக்கப்படாது
library-similar-progress-hint = ஒத்த புகைப்படங்களைத் தேடுகிறது
library-status-similar-found = { $state ->
    [stopped] ஒத்த புகைப்படங்களுக்கான தேடல் நிறுத்தப்பட்டது. அடுத்தது அங்கிருந்து தொடரும்
    [no-new] { $count ->
        [one] { $count } புகைப்படத்தில்
       *[other] { $count } புகைப்படங்களில்
    } புதிய ஒத்த புகைப்படங்கள் இல்லை
    [none] { $count ->
        [one] { $count } புகைப்படத்தில்
       *[other] { $count } புகைப்படங்களில்
    } ஒத்த புகைப்படங்கள் இல்லை
   *[found] { $groups ->
        [one] { $groups } குழு
       *[other] { $groups } குழுக்கள்
    }, { $count ->
        [one] { $count } புகைப்படத்தில்
       *[other] { $count } புகைப்படங்களில்
    } உள்ள ஒத்த புகைப்படங்கள்
}{ $kept-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $kept } முன்பு வைக்கப்பட்டன
}{ $left-out-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $left-out } ஒப்பிட முடியவில்லை
}
library-similar-choice-name = { $choice ->
    [skip] அகற்று
    [replace] மாற்று
   *[keep-both] இரண்டையும் வை
}
library-similar-choice-description = { $choice ->
    [skip] இடதுபுற புகைப்படத்தை மட்டும் வை
    [replace] வலது புகைப்படத்தின் கோப்பு, இடததன் திருத்தங்கள்
   *[keep-both] இரண்டும் இருக்கும், மீண்டும் ஒன்றாகக் கண்டறியப்படாது
}
library-similar-choice-key-hint = { $choice ->
    [skip] வலதுபுற புகைப்படம் நீங்கள் பயன்படுத்தும்போது நூலகத்திலிருந்து அகற்றப்படும்.
    [replace] இடது புகைப்படம் அதன் கோப்பு தவிர அனைத்தையும் வைத்திருக்கும். வலதுபுற பதிவு அதன் சொந்த திருத்தங்களுடன் அகற்றப்படும். முந்தைய கோப்பு வட்டில் இருக்கும்.
   *[keep-both] அவற்றில் ஒன்றுக்கு வேறு கோப்பு கிடைக்கும் வரை.
} மேலும் விசை { $number }
library-similar-choice-disabled-hint = ஒரு RAW கோப்பும் வேறு வடிவமும் ஒன்றுக்கொன்று மாற்றாக இருக்க முடியாது, மேலும் RAW மற்றும் JPEG கோப்பைக் கொண்ட புகைப்படங்களும் அவ்வாறு முடியாது
library-similar-kept-before = முன்பு வைக்கப்பட்டது
library-similar-undecided = தீர்மானிக்கப்படாதது
library-similar-stays = இருக்கும்
library-similar-similar = ஒத்தது
library-similar-better-hint = இது இடதுபுற புகைப்படத்திற்குப் பதிலாக இருக்கும், அதை பற்றி நீங்கள் பிறகு தீர்மானிப்பீர்கள்
library-similar-remove-rest = மீதமுள்ளவற்றை அகற்று
library-similar-remove-rest-hint = நீங்கள் தீர்மானிக்காத இந்த குழுவின் அனைத்து புகைப்படங்களையும் அகற்று. உங்கள் தேர்வுகளைப் பயன்படுத்துவதற்கு முன் எதுவும் நடக்காது
library-similar-measuring = கூர்மையை ஒப்பிடுகிறது…
library-similar-undecided-count = { $count } தீர்மானிக்கப்படாதவை
library-similar-apply = தேர்வுகளைப் பயன்படுத்து
library-similar-apply-confirm = தேர்வுகளைப் பயன்படுத்து…
library-similar-apply-disabled-hint = இன்னும் தேர்வுகள் இல்லை. தீர்மானிக்கப்படாத புகைப்படங்கள் இருக்கும்
library-similar-decisions-summary = அகற்று: { $removed } · மாற்று: { $replaced } · வை: { $kept }
library-status-similar-applied = ஒத்த புகைப்படங்கள்: { $replaced-kind ->
    [zero] { "" }
   *[nonzero] { $replaced } மாற்றப்பட்டன
}{ $removed-kind ->
    [zero] { "" }
   *[nonzero] { $sep-removed ->
        [yes] { ", " }
       *[no] { "" }
    }{ $removed } அகற்றப்பட்டன
}{ $kept-kind ->
    [zero] { "" }
   *[nonzero] { $sep-kept ->
        [yes] { ", " }
       *[no] { "" }
    }{ $kept } வைக்கப்பட்டன
}
library-similar-question-text = { $replaced-kind ->
    [zero] { "" }
   *[nonzero] { $replaced ->
        [one] { $replaced } புகைப்படம்
       *[other] { $replaced } புகைப்படங்கள்
    } வேறு கோப்பைப் பயன்படுத்தி திருத்தங்களை வைத்திருக்கும்.
}{ $removed-kind ->
    [zero] { "" }
   *[nonzero] { $sep-removed ->
        [yes] { " " }
       *[no] { "" }
    }{ $removed ->
        [one] { $removed } புகைப்படம்
       *[other] { $removed } புகைப்படங்கள்
    } மெய்நிகர் நகல்கள், திருத்தங்கள், மதிப்பீடுகள் மற்றும் திறவுச்சொற்களுடன் அகற்றப்படும்.
}{ $kept-kind ->
    [zero] { "" }
   *[nonzero] { $sep-kept ->
        [yes] { " " }
       *[no] { "" }
    }{ $kept ->
        [one] { $kept } புகைப்படம்
       *[other] { $kept } புகைப்படங்கள்
    } வைக்கப்படும், மீண்டும் ஒத்ததாகக் கண்டறியப்படாது.
}
library-similar-close-question = { $count ->
    [one] { $count } தேர்வை
   *[other] { $count } தேர்வுகளை
} பயன்படுத்தாமல் மூடவா?
library-similar-close-text = அனைத்து புகைப்படங்களும் அப்படியே இருக்கும்.
action-close = மூடு
library-similar-apply-question = { $count ->
    [one] { $count } தேர்வை
   *[other] { $count } தேர்வுகளை
} பயன்படுத்தவா?
action-apply = பயன்படுத்து
library-similar-undo-hint = Lumenark-ஐ மூடும் வரை இதை செயல்தவிர்க்கலாம்.
library-similar-undo-hover-hint = Lumenark-ஐ மூடும் வரை இதை செயல்தவிர்க்கலாம்
library-similar-show-kept-button = முன்பு வைத்த { $count }-ஐக் காட்டு…
library-similar-show-kept-hint = வைக்க விரும்பிய ஒத்த புகைப்படங்களுடன் மீண்டும் தேடு
library-similar-keep-files = அகற்றப்பட்ட கோப்புகளை வட்டில் வை
library-similar-trash-files = அகற்றப்பட்ட கோப்புகளை குப்பைக்கு நகர்த்து
library-similar-trash-warning = ⚠ அசல்கள், XMP துணைக்கோப்புகள் மற்றும் RAW புகைப்படங்களின் JPEG கோப்புகள் அவற்றின் கோப்புறைகளிலிருந்து வெளியேறும். இதை செயல்தவிர்க்க முடியாது, மேலும் நூலகத்தின் முந்தைய மாற்றங்களையும் அதற்குப் பிறகு செயல்தவிர்க்க முடியாது
library-status-similar-wait-loaded = இரண்டு புகைப்படங்களும் ஏற்றப்படும் வரை காத்திரு, பிறகு மீண்டும் முயற்சிக்கவும்
library-error-similar-save-edits = திருத்தங்களைச் சேமிக்க முடியவில்லை என்பதால் எதுவும் மாறவில்லை: { $technical-details }
library-similar-all-photos = அனைத்து புகைப்படங்கள்
library-similar-all-photos-hint = அனைத்து புகைப்படங்களுக்குத் திரும்பு (Esc)
library-similar-group-of = குழு { $group } / { $groups }, { $count ->
    [one] { $count } புகைப்படம்
   *[other] { $count } புகைப்படங்கள்
}
library-similar-identical = கோப்புகள் ஒன்றே
library-similar-look-alike = அவை ஒத்ததாகத் தோற்றமளிக்கின்றன. இது ஒரு நகலாகவோ அல்லது அதே பொருளின் வேறு புகைப்படமாகவோ இருக்கலாம்
library-similar-not-compared = ஒப்பிடப்படவில்லை: { $count ->
    [one] { $count } புகைப்படம்
   *[other] { $count } புகைப்படங்கள்
}
library-similar-missing-files = இல்லாத கோப்புகள்: { $count }
library-similar-not-read = படிக்கப்படவில்லை
library-similar-apply-first = முதலில் உங்கள் தேர்வுகளைப் பயன்படுத்து
library-similar-video = வீடியோ

# Library undo and redo. { $step } is the stable LibraryStepKind key; { $verb } and
# { $travel } are the stable keys "undo" or "redo".
library-undo = செயல்தவிர்
library-redo = மீண்டும் செய்
library-undo-hint = { $travel ->
    [undo] செயல்தவிர்
   *[redo] மீண்டும் செய்
}: { $step ->
    [add-to-folder] கோப்புறையில் சேர்கிறது
    [remove-from-folder] கோப்புறையிலிருந்து அகற்றுகிறது
    [create-folder] கோப்புறையை உருவாக்குகிறது
    [create-smart-folder] ஸ்மார்ட் கோப்புறையை உருவாக்குகிறது
    [create-project] திட்டத்தை உருவாக்குகிறது
    [project-settings] திட்ட அமைப்புகள்
    [change-smart-folder] ஸ்மார்ட் கோப்புறையை மாற்றுகிறது
    [move-folder] கோப்புறையை நகர்த்துகிறது
    [rename-folder] கோப்புறையை மறுபெயரிடுகிறது
    [delete-folder] கோப்புறையை நீக்குகிறது
    [add-keyword] திறவுச்சொல் சேர்க்கிறது
    [create-keyword] திறவுச்சொல்லை உருவாக்குகிறது
    [remove-keyword] திறவுச்சொல்லை அகற்றுகிறது
    [rename-keyword] திறவுச்சொல்லை மறுபெயரிடுகிறது
    [move-keyword] திறவுச்சொல்லை நகர்த்துகிறது
    [merge-keywords] திறவுச்சொற்களை இணைக்கிறது
    [delete-keyword] திறவுச்சொல்லை நீக்குகிறது
    [custom-field] தனிப்பயன் புலம்
    [metadata-template] மெட்டாடேட்டா வார்ப்புரு
    [remove-from-library] நூலகத்திலிருந்து அகற்றுகிறது
    [resolve-similar] ஒத்த புகைப்படங்களைப் பற்றி தீர்மானிக்கிறது
    [rating] மதிப்பீடு
    [label] லேபிள்
    [flag] கொடி
    [title] தலைப்பு
    [caption] விளக்கம்
    [creator] உருவாக்குநர்
    [copyright] பதிப்புரிமை
    [location] இருப்பிடம்
    [creator-and-copyright] உருவாக்குநர் மற்றும் பதிப்புரிமை
    [capture-time] பதிவு நேரம்
    [capture-time-offset] பதிவு நேர வேறுபாடு
    [import] இறக்குமதி
   *[reset-capture-time] பதிவு நேர மறுஅமைப்பு
}
library-nothing-to-undo = { $travel ->
    [undo] செயல்தவிர்க்க எதுவும் இல்லை
   *[redo] மீண்டும் செய்ய எதுவும் இல்லை
}
library-status-nothing-to-travel = { $travel ->
    [undo] நூலகத்தில் செயல்தவிர்க்க எதுவும் இல்லை
   *[redo] நூலகத்தில் மீண்டும் செய்ய எதுவும் இல்லை
}
library-status-travel = { $verb ->
    [undo] செயல்தவிர்க்கப்பட்டது
   *[redo] மீண்டும் செய்யப்பட்டது
}: { $step ->
    [add-to-folder] கோப்புறையில் சேர்கிறது
    [remove-from-folder] கோப்புறையிலிருந்து அகற்றுகிறது
    [create-folder] கோப்புறையை உருவாக்குகிறது
    [create-smart-folder] ஸ்மார்ட் கோப்புறையை உருவாக்குகிறது
    [create-project] திட்டத்தை உருவாக்குகிறது
    [project-settings] திட்ட அமைப்புகள்
    [change-smart-folder] ஸ்மார்ட் கோப்புறையை மாற்றுகிறது
    [move-folder] கோப்புறையை நகர்த்துகிறது
    [rename-folder] கோப்புறையை மறுபெயரிடுகிறது
    [delete-folder] கோப்புறையை நீக்குகிறது
    [add-keyword] திறவுச்சொல் சேர்க்கிறது
    [create-keyword] திறவுச்சொல்லை உருவாக்குகிறது
    [remove-keyword] திறவுச்சொல்லை அகற்றுகிறது
    [rename-keyword] திறவுச்சொல்லை மறுபெயரிடுகிறது
    [move-keyword] திறவுச்சொல்லை நகர்த்துகிறது
    [merge-keywords] திறவுச்சொற்களை இணைக்கிறது
    [delete-keyword] திறவுச்சொல்லை நீக்குகிறது
    [custom-field] தனிப்பயன் புலம்
    [metadata-template] மெட்டாடேட்டா வார்ப்புரு
    [remove-from-library] நூலகத்திலிருந்து அகற்றுகிறது
    [resolve-similar] ஒத்த புகைப்படங்களைப் பற்றி தீர்மானிக்கிறது
    [rating] மதிப்பீடு
    [label] லேபிள்
    [flag] கொடி
    [title] தலைப்பு
    [caption] விளக்கம்
    [creator] உருவாக்குநர்
    [copyright] பதிப்புரிமை
    [location] இருப்பிடம்
    [creator-and-copyright] உருவாக்குநர் மற்றும் பதிப்புரிமை
    [capture-time] பதிவு நேரம்
    [capture-time-offset] பதிவு நேர வேறுபாடு
    [import] இறக்குமதி
   *[reset-capture-time] பதிவு நேர மறுஅமைப்பு
}{ $count-kind ->
    [nodes] { "" }
    [nothing] { ", " }மாற்ற எதுவும் இல்லை
   *[count] { ", " }{ $count ->
        [one] { $count } புகைப்படம்
       *[other] { $count } புகைப்படங்கள்
    }
}

# Library removal and trash. Paths and reasons are raw values. { $note-kind } is
# "zero", "told", or "told-and-deleted".
library-undo-import-question = { $count ->
    [one] { $count } புகைப்படத்தின்
   *[other] { $count } புகைப்படங்களின்
} இறக்குமதியை செயல்தவிர்க்கவா?
library-undo-import-text = அவை நூலகத்திலிருந்து அகற்றப்படுகின்றன, இறக்குமதிக்குப் பிறகு நீங்கள் மாற்றிய அனைத்துடன். அவற்றின் கோப்புகள் வட்டில் இருக்கும், மேலும் நூலகம் முன்பு கொண்டிருந்த புகைப்படங்கள் அப்படியே இருக்கும். மீண்டும் செய் அனைத்தையும் திரும்பக் கொண்டுவரும், நீங்கள் நூலகத்தில் வேறொன்றை மாற்றும் வரை அல்லது Lumenark-ஐ மூடும் வரை.{ $note-kind ->
    [zero] { "" }
    [told] { " " }பகிரப்பட்ட திட்டம் உள்ள மற்றவர்களுக்கு தெரிவிக்கப்படுகிறது, மேலும் அவற்றின் கோப்புகளும் இருக்கும்.
   *[told-and-deleted] { " " }பகிரப்பட்ட திட்டம் உள்ள மற்றவர்களுக்கு தெரிவிக்கப்படுகிறது, மேலும் அவர்கள் பெற்ற கோப்புகள் அவற்றின் குப்பைக்குச் செல்லும்.
}
library-undo-import-confirm = இறக்குமதியை செயல்தவிர்
library-undo-import-decline = புகைப்படங்களை வை
library-remove-question = { $count ->
    [one] { $count } புகைப்படத்தை
   *[other] { $count } புகைப்படங்களை
}நூலகத்திலிருந்து அகற்றவா?
library-remove-text = அவற்றின் திருத்தங்கள், மதிப்பீடுகள் மற்றும் திறவுச்சொற்கள் நீக்கப்படும். Lumenark-ஐ மூடும் வரை இதை செயல்தவிர்க்கலாம். கோப்புகள் வட்டில் இருக்கும். புகைப்படங்களை இங்கே மட்டும் மறைக்க, அதற்குப் பதிலாக அவற்றை கோப்புறையிலிருந்து அகற்று.{ $note-kind ->
    [zero] { "" }
    [told] { " " }பகிரப்பட்ட திட்டம் உள்ள மற்றவர்களுக்கு தெரிவிக்கப்படுகிறது, மேலும் அவற்றின் கோப்புகளும் இருக்கும்.
   *[told-and-deleted] { " " }பகிரப்பட்ட திட்டம் உள்ள மற்றவர்களுக்கு தெரிவிக்கப்படுகிறது, மேலும் அவர்கள் பெற்ற கோப்புகள் அவற்றின் குப்பைக்குச் செல்லும்.
}
library-remove-confirm = நூலகத்திலிருந்து அகற்று
library-status-removed-from-library = { $count ->
    [one] { $count } புகைப்படம்
   *[other] { $count } புகைப்படங்கள்
}நூலகத்திலிருந்து அகற்றப்பட்டன
library-error-save-edits = திருத்தங்களைச் சேமிக்க முடியவில்லை: { $technical-details }
library-trash-question = { $count ->
    [one] { $count } புகைப்படத்தை
   *[other] { $count } புகைப்படங்களை
}குப்பைக்கு நகர்த்தவா?
library-trash-text = அசல் புகைப்படங்கள், இருக்கும் XMP துணைக்கோப்புகள் (இரண்டு பெயரிடும் மரபுகளும்), மற்றும் RAW+JPEG துணைகள் அவற்றின் துணைக்கோப்புகளுடன் OS குப்பை/மறுசுழற்சி தொட்டிக்கு நகர்த்தப்படும், நிரந்தரமாக அழிக்கப்படாது. ஒரு புகைப்படத்தின் அனைத்து கோப்புகளும் வெற்றிகரமாக நகர்ந்த பிறகு, அதன் பட்டியல் பதிவுகள், திருத்தங்கள், மதிப்பீடுகள் மற்றும் திறவுச்சொற்கள் நீக்கப்படும். தேர்ந்தெடுக்கப்படாத மெய்நிகர் நகல்களுடன் பகிரப்பட்ட அசல்கள் தவிர்க்கப்படும். இறக்குமதிகள், கண்காணிக்கப்படும் கோப்புறைகள், ஏற்றுமதிகள், துணைக்கோப்பு எழுதுதல் அல்லது புகைப்பட ஏற்றுதல்கள் செயலில் இருந்தால், Lumenark காத்திருந்து மீண்டும் முயற்சிக்கும்படி கேட்கும். Lumenark இந்த செயலை செயல்தவிர்க்க முடியாது மற்றும் நூலக செயல்தவிர்/மீண்டும்-செய் வரலாற்றை அழிக்கிறது. ஒரு கோப்பு தோல்வியடைந்தால், முந்தைய கோப்புகள் ஏற்கனவே குப்பையில் இருக்கலாம்; அறிக்கை அவற்றை பட்டியலிடுகிறது. OS மூலம் மீட்கவும் மற்றும் மீண்டும் இறக்குமதி செய்யவும்{ $note-kind ->
    [zero] { "" }
    [told] { " " }பகிரப்பட்ட திட்டம் உள்ள மற்றவர்களுக்கு தெரிவிக்கப்படுகிறது, மேலும் அவற்றின் கோப்புகளும் இருக்கும்.
   *[told-and-deleted] { " " }பகிரப்பட்ட திட்டம் உள்ள மற்றவர்களுக்கு தெரிவிக்கப்படுகிறது, மேலும் அவர்கள் பெற்ற கோப்புகள் அவற்றின் குப்பைக்குச் செல்லும்.
}
action-move-to-trash = குப்பைக்கு நகர்த்து
library-trash-warning = ⚠ கோப்புகள் அவற்றின் தற்போதைய கோப்புறைகளிலிருந்து வெளியேறும். இது பட்டியல்-மட்டுமே அகற்றலிலிருந்து வேறுபட்டது
library-error-trash-save-edits = திருத்தங்களைச் சேமிக்க முடியவில்லை என்பதால் கோப்புகள் நகர்த்தப்படவில்லை: { $technical-details }
library-error-files-not-moved-busy = கோப்புகள் நகர்த்தப்படவில்லை: இறக்குமதிகள், கண்காணிக்கப்படும் கோப்புறைகள், ஏற்றுமதிகள், துணைக்கோப்பு எழுதுதல் மற்றும் புகைப்பட ஏற்றுதல்கள் முடியும் வரை காத்திருந்து, பிறகு மீண்டும் முயற்சிக்கவும்
library-status-trash = { $removed-kind ->
    [zero] நூலகத்திலிருந்து எந்த புகைப்படமும் அகற்றப்படவில்லை
   *[nonzero] { $removed ->
        [one] { $removed } புகைப்படம்
       *[other] { $removed } புகைப்படங்கள்
    }குப்பைக்கு நகர்த்தப்பட்டன
}{ $failed-kind ->
    [zero] { " (" }{ $files } கோப்புகள்{ ")" }
   *[nonzero] { "; " }{ $failed ->
        [one] { $failed } புகைப்படம்
       *[other] { $failed } புகைப்படங்கள்
    } தோல்வியடைந்தன
}{ $details-kind ->
    [zero] { "" }
   *[nonzero] { ": " }{ $problem-kind ->
        [refresh-failed] கோப்புகள் நகர்த்தப்பட்டன, ஆனால் நூலகத்தைப் புதுப்பிக்க முடியவில்லை: { $technical-details }
        [recheck-photo-failed] செயலாக்குவதற்கு முன் புகைப்படத்தை மீண்டும் சரிபார்க்க முடியவில்லை: { $technical-details }
        [changed-before-processing] செயலாக்குவதற்கு முன் பட்டியல் அல்லது கோப்புகள் மாறின. அதன் பதிவுகள் வைக்கப்பட்டன; குப்பை செயலை மீண்டும் முயற்சிக்கவும்
        [catalog-changed-during-move] கோப்புகள் நகர்த்தப்படும்போது பட்டியல் மாறியது. அதன் பதிவுகள் வைக்கப்பட்டன; மேலும் கோப்புகள் நகர்த்தப்படவில்லை
        [recheck-catalog-failed] கோப்புகள் நகர்த்தப்படும்போது பட்டியலை மீண்டும் சரிபார்க்க முடியவில்லை: { $technical-details }. அதன் பதிவுகள் வைக்கப்பட்டன; மேலும் கோப்புகள் நகர்த்தப்படவில்லை
        [move-failed] { $problem-path }-ஐ குப்பைக்கு நகர்த்த முடியவில்லை: { $technical-details }
        [catalog-changed-retry] கோப்புகள் நகர்த்தப்படும்போது பட்டியல் மாறியது. அதன் பதிவுகள் வைக்கப்பட்டன; குப்பை செயலை மீண்டும் முயற்சிக்கவும்
        [catalog-remove-failed] கோப்புகள் குப்பைக்கு நகர்த்தப்பட்டன, ஆனால் பட்டியல் பதிவுகளை நீக்க முடியவில்லை: { $technical-details }
        [same-file-as-companion] அசலும் அதன் துணையும் அதே கோப்பு
        [compare-companion-failed] அசலையும் அதன் துணையையும் ஒப்பிட முடியவில்லை: { $technical-details }
        [inspect-sidecars-failed] { $problem-path }-க்கான துணைக்கோப்புகளை ஆய்வு செய்ய முடியவில்லை: { $technical-details }
        [sidecar-cataloged-as-photo] துணைக்கோப்பு { $problem-path } புகைப்படம் { $problem-other } ஆகவும் பட்டியலிடப்பட்டுள்ளது
        [check-sidecar-cataloged-failed] துணைக்கோப்பு { $problem-path } பட்டியலிடப்பட்டுள்ளதா என்று சரிபார்க்க முடியவில்லை: { $technical-details }
        [check-sidecar-ownership-failed] { $problem-path }-இன் துணைக்கோப்பு உரிமையை சரிபார்க்க முடியவில்லை: { $technical-details }
        [sidecar-shared] துணைக்கோப்பு { $problem-path } { $problem-other } ஆலும் பயன்படுத்தப்படுகிறது; அதைப் பகிரும் ஒவ்வொரு புகைப்படத்தையும் தேர்ந்தெடு
        [file-shared] { $problem-path } { $problem-other } ஆலும் பயன்படுத்தப்படுகிறது (பட்டியல் ID { $problem-catalog-id }). அதை குப்பைக்கு நகர்த்துவதற்கு முன் ஒவ்வொரு மெய்நிகர் நகலையும் குறிப்பையும் தேர்ந்தெடு
        [not-regular-file] { $problem-path } ஒரு சாதாரண கோப்பு அல்ல
        [file-missing] { $problem-path } இல்லை
        [file-inaccessible] { $problem-path }-ஐ அணுக முடியவில்லை: { $technical-details }
        [check-shared-failed] { $problem-path } பகிரப்பட்டுள்ளதா என்று சரிபார்க்க முடியவில்லை: { $technical-details }
        [duplicate-path-in-plan] { $problem-path } க்கு நீக்கத் திட்டத்தில் ஒன்றுக்கு மேற்பட்ட பாதைகள் உள்ளன; பாதிக்கப்பட்ட அலகுகளுக்கு எந்த கோப்பும் நகர்த்தப்படவில்லை
        [same-file-check-failed] { $problem-path } உம் { $problem-other } உம் அதே கோப்பா என்று சரிபார்க்க முடியவில்லை: { $technical-details }; பாதிக்கப்பட்ட அலகுகளுக்கு எந்த கோப்பும் நகர்த்தப்படவில்லை
       *[raw] { $technical-details }
    }
}
library-trash-report-title = ⚠ குப்பை செயலுக்கு கவனம் தேவை
library-trash-report-text = தோல்வியடைந்த புகைப்படங்கள் நூலகத்தில் இருக்கும். ஏற்கனவே நகர்த்தப்பட்ட கோப்புகள் OS குப்பையில் உள்ளன, அவற்றை Lumenark-ஆல் திரும்ப மாற்ற முடியாது
library-trash-failure = { $path }{ "\u000A" }தொழில்நுட்ப விவரங்கள்: { $problem-kind ->
    [refresh-failed] கோப்புகள் நகர்த்தப்பட்டன, ஆனால் நூலகத்தைப் புதுப்பிக்க முடியவில்லை: { $technical-details }
    [recheck-photo-failed] செயலாக்குவதற்கு முன் புகைப்படத்தை மீண்டும் சரிபார்க்க முடியவில்லை: { $technical-details }
    [changed-before-processing] செயலாக்குவதற்கு முன் பட்டியல் அல்லது கோப்புகள் மாறின. அதன் பதிவுகள் வைக்கப்பட்டன; குப்பை செயலை மீண்டும் முயற்சிக்கவும்
    [catalog-changed-during-move] கோப்புகள் நகர்த்தப்படும்போது பட்டியல் மாறியது. அதன் பதிவுகள் வைக்கப்பட்டன; மேலும் கோப்புகள் நகர்த்தப்படவில்லை
    [recheck-catalog-failed] கோப்புகள் நகர்த்தப்படும்போது பட்டியலை மீண்டும் சரிபார்க்க முடியவில்லை: { $technical-details }. அதன் பதிவுகள் வைக்கப்பட்டன; மேலும் கோப்புகள் நகர்த்தப்படவில்லை
    [move-failed] { $problem-path }-ஐ குப்பைக்கு நகர்த்த முடியவில்லை: { $technical-details }
    [catalog-changed-retry] கோப்புகள் நகர்த்தப்படும்போது பட்டியல் மாறியது. அதன் பதிவுகள் வைக்கப்பட்டன; குப்பை செயலை மீண்டும் முயற்சிக்கவும்
    [catalog-remove-failed] கோப்புகள் குப்பைக்கு நகர்த்தப்பட்டன, ஆனால் பட்டியல் பதிவுகளை நீக்க முடியவில்லை: { $technical-details }
    [same-file-as-companion] அசலும் அதன் துணையும் அதே கோப்பு
    [compare-companion-failed] அசலையும் அதன் துணையையும் ஒப்பிட முடியவில்லை: { $technical-details }
    [inspect-sidecars-failed] { $problem-path }-க்கான துணைக்கோப்புகளை ஆய்வு செய்ய முடியவில்லை: { $technical-details }
    [sidecar-cataloged-as-photo] துணைக்கோப்பு { $problem-path } புகைப்படம் { $problem-other } ஆகவும் பட்டியலிடப்பட்டுள்ளது
    [check-sidecar-cataloged-failed] துணைக்கோப்பு { $problem-path } பட்டியலிடப்பட்டுள்ளதா என்று சரிபார்க்க முடியவில்லை: { $technical-details }
    [check-sidecar-ownership-failed] { $problem-path }-இன் துணைக்கோப்பு உரிமையை சரிபார்க்க முடியவில்லை: { $technical-details }
    [sidecar-shared] துணைக்கோப்பு { $problem-path } { $problem-other } ஆலும் பயன்படுத்தப்படுகிறது; அதைப் பகிரும் ஒவ்வொரு புகைப்படத்தையும் தேர்ந்தெடு
    [file-shared] { $problem-path } { $problem-other } ஆலும் பயன்படுத்தப்படுகிறது (பட்டியல் ID { $problem-catalog-id }). அதை குப்பைக்கு நகர்த்துவதற்கு முன் ஒவ்வொரு மெய்நிகர் நகலையும் குறிப்பையும் தேர்ந்தெடு
    [not-regular-file] { $problem-path } ஒரு சாதாரண கோப்பு அல்ல
    [file-missing] { $problem-path } இல்லை
    [file-inaccessible] { $problem-path }-ஐ அணுக முடியவில்லை: { $technical-details }
    [check-shared-failed] { $problem-path } பகிரப்பட்டுள்ளதா என்று சரிபார்க்க முடியவில்லை: { $technical-details }
    [duplicate-path-in-plan] { $problem-path } க்கு நீக்கத் திட்டத்தில் ஒன்றுக்கு மேற்பட்ட பாதைகள் உள்ளன; பாதிக்கப்பட்ட அலகுகளுக்கு எந்த கோப்பும் நகர்த்தப்படவில்லை
    [same-file-check-failed] { $problem-path } உம் { $problem-other } உம் அதே கோப்பா என்று சரிபார்க்க முடியவில்லை: { $technical-details }; பாதிக்கப்பட்ட அலகுகளுக்கு எந்த கோப்பும் நகர்த்தப்படவில்லை
   *[raw] { $technical-details }
}{ $moved-kind ->
    [zero] { "" }
   *[nonzero] { "\u000A" }ஏற்கனவே குப்பைக்கு நகர்த்தப்பட்டவை:{ $moved }
}
library-trash-see-report = அறிக்கையைப் பார்
# problem-kind is a stable TrashProblem key; problem-path, problem-other, and
# problem-catalog-id are raw payloads; technical-details is the raw OS or
# service diagnostic. The "Technical details: " prefix matches the previous
# TechnicalDetails wrapper used at the refresh-error display site.
trash-problem-text = தொழில்நுட்ப விவரங்கள்: { $problem-kind ->
    [refresh-failed] கோப்புகள் நகர்த்தப்பட்டன, ஆனால் நூலகத்தைப் புதுப்பிக்க முடியவில்லை: { $technical-details }
    [recheck-photo-failed] செயலாக்குவதற்கு முன் புகைப்படத்தை மீண்டும் சரிபார்க்க முடியவில்லை: { $technical-details }
    [changed-before-processing] செயலாக்குவதற்கு முன் பட்டியல் அல்லது கோப்புகள் மாறின. அதன் பதிவுகள் வைக்கப்பட்டன; குப்பை செயலை மீண்டும் முயற்சிக்கவும்
    [catalog-changed-during-move] கோப்புகள் நகர்த்தப்படும்போது பட்டியல் மாறியது. அதன் பதிவுகள் வைக்கப்பட்டன; மேலும் கோப்புகள் நகர்த்தப்படவில்லை
    [recheck-catalog-failed] கோப்புகள் நகர்த்தப்படும்போது பட்டியலை மீண்டும் சரிபார்க்க முடியவில்லை: { $technical-details }. அதன் பதிவுகள் வைக்கப்பட்டன; மேலும் கோப்புகள் நகர்த்தப்படவில்லை
    [move-failed] { $problem-path }-ஐ குப்பைக்கு நகர்த்த முடியவில்லை: { $technical-details }
    [catalog-changed-retry] கோப்புகள் நகர்த்தப்படும்போது பட்டியல் மாறியது. அதன் பதிவுகள் வைக்கப்பட்டன; குப்பை செயலை மீண்டும் முயற்சிக்கவும்
    [catalog-remove-failed] கோப்புகள் குப்பைக்கு நகர்த்தப்பட்டன, ஆனால் பட்டியல் பதிவுகளை நீக்க முடியவில்லை: { $technical-details }
    [same-file-as-companion] அசலும் அதன் துணையும் அதே கோப்பு
    [compare-companion-failed] அசலையும் அதன் துணையையும் ஒப்பிட முடியவில்லை: { $technical-details }
    [inspect-sidecars-failed] { $problem-path }-க்கான துணைக்கோப்புகளை ஆய்வு செய்ய முடியவில்லை: { $technical-details }
    [sidecar-cataloged-as-photo] துணைக்கோப்பு { $problem-path } புகைப்படம் { $problem-other } ஆகவும் பட்டியலிடப்பட்டுள்ளது
    [check-sidecar-cataloged-failed] துணைக்கோப்பு { $problem-path } பட்டியலிடப்பட்டுள்ளதா என்று சரிபார்க்க முடியவில்லை: { $technical-details }
    [check-sidecar-ownership-failed] { $problem-path }-இன் துணைக்கோப்பு உரிமையை சரிபார்க்க முடியவில்லை: { $technical-details }
    [sidecar-shared] துணைக்கோப்பு { $problem-path } { $problem-other } ஆலும் பயன்படுத்தப்படுகிறது; அதைப் பகிரும் ஒவ்வொரு புகைப்படத்தையும் தேர்ந்தெடு
    [file-shared] { $problem-path } { $problem-other } ஆலும் பயன்படுத்தப்படுகிறது (பட்டியல் ID { $problem-catalog-id }). அதை குப்பைக்கு நகர்த்துவதற்கு முன் ஒவ்வொரு மெய்நிகர் நகலையும் குறிப்பையும் தேர்ந்தெடு
    [not-regular-file] { $problem-path } ஒரு சாதாரண கோப்பு அல்ல
    [file-missing] { $problem-path } இல்லை
    [file-inaccessible] { $problem-path }-ஐ அணுக முடியவில்லை: { $technical-details }
    [check-shared-failed] { $problem-path } பகிரப்பட்டுள்ளதா என்று சரிபார்க்க முடியவில்லை: { $technical-details }
    [duplicate-path-in-plan] { $problem-path } க்கு நீக்கத் திட்டத்தில் ஒன்றுக்கு மேற்பட்ட பாதைகள் உள்ளன; பாதிக்கப்பட்ட அலகுகளுக்கு எந்த கோப்பும் நகர்த்தப்படவில்லை
    [same-file-check-failed] { $problem-path } உம் { $problem-other } உம் அதே கோப்பா என்று சரிபார்க்க முடியவில்லை: { $technical-details }; பாதிக்கப்பட்ட அலகுகளுக்கு எந்த கோப்பும் நகர்த்தப்படவில்லை
   *[raw] { $technical-details }
}

# Library sidecar writing and re-import. Paths, property names, values, and
# reasons are raw. The *-kind arguments are "zero" or "nonzero".
library-save-sidecars = திருத்தங்கள் மற்றும் மெட்டாடேட்டாவை துணைக்கோப்பில் சேமி
library-save-sidecars-hint = ஒவ்வொரு புகைப்படத்திற்கும் அருகில் ஒரு XMP கோப்பை உருவாக்குகிறது அல்லது புதுப்பிக்கிறது. பிற பயன்பாடுகள் அதிலிருந்து மதிப்பீடுகள், திறவுச்சொற்கள், தலைப்புகள் மற்றும் பலவற்றைப் படிக்கலாம். திருத்தங்கள் சேர்க்கப்பட்டுள்ளன, ஆனால் Lumenark மட்டுமே அவற்றைப் புரிந்துகொள்கிறது
library-reimport-sidecars = துணைக்கோப்பிலிருந்து மெட்டாடேட்டாவை மீண்டும் இறக்குமதி செய்…
library-error-find-sidecar-changes = துணைக்கோப்புகளுக்கான மாற்றங்களைக் கண்டுபிடிக்க முடியவில்லை: { $technical-details }
library-error-write-sidecars = துணைக்கோப்புகளை எழுத முடியவில்லை: { $technical-details }
library-status-sidecars-not-written = { $count ->
    [one] { $count } துணைக்கோப்பு எழுதப்படவில்லை, அமைப்புகளைப் பார்
   *[other] { $count } துணைக்கோப்புகள் எழுதப்படவில்லை, அமைப்புகளைப் பார்
}{ $details-kind ->
    [zero] { "" }
   *[nonzero] { ": " }{ $technical-details }
}
library-status-sidecars-unread = { $count ->
    [one] { $count } துணைக்கோப்பு மற்ற மெட்டாடேட்டாவுடன் மேலெழுதப்படவில்லை, அமைப்புகளைப் பார்
   *[other] { $count } துணைக்கோப்புகள் மற்ற மெட்டாடேட்டாவுடன் மேலெழுதப்படவில்லை, அமைப்புகளைப் பார்
}
library-error-sidecars-save-edits = திருத்தங்களைச் சேமிக்க முடியவில்லை என்பதால் துணைக்கோப்புகள் சேமிக்கப்படவில்லை: { $technical-details }
library-status-saving-sidecars = துணைக்கோப்புகளைச் சேமிக்கிறது…
library-error-save-sidecars = துணைக்கோப்புகளைச் சேமிக்க முடியவில்லை: { $technical-details }
library-status-sidecars-saved = துணைக்கோப்புகள்: { $saved } சேமிக்கப்பட்டன{ $empty-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $empty } சேமிக்க எதுவும் இல்லாமல்
}{ $copies-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $copies } சேமிக்கப்படவில்லை, ஏனென்றால் மெய்நிகர் நகல்களுக்கு துணைக்கோப்பு இல்லை
}{ $unread-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $unread } மற்ற மெட்டாடேட்டாவுடன் மேலெழுதப்படவில்லை
}{ $failed-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $failed } தோல்வியடைந்தன
}{ $details-kind ->
    [zero] { "" }
   *[nonzero] { ": " }{ $technical-details }
}
library-overwrite-question = { $count ->
    [one] { $count } புகைப்படத்தின்
   *[other] { $count } புகைப்படங்களின்
} துணைக்கோப்புகளை மேலெழுதவா?
library-overwrite-text = இந்த கோப்புகளில் நூலகத்தில் இல்லாத மதிப்பீடுகள், திறவுச்சொற்கள், தலைப்புகள் அல்லது திருத்தங்கள் உள்ளன. கோப்புகளை மேலெழுதினால் அந்த நிலையான மதிப்புகள் இழக்கப்படலாம். அவற்றை வைக்க, ரத்துசெய்து முதலில் மெட்டாடேட்டாவை மீண்டும் இறக்குமதி செய். பிற பயன்பாடுகளின் திருத்தங்கள் கோப்புகளில் இருக்கும். தெரியாத அல்லது புதிய கருத்துகள் இன்னும் மேலெழுதுவதை தடுக்கின்றன; இழைகளை இணைக்க முடியும் என்பதற்காக அவற்றை வெளிப்படையாக மீண்டும் இறக்குமதி செய்.
action-overwrite = மேலெழுது
library-error-overwrite-sidecars = துணைக்கோப்புகளை மேலெழுத முடியவில்லை: { $technical-details }
library-overwrite-sidecars-question = துணைக்கோப்புகளை மேலெழுதவா?
library-overwrite-sidecars-text = இந்த கோப்புகளில் மட்டும் உள்ள மதிப்பீடுகள், திறவுச்சொற்கள், தலைப்புகள் மற்றும் பிற நிலையான மதிப்புகள் இழக்கப்படலாம். பிற பயன்பாடுகளின் திருத்தங்கள் கோப்புகளில் இருக்கும். தெரியாத அல்லது புதிய கருத்துகள் இன்னும் மேலெழுதுவதை தடுக்கின்றன, மேலும் இழைகளை இணைக்க வெளிப்படையான மறு-இறக்குமதி தேவை.
library-reimport-question = துணைக்கோப்புகளிலிருந்து மெட்டாடேட்டாவை மீண்டும் இறக்குமதி செய்யவா?
library-reimport-text = நூலகத்தில் உள்ள நிலையான மெட்டாடேட்டா, அதாவது மதிப்பீடுகள் மற்றும் திறவுச்சொற்கள் போன்றவை, XMP துணைக்கோப்புகளில் உள்ளவற்றால் மாற்றப்படும். இதை செயல்தவிர்க்க முடியாது. Lumenark எழுதியிருந்தால் மட்டுமே திருத்தங்கள் மாற்றப்படும், மேலும் வரலாற்றில் இருக்கும். கருத்துகள் மாற்றப்படுவதற்குப் பதிலாக நிலையான ID மற்றும் திருத்தத்தால் இணைக்கப்படுகின்றன; படிக்க முடியாத கருத்து உறைகள் தெரிவிக்கப்படுகின்றன, மேலும் பகுதியாக இறக்குமதி செய்யப்படாது.
action-reimport = மீண்டும் இறக்குமதி
library-reimport-preview-question = { $count ->
    [one] { $count } புகைப்படத்தை
   *[other] { $count } புகைப்படங்களை
}மீண்டும் இறக்குமதி செய்யவா?
library-reimport-preview-text = நிலையான மற்றும் தனிப்பயன் மெட்டாடேட்டா இந்த மறு-இறக்குமதியால் மாற்றப்படுகிறது. கருத்துகள் நிலையான ID மற்றும் திருத்தத்தால் இணைக்கப்படுகின்றன, எனவே இருபுறத்திலும் தனித்துவமான பதிவுகள் உயிர்வாழும்; படிக்க முடியாத உறை அதன் பதிவுகளை பகுதியாக இறக்குமதி செய்யாமல் தெரிவிக்கப்படுகிறது. வெளிநாட்டு மேம்பாட்டு பொருத்தங்களையும் அனைத்து இணக்க சிக்கல்களையும் மதிப்பாய்வு செய். உறுதிப்படுத்தப்பட்ட வெளிநாட்டு பொருத்தங்கள் அவற்றின் தொடர்புடைய உலகளாவிய கட்டுப்பாடுகளை மட்டுமே மாற்றும்; தொடர்பில்லாத மேம்பாட்டுத் திருத்தங்கள் மற்றும் வெளிநாட்டு XMP பாதுகாக்கப்படும்.
library-error-preview-reimport = மறு-இறக்குமதியை முன்னோட்டம் பார்க்க முடியவில்லை: { $technical-details }
library-error-reimport = மெட்டாடேட்டாவை மீண்டும் இறக்குமதி செய்ய முடியவில்லை: { $technical-details }
library-status-reimport = மெட்டாடேட்டா: { $replaced } மீண்டும் இறக்குமதி செய்யப்பட்டன{ $without-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $without } துணைக்கோப்பு இல்லாமல்
}{ $orphaned-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $orphaned } திருத்தங்கள் இல்லாமல், அவை நீக்கப்பட்ட நகலுக்கு உரியவை
}{ $developed-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $developed } வெளிநாட்டு மேம்பாட்டு பொருத்தங்கள்
}{ $comments-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $comments } கருத்துகள் இறக்குமதி செய்யப்படாதவை
}{ $failed-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $failed } தோல்வியடைந்தன
}{ $details-kind ->
    [zero] { "" }
   *[nonzero] { ": " }{ $technical-details }
}
library-sidecar-native-graph = இயல்பான Lumenark வரைபடம் வெளிநாட்டு அமைப்புகளை விட முன்னுரிமை பெறுகிறது.
library-sidecar-custom-metadata = தனிப்பயன் மெட்டாடேட்டா
library-sidecar-custom-metadata-issue = { $field }: { $kind ->
    [invalid-envelope] செல்லாத தனிப்பயன்-மெட்டாடேட்டா உறை
    [unsupported-version] ஆதரிக்கப்படாத தனிப்பயன்-மெட்டாடேட்டா பதிப்பு
    [invalid-definition] செல்லாத தனிப்பயன்-புல வரையறை
    [unsupported-definition] ஆதரிக்கப்படாத தனிப்பயன்-புல வரையறை
    [definition-conflict] முரண்படும் தனிப்பயன்-புல வரையறை
    [duplicate-field] நகல் தனிப்பயன் புலம்
   *[invalid-value] செல்லாத தனிப்பயன்-புல மதிப்பு
}
library-sidecar-comments-not-imported = கருத்துகள் இறக்குமதி செய்யப்படவில்லை: { $reason }
library-sidecar-assumed-process = Process 2012 எனக் கருதப்பட்டது
library-sidecar-unknown-process = தெரியாதது
library-sidecar-mapping-summary = { $source } — பொருத்துதல் v{ $mapping-version }, செயல்முறை { $process }. அளவுரு பொருத்துதல்கள் பிக்சல்-அடையாள உத்தரவாதம் அல்ல.
library-sidecar-not-read = துணைக்கோப்புகள் படிக்கப்படவில்லை
library-sidecar-settings-text = புகைப்படங்களுக்கு அருகில் XMP துணைக்கோப்புகளை எழுது
library-sidecar-settings-hint = பிற பயன்பாடுகள் அவற்றிலிருந்து மதிப்பீடுகள், திறவுச்சொற்கள், தலைப்புகள் மற்றும் பலவற்றைப் படிக்கலாம். திருத்தங்கள் சேர்க்கப்பட்டுள்ளன, ஆனால் Lumenark மட்டுமே அவற்றைப் புரிந்துகொள்கிறது. இது ஏற்கனவே நூலகத்தில் உள்ள புகைப்படங்களுக்கும் கோப்புகளை உருவாக்குகிறது.
library-sidecar-naming = புதிய கோப்புகளின் பெயர்கள்
library-sidecar-naming-with-extension = photo.cr3.xmp (darktable, digiKam)
library-sidecar-naming-without-extension = photo.xmp (Lightroom, Capture One)
library-sidecar-writing = துணைக்கோப்புகளை எழுதுகிறது…
library-sidecar-missing-photos = { $count ->
    [one] { $count } புகைப்படம் கண்டறியப்படவில்லை. துணைக்கோப்புகளை எழுத அவற்றின் இயக்கியை இணைக்கவும்.
   *[other] { $count } புகைப்படங்கள் கண்டறியப்படவில்லை. துணைக்கோப்புகளை எழுத அவற்றின் இயக்கியை இணைக்கவும்.
}
library-sidecar-not-written = எழுதப்படவில்லை
library-sidecar-unread-title = நூலகத்தில் இல்லாத மெட்டாடேட்டாவைக் கொண்டுள்ளன
library-sidecar-unread-hint = அதை வைக்க, நூலகத்தில் புகைப்படங்களைத் தேர்ந்தெடு மற்றும் அவற்றின் மெட்டாடேட்டாவை மீண்டும் இறக்குமதி செய்.
action-try-again = மீண்டும் முயற்சிக்கவும்
library-sidecar-overwrite = மேலெழுது…

# Library gallery feedback. Author and gallery names are user content.
library-feedback-new = காட்சியகங்களிலிருந்து புதிய கருத்து: { $count ->
    [one] { $count } புகைப்படம்
   *[other] { $count } புகைப்படங்கள்
}
library-error-feedback-ask = காட்சியகங்களின் கருத்தைக் கேட்க முடியவில்லை: { $technical-details }
library-error-feedback-store = ஒரு மாற்றத்தைச் சேமிக்க முடியவில்லை: { $technical-details }
library-status-feedback-hidden = பார்வையாளர்கள் அதை இனி பார்க்க மாட்டார்கள்
library-status-feedback-shown = பார்வையாளர்கள் அதை மீண்டும் பார்க்கிறார்கள்
library-error-feedback-change-visible = பார்வையாளர்கள் பார்ப்பதை மாற்ற முடியவில்லை: { $technical-details }
library-error-feedback-change-visible-not-found = பார்வையாளர்கள் பார்ப்பதை மாற்ற முடியவில்லை: Hub-ஆல் இதைச் செய்ய முடியவில்லை: Hub-க்கு அது தெரியாது
library-status-feedback-one-new = உங்கள் காட்சியகங்களில் ஒரு புதிய கருத்து அல்லது மதிப்பீடு
library-status-feedback-new = உங்கள் காட்சியகங்களில் { $count } புதிய கருத்துகள் அல்லது மதிப்பீடுகள்
library-error-feedback-store-gallery = ஒரு காட்சியகத்தின் கருத்தைச் சேமிக்க முடியவில்லை: { $technical-details }
library-error-feedback-read = காட்சியகங்களின் கருத்தைப் படிக்க முடியவில்லை: { $technical-details }
library-error-feedback-store-seen = நீங்கள் பார்த்ததைச் சேமிக்க முடியவில்லை: { $technical-details }
library-status-feedback-busy = Lumenark Hub-இடம் கேட்கிறது. சிறிது நேரத்தில் மீண்டும் முயற்சிக்கவும்
library-status-feedback-connect-hub = முதலில் Hub-உடன் இணை, அமைப்புகளில் ஒத்துழைப்பு பக்கத்தில்
library-feedback-from-galleries = காட்சியகங்களிலிருந்து
library-feedback-average = ★ { $average }, { $count } பார்வையாளர்களிடமிருந்து
action-use = பயன்படுத்து
library-feedback-use-hint = புகைப்படத்திற்கு நீங்களும் அதையே கொடு
library-feedback-used-hint = புகைப்படத்திற்கு உங்களிடமிருந்து அதுவே உள்ளது
library-feedback-visitor = பார்வையாளர்
library-feedback-author-hint = “{ $author }”, “{ $gallery }” காட்சியகத்தின் பார்வையாளர், { $time }
library-feedback-new-badge = புதியது
library-feedback-gallery = காட்சியகம் “{ $gallery }”
library-feedback-hidden = மறைக்கப்பட்டது
action-show-again = மீண்டும் காட்டு
library-feedback-show-again-hint = காட்சியகத்தின் அனைத்து பார்வையாளர்களும் அதை மீண்டும் பார்க்கிறார்கள்
action-hide = மறை
library-feedback-hide-hint = காட்சியகத்தின் எந்த பார்வையாளரும் அதை இனி பார்க்க மாட்டார்

# Library shared projects. Project, member, and author names are user content;
# { $problem } and { $reason } are raw service diagnostics. { $rights } is a
# stable app-side key; the *-kind arguments are stable app-side keys.
library-status-shared-no-access = “{ $name }”-க்கு உங்களுக்கு இனி அணுகல் இல்லை. நீங்கள் நீக்கும் வரை இது இந்த கணினியில் இருக்கும்
library-status-received-changes = “{ $name }” இல் { $count ->
    [one] { $count } புகைப்படத்தின்
   *[other] { $count } புகைப்படங்களின்
} மாற்றங்கள் பெறப்பட்டன
library-status-removed-for-everyone = யாரோ எல்லாருக்காகவும் { $count ->
    [one] { $count } புகைப்படத்தை
   *[other] { $count } புகைப்படங்களை
} அகற்றினர். கோப்புகள் குப்பையில் உள்ளன
library-error-read-shared-projects = பகிரப்பட்ட திட்டங்களைப் படிக்க முடியவில்லை: { $technical-details }
library-error-shared-not-synced = பகிரப்பட்ட திட்டங்கள் ஒத்திசைக்கப்படவில்லை: { $technical-details }
library-shared-removed-by = { $by } இந்த புகைப்படத்தை பகிரப்பட்ட திட்டத்திலிருந்து அகற்றினார்
library-shared-removed-note = இது இன்னும் இந்த கணினியில் உள்ளது. நீங்கள் அதைச் செய்வது மற்றவர்களுக்கு அனுப்பப்படாது.
library-shared-removed-hint = அதன் பகிரப்பட்ட திருத்தங்கள், மதிப்பீடுகள் மற்றும் விளக்கங்கள் மறுஅமைக்கப்பட்டன
library-shared-bring-back = திருத்தங்களைத் திரும்பக் கொண்டுவா
library-shared-remove-here = இங்கேயும் அகற்று…
library-shared-newer-edits = யாரோ இந்த புகைப்படத்தை Lumenark-இன் புதிய பதிப்பால் திருத்தினர். அதைப் பார்க்க Lumenark-ஐ புதுப்பிக்கவும். அதுவரை, உங்கள் திருத்தங்கள் இந்த கணினியில் இருக்கும்.
library-error-bring-edits-back = திருத்தங்களைத் திரும்பக் கொண்டுவர முடியவில்லை: { $technical-details }
library-status-edits-back = திருத்தங்கள் திரும்ப வந்துவிட்டன. வரலாற்றில் அவற்றை செயல்தவிர்க்கலாம்
library-shared-limits-view = பகிரப்பட்ட திட்டத்தின் இந்த புகைப்படத்தை நீங்கள் பார்க்க மட்டுமே முடியும். அதைத் திருத்த, மற்றவர்கள் பார்க்காத மெய்நிகர் நகலை உருவாக்கவும், அல்லது திட்டத்தின் உரிமையாளரிடம் அனுமதி கேட்கவும்.
library-shared-limits-comment = பகிரப்பட்ட திட்டத்தின் இந்த புகைப்படத்தில் நீங்கள் கருத்து கூறலாம், மேலும் மதிப்பிடலாம். அதைத் திருத்த, மற்றவர்கள் பார்க்காத மெய்நிகர் நகலை உருவாக்கவும், அல்லது திட்டத்தின் உரிமையாளரிடம் அனுமதி கேட்கவும்.
library-note-for-others-delete =  பகிரப்பட்ட திட்டம் உள்ள மற்றவர்களுக்கு தெரிவிக்கப்படுகிறது, மேலும் அவர்கள் பெற்ற கோப்புகள் அவற்றின் குப்பைக்குச் செல்லும்.
library-note-for-others-keep =  பகிரப்பட்ட திட்டம் உள்ள மற்றவர்களுக்கு தெரிவிக்கப்படுகிறது, மேலும் அவற்றின் கோப்புகளும் இருக்கும்.
library-error-retry-sync = மீண்டும் முயற்சிக்க முடியவில்லை: { $technical-details }
library-sign-synced = பகிரப்பட்டது, ஒத்திசைக்கப்பட்டது
library-sign-busy = பகிரப்பட்டது, ஒத்திசைக்கிறது
library-sign-off = பகிரப்பட்டது, ஆஃப்லைன்
library-sign-attention = பகிரப்பட்டது, கவனம் தேவை
library-sign-ended = இந்த திட்டத்திற்கு உங்களுக்கு இனி அணுகல் இல்லை. நீங்கள் நீக்கும் வரை இது இந்த கணினியில் இருக்கும்
library-sign-conflict-one = நீங்களும் வேறொருவரும் அதே மதிப்பை மாற்றினீர்கள். தீர்மானிக்க சொடுக்கவும்
library-sign-conflicts = நீங்களும் மற்றவர்களும் அதே { $count } மதிப்புகளை மாற்றினீர்கள். தீர்மானிக்க சொடுக்கவும்
library-sign-refused = { $count ->
    [one] Hub ஒரு மாற்றத்தை ஏற்கவில்லை
   *[other] Hub { $count } மாற்றங்களை ஏற்கவில்லை
}
library-sign-too-new = யாரோ புகைப்படங்களை Lumenark-இன் புதிய பதிப்பால் திருத்தினர். அவற்றைப் பார்க்க அதை புதுப்பிக்கவும்
library-sign-hub-off = Lumenark Hub அணைக்கப்பட்டுள்ளது, அல்லது இந்த திட்டம் வேறொன்றில் உள்ளது{ $waiting-kind ->
    [zero] { "" }
    [one] { ". ஒரு புகைப்படம் அல்லது கோப்புறை அனுப்பப்பட காத்திருக்கிறது" }
   *[many] { ". " }{ $waiting } புகைப்படங்கள் அல்லது கோப்புறைகள் அனுப்பப்பட காத்திருக்கின்றன
}
library-sign-problem = { $problem }{ $waiting-kind ->
    [zero] { "" }
    [one] { ". ஒரு புகைப்படம் அல்லது கோப்புறை அனுப்பப்பட காத்திருக்கிறது" }
   *[many] { ". " }{ $waiting } புகைப்படங்கள் அல்லது கோப்புறைகள் அனுப்பப்பட காத்திருக்கின்றன
}
library-sign-trash-problem = யாரோ எல்லாருக்காகவும் புகைப்படங்களை அகற்றினர், ஆனால் { $problem-kind ->
    [refresh-failed] கோப்புகள் நகர்த்தப்பட்டன, ஆனால் நூலகத்தைப் புதுப்பிக்க முடியவில்லை: { $technical-details }
    [recheck-photo-failed] செயலாக்குவதற்கு முன் புகைப்படத்தை மீண்டும் சரிபார்க்க முடியவில்லை: { $technical-details }
    [changed-before-processing] செயலாக்குவதற்கு முன் பட்டியல் அல்லது கோப்புகள் மாறின. அதன் பதிவுகள் வைக்கப்பட்டன; குப்பை செயலை மீண்டும் முயற்சிக்கவும்
    [catalog-changed-during-move] கோப்புகள் நகர்த்தப்படும்போது பட்டியல் மாறியது. அதன் பதிவுகள் வைக்கப்பட்டன; மேலும் கோப்புகள் நகர்த்தப்படவில்லை
    [recheck-catalog-failed] கோப்புகள் நகர்த்தப்படும்போது பட்டியலை மீண்டும் சரிபார்க்க முடியவில்லை: { $technical-details }. அதன் பதிவுகள் வைக்கப்பட்டன; மேலும் கோப்புகள் நகர்த்தப்படவில்லை
    [move-failed] { $problem-path }-ஐ குப்பைக்கு நகர்த்த முடியவில்லை: { $technical-details }
    [catalog-changed-retry] கோப்புகள் நகர்த்தப்படும்போது பட்டியல் மாறியது. அதன் பதிவுகள் வைக்கப்பட்டன; குப்பை செயலை மீண்டும் முயற்சிக்கவும்
    [catalog-remove-failed] கோப்புகள் குப்பைக்கு நகர்த்தப்பட்டன, ஆனால் பட்டியல் பதிவுகளை நீக்க முடியவில்லை: { $technical-details }
    [same-file-as-companion] அசலும் அதன் துணையும் அதே கோப்பு
    [compare-companion-failed] அசலையும் அதன் துணையையும் ஒப்பிட முடியவில்லை: { $technical-details }
    [inspect-sidecars-failed] { $problem-path }-க்கான துணைக்கோப்புகளை ஆய்வு செய்ய முடியவில்லை: { $technical-details }
    [sidecar-cataloged-as-photo] துணைக்கோப்பு { $problem-path } புகைப்படம் { $problem-other } ஆகவும் பட்டியலிடப்பட்டுள்ளது
    [check-sidecar-cataloged-failed] துணைக்கோப்பு { $problem-path } பட்டியலிடப்பட்டுள்ளதா என்று சரிபார்க்க முடியவில்லை: { $technical-details }
    [check-sidecar-ownership-failed] { $problem-path }-இன் துணைக்கோப்பு உரிமையை சரிபார்க்க முடியவில்லை: { $technical-details }
    [sidecar-shared] துணைக்கோப்பு { $problem-path } { $problem-other } ஆலும் பயன்படுத்தப்படுகிறது; அதைப் பகிரும் ஒவ்வொரு புகைப்படத்தையும் தேர்ந்தெடு
    [file-shared] { $problem-path } { $problem-other } ஆலும் பயன்படுத்தப்படுகிறது (பட்டியல் ID { $problem-catalog-id }). அதை குப்பைக்கு நகர்த்துவதற்கு முன் ஒவ்வொரு மெய்நிகர் நகலையும் குறிப்பையும் தேர்ந்தெடு
    [not-regular-file] { $problem-path } ஒரு சாதாரண கோப்பு அல்ல
    [file-missing] { $problem-path } இல்லை
    [file-inaccessible] { $problem-path }-ஐ அணுக முடியவில்லை: { $technical-details }
    [check-shared-failed] { $problem-path } பகிரப்பட்டுள்ளதா என்று சரிபார்க்க முடியவில்லை: { $technical-details }
    [duplicate-path-in-plan] { $problem-path } க்கு நீக்கத் திட்டத்தில் ஒன்றுக்கு மேற்பட்ட பாதைகள் உள்ளன; பாதிக்கப்பட்ட அலகுகளுக்கு எந்த கோப்பும் நகர்த்தப்படவில்லை
    [same-file-check-failed] { $problem-path } உம் { $problem-other } உம் அதே கோப்பா என்று சரிபார்க்க முடியவில்லை: { $technical-details }; பாதிக்கப்பட்ட அலகுகளுக்கு எந்த கோப்பும் நகர்த்தப்படவில்லை
   *[raw] { $technical-details }
}
library-sign-waiting-files = பகிரப்பட்டது. வேறு கணினியிலிருந்து { $count ->
    [one] { $count } புகைப்படத்தின்
   *[other] { $count } புகைப்படங்களின்
} கோப்புகளுக்காக காத்திருக்கிறது
library-sign-synced-time = பகிரப்பட்டது. அனைத்தும் ஒத்திசைக்கப்பட்டன{ $time-kind ->
    [zero] { "" }
   *[nonzero] { ", கடைசியாக " }{ $time }
}
library-sign-syncing = பகிரப்பட்டது. ஒத்திசைக்கிறது{ $waiting-kind ->
    [zero] { "" }
    [one] { ". ஒரு புகைப்படம் அல்லது கோப்புறை அனுப்பப்பட காத்திருக்கிறது" }
   *[many] { ". " }{ $waiting } புகைப்படங்கள் அல்லது கோப்புறைகள் அனுப்பப்பட காத்திருக்கின்றன
}

# Library awaited-photo previews.
library-awaited-video-short = இந்த கணினியில் இல்லை
library-awaited-video-long = இந்த வீடியோ வேறு கணினியில் உள்ளது. இந்த திட்டத்தில் புகைப்படங்களின் முன்னோட்டங்கள் மட்டுமே பகிரப்படுகின்றன
library-awaited-no-file-short = கோப்பு இன்னும் இங்கே இல்லை
library-awaited-no-file-long = கோப்பு வேறு கணினியில் உள்ளது. அங்கே Lumenark திறந்திருக்கும்போது அது வரும்
library-awaited-outdated-short = புதிய முன்னோட்டத்திற்காக காத்திருக்கிறது
library-awaited-outdated-long = முன்னோட்டம் உருவாக்கப்பட்ட பிறகு யாரோ இந்த புகைப்படத்தைத் திருத்தினர். அசலுடன் ஒரு கணினியில் Lumenark திறந்திருக்கும்போது புதிய ஒன்று வரும்
library-awaited-preview-short = முன்னோட்டம்
library-awaited-preview-original-long = அசல் வந்துகொண்டிருக்கிறது. அது இங்கே வரும்போது நீங்கள் புகைப்படத்தைத் திருத்தலாம்
library-awaited-preview-only-long = இந்த திட்டத்தில் முன்னோட்டங்கள் மட்டுமே பகிரப்படுகின்றன. நீங்கள் புகைப்படத்தை மதிப்பிடலாம் மற்றும் விவரிக்கலாம், ஆனால் திருத்த முடியாது

# Library shared-projects window. { $rights } and { $field } are stable
# app-side keys.
library-rights-name = { $rights ->
    [owner] உங்களுடையது
    [edit] நீங்கள் திருத்தலாம்
    [comment-and-rate] நீங்கள் கருத்து கூறலாம் மற்றும் மதிப்பிடலாம்
   *[view] நீங்கள் பார்க்கலாம்
}
library-connect-hub = முதலில் Hub-உடன் இணை, அமைப்புகளில் ஒத்துழைப்பு பக்கத்தில்
library-connect-hub-page = முதலில் Hub-உடன் இணை, அமைப்புகளில் ஒத்துழைப்பு பக்கத்தில்.
library-shared-projects-title = பகிரப்பட்ட திட்டங்கள்
library-shared-on-this-computer = இந்த கணினியில்
library-shared-none-can-share = எதுவுமில்லை. ஒரு திட்டத்தைப் பகிர, அதன் பட்டியில் “பகிர்…” என்பதைத் தேர்ந்தெடு.
library-shared-none-cannot-share = எதுவுமில்லை. ஒரு திட்டத்தில் பங்கேற்க, ஓர் அழைப்பின் குறியீட்டை உள்ளிடு.
library-waiting-for-hub = Hub-க்காக காத்திருக்கிறது…
library-shared-too-large = { $count ->
    [one] { $count } புகைப்படம்
   *[other] { $count } புகைப்படங்கள்
}அனுப்ப முடியாது, ஏனென்றால் Hub இந்த அளவு கோப்புகளை ஏற்காது
library-shared-show-photos = புகைப்படங்களைக் காட்டு
library-shared-decide = தீர்மானி…
library-shared-delete-received = பெறப்பட்ட கோப்புகளை நீக்கு…
library-shared-keep-normal = சாதாரண திட்டமாக வை…
library-shared-keep-only-here = இங்கே மட்டும் வை
library-shared-keep-only-here-hint = Hub ஏற்காத மாற்றங்களை அனுப்பாதே. மற்றவர்கள் அவற்றைப் பார்க்க மாட்டார்கள்
library-shared-only-in-hub = Hub-இல் மட்டும்
library-shared-none-other = எதுவுமில்லை. வேறு கணினியில் நீங்கள் பகிரும் அல்லது சேரும் திட்டங்கள் இங்கே தோன்றும்.
library-shared-add-to-computer = இந்த கணினியில் சேர்
library-shared-join-with-code = குறியீட்டுடன் சேர்
library-shared-code-hint = ஓர் அழைப்பின் குறியீடு
library-shared-join = சேர்
library-share-question = “{ $name }”-ஐ பகிரவா?
library-share-question-text = { $count ->
    [one] { $count } புகைப்படம்
   *[other] { $count } புகைப்படங்கள்
}அவற்றின் திருத்தங்கள், மதிப்பீடுகள், திறவுச்சொற்கள், விளக்கங்கள், இருப்பிடங்கள் மற்றும் கருத்துகளுடன் { $server } க்கு அனுப்பப்படுகின்றன, மேலும் பிற்கால மாற்றங்களும். இந்த Hub-ஐ இயக்குபவர் அவற்றைப் பார்க்க முடியும்.
library-share-send-originals = அசல் கோப்புகளை அனுப்பு
library-share-originals-hint = மற்றவர்கள் புகைப்படங்களைத் திருத்தலாம், மேலும் அனைத்து திருத்தங்களையும் உடனே பார்க்கலாம்.
library-share-previews-hint = மற்றவர்களுக்கு சிறிய படங்கள் மட்டுமே கிடைக்கும், அவற்றை அவர்கள் மதிப்பிடலாம் மற்றும் விவரிக்கலாம்.
library-share-files-hint = இந்த கணினியில் Lumenark திறந்திருக்கும்போது கோப்புகள் அனுப்பப்படுகின்றன.
action-share = பகிர்
library-stop-sharing-question = பகிர்வதை நிறுத்தவா?
library-stop-sharing-text = இது இந்த கணினியில் எல்லா புகைப்படங்கள் மற்றும் திருத்தங்களுடன் ஒரு சாதாரண திட்டமாக மாறும். இன்னும் அனுப்பப்படாத மாற்றங்கள் இங்கே மட்டும் இருக்கும்.{ $without-kind ->
    [zero] { "" }
   *[nonzero] { "\u000A\u000A" }{ $without ->
        [one] { $without } புகைப்படத்தின்
       *[other] { $without } புகைப்படங்களின்
    } அசல்கள் இந்த கணினியில் இல்லை. அவை இனி வராது, மேலும் அதற்குப் பிறகு அவற்றின் முன்னோட்டம் இருக்காது.
}
library-stop-sharing-accept = பகிர்வதை நிறுத்து
library-stop-for-everybody = எல்லாருக்கும்
library-stop-for-everybody-hint = மற்றவர்கள் தங்களிடம் உள்ளதை வைத்திருப்பார்கள், ஆனால் மேலும் மாற்றங்கள் கிடைக்காது.
library-leave-question = திட்டத்திலிருந்து வெளியேறவா?
library-leave-text = உங்கள் எந்த கணினியிலும் உங்களுக்கு மேலும் மாற்றங்கள் கிடைக்காது. உரிமையாளர் உங்களை மீண்டும் அழைக்கலாம். இன்னும் அனுப்பப்படாத உங்கள் மாற்றங்கள் இங்கே மட்டும் இருக்கும்.
action-leave = வெளியேறு
library-leave-delete-received = நான் பெற்றதை நீக்கு
library-leave-delete-hint = மற்றவர்களின் கோப்புகள் குப்பைக்குச் செல்லும், மேலும் அவற்றின் புகைப்படங்களும் அவற்றின் உங்கள் திருத்தங்களும் நூலகத்திலிருந்து அகற்றப்படும். அதை Lumenark-இல் செயல்தவிர்க்க முடியாது. நீங்கள் சேர்த்த புகைப்படங்கள் இருக்கும்.
library-leave-keep-hint = இது இந்த கணினியில் எல்லா புகைப்படங்கள் மற்றும் திருத்தங்களுடன் ஒரு சாதாரண திட்டமாக மாறும்.
library-delete-received-question = பெறப்பட்ட கோப்புகளை நீக்கவா?
library-delete-received-text = மற்றவர்களிடமிருந்து { $count ->
    [one] { $count } புகைப்படத்தின்
   *[other] { $count } புகைப்படங்களின்
} கோப்புகள் குப்பைக்குச் செல்லும். புகைப்படங்களும் அவற்றின் உங்கள் திருத்தங்களும் நூலகத்திலிருந்து அகற்றப்படும். அதை Lumenark-இல் செயல்தவிர்க்க முடியாது. நீங்கள் சேர்த்த புகைப்படங்கள் இருக்கும்.
library-keep-normal-question = இதை சாதாரண திட்டமாக வைக்கவா?
library-keep-normal-text = அனைத்து புகைப்படங்களும் திருத்தங்களும் இருக்கும். இது பகிரப்பட்ட திட்டத்துடன் இனி இணைக்கப்படவில்லை.
action-keep = வை
library-status-project-shared = “{ $name }” பகிரப்பட்டுள்ளது
library-error-share-project = திட்டத்தைப் பகிர முடியவில்லை: { $technical-details }
library-status-project-not-shared = திட்டம் இந்த கணினியில் இனி பகிரப்படவில்லை
library-error-stop-sharing = பகிர்வதை நிறுத்த முடியவில்லை: { $technical-details }
library-status-project-already-here = இந்த திட்டம் ஏற்கனவே இந்த கணினியில் உள்ளது
library-status-receiving-project = “{ $name }” பெறப்படுகிறது
library-error-add-project = திட்டத்தைச் சேர்க்க முடியவில்லை: { $technical-details }
library-error-leave-project = திட்டத்திலிருந்து வெளியேற முடியவில்லை: { $technical-details }
library-status-moving-received-files = பெறப்பட்ட கோப்புகளை குப்பைக்கு நகர்த்துகிறது…
library-error-delete-received-files = பெறப்பட்ட கோப்புகளை நீக்க முடியவில்லை: { $technical-details }
library-error-received-not-deleted = { $count ->
    [one] { $count } புகைப்படம்
   *[other] { $count } புகைப்படங்கள்
}நீக்க முடியவில்லை மற்றும் நூலகத்தில் இருக்கும்: { $problem-kind ->
    [refresh-failed] கோப்புகள் நகர்த்தப்பட்டன, ஆனால் நூலகத்தைப் புதுப்பிக்க முடியவில்லை: { $technical-details }
    [recheck-photo-failed] செயலாக்குவதற்கு முன் புகைப்படத்தை மீண்டும் சரிபார்க்க முடியவில்லை: { $technical-details }
    [changed-before-processing] செயலாக்குவதற்கு முன் பட்டியல் அல்லது கோப்புகள் மாறின. அதன் பதிவுகள் வைக்கப்பட்டன; குப்பை செயலை மீண்டும் முயற்சிக்கவும்
    [catalog-changed-during-move] கோப்புகள் நகர்த்தப்படும்போது பட்டியல் மாறியது. அதன் பதிவுகள் வைக்கப்பட்டன; மேலும் கோப்புகள் நகர்த்தப்படவில்லை
    [recheck-catalog-failed] கோப்புகள் நகர்த்தப்படும்போது பட்டியலை மீண்டும் சரிபார்க்க முடியவில்லை: { $technical-details }. அதன் பதிவுகள் வைக்கப்பட்டன; மேலும் கோப்புகள் நகர்த்தப்படவில்லை
    [move-failed] { $problem-path }-ஐ குப்பைக்கு நகர்த்த முடியவில்லை: { $technical-details }
    [catalog-changed-retry] கோப்புகள் நகர்த்தப்படும்போது பட்டியல் மாறியது. அதன் பதிவுகள் வைக்கப்பட்டன; குப்பை செயலை மீண்டும் முயற்சிக்கவும்
    [catalog-remove-failed] கோப்புகள் குப்பைக்கு நகர்த்தப்பட்டன, ஆனால் பட்டியல் பதிவுகளை நீக்க முடியவில்லை: { $technical-details }
    [same-file-as-companion] அசலும் அதன் துணையும் அதே கோப்பு
    [compare-companion-failed] அசலையும் அதன் துணையையும் ஒப்பிட முடியவில்லை: { $technical-details }
    [inspect-sidecars-failed] { $problem-path }-க்கான துணைக்கோப்புகளை ஆய்வு செய்ய முடியவில்லை: { $technical-details }
    [sidecar-cataloged-as-photo] துணைக்கோப்பு { $problem-path } புகைப்படம் { $problem-other } ஆகவும் பட்டியலிடப்பட்டுள்ளது
    [check-sidecar-cataloged-failed] துணைக்கோப்பு { $problem-path } பட்டியலிடப்பட்டுள்ளதா என்று சரிபார்க்க முடியவில்லை: { $technical-details }
    [check-sidecar-ownership-failed] { $problem-path }-இன் துணைக்கோப்பு உரிமையை சரிபார்க்க முடியவில்லை: { $technical-details }
    [sidecar-shared] துணைக்கோப்பு { $problem-path } { $problem-other } ஆலும் பயன்படுத்தப்படுகிறது; அதைப் பகிரும் ஒவ்வொரு புகைப்படத்தையும் தேர்ந்தெடு
    [file-shared] { $problem-path } { $problem-other } ஆலும் பயன்படுத்தப்படுகிறது (பட்டியல் ID { $problem-catalog-id }). அதை குப்பைக்கு நகர்த்துவதற்கு முன் ஒவ்வொரு மெய்நிகர் நகலையும் குறிப்பையும் தேர்ந்தெடு
    [not-regular-file] { $problem-path } ஒரு சாதாரண கோப்பு அல்ல
    [file-missing] { $problem-path } இல்லை
    [file-inaccessible] { $problem-path }-ஐ அணுக முடியவில்லை: { $technical-details }
    [check-shared-failed] { $problem-path } பகிரப்பட்டுள்ளதா என்று சரிபார்க்க முடியவில்லை: { $technical-details }
    [duplicate-path-in-plan] { $problem-path } க்கு நீக்கத் திட்டத்தில் ஒன்றுக்கு மேற்பட்ட பாதைகள் உள்ளன; பாதிக்கப்பட்ட அலகுகளுக்கு எந்த கோப்பும் நகர்த்தப்படவில்லை
    [same-file-check-failed] { $problem-path } உம் { $problem-other } உம் அதே கோப்பா என்று சரிபார்க்க முடியவில்லை: { $technical-details }; பாதிக்கப்பட்ட அலகுகளுக்கு எந்த கோப்பும் நகர்த்தப்படவில்லை
   *[raw] { $technical-details }
}
library-status-removed-others = மற்றவர்களின் { $count ->
    [one] { $count } புகைப்படம்
   *[other] { $count } புகைப்படங்கள்
}இந்த கணினியிலிருந்து அகற்றப்பட்டன
library-status-changes-stay-here = இந்த மாற்றங்கள் இந்த கணினியில் மட்டும் இருக்கும்
library-error-keep-changes = மாற்றங்களை வைக்க முடியவில்லை: { $technical-details }
library-error-store-project-settings = திட்டத்தின் அமைப்புகளைச் சேமிக்க முடியவில்லை: { $technical-details }
library-member-rights = { $rights ->
    [view] பார்
    [comment-and-rate] கருத்து மற்றும் மதிப்பீடு
    [edit] திருத்து
   *[owner] உரிமையாளர்
}
library-member-rights-hint = { $rights ->
    [view] அவர்கள் அனைத்து திருத்தங்களுடன் புகைப்படங்களைப் பார்க்கிறார்கள், மேலும் கோப்புகளைப் பெறுகிறார்கள்.
    [comment-and-rate] அவர்கள் கருத்துகளை எழுதலாம், நட்சத்திரங்கள் கொடுக்கலாம், மேலும் வண்ண லேபிள்களை அமைக்கலாம்.
   *[edit] அவர்கள் அனைத்தையும் மாற்றலாம், மேலும் புகைப்படங்களைச் சேர்க்கவும் அகற்றவும் செய்யலாம்.
}
library-members-owner-only = திட்டத்தின் உரிமையாளர் மட்டுமே மக்களை அழைக்கவும் அகற்றவும் முடியும்.
library-members-delete-files = எல்லாருக்கும் கோப்புகளை நீக்கு
library-members-delete-files-hint = யாரோ திட்டத்திலிருந்து ஒரு புகைப்படத்தை அகற்றினால், மற்றவர்கள் பெற்ற கோப்பு அவற்றின் குப்பைக்குச் செல்லும். அவர்கள் தாங்களே சேர்த்த கோப்புகள் எப்போதும் இருக்கும், மேலும் இன்னும் அனுப்பப்படாத மாற்றங்கள் உள்ள புகைப்படங்களும் அவ்வாறே. இது இல்லாமல், பெறப்பட்ட கோப்புகள் ஒருபோதும் நீக்கப்படாது.
library-members-header = உறுப்பினர்கள்
action-refresh = புதுப்பி
library-members-nobody = வேறெவருக்கும் அணுகல் இல்லை.
library-members-since = { $date } முதல்
library-members-remove = அகற்று…
library-members-invite = யாரையாவது அழை
library-members-no-permissions = Hub-இன் இந்த பதிப்பில் அனுமதிகள் இல்லை, எனவே நீங்கள் அழைப்பவர் அனைவரும் அனைத்தையும் மாற்றலாம். அவர்கள் என்ன செய்யலாம் என்பதைத் தேர்ந்தெடுக்க Hub-ஐ புதுப்பிக்கவும்.
library-members-they-can = அவர்கள் செய்யலாம்
library-members-create-code = ஒரு குறியீட்டை உருவாக்கு
library-members-invitation-text = ஒரு நபருக்கு, “{ $rights }” அனுமதியுடன். இது மேலும் { $minutes } நிமிடங்களுக்கு வேலை செய்யும்.
library-members-invitation-hint = அவர்களுக்கு Hub-இன் முகவரியும் தேவை. அவர்கள் இரண்டையும் அமைப்புகளில், ஒத்துழைப்பு பக்கத்தில் உள்ளிடுகிறார்கள், அல்லது இந்த Hub-ஐ ஏற்கனவே பயன்படுத்தினால் “பகிரப்பட்ட திட்டங்கள்” இல் குறியீட்டை மட்டும் உள்ளிடுகிறார்கள்.
library-members-title = “{ $name }” இல் உள்ளவர்கள்
library-members-remove-question = { $name }-ஐ திட்டத்திலிருந்து அகற்றவா?
library-members-remove-text = அவர்களுக்கு மேலும் மாற்றங்கள் கிடைக்காது, அவர்களின் எந்த கணினியிலும். அவர்கள் ஏற்கனவே பெற்ற கோப்புகள் மற்றும் திருத்தங்கள் அவர்களிடம் இருக்கும், அவற்றை யாராலும் திரும்ப எடுக்க முடியாது.
library-conflict-field = { $field ->
    [edits] திருத்தங்கள்
    [rating] மதிப்பீடு
    [color] வண்ண லேபிள்
    [flag] கொடி
    [title] தலைப்பு
    [caption] விளக்கம்
    [creator] உருவாக்குநர்
    [copyright] பதிப்புரிமை
    [location] இருப்பிடம்
    [capture-time] பதிவு நேரம்
    [custom] தனிப்பயன் புலம்
    [name] பெயர்
   *[value] மதிப்பு
}
library-conflict-value-none = எதுவுமில்லை
library-conflict-value-rating = 5 நட்சத்திரங்களில் { $value }
library-conflict-value-rejected = நிராகரிக்கப்பட்டது
library-conflict-value-picked = தேர்ந்தெடுக்கப்பட்டது
library-conflict-value-removed = அகற்றப்பட்டது
library-conflicts-title = நீங்களும் மற்றவர்களும் மாற்றியது
library-conflicts-text = நீங்களும் வேறொருவரும் இந்த மதிப்புகளை ஒரே நேரத்தில் மாற்றினீர்கள். நீங்கள் தீர்மானிக்கும் வரை உங்கள் புகைப்படங்கள் உங்கள் மதிப்புகளை வைத்திருக்கும், மற்றவர்கள் தங்களுடையதை வைத்திருப்பார்கள்.
library-conflicts-keep-mine = என்னுடைய அனைத்தையும் வை…
library-conflicts-use-theirs = அவர்களுடைய அனைத்தையும் பயன்படுத்து…
library-conflicts-field-of = { $name }-இன் { $field }
library-conflicts-you = நீங்கள்
library-conflicts-keep-mine-button = என்னுடையதை வை
library-conflicts-use-theirs-button = அவர்களுடையதைப் பயன்படுத்து
library-conflicts-use-all-question = மற்றவர்களின் { $count } மதிப்புகளைப் பயன்படுத்தவா?
library-conflicts-keep-all-question = உங்கள் { $count } மதிப்புகளை வைக்கவா?
library-conflicts-use-all-text = உங்களுடையவை மாற்றப்படும். உங்கள் திருத்தங்கள் புகைப்படங்களின் வரலாற்றில் இருக்கும், ஆனால் உங்கள் மதிப்பீடுகள், லேபிள்கள் மற்றும் விளக்கங்களைத் திரும்பக் கொண்டுவர முடியாது.
library-conflicts-keep-all-text = அவை அனைத்து கணினிகளிலும் மற்றவர்களின்வற்றை மாற்றும். திருத்தங்கள் புகைப்படங்களின் வரலாற்றில் இருக்கும்.
library-conflicts-use-for-all = அனைத்திற்கும் பயன்படுத்து
library-error-read-conflicts = நீங்கள் தீர்மானிக்க வேண்டியதைப் படிக்க முடியவில்லை: { $technical-details }
library-error-store-decision = உங்கள் தீர்மானத்தைச் சேமிக்க முடியவில்லை: { $technical-details }

# Import progress, reports, views, and history merged from the parent branch.
import-summary = { $state ->
    [pending] இறக்குமதி தொடங்கப்படவில்லை
    [running] இறக்குமதி இயங்குகிறது
    [interrupted] இறக்குமதி துண்டிக்கப்பட்டது
    [failed] இறக்குமதி தோல்வியடைந்தது
    [cancelled] இறக்குமதி நிறுத்தப்பட்டது
   *[completed] இறக்குமதி முடிந்தது
}: { $added } சேர்க்கப்பட்டன{ $combined-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $combined } JPEG RAW உடன் இணைக்கப்பட்டது
}{ $duplicates-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $duplicates } ஏற்கனவே நூலகத்தில் உள்ளன
}{ $found-again-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $found-again } மீண்டும் கண்டறியப்பட்டன
}{ $replaced-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $replaced } மாற்றப்பட்டன
}{ $with-sidecar-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $with-sidecar } XMP துணைக்கோப்புடன்
}{ $unsupported-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $unsupported } மற்ற வடிவங்களில் தவிர்க்கப்பட்டன
}{ $failed-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $failed } தோல்வியடைந்தன
}{ $not-removed-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $not-removed } மூலத்திலிருந்து அகற்றப்படவில்லை
}{ $developed-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $developed } வெளிநாட்டு மேம்பாட்டு பொருத்தங்களுடன்
}{ $left-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $left } மீதமுள்ளன
}

import-report-title = இறக்குமதி அறிக்கை

import-report-not-imported = இறக்குமதி செய்யப்படாதவை

import-report-not-removed = இறக்குமதி செய்யப்பட்டவை, ஆனால் இன்னும் கேமரா அல்லது அட்டையில் உள்ளன

import-report-failed-sidecars = அவற்றின் XMP துணைக்கோப்பு இல்லாமல் இறக்குமதி செய்யப்பட்டவை

import-report-comment-issues = கருத்துகள் இல்லாமல் இறக்குமதி செய்யப்பட்டவை (நிலையான மெட்டாடேட்டா வைக்கப்பட்டது)

import-report-foreign-edits-title = பிற பயன்பாடுகளின் திருத்தங்கள் கண்டறியப்பட்டன

import-report-foreign-edits-description = ஆதரிக்கப்படும் உலகளாவிய புலங்கள் мүмкінபோது இறக்குமதி செய்யப்படுகின்றன. வெளிநாட்டு XMP கோப்புகளில் இருக்கும்.

import-report-foreign-edit-count = { $name }: { $count ->
    [one] { $count } புகைப்படம்
   *[other] { $count } புகைப்படங்கள்
}

import-report-develop-title = வெளிநாட்டு மேம்பாட்டு இணக்கம்

import-report-develop-summary = { $image } — { $source } (பொருத்துதல் v{ $mapping-version }, செயல்முறை { $process-kind ->
    [version] { $process }
    [assumed-2012] Process 2012 எனக் கருதப்பட்டது
   *[unknown] தெரியாதது
})

import-report-develop-counts = { $mapped } பொருத்தப்பட்டன, { $changed } மாற்றப்பட்டன; { $applied ->
    [applied] பயன்படுத்தப்பட்டன
   *[not-applied] பயன்படுத்தப்படவில்லை
}

status-importing-photos = புகைப்படங்களை இறக்குமதி செய்கிறது…

status-import-stopping = நிறுத்துகிறது…

import-action-stop = இறக்குமதியை நிறுத்து
import-stop-question = இந்த இறக்குமதியை நிறுத்தவா?
import-stop-text = { $done } / { $total } கோப்புகள் முடிந்தன. ஏற்கனவே இறக்குமதி செய்யப்பட்ட புகைப்படங்கள் நூலகத்தில் இருக்கும், மேலும் மற்றவற்றுடன் பிறகு தொடரலாம். நீங்கள் தீர்மானிக்கும் வரை இறக்குமதி தொடரும்.
import-stop-decline = இறக்குமதி செய்வதைத் தொடர்

import-progress = { $done } / { $total }

import-job-problem = { $state ->
    [pending] இறக்குமதி தொடங்கப்படவில்லை
    [running] இறக்குமதி இயங்குகிறது
    [interrupted] இறக்குமதி துண்டிக்கப்பட்டது
    [failed] இறக்குமதி தோல்வியடைந்தது
    [cancelled] இறக்குமதி நிறுத்தப்பட்டது
   *[completed] இறக்குமதி முடிந்தது
}: { $technical-details }

error-import-not-finished = இறக்குமதி முடியவில்லை: { $technical-details }

error-import-history-read = கடைசி இறக்குமதிகளைப் படிக்க முடியவில்லை: { $technical-details }

error-import-history = இறக்குமதி வரலாற்றைப் புதுப்பிக்க முடியவில்லை: { $technical-details }

import-interrupted = ஒரு இறக்குமதி துண்டிக்கப்பட்டது

import-left-to-import = { $count ->
    [one] { $count } புகைப்படம் இறக்குமதி செய்ய மீதமுள்ளது
   *[other] { $count } புகைப்படங்கள் இறக்குமதி செய்ய மீதமுள்ளன
}

import-action-show = காட்டு

import-action-continue = தொடர்

import-action-continue-import = இறக்குமதியைத் தொடர்

import-continue-hint = மீதமுள்ளவற்றை அதே தேர்வுகளுடன் இறக்குமதி செய்

import-interrupted-count = { $count ->
    [one] { $count } இறக்குமதி துண்டிக்கப்பட்டது
   *[other] { $count } இறக்குமதிகள் துண்டிக்கப்பட்டன
}

import-history-title = இறக்குமதி வரலாறு

import-history-preserved = இந்த பட்டியலிலிருந்து ஒரு இறக்குமதியை அகற்றினால் புகைப்படங்கள் நூலகத்தில் இருக்கும்.

import-history-empty = இன்னும் இறக்குமதிகள் இல்லை

import-history-running = இப்போது இறக்குமதி செய்கிறது. நிலை பட்டி முன்னேற்றத்தைக் காட்டுகிறது

import-history-unreadable = இவற்றைப் படிக்க முடியாது

import-action-retry-failed = தோல்வியடைந்த கோப்புகளை மீண்டும் முயற்சிக்கவும்

import-retry-hint = தோல்வியடைந்த கோப்புகளை மீண்டும் இறக்குமதி செய், எடுத்துக்காட்டாக வட்டில் இடம் செய்த பிறகு

import-action-show-report = அறிக்கையைக் காட்டு

import-report-hint = சிக்கல்கள் உள்ள கோப்புகளைப் பட்டியலிடு

import-action-remove = அகற்று

import-remove-hint = இந்த இறக்குமதியை மறந்துவிடு. புகைப்படங்கள் நூலகத்தில் இருக்கும்

import-wait-finished = தற்போதைய இறக்குமதி முடியும் வரை காத்திரு

import-dropped-files = { $count ->
    [one] 1 இழுத்துவிடப்பட்ட கோப்பு
   *[other] { $count } இழுத்துவிடப்பட்ட கோப்புகள்
}

import-drop-mixed = அவற்றை இறக்குமதி செய்ய கோப்புகளையோ அல்லது ஒரு தனி கோப்புறைகளையோ இழுத்துவிடு

import-none = எதுவுமில்லை

import-button = இறக்குமதி { $files-kind ->
    [photos] { $photos ->
    [one] { $photos } புகைப்படம்
   *[other] { $photos } புகைப்படங்கள்
}
    [videos] { $videos ->
    [one] { $videos } வீடியோ
   *[other] { $videos } வீடியோக்கள்
}
   *[both] { $photos ->
    [one] { $photos } புகைப்படம்
   *[other] { $photos } புகைப்படங்கள்
} மற்றும் { $videos ->
    [one] { $videos } வீடியோ
   *[other] { $videos } வீடியோக்கள்
}
}{ $skipped-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $skipped } ஐத் தவிர்
}

import-folder-in-library = நூலகத்தில் உள்ள கோப்புறை

import-create-folder-inside = அதில் ஒரு புதிய கோப்புறையை உருவாக்கு

import-create-folder = ஒரு புதிய கோப்புறையை உருவாக்கு

import-folder-name-hint = கோப்புறையின் பெயர்

import-missing-select-photos = முதலில் இறக்குமதி செய்ய வேண்டிய புகைப்படங்களைத் தேர்ந்தெடு

import-missing-destination = முதலில் புகைப்படங்களுக்கான கோப்புறையைத் தேர்ந்தெடு

import-missing-folder-name = முதலில் புதிய கோப்புறைக்கு ஒரு பெயரை உள்ளிடு

import-from = இருந்து

import-folder-with-photos = புகைப்படங்கள் உள்ள கோப்புறை

import-memory-card = நினைவக அட்டை: { $name }

import-camera = கேமரா: { $name }

import-looking-for-devices = கேமராக்கள் மற்றும் நினைவக அட்டைகளைத் தேடுகிறது…

import-no-devices = எந்த கேமரா அல்லது நினைவக அட்டையும் இணைக்கப்படவில்லை.

import-search-again = மீண்டும் தேடு

import-include-subfolders = துணைகோப்புறைகளைச் சேர்

import-create-source-folders = மூலத்தின் கோப்புறைகளை உருவாக்கு

import-only-new-photos = புதிய புகைப்படங்கள் மட்டும்

import-only-show-new-photos = புதிய புகைப்படங்களை மட்டும் காட்டு

import-all-formats = அனைத்து வடிவங்கள்

import-select-all = அனைத்தையும் தேர்ந்தெடு

import-select-none = எதையும் தேர்ந்தெடுக்காதே

import-photo-size-hint = புகைப்படங்களின் அளவு

import-compare-library = { $count ->
    [one] { $count } புகைப்படத்தை
   *[other] { $count } புகைப்படங்களை
}நூலகத்துடன் ஒப்பிடு…

import-compare-library-hint = நூலகத்தில் இந்த புகைப்படங்கள் ஏற்கனவே இருக்கலாம். அவற்றைத் தவிர்க்கவா, நூலகத்தில் உள்ள புகைப்படத்தை மாற்றவா, அல்லது இரண்டையும் வைக்கவா என்பதைத் தேர்ந்தெடு

import-filter-shown = { $shown } / { $all } காட்டப்படுகின்றன, { $selected } தேர்ந்தெடுக்கப்பட்டன

import-comparing-library = நூலகத்துடன் ஒப்பிடுகிறது: { $checked } / { $all }

import-looking-similar = ஒத்த புகைப்படங்களைத் தேடுகிறது: { $count } மீதமுள்ளன

import-library-not-compared = நூலகத்தின் { $count ->
    [one] { $count } புகைப்படம்
   *[other] { $count } புகைப்படங்கள்
}இன்னும் ஒப்பிடப்படவில்லை

import-unsupported-count = மற்ற வடிவங்களில்: { $count }

import-exports-left-out = ஏற்றுமதிகள் உள்ள கோப்புறைகள், காட்டப்படவில்லை: { $count }

import-exports-left-out-hint = திட்டங்களின் ஏற்றுமதிகள் இறக்குமதி செய்ய வேண்டிய புகைப்படங்கள் அல்ல. அவற்றை இறக்குமதி செய்ய அத்தகைய கோப்புறையை அதுவாகவே தேர்ந்தெடு.

import-unreadable-folders = படிக்க முடியாத கோப்புறைகள்: { $count }

import-not-read = படிக்கப்படவில்லை

import-looking-for-photos = புகைப்படங்களைத் தேடுகிறது…

import-choose-source = ஒரு கேமராவையோ அல்லது புகைப்படங்கள் உள்ள கோப்புறைகளையோ தேர்ந்தெடு.

import-no-photos = இங்கே புகைப்படங்கள் இல்லை.

import-no-filter-match = வடிப்பானுடன் எந்த புகைப்படமும் பொருந்தவில்லை.

import-compare-with-library = நூலகத்துடன் ஒப்பிடு

import-compare-with-similar-new = ஒத்த புதிய புகைப்படங்களுடன் ஒப்பிடு

import-compare-with-similar-new-ellipsis = ஒத்த புதிய புகைப்படங்களுடன் ஒப்பிடு…

import-compare-with-library-ellipsis = நூலகத்துடன் ஒப்பிடு…

import-choose = தேர்ந்தெடு…

import-combine-raw-jpeg = RAW மற்றும் JPEG-ஐ இணை

import-combine-raw-jpeg-hint = அதே கோப்புறையில் அதே பெயர் உள்ள ஒரு RAW மற்றும் ஒரு JPEG அல்லது HEIC கோப்பு ஒரு புகைப்படமாக மாறும். Lumenark RAW கோப்பைத் திருத்துகிறது, மேலும் மற்றொன்றை அதனுடன் வைத்திருக்கிறது

import-include-videos = வீடியோக்களைச் சேர்

import-include-videos-hint = வீடியோக்களுக்கு புகைப்படங்களைப் போல மதிப்பீடுகள், திறவுச்சொற்கள் மற்றும் கோப்புறைகள் கிடைக்கும். அவை கணினியின் இயல்புநிலை பிளேயரில் திறக்கும்

import-look-for-similar = ஒத்த புகைப்படங்களைத் தேடு

import-look-for-similar-hint = புதிய புகைப்படங்கள் நூலகத்தில் உள்ளவற்றுடன் எப்படி தோற்றமளிக்கின்றன என்பதை ஒப்பிடுகிறது, எடுத்துக்காட்டாக சிறிய நகல்களைக் கண்டுபிடிக்க. இது ஒவ்வொரு புகைப்படத்தையும் முழுமையாகப் படிக்கிறது, எனவே அதிக நேரம் எடுக்கும். நீங்கள் வேறுவிதமாக தீர்மானிக்காவிட்டால் ஒத்த புகைப்படங்கள் இறக்குமதி செய்யப்படும்

import-similar-library-hint = நூலகம் முன்பு ஒப்பிடப்பட்டிருந்தால் மட்டுமே ஒத்த புகைப்படங்கள் கண்டறியப்படும். அதற்காக நூலகத்தில் “ஒத்த புகைப்படங்களைக் கண்டுபிடி…” என்பதைப் பயன்படுத்து

import-similar-disabled-camera = கேமராக்களுக்கு அல்ல, ஏனென்றால் அவற்றின் முன்னோட்டங்கள் மிகச் சிறியவை

import-leave-files = அவற்றை அவற்றின் இடத்திலேயே விடு

import-camera-copy-disabled-hint = கேமரா அல்லது நினைவக அட்டையில் உள்ள புகைப்படங்கள் நகலெடுக்கப்பட வேண்டும், ஏனென்றால் அது எப்போதும் இணைக்கப்பட்டிருக்காது

import-copy-to-folder = அவற்றை ஒரு கோப்புறைக்கு நகலெடு

import-source-stays = மூலம் அப்படியே இருக்கும்

import-move-to-folder = அவற்றை ஒரு கோப்புறைக்கு நகர்த்து

import-move-hint = ஒவ்வொரு புகைப்படமும் அதன் நகலைச் சரிபார்த்த பிறகு மூலத்திலிருந்து நீக்கப்படும்

import-destination-folder = புகைப்படங்களுக்கான கோப்புறை

import-by-date = ஆண்டு, மாதம் மற்றும் நாளுக்கு துணைகோப்புறைகளைப் பயன்படுத்து

import-back-to-library-hint = நூலகத்திற்குத் திரும்பு (Esc)

import-folder-missing = இந்த கோப்புறை இல்லை: { $path }

import-project-folder = திட்டத்தின் வட்டில் உள்ள கோப்புறையில்

import-project-folder-hint = புகைப்படங்கள் இந்த திட்டத்திற்காக இருப்பதால் பரிந்துரைக்கப்படுகிறது. அதன் கோப்புறையில் ஏற்கனவே உள்ள கோப்புகள் அவற்றின் இடத்திலேயே இருக்கும். வேறு தேர்வு இந்த முறை மட்டுமே கணக்கிடப்படும்.

import-new-photos = புதிய புகைப்படங்கள்

import-preset = முன்னமைவு

import-edits = திருத்தங்கள்

import-keywords = திறவுச்சொற்கள்

import-keywords-example-hint = வாடிக்கையாளர் X, இடங்கள்/இத்தாலி

import-keywords-separator-hint = காற்புள்ளிகளால் பிரிக்கப்பட்டவை. ஒரு / ஒரு திறவுச்சொல்லை மற்றொன்றுக்குள் இடுகிறது

import-metadata = மெட்டாடேட்டா

import-template-deleted = நீக்கப்பட்ட ஒரு வார்ப்புரு

import-custom-template-hint = புகைப்படங்களுக்கு மதிப்பு இல்லாத தனிப்பயன் புலங்களை நிரப்புகிறது

import-same-as-previous = முந்தைய புகைப்படத்தைப் போலவே

import-previous-edits-hint = அதன் சரிசெய்தல்கள், அடுக்குகள், பழுதுநீக்கங்கள் மற்றும் வெட்டு இல்லாமல்

import-no-develop-presets = இங்கே தேர்ந்தெடுக்க மேம்பாட்டில் முன்னமைவுகளை சேமி

import-only-watched-folder = கண்காணிக்கப்படும் கோப்புறைக்கு மட்டும்

import-delete = நீக்கு

import-delete-preset-hint = நூலகம் மாறாது

import-save-ellipsis = சேமி…

import-save-preset-hint = மீண்டும் பயன்படுத்த கீழுள்ள தேர்வுகளை சேமி

import-preset-name-hint = முன்னமைவு பெயர்

import-action-save = சேமி

import-action-replace = மாற்று

import-save-presets-error = முன்னமைவுகளைச் சேமிக்க முடியவில்லை: { $technical-details }

import-edits-as-imported = இறக்குமதி செய்யப்படுவது போல

import-edits-from-library = நூலகத்தில் உள்ள புகைப்படத்தின்வை

import-choice-name = { $choice ->
    [skip] தவிர்
    [replace] மாற்று
    [keep-both] இரண்டையும் வை
   *[undecided] தீர்மானிக்கப்படாதது
}

import-choice-description = { $choice ->
    [skip] நூலகத்தில் உள்ள புகைப்படத்தை மட்டும் வை
    [replace] புதிய கோப்பைப் பயன்படுத்து, நூலகத்தின் திருத்தங்கள் மற்றும் மதிப்பீட்டுடன்
   *[keep-both] புதிய கோப்பை வேறு புகைப்படமாக இறக்குமதி செய்
}

import-badge = { $kind ->
    [replaces] மாற்றுகிறது
    [keep-both] இரண்டையும் வை
    [keep] வை
    [in-library] நூலகத்தில்
    [same-shot] நூலகத்தில் அதே ஷாட்
    [similar-in-library] நூலகத்தில் ஒத்தது
    [similar-new] ஒத்த புதிய புகைப்படம்
    [sharpest] கூர்மையானது
    [stays] இருக்கும்
   *[similar] ஒத்தது
}

import-review-title = { $side ->
    [new-file] புதிய கோப்பு
    [in-library] நூலகத்தில்
    [stays] இருக்கும்
   *[similar] ஒத்தது
}

import-facts-label = { $field ->
    [name] பெயர்
    [pixels] பிக்சல்கள்
    [file-size] கோப்பு அளவு
    [taken] எடுக்கப்பட்டது
    [folder] கோப்புறை
   *[edits] திருத்தங்கள்
}

import-edits-text = { $state ->
    [edited] திருத்தப்பட்டது
   *[not-edited] திருத்தப்படவில்லை
}{ $rating-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $rating }
}{ $variant-kind ->
    [zero] { "" }
   *[nonzero] { ", " }மெய்நிகர் நகல் { $variant }
}

import-loading = ஏற்றுகிறது…

import-only-small-preview = இறக்குமதி செய்யப்படும் வரை சிறிய முன்னோட்டம் மட்டும்

import-all-photos = அனைத்து புகைப்படங்கள்

import-back-to-all-photos-hint = அனைத்து புகைப்படங்களுக்குத் திரும்பு (Esc)

import-previous-photo-hint = முந்தைய புகைப்படம் (இடது அம்பு விசை)

import-next-photo-hint = அடுத்த புகைப்படம் (வலது அம்பு விசை)

import-review-similar-look = ஒத்ததாகத் தோற்றமளிக்கிறது. இது ஒரு நகலாகவோ அல்லது அதே பொருளின் வேறு புகைப்படமாகவோ இருக்கலாம்

import-review-same-shot = அதே பெயர் மற்றும் நேரம், ஆனால் வேறு கோப்பு

import-review-camera-same = அதே பெயர், அளவு மற்றும் நேரம்

import-review-identical = கோப்புகள் ஒன்றே

import-copy-number = நகல் { $number }

import-choice-shortcut-hint = { $choice ->
    [skip] விசை { $number }
    [replace] முந்தைய கோப்பு நீக்கப்படாது. மெய்நிகர் நகல்களும் புதிய கோப்பைப் பயன்படுத்தும். விசை { $number }
   *[keep-both] நூலகத்தில் உள்ள புகைப்படம் மாறாது. விசை { $number }
}

import-choice-disabled-hint = நூலகம் இந்த கோப்பை ஒரு RAW புகைப்படத்தின் JPEG ஆகக் கொண்டுள்ளது, அல்லது இரண்டில் ஒன்று மட்டுமே RAW கோப்பு. அதே திருத்தங்கள் பொருந்தாது

import-use-choice-for-all = “{ $choice ->
    [skip] தவிர்
    [replace] மாற்று
   *[keep-both] இரண்டையும் வை
}” ஐ அனைத்து { $count } { $kind ->
    [identical] ஒன்றான
   *[matching] பொருந்தும்
} புகைப்படங்களுக்கும் பயன்படுத்து

import-duplicate-counts = { $skip-kind ->
    [zero] { "" }
   *[nonzero] தவிர்: { $skip }
}{ $replace-kind ->
    [zero] { "" }
   *[nonzero] { $skip-kind ->
    [zero] { "" }
   *[nonzero] { " · " }
}மாற்று: { $replace }
}{ $keep-both-kind ->
    [zero] { "" }
   *[nonzero] { $skip-kind ->
    [zero] { $replace-kind ->
    [zero] { "" }
   *[nonzero] { " · " }
}
   *[nonzero] { " · " }
}இரண்டையும் வை: { $keep-both }
}

import-watch-folder-with-new-photos = புதிய புகைப்படங்கள் உள்ள கோப்புறை

import-watch-combine-hint = ஒரு ஷாட்டின் RAW மற்றும் JPEG கோப்பு ஒரு புகைப்படமாக மாறும்

import-watch-show-each-large = ஒவ்வொரு புதிய புகைப்படத்தையும் பெரிதாகக் காட்டு

import-watch-description = இந்த கோப்புறையில் உள்ள புதிய புகைப்படங்கள் உடனே இறக்குமதி செய்யப்படும். உங்கள் கேமராவின் மென்பொருள் அதன் புகைப்படங்களைச் சேமிக்கும் கோப்புறையைத் தேர்ந்தெடு.

import-watch-folder-to-watch = கவனிக்க வேண்டிய கோப்புறை

import-watch-import-existing = அங்கே ஏற்கனவே உள்ள புகைப்படங்களை இறக்குமதி செய்

import-watch-missing-folder = முதலில் கவனிக்க வேண்டிய கோப்புறையைத் தேர்ந்தெடு

import-watch-title = ஒரு கோப்புறையைக் கவனி

import-watch-start = கவனிக்கத் தொடங்கு

import-watching = { $folder } ஐக் கவனிக்கிறது

import-watching-without-exports = { $folder } ஐக் கவனிக்கிறது, திட்டங்களின் ஏற்றுமதிகள் இல்லாமல்

import-watch-session-ended = அமர்வு முடிந்தது: { $count ->
    [one] { $count } புகைப்படம்
   *[other] { $count } புகைப்படங்கள்
}சேர்க்கப்பட்டன

import-watch-stopped = கோப்புறையை கவனிப்பதை நிறுத்தியது: { $count ->
    [one] { $count } புகைப்படம்
   *[other] { $count } புகைப்படங்கள்
}சேர்க்கப்பட்டன

import-watch-internal-error = கோப்புறையை கவனிப்பதை நிறுத்தியது: உள் பிழை ஏற்பட்டது

import-watch-new-photos = புதிய புகைப்படங்கள்: { $count ->
    [one] { $count } புகைப்படம்
   *[other] { $count } புகைப்படங்கள்
}

import-watch-stop = கவனிப்பதை நிறுத்து

import-watch-show-new-photos = புதிய புகைப்படங்களைக் காட்டு

import-watch-show-new-photos-hint = நூலகம் திறந்திருக்கும்போது ஒவ்வொரு புதிய புகைப்படத்தையும் பெரிதாகக் காட்டு

import-watch-not-imported = { $count } இறக்குமதி செய்யப்படவில்லை

import-watch-retry-hint = தானாக மீண்டும் முயற்சிக்கப்பட்டது

import-watch-unavailable = கண்காணிக்கப்படும் கோப்புறை கிடைக்கவில்லை

import-watch-session-count = { $name }: { $count } புதியவை

import-watch-folder-count = { $name } ஐக் கவனிக்கிறது: { $count } புதியவை

# Tethered sessions. Session names, camera models, firmware versions, setting
# values of the camera, and raw diagnostics are values and remain verbatim.
# Select keys are stable app values, not English text. The storage keys match
# the stable capturetarget values of the camera contract.
import-tether-folder-hint = அனைத்து அமர்வுகளுக்கான கோப்புறை
import-tether-subfolders = { $subfolders ->
    [none] துணைகோப்புறைகள் இல்லை
    [by-hour] ஒவ்வொரு மணிக்கும் ஒரு துணைகோப்புறை
   *[by-shot-number] ஒவ்வொரு 100 ஷாட்களுக்கும் ஒரு துணைகோப்புறை
}
import-tether-missing-library = முதலில் libgphoto2-ஐ நிறுவு
import-tether-missing-session-name = முதலில் அமர்வுக்கு ஒரு பெயரை உள்ளிடு
import-tether-missing-folder = முதலில் புகைப்படங்களை எங்கே சேமிப்பது என்று தேர்ந்தெடு
import-tether-install-macos = Homebrew உடன் அதை நிறுவு: brew install libgphoto2
import-tether-install-linux = libgphoto2 (Fedora) அல்லது libgphoto2-6 (Debian மற்றும் Ubuntu) தொகுப்பை நிறுவு
import-tether-library-missing = கேமராக்களைக் கட்டுப்படுத்த இலவச நூலகம் libgphoto2 தேவை, அது கண்டறியப்படவில்லை.
import-tether-error-library-missing = libgphoto2 நிறுவப்படவில்லை: { $technical-details }
import-tether-error-in-use = வேறு நிரல் கேமராவைப் பயன்படுத்துகிறது. அதன் புகைப்படங்களைக் காட்டும் நிரல்களை மூடு
import-tether-error-disconnected = கேமராவுடனான இணைப்பு துண்டிக்கப்பட்டது
import-tether-error-busy = கேமரா வேறொரு பணியில் உள்ளது
import-tether-error-not-supported = கேமரா இதை ஆதரிக்கவில்லை
import-tether-check-again = மீண்டும் சரிபார்
import-tether-watch-works = “ஒரு கோப்புறையைக் கவனி…” இது இல்லாமல் வேலை செய்யும்.
import-tether-description = ஒரு அமர்வின் புகைப்படங்கள் அவற்றின் சொந்த கோப்புறையில் சேமிக்கப்பட்டு, இறக்குமதி செய்யப்படுகின்றன.
import-tether-session-label = அமர்வு
import-tether-session-name-hint = அமர்வின் பெயர்
import-tether-save-folder-in = அதன் கோப்புறையை இதில் சேமி
import-tether-session-exists = இந்த அமர்வு ஏற்கனவே உள்ளது, மேலும் தொடரப்படுகிறது.
import-tether-session-title = டெதரிங் அமர்வு
import-tether-start-session = அமர்வைத் தொடங்கு
import-tether-next-photos-title = அடுத்த புகைப்படங்கள்
import-tether-next-photos-description = இறக்குமதி செய்யப்படும்போது இந்த அமர்வின் அடுத்த புகைப்படங்களுக்கு என்ன கிடைக்கும்.
import-tether-use-for-next = அடுத்த புகைப்படங்களுக்குப் பயன்படுத்து
import-tether-setting-name = { $kind ->
    [shutter-speed] ஷட்டர் வேகம்
    [aperture] அபர்ச்சர்
    [iso] ISO
    [exposure-compensation] வெளிப்பாடு ஈடுசெய்தல்
    [white-balance] வெள்ளை சமநிலை
    [focus-mode] குவிய முறை
   *[storage] புகைப்படங்களை இதில் சேமி
}
import-tether-setting-short-name = { $kind ->
    [iso] ISO
    [exposure-compensation] ±
    [white-balance] WB
    [focus-mode] குவியம்
   *[storage] இதில் சேமி
}
import-tether-setting-fixed-hint = { $name }, கேமராவால் தேர்ந்தெடுக்கப்பட்டது
import-tether-storage-choice = { $storage ->
    [internal-ram] இந்த கணினி மட்டும்
   *[memory-card] நினைவக அட்டையும்
}
import-tether-capturing = பிடிக்கிறது…
import-tether-capture = பிடி
import-tether-take-photo = ஒரு புகைப்படம் எடு
import-tether-firmware = ஃபர்ம்வேர் { $version }
import-tether-firmware-unknown = ஃபர்ம்வேர் தெரியவில்லை
import-tether-live-view = நேரடி காட்சி
import-tether-connecting = இணைக்கிறது…
import-tether-disconnect = துண்டி
import-tether-session-ellipsis = டெதரிங் அமர்வு…
import-tether-button-hint = USB மூலம் இணைக்கப்பட்ட கேமராவைக் கட்டுப்படுத்தி, அதன் புகைப்படங்களை உடனே இறக்குமதி செய்
import-tether-session-started = “{ $name }” தொடங்கப்பட்டது
import-tether-camera-lost = { $model }: { $technical-details }
import-tether-saving = கடைசி புகைப்படங்களைச் சேமிக்கிறது…
import-tether-connect-hint = USB கேபிளுடன் ஒரு கேமராவை இணைத்து, அதை இயக்கு.
import-tether-connect-camera = { $model } ஐ இணை
import-tether-next-photos-hint = அடுத்த புகைப்படங்களுக்கு கிடைக்கும் திருத்தங்கள் மற்றும் திறவுச்சொற்களைத் தேர்ந்தெடு
import-tether-next-photos-ellipsis = அடுத்த புகைப்படங்கள்…
import-tether-end-session = அமர்வை முடி
import-tether-live-view-of = { $model } இன் நேரடி காட்சி
import-tether-close-live-view = நேரடி காட்சியை மூடு

# Stacks in the import view: new photos that look similar are shown as one photo
# until the user opens them. "Decided" groups have a choice for each photo.
import-stacks-toggle = ஒத்த புகைப்படங்களை அடுக்கு
import-stacks-toggle-hint = ஒத்ததாகத் தோற்றமளிக்கும் புதிய புகைப்படங்களை ஒன்றாகக் காட்டு. நீங்கள் வேறுவிதமாக தீர்மானிக்காவிட்டால் அவை அனைத்தும் இறக்குமதி செய்யப்படும்
import-groups-decided = { $groups ->
    [one] { $groups } குழு, { $decided } தீர்மானிக்கப்பட்டன
   *[other] { $groups } குழுக்கள், { $decided } தீர்மானிக்கப்பட்டன
}
import-groups-review = குழுக்களை மதிப்பாய்வு செய்…
import-groups-review-hint = ஒத்த புதிய புகைப்படங்களை பக்கவாட்டில் ஒப்பிட்டு, எவற்றை இறக்குமதி செய்வது என்று தேர்ந்தெடு
# Short labels on a small photo.
import-stack-identical = ஒன்றான கோப்புகள்
import-stack-burst = தொடர் · { $seconds } s
import-stack-same-time = அதே நேரம்
import-stack-similar = ஒத்தது
# The same for the title of an open stack.
import-stack-title-identical = { $count ->
    [one] { $count } ஒன்றான கோப்பு
   *[other] { $count } ஒன்றான கோப்புகள்
}
import-stack-title-burst = { $count ->
    [one] தொடர் · { $seconds } s இல் { $count } புகைப்படம்
   *[other] தொடர் · { $seconds } s இல் { $count } புகைப்படங்கள்
}
import-stack-title-same-time = { $count ->
    [one] { $count } அதே நேரத்துடன் ஒத்த புகைப்படம்
   *[other] { $count } அதே நேரத்துடன் ஒத்த புகைப்படங்கள்
}
import-stack-title-similar = { $count ->
    [one] { $count } ஒத்த புகைப்படம்
   *[other] { $count } ஒத்த புகைப்படங்கள்
}
# How many photos of a stack are imported.
import-stack-imported = { $imported } / { $count }
import-stack-library = நூலகத்தில் { $count } ஒத்தவை
import-stack-open-hint = அனைத்தையும் காட்ட சொடுக்கவும்
import-stack-close-hint = மீண்டும் மறைக்க சொடுக்கவும்
import-stack-compare = ஒப்பிடு…
import-stack-compare-hint = இந்த புகைப்படங்களை பக்கவாட்டில் ஒப்பிடு (இடைவெளி பட்டை)
import-stack-keep-all = அனைத்தையும் வை
import-stack-keep-all-hint = அனைத்தையும் இறக்குமதி செய், ஒன்றான கோப்புகளும் உட்பட, மேலும் அவற்றை மீண்டும் ஒன்றாகக் கண்டுபிடிக்காதே
import-stack-collapse = சுருக்கு
import-stack-collapse-hint = அவற்றை மீண்டும் ஒரு அடுக்காகக் காட்டு (Esc)

# Comparing the photos of a group with the best one so far. The best photo is on
# the left, and the photo to decide about is on the right.
import-group-best = இதுவரை சிறந்தது
import-group-number = குழு { $number } / { $total }
import-group-counts = { $kept } வைக்கப்பட்டன · { $skipped } தவிர்க்கப்பட்டன · { $undecided } தீர்மானிக்கப்படாதவை
import-group-previous-hint = முந்தைய குழு (மேல் அம்பு விசை)
import-group-next-hint = அடுத்த குழு (கீழ் அம்பு விசை)
import-group-skip = தவிர்
import-group-skip-text = வலதுபுற புகைப்படத்தை இறக்குமதி செய்யாதே
import-group-skip-hint = கோப்பு அதன் இடத்திலேயே இருக்கும்
import-group-keep = வை
import-group-keep-text = இரண்டையும் இறக்குமதி செய், மேலும் அவற்றை மீண்டும் ஒன்றாகக் கண்டுபிடிக்காதே
import-group-keep-hint = தீர்மானம் இல்லாத புகைப்படங்களும் இறக்குமதி செய்யப்படும், ஆனால் நூலகம் அவற்றை மீண்டும் கண்டுபிடிக்கும்
import-group-better = சிறந்தது
import-group-better-text = மற்றவற்றை வலதுபுற புகைப்படத்துடன் ஒப்பிடு
import-group-better-hint = இது இதுவரை சிறந்த புகைப்படமாக மாறும். முந்தையதை பற்றி நீங்கள் பிறகு தீர்மானிப்பீர்கள்
import-group-undecided = தீர்மானிக்கப்படாதது
import-group-skip-rest = மீதமுள்ளவற்றைத் தவிர்
import-group-skip-rest-hint = இந்த குழுவின் சிறந்த புகைப்படத்தையும் நீங்கள் வைத்தவற்றையும் மட்டும் இறக்குமதி செய்
import-group-keep-rest = மீதமுள்ளவற்றை வை
import-group-keep-rest-hint = நீங்கள் தீர்மானிக்காத இந்த குழுவின் அனைத்து புகைப்படங்களையும் வை
import-group-undo = செயல்தவிர்
import-group-undo-hint = கடைசி தீர்மானத்தைத் திரும்ப எடு (Ctrl+Z, அல்லது Mac-இல் Cmd+Z)
# A button with the key that does the same, like "Skip (X)".
import-group-with-key = { $action } ({ $key })
# The title of a photo that is clearly sharper than others of its group.
import-group-sharpest = { $title } · கூர்மையானது
import-sharpest-hint = இந்த குழுவின் மற்ற புகைப்படங்களை விட தெளிவாக கூர்மையானது. முகங்களை நீங்களே சரிபார்க்கவும், ஏனென்றால் கூர்மையான பின்னணியும் கணக்கிடப்படும்
import-group-identical-hint = நீங்கள் மேலும் வைத்தால் தவிர, இந்த கோப்புகளில் ஒன்று மட்டுமே இறக்குமதி செய்யப்படும்
import-groups-all-decided = அனைத்து குழுக்களைப் பற்றியும் நீங்கள் தீர்மானித்தீர்கள்
# Develop shell: the tool tabs beside the photo. Widget and scroll identities
# use the stable DevelopTab key, never these labels.
develop-tab-looks = லுக்குகள்
develop-tab-light = ஒளி
develop-tab-color = வண்ணம்
develop-tab-detail = விவரம்
develop-tab-mask = முகமூடி
develop-tab-lens = லென்ஸ்
develop-tab-crop = வெட்டு
develop-tab-history = வரலாறு
develop-tab-looks-help = கேமரா சுயவிவரம், லுக்குகள் மற்றும் முன்னமைவுகள்
develop-tab-light-help = வெளிப்பாடு, முரண் மற்றும் வளைவுகள்
develop-tab-color-help = வெள்ளை சமநிலை, செறிவு, கருப்பு மற்றும் வெள்ளை, தனி வண்ணங்கள் மற்றும் வண்ண தரப்படுத்தல்
develop-tab-detail-help = கூர்மையாக்கல், இரைச்சல் குறைப்பு, மென்மையான தோல், விக்நெட் மற்றும் தானியம்
develop-tab-mask-help = ஒளிபுகாமை, கலவை முறை மற்றும் தேர்ந்தெடுக்கப்பட்ட அடுக்கின் பகுதி
develop-tab-lens-help = சிதைவு, வண்ண விளிம்புகள் மற்றும் இருண்ட மூலைகளை திருத்து
develop-tab-crop-help = புகைப்படத்தை வெட்டு, நேராக்கு, தோற்றத்தை திருத்து, திருப்பு அல்லது புரட்டு
develop-tab-history-photo-help = ஸ்னாப்ஷாட்கள், திருத்து படிகள் மற்றும் புகைப்படத் தகவல்

# Develop photo info, in the History tab. The values are raw data: filenames, camera and lens
# metadata, coordinates, and dimensions stay verbatim.
develop-info-title = தகவல்
develop-info-file = கோப்பு
develop-info-format = வடிவம்
develop-info-size = அளவு
develop-info-cropped = வெட்டப்பட்டது
develop-info-hdr = HDR
# { $stops } is the raw number of stops, formatted by the app.
develop-info-hdr-value = வெள்ளைக்கு மேல் { $stops } ஸ்டாப்கள் வரை ஒளிர்வுகள்
develop-info-taken = எடுக்கப்பட்டது
develop-info-camera = கேமரா
develop-info-lens = லென்ஸ்
develop-info-focal-length = குவிய நீளம்
develop-info-aperture = அபர்ச்சர்
develop-info-iso = ISO
develop-info-shutter = ஷட்டர்
develop-info-location = இருப்பிடம்
develop-info-focus-area = குவிய பகுதி
develop-info-focus-distance = குவிய தூரம்

# Develop history panel chrome.
develop-history-snapshot-name-hint = ஸ்னாப்ஷாட் பெயர்
develop-history-new-snapshot = புதிய ஸ்னாப்ஷாட்
develop-history-rename-snapshot = ஸ்னாப்ஷாட்டை மறுபெயரிடு
develop-history-snapshots-section = ஸ்னாப்ஷாட்கள்
develop-history-steps-section = படிகள்

# Develop history step descriptors. Services deliver presentation-neutral
# descriptors, and these complete messages format them. Snapshot names, author
# names, look names, and layer names are raw values and stay verbatim in their
# arguments. Summaries take each part as a complete message in a named
# argument, so translations can reorder them.
develop-history-unedited = திருத்தப்படாதது
develop-history-first-edits = முதல் திருத்தங்கள்
develop-history-back = முந்தைய படிக்கு திரும்பு
develop-history-one-part = { $part }
develop-history-two-parts = { $first }, { $second }
develop-history-count = { $count ->
    [one] { $count } மாற்றம்
   *[other] { $count } மாற்றங்கள்
}
develop-history-author = { $author }: { $step }
develop-history-part-camera-profile = கேமரா சுயவிவரம்
develop-history-part-ai-noise-removal = AI இரைச்சல் நீக்கம்
develop-history-part-repair = பழுதுநீக்கம்
develop-history-part-lens-correction = லென்ஸ் திருத்தம்
develop-history-part-crop = வெட்டு
# { $kind } is a stable select key of the adjustment group, not display text.
# Shared with the adjustments panels through the same stable mapping.
develop-adjustment-name = { $kind ->
    [noise-reduction] இரைச்சல் குறைப்பு
    [skin] தோல்
    [white-balance] வெள்ளை சமநிலை
    [light] ஒளி
    [curves] வளைவுகள்
    [mixer] வண்ண கலவை
    [black-white] கருப்பு & வெள்ளை
    [color] வண்ணம்
    [grading] வண்ண தரப்படுத்தல்
    [sharpening] கூர்மையாக்கல்
    [vignette] விக்நெட்
   *[grain] தானியம்
}
# { $slider } is a stable select key of the light slider, not display text.
develop-light-slider-name = { $slider ->
    [exposure] வெளிப்பாடு
    [brightness] பிரகாசம்
    [contrast] முரண்
    [highlights] ஒளிர்வுகள்
    [shadows] நிழல்கள்
    [whites] வெள்ளைகள்
   *[blacks] கருப்புகள்
}
# { $name } is the raw look name.
develop-history-part-look = லுக் “{ $name }”
develop-history-part-no-look = லுக் இல்லை
# { $name } is the raw layer name.
develop-history-part-layer-added-one = “{ $name }” ஐ சேர்
develop-history-part-layer-added-count = { $count ->
    [one] { $count } அடுக்கை சேர்
   *[other] { $count } அடுக்குகளை சேர்
}
develop-history-part-layer-removed-one = “{ $name }” ஐ நீக்கு
develop-history-part-layer-removed-count = { $count ->
    [one] { $count } அடுக்கை நீக்கு
   *[other] { $count } அடுக்குகளை நீக்கு
}
develop-history-part-layers-changed = அடுக்குகள்
develop-history-part-layer-one = அடுக்கு “{ $name }”
develop-history-part-layer-order = அடுக்குகளின் வரிசை

# Develop editor shell: dock titles, the variant selector, and statuses.
# Variant numbers, missing add-on names, and diagnostics are raw values and
# stay verbatim in their arguments. Mixer colors use stable select keys.
develop-dock-layers = அடுக்குகள்
develop-variant-original = அசல்
develop-variant-copy = நகல் { $number }
develop-variant-new-copy = புதிய மெய்நிகர் நகல்
develop-variant-new-copy-hint = அதே புகைப்படத்தை வேறு வகையில் திருத்து. கோப்பு நகலெடுக்கப்படாது
develop-status-variant-created = மெய்நிகர் நகல் { $number } உருவாக்கப்பட்டது
develop-error-variant-create = மெய்நிகர் நகலை உருவாக்க முடியவில்லை: { $technical-details }
# { $kind } is a stable select key, not display text; { $number } is the raw
# variant number, supplied for both branches. The status keeps only these
# stable values, so it rerenders after a language change.
develop-status-variant-shown = { $kind ->
    [original] காட்டப்படுகிறது: அசல்
   *[copy] காட்டப்படுகிறது: நகல் { $number }
}
develop-error-variant-open = நகலைத் திறக்க முடியவில்லை: { $technical-details }
develop-error-histogram = ஹிஸ்டோகிராமைக் கணக்கிட முடியவில்லை: { $technical-details }
develop-no-photo-open = எந்த புகைப்படமும் திறக்கப்படவில்லை
develop-background-title = பின்னணி
develop-background-hint = முழு புகைப்படத்தையும் மாற்றுகிறது. அதன் ஒரு பகுதியை மாற்ற ஒரு அடுக்கைச் சேர்.
develop-dust-repair-count = { $count ->
    [one] { $count } பழுதுநீக்கம்
   *[other] { $count } பழுதுநீக்கங்கள்
}
develop-error-preview-update = முன்னோட்டத்தைப் புதுப்பிக்க முடியவில்லை: { $technical-details }
develop-error-preview-before-update = முன் முன்னோட்டத்தைப் புதுப்பிக்க முடியவில்லை: { $technical-details }
develop-error-mask-edit = முகமூடியைத் திருத்த முடியவில்லை: { $technical-details }
develop-status-no-mixer-color = மாற்ற வண்ணம் எதுவும் இல்லை. குறைவான சாம்பல் உள்ள ஒன்றில் சொடுக்கவும்
develop-error-mixer-color-pick = கலவை வண்ணத்தைத் தேர்ந்தெடுக்க முடியவில்லை: { $technical-details }
# { $color } is a stable select key of the mixer color, not display text, so
# the whole status is localized.
develop-status-mixer-color-chosen = { $color ->
    [red] வண்ண கலவையில் சிவப்பு தேர்ந்தெடுக்கப்பட்டது
    [orange] வண்ண கலவையில் ஆரஞ்சு தேர்ந்தெடுக்கப்பட்டது
    [yellow] வண்ண கலவையில் மஞ்சள் தேர்ந்தெடுக்கப்பட்டது
    [green] வண்ண கலவையில் பச்சை தேர்ந்தெடுக்கப்பட்டது
    [aqua] வண்ண கலவையில் அக்வா தேர்ந்தெடுக்கப்பட்டது
    [blue] வண்ண கலவையில் நீலம் தேர்ந்தெடுக்கப்பட்டது
    [purple] வண்ண கலவையில் ஊதா தேர்ந்தெடுக்கப்பட்டது
   *[magenta] வண்ண கலவையில் மெஜந்தா தேர்ந்தெடுக்கப்பட்டது
}
# { $names } are the raw missing add-on names, joined only at render.
develop-missing-add-ons-warning = திருத்தப்பட்ட இடங்களில் இந்த புகைப்படம் வேறுபட்டுத் தோற்றமளிக்கிறது. இந்த கணினியில் இல்லை: { $names }

# Adjustments panel. Section titles reuse develop-adjustment-name and the seven
# light sliders reuse develop-light-slider-name. Kelvin values, pixel and degree
# units, and the numeric curve readout are raw values and stay verbatim.
develop-wb-pick-gray = சாம்பலைத் தேர்ந்தெடு
develop-wb-pick-gray-hint = புகைப்படத்தில் சாம்பலாக இருக்க வேண்டிய ஒன்றில் சொடுக்கவும்
develop-wb-kelvin = கெல்வின்
develop-wb-presets = முன்னமைவுகள்:
# { $preset } is a stable select key of a white-balance preset, not display
# text. { $name } is the raw preset name, shown verbatim by the `other` branch
# so an unknown future preset is never mislabeled as a known one.
develop-wb-preset-name = { $preset ->
    [daylight] பகல் ஒளி
    [cloudy] மேகமூட்டம்
    [shade] நிழல்
    [tungsten] டங்ஸ்டன்
    [fluorescent] ஃப்ளோரசன்ட்
    [flash] ஃப்ளாஷ்
   *[other] { $name }
}
develop-wb-temperature = வெப்பநிலை
develop-wb-tint = சாயல்
# { $channel } is a stable select key of a curve channel. RGB is a technical
# token and stays unchanged in every catalog.
develop-channel-name = { $channel ->
    [rgb] RGB
    [red] சிவப்பு
    [green] பச்சை
   *[blue] நீலம்
}
# { $name } is a complete channel-name message.
develop-channel-edited = { $name } •
develop-curve-remove-point = புள்ளியை அகற்று
develop-curve-remove-point-hint = ஒரு புள்ளியைச் சேர்க்க அல்லது தேர்ந்தெடுக்க வளைவில் சொடுக்கவும்
develop-mixer-not-used-bw = கருப்பு மற்றும் வெள்ளையில் பயன்படுத்தப்படாது
develop-sharpening-amount = அளவு
develop-sharpening-radius = ஆரம்
develop-sharpening-threshold = வரம்பு
develop-sharpening-hint = ஆரம்: விவரங்களின் அளவு. வரம்பு: இரைச்சல் மற்றும் மென்மையான பகுதிகளை விட்டுவிடுகிறது.
develop-noise-luminance = ஒளிர்வு
develop-noise-keep-detail = விவரத்தை வை
develop-noise-color = வண்ணம்
develop-skin-smoothness = மென்மை
develop-skin-even-color = சீரான வண்ணம்
develop-skin-keep-pores = துளைகளை வை
develop-skin-size = அளவு
develop-skin-hint = தோலைத் தேர்ந்தெடுக்கும் அடுக்குக்கு. சீரான வண்ணம்: சிவப்பு பகுதிகளை பலவீனப்படுத்துகிறது. அளவு: புகைப்படத்தில் மிகப்பெரிய சீரற்ற தன்மையின், ஒரு பரு அகலம் போல.
develop-vignette-amount = அளவு
develop-vignette-midpoint = நடு புள்ளி
develop-vignette-roundness = வட்டத்தன்மை
develop-vignette-feather = ஓர மென்மை
develop-vignette-hint = நடு புள்ளி: மையத்திலிருந்து தூரம். வட்டத்தன்மை: இடது ஒரு செவ்வகம், வலது ஒரு வட்டம். ஓர மென்மை: விளிம்பு எவ்வளவு மென்மையாக உள்ளது.
develop-grain-amount = அளவு
develop-grain-size = அளவு
develop-grain-roughness = சொரசொரப்பு
develop-grain-hint = அதை மதிப்பிட 100% க்கு பெரிதாக்கு. சிறிய படங்கள் அதைக் குறைவாகக் காட்டும்.
develop-color-vibrance = துடிப்பு
develop-color-saturation = செறிவு
develop-slider-reset-hint = மறுஅமைக்க இருமுறை சொடுக்கவும்

# Color tools: the color mixer, color grading, and black and white.
# { $color } is a stable select key of a mixer color, not display text.
develop-mixer-color-name = { $color ->
    [red] சிவப்பு
    [orange] ஆரஞ்சு
    [yellow] மஞ்சள்
    [green] பச்சை
    [aqua] அக்வா
    [blue] நீலம்
    [purple] ஊதா
   *[magenta] மெஜந்தா
}
develop-pick-from-photo = புகைப்படத்திலிருந்து தேர்ந்தெடு
develop-mixer-pick-hint = இங்கே தேர்ந்தெடுக்க புகைப்படத்தில் ஒரு வண்ணத்தில் சொடுக்கவும்
develop-mixer-hue = நிறச்சாயல்
# { $before } and { $after } are stable select keys of the neighboring mixer
# colors. English lowercases the color names here, unlike the standalone labels.
develop-mixer-hue-hint = இடது: மேலும் { $before ->
    [red] சிவப்பு
    [orange] ஆரஞ்சு
    [yellow] மஞ்சள்
    [green] பச்சை
    [aqua] அக்வா
    [blue] நீலம்
    [purple] ஊதா
   *[magenta] மெஜந்தா
}. வலது: மேலும் { $after ->
    [red] சிவப்பு
    [orange] ஆரஞ்சு
    [yellow] மஞ்சள்
    [green] பச்சை
    [aqua] அக்வா
    [blue] நீலம்
    [purple] ஊதா
   *[magenta] மெஜந்தா
}.
develop-mixer-saturation = செறிவு
develop-mixer-luminance = ஒளிர்வு
# { $tone } is a stable select key of a grading tone, not display text.
develop-tone-name = { $tone ->
    [shadows] நிழல்கள்
    [midtones] நடு டோன்கள்
   *[highlights] ஒளிர்வுகள்
}
develop-grading-wheel-hint = ஒரு வண்ணத்தைச் சேர்க்க சக்கரத்தில் இழுக்கவும். இருமுறை சொடுக்குவது அதை நீக்கும்
develop-grading-hue = நிறச்சாயல்
develop-grading-saturation = செறிவு
develop-grading-luminance = ஒளிர்வு
develop-grading-blending = கலத்தல்
develop-grading-balance = சமநிலை
develop-grading-hint = கலத்தல்: டோன்கள் எவ்வளவு மேலொட்டுகின்றன. சமநிலை: இடது அதிக டோன்களை நிழல்களாகக் கணக்கிடுகிறது, வலது ஒளிர்வுகளாக.
develop-bw-remove-color = வண்ணத்தை அகற்று
develop-bw-remove-color-hint = வண்ண தரப்படுத்தல் இன்னும் வேலை செய்யும், எடுத்துக்காட்டாக செபியாவுக்கு
develop-bw-filter = வடிப்பான்
# { $filter } is a stable select key of a black-and-white filter, not display
# text. { $name } is the raw filter name, shown verbatim by the `other` branch
# so an unknown value is never mislabeled as a known filter.
develop-bw-filter-name = { $filter ->
    [none] எதுவுமில்லை
    [yellow] மஞ்சள்
    [orange] ஆரஞ்சு
    [red] சிவப்பு
    [green] பச்சை
    [blue] நீலம்
   *[other] { $name }
}
develop-bw-filter-custom = தனிப்பயன்
develop-bw-filter-hint = லென்ஸுக்கு முன் ஒரு வண்ண வடிப்பான் போல

# Hue-range wheel for masks. The degree unit and the color readout are raw.
develop-hue-pick-hint = வரம்பை அங்கே நகர்த்த புகைப்படத்தில் ஒரு வண்ணத்தில் சொடுக்கவும்
develop-hue-wheel-hint = வரம்பை வேறு வண்ணங்களுக்கு இழுக்கவும், அதை அகலமாக்க அதன் பக்கங்களை, வண்ணங்கள் எவ்வளவு செறிவானவை என்று தேர்ந்தெடுக்க அதன் வளைவுகளை.{ "\u000A" }சாம்பல் நடுவில் உள்ளது. வரம்பை அங்கே நகர்த்த வெளியே சொடுக்கவும்
develop-hue-hue = நிறச்சாயல்
develop-hue-width = அகலம்
develop-hue-least-saturated = மிகக் குறைவான செறிவு
develop-hue-most-saturated = மிகுந்த செறிவு
develop-hue-smoothness = மென்மை
develop-error-hue-pick = வண்ணத்தைத் தேர்ந்தெடுக்க முடியவில்லை: { $technical-details }
develop-status-hue-gray = இது சாம்பல். ஒரு வண்ணம் உள்ள ஒன்றில் சொடுக்கவும்

# Grey picker for the white balance. The RGB percent readout is a raw technical
# value and stays verbatim.
develop-error-grey-pick = வெள்ளை சமநிலையைத் தேர்ந்தெடுக்க முடியவில்லை: { $technical-details }
develop-status-grey-too-dark = அங்கே ஒரு வண்ணத்தைப் பார்க்க மிகவும் இருட்டாக உள்ளது. பிரகாசமான சாம்பலில் சொடுக்கவும்
develop-status-grey-too-bright = அங்கே மிகவும் பிரகாசமாக உள்ளது, எனவே அதன் வண்ணம் இழக்கப்படுகிறது. இருண்ட சாம்பலில் சொடுக்கவும்
develop-status-grey-out-of-range = இந்த வண்ணம் சாம்பலாக மாற மிகவும் வலிமையானது. வெள்ளை சமநிலை அதன் வரம்பில் உள்ளது
develop-status-grey-set = வெள்ளை சமநிலை அமைக்கப்பட்டது
develop-grey-hint-too-dark = மிகவும் இருட்டு
develop-grey-hint-too-bright = மிகவும் பிரகாசம்
develop-grey-hint-gray = ஏற்கனவே சாம்பல்
develop-grey-hint-colorful = மிகவும் வண்ணமயம்
develop-grey-hint-click = சாம்பலாக்க சொடுக்கவும்

# Histogram. The style choices reuse histogram-brightness and the raw RGB token.
develop-histogram-hint = வண்ணங்கள் மற்றும் பிரகாசத்திற்கு இடையில் மாற சொடுக்கவும்
# { $stops } is the raw number of stops above white.
develop-histogram-hint-hdr = வண்ணங்கள் மற்றும் பிரகாசத்திற்கு இடையில் மாற சொடுக்கவும்{ "\u000A" }பிரகாசக் கோட்டின் வலது: வெள்ளையை விட பிரகாசமான ஒளிர்வுகள், வரை { $stops ->
    [one] { $stops } ஸ்டாப்
   *[other] { $stops } ஸ்டாப்கள்
}
# { $kind } is a stable select key (shadows/highlights); { $percent } is the raw
# formatted percentage or dash.
develop-histogram-clipping = { $kind ->
    [shadows] நிழல்கள்
   *[highlights] ஒளிர்வுகள்
} { $percent }
develop-histogram-clipping-shadows-hint = நிழல்கள்: குறைந்தது ஒரு வண்ண சேனலில் விவரத்தை இழந்த புகைப்படத்தின் பகுதி
develop-histogram-clipping-highlights-hint = ஒளிர்வுகள்: குறைந்தது ஒரு வண்ண சேனலில் விவரத்தை இழந்த புகைப்படத்தின் பகுதி
develop-histogram-clipping-highlights-hdr-hint = ஒளிர்வுகள்: இந்த திரை காட்ட முடியாததை விட பிரகாசமான புகைப்படத்தின் பகுதி

# AI noise removal. The raw fallback problem text goes only through
# technical-details in the localized wrapper.
develop-denoise-toggle = AI இரைச்சல் நீக்கம்
develop-denoise-toggle-hint = குறைந்த ஒளியுடன் எடுக்கப்பட்ட புகைப்படங்களுக்கு. இந்த கணினியில் உள்ள ஒரு நரம்பியல் வலைப்பின்னல் இரைச்சலை நீக்கி விவரங்களை வைத்திருக்கிறது. புகைப்படம் எங்கேயும் அனுப்பப்படாது
develop-denoise-amount = அளவு
# { $percent } is the raw formatted progress percentage.
develop-denoise-progress = இரைச்சலை நீக்குகிறது… { $percent }%
develop-error-denoise = இரைச்சலை நீக்க முடியவில்லை: { $technical-details }
develop-status-denoise-fallback = வரைகலை அட்டை இல்லாமல் இரைச்சல் நீக்கப்பட்டது, இது மெதுவானது ({ $technical-details })

# Dodge and burn choices. The stored layer names are raw persisted values and
# are never localized; only the choice labels are.
develop-dodge-burn-title = ஒளிர்வூட்டல் மற்றும் கருமையாக்கல்
# { $change } is a stable select key (dodge/burn), not display text.
develop-dodge-burn-change = { $change ->
    [dodge] ஒளிர்வூட்டு
   *[burn] கருமையாக்கு
}
develop-dodge-burn-dodge-hint = புகைப்படத்தின் பகுதிகளை இலேசாக்கு
develop-dodge-burn-burn-hint = புகைப்படத்தின் பகுதிகளை இருண்டதாக்கு
develop-dodge-burn-change-label = மாற்றம்
# { $tones } is a stable select key of the reacting brightness range.
develop-dodge-burn-tones = { $tones ->
    [all] அனைத்து டோன்கள்
    [shadows] நிழல்கள்
    [midtones] நடு டோன்கள்
   *[highlights] ஒளிர்வுகள்
}
develop-dodge-burn-tones-hint = திருத்தப்படாத புகைப்படத்தில் அவற்றின் பிரகாசத்தால் எந்த பகுதிகள் வினைபுரிகின்றன
develop-dodge-burn-hint = அதை வலிமையாக்க ஒரு இடத்தின் மீது மீண்டும் வரையவும். Alt அதிலிருந்து சிலவற்றை நீக்குகிறது.

# Color chart camera profiles. The editable default profile name and the made
# profile's name are raw persisted values and stay verbatim. Unknown chart
# diagnostics appear only as technical details.
develop-chart-new-profile = வண்ண அட்டையிலிருந்து புதிய சுயவிவரம்…
develop-chart-new-profile-hint = Calibrite ColorChecker Passport Photo 2 போன்ற 24 திட்டுகள் உள்ள வண்ண அட்டையின் புகைப்படத்திலிருந்து உங்கள் கேமராவுக்கான ஒரு சுயவிவரத்தை உருவாக்கு
develop-chart-not-found = வண்ண அட்டை எதுவும் கண்டறியப்படவில்லை. மூளைகளை அதன் திட்டுகளுக்கு நகர்த்து
develop-error-chart-search = வண்ண அட்டையைத் தேட முடியவில்லை: { $technical-details }
develop-chart-title = வண்ண அட்டையிலிருந்து சுயவிவரம்
develop-chart-searching = அட்டையைத் தேடுகிறது…
# { $before } and { $after } are the raw formatted average color differences.
develop-chart-difference = இந்த புகைப்படத்தில் சராசரி வண்ண வேறுபாடு: சுயவிவரம் இல்லாமல் { $before } மற்றும் உடன் { $after }
develop-chart-difference-hint = வெள்ளை சமநிலை திருத்தத்துடன் (CIEDE2000) 24 திட்டுகளில் அளவிடப்பட்டது. சுமார் 1 அரிதாகவே தெரியும்
# { $best } is the raw formatted achievable difference.
develop-chart-cast-warning = ⚠ கேமராவின் வெள்ளை சமநிலை இந்த ஒளிக்குப் பொருந்தவில்லை. கேமராவில் அதை அமைத்து புகைப்படங்களை மீண்டும் எடுத்தால், வேறுபாடு { $best } ஆக இருக்கலாம்
# { $kind } is a stable select key of the chart problem, not display text. The
# four domain branches keep the exact warning messages; `other` is for
# unstructured errors and shows the raw diagnostic as technical details.
develop-chart-problem = { $kind ->
    [not-found] ⚠ அட்டை இந்த இடத்தில் இல்லை. மூளைகளை 24 வண்ண திட்டுகளின் மூளைகளுக்கு நகர்த்து
    [too-bright] ⚠ வெள்ளை திட்டு அளவிட மிகவும் பிரகாசமாக உள்ளது. குறைந்த வெளிப்பாட்டுடன் புகைப்படம் எடு
    [too-dark] ⚠ அட்டை மிகவும் இருட்டாக உள்ளது. அதிக வெளிப்பாட்டுடன் புகைப்படம் எடு
    [unusable] ⚠ இந்த வண்ணங்களுக்கு எந்த சுயவிவரமும் பொருந்தவில்லை. பிரதிபலிப்புகள் இல்லாமல் சீரான ஒளியில் புகைப்படம் எடு
   *[other] ⚠ { $technical-details }
}
develop-chart-move-corners = மூளைகளை 24 வண்ண திட்டுகளின் மூளைகளுக்கு நகர்த்து
develop-chart-name = பெயர்
develop-chart-set-wb = வெள்ளை சமநிலையை அமை
develop-chart-set-wb-hint = இந்த புகைப்படத்தில் சாம்பல் திட்டுகளை சாம்பலாக்குகிறது
develop-chart-set-exposure = வெளிப்பாட்டை அமை
develop-chart-set-exposure-hint = சாம்பல் திட்டுகளுக்கு அவை பிரதிபலிக்கும் ஒளியைக் கொடுக்கிறது, நடு சாம்பலுக்கு 18%
develop-chart-make-profile = சுயவிவரத்தை உருவாக்கு
develop-chart-find-again = மீண்டும் கண்டுபிடி
# { $name } is the raw made-profile name.
develop-chart-profile-made = “{ $name }” சுயவிவரம் உருவாக்கப்பட்டது. இந்த ஒளியில் உள்ள மற்ற புகைப்படங்களுக்கு அதை நகலெடுக்கலாம்
# { $kind } is a stable select key of the chart problem, not display text. The
# four domain branches keep "Failed to make the profile: <problem>" exactly;
# `other` shows the raw diagnostic as technical details. This is the status-bar
# operation error, distinct from the canvas warning develop-chart-problem.
develop-error-chart-profile = { $kind ->
    [not-found] சுயவிவரத்தை உருவாக்க முடியவில்லை: அட்டை இந்த இடத்தில் இல்லை. மூளைகளை 24 வண்ண திட்டுகளின் மூளைகளுக்கு நகர்த்து
    [too-bright] சுயவிவரத்தை உருவாக்க முடியவில்லை: வெள்ளை திட்டு அளவிட மிகவும் பிரகாசமாக உள்ளது. குறைந்த வெளிப்பாட்டுடன் புகைப்படம் எடு
    [too-dark] சுயவிவரத்தை உருவாக்க முடியவில்லை: அட்டை மிகவும் இருட்டாக உள்ளது. அதிக வெளிப்பாட்டுடன் புகைப்படம் எடு
    [unusable] சுயவிவரத்தை உருவாக்க முடியவில்லை: இந்த வண்ணங்களுக்கு எந்த சுயவிவரமும் பொருந்தவில்லை. பிரதிபலிப்புகள் இல்லாமல் சீரான ஒளியில் புகைப்படம் எடு
   *[other] சுயவிவரத்தை உருவாக்க முடியவில்லை: { $technical-details }
}
# Raw fallback when a non-chart ServiceError has no shared structured mapping.
develop-error-chart-profile-fallback = சுயவிவரத்தை உருவாக்க முடியவில்லை: { $technical-details }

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
    [standard] நிலையான
    [neutral] நடுநிலை
    [flat] தட்டையான
    [linear] நேரியல்
    [embedded] புகைப்படத்திலிருந்து
   *[file] { $name }
}
develop-profile-hint = { $profile ->
    [standard] கேமராவுக்குப் பொருந்தும் வண்ணங்கள் மற்றும் முரண்
    [neutral] குறைந்த முரண், இருண்ட மற்றும் பிரகாசமான பகுதிகளில் அதிக விவரங்களுடன்
    [flat] குறைந்த முரண், உங்கள் சொந்த திருத்தங்களுக்கான தொடக்கமாக
    [linear] அளவிடப்பட்டபடியே ஒளி, இது இருண்டதாகத் தோற்றமளிக்கிறது
    [embedded] கேமரா அல்லது வேறு பயன்பாடு சேமித்த சுயவிவரம்
   *[file] இறக்குமதி செய்யப்பட்ட சுயவிவரம்
}
# { $camera-kind } is "known" with the raw camera name in { $camera }, or "any".
develop-profile-imported-hint = { $camera-kind ->
    [known] { $camera } க்கு இறக்குமதி செய்யப்பட்ட சுயவிவரம்
   *[any] எந்த கேமராவுக்கும் இறக்குமதி செய்யப்பட்ட சுயவிவரம்
}

# Copy, paste, reset, and profile choice in the Develop toolbar and the Library
# edits menu. RAW is a technical token.
develop-copy-edits = திருத்தங்களை நகலெடு
develop-copy-edits-hint = இந்த புகைப்படத்தின் சரிசெய்தல்கள், லுக் மற்றும் கேமரா சுயவிவரத்தை நகலெடு. அதன் அடுக்குகள், வெட்டு, லென்ஸ் திருத்தம் மற்றும் பழுதுநீக்கங்கள் அல்ல
develop-paste-edits = திருத்தங்களை ஒட்டு
develop-paste-edits-hint = நகலெடுக்கப்பட்ட சரிசெய்தல்களை இந்த புகைப்படத்திற்குப் பயன்படுத்து
develop-paste-edits-disabled-hint = முதலில் வேறு புகைப்படத்தின் திருத்தங்களை நகலெடு
develop-paste-edits-hint-selection = நகலெடுக்கப்பட்ட திருத்தங்களை அனைத்து தேர்ந்தெடுக்கப்பட்ட புகைப்படங்களுக்கும் பயன்படுத்து
develop-paste-edits-disabled-hint-selection = முதலில் ஒரு புகைப்படத்தின் திருத்தங்களை நகலெடு
develop-paste-repairs = பழுதுநீக்கங்களை ஒட்டு
develop-use-preset-menu = முன்னமைவைப் பயன்படுத்து
develop-reset-edits = திருத்தங்களை மறுஅமை…
develop-camera-profile-menu = கேமரா சுயவிவரம்
develop-camera-profile-disabled-hint = RAW புகைப்படங்களுக்கு மட்டுமே கேமரா சுயவிவரம் உள்ளது
# { $count } is the numeric number of copied settings.
develop-status-copied-settings = நகலெடுக்கப்பட்டது { $count ->
    [one] { $count } அமைப்பு
   *[other] { $count } அமைப்புகள்
}
develop-status-nothing-to-copy = இந்த புகைப்படத்திற்கு நகலெடுக்க சரிசெய்தல்கள் இல்லை
develop-error-copy-edits = சரிசெய்தல்களை நகலெடுக்க முடியவில்லை: { $technical-details }
develop-status-nothing-to-paste = ஒட்ட எதுவும் இல்லை. முதலில் ஒரு புகைப்படத்தின் திருத்தங்களை நகலெடு
develop-error-change-edits = திருத்தங்களை மாற்ற முடியவில்லை: { $technical-details }
# { $count } is the numeric number of photos being checked.
develop-status-checking-profile = { $count ->
    [one] { $count } புகைப்படத்திற்கு
   *[other] { $count } புகைப்படங்களுக்கு
}கேமரா சுயவிவரத்தைச் சரிபார்க்கிறது…
develop-error-check-profile = கேமரா சுயவிவரத்தைச் சரிபார்க்க முடியவில்லை: { $technical-details }

# The result of a change of edits, mapped from the owned PendingOperation
# descriptor in edit_presets.rs. { $changed }, { $unfit }, and { $failed } are
# numeric arguments with their own plurals; { $unfit-kind } and { $failed-kind }
# are stable select keys ("zero"/"nonzero") that include or omit the complete
# clauses. { $settings } is the numeric number of pasted settings; { $name } is
# the raw camera-profile or preset name.
develop-status-pasted = ஒட்டப்பட்டது { $settings ->
    [one] { $settings } அமைப்பு
   *[other] { $settings } அமைப்புகள்
}{ $changed ->
    [one] { $changed } புகைப்படத்திற்கு
   *[other] { $changed } புகைப்படங்களுக்கு
}{ $unfit-kind ->
    [zero] { "" }
   *[nonzero] { ". " }{ $unfit ->
        [one] { $unfit } புகைப்படம்
       *[other] { $unfit } புகைப்படங்கள்
    }கேமரா சுயவிவரத்தைப் பயன்படுத்த முடியாது
}{ $failed-kind ->
    [zero] { "" }
   *[nonzero] { ". " }{ $failed ->
        [one] { $failed } புகைப்படம்
       *[other] { $failed } புகைப்படங்கள்
    } தோல்வியடைந்தன
}
develop-status-profile-used = கேமரா சுயவிவரம் “{ $name }” பயன்படுத்தப்பட்டது { $changed ->
    [one] { $changed } புகைப்படத்திற்கு
   *[other] { $changed } புகைப்படங்களுக்கு
}{ $unfit-kind ->
    [zero] { "" }
   *[nonzero] { ". " }{ $unfit ->
        [one] { $unfit } புகைப்படம்
       *[other] { $unfit } புகைப்படங்கள்
    }கேமரா சுயவிவரத்தைப் பயன்படுத்த முடியாது
}{ $failed-kind ->
    [zero] { "" }
   *[nonzero] { ". " }{ $failed ->
        [one] { $failed } புகைப்படம்
       *[other] { $failed } புகைப்படங்கள்
    } தோல்வியடைந்தன
}
develop-status-preset-used = “{ $name }” பயன்படுத்தப்பட்டது { $changed ->
    [one] { $changed } புகைப்படத்திற்கு
   *[other] { $changed } புகைப்படங்களுக்கு
}{ $unfit-kind ->
    [zero] { "" }
   *[nonzero] { ". " }{ $unfit ->
        [one] { $unfit } புகைப்படம்
       *[other] { $unfit } புகைப்படங்கள்
    }கேமரா சுயவிவரத்தைப் பயன்படுத்த முடியாது
}{ $failed-kind ->
    [zero] { "" }
   *[nonzero] { ". " }{ $failed ->
        [one] { $failed } புகைப்படம்
       *[other] { $failed } புகைப்படங்கள்
    } தோல்வியடைந்தன
}
develop-status-reset = மறுஅமைந்தது { $changed ->
    [one] { $changed } புகைப்படம்
   *[other] { $changed } புகைப்படங்கள்
}{ $unfit-kind ->
    [zero] { "" }
   *[nonzero] { ". " }{ $unfit ->
        [one] { $unfit } புகைப்படம்
       *[other] { $unfit } புகைப்படங்கள்
    }கேமரா சுயவிவரத்தைப் பயன்படுத்த முடியாது
}{ $failed-kind ->
    [zero] { "" }
   *[nonzero] { ". " }{ $failed ->
        [one] { $failed } புகைப்படம்
       *[other] { $failed } புகைப்படங்கள்
    } தோல்வியடைந்தன
}
# When nothing changed, the operation does not appear. { $unfit-kind } chooses
# between the two bases; the failed clause follows either.
develop-status-nothing-changed = { $unfit-kind ->
    [zero] எதுவும் மாறவில்லை. புகைப்படங்கள் ஏற்கனவே அப்படித் தோற்றமளிக்கின்றன
   *[nonzero] எதுவும் மாறவில்லை. { $unfit ->
        [one] { $unfit } புகைப்படம்
       *[other] { $unfit } புகைப்படங்கள்
    }கேமரா சுயவிவரத்தைப் பயன்படுத்த முடியாது
}{ $failed-kind ->
    [zero] { "" }
   *[nonzero] { ". " }{ $failed ->
        [one] { $failed } புகைப்படம்
       *[other] { $failed } புகைப்படங்கள்
    } தோல்வியடைந்தன
}

# The reset confirmation, with complete title, text, and accept messages.
# { $count } is the numeric number of photos to reset.
develop-reset-question = { $count ->
    [one] { $count } புகைப்படத்தின்
   *[other] { $count } புகைப்படங்களின்
} திருத்தங்களை மறுஅமைக்கவா?
develop-reset-text = சரிசெய்தல்கள், அடுக்குகள், வெட்டு மற்றும் பழுதுநீக்கங்கள் நீக்கப்படும். மேம்பாட்டில் ஒவ்வொரு புகைப்படத்தின் வரலாறு முந்தைய திருத்தங்களை வைத்திருக்கும்.
develop-reset-accept = திருத்தங்களை மறுஅமை

# The presets panel and its save and manage dialogs. DialogCancel is shared;
# the action labels are scoped to the Develop dialogs.
develop-presets-title = முன்னமைவுகள்
develop-save-as-preset = முன்னமைவாக சேமி…
develop-save-as-preset-hint = மற்ற புகைப்படங்களுக்கான சரிசெய்தல்கள் மற்றும் லுக்கை சேமி
develop-save-as-preset-disabled-hint = இந்த புகைப்படத்திற்கு சேமிக்க சரிசெய்தல்கள் இல்லை
develop-rename-or-delete = மறுபெயரிடு அல்லது நீக்கு…
develop-no-presets = சேமிக்கப்பட்ட முன்னமைவுகள் இல்லை
develop-save-preset-title = முன்னமைவாக சேமி
develop-preset-name-hint = பெயர்
develop-preset-replace-warning = இது அதே பெயர் உள்ள முன்னமைவை மாற்றுகிறது
develop-action-save = சேமி
develop-action-replace = மாற்று
develop-action-rename = மறுபெயரிடு
develop-action-delete = நீக்கு
develop-action-close = மூடு
develop-action-import = இறக்குமதி…
develop-action-export = ஏற்றுமதி…
develop-action-export-all = அனைத்தையும் ஏற்றுமதி…
# { $name } is the raw preset name.
develop-status-preset-saved = “{ $name }” முன்னமைவு சேமிக்கப்பட்டது
# { $name } is the raw new preset name.
develop-status-preset-renamed = முன்னமைவின் பெயர் “{ $name }” என மாற்றப்பட்டது
develop-status-preset-name-taken = இந்த பெயர் உள்ள முன்னமைவு ஏற்கனவே உள்ளது
develop-error-preset-rename = முன்னமைவை மறுபெயரிட முடியவில்லை: { $technical-details }
# { $name } is the raw deleted preset name.
develop-status-preset-deleted = “{ $name }” முன்னமைவு நீக்கப்பட்டது
develop-error-import-presets-save = இறக்குமதி முன்னமைவுகளைச் சேமிக்க முடியவில்லை: { $technical-details }
develop-error-presets-save = முன்னமைவுகளைச் சேமிக்க முடியவில்லை: { $technical-details }
# A standalone count label beside a preset name in the manage list, formatted
# immediately for that widget, never embedded in a status sentence.
develop-setting-count = { $count ->
    [one] { $count } அமைப்பு
   *[other] { $count } அமைப்புகள்
}

# The shared manage list of preset_dialog.rs.
develop-manage-empty = எதுவும் சேமிக்கப்படவில்லை
develop-rename-disabled-hint = இன்னும் பயன்படுத்தப்படாத ஒரு பெயரை உள்ளிடு

# Layer templates: the toolbar menu, the dialogs, the reports, and the
# mask-doubt signs. Template names and paths are raw values; raw name lists are
# joined only as raw list values when the status is rendered.
develop-add-layer-template-menu = அடுக்கு வார்ப்புருவைச் சேர்
develop-templates-menu = வார்ப்புருக்கள்
develop-templates-menu-hint = பல புகைப்படங்களில் அதே அடுக்குகளைப் பயன்படுத்து
develop-no-templates = இன்னும் வார்ப்புருக்கள் இல்லை
develop-save-as-template = வார்ப்புருவாக சேமி…
develop-save-as-template-hint = மற்ற புகைப்படங்களில் பயன்படுத்த முகமூடிகளுடன் அடுக்குகளை சேமி
develop-save-as-template-disabled-hint = இந்த புகைப்படத்திற்கு அடுக்குகள் இல்லை
develop-manage-templates = வார்ப்புருக்களை நிர்வகி…
# { $count } is the numeric number of layers the template adds.
develop-template-add-hint = சேர் { $count ->
    [one] { $count } அடுக்கு
   *[other] { $count } அடுக்குகள்
}
# A standalone count label beside a template name in the manage list, formatted
# immediately for that widget, never embedded in a status sentence.
develop-layer-count = { $count ->
    [one] { $count } அடுக்கு
   *[other] { $count } அடுக்குகள்
}
# { $doubt } is a stable select key of the mask doubt; the click instruction is
# part of the complete hint message, after the line break.
develop-mask-doubt-hint = { $doubt ->
    [painted] இந்த முகமூடி வேறு புகைப்படத்திற்காக வரையப்பட்டது. அது பொருந்துகிறதா என்று சரிபார்
    [found-subject] இது இந்த புகைப்படத்தில் மீண்டும் தேடப்பட்டது. இது சரியான பகுதியா என்று சரிபார்
   *[missing-subject] இந்த புகைப்படத்தில் பொருத்தமான எதுவும் கண்டறியப்படவில்லை, எனவே அடுக்கு மறைக்கப்பட்டுள்ளது. அதன் பகுதியைத் தேர்ந்தெடு, பிறகு அடுக்கைக் காட்டு
}.{ "\u000A" }இந்த அடையாளத்தை அகற்ற சொடுக்கவும்.
# { $added } and { $missing } are numeric; { $missing-kind } and { $check-kind }
# are stable select keys ("zero"/"nonzero") for the complete clauses.
develop-status-layers-added = சேர்க்கப்பட்டது { $added ->
    [one] { $added } அடுக்கு
   *[other] { $added } அடுக்குகள்
}{ $missing-kind ->
    [zero] { "" }
   *[nonzero] { ". " }{ $missing ->
        [one] { $missing } அடுக்கு பொருந்தும் பகுதி இல்லாமல் மறைக்கப்பட்டுள்ளது
       *[other] { $missing } அடுக்குகள் பொருந்தும் பகுதி இல்லாமல் மறைக்கப்பட்டுள்ளன
    }
}{ $check-kind ->
    [zero] { "" }
   *[nonzero] { ". " }⚠ உடன் குறிக்கப்பட்ட முகமூடிகளைச் சரிபார்
}
develop-layer-templates-title = அடுக்கு வார்ப்புருக்கள்
# { $name } is the raw template name.
develop-status-template-saved = “{ $name }” வார்ப்புரு சேமிக்கப்பட்டது
# { $name } is the raw new template name.
develop-status-template-renamed = வார்ப்புருவின் பெயர் “{ $name }” என மாற்றப்பட்டது
# { $name } is the raw deleted template name.
develop-status-template-deleted = “{ $name }” வார்ப்புரு நீக்கப்பட்டது
develop-status-no-layers-to-save = சேமிக்க அடுக்குகள் இல்லை
develop-error-template-save = வார்ப்புருவைச் சேமிக்க முடியவில்லை: { $technical-details }
develop-error-templates-save = வார்ப்புருக்களைச் சேமிக்க முடியவில்லை: { $technical-details }
develop-error-templates-import = அடுக்கு வார்ப்புருக்களை இறக்குமதி செய்ய முடியவில்லை: { $technical-details }
# { $count } is the numeric number of imported templates; { $path } is the raw
# path; { $renamed-kind } and { $mask-check-kind } are stable select keys;
# { $names } are the raw final template names, joined only at render.
develop-status-templates-imported = இறக்குமதி செய்யப்பட்டது { $count ->
    [one] { $count } வார்ப்புரு
   *[other] { $count } வார்ப்புருக்கள்
}{ $path }-இலிருந்து{ $renamed-kind ->
    [zero] { "" }
   *[nonzero] { ". " }முரண்பாடுகள் மறுபெயரிடப்பட்டன; இறுதி பெயர்கள்: { $names }
}{ $mask-check-kind ->
    [zero] { "" }
   *[nonzero] { ". " }பயன்படுத்திய பிறகு ⚠ குறிக்கப்பட்ட முகமூடிகளைச் சரிபார்
}
develop-status-template-gone = ஒரு வார்ப்புரு இனி சேமிக்கப்படவில்லை
# { $count } is the numeric number of exported templates; { $path } is raw.
develop-status-templates-exported = ஏற்றுமதி செய்யப்பட்டது { $count ->
    [one] { $count } வார்ப்புரு
   *[other] { $count } வார்ப்புருக்கள்
}{ $path }-க்கு
develop-error-templates-export = அடுக்கு வார்ப்புருக்களை ஏற்றுமதி செய்ய முடியவில்லை: { $technical-details }
# { $name } is the raw template name.
develop-status-adding-template = “{ $name }” சேர்க்கிறது…
# { $name } is the raw template name; { $count } is the numeric photo count.
develop-status-adding-template-to = “{ $name }” ஐ { $count ->
    [one] { $count } புகைப்படத்திற்கு
   *[other] { $count } புகைப்படங்களுக்கு
}சேர்க்கிறது…
develop-error-add-layers = அடுக்குகளைச் சேர்க்க முடியவில்லை: { $technical-details }
# { $changed }, { $check }, and { $failed } are numeric; { $check-kind } and
# { $failed-kind } are stable select keys ("zero"/"nonzero").
develop-status-templates-added = அடுக்குகள் சேர்க்கப்பட்டன { $changed ->
    [one] { $changed } புகைப்படத்திற்கு
   *[other] { $changed } புகைப்படங்களுக்கு
}{ $check-kind ->
    [zero] { "" }
   *[nonzero] { ". " }மேம்பாட்டில் ⚠ உடன் குறிக்கப்பட்ட { $check ->
        [one] { $check } புகைப்படத்தின்
       *[other] { $check } புகைப்படங்களின்
    }முகமூடிகளைச் சரிபார்
}{ $failed-kind ->
    [zero] { "" }
   *[nonzero] { ". " }{ $failed ->
        [one] { $failed } புகைப்படம்
       *[other] { $failed } புகைப்படங்கள்
    } தோல்வியடைந்தன
}
# The app-supplied filter name of the native template file dialogs. The default
# filename payloads stay unchanged raw values.
develop-template-file-filter = அடுக்கு வார்ப்புருக்கள்
develop-save-template-title = அடுக்குகளை வார்ப்புருவாக சேமி
develop-template-name-hint = பெயர், எடுத்துக்காட்டாக உருவப்படம்
# { $count } is the raw numeric number of selected layers.
develop-template-only-selected = தேர்ந்தெடுக்கப்பட்டவை மட்டும் ({ $count })
# { $count } is the raw numeric number of all layers.
develop-template-whole-stack = அனைத்து அடுக்குகளும் ({ $count })
develop-template-masks-note = முகமூடிகளும் சேமிக்கப்படும். பொருள்கள், நபர்கள் மற்றும் வானம் ஒவ்வொரு புகைப்படத்திலும் மீண்டும் தேடப்படும்.
develop-template-replace-warning = இது அதே பெயர் உள்ள வார்ப்புருவை மாற்றுகிறது

# The lens panel. Lens names, camera names, and diagnostics are raw values and
# stay verbatim. Unit suffixes (" mm", "f/…") and the numeric slider formats
# stay raw, like the other Develop units. The *-kind arguments are stable
# select keys, so each text is one complete message whose branches a
# translation can reword.
develop-lens-correct = லென்ஸை திருத்து
develop-lens-correct-hint = ஒப்பிட அணைக்கவும். அமைப்புகள் வைக்கப்படும்.
develop-lens-profile-title = சுயவிவரம்
develop-lens-manual-title = கைமுறை
develop-lens-reset = மறுஅமை
develop-lens-fringes-title = பிரகாசமான ஓரங்களில் வண்ண விளிம்புகள்
develop-lens-zoom-hint = அதை மதிப்பிட 100% க்கு பெரிதாக்கு.
develop-lens-applies-hint = அனைத்து அடுக்குகளுக்கு முன்னும் முழு புகைப்படத்திற்கும் பயன்படுத்தப்படும்.
# Slider labels shared by the manual group and the profile amounts.
develop-lens-distortion = சிதைவு
develop-lens-corners = மூளைகள்
develop-lens-red-cyan = சிவப்பு / சியான்
develop-lens-blue-yellow = நீலம் / மஞ்சள்
develop-lens-purple = ஊதா
develop-lens-green = பச்சை
develop-lens-use-profile = லென்ஸ் சுயவிவரத்தைப் பயன்படுத்து
develop-lens-use-profile-hint = Lensfun, இறக்குமதி செய்யப்பட்ட XML சுயவிவரம் அல்லது புகைப்படத்திலிருந்து
develop-lens-choose = லென்ஸைத் தேர்ந்தெடு…
# The hover text of the Import… button (develop-action-import).
develop-lens-import-hint = Lensfun XML அல்லது XML.GZ லென்ஸ் சுயவிவரங்களை இறக்குமதி செய்
develop-lens-source-database = தரவுத்தளம்
develop-lens-source-database-hint = Lensfun இலிருந்து, அல்லது நீங்கள் இறக்குமதி செய்த சுயவிவரத்திலிருந்து
develop-lens-source-embedded = புகைப்படத்திலிருந்து
# Also the weak text below an embedded profile; same words, one message.
develop-lens-source-embedded-hint = கேமராவால் புகைப்படத்தில் சேமிக்கப்பட்டது
# { $name } is the raw detected lens name.
develop-lens-found = கண்டறியப்பட்டது: { $name }
develop-lens-photo-contains-profile = புகைப்படத்தில் ஒரு சுயவிவரம் உள்ளது.
# { $stored-kind } is "known" with the raw stored lens name in { $lens }, or
# "unknown" without one.
develop-lens-not-found = { $stored-kind ->
    [known] உறுதியாகக் கண்டறியப்படவில்லை: { $lens }
   *[unknown] புகைப்படத்தில் லென்ஸின் பெயர் இல்லை.
}
develop-lens-finished-photo-hint = பல கேமராக்கள் முடிந்த புகைப்படங்களை ஏற்கனவே திருத்துகின்றன. முதலில் நேர்கோடுகளைச் சரிபார்.
develop-lens-search-hint = தேடு, எடுத்துக்காட்டாக: 24-70 2.8
# { $source } is a stable select key ("imported"/"lensfun"); { $name } is the
# raw lens name, shown verbatim by both branches.
develop-lens-choice-name = { $source ->
    [imported] { $name } (இறக்குமதி செய்யப்பட்டது)
   *[lensfun] { $name }
}
# { $found-kind } is a stable select key ("none"/"some"/"capped"); { $count }
# and { $shown } are numeric.
develop-lens-search-count = { $found-kind ->
    [none] லென்ஸ் எதுவும் கண்டறியப்படவில்லை
    [some] { $count } கண்டறியப்பட்டன
   *[capped] { $count } இல் { $shown } காட்டப்படுகின்றன
}
develop-lens-focal-length-hint = குவிய நீளம்
develop-lens-aperture-hint = அபர்ச்சர். இருண்ட மூளைகளைத் திருத்த தேவை
# { $profile-kind } is a stable select key ("embedded"/"database").
develop-lens-amount-missing-hint = { $profile-kind ->
    [embedded] புகைப்படத்தில் இது இல்லை, அல்லது தெரிந்த வடிவத்தில் இல்லை
   *[database] இந்த லென்ஸுக்கு அளவிடப்படவில்லை
}
develop-lens-remove-fringes = வண்ண விளிம்புகளை அகற்று
develop-error-lens-correction = இந்த லென்ஸ் திருத்தத்தைப் பயன்படுத்த முடியாது: { $technical-details }
develop-status-lens-profile-unusable = இந்த லென்ஸ் சுயவிவரத்தை இந்த புகைப்படத்திற்குப் பயன்படுத்த முடியாது
develop-error-lens-profiles-import = லென்ஸ் சுயவிவரங்களை இறக்குமதி செய்ய முடியவில்லை: { $technical-details }
# The app-supplied filter name of the native lens-profile file dialog.
develop-lens-file-filter = Lensfun XML சுயவிவரங்கள்
develop-status-lens-profile-already-imported = இந்த லென்ஸ் சுயவிவர கோப்பு ஏற்கனவே இறக்குமதி செய்யப்பட்டுள்ளது
# The structured import report. { $added } and { $more } are numeric;
# { $renamed-shape } is a stable select key ("none"/"one"/"two"/"three"/
# "more") that selects how many raw old/new name pairs the message shows, so
# no renamed list is flattened into an English string. The string literals
# keep the exact spaces and punctuation of the previous status.
develop-status-lens-profiles-imported = இறக்குமதி செய்யப்பட்டது { $added ->
    [one] { $added } லென்ஸ் சுயவிவர பதிவு
   *[other] { $added } லென்ஸ் சுயவிவர பதிவுகள்
}{ $renamed-shape ->
    [none] { "" }
    [one] { "; மறுபெயரிடப்பட்டது " }“{ $old-1 }” → “{ $new-1 }”
    [two] { "; மறுபெயரிடப்பட்டது " }“{ $old-1 }” → “{ $new-1 }”, “{ $old-2 }” → “{ $new-2 }”
    [three] { "; மறுபெயரிடப்பட்டது " }“{ $old-1 }” → “{ $new-1 }”, “{ $old-2 }” → “{ $new-2 }”, “{ $old-3 }” → “{ $new-3 }”
   *[more] { "; மறுபெயரிடப்பட்டது " }“{ $old-1 }” → “{ $new-1 }”, “{ $old-2 }” → “{ $new-2 }”, “{ $old-3 }” → “{ $new-3 }”, மற்றும் மேலும் { $more }
}

# The look panel. Look and profile names, camera names, and diagnostics are
# raw values and stay verbatim. Camera-profile presentation reuses the shared
# develop-profile-* messages through develop::profile_text.
develop-look-profile-label = கேமரா சுயவிவரம்
develop-look-profile-label-hint = கேமரா அளவிட்ட ஒளி எப்படி வண்ணங்களாக மாறுகிறது
# The raw file diagnostic is identified as technical details.
develop-look-profile-not-used = ⚠ சுயவிவரம் பயன்படுத்தப்படவில்லை: { $technical-details }
# { $camera } is the raw camera name.
develop-look-default-for-camera = { $camera } இலிருந்து புதிய புகைப்படங்களுக்குப் பயன்படுத்து
# { $group } is a stable select key ("color"/"film"/"cinema"/"black-white"/
# "imported") of the look group, never the translated label.
develop-look-group = { $group ->
    [color] வண்ணம்
    [film] ஃபில்ம்
    [cinema] சினிமா
    [black-white] கருப்பு & வெள்ளை
   *[imported] இறக்குமதி செய்யப்பட்டது
}
develop-look-empty-hint = இங்கே பயன்படுத்த வண்ண அட்டவணைகளை (.cube) இறக்குமதி செய்.
# The hover text of the Import… button (develop-action-import).
develop-look-import-button-hint = வண்ண அட்டவணைகள் (.cube) மற்றும் கேமரா சுயவிவரங்கள் (.dcp)
# { $name } is the raw look name; the raw file diagnostic is identified as
# technical details.
develop-look-not-used = ⚠ “{ $name }” பயன்படுத்தப்படவில்லை: { $technical-details }
develop-look-amount = அளவு
# The display name of the tile that stands for the photo without a look. The
# functional name of that synthetic look stays unchanged.
develop-look-none = எதுவுமில்லை
# { $look-kind } is "none" or "some" with the raw look name in { $name }.
develop-look-section-title = { $look-kind ->
    [none] லுக்குகள்
   *[some] லுக்குகள்: { $name }
}
develop-look-remove-from-list = பட்டியலிலிருந்து அகற்று
# { $name } is the raw shown name of the imported file. This text came from a
# Rust line-continuation literal; the whitespace is byte-identical.
develop-look-remove-hint = “{ $name }” ஐ பட்டியலிலிருந்து அகற்று. அதைப் பயன்படுத்தும் புகைப்படங்கள் அப்படியே இருக்கும், மேலும் அதை மீண்டும் இறக்குமதி செய்யலாம்
develop-error-look-previews = லுக்குகளைக் காட்ட முடியவில்லை: { $technical-details }
develop-error-look-list-store = லுக்குகளின் பட்டியலைச் சேமிக்க முடியவில்லை: { $technical-details }
develop-error-look-import = லுக்கை இறக்குமதி செய்ய முடியவில்லை: { $technical-details }
# The structured import status. { $kind } is a stable select key
# ("look"/"profile-camera"/"profile"); { $name } and { $camera } are raw
# values shown verbatim by the branches that use them.
develop-status-look-imported = { $kind ->
    [look] “{ $name }” லுக் இறக்குமதி செய்யப்பட்டது
    [profile-camera] { $camera } க்கான “{ $name }” சுயவிவரம் இறக்குமதி செய்யப்பட்டது
   *[profile] “{ $name }” சுயவிவரம் இறக்குமதி செய்யப்பட்டது
}
# The app-supplied filter name of the native look file dialog.
develop-look-file-filter = லுக்குகள் மற்றும் கேமரா சுயவிவரங்கள்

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
develop-layers-add-menu = + அடுக்கு
develop-layers-add-question = எந்த பகுதியை அது மாற்ற வேண்டும்?
develop-layers-whole-photo = முழு புகைப்படம்
develop-layers-add-menu-hint = முழு புகைப்படம் அல்லது அதன் ஒரு பகுதிக்காக அனைத்து சரிசெய்தல்களுடன் ஒரு அடுக்கைச் சேர்
develop-layers-action-group = குழு
develop-layers-action-duplicate = நகலெடு
develop-layers-action-ungroup = குழுவை நீக்கு
develop-layers-save-as-template = வார்ப்புருவாக சேமி…
# The toolbar button hints, combined with their shortcut by shortcut-hint.
develop-layers-group-hint = தேர்ந்தெடுக்கப்பட்ட அடுக்குகளை குழுவாக்கு
develop-layers-duplicate-hint = தேர்ந்தெடுக்கப்பட்ட அடுக்குகளை நகலெடு
develop-layers-delete-hint = தேர்ந்தெடுக்கப்பட்ட அடுக்குகளை நீக்கு
develop-layers-select-first-hint = முதலில் ஒரு அடுக்கைத் தேர்ந்தெடு
develop-layers-nodes-toggle = முனைகள்
develop-layers-nodes-toggle-hint = அடுக்குகளுக்கு இடையில் முகமூடிகளை நகர்த்த, அடுக்குகள் மற்றும் முகமூடிகளை இணைக்கப்பட்ட முனைகளாகக் காட்டு
# Also the hover text of the background node in the node view.
develop-layers-background-hint = முழு புகைப்படத்தையும் சரிசெய்
# Also the plain hover text of the eye button in the node view.
develop-layers-show-hide = காட்டு அல்லது மறை
# { $collapsed-kind } is a stable select key ("collapsed"/"expanded").
develop-layers-group-visibility-hint = { $collapsed-kind ->
    [collapsed] இந்த குழுவில் உள்ள அடுக்குகளைக் காட்டு
   *[expanded] இந்த குழுவில் உள்ள அடுக்குகளை மறை
}
develop-layers-color-tag-hint = வண்ணத்தை மாற்று
develop-layers-move-down-hint = கீழே நகர்த்து
develop-layers-move-up-hint = மேலே நகர்த்து
# { $modifiers } is the raw formatted command modifier of the platform. The
# newline is byte-identical to the previous literal.
develop-layers-name-hint = மறுபெயரிட இருமுறை சொடுக்கவும், மேலும் விருப்பங்களுக்கு வலது-சொடுக்கவும்.{ "\u000A" }{ $modifiers }+சொடுக்கவும் Shift+சொடுக்கவும் பல அடுக்குகளைத் தேர்ந்தெடுக்கும்.
develop-layers-opacity = ஒளிபுகாமை
develop-layers-blend-mode = கலவை முறை
# { $count } is the numeric number of layers in the group.
develop-layers-group-count = { $count ->
    [one] { $count } அடுக்கு
   *[other] { $count } அடுக்குகள்
}உடன் குழு
develop-layers-add-for = இதற்காக ஒரு அடுக்கைச் சேர்

# The mask section, the mask shape settings, and the brush settings.
develop-layers-add-area-menu = + பகுதி
develop-layers-add-area-hint = இந்த அடுக்கின் முகமூடியில் ஒரு பகுதியைச் சேர்
develop-layers-show-mask = முகமூடியைக் காட்டு
develop-layers-show-mask-hint = முகமூடி இடப்பட்ட பகுதியை சிவப்பாக வண்ணமாக்கு. எந்த மாற்றமும் இல்லாத அடுக்குகள் எப்போதும் அதைக் காட்டும்
develop-layers-whole-photo-mask-note = அடுக்கு முழு புகைப்படத்தையும் மாற்றுகிறது.
develop-layers-edit-mask-hint = இந்த முகமூடியைத் திருத்து
develop-layers-remove-hint = அகற்று
develop-layers-feather = ஓர மென்மை
develop-layers-edge-smoothness = விளிம்பு மென்மை
develop-layers-edge-smoothness-hint = பிரகாசம் மற்றும் வண்ண வரம்புகளில் இரைச்சல் மற்றும் நுண்ணிய அமைப்பைப் புறக்கணிக்கவும்
develop-layers-density = அடர்த்தி
develop-layers-invert = தலைகீழாக்கு
develop-layers-linear-gradient-note = புகைப்படத்தில் கைப்பிடிகளை இழுக்கவும். முழு விளைவு பச்சையில் தொடங்குகிறது.
develop-layers-radial-gradient-note = புகைப்படத்தில் கைப்பிடிகளை இழுக்கவும்: பச்சை நகர்த்துகிறது, சிவப்பு அளவை மாற்றுகிறது, நீலம் சுழற்றுகிறது.
develop-layers-brush-paint = வரைக
develop-layers-brush-paint-hint = முகமூடியில் சேர்
develop-layers-brush-erase = அழி
develop-layers-brush-erase-hint = முகமூடியில் இருந்து அகற்று (அல்லது வரையும்போது Alt ஐ அழுத்திப் பிடி)
develop-layers-brush-clear = முழுவதும் அழி
develop-layers-darkest = மிக இருண்டது
develop-layers-brightest = மிக பிரகாசமானது
# Also the smoothness slider of the color range in the area tools.
develop-layers-smoothness = மென்மை
# Also the pick label of the color range in the area tools.
develop-layers-pick-from-photo = புகைப்படத்திலிருந்து தேர்ந்தெடு
develop-layers-pick-luminance-hint = அங்குள்ள அதன் பிரகாசத்தைத் தேர்ந்தெடுக்க புகைப்படத்தில் சொடுக்கவும்
# This text came from a Rust line-continuation literal; the whitespace is
# byte-identical to the previous text.
develop-layers-subject-note = வண்ணத்தால் தேர்ந்தெடுக்கப்பட்டது. ஏதாவது விடுபட்டால், பொருள் கருவியுடன் வேறு பெட்டியை வரையவும், அல்லது தூரிகையுடன் வரையவும்.
# Also the weak note of the people mask in the people tool.
develop-layers-sky-note = ஏதாவது விடுபட்டால் அல்லது அதிகமாக இருந்தால், ஒரு தூரிகையைச் சேர்.
develop-layers-brush-size = அளவு
develop-layers-brush-hardness = கடினத்தன்மை
develop-layers-brush-strength = வலிமை
develop-layers-pen-pressure = பேனா அழுத்தம்
develop-layers-brush-note = வரைய புகைப்படத்தில் இழுக்கவும். [ மற்றும் ] அளவை மாற்றும்.

# The area tools: the color range and the canvas note of the active tool.
develop-areas-remove-color-hint = அகற்ற சொடுக்கவும்
develop-areas-pick-color-hint = புகைப்படத்தில் ஒரு வண்ணத்தில் சொடுக்கவும். Shift+சொடுக்கம் வேறு வண்ணத்தைச் சேர்க்கும்
develop-areas-tolerance = சகிப்புத்தன்மை
# { $note } is a stable select key of the canvas note.
develop-canvas-note = { $note ->
    [camera-jpeg] கேமராவின் JPEG
    [before] முன்பு
    [guides] செங்குத்தாக அல்லது கிடைமட்டமாக இருக்க வேண்டிய விளிம்புகளுடன் கோடுகளை வரையவும்
    [repair] ஒரு புள்ளி அல்லது சிவப்பு கண்ணில் சொடுக்கவும், அல்லது அதன் மீது வரையவும்
    [brush-dodge] அதை இலேசாக்க வரையவும். Alt அதைத் திரும்ப எடுக்கும்
    [brush-burn] அதை இருண்டதாக்க வரையவும். Alt அதைத் திரும்ப எடுக்கும்
    [brush] வரைக. Alt அழிக்கிறது
    [linear] முழு விளைவிலிருந்து அது முடியும் இடம் வரை இழுக்கவும்
    [radial] மையத்திலிருந்து விளிம்பு வரை இழுக்கவும்
    [luminance] தேர்ந்தெடுக்க பிரகாசத்தில் சொடுக்கவும்
    [range-color] தேர்ந்தெடுக்க வண்ணத்தில் சொடுக்கவும். Shift+சொடுக்கம் வேறு வண்ணத்தைச் சேர்க்கும்
    [hue] ஒரு வண்ணத்தில் சொடுக்கவும், அல்லது வண்ண சக்கரத்தில் அதைத் தேர்ந்தெடு
    [subject] முழு பொருளைச் சுற்றி ஒரு பெட்டியை இழுக்கவும்
    [mixer-color] மாற்ற வண்ணத்தில் சொடுக்கவும்
    [grey] சாம்பலாக இருக்க வேண்டிய ஒன்றில் சொடுக்கவும்
   *[color-chart] மூளைகளை 24 வண்ண திட்டுகளின் மூளைகளுக்கு நகர்த்து
}

# The people tool and the retouch menu. The part and retouch names that are
# stored as layer names stay raw through parts_name and Retouch::name; these
# selects are the display mapping with stable keys.
# { $part } is a stable select key of a person part.
develop-person-part-name = { $part ->
    [person] முழு நபர்
    [head] தலை
    [hair] முடி
    [clothes] ஆடைகள்
    [face-skin] முகத் தோல்
    [body-skin] உடல் தோல்
    [eyes] கண்கள்
    [irises] கருவிழி
    [eyebrows] புருவங்கள்
    [lips] உதடுகள்
   *[teeth] பற்கள்
}
# { $part } is a stable select key of a person part.
develop-person-part-hint = { $part ->
    [person] ஆடைகளுடன் மற்றும் அவர்கள் வைத்திருப்பவற்றுடன்
    [head] முடி, முகம், தொப்பிகள் மற்றும் கண்ணாடிகள், கழுத்து இல்லாமல்
    [hair] நீளமாக இருந்தால் தாடிகளும்
    [clothes] அவர்கள் அணியும் அனைத்தும்
    [face-skin] கண்கள், புருவங்கள் மற்றும் வாய் இல்லாமல், எடுத்துக்காட்டாக அதை மென்மையாக்க
    [body-skin] கழுத்து, மேல்கைகள், கைகள் மற்றும் கால்கள்
    [eyes] இரண்டு கண்களின் இமைகளுக்கு இடையில் அனைத்தும்
    [irises] கண் பாவைகளுடன் இரண்டு கண்களின் வண்ணப் பகுதி
    [eyebrows] இரண்டு புருவங்கள்
    [lips] வாயின் உட்புறம் இல்லாமல்
   *[teeth] திறந்த வாயின் உட்புறம்
}
# Also the "People" menu button of the layers panel.
develop-people-name = நபர்கள்
develop-people-retouch-label = சீரமைப்பு
develop-people-remove-blemishes = களங்கங்களை அகற்று
develop-people-remove-blemishes-hint = முகங்களில் பருக்கள் மற்றும் சிறிய புள்ளிகளை பழுதுநீக்கு. பிறகு ஒவ்வொரு பழுதுநீக்கத்தையும் மாற்றலாம்
develop-people-remove-red-eyes = சிவப்பு கண்களை அகற்று
develop-people-remove-red-eyes-hint = ஃப்ளாஷால் சிவப்பான கண் பாவைகளை இருண்டதாக்கு
# { $retouch } is a stable select key. The English branches are
# byte-identical to Retouch::name, which stays the stored layer name.
develop-retouch-name = { $retouch ->
    [smooth-skin] மென்மையான தோல்
    [brighten-eyes] பிரகாசமான கண்கள்
   *[whiten-teeth] வெள்ளை பற்கள்
}
# { $retouch } is a stable select key, shared with develop-retouch-name. The
# smooth-skin text came from a Rust line-continuation literal; the whitespace
# is byte-identical.
develop-retouch-hint = { $retouch ->
    [smooth-skin] தோலை மேலும் சீராக்கி அதன் துளைகளை வைக்கும் ஒரு அடுக்கைச் சேர். விவரம் தாவலில் அதை மாற்று
    [brighten-eyes] அனைத்து கண்களையும் பிரகாசமாகவும் தெளிவாகவும் ஆக்கும் ஒரு அடுக்கைச் சேர்
   *[whiten-teeth] பற்களை பிரகாசமாகவும் குறைந்த மஞ்சளாகவும் ஆக்கும் ஒரு அடுக்கைச் சேர்
}
develop-people-choose = நபர்களைத் தேர்ந்தெடு…
develop-people-choose-hint = சிலரை மட்டும் தேர்ந்தெடுக்க, இந்த புகைப்படத்தில் உள்ள நபர்களை மீண்டும் கண்டுபிடி
develop-people-everyone = அனைவரும்
develop-people-everyone-hint = அனைத்து நபர்களின் இந்த பகுதிகளைத் தேர்ந்தெடு
develop-people-person-hint = இந்த நபரை மட்டும் தேர்ந்தெடு. மற்றவர்களை சேர்க்க அவற்றில் சொடுக்கவும்
# { $number } is the numeric 1-based index of the portrait.
develop-people-person-number = நபர் { $number }

# The node view. The window title is display-only; the window keeps the
# stable identity salt "Nodes" in node_view.rs.
develop-nodes-title = முனைகள்
develop-nodes-photo = புகைப்படம்
develop-nodes-look = லுக்
develop-nodes-result = முடிவு
develop-nodes-mask = முகமூடி
develop-nodes-drag-layer-hint = வரிசையை மாற்ற அதை வேறு அடுக்கின் மீது இழுக்கவும்
develop-nodes-drag-mask-hint = அங்கே பயன்படுத்த அதை வேறு அடுக்கின் மீது இழுக்கவும். அதற்கு முகமூடி இருந்தால், அவை பரிமாறிக்கொள்ளப்படும்
# The node summary wrappers take each part as a complete message or raw value
# in a named argument, so translations reorder the parts instead of
# assembling fragments; a single part needs no wrapper.
develop-nodes-summary-two = { $first } · { $second }
develop-nodes-summary-three = { $first } · { $second } · { $third }
# { $count } is the numeric number of layers in the group.
develop-nodes-layer-count = { $count ->
    [one] { $count } அடுக்கு
   *[other] { $count } அடுக்குகள்
}
develop-nodes-mask-empty = காலி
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
    [color] வண்ணம்
    [luminosity] ஒளிர்வு
    [hue] நிறச்சாயல்
    [saturation] செறிவு
    [difference] வேறுபாடு
    [lighter-color] LighterColor
   *[darker-color] DarkerColor
}
# { $combine } is a stable select key of a mask combine mode.
develop-mask-combine-name = { $combine ->
    [add] சேர்
    [subtract] கழி
   *[intersect] பொது
}
# { $shape } is a stable select key of a mask shape or area tool; { $parts }
# is the display name of the people parts, formatted as a complete message
# and used only by the people branch. The English branches are byte-identical
# to shape_name, which stays the stored functional name.
develop-mask-shape-name = { $shape ->
    [linear-gradient] நேரியல் சாய்வு
    [radial-gradient] ஆர சாய்வு
    [brightness-range] பிரகாச வரம்பு
    [color-range] வண்ண வரம்பு
    [color-wheel] வண்ண சக்கரம்
    [brush] தூரிகை
    [subject] பொருள்
    [people] { $parts }
    [sky] வானம்
    [ai-subject] AI பொருள்
   *[ai-sky] AI வானம்
}

# Statuses of the layers, areas, people, and nodes. Counts are numeric
# arguments with plurals or stable select keys; names are raw values.
# { $count } is the numeric number of deleted layers.
develop-status-layers-deleted = நீக்கப்பட்டது { $count ->
    [one] { $count } அடுக்கு
   *[other] { $count } அடுக்குகள்
}
# { $count } is the numeric number of duplicated layers.
develop-status-layers-duplicated = நகலெடுக்கப்பட்டது { $count ->
    [one] { $count } அடுக்கு
   *[other] { $count } அடுக்குகள்
}
# { $count } is the numeric number of grouped layers.
develop-status-layers-grouped = குழுவாக்கப்பட்டது { $count ->
    [one] { $count } அடுக்கு
   *[other] { $count } அடுக்குகள்
}
develop-status-group-dissolved = குழு கலைக்கப்பட்டது
# { $name } is the raw name of the added layer.
develop-status-layer-added = அடுக்கு சேர்க்கப்பட்டது: { $name }
develop-status-looking-for-subject = பொருளைத் தேடுகிறது…
develop-status-subject-selected = பொருள் தேர்ந்தெடுக்கப்பட்டது. மேலும் பெட்டிகள் அல்லது தூரிகையுடன் அதை மேம்படுத்தவும்
develop-status-looking-for-sky = வானத்தைத் தேடுகிறது…
develop-status-sky-selected = வானம் தேர்ந்தெடுக்கப்பட்டது. தூரிகையுடன் அதை மேம்படுத்தவும்
# Also the label while the people mask searches in the people tool.
develop-status-looking-for-people = நபர்களைத் தேடுகிறது…
# { $found-kind } is a stable select key ("none"/"one"/"many"); { $count } is
# the numeric number of faces and is used only by the many branch.
develop-status-faces-found = { $found-kind ->
    [none] முகங்கள் எதுவும் கண்டறியப்படவில்லை
    [one] ஒரு முகம் கண்டறியப்பட்டது
   *[many] { $count } முகங்கள் கண்டறியப்பட்டன
}
develop-status-no-face-found = முகம் எதுவும் கண்டறியப்படவில்லை. சரியானவை தேர்ந்தெடுக்கப்பட்டுள்ளதா என்று சரிபார்
# { $name } is the raw stored name of the selected parts.
develop-status-parts-selected = தேர்ந்தெடுக்கப்பட்டது: { $name }. வலதுபுறம் மேலும் பகுதிகளைத் தேர்ந்தெடு
# { $moved-kind } is a stable select key ("exchanged"/"moved").
develop-status-mask-moved = { $moved-kind ->
    [exchanged] இரண்டு அடுக்குகளின் முகமூடிகள் பரிமாறிக்கொள்ளப்பட்டன
   *[moved] முகமூடி வேறு அடுக்குக்கு நகர்த்தப்பட்டது
}

# Errors of the layers, areas, people, and nodes. Structured service and task
# errors map at the app boundary; unmapped diagnostics stay raw technical
# details after the colon, byte-identical to the old contexts.
develop-error-layers-delete = அடுக்குகளை நீக்க முடியவில்லை: { $technical-details }
develop-error-layers-duplicate = அடுக்குகளை நகலெடுக்க முடியவில்லை: { $technical-details }
develop-error-layers-toggle = அடுக்குகளை நிலைமாற்ற முடியவில்லை: { $technical-details }
develop-error-layers-group = அடுக்குகளை குழுவாக்க முடியவில்லை: { $technical-details }
develop-error-layers-ungroup = குழுவை நீக்க முடியவில்லை: { $technical-details }
# Shared by the layers panel and the node view.
develop-error-layer-toggle = அடுக்கை நிலைமாற்ற முடியவில்லை: { $technical-details }
# Shared by the layers panel and the node view.
develop-error-layer-move = அடுக்கை நகர்த்த முடியவில்லை: { $technical-details }
develop-error-layer-color-tag = வண்ண குறியை அமைக்க முடியவில்லை: { $technical-details }
develop-error-layer-thumbnail = அடுக்கு சிறுபடத்தை வழங்க முடியவில்லை: { $technical-details }
develop-error-layer-rename = அடுக்கை மறுபெயரிட முடியவில்லை: { $technical-details }
develop-error-layer-opacity = ஒளிபுகாமையை அமைக்க முடியவில்லை: { $technical-details }
develop-error-layer-blend-mode = கலவை முறையை அமைக்க முடியவில்லை: { $technical-details }
develop-error-layer-adjustments = சரிசெய்தல்களை மாற்ற முடியவில்லை: { $technical-details }
develop-error-mask-combine = இணை முறையை அமைக்க முடியவில்லை: { $technical-details }
develop-error-mask-remove = முகமூடியை அகற்ற முடியவில்லை: { $technical-details }
develop-error-mask-feather = ஓர மென்மையை அமைக்க முடியவில்லை: { $technical-details }
develop-error-mask-edge-smoothness = விளிம்பு மென்மையை அமைக்க முடியவில்லை: { $technical-details }
develop-error-mask-density = அடர்த்தியை அமைக்க முடியவில்லை: { $technical-details }
develop-error-mask-invert = முகமூடியைத் தலைகீழாக்க முடியவில்லை: { $technical-details }
# Shared by the layers panel, the area tools, and the people tool.
develop-error-mask-change = முகமூடியை மாற்ற முடியவில்லை: { $technical-details }
develop-error-mask-clear-strokes = கோடுகளை அழிக்க முடியவில்லை: { $technical-details }
develop-error-mask-add = முகமூடியைச் சேர்க்க முடியவில்லை: { $technical-details }
develop-error-layer-add = அடுக்கைச் சேர்க்க முடியவில்லை: { $technical-details }
develop-error-range-color-pick = வரம்பு வண்ணத்தைத் தேர்ந்தெடுக்க முடியவில்லை: { $technical-details }
# Shared by the area tools and the people tool.
develop-error-nothing-selected = எதுவும் தேர்ந்தெடுக்கப்படவில்லை: { $technical-details }
develop-error-nothing-changed = எதுவும் மாறவில்லை: { $technical-details }
develop-error-mask-move = முகமூடியை நகர்த்த முடியவில்லை: { $technical-details }

# The crop tool. Fixed ratio names are raw numeric readouts in Rust
# ("{long} : {short}"), so only the worded ones are catalog messages.
develop-crop-ratio-label = விகிதம்
develop-crop-ratio-free = சுதந்திரம்
develop-crop-ratio-original = அசல்
develop-crop-swap = மாற்று
develop-crop-swap-hint = அகலம் மற்றும் உயரத்தை மாற்று
develop-crop-straighten = நேராக்கு
develop-crop-perspective-vertical = செங்குத்து
develop-crop-perspective-horizontal = கிடைமட்டம்
# The turn buttons keep their icons in the catalog message, so Rust does not
# assemble the icon and the word from fragments.
develop-crop-turn-left = ⟲ இடது
develop-crop-turn-left-hint = 90° எதிர் கடிகார திசையில் திருப்பு
develop-crop-turn-right = ⟳ வலது
develop-crop-turn-right-hint = 90° கடிகார திசையில் திருப்பு
develop-crop-flip = புரட்டு
develop-crop-flip-hint = இடது மற்றும் வலதை மாற்று
develop-crop-reset = மறுஅமை
develop-crop-reset-hint = எடுக்கப்பட்டபடியே முழு புகைப்படத்தைக் காட்டு
# Shared by the crop and the repair tool.
develop-done = முடிந்தது
develop-crop-done-hint = வெட்டு கருவியை மூடு (Enter)
develop-crop-straighten-by-lines = கோடுகளால் நேராக்கு
# { $upright } is a stable select key ("level"/"vertical"/"full"). The hints
# are complete messages: the previous ", by lines that are found in it" suffix
# is part of each branch, not assembled in Rust.
develop-crop-upright-name = { $upright ->
    [level] நிலை
    [vertical] செங்குத்து
   *[full] முழது
}
develop-crop-upright-hint = { $upright ->
    [level] புகைப்படத்தை மட்டும் திருப்பு, அதில் கண்டறியப்பட்ட கோடுகளால்
    [vertical] சுவர்கள் மற்றும் பிற செங்குத்து கோடுகளை இணையாக ஆக்கு, அதில் கண்டறியப்பட்ட கோடுகளால்
   *[full] செங்குத்து மற்றும் கிடைமட்ட கோடுகளை இணையாக ஆக்கு, அதில் கண்டறியப்பட்ட கோடுகளால்
}
develop-crop-draw-lines = கோடுகளை வரையவும்
# The previous Rust line-continuation literal is byte-identical here.
develop-crop-draw-lines-hint = செங்குத்தாக அல்லது கிடைமட்டமாக இருக்க வேண்டிய விளிம்புகளுடன் வரையவும். ஒரு கோடு புகைப்படத்தைத் திருப்புகிறது. ஒரே வகையிலான இரண்டு தோற்றத்தையும் திருத்தும்
develop-crop-remove-lines = கோடுகளை அகற்று
develop-crop-remove-lines-hint = புகைப்படம் அப்படியே இருக்கும்
develop-status-crop-line-too-strong = இந்த கோட்டுக்கு மிக வலிமையான திருத்தம் தேவைப்படும்
develop-status-looking-for-lines = கோடுகளைத் தேடுகிறது…
develop-status-photo-straightened = புகைப்படம் நேராக்கப்பட்டது

# The repair tool.
develop-error-repairs-place = பழுதுநீக்கங்களை இட முடியவில்லை: { $technical-details }
develop-error-repair-move = பழுதுநீக்கத்தை நகர்த்த முடியவில்லை: { $technical-details }
develop-error-repair-source-move = மூலத்தை நகர்த்த முடியவில்லை: { $technical-details }
develop-error-nothing-repaired = எதுவும் பழுதுநீக்கப்படவில்லை: { $technical-details }
develop-error-repair-delete = பழுதுநீக்கத்தை நீக்க முடியவில்லை: { $technical-details }
develop-status-repair-deleted = பழுதுநீக்கம் நீக்கப்பட்டது
develop-error-repair-change = பழுதுநீக்கத்தை மாற்ற முடியவில்லை: { $technical-details }
# { $number } is the raw 1-based index of the selected repair, { $count } the
# raw total number of repairs.
develop-repair-selected = பழுதுநீக்கம் { $number } / { $count }
develop-repair-new = புதிய பழுதுநீக்கங்கள்
# { $kind } is a stable select key ("heal"/"clone"/"red-eye").
develop-repair-kind-name = { $kind ->
    [heal] குணமாக்கு
    [clone] நகலெடு
   *[red-eye] சிவப்பு கண்
}
develop-repair-kind-hint = { $kind ->
    [heal] புள்ளியைச் சுற்றியுள்ள வண்ணம் மற்றும் பிரகாசத்துடன் வேறு பகுதியின் அமைப்பைப் பயன்படுத்து
    [clone] வேறு பகுதியை அப்படியே நகலெடு
   *[red-eye] சிவப்பு பாவையை இருண்டதாக்கு. வட்டத்தில் உள்ள மற்ற அனைத்தும் இருக்கும்
}
develop-repair-size = அளவு
develop-repair-softness = மென்மை
develop-repair-other-source = வேறு மூலம்
develop-repair-other-source-hint = புகைப்படத்தின் வேறு பகுதியைப் பயன்படுத்து. வெள்ளை வட்டத்தையும் இழுக்கலாம்
# Combined with its shortcut by shortcut-hint, like the toolbar hints.
develop-repair-delete-hint = இந்த பழுதுநீக்கத்தை நீக்கு
develop-repair-delete-all = அனைத்தையும் நீக்கு
develop-error-repairs-delete = பழுதுநீக்கங்களை நீக்க முடியவில்லை: { $technical-details }
# { $count } is the raw number of deleted repairs. The previous English used
# the plural for every count, also for one; that output stays byte-identical.
develop-status-repairs-deleted = நீக்கப்பட்ட பழுதுநீக்கங்கள்: { $count }
develop-repair-note = பழுதுநீக்கங்கள் அனைத்து அடுக்குகள் மற்றும் சரிசெய்தல்களுக்குக் கீழே புகைப்படத்தை மாற்றுகின்றன.

# The repair search.
develop-repair-search-dust = தூசி
develop-repair-search-sensitivity = உணர்திறன்
develop-repair-search-dust-hint = மென்மையான பகுதிகளில் சிறிய இருண்ட புள்ளிகளை பழுதுநீக்கு, எடுத்துக்காட்டாக வானத்தில்
develop-repair-search-find-dust = தூசியைக் கண்டுபிடி
develop-repair-search-skin = தோல்
# The previous Rust line-continuation literal is byte-identical here.
develop-repair-search-blemishes-hint = முகங்களில் பருக்கள் மற்றும் சிறிய புள்ளிகளை பழுதுநீக்கு. இருண்ட மச்சங்கள் இருக்கும். ஒரு பழுதுநீக்கத்தை மாற்ற அல்லது நீக்க வட்டத்தில் சொடுக்கவும்
develop-repair-search-find-blemishes = களங்கங்களைக் கண்டுபிடி
develop-repair-search-eyes = கண்கள்
develop-repair-search-red-eyes-hint = ஃப்ளாஷால் சிவப்பான பாவைகளை இருண்டதாக்கு. ஒன்றை கையால் திருத்த, மேலே சிவப்பு கண் என்பதைத் தேர்ந்தெடு மற்றும் அதில் சொடுக்கவும்
develop-repair-search-find-red-eyes = சிவப்பு கண்களைக் கண்டுபிடி
develop-repair-search-all = அனைத்து பழுதுநீக்கங்கள்
develop-repair-search-copy = நகலெடு
develop-repair-search-copy-hint = அதே தூசி உள்ள வேறு புகைப்படங்களுக்கு. பல புகைப்படங்களில் ஒட்ட, நூலகத்தில் அவற்றைத் தேர்ந்தெடு மற்றும் ஒன்றில் வலது-சொடுக்கவும்
develop-repair-search-paste = ஒட்டு
develop-repair-search-paste-hint = இந்த புகைப்படத்தில் கேமரா சென்சாரின் அதே இடங்களைப் பழுதுநீக்கு
develop-status-looking-for-dust = தூசியைத் தேடுகிறது…
develop-status-looking-for-blemishes = களங்கங்களைத் தேடுகிறது…
develop-status-looking-for-red-eyes = சிவப்பு கண்களைத் தேடுகிறது…
develop-status-pasting-repairs = பழுதுநீக்கங்களை ஒட்டுகிறது…
develop-status-no-repairs-to-copy = நகலெடுக்க எதுவும் இல்லை. சிவப்பு கண்கள் வேறு புகைப்படங்களில் வேறு இடத்தில் உள்ளன
# { $count } is the raw number of copied repairs.
develop-status-repairs-copied = { $count ->
    [one] நகலெடுக்கப்பட்டது { $count } பழுதுநீக்கம்
   *[other] நகலெடுக்கப்பட்டன { $count } பழுதுநீக்கங்கள்
}
develop-error-repairs-find = பழுதுநீக்கங்களைக் கண்டுபிடிக்க முடியவில்லை: { $technical-details }
# The search results are complete messages with raw numeric arguments, so a
# cached status renders again in another catalog. { $outside } is the raw
# number of found repairs without a source; the previous English used no noun
# for it, and that stays byte-identical.
develop-status-no-red-eyes-found = சிவப்பு கண்கள் எதுவும் கண்டறியப்படவில்லை
develop-status-no-red-eyes-found-with-outside = சிவப்பு கண்கள் எதுவும் கண்டறியப்படவில்லை. { $outside } இந்த புகைப்படத்தில் பொருந்தவில்லை
develop-status-nothing-new-to-repair = பழுதுநீக்க புதிய எதுவும் இல்லை
develop-status-nothing-new-to-repair-with-outside = பழுதுநீக்க புதிய எதுவும் இல்லை. { $outside } இந்த புகைப்படத்தில் பொருந்தவில்லை
develop-status-repairs-added = { $count ->
    [one] சேர்க்கப்பட்டது { $count } பழுதுநீக்கம்
   *[other] சேர்க்கப்பட்டன { $count } பழுதுநீக்கங்கள்
}
develop-status-repairs-added-with-outside = { $count ->
    [one] சேர்க்கப்பட்டது { $count } பழுதுநீக்கம். { $outside } இந்த புகைப்படத்தில் பொருந்தவில்லை
   *[other] சேர்க்கப்பட்டன { $count } பழுதுநீக்கங்கள். { $outside } இந்த புகைப்படத்தில் பொருந்தவில்லை
}
# { $count } is the raw number of photos to repair.
develop-status-repairing-photos = { $count ->
    [one] பழுதுநீக்குகிறது { $count } புகைப்படம்…
   *[other] பழுதுநீக்குகிறது { $count } புகைப்படங்கள்…
}
# Shared by pasting into the open photo and into library photos.
develop-error-repairs-paste = பழுதுநீக்கங்களை ஒட்ட முடியவில்லை: { $technical-details }
# The copy report for library photos. { $changed } is the raw number of
# changed photos, { $outside } of repairs without a source, { $failed } of
# failed photos. Each combination is a complete message; the previous English
# assembled them from fragments.
develop-status-repairs-pasted = { $changed ->
    [one] பழுதுநீக்கப்பட்டது { $changed } புகைப்படம்
   *[other] பழுதுநீக்கப்பட்டன { $changed } புகைப்படங்கள்
}
develop-status-repairs-pasted-with-outside = { $changed ->
    [one] பழுதுநீக்கப்பட்டது { $changed } புகைப்படம்
   *[other] பழுதுநீக்கப்பட்டன { $changed } புகைப்படங்கள்
}. { $outside ->
    [one] { $outside } பழுதுநீக்கம்
   *[other] { $outside } பழுதுநீக்கங்கள்
}பொருந்தவில்லை
develop-status-repairs-pasted-with-failed = { $changed ->
    [one] பழுதுநீக்கப்பட்டது { $changed } புகைப்படம்
   *[other] பழுதுநீக்கப்பட்டன { $changed } புகைப்படங்கள்
}. { $failed ->
    [one] { $failed } புகைப்படம்
   *[other] { $failed } புகைப்படங்கள்
} தோல்வியடைந்தன
develop-status-repairs-pasted-with-outside-and-failed = { $changed ->
    [one] பழுதுநீக்கப்பட்டது { $changed } புகைப்படம்
   *[other] பழுதுநீக்கப்பட்டன { $changed } புகைப்படங்கள்
}. { $outside ->
    [one] { $outside } பழுதுநீக்கம்
   *[other] { $outside } பழுதுநீக்கங்கள்
}பொருந்தவில்லை. { $failed ->
    [one] { $failed } புகைப்படம்
   *[other] { $failed } புகைப்படங்கள்
} தோல்வியடைந்தன

# The canvas and its zoom. { $kind } is a stable select key ("fit"/"scale");
# { $percent } is the raw numeric readout, formatted in Rust ("{:.0}") so it
# stays byte-identical; the catalog supplies the wording around it.
develop-canvas-zoom = { $kind ->
    [fit] பொருத்து { $percent }%
   *[scale] { $percent }%
}
develop-canvas-zoom-in-hint = பெரிதாக்கு (சுருள் சக்கரம்)
develop-canvas-fit-hint = சாளரத்திற்கு பொருத்து (புகைப்படத்தை இருமுறை சொடுக்கவும்)
develop-canvas-zoom-out-hint = சுருக்கு (சுருள் சக்கரம்)
# The empty canvas reuses develop-no-photo-open for its label.
develop-canvas-choose-in-library = நூலகத்தில் ஒன்றைத் தேர்ந்தெடு

# The focus mode. { $name } is the raw stored filename of the shown photo.
# The separator and wording come from the catalog, not from Rust fragments.
develop-focus-opening = { $name }  ·  திறக்கிறது…
# { $zoom } is the complete zoom message, formatted as a named argument.
develop-focus-zoom = { $name }  ·  { $zoom }
develop-focus-before = முன்பு
develop-focus-before-hint = திருத்தங்கள் இல்லாமல் புகைப்படத்தைக் காட்டு
develop-focus-compare-hint = திருத்தப்படாதது இடது, திருத்தப்பட்டது வலது
# Combined with its shortcut by shortcut-hint, like the toolbar hints.
develop-focus-show-panels = பேனல்களை மீண்டும் காட்டு
# { $hint } is the complete shortcut hint, formatted as a named argument; the
# previous Rust concatenation appended " or Esc" to it.
develop-focus-exit = வெளியேறு
develop-focus-exit-hint = { $hint } அல்லது Esc

# The focus points.
develop-focus-points-name = குவிய புள்ளிகள்
develop-focus-points-hint = கேமரா எங்கே குவித்தது என்று காட்டு
develop-focus-points-unavailable = கேமரா இந்த புகைப்படத்தில் குவிய புள்ளிகளை சேமிக்கவில்லை

# The camera JPEG.
develop-camera-jpeg-name = கேமரா JPEG
develop-camera-jpeg-hint = உங்கள் திருத்தங்கள் இல்லாமல் கேமரா உருவாக்கிய JPEG-ஐக் காட்டு
develop-camera-jpeg-opening = JPEG திறக்கப்படுகிறது…
develop-error-camera-jpeg-cannot-show = JPEG-ஐக் காட்ட முடியாது: { $technical-details }
develop-error-camera-jpeg-show = JPEG-ஐக் காட்ட முடியவில்லை: { $technical-details }

# The loupe. The "100%" corner label is a pure numeric readout and stays raw.
develop-loupe-hint = வேறு பகுதியைப் பார்க்க இழுக்கவும், அல்லது புகைப்படத்தில் சொடுக்கவும்
develop-error-loupe-update = 100% காட்சியைப் புதுப்பிக்க முடியவில்லை: { $technical-details }

# The filmstrip. All counts and dimensions are raw numbers.
develop-filmstrip-empty = நூலகம் புகைப்படங்களைக் காட்டவில்லை
# { $position } is the raw 1-based position, { $count } the raw number of photos.
develop-filmstrip-position = { $position } / { $count }
# { $name } is the raw filename, { $variant } the raw copy number.
develop-filmstrip-variant = { $name }, நகல் { $variant }
# { $cropped } is a stable select key ("cropped"/"neutral"); { $width } and
# { $height } are the raw pixel dimensions.
develop-filmstrip-size = { $cropped ->
    [cropped] { $width } × { $height }, வெட்டப்பட்டது
   *[neutral] { $width } × { $height }
}

# The Develop tool bar. { $tool } is a stable select key of the button name.
# Names with their own messages reuse them: People (develop-people-name),
# Before (develop-focus-before), Compare (library-compare), Undo and Redo
# (library-undo, library-redo).
develop-tool-name = { $tool ->
    [cursor] கர்சர்
    [repair] பழுதுநீக்கம்
    [gray] சாம்பல்
    [brush] தூரிகை
    [linear] நேரியல்
    [radial] ஆர
    [brightness] பிரகாசம்
    [color] வண்ணம்
    [wheel] சக்கரம்
    [subject] பொருள்
    [dodge] ஒளிர்வூட்டு
    [sky] வானம்
   *[filmstrip] ஃபிலிம்ஸ்ட்ரிப்
}
# Plain help messages, combined with their shortcut by shortcut-hint.
develop-tool-cursor-help = அடுக்குகளைத் தேர்ந்தெடு மற்றும் முகமூடி கைப்பிடிகளை இழுக்கவும்
develop-tool-repair-help = தூசி, களங்கங்கள் மற்றும் மெல்லிய கோடுகளை அகற்று
develop-tool-grey-help = வெள்ளை சமநிலையை அமைக்க நடுநிலை சாம்பலாக இருக்க வேண்டிய ஒன்றில் சொடுக்கவும்
develop-tool-dodge-help = ஒளிர்வூட்டல் மற்றும் கருமையாக்கல்: புகைப்படத்தின் பகுதிகளை சிறிது சிறிதாக இலேசாகவோ இருண்டதாகவோ வரையவும்
develop-tool-compare-hint = பிரிவு காட்சி: திருத்தப்படாதது இடது, திருத்தப்பட்டது வலது. பிரிப்பானை இழுக்கவும்
develop-tool-filmstrip-hint = கீழே நூலகத்தின் புகைப்படங்களைக் காட்டு
develop-tool-export-hint = திறந்த புகைப்படத்தை ஏற்றுமதி வரிசையில் சேர்
develop-tool-export-name = ஏற்றுமதி
develop-tool-mask-name = முகமூடி
develop-tool-people-select-label = தேர்ந்தெடு
# Help messages with the mask suffix. { $command } is the raw formatted COMMAND
# modifier; { $shortcut } is the raw formatted key of the action. The bound and
# unbound variants are separate complete messages, so no prelocalized fragment
# is passed into another sentence. The line break after the first line is part
# of the message, byte-identical to the previous Rust "\n".
develop-tool-brush-help = ஒரு அடுக்கு மாற்றும் பகுதியை வரையவும் ({ $shortcut }).
    தேர்ந்தெடுக்கப்பட்ட அடுக்கின் முகமூடியில் சேர்க்கிறது. பின்னணி தேர்ந்தெடுக்கப்பட்டிருந்தால், அது ஒரு அடுக்கை உருவாக்கும் ({ $command }+Z அதை நீக்குகிறது).
develop-tool-brush-help-no-shortcut = ஒரு அடுக்கு மாற்றும் பகுதியை வரையவும்.
    தேர்ந்தெடுக்கப்பட்ட அடுக்கின் முகமூடியில் சேர்க்கிறது. பின்னணி தேர்ந்தெடுக்கப்பட்டிருந்தால், அது ஒரு அடுக்கை உருவாக்கும் ({ $command }+Z அதை நீக்குகிறது).
develop-tool-linear-help = ஒரு பக்கத்திலிருந்து வேறு பக்கத்திற்கு சாய்வுக்காக புகைப்படத்தில் இழுக்கவும்.
    தேர்ந்தெடுக்கப்பட்ட அடுக்கின் முகமூடியில் சேர்க்கிறது. பின்னணி தேர்ந்தெடுக்கப்பட்டிருந்தால், அது ஒரு அடுக்கை உருவாக்கும் ({ $command }+Z அதை நீக்குகிறது).
develop-tool-radial-help = வட்ட சாய்வுக்காக புகைப்படத்தில் இழுக்கவும்.
    தேர்ந்தெடுக்கப்பட்ட அடுக்கின் முகமூடியில் சேர்க்கிறது. பின்னணி தேர்ந்தெடுக்கப்பட்டிருந்தால், அது ஒரு அடுக்கை உருவாக்கும் ({ $command }+Z அதை நீக்குகிறது).
develop-tool-brightness-help = அந்த பிரகாசம் உள்ள அனைத்தையும் தேர்ந்தெடுக்க புகைப்படத்தில் சொடுக்கவும்.
    தேர்ந்தெடுக்கப்பட்ட அடுக்கின் முகமூடியில் சேர்க்கிறது. பின்னணி தேர்ந்தெடுக்கப்பட்டிருந்தால், அது ஒரு அடுக்கை உருவாக்கும் ({ $command }+Z அதை நீக்குகிறது).
develop-tool-color-help = அந்த வண்ணம் உள்ள அனைத்தையும் தேர்ந்தெடுக்க புகைப்படத்தில் சொடுக்கவும்.
    தேர்ந்தெடுக்கப்பட்ட அடுக்கின் முகமூடியில் சேர்க்கிறது. பின்னணி தேர்ந்தெடுக்கப்பட்டிருந்தால், அது ஒரு அடுக்கை உருவாக்கும் ({ $command }+Z அதை நீக்குகிறது).
develop-tool-wheel-help = வண்ண சக்கரத்தில் ஒரு வண்ண வரம்பைத் தேர்ந்தெடு.
    தேர்ந்தெடுக்கப்பட்ட அடுக்கின் முகமூடியில் சேர்க்கிறது. பின்னணி தேர்ந்தெடுக்கப்பட்டிருந்தால், அது ஒரு அடுக்கை உருவாக்கும் ({ $command }+Z அதை நீக்குகிறது).
develop-tool-subject-help = அதைத் தேர்ந்தெடுக்க ஏதாவது ஒன்றைச் சுற்றி ஒரு பெட்டியை வரையவும்.
    தேர்ந்தெடுக்கப்பட்ட அடுக்கின் முகமூடியில் சேர்க்கிறது. பின்னணி தேர்ந்தெடுக்கப்பட்டிருந்தால், அது ஒரு அடுக்கை உருவாக்கும் ({ $command }+Z அதை நீக்குகிறது).
develop-tool-sky-help = அதன் பிரதிபலிப்புகள் இல்லாமல் வானத்தைத் தேர்ந்தெடு.
    தேர்ந்தெடுக்கப்பட்ட அடுக்கின் முகமூடியில் சேர்க்கிறது. பின்னணி தேர்ந்தெடுக்கப்பட்டிருந்தால், அது ஒரு அடுக்கை உருவாக்கும் ({ $command }+Z அதை நீக்குகிறது).
develop-tool-people-help = நபர்களை சீரமை, அல்லது அவற்றின் முடி, தோல், கண்கள் அல்லது வேறு பகுதிகளைத் தேர்ந்தெடு.
    தேர்ந்தெடுப்பது தேர்ந்தெடுக்கப்பட்ட அடுக்கின் முகமூடியில் சேர்க்கிறது. பின்னணி தேர்ந்தெடுக்கப்பட்டிருந்தால், அது ஒரு அடுக்கை உருவாக்கும் ({ $command }+Z அதை நீக்குகிறது).
develop-tool-mask-help = தேர்ந்தெடுக்கப்பட்ட அடுக்கின் முகமூடியை சிவப்பாக வண்ணமாக்கு ({ $shortcut }).
    எந்த மாற்றமும் இல்லாத அடுக்குகள் எப்போதும் அதைக் காட்டும்.
develop-tool-mask-help-no-shortcut = தேர்ந்தெடுக்கப்பட்ட அடுக்கின் முகமூடியை சிவப்பாக வண்ணமாக்கு.
    எந்த மாற்றமும் இல்லாத அடுக்குகள் எப்போதும் அதைக் காட்டும்.

# Print module. Product names, printer names, paper and photo size names,
# units, and symbolic glyphs are not translated.
print-no-photos = அச்சிட நூலகத்தில் புகைப்படங்களைத் தேர்ந்தெடு அல்லது மேம்பாட்டில் ஒன்றைத் திற.
print-photos-not-loaded = தேர்ந்தெடுக்கப்பட்ட புகைப்படங்களை ஏற்ற முடியவில்லை.
print-photos-to-print = அச்சிட வேண்டிய புகைப்படங்கள்:
print-photo-number = புகைப்படம் { $number }
print-save-as-pdf = PDF ஆக சேமி…
print-print = அச்சிடு
print-presets-title = முன்னமைவுகள்
print-my-presets = என் முன்னமைவுகள்
print-save-as-preset = முன்னமைவாக சேமி…
print-save-as-preset-hint = மீண்டும் பயன்படுத்த தற்போதைய அமைப்புகளை சேமி
# { $name } is the raw preset name.
status-print-preset-deleted = "{ $name }" அச்சு முன்னமைவு நீக்கப்பட்டது
error-print-presets-save = முன்னமைவுகளைச் சேமிக்க முடியவில்லை: { $technical-details }
status-print-preset-saved = "{ $name }" அச்சு முன்னமைவு சேமிக்கப்பட்டது
print-preset-new-name = "{ $name }"-இன் புதிய பெயர்
print-preset-name-label = முன்னமைவின் பெயர்
print-preset-name-taken = வேறு முன்னமைவுக்கு இந்தப் பெயர் உள்ளது
status-print-preset-renamed = அச்சு முன்னமைவின் பெயர் "{ $name }" என மாற்றப்பட்டது
print-printer = அச்சுப்பொறி
print-no-printers = அச்சுப்பொறிகள் எதுவும் கண்டறியப்படவில்லை. அதற்குப் பதிலாக PDF ஆக சேமி.
print-choose-printer = ஒரு அச்சுப்பொறியைத் தேர்ந்தெடு
print-printer-default = { $name } (இயல்புநிலை)
print-copies = நகல்கள்:
print-layout = தளவமைப்பு
print-template = வார்ப்புரு
print-layout-template = { $template ->
    [single-image] ஒற்றைப் படம்
    [contact-sheet] தொடர்புத் தாள்
   *[picture-package] படத் தொகுப்பு
}
print-rotate-to-fit = பொருந்த சுழற்று
print-alignment = சீரமைப்பு
print-alignment-value = { $alignment ->
   *[center] மையம்
    [top-left] மேல் இடது
}
# Widget prefixes keep their trailing space inside a string literal.
print-rows-prefix = { "வரிசைகள்: " }
print-columns-prefix = { "நெடுவரிசைகள்: " }
print-spacing-prefix = { "இடைவெளி: " }
print-cells = கலன்கள்:
print-cell-size = { $width }×{ $height } mm
print-add-cell = + கலன் சேர்
print-page = பக்கம்
print-paper = காகிதம்
print-paper-custom = தனிப்பயன்
print-orientation = திசை
print-orientation-value = { $orientation ->
   *[portrait] உருவப்படம்
    [landscape] நிலப்படம்
}
print-margins = ஓரங்கள் (mm):
print-margin-side = { $side ->
    [top] { "T " }
    [right] { "R " }
    [bottom] { "B " }
   *[left] { "L " }
}
print-output = வெளியீடு
print-dpi-prefix = { "DPI: " }
print-sharpening = கூர்மையாக்கல்
print-sharpening-value = { $preset ->
    [none] எதுவுமில்லை
    [print-glossy] அச்சு பளபளப்பு
    [print-matte] அச்சு மேட்
   *[screen] திரை
}
print-sharpening-amount = அளவு
print-nothing-to-preview = முன்னோட்டம் பார்க்க எதுவும் இல்லை.
print-page-of = பக்கம் { $current } / { $total }
print-guides = வழிகாட்டிகள்
print-choose-printer-first = முதலில் ஒரு அச்சுப்பொறியைத் தேர்ந்தெடு.
print-printer-gone = அச்சுப்பொறி இல்லை. வேறு ஒன்றைத் தேர்ந்தெடு.
print-file-filter-pdf = PDF
print-preset-changed-label = { "* " }{ $name }
print-preset-update = தற்போதைய அமைப்புகளுடன் புதுப்பி
print-preset-rename-menu = மறுபெயரிடு…
print-preset-changed-hint = அமைப்புகள் அப்போதிலிருந்து மாறின. முன்னமைவை மீண்டும் பயன்படுத்த சொடுக்கவும்.
print-preset-apply-hint = இந்த முன்னமைவைப் பயன்படுத்த சொடுக்கவும்

# Export module. Format and color space names, paths, and units are not translated.
export-format-dng = DNG (அசலை நகலெடு)
export-format-unknown = தெரியாதது
export-overwrite-policy = { $policy ->
   *[ask] கேள்
    [rename] மறுபெயரிடு
    [skip] தவிர்
    [overwrite] மேலெழுது
}
export-status-wait-finished = தற்போதைய ஏற்றுமதி முடியும் வரை காத்திரு, அல்லது அதை நிறுத்து
export-status-dropped = { $count ->
    [one] { $count } புகைப்படம் முன்பிருந்து, இன்னும் கோப்பு இல்லாமல்: இனி வரிசையில் இல்லை
   *[other] { $count } புகைப்படங்கள் முன்பிருந்து, இன்னும் கோப்பு இல்லாமல்: இனி வரிசையில் இல்லை
}
export-status-preset-missing = திட்டத்தின் ஏற்றுமதி முன்னமைவு "{ $name }" இனி இல்லை
# { $filename } is raw. { $copy-kind } is zero or nonzero and gates the raw
# { $copy } variant number. { $project-kind } is same or different.
export-status-queued = { $filename }{ $copy-kind ->
    [zero] { "" }
   *[nonzero] , நகல் { $copy }
}ஏற்றுமதி வரிசையில் சேர்க்கப்பட்டது: { $count ->
    [one] { $count } புகைப்படம்
   *[other] { $count } புகைப்படங்கள்
}{ $project-kind ->
    [same] { "" }
    [folder] . முதல் புகைப்படத்தின் திட்டம் கோப்புறையையும் வாட்டர்மார்க்கையும் தீர்மானிக்கிறது
   *[different] . முதல் புகைப்படத்தின் திட்டம் வாட்டர்மார்க்கைத் தீர்மானிக்கிறது
}
export-status-queued-already = { $filename }{ $copy-kind ->
    [zero] { "" }
   *[nonzero] , நகல் { $copy }
}ஏற்கனவே ஏற்றுமதி வரிசையில் உள்ளது
export-status-left-over = { $count ->
    [one] { $count } புகைப்படம் கடைசி ஏற்றுமதியிலிருந்து மீதமுள்ளது. மற்றவற்றை ஏற்றுமதி செய்ய வரிசையை அழி
   *[other] { $count } புகைப்படங்கள் கடைசி ஏற்றுமதியிலிருந்து மீதமுள்ளன. மற்றவற்றை ஏற்றுமதி செய்ய வரிசையை அழி
}
export-queue-header = { $count ->
    [one] { $count } புகைப்படம் வரிசையில் உள்ளது
   *[other] { $count } புகைப்படங்கள் வரிசையில் உள்ளன
}
export-queue-clear = அழி
export-queue-empty = வரிசையில் புகைப்படங்கள் இல்லை. மேம்பாடு அல்லது நூலகத்தில் ஏற்றுமதியைத் தேர்ந்தெடு.
export-queue-remove-hint = வரிசையிலிருந்து அகற்று. புகைப்படம் நூலகத்தில் இருக்கும்
export-queue-photo-label-copy = { $filename }, நகல் { $number }
export-action-publish = வெளியிடு…
export-action-export-and-publish = ஏற்றுமதி செய்து வெளியிடு…
export-action-publish-hint = முதலில் காட்சியகம் மற்றும் பார்வையாளர்கள் என்ன செய்யலாம் என்று கேட்கிறது
export-action-not-ready-hint = முதலில் புகைப்படங்களை வரிசைப்படுத்தவும், அவற்றை எங்கே சேமிப்பது என்று தேர்ந்தெடுக்கவும்
export-action-export = ஏற்றுமதி
export-action-export-hint = வரிசையில் உள்ள புகைப்படங்களை ஏற்றுமதி செய்
export-camera-jpeg = RAW+JPEG ஜோடிகளின் கேமரா JPEG
export-camera-jpeg-publish-hint = உங்கள் திருத்தங்கள் இல்லாமல் கேமரா உருவாக்கிய JPEG-ஐ வெளியிடுகிறது
export-camera-jpeg-hint = உங்கள் திருத்தங்கள் இல்லாமல், ஆனால் கீழுள்ள அனைத்து அமைப்புகளுடன் கேமரா உருவாக்கிய JPEG-ஐ ஏற்றுமதி செய்கிறது. மற்ற புகைப்படங்கள் வழக்கம்போல ஏற்றுமதி செய்யப்படும்.
export-camera-jpeg-disabled-hint = அசலின் நகல்கள் எப்போதும் RAW கோப்பு
export-watermark = வாட்டர்மார்க்
export-file = கோப்பு
export-format = வடிவம்
export-quality = தரம்
export-lossless = இழப்பில்லாதது
export-lossless-hint = ஒவ்வொரு பிக்சலையும் அப்படியே வைத்திருக்கிறது. கோப்புகள் மிகப் பெரியவை
export-bit-depth = பிட் ஆழம்
export-bit-depth-value = { $depth ->
    [bits-8] 8 பிட்டுகள்
   *[bits-16] 16 பிட்டுகள்
}
export-hdr-color-space-hint = வண்ண வெளி: Rec. 2020, 10 பிட்டுகள்
export-hdr-jpeg-hint = கோப்பில் வழக்கமான புகைப்படமும் உள்ளது, எனவே அது எங்கேயும் சரியாகத் தோற்றமளிக்கிறது. HDR உள்ள பயன்பாடுகளும் திரைகளும் பிரகாசமான ஒளிர்வுகளைக் காட்டும் (Ultra HDR, ISO 21496-1).
export-hdr-avif-hint = கோப்பில் பிரகாசமான புகைப்படம் மட்டுமே உள்ளது (HDR10). HDR இல்லாத பயன்பாடுகள் அதை மிக இருண்டதாகவோ மிக பிரகாசமானதாகவோ காட்டலாம். JPEG கோப்புகள் எங்கேயும் சரியாகத் தோற்றமளிக்கும்.
export-hdr = HDR: வெள்ளையை விட பிரகாசமான ஒளிர்வுகள்
export-hdr-disabled-hint = முதலில் உங்கள் சொந்த சுயவிவரத்திற்குப் பதிலாக ஒரு வண்ண வெளியைத் தேர்ந்தெடு
export-color-space = வண்ண வெளி
export-profile = சுயவிவரம்…
export-profile-hint = RGB அல்லது CMYK-க்கு ஒரு ICC கோப்பைப் பயன்படுத்து, எடுத்துக்காட்டாக உங்கள் அச்சகத்தின்.
export-intent = நோக்கம்
export-intent-hint = அச்சிட முடியாத வண்ணங்களுக்கு என்ன நடக்கும். உணர்வுசார் அனைத்து வண்ணங்களையும் அவற்றுக்கு இடம் செய்ய சுருக்குகிறது, மேலும் சார்பு வண்ணவியல் அவற்றை மட்டும் வெட்டுகிறது. அட்டவணைகள் இல்லாத சுயவிவரங்கள் எப்போதும் இரண்டாவதைச் செய்யும்.
export-status-cmyk-profile = இந்த சுயவிவரம் CMYK-க்காக உள்ளது. இது JPEG மற்றும் TIFF கோப்புகளுடன் வேலை செய்கிறது
error-export-profile = சுயவிவரத்தைப் பயன்படுத்த முடியாது: { $technical-details }
export-size = அளவு
export-resize = அளவை மாற்று
export-enlarge-hint = தேர்ந்தெடுக்கப்பட்ட அளவை விட சிறிய புகைப்படங்களுக்கு இந்த கணினியில் உள்ள ஒரு நெட்வொர்க்கிலிருந்து புதிய விவரங்கள் கிடைக்கும், அகலத்தின் நான்கு மடங்கு வரை. வரைகலை அட்டையுடன் ஒவ்வொரு புகைப்படத்திற்கும் வினாடிகள் ஆகும், இல்லாமல் நிமிடங்கள் ஆகும்
export-enlarge-no-size = புகைப்படங்களைப் பெரிதாக்க ஒரு அளவைத் தேர்ந்தெடு
export-sharpen-for = இதற்காக கூர்மையாக்கு
export-sharpen-preset = { $preset ->
    [off] அணை
    [screen] திரை
    [print-glossy] அச்சு பளபளப்பு
   *[print-matte] அச்சு மேட்
}
export-amount = அளவு
export-metadata = மெட்டாடேட்டா
export-metadata-copy-hint = அசலின் நகல் தனிப்பயன் புலங்கள் மற்றும் இருப்பிடம் உட்பட அதன் அனைத்து மெட்டாடேட்டாவையும் வைத்திருக்கும். ஏற்றுமதி மெட்டாடேட்டா தேர்வுகள் பயன்படுத்தப்படாது.
error-export-metadata-fields = தனிப்பயன் மெட்டாடேட்டா புலங்களைப் பட்டியலிட முடியவில்லை: { $technical-details }
export-metadata-include = சேர்
export-metadata-choice = { $choice ->
   *[all] அனைத்தும்
    [none] எதுவுமில்லை
    [custom] தனிப்பயன்
}
export-metadata-camera = கேமரா, வெளிப்பாடு மற்றும் தேதி
export-metadata-location = இருப்பிடம் (GPS)
export-metadata-description = தலைப்பு மற்றும் விளக்கம்
export-metadata-comments = கருத்துகள்
export-metadata-copyright = பதிப்புரிமை மற்றும் உருவாக்குநர்
export-metadata-keywords = திறவுச்சொற்கள்
export-metadata-rating = மதிப்பீடு மற்றும் வண்ண லேபிள்
export-metadata-edits = Lumenark-இன் திருத்தங்கள்
export-metadata-edits-hint = நீங்கள் புகைப்படத்தை எப்படி திருத்தினீர்கள் என்று மற்றவர்கள் பார்க்கலாம்
export-metadata-custom-fields = தனிப்பயன் மெட்டாடேட்டா புலங்கள்
export-metadata-no-custom-fields = இன்னும் தனிப்பயன் புலங்கள் இல்லை. அமைப்புகளில், மெட்டாடேட்டா பக்கத்தில் அவற்றை சேர்க்கலாம்.
export-metadata-select-all = அனைத்தையும் தேர்ந்தெடு
export-metadata-select-none = எதையும் தேர்ந்தெடுக்காதே
export-watermark-copy-hint = அசலின் நகலுக்கு வாட்டர்மார்க் இல்லை.
export-watermark-project-hint = இந்த புகைப்படங்களின் திட்டத்திற்கு அதன் சொந்த வாட்டர்மார்க் உள்ளது, அது அதற்குப் பதிலாக பயன்படுத்தப்படும்.
export-save-to = சேமிக்கும் இடம்
export-destination = { $destination ->
    [folder] ஒரு கோப்புறை
    [library-folders] நூலகத்தில் உள்ளதைப் போன்ற கோப்புறைகள்
   *[originals] அசல்களுக்கு அருகில்
}
export-destination-library-folders-hint = ஒவ்வொரு புகைப்படமும் தேர்ந்தெடுக்கப்பட்ட கோப்புறைக்குள் அதன் மெய்நிகர் கோப்புறை போன்ற ஒரு கோப்புறைக்குச் செல்லும். பல மெய்நிகர் கோப்புறைகளில் உள்ள புகைப்படம் ஒருமுறை ஏற்றுமதி செய்யப்படும்.
export-destination-originals-hint = ஒவ்வொரு புகைப்படமும் அதன் அசலின் கோப்புறைக்குச் செல்லும். அங்கே உள்ள கோப்புகள் ஒருபோதும் மாற்றப்படாது.
export-if-file-exists = கோப்பு இருந்தால்
export-folder = கோப்புறை
export-choose-folder = தேர்ந்தெடு…
export-no-folder-chosen = கோப்புறை எதுவும் தேர்ந்தெடுக்கப்படவில்லை
export-only-for-project = இந்த புகைப்படங்களுக்கு மட்டும், ஏனென்றால் அவற்றின் திட்டத்திற்கு வட்டில் அதன் சொந்த கோப்புறை உள்ளது.
# { $kind } is full, long-edge, width, height, or percent. { $pixels } and
# { $percent } are raw numbers; the unused one is 0.
export-resize-label = { $kind ->
    [full] முழு தெளிவுத்திறன்
    [long-edge] நீண்ட விளிம்பு { $pixels } px
    [width] அகலம் { $pixels } px
    [height] உயரம் { $pixels } px
   *[percent] அளவில் { $percent }%
}
export-own-size-long-edge = நீண்ட விளிம்பு…
export-own-size-width = அகலம்…
export-own-size-height = உயரம்…
export-own-size-percent = சதவீதம்…
export-resize-drag-hint-enlarged = ஒரு எண்ணை உள்ளிட சொடுக்கவும், அல்லது இழுக்கவும். சிறிய புகைப்படங்கள் AI உடன் பெரிதாக்கப்படும்
export-resize-drag-hint-not-enlarged = ஒரு எண்ணை உள்ளிட சொடுக்கவும், அல்லது இழுக்கவும். சிறிய புகைப்படங்கள் பெரிதாக்கப்படாது

# Export run: photo states, progress, summaries, and errors. Paths and stored
# failure reasons are raw data and are not translated.
export-state-waiting = காத்திருக்கிறது
export-state-not-exported = ஏற்றுமதி செய்யப்படவில்லை
export-state-stopped-hint = ஏற்றுமதி நிறுத்தப்பட்டது
export-state-exporting = ஏற்றுமதி செய்கிறது…
export-state-exported = ஏற்றுமதி செய்யப்பட்டது
export-state-skipped-hint = கோப்பு உள்ளது: { $path }
export-state-skipped = தவிர்க்கப்பட்டது
export-state-failed = தோல்வியடைந்தது
export-status-exported-file = ஏற்றுமதி செய்யப்பட்டது: { $path }
export-status-skipped-file = ஏற்றுமதி செய்யப்படவில்லை, கோப்பு உள்ளது: { $path }
# { $start } is stopped or finished. Each *-kind is zero or nonzero and gates
# its raw count argument.
export-status-summary = { $start ->
    [stopped] ஏற்றுமதி நிறுத்தப்பட்டது
   *[finished] ஏற்றுமதி முடிந்தது
}: { $written } ஏற்றுமதி செய்யப்பட்டன{ $skipped-kind ->
    [zero] { "" }
   *[nonzero] , { $skipped } தவிர்க்கப்பட்டன
}{ $failed-kind ->
    [zero] { "" }
   *[nonzero] , { $failed } தோல்வியடைந்தன
}{ $remaining-kind ->
    [zero] { "" }
   *[nonzero] , { $remaining } ஏற்றுமதி செய்யப்படவில்லை
}
export-progress-photos = { $done } / { $total }
export-progress-enlarging = { $done } / { $total }, பெரிதாக்குகிறது { $percent }%
error-export-failed = ஏற்றுமதி தோல்வியடைந்தது: { $technical-details }
error-export-folder-missing = ஏற்றுமதி தோல்வியடைந்தது: { $path } கோப்புறை கண்டறியப்படவில்லை. அதன் இயக்கியை இணைக்கவும் அல்லது வேறு ஒன்றைத் தேர்ந்தெடுக்கவும்
export-status-exporting = { $count ->
    [one] ஏற்றுமதி செய்கிறது { $count } புகைப்படம்…
   *[other] ஏற்றுமதி செய்கிறது { $count } புகைப்படங்கள்…
}
export-stopping = நிறுத்துகிறது…
export-stop = ஏற்றுமதியை நிறுத்து
export-show = காட்டு
export-continue = ஏற்றுமதியைத் தொடர்
export-continue-hint = மீதமுள்ளவற்றை அதே அமைப்புகள் மற்றும் பெயர்களுடன் ஏற்றுமதி செய்
export-left-to-export = { $count ->
    [one] { $count } புகைப்படம் ஏற்றுமதி செய்ய மீதமுள்ளது
   *[other] { $count } புகைப்படங்கள் ஏற்றுமதி செய்ய மீதமுள்ளன
}
error-export-queue-save = ஏற்றுமதி வரிசையை வைக்க முடியவில்லை: { $technical-details }
export-stopping-after-current = தற்போதைய புகைப்படத்திற்குப் பிறகு நிறுத்துகிறது…
export-cancel-hint = தற்போதைய புகைப்படத்திற்குப் பிறகு, அல்லது அது பெரிதாக்கப்படும்போது நிறுத்து. ஏற்கனவே ஏற்றுமதி செய்யப்பட்ட கோப்புகள் இருக்கும்
export-retry-failed = தோல்வியடைந்த { $count } ஐ மீண்டும் முயற்சிக்கவும்
export-retry-remaining = மீதமுள்ள { $count } ஐ ஏற்றுமதி செய்
export-retry-hint = முடிந்த புகைப்படங்களை விட்டுவிடுகிறது. மேலே உள்ள அமைப்புகளைப் பயன்படுத்துகிறது

# Export presets. Preset names, watermark text, and folder paths are raw data.
export-preset-summary-camera-jpeg = RAW+JPEG ஜோடிகளின் JPEG
export-preset-summary-enlarges = சிறிய புகைப்படங்கள் AI உடன் பெரிதாக்கப்படும்
export-preset-summary-watermark = வாட்டர்மார்க்: { $text }
export-preset-summary-destination = { $destination ->
    [folder] சேமிக்கும் இடம்: ஒரு கோப்புறை
    [library-folders] சேமிக்கும் இடம்: நூலகத்தில் உள்ளதைப் போன்ற கோப்புறைகள்
   *[originals] சேமிக்கும் இடம்: அசல்களுக்கு அருகில்
}
export-preset-summary-folder = கோப்புறை: { $folder }
# Service-owned built-in Export presets use stable owner-side kinds. The raw
# persisted names and descriptions are not these display messages.
export-builtin-preset-name = { $preset ->
    [original] அசல்
    [instagram] Instagram
    [web] வலை
    [web-webp] வலை (WebP)
    [print] அச்சு
    [print-jpeg] அச்சு (JPEG)
    [email] மின்னஞ்சல்
   *[dng-archive] DNG (காப்பகம்)
}
export-builtin-preset-description = { $preset ->
    [original] முழு தெளிவுத்திறன், குறைந்தபட்ச சுருக்கம்
    [instagram] 1080px JPEG, சமூக ஊடகங்களுக்கு உகந்தது
    [web] வலை காட்சியகங்களுக்கு 2048px JPEG
    [web-webp] நவீன உலாவிகளுக்கு 2048px WebP
    [print] Adobe RGB-இல் முழு தெளிவுத்திறன் 16-பிட் TIFF
    [print-jpeg] Adobe RGB-இல் முழு தெளிவுத்திறன் JPEG q95
    [email] பகிர 1024px JPEG
   *[dng-archive] அசல் RAW கோப்பை DNG ஆக நகலெடு
}
export-presets-title = முன்னமைவுகள்
export-my-presets = என் முன்னமைவுகள்
export-no-presets = இன்னும் எதுவும் இல்லை. வலதுபுறம் உள்ள அமைப்புகளைத் தேர்ந்தெடு மற்றும் அவற்றை சேமி.
export-save-as-preset = முன்னமைவாக சேமி…
export-save-as-preset-hint = மீண்டும் பயன்படுத்த வலதுபுறம் உள்ள அமைப்புகளை சேமி
status-export-preset-deleted = "{ $name }" ஏற்றுமதி முன்னமைவு நீக்கப்பட்டது
error-export-presets-save = முன்னமைவுகளைச் சேமிக்க முடியவில்லை: { $technical-details }
status-export-preset-saved = "{ $name }" ஏற்றுமதி முன்னமைவு சேமிக்கப்பட்டது
export-preset-new-name = "{ $name }"-இன் புதிய பெயர்
export-preset-name-label = முன்னமைவின் பெயர்
export-preset-destination-hover = { $destination ->
    [folder] ஒரு கோப்புறை
    [library-folders] நூலகத்தில் உள்ளதைப் போன்ற கோப்புறைகள்
   *[originals] அசல்களுக்கு அருகில்
}: { $folder }
export-preset-include-destination = சேமிக்கும் இடத்தைச் சேர்
export-preset-name-taken = வேறு முன்னமைவுக்கு இந்தப் பெயர் உள்ளது
status-export-preset-renamed = ஏற்றுமதி முன்னமைவின் பெயர் "{ $name }" என மாற்றப்பட்டது
error-export-preset-rename = முன்னமைவை மறுபெயரிட முடியவில்லை: { $technical-details }
export-preset-update = தற்போதைய அமைப்புகளுடன் புதுப்பி
export-preset-rename-menu = மறுபெயரிடு…
export-preset-changed-label = { "* " }{ $name }
export-preset-changed-hint = அமைப்புகள் அப்போதிலிருந்து மாறின. முன்னமைவை மீண்டும் பயன்படுத்த சொடுக்கவும்.

# Galleries and publishing. Gallery names, Hub addresses, links, dates, and
# watermark text are raw data and are not translated.
gallery-link-end = { $end ->
    [week] 7 நாட்களில்
    [month] 30 நாட்களில்
    [three-months] 90 நாட்களில்
    [year] ஒரு ஆண்டில்
   *[date] ஒரு தேதியில்
}
gallery-visitors-may = பார்வையாளர்கள் செய்யலாம்
gallery-rights = { $rights ->
   *[view] பார்
    [comment] கருத்து
    [comment-and-rate] கருத்து மற்றும் மதிப்பீடு
}
gallery-rights-view-hint = புகைப்படங்களைப் பார்க்கலாம். யாரும் அவற்றைத் திருத்த முடியாது.
gallery-rights-comment-hint = புகைப்படங்களைப் பார்க்கலாம் மற்றும் கருத்துகள் எழுதலாம். யாரும் அவற்றைத் திருத்த முடியாது.
gallery-rights-comment-and-rate-hint = புகைப்படங்களைப் பார்க்கலாம், கருத்துகள் எழுதலாம், மற்றும் நட்சத்திரங்கள் மற்றும் வண்ண குறியீடுகள் கொடுக்கலாம். யாரும் அவற்றைத் திருத்த முடியாது.
gallery-bring-back = Lumenark-க்குள் திரும்பக் கொண்டுவா
gallery-bring-back-comments = கருத்துகள்
gallery-bring-back-comments-disabled = பார்வையாளர்கள் கருத்து கூற முடியாது
gallery-bring-back-ratings = நட்சத்திரங்கள் மற்றும் வண்ணங்கள்
gallery-bring-back-ratings-disabled = பார்வையாளர்கள் மதிப்பிட முடியாது
gallery-link-ends = இணைப்பு முடிகிறது
# The order of year, month, and day must stay.
gallery-date-hint = YYYY-MM-DD
gallery-date-invalid = எதிர்காலத்தில் ஒரு நாளை உள்ளிடு, எடுத்துக்காட்டாக 2027-01-31
gallery-publish-heading = { $count ->
    [one] வெளியிடு { $count } புகைப்படம்
   *[other] வெளியிடு { $count } புகைப்படங்கள்
}
gallery-watermark-value = “{ $text }”
gallery-watermark-none = எதுவுமில்லை. பார்வையாளர்கள் வாட்டர்மார்க் இல்லாமல் படங்களை பதிவிறக்கலாம்
gallery-publish = வெளியிடு
gallery-publish-disabled-hint = முதலில் ஒரு பெயரையும் இணைப்பின் முடிவையும் உள்ளிடு
gallery-section = காட்சியகம்
gallery-new-gallery = புதிய காட்சியகம்
gallery-name = பெயர்
gallery-name-hint = பார்வையாளர்கள் அதைப் பார்க்கிறார்கள்
gallery-send-with = புகைப்படங்களுடன் அனுப்பு
gallery-send-with-hint = மற்ற அனைத்தும் இந்த கணினியில் இருக்கும். இதை பிறகு மாற்ற முடியாது.
gallery-metadata-title = தலைப்பு
gallery-metadata-caption = விளக்கம்
gallery-metadata-capture-time = பதிவு நேரம்
gallery-metadata-camera = கேமரா மற்றும் வெளிப்பாடு
gallery-metadata-copyright = உருவாக்குநர் மற்றும் பதிப்புரிமை
gallery-metadata-copyright-hint = படங்களுக்குள். காட்சியகம் அதைக் காட்டாது
gallery-metadata-location = இருப்பிடம்
gallery-metadata-location-hint = புகைப்படங்கள் எங்கே எடுக்கப்பட்டன என்று பார்வையாளர்கள் பார்க்கலாம்
# { $rights } is a stable key: view, comment, or comment-and-rate. { $end } is
# the raw formatted end date.
gallery-existing-terms = பார்வையாளர்கள் செய்யலாம்: { $rights ->
    [view] பார்
    [comment] கருத்து
   *[comment-and-rate] கருத்து மற்றும் மதிப்பீடு
}. இணைப்பு { $end } இல் முடிகிறது.
gallery-existing-location-shown = இந்த காட்சியகம் அதன் புகைப்படங்களின் இருப்பிடத்தைக் காட்டுகிறது.
gallery-existing-location-not-shown = இந்த காட்சியகம் அதன் புகைப்படங்களின் இருப்பிடத்தைக் காட்டாது.
gallery-existing-photos-hint = இந்த காட்சியகத்தில் ஏற்கனவே உள்ள புகைப்படங்கள் அவற்றின் புதிய படத்தைப் பெற்று கருத்துகளை வைத்திருக்கும். தலைப்புகள் மற்றும் பிற மெட்டாடேட்டா வெளியிடப்பட்டபடியே இருக்கும்.
gallery-estimate-now = புகைப்படங்கள் அனுப்பப்படும்போது நீங்கள் வேலையைத் தொடரலாம்.
gallery-estimate-minutes = { $minutes ->
    [one] Hub-க்கு கோரிக்கைகளின் வழக்கமான வரம்பு இருந்தால் இதற்கு சுமார் ஒரு நிமிடம் ஆகும். நீங்கள் வேலையைத் தொடரலாம், மற்றும் Lumenark-ஐ மூடலாம். அடுத்த தொடக்கத்தில் இது தொடரும்.
   *[other] Hub-க்கு கோரிக்கைகளின் வழக்கமான வரம்பு இருந்தால் இதற்கு சுமார் { $minutes } நிமிடங்கள் ஆகும். நீங்கள் வேலையைத் தொடரலாம், மற்றும் Lumenark-ஐ மூடலாம். அடுத்த தொடக்கத்தில் இது தொடரும்.
}
gallery-export-to = ஏற்றுமதி செய்யும் இடம்
gallery-export-to-choice = { $choice ->
   *[files] கோப்புகள்
    [gallery] காட்சியகம்
    [both] இரண்டும்
}
gallery-show-galleries = காட்சியகங்களைக் காட்டு
gallery-pictures = காட்சியகப் படங்கள்
gallery-colors-hint = வண்ணங்கள் sRGB. அசல்கள் ஒருபோதும் காட்சியகத்திற்கு அனுப்பப்படாது.
gallery-status-watermark-location = வாட்டர்மார்க் வலதுபுறம் உள்ள ஏற்றுமதி தொகுதியில் உள்ளது
error-gallery-edits-save = திருத்தங்களைச் சேமிக்க முடியாது என்பதால் புகைப்படங்கள் வெளியிடப்படவில்லை: { $technical-details }
gallery-status-connect-hub = முதலில் ஒரு Lumenark Hub-உடன் இணை
error-gallery-publish = புகைப்படங்கள் வெளியிடப்படவில்லை: { $technical-details }
status-gallery-added = { $count ->
    [one] { $count } புகைப்படம்
   *[other] { $count } புகைப்படங்கள்
}“{ $name }” காட்சியகத்தில் சேர்க்கப்பட்டன

# Gallery window. Dates and server addresses are raw data.
gallery-state-publishing = { $count ->
    [one] வெளியிடுகிறது, { $count } புகைப்படம் மீதமுள்ளது
   *[other] வெளியிடுகிறது, { $count } புகைப்படங்கள் மீதமுள்ளன
}
gallery-state-not-finished = முடியவில்லை
gallery-state-ended = இணைப்பு முடிக்கப்பட்டது
gallery-state-link-ended-on = இணைப்பு { $end } இல் முடிந்தது
gallery-state-link-works-until = இணைப்பு { $end } வரை வேலை செய்யும்
# { $photos } and { $feedback } are raw counts. { $rights } is a stable key:
# view, comment, or comment-and-rate. { $feedback-kind } is zero or nonzero.
gallery-row-summary = { $photos ->
    [one] { $photos } புகைப்படம்
   *[other] { $photos } புகைப்படங்கள்
} · பார்வையாளர்கள் செய்யலாம்: { $rights ->
    [view] பார்
    [comment] கருத்து
   *[comment-and-rate] கருத்து மற்றும் மதிப்பீடு
}{ $feedback-kind ->
    [zero] { "" }
   *[nonzero] { " · " }{ $feedback ->
        [one] ஒரு கருத்து அல்லது மதிப்பீடு
       *[other] { $feedback } கருத்துகள் மற்றும் மதிப்பீடுகள்
    }
}
gallery-copy-link = இணைப்பை நகலெடு
gallery-open = திற
gallery-stop-publishing = வெளியிடுவதை நிறுத்து
gallery-continue = தொடர்
gallery-change-terms = மாற்று…
gallery-change-terms-hint = பார்வையாளர்கள் என்ன செய்யலாம், மற்றும் இணைப்பு எப்போது முடிகிறது
gallery-change-terms-disabled-hint = இணைப்பு உள்ள பிறகு சாத்தியம்
gallery-end-link = இணைப்பை முடி…
gallery-give-up = விட்டுவிடு…
gallery-hide-photos = புகைப்படங்களை மறை
gallery-photos = புகைப்படங்கள்
gallery-retry-failed = தோல்வியடைந்த { $count } ஐ மீண்டும் முயற்சிக்கவும்
gallery-retry-hint = தற்போதைய திருத்தங்களைப் பயன்படுத்துகிறது
gallery-take-out = வெளியே எடு…
gallery-take-out-disabled-hint = முதலில் வெளியிடுவதை நிறுத்து
gallery-status-ended = காட்சியகம் முடிக்கப்பட்டது. பார்வையாளர்கள் அதை இனி திறக்க முடியாது
error-gallery-store-change = காட்சியகத்தின் மாற்றத்தைச் சேமிக்க முடியவில்லை: { $technical-details }
gallery-window-title = காட்சியகங்கள்
gallery-no-galleries = இன்னும் காட்சியகங்கள் இல்லை.
gallery-no-galleries-hint = புகைப்படங்களை வெளியிட ஏற்றுமதி தொகுதியில் “காட்சியகம்” என்பதைத் தேர்ந்தெடு.
gallery-on-server = { $server } இல்
gallery-other-computers = வேறு கணினிகளிலிருந்து
gallery-other-computers-hint = அவற்றின் பெயர்கள், இணைப்புகள் மற்றும் புகைப்படங்கள் அங்கே மட்டும் தெரியும்.
gallery-share-dates = { $created } இல் உருவாக்கப்பட்டது, { $ends } இல் முடிகிறது
gallery-question-end-title = “{ $name }” ஐ முடிக்கவா?
gallery-question-end-body = பார்வையாளர்கள் காட்சியகத்தை இனி திறக்க முடியாது. இதை செயல்தவிர்க்க முடியாது, ஆனால் புதிய இணைப்புடன் புகைப்படங்களை மீண்டும் வெளியிடலாம்.
gallery-question-end-accept = முடி
gallery-question-end-share-title = இந்த இணைப்பை முடிக்கவா?
gallery-question-end-share-body = பார்வையாளர்கள் காட்சியகத்தை இனி திறக்க முடியாது. இதை செயல்தவிர்க்க முடியாது.
gallery-question-end-share-accept = இணைப்பை முடி
gallery-question-take-out-title = இந்த புகைப்படத்தை காட்சியகத்திலிருந்து வெளியே எடுக்கவா?
gallery-question-take-out-body = பார்வையாளர்கள் அதை இனி பார்க்க மாட்டார்கள். புகைப்படம் உங்கள் நூலகத்தில் இருக்கும்.
gallery-question-take-out-accept = வெளியே எடு
gallery-change-title = காட்சியகத்தை மாற்று

# Publishing notices, progress, and errors. Gallery names and Hub reasons are
# raw data.
publishing-notice-published = “{ $name }” வெளியிடப்பட்டது
publishing-notice-not-finished = “{ $name }” முடியவில்லை
error-galleries-read = காட்சியகங்களைப் படிக்க முடியவில்லை: { $technical-details }
error-gallery-read = ஒரு காட்சியகத்தைப் படிக்க முடியவில்லை: { $technical-details }
error-publishing-failed = வெளியிடுதல் தோல்வியடைந்தது: { $technical-details }
error-publishing-stop = வெளியிடுவதை நிறுத்த முடியவில்லை: { $technical-details }
error-publishing-pause-backup = காப்புப்பிரதியின் காட்சியகங்களை இடைநிறுத்த முடியவில்லை: { $technical-details }
publishing-stop-hint = பட்டியில் “காட்சியகங்கள்” என்பதன் கீழ் பிறகு தொடரலாம்
publishing-progress = { $done } / { $total }
publishing-continues-in = { $seconds } வி இல் தொடர்கிறது
publishing-publishing = வெளியிடுகிறது
publishing-hide-message = இந்த செய்தியை மறை

# Shared shell controls and Settings child pages in this increment.
action-reset = மறுஅமை
action-export = ஏற்றுமதி…
action-import = இறக்குமதி…
# { $name } is the freshly rendered section title, not a cached fragment.
section-reset-hint = { $name } இல் உள்ள மாற்றங்களை செயல்தவிர்
settings-name-label = பெயர்

# Appearance and theme settings. Theme names, paths, and file values are raw data.
theme-title = தீம்
theme-save-as = ஆக சேமி…
theme-save-as-hint = தற்போதைய தோற்றத்தை ஒரு பெயரின்கீழ் சேமி
# { $name } is the raw built-in or user theme name.
theme-reset-hint = “{ $name }” க்குத் திரும்பு
theme-update = புதுப்பி
# { $name } is the raw built-in or user theme name.
theme-update-hint = தற்போதைய தோற்றத்தை “{ $name }” இல் சேமி
theme-rename = மறுபெயரிடு…
theme-delete-hint = தற்போதைய தோற்றம் இருக்கும்
theme-export-hint = தற்போதைய தோற்றத்தை வேறு கணினிக்கான கோப்பாக சேமி
theme-import-hint = ஒரு கோப்பிலிருந்து தீமைச் சேர், அதைப் பயன்படுத்து
theme-name-hint = பெயர்
theme-save-anyway = எப்படியும் சேமி
theme-name-disabled-hint = வேறு தீம் இல்லாத ஒரு பெயரைத் தேர்ந்தெடு
theme-faint-warning = ⚠ சில உரை எளிதாகப் படிக்க மிக மங்கலாக உள்ளது. கீழுள்ள பட்டியலைப் பார்.
# { $name } is the raw built-in or user theme name.
status-theme-saved = “{ $name }” தீம் சேமிக்கப்பட்டது
# { $name } is the raw new theme name.
status-theme-renamed = தீமின் பெயர் “{ $name }” என மாற்றப்பட்டது
# { $name } is the raw deleted theme name.
status-theme-deleted = “{ $name }” தீம் நீக்கப்பட்டது
error-themes-save = தீம்களைச் சேமிக்க முடியவில்லை: { $technical-details }
# { $path } is the raw export destination.
status-theme-exported = { $path } க்கு ஏற்றுமதி செய்யப்பட்டது
error-theme-export = தீமை ஏற்றுமதி செய்ய முடியவில்லை: { $technical-details }
error-theme-import = தீமை இறக்குமதி செய்ய முடியவில்லை: { $technical-details }
# { $name } is the raw imported theme name.
status-theme-imported = “{ $name }” தீம் இறக்குமதி செய்யப்பட்டது
theme-file-filter = தீம்கள்
theme-accent-color = சிறப்பு வண்ணம்
theme-choose-color-hint = எந்த வண்ணத்தையும் தேர்ந்தெடு
theme-other-color = மற்றது
theme-around-photo = புகைப்படத்தைச் சுற்றி
theme-around-photo-hint = சாம்பல் மட்டும், ஏனென்றால் ஒரு சாயல் வண்ணங்களை நீங்கள் எப்படிப் பார்க்கிறீர்கள் என்பதை மாற்றும்
theme-spacing = இடைவெளி
# { $density } is a stable select key, not display text.
theme-density = { $density ->
    [comfortable] வசதியான
   *[compact] சுருக்கமான
}
theme-text-size = உரை அளவு
# { $size } is the raw base-10 percentage, without locale-specific grouping.
theme-text-size-value = { $size } %
# { $key } is the technical platform modifier token.
theme-text-size-shortcut = அல்லது { $key } ஐ +, −, அல்லது 0 உடன் அழுத்து
theme-legibility = படிக்கும் தன்மை
# { $ratio } is pre-rounded by the app to preserve the legacy display exactly.
theme-contrast-ratio = { $ratio } க்கு 1
theme-contrast-good = நல்லது
theme-contrast-too-faint = ⚠ மிக மங்கலானது
theme-contrast-minimum = முரண் குறைந்தது 4.5 க்கு 1 ஆக இருக்க வேண்டும்.
# { $accent } is a stable service descriptor key, not display text.
theme-accent-name = { $accent ->
    [orange] ஆரஞ்சு
    [yellow] மஞ்சள்
    [green] பச்சை
    [teal] டீல்
    [blue] நீலம்
    [violet] வயலட்
   *[pink] இளஞ்சிவப்பு
}
# { $gray } is a stable app descriptor key, not display text.
theme-gray-name = { $gray ->
    [black] கருப்பு
    [near-black] கிட்டத்தட்ட கருப்பு
    [dark-gray] இருண்ட சாம்பல்
    [middle-gray] நடு சாம்பல்
    [light-gray] இலேசான சாம்பல்
   *[white] வெள்ளை
}
# { $contrast } is a stable service descriptor key, not display text.
theme-contrast-name = { $contrast ->
    [text-on-panels] பேனல்களில் உரை
    [secondary-text-on-panels] பேனல்களில் இரண்டாம் உரை
    [accent-on-panels] பேனல்களில் சிறப்பு வண்ணம்
   *[text-on-accent] சிறப்பு வண்ணத்தில் உரை
}

# Custom metadata fields and templates. Names, namespaces, and values are raw data.
custom-fields-description = வாடிக்கையாளர் அல்லது பணி எண் போன்ற வேறு இடம் இல்லாத தகவலுக்கான புலங்கள். நூலகத்தில் புகைப்படங்களுக்கு அருகில் அவற்றை நிரப்பு. அவை XMP துணைக்கோப்புகளிலும், அனைத்து மெட்டாடேட்டாவுடன் ஏற்றுமதிகளிலும் ஒரு பகுதியாகும்.
custom-fields-library-unavailable = நூலகம் கிடைக்கவில்லை.
custom-field-new-name-hint = புதிய புலத்தின் பெயர்
custom-field-delete-hint = இந்த புலத்தை நீக்கு
custom-field-delete-disabled-hint = புகைப்படங்கள் அல்லது வார்ப்புருக்கள் இந்த புலத்தைப் பயன்படுத்துகின்றன, அல்லது ஒருமுறை பயன்படுத்தின. நீங்கள் அதை மறுபெயரிட மட்டுமே முடியும்.
custom-field-not-used = பயன்படுத்தப்படவில்லை
# { $source } is the raw field namespace.
custom-field-not-used-from-source = பயன்படுத்தப்படவில்லை, { $source } இலிருந்து
# { $count } is numeric and { $source } is the raw field namespace.
custom-field-used-from-source = { $count ->
    [one] { $count } புகைப்படம்
   *[other] { $count } புகைப்படங்கள்
}, { $source } இலிருந்து
# { $id } is the raw stable custom-field identifier in a diagnostic.
error-custom-field-not-found = தனிப்பயன் புலம் பட்டியலில் கண்டறியப்படவில்லை: { $id }
# { $id } is the raw stable custom-field identifier in a diagnostic.
error-custom-field-in-use = தனிப்பயன் புலம் இன்னும் மதிப்புகள் அல்லது வார்ப்புருக்களால் பயன்படுத்தப்படுகிறது: { $id }
# { $id } is the raw stable custom-template identifier in a diagnostic.
error-custom-template-not-found = தனிப்பயன் மெட்டாடேட்டா வார்ப்புரு பட்டியலில் கண்டறியப்படவில்லை: { $id }
# { $name } is the raw conflicting custom-metadata name.
error-custom-metadata-name-exists = தனிப்பயன் மெட்டாடேட்டா பெயர் { $name } இங்கே ஏற்கனவே பயன்படுத்தப்பட்டுள்ளது
# Raw inner diagnostic from the structured invalid-metadata variant.
error-custom-metadata-invalid = செல்லாத தனிப்பயன் மெட்டாடேட்டா: { $technical-details }
# Compatibility for an unstructured error; the complete value is raw details.
error-custom-metadata-raw = { $technical-details }
custom-templates-description = அடிக்கடி ஒன்றாக இருக்கும் உரைகள், அதாவது ஒரு வாடிக்கையாளருக்கானவை போன்றவை. நூலகத்தில் புகைப்படங்களுக்கு அருகில், அல்லது புகைப்படங்களை இறக்குமதி செய்யும்போது ஒரு வார்ப்புருவைப் பயன்படுத்து. இது ஒரு மதிப்பை ஒருபோதும் மாற்றாது.
custom-templates-add-field-first = முதலில் ஒரு தனிப்பயன் புலத்தைச் சேர்.
custom-template-name-hint = வாடிக்கையாளர் X
custom-template-value-hint = நிரப்பப்படவில்லை
custom-template-save = வார்ப்புருவை சேமி
custom-template-save-disabled-hint = ஒரு பெயரையும், குறைந்தது ஒரு புலத்திற்கான உரையையும் உள்ளிடு
custom-template-edit = திருத்து…
custom-template-edit-hint = இந்த வார்ப்புருவை மாற்று. புகைப்படங்கள் அவற்றின் மதிப்புகளை வைத்திருக்கும்
custom-template-delete-hint = இந்த வார்ப்புருவை நீக்கு. புகைப்படங்கள் அவற்றின் மதிப்புகளை வைத்திருக்கும்
custom-template-new = புதிய வார்ப்புரு…

# Collaboration name editing. The persisted fallback attribution stays raw.
collaboration-name-description = புதிய கருத்துகள் கையொப்பமிடப்படும் காட்சி பெயர். இதை மாற்றுவது இருக்கும் கருத்துகளை மாற்றாது. பெயர் இந்த பயனர் மற்றும் கணினிக்கு உள்ளூர்; அமைப்புகள் சுயவிவரங்களும் ஏற்றுமதி செய்யப்பட்ட சுயவிவர கோப்புகளும் அதைக் கொண்டிருக்காது. நீங்கள் ஒரு Lumenark Hub-உடன் இணைத்தால், மற்றவர்கள் அங்கே இந்தப் பெயரைப் பார்ப்பார்கள்.
collaboration-name-title = புதிய கருத்துகளுக்கான பெயர்
collaboration-save-name = பெயரை சேமி
collaboration-reset-os-name = OS பெயருக்கு மறுஅமை
collaboration-reset-os-name-hint = இந்த கணினியின் பயனர் கணக்கின் பெயரை மீண்டும் பயன்படுத்து
status-collaboration-name-os = பெயர் மீண்டும் OS கணக்கு பெயர்
status-collaboration-name-saved = ஒத்துழைப்பு பெயர் சேமிக்கப்பட்டது
collaboration-name-error-empty = செல்லாத கருத்து: ஒரு கருத்து ஆசிரியர் காலியாக இருக்க முடியாது
# { $max } is the raw Unicode-scalar limit from the core validation rule.
collaboration-name-error-too-long = செல்லாத கருத்து: ஒரு கருத்து ஆசிரியர் { $max } எழுத்துகளை மீற முடியாது
collaboration-name-error-control = செல்லாத கருத்து: ஒரு கருத்து ஆசிரியர் ஆதரிக்கப்படாத கட்டுப்பாட்டு எழுத்தைக் கொண்டுள்ளது

# Shortcut settings. Action/category/context arguments are stable select keys.
# { $action } is a stable ShortcutAction key, never a translated label.
shortcut-action-name = { $action ->
    [undo] செயல்தவிர்
    [redo] மீண்டும் செய்
    [copy-adjustments] சரிசெய்தல்களை நகலெடு
    [paste-adjustments] சரிசெய்தல்களை ஒட்டு
    [new-layer] புதிய அடுக்கு
    [group-layers] அடுக்குகளை குழுவாக்கு
    [ungroup-layers] அடுக்குகளின் குழுவை நீக்கு
    [duplicate-layer] அடுக்கை நகலெடு
    [toggle-layer] அடுக்கைக் காட்டு அல்லது மறை
    [brush-size-down] தூரிகை அளவு கீழே
    [brush-size-up] தூரிகை அளவு மேலே
    [previous-photo] முந்தைய புகைப்படம்
    [next-photo] அடுத்த புகைப்படம்
    [show-before] முன்பைக் காட்டு
    [toggle-compare] முன்பு மற்றும் பின்பை ஒப்பிடு
    [toggle-filmstrip] ஃபிலிம்ஸ்ட்ரிப்
    [toggle-mask-overlay] முகமூடி மேலடுக்கு
    [toggle-focus-points] குவிய புள்ளிகள்
    [show-camera-jpeg] கேமரா JPEG
    [toggle-focus-mode] கவன முறை
    [toggle-second-window] இரண்டாவது சாளரம்
    [tool-cursor] கர்சர் கருவி
    [tool-crop] வெட்டு கருவி
    [tool-brush] தூரிகை கருவி
    [tool-dodge-burn] ஒளிர்வூட்டல் மற்றும் கருமையாக்கல்
    [tool-repair] பழுதுநீக்க கருவி
    [tool-grey] நடுநிலை சாம்பலைத் தேர்ந்தெடு
    [show-grid] கட்டம்
    [show-loupe] லூப்
    [compare-photos] இரண்டு புகைப்படங்களை ஒப்பிடு
    [select-all] அனைத்து புகைப்படங்களையும் தேர்ந்தெடு
    [open-photo] புகைப்படத்தைத் திற
    [rating-0] மதிப்பீடு: நட்சத்திரங்கள் இல்லை
    [rating-1] மதிப்பீடு: 1 நட்சத்திரம்
    [rating-2] மதிப்பீடு: 2 நட்சத்திரங்கள்
    [rating-3] மதிப்பீடு: 3 நட்சத்திரங்கள்
    [rating-4] மதிப்பீடு: 4 நட்சத்திரங்கள்
    [rating-5] மதிப்பீடு: 5 நட்சத்திரங்கள்
    [flag-pick] கொடி: தேர்வு
    [flag-reject] கொடி: நிராகரி
    [flag-none] கொடி: எதுவும் இல்லை
    [label-red] லேபிள்: சிவப்பு
    [label-orange] லேபிள்: ஆரஞ்சு
    [label-yellow] லேபிள்: மஞ்சள்
    [label-green] லேபிள்: பச்சை
    [label-blue] லேபிள்: நீலம்
    [label-purple] லேபிள்: ஊதா
    [label-magenta] லேபிள்: மெஜந்தா
    [capture] கேமராவுடன் ஒரு புகைப்படம் எடு
    [delete] நீக்கு (அடுக்கு, பழுதுநீக்கம் அல்லது புகைப்படம்)
    [cancel] ரத்துசெய் அல்லது மூடு
    [import] புகைப்படங்களை இறக்குமதி செய்
    [export] புகைப்படங்களை ஏற்றுமதி செய்
   *[settings] அமைப்புகள்
}
# { $category } is a stable ShortcutCategory key, never a translated label.
shortcut-category-name = { $category ->
    [general] பொது
    [library] நூலகம்
    [rating-flags-labels] மதிப்பீடு, கொடிகள் மற்றும் லேபிள்கள்
    [edit] திருத்து
    [tools] கருவிகள்
    [layers] அடுக்குகள்
   *[view] காட்சி
}
# { $context } is a stable shortcut-context key.
shortcut-context = { $context ->
    [library] நூலகத்தில்
    [develop] மேம்பாட்டில்
   *[everywhere] { "" }
}
shortcut-search = தேடு
shortcut-reset-all = அனைத்தையும் மறுஅமை
shortcut-export-hint = குறுக்குவழிகளை வேறு கணினிக்கான கோப்பாக சேமி
shortcut-same-key-hint = அதே விசை நூலகத்திலும் மேம்பாட்டிலும் வெவ்வேறு விஷயங்களைச் செய்யலாம்.
shortcut-nothing-found = எதுவும் கண்டறியப்படவில்லை
shortcut-press-key = ஒரு விசையை அழுத்து…
shortcut-no-key = விசை இல்லை
shortcut-no-binding = எதுவுமில்லை
shortcut-choose-key-hint = வேறு விசையைத் தேர்ந்தெடுக்க சொடுக்கவும்
# { $names } is rendered on demand from neutral actions by complete list messages.
shortcut-conflict-also-used = { $names } க்கும் பயன்படுத்தப்படுகிறது
# { $binding } is a technical key token; { $names } is a freshly rendered list.
shortcut-conflict-description = { $binding } ஏற்கனவே { $names } க்குப் பயன்படுத்தப்படுகிறது.
# { $names } is rendered on demand from neutral actions by complete list messages.
shortcut-conflict-take-hint = அப்படியானால் { $names } க்கு விசை இல்லை
# { $action } is the freshly rendered action label.
shortcut-conflict-take = “{ $action }” க்குப் பயன்படுத்து
shortcut-choose-another-key = வேறு விசையைத் தேர்ந்தெடு
# One quoted action name; { $name } is freshly rendered, not cached.
shortcut-list-one = “{ $name }”
# Two quoted action names; both values are freshly rendered, not cached.
shortcut-list-two = “{ $first }” மற்றும் “{ $second }”
# A complete recursive list message; { $rest } is rendered on demand, not cached.
shortcut-list-many = “{ $first }” மற்றும் { $rest }
shortcut-file-filter = விசைப்பலகை குறுக்குவழிகள்
# { $path } is the raw export destination.
status-shortcuts-exported = { $path } க்கு ஏற்றுமதி செய்யப்பட்டது
error-shortcuts-export = குறுக்குவழிகளை ஏற்றுமதி செய்ய முடியவில்லை: { $technical-details }
status-shortcuts-imported = குறுக்குவழிகள் இறக்குமதி செய்யப்பட்டன
error-shortcuts-import = குறுக்குவழிகளை இறக்குமதி செய்ய முடியவில்லை: { $technical-details }

# Screen colors on the Settings Color page. Color-space names (sRGB, Display
# P3, Adobe RGB), ICC file names, physical screen names, and screen IDs are
# raw technical values and never translated. { $kind } is a stable app-side key.
settings-screen-colors-automatic = தானியங்கி
settings-screen-colors-hint = உங்கள் திரை காட்டக்கூடிய வண்ணங்கள்
settings-screen-colors-profile-button = சுயவிவரம்…
settings-screen-colors-profile-hint = அளவீடு செய்யப்பட்ட திரையின் சுயவிவரத்தைப் பயன்படுத்து (ICC கோப்பு)
settings-screen-colors-each-screen = ஒவ்வொரு திரைக்கும் அதன் சொந்த தேர்வு உள்ளது. மற்றொன்றுக்கு, முதலில் Lumenark-இன் சாளரத்தை அங்கே நகர்த்து.
settings-screen-colors-note = { $kind ->
    [from-display-p3] macOS உங்கள் ஒவ்வொரு திரைக்கும் வண்ணங்களை மாற்றுகிறது, எனவே தேர்ந்தெடுக்க எதுவும் இல்லை. அவை Display P3-இல் கிடைக்கும், இது sRGB-ஐ விட அதிக வண்ணங்களைக் கொண்டுள்ளது.
    [from-srgb-macos] macOS உங்கள் ஒவ்வொரு திரைக்கும் வண்ணங்களை மாற்றுகிறது, எனவே தேர்ந்தெடுக்க எதுவும் இல்லை.
    [from-srgb] இந்த திரைக்கு HDR அல்லது தானியங்கி வண்ண மேலாண்மை இயக்கத்தில் உள்ளது, எனவே Windows வண்ணங்களை மாற்றுகிறது. இரண்டும் அணைக்கப்படும்போது உங்கள் சொந்த தேர்வு மீண்டும் பயன்படுத்தப்படும்.
    [own-choice] இது உங்கள் சொந்த தேர்வு, கணினியில் என்ன அமைக்கப்பட்டிருந்தாலும்.
    [probably-from-srgb] உங்கள் டெஸ்க்டாப் திரைக்கு வண்ணங்களை மாற்றுகிறது மற்றும் sRGB-ஐ எதிர்பார்க்கிறது. உங்களுடையது அவ்வாறு செய்யாது என்று தெரிந்தால் மட்டுமே வேறு ஒன்றைத் தேர்ந்தெடு.
    [no-profile] கணினியில் இந்த திரைக்கு வண்ண சுயவிவரம் எதுவும் அமைக்கப்படவில்லை, எனவே sRGB பயன்படுத்தப்படுகிறது.
    [unusable] கணினியில் அமைக்கப்பட்ட வண்ண சுயவிவரத்தைப் பயன்படுத்த முடியாது, எனவே sRGB பயன்படுத்தப்படுகிறது.
   *[system-profile] கணினியில் இந்த திரைக்கு அமைக்கப்பட்ட வண்ண சுயவிவரம் பயன்படுத்தப்படுகிறது.
}

# High dynamic range of a window. "HDR", "nits", "DisplayHDR 600", and version
# numbers are technical tokens. { $kind } is a stable app-side key; { $peak }
# is the raw base-10 brightness in nits; { $headroom } is pre-rounded by the
# app to preserve the legacy display exactly.
screens-hdr-button-name = HDR
screens-hdr-show-highlights = வெள்ளையை விட பிரகாசமான ஒளிர்வுகளைக் காட்டு
screens-hdr-problem = { $kind ->
    [no-brighter] இந்த திரை வெள்ளையை விட பிரகாசமான எதையும் காட்டாது.
    [off-windows] இந்த திரைக்கு HDR இல்லை, அல்லது இது Windows அமைப்புகளில், System > Display-இன் கீழ் அணைக்கப்பட்டுள்ளது.
    [needs-wayland] Linux-இல் இதற்கு Wayland உள்ள டெஸ்க்டாப் தேவை, எடுத்துக்காட்டாக GNOME 48 அல்லது KDE Plasma 6.3 மற்றும் அதற்குப் பிறகு.
    [desktop-unsupported] உங்கள் டெஸ்க்டாப் இதை ஆதரிக்கவில்லை. இதற்கு GNOME 48 அல்லது KDE Plasma 6.3 மற்றும் அதற்குப் பிறகு தேவை.
    [driver-too-old] இந்த திரைக்கு HDR அணைக்கப்பட்டுள்ளது, அல்லது வரைகலை அட்டையின் இயக்கி மிகப் பழையது. இதற்கு Mesa 25.1 மற்றும் அதற்குப் பிறகு, அல்லது NVIDIA-இன் சமீபத்திய ஒன்று தேவை.
   *[off-system] கணினி அமைப்புகளில், Displays-இன் கீழ் HDR அணைக்கப்பட்டுள்ளது, அல்லது திரைக்கு அது இல்லை.
}
screens-hdr-peak-label = திரையின் பிரகாசமான ஒளிர்வுகள்
screens-hdr-peak-unknown = தெரியாதது
screens-hdr-peak-nits = { $peak } nits
screens-hdr-peak-hint = உங்கள் டெஸ்க்டாப் இதைச் சொல்லாது. இது திரையின் தொழில்நுட்ப தரவில் உள்ளது, எடுத்துக்காட்டாக DisplayHDR 600-க்கு 600.
screens-hdr-headroom-note = ஒளிர்வுகள் வெள்ளையை விட { $headroom } மடங்கு வரை பிரகாசமானவை. சாஃப்ட் ப்ரூஃப்கள், சிறுபடங்கள் மற்றும் சாதாரண திரைகளுக்கான கோப்புகளுக்கு பிரகாசமான ஒளிர்வுகள் இல்லை.

# The color profile of a screen. { $technical-details } is the raw, untranslated
# diagnostic of the image or operating-system library.
error-screen-color-profile = திரையின் வண்ண சுயவிவரத்தைப் பயன்படுத்த முடியாது: { $technical-details }

# The screen of the second window. Screen names, connectors, and pixel sizes
# are raw values; the app owns only their presentation. { $screen } is the raw
# label of a screen, { $name } and { $connector } its raw name and connector,
# and { $width }/{ $height } raw pixel counts without locale grouping.
screens-second-screen-desktop = டெஸ்க்டாப் அதை எங்கே இடுகிறது
screens-second-screen-missing = { $screen }, இணைக்கப்படவில்லை
screens-second-screen-label = { $name } ({ $connector })
screens-second-screen-size = { $screen }, { $width } × { $height }
screens-second-screen-hint = திறக்கும்போது சாளரம் இந்த திரையை நிரப்புகிறது
status-second-screen-disconnected = இரண்டாவது சாளரத்தின் திரை துண்டிக்கப்பட்டது

# The second window. The button label reuses library-second-window and the
# empty canvas reuses develop-no-photo-open. The product name in the titles is
# not translated; { $filename } is the raw file name of the open photo, and
# { $technical-details } a raw, untranslated diagnostic. The dash in the titles
# is an en dash with a space on each side, as before.
screens-second-window-button-hint = வேறு திரிக்கான சாளரத்தில் புகைப்படத்தைக் காட்டு
screens-second-window-title-photo = { $filename } – Lumenark
screens-second-window-title-no-photo = இரண்டாவது சாளரம் – Lumenark
error-second-window-update = இரண்டாவது சாளரத்தைப் புதுப்பிக்க முடியவில்லை: { $technical-details }
screens-second-window-full-screen-hint = சட்டம் இல்லாமல்
screens-second-window-full-screen = முழுத் திரை
screens-second-window-leave-full-screen = முழுத் திரையை விடு

# Pen pressure and the Settings Pen page. { $use } is a stable PressureUse
# key; the services crate keeps only its neutral English name, and the app
# maps the key to this message at its boundary. Device and tablet names stay
# raw.
pen-pressure-use = { $use ->
    [nothing] எதுவுமில்லை
    [size] அளவு
    [strength] வலிமை
   *[both] அளவு மற்றும் வலிமை
}
pen-pressure-use-hint = பேனாவை கடினமாக அழுத்தும்போது என்ன மாறுகிறது. முடிந்த கோடுகள் அப்படியே இருக்கும்.
pen-settings-brush-title = தூரிகை
pen-settings-pressure-changes = அழுத்த மாற்றங்கள்
pen-settings-feel = உணர்வு
pen-settings-feel-soft = மென்மையான
pen-settings-feel-firm = கடினமான
pen-settings-feel-hint = எவ்வளவு கடினமாக அழுத்த வேண்டும். நடுவுக்கு இருமுறை சொடுக்கவும்.
pen-settings-smallest-size = மிகச் சிறிய அளவு
pen-settings-smallest-size-hint = மிக இலேசான அழுத்தத்துடன் தூரிகையின் அளவு
pen-settings-smallest-size-disabled = அழுத்தம் அளவை மாற்றாது
pen-settings-smallest-strength = மிகச் சிறிய வலிமை
pen-settings-smallest-strength-hint = மிக இலேசான அழுத்தத்துடன் தூரிகையின் வலிமை
pen-settings-smallest-strength-disabled = அழுத்தம் வலிமையை மாற்றாது
pen-settings-smooth-strokes = மென்மையான கோடுகள்
pen-settings-smooth-strokes-hint = நடுக்கமான கையை சீராக்குகிறது. கோடு பிறகு பேனாவைப் பின்பற்றுகிறது.
pen-settings-try-title = பேனாவை முயற்சிக்கவும்
pen-settings-second-window-title = இரண்டாவது சாளரம்
pen-settings-touch-title = தொடு
pen-settings-fingers-move = விரல்கள் புகைப்படத்தை நகர்த்தி பெரிதாக்கும்
pen-settings-fingers-move-hint = இல்லையெனில், அவை வரையும். பேனா பயன்படுத்தப்படும்போது உள்ளங்கை புறக்கணிக்கப்படும்.
pen-settings-found-tablets-title = கண்டறியப்பட்ட டேப்லெட்டுகள்
pen-settings-tablet-keys-title = டேப்லெட்டின் விசைகள் மற்றும் டயல்

# The tablets and the current pen state. { $platform } is a stable key:
# windows, macos, or other. Device names are raw. { $capabilities } is a
# stable key of the reported capability set, in the fixed order pressure,
# tilt, eraser. { $button } is a stable PenButton key. The held-button
# messages are complete, so Rust never joins translated fragments; there are
# at most three buttons.
pen-no-tablets-help = { $platform ->
    [windows] டேப்லெட்டுகள் எதுவும் கண்டறியப்படவில்லை. Windows-இல் பேனாக்கள் மவுஸ் போல வேலை செய்யும்; அழுத்தத்திற்கு டேப்லெட் டிரைவரில் "Windows Ink" தேவை.
    [macos] டேப்லெட்டுகள் எதுவும் கண்டறியப்படவில்லை. macOS-இல், Lumenark இன்னும் பேனாக்களைப் படிக்க முடியாது; அவை மவுஸ் போல வேலை செய்யும்.
   *[other] டேப்லெட்டுகள் எதுவும் கண்டறியப்படவில்லை. Wayland-இல், டெஸ்க்டாப் டேப்லெட் நெறிமுறையை ஆதரிக்க வேண்டும். X11-இல், பேனாக்கள் மவுஸ் போல வேலை செய்யும். டெஸ்க்டாப் அதன் அமைப்புகளில் டேப்லெட்டைக் காட்டாவிட்டால், டிரைவர் பேனாவை மவுஸாகக் காட்டலாம்.
}
pen-device-capabilities = { $capabilities ->
    [none] திறனங்கள் எதுவும் அறிவிக்கப்படவில்லை
    [pressure] அழுத்தம்
    [tilt] சாய்வு
    [eraser] அழிப்பான்
    [pressure-tilt] அழுத்தம், சாய்வு
    [pressure-eraser] அழுத்தம், அழிப்பான்
    [tilt-eraser] சாய்வு, அழிப்பான்
   *[pressure-tilt-eraser] அழுத்தம், சாய்வு, அழிப்பான்
}
pen-now-label = இப்போது பேனா:
pen-now-away = தூரத்தில்
pen-now-tip = முனை
pen-now-eraser = அழிப்பான்
pen-button-name = { $button ->
    [tip] முனை
    [lower] கீழ் பொத்தான்
   *[upper] மேல் பொத்தான்
}
pen-now-buttons-one = ({ $first })
pen-now-buttons-two = ({ $first }, { $second })
pen-now-buttons-three = ({ $first }, { $second }, { $third })

# The field to try the pen. { $percent } is pre-formatted in Rust to preserve
# the legacy display exactly, without locale grouping. { $platform } is a
# stable key: windows, macos, or other.
pen-trial-draw-here = இங்கே வரையவும். புகைப்படம் மாறாது.
pen-trial-clear = அழி
pen-trial-pressure = அழுத்தம் { $percent } %
pen-trial-no-pressure = அழுத்தம் எதுவும் கண்டறியப்படவில்லை
pen-no-pressure-help = { $platform ->
    [windows] இது ஒரு மவுஸ், அல்லது அழுத்தம் இல்லாத பேனா. பேனாவுக்கு, டேப்லெட் டிரைவரின் அமைப்புகளில் "Windows Ink" ஐ இயக்கு.
    [macos] macOS-இல், Lumenark இன்னும் பேனாக்களின் அழுத்தத்தைப் படிக்க முடியாது.
   *[other] இது ஒரு மவுஸ், அல்லது அழுத்தம் இல்லாத பேனா. Lumenark Wayland-இல் அழுத்தத்தைப் படிக்கிறது, இன்னும் X11-இல் இல்லை. டெஸ்க்டாப் அதன் அமைப்புகளில் டேப்லெட்டைக் காட்டாவிட்டால், டிரைவர் பேனாவை மவுஸாகக் காட்டலாம்.
}

# The tablet toolbar of the second window. { $tools } is a stable TabletTools
# key. The repair, undo, redo, and full-screen hints reuse
# develop-tool-repair-help, library-undo, library-redo, and
# screens-second-window-full-screen (same concept and exact English).
pen-tablet-tools = { $tools ->
    [with-pen] அங்கே பேனா பயன்படுத்தப்படும்போது
    [always] எப்போதும்
   *[never] ஒருபோதும் இல்லை
}
pen-tablet-move-photo-hint = புகைப்படத்தை நகர்த்து
pen-tablet-brush-hint = அடுக்கின் முகமூடியை வரையவும்
pen-tablet-erase-hint = முகமூடியில் இருந்து அழி
pen-tablet-slider-size = அளவு
pen-tablet-slider-strength = வலிமை
pen-tablet-mask-hint = தேர்ந்தெடுக்கப்பட்ட அடுக்கின் முகமூடியை சிவப்பாக வண்ணமாக்கு

# The second-window settings on the Pen page. Screen names stay raw.
pen-second-window-description = அதே புகைப்படத்தைக் காட்டுகிறது, திரையுடன் கூடிய டேப்லெட் அல்லது வேறு ஒன்றுக்கு. டெஸ்க்டாப் முக்கிய திரையை நீட்டிக்க வேண்டும், பிரதிபலிக்கக் கூடாது.
pen-second-window-screen = திரை
pen-second-window-tools = கருவிகள்
pen-second-window-tools-hint = இரண்டாவது சாளரத்தில் தூரிகை, அழிப்பான் மற்றும் பழுதுநீக்கம்
pen-second-window-side-label = கருவிகளின் பக்கம்
pen-second-window-side-left = இடது
pen-second-window-side-right = வலது
pen-second-window-open-with-app = திரை இணைக்கப்பட்டிருந்தால் பயன்பாட்டுடன் அதைத் திற
pen-second-window-open-with-app-disabled = முதலில் ஒரு திரையைத் தேர்ந்தெடு
pen-second-window-show-pen = முக்கிய சாளரத்திலும் பேனாவைக் காட்டு
pen-second-window-main-follows = முக்கிய சாளரம் புகைப்படத்தின் அதே பகுதியைக் காட்டுகிறது
pen-second-window-main-follows-hint = இரண்டாவது சாளரத்தில் பெரிதாக்குவதும் நகர்த்துவதும் முக்கிய சாளரத்திலும் அதையே செய்கிறது
pen-second-window-close = இரண்டாவது சாளரத்தை மூடு
pen-second-window-open = இரண்டாவது சாளரத்தைத் திற

# The keys and dials of a tablet. Tablet names are raw and stay the
# serialization keys; only their display labels are app-owned. { $use } is a
# stable DialUse key. { $platform } is a stable key: linux or other. { $kind }
# is a stable DialKind key: dial, ring, or strip. { $number } is pre-formatted
# in Rust to preserve the legacy display exactly.
pen-dial-use = { $use ->
    [nothing] எதுவுமில்லை
    [brush-size] தூரிகை அளவு
    [brush-strength] தூரிகை வலிமை
    [zoom] பெரிதாக்கு
    [photos] அடுத்த மற்றும் முந்தைய புகைப்படம்
   *[history] மீண்டும் செய் மற்றும் செயல்தவிர்
}
pen-no-keys-help = { $platform ->
    [linux] டெஸ்க்டாப் விசைகள் அல்லது டயல் எதுவும் அறிவிக்கவில்லை. அது அறிந்த டேப்லெட்டுகளுக்கு Wayland-இல் அவ்வாறு செய்கிறது, அதன் அமைப்புகளில் அவற்றுக்கு வேறு பயன்பாடு இல்லாத வரை. ஒரு டிரைவர் அவற்றுக்கு விசைப்பலகை குறுக்குவழிகளை அனுப்பினால், டிரைவரில் இவற்றைத் தேர்ந்தெடு, மற்றும் இங்கே அவற்றைத் தேடு அல்லது மாற்று:
   *[other] இந்த கணினியில், டேப்லெட்டின் டிரைவர் அதன் விசைகள் மற்றும் டயலுக்கு விசைப்பலகை குறுக்குவழிகளை அனுப்புகிறது. டிரைவரில் இவற்றைத் தேர்ந்தெடு, மற்றும் இங்கே அவற்றைத் தேடு அல்லது மாற்று:
}
pen-tablet-keys-shortcuts-button = குறுக்குவழிகள்…
pen-tablet-keys-hint = இங்கே கண்டறிய ஒரு விசையை அழுத்து அல்லது டயலை திருப்பு. இதற்கிடையில், அவை வேறெதையும் செய்யாது.
pen-tablet-fallback-name = டேப்லெட்
pen-dial-kind-name = { $kind ->
    [dial] டயல்
    [ring] வளையம்
   *[strip] பட்டை
}
pen-dial-kind-name-numbered = { $kind ->
    [dial] டயல் { $number }
    [ring] வளையம் { $number }
   *[strip] பட்டை { $number }
}
pen-key-name = விசை { $number }
pen-key-action-nothing = எதுவுமில்லை

# AI capabilities and provider settings. Display keys are stable app-side
# values and are deliberately different from routing/serde keys. Product names,
# endpoints, model names, and provider origins remain raw values.
ai-capability-name = { $capability ->
    [denoise] இரைச்சல் நீக்கம்
    [sharpen] கூர்மையாக்கு
    [super-resolution] மீ உயர் தெளிவுத்திறன்
    [subject-masking] பொருள் முகமூடி
    [sky-masking] வான முகமூடி
    [background-masking] பின்னணி முகமூடி
    [auto-tagging] தானியங்கு குறிச்சொல்
    [culling-assist] தேர்வு உதவி
    [content-aware-remove] உள்ளடக்க-அறிந்த நீக்கம்
    [natural-language-edit] இயற்கை மொழி திருத்து
   *[other] { $capability }
}
ai-feature-suggest-keywords = திறவுச்சொற்களைப் பரிந்துரை
ai-provider-choice = { $provider ->
    [ollama-local] Ollama உடன்
    [mistral-cloud] Mistral AI உடன் ☁
    [claude-cloud] Anthropic Claude உடன் ☁
    [openai-compatible] வேறு சேவையகத்துடன் (OpenAI-இணக்கமானது) ☁
   *[other] { $provider }
}
ai-provider-off = அணை
ai-settings-empty-hint = பரிந்துரைக்கப்பட்ட திறவுச்சொற்கள் நூலகத்தில் “திறவுச்சொற்களைப் பரிந்துரை” உடன் சேர்க்கப்படும்.
ai-introduction-ollama = Ollama என்பது உங்கள் கணினியில் AI மாதிரிகளை இயக்கும் இலவச பயன்பாடு. ollama.com-இலிருந்து அதை நிறுவவும், பிறகு புகைப்படங்களைப் பார்க்கக்கூடிய ஒரு மாதிரி, எடுத்துக்காட்டாக llava.
ai-introduction-mistral = பிரான்சில் உள்ள நிறுவனமான Mistral AI-இல் ஒரு கணக்கும், console.mistral.ai-இலிருந்து ஒரு API விசையும் தேவை. Mistral AI ஒவ்வொரு புகைப்படத்திற்கும் உங்களிடம் கட்டணம் வசூலிக்கலாம்.
ai-introduction-anthropic = அமெரிக்காவில் உள்ள நிறுவனமான Anthropic-இல் ஒரு கணக்கும், platform.claude.com-இலிருந்து ஒரு API விசையும் தேவை. Anthropic ஒவ்வொரு புகைப்படத்திற்கும் உங்களிடம் கட்டணம் வசூலிக்கிறது. claude-haiku-5-5 மாதிரி இயல்புநிலையை விட மிகக் குறைவான விலை.
ai-introduction-openai-compatible = OpenAI மற்றும் பல மற்ற வழங்குநர்கள், மேலும் LM Studio போன்ற உங்கள் சொந்த கணினிக்கான நிரல்களும். பெரும்பாலான வழங்குநர்களுக்கு API விசை தேவை, மேலும் ஒவ்வொரு புகைப்படத்திற்கும் உங்களிடம் கட்டணம் வசூலிக்கின்றனர்.
ai-settings-address = முகவரி
ai-settings-model = மாதிரி
ai-settings-endpoint-hint = https://api.openai.com/v1 போல
ai-settings-model-hint = புகைப்படங்களைப் பார்க்கக்கூடிய ஒரு மாதிரி
ai-permission-local = புகைப்படங்கள் இந்த கணினியில் இருக்கும்.
ai-permission-remote = ☁ புகைப்படங்கள் { $server } க்கு அனுப்பப்படுகின்றன
ai-permission-explanation = நீங்கள் திறவுச்சொற்களைக் கேட்டால், அல்லது கீழே நீங்கள் அனுமதிக்கும் உதவியாளர் இருந்தால் மட்டும். அவை இருப்பிடம் மற்றும் பிற மெட்டாடேட்டா இல்லாத குறைக்கப்பட்ட நகல்கள். வழங்குநர் அவற்றை எவ்வளவு காலம் வைத்திருக்கும் என்று தீர்மானிக்கிறது.
ai-permission-allow = அங்கே புகைப்படங்களை அனுப்ப அனுமதி
ai-permission-assistants = உதவியாளர்களும் அங்கே புகைப்படங்களை அனுப்பலாம்
ai-permission-assistants-hint = உதவியாளர்கள் என்பதன் கீழ் நீங்கள் இணைத்த உதவியாளர்களுக்கு. அவை புகைப்படங்களைத் தேர்ந்தெடுக்கின்றன, மேலும் வழங்குநர் ஒவ்வொன்றிற்கும் உங்களிடம் கட்டணம் வசூலிக்கலாம்
ai-api-key-label = API விசை
ai-api-key-temporary = ✔ Lumenark-ஐ மூடும் வரை வைக்கப்படும்
ai-api-key-keychain = ✔ இந்த கணினியின் விசைக்கொத்தில்
ai-api-key-remove = விசையை அகற்று
ai-api-key-save = விசையை சேமி
ai-check-connection = இணைப்பைச் சரிபார்
ai-check-no-photo-hint = புகைப்படம் எதுவும் அனுப்பாது
# Complete health presentation. App-owned health prose is selected by stable
# keys; raw fallback diagnostics, model names, statuses, and installed-model
# lists remain named raw values. The healthy branch owns the check and space.
ai-check-health = { $works-kind ->
    [healthy] { "✔ " }
   *[unavailable] { "" }
}{ $health-kind ->
    [ready] மாதிரி { $model } ஐப் பயன்படுத்த தயாராக உள்ளது
    [reachable-unknown] { $provider } ஐ அடைய முடியும், ஆனால் அதற்கு { $model } உள்ளதா என்று சொல்லவில்லை
    [model-missing] { $provider } க்கு { $model } மாதிரி இல்லை
    [model-cannot-see] { $model } மாதிரியால் புகைப்படங்களைப் பார்க்க முடியாது
    [ollama-status] Ollama நிலை { $status } ஐத் திருப்பியது
    [ollama-missing] Ollama-வுக்கு { $model } மாதிரி இல்லை. உடன் நிறுவவும்: ollama pull { $model }{"\u000A"}நிறுவப்பட்ட மாதிரிகள்: { $installed-kind ->
        [none] எதுவுமில்லை
       *[present] { $installed }
    }
   *[raw] { $technical-details }
}
ai-choose-provider-first = முதலில் அமைப்புகளில் திறவுச்சொற்களை எப்படிப் பரிந்துரைப்பது என்று தேர்ந்தெடு
ai-allow-photos-first = முதலில் அமைப்புகளில் வழங்குநருக்கு புகைப்படங்களை அனுப்ப அனுமதி
ai-no-catalog-open = பட்டியல் எதுவும் திறக்கப்படவில்லை
# The problem is rendered from its own stable source on every rebuild.
ai-keywords-provider-error = திறவுச்சொற்களைப் பரிந்துரைக்க முடியாது: { $problem-kind ->
    [none] { "" }
   *[present] { $problem }
}
ai-key-remove-failed = API விசையை விசைக்கொத்திலிருந்து நீக்க முடியவில்லை: { $kind ->
    [missing] API விசை இந்த கணினியில் இல்லை. அமைப்புகளில் அதை மீண்டும் உள்ளிடு
    [locked] இந்த கணினியின் விசைக்கொத்து பூட்டப்பட்டுள்ளது அல்லது கிடைக்கவில்லை
    [not-working] இந்த கணினியின் விசைக்கொத்து வேலை செய்யவில்லை
   *[raw] { $technical-details }
}
# Stable app-owned configuration and keychain failures.
ai-config-enter-address = முதலில் முகவரியை உள்ளிடு
ai-config-invalid-address = இது ஒரு முகவரி அல்ல
ai-config-invalid-endpoint = { $endpoint } ஒரு முகவரி அல்ல
ai-config-enter-model = புகைப்படங்களைப் பார்க்கக்கூடிய ஒரு மாதிரியின் பெயரை உள்ளிடு
ai-config-invalid-model = இது ஒரு மாதிரியின் பெயர் அல்ல
ai-config-enter-api-key = முதலில் உங்கள் API விசையை உள்ளிடு
ai-config-insecure-api-key-address = முகவரி https:// உடன் தொடங்க வேண்டும், இல்லையெனில் மற்றவர்கள் API விசையைப் படிக்கலாம்
ai-config-invalid-api-key-characters = API விசையில் செல்லாத எழுத்துகள் உள்ளன
ai-config-provider-not-set-up = வழங்குநர் { $provider } அமைக்கப்படவில்லை
ai-keychain-missing = API விசை இந்த கணினியில் இல்லை. அமைப்புகளில் அதை மீண்டும் உள்ளிடு
ai-keychain-locked = இந்த கணினியின் விசைக்கொத்து பூட்டப்பட்டுள்ளது அல்லது கிடைக்கவில்லை
ai-keychain-not-working = இந்த கணினியின் விசைக்கொத்து வேலை செய்யவில்லை
ai-keychain-raw = { $technical-details }
ai-error-no-photo = புகைப்படம் எதுவும் இல்லை
# Complete hosted/Ollama operation errors. App-owned wrappers are selected by
# stable operation keys. Provider/reqwest payloads stay raw technical details;
# optional-detail punctuation and all other wording belong to this message.
ai-operation-error = { $kind ->
    [timeout] { $server } சரியான நேரத்தில் பதிலளிக்கவில்லை
    [unreachable] { $server } ஐ அடைய முடியாது. முகவரியையும் இணைய இணைப்பையும் சரிபார்
    [too-much-data] { $server } அதிக தரவை அனுப்பியது
    [no-usable-answer] { $provider } பயன்படுத்தக்கூடிய பதில் எதுவும் அனுப்பவில்லை
    [declined] { $provider } இந்த புகைப்படத்தை மறுத்தது
    [key-required] { $provider } க்கு API விசை தேவை. அமைப்புகளில் அதை உள்ளிடு
    [key-rejected] { $provider } API விசையை ஏற்கவில்லை. அமைப்புகளில் அதைச் சரிபார்
    [no-credit] { $provider } இல் உங்கள் கணக்குக்கு கடன் இல்லை{ $detail-kind ->
        [none] { "" }
       *[present] { ": " }{ $technical-details }
    }
    [not-allowed] { $provider } உங்கள் API விசையுடன் இதை அனுமதிக்கவில்லை{ $detail-kind ->
        [none] { "" }
       *[present] { ": " }{ $technical-details }
    }
    [model-or-address-wrong] { $provider } க்கு { $model } மாதிரி இல்லை, அல்லது முகவரி தவறானது{ $detail-kind ->
        [none] { "" }
       *[present] { ": " }{ $technical-details }
    }
    [too-many-requests] { $provider } க்கு அதிக கோரிக்கைகள் வந்தன, அல்லது உங்கள் கடன் தீர்ந்துவிட்டது{ $detail-kind ->
        [none] { "" }
       *[present] { ": " }{ $technical-details }
    }
    [moved] { $provider } இடம் மாறியது. அமைப்புகளில் அதன் புதிய முகவரியை உள்ளிடு
    [server-problem] { $provider } க்கு தற்போது ஒரு சிக்கல் உள்ளது ({ $status }){ $detail-kind ->
        [none] { "" }
       *[present] { ": " }{ $technical-details }
    }
    [rejected-photo] { $provider } புகைப்படத்தை நிராகரித்தது ({ $status }){ $detail-kind ->
        [none] { "" }
       *[present] { ": " }{ $technical-details }
    }
    [ollama-health-unreachable] { $endpoint } இல் Ollama-வை அடைய முடியாது. ollama.com-இலிருந்து அதை நிறுவவும் மற்றும் தொடங்கவும்
    [ollama-health-invalid-response] Ollama-இலிருந்து செல்லாத பதில்: { $technical-details }
    [ollama-generate-unreachable] { $endpoint } இல் Ollama-வை அடைய முடியவில்லை: { $technical-details }. `ollama serve` இயங்குகிறதா?
    [ollama-model-missing] Ollama பிழை { $status }: { $technical-details }
    [ollama-provider-status] Ollama பிழை { $status }: { $technical-details }
    [ollama-invalid-json] Ollama-இலிருந்து செல்லாத JSON: { $technical-details }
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
ai-error-unsupported-capability = வழங்குநர் '{ $provider }' திறன் { $capability ->
    [denoise] இரைச்சல் நீக்கம்
    [sharpen] கூர்மையாக்கு
    [super-resolution] மீ உயர் தெளிவுத்திறன்
    [subject-masking] பொருள் முகமூடி
    [sky-masking] வான முகமூடி
    [background-masking] பின்னணி முகமூடி
    [auto-tagging] தானியங்கு குறிச்சொல்
    [culling-assist] தேர்வு உதவி
    [content-aware-remove] உள்ளடக்க-அறிந்த நீக்கம்
    [natural-language-edit] இயற்கை மொழி திருத்து
   *[other] { $capability }
}-ஐ ஆதரிக்கவில்லை
ai-error-no-keywords = பதிலில் திறவுச்சொற்கள் இல்லை
ai-error-cancelled = செயல் ரத்துசெய்யப்பட்டது
ai-error-no-provider = திறன் { $capability ->
    [denoise] இரைச்சல் நீக்கம்
    [sharpen] கூர்மையாக்கு
    [super-resolution] மீ உயர் தெளிவுத்திறன்
    [subject-masking] பொருள் முகமூடி
    [sky-masking] வான முகமூடி
    [background-masking] பின்னணி முகமூடி
    [auto-tagging] தானியங்கு குறிச்சொல்
    [culling-assist] தேர்வு உதவி
    [content-aware-remove] உள்ளடக்க-அறிந்த நீக்கம்
    [natural-language-edit] இயற்கை மொழி திருத்து
   *[other] { $capability }
}-க்கு வழங்குநர் எதுவும் ஒதுக்கப்படவில்லை

# AI auto-tagging. The summary is one complete message: Rust supplies stable
# presence keys and numeric operands, never translated fragments or punctuation.
ai-keyword-wait = மற்ற புகைப்படங்களுக்கு காத்திரு, அல்லது திறவுச்சொற்களைத் தேடுவதை நிறுத்து
ai-keyword-start = { $provider } உடன் { $count ->
    [one] { $count } புகைப்படத்திற்கு
   *[other] { $count } புகைப்படங்களுக்கு
}திறவுச்சொற்களைத் தேடுகிறது…
ai-tag-summary = { $tagged-kind ->
    [zero] திறவுச்சொற்கள் எதுவும் சேர்க்கப்படவில்லை
   *[nonzero] { $tagged ->
        [one] { $tagged } புகைப்படத்திற்கு
       *[other] { $tagged } புகைப்படங்களுக்கு
    }திறவுச்சொற்கள் சேர்க்கப்பட்டன
}{ $stopped-kind ->
    [stopped] , மற்றும் அனைத்தும் { $total } முடியும் முன் நிறுத்தப்பட்டது
   *[running] { "" }
}{ $problem-kind ->
    [none] { "" }
   *[present] . { $failed ->
        [one] { $failed } புகைப்படம்
       *[other] { $failed } புகைப்படங்கள்
    }தோல்வியடைந்தன: { $problem }
}
ai-keyword-progress-hint = { $provider } உடன் திறவுச்சொற்களைத் தேடுகிறது
ai-keyword-progress-count = { $done } / { $total }
ai-keyword-cloud-provider = ☁ { $provider }
ai-keyword-cloud-hint = புகைப்படங்கள் { $server } க்கு அனுப்பப்படுகின்றன

# The assistant audit-log window. Known tool and outcome keys are app-owned;
# unknown tool names and detail payloads stay raw MCP/audit contract data.
assistant-log-window-title = உதவியாளர்களின் மாற்றங்கள்
assistant-log-description = இந்த நூலகத்தில் உதவியாளர்கள் என்ன செய்தார்கள், சமீபத்தியது முதலில். மேம்பாட்டில் ஒரு புகைப்படத்தின் திருத்தங்களை செயல்தவிர்க்கலாம்.
assistant-log-read-error = மாற்றங்களைப் படிக்க முடியவில்லை: { $technical-details }
assistant-log-empty = உதவியாளர்கள் இன்னும் எதையும் மாற்றவில்லை
assistant-log-only-last = கடைசி { $count } மட்டும் காட்டப்படுகின்றன.
assistant-log-title = { $tool ->
    [rating] மதிப்பீடு
    [color-label] வண்ண லேபிள்
    [flag] கொடி
    [keywords] திறவுச்சொற்கள்
    [new-folder] புதிய கோப்புறை
    [custom-fields] தனிப்பயன் புலங்கள்
    [preset] முன்னமைவு
    [new-layer] புதிய அடுக்கு
    [layer] அடுக்கு
    [import-started] இறக்குமதி தொடங்கப்பட்டது
    [import-stopped] இறக்குமதி நிறுத்தப்பட்டது
    [import-ended] இறக்குமதி முடிந்தது
    [asked-for-keywords] திறவுச்சொற்களைக் கேட்டது
    [ai-keywords] AI திறவுச்சொற்கள்
    [ai-denoise] AI இரைச்சல் நீக்கம்
    [server-settings] சேவையகத்தின் அமைப்புகள்
   *[other] { $tool }
}
assistant-log-title-value = { $tool ->
    [rating] மதிப்பீடு: { $value }
    [color-label] வண்ண லேபிள்: { $value }
    [flag] கொடி: { $value }
    [keywords] திறவுச்சொற்கள்: { $value }
    [new-folder] புதிய கோப்புறை: { $value }
    [preset] முன்னமைவு: { $value }
    [new-layer] புதிய அடுக்கு: { $value }
    [layer] அடுக்கு: { $value }
    [import-started] இறக்குமதி தொடங்கப்பட்டது: { $value }
    [import-ended] இறக்குமதி முடிந்தது: { $value }
    [asked-for-keywords] திறவுச்சொற்களைக் கேட்டது: { $value }
    [ai-keywords] AI திறவுச்சொற்கள்: { $value }
    [ai-denoise] AI இரைச்சல் நீக்கம்: { $value }
   *[other] { $tool }: { $value }
}
assistant-log-outcome = { $outcome ->
    [started] இன்னும் முடியவில்லை
    [partial] அதன் ஒரு பகுதி மட்டுமே வேலை செய்தது
    [error] தோல்வியடைந்தது
    [rejected] மறுக்கப்பட்டது, எதுவும் மாறவில்லை
    [unknown] துண்டிக்கப்பட்டது, அது எதையாவது மாற்றியிருக்கலாம்
   *[other] { $outcome }
}
assistant-log-photos-more = { $count ->
    [one] { $count } புகைப்படம் அல்லது அதற்கு மேல்
   *[other] { $count } புகைப்படங்கள் அல்லது அதற்கு மேல்
}
assistant-log-show = காட்டு
assistant-log-show-hint = நூலகத்தில் இந்தப் புகைப்படங்களைத் தேர்ந்தெடு
assistant-log-disabled-import = முதலில் இறக்குமதி அல்லது ஒப்பீட்டை முடி
assistant-log-disabled-missing = நூலகத்திற்கு இந்தப் புகைப்படங்கள் இனி இல்லை
assistant-log-no-photos = புகைப்படங்கள் இல்லை
assistant-log-details = { $tool}{ "\u000A" }{ $detail }

# Lumenark Hub settings, connection, setup, and recovery. Raw server addresses,
# versions, computer names, dates, codes, and unstructured diagnostics stay raw
# named values. Stable select keys are app-side values, never English text.
hub-settings-title = Lumenark Hub
hub-settings-description = நீங்கள் அல்லது உங்களுக்குத் தெரிந்த ஒருவர் இயக்கும் சேவையகம், காட்சியகங்கள் மற்றும் பகிரப்பட்ட திட்டங்களுக்கு. Lumenark இது இல்லாமல் முழுமையாக வேலை செய்கிறது.
hub-settings-toggle = ஒரு Lumenark Hub-ஐப் பயன்படுத்து
hub-status-waiting = Hub-க்காக காத்திருக்கிறது…
hub-field-server = சேவையகம்
hub-field-port = போர்ட்
hub-address-https-hint = Lumenark HTTPS உடன் இணைக்கிறது. தெரியாவிட்டால் போர்ட்டை காலியாக விடு.
hub-button-connect = இணை
hub-setup-found = ✔ Hub { $version } கண்டறியப்பட்டது. இந்த கணினியை எப்படி இணைக்க விரும்புகிறீர்கள்?
hub-setup-kind-first = Hub புதியது
hub-setup-kind-add = எனக்கு வேறு கணினி உள்ளது
hub-setup-kind-join = நான் அழைக்கப்பட்டேன்
hub-setup-kind-recover = என் கணினிகளை இழந்தேன்
hub-setup-desc-first = இது Hub-இன் முதல் கணினியாக மாறும். பாதுகாப்பான இடத்தில் வைக்க வேண்டிய மீட்பு குறியீடு கிடைக்கும்.
hub-setup-desc-add = ஏற்கனவே இணைக்கப்பட்ட கணினியில் இந்தப் பக்கத்தைத் திற, “ஒரு கணினியைச் சேர்” என்பதைத் தேர்ந்தெடு, மற்றும் இங்கே குறியீட்டை உள்ளிடு. இந்த கணினி அப்போது உங்கள் அனைத்து உரிமைகளையும் பெறும்.
hub-setup-desc-join = யாரோ அவர்களின் திட்டத்திற்காக உங்களுக்குக் கொடுத்த குறியீட்டை உள்ளிடு. குறியீடுகள் ஒருமுறை, மற்றும் 15 நிமிடங்களுக்கு வேலை செய்யும்.
hub-setup-desc-recover = உங்கள் மீட்பு குறியீட்டை உள்ளிடு. உங்கள் மற்ற கணினிகள் அனைத்தும் அவற்றின் அணுகலை இழக்கும். குறியீடு ஒருமுறை மட்டுமே வேலை செய்யும், மேலும் உங்களுக்கு புதிய ஒன்று கிடைக்கும்.
hub-field-recovery-code = மீட்பு குறியீடு
hub-field-code = குறியீடு
hub-field-computer-name = இந்த கணினியின் பெயர்
hub-field-your-name = உங்கள் பெயர்
hub-field-your-name-hint = மற்றவர்கள் அதைப் பார்க்கிறார்கள்
hub-button-set-up = Hub-ஐ அமை
hub-button-connect-computer = இந்த கணினியை இணை
hub-button-join-project = திட்டத்தில் சேர்
hub-button-recover = அணுகலை மீட்க
hub-connected-server = சேவையகம்: { $server }
hub-button-change-server = மாற்று…
hub-status-connected = ✔ இணைக்கப்பட்டது, பதிப்பு { $version }
hub-guest-description = இந்த Hub வேறொருவருக்கு உரியது. நீங்கள் அவர்களின் திட்டங்களில் பங்கேற்கலாம், ஆனால் உங்கள் சொந்தத்தைப் பகிரவோ காட்சியகங்களை வெளியிடவோ முடியாது.
hub-computers-guest = அணுகல் உள்ள உங்கள் கணினிகள்:
hub-computers-owner = அணுகல் உள்ள கணினிகள்:
hub-computer-since = { $date } முதல்
hub-computer-this = இந்த கணினி
hub-warning-lost-code = வேலை செய்யும் மீட்பு குறியீடு எதுவும் இல்லை, ஏனென்றால் அதனுடன் Hub-இன் பதில் இழக்கப்பட்டது. உங்கள் அணுகலை இழக்காமல் இருக்க புதிய ஒன்றை உருவாக்கு.
hub-button-add-computer = ஒரு கணினியைச் சேர்
hub-button-add-computer-hint = வேறு நபருக்கு, ஒரு திட்டத்தைப் பகிர்ந்து அங்கே அவர்களை அழை
hub-button-new-recovery-code = புதிய மீட்பு குறியீடு…
hub-button-new-recovery-code-hint = உங்களுடையதைக் கண்டுபிடிக்காவிட்டால், அல்லது வேறு ஒருவர் அதைப் பார்த்திருந்தால்
hub-button-disconnect = இந்த கணினியைத் துண்டி
hub-button-disconnect-local = Hub-க்குச் சொல்லாமல் துண்டி
hub-button-disconnect-local-hint = இந்த கணினியிலிருந்து விசையை நீக்குகிறது. வேறு ஒன்றில் நீங்கள் அதை நீக்கும் வரை Hub இன்னும் கணினியைப் பட்டியலிடுகிறது
hub-pairing-code-label = வேறு கணினியில் இந்தக் குறியீட்டை உள்ளிடு:
hub-pairing-code-expiry = இது ஒருமுறை, மற்றும் மேலும் { $minutes } நிமிடங்களுக்கு வேலை செய்யும்.
hub-pairing-code-warning = உங்கள் சொந்த கணினிகளுக்கு மட்டும்: இந்தக் குறியீடு உள்ளவர் உங்கள் அனைத்து உரிமைகளையும் பெறுவார்.
hub-question-remove-title = “{ $name }” ஐ அகற்றவா?
hub-question-remove-text = இது உடனடியாக Hub-க்கான அதன் அணுகலை இழக்கிறது. அதன் புகைப்படங்களும் திருத்தங்களும் அதில் இருக்கும்.
hub-question-disconnect-title = இந்த கணினியைத் துண்டிக்கவா?
# The only-kind select owns the conditional sentence and its leading space.
hub-question-disconnect-text = இந்த கணினி Hub-க்கான அதன் அணுகலை இழக்கிறது. உங்கள் புகைப்படங்களும் திருத்தங்களும் இங்கே இருக்கும்.{ $only-kind ->
    [only] { " " }இது அணுகல் உள்ள ஒரே கணினி, எனவே மீட்பு குறியீட்டுடன் மட்டுமே திரும்ப பெற முடியும்.
   *[other] { "" }
}
hub-question-change-server-title = சேவையகத்தை மாற்றவா?
hub-question-change-server-text = வேறு சேவையகத்திற்கு அதன் சொந்த அமைப்பு தேவை, மேலும் பகிரப்பட்ட திட்டங்கள் ஒத்திசைப்பதை நிறுத்தும். இந்த கணினி தற்போதையதற்கான் அதன் அணுகலை வைத்திருக்கும். நீங்கள் அதை விரும்பாவிட்டால், முதலில் அதைத் துண்டி.
hub-question-new-recovery-code-title = புதிய மீட்பு குறியீட்டை உருவாக்கவா?
hub-question-new-recovery-code-text = இப்போது உங்களிடம் உள்ளது உடனடியாக வேலை செய்வதை நிறுத்தும். அனைத்து கணினிகளும் அவற்றின் அணுகலை வைத்திருக்கும்.
hub-button-disconnect-confirm = துண்டி
hub-button-create-confirm = உருவாக்கு
hub-recovery-code-title = உங்கள் மீட்பு குறியீட்டை சேமி
hub-recovery-code-description = உங்கள் அனைத்து கணினிகளையும் எப்போதாவது இழந்தால், இந்தக் குறியீடு உங்கள் Hub-க்குத் திரும்ப ஒரே வழி. முந்தையவை இனி வேலை செய்யாது. இது மீண்டும் காட்டப்படாது, மேலும் Lumenark அதை சேமிக்காது.
hub-recovery-code-saved-toggle = குறியீட்டை பாதுகாப்பான இடத்தில் சேமித்தேன்
hub-button-done = முடிந்தது
hub-status-disconnected = இந்த கணினி Hub-இலிருந்து துண்டிக்கப்பட்டது
hub-status-disconnected-removal = துண்டிக்கப்பட்டது. வேறு ஒன்றிலும் பட்டியலிலிருந்து இந்த கணினியை அகற்று
hub-status-connected-success = இந்த கணினி Hub-உடன் இணைக்கப்பட்டது
# Problem wrappers. The inner problem is rendered fresh from its own stable
# source on every display, never cached as a prelocalized fragment.
hub-problem-uncertain-setup = { $problem }. எப்படியும் அது வேலை செய்திருக்கலாம், எனவே மீண்டும் முயற்சிக்கவும்
hub-problem-name-not-saved = Hub-க்கு உங்கள் பெயர் கிடைக்கவில்லை. அதை மீண்டும் சேமி. { $problem }
hub-problem-key-refused-access-lost = Hub இந்த கணினியின் விசையை இனி ஏற்கவில்லை. அதை மீண்டும் இணை. உங்கள் புகைப்படங்களும் திருத்தங்களும் இன்னும் இங்கே உள்ளன

# Structured HubError variants mapped at the app boundary. String payloads are
# classified by their production origin, never by matching English display
# text. Raw payloads stay technical details.
# kind is a stable AddressProblem key; server and host are raw values.
hub-error-address = { $kind ->
    [empty] சேவையகத்தின் முகவரியை உள்ளிடு
    [invalid] “{ $server }” ஒரு சேவையகத்தின் முகவரி அல்ல
    [has-credentials] முகவரியில் பயனர் பெயர் அல்லது கடவுச்சொல் இருக்கக்கூடாது
    [has-extra] { $host } போல சேவையகத்தை மட்டும் உள்ளிடு, அதற்குப் பின் வருவது இல்லாமல்
    [needs-https] Lumenark HTTPS உடன் மட்டுமே இணைக்கிறது, இல்லையெனில் நெட்வொர்க்கில் உள்ள மற்றவர்கள் விசையைப் படிக்கலாம். Hub-க்கு ஒரு சான்றிதழ் தேவை
    [invalid-port] போர்ட் 1 முதல் 65535 வரை இருக்க வேண்டும்
   *[other] { $kind }
}
# kind is a stable ConnectionProblem key; server is the raw origin.
hub-error-connection = { $kind ->
    [disconnected] { $server } இணைப்பை முடித்தது
    [certificate] இந்த கணினி { $server } இன் சான்றிதழை நம்பவில்லை. இயக்க முறைமையில் சான்றிதழை நிறுவவும், அல்லது முகவரியைச் சரிபார்
    [timeout] { $server } சரியான நேரத்தில் பதிலளிக்கவில்லை
    [unreachable] { $server } ஐ அடைய முடியாது. முகவரியையும் இணைப்பையும் சரிபார்
   *[raw] { $technical-details }
}
hub-error-not-a-hub = { $server } இல் Lumenark Hub எதுவும் இல்லை. முகவரியையும் போர்ட்டையும் சரிபார்
hub-error-hub-is-newer = இந்த Hub Lumenark-இன் இந்தப் பதிப்புக்கு மிகப் புதியதாக உள்ளது. Lumenark-ஐ புதுப்பிக்கவும் (Hub { $version })
hub-error-hub-is-older = இந்த Hub Lumenark-இன் இந்தப் பதிப்புக்கு மிகப் பழையதாக உள்ளது. Hub-ஐ புதுப்பிக்கவும் (Hub { $version })
hub-error-key-refused = Hub இந்த கணினியின் விசையை இனி ஏற்கவில்லை. அதை மீண்டும் இணை
hub-error-already-set-up = இந்த Hub ஏற்கனவே அமைக்கப்பட்டுள்ளது. இணைக்கப்பட்ட ஒன்றிலிருந்து ஒரு குறியீட்டுடன் இந்த கணினியைச் சேர்
hub-error-invalid-code = குறியீடு தவறு, பயன்படுத்தப்பட்டது, அல்லது காலாவதியானது. புதிய ஒன்றைக் கேள்
hub-error-not-allowed = இதைச் செய்ய உங்களுக்கு அனுமதி இல்லை. Hub-இன் உரிமையாளரிடம் கேள்
hub-error-needs-https = Hub HTTPS இல்லாத இணைப்புகளை ஏற்பதில்லை
hub-error-busy = Hub-க்கு அதிக கோரிக்கைகள் வந்தன. { $seconds } வினாடிகளில் மீண்டும் முயற்சிக்கவும்
hub-error-not-found = Hub-க்கு இது இனி இல்லை
hub-error-access-ended = இந்த திட்டத்திற்கு உங்களுக்கு இனி அணுகல் இல்லை
hub-error-not-ready = கோப்பு இன்னும் Hub-இல் இல்லை
hub-error-too-large = Hub இந்த அளவு கோப்புகளை ஏற்பதில்லை
hub-error-refused = Hub-ஆல் இதைச் செய்ய முடியவில்லை: { $technical-details }
hub-error-hub = Hub-க்கு ஒரு சிக்கல் உள்ளது: { $technical-details }
hub-error-local = { $technical-details }

# App-owned Plugin window and effect chrome. Plugin manifest and parameter
# values are raw named arguments, never text for the catalog to translate.
plugin-settings-hint = செருகிகள் விளைவுகளைச் சேர்க்கின்றன, அவற்றை நீங்கள் அடுக்குகளாகப் பயன்படுத்துகிறீர்கள். அவை உங்கள் கோப்புகளைப் படிக்கவோ நெட்வொர்க்கைப் பயன்படுத்தவோ முடியாது.
plugin-install = நிறுவு…
plugin-install-hint = ஒரு .wasm கோப்பைத் தேர்ந்தெடு
plugin-none-installed = செருகிகள் எதுவும் நிறுவப்படவில்லை.
# name is the raw file name; technical-details is the raw file diagnostic.
plugin-file-problem = { $name }: { $technical-details }
# name is the raw manifest name supplied by the plugin.
plugin-status-installed = “{ $name }” செருகி நிறுவப்பட்டது
plugin-status-updated = “{ $name }” செருகி புதுப்பிக்கப்பட்டது
plugin-effect-menu = விளைவு
plugin-effect-menu-empty = விளைவுகள் செருகிகளிலிருந்து வருகின்றன
# technical-details is the raw effect diagnostic, not a translated fragment.
plugin-effect-warning = இந்த விளைவு வேலை செய்யவில்லை: { $technical-details }. புகைப்படம் இது இல்லாமல் காட்டப்படுகிறது. புகைப்படத்தை ஏற்றுமதி செய்ய, இந்த அடுக்கை மறை.
# name and id are the raw saved effect name and plugin ID.
plugin-effect-missing = { $name } ({ $id })
plugin-error-change-effect = விளைவை மாற்ற முடியவில்லை: { $technical-details }
plugin-enabled-hint = செருகியைப் பயன்படுத்த முடியுமா
plugin-remove-confirmation = இந்த விளைவு உள்ள புகைப்படங்கள் அப்போது இது இல்லாமல் காட்டப்படும். அடுக்கு மறைக்கப்பட்டால் மட்டுமே அவற்றை ஏற்றுமதி செய்ய முடியும்.
plugin-remove-confirm = செருகியை அகற்று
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
plugin-file-filter = செருகிகள்
# The raw parameter name passes through unchanged; the slider owns the hint.
plugin-parameter-name = { $name }
# Unstructured app, OS, and task diagnostics remain verbatim technical details.
plugin-error-raw = { $technical-details }
# Structured PluginError kinds. The English text includes the legacy
# ServiceError::Plugin wrapper; payloads remain raw technical details.
plugin-error-not-a-plugin = செருகியைப் பயன்படுத்த முடியாது: இது Lumenark-க்கான செருகி அல்ல
plugin-error-manifest = செருகியைப் பயன்படுத்த முடியாது: செருகியின் விளக்கம் தவறு: { $technical-details }
plugin-error-too-new = செருகியைப் பயன்படுத்த முடியாது: செருகிக்கு Lumenark-இன் புதிய பதிப்பு தேவை
plugin-error-access = செருகியைப் பயன்படுத்த முடியாது: Lumenark அனுமதிக்காத ஒன்றுக்கான அணுகலை செருகி விரும்புகிறது: { $technical-details }
plugin-error-incomplete = செருகியைப் பயன்படுத்த முடியாது: செருகி முழுமையடையவில்லை: { $technical-details }
plugin-error-damaged = செருகியைப் பயன்படுத்த முடியாது: செருகி சேதமடைந்துள்ளது: { $technical-details }
plugin-error-too-slow = செருகியைப் பயன்படுத்த முடியாது: செருகி அதிக நேரம் எடுத்தது
plugin-error-stopped = செருகியைப் பயன்படுத்த முடியாது: செருகி ஒரு பிழையுடன் நின்றது: { $technical-details }
