# lumenark: tag = fil
# lumenark: autonym = Filipino
# lumenark: script = Latn
# lumenark: direction = ltr
# lumenark: origin = ai-assisted
# lumenark: review = unreviewed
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
startup-error-description = Kailangang isara ng Lumenark: { $technical-details }

# Application shell and status foundation. Product names, credit names,
# license identifiers, URLs, paths, and raw diagnostics are not translated.
status-ready = Handa
# { $technical-details } is why the graphics card cannot be used.
status-uses-cpu = Gumagamit ng mas mabagal na CPU renderer ({ $technical-details })
status-without-effect = Hindi magamit ang epekto na “{ $name }”: { $technical-details }
error-folder-open = Nabigong buksan ang folder: { $technical-details }
status-with-technical-details = { $status } — { $technical-details }
app-version = Bersyon { $version }
settings-label = Mga Setting
shortcut-hint = { $action } ({ $shortcut })
menu-settings = Mga Setting…
menu-plugins = Mga Plugin…
menu-galleries = Mga Galerya…
menu-shared-projects = Mga nakabahaging proyekto…
menu-import-history = Kasaysayan ng pag-import…
menu-assistant-changes = Mga pagbabago ng assistant…
menu-catalog-backup = Backup ng katalogo…
menu-about = Tungkol…
menu-exit = Lumabas
menu-tooltip = Menu
module-library = Aklatan
module-develop = Develop
module-export = I-export
module-print = I-print
module-export-hint-library = Piliin muna ang mga larawang i-e-export
module-export-hint-photo = Magbukas muna ng isang larawan
about-title = Tungkol sa Lumenark
about-credits = Mga Credit
about-license = Lisensya:
about-home-page = Pangunahing pahina
device-lost-saved = Tumigil sa pag-responde ang graphics card, at kailangang isara ng Lumenark. Naka-save ang iyong mga edit. Pakisimulan muli ang Lumenark.
device-lost-unsaved = Tumigil sa pag-responde ang graphics card, at kailangang isara ng Lumenark. Hindi na-save ang iyong mga pinakabagong edit. Pakisimulan muli ang Lumenark.
exit-save-error = Hindi na-save ang iyong mga pinakabagong edit: { $technical-details }
status-photo-count = { $count ->
    [one] { $count } larawan
   *[other] { $count } larawan
}
status-video-opened = Bukas ang video sa default na player
error-video-play = Nabigong i-play ang video: { $technical-details }
error-thumbnail-create = Nabigong gawin ang thumbnail: { $technical-details }
error-catalog-read = Nabigong basahin ang katalogo: { $technical-details }
status-other-edits = Na-edit din ni { $author } ang larawang ito. Nasa kasaysayan ang mga edit na iyon
status-other-edits-assistant = Na-edit din ng isang assistant ang larawang ito. Nasa kasaysayan ang mga edit na iyon
status-edits-saved-again = Naka-save muli ang mga edit
error-edits-save-retry = Nabigong i-save ang mga edit, sinusubukan muli: { $technical-details }
status-shared-photo-read-only = Hindi mo mae-edit ang larawang ito ng isang nakabahaging proyekto. Gumawa ng virtual na kopya para i-edit ito
error-edits-read = Nabigong basahin ang mga edit: { $technical-details }
error-soft-proof = Nakapatay ang soft proof: { $technical-details }

# A damaged library. Paths and raw diagnostics are values.
recovery-checking = Sinusuri ang aklatan…
recovery-repairing = Inaayos ang aklatan. Maaaring tumagal ito ng ilang minuto…
recovery-replacing = Binubuksan ang aklatan…
# { $kind } is a stable structured-kind key from BackupErrorInfo. The raw
# branch is an unstructured diagnostic and remains verbatim technical details.
# Every branch keeps the legacy "Details: " wrapper byte-identical.
recovery-reason = { $kind ->
    [restore-from-itself] Details: Ang file na ito ay ang katalogo mismo. Pumili ng backup
    [backup-missing] Details: Nawala ang backup: { $path }
    [damaged-copy] Details: Iba ang kopya sa orihinal na file
    [catalog-unsupported-version] Details: Mas bago ang bersyon ng schema ng katalogo na { $found } kaysa sa sinusuportahang bersyon na { $supported }
    [catalog-not-found] Details: Hindi natagpuan ang katalogo sa path: { $path }
    [catalog-in-use] Details: Ginagamit ang katalogo
    [catalog-damaged] Details: Sira ang katalogo: { $technical-details }
   *[raw] Details: { $technical-details }
}
recovery-damaged-title = Sira ang iyong aklatan
recovery-damaged-text = Hindi mabasa ang bahagi ng file na naglalaman ng iyong aklatan at mga edit. Hindi apektado ang iyong mga larawan. Maaaring subukan ng Lumenark na ayusin ito, at itatago ang sirang file.
recovery-damaged-open = Maaari kang magpatuloy nang hindi inaayos ito, ngunit maaaring mawawala ang mga larawan, lumala ang sira, at mawawala ang iyong mga ginagawang pagbabago.
recovery-wait = Upang ayusin ito, maghintay hanggang matapos ang mga pag-import, pag-export, at iba pang gawain.
recovery-repair = Subukang ayusin
recovery-show-backups = Ipakita ang mga backup…
recovery-not-now = Hindi ngayon
recovery-close = Isara ang Lumenark
recovery-try-again = Subukan muli
recovery-incomplete-title = Bahagya lamang na maaayos ang aklatan
recovery-saved-photos = { $count ->
    [one] { $count } larawan ang maililigtas.
   *[other] { $count } larawan ang maililigtas.
}
recovery-lost-photos = { $count ->
    [one] Hindi bababa sa { $count } larawan ang nawala sa aklatan. Hindi apektado ang file nito, at maaari mo itong i-import muli.
   *[other] Hindi bababa sa { $count } larawan ang nawala sa aklatan. Hindi apektado ang mga file nila, at maaari mo silang i-import muli.
}
recovery-lost-edits = { $count ->
    [one] { $count } larawan ang babalik sa mga naunang edit, o walang edit.
   *[other] { $count } larawan ang babalik sa mga naunang edit, o walang edit.
}
recovery-lost-others = { $count ->
    [one] Hindi bababa sa { $count } ibang entry ang nawala, tulad ng isang hakbang sa kasaysayan, folder, o keyword.
   *[other] Hindi bababa sa { $count } ibang entry ang nawala, tulad ng mga hakbang sa kasaysayan, mga folder, o mga keyword.
}
recovery-left-projects = Nadiskonekta ang mga nakabahaging proyekto, upang walang matanggal para sa iba. Maaari kang sumali muli.
recovery-lost-files = Mga file ng mga nawawalang larawan
recovery-copy-files = Kopyahin ang listahan
recovery-backup = Ang pinakabagong mahusay na backup ay mula { $time }, na may { $count ->
    [one] { $count } larawan.
   *[other] { $count } larawan.
}
recovery-no-backup = Walang mahusay na backup sa folder ng backup.
recovery-kept = Itatago ang sirang file, anuman ang piliin mo.
recovery-use-repaired = Gamitin ang inaayos na aklatan
recovery-restore = I-restore ang backup na ito
recovery-failed-title = Hindi maaayos ang aklatan
recovery-empty = Magsimula nang walang laman na aklatan…
recovery-empty-title = Magsimula nang walang laman na aklatan?
recovery-empty-text = Mananatili ang mga larawan kung nasaan sila, at maaari mo silang i-import muli. Walang iyong mga edit, rating, folder, at keyword ang bagong aklatan. Itatago ang sirang file.
recovery-empty-accept = Magsimulang walang laman
recovery-status-repaired = Naayos ang aklatan, at walang nakitang pagkawala. Mayroon itong { $count ->
    [one] { $count } larawan.
   *[other] { $count } larawan.
} Itatago ang sirang file bilang { $path }
recovery-status-replaced = Handa na ang aklatan. Itatago ang sirang file bilang { $path }

# Settings window, language selector, and literals owned by settings/window.rs.
# Text inside child settings pages is migrated with those pages.
settings-window-title = Mga Setting
settings-page-general = Pangkalahatan
settings-page-appearance = Hitsura
settings-page-import = Pag-import
settings-page-metadata = Metadata
settings-page-collaboration = Kolaborasyon
settings-page-color = Screen at print
settings-page-pen = Pen at tablet
settings-page-export = Pag-export
settings-page-codecs = Mga Codec

# Codec settings. Provider/library names and versions stay raw at call sites.
# Availability and operation use stable domain keys.
codec-availability = { $status ->
    [built-in] Built in
    [installed] Naka-install
    [fallback] Compatibility fallback
    [not-offered] Hindi inaalok
   *[missing] Nawawala
}
codec-operation = { $operation ->
    [opening] Binubuksan
   *[exporting] Ine-export
}
codec-provider-built-in = Kasama na
codec-provider-original-file-copy = Kopya ng orihinal na file
# { $provider } is a raw technical library name, never translated.
codec-provider-bundled = Kasamang { $provider }
# This registry hint was historically the same bytes on every OS. Do not
# substitute the Library's intentionally OS-specific HEIC guidance.
codec-missing-heic-registry = Kailangan ng mga larawang HEIC ang libheif na may decoder para sa HEVC. Sa Fedora, i-install ang libheif-freeworld mula sa RPM Fusion; sa Ubuntu at Debian, ang libheif1 at libheif-plugin-libde265. Pagkatapos, i-restart ang app
# Known non-missing capability details. Missing guidance reuses the shared
# LibraryMissingCodec messages and their stable MissingCodecKind mapping.
codec-detail = { $detail ->
    [always-available] Palaging available
    [installed] Naka-install
    [jxl-installed] Naka-install. Hindi sinusuportahan ang animation, CMYK, at spot color
    [avif-installed] Naka-install. Gumagamit ang 10-bit HDR export ng bundled encoder
    [avif-fallback] Compatibility fallback: walang nahanap na system AV1 encoder. Palaging gumagamit ang 10-bit HDR export ng bundled encoder
    [dng-copy] Kinokopya ng DNG export ang orihinal na file
    [not-offered] Hindi inaalok ang operasyong ito
    [jxl-export-not-offered] Hindi inaalok ang JPEG XL export
    [heic-export-not-offered] Hindi inaalok ang HEIC export
    [raw-export-not-offered] Hindi inaalok ang RAW export; mag-export sa JPEG, PNG, TIFF, WebP, o AVIF
    [video-opening-not-offered] Itinatabi ang mga video sa tabi ng mga larawan; iba pang programa ang nagpapatugtog sa kanila
   *[video-export-not-offered] Hindi inaalok ang pag-export ng video
}
codec-format-video = Video
# The legacy English description contains literal backslash-n sequences, not
# newline characters. The Fluent string literals preserve those exact bytes.
codec-settings-description = Built in ang mga larawang JPEG, PNG, TIFF, at RAW. Gumagamit ang HEIC, AVIF, WebP, at JPEG XL ng mga codec library na naka-install sa kompyuter na ito, kaya nakadepende ang nabubuksan sa kung ano ang naka-install. May sariling JPEG XL decoder ang Apple ProRAW sa loob ng Lumenark at hindi kailangan ng libjxl. Pagkatapos mag-install ng codec, pindutin ang Rescan.
codec-settings-rescan = I-scan muli
codec-settings-rescan-hint = I-load muli ang mga codec library, halimbawa pagkatapos mag-install ng isa
codec-settings-rescan-status = Na-scan muli ang mga codec library
codec-settings-format-header = Pormat
codec-settings-operation-header = Operasyon
codec-settings-status-header = Katayuan
codec-settings-provider-header = Provider at gabay
settings-page-backup = Backup
settings-page-ai = AI
settings-page-plugins = Mga Plugin
settings-page-shortcuts = Mga Shortcut
settings-metadata-creator = Gumawa at copyright
settings-metadata-custom-fields = Mga custom na field
settings-metadata-custom-templates = Mga template para sa mga custom na field
settings-metadata-sidecars = Mga XMP sidecar
settings-color-screen = Mga kulay ng screen
settings-color-hdr = Mataas na dynamic range
settings-color-soft-proof = Proof sa screen
settings-export-defaults-hint = Pareho ang mga ito sa mga pagpipilian sa Export. Ginagamit ang mga ito para sa bawat larawang ine-export nang walang preset.
language-title = Wika
language-system-default = Default ng system
catalog-label-source = { $autonym } · Pinagmulan
catalog-label-ai-draft = { $autonym } · Borador ng AI
catalog-label-ai-assisted-reviewed = { $autonym } · Tinulungan ng AI · Nasuri
catalog-label-unreviewed = { $autonym } · Hindi pa nasuri
catalog-label-reviewed = { $autonym } · Nasuri
language-catalog-not-loaded = Hindi ma-load ang katalogo na “{ $requested }”.
language-explicit-fallback = Hindi available ang “{ $requested }”; ginagamit ang { $active-name } ({ $active-tag }).
language-explicit-matched = Tinutugma ang “{ $requested }” ng { $active-name } ({ $active-tag }).
language-system-fallback = Walang wika ng system na tumutugma sa isang naka-install na katalogo; ginagamit ang { $active-name } ({ $active-tag }).
# The button opens the folder where users put language files.
language-open-folder = Buksan ang folder ng wika
language-open-folder-hint = Ilagay ang mga file ng wika (.ftl) sa folder na ito upang magdagdag o magtama ng isang wika, pagkatapos piliin muli ang wika
language-progress = { $translated } sa { $total } na teksto ang nailalin. Ingles ang ginagamit para sa iba.
# { $file } is the name of a language file, and { $technical-details } the untranslated reason.
language-file-broken = Hindi magamit ang “{ $file }”: { $technical-details }
language-file-says-english = Sinasabi pa rin ng “{ $file }” na ito ay Ingles. Baguhin ang mga linya sa itaas nito na nagsisimula sa “# lumenark:”
language-file-right-to-left = Hindi magamit ang “{ $file }”: Hindi pa kayang ipakita ng Lumenark ang teksto mula kanan pakaliwa
language-file-outdated = { $count ->
    [one] May { $count } teksto ang “{ $file }” na hindi akma sa bersyong ito ng Lumenark. Ingles ang ginagamit para dito.
   *[other] May { $count } teksto ang “{ $file }” na hindi akma sa bersyong ito ng Lumenark. Ingles ang ginagamit para sa mga ito.
}
language-system-effective = Epektibong wika: { $active-name } ({ $active-tag }).
settings-profiles-title = Profile ng mga setting
settings-profiles-description = Iba't ibang set ng mga setting, halimbawa para sa bahay at para sa isang studio.
settings-start-with = Magsimula sa
settings-show-filmstrip = Ipakita ang filmstrip sa ibaba ng larawan
settings-read-ahead = Basahin nang maaga ang susunod at nakaraang larawan
settings-read-ahead-hint = Mas mabilis silang bumubukas, ngunit nangangailangan ng hanggang 1 GB ng memorya
settings-histogram = Histogram
histogram-brightness = Liwanag
settings-show-photo-map = Magpakita ng mapa para sa mga larawang may lokasyon
settings-map-privacy = Galing ang mapa sa OpenStreetMap, na nakakakita kung aling lugar ang tinitingnan mo. Kung walang mapa, hindi ito kinokontak ng Lumenark, at ipinapakita pa rin ang mga coordinate at ang lugar.
settings-restore-panel-layout = I-restore ang layout ng mga panel
settings-restore-panel-layout-hint = Ibalik ang mga panel sa tabi ng larawan sa kung nasaan sila noong una
status-panels-restored = Nasa una nilang mga puwesto na muli ang mga panel
settings-interface-title = Interphase
settings-reset-interface = I-reset ang interface…
settings-reset-interface-hint = Bumalik sa itsura ng Lumenark noong una mo itong sinimulan
settings-reset-confirmation = Ire-reset nito ang tema, laki ng teksto, mga panel at ang kanilang mga laki, ang filmstrip, ang histogram, ang laki ng mga thumbnail, kung ano ang sinisimulan ng Lumenark, at ang wika sa Default ng system. Mawawala ang mga pagbabago sa tema na hindi mo na-save.
settings-reset-preserved = Mananatili ang mga larawan, edit, naka-save na tema, profile ng mga setting, shortcut, at lahat ng iba pang setting.
settings-reset-confirm = I-reset
dialog-cancel = Kanselahin
status-interface-reset = Mukhang tulad ng dati ang interface
settings-import-description = Ano ang iminumungkahi kapag nag-import ka ng mga larawan. Maaari mo itong baguhin sa bawat pagkakataon.
settings-import-photos = Mag-import ng mga larawan
settings-new-raw = Mga bagong larawang RAW
settings-sharpen-new-raw = Magsimula sa pagpapatalas at pagbabawas ng ingay
settings-sharpen-new-raw-hint = Ginagawa rin ito ng mga camera sa kanilang mga larawang JPEG. Nakadepende ang pagbabawas ng ingay sa halaga ng ISO. Hindi nagbabago ang mga larawang nasa aklatan na.
settings-correct-lens-new-raw = Magsimula sa naitama na lens
settings-correct-lens-new-raw-hint = Gumagamit ng database ng lens, o ng nakaimbak ng camera sa larawan. Hindi nagbabago ang mga larawang nasa aklatan na.
settings-watched-folder = Binabantayang folder
settings-files = Mga File
settings-tethered-sessions = Mga tethered na session

# Settings profiles. Profile names, setting names, paths, and missing-item
# diagnostics are values, not translated fragments.
profile-save-as-menu = I-save bilang profile…
profile-none = Wala
profile-selected-changed = { $name } (nabago)
profile-no-profiles = Wala pang mga profile
profile-save-as = I-save bilang…
profile-save-as-hint = I-save ang lahat ng setting at ang layout ng mga panel sa ilalim ng isang pangalan
profile-import = I-import…
profile-import-hint = Magdagdag ng profile mula sa isang file, at gamitin ito
profile-undo-switch = I-undo ang paglilipat
profile-undo-switch-hint = Kunin muli ang mga setting na mayroon ka noong una
profile-always-start = Palaging magsimula sa profile na ito
profile-always-start-hint = Itatago lamang ang mga pagbabago sa mga setting kung ia-update mo ang profile
profile-name-hint = Pangalan
profile-rename = Palitan ang pangalan
profile-rename-menu = Palitan ang pangalan…
profile-replace = Palitan
profile-save = I-save
status-profile-previous-restored = Nababalik na ang mga nakaraang setting
status-profile-renamed = Pinalitan ang pangalan ng profile sa “{ $name }”
status-profile-deleted = Tinanggal ang profile na “{ $name }”
status-profile-start-with = Nagsisimula ang Lumenark sa profile na “{ $name }”
status-profile-start-last = Nagsisimula ang Lumenark sa mga huling setting
error-profile-use = Nabigong gamitin ang profile: { $technical-details }
profile-rejected-settings = Hindi magamit ng bersyong ito ng Lumenark: { $names }
error-profile-save = Nabigong i-save ang profile: { $technical-details }
status-profile-applied = Ginagamit ang mga setting ng “{ $name }”
status-profile-saved = Na-save ang profile na “{ $name }”
error-profiles-save = Nabigong i-save ang mga profile: { $technical-details }
status-profile-exported = Na-export sa { $path }
error-profile-export = Nabigong i-export ang profile: { $technical-details }
error-profile-import = Nabigong i-import ang profile: { $technical-details }
status-profile-imported = Na-import ang profile na “{ $name }”
profile-import-missing-header = Wala sa kompyuter na ito, kaya mananatili ang iyong sariling setting:
# Settings-profile import missing-path problems. { $kind } is the stable
# MissingPathKind key selecting the branch; { $path } is the raw user path,
# never translated. Each branch renders "{label}: { $path }" byte-identical
# to the previous services Display format.
profile-import-missing-path = { $kind ->
    [screen-profile] Profile ng kulay ng screen: { $path }
    [soft-proof-profile] Profile para sa soft proofing: { $path }
    [export-color-profile] Profile ng kulay para sa mga pag-export: { $path }
    [export-folder] Folder para sa mga pag-export: { $path }
    [import-folder] Folder para sa mga pag-import: { $path }
    [watched-folder] Binabantayang folder: { $path }
    [watched-destination] Folder para sa mga larawan ng binabantayang folder: { $path }
    [tether-folder] Folder para sa tethering: { $path }
   *[profile-import-missing-path-raw] { $path }
}
profile-update = I-update
profile-update-hint = I-save ang mga kasalukuyang setting sa “{ $name }”
profile-update-disabled-hint = Pareho ang mga setting sa profile
profile-more = Higit pa
profile-export-menu = I-export…
profile-export-hint = I-save ito bilang file para sa ibang kompyuter. Naglalaman ito ng iyong mga teksto ng gumagawa at copyright, at ng mga pangalan ng folder, ngunit hindi ng mga setting para sa mga backup
profile-delete = Tanggalin
profile-delete-hint = Mananatili ang mga kasalukuyang setting
profile-file-filter = Mga profile ng setting

# Common black-point, soft-proof, and watermark controls. ICC/RGB/CMYK and
# "version 4" are technical tokens. Enum keys are stable app-side values.
settings-black-point-compensation = Kompensasyon ng black point
settings-black-point-compensation-hint = Ginagawang bahagyang mas maliwanag ang mga anino, dahil walang print na kasing dilim ng screen. Kung wala ito, nawawala ang mga detalye sa napakadilim na anino. Palaging ginagawa ito ng mga perceptual table ng mas bagong profile (bersyon 4).
settings-soft-proof-enabled = Ipakita ang larawan kung ano ang itsura nito kapag na-print
settings-soft-proof-no-profile = Profile: Walang profile
settings-soft-proof-profile = Profile: { $file-name }
settings-soft-proof-profile-hint = Ang ICC profile ng printer at papel, para sa RGB o CMYK
file-filter-color-profiles = Mga profile ng kulay
settings-soft-proof-intent = Layunin
rendering-intent = { $intent ->
   *[perceptual] Perceptual
    [relative-colorimetric] Relative colorimetric
}
settings-gamut-warning = Babala sa gamut
settings-gamut-warning-hint = I-highlight ang mga kulay na hindi maire-reproduce ng printer.
settings-watermark-enabled = Watermark sa pag-export
settings-watermark-enabled-hint = Inilalapat sa bawat pag-export. Pinapawalang-bisa ito ng watermark ng isang proyekto.
settings-watermark-text = Teksto
settings-watermark-position = Posisyon
settings-watermark-size = Laki
settings-watermark-size-value = { $scale } ng lapad
settings-watermark-opacity = Opacity
settings-watermark-color = Kulay
watermark-position = { $position ->
   *[top-center] Itaas na gitna
    [top-left] Itaas na kaliwa
    [top-right] Itaas na kanan
    [center-left] Gitnang kaliwa
    [center] Gitna
    [center-right] Gitnang kanan
    [bottom-left] Ibabang kaliwa
    [bottom-center] Ibabang gitna
    [bottom-right] Ibabang kanan
}
watermark-color = { $color ->
   *[white] Puti
    [black] Itim
}

# Assistant and before/after compare feedback. Zero uses a separate complete
# message because English plural rules have no numeric zero category.
status-assistant-changed-library = May binagong assistant sa aklatan
status-assistant-changed = { $count ->
    [one] May binagong isang assistant na larawan
   *[other] May binagong { $count } na larawan ang isang assistant
}
status-assistant-edited-photo = Na-edit ni { $author } ang larawang ito. Maaari mo itong i-undo
status-assistant-edited-photo-default = Na-edit ng isang assistant ang larawang ito. Maaari mo itong i-undo
error-assistant-read-edits = Nabigong basahin ang mga edit na ginawa sa ibang lugar: { $technical-details }
error-edited-elsewhere = Na-edit ang larawan sa ibang lugar sa parehong oras
settings-assistants-title = Mga Assistant
settings-assistants-description = Ang mga assistant na may MCP, tulad ng Claude, ay maaaring mag-import ng mga larawan, maghanap sa iyong aklatan, at mag-rate at mag-edit ng mga larawan. Gumagana rin ito habang bukas ang Lumenark.
settings-assistants-allow-changes = Payagan ang mga pagbabago
settings-assistants-allow-changes-hint = Hindi kailanman maaaring magtanggal ng mga larawan o magbago ng mga orihinal na file ang mga assistant
settings-assistants-install-instructions = Idagdag ito sa mga setting ng MCP ng iyong assistant, at simulan muli ito:
action-copy = Kopyahin
status-assistant-settings-copied = Kinopya ang mga setting para sa iyong assistant
settings-assistants-privacy = Maaaring ipadala ng mga assistant ang nakikita nila sa kanilang provider, pati na ang mga preview ng larawan.
settings-assistants-show-changes-hint = Ang ginawa ng mga assistant sa aklatang ito
settings-assistants-show-changes = Ipakita ang mga pagbabago…
status-compare-on = Naka-on ang before/after compare — i-drag ang divider
status-compare-off = Naka-off ang before/after compare

# Opening photos and reports. Paths, filenames, preset names, author/field
# names, and raw diagnostics are values. Report keys are stable app values.
file-filter-photos = Mga Larawan
error-open-photo = Nabigong buksan ang larawan: { $technical-details }
status-opening-photo = Binubuksan ang { $path }…
status-needs-original = Kailangan nito ang orihinal, na nasa ibang kompyuter at wala pa rito
error-open-image = Nabigong buksan ang larawan: { $technical-details }
status-photo-loaded = Na-load: { $filename } ({ $width }x{ $height })
status-photo-loaded-foreign-edits = Na-load: { $filename } ({ $width }x{ $height }). May nahanap na dayuhang edit: { $fields }. Ina-import ang mga sinusuportahang global na field kapag compatible
opening-report-title = { $report-kind ->
   *[develop] Develop compatibility para sa { $filename }
    [combined] Mga ulat ng pag-import para sa { $filename }
    [comments] Mga problema sa pag-import ng komento para sa { $filename }
}
status-project-preset-applied = Inilapat ang preset ng proyekto na "{ $preset-name }"
error-open-compare-photo = Nabigong buksan ang compare na larawan: { $technical-details }
dialog-edits-save-confirm = Hindi na-save ang iyong mga pinakabagong edit: { $technical-details }{ "\u000A\u000A" }Magpatuloy at mawala ang mga ito?
error-file-missing = Nawawala ang file, o hindi nakakonekta ang drive nito: { $path }
error-photo-missing = Nawawala ang larawan, o hindi nakakonekta ang drive nito
error-file-changed = Binago ang file ng ibang programa pagkatapos ng pag-import nito: { $path }
error-project-folder-not-found = Hindi natagpuan ang folder sa disk ng proyektong “{ $project }”: { $path }. Ikonekta ang drive nito, o pumili ng ibang folder sa mga setting ng proyekto
error-image-not-in-catalog = Wala sa katalogo ang larawan: { $image }

# Structured service errors: file operations, backup, destination, camera, and
# import/job state. Paths, camera names, and version numbers are values.
error-backup-missing = Nawala ang backup: { $path }
error-restore-from-itself = Ang file na ito ay ang katalogo mismo. Pumili ng backup
error-damaged-copy = Iba ang kopya sa orihinal na file
error-would-overwrite-original = Tumatangging i-overwrite ang isang orihinal na larawan: { $path }
error-destination-exists = Mayroon nang destination file: { $path }
error-destination-required = Ang mga larawan sa camera o memory card ay dapat kopyahin sa isang folder
error-folder-missing = Hindi umiiral ang folder na ito: { $path }
error-source-missing = Nawawala ang source folder, o hindi nakakonekta ang drive nito: { $path }
error-destination-missing = Nawawala ang destination folder, o hindi nakakonekta ang drive nito: { $path }
error-copy-changed = Mayroon ang aklatan ng larawang ito, ngunit nawawala o nabago ang file nito: { $path }
error-camera-locked = Walang ipinapakitang larawan ang camera. I-unlock ito, at payagan ang access sa mga file kung hinihingi nito
error-camera-in-use = Ginagamit ng ibang programa ang camera. Isara ang mga programang nagpapakita ng mga larawan nito, pagkatapos ikonekta muli ito
error-camera-not-allowed = Hindi pinapayagan ng system ang access sa camera
error-camera-disconnected = Nawala ang koneksyon sa camera
error-camera-missing = Hindi nakakonekta ang camera na ito: { $camera }. Ikonekta ito at buksan, pagkatapos magpatuloy
error-photo-not-on-camera = Wala na sa camera ang larawan
error-job-missing = Wala na ang pag-import na ito
error-job-running = Tumatakbo na ang pag-import na ito
error-job-not-startable = Tapos na ang pag-import na ito
error-job-version = Naimbak ang pag-import na ito ng ibang bersyon ng app (format { $version })

# Remaining structured service errors. Paths, preset/camera names, and
# pre-formatted numbers are values. { $technical-details } is the raw,
# untranslated diagnostic payload of a mixed variant; it is identified as
# technical details and is never claimed as translated.
error-still-shared = Nakabahagi pa rin ang proyekto
error-no-camera-jpeg = Walang JPEG ng camera ang larawang ito
error-destination-on-camera = Nasa camera o memory card ang destination folder
error-camera-not-watchable = Mga folder lamang ang maaaring bantayan, hindi mga camera
error-relative-destination = Kailangan ng destination folder ng kumpletong path
error-nested-rule = Hindi maaaring ibatay ang isang smart folder sa ibang smart folder
error-no-repair-source = Walang ibang bahagi ng larawan na sapat ang laki. Gumamit ng mas maliit na laki
error-repair-not-found = Wala na ang pag-aayos
error-unknown-denoise-network = Ang ingay ng larawang ito ay inalis ng mas bagong bersyon ng app
error-cancelled = Nakansela
error-no-subject = Walang predmetong namumukod-tangi doon. Gumuhit ng mas malapit na kahon sa paligid nito, o gamitin ang brush
error-no-people = Hindi ito nahanap sa larawan. Dapat sapat ang laki at nakikita ang mga tao
error-no-faces = Walang nahanap na mukha sa larawan. Dapat sapat ang laki at nakikita ang mga ito
error-no-sky = Walang nahanap na langit sa larawang ito. Gumamit ng brush o gradient sa halip
error-lens-profile-library-full = Naabot ng library ng profile ng lens ang limitasyon ng file o decoded na laki nito
error-no-lines = Hindi sapat ang malinaw na mga linya. Gumuhit ng ilan sa kahabaan ng mga pader o gilid
error-nothing-to-group = Walang mga layer na pagsasama-samahin
error-reimport-changed = Nagbago ang sidecar o estado ng katalogo pagkatapos ng preview ng re-import: { $path }. I-preview muli
error-file-of-other-photo = Ang file na ito ay kabilang sa ibang larawan ng aklatan: { $path }
error-different-file = Hindi ito ang parehong larawan, dahil iba ang nilalaman nito: { $path }
error-different-kind = Hindi maaaring magpalitan ang isang RAW file at ibang format: { $path }
error-preset-missing = Wala na ang develop preset na "{ $preset }"
error-camera-ambiguous = Maraming camera ng modelong ito ang nakakonekta: { $camera }. Ikonekta lamang ang tama
error-not-a-brush = Ang component ng mask na { $index } ay hindi brush
error-mask-index-out-of-bounds = Ang index ng component ng mask na { $index } ay wala sa saklaw
error-layer-not-found = Hindi natagpuan ang layer: { $layer }
error-not-a-group = Ang layer na { $layer } ay hindi grupo
error-merged-not-added = Na-save ang pinagsamang larawan, ngunit hindi maidagdag sa aklatan: { $technical-details } ({ $path })
error-camera-reported = Nag-ulat ng error ang camera: { $technical-details }
error-job-store = Hindi maimbak ang pag-unlad ng pag-import: { $technical-details }
error-job-damaged = Sira ang file ng pag-import na ito: { $technical-details }
error-network = Nabigo ang AI network: { $technical-details }
# Layer-template file problems. problem-kind selects the branch; problem-index,
# problem-name-debug (Rust {:?} format), problem-version, problem-expected,
# mask-kind, mask-width, and mask-height are raw payloads; technical-details is
# the raw wrapped diagnostic. The wrapper prefix "The template file cannot be
# used: " matches the previous ServiceError Display. The problem() prefix
# "template {index} {name:?}: " is baked into each applicable branch,
# byte-identical to the previous flattened strings.
error-template-file = Hindi magamit ang template file: { $problem-kind ->
    [no-templates-to-export] walang mga template na i-e-export
    [export-serialization] { $technical-details }
    [import-json-parse] { $technical-details }
    [import-deserialization] { $technical-details }
    [not-json-object] hindi JSON object ang file
    [no-valid-format] walang valid na format ang file
    [wrong-file-kind] ibang uri ng file ito
    [no-valid-version] walang valid na bersyon ang file
    [unsupported-version] hindi sinusuportahang bersyon ng layer-template file na { $problem-version }; inaasahan ang { $problem-expected }
    [no-template-array] walang template array ang file
    [no-templates] walang lamang template ang file
    [template-not-object] ang template na { $problem-index } ay hindi JSON object
    [template-unknown-fields] ang template na { $problem-index } ay may hindi kilala o nawawalang field
    [name-empty-or-whitespace] template { $problem-index } { $problem-name-debug }: walang laman ang pangalan o may nakapaligid na whitespace
    [source-size-invalid] template { $problem-index } { $problem-name-debug }: dapat finite at positibo ang laki ng source
    [mask-image] template { $problem-index } { $problem-name-debug }: { $mask-kind ->
        [no-image] walang larawan ang isang subject mask
        [not-an-object] hindi object ang larawan ng isang subject mask
        [no-valid-width] walang valid na lapad ang isang subject mask
        [no-valid-height] walang valid na taas ang isang subject mask
        [invalid-dimensions] invalid na mga dimensyon ng subject mask na { $mask-width }×{ $mask-height }
        [no-valid-runs] walang valid na run ang isang subject mask
        [incomplete-run] may hindi kumpletong run ang isang subject mask
        [invalid-value] may invalid na value ang isang subject mask
        [invalid-run-length] may invalid na haba ng run ang isang subject mask
        [too-large] masyadong malaki ang isang subject mask
        [runs-dont-match-dimensions] hindi tumutugma ang mga run ng isang subject mask sa mga dimensyon nito
        [expanded-masks-too-large] masyadong malaki ang mga pinalawak na mask
        [expanded-masks-exceed-limit] lumalampas sa 64 MiB ang mga pinalawak na subject mask
       *[mask-image-raw] { $technical-details }
    }
    [edit-graph-parse] template { $problem-index } { $problem-name-debug }: { $technical-details }
    [settings-outside-layers] template { $problem-index } { $problem-name-debug }: naglalaman ang edit graph ng mga setting sa labas ng layer stack
    [no-layers] template { $problem-index } { $problem-name-debug }: walang lamang layer ang template
    [layer-count-mismatch] template { $problem-index } { $problem-name-debug }: hindi tumutugma ang bilang ng layer sa edit graph nito
    [edit-graph-validation] template { $problem-index } { $problem-name-debug }: { $technical-details }
   *[template-file-raw] { $technical-details }
}
error-look-file = Hindi magamit ang “{ $name }”: { $technical-details }
error-lens-profile-file = Hindi magamit ang “{ $name }” bilang profile ng lens: { $technical-details }
error-invalid-parameter = Invalid na parameter: { $technical-details }

# UI-displayed ImageError variants. Paths, format/operation names, and
# pre-formatted numbers are values. { $technical-details } is the raw,
# untranslated diagnostic payload of a mixed variant; it is identified as
# technical details and is never claimed as translated. Only variants with a
# verified mapper-routed UI display path are mapped; internal/log-only/MCP-only
# diagnostics keep the raw fallback. error-image-raw is displayed through the
# ServiceError::Merge delegation (MergeError::Image first-phase);
# ServiceError::Image does not display Raw directly today.
error-image-decode = Nabigong i-decode ang larawan sa { $path }: { $technical-details }
error-image-heif = Nabigong buksan ang { $path }: { $technical-details }
error-image-codec = Nabigong { $operation } ang { $format } sa { $path }: { $technical-details }
error-image-unsupported-format = Hindi sinusuportahang format ng larawan: { $format }
error-image-lens-correction = Nasa labas ng sinusuportahang numeric na saklaw ang pagwawasto ng lens
error-image-io = IO error: { $technical-details }
error-image-invalid-dimensions = Invalid na mga dimensyon ng larawan: { $width }x{ $height }
error-image-raw = Nabigong basahin ang RAW file na { $path }: { $technical-details }

# UI-displayed MergeError variants. { $name } is the file name only, with the
# same file_name fallback as the previous Display (merge.rs:101-103), so the
# output stays byte-identical. { $technical-details } is the raw, untranslated
# diagnostic payload of a mixed variant. Only variants with a verified
# mapper-routed UI display path are mapped; Cancelled keeps the raw fallback
# because the app guard at merge_window.rs:210-212 discards the error when the
# same progress object is cancelled and shows library-status-merging-stopped
# instead. MergeError::Image delegates to the ImageError messages above.
error-merge-count = Pumili mula 2 hanggang { $count } na larawan
error-merge-not-raw = Mga larawang RAW lamang ang maaaring pagsamahin. Hindi RAW ang { $name }
error-merge-other-camera = Galing ang { $name } sa ibang camera
error-merge-other-size = May ibang laki ang { $name }
error-merge-unknown-exposure = Hindi sinasabi ng { $name } kung paano ito na-expose
error-merge-other-scene = Ibang bagay ang ipinapakita ng { $name } kaysa sa iba pang larawan
error-merge-same-exposure = Pareho ang exposure ng mga larawan
error-merge-other-focal-length = Kinunan ang { $name } gamit ang ibang focal length
error-merge-no-overlap = Hindi sapat ang overlap ng { $name } sa iba pang larawan
error-merge-moved = Hindi magkasya ang mga larawan. Maaaring lumipat ang camera sa ibang lugar sa pagitan ng mga ito
error-merge-write = Hindi na-save ang pinagsamang larawan: { $technical-details }

# UI-displayed CatalogError variants. { $path } and { $name } are raw values;
# { $found } and { $supported } are pre-formatted numbers; { $technical-details }
# is the raw, untranslated diagnostic payload of a mixed variant. Only variants
# with a verified mapper-routed UI display path are mapped; AlreadyExists,
# InUse, Io, and Audit keep the raw fallback. The five custom-metadata variants
# stay owned by the custom-metadata messages. CatalogError::Edits(CoreError)
# messages bake in the "Cannot read or write edits: " wrapper prefix.
error-catalog-database = Error sa database: { $technical-details }
error-catalog-not-found = Hindi natagpuan ang katalogo sa path: { $path }
error-catalog-unsupported-version = Mas bago ang bersyon ng schema ng katalogo na { $found } kaysa sa sinusuportahang bersyon na { $supported }
error-catalog-name-exists = Ginagamit na ang pangalang { $name } dito
error-catalog-entry-not-found = Hindi natagpuan ang folder o keyword sa katalogo
error-catalog-inside-itself = Walang maaaring ilipat sa sarili nito
error-catalog-smart-folder = Naglalaman ang isang smart folder ng mga larawang tumutugma sa rule nito, wala nang iba
error-catalog-project-nesting = Dapat manatili ang isang proyekto sa top level, hindi ito maaaring ilipat sa isang folder
error-catalog-rule = Hindi mabasa o maisulat ang rule ng isang smart folder: { $technical-details }
error-catalog-invalid-keyword = Kailangan ng keyword ng pangalan na walang /
error-catalog-damaged = Sira ang katalogo: { $technical-details }
error-catalog-invalid-comment = Invalid na komento: { $technical-details }
error-catalog-edits-serialization = Hindi mabasa o maisulat ang mga edit: Serialization error: { $technical-details }
error-catalog-edits-unsupported-edit-version = Hindi mabasa o maisulat ang mga edit: Gumagamit ang mga edit ng format version { $found }, ngunit sinusuportahan ng app na ito ang hanggang { $supported }
error-catalog-edits-unsupported-capture-time-version = Hindi mabasa o maisulat ang mga edit: Gumagamit ang mga detalye ng capture-time ng bersyon { $found }, ngunit sinusuportahan ng app na ito ang { $supported }
error-catalog-edits-invalid-capture-time-details = Hindi mabasa o maisulat ang mga edit: Invalid na mga detalye ng capture-time: { $technical-details }

# UI-displayed CoreError variants arriving through ServiceError::Template(CoreError).
# These messages bake in the "The template cannot be used: " wrapper prefix.
# Only Serialization and UnsupportedEditVersion have verified mapper-routed UI
# paths (layer_templates.rs:339, :429, :492); all other inner variants keep the
# raw fallback.
error-template-serialization = Hindi magamit ang template: Serialization error: { $technical-details }
error-template-unsupported-edit-version = Hindi magamit ang template: Gumagamit ang mga edit ng format version { $found }, ngunit sinusuportahan ng app na ito ang hanggang { $supported }

# UI-displayed PeopleError variants. PeopleError has a single variant,
# Model(String): the outer structure maps here and { $technical-details } is
# the raw, untranslated payload string, identified as technical details and
# never claimed as translated. Only variants with a verified mapper-routed UI
# display path are mapped (develop/people_tool.rs:261,
# develop/repair_search.rs:332, develop/area_tools.rs:428,
# develop/layer_templates.rs:460, all via show_task_error); the services-side
# batch template path (develop/layer_template.rs:832-834) is log-only and
# stays raw.
error-people-model = Nabigong maghanap sa larawan: { $technical-details }

# Enlargement and progress of prints. "Print" is the module that puts photos on
# pages, for a printer or a PDF file. Paths and printer names are values.
print-enlarge = Palakihin gamit ang AI
print-enlarge-hint = Ang mga larawang may mas kaunting pixel kaysa sa print nito ay nakakakuha ng mga bagong detalye mula sa isang network sa kompyuter na ito, hanggang apat na beses ang lapad. Tumatagal ng ilang segundo para sa bawat larawan na may graphics card, at ilang minuto kung wala. Hindi ito ipinapakita ng preview
print-enlarge-count = { $count ->
    [one] Pinalalaki ang { $count } larawan
   *[other] Pinalalaki ang { $count } larawan
}
print-enlarge-none = Sapat ang pixel ng lahat ng larawan para sa print na ito
print-progress-photo = Larawan { $current } ng { $total }
print-progress-photo-part = Larawan { $current } ng { $total }, { $percent }%
print-progress-pages = Inihahanda ang mga pahina
print-cancel = Kanselahin
print-cancel-hint = Huminto nang hindi nagpi-print o nagsusulat ng file
# A button in the status bar. It stops preparing the current print.
print-stop = Ihinto ang pagpi-print
print-stopping = Hinihinto…
status-print-saved = Na-save sa { $path }
status-print-sent = Naipadala sa { $printer }
status-print-stopped = Nahinto ang pagpi-print
error-print = Nabigo ang pagpi-print: { $technical-details }
error-printer-list = Nabigong ilista ang mga printer: { $technical-details }
# The question when the app is closed while a print is prepared.
closing-print-title = Inihahanda pa rin ang isang print
closing-print-waiting = Isasara ang Lumenark pagkatapos ng print
closing-print-hint = Kung hihinto ka ngayon, walang mai-print o mai-save.

# Backup, restore, add-on reports, and Backup-owned closing dialogs. Paths,
# filenames, backup/add-on names, timestamps, and diagnostics are raw values.
backup-window-title = Mga backup ng katalogo
backup-content = Naglalaman ang isang backup ng iyong aklatan, lahat ng edit, preset, at setting. Pati na rin ang mga na-import na look, profile ng camera at lens, plugin, at ang mga profile ng kulay na pinili mo, ngunit hindi ang mga larawan mismo.
backup-file-filter-catalogs = Mga Katalogo
# { $interval } is a stable BackupInterval key.
backup-interval-name = { $interval ->
    [always] Sa bawat pagkakataon
    [daily] Minsan sa isang araw
    [weekly] Minsan sa isang linggo
   *[never] Kailanman
}
backup-interval-hint = Kung may nagbago mula noong huling backup
# { $kind } is a stable BackupKind key.
backup-kind-name = { $kind ->
    [on-exit] Kapag isinasara
    [manual] Manual
    [before-restore] Bago mag-restore
   *[before-update] Bago ang isang update
}
# { $kind } is a stable AddOnKind key.
backup-add-on-kind-name = { $kind ->
    [look] Look
    [camera-profile] Profile ng camera
   *[plugin] Plugin
}
# { $size } is the raw numeric readout, formatted before localization.
backup-size-kilobytes = { $size } KB
backup-size-megabytes = { $size } MB
backup-ask-when-closing = Magtanong kapag isinasara
backup-ask-me = Tanungin ako
backup-and-keep = at itago
backup-keep-hint = Tinatanggal ang mas matatanda, maliban sa mga ginagawa mo rito
backup-folder-button = Polder…
backup-folder-hint = Pumili ng isa sa ibang drive, sakaling masira ito
backup-default-folder = Predefinido
backup-back-up-now = Mag-back up ngayon
backup-no-backups = Walang mga backup sa folder na ito.
backup-restore-button = I-restore…
backup-restore-from-file = I-restore mula sa file…
backup-restore-from-file-hint = Halimbawa pagkatapos lumipat sa ibang kompyuter
backup-restore-page-button = Mag-restore ng backup…
backup-progress = Ine-back up ang katalogo…
backup-restoring-progress = Ini-restore ang katalogo…
backup-update-progress = Ine-back up ang aklatan bago ito i-update…
backup-status-backed-up = Na-back up sa { $path }
backup-status-updated = Na-update ang aklatan para sa bersyong ito. Nasa { $path } ang isang backup
backup-close-hub-recovery = I-save ang recovery code ng Hub bago mo isara ang Lumenark
backup-catalog-restore-hint = Mag-restore ng backup upang magpatuloy. Itatago ang sirang katalogo.
# Error messages use stable structured-kind keys. The raw branch is an
# unstructured diagnostic and remains verbatim technical details. Path,
# version, and diagnostic arguments are raw values, never translated prose.
backup-error-update = { $kind ->
    [restore-from-itself] Ang file na ito ay ang katalogo mismo. Pumili ng backup
    [backup-missing] Nawala ang backup: { $path }
    [damaged-copy] Iba ang kopya sa orihinal na file
    [catalog-unsupported-version] Mas bago ang bersyon ng schema ng katalogo na { $found } kaysa sa sinusuportahang bersyon na { $supported }
    [catalog-not-found] Hindi natagpuan ang katalogo sa path: { $path }
    [catalog-in-use] Ginagamit ang katalogo
    [catalog-damaged] Sira ang katalogo: { $technical-details }
   *[raw] { $technical-details }
}
backup-error-closing = { $kind ->
    [restore-from-itself] Ang file na ito ay ang katalogo mismo. Pumili ng backup
    [backup-missing] Nawala ang backup: { $path }
    [damaged-copy] Iba ang kopya sa orihinal na file
    [catalog-unsupported-version] Mas bago ang bersyon ng schema ng katalogo na { $found } kaysa sa sinusuportahang bersyon na { $supported }
    [catalog-not-found] Hindi natagpuan ang katalogo sa path: { $path }
    [catalog-in-use] Ginagamit ang katalogo
    [catalog-damaged] Sira ang katalogo: { $technical-details }
   *[raw] { $technical-details }
}
backup-error-create = { $kind ->
    [restore-from-itself] Nabigong i-back up ang katalogo: Ang file na ito ay ang katalogo mismo. Pumili ng backup
    [backup-missing] Nabigong i-back up ang katalogo: Nawala ang backup: { $path }
    [damaged-copy] Nabigong i-back up ang katalogo: Iba ang kopya sa orihinal na file
    [catalog-unsupported-version] Nabigong i-back up ang katalogo: Mas bago ang bersyon ng schema ng katalogo na { $found } kaysa sa sinusuportahang bersyon na { $supported }
    [catalog-not-found] Nabigong i-back up ang katalogo: Hindi natagpuan ang katalogo sa path: { $path }
    [catalog-in-use] Nabigong i-back up ang katalogo: Ginagamit ang katalogo
    [catalog-damaged] Nabigong i-back up ang katalogo: Sira ang katalogo: { $technical-details }
   *[raw] Nabigong i-back up ang katalogo: { $technical-details }
}
backup-error-list = { $kind ->
    [restore-from-itself] Nabigong basahin ang folder ng backup: Ang file na ito ay ang katalogo mismo. Pumili ng backup
    [backup-missing] Nabigong basahin ang folder ng backup: Nawala ang backup: { $path }
    [damaged-copy] Nabigong basahin ang folder ng backup: Iba ang kopya sa orihinal na file
    [catalog-unsupported-version] Nabigong basahin ang folder ng backup: Mas bago ang bersyon ng schema ng katalogo na { $found } kaysa sa sinusuportahang bersyon na { $supported }
    [catalog-not-found] Nabigong basahin ang folder ng backup: Hindi natagpuan ang katalogo sa path: { $path }
    [catalog-in-use] Nabigong basahin ang folder ng backup: Ginagamit ang katalogo
    [catalog-damaged] Nabigong basahin ang folder ng backup: Sira ang katalogo: { $technical-details }
   *[raw] Nabigong basahin ang folder ng backup: { $technical-details }
}
backup-error-restore = { $kind ->
    [restore-from-itself] Hindi na-restore ang katalogo: Ang file na ito ay ang katalogo mismo. Pumili ng backup
    [backup-missing] Hindi na-restore ang katalogo: Nawala ang backup: { $path }
    [damaged-copy] Hindi na-restore ang katalogo: Iba ang kopya sa orihinal na file
    [catalog-unsupported-version] Hindi na-restore ang katalogo: Mas bago ang bersyon ng schema ng katalogo na { $found } kaysa sa sinusuportahang bersyon na { $supported }
    [catalog-not-found] Hindi na-restore ang katalogo: Hindi natagpuan ang katalogo sa path: { $path }
    [catalog-in-use] Hindi na-restore ang katalogo: Ginagamit ang katalogo
    [catalog-damaged] Hindi na-restore ang katalogo: Sira ang katalogo: { $technical-details }
   *[raw] Hindi na-restore ang katalogo: { $technical-details }
}
backup-catalog-open-status = { $kind ->
    [restore-from-itself] Hindi available ang katalogo, hindi mai-save ang mga edit: Ang file na ito ay ang katalogo mismo. Pumili ng backup
    [backup-missing] Hindi available ang katalogo, hindi mai-save ang mga edit: Nawala ang backup: { $path }
    [damaged-copy] Hindi available ang katalogo, hindi mai-save ang mga edit: Iba ang kopya sa orihinal na file
    [catalog-unsupported-version] Hindi available ang katalogo, hindi mai-save ang mga edit: Mas bago ang bersyon ng schema ng katalogo na { $found } kaysa sa sinusuportahang bersyon na { $supported }
    [catalog-not-found] Hindi available ang katalogo, hindi mai-save ang mga edit: Hindi natagpuan ang katalogo sa path: { $path }
    [catalog-in-use] Hindi available ang katalogo, hindi mai-save ang mga edit: Ginagamit ang katalogo
    [catalog-damaged] Hindi available ang katalogo, hindi mai-save ang mga edit: Sira ang katalogo: { $technical-details }
   *[raw] Hindi available ang katalogo, hindi mai-save ang mga edit: { $technical-details }
}
backup-catalog-open-problem = { $kind ->
    [restore-from-itself] Hindi mabuksan ang katalogo: Ang file na ito ay ang katalogo mismo. Pumili ng backup
    [backup-missing] Hindi mabuksan ang katalogo: Nawala ang backup: { $path }
    [damaged-copy] Hindi mabuksan ang katalogo: Iba ang kopya sa orihinal na file
    [catalog-unsupported-version] Hindi mabuksan ang katalogo: Mas bago ang bersyon ng schema ng katalogo na { $found } kaysa sa sinusuportahang bersyon na { $supported }
    [catalog-not-found] Hindi mabuksan ang katalogo: Hindi natagpuan ang katalogo sa path: { $path }
    [catalog-in-use] Hindi mabuksan ang katalogo: Ginagamit ang katalogo
    [catalog-damaged] Hindi mabuksan ang katalogo: Sira ang katalogo: { $technical-details }
   *[raw] Hindi mabuksan ang katalogo: { $technical-details }
}
closing-backup-question = I-back up ang katalogo bago isara?
closing-backup-accept = Mag-back up at isara
closing-backup-without = Isara nang walang backup
closing-backup-failed-title = Hindi na-back up ang katalogo
closing-backup-close-anyway = Isara pa rin
closing-export-title = Ine-export pa rin ang mga larawan
closing-export-waiting-current = Isasara ang Lumenark pagkatapos ng kasalukuyang larawan
closing-export-waiting = Isasara ang Lumenark pagkatapos ng pag-export
closing-export-hint = Kung hihinto ka ngayon, maaari mong ipagpatuloy ang natitira sa susunod.
closing-work-finish = Tapusin, pagkatapos isara
closing-work-stop = Huminto at isara
closing-work-cancel-hint = Huwag isara
updating-failed-title = Hindi na-back up ang aklatan
updating-warning = Kailangang i-update ng bersyong ito ng Lumenark ang iyong aklatan. Hindi ito mabubuksan ng mas matatandang bersyon pagkatapos, at kung walang backup hindi ka makakabalik.
updating-continue = Mag-update nang walang backup
updating-close = Isara ang Lumenark
# { $name } is a raw chosen filename; { $time } is a raw formatted timestamp.
backup-restore-file-question = I-restore ang { $name }?
backup-restore-list-question = I-restore ang backup mula { $time }?
backup-restore-question-text = Babalik ang aklatan at lahat ng edit sa kung paano sila noon. Mawawala ang mga pagbabago mula noon, maliban kung i-restore mo ang backup na ginagawa ngayon. Hindi nagbabago ang mga file ng larawan. Nililinis ang kasaysayan ng pag-import, pati na ang mga pag-import na hindi pa tapos.
backup-restore-accept = I-restore
backup-restore-with-settings = I-restore din ang mga setting at preset
backup-restore-with-settings-hint = Nagdadagdag din ng mga nawawalang profile ng kulay (ICC). Mananatili ang mga setting ng mga backup
backup-restore-missing-add-ons = Palaging idinadagdag ang mga nawawalang look, profile ng camera, at plugin.
# One complete message owns all restore-report punctuation and word order.
# Presence keys are stable: zero/nonzero, missing/other, and none/present.
# { $count } and { $added } are numeric plural operands. { $added } is only an
# aggregate count: these legacy aggregate branches do not claim per-kind counts.
# { $damaged } is a raw path; { $problem } is rendered from its own stable status.
backup-restore-summary = Na-restore ang katalogo, na may { $count ->
    [one] { $count } larawan
   *[other] { $count } larawan
}{ $damaged-kind ->
    [zero] { "" }
   *[nonzero] . Itinatago ang sira bilang { $damaged }
}{ $settings-kind ->
    [missing] . Walang setting at preset ang backup
   *[other] { "" }
}{ $problem-kind ->
    [none] { "" }
   *[present] . { $problem }
}{ $added-kind ->
    [zero] { "" }
   *[nonzero] . Idinagdag ang { $added ->
        [one] { $added } look, profile, o plugin
       *[other] { $added } look, profile, o plugin
    }
}
backup-settings-restore-failed = Hindi na-restore ang mga setting at preset: { $technical-details }
backup-add-ons-title = Maaaring magmukhang iba ang ilang larawan
backup-add-ons-missing-label = Ginagamit ng mga larawan ang mga ito, ngunit wala ang mga ito sa kompyuter na ito:
backup-add-ons-missing-help = Mag-import ng mga look at profile ng camera sa ilalim ng “Looks” sa Develop, at mag-install ng mga plugin sa mga setting. Pinapanatili ng mga larawan ang kanilang mga edit, at magmumukhang tulad ng dati pagkatapos.
backup-add-ons-failed-label = Sira ang mga ito sa backup, o hindi ma-save:
backup-add-ons-other-versions-label = Naka-install ang mga plugin na ito sa ibang bersyon, na itinago:
backup-add-on-failure-look-list = ang listahan ng mga look
backup-add-on-failure-plugin-disabled-list = ang listahan ng mga plugin na naka-off
# Raw names and freshly rendered stable failure descriptions use these complete
# list messages. The recursive `rest` value is never cached.
backup-add-on-list-one = { $name }
backup-add-on-list-two = { $first }, { $second }
backup-add-on-list-many = { $first }, { $rest }

# Shared with the parent Import session; integration keeps one copy of each.
# { $technical-details } is a raw, untranslated diagnostic, identified as
# technical details and never claimed as translated.
technical-details = Mga teknikal na detalye: { $technical-details }

# One foreign develop field issue. { $property } and { $value } are raw,
# untranslated values. { $kind } is a stable app-side key. { $value-kind } is
# "zero" without a value and "nonzero" with one; the punctuation is in
# placeables so no quotation marks render literally.
develop-field-issue = { $property }: { $kind ->
    [invalid-value] invalid na value
    [out-of-range] nasa labas ng sinusuportahang saklaw
    [duplicate-property] duplicate na property
    [unsupported-process-version] hindi sinusuportahang bersyon ng proseso
    [missing-process-version] nawawala ang bersyon ng proseso
    [conflicting-settings] magkakasamang setting
    [native-graph-present] mas nauuna ang native na edit graph ng Lumenark
    [catalog-conflict] kailangan ng tahasang kumpirmasyon ang mga edit ng katalogo
   *[unsupported-field] hindi sinusuportahang develop field
}{ $value-kind ->
    [zero] { "" }
   *[nonzero] { " (" }{ $value }{ ")" }
}

# Shared count messages; integration keeps one copy of each. Photo-only counts
# use status-photo-count above.
status-video-count = { $count ->
    [one] { $count } video
   *[other] { $count } video
}
status-photo-and-video-count = { $photos ->
    [one] { $photos } larawan
   *[other] { $photos } larawan
} at { $videos ->
    [one] { $videos } video
   *[other] { $videos } video
}

# Generic action labels shared by several Library dialogs.
action-save = I-save
action-add = Idagdag
action-delete = Tanggalin
action-edit = I-edit
action-remove = Alisin
action-replace = Palitan
action-rename = Palitan ang pangalan
action-change = Baguhin
action-stop = Ihinto
action-merge = Pagsamahin
library-stopping = Hinihinto…

# Library module: the view, grid, loupe, and compare. Filenames, paths, and
# raw diagnostics are values, not translated fragments.
library-error-read = Nabigong basahin ang aklatan: { $technical-details }
library-error-change = Nabigong baguhin ang aklatan: { $technical-details }
library-status-opening-video = Binubuksan ang { $filename } sa video player…
library-status-removed-from-folder = Inalis sa folder: { $count ->
    [one] { $count } larawan
   *[other] { $count } larawan
}
library-status-keyword-removed = Inalis na keyword: { $count ->
    [one] { $count } larawan
   *[other] { $count } larawan
}
library-not-available = Hindi available ang aklatan. Maaari ka pa ring magbukas ng mga indibidwal na larawan.
library-open-photo = Magbukas ng larawan…
library-no-match = Walang larawang tumutugma sa filter.
library-no-photos-here = Walang mga larawan dito. Mag-drag ng ilan papunta sa isang folder upang idagdag ang mga ito.
library-empty = Walang laman ang iyong aklatan
library-import-photos = Mag-import ng mga larawan…
library-copy-badge = Kopya { $variant }
library-new-feedback-badge = 💬 { $count } bago
library-missing = Nawawala
library-open = Buksan
library-export = I-export…
library-export-hint = I-export ang mga napiling larawan
library-edits-menu = Mga Edit
library-edits-menu-hint = Kopyahin at i-paste ang mga edit, gumamit ng mga preset, o i-reset
library-folders-menu = Mga Folder
library-change-capture-time = Baguhin ang capture time…
library-change-capture-time-hint = Kung mali ang orasan ng camera
library-remove-from-library = Alisin sa aklatan…
library-delete-from-disk = ⚠ Tanggalin sa disk…
library-delete-from-disk-hint = Ilipat ang mga orihinal, XMP sidecar, at RAW+JPEG companion sa OS trash. Hindi ito pagtanggal na katalogo lamang
library-open-hint-video = I-play ang video na ito sa default na player ng system
library-open-hint-awaited = Ipakita ang preview ng larawang ito
library-open-hint-edit = I-edit ang larawang ito
library-no-preview = Walang preview
library-missing-codec-heic = { $os ->
    [linux] Kailangan ng mga larawang HEIC ang libheif na may decoder para sa HEVC. Sa Fedora, i-install ang libheif-freeworld mula sa RPM Fusion; sa Ubuntu at Debian, ang libheif1 at libheif-plugin-libde265. Pagkatapos, i-restart ang app
    [windows] Kailangan ng mga larawang HEIC ang “HEIF Image Extensions” at “HEVC Video Extensions” mula sa Microsoft Store. Pagkatapos, i-restart ang app
    [macos] Kailangan ng mga larawang HEIC ang system HEVC decoder. Pagkatapos, i-restart ang app
   *[other] Hindi mabuksan ang mga larawang HEIC sa system na ito
}
library-missing-codec-avif = { $os ->
    [linux] Kailangan ng mga larawang AVIF ang libheif na may AV1 decoder. I-install ang libheif at ang AV1 decoder plugin nito (magkakaiba ang mga pangalan ng package ayon sa distribution). Pagkatapos, i-restart ang app
    [windows] Kailangan ng mga larawang AVIF ang libheif na may naka-install na AV1 decoder. Pagkatapos, i-restart ang app
    [macos] Kailangan ng mga larawang AVIF ang libheif na may naka-install na AV1 decoder. Pagkatapos, i-restart ang app
   *[other] Kailangan ng mga larawang AVIF ang libheif na may naka-install na AV1 decoder. Pagkatapos, i-restart ang app
}
library-missing-codec-jxl = { $os ->
    [linux] Kailangan ng mga larawang JPEG XL ang libjxl. Sa Fedora, i-install ang libjxl; sa Ubuntu at Debian, ang libjxl0.7 o libjxl0.11. Pagkatapos, i-restart ang app
    [windows] Kailangan ng mga larawang JPEG XL ang libjxl. I-install ang JPEG XL library para sa iyong operating system, halimbawa gamit ang Homebrew sa macOS. Pagkatapos, i-restart ang app
    [macos] Kailangan ng mga larawang JPEG XL ang libjxl. I-install ang JPEG XL library para sa iyong operating system, halimbawa gamit ang Homebrew sa macOS. Pagkatapos, i-restart ang app
   *[other] Kailangan ng mga larawang JPEG XL ang libjxl. I-install ang JPEG XL library para sa iyong operating system, halimbawa gamit ang Homebrew sa macOS. Pagkatapos, i-restart ang app
}
library-missing-codec-webp-decode = { $os ->
    [linux] Kailangan ng mga larawang WebP ang libwebp. Sa Fedora, i-install ang libwebp; sa Ubuntu at Debian, ang libwebp7. Pagkatapos, i-restart ang app
    [windows] Kailangan ng mga larawang WebP ang libwebp. I-install ang WebP library para sa iyong operating system, halimbawa gamit ang Homebrew sa macOS. Pagkatapos, i-restart ang app
    [macos] Kailangan ng mga larawang WebP ang libwebp. I-install ang WebP library para sa iyong operating system, halimbawa gamit ang Homebrew sa macOS. Pagkatapos, i-restart ang app
   *[other] Kailangan ng mga larawang WebP ang libwebp. I-install ang WebP library para sa iyong operating system, halimbawa gamit ang Homebrew sa macOS. Pagkatapos, i-restart ang app
}
library-missing-codec-webp-export = { $os ->
    [linux] Kailangan ng WebP export ang libwebp at libwebpmux. Sa Fedora, i-install ang libwebp; sa Ubuntu at Debian, ang libwebp7 at libwebpmux3. Pagkatapos, i-restart ang app
    [windows] Kailangan ng WebP export ang libwebp at libwebpmux. I-install ang parehong WebP library para sa iyong operating system, halimbawa gamit ang Homebrew sa macOS. Pagkatapos, i-restart ang app
    [macos] Kailangan ng WebP export ang libwebp at libwebpmux. I-install ang parehong WebP library para sa iyong operating system, halimbawa gamit ang Homebrew sa macOS. Pagkatapos, i-restart ang app
   *[other] Kailangan ng WebP export ang libwebp at libwebpmux. I-install ang parehong WebP library para sa iyong operating system, halimbawa gamit ang Homebrew sa macOS. Pagkatapos, i-restart ang app
}
library-not-for-videos = Gumagana lamang ito sa mga larawan. Mag-double-click ng video upang i-play ito
library-back-to-grid = Bumalik sa grid (Esc)
library-no-reference-photo = Walang reference na larawan
library-loading = Naglo-load…
library-reference = Sanggunian
library-candidate = Kandidato
library-previous-candidate = Nakaraang candidate (left arrow key)
library-next-candidate = Susunod na candidate (right arrow key)
library-right-filename = Kanan: { $filename }
library-no-photo-selected = Walang napiling larawan
library-back-to-grid-button = Bumalik sa grid
library-previous-photo = Nakaraang larawan (left arrow key)
library-next-photo = Susunod na larawan (right arrow key)
library-position-of = { $position } ng { $total }
library-grid = Grid
library-error-compare-preview = Nabigong i-update ang compare preview: { $technical-details }
library-error-preview-update = Nabigong i-update ang preview: { $technical-details }

# Library sidebar: places, folder and keyword trees, and their menus. Node
# names are user content and stay raw. { $shared } is "yes" or "no".
library-watch-folder = Bumantay ng folder…
library-watch-folder-hint = Mag-import ng mga bagong larawan agad-agad kapag lumitaw ang mga ito sa isang folder, halimbawa habang kumukuha ng larawan gamit ang nakakonektang camera
library-find-similar = Maghanap ng magkatulad na larawan…
library-find-similar-hint = Inihahambing kung ano ang itsura ng mga larawang ipinapakita ngayon, halimbawa upang makahanap ng mas maliliit na kopya. Binabasa nito ang bawat larawan nang isang beses, na maaaring tumagal, ngunit walang nagbabago hanggang magpasya ka
library-all-photos = Lahat ng larawan
library-unsorted = Walang folder
library-projects = Mga Proyekto
library-folders = Mga Folder
library-keywords = Mga Keyword
library-projects-empty = Gumawa ng proyekto upang pagsamahin ang isang katawan ng trabaho.
library-folders-empty = Gumawa ng folder, pagkatapos mag-drag ng mga larawan papunta rito.
library-keywords-empty = Pumili ng mga larawan upang lagyan ng mga keyword.
library-project-settings-title = Mga setting ng proyekto
library-default-develop-preset = Default na develop preset
library-default-develop-preset-hint = Inilalapat kapag binuksan ang isang larawang walang edit sa loob ng proyektong ito
library-export-preset = Preset ng pag-export
library-export-preset-hint = Inilalapat kapag ine-export ang mga larawan ng proyektong ito
library-project-disk-folder = Folder sa disk
library-project-disk-folder-hint = Para sa mga file ng proyektong ito, tulad ng mga bagong larawan at pag-export. Mananatili ang mga umiiral na file kung nasaan sila
library-project-disk-folder-none = Wala. Pumili ng folder o ilagay ang path nito
library-project-disk-folder-note = Naglalaman lamang ito ng mga file. Mananatili ang mga edit, rating, at keyword sa aklatan, kaya hindi naglalaman ang mga ito ang isang kopya ng folder.
library-project-originals-name = Subfolder para sa mga bagong larawan
library-project-exports-name = Subfolder para sa mga pag-export
library-project-folder-used = Ang folder na ito ay kabilang sa proyektong “{ $project }”, nasa loob ng folder nito, o naglalaman nito. Pumili ng iba.
library-project-folder-names = Kailangan ng mga subfolder ng dalawang magkaibang pangalan na walang karakter tulad ng / o :
library-project-folder-missing = Hindi umiiral ang folder na ito at ang nakapaligid dito, o hindi nakakonekta ang kanilang drive.
library-project-folder-relative = Ilagay ang buong path ng folder.
library-project-folder-on-camera = Nasa camera o memory card ang folder na ito. Pumili ng isa sa kompyuter na ito o sa ibang drive.
library-project-folder-failed = Hindi magawa ang folder: { $technical-details }
library-project-folder-lost = Wala ang folder ng proyektong ito. Maaaring hindi nakakonekta ang drive nito. Kung inilipat o pinalitan ng pangalan ito, piliin ang bagong lugar nito at i-save: mahahanap muli doon ang mga larawang may parehong nilalaman.
library-project-all-inside = Lahat ng larawan ng proyektong ito ay nakaimbak dito
library-project-elsewhere = { $count } sa { $total } na larawan ang nakaimbak sa ibang lugar
library-show-them = Ipakita ang mga ito
library-only-elsewhere = Mga larawan lamang sa labas ng folder sa disk ng proyekto ang ipinapakita
library-show-all-again = Ipakita lahat
library-status-already-in = Nasa { $name } na
library-status-added-to = Idinagdag ang { $count ->
    [one] { $count } larawan
   *[other] { $count } larawan
} sa { $name }
library-delete-smart-folder-title = Tanggalin ang smart folder na { $name }?
library-delete-smart-folder-text = { $shared ->
    [yes] Mananatili ang lahat ng larawan sa aklatan. Hindi na ito sini-sync dito, ngunit mananatili sa Hub at sa iba pang kompyuter. Maaari mo itong i-undo hanggang isara mo ang Lumenark.
   *[no] Mananatili ang lahat ng larawan sa aklatan. Maaari mo itong i-undo hanggang isara mo ang Lumenark.
}
library-delete-folder-title = Tanggalin ang folder na { $name }?
library-delete-folder-text = { $shared ->
    [yes] Tinatanggal din ang mga subfolder nito. Mananatili ang lahat ng larawan sa aklatan. Hindi na ito sini-sync dito, ngunit mananatili sa Hub at sa iba pang kompyuter. Maaari mo itong i-undo hanggang isara mo ang Lumenark.
   *[no] Tinatanggal din ang mga subfolder nito. Mananatili ang lahat ng larawan sa aklatan. Maaari mo itong i-undo hanggang isara mo ang Lumenark.
}
library-delete-keyword-title = Tanggalin ang keyword na { $name }?
library-delete-keyword-text = Inalis ito sa lahat ng larawan, kasama ang mga keyword sa loob nito. Mananatili ang mga larawan sa aklatan. Maaari mo itong i-undo hanggang isara mo ang Lumenark.
library-folders-hint = Umiiral lamang ang mga folder sa Lumenark. Maaaring nasa ilang folder ang isang larawan, at hindi kailanman inililipat ang file nito
library-keywords-hint = Nakikita rin ang isang larawang may keyword sa pamamagitan ng mga keyword sa paligid nito
library-header-menu-hint = Baguhin kung ano ang napili sa ibaba
library-header-menu-disabled-hint = Pumili muna ng isang bagay sa ibaba
library-new-folder-hint = Bagong folder
library-new-keyword-hint = Bagong keyword
library-shared-project-locked = Hindi mo mababago ang nakabahaging proyektong ito
library-shared-project-menu = Nakabahaging proyekto…
library-invite-members = Mag-imbita at mga miyembro…
library-members = Mga Miyembro…
library-sync-now = I-sync ngayon
library-stop-sharing = Ihinto ang pagbabahagi…
library-leave = Umalis…
library-share = Ibahagi…
library-edit-rule = I-edit ang rule
library-project-settings-menu = Mga setting ng proyekto…
library-import-into-folder = Mag-import sa folder…
library-new-subfolder = Bagong subfolder
library-new-keyword-inside = Bagong keyword sa loob
library-move-to = Ilipat sa
library-top-level = Pinakamataas na antas
library-merge-into = Pagsamahin sa
library-merge-into-hint = Palitan ang keyword na ito ng iba sa lahat ng larawan
library-delete-menu = Tanggalin…
library-none-choice = — wala —

# Library filter bar and smart-folder rule editing. { $color } is a stable
# app-side key (the canonical catalog value), not translated data.
library-search-hint = Maghanap
library-at-least = Hindi bababa sa
library-flag-picks = Mga Pick
library-flag-none = Walang flag
library-flag-rejects = Mga Reject
library-flag-pick = Pili
library-flag-reject = Tanggi
library-date-from = Mula
library-date-to = hanggang
library-any-time = Anumang oras
library-last-days = Huling { $days } araw
library-any-camera = Anumang camera
library-any-lens = Anumang lens
library-selected-cameras = { $count } camera
library-selected-lenses = { $count } lens
library-clear-filter = Linisin ang filter
library-shown-selected = { $shown } sa { $total } ang ipinapakita, { $selected } ang napili
library-select-all = Piliin lahat
library-select-none = Huwag pumili
library-save-as-smart-folder = I-save bilang smart folder
library-save-as-smart-folder-hint = Isang folder na palaging naglalaman ng mga larawang ipinapakita ngayon, at ng mga bago na tumutugma
library-rule-of = Rule ng { $name }:
library-rule-hint = Pumili ng folder o keyword sa kaliwa, at isang filter sa itaas.
library-save-rule = I-save ang rule
library-save-rule-disabled-hint = Hindi maaaring ibatay ang isang smart folder sa ibang smart folder
library-match-all = Lahat
library-match-all-hint = Dapat matugunan ang lahat ng kondisyon (AND)
library-match-any = Anuman
library-match-any-hint = Maaaring matugunan ang anumang kondisyon (OR)
library-photo-size-hint = Laki ng mga larawan
library-second-window-hint = Ipakita ang napiling larawan nang malaki sa ibang screen
library-second-window = Ikalawang window
library-focus-mode-hint = Ipakita lamang ang larawan, walang mga panel
library-focus-mode = Mode ng focus
library-select-photo-first = Pumili muna ng larawan
library-compare = Ihambing
library-compare-hint = Ihambing ang dalawang larawan nang magkabi-kabila
library-loupe = Loupe
library-loupe-hint = Ipakita ang napiling larawan nang malaki
library-grid-hint = Ipakita ang maliliit na larawan
library-date-hint = Taon-buwan-araw
library-color-label = { $color ->
    [red] Pula
    [orange] Orange
    [yellow] Dilaw
    [green] Berde
    [blue] Asul
    [purple] Lila
   *[magenta] Magenta
}

# Library details panel. Keyword paths and file names are user content.
library-select-photo-hint = Pumili ng larawan upang i-rate ito o idagdag sa mga folder.
library-double-click-hint = Mag-double-click ng larawan upang i-edit ito, o ng video upang i-play ito.
library-edits-menu-button = Mga Edit ⏷
library-folders-menu-button = Mga Folder ⏷
library-shared-no-edit = Hindi mo mae-edit ang ilan sa mga larawang ito ng mga nakabahaging proyekto.
library-suggest-keywords = Magmungkahi ng mga keyword
library-suggest-keywords-hint = Hayaan ang AI na maghanap ng mga keyword para sa mga napiling larawan
library-file-missing = Nawawala ang file
library-file = File
library-jpeg = JPEG
library-taken = Kinunan
library-size = Laki
# An example of a keyword below another one.
library-keyword-example-hint = Mga Lugar/Italya
library-keyword-remove-hint = { $path }{ "\u000A" }I-click upang alisin
library-keyword-removable = { $name } ✖
library-keyword-removable-count = { $name } ({ $count }) ✖
library-new-folder-button = + Bagong folder
library-remove-from-folder = Alisin sa folder na ito
library-remove-from-folder-hint = Mananatili ang larawan sa aklatan at sa iba pang folder nito

# Library capture-time dialog. Dates, offsets, and zone names are raw values;
# EXIF and XMP are technical tokens.
library-capture-time-title = Baguhin ang capture time ng { $count ->
    [one] { $count } larawan
   *[other] { $count } larawan
}
library-capture-time-originals-stay = Mananatili ang mga orihinal na file.
library-capture-time-local-unchanged = Hindi nagbabago ang mga lokal na halaga ng petsa at oras.
library-unknown = Hindi alam
library-new-utc-offset = Bagong UTC offset: { $offset }
library-capture-time-restore-original = I-restore ang halaga ng orihinal na file, kasama ang offset at zone nito.
library-capture-time-offset-error = Maglagay ng offset tulad ng +02:00 o -05:30, o iwanang walang laman
library-capture-time-exact-error = Maglagay ng petsa at oras tulad ng 2025-12-31 18:30:00
library-reset-to-original = I-reset sa orihinal
library-move-by-amount = Ilipat ng isang halaga
library-move-by-amount-hint = Halimbawa pagkatapos ng isang biyahe na may maling time zone
library-later = Mamaya
library-earlier = Mas maaga
library-days = Mga Araw
library-hours = Mga Oras
library-minutes = Mga Minuto
library-seconds = Mga Segundo
library-exact-time-of-photo = Ilagay ang eksaktong oras ng isang larawan
library-exact-time-hint = Halimbawa ng isang orasan sa larawan, o mula sa ibang camera
library-others-move-same = Gumagalaw ang iba ng parehong halaga.
library-year-month-day-hours-minutes = Taon-buwan-araw oras:minuto
library-change-utc-offset = Baguhin ang UTC offset
library-change-utc-offset-hint = Halimbawa +02:00 o -05:30. Hindi kino-convert ang mga pinangalanang zone.
library-offset-empty-hint = Iwanang walang laman kapag hindi alam ang offset. Hindi nagbabago ang mga lokal na oras.
library-same-offset-all = Inilalapat ang parehong offset sa bawat napiling larawan.
library-previous-photo-hint = Nakaraang larawan
library-next-photo-hint = Susunod na larawan
library-photo = Larawan
library-now = Ngayon
library-new = Bago
library-stays-as-it-is = Mananatili
library-and-more = At { $count } pa
library-no-time-to-change = Walang oras na babaguhin, kaya mananatili ang mga ito: { $count ->
    [one] { $count } larawan
   *[other] { $count } larawan
}
library-status-capture-time-changed = Nabago ang capture time: { $count ->
    [one] { $count } larawan
   *[other] { $count } larawan
}
library-status-capture-time-offset-changed = Nabago ang offset ng capture time: { $count ->
    [one] { $count } larawan
   *[other] { $count } larawan
}
library-status-capture-time-reset = Na-reset ang capture time: { $count ->
    [one] { $count } larawan
   *[other] { $count } larawan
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
        [estimated] tinatayang mula sa pagbabago ng file
        [edited] na-edit
       *[legacy] legacy
    }
    [offset-provenance] { $time } — { $offset }, { $provenance-kind ->
        [none] { "" }
        [exif] EXIF
        [xmp] XMP
        [estimated] tinatayang mula sa pagbabago ng file
        [edited] na-edit
       *[legacy] legacy
    }
    [zone-provenance] { $time } — { $zone }, { $provenance-kind ->
        [none] { "" }
        [exif] EXIF
        [xmp] XMP
        [estimated] tinatayang mula sa pagbabago ng file
        [edited] na-edit
       *[legacy] legacy
    }
   *[offset-zone-provenance] { $time } — { $offset }, { $zone }, { $provenance-kind ->
        [none] { "" }
        [exif] EXIF
        [xmp] XMP
        [estimated] tinatayang mula sa pagbabago ng file
        [edited] na-edit
       *[legacy] legacy
    }
}

# Library comment thread. Author names and comment bodies are user content.
library-comments = Mga Komento
library-comments-multiple = Ine-edit ang mga komento nang isang larawan sa isang pagkakataon. Pumili ng isang larawan upang basahin at isulat ang mga komento nito.
library-comments-video = Walang komento ang mga video sa bersyong ito.
library-no-comments-yet = Wala pang komento.
library-comment-signed-hint = Nilalagdaan ang mga bagong komento ng “{ $author }”. Baguhin ang pangalan sa mga setting ng Kolaborasyon.
library-write-comment = Sumulat ng komento
library-delete-comment-question = Tanggalin ang komentong ito?
library-status-comment-added = Idinagdag ang komento
library-status-comment-saved = Na-save ang komento
library-status-comment-deleted = Tinanggal ang komento

# Library description and custom-field editors. { $field } and { $name } are
# stable keys or raw user content; custom field labels are user content.
library-description-field = { $field ->
    [title] Pamagat
    [caption] Caption
    [creator] Gumawa
   *[copyright] Copyright
}
library-description-field-in-text = { $field ->
    [title] pamagat
    [caption] caption
    [creator] gumawa
   *[copyright] copyright
}
library-gps-location-in-text = Lokasyon ng GPS
library-custom-field = Custom na field
library-custom-field-in-text = “{ $name }”
library-remove-field-hint = Alisin ang { $field }
library-status-description-changed = { $field-kind ->
    [fixed] { $field ->
        [title] Pamagat
        [caption] Caption
        [creator] Gumawa
        [location] GPS
       *[copyright] Copyright
    }
    [custom] { $name }
   *[custom-missing] Custom na field
} nabago: { $count ->
    [one] { $count } larawan
   *[other] { $count } larawan
}
library-remove-field-question = Alisin ang { $field } ng { $count ->
    [one] { $count } larawan
   *[other] { $count } larawan
}?
library-replace-field-question = Palitan ang { $field } ng { $count ->
    [one] { $count } larawan
   *[other] { $count } larawan
}?
library-description-question-text = Mayroon nang ilan sa mga ito.
library-fill-creator-copyright = Punan ang gumawa at copyright
library-fill-creator-copyright-hint = Gamitin ang mga teksto ng mga setting kung saan nawawala ang mga ito
library-status-creator-copyright-changed = Gumawa at copyright: { $count ->
    [one] { $count } larawan
   *[other] { $count } larawan
} nabago
library-custom-fields-button = Mga custom na field…
library-custom-fields-hint = Magdagdag ng mga field para sa ibang impormasyon, tulad ng isang kliyente o numero ng trabaho
library-fill-in-menu = Punan ⏷
library-fill-in-hint = Gumamit ng template para sa mga custom na field na wala pang value
library-status-template-nothing = { $name }: walang dapat punan
library-status-template-changed = { $name }: { $count ->
    [one] { $count } larawan
   *[other] { $count } larawan
} nabago
library-error-gps-location = Hindi ito lokasyon ng GPS: gumamit ng mga degree tulad ng 48.505, 2.26
library-different-values = Iba't ibang value
library-location-hint = Tulad ng 48.505, 2.26
library-error-find-photos-without-metadata = Nabigong maghanap ng mga larawang walang metadata: { $technical-details }
library-error-read-photos-metadata = Nabigong basahin ang metadata ng mga larawan: { $technical-details }
library-template-added-hint = Idinagdag sa mga na-import na larawang walang gumawa o copyright.
library-your-name-hint = Ang iyong pangalan
library-copyright-hint = © { "{year}" } Ang iyong pangalan
library-year-hint = Ang { "{year}" } ay ang taon kung kailan kinunan ang isang larawan.

# Library photo merging. { $kind } and { $projection } are stable app-side
# keys; file names are raw values.
library-merge-to-hdr = Pagsamahin sa HDR…
library-merge-to-hdr-hint = Gumagawa ng isang larawan mula sa mga larawang RAW ng parehong eksena na may iba't ibang exposure. May detalye ito sa maliwanag at madilim na bahagi, at mae-edit tulad ng isang larawang RAW
library-merge-to-panorama = Pagsamahin sa Panorama…
library-merge-to-panorama-hint = Gumagawa ng isang malapad na larawan mula sa mga larawang RAW na nag-o-overlap. Mae-edit ito tulad ng isang larawang RAW
library-status-merge-wait = Maghintay hanggang mapagsama ang iba pang larawan
library-status-merge-select-two = Pumili ng hindi bababa sa dalawang magkaibang larawan
library-merge-title = Pagsamahin ang { $count ->
    [one] { $count } larawan
   *[other] { $count } larawan
} sa { $kind ->
    [hdr] HDR
   *[panorama] isang panorama
}
library-merge-saved-as = Ine-save ito bilang DNG file sa tabi ng mga larawan. Mananatili ang mga ito.
library-merge-problem-raw-only = Mga larawang RAW lamang ang maaaring pagsamahin
library-merge-problem-too-many = Pumili ng hindi hihigit sa { $max } na larawan
library-merge-problem-cameras = Galing ang mga larawan sa iba't ibang camera
library-status-merging = Pinagsasama ang mga larawan…
library-status-merging-stopped = Nahinto ang pagsasama
library-error-merge = Nabigong pagsamahin ang mga larawan: { $technical-details }
library-merge-progress = Pinagsasama ang mga larawan
library-hdr-description = Mukhang tulad ng larawang may gitnang exposure ang bagong larawan, ngunit pinapanatili ang mga detalye sa maliwanag at madilim na bahagi. Sa Develop, ibaba ang Exposure at itaas ang Shadows upang ipakita ang mga ito.
library-hdr-align = I-align ang mga larawan
library-hdr-align-hint = Para sa mga larawang kinunan nang walang tripod
library-hdr-remove-movement = Alisin ang galaw
library-hdr-remove-movement-hint = Gumagamit lamang ng isang larawan kung saan may gumalaw, halimbawa mga tao o dahon
library-panorama-description = Dapat mag-overlap ang mga larawan, pinakamabuti ng isang third, at kinunan mula sa parehong lugar. Hindi mahalaga ang kanilang pagkakasunod-sunod.
library-projection = Proyeksiyon
library-projection-name = { $projection ->
    [automatic] Awtomatiko
    [perspective] Perspective
    [cylinder] Cylinder
   *[sphere] Sphere
}
library-projection-hint = { $projection ->
    [automatic] Pinipili ang projection ayon sa kung gaano karami ang ipinapakita ng mga larawan
    [perspective] Mananatiling tuwid ang lahat ng tuwid na linya. Para sa makikitid na tanawin
    [cylinder] Mananatiling tuwid ang mga patayong linya. Para sa malalapad na tanawin
   *[sphere] Para sa mga tanawing malapad at matangkad, hanggang sa lahat ng direksyon
}
library-panorama-crop = I-crop ang mga walang laman na gilid
library-panorama-crop-hint = Hindi tuwid ang mga gilid ng isang panorama. Kung wala ito, itim ang mga bahagi sa paligid nito
library-status-merged = Napagsama sa { $name }{ $not-aligned-kind ->
    [zero] { "" }
   *[nonzero] { ". " }Hindi ma-align ang { $not-aligned ->
        [one] { $not-aligned } larawan
       *[other] { $not-aligned } larawan
    }
}

# Library missing-file search. Paths and reasons are raw values. { $state } is
# "stopped" or "finished"; the *-kind arguments are "zero" or "nonzero".
library-find-missing-file = Maghanap ng nawawalang file…
library-find-missing-file-hint = Piliin kung nasaan na ang file. Nakikita rin ang iba pang nawawalang larawang inilipat sa parehong paraan
library-search-folder-button = Maghanap ng folder para sa mga nawawalang file…
library-search-folder-hint = Hinahanap ang lahat ng nawawalang file ng aklatan sa isang folder at mga subfolder nito, ayon sa pangalan at nilalaman
library-missing-files = Mga nawawalang file: { $count }
library-missing-files-hint = Inilipat, pinalitan ng pangalan, o tinanggal ang mga file nila, o hindi nakakonekta ang kanilang disk
library-show-only-these = Ipakita lamang ang mga ito
library-status-wait-search-import = Maghintay hanggang matapos ang kasalukuyang paghahanap o pag-import
library-status-looking-for-missing = Hinahanap ang mga nawawalang file…
library-error-check-files = Nabigong suriin ang mga file: { $technical-details }
library-error-no-file-found = Walang nahanap na file muli: { $technical-details }
library-stop-search = Ihinto ang paghahanap
library-progress-of = { $done } ng { $total }
library-status-search-result = { $state ->
    [stopped] Nahinto ang paghahanap
   *[finished] Tapos na ang paghahanap
}: { $found ->
    [one] { $found } larawan
   *[other] { $found } larawan
} ang nahanap muli{ $companions-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $companions } JPEG ng mga larawang RAW
}{ $missing-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $missing } pa ring nawawala
}{ $failed-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $failed } hindi mabasa
}{ $details-kind ->
    [zero] { "" }
   *[nonzero] { ": " }{ $technical-details }
}
library-find-file-dialog-title = Hanapin ang { $name }
library-search-folder-dialog-title = Maghanap ng folder para sa mga nawawalang file

# Library RAW+JPEG pairs.
library-combine-pairs = Pagsamahin ang RAW at JPEG
library-combine-pairs-hint = Ang mga napiling larawang RAW at JPEG o HEIC na may parehong pangalan ay nagiging isang larawan, kung nasa parehong folder ang mga ito o kinunan sa parehong oras. Mananatili ang mga file kung nasaan sila
library-separate-pairs = Hiwalayan ang RAW at JPEG
library-separate-pairs-hint = Nagiging sariling larawan ang JPEG, na may parehong metadata ngunit walang mga edit
library-error-find-pairs = Nabigong maghanap ng mga pares ng RAW at JPEG: { $technical-details }
library-status-pairs-not-combined-copies = Hindi pinagsama, dahil may mga virtual na kopya ang JPEG. Alisin muna ang mga ito
library-status-pairs-none-selected = Walang napiling mga larawang RAW at JPEG na may parehong pangalan
library-status-pairs-combined = Pinagsama ang RAW at JPEG: { $count ->
    [one] { $count } larawan
   *[other] { $count } larawan
}
library-error-combine-pairs = Nabigong pagsamahin ang RAW at JPEG: { $technical-details }
library-pair-question-title = Pagsamahin ang RAW at JPEG ng { $count ->
    [one] { $count } larawan
   *[other] { $count } larawan
}?
library-pair-question-text = May iba't ibang rating, label, flag, o teksto ang larawang RAW at JPEG, o may mga edit ang JPEG. Alin ang gusto mong panatilihin? Pinapanatili ang mga keyword at folder ng pareho.
action-combine = Pagsamahin
library-pair-raw-choice = Ang mga sa larawang RAW
library-pair-raw-hint = Tinatanggal ang mga edit ng larawang JPEG. Hindi ito maa-undo.
library-pair-jpeg-choice = Ang mga sa larawang JPEG
library-pair-jpeg-hint = Kung may mga edit ito, pinapalitan nila ang mga sa larawang RAW, na mananatili sa kasaysayan. Maaaring magmukhang iba ang mga ito sa isang larawang RAW.
library-error-separate-pairs = Nabigong hiwalayan ang RAW at JPEG: { $technical-details }
library-status-pairs-separated = Hiwalay ang RAW at JPEG: { $count ->
    [one] { $count } larawan
   *[other] { $count } larawan
}{ $failed-kind ->
    [zero] { "" }
   *[nonzero] { ", " }nabigo ang { $failed }
}{ $details-kind ->
    [zero] { "" }
   *[nonzero] { ": " }{ $technical-details }
}

# Library similar-photo search and review. { $state } is "stopped", "no-new",
# "none", or "found"; { $choice } is "skip", "replace", or "keep-both"; the
# *-kind and sep-* arguments are stable app-side keys.
library-status-looking-for-similar = Hinahanap ang mga magkatulad na larawan…
library-error-find-similar = Nabigong maghanap ng mga magkatulad na larawan: { $technical-details }
library-similar-photos-button = Mga magkatulad na larawan: { $count ->
    [one] { $count } grupo
   *[other] { $count } grupo
}…
library-show-kept-button = Ipakita ang { $count ->
    [one] { $count } larawan
   *[other] { $count } larawan
} na pinanatili noon…
library-show-kept-hint = Magpasya muli tungkol sa mga magkatulad na larawang gusto mong panatilihin
library-similar-stop-hint = Hindi na muling binabasa sa susunod ang mga larawang naihambing na
library-similar-progress-hint = Hinahanap ang mga magkatulad na larawan
library-status-similar-found = { $state ->
    [stopped] Nahinto ang paghahanap ng mga magkatulad na larawan. Ipagpapatuloy ng susunod doon
    [no-new] Walang bagong magkatulad na larawan sa { $count ->
        [one] { $count } larawan
       *[other] { $count } larawan
    }
    [none] Walang magkatulad na larawan sa { $count ->
        [one] { $count } larawan
       *[other] { $count } larawan
    }
   *[found] { $groups ->
        [one] { $groups } grupo
       *[other] { $groups } grupo
    } ng mga magkatulad na larawan sa { $count ->
        [one] { $count } larawan
       *[other] { $count } larawan
    }
}{ $kept-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $kept } ang pinanatili noon
}{ $left-out-kind ->
    [zero] { "" }
   *[nonzero] { ", " }hindi maihambing ang { $left-out }
}
library-similar-choice-name = { $choice ->
    [skip] Alisin
    [replace] Palitan
   *[keep-both] Panatilihin ang pareho
}
library-similar-choice-description = { $choice ->
    [skip] Panatilihin lamang ang larawan sa kaliwa
    [replace] File ng kanang larawan, mga edit ng kaliwa
   *[keep-both] Mananatili ang pareho, at hindi muling makikitang magkasama
}
library-similar-choice-key-hint = { $choice ->
    [skip] Inaalis ang larawan sa kanan mula sa aklatan kapag inilapat mo ito.
    [replace] Pinapanatili ng kaliwang larawan ang lahat maliban sa file nito. Inaalis ang entry sa kanan kasama ang sariling mga edit nito. Mananatili sa disk ang nakaraang file.
   *[keep-both] Hanggang sa magkaroon ang isa sa mga ito ng ibang file.
} Key din ang { $number }
library-similar-choice-disabled-hint = Hindi maaaring magpalitan ang isang RAW file at ibang format, at gayundin ang mga larawang binubuo ng isang RAW at isang JPEG file
library-similar-kept-before = Pinanatili noon
library-similar-undecided = Hindi pa napagpasiyahan
library-similar-stays = Mananatili
library-similar-similar = Magkatulad
library-similar-better-hint = Mananatili ito sa halip na ang larawan sa kaliwa, at magpapasya ka tungkol doon mamaya
library-similar-remove-rest = Alisin ang natitira
library-similar-remove-rest-hint = Alisin ang lahat ng larawan ng grupong ito na hindi mo pa napagpasiyahan. Walang mangyayari bago mo ilapat ang iyong mga pagpipilian
library-similar-measuring = Inihahambing ang sharpness…
library-similar-undecided-count = { $count } hindi pa napagpasiyahan
library-similar-apply = Ilapat ang mga pagpipilian
library-similar-apply-confirm = Ilapat ang mga pagpipilian…
library-similar-apply-disabled-hint = Wala pang mga pagpipilian. Mananatili ang mga hindi pa napagpasiyahang larawan
library-similar-decisions-summary = Alisin: { $removed } · Palitan: { $replaced } · Panatilihin: { $kept }
library-status-similar-applied = Mga magkatulad na larawan: { $replaced-kind ->
    [zero] { "" }
   *[nonzero] { $replaced } pinalitan
}{ $removed-kind ->
    [zero] { "" }
   *[nonzero] { $sep-removed ->
        [yes] { ", " }
       *[no] { "" }
    }{ $removed } inalis
}{ $kept-kind ->
    [zero] { "" }
   *[nonzero] { $sep-kept ->
        [yes] { ", " }
       *[no] { "" }
    }{ $kept } pinanatili
}
library-similar-question-text = { $replaced-kind ->
    [zero] { "" }
   *[nonzero] { $replaced ->
        [one] { $replaced } larawan
       *[other] { $replaced } larawan
    } gagamit ng ibang file at magpapanatili ng mga edit.
}{ $removed-kind ->
    [zero] { "" }
   *[nonzero] { $sep-removed ->
        [yes] { " " }
       *[no] { "" }
    }{ $removed ->
        [one] { $removed } larawan
       *[other] { $removed } larawan
    } aalisin, kasama ang mga virtual na kopya, edit, rating, at keyword.
}{ $kept-kind ->
    [zero] { "" }
   *[nonzero] { $sep-kept ->
        [yes] { " " }
       *[no] { "" }
    }{ $kept ->
        [one] { $kept } larawan
       *[other] { $kept } larawan
    } mananatili, at hindi muling makikitang magkatulad.
}
library-similar-close-question = Isara nang hindi inilalapat ang { $count ->
    [one] { $count } pagpipilian
   *[other] { $count } pagpipilian
}?
library-similar-close-text = Mananatili ang lahat ng larawan.
action-close = Isara
library-similar-apply-question = Ilapat ang { $count ->
    [one] { $count } pagpipilian
   *[other] { $count } pagpipilian
}?
action-apply = Ilapat
library-similar-undo-hint = Maaari mo itong i-undo hanggang isara mo ang Lumenark.
library-similar-undo-hover-hint = Maaari mo itong i-undo hanggang isara mo ang Lumenark
library-similar-show-kept-button = Ipakita ang { $count } na pinanatili noon…
library-similar-show-kept-hint = Maghanap muli, kasama ang mga magkatulad na larawang gusto mong panatilihin
library-similar-keep-files = Panatilihin ang mga inalis na file sa disk
library-similar-trash-files = Ilipat ang mga inalis na file sa trash
library-similar-trash-warning = ⚠ Lumalabas sa kanilang mga folder ang mga orihinal, XMP sidecar, at JPEG file ng mga larawang RAW. Hindi mo ito maa-undo, at hindi rin maa-undo ang mga naunang pagbabago sa aklatan pagkatapos
library-status-similar-wait-loaded = Maghintay hanggang ma-load ang parehong larawan, pagkatapos subukan muli
library-error-similar-save-edits = Walang nagbago, dahil nabigong i-save ang mga edit: { $technical-details }
library-similar-all-photos = Lahat ng larawan
library-similar-all-photos-hint = Bumalik sa lahat ng larawan (Esc)
library-similar-group-of = Grupo { $group } ng { $groups }, { $count ->
    [one] { $count } larawan
   *[other] { $count } larawan
}
library-similar-identical = Magkapareho ang mga file
library-similar-look-alike = Magkamukha ang mga ito. Maaaring kopya ito, o ibang larawan ng parehong paksa
library-similar-not-compared = Hindi inihambing: { $count ->
    [one] { $count } larawan
   *[other] { $count } larawan
}
library-similar-missing-files = Mga nawawalang file: { $count }
library-similar-not-read = Hindi nabasa
library-similar-apply-first = Ilapat muna ang iyong mga pagpipilian
library-similar-video = Video

# Library undo and redo. { $step } is the stable LibraryStepKind key; { $verb } and
# { $travel } are the stable keys "undo" or "redo".
library-undo = I-undo
library-redo = I-redo
library-undo-hint = { $travel ->
    [undo] I-undo
   *[redo] I-redo
}: { $step ->
    [add-to-folder] Pagdaragdag sa isang folder
    [remove-from-folder] Pag-aalis sa isang folder
    [create-folder] Paggawa ng isang folder
    [create-smart-folder] Paggawa ng isang smart folder
    [create-project] Paggawa ng isang proyekto
    [project-settings] Mga setting ng proyekto
    [change-smart-folder] Pagbabago ng isang smart folder
    [move-folder] Paglilipat ng isang folder
    [rename-folder] Pagpapalit ng pangalan ng isang folder
    [delete-folder] Pagtatanggal ng isang folder
    [add-keyword] Pagdaragdag ng isang keyword
    [create-keyword] Paggawa ng isang keyword
    [remove-keyword] Pag-aalis ng isang keyword
    [rename-keyword] Pagpapalit ng pangalan ng isang keyword
    [move-keyword] Paglilipat ng isang keyword
    [merge-keywords] Pagsasama ng mga keyword
    [delete-keyword] Pagtatanggal ng isang keyword
    [custom-field] Custom na field
    [metadata-template] Template ng metadata
    [remove-from-library] Pag-aalis sa aklatan
    [resolve-similar] Pagpapasya tungkol sa mga magkatulad na larawan
    [rating] Rating
    [label] Label
    [flag] Flag
    [title] Pamagat
    [caption] Caption
    [creator] Gumawa
    [copyright] Copyright
    [location] Lokasyon
    [creator-and-copyright] Gumawa at copyright
    [capture-time] Capture time
    [capture-time-offset] Offset ng capture time
    [import] Pag-import
   *[reset-capture-time] Pag-reset ng capture time
}
library-nothing-to-undo = { $travel ->
    [undo] Walang ia-undo
   *[redo] Walang ire-redo
}
library-status-nothing-to-travel = { $travel ->
    [undo] Walang ia-undo sa aklatan
   *[redo] Walang ire-redo sa aklatan
}
library-status-travel = { $verb ->
    [undo] Na-undo
   *[redo] Na-redo
}: { $step ->
    [add-to-folder] Pagdaragdag sa isang folder
    [remove-from-folder] Pag-aalis sa isang folder
    [create-folder] Paggawa ng isang folder
    [create-smart-folder] Paggawa ng isang smart folder
    [create-project] Paggawa ng isang proyekto
    [project-settings] Mga setting ng proyekto
    [change-smart-folder] Pagbabago ng isang smart folder
    [move-folder] Paglilipat ng isang folder
    [rename-folder] Pagpapalit ng pangalan ng isang folder
    [delete-folder] Pagtatanggal ng isang folder
    [add-keyword] Pagdaragdag ng isang keyword
    [create-keyword] Paggawa ng isang keyword
    [remove-keyword] Pag-aalis ng isang keyword
    [rename-keyword] Pagpapalit ng pangalan ng isang keyword
    [move-keyword] Paglilipat ng isang keyword
    [merge-keywords] Pagsasama ng mga keyword
    [delete-keyword] Pagtatanggal ng isang keyword
    [custom-field] Custom na field
    [metadata-template] Template ng metadata
    [remove-from-library] Pag-aalis sa aklatan
    [resolve-similar] Pagpapasya tungkol sa mga magkatulad na larawan
    [rating] Rating
    [label] Label
    [flag] Flag
    [title] Pamagat
    [caption] Caption
    [creator] Gumawa
    [copyright] Copyright
    [location] Lokasyon
    [creator-and-copyright] Gumawa at copyright
    [capture-time] Capture time
    [capture-time-offset] Offset ng capture time
    [import] Pag-import
   *[reset-capture-time] Pag-reset ng capture time
}{ $count-kind ->
    [nodes] { "" }
    [nothing] { ", " }walang natitirang babaguhin
   *[count] { ", " }{ $count ->
        [one] { $count } larawan
       *[other] { $count } larawan
    }
}

# Library removal and trash. Paths and reasons are raw values. { $note-kind } is
# "zero", "told", or "told-and-deleted".
library-undo-import-question = I-undo ang pag-import ng { $count ->
    [one] { $count } larawan
   *[other] { $count } larawan
}?
library-undo-import-text = Inaalis ang mga ito sa aklatan, kasama ang lahat ng binago mo mula noong pag-import. Mananatili sa disk ang kanilang mga file, at mananatili ang mga larawang nasa aklatan noon. Ibinabalik ng Redo ang lahat, hanggang sa magbago ka ng isang bagay sa aklatan o isara ang Lumenark.{ $note-kind ->
    [zero] { "" }
    [told] { " " }Sinasabi sa iba na may nakabahaging proyekto, at mananatili rin ang kanilang mga file.
   *[told-and-deleted] { " " }Sinasabi sa iba na may nakabahaging proyekto, at napupunta sa kanilang trash ang mga file na natanggap nila.
}
library-undo-import-confirm = I-undo ang pag-import
library-undo-import-decline = Panatilihin ang mga larawan
library-remove-question = Alisin ang { $count ->
    [one] { $count } larawan
   *[other] { $count } larawan
} sa aklatan?
library-remove-text = Tinatanggal ang kanilang mga edit, rating, at keyword. Maaari mo itong i-undo hanggang isara mo ang Lumenark. Mananatili sa disk ang mga file. Upang itago lamang ang mga larawan dito, alisin ang mga ito sa folder sa halip.{ $note-kind ->
    [zero] { "" }
    [told] { " " }Sinasabi sa iba na may nakabahaging proyekto, at mananatili rin ang kanilang mga file.
   *[told-and-deleted] { " " }Sinasabi sa iba na may nakabahaging proyekto, at napupunta sa kanilang trash ang mga file na natanggap nila.
}
library-remove-confirm = Alisin sa aklatan
library-status-removed-from-library = Inalis ang { $count ->
    [one] { $count } larawan
   *[other] { $count } larawan
} sa aklatan
library-error-save-edits = Nabigong i-save ang mga edit: { $technical-details }
library-trash-question = Ilipat sa trash ang { $count ->
    [one] { $count } larawan
   *[other] { $count } larawan
}?
library-trash-text = Ililipat sa OS trash/recycle bin, hindi permanenteng buburahin, ang mga orihinal na larawan, umiiral na XMP sidecar (parehong naming convention), at RAW+JPEG companion kasama ang kanilang mga sidecar. Pagkatapos matagumpay na mailipat ang lahat ng file ng isang larawan, inaalis ang mga entry nito sa katalogo, mga edit, rating, at keyword. Nilalaktawan ang mga nakabahaging orihinal na may hindi napiling virtual na kopya. Kung aktibo ang mga pag-import, binabantayang folder, pag-export, pagsusulat ng sidecar, o pag-load ng larawan, hihingin ng Lumenark na maghintay ka at subukan muli. Hindi maa-undo ng Lumenark ang aksyong ito at nililinis ang kasaysayan ng undo/redo ng aklatan. Kung may nabigong file, maaaring nasa trash na ang mga naunang file; listade ang mga ito sa ulat. I-recover sa pamamagitan ng OS at mag-import muli{ $note-kind ->
    [zero] { "" }
    [told] { " " }Sinasabi sa iba na may nakabahaging proyekto, at mananatili rin ang kanilang mga file.
   *[told-and-deleted] { " " }Sinasabi sa iba na may nakabahaging proyekto, at napupunta sa kanilang trash ang mga file na natanggap nila.
}
action-move-to-trash = Ilipat sa trash
library-trash-warning = ⚠ Lumalabas sa kanilang kasalukuyang folder ang mga file. Hiwalay ito sa pagtanggal na katalogo lamang
library-error-trash-save-edits = Hindi inilipat ang mga file dahil nabigong i-save ang mga edit: { $technical-details }
library-error-files-not-moved-busy = Hindi inilipat ang mga file: Maghintay hanggang matapos ang mga pag-import, binabantayang folder, pag-export, pagsusulat ng sidecar, at pag-load ng larawan, pagkatapos subukan muli
library-status-trash = { $removed-kind ->
    [zero] Walang larawang inalis sa aklatan
   *[nonzero] Inilipat sa trash ang { $removed ->
        [one] { $removed } larawan
       *[other] { $removed } larawan
    }
}{ $failed-kind ->
    [zero] { " (" }{ $files } file{ ")" }
   *[nonzero] { "; " }nabigo ang { $failed ->
        [one] { $failed } larawan
       *[other] { $failed } larawan
    }
}{ $details-kind ->
    [zero] { "" }
   *[nonzero] { ": " }{ $problem-kind ->
        [refresh-failed] Inilipat ang mga file, ngunit nabigong i-refresh ang aklatan: { $technical-details }
        [recheck-photo-failed] Hindi masuri muli ang larawan bago iproseso: { $technical-details }
        [changed-before-processing] Nagbago ang katalogo o mga file bago iproseso. Pinanatili ang mga entry nito; subukan muli ang aksyon sa trash
        [catalog-changed-during-move] Nagbago ang katalogo habang inililipat ang mga file. Pinanatili ang mga entry nito; walang karagdagang file na inilipat
        [recheck-catalog-failed] Hindi masuri muli ang katalogo habang inililipat ang mga file: { $technical-details }. Pinanatili ang mga entry nito; walang karagdagang file na inilipat
        [move-failed] Hindi mailipat ang { $problem-path } sa trash: { $technical-details }
        [catalog-changed-retry] Nagbago ang katalogo habang inililipat ang mga file. Pinanatili ang mga entry nito; subukan muli ang aksyon sa trash
        [catalog-remove-failed] Inilipat sa trash ang mga file, ngunit nabigong alisin ang mga entry ng katalogo: { $technical-details }
        [same-file-as-companion] Parehong file ang orihinal at ang companion nito
        [compare-companion-failed] Hindi maihambing ang orihinal at ang companion nito: { $technical-details }
        [inspect-sidecars-failed] Hindi masuri ang mga sidecar para sa { $problem-path }: { $technical-details }
        [sidecar-cataloged-as-photo] Ang sidecar na { $problem-path } ay naka-catalog din bilang larawang { $problem-other }
        [check-sidecar-cataloged-failed] Hindi masuri kung naka-catalog ang sidecar na { $problem-path }: { $technical-details }
        [check-sidecar-ownership-failed] Hindi masuri ang pagmamay-ari ng sidecar para sa { $problem-path }: { $technical-details }
        [sidecar-shared] Ginagamit din ang sidecar na { $problem-path } ng { $problem-other }; piliin ang bawat larawang gumagamit nito
        [file-shared] Ginagamit din ang { $problem-path } ng { $problem-other } (catalog ID { $problem-catalog-id }). Piliin ang bawat virtual na kopya at reference bago ilipat sa trash
        [not-regular-file] Hindi regular na file ang { $problem-path }
        [file-missing] Nawawala ang { $problem-path }
        [file-inaccessible] Hindi ma-access ang { $problem-path }: { $technical-details }
        [check-shared-failed] Hindi masuri kung nakabahagi ang { $problem-path }: { $technical-details }
        [duplicate-path-in-plan] May higit sa isang path ang { $problem-path } sa delete plan; walang file na inilipat para sa mga apektadong unit
        [same-file-check-failed] Hindi masuri kung parehong file ang { $problem-path } at { $problem-other }: { $technical-details }; walang file na inilipat para sa mga apektadong unit
       *[raw] { $technical-details }
    }
}
library-trash-report-title = ⚠ Kailangan ng atensyon ang aksyon sa trash
library-trash-report-text = Mananatili sa aklatan ang mga nabigong larawan. Nasa OS trash na ang mga nailipat na file at hindi mababawi ng Lumenark
library-trash-failure = { $path }{ "\u000A" }Mga teknikal na detalye: { $problem-kind ->
    [refresh-failed] Inilipat ang mga file, ngunit nabigong i-refresh ang aklatan: { $technical-details }
    [recheck-photo-failed] Hindi masuri muli ang larawan bago iproseso: { $technical-details }
    [changed-before-processing] Nagbago ang katalogo o mga file bago iproseso. Pinanatili ang mga entry nito; subukan muli ang aksyon sa trash
    [catalog-changed-during-move] Nagbago ang katalogo habang inililipat ang mga file. Pinanatili ang mga entry nito; walang karagdagang file na inilipat
    [recheck-catalog-failed] Hindi masuri muli ang katalogo habang inililipat ang mga file: { $technical-details }. Pinanatili ang mga entry nito; walang karagdagang file na inilipat
    [move-failed] Hindi mailipat ang { $problem-path } sa trash: { $technical-details }
    [catalog-changed-retry] Nagbago ang katalogo habang inililipat ang mga file. Pinanatili ang mga entry nito; subukan muli ang aksyon sa trash
    [catalog-remove-failed] Inilipat sa trash ang mga file, ngunit nabigong alisin ang mga entry ng katalogo: { $technical-details }
    [same-file-as-companion] Parehong file ang orihinal at ang companion nito
    [compare-companion-failed] Hindi maihambing ang orihinal at ang companion nito: { $technical-details }
    [inspect-sidecars-failed] Hindi masuri ang mga sidecar para sa { $problem-path }: { $technical-details }
    [sidecar-cataloged-as-photo] Ang sidecar na { $problem-path } ay naka-catalog din bilang larawang { $problem-other }
    [check-sidecar-cataloged-failed] Hindi masuri kung naka-catalog ang sidecar na { $problem-path }: { $technical-details }
    [check-sidecar-ownership-failed] Hindi masuri ang pagmamay-ari ng sidecar para sa { $problem-path }: { $technical-details }
    [sidecar-shared] Ginagamit din ang sidecar na { $problem-path } ng { $problem-other }; piliin ang bawat larawang gumagamit nito
    [file-shared] Ginagamit din ang { $problem-path } ng { $problem-other } (catalog ID { $problem-catalog-id }). Piliin ang bawat virtual na kopya at reference bago ilipat sa trash
    [not-regular-file] Hindi regular na file ang { $problem-path }
    [file-missing] Nawawala ang { $problem-path }
    [file-inaccessible] Hindi ma-access ang { $problem-path }: { $technical-details }
    [check-shared-failed] Hindi masuri kung nakabahagi ang { $problem-path }: { $technical-details }
    [duplicate-path-in-plan] May higit sa isang path ang { $problem-path } sa delete plan; walang file na inilipat para sa mga apektadong unit
    [same-file-check-failed] Hindi masuri kung parehong file ang { $problem-path } at { $problem-other }: { $technical-details }; walang file na inilipat para sa mga apektadong unit
   *[raw] { $technical-details }
}{ $moved-kind ->
    [zero] { "" }
   *[nonzero] { "\u000A" }Nauna nang inilipat sa trash:{ $moved }
}
library-trash-see-report = Tingnan ang ulat
# problem-kind is a stable TrashProblem key; problem-path, problem-other, and
# problem-catalog-id are raw payloads; technical-details is the raw OS or
# service diagnostic. The "Technical details: " prefix matches the previous
# TechnicalDetails wrapper used at the refresh-error display site.
trash-problem-text = Mga teknikal na detalye: { $problem-kind ->
    [refresh-failed] Inilipat ang mga file, ngunit nabigong i-refresh ang aklatan: { $technical-details }
    [recheck-photo-failed] Hindi masuri muli ang larawan bago iproseso: { $technical-details }
    [changed-before-processing] Nagbago ang katalogo o mga file bago iproseso. Pinanatili ang mga entry nito; subukan muli ang aksyon sa trash
    [catalog-changed-during-move] Nagbago ang katalogo habang inililipat ang mga file. Pinanatili ang mga entry nito; walang karagdagang file na inilipat
    [recheck-catalog-failed] Hindi masuri muli ang katalogo habang inililipat ang mga file: { $technical-details }. Pinanatili ang mga entry nito; walang karagdagang file na inilipat
    [move-failed] Hindi mailipat ang { $problem-path } sa trash: { $technical-details }
    [catalog-changed-retry] Nagbago ang katalogo habang inililipat ang mga file. Pinanatili ang mga entry nito; subukan muli ang aksyon sa trash
    [catalog-remove-failed] Inilipat sa trash ang mga file, ngunit nabigong alisin ang mga entry ng katalogo: { $technical-details }
    [same-file-as-companion] Parehong file ang orihinal at ang companion nito
    [compare-companion-failed] Hindi maihambing ang orihinal at ang companion nito: { $technical-details }
    [inspect-sidecars-failed] Hindi masuri ang mga sidecar para sa { $problem-path }: { $technical-details }
    [sidecar-cataloged-as-photo] Ang sidecar na { $problem-path } ay naka-catalog din bilang larawang { $problem-other }
    [check-sidecar-cataloged-failed] Hindi masuri kung naka-catalog ang sidecar na { $problem-path }: { $technical-details }
    [check-sidecar-ownership-failed] Hindi masuri ang pagmamay-ari ng sidecar para sa { $problem-path }: { $technical-details }
    [sidecar-shared] Ginagamit din ang sidecar na { $problem-path } ng { $problem-other }; piliin ang bawat larawang gumagamit nito
    [file-shared] Ginagamit din ang { $problem-path } ng { $problem-other } (catalog ID { $problem-catalog-id }). Piliin ang bawat virtual na kopya at reference bago ilipat sa trash
    [not-regular-file] Hindi regular na file ang { $problem-path }
    [file-missing] Nawawala ang { $problem-path }
    [file-inaccessible] Hindi ma-access ang { $problem-path }: { $technical-details }
    [check-shared-failed] Hindi masuri kung nakabahagi ang { $problem-path }: { $technical-details }
    [duplicate-path-in-plan] May higit sa isang path ang { $problem-path } sa delete plan; walang file na inilipat para sa mga apektadong unit
    [same-file-check-failed] Hindi masuri kung parehong file ang { $problem-path } at { $problem-other }: { $technical-details }; walang file na inilipat para sa mga apektadong unit
   *[raw] { $technical-details }
}

# Library sidecar writing and re-import. Paths, property names, values, and
# reasons are raw. The *-kind arguments are "zero" or "nonzero".
library-save-sidecars = I-save ang mga edit at metadata sa sidecar
library-save-sidecars-hint = Gumagawa o nag-a-update ng XMP file sa tabi ng bawat larawan. Maaari mabasa ng iba pang aplikasyon ang mga rating, keyword, pamagat, at iba pa mula rito. Kasama ang mga edit, ngunit Lumenark lamang ang nakakaintindi sa mga ito
library-reimport-sidecars = Mag-import muli ng metadata mula sa sidecar…
library-error-find-sidecar-changes = Nabigong maghanap ng mga pagbabago para sa mga sidecar: { $technical-details }
library-error-write-sidecars = Nabigong isulat ang mga sidecar: { $technical-details }
library-status-sidecars-not-written = { $count ->
    [one] { $count } sidecar hindi naisulat, tingnan ang mga setting
   *[other] { $count } sidecar hindi naisulat, tingnan ang mga setting
}{ $details-kind ->
    [zero] { "" }
   *[nonzero] { ": " }{ $technical-details }
}
library-status-sidecars-unread = { $count ->
    [one] { $count } sidecar na may ibang metadata hindi na-overwrite, tingnan ang mga setting
   *[other] { $count } sidecar na may ibang metadata hindi na-overwrite, tingnan ang mga setting
}
library-error-sidecars-save-edits = Hindi na-save ang mga sidecar, dahil nabigong i-save ang mga edit: { $technical-details }
library-status-saving-sidecars = Ine-save ang mga sidecar…
library-error-save-sidecars = Nabigong i-save ang mga sidecar: { $technical-details }
library-status-sidecars-saved = Mga Sidecar: { $saved } na-save{ $empty-kind ->
    [zero] { "" }
   *[nonzero] { ", " }walang dapat i-save ang { $empty }
}{ $copies-kind ->
    [zero] { "" }
   *[nonzero] { ", " }hindi na-save ang { $copies }, dahil walang sidecar ang mga virtual na kopya
}{ $unread-kind ->
    [zero] { "" }
   *[nonzero] { ", " }may ibang metadata na hindi na-overwrite ang { $unread }
}{ $failed-kind ->
    [zero] { "" }
   *[nonzero] { ", " }nabigo ang { $failed }
}{ $details-kind ->
    [zero] { "" }
   *[nonzero] { ": " }{ $technical-details }
}
library-overwrite-question = I-overwrite ang mga sidecar ng { $count ->
    [one] { $count } larawan
   *[other] { $count } larawan
}?
library-overwrite-text = Naglalaman ang mga file na ito ng mga rating, keyword, pamagat, o edit na wala sa aklatan. Maaaring mawawala ang mga standard na value na iyon kung i-o-overwrite mo ang mga file. Upang panatilihin ang mga ito, kanselahin at mag-import muli ng metadata muna. Mananatili sa mga file ang mga edit ng iba pang aplikasyon. Hinaharang pa rin ng hindi kilala o mas bagong komento ang pag-overwrite; mag-import muli nang tahasan ang mga ito upang maisama ang mga thread.
action-overwrite = I-overwrite
library-error-overwrite-sidecars = Nabigong i-overwrite ang mga sidecar: { $technical-details }
library-overwrite-sidecars-question = I-overwrite ang mga sidecar?
library-overwrite-sidecars-text = Maaaring mawawala ang mga rating, keyword, pamagat, at iba pang standard na value na umiiral lamang sa mga file na ito. Mananatili sa mga file ang mga edit ng iba pang aplikasyon. Hinaharang pa rin ng hindi kilala o mas bagong komento ang pag-overwrite at nangangailangan ng tahasang pag-import muli upang maisama ang mga thread.
library-reimport-question = Mag-import muli ng metadata mula sa mga sidecar?
library-reimport-text = Pinapalitan ang standard na metadata sa aklatan, tulad ng mga rating at keyword, ng mga nasa XMP sidecar. Hindi ito maa-undo. Pinapalitan lamang ang mga edit kung sinulat ng Lumenark ang mga ito, at mananatili sa kasaysayan. Pinagsasama ang mga komento ayon sa stable na ID at rebisyon sa halip na palitan; inuulat ang mga hindi mabasa na comment envelope at hindi bahagyang ina-import.
action-reimport = Mag-import muli
library-reimport-preview-question = Mag-import muli ng { $count ->
    [one] { $count } larawan
   *[other] { $count } larawan
}?
library-reimport-preview-text = Pinapalitan ng pag-import muli na ito ang standard at custom na metadata. Pinagsasama ang mga komento ayon sa stable na ID at rebisyon, kaya nabubuhay ang mga entry na natatangi sa alinmang panig; inuulat ang hindi mabasa na envelope nang hindi bahagyang ina-import ang mga entry nito. Suriin ang mga dayuhang develop mapping at lahat ng isyu sa compatibility. Binabago lamang ng mga nakumpirmang dayuhang mapping ang kanilang kaukulang global na kontrol; pinapanatili ang mga hindi kaugnay na develop edit at dayuhang XMP.
library-error-preview-reimport = Nabigong i-preview ang pag-import muli: { $technical-details }
library-error-reimport = Nabigong mag-import muli ng metadata: { $technical-details }
library-status-reimport = Metadata: { $replaced } na-import muli{ $without-kind ->
    [zero] { "" }
   *[nonzero] { ", " }walang sidecar ang { $without }
}{ $orphaned-kind ->
    [zero] { "" }
   *[nonzero] { ", " }walang edit ang { $orphaned }, na kabilang sa isang inalis na kopya
}{ $developed-kind ->
    [zero] { "" }
   *[nonzero] { ", " }mga dayuhang develop mapping ang { $developed }
}{ $comments-kind ->
    [zero] { "" }
   *[nonzero] { ", " }may mga komentong hindi na-import ang { $comments }
}{ $failed-kind ->
    [zero] { "" }
   *[nonzero] { ", " }nabigo ang { $failed }
}{ $details-kind ->
    [zero] { "" }
   *[nonzero] { ": " }{ $technical-details }
}
library-sidecar-native-graph = Mas nauuna ang native na graph ng Lumenark kaysa sa mga dayuhang setting.
library-sidecar-custom-metadata = Custom na metadata
library-sidecar-custom-metadata-issue = { $field }: { $kind ->
    [invalid-envelope] Invalid na custom-metadata envelope
    [unsupported-version] Hindi sinusuportahang bersyon ng custom metadata
    [invalid-definition] Invalid na depinisyon ng custom field
    [unsupported-definition] Hindi sinusuportahang depinisyon ng custom field
    [definition-conflict] Magkakasamang depinisyon ng custom field
    [duplicate-field] Duplicate na custom field
   *[invalid-value] Invalid na value ng custom field
}
library-sidecar-comments-not-imported = Mga komentong hindi na-import: { $reason }
library-sidecar-assumed-process = ipinapalagay na Process 2012
library-sidecar-unknown-process = hindi alam
library-sidecar-mapping-summary = { $source } — mapping v{ $mapping-version }, process { $process }. Ang mga parameter mapping ay hindi garantiya ng pagkakapareho ng pixel.
library-sidecar-not-read = Mga sidecar na hindi nabasa
library-sidecar-settings-text = Sumulat ng mga XMP sidecar sa tabi ng mga larawan
library-sidecar-settings-hint = Maaari mabasa ng iba pang aplikasyon ang mga rating, keyword, pamagat, at iba pa mula sa mga ito. Kasama ang mga edit, ngunit Lumenark lamang ang nakakaintindi sa mga ito. Gumagawa rin ito ng mga file para sa mga larawang nasa aklatan na.
library-sidecar-naming = Mga pangalan ng bagong file
library-sidecar-naming-with-extension = photo.cr3.xmp (darktable, digiKam)
library-sidecar-naming-without-extension = photo.xmp (Lightroom, Capture One)
library-sidecar-writing = Nagsusulat ng mga sidecar…
library-sidecar-missing-photos = { $count ->
    [one] { $count } larawan hindi natagpuan. Ikonekta ang kanilang drive upang isulat ang mga sidecar.
   *[other] { $count } larawan hindi natagpuan. Ikonekta ang kanilang drive upang isulat ang mga sidecar.
}
library-sidecar-not-written = Hindi naisulat
library-sidecar-unread-title = Naglalaman ng metadata na wala sa aklatan
library-sidecar-unread-hint = Upang panatilihin ito, piliin ang mga larawan sa aklatan at mag-import muli ng kanilang metadata.
action-try-again = Subukan muli
library-sidecar-overwrite = I-overwrite…

# Library gallery feedback. Author and gallery names are user content.
library-feedback-new = Bagong feedback mula sa mga galerya: { $count ->
    [one] { $count } larawan
   *[other] { $count } larawan
}
library-error-feedback-ask = Nabigong humingi ng feedback ng mga galerya: { $technical-details }
library-error-feedback-store = Nabigong mag-imbak ng pagbabago: { $technical-details }
library-status-feedback-hidden = Hindi na ito nakikita ng mga bisita
library-status-feedback-shown = Nakikita muli ito ng mga bisita
library-error-feedback-change-visible = Nabigong baguhin ang nakikita ng mga bisita: { $technical-details }
library-error-feedback-change-visible-not-found = Nabigong baguhin ang nakikita ng mga bisita: Hindi magawa ng Hub ito: Hindi ito kilala ng Hub
library-status-feedback-one-new = Isang bagong komento o rating sa iyong mga galerya
library-status-feedback-new = { $count } bagong komento o rating sa iyong mga galerya
library-error-feedback-store-gallery = Nabigong i-imbak ang feedback ng isang galerya: { $technical-details }
library-error-feedback-read = Nabigong basahin ang feedback ng mga galerya: { $technical-details }
library-error-feedback-store-seen = Nabigong i-imbak ang iyong nakita: { $technical-details }
library-status-feedback-busy = Tinatanong ng Lumenark ang Hub. Subukan muli sa isang sandali
library-status-feedback-connect-hub = Kumonekta muna sa Hub, sa Mga Setting sa pahina ng Kolaborasyon
library-feedback-from-galleries = Mula sa mga galerya
library-feedback-average = ★ { $average } mula sa { $count } bisita
action-use = Gamitin
library-feedback-use-hint = Bigyan ang larawan ng pareho sa iyong sarili
library-feedback-used-hint = May pareho na ang larawan mula sa iyo
library-feedback-visitor = Bisita
library-feedback-author-hint = “{ $author }”, isang bisita ng galeryang “{ $gallery }”, { $time }
library-feedback-new-badge = Bago
library-feedback-gallery = Galerya “{ $gallery }”
library-feedback-hidden = Nakatago
action-show-again = Ipakita muli
library-feedback-show-again-hint = Nakikita muli ito ng lahat ng bisita ng galerya
action-hide = Itago
library-feedback-hide-hint = Hindi na ito nakikita ng kahit anong bisita ng galerya

# Library shared projects. Project, member, and author names are user content;
# { $problem } and { $reason } are raw service diagnostics. { $rights } is a
# stable app-side key; the *-kind arguments are stable app-side keys.
library-status-shared-no-access = Wala ka nang access sa “{ $name }”. Mananatili ito sa kompyuter na ito hanggang sa tanggalin mo ito
library-status-received-changes = Natanggap ang mga pagbabago ng { $count ->
    [one] { $count } larawan
   *[other] { $count } larawan
} sa “{ $name }”
library-status-removed-for-everyone = May nag-alis ng { $count ->
    [one] { $count } larawan
   *[other] { $count } larawan
} para sa lahat. Nasa trash ang mga file
library-error-read-shared-projects = Nabigong basahin ang mga nakabahaging proyekto: { $technical-details }
library-error-shared-not-synced = Hindi naka-sync ang mga nakabahaging proyekto: { $technical-details }
library-shared-removed-by = Inalis ni { $by } ang larawang ito sa nakabahaging proyekto
library-shared-removed-note = Nandito pa rin ito sa kompyuter na ito. Hindi ipinapadala sa iba ang ginagawa mo rito.
library-shared-removed-hint = Ni-reset ang mga nakabahagi nitong edit, rating, at paglalarawan
library-shared-bring-back = Ibalik ang mga edit
library-shared-remove-here = Alisin din dito…
library-shared-newer-edits = May nag-edit ng larawang ito gamit ang mas bagong bersyon ng Lumenark. I-update ang Lumenark upang makita ito. Hanggang noon, mananatili sa kompyuter na ito ang iyong mga edit.
library-error-bring-edits-back = Nabigong ibalik ang mga edit: { $technical-details }
library-status-edits-back = Nabalik na ang mga edit. Maaari mo itong i-undo sa kasaysayan
library-shared-limits-view = Maaari mo lamang tingnan ang larawang ito ng isang nakabahaging proyekto. Upang i-edit ito, gumawa ng virtual na kopya, na hindi nakikita ng iba, o hilingin sa may-ari ng proyekto ang pahintulot.
library-shared-limits-comment = Maaari kang magkomento sa larawang ito ng isang nakabahaging proyekto, at i-rate ito. Upang i-edit ito, gumawa ng virtual na kopya, na hindi nakikita ng iba, o hilingin sa may-ari ng proyekto ang pahintulot.
library-note-for-others-delete =  Sinasabi sa iba na may nakabahaging proyekto, at napupunta sa kanilang trash ang mga file na natanggap nila.
library-note-for-others-keep =  Sinasabi sa iba na may nakabahaging proyekto, at mananatili rin ang kanilang mga file.
library-error-retry-sync = Nabigong subukan muli: { $technical-details }
library-sign-synced = Nakabahagi, naka-sync
library-sign-busy = Nakabahagi, nagsi-sync
library-sign-off = Nakabahagi, offline
library-sign-attention = Nakabahagi, kailangan ng atensyon
library-sign-ended = Wala ka nang access sa proyektong ito. Mananatili ito sa kompyuter na ito hanggang sa tanggalin mo ito
library-sign-conflict-one = Ikaw at iba pa ay nagbago ng parehong value. I-click upang magpasya
library-sign-conflicts = Ikaw at ang iba ay nagbago ng parehong { $count } value. I-click upang magpasya
library-sign-refused = { $count ->
    [one] Hindi tinanggap ng Hub ang { $count } pagbabago
   *[other] Hindi tinanggap ng Hub ang { $count } pagbabago
}
library-sign-too-new = May nag-edit ng mga larawan gamit ang mas bagong bersyon ng Lumenark. I-update ito upang makita ang mga ito
library-sign-hub-off = Patay ang Lumenark Hub, o nasa iba ito ang proyektong ito{ $waiting-kind ->
    [zero] { "" }
    [one] { ". Isang larawan o folder ang naghihintay na maipadala" }
   *[many] { ". " }{ $waiting } larawan o folder ang naghihintay na maipadala
}
library-sign-problem = { $problem }{ $waiting-kind ->
    [zero] { "" }
    [one] { ". Isang larawan o folder ang naghihintay na maipadala" }
   *[many] { ". " }{ $waiting } larawan o folder ang naghihintay na maipadala
}
library-sign-trash-problem = May nag-alis ng mga larawan para sa lahat, ngunit { $problem-kind ->
    [refresh-failed] Inilipat ang mga file, ngunit nabigong i-refresh ang aklatan: { $technical-details }
    [recheck-photo-failed] Hindi masuri muli ang larawan bago iproseso: { $technical-details }
    [changed-before-processing] Nagbago ang katalogo o mga file bago iproseso. Pinanatili ang mga entry nito; subukan muli ang aksyon sa trash
    [catalog-changed-during-move] Nagbago ang katalogo habang inililipat ang mga file. Pinanatili ang mga entry nito; walang karagdagang file na inilipat
    [recheck-catalog-failed] Hindi masuri muli ang katalogo habang inililipat ang mga file: { $technical-details }. Pinanatili ang mga entry nito; walang karagdagang file na inilipat
    [move-failed] Hindi mailipat ang { $problem-path } sa trash: { $technical-details }
    [catalog-changed-retry] Nagbago ang katalogo habang inililipat ang mga file. Pinanatili ang mga entry nito; subukan muli ang aksyon sa trash
    [catalog-remove-failed] Inilipat sa trash ang mga file, ngunit nabigong alisin ang mga entry ng katalogo: { $technical-details }
    [same-file-as-companion] Parehong file ang orihinal at ang companion nito
    [compare-companion-failed] Hindi maihambing ang orihinal at ang companion nito: { $technical-details }
    [inspect-sidecars-failed] Hindi masuri ang mga sidecar para sa { $problem-path }: { $technical-details }
    [sidecar-cataloged-as-photo] Ang sidecar na { $problem-path } ay naka-catalog din bilang larawang { $problem-other }
    [check-sidecar-cataloged-failed] Hindi masuri kung naka-catalog ang sidecar na { $problem-path }: { $technical-details }
    [check-sidecar-ownership-failed] Hindi masuri ang pagmamay-ari ng sidecar para sa { $problem-path }: { $technical-details }
    [sidecar-shared] Ginagamit din ang sidecar na { $problem-path } ng { $problem-other }; piliin ang bawat larawang gumagamit nito
    [file-shared] Ginagamit din ang { $problem-path } ng { $problem-other } (catalog ID { $problem-catalog-id }). Piliin ang bawat virtual na kopya at reference bago ilipat sa trash
    [not-regular-file] Hindi regular na file ang { $problem-path }
    [file-missing] Nawawala ang { $problem-path }
    [file-inaccessible] Hindi ma-access ang { $problem-path }: { $technical-details }
    [check-shared-failed] Hindi masuri kung nakabahagi ang { $problem-path }: { $technical-details }
    [duplicate-path-in-plan] May higit sa isang path ang { $problem-path } sa delete plan; walang file na inilipat para sa mga apektadong unit
    [same-file-check-failed] Hindi masuri kung parehong file ang { $problem-path } at { $problem-other }: { $technical-details }; walang file na inilipat para sa mga apektadong unit
   *[raw] { $technical-details }
}
library-sign-waiting-files = Nakabahagi. Naghihintay sa mga file ng { $count ->
    [one] { $count } larawan
   *[other] { $count } larawan
} mula sa ibang kompyuter
library-sign-synced-time = Nakabahagi. Lahat ay naka-sync{ $time-kind ->
    [zero] { "" }
   *[nonzero] { ", huli sa " }{ $time }
}
library-sign-syncing = Nakabahagi. Nagsi-sync{ $waiting-kind ->
    [zero] { "" }
    [one] { ". Isang larawan o folder ang naghihintay na maipadala" }
   *[many] { ". " }{ $waiting } larawan o folder ang naghihintay na maipadala
}

# Library awaited-photo previews.
library-awaited-video-short = Wala sa kompyuter na ito
library-awaited-video-long = Nasa ibang kompyuter ang video na ito. Mga preview lamang ng mga larawan ang nakabahagi sa proyektong ito
library-awaited-no-file-short = Wala pa rito ang file
library-awaited-no-file-long = Nasa ibang kompyuter ang file. Dumarating ito kapag bukas ang Lumenark doon
library-awaited-outdated-short = Naghihintay sa bagong preview
library-awaited-outdated-long = May nag-edit ng larawang ito pagkatapos gawin ang preview. Dumarating ang isang bago kapag bukas ang Lumenark sa isang kompyuter na may orihinal
library-awaited-preview-short = Preview
library-awaited-preview-original-long = Paparating na ang orihinal. Maaari mong i-edit ang larawan kapag nandito na ito
library-awaited-preview-only-long = Mga preview lamang ang nakabahagi sa proyektong ito. Maaari mong i-rate at ilarawan ang larawan, ngunit hindi i-edit

# Library shared-projects window. { $rights } and { $field } are stable
# app-side keys.
library-rights-name = { $rights ->
    [owner] Iyo
    [edit] Maaari mong i-edit
    [comment-and-rate] Maaari kang magkomento at mag-rate
   *[view] Maaari mong tingnan
}
library-connect-hub = Kumonekta muna sa Hub, sa Mga Setting sa pahina ng Kolaborasyon
library-connect-hub-page = Kumonekta muna sa Hub, sa Mga Setting sa pahina ng Kolaborasyon.
library-shared-projects-title = Mga nakabahaging proyekto
library-shared-on-this-computer = Sa kompyuter na ito
library-shared-none-can-share = Wala. Upang magbahagi ng proyekto, piliin ang “Ibahagi…” sa menu nito.
library-shared-none-cannot-share = Wala. Upang sumali sa isang proyekto, ilagay ang code ng isang imbitasyon.
library-waiting-for-hub = Naghihintay sa Hub…
library-shared-too-large = { $count ->
    [one] { $count } larawan
   *[other] { $count } larawan
} hindi maipadala, dahil hindi tumatanggap ang Hub ng mga file na ganito ang laki
library-shared-show-photos = Ipakita ang mga larawan
library-shared-decide = Magpasya…
library-shared-delete-received = Tanggalin ang mga natanggap na file…
library-shared-keep-normal = Panatilihin bilang normal na proyekto…
library-shared-keep-only-here = Panatilihin lamang dito
library-shared-keep-only-here-hint = Huwag ipadala ang mga pagbabagong hindi tinanggap ng Hub. Hindi nakikita ng iba ang mga ito
library-shared-only-in-hub = Sa Hub lamang
library-shared-none-other = Wala. Lumilitaw dito ang mga proyektong ibinabahagi o sinasalinan mo sa ibang kompyuter.
library-shared-add-to-computer = Idagdag sa kompyuter na ito
library-shared-join-with-code = Sumali gamit ang code
library-shared-code-hint = Code ng isang imbitasyon
library-shared-join = Sumali
library-share-question = Ibahagi ang “{ $name }”?
library-share-question-text = { $count ->
    [one] { $count } larawan
   *[other] { $count } larawan
} kasama ang kanilang mga edit, rating, keyword, paglalarawan, lokasyon, at komento ay ipinapadala sa { $server }, at gayundin ang mga pagbabago sa kalaunan. Nakikita ng sinumang nagpapatakbo ng Hub na ito ang mga ito.
library-share-send-originals = Ipadala ang mga orihinal na file
library-share-originals-hint = Maaari i-edit ng iba ang mga larawan, at makita ang lahat ng edit agad-agad.
library-share-previews-hint = Mas maliliit na larawan lamang ang nakukuha ng iba, na maaari nilang i-rate at ilarawan.
library-share-files-hint = Ipinapadala ang mga file habang bukas ang Lumenark sa kompyuter na ito.
action-share = Ibahagi
library-stop-sharing-question = Ihinto ang pagbabahagi?
library-stop-sharing-text = Nagiging normal na proyekto ito sa kompyuter na ito, kasama ang lahat ng larawan at edit. Mananatili lamang dito ang mga pagbabagong hindi pa naipadala.{ $without-kind ->
    [zero] { "" }
   *[nonzero] { "\u000A\u000A" }Wala sa kompyuter na ito ang mga orihinal ng { $without ->
        [one] { $without } larawan
       *[other] { $without } larawan
    }. Hindi na sila darating, at walang preview ng mga ito pagkatapos nito.
}
library-stop-sharing-accept = Ihinto ang pagbabahagi
library-stop-for-everybody = Para sa lahat
library-stop-for-everybody-hint = Pinapanatili ng iba ang mayroon sila, ngunit hindi na nakakakuha ng mga pagbabago.
library-leave-question = Umalis sa proyekto?
library-leave-text = Hindi ka na nakakakuha ng mga pagbabago, sa alinman sa iyong mga kompyuter. Maaari kang muling imbitahin ng may-ari. Mananatili lamang dito ang iyong mga pagbabagong hindi pa naipadala.
action-leave = Umalis
library-leave-delete-received = Tanggalin ang natanggap ko
library-leave-delete-hint = Napupunta sa trash ang mga file ng iba, at inaalis sa aklatan ang kanilang mga larawan at ang iyong mga edit sa mga ito. Hindi mo maa-undo iyon sa Lumenark. Mananatili ang mga larawang idinagdag mo.
library-leave-keep-hint = Nagiging normal na proyekto ito sa kompyuter na ito, kasama ang lahat ng larawan at edit.
library-delete-received-question = Tanggalin ang mga natanggap na file?
library-delete-received-text = Napupunta sa trash ang mga file ng { $count ->
    [one] { $count } larawan
   *[other] { $count } larawan
} mula sa iba. Inaalis sa aklatan ang mga larawan at ang iyong mga edit sa mga ito. Hindi mo maa-undo iyon sa Lumenark. Mananatili ang mga larawang idinagdag mo.
library-keep-normal-question = Panatilihin ito bilang normal na proyekto?
library-keep-normal-text = Mananatili ang lahat ng larawan at edit. Hindi na ito konektado sa nakabahaging proyekto.
action-keep = Panatilihin
library-status-project-shared = Nakabahagi ang “{ $name }”
library-error-share-project = Nabigong ibahagi ang proyekto: { $technical-details }
library-status-project-not-shared = Hindi na nakabahagi ang proyekto sa kompyuter na ito
library-error-stop-sharing = Nabigong ihinto ang pagbabahagi: { $technical-details }
library-status-project-already-here = Nasa kompyuter na ito na ang proyektong ito
library-status-receiving-project = Tinatanggap ang “{ $name }”
library-error-add-project = Nabigong idagdag ang proyekto: { $technical-details }
library-error-leave-project = Nabigong umalis sa proyekto: { $technical-details }
library-status-moving-received-files = Inililipat ang mga natanggap na file sa trash…
library-error-delete-received-files = Nabigong tanggalin ang mga natanggap na file: { $technical-details }
library-error-received-not-deleted = { $count ->
    [one] { $count } larawan
   *[other] { $count } larawan
} hindi matanggal at mananatili sa aklatan: { $problem-kind ->
    [refresh-failed] Inilipat ang mga file, ngunit nabigong i-refresh ang aklatan: { $technical-details }
    [recheck-photo-failed] Hindi masuri muli ang larawan bago iproseso: { $technical-details }
    [changed-before-processing] Nagbago ang katalogo o mga file bago iproseso. Pinanatili ang mga entry nito; subukan muli ang aksyon sa trash
    [catalog-changed-during-move] Nagbago ang katalogo habang inililipat ang mga file. Pinanatili ang mga entry nito; walang karagdagang file na inilipat
    [recheck-catalog-failed] Hindi masuri muli ang katalogo habang inililipat ang mga file: { $technical-details }. Pinanatili ang mga entry nito; walang karagdagang file na inilipat
    [move-failed] Hindi mailipat ang { $problem-path } sa trash: { $technical-details }
    [catalog-changed-retry] Nagbago ang katalogo habang inililipat ang mga file. Pinanatili ang mga entry nito; subukan muli ang aksyon sa trash
    [catalog-remove-failed] Inilipat sa trash ang mga file, ngunit nabigong alisin ang mga entry ng katalogo: { $technical-details }
    [same-file-as-companion] Parehong file ang orihinal at ang companion nito
    [compare-companion-failed] Hindi maihambing ang orihinal at ang companion nito: { $technical-details }
    [inspect-sidecars-failed] Hindi masuri ang mga sidecar para sa { $problem-path }: { $technical-details }
    [sidecar-cataloged-as-photo] Ang sidecar na { $problem-path } ay naka-catalog din bilang larawang { $problem-other }
    [check-sidecar-cataloged-failed] Hindi masuri kung naka-catalog ang sidecar na { $problem-path }: { $technical-details }
    [check-sidecar-ownership-failed] Hindi masuri ang pagmamay-ari ng sidecar para sa { $problem-path }: { $technical-details }
    [sidecar-shared] Ginagamit din ang sidecar na { $problem-path } ng { $problem-other }; piliin ang bawat larawang gumagamit nito
    [file-shared] Ginagamit din ang { $problem-path } ng { $problem-other } (catalog ID { $problem-catalog-id }). Piliin ang bawat virtual na kopya at reference bago ilipat sa trash
    [not-regular-file] Hindi regular na file ang { $problem-path }
    [file-missing] Nawawala ang { $problem-path }
    [file-inaccessible] Hindi ma-access ang { $problem-path }: { $technical-details }
    [check-shared-failed] Hindi masuri kung nakabahagi ang { $problem-path }: { $technical-details }
    [duplicate-path-in-plan] May higit sa isang path ang { $problem-path } sa delete plan; walang file na inilipat para sa mga apektadong unit
    [same-file-check-failed] Hindi masuri kung parehong file ang { $problem-path } at { $problem-other }: { $technical-details }; walang file na inilipat para sa mga apektadong unit
   *[raw] { $technical-details }
}
library-status-removed-others = Inalis ang { $count ->
    [one] { $count } larawan
   *[other] { $count } larawan
} ng iba sa kompyuter na ito
library-status-changes-stay-here = Mananatili lamang sa kompyuter na ito ang mga pagbabagong ito
library-error-keep-changes = Nabigong panatilihin ang mga pagbabago: { $technical-details }
library-error-store-project-settings = Nabigong i-imbak ang mga setting ng proyekto: { $technical-details }
library-member-rights = { $rights ->
    [view] Tingnan
    [comment-and-rate] Magkomento at mag-rate
    [edit] I-edit
   *[owner] May-ari
}
library-member-rights-hint = { $rights ->
    [view] Nakikita nila ang mga larawan na may lahat ng edit, at nakukuha nila ang mga file.
    [comment-and-rate] Maaari rin silang magsulat ng mga komento, magbigay ng mga bituin, at magtakda ng mga label ng kulay.
   *[edit] Maaari nilang baguhin ang lahat, at magdagdag din at mag-alis ng mga larawan.
}
library-members-owner-only = Ang may-ari lamang ng proyekto ang maaaring mag-imbita at mag-alis ng mga tao.
library-members-delete-files = Tanggalin ang mga file para sa lahat
library-members-delete-files-hint = Kung may nag-alis ng larawan sa proyekto, napupunta sa kanilang trash ang file na natanggap ng iba. Palaging mananatili ang mga file na idinagdag nila sa kanilang sarili, at gayundin ang mga larawang may mga pagbabagong hindi pa naipadala. Kung wala ito, hindi kailanman tinatanggal ang mga natanggap na file.
library-members-header = Mga Miyembro
action-refresh = I-refresh
library-members-nobody = Wala nang iba pang may access.
library-members-since = mula { $date }
library-members-remove = Alisin…
library-members-invite = Mag-imbita ng isang tao
library-members-no-permissions = Walang mga pahintulot ang bersyong ito ng Hub, kaya maaaring baguhin ng lahat ng iniimbita mo ang lahat. I-update ang Hub upang piliin kung ano ang maaari nilang gawin.
library-members-they-can = Maaari nila
library-members-create-code = Gumawa ng code
library-members-invitation-text = Para sa isang tao, na may pahintulot na “{ $rights }”. Gumagana ito ng { $minutes } pang minuto.
library-members-invitation-hint = Kailangan din nila ang address ng Hub. Inilalagay nila ang dalawa sa Mga Setting, sa pahina ng Kolaborasyon, o ang code lamang sa “Mga nakabahaging proyekto” kung ginagamit na nila ang Hub na ito.
library-members-title = Mga tao sa “{ $name }”
library-members-remove-question = Alisin si { $name } sa proyekto?
library-members-remove-text = Hindi na sila nakakakuha ng mga pagbabago, sa alinman sa kanilang mga kompyuter. Mananatili sa kanila ang mga file at edit na natanggap na nila, at walang makalalang sa mga iyon.
library-conflict-field = { $field ->
    [edits] Mga Edit
    [rating] Rating
    [color] Label ng kulay
    [flag] Flag
    [title] Pamagat
    [caption] Caption
    [creator] Gumawa
    [copyright] Copyright
    [location] Lokasyon
    [capture-time] Capture time
    [custom] Custom na field
    [name] Pangalan
   *[value] Value
}
library-conflict-value-none = Wala
library-conflict-value-rating = { $value } sa 5 bituin
library-conflict-value-rejected = Tinanggihan
library-conflict-value-picked = Pinili
library-conflict-value-removed = Inalis
library-conflicts-title = Binago mo at ng iba
library-conflicts-text = Ikaw at ibang tao ay nagbago ng mga value na ito sa parehong oras. Pinapanatili ng iyong mga larawan ang iyong mga value hanggang magpasya ka, at pinapanatili ng iba ang kanila.
library-conflicts-keep-mine = Panatilihin lahat ng akin…
library-conflicts-use-theirs = Gamitin lahat ng kanila…
library-conflicts-field-of = { $field } ng { $name }
library-conflicts-you = Ikaw
library-conflicts-keep-mine-button = Panatilihin ang akin
library-conflicts-use-theirs-button = Gamitin ang kanila
library-conflicts-use-all-question = Gamitin ang { $count } value ng iba?
library-conflicts-keep-all-question = Panatilihin ang { $count } sa iyong mga value?
library-conflicts-use-all-text = Pinapalitan ang iyo. Mananatili sa kasaysayan ng mga larawan ang iyong mga edit, ngunit hindi maibabalik ang iyong mga rating, label, at paglalarawan.
library-conflicts-keep-all-text = Pinapalitan nila ang mga sa iba sa lahat ng kompyuter. Mananatili sa kasaysayan ng mga larawan ang mga edit.
library-conflicts-use-for-all = Gamitin para sa lahat
library-error-read-conflicts = Nabigong basahin ang dapat mong pagpasiyahan: { $technical-details }
library-error-store-decision = Nabigong i-imbak ang iyong pasya: { $technical-details }

# Import progress, reports, views, and history merged from the parent branch.
import-summary = { $state ->
    [pending] Hindi pa nasisimulan ang pag-import
    [running] Tumatakbo ang pag-import
    [interrupted] Nauntol ang pag-import
    [failed] Nabigo ang pag-import
    [cancelled] Nahinto ang pag-import
   *[completed] Tapos na ang pag-import
}: { $added } idinagdag{ $combined-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $combined } JPEG pinagsama sa RAW
}{ $duplicates-kind ->
    [zero] { "" }
   *[nonzero] { ", " }nasa aklatan na ang { $duplicates }
}{ $found-again-kind ->
    [zero] { "" }
   *[nonzero] { ", " }muling nahanap ang { $found-again }
}{ $replaced-kind ->
    [zero] { "" }
   *[nonzero] { ", " }pinalitan ang { $replaced }
}{ $with-sidecar-kind ->
    [zero] { "" }
   *[nonzero] { ", " }may XMP sidecar ang { $with-sidecar }
}{ $unsupported-kind ->
    [zero] { "" }
   *[nonzero] { ", " }nalaktawan ang { $unsupported } sa iba pang format
}{ $failed-kind ->
    [zero] { "" }
   *[nonzero] { ", " }nabigo ang { $failed }
}{ $not-removed-kind ->
    [zero] { "" }
   *[nonzero] { ", " }hindi inalis sa source ang { $not-removed }
}{ $developed-kind ->
    [zero] { "" }
   *[nonzero] { ", " }may dayuhang develop mapping ang { $developed }
}{ $left-kind ->
    [zero] { "" }
   *[nonzero] { ", " }natitira ang { $left }
}

import-report-title = Ulat ng pag-import

import-report-not-imported = Hindi na-import

import-report-not-removed = Na-import, ngunit nasa camera o card pa rin

import-report-failed-sidecars = Na-import nang walang XMP sidecar

import-report-comment-issues = Na-import nang walang komento (pinanatili ang standard na metadata)

import-report-foreign-edits-title = May nahanap na mga edit ng iba pang aplikasyon

import-report-foreign-edits-description = Ina-import ang mga sinusuportahang global na field kapag posible. Mananatili sa mga file ang dayuhang XMP.

import-report-foreign-edit-count = { $name }: { $count ->
    [one] { $count } larawan
   *[other] { $count } larawan
}

import-report-develop-title = Dayuhang develop compatibility

import-report-develop-summary = { $image } — { $source } (mapping v{ $mapping-version }, process { $process-kind ->
    [version] { $process }
    [assumed-2012] ipinapalagay na Process 2012
   *[unknown] hindi alam
})

import-report-develop-counts = { $mapped } na-mapa, { $changed } nabago; { $applied ->
    [applied] inilapat
   *[not-applied] hindi inilapat
}

status-importing-photos = Nag-i-import ng mga larawan…

status-import-stopping = Hinihinto…

import-action-stop = Ihinto ang pag-import
import-stop-question = Ihinto ang pag-import na ito?
import-stop-text = Tapos na ang { $done } sa { $total } file. Mananatili sa aklatan ang mga larawang na-import na, at maaari mong ipagpatuloy ang iba mamaya. Ipinagpapatuloy ang pag-import hanggang magpasya ka.
import-stop-decline = Ipagpatuloy ang pag-import

import-progress = { $done } ng { $total }

import-job-problem = { $state ->
    [pending] Hindi pa nasisimulan ang pag-import
    [running] Tumatakbo ang pag-import
    [interrupted] Nauntol ang pag-import
    [failed] Nabigo ang pag-import
    [cancelled] Nahinto ang pag-import
   *[completed] Tapos na ang pag-import
}: { $technical-details }

error-import-not-finished = Hindi pa tapos ang pag-import: { $technical-details }

error-import-history-read = Nabigong basahin ang mga huling pag-import: { $technical-details }

error-import-history = Nabigong i-update ang kasaysayan ng pag-import: { $technical-details }

import-interrupted = May nauntol na pag-import

import-left-to-import = { $count ->
    [one] { $count } larawan natitirang i-import
   *[other] { $count } larawan natitirang i-import
}

import-action-show = Ipakita

import-action-continue = Ipagpatuloy

import-action-continue-import = Ipagpatuloy ang pag-import

import-continue-hint = I-import ang natitira gamit ang parehong mga pagpipilian

import-interrupted-count = { $count ->
    [one] { $count } pag-import ang nauntol
   *[other] { $count } pag-import ang nauntol
}

import-history-title = Kasaysayan ng pag-import

import-history-preserved = Mananatili sa aklatan ang mga larawan kung aalisin mo ang isang pag-import sa listahang ito.

import-history-empty = Wala pang mga pag-import

import-history-running = Nag-i-import ngayon. Ipinapakita ng status bar ang pag-unlad

import-history-unreadable = Hindi mabasa ang mga ito

import-action-retry-failed = Subukan muli ang mga nabigong file

import-retry-hint = I-import muli ang mga nabigong file, halimbawa pagkatapos mong magpaluwag ng espasyo sa disk

import-action-show-report = Ipakita ang ulat

import-report-hint = Ilista ang mga file na may problema

import-action-remove = Alisin

import-remove-hint = Kalimutan ang pag-import na ito. Mananatili sa aklatan ang mga larawan

import-wait-finished = Maghintay hanggang matapos ang kasalukuyang pag-import

import-dropped-files = { $count ->
    [one] { $count } inihulog na file
   *[other] { $count } inihulog na file
}

import-drop-mixed = Maghulog ng mga file o isang folder lamang upang i-import ang mga ito

import-none = Wala

import-button = Mag-import ng { $files-kind ->
    [photos] { $photos ->
    [one] { $photos } larawan
   *[other] { $photos } larawan
}
    [videos] { $videos ->
    [one] { $videos } video
   *[other] { $videos } video
}
   *[both] { $photos ->
    [one] { $photos } larawan
   *[other] { $photos } larawan
} at { $videos ->
    [one] { $videos } video
   *[other] { $videos } video
}
}{ $skipped-kind ->
    [zero] { "" }
   *[nonzero] { ", " }laktawan ang { $skipped }
}

import-folder-in-library = Folder sa aklatan

import-create-folder-inside = Gumawa ng bagong folder dito

import-create-folder = Gumawa ng bagong folder

import-folder-name-hint = Pangalan ng folder

import-missing-select-photos = Piliin muna ang mga larawang i-i-import

import-missing-destination = Piliin muna ang folder para sa mga larawan

import-missing-folder-name = Ilagay muna ang pangalan para sa bagong folder

import-from = Mula sa

import-folder-with-photos = Folder na may mga larawan

import-memory-card = Card ng memorya: { $name }

import-camera = Kamera: { $name }

import-looking-for-devices = Hinahanap ang mga camera at memory card…

import-no-devices = Walang nakakonektang camera o memory card.

import-search-again = Maghanap muli

import-include-subfolders = Isama ang mga subfolder

import-create-source-folders = Gawin ang mga folder ng source

import-only-new-photos = Mga bagong larawan lamang

import-only-show-new-photos = Ipakita lamang ang mga bagong larawan

import-all-formats = Lahat ng format

import-select-all = Piliin lahat

import-select-none = Huwag pumili

import-photo-size-hint = Laki ng mga larawan

import-compare-library = Ihambing ang { $count ->
    [one] { $count } larawan
   *[other] { $count } larawan
} sa aklatan…

import-compare-library-hint = Maaaring nasa aklatan na ang mga larawang ito. Piliin kung lalaktawan ang mga ito, papalitan ang larawan sa aklatan, o pananatilihin ang pareho

import-filter-shown = { $shown } sa { $all } ang ipinapakita, { $selected } ang napili

import-comparing-library = Inihahambing sa aklatan: { $checked } ng { $all }

import-looking-similar = Hinahanap ang mga magkatulad na larawan: { $count } natitira

import-library-not-compared = { $count ->
    [one] { $count } larawan
   *[other] { $count } larawan
} ng aklatan hindi pa naihahambing

import-unsupported-count = Sa iba pang format: { $count }

import-exports-left-out = Mga folder na may pag-export, hindi ipinapakita: { $count }

import-exports-left-out-hint = Hindi mga larawang i-i-import ang mga pag-export ng mga proyekto. Piliin ang gayong folder mismo upang i-import ang mga ito.

import-unreadable-folders = Mga folder na hindi mabasa: { $count }

import-not-read = Hindi nabasa

import-looking-for-photos = Hinahanap ang mga larawan…

import-choose-source = Pumili ng camera o folder na may mga larawan.

import-no-photos = Walang mga larawan dito.

import-no-filter-match = Walang larawang tumutugma sa filter.

import-compare-with-library = Ihambing sa aklatan

import-compare-with-similar-new = Ihambing sa mga magkatulad na bagong larawan

import-compare-with-similar-new-ellipsis = Ihambing sa mga magkatulad na bagong larawan…

import-compare-with-library-ellipsis = Ihambing sa aklatan…

import-choose = Pumili…

import-combine-raw-jpeg = Pagsamahin ang RAW at JPEG

import-combine-raw-jpeg-hint = Ang isang RAW at isang JPEG o HEIC file na may parehong pangalan sa parehong folder ay nagiging isang larawan. Ine-edit ng Lumenark ang RAW file at pinapanatili ang isa pa kasama nito

import-include-videos = Isama ang mga video

import-include-videos-hint = Nakakakuha ang mga video ng mga rating, keyword, at folder tulad ng mga larawan. Bumubukas ang mga ito sa default na player ng system

import-look-for-similar = Maghanap ng mga magkatulad na larawan

import-look-for-similar-hint = Inihahambing kung ano ang itsura ng mga bagong larawan sa mga nasa aklatan, halimbawa upang makahanap ng mas maliliit na kopya. Binabasa nito nang buo ang bawat larawan, kaya mas tumatagal. Ina-import ang mga magkatulad na larawan maliban kung magpasya ka ng iba

import-similar-library-hint = Nakikita lamang ang mga magkatulad na larawan kung naihambing na ang aklatan noon. Gamitin ang “Maghanap ng mga magkatulad na larawan…” sa Aklatan para doon

import-similar-disabled-camera = Hindi para sa mga camera, dahil masyadong maliiit ang kanilang mga preview

import-leave-files = Iwanan kung nasaan sila

import-camera-copy-disabled-hint = Dapat kopyahin ang mga larawan sa camera o memory card, dahil hindi ito palaging nakakonekta

import-copy-to-folder = Kopyahin ang mga ito sa isang folder

import-source-stays = Mananatili ang source

import-move-to-folder = Ilipat ang mga ito sa isang folder

import-move-hint = Tinatanggal ang bawat larawan sa source pagkatapos suriin ang kopya nito

import-destination-folder = Folder para sa mga larawan

import-by-date = Gumamit ng mga subfolder para sa taon, buwan, at araw

import-back-to-library-hint = Bumalik sa aklatan (Esc)

import-folder-missing = Hindi umiiral ang folder na ito: { $path }

import-project-folder = Sa folder sa disk ng proyekto

import-project-folder-hint = Iminumungkahi dahil para sa proyektong ito ang mga larawan. Mananatili kung nasaan ang mga file na nasa folder nito na. Isang beses lamang bilang ang ibang pagpipilian.

import-new-photos = Mga bagong larawan

import-preset = Preset

import-edits = Mga Edit

import-keywords = Mga Keyword

import-keywords-example-hint = Kliyente X, Mga Lugar/Italya

import-keywords-separator-hint = Pinaghihiwalay ng mga comma. Inilalagay ng / ang isang keyword sa loob ng iba

import-metadata = Metadata

import-template-deleted = Isang template na tinanggal

import-custom-template-hint = Pinupunan ang mga custom na field na walang value ang mga larawan

import-same-as-previous = Pareho sa nakaraang larawan

import-previous-edits-hint = Ang mga adjustment nito, walang mga layer, pag-aayos, at crop

import-no-develop-presets = Mag-save ng mga preset sa Develop upang mapili ang mga ito dito

import-only-watched-folder = Para lamang sa isang binabantayang folder

import-delete = Tanggalin

import-delete-preset-hint = Hindi nagbabago ang aklatan

import-save-ellipsis = I-save…

import-save-preset-hint = I-save ang mga pagpipilian sa ibaba upang magamit muli ang mga ito

import-preset-name-hint = Pangalan ng preset

import-action-save = I-save

import-action-replace = Palitan

import-save-presets-error = Nabigong i-save ang mga preset: { $technical-details }

import-edits-as-imported = Kung paano na-import

import-edits-from-library = Ang mga sa larawan sa aklatan

import-choice-name = { $choice ->
    [skip] Laktawan
    [replace] Palitan
    [keep-both] Panatilihin ang pareho
   *[undecided] Hindi pa napagpasiyahan
}

import-choice-description = { $choice ->
    [skip] Panatilihin lamang ang larawan sa aklatan
    [replace] Gamitin ang bagong file, kasama ang mga edit at rating ng aklatan
   *[keep-both] I-import ang bagong file bilang ibang larawan
}

import-badge = { $kind ->
    [replaces] Papalit
    [keep-both] Panatilihin ang pareho
    [keep] Panatilihin
    [in-library] Sa aklatan
    [same-shot] Parehong kuha sa aklatan
    [similar-in-library] Magkatulad sa aklatan
    [similar-new] Magkatulad na bagong larawan
    [sharpest] Mas matalas
    [stays] Mananatili
   *[similar] Magkatulad
}

import-review-title = { $side ->
    [new-file] Bagong file
    [in-library] Sa aklatan
    [stays] Mananatili
   *[similar] Magkatulad
}

import-facts-label = { $field ->
    [name] Pangalan
    [pixels] Mga Pixel
    [file-size] Laki ng file
    [taken] Kinunan
    [folder] Folder
   *[edits] Mga Edit
}

import-edits-text = { $state ->
    [edited] Na-edit
   *[not-edited] Hindi na-edit
}{ $rating-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $rating }
}{ $variant-kind ->
    [zero] { "" }
   *[nonzero] { ", " }virtual na kopya { $variant }
}

import-loading = Naglo-load…

import-only-small-preview = Maliiit na preview lamang, hanggang ma-import ito

import-all-photos = Lahat ng larawan

import-back-to-all-photos-hint = Bumalik sa lahat ng larawan (Esc)

import-previous-photo-hint = Nakaraang larawan (left arrow key)

import-next-photo-hint = Susunod na larawan (right arrow key)

import-review-similar-look = Magkamukha. Maaaring kopya ito, o ibang larawan ng parehong paksa

import-review-same-shot = Parehong pangalan at oras, ngunit ibang file

import-review-camera-same = Parehong pangalan, laki, at oras

import-review-identical = Magkapareho ang mga file

import-copy-number = Kopya { $number }

import-choice-shortcut-hint = { $choice ->
    [skip] Key { $number }
    [replace] Hindi tinatanggal ang nakaraang file. Gumagamit din ang mga virtual na kopya ng bagong file. Key { $number }
   *[keep-both] Hindi nagbabago ang larawan sa aklatan. Key { $number }
}

import-choice-disabled-hint = Nasa aklatan ang file na ito bilang JPEG ng isang larawang RAW, o isa lamang sa dalawa ang RAW file. Hindi akma ang parehong mga edit

import-use-choice-for-all = Gamitin ang “{ $choice ->
    [skip] Laktawan
    [replace] Palitan
   *[keep-both] Panatilihin ang pareho
}” para sa lahat ng { $count } { $kind ->
    [identical] magkaparehong
   *[matching] tumutugmang
} larawan

import-duplicate-counts = { $skip-kind ->
    [zero] { "" }
   *[nonzero] Laktawan: { $skip }
}{ $replace-kind ->
    [zero] { "" }
   *[nonzero] { $skip-kind ->
    [zero] { "" }
   *[nonzero] { " · " }
}Palitan: { $replace }
}{ $keep-both-kind ->
    [zero] { "" }
   *[nonzero] { $skip-kind ->
    [zero] { $replace-kind ->
    [zero] { "" }
   *[nonzero] { " · " }
}
   *[nonzero] { " · " }
}Panatilihin ang pareho: { $keep-both }
}

import-watch-folder-with-new-photos = Folder na may mga bagong larawan

import-watch-combine-hint = Nagiging isang larawan ang RAW at JPEG file ng isang kuha

import-watch-show-each-large = Ipakita nang malaki ang bawat bagong larawan

import-watch-description = Agad-agad na ina-import ang mga bagong larawan sa folder na ito. Piliin ang folder kung saan sine-save ng software ng iyong camera ang mga larawan nito.

import-watch-folder-to-watch = Folder na babantayan

import-watch-import-existing = I-import ang mga larawang nandiyan na

import-watch-missing-folder = Piliin muna ang folder na babantayan

import-watch-title = Bumantay ng folder

import-watch-start = Simulan ang pagbabantay

import-watching = Binabantayan ang { $folder }

import-watching-without-exports = Binabantayan ang { $folder }, walang mga pag-export ng mga proyekto

import-watch-session-ended = Natapos ang session: { $count ->
    [one] { $count } larawan
   *[other] { $count } larawan
} idinagdag

import-watch-stopped = Nahinto ang pagbabantay sa folder: { $count ->
    [one] { $count } larawan
   *[other] { $count } larawan
} idinagdag

import-watch-internal-error = Nahinto ang pagbabantay sa folder: may internal na error

import-watch-new-photos = Mga bagong larawan: { $count ->
    [one] { $count } larawan
   *[other] { $count } larawan
}

import-watch-stop = Ihinto ang pagbabantay

import-watch-show-new-photos = Ipakita ang mga bagong larawan

import-watch-show-new-photos-hint = Ipakita nang malaki ang bawat bagong larawan habang bukas ang Aklatan

import-watch-not-imported = { $count } hindi na-import

import-watch-retry-hint = Awtomatikong sinubukan muli

import-watch-unavailable = Hindi available ang binabantayang folder

import-watch-session-count = { $name }: { $count } bago

import-watch-folder-count = Binabantayan ang { $name }: { $count } bago

# Tethered sessions. Session names, camera models, firmware versions, setting
# values of the camera, and raw diagnostics are values and remain verbatim.
# Select keys are stable app values, not English text. The storage keys match
# the stable capturetarget values of the camera contract.
import-tether-folder-hint = Folder para sa lahat ng session
import-tether-subfolders = { $subfolders ->
    [none] Walang mga subfolder
    [by-hour] Isang subfolder para sa bawat oras
   *[by-shot-number] Isang subfolder para sa bawat 100 kuha
}
import-tether-missing-library = I-install muna ang libgphoto2
import-tether-missing-session-name = Ilagay muna ang pangalan para sa session
import-tether-missing-folder = Piliin muna kung saan ie-save ang mga larawan
import-tether-install-macos = I-install ito gamit ang Homebrew: brew install libgphoto2
import-tether-install-linux = I-install ang package na libgphoto2 (Fedora) o libgphoto2-6 (Debian at Ubuntu)
import-tether-library-missing = Kailangan ng pagkontrol sa mga camera ang libreng library na libgphoto2, na hindi natagpuan.
import-tether-error-library-missing = Hindi naka-install ang libgphoto2: { $technical-details }
import-tether-error-in-use = Ginagamit ng ibang programa ang camera. Isara ang mga programang nagpapakita ng mga larawan nito
import-tether-error-disconnected = Nawala ang koneksyon sa camera
import-tether-error-busy = Abala ang camera
import-tether-error-not-supported = Hindi sinusuportahan ng camera ang bagay na ito
import-tether-check-again = Suriin muli
import-tether-watch-works = Gumagana ang “Bumantay ng folder…” nang wala ito.
import-tether-description = Ine-save ang mga larawan ng isang session sa sariling folder ng mga ito, at ina-import.
import-tether-session-label = Sesyon
import-tether-session-name-hint = Pangalan ng session
import-tether-save-folder-in = I-save ang folder nito sa
import-tether-session-exists = Umiiral na ang session na ito, at ipinagpapatuloy.
import-tether-session-title = Nakakabit na sesyon
import-tether-start-session = Simulan ang session
import-tether-next-photos-title = Mga susunod na larawan
import-tether-next-photos-description = Ang nakukuha ng mga susunod na larawan ng session na ito kapag na-import ang mga ito.
import-tether-use-for-next = Gamitin para sa mga susunod na larawan
import-tether-setting-name = { $kind ->
    [shutter-speed] Bilis ng shutter
    [aperture] Aperture
    [iso] ISO
    [exposure-compensation] Exposure compensation
    [white-balance] White balance
    [focus-mode] Focus mode
   *[storage] I-save ang mga larawan sa
}
import-tether-setting-short-name = { $kind ->
    [iso] ISO
    [exposure-compensation] ±
    [white-balance] WB
    [focus-mode] Focus
   *[storage] I-save sa
}
import-tether-setting-fixed-hint = { $name }, pinili ng camera
import-tether-storage-choice = { $storage ->
    [internal-ram] Sa kompyuter na ito lamang
   *[memory-card] Pati na ang memory card
}
import-tether-capturing = Kumukuha…
import-tether-capture = Kumuha
import-tether-take-photo = Kumuha ng larawan
import-tether-firmware = Firmware { $version }
import-tether-firmware-unknown = Hindi alam ang firmware
import-tether-live-view = Live na tanawin
import-tether-connecting = Kumokonekta…
import-tether-disconnect = Mag-disconnect
import-tether-session-ellipsis = Nakakabit na sesyon…
import-tether-button-hint = Kontrolin ang isang camera na nakakonekta sa USB, at i-import ang mga larawan nito agad-agad
import-tether-session-started = Sinimulan ang “{ $name }”
import-tether-camera-lost = { $model }: { $technical-details }
import-tether-saving = Ine-save ang mga huling larawan…
import-tether-connect-hint = Ikonekta ang isang camera gamit ang USB cable, at buksan ito.
import-tether-connect-camera = Ikonekta ang { $model }
import-tether-next-photos-hint = Piliin ang mga edit at keyword na nakukuha ng mga susunod na larawan
import-tether-next-photos-ellipsis = Mga susunod na larawan…
import-tether-end-session = Tapusin ang session
import-tether-live-view-of = Live view ng { $model }
import-tether-close-live-view = Isara ang live view

# Stacks in the import view: new photos that look similar are shown as one photo
# until the user opens them. "Decided" groups have a choice for each photo.
import-stacks-toggle = I-stack ang mga magkatulad na larawan
import-stacks-toggle-hint = Ipakita ang mga bagong larawang magkamukha bilang isa. Lahat sila ay ina-import maliban kung magpasya ka ng iba
import-groups-decided = { $groups ->
    [one] { $groups } grupo, { $decided } napagpasiyahan
   *[other] { $groups } grupo, { $decided } napagpasiyahan
}
import-groups-review = Suriin ang mga grupo…
import-groups-review-hint = Ihambing ang mga magkatulad na bagong larawan nang magkabi-kabila, at piliin kung alin ang i-i-import
# Short labels on a small photo.
import-stack-identical = Magkaparehong file
import-stack-burst = Burst · { $seconds } s
import-stack-same-time = Parehong oras
import-stack-similar = Magkatulad
# The same for the title of an open stack.
import-stack-title-identical = { $count ->
    [one] { $count } magkaparehong file
   *[other] { $count } magkaparehong file
}
import-stack-title-burst = { $count ->
    [one] Burst · { $count } larawan sa { $seconds } s
   *[other] Burst · { $count } larawan sa { $seconds } s
}
import-stack-title-same-time = { $count ->
    [one] { $count } magkatulad na larawan na may parehong oras
   *[other] { $count } magkatulad na larawan na may parehong oras
}
import-stack-title-similar = { $count ->
    [one] { $count } magkatulad na larawan
   *[other] { $count } magkatulad na larawan
}
# How many photos of a stack are imported.
import-stack-imported = { $imported } ng { $count }
import-stack-library = { $count } magkatulad sa aklatan
import-stack-open-hint = I-click upang ipakita ang lahat ng mga ito
import-stack-close-hint = I-click upang itago muli ang mga ito
import-stack-compare = Ihambing…
import-stack-compare-hint = Ihambing ang mga larawang ito nang magkabi-kabila (space bar)
import-stack-keep-all = Panatilihin lahat
import-stack-keep-all-hint = I-import ang lahat ng mga ito, pati na ang magkaparehong file, at huwag muling makitang magkasama ang mga ito
import-stack-collapse = I-collapse
import-stack-collapse-hint = Ipakita muli ang mga ito bilang isang stack (Esc)

# Comparing the photos of a group with the best one so far. The best photo is on
# the left, and the photo to decide about is on the right.
import-group-best = Pinakamabuti hanggang ngayon
import-group-number = Grupo { $number } ng { $total }
import-group-counts = { $kept } pinanatili · { $skipped } nilaktawan · { $undecided } hindi pa napagpasiyahan
import-group-previous-hint = Nakaraang grupo (up arrow key)
import-group-next-hint = Susunod na grupo (down arrow key)
import-group-skip = Laktawan
import-group-skip-text = Huwag i-import ang larawan sa kanan
import-group-skip-hint = Mananatili ang file kung nasaan ito
import-group-keep = Panatilihin
import-group-keep-text = I-import ang pareho, at huwag muling makitang magkasama ang mga ito
import-group-keep-hint = Ina-import din ang mga larawang walang pasya, ngunit nakikita muli ng Aklatan ang mga ito
import-group-better = Mas mabuti
import-group-better-text = Ihambing ang iba sa larawan sa kanan
import-group-better-hint = Nagiging pinakamabuting larawan ito hanggang ngayon. Magpapasya ka tungkol sa nauna mamaya
import-group-undecided = Hindi pa napagpasiyahan
import-group-skip-rest = Laktawan ang natitira
import-group-skip-rest-hint = I-import lamang ang pinakamabuting larawan ng grupong ito, at ang mga pinanatili mo
import-group-keep-rest = Panatilihin ang natitira
import-group-keep-rest-hint = Panatilihin ang lahat ng larawan ng grupong ito na hindi mo pa napagpasiyahan
import-group-undo = I-undo
import-group-undo-hint = Bawiin ang huling pasya (Ctrl+Z, o Cmd+Z sa Mac)
# A button with the key that does the same, like "Skip (X)".
import-group-with-key = { $action } ({ $key })
# The title of a photo that is clearly sharper than others of its group.
import-group-sharpest = { $title } · Mas matalas
import-sharpest-hint = Malinaw na mas matalas kaysa sa iba pang larawan ng grupong ito. Suriin ang mga mukha sa iyong sarili, dahil binibilang din ang matalas na background
import-group-identical-hint = Isa lamang sa mga file na ito ang ina-import maliban kung pananatilihin mo ang iba pa
import-groups-all-decided = Napagpasiyahan mo na ang lahat ng grupo
# Develop shell: the tool tabs beside the photo. Widget and scroll identities
# use the stable DevelopTab key, never these labels.
develop-tab-looks = Mga Look
develop-tab-light = Liwanag
develop-tab-color = Kulay
develop-tab-detail = Detalye
develop-tab-mask = Mask
develop-tab-lens = Lente
develop-tab-crop = Crop
develop-tab-history = Kasaysayan
develop-tab-looks-help = Profile ng camera, mga look, at mga preset
develop-tab-light-help = Exposure, contrast, at mga curve
develop-tab-color-help = White balance, saturation, itim at puti, mga solong kulay, at color grading
develop-tab-detail-help = Pagpapatalas, pagbabawas ng ingay, makinis na balat, vignette, at grain
develop-tab-mask-help = Opacity, blend mode, at lugar ng napiling layer
develop-tab-lens-help = Itama ang distortion, mga color fringe, at madilim na sulok
develop-tab-crop-help = I-crop, ituwid, itama ang perspective, i-rotate, o i-flip ang larawan
develop-tab-history-photo-help = Mga snapshot, hakbang ng pag-edit, at info ng larawan

# Develop photo info, in the History tab. The values are raw data: filenames, camera and lens
# metadata, coordinates, and dimensions stay verbatim.
develop-info-title = Info
develop-info-file = File
develop-info-format = Pormat
develop-info-size = Laki
develop-info-cropped = Na-crop
develop-info-hdr = HDR
# { $stops } is the raw number of stops, formatted by the app.
develop-info-hdr-value = Mga highlight hanggang { $stops } stop sa itaas ng puti
develop-info-taken = Kinunan
develop-info-camera = Kamera
develop-info-lens = Lente
develop-info-focal-length = Haba ng focal
develop-info-aperture = Aperture
develop-info-iso = ISO
develop-info-shutter = Shutter
develop-info-location = Lokasyon
develop-info-focus-area = Lugar ng focus
develop-info-focus-distance = Distansya ng focus

# Develop history panel chrome.
develop-history-snapshot-name-hint = Pangalan ng snapshot
develop-history-new-snapshot = Bagong snapshot
develop-history-rename-snapshot = Palitan ang pangalan ng snapshot
develop-history-snapshots-section = Mga Snapshot
develop-history-steps-section = Mga Hakbang

# Develop history step descriptors. Services deliver presentation-neutral
# descriptors, and these complete messages format them. Snapshot names, author
# names, look names, and layer names are raw values and stay verbatim in their
# arguments. Summaries take each part as a complete message in a named
# argument, so translations can reorder them.
develop-history-unedited = Hindi na-edit
develop-history-first-edits = Mga unang edit
develop-history-back = Bumalik sa isang naunang hakbang
develop-history-one-part = { $part }
develop-history-two-parts = { $first }, { $second }
develop-history-count = { $count ->
    [one] { $count } pagbabago
   *[other] { $count } pagbabago
}
develop-history-author = { $author }: { $step }
develop-history-part-camera-profile = Profile ng camera
develop-history-part-ai-noise-removal = Pag-aalis ng ingay ng AI
develop-history-part-repair = Pag-aayos
develop-history-part-lens-correction = Pagwawasto ng lens
develop-history-part-crop = Crop
# { $kind } is a stable select key of the adjustment group, not display text.
# Shared with the adjustments panels through the same stable mapping.
develop-adjustment-name = { $kind ->
    [noise-reduction] Pagbabawas ng ingay
    [skin] Balat
    [white-balance] White balance
    [light] Liwanag
    [curves] Mga Curve
    [mixer] Color mixer
    [black-white] Itim at puti
    [color] Kulay
    [grading] Color grading
    [sharpening] Pagpapatalas
    [vignette] Vignette
   *[grain] Grain
}
# { $slider } is a stable select key of the light slider, not display text.
develop-light-slider-name = { $slider ->
    [exposure] Exposure
    [brightness] Liwanag
    [contrast] Contrast
    [highlights] Mga Highlight
    [shadows] Mga Anino
    [whites] Mga Puti
   *[blacks] Mga Itim
}
# { $name } is the raw look name.
develop-history-part-look = Look na “{ $name }”
develop-history-part-no-look = Walang look
# { $name } is the raw layer name.
develop-history-part-layer-added-one = Idagdag ang “{ $name }”
develop-history-part-layer-added-count = { $count ->
    [one] Magdagdag ng { $count } layer
   *[other] Magdagdag ng { $count } layer
}
develop-history-part-layer-removed-one = Tanggalin ang “{ $name }”
develop-history-part-layer-removed-count = { $count ->
    [one] Magtanggal ng { $count } layer
   *[other] Magtanggal ng { $count } layer
}
develop-history-part-layers-changed = Mga Layer
develop-history-part-layer-one = Layer na “{ $name }”
develop-history-part-layer-order = Pagkakasunod-sunod ng mga layer

# Develop editor shell: dock titles, the variant selector, and statuses.
# Variant numbers, missing add-on names, and diagnostics are raw values and
# stay verbatim in their arguments. Mixer colors use stable select keys.
develop-dock-layers = Mga Layer
develop-variant-original = Orihinal
develop-variant-copy = Kopya { $number }
develop-variant-new-copy = Bagong virtual na kopya
develop-variant-new-copy-hint = I-edit ang parehong larawan sa ibang paraan. Hindi kinokopya ang file
develop-status-variant-created = Nilikha ang virtual na kopya { $number }
develop-error-variant-create = Nabigong gumawa ng virtual na kopya: { $technical-details }
# { $kind } is a stable select key, not display text; { $number } is the raw
# variant number, supplied for both branches. The status keeps only these
# stable values, so it rerenders after a language change.
develop-status-variant-shown = { $kind ->
    [original] Ipinapakita: Orihinal
   *[copy] Ipinapakita: Kopya { $number }
}
develop-error-variant-open = Nabigong buksan ang kopya: { $technical-details }
develop-error-histogram = Nabigong kalkulahin ang histogram: { $technical-details }
develop-no-photo-open = Walang nakabukas na larawan
develop-background-title = Likuran
develop-background-hint = Binabago ang buong larawan. Magdagdag ng layer upang baguhin ang isang bahagi nito.
develop-dust-repair-count = { $count ->
    [one] { $count } pag-aayos
   *[other] { $count } pag-aayos
}
develop-error-preview-update = Nabigong i-update ang preview: { $technical-details }
develop-error-preview-before-update = Nabigong i-update ang before preview: { $technical-details }
develop-error-mask-edit = Nabigong i-edit ang mask: { $technical-details }
develop-status-no-mixer-color = Walang kulay na babaguhin. Mag-click sa isang bagay na hindi gaanong gray
develop-error-mixer-color-pick = Nabigong pumili ng kulay sa mixer: { $technical-details }
# { $color } is a stable select key of the mixer color, not display text, so
# the whole status is localized.
develop-status-mixer-color-chosen = { $color ->
    [red] Napili ang pula sa color mixer
    [orange] Napili ang orange sa color mixer
    [yellow] Napili ang dilaw sa color mixer
    [green] Napili ang berde sa color mixer
    [aqua] Napili ang aqua sa color mixer
    [blue] Napili ang asul sa color mixer
    [purple] Napili ang lila sa color mixer
   *[magenta] Napili ang magenta sa color mixer
}
# { $names } are the raw missing add-on names, joined only at render.
develop-missing-add-ons-warning = Magmumukhang iba ang larawang ito kung saan ito na-edit. Wala sa kompyuter na ito: { $names }

# Adjustments panel. Section titles reuse develop-adjustment-name and the seven
# light sliders reuse develop-light-slider-name. Kelvin values, pixel and degree
# units, and the numeric curve readout are raw values and stay verbatim.
develop-wb-pick-gray = Pumili ng gray
develop-wb-pick-gray-hint = Mag-click sa isang bagay sa larawan na dapat gray
develop-wb-kelvin = Kelvin
develop-wb-presets = Mga Preset:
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
develop-wb-temperature = Temperatura
develop-wb-tint = Tint
# { $channel } is a stable select key of a curve channel. RGB is a technical
# token and stays unchanged in every catalog.
develop-channel-name = { $channel ->
    [rgb] RGB
    [red] Pula
    [green] Berde
   *[blue] Asul
}
# { $name } is a complete channel-name message.
develop-channel-edited = { $name } •
develop-curve-remove-point = Alisin ang punto
develop-curve-remove-point-hint = I-click ang curve upang magdagdag o pumili ng punto
develop-mixer-not-used-bw = Hindi ginagamit sa itim at puti
develop-sharpening-amount = Dami
develop-sharpening-radius = Radius
develop-sharpening-threshold = Hangganan
develop-sharpening-hint = Radius: laki ng mga detalye. Threshold: hindi kasama ang ingay at makinis na lugar.
develop-noise-luminance = Luminance
develop-noise-keep-detail = Panatilihin ang detalye
develop-noise-color = Kulay
develop-skin-smoothness = Kinis
develop-skin-even-color = Pantay na kulay
develop-skin-keep-pores = Panatilihin ang mga butas
develop-skin-size = Laki
develop-skin-hint = Para sa isang layer na pumipili ng balat. Pantay na kulay: pinapahina ang mga pulang lugar. Laki: ng pinakamalaking hindi pantay sa larawan, humigit-kumulang ang lapad ng isang tagihawat.
develop-vignette-amount = Dami
develop-vignette-midpoint = Gitnang punto
develop-vignette-roundness = Pagkabito
develop-vignette-feather = Feather
develop-vignette-hint = Midpoint: distansya mula sa gitna. Pagkabito: ang kaliwa ay parihaba, ang kanan ay bilog. Feather: kung gaano kalambot ang gilid.
develop-grain-amount = Dami
develop-grain-size = Laki
develop-grain-roughness = Pagkamagaspang
develop-grain-hint = Mag-zoom sa 100% upang husgahan ito. Mas kaunti ang nakikita nito sa maliliit na larawan.
develop-color-vibrance = Vibrance
develop-color-saturation = Saturation
develop-slider-reset-hint = Mag-double-click upang i-reset

# Color tools: the color mixer, color grading, and black and white.
# { $color } is a stable select key of a mixer color, not display text.
develop-mixer-color-name = { $color ->
    [red] Pula
    [orange] Orange
    [yellow] Dilaw
    [green] Berde
    [aqua] Aqua
    [blue] Asul
    [purple] Lila
   *[magenta] Magenta
}
develop-pick-from-photo = Pumili mula sa larawan
develop-mixer-pick-hint = Mag-click sa isang kulay sa larawan upang piliin ito dito
develop-mixer-hue = Tono
# { $before } and { $after } are stable select keys of the neighboring mixer
# colors. English lowercases the color names here, unlike the standalone labels.
develop-mixer-hue-hint = Kaliwa: mas { $before ->
    [red] pula
    [orange] orange
    [yellow] dilaw
    [green] berde
    [aqua] aqua
    [blue] asul
    [purple] lila
   *[magenta] magenta
}. Kanan: mas { $after ->
    [red] pula
    [orange] orange
    [yellow] dilaw
    [green] berde
    [aqua] aqua
    [blue] asul
    [purple] lila
   *[magenta] magenta
}.
develop-mixer-saturation = Saturation
develop-mixer-luminance = Luminance
# { $tone } is a stable select key of a grading tone, not display text.
develop-tone-name = { $tone ->
    [shadows] Mga Anino
    [midtones] Mga Midtone
   *[highlights] Mga Highlight
}
develop-grading-wheel-hint = I-drag sa wheel upang magdagdag ng kulay. Ang double-click ay nag-aalis nito
develop-grading-hue = Tono
develop-grading-saturation = Saturation
develop-grading-luminance = Luminance
develop-grading-blending = Paghahalo
develop-grading-balance = Balanse
develop-grading-hint = Blending: kung gaano kalayo nag-o-overlap ang mga tone. Balance: mas binibilang ng kaliwa ang mga tone bilang anino, ng kanan bilang highlight.
develop-bw-remove-color = Alisin ang kulay
develop-bw-remove-color-hint = Gumagana pa rin ang color grading, halimbawa para sa sepia
develop-bw-filter = Filter
# { $filter } is a stable select key of a black-and-white filter, not display
# text. { $name } is the raw filter name, shown verbatim by the `other` branch
# so an unknown value is never mislabeled as a known filter.
develop-bw-filter-name = { $filter ->
    [none] Wala
    [yellow] Dilaw
    [orange] Orange
    [red] Pula
    [green] Berde
    [blue] Asul
   *[other] { $name }
}
develop-bw-filter-custom = Pasadya
develop-bw-filter-hint = Tulad ng isang may kulay na filter sa harap ng lens

# Hue-range wheel for masks. The degree unit and the color readout are raw.
develop-hue-pick-hint = Mag-click sa isang kulay sa larawan upang ilipat ang saklaw doon
develop-hue-wheel-hint = I-drag ang saklaw sa ibang mga kulay, ang mga gilid nito upang palawakin ito, at ang mga curve nito upang piliin kung gaano kasaturated ang mga kulay.{ "\u000A" }Nasa gitna ang gray. Mag-click sa labas upang ilipat ang saklaw doon
develop-hue-hue = Tono
develop-hue-width = Lapad
develop-hue-least-saturated = Pinakakaunting saturation
develop-hue-most-saturated = Pinakasaturated
develop-hue-smoothness = Kinis
develop-error-hue-pick = Nabigong pumili ng kulay: { $technical-details }
develop-status-hue-gray = Gray ito. Mag-click sa isang bagay na may kulay

# Grey picker for the white balance. The RGB percent readout is a raw technical
# value and stays verbatim.
develop-error-grey-pick = Nabigong pumili ng white balance: { $technical-details }
develop-status-grey-too-dark = Masyadong madilim upang makakita ng kulay doon. Mag-click sa isang mas maliwanag na gray
develop-status-grey-too-bright = Masyadong maliwanag doon, kaya nawawala ang kulay nito. Mag-click sa isang mas madilim na gray
develop-status-grey-out-of-range = Masyadong malakas ang kulay na ito upang maging gray. Nasa limitasyon na ang white balance
develop-status-grey-set = Naitakda ang white balance
develop-grey-hint-too-dark = Masyadong madilim
develop-grey-hint-too-bright = Masyadong maliwanag
develop-grey-hint-gray = Gray na
develop-grey-hint-colorful = Masyadong makulay
develop-grey-hint-click = Mag-click upang gawing gray

# Histogram. The style choices reuse histogram-brightness and the raw RGB token.
develop-histogram-hint = Mag-click upang magpalit sa pagitan ng mga kulay at liwanag
# { $stops } is the raw number of stops above white.
develop-histogram-hint-hdr = Mag-click upang magpalit sa pagitan ng mga kulay at liwanag{ "\u000A" }Sa kanan ng maliwanag na linya: mga highlight na mas maliwanag kaysa sa puti, hanggang { $stops ->
    [one] { $stops } stop
   *[other] { $stops } stop
}
# { $kind } is a stable select key (shadows/highlights); { $percent } is the raw
# formatted percentage or dash.
develop-histogram-clipping = { $kind ->
    [shadows] Mga Anino
   *[highlights] Mga Highlight
} { $percent }
develop-histogram-clipping-shadows-hint = Mga Anino: bahagi ng larawan na may nawawalang detalye sa hindi bababa sa isang color channel
develop-histogram-clipping-highlights-hint = Mga Highlight: bahagi ng larawan na may nawawalang detalye sa hindi bababa sa isang color channel
develop-histogram-clipping-highlights-hdr-hint = Mga Highlight: bahagi ng larawan na mas maliwanag kaysa sa kayang ipakita ng screen na ito

# AI noise removal. The raw fallback problem text goes only through
# technical-details in the localized wrapper.
develop-denoise-toggle = Pag-aalis ng ingay ng AI
develop-denoise-toggle-hint = Para sa mga larawang kinunan na may kaunting liwanag. Inaalis ng isang neural network sa kompyuter na ito ang ingay at pinapanatili ang mga detalye. Hindi ipinapadala ang larawan saanman
develop-denoise-amount = Dami
# { $percent } is the raw formatted progress percentage.
develop-denoise-progress = Inaalis ang ingay… { $percent }%
develop-error-denoise = Nabigong alisin ang ingay: { $technical-details }
develop-status-denoise-fallback = Inalis ang ingay nang walang graphics card, na mas mabagal ({ $technical-details })

# Dodge and burn choices. The stored layer names are raw persisted values and
# are never localized; only the choice labels are.
develop-dodge-burn-title = Dodge at burn
# { $change } is a stable select key (dodge/burn), not display text.
develop-dodge-burn-change = { $change ->
    [dodge] Dodge
   *[burn] Burn
}
develop-dodge-burn-dodge-hint = Gawing mas maliwanag ang mga bahagi ng larawan
develop-dodge-burn-burn-hint = Gawing mas madilim ang mga bahagi ng larawan
develop-dodge-burn-change-label = Pagbabago
# { $tones } is a stable select key of the reacting brightness range.
develop-dodge-burn-tones = { $tones ->
    [all] Lahat ng tone
    [shadows] Mga Anino
    [midtones] Mga Midtone
   *[highlights] Mga Highlight
}
develop-dodge-burn-tones-hint = Aling mga bahagi ang tumutugon, ayon sa kanilang liwanag sa hindi na-edit na larawan
develop-dodge-burn-hint = Magpinta muli sa isang lugar upang palakasin ito. Inaalis ng Alt ang ilan dito.

# Color chart camera profiles. The editable default profile name and the made
# profile's name are raw persisted values and stay verbatim. Unknown chart
# diagnostics appear only as technical details.
develop-chart-new-profile = Bagong profile mula sa color chart…
develop-chart-new-profile-hint = Gumawa ng profile para sa iyong camera mula sa isang larawan ng color chart na may 24 patch, tulad ng Calibrite ColorChecker Passport Photo 2
develop-chart-not-found = Walang nahanap na color chart. Ilipat ang mga sulok sa mga patch nito
develop-error-chart-search = Nabigong hanapin ang color chart: { $technical-details }
develop-chart-title = Profile mula sa color chart
develop-chart-searching = Hinahanap ang chart…
# { $before } and { $after } are the raw formatted average color differences.
develop-chart-difference = Average na pagkakaiba ng kulay sa larawang ito: { $before } nang wala at { $after } nang may profile
develop-chart-difference-hint = Sinukat sa 24 patch na may naitama na white balance (CIEDE2000). Ang humigit-kumulang 1 ay halos hindi nakikita
# { $best } is the raw formatted achievable difference.
develop-chart-cast-warning = ⚠ Hindi akma ang white balance ng camera sa liwanag na ito. Kung itatakda mo ito sa camera at kukuha muli ng mga larawan, maaaring { $best } ang pagkakaiba
# { $kind } is a stable select key of the chart problem, not display text. The
# four domain branches keep the exact warning messages; `other` is for
# unstructured errors and shows the raw diagnostic as technical details.
develop-chart-problem = { $kind ->
    [not-found] ⚠ Wala ang chart sa lugar na ito. Ilipat ang mga sulok sa mga sa 24 color patch
    [too-bright] ⚠ Masyadong maliwanag ang puting patch upang masukat. Kunin ang larawan na may mas kaunting exposure
    [too-dark] ⚠ Masyadong madilim ang chart. Kunin ang larawan na may mas maraming exposure
    [unusable] ⚠ Walang profile na akma sa mga kulay na ito. Kunin ang larawan sa pantay na liwanag na walang mga refleksyon
   *[other] ⚠ { $technical-details }
}
develop-chart-move-corners = Ilipat ang mga sulok sa mga sa 24 color patch
develop-chart-name = Pangalan
develop-chart-set-wb = Itakda ang white balance
develop-chart-set-wb-hint = Ginagawang gray ang mga gray patch sa larawang ito
develop-chart-set-exposure = Itakda ang exposure
develop-chart-set-exposure-hint = Binibigyan ang mga gray patch ng liwanag na kanilang inilalabas, 18% para sa gitnang gray
develop-chart-make-profile = Gumawa ng profile
develop-chart-find-again = Hanapin muli
# { $name } is the raw made-profile name.
develop-chart-profile-made = Ginawa ang profile na “{ $name }”. Maaari mo itong kopyahin sa iba pang larawan sa liwanag na ito
# { $kind } is a stable select key of the chart problem, not display text. The
# four domain branches keep "Failed to make the profile: <problem>" exactly;
# `other` shows the raw diagnostic as technical details. This is the status-bar
# operation error, distinct from the canvas warning develop-chart-problem.
develop-error-chart-profile = { $kind ->
    [not-found] Nabigong gawin ang profile: Wala ang chart sa lugar na ito. Ilipat ang mga sulok sa mga sa 24 color patch
    [too-bright] Nabigong gawin ang profile: Masyadong maliwanag ang puting patch upang masukat. Kunin ang larawan na may mas kaunting exposure
    [too-dark] Nabigong gawin ang profile: Masyadong madilim ang chart. Kunin ang larawan na may mas maraming exposure
    [unusable] Nabigong gawin ang profile: Walang profile na akma sa mga kulay na ito. Kunin ang larawan sa pantay na liwanag na walang mga refleksyon
   *[other] Nabigong gawin ang profile: { $technical-details }
}
# Raw fallback when a non-chart ServiceError has no shared structured mapping.
develop-error-chart-profile-fallback = Nabigong gawin ang profile: { $technical-details }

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
    [embedded] Mula sa larawan
   *[file] { $name }
}
develop-profile-hint = { $profile ->
    [standard] Ang mga kulay at contrast na akma sa camera
    [neutral] Mas kaunting contrast, na may mas maraming detalye sa madilim at maliwanag na lugar
    [flat] Kaunting contrast, bilang simula para sa iyong sariling mga edit
    [linear] Ang liwanag kung paano ito sinukat, na mukhang madilim
    [embedded] Ang profile na inimbak ng camera o ibang aplikasyon
   *[file] Isang na-import na profile
}
# { $camera-kind } is "known" with the raw camera name in { $camera }, or "any".
develop-profile-imported-hint = { $camera-kind ->
    [known] Isang na-import na profile para sa { $camera }
   *[any] Isang na-import na profile para sa anumang camera
}

# Copy, paste, reset, and profile choice in the Develop toolbar and the Library
# edits menu. RAW is a technical token.
develop-copy-edits = Kopyahin ang mga edit
develop-copy-edits-hint = Kopyahin ang mga adjustment, ang look, at ang profile ng camera ng larawang ito. Hindi ang mga layer, crop, pagwawasto ng lens, at pag-aayos nito
develop-paste-edits = I-paste ang mga edit
develop-paste-edits-hint = Gamitin ang mga nakopyang adjustment para sa larawang ito
develop-paste-edits-disabled-hint = Kopyahin muna ang mga edit ng ibang larawan
develop-paste-edits-hint-selection = Gamitin ang mga nakopyang edit para sa lahat ng napiling larawan
develop-paste-edits-disabled-hint-selection = Kopyahin muna ang mga edit ng isang larawan
develop-paste-repairs = I-paste ang mga pag-aayos
develop-use-preset-menu = Gumamit ng preset
develop-reset-edits = I-reset ang mga edit…
develop-camera-profile-menu = Profile ng camera
develop-camera-profile-disabled-hint = Ang mga larawang RAW lamang ang may profile ng camera
# { $count } is the numeric number of copied settings.
develop-status-copied-settings = Kinopya ang { $count ->
    [one] { $count } setting
   *[other] { $count } setting
}
develop-status-nothing-to-copy = Walang adjustment ang larawang ito na dapat kopyahin
develop-error-copy-edits = Nabigong kopyahin ang mga adjustment: { $technical-details }
develop-status-nothing-to-paste = Walang dapat i-paste. Kopyahin muna ang mga edit ng isang larawan
develop-error-change-edits = Nabigong baguhin ang mga edit: { $technical-details }
# { $count } is the numeric number of photos being checked.
develop-status-checking-profile = Sinusuri ang profile ng camera para sa { $count ->
    [one] { $count } larawan
   *[other] { $count } larawan
}…
develop-error-check-profile = Nabigong suriin ang profile ng camera: { $technical-details }

# The result of a change of edits, mapped from the owned PendingOperation
# descriptor in edit_presets.rs. { $changed }, { $unfit }, and { $failed } are
# numeric arguments with their own plurals; { $unfit-kind } and { $failed-kind }
# are stable select keys ("zero"/"nonzero") that include or omit the complete
# clauses. { $settings } is the numeric number of pasted settings; { $name } is
# the raw camera-profile or preset name.
develop-status-pasted = Na-paste ang { $settings ->
    [one] { $settings } setting
   *[other] { $settings } setting
} sa { $changed ->
    [one] { $changed } larawan
   *[other] { $changed } larawan
}{ $unfit-kind ->
    [zero] { "" }
   *[nonzero] { ". " }Hindi magamit ng { $unfit ->
        [one] { $unfit } larawan
       *[other] { $unfit } larawan
    } ang profile ng camera
}{ $failed-kind ->
    [zero] { "" }
   *[nonzero] { ". " }Nabigo ang { $failed ->
        [one] { $failed } larawan
       *[other] { $failed } larawan
    }
}
develop-status-profile-used = Ginamit ang profile ng camera na “{ $name }” para sa { $changed ->
    [one] { $changed } larawan
   *[other] { $changed } larawan
}{ $unfit-kind ->
    [zero] { "" }
   *[nonzero] { ". " }Hindi magamit ng { $unfit ->
        [one] { $unfit } larawan
       *[other] { $unfit } larawan
    } ang profile ng camera
}{ $failed-kind ->
    [zero] { "" }
   *[nonzero] { ". " }Nabigo ang { $failed ->
        [one] { $failed } larawan
       *[other] { $failed } larawan
    }
}
develop-status-preset-used = Ginamit ang “{ $name }” para sa { $changed ->
    [one] { $changed } larawan
   *[other] { $changed } larawan
}{ $unfit-kind ->
    [zero] { "" }
   *[nonzero] { ". " }Hindi magamit ng { $unfit ->
        [one] { $unfit } larawan
       *[other] { $unfit } larawan
    } ang profile ng camera
}{ $failed-kind ->
    [zero] { "" }
   *[nonzero] { ". " }Nabigo ang { $failed ->
        [one] { $failed } larawan
       *[other] { $failed } larawan
    }
}
develop-status-reset = Na-reset ang { $changed ->
    [one] { $changed } larawan
   *[other] { $changed } larawan
}{ $unfit-kind ->
    [zero] { "" }
   *[nonzero] { ". " }Hindi magamit ng { $unfit ->
        [one] { $unfit } larawan
       *[other] { $unfit } larawan
    } ang profile ng camera
}{ $failed-kind ->
    [zero] { "" }
   *[nonzero] { ". " }Nabigo ang { $failed ->
        [one] { $failed } larawan
       *[other] { $failed } larawan
    }
}
# When nothing changed, the operation does not appear. { $unfit-kind } chooses
# between the two bases; the failed clause follows either.
develop-status-nothing-changed = { $unfit-kind ->
    [zero] Walang nagbago. Mukhang ganoon na ang mga larawan
   *[nonzero] Walang nagbago. Hindi magamit ng { $unfit ->
        [one] { $unfit } larawan
       *[other] { $unfit } larawan
    } ang profile ng camera
}{ $failed-kind ->
    [zero] { "" }
   *[nonzero] { ". " }Nabigo ang { $failed ->
        [one] { $failed } larawan
       *[other] { $failed } larawan
    }
}

# The reset confirmation, with complete title, text, and accept messages.
# { $count } is the numeric number of photos to reset.
develop-reset-question = I-reset ang mga edit ng { $count ->
    [one] { $count } larawan
   *[other] { $count } larawan
}?
develop-reset-text = Inaalis ang mga adjustment, layer, crop, at pag-aayos. Pinapanatili ng kasaysayan ng bawat larawan sa Develop ang mga naunang edit.
develop-reset-accept = I-reset ang mga edit

# The presets panel and its save and manage dialogs. DialogCancel is shared;
# the action labels are scoped to the Develop dialogs.
develop-presets-title = Mga Preset
develop-save-as-preset = I-save bilang preset…
develop-save-as-preset-hint = I-save ang mga adjustment at ang look para sa iba pang larawan
develop-save-as-preset-disabled-hint = Walang adjustment ang larawang ito na dapat i-save
develop-rename-or-delete = Palitan ang pangalan o tanggalin…
develop-no-presets = Walang naka-save na preset
develop-save-preset-title = I-save bilang preset
develop-preset-name-hint = Pangalan
develop-preset-replace-warning = Pinapalitan nito ang preset na may parehong pangalan
develop-action-save = I-save
develop-action-replace = Palitan
develop-action-rename = Palitan ang pangalan
develop-action-delete = Tanggalin
develop-action-close = Isara
develop-action-import = I-import…
develop-action-export = I-export…
develop-action-export-all = I-export lahat…
# { $name } is the raw preset name.
develop-status-preset-saved = Na-save ang preset na “{ $name }”
# { $name } is the raw new preset name.
develop-status-preset-renamed = Pinalitan ang pangalan ng preset sa “{ $name }”
develop-status-preset-name-taken = May preset na may pangalang ito
develop-error-preset-rename = Nabigong palitan ang pangalan ng preset: { $technical-details }
# { $name } is the raw deleted preset name.
develop-status-preset-deleted = Tinanggal ang preset na “{ $name }”
develop-error-import-presets-save = Nabigong i-save ang mga preset ng pag-import: { $technical-details }
develop-error-presets-save = Nabigong i-save ang mga preset: { $technical-details }
# A standalone count label beside a preset name in the manage list, formatted
# immediately for that widget, never embedded in a status sentence.
develop-setting-count = { $count ->
    [one] { $count } setting
   *[other] { $count } setting
}

# The shared manage list of preset_dialog.rs.
develop-manage-empty = Walang naka-save
develop-rename-disabled-hint = Maglagay ng pangalan na hindi pa ginagamit

# Layer templates: the toolbar menu, the dialogs, the reports, and the
# mask-doubt signs. Template names and paths are raw values; raw name lists are
# joined only as raw list values when the status is rendered.
develop-add-layer-template-menu = Magdagdag ng template ng layer
develop-templates-menu = Mga Template
develop-templates-menu-hint = Gamitin ang parehong mga layer sa ilang larawan
develop-no-templates = Wala pang mga template
develop-save-as-template = I-save bilang template…
develop-save-as-template-hint = I-save ang mga layer kasama ang kanilang mga mask upang magamit sa iba pang larawan
develop-save-as-template-disabled-hint = Walang mga layer ang larawang ito
develop-manage-templates = Pamahalaan ang mga template…
# { $count } is the numeric number of layers the template adds.
develop-template-add-hint = Magdagdag ng { $count ->
    [one] { $count } layer
   *[other] { $count } layer
}
# A standalone count label beside a template name in the manage list, formatted
# immediately for that widget, never embedded in a status sentence.
develop-layer-count = { $count ->
    [one] { $count } layer
   *[other] { $count } layer
}
# { $doubt } is a stable select key of the mask doubt; the click instruction is
# part of the complete hint message, after the line break.
develop-mask-doubt-hint = { $doubt ->
    [painted] Ang mask na ito ay ipininta para sa ibang larawan. Suriin kung akma ito
    [found-subject] Hinahanap muli ito sa larawang ito. Suriin kung ito ang tamang lugar
   *[missing-subject] Walang nahanap na angkop sa larawang ito, kaya nakatago ang layer. Piliin ang lugar nito, pagkatapos ipakita ang layer
}.{ "\u000A" }Mag-click upang alisin ang tanda na ito.
# { $added } and { $missing } are numeric; { $missing-kind } and { $check-kind }
# are stable select keys ("zero"/"nonzero") for the complete clauses.
develop-status-layers-added = Idinagdag ang { $added ->
    [one] { $added } layer
   *[other] { $added } layer
}{ $missing-kind ->
    [zero] { "" }
   *[nonzero] { ". " }Nakatago ang { $missing ->
        [one] { $missing } layer na walang tumutugmang lugar
       *[other] { $missing } layer na walang tumutugmang lugar
    }
}{ $check-kind ->
    [zero] { "" }
   *[nonzero] { ". " }Suriin ang mga mask na may marka na ⚠
}
develop-layer-templates-title = Mga template ng layer
# { $name } is the raw template name.
develop-status-template-saved = Na-save ang template na “{ $name }”
# { $name } is the raw new template name.
develop-status-template-renamed = Pinalitan ang pangalan ng template sa “{ $name }”
# { $name } is the raw deleted template name.
develop-status-template-deleted = Tinanggal ang template na “{ $name }”
develop-status-no-layers-to-save = Walang mga layer na dapat i-save
develop-error-template-save = Nabigong i-save ang template: { $technical-details }
develop-error-templates-save = Nabigong i-save ang mga template: { $technical-details }
develop-error-templates-import = Nabigong i-import ang mga template ng layer: { $technical-details }
# { $count } is the numeric number of imported templates; { $path } is the raw
# path; { $renamed-kind } and { $mask-check-kind } are stable select keys;
# { $names } are the raw final template names, joined only at render.
develop-status-templates-imported = Na-import ang { $count ->
    [one] { $count } template
   *[other] { $count } template
} mula sa { $path }{ $renamed-kind ->
    [zero] { "" }
   *[nonzero] { ". " }Pinalitan ang pangalan ng mga nagkasalungatan; huling mga pangalan: { $names }
}{ $mask-check-kind ->
    [zero] { "" }
   *[nonzero] { ". " }Suriin ang mga mask na may marka na ⚠ pagkatapos ilapat ang mga ito
}
develop-status-template-gone = Hindi na naka-save ang isang template
# { $count } is the numeric number of exported templates; { $path } is raw.
develop-status-templates-exported = Na-export ang { $count ->
    [one] { $count } template
   *[other] { $count } template
} sa { $path }
develop-error-templates-export = Nabigong i-export ang mga template ng layer: { $technical-details }
# { $name } is the raw template name.
develop-status-adding-template = Idinadagdag ang “{ $name }”…
# { $name } is the raw template name; { $count } is the numeric photo count.
develop-status-adding-template-to = Idinadagdag ang “{ $name }” sa { $count ->
    [one] { $count } larawan
   *[other] { $count } larawan
}…
develop-error-add-layers = Nabigong idagdag ang mga layer: { $technical-details }
# { $changed }, { $check }, and { $failed } are numeric; { $check-kind } and
# { $failed-kind } are stable select keys ("zero"/"nonzero").
develop-status-templates-added = Idinagdag ang mga layer sa { $changed ->
    [one] { $changed } larawan
   *[other] { $changed } larawan
}{ $check-kind ->
    [zero] { "" }
   *[nonzero] { ". " }Suriin ang mga mask ng { $check ->
        [one] { $check } larawan
       *[other] { $check } larawan
    } sa Develop, na may marka na ⚠
}{ $failed-kind ->
    [zero] { "" }
   *[nonzero] { ". " }Nabigo ang { $failed ->
        [one] { $failed } larawan
       *[other] { $failed } larawan
    }
}
# The app-supplied filter name of the native template file dialogs. The default
# filename payloads stay unchanged raw values.
develop-template-file-filter = Mga template ng layer
develop-save-template-title = I-save ang mga layer bilang template
develop-template-name-hint = Pangalan, tulad ng Portrait
# { $count } is the raw numeric number of selected layers.
develop-template-only-selected = Ang napili lamang ({ $count })
# { $count } is the raw numeric number of all layers.
develop-template-whole-stack = Ang buong stack ({ $count })
develop-template-masks-note = Ine-save din ang mga mask. Hinahanap muli ang mga paksa, tao, at langit sa bawat larawan.
develop-template-replace-warning = Pinapalitan nito ang template na may parehong pangalan

# The lens panel. Lens names, camera names, and diagnostics are raw values and
# stay verbatim. Unit suffixes (" mm", "f/…") and the numeric slider formats
# stay raw, like the other Develop units. The *-kind arguments are stable
# select keys, so each text is one complete message whose branches a
# translation can reword.
develop-lens-correct = Itama ang lens
develop-lens-correct-hint = Patayin upang ihambing. Pinapanatili ang mga setting.
develop-lens-profile-title = Profile
develop-lens-manual-title = Manwal
develop-lens-reset = I-reset
develop-lens-fringes-title = Mga Fringe sa maliwanag na gilid
develop-lens-zoom-hint = Mag-zoom sa 100% upang husgahan ito.
develop-lens-applies-hint = Inilalapat sa buong larawan, bago ang lahat ng layer.
# Slider labels shared by the manual group and the profile amounts.
develop-lens-distortion = Distorsyon
develop-lens-corners = Mga Sulok
develop-lens-red-cyan = Pula / Cyan
develop-lens-blue-yellow = Asul / Dilaw
develop-lens-purple = Lila
develop-lens-green = Berde
develop-lens-use-profile = Gumamit ng profile ng lens
develop-lens-use-profile-hint = Mula sa Lensfun, isang na-import na XML profile, o sa larawan mismo
develop-lens-choose = Pumili ng lens…
# The hover text of the Import… button (develop-action-import).
develop-lens-import-hint = Mag-import ng mga Lensfun XML o XML.GZ lens profile
develop-lens-source-database = Database
develop-lens-source-database-hint = Mula sa Lensfun, o mula sa isang profile na na-import mo
develop-lens-source-embedded = Mula sa larawan
# Also the weak text below an embedded profile; same words, one message.
develop-lens-source-embedded-hint = Inimbak sa larawan ng camera
# { $name } is the raw detected lens name.
develop-lens-found = Nahanap: { $name }
develop-lens-photo-contains-profile = Naglalaman ang larawan ng profile.
# { $stored-kind } is "known" with the raw stored lens name in { $lens }, or
# "unknown" without one.
develop-lens-not-found = { $stored-kind ->
    [known] Tiyak na hindi nahanap: { $lens }
   *[unknown] Walang pangalan ng lens ang larawan.
}
develop-lens-finished-photo-hint = Itinatama na ng maraming camera ang mga tapos na larawan. Suriin muna ang mga tuwid na linya.
develop-lens-search-hint = Maghanap, halimbawa: 24-70 2.8
# { $source } is a stable select key ("imported"/"lensfun"); { $name } is the
# raw lens name, shown verbatim by both branches.
develop-lens-choice-name = { $source ->
    [imported] { $name } (na-import)
   *[lensfun] { $name }
}
# { $found-kind } is a stable select key ("none"/"some"/"capped"); { $count }
# and { $shown } are numeric.
develop-lens-search-count = { $found-kind ->
    [none] Walang nahanap na lens
    [some] { $count } nahanap
   *[capped] { $shown } sa { $count } ang ipinapakita
}
develop-lens-focal-length-hint = Haba ng focal
develop-lens-aperture-hint = Aperture. Kailangan upang itama ang madilim na sulok
# { $profile-kind } is a stable select key ("embedded"/"database").
develop-lens-amount-missing-hint = { $profile-kind ->
    [embedded] Wala ito sa larawan, o wala sa kilalang anyo
   *[database] Hindi sinukat para sa lens na ito
}
develop-lens-remove-fringes = Alisin ang mga color fringe
develop-error-lens-correction = Hindi magamit ang pagwawasto ng lens na ito: { $technical-details }
develop-status-lens-profile-unusable = Hindi magamit ang profile ng lens na ito para sa larawang ito
develop-error-lens-profiles-import = Nabigong i-import ang mga profile ng lens: { $technical-details }
# The app-supplied filter name of the native lens-profile file dialog.
develop-lens-file-filter = Mga Lensfun XML profile
develop-status-lens-profile-already-imported = Na-import na ang file ng profile ng lens na ito
# The structured import report. { $added } and { $more } are numeric;
# { $renamed-shape } is a stable select key ("none"/"one"/"two"/"three"/
# "more") that selects how many raw old/new name pairs the message shows, so
# no renamed list is flattened into an English string. The string literals
# keep the exact spaces and punctuation of the previous status.
develop-status-lens-profiles-imported = Na-import ang { $added ->
    [one] { $added } entry ng profile ng lens
   *[other] { $added } entry ng profile ng lens
}{ $renamed-shape ->
    [none] { "" }
    [one] { "; pinalitan ng pangalan " }“{ $old-1 }” → “{ $new-1 }”
    [two] { "; pinalitan ng pangalan " }“{ $old-1 }” → “{ $new-1 }”, “{ $old-2 }” → “{ $new-2 }”
    [three] { "; pinalitan ng pangalan " }“{ $old-1 }” → “{ $new-1 }”, “{ $old-2 }” → “{ $new-2 }”, “{ $old-3 }” → “{ $new-3 }”
   *[more] { "; pinalitan ng pangalan " }“{ $old-1 }” → “{ $new-1 }”, “{ $old-2 }” → “{ $new-2 }”, “{ $old-3 }” → “{ $new-3 }”, at { $more } pa
}

# The look panel. Look and profile names, camera names, and diagnostics are
# raw values and stay verbatim. Camera-profile presentation reuses the shared
# develop-profile-* messages through develop::profile_text.
develop-look-profile-label = Profile ng camera
develop-look-profile-label-hint = Kung paano nagiging mga kulay ang liwanag na sinukat ng camera
# The raw file diagnostic is identified as technical details.
develop-look-profile-not-used = ⚠ Hindi ginagamit ang profile: { $technical-details }
# { $camera } is the raw camera name.
develop-look-default-for-camera = Gamitin para sa mga bagong larawan mula sa { $camera }
# { $group } is a stable select key ("color"/"film"/"cinema"/"black-white"/
# "imported") of the look group, never the translated label.
develop-look-group = { $group ->
    [color] Kulay
    [film] Film
    [cinema] Cinema
    [black-white] B&W
   *[imported] Na-import
}
develop-look-empty-hint = Mag-import ng mga color table (.cube) upang magamit ang mga ito dito.
# The hover text of the Import… button (develop-action-import).
develop-look-import-button-hint = Mga color table (.cube) at profile ng camera (.dcp)
# { $name } is the raw look name; the raw file diagnostic is identified as
# technical details.
develop-look-not-used = ⚠ Hindi ginagamit ang “{ $name }”: { $technical-details }
develop-look-amount = Dami
# The display name of the tile that stands for the photo without a look. The
# functional name of that synthetic look stays unchanged.
develop-look-none = Wala
# { $look-kind } is "none" or "some" with the raw look name in { $name }.
develop-look-section-title = { $look-kind ->
    [none] Mga Look
   *[some] Mga Look: { $name }
}
develop-look-remove-from-list = Alisin sa listahan
# { $name } is the raw shown name of the imported file. This text came from a
# Rust line-continuation literal; the whitespace is byte-identical.
develop-look-remove-hint = Alisin ang “{ $name }” sa listahan. Mananatili ang mga larawang gumagamit nito, at maaari mo itong i-import muli
develop-error-look-previews = Nabigong ipakita ang mga look: { $technical-details }
develop-error-look-list-store = Nabigong i-imbak ang listahan ng mga look: { $technical-details }
develop-error-look-import = Nabigong i-import ang look: { $technical-details }
# The structured import status. { $kind } is a stable select key
# ("look"/"profile-camera"/"profile"); { $name } and { $camera } are raw
# values shown verbatim by the branches that use them.
develop-status-look-imported = { $kind ->
    [look] Na-import ang look na “{ $name }”
    [profile-camera] Na-import ang profile na “{ $name }” para sa { $camera }
   *[profile] Na-import ang profile na “{ $name }”
}
# The app-supplied filter name of the native look file dialog.
develop-look-file-filter = Mga Look at profile ng camera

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
develop-layers-add-question = Aling lugar ang dapat nitong baguhin?
develop-layers-whole-photo = Buong larawan
develop-layers-add-menu-hint = Magdagdag ng layer na may lahat ng adjustment, para sa buong larawan o isang bahagi nito
develop-layers-action-group = Grupo
develop-layers-action-duplicate = I-duplicate
develop-layers-action-ungroup = Alisin sa grupo
develop-layers-save-as-template = I-save bilang template…
# The toolbar button hints, combined with their shortcut by shortcut-hint.
develop-layers-group-hint = Igrupo ang mga napiling layer
develop-layers-duplicate-hint = I-duplicate ang mga napiling layer
develop-layers-delete-hint = Tanggalin ang mga napiling layer
develop-layers-select-first-hint = Pumili muna ng layer
develop-layers-nodes-toggle = Mga Node
develop-layers-nodes-toggle-hint = Ipakita ang mga layer at mask bilang magkakakonektang node, upang ilipat ang mga mask sa pagitan ng mga layer
# Also the hover text of the background node in the node view.
develop-layers-background-hint = I-adjust ang buong larawan
# Also the plain hover text of the eye button in the node view.
develop-layers-show-hide = Ipakita o itago
# { $collapsed-kind } is a stable select key ("collapsed"/"expanded").
develop-layers-group-visibility-hint = { $collapsed-kind ->
    [collapsed] Ipakita ang mga layer sa grupong ito
   *[expanded] Itago ang mga layer sa grupong ito
}
develop-layers-color-tag-hint = Baguhin ang kulay
develop-layers-move-down-hint = Ilipat pababa
develop-layers-move-up-hint = Ilipat pataas
# { $modifiers } is the raw formatted command modifier of the platform. The
# newline is byte-identical to the previous literal.
develop-layers-name-hint = Mag-double-click upang palitan ang pangalan, mag-right-click para sa higit pa.{ "\u000A" }{ $modifiers }+click at Shift+click pumipili ng ilang layer.
develop-layers-opacity = Opacity
develop-layers-blend-mode = Mode ng paghahalo
# { $count } is the numeric number of layers in the group.
develop-layers-group-count = Grupo na may { $count ->
    [one] { $count } layer
   *[other] { $count } layer
}
develop-layers-add-for = Magdagdag ng layer para sa

# The mask section, the mask shape settings, and the brush settings.
develop-layers-add-area-menu = + Lugar
develop-layers-add-area-hint = Magdagdag ng lugar sa mask ng layer na ito
develop-layers-show-mask = Ipakita ang mask
develop-layers-show-mask-hint = Kulayan ng pula ang naka-mask na lugar. Palaging ipinapakita ito ng mga layer na walang pagbabago
develop-layers-whole-photo-mask-note = Binabago ng layer ang buong larawan.
develop-layers-edit-mask-hint = I-edit ang mask na ito
develop-layers-remove-hint = Alisin
develop-layers-feather = Feather
develop-layers-edge-smoothness = Kinis ng gilid
develop-layers-edge-smoothness-hint = Huwag pansinin ang ingay at pinong texture sa mga saklaw ng liwanag at kulay
develop-layers-density = Densidad
develop-layers-invert = I-invert
develop-layers-linear-gradient-note = I-drag ang mga handle sa larawan. Nagsisimula ang buong epekto sa berde.
develop-layers-radial-gradient-note = I-drag ang mga handle sa larawan: inililipat ng berde, binabago ang laki ng pula, at iniikot ng asul.
develop-layers-brush-paint = Ipinta
develop-layers-brush-paint-hint = Magdagdag sa mask
develop-layers-brush-erase = Burahin
develop-layers-brush-erase-hint = Alisin sa mask (o pindutin ang Alt habang nagpapinta)
develop-layers-brush-clear = Linisin
develop-layers-darkest = Pinakamadilim
develop-layers-brightest = Pinakamaliwanag
# Also the smoothness slider of the color range in the area tools.
develop-layers-smoothness = Kinis
# Also the pick label of the color range in the area tools.
develop-layers-pick-from-photo = Pumili mula sa larawan
develop-layers-pick-luminance-hint = Mag-click sa larawan upang piliin ang liwanag doon
# This text came from a Rust line-continuation literal; the whitespace is
# byte-identical to the previous text.
develop-layers-subject-note = Napili ayon sa kulay. Kung may nawawala, gumuhit ng ibang kahon gamit ang Subject tool, o magpinta gamit ang brush.
# Also the weak note of the people mask in the people tool.
develop-layers-sky-note = Kung may nawawala o sobra, magdagdag ng brush.
develop-layers-brush-size = Laki
develop-layers-brush-hardness = Tigas
develop-layers-brush-strength = Lakas
develop-layers-pen-pressure = Presyon ng pen
develop-layers-brush-note = Mag-drag sa larawan upang magpinta. Binabago ng [ at ] ang laki.

# The area tools: the color range and the canvas note of the active tool.
develop-areas-remove-color-hint = Mag-click upang alisin
develop-areas-pick-color-hint = Mag-click sa isang kulay sa larawan. Ang Shift+click ay nagdadagdag ng ibang kulay
develop-areas-tolerance = Pagpaparaya
# { $note } is a stable select key of the canvas note.
develop-canvas-note = { $note ->
    [camera-jpeg] JPEG ng camera
    [before] Bago
    [guides] Gumuhit ng mga linya sa kahabaan ng mga gilid na dapat patayo o pahalang
    [repair] Mag-click sa isang spot o pulang mata, o magpinta sa ibabaw nito
    [brush-dodge] Magpinta upang gawing mas maliwanag. Binawi ng Alt
    [brush-burn] Magpinta upang gawing mas madilim. Binawi ng Alt
    [brush] Magpinta. Binubura ng Alt
    [linear] Mag-drag mula sa buong epekto hanggang sa kung saan ito nagtatapos
    [radial] Mag-drag mula sa gitna hanggang sa gilid
    [luminance] Mag-click sa liwanag upang piliin
    [range-color] Mag-click sa kulay upang piliin. Ang Shift+click ay nagdadagdag ng ibang kulay
    [hue] Mag-click sa isang kulay, o piliin ito sa color wheel
    [subject] Mag-drag ng kahon sa paligid ng buong paksa
    [mixer-color] Mag-click sa kulay na babaguhin
    [grey] Mag-click sa isang bagay na dapat gray
   *[color-chart] Ilipat ang mga sulok sa mga sa 24 color patch
}

# The people tool and the retouch menu. The part and retouch names that are
# stored as layer names stay raw through parts_name and Retouch::name; these
# selects are the display mapping with stable keys.
# { $part } is a stable select key of a person part.
develop-person-part-name = { $part ->
    [person] Buong tao
    [head] Ulo
    [hair] Buhok
    [clothes] Damit
    [face-skin] Balat ng mukha
    [body-skin] Balat ng katawan
    [eyes] Mga Mata
    [irises] Mga Iris
    [eyebrows] Mga Kilay
    [lips] Mga Labi
   *[teeth] Mga Ngipin
}
# { $part } is a stable select key of a person part.
develop-person-part-hint = { $part ->
    [person] Kasama ang damit at ang hawak nila
    [head] Buhok, mukha, sombrero, at salamin, walang leeg
    [hair] Pati na ang balbas, kung mahaba ang mga ito
    [clothes] Lahat ng suot nila
    [face-skin] Walang mga mata, kilay, at bibig, halimbawa upang pakinisin ito
    [body-skin] Leeg, braso, kamay, at binti
    [eyes] Lahat sa pagitan ng mga talukap ng parehong mata
    [irises] Ang may kulay na bahagi ng parehong mata, kasama ang mga pupil
    [eyebrows] Parehong kilay
    [lips] Walang loob ng bibig
   *[teeth] Ang loob ng bukas na bibig
}
# Also the "People" menu button of the layers panel.
develop-people-name = Mga Tao
develop-people-retouch-label = Retoke
develop-people-remove-blemishes = Alisin ang mga blemish
develop-people-remove-blemishes-hint = Ayusin ang mga tagihawat at maliliit na spot sa mga mukha. Pagkatapos maaari mong baguhin ang bawat pag-aayos
develop-people-remove-red-eyes = Alisin ang mga pulang mata
develop-people-remove-red-eyes-hint = Gawing madilim ang mga pupil na pula dahil sa flash
# { $retouch } is a stable select key. The English branches are
# byte-identical to Retouch::name, which stays the stored layer name.
develop-retouch-name = { $retouch ->
    [smooth-skin] Pakinisin ang balat
    [brighten-eyes] Paliwanagin ang mga mata
   *[whiten-teeth] Paputiin ang mga ngipin
}
# { $retouch } is a stable select key, shared with develop-retouch-name. The
# smooth-skin text came from a Rust line-continuation literal; the whitespace
# is byte-identical.
develop-retouch-hint = { $retouch ->
    [smooth-skin] Magdagdag ng layer na ginagawang mas pantay ang balat at pinapanatili ang mga butas nito. Baguhin ito sa tab na Detalye
    [brighten-eyes] Magdagdag ng layer na ginagawang mas maliwanag at malinaw ang lahat ng mata
   *[whiten-teeth] Magdagdag ng layer na ginagawang mas puti at hindi gaanong dilaw ang mga ngipin
}
develop-people-choose = Pumili ng mga tao…
develop-people-choose-hint = Hanapin muli ang mga tao sa larawang ito, upang piliin lamang ang ilan sa mga ito
develop-people-everyone = Lahat
develop-people-everyone-hint = Piliin ang mga bahaging ito ng lahat ng tao
develop-people-person-hint = Piliin lamang ang taong ito. Mag-click sa iba upang idagdag ang mga ito
# { $number } is the numeric 1-based index of the portrait.
develop-people-person-number = Tao { $number }

# The node view. The window title is display-only; the window keeps the
# stable identity salt "Nodes" in node_view.rs.
develop-nodes-title = Mga Node
develop-nodes-photo = Larawan
develop-nodes-look = Look
develop-nodes-result = Resulta
develop-nodes-mask = Mask
develop-nodes-drag-layer-hint = I-drag ito sa ibang layer upang baguhin ang pagkakasunod-sunod
develop-nodes-drag-mask-hint = I-drag ito sa ibang layer upang magamit doon. Kung may mask iyon, ipinagpapalit ang mga ito
# The node summary wrappers take each part as a complete message or raw value
# in a named argument, so translations reorder the parts instead of
# assembling fragments; a single part needs no wrapper.
develop-nodes-summary-two = { $first } · { $second }
develop-nodes-summary-three = { $first } · { $second } · { $third }
# { $count } is the numeric number of layers in the group.
develop-nodes-layer-count = { $count ->
    [one] { $count } layer
   *[other] { $count } layer
}
develop-nodes-mask-empty = Walang laman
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
    [add] Idagdag
    [subtract] Ibawas
   *[intersect] Intersect
}
# { $shape } is a stable select key of a mask shape or area tool; { $parts }
# is the display name of the people parts, formatted as a complete message
# and used only by the people branch. The English branches are byte-identical
# to shape_name, which stays the stored functional name.
develop-mask-shape-name = { $shape ->
    [linear-gradient] Linear gradient
    [radial-gradient] Radial gradient
    [brightness-range] Saklaw ng liwanag
    [color-range] Saklaw ng kulay
    [color-wheel] Color wheel
    [brush] Brush
    [subject] Paksa
    [people] { $parts }
    [sky] Langit
    [ai-subject] AI Subject
   *[ai-sky] AI Sky
}

# Statuses of the layers, areas, people, and nodes. Counts are numeric
# arguments with plurals or stable select keys; names are raw values.
# { $count } is the numeric number of deleted layers.
develop-status-layers-deleted = Tinanggal ang { $count ->
    [one] { $count } layer
   *[other] { $count } layer
}
# { $count } is the numeric number of duplicated layers.
develop-status-layers-duplicated = Na-duplicate ang { $count ->
    [one] { $count } layer
   *[other] { $count } layer
}
# { $count } is the numeric number of grouped layers.
develop-status-layers-grouped = Nagrupo ng { $count ->
    [one] { $count } layer
   *[other] { $count } layer
}
develop-status-group-dissolved = Natunaw ang grupo
# { $name } is the raw name of the added layer.
develop-status-layer-added = Idinagdag na layer: { $name }
develop-status-looking-for-subject = Hinahanap ang paksa…
develop-status-subject-selected = Napili ang paksa. Paghusayan ito ng mas maraming kahon o ng brush
develop-status-looking-for-sky = Hinahanap ang langit…
develop-status-sky-selected = Napili ang langit. Paghusayan ito gamit ang brush
# Also the label while the people mask searches in the people tool.
develop-status-looking-for-people = Hinahanap ang mga tao…
# { $found-kind } is a stable select key ("none"/"one"/"many"); { $count } is
# the numeric number of faces and is used only by the many branch.
develop-status-faces-found = { $found-kind ->
    [none] Walang nahanap na mukha
    [one] Isang mukha ang nahanap
   *[many] { $count } mukha ang nahanap
}
develop-status-no-face-found = Walang nahanap na mukha. Suriin kung tama ang mga napili
# { $name } is the raw stored name of the selected parts.
develop-status-parts-selected = Napili: { $name }. Pumili ng mas maraming bahagi sa kanan
# { $moved-kind } is a stable select key ("exchanged"/"moved").
develop-status-mask-moved = { $moved-kind ->
    [exchanged] Ipinagpalit ang mga mask ng parehong layer
   *[moved] Inilipat ang mask sa ibang layer
}

# Errors of the layers, areas, people, and nodes. Structured service and task
# errors map at the app boundary; unmapped diagnostics stay raw technical
# details after the colon, byte-identical to the old contexts.
develop-error-layers-delete = Nabigong tanggalin ang mga layer: { $technical-details }
develop-error-layers-duplicate = Nabigong i-duplicate ang mga layer: { $technical-details }
develop-error-layers-toggle = Nabigong i-toggle ang mga layer: { $technical-details }
develop-error-layers-group = Nabigong igrupo ang mga layer: { $technical-details }
develop-error-layers-ungroup = Nabigong alisin sa grupo: { $technical-details }
# Shared by the layers panel and the node view.
develop-error-layer-toggle = Nabigong i-toggle ang layer: { $technical-details }
# Shared by the layers panel and the node view.
develop-error-layer-move = Nabigong ilipat ang layer: { $technical-details }
develop-error-layer-color-tag = Nabigong itakda ang color tag: { $technical-details }
develop-error-layer-thumbnail = Nabigong i-render ang thumbnail ng layer: { $technical-details }
develop-error-layer-rename = Nabigong palitan ang pangalan ng layer: { $technical-details }
develop-error-layer-opacity = Nabigong itakda ang opacity: { $technical-details }
develop-error-layer-blend-mode = Nabigong itakda ang blend mode: { $technical-details }
develop-error-layer-adjustments = Nabigong baguhin ang mga adjustment: { $technical-details }
develop-error-mask-combine = Nabigong itakda ang combine mode: { $technical-details }
develop-error-mask-remove = Nabigong alisin ang mask: { $technical-details }
develop-error-mask-feather = Nabigong itakda ang feather: { $technical-details }
develop-error-mask-edge-smoothness = Nabigong itakda ang kinis ng gilid: { $technical-details }
develop-error-mask-density = Nabigong itakda ang density: { $technical-details }
develop-error-mask-invert = Nabigong i-invert ang mask: { $technical-details }
# Shared by the layers panel, the area tools, and the people tool.
develop-error-mask-change = Nabigong baguhin ang mask: { $technical-details }
develop-error-mask-clear-strokes = Nabigong linisin ang mga stroke: { $technical-details }
develop-error-mask-add = Nabigong magdagdag ng mask: { $technical-details }
develop-error-layer-add = Nabigong magdagdag ng layer: { $technical-details }
develop-error-range-color-pick = Nabigong pumili ng kulay ng saklaw: { $technical-details }
# Shared by the area tools and the people tool.
develop-error-nothing-selected = Walang napili: { $technical-details }
develop-error-nothing-changed = Walang nagbago: { $technical-details }
develop-error-mask-move = Nabigong ilipat ang mask: { $technical-details }

# The crop tool. Fixed ratio names are raw numeric readouts in Rust
# ("{long} : {short}"), so only the worded ones are catalog messages.
develop-crop-ratio-label = Proporsyon
develop-crop-ratio-free = Libre
develop-crop-ratio-original = Orihinal
develop-crop-swap = Ipalit
develop-crop-swap-hint = Ipalit ang lapad at taas
develop-crop-straighten = Ituwid
develop-crop-perspective-vertical = Patayo
develop-crop-perspective-horizontal = Pahalang
# The turn buttons keep their icons in the catalog message, so Rust does not
# assemble the icon and the word from fragments.
develop-crop-turn-left = ⟲ Kaliwa
develop-crop-turn-left-hint = Iikot ng 90° pakaliwa
develop-crop-turn-right = ⟳ Kanan
develop-crop-turn-right-hint = Iikot ng 90° pakanan
develop-crop-flip = I-flip
develop-crop-flip-hint = Ipalit ang kaliwa at kanan
develop-crop-reset = I-reset
develop-crop-reset-hint = Ipakita ang buong larawan kung paano ito kinunan
# Shared by the crop and the repair tool.
develop-done = Tapos
develop-crop-done-hint = Isara ang crop tool (Enter)
develop-crop-straighten-by-lines = Ituwid ayon sa mga linya
# { $upright } is a stable select key ("level"/"vertical"/"full"). The hints
# are complete messages: the previous ", by lines that are found in it" suffix
# is part of each branch, not assembled in Rust.
develop-crop-upright-name = { $upright ->
    [level] Level
    [vertical] Patayo
   *[full] Buo
}
develop-crop-upright-hint = { $upright ->
    [level] Iikot lamang ang larawan, ayon sa mga linyang nahanap dito
    [vertical] Gawing parallel ang mga pader at iba pang patayong linya, ayon sa mga linyang nahanap dito
   *[full] Gawing parallel ang mga patayo at pahalang na linya, ayon sa mga linyang nahanap dito
}
develop-crop-draw-lines = Gumuhit ng mga linya
# The previous Rust line-continuation literal is byte-identical here.
develop-crop-draw-lines-hint = Gumuhit sa kahabaan ng mga gilid na dapat patayo o pahalang. Iniikot ng isang linya ang larawan. Dalawa sa uri ay nagtatama rin ng perspective
develop-crop-remove-lines = Alisin ang mga linya
develop-crop-remove-lines-hint = Mananatili ang larawan
develop-status-crop-line-too-strong = Kailangan ng linyang ito ng masyadong malakas na pagwawasto
develop-status-looking-for-lines = Hinahanap ang mga linya…
develop-status-photo-straightened = Natuwid ang larawan

# The repair tool.
develop-error-repairs-place = Nabigong ilagay ang mga pag-aayos: { $technical-details }
develop-error-repair-move = Nabigong ilipat ang pag-aayos: { $technical-details }
develop-error-repair-source-move = Nabigong ilipat ang source: { $technical-details }
develop-error-nothing-repaired = Walang naayos: { $technical-details }
develop-error-repair-delete = Nabigong tanggalin ang pag-aayos: { $technical-details }
develop-status-repair-deleted = Tinanggal ang pag-aayos
develop-error-repair-change = Nabigong baguhin ang pag-aayos: { $technical-details }
# { $number } is the raw 1-based index of the selected repair, { $count } the
# raw total number of repairs.
develop-repair-selected = Pag-aayos { $number } ng { $count }
develop-repair-new = Mga bagong pag-aayos
# { $kind } is a stable select key ("heal"/"clone"/"red-eye").
develop-repair-kind-name = { $kind ->
    [heal] Heal
    [clone] Clone
   *[red-eye] Pulang mata
}
develop-repair-kind-hint = { $kind ->
    [heal] Gamitin ang istraktura ng ibang bahagi, kasama ang kulay at liwanag sa paligid ng spot
    [clone] Kopyahin ang ibang bahagi kung paano ito
   *[red-eye] Gawing madilim ang pulang pupil. Mananatili ang iba pa sa loob ng bilog
}
develop-repair-size = Laki
develop-repair-softness = Lambot
develop-repair-other-source = Ibang source
develop-repair-other-source-hint = Gumamit ng ibang bahagi ng larawan. Maaari mo ring i-drag ang puting bilog
# Combined with its shortcut by shortcut-hint, like the toolbar hints.
develop-repair-delete-hint = Tanggalin ang pag-aayos na ito
develop-repair-delete-all = Tanggalin lahat
develop-error-repairs-delete = Nabigong tanggalin ang mga pag-aayos: { $technical-details }
# { $count } is the raw number of deleted repairs. The previous English used
# the plural for every count, also for one; that output stays byte-identical.
develop-status-repairs-deleted = Tinanggal ang { $count } pag-aayos
develop-repair-note = Binabago ng mga pag-aayos ang larawan sa ilalim ng lahat ng layer at adjustment.

# The repair search.
develop-repair-search-dust = Alikabok
develop-repair-search-sensitivity = Pagiging sensitibo
develop-repair-search-dust-hint = Ayusin ang maliliit na madilim na spot sa makinis na lugar, halimbawa sa langit
develop-repair-search-find-dust = Hanapin ang alikabok
develop-repair-search-skin = Balat
# The previous Rust line-continuation literal is byte-identical here.
develop-repair-search-blemishes-hint = Ayusin ang mga tagihawat at maliliit na spot sa mga mukha. Mananatili ang madilim na nunal. Mag-click sa isang bilog upang baguhin o tanggalin ang isang pag-aayos
develop-repair-search-find-blemishes = Hanapin ang mga blemish
develop-repair-search-eyes = Mga Mata
develop-repair-search-red-eyes-hint = Gawing madilim ang mga pupil na pula dahil sa flash. Upang itama nang manu-mano ang isa, piliin ang Pulang mata sa itaas at mag-click dito
develop-repair-search-find-red-eyes = Hanapin ang mga pulang mata
develop-repair-search-all = Lahat ng pag-aayos
develop-repair-search-copy = Kopyahin
develop-repair-search-copy-hint = Para sa iba pang larawang may parehong alikabok. Upang i-paste sa ilang larawan, piliin ang mga ito sa Aklatan at mag-right-click sa isa sa mga ito
develop-repair-search-paste = I-paste
develop-repair-search-paste-hint = Ayusin ang parehong lugar ng camera sensor sa larawang ito
develop-status-looking-for-dust = Hinahanap ang alikabok…
develop-status-looking-for-blemishes = Hinahanap ang mga blemish…
develop-status-looking-for-red-eyes = Hinahanap ang mga pulang mata…
develop-status-pasting-repairs = Ine-paste ang mga pag-aayos…
develop-status-no-repairs-to-copy = Walang dapat kopyahin. Nasa ibang lugar ang mga pulang mata sa iba pang larawan
# { $count } is the raw number of copied repairs.
develop-status-repairs-copied = { $count ->
    [one] Kinopya ang { $count } pag-aayos
   *[other] Kinopya ang { $count } pag-aayos
}
develop-error-repairs-find = Nabigong maghanap ng mga pag-aayos: { $technical-details }
# The search results are complete messages with raw numeric arguments, so a
# cached status renders again in another catalog. { $outside } is the raw
# number of found repairs without a source; the previous English used no noun
# for it, and that stays byte-identical.
develop-status-no-red-eyes-found = Walang nahanap na pulang mata
develop-status-no-red-eyes-found-with-outside = Walang nahanap na pulang mata. Hindi akma sa larawang ito ang { $outside }
develop-status-nothing-new-to-repair = Walang bagong dapat ayusin
develop-status-nothing-new-to-repair-with-outside = Walang bagong dapat ayusin. Hindi akma sa larawang ito ang { $outside }
develop-status-repairs-added = { $count ->
    [one] Idinagdag ang { $count } pag-aayos
   *[other] Idinagdag ang { $count } pag-aayos
}
develop-status-repairs-added-with-outside = { $count ->
    [one] Idinagdag ang { $count } pag-aayos. Hindi akma sa larawang ito ang { $outside }
   *[other] Idinagdag ang { $count } pag-aayos. Hindi akma sa larawang ito ang { $outside }
}
# { $count } is the raw number of photos to repair.
develop-status-repairing-photos = { $count ->
    [one] Inaaayos ang { $count } larawan…
   *[other] Inaaayos ang { $count } larawan…
}
# Shared by pasting into the open photo and into library photos.
develop-error-repairs-paste = Nabigong i-paste ang mga pag-aayos: { $technical-details }
# The copy report for library photos. { $changed } is the raw number of
# changed photos, { $outside } of repairs without a source, { $failed } of
# failed photos. Each combination is a complete message; the previous English
# assembled them from fragments.
develop-status-repairs-pasted = { $changed ->
    [one] Naayos ang { $changed } larawan
   *[other] Naayos ang { $changed } larawan
}
develop-status-repairs-pasted-with-outside = { $changed ->
    [one] Naayos ang { $changed } larawan
   *[other] Naayos ang { $changed } larawan
}. Hindi akma ang { $outside ->
    [one] { $outside } pag-aayos
   *[other] { $outside } pag-aayos
}
develop-status-repairs-pasted-with-failed = { $changed ->
    [one] Naayos ang { $changed } larawan
   *[other] Naayos ang { $changed } larawan
}. Nabigo ang { $failed ->
    [one] { $failed } larawan
   *[other] { $failed } larawan
}
develop-status-repairs-pasted-with-outside-and-failed = { $changed ->
    [one] Naayos ang { $changed } larawan
   *[other] Naayos ang { $changed } larawan
}. Hindi akma ang { $outside ->
    [one] { $outside } pag-aayos
   *[other] { $outside } pag-aayos
}. Nabigo ang { $failed ->
    [one] { $failed } larawan
   *[other] { $failed } larawan
}

# The canvas and its zoom. { $kind } is a stable select key ("fit"/"scale");
# { $percent } is the raw numeric readout, formatted in Rust ("{:.0}") so it
# stays byte-identical; the catalog supplies the wording around it.
develop-canvas-zoom = { $kind ->
    [fit] Akma { $percent }%
   *[scale] { $percent }%
}
develop-canvas-zoom-in-hint = Mag-zoom in (scroll wheel)
develop-canvas-fit-hint = Akma sa window (mag-double-click sa larawan)
develop-canvas-zoom-out-hint = Mag-zoom out (scroll wheel)
# The empty canvas reuses develop-no-photo-open for its label.
develop-canvas-choose-in-library = Pumili ng isa sa aklatan

# The focus mode. { $name } is the raw stored filename of the shown photo.
# The separator and wording come from the catalog, not from Rust fragments.
develop-focus-opening = { $name }  ·  Binubuksan…
# { $zoom } is the complete zoom message, formatted as a named argument.
develop-focus-zoom = { $name }  ·  { $zoom }
develop-focus-before = Bago
develop-focus-before-hint = Ipakita ang larawan nang walang mga edit
develop-focus-compare-hint = Hindi na-edit sa kaliwa, na-edit sa kanan
# Combined with its shortcut by shortcut-hint, like the toolbar hints.
develop-focus-show-panels = Ipakita muli ang mga panel
# { $hint } is the complete shortcut hint, formatted as a named argument; the
# previous Rust concatenation appended " or Esc" to it.
develop-focus-exit = Lumabas
develop-focus-exit-hint = { $hint } o Esc

# The focus points.
develop-focus-points-name = Mga focus point
develop-focus-points-hint = Ipakita kung saan nag-focus ang camera
develop-focus-points-unavailable = Walang inimbak na focus point ang camera sa larawang ito

# The camera JPEG.
develop-camera-jpeg-name = JPEG ng Camera
develop-camera-jpeg-hint = Ipakita ang JPEG na ginawa ng camera, walang iyong mga edit
develop-camera-jpeg-opening = Binubuksan ang JPEG…
develop-error-camera-jpeg-cannot-show = Hindi maipakita ang JPEG: { $technical-details }
develop-error-camera-jpeg-show = Nabigong ipakita ang JPEG: { $technical-details }

# The loupe. The "100%" corner label is a pure numeric readout and stays raw.
develop-loupe-hint = Mag-drag upang makita ang ibang bahagi, o mag-click sa larawan
develop-error-loupe-update = Nabigong i-update ang 100% view: { $technical-details }

# The filmstrip. All counts and dimensions are raw numbers.
develop-filmstrip-empty = Walang ipinapakitang larawan ang aklatan
# { $position } is the raw 1-based position, { $count } the raw number of photos.
develop-filmstrip-position = { $position } ng { $count }
# { $name } is the raw filename, { $variant } the raw copy number.
develop-filmstrip-variant = { $name }, kopya { $variant }
# { $cropped } is a stable select key ("cropped"/"neutral"); { $width } and
# { $height } are the raw pixel dimensions.
develop-filmstrip-size = { $cropped ->
    [cropped] { $width } × { $height }, na-crop
   *[neutral] { $width } × { $height }
}

# The Develop tool bar. { $tool } is a stable select key of the button name.
# Names with their own messages reuse them: People (develop-people-name),
# Before (develop-focus-before), Compare (library-compare), Undo and Redo
# (library-undo, library-redo).
develop-tool-name = { $tool ->
    [cursor] Cursor
    [repair] Pag-aayos
    [gray] Gray
    [brush] Brush
    [linear] Linear
    [radial] Radial
    [brightness] Liwanag
    [color] Kulay
    [wheel] Wheel
    [subject] Paksa
    [dodge] Dodge
    [sky] Langit
   *[filmstrip] Filmstrip
}
# Plain help messages, combined with their shortcut by shortcut-hint.
develop-tool-cursor-help = Pumili ng mga layer at i-drag ang mga handle ng mask
develop-tool-repair-help = Alisin ang alikabok, mga blemish, at maninipis na linya
develop-tool-grey-help = Mag-click sa isang bagay na dapat neutral gray upang itakda ang white balance
develop-tool-dodge-help = Dodge and burn: magpinta ng mga bahagi ng larawan na mas maliwanag o mas madilim, nang paunti-unti
develop-tool-compare-hint = Split view: hindi na-edit sa kaliwa, na-edit sa kanan. I-drag ang divider
develop-tool-filmstrip-hint = Ipakita ang mga larawan ng aklatan sa ibaba
develop-tool-export-hint = Idagdag ang nakabukas na larawan sa export queue
develop-tool-export-name = I-export
develop-tool-mask-name = Mask
develop-tool-people-select-label = Pumili
# Help messages with the mask suffix. { $command } is the raw formatted COMMAND
# modifier; { $shortcut } is the raw formatted key of the action. The bound and
# unbound variants are separate complete messages, so no prelocalized fragment
# is passed into another sentence. The line break after the first line is part
# of the message, byte-identical to the previous Rust "\n".
develop-tool-brush-help = Ipinta ang lugar na binabago ng isang layer ({ $shortcut }).
    Nagdadagdag sa mask ng napiling layer. Kung napili ang background, gumagawa ito ng layer ({ $command }+Z nag-aalis nito).
develop-tool-brush-help-no-shortcut = Ipinta ang lugar na binabago ng isang layer.
    Nagdadagdag sa mask ng napiling layer. Kung napili ang background, gumagawa ito ng layer ({ $command }+Z nag-aalis nito).
develop-tool-linear-help = Mag-drag sa larawan para sa isang gradient mula sa isang gilid papunta sa iba.
    Nagdadagdag sa mask ng napiling layer. Kung napili ang background, gumagawa ito ng layer ({ $command }+Z nag-aalis nito).
develop-tool-radial-help = Mag-drag sa larawan para sa isang bilog na gradient.
    Nagdadagdag sa mask ng napiling layer. Kung napili ang background, gumagawa ito ng layer ({ $command }+Z nag-aalis nito).
develop-tool-brightness-help = Mag-click sa larawan upang piliin ang lahat na may ganoong liwanag.
    Nagdadagdag sa mask ng napiling layer. Kung napili ang background, gumagawa ito ng layer ({ $command }+Z nag-aalis nito).
develop-tool-color-help = Mag-click sa larawan upang piliin ang lahat na may ganoong kulay.
    Nagdadagdag sa mask ng napiling layer. Kung napili ang background, gumagawa ito ng layer ({ $command }+Z nag-aalis nito).
develop-tool-wheel-help = Pumili ng saklaw ng mga kulay sa isang color wheel.
    Nagdadagdag sa mask ng napiling layer. Kung napili ang background, gumagawa ito ng layer ({ $command }+Z nag-aalis nito).
develop-tool-subject-help = Gumuhit ng kahon sa paligid ng isang bagay upang piliin ito.
    Nagdadagdag sa mask ng napiling layer. Kung napili ang background, gumagawa ito ng layer ({ $command }+Z nag-aalis nito).
develop-tool-sky-help = Piliin ang langit, walang mga refleksyon nito.
    Nagdadagdag sa mask ng napiling layer. Kung napili ang background, gumagawa ito ng layer ({ $command }+Z nag-aalis nito).
develop-tool-people-help = I-retouch ang mga tao, o piliin ang kanilang buhok, balat, mata, o iba pang bahagi.
    Ang pagpili ay nagdadagdag sa mask ng napiling layer. Kung napili ang background, gumagawa ito ng layer ({ $command }+Z nag-aalis nito).
develop-tool-mask-help = Kulayan ng pula ang mask ng napiling layer ({ $shortcut }).
    Palaging ipinapakita ito ng mga layer na walang pagbabago.
develop-tool-mask-help-no-shortcut = Kulayan ng pula ang mask ng napiling layer.
    Palaging ipinapakita ito ng mga layer na walang pagbabago.

# Print module. Product names, printer names, paper and photo size names,
# units, and symbolic glyphs are not translated.
print-no-photos = Pumili ng mga larawan sa Aklatan o magbukas ng isa sa Develop upang mag-print.
print-photos-not-loaded = Hindi ma-load ang mga napiling larawan.
print-photos-to-print = Mga larawang ipi-print:
print-photo-number = Larawan { $number }
print-save-as-pdf = I-save bilang PDF…
print-print = I-print
print-presets-title = Mga Preset
print-my-presets = Aking mga preset
print-save-as-preset = I-save bilang preset…
print-save-as-preset-hint = I-save ang mga kasalukuyang setting upang magamit muli ang mga ito
# { $name } is the raw preset name.
status-print-preset-deleted = Tinanggal ang print preset na "{ $name }"
error-print-presets-save = Nabigong i-save ang mga preset: { $technical-details }
status-print-preset-saved = Na-save ang print preset na "{ $name }"
print-preset-new-name = Bagong pangalan ng "{ $name }"
print-preset-name-label = Pangalan ng preset
print-preset-name-taken = May ibang preset na may pangalang ito
status-print-preset-renamed = Pinalitan ang pangalan ng print preset sa "{ $name }"
print-printer = Printer
print-no-printers = Walang nahanap na printer. Mag-save bilang PDF sa halip.
print-choose-printer = Pumili ng printer
print-printer-default = { $name } (predefinido)
print-copies = Mga Kopya:
print-layout = Layout
print-template = Template
print-layout-template = { $template ->
    [single-image] Isang Larawan
    [contact-sheet] Contact Sheet
   *[picture-package] Picture Package
}
print-rotate-to-fit = I-rotate upang akma
print-alignment = Pagkahanay
print-alignment-value = { $alignment ->
   *[center] Gitna
    [top-left] Itaas na kaliwa
}
# Widget prefixes keep their trailing space inside a string literal.
print-rows-prefix = { "Mga Hilera: " }
print-columns-prefix = { "Mga Hanay: " }
print-spacing-prefix = { "Pagitan: " }
print-cells = Mga Cell:
print-cell-size = { $width }×{ $height } mm
print-add-cell = + Magdagdag ng cell
print-page = Pahina
print-paper = Papel
print-paper-custom = Pasadya
print-orientation = Oryentasyon
print-orientation-value = { $orientation ->
   *[portrait] Portrait
    [landscape] Landscape
}
print-margins = Mga Margin (mm):
print-margin-side = { $side ->
    [top] { "T " }
    [right] { "R " }
    [bottom] { "B " }
   *[left] { "L " }
}
print-output = Output
print-dpi-prefix = { "DPI: " }
print-sharpening = Pagpapatalas
print-sharpening-value = { $preset ->
    [none] Wala
    [print-glossy] Print glossy
    [print-matte] Print matte
   *[screen] Screen
}
print-sharpening-amount = Dami
print-nothing-to-preview = Walang dapat i-preview.
print-page-of = Pahina { $current } ng { $total }
print-guides = Mga Gabay
print-choose-printer-first = Pumili muna ng printer.
print-printer-gone = Wala na ang printer. Pumili ng iba.
print-file-filter-pdf = PDF
print-preset-changed-label = { "* " }{ $name }
print-preset-update = I-update gamit ang mga kasalukuyang setting
print-preset-rename-menu = Palitan ang pangalan…
print-preset-changed-hint = Nagbago ang mga setting mula noon. Mag-click upang gamitin muli ang preset.
print-preset-apply-hint = Mag-click upang ilapat ang preset na ito

# Export module. Format and color space names, paths, and units are not translated.
export-format-dng = DNG (kopya ng orihinal)
export-format-unknown = Hindi alam
export-overwrite-policy = { $policy ->
   *[ask] Magtanong
    [rename] Palitan ang pangalan
    [skip] Laktawan
    [overwrite] I-overwrite
}
export-status-wait-finished = Maghintay hanggang matapos ang kasalukuyang pag-export, o ihinto ito
export-status-dropped = { $count ->
    [one] { $count } larawan mula noon, walang file pa: hindi na naka-queue
   *[other] { $count } larawan mula noon, walang file pa: hindi na naka-queue
}
export-status-preset-missing = Wala na ang export preset na "{ $name }" ng proyekto
# { $filename } is raw. { $copy-kind } is zero or nonzero and gates the raw
# { $copy } variant number. { $project-kind } is same or different.
export-status-queued = { $filename }{ $copy-kind ->
    [zero] { "" }
   *[nonzero] , kopya { $copy }
} idinagdag sa export queue: { $count ->
    [one] { $count } larawan
   *[other] { $count } larawan
}{ $project-kind ->
    [same] { "" }
    [folder] . Ang proyekto ng unang larawan ang nagtatakda ng folder at ng watermark
   *[different] . Ang proyekto ng unang larawan ang nagtatakda ng watermark
}
export-status-queued-already = { $filename }{ $copy-kind ->
    [zero] { "" }
   *[nonzero] , kopya { $copy }
} nasa export queue na
export-status-left-over = { $count ->
    [one] { $count } larawang natitira mula sa huling pag-export. Linisin ang queue upang mag-export ng iba
   *[other] { $count } larawang natitira mula sa huling pag-export. Linisin ang queue upang mag-export ng iba
}
export-queue-header = { $count ->
    [one] { $count } larawang naka-queue
   *[other] { $count } larawang naka-queue
}
export-queue-clear = Linisin
export-queue-empty = Walang larawang naka-queue. Piliin ang I-export sa Develop o sa Aklatan.
export-queue-remove-hint = Alisin sa queue. Mananatili sa aklatan ang larawan
export-queue-photo-label-copy = { $filename }, kopya { $number }
export-action-publish = I-publish…
export-action-export-and-publish = I-export at i-publish…
export-action-publish-hint = Humihingi muna ng galerya at kung ano ang maaaring gawin ng mga bisita
export-action-not-ready-hint = I-queue muna ang mga larawan at piliin kung saan ie-save ang mga ito
export-action-export = I-export
export-action-export-hint = I-export ang mga naka-queue na larawan
export-camera-jpeg = JPEG ng Camera ng mga pares na RAW+JPEG
export-camera-jpeg-publish-hint = Ini-publish ang JPEG na ginawa ng camera, walang iyong mga edit
export-camera-jpeg-hint = Ine-export ang JPEG na ginawa ng camera, walang iyong mga edit, ngunit may lahat ng setting sa ibaba. Ine-export ang iba pang larawan tulad ng dati.
export-camera-jpeg-disabled-hint = Palaging RAW file ang mga kopya ng orihinal
export-watermark = Watermark
export-file = File
export-format = Pormat
export-quality = Kalidad
export-lossless = Lossless
export-lossless-hint = Pinapanatili ang bawat pixel kung paano ito. Mas malaki nang husto ang mga file
export-bit-depth = Lalim ng bit
export-bit-depth-value = { $depth ->
    [bits-8] 8 bits
   *[bits-16] 16 bits
}
export-hdr-color-space-hint = Espasyo ng kulay: Rec. 2020, 10 bits
export-hdr-jpeg-hint = Naglalaman din ang file ng karaniwang larawan, kaya tama ang itsura nito saanman. Ipinapakita ng mga app at screen na may HDR ang mas maliwanag na highlight (Ultra HDR, ISO 21496-1).
export-hdr-avif-hint = Naglalaman lamang ang file ng mas maliwanag na larawan (HDR10). Maaaring masyadong madilim o masyadong maliwanag ang ipakita ng mga app na walang HDR. Tama ang itsura ng mga JPEG file saanman.
export-hdr = HDR: mga highlight na mas maliwanag kaysa sa puti
export-hdr-disabled-hint = Pumili muna ng color space sa halip na ang iyong sariling profile
export-color-space = Espasyo ng kulay
export-profile = Profile…
export-profile-hint = Gumamit ng ICC file para sa RGB o CMYK, halimbawa ang sa iyong print lab.
export-intent = Layunin
export-intent-hint = Ano ang nangyayari sa mga kulay na hindi ma-print. Kinukompress ng Perceptual ang lahat ng kulay upang magkasya ang mga ito, at pinuputol lamang ng relative colorimetric ang mga ito. Palaging ginagawa ng huli ang mga profile na walang table.
export-status-cmyk-profile = Para sa CMYK ang profile na ito. Gumagana ito sa mga JPEG at TIFF file
error-export-profile = Hindi magamit ang profile: { $technical-details }
export-size = Laki
export-resize = Baguhin ang laki
export-enlarge-hint = Ang mga larawang mas maliit kaysa sa napiling laki ay nakakakuha ng mga bagong detalye mula sa isang network sa kompyuter na ito, hanggang apat na beses ang lapad. Tumatagal ng ilang segundo para sa bawat larawan na may graphics card, at ilang minuto kung wala
export-enlarge-no-size = Pumili ng laki upang palakihin ang mga larawan
export-sharpen-for = Magpatalas para sa
export-sharpen-preset = { $preset ->
    [off] Off
    [screen] Screen
    [print-glossy] Print glossy
   *[print-matte] Print matte
}
export-amount = Dami
export-metadata = Metadata
export-metadata-copy-hint = Pinapanatili ng kopya ng orihinal ang lahat ng metadata nito, kasama ang mga custom na field at lokasyon. Hindi inilalapat ang mga pagpipilian sa metadata ng pag-export.
error-export-metadata-fields = Nabigong ilista ang mga custom na field ng metadata: { $technical-details }
export-metadata-include = Isama
export-metadata-choice = { $choice ->
   *[all] Lahat
    [none] Wala
    [custom] Custom
}
export-metadata-camera = Camera, exposure, at petsa
export-metadata-location = Lokasyon (GPS)
export-metadata-description = Pamagat at caption
export-metadata-comments = Mga Komento
export-metadata-copyright = Copyright at gumawa
export-metadata-keywords = Mga Keyword
export-metadata-rating = Rating at label ng kulay
export-metadata-edits = Mga Edit ng Lumenark
export-metadata-edits-hint = Maaaring makita ng iba kung paano mo na-edit ang larawan
export-metadata-custom-fields = Mga custom na field ng metadata
export-metadata-no-custom-fields = Wala pang custom na field. Maaari mong idagdag ang mga ito sa Mga Setting, sa pahina ng Metadata.
export-metadata-select-all = Piliin lahat
export-metadata-select-none = Huwag pumili
export-watermark-copy-hint = Walang watermark ang kopya ng orihinal.
export-watermark-project-hint = May sariling watermark ang proyekto ng mga larawang ito, na ginagamit sa halip.
export-save-to = I-save sa
export-destination = { $destination ->
    [folder] Isang folder
    [library-folders] Mga folder tulad ng sa Aklatan
   *[originals] Sa tabi ng mga orihinal
}
export-destination-library-folders-hint = Pumupunta ang bawat larawan sa isang folder tulad ng virtual nito, sa loob ng napiling folder. Isang beses lamang ine-export ang isang larawang nasa ilang virtual na folder.
export-destination-originals-hint = Pumupunta ang bawat larawan sa folder ng orihinal nito. Hindi kailanman pinapalitan ang mga file doon.
export-if-file-exists = Kung umiiral ang file
export-folder = Polder
export-choose-folder = Pumili…
export-no-folder-chosen = Walang napiling folder
export-only-for-project = Para lamang sa mga larawang ito, dahil may sariling folder sa disk ang kanilang proyekto.
# { $kind } is full, long-edge, width, height, or percent. { $pixels } and
# { $percent } are raw numbers; the unused one is 0.
export-resize-label = { $kind ->
    [full] Buong resolusyon
    [long-edge] Mahabang gilid { $pixels } px
    [width] Lapad { $pixels } px
    [height] Taas { $pixels } px
   *[percent] { $percent }% ng laki
}
export-own-size-long-edge = Mahabang gilid…
export-own-size-width = Lapad…
export-own-size-height = Taas…
export-own-size-percent = Porsyento…
export-resize-drag-hint-enlarged = Mag-click upang maglagay ng numero, o mag-drag. Pinalalaki ng AI ang mas maliliit na larawan
export-resize-drag-hint-not-enlarged = Mag-click upang maglagay ng numero, o mag-drag. Hindi pinalalaki ang mas maliliit na larawan

# Export run: photo states, progress, summaries, and errors. Paths and stored
# failure reasons are raw data and are not translated.
export-state-waiting = Naghihintay
export-state-not-exported = Hindi na-export
export-state-stopped-hint = Nahinto ang pag-export
export-state-exporting = Ine-export…
export-state-exported = Na-export
export-state-skipped-hint = Umiiral ang file: { $path }
export-state-skipped = Nilaktawan
export-state-failed = Nabigo
export-status-exported-file = Na-export: { $path }
export-status-skipped-file = Hindi na-export, umiiral ang file: { $path }
# { $start } is stopped or finished. Each *-kind is zero or nonzero and gates
# its raw count argument.
export-status-summary = { $start ->
    [stopped] Nahinto ang pag-export
   *[finished] Tapos na ang pag-export
}: { $written } na-export{ $skipped-kind ->
    [zero] { "" }
   *[nonzero] , { $skipped } nilaktawan
}{ $failed-kind ->
    [zero] { "" }
   *[nonzero] , { $failed } nabigo
}{ $remaining-kind ->
    [zero] { "" }
   *[nonzero] , { $remaining } hindi na-export
}
export-progress-photos = { $done } ng { $total }
export-progress-enlarging = { $done } ng { $total }, pinalalaki ang { $percent }%
error-export-failed = Nabigo ang pag-export: { $technical-details }
error-export-folder-missing = Nabigo ang pag-export: hindi natagpuan ang folder na { $path }. Ikonekta ang drive nito o pumili ng iba
export-status-exporting = { $count ->
    [one] Ine-export ang { $count } larawan…
   *[other] Ine-export ang { $count } larawan…
}
export-stopping = Hinihinto…
export-stop = Ihinto ang pag-export
export-show = Ipakita
export-continue = Ipagpatuloy ang pag-export
export-continue-hint = I-export ang natitira gamit ang parehong setting at pangalan
export-left-to-export = { $count ->
    [one] { $count } larawang natitirang i-export
   *[other] { $count } larawang natitirang i-export
}
error-export-queue-save = Nabigong panatilihin ang export queue: { $technical-details }
export-stopping-after-current = Hinihinto pagkatapos ng kasalukuyang larawan…
export-cancel-hint = Huminto pagkatapos ng kasalukuyang larawan, o habang pinalalaki ito. Mananatili ang mga file na na-export na
export-retry-failed = Subukan muli ang { $count } nabigo
export-retry-remaining = I-export ang natitirang { $count }
export-retry-hint = Hindi kasama ang mga larawang tapos na. Ginagamit ang mga setting sa itaas

# Export presets. Preset names, watermark text, and folder paths are raw data.
export-preset-summary-camera-jpeg = JPEG ng mga pares na RAW+JPEG
export-preset-summary-enlarges = Pinalalaki ng AI ang mas maliliit na larawan
export-preset-summary-watermark = Watermark: { $text }
export-preset-summary-destination = { $destination ->
    [folder] I-save sa: Isang folder
    [library-folders] I-save sa: Mga folder tulad ng sa Aklatan
   *[originals] I-save sa: Sa tabi ng mga orihinal
}
export-preset-summary-folder = Polder: { $folder }
# Service-owned built-in Export presets use stable owner-side kinds. The raw
# persisted names and descriptions are not these display messages.
export-builtin-preset-name = { $preset ->
    [original] Orihinal
    [instagram] Instagram
    [web] Web
    [web-webp] Web (WebP)
    [print] Print
    [print-jpeg] Print (JPEG)
    [email] Email
   *[dng-archive] DNG (Archive)
}
export-builtin-preset-description = { $preset ->
    [original] Buong resolusyon, kaunting compression
    [instagram] 1080px JPEG, na-optimize para sa social media
    [web] 2048px JPEG para sa mga web gallery
    [web-webp] 2048px WebP para sa mga modernong browser
    [print] Full-resolution na 16-bit TIFF sa Adobe RGB
    [print-jpeg] Full-resolution na JPEG q95 sa Adobe RGB
    [email] 1024px JPEG para sa pagbabahagi
   *[dng-archive] Kopyahin ang orihinal na RAW file bilang DNG
}
export-presets-title = Mga Preset
export-my-presets = Aking mga preset
export-no-presets = Wala pa. Piliin ang mga setting sa kanan at i-save ang mga ito.
export-save-as-preset = I-save bilang preset…
export-save-as-preset-hint = I-save ang mga setting sa kanan upang magamit muli ang mga ito
status-export-preset-deleted = Tinanggal ang export preset na "{ $name }"
error-export-presets-save = Nabigong i-save ang mga preset: { $technical-details }
status-export-preset-saved = Na-save ang export preset na "{ $name }"
export-preset-new-name = Bagong pangalan ng "{ $name }"
export-preset-name-label = Pangalan ng preset
export-preset-destination-hover = { $destination ->
    [folder] Isang folder
    [library-folders] Mga folder tulad ng sa Aklatan
   *[originals] Sa tabi ng mga orihinal
}: { $folder }
export-preset-include-destination = Isama kung saan ie-save
export-preset-name-taken = May ibang preset na may pangalang ito
status-export-preset-renamed = Pinalitan ang pangalan ng export preset sa "{ $name }"
error-export-preset-rename = Nabigong palitan ang pangalan ng preset: { $technical-details }
export-preset-update = I-update gamit ang mga kasalukuyang setting
export-preset-rename-menu = Palitan ang pangalan…
export-preset-changed-label = { "* " }{ $name }
export-preset-changed-hint = Nagbago ang mga setting mula noon. Mag-click upang gamitin muli ang preset.

# Galleries and publishing. Gallery names, Hub addresses, links, dates, and
# watermark text are raw data and are not translated.
gallery-link-end = { $end ->
    [week] Sa 7 araw
    [month] Sa 30 araw
    [three-months] Sa 90 araw
    [year] Sa isang taon
   *[date] Sa isang petsa
}
gallery-visitors-may = Maaaring ang mga bisita
gallery-rights = { $rights ->
   *[view] Tumitingin
    [comment] Nagkokomento
    [comment-and-rate] Nagkokomento at nagra-rate
}
gallery-rights-view-hint = Tinitingnan ang mga larawan. Walang makapag-e-edit sa mga ito.
gallery-rights-comment-hint = Tinitingnan ang mga larawan at nagsusulat ng mga komento. Walang makapag-e-edit sa mga ito.
gallery-rights-comment-and-rate-hint = Tinitingnan ang mga larawan, nagsusulat ng mga komento, at nagbibigay ng mga bituin at marka ng kulay. Walang makapag-e-edit sa mga ito.
gallery-bring-back = Ibalik sa Lumenark
gallery-bring-back-comments = Mga Komento
gallery-bring-back-comments-disabled = Hindi maaaring magkomento ang mga bisita
gallery-bring-back-ratings = Mga Bituin at kulay
gallery-bring-back-ratings-disabled = Hindi maaaring mag-rate ang mga bisita
gallery-link-ends = Natatapos ang link
# The order of year, month, and day must stay.
gallery-date-hint = YYYY-MM-DD
gallery-date-invalid = Maglagay ng araw sa hinaharap, tulad ng 2027-01-31
gallery-publish-heading = { $count ->
    [one] I-publish ang { $count } larawan
   *[other] I-publish ang { $count } larawan
}
gallery-watermark-value = “{ $text }”
gallery-watermark-none = Wala. Maaaring i-download ng mga bisita ang mga larawan nang wala nito
gallery-publish = I-publish
gallery-publish-disabled-hint = Ilagay muna ang pangalan at ang pagtatapos ng link
gallery-section = Galerya
gallery-new-gallery = Bagong galerya
gallery-name = Pangalan
gallery-name-hint = Nakikita ito ng mga bisita
gallery-send-with = Ipadala kasama ang mga larawan
gallery-send-with-hint = Mananatili sa kompyuter na ito ang iba pa. Hindi ito mababago mamaya.
gallery-metadata-title = Pamagat
gallery-metadata-caption = Caption
gallery-metadata-capture-time = Capture time
gallery-metadata-camera = Camera at exposure
gallery-metadata-copyright = Gumawa at copyright
gallery-metadata-copyright-hint = Sa loob ng mga larawan. Hindi ito ipinapakita ng galerya
gallery-metadata-location = Lokasyon
gallery-metadata-location-hint = Nakikita ng mga bisita kung saan kinunan ang mga larawan
# { $rights } is a stable key: view, comment, or comment-and-rate. { $end } is
# the raw formatted end date.
gallery-existing-terms = Maaaring ang mga bisita: { $rights ->
    [view] Tumitingin
    [comment] Nagkokomento
   *[comment-and-rate] Nagkokomento at nagra-rate
}. Natatapos ang link sa { $end }.
gallery-existing-location-shown = Ipinapakita ng galeryang ito ang lokasyon ng mga larawan nito.
gallery-existing-location-not-shown = Hindi ipinapakita ng galeryang ito ang lokasyon ng mga larawan nito.
gallery-existing-photos-hint = Nakukuha ng mga larawang nasa galeryang ito na ang kanilang bagong larawan at pinapanatili ang mga komento. Mananatili ang mga pamagat at iba pang metadata kung paano na-publish ang mga ito.
gallery-estimate-now = Maaari kang magpatuloy sa pagtatrabaho habang ipinapadala ang mga larawan.
gallery-estimate-minutes = { $minutes ->
    [one] Tumatagal ito ng humigit-kumulang isang minuto kung may karaniwang limitasyon ng mga kahilingan ang Hub. Maaari kang magpatuloy sa pagtatrabaho, at isara ang Lumenark. Ipinagpapatuloy ito sa susunod na pagsisimula.
   *[other] Tumatagal ito ng humigit-kumulang { $minutes } minuto kung may karaniwang limitasyon ng mga kahilingan ang Hub. Maaari kang magpatuloy sa pagtatrabaho, at isara ang Lumenark. Ipinagpapatuloy ito sa susunod na pagsisimula.
}
gallery-export-to = I-export sa
gallery-export-to-choice = { $choice ->
   *[files] Mga File
    [gallery] Galerya
    [both] Pareho
}
gallery-show-galleries = Ipakita ang mga galerya
gallery-pictures = Mga larawan ng galerya
gallery-colors-hint = sRGB ang mga kulay. Hindi kailanman ipinapadala ang mga orihinal sa isang galerya.
gallery-status-watermark-location = Nasa Export module sa kanan ang watermark
error-gallery-edits-save = Hindi na-publish ang mga larawan, dahil hindi ma-save ang mga edit: { $technical-details }
gallery-status-connect-hub = Kumonekta muna sa isang Lumenark Hub
error-gallery-publish = Hindi na-publish ang mga larawan: { $technical-details }
status-gallery-added = { $count ->
    [one] { $count } larawan
   *[other] { $count } larawan
} idinagdag sa galeryang “{ $name }”

# Gallery window. Dates and server addresses are raw data.
gallery-state-publishing = { $count ->
    [one] Nagpa-publish, { $count } larawang natitira
   *[other] Nagpa-publish, { $count } larawang natitira
}
gallery-state-not-finished = Hindi pa tapos
gallery-state-ended = Natapos na ang link
gallery-state-link-ended-on = Natapos ang link sa { $end }
gallery-state-link-works-until = Gumagana ang link hanggang { $end }
# { $photos } and { $feedback } are raw counts. { $rights } is a stable key:
# view, comment, or comment-and-rate. { $feedback-kind } is zero or nonzero.
gallery-row-summary = { $photos ->
    [one] { $photos } larawan
   *[other] { $photos } larawan
} · Maaaring ang mga bisita: { $rights ->
    [view] Tumitingin
    [comment] Nagkokomento
   *[comment-and-rate] Nagkokomento at nagra-rate
}{ $feedback-kind ->
    [zero] { "" }
   *[nonzero] { " · " }{ $feedback ->
        [one] Isang komento o rating
       *[other] { $feedback } komento at rating
    }
}
gallery-copy-link = Kopyahin ang link
gallery-open = Buksan
gallery-stop-publishing = Ihinto ang pag-publish
gallery-continue = Ipagpatuloy
gallery-change-terms = Baguhin…
gallery-change-terms-hint = Kung ano ang maaaring gawin ng mga bisita, at kung kailan natatapos ang link
gallery-change-terms-disabled-hint = Posible kapag umiiral na ang link
gallery-end-link = Tapusin ang link…
gallery-give-up = Sumuko…
gallery-hide-photos = Itago ang mga larawan
gallery-photos = Mga Larawan
gallery-retry-failed = Subukan muli ang { $count } nabigo
gallery-retry-hint = Ginagamit ang mga kasalukuyang edit
gallery-take-out = Alisin…
gallery-take-out-disabled-hint = Ihinto muna ang pag-publish
gallery-status-ended = Natapos ang galerya. Hindi na ito mabubuksan ng mga bisita
error-gallery-store-change = Nabigong i-imbak ang pagbabago ng isang galerya: { $technical-details }
gallery-window-title = Mga Galerya
gallery-no-galleries = Wala pang mga galerya.
gallery-no-galleries-hint = Piliin ang “Galerya” sa Export module upang mag-publish ng mga larawan.
gallery-on-server = Sa { $server }
gallery-other-computers = Mula sa iba pang kompyuter
gallery-other-computers-hint = Ang kanilang mga pangalan, link, at larawan ay alam lamang doon.
gallery-share-dates = Ginawa noong { $created }, natatapos sa { $ends }
gallery-question-end-title = Tapusin ang “{ $name }”?
gallery-question-end-body = Hindi na mabubuksan ng mga bisita ang galerya. Hindi ito maa-undo, ngunit maaari mong i-publish muli ang mga larawan gamit ang bagong link.
gallery-question-end-accept = Tapusin
gallery-question-end-share-title = Tapusin ang link na ito?
gallery-question-end-share-body = Hindi na mabubuksan ng mga bisita ang galerya. Hindi ito maa-undo.
gallery-question-end-share-accept = Tapusin ang link
gallery-question-take-out-title = Alisin ang larawang ito sa galerya?
gallery-question-take-out-body = Hindi na ito nakikita ng mga bisita. Mananatili sa iyong aklatan ang larawan.
gallery-question-take-out-accept = Alisin
gallery-change-title = Baguhin ang galerya

# Publishing notices, progress, and errors. Gallery names and Hub reasons are
# raw data.
publishing-notice-published = Na-publish ang “{ $name }”
publishing-notice-not-finished = Hindi pa tapos ang “{ $name }”
error-galleries-read = Nabigong basahin ang mga galerya: { $technical-details }
error-gallery-read = Nabigong basahin ang isang galerya: { $technical-details }
error-publishing-failed = Nabigo ang pag-publish: { $technical-details }
error-publishing-stop = Nabigong ihinto ang pag-publish: { $technical-details }
error-publishing-pause-backup = Nabigong i-pause ang mga galerya ng backup: { $technical-details }
publishing-stop-hint = Maaari kang magpatuloy mamaya, sa ilalim ng “Mga Galerya” sa menu
publishing-progress = { $done } ng { $total }
publishing-continues-in = Ipinagpapatuloy sa { $seconds } s
publishing-publishing = Nagpa-publish
publishing-hide-message = Itago ang mensaheng ito

# Shared shell controls and Settings child pages in this increment.
action-reset = I-reset
action-export = I-export…
action-import = I-import…
# { $name } is the freshly rendered section title, not a cached fragment.
section-reset-hint = I-undo ang mga pagbabago sa { $name }
settings-name-label = Pangalan

# Appearance and theme settings. Theme names, paths, and file values are raw data.
theme-title = Tema
theme-save-as = I-save bilang…
theme-save-as-hint = I-save ang kasalukuyang itsura sa ilalim ng isang pangalan
# { $name } is the raw built-in or user theme name.
theme-reset-hint = Bumalik sa “{ $name }”
theme-update = I-update
# { $name } is the raw built-in or user theme name.
theme-update-hint = I-save ang kasalukuyang itsura sa “{ $name }”
theme-rename = Palitan ang pangalan…
theme-delete-hint = Mananatili ang kasalukuyang itsura
theme-export-hint = I-save ang kasalukuyang itsura bilang file para sa ibang kompyuter
theme-import-hint = Magdagdag ng tema mula sa isang file, at gamitin ito
theme-name-hint = Pangalan
theme-save-anyway = I-save pa rin
theme-name-disabled-hint = Pumili ng pangalan na wala pang ibang tema
theme-faint-warning = ⚠ Masyadong malabo ang ilang teksto upang madaling basahin. Tingnan ang listahan sa ibaba.
# { $name } is the raw built-in or user theme name.
status-theme-saved = Na-save ang tema na “{ $name }”
# { $name } is the raw new theme name.
status-theme-renamed = Pinalitan ang pangalan ng tema sa “{ $name }”
# { $name } is the raw deleted theme name.
status-theme-deleted = Tinanggal ang tema na “{ $name }”
error-themes-save = Nabigong i-save ang mga tema: { $technical-details }
# { $path } is the raw export destination.
status-theme-exported = Na-export sa { $path }
error-theme-export = Nabigong i-export ang tema: { $technical-details }
error-theme-import = Nabigong i-import ang tema: { $technical-details }
# { $name } is the raw imported theme name.
status-theme-imported = Na-import ang tema na “{ $name }”
theme-file-filter = Mga Tema
theme-accent-color = Kulay ng accent
theme-choose-color-hint = Pumili ng anumang kulay
theme-other-color = Iba pa
theme-around-photo = Sa paligid ng larawan
theme-around-photo-hint = Gray lamang, dahil babaguhin ng tint kung paano mo nakikita ang mga kulay
theme-spacing = Pagitan
# { $density } is a stable select key, not display text.
theme-density = { $density ->
    [comfortable] Kumportable
   *[compact] Compact
}
theme-text-size = Laki ng teksto
# { $size } is the raw base-10 percentage, without locale-specific grouping.
theme-text-size-value = { $size } %
# { $key } is the technical platform modifier token.
theme-text-size-shortcut = O pindutin ang { $key } kasama ang +, −, o 0
theme-legibility = Kaliwanagan
# { $ratio } is pre-rounded by the app to preserve the legacy display exactly.
theme-contrast-ratio = { $ratio } sa 1
theme-contrast-good = Mabuti
theme-contrast-too-faint = ⚠ Masyadong malabo
theme-contrast-minimum = Dapat hindi bababa sa 4.5 sa 1 ang contrast.
# { $accent } is a stable service descriptor key, not display text.
theme-accent-name = { $accent ->
    [orange] Orange
    [yellow] Dilaw
    [green] Berde
    [teal] Teal
    [blue] Asul
    [violet] Violet
   *[pink] Pink
}
# { $gray } is a stable app descriptor key, not display text.
theme-gray-name = { $gray ->
    [black] Itim
    [near-black] Halos itim
    [dark-gray] Madilim na gray
    [middle-gray] Gitnang gray
    [light-gray] Maliwanag na gray
   *[white] Puti
}
# { $contrast } is a stable service descriptor key, not display text.
theme-contrast-name = { $contrast ->
    [text-on-panels] Teksto sa mga panel
    [secondary-text-on-panels] Sekondaryang teksto sa mga panel
    [accent-on-panels] Accent color sa mga panel
   *[text-on-accent] Teksto sa accent color
}

# Custom metadata fields and templates. Names, namespaces, and values are raw data.
custom-fields-description = Mga field para sa impormasyon na walang ibang lugar, tulad ng isang kliyente o numero ng trabaho. Punan ang mga ito sa tabi ng mga larawan sa Aklatan. Bahagi rin ang mga ito ng mga XMP sidecar, at ng mga pag-export na may lahat ng metadata.
custom-fields-library-unavailable = Hindi available ang aklatan.
custom-field-new-name-hint = Pangalan ng bagong field
custom-field-delete-hint = Tanggalin ang field na ito
custom-field-delete-disabled-hint = Ginagamit ng mga larawan o template ang field na ito, o ginamit noon. Maaari mo lamang palitan ang pangalan nito.
custom-field-not-used = Hindi ginagamit
# { $source } is the raw field namespace.
custom-field-not-used-from-source = Hindi ginagamit, mula sa { $source }
# { $count } is numeric and { $source } is the raw field namespace.
custom-field-used-from-source = { $count ->
    [one] { $count } larawan
   *[other] { $count } larawan
}, mula sa { $source }
# { $id } is the raw stable custom-field identifier in a diagnostic.
error-custom-field-not-found = Hindi natagpuan ang custom na field sa katalogo: { $id }
# { $id } is the raw stable custom-field identifier in a diagnostic.
error-custom-field-in-use = Ginagamit pa rin ang custom na field ng mga value o template: { $id }
# { $id } is the raw stable custom-template identifier in a diagnostic.
error-custom-template-not-found = Hindi natagpuan ang template ng custom na metadata sa katalogo: { $id }
# { $name } is the raw conflicting custom-metadata name.
error-custom-metadata-name-exists = Ginagamit na ang pangalan ng custom na metadata na { $name } dito
# Raw inner diagnostic from the structured invalid-metadata variant.
error-custom-metadata-invalid = Invalid na custom na metadata: { $technical-details }
# Compatibility for an unstructured error; the complete value is raw details.
error-custom-metadata-raw = { $technical-details }
custom-templates-description = Mga teksto na madalas pareho, tulad ng mga para sa isang kliyente. Gumamit ng template sa tabi ng mga larawan sa Aklatan, o kapag nag-i-import ka ng mga larawan. Hindi nito kailanman pinapalitan ang isang value.
custom-templates-add-field-first = Magdagdag muna ng custom na field.
custom-template-name-hint = Kliyente X
custom-template-value-hint = Hindi pa napupunan
custom-template-save = I-save ang template
custom-template-save-disabled-hint = Maglagay ng pangalan, at teksto para sa hindi bababa sa isang field
custom-template-edit = I-edit…
custom-template-edit-hint = Baguhin ang template na ito. Pinapanatili ng mga larawan ang kanilang mga value
custom-template-delete-hint = Tanggalin ang template na ito. Pinapanatili ng mga larawan ang kanilang mga value
custom-template-new = Bagong template…

# Collaboration name editing. The persisted fallback attribution stays raw.
collaboration-name-description = Ang display name na nilalagdaan ng mga bagong komento. Hindi binabago nito ang mga umiiral na komento. Lokal ang pangalan sa user na ito at kompyuter na ito; hindi naglalaman nito ang mga profile ng setting at na-export na file ng profile. Kung kumonekta ka sa isang Lumenark Hub, nakikita ng iba ang pangalang ito doon.
collaboration-name-title = Pangalan para sa mga bagong komento
collaboration-save-name = I-save ang pangalan
collaboration-reset-os-name = I-reset sa pangalan ng OS
collaboration-reset-os-name-hint = Gamitin muli ang pangalan ng user account ng kompyuter na ito
status-collaboration-name-os = Ang pangalan ay ang pangalan ng OS account muli
status-collaboration-name-saved = Na-save ang pangalan ng kolaborasyon
collaboration-name-error-empty = Invalid na komento: hindi maaaring walang laman ang may-akda ng komento
# { $max } is the raw Unicode-scalar limit from the core validation rule.
collaboration-name-error-too-long = Invalid na komento: hindi maaaring lumampas sa { $max } karakter ang may-akda ng komento
collaboration-name-error-control = Invalid na komento: naglalaman ang may-akda ng komento ng hindi sinusuportahang control character

# Shortcut settings. Action/category/context arguments are stable select keys.
# { $action } is a stable ShortcutAction key, never a translated label.
shortcut-action-name = { $action ->
    [undo] I-undo
    [redo] I-redo
    [copy-adjustments] Kopyahin ang mga adjustment
    [paste-adjustments] I-paste ang mga adjustment
    [new-layer] Bagong layer
    [group-layers] Igrupo ang mga layer
    [ungroup-layers] Alisin sa grupo ang mga layer
    [duplicate-layer] I-duplicate ang layer
    [toggle-layer] Ipakita o itago ang layer
    [brush-size-down] Bawasan ang laki ng brush
    [brush-size-up] Taasan ang laki ng brush
    [previous-photo] Nakaraang larawan
    [next-photo] Susunod na larawan
    [show-before] Ipakita ang bago
    [toggle-compare] Ihambing ang bago at pagkatapos
    [toggle-filmstrip] Filmstrip
    [toggle-mask-overlay] Mask overlay
    [toggle-focus-points] Mga Focus point
    [show-camera-jpeg] JPEG ng Camera
    [toggle-focus-mode] Focus mode
    [toggle-second-window] Ikalawang window
    [tool-cursor] Cursor tool
    [tool-crop] Crop tool
    [tool-brush] Brush tool
    [tool-dodge-burn] Dodge and burn
    [tool-repair] Repair tool
    [tool-grey] Pumili ng neutral gray
    [show-grid] Grid
    [show-loupe] Loupe
    [compare-photos] Ihambing ang dalawang larawan
    [select-all] Piliin ang lahat ng larawan
    [open-photo] Magbukas ng larawan
    [rating-0] Rating: walang bituin
    [rating-1] Rating: 1 bituin
    [rating-2] Rating: 2 bituin
    [rating-3] Rating: 3 bituin
    [rating-4] Rating: 4 na bituin
    [rating-5] Rating: 5 bituin
    [flag-pick] Flag: pick
    [flag-reject] Flag: reject
    [flag-none] Flag: wala
    [label-red] Label: pula
    [label-orange] Label: orange
    [label-yellow] Label: dilaw
    [label-green] Label: berde
    [label-blue] Label: asul
    [label-purple] Label: lila
    [label-magenta] Label: magenta
    [capture] Kumuha ng larawan gamit ang camera
    [delete] Tanggalin (layer, pag-aayos, o larawan)
    [cancel] Kanselahin o isara
    [import] Mag-import ng mga larawan
    [export] Mag-export ng mga larawan
   *[settings] Mga Setting
}
# { $category } is a stable ShortcutCategory key, never a translated label.
shortcut-category-name = { $category ->
    [general] Pangkalahatan
    [library] Aklatan
    [rating-flags-labels] Rating, mga flag, at label
    [edit] I-edit
    [tools] Mga Tool
    [layers] Mga Layer
   *[view] Tingnan
}
# { $context } is a stable shortcut-context key.
shortcut-context = { $context ->
    [library] sa Aklatan
    [develop] sa Develop
   *[everywhere] { "" }
}
shortcut-search = Maghanap
shortcut-reset-all = I-reset lahat
shortcut-export-hint = I-save ang mga shortcut bilang file para sa ibang kompyuter
shortcut-same-key-hint = Maaaring gawin ng parehong key ang iba't ibang bagay sa Aklatan at sa Develop.
shortcut-nothing-found = Walang nahanap
shortcut-press-key = Pindutin ang isang key…
shortcut-no-key = Walang key
shortcut-no-binding = Wala
shortcut-choose-key-hint = Mag-click upang pumili ng ibang key
# { $names } is rendered on demand from neutral actions by complete list messages.
shortcut-conflict-also-used = Ginagamit din para sa { $names }
# { $binding } is a technical key token; { $names } is a freshly rendered list.
shortcut-conflict-description = Ginagamit na ang { $binding } para sa { $names }.
# { $names } is rendered on demand from neutral actions by complete list messages.
shortcut-conflict-take-hint = Kaya walang key para sa { $names }
# { $action } is the freshly rendered action label.
shortcut-conflict-take = Gamitin ito para sa “{ $action }”
shortcut-choose-another-key = Pumili ng ibang key
# One quoted action name; { $name } is freshly rendered, not cached.
shortcut-list-one = “{ $name }”
# Two quoted action names; both values are freshly rendered, not cached.
shortcut-list-two = “{ $first }” at “{ $second }”
# A complete recursive list message; { $rest } is rendered on demand, not cached.
shortcut-list-many = “{ $first }” at { $rest }
shortcut-file-filter = Mga Keyboard shortcut
# { $path } is the raw export destination.
status-shortcuts-exported = Na-export sa { $path }
error-shortcuts-export = Nabigong i-export ang mga shortcut: { $technical-details }
status-shortcuts-imported = Na-import ang mga shortcut
error-shortcuts-import = Nabigong i-import ang mga shortcut: { $technical-details }

# Screen colors on the Settings Color page. Color-space names (sRGB, Display
# P3, Adobe RGB), ICC file names, physical screen names, and screen IDs are
# raw technical values and never translated. { $kind } is a stable app-side key.
settings-screen-colors-automatic = Awtomatiko
settings-screen-colors-hint = Ang mga kulay na kayang ipakita ng iyong screen
settings-screen-colors-profile-button = Profile…
settings-screen-colors-profile-hint = Gamitin ang profile ng isang na-calibrate na screen (ICC file)
settings-screen-colors-each-screen = May sariling pagpipilian ang bawat screen. Para sa iba, ilipat muna ang window ng Lumenark doon.
settings-screen-colors-note = { $kind ->
    [from-display-p3] Kino-convert ng macOS ang mga kulay para sa bawat isa sa iyong mga screen, kaya walang dapat piliin. Nakukuha ang mga ito sa Display P3, na naglalaman ng mas maraming kulay kaysa sa sRGB.
    [from-srgb-macos] Kino-convert ng macOS ang mga kulay para sa bawat isa sa iyong mga screen, kaya walang dapat piliin.
    [from-srgb] Naka-on ang HDR o awtomatikong pamamahala ng kulay para sa screen na ito, kaya kino-convert ng Windows ang mga kulay. Gamitin muli ang iyong sariling pagpipilian kapag parehong naka-off ang mga ito.
    [own-choice] Ito ang iyong sariling pagpipilian, anuman ang nakatakda sa system.
    [probably-from-srgb] Kino-convert ng iyong desktop ang mga kulay para sa screen at inaasahan ang sRGB. Pumili lamang ng iba kung alam mo na hindi ito ginagawa ng iyo.
    [no-profile] Walang color profile na nakatakda para sa screen na ito sa system, kaya ginagamit ang sRGB.
    [unusable] Hindi magamit ang color profile na nakatakda sa system, kaya ginagamit ang sRGB.
   *[system-profile] Ginagamit ang color profile na nakatakda para sa screen na ito sa system.
}

# High dynamic range of a window. "HDR", "nits", "DisplayHDR 600", and version
# numbers are technical tokens. { $kind } is a stable app-side key; { $peak }
# is the raw base-10 brightness in nits; { $headroom } is pre-rounded by the
# app to preserve the legacy display exactly.
screens-hdr-button-name = HDR
screens-hdr-show-highlights = Ipakita ang mga highlight na mas maliwanag kaysa sa puti
screens-hdr-problem = { $kind ->
    [no-brighter] Walang ipinapakitang mas maliwanag kaysa sa puti ang screen na ito.
    [off-windows] Walang HDR ang screen na ito, o naka-off ito sa mga setting ng Windows, sa ilalim ng System > Display.
    [needs-wayland] Sa Linux kailangan nito ang isang desktop na may Wayland, halimbawa GNOME 48 o KDE Plasma 6.3 at mas bago.
    [desktop-unsupported] Hindi sinusuportahan ng iyong desktop ang bagay na ito. Kailangan nito ang GNOME 48 o KDE Plasma 6.3 at mas bago.
    [driver-too-old] Naka-off ang HDR para sa screen na ito, o masyadong luma ang driver ng graphics card. Kailangan nito ang Mesa 25.1 at mas bago, o isang kamakailan mula sa NVIDIA.
   *[off-system] Naka-off ang HDR sa mga setting ng system, sa ilalim ng Displays, o walang HDR ang screen.
}
screens-hdr-peak-label = Pinakamaliwanag na highlight ng screen
screens-hdr-peak-unknown = Hindi alam
screens-hdr-peak-nits = { $peak } nits
screens-hdr-peak-hint = Hindi ito sinasabi ng iyong desktop. Nasa teknikal na data ng screen ito, halimbawa 600 para sa DisplayHDR 600.
screens-hdr-headroom-note = Ang mga highlight ay hanggang { $headroom } beses na mas maliwanag kaysa sa puti. Walang mas maliwanag na highlight ang mga soft proof, thumbnail, at file para sa karaniwang screen.

# The color profile of a screen. { $technical-details } is the raw, untranslated
# diagnostic of the image or operating-system library.
error-screen-color-profile = Hindi magamit ang color profile ng screen: { $technical-details }

# The screen of the second window. Screen names, connectors, and pixel sizes
# are raw values; the app owns only their presentation. { $screen } is the raw
# label of a screen, { $name } and { $connector } its raw name and connector,
# and { $width }/{ $height } raw pixel counts without locale grouping.
screens-second-screen-desktop = Kung saan inilalagay ito ng desktop
screens-second-screen-missing = { $screen }, hindi nakakonekta
screens-second-screen-label = { $name } ({ $connector })
screens-second-screen-size = { $screen }, { $width } × { $height }
screens-second-screen-hint = Pinupuno ng window ang screen na ito kapag bumukas ito
status-second-screen-disconnected = Nadiskonekta ang screen ng ikalawang window

# The second window. The button label reuses library-second-window and the
# empty canvas reuses develop-no-photo-open. The product name in the titles is
# not translated; { $filename } is the raw file name of the open photo, and
# { $technical-details } a raw, untranslated diagnostic. The dash in the titles
# is an en dash with a space on each side, as before.
screens-second-window-button-hint = Ipakita ang larawan sa isang window para sa ibang screen
screens-second-window-title-photo = { $filename } – Lumenark
screens-second-window-title-no-photo = Ikalawang window – Lumenark
error-second-window-update = Nabigong i-update ang ikalawang window: { $technical-details }
screens-second-window-full-screen-hint = Walang frame
screens-second-window-full-screen = Full screen
screens-second-window-leave-full-screen = Lumabas sa full screen

# Pen pressure and the Settings Pen page. { $use } is a stable PressureUse
# key; the services crate keeps only its neutral English name, and the app
# maps the key to this message at its boundary. Device and tablet names stay
# raw.
pen-pressure-use = { $use ->
    [nothing] Wala
    [size] Laki
    [strength] Lakas
   *[both] Laki at lakas
}
pen-pressure-use-hint = Ano ang binabago ng mas malakas na pagpindot sa pen. Mananatili ang mga tapos na stroke.
pen-settings-brush-title = Brush
pen-settings-pressure-changes = Binabago ng presyon
pen-settings-feel = Pakiramdam
pen-settings-feel-soft = Malambot
pen-settings-feel-firm = Matigas
pen-settings-feel-hint = Kung gaano kalakas ka dapat pumindot. Mag-double-click para sa gitna.
pen-settings-smallest-size = Pinakamaliit na laki
pen-settings-smallest-size-hint = Laki ng brush na may napakagaan na presyon
pen-settings-smallest-size-disabled = Hindi binabago ng presyon ang laki
pen-settings-smallest-strength = Pinakamaliit na lakas
pen-settings-smallest-strength-hint = Lakas ng brush na may napakagaan na presyon
pen-settings-smallest-strength-disabled = Hindi binabago ng presyon ang lakas
pen-settings-smooth-strokes = Makinis na mga stroke
pen-settings-smooth-strokes-hint = Pinapantay ang nanginginig na kamay. Susunod ang linya sa pen mamaya.
pen-settings-try-title = Subukan ang pen
pen-settings-second-window-title = Ikalawang window
pen-settings-touch-title = Pindot
pen-settings-fingers-move = Inililipat at pino-zoom ng mga daliri ang larawan
pen-settings-fingers-move-hint = Kung hindi, nagpipinta ang mga ito. Hindi pinapansin ang palad habang may ginagamit na pen.
pen-settings-found-tablets-title = Mga nahanap na tablet
pen-settings-tablet-keys-title = Mga key at dial ng tablet

# The tablets and the current pen state. { $platform } is a stable key:
# windows, macos, or other. Device names are raw. { $capabilities } is a
# stable key of the reported capability set, in the fixed order pressure,
# tilt, eraser. { $button } is a stable PenButton key. The held-button
# messages are complete, so Rust never joins translated fragments; there are
# at most three buttons.
pen-no-tablets-help = { $platform ->
    [windows] Walang nahanap na tablet. Gumagana ang mga pen tulad ng mouse sa Windows; kailangan ng presyon ang "Windows Ink" sa driver ng tablet.
    [macos] Walang nahanap na tablet. Sa macOS, hindi pa mabasa ng Lumenark ang mga pen; gumagana ang mga ito tulad ng mouse.
   *[other] Walang nahanap na tablet. Sa Wayland, dapat suportahan ng desktop ang tablet protocol. Sa X11, gumagana ang mga pen tulad ng mouse. Kung walang ipinapakitang tablet ang desktop sa mga setting nito, maaaring ipakita ng driver ang pen bilang mouse.
}
pen-device-capabilities = { $capabilities ->
    [none] walang iniulat na kakayahan
    [pressure] presyon
    [tilt] tilt
    [eraser] eraser
    [pressure-tilt] presyon, tilt
    [pressure-eraser] presyon, eraser
    [tilt-eraser] tilt, eraser
   *[pressure-tilt-eraser] presyon, tilt, eraser
}
pen-now-label = Pen ngayon:
pen-now-away = malayo
pen-now-tip = dulo
pen-now-eraser = pambura
pen-button-name = { $button ->
    [tip] Dulo
    [lower] Mas mababang button
   *[upper] Mas mataas na button
}
pen-now-buttons-one = ({ $first })
pen-now-buttons-two = ({ $first }, { $second })
pen-now-buttons-three = ({ $first }, { $second }, { $third })

# The field to try the pen. { $percent } is pre-formatted in Rust to preserve
# the legacy display exactly, without locale grouping. { $platform } is a
# stable key: windows, macos, or other.
pen-trial-draw-here = Gumuhit dito. Walang nagbabagong larawan.
pen-trial-clear = Linisin
pen-trial-pressure = Presyon { $percent } %
pen-trial-no-pressure = Walang nahanap na presyon
pen-no-pressure-help = { $platform ->
    [windows] Mouse ito, o pen na walang presyon. Para sa pen, i-on ang "Windows Ink" sa mga setting ng driver ng tablet.
    [macos] Sa macOS, hindi pa mabasa ng Lumenark ang presyon ng mga pen.
   *[other] Mouse ito, o pen na walang presyon. Binabasa ng Lumenark ang presyon sa Wayland, hindi pa sa X11. Kung walang ipinapakitang tablet ang desktop sa mga setting nito, maaaring ipakita ng driver ang pen bilang mouse.
}

# The tablet toolbar of the second window. { $tools } is a stable TabletTools
# key. The repair, undo, redo, and full-screen hints reuse
# develop-tool-repair-help, library-undo, library-redo, and
# screens-second-window-full-screen (same concept and exact English).
pen-tablet-tools = { $tools ->
    [with-pen] Kapag may ginagamit na pen doon
    [always] Palagi
   *[never] Kailanman
}
pen-tablet-move-photo-hint = Ilipat ang larawan
pen-tablet-brush-hint = Ipinta ang mask ng layer
pen-tablet-erase-hint = Burahin sa mask
pen-tablet-slider-size = Laki
pen-tablet-slider-strength = Lakas
pen-tablet-mask-hint = Kulayan ng pula ang mask ng napiling layer

# The second-window settings on the Pen page. Screen names stay raw.
pen-second-window-description = Ipinapakita ang parehong larawan, para sa isang tablet na may screen o anumang iba pa. Dapat palawakin ng desktop ang main screen, hindi i-mirror ito.
pen-second-window-screen = Iskrin
pen-second-window-tools = Mga Tool
pen-second-window-tools-hint = Brush, eraser, at pag-aayos sa ikalawang window
pen-second-window-side-label = Gilid ng mga tool
pen-second-window-side-left = Kaliwa
pen-second-window-side-right = Kanan
pen-second-window-open-with-app = Buksan ito gamit ang app kung nakakonekta ang screen
pen-second-window-open-with-app-disabled = Pumili muna ng screen
pen-second-window-show-pen = Ipakita ang pen sa main window din
pen-second-window-main-follows = Ipinapakita ng main window ang parehong bahagi ng larawan
pen-second-window-main-follows-hint = Ginagawa rin ng pag-zoom at paglipat sa ikalawang window ang pareho sa main
pen-second-window-close = Isara ang ikalawang window
pen-second-window-open = Buksan ang ikalawang window

# The keys and dials of a tablet. Tablet names are raw and stay the
# serialization keys; only their display labels are app-owned. { $use } is a
# stable DialUse key. { $platform } is a stable key: linux or other. { $kind }
# is a stable DialKind key: dial, ring, or strip. { $number } is pre-formatted
# in Rust to preserve the legacy display exactly.
pen-dial-use = { $use ->
    [nothing] Wala
    [brush-size] Laki ng brush
    [brush-strength] Lakas ng brush
    [zoom] Zoom
    [photos] Susunod at nakaraang larawan
   *[history] Redo at undo
}
pen-no-keys-help = { $platform ->
    [linux] Walang iniulat na key o dial ang desktop. Ginagawa nito ito sa Wayland para sa mga tablet na kilala nito, hangga't wala silang ibang gamit sa mga setting nito. Kung nagpapadala ang isang driver ng mga keyboard shortcut para sa mga ito, piliin ang mga ito sa driver, at hanapin o baguhin ang mga ito dito:
   *[other] Sa system na ito, nagpapadala ang driver ng tablet ng mga keyboard shortcut para sa mga key at dial nito. Piliin ang mga ito sa driver, at hanapin o baguhin ang mga ito dito:
}
pen-tablet-keys-shortcuts-button = Mga Shortcut…
pen-tablet-keys-hint = Pindutin ang isang key o iikot ang dial upang mahanap ito dito. Samantala, wala silang ibang ginagawa.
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
pen-key-name = Susi { $number }
pen-key-action-nothing = Wala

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
ai-feature-suggest-keywords = Magmungkahi ng mga keyword
ai-provider-choice = { $provider ->
    [ollama-local] Gamit ang Ollama
    [mistral-cloud] Gamit ang Mistral AI ☁
    [claude-cloud] Gamit ang Anthropic Claude ☁
    [openai-compatible] Gamit ang ibang server (OpenAI-compatible) ☁
   *[other] { $provider }
}
ai-provider-off = Patay
ai-settings-empty-hint = Idinadagdag ang mga iminungkahing keyword gamit ang “Magmungkahi ng mga keyword” sa Aklatan.
ai-introduction-ollama = Ang Ollama ay isang libreng app na nagpapatakbo ng mga AI model sa iyong kompyuter. I-install ito mula sa ollama.com, pagkatapos ay isang model na nakakakita ng mga larawan, tulad ng llava.
ai-introduction-mistral = Kailangan mo ng account sa Mistral AI, isang kompanya sa France, at isang API key mula sa console.mistral.ai. Maaari kang singilin ng Mistral AI para sa bawat larawan.
ai-introduction-anthropic = Kailangan mo ng account sa Anthropic, isang kompanya sa USA, at isang API key mula sa platform.claude.com. Sinisingil ka ng Anthropic para sa bawat larawan. Mas mura nang husto ang model na claude-haiku-5-5 kaysa sa default.
ai-introduction-openai-compatible = OpenAI at maraming iba pang provider, at gayundin ang mga programa para sa iyong sariling kompyuter tulad ng LM Studio. Kailangan ng karamihan sa mga provider ng API key at sinisingil ka para sa bawat larawan.
ai-settings-address = Address
ai-settings-model = Model
ai-settings-endpoint-hint = Tulad ng https://api.openai.com/v1
ai-settings-model-hint = Isang model na nakakakita ng mga larawan
ai-permission-local = Mananatili sa kompyuter na ito ang mga larawan.
ai-permission-remote = ☁ Ipinapadala ang mga larawan sa { $server }
ai-permission-explanation = Kapag humingi ka lamang ng mga keyword, o ng isang assistant na pinapayagan mo sa ibaba. Mga pinaliit na kopya ang mga ito na walang lokasyon at iba pang metadata. Ang provider ang nagpapasya kung gaano katagal nito itinatago ang mga ito.
ai-permission-allow = Payagan ang pagpapadala ng mga larawan doon
ai-permission-assistants = Maaari ring magpadala ng mga larawan doon ang mga assistant
ai-permission-assistants-hint = Para sa mga assistant na ikinonekta mo sa ilalim ng Mga Assistant. Pinipili nila ang mga larawan, at maaaring singilin ka ng provider para sa bawat isa
ai-api-key-label = API key
ai-api-key-temporary = ✔ Itinatago hanggang isara mo ang Lumenark
ai-api-key-keychain = ✔ Nasa keychain ng kompyuter na ito
ai-api-key-remove = Alisin ang key
ai-api-key-save = I-save ang key
ai-check-connection = Suriin ang koneksyon
ai-check-no-photo-hint = Walang ipinapadalang larawan
# Complete health presentation. App-owned health prose is selected by stable
# keys; raw fallback diagnostics, model names, statuses, and installed-model
# lists remain named raw values. The healthy branch owns the check and space.
ai-check-health = { $works-kind ->
    [healthy] { "✔ " }
   *[unavailable] { "" }
}{ $health-kind ->
    [ready] Handa nang gamitin ang model na { $model }
    [reachable-unknown] Maabot ang { $provider }, ngunit hindi sinasabi kung mayroon ito ng { $model }
    [model-missing] Walang model na { $model } ang { $provider }
    [model-cannot-see] Hindi nakakakita ng mga larawan ang model na { $model }
    [ollama-status] Nagbalik ang Ollama ng status na { $status }
    [ollama-missing] Walang model na { $model } ang Ollama. I-install ito gamit ang: ollama pull { $model }{"\u000A"}Mga naka-install na model: { $installed-kind ->
        [none] wala
       *[present] { $installed }
    }
   *[raw] { $technical-details }
}
ai-choose-provider-first = Piliin muna kung paano magmumungkahi ng mga keyword sa mga setting
ai-allow-photos-first = Payagan muna ang pagpapadala ng mga larawan sa provider sa mga setting
ai-no-catalog-open = Walang nakabukas na katalogo
# The problem is rendered from its own stable source on every rebuild.
ai-keywords-provider-error = Hindi maimumungkahi ang mga keyword: { $problem-kind ->
    [none] { "" }
   *[present] { $problem }
}
ai-key-remove-failed = Hindi matanggal ang API key sa keychain: { $kind ->
    [missing] Wala sa kompyuter na ito ang API key. Ilagay muli ito sa mga setting
    [locked] Naka-lock o hindi available ang keychain ng kompyuter na ito
    [not-working] Hindi gumagana ang keychain ng kompyuter na ito
   *[raw] { $technical-details }
}
# Stable app-owned configuration and keychain failures.
ai-config-enter-address = Ilagay muna ang address
ai-config-invalid-address = Hindi ito isang address
ai-config-invalid-endpoint = Hindi isang address ang { $endpoint }
ai-config-enter-model = Ilagay ang pangalan ng isang model na nakakakita ng mga larawan
ai-config-invalid-model = Hindi ito pangalan ng isang model
ai-config-enter-api-key = Ilagay muna ang iyong API key
ai-config-insecure-api-key-address = Dapat magsimula sa https:// ang address, dahil maaaring mabasa ng iba ang API key kung hindi
ai-config-invalid-api-key-characters = Naglalaman ang API key ng mga invalid na karakter
ai-config-provider-not-set-up = Hindi naka-set up ang provider na { $provider }
ai-keychain-missing = Wala sa kompyuter na ito ang API key. Ilagay muli ito sa mga setting
ai-keychain-locked = Naka-lock o hindi available ang keychain ng kompyuter na ito
ai-keychain-not-working = Hindi gumagana ang keychain ng kompyuter na ito
ai-keychain-raw = { $technical-details }
ai-error-no-photo = Walang larawan
# Complete hosted/Ollama operation errors. App-owned wrappers are selected by
# stable operation keys. Provider/reqwest payloads stay raw technical details;
# optional-detail punctuation and all other wording belong to this message.
ai-operation-error = { $kind ->
    [timeout] Hindi sumagot sa oras ang { $server }
    [unreachable] Hindi maabot ang { $server }. Suriin ang address at ang koneksyon sa internet
    [too-much-data] Nagpadala ang { $server } ng masyadong maraming data
    [no-usable-answer] Nagpadala ang { $provider } ng walang magagamit na sagot
    [declined] Tinanggihan ng { $provider } ang larawang ito
    [key-required] Kailangan ng { $provider } ng API key. Ilagay ito sa mga setting
    [key-rejected] Hindi tinatanggap ng { $provider } ang API key. Suriin ito sa mga setting
    [no-credit] Walang credit ang iyong account sa { $provider }{ $detail-kind ->
        [none] { "" }
       *[present] { ": " }{ $technical-details }
    }
    [not-allowed] Hindi pinapayagan ng { $provider } ang bagay na ito gamit ang iyong API key{ $detail-kind ->
        [none] { "" }
       *[present] { ": " }{ $technical-details }
    }
    [model-or-address-wrong] Walang model na { $model } ang { $provider }, o mali ang address{ $detail-kind ->
        [none] { "" }
       *[present] { ": " }{ $technical-details }
    }
    [too-many-requests] Masyadong maraming kahilingan ang natanggap ng { $provider }, o nauubos na ang iyong credit{ $detail-kind ->
        [none] { "" }
       *[present] { ": " }{ $technical-details }
    }
    [moved] Lumipat ang { $provider }. Ilagay ang bagong address nito sa mga setting
    [server-problem] May problema ang { $provider } sa ngayon ({ $status }){ $detail-kind ->
        [none] { "" }
       *[present] { ": " }{ $technical-details }
    }
    [rejected-photo] Tinanggihan ng { $provider } ang larawan ({ $status }){ $detail-kind ->
        [none] { "" }
       *[present] { ": " }{ $technical-details }
    }
    [ollama-health-unreachable] Hindi maabot ang Ollama sa { $endpoint }. I-install ito mula sa ollama.com at simulan ito
    [ollama-health-invalid-response] Invalid na tugon mula sa Ollama: { $technical-details }
    [ollama-generate-unreachable] Nabigong maabot ang Ollama sa { $endpoint }: { $technical-details }. Tumatakbo ba ang `ollama serve`?
    [ollama-model-missing] Error ng Ollama { $status }: { $technical-details }
    [ollama-provider-status] Error ng Ollama { $status }: { $technical-details }
    [ollama-invalid-json] Invalid na JSON mula sa Ollama: { $technical-details }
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
ai-error-unsupported-capability = hindi sinusuportahan ng provider na '{ $provider }' ang kakayahang { $capability ->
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
ai-error-no-keywords = Walang mga keyword ang sagot
ai-error-cancelled = nakansela ang operasyon
ai-error-no-provider = walang nakatalagang provider para sa kakayahang { $capability ->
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
ai-keyword-wait = Maghintay sa iba pang larawan, o ihinto ang paghahanap ng mga keyword
ai-keyword-start = Hinahanap ang mga keyword para sa { $count ->
    [one] { $count } larawan
   *[other] { $count } larawan
} gamit ang { $provider }…
ai-tag-summary = { $tagged-kind ->
    [zero] Walang naidagdag na keyword
   *[nonzero] Idinagdag ang mga keyword sa { $tagged ->
        [one] { $tagged } larawan
       *[other] { $tagged } larawan
    }
}{ $stopped-kind ->
    [stopped] , at nahinto bago natapos ang lahat ng { $total }
   *[running] { "" }
}{ $problem-kind ->
    [none] { "" }
   *[present] . Nabigo ang { $failed ->
        [one] { $failed } larawan
       *[other] { $failed } larawan
    }: { $problem }
}
ai-keyword-progress-hint = Hinahanap ang mga keyword gamit ang { $provider }
ai-keyword-progress-count = { $done } ng { $total }
ai-keyword-cloud-provider = ☁ { $provider }
ai-keyword-cloud-hint = Ipinapadala ang mga larawan sa { $server }

# The assistant audit-log window. Known tool and outcome keys are app-owned;
# unknown tool names and detail payloads stay raw MCP/audit contract data.
assistant-log-window-title = Mga pagbabago ng mga assistant
assistant-log-description = Ang ginawa ng mga assistant sa aklatang ito, ang pinakabago muna. Maaari i-undo sa Develop ang mga edit ng isang larawan.
assistant-log-read-error = Nabigong basahin ang mga pagbabago: { $technical-details }
assistant-log-empty = Wala pang binago ang mga assistant
assistant-log-only-last = Ang huling { $count } lamang ang ipinapakita.
assistant-log-title = { $tool ->
    [rating] Rating
    [color-label] Label ng kulay
    [flag] Flag
    [keywords] Mga Keyword
    [new-folder] Bagong folder
    [custom-fields] Mga Custom na field
    [preset] Preset
    [new-layer] Bagong layer
    [layer] Layer
    [import-started] Sinimulan ang pag-import
    [import-stopped] Nahinto ang pag-import
    [import-ended] Natapos ang pag-import
    [asked-for-keywords] Humingi ng mga keyword
    [ai-keywords] Mga keyword ng AI
    [ai-denoise] Pag-aalis ng ingay ng AI
    [server-settings] Mga Setting ng server
   *[other] { $tool }
}
assistant-log-title-value = { $tool ->
    [rating] Rating: { $value }
    [color-label] Label ng kulay: { $value }
    [flag] Flag: { $value }
    [keywords] Mga Keyword: { $value }
    [new-folder] Bagong folder: { $value }
    [preset] Preset: { $value }
    [new-layer] Bagong layer: { $value }
    [layer] Layer: { $value }
    [import-started] Sinimulan ang pag-import: { $value }
    [import-ended] Natapos ang pag-import: { $value }
    [asked-for-keywords] Humingi ng mga keyword: { $value }
    [ai-keywords] Mga keyword ng AI: { $value }
    [ai-denoise] Pag-aalis ng ingay ng AI: { $value }
   *[other] { $tool }: { $value }
}
assistant-log-outcome = { $outcome ->
    [started] Hindi pa tapos
    [partial] Isang bahagi lamang nito ang gumana
    [error] Nabigo
    [rejected] Tinanggihan, walang nagbago
    [unknown] Nauntol, maaaring may nagbago
   *[other] { $outcome }
}
assistant-log-photos-more = { $count ->
    [one] { $count } larawan o higit pa
   *[other] { $count } larawan o higit pa
}
assistant-log-show = Ipakita
assistant-log-show-hint = Piliin ang mga larawang ito sa Aklatan
assistant-log-disabled-import = Tapusin muna ang pag-import o ang paghahambing
assistant-log-disabled-missing = Wala na ang mga larawang ito sa aklatan
assistant-log-no-photos = Walang mga larawan
assistant-log-details = { $tool}{ "\u000A" }{ $detail }

# Lumenark Hub settings, connection, setup, and recovery. Raw server addresses,
# versions, computer names, dates, codes, and unstructured diagnostics stay raw
# named values. Stable select keys are app-side values, never English text.
hub-settings-title = Lumenark Hub
hub-settings-description = Isang server na ikaw o isang kakilala mo ang nagpapatakbo, para sa mga galerya at nakabahaging proyekto. Gumagana nang buo ang Lumenark nang wala ito.
hub-settings-toggle = Gumamit ng Lumenark Hub
hub-status-waiting = Naghihintay sa Hub…
hub-field-server = Server
hub-field-port = Port
hub-address-https-hint = Kumokonekta ang Lumenark gamit ang HTTPS. Iwanang walang laman ang port kung hindi mo ito alam.
hub-button-connect = Kumonekta
hub-setup-found = ✔ Nahanap ang Hub { $version }. Paano mo gustong ikonekta ang kompyuter na ito?
hub-setup-kind-first = Bago ang Hub
hub-setup-kind-add = May isa pa akong kompyuter
hub-setup-kind-join = Inimbita ako
hub-setup-kind-recover = Nawala ang aking mga kompyuter
hub-setup-desc-first = Nagiging unang kompyuter ito ng Hub. Nakakakuha ka ng recovery code na kailangan mong itago sa isang ligtas na lugar.
hub-setup-desc-add = Buksan ang pahinang ito sa isang kompyuter na nakakonekta na, piliin ang “Magdagdag ng kompyuter”, at ilagay ang code dito. Nakukuha ng kompyuter na ito ang lahat ng iyong karapatan.
hub-setup-desc-join = Ilagay ang code na ibinigay sa iyo ng isang tao para sa kanilang proyekto. Isang beses lamang gumagana ang mga code, at sa loob ng 15 minuto.
hub-setup-desc-recover = Ilagay ang iyong recovery code. Nawawalan ng access ang lahat ng iyong iba pang kompyuter. Isang beses lamang gumagana ang code, at nakakakuha ka ng bago.
hub-field-recovery-code = Code ng pag-recover
hub-field-code = Code
hub-field-computer-name = Pangalan ng kompyuter na ito
hub-field-your-name = Ang iyong pangalan
hub-field-your-name-hint = Nakikita ito ng iba
hub-button-set-up = I-set up ang Hub
hub-button-connect-computer = Ikonekta ang kompyuter na ito
hub-button-join-project = Sumali sa proyekto
hub-button-recover = I-recover ang access
hub-connected-server = Server: { $server }
hub-button-change-server = Baguhin…
hub-status-connected = ✔ Nakakonekta, bersyon { $version }
hub-guest-description = Pagmamay-ari ng ibang tao ang Hub na ito. Maaari kang sumali sa kanilang mga proyekto, ngunit hindi maibahagi ang iyong sariling o mag-publish ng mga galerya.
hub-computers-guest = Ang iyong mga kompyuter na may access:
hub-computers-owner = Mga kompyuter na may access:
hub-computer-since = mula { $date }
hub-computer-this = Ang kompyuter na ito
hub-warning-lost-code = Wala kang recovery code na gumagana, dahil nawala ang sagot ng Hub dito. Gumawa ng bago, upang hindi mawala ang iyong access.
hub-button-add-computer = Magdagdag ng kompyuter
hub-button-add-computer-hint = Para sa ibang tao, magbahagi ng proyekto at imbitahin sila doon
hub-button-new-recovery-code = Bagong recovery code…
hub-button-new-recovery-code-hint = Kung hindi mo mahanap ang iyo, o may iba pang nakakita nito
hub-button-disconnect = Idiskonekta ang kompyuter na ito
hub-button-disconnect-local = Idiskonekta nang hindi sinasabi sa Hub
hub-button-disconnect-local-hint = Tinatanggal ang key sa kompyuter na ito. Naglilista pa rin ang Hub ng kompyuter hanggang sa alisin mo ito sa isa pa
hub-pairing-code-label = Ilagay ang code na ito sa ibang kompyuter:
hub-pairing-code-expiry = Isang beses itong gumagana, at sa loob ng { $minutes } pang minuto.
hub-pairing-code-warning = Para lamang sa iyong sariling mga kompyuter: nakukuha ng sinumang may code na ito ang lahat ng iyong karapatan.
hub-question-remove-title = Alisin ang “{ $name }”?
hub-question-remove-text = Agad-agad nawawalan ito ng access sa Hub. Mananatili dito ang mga larawan at edit nito.
hub-question-disconnect-title = Idiskonekta ang kompyuter na ito?
# The only-kind select owns the conditional sentence and its leading space.
hub-question-disconnect-text = Nawawalan ng access sa Hub ang kompyuter na ito. Mananatili dito ang iyong mga larawan at edit.{ $only-kind ->
    [only] { " " }Ito ang tanging kompyuter na may access, kaya maaari ka lamang makabalik gamit ang recovery code.
   *[other] { "" }
}
hub-question-change-server-title = Baguhin ang server?
hub-question-change-server-text = Kailangan ng ibang server ng sariling setup, at humihinto sa pagsi-sync ang mga nakabahaging proyekto. Pinapanatili ng kompyuter na ito ang access nito sa kasalukuyan. Kung ayaw mo iyon, idiskonekta muna ito.
hub-question-new-recovery-code-title = Gumawa ng bagong recovery code?
hub-question-new-recovery-code-text = Agad-agad humihinto sa paggana ang mayroon ka ngayon. Pinapanatili ng lahat ng kompyuter ang kanilang access.
hub-button-disconnect-confirm = Idiskonekta
hub-button-create-confirm = Gumawa
hub-recovery-code-title = I-save ang iyong recovery code
hub-recovery-code-description = Kung mawawala mo man ang lahat ng iyong kompyuter, ang code na ito ang tanging daan pabalik sa iyong Hub. Hindi na gumagana ang mga nauna. Hindi na ito ipinapakita muli, at hindi ito iniimbak ng Lumenark.
hub-recovery-code-saved-toggle = Na-save ko ang code sa isang ligtas na lugar
hub-button-done = Tapos
hub-status-disconnected = Nadiskonekta ang kompyuter na ito sa Hub
hub-status-disconnected-removal = Nadiskonekta. Alisin din ang kompyuter na ito sa listahan sa isa pa
hub-status-connected-success = Nakakonekta ang kompyuter na ito sa Hub
# Problem wrappers. The inner problem is rendered fresh from its own stable
# source on every display, never cached as a prelocalized fragment.
hub-problem-uncertain-setup = { $problem }. Maaaring gumana pa rin ito, kaya subukan muli
hub-problem-name-not-saved = Hindi nakuha ng Hub ang iyong pangalan. I-save muli ito. { $problem }
hub-problem-key-refused-access-lost = Hindi na tinatanggap ng Hub ang key ng kompyuter na ito. Ikonekta muli ito. Nandito pa rin ang iyong mga larawan at edit

# Structured HubError variants mapped at the app boundary. String payloads are
# classified by their production origin, never by matching English display
# text. Raw payloads stay technical details.
# kind is a stable AddressProblem key; server and host are raw values.
hub-error-address = { $kind ->
    [empty] Ilagay ang address ng server
    [invalid] Hindi address ng server ang “{ $server }”
    [has-credentials] Hindi dapat maglaman ang address ng user name o password
    [has-extra] Ilagay lamang ang server, tulad ng { $host }, walang sumusunod dito
    [needs-https] Kumokonekta lamang ang Lumenark gamit ang HTTPS, dahil maaaring mabasa ng iba sa network ang key kung hindi. Kailangan ng Hub ng certificate
    [invalid-port] Dapat mula 1 hanggang 65535 ang port
   *[other] { $kind }
}
# kind is a stable ConnectionProblem key; server is the raw origin.
hub-error-connection = { $kind ->
    [disconnected] Tinapos ng { $server } ang koneksyon
    [certificate] Hindi pinagkakatiwalaan ng kompyuter na ito ang certificate ng { $server }. I-install ang certificate sa operating system, o suriin ang address
    [timeout] Hindi sumagot sa oras ang { $server }
    [unreachable] Hindi maabot ang { $server }. Suriin ang address at ang koneksyon
   *[raw] { $technical-details }
}
hub-error-not-a-hub = Walang Lumenark Hub sa { $server }. Suriin ang address at ang port
hub-error-hub-is-newer = Masyadong bago ang Hub na ito para sa bersyong ito ng Lumenark. I-update ang Lumenark (Hub { $version })
hub-error-hub-is-older = Masyadong luma ang Hub na ito para sa bersyong ito ng Lumenark. I-update ang Hub (Hub { $version })
hub-error-key-refused = Hindi na tinatanggap ng Hub ang key ng kompyuter na ito. Ikonekta muli ito
hub-error-already-set-up = Naka-set up na ang Hub na ito. Idagdag ang kompyuter na ito gamit ang code mula sa isang nakakonekta
hub-error-invalid-code = Mali ang code, nagamit na, o nag-expire na. Humingi ng bago
hub-error-not-allowed = Wala kang pahintulot na gawin ito. Tanungin ang may-ari ng Hub
hub-error-needs-https = Hindi tumatanggap ang Hub ng mga koneksyon na walang HTTPS
hub-error-busy = Masyadong maraming kahilingan ang natanggap ng Hub. Subukan muli sa { $seconds } segundo
hub-error-not-found = Wala na ang bagay na ito sa Hub
hub-error-access-ended = Wala ka nang access sa proyektong ito
hub-error-not-ready = Wala pa sa Hub ang file
hub-error-too-large = Hindi tumatanggap ang Hub ng mga file na ganito ang laki
hub-error-refused = Hindi magawa ng Hub ang bagay na ito: { $technical-details }
hub-error-hub = May problema ang Hub: { $technical-details }
hub-error-local = { $technical-details }

# App-owned Plugin window and effect chrome. Plugin manifest and parameter
# values are raw named arguments, never text for the catalog to translate.
plugin-settings-hint = Nagdadagdag ang mga plugin ng mga epekto, na ginagamit mo bilang mga layer. Hindi nila mababasa ang iyong mga file o magagamit ang network.
plugin-install = I-install…
plugin-install-hint = Pumili ng .wasm file
plugin-none-installed = Walang naka-install na plugin.
# name is the raw file name; technical-details is the raw file diagnostic.
plugin-file-problem = { $name }: { $technical-details }
# name is the raw manifest name supplied by the plugin.
plugin-status-installed = Na-install ang plugin na “{ $name }”
plugin-status-updated = Na-update ang plugin na “{ $name }”
plugin-effect-menu = Epekto
plugin-effect-menu-empty = Galing ang mga epekto sa mga plugin
# technical-details is the raw effect diagnostic, not a translated fragment.
plugin-effect-warning = Hindi gumagana ang epektong ito: { $technical-details }. Ipinapakita ang larawan nang wala ito. Upang i-export ang larawan, itago ang layer na ito.
# name and id are the raw saved effect name and plugin ID.
plugin-effect-missing = { $name } ({ $id })
plugin-error-change-effect = Nabigong baguhin ang epekto: { $technical-details }
plugin-enabled-hint = Kung maaaring gamitin ang plugin
plugin-remove-confirmation = Ipinapakita ang mga larawang may epektong ito nang wala ito pagkatapos. Maaari lamang i-export ang mga ito kung nakatago ang layer.
plugin-remove-confirm = Alisin ang plugin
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
plugin-file-filter = Mga Plugin
# The raw parameter name passes through unchanged; the slider owns the hint.
plugin-parameter-name = { $name }
# Unstructured app, OS, and task diagnostics remain verbatim technical details.
plugin-error-raw = { $technical-details }
# Structured PluginError kinds. The English text includes the legacy
# ServiceError::Plugin wrapper; payloads remain raw technical details.
plugin-error-not-a-plugin = Hindi magamit ang plugin: hindi ito plugin para sa Lumenark
plugin-error-manifest = Hindi magamit ang plugin: mali ang paglalarawan ng plugin: { $technical-details }
plugin-error-too-new = Hindi magamit ang plugin: kailangan ng plugin ng mas bagong bersyon ng Lumenark
plugin-error-access = Hindi magamit ang plugin: gustong ma-access ng plugin ang isang bagay na hindi pinapayagan ng Lumenark: { $technical-details }
plugin-error-incomplete = Hindi magamit ang plugin: hindi kumpleto ang plugin: { $technical-details }
plugin-error-damaged = Hindi magamit ang plugin: sira ang plugin: { $technical-details }
plugin-error-too-slow = Hindi magamit ang plugin: masyadong tumagal ang plugin
plugin-error-stopped = Hindi magamit ang plugin: huminto ang plugin na may error: { $technical-details }
