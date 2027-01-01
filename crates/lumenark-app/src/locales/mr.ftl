# lumenark: tag = mr
# lumenark: autonym = मराठी
# lumenark: script = Deva
# lumenark: direction = ltr
# lumenark: origin = ai-assisted
# lumenark: review = unreviewed
# lumenark: technical = validated

# The main window title. The product name is not translated.
main-window-title = Lumenark

# The main window title of a development build, which uses its own catalog and
# settings. The suffix tells development builds apart.
main-window-title-development = Lumenark (डेव्हलपमेंट)

# The title of the app-owned startup error dialog. Native buttons and window
# chrome follow the operating system, not this catalog.
startup-error-title = Lumenark

# The message wrapper of the app-owned startup error dialog.
# { $technical-details } is the raw, untranslated diagnostic of the operating
# system or a library. It is identified as technical details and is never
# claimed as translated.
startup-error-description = Lumenark बंद करावे लागले: { $technical-details }

# Application shell and status foundation. Product names, credit names,
# license identifiers, URLs, paths, and raw diagnostics are not translated.
status-ready = तयार
# { $technical-details } is why the graphics card cannot be used.
status-uses-cpu = हळुवार CPU रेंडरर वापरत आहे ({ $technical-details })
status-without-effect = “{ $name }” प्रभाव वापरता येत नाही: { $technical-details }
error-folder-open = फोल्डर उघडता आले नाही: { $technical-details }
status-with-technical-details = { $status } — { $technical-details }
app-version = आवृत्ती { $version }
settings-label = सेटिंग्ज
shortcut-hint = { $action } ({ $shortcut })
menu-settings = सेटिंग्ज…
menu-plugins = प्लगइन…
menu-galleries = गॅलरी…
menu-shared-projects = सामायिक प्रकल्प…
menu-import-history = आयात इतिहास…
menu-assistant-changes = सहाय्यकांनी केलेले बदल…
menu-catalog-backup = कॅटलॉग बॅकअप…
menu-about = बद्दल…
menu-exit = बाहेर पडा
menu-tooltip = मेनू
module-library = लायब्ररी
module-develop = डेव्हलप
module-export = निर्यात
module-print = मुद्रण
module-export-hint-library = आधी निर्यात करण्यासाठी फोटो निवडा
module-export-hint-photo = आधी फोटो उघडा
about-title = Lumenark बद्दल
about-credits = श्रेय
about-license = परवाना:
about-home-page = मुख्यपृष्ठ
device-lost-saved = ग्राफिक्स कार्डने प्रतिसाद देणे थांबवले, आणि Lumenark बंद करावे लागेल. तुमचे संपादन जतन केले आहे. कृपया Lumenark पुन्हा सुरू करा.
device-lost-unsaved = ग्राफिक्स कार्डने प्रतिसाद देणे थांबवले, आणि Lumenark बंद करावे लागेल. तुमचे नवीनतम संपादन जतन करता आले नाही. कृपया Lumenark पुन्हा सुरू करा.
exit-save-error = तुमचे नवीनतम संपादन जतन करता आले नाही: { $technical-details }
status-photo-count = { $count ->
    [one] { $count } फोटो
   *[other] { $count } फोटो
}
status-video-opened = व्हिडिओ डीफॉल्ट प्लेयरमध्ये उघडला आहे
error-video-play = व्हिडिओ प्ले करता आला नाही: { $technical-details }
error-thumbnail-create = थंबनेल तयार करता आले नाही: { $technical-details }
error-catalog-read = कॅटलॉग वाचता आला नाही: { $technical-details }
status-other-edits = { $author } ने हा फोटोही संपादित केला आहे. ते संपादन इतिहासात आहेत
status-other-edits-assistant = एका सहाय्यकाने हा फोटोही संपादित केला आहे. ते संपादन इतिहासात आहेत
status-edits-saved-again = संपादन पुन्हा जतन केले आहे
error-edits-save-retry = संपादन जतन करता आले नाही, पुन्हा प्रयत्न करत आहे: { $technical-details }
status-shared-photo-read-only = तुम्ही सामायिक प्रकल्पाचा हा फोटो संपादित करू शकत नाही. तो संपादित करण्यासाठी व्हर्च्युअल प्रत तयार करा
error-edits-read = संपादन वाचता आले नाही: { $technical-details }
error-soft-proof = सॉफ्ट प्रूफ बंद आहे: { $technical-details }

# A damaged library. Paths and raw diagnostics are values.
recovery-checking = लायब्ररी तपासत आहे…
recovery-repairing = लायब्ररी दुरुस्त करत आहे. याला काही मिनिटे लागू शकतात…
recovery-replacing = लायब्ररी उघडत आहे…
# { $kind } is a stable structured-kind key from BackupErrorInfo. The raw
# branch is an unstructured diagnostic and remains verbatim technical details.
# Every branch keeps the legacy "Details: " wrapper byte-identical.
recovery-reason = { $kind ->
    [restore-from-itself] Details: ही फाइल स्वतः कॅटलॉग आहे. बॅकअप निवडा
    [backup-missing] Details: बॅकअप गायब झाला: { $path }
    [damaged-copy] Details: प्रत मूळ फाइलपेक्षा वेगळी आहे
    [catalog-unsupported-version] Details: कॅटलॉग स्कीमा आवृत्ती { $found } समर्थित आवृत्ती { $supported } पेक्षा नवी आहे
    [catalog-not-found] Details: कॅटलॉग येथे आढळला नाही: { $path }
    [catalog-in-use] Details: कॅटलॉग वापरात आहे
    [catalog-damaged] Details: कॅटलॉग खराब झाला आहे: { $technical-details }
   *[raw] Details: { $technical-details }
}
recovery-damaged-title = तुमची लायब्ररी खराब झाली आहे
recovery-damaged-text = तुमची लायब्ररी आणि संपादन असलेल्या फाइलचा काही भाग वाचता येत नाही. तुमच्या फोटोंवर परिणाम झालेला नाही. Lumenark ती दुरुस्त करण्याचा प्रयत्न करू शकते, आणि खराब फाइल जतन करते.
recovery-damaged-open = तुम्ही दुरुस्तीशिवाय पुढे जाऊ शकता, पण फोटो गहाळ होऊ शकतात, नुकसान वाढू शकते, आणि आता तुम्ही जे बदलता ते हरवू शकते.
recovery-wait = ती दुरुस्त करण्यासाठी, आयात, निर्यात आणि इतर कार्ये संपेपर्यंत थांबा.
recovery-repair = दुरुस्त करण्याचा प्रयत्न करा
recovery-show-backups = बॅकअप दाखवा…
recovery-not-now = आता नको
recovery-close = Lumenark बंद करा
recovery-try-again = पुन्हा प्रयत्न करा
recovery-incomplete-title = लायब्ररी फक्त अंशतः दुरुस्त होऊ शकते
recovery-saved-photos = { $count ->
    [one] { $count } फोटो वाचवता येऊ शकतो.
   *[other] { $count } फोटो वाचवता येऊ शकतात.
}
recovery-lost-photos = { $count ->
    [one] लायब्ररीतून किमान { $count } फोटो हरवला आहे. त्याची फाइल प्रभावित नाही, आणि तुम्ही ती पुन्हा आयात करू शकता.
   *[other] लायब्ररीतून किमान { $count } फोटो हरवले आहेत. त्यांच्या फाइल्स प्रभावित नाहीत, आणि तुम्ही त्या पुन्हा आयात करू शकता.
}
recovery-lost-edits = { $count ->
    [one] { $count } फोटो मागील संपादनावर परत जातो, किंवा त्याला कोणतेही संपादन नाही.
   *[other] { $count } फोटो मागील संपादनावर परत जातात, किंवा त्यांना कोणतेही संपादन नाही.
}
recovery-lost-others = { $count ->
    [one] किमान { $count } इतर नोंद हरवली आहे, जसे की इतिहासाचा टप्पा, फोल्डर, किंवा कीवर्ड.
   *[other] किमान { $count } इतर नोंदी हरवल्या आहेत, जसे की इतिहासाचे टप्पे, फोल्डर्स, किंवा कीवर्ड्स.
}
recovery-left-projects = सामायिक प्रकल्प डिस्कनेक्ट केले आहेत, जेणेकरून इतरांसाठी काहीही काढले जाणार नाही. तुम्ही पुन्हा सामील होऊ शकता.
recovery-lost-files = हरवलेल्या फोटोंच्या फाइल्स
recovery-copy-files = प्रत यादी
recovery-backup = नवीनतम चांगला बॅकअप { $time } चा आहे, ज्यात { $count ->
    [one] { $count } फोटो आहे.
   *[other] { $count } फोटो आहेत.
}
recovery-no-backup = बॅकअप फोल्डरमध्ये कोणताही चांगला बॅकअप नाही.
recovery-kept = खराब फाइल जतन केली जाते, तुम्ही काहीही निवडले तरी.
recovery-use-repaired = दुरुस्त केलेली लायब्ररी वापरा
recovery-restore = हा बॅकअप पुनर्संचयित करा
recovery-failed-title = लायब्ररी दुरुस्त करता येत नाही
recovery-empty = रिकाम्या लायब्ररीने सुरू करा…
recovery-empty-title = रिकाम्या लायब्ररीने सुरू करायचे?
recovery-empty-text = फोटो जिथे आहेत तिथेच राहतात, आणि तुम्ही ते पुन्हा आयात करू शकता. नवीन लायब्ररीमध्ये तुमचे संपादन, रेटिंग, फोल्डर्स आणि कीवर्ड्स नाहीत. खराब फाइल जतन केली जाते.
recovery-empty-accept = रिकामे सुरू करा
recovery-status-repaired = लायब्ररी दुरुस्त झाली आहे, आणि कोणतेही नुकसान आढळले नाही. त्यात { $count ->
    [one] { $count } फोटो आहे.
   *[other] { $count } फोटो आहेत.
} खराब फाइल { $path } म्हणून जतन केली आहे
recovery-status-replaced = लायब्ररी तयार आहे. खराब फाइल { $path } म्हणून जतन केली आहे

# Settings window, language selector, and literals owned by settings/window.rs.
# Text inside child settings pages is migrated with those pages.
settings-window-title = सेटिंग्ज
settings-page-general = सामान्य
settings-page-appearance = स्वरूप
settings-page-import = आयात
settings-page-metadata = मेटाडेटा
settings-page-collaboration = सहयोग
settings-page-color = स्क्रीन आणि मुद्रण
settings-page-pen = पेन आणि टॅबलेट
settings-page-export = निर्यात
settings-page-codecs = कोडेक

# Codec settings. Provider/library names and versions stay raw at call sites.
# Availability and operation use stable domain keys.
codec-availability = { $status ->
    [built-in] अंगभूत
    [installed] स्थापित
    [fallback] सुसंगतता फॉलबॅक
    [not-offered] ऑफर केलेले नाही
   *[missing] गहाळ
}
codec-operation = { $operation ->
    [opening] उघडत आहे
   *[exporting] निर्यात करत आहे
}
codec-provider-built-in = अंगभूत
codec-provider-original-file-copy = मूळ फाइलची प्रत
# { $provider } is a raw technical library name, never translated.
codec-provider-bundled = बंडल केलेले { $provider }
# This registry hint was historically the same bytes on every OS. Do not
# substitute the Library's intentionally OS-specific HEIC guidance.
codec-missing-heic-registry = HEIC फोटोंना HEVC साठी डिकोडरसह libheif ची आवश्यकता आहे. Fedora वर, RPM Fusion मधून libheif-freeworld स्थापित करा; Ubuntu आणि Debian वर, libheif1 आणि libheif-plugin-libde265. नंतर अॅप पुन्हा सुरू करा
# Known non-missing capability details. Missing guidance reuses the shared
# LibraryMissingCodec messages and their stable MissingCodecKind mapping.
codec-detail = { $detail ->
    [always-available] नेहमीच उपलब्ध
    [installed] स्थापित
    [jxl-installed] स्थापित. अॅनिमेशन, CMYK आणि स्पॉट रंग समर्थित नाहीत
    [avif-installed] स्थापित. 10-बिट HDR निर्यात बंडल केलेला एनकोडर वापरते
    [avif-fallback] सुसंगतता फॉलबॅक: सिस्टम AV1 एनकोडर आढळला नाही. 10-बिट HDR निर्यात नेहमी बंडल केलेला एनकोडर वापरते
    [dng-copy] DNG निर्यात मूळ फाइलची प्रत करते
    [not-offered] ही क्रिया ऑफर केली जात नाही
    [jxl-export-not-offered] JPEG XL निर्यात ऑफर केली जात नाही
    [heic-export-not-offered] HEIC निर्यात ऑफर केली जात नाही
    [raw-export-not-offered] RAW निर्यात ऑफर केली जात नाही; JPEG, PNG, TIFF, WebP किंवा AVIF मध्ये निर्यात करा
    [video-opening-not-offered] व्हिडिओ फोटोंच्या शेजारी ठेवले जातात; इतर प्रोग्राम ते प्ले करतात
   *[video-export-not-offered] व्हिडिओ निर्यात ऑफर केली जात नाही
}
codec-format-video = व्हिडिओ
# The legacy English description contains literal backslash-n sequences, not
# newline characters. The Fluent string literals preserve those exact bytes.
codec-settings-description = JPEG, PNG, TIFF आणि RAW फोटो अंगभूत आहेत. HEIC, AVIF, WebP आणि JPEG XL या संगणकावर स्थापित कोडेक लायब्ररी वापरतात, त्यामुळे काय उघडते हे काय स्थापित आहे यावर अवलंबून आहे. Apple ProRAW चा स्वतःचा JPEG XL डिकोडर Lumenark मध्ये आहे आणि त्याला libjxl ची आवश्यकता नाही. कोडेक स्थापित केल्यानंतर, Rescan दाबा.
codec-settings-rescan = पुन्हा स्कॅन करा
codec-settings-rescan-hint = कोडेक लायब्ररी पुन्हा लोड करा, उदाहरणार्थ एक स्थापित केल्यानंतर
codec-settings-rescan-status = कोडेक लायब्ररी पुन्हा स्कॅन केल्या गेल्या
codec-settings-format-header = फॉरमॅट
codec-settings-operation-header = क्रिया
codec-settings-status-header = स्थिती
codec-settings-provider-header = प्रदाता आणि मार्गदर्शन
settings-page-backup = बॅकअप
settings-page-ai = AI
settings-page-plugins = प्लगइन
settings-page-shortcuts = शॉर्टकट
settings-metadata-creator = निर्माता आणि कॉपीराइट
settings-metadata-custom-fields = कस्टम फील्ड
settings-metadata-custom-templates = कस्टम फील्डसाठी टेम्पलेट
settings-metadata-sidecars = XMP साइडकार
settings-color-screen = स्क्रीनचे रंग
settings-color-hdr = उच्च डायनॅमिक रेंज
settings-color-soft-proof = सॉफ्ट प्रूफ
settings-export-defaults-hint = हे निर्यात मधील समान निवडी आहेत. प्रीसेटशिवाय निर्यात केलेल्या प्रत्येक फोटोंसाठी त्या वापरल्या जातात.
language-title = भाषा
language-system-default = सिस्टम डीफॉल्ट
catalog-label-source = { $autonym } · स्रोत
catalog-label-ai-draft = { $autonym } · AI मसुदा
catalog-label-ai-assisted-reviewed = { $autonym } · AI-सहाय्यित · पुनरावलोकन केलेले
catalog-label-unreviewed = { $autonym } · पुनरावलोकन न केलेले
catalog-label-reviewed = { $autonym } · पुनरावलोकन केलेले
language-catalog-not-loaded = “{ $requested }” कॅटलॉग लोड करता आला नाही.
language-explicit-fallback = “{ $requested }” उपलब्ध नाही; { $active-name } ({ $active-tag }) वापरत आहे.
language-explicit-matched = “{ $requested }” ला { $active-name } ({ $active-tag }) जुळते.
language-system-fallback = कोणत्याही सिस्टम भाषेला स्थापित कॅटलॉग जुळत नाही; { $active-name } ({ $active-tag }) वापरत आहे.
# The button opens the folder where users put language files.
language-open-folder = भाषा फोल्डर उघडा
language-open-folder-hint = भाषा जोडण्यासाठी किंवा दुरुस्त करण्यासाठी या फोल्डरमध्ये भाषा फाइल्स (.ftl) ठेवा, नंतर भाषा पुन्हा निवडा
language-progress = { $total } पैकी { $translated } मजकूर अनुवादित आहेत. इतरांसाठी इंग्रजी वापरले जाते.
# { $file } is the name of a language file, and { $technical-details } the untranslated reason.
language-file-broken = “{ $file }” वापरता येत नाही: { $technical-details }
language-file-says-english = “{ $file }” अजूनही म्हणते की ते इंग्रजी आहे. “# lumenark:” ने सुरू होणाऱ्या त्याच्या वरच्या ओळी बदला
language-file-right-to-left = “{ $file }” वापरता येत नाही: Lumenark अद्याप उजवीकडून डावीकडे मजकूर दाखवू शकत नाही
language-file-outdated = { $count ->
    [one] “{ $file }” मध्ये 1 मजकूर आहे जो Lumenark च्या या आवृत्तीशी जुळत नाही. त्यासाठी इंग्रजी वापरले जाते.
   *[other] “{ $file }” मध्ये { $count } मजकूर आहेत जे Lumenark च्या या आवृत्तीशी जुळत नाहीत. त्यांच्यासाठी इंग्रजी वापरले जाते.
}
language-system-effective = प्रभावी भाषा: { $active-name } ({ $active-tag }).
settings-profiles-title = सेटिंग्ज प्रोफाइल
settings-profiles-description = सेटिंग्जचे वेगवेगळे संच, उदाहरणार्थ घरासाठी आणि स्टुडिओसाठी.
settings-start-with = यापासून सुरू करा
settings-show-filmstrip = फोटोंच्या खाली फिल्मस्ट्रिप दाखवा
settings-read-ahead = पुढील आणि मागील फोटो आधीच वाचा
settings-read-ahead-hint = ते जलद उघडतात, पण 1 GB पर्यंत मेमरी लागतात
settings-histogram = हिस्टोग्राम
histogram-brightness = प्रकाश
settings-show-photo-map = स्थान असलेल्या फोटोंसाठी नकाशा दाखवा
settings-map-privacy = नकाशा OpenStreetMap कडून येतो, जो तुम्ही कोणते क्षेत्र पाहता हे पाहू शकतो. नकाशाशिवाय, Lumenark त्याच्याशी संपर्क साधत नाही, आणि तरीही निर्देशांक आणि ठिकाण दाखवते.
settings-restore-panel-layout = पॅनेल लेआउट पुनर्संचयित करा
settings-restore-panel-layout-hint = फोटोंच्या बाजूचे पॅनेल पहिल्यासारख्या ठिकाणी परत ठेवा
status-panels-restored = पॅनेल त्यांच्या पहिल्या ठिकाणी परत आले आहेत
settings-interface-title = इंटरफेस
settings-reset-interface = इंटरफेस रीसेट करा…
settings-reset-interface-hint = तुम्ही Lumenark पहिल्यांदा सुरू केले तेव्हा ते जसे दिसत होते तसे परत जा
settings-reset-confirmation = हे थीम, मजकूर आकार, पॅनेल आणि त्यांचे आकार, फिल्मस्ट्रिप, हिस्टोग्राम, थंबनेलचा आकार, Lumenark कशापासून सुरू होते, आणि भाषा सिस्टम डीफॉल्टवर रीसेट करते. तुम्ही जतन न केलेले थीम बदल हरवतात.
settings-reset-preserved = फोटो, संपादन, जतन केलेल्या थीम, सेटिंग्ज प्रोफाइल, शॉर्टकट आणि इतर सर्व सेटिंग्ज राहतात.
settings-reset-confirm = रीसेट करा
dialog-cancel = रद्द करा
status-interface-reset = इंटरफेस पहिल्यासारखे दिसते
settings-import-description = तुम्ही फोटो आयात करता तेव्हा काय सुचवले जाते. तुम्ही ते प्रत्येक वेळी बदलू शकता.
settings-import-photos = फोटो आयात करा
settings-new-raw = नवीन RAW फोटो
settings-sharpen-new-raw = शार्पनिंग आणि नॉइज रिडक्शनने सुरू करा
settings-sharpen-new-raw-hint = कॅमेरे त्यांच्या JPEG फोटोंसाठी हेच करतात. नॉइज रिडक्शन ISO मूल्यावर अवलंबून असते. लायब्ररीत आधीच असलेले फोटो बदलत नाहीत.
settings-correct-lens-new-raw = दुरुस्त केलेल्या लेन्सने सुरू करा
settings-correct-lens-new-raw-hint = लेन्स डेटाबेस, किंवा कॅमेऱ्याने फोटोत साठवलेले वापरते. लायब्ररीत आधीच असलेले फोटो बदलत नाहीत.
settings-watched-folder = पाहिलेले फोल्डर
settings-files = फाइल्स
settings-tethered-sessions = टेथर्ड सेशन्स

# Settings profiles. Profile names, setting names, paths, and missing-item
# diagnostics are values, not translated fragments.
profile-save-as-menu = प्रोफाइल म्हणून जतन करा…
profile-none = काहीही नाही
profile-selected-changed = { $name } (बदललेले)
profile-no-profiles = अद्याप कोणतेही प्रोफाइल नाही
profile-save-as = असे जतन करा…
profile-save-as-hint = सर्व सेटिंग्ज आणि पॅनेलचे लेआउट एका नावाखाली जतन करा
profile-import = आयात करा…
profile-import-hint = फाइलमधून प्रोफाइल जोडा, आणि ते वापरा
profile-undo-switch = स्विच पूर्ववत करा
profile-undo-switch-hint = आधीच्या सेटिंग्ज परत मिळवा
profile-always-start = नेहमी या प्रोफाइलने सुरू करा
profile-always-start-hint = तुम्ही प्रोफाइल अपडेट केल्यास सेटिंग्जचे बदल तेव्हाच जतन केले जातात
profile-name-hint = नाव
profile-rename = नाव बदला
profile-rename-menu = नाव बदला…
profile-replace = बदला
profile-save = जतन करा
status-profile-previous-restored = मागील सेटिंग्ज परत आल्या आहेत
status-profile-renamed = प्रोफाइलचे नाव “{ $name }” ठेवले
status-profile-deleted = प्रोफाइल “{ $name }” हटवले
status-profile-start-with = Lumenark “{ $name }” प्रोफाइलने सुरू होते
status-profile-start-last = Lumenark शेवटच्या सेटिंग्जने सुरू होते
error-profile-use = प्रोफाइल वापरता आले नाही: { $technical-details }
profile-rejected-settings = Lumenark ची ही आवृत्ती वापरू शकत नाही: { $names }
error-profile-save = प्रोफाइल जतन करता आले नाही: { $technical-details }
status-profile-applied = “{ $name }” च्या सेटिंग्ज वापरल्या जात आहेत
status-profile-saved = प्रोफाइल “{ $name }” जतन केले
error-profiles-save = प्रोफाइल्स जतन करता आले नाहीत: { $technical-details }
status-profile-exported = { $path } वर निर्यात केले
error-profile-export = प्रोफाइल निर्यात करता आले नाही: { $technical-details }
error-profile-import = प्रोफाइल आयात करता आले नाही: { $technical-details }
status-profile-imported = प्रोफाइल “{ $name }” आयात केले
profile-import-missing-header = या संगणकावर नाही, त्यामुळे तुमची स्वतःची सेटिंग राहते:
# Settings-profile import missing-path problems. { $kind } is the stable
# MissingPathKind key selecting the branch; { $path } is the raw user path,
# never translated. Each branch renders "{label}: { $path }" byte-identical
# to the previous services Display format.
profile-import-missing-path = { $kind ->
    [screen-profile] स्क्रीनचा रंग प्रोफाइल: { $path }
    [soft-proof-profile] सॉफ्ट प्रूफिंगसाठी प्रोफाइल: { $path }
    [export-color-profile] निर्यातसाठी रंग प्रोफाइल: { $path }
    [export-folder] निर्यातसाठी फोल्डर: { $path }
    [import-folder] आयातीसाठी फोल्डर: { $path }
    [watched-folder] पाहिलेले फोल्डर: { $path }
    [watched-destination] पाहिलेल्या फोल्डरच्या फोटोंसाठी फोल्डर: { $path }
    [tether-folder] टेथरिंगसाठी फोल्डर: { $path }
   *[profile-import-missing-path-raw] { $path }
}
profile-update = अपडेट करा
profile-update-hint = सध्याच्या सेटिंग्ज “{ $name }” मध्ये जतन करा
profile-update-disabled-hint = सेटिंग्ज प्रोफाइलमधील सारख्याच आहेत
profile-more = अधिक
profile-export-menu = निर्यात करा…
profile-export-hint = ते दुसऱ्या संगणकासाठी फाइल म्हणून जतन करा. त्यात तुमचे निर्माता आणि कॉपीराइट मजकूर, आणि फोल्डर्सची नावे आहेत, पण बॅकअपसाठी सेटिंग्ज नाहीत
profile-delete = हटवा
profile-delete-hint = सध्याच्या सेटिंग्ज जशा आहेत तशाच राहतात
profile-file-filter = सेटिंग्ज प्रोफाइल

# Common black-point, soft-proof, and watermark controls. ICC/RGB/CMYK and
# "version 4" are technical tokens. Enum keys are stable app-side values.
settings-black-point-compensation = ब्लॅक पॉइंट कॉम्पेन्सेशन
settings-black-point-compensation-hint = सावल्या थोड्या हलक्या करते, कारण कोणतेही मुद्रण स्क्रीनइतके गडद नसते. त्याशिवाय, खूप गडद सावल्यांमधील तपशील हरवतात. नवीन प्रोफाइलच्या (आवृत्ती 4) परसेप्च्युअल टेबल्स नेहमीच हे करतात.
settings-soft-proof-enabled = फोटो मुद्रित झाल्यासारखा दिसेल तसे दाखवा
settings-soft-proof-no-profile = प्रोफाइल: कोणतेही प्रोफाइल नाही
settings-soft-proof-profile = प्रोफाइल: { $file-name }
settings-soft-proof-profile-hint = प्रिंटर आणि کاغذचा ICC प्रोफाइल, RGB किंवा CMYK साठी
file-filter-color-profiles = रंग प्रोफाइल
settings-soft-proof-intent = इंटेंट
rendering-intent = { $intent ->
   *[perceptual] परसेप्च्युअल
    [relative-colorimetric] रिलेटिव्ह कलरीमेट्रिक
}
settings-gamut-warning = गॅम्यट चेतावनी
settings-gamut-warning-hint = प्रिंटर पुनरुत्पादित करू शकत नाही असे रंग हायलाइट करा.
settings-watermark-enabled = निर्यातीवर वॉटरमार्क
settings-watermark-enabled-hint = प्रत्येक निर्यातीवर लागू. प्रकल्प वॉटरमार्क याला अधिलिखित करतो.
settings-watermark-text = मजकूर
settings-watermark-position = स्थान
settings-watermark-size = आकार
settings-watermark-size-value = रुंदीच्या { $scale }
settings-watermark-opacity = अपारदर्शकता
settings-watermark-color = रंग
watermark-position = { $position ->
   *[top-center] वर मध्य
    [top-left] वर डावीकडे
    [top-right] वर उजवीकडे
    [center-left] मध्य डावीकडे
    [center] मध्य
    [center-right] मध्य उजवीकडे
    [bottom-left] खाली डावीकडे
    [bottom-center] खाली मध्य
    [bottom-right] खाली उजवीकडे
}
watermark-color = { $color ->
   *[white] पांढरा
    [black] काळा
}

# Assistant and before/after compare feedback. Zero uses a separate complete
# message because English plural rules have no numeric zero category.
status-assistant-changed-library = एका सहाय्यकाने लायब्ररी बदलली
status-assistant-changed = { $count ->
    [one] एका सहाय्यकाने एक फोटो बदलला
   *[other] एका सहाय्यकाने { $count } फोटो बदलले
}
status-assistant-edited-photo = { $author } ने हा फोटो संपादित केला. तुम्ही तो पूर्ववत करू शकता
status-assistant-edited-photo-default = एका सहाय्यकाने हा फोटो संपादित केला. तुम्ही तो पूर्ववत करू शकता
error-assistant-read-edits = दुसरीकडे केलेले संपादन वाचता आले नाही: { $technical-details }
error-edited-elsewhere = फोटो त्याच वेळी दुसरीकडे संपादित केला गेला
settings-assistants-title = सहाय्यक
settings-assistants-description = MCP सह सहाय्यक, जसे Claude, फोटो आयात करू शकतात, तुमची लायब्ररी शोधू शकतात, आणि फोटोंना रेटिंग आणि संपादन करू शकतात. Lumenark उघडलेले असतानाही हे कार्य करते.
settings-assistants-allow-changes = बदलांना परवानगी द्या
settings-assistants-allow-changes-hint = सहाय्यक कधीही फोटो हटवू शकत नाहीत किंवा मूळ फाइल्स बदलू शकत नाहीत
settings-assistants-install-instructions = हे तुमच्या सहाय्यकाच्या MCP सेटिंग्जमध्ये जोडा, आणि ते पुन्हा सुरू करा:
action-copy = प्रत करा
status-assistant-settings-copied = तुमच्या सहाय्यकासाठी सेटिंग्ज प्रत केल्या
settings-assistants-privacy = सहाय्यक जे पाहतात ते त्यांच्या प्रदात्याला पाठवू शकतात, फोटोंच्या प्रिव्ह्यूसह.
settings-assistants-show-changes-hint = या लायब्ररीमध्ये सहाय्यकांनी काय केले
settings-assistants-show-changes = बदल दाखवा…
status-compare-on = आधी/नंतर तुलना चालू — विभाजक ड्रॅग करा
status-compare-off = आधी/नंतर तुलना बंद

# Opening photos and reports. Paths, filenames, preset names, author/field
# names, and raw diagnostics are values. Report keys are stable app values.
file-filter-photos = फोटो
error-open-photo = फोटो उघडता आला नाही: { $technical-details }
status-opening-photo = { $path } उघडत आहे…
status-needs-original = याला मूळची आवश्यकता आहे, जे दुसऱ्या संगणकावर आहे आणि येथे अद्याप नाही
error-open-image = इमेज उघडता आली नाही: { $technical-details }
status-photo-loaded = लोड केले: { $filename } ({ $width }x{ $height })
status-photo-loaded-foreign-edits = लोड केले: { $filename } ({ $width }x{ $height }). परकीय संपादन आढळली: { $fields }. सुसंगत असताना समर्थित जागतिक फील्ड आयात केली जातात
opening-report-title = { $report-kind ->
   *[develop] { $filename } साठी डेव्हलप सुसंगतता
    [combined] { $filename } साठी आयात अहवाल
    [comments] { $filename } साठी टिप्पणी आयात समस्या
}
status-project-preset-applied = प्रकल्प प्रीसेट "{ $preset-name }" लागू केला
error-open-compare-photo = तुलना फोटो उघडता आला नाही: { $technical-details }
dialog-edits-save-confirm = तुमचे नवीनतम संपादन जतन करता आले नाही: { $technical-details }{ "\u000A\u000A" }पुढे जा आणि ते हरवा?
error-file-missing = फाइल गहाळ आहे, किंवा तिची ड्राइव्ह कनेक्टलेली नाही: { $path }
error-photo-missing = फोटो गहाळ आहे, किंवा त्याची ड्राइव्ह कनेक्टलेली नाही
error-file-changed = आयातीपूर्वी फाइल दुसऱ्या प्रोग्रामने बदलली होती: { $path }
error-project-folder-not-found = प्रकल्प “{ $project }” चा डिस्कवरील फोल्डर आढळला नाही: { $path }. त्याची ड्राइव्ह कनेक्ट करा, किंवा प्रकल्प सेटिंग्जमध्ये दुसरा फोल्डर निवडा
error-image-not-in-catalog = फोटो कॅटलॉगमध्ये नाही: { $image }

# Structured service errors: file operations, backup, destination, camera, and
# import/job state. Paths, camera names, and version numbers are values.
error-backup-missing = बॅकअप गायब झाला: { $path }
error-restore-from-itself = ही फाइल स्वतः कॅटलॉग आहे. बॅकअप निवडा
error-damaged-copy = प्रत मूळ फाइलपेक्षा वेगळी आहे
error-would-overwrite-original = मूळ इमेज अधिलिखित करण्यास नकार: { $path }
error-destination-exists = गंतव्य फाइल आधीच अस्तित्वात आहे: { $path }
error-destination-required = कॅमेरा किंवा मेमरी कार्डवरील फोटो फोल्डरमध्ये प्रत केले पाहिजेत
error-folder-missing = हे फोल्डर अस्तित्वात नाही: { $path }
error-source-missing = स्रोत फोल्डर गहाळ आहे, किंवा त्याची ड्राइव्ह कनेक्टलेली नाही: { $path }
error-destination-missing = गंतव्य फोल्डर गहाळ आहे, किंवा त्याची ड्राइव्ह कनेक्टलेली नाही: { $path }
error-copy-changed = लायब्ररीमध्ये हा फोटो आहे, पण त्याची फाइल गहाळ आहे किंवा बदलली होती: { $path }
error-camera-locked = कॅमेरा कोणतेही फोटो दाखवत नाही. ते अनलॉक करा, आणि विचारल्यास फाइल्सना प्रवेश द्या
error-camera-in-use = दुसरा प्रोग्राम कॅमेरा वापरत आहे. त्याचे फोटो दाखवणारे प्रोग्राम बंद करा, नंतर ते पुन्हा कनेक्ट करा
error-camera-not-allowed = सिस्टम कॅमेराला प्रवेश देत नाही
error-camera-disconnected = कॅमेऱ्याचा कनेक्शन तुटला
error-camera-missing = हा कॅमेरा कनेक्टलेला नाही: { $camera }. तो कनेक्ट करा आणि चालू करा, नंतर पुढे जा
error-photo-not-on-camera = फोटो आता कॅमेऱ्यावर नाही
error-job-missing = ही आयात आता अस्तित्वात नाही
error-job-running = ही आयात आधीच चालू आहे
error-job-not-startable = ही आयात पूर्ण झाली आहे
error-job-version = ही आयात अॅपच्या दुसऱ्या आवृत्तीद्वारे साठवली होती (फॉरमॅट { $version })

# Remaining structured service errors. Paths, preset/camera names, and
# pre-formatted numbers are values. { $technical-details } is the raw,
# untranslated diagnostic payload of a mixed variant; it is identified as
# technical details and is never claimed as translated.
error-still-shared = प्रकल्प अजूनही सामायिक आहे
error-no-camera-jpeg = या फोटोकडे कॅमेऱ्याचे JPEG नाही
error-destination-on-camera = गंतव्य फोल्डर कॅमेरा किंवा मेमरी कार्डवर आहे
error-camera-not-watchable = फक्त फोल्डर्स पाहिले जाऊ शकतात, कॅमेरे नव्हे
error-relative-destination = गंतव्य फोल्डरला पूर्ण पथ आवश्यक आहे
error-nested-rule = स्मार्ट फोल्डर दुसऱ्याच स्मार्ट फोल्डरवर आधारित असू शकत नाही
error-no-repair-source = फोटोंचा दुसरा कोणताही भाग पुरेसा मोठा नाही. लहान आकार वापरा
error-repair-not-found = दुरुस्ती आता अस्तित्वात नाही
error-unknown-denoise-network = या फोटोंचा नॉइज अॅपच्या नवीन आवृत्तीद्वारे काढला होता
error-cancelled = रद्द केले
error-no-subject = तेथे कोणताही विषय दिसत नाही. त्याच्या आसपास बॉक्स जवळ काढा, किंवा ब्रश वापरा
error-no-people = हे फोटोत आढळले नाही. लोक पुरेसे मोठे आणि दृश्यमान असले पाहिजेत
error-no-faces = फोटोत कोणतेही चेहरे आढळले नाहीत. ते पुरेसे मोठे आणि दृश्यमान असले पाहिजेत
error-no-sky = या फोटोत आकाश आढळले नाही. त्याऐवजी ब्रश किंवा ग्रेडियंट वापरा
error-lens-profile-library-full = लेन्स प्रोफाइल लायब्ररी तिच्या फाइल किंवा डिकोड-आकार मर्यादेपर्यंत पोहोचली
error-no-lines = पुरेशा स्पष्ट रेषा नाहीत. भिंती किंवा कडां Along काही काढा
error-nothing-to-group = गटबद्ध करण्यासाठी कोणतेही लेयर नाहीत
error-reimport-changed = पुन्हा-आयात प्रिव्ह्यूनंतर साइडकार किंवा कॅटलॉग स्थिती बदलली: { $path }. पुन्हा प्रिव्ह्यू करा
error-file-of-other-photo = ही फाइल लायब्ररीच्या दुसऱ्या फोटोंची आहे: { $path }
error-different-file = हा तोच फोटो नाही, कारण त्याची सामग्री वेगळी आहे: { $path }
error-different-kind = RAW फाइल आणि दुसरा फॉरमॅट एकमेकांची जागा घेऊ शकत नाहीत: { $path }
error-preset-missing = डेव्हलप प्रीसेट "{ $preset }" आता अस्तित्वात नाही
error-camera-ambiguous = या मॉडेलचे अनेक कॅमेरे कनेक्टलेले आहेत: { $camera }. फक्त योग्य तोच कनेक्ट करा
error-not-a-brush = मास्क घटक { $index } ब्रश नाही
error-mask-index-out-of-bounds = मास्क घटक निर्देशांक { $index } मर्यादेबाहेर
error-layer-not-found = लेयर आढळला नाही: { $layer }
error-not-a-group = लेयर { $layer } गट नाही
error-merged-not-added = विलीन केलेला फोटो जतन केला आहे, पण लायब्ररीत जोडता आला नाही: { $technical-details } ({ $path })
error-camera-reported = कॅमेऱ्याने त्रुटी नोंदवली: { $technical-details }
error-job-store = आयातीची प्रगती साठवता आली नाही: { $technical-details }
error-job-damaged = या आयातीची फाइल खराब आहे: { $technical-details }
error-network = AI नेटवर्क अयशस्वी: { $technical-details }
# Layer-template file problems. problem-kind selects the branch; problem-index,
# problem-name-debug (Rust {:?} format), problem-version, problem-expected,
# mask-kind, mask-width, and mask-height are raw payloads; technical-details is
# the raw wrapped diagnostic. The wrapper prefix "The template file cannot be
# used: " matches the previous ServiceError Display. The problem() prefix
# "template {index} {name:?}: " is baked into each applicable branch,
# byte-identical to the previous flattened strings.
error-template-file = टेम्पलेट फाइल वापरता येत नाही: { $problem-kind ->
    [no-templates-to-export] निर्यात करण्यासाठी कोणतेही टेम्पलेट नाहीत
    [export-serialization] { $technical-details }
    [import-json-parse] { $technical-details }
    [import-deserialization] { $technical-details }
    [not-json-object] फाइल JSON ऑब्जेक्ट नाही
    [no-valid-format] फाइलला वैध फॉरमॅट नाही
    [wrong-file-kind] ही दुसऱ्या प्रकारची फाइल आहे
    [no-valid-version] फाइलला वैध आवृत्ती नाही
    [unsupported-version] असमर्थित लेयर-टेम्पलेट फाइल आवृत्ती { $problem-version }; अपेक्षित { $problem-expected }
    [no-template-array] फाइलला टेम्पलेट अरे नाही
    [no-templates] फाइलमध्ये कोणतेही टेम्पलेट नाहीत
    [template-not-object] टेम्पलेट { $problem-index } JSON ऑब्जेक्ट नाही
    [template-unknown-fields] टेम्पलेट { $problem-index } ला अज्ञात किंवा गहाळ फील्ड आहेत
    [name-empty-or-whitespace] टेम्पलेट { $problem-index } { $problem-name-debug }: नाव रिकामे आहे किंवा त्याच्या सभोवती व्हाइटस्पेस आहे
    [source-size-invalid] टेम्पलेट { $problem-index } { $problem-name-debug }: स्रोत आकार मर्यादित आणि धनात्मक असावा
    [mask-image] टेम्पलेट { $problem-index } { $problem-name-debug }: { $mask-kind ->
        [no-image] विषय मास्कला इमेज नाही
        [not-an-object] विषय मास्क इमेज ऑब्जेक्ट नाही
        [no-valid-width] विषय मास्कला वैध रुंदी नाही
        [no-valid-height] विषय मास्कला वैध उंची नाही
        [invalid-dimensions] अवैध विषय मास्क परिमाणे { $mask-width }×{ $mask-height }
        [no-valid-runs] विषय मास्कला वैध रन्स नाहीत
        [incomplete-run] विषय मास्कला अपूर्ण रन आहे
        [invalid-value] विषय मास्कला अवैध मूल्य आहे
        [invalid-run-length] विषय मास्कला अवैध रन लांबी आहे
        [too-large] विषय मास्क खूप मोठा आहे
        [runs-dont-match-dimensions] विषय मास्कचे रन्स त्याच्या परिमाणांशी जुळत नाहीत
        [expanded-masks-too-large] विस्तारित मास्क खूप मोठे आहेत
        [expanded-masks-exceed-limit] विस्तारित विषय मास्क 64 MiB पेक्षा जास्त आहेत
       *[mask-image-raw] { $technical-details }
    }
    [edit-graph-parse] टेम्पलेट { $problem-index } { $problem-name-debug }: { $technical-details }
    [settings-outside-layers] टेम्पलेट { $problem-index } { $problem-name-debug }: संपादन ग्राफमध्ये लेयर स्टॅकबाहेरील सेटिंग्ज आहेत
    [no-layers] टेम्पलेट { $problem-index } { $problem-name-debug }: टेम्पलेटमध्ये कोणतेही लेयर नाहीत
    [layer-count-mismatch] टेम्पलेट { $problem-index } { $problem-name-debug }: लेयर संख्या त्याच्या संपादन ग्राफशी जुळत नाही
    [edit-graph-validation] टेम्पलेट { $problem-index } { $problem-name-debug }: { $technical-details }
   *[template-file-raw] { $technical-details }
}
error-look-file = “{ $name }” वापरता येत नाही: { $technical-details }
error-lens-profile-file = “{ $name }” लेन्स प्रोफाइल म्हणून वापरता येत नाही: { $technical-details }
error-invalid-parameter = अवैध पॅरामीटर: { $technical-details }

# UI-displayed ImageError variants. Paths, format/operation names, and
# pre-formatted numbers are values. { $technical-details } is the raw,
# untranslated diagnostic payload of a mixed variant; it is identified as
# technical details and is never claimed as translated. Only variants with a
# verified mapper-routed UI display path are mapped; internal/log-only/MCP-only
# diagnostics keep the raw fallback. error-image-raw is displayed through the
# ServiceError::Merge delegation (MergeError::Image first-phase);
# ServiceError::Image does not display Raw directly today.
error-image-decode = { $path } वरील इमेज डिकोड करता आली नाही: { $technical-details }
error-image-heif = { $path } उघडता आले नाही: { $technical-details }
error-image-codec = { $path } वर { $operation } { $format } अयशस्वी: { $technical-details }
error-image-unsupported-format = असमर्थित इमेज फॉरमॅट: { $format }
error-image-lens-correction = लेन्स दुरुस्ती समर्थित संख्यात्मक मर्यादेबाहेर आहे
error-image-io = IO त्रुटी: { $technical-details }
error-image-invalid-dimensions = अवैध इमेज परिमाणे: { $width }x{ $height }
error-image-raw = RAW फाइल { $path } वाचता आली नाही: { $technical-details }

# UI-displayed MergeError variants. { $name } is the file name only, with the
# same file_name fallback as the previous Display (merge.rs:101-103), so the
# output stays byte-identical. { $technical-details } is the raw, untranslated
# diagnostic payload of a mixed variant. Only variants with a verified
# mapper-routed UI display path are mapped; Cancelled keeps the raw fallback
# because the app guard at merge_window.rs:210-212 discards the error when the
# same progress object is cancelled and shows library-status-merging-stopped
# instead. MergeError::Image delegates to the ImageError messages above.
error-merge-count = 2 ते { $count } फोटोमधून निवडा
error-merge-not-raw = फक्त RAW फोटो विलीन केले जाऊ शकतात. { $name } नाही
error-merge-other-camera = { $name } दुसऱ्या कॅमेऱ्याचा आहे
error-merge-other-size = { $name } चा दुसरा आकार आहे
error-merge-unknown-exposure = { $name } सांगत नाही की तो कसा एक्स्पोज केला होता
error-merge-other-scene = { $name } इतर फोटोंपेक्षा वेगळे काहीतरी दाखवतो
error-merge-same-exposure = फोटोंचे एक्स्पोजर सारखेच आहे
error-merge-other-focal-length = { $name } दुसऱ्या फोकल लांबीने घेतला होता
error-merge-no-overlap = { $name } इतर फोटोंशी पुरेसा ओव्हरलॅप करत नाही
error-merge-moved = फोटो एकत्र बसत नाहीत. त्यांच्या दरम्यान कॅमेरा दुसऱ्या ठिकाणी हलला असू शकतो
error-merge-write = विलीन केलेला फोटो जतन करता आला नाही: { $technical-details }

# UI-displayed CatalogError variants. { $path } and { $name } are raw values;
# { $found } and { $supported } are pre-formatted numbers; { $technical-details }
# is the raw, untranslated diagnostic payload of a mixed variant. Only variants
# with a verified mapper-routed UI display path are mapped; AlreadyExists,
# InUse, Io, and Audit keep the raw fallback. The five custom-metadata variants
# stay owned by the custom-metadata messages. CatalogError::Edits(CoreError)
# messages bake in the "Cannot read or write edits: " wrapper prefix.
error-catalog-database = डेटाबेस त्रुटी: { $technical-details }
error-catalog-not-found = कॅटलॉग येथे आढळला नाही: { $path }
error-catalog-unsupported-version = कॅटलॉग स्कीमा आवृत्ती { $found } समर्थित आवृत्ती { $supported } पेक्षा नवी आहे
error-catalog-name-exists = { $name } हे नाव येथे आधीच वापरले आहे
error-catalog-entry-not-found = कॅटलॉगमध्ये फोल्डर किंवा कीवर्ड आढळला नाही
error-catalog-inside-itself = काहीही स्वतःमध्ये हलवता येत नाही
error-catalog-smart-folder = स्मार्ट फोल्डरमध्ये त्याच्या नियमाशी जुळणारे फोटो असतात, दुसरे काहीही नाही
error-catalog-project-nesting = प्रकल्प शीर्ष स्तरावर राहिला पाहिजे, तो फोल्डरमध्ये हलवता येत नाही
error-catalog-rule = स्मार्ट फोल्डरचा नियम वाचता किंवा लिहिता येत नाही: { $technical-details }
error-catalog-invalid-keyword = कीवर्डला / शिवाय नाव आवश्यक आहे
error-catalog-damaged = कॅटलॉग खराब आहे: { $technical-details }
error-catalog-invalid-comment = अवैध टिप्पणी: { $technical-details }
error-catalog-edits-serialization = संपादन वाचता किंवा लिहिता येत नाहीत: सीरियलायझेशन त्रुटी: { $technical-details }
error-catalog-edits-unsupported-edit-version = संपादन वाचता किंवा लिहिता येत नाहीत: संपादन फॉरमॅट आवृत्ती { $found } वापरतात, पण हे अॅप { $supported } पर्यंत समर्थित करते
error-catalog-edits-unsupported-capture-time-version = संपादन वाचता किंवा लिहिता येत नाहीत: कॅप्चर-वेळ तपशील आवृत्ती { $found } वापरतात, पण हे अॅप { $supported } समर्थित करते
error-catalog-edits-invalid-capture-time-details = संपादन वाचता किंवा लिहिता येत नाहीत: अवैध कॅप्चर-वेळ तपशील: { $technical-details }

# UI-displayed CoreError variants arriving through ServiceError::Template(CoreError).
# These messages bake in the "The template cannot be used: " wrapper prefix.
# Only Serialization and UnsupportedEditVersion have verified mapper-routed UI
# paths (layer_templates.rs:339, :429, :492); all other inner variants keep the
# raw fallback.
error-template-serialization = टेम्पलेट वापरता येत नाही: सीरियलायझेशन त्रुटी: { $technical-details }
error-template-unsupported-edit-version = टेम्पलेट वापरता येत नाही: संपादन फॉरमॅट आवृत्ती { $found } वापरतात, पण हे अॅप { $supported } पर्यंत समर्थित करते

# UI-displayed PeopleError variants. PeopleError has a single variant,
# Model(String): the outer structure maps here and { $technical-details } is
# the raw, untranslated payload string, identified as technical details and
# never claimed as translated. Only variants with a verified mapper-routed UI
# display path are mapped (develop/people_tool.rs:261,
# develop/repair_search.rs:332, develop/area_tools.rs:428,
# develop/layer_templates.rs:460, all via show_task_error); the services-side
# batch template path (develop/layer_template.rs:832-834) is log-only and
# stays raw.
error-people-model = फोटोत शोध अयशस्वी: { $technical-details }

# Enlargement and progress of prints. "Print" is the module that puts photos on
# pages, for a printer or a PDF file. Paths and printer names are values.
print-enlarge = AI सह मोठे करा
print-enlarge-hint = मुद्रणापेक्षा कमी पिक्सेल असलेल्या फोटोंना या संगणकावरील नेटवर्ककडून नवीन तपशील मिळतात, रुंदीच्या चार पटपर्यंत. ग्राफिक्स कार्डसह प्रत्येक फोटोंसाठी सेकंद लागतात, त्याशिवाय मिनिटे लागतात. प्रिव्ह्यू ते दाखवत नाही
print-enlarge-count = { $count ->
    [one] { $count } फोटो मोठा करतो
   *[other] { $count } फोटो मोठे करतो
}
print-enlarge-none = सर्व फोटोंकडे या मुद्रणासाठी पुरेसे पिक्सेल आहेत
print-progress-photo = { $total } पैकी फोटो { $current }
print-progress-photo-part = { $total } पैकी फोटो { $current }, { $percent }%
print-progress-pages = पृष्ठे तयार करत आहे
print-cancel = रद्द करा
print-cancel-hint = मुद्रण किंवा फाइल लिहिण्याशिवाय थांबवा
# A button in the status bar. It stops preparing the current print.
print-stop = मुद्रण थांबवा
print-stopping = थांबवत आहे…
status-print-saved = { $path } वर जतन केले
status-print-sent = { $printer } ला पाठवले
status-print-stopped = मुद्रण थांबवले होते
error-print = मुद्रण अयशस्वी: { $technical-details }
error-printer-list = प्रिंटर सूचीबद्ध करता आले नाहीत: { $technical-details }
# The question when the app is closed while a print is prepared.
closing-print-title = मुद्रण अजूनही तयार होत आहे
closing-print-waiting = मुद्रणानंतर Lumenark बंद होते
closing-print-hint = तुम्ही आता थांबवल्यास, काहीही मुद्रित किंवा जतन केले जात नाही.

# Backup, restore, add-on reports, and Backup-owned closing dialogs. Paths,
# filenames, backup/add-on names, timestamps, and diagnostics are raw values.
backup-window-title = कॅटलॉग बॅकअप
backup-content = बॅकअपमध्ये तुमची लायब्ररी, सर्व संपादन, प्रीसेट आणि सेटिंग्ज असतात. आयात केलेले लुक्स, कॅमेरा आणि लेन्स प्रोफाइल, प्लगइन आणि तुम्ही निवडलेले रंग प्रोफाइल देखील, पण फोटो स्वतः नव्हे.
backup-file-filter-catalogs = कॅटलॉग
# { $interval } is a stable BackupInterval key.
backup-interval-name = { $interval ->
    [always] प्रत्येक वेळी
    [daily] दिवसातून एकदा
    [weekly] आठवड्यातून एकदा
   *[never] कधीही नाही
}
backup-interval-hint = शेवटच्या बॅकअपपासून काहीतरी बदलले तरच
# { $kind } is a stable BackupKind key.
backup-kind-name = { $kind ->
    [on-exit] बंद करताना
    [manual] मॅन्युअल
    [before-restore] पुनर्संचयित करण्यापूर्वी
   *[before-update] अपडेटपूर्वी
}
# { $kind } is a stable AddOnKind key.
backup-add-on-kind-name = { $kind ->
    [look] लुक
    [camera-profile] कॅमेरा प्रोफाइल
   *[plugin] प्लगइन
}
# { $size } is the raw numeric readout, formatted before localization.
backup-size-kilobytes = { $size } KB
backup-size-megabytes = { $size } MB
backup-ask-when-closing = बंद करताना विचारा
backup-ask-me = मला विचारा
backup-and-keep = आणि जतन करा
backup-keep-hint = जुने हटवले जातात, तुम्ही येथे तयार केलेल्यांशिवाय
backup-folder-button = फोल्डर…
backup-folder-hint = हा फेल झाल्यास, दुसऱ्या ड्राइव्हवर एक निवडा
backup-default-folder = डीफॉल्ट
backup-back-up-now = आत्ता बॅकअप घ्या
backup-no-backups = या फोल्डरमध्ये कोणतेही बॅकअप नाहीत.
backup-restore-button = पुनर्संचयित करा…
backup-restore-from-file = फाइलमधून पुनर्संचयित करा…
backup-restore-from-file-hint = उदाहरणार्थ दुसऱ्या संगणकावर हलवल्यानंतर
backup-restore-page-button = बॅकअप पुनर्संचयित करा…
backup-progress = कॅटलॉगचा बॅकअप घेत आहे…
backup-restoring-progress = कॅटलॉग पुनर्संचयित करत आहे…
backup-update-progress = अपडेट करण्यापूर्वी लायब्ररीचा बॅकअप घेत आहे…
backup-status-backed-up = { $path } वर बॅकअप घेतले
backup-status-updated = लायब्ररी या आवृत्तीसाठी अपडेट केली होती. बॅकअप { $path } मध्ये आहे
backup-close-hub-recovery = Lumenark बंद करण्यापूर्वी Hub चा रिकव्हरी कोड जतन करा
backup-catalog-restore-hint = पुढे जाण्यासाठी बॅकअप पुनर्संचयित करा. खराब कॅटलॉग जतन केला जातो.
# Error messages use stable structured-kind keys. The raw branch is an
# unstructured diagnostic and remains verbatim technical details. Path,
# version, and diagnostic arguments are raw values, never translated prose.
backup-error-update = { $kind ->
    [restore-from-itself] ही फाइल स्वतः कॅटलॉग आहे. बॅकअप निवडा
    [backup-missing] बॅकअप गायब झाला: { $path }
    [damaged-copy] प्रत मूळ फाइलपेक्षा वेगळी आहे
    [catalog-unsupported-version] कॅटलॉग स्कीमा आवृत्ती { $found } समर्थित आवृत्ती { $supported } पेक्षा नवी आहे
    [catalog-not-found] कॅटलॉग येथे आढळला नाही: { $path }
    [catalog-in-use] कॅटलॉग वापरात आहे
    [catalog-damaged] कॅटलॉग खराब झाला आहे: { $technical-details }
   *[raw] { $technical-details }
}
backup-error-closing = { $kind ->
    [restore-from-itself] ही फाइल स्वतः कॅटलॉग आहे. बॅकअप निवडा
    [backup-missing] बॅकअप गायब झाला: { $path }
    [damaged-copy] प्रत मूळ फाइलपेक्षा वेगळी आहे
    [catalog-unsupported-version] कॅटलॉग स्कीमा आवृत्ती { $found } समर्थित आवृत्ती { $supported } पेक्षा नवी आहे
    [catalog-not-found] कॅटलॉग येथे आढळला नाही: { $path }
    [catalog-in-use] कॅटलॉग वापरात आहे
    [catalog-damaged] कॅटलॉग खराब झाला आहे: { $technical-details }
   *[raw] { $technical-details }
}
backup-error-create = { $kind ->
    [restore-from-itself] कॅटलॉगचा बॅकअप घेता आला नाही: ही फाइल स्वतः कॅटलॉग आहे. बॅकअप निवडा
    [backup-missing] कॅटलॉगचा बॅकअप घेता आला नाही: बॅकअप गायब झाला: { $path }
    [damaged-copy] कॅटलॉगचा बॅकअप घेता आला नाही: प्रत मूळ फाइलपेक्षा वेगळी आहे
    [catalog-unsupported-version] कॅटलॉगचा बॅकअप घेता आला नाही: कॅटलॉग स्कीमा आवृत्ती { $found } समर्थित आवृत्ती { $supported } पेक्षा नवी आहे
    [catalog-not-found] कॅटलॉगचा बॅकअप घेता आला नाही: कॅटलॉग येथे आढळला नाही: { $path }
    [catalog-in-use] कॅटलॉगचा बॅकअप घेता आला नाही: कॅटलॉग वापरात आहे
    [catalog-damaged] कॅटलॉगचा बॅकअप घेता आला नाही: कॅटलॉग खराब झाला आहे: { $technical-details }
   *[raw] कॅटलॉगचा बॅकअप घेता आला नाही: { $technical-details }
}
backup-error-list = { $kind ->
    [restore-from-itself] बॅकअप फोल्डर वाचता आला नाही: ही फाइल स्वतः कॅटलॉग आहे. बॅकअप निवडा
    [backup-missing] बॅकअप फोल्डर वाचता आला नाही: बॅकअप गायब झाला: { $path }
    [damaged-copy] बॅकअप फोल्डर वाचता आला नाही: प्रत मूळ फाइलपेक्षा वेगळी आहे
    [catalog-unsupported-version] बॅकअप फोल्डर वाचता आला नाही: कॅटलॉग स्कीमा आवृत्ती { $found } समर्थित आवृत्ती { $supported } पेक्षा नवी आहे
    [catalog-not-found] बॅकअप फोल्डर वाचता आला नाही: कॅटलॉग येथे आढळला नाही: { $path }
    [catalog-in-use] बॅकअप फोल्डर वाचता आला नाही: कॅटलॉग वापरात आहे
    [catalog-damaged] बॅकअप फोल्डर वाचता आला नाही: कॅटलॉग खराब झाला आहे: { $technical-details }
   *[raw] बॅकअप फोल्डर वाचता आला नाही: { $technical-details }
}
backup-error-restore = { $kind ->
    [restore-from-itself] कॅटलॉग पुनर्संचयित केला नाही: ही फाइल स्वतः कॅटलॉग आहे. बॅकअप निवडा
    [backup-missing] कॅटलॉग पुनर्संचयित केला नाही: बॅकअप गायब झाला: { $path }
    [damaged-copy] कॅटलॉग पुनर्संचयित केला नाही: प्रत मूळ फाइलपेक्षा वेगळी आहे
    [catalog-unsupported-version] कॅटलॉग पुनर्संचयित केला नाही: कॅटलॉग स्कीमा आवृत्ती { $found } समर्थित आवृत्ती { $supported } पेक्षा नवी आहे
    [catalog-not-found] कॅटलॉग पुनर्संचयित केला नाही: कॅटलॉग येथे आढळला नाही: { $path }
    [catalog-in-use] कॅटलॉग पुनर्संचयित केला नाही: कॅटलॉग वापरात आहे
    [catalog-damaged] कॅटलॉग पुनर्संचयित केला नाही: कॅटलॉग खराब झाला आहे: { $technical-details }
   *[raw] कॅटलॉग पुनर्संचयित केला नाही: { $technical-details }
}
backup-catalog-open-status = { $kind ->
    [restore-from-itself] कॅटलॉग उपलब्ध नाही, संपादन जतन केले जाणार नाही: ही फाइल स्वतः कॅटलॉग आहे. बॅकअप निवडा
    [backup-missing] कॅटलॉग उपलब्ध नाही, संपादन जतन केले जाणार नाही: बॅकअप गायब झाला: { $path }
    [damaged-copy] कॅटलॉग उपलब्ध नाही, संपादन जतन केले जाणार नाही: प्रत मूळ फाइलपेक्षा वेगळी आहे
    [catalog-unsupported-version] कॅटलॉग उपलब्ध नाही, संपादन जतन केले जाणार नाही: कॅटलॉग स्कीमा आवृत्ती { $found } समर्थित आवृत्ती { $supported } पेक्षा नवी आहे
    [catalog-not-found] कॅटलॉग उपलब्ध नाही, संपादन जतन केले जाणार नाही: कॅटलॉग येथे आढळला नाही: { $path }
    [catalog-in-use] कॅटलॉग उपलब्ध नाही, संपादन जतन केले जाणार नाही: कॅटलॉग वापरात आहे
    [catalog-damaged] कॅटलॉग उपलब्ध नाही, संपादन जतन केले जाणार नाही: कॅटलॉग खराब झाला आहे: { $technical-details }
   *[raw] कॅटलॉग उपलब्ध नाही, संपादन जतन केले जाणार नाही: { $technical-details }
}
backup-catalog-open-problem = { $kind ->
    [restore-from-itself] कॅटलॉग उघडता येत नाही: ही फाइल स्वतः कॅटलॉग आहे. बॅकअप निवडा
    [backup-missing] कॅटलॉग उघडता येत नाही: बॅकअप गायब झाला: { $path }
    [damaged-copy] कॅटलॉग उघडता येत नाही: प्रत मूळ फाइलपेक्षा वेगळी आहे
    [catalog-unsupported-version] कॅटलॉग उघडता येत नाही: कॅटलॉग स्कीमा आवृत्ती { $found } समर्थित आवृत्ती { $supported } पेक्षा नवी आहे
    [catalog-not-found] कॅटलॉग उघडता येत नाही: कॅटलॉग येथे आढळला नाही: { $path }
    [catalog-in-use] कॅटलॉग उघडता येत नाही: कॅटलॉग वापरात आहे
    [catalog-damaged] कॅटलॉग उघडता येत नाही: कॅटलॉग खराब झाला आहे: { $technical-details }
   *[raw] कॅटलॉग उघडता येत नाही: { $technical-details }
}
closing-backup-question = बंद करण्यापूर्वी कॅटलॉगचा बॅकअप घ्यायचा?
closing-backup-accept = बॅकअप घ्या आणि बंद करा
closing-backup-without = बॅकअपशिवाय बंद करा
closing-backup-failed-title = कॅटलॉगचा बॅकअप घेतला नाही
closing-backup-close-anyway = तरीही बंद करा
closing-export-title = फोटो अजूनही निर्यात होत आहेत
closing-export-waiting-current = सध्याच्या फोटोंनंतर Lumenark बंद होते
closing-export-waiting = निर्यातीनंतर Lumenark बंद होते
closing-export-hint = तुम्ही आता थांबवल्यास, उर्वरित पुढच्या वेळी पुढे जाऊ शकता.
closing-work-finish = पूर्ण करा, नंतर बंद करा
closing-work-stop = थांबवा आणि बंद करा
closing-work-cancel-hint = बंद करू नका
updating-failed-title = लायब्ररीचा बॅकअप घेतला नाही
updating-warning = Lumenark च्या या आवृत्तीला तुमची लायब्ररी अपडेट करावी लागेल. त्यानंतर जुन्या आवृत्त्या ती उघडू शकत नाहीत, आणि बॅकअपशिवाय तुम्ही परत जाऊ शकत नाही.
updating-continue = बॅकअपशिवाय अपडेट करा
updating-close = Lumenark बंद करा
# { $name } is a raw chosen filename; { $time } is a raw formatted timestamp.
backup-restore-file-question = { $name } पुनर्संचयित करायचे?
backup-restore-list-question = { $time } चा बॅकअप पुनर्संचयित करायचा?
backup-restore-question-text = लायब्ररी आणि सर्व संपादन तेव्हा जसे होते तसे परत जातात. तेव्हापासूनचे बदल हरवतात, जोपर्यंत तुम्ही आत्ता तयार केला जाणारा बॅकअप पुनर्संचयित करत नाही. फोटो फाइल्स बदलत नाहीत. आयात इतिहास साफ केला जातो, अपूर्ण आयातींसह देखील.
backup-restore-accept = पुनर्संचयित करा
backup-restore-with-settings = सेटिंग्ज आणि प्रीसेट देखील पुनर्संचयित करा
backup-restore-with-settings-hint = गहाळ रंग प्रोफाइल (ICC) देखील जोडते. बॅकअपच्या सेटिंग्ज जशा आहेत तशाच राहतात
backup-restore-missing-add-ons = गहाळ लुक्स, कॅमेरा प्रोफाइल आणि प्लगइन नेहमीच जोडले जातात.
# One complete message owns all restore-report punctuation and word order.
# Presence keys are stable: zero/nonzero, missing/other, and none/present.
# { $count } and { $added } are numeric plural operands. { $added } is only an
# aggregate count: these legacy aggregate branches do not claim per-kind counts.
# { $damaged } is a raw path; { $problem } is rendered from its own stable status.
backup-restore-summary = कॅटलॉग पुनर्संचयित केला, ज्यात { $count ->
    [one] { $count } फोटो आहे
   *[other] { $count } फोटो आहेत
}{ $damaged-kind ->
    [zero] { "" }
   *[nonzero] . खराब { $damaged } म्हणून जतन केला आहे
}{ $settings-kind ->
    [missing] . बॅकअपमध्ये सेटिंग्ज आणि प्रीसेट नाहीत
   *[other] { "" }
}{ $problem-kind ->
    [none] { "" }
   *[present] . { $problem }
}{ $added-kind ->
    [zero] { "" }
   *[nonzero] . जोडले { $added ->
        [one] { $added } लुक, प्रोफाइल किंवा प्लगइन
       *[other] { $added } लुक्स, प्रोफाइल किंवा प्लगइन
    }
}
backup-settings-restore-failed = सेटिंग्ज आणि प्रीसेट पुनर्संचयित केले नाहीत: { $technical-details }
backup-add-ons-title = काही फोटो वेगळे दिसू शकतात
backup-add-ons-missing-label = फोटो हे वापरतात, पण ते या संगणकावर नाहीत:
backup-add-ons-missing-help = डेव्हलप मध्ये “Looks” अंतर्गत लुक्स आणि कॅमेरा प्रोफाइल आयात करा, आणि सेटिंग्जमध्ये प्लगइन स्थापित करा. फोटोंचे संपादन राहते, आणि त्यानंतर ते आधीसारखे दिसतात.
backup-add-ons-failed-label = हे बॅकअपमध्ये खराब आहेत, किंवा जतन करता आले नाहीत:
backup-add-ons-other-versions-label = हे प्लगइन दुसऱ्या आवृत्तीमध्ये स्थापित आहेत, जी जतन केली होती:
backup-add-on-failure-look-list = लुक्सची यादी
backup-add-on-failure-plugin-disabled-list = बंद केलेल्या प्लगइनची यादी
# Raw names and freshly rendered stable failure descriptions use these complete
# list messages. The recursive `rest` value is never cached.
backup-add-on-list-one = { $name }
backup-add-on-list-two = { $first }, { $second }
backup-add-on-list-many = { $first }, { $rest }

# Shared with the parent Import session; integration keeps one copy of each.
# { $technical-details } is a raw, untranslated diagnostic, identified as
# technical details and never claimed as translated.
technical-details = तांत्रिक तपशील: { $technical-details }

# One foreign develop field issue. { $property } and { $value } are raw,
# untranslated values. { $kind } is a stable app-side key. { $value-kind } is
# "zero" without a value and "nonzero" with one; the punctuation is in
# placeables so no quotation marks render literally.
develop-field-issue = { $property }: { $kind ->
    [invalid-value] अवैध मूल्य
    [out-of-range] समर्थित मर्यादेबाहेर
    [duplicate-property] डुप्लिकेट प्रॉपर्टी
    [unsupported-process-version] असमर्थित प्रक्रिया आवृत्ती
    [missing-process-version] प्रक्रिया आवृत्ती गहाळ आहे
    [conflicting-settings] परस्परविरोधी सेटिंग्ज
    [native-graph-present] नेटिव्ह Lumenark संपादन ग्राफ प्राधान्य घेतो
    [catalog-conflict] कॅटलॉग संपादनाला स्पष्ट पुष्टीची आवश्यकता आहे
   *[unsupported-field] असमर्थित डेव्हलप फील्ड
}{ $value-kind ->
    [zero] { "" }
   *[nonzero] { " (" }{ $value }{ ")" }
}

# Shared count messages; integration keeps one copy of each. Photo-only counts
# use status-photo-count above.
status-video-count = { $count ->
    [one] { $count } व्हिडिओ
   *[other] { $count } व्हिडिओ
}
status-photo-and-video-count = { $photos ->
    [one] { $photos } फोटो
   *[other] { $photos } फोटो
} आणि { $videos ->
    [one] { $videos } व्हिडिओ
   *[other] { $videos } व्हिडिओ
}

# Generic action labels shared by several Library dialogs.
action-save = जतन करा
action-add = जोडा
action-delete = हटवा
action-edit = संपादित करा
action-remove = काढा
action-replace = बदला
action-rename = नाव बदला
action-change = बदला
action-stop = थांबवा
action-merge = विलीन करा
library-stopping = थांबवत आहे…

# Library module: the view, grid, loupe, and compare. Filenames, paths, and
# raw diagnostics are values, not translated fragments.
library-error-read = लायब्ररी वाचता आली नाही: { $technical-details }
library-error-change = लायब्ररी बदलता आली नाही: { $technical-details }
library-status-opening-video = व्हिडिओ प्लेयरमध्ये { $filename } उघडत आहे…
library-status-removed-from-folder = फोल्डरमधून काढले: { $count ->
    [one] { $count } फोटो
   *[other] { $count } फोटो
}
library-status-keyword-removed = कीवर्ड काढला: { $count ->
    [one] { $count } फोटो
   *[other] { $count } फोटो
}
library-not-available = लायब्ररी उपलब्ध नाही. तुम्ही तरीही एकच फोटो उघडू शकता.
library-open-photo = फोटो उघडा…
library-no-match = फिल्टरशी कोणताही फोटो जुळत नाही.
library-no-photos-here = येथे कोणतेही फोटो नाहीत. जोडण्यासाठी काही फोल्डरवर ड्रॅग करा.
library-empty = तुमची लायब्ररी रिकामी आहे
library-import-photos = फोटो आयात करा…
library-copy-badge = प्रत { $variant }
library-new-feedback-badge = 💬 { $count } नवीन
library-missing = गहाळ
library-open = उघडा
library-export = निर्यात करा…
library-export-hint = निवडलेले फोटो निर्यात करा
library-edits-menu = संपादन
library-edits-menu-hint = संपादन प्रत आणि पेस्ट करा, प्रीसेट वापरा, किंवा रीसेट करा
library-folders-menu = फोल्डर्स
library-change-capture-time = कॅप्चर वेळ बदला…
library-change-capture-time-hint = कॅमेऱ्याचे घड्याळ चुकीचे असल्यास
library-remove-from-library = लायब्ररीतून काढा…
library-delete-from-disk = ⚠ डिस्कवरून हटवा…
library-delete-from-disk-hint = मूळ, XMP साइडकार आणि RAW+JPEG साथीदार OS ट्रॅशमध्ये हलवा. हे कॅटलॉग-फक्त काढणे नाही
library-open-hint-video = हा व्हिडिओ सिस्टमच्या डीफॉल्ट प्लेयरमध्ये प्ले करा
library-open-hint-awaited = या फोटोंचा प्रिव्ह्यू दाखवा
library-open-hint-edit = हा फोटो संपादित करा
library-no-preview = प्रिव्ह्यू नाही
library-missing-codec-heic = { $os ->
    [linux] HEIC फोटोंना HEVC साठी डिकोडरसह libheif ची आवश्यकता आहे. Fedora वर, RPM Fusion मधून libheif-freeworld स्थापित करा; Ubuntu आणि Debian वर, libheif1 आणि libheif-plugin-libde265. नंतर अॅप पुन्हा सुरू करा
    [windows] HEIC फोटोंना Microsoft Store मधून “HEIF Image Extensions” आणि “HEVC Video Extensions” ची आवश्यकता आहे. नंतर अॅप पुन्हा सुरू करा
    [macos] HEIC फोटोंना सिस्टम HEVC डिकोडरची आवश्यकता आहे. नंतर अॅप पुन्हा सुरू करा
   *[other] या सिस्टमवर HEIC फोटो उघडता येत नाहीत
}
library-missing-codec-avif = { $os ->
    [linux] AVIF फोटोंना AV1 डिकोडरसह libheif ची आवश्यकता आहे. libheif आणि त्याचा AV1 डिकोडर प्लगइन स्थापित करा (पॅकेज नावे वितरणानुसार वेगळी असतात). नंतर अॅप पुन्हा सुरू करा
    [windows] AVIF फोटोंना स्थापित AV1 डिकोडरसह libheif ची आवश्यकता आहे. नंतर अॅप पुन्हा सुरू करा
    [macos] AVIF फोटोंना स्थापित AV1 डिकोडरसह libheif ची आवश्यकता आहे. नंतर अॅप पुन्हा सुरू करा
   *[other] AVIF फोटोंना स्थापित AV1 डिकोडरसह libheif ची आवश्यकता आहे. नंतर अॅप पुन्हा सुरू करा
}
library-missing-codec-jxl = { $os ->
    [linux] JPEG XL फोटोंना libjxl ची आवश्यकता आहे. Fedora वर, libjxl स्थापित करा; Ubuntu आणि Debian वर, libjxl0.7 किंवा libjxl0.11. नंतर अॅप पुन्हा सुरू करा
    [windows] JPEG XL फोटोंना libjxl ची आवश्यकता आहे. तुमच्या ऑपरेटिंग सिस्टमसाठी JPEG XL लायब्ररी स्थापित करा, उदाहरणार्थ macOS वर Homebrew सह. नंतर अॅप पुन्हा सुरू करा
    [macos] JPEG XL फोटोंना libjxl ची आवश्यकता आहे. तुमच्या ऑपरेटिंग सिस्टमसाठी JPEG XL लायब्ररी स्थापित करा, उदाहरणार्थ macOS वर Homebrew सह. नंतर अॅप पुन्हा सुरू करा
   *[other] JPEG XL फोटोंना libjxl ची आवश्यकता आहे. तुमच्या ऑपरेटिंग सिस्टमसाठी JPEG XL लायब्ररी स्थापित करा, उदाहरणार्थ macOS वर Homebrew सह. नंतर अॅप पुन्हा सुरू करा
}
library-missing-codec-webp-decode = { $os ->
    [linux] WebP फोटोंना libwebp ची आवश्यकता आहे. Fedora वर, libwebp स्थापित करा; Ubuntu आणि Debian वर, libwebp7. नंतर अॅप पुन्हा सुरू करा
    [windows] WebP फोटोंना libwebp ची आवश्यकता आहे. तुमच्या ऑपरेटिंग सिस्टमसाठी WebP लायब्ररी स्थापित करा, उदाहरणार्थ macOS वर Homebrew सह. नंतर अॅप पुन्हा सुरू करा
    [macos] WebP फोटोंना libwebp ची आवश्यकता आहे. तुमच्या ऑपरेटिंग सिस्टमसाठी WebP लायब्ररी स्थापित करा, उदाहरणार्थ macOS वर Homebrew सह. नंतर अॅप पुन्हा सुरू करा
   *[other] WebP फोटोंना libwebp ची आवश्यकता आहे. तुमच्या ऑपरेटिंग सिस्टमसाठी WebP लायब्ररी स्थापित करा, उदाहरणार्थ macOS वर Homebrew सह. नंतर अॅप पुन्हा सुरू करा
}
library-missing-codec-webp-export = { $os ->
    [linux] WebP निर्यातीला libwebp आणि libwebpmux ची आवश्यकता आहे. Fedora वर, libwebp स्थापित करा; Ubuntu आणि Debian वर, libwebp7 आणि libwebpmux3. नंतर अॅप पुन्हा सुरू करा
    [windows] WebP निर्यातीला libwebp आणि libwebpmux ची आवश्यकता आहे. तुमच्या ऑपरेटिंग सिस्टमसाठी दोन्ही WebP लायब्ररी स्थापित करा, उदाहरणार्थ macOS वर Homebrew सह. नंतर अॅप पुन्हा सुरू करा
    [macos] WebP निर्यातीला libwebp आणि libwebpmux ची आवश्यकता आहे. तुमच्या ऑपरेटिंग सिस्टमसाठी दोन्ही WebP लायब्ररी स्थापित करा, उदाहरणार्थ macOS वर Homebrew सह. नंतर अॅप पुन्हा सुरू करा
   *[other] WebP निर्यातीला libwebp आणि libwebpmux ची आवश्यकता आहे. तुमच्या ऑपरेटिंग सिस्टमसाठी दोन्ही WebP लायब्ररी स्थापित करा, उदाहरणार्थ macOS वर Homebrew सह. नंतर अॅप पुन्हा सुरू करा
}
library-not-for-videos = हे फक्त फोटोंसोबत कार्य करते. प्ले करण्यासाठी व्हिडिओवर डबल-क्लिक करा
library-back-to-grid = ग्रिडवर परत (Esc)
library-no-reference-photo = संदर्भ फोटो नाही
library-loading = लोड करत आहे…
library-reference = संदर्भ
library-candidate = उमेदवार
library-previous-candidate = मागील उमेदवार (डावा बाण की)
library-next-candidate = पुढील उमेदवार (उजवा बाण की)
library-right-filename = उजवे: { $filename }
library-no-photo-selected = कोणताही फोटो निवडला नाही
library-back-to-grid-button = ग्रिडवर परत
library-previous-photo = मागील फोटो (डावा बाण की)
library-next-photo = पुढील फोटो (उजवा बाण की)
library-position-of = { $total } पैकी { $position }
library-grid = ग्रिड
library-error-compare-preview = तुलना प्रिव्ह्यू अपडेट करता आला नाही: { $technical-details }
library-error-preview-update = प्रिव्ह्यू अपडेट करता आला नाही: { $technical-details }

# Library sidebar: places, folder and keyword trees, and their menus. Node
# names are user content and stay raw. { $shared } is "yes" or "no".
library-watch-folder = फोल्डर पाहा…
library-watch-folder-hint = फोल्डरमध्ये दिसताच नवीन फोटो आयात करा, उदाहरणार्थ कनेक्ट केलेल्या कॅमेऱ्याने फोटो घेताना
library-find-similar = समान फोटो शोधा…
library-find-similar-hint = सध्या दाखवलेल्या फोटोंचे स्वरूप तुलना करते, उदाहरणार्थ लहान प्रती शोधण्यासाठी. हे प्रत्येक फोटो एकदा वाचते, ज्याला वेळ लागू शकतो, पण तुम्ही ठरवेपर्यंत काहीही बदलत नाही
library-all-photos = सर्व फोटो
library-unsorted = कोणत्याही फोल्डरमध्ये नाही
library-projects = प्रकल्प
library-folders = फोल्डर्स
library-keywords = कीवर्ड्स
library-projects-empty = कामाच्या समूहाला गटबद्ध करण्यासाठी प्रकल्प तयार करा.
library-folders-empty = फोल्डर तयार करा, नंतर त्यावर फोटो ड्रॅग करा.
library-keywords-empty = कीवर्ड्स जोडण्यासाठी फोटो निवडा.
library-project-settings-title = प्रकल्प सेटिंग्ज
library-default-develop-preset = डीफॉल्ट डेव्हलप प्रीसेट
library-default-develop-preset-hint = या प्रकल्पात संपादनशिवाय फोटो उघडला जातो तेव्हा लागू
library-export-preset = निर्यात प्रीसेट
library-export-preset-hint = या प्रकल्पाचे फोटो निर्यात केले जातात तेव्हा लागू
library-project-disk-folder = डिस्कवरील फोल्डर
library-project-disk-folder-hint = या प्रकल्पाच्या फाइल्ससाठी, जसे नवीन फोटो आणि निर्यात. अस्तित्वात असलेल्या फाइल्स जिथे आहेत तिथेच राहतात
library-project-disk-folder-none = काहीही नाही. फोल्डर निवडा किंवा त्याचा पथ प्रविष्ट करा
library-project-disk-folder-note = त्यात फक्त फाइल्स असतात. संपादन, रेटिंग आणि कीवर्ड्स लायब्ररीमध्ये राहतात, त्यामुळे फोल्डरची प्रत मध्ये ते नसतात.
library-project-originals-name = नवीन फोटोंसाठी उपफोल्डर
library-project-exports-name = निर्यातसाठी उपफोल्डर
library-project-folder-used = हे फोल्डर प्रकल्प “{ $project }” चे आहे, त्याच्या फोल्डरच्या आत आहे, किंवा त्यात ते आहे. दुसरे निवडा.
library-project-folder-names = उपफोल्डर्सना / किंवा : सारख्या वर्णांशिवाय दोन वेगळी नावे आवश्यक आहेत
library-project-folder-missing = हे फोल्डर आणि त्याच्या सभोवतालचे अस्तित्वात नाहीत, किंवा त्यांची ड्राइव्ह कनेक्टलेली नाही.
library-project-folder-relative = फोल्डरचा संपूर्ण पथ प्रविष्ट करा.
library-project-folder-on-camera = हे फोल्डर कॅमेरा किंवा मेमरी कार्डवर आहे. या संगणकावर किंवा दुसऱ्या ड्राइव्हवर एक निवडा.
library-project-folder-failed = फोल्डर तयार करता आला नाही: { $technical-details }
library-project-folder-lost = या प्रकल्पाचे फोल्डर तेथे नाही. त्याची ड्राइव्ह कनेक्टलेली नसावी. ते हलवले किंवा नाव बदलले असल्यास, त्याचे नवीन ठिकाण निवडा आणि जतन करा: समान सामग्री असलेले फोटो तेथे पुन्हा आढळतात.
library-project-all-inside = या प्रकल्पाचे सर्व फोटो त्यात साठवले आहेत
library-project-elsewhere = { $total } पैकी { $count } फोटो दुसरीकडे साठवले आहेत
library-show-them = ते दाखवा
library-only-elsewhere = प्रकल्पाच्या डिस्कवरील फोल्डरबाहेरील फक्त फोटो दाखवले आहेत
library-show-all-again = सर्व दाखवा
library-status-already-in = आधीच { $name } मध्ये
library-status-added-to = { $name } मध्ये जोडले { $count ->
    [one] { $count } फोटो
   *[other] { $count } फोटो
}
library-delete-smart-folder-title = स्मार्ट फोल्डर { $name } हटवायचे?
library-delete-smart-folder-text = { $shared ->
    [yes] सर्व फोटो लायब्ररीमध्ये राहतात. ते येथे यापुढे सिंक होत नाही, पण Hub मध्ये आणि इतर संगणकांवर राहते. Lumenark बंद करेपर्यंत तुम्ही हे पूर्ववत करू शकता.
   *[no] सर्व फोटो लायब्ररीमध्ये राहतात. Lumenark बंद करेपर्यंत तुम्ही हे पूर्ववत करू शकता.
}
library-delete-folder-title = फोल्डर { $name } हटवायचे?
library-delete-folder-text = { $shared ->
    [yes] त्याची उपफोल्डर्सही हटवली जातात. सर्व फोटो लायब्ररीमध्ये राहतात. ते येथे यापुढे सिंक होत नाही, पण Hub मध्ये आणि इतर संगणकांवर राहते. Lumenark बंद करेपर्यंत तुम्ही हे पूर्ववत करू शकता.
   *[no] त्याची उपफोल्डर्सही हटवली जातात. सर्व फोटो लायब्ररीमध्ये राहतात. Lumenark बंद करेपर्यंत तुम्ही हे पूर्ववत करू शकता.
}
library-delete-keyword-title = कीवर्ड { $name } हटवायचा?
library-delete-keyword-text = तो सर्व फोटोंमधून काढला जातो, त्याच्या आतील कीवर्ड्ससह. फोटो लायब्ररीमध्ये राहतात. Lumenark बंद करेपर्यंत तुम्ही हे पूर्ववत करू शकता.
library-folders-hint = फोल्डर्स फक्त Lumenark मध्ये अस्तित्वात आहेत. फोटो त्यात अनेक असू शकतात, आणि त्याची फाइल कधीही हलवली जात नाही
library-keywords-hint = कीवर्ड असलेला फोटो त्याच्या सभोवतालच्या कीवर्ड्सने देखील आढळतो
library-header-menu-hint = खाली काय निवडले आहे ते बदला
library-header-menu-disabled-hint = आधी खाली काहीतरी निवडा
library-new-folder-hint = नवीन फोल्डर
library-new-keyword-hint = नवीन कीवर्ड
library-shared-project-locked = तुम्ही हा सामायिक प्रकल्प बदलू शकत नाही
library-shared-project-menu = सामायिक प्रकल्प…
library-invite-members = आमंत्रित करा आणि सदस्य…
library-members = सदस्य…
library-sync-now = आत्ता सिंक करा
library-stop-sharing = सामायिक करणे थांबवा…
library-leave = सोडा…
library-share = सामायिक करा…
library-edit-rule = नियम संपादित करा
library-project-settings-menu = प्रकल्प सेटिंग्ज…
library-import-into-folder = फोल्डरमध्ये आयात करा…
library-new-subfolder = नवीन उपफोल्डर
library-new-keyword-inside = आत नवीन कीवर्ड
library-move-to = येथे हलवा
library-top-level = शीर्ष स्तर
library-merge-into = यात विलीन करा
library-merge-into-hint = सर्व फोटोंवर हा कीवर्ड दुसऱ्याने बदला
library-delete-menu = हटवा…
library-none-choice = — काहीही नाही —

# Library filter bar and smart-folder rule editing. { $color } is a stable
# app-side key (the canonical catalog value), not translated data.
library-search-hint = शोधा
library-at-least = किमान
library-flag-picks = पसंद
library-flag-none = ध्वज नाही
library-flag-rejects = नापसंत
library-flag-pick = पसंद
library-flag-reject = नापसंत
library-date-from = पासून
library-date-to = पर्यंत
library-any-time = कोणत्याही वेळी
library-last-days = शेवटचे { $days } दिवस
library-any-camera = कोणताही कॅमेरा
library-any-lens = कोणतीही लेन्स
library-selected-cameras = { $count } कॅमेरे
library-selected-lenses = { $count } लेन्स
library-clear-filter = फिल्टर साफ करा
library-shown-selected = { $total } पैकी { $shown } दाखवले, { $selected } निवडले
library-select-all = सर्व निवडा
library-select-none = काहीही निवडू नका
library-save-as-smart-folder = स्मार्ट फोल्डर म्हणून जतन करा
library-save-as-smart-folder-hint = जे नेहमी सध्या दाखवलेले फोटो, आणि जुळणारे नवीन फोटो ठेवते असे फोल्डर
library-rule-of = { $name } चा नियम:
library-rule-hint = डावीकडे फोल्डर किंवा कीवर्ड, आणि वर फिल्टर निवडा.
library-save-rule = नियम जतन करा
library-save-rule-disabled-hint = स्मार्ट फोल्डर दुसऱ्याच स्मार्ट फोल्डरवर आधारित असू शकत नाही
library-match-all = सर्व
library-match-all-hint = सर्व अटी पूर्ण केल्या पाहिजेत (AND)
library-match-any = कोणतेही
library-match-any-hint = कोणतीही अट पूर्ण होऊ शकते (OR)
library-photo-size-hint = फोटोंचा आकार
library-second-window-hint = निवडलेला फोटो दुसऱ्या स्क्रीनवर मोठा दाखवा
library-second-window = दुसरी विंडो
library-focus-mode-hint = फक्त फोटो दाखवा, पॅनेलशिवाय
library-focus-mode = फोकस मोड
library-select-photo-first = आधी फोटो निवडा
library-compare = तुलना करा
library-compare-hint = दोन फोटो बाजूबाजूला तुलना करा
library-loupe = लूप
library-loupe-hint = निवडलेला फोटो मोठा दाखवा
library-grid-hint = लहान फोटो दाखवा
library-date-hint = वर्ष-महिना-दिवस
library-color-label = { $color ->
    [red] लाल
    [orange] केशरी
    [yellow] पिवळा
    [green] हिरवा
    [blue] निळा
    [purple] जांभळा
   *[magenta] मॅजेंटा
}

# Library details panel. Keyword paths and file names are user content.
library-select-photo-hint = रेटिंग देण्यासाठी किंवा फोल्डर्समध्ये जोडण्यासाठी फोटो निवडा.
library-double-click-hint = संपादित करण्यासाठी फोटोंवर, किंवा प्ले करण्यासाठी व्हिडिओवर डबल-क्लिक करा.
library-edits-menu-button = संपादन ⏷
library-folders-menu-button = फोल्डर्स ⏷
library-shared-no-edit = तुम्ही सामायिक प्रकल्पांचे यातील काही फोटो संपादित करू शकत नाही.
library-suggest-keywords = कीवर्ड्स सुचवा
library-suggest-keywords-hint = निवडलेल्या फोटोंसाठी AI ला कीवर्ड्स शोधू द्या
library-file-missing = फाइल गहाळ आहे
library-file = फाइल
library-jpeg = JPEG
library-taken = घेतले
library-size = आकार
# An example of a keyword below another one.
library-keyword-example-hint = Places/Italy
library-keyword-remove-hint = { $path }{ "\u000A" }काढण्यासाठी क्लिक करा
library-keyword-removable = { $name } ✖
library-keyword-removable-count = { $name } ({ $count }) ✖
library-new-folder-button = + नवीन फोल्डर
library-remove-from-folder = या फोल्डरमधून काढा
library-remove-from-folder-hint = फोटो लायब्ररीमध्ये आणि त्याच्या इतर फोल्डर्समध्ये राहतो

# Library capture-time dialog. Dates, offsets, and zone names are raw values;
# EXIF and XMP are technical tokens.
library-capture-time-title = { $count ->
    [one] { $count } फोटोंची
   *[other] { $count } फोटोंची
} कॅप्चर वेळ बदला
library-capture-time-originals-stay = मूळ फाइल्स जशा आहेत तशाच राहतात.
library-capture-time-local-unchanged = स्थानिक तारीख आणि वेळेची मूल्ये अपरिवर्तित राहतात.
library-unknown = अज्ञात
library-new-utc-offset = नवीन UTC ऑफसेट: { $offset }
library-capture-time-restore-original = त्याचा ऑफसेट आणि झोनसह मूळ फाइल मूल्य पुनर्संचयित करा.
library-capture-time-offset-error = +02:00 किंवा -05:30 सारखे ऑफसेट प्रविष्ट करा, किंवा ते रिकामे सोडा
library-capture-time-exact-error = 2025-12-31 18:30:00 सारखी तारीख आणि वेळ प्रविष्ट करा
library-reset-to-original = मूळवर रीसेट करा
library-move-by-amount = प्रमाणात हलवा
library-move-by-amount-hint = उदाहरणार्थ चुकीच्या वेळ झोनसह सहलीनंतर
library-later = नंतर
library-earlier = आधी
library-days = दिवस
library-hours = तास
library-minutes = मिनिटे
library-seconds = सेकंद
library-exact-time-of-photo = फोटोंची अचूक वेळ प्रविष्ट करा
library-exact-time-hint = उदाहरणार्थ फोटोत घड्याळाचे, किंवा दुसऱ्या कॅमेऱ्याचे
library-others-move-same = इतर त्याच प्रमाणात हलतात.
library-year-month-day-hours-minutes = वर्ष-महिना-दिवस तास:मिनिटे
library-change-utc-offset = UTC ऑफसेट बदला
library-change-utc-offset-hint = उदाहरणार्थ +02:00 किंवा -05:30. नावाचे झोन रूपांतरित केले जात नाहीत.
library-offset-empty-hint = ऑफसेट अज्ञात असताना रिकामे सोडा. स्थानिक वेळा अपरिवर्तित राहतात.
library-same-offset-all = तोच ऑफसेट प्रत्येक निवडलेल्या फोटोंवर लागू केला जातो.
library-previous-photo-hint = मागील फोटो
library-next-photo-hint = पुढील फोटो
library-photo = फोटो
library-now = आता
library-new = नवीन
library-stays-as-it-is = जसे आहे तसेच राहते
library-and-more = आणि { $count } अधिक
library-no-time-to-change = बदलण्यासाठी वेळ नाही, त्यामुळे ते जसे आहेत तसेच राहतात: { $count ->
    [one] { $count } फोटो
   *[other] { $count } फोटो
}
library-status-capture-time-changed = कॅप्चर वेळ बदलली: { $count ->
    [one] { $count } फोटो
   *[other] { $count } फोटो
}
library-status-capture-time-offset-changed = कॅप्चर वेळ ऑफसेट बदलला: { $count ->
    [one] { $count } फोटो
   *[other] { $count } फोटो
}
library-status-capture-time-reset = कॅप्चर वेळ रीसेट केली: { $count ->
    [one] { $count } फोटो
   *[other] { $count } फोटो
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
        [estimated] फाइल बदलापासून अंदाजित
        [edited] संपादित
       *[legacy] लीगसी
    }
    [offset-provenance] { $time } — { $offset }, { $provenance-kind ->
        [none] { "" }
        [exif] EXIF
        [xmp] XMP
        [estimated] फाइल बदलापासून अंदाजित
        [edited] संपादित
       *[legacy] लीगसी
    }
    [zone-provenance] { $time } — { $zone }, { $provenance-kind ->
        [none] { "" }
        [exif] EXIF
        [xmp] XMP
        [estimated] फाइल बदलापासून अंदाजित
        [edited] संपादित
       *[legacy] लीगसी
    }
   *[offset-zone-provenance] { $time } — { $offset }, { $zone }, { $provenance-kind ->
        [none] { "" }
        [exif] EXIF
        [xmp] XMP
        [estimated] फाइल बदलापासून अंदाजित
        [edited] संपादित
       *[legacy] लीगसी
    }
}

# Library comment thread. Author names and comment bodies are user content.
library-comments = टिप्पणी
library-comments-multiple = टिप्पणी एकावेळी एक फोटो संपादित केल्या जातात. त्याच्या टिप्पणी वाचण्यासाठी आणि लिहिण्यासाठी एक फोटो निवडा.
library-comments-video = या आवृत्तीमध्ये व्हिडिओंना टिप्पणी नसतात.
library-no-comments-yet = अद्याप कोणतीही टिप्पणी नाही.
library-comment-signed-hint = नवीन टिप्पणी “{ $author }” म्हणून स्वाक्षरित आहेत. सहयोग सेटिंग्जमध्ये नाव बदला.
library-write-comment = टिप्पणी लिहा
library-delete-comment-question = ही टिप्पणी हटवायची?
library-status-comment-added = टिप्पणी जोडली
library-status-comment-saved = टिप्पणी जतन केली
library-status-comment-deleted = टिप्पणी हटवली

# Library description and custom-field editors. { $field } and { $name } are
# stable keys or raw user content; custom field labels are user content.
library-description-field = { $field ->
    [title] शीर्षक
    [caption] कॅप्शन
    [creator] निर्माता
   *[copyright] कॉपीराइट
}
library-description-field-in-text = { $field ->
    [title] शीर्षक
    [caption] कॅप्शन
    [creator] निर्माता
   *[copyright] कॉपीराइट
}
library-gps-location-in-text = GPS स्थान
library-custom-field = कस्टम फील्ड
library-custom-field-in-text = “{ $name }”
library-remove-field-hint = { $field } काढा
library-status-description-changed = { $field-kind ->
    [fixed] { $field ->
        [title] शीर्षक
        [caption] कॅप्शन
        [creator] निर्माता
        [location] GPS
       *[copyright] कॉपीराइट
    }
    [custom] { $name }
   *[custom-missing] कस्टम फील्ड
} बदलले: { $count ->
    [one] { $count } फोटो
   *[other] { $count } फोटो
}
library-remove-field-question = { $count ->
    [one] { $count } फोटोंचा
   *[other] { $count } फोटोंचा
} { $field } काढायचा?
library-replace-field-question = { $count ->
    [one] { $count } फोटोंचा
   *[other] { $count } फोटोंचा
} { $field } बदलायचा?
library-description-question-text = त्यातील काहींना आधीच एक आहे.
library-fill-creator-copyright = निर्माता आणि कॉपीराइट भरा
library-fill-creator-copyright-hint = ते गहाळ असताना सेटिंग्जचे मजकूर वापरा
library-status-creator-copyright-changed = निर्माता आणि कॉपीराइट: { $count ->
    [one] { $count } फोटो
   *[other] { $count } फोटो
} बदलले
library-custom-fields-button = कस्टम फील्ड…
library-custom-fields-hint = इतर माहितीसाठी फील्ड जोडा, जसे क्लायंट किंवा जॉब नंबर
library-fill-in-menu = भरा ⏷
library-fill-in-hint = ज्यांना अद्याप मूल्य नाही अशा कस्टम फील्डसाठी टेम्पलेट वापरा
library-status-template-nothing = { $name }: भरण्यासाठी काहीही नव्हते
library-status-template-changed = { $name }: { $count ->
    [one] { $count } फोटो
   *[other] { $count } फोटो
} बदलले
library-error-gps-location = हे GPS स्थान नाही: 48.505, 2.26 सारखे अंश वापरा
library-different-values = वेगळी मूल्ये
library-location-hint = जसे 48.505, 2.26
library-error-find-photos-without-metadata = मेटाडेटाशिवाय फोटो शोधता आले नाहीत: { $technical-details }
library-error-read-photos-metadata = फोटोंचे मेटाडेटा वाचता आला नाही: { $technical-details }
library-template-added-hint = निर्माता किंवा कॉपीराइट नसलेल्या आयात केलेल्या फोटोंना जोडले.
library-your-name-hint = तुमचे नाव
library-copyright-hint = © { "{year}" } तुमचे नाव
library-year-hint = { "{year}" } हे वर्ष आहे ज्यात फोटो घेतला होता.

# Library photo merging. { $kind } and { $projection } are stable app-side
# keys; file names are raw values.
library-merge-to-hdr = HDR मध्ये विलीन करा…
library-merge-to-hdr-hint = वेगवेगळ्या एक्स्पोजरसह समान दृश्याच्या RAW फोटोंमधून एक फोटो बनवते. त्यात उजळ आणि गडद भागांमध्ये तपशील आहेत, आणि RAW फोटोसारखे संपादित केले जाऊ शकते
library-merge-to-panorama = पॅनोरामामध्ये विलीन करा…
library-merge-to-panorama-hint = ओव्हरलॅप करणाऱ्या RAW फोटोंमधून एक रुंद फोटो बनवते. RAW फोटोसारखे संपादित केले जाऊ शकते
library-status-merge-wait = इतर फोटो विलीन होईपर्यंत थांबा
library-status-merge-select-two = किमान दोन वेगळे फोटो निवडा
library-merge-title = { $count ->
    [one] { $count } फोटो
   *[other] { $count } फोटो
} { $kind ->
    [hdr] HDR
   *[panorama] पॅनोरामा
} मध्ये विलीन करा
library-merge-saved-as = ते फोटोंच्या शेजारी DNG फाइल म्हणून जतन केले आहे. ते जसे आहेत तसेच राहतात.
library-merge-problem-raw-only = फक्त RAW फोटो विलीन केले जाऊ शकतात
library-merge-problem-too-many = जास्तीत जास्त { $max } फोटो निवडा
library-merge-problem-cameras = फोटो वेगवेगळ्या कॅमेऱ्यांचे आहेत
library-status-merging = फोटो विलीन करत आहे…
library-status-merging-stopped = विलीन करणे थांबवले होते
library-error-merge = फोटो विलीन करता आले नाहीत: { $technical-details }
library-merge-progress = फोटो विलीन करत आहे
library-hdr-description = नवीन फोटो मध्यम एक्स्पोजरसारखा दिसतो, पण उजळ आणि गडद भागांमध्ये तपशील ठेवतो. डेव्हलप मध्ये, ते दाखवण्यासाठी Exposure कमी करा आणि Shadows वाढवा.
library-hdr-align = फोटो संरेखित करा
library-hdr-align-hint = ट्रायपॉडशिवाय घेतलेल्या फोटोंसाठी
library-hdr-remove-movement = हालचाल काढा
library-hdr-remove-movement-hint = फक्त एक फोटो वापरते जिथे काहीतरी हलले, उदाहरणार्थ लोक किंवा पाने
library-panorama-description = फोटो ओव्हरलॅप केले पाहिजेत, सर्वोत्तम एकतृतीयांशाने, आणि समान ठिकाणाहून घेतले पाहिजेत. त्यांचा क्रम महत्त्वाचा नाही.
library-projection = प्रोजेक्शन
library-projection-name = { $projection ->
    [automatic] स्वयंचलित
    [perspective] पर्स्पेक्टिव्ह
    [cylinder] सिलिंडर
   *[sphere] गोल
}
library-projection-hint = { $projection ->
    [automatic] फोटो किती दाखवतात यावरून प्रोजेक्शन निवडते
    [perspective] सर्व सरळ रेषा सरळ राहतात. अरुंद दृश्यांसाठी
    [cylinder] उभ्या रेषा सरळ राहतात. रुंद दृश्यांसाठी
   *[sphere] रुंद आणि उंच दृश्यांसाठी, सर्व बाजूंपर्यंत
}
library-panorama-crop = रिकाम्या कडा क्रॉप करा
library-panorama-crop-hint = पॅनोरामाच्या कडा सरळ नाहीत. त्याशिवाय, त्याच्या आसपासचे भाग काळे असतात
library-status-merged = { $name } मध्ये विलीन केले{ $not-aligned-kind ->
    [zero] { "" }
   *[nonzero] { ". " }{ $not-aligned ->
        [one] { $not-aligned } फोटो
       *[other] { $not-aligned } फोटो
    } संरेखित करता आले नाहीत
}

# Library missing-file search. Paths and reasons are raw values. { $state } is
# "stopped" or "finished"; the *-kind arguments are "zero" or "nonzero".
library-find-missing-file = गहाळ फाइल शोधा…
library-find-missing-file-hint = फाइल आता कुठे आहे ते निवडा. त्याच प्रकारे हलवलेले इतर गहाळ फोटोही आढळतात
library-search-folder-button = गहाळ फाइल्ससाठी फोल्डर शोधा…
library-search-folder-hint = नाव आणि सामग्रीनुसार लायब्ररीच्या सर्व गहाळ फाइल्स फोल्डर आणि त्याच्या उपफोल्डर्समध्ये शोधते
library-missing-files = गहाळ फाइल्स: { $count }
library-missing-files-hint = त्यांच्या फाइल्स हलवल्या, नाव बदलल्या किंवा हटवल्या होत्या, किंवा त्यांची डिस्क कनेक्टलेली नाही
library-show-only-these = फक्त हे दाखवा
library-status-wait-search-import = सध्याचा शोध किंवा आयात पूर्ण होईपर्यंत थांबा
library-status-looking-for-missing = गहाळ फाइल्स शोधत आहे…
library-error-check-files = फाइल्स तपासता आल्या नाहीत: { $technical-details }
library-error-no-file-found = कोणतीही फाइल पुन्हा सापडली नाही: { $technical-details }
library-stop-search = शोध थांबवा
library-progress-of = { $total } पैकी { $done }
library-status-search-result = { $state ->
    [stopped] शोध थांबवला
   *[finished] शोध पूर्ण
}: { $found ->
    [one] { $found } फोटो
   *[other] { $found } फोटो
} पुन्हा सापडले{ $companions-kind ->
    [zero] { "" }
   *[nonzero] { ", " }RAW फोटोंचे { $companions } JPEG
}{ $missing-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $missing } अजूनही गहाळ
}{ $failed-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $failed } वाचले नाहीत
}{ $details-kind ->
    [zero] { "" }
   *[nonzero] { ": " }{ $technical-details }
}
library-find-file-dialog-title = { $name } शोधा
library-search-folder-dialog-title = गहाळ फाइल्ससाठी फोल्डर शोधा

# Library RAW+JPEG pairs.
library-combine-pairs = RAW आणि JPEG एकत्र करा
library-combine-pairs-hint = समान नावाचे निवडलेले RAW आणि JPEG किंवा HEIC फोटो एक फोटो बनतात, जर ते समान फोल्डरमध्ये असतील किंवा एकाच वेळी घेतले होते. फाइल्स जिथे आहेत तिथेच राहतात
library-separate-pairs = RAW आणि JPEG वेगळे करा
library-separate-pairs-hint = JPEG समान मेटाडेटासह पण संपादनाशिवाय स्वतःचा फोटो बनतो
library-error-find-pairs = RAW आणि JPEG जोड्या शोधता आल्या नाहीत: { $technical-details }
library-status-pairs-not-combined-copies = एकत्र केले नाही, कारण JPEG ला व्हर्च्युअल प्रती आहेत. आधी त्या काढा
library-status-pairs-none-selected = समान नावाचे कोणतेही RAW आणि JPEG फोटो निवडले नाहीत
library-status-pairs-combined = RAW आणि JPEG एकत्र केले: { $count ->
    [one] { $count } फोटो
   *[other] { $count } फोटो
}
library-error-combine-pairs = RAW आणि JPEG एकत्र करता आले नाहीत: { $technical-details }
library-pair-question-title = { $count ->
    [one] { $count } फोटोंचे
   *[other] { $count } फोटोंचे
} RAW आणि JPEG एकत्र करायचे?
library-pair-question-text = RAW आणि JPEG फोटोंना वेगळी रेटिंग, लेबल, ध्वज किंवा मजकूर आहेत, किंवा JPEG ला संपादन आहे. तुम्हाला कोणते ठेवायचे आहेत? दोन्हीचे कीवर्ड्स आणि फोल्डर्स ठेवले जातात.
action-combine = एकत्र करा
library-pair-raw-choice = RAW फोटोंचे
library-pair-raw-hint = JPEG फोटोंचे संपादन हटवले जाते. हे पूर्ववत करता येत नाही.
library-pair-jpeg-choice = JPEG फोटोंचे
library-pair-jpeg-hint = जर त्याला संपादन असेल, तर ते RAW फोटोंचे बदलतात, जे इतिहासात राहतात. ते RAW फोटोंवर वेगळे दिसू शकतात.
library-error-separate-pairs = RAW आणि JPEG वेगळे करता आले नाहीत: { $technical-details }
library-status-pairs-separated = RAW आणि JPEG वेगळे केले: { $count ->
    [one] { $count } फोटो
   *[other] { $count } फोटो
}{ $failed-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $failed } अयशस्वी
}{ $details-kind ->
    [zero] { "" }
   *[nonzero] { ": " }{ $technical-details }
}

# Library similar-photo search and review. { $state } is "stopped", "no-new",
# "none", or "found"; { $choice } is "skip", "replace", or "keep-both"; the
# *-kind and sep-* arguments are stable app-side keys.
library-status-looking-for-similar = समान फोटो शोधत आहे…
library-error-find-similar = समान फोटो शोधता आले नाहीत: { $technical-details }
library-similar-photos-button = समान फोटो: { $count ->
    [one] { $count } गट
   *[other] { $count } गट
}…
library-show-kept-button = आधी ठेवलेले { $count ->
    [one] { $count } फोटो
   *[other] { $count } फोटो
} दाखवा…
library-show-kept-hint = तुम्हाला ठेवायचे होते अशा समान फोटोंबद्दल पुन्हा ठरवा
library-similar-stop-hint = आधीच तुलना केलेले फोटो पुढच्या वेळी पुन्हा वाचले जात नाहीत
library-similar-progress-hint = समान फोटो शोधत आहे
library-status-similar-found = { $state ->
    [stopped] समान फोटोंचा शोध थांबवला. पुढचा तेथून सुरू होतो
    [no-new] { $count ->
        [one] { $count } फोटोंमध्ये
       *[other] { $count } फोटोंमध्ये
    } कोणतेही नवीन समान फोटो नाहीत
    [none] { $count ->
        [one] { $count } फोटोंमध्ये
       *[other] { $count } फोटोंमध्ये
    } कोणतेही समान फोटो नाहीत
   *[found] { $groups ->
        [one] { $groups } गट
       *[other] { $groups } गट
    } समान फोटोंचे { $count ->
        [one] { $count } फोटोंमध्ये
       *[other] { $count } फोटोंमध्ये
    }
}{ $kept-kind ->
    [zero] { "" }
   *[nonzero] { ", " }आधी { $kept } ठेवले
}{ $left-out-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $left-out } तुलना करता आले नाहीत
}
library-similar-choice-name = { $choice ->
    [skip] काढा
    [replace] बदला
   *[keep-both] दोन्ही ठेवा
}
library-similar-choice-description = { $choice ->
    [skip] फक्त डावीकडील फोटो ठेवा
    [replace] उजव्या फोटोंची फाइल, डाव्याची संपादन
   *[keep-both] दोन्ही राहतात, आणि पुन्हा एकत्र आढळले जात नाहीत
}
library-similar-choice-key-hint = { $choice ->
    [skip] तुम्ही लागू करता तेव्हा उजवीकडील फोटो लायब्ररीतून काढला जातो.
    [replace] डावा फोटो त्याची फाइल वगळता सर्व काही ठेवतो. उजवीकडील नोंद तिच्या स्वतःच्या संपादनासह काढली जाते. मागील फाइल डिस्कवर राहते.
   *[keep-both] त्यातील एकाला दुसरी फाइल मिळेपर्यंत.
} तसेच की { $number }
library-similar-choice-disabled-hint = RAW फाइल आणि दुसरा फॉरमॅट एकमेकांची जागा घेऊ शकत नाहीत, आणि RAW आणि JPEG फाइल consisting फोटो देखील नाही
library-similar-kept-before = आधी ठेवले
library-similar-undecided = अनिर्णित
library-similar-stays = राहते
library-similar-similar = समान
library-similar-better-hint = ते डावीकडील फोटोंच्या जागी राहते, आणि तुम्ही त्याबद्दल नंतर ठरवता
library-similar-remove-rest = उर्वरित काढा
library-similar-remove-rest-hint = या गटातील तुम्ही ज्यांच्याबद्दल ठरवले नाही ते सर्व फोटो काढा. तुम्ही तुमच्या निवडी लागू करण्यापूर्वी काहीही होत नाही
library-similar-measuring = शार्पनेस तुलना करत आहे…
library-similar-undecided-count = { $count } अनिर्णित
library-similar-apply = निवडी लागू करा
library-similar-apply-confirm = निवडी लागू करा…
library-similar-apply-disabled-hint = अद्याप कोणत्याही निवडी नाहीत. अनिर्णित फोटो राहतात
library-similar-decisions-summary = काढा: { $removed } · बदला: { $replaced } · ठेवा: { $kept }
library-status-similar-applied = समान फोटो: { $replaced-kind ->
    [zero] { "" }
   *[nonzero] { $replaced } बदलले
}{ $removed-kind ->
    [zero] { "" }
   *[nonzero] { $sep-removed ->
        [yes] { ", " }
       *[no] { "" }
    }{ $removed } काढले
}{ $kept-kind ->
    [zero] { "" }
   *[nonzero] { $sep-kept ->
        [yes] { ", " }
       *[no] { "" }
    }{ $kept } ठेवले
}
library-similar-question-text = { $replaced-kind ->
    [zero] { "" }
   *[nonzero] { $replaced ->
        [one] { $replaced } फोटो
       *[other] { $replaced } फोटो
    } दुसरी फाइल वापरतील आणि संपादन ठेवतील.
}{ $removed-kind ->
    [zero] { "" }
   *[nonzero] { $sep-removed ->
        [yes] { " " }
       *[no] { "" }
    }{ $removed ->
        [one] { $removed } फोटो
       *[other] { $removed } फोटो
    } व्हर्च्युअल प्रती, संपादन, रेटिंग आणि कीवर्ड्ससह काढले जातील.
}{ $kept-kind ->
    [zero] { "" }
   *[nonzero] { $sep-kept ->
        [yes] { " " }
       *[no] { "" }
    }{ $kept ->
        [one] { $kept } फोटो
       *[other] { $kept } फोटो
    } ठेवले जातील, आणि पुन्हा समान म्हणून आढळले जाणार नाहीत.
}
library-similar-close-question = { $count ->
    [one] { $count } निवड
   *[other] { $count } निवडी
} लागू न करता बंद करायचे?
library-similar-close-text = सर्व फोटो जसे आहेत तसेच राहतात.
action-close = बंद करा
library-similar-apply-question = { $count ->
    [one] { $count } निवड
   *[other] { $count } निवडी
} लागू करायच्या?
action-apply = लागू करा
library-similar-undo-hint = Lumenark बंद करेपर्यंत तुम्ही हे पूर्ववत करू शकता.
library-similar-undo-hover-hint = Lumenark बंद करेपर्यंत तुम्ही हे पूर्ववत करू शकता
library-similar-show-kept-button = आधी ठेवलेले { $count } दाखवा…
library-similar-show-kept-hint = तुम्हाला ठेवायचे होते अशा समान फोटोंसह पुन्हा शोधा
library-similar-keep-files = काढलेल्या फाइल्स डिस्कवर ठेवा
library-similar-trash-files = काढलेल्या फाइल्स ट्रॅशमध्ये हलवा
library-similar-trash-warning = ⚠ मूळ, XMP साइडकार आणि RAW फोटोंच्या JPEG फाइल्स त्यांची फोल्डर्स सोडतात. तुम्ही हे पूर्ववत करू शकत नाही, आणि नंतर लायब्ररीचे मागील बदलही पूर्ववत करता येत नाहीत
library-status-similar-wait-loaded = दोन्ही फोटो लोड होईपर्यंत थांबा, नंतर पुन्हा प्रयत्न करा
library-error-similar-save-edits = काहीही बदलले नाही, कारण संपादन जतन अयशस्वी: { $technical-details }
library-similar-all-photos = सर्व फोटो
library-similar-all-photos-hint = सर्व फोटोंवर परत (Esc)
library-similar-group-of = { $groups } पैकी गट { $group }, { $count ->
    [one] { $count } फोटो
   *[other] { $count } फोटो
}
library-similar-identical = फाइल्स समान आहेत
library-similar-look-alike = ते समान दिसतात. हे प्रत, किंवा समान विषयाचा दुसरा फोटो असू शकतो
library-similar-not-compared = तुलना केली नाही: { $count ->
    [one] { $count } फोटो
   *[other] { $count } फोटो
}
library-similar-missing-files = गहाळ असलेल्या फाइल्स: { $count }
library-similar-not-read = वाचले नाही
library-similar-apply-first = आधी तुमच्या निवडी लागू करा
library-similar-video = व्हिडिओ

# Library undo and redo. { $step } is the stable LibraryStepKind key; { $verb } and
# { $travel } are the stable keys "undo" or "redo".
library-undo = पूर्ववत करा
library-redo = पुन्हा करा
library-undo-hint = { $travel ->
    [undo] पूर्ववत करा
   *[redo] पुन्हा करा
}: { $step ->
    [add-to-folder] फोल्डरमध्ये जोडत आहे
    [remove-from-folder] फोल्डरमधून काढत आहे
    [create-folder] फोल्डर तयार करत आहे
    [create-smart-folder] स्मार्ट फोल्डर तयार करत आहे
    [create-project] प्रकल्प तयार करत आहे
    [project-settings] प्रकल्प सेटिंग्ज
    [change-smart-folder] स्मार्ट फोल्डर बदलत आहे
    [move-folder] फोल्डर हलवत आहे
    [rename-folder] फोल्डरचे नाव बदलत आहे
    [delete-folder] फोल्डर हटवत आहे
    [add-keyword] कीवर्ड जोडत आहे
    [create-keyword] कीवर्ड तयार करत आहे
    [remove-keyword] कीवर्ड काढत आहे
    [rename-keyword] कीवर्डचे नाव बदलत आहे
    [move-keyword] कीवर्ड हलवत आहे
    [merge-keywords] कीवर्ड्स विलीन करत आहे
    [delete-keyword] कीवर्ड हटवत आहे
    [custom-field] कस्टम फील्ड
    [metadata-template] मेटाडेटा टेम्पलेट
    [remove-from-library] लायब्ररीतून काढत आहे
    [resolve-similar] समान फोटोंबद्दल ठरवत आहे
    [rating] रेटिंग
    [label] लेबल
    [flag] ध्वज
    [title] शीर्षक
    [caption] कॅप्शन
    [creator] निर्माता
    [copyright] कॉपीराइट
    [location] स्थान
    [creator-and-copyright] निर्माता आणि कॉपीराइट
    [capture-time] कॅप्चर वेळ
    [capture-time-offset] कॅप्चर वेळ ऑफसेट
    [import] आयात
   *[reset-capture-time] कॅप्चर वेळ रीसेट करत आहे
}
library-nothing-to-undo = { $travel ->
    [undo] पूर्ववत करण्यासाठी काहीही नाही
   *[redo] पुन्हा करण्यासाठी काहीही नाही
}
library-status-nothing-to-travel = { $travel ->
    [undo] लायब्ररीमध्ये पूर्ववत करण्यासाठी काहीही नाही
   *[redo] लायब्ररीमध्ये पुन्हा करण्यासाठी काहीही नाही
}
library-status-travel = { $verb ->
    [undo] पूर्ववत केले
   *[redo] पुन्हा केले
}: { $step ->
    [add-to-folder] फोल्डरमध्ये जोडत आहे
    [remove-from-folder] फोल्डरमधून काढत आहे
    [create-folder] फोल्डर तयार करत आहे
    [create-smart-folder] स्मार्ट फोल्डर तयार करत आहे
    [create-project] प्रकल्प तयार करत आहे
    [project-settings] प्रकल्प सेटिंग्ज
    [change-smart-folder] स्मार्ट फोल्डर बदलत आहे
    [move-folder] फोल्डर हलवत आहे
    [rename-folder] फोल्डरचे नाव बदलत आहे
    [delete-folder] फोल्डर हटवत आहे
    [add-keyword] कीवर्ड जोडत आहे
    [create-keyword] कीवर्ड तयार करत आहे
    [remove-keyword] कीवर्ड काढत आहे
    [rename-keyword] कीवर्डचे नाव बदलत आहे
    [move-keyword] कीवर्ड हलवत आहे
    [merge-keywords] कीवर्ड्स विलीन करत आहे
    [delete-keyword] कीवर्ड हटवत आहे
    [custom-field] कस्टम फील्ड
    [metadata-template] मेटाडेटा टेम्पलेट
    [remove-from-library] लायब्ररीतून काढत आहे
    [resolve-similar] समान फोटोंबद्दल ठरवत आहे
    [rating] रेटिंग
    [label] लेबल
    [flag] ध्वज
    [title] शीर्षक
    [caption] कॅप्शन
    [creator] निर्माता
    [copyright] कॉपीराइट
    [location] स्थान
    [creator-and-copyright] निर्माता आणि कॉपीराइट
    [capture-time] कॅप्चर वेळ
    [capture-time-offset] कॅप्चर वेळ ऑफसेट
    [import] आयात
   *[reset-capture-time] कॅप्चर वेळ रीसेट करत आहे
}{ $count-kind ->
    [nodes] { "" }
    [nothing] { ", " }बदलण्यासाठी काहीही उरले नाही
   *[count] { ", " }{ $count ->
        [one] { $count } फोटो
       *[other] { $count } फोटो
    }
}

# Library removal and trash. Paths and reasons are raw values. { $note-kind } is
# "zero", "told", or "told-and-deleted".
library-undo-import-question = { $count ->
    [one] { $count } फोटोंची
   *[other] { $count } फोटोंची
} आयात पूर्ववत करायची?
library-undo-import-text = ते लायब्ररीतून काढले जातात, आयातीपासून तुम्ही बदललेल्या सर्व गोष्टींसह. त्यांच्या फाइल्स डिस्कवर राहतात, आणि लायब्ररीकडे आधी असलेले फोटो जसे आहेत तसेच राहतात. पुन्हा करा सर्व काही परत आणते, जोपर्यंत तुम्ही लायब्ररीमध्ये दुसरे काही बदलत नाही किंवा Lumenark बंद करत नाही.{ $note-kind ->
    [zero] { "" }
    [told] { " " }सामायिक प्रकल्प असलेले इतरांना सांगितले जाते, आणि त्यांच्या फाइल्सही राहतात.
   *[told-and-deleted] { " " }सामायिक प्रकल्प असलेल्यांना सांगितले जाते, आणि त्यांनी मिळवलेल्या फाइल्स त्यांच्या ट्रॅशमध्ये जातात.
}
library-undo-import-confirm = आयात पूर्ववत करा
library-undo-import-decline = फोटो ठेवा
library-remove-question = { $count ->
    [one] { $count } फोटो
   *[other] { $count } फोटो
} लायब्ररीतून काढायचे?
library-remove-text = त्यांचे संपादन, रेटिंग आणि कीवर्ड्स हटवले जातात. Lumenark बंद करेपर्यंत तुम्ही हे पूर्ववत करू शकता. फाइल्स डिस्कवर राहतात. फोटो फक्त येथे लपवण्यासाठी, त्याऐवजी फोल्डरमधून काढा.{ $note-kind ->
    [zero] { "" }
    [told] { " " }सामायिक प्रकल्प असलेले इतरांना सांगितले जाते, आणि त्यांच्या फाइल्सही राहतात.
   *[told-and-deleted] { " " }सामायिक प्रकल्प असलेल्यांना सांगितले जाते, आणि त्यांनी मिळवलेल्या फाइल्स त्यांच्या ट्रॅशमध्ये जातात.
}
library-remove-confirm = लायब्ररीतून काढा
library-status-removed-from-library = लायब्ररीतून काढले { $count ->
    [one] { $count } फोटो
   *[other] { $count } फोटो
}
library-error-save-edits = संपादन जतन करता आले नाही: { $technical-details }
library-trash-question = { $count ->
    [one] { $count } फोटो
   *[other] { $count } फोटो
} ट्रॅशमध्ये हलवायचे?
library-trash-text = मूळ फोटो, अस्तित्वात असलेले XMP साइडकार (दोन्ही नामकरण conventions), आणि त्यांच्या साइडकारसह RAW+JPEG साथीदार OS ट्रॅश/रीसायकल बिनमध्ये हलवले जातात, कायमचे हटवले जात नाहीत. फोटोंच्या सर्व फाइल्स यशस्वीरित्या हलल्यानंतर, त्याच्या कॅटलॉग नोंदी, संपादन, रेटिंग आणि कीवर्ड्स काढले जातात. न निवडलेल्या व्हर्च्युअल प्रतींसह सामायिक मूळ वगळले जातात. जर आयात, पाहिलेले फोल्डर्स, निर्यात, साइडकार लेखन किंवा फोटो लोड सक्रिय असतील, तर Lumenark तुम्हाला थांबायला आणि पुन्हा प्रयत्न करायला सांगते. Lumenark ही क्रिया पूर्ववत करू शकत नाही आणि लायब्ररी पूर्ववत/पुन्हा करा इतिहास साफ करते. जर फाइल अयशस्वी झाली, तर आधीच फाइल्स ट्रॅशमध्ये असू शकतात; अहवाल त्यांची यादी करतो. OS मधून पुनर्प्राप्त करा आणि पुन्हा आयात करा{ $note-kind ->
    [zero] { "" }
    [told] { " " }सामायिक प्रकल्प असलेले इतरांना सांगितले जाते, आणि त्यांच्या फाइल्सही राहतात.
   *[told-and-deleted] { " " }सामायिक प्रकल्प असलेल्यांना सांगितले जाते, आणि त्यांनी मिळवलेल्या फाइल्स त्यांच्या ट्रॅशमध्ये जातात.
}
action-move-to-trash = ट्रॅशमध्ये हलवा
library-trash-warning = ⚠ फाइल्स त्यांची सध्याची फोल्डर्स सोडतात. हे कॅटलॉग-फक्त काढण्यापासून वेगळे आहे
library-error-trash-save-edits = फाइल्स हलवल्या नाहीत कारण संपादन जतन अयशस्वी: { $technical-details }
library-error-files-not-moved-busy = फाइल्स हलवल्या नाहीत: आयात, पाहिलेले फोल्डर्स, निर्यात, साइडकार लेखन आणि फोटो लोड पूर्ण होईपर्यंत थांबा, नंतर पुन्हा प्रयत्न करा
library-status-trash = { $removed-kind ->
    [zero] लायब्ररीतून कोणतेही फोटो काढले नाहीत
   *[nonzero] ट्रॅशमध्ये हलवले { $removed ->
        [one] { $removed } फोटो
       *[other] { $removed } फोटो
    }
}{ $failed-kind ->
    [zero] { " (" }{ $files } फाइल्स{ ")" }
   *[nonzero] { "; " }{ $failed ->
        [one] { $failed } फोटो
       *[other] { $failed } फोटो
    } अयशस्वी
}{ $details-kind ->
    [zero] { "" }
   *[nonzero] { ": " }{ $problem-kind ->
        [refresh-failed] फाइल्स हलवल्या गेल्या, पण लायब्ररी रिफ्रेश अयशस्वी: { $technical-details }
        [recheck-photo-failed] प्रक्रिया करण्यापूर्वी फोटो पुन्हा तपासता आला नाही: { $technical-details }
        [changed-before-processing] प्रक्रिया करण्यापूर्वी कॅटलॉग किंवा फाइल्स बदलल्या. त्याच्या नोंदी ठेवल्या; ट्रॅश क्रिया पुन्हा प्रयत्न करा
        [catalog-changed-during-move] फाइल्स हलवताना कॅटलॉग बदलला. त्याच्या नोंदी ठेवल्या; आणखी फाइल्स हलवल्या नाहीत
        [recheck-catalog-failed] फाइल्स हलवताना कॅटलॉग पुन्हा तपासता आला नाही: { $technical-details }. त्याच्या नोंदी ठेवल्या; आणखी फाइल्स हलवल्या नाहीत
        [move-failed] { $problem-path } ट्रॅशमध्ये हलवता आला नाही: { $technical-details }
        [catalog-changed-retry] फाइल्स हलवताना कॅटलॉग बदलला. त्याच्या नोंदी ठेवल्या; ट्रॅश क्रिया पुन्हा प्रयत्न करा
        [catalog-remove-failed] फाइल्स ट्रॅशमध्ये हलवल्या गेल्या, पण कॅटलॉग नोंदी काढणे अयशस्वी: { $technical-details }
        [same-file-as-companion] मूळ आणि त्याचा साथीदार एकच फाइल आहेत
        [compare-companion-failed] मूळ आणि त्याचा साथीदार तुलना करता आला नाही: { $technical-details }
        [inspect-sidecars-failed] { $problem-path } साठी साइडकार तपासता आले नाहीत: { $technical-details }
        [sidecar-cataloged-as-photo] साइडकार { $problem-path } फोटो { $problem-other } म्हणूनही कॅटलॉग केले आहे
        [check-sidecar-cataloged-failed] साइडकार { $problem-path } कॅटलॉग केले आहे का ते तपासता आले नाही: { $technical-details }
        [check-sidecar-ownership-failed] { $problem-path } साठी साइडकार मालकी तपासता आली नाही: { $technical-details }
        [sidecar-shared] साइडकार { $problem-path } { $problem-other } द्वारेही वापरला जातो; तो सामायिक करणाऱ्या प्रत्येक फोटो निवडा
        [file-shared] { $problem-path } { $problem-other } (कॅटलॉग ID { $problem-catalog-id }) द्वारेही वापरला जातो. ट्रॅशमध्ये हलवण्यापूर्वी प्रत्येक व्हर्च्युअल प्रत आणि संदर्भ निवडा
        [not-regular-file] { $problem-path } नियमित फाइल नाही
        [file-missing] { $problem-path } गहाळ आहे
        [file-inaccessible] { $problem-path } प्रवेश करता येत नाही: { $technical-details }
        [check-shared-failed] { $problem-path } सामायिक आहे का ते तपासता आले नाही: { $technical-details }
        [duplicate-path-in-plan] { $problem-path } ला डिलीट योजनेत एकापेक्षा जास्त पथ आहेत; प्रभावित युनिट्ससाठी कोणतीही फाइल हलवली नाही
        [same-file-check-failed] { $problem-path } आणि { $problem-other } एकच फाइल आहेत का ते तपासता आले नाही: { $technical-details }; प्रभावित युनिट्ससाठी कोणतीही फाइल हलवली नाही
       *[raw] { $technical-details }
    }
}
library-trash-report-title = ⚠ ट्रॅश क्रियेकडे लक्ष देण्याची आवश्यकता आहे
library-trash-report-text = अयशस्वी फोटो लायब्ररीमध्ये राहतात. आधीच हलवलेल्या फाइल्स OS ट्रॅशमध्ये आहेत आणि Lumenark द्वारे परत घेता येत नाहीत
library-trash-failure = { $path }{ "\u000A" }तांत्रिक तपशील: { $problem-kind ->
    [refresh-failed] फाइल्स हलवल्या गेल्या, पण लायब्ररी रिफ्रेश अयशस्वी: { $technical-details }
    [recheck-photo-failed] प्रक्रिया करण्यापूर्वी फोटो पुन्हा तपासता आला नाही: { $technical-details }
    [changed-before-processing] प्रक्रिया करण्यापूर्वी कॅटलॉग किंवा फाइल्स बदलल्या. त्याच्या नोंदी ठेवल्या; ट्रॅश क्रिया पुन्हा प्रयत्न करा
    [catalog-changed-during-move] फाइल्स हलवताना कॅटलॉग बदलला. त्याच्या नोंदी ठेवल्या; आणखी फाइल्स हलवल्या नाहीत
    [recheck-catalog-failed] फाइल्स हलवताना कॅटलॉग पुन्हा तपासता आला नाही: { $technical-details }. त्याच्या नोंदी ठेवल्या; आणखी फाइल्स हलवल्या नाहीत
    [move-failed] { $problem-path } ट्रॅशमध्ये हलवता आला नाही: { $technical-details }
    [catalog-changed-retry] फाइल्स हलवताना कॅटलॉग बदलला. त्याच्या नोंदी ठेवल्या; ट्रॅश क्रिया पुन्हा प्रयत्न करा
    [catalog-remove-failed] फाइल्स ट्रॅशमध्ये हलवल्या गेल्या, पण कॅटलॉग नोंदी काढणे अयशस्वी: { $technical-details }
    [same-file-as-companion] मूळ आणि त्याचा साथीदार एकच फाइल आहेत
    [compare-companion-failed] मूळ आणि त्याचा साथीदार तुलना करता आला नाही: { $technical-details }
    [inspect-sidecars-failed] { $problem-path } साठी साइडकार तपासता आले नाहीत: { $technical-details }
    [sidecar-cataloged-as-photo] साइडकार { $problem-path } फोटो { $problem-other } म्हणूनही कॅटलॉग केले आहे
    [check-sidecar-cataloged-failed] साइडकार { $problem-path } कॅटलॉग केले आहे का ते तपासता आले नाही: { $technical-details }
    [check-sidecar-ownership-failed] { $problem-path } साठी साइडकार मालकी तपासता आली नाही: { $technical-details }
    [sidecar-shared] साइडकार { $problem-path } { $problem-other } द्वारेही वापरला जातो; तो सामायिक करणाऱ्या प्रत्येक फोटो निवडा
    [file-shared] { $problem-path } { $problem-other } (कॅटलॉग ID { $problem-catalog-id }) द्वारेही वापरला जातो. ट्रॅशमध्ये हलवण्यापूर्वी प्रत्येक व्हर्च्युअल प्रत आणि संदर्भ निवडा
    [not-regular-file] { $problem-path } नियमित फाइल नाही
    [file-missing] { $problem-path } गहाळ आहे
    [file-inaccessible] { $problem-path } प्रवेश करता येत नाही: { $technical-details }
    [check-shared-failed] { $problem-path } सामायिक आहे का ते तपासता आले नाही: { $technical-details }
    [duplicate-path-in-plan] { $problem-path } ला डिलीट योजनेत एकापेक्षा जास्त पथ आहेत; प्रभावित युनिट्ससाठी कोणतीही फाइल हलवली नाही
    [same-file-check-failed] { $problem-path } आणि { $problem-other } एकच फाइल आहेत का ते तपासता आले नाही: { $technical-details }; प्रभावित युनिट्ससाठी कोणतीही फाइल हलवली नाही
   *[raw] { $technical-details }
}{ $moved-kind ->
    [zero] { "" }
   *[nonzero] { "\u000A" }आधीच ट्रॅशमध्ये हलवले:{ $moved }
}
library-trash-see-report = अहवाल पहा
# problem-kind is a stable TrashProblem key; problem-path, problem-other, and
# problem-catalog-id are raw payloads; technical-details is the raw OS or
# service diagnostic. The "Technical details: " prefix matches the previous
# TechnicalDetails wrapper used at the refresh-error display site.
trash-problem-text = तांत्रिक तपशील: { $problem-kind ->
    [refresh-failed] फाइल्स हलवल्या गेल्या, पण लायब्ररी रिफ्रेश अयशस्वी: { $technical-details }
    [recheck-photo-failed] प्रक्रिया करण्यापूर्वी फोटो पुन्हा तपासता आला नाही: { $technical-details }
    [changed-before-processing] प्रक्रिया करण्यापूर्वी कॅटलॉग किंवा फाइल्स बदलल्या. त्याच्या नोंदी ठेवल्या; ट्रॅश क्रिया पुन्हा प्रयत्न करा
    [catalog-changed-during-move] फाइल्स हलवताना कॅटलॉग बदलला. त्याच्या नोंदी ठेवल्या; आणखी फाइल्स हलवल्या नाहीत
    [recheck-catalog-failed] फाइल्स हलवताना कॅटलॉग पुन्हा तपासता आला नाही: { $technical-details }. त्याच्या नोंदी ठेवल्या; आणखी फाइल्स हलवल्या नाहीत
    [move-failed] { $problem-path } ट्रॅशमध्ये हलवता आला नाही: { $technical-details }
    [catalog-changed-retry] फाइल्स हलवताना कॅटलॉग बदलला. त्याच्या नोंदी ठेवल्या; ट्रॅश क्रिया पुन्हा प्रयत्न करा
    [catalog-remove-failed] फाइल्स ट्रॅशमध्ये हलवल्या गेल्या, पण कॅटलॉग नोंदी काढणे अयशस्वी: { $technical-details }
    [same-file-as-companion] मूळ आणि त्याचा साथीदार एकच फाइल आहेत
    [compare-companion-failed] मूळ आणि त्याचा साथीदार तुलना करता आला नाही: { $technical-details }
    [inspect-sidecars-failed] { $problem-path } साठी साइडकार तपासता आले नाहीत: { $technical-details }
    [sidecar-cataloged-as-photo] साइडकार { $problem-path } फोटो { $problem-other } म्हणूनही कॅटलॉग केले आहे
    [check-sidecar-cataloged-failed] साइडकार { $problem-path } कॅटलॉग केले आहे का ते तपासता आले नाही: { $technical-details }
    [check-sidecar-ownership-failed] { $problem-path } साठी साइडकार मालकी तपासता आली नाही: { $technical-details }
    [sidecar-shared] साइडकार { $problem-path } { $problem-other } द्वारेही वापरला जातो; तो सामायिक करणाऱ्या प्रत्येक फोटो निवडा
    [file-shared] { $problem-path } { $problem-other } (कॅटलॉग ID { $problem-catalog-id }) द्वारेही वापरला जातो. ट्रॅशमध्ये हलवण्यापूर्वी प्रत्येक व्हर्च्युअल प्रत आणि संदर्भ निवडा
    [not-regular-file] { $problem-path } नियमित फाइल नाही
    [file-missing] { $problem-path } गहाळ आहे
    [file-inaccessible] { $problem-path } प्रवेश करता येत नाही: { $technical-details }
    [check-shared-failed] { $problem-path } सामायिक आहे का ते तपासता आले नाही: { $technical-details }
    [duplicate-path-in-plan] { $problem-path } ला डिलीट योजनेत एकापेक्षा जास्त पथ आहेत; प्रभावित युनिट्ससाठी कोणतीही फाइल हलवली नाही
    [same-file-check-failed] { $problem-path } आणि { $problem-other } एकच फाइल आहेत का ते तपासता आले नाही: { $technical-details }; प्रभावित युनिट्ससाठी कोणतीही फाइल हलवली नाही
   *[raw] { $technical-details }
}

# Library sidecar writing and re-import. Paths, property names, values, and
# reasons are raw. The *-kind arguments are "zero" or "nonzero".
library-save-sidecars = संपादन आणि मेटाडेटा साइडकारमध्ये जतन करा
library-save-sidecars-hint = प्रत्येक फोटोंच्या शेजारी XMP फाइल तयार किंवा अपडेट करते. इतर अनुप्रयोग त्यातून रेटिंग, कीवर्ड्स, शीर्षके आणि अधिक वाचू शकतात. संपादन समाविष्ट आहेत, पण फक्त Lumenark त्यांना समजते
library-reimport-sidecars = साइडकारमधून मेटाडेटा पुन्हा आयात करा…
library-error-find-sidecar-changes = साइडकारसाठी बदल शोधता आले नाहीत: { $technical-details }
library-error-write-sidecars = साइडकार लिहिता आले नाहीत: { $technical-details }
library-status-sidecars-not-written = { $count ->
    [one] { $count } साइडकार लिहिला नाही, सेटिंग्ज पहा
   *[other] { $count } साइडकार लिहिले नाहीत, सेटिंग्ज पहा
}{ $details-kind ->
    [zero] { "" }
   *[nonzero] { ": " }{ $technical-details }
}
library-status-sidecars-unread = { $count ->
    [one] { $count } इतर मेटाडेटासह साइडकार अधिलिखित केला नाही, सेटिंग्ज पहा
   *[other] { $count } इतर मेटाडेटासह साइडकार अधिलिखित केले नाहीत, सेटिंग्ज पहा
}
library-error-sidecars-save-edits = साइडकार जतन केले नाहीत, कारण संपादन जतन अयशस्वी: { $technical-details }
library-status-saving-sidecars = साइडकार जतन करत आहे…
library-error-save-sidecars = साइडकार जतन करता आले नाहीत: { $technical-details }
library-status-sidecars-saved = साइडकार: { $saved } जतन केले{ $empty-kind ->
    [zero] { "" }
   *[nonzero] { ", " }जतन करण्यासाठी काहीही नसलेल्या { $empty }
}{ $copies-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $copies } जतन केले नाहीत, कारण व्हर्च्युअल प्रतींना साइडकार नाही
}{ $unread-kind ->
    [zero] { "" }
   *[nonzero] { ", " }इतर मेटाडेटासह अधिलिखित न केलेले { $unread }
}{ $failed-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $failed } अयशस्वी
}{ $details-kind ->
    [zero] { "" }
   *[nonzero] { ": " }{ $technical-details }
}
library-overwrite-question = { $count ->
    [one] { $count } फोटोंचे
   *[other] { $count } फोटोंचे
} साइडकार अधिलिखित करायचे?
library-overwrite-text = या फाइल्समध्ये रेटिंग, कीवर्ड्स, शीर्षके किंवा संपादन आहेत जे लायब्ररीमध्ये नाहीत. तुम्ही फाइल्स अधिलिखित केल्यास ती मानक मूल्ये हरवू शकतात. ती ठेवण्यासाठी, रद्द करा आणि आधी मेटाडेटा पुन्हा आयात करा. इतर अनुप्रयोगांचे संपादन फाइल्समध्ये राहतात. अज्ञात किंवा नवीन टिप्पणी अजूनही अधिलिखित रोखतात; थ्रेड्स विलीन केले जाऊ शकतील यासाठी ते स्पष्टपणे पुन्हा आयात करा.
action-overwrite = अधिलिखित करा
library-error-overwrite-sidecars = साइडकार अधिलिखित करता आले नाहीत: { $technical-details }
library-overwrite-sidecars-question = साइडकार अधिलिखित करायचे?
library-overwrite-sidecars-text = फक्त या फाइल्समध्ये अस्तित्वात असलेली रेटिंग, कीवर्ड्स, शीर्षके आणि इतर मानक मूल्ये हरवू शकतात. इतर अनुप्रयोगांचे संपादन फाइल्समध्ये राहतात. अज्ञात किंवा नवीन टिप्पणी अजूनही अधिलिखित रोखतात आणि थ्रेड्स विलीन केले जाऊ शकतील यासाठी स्पष्ट पुन्हा आयात आवश्यक आहे.
library-reimport-question = साइडकारमधून मेटाडेटा पुन्हा आयात करायचा?
library-reimport-text = लायब्ररीमधील मानक मेटाडेटा, जसे रेटिंग आणि कीवर्ड्स, XMP साइडकारमधील त्यांच्याद्वारे बदलले जातात. हे पूर्ववत करता येत नाही. संपादन फक्त Lumenark ने लिहिले असतील तरच बदलले जातात, आणि इतिहासात राहतात. टिप्पणी स्थिर ID आणि पुनरावृत्तीनुसार विलीन केल्या जातात, बदलल्या जात नाहीत; न वाचता येणारे टिप्पणी envelopes नोंदवले जातात आणि अंशतः आयात केले जात नाहीत.
action-reimport = पुन्हा आयात करा
library-reimport-preview-question = { $count ->
    [one] { $count } फोटो
   *[other] { $count } फोटो
} पुन्हा आयात करायचे?
library-reimport-preview-text = मानक आणि कस्टम मेटाडेटा या पुन्हा आयातीद्वारे बदलले जातात. टिप्पणी स्थिर ID आणि पुनरावृत्तीनुसार विलीन केल्या जातात, त्यामुळे दोन्ही बाजूंना अद्वितीय नोंदी टिकतात; न वाचता येणारे envelope त्याच्या नोंदी अंशतः आयात न करता नोंदवले जाते. परकीय डेव्हलप मॅपिंग आणि सर्व सुसंगतता समस्या तपासा. पुष्टी केलेली परकीय मॅपिंग फक्त त्यांच्या संबंधित जागतिक नियंत्रण बदलतात; असंबंधित डेव्हलप संपादन आणि परकीय XMP जतन केले जातात.
library-error-preview-reimport = पुन्हा आयात प्रिव्ह्यू अयशस्वी: { $technical-details }
library-error-reimport = मेटाडेटा पुन्हा आयात करता आला नाही: { $technical-details }
library-status-reimport = मेटाडेटा: { $replaced } पुन्हा आयात केले{ $without-kind ->
    [zero] { "" }
   *[nonzero] { ", " }साइडकारशिवाय { $without }
}{ $orphaned-kind ->
    [zero] { "" }
   *[nonzero] { ", " }संपादनशिवाय { $orphaned }, जे काढलेल्या प्रतीचे आहेत
}{ $developed-kind ->
    [zero] { "" }
   *[nonzero] { ", " }परकीय डेव्हलप मॅपिंग { $developed }
}{ $comments-kind ->
    [zero] { "" }
   *[nonzero] { ", " }आयात न केलेल्या टिप्पणीसह { $comments }
}{ $failed-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $failed } अयशस्वी
}{ $details-kind ->
    [zero] { "" }
   *[nonzero] { ": " }{ $technical-details }
}
library-sidecar-native-graph = नेटिव्ह Lumenark ग्राफ परकीय सेटिंग्जपेक्षा प्राधान्य घेतो.
library-sidecar-custom-metadata = कस्टम मेटाडेटा
library-sidecar-custom-metadata-issue = { $field }: { $kind ->
    [invalid-envelope] अवैध कस्टम-मेटाडेटा envelope
    [unsupported-version] असमर्थित कस्टम-मेटाडेटा आवृत्ती
    [invalid-definition] अवैध कस्टम-फील्ड व्याख्या
    [unsupported-definition] असमर्थित कस्टम-फील्ड व्याख्या
    [definition-conflict] परस्परविरोधी कस्टम-फील्ड व्याख्या
    [duplicate-field] डुप्लिकेट कस्टम फील्ड
   *[invalid-value] अवैध कस्टम-फील्ड मूल्य
}
library-sidecar-comments-not-imported = आयात न केलेल्या टिप्पणी: { $reason }
library-sidecar-assumed-process = Process 2012 असे गृहीत
library-sidecar-unknown-process = अज्ञात
library-sidecar-mapping-summary = { $source } — मॅपिंग v{ $mapping-version }, प्रक्रिया { $process }. पॅरामीटर मॅपिंग पिक्सेल-ओळख हमी नाही.
library-sidecar-not-read = साइडकार वाचले नाहीत
library-sidecar-settings-text = फोटोंच्या शेजारी XMP साइडकार लिहा
library-sidecar-settings-hint = इतर अनुप्रयोग त्यातून रेटिंग, कीवर्ड्स, शीर्षके आणि अधिक वाचू शकतात. संपादन समाविष्ट आहेत, पण फक्त Lumenark त्यांना समजते. हे लायब्ररीत आधीच असलेल्या फोटोंसाठी फाइल्स देखील तयार करते.
library-sidecar-naming = नवीन फाइल्सची नावे
library-sidecar-naming-with-extension = photo.cr3.xmp (darktable, digiKam)
library-sidecar-naming-without-extension = photo.xmp (Lightroom, Capture One)
library-sidecar-writing = साइडकार लिहित आहे…
library-sidecar-missing-photos = { $count ->
    [one] { $count } फोटो आढळला नाही. साइडकार लिहिण्यासाठी त्यांची ड्राइव्ह कनेक्ट करा.
   *[other] { $count } फोटो आढळले नाहीत. साइडकार लिहिण्यासाठी त्यांची ड्राइव्ह कनेक्ट करा.
}
library-sidecar-not-written = लिहिले नाही
library-sidecar-unread-title = लायब्ररीमध्ये नसलेला मेटाडेटा आहे
library-sidecar-unread-hint = तो ठेवण्यासाठी, लायब्ररीमधील फोटो निवडा आणि त्यांचा मेटाडेटा पुन्हा आयात करा.
action-try-again = पुन्हा प्रयत्न करा
library-sidecar-overwrite = अधिलिखित करा…

# Library gallery feedback. Author and gallery names are user content.
library-feedback-new = गॅलरींकडून नवीन अभिप्राय: { $count ->
    [one] { $count } फोटो
   *[other] { $count } फोटो
}
library-error-feedback-ask = गॅलरींचा अभिप्राय विचारता आला नाही: { $technical-details }
library-error-feedback-store = बदल साठवता आला नाही: { $technical-details }
library-status-feedback-hidden = अभ्यागत ते आता पाहत नाहीत
library-status-feedback-shown = अभ्यागत ते पुन्हा पाहतात
library-error-feedback-change-visible = अभ्यागत काय पाहतात ते बदलता आले नाही: { $technical-details }
library-error-feedback-change-visible-not-found = अभ्यागत काय पाहतात ते बदलता आले नाही: Hub हे करू शकला नाही: Hub ला ते माहीत नाही
library-status-feedback-one-new = तुमच्या गॅलरीमध्ये एक नवीन टिप्पणी किंवा रेटिंग
library-status-feedback-new = तुमच्या गॅलरीमध्ये { $count } नवीन टिप्पणी किंवा रेटिंग
library-error-feedback-store-gallery = गॅलरीचा अभिप्राय साठवता आला नाही: { $technical-details }
library-error-feedback-read = गॅलरींचा अभिप्राय वाचता आला नाही: { $technical-details }
library-error-feedback-store-seen = तुम्ही जे पाहिले ते साठवता आले नाही: { $technical-details }
library-status-feedback-busy = Lumenark Hub ला विचारत आहे. थोड्या वेळाने पुन्हा प्रयत्न करा
library-status-feedback-connect-hub = आधी Hub ला कनेक्ट करा, सहयोग पृष्ठावरील सेटिंग्जमध्ये
library-feedback-from-galleries = गॅलरींकडून
library-feedback-average = ★ { $count } अभ्यागतांकडून { $average }
action-use = वापरा
library-feedback-use-hint = फोटोंना स्वतःसारखेच द्या
library-feedback-used-hint = फोटोंना तुमच्याकडून सारखेच आहे
library-feedback-visitor = अभ्यागत
library-feedback-author-hint = “{ $author }”, गॅलरी “{ $gallery }” चा अभ्यागत, { $time }
library-feedback-new-badge = नवीन
library-feedback-gallery = गॅलरी “{ $gallery }”
library-feedback-hidden = लपलेले
action-show-again = पुन्हा दाखवा
library-feedback-show-again-hint = गॅलरीचे सर्व अभ्यागत ते पुन्हा पाहतात
action-hide = लपवा
library-feedback-hide-hint = गॅलरीचा कोणताही अभ्यागत ते आता पाहत नाही

# Library shared projects. Project, member, and author names are user content;
# { $problem } and { $reason } are raw service diagnostics. { $rights } is a
# stable app-side key; the *-kind arguments are stable app-side keys.
library-status-shared-no-access = “{ $name }” ला तुमचा प्रवेश आता नाही. तुम्ही ते हटवेपर्यंत ते या संगणकावर राहते
library-status-received-changes = “{ $name }” मध्ये { $count ->
    [one] { $count } फोटोंचे
   *[other] { $count } फोटोंचे
} बदल मिळाले
library-status-removed-for-everyone = कोणीतरी सर्वांसाठी { $count ->
    [one] { $count } फोटो
   *[other] { $count } फोटो
} काढले. फाइल्स ट्रॅशमध्ये आहेत
library-error-read-shared-projects = सामायिक प्रकल्प वाचता आले नाहीत: { $technical-details }
library-error-shared-not-synced = सामायिक प्रकल्प सिंक होत नाहीत: { $technical-details }
library-shared-removed-by = { $by } ने हा फोटो सामायिक प्रकल्पातून काढला
library-shared-removed-note = तो अजूनही या संगणकावर आहे. तुम्ही त्याच्याशी जे करता ते इतरांना पाठवले जात नाही.
library-shared-removed-hint = त्याची सामायिक संपादन, रेटिंग आणि वर्णने रीसेट केली होती
library-shared-bring-back = संपादन परत आणा
library-shared-remove-here = येथेही काढा…
library-shared-newer-edits = कोणीतरी Lumenark च्या नवीन आवृत्तीबरोबर हा फोटो संपादित केला. ते पाहण्यासाठी Lumenark अपडेट करा. तोपर्यंत, तुमचे संपादन या संगणकावर राहतात.
library-error-bring-edits-back = संपादन परत आणता आले नाही: { $technical-details }
library-status-edits-back = संपादन परत आले आहेत. तुम्ही इतिहासामध्ये ते पूर्ववत करू शकता
library-shared-limits-view = तुम्ही सामायिक प्रकल्पाचा हा फोटो फक्त पाहू शकता. तो संपादित करण्यासाठी, व्हर्च्युअल प्रत तयार करा, जी इतर पाहत नाहीत, किंवा प्रकल्पाच्या मालकाकडून परवानगी मागा.
library-shared-limits-comment = तुम्ही सामायिक प्रकल्पाच्या या फोटोंवर टिप्पणी करू शकता आणि रेटिंग देऊ शकता. तो संपादित करण्यासाठी, व्हर्च्युअल प्रत तयार करा, जी इतर पाहत नाहीत, किंवा प्रकल्पाच्या मालकाकडून परवानगी मागा.
library-note-for-others-delete =  सामायिक प्रकल्प असलेल्यांना सांगितले जाते, आणि त्यांनी मिळवलेल्या फाइल्स त्यांच्या ट्रॅशमध्ये जातात.
library-note-for-others-keep =  सामायिक प्रकल्प असलेले इतरांना सांगितले जाते, आणि त्यांच्या फाइल्सही राहतात.
library-error-retry-sync = पुन्हा प्रयत्न करता आला नाही: { $technical-details }
library-sign-synced = सामायिक, सिंक केले
library-sign-busy = सामायिक, सिंक करत आहे
library-sign-off = सामायिक, ऑफलाइन
library-sign-attention = सामायिक, लक्ष देण्याची आवश्यकता
library-sign-ended = या प्रकल्पाला तुमचा प्रवेश आता नाही. तुम्ही तो हटवेपर्यंत तो या संगणकावर राहतो
library-sign-conflict-one = तुम्ही आणि दुसऱ्याने समान मूल्य बदलले. ठरवण्यासाठी क्लिक करा
library-sign-conflicts = तुम्ही आणि इतरांनी समान { $count } मूल्ये बदलली. ठरवण्यासाठी क्लिक करा
library-sign-refused = { $count ->
    [one] Hub ने एक बदल स्वीकारला नाही
   *[other] Hub ने { $count } बदल स्वीकारले नाहीत
}
library-sign-too-new = कोणीतरी Lumenark च्या नवीन आवृत्तीबरोबर फोटो संपादित केले. ते पाहण्यासाठी ते अपडेट करा
library-sign-hub-off = Lumenark Hub बंद आहे, किंवा हा प्रकल्प दुसऱ्यावर आहे{ $waiting-kind ->
    [zero] { "" }
    [one] { ". एक फोटो किंवा फोल्डर पाठवण्याची वाट पाहत आहे" }
   *[many] { ". " }{ $waiting } फोटो किंवा फोल्डर्स पाठवण्याची वाट पाहत आहेत
}
library-sign-problem = { $problem }{ $waiting-kind ->
    [zero] { "" }
    [one] { ". एक फोटो किंवा फोल्डर पाठवण्याची वाट पाहत आहे" }
   *[many] { ". " }{ $waiting } फोटो किंवा फोल्डर्स पाठवण्याची वाट पाहत आहेत
}
library-sign-trash-problem = कोणीतरी सर्वांसाठी फोटो काढले, पण { $problem-kind ->
    [refresh-failed] फाइल्स हलवल्या गेल्या, पण लायब्ररी रिफ्रेश अयशस्वी: { $technical-details }
    [recheck-photo-failed] प्रक्रिया करण्यापूर्वी फोटो पुन्हा तपासता आला नाही: { $technical-details }
    [changed-before-processing] प्रक्रिया करण्यापूर्वी कॅटलॉग किंवा फाइल्स बदलल्या. त्याच्या नोंदी ठेवल्या; ट्रॅश क्रिया पुन्हा प्रयत्न करा
    [catalog-changed-during-move] फाइल्स हलवताना कॅटलॉग बदलला. त्याच्या नोंदी ठेवल्या; आणखी फाइल्स हलवल्या नाहीत
    [recheck-catalog-failed] फाइल्स हलवताना कॅटलॉग पुन्हा तपासता आला नाही: { $technical-details }. त्याच्या नोंदी ठेवल्या; आणखी फाइल्स हलवल्या नाहीत
    [move-failed] { $problem-path } ट्रॅशमध्ये हलवता आला नाही: { $technical-details }
    [catalog-changed-retry] फाइल्स हलवताना कॅटलॉग बदलला. त्याच्या नोंदी ठेवल्या; ट्रॅश क्रिया पुन्हा प्रयत्न करा
    [catalog-remove-failed] फाइल्स ट्रॅशमध्ये हलवल्या गेल्या, पण कॅटलॉग नोंदी काढणे अयशस्वी: { $technical-details }
    [same-file-as-companion] मूळ आणि त्याचा साथीदार एकच फाइल आहेत
    [compare-companion-failed] मूळ आणि त्याचा साथीदार तुलना करता आला नाही: { $technical-details }
    [inspect-sidecars-failed] { $problem-path } साठी साइडकार तपासता आले नाहीत: { $technical-details }
    [sidecar-cataloged-as-photo] साइडकार { $problem-path } फोटो { $problem-other } म्हणूनही कॅटलॉग केले आहे
    [check-sidecar-cataloged-failed] साइडकार { $problem-path } कॅटलॉग केले आहे का ते तपासता आले नाही: { $technical-details }
    [check-sidecar-ownership-failed] { $problem-path } साठी साइडकार मालकी तपासता आली नाही: { $technical-details }
    [sidecar-shared] साइडकार { $problem-path } { $problem-other } द्वारेही वापरला जातो; तो सामायिक करणाऱ्या प्रत्येक फोटो निवडा
    [file-shared] { $problem-path } { $problem-other } (कॅटलॉग ID { $problem-catalog-id }) द्वारेही वापरला जातो. ट्रॅशमध्ये हलवण्यापूर्वी प्रत्येक व्हर्च्युअल प्रत आणि संदर्भ निवडा
    [not-regular-file] { $problem-path } नियमित फाइल नाही
    [file-missing] { $problem-path } गहाळ आहे
    [file-inaccessible] { $problem-path } प्रवेश करता येत नाही: { $technical-details }
    [check-shared-failed] { $problem-path } सामायिक आहे का ते तपासता आले नाही: { $technical-details }
    [duplicate-path-in-plan] { $problem-path } ला डिलीट योजनेत एकापेक्षा जास्त पथ आहेत; प्रभावित युनिट्ससाठी कोणतीही फाइल हलवली नाही
    [same-file-check-failed] { $problem-path } आणि { $problem-other } एकच फाइल आहेत का ते तपासता आले नाही: { $technical-details }; प्रभावित युनिट्ससाठी कोणतीही फाइल हलवली नाही
   *[raw] { $technical-details }
}
library-sign-waiting-files = सामायिक. दुसऱ्या संगणकाकडून { $count ->
    [one] { $count } फोटोंच्या
   *[other] { $count } फोटोंच्या
} फाइल्सची वाट पाहत आहे
library-sign-synced-time = सामायिक. सर्व काही सिंक झाले आहे{ $time-kind ->
    [zero] { "" }
   *[nonzero] { ", शेवटचे " }{ $time }
}
library-sign-syncing = सामायिक. सिंक करत आहे{ $waiting-kind ->
    [zero] { "" }
    [one] { ". एक फोटो किंवा फोल्डर पाठवण्याची वाट पाहत आहे" }
   *[many] { ". " }{ $waiting } फोटो किंवा फोल्डर्स पाठवण्याची वाट पाहत आहेत
}

# Library awaited-photo previews.
library-awaited-video-short = या संगणकावर नाही
library-awaited-video-long = हा व्हिडिओ दुसऱ्या संगणकावर आहे. या प्रकल्पात फक्त फोटोंचे प्रिव्ह्यू सामायिक केले जातात
library-awaited-no-file-short = फाइल येथे अद्याप नाही
library-awaited-no-file-long = फाइल दुसऱ्या संगणकावर आहे. तेथे Lumenark उघडलेले असताना ती येते
library-awaited-outdated-short = नवीन प्रिव्ह्यूची वाट पाहत आहे
library-awaited-outdated-long = प्रिव्ह्यू बनवल्यानंतर कोणीतरी हा फोटो संपादित केला. मूळ असलेल्या संगणकावर Lumenark उघडलेले असताना नवीन येतो
library-awaited-preview-short = प्रिव्ह्यू
library-awaited-preview-original-long = मूळ मार्गावर आहे. ते येथे आल्यावर तुम्ही फोटो संपादित करू शकता
library-awaited-preview-only-long = या प्रकल्पात फक्त प्रिव्ह्यू सामायिक केले जातात. तुम्ही फोटोंना रेटिंग आणि वर्णन देऊ शकता, पण संपादित करू शकत नाही

# Library shared-projects window. { $rights } and { $field } are stable
# app-side keys.
library-rights-name = { $rights ->
    [owner] तुमचे
    [edit] तुम्ही संपादित करू शकता
    [comment-and-rate] तुम्ही टिप्पणी आणि रेटिंग देऊ शकता
   *[view] तुम्ही पाहू शकता
}
library-connect-hub = आधी Hub ला कनेक्ट करा, सहयोग पृष्ठावरील सेटिंग्जमध्ये
library-connect-hub-page = आधी Hub ला कनेक्ट करा, सहयोग पृष्ठावरील सेटिंग्जमध्ये.
library-shared-projects-title = सामायिक प्रकल्प
library-shared-on-this-computer = या संगणकावर
library-shared-none-can-share = काहीही नाही. प्रकल्प सामायिक करण्यासाठी, त्याच्या मेनूमध्ये “Share…” निवडा.
library-shared-none-cannot-share = काहीही नाही. प्रकल्पात सहभागी होण्यासाठी, निमंत्रणाचा कोड प्रविष्ट करा.
library-waiting-for-hub = Hub ची वाट पाहत आहे…
library-shared-too-large = { $count ->
    [one] { $count } फोटो
   *[other] { $count } फोटो
} पाठवले जाऊ शकत नाहीत, कारण Hub या आकाराच्या फाइल्स घेत नाही
library-shared-show-photos = फोटो दाखवा
library-shared-decide = ठरवा…
library-shared-delete-received = मिळालेल्या फाइल्स हटवा…
library-shared-keep-normal = सामान्य प्रकल्प म्हणून ठेवा…
library-shared-keep-only-here = फक्त येथे ठेवा
library-shared-keep-only-here-hint = Hub ने स्वीकारले नाही असे बदल पाठवू नका. इतर ते पाहत नाहीत
library-shared-only-in-hub = फक्त Hub मध्ये
library-shared-none-other = काहीही नाही. तुम्ही दुसऱ्या संगणकावर सामायिक करता किंवा सामील होता ते प्रकल्प येथे दिसतात.
library-shared-add-to-computer = या संगणकावर जोडा
library-shared-join-with-code = कोडसह सामील व्हा
library-shared-code-hint = निमंत्रणाचा कोड
library-shared-join = सामील व्हा
library-share-question = “{ $name }” सामायिक करायचे?
library-share-question-text = { $count ->
    [one] { $count } फोटो
   *[other] { $count } फोटो
} त्यांच्या संपादन, रेटिंग, कीवर्ड्स, वर्णने, स्थाने आणि टिप्पणीसह { $server } ला पाठवले जातात, आणि नंतरचे बदलही. जो कोणी हा Hub चालवतो तो ते पाहू शकतो.
library-share-send-originals = मूळ फाइल्स पाठवा
library-share-originals-hint = इतर फोटो संपादित करू शकतात, आणि सर्व संपादन लगेच पाहू शकतात.
library-share-previews-hint = इतरांना फक्त लहान चित्रे मिळतात, ज्यांना ते रेटिंग आणि वर्णन देऊ शकतात.
library-share-files-hint = या संगणकावर Lumenark उघडलेले असताना फाइल्स पाठवल्या जातात.
action-share = सामायिक करा
library-stop-sharing-question = सामायिक करणे थांबवायचे?
library-stop-sharing-text = सर्व फोटो आणि संपादनासह हा या संगणकावर सामान्य प्रकल्प बनतो. जे बदल अद्याप पाठवले नाहीत ते फक्त येथेच राहतात.{ $without-kind ->
    [zero] { "" }
   *[nonzero] { "\u000A\u000A" }{ $without ->
        [one] { $without } फोटोंचे
       *[other] { $without } फोटोंचे
    } मूळ या संगणकावर नाहीत. ती यापुढे येणार नाहीत, आणि त्यानंतर त्यांचे प्रिव्ह्यू असणार नाही.
}
library-stop-sharing-accept = सामायिक करणे थांबवा
library-stop-for-everybody = सर्वांसाठी
library-stop-for-everybody-hint = इतरांकडे जे आहे ते राहते, पण त्यांना आणखी बदल मिळत नाहीत.
library-leave-question = प्रकल्प सोडायचा?
library-leave-text = तुम्हाला कोणत्याही संगणकावर आणखी बदल मिळत नाहीत. मालक तुम्हाला पुन्हा आमंत्रित करू शकतो. तुमचे जे बदल अद्याप पाठवले नाहीत ते फक्त येथेच राहतात.
action-leave = सोडा
library-leave-delete-received = मी मिळवलेले हटवा
library-leave-delete-hint = इतरांच्या फाइल्स ट्रॅशमध्ये जातात, आणि त्यांचे फोटो आणि तुमचे त्यांचे संपादन लायब्ररीतून काढले जातात. तुम्ही ते Lumenark मध्ये पूर्ववत करू शकत नाही. तुम्ही जोडलेले फोटो राहतात.
library-leave-keep-hint = सर्व फोटो आणि संपादनासह हा या संगणकावर सामान्य प्रकल्प बनतो.
library-delete-received-question = मिळालेल्या फाइल्स हटवायच्या?
library-delete-received-text = इतरांकडून { $count ->
    [one] { $count } फोटोंच्या
   *[other] { $count } फोटोंच्या
} फाइल्स ट्रॅशमध्ये जातात. फोटो आणि तुमचे त्यांचे संपादन लायब्ररीतून काढले जातात. तुम्ही ते Lumenark मध्ये पूर्ववत करू शकत नाही. तुम्ही जोडलेले फोटो राहतात.
library-keep-normal-question = ते सामान्य प्रकल्प म्हणून ठेवायचे?
library-keep-normal-text = सर्व फोटो आणि संपादन राहतात. तो सामायिक प्रकल्पाशी आणखी कनेक्टेड नाही.
action-keep = ठेवा
library-status-project-shared = “{ $name }” सामायिक आहे
library-error-share-project = प्रकल्प सामायिक करता आला नाही: { $technical-details }
library-status-project-not-shared = हा प्रकल्प या संगणकावर आणखी सामायिक नाही
library-error-stop-sharing = सामायिक करणे थांबवता आले नाही: { $technical-details }
library-status-project-already-here = हा प्रकल्प आधीच या संगणकावर आहे
library-status-receiving-project = “{ $name }” मिळवत आहे
library-error-add-project = प्रकल्प जोडता आला नाही: { $technical-details }
library-error-leave-project = प्रकल्प सोडता आला नाही: { $technical-details }
library-status-moving-received-files = मिळालेल्या फाइल्स ट्रॅशमध्ये हलवत आहे…
library-error-delete-received-files = मिळालेल्या फाइल्स हटवता आल्या नाहीत: { $technical-details }
library-error-received-not-deleted = { $count ->
    [one] { $count } फोटो
   *[other] { $count } फोटो
} हटवता आले नाहीत आणि लायब्ररीमध्ये राहतात: { $problem-kind ->
    [refresh-failed] फाइल्स हलवल्या गेल्या, पण लायब्ररी रिफ्रेश अयशस्वी: { $technical-details }
    [recheck-photo-failed] प्रक्रिया करण्यापूर्वी फोटो पुन्हा तपासता आला नाही: { $technical-details }
    [changed-before-processing] प्रक्रिया करण्यापूर्वी कॅटलॉग किंवा फाइल्स बदलल्या. त्याच्या नोंदी ठेवल्या; ट्रॅश क्रिया पुन्हा प्रयत्न करा
    [catalog-changed-during-move] फाइल्स हलवताना कॅटलॉग बदलला. त्याच्या नोंदी ठेवल्या; आणखी फाइल्स हलवल्या नाहीत
    [recheck-catalog-failed] फाइल्स हलवताना कॅटलॉग पुन्हा तपासता आला नाही: { $technical-details }. त्याच्या नोंदी ठेवल्या; आणखी फाइल्स हलवल्या नाहीत
    [move-failed] { $problem-path } ट्रॅशमध्ये हलवता आला नाही: { $technical-details }
    [catalog-changed-retry] फाइल्स हलवताना कॅटलॉग बदलला. त्याच्या नोंदी ठेवल्या; ट्रॅश क्रिया पुन्हा प्रयत्न करा
    [catalog-remove-failed] फाइल्स ट्रॅशमध्ये हलवल्या गेल्या, पण कॅटलॉग नोंदी काढणे अयशस्वी: { $technical-details }
    [same-file-as-companion] मूळ आणि त्याचा साथीदार एकच फाइल आहेत
    [compare-companion-failed] मूळ आणि त्याचा साथीदार तुलना करता आला नाही: { $technical-details }
    [inspect-sidecars-failed] { $problem-path } साठी साइडकार तपासता आले नाहीत: { $technical-details }
    [sidecar-cataloged-as-photo] साइडकार { $problem-path } फोटो { $problem-other } म्हणूनही कॅटलॉग केले आहे
    [check-sidecar-cataloged-failed] साइडकार { $problem-path } कॅटलॉग केले आहे का ते तपासता आले नाही: { $technical-details }
    [check-sidecar-ownership-failed] { $problem-path } साठी साइडकार मालकी तपासता आली नाही: { $technical-details }
    [sidecar-shared] साइडकार { $problem-path } { $problem-other } द्वारेही वापरला जातो; तो सामायिक करणाऱ्या प्रत्येक फोटो निवडा
    [file-shared] { $problem-path } { $problem-other } (कॅटलॉग ID { $problem-catalog-id }) द्वारेही वापरला जातो. ट्रॅशमध्ये हलवण्यापूर्वी प्रत्येक व्हर्च्युअल प्रत आणि संदर्भ निवडा
    [not-regular-file] { $problem-path } नियमित फाइल नाही
    [file-missing] { $problem-path } गहाळ आहे
    [file-inaccessible] { $problem-path } प्रवेश करता येत नाही: { $technical-details }
    [check-shared-failed] { $problem-path } सामायिक आहे का ते तपासता आले नाही: { $technical-details }
    [duplicate-path-in-plan] { $problem-path } ला डिलीट योजनेत एकापेक्षा जास्त पथ आहेत; प्रभावित युनिट्ससाठी कोणतीही फाइल हलवली नाही
    [same-file-check-failed] { $problem-path } आणि { $problem-other } एकच फाइल आहेत का ते तपासता आले नाही: { $technical-details }; प्रभावित युनिट्ससाठी कोणतीही फाइल हलवली नाही
   *[raw] { $technical-details }
}
library-status-removed-others = या संगणकावरून इतरांचे काढले { $count ->
    [one] { $count } फोटो
   *[other] { $count } फोटो
}
library-status-changes-stay-here = हे बदल फक्त या संगणकावर राहतात
library-error-keep-changes = बदल ठेवता आले नाहीत: { $technical-details }
library-error-store-project-settings = प्रकल्पाच्या सेटिंग्ज साठवता आल्या नाहीत: { $technical-details }
library-member-rights = { $rights ->
    [view] पहा
    [comment-and-rate] टिप्पणी आणि रेटिंग
    [edit] संपादित करा
   *[owner] मालक
}
library-member-rights-hint = { $rights ->
    [view] ते सर्व संपादनासह फोटो पाहतात, आणि फाइल्स मिळवतात.
    [comment-and-rate] ते टिप्पणी देखील लिहू शकतात, तारे देऊ शकतात, आणि रंग लेबल सेट करू शकतात.
   *[edit] ते सर्व काही बदलू शकतात, आणि फोटो देखील जोडू आणि काढू शकतात.
}
library-members-owner-only = प्रकल्पाचा फक्त मालक लोकांना आमंत्रित आणि काढू शकतो.
library-members-delete-files = सर्वांसाठी फाइल्स हटवा
library-members-delete-files-hint = जर कोणीतरी प्रकल्पातून फोटो काढला, तर इतरांना मिळालेली फाइल त्यांच्या ट्रॅशमध्ये जाते. त्यांनी स्वतः जोडलेल्या फाइल्स नेहमीच राहतात, आणि जे बदल अद्याप पाठवले नाहीत त्या फोटोंचेही. त्याशिवाय, मिळालेल्या फाइल्स कधीही हटवल्या जात नाहीत.
library-members-header = सदस्य
action-refresh = रिफ्रेश करा
library-members-nobody = दुसऱ्याला कोणताही प्रवेश नाही.
library-members-since = { $date } पासून
library-members-remove = काढा…
library-members-invite = कोणाला तरी आमंत्रित करा
library-members-no-permissions = Hub च्या या आवृत्तीमध्ये परवानग्या नाहीत, त्यामुळे तुम्ही आमंत्रित करता प्रत्येकजण सर्व काही बदलू शकतो. ते काय करू शकतात ते निवडण्यासाठी Hub अपडेट करा.
library-members-they-can = ते करू शकतात
library-members-create-code = कोड तयार करा
library-members-invitation-text = एका व्यक्तीसाठी, “{ $rights }” परवानगीवर. हे { $minutes } अधिक मिनिटांसाठी कार्य करते.
library-members-invitation-hint = त्यांना Hub चा पत्ता देखील आवश्यक आहे. ते दोन्ही सेटिंग्जमध्ये, सहयोग पृष्ठावर प्रविष्ट करतात, किंवा ते हा Hub आधीच वापरत असतील तर फक्त “Shared projects” मध्ये कोड.
library-members-title = “{ $name }” मधील लोक
library-members-remove-question = { $name } प्रकल्पातून काढायचे?
library-members-remove-text = त्यांना कोणत्याही संगणकावर आणखी बदल मिळत नाहीत. त्यांनी आधीच मिळवलेल्या फाइल्स आणि संपादन त्यांच्याकडे राहतात, आणि कोणीही ते परत घेऊ शकत नाही.
library-conflict-field = { $field ->
    [edits] संपादन
    [rating] रेटिंग
    [color] रंग लेबल
    [flag] ध्वज
    [title] शीर्षक
    [caption] कॅप्शन
    [creator] निर्माता
    [copyright] कॉपीराइट
    [location] स्थान
    [capture-time] कॅप्चर वेळ
    [custom] कस्टम फील्ड
    [name] नाव
   *[value] मूल्य
}
library-conflict-value-none = काहीही नाही
library-conflict-value-rating = 5 ताऱ्यांपैकी { $value }
library-conflict-value-rejected = नापसंत
library-conflict-value-picked = पसंद
library-conflict-value-removed = काढले
library-conflicts-title = तुम्ही आणि इतरांनी बदललेले
library-conflicts-text = तुम्ही आणि दुसऱ्याने या मूल्यांना एकाच वेळी बदलले. तुम्ही ठरवेपर्यंत तुमचे फोटो तुमची मूल्ये ठेवतात, आणि इतर त्यांची ठेवतात.
library-conflicts-keep-mine = माझी सर्व ठेवा…
library-conflicts-use-theirs = त्यांची सर्व वापरा…
library-conflicts-field-of = { $name } चा { $field }
library-conflicts-you = तुम्ही
library-conflicts-keep-mine-button = माझे ठेवा
library-conflicts-use-theirs-button = त्यांचे वापरा
library-conflicts-use-all-question = इतरांची { $count } मूल्ये वापरायची?
library-conflicts-keep-all-question = तुमची { $count } मूल्ये ठेवायची?
library-conflicts-use-all-text = तुमची बदलली जातात. तुमचे संपादन फोटोंच्या इतिहासात राहतात, पण तुमची रेटिंग, लेबल आणि वर्णने परत आणली जाऊ शकत नाहीत.
library-conflicts-keep-all-text = ते सर्व संगणकांवर इतरांच्या बदलतात. संपादन फोटोंच्या इतिहासात राहतात.
library-conflicts-use-for-all = सर्वांसाठी वापरा
library-error-read-conflicts = तुम्हाला जे ठरवायचे आहे ते वाचता आले नाही: { $technical-details }
library-error-store-decision = तुमचा निर्णय साठवता आला नाही: { $technical-details }

# Import progress, reports, views, and history merged from the parent branch.
import-summary = { $state ->
    [pending] आयात सुरू झाली नाही
    [running] आयात चालू आहे
    [interrupted] आयात खंडित झाली
    [failed] आयात अयशस्वी
    [cancelled] आयात थांबवली
   *[completed] आयात पूर्ण
}: { $added } जोडली{ $combined-kind ->
    [zero] { "" }
   *[nonzero] { ", " }RAW सह एकत्र { $combined } JPEG
}{ $duplicates-kind ->
    [zero] { "" }
   *[nonzero] { ", " }लायब्ररीमध्ये आधीच { $duplicates }
}{ $found-again-kind ->
    [zero] { "" }
   *[nonzero] { ", " }पुन्हा आढळले { $found-again }
}{ $replaced-kind ->
    [zero] { "" }
   *[nonzero] { ", " }बदलले { $replaced }
}{ $with-sidecar-kind ->
    [zero] { "" }
   *[nonzero] { ", " }XMP साइडकारसह { $with-sidecar }
}{ $unsupported-kind ->
    [zero] { "" }
   *[nonzero] { ", " }इतर फॉरमॅटमध्ये वगळले { $unsupported }
}{ $failed-kind ->
    [zero] { "" }
   *[nonzero] { ", " }अयशस्वी { $failed }
}{ $not-removed-kind ->
    [zero] { "" }
   *[nonzero] { ", " }स्रोतातून काढले नाहीत { $not-removed }
}{ $developed-kind ->
    [zero] { "" }
   *[nonzero] { ", " }परकीय डेव्हलप मॅपिंगसह { $developed }
}{ $left-kind ->
    [zero] { "" }
   *[nonzero] { ", " }उरले { $left }
}

import-report-title = आयात अहवाल

import-report-not-imported = आयात केले नाहीत

import-report-not-removed = आयात केले, पण अजूनही कॅमेरा किंवा कार्डवर

import-report-failed-sidecars = त्यांच्या XMP साइडकारशिवाय आयात केले

import-report-comment-issues = टिप्पणीशिवाय आयात केले (मानक मेटाडेटा ठेवला होता)

import-report-foreign-edits-title = इतर अनुप्रयोगांचे संपादन आढळले

import-report-foreign-edits-description = शक्य असल्यास समर्थित जागतिक फील्ड आयात केले जातात. परकीय XMP फाइल्समध्ये राहतो.

import-report-foreign-edit-count = { $name }: { $count ->
    [one] { $count } फोटो
   *[other] { $count } फोटो
}

import-report-develop-title = परकीय डेव्हलप सुसंगतता

import-report-develop-summary = { $image } — { $source } (मॅपिंग v{ $mapping-version }, प्रक्रिया { $process-kind ->
    [version] { $process }
    [assumed-2012] Process 2012 असे गृहीत
   *[unknown] अज्ञात
})

import-report-develop-counts = { $mapped } मॅप केले, { $changed } बदलले; { $applied ->
    [applied] लागू केले
   *[not-applied] लागू केले नाहीत
}

status-importing-photos = फोटो आयात करत आहे…

status-import-stopping = थांबवत आहे…

import-action-stop = आयात थांबवा
import-stop-question = ही आयात थांबवायची?
import-stop-text = { $total } पैकी { $done } फाइल्स पूर्ण आहेत. आधीच आयात केलेले फोटो लायब्ररीमध्ये राहतात, आणि तुम्ही इतरांसह नंतर पुढे जाऊ शकता. तुम्ही ठरवेपर्यंत आयात चालू राहते.
import-stop-decline = आयात करत राहा

import-progress = { $total } पैकी { $done }

import-job-problem = { $state ->
    [pending] आयात सुरू झाली नाही
    [running] आयात चालू आहे
    [interrupted] आयात खंडित झाली
    [failed] आयात अयशस्वी
    [cancelled] आयात थांबवली
   *[completed] आयात पूर्ण
}: { $technical-details }

error-import-not-finished = आयात पूर्ण झाली नाही: { $technical-details }

error-import-history-read = शेवटच्या आयाती वाचता आल्या नाहीत: { $technical-details }

error-import-history = आयात इतिहास अपडेट करता आला नाही: { $technical-details }

import-interrupted = आयात खंडित झाली होती

import-left-to-import = { $count ->
    [one] आयात करण्यासाठी { $count } फोटो उरला आहे
   *[other] आयात करण्यासाठी { $count } फोटो उरले आहेत
}

import-action-show = दाखवा

import-action-continue = पुढे जा

import-action-continue-import = आयात पुढे चालू ठेवा

import-continue-hint = समान निवडीसह उर्वरित आयात करा

import-interrupted-count = { $count ->
    [one] { $count } आयात खंडित झाली होती
   *[other] { $count } आयाती खंडित झाल्या होत्या
}

import-history-title = आयात इतिहास

import-history-preserved = तुम्ही या यादीमधून आयात काढल्यास फोटो लायब्ररीमध्ये राहतात.

import-history-empty = अद्याप कोणत्याही आयाती नाहीत

import-history-running = आत्ता आयात करत आहे. स्थिती पट्टी प्रगती दाखवते

import-history-unreadable = हे वाचता येत नाहीत

import-action-retry-failed = अयशस्वी फाइल्स पुन्हा प्रयत्न करा

import-retry-hint = अयशस्वी फाइल्स पुन्हा आयात करा, उदाहरणार्थ तुम्ही डिस्कवर जागा बनवल्यानंतर

import-action-show-report = अहवाल दाखवा

import-report-hint = समस्यांसह फाइल्स सूचीबद्ध करा

import-action-remove = काढा

import-remove-hint = ही आयात विसरा. फोटो लायब्ररीमध्ये राहतात

import-wait-finished = सध्याची आयात पूर्ण होईपर्यंत थांबा

import-dropped-files = { $count ->
    [one] 1 सोडलेली फाइल
   *[other] { $count } सोडलेल्या फाइल्स
}

import-drop-mixed = आयात करण्यासाठी फाइल्स किंवा एकच फोल्डर सोडा

import-none = काहीही नाही

import-button = आयात करा { $files-kind ->
    [photos] { $photos ->
    [one] { $photos } फोटो
   *[other] { $photos } फोटो
}
    [videos] { $videos ->
    [one] { $videos } व्हिडिओ
   *[other] { $videos } व्हिडिओ
}
   *[both] { $photos ->
    [one] { $photos } फोटो
   *[other] { $photos } फोटो
} आणि { $videos ->
    [one] { $videos } व्हिडिओ
   *[other] { $videos } व्हिडिओ
}
}{ $skipped-kind ->
    [zero] { "" }
   *[nonzero] { ", " }वगळा { $skipped }
}

import-folder-in-library = लायब्ररीमधील फोल्डर

import-create-folder-inside = त्यात नवीन फोल्डर तयार करा

import-create-folder = नवीन फोल्डर तयार करा

import-folder-name-hint = फोल्डरचे नाव

import-missing-select-photos = आधी आयात करण्यासाठी फोटो निवडा

import-missing-destination = आधी फोटोंसाठी फोल्डर निवडा

import-missing-folder-name = आधी नवीन फोल्डरसाठी नाव प्रविष्ट करा

import-from = पासून

import-folder-with-photos = फोटोंसह फोल्डर

import-memory-card = मेमरी कार्ड: { $name }

import-camera = कॅमेरा: { $name }

import-looking-for-devices = कॅमेरे आणि मेमरी कार्ड्स शोधत आहे…

import-no-devices = कोणताही कॅमेरा किंवा मेमरी कार्ड कनेक्टलेले नाही.

import-search-again = पुन्हा शोधा

import-include-subfolders = उपफोल्डर्स समाविष्ट करा

import-create-source-folders = स्रोताची फोल्डर्स तयार करा

import-only-new-photos = फक्त नवीन फोटो

import-only-show-new-photos = फक्त नवीन फोटो दाखवा

import-all-formats = सर्व फॉरमॅट

import-select-all = सर्व निवडा

import-select-none = काहीही निवडू नका

import-photo-size-hint = फोटोंचा आकार

import-compare-library = { $count ->
    [one] { $count } फोटो
   *[other] { $count } फोटो
} लायब्ररीशी तुलना करा…

import-compare-library-hint = लायब्ररीकडे हे फोटो आधीच असू शकतात. ते वगळायचे, लायब्ररीमधील फोटो बदलायचा, किंवा दोन्ही ठेवायचे ते निवडा

import-filter-shown = { $all } पैकी { $shown } दाखवले, { $selected } निवडले

import-comparing-library = लायब्ररीशी तुलना करत आहे: { $all } पैकी { $checked }

import-looking-similar = समान फोटो शोधत आहे: { $count } उरले

import-library-not-compared = लायब्ररीचे { $count ->
    [one] { $count } फोटो
   *[other] { $count } फोटो
} अद्याप तुलना केले नाहीत

import-unsupported-count = इतर फॉरमॅटमध्ये: { $count }

import-exports-left-out = निर्यातसह फोल्डर्स, दाखवले नाहीत: { $count }

import-exports-left-out-hint = प्रकल्पांच्या निर्यात आयात करण्यासाठी फोटो नाहीत. त्यांना आयात करण्यासाठी असे फोल्डर स्वतः निवडा.

import-unreadable-folders = वाचता न आलेली फोल्डर्स: { $count }

import-not-read = वाचले नाही

import-looking-for-photos = फोटो शोधत आहे…

import-choose-source = कॅमेरा किंवा फोटोंसह फोल्डर निवडा.

import-no-photos = येथे कोणतेही फोटो नाहीत.

import-no-filter-match = फिल्टरशी कोणताही फोटो जुळत नाही.

import-compare-with-library = लायब्ररीशी तुलना करा

import-compare-with-similar-new = समान नवीन फोटोंशी तुलना करा

import-compare-with-similar-new-ellipsis = समान नवीन फोटोंशी तुलना करा…

import-compare-with-library-ellipsis = लायब्ररीशी तुलना करा…

import-choose = निवडा…

import-combine-raw-jpeg = RAW आणि JPEG एकत्र करा

import-combine-raw-jpeg-hint = समान फोल्डरमध्ये समान नावाची RAW आणि JPEG किंवा HEIC फाइल एक फोटो बनतात. Lumenark RAW फाइल संपादित करते आणि दुसरी तिच्याबरोबर ठेवते

import-include-videos = व्हिडिओ समाविष्ट करा

import-include-videos-hint = व्हिडिओंना फोटोंसारखे रेटिंग, कीवर्ड्स आणि फोल्डर्स मिळतात. ते सिस्टमच्या डीफॉल्ट प्लेयरमध्ये उघडतात

import-look-for-similar = समान फोटो शोधा

import-look-for-similar-hint = नवीन फोटो लायब्ररीच्या फोटोंशी कसे दिसतात ते तुलना करते, उदाहरणार्थ लहान प्रती शोधण्यासाठी. हे प्रत्येक फोटो पूर्णपणे वाचते, त्यामुळे जास्त वेळ लागतो. तुम्ही अन्यथा ठरवल्याशिवाय समान फोटो आयात केले जातात

import-similar-library-hint = लायब्ररी आधी तुलना केली असली तरच समान फोटो आढळतात. त्यासाठी लायब्ररीमध्ये “Find similar photos…” वापरा

import-similar-disabled-camera = कॅमेऱ्यांसाठी नाही, कारण त्यांचे प्रिव्ह्यू खूप लहान आहेत

import-leave-files = ते जिथे आहेत तिथेच सोडा

import-camera-copy-disabled-hint = कॅमेरा किंवा मेमरी कार्डवरील फोटो प्रत केले पाहिजेत, कारण ते नेहमीच कनेक्टेड राहणार नाही

import-copy-to-folder = त्यांना फोल्डरमध्ये प्रत करा

import-source-stays = स्रोत जसा आहे तसाच राहतो

import-move-to-folder = त्यांना फोल्डरमध्ये हलवा

import-move-hint = प्रत्येक फोटो त्याच्या प्रतीची तपासणी केल्यानंतर स्रोतातून हटवला जातो

import-destination-folder = फोटोंसाठी फोल्डर

import-by-date = वर्ष, महिना आणि दिवसासाठी उपफोल्डर्स वापरा

import-back-to-library-hint = लायब्ररीवर परत (Esc)

import-folder-missing = हे फोल्डर अस्तित्वात नाही: { $path }

import-project-folder = प्रकल्पाच्या डिस्कवरील फोल्डरमध्ये

import-project-folder-hint = सुचवले कारण फोटो या प्रकल्पासाठी आहेत. त्याच्या फोल्डरमध्ये आधीच असलेल्या फाइल्स जिथे आहेत तिथेच राहतात. दुसरा पर्याय फक्त यावेळी मोजला जातो.

import-new-photos = नवीन फोटो

import-preset = प्रीसेट

import-edits = संपादन

import-keywords = कीवर्ड्स

import-keywords-example-hint = Client X, Places/Italy

import-keywords-separator-hint = स्वल्पविरामाने वेगळे. / कीवर्ड दुसऱ्यात ठेवतो

import-metadata = मेटाडेटा

import-template-deleted = हटवलेले टेम्पलेट

import-custom-template-hint = फोटोंना मूल्य नसलेली कस्टम फील्ड भरते

import-same-as-previous = मागील फोटोंसारखेच

import-previous-edits-hint = त्याचे समायोजन, लेयर, दुरुस्ती आणि क्रॉपशिवाय

import-no-develop-presets = येथे निवडण्यासाठी डेव्हलप मध्ये प्रीसेट जतन करा

import-only-watched-folder = फक्त पाहिलेल्या फोल्डरसाठी

import-delete = हटवा

import-delete-preset-hint = लायब्ररी बदलत नाही

import-save-ellipsis = जतन करा…

import-save-preset-hint = पुन्हा वापरण्यासाठी खालील निवडी जतन करा

import-preset-name-hint = प्रीसेट नाव

import-action-save = जतन करा

import-action-replace = बदला

import-save-presets-error = प्रीसेट जतन करता आले नाहीत: { $technical-details }

import-edits-as-imported = जसे आयात केले आहे

import-edits-from-library = लायब्ररीमधील फोटोंचे

import-choice-name = { $choice ->
    [skip] वगळा
    [replace] बदला
    [keep-both] दोन्ही ठेवा
   *[undecided] अनिर्णित
}

import-choice-description = { $choice ->
    [skip] फक्त लायब्ररीमधील फोटो ठेवा
    [replace] लायब्ररीच्या संपादन आणि रेटिंगसह नवीन फाइल वापरा
   *[keep-both] नवीन फाइल दुसरा फोटो म्हणून आयात करा
}

import-badge = { $kind ->
    [replaces] बदलते
    [keep-both] दोन्ही ठेवा
    [keep] ठेवा
    [in-library] लायब्ररीमध्ये
    [same-shot] लायब्ररीमध्ये समान शॉट
    [similar-in-library] लायब्ररीमध्ये समान
    [similar-new] समान नवीन फोटो
    [sharpest] अधिक शार्प
    [stays] राहतो
   *[similar] समान
}

import-review-title = { $side ->
    [new-file] नवीन फाइल
    [in-library] लायब्ररीमध्ये
    [stays] राहतो
   *[similar] समान
}

import-facts-label = { $field ->
    [name] नाव
    [pixels] पिक्सेल
    [file-size] फाइल आकार
    [taken] घेतले
    [folder] फोल्डर
   *[edits] संपादन
}

import-edits-text = { $state ->
    [edited] संपादित
   *[not-edited] संपादित नाही
}{ $rating-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $rating }
}{ $variant-kind ->
    [zero] { "" }
   *[nonzero] { ", " }व्हर्च्युअल प्रत { $variant }
}

import-loading = लोड करत आहे…

import-only-small-preview = आयात होईपर्यंत फक्त लहान प्रिव्ह्यू

import-all-photos = सर्व फोटो

import-back-to-all-photos-hint = सर्व फोटोंवर परत (Esc)

import-previous-photo-hint = मागील फोटो (डावा बाण की)

import-next-photo-hint = पुढील फोटो (उजवा बाण की)

import-review-similar-look = समान दिसतो. हे प्रत, किंवा समान विषयाचा दुसरा फोटो असू शकते

import-review-same-shot = समान नाव आणि वेळ, पण दुसरी फाइल

import-review-camera-same = समान नाव, आकार आणि वेळ

import-review-identical = फाइल्स समान आहेत

import-copy-number = प्रत { $number }

import-choice-shortcut-hint = { $choice ->
    [skip] की { $number }
    [replace] मागील फाइल हटवली जात नाही. व्हर्च्युअल प्रती देखील नवीन फाइल वापरतात. की { $number }
   *[keep-both] लायब्ररीमधील फोटो बदलत नाही. की { $number }
}

import-choice-disabled-hint = लायब्ररीकडे ही फाइल RAW फोटोंचा JPEG म्हणून आहे, किंवा दोन्हीपैकी फक्त एक RAW फाइल आहे. समान संपादन बसणार नाही

import-use-choice-for-all = “{ $choice ->
    [skip] वगळा
    [replace] बदला
   *[keep-both] दोन्ही ठेवा
}” सर्व { $count } { $kind ->
    [identical] समान
   *[matching] जुळणारे
} फोटोंसाठी वापरा

import-duplicate-counts = { $skip-kind ->
    [zero] { "" }
   *[nonzero] वगळा: { $skip }
}{ $replace-kind ->
    [zero] { "" }
   *[nonzero] { $skip-kind ->
    [zero] { "" }
   *[nonzero] { " · " }
}बदला: { $replace }
}{ $keep-both-kind ->
    [zero] { "" }
   *[nonzero] { $skip-kind ->
    [zero] { $replace-kind ->
    [zero] { "" }
   *[nonzero] { " · " }
}
   *[nonzero] { " · " }
}दोन्ही ठेवा: { $keep-both }
}

import-watch-folder-with-new-photos = नवीन फोटोंसह फोल्डर

import-watch-combine-hint = शॉटची RAW आणि JPEG फाइल एक फोटो बनतात

import-watch-show-each-large = प्रत्येक नवीन फोटो मोठा दाखवा

import-watch-description = या फोल्डरमधील नवीन फोटो लगेच आयात केले जातात. तुमच्या कॅमेऱ्याचे सॉफ्टवेअर त्याचे फोटो जिथे जतन करते ते फोल्डर निवडा.

import-watch-folder-to-watch = पाहण्याचे फोल्डर

import-watch-import-existing = तेथे आधीच असलेले फोटो आयात करा

import-watch-missing-folder = आधी पाहण्याचे फोल्डर निवडा

import-watch-title = फोल्डर पाहा

import-watch-start = पाहणे सुरू करा

import-watching = { $folder } पाहत आहे

import-watching-without-exports = { $folder } पाहत आहे, प्रकल्पांच्या निर्यातशिवाय

import-watch-session-ended = सत्र संपले: { $count ->
    [one] { $count } फोटो
   *[other] { $count } फोटो
} जोडले

import-watch-stopped = फोल्डर पाहणे थांबवले: { $count ->
    [one] { $count } फोटो
   *[other] { $count } फोटो
} जोडले

import-watch-internal-error = फोल्डर पाहणे थांबवले: अंतर्गत त्रुटी होती

import-watch-new-photos = नवीन फोटो: { $count ->
    [one] { $count } फोटो
   *[other] { $count } फोटो
}

import-watch-stop = पाहणे थांबवा

import-watch-show-new-photos = नवीन फोटो दाखवा

import-watch-show-new-photos-hint = लायब्ररी उघडलेली असताना प्रत्येक नवीन फोटो मोठा दाखवा

import-watch-not-imported = { $count } आयात केले नाहीत

import-watch-retry-hint = स्वयंचलितपणे पुन्हा प्रयत्न केला

import-watch-unavailable = पाहिलेले फोल्डर उपलब्ध नाही

import-watch-session-count = { $name }: { $count } नवीन

import-watch-folder-count = { $name } पाहत आहे: { $count } नवीन

# Tethered sessions. Session names, camera models, firmware versions, setting
# values of the camera, and raw diagnostics are values and remain verbatim.
# Select keys are stable app values, not English text. The storage keys match
# the stable capturetarget values of the camera contract.
import-tether-folder-hint = सर्व सत्रांसाठी फोल्डर
import-tether-subfolders = { $subfolders ->
    [none] उपफोल्डर्स नाहीत
    [by-hour] प्रत्येक तासासाठी उपफोल्डर
   *[by-shot-number] प्रत्येक 100 शॉटसाठी उपफोल्डर
}
import-tether-missing-library = आधी libgphoto2 स्थापित करा
import-tether-missing-session-name = आधी सत्रासाठी नाव प्रविष्ट करा
import-tether-missing-folder = आधी फोटो जिथे जतन करायचे ते निवडा
import-tether-install-macos = ते Homebrew सह स्थापित करा: brew install libgphoto2
import-tether-install-linux = पॅकेज libgphoto2 (Fedora) किंवा libgphoto2-6 (Debian आणि Ubuntu) स्थापित करा
import-tether-library-missing = कॅमेरे नियंत्रित करण्यासाठी मुक्त लायब्ररी libgphoto2 ची आवश्यकता आहे, जी सापडली नाही.
import-tether-error-library-missing = libgphoto2 स्थापित नाही: { $technical-details }
import-tether-error-in-use = दुसरा प्रोग्राम कॅमेरा वापरत आहे. त्याचे फोटो दाखवणारे प्रोग्राम बंद करा
import-tether-error-disconnected = कॅमेऱ्याचा कनेक्शन तुटला
import-tether-error-busy = कॅमेरा व्यस्त आहे
import-tether-error-not-supported = कॅमेरा याला समर्थित करत नाही
import-tether-check-again = पुन्हा तपासा
import-tether-watch-works = “Watch a folder…” त्याशिवाय कार्य करते.
import-tether-description = सत्राचे फोटो त्यांच्या स्वतःच्या फोल्डरमध्ये जतन केले जातात, आणि आयात केले जातात.
import-tether-session-label = सत्र
import-tether-session-name-hint = सत्राचे नाव
import-tether-save-folder-in = त्याचे फोल्डर यात जतन करा
import-tether-session-exists = हे सत्र आधीच अस्तित्वात आहे, आणि ते पुढे चालू ठेवले जाते.
import-tether-session-title = टेथर्ड सत्र
import-tether-start-session = सत्र सुरू करा
import-tether-next-photos-title = पुढील फोटो
import-tether-next-photos-description = आयात केले जातात तेव्हा या सत्राच्या पुढील फोटोंना काय मिळते.
import-tether-use-for-next = पुढील फोटोंसाठी वापरा
import-tether-setting-name = { $kind ->
    [shutter-speed] शटर स्पीड
    [aperture] अपर्चर
    [iso] ISO
    [exposure-compensation] एक्स्पोजर कॉम्पेन्सेशन
    [white-balance] व्हाईट बॅलन्स
    [focus-mode] फोकस मोड
   *[storage] फोटो येथे जतन करा
}
import-tether-setting-short-name = { $kind ->
    [iso] ISO
    [exposure-compensation] ±
    [white-balance] WB
    [focus-mode] फोकस
   *[storage] येथे जतन करा
}
import-tether-setting-fixed-hint = { $name }, कॅमेऱ्याने निवडलेले
import-tether-storage-choice = { $storage ->
    [internal-ram] फक्त हा संगणक
   *[memory-card] मेमरी कार्ड देखील
}
import-tether-capturing = कॅप्चर करत आहे…
import-tether-capture = कॅप्चर करा
import-tether-take-photo = फोटो घ्या
import-tether-firmware = फर्मवेअर { $version }
import-tether-firmware-unknown = फर्मवेअर माहीत नाही
import-tether-live-view = लाइव्ह व्ह्यू
import-tether-connecting = कनेक्ट करत आहे…
import-tether-disconnect = डिस्कनेक्ट करा
import-tether-session-ellipsis = टेथर्ड सत्र…
import-tether-button-hint = USB द्वारे कनेक्ट केलेला कॅमेरा नियंत्रित करा, आणि त्याचे फोटो लगेच आयात करा
import-tether-session-started = “{ $name }” सुरू केले
import-tether-camera-lost = { $model }: { $technical-details }
import-tether-saving = शेवटचे फोटो जतन करत आहे…
import-tether-connect-hint = USB केबलसह कॅमेरा कनेक्ट करा, आणि तो चालू करा.
import-tether-connect-camera = { $model } कनेक्ट करा
import-tether-next-photos-hint = पुढील फोटोंना मिळणारे संपादन आणि कीवर्ड्स निवडा
import-tether-next-photos-ellipsis = पुढील फोटो…
import-tether-end-session = सत्र संपवा
import-tether-live-view-of = { $model } चा लाइव्ह व्ह्यू
import-tether-close-live-view = लाइव्ह व्ह्यू बंद करा

# Stacks in the import view: new photos that look similar are shown as one photo
# until the user opens them. "Decided" groups have a choice for each photo.
import-stacks-toggle = समान फोटो स्टॅक करा
import-stacks-toggle-hint = समान दिसणारे नवीन फोटो एक म्हणून दाखवा. तुम्ही अन्यथा ठरवल्याशिवाय ते सर्व आयात केले जातात
import-groups-decided = { $groups ->
    [one] { $groups } गट, { $decided } ठरवलेले
   *[other] { $groups } गट, { $decided } ठरवलेले
}
import-groups-review = गट तपासा…
import-groups-review-hint = समान नवीन फोटो बाजूबाजूला तुलना करा, आणि कोणते आयात करायचे ते निवडा
# Short labels on a small photo.
import-stack-identical = समान फाइल्स
import-stack-burst = बर्स्ट · { $seconds } से
import-stack-same-time = समान वेळ
import-stack-similar = समान
# The same for the title of an open stack.
import-stack-title-identical = { $count ->
    [one] { $count } समान फाइल
   *[other] { $count } समान फाइल्स
}
import-stack-title-burst = { $count ->
    [one] बर्स्ट · { $seconds } से मध्ये { $count } फोटो
   *[other] बर्स्ट · { $seconds } से मध्ये { $count } फोटो
}
import-stack-title-same-time = { $count ->
    [one] समान वेळेचा { $count } समान फोटो
   *[other] समान वेळेचे { $count } समान फोटो
}
import-stack-title-similar = { $count ->
    [one] { $count } समान फोटो
   *[other] { $count } समान फोटो
}
# How many photos of a stack are imported.
import-stack-imported = { $count } पैकी { $imported }
import-stack-library = लायब्ररीमध्ये { $count } समान
import-stack-open-hint = ते सर्व दाखवण्यासाठी क्लिक करा
import-stack-close-hint = ते पुन्हा लपवण्यासाठी क्लिक करा
import-stack-compare = तुलना करा…
import-stack-compare-hint = हे फोटो बाजूबाजूला तुलना करा (स्पेस बार)
import-stack-keep-all = सर्व ठेवा
import-stack-keep-all-hint = समान फाइल्ससह ते सर्व आयात करा, आणि ते पुन्हा एकत्र आढळले जाणार नाहीत
import-stack-collapse = कोलॅप्स करा
import-stack-collapse-hint = ते पुन्हा एक स्टॅक म्हणून दाखवा (Esc)

# Comparing the photos of a group with the best one so far. The best photo is on
# the left, and the photo to decide about is on the right.
import-group-best = आतापर्यंत सर्वोत्तम
import-group-number = { $total } पैकी गट { $number }
import-group-counts = { $kept } ठेवले · { $skipped } वगळले · { $undecided } अनिर्णित
import-group-previous-hint = मागील गट (वरचा बाण की)
import-group-next-hint = पुढील गट (खालचा बाण की)
import-group-skip = वगळा
import-group-skip-text = उजवीकडील फोटो आयात करू नका
import-group-skip-hint = फाइल जिथे आहे तिथेच राहते
import-group-keep = ठेवा
import-group-keep-text = दोन्ही आयात करा, आणि ते पुन्हा एकत्र आढळले जाणार नाहीत
import-group-keep-hint = निर्णय नसलेल्या फोटोंची देखील आयात केली जाते, पण लायब्ररी त्यांना पुन्हा शोधते
import-group-better = चांगले
import-group-better-text = इतरांची उजवीकडील फोटोंशी तुलना करा
import-group-better-hint = तो आतापर्यंतचा सर्वोत्तम फोटो बनतो. तुम्ही मागीलाबद्दल नंतर ठरवता
import-group-undecided = अनिर्णित
import-group-skip-rest = उर्वरित वगळा
import-group-skip-rest-hint = या गटाचा फक्त सर्वोत्तम फोटो, आणि तुम्ही ठेवलेले आयात करा
import-group-keep-rest = उर्वरित ठेवा
import-group-keep-rest-hint = या गटातील तुम्ही ज्यांच्याबद्दल ठरवले नाही ते सर्व फोटो ठेवा
import-group-undo = पूर्ववत करा
import-group-undo-hint = शेवटचा निर्णय परत घ्या (Ctrl+Z, किंवा Mac वर Cmd+Z)
# A button with the key that does the same, like "Skip (X)".
import-group-with-key = { $action } ({ $key })
# The title of a photo that is clearly sharper than others of its group.
import-group-sharpest = { $title } · अधिक शार्प
import-sharpest-hint = या गटातील इतर फोटोंपेक्षा स्पष्टपणे अधिक शार्प. चेहरे स्वतः तपासा, कारण शार्प पार्श्वभूमी देखील मोजली जाते
import-group-identical-hint = तुम्ही अधिक ठेवल्याशिवाय यातील फक्त एकच फाइल आयात केली जाते
import-groups-all-decided = तुम्ही सर्व गटांबद्दल ठरवले
# Develop shell: the tool tabs beside the photo. Widget and scroll identities
# use the stable DevelopTab key, never these labels.
develop-tab-looks = लुक्स
develop-tab-light = प्रकाश
develop-tab-color = रंग
develop-tab-detail = तपशील
develop-tab-mask = मास्क
develop-tab-lens = लेन्स
develop-tab-crop = क्रॉप
develop-tab-history = इतिहास
develop-tab-looks-help = कॅमेरा प्रोफाइल, लुक्स आणि प्रीसेट
develop-tab-light-help = एक्स्पोजर, कॉन्ट्रास्ट आणि कर्व्स
develop-tab-color-help = व्हाईट बॅलन्स, सॅच्युरेशन, ब्लॅक अँड व्हाईट, एकल रंग आणि रंग ग्रेडिंग
develop-tab-detail-help = शार्पनिंग, नॉइज रिडक्शन, स्मूथ त्वचा, विग्नेट आणि ग्रेन
develop-tab-mask-help = निवडलेल्या लेयरची अपारदर्शकता, ब्लेंड मोड आणि क्षेत्र
develop-tab-lens-help = विकृती, रंग फ्रिन्जेस आणि गडद कोपरे दुरुस्त करा
develop-tab-crop-help = क्रॉप करा, सरळ करा, पर्स्पेक्टिव्ह दुरुस्त करा, फिरवा किंवा फ्लिप करा
develop-tab-history-photo-help = स्नॅपशॉट, संपादन टप्पे आणि फोटोची माहिती

# Develop photo info, in the History tab. The values are raw data: filenames, camera and lens
# metadata, coordinates, and dimensions stay verbatim.
develop-info-title = माहिती
develop-info-file = फाइल
develop-info-format = फॉरमॅट
develop-info-size = आकार
develop-info-cropped = क्रॉप केले
develop-info-hdr = HDR
# { $stops } is the raw number of stops, formatted by the app.
develop-info-hdr-value = पांढऱ्याच्या { $stops } स्टॉप्सपर्यंत हायलाइट्स
develop-info-taken = घेतले
develop-info-camera = कॅमेरा
develop-info-lens = लेन्स
develop-info-focal-length = फोकल लांबी
develop-info-aperture = अपर्चर
develop-info-iso = ISO
develop-info-shutter = शटर
develop-info-location = स्थान
develop-info-focus-area = फोकस क्षेत्र
develop-info-focus-distance = फोकस अंतर

# Develop history panel chrome.
develop-history-snapshot-name-hint = स्नॅपशॉट नाव
develop-history-new-snapshot = नवीन स्नॅपशॉट
develop-history-rename-snapshot = स्नॅपशॉटचे नाव बदला
develop-history-snapshots-section = स्नॅपशॉट्स
develop-history-steps-section = टप्पे

# Develop history step descriptors. Services deliver presentation-neutral
# descriptors, and these complete messages format them. Snapshot names, author
# names, look names, and layer names are raw values and stay verbatim in their
# arguments. Summaries take each part as a complete message in a named
# argument, so translations can reorder them.
develop-history-unedited = असंपादित
develop-history-first-edits = पहिले संपादन
develop-history-back = मागील टप्प्यावर परत
develop-history-one-part = { $part }
develop-history-two-parts = { $first }, { $second }
develop-history-count = { $count ->
    [one] { $count } बदल
   *[other] { $count } बदल
}
develop-history-author = { $author }: { $step }
develop-history-part-camera-profile = कॅमेरा प्रोफाइल
develop-history-part-ai-noise-removal = AI नॉइज रिमूव्हल
develop-history-part-repair = दुरुस्ती
develop-history-part-lens-correction = लेन्स दुरुस्ती
develop-history-part-crop = क्रॉप
# { $kind } is a stable select key of the adjustment group, not display text.
# Shared with the adjustments panels through the same stable mapping.
develop-adjustment-name = { $kind ->
    [noise-reduction] नॉइज रिडक्शन
    [skin] त्वचा
    [white-balance] व्हाईट बॅलन्स
    [light] प्रकाश
    [curves] कर्व्स
    [mixer] रंग मिक्सर
    [black-white] ब्लॅक अँड व्हाईट
    [color] रंग
    [grading] रंग ग्रेडिंग
    [sharpening] शार्पनिंग
    [vignette] विग्नेट
   *[grain] ग्रेन
}
# { $slider } is a stable select key of the light slider, not display text.
develop-light-slider-name = { $slider ->
    [exposure] एक्स्पोजर
    [brightness] ब्राइटनेस
    [contrast] कॉन्ट्रास्ट
    [highlights] हायलाइट्स
    [shadows] शॅडोज
    [whites] व्हाइट्स
   *[blacks] ब्लॅक्स
}
# { $name } is the raw look name.
develop-history-part-look = लुक “{ $name }”
develop-history-part-no-look = लुक नाही
# { $name } is the raw layer name.
develop-history-part-layer-added-one = “{ $name }” जोडा
develop-history-part-layer-added-count = { $count ->
    [one] { $count } लेयर जोडा
   *[other] { $count } लेयर जोडा
}
develop-history-part-layer-removed-one = “{ $name }” हटवा
develop-history-part-layer-removed-count = { $count ->
    [one] { $count } लेयर हटवा
   *[other] { $count } लेयर हटवा
}
develop-history-part-layers-changed = लेयर्स
develop-history-part-layer-one = लेयर “{ $name }”
develop-history-part-layer-order = लेयर्सचा क्रम

# Develop editor shell: dock titles, the variant selector, and statuses.
# Variant numbers, missing add-on names, and diagnostics are raw values and
# stay verbatim in their arguments. Mixer colors use stable select keys.
develop-dock-layers = लेयर्स
develop-variant-original = मूळ
develop-variant-copy = प्रत { $number }
develop-variant-new-copy = नवीन व्हर्च्युअल प्रत
develop-variant-new-copy-hint = त्याच फोटोंना दुसऱ्या प्रकारे संपादित करा. फाइल प्रत केली जात नाही
develop-status-variant-created = व्हर्च्युअल प्रत { $number } तयार केली
develop-error-variant-create = व्हर्च्युअल प्रत तयार करता आली नाही: { $technical-details }
# { $kind } is a stable select key, not display text; { $number } is the raw
# variant number, supplied for both branches. The status keeps only these
# stable values, so it rerenders after a language change.
develop-status-variant-shown = { $kind ->
    [original] दाखवले: मूळ
   *[copy] दाखवले: प्रत { $number }
}
develop-error-variant-open = प्रत उघडता आली नाही: { $technical-details }
develop-error-histogram = हिस्टोग्राम मोजता आला नाही: { $technical-details }
develop-no-photo-open = कोणताही फोटो उघडलेला नाही
develop-background-title = पार्श्वभूमी
develop-background-hint = संपूर्ण फोटो बदलतो. त्याचा भाग बदलण्यासाठी लेयर जोडा.
develop-dust-repair-count = { $count ->
    [one] { $count } दुरुस्ती
   *[other] { $count } दुरुस्त्या
}
develop-error-preview-update = प्रिव्ह्यू अपडेट करता आला नाही: { $technical-details }
develop-error-preview-before-update = प्रिव्ह्यूपूर्वी अपडेट करता आले नाही: { $technical-details }
develop-error-mask-edit = मास्क संपादित करता आला नाही: { $technical-details }
develop-status-no-mixer-color = बदलण्यासाठी कोणताही रंग नाही. कमी राखाडी असलेल्या गोष्टीवर क्लिक करा
develop-error-mixer-color-pick = मिक्सर रंग निवडता आला नाही: { $technical-details }
# { $color } is a stable select key of the mixer color, not display text, so
# the whole status is localized.
develop-status-mixer-color-chosen = { $color ->
    [red] रंग मिक्सरमध्ये लाल निवडला
    [orange] रंग मिक्सरमध्ये केशरी निवडला
    [yellow] रंग मिक्सरमध्ये पिवळा निवडला
    [green] रंग मिक्सरमध्ये हिरवा निवडला
    [aqua] रंग मिक्सरमध्ये एक्वा निवडला
    [blue] रंग मिक्सरमध्ये निळा निवडला
    [purple] रंग मिक्सरमध्ये जांभळा निवडला
   *[magenta] रंग मिक्सरमध्ये मॅजेंटा निवडला
}
# { $names } are the raw missing add-on names, joined only at render.
develop-missing-add-ons-warning = हा फोटो जेथे संपादित केला होता तेथे वेगळा दिसतो. या संगणकावर नाही: { $names }

# Adjustments panel. Section titles reuse develop-adjustment-name and the seven
# light sliders reuse develop-light-slider-name. Kelvin values, pixel and degree
# units, and the numeric curve readout are raw values and stay verbatim.
develop-wb-pick-gray = राखाडी निवडा
develop-wb-pick-gray-hint = फोटोंमध्ये राखाडी असावी अशा गोष्टीवर क्लिक करा
develop-wb-kelvin = केल्व्हिन
develop-wb-presets = प्रीसेट:
# { $preset } is a stable select key of a white-balance preset, not display
# text. { $name } is the raw preset name, shown verbatim by the `other` branch
# so an unknown future preset is never mislabeled as a known one.
develop-wb-preset-name = { $preset ->
    [daylight] दिवसा प्रकाश
    [cloudy] ढगाळ
    [shade] सावली
    [tungsten] टंगस्टन
    [fluorescent] फ्लोरोसेंट
    [flash] फ्लॅश
   *[other] { $name }
}
develop-wb-temperature = तापमान
develop-wb-tint = टिंट
# { $channel } is a stable select key of a curve channel. RGB is a technical
# token and stays unchanged in every catalog.
develop-channel-name = { $channel ->
    [rgb] RGB
    [red] लाल
    [green] हिरवा
   *[blue] निळा
}
# { $name } is a complete channel-name message.
develop-channel-edited = { $name } •
develop-curve-remove-point = पॉइंट काढा
develop-curve-remove-point-hint = पॉइंट जोडण्यासाठी किंवा निवडण्यासाठी कर्ववर क्लिक करा
develop-mixer-not-used-bw = ब्लॅक अँड व्हाईटमध्ये वापरले नाही
develop-sharpening-amount = प्रमाण
develop-sharpening-radius = त्रिज्या
develop-sharpening-threshold = थ्रेशोल्ड
develop-sharpening-hint = त्रिज्या: तपशीलांचा आकार. थ्रेशोल्ड: नॉइज आणि स्मूथ क्षेत्रे सोडून देते.
develop-noise-luminance = ल्युमिनन्स
develop-noise-keep-detail = तपशील ठेवा
develop-noise-color = रंग
develop-skin-smoothness = स्मूथनेस
develop-skin-even-color = समान रंग
develop-skin-keep-pores = छिद्रे ठेवा
develop-skin-size = आकार
develop-skin-hint = त्वचा निवडणाऱ्या लेयरसाठी. समान रंग: लाल क्षेत्रे कमकुवत करतो. आकार: फोटोंमधील सर्वात मोठ्या असमानतेचा, साधारण मुरुमाच्या रुंदीइतका.
develop-vignette-amount = प्रमाण
develop-vignette-midpoint = मध्यबिंदू
develop-vignette-roundness = गोलाई
develop-vignette-feather = फेदर
develop-vignette-hint = मध्यबिंदू: केंद्रापासून अंतर. गोलाई: डावीकडे आयत, उजवीकडे वर्तुळ. फेदर: कडा किती मऊ आहे.
develop-grain-amount = प्रमाण
develop-grain-size = आकार
develop-grain-roughness = रफनेस
develop-grain-hint = त्याचे मूल्यांकन करण्यासाठी 100% वर झूम करा. लहान चित्रे त्याचे कमी दाखवतात.
develop-color-vibrance = व्हायब्रन्स
develop-color-saturation = सॅच्युरेशन
develop-slider-reset-hint = रीसेट करण्यासाठी डबल-क्लिक करा

# Color tools: the color mixer, color grading, and black and white.
# { $color } is a stable select key of a mixer color, not display text.
develop-mixer-color-name = { $color ->
    [red] लाल
    [orange] केशरी
    [yellow] पिवळा
    [green] हिरवा
    [aqua] एक्वा
    [blue] निळा
    [purple] जांभळा
   *[magenta] मॅजेंटा
}
develop-pick-from-photo = फोटोंमधून निवडा
develop-mixer-pick-hint = येथे निवडण्यासाठी फोटोंमधील रंगावर क्लिक करा
develop-mixer-hue = ह्यू
# { $before } and { $after } are stable select keys of the neighboring mixer
# colors. English lowercases the color names here, unlike the standalone labels.
develop-mixer-hue-hint = डावीकडे: अधिक { $before ->
    [red] लाल
    [orange] केशरी
    [yellow] पिवळा
    [green] हिरवा
    [aqua] एक्वा
    [blue] निळा
    [purple] जांभळा
   *[magenta] मॅजेंटा
}. उजवीकडे: अधिक { $after ->
    [red] लाल
    [orange] केशरी
    [yellow] पिवळा
    [green] हिरवा
    [aqua] एक्वा
    [blue] निळा
    [purple] जांभळा
   *[magenta] मॅजेंटा
}.
develop-mixer-saturation = सॅच्युरेशन
develop-mixer-luminance = ल्युमिनन्स
# { $tone } is a stable select key of a grading tone, not display text.
develop-tone-name = { $tone ->
    [shadows] शॅडोज
    [midtones] मिडटोन्स
   *[highlights] हायलाइट्स
}
develop-grading-wheel-hint = रंग जोडण्यासाठी व्हीलमध्ये ड्रॅग करा. डबल-क्लिक ते काढते
develop-grading-hue = ह्यू
develop-grading-saturation = सॅच्युरेशन
develop-grading-luminance = ल्युमिनन्स
develop-grading-blending = ब्लेंडिंग
develop-grading-balance = बॅलन्स
develop-grading-hint = ब्लेंडिंग: टोन्स किती ओव्हरलॅप करतात. बॅलन्स: डावीकडे अधिक टोन्स शॅडोज म्हणून मोजले जातात, उजवीकडे हायलाइट्स म्हणून.
develop-bw-remove-color = रंग काढा
develop-bw-remove-color-hint = रंग ग्रेडिंग अजूनही कार्य करते, उदाहरणार्थ सेपियासाठी
develop-bw-filter = फिल्टर
# { $filter } is a stable select key of a black-and-white filter, not display
# text. { $name } is the raw filter name, shown verbatim by the `other` branch
# so an unknown value is never mislabeled as a known filter.
develop-bw-filter-name = { $filter ->
    [none] काहीही नाही
    [yellow] पिवळा
    [orange] केशरी
    [red] लाल
    [green] हिरवा
    [blue] निळा
   *[other] { $name }
}
develop-bw-filter-custom = कस्टम
develop-bw-filter-hint = लेन्ससमोर रंगीत फिल्टरसारखे

# Hue-range wheel for masks. The degree unit and the color readout are raw.
develop-hue-pick-hint = रेंज तेथे हलवण्यासाठी फोटोंमधील रंगावर क्लिक करा
develop-hue-wheel-hint = रेंज इतर रंगांकडे ड्रॅग करा, तिला रुंद करण्यासाठी तिच्या बाजू, आणि रंग किती सॅच्युरेटेड आहेत ते निवडण्यासाठी तिचे कर्व्स.{ "\u000A" }राखाडी मध्यभागी आहे. रेंज तेथे हलवण्यासाठी बाहेर क्लिक करा
develop-hue-hue = ह्यू
develop-hue-width = रुंदी
develop-hue-least-saturated = सर्वात कमी सॅच्युरेटेड
develop-hue-most-saturated = सर्वात जास्त सॅच्युरेटेड
develop-hue-smoothness = स्मूथनेस
develop-error-hue-pick = रंग निवडता आला नाही: { $technical-details }
develop-status-hue-gray = हे राखाडी आहे. रंग असलेल्या गोष्टीवर क्लिक करा

# Grey picker for the white balance. The RGB percent readout is a raw technical
# value and stays verbatim.
develop-error-grey-pick = व्हाईट बॅलन्स निवडता आला नाही: { $technical-details }
develop-status-grey-too-dark = तेथे रंग पाहण्यासाठी खूप गडद. अधिक उजळ राखाडीवर क्लिक करा
develop-status-grey-too-bright = तेथे खूप उजळ, त्यामुळे त्याचा रंग हरवला आहे. अधिक गडद राखाडीवर क्लिक करा
develop-status-grey-out-of-range = हा रंग राखाडी होण्यासाठी खूप मजबूत आहे. व्हाईट बॅलन्स त्याच्या मर्यादेत आहे
develop-status-grey-set = व्हाईट बॅलन्स सेट केला
develop-grey-hint-too-dark = खूप गडद
develop-grey-hint-too-bright = खूप उजळ
develop-grey-hint-gray = आधीच राखाडी
develop-grey-hint-colorful = खूप रंगीत
develop-grey-hint-click = राखाडी करण्यासाठी क्लिक करा

# Histogram. The style choices reuse histogram-brightness and the raw RGB token.
develop-histogram-hint = रंग आणि ब्राइटनेसमध्ये स्विच करण्यासाठी क्लिक करा
# { $stops } is the raw number of stops above white.
develop-histogram-hint-hdr = रंग आणि ब्राइटनेसमध्ये स्विच करण्यासाठी क्लिक करा{ "\u000A" }उजळ रेषेच्या उजवीकडे: पांढऱ्यापेक्षा उजळ हायलाइट्स, { $stops ->
    [one] { $stops } स्टॉपपर्यंत
   *[other] { $stops } स्टॉप्सपर्यंत
}
# { $kind } is a stable select key (shadows/highlights); { $percent } is the raw
# formatted percentage or dash.
develop-histogram-clipping = { $kind ->
    [shadows] शॅडोज
   *[highlights] हायलाइट्स
} { $percent }
develop-histogram-clipping-shadows-hint = शॅडोज: किमान एका रंग चॅनेलमध्ये हरवलेला तपशील असलेला फोटोंचा भाग
develop-histogram-clipping-highlights-hint = हायलाइट्स: किमान एका रंग चॅनेलमध्ये हरवलेला तपशील असलेला फोटोंचा भाग
develop-histogram-clipping-highlights-hdr-hint = हायलाइट्स: हा स्क्रीन दाखवू शकते त्यापेक्षा उजळ असलेला फोटोंचा भाग

# AI noise removal. The raw fallback problem text goes only through
# technical-details in the localized wrapper.
develop-denoise-toggle = AI नॉइज रिमूव्हल
develop-denoise-toggle-hint = कमी प्रकाशात घेतलेल्या फोटोंसाठी. या संगणकावरील न्यूरल नेटवर्क नॉइज काढते आणि तपशील ठेवते. फोटो कुठेही पाठवला जात नाही
develop-denoise-amount = प्रमाण
# { $percent } is the raw formatted progress percentage.
develop-denoise-progress = नॉइज काढत आहे… { $percent }%
develop-error-denoise = नॉइज काढता आला नाही: { $technical-details }
develop-status-denoise-fallback = ग्राफिक्स कार्डशिवाय नॉइज काढला, जो हळुवार आहे ({ $technical-details })

# Dodge and burn choices. The stored layer names are raw persisted values and
# are never localized; only the choice labels are.
develop-dodge-burn-title = डोज आणि बर्न
# { $change } is a stable select key (dodge/burn), not display text.
develop-dodge-burn-change = { $change ->
    [dodge] डोज
   *[burn] बर्न
}
develop-dodge-burn-dodge-hint = फोटोंचे भाग हलके करा
develop-dodge-burn-burn-hint = फोटोंचे भाग गडद करा
develop-dodge-burn-change-label = बदला
# { $tones } is a stable select key of the reacting brightness range.
develop-dodge-burn-tones = { $tones ->
    [all] सर्व टोन्स
    [shadows] शॅडोज
    [midtones] मिडटोन्स
   *[highlights] हायलाइट्स
}
develop-dodge-burn-tones-hint = असंपादित फोटोंमधील त्यांच्या ब्राइटनेसनुसार कोणते भाग प्रतिक्रिया देतात
develop-dodge-burn-hint = ते मजबूत करण्यासाठी ठिकाणी पुन्हा पेंट करा. Alt त्यातील काही काढते.

# Color chart camera profiles. The editable default profile name and the made
# profile's name are raw persisted values and stay verbatim. Unknown chart
# diagnostics appear only as technical details.
develop-chart-new-profile = रंग चार्टमधून नवीन प्रोफाइल…
develop-chart-new-profile-hint = Calibrite ColorChecker Passport Photo 2 सारख्या 24 पॅचेसच्या रंग चार्टच्या फोटोंमधून तुमच्या कॅमेऱ्यासाठी प्रोफाइल बनवा
develop-chart-not-found = कोणताही रंग चार्ट आढळला नाही. कोपरे त्याच्या पॅचेसवर हलवा
develop-error-chart-search = रंग चार्ट शोधता आला नाही: { $technical-details }
develop-chart-title = रंग चार्टमधून प्रोफाइल
develop-chart-searching = चार्ट शोधत आहे…
# { $before } and { $after } are the raw formatted average color differences.
develop-chart-difference = या फोटोंमधील सरासरी रंग फरक: विना { $before } आणि प्रोफाइलसह { $after }
develop-chart-difference-hint = व्हाईट बॅलन्स दुरुस्त केलेल्या 24 पॅचेसवर मोजले (CIEDE2000). सुमारे 1 क्वचितच दिसतो
# { $best } is the raw formatted achievable difference.
develop-chart-cast-warning = ⚠ कॅमेऱ्याचा व्हाईट बॅलन्स या प्रकाशाशी जुळत नाही. तुम्ही तो कॅमेऱ्यात सेट करून फोटो पुन्हा घेतल्यास, फरक { $best } असू शकतो
# { $kind } is a stable select key of the chart problem, not display text. The
# four domain branches keep the exact warning messages; `other` is for
# unstructured errors and shows the raw diagnostic as technical details.
develop-chart-problem = { $kind ->
    [not-found] ⚠ चार्ट या ठिकाणी नाही. कोपरे 24 रंग पॅचेसच्या कोपऱ्यांवर हलवा
    [too-bright] ⚠ पांढरा पॅच मोजण्यासाठी खूप उजळ आहे. कमी एक्स्पोजरसह फोटो घ्या
    [too-dark] ⚠ चार्ट खूप गडद आहे. अधिक एक्स्पोजरसह फोटो घ्या
    [unusable] ⚠ या रंगांना कोणतेही प्रोफाइल जुळत नाही. प्रतिबिंबशिवाय समान प्रकाशात फोटो घ्या
   *[other] ⚠ { $technical-details }
}
develop-chart-move-corners = कोपरे 24 रंग पॅचेसच्या कोपऱ्यांवर हलवा
develop-chart-name = नाव
develop-chart-set-wb = व्हाईट बॅलन्स सेट करा
develop-chart-set-wb-hint = या फोटोंमध्ये राखाडी पॅचेस राखाडी करते
develop-chart-set-exposure = एक्स्पोजर सेट करा
develop-chart-set-exposure-hint = राखाडी पॅचेसना ते परावर्तित करतात तो प्रकाश देते, मध्यम राखाडीसाठी 18%
develop-chart-make-profile = प्रोफाइल बनवा
develop-chart-find-again = पुन्हा शोधा
# { $name } is the raw made-profile name.
develop-chart-profile-made = प्रोफाइल “{ $name }” बनवले. तुम्ही ते या प्रकाशातील इतर फोटोंना प्रत करू शकता
# { $kind } is a stable select key of the chart problem, not display text. The
# four domain branches keep "Failed to make the profile: <problem>" exactly;
# `other` shows the raw diagnostic as technical details. This is the status-bar
# operation error, distinct from the canvas warning develop-chart-problem.
develop-error-chart-profile = { $kind ->
    [not-found] प्रोफाइल बनवता आले नाही: चार्ट या ठिकाणी नाही. कोपरे 24 रंग पॅचेसच्या कोपऱ्यांवर हलवा
    [too-bright] प्रोफाइल बनवता आले नाही: पांढरा पॅच मोजण्यासाठी खूप उजळ आहे. कमी एक्स्पोजरसह फोटो घ्या
    [too-dark] प्रोफाइल बनवता आले नाही: चार्ट खूप गडद आहे. अधिक एक्स्पोजरसह फोटो घ्या
    [unusable] प्रोफाइल बनवता आले नाही: या रंगांना कोणतेही प्रोफाइल जुळत नाही. प्रतिबिंबशिवाय समान प्रकाशात फोटो घ्या
   *[other] प्रोफाइल बनवता आले नाही: { $technical-details }
}
# Raw fallback when a non-chart ServiceError has no shared structured mapping.
develop-error-chart-profile-fallback = प्रोफाइल बनवता आले नाही: { $technical-details }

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
    [standard] स्टँडर्ड
    [neutral] न्यूट्रल
    [flat] फ्लॅट
    [linear] लिनिअर
    [embedded] फोटोंमधून
   *[file] { $name }
}
develop-profile-hint = { $profile ->
    [standard] कॅमेऱ्याशी जुळणारे रंग आणि कॉन्ट्रास्ट
    [neutral] कमी कॉन्ट्रास्ट, गडद आणि उजळ क्षेत्रांमध्ये अधिक तपशीलांसह
    [flat] कमी कॉन्ट्रास्ट, तुमच्या स्वतःच्या संपादनासाठी सुरुवात म्हणून
    [linear] मोजला गेला तो प्रकाश, जो गडद दिसतो
    [embedded] कॅमेरा किंवा दुसऱ्या अनुप्रयोगाने साठवलेले प्रोफाइल
   *[file] आयात केलेले प्रोफाइल
}
# { $camera-kind } is "known" with the raw camera name in { $camera }, or "any".
develop-profile-imported-hint = { $camera-kind ->
    [known] { $camera } साठी आयात केलेले प्रोफाइल
   *[any] कोणत्याही कॅमेऱ्यासाठी आयात केलेले प्रोफाइल
}

# Copy, paste, reset, and profile choice in the Develop toolbar and the Library
# edits menu. RAW is a technical token.
develop-copy-edits = संपादन प्रत करा
develop-copy-edits-hint = या फोटोंचे समायोजन, लुक आणि कॅमेरा प्रोफाइल प्रत करा. त्याचे लेयर्स, क्रॉप, लेन्स दुरुस्ती आणि दुरुस्त्या नाहीत
develop-paste-edits = संपादन पेस्ट करा
develop-paste-edits-hint = या फोटोंसाठी प्रत केलेले समायोजन वापरा
develop-paste-edits-disabled-hint = आधी दुसऱ्या फोटोंचे संपादन प्रत करा
develop-paste-edits-hint-selection = सर्व निवडलेल्या फोटोंसाठी प्रत केलेले संपादन वापरा
develop-paste-edits-disabled-hint-selection = आधी फोटोंचे संपादन प्रत करा
develop-paste-repairs = दुरुस्त्या पेस्ट करा
develop-use-preset-menu = प्रीसेट वापरा
develop-reset-edits = संपादन रीसेट करा…
develop-camera-profile-menu = कॅमेरा प्रोफाइल
develop-camera-profile-disabled-hint = फक्त RAW फोटोंना कॅमेरा प्रोफाइल असते
# { $count } is the numeric number of copied settings.
develop-status-copied-settings = प्रत केले { $count ->
    [one] { $count } सेटिंग
   *[other] { $count } सेटिंग्ज
}
develop-status-nothing-to-copy = या फोटोंना प्रत करण्यासाठी समायोजन नाही
develop-error-copy-edits = समायोजन प्रत करता आले नाही: { $technical-details }
develop-status-nothing-to-paste = पेस्ट करण्यासाठी काहीही नाही. आधी फोटोंचे संपादन प्रत करा
develop-error-change-edits = संपादन बदलता आले नाही: { $technical-details }
# { $count } is the numeric number of photos being checked.
develop-status-checking-profile = { $count ->
    [one] { $count } फोटोंसाठी
   *[other] { $count } फोटोंसाठी
} कॅमेरा प्रोफाइल तपासत आहे…
develop-error-check-profile = कॅमेरा प्रोफाइल तपासता आला नाही: { $technical-details }

# The result of a change of edits, mapped from the owned PendingOperation
# descriptor in edit_presets.rs. { $changed }, { $unfit }, and { $failed } are
# numeric arguments with their own plurals; { $unfit-kind } and { $failed-kind }
# are stable select keys ("zero"/"nonzero") that include or omit the complete
# clauses. { $settings } is the numeric number of pasted settings; { $name } is
# the raw camera-profile or preset name.
develop-status-pasted = पेस्ट केले { $settings ->
    [one] { $settings } सेटिंग
   *[other] { $settings } सेटिंग्ज
} { $changed ->
    [one] { $changed } फोटोंमध्ये
   *[other] { $changed } फोटोंमध्ये
}{ $unfit-kind ->
    [zero] { "" }
   *[nonzero] { ". " }{ $unfit ->
        [one] { $unfit } फोटो
       *[other] { $unfit } फोटो
    } कॅमेरा प्रोफाइल वापरू शकत नाहीत
}{ $failed-kind ->
    [zero] { "" }
   *[nonzero] { ". " }{ $failed ->
        [one] { $failed } फोटो
       *[other] { $failed } फोटो
    } अयशस्वी
}
develop-status-profile-used = { $changed ->
    [one] { $changed } फोटोंसाठी
   *[other] { $changed } फोटोंसाठी
} कॅमेरा प्रोफाइल “{ $name }” वापरले{ $unfit-kind ->
    [zero] { "" }
   *[nonzero] { ". " }{ $unfit ->
        [one] { $unfit } फोटो
       *[other] { $unfit } फोटो
    } कॅमेरा प्रोफाइल वापरू शकत नाहीत
}{ $failed-kind ->
    [zero] { "" }
   *[nonzero] { ". " }{ $failed ->
        [one] { $failed } फोटो
       *[other] { $failed } फोटो
    } अयशस्वी
}
develop-status-preset-used = { $changed ->
    [one] { $changed } फोटोंसाठी
   *[other] { $changed } फोटोंसाठी
} “{ $name }” वापरले{ $unfit-kind ->
    [zero] { "" }
   *[nonzero] { ". " }{ $unfit ->
        [one] { $unfit } फोटो
       *[other] { $unfit } फोटो
    } कॅमेरा प्रोफाइल वापरू शकत नाहीत
}{ $failed-kind ->
    [zero] { "" }
   *[nonzero] { ". " }{ $failed ->
        [one] { $failed } फोटो
       *[other] { $failed } फोटो
    } अयशस्वी
}
develop-status-reset = रीसेट केले { $changed ->
    [one] { $changed } फोटो
   *[other] { $changed } फोटो
}{ $unfit-kind ->
    [zero] { "" }
   *[nonzero] { ". " }{ $unfit ->
        [one] { $unfit } फोटो
       *[other] { $unfit } फोटो
    } कॅमेरा प्रोफाइल वापरू शकत नाहीत
}{ $failed-kind ->
    [zero] { "" }
   *[nonzero] { ". " }{ $failed ->
        [one] { $failed } फोटो
       *[other] { $failed } फोटो
    } अयशस्वी
}
# When nothing changed, the operation does not appear. { $unfit-kind } chooses
# between the two bases; the failed clause follows either.
develop-status-nothing-changed = { $unfit-kind ->
    [zero] काहीही बदलले नाही. फोटो आधीच तसे दिसतात
   *[nonzero] काहीही बदलले नाही. { $unfit ->
        [one] { $unfit } फोटो
       *[other] { $unfit } फोटो
    } कॅमेरा प्रोफाइल वापरू शकत नाहीत
}{ $failed-kind ->
    [zero] { "" }
   *[nonzero] { ". " }{ $failed ->
        [one] { $failed } फोटो
       *[other] { $failed } फोटो
    } अयशस्वी
}

# The reset confirmation, with complete title, text, and accept messages.
# { $count } is the numeric number of photos to reset.
develop-reset-question = { $count ->
    [one] { $count } फोटोंचे
   *[other] { $count } फोटोंचे
} संपादन रीसेट करायचे?
develop-reset-text = समायोजन, लेयर्स, क्रॉप आणि दुरुस्त्या काढल्या जातात. डेव्हलप मध्ये प्रत्येक फोटोंचा इतिहास मागील संपादन ठेवतो.
develop-reset-accept = संपादन रीसेट करा

# The presets panel and its save and manage dialogs. DialogCancel is shared;
# the action labels are scoped to the Develop dialogs.
develop-presets-title = प्रीसेट
develop-save-as-preset = प्रीसेट म्हणून जतन करा…
develop-save-as-preset-hint = इतर फोटोंसाठी समायोजन आणि लुक जतन करा
develop-save-as-preset-disabled-hint = या फोटोंना जतन करण्यासाठी समायोजन नाही
develop-rename-or-delete = नाव बदला किंवा हटवा…
develop-no-presets = जतन केलेले प्रीसेट नाहीत
develop-save-preset-title = प्रीसेट म्हणून जतन करा
develop-preset-name-hint = नाव
develop-preset-replace-warning = हे समान नावाचे प्रीसेट बदलते
develop-action-save = जतन करा
develop-action-replace = बदला
develop-action-rename = नाव बदला
develop-action-delete = हटवा
develop-action-close = बंद करा
develop-action-import = आयात करा…
develop-action-export = निर्यात करा…
develop-action-export-all = सर्व निर्यात करा…
# { $name } is the raw preset name.
develop-status-preset-saved = प्रीसेट “{ $name }” जतन केले
# { $name } is the raw new preset name.
develop-status-preset-renamed = प्रीसेटचे नाव “{ $name }” ठेवले
develop-status-preset-name-taken = या नावाची प्रीसेट आधीच अस्तित्वात आहे
develop-error-preset-rename = प्रीसेटचे नाव बदलता आले नाही: { $technical-details }
# { $name } is the raw deleted preset name.
develop-status-preset-deleted = प्रीसेट “{ $name }” हटवले
develop-error-import-presets-save = आयात प्रीसेट जतन करता आले नाहीत: { $technical-details }
develop-error-presets-save = प्रीसेट जतन करता आले नाहीत: { $technical-details }
# A standalone count label beside a preset name in the manage list, formatted
# immediately for that widget, never embedded in a status sentence.
develop-setting-count = { $count ->
    [one] { $count } सेटिंग
   *[other] { $count } सेटिंग्ज
}

# The shared manage list of preset_dialog.rs.
develop-manage-empty = काहीही जतन केले नाही
develop-rename-disabled-hint = अद्याप वापरले नसलेले नाव प्रविष्ट करा

# Layer templates: the toolbar menu, the dialogs, the reports, and the
# mask-doubt signs. Template names and paths are raw values; raw name lists are
# joined only as raw list values when the status is rendered.
develop-add-layer-template-menu = लेयर टेम्पलेट जोडा
develop-templates-menu = टेम्पलेट
develop-templates-menu-hint = अनेक फोटोंमध्ये समान लेयर्स वापरा
develop-no-templates = अद्याप टेम्पलेट नाहीत
develop-save-as-template = टेम्पलेट म्हणून जतन करा…
develop-save-as-template-hint = इतर फोटोंमध्ये वापरण्यासाठी मास्कसह लेयर्स जतन करा
develop-save-as-template-disabled-hint = या फोटोंना लेयर्स नाहीत
develop-manage-templates = टेम्पलेट व्यवस्थापित करा…
# { $count } is the numeric number of layers the template adds.
develop-template-add-hint = जोडा { $count ->
    [one] { $count } लेयर
   *[other] { $count } लेयर्स
}
# A standalone count label beside a template name in the manage list, formatted
# immediately for that widget, never embedded in a status sentence.
develop-layer-count = { $count ->
    [one] { $count } लेयर
   *[other] { $count } लेयर्स
}
# { $doubt } is a stable select key of the mask doubt; the click instruction is
# part of the complete hint message, after the line break.
develop-mask-doubt-hint = { $doubt ->
    [painted] हा मास्क दुसऱ्या फोटोंसाठी पेंट केला होता. तो बसतो का ते तपासा
    [found-subject] हे या फोटोंमध्ये पुन्हा शोधले होते. हे योग्य क्षेत्र आहे का ते तपासा
   *[missing-subject] या फोटोंमध्ये योग्य काही सापडले नाही, त्यामुळे लेयर लपवलेला आहे. त्याचे क्षेत्र निवडा, नंतर लेयर दाखवा
}.{ "\u000A" }हे चिन्ह काढण्यासाठी क्लिक करा.
# { $added } and { $missing } are numeric; { $missing-kind } and { $check-kind }
# are stable select keys ("zero"/"nonzero") for the complete clauses.
develop-status-layers-added = जोडले { $added ->
    [one] { $added } लेयर
   *[other] { $added } लेयर्स
}{ $missing-kind ->
    [zero] { "" }
   *[nonzero] { ". " }जुळणारे क्षेत्र नसलेले { $missing ->
        [one] { $missing } लेयर लपवलेला आहे
       *[other] { $missing } लेयर्स लपवलेले आहेत
    }
}{ $check-kind ->
    [zero] { "" }
   *[nonzero] { ". " }⚠ सह चिन्हांकित मास्क तपासा
}
develop-layer-templates-title = लेयर टेम्पलेट
# { $name } is the raw template name.
develop-status-template-saved = टेम्पलेट “{ $name }” जतन केले
# { $name } is the raw new template name.
develop-status-template-renamed = टेम्पलेटचे नाव “{ $name }” ठेवले
# { $name } is the raw deleted template name.
develop-status-template-deleted = टेम्पलेट “{ $name }” हटवले
develop-status-no-layers-to-save = जतन करण्यासाठी लेयर्स नाहीत
develop-error-template-save = टेम्पलेट जतन करता आले नाही: { $technical-details }
develop-error-templates-save = टेम्पलेट जतन करता आले नाहीत: { $technical-details }
develop-error-templates-import = लेयर टेम्पलेट आयात करता आले नाहीत: { $technical-details }
# { $count } is the numeric number of imported templates; { $path } is the raw
# path; { $renamed-kind } and { $mask-check-kind } are stable select keys;
# { $names } are the raw final template names, joined only at render.
develop-status-templates-imported = { $path } मधून आयात केले { $count ->
    [one] { $count } टेम्पलेट
   *[other] { $count } टेम्पलेट
}{ $renamed-kind ->
    [zero] { "" }
   *[nonzero] { ". " }संघर्षांची नावे बदलली; अंतिम नावे: { $names }
}{ $mask-check-kind ->
    [zero] { "" }
   *[nonzero] { ". " }ते लागू केल्यानंतर ⚠ चिन्हांकित मास्क तपासा
}
develop-status-template-gone = टेम्पलेट आता जतन केले नाही
# { $count } is the numeric number of exported templates; { $path } is raw.
develop-status-templates-exported = { $path } वर निर्यात केले { $count ->
    [one] { $count } टेम्पलेट
   *[other] { $count } टेम्पलेट
}
develop-error-templates-export = लेयर टेम्पलेट निर्यात करता आले नाहीत: { $technical-details }
# { $name } is the raw template name.
develop-status-adding-template = “{ $name }” जोडत आहे…
# { $name } is the raw template name; { $count } is the numeric photo count.
develop-status-adding-template-to = { $count ->
    [one] { $count } फोटोंमध्ये
   *[other] { $count } फोटोंमध्ये
} “{ $name }” जोडत आहे…
develop-error-add-layers = लेयर्स जोडता आले नाहीत: { $technical-details }
# { $changed }, { $check }, and { $failed } are numeric; { $check-kind } and
# { $failed-kind } are stable select keys ("zero"/"nonzero").
develop-status-templates-added = { $changed ->
    [one] { $changed } फोटोंमध्ये
   *[other] { $changed } फोटोंमध्ये
} लेयर्स जोडले{ $check-kind ->
    [zero] { "" }
   *[nonzero] { ". " }डेव्हलप मध्ये ⚠ सह चिन्हांकित { $check ->
        [one] { $check } फोटोंचे
       *[other] { $check } फोटोंचे
    } मास्क तपासा
}{ $failed-kind ->
    [zero] { "" }
   *[nonzero] { ". " }{ $failed ->
        [one] { $failed } फोटो
       *[other] { $failed } फोटो
    } अयशस्वी
}
# The app-supplied filter name of the native template file dialogs. The default
# filename payloads stay unchanged raw values.
develop-template-file-filter = लेयर टेम्पलेट
develop-save-template-title = लेयर्स टेम्पलेट म्हणून जतन करा
develop-template-name-hint = नाव, जसे Portrait
# { $count } is the raw numeric number of selected layers.
develop-template-only-selected = फक्त निवडलेले ({ $count })
# { $count } is the raw numeric number of all layers.
develop-template-whole-stack = संपूर्ण स्टॅक ({ $count })
develop-template-masks-note = मास्क देखील जतन केले जातात. विषय, लोक आणि आकाश प्रत्येक फोटोंमध्ये पुन्हा शोधले जातात.
develop-template-replace-warning = हे समान नावाचे टेम्पलेट बदलते

# The lens panel. Lens names, camera names, and diagnostics are raw values and
# stay verbatim. Unit suffixes (" mm", "f/…") and the numeric slider formats
# stay raw, like the other Develop units. The *-kind arguments are stable
# select keys, so each text is one complete message whose branches a
# translation can reword.
develop-lens-correct = लेन्स दुरुस्त करा
develop-lens-correct-hint = तुलना करण्यासाठी बंद करा. सेटिंग्ज ठेवल्या जातात.
develop-lens-profile-title = प्रोफाइल
develop-lens-manual-title = मॅन्युअल
develop-lens-reset = रीसेट करा
develop-lens-fringes-title = उजळ कडांवर फ्रिन्जेस
develop-lens-zoom-hint = त्याचे मूल्यांकन करण्यासाठी 100% वर झूम करा.
develop-lens-applies-hint = सर्व लेयर्सच्या आधी, संपूर्ण फोटोंवर लागू.
# Slider labels shared by the manual group and the profile amounts.
develop-lens-distortion = विकृती
develop-lens-corners = कोपरे
develop-lens-red-cyan = लाल / सायन
develop-lens-blue-yellow = निळा / पिवळा
develop-lens-purple = जांभळा
develop-lens-green = हिरवा
develop-lens-use-profile = लेन्स प्रोफाइल वापरा
develop-lens-use-profile-hint = Lensfun कडून, आयात केलेल्या XML प्रोफाइलमधून, किंवा फोटों स्वतः
develop-lens-choose = लेन्स निवडा…
# The hover text of the Import… button (develop-action-import).
develop-lens-import-hint = Lensfun XML किंवा XML.GZ लेन्स प्रोफाइल आयात करा
develop-lens-source-database = डेटाबेस
develop-lens-source-database-hint = Lensfun कडून, किंवा तुम्ही आयात केलेल्या प्रोफाइलमधून
develop-lens-source-embedded = फोटोंमधून
# Also the weak text below an embedded profile; same words, one message.
develop-lens-source-embedded-hint = कॅमेऱ्याद्वारे फोटोंमध्ये साठवलेले
# { $name } is the raw detected lens name.
develop-lens-found = आढळले: { $name }
develop-lens-photo-contains-profile = फोटोंमध्ये प्रोफाइल आहे.
# { $stored-kind } is "known" with the raw stored lens name in { $lens }, or
# "unknown" without one.
develop-lens-not-found = { $stored-kind ->
    [known] नक्की आढळले नाही: { $lens }
   *[unknown] फोटोंमध्ये लेन्सचे नाव नाही.
}
develop-lens-finished-photo-hint = अनेक कॅमेरे तयार फोटो आधीच दुरुस्त करतात. आधी सरळ रेषा तपासा.
develop-lens-search-hint = शोधा, उदाहरणार्थ: 24-70 2.8
# { $source } is a stable select key ("imported"/"lensfun"); { $name } is the
# raw lens name, shown verbatim by both branches.
develop-lens-choice-name = { $source ->
    [imported] { $name } (आयात केलेले)
   *[lensfun] { $name }
}
# { $found-kind } is a stable select key ("none"/"some"/"capped"); { $count }
# and { $shown } are numeric.
develop-lens-search-count = { $found-kind ->
    [none] लेन्स आढळले नाही
    [some] { $count } आढळले
   *[capped] { $count } पैकी { $shown } दाखवले
}
develop-lens-focal-length-hint = फोकल लांबी
develop-lens-aperture-hint = अपर्चर. गडद कोपरे दुरुस्त करण्यासाठी आवश्यक
# { $profile-kind } is a stable select key ("embedded"/"database").
develop-lens-amount-missing-hint = { $profile-kind ->
    [embedded] फोटोंमध्ये हे नाही, किंवा ज्ञात स्वरूपात नाही
   *[database] या लेन्ससाठी मोजले नाही
}
develop-lens-remove-fringes = रंग फ्रिन्जेस काढा
develop-error-lens-correction = ही लेन्स दुरुस्ती वापरता येत नाही: { $technical-details }
develop-status-lens-profile-unusable = हे लेन्स प्रोफाइल या फोटोंसाठी वापरता येत नाही
develop-error-lens-profiles-import = लेन्स प्रोफाइल आयात करता आले नाहीत: { $technical-details }
# The app-supplied filter name of the native lens-profile file dialog.
develop-lens-file-filter = Lensfun XML प्रोफाइल
develop-status-lens-profile-already-imported = ही लेन्स प्रोफाइल फाइल आधीच आयात केली आहे
# The structured import report. { $added } and { $more } are numeric;
# { $renamed-shape } is a stable select key ("none"/"one"/"two"/"three"/
# "more") that selects how many raw old/new name pairs the message shows, so
# no renamed list is flattened into an English string. The string literals
# keep the exact spaces and punctuation of the previous status.
develop-status-lens-profiles-imported = आयात केले { $added ->
    [one] { $added } लेन्स प्रोफाइल नोंद
   *[other] { $added } लेन्स प्रोफाइल नोंदी
}{ $renamed-shape ->
    [none] { "" }
    [one] { "; नाव बदलले " }“{ $old-1 }” → “{ $new-1 }”
    [two] { "; नाव बदलले " }“{ $old-1 }” → “{ $new-1 }”, “{ $old-2 }” → “{ $new-2 }”
    [three] { "; नाव बदलले " }“{ $old-1 }” → “{ $new-1 }”, “{ $old-2 }” → “{ $new-2 }”, “{ $old-3 }” → “{ $new-3 }”
   *[more] { "; नाव बदलले " }“{ $old-1 }” → “{ $new-1 }”, “{ $old-2 }” → “{ $new-2 }”, “{ $old-3 }” → “{ $new-3 }”, आणि { $more } अधिक
}

# The look panel. Look and profile names, camera names, and diagnostics are
# raw values and stay verbatim. Camera-profile presentation reuses the shared
# develop-profile-* messages through develop::profile_text.
develop-look-profile-label = कॅमेरा प्रोफाइल
develop-look-profile-label-hint = कॅमेऱ्याने मोजलेला प्रकाश रंग कसे बनतो
# The raw file diagnostic is identified as technical details.
develop-look-profile-not-used = ⚠ प्रोफाइल वापरले नाही: { $technical-details }
# { $camera } is the raw camera name.
develop-look-default-for-camera = { $camera } कडून नवीन फोटोंसाठी वापरा
# { $group } is a stable select key ("color"/"film"/"cinema"/"black-white"/
# "imported") of the look group, never the translated label.
develop-look-group = { $group ->
    [color] रंग
    [film] फिल्म
    [cinema] सिनेमा
    [black-white] B&W
   *[imported] आयात केलेले
}
develop-look-empty-hint = येथे वापरण्यासाठी रंग टेबल्स (.cube) आयात करा.
# The hover text of the Import… button (develop-action-import).
develop-look-import-button-hint = रंग टेबल्स (.cube) आणि कॅमेरा प्रोफाइल (.dcp)
# { $name } is the raw look name; the raw file diagnostic is identified as
# technical details.
develop-look-not-used = ⚠ “{ $name }” वापरले नाही: { $technical-details }
develop-look-amount = प्रमाण
# The display name of the tile that stands for the photo without a look. The
# functional name of that synthetic look stays unchanged.
develop-look-none = काहीही नाही
# { $look-kind } is "none" or "some" with the raw look name in { $name }.
develop-look-section-title = { $look-kind ->
    [none] लुक्स
   *[some] लुक्स: { $name }
}
develop-look-remove-from-list = यादीतून काढा
# { $name } is the raw shown name of the imported file. This text came from a
# Rust line-continuation literal; the whitespace is byte-identical.
develop-look-remove-hint = यादीतून “{ $name }” काढा. ते वापरणारे फोटो जसे आहेत तसेच राहतात, आणि तुम्ही ते पुन्हा आयात करू शकता
develop-error-look-previews = लुक्स दाखवता आले नाहीत: { $technical-details }
develop-error-look-list-store = लुक्सची यादी साठवता आली नाही: { $technical-details }
develop-error-look-import = लुक आयात करता आला नाही: { $technical-details }
# The structured import status. { $kind } is a stable select key
# ("look"/"profile-camera"/"profile"); { $name } and { $camera } are raw
# values shown verbatim by the branches that use them.
develop-status-look-imported = { $kind ->
    [look] लुक “{ $name }” आयात केला
    [profile-camera] { $camera } साठी प्रोफाइल “{ $name }” आयात केले
   *[profile] प्रोफाइल “{ $name }” आयात केले
}
# The app-supplied filter name of the native look file dialog.
develop-look-file-filter = लुक्स आणि कॅमेरा प्रोफाइल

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
develop-layers-add-menu = + लेयर
develop-layers-add-question = त्याने कोणते क्षेत्र बदलावे?
develop-layers-whole-photo = संपूर्ण फोटो
develop-layers-add-menu-hint = संपूर्ण फोटोंसाठी किंवा त्याच्या भागासाठी सर्व समायोजनासह लेयर जोडा
develop-layers-action-group = गट
develop-layers-action-duplicate = डुप्लिकेट
develop-layers-action-ungroup = गट सोडा
develop-layers-save-as-template = टेम्पलेट म्हणून जतन करा…
# The toolbar button hints, combined with their shortcut by shortcut-hint.
develop-layers-group-hint = निवडलेले लेयर्स गटबद्ध करा
develop-layers-duplicate-hint = निवडलेले लेयर्स डुप्लिकेट करा
develop-layers-delete-hint = निवडलेले लेयर्स हटवा
develop-layers-select-first-hint = आधी लेयर निवडा
develop-layers-nodes-toggle = नोड्स
develop-layers-nodes-toggle-hint = लेयर्स आणि मास्क कनेक्टेड नोड्स म्हणून दाखवा, मास्क लेयर्समध्ये हलवण्यासाठी
# Also the hover text of the background node in the node view.
develop-layers-background-hint = संपूर्ण फोटो समायोजित करा
# Also the plain hover text of the eye button in the node view.
develop-layers-show-hide = दाखवा किंवा लपवा
# { $collapsed-kind } is a stable select key ("collapsed"/"expanded").
develop-layers-group-visibility-hint = { $collapsed-kind ->
    [collapsed] या गटातील लेयर्स दाखवा
   *[expanded] या गटातील लेयर्स लपवा
}
develop-layers-color-tag-hint = रंग बदला
develop-layers-move-down-hint = खाली हलवा
develop-layers-move-up-hint = वर हलवा
# { $modifiers } is the raw formatted command modifier of the platform. The
# newline is byte-identical to the previous literal.
develop-layers-name-hint = नाव बदलण्यासाठी डबल-क्लिक करा, अधिकसाठी उजवे-क्लिक.{ "\u000A" }{ $modifiers }+क्लिक आणि Shift+क्लिक अनेक लेयर्स निवडतात.
develop-layers-opacity = अपारदर्शकता
develop-layers-blend-mode = ब्लेंड मोड
# { $count } is the numeric number of layers in the group.
develop-layers-group-count = { $count ->
    [one] { $count } लेयरसह
   *[other] { $count } लेयर्ससह
} गट
develop-layers-add-for = यासाठी लेयर जोडा

# The mask section, the mask shape settings, and the brush settings.
develop-layers-add-area-menu = + क्षेत्र
develop-layers-add-area-hint = या लेयरच्या मास्कमध्ये क्षेत्र जोडा
develop-layers-show-mask = मास्क दाखवा
develop-layers-show-mask-hint = मास्क केलेले क्षेत्र लाल रंगवा. कोणतेही बदल नसलेले लेयर्स नेहमीच ते दाखवतात
develop-layers-whole-photo-mask-note = लेयर संपूर्ण फोटो बदलतो.
develop-layers-edit-mask-hint = हा मास्क संपादित करा
develop-layers-remove-hint = काढा
develop-layers-feather = फेदर
develop-layers-edge-smoothness = कडा स्मूथनेस
develop-layers-edge-smoothness-hint = ब्राइटनेस आणि रंग रेंजमधील नॉइज आणि बारीक टेक्सचर दुर्लक्षित करा
develop-layers-density = घनता
develop-layers-invert = उलट करा
develop-layers-linear-gradient-note = फोटोंवरील हँडल्स ड्रॅग करा. पूर्ण प्रभाव हिरव्यापासून सुरू होतो.
develop-layers-radial-gradient-note = फोटोंवरील हँडल्स ड्रॅग करा: हिरवा हलवतो, लाल आकार बदलतो, निळा फिरवतो.
develop-layers-brush-paint = पेंट करा
develop-layers-brush-paint-hint = मास्कमध्ये जोडा
develop-layers-brush-erase = इरेझ करा
develop-layers-brush-erase-hint = मास्कमधून काढा (किंवा पेंट करताना Alt धरून ठेवा)
develop-layers-brush-clear = साफ करा
develop-layers-darkest = सर्वात गडद
develop-layers-brightest = सर्वात उजळ
# Also the smoothness slider of the color range in the area tools.
develop-layers-smoothness = स्मूथनेस
# Also the pick label of the color range in the area tools.
develop-layers-pick-from-photo = फोटोंमधून निवडा
develop-layers-pick-luminance-hint = तेथील ब्राइटनेस निवडण्यासाठी फोटोंवर क्लिक करा
# This text came from a Rust line-continuation literal; the whitespace is
# byte-identical to the previous text.
develop-layers-subject-note = रंगाने निवडले. काही गहाळ असल्यास, Subject टूलसह दुसरा बॉक्स काढा, किंवा ब्रशने पेंट करा.
# Also the weak note of the people mask in the people tool.
develop-layers-sky-note = काही गहाळ किंवा जास्त असल्यास, ब्रश जोडा.
develop-layers-brush-size = आकार
develop-layers-brush-hardness = कडकपणा
develop-layers-brush-strength = ताकद
develop-layers-pen-pressure = पेन प्रेशर
develop-layers-brush-note = पेंट करण्यासाठी फोटोंवर ड्रॅग करा. [ आणि ] आकार बदलतात.

# The area tools: the color range and the canvas note of the active tool.
develop-areas-remove-color-hint = काढण्यासाठी क्लिक करा
develop-areas-pick-color-hint = फोटोंमधील रंगावर क्लिक करा. Shift+क्लिक दुसरा रंग जोडतो
develop-areas-tolerance = टॉलरन्स
# { $note } is a stable select key of the canvas note.
develop-canvas-note = { $note ->
    [camera-jpeg] कॅमेऱ्याचे JPEG
    [before] आधी
    [guides] उभ्या किंवा आडव्या असाव्यात अशा कडां Along रेषा काढा
    [repair] स्पॉट किंवा लाल डोळ्यावर क्लिक करा, किंवा त्यावर पेंट करा
    [brush-dodge] ते हलके करण्यासाठी पेंट करा. Alt ते परत घेते
    [brush-burn] ते गडद करण्यासाठी पेंट करा. Alt ते परत घेते
    [brush] पेंट करा. Alt इरेझ करते
    [linear] पूर्ण प्रभावापासून ते जेथे संपतो तेथपर्यंत ड्रॅग करा
    [radial] केंद्रापासून कडेपर्यंत ड्रॅग करा
    [luminance] निवडण्यासाठी ब्राइटनेसवर क्लिक करा
    [range-color] निवडण्यासाठी रंगावर क्लिक करा. Shift+क्लिक दुसरा रंग जोडतो
    [hue] रंगावर क्लिक करा, किंवा रंग व्हीलमध्ये निवडा
    [subject] संपूर्ण विषयाभोवती बॉक्स ड्रॅग करा
    [mixer-color] बदलण्यासाठी रंगावर क्लिक करा
    [grey] राखाडी असावी अशा गोष्टीवर क्लिक करा
   *[color-chart] कोपरे 24 रंग पॅचेसच्या कोपऱ्यांवर हलवा
}

# The people tool and the retouch menu. The part and retouch names that are
# stored as layer names stay raw through parts_name and Retouch::name; these
# selects are the display mapping with stable keys.
# { $part } is a stable select key of a person part.
develop-person-part-name = { $part ->
    [person] संपूर्ण व्यक्ती
    [head] डोके
    [hair] केस
    [clothes] कपडे
    [face-skin] चेहऱ्याची त्वचा
    [body-skin] शरीराची त्वचा
    [eyes] डोळे
    [irises] आयरिस
    [eyebrows] भुवया
    [lips] ओठ
   *[teeth] दात
}
# { $part } is a stable select key of a person part.
develop-person-part-hint = { $part ->
    [person] कपडे आणि ते जे धरतात त्यासह
    [head] मानेशिवाय केस, चेहरा, टोप्या आणि चष्मे
    [hair] दाढीसह देखील, जर त्या लांब असतील
    [clothes] ते जे काही घालतात
    [face-skin] डोळे, भुवया आणि तोंडाशिवाय, उदाहरणार्थ ते स्मूथ करण्यासाठी
    [body-skin] मान, हात, पंजा आणि पाय
    [eyes] दोन्ही डोळ्यांच्या पापण्यांमधील सर्व काही
    [irises] बाहुलीसह दोन्ही डोळ्यांचा रंगीत भाग
    [eyebrows] दोन्ही भुवया
    [lips] तोंडाच्या आतील भागाशिवाय
   *[teeth] उघड्या तोंडाचा आतील भाग
}
# Also the "People" menu button of the layers panel.
develop-people-name = लोक
develop-people-retouch-label = रिटच
develop-people-remove-blemishes = डाग काढा
develop-people-remove-blemishes-hint = चेहऱ्यावरील मुरुम आणि लहान स्पॉट्स दुरुस्त करा. नंतर तुम्ही प्रत्येक दुरुस्ती बदलू शकता
develop-people-remove-red-eyes = लाल डोळे काढा
develop-people-remove-red-eyes-hint = फ्लॅशमुळे लाल झालेल्या बाहुल्या गडद करा
# { $retouch } is a stable select key. The English branches are
# byte-identical to Retouch::name, which stays the stored layer name.
develop-retouch-name = { $retouch ->
    [smooth-skin] स्मूथ त्वचा
    [brighten-eyes] डोळे उजळ करा
   *[whiten-teeth] दात पांढरे करा
}
# { $retouch } is a stable select key, shared with develop-retouch-name. The
# smooth-skin text came from a Rust line-continuation literal; the whitespace
# is byte-identical.
develop-retouch-hint = { $retouch ->
    [smooth-skin] त्वचा अधिक समान करणारा आणि तिची छिद्रे ठेवणारा लेयर जोडा. तो Detail टॅबमध्ये बदला
    [brighten-eyes] सर्व डोळे अधिक उजळ आणि स्पष्ट करणारा लेयर जोडा
   *[whiten-teeth] दात अधिक उजळ आणि कमी पिवळे करणारा लेयर जोडा
}
develop-people-choose = लोक निवडा…
develop-people-choose-hint = फक्त काही निवडण्यासाठी या फोटोंमधील लोक पुन्हा शोधा
develop-people-everyone = सर्व
develop-people-everyone-hint = सर्व लोकांचे हे भाग निवडा
develop-people-person-hint = फक्त ही व्यक्ती निवडा. त्यांना जोडण्यासाठी इतरांवर क्लिक करा
# { $number } is the numeric 1-based index of the portrait.
develop-people-person-number = व्यक्ती { $number }

# The node view. The window title is display-only; the window keeps the
# stable identity salt "Nodes" in node_view.rs.
develop-nodes-title = नोड्स
develop-nodes-photo = फोटो
develop-nodes-look = लुक
develop-nodes-result = परिणाम
develop-nodes-mask = मास्क
develop-nodes-drag-layer-hint = क्रम बदलण्यासाठी तो दुसऱ्या लेयरवर ड्रॅग करा
develop-nodes-drag-mask-hint = तेथे वापरण्यासाठी तो दुसऱ्या लेयरवर ड्रॅग करा. जर त्याला मास्क असेल, तर ते बदलले जातात
# The node summary wrappers take each part as a complete message or raw value
# in a named argument, so translations reorder the parts instead of
# assembling fragments; a single part needs no wrapper.
develop-nodes-summary-two = { $first } · { $second }
develop-nodes-summary-three = { $first } · { $second } · { $third }
# { $count } is the numeric number of layers in the group.
develop-nodes-layer-count = { $count ->
    [one] { $count } लेयर
   *[other] { $count } लेयर्स
}
develop-nodes-mask-empty = रिकामा
# { $shape } is the display name of the first mask component, formatted as a
# complete message; { $count } is the numeric number of the other ones.
develop-nodes-mask-summary = { $shape } + { $count }

# Shared selects of the layers and mask UI. The English branches are
# byte-identical to the previous Debug and literal texts.
# { $mode } is a stable select key of a blend mode.
develop-blend-mode-name = { $mode ->
    [normal] नॉर्मल
    [multiply] मल्टिप्लाय
    [screen] स्क्रीन
    [overlay] ओव्हरले
    [soft-light] SoftLight
    [hard-light] HardLight
    [color] रंग
    [luminosity] ल्युमिनोसिटी
    [hue] ह्यू
    [saturation] सॅच्युरेशन
    [difference] डिफरन्स
    [lighter-color] LighterColor
   *[darker-color] DarkerColor
}
# { $combine } is a stable select key of a mask combine mode.
develop-mask-combine-name = { $combine ->
    [add] जोडा
    [subtract] वजा करा
   *[intersect] इंटरसेक्ट
}
# { $shape } is a stable select key of a mask shape or area tool; { $parts }
# is the display name of the people parts, formatted as a complete message
# and used only by the people branch. The English branches are byte-identical
# to shape_name, which stays the stored functional name.
develop-mask-shape-name = { $shape ->
    [linear-gradient] लिनिअर ग्रेडियंट
    [radial-gradient] रेडियल ग्रेडियंट
    [brightness-range] ब्राइटनेस रेंज
    [color-range] रंग रेंज
    [color-wheel] रंग व्हील
    [brush] ब्रश
    [subject] विषय
    [people] { $parts }
    [sky] आकाश
    [ai-subject] AI विषय
   *[ai-sky] AI आकाश
}

# Statuses of the layers, areas, people, and nodes. Counts are numeric
# arguments with plurals or stable select keys; names are raw values.
# { $count } is the numeric number of deleted layers.
develop-status-layers-deleted = हटवले { $count ->
    [one] { $count } लेयर
   *[other] { $count } लेयर्स
}
# { $count } is the numeric number of duplicated layers.
develop-status-layers-duplicated = डुप्लिकेट केले { $count ->
    [one] { $count } लेयर
   *[other] { $count } लेयर्स
}
# { $count } is the numeric number of grouped layers.
develop-status-layers-grouped = गटबद्ध केले { $count ->
    [one] { $count } लेयर
   *[other] { $count } लेयर्स
}
develop-status-group-dissolved = गट विसर्जित केला
# { $name } is the raw name of the added layer.
develop-status-layer-added = लेयर जोडला: { $name }
develop-status-looking-for-subject = विषय शोधत आहे…
develop-status-subject-selected = विषय निवडला. अधिक बॉक्स किंवा ब्रशने तो सुधारा
develop-status-looking-for-sky = आकाश शोधत आहे…
develop-status-sky-selected = आकाश निवडले. ब्रशने ते सुधारा
# Also the label while the people mask searches in the people tool.
develop-status-looking-for-people = लोक शोधत आहे…
# { $found-kind } is a stable select key ("none"/"one"/"many"); { $count } is
# the numeric number of faces and is used only by the many branch.
develop-status-faces-found = { $found-kind ->
    [none] कोणतेही चेहरे आढळले नाहीत
    [one] एक चेहरा आढळला
   *[many] { $count } चेहरे आढळले
}
develop-status-no-face-found = कोणताही चेहरा सापडला नाही. योग्य गोष्टी निवडल्या आहेत का ते तपासा
# { $name } is the raw stored name of the selected parts.
develop-status-parts-selected = निवडले: { $name }. उजवीकडे अधिक भाग निवडा
# { $moved-kind } is a stable select key ("exchanged"/"moved").
develop-status-mask-moved = { $moved-kind ->
    [exchanged] दोन्ही लेयर्सचे मास्क बदलले
   *[moved] मास्क दुसऱ्या लेयरवर हलवला
}

# Errors of the layers, areas, people, and nodes. Structured service and task
# errors map at the app boundary; unmapped diagnostics stay raw technical
# details after the colon, byte-identical to the old contexts.
develop-error-layers-delete = लेयर्स हटवता आले नाहीत: { $technical-details }
develop-error-layers-duplicate = लेयर्स डुप्लिकेट करता आले नाहीत: { $technical-details }
develop-error-layers-toggle = लेयर्स टॉगल करता आले नाहीत: { $technical-details }
develop-error-layers-group = लेयर्स गटबद्ध करता आले नाहीत: { $technical-details }
develop-error-layers-ungroup = गट सोडता आला नाही: { $technical-details }
# Shared by the layers panel and the node view.
develop-error-layer-toggle = लेयर टॉगल करता आला नाही: { $technical-details }
# Shared by the layers panel and the node view.
develop-error-layer-move = लेयर हलवता आला नाही: { $technical-details }
develop-error-layer-color-tag = रंग टॅग सेट करता आला नाही: { $technical-details }
develop-error-layer-thumbnail = लेयर थंबनेल रेंडर करता आला नाही: { $technical-details }
develop-error-layer-rename = लेयरचे नाव बदलता आले नाही: { $technical-details }
develop-error-layer-opacity = अपारदर्शकता सेट करता आली नाही: { $technical-details }
develop-error-layer-blend-mode = ब्लेंड मोड सेट करता आला नाही: { $technical-details }
develop-error-layer-adjustments = समायोजन बदलता आले नाही: { $technical-details }
develop-error-mask-combine = कंबाइन मोड सेट करता आला नाही: { $technical-details }
develop-error-mask-remove = मास्क काढता आला नाही: { $technical-details }
develop-error-mask-feather = फेदर सेट करता आला नाही: { $technical-details }
develop-error-mask-edge-smoothness = कडा स्मूथनेस सेट करता आला नाही: { $technical-details }
develop-error-mask-density = घनता सेट करता आली नाही: { $technical-details }
develop-error-mask-invert = मास्क उलट करता आला नाही: { $technical-details }
# Shared by the layers panel, the area tools, and the people tool.
develop-error-mask-change = मास्क बदलता आला नाही: { $technical-details }
develop-error-mask-clear-strokes = स्ट्रोक्स साफ करता आले नाहीत: { $technical-details }
develop-error-mask-add = मास्क जोडता आला नाही: { $technical-details }
develop-error-layer-add = लेयर जोडता आला नाही: { $technical-details }
develop-error-range-color-pick = रेंज रंग निवडता आला नाही: { $technical-details }
# Shared by the area tools and the people tool.
develop-error-nothing-selected = काही निवडले नाही: { $technical-details }
develop-error-nothing-changed = काही बदलले नाही: { $technical-details }
develop-error-mask-move = मास्क हलवता आला नाही: { $technical-details }

# The crop tool. Fixed ratio names are raw numeric readouts in Rust
# ("{long} : {short}"), so only the worded ones are catalog messages.
develop-crop-ratio-label = रेशो
develop-crop-ratio-free = मुक्त
develop-crop-ratio-original = मूळ
develop-crop-swap = स्वॅप करा
develop-crop-swap-hint = रुंदी आणि उंची स्वॅप करा
develop-crop-straighten = सरळ करा
develop-crop-perspective-vertical = उभा
develop-crop-perspective-horizontal = आडवा
# The turn buttons keep their icons in the catalog message, so Rust does not
# assemble the icon and the word from fragments.
develop-crop-turn-left = ⟲ डावीकडे
develop-crop-turn-left-hint = 90° घड्याळाच्या उलट दिशेने फिरवा
develop-crop-turn-right = ⟳ उजवीकडे
develop-crop-turn-right-hint = 90° घड्याळाच्या दिशेने फिरवा
develop-crop-flip = फ्लिप करा
develop-crop-flip-hint = डावे आणि उजवे स्वॅप करा
develop-crop-reset = रीसेट करा
develop-crop-reset-hint = घेतल्याप्रमाणे संपूर्ण फोटो दाखवा
# Shared by the crop and the repair tool.
develop-done = पूर्ण
develop-crop-done-hint = क्रॉप टूल बंद करा (Enter)
develop-crop-straighten-by-lines = रेषांद्वारे सरळ करा
# { $upright } is a stable select key ("level"/"vertical"/"full"). The hints
# are complete messages: the previous ", by lines that are found in it" suffix
# is part of each branch, not assembled in Rust.
develop-crop-upright-name = { $upright ->
    [level] लेव्हल
    [vertical] उभा
   *[full] पूर्ण
}
develop-crop-upright-hint = { $upright ->
    [level] फक्त फोटो फिरवा, त्यात आढळलेल्या रेषांद्वारे
    [vertical] भिंती आणि इतर उभ्या रेषा समांतर करा, त्यात आढळलेल्या रेषांद्वारे
   *[full] उभ्या आणि आडव्या रेषा समांतर करा, त्यात आढळलेल्या रेषांद्वारे
}
develop-crop-draw-lines = रेषा काढा
# The previous Rust line-continuation literal is byte-identical here.
develop-crop-draw-lines-hint = उभ्या किंवा आडव्या असाव्यात अशा कडां Along काढा. एक रेषा फोटो फिरवते. समान प्रकारच्या दोन पर्स्पेक्टिव्ह देखील दुरुस्त करतात
develop-crop-remove-lines = रेषा काढा
develop-crop-remove-lines-hint = फोटो जसा आहे तसाच राहतो
develop-status-crop-line-too-strong = या रेषेला खूप मजबूत दुरुस्तीची आवश्यकता असेल
develop-status-looking-for-lines = रेषा शोधत आहे…
develop-status-photo-straightened = फोटो सरळ केला

# The repair tool.
develop-error-repairs-place = दुरुस्त्या ठेवता आल्या नाहीत: { $technical-details }
develop-error-repair-move = दुरुस्ती हलवता आली नाही: { $technical-details }
develop-error-repair-source-move = स्रोत हलवता आला नाही: { $technical-details }
develop-error-nothing-repaired = काही दुरुस्त केले नाही: { $technical-details }
develop-error-repair-delete = दुरुस्ती हटवता आली नाही: { $technical-details }
develop-status-repair-deleted = दुरुस्ती हटवली
develop-error-repair-change = दुरुस्ती बदलता आली नाही: { $technical-details }
# { $number } is the raw 1-based index of the selected repair, { $count } the
# raw total number of repairs.
develop-repair-selected = { $count } पैकी दुरुस्ती { $number }
develop-repair-new = नवीन दुरुस्त्या
# { $kind } is a stable select key ("heal"/"clone"/"red-eye").
develop-repair-kind-name = { $kind ->
    [heal] हील
    [clone] क्लोन
   *[red-eye] लाल डोळा
}
develop-repair-kind-hint = { $kind ->
    [heal] स्पॉटच्या आसपासच्या रंग आणि ब्राइटनेससह दुसऱ्या भागाची रचना वापरा
    [clone] दुसरा भाग जसा आहे तसा प्रत करा
   *[red-eye] लाल बाहुली गडद करा. वर्तुळातील बाकी सर्व राहते
}
develop-repair-size = आकार
develop-repair-softness = सॉफ्टनेस
develop-repair-other-source = दुसरा स्रोत
develop-repair-other-source-hint = फोटोंचा दुसरा भाग वापरा. तुम्ही पांढरे वर्तुळ देखील ड्रॅग करू शकता
# Combined with its shortcut by shortcut-hint, like the toolbar hints.
develop-repair-delete-hint = ही दुरुस्ती हटवा
develop-repair-delete-all = सर्व हटवा
develop-error-repairs-delete = दुरुस्त्या हटवता आल्या नाहीत: { $technical-details }
# { $count } is the raw number of deleted repairs. The previous English used
# the plural for every count, also for one; that output stays byte-identical.
develop-status-repairs-deleted = { $count } दुरुस्त्या हटवल्या
develop-repair-note = दुरुस्त्या सर्व लेयर्स आणि समायोजनांच्या खाली फोटो बदलतात.

# The repair search.
develop-repair-search-dust = धूळ
develop-repair-search-sensitivity = संवेदनशीलता
develop-repair-search-dust-hint = स्मूथ क्षेत्रांवरील लहान गडद स्पॉट्स दुरुस्त करा, उदाहरणार्थ आकाशात
develop-repair-search-find-dust = धूळ शोधा
develop-repair-search-skin = त्वचा
# The previous Rust line-continuation literal is byte-identical here.
develop-repair-search-blemishes-hint = चेहऱ्यावरील मुरुम आणि लहान स्पॉट्स दुरुस्त करा. गडद तीळ राहतात. दुरुस्ती बदलण्यासाठी किंवा हटवण्यासाठी वर्तुळावर क्लिक करा
develop-repair-search-find-blemishes = डाग शोधा
develop-repair-search-eyes = डोळे
develop-repair-search-red-eyes-hint = फ्लॅशमुळे लाल झालेल्या बाहुल्या गडद करा. हाताने एक दुरुस्त करण्यासाठी, वर लाल डोळा निवडा आणि त्यावर क्लिक करा
develop-repair-search-find-red-eyes = लाल डोळे शोधा
develop-repair-search-all = सर्व दुरुस्त्या
develop-repair-search-copy = प्रत करा
develop-repair-search-copy-hint = समान धुळीच्या इतर फोटोंसाठी. अनेक फोटोंमध्ये पेस्ट करण्यासाठी, लायब्ररीमध्ये ते निवडा आणि एकावर उजवे-क्लिक करा
develop-repair-search-paste = पेस्ट करा
develop-repair-search-paste-hint = या फोटोंमध्ये कॅमेरा सेन्सरच्या समान जागा दुरुस्त करा
develop-status-looking-for-dust = धूळ शोधत आहे…
develop-status-looking-for-blemishes = डाग शोधत आहे…
develop-status-looking-for-red-eyes = लाल डोळे शोधत आहे…
develop-status-pasting-repairs = दुरुस्त्या पेस्ट करत आहे…
develop-status-no-repairs-to-copy = प्रत करण्यासाठी काहीही नाही. लाल डोळे इतर फोटोंमध्ये दुसऱ्या ठिकाणी आहेत
# { $count } is the raw number of copied repairs.
develop-status-repairs-copied = { $count ->
    [one] { $count } दुरुस्ती प्रत केली
   *[other] { $count } दुरुस्त्या प्रत केल्या
}
develop-error-repairs-find = दुरुस्त्या शोधता आल्या नाहीत: { $technical-details }
# The search results are complete messages with raw numeric arguments, so a
# cached status renders again in another catalog. { $outside } is the raw
# number of found repairs without a source; the previous English used no noun
# for it, and that stays byte-identical.
develop-status-no-red-eyes-found = लाल डोळे आढळले नाहीत
develop-status-no-red-eyes-found-with-outside = लाल डोळे आढळले नाहीत. { $outside } या फोटोंमध्ये बसले नाहीत
develop-status-nothing-new-to-repair = दुरुस्त करण्यासाठी नवीन काही नाही
develop-status-nothing-new-to-repair-with-outside = दुरुस्त करण्यासाठी नवीन काही नाही. { $outside } या फोटोंमध्ये बसले नाहीत
develop-status-repairs-added = { $count ->
    [one] { $count } दुरुस्ती जोडली
   *[other] { $count } दुरुस्त्या जोडल्या
}
develop-status-repairs-added-with-outside = { $count ->
    [one] { $count } दुरुस्ती जोडली. { $outside } या फोटोंमध्ये बसल्या नाहीत
   *[other] { $count } दुरुस्त्या जोडल्या. { $outside } या फोटोंमध्ये बसल्या नाहीत
}
# { $count } is the raw number of photos to repair.
develop-status-repairing-photos = { $count ->
    [one] { $count } फोटो दुरुस्त करत आहे…
   *[other] { $count } फोटो दुरुस्त करत आहे…
}
# Shared by pasting into the open photo and into library photos.
develop-error-repairs-paste = दुरुस्त्या पेस्ट करता आल्या नाहीत: { $technical-details }
# The copy report for library photos. { $changed } is the raw number of
# changed photos, { $outside } of repairs without a source, { $failed } of
# failed photos. Each combination is a complete message; the previous English
# assembled them from fragments.
develop-status-repairs-pasted = { $changed ->
    [one] { $changed } फोटो दुरुस्त केला
   *[other] { $changed } फोटो दुरुस्त केले
}
develop-status-repairs-pasted-with-outside = { $changed ->
    [one] { $changed } फोटो दुरुस्त केला
   *[other] { $changed } फोटो दुरुस्त केले
}. { $outside ->
    [one] { $outside } दुरुस्ती
   *[other] { $outside } दुरुस्त्या
} बसल्या नाहीत
develop-status-repairs-pasted-with-failed = { $changed ->
    [one] { $changed } फोटो दुरुस्त केला
   *[other] { $changed } फोटो दुरुस्त केले
}. { $failed ->
    [one] { $failed } फोटो
   *[other] { $failed } फोटो
} अयशस्वी
develop-status-repairs-pasted-with-outside-and-failed = { $changed ->
    [one] { $changed } फोटो दुरुस्त केला
   *[other] { $changed } फोटो दुरुस्त केले
}. { $outside ->
    [one] { $outside } दुरुस्ती
   *[other] { $outside } दुरुस्त्या
} बसल्या नाहीत. { $failed ->
    [one] { $failed } फोटो
   *[other] { $failed } फोटो
} अयशस्वी

# The canvas and its zoom. { $kind } is a stable select key ("fit"/"scale");
# { $percent } is the raw numeric readout, formatted in Rust ("{:.0}") so it
# stays byte-identical; the catalog supplies the wording around it.
develop-canvas-zoom = { $kind ->
    [fit] फिट { $percent }%
   *[scale] { $percent }%
}
develop-canvas-zoom-in-hint = झूम इन (स्क्रोल व्हील)
develop-canvas-fit-hint = विंडोमध्ये फिट करा (फोटोंवर डबल-क्लिक करा)
develop-canvas-zoom-out-hint = झूम आउट (स्क्रोल व्हील)
# The empty canvas reuses develop-no-photo-open for its label.
develop-canvas-choose-in-library = लायब्ररीमध्ये एक निवडा

# The focus mode. { $name } is the raw stored filename of the shown photo.
# The separator and wording come from the catalog, not from Rust fragments.
develop-focus-opening = { $name }  ·  उघडत आहे…
# { $zoom } is the complete zoom message, formatted as a named argument.
develop-focus-zoom = { $name }  ·  { $zoom }
develop-focus-before = आधी
develop-focus-before-hint = संपादनाशिवाय फोटो दाखवा
develop-focus-compare-hint = डावीकडे असंपादित, उजवीकडे संपादित
# Combined with its shortcut by shortcut-hint, like the toolbar hints.
develop-focus-show-panels = पॅनेल पुन्हा दाखवा
# { $hint } is the complete shortcut hint, formatted as a named argument; the
# previous Rust concatenation appended " or Esc" to it.
develop-focus-exit = बाहेर पडा
develop-focus-exit-hint = { $hint } किंवा Esc

# The focus points.
develop-focus-points-name = फोकस पॉइंट्स
develop-focus-points-hint = कॅमेरा कुठे फोकस केला ते दाखवा
develop-focus-points-unavailable = कॅमेऱ्याने या फोटोंमध्ये फोकस पॉइंट्स साठवले नाहीत

# The camera JPEG.
develop-camera-jpeg-name = कॅमेरा JPEG
develop-camera-jpeg-hint = तुमच्या संपादनाशिवाय कॅमेऱ्याने बनवलेले JPEG दाखवा
develop-camera-jpeg-opening = JPEG उघडत आहे…
develop-error-camera-jpeg-cannot-show = JPEG दाखवता येत नाही: { $technical-details }
develop-error-camera-jpeg-show = JPEG दाखवता आला नाही: { $technical-details }

# The loupe. The "100%" corner label is a pure numeric readout and stays raw.
develop-loupe-hint = दुसरा भाग पाहण्यासाठी ड्रॅग करा, किंवा फोटोंवर क्लिक करा
develop-error-loupe-update = 100% व्ह्यू अपडेट करता आला नाही: { $technical-details }

# The filmstrip. All counts and dimensions are raw numbers.
develop-filmstrip-empty = लायब्ररी कोणतेही फोटो दाखवत नाही
# { $position } is the raw 1-based position, { $count } the raw number of photos.
develop-filmstrip-position = { $count } पैकी { $position }
# { $name } is the raw filename, { $variant } the raw copy number.
develop-filmstrip-variant = { $name }, प्रत { $variant }
# { $cropped } is a stable select key ("cropped"/"neutral"); { $width } and
# { $height } are the raw pixel dimensions.
develop-filmstrip-size = { $cropped ->
    [cropped] { $width } × { $height }, क्रॉप केले
   *[neutral] { $width } × { $height }
}

# The Develop tool bar. { $tool } is a stable select key of the button name.
# Names with their own messages reuse them: People (develop-people-name),
# Before (develop-focus-before), Compare (library-compare), Undo and Redo
# (library-undo, library-redo).
develop-tool-name = { $tool ->
    [cursor] कर्सर
    [repair] दुरुस्ती
    [gray] राखाडी
    [brush] ब्रश
    [linear] लिनिअर
    [radial] रेडियल
    [brightness] ब्राइटनेस
    [color] रंग
    [wheel] व्हील
    [subject] विषय
    [dodge] डोज
    [sky] आकाश
   *[filmstrip] फिल्मस्ट्रिप
}
# Plain help messages, combined with their shortcut by shortcut-hint.
develop-tool-cursor-help = लेयर्स निवडा आणि मास्क हँडल्स ड्रॅग करा
develop-tool-repair-help = धूळ, डाग आणि बारीक रेषा काढा
develop-tool-grey-help = व्हाईट बॅलन्स सेट करण्यासाठी न्यूट्रल राखाडी असावी अशा गोष्टीवर क्लिक करा
develop-tool-dodge-help = डोज आणि बर्न: फोटोंचे भाग थोडे थोडे हलके किंवा गडद करण्यासाठी पेंट करा
develop-tool-compare-hint = स्प्लिट व्ह्यू: डावीकडे असंपादित, उजवीकडे संपादित. विभाजक ड्रॅग करा
develop-tool-filmstrip-hint = खाली लायब्ररीचे फोटो दाखवा
develop-tool-export-hint = उघडलेला फोटो निर्यात रांगेत जोडा
develop-tool-export-name = निर्यात
develop-tool-mask-name = मास्क
develop-tool-people-select-label = निवडा
# Help messages with the mask suffix. { $command } is the raw formatted COMMAND
# modifier; { $shortcut } is the raw formatted key of the action. The bound and
# unbound variants are separate complete messages, so no prelocalized fragment
# is passed into another sentence. The line break after the first line is part
# of the message, byte-identical to the previous Rust "\n".
develop-tool-brush-help = लेयर बदलतो ते क्षेत्र पेंट करा ({ $shortcut }).
    निवडलेल्या लेयरच्या मास्कमध्ये जोडते. पार्श्वभूमी निवडली असल्यास, ते लेयर तयार करते ({ $command }+Z ते काढते).
develop-tool-brush-help-no-shortcut = लेयर बदलतो ते क्षेत्र पेंट करा.
    निवडलेल्या लेयरच्या मास्कमध्ये जोडते. पार्श्वभूमी निवडली असल्यास, ते लेयर तयार करते ({ $command }+Z ते काढते).
develop-tool-linear-help = एका बाजूपासून दुसरीकडे ग्रेडियंटसाठी फोटोंवर ड्रॅग करा.
    निवडलेल्या लेयरच्या मास्कमध्ये जोडते. पार्श्वभूमी निवडली असल्यास, ते लेयर तयार करते ({ $command }+Z ते काढते).
develop-tool-radial-help = गोल ग्रेडियंटसाठी फोटोंवर ड्रॅग करा.
    निवडलेल्या लेयरच्या मास्कमध्ये जोडते. पार्श्वभूमी निवडली असल्यास, ते लेयर तयार करते ({ $command }+Z ते काढते).
develop-tool-brightness-help = त्या ब्राइटनेससह सर्व काही निवडण्यासाठी फोटोंवर क्लिक करा.
    निवडलेल्या लेयरच्या मास्कमध्ये जोडते. पार्श्वभूमी निवडली असल्यास, ते लेयर तयार करते ({ $command }+Z ते काढते).
develop-tool-color-help = त्या रंगासह सर्व काही निवडण्यासाठी फोटोंवर क्लिक करा.
    निवडलेल्या लेयरच्या मास्कमध्ये जोडते. पार्श्वभूमी निवडली असल्यास, ते लेयर तयार करते ({ $command }+Z ते काढते).
develop-tool-wheel-help = रंग व्हीलमध्ये रंगांची रेंज निवडा.
    निवडलेल्या लेयरच्या मास्कमध्ये जोडते. पार्श्वभूमी निवडली असल्यास, ते लेयर तयार करते ({ $command }+Z ते काढते).
develop-tool-subject-help = ते निवडण्यासाठी कशाभोवती बॉक्स काढा.
    निवडलेल्या लेयरच्या मास्कमध्ये जोडते. पार्श्वभूमी निवडली असल्यास, ते लेयर तयार करते ({ $command }+Z ते काढते).
develop-tool-sky-help = त्याच्या प्रतिबिंबाशिवाय आकाश निवडा.
    निवडलेल्या लेयरच्या मास्कमध्ये जोडते. पार्श्वभूमी निवडली असल्यास, ते लेयर तयार करते ({ $command }+Z ते काढते).
develop-tool-people-help = लोक रिटच करा, किंवा त्यांचे केस, त्वचा, डोळे किंवा इतर भाग निवडा.
    निवडणे निवडलेल्या लेयरच्या मास्कमध्ये जोडते. पार्श्वभूमी निवडली असल्यास, ते लेयर तयार करते ({ $command }+Z ते काढते).
develop-tool-mask-help = निवडलेल्या लेयरचा मास्क लाल रंगवा ({ $shortcut }).
    कोणतेही बदल नसलेले लेयर्स नेहमीच तो दाखवतात.
develop-tool-mask-help-no-shortcut = निवडलेल्या लेयरचा मास्क लाल रंगवा.
    कोणतेही बदल नसलेले लेयर्स नेहमीच तो दाखवतात.

# Print module. Product names, printer names, paper and photo size names,
# units, and symbolic glyphs are not translated.
print-no-photos = मुद्रण करण्यासाठी लायब्ररीमध्ये फोटो निवडा किंवा डेव्हलप मध्ये एक उघडा.
print-photos-not-loaded = निवडलेले फोटो लोड करता आले नाहीत.
print-photos-to-print = मुद्रण करण्यासाठी फोटो:
print-photo-number = फोटो { $number }
print-save-as-pdf = PDF म्हणून जतन करा…
print-print = मुद्रण करा
print-presets-title = प्रीसेट
print-my-presets = माझे प्रीसेट
print-save-as-preset = प्रीसेट म्हणून जतन करा…
print-save-as-preset-hint = पुन्हा वापरण्यासाठी सध्याच्या सेटिंग्ज जतन करा
# { $name } is the raw preset name.
status-print-preset-deleted = मुद्रण प्रीसेट "{ $name }" हटवले
error-print-presets-save = प्रीसेट जतन करता आले नाहीत: { $technical-details }
status-print-preset-saved = मुद्रण प्रीसेट "{ $name }" जतन केले
print-preset-new-name = "{ $name }" चे नवीन नाव
print-preset-name-label = प्रीसेटचे नाव
print-preset-name-taken = दुसरे प्रीसेट हे नाव आहे
status-print-preset-renamed = मुद्रण प्रीसेटचे नाव "{ $name }" ठेवले
print-printer = प्रिंटर
print-no-printers = प्रिंटर आढळले नाहीत. त्याऐवजी PDF म्हणून जतन करा.
print-choose-printer = प्रिंटर निवडा
print-printer-default = { $name } (डीफॉल्ट)
print-copies = प्रती:
print-layout = लेआउट
print-template = टेम्पलेट
print-layout-template = { $template ->
    [single-image] एकल इमेज
    [contact-sheet] कॉन्टॅक्ट शीट
   *[picture-package] पिक्चर पॅकेज
}
print-rotate-to-fit = फिट करण्यासाठी फिरवा
print-alignment = संरेखन
print-alignment-value = { $alignment ->
   *[center] मध्य
    [top-left] वर डावीकडे
}
# Widget prefixes keep their trailing space inside a string literal.
print-rows-prefix = { "Rows: " }
print-columns-prefix = { "Columns: " }
print-spacing-prefix = { "Spacing: " }
print-cells = सेल्स:
print-cell-size = { $width }×{ $height } mm
print-add-cell = + सेल जोडा
print-page = पृष्ठ
print-paper = कागद
print-paper-custom = कस्टम
print-orientation = ओरिएंटेशन
print-orientation-value = { $orientation ->
   *[portrait] पोर्ट्रेट
    [landscape] लँडस्केप
}
print-margins = मार्जिन (mm):
print-margin-side = { $side ->
    [top] { "T " }
    [right] { "R " }
    [bottom] { "B " }
   *[left] { "L " }
}
print-output = आउटपुट
print-dpi-prefix = { "DPI: " }
print-sharpening = शार्पनिंग
print-sharpening-value = { $preset ->
    [none] काहीही नाही
    [print-glossy] प्रिंट ग्लॉसी
    [print-matte] प्रिंट मॅट
   *[screen] स्क्रीन
}
print-sharpening-amount = प्रमाण
print-nothing-to-preview = प्रिव्ह्यू करण्यासाठी काहीही नाही.
print-page-of = { $total } पैकी पृष्ठ { $current }
print-guides = मार्गदर्शक
print-choose-printer-first = आधी प्रिंटर निवडा.
print-printer-gone = प्रिंटर गेला आहे. दुसरा निवडा.
print-file-filter-pdf = PDF
print-preset-changed-label = { "* " }{ $name }
print-preset-update = सध्याच्या सेटिंग्जसह अपडेट करा
print-preset-rename-menu = नाव बदला…
print-preset-changed-hint = तेव्हापासून सेटिंग्ज बदलल्या. प्रीसेट पुन्हा वापरण्यासाठी क्लिक करा.
print-preset-apply-hint = हे प्रीसेट लागू करण्यासाठी क्लिक करा

# Export module. Format and color space names, paths, and units are not translated.
export-format-dng = DNG (मूळची प्रत)
export-format-unknown = अज्ञात
export-overwrite-policy = { $policy ->
   *[ask] विचारा
    [rename] नाव बदला
    [skip] वगळा
    [overwrite] अधिलिखित करा
}
export-status-wait-finished = सध्याची निर्यात पूर्ण होईपर्यंत थांबा, किंवा ती थांबवा
export-status-dropped = { $count ->
    [one] आधीचा { $count } फोटो, फाइलशिवाय: आता रांगेत नाही
   *[other] आधीचे { $count } फोटो, फाइलशिवाय: आता रांगेत नाहीत
}
export-status-preset-missing = प्रकल्पाची निर्यात प्रीसेट "{ $name }" आता अस्तित्वात नाही
# { $filename } is raw. { $copy-kind } is zero or nonzero and gates the raw
# { $copy } variant number. { $project-kind } is same or different.
export-status-queued = { $filename }{ $copy-kind ->
    [zero] { "" }
   *[nonzero] , प्रत { $copy }
} निर्यात रांगेत जोडली: { $count ->
    [one] { $count } फोटो
   *[other] { $count } फोटो
}{ $project-kind ->
    [same] { "" }
    [folder] . पहिल्या फोटोंचा प्रकल्प फोल्डर आणि वॉटरमार्क ठरवतो
   *[different] . पहिल्या फोटोंचा प्रकल्प वॉटरमार्क ठरवतो
}
export-status-queued-already = { $filename }{ $copy-kind ->
    [zero] { "" }
   *[nonzero] , प्रत { $copy }
} आधीच निर्यात रांगेत आहे
export-status-left-over = { $count ->
    [one] शेवटच्या निर्यातीतून { $count } फोटो उरला आहे. इतर निर्यात करण्यासाठी रांग साफ करा
   *[other] शेवटच्या निर्यातीतून { $count } फोटो उरले आहेत. इतर निर्यात करण्यासाठी रांग साफ करा
}
export-queue-header = { $count ->
    [one] { $count } फोटो रांगेत
   *[other] { $count } फोटो रांगेत
}
export-queue-clear = साफ करा
export-queue-empty = रांगेत फोटो नाहीत. डेव्हलप किंवा लायब्ररीमध्ये निर्यात निवडा.
export-queue-remove-hint = रांगेतून काढा. फोटो लायब्ररीमध्ये राहतो
export-queue-photo-label-copy = { $filename }, प्रत { $number }
export-action-publish = प्रकाशित करा…
export-action-export-and-publish = निर्यात आणि प्रकाशित करा…
export-action-publish-hint = आधी गॅलरी आणि अभ्यागत काय करू शकतात ते विचारते
export-action-not-ready-hint = आधी फोटो रांगेत ठेवा आणि ते जिथे जतन करायचे ते निवडा
export-action-export = निर्यात करा
export-action-export-hint = रांगेतील फोटो निर्यात करा
export-camera-jpeg = RAW+JPEG जोड्यांचे कॅमेरा JPEG
export-camera-jpeg-publish-hint = तुमच्या संपादनाशिवाय कॅमेऱ्याने बनवलेले JPEG प्रकाशित करते
export-camera-jpeg-hint = तुमच्या संपादनाशिवाय, पण खालील सर्व सेटिंग्जसह कॅमेऱ्याने बनवलेले JPEG निर्यात करते. इतर फोटो नेहमीप्रमाणे निर्यात केले जातात.
export-camera-jpeg-disabled-hint = मूळच्या प्रती नेहमीच RAW फाइल असतात
export-watermark = वॉटरमार्क
export-file = फाइल
export-format = फॉरमॅट
export-quality = गुणवत्ता
export-lossless = लॉसलेस
export-lossless-hint = प्रत्येक पिक्सेल जसा आहे तसा ठेवते. फाइल्स खूप मोठ्या असतात
export-bit-depth = बिट डेप्थ
export-bit-depth-value = { $depth ->
    [bits-8] 8 बिट्स
   *[bits-16] 16 बिट्स
}
export-hdr-color-space-hint = रंग स्पेस: Rec. 2020, 10 बिट्स
export-hdr-jpeg-hint = फाइलमध्ये नेहमीच्या फोटोंची देखील आहे, त्यामुळे तो सर्वत्र योग्य दिसतो. HDR सह अॅप्स आणि स्क्रीन्स उजळ हायलाइट्स दाखवतात (Ultra HDR, ISO 21496-1).
export-hdr-avif-hint = फाइलमध्ये फक्त उजळ फोटो (HDR10) आहे. HDR शिवाय अॅप्स तो खूप गडद किंवा खूप उजळ दाखवू शकतात. JPEG फाइल्स सर्वत्र योग्य दिसतात.
export-hdr = HDR: पांढऱ्यापेक्षा उजळ हायलाइट्स
export-hdr-disabled-hint = आधी तुमच्या स्वतःच्या प्रोफाइलऐवजी रंग स्पेस निवडा
export-color-space = रंग स्पेस
export-profile = प्रोफाइल…
export-profile-hint = RGB किंवा CMYK साठी ICC फाइल वापरा, उदाहरणार्थ तुमच्या प्रिंट लॅबची.
export-intent = इंटेंट
export-intent-hint = मुद्रित करता न येणाऱ्या रंगांचे काय होते. परसेप्च्युअल सर्व रंग कॉम्प्रेस करते त्यांच्यासाठी जागा बनवण्यासाठी, आणि रिलेटिव्ह कलरीमेट्रिक फक्त त्यांना कापते. टेबल्सशिवाय प्रोफाइल नेहमीच नंतरचे करतात.
export-status-cmyk-profile = हे प्रोफाइल CMYK साठी आहे. ते JPEG आणि TIFF फाइल्ससह कार्य करते
error-export-profile = प्रोफाइल वापरता येत नाही: { $technical-details }
export-size = आकार
export-resize = आकार बदला
export-enlarge-hint = निवडलेल्या आकारापेक्षा लहान फोटोंना या संगणकावरील नेटवर्ककडून नवीन तपशील मिळतात, रुंदीच्या चार पटपर्यंत. ग्राफिक्स कार्डसह प्रत्येक फोटोंसाठी सेकंद लागतात, त्याशिवाय मिनिटे लागतात
export-enlarge-no-size = फोटो मोठे करण्यासाठी आकार निवडा
export-sharpen-for = यासाठी शार्प करा
export-sharpen-preset = { $preset ->
    [off] बंद
    [screen] स्क्रीन
    [print-glossy] प्रिंट ग्लॉसी
   *[print-matte] प्रिंट मॅट
}
export-amount = प्रमाण
export-metadata = मेटाडेटा
export-metadata-copy-hint = मूळच्या प्रतीमध्ये कस्टम फील्ड आणि स्थानासह सर्व मेटाडेटा ठेवते. निर्यात मेटाडेटा निवडी लागू केल्या जात नाहीत.
error-export-metadata-fields = कस्टम मेटाडेटा फील्ड सूचीबद्ध करता आले नाहीत: { $technical-details }
export-metadata-include = समाविष्ट करा
export-metadata-choice = { $choice ->
   *[all] सर्व
    [none] काहीही नाही
    [custom] कस्टम
}
export-metadata-camera = कॅमेरा, एक्स्पोजर आणि तारीख
export-metadata-location = स्थान (GPS)
export-metadata-description = शीर्षक आणि कॅप्शन
export-metadata-comments = टिप्पणी
export-metadata-copyright = कॉपीराइट आणि निर्माता
export-metadata-keywords = कीवर्ड्स
export-metadata-rating = रेटिंग आणि रंग लेबल
export-metadata-edits = Lumenark चे संपादन
export-metadata-edits-hint = इतर तुम्ही फोटो कसा संपादित केला ते पाहू शकतात
export-metadata-custom-fields = कस्टम मेटाडेटा फील्ड
export-metadata-no-custom-fields = अद्याप कस्टम फील्ड नाहीत. तुम्ही सेटिंग्जमध्ये, मेटाडेटा पृष्ठावर ते जोडू शकता.
export-metadata-select-all = सर्व निवडा
export-metadata-select-none = काहीही निवडू नका
export-watermark-copy-hint = मूळच्या प्रतीला वॉटरमार्क नाही.
export-watermark-project-hint = या फोटोंच्या प्रकल्पाला स्वतःचा वॉटरमार्क आहे, जो त्याऐवजी वापरला जातो.
export-save-to = येथे जतन करा
export-destination = { $destination ->
    [folder] एक फोल्डर
    [library-folders] लायब्ररीप्रमाणे फोल्डर्स
   *[originals] मूळच्या शेजारी
}
export-destination-library-folders-hint = प्रत्येक फोटो निवडलेल्या फोल्डरच्या आत, त्याच्या व्हर्च्युअल सारख्या फोल्डरमध्ये जातो. अनेक व्हर्च्युअल फोल्डर्समधील फोटो एकदा निर्यात केला जातो.
export-destination-originals-hint = प्रत्येक फोटो त्याच्या मूळच्या फोल्डरमध्ये जातो. तेथील फाइल्स कधीही बदलल्या जात नाहीत.
export-if-file-exists = फाइल अस्तित्वात असल्यास
export-folder = फोल्डर
export-choose-folder = निवडा…
export-no-folder-chosen = कोणतेही फोल्डर निवडले नाही
export-only-for-project = फक्त या फोटोंसाठी, कारण त्यांच्या प्रकल्पाला डिस्कवर स्वतःचे फोल्डर आहे.
# { $kind } is full, long-edge, width, height, or percent. { $pixels } and
# { $percent } are raw numbers; the unused one is 0.
export-resize-label = { $kind ->
    [full] पूर्ण रिझोल्यूशन
    [long-edge] लांब कडा { $pixels } px
    [width] रुंदी { $pixels } px
    [height] उंची { $pixels } px
   *[percent] आकाराच्या { $percent }%
}
export-own-size-long-edge = लांब कडा…
export-own-size-width = रुंदी…
export-own-size-height = उंची…
export-own-size-percent = टक्केवारी…
export-resize-drag-hint-enlarged = संख्या प्रविष्ट करण्यासाठी क्लिक करा, किंवा ड्रॅग करा. लहान फोटो AI सह मोठे केले जातात
export-resize-drag-hint-not-enlarged = संख्या प्रविष्ट करण्यासाठी क्लिक करा, किंवा ड्रॅग करा. लहान फोटो मोठे केले जात नाहीत

# Export run: photo states, progress, summaries, and errors. Paths and stored
# failure reasons are raw data and are not translated.
export-state-waiting = वाट पाहत आहे
export-state-not-exported = निर्यात केले नाही
export-state-stopped-hint = निर्यात थांबवली होती
export-state-exporting = निर्यात करत आहे…
export-state-exported = निर्यात केले
export-state-skipped-hint = फाइल अस्तित्वात आहे: { $path }
export-state-skipped = वगळले
export-state-failed = अयशस्वी
export-status-exported-file = निर्यात केले: { $path }
export-status-skipped-file = निर्यात केले नाही, फाइल अस्तित्वात आहे: { $path }
# { $start } is stopped or finished. Each *-kind is zero or nonzero and gates
# its raw count argument.
export-status-summary = { $start ->
    [stopped] निर्यात थांबवली
   *[finished] निर्यात पूर्ण
}: { $written } निर्यात केले{ $skipped-kind ->
    [zero] { "" }
   *[nonzero] , { $skipped } वगळले
}{ $failed-kind ->
    [zero] { "" }
   *[nonzero] , { $failed } अयशस्वी
}{ $remaining-kind ->
    [zero] { "" }
   *[nonzero] , { $remaining } निर्यात केले नाहीत
}
export-progress-photos = { $total } पैकी { $done }
export-progress-enlarging = { $total } पैकी { $done }, मोठे करत आहे { $percent }%
error-export-failed = निर्यात अयशस्वी: { $technical-details }
error-export-folder-missing = निर्यात अयशस्वी: फोल्डर { $path } आढळले नाही. त्याची ड्राइव्ह कनेक्ट करा किंवा दुसरा निवडा
export-status-exporting = { $count ->
    [one] { $count } फोटो निर्यात करत आहे…
   *[other] { $count } फोटो निर्यात करत आहे…
}
export-stopping = थांबवत आहे…
export-stop = निर्यात थांबवा
export-show = दाखवा
export-continue = निर्यात पुढे चालू ठेवा
export-continue-hint = समान सेटिंग्ज आणि नावांसह उर्वरित निर्यात करा
export-left-to-export = { $count ->
    [one] निर्यात करण्यासाठी { $count } फोटो उरला आहे
   *[other] निर्यात करण्यासाठी { $count } फोटो उरले आहेत
}
error-export-queue-save = निर्यात रांग ठेवता आली नाही: { $technical-details }
export-stopping-after-current = सध्याच्या फोटोंनंतर थांबवत आहे…
export-cancel-hint = सध्याच्या फोटोंनंतर, किंवा तो मोठा होत असताना थांबवा. आधीच निर्यात केलेल्या फाइल्स राहतात
export-retry-failed = { $count } अयशस्वी पुन्हा प्रयत्न करा
export-retry-remaining = उर्वरित { $count } निर्यात करा
export-retry-hint = पूर्ण झालेल्या फोटोंना सोडून देते. वरील सेटिंग्ज वापरते

# Export presets. Preset names, watermark text, and folder paths are raw data.
export-preset-summary-camera-jpeg = RAW+JPEG जोड्यांचे JPEG
export-preset-summary-enlarges = लहान फोटो AI सह मोठे केले जातात
export-preset-summary-watermark = वॉटरमार्क: { $text }
export-preset-summary-destination = { $destination ->
    [folder] येथे जतन करा: एक फोल्डर
    [library-folders] येथे जतन करा: लायब्ररीप्रमाणे फोल्डर्स
   *[originals] येथे जतन करा: मूळच्या शेजारी
}
export-preset-summary-folder = फोल्डर: { $folder }
# Service-owned built-in Export presets use stable owner-side kinds. The raw
# persisted names and descriptions are not these display messages.
export-builtin-preset-name = { $preset ->
    [original] मूळ
    [instagram] Instagram
    [web] वेब
    [web-webp] वेब (WebP)
    [print] मुद्रण
    [print-jpeg] मुद्रण (JPEG)
    [email] ईमेल
   *[dng-archive] DNG (आर्काइव्ह)
}
export-builtin-preset-description = { $preset ->
    [original] पूर्ण रिझोल्यूशन, किमान कॉम्प्रेशन
    [instagram] सोशल मीडियासाठी ऑप्टिमाइझ केलेले 1080px JPEG
    [web] वेब गॅलरीसाठी 2048px JPEG
    [web-webp] आधुनिक ब्राउझर्ससाठी 2048px WebP
    [print] Adobe RGB मध्ये पूर्ण-रिझोल्यूशन 16-बिट TIFF
    [print-jpeg] Adobe RGB मध्ये पूर्ण-रिझोल्यूशन JPEG q95
    [email] सामायिक करण्यासाठी 1024px JPEG
   *[dng-archive] मूळ RAW फाइल DNG म्हणून प्रत करा
}
export-presets-title = प्रीसेट
export-my-presets = माझे प्रीसेट
export-no-presets = अद्याप काहीही नाही. उजवीकडील सेटिंग्ज निवडा आणि त्या जतन करा.
export-save-as-preset = प्रीसेट म्हणून जतन करा…
export-save-as-preset-hint = पुन्हा वापरण्यासाठी उजवीकडील सेटिंग्ज जतन करा
status-export-preset-deleted = निर्यात प्रीसेट "{ $name }" हटवले
error-export-presets-save = प्रीसेट जतन करता आले नाहीत: { $technical-details }
status-export-preset-saved = निर्यात प्रीसेट "{ $name }" जतन केले
export-preset-new-name = "{ $name }" चे नवीन नाव
export-preset-name-label = प्रीसेटचे नाव
export-preset-destination-hover = { $destination ->
    [folder] एक फोल्डर
    [library-folders] लायब्ररीप्रमाणे फोल्डर्स
   *[originals] मूळच्या शेजारी
}: { $folder }
export-preset-include-destination = जिथे जतन करायचे ते समाविष्ट करा
export-preset-name-taken = दुसरे प्रीसेट हे नाव आहे
status-export-preset-renamed = निर्यात प्रीसेटचे नाव "{ $name }" ठेवले
error-export-preset-rename = प्रीसेटचे नाव बदलता आले नाही: { $technical-details }
export-preset-update = सध्याच्या सेटिंग्जसह अपडेट करा
export-preset-rename-menu = नाव बदला…
export-preset-changed-label = { "* " }{ $name }
export-preset-changed-hint = तेव्हापासून सेटिंग्ज बदलल्या. प्रीसेट पुन्हा वापरण्यासाठी क्लिक करा.

# Galleries and publishing. Gallery names, Hub addresses, links, dates, and
# watermark text are raw data and are not translated.
gallery-link-end = { $end ->
    [week] 7 दिवसांत
    [month] 30 दिवसांत
    [three-months] 90 दिवसांत
    [year] एका वर्षात
   *[date] एका तारखेला
}
gallery-visitors-may = अभ्यागत करू शकतात
gallery-rights = { $rights ->
   *[view] पहा
    [comment] टिप्पणी करा
    [comment-and-rate] टिप्पणी आणि रेटिंग करा
}
gallery-rights-view-hint = फोटो पहा. कोणीही ते संपादित करू शकत नाही.
gallery-rights-comment-hint = फोटो पहा आणि टिप्पणी लिहा. कोणीही ते संपादित करू शकत नाही.
gallery-rights-comment-and-rate-hint = फोटो पहा, टिप्पणी लिहा, आणि तारे आणि रंग चिन्हे द्या. कोणीही ते संपादित करू शकत नाही.
gallery-bring-back = Lumenark मध्ये परत आणा
gallery-bring-back-comments = टिप्पणी
gallery-bring-back-comments-disabled = अभ्यागत टिप्पणी करू शकत नाहीत
gallery-bring-back-ratings = तारे आणि रंग
gallery-bring-back-ratings-disabled = अभ्यागत रेटिंग देऊ शकत नाहीत
gallery-link-ends = लिंक संपते
# The order of year, month, and day must stay.
gallery-date-hint = YYYY-MM-DD
gallery-date-invalid = भविष्यातील दिवस प्रविष्ट करा, जसे 2027-01-31
gallery-publish-heading = { $count ->
    [one] { $count } फोटो प्रकाशित करा
   *[other] { $count } फोटो प्रकाशित करा
}
gallery-watermark-value = “{ $text }”
gallery-watermark-none = काहीही नाही. अभ्यागत त्याशिवाय चित्रे डाउनलोड करू शकतात
gallery-publish = प्रकाशित करा
gallery-publish-disabled-hint = आधी नाव आणि लिंकचा शेवट प्रविष्ट करा
gallery-section = गॅलरी
gallery-new-gallery = नवीन गॅलरी
gallery-name = नाव
gallery-name-hint = अभ्यागत ते पाहतात
gallery-send-with = फोटोंसह पाठवा
gallery-send-with-hint = बाकी सर्व या संगणकावर राहते. हे नंतर बदलता येत नाही.
gallery-metadata-title = शीर्षक
gallery-metadata-caption = कॅप्शन
gallery-metadata-capture-time = कॅप्चर वेळ
gallery-metadata-camera = कॅमेरा आणि एक्स्पोजर
gallery-metadata-copyright = निर्माता आणि कॉपीराइट
gallery-metadata-copyright-hint = चित्रांच्या आत. गॅलरी ते दाखवत नाही
gallery-metadata-location = स्थान
gallery-metadata-location-hint = अभ्यागत फोटो कुठे घेतले होते ते पाहू शकतात
# { $rights } is a stable key: view, comment, or comment-and-rate. { $end } is
# the raw formatted end date.
gallery-existing-terms = अभ्यागत करू शकतात: { $rights ->
    [view] पहा
    [comment] टिप्पणी करा
   *[comment-and-rate] टिप्पणी आणि रेटिंग करा
}. लिंक { $end } रोजी संपते.
gallery-existing-location-shown = ही गॅलरी तिच्या फोटोंचे स्थान दाखवते.
gallery-existing-location-not-shown = ही गॅलरी तिच्या फोटोंचे स्थान दाखवत नाही.
gallery-existing-photos-hint = या गॅलरीमध्ये आधीच असलेले फोटो त्यांचे नवीन चित्र मिळवतात आणि टिप्पणी ठेवतात. शीर्षके आणि इतर मेटाडेटा जसे प्रकाशित केले होते तसेच राहतात.
gallery-estimate-now = फोटो पाठवले जात असताना तुम्ही काम पुढे चालू ठेवू शकता.
gallery-estimate-minutes = { $minutes ->
    [one] Hub कडे विनंतीची सामान्य मर्यादा असल्यास याला सुमारे एक मिनिट लागतो. तुम्ही काम पुढे चालू ठेवू शकता, आणि Lumenark बंद करू शकता. ते पुढच्या स्टार्टमध्ये चालू राहते.
   *[other] Hub कडे विनंतीची सामान्य मर्यादा असल्यास याला सुमारे { $minutes } मिनिटे लागतात. तुम्ही काम पुढे चालू ठेवू शकता, आणि Lumenark बंद करू शकता. ते पुढच्या स्टार्टमध्ये चालू राहते.
}
gallery-export-to = येथे निर्यात करा
gallery-export-to-choice = { $choice ->
   *[files] फाइल्स
    [gallery] गॅलरी
    [both] दोन्ही
}
gallery-show-galleries = गॅलरी दाखवा
gallery-pictures = गॅलरी चित्रे
gallery-colors-hint = रंग sRGB आहेत. मूळ कधीही गॅलरीला पाठवले जात नाहीत.
gallery-status-watermark-location = वॉटरमार्क उजवीकडे निर्यात मॉड्यूलमध्ये आहे
error-gallery-edits-save = फोटो प्रकाशित केले नाहीत, कारण संपादन जतन करता येत नाही: { $technical-details }
gallery-status-connect-hub = आधी Lumenark Hub ला कनेक्ट करा
error-gallery-publish = फोटो प्रकाशित केले नाहीत: { $technical-details }
status-gallery-added = { $count ->
    [one] { $count } फोटो
   *[other] { $count } फोटो
} गॅलरी “{ $name }” मध्ये जोडले

# Gallery window. Dates and server addresses are raw data.
gallery-state-publishing = { $count ->
    [one] प्रकाशित करत आहे, { $count } फोटो उरला आहे
   *[other] प्रकाशित करत आहे, { $count } फोटो उरले आहेत
}
gallery-state-not-finished = पूर्ण झाले नाही
gallery-state-ended = लिंक संपवली होती
gallery-state-link-ended-on = लिंक { $end } रोजी संपली
gallery-state-link-works-until = लिंक { $end } पर्यंत कार्य करते
# { $photos } and { $feedback } are raw counts. { $rights } is a stable key:
# view, comment, or comment-and-rate. { $feedback-kind } is zero or nonzero.
gallery-row-summary = { $photos ->
    [one] { $photos } फोटो
   *[other] { $photos } फोटो
} · अभ्यागत करू शकतात: { $rights ->
    [view] पहा
    [comment] टिप्पणी करा
   *[comment-and-rate] टिप्पणी आणि रेटिंग करा
}{ $feedback-kind ->
    [zero] { "" }
   *[nonzero] { " · " }{ $feedback ->
        [one] एक टिप्पणी किंवा रेटिंग
       *[other] { $feedback } टिप्पणी आणि रेटिंग
    }
}
gallery-copy-link = लिंक प्रत करा
gallery-open = उघडा
gallery-stop-publishing = प्रकाशित करणे थांबवा
gallery-continue = पुढे जा
gallery-change-terms = बदला…
gallery-change-terms-hint = अभ्यागत काय करू शकतात, आणि लिंक कधी संपते
gallery-change-terms-disabled-hint = लिंक अस्तित्वात आल्यानंतर शक्य
gallery-end-link = लिंक संपवा…
gallery-give-up = सोडा…
gallery-hide-photos = फोटो लपवा
gallery-photos = फोटो
gallery-retry-failed = { $count } अयशस्वी पुन्हा प्रयत्न करा
gallery-retry-hint = सध्याचे संपादन वापरते
gallery-take-out = बाहेर काढा…
gallery-take-out-disabled-hint = आधी प्रकाशित करणे थांबवा
gallery-status-ended = गॅलरी संपवली होती. अभ्यागत तिला आता उघडू शकत नाहीत
error-gallery-store-change = गॅलरीचा बदल साठवता आला नाही: { $technical-details }
gallery-window-title = गॅलरी
gallery-no-galleries = अद्याप गॅलरी नाहीत.
gallery-no-galleries-hint = फोटो प्रकाशित करण्यासाठी निर्यात मॉड्यूलमध्ये “Gallery” निवडा.
gallery-on-server = { $server } वर
gallery-other-computers = इतर संगणकांकडून
gallery-other-computers-hint = त्यांची नावे, लिंक्स आणि फोटो फक्त तेथेच माहीत आहेत.
gallery-share-dates = { $created } रोजी तयार केले, { $ends } रोजी संपते
gallery-question-end-title = “{ $name }” संपवायचे?
gallery-question-end-body = अभ्यागत गॅलरी आता उघडू शकत नाहीत. हे पूर्ववत करता येत नाही, पण तुम्ही नवीन लिंकसह फोटो पुन्हा प्रकाशित करू शकता.
gallery-question-end-accept = संपवा
gallery-question-end-share-title = ही लिंक संपवायची?
gallery-question-end-share-body = अभ्यागत गॅलरी आता उघडू शकत नाहीत. हे पूर्ववत करता येत नाही.
gallery-question-end-share-accept = लिंक संपवा
gallery-question-take-out-title = हा फोटो गॅलरीतून बाहेर काढायचा?
gallery-question-take-out-body = अभ्यागत तो आता पाहत नाहीत. फोटो तुमची लायब्ररीमध्ये राहतो.
gallery-question-take-out-accept = बाहेर काढा
gallery-change-title = गॅलरी बदला

# Publishing notices, progress, and errors. Gallery names and Hub reasons are
# raw data.
publishing-notice-published = “{ $name }” प्रकाशित आहे
publishing-notice-not-finished = “{ $name }” पूर्ण झाले नाही
error-galleries-read = गॅलरी वाचता आल्या नाहीत: { $technical-details }
error-gallery-read = गॅलरी वाचता आली नाही: { $technical-details }
error-publishing-failed = प्रकाशित अयशस्वी: { $technical-details }
error-publishing-stop = प्रकाशित करणे थांबवता आले नाही: { $technical-details }
error-publishing-pause-backup = बॅकअपच्या गॅलरी थांबवता आल्या नाहीत: { $technical-details }
publishing-stop-hint = तुम्ही नंतर मेनूमध्ये “Galleries” अंतर्गत पुढे जाऊ शकता
publishing-progress = { $total } पैकी { $done }
publishing-continues-in = { $seconds } से मध्ये चालू राहते
publishing-publishing = प्रकाशित करत आहे
publishing-hide-message = हा संदेश लपवा

# Shared shell controls and Settings child pages in this increment.
action-reset = रीसेट करा
action-export = निर्यात करा…
action-import = आयात करा…
# { $name } is the freshly rendered section title, not a cached fragment.
section-reset-hint = { $name } मधील बदल पूर्ववत करा
settings-name-label = नाव

# Appearance and theme settings. Theme names, paths, and file values are raw data.
theme-title = थीम
theme-save-as = असे जतन करा…
theme-save-as-hint = सध्याचे स्वरूप नावाखाली जतन करा
# { $name } is the raw built-in or user theme name.
theme-reset-hint = “{ $name }” वर परत जा
theme-update = अपडेट करा
# { $name } is the raw built-in or user theme name.
theme-update-hint = सध्याचे स्वरूप “{ $name }” मध्ये जतन करा
theme-rename = नाव बदला…
theme-delete-hint = सध्याचे स्वरूप राहते
theme-export-hint = दुसऱ्या संगणकासाठी सध्याचे स्वरूप फाइल म्हणून जतन करा
theme-import-hint = फाइलमधून थीम जोडा, आणि ती वापरा
theme-name-hint = नाव
theme-save-anyway = तरीही जतन करा
theme-name-disabled-hint = दुसरे कोणतेही थीम नसलेले नाव निवडा
theme-faint-warning = ⚠ काही मजकूर सहज वाचण्यासाठी खूप फिका आहे. खालील यादी पहा.
# { $name } is the raw built-in or user theme name.
status-theme-saved = थीम “{ $name }” जतन केली
# { $name } is the raw new theme name.
status-theme-renamed = थीमचे नाव “{ $name }” ठेवले
# { $name } is the raw deleted theme name.
status-theme-deleted = थीम “{ $name }” हटवली
error-themes-save = थीम जतन करता आल्या नाहीत: { $technical-details }
# { $path } is the raw export destination.
status-theme-exported = { $path } वर निर्यात केले
error-theme-export = थीम निर्यात करता आली नाही: { $technical-details }
error-theme-import = थीम आयात करता आली नाही: { $technical-details }
# { $name } is the raw imported theme name.
status-theme-imported = थीम “{ $name }” आयात केली
theme-file-filter = थीम
theme-accent-color = एक्सेंट रंग
theme-choose-color-hint = कोणताही रंग निवडा
theme-other-color = इतर
theme-around-photo = फोटोंच्या सभोवती
theme-around-photo-hint = फक्त राखाडी, कारण टिंट तुम्ही रंग कसे पाहता ते बदलेल
theme-spacing = स्पेसिंग
# { $density } is a stable select key, not display text.
theme-density = { $density ->
    [comfortable] आरामदायक
   *[compact] कॉम्पॅक्ट
}
theme-text-size = मजकूर आकार
# { $size } is the raw base-10 percentage, without locale-specific grouping.
theme-text-size-value = { $size } %
# { $key } is the technical platform modifier token.
theme-text-size-shortcut = किंवा { $key } सह +, −, किंवा 0 दाबा
theme-legibility = वाचनीयता
# { $ratio } is pre-rounded by the app to preserve the legacy display exactly.
theme-contrast-ratio = 1 ला { $ratio }
theme-contrast-good = चांगले
theme-contrast-too-faint = ⚠ खूप फिका
theme-contrast-minimum = कॉन्ट्रास्ट किमान 4.5 ते 1 असावा.
# { $accent } is a stable service descriptor key, not display text.
theme-accent-name = { $accent ->
    [orange] केशरी
    [yellow] पिवळा
    [green] हिरवा
    [teal] टील
    [blue] निळा
    [violet] व्हायोलेट
   *[pink] गुलाबी
}
# { $gray } is a stable app descriptor key, not display text.
theme-gray-name = { $gray ->
    [black] काळा
    [near-black] जवळजवळ काळा
    [dark-gray] गडद राखाडी
    [middle-gray] मध्यम राखाडी
    [light-gray] हलकी राखाडी
   *[white] पांढरा
}
# { $contrast } is a stable service descriptor key, not display text.
theme-contrast-name = { $contrast ->
    [text-on-panels] पॅनेलवरील मजकूर
    [secondary-text-on-panels] पॅनेलवरील दुय्यम मजकूर
    [accent-on-panels] पॅनेलवरील एक्सेंट रंग
   *[text-on-accent] एक्सेंट रंगावरील मजकूर
}

# Custom metadata fields and templates. Names, namespaces, and values are raw data.
custom-fields-description = माहितीसाठी फील्ड ज्याला दुसरी जागा नाही, जसे क्लायंट किंवा जॉब नंबर. लायब्ररीमध्ये फोटोंच्या शेजारी ते भरा. ते XMP साइडकारचा आणि सर्व मेटाडेटासह निर्यातचा देखील भाग आहेत.
custom-fields-library-unavailable = लायब्ररी उपलब्ध नाही.
custom-field-new-name-hint = नवीन फील्डचे नाव
custom-field-delete-hint = हे फील्ड हटवा
custom-field-delete-disabled-hint = फोटो किंवा टेम्पलेट हे फील्ड वापरतात, किंवा एकदा वापरले होते. तुम्ही फक्त त्याचे नाव बदलू शकता.
custom-field-not-used = वापरले नाही
# { $source } is the raw field namespace.
custom-field-not-used-from-source = वापरले नाही, { $source } कडून
# { $count } is numeric and { $source } is the raw field namespace.
custom-field-used-from-source = { $count ->
    [one] { $count } फोटो
   *[other] { $count } फोटो
}, { $source } कडून
# { $id } is the raw stable custom-field identifier in a diagnostic.
error-custom-field-not-found = कॅटलॉगमध्ये कस्टम फील्ड आढळले नाही: { $id }
# { $id } is the raw stable custom-field identifier in a diagnostic.
error-custom-field-in-use = कस्टम फील्ड अद्याप मूल्ये किंवा टेम्पलेटद्वारे वापरले जाते: { $id }
# { $id } is the raw stable custom-template identifier in a diagnostic.
error-custom-template-not-found = कॅटलॉगमध्ये कस्टम मेटाडेटा टेम्पलेट आढळले नाही: { $id }
# { $name } is the raw conflicting custom-metadata name.
error-custom-metadata-name-exists = कस्टम मेटाडेटा नाव { $name } येथे आधीच वापरले आहे
# Raw inner diagnostic from the structured invalid-metadata variant.
error-custom-metadata-invalid = अवैध कस्टम मेटाडेटा: { $technical-details }
# Compatibility for an unstructured error; the complete value is raw details.
error-custom-metadata-raw = { $technical-details }
custom-templates-description = जे मजकूर अनेकदा सारखेच असतात, जसे एका क्लायंटसाठी. लायब्ररीमध्ये फोटोंच्या शेजारी टेम्पलेट वापरा, किंवा तुम्ही फोटो आयात करता तेव्हा. ते कधीही मूल्य बदलत नाही.
custom-templates-add-field-first = आधी कस्टम फील्ड जोडा.
custom-template-name-hint = Client X
custom-template-value-hint = भरले नाही
custom-template-save = टेम्पलेट जतन करा
custom-template-save-disabled-hint = नाव, आणि किमान एका फील्डसाठी मजकूर प्रविष्ट करा
custom-template-edit = संपादित करा…
custom-template-edit-hint = हे टेम्पलेट बदला. फोटो त्यांची मूल्ये ठेवतात
custom-template-delete-hint = हे टेम्पलेट हटवा. फोटो त्यांची मूल्ये ठेवतात
custom-template-new = नवीन टेम्पलेट…

# Collaboration name editing. The persisted fallback attribution stays raw.
collaboration-name-description = नवीन टिप्पणी ज्या प्रदर्शन नावाने स्वाक्षरित आहेत. ते बदलल्याने विद्यमान टिप्पणी बदलत नाहीत. नाव या वापरकर्त्यासाठी आणि संगणकासाठी स्थानिक आहे; सेटिंग्ज प्रोफाइल आणि निर्यात केलेल्या प्रोफाइल फाइल्समध्ये ते नाही. तुम्ही Lumenark Hub कनेक्ट केल्यास, इतर तेथे हे नाव पाहतात.
collaboration-name-title = नवीन टिप्पणीसाठी नाव
collaboration-save-name = नाव जतन करा
collaboration-reset-os-name = OS नावावर रीसेट करा
collaboration-reset-os-name-hint = या संगणकाच्या वापरकर्ता खात्याचे नाव पुन्हा वापरा
status-collaboration-name-os = नाव पुन्हा OS खाते नाव आहे
status-collaboration-name-saved = सहयोग नाव जतन केले आहे
collaboration-name-error-empty = अवैध टिप्पणी: टिप्पणी लेखक रिकामा असू शकत नाही
# { $max } is the raw Unicode-scalar limit from the core validation rule.
collaboration-name-error-too-long = अवैध टिप्पणी: टिप्पणी लेखक { $max } वर्णांपेक्षा जास्त असू शकत नाही
collaboration-name-error-control = अवैध टिप्पणी: टिप्पणी लेखकामध्ये असमर्थित नियंत्रण वर्ण आहे

# Shortcut settings. Action/category/context arguments are stable select keys.
# { $action } is a stable ShortcutAction key, never a translated label.
shortcut-action-name = { $action ->
    [undo] पूर्ववत करा
    [redo] पुन्हा करा
    [copy-adjustments] समायोजन प्रत करा
    [paste-adjustments] समायोजन पेस्ट करा
    [new-layer] नवीन लेयर
    [group-layers] लेयर्स गटबद्ध करा
    [ungroup-layers] लेयर्सचा गट सोडा
    [duplicate-layer] लेयर डुप्लिकेट करा
    [toggle-layer] लेयर दाखवा किंवा लपवा
    [brush-size-down] ब्रश आकार कमी करा
    [brush-size-up] ब्रश आकार वाढवा
    [previous-photo] मागील फोटो
    [next-photo] पुढील फोटो
    [show-before] आधी दाखवा
    [toggle-compare] आधी आणि नंतर तुलना करा
    [toggle-filmstrip] फिल्मस्ट्रिप
    [toggle-mask-overlay] मास्क ओव्हरले
    [toggle-focus-points] फोकस पॉइंट्स
    [show-camera-jpeg] कॅमेरा JPEG
    [toggle-focus-mode] फोकस मोड
    [toggle-second-window] दुसरी विंडो
    [tool-cursor] कर्सर टूल
    [tool-crop] क्रॉप टूल
    [tool-brush] ब्रश टूल
    [tool-dodge-burn] डोज आणि बर्न
    [tool-repair] दुरुस्ती टूल
    [tool-grey] न्यूट्रल राखाडी निवडा
    [show-grid] ग्रिड
    [show-loupe] लूप
    [compare-photos] दोन फोटो तुलना करा
    [select-all] सर्व फोटो निवडा
    [open-photo] फोटो उघडा
    [rating-0] रेटिंग: तारे नाहीत
    [rating-1] रेटिंग: 1 तारा
    [rating-2] रेटिंग: 2 तारे
    [rating-3] रेटिंग: 3 तारे
    [rating-4] रेटिंग: 4 तारे
    [rating-5] रेटिंग: 5 तारे
    [flag-pick] ध्वज: पसंद
    [flag-reject] ध्वज: नापसंत
    [flag-none] ध्वज: नाही
    [label-red] लेबल: लाल
    [label-orange] लेबल: केशरी
    [label-yellow] लेबल: पिवळा
    [label-green] लेबल: हिरवा
    [label-blue] लेबल: निळा
    [label-purple] लेबल: जांभळा
    [label-magenta] लेबल: मॅजेंटा
    [capture] कॅमेऱ्याने फोटो घ्या
    [delete] हटवा (लेयर, दुरुस्ती किंवा फोटो)
    [cancel] रद्द करा किंवा बंद करा
    [import] फोटो आयात करा
    [export] फोटो निर्यात करा
   *[settings] सेटिंग्ज
}
# { $category } is a stable ShortcutCategory key, never a translated label.
shortcut-category-name = { $category ->
    [general] सामान्य
    [library] लायब्ररी
    [rating-flags-labels] रेटिंग, ध्वज आणि लेबल
    [edit] संपादित करा
    [tools] टूल्स
    [layers] लेयर्स
   *[view] पहा
}
# { $context } is a stable shortcut-context key.
shortcut-context = { $context ->
    [library] लायब्ररीमध्ये
    [develop] डेव्हलप मध्ये
   *[everywhere] { "" }
}
shortcut-search = शोधा
shortcut-reset-all = सर्व रीसेट करा
shortcut-export-hint = दुसऱ्या संगणकासाठी शॉर्टकट फाइल म्हणून जतन करा
shortcut-same-key-hint = समान की लायब्ररी आणि डेव्हलप मध्ये वेगवेगळ्या गोष्टी करू शकते.
shortcut-nothing-found = काही आढळले नाही
shortcut-press-key = की दाबा…
shortcut-no-key = की नाही
shortcut-no-binding = काहीही नाही
shortcut-choose-key-hint = दुसरी की निवडण्यासाठी क्लिक करा
# { $names } is rendered on demand from neutral actions by complete list messages.
shortcut-conflict-also-used = { $names } साठी देखील वापरले
# { $binding } is a technical key token; { $names } is a freshly rendered list.
shortcut-conflict-description = { $binding } आधीच { $names } साठी वापरले आहे.
# { $names } is rendered on demand from neutral actions by complete list messages.
shortcut-conflict-take-hint = नंतर { $names } साठी की नाही
# { $action } is the freshly rendered action label.
shortcut-conflict-take = “{ $action }” साठी वापरा
shortcut-choose-another-key = दुसरी की निवडा
# One quoted action name; { $name } is freshly rendered, not cached.
shortcut-list-one = “{ $name }”
# Two quoted action names; both values are freshly rendered, not cached.
shortcut-list-two = “{ $first }” आणि “{ $second }”
# A complete recursive list message; { $rest } is rendered on demand, not cached.
shortcut-list-many = “{ $first }” आणि { $rest }
shortcut-file-filter = कीबोर्ड शॉर्टकट
# { $path } is the raw export destination.
status-shortcuts-exported = { $path } वर निर्यात केले
error-shortcuts-export = शॉर्टकट निर्यात करता आले नाहीत: { $technical-details }
status-shortcuts-imported = शॉर्टकट आयात केले
error-shortcuts-import = शॉर्टकट आयात करता आले नाहीत: { $technical-details }

# Screen colors on the Settings Color page. Color-space names (sRGB, Display
# P3, Adobe RGB), ICC file names, physical screen names, and screen IDs are
# raw technical values and never translated. { $kind } is a stable app-side key.
settings-screen-colors-automatic = स्वयंचलित
settings-screen-colors-hint = तुमची स्क्रीन दाखवू शकते ते रंग
settings-screen-colors-profile-button = प्रोफाइल…
settings-screen-colors-profile-hint = कॅलिब्रेटेड स्क्रीनचे प्रोफाइल वापरा (ICC फाइल)
settings-screen-colors-each-screen = प्रत्येक स्क्रीनची स्वतःची निवड आहे. दुसऱ्यासाठी, आधी तेथे Lumenark ची विंडो हलवा.
settings-screen-colors-note = { $kind ->
    [from-display-p3] macOS तुमच्या प्रत्येक स्क्रीनसाठी रंग रूपांतरित करते, त्यामुळे निवडण्यासाठी काही नाही. ते ते Display P3 मध्ये मिळवते, ज्यात sRGB पेक्षा अधिक रंग आहेत.
    [from-srgb-macos] macOS तुमच्या प्रत्येक स्क्रीनसाठी रंग रूपांतरित करते, त्यामुळे निवडण्यासाठी काही नाही.
    [from-srgb] या स्क्रीनसाठी HDR किंवा स्वयंचलित रंग व्यवस्थापन चालू आहे, त्यामुळे Windows रंग रूपांतरित करते. दोन्ही बंद असताना तुमची स्वतःची निवड पुन्हा वापरली जाते.
    [own-choice] ही तुमची स्वतःची निवड आहे, सिस्टममध्ये काय सेट केले आहे ते काहीही असो.
    [probably-from-srgb] तुमचे डेस्कटॉप स्क्रीनसाठी रंग रूपांतरित करते आणि sRGB ची अपेक्षा करते. तुमचे तसे करत नाही हे तुम्हाला माहीत असल्याशिवाय दुसरे काही निवडू नका.
    [no-profile] सिस्टममध्ये या स्क्रीनसाठी कोणतेही रंग प्रोफाइल सेट नाही, त्यामुळे sRGB वापरले जाते.
    [unusable] सिस्टममध्ये सेट केलेले रंग प्रोफाइल वापरता येत नाही, त्यामुळे sRGB वापरले जाते.
   *[system-profile] सिस्टममध्ये या स्क्रीनसाठी सेट केलेले रंग प्रोफाइल वापरले जाते.
}

# High dynamic range of a window. "HDR", "nits", "DisplayHDR 600", and version
# numbers are technical tokens. { $kind } is a stable app-side key; { $peak }
# is the raw base-10 brightness in nits; { $headroom } is pre-rounded by the
# app to preserve the legacy display exactly.
screens-hdr-button-name = HDR
screens-hdr-show-highlights = पांढऱ्यापेक्षा उजळ हायलाइट्स दाखवा
screens-hdr-problem = { $kind ->
    [no-brighter] ही स्क्रीन पांढऱ्यापेक्षा उजळ काहीही दाखवत नाही.
    [off-windows] या स्क्रीनला HDR नाही, किंवा ते Windows च्या सेटिंग्जमध्ये, System > Display अंतर्गत बंद आहे.
    [needs-wayland] Linux वर याला Wayland सह डेस्कटॉपची आवश्यकता आहे, उदाहरणार्थ GNOME 48 किंवा KDE Plasma 6.3 आणि नंतरचे.
    [desktop-unsupported] तुमचे डेस्कटॉप याला समर्थित करत नाही. याला GNOME 48 किंवा KDE Plasma 6.3 आणि नंतरचे आवश्यक आहे.
    [driver-too-old] या स्क्रीनसाठी HDR बंद आहे, किंवा ग्राफिक्स कार्डचा ड्राइव्हर खूप जुना आहे. याला Mesa 25.1 आणि नंतरचे, किंवा NVIDIA कडून अलीकडील आवश्यक आहे.
   *[off-system] सिस्टमच्या सेटिंग्जमध्ये, Displays अंतर्गत HDR बंद आहे, किंवा स्क्रीनला नाही.
}
screens-hdr-peak-label = स्क्रीनचे सर्वात उजळ हायलाइट्स
screens-hdr-peak-unknown = अज्ञात
screens-hdr-peak-nits = { $peak } nits
screens-hdr-peak-hint = तुमचे डेस्कटॉप हे सांगत नाही. ते स्क्रीनच्या तांत्रिक डेटामध्ये आहे, उदाहरणार्थ DisplayHDR 600 साठी 600.
screens-hdr-headroom-note = हायलाइट्स पांढऱ्यापेक्षा { $headroom } पट उजळ आहेत. सॉफ्ट प्रूफ, थंबनेल आणि सामान्य स्क्रीन्ससाठी फाइल्सना उजळ हायलाइट्स नाहीत.

# The color profile of a screen. { $technical-details } is the raw, untranslated
# diagnostic of the image or operating-system library.
error-screen-color-profile = स्क्रीनचा रंग प्रोफाइल वापरता येत नाही: { $technical-details }

# The screen of the second window. Screen names, connectors, and pixel sizes
# are raw values; the app owns only their presentation. { $screen } is the raw
# label of a screen, { $name } and { $connector } its raw name and connector,
# and { $width }/{ $height } raw pixel counts without locale grouping.
screens-second-screen-desktop = डेस्कटॉप जिथे ठेवतो तेथे
screens-second-screen-missing = { $screen }, कनेक्टलेले नाही
screens-second-screen-label = { $name } ({ $connector })
screens-second-screen-size = { $screen }, { $width } × { $height }
screens-second-screen-hint = उघडल्यावर विंडो ही स्क्रीन भरते
status-second-screen-disconnected = दुसऱ्या विंडोची स्क्रीन डिस्कनेक्ट झाली होती

# The second window. The button label reuses library-second-window and the
# empty canvas reuses develop-no-photo-open. The product name in the titles is
# not translated; { $filename } is the raw file name of the open photo, and
# { $technical-details } a raw, untranslated diagnostic. The dash in the titles
# is an en dash with a space on each side, as before.
screens-second-window-button-hint = दुसऱ्या स्क्रीनसाठी विंडोमध्ये फोटो दाखवा
screens-second-window-title-photo = { $filename } – Lumenark
screens-second-window-title-no-photo = दुसरी विंडो – Lumenark
error-second-window-update = दुसरी विंडो अपडेट करता आली नाही: { $technical-details }
screens-second-window-full-screen-hint = फ्रेमशिवाय
screens-second-window-full-screen = पूर्ण स्क्रीन
screens-second-window-leave-full-screen = पूर्ण स्क्रीन सोडा

# Pen pressure and the Settings Pen page. { $use } is a stable PressureUse
# key; the services crate keeps only its neutral English name, and the app
# maps the key to this message at its boundary. Device and tablet names stay
# raw.
pen-pressure-use = { $use ->
    [nothing] काहीही नाही
    [size] आकार
    [strength] ताकद
   *[both] आकार आणि ताकद
}
pen-pressure-use-hint = पेन अधिक जोराने दाबल्यावर काय बदलते. पूर्ण झालेले स्ट्रोक्स जसे आहेत तसेच राहतात.
pen-settings-brush-title = ब्रश
pen-settings-pressure-changes = प्रेशर बदल
pen-settings-feel = अनुभव
pen-settings-feel-soft = मऊ
pen-settings-feel-firm = घट्ट
pen-settings-feel-hint = तुम्हाला किती जोराने दाबावे लागते. मध्यासाठी डबल-क्लिक करा.
pen-settings-smallest-size = सर्वात लहान आकार
pen-settings-smallest-size-hint = खूप हलक्या प्रेशरने ब्रशचा आकार
pen-settings-smallest-size-disabled = प्रेशर आकार बदलत नाही
pen-settings-smallest-strength = सर्वात कमी ताकद
pen-settings-smallest-strength-hint = खूप हलक्या प्रेशरने ब्रशची ताकद
pen-settings-smallest-strength-disabled = प्रेशर ताकद बदलत नाही
pen-settings-smooth-strokes = स्मूथ स्ट्रोक्स
pen-settings-smooth-strokes-hint = थरथरणारा हात सम करतो. रेषा नंतर पेनचे अनुसरण करते.
pen-settings-try-title = पेन वापरून पहा
pen-settings-second-window-title = दुसरी विंडो
pen-settings-touch-title = टच
pen-settings-fingers-move = बोटे फोटो हलवतात आणि झूम करतात
pen-settings-fingers-move-hint = अन्यथा, ते पेंट करतात. पेन वापरले जात असताना तळहाता दुर्लक्षित केला जातो.
pen-settings-found-tablets-title = आढळलेले टॅबलेट
pen-settings-tablet-keys-title = टॅबलेटच्या की आणि डायल

# The tablets and the current pen state. { $platform } is a stable key:
# windows, macos, or other. Device names are raw. { $capabilities } is a
# stable key of the reported capability set, in the fixed order pressure,
# tilt, eraser. { $button } is a stable PenButton key. The held-button
# messages are complete, so Rust never joins translated fragments; there are
# at most three buttons.
pen-no-tablets-help = { $platform ->
    [windows] टॅबलेट आढळले नाहीत. Windows वर पेन माउससारखे कार्य करतात; प्रेशरला टॅबलेट ड्राइव्हरमध्ये "Windows Ink" आवश्यक आहे.
    [macos] टॅबलेट आढळले नाहीत. macOS वर, Lumenark अद्याप पेन वाचू शकत नाही; ते माउससारखे कार्य करतात.
   *[other] टॅबलेट आढळले नाहीत. Wayland वर, डेस्कटॉपने टॅबलेट प्रोटोकॉल समर्थित केला पाहिजे. X11 वर, पेन माउससारखे कार्य करतात. डेस्कटॉप त्याच्या सेटिंग्जमध्ये टॅबलेट दाखवत नसल्यास, ड्राइव्हर पेन माउस म्हणून सादर करू शकतो.
}
pen-device-capabilities = { $capabilities ->
    [none] कोणतीही क्षमता नोंदवली नाही
    [pressure] प्रेशर
    [tilt] टिल्ट
    [eraser] इरेझर
    [pressure-tilt] प्रेशर, टिल्ट
    [pressure-eraser] प्रेशर, इरेझर
    [tilt-eraser] टिल्ट, इरेझर
   *[pressure-tilt-eraser] प्रेशर, टिल्ट, इरेझर
}
pen-now-label = आत्ता पेन:
pen-now-away = दूर
pen-now-tip = टोक
pen-now-eraser = इरेझर
pen-button-name = { $button ->
    [tip] टोक
    [lower] खालचे बटन
   *[upper] वरचे बटन
}
pen-now-buttons-one = ({ $first })
pen-now-buttons-two = ({ $first }, { $second })
pen-now-buttons-three = ({ $first }, { $second }, { $third })

# The field to try the pen. { $percent } is pre-formatted in Rust to preserve
# the legacy display exactly, without locale grouping. { $platform } is a
# stable key: windows, macos, or other.
pen-trial-draw-here = येथे काढा. फोटो बदलत नाही.
pen-trial-clear = साफ करा
pen-trial-pressure = प्रेशर { $percent } %
pen-trial-no-pressure = प्रेशर आढळले नाही
pen-no-pressure-help = { $platform ->
    [windows] हे माउस होते, किंवा प्रेशरशिवाय पेन. पेनसाठी, टॅबलेट ड्राइव्हरच्या सेटिंग्जमध्ये "Windows Ink" चालू करा.
    [macos] macOS वर, Lumenark अद्याप पेनचे प्रेशर वाचू शकत नाही.
   *[other] हे माउस होते, किंवा प्रेशरशिवाय पेन. Lumenark Wayland वर प्रेशर वाचते, अद्याप X11 वर नाही. डेस्कटॉप त्याच्या सेटिंग्जमध्ये टॅबलेट दाखवत नसल्यास, ड्राइव्हर पेन माउस म्हणून सादर करू शकतो.
}

# The tablet toolbar of the second window. { $tools } is a stable TabletTools
# key. The repair, undo, redo, and full-screen hints reuse
# develop-tool-repair-help, library-undo, library-redo, and
# screens-second-window-full-screen (same concept and exact English).
pen-tablet-tools = { $tools ->
    [with-pen] तेथे पेन वापरले जाते तेव्हा
    [always] नेहमीच
   *[never] कधीही नाही
}
pen-tablet-move-photo-hint = फोटो हलवा
pen-tablet-brush-hint = लेयरचा मास्क पेंट करा
pen-tablet-erase-hint = मास्कमधून इरेझ करा
pen-tablet-slider-size = आकार
pen-tablet-slider-strength = ताकद
pen-tablet-mask-hint = निवडलेल्या लेयरचा मास्क लाल रंगवा

# The second-window settings on the Pen page. Screen names stay raw.
pen-second-window-description = समान फोटो दाखवते, स्क्रीनसह टॅबलेटसाठी किंवा इतर कोणत्याहीसाठी. डेस्कटॉपने मुख्य स्क्रीन विस्तारित केली पाहिजे, मिरर नाही.
pen-second-window-screen = स्क्रीन
pen-second-window-tools = टूल्स
pen-second-window-tools-hint = दुसऱ्या विंडोमध्ये ब्रश, इरेझर आणि दुरुस्ती
pen-second-window-side-label = टूल्सची बाजू
pen-second-window-side-left = डावीकडे
pen-second-window-side-right = उजवीकडे
pen-second-window-open-with-app = स्क्रीन कनेक्टलेली असल्यास अॅपसह उघडा
pen-second-window-open-with-app-disabled = आधी स्क्रीन निवडा
pen-second-window-show-pen = मुख्य विंडोमध्ये देखील पेन दाखवा
pen-second-window-main-follows = मुख्य विंडो फोटोंचा समान भाग दाखवते
pen-second-window-main-follows-hint = दुसऱ्या विंडोमध्ये झूमिंग आणि हलवणे मुख्यमध्ये देखील तेच करते
pen-second-window-close = दुसरी विंडो बंद करा
pen-second-window-open = दुसरी विंडो उघडा

# The keys and dials of a tablet. Tablet names are raw and stay the
# serialization keys; only their display labels are app-owned. { $use } is a
# stable DialUse key. { $platform } is a stable key: linux or other. { $kind }
# is a stable DialKind key: dial, ring, or strip. { $number } is pre-formatted
# in Rust to preserve the legacy display exactly.
pen-dial-use = { $use ->
    [nothing] काहीही नाही
    [brush-size] ब्रश आकार
    [brush-strength] ब्रश ताकद
    [zoom] झूम
    [photos] पुढील आणि मागील फोटो
   *[history] पुन्हा करा आणि पूर्ववत करा
}
pen-no-keys-help = { $platform ->
    [linux] डेस्कटॉप कोणतीही की किंवा डायल नोंदवत नाही. ते Wayland वर ज्ञात टॅबलेटसाठी असे करते, जोपर्यंत त्यांच्या सेटिंग्जमध्ये दुसरा वापर नाही. ड्राइव्हर त्यांच्यासाठी कीबोर्ड शॉर्टकट पाठवल्यास, ड्राइव्हरमध्ये हे निवडा, आणि येथे ते शोधा किंवा बदला:
   *[other] या सिस्टमवर, टॅबलेटचा ड्राइव्हर त्याच्या की आणि डायलसाठी कीबोर्ड शॉर्टकट पाठवतो. ड्राइव्हरमध्ये हे निवडा, आणि येथे ते शोधा किंवा बदला:
}
pen-tablet-keys-shortcuts-button = शॉर्टकट…
pen-tablet-keys-hint = येथे शोधण्यासाठी की दाबा किंवा डायल फिरवा. दरम्यान, ते दुसरे काही करत नाहीत.
pen-tablet-fallback-name = टॅबलेट
pen-dial-kind-name = { $kind ->
    [dial] डायल
    [ring] रिंग
   *[strip] स्ट्रिप
}
pen-dial-kind-name-numbered = { $kind ->
    [dial] डायल { $number }
    [ring] रिंग { $number }
   *[strip] स्ट्रिप { $number }
}
pen-key-name = की { $number }
pen-key-action-nothing = काहीही नाही

# AI capabilities and provider settings. Display keys are stable app-side
# values and are deliberately different from routing/serde keys. Product names,
# endpoints, model names, and provider origins remain raw values.
ai-capability-name = { $capability ->
    [denoise] डीनोइज
    [sharpen] शार्पन
    [super-resolution] सुपर रिझोल्यूशन
    [subject-masking] विषय मास्किंग
    [sky-masking] आकाश मास्किंग
    [background-masking] पार्श्वभूमी मास्किंग
    [auto-tagging] ऑटो-टॅगिंग
    [culling-assist] कलिंग असिस्ट
    [content-aware-remove] कंटेंट-अवेअर रिमूव्ह
    [natural-language-edit] नैसर्गिक भाषा संपादन
   *[other] { $capability }
}
ai-feature-suggest-keywords = कीवर्ड्स सुचवा
ai-provider-choice = { $provider ->
    [ollama-local] Ollama सह
    [mistral-cloud] Mistral AI सह ☁
    [claude-cloud] Anthropic Claude सह ☁
    [openai-compatible] दुसऱ्या सर्वरासह (OpenAI-compatible) ☁
   *[other] { $provider }
}
ai-provider-off = बंद
ai-settings-empty-hint = सुचवलेले कीवर्ड्स लायब्ररीमध्ये “Suggest keywords” सह जोडले जातात.
ai-introduction-ollama = Ollama हा मुक्त अॅप आहे जो तुमच्या संगणकावर AI मॉडेल्स चालवतो. ollama.com वरून ते स्थापित करा, आणि नंतर फोटो पाहू शकणारे मॉडेल, जसे llava.
ai-introduction-mistral = तुम्हाला फ्रान्समधील कंपनी Mistral AI वर खाते, आणि console.mistral.ai वरून API की आवश्यक आहे. Mistral AI प्रत्येक फोटोंसाठी तुम्हाला शुल्क आकारू शकते.
ai-introduction-anthropic = तुम्हाला USA मधील कंपनी Anthropic वर खाते, आणि platform.claude.com वरून API की आवश्यक आहे. Anthropic प्रत्येक फोटोंसाठी तुम्हाला शुल्क आकारते. मॉडेल claude-haiku-5-5 डीफॉल्टपेक्षा खूप कमी खर्च करते.
ai-introduction-openai-compatible = OpenAI आणि अनेक इतर प्रदाते, आणि LM Studio सारखे तुमच्या स्वतःच्या संगणकासाठी प्रोग्राम देखील. बहुतेक प्रदात्यांना API की आवश्यक आहे आणि प्रत्येक फोटोंसाठी तुम्हाला शुल्क आकारतात.
ai-settings-address = पत्ता
ai-settings-model = मॉडेल
ai-settings-endpoint-hint = जसे https://api.openai.com/v1
ai-settings-model-hint = फोटो पाहू शकणारे मॉडेल
ai-permission-local = फोटो या संगणकावर राहतात.
ai-permission-remote = ☁ फोटो { $server } ला पाठवले जातात
ai-permission-explanation = फक्त तुम्ही कीवर्ड्ससाठी विचारता तेव्हा, किंवा तुम्ही खाली परवानगी देता तो सहाय्यक. ते स्थान आणि इतर मेटाडेटाशिवाय कमी केलेल्या प्रती आहेत. प्रदाता ते किती वेळ ठेवतो ते ठरवतो.
ai-permission-allow = तेथे फोटो पाठवण्याची परवानगी द्या
ai-permission-assistants = सहाय्यक देखील तेथे फोटो पाठवू शकतात
ai-permission-assistants-hint = तुम्ही Assistants अंतर्गत कनेक्ट केलेल्या सहाय्यकांसाठी. ते फोटो निवडतात, आणि प्रदाता प्रत्येकासाठी तुम्हाला शुल्क आकारू शकतो
ai-api-key-label = API की
ai-api-key-temporary = ✔ Lumenark बंद करेपर्यंत ठेवले
ai-api-key-keychain = ✔ या संगणकाच्या कीचेनमध्ये
ai-api-key-remove = की काढा
ai-api-key-save = की जतन करा
ai-check-connection = कनेक्शन तपासा
ai-check-no-photo-hint = फोटो पाठवत नाही
# Complete health presentation. App-owned health prose is selected by stable
# keys; raw fallback diagnostics, model names, statuses, and installed-model
# lists remain named raw values. The healthy branch owns the check and space.
ai-check-health = { $works-kind ->
    [healthy] { "✔ " }
   *[unavailable] { "" }
}{ $health-kind ->
    [ready] मॉडेल { $model } वापरण्यासाठी तयार
    [reachable-unknown] { $provider } पर्यंत पोहोचता येते, पण ते { $model } आहे का ते सांगत नाही
    [model-missing] { $provider } कडे मॉडेल { $model } नाही
    [model-cannot-see] मॉडेल { $model } फोटो पाहू शकत नाही
    [ollama-status] Ollama ने स्थिती { $status } परत केली
    [ollama-missing] Ollama कडे मॉडेल { $model } नाही. यासह स्थापित करा: ollama pull { $model }{"\u000A"}स्थापित मॉडेल्स: { $installed-kind ->
        [none] काहीही नाही
       *[present] { $installed }
    }
   *[raw] { $technical-details }
}
ai-choose-provider-first = आधी सेटिंग्जमध्ये कीवर्ड्स कसे सुचवायचे ते निवडा
ai-allow-photos-first = आधी सेटिंग्जमध्ये प्रदात्याला फोटो पाठवण्याची परवानगी द्या
ai-no-catalog-open = कोणताही कॅटलॉग उघडलेला नाही
# The problem is rendered from its own stable source on every rebuild.
ai-keywords-provider-error = कीवर्ड्स सुचवता येत नाहीत: { $problem-kind ->
    [none] { "" }
   *[present] { $problem }
}
ai-key-remove-failed = API की कीचेनमधून हटवता आली नाही: { $kind ->
    [missing] API की या संगणकावर नाही. ती सेटिंग्जमध्ये पुन्हा प्रविष्ट करा
    [locked] या संगणकाची कीचेन लॉक आहे किंवा उपलब्ध नाही
    [not-working] या संगणकाची कीचेन कार्य करत नाही
   *[raw] { $technical-details }
}
# Stable app-owned configuration and keychain failures.
ai-config-enter-address = आधी पत्ता प्रविष्ट करा
ai-config-invalid-address = हा पत्ता नाही
ai-config-invalid-endpoint = { $endpoint } हा पत्ता नाही
ai-config-enter-model = फोटो पाहू शकणाऱ्या मॉडेलचे नाव प्रविष्ट करा
ai-config-invalid-model = हे मॉडेलचे नाव नाही
ai-config-enter-api-key = आधी तुमची API की प्रविष्ट करा
ai-config-insecure-api-key-address = पत्ता https:// ने सुरू झाला पाहिजे, कारण अन्यथा इतर API की वाचू शकतात
ai-config-invalid-api-key-characters = API की मध्ये अवैध वर्ण आहेत
ai-config-provider-not-set-up = प्रदाता { $provider } सेट अप केला नाही
ai-keychain-missing = API की या संगणकावर नाही. ती सेटिंग्जमध्ये पुन्हा प्रविष्ट करा
ai-keychain-locked = या संगणकाची कीचेन लॉक आहे किंवा उपलब्ध नाही
ai-keychain-not-working = या संगणकाची कीचेन कार्य करत नाही
ai-keychain-raw = { $technical-details }
ai-error-no-photo = फोटो नाही
# Complete hosted/Ollama operation errors. App-owned wrappers are selected by
# stable operation keys. Provider/reqwest payloads stay raw technical details;
# optional-detail punctuation and all other wording belong to this message.
ai-operation-error = { $kind ->
    [timeout] { $server } ने वेळेवर उत्तर दिले नाही
    [unreachable] { $server } पर्यंत पोहोचता येत नाही. पत्ता आणि इंटरनेट कनेक्शन तपासा
    [too-much-data] { $server } ने खूप डेटा पाठवला
    [no-usable-answer] { $provider } ने वापरण्यायोग्य उत्तर पाठवले नाही
    [declined] { $provider } ने हा फोटो नाकारला
    [key-required] { $provider } ला API की आवश्यक आहे. ती सेटिंग्जमध्ये प्रविष्ट करा
    [key-rejected] { $provider } API की स्वीकारत नाही. ती सेटिंग्जमध्ये तपासा
    [no-credit] { $provider } वर तुमच्या खात्यात क्रेडिट नाही{ $detail-kind ->
        [none] { "" }
       *[present] { ": " }{ $technical-details }
    }
    [not-allowed] { $provider } तुमच्या API कीसह याला परवानगी देत नाही{ $detail-kind ->
        [none] { "" }
       *[present] { ": " }{ $technical-details }
    }
    [model-or-address-wrong] { $provider } कडे मॉडेल { $model } नाही, किंवा पत्ता चुकीचा आहे{ $detail-kind ->
        [none] { "" }
       *[present] { ": " }{ $technical-details }
    }
    [too-many-requests] { $provider } ला खूप विनंत्या मिळाल्या, किंवा तुमचे क्रेडिट संपले आहे{ $detail-kind ->
        [none] { "" }
       *[present] { ": " }{ $technical-details }
    }
    [moved] { $provider } हलवला आहे. सेटिंग्जमध्ये त्याचा नवीन पत्ता प्रविष्ट करा
    [server-problem] { $provider } ला सध्या समस्या आहे ({ $status }){ $detail-kind ->
        [none] { "" }
       *[present] { ": " }{ $technical-details }
    }
    [rejected-photo] { $provider } ने फोटो नाकारला ({ $status }){ $detail-kind ->
        [none] { "" }
       *[present] { ": " }{ $technical-details }
    }
    [ollama-health-unreachable] { $endpoint } वर Ollama पर्यंत पोहोचता येत नाही. ollama.com वरून ते स्थापित करा आणि सुरू करा
    [ollama-health-invalid-response] Ollama कडून अवैध प्रतिसाद: { $technical-details }
    [ollama-generate-unreachable] { $endpoint } वर Ollama पर्यंत पोहोचता आले नाही: { $technical-details }. `ollama serve` चालू आहे का?
    [ollama-model-missing] Ollama त्रुटी { $status }: { $technical-details }
    [ollama-provider-status] Ollama त्रुटी { $status }: { $technical-details }
    [ollama-invalid-json] Ollama कडून अवैध JSON: { $technical-details }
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
ai-error-unsupported-capability = प्रदाता '{ $provider }' क्षमता { $capability ->
    [denoise] डीनोइज
    [sharpen] शार्पन
    [super-resolution] सुपर रिझोल्यूशन
    [subject-masking] विषय मास्किंग
    [sky-masking] आकाश मास्किंग
    [background-masking] पार्श्वभूमी मास्किंग
    [auto-tagging] ऑटो-टॅगिंग
    [culling-assist] कलिंग असिस्ट
    [content-aware-remove] कंटेंट-अवेअर रिमूव्ह
    [natural-language-edit] नैसर्गिक भाषा संपादन
   *[other] { $capability }
} समर्थित करत नाही
ai-error-no-keywords = उत्तरात कीवर्ड्स नाहीत
ai-error-cancelled = क्रिया रद्द केली
ai-error-no-provider = क्षमता { $capability ->
    [denoise] डीनोइज
    [sharpen] शार्पन
    [super-resolution] सुपर रिझोल्यूशन
    [subject-masking] विषय मास्किंग
    [sky-masking] आकाश मास्किंग
    [background-masking] पार्श्वभूमी मास्किंग
    [auto-tagging] ऑटो-टॅगिंग
    [culling-assist] कलिंग असिस्ट
    [content-aware-remove] कंटेंट-अवेअर रिमूव्ह
    [natural-language-edit] नैसर्गिक भाषा संपादन
   *[other] { $capability }
} साठी प्रदाता नियुक्त केला नाही

# AI auto-tagging. The summary is one complete message: Rust supplies stable
# presence keys and numeric operands, never translated fragments or punctuation.
ai-keyword-wait = इतर फोटोंसाठी थांबा, किंवा कीवर्ड्स शोधणे थांबवा
ai-keyword-start = { $provider } सह { $count ->
    [one] { $count } फोटोंसाठी
   *[other] { $count } फोटोंसाठी
} कीवर्ड्स शोधत आहे…
ai-tag-summary = { $tagged-kind ->
    [zero] कीवर्ड्स जोडले नाहीत
   *[nonzero] { $tagged ->
        [one] { $tagged } फोटोंना
       *[other] { $tagged } फोटोंना
    } कीवर्ड्स जोडले
}{ $stopped-kind ->
    [stopped] , आणि सर्व { $total } पूर्ण होण्यापूर्वी थांबवले
   *[running] { "" }
}{ $problem-kind ->
    [none] { "" }
   *[present] . { $failed ->
        [one] { $failed } फोटो
       *[other] { $failed } फोटो
    } अयशस्वी: { $problem }
}
ai-keyword-progress-hint = { $provider } सह कीवर्ड्स शोधत आहे
ai-keyword-progress-count = { $total } पैकी { $done }
ai-keyword-cloud-provider = ☁ { $provider }
ai-keyword-cloud-hint = फोटो { $server } ला पाठवले जातात

# The assistant audit-log window. Known tool and outcome keys are app-owned;
# unknown tool names and detail payloads stay raw MCP/audit contract data.
assistant-log-window-title = सहाय्यकांनी केलेले बदल
assistant-log-description = या लायब्ररीमध्ये सहाय्यकांनी काय केले, नवीनतम पहिले. फोटोंचे संपादन डेव्हलप मध्ये पूर्ववत केले जाऊ शकते.
assistant-log-read-error = बदल वाचता आले नाहीत: { $technical-details }
assistant-log-empty = सहाय्यकांनी अद्याप काहीही बदलले नाही
assistant-log-only-last = फक्त शेवटचे { $count } दाखवले आहेत.
assistant-log-title = { $tool ->
    [rating] रेटिंग
    [color-label] रंग लेबल
    [flag] ध्वज
    [keywords] कीवर्ड्स
    [new-folder] नवीन फोल्डर
    [custom-fields] कस्टम फील्ड
    [preset] प्रीसेट
    [new-layer] नवीन लेयर
    [layer] लेयर
    [import-started] आयात सुरू झाली
    [import-stopped] आयात थांबवली
    [import-ended] आयात संपली
    [asked-for-keywords] कीवर्ड्ससाठी विचारले
    [ai-keywords] AI कीवर्ड्स
    [ai-denoise] AI नॉइज रिमूव्हल
    [server-settings] सर्वराच्या सेटिंग्ज
   *[other] { $tool }
}
assistant-log-title-value = { $tool ->
    [rating] रेटिंग: { $value }
    [color-label] रंग लेबल: { $value }
    [flag] ध्वज: { $value }
    [keywords] कीवर्ड्स: { $value }
    [new-folder] नवीन फोल्डर: { $value }
    [preset] प्रीसेट: { $value }
    [new-layer] नवीन लेयर: { $value }
    [layer] लेयर: { $value }
    [import-started] आयात सुरू झाली: { $value }
    [import-ended] आयात संपली: { $value }
    [asked-for-keywords] कीवर्ड्ससाठी विचारले: { $value }
    [ai-keywords] AI कीवर्ड्स: { $value }
    [ai-denoise] AI नॉइज रिमूव्हल: { $value }
   *[other] { $tool }: { $value }
}
assistant-log-outcome = { $outcome ->
    [started] अद्याप पूर्ण झाले नाही
    [partial] त्यातील फक्त भाग कार्य केला
    [error] अयशस्वी
    [rejected] नकारले, काही बदलले नाही
    [unknown] खंडित, त्याने काहीतरी बदलले असू शकते
   *[other] { $outcome }
}
assistant-log-photos-more = { $count ->
    [one] { $count } फोटो किंवा अधिक
   *[other] { $count } फोटो किंवा अधिक
}
assistant-log-show = दाखवा
assistant-log-show-hint = लायब्ररीमध्ये हे फोटो निवडा
assistant-log-disabled-import = आधी आयात किंवा तुलना पूर्ण करा
assistant-log-disabled-missing = लायब्ररीकडे हे फोटो आता नाहीत
assistant-log-no-photos = फोटो नाहीत
assistant-log-details = { $tool}{ "\u000A" }{ $detail }

# Lumenark Hub settings, connection, setup, and recovery. Raw server addresses,
# versions, computer names, dates, codes, and unstructured diagnostics stay raw
# named values. Stable select keys are app-side values, never English text.
hub-settings-title = Lumenark Hub
hub-settings-description = तुम्ही किंवा तुमच्या ओळखीचा कोणीतरी चालवलेले सर्वर, गॅलरी आणि सामायिक प्रकल्पांसाठी. Lumenark त्याशिवाय पूर्णपणे कार्य करते.
hub-settings-toggle = Lumenark Hub वापरा
hub-status-waiting = Hub ची वाट पाहत आहे…
hub-field-server = सर्वर
hub-field-port = पोर्ट
hub-address-https-hint = Lumenark HTTPS सह कनेक्ट होते. तुम्हाला माहीत नसल्यास पोर्ट रिकामे सोडा.
hub-button-connect = कनेक्ट करा
hub-setup-found = ✔ Hub { $version } आढळले. तुम्ही हा संगणक कसा कनेक्ट करू इच्छिता?
hub-setup-kind-first = Hub नवीन आहे
hub-setup-kind-add = माझाकडे दुसरा संगणक आहे
hub-setup-kind-join = मला आमंत्रित केले होते
hub-setup-kind-recover = मी माझे संगणक हरवले
hub-setup-desc-first = हा Hub चा पहिला संगणक बनतो. तुम्हाला रिकव्हरी कोड मिळतो जो तुम्ही सुरक्षित ठिकाणी ठेवला पाहिजे.
hub-setup-desc-add = आधीच कनेक्टलेल्या संगणकावर हे पृष्ठ उघडा, “Add a computer” निवडा, आणि येथे कोड प्रविष्ट करा. हा संगणक नंतर तुमचे सर्व हक्क मिळवतो.
hub-setup-desc-join = कोणीतरी त्यांच्या प्रकल्पासाठी दिलेला कोड प्रविष्ट करा. कोड एकदा, आणि 15 मिनिटांसाठी कार्य करतात.
hub-setup-desc-recover = तुमचा रिकव्हरी कोड प्रविष्ट करा. तुमचे इतर सर्व संगणक त्यांचा प्रवेश हरवतात. कोड फक्त एकदा कार्य करतो, आणि तुम्हाला नवीन मिळतो.
hub-field-recovery-code = रिकव्हरी कोड
hub-field-code = कोड
hub-field-computer-name = या संगणकाचे नाव
hub-field-your-name = तुमचे नाव
hub-field-your-name-hint = इतर ते पाहतात
hub-button-set-up = Hub सेट अप करा
hub-button-connect-computer = हा संगणक कनेक्ट करा
hub-button-join-project = प्रकल्पात सामील व्हा
hub-button-recover = प्रवेश पुनर्प्राप्त करा
hub-connected-server = सर्वर: { $server }
hub-button-change-server = बदला…
hub-status-connected = ✔ कनेक्टेड, आवृत्ती { $version }
hub-guest-description = हा Hub दुसऱ्याचा आहे. तुम्ही त्यांच्या प्रकल्पांमध्ये भाग घेऊ शकता, पण तुमचे स्वतःचे सामायिक करू शकत नाही किंवा गॅलरी प्रकाशित करू शकत नाही.
hub-computers-guest = प्रवेशासह तुमचे संगणक:
hub-computers-owner = प्रवेशासह संगणक:
hub-computer-since = { $date } पासून
hub-computer-this = हा संगणक
hub-warning-lost-code = तुमच्याकडे कार्य करणारा रिकव्हरी कोड नाही, कारण त्यासह Hub चे उत्तर हरवले होते. नवीन तयार करा, जेणेकरून तुम्ही तुमचा प्रवेश हरवणार नाही.
hub-button-add-computer = संगणक जोडा
hub-button-add-computer-hint = दुसऱ्या व्यक्तीसाठी, प्रकल्प सामायिक करा आणि तेथे त्यांना आमंत्रित करा
hub-button-new-recovery-code = नवीन रिकव्हरी कोड…
hub-button-new-recovery-code-hint = तुम्हाला तुमचा सापडत नसल्यास, किंवा दुसऱ्याने तो पाहिला असल्यास
hub-button-disconnect = हा संगणक डिस्कनेक्ट करा
hub-button-disconnect-local = Hub ला न सांगता डिस्कनेक्ट करा
hub-button-disconnect-local-hint = या संगणकावरून की हटवते. तुम्ही दुसऱ्यावर काढेपर्यंत Hub अद्याप संगणक सूचीबद्ध करतो
hub-pairing-code-label = दुसऱ्या संगणकावर हा कोड प्रविष्ट करा:
hub-pairing-code-expiry = तो एकदा, आणि { $minutes } अधिक मिनिटांसाठी कार्य करतो.
hub-pairing-code-warning = फक्त तुमच्या स्वतःच्या संगणकांसाठी: ज्याच्याकडे हा कोड आहे तो तुमचे सर्व हक्क मिळवतो.
hub-question-remove-title = “{ $name }” काढायचे?
hub-question-remove-text = तो लगेच Hub चा प्रवेश हरवतो. त्याचे फोटो आणि संपादन त्यावर राहतात.
hub-question-disconnect-title = हा संगणक डिस्कनेक्ट करायचा?
# The only-kind select owns the conditional sentence and its leading space.
hub-question-disconnect-text = हा संगणक Hub चा प्रवेश हरवतो. तुमचे फोटो आणि संपादन येथे राहतात.{ $only-kind ->
    [only] { " " }हा प्रवेशासह एकमेव संगणक आहे, त्यामुळे तुम्ही फक्त रिकव्हरी कोडसह परत मिळवू शकता.
   *[other] { "" }
}
hub-question-change-server-title = सर्वर बदलायचा?
hub-question-change-server-text = दुसऱ्याला स्वतःचे सेटअप आवश्यक आहे, आणि सामायिक प्रकल्प सिंक होणे थांबवतात. हा संगणक सध्याचा प्रवेश ठेवतो. तुम्हाला ते नको असल्यास, आधी ते डिस्कनेक्ट करा.
hub-question-new-recovery-code-title = नवीन रिकव्हरी कोड तयार करायचा?
hub-question-new-recovery-code-text = तुमच्याकडे आता असलेला लगेच कार्य करणे थांबवतो. सर्व संगणक त्यांचा प्रवेश ठेवतात.
hub-button-disconnect-confirm = डिस्कनेक्ट करा
hub-button-create-confirm = तयार करा
hub-recovery-code-title = तुमचा रिकव्हरी कोड जतन करा
hub-recovery-code-description = तुम्ही कधीही तुमचे सर्व संगणक हरवल्यास, हा कोड तुमच्या Hub वर परत जाण्याचा एकमेव मार्ग आहे. आधीचे आणखी कार्य करत नाहीत. तो पुन्हा दाखवला जात नाही, आणि Lumenark तो साठवत नाही.
hub-recovery-code-saved-toggle = मी कोड सुरक्षित ठिकाणी जतन केला
hub-button-done = पूर्ण
hub-status-disconnected = हा संगणक Hub पासून डिस्कनेक्टेड आहे
hub-status-disconnected-removal = डिस्कनेक्टेड. दुसऱ्यावर देखील यादीमधून हा संगणक काढा
hub-status-connected-success = हा संगणक Hub ला कनेक्टेड आहे
# Problem wrappers. The inner problem is rendered fresh from its own stable
# source on every display, never cached as a prelocalized fragment.
hub-problem-uncertain-setup = { $problem }. तरीही ते कार्य केले असू शकते, त्यामुळे पुन्हा प्रयत्न करा
hub-problem-name-not-saved = Hub ला तुमचे नाव मिळाले नाही. ते पुन्हा जतन करा. { $problem }
hub-problem-key-refused-access-lost = Hub या संगणकाची की आणखी स्वीकारत नाही. ते पुन्हा कनेक्ट करा. तुमचे फोटो आणि संपादन अद्याप येथे आहेत

# Structured HubError variants mapped at the app boundary. String payloads are
# classified by their production origin, never by matching English display
# text. Raw payloads stay technical details.
# kind is a stable AddressProblem key; server and host are raw values.
hub-error-address = { $kind ->
    [empty] सर्वराचा पत्ता प्रविष्ट करा
    [invalid] “{ $server }” सर्वराचा पत्ता नाही
    [has-credentials] पत्त्यात वापरकर्ता नाव किंवा पासवर्ड नसावा
    [has-extra] फक्त सर्वर प्रविष्ट करा, जसे { $host }, त्याच्या नंतरचे काय येते त्याशिवाय
    [needs-https] Lumenark फक्त HTTPS सह कनेक्ट होते, कारण अन्यथा नेटवर्कमधील इतर की वाचू शकतात. Hub ला प्रमाणपत्र आवश्यक आहे
    [invalid-port] पोर्ट 1 ते 65535 दरम्यान असावा
   *[other] { $kind }
}
# kind is a stable ConnectionProblem key; server is the raw origin.
hub-error-connection = { $kind ->
    [disconnected] { $server } ने कनेक्शन संपवले
    [certificate] हा संगणक { $server } च्या प्रमाणपत्रावर विश्वास ठेवत नाही. ऑपरेटिंग सिस्टममध्ये प्रमाणपत्र स्थापित करा, किंवा पत्ता तपासा
    [timeout] { $server } ने वेळेवर उत्तर दिले नाही
    [unreachable] { $server } पर्यंत पोहोचता येत नाही. पत्ता आणि कनेक्शन तपासा
   *[raw] { $technical-details }
}
hub-error-not-a-hub = { $server } वर Lumenark Hub नाही. पत्ता आणि पोर्ट तपासा
hub-error-hub-is-newer = हा Hub Lumenark च्या या आवृत्तीसाठी खूप नवा आहे. Lumenark अपडेट करा (Hub { $version })
hub-error-hub-is-older = हा Hub Lumenark च्या या आवृत्तीसाठी खूप जुना आहे. Hub अपडेट करा (Hub { $version })
hub-error-key-refused = Hub या संगणकाची की आणखी स्वीकारत नाही. ते पुन्हा कनेक्ट करा
hub-error-already-set-up = हा Hub आधीच सेट अप केला आहे. कनेक्ट केलेल्या एकावरून कोडसह हा संगणक जोडा
hub-error-invalid-code = कोड चुकीचा आहे, वापरला होता, किंवा कालबाह्य झाला आहे. नवीनसाठी विचारा
hub-error-not-allowed = तुम्हाला हे करण्याची परवानगी नाही. Hub च्या मालकाला विचारा
hub-error-needs-https = Hub HTTPS शिवाय कनेक्शन्स स्वीकारत नाही
hub-error-busy = Hub ला खूप विनंत्या मिळाल्या. { $seconds } सेकंदांत पुन्हा प्रयत्न करा
hub-error-not-found = Hub कडे हे आता नाही
hub-error-access-ended = या प्रकल्पाला तुमचा प्रवेश आता नाही
hub-error-not-ready = फाइल अद्याप Hub मध्ये नाही
hub-error-too-large = Hub या आकाराच्या फाइल्स स्वीकारत नाही
hub-error-refused = Hub हे करू शकला नाही: { $technical-details }
hub-error-hub = Hub ला समस्या आहे: { $technical-details }
hub-error-local = { $technical-details }

# App-owned Plugin window and effect chrome. Plugin manifest and parameter
# values are raw named arguments, never text for the catalog to translate.
plugin-settings-hint = प्लगइन इफेक्ट जोडतात, जे तुम्ही लेयर्स म्हणून वापरता. ते तुमच्या फाइल्स वाचू शकत नाहीत किंवा नेटवर्क वापरू शकत नाहीत.
plugin-install = स्थापित करा…
plugin-install-hint = .wasm फाइल निवडा
plugin-none-installed = कोणतेही प्लगइन स्थापित नाहीत.
# name is the raw file name; technical-details is the raw file diagnostic.
plugin-file-problem = { $name }: { $technical-details }
# name is the raw manifest name supplied by the plugin.
plugin-status-installed = प्लगइन “{ $name }” स्थापित केले
plugin-status-updated = प्लगइन “{ $name }” अपडेट केले
plugin-effect-menu = इफेक्ट
plugin-effect-menu-empty = इफेक्ट प्लगइनमधून येतात
# technical-details is the raw effect diagnostic, not a translated fragment.
plugin-effect-warning = हा इफेक्ट कार्य करत नाही: { $technical-details }. फोटो त्याशिवाय दाखवला जातो. फोटो निर्यात करण्यासाठी, हा लेयर लपवा.
# name and id are the raw saved effect name and plugin ID.
plugin-effect-missing = { $name } ({ $id })
plugin-error-change-effect = इफेक्ट बदलता आला नाही: { $technical-details }
plugin-enabled-hint = प्लगइन वापरता येतो का
plugin-remove-confirmation = या इफेक्टसह फोटो नंतर त्याशिवाय दाखवले जातात. लेयर लपवलेला असल्यासच ते निर्यात केले जाऊ शकतात.
plugin-remove-confirm = प्लगइन काढा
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
plugin-file-filter = प्लगइन
# The raw parameter name passes through unchanged; the slider owns the hint.
plugin-parameter-name = { $name }
# Unstructured app, OS, and task diagnostics remain verbatim technical details.
plugin-error-raw = { $technical-details }
# Structured PluginError kinds. The English text includes the legacy
# ServiceError::Plugin wrapper; payloads remain raw technical details.
plugin-error-not-a-plugin = प्लगइन वापरता येत नाही: हे Lumenark साठी प्लगइन नाही
plugin-error-manifest = प्लगइन वापरता येत नाही: प्लगइनचे वर्णन चुकीचे आहे: { $technical-details }
plugin-error-too-new = प्लगइन वापरता येत नाही: प्लगइनला Lumenark ची नवीन आवृत्ती आवश्यक आहे
plugin-error-access = प्लगइन वापरता येत नाही: प्लगइनला Lumenark परवानगी देत नाही अशा कशाचा तरी प्रवेश हवा आहे: { $technical-details }
plugin-error-incomplete = प्लगइन वापरता येत नाही: प्लगइन अपूर्ण आहे: { $technical-details }
plugin-error-damaged = प्लगइन वापरता येत नाही: प्लगइन खराब आहे: { $technical-details }
plugin-error-too-slow = प्लगइन वापरता येत नाही: प्लगइनला खूप वेळ लागला
plugin-error-stopped = प्लगइन वापरता येत नाही: प्लगइन त्रुटीसह थांबला: { $technical-details }
