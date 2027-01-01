# lumenark: tag = hi
# lumenark: autonym = हिन्दी
# lumenark: script = Deva
# lumenark: direction = ltr
# lumenark: origin = ai-assisted
# lumenark: review = unreviewed
# lumenark: technical = validated

# The main window title. The product name is not translated.
main-window-title = Lumenark

# The main window title of a development build, which uses its own catalog and
# settings. The suffix tells development builds apart.
main-window-title-development = Lumenark (डेवलपमेंट)

# The title of the app-owned startup error dialog. Native buttons and window
# chrome follow the operating system, not this catalog.
startup-error-title = Lumenark

# The message wrapper of the app-owned startup error dialog.
# { $technical-details } is the raw, untranslated diagnostic of the operating
# system or a library. It is identified as technical details and is never
# claimed as translated.
startup-error-description = Lumenark को बंद करना पड़ा: { $technical-details }

# Application shell and status foundation. Product names, credit names,
# license identifiers, URLs, paths, and raw diagnostics are not translated.
status-ready = तैयार
# { $technical-details } is why the graphics card cannot be used.
status-uses-cpu = धीमे CPU रेंडरर का उपयोग हो रहा है ({ $technical-details })
status-without-effect = प्रभाव “{ $name }” का उपयोग नहीं हो सकता: { $technical-details }
error-folder-open = फ़ोल्डर खोलने में विफल: { $technical-details }
status-with-technical-details = { $status } — { $technical-details }
app-version = संस्करण { $version }
settings-label = सेटिंग
shortcut-hint = { $action } ({ $shortcut })
menu-settings = सेटिंग…
menu-plugins = प्लगइन…
menu-galleries = गैलरी…
menu-shared-projects = साझा प्रोजेक्ट…
menu-import-history = आयात इतिहास…
menu-assistant-changes = सहायक द्वारा परिवर्तन…
menu-catalog-backup = कैटलॉग बैकअप…
menu-about = इसके बारे में…
menu-exit = बाहर निकलें
menu-tooltip = मेनू
module-library = लाइब्रेरी
module-develop = डेवलप
module-export = निर्यात
module-print = प्रिंट
module-export-hint-library = पहले निर्यात करने के लिए फ़ोटो चुनें
module-export-hint-photo = पहले एक फ़ोटो खोलें
about-title = Lumenark के बारे में
about-credits = श्रेय
about-license = लाइसेंस:
about-home-page = होम पेज
device-lost-saved = ग्राफ़िक्स कार्ड ने जवाब देना बंद कर दिया, और Lumenark को बंद होना होगा. आपके संपादन सहेजे गए हैं. कृपया Lumenark फिर से शुरू करें.
device-lost-unsaved = ग्राफ़िक्स कार्ड ने जवाब देना बंद कर दिया, और Lumenark को बंद होना होगा. आपके नवीनतम संपादन सहेजे नहीं जा सके. कृपया Lumenark फिर से शुरू करें.
exit-save-error = आपके नवीनतम संपादन सहेजे नहीं जा सके: { $technical-details }
status-photo-count = { $count ->
    [one] { $count } फ़ोटो
   *[other] { $count } फ़ोटो
}
status-video-opened = वीडियो डिफ़ॉल्ट प्लेयर में खुला है
error-video-play = वीडियो चलाने में विफल: { $technical-details }
error-thumbnail-create = थंबनेल बनाने में विफल: { $technical-details }
error-catalog-read = कैटलॉग पढ़ने में विफल: { $technical-details }
status-other-edits = { $author } ने भी इस फ़ोटो को संपादित किया. वे संपादन इतिहास में हैं
status-other-edits-assistant = एक सहायक ने भी इस फ़ोटो को संपादित किया. वे संपादन इतिहास में हैं
status-edits-saved-again = संपादन फिर से सहेजे गए
error-edits-save-retry = संपादन सहेजने में विफल, फिर कोशिश कर रहे हैं: { $technical-details }
status-shared-photo-read-only = आप इस साझा प्रोजेक्ट की फ़ोटो संपादित नहीं कर सकते. संपादित करने के लिए एक वर्चुअल कॉपी बनाएं
error-edits-read = संपादन पढ़ने में विफल: { $technical-details }
error-soft-proof = सॉफ्ट प्रूफ़ बंद है: { $technical-details }

# A damaged library. Paths and raw diagnostics are values.
recovery-checking = लाइब्रेरी जांची जा रही है…
recovery-repairing = लाइब्रेरी ठीक की जा रही है. इसमें कुछ मिनट लग सकते हैं…
recovery-replacing = लाइब्रेरी खोली जा रही है…
# { $kind } is a stable structured-kind key from BackupErrorInfo. The raw
# branch is an unstructured diagnostic and remains verbatim technical details.
# Every branch keeps the legacy "Details: " wrapper byte-identical.
recovery-reason = { $kind ->
    [restore-from-itself] Details: यह फ़ाइल खुद कैटलॉग है. एक बैकअप चुनें
    [backup-missing] Details: बैकअप गायब हो गया: { $path }
    [damaged-copy] Details: कॉपी मूल फ़ाइल से अलग है
    [catalog-unsupported-version] Details: कैटलॉग स्कीमा संस्करण { $found } समर्थित संस्करण { $supported } से नया है
    [catalog-not-found] Details: कैटलॉग पथ पर नहीं मिला: { $path }
    [catalog-in-use] Details: कैटलॉग उपयोग में है
    [catalog-damaged] Details: कैटलॉग क्षतिग्रस्त है: { $technical-details }
   *[raw] Details: { $technical-details }
}
recovery-damaged-title = आपकी लाइब्रेरी क्षतिग्रस्त है
recovery-damaged-text = आपकी लाइब्रेरी और संपादन वाली फ़ाइल का एक हिस्सा पढ़ा नहीं जा सकता. आपकी फ़ोटो प्रभावित नहीं हैं. Lumenark इसे ठीक करने की कोशिश कर सकता है, और क्षतिग्रस्त फ़ाइल को रखता है.
recovery-damaged-open = आप इसे ठीक किए बिना जारी रख सकते हैं, लेकिन फ़ोटो गायब हो सकती हैं, क्षति बढ़ सकती है, और अब आप जो बदलेंगे वह खो सकता है.
recovery-wait = इसे ठीक करने के लिए, आयात, निर्यात और अन्य कार्य समाप्त होने तक प्रतीक्षा करें.
recovery-repair = ठीक करने की कोशिश करें
recovery-show-backups = बैकअप दिखाएं…
recovery-not-now = अभी नहीं
recovery-close = Lumenark बंद करें
recovery-try-again = फिर कोशिश करें
recovery-incomplete-title = लाइब्रेरी केवल आंशिक रूप से ठीक की जा सकती है
recovery-saved-photos = { $count ->
    [one] { $count } फ़ोटो बचाई जा सकती है.
   *[other] { $count } फ़ोटो बचाई जा सकती हैं.
}
recovery-lost-photos = { $count ->
    [one] कम से कम { $count } फ़ोटो लाइब्रेरी से खो गई है. इसकी फ़ाइल प्रभावित नहीं है, और आप इसे फिर से आयात कर सकते हैं.
   *[other] कम से कम { $count } फ़ोटो लाइब्रेरी से खो गई हैं. उनकी फ़ाइलें प्रभावित नहीं हैं, और आप उन्हें फिर से आयात कर सकते हैं.
}
recovery-lost-edits = { $count ->
    [one] { $count } फ़ोटो पहले के संपादनों पर वापस जाती है, या इसके कोई संपादन नहीं हैं.
   *[other] { $count } फ़ोटो पहले के संपादनों पर वापस जाती हैं, या इनके कोई संपादन नहीं हैं.
}
recovery-lost-others = { $count ->
    [one] कम से कम { $count } अन्य प्रविष्टि खो गई है, जैसे इतिहास का एक चरण, एक फ़ोल्डर, या एक कीवर्ड.
   *[other] कम से कम { $count } अन्य प्रविष्टियां खो गई हैं, जैसे इतिहास के चरण, फ़ोल्डर, या कीवर्ड.
}
recovery-left-projects = साझा प्रोजेक्ट डिस्कनेक्ट कर दिए गए हैं, ताकि दूसरों के लिए कुछ भी न हटे. आप फिर से जुड़ सकते हैं.
recovery-lost-files = खोई हुई फ़ोटो की फ़ाइलें
recovery-copy-files = सूची कॉपी करें
recovery-backup = नवीनतम अच्छा बैकअप { $time } का है, जिसमें { $count ->
    [one] { $count } फ़ोटो है.
   *[other] { $count } फ़ोटो हैं.
}
recovery-no-backup = बैकअप फ़ोल्डर में कोई अच्छा बैकअप नहीं है.
recovery-kept = क्षतिग्रस्त फ़ाइल रखी जाती है, चाहे आप कुछ भी चुनें.
recovery-use-repaired = ठीक की गई लाइब्रेरी का उपयोग करें
recovery-restore = यह बैकअप पुनर्स्थापित करें
recovery-failed-title = लाइब्रेरी ठीक नहीं की जा सकती
recovery-empty = खाली लाइब्रेरी से शुरू करें…
recovery-empty-title = खाली लाइब्रेरी से शुरू करें?
recovery-empty-text = फ़ोटो वहीं रहती हैं, और आप उन्हें फिर से आयात कर सकते हैं. नई लाइब्रेरी में आपके संपादन, रेटिंग, फ़ोल्डर और कीवर्ड नहीं होंगे. क्षतिग्रस्त फ़ाइल रखी जाती है.
recovery-empty-accept = खाली शुरू करें
recovery-status-repaired = लाइब्रेरी ठीक हो गई है, और कोई नुकसान नहीं मिला. इसमें { $count ->
    [one] { $count } फ़ोटो है.
   *[other] { $count } फ़ोटो हैं.
} क्षतिग्रस्त फ़ाइल { $path } के रूप में रखी गई है
recovery-status-replaced = लाइब्रेरी तैयार है. क्षतिग्रस्त फ़ाइल { $path } के रूप में रखी गई है

# Settings window, language selector, and literals owned by settings/window.rs.
# Text inside child settings pages is migrated with those pages.
settings-window-title = सेटिंग
settings-page-general = सामान्य
settings-page-appearance = रूप-रंग
settings-page-import = आयात
settings-page-metadata = मेटाडेटा
settings-page-collaboration = सहयोग
settings-page-color = स्क्रीन और प्रिंट
settings-page-pen = पेन और टैबलेट
settings-page-export = निर्यात
settings-page-codecs = कोडेक

# Codec settings. Provider/library names and versions stay raw at call sites.
# Availability and operation use stable domain keys.
codec-availability = { $status ->
    [built-in] अंतर्निहित
    [installed] स्थापित
    [fallback] संगतता फ़ॉलबैक
    [not-offered] उपलब्ध नहीं
   *[missing] गायब
}
codec-operation = { $operation ->
    [opening] खोलना
   *[exporting] निर्यात करना
}
codec-provider-built-in = अंतर्निहित
codec-provider-original-file-copy = मूल फ़ाइल कॉपी
# { $provider } is a raw technical library name, never translated.
codec-provider-bundled = बंडल किया गया { $provider }
# This registry hint was historically the same bytes on every OS. Do not
# substitute the Library's intentionally OS-specific HEIC guidance.
codec-missing-heic-registry = HEIC फ़ोटो के लिए HEVC डिकोडर वाले libheif की आवश्यकता है. Fedora पर, RPM Fusion से libheif-freeworld स्थापित करें; Ubuntu और Debian पर, libheif1 और libheif-plugin-libde265. फिर ऐप फिर से शुरू करें
# Known non-missing capability details. Missing guidance reuses the shared
# LibraryMissingCodec messages and their stable MissingCodecKind mapping.
codec-detail = { $detail ->
    [always-available] हमेशा उपलब्ध
    [installed] स्थापित
    [jxl-installed] स्थापित. एनिमेशन, CMYK और स्पॉट रंग समर्थित नहीं हैं
    [avif-installed] स्थापित. 10-bit HDR निर्यात बंडल किए गए एन्कोडर का उपयोग करता है
    [avif-fallback] संगतता फ़ॉलबैक: कोई सिस्टम AV1 एन्कोडर नहीं मिला. 10-bit HDR निर्यात हमेशा बंडल किए गए एन्कोडर का उपयोग करता है
    [dng-copy] DNG निर्यात मूल फ़ाइल कॉपी करता है
    [not-offered] यह क्रिया उपलब्ध नहीं है
    [jxl-export-not-offered] JPEG XL निर्यात उपलब्ध नहीं है
    [heic-export-not-offered] HEIC निर्यात उपलब्ध नहीं है
    [raw-export-not-offered] RAW निर्यात उपलब्ध नहीं है; JPEG, PNG, TIFF, WebP, या AVIF में निर्यात करें
    [video-opening-not-offered] वीडियो फ़ोटो के पास रखे जाते हैं; अन्य प्रोग्राम उन्हें चलाते हैं
   *[video-export-not-offered] वीडियो निर्यात उपलब्ध नहीं है
}
codec-format-video = वीडियो
# The legacy English description contains literal backslash-n sequences, not
# newline characters. The Fluent string literals preserve those exact bytes.
codec-settings-description = JPEG, PNG, TIFF, और RAW फ़ोटो अंतर्निहित हैं. HEIC, AVIF, WebP, और JPEG XL इस कंप्यूटर पर स्थापित कोडेक लाइब्रेरी का उपयोग करते हैं, इसलिए क्या खुलता है यह इस पर निर्भर करता है कि क्या स्थापित है. Apple ProRAW का अपना JPEG XL डिकोडर Lumenark के अंदर है और इसे libjxl की आवश्यकता नहीं है. कोडेक स्थापित करने के बाद, Rescan दबाएं.
codec-settings-rescan = फिर से स्कैन करें
codec-settings-rescan-hint = कोडेक लाइब्रेरी फिर से लोड करें, उदाहरण के लिए एक स्थापित करने के बाद
codec-settings-rescan-status = कोडेक लाइब्रेरी फिर से स्कैन की गईं
codec-settings-format-header = फ़ॉर्मेट
codec-settings-operation-header = क्रिया
codec-settings-status-header = स्थिति
codec-settings-provider-header = प्रदाता और मार्गदर्शन
settings-page-backup = बैकअप
settings-page-ai = AI
settings-page-plugins = प्लगइन
settings-page-shortcuts = शॉर्टकट
settings-metadata-creator = निर्माता और कॉपीराइट
settings-metadata-custom-fields = कस्टम फ़ील्ड
settings-metadata-custom-templates = कस्टम फ़ील्ड के लिए टेम्पलेट
settings-metadata-sidecars = XMP साइडकार
settings-color-screen = स्क्रीन के रंग
settings-color-hdr = हाई डायनेमिक रेंज
settings-color-soft-proof = सॉफ्ट प्रूफ़
settings-export-defaults-hint = ये Export में वही विकल्प हैं. इनका उपयोग हर उस फ़ोटो के लिए होता है जो बिना प्रीसेट के निर्यात की जाती है.
language-title = भाषा
language-system-default = सिस्टम डिफ़ॉल्ट
catalog-label-source = { $autonym } · स्रोत
catalog-label-ai-draft = { $autonym } · AI ड्राफ़्ट
catalog-label-ai-assisted-reviewed = { $autonym } · AI-सहायता प्राप्त · समीक्षित
catalog-label-unreviewed = { $autonym } · असमीक्षित
catalog-label-reviewed = { $autonym } · समीक्षित
language-catalog-not-loaded = कैटलॉग “{ $requested }” लोड नहीं हो सका.
language-explicit-fallback = “{ $requested }” उपलब्ध नहीं है; { $active-name } ({ $active-tag }) का उपयोग हो रहा है.
language-explicit-matched = “{ $requested }” का मिलान { $active-name } ({ $active-tag }) से हुआ है.
language-system-fallback = कोई सिस्टम भाषा स्थापित कैटलॉग से मेल नहीं खाती; { $active-name } ({ $active-tag }) का उपयोग हो रहा है.
# The button opens the folder where users put language files.
language-open-folder = भाषा फ़ोल्डर खोलें
language-open-folder-hint = भाषा जोड़ने या सुधारने के लिए भाषा फ़ाइलें (.ftl) इस फ़ोल्डर में रखें, फिर भाषा फिर से चुनें
language-progress = { $total } में से { $translated } पाठ अनुवादित हैं. बाकी के लिए अंग्रेज़ी का उपयोग होता है.
# { $file } is the name of a language file, and { $technical-details } the untranslated reason.
language-file-broken = “{ $file }” का उपयोग नहीं हो सकता: { $technical-details }
language-file-says-english = “{ $file }” अभी भी कहता है कि यह अंग्रेज़ी है. इसके शीर्ष पर “# lumenark:” से शुरू होने वाली पंक्तियां बदलें
language-file-right-to-left = “{ $file }” का उपयोग नहीं हो सकता: Lumenark अभी दाएं से बाएं पाठ नहीं दिखा सकता
language-file-outdated = { $count ->
    [one] “{ $file }” में { $count } पाठ है जो Lumenark के इस संस्करण से मेल नहीं खाता. इसके लिए अंग्रेज़ी का उपयोग होता है.
   *[other] “{ $file }” में { $count } पाठ हैं जो Lumenark के इस संस्करण से मेल नहीं खाते. उनके लिए अंग्रेज़ी का उपयोग होता है.
}
language-system-effective = प्रभावी भाषा: { $active-name } ({ $active-tag }).
settings-profiles-title = सेटिंग प्रोफ़ाइल
settings-profiles-description = सेटिंग के अलग-अलग सेट, उदाहरण के लिए घर और स्टूडियो के लिए.
settings-start-with = इसके साथ शुरू करें
settings-show-filmstrip = फ़ोटो के नीचे फ़िल्मस्ट्रिप दिखाएं
settings-read-ahead = अगली और पिछली फ़ोटो पहले से पढ़ें
settings-read-ahead-hint = वे तेज़ी से खुलती हैं, लेकिन 1 GB तक मेमोरी चाहिए
settings-histogram = हिस्टोग्राम
histogram-brightness = प्रकाश
settings-show-photo-map = स्थान वाली फ़ोटो के लिए नक्शा दिखाएं
settings-map-privacy = नक्शा OpenStreetMap से आता है, जो देख सकता है कि आप कौन सा क्षेत्र देख रहे हैं. नक्शे के बिना, Lumenark इससे संपर्क नहीं करता, और फिर भी निर्देशांक और स्थान दिखाता है.
settings-restore-panel-layout = पैनल लेआउट पुनर्स्थापित करें
settings-restore-panel-layout-hint = फ़ोटो के बगल वाले पैनल वापस उनकी पहली जगह पर रखें
status-panels-restored = पैनल अपनी पहली जगहों पर वापस हैं
settings-interface-title = इंटरफ़ेस
settings-reset-interface = इंटरफ़ेस रीसेट करें…
settings-reset-interface-hint = Lumenark पहली बार शुरू करने पर जैसा दिखता था, उस पर वापस जाएं
settings-reset-confirmation = यह थीम, पाठ का आकार, पैनल और उनके आकार, फ़िल्मस्ट्रिप, हिस्टोग्राम, थंबनेल का आकार, Lumenark क्या से शुरू होता है, और भाषा को सिस्टम डिफ़ॉल्ट पर रीसेट करता है. थीम के वे परिवर्तन जो आपने सहेजे नहीं, खो जाते हैं.
settings-reset-preserved = फ़ोटो, संपादन, सहेजी गई थीम, सेटिंग प्रोफ़ाइल, शॉर्टकट, और अन्य सभी सेटिंग बनी रहती हैं.
settings-reset-confirm = रीसेट करें
dialog-cancel = रद्द करें
status-interface-reset = इंटरफ़ेस वैसा ही दिखता है जैसा पहली बार था
settings-import-description = जब आप फ़ोटो आयात करते हैं तो क्या सुझाया जाता है. आप इसे हर बार बदल सकते हैं.
settings-import-photos = फ़ोटो आयात करें
settings-new-raw = नई RAW फ़ोटो
settings-sharpen-new-raw = शार्पनिंग और शोर कम करने के साथ शुरू करें
settings-sharpen-new-raw-hint = कैमरे अपनी JPEG फ़ोटो के साथ भी ऐसा ही करते हैं. शोर कम करना ISO मान पर निर्भर करता है. जो फ़ोटो पहले से लाइब्रेरी में हैं वे नहीं बदलतीं.
settings-correct-lens-new-raw = सुधारे गए लेंस के साथ शुरू करें
settings-correct-lens-new-raw-hint = लेंस डेटाबेस, या कैमरे ने फ़ोटो में जो संग्रहीत किया है उसका उपयोग करता है. जो फ़ोटो पहले से लाइब्रेरी में हैं वे नहीं बदलतीं.
settings-watched-folder = देखा जाने वाला फ़ोल्डर
settings-files = फ़ाइलें
settings-tethered-sessions = टेदर्ड सत्र

# Settings profiles. Profile names, setting names, paths, and missing-item
# diagnostics are values, not translated fragments.
profile-save-as-menu = प्रोफ़ाइल के रूप में सहेजें…
profile-none = कोई नहीं
profile-selected-changed = { $name } (बदला गया)
profile-no-profiles = अभी तक कोई प्रोफ़ाइल नहीं
profile-save-as = इस रूप में सहेजें…
profile-save-as-hint = सभी सेटिंग और पैनल का लेआउट एक नाम के तहत सहेजें
profile-import = आयात…
profile-import-hint = फ़ाइल से एक प्रोफ़ाइल जोड़ें, और उसका उपयोग करें
profile-undo-switch = स्विच वापस लें
profile-undo-switch-hint = वे सेटिंग वापस पाएं जो आपके पास पहले थीं
profile-always-start = हमेशा इस प्रोफ़ाइल के साथ शुरू करें
profile-always-start-hint = सेटिंग के परिवर्तन तभी रखे जाते हैं जब आप प्रोफ़ाइल अपडेट करते हैं
profile-name-hint = नाम
profile-rename = नाम बदलें
profile-rename-menu = नाम बदलें…
profile-replace = बदलें
profile-save = सहेजें
status-profile-previous-restored = पिछली सेटिंग वापस हैं
status-profile-renamed = प्रोफ़ाइल का नाम “{ $name }” किया गया
status-profile-deleted = प्रोफ़ाइल “{ $name }” हटाई गई
status-profile-start-with = Lumenark प्रोफ़ाइल “{ $name }” के साथ शुरू होता है
status-profile-start-last = Lumenark अंतिम सेटिंग के साथ शुरू होता है
error-profile-use = प्रोफ़ाइल उपयोग करने में विफल: { $technical-details }
profile-rejected-settings = Lumenark का यह संस्करण उपयोग नहीं कर सकता: { $names }
error-profile-save = प्रोफ़ाइल सहेजने में विफल: { $technical-details }
status-profile-applied = “{ $name }” की सेटिंग उपयोग हो रही हैं
status-profile-saved = प्रोफ़ाइल “{ $name }” सहेजी गई
error-profiles-save = प्रोफ़ाइल सहेजने में विफल: { $technical-details }
status-profile-exported = { $path } पर निर्यात किया गया
error-profile-export = प्रोफ़ाइल निर्यात करने में विफल: { $technical-details }
error-profile-import = प्रोफ़ाइल आयात करने में विफल: { $technical-details }
status-profile-imported = प्रोफ़ाइल “{ $name }” आयात की गई
profile-import-missing-header = इस कंप्यूटर पर नहीं है, इसलिए आपकी अपनी सेटिंग बनी रहती है:
# Settings-profile import missing-path problems. { $kind } is the stable
# MissingPathKind key selecting the branch; { $path } is the raw user path,
# never translated. Each branch renders "{label}: { $path }" byte-identical
# to the previous services Display format.
profile-import-missing-path = { $kind ->
    [screen-profile] स्क्रीन का रंग प्रोफ़ाइल: { $path }
    [soft-proof-profile] सॉफ्ट प्रूफ़िंग के लिए प्रोफ़ाइल: { $path }
    [export-color-profile] निर्यात के लिए रंग प्रोफ़ाइल: { $path }
    [export-folder] निर्यात के लिए फ़ोल्डर: { $path }
    [import-folder] आयात के लिए फ़ोल्डर: { $path }
    [watched-folder] देखा जाने वाला फ़ोल्डर: { $path }
    [watched-destination] देखे जाने वाले फ़ोल्डर की फ़ोटो के लिए फ़ोल्डर: { $path }
    [tether-folder] टेदरिंग के लिए फ़ोल्डर: { $path }
   *[profile-import-missing-path-raw] { $path }
}
profile-update = अपडेट करें
profile-update-hint = वर्तमान सेटिंग “{ $name }” में सहेजें
profile-update-disabled-hint = सेटिंग प्रोफ़ाइल जैसी ही हैं
profile-more = और
profile-export-menu = निर्यात…
profile-export-hint = इसे दूसरे कंप्यूटर के लिए फ़ाइल के रूप में सहेजें. इसमें आपके निर्माता और कॉपीराइट पाठ, और फ़ोल्डर के नाम हैं, लेकिन बैकअप की सेटिंग नहीं
profile-delete = हटाएं
profile-delete-hint = वर्तमान सेटिंग जैसी हैं वैसी ही रहती हैं
profile-file-filter = सेटिंग प्रोफ़ाइल

# Common black-point, soft-proof, and watermark controls. ICC/RGB/CMYK and
# "version 4" are technical tokens. Enum keys are stable app-side values.
settings-black-point-compensation = ब्लैक पॉइंट क्षतिपूर्ति
settings-black-point-compensation-hint = छायाओं को थोड़ा हल्का करता है, क्योंकि कोई प्रिंट स्क्रीन जितना गहरा नहीं होता. इसके बिना, बहुत गहरी छायाओं में विवरण खो जाते हैं. नए प्रोफ़ाइल की परसेप्चुअल टेबल (संस्करण 4) हमेशा ऐसा करती हैं.
settings-soft-proof-enabled = फ़ोटो को वैसा दिखाएं जैसा प्रिंट होने पर दिखेगा
settings-soft-proof-no-profile = प्रोफ़ाइल: कोई प्रोफ़ाइल नहीं
settings-soft-proof-profile = प्रोफ़ाइल: { $file-name }
settings-soft-proof-profile-hint = प्रिंटर और कागज़ का ICC प्रोफ़ाइल, RGB या CMYK के लिए
file-filter-color-profiles = रंग प्रोफ़ाइल
settings-soft-proof-intent = इंटेंट
rendering-intent = { $intent ->
   *[perceptual] परसेप्चुअल
    [relative-colorimetric] रिलेटिव कलरिमेट्रिक
}
settings-gamut-warning = गैमट चेतावनी
settings-gamut-warning-hint = उन रंगों को हाइलाइट करें जिन्हें प्रिंटर दोहरा नहीं सकता.
settings-watermark-enabled = निर्यात पर वॉटरमार्क
settings-watermark-enabled-hint = हर निर्यात पर लागू. प्रोजेक्ट वॉटरमार्क इसे ओवरराइड करता है.
settings-watermark-text = पाठ
settings-watermark-position = स्थिति
settings-watermark-size = आकार
settings-watermark-size-value = चौड़ाई का { $scale }
settings-watermark-opacity = अपारदर्शिता
settings-watermark-color = रंग
watermark-position = { $position ->
   *[top-center] ऊपर केंद्र
    [top-left] ऊपर बाएं
    [top-right] ऊपर दाएं
    [center-left] केंद्र बाएं
    [center] केंद्र
    [center-right] केंद्र दाएं
    [bottom-left] नीचे बाएं
    [bottom-center] नीचे केंद्र
    [bottom-right] नीचे दाएं
}
watermark-color = { $color ->
   *[white] सफ़ेद
    [black] काला
}

# Assistant and before/after compare feedback. Zero uses a separate complete
# message because English plural rules have no numeric zero category.
status-assistant-changed-library = एक सहायक ने लाइब्रेरी बदली
status-assistant-changed = { $count ->
    [one] एक सहायक ने एक फ़ोटो बदली
   *[other] एक सहायक ने { $count } फ़ोटो बदलीं
}
status-assistant-edited-photo = { $author } ने इस फ़ोटो को संपादित किया. आप इसे वापस ले सकते हैं
status-assistant-edited-photo-default = एक सहायक ने इस फ़ोटो को संपादित किया. आप इसे वापस ले सकते हैं
error-assistant-read-edits = कहीं और किए गए संपादन पढ़ने में विफल: { $technical-details }
error-edited-elsewhere = फ़ोटो को कहीं और उसी समय संपादित किया गया था
settings-assistants-title = सहायक
settings-assistants-description = MCP वाले सहायक, जैसे Claude, फ़ोटो आयात कर सकते हैं, आपकी लाइब्रेरी खोज सकते हैं, और फ़ोटो को रेट और संपादित कर सकते हैं. यह Lumenark खुला होने पर भी काम करता है.
settings-assistants-allow-changes = परिवर्तन की अनुमति दें
settings-assistants-allow-changes-hint = सहायक कभी भी फ़ोटो हटा नहीं सकते या मूल फ़ाइलें नहीं बदल सकते
settings-assistants-install-instructions = इसे अपने सहायक की MCP सेटिंग में जोड़ें, और इसे फिर से शुरू करें:
action-copy = कॉपी करें
status-assistant-settings-copied = आपके सहायक के लिए सेटिंग कॉपी की गईं
settings-assistants-privacy = सहायक जो देखते हैं उसे अपने प्रदाता को भेज सकते हैं, फ़ोटो के प्रीव्यू भी.
settings-assistants-show-changes-hint = इस लाइब्रेरी में सहायकों ने क्या किया
settings-assistants-show-changes = परिवर्तन दिखाएं…
status-compare-on = पहले/बाद की तुलना चालू — डिवाइडर खींचें
status-compare-off = पहले/बाद की तुलना बंद

# Opening photos and reports. Paths, filenames, preset names, author/field
# names, and raw diagnostics are values. Report keys are stable app values.
file-filter-photos = फ़ोटो
error-open-photo = फ़ोटो खोलने में विफल: { $technical-details }
status-opening-photo = { $path } खोल रहे हैं…
status-needs-original = इसके लिए मूल चाहिए, जो दूसरे कंप्यूटर पर है और यहां अभी नहीं है
error-open-image = छवि खोलने में विफल: { $technical-details }
status-photo-loaded = लोड किया गया: { $filename } ({ $width }x{ $height })
status-photo-loaded-foreign-edits = लोड किया गया: { $filename } ({ $width }x{ $height }). बाहरी संपादन मिले: { $fields }. समर्थित वैश्विक फ़ील्ड संगत होने पर आयात की जाती हैं
opening-report-title = { $report-kind ->
   *[develop] { $filename } के लिए डेवलप संगतता
    [combined] { $filename } के लिए आयात रिपोर्ट
    [comments] { $filename } के लिए टिप्पणी आयात समस्याएं
}
status-project-preset-applied = प्रोजेक्ट प्रीसेट "{ $preset-name }" लागू किया गया
error-open-compare-photo = तुलना फ़ोटो खोलने में विफल: { $technical-details }
dialog-edits-save-confirm = आपके नवीनतम संपादन सहेजे नहीं जा सके: { $technical-details }{ "\u000A\u000A" }जारी रखें और उन्हें खो दें?
error-file-missing = फ़ाइल गायब है, या इसकी ड्राइव कनेक्ट नहीं है: { $path }
error-photo-missing = फ़ोटो गायब है, या इसकी ड्राइव कनेक्ट नहीं है
error-file-changed = आयात के बाद फ़ाइल को किसी अन्य प्रोग्राम ने बदला: { $path }
error-project-folder-not-found = प्रोजेक्ट “{ $project }” का डिस्क पर फ़ोल्डर नहीं मिला: { $path }. इसकी ड्राइव कनेक्ट करें, या प्रोजेक्ट सेटिंग में दूसरा फ़ोल्डर चुनें
error-image-not-in-catalog = फ़ोटो कैटलॉग में नहीं है: { $image }

# Structured service errors: file operations, backup, destination, camera, and
# import/job state. Paths, camera names, and version numbers are values.
error-backup-missing = बैकअप गायब हो गया: { $path }
error-restore-from-itself = यह फ़ाइल खुद कैटलॉग है. एक बैकअप चुनें
error-damaged-copy = कॉपी मूल फ़ाइल से अलग है
error-would-overwrite-original = मूल छवि ओवरराइट करने से इनकार: { $path }
error-destination-exists = गंतव्य फ़ाइल पहले से मौजूद है: { $path }
error-destination-required = कैमरा या मेमोरी कार्ड पर फ़ोटो को एक फ़ोल्डर में कॉपी करना होगा
error-folder-missing = यह फ़ोल्डर मौजूद नहीं है: { $path }
error-source-missing = स्रोत फ़ोल्डर गायब है, या इसकी ड्राइव कनेक्ट नहीं है: { $path }
error-destination-missing = गंतव्य फ़ोल्डर गायब है, या इसकी ड्राइव कनेक्ट नहीं है: { $path }
error-copy-changed = लाइब्रेरी में यह फ़ोटो है, लेकिन इसकी फ़ाइल गायब है या बदली गई थी: { $path }
error-camera-locked = कैमरा कोई फ़ोटो नहीं दिखा रहा. इसे अनलॉक करें, और अगर पूछे तो फ़ाइलों तक पहुंच की अनुमति दें
error-camera-in-use = कोई अन्य प्रोग्राम कैमरे का उपयोग कर रहा है. इसकी फ़ोटो दिखाने वाले प्रोग्राम बंद करें, फिर इसे फिर से कनेक्ट करें
error-camera-not-allowed = सिस्टम कैमरे तक पहुंच की अनुमति नहीं देता
error-camera-disconnected = कैमरे से कनेक्शन टूट गया
error-camera-missing = यह कैमरा कनेक्ट नहीं है: { $camera }. इसे कनेक्ट करें और चालू करें, फिर जारी रखें
error-photo-not-on-camera = फ़ोटो अब कैमरे पर नहीं है
error-job-missing = यह आयात अब मौजूद नहीं है
error-job-running = यह आयात पहले से चल रहा है
error-job-not-startable = यह आयात पूरा है
error-job-version = यह आयात ऐप के किसी अन्य संस्करण द्वारा संग्रहीत किया गया था (फ़ॉर्मेट { $version })

# Remaining structured service errors. Paths, preset/camera names, and
# pre-formatted numbers are values. { $technical-details } is the raw,
# untranslated diagnostic payload of a mixed variant; it is identified as
# technical details and is never claimed as translated.
error-still-shared = प्रोजेक्ट अभी भी साझा है
error-no-camera-jpeg = इस फ़ोटो में कैमरे का JPEG नहीं है
error-destination-on-camera = गंतव्य फ़ोल्डर कैमरे या मेमोरी कार्ड पर है
error-camera-not-watchable = केवल फ़ोल्डर देखे जा सकते हैं, कैमरे नहीं
error-relative-destination = गंतव्य फ़ोल्डर को पूरा पथ चाहिए
error-nested-rule = स्मार्ट फ़ोल्डर किसी अन्य स्मार्ट फ़ोल्डर पर आधारित नहीं हो सकता
error-no-repair-source = फ़ोटो का कोई अन्य हिस्सा इतना बड़ा नहीं है. छोटा आकार उपयोग करें
error-repair-not-found = मरम्मत अब मौजूद नहीं है
error-unknown-denoise-network = इस फ़ोटो का शोर ऐप के नए संस्करण से हटाया गया था
error-cancelled = रद्द किया गया
error-no-subject = वहां कोई विषय अलग नहीं दिखता. बॉक्स को इसके करीब खींचें, या ब्रश का उपयोग करें
error-no-people = यह फ़ोटो में नहीं मिला. लोगों का पर्याप्त बड़ा और दृश्यमान होना ज़रूरी है
error-no-faces = फ़ोटो में कोई चेहरा नहीं मिला. उनका पर्याप्त बड़ा और दृश्यमान होना ज़रूरी है
error-no-sky = इस फ़ोटो में कोई आकाश नहीं मिला. इसके बजाय ब्रश या ग्रेडिएंट का उपयोग करें
error-lens-profile-library-full = लेंस प्रोफ़ाइल लाइब्रेरी अपनी फ़ाइल या डिकोडेड-आकार सीमा तक पहुंच गई
error-no-lines = पर्याप्त स्पष्ट रेखाएं नहीं हैं. दीवारों या किनारों के साथ कुछ खींचें
error-nothing-to-group = समूह बनाने के लिए कोई परत नहीं
error-reimport-changed = पुन: आयात प्रीव्यू के बाद साइडकार या कैटलॉग स्थिति बदली: { $path }. फिर से प्रीव्यू करें
error-file-of-other-photo = यह फ़ाइल लाइब्रेरी की किसी अन्य फ़ोटो की है: { $path }
error-different-file = यह वही फ़ोटो नहीं है, क्योंकि इसकी सामग्री अलग है: { $path }
error-different-kind = एक RAW फ़ाइल और कोई अन्य फ़ॉर्मेट एक दूसरे की जगह नहीं ले सकते: { $path }
error-preset-missing = डेवलप प्रीसेट "{ $preset }" अब मौजूद नहीं है
error-camera-ambiguous = इस मॉडल के कई कैमरे कनेक्ट हैं: { $camera }. केवल सही वाला कनेक्ट करें
error-not-a-brush = मास्क घटक { $index } ब्रश नहीं है
error-mask-index-out-of-bounds = मास्क घटक सूचकांक { $index } सीमा से बाहर है
error-layer-not-found = परत नहीं मिली: { $layer }
error-not-a-group = परत { $layer } समूह नहीं है
error-merged-not-added = मर्ज की गई फ़ोटो सहेजी गई है, लेकिन लाइब्रेरी में जोड़ी नहीं जा सकी: { $technical-details } ({ $path })
error-camera-reported = कैमरे ने एक त्रुटि बताई: { $technical-details }
error-job-store = आयात की प्रगति संग्रहीत नहीं की जा सकी: { $technical-details }
error-job-damaged = इस आयात की फ़ाइल क्षतिग्रस्त है: { $technical-details }
error-network = AI नेटवर्क विफल रहा: { $technical-details }
# Layer-template file problems. problem-kind selects the branch; problem-index,
# problem-name-debug (Rust {:?} format), problem-version, problem-expected,
# mask-kind, mask-width, and mask-height are raw payloads; technical-details is
# the raw wrapped diagnostic. The wrapper prefix "The template file cannot be
# used: " matches the previous ServiceError Display. The problem() prefix
# "template {index} {name:?}: " is baked into each applicable branch,
# byte-identical to the previous flattened strings.
error-template-file = टेम्पलेट फ़ाइल का उपयोग नहीं हो सकता: { $problem-kind ->
    [no-templates-to-export] निर्यात करने के लिए कोई टेम्पलेट नहीं हैं
    [export-serialization] { $technical-details }
    [import-json-parse] { $technical-details }
    [import-deserialization] { $technical-details }
    [not-json-object] फ़ाइल JSON ऑब्जेक्ट नहीं है
    [no-valid-format] फ़ाइल में मान्य फ़ॉर्मेट नहीं है
    [wrong-file-kind] यह किसी अन्य प्रकार की फ़ाइल है
    [no-valid-version] फ़ाइल में मान्य संस्करण नहीं है
    [unsupported-version] असमर्थित लेयर-टेम्पलेट फ़ाइल संस्करण { $problem-version }; अपेक्षित { $problem-expected }
    [no-template-array] फ़ाइल में टेम्पलेट सरणी नहीं है
    [no-templates] फ़ाइल में कोई टेम्पलेट नहीं है
    [template-not-object] टेम्पलेट { $problem-index } JSON ऑब्जेक्ट नहीं है
    [template-unknown-fields] टेम्पलेट { $problem-index } में अज्ञात या गायब फ़ील्ड हैं
    [name-empty-or-whitespace] टेम्पलेट { $problem-index } { $problem-name-debug }: नाम खाली है या इसके आसपास रिक्त स्थान है
    [source-size-invalid] टेम्पलेट { $problem-index } { $problem-name-debug }: स्रोत आकार सीमित और धनात्मक होना चाहिए
    [mask-image] टेम्पलेट { $problem-index } { $problem-name-debug }: { $mask-kind ->
        [no-image] विषय मास्क में कोई छवि नहीं है
        [not-an-object] विषय मास्क छवि ऑब्जेक्ट नहीं है
        [no-valid-width] विषय मास्क में मान्य चौड़ाई नहीं है
        [no-valid-height] विषय मास्क में मान्य ऊंचाई नहीं है
        [invalid-dimensions] अमान्य विषय मास्क आयाम { $mask-width }×{ $mask-height }
        [no-valid-runs] विषय मास्क में मान्य रन नहीं हैं
        [incomplete-run] विषय मास्क में अधूरा रन है
        [invalid-value] विषय मास्क में अमान्य मान है
        [invalid-run-length] विषय मास्क में अमान्य रन लंबाई है
        [too-large] विषय मास्क बहुत बड़ा है
        [runs-dont-match-dimensions] विषय मास्क के रन उसके आयामों से मेल नहीं खाते
        [expanded-masks-too-large] विस्तारित मास्क बहुत बड़े हैं
        [expanded-masks-exceed-limit] विस्तारित विषय मास्क 64 MiB से अधिक हैं
       *[mask-image-raw] { $technical-details }
    }
    [edit-graph-parse] टेम्पलेट { $problem-index } { $problem-name-debug }: { $technical-details }
    [settings-outside-layers] टेम्पलेट { $problem-index } { $problem-name-debug }: संपादन ग्राफ़ में परत स्टैक के बाहर सेटिंग हैं
    [no-layers] टेम्पलेट { $problem-index } { $problem-name-debug }: टेम्पलेट में कोई परत नहीं है
    [layer-count-mismatch] टेम्पलेट { $problem-index } { $problem-name-debug }: परत की संख्या उसके संपादन ग्राफ़ से मेल नहीं खाती
    [edit-graph-validation] टेम्पलेट { $problem-index } { $problem-name-debug }: { $technical-details }
   *[template-file-raw] { $technical-details }
}
error-look-file = “{ $name }” का उपयोग नहीं हो सकता: { $technical-details }
error-lens-profile-file = “{ $name }” का उपयोग लेंस प्रोफ़ाइल के रूप में नहीं हो सकता: { $technical-details }
error-invalid-parameter = अमान्य पैरामीटर: { $technical-details }

# UI-displayed ImageError variants. Paths, format/operation names, and
# pre-formatted numbers are values. { $technical-details } is the raw,
# untranslated diagnostic payload of a mixed variant; it is identified as
# technical details and is never claimed as translated. Only variants with a
# verified mapper-routed UI display path are mapped; internal/log-only/MCP-only
# diagnostics keep the raw fallback. error-image-raw is displayed through the
# ServiceError::Merge delegation (MergeError::Image first-phase);
# ServiceError::Image does not display Raw directly today.
error-image-decode = { $path } पर छवि डिकोड करने में विफल: { $technical-details }
error-image-heif = { $path } खोलने में विफल: { $technical-details }
error-image-codec = { $path } पर { $format } { $operation } करने में विफल: { $technical-details }
error-image-unsupported-format = असमर्थित छवि फ़ॉर्मेट: { $format }
error-image-lens-correction = लेंस सुधार समर्थित संख्यात्मक सीमा से बाहर है
error-image-io = IO त्रुटि: { $technical-details }
error-image-invalid-dimensions = अमान्य छवि आयाम: { $width }x{ $height }
error-image-raw = RAW फ़ाइल { $path } पढ़ने में विफल: { $technical-details }

# UI-displayed MergeError variants. { $name } is the file name only, with the
# same file_name fallback as the previous Display (merge.rs:101-103), so the
# output stays byte-identical. { $technical-details } is the raw, untranslated
# diagnostic payload of a mixed variant. Only variants with a verified
# mapper-routed UI display path are mapped; Cancelled keeps the raw fallback
# because the app guard at merge_window.rs:210-212 discards the error when the
# same progress object is cancelled and shows library-status-merging-stopped
# instead. MergeError::Image delegates to the ImageError messages above.
error-merge-count = 2 से { $count } फ़ोटो में से चुनें
error-merge-not-raw = केवल RAW फ़ोटो मर्ज की जा सकती हैं. { $name } नहीं है
error-merge-other-camera = { $name } किसी अन्य कैमरे का है
error-merge-other-size = { $name } का आकार अलग है
error-merge-unknown-exposure = { $name } नहीं बताता कि यह कैसे एक्सपोज़ हुआ था
error-merge-other-scene = { $name } अन्य फ़ोटो से अलग कुछ दिखाता है
error-merge-same-exposure = फ़ोटो का एक्सपोज़र समान है
error-merge-other-focal-length = { $name } किसी अन्य फ़ोकल लंबाई से लिया गया था
error-merge-no-overlap = { $name } अन्य फ़ोटो से पर्याप्त ओवरलैप नहीं करता
error-merge-moved = फ़ोटो एक साथ फिट नहीं होतीं. कैमरा उनके बीच किसी दूसरी जगह चला गया होगा
error-merge-write = मर्ज की गई फ़ोटो सहेजी नहीं जा सकी: { $technical-details }

# UI-displayed CatalogError variants. { $path } and { $name } are raw values;
# { $found } and { $supported } are pre-formatted numbers; { $technical-details }
# is the raw, untranslated diagnostic payload of a mixed variant. Only variants
# with a verified mapper-routed UI display path are mapped; AlreadyExists,
# InUse, Io, and Audit keep the raw fallback. The five custom-metadata variants
# stay owned by the custom-metadata messages. CatalogError::Edits(CoreError)
# messages bake in the "Cannot read or write edits: " wrapper prefix.
error-catalog-database = डेटाबेस त्रुटि: { $technical-details }
error-catalog-not-found = कैटलॉग पथ पर नहीं मिला: { $path }
error-catalog-unsupported-version = कैटलॉग स्कीमा संस्करण { $found } समर्थित संस्करण { $supported } से नया है
error-catalog-name-exists = नाम { $name } पहले से यहां उपयोग में है
error-catalog-entry-not-found = फ़ोल्डर या कीवर्ड कैटलॉग में नहीं मिला
error-catalog-inside-itself = कुछ भी खुद में नहीं ले जाया जा सकता
error-catalog-smart-folder = स्मार्ट फ़ोल्डर में वे फ़ोटो होती हैं जो उसके नियम से मेल खाती हैं, और कुछ नहीं
error-catalog-project-nesting = प्रोजेक्ट शीर्ष स्तर पर रहना चाहिए, इसे फ़ोल्डर में नहीं ले जाया जा सकता
error-catalog-rule = स्मार्ट फ़ोल्डर का नियम पढ़ा या लिखा नहीं जा सकता: { $technical-details }
error-catalog-invalid-keyword = कीवर्ड को / के बिना नाम चाहिए
error-catalog-damaged = कैटलॉग क्षतिग्रस्त है: { $technical-details }
error-catalog-invalid-comment = अमान्य टिप्पणी: { $technical-details }
error-catalog-edits-serialization = संपादन पढ़े या लिखे नहीं जा सकते: सीरियलाइज़ेशन त्रुटि: { $technical-details }
error-catalog-edits-unsupported-edit-version = संपादन पढ़े या लिखे नहीं जा सकते: संपादन फ़ॉर्मेट संस्करण { $found } का उपयोग करते हैं, लेकिन यह ऐप { $supported } तक समर्थित करता है
error-catalog-edits-unsupported-capture-time-version = संपादन पढ़े या लिखे नहीं जा सकते: कैप्चर-समय विवरण संस्करण { $found } का उपयोग करते हैं, लेकिन यह ऐप { $supported } समर्थित करता है
error-catalog-edits-invalid-capture-time-details = संपादन पढ़े या लिखे नहीं जा सकते: अमान्य कैप्चर-समय विवरण: { $technical-details }

# UI-displayed CoreError variants arriving through ServiceError::Template(CoreError).
# These messages bake in the "The template cannot be used: " wrapper prefix.
# Only Serialization and UnsupportedEditVersion have verified mapper-routed UI
# paths (layer_templates.rs:339, :429, :492); all other inner variants keep the
# raw fallback.
error-template-serialization = टेम्पलेट का उपयोग नहीं हो सकता: सीरियलाइज़ेशन त्रुटि: { $technical-details }
error-template-unsupported-edit-version = टेम्पलेट का उपयोग नहीं हो सकता: संपादन फ़ॉर्मेट संस्करण { $found } का उपयोग करते हैं, लेकिन यह ऐप { $supported } तक समर्थित करता है

# UI-displayed PeopleError variants. PeopleError has a single variant,
# Model(String): the outer structure maps here and { $technical-details } is
# the raw, untranslated payload string, identified as technical details and
# never claimed as translated. Only variants with a verified mapper-routed UI
# display path are mapped (develop/people_tool.rs:261,
# develop/repair_search.rs:332, develop/area_tools.rs:428,
# develop/layer_templates.rs:460, all via show_task_error); the services-side
# batch template path (develop/layer_template.rs:832-834) is log-only and
# stays raw.
error-people-model = फ़ोटो खोजने में विफल: { $technical-details }

# Enlargement and progress of prints. "Print" is the module that puts photos on
# pages, for a printer or a PDF file. Paths and printer names are values.
print-enlarge = AI से बड़ा करें
print-enlarge-hint = अपने प्रिंट से कम पिक्सेल वाली फ़ोटो को इस कंप्यूटर पर एक नेटवर्क से नए विवरण मिलते हैं, चौड़ाई का चार गुना तक. ग्राफ़िक्स कार्ड के साथ हर फ़ोटो के लिए सेकंड लगते हैं, और बिना इसके मिनट. प्रीव्यू इसे नहीं दिखाता
print-enlarge-count = { $count ->
    [one] { $count } फ़ोटो बड़ी करता है
   *[other] { $count } फ़ोटो बड़ी करता है
}
print-enlarge-none = सभी फ़ोटो में इस प्रिंट के लिए पर्याप्त पिक्सेल हैं
print-progress-photo = { $total } में से फ़ोटो { $current }
print-progress-photo-part = { $total } में से फ़ोटो { $current }, { $percent }%
print-progress-pages = पृष्ठ तैयार कर रहे हैं
print-cancel = रद्द करें
print-cancel-hint = प्रिंट या फ़ाइल लिखे बिना रोकें
# A button in the status bar. It stops preparing the current print.
print-stop = प्रिंटिंग रोकें
print-stopping = रोका जा रहा है…
status-print-saved = { $path } पर सहेजा गया
status-print-sent = { $printer } को भेजा गया
status-print-stopped = प्रिंटिंग रोक दी गई थी
error-print = प्रिंटिंग विफल: { $technical-details }
error-printer-list = प्रिंटर सूचीबद्ध करने में विफल: { $technical-details }
# The question when the app is closed while a print is prepared.
closing-print-title = एक प्रिंट अभी भी तैयार हो रहा है
closing-print-waiting = प्रिंट के बाद Lumenark बंद होता है
closing-print-hint = अगर आप अभी रोकते हैं, तो कुछ भी प्रिंट या सहेजा नहीं जाता.

# Backup, restore, add-on reports, and Backup-owned closing dialogs. Paths,
# filenames, backup/add-on names, timestamps, and diagnostics are raw values.
backup-window-title = कैटलॉग बैकअप
backup-content = बैकअप में आपकी लाइब्रेरी, सभी संपादन, प्रीसेट और सेटिंग होती हैं. आयात किए गए लुक, कैमरा और लेंस प्रोफ़ाइल, प्लगइन, और आपके चुने रंग प्रोफ़ाइल भी, लेकिन स्वयं फ़ोटो नहीं.
backup-file-filter-catalogs = कैटलॉग
# { $interval } is a stable BackupInterval key.
backup-interval-name = { $interval ->
    [always] हर बार
    [daily] दिन में एक बार
    [weekly] सप्ताह में एक बार
   *[never] कभी नहीं
}
backup-interval-hint = केवल अगर पिछले बैकअप के बाद कुछ बदला हो
# { $kind } is a stable BackupKind key.
backup-kind-name = { $kind ->
    [on-exit] बंद करते समय
    [manual] मैनुअल
    [before-restore] पुनर्स्थापित करने से पहले
   *[before-update] अपडेट से पहले
}
# { $kind } is a stable AddOnKind key.
backup-add-on-kind-name = { $kind ->
    [look] लुक
    [camera-profile] कैमरा प्रोफ़ाइल
   *[plugin] प्लगइन
}
# { $size } is the raw numeric readout, formatted before localization.
backup-size-kilobytes = { $size } KB
backup-size-megabytes = { $size } MB
backup-ask-when-closing = बंद करते समय पूछें
backup-ask-me = मुझसे पूछें
backup-and-keep = और रखें
backup-keep-hint = पुराने वाले हटा दिए जाते हैं, सिवाय उनके जो आप यहां बनाते हैं
backup-folder-button = फ़ोल्डर…
backup-folder-hint = किसी अन्य ड्राइव पर चुनें, अगर यह विफल हो जाए
backup-default-folder = डिफ़ॉल्ट
backup-back-up-now = अभी बैकअप लें
backup-no-backups = इस फ़ोल्डर में कोई बैकअप नहीं.
backup-restore-button = पुनर्स्थापित करें…
backup-restore-from-file = फ़ाइल से पुनर्स्थापित करें…
backup-restore-from-file-hint = उदाहरण के लिए किसी अन्य कंप्यूटर पर जाने के बाद
backup-restore-page-button = बैकअप पुनर्स्थापित करें…
backup-progress = कैटलॉग का बैकअप लिया जा रहा है…
backup-restoring-progress = कैटलॉग पुनर्स्थापित किया जा रहा है…
backup-update-progress = अपडेट होने से पहले लाइब्रेरी का बैकअप लिया जा रहा है…
backup-status-backed-up = { $path } पर बैकअप लिया गया
backup-status-updated = लाइब्रेरी इस संस्करण के लिए अपडेट की गई. बैकअप { $path } में है
backup-close-hub-recovery = Lumenark बंद करने से पहले Hub का रिकवरी कोड सहेजें
backup-catalog-restore-hint = जारी रखने के लिए बैकअप पुनर्स्थापित करें. क्षतिग्रस्त कैटलॉग रखा जाता है.
# Error messages use stable structured-kind keys. The raw branch is an
# unstructured diagnostic and remains verbatim technical details. Path,
# version, and diagnostic arguments are raw values, never translated prose.
backup-error-update = { $kind ->
    [restore-from-itself] यह फ़ाइल खुद कैटलॉग है. एक बैकअप चुनें
    [backup-missing] बैकअप गायब हो गया: { $path }
    [damaged-copy] कॉपी मूल फ़ाइल से अलग है
    [catalog-unsupported-version] कैटलॉग स्कीमा संस्करण { $found } समर्थित संस्करण { $supported } से नया है
    [catalog-not-found] कैटलॉग पथ पर नहीं मिला: { $path }
    [catalog-in-use] कैटलॉग उपयोग में है
    [catalog-damaged] कैटलॉग क्षतिग्रस्त है: { $technical-details }
   *[raw] { $technical-details }
}
backup-error-closing = { $kind ->
    [restore-from-itself] यह फ़ाइल खुद कैटलॉग है. एक बैकअप चुनें
    [backup-missing] बैकअप गायब हो गया: { $path }
    [damaged-copy] कॉपी मूल फ़ाइल से अलग है
    [catalog-unsupported-version] कैटलॉग स्कीमा संस्करण { $found } समर्थित संस्करण { $supported } से नया है
    [catalog-not-found] कैटलॉग पथ पर नहीं मिला: { $path }
    [catalog-in-use] कैटलॉग उपयोग में है
    [catalog-damaged] कैटलॉग क्षतिग्रस्त है: { $technical-details }
   *[raw] { $technical-details }
}
backup-error-create = { $kind ->
    [restore-from-itself] कैटलॉग का बैकअप विफल: यह फ़ाइल खुद कैटलॉग है. एक बैकअप चुनें
    [backup-missing] कैटलॉग का बैकअप विफल: बैकअप गायब हो गया: { $path }
    [damaged-copy] कैटलॉग का बैकअप विफल: कॉपी मूल फ़ाइल से अलग है
    [catalog-unsupported-version] कैटलॉग का बैकअप विफल: कैटलॉग स्कीमा संस्करण { $found } समर्थित संस्करण { $supported } से नया है
    [catalog-not-found] कैटलॉग का बैकअप विफल: कैटलॉग पथ पर नहीं मिला: { $path }
    [catalog-in-use] कैटलॉग का बैकअप विफल: कैटलॉग उपयोग में है
    [catalog-damaged] कैटलॉग का बैकअप विफल: कैटलॉग क्षतिग्रस्त है: { $technical-details }
   *[raw] कैटलॉग का बैकअप विफल: { $technical-details }
}
backup-error-list = { $kind ->
    [restore-from-itself] बैकअप फ़ोल्डर पढ़ने में विफल: यह फ़ाइल खुद कैटलॉग है. एक बैकअप चुनें
    [backup-missing] बैकअप फ़ोल्डर पढ़ने में विफल: बैकअप गायब हो गया: { $path }
    [damaged-copy] बैकअप फ़ोल्डर पढ़ने में विफल: कॉपी मूल फ़ाइल से अलग है
    [catalog-unsupported-version] बैकअप फ़ोल्डर पढ़ने में विफल: कैटलॉग स्कीमा संस्करण { $found } समर्थित संस्करण { $supported } से नया है
    [catalog-not-found] बैकअप फ़ोल्डर पढ़ने में विफल: कैटलॉग पथ पर नहीं मिला: { $path }
    [catalog-in-use] बैकअप फ़ोल्डर पढ़ने में विफल: कैटलॉग उपयोग में है
    [catalog-damaged] बैकअप फ़ोल्डर पढ़ने में विफल: कैटलॉग क्षतिग्रस्त है: { $technical-details }
   *[raw] बैकअप फ़ोल्डर पढ़ने में विफल: { $technical-details }
}
backup-error-restore = { $kind ->
    [restore-from-itself] कैटलॉग पुनर्स्थापित नहीं हुआ: यह फ़ाइल खुद कैटलॉग है. एक बैकअप चुनें
    [backup-missing] कैटलॉग पुनर्स्थापित नहीं हुआ: बैकअप गायब हो गया: { $path }
    [damaged-copy] कैटलॉग पुनर्स्थापित नहीं हुआ: कॉपी मूल फ़ाइल से अलग है
    [catalog-unsupported-version] कैटलॉग पुनर्स्थापित नहीं हुआ: कैटलॉग स्कीमा संस्करण { $found } समर्थित संस्करण { $supported } से नया है
    [catalog-not-found] कैटलॉग पुनर्स्थापित नहीं हुआ: कैटलॉग पथ पर नहीं मिला: { $path }
    [catalog-in-use] कैटलॉग पुनर्स्थापित नहीं हुआ: कैटलॉग उपयोग में है
    [catalog-damaged] कैटलॉग पुनर्स्थापित नहीं हुआ: कैटलॉग क्षतिग्रस्त है: { $technical-details }
   *[raw] कैटलॉग पुनर्स्थापित नहीं हुआ: { $technical-details }
}
backup-catalog-open-status = { $kind ->
    [restore-from-itself] कैटलॉग उपलब्ध नहीं, संपादन सहेजे नहीं जाएंगे: यह फ़ाइल खुद कैटलॉग है. एक बैकअप चुनें
    [backup-missing] कैटलॉग उपलब्ध नहीं, संपादन सहेजे नहीं जाएंगे: बैकअप गायब हो गया: { $path }
    [damaged-copy] कैटलॉग उपलब्ध नहीं, संपादन सहेजे नहीं जाएंगे: कॉपी मूल फ़ाइल से अलग है
    [catalog-unsupported-version] कैटलॉग उपलब्ध नहीं, संपादन सहेजे नहीं जाएंगे: कैटलॉग स्कीमा संस्करण { $found } समर्थित संस्करण { $supported } से नया है
    [catalog-not-found] कैटलॉग उपलब्ध नहीं, संपादन सहेजे नहीं जाएंगे: कैटलॉग पथ पर नहीं मिला: { $path }
    [catalog-in-use] कैटलॉग उपलब्ध नहीं, संपादन सहेजे नहीं जाएंगे: कैटलॉग उपयोग में है
    [catalog-damaged] कैटलॉग उपलब्ध नहीं, संपादन सहेजे नहीं जाएंगे: कैटलॉग क्षतिग्रस्त है: { $technical-details }
   *[raw] कैटलॉग उपलब्ध नहीं, संपादन सहेजे नहीं जाएंगे: { $technical-details }
}
backup-catalog-open-problem = { $kind ->
    [restore-from-itself] कैटलॉग खोला नहीं जा सकता: यह फ़ाइल खुद कैटलॉग है. एक बैकअप चुनें
    [backup-missing] कैटलॉग खोला नहीं जा सकता: बैकअप गायब हो गया: { $path }
    [damaged-copy] कैटलॉग खोला नहीं जा सकता: कॉपी मूल फ़ाइल से अलग है
    [catalog-unsupported-version] कैटलॉग खोला नहीं जा सकता: कैटलॉग स्कीमा संस्करण { $found } समर्थित संस्करण { $supported } से नया है
    [catalog-not-found] कैटलॉग खोला नहीं जा सकता: कैटलॉग पथ पर नहीं मिला: { $path }
    [catalog-in-use] कैटलॉग खोला नहीं जा सकता: कैटलॉग उपयोग में है
    [catalog-damaged] कैटलॉग खोला नहीं जा सकता: कैटलॉग क्षतिग्रस्त है: { $technical-details }
   *[raw] कैटलॉग खोला नहीं जा सकता: { $technical-details }
}
closing-backup-question = बंद करने से पहले कैटलॉग का बैकअप लें?
closing-backup-accept = बैकअप लें और बंद करें
closing-backup-without = बैकअप के बिना बंद करें
closing-backup-failed-title = कैटलॉग का बैकअप नहीं लिया गया
closing-backup-close-anyway = फिर भी बंद करें
closing-export-title = फ़ोटो अभी भी निर्यात हो रही हैं
closing-export-waiting-current = वर्तमान फ़ोटो के बाद Lumenark बंद होता है
closing-export-waiting = निर्यात के बाद Lumenark बंद होता है
closing-export-hint = अगर आप अभी रोकते हैं, तो बाकी के साथ अगली बार जारी रख सकते हैं.
closing-work-finish = समाप्त करें, फिर बंद करें
closing-work-stop = रोकें और बंद करें
closing-work-cancel-hint = बंद न करें
updating-failed-title = लाइब्रेरी का बैकअप नहीं लिया गया
updating-warning = Lumenark के इस संस्करण को आपकी लाइब्रेरी अपडेट करनी होगी. इसके बाद पुराने संस्करण इसे खोल नहीं सकते, और बैकअप के बिना आप वापस नहीं जा सकते.
updating-continue = बैकअप के बिना अपडेट करें
updating-close = Lumenark बंद करें
# { $name } is a raw chosen filename; { $time } is a raw formatted timestamp.
backup-restore-file-question = { $name } पुनर्स्थापित करें?
backup-restore-list-question = { $time } का बैकअप पुनर्स्थापित करें?
backup-restore-question-text = लाइब्रेरी और सभी संपादन वापस वैसे हो जाते हैं जैसे तब थे. तब से हुए परिवर्तन खो जाते हैं, जब तक आप अभी बनाया गया बैकअप पुनर्स्थापित नहीं करते. फ़ोटो फ़ाइलें नहीं बदलतीं. आयात इतिहास साफ़ हो जाता है, उन आयातों का भी जो पूरे नहीं हुए.
backup-restore-accept = पुनर्स्थापित करें
backup-restore-with-settings = सेटिंग और प्रीसेट भी पुनर्स्थापित करें
backup-restore-with-settings-hint = गायब रंग प्रोफ़ाइल (ICC) भी जोड़ता है. बैकअप की सेटिंग जैसी हैं वैसी ही रहती हैं
backup-restore-missing-add-ons = गायब लुक, कैमरा प्रोफ़ाइल और प्लगइन हमेशा जोड़े जाते हैं.
# One complete message owns all restore-report punctuation and word order.
# Presence keys are stable: zero/nonzero, missing/other, and none/present.
# { $count } and { $added } are numeric plural operands. { $added } is only an
# aggregate count: these legacy aggregate branches do not claim per-kind counts.
# { $damaged } is a raw path; { $problem } is rendered from its own stable status.
backup-restore-summary = कैटलॉग पुनर्स्थापित, जिसमें { $count ->
    [one] { $count } फ़ोटो
   *[other] { $count } फ़ोटो
}{ $damaged-kind ->
    [zero] { "" }
   *[nonzero] . क्षतिग्रस्त { $damaged } के रूप में रखा गया है
}{ $settings-kind ->
    [missing] . बैकअप में कोई सेटिंग और प्रीसेट नहीं हैं
   *[other] { "" }
}{ $problem-kind ->
    [none] { "" }
   *[present] . { $problem }
}{ $added-kind ->
    [zero] { "" }
   *[nonzero] . जोड़े गए { $added ->
        [one] { $added } लुक, प्रोफ़ाइल, या प्लगइन
       *[other] { $added } लुक, प्रोफ़ाइल, या प्लगइन
    }
}
backup-settings-restore-failed = सेटिंग और प्रीसेट पुनर्स्थापित नहीं हुए: { $technical-details }
backup-add-ons-title = कुछ फ़ोटो अलग दिख सकती हैं
backup-add-ons-missing-label = फ़ोटो इनका उपयोग करती हैं, लेकिन ये इस कंप्यूटर पर नहीं हैं:
backup-add-ons-missing-help = Develop में “Looks” के तहत लुक और कैमरा प्रोफ़ाइल आयात करें, और सेटिंग में प्लगइन स्थापित करें. फ़ोटो अपने संपादन रखती हैं, और बाद में पहले जैसी दिखती हैं.
backup-add-ons-failed-label = ये बैकअप में क्षतिग्रस्त हैं, या सहेजी नहीं जा सकीं:
backup-add-ons-other-versions-label = ये प्लगइन किसी अन्य संस्करण में स्थापित हैं, जिसे रखा गया था:
backup-add-on-failure-look-list = लुक की सूची
backup-add-on-failure-plugin-disabled-list = बंद किए गए प्लगइन की सूची
# Raw names and freshly rendered stable failure descriptions use these complete
# list messages. The recursive `rest` value is never cached.
backup-add-on-list-one = { $name }
backup-add-on-list-two = { $first }, { $second }
backup-add-on-list-many = { $first }, { $rest }

# Shared with the parent Import session; integration keeps one copy of each.
# { $technical-details } is a raw, untranslated diagnostic, identified as
# technical details and never claimed as translated.
technical-details = तकनीकी विवरण: { $technical-details }

# One foreign develop field issue. { $property } and { $value } are raw,
# untranslated values. { $kind } is a stable app-side key. { $value-kind } is
# "zero" without a value and "nonzero" with one; the punctuation is in
# placeables so no quotation marks render literally.
develop-field-issue = { $property }: { $kind ->
    [invalid-value] अमान्य मान
    [out-of-range] समर्थित सीमा के बाहर
    [duplicate-property] डुप्लिकेट प्रॉपर्टी
    [unsupported-process-version] असमर्थित प्रोसेस संस्करण
    [missing-process-version] प्रोसेस संस्करण गायब है
    [conflicting-settings] विरोधाभासी सेटिंग
    [native-graph-present] मूल Lumenark संपादन ग्राफ़ को प्राथमिकता मिलती है
    [catalog-conflict] कैटलॉग संपादन के लिए स्पष्ट पुष्टि चाहिए
   *[unsupported-field] असमर्थित डेवलप फ़ील्ड
}{ $value-kind ->
    [zero] { "" }
   *[nonzero] { " (" }{ $value }{ ")" }
}

# Shared count messages; integration keeps one copy of each. Photo-only counts
# use status-photo-count above.
status-video-count = { $count ->
    [one] { $count } वीडियो
   *[other] { $count } वीडियो
}
status-photo-and-video-count = { $photos ->
    [one] { $photos } फ़ोटो
   *[other] { $photos } फ़ोटो
} और { $videos ->
    [one] { $videos } वीडियो
   *[other] { $videos } वीडियो
}

# Generic action labels shared by several Library dialogs.
action-save = सहेजें
action-add = जोड़ें
action-delete = हटाएं
action-edit = संपादित करें
action-remove = हटाएं
action-replace = बदलें
action-rename = नाम बदलें
action-change = बदलें
action-stop = रोकें
action-merge = मर्ज करें
library-stopping = रोका जा रहा है…

# Library module: the view, grid, loupe, and compare. Filenames, paths, and
# raw diagnostics are values, not translated fragments.
library-error-read = लाइब्रेरी पढ़ने में विफल: { $technical-details }
library-error-change = लाइब्रेरी बदलने में विफल: { $technical-details }
library-status-opening-video = वीडियो प्लेयर में { $filename } खोल रहे हैं…
library-status-removed-from-folder = फ़ोल्डर से हटाया गया: { $count ->
    [one] { $count } फ़ोटो
   *[other] { $count } फ़ोटो
}
library-status-keyword-removed = कीवर्ड हटाया गया: { $count ->
    [one] { $count } फ़ोटो
   *[other] { $count } फ़ोटो
}
library-not-available = लाइब्रेरी उपलब्ध नहीं है. आप फिर भी अकेली फ़ोटो खोल सकते हैं.
library-open-photo = फ़ोटो खोलें…
library-no-match = कोई फ़ोटो फ़िल्टर से मेल नहीं खाती.
library-no-photos-here = यहां कोई फ़ोटो नहीं. उन्हें जोड़ने के लिए कुछ को फ़ोल्डर पर खींचें.
library-empty = आपकी लाइब्रेरी खाली है
library-import-photos = फ़ोटो आयात करें…
library-copy-badge = कॉपी { $variant }
library-new-feedback-badge = 💬 { $count } नई
library-missing = गायब
library-open = खोलें
library-export = निर्यात…
library-export-hint = चयनित फ़ोटो निर्यात करें
library-edits-menu = संपादन
library-edits-menu-hint = संपादन कॉपी और पेस्ट करें, प्रीसेट उपयोग करें, या रीसेट करें
library-folders-menu = फ़ोल्डर
library-change-capture-time = कैप्चर समय बदलें…
library-change-capture-time-hint = अगर कैमरे की घड़ी गलत थी
library-remove-from-library = लाइब्रेरी से हटाएं…
library-delete-from-disk = ⚠ डिस्क से हटाएं…
library-delete-from-disk-hint = मूल, XMP साइडकार, और RAW+JPEG साथी को OS ट्रैश में ले जाएं. यह केवल कैटलॉग से हटाना नहीं है
library-open-hint-video = इस वीडियो को सिस्टम के डिफ़ॉल्ट प्लेयर में चलाएं
library-open-hint-awaited = इस फ़ोटो का प्रीव्यू दिखाएं
library-open-hint-edit = इस फ़ोटो को संपादित करें
library-no-preview = कोई प्रीव्यू नहीं
library-missing-codec-heic = { $os ->
    [linux] HEIC फ़ोटो के लिए HEVC डिकोडर वाले libheif की आवश्यकता है. Fedora पर, RPM Fusion से libheif-freeworld स्थापित करें; Ubuntu और Debian पर, libheif1 और libheif-plugin-libde265. फिर ऐप फिर से शुरू करें
    [windows] HEIC फ़ोटो के लिए Microsoft Store से “HEIF Image Extensions” और “HEVC Video Extensions” की आवश्यकता है. फिर ऐप फिर से शुरू करें
    [macos] HEIC फ़ोटो के लिए सिस्टम HEVC डिकोडर की आवश्यकता है. फिर ऐप फिर से शुरू करें
   *[other] इस सिस्टम पर HEIC फ़ोटो नहीं खोली जा सकतीं
}
library-missing-codec-avif = { $os ->
    [linux] AVIF फ़ोटो के लिए AV1 डिकोडर वाले libheif की आवश्यकता है. libheif और उसका AV1 डिकोडर प्लगइन स्थापित करें (पैकेज नाम वितरण के अनुसार अलग होते हैं). फिर ऐप फिर से शुरू करें
    [windows] AVIF फ़ोटो के लिए स्थापित AV1 डिकोडर वाले libheif की आवश्यकता है. फिर ऐप फिर से शुरू करें
    [macos] AVIF फ़ोटो के लिए स्थापित AV1 डिकोडर वाले libheif की आवश्यकता है. फिर ऐप फिर से शुरू करें
   *[other] AVIF फ़ोटो के लिए स्थापित AV1 डिकोडर वाले libheif की आवश्यकता है. फिर ऐप फिर से शुरू करें
}
library-missing-codec-jxl = { $os ->
    [linux] JPEG XL फ़ोटो के लिए libjxl की आवश्यकता है. Fedora पर, libjxl स्थापित करें; Ubuntu और Debian पर, libjxl0.7 या libjxl0.11. फिर ऐप फिर से शुरू करें
    [windows] JPEG XL फ़ोटो के लिए libjxl की आवश्यकता है. अपने ऑपरेटिंग सिस्टम के लिए JPEG XL लाइब्रेरी स्थापित करें, उदाहरण के लिए macOS पर Homebrew से. फिर ऐप फिर से शुरू करें
    [macos] JPEG XL फ़ोटो के लिए libjxl की आवश्यकता है. अपने ऑपरेटिंग सिस्टम के लिए JPEG XL लाइब्रेरी स्थापित करें, उदाहरण के लिए macOS पर Homebrew से. फिर ऐप फिर से शुरू करें
   *[other] JPEG XL फ़ोटो के लिए libjxl की आवश्यकता है. अपने ऑपरेटिंग सिस्टम के लिए JPEG XL लाइब्रेरी स्थापित करें, उदाहरण के लिए macOS पर Homebrew से. फिर ऐप फिर से शुरू करें
}
library-missing-codec-webp-decode = { $os ->
    [linux] WebP फ़ोटो के लिए libwebp की आवश्यकता है. Fedora पर, libwebp स्थापित करें; Ubuntu और Debian पर, libwebp7. फिर ऐप फिर से शुरू करें
    [windows] WebP फ़ोटो के लिए libwebp की आवश्यकता है. अपने ऑपरेटिंग सिस्टम के लिए WebP लाइब्रेरी स्थापित करें, उदाहरण के लिए macOS पर Homebrew से. फिर ऐप फिर से शुरू करें
    [macos] WebP फ़ोटो के लिए libwebp की आवश्यकता है. अपने ऑपरेटिंग सिस्टम के लिए WebP लाइब्रेरी स्थापित करें, उदाहरण के लिए macOS पर Homebrew से. फिर ऐप फिर से शुरू करें
   *[other] WebP फ़ोटो के लिए libwebp की आवश्यकता है. अपने ऑपरेटिंग सिस्टम के लिए WebP लाइब्रेरी स्थापित करें, उदाहरण के लिए macOS पर Homebrew से. फिर ऐप फिर से शुरू करें
}
library-missing-codec-webp-export = { $os ->
    [linux] WebP निर्यात के लिए libwebp और libwebpmux की आवश्यकता है. Fedora पर, libwebp स्थापित करें; Ubuntu और Debian पर, libwebp7 और libwebpmux3. फिर ऐप फिर से शुरू करें
    [windows] WebP निर्यात के लिए libwebp और libwebpmux की आवश्यकता है. अपने ऑपरेटिंग सिस्टम के लिए दोनों WebP लाइब्रेरी स्थापित करें, उदाहरण के लिए macOS पर Homebrew से. फिर ऐप फिर से शुरू करें
    [macos] WebP निर्यात के लिए libwebp और libwebpmux की आवश्यकता है. अपने ऑपरेटिंग सिस्टम के लिए दोनों WebP लाइब्रेरी स्थापित करें, उदाहरण के लिए macOS पर Homebrew से. फिर ऐप फिर से शुरू करें
   *[other] WebP निर्यात के लिए libwebp और libwebpmux की आवश्यकता है. अपने ऑपरेटिंग सिस्टम के लिए दोनों WebP लाइब्रेरी स्थापित करें, उदाहरण के लिए macOS पर Homebrew से. फिर ऐप फिर से शुरू करें
}
library-not-for-videos = यह केवल फ़ोटो के साथ काम करता है. चलाने के लिए वीडियो पर डबल-क्लिक करें
library-back-to-grid = ग्रिड पर वापस (Esc)
library-no-reference-photo = कोई संदर्भ फ़ोटो नहीं
library-loading = लोड हो रहा है…
library-reference = संदर्भ
library-candidate = उम्मीदवार
library-previous-candidate = पिछला उम्मीदवार (बाएं तीर कुंजी)
library-next-candidate = अगला उम्मीदवार (दाएं तीर कुंजी)
library-right-filename = दाएं: { $filename }
library-no-photo-selected = कोई फ़ोटो चयनित नहीं
library-back-to-grid-button = ग्रिड पर वापस
library-previous-photo = पिछली फ़ोटो (बाएं तीर कुंजी)
library-next-photo = अगली फ़ोटो (दाएं तीर कुंजी)
library-position-of = { $total } में से { $position }
library-grid = ग्रिड
library-error-compare-preview = तुलना प्रीव्यू अपडेट करने में विफल: { $technical-details }
library-error-preview-update = प्रीव्यू अपडेट करने में विफल: { $technical-details }

# Library sidebar: places, folder and keyword trees, and their menus. Node
# names are user content and stay raw. { $shared } is "yes" or "no".
library-watch-folder = फ़ोल्डर देखें…
library-watch-folder-hint = फ़ोल्डर में दिखाई देते ही नई फ़ोटो आयात करें, उदाहरण के लिए कनेक्टेड कैमरे से फ़ोटो लेते समय
library-find-similar = समान फ़ोटो खोजें…
library-find-similar-hint = तुलना करता है कि अभी दिखाई गई फ़ोटो कैसी दिखती हैं, उदाहरण के लिए छोटी कॉपी खोजने के लिए. हर फ़ोटो को एक बार पढ़ता है, जिसमें लंबा समय लग सकता है, लेकिन जब तक आप तय नहीं करते कुछ नहीं बदलता
library-all-photos = सभी फ़ोटो
library-unsorted = किसी फ़ोल्डर में नहीं
library-projects = प्रोजेक्ट
library-folders = फ़ोल्डर
library-keywords = कीवर्ड
library-projects-empty = काम के समूह को समूहित करने के लिए प्रोजेक्ट बनाएं.
library-folders-empty = फ़ोल्डर बनाएं, फिर उस पर फ़ोटो खींचें.
library-keywords-empty = उनमें कीवर्ड जोड़ने के लिए फ़ोटो चुनें.
library-project-settings-title = प्रोजेक्ट सेटिंग
library-default-develop-preset = डिफ़ॉल्ट डेवलप प्रीसेट
library-default-develop-preset-hint = इस प्रोजेक्ट के अंदर बिना संपादन वाली फ़ोटो खुलने पर लागू होता है
library-export-preset = निर्यात प्रीसेट
library-export-preset-hint = इस प्रोजेक्ट की फ़ोटो निर्यात होने पर लागू होता है
library-project-disk-folder = डिस्क पर फ़ोल्डर
library-project-disk-folder-hint = इस प्रोजेक्ट की फ़ाइलों के लिए, जैसे नई फ़ोटो और निर्यात. मौजूद फ़ाइलें वहीं रहती हैं
library-project-disk-folder-none = कोई नहीं. फ़ोल्डर चुनें या उसका पथ दर्ज करें
library-project-disk-folder-note = इसमें केवल फ़ाइलें होती हैं. संपादन, रेटिंग और कीवर्ड लाइब्रेरी में रहते हैं, इसलिए फ़ोल्डर की कॉपी में वे नहीं होते.
library-project-originals-name = नई फ़ोटो के लिए उपफ़ोल्डर
library-project-exports-name = निर्यात के लिए उपफ़ोल्डर
library-project-folder-used = यह फ़ोल्डर प्रोजेक्ट “{ $project }” का है, उसके फ़ोल्डर के अंदर है, या उसे शामिल करता है. दूसरा चुनें.
library-project-folder-names = उपफ़ोल्डर को / या : जैसे अक्षरों के बिना दो अलग नाम चाहिए
library-project-folder-missing = यह फ़ोल्डर और इसके आसपास का फ़ोल्डर मौजूद नहीं है, या उनकी ड्राइव कनेक्ट नहीं है.
library-project-folder-relative = फ़ोल्डर का पूरा पथ दर्ज करें.
library-project-folder-on-camera = यह फ़ोल्डर कैमरे या मेमोरी कार्ड पर है. इस कंप्यूटर या किसी अन्य ड्राइव पर चुनें.
library-project-folder-failed = फ़ोल्डर बनाया नहीं जा सका: { $technical-details }
library-project-folder-lost = इस प्रोजेक्ट का फ़ोल्डर वहां नहीं है. उसकी ड्राइव कनेक्ट नहीं होगी. अगर इसे ले जाया या नाम बदला गया था, तो इसकी नई जगह चुनें और सहेजें: समान सामग्री वाली फ़ोटो वहां फिर मिल जाती हैं.
library-project-all-inside = इस प्रोजेक्ट की सभी फ़ोटो इसमें संग्रहीत हैं
library-project-elsewhere = { $total } में से { $count } फ़ोटो कहीं और संग्रहीत हैं
library-show-them = उन्हें दिखाएं
library-only-elsewhere = प्रोजेक्ट के डिस्क पर फ़ोल्डर के बाहर की केवल फ़ोटो दिखाई जाती हैं
library-show-all-again = सभी दिखाएं
library-status-already-in = पहले से { $name } में
library-status-added-to = { $name } में जोड़े गए { $count ->
    [one] { $count } फ़ोटो
   *[other] { $count } फ़ोटो
}
library-delete-smart-folder-title = स्मार्ट फ़ोल्डर { $name } हटाएं?
library-delete-smart-folder-text = { $shared ->
    [yes] सभी फ़ोटो लाइब्रेरी में रहती हैं. यह यहां अब सिंक नहीं होता, लेकिन Hub और अन्य कंप्यूटरों पर रहता है. Lumenark बंद करने तक आप इसे वापस ले सकते हैं.
   *[no] सभी फ़ोटो लाइब्रेरी में रहती हैं. Lumenark बंद करने तक आप इसे वापस ले सकते हैं.
}
library-delete-folder-title = फ़ोल्डर { $name } हटाएं?
library-delete-folder-text = { $shared ->
    [yes] इसके उपफ़ोल्डर भी हटा दिए जाते हैं. सभी फ़ोटो लाइब्रेरी में रहती हैं. यह यहां अब सिंक नहीं होता, लेकिन Hub और अन्य कंप्यूटरों पर रहता है. Lumenark बंद करने तक आप इसे वापस ले सकते हैं.
   *[no] इसके उपफ़ोल्डर भी हटा दिए जाते हैं. सभी फ़ोटो लाइब्रेरी में रहती हैं. Lumenark बंद करने तक आप इसे वापस ले सकते हैं.
}
library-delete-keyword-title = कीवर्ड { $name } हटाएं?
library-delete-keyword-text = यह सभी फ़ोटो से हटा दिया जाता है, इसके अंदर के कीवर्ड के साथ. फ़ोटो लाइब्रेरी में रहती हैं. Lumenark बंद करने तक आप इसे वापस ले सकते हैं.
library-folders-hint = फ़ोल्डर केवल Lumenark में मौजूद होते हैं. एक फ़ोटो कई में हो सकती है, और इसकी फ़ाइल कभी नहीं ले जाई जाती
library-keywords-hint = कीवर्ड वाली फ़ोटो इसके आसपास के कीवर्ड से भी मिलती है
library-header-menu-hint = नीचे क्या चयनित है वह बदलें
library-header-menu-disabled-hint = पहले नीचे कुछ चुनें
library-new-folder-hint = नया फ़ोल्डर
library-new-keyword-hint = नया कीवर्ड
library-shared-project-locked = आप इस साझा प्रोजेक्ट को बदल नहीं सकते
library-shared-project-menu = साझा प्रोजेक्ट…
library-invite-members = आमंत्रित करें और सदस्य…
library-members = सदस्य…
library-sync-now = अभी सिंक करें
library-stop-sharing = साझा करना रोकें…
library-leave = छोड़ें…
library-share = साझा करें…
library-edit-rule = नियम संपादित करें
library-project-settings-menu = प्रोजेक्ट सेटिंग…
library-import-into-folder = फ़ोल्डर में आयात करें…
library-new-subfolder = नया उपफ़ोल्डर
library-new-keyword-inside = अंदर नया कीवर्ड
library-move-to = यहां ले जाएं
library-top-level = शीर्ष स्तर
library-merge-into = इसमें मर्ज करें
library-merge-into-hint = सभी फ़ोटो पर इस कीवर्ड को किसी अन्य से बदलें
library-delete-menu = हटाएं…
library-none-choice = — कोई नहीं —

# Library filter bar and smart-folder rule editing. { $color } is a stable
# app-side key (the canonical catalog value), not translated data.
library-search-hint = खोजें
library-at-least = कम से कम
library-flag-picks = चुनी हुई
library-flag-none = कोई फ़्लैग नहीं
library-flag-rejects = अस्वीकृत
library-flag-pick = चुनें
library-flag-reject = अस्वीकृत करें
library-date-from = से
library-date-to = तक
library-any-time = कोई भी समय
library-last-days = पिछले { $days } दिन
library-any-camera = कोई भी कैमरा
library-any-lens = कोई भी लेंस
library-selected-cameras = { $count } कैमरे
library-selected-lenses = { $count } लेंस
library-clear-filter = फ़िल्टर साफ़ करें
library-shown-selected = { $total } में से { $shown } दिखाई गईं, { $selected } चयनित
library-select-all = सभी चुनें
library-select-none = कुछ न चुनें
library-save-as-smart-folder = स्मार्ट फ़ोल्डर के रूप में सहेजें
library-save-as-smart-folder-hint = एक फ़ोल्डर जिसमें हमेशा अभी दिखाई गई फ़ोटो और मेल खाने वाली नई फ़ोटो होती हैं
library-rule-of = { $name } का नियम:
library-rule-hint = बाएं ओर फ़ोल्डर या कीवर्ड चुनें, और ऊपर फ़िल्टर.
library-save-rule = नियम सहेजें
library-save-rule-disabled-hint = स्मार्ट फ़ोल्डर किसी अन्य स्मार्ट फ़ोल्डर पर आधारित नहीं हो सकता
library-match-all = सभी
library-match-all-hint = सभी शर्तें पूरी होनी चाहिए (AND)
library-match-any = कोई भी
library-match-any-hint = कोई भी शर्त पूरी हो सकती है (OR)
library-photo-size-hint = फ़ोटो का आकार
library-second-window-hint = चयनित फ़ोटो को दूसरी स्क्रीन पर बड़ा दिखाएं
library-second-window = दूसरी विंडो
library-focus-mode-hint = केवल फ़ोटो दिखाएं, बिना पैनल के
library-focus-mode = फ़ोकस मोड
library-select-photo-first = पहले एक फ़ोटो चुनें
library-compare = तुलना करें
library-compare-hint = दो फ़ोटो की बगल-बगल तुलना करें
library-loupe = लूप
library-loupe-hint = चयनित फ़ोटो को बड़ा दिखाएं
library-grid-hint = छोटी फ़ोटो दिखाएं
library-date-hint = वर्ष-माह-दिन
library-color-label = { $color ->
    [red] लाल
    [orange] नारंगी
    [yellow] पीला
    [green] हरा
    [blue] नीला
    [purple] बैंगनी
   *[magenta] मैजेंटा
}

# Library details panel. Keyword paths and file names are user content.
library-select-photo-hint = रेट करने या फ़ोल्डर में जोड़ने के लिए फ़ोटो चुनें.
library-double-click-hint = संपादित करने के लिए फ़ोटो पर, या चलाने के लिए वीडियो पर डबल-क्लिक करें.
library-edits-menu-button = संपादन ⏷
library-folders-menu-button = फ़ोल्डर ⏷
library-shared-no-edit = आप साझा प्रोजेक्ट की इनमें से कुछ फ़ोटो संपादित नहीं कर सकते.
library-suggest-keywords = कीवर्ड सुझाएं
library-suggest-keywords-hint = AI को चयनित फ़ोटो के लिए कीवर्ड खोजने दें
library-file-missing = फ़ाइल गायब है
library-file = फ़ाइल
library-jpeg = JPEG
library-taken = लिया गया
library-size = आकार
# An example of a keyword below another one.
library-keyword-example-hint = Places/Italy
library-keyword-remove-hint = { $path }{ "\u000A" }हटाने के लिए क्लिक करें
library-keyword-removable = { $name } ✖
library-keyword-removable-count = { $name } ({ $count }) ✖
library-new-folder-button = + नया फ़ोल्डर
library-remove-from-folder = इस फ़ोल्डर से हटाएं
library-remove-from-folder-hint = फ़ोटो लाइब्रेरी और उसके अन्य फ़ोल्डर में रहती है

# Library capture-time dialog. Dates, offsets, and zone names are raw values;
# EXIF and XMP are technical tokens.
library-capture-time-title = { $count ->
    [one] { $count } फ़ोटो
   *[other] { $count } फ़ोटो
} का कैप्चर समय बदलें
library-capture-time-originals-stay = मूल फ़ाइलें जैसी हैं वैसी ही रहती हैं.
library-capture-time-local-unchanged = स्थानीय दिनांक और समय मान नहीं बदलते.
library-unknown = अज्ञात
library-new-utc-offset = नया UTC ऑफ़सेट: { $offset }
library-capture-time-restore-original = मूल फ़ाइल मान पुनर्स्थापित करें, इसके ऑफ़सेट और ज़ोन सहित.
library-capture-time-offset-error = +02:00 या -05:30 जैसा ऑफ़सेट दर्ज करें, या खाली छोड़ें
library-capture-time-exact-error = 2025-12-31 18:30:00 जैसा दिनांक और समय दर्ज करें
library-reset-to-original = मूल पर रीसेट करें
library-move-by-amount = राशि से ले जाएं
library-move-by-amount-hint = उदाहरण के लिए गलत समय क्षेत्र वाली यात्रा के बाद
library-later = बाद में
library-earlier = पहले
library-days = दिन
library-hours = घंटे
library-minutes = मिनट
library-seconds = सेकंड
library-exact-time-of-photo = फ़ोटो का सटीक समय दर्ज करें
library-exact-time-hint = उदाहरण के लिए फ़ोटो में घड़ी का, या किसी अन्य कैमरे से
library-others-move-same = बाकी उतनी ही राशि से ले जाई जाती हैं.
library-year-month-day-hours-minutes = वर्ष-माह-दिन घंटे:मिनट
library-change-utc-offset = UTC ऑफ़सेट बदलें
library-change-utc-offset-hint = उदाहरण के लिए +02:00 या -05:30. नामित ज़ोन परिवर्तित नहीं होते.
library-offset-empty-hint = ऑफ़सेट अज्ञात होने पर खाली छोड़ें. स्थानीय समय नहीं बदलते.
library-same-offset-all = हर चयनित फ़ोटो पर वही ऑफ़सेट लागू होता है.
library-previous-photo-hint = पिछली फ़ोटो
library-next-photo-hint = अगली फ़ोटो
library-photo = फ़ोटो
library-now = अब
library-new = नया
library-stays-as-it-is = जैसी है वैसी रहती है
library-and-more = और { $count } अधिक
library-no-time-to-change = बदलने के लिए समय के बिना, इसलिए वे जैसी हैं वैसी रहती हैं: { $count ->
    [one] { $count } फ़ोटो
   *[other] { $count } फ़ोटो
}
library-status-capture-time-changed = कैप्चर समय बदला गया: { $count ->
    [one] { $count } फ़ोटो
   *[other] { $count } फ़ोटो
}
library-status-capture-time-offset-changed = कैप्चर समय ऑफ़सेट बदला गया: { $count ->
    [one] { $count } फ़ोटो
   *[other] { $count } फ़ोटो
}
library-status-capture-time-reset = कैप्चर समय रीसेट किया गया: { $count ->
    [one] { $count } फ़ोटो
   *[other] { $count } फ़ोटो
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
        [estimated] फ़ाइल संशोधन से अनुमानित
        [edited] संपादित
       *[legacy] पुराना
    }
    [offset-provenance] { $time } — { $offset }, { $provenance-kind ->
        [none] { "" }
        [exif] EXIF
        [xmp] XMP
        [estimated] फ़ाइल संशोधन से अनुमानित
        [edited] संपादित
       *[legacy] पुराना
    }
    [zone-provenance] { $time } — { $zone }, { $provenance-kind ->
        [none] { "" }
        [exif] EXIF
        [xmp] XMP
        [estimated] फ़ाइल संशोधन से अनुमानित
        [edited] संपादित
       *[legacy] पुराना
    }
   *[offset-zone-provenance] { $time } — { $offset }, { $zone }, { $provenance-kind ->
        [none] { "" }
        [exif] EXIF
        [xmp] XMP
        [estimated] फ़ाइल संशोधन से अनुमानित
        [edited] संपादित
       *[legacy] पुराना
    }
}

# Library comment thread. Author names and comment bodies are user content.
library-comments = टिप्पणियां
library-comments-multiple = टिप्पणियां एक बार में एक फ़ोटो की संपादित की जाती हैं. इसकी टिप्पणियां पढ़ने और लिखने के लिए एक फ़ोटो चुनें.
library-comments-video = इस संस्करण में वीडियो की टिप्पणियां नहीं होतीं.
library-no-comments-yet = अभी तक कोई टिप्पणी नहीं.
library-comment-signed-hint = नई टिप्पणियां “{ $author }” के रूप में हस्ताक्षरित होती हैं. सहयोग सेटिंग में नाम बदलें.
library-write-comment = टिप्पणी लिखें
library-delete-comment-question = यह टिप्पणी हटाएं?
library-status-comment-added = टिप्पणी जोड़ी गई
library-status-comment-saved = टिप्पणी सहेजी गई
library-status-comment-deleted = टिप्पणी हटाई गई

# Library description and custom-field editors. { $field } and { $name } are
# stable keys or raw user content; custom field labels are user content.
library-description-field = { $field ->
    [title] शीर्षक
    [caption] कैप्शन
    [creator] निर्माता
   *[copyright] कॉपीराइट
}
library-description-field-in-text = { $field ->
    [title] शीर्षक
    [caption] कैप्शन
    [creator] निर्माता
   *[copyright] कॉपीराइट
}
library-gps-location-in-text = GPS स्थान
library-custom-field = कस्टम फ़ील्ड
library-custom-field-in-text = “{ $name }”
library-remove-field-hint = { $field } हटाएं
library-status-description-changed = { $field-kind ->
    [fixed] { $field ->
        [title] शीर्षक
        [caption] कैप्शन
        [creator] निर्माता
        [location] GPS
       *[copyright] कॉपीराइट
    }
    [custom] { $name }
   *[custom-missing] कस्टम फ़ील्ड
} बदला गया: { $count ->
    [one] { $count } फ़ोटो
   *[other] { $count } फ़ोटो
}
library-remove-field-question = { $count ->
    [one] { $count } फ़ोटो
   *[other] { $count } फ़ोटो
} का { $field } हटाएं?
library-replace-field-question = { $count ->
    [one] { $count } फ़ोटो
   *[other] { $count } फ़ोटो
} का { $field } बदलें?
library-description-question-text = उनमें से कुछ के पास पहले से एक है.
library-fill-creator-copyright = निर्माता और कॉपीराइट भरें
library-fill-creator-copyright-hint = जहां गायब हैं वहां सेटिंग के पाठ उपयोग करें
library-status-creator-copyright-changed = निर्माता और कॉपीराइट: { $count ->
    [one] { $count } फ़ोटो
   *[other] { $count } फ़ोटो
} बदला गया
library-custom-fields-button = कस्टम फ़ील्ड…
library-custom-fields-hint = अन्य जानकारी के लिए फ़ील्ड जोड़ें, जैसे क्लाइंट या जॉब नंबर
library-fill-in-menu = भरें ⏷
library-fill-in-hint = जिन कस्टम फ़ील्ड का अभी तक मान नहीं है उनके लिए टेम्पलेट उपयोग करें
library-status-template-nothing = { $name }: भरने के लिए कुछ नहीं था
library-status-template-changed = { $name }: { $count ->
    [one] { $count } फ़ोटो
   *[other] { $count } फ़ोटो
} बदली गईं
library-error-gps-location = यह GPS स्थान नहीं है: 48.505, 2.26 जैसे डिग्री उपयोग करें
library-different-values = अलग मान
library-location-hint = जैसे 48.505, 2.26
library-error-find-photos-without-metadata = मेटाडेटा के बिना फ़ोटो खोजने में विफल: { $technical-details }
library-error-read-photos-metadata = फ़ोटो का मेटाडेटा पढ़ने में विफल: { $technical-details }
library-template-added-hint = आयात की गई उन फ़ोटो में जोड़ा गया जिनके पास निर्माता या कॉपीराइट नहीं है.
library-your-name-hint = आपका नाम
library-copyright-hint = © { "{year}" } आपका नाम
library-year-hint = { "{year}" } वह वर्ष है जिसमें फ़ोटो ली गई थी.

# Library photo merging. { $kind } and { $projection } are stable app-side
# keys; file names are raw values.
library-merge-to-hdr = HDR में मर्ज करें…
library-merge-to-hdr-hint = अलग एक्सपोज़र वाले एक ही दृश्य की RAW फ़ोटो से एक फ़ोटो बनाता है. इसमें उजले और गहरे हिस्सों में विवरण होते हैं, और इसे RAW फ़ोटो की तरह संपादित किया जा सकता है
library-merge-to-panorama = पैनोरमा में मर्ज करें…
library-merge-to-panorama-hint = ओवरलैप करने वाली RAW फ़ोटो से एक चौड़ी फ़ोटो बनाता है. इसे RAW फ़ोटो की तरह संपादित किया जा सकता है
library-status-merge-wait = अन्य फ़ोटो मर्ज होने तक प्रतीक्षा करें
library-status-merge-select-two = कम से कम दो अलग फ़ोटो चुनें
library-merge-title = { $count ->
    [one] { $count } फ़ोटो
   *[other] { $count } फ़ोटो
} को { $kind ->
    [hdr] HDR
   *[panorama] पैनोरमा
} में मर्ज करें
library-merge-saved-as = यह फ़ोटो के बगल में DNG फ़ाइल के रूप में सहेजी जाती है. वे जैसी हैं वैसी रहती हैं.
library-merge-problem-raw-only = केवल RAW फ़ोटो मर्ज की जा सकती हैं
library-merge-problem-too-many = अधिकतम { $max } फ़ोटो चुनें
library-merge-problem-cameras = फ़ोटो अलग कैमरों की हैं
library-status-merging = फ़ोटो मर्ज की जा रही हैं…
library-status-merging-stopped = मर्ज करना रोक दिया गया था
library-error-merge = फ़ोटो मर्ज करने में विफल: { $technical-details }
library-merge-progress = फ़ोटो मर्ज कर रहे हैं
library-hdr-description = नई फ़ोटो मध्यम एक्सपोज़र वाली जैसी दिखती है, लेकिन उजले और गहरे हिस्सों में विवरण रखती है. Develop में, उन्हें दिखाने के लिए Exposure कम करें और Shadows बढ़ाएं.
library-hdr-align = फ़ोटो संरेखित करें
library-hdr-align-hint = बिना तिपाई के ली गई फ़ोटो के लिए
library-hdr-remove-movement = गति हटाएं
library-hdr-remove-movement-hint = केवल एक फ़ोटो उपयोग करता है जहां कुछ हिला, उदाहरण के लिए लोग या पत्ते
library-panorama-description = फ़ोटो ओवरलैप करनी चाहिए, सबसे अच्छा एक तिहाई से, और एक ही जगह से ली गई हों. उनका क्रम मायने नहीं रखता.
library-projection = प्रोजेक्शन
library-projection-name = { $projection ->
    [automatic] स्वचालित
    [perspective] पर्सपेक्टिव
    [cylinder] सिलेंडर
   *[sphere] स्फीयर
}
library-projection-hint = { $projection ->
    [automatic] फ़ोटो कितना दिखाती हैं इसके अनुसार प्रोजेक्शन चुनता है
    [perspective] सभी सीधी रेखाएं सीधी रहती हैं. संकरे दृश्यों के लिए
    [cylinder] खड़ी रेखाएं सीधी रहती हैं. चौड़े दृश्यों के लिए
   *[sphere] चौड़े और ऊंचे दृश्यों के लिए, चारों ओर तक
}
library-panorama-crop = खाली किनारे काटें
library-panorama-crop-hint = पैनोरमा के किनारे सीधे नहीं होते. इसके बिना, इसके आसपास के हिस्से काले होते हैं
library-status-merged = { $name } में मर्ज किया गया{ $not-aligned-kind ->
    [zero] { "" }
   *[nonzero] { ". " }{ $not-aligned ->
        [one] { $not-aligned } फ़ोटो
       *[other] { $not-aligned } फ़ोटो
    } संरेखित नहीं हो सकीं
}

# Library missing-file search. Paths and reasons are raw values. { $state } is
# "stopped" or "finished"; the *-kind arguments are "zero" or "nonzero".
library-find-missing-file = गायब फ़ाइल खोजें…
library-find-missing-file-hint = चुनें कि फ़ाइल अब कहां है. उसी तरह ले जाई गई अन्य गायब फ़ोटो भी मिल जाती हैं
library-search-folder-button = गायब फ़ाइलों के लिए फ़ोल्डर खोजें…
library-search-folder-hint = नाम और सामग्री से, एक फ़ोल्डर और उसके उपफ़ोल्डर में लाइब्रेरी की सभी गायब फ़ाइलें खोजता है
library-missing-files = गायब फ़ाइलें: { $count }
library-missing-files-hint = उनकी फ़ाइलें ले जाई गईं, नाम बदली गईं, या हटा दी गईं, या उनकी डिस्क कनेक्ट नहीं है
library-show-only-these = केवल ये दिखाएं
library-status-wait-search-import = वर्तमान खोज या आयात समाप्त होने तक प्रतीक्षा करें
library-status-looking-for-missing = गायब फ़ाइलें खोज रहे हैं…
library-error-check-files = फ़ाइलें जांचने में विफल: { $technical-details }
library-error-no-file-found = कोई फ़ाइल फिर नहीं मिली: { $technical-details }
library-stop-search = खोज रोकें
library-progress-of = { $total } में से { $done }
library-status-search-result = { $state ->
    [stopped] खोज रोकी गई
   *[finished] खोज समाप्त
}: { $found ->
    [one] { $found } फ़ोटो
   *[other] { $found } फ़ोटो
} फिर मिलीं{ $companions-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $companions } RAW फ़ोटो के JPEG
}{ $missing-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $missing } अभी भी गायब
}{ $failed-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $failed } पढ़ी नहीं गईं
}{ $details-kind ->
    [zero] { "" }
   *[nonzero] { ": " }{ $technical-details }
}
library-find-file-dialog-title = { $name } खोजें
library-search-folder-dialog-title = गायब फ़ाइलों के लिए फ़ोल्डर खोजें

# Library RAW+JPEG pairs.
library-combine-pairs = RAW और JPEG मिलाएं
library-combine-pairs-hint = एक ही नाम वाली चयनित RAW और JPEG या HEIC फ़ोटो एक फ़ोटो बन जाती हैं, अगर वे एक ही फ़ोल्डर में हैं या एक ही समय ली गई थीं. फ़ाइलें वहीं रहती हैं
library-separate-pairs = RAW और JPEG अलग करें
library-separate-pairs-hint = JPEG अपने मेटाडेटा के साथ अपनी फ़ोटो बन जाती है, लेकिन बिना संपादन के
library-error-find-pairs = RAW और JPEG जोड़े खोजने में विफल: { $technical-details }
library-status-pairs-not-combined-copies = नहीं मिलाई गईं, क्योंकि JPEG में वर्चुअल कॉपी हैं. पहले उन्हें हटाएं
library-status-pairs-none-selected = एक ही नाम वाली कोई RAW और JPEG फ़ोटो चयनित नहीं हैं
library-status-pairs-combined = RAW और JPEG मिलाई गईं: { $count ->
    [one] { $count } फ़ोटो
   *[other] { $count } फ़ोटो
}
library-error-combine-pairs = RAW और JPEG मिलाने में विफल: { $technical-details }
library-pair-question-title = { $count ->
    [one] { $count } फ़ोटो
   *[other] { $count } फ़ोटो
} की RAW और JPEG मिलाएं?
library-pair-question-text = RAW और JPEG फ़ोटो की अलग रेटिंग, लेबल, फ़्लैग, या पाठ हैं, या JPEG में संपादन हैं. आप कौन से रखना चाहते हैं? दोनों के कीवर्ड और फ़ोल्डर रखे जाते हैं.
action-combine = मिलाएं
library-pair-raw-choice = RAW फ़ोटो वाले
library-pair-raw-hint = JPEG फ़ोटो के संपादन हटा दिए जाते हैं. इसे वापस नहीं लिया जा सकता.
library-pair-jpeg-choice = JPEG फ़ोटो वाले
library-pair-jpeg-hint = अगर इसके संपादन हैं, तो वे RAW फ़ोटो के संपादनों की जगह लेते हैं, जो इतिहास में रहते हैं. वे RAW फ़ोटो पर अलग दिख सकते हैं.
library-error-separate-pairs = RAW और JPEG अलग करने में विफल: { $technical-details }
library-status-pairs-separated = RAW और JPEG अलग किए गए: { $count ->
    [one] { $count } फ़ोटो
   *[other] { $count } फ़ोटो
}{ $failed-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $failed } विफल
}{ $details-kind ->
    [zero] { "" }
   *[nonzero] { ": " }{ $technical-details }
}

# Library similar-photo search and review. { $state } is "stopped", "no-new",
# "none", or "found"; { $choice } is "skip", "replace", or "keep-both"; the
# *-kind and sep-* arguments are stable app-side keys.
library-status-looking-for-similar = समान फ़ोटो खोज रहे हैं…
library-error-find-similar = समान फ़ोटो खोजने में विफल: { $technical-details }
library-similar-photos-button = समान फ़ोटो: { $count ->
    [one] { $count } समूह
   *[other] { $count } समूह
}…
library-show-kept-button = पहले रखी गई { $count ->
    [one] { $count } फ़ोटो
   *[other] { $count } फ़ोटो
} दिखाएं…
library-show-kept-hint = उन समान फ़ोटो के बारे में फिर से तय करें जिन्हें आप रखना चाहते थे
library-similar-stop-hint = जिन फ़ोटो की पहले ही तुलना हो चुकी है वे अगली बार फिर नहीं पढ़ी जातीं
library-similar-progress-hint = समान फ़ोटो खोज रहे हैं
library-status-similar-found = { $state ->
    [stopped] समान फ़ोटो की खोज रोकी गई. अगली वहां से जारी रहती है
    [no-new] { $count ->
        [one] { $count } फ़ोटो
       *[other] { $count } फ़ोटो
    } में कोई नई समान फ़ोटो नहीं
    [none] { $count ->
        [one] { $count } फ़ोटो
       *[other] { $count } फ़ोटो
    } में कोई समान फ़ोटो नहीं
   *[found] { $groups ->
        [one] { $groups } समूह
       *[other] { $groups } समूह
    } समान फ़ोटो { $count ->
        [one] { $count } फ़ोटो
       *[other] { $count } फ़ोटो
    } में
}{ $kept-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $kept } पहले रखीं
}{ $left-out-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $left-out } तुलना नहीं हो सकीं
}
library-similar-choice-name = { $choice ->
    [skip] हटाएं
    [replace] बदलें
   *[keep-both] दोनों रखें
}
library-similar-choice-description = { $choice ->
    [skip] केवल बाईं ओर की फ़ोटो रखें
    [replace] दाईं फ़ोटो की फ़ाइल, बाईं की संपादन
   *[keep-both] दोनों रहती हैं, और फिर साथ नहीं मिलतीं
}
library-similar-choice-key-hint = { $choice ->
    [skip] लागू करने पर दाईं ओर की फ़ोटो लाइब्रेरी से हटा दी जाती है.
    [replace] बाईं फ़ोटो सब कुछ रखती है सिवाय अपनी फ़ाइल के. दाईं ओर की प्रविष्टि अपने संपादनों के साथ हटा दी जाती है. पिछली फ़ाइल डिस्क पर रहती है.
   *[keep-both] जब तक उनमें से एक को दूसरी फ़ाइल नहीं मिलती.
} साथ ही कुंजी { $number }
library-similar-choice-disabled-hint = एक RAW फ़ाइल और कोई अन्य फ़ॉर्मेट एक दूसरे की जगह नहीं ले सकते, और न ही RAW और JPEG फ़ाइल से बनी फ़ोटो
library-similar-kept-before = पहले रखी गई
library-similar-undecided = अनिश्चित
library-similar-stays = रहती है
library-similar-similar = समान
library-similar-better-hint = यह बाईं ओर की फ़ोटो की जगह रहती है, और आप उसके बारे में बाद में तय करते हैं
library-similar-remove-rest = बाकी हटाएं
library-similar-remove-rest-hint = इस समूह की वे सभी फ़ोटो हटाएं जिनके बारे में आपने तय नहीं किया. आपकी पसंद लागू करने से पहले कुछ नहीं होता
library-similar-measuring = शार्पनेस की तुलना कर रहे हैं…
library-similar-undecided-count = { $count } अनिश्चित
library-similar-apply = पसंद लागू करें
library-similar-apply-confirm = पसंद लागू करें…
library-similar-apply-disabled-hint = अभी तक कोई पसंद नहीं. अनिश्चित फ़ोटो रहती हैं
library-similar-decisions-summary = हटाएं: { $removed } · बदलें: { $replaced } · रखें: { $kept }
library-status-similar-applied = समान फ़ोटो: { $replaced-kind ->
    [zero] { "" }
   *[nonzero] { $replaced } बदली गईं
}{ $removed-kind ->
    [zero] { "" }
   *[nonzero] { $sep-removed ->
        [yes] { ", " }
       *[no] { "" }
    }{ $removed } हटाई गईं
}{ $kept-kind ->
    [zero] { "" }
   *[nonzero] { $sep-kept ->
        [yes] { ", " }
       *[no] { "" }
    }{ $kept } रखीं
}
library-similar-question-text = { $replaced-kind ->
    [zero] { "" }
   *[nonzero] { $replaced ->
        [one] { $replaced } फ़ोटो
       *[other] { $replaced } फ़ोटो
    } दूसरी फ़ाइल उपयोग करेंगी और संपादन रखेंगी.
}{ $removed-kind ->
    [zero] { "" }
   *[nonzero] { $sep-removed ->
        [yes] { " " }
       *[no] { "" }
    }{ $removed ->
        [one] { $removed } फ़ोटो
       *[other] { $removed } फ़ोटो
    } हटा दी जाएंगी, वर्चुअल कॉपी, संपादन, रेटिंग और कीवर्ड के साथ.
}{ $kept-kind ->
    [zero] { "" }
   *[nonzero] { $sep-kept ->
        [yes] { " " }
       *[no] { "" }
    }{ $kept ->
        [one] { $kept } फ़ोटो
       *[other] { $kept } फ़ोटो
    } रखी जाएंगी, और फिर समान के रूप में नहीं मिलेंगी.
}
library-similar-close-question = { $count ->
    [one] { $count } पसंद
   *[other] { $count } पसंद
} लागू किए बिना बंद करें?
library-similar-close-text = सभी फ़ोटो जैसी हैं वैसी रहती हैं.
action-close = बंद करें
library-similar-apply-question = { $count ->
    [one] { $count } पसंद
   *[other] { $count } पसंद
} लागू करें?
action-apply = लागू करें
library-similar-undo-hint = Lumenark बंद करने तक आप इसे वापस ले सकते हैं.
library-similar-undo-hover-hint = Lumenark बंद करने तक आप इसे वापस ले सकते हैं
library-similar-show-kept-button = पहले रखी गई { $count } दिखाएं…
library-similar-show-kept-hint = उन समान फ़ोटो के साथ फिर से खोजें जिन्हें आप रखना चाहते थे
library-similar-keep-files = हटाई गई फ़ाइलें डिस्क पर रखें
library-similar-trash-files = हटाई गई फ़ाइलें ट्रैश में ले जाएं
library-similar-trash-warning = ⚠ मूल, XMP साइडकार, और RAW फ़ोटो की JPEG फ़ाइलें अपने फ़ोल्डर छोड़ देती हैं. आप इसे वापस नहीं ले सकते, और बाद में लाइब्रेरी के पहले के परिवर्तन भी वापस नहीं लिए जा सकते
library-status-similar-wait-loaded = दोनों फ़ोटो लोड होने तक प्रतीक्षा करें, फिर फिर कोशिश करें
library-error-similar-save-edits = कुछ नहीं बदला, क्योंकि संपादन सहेजने में विफल रहा: { $technical-details }
library-similar-all-photos = सभी फ़ोटो
library-similar-all-photos-hint = सभी फ़ोटो पर वापस (Esc)
library-similar-group-of = { $groups } में से समूह { $group }, { $count ->
    [one] { $count } फ़ोटो
   *[other] { $count } फ़ोटो
}
library-similar-identical = फ़ाइलें एक जैसी हैं
library-similar-look-alike = वे समान दिखती हैं. यह कॉपी हो सकती है, या एक ही विषय की दूसरी फ़ोटो
library-similar-not-compared = तुलना नहीं हुई: { $count ->
    [one] { $count } फ़ोटो
   *[other] { $count } फ़ोटो
}
library-similar-missing-files = गायब फ़ाइलें: { $count }
library-similar-not-read = पढ़ी नहीं गई
library-similar-apply-first = पहले अपनी पसंद लागू करें
library-similar-video = वीडियो

# Library undo and redo. { $step } is the stable LibraryStepKind key; { $verb } and
# { $travel } are the stable keys "undo" or "redo".
library-undo = वापस लें
library-redo = फिर करें
library-undo-hint = { $travel ->
    [undo] वापस लें
   *[redo] फिर करें
}: { $step ->
    [add-to-folder] फ़ोल्डर में जोड़ना
    [remove-from-folder] फ़ोल्डर से हटाना
    [create-folder] फ़ोल्डर बनाना
    [create-smart-folder] स्मार्ट फ़ोल्डर बनाना
    [create-project] प्रोजेक्ट बनाना
    [project-settings] प्रोजेक्ट सेटिंग
    [change-smart-folder] स्मार्ट फ़ोल्डर बदलना
    [move-folder] फ़ोल्डर ले जाना
    [rename-folder] फ़ोल्डर का नाम बदलना
    [delete-folder] फ़ोल्डर हटाना
    [add-keyword] कीवर्ड जोड़ना
    [create-keyword] कीवर्ड बनाना
    [remove-keyword] कीवर्ड हटाना
    [rename-keyword] कीवर्ड का नाम बदलना
    [move-keyword] कीवर्ड ले जाना
    [merge-keywords] कीवर्ड मर्ज करना
    [delete-keyword] कीवर्ड हटाना
    [custom-field] कस्टम फ़ील्ड
    [metadata-template] मेटाडेटा टेम्पलेट
    [remove-from-library] लाइब्रेरी से हटाना
    [resolve-similar] समान फ़ोटो के बारे में तय करना
    [rating] रेटिंग
    [label] लेबल
    [flag] फ़्लैग
    [title] शीर्षक
    [caption] कैप्शन
    [creator] निर्माता
    [copyright] कॉपीराइट
    [location] स्थान
    [creator-and-copyright] निर्माता और कॉपीराइट
    [capture-time] कैप्चर समय
    [capture-time-offset] कैप्चर समय ऑफ़सेट
    [import] आयात
   *[reset-capture-time] कैप्चर समय रीसेट करना
}
library-nothing-to-undo = { $travel ->
    [undo] वापस लेने के लिए कुछ नहीं
   *[redo] फिर करने के लिए कुछ नहीं
}
library-status-nothing-to-travel = { $travel ->
    [undo] लाइब्रेरी में वापस लेने के लिए कुछ नहीं
   *[redo] लाइब्रेरी में फिर करने के लिए कुछ नहीं
}
library-status-travel = { $verb ->
    [undo] वापस लिया गया
   *[redo] फिर किया गया
}: { $step ->
    [add-to-folder] फ़ोल्डर में जोड़ना
    [remove-from-folder] फ़ोल्डर से हटाना
    [create-folder] फ़ोल्डर बनाना
    [create-smart-folder] स्मार्ट फ़ोल्डर बनाना
    [create-project] प्रोजेक्ट बनाना
    [project-settings] प्रोजेक्ट सेटिंग
    [change-smart-folder] स्मार्ट फ़ोल्डर बदलना
    [move-folder] फ़ोल्डर ले जाना
    [rename-folder] फ़ोल्डर का नाम बदलना
    [delete-folder] फ़ोल्डर हटाना
    [add-keyword] कीवर्ड जोड़ना
    [create-keyword] कीवर्ड बनाना
    [remove-keyword] कीवर्ड हटाना
    [rename-keyword] कीवर्ड का नाम बदलना
    [move-keyword] कीवर्ड ले जाना
    [merge-keywords] कीवर्ड मर्ज करना
    [delete-keyword] कीवर्ड हटाना
    [custom-field] कस्टम फ़ील्ड
    [metadata-template] मेटाडेटा टेम्पलेट
    [remove-from-library] लाइब्रेरी से हटाना
    [resolve-similar] समान फ़ोटो के बारे में तय करना
    [rating] रेटिंग
    [label] लेबल
    [flag] फ़्लैग
    [title] शीर्षक
    [caption] कैप्शन
    [creator] निर्माता
    [copyright] कॉपीराइट
    [location] स्थान
    [creator-and-copyright] निर्माता और कॉपीराइट
    [capture-time] कैप्चर समय
    [capture-time-offset] कैप्चर समय ऑफ़सेट
    [import] आयात
   *[reset-capture-time] कैप्चर समय रीसेट करना
}{ $count-kind ->
    [nodes] { "" }
    [nothing] { ", " }बदलने के लिए कुछ नहीं बचा
   *[count] { ", " }{ $count ->
        [one] { $count } फ़ोटो
       *[other] { $count } फ़ोटो
    }
}

# Library removal and trash. Paths and reasons are raw values. { $note-kind } is
# "zero", "told", or "told-and-deleted".
library-undo-import-question = { $count ->
    [one] { $count } फ़ोटो
   *[other] { $count } फ़ोटो
} का आयात वापस लें?
library-undo-import-text = वे लाइब्रेरी से हटा दी जाती हैं, आयात के बाद आपने जो कुछ बदला उसके साथ. उनकी फ़ाइलें डिस्क पर रहती हैं, और लाइब्रेरी में पहले से मौजूद फ़ोटो जैसी हैं वैसी रहती हैं. फिर करें सब कुछ वापस लाता है, जब तक आप लाइब्रेरी में कुछ और नहीं बदलते या Lumenark बंद नहीं करते.{ $note-kind ->
    [zero] { "" }
    [told] { " " }साझा प्रोजेक्ट वाले दूसरों को बताया जाता है, और उनकी फ़ाइलें भी रहती हैं.
   *[told-and-deleted] { " " }साझा प्रोजेक्ट वाले दूसरों को बताया जाता है, और उन्हें मिली फ़ाइलें उनके ट्रैश में जाती हैं.
}
library-undo-import-confirm = आयात वापस लें
library-undo-import-decline = फ़ोटो रखें
library-remove-question = { $count ->
    [one] { $count } फ़ोटो
   *[other] { $count } फ़ोटो
} लाइब्रेरी से हटाएं?
library-remove-text = उनके संपादन, रेटिंग और कीवर्ड हटा दिए जाते हैं. Lumenark बंद करने तक आप इसे वापस ले सकते हैं. फ़ाइलें डिस्क पर रहती हैं. केवल यहां फ़ोटो छिपाने के लिए, उन्हें इसके बजाय फ़ोल्डर से हटाएं.{ $note-kind ->
    [zero] { "" }
    [told] { " " }साझा प्रोजेक्ट वाले दूसरों को बताया जाता है, और उनकी फ़ाइलें भी रहती हैं.
   *[told-and-deleted] { " " }साझा प्रोजेक्ट वाले दूसरों को बताया जाता है, और उन्हें मिली फ़ाइलें उनके ट्रैश में जाती हैं.
}
library-remove-confirm = लाइब्रेरी से हटाएं
library-status-removed-from-library = लाइब्रेरी से हटाई गईं { $count ->
    [one] { $count } फ़ोटो
   *[other] { $count } फ़ोटो
}
library-error-save-edits = संपादन सहेजने में विफल: { $technical-details }
library-trash-question = { $count ->
    [one] { $count } फ़ोटो
   *[other] { $count } फ़ोटो
} ट्रैश में ले जाएं?
library-trash-text = मूल फ़ोटो, मौजूद XMP साइडकार (दोनों नामकरण परंपराएं), और उनके साइडकार के साथ RAW+JPEG साथी OS ट्रैश/रीसायकल बिन में ले जाए जाएंगे, स्थायी रूप से मिटाए नहीं जाएंगे. फ़ोटो की सभी फ़ाइलें सफलतापूर्वक ले जाए जाने के बाद, इसकी कैटलॉग प्रविष्टियां, संपादन, रेटिंग और कीवर्ड हटा दिए जाते हैं. अचयनित वर्चुअल कॉपी वाले साझा मूल छोड़ दिए जाते हैं. अगर आयात, देखे जाने वाले फ़ोल्डर, निर्यात, साइडकार लेखन, या फ़ोटो लोड सक्रिय हैं, तो Lumenark आपसे प्रतीक्षा करने और फिर कोशिश करने को कहता है. Lumenark इस क्रिया को वापस नहीं ले सकता और लाइब्रेरी वापस/फिर इतिहास साफ़ करता है. अगर कोई फ़ाइल विफल होती है, तो पहले की फ़ाइलें पहले से ट्रैश में हो सकती हैं; रिपोर्ट उन्हें सूचीबद्ध करती है. OS के माध्यम से पुनर्प्राप्त करें और फिर आयात करें{ $note-kind ->
    [zero] { "" }
    [told] { " " }साझा प्रोजेक्ट वाले दूसरों को बताया जाता है, और उनकी फ़ाइलें भी रहती हैं.
   *[told-and-deleted] { " " }साझा प्रोजेक्ट वाले दूसरों को बताया जाता है, और उन्हें मिली फ़ाइलें उनके ट्रैश में जाती हैं.
}
action-move-to-trash = ट्रैश में ले जाएं
library-trash-warning = ⚠ फ़ाइलें अपने वर्तमान फ़ोल्डर छोड़ देती हैं. यह केवल कैटलॉग से हटाने से अलग है
library-error-trash-save-edits = फ़ाइलें नहीं ले जाई गईं क्योंकि संपादन सहेजने में विफल रहा: { $technical-details }
library-error-files-not-moved-busy = फ़ाइलें नहीं ले जाई गईं: आयात, देखे जाने वाले फ़ोल्डर, निर्यात, साइडकार लेखन, और फ़ोटो लोड समाप्त होने तक प्रतीक्षा करें, फिर फिर कोशिश करें
library-status-trash = { $removed-kind ->
    [zero] लाइब्रेरी से कोई फ़ोटो नहीं हटाई गई
   *[nonzero] { $removed ->
        [one] { $removed } फ़ोटो
       *[other] { $removed } फ़ोटो
    } ट्रैश में ले जाई गईं
}{ $failed-kind ->
    [zero] { " (" }{ $files } फ़ाइलें{ ")" }
   *[nonzero] { "; " }{ $failed ->
        [one] { $failed } फ़ोटो
       *[other] { $failed } फ़ोटो
    } विफल
}{ $details-kind ->
    [zero] { "" }
   *[nonzero] { ": " }{ $problem-kind ->
        [refresh-failed] फ़ाइलें ले जाई गईं, लेकिन लाइब्रेरी ताज़ा करने में विफल: { $technical-details }
        [recheck-photo-failed] प्रोसेस करने से पहले फ़ोटो फिर से जांची नहीं जा सकी: { $technical-details }
        [changed-before-processing] प्रोसेस करने से पहले कैटलॉग या फ़ाइलें बदलीं. इसकी प्रविष्टियां रखीं गईं; ट्रैश क्रिया फिर कोशिश करें
        [catalog-changed-during-move] फ़ाइलें ले जाए जाते समय कैटलॉग बदला. इसकी प्रविष्टियां रखीं गईं; कोई और फ़ाइल नहीं ले जाई गई
        [recheck-catalog-failed] फ़ाइलें ले जाए जाते समय कैटलॉग फिर से नहीं जांचा जा सका: { $technical-details }. इसकी प्रविष्टियां रखीं गईं; कोई और फ़ाइल नहीं ले जाई गई
        [move-failed] { $problem-path } को ट्रैश में नहीं ले जाया जा सका: { $technical-details }
        [catalog-changed-retry] फ़ाइलें ले जाए जाते समय कैटलॉग बदला. इसकी प्रविष्टियां रखीं गईं; ट्रैश क्रिया फिर कोशिश करें
        [catalog-remove-failed] फ़ाइलें ट्रैश में ले जाई गईं, लेकिन कैटलॉग प्रविष्टियां हटाने में विफल: { $technical-details }
        [same-file-as-companion] मूल और उसका साथी एक ही फ़ाइल हैं
        [compare-companion-failed] मूल और उसके साथी की तुलना नहीं की जा सकी: { $technical-details }
        [inspect-sidecars-failed] { $problem-path } के लिए साइडकार जांचे नहीं जा सके: { $technical-details }
        [sidecar-cataloged-as-photo] साइडकार { $problem-path } फ़ोटो { $problem-other } के रूप में भी कैटलॉग किया गया है
        [check-sidecar-cataloged-failed] यह जांचा नहीं जा सका कि साइडकार { $problem-path } कैटलॉग किया गया है या नहीं: { $technical-details }
        [check-sidecar-ownership-failed] { $problem-path } के लिए साइडकार स्वामित्व जांचा नहीं जा सका: { $technical-details }
        [sidecar-shared] साइडकार { $problem-path } { $problem-other } द्वारा भी उपयोग होता है; इसे साझा करने वाली हर फ़ोटो चुनें
        [file-shared] { $problem-path } { $problem-other } (कैटलॉग ID { $problem-catalog-id }) द्वारा भी उपयोग होता है. इसे ट्रैश में ले जाने से पहले हर वर्चुअल कॉपी और संदर्भ चुनें
        [not-regular-file] { $problem-path } नियमित फ़ाइल नहीं है
        [file-missing] { $problem-path } गायब है
        [file-inaccessible] { $problem-path } तक पहुंच नहीं हो सकती: { $technical-details }
        [check-shared-failed] यह जांचा नहीं जा सका कि { $problem-path } साझा है या नहीं: { $technical-details }
        [duplicate-path-in-plan] { $problem-path } के हटाने योजना में एक से अधिक पथ हैं; प्रभावित इकाइयों के लिए कोई फ़ाइल नहीं ले जाई गई
        [same-file-check-failed] यह जांचा नहीं जा सका कि { $problem-path } और { $problem-other } एक ही फ़ाइल हैं या नहीं: { $technical-details }; प्रभावित इकाइयों के लिए कोई फ़ाइल नहीं ले जाई गई
       *[raw] { $technical-details }
    }
}
library-trash-report-title = ⚠ ट्रैश क्रिया पर ध्यान चाहिए
library-trash-report-text = विफल फ़ोटो लाइब्रेरी में रहती हैं. पहले से ले जाई गई फ़ाइलें OS ट्रैश में हैं और Lumenark द्वारा वापस नहीं लाई जा सकतीं
library-trash-failure = { $path }{ "\u000A" }तकनीकी विवरण: { $problem-kind ->
    [refresh-failed] फ़ाइलें ले जाई गईं, लेकिन लाइब्रेरी ताज़ा करने में विफल: { $technical-details }
    [recheck-photo-failed] प्रोसेस करने से पहले फ़ोटो फिर से जांची नहीं जा सकी: { $technical-details }
    [changed-before-processing] प्रोसेस करने से पहले कैटलॉग या फ़ाइलें बदलीं. इसकी प्रविष्टियां रखीं गईं; ट्रैश क्रिया फिर कोशिश करें
    [catalog-changed-during-move] फ़ाइलें ले जाए जाते समय कैटलॉग बदला. इसकी प्रविष्टियां रखीं गईं; कोई और फ़ाइल नहीं ले जाई गई
    [recheck-catalog-failed] फ़ाइलें ले जाए जाते समय कैटलॉग फिर से नहीं जांचा जा सका: { $technical-details }. इसकी प्रविष्टियां रखीं गईं; कोई और फ़ाइल नहीं ले जाई गई
    [move-failed] { $problem-path } को ट्रैश में नहीं ले जाया जा सका: { $technical-details }
    [catalog-changed-retry] फ़ाइलें ले जाए जाते समय कैटलॉग बदला. इसकी प्रविष्टियां रखीं गईं; ट्रैश क्रिया फिर कोशिश करें
    [catalog-remove-failed] फ़ाइलें ट्रैश में ले जाई गईं, लेकिन कैटलॉग प्रविष्टियां हटाने में विफल: { $technical-details }
    [same-file-as-companion] मूल और उसका साथी एक ही फ़ाइल हैं
    [compare-companion-failed] मूल और उसके साथी की तुलना नहीं की जा सकी: { $technical-details }
    [inspect-sidecars-failed] { $problem-path } के लिए साइडकार जांचे नहीं जा सके: { $technical-details }
    [sidecar-cataloged-as-photo] साइडकार { $problem-path } फ़ोटो { $problem-other } के रूप में भी कैटलॉग किया गया है
    [check-sidecar-cataloged-failed] यह जांचा नहीं जा सका कि साइडकार { $problem-path } कैटलॉग किया गया है या नहीं: { $technical-details }
    [check-sidecar-ownership-failed] { $problem-path } के लिए साइडकार स्वामित्व जांचा नहीं जा सका: { $technical-details }
    [sidecar-shared] साइडकार { $problem-path } { $problem-other } द्वारा भी उपयोग होता है; इसे साझा करने वाली हर फ़ोटो चुनें
    [file-shared] { $problem-path } { $problem-other } (कैटलॉग ID { $problem-catalog-id }) द्वारा भी उपयोग होता है. इसे ट्रैश में ले जाने से पहले हर वर्चुअल कॉपी और संदर्भ चुनें
    [not-regular-file] { $problem-path } नियमित फ़ाइल नहीं है
    [file-missing] { $problem-path } गायब है
    [file-inaccessible] { $problem-path } तक पहुंच नहीं हो सकती: { $technical-details }
    [check-shared-failed] यह जांचा नहीं जा सका कि { $problem-path } साझा है या नहीं: { $technical-details }
    [duplicate-path-in-plan] { $problem-path } के हटाने योजना में एक से अधिक पथ हैं; प्रभावित इकाइयों के लिए कोई फ़ाइल नहीं ले जाई गई
    [same-file-check-failed] यह जांचा नहीं जा सका कि { $problem-path } और { $problem-other } एक ही फ़ाइल हैं या नहीं: { $technical-details }; प्रभावित इकाइयों के लिए कोई फ़ाइल नहीं ले जाई गई
   *[raw] { $technical-details }
}{ $moved-kind ->
    [zero] { "" }
   *[nonzero] { "\u000A" }पहले से ट्रैश में ले जाई गईं:{ $moved }
}
library-trash-see-report = रिपोर्ट देखें
# problem-kind is a stable TrashProblem key; problem-path, problem-other, and
# problem-catalog-id are raw payloads; technical-details is the raw OS or
# service diagnostic. The "Technical details: " prefix matches the previous
# TechnicalDetails wrapper used at the refresh-error display site.
trash-problem-text = तकनीकी विवरण: { $problem-kind ->
    [refresh-failed] फ़ाइलें ले जाई गईं, लेकिन लाइब्रेरी ताज़ा करने में विफल: { $technical-details }
    [recheck-photo-failed] प्रोसेस करने से पहले फ़ोटो फिर से जांची नहीं जा सकी: { $technical-details }
    [changed-before-processing] प्रोसेस करने से पहले कैटलॉग या फ़ाइलें बदलीं. इसकी प्रविष्टियां रखीं गईं; ट्रैश क्रिया फिर कोशिश करें
    [catalog-changed-during-move] फ़ाइलें ले जाए जाते समय कैटलॉग बदला. इसकी प्रविष्टियां रखीं गईं; कोई और फ़ाइल नहीं ले जाई गई
    [recheck-catalog-failed] फ़ाइलें ले जाए जाते समय कैटलॉग फिर से नहीं जांचा जा सका: { $technical-details }. इसकी प्रविष्टियां रखीं गईं; कोई और फ़ाइल नहीं ले जाई गई
    [move-failed] { $problem-path } को ट्रैश में नहीं ले जाया जा सका: { $technical-details }
    [catalog-changed-retry] फ़ाइलें ले जाए जाते समय कैटलॉग बदला. इसकी प्रविष्टियां रखीं गईं; ट्रैश क्रिया फिर कोशिश करें
    [catalog-remove-failed] फ़ाइलें ट्रैश में ले जाई गईं, लेकिन कैटलॉग प्रविष्टियां हटाने में विफल: { $technical-details }
    [same-file-as-companion] मूल और उसका साथी एक ही फ़ाइल हैं
    [compare-companion-failed] मूल और उसके साथी की तुलना नहीं की जा सकी: { $technical-details }
    [inspect-sidecars-failed] { $problem-path } के लिए साइडकार जांचे नहीं जा सके: { $technical-details }
    [sidecar-cataloged-as-photo] साइडकार { $problem-path } फ़ोटो { $problem-other } के रूप में भी कैटलॉग किया गया है
    [check-sidecar-cataloged-failed] यह जांचा नहीं जा सका कि साइडकार { $problem-path } कैटलॉग किया गया है या नहीं: { $technical-details }
    [check-sidecar-ownership-failed] { $problem-path } के लिए साइडकार स्वामित्व जांचा नहीं जा सका: { $technical-details }
    [sidecar-shared] साइडकार { $problem-path } { $problem-other } द्वारा भी उपयोग होता है; इसे साझा करने वाली हर फ़ोटो चुनें
    [file-shared] { $problem-path } { $problem-other } (कैटलॉग ID { $problem-catalog-id }) द्वारा भी उपयोग होता है. इसे ट्रैश में ले जाने से पहले हर वर्चुअल कॉपी और संदर्भ चुनें
    [not-regular-file] { $problem-path } नियमित फ़ाइल नहीं है
    [file-missing] { $problem-path } गायब है
    [file-inaccessible] { $problem-path } तक पहुंच नहीं हो सकती: { $technical-details }
    [check-shared-failed] यह जांचा नहीं जा सका कि { $problem-path } साझा है या नहीं: { $technical-details }
    [duplicate-path-in-plan] { $problem-path } के हटाने योजना में एक से अधिक पथ हैं; प्रभावित इकाइयों के लिए कोई फ़ाइल नहीं ले जाई गई
    [same-file-check-failed] यह जांचा नहीं जा सका कि { $problem-path } और { $problem-other } एक ही फ़ाइल हैं या नहीं: { $technical-details }; प्रभावित इकाइयों के लिए कोई फ़ाइल नहीं ले जाई गई
   *[raw] { $technical-details }
}

# Library sidecar writing and re-import. Paths, property names, values, and
# reasons are raw. The *-kind arguments are "zero" or "nonzero".
library-save-sidecars = साइडकार में संपादन और मेटाडेटा सहेजें
library-save-sidecars-hint = हर फ़ोटो के बगल में XMP फ़ाइल बनाता या अपडेट करता है. अन्य एप्लिकेशन इससे रेटिंग, कीवर्ड, शीर्षक और अधिक पढ़ सकते हैं. संपादन शामिल हैं, लेकिन केवल Lumenark उन्हें समझता है
library-reimport-sidecars = साइडकार से मेटाडेटा फिर आयात करें…
library-error-find-sidecar-changes = साइडकार के लिए परिवर्तन खोजने में विफल: { $technical-details }
library-error-write-sidecars = साइडकार लिखने में विफल: { $technical-details }
library-status-sidecars-not-written = { $count ->
    [one] { $count } साइडकार नहीं लिखा गया, सेटिंग देखें
   *[other] { $count } साइडकार नहीं लिखे गए, सेटिंग देखें
}{ $details-kind ->
    [zero] { "" }
   *[nonzero] { ": " }{ $technical-details }
}
library-status-sidecars-unread = { $count ->
    [one] { $count } साइडकार अन्य मेटाडेटा के साथ ओवरराइट नहीं किया गया, सेटिंग देखें
   *[other] { $count } साइडकार अन्य मेटाडेटा के साथ ओवरराइट नहीं किए गए, सेटिंग देखें
}
library-error-sidecars-save-edits = साइडकार सहेजे नहीं गए, क्योंकि संपादन सहेजने में विफल रहा: { $technical-details }
library-status-saving-sidecars = साइडकार सहेजे जा रहे हैं…
library-error-save-sidecars = साइडकार सहेजने में विफल: { $technical-details }
library-status-sidecars-saved = साइडकार: { $saved } सहेजे गए{ $empty-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $empty } सहेजने के लिए कुछ नहीं के साथ
}{ $copies-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $copies } सहेजे नहीं गए, क्योंकि वर्चुअल कॉपी का कोई साइडकार नहीं होता
}{ $unread-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $unread } अन्य मेटाडेटा के साथ ओवरराइट नहीं किए गए
}{ $failed-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $failed } विफल
}{ $details-kind ->
    [zero] { "" }
   *[nonzero] { ": " }{ $technical-details }
}
library-overwrite-question = { $count ->
    [one] { $count } फ़ोटो
   *[other] { $count } फ़ोटो
} के साइडकार ओवरराइट करें?
library-overwrite-text = इन फ़ाइलों में रेटिंग, कीवर्ड, शीर्षक, या संपादन हैं जो लाइब्रेरी में नहीं हैं. अगर आप फ़ाइलें ओवरराइट करते हैं तो वे मानक मान खो सकते हैं. उन्हें रखने के लिए, रद्द करें और पहले मेटाडेटा फिर आयात करें. अन्य एप्लिकेशन के संपादन फ़ाइलों में रहते हैं. अज्ञात या नई टिप्पणियां अभी भी ओवरराइटिंग रोकती हैं; उन्हें स्पष्ट रूप से फिर आयात करें ताकि थ्रेड मर्ज हो सकें.
action-overwrite = ओवरराइट करें
library-error-overwrite-sidecars = साइडकार ओवरराइट करने में विफल: { $technical-details }
library-overwrite-sidecars-question = साइडकार ओवरराइट करें?
library-overwrite-sidecars-text = केवल इन फ़ाइलों में मौजूद रेटिंग, कीवर्ड, शीर्षक, और अन्य मानक मान खो सकते हैं. अन्य एप्लिकेशन के संपादन फ़ाइलों में रहते हैं. अज्ञात या नई टिप्पणियां अभी भी ओवरराइटिंग रोकती हैं और थ्रेड मर्ज करने के लिए स्पष्ट फिर-आयात चाहिए.
library-reimport-question = साइडकार से मेटाडेटा फिर आयात करें?
library-reimport-text = लाइब्रेरी में मानक मेटाडेटा, जैसे रेटिंग और कीवर्ड, XMP साइडकार वालों से बदल दिया जाता है. इसे वापस नहीं लिया जा सकता. संपादन केवल तभी बदले जाते हैं जब Lumenark ने उन्हें लिखा था, और इतिहास में रहते हैं. टिप्पणियां स्थिर ID और संशोधन से मर्ज होती हैं, बदली नहीं जातीं; अपठनीय टिप्पणी लिफ़ाफ़े रिपोर्ट किए जाते हैं और आंशिक रूप से आयात नहीं होते.
action-reimport = फिर आयात करें
library-reimport-preview-question = { $count ->
    [one] { $count } फ़ोटो
   *[other] { $count } फ़ोटो
} फिर आयात करें?
library-reimport-preview-text = मानक और कस्टम मेटाडेटा इस फिर-आयात से बदले जाते हैं. टिप्पणियां स्थिर ID और संशोधन से मर्ज होती हैं, इसलिए किसी भी ओर की अद्वितीय प्रविष्टियां बच जाती हैं; अपठनीय लिफ़ाफ़ा उसके प्रविष्टियों को आंशिक आयात किए बिना रिपोर्ट किया जाता है. विदेशी डेवलप मैपिंग और सभी संगतता समस्याओं की समीक्षा करें. पुष्टि की गई विदेशी मैपिंग केवल उनके संबंधित वैश्विक नियंत्रण बदलती हैं; असंबंधित डेवलप संपादन और विदेशी XMP सुरक्षित रहते हैं.
library-error-preview-reimport = फिर-आयात का प्रीव्यू करने में विफल: { $technical-details }
library-error-reimport = मेटाडेटा फिर आयात करने में विफल: { $technical-details }
library-status-reimport = मेटाडेटा: { $replaced } फिर आयात किए गए{ $without-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $without } बिना साइडकार के
}{ $orphaned-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $orphaned } बिना संपादन के, जो हटाई गई कॉपी के हैं
}{ $developed-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $developed } विदेशी डेवलप मैपिंग
}{ $comments-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $comments } टिप्पणियों के साथ आयात नहीं हुईं
}{ $failed-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $failed } विफल
}{ $details-kind ->
    [zero] { "" }
   *[nonzero] { ": " }{ $technical-details }
}
library-sidecar-native-graph = मूल Lumenark ग्राफ़ विदेशी सेटिंग पर प्राथमिकता रखता है.
library-sidecar-custom-metadata = कस्टम मेटाडेटा
library-sidecar-custom-metadata-issue = { $field }: { $kind ->
    [invalid-envelope] अमान्य कस्टम-मेटाडेटा लिफ़ाफ़ा
    [unsupported-version] असमर्थित कस्टम-मेटाडेटा संस्करण
    [invalid-definition] अमान्य कस्टम-फ़ील्ड परिभाषा
    [unsupported-definition] असमर्थित कस्टम-फ़ील्ड परिभाषा
    [definition-conflict] विरोधाभासी कस्टम-फ़ील्ड परिभाषा
    [duplicate-field] डुप्लिकेट कस्टम फ़ील्ड
   *[invalid-value] अमान्य कस्टम-फ़ील्ड मान
}
library-sidecar-comments-not-imported = टिप्पणियां आयात नहीं हुईं: { $reason }
library-sidecar-assumed-process = माना गया Process 2012
library-sidecar-unknown-process = अज्ञात
library-sidecar-mapping-summary = { $source } — मैपिंग v{ $mapping-version }, प्रोसेस { $process }. पैरामीटर मैपिंग पिक्सेल-पहचान की गारंटी नहीं हैं.
library-sidecar-not-read = साइडकार पढ़े नहीं गए
library-sidecar-settings-text = फ़ोटो के बगल में XMP साइडकार लिखें
library-sidecar-settings-hint = अन्य एप्लिकेशन उनसे रेटिंग, कीवर्ड, शीर्षक और अधिक पढ़ सकते हैं. संपादन शामिल हैं, लेकिन केवल Lumenark उन्हें समझता है. यह लाइब्रेरी में पहले से मौजूद फ़ोटो के लिए भी फ़ाइलें बनाता है.
library-sidecar-naming = नई फ़ाइलों के नाम
library-sidecar-naming-with-extension = photo.cr3.xmp (darktable, digiKam)
library-sidecar-naming-without-extension = photo.xmp (Lightroom, Capture One)
library-sidecar-writing = साइडकार लिखे जा रहे हैं…
library-sidecar-missing-photos = { $count ->
    [one] { $count } फ़ोटो नहीं मिली. साइडकार लिखने के लिए उनकी ड्राइव कनेक्ट करें.
   *[other] { $count } फ़ोटो नहीं मिलीं. साइडकार लिखने के लिए उनकी ड्राइव कनेक्ट करें.
}
library-sidecar-not-written = नहीं लिखा गया
library-sidecar-unread-title = ऐसा मेटाडेटा है जो लाइब्रेरी में नहीं है
library-sidecar-unread-hint = इसे रखने के लिए, लाइब्रेरी में फ़ोटो चुनें और उनका मेटाडेटा फिर आयात करें.
action-try-again = फिर कोशिश करें
library-sidecar-overwrite = ओवरराइट करें…

# Library gallery feedback. Author and gallery names are user content.
library-feedback-new = गैलरी से नई प्रतिक्रिया: { $count ->
    [one] { $count } फ़ोटो
   *[other] { $count } फ़ोटो
}
library-error-feedback-ask = गैलरी की प्रतिक्रिया पूछने में विफल: { $technical-details }
library-error-feedback-store = परिवर्तन संग्रहीत करने में विफल: { $technical-details }
library-status-feedback-hidden = आगंतुक इसे अब नहीं देखते
library-status-feedback-shown = आगंतुक इसे फिर देखते हैं
library-error-feedback-change-visible = आगंतुक क्या देखते हैं वह बदलने में विफल: { $technical-details }
library-error-feedback-change-visible-not-found = आगंतुक क्या देखते हैं वह बदलने में विफल: Hub यह नहीं कर सका: Hub इसे नहीं जानता
library-status-feedback-one-new = आपकी गैलरी में एक नई टिप्पणी या रेटिंग
library-status-feedback-new = आपकी गैलरी में { $count } नई टिप्पणियां या रेटिंग
library-error-feedback-store-gallery = गैलरी की प्रतिक्रिया संग्रहीत करने में विफल: { $technical-details }
library-error-feedback-read = गैलरी की प्रतिक्रिया पढ़ने में विफल: { $technical-details }
library-error-feedback-store-seen = आपने जो देखा वह संग्रहीत करने में विफल: { $technical-details }
library-status-feedback-busy = Lumenark Hub से पूछ रहा है. थोड़ी देर में फिर कोशिश करें
library-status-feedback-connect-hub = पहले Hub से कनेक्ट करें, सहयोग पेज पर सेटिंग में
library-feedback-from-galleries = गैलरी से
library-feedback-average = ★ { $count } आगंतुकों से { $average }
action-use = उपयोग करें
library-feedback-use-hint = फ़ोटो को खुद वही दें
library-feedback-used-hint = फ़ोटो को आपसे वही मिला है
library-feedback-visitor = आगंतुक
library-feedback-author-hint = “{ $author }”, गैलरी “{ $gallery }” के आगंतुक, { $time }
library-feedback-new-badge = नई
library-feedback-gallery = गैलरी “{ $gallery }”
library-feedback-hidden = छिपी हुई
action-show-again = फिर दिखाएं
library-feedback-show-again-hint = गैलरी के सभी आगंतुक इसे फिर देखते हैं
action-hide = छिपाएं
library-feedback-hide-hint = गैलरी का कोई आगंतुक इसे अब नहीं देखता

# Library shared projects. Project, member, and author names are user content;
# { $problem } and { $reason } are raw service diagnostics. { $rights } is a
# stable app-side key; the *-kind arguments are stable app-side keys.
library-status-shared-no-access = आपके पास अब “{ $name }” तक पहुंच नहीं है. यह इस कंप्यूटर पर रहती है जब तक आप इसे हटाते नहीं
library-status-received-changes = “{ $name }” में { $count ->
    [one] { $count } फ़ोटो
   *[other] { $count } फ़ोटो
} के परिवर्तन मिले
library-status-removed-for-everyone = किसी ने सभी के लिए { $count ->
    [one] { $count } फ़ोटो
   *[other] { $count } फ़ोटो
} हटा दीं. फ़ाइलें ट्रैश में हैं
library-error-read-shared-projects = साझा प्रोजेक्ट पढ़ने में विफल: { $technical-details }
library-error-shared-not-synced = साझा प्रोजेक्ट सिंक नहीं हैं: { $technical-details }
library-shared-removed-by = { $by } ने इस फ़ोटो को साझा प्रोजेक्ट से हटाया
library-shared-removed-note = यह अभी भी इस कंप्यूटर पर है. आप इसके साथ जो करते हैं वह दूसरों को नहीं भेजा जाता.
library-shared-removed-hint = इसके साझा संपादन, रेटिंग और विवरण रीसेट किए गए थे
library-shared-bring-back = संपादन वापस लाएं
library-shared-remove-here = यहां भी हटाएं…
library-shared-newer-edits = किसी ने इस फ़ोटो को Lumenark के नए संस्करण से संपादित किया. इसे देखने के लिए Lumenark अपडेट करें. तब तक, आपके संपादन इस कंप्यूटर पर रहते हैं.
library-error-bring-edits-back = संपादन वापस लाने में विफल: { $technical-details }
library-status-edits-back = संपादन वापस हैं. आप उन्हें इतिहास में वापस ले सकते हैं
library-shared-limits-view = आप साझा प्रोजेक्ट की इस फ़ोटो को केवल देख सकते हैं. इसे संपादित करने के लिए, एक वर्चुअल कॉपी बनाएं, जिसे दूसरे नहीं देखते, या प्रोजेक्ट के मालिक से अनुमति मांगें.
library-shared-limits-comment = आप साझा प्रोजेक्ट की इस फ़ोटो पर टिप्पणी कर सकते हैं, और इसे रेट कर सकते हैं. इसे संपादित करने के लिए, एक वर्चुअल कॉपी बनाएं, जिसे दूसरे नहीं देखते, या प्रोजेक्ट के मालिक से अनुमति मांगें.
library-note-for-others-delete =  साझा प्रोजेक्ट वाले दूसरों को बताया जाता है, और उन्हें मिली फ़ाइलें उनके ट्रैश में जाती हैं.
library-note-for-others-keep =  साझा प्रोजेक्ट वाले दूसरों को बताया जाता है, और उनकी फ़ाइलें भी रहती हैं.
library-error-retry-sync = फिर कोशिश करने में विफल: { $technical-details }
library-sign-synced = साझा, सिंक किया गया
library-sign-busy = साझा, सिंक हो रहा है
library-sign-off = साझा, ऑफ़लाइन
library-sign-attention = साझा, ध्यान चाहिए
library-sign-ended = आपके पास अब इस प्रोजेक्ट तक पहुंच नहीं है. यह इस कंप्यूटर पर रहती है जब तक आप इसे हटाते नहीं
library-sign-conflict-one = आपने और किसी और ने एक ही मान बदला. तय करने के लिए क्लिक करें
library-sign-conflicts = आपने और दूसरों ने एक ही { $count } मान बदले. तय करने के लिए क्लिक करें
library-sign-refused = { $count ->
    [one] Hub ने { $count } परिवर्तन स्वीकार नहीं किया
   *[other] Hub ने { $count } परिवर्तन स्वीकार नहीं किए
}
library-sign-too-new = किसी ने Lumenark के नए संस्करण से फ़ोटो संपादित कीं. उन्हें देखने के लिए इसे अपडेट करें
library-sign-hub-off = Lumenark Hub बंद है, या यह प्रोजेक्ट किसी अन्य पर है{ $waiting-kind ->
    [zero] { "" }
    [one] { ". एक फ़ोटो या फ़ोल्डर भेजे जाने की प्रतीक्षा कर रहा है" }
   *[many] { ". " }{ $waiting } फ़ोटो या फ़ोल्डर भेजे जाने की प्रतीक्षा कर रहे हैं
}
library-sign-problem = { $problem }{ $waiting-kind ->
    [zero] { "" }
    [one] { ". एक फ़ोटो या फ़ोल्डर भेजे जाने की प्रतीक्षा कर रहा है" }
   *[many] { ". " }{ $waiting } फ़ोटो या फ़ोल्डर भेजे जाने की प्रतीक्षा कर रहे हैं
}
library-sign-trash-problem = किसी ने सभी के लिए फ़ोटो हटाईं, लेकिन { $problem-kind ->
    [refresh-failed] फ़ाइलें ले जाई गईं, लेकिन लाइब्रेरी ताज़ा करने में विफल: { $technical-details }
    [recheck-photo-failed] प्रोसेस करने से पहले फ़ोटो फिर से जांची नहीं जा सकी: { $technical-details }
    [changed-before-processing] प्रोसेस करने से पहले कैटलॉग या फ़ाइलें बदलीं. इसकी प्रविष्टियां रखीं गईं; ट्रैश क्रिया फिर कोशिश करें
    [catalog-changed-during-move] फ़ाइलें ले जाए जाते समय कैटलॉग बदला. इसकी प्रविष्टियां रखीं गईं; कोई और फ़ाइल नहीं ले जाई गई
    [recheck-catalog-failed] फ़ाइलें ले जाए जाते समय कैटलॉग फिर से नहीं जांचा जा सका: { $technical-details }. इसकी प्रविष्टियां रखीं गईं; कोई और फ़ाइल नहीं ले जाई गई
    [move-failed] { $problem-path } को ट्रैश में नहीं ले जाया जा सका: { $technical-details }
    [catalog-changed-retry] फ़ाइलें ले जाए जाते समय कैटलॉग बदला. इसकी प्रविष्टियां रखीं गईं; ट्रैश क्रिया फिर कोशिश करें
    [catalog-remove-failed] फ़ाइलें ट्रैश में ले जाई गईं, लेकिन कैटलॉग प्रविष्टियां हटाने में विफल: { $technical-details }
    [same-file-as-companion] मूल और उसका साथी एक ही फ़ाइल हैं
    [compare-companion-failed] मूल और उसके साथी की तुलना नहीं की जा सकी: { $technical-details }
    [inspect-sidecars-failed] { $problem-path } के लिए साइडकार जांचे नहीं जा सके: { $technical-details }
    [sidecar-cataloged-as-photo] साइडकार { $problem-path } फ़ोटो { $problem-other } के रूप में भी कैटलॉग किया गया है
    [check-sidecar-cataloged-failed] यह जांचा नहीं जा सका कि साइडकार { $problem-path } कैटलॉग किया गया है या नहीं: { $technical-details }
    [check-sidecar-ownership-failed] { $problem-path } के लिए साइडकार स्वामित्व जांचा नहीं जा सका: { $technical-details }
    [sidecar-shared] साइडकार { $problem-path } { $problem-other } द्वारा भी उपयोग होता है; इसे साझा करने वाली हर फ़ोटो चुनें
    [file-shared] { $problem-path } { $problem-other } (कैटलॉग ID { $problem-catalog-id }) द्वारा भी उपयोग होता है. इसे ट्रैश में ले जाने से पहले हर वर्चुअल कॉपी और संदर्भ चुनें
    [not-regular-file] { $problem-path } नियमित फ़ाइल नहीं है
    [file-missing] { $problem-path } गायब है
    [file-inaccessible] { $problem-path } तक पहुंच नहीं हो सकती: { $technical-details }
    [check-shared-failed] यह जांचा नहीं जा सका कि { $problem-path } साझा है या नहीं: { $technical-details }
    [duplicate-path-in-plan] { $problem-path } के हटाने योजना में एक से अधिक पथ हैं; प्रभावित इकाइयों के लिए कोई फ़ाइल नहीं ले जाई गई
    [same-file-check-failed] यह जांचा नहीं जा सका कि { $problem-path } और { $problem-other } एक ही फ़ाइल हैं या नहीं: { $technical-details }; प्रभावित इकाइयों के लिए कोई फ़ाइल नहीं ले जाई गई
   *[raw] { $technical-details }
}
library-sign-waiting-files = साझा. दूसरे कंप्यूटर से { $count ->
    [one] { $count } फ़ोटो
   *[other] { $count } फ़ोटो
} की फ़ाइलों की प्रतीक्षा
library-sign-synced-time = साझा. सब कुछ सिंक है{ $time-kind ->
    [zero] { "" }
   *[nonzero] { ", अंतिम " }{ $time }
}
library-sign-syncing = साझा. सिंक हो रहा है{ $waiting-kind ->
    [zero] { "" }
    [one] { ". एक फ़ोटो या फ़ोल्डर भेजे जाने की प्रतीक्षा कर रहा है" }
   *[many] { ". " }{ $waiting } फ़ोटो या फ़ोल्डर भेजे जाने की प्रतीक्षा कर रहे हैं
}

# Library awaited-photo previews.
library-awaited-video-short = इस कंप्यूटर पर नहीं
library-awaited-video-long = यह वीडियो किसी अन्य कंप्यूटर पर है. इस प्रोजेक्ट में केवल फ़ोटो के प्रीव्यू साझा होते हैं
library-awaited-no-file-short = फ़ाइल अभी यहां नहीं है
library-awaited-no-file-long = फ़ाइल किसी अन्य कंप्यूटर पर है. वहां Lumenark खुला होने पर यह आती है
library-awaited-outdated-short = नए प्रीव्यू की प्रतीक्षा
library-awaited-outdated-long = प्रीव्यू बनने के बाद किसी ने इस फ़ोटो को संपादित किया. मूल वाली कंप्यूटर पर Lumenark खुला होने पर नया आता है
library-awaited-preview-short = प्रीव्यू
library-awaited-preview-original-long = मूल रास्ते में है. यहां आने पर आप फ़ोटो संपादित कर सकते हैं
library-awaited-preview-only-long = इस प्रोजेक्ट में केवल प्रीव्यू साझा होते हैं. आप फ़ोटो को रेट और वर्णन कर सकते हैं, लेकिन संपादित नहीं कर सकते

# Library shared-projects window. { $rights } and { $field } are stable
# app-side keys.
library-rights-name = { $rights ->
    [owner] आपकी
    [edit] आप संपादित कर सकते हैं
    [comment-and-rate] आप टिप्पणी और रेट कर सकते हैं
   *[view] आप देख सकते हैं
}
library-connect-hub = पहले Hub से कनेक्ट करें, सहयोग पेज पर सेटिंग में
library-connect-hub-page = पहले Hub से कनेक्ट करें, सहयोग पेज पर सेटिंग में.
library-shared-projects-title = साझा प्रोजेक्ट
library-shared-on-this-computer = इस कंप्यूटर पर
library-shared-none-can-share = कोई नहीं. प्रोजेक्ट साझा करने के लिए, उसके मेनू में “साझा करें…” चुनें.
library-shared-none-cannot-share = कोई नहीं. प्रोजेक्ट में भाग लेने के लिए, निमंत्रण का कोड दर्ज करें.
library-waiting-for-hub = Hub की प्रतीक्षा…
library-shared-too-large = { $count ->
    [one] { $count } फ़ोटो
   *[other] { $count } फ़ोटो
} भेजी नहीं जा सकतीं, क्योंकि Hub इस आकार की फ़ाइलें नहीं लेता
library-shared-show-photos = फ़ोटो दिखाएं
library-shared-decide = तय करें…
library-shared-delete-received = मिली फ़ाइलें हटाएं…
library-shared-keep-normal = सामान्य प्रोजेक्ट के रूप में रखें…
library-shared-keep-only-here = केवल यहां रखें
library-shared-keep-only-here-hint = Hub ने जो परिवर्तन स्वीकार नहीं किए उन्हें न भेजें. दूसरे उन्हें नहीं देखते
library-shared-only-in-hub = केवल Hub में
library-shared-none-other = कोई नहीं. जो प्रोजेक्ट आप किसी अन्य कंप्यूटर पर साझा करते हैं या जुड़ते हैं वे यहां दिखाई देते हैं.
library-shared-add-to-computer = इस कंप्यूटर में जोड़ें
library-shared-join-with-code = कोड से जुड़ें
library-shared-code-hint = निमंत्रण का कोड
library-shared-join = जुड़ें
library-share-question = “{ $name }” साझा करें?
library-share-question-text = { $count ->
    [one] { $count } फ़ोटो
   *[other] { $count } फ़ोटो
} अपने संपादन, रेटिंग, कीवर्ड, विवरण, स्थान और टिप्पणियों के साथ { $server } को भेजी जाती हैं, और बाद के परिवर्तन भी. जो कोई यह Hub चलाता है उन्हें देख सकता है.
library-share-send-originals = मूल फ़ाइलें भेजें
library-share-originals-hint = दूसरे फ़ोटो संपादित कर सकते हैं, और सभी संपादन तुरंत देख सकते हैं.
library-share-previews-hint = दूसरों को केवल छोटी तस्वीरें मिलती हैं, जिन्हें वे रेट और वर्णन कर सकते हैं.
library-share-files-hint = इस कंप्यूटर पर Lumenark खुला होने पर फ़ाइलें भेजी जाती हैं.
action-share = साझा करें
library-stop-sharing-question = साझा करना रोकें?
library-stop-sharing-text = यह सभी फ़ोटो और संपादन के साथ इस कंप्यूटर पर सामान्य प्रोजेक्ट बन जाता है. जो परिवर्तन अभी तक नहीं भेजे गए वे केवल यहां रहते हैं.{ $without-kind ->
    [zero] { "" }
   *[nonzero] { "\u000A\u000A" }{ $without ->
        [one] { $without } फ़ोटो
       *[other] { $without } फ़ोटो
    } के मूल इस कंप्यूटर पर नहीं हैं. वे अब नहीं आएंगे, और इसके बाद उनका कोई प्रीव्यू नहीं होगा.
}
library-stop-sharing-accept = साझा करना रोकें
library-stop-for-everybody = सभी के लिए
library-stop-for-everybody-hint = दूसरों के पास जो है वह रहता है, लेकिन कोई और परिवर्तन नहीं मिलता.
library-leave-question = प्रोजेक्ट छोड़ें?
library-leave-text = आपको किसी भी कंप्यूटर पर कोई और परिवर्तन नहीं मिलता. मालिक आपको फिर आमंत्रित कर सकता है. आपके जो परिवर्तन अभी तक नहीं भेजे गए वे केवल यहां रहते हैं.
action-leave = छोड़ें
library-leave-delete-received = जो मुझे मिला वह हटाएं
library-leave-delete-hint = दूसरों की फ़ाइलें ट्रैश में जाती हैं, और उनकी फ़ोटो और उनके आपके संपादन लाइब्रेरी से हटा दिए जाते हैं. आप इसे Lumenark में वापस नहीं ले सकते. जो फ़ोटो आपने जोड़ीं वे रहती हैं.
library-leave-keep-hint = यह सभी फ़ोटो और संपादन के साथ इस कंप्यूटर पर सामान्य प्रोजेक्ट बन जाता है.
library-delete-received-question = मिली फ़ाइलें हटाएं?
library-delete-received-text = दूसरों की { $count ->
    [one] { $count } फ़ोटो
   *[other] { $count } फ़ोटो
} की फ़ाइलें ट्रैश में जाती हैं. फ़ोटो और उनके आपके संपादन लाइब्रेरी से हटा दिए जाते हैं. आप इसे Lumenark में वापस नहीं ले सकते. जो फ़ोटो आपने जोड़ीं वे रहती हैं.
library-keep-normal-question = इसे सामान्य प्रोजेक्ट के रूप में रखें?
library-keep-normal-text = सभी फ़ोटो और संपादन रहते हैं. यह अब साझा प्रोजेक्ट से जुड़ा नहीं है.
action-keep = रखें
library-status-project-shared = “{ $name }” साझा है
library-error-share-project = प्रोजेक्ट साझा करने में विफल: { $technical-details }
library-status-project-not-shared = प्रोजेक्ट अब इस कंप्यूटर पर साझा नहीं है
library-error-stop-sharing = साझा करना रोकने में विफल: { $technical-details }
library-status-project-already-here = यह प्रोजेक्ट पहले से इस कंप्यूटर पर है
library-status-receiving-project = “{ $name }” मिल रहा है
library-error-add-project = प्रोजेक्ट जोड़ने में विफल: { $technical-details }
library-error-leave-project = प्रोजेक्ट छोड़ने में विफल: { $technical-details }
library-status-moving-received-files = मिली फ़ाइलें ट्रैश में ले जाई जा रही हैं…
library-error-delete-received-files = मिली फ़ाइलें हटाने में विफल: { $technical-details }
library-error-received-not-deleted = { $count ->
    [one] { $count } फ़ोटो
   *[other] { $count } फ़ोटो
} हटाई नहीं जा सकीं और लाइब्रेरी में रहती हैं: { $problem-kind ->
    [refresh-failed] फ़ाइलें ले जाई गईं, लेकिन लाइब्रेरी ताज़ा करने में विफल: { $technical-details }
    [recheck-photo-failed] प्रोसेस करने से पहले फ़ोटो फिर से जांची नहीं जा सकी: { $technical-details }
    [changed-before-processing] प्रोसेस करने से पहले कैटलॉग या फ़ाइलें बदलीं. इसकी प्रविष्टियां रखीं गईं; ट्रैश क्रिया फिर कोशिश करें
    [catalog-changed-during-move] फ़ाइलें ले जाए जाते समय कैटलॉग बदला. इसकी प्रविष्टियां रखीं गईं; कोई और फ़ाइल नहीं ले जाई गई
    [recheck-catalog-failed] फ़ाइलें ले जाए जाते समय कैटलॉग फिर से नहीं जांचा जा सका: { $technical-details }. इसकी प्रविष्टियां रखीं गईं; कोई और फ़ाइल नहीं ले जाई गई
    [move-failed] { $problem-path } को ट्रैश में नहीं ले जाया जा सका: { $technical-details }
    [catalog-changed-retry] फ़ाइलें ले जाए जाते समय कैटलॉग बदला. इसकी प्रविष्टियां रखीं गईं; ट्रैश क्रिया फिर कोशिश करें
    [catalog-remove-failed] फ़ाइलें ट्रैश में ले जाई गईं, लेकिन कैटलॉग प्रविष्टियां हटाने में विफल: { $technical-details }
    [same-file-as-companion] मूल और उसका साथी एक ही फ़ाइल हैं
    [compare-companion-failed] मूल और उसके साथी की तुलना नहीं की जा सकी: { $technical-details }
    [inspect-sidecars-failed] { $problem-path } के लिए साइडकार जांचे नहीं जा सके: { $technical-details }
    [sidecar-cataloged-as-photo] साइडकार { $problem-path } फ़ोटो { $problem-other } के रूप में भी कैटलॉग किया गया है
    [check-sidecar-cataloged-failed] यह जांचा नहीं जा सका कि साइडकार { $problem-path } कैटलॉग किया गया है या नहीं: { $technical-details }
    [check-sidecar-ownership-failed] { $problem-path } के लिए साइडकार स्वामित्व जांचा नहीं जा सका: { $technical-details }
    [sidecar-shared] साइडकार { $problem-path } { $problem-other } द्वारा भी उपयोग होता है; इसे साझा करने वाली हर फ़ोटो चुनें
    [file-shared] { $problem-path } { $problem-other } (कैटलॉग ID { $problem-catalog-id }) द्वारा भी उपयोग होता है. इसे ट्रैश में ले जाने से पहले हर वर्चुअल कॉपी और संदर्भ चुनें
    [not-regular-file] { $problem-path } नियमित फ़ाइल नहीं है
    [file-missing] { $problem-path } गायब है
    [file-inaccessible] { $problem-path } तक पहुंच नहीं हो सकती: { $technical-details }
    [check-shared-failed] यह जांचा नहीं जा सका कि { $problem-path } साझा है या नहीं: { $technical-details }
    [duplicate-path-in-plan] { $problem-path } के हटाने योजना में एक से अधिक पथ हैं; प्रभावित इकाइयों के लिए कोई फ़ाइल नहीं ले जाई गई
    [same-file-check-failed] यह जांचा नहीं जा सका कि { $problem-path } और { $problem-other } एक ही फ़ाइल हैं या नहीं: { $technical-details }; प्रभावित इकाइयों के लिए कोई फ़ाइल नहीं ले जाई गई
   *[raw] { $technical-details }
}
library-status-removed-others = इस कंप्यूटर से दूसरों की हटाई गईं { $count ->
    [one] { $count } फ़ोटो
   *[other] { $count } फ़ोटो
}
library-status-changes-stay-here = ये परिवर्तन केवल इस कंप्यूटर पर रहते हैं
library-error-keep-changes = परिवर्तन रखने में विफल: { $technical-details }
library-error-store-project-settings = प्रोजेक्ट की सेटिंग संग्रहीत करने में विफल: { $technical-details }
library-member-rights = { $rights ->
    [view] देखें
    [comment-and-rate] टिप्पणी और रेट
    [edit] संपादित करें
   *[owner] मालिक
}
library-member-rights-hint = { $rights ->
    [view] वे सभी संपादन के साथ फ़ोटो देखते हैं, और फ़ाइलें पाते हैं.
    [comment-and-rate] वे टिप्पणी भी लिख सकते हैं, तारे दे सकते हैं, और रंग लेबल सेट कर सकते हैं.
   *[edit] वे सब कुछ बदल सकते हैं, और फ़ोटो जोड़ और हटा भी सकते हैं.
}
library-members-owner-only = केवल प्रोजेक्ट का मालिक लोगों को आमंत्रित और हटा सकता है.
library-members-delete-files = सभी के लिए फ़ाइलें हटाएं
library-members-delete-files-hint = अगर कोई प्रोजेक्ट से फ़ोटो हटाता है, तो दूसरों को मिली फ़ाइल उनके ट्रैश में जाती है. जो फ़ाइलें उन्होंने खुद जोड़ीं वे हमेशा रहती हैं, और वे फ़ोटो भी जिनके परिवर्तन अभी तक नहीं भेजे गए. इसके बिना, मिली फ़ाइलें कभी नहीं हटाई जातीं.
library-members-header = सदस्य
action-refresh = ताज़ा करें
library-members-nobody = किसी और के पास पहुंच नहीं है.
library-members-since = { $date } से
library-members-remove = हटाएं…
library-members-invite = किसी को आमंत्रित करें
library-members-no-permissions = Hub के इस संस्करण में अनुमतियां नहीं हैं, इसलिए आप जिन्हें आमंत्रित करते हैं वे सब कुछ बदल सकते हैं. वे क्या कर सकते हैं यह चुनने के लिए Hub अपडेट करें.
library-members-they-can = वे कर सकते हैं
library-members-create-code = कोड बनाएं
library-members-invitation-text = एक व्यक्ति के लिए, “{ $rights }” अनुमति के साथ. यह { $minutes } और मिनट तक काम करता है.
library-members-invitation-hint = उन्हें Hub का पता भी चाहिए. वे दोनों सेटिंग में, सहयोग पेज पर दर्ज करते हैं, या केवल कोड “साझा प्रोजेक्ट” में अगर वे पहले से इस Hub का उपयोग करते हैं.
library-members-title = “{ $name }” में लोग
library-members-remove-question = { $name } को प्रोजेक्ट से हटाएं?
library-members-remove-text = उन्हें किसी भी कंप्यूटर पर कोई और परिवर्तन नहीं मिलता. जो फ़ाइलें और संपादन उन्हें पहले मिल चुके वे उनके पास रहते हैं, और कोई उन्हें वापस नहीं ले सकता.
library-conflict-field = { $field ->
    [edits] संपादन
    [rating] रेटिंग
    [color] रंग लेबल
    [flag] फ़्लैग
    [title] शीर्षक
    [caption] कैप्शन
    [creator] निर्माता
    [copyright] कॉपीराइट
    [location] स्थान
    [capture-time] कैप्चर समय
    [custom] कस्टम फ़ील्ड
    [name] नाम
   *[value] मान
}
library-conflict-value-none = कोई नहीं
library-conflict-value-rating = 5 में से { $value } तारे
library-conflict-value-rejected = अस्वीकृत
library-conflict-value-picked = चुनी हुई
library-conflict-value-removed = हटाई गई
library-conflicts-title = आपके और दूसरों द्वारा बदला गया
library-conflicts-text = आपने और किसी और ने एक ही समय ये मान बदले. आपके तय करने तक आपकी फ़ोटो आपके मान रखती हैं, और दूसरे उनके.
library-conflicts-keep-mine = मेरे सभी रखें…
library-conflicts-use-theirs = उनके सभी उपयोग करें…
library-conflicts-field-of = { $name } का { $field }
library-conflicts-you = आप
library-conflicts-keep-mine-button = मेरा रखें
library-conflicts-use-theirs-button = उनके उपयोग करें
library-conflicts-use-all-question = दूसरों के { $count } मान उपयोग करें?
library-conflicts-keep-all-question = अपने { $count } मान रखें?
library-conflicts-use-all-text = आपके बदल दिए जाते हैं. आपके संपादन फ़ोटो के इतिहास में रहते हैं, लेकिन आपकी रेटिंग, लेबल और विवरण वापस नहीं लाए जा सकते.
library-conflicts-keep-all-text = वे सभी कंप्यूटरों पर दूसरों वालों की जगह लेते हैं. संपादन फ़ोटो के इतिहास में रहते हैं.
library-conflicts-use-for-all = सभी के लिए उपयोग करें
library-error-read-conflicts = आपको क्या तय करना है वह पढ़ने में विफल: { $technical-details }
library-error-store-decision = आपका निर्णय संग्रहीत करने में विफल: { $technical-details }

# Import progress, reports, views, and history merged from the parent branch.
import-summary = { $state ->
    [pending] आयात शुरू नहीं हुआ
    [running] आयात चल रहा है
    [interrupted] आयात बाधित
    [failed] आयात विफल
    [cancelled] आयात रुका
   *[completed] आयात समाप्त
}: { $added } जोड़े गए{ $combined-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $combined } JPEG RAW के साथ मिलाए गए
}{ $duplicates-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $duplicates } पहले से लाइब्रेरी में
}{ $found-again-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $found-again } फिर मिले
}{ $replaced-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $replaced } बदले गए
}{ $with-sidecar-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $with-sidecar } XMP साइडकार के साथ
}{ $unsupported-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $unsupported } अन्य फ़ॉर्मेट में छोड़े गए
}{ $failed-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $failed } विफल
}{ $not-removed-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $not-removed } स्रोत से नहीं हटाए गए
}{ $developed-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $developed } विदेशी डेवलप मैपिंग के साथ
}{ $left-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $left } बचीं
}

import-report-title = आयात रिपोर्ट

import-report-not-imported = आयात नहीं हुईं

import-report-not-removed = आयात हुईं, लेकिन अभी भी कैमरे या कार्ड पर

import-report-failed-sidecars = अपने XMP साइडकार के बिना आयात हुईं

import-report-comment-issues = टिप्पणियों के बिना आयात हुईं (मानक मेटाडेटा रखा गया)

import-report-foreign-edits-title = अन्य एप्लिकेशन के संपादन मिले

import-report-foreign-edits-description = समर्थित वैश्विक फ़ील्ड संभव होने पर आयात की जाती हैं. विदेशी XMP फ़ाइलों में रहता है.

import-report-foreign-edit-count = { $name }: { $count ->
    [one] { $count } फ़ोटो
   *[other] { $count } फ़ोटो
}

import-report-develop-title = विदेशी डेवलप संगतता

import-report-develop-summary = { $image } — { $source } (मैपिंग v{ $mapping-version }, प्रोसेस { $process-kind ->
    [version] { $process }
    [assumed-2012] माना गया Process 2012
   *[unknown] अज्ञात
})

import-report-develop-counts = { $mapped } मैप किए गए, { $changed } बदले गए; { $applied ->
    [applied] लागू
   *[not-applied] लागू नहीं
}

status-importing-photos = फ़ोटो आयात हो रही हैं…

status-import-stopping = रुका जा रहा है…

import-action-stop = आयात रोकें
import-stop-question = यह आयात रोकें?
import-stop-text = { $total } में से { $done } फ़ाइलें पूरी हुईं. जो फ़ोटो पहले आयात हो चुकीं वे लाइब्रेरी में रहती हैं, और आप दूसरों के साथ बाद में जारी रख सकते हैं. आपके तय करने तक आयात चलता रहता है.
import-stop-decline = आयात जारी रखें

import-progress = { $total } में से { $done }

import-job-problem = { $state ->
    [pending] आयात शुरू नहीं हुआ
    [running] आयात चल रहा है
    [interrupted] आयात बाधित
    [failed] आयात विफल
    [cancelled] आयात रुका
   *[completed] आयात समाप्त
}: { $technical-details }

error-import-not-finished = आयात समाप्त नहीं हुआ: { $technical-details }

error-import-history-read = अंतिम आयात पढ़ने में विफल: { $technical-details }

error-import-history = आयात इतिहास अपडेट करने में विफल: { $technical-details }

import-interrupted = एक आयात बाधित हुआ

import-left-to-import = { $count ->
    [one] { $count } फ़ोटो आयात के लिए बाकी
   *[other] { $count } फ़ोटो आयात के लिए बाकी
}

import-action-show = दिखाएं

import-action-continue = जारी रखें

import-action-continue-import = आयात जारी रखें

import-continue-hint = उसी पसंद के साथ बाकी आयात करें

import-interrupted-count = { $count ->
    [one] { $count } आयात बाधित हुआ
   *[other] { $count } आयात बाधित हुए
}

import-history-title = आयात इतिहास

import-history-preserved = अगर आप इस सूची से आयात हटाते हैं तो फ़ोटो लाइब्रेरी में रहती हैं.

import-history-empty = अभी तक कोई आयात नहीं

import-history-running = अभी आयात हो रहा है. स्थिति बार प्रगति दिखाता है

import-history-unreadable = ये पढ़ी नहीं जा सकतीं

import-action-retry-failed = विफल फ़ाइलें फिर कोशिश करें

import-retry-hint = विफल फ़ाइलें फिर आयात करें, उदाहरण के लिए डिस्क पर जगह बनाने के बाद

import-action-show-report = रिपोर्ट दिखाएं

import-report-hint = समस्याओं वाली फ़ाइलें सूचीबद्ध करें

import-action-remove = हटाएं

import-remove-hint = यह आयात भूल जाएं. फ़ोटो लाइब्रेरी में रहती हैं

import-wait-finished = वर्तमान आयात समाप्त होने तक प्रतीक्षा करें

import-dropped-files = { $count ->
    [one] { $count } छोड़ी गई फ़ाइल
   *[other] { $count } छोड़ी गई फ़ाइलें
}

import-drop-mixed = आयात करने के लिए या तो फ़ाइलें या एक फ़ोल्डर छोड़ें

import-none = कोई नहीं

import-button = आयात करें { $files-kind ->
    [photos] { $photos ->
    [one] { $photos } फ़ोटो
   *[other] { $photos } फ़ोटो
}
    [videos] { $videos ->
    [one] { $videos } वीडियो
   *[other] { $videos } वीडियो
}
   *[both] { $photos ->
    [one] { $photos } फ़ोटो
   *[other] { $photos } फ़ोटो
} और { $videos ->
    [one] { $videos } वीडियो
   *[other] { $videos } वीडियो
}
}{ $skipped-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $skipped } छोड़ें
}

import-folder-in-library = लाइब्रेरी में फ़ोल्डर

import-create-folder-inside = इसमें नया फ़ोल्डर बनाएं

import-create-folder = नया फ़ोल्डर बनाएं

import-folder-name-hint = फ़ोल्डर का नाम

import-missing-select-photos = पहले आयात करने के लिए फ़ोटो चुनें

import-missing-destination = पहले फ़ोटो के लिए फ़ोल्डर चुनें

import-missing-folder-name = पहले नए फ़ोल्डर के लिए नाम दर्ज करें

import-from = से

import-folder-with-photos = फ़ोटो वाला फ़ोल्डर

import-memory-card = मेमोरी कार्ड: { $name }

import-camera = कैमरा: { $name }

import-looking-for-devices = कैमरे और मेमोरी कार्ड खोज रहे हैं…

import-no-devices = कोई कैमरा या मेमोरी कार्ड कनेक्ट नहीं है.

import-search-again = फिर खोजें

import-include-subfolders = उपफ़ोल्डर शामिल करें

import-create-source-folders = स्रोत के फ़ोल्डर बनाएं

import-only-new-photos = केवल नई फ़ोटो

import-only-show-new-photos = केवल नई फ़ोटो दिखाएं

import-all-formats = सभी फ़ॉर्मेट

import-select-all = सभी चुनें

import-select-none = कुछ न चुनें

import-photo-size-hint = फ़ोटो का आकार

import-compare-library = { $count ->
    [one] { $count } फ़ोटो
   *[other] { $count } फ़ोटो
} की लाइब्रेरी से तुलना करें…

import-compare-library-hint = लाइब्रेरी में ये फ़ोटो पहले से हो सकती हैं. चुनें कि उन्हें छोड़ें, लाइब्रेरी में फ़ोटो बदलें, या दोनों रखें

import-filter-shown = { $all } में से { $shown } दिखाई गईं, { $selected } चयनित

import-comparing-library = लाइब्रेरी से तुलना: { $all } में से { $checked }

import-looking-similar = समान फ़ोटो खोज रहे हैं: { $count } बाकी

import-library-not-compared = लाइब्रेरी की { $count ->
    [one] { $count } फ़ोटो
   *[other] { $count } फ़ोटो
} अभी तुलना नहीं हुईं

import-unsupported-count = अन्य फ़ॉर्मेट में: { $count }

import-exports-left-out = निर्यात वाले फ़ोल्डर, नहीं दिखाई गईं: { $count }

import-exports-left-out-hint = प्रोजेक्ट के निर्यात आयात करने के लिए फ़ोटो नहीं हैं. उन्हें आयात करने के लिए ऐसा फ़ोल्डर खुद चुनें.

import-unreadable-folders = पढ़े नहीं जा सके फ़ोल्डर: { $count }

import-not-read = पढ़ा नहीं गया

import-looking-for-photos = फ़ोटो खोज रहे हैं…

import-choose-source = कैमरा या फ़ोटो वाला फ़ोल्डर चुनें.

import-no-photos = यहां कोई फ़ोटो नहीं है.

import-no-filter-match = कोई फ़ोटो फ़िल्टर से मेल नहीं खाती.

import-compare-with-library = लाइब्रेरी से तुलना करें

import-compare-with-similar-new = समान नई फ़ोटो से तुलना करें

import-compare-with-similar-new-ellipsis = समान नई फ़ोटो से तुलना करें…

import-compare-with-library-ellipsis = लाइब्रेरी से तुलना करें…

import-choose = चुनें…

import-combine-raw-jpeg = RAW और JPEG मिलाएं

import-combine-raw-jpeg-hint = एक ही फ़ोल्डर में एक ही नाम वाली RAW और JPEG या HEIC फ़ाइल एक फ़ोटो बन जाती हैं. Lumenark RAW फ़ाइल संपादित करता है और दूसरी को उसके साथ रखता है

import-include-videos = वीडियो शामिल करें

import-include-videos-hint = वीडियो को फ़ोटो जैसी रेटिंग, कीवर्ड और फ़ोल्डर मिलते हैं. वे सिस्टम के डिफ़ॉल्ट प्लेयर में खुलते हैं

import-look-for-similar = समान फ़ोटो खोजें

import-look-for-similar-hint = तुलना करता है कि नई फ़ोटो लाइब्रेरी वालों से कैसी दिखती हैं, उदाहरण के लिए छोटी कॉपी खोजने के लिए. हर फ़ोटो पूरी पढ़ता है, इसलिए अधिक समय लगता है. जब तक आप अन्यथा तय नहीं करते समान फ़ोटो आयात होती हैं

import-similar-library-hint = समान फ़ोटो केवल तभी मिलती हैं जब लाइब्रेरी की पहले तुलना हो चुकी हो. इसके लिए लाइब्रेरी में “समान फ़ोटो खोजें…” उपयोग करें

import-similar-disabled-camera = कैमरों के लिए नहीं, क्योंकि उनके प्रीव्यू बहुत छोटे हैं

import-leave-files = उन्हें वहीं रहने दें

import-camera-copy-disabled-hint = कैमरे या मेमोरी कार्ड पर फ़ोटो कॉपी करनी होंगी, क्योंकि यह हमेशा कनेक्ट नहीं रहेगा

import-copy-to-folder = उन्हें फ़ोल्डर में कॉपी करें

import-source-stays = स्रोत जैसा है वैसा रहता है

import-move-to-folder = उन्हें फ़ोल्डर में ले जाएं

import-move-hint = कॉपी जांचने के बाद हर फ़ोटो स्रोत से हटा दी जाती है

import-destination-folder = फ़ोटो के लिए फ़ोल्डर

import-by-date = वर्ष, माह और दिन के लिए उपफ़ोल्डर उपयोग करें

import-back-to-library-hint = लाइब्रेरी पर वापस (Esc)

import-folder-missing = यह फ़ोल्डर मौजूद नहीं है: { $path }

import-project-folder = प्रोजेक्ट के डिस्क पर फ़ोल्डर में

import-project-folder-hint = सुझाया गया क्योंकि फ़ोटो इस प्रोजेक्ट के लिए हैं. जो फ़ाइलें इसके फ़ोल्डर में पहले से हैं वे वहीं रहती हैं. कोई अन्य पसंद केवल इस बार गिनी जाती है.

import-new-photos = नई फ़ोटो

import-preset = प्रीसेट

import-edits = संपादन

import-keywords = कीवर्ड

import-keywords-example-hint = Client X, Places/Italy

import-keywords-separator-hint = अल्पविराम से अलग. / एक कीवर्ड को दूसरे में डालता है

import-metadata = मेटाडेटा

import-template-deleted = हटाया गया टेम्पलेट

import-custom-template-hint = उन कस्टम फ़ील्ड भरता है जिनके लिए फ़ोटो का कोई मान नहीं है

import-same-as-previous = पिछली फ़ोटो जैसा

import-previous-edits-hint = इसके समायोजन, बिना परत, मरम्मत और क्रॉप के

import-no-develop-presets = यहां चुनने के लिए Develop में प्रीसेट सहेजें

import-only-watched-folder = केवल देखे जाने वाले फ़ोल्डर के लिए

import-delete = हटाएं

import-delete-preset-hint = लाइब्रेरी नहीं बदलती

import-save-ellipsis = सहेजें…

import-save-preset-hint = उन्हें फिर उपयोग करने के लिए नीचे की पसंद सहेजें

import-preset-name-hint = प्रीसेट नाम

import-action-save = सहेजें

import-action-replace = बदलें

import-save-presets-error = प्रीसेट सहेजने में विफल: { $technical-details }

import-edits-as-imported = जैसा आयात होता है

import-edits-from-library = लाइब्रेरी में फ़ोटो वाले

import-choice-name = { $choice ->
    [skip] छोड़ें
    [replace] बदलें
    [keep-both] दोनों रखें
   *[undecided] अनिश्चित
}

import-choice-description = { $choice ->
    [skip] केवल लाइब्रेरी में फ़ोटो रखें
    [replace] लाइब्रेरी के संपादन और रेटिंग के साथ नई फ़ाइल उपयोग करें
   *[keep-both] नई फ़ाइल को दूसरी फ़ोटो के रूप में आयात करें
}

import-badge = { $kind ->
    [replaces] बदलता है
    [keep-both] दोनों रखें
    [keep] रखें
    [in-library] लाइब्रेरी में
    [same-shot] लाइब्रेरी में वही शॉट
    [similar-in-library] लाइब्रेरी में समान
    [similar-new] समान नई फ़ोटो
    [sharpest] अधिक शार्प
    [stays] रहती है
   *[similar] समान
}

import-review-title = { $side ->
    [new-file] नई फ़ाइल
    [in-library] लाइब्रेरी में
    [stays] रहती है
   *[similar] समान
}

import-facts-label = { $field ->
    [name] नाम
    [pixels] पिक्सेल
    [file-size] फ़ाइल आकार
    [taken] लिया गया
    [folder] फ़ोल्डर
   *[edits] संपादन
}

import-edits-text = { $state ->
    [edited] संपादित
   *[not-edited] संपादित नहीं
}{ $rating-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $rating }
}{ $variant-kind ->
    [zero] { "" }
   *[nonzero] { ", " }वर्चुअल कॉपी { $variant }
}

import-loading = लोड हो रहा है…

import-only-small-preview = आयात होने तक केवल छोटा प्रीव्यू

import-all-photos = सभी फ़ोटो

import-back-to-all-photos-hint = सभी फ़ोटो पर वापस (Esc)

import-previous-photo-hint = पिछली फ़ोटो (बाएं तीर कुंजी)

import-next-photo-hint = अगली फ़ोटो (दाएं तीर कुंजी)

import-review-similar-look = समान दिखती है. यह कॉपी हो सकती है, या एक ही विषय की दूसरी फ़ोटो

import-review-same-shot = एक ही नाम और समय, लेकिन दूसरी फ़ाइल

import-review-camera-same = एक ही नाम, आकार और समय

import-review-identical = फ़ाइलें एक जैसी हैं

import-copy-number = कॉपी { $number }

import-choice-shortcut-hint = { $choice ->
    [skip] कुंजी { $number }
    [replace] पिछली फ़ाइल हटाई नहीं जाती. वर्चुअल कॉपी नई फ़ाइल भी उपयोग करती हैं. कुंजी { $number }
   *[keep-both] लाइब्रेरी में फ़ोटो नहीं बदलती. कुंजी { $number }
}

import-choice-disabled-hint = लाइब्रेरी में यह फ़ाइल RAW फ़ोटो के JPEG के रूप में है, या दोनों में से केवल एक RAW फ़ाइल है. वही संपादन फिट नहीं होंगे

import-use-choice-for-all = सभी { $count } फ़ोटो के लिए “{ $choice ->
    [skip] छोड़ें
    [replace] बदलें
   *[keep-both] दोनों रखें
}” { $kind ->
    [identical] एक जैसी
   *[matching] मेल खाने वाली
} उपयोग करें

import-duplicate-counts = { $skip-kind ->
    [zero] { "" }
   *[nonzero] छोड़ें: { $skip }
}{ $replace-kind ->
    [zero] { "" }
   *[nonzero] { $skip-kind ->
    [zero] { "" }
   *[nonzero] { " · " }
}बदलें: { $replace }
}{ $keep-both-kind ->
    [zero] { "" }
   *[nonzero] { $skip-kind ->
    [zero] { $replace-kind ->
    [zero] { "" }
   *[nonzero] { " · " }
}
   *[nonzero] { " · " }
}दोनों रखें: { $keep-both }
}

import-watch-folder-with-new-photos = नई फ़ोटो वाला फ़ोल्डर

import-watch-combine-hint = एक शॉट की RAW और JPEG फ़ाइल एक फ़ोटो बन जाती हैं

import-watch-show-each-large = हर नई फ़ोटो बड़ी दिखाएं

import-watch-description = इस फ़ोल्डर की नई फ़ोटो तुरंत आयात होती हैं. वह फ़ोल्डर चुनें जहां आपके कैमरे का सॉफ़्टवेयर अपनी फ़ोटो सहेजता है.

import-watch-folder-to-watch = देखने के लिए फ़ोल्डर

import-watch-import-existing = वहां पहले से मौजूद फ़ोटो आयात करें

import-watch-missing-folder = पहले देखने के लिए फ़ोल्डर चुनें

import-watch-title = फ़ोल्डर देखें

import-watch-start = देखना शुरू करें

import-watching = { $folder } देख रहे हैं

import-watching-without-exports = { $folder } देख रहे हैं, प्रोजेक्ट के निर्यात के बिना

import-watch-session-ended = सत्र समाप्त हुआ: { $count ->
    [one] { $count } फ़ोटो
   *[other] { $count } फ़ोटो
} जोड़ी गईं

import-watch-stopped = फ़ोल्डर देखना रोका: { $count ->
    [one] { $count } फ़ोटो
   *[other] { $count } फ़ोटो
} जोड़ी गईं

import-watch-internal-error = फ़ोल्डर देखना रोका: आंतरिक त्रुटि थी

import-watch-new-photos = नई फ़ोटो: { $count ->
    [one] { $count } फ़ोटो
   *[other] { $count } फ़ोटो
}

import-watch-stop = देखना रोकें

import-watch-show-new-photos = नई फ़ोटो दिखाएं

import-watch-show-new-photos-hint = लाइब्रेरी खुली होने पर हर नई फ़ोटो बड़ी दिखाएं

import-watch-not-imported = { $count } आयात नहीं हुईं

import-watch-retry-hint = स्वचालित रूप से फिर कोशिश की गई

import-watch-unavailable = देखा जाने वाला फ़ोल्डर उपलब्ध नहीं

import-watch-session-count = { $name }: { $count } नई

import-watch-folder-count = { $name } देख रहे हैं: { $count } नई

# Tethered sessions. Session names, camera models, firmware versions, setting
# values of the camera, and raw diagnostics are values and remain verbatim.
# Select keys are stable app values, not English text. The storage keys match
# the stable capturetarget values of the camera contract.
import-tether-folder-hint = सभी सत्रों के लिए फ़ोल्डर
import-tether-subfolders = { $subfolders ->
    [none] कोई उपफ़ोल्डर नहीं
    [by-hour] हर घंटे के लिए एक उपफ़ोल्डर
   *[by-shot-number] हर 100 शॉट के लिए एक उपफ़ोल्डर
}
import-tether-missing-library = पहले libgphoto2 स्थापित करें
import-tether-missing-session-name = पहले सत्र के लिए नाम दर्ज करें
import-tether-missing-folder = पहले फ़ोटो कहां सहेजें वह चुनें
import-tether-install-macos = Homebrew से स्थापित करें: brew install libgphoto2
import-tether-install-linux = पैकेज libgphoto2 (Fedora) या libgphoto2-6 (Debian और Ubuntu) स्थापित करें
import-tether-library-missing = कैमरों को नियंत्रित करने के लिए मुफ़्त लाइब्रेरी libgphoto2 चाहिए, जो नहीं मिली.
import-tether-error-library-missing = libgphoto2 स्थापित नहीं है: { $technical-details }
import-tether-error-in-use = कोई अन्य प्रोग्राम कैमरे का उपयोग कर रहा है. इसकी फ़ोटो दिखाने वाले प्रोग्राम बंद करें
import-tether-error-disconnected = कैमरे से कनेक्शन टूट गया
import-tether-error-busy = कैमरा व्यस्त है
import-tether-error-not-supported = कैमरा इसका समर्थन नहीं करता
import-tether-check-again = फिर जांचें
import-tether-watch-works = “फ़ोल्डर देखें…” इसके बिना काम करता है.
import-tether-description = सत्र की फ़ोटो अपने फ़ोल्डर में सहेजी जाती हैं, और आयात होती हैं.
import-tether-session-label = सत्र
import-tether-session-name-hint = सत्र का नाम
import-tether-save-folder-in = इसका फ़ोल्डर इसमें सहेजें
import-tether-session-exists = यह सत्र पहले से मौजूद है, और जारी रखा जाता है.
import-tether-session-title = टेदर्ड सत्र
import-tether-start-session = सत्र शुरू करें
import-tether-next-photos-title = अगली फ़ोटो
import-tether-next-photos-description = आयात होने पर इस सत्र की अगली फ़ोटो को क्या मिलता है.
import-tether-use-for-next = अगली फ़ोटो के लिए उपयोग करें
import-tether-setting-name = { $kind ->
    [shutter-speed] शटर गति
    [aperture] एपर्चर
    [iso] ISO
    [exposure-compensation] एक्सपोज़र क्षतिपूर्ति
    [white-balance] व्हाइट बैलेंस
    [focus-mode] फ़ोकस मोड
   *[storage] फ़ोटो यहां सहेजें
}
import-tether-setting-short-name = { $kind ->
    [iso] ISO
    [exposure-compensation] ±
    [white-balance] WB
    [focus-mode] फ़ोकस
   *[storage] यहां सहेजें
}
import-tether-setting-fixed-hint = { $name }, कैमरे द्वारा चुना गया
import-tether-storage-choice = { $storage ->
    [internal-ram] केवल यह कंप्यूटर
   *[memory-card] मेमोरी कार्ड भी
}
import-tether-capturing = कैप्चर कर रहे हैं…
import-tether-capture = कैप्चर करें
import-tether-take-photo = फ़ोटो लें
import-tether-firmware = फ़र्मवेयर { $version }
import-tether-firmware-unknown = फ़र्मवेयर ज्ञात नहीं
import-tether-live-view = लाइव व्यू
import-tether-connecting = कनेक्ट हो रहा है…
import-tether-disconnect = डिस्कनेक्ट करें
import-tether-session-ellipsis = टेदर्ड सत्र…
import-tether-button-hint = USB से कनेक्टेड कैमरे को नियंत्रित करें, और उसकी फ़ोटो तुरंत आयात करें
import-tether-session-started = “{ $name }” शुरू किया
import-tether-camera-lost = { $model }: { $technical-details }
import-tether-saving = अंतिम फ़ोटो सहेज रहे हैं…
import-tether-connect-hint = USB केबल से कैमरा कनेक्ट करें, और इसे चालू करें.
import-tether-connect-camera = { $model } कनेक्ट करें
import-tether-next-photos-hint = अगली फ़ोटो को मिलने वाले संपादन और कीवर्ड चुनें
import-tether-next-photos-ellipsis = अगली फ़ोटो…
import-tether-end-session = सत्र समाप्त करें
import-tether-live-view-of = { $model } का लाइव व्यू
import-tether-close-live-view = लाइव व्यू बंद करें

# Stacks in the import view: new photos that look similar are shown as one photo
# until the user opens them. "Decided" groups have a choice for each photo.
import-stacks-toggle = समान फ़ोटो स्टैक करें
import-stacks-toggle-hint = समान दिखने वाली नई फ़ोटो को एक के रूप में दिखाएं. जब तक आप अन्यथा तय नहीं करते वे सभी आयात होती हैं
import-groups-decided = { $groups ->
    [one] { $groups } समूह, { $decided } तय
   *[other] { $groups } समूह, { $decided } तय
}
import-groups-review = समूहों की समीक्षा करें…
import-groups-review-hint = समान नई फ़ोटो की बगल-बगल तुलना करें, और चुनें कि कौन सी आयात करें
# Short labels on a small photo.
import-stack-identical = एक जैसी फ़ाइलें
import-stack-burst = बर्स्ट · { $seconds } से
import-stack-same-time = एक ही समय
import-stack-similar = समान
# The same for the title of an open stack.
import-stack-title-identical = { $count ->
    [one] { $count } एक जैसी फ़ाइल
   *[other] { $count } एक जैसी फ़ाइलें
}
import-stack-title-burst = { $count ->
    [one] बर्स्ट · { $seconds } से में { $count } फ़ोटो
   *[other] बर्स्ट · { $seconds } से में { $count } फ़ोटो
}
import-stack-title-same-time = { $count ->
    [one] एक ही समय की { $count } समान फ़ोटो
   *[other] एक ही समय की { $count } समान फ़ोटो
}
import-stack-title-similar = { $count ->
    [one] { $count } समान फ़ोटो
   *[other] { $count } समान फ़ोटो
}
# How many photos of a stack are imported.
import-stack-imported = { $count } में से { $imported }
import-stack-library = लाइब्रेरी में { $count } समान
import-stack-open-hint = सभी दिखाने के लिए क्लिक करें
import-stack-close-hint = उन्हें फिर छिपाने के लिए क्लिक करें
import-stack-compare = तुलना करें…
import-stack-compare-hint = इन फ़ोटो की बगल-बगल तुलना करें (स्पेस बार)
import-stack-keep-all = सभी रखें
import-stack-keep-all-hint = सभी आयात करें, एक जैसी फ़ाइलें भी, और उन्हें फिर साथ न खोजें
import-stack-collapse = समेटें
import-stack-collapse-hint = उन्हें फिर एक स्टैक के रूप में दिखाएं (Esc)

# Comparing the photos of a group with the best one so far. The best photo is on
# the left, and the photo to decide about is on the right.
import-group-best = अब तक सबसे अच्छी
import-group-number = { $total } में से समूह { $number }
import-group-counts = { $kept } रखीं · { $skipped } छोड़ीं · { $undecided } अनिश्चित
import-group-previous-hint = पिछला समूह (ऊपर तीर कुंजी)
import-group-next-hint = अगला समूह (नीचे तीर कुंजी)
import-group-skip = छोड़ें
import-group-skip-text = दाईं ओर की फ़ोटो आयात न करें
import-group-skip-hint = फ़ाइल वहीं रहती है
import-group-keep = रखें
import-group-keep-text = दोनों आयात करें, और उन्हें फिर साथ न खोजें
import-group-keep-hint = बिना निर्णय वाली फ़ोटो भी आयात होती हैं, लेकिन लाइब्रेरी उन्हें फिर खोजती है
import-group-better = बेहतर
import-group-better-text = दूसरों की दाईं ओर की फ़ोटो से तुलना करें
import-group-better-hint = यह अब तक की सबसे अच्छी फ़ोटो बन जाती है. आप पिछली के बारे में बाद में तय करते हैं
import-group-undecided = अनिश्चित
import-group-skip-rest = बाकी छोड़ें
import-group-skip-rest-hint = इस समूह की केवल सबसे अच्छी फ़ोटो, और जिन्हें आपने रखीं वे आयात करें
import-group-keep-rest = बाकी रखें
import-group-keep-rest-hint = इस समूह की वे सभी फ़ोटो रखें जिनके बारे में आपने तय नहीं किया
import-group-undo = वापस लें
import-group-undo-hint = अंतिम निर्णय वापस लें (Ctrl+Z, या Mac पर Cmd+Z)
# A button with the key that does the same, like "Skip (X)".
import-group-with-key = { $action } ({ $key })
# The title of a photo that is clearly sharper than others of its group.
import-group-sharpest = { $title } · अधिक शार्प
import-sharpest-hint = इस समूह की अन्य फ़ोटो से स्पष्ट रूप से अधिक शार्प. चेहरे खुद जांचें, क्योंकि शार्प पृष्ठभूमि भी गिनी जाती है
import-group-identical-hint = इनमें से केवल एक फ़ाइल आयात होती है जब तक आप अधिक नहीं रखते
import-groups-all-decided = आपने सभी समूहों के बारे में तय किया
# Develop shell: the tool tabs beside the photo. Widget and scroll identities
# use the stable DevelopTab key, never these labels.
develop-tab-looks = लुक
develop-tab-light = प्रकाश
develop-tab-color = रंग
develop-tab-detail = विवरण
develop-tab-mask = मास्क
develop-tab-lens = लेंस
develop-tab-crop = क्रॉप
develop-tab-history = इतिहास
develop-tab-looks-help = कैमरा प्रोफ़ाइल, लुक और प्रीसेट
develop-tab-light-help = एक्सपोज़र, कंट्रास्ट और कर्व
develop-tab-color-help = व्हाइट बैलेंस, सैचुरेशन, ब्लैक एंड व्हाइट, एकल रंग, और रंग ग्रेडिंग
develop-tab-detail-help = शार्पनिंग, शोर कम करना, चिकनी त्वचा, विग्नेट और ग्रेन
develop-tab-mask-help = चयनित परत की अपारदर्शिता, ब्लेंड मोड और क्षेत्र
develop-tab-lens-help = विकृति, रंग किनारे और गहरे कोने सुधारें
develop-tab-crop-help = फ़ोटो क्रॉप, सीधी, पर्सपेक्टिव सुधारें, घुमाएं या पलटें
develop-tab-history-photo-help = स्नैपशॉट, संपादन चरण और फ़ोटो की जानकारी

# Develop photo info, in the History tab. The values are raw data: filenames, camera and lens
# metadata, coordinates, and dimensions stay verbatim.
develop-info-title = जानकारी
develop-info-file = फ़ाइल
develop-info-format = फ़ॉर्मेट
develop-info-size = आकार
develop-info-cropped = क्रॉप की गई
develop-info-hdr = HDR
# { $stops } is the raw number of stops, formatted by the app.
develop-info-hdr-value = सफ़ेद से { $stops } स्टॉप ऊपर तक हाइलाइट
develop-info-taken = लिया गया
develop-info-camera = कैमरा
develop-info-lens = लेंस
develop-info-focal-length = फ़ोकल लंबाई
develop-info-aperture = एपर्चर
develop-info-iso = ISO
develop-info-shutter = शटर
develop-info-location = स्थान
develop-info-focus-area = फ़ोकस क्षेत्र
develop-info-focus-distance = फ़ोकस दूरी

# Develop history panel chrome.
develop-history-snapshot-name-hint = स्नैपशॉट नाम
develop-history-new-snapshot = नया स्नैपशॉट
develop-history-rename-snapshot = स्नैपशॉट का नाम बदलें
develop-history-snapshots-section = स्नैपशॉट
develop-history-steps-section = चरण

# Develop history step descriptors. Services deliver presentation-neutral
# descriptors, and these complete messages format them. Snapshot names, author
# names, look names, and layer names are raw values and stay verbatim in their
# arguments. Summaries take each part as a complete message in a named
# argument, so translations can reorder them.
develop-history-unedited = असंपादित
develop-history-first-edits = पहले संपादन
develop-history-back = पहले के चरण पर वापस
develop-history-one-part = { $part }
develop-history-two-parts = { $first }, { $second }
develop-history-count = { $count ->
    [one] { $count } परिवर्तन
   *[other] { $count } परिवर्तन
}
develop-history-author = { $author }: { $step }
develop-history-part-camera-profile = कैमरा प्रोफ़ाइल
develop-history-part-ai-noise-removal = AI शोर हटाना
develop-history-part-repair = मरम्मत
develop-history-part-lens-correction = लेंस सुधार
develop-history-part-crop = क्रॉप
# { $kind } is a stable select key of the adjustment group, not display text.
# Shared with the adjustments panels through the same stable mapping.
develop-adjustment-name = { $kind ->
    [noise-reduction] शोर कम करना
    [skin] त्वचा
    [white-balance] व्हाइट बैलेंस
    [light] प्रकाश
    [curves] कर्व
    [mixer] रंग मिक्सर
    [black-white] ब्लैक एंड व्हाइट
    [color] रंग
    [grading] रंग ग्रेडिंग
    [sharpening] शार्पनिंग
    [vignette] विग्नेट
   *[grain] ग्रेन
}
# { $slider } is a stable select key of the light slider, not display text.
develop-light-slider-name = { $slider ->
    [exposure] एक्सपोज़र
    [brightness] चमक
    [contrast] कंट्रास्ट
    [highlights] हाइलाइट
    [shadows] छायाएं
    [whites] सफ़ेद
   *[blacks] काले
}
# { $name } is the raw look name.
develop-history-part-look = लुक “{ $name }”
develop-history-part-no-look = कोई लुक नहीं
# { $name } is the raw layer name.
develop-history-part-layer-added-one = “{ $name }” जोड़ें
develop-history-part-layer-added-count = { $count ->
    [one] { $count } परत जोड़ें
   *[other] { $count } परतें जोड़ें
}
develop-history-part-layer-removed-one = “{ $name }” हटाएं
develop-history-part-layer-removed-count = { $count ->
    [one] { $count } परत हटाएं
   *[other] { $count } परतें हटाएं
}
develop-history-part-layers-changed = परतें
develop-history-part-layer-one = परत “{ $name }”
develop-history-part-layer-order = परतों का क्रम

# Develop editor shell: dock titles, the variant selector, and statuses.
# Variant numbers, missing add-on names, and diagnostics are raw values and
# stay verbatim in their arguments. Mixer colors use stable select keys.
develop-dock-layers = परतें
develop-variant-original = मूल
develop-variant-copy = कॉपी { $number }
develop-variant-new-copy = नई वर्चुअल कॉपी
develop-variant-new-copy-hint = फ़ोटो को दूसरे तरीके से संपादित करें. फ़ाइल कॉपी नहीं होती
develop-status-variant-created = वर्चुअल कॉपी { $number } बनाई गई
develop-error-variant-create = वर्चुअल कॉपी बनाने में विफल: { $technical-details }
# { $kind } is a stable select key, not display text; { $number } is the raw
# variant number, supplied for both branches. The status keeps only these
# stable values, so it rerenders after a language change.
develop-status-variant-shown = { $kind ->
    [original] दिखाया गया: मूल
   *[copy] दिखाया गया: कॉपी { $number }
}
develop-error-variant-open = कॉपी खोलने में विफल: { $technical-details }
develop-error-histogram = हिस्टोग्राम की गणना करने में विफल: { $technical-details }
develop-no-photo-open = कोई फ़ोटो खुली नहीं है
develop-background-title = पृष्ठभूमि
develop-background-hint = पूरी फ़ोटो बदलता है. इसका एक हिस्सा बदलने के लिए परत जोड़ें.
develop-dust-repair-count = { $count ->
    [one] { $count } मरम्मत
   *[other] { $count } मरम्मत
}
develop-error-preview-update = प्रीव्यू अपडेट करने में विफल: { $technical-details }
develop-error-preview-before-update = पहले का प्रीव्यू अपडेट करने में विफल: { $technical-details }
develop-error-mask-edit = मास्क संपादित करने में विफल: { $technical-details }
develop-status-no-mixer-color = बदलने के लिए कोई रंग नहीं है. कम ग्रे वाली किसी चीज़ पर क्लिक करें
develop-error-mixer-color-pick = मिक्सर रंग चुनने में विफल: { $technical-details }
# { $color } is a stable select key of the mixer color, not display text, so
# the whole status is localized.
develop-status-mixer-color-chosen = { $color ->
    [red] रंग मिक्सर में लाल चुना गया
    [orange] रंग मिक्सर में नारंगी चुना गया
    [yellow] रंग मिक्सर में पीला चुना गया
    [green] रंग मिक्सर में हरा चुना गया
    [aqua] रंग मिक्सर में एक्वा चुना गया
    [blue] रंग मिक्सर में नीला चुना गया
    [purple] रंग मिक्सर में बैंगनी चुना गया
   *[magenta] रंग मिक्सर में मैजेंटा चुना गया
}
# { $names } are the raw missing add-on names, joined only at render.
develop-missing-add-ons-warning = यह फ़ोटो वहां अलग दिखती है जहां इसे संपादित किया गया था. इस कंप्यूटर पर नहीं: { $names }

# Adjustments panel. Section titles reuse develop-adjustment-name and the seven
# light sliders reuse develop-light-slider-name. Kelvin values, pixel and degree
# units, and the numeric curve readout are raw values and stay verbatim.
develop-wb-pick-gray = ग्रे चुनें
develop-wb-pick-gray-hint = फ़ोटो में किसी ऐसी चीज़ पर क्लिक करें जो ग्रे होनी चाहिए
develop-wb-kelvin = केल्विन
develop-wb-presets = प्रीसेट:
# { $preset } is a stable select key of a white-balance preset, not display
# text. { $name } is the raw preset name, shown verbatim by the `other` branch
# so an unknown future preset is never mislabeled as a known one.
develop-wb-preset-name = { $preset ->
    [daylight] दिन का प्रकाश
    [cloudy] बादल
    [shade] छाया
    [tungsten] टंगस्टन
    [fluorescent] फ़्लोरोसेंट
    [flash] फ़्लैश
   *[other] { $name }
}
develop-wb-temperature = तापमान
develop-wb-tint = टिंट
# { $channel } is a stable select key of a curve channel. RGB is a technical
# token and stays unchanged in every catalog.
develop-channel-name = { $channel ->
    [rgb] RGB
    [red] लाल
    [green] हरा
   *[blue] नीला
}
# { $name } is a complete channel-name message.
develop-channel-edited = { $name } •
develop-curve-remove-point = बिंदु हटाएं
develop-curve-remove-point-hint = बिंदु जोड़ने या चुनने के लिए कर्व पर क्लिक करें
develop-mixer-not-used-bw = ब्लैक एंड व्हाइट में उपयोग नहीं होता
develop-sharpening-amount = मात्रा
develop-sharpening-radius = त्रिज्या
develop-sharpening-threshold = थ्रेसहोल्ड
develop-sharpening-hint = त्रिज्या: विवरण का आकार. थ्रेसहोल्ड: शोर और चिकने क्षेत्र छोड़ता है.
develop-noise-luminance = ल्यूमिनेंस
develop-noise-keep-detail = विवरण रखें
develop-noise-color = रंग
develop-skin-smoothness = चिकनापन
develop-skin-even-color = समान रंग
develop-skin-keep-pores = रोमछिद्र रखें
develop-skin-size = आकार
develop-skin-hint = त्वचा चुनने वाली परत के लिए. समान रंग: लाल क्षेत्र कमजोर करता है. आकार: फ़ोटो की सबसे बड़ी असमानता का, लगभग एक फुंसी की चौड़ाई.
develop-vignette-amount = मात्रा
develop-vignette-midpoint = मध्य बिंदु
develop-vignette-roundness = गोलाई
develop-vignette-feather = फ़ेदर
develop-vignette-hint = मध्य बिंदु: केंद्र से दूरी. गोलाई: बाएं आयत है, दाएं वृत्त. फ़ेदर: किनारा कितना नरम है.
develop-grain-amount = मात्रा
develop-grain-size = आकार
develop-grain-roughness = खुरदरापन
develop-grain-hint = इसे आंकने के लिए 100% पर ज़ूम करें. छोटी तस्वीरें इसका कम दिखाती हैं.
develop-color-vibrance = वाइब्रेंस
develop-color-saturation = सैचुरेशन
develop-slider-reset-hint = रीसेट करने के लिए डबल-क्लिक करें

# Color tools: the color mixer, color grading, and black and white.
# { $color } is a stable select key of a mixer color, not display text.
develop-mixer-color-name = { $color ->
    [red] लाल
    [orange] नारंगी
    [yellow] पीला
    [green] हरा
    [aqua] एक्वा
    [blue] नीला
    [purple] बैंगनी
   *[magenta] मैजेंटा
}
develop-pick-from-photo = फ़ोटो से चुनें
develop-mixer-pick-hint = यहां चुनने के लिए फ़ोटो के रंग पर क्लिक करें
develop-mixer-hue = ह्यू
# { $before } and { $after } are stable select keys of the neighboring mixer
# colors. English lowercases the color names here, unlike the standalone labels.
develop-mixer-hue-hint = बाएं: अधिक { $before ->
    [red] लाल
    [orange] नारंगी
    [yellow] पीला
    [green] हरा
    [aqua] एक्वा
    [blue] नीला
    [purple] बैंगनी
   *[magenta] मैजेंटा
}. दाएं: अधिक { $after ->
    [red] लाल
    [orange] नारंगी
    [yellow] पीला
    [green] हरा
    [aqua] एक्वा
    [blue] नीला
    [purple] बैंगनी
   *[magenta] मैजेंटा
}.
develop-mixer-saturation = सैचुरेशन
develop-mixer-luminance = ल्यूमिनेंस
# { $tone } is a stable select key of a grading tone, not display text.
develop-tone-name = { $tone ->
    [shadows] छायाएं
    [midtones] मध्य टोन
   *[highlights] हाइलाइट
}
develop-grading-wheel-hint = रंग जोड़ने के लिए व्हील में खींचें. हटाने के लिए डबल-क्लिक करें
develop-grading-hue = ह्यू
develop-grading-saturation = सैचुरेशन
develop-grading-luminance = ल्यूमिनेंस
develop-grading-blending = ब्लेंडिंग
develop-grading-balance = संतुलन
develop-grading-hint = ब्लेंडिंग: टोन कितनी दूर ओवरलैप करते हैं. संतुलन: बाएं अधिक टोन को छायाएं गिनता है, दाएं हाइलाइट.
develop-bw-remove-color = रंग हटाएं
develop-bw-remove-color-hint = रंग ग्रेडिंग अभी भी काम करती है, उदाहरण के लिए सेपिया के लिए
develop-bw-filter = फ़िल्टर
# { $filter } is a stable select key of a black-and-white filter, not display
# text. { $name } is the raw filter name, shown verbatim by the `other` branch
# so an unknown value is never mislabeled as a known filter.
develop-bw-filter-name = { $filter ->
    [none] कोई नहीं
    [yellow] पीला
    [orange] नारंगी
    [red] लाल
    [green] हरा
    [blue] नीला
   *[other] { $name }
}
develop-bw-filter-custom = कस्टम
develop-bw-filter-hint = लेंस के सामने रंगे फ़िल्टर जैसा

# Hue-range wheel for masks. The degree unit and the color readout are raw.
develop-hue-pick-hint = रेंज वहां ले जाने के लिए फ़ोटो के रंग पर क्लिक करें
develop-hue-wheel-hint = रेंज को अन्य रंगों पर खींचें, इसे चौड़ा करने के लिए इसके किनारों पर, और रंग कितने सैचुरेटेड हैं यह चुनने के लिए इसके कर्व पर.{ "\u000A" }ग्रे बीच में है. रेंज वहां ले जाने के लिए बाहर क्लिक करें
develop-hue-hue = ह्यू
develop-hue-width = चौड़ाई
develop-hue-least-saturated = सबसे कम सैचुरेटेड
develop-hue-most-saturated = सबसे अधिक सैचुरेटेड
develop-hue-smoothness = चिकनापन
develop-error-hue-pick = रंग चुनने में विफल: { $technical-details }
develop-status-hue-gray = यह ग्रे है. रंग वाली किसी चीज़ पर क्लिक करें

# Grey picker for the white balance. The RGB percent readout is a raw technical
# value and stays verbatim.
develop-error-grey-pick = व्हाइट बैलेंस चुनने में विफल: { $technical-details }
develop-status-grey-too-dark = वहां रंग देखने के लिए बहुत गहरा. अधिक चमकीले ग्रे पर क्लिक करें
develop-status-grey-too-bright = वहां बहुत चमकीला है, इसलिए इसका रंग खो गया है. गहरे ग्रे पर क्लिक करें
develop-status-grey-out-of-range = यह रंग ग्रे बनने के लिए बहुत तेज़ है. व्हाइट बैलेंस अपनी सीमा पर है
develop-status-grey-set = व्हाइट बैलेंस सेट किया गया
develop-grey-hint-too-dark = बहुत गहरा
develop-grey-hint-too-bright = बहुत चमकीला
develop-grey-hint-gray = पहले से ग्रे
develop-grey-hint-colorful = बहुत रंगीन
develop-grey-hint-click = ग्रे बनाने के लिए क्लिक करें

# Histogram. The style choices reuse histogram-brightness and the raw RGB token.
develop-histogram-hint = रंगों और चमक के बीच स्विच करने के लिए क्लिक करें
# { $stops } is the raw number of stops above white.
develop-histogram-hint-hdr = रंगों और चमक के बीच स्विच करने के लिए क्लिक करें{ "\u000A" }चमकीली रेखा के दाएं: सफ़ेद से अधिक चमकीले हाइलाइट, { $stops ->
    [one] { $stops } स्टॉप तक
   *[other] { $stops } स्टॉप तक
}
# { $kind } is a stable select key (shadows/highlights); { $percent } is the raw
# formatted percentage or dash.
develop-histogram-clipping = { $kind ->
    [shadows] छायाएं
   *[highlights] हाइलाइट
} { $percent }
develop-histogram-clipping-shadows-hint = छायाएं: फ़ोटो का हिस्सा जिसमें कम से कम एक रंग चैनल में विवरण खो गया
develop-histogram-clipping-highlights-hint = हाइलाइट: फ़ोटो का हिस्सा जिसमें कम से कम एक रंग चैनल में विवरण खो गया
develop-histogram-clipping-highlights-hdr-hint = हाइलाइट: फ़ोटो का हिस्सा जो यह स्क्रीन दिखा सकती है उससे अधिक चमकीला है

# AI noise removal. The raw fallback problem text goes only through
# technical-details in the localized wrapper.
develop-denoise-toggle = AI शोर हटाना
develop-denoise-toggle-hint = कम रोशनी में ली गई फ़ोटो के लिए. इस कंप्यूटर पर एक न्यूरल नेटवर्क शोर हटाता है और विवरण रखता है. फ़ोटो कहीं नहीं भेजी जाती
develop-denoise-amount = मात्रा
# { $percent } is the raw formatted progress percentage.
develop-denoise-progress = शोर हटा रहे हैं… { $percent }%
develop-error-denoise = शोर हटाने में विफल: { $technical-details }
develop-status-denoise-fallback = ग्राफ़िक्स कार्ड के बिना शोर हटाया गया, जो धीमा है ({ $technical-details })

# Dodge and burn choices. The stored layer names are raw persisted values and
# are never localized; only the choice labels are.
develop-dodge-burn-title = डोज और बर्न
# { $change } is a stable select key (dodge/burn), not display text.
develop-dodge-burn-change = { $change ->
    [dodge] डोज
   *[burn] बर्न
}
develop-dodge-burn-dodge-hint = फ़ोटो के हिस्सों को हल्का करें
develop-dodge-burn-burn-hint = फ़ोटो के हिस्सों को गहरा करें
develop-dodge-burn-change-label = परिवर्तन
# { $tones } is a stable select key of the reacting brightness range.
develop-dodge-burn-tones = { $tones ->
    [all] सभी टोन
    [shadows] छायाएं
    [midtones] मध्य टोन
   *[highlights] हाइलाइट
}
develop-dodge-burn-tones-hint = असंपादित फ़ोटो में अपनी चमक से कौन से हिस्से प्रतिक्रिया करते हैं
develop-dodge-burn-hint = इसे मजबूत करने के लिए किसी जगह पर फिर से पेंट करें. Alt उसका कुछ हटाता है.

# Color chart camera profiles. The editable default profile name and the made
# profile's name are raw persisted values and stay verbatim. Unknown chart
# diagnostics appear only as technical details.
develop-chart-new-profile = रंग चार्ट से नया प्रोफ़ाइल…
develop-chart-new-profile-hint = 24 पैच वाले रंग चार्ट की फ़ोटो से अपने कैमरे के लिए प्रोफ़ाइल बनाएं, जैसे Calibrite ColorChecker Passport Photo 2
develop-chart-not-found = कोई रंग चार्ट नहीं मिला. कोनों को इसके पैच पर ले जाएं
develop-error-chart-search = रंग चार्ट खोजने में विफल: { $technical-details }
develop-chart-title = रंग चार्ट से प्रोफ़ाइल
develop-chart-searching = चार्ट खोज रहे हैं…
# { $before } and { $after } are the raw formatted average color differences.
develop-chart-difference = इस फ़ोटो में औसत रंग अंतर: { $before } बिना और { $after } प्रोफ़ाइल के साथ
develop-chart-difference-hint = व्हाइट बैलेंस सुधारे गए 24 पैच पर मापा गया (CIEDE2000). लगभग 1 मुश्किल से दिखता है
# { $best } is the raw formatted achievable difference.
develop-chart-cast-warning = ⚠ कैमरे का व्हाइट बैलेंस इस रोशनी से मेल नहीं खाता. अगर आप इसे कैमरे में सेट करें और फ़ोटो फिर लें, तो अंतर { $best } हो सकता है
# { $kind } is a stable select key of the chart problem, not display text. The
# four domain branches keep the exact warning messages; `other` is for
# unstructured errors and shows the raw diagnostic as technical details.
develop-chart-problem = { $kind ->
    [not-found] ⚠ चार्ट इस जगह नहीं है. कोनों को 24 रंग पैच वालों पर ले जाएं
    [too-bright] ⚠ सफ़ेद पैच मापने के लिए बहुत चमकीला है. कम एक्सपोज़र से फ़ोटो लें
    [too-dark] ⚠ चार्ट बहुत गहरा है. अधिक एक्सपोज़र से फ़ोटो लें
    [unusable] ⚠ इन रंगों से कोई प्रोफ़ाइल मेल नहीं खाता. प्रतिबिंब के बिना समान रोशनी में फ़ोटो लें
   *[other] ⚠ { $technical-details }
}
develop-chart-move-corners = कोनों को 24 रंग पैच वालों पर ले जाएं
develop-chart-name = नाम
develop-chart-set-wb = व्हाइट बैलेंस सेट करें
develop-chart-set-wb-hint = इस फ़ोटो में ग्रे पैच को ग्रे बनाता है
develop-chart-set-exposure = एक्सपोज़र सेट करें
develop-chart-set-exposure-hint = ग्रे पैच को वह रोशनी देता है जो वे प्रतिबिंबित करते हैं, मध्य ग्रे के लिए 18%
develop-chart-make-profile = प्रोफ़ाइल बनाएं
develop-chart-find-again = फिर खोजें
# { $name } is the raw made-profile name.
develop-chart-profile-made = प्रोफ़ाइल “{ $name }” बनाया. आप इसे इस रोशनी की अन्य फ़ोटो पर कॉपी कर सकते हैं
# { $kind } is a stable select key of the chart problem, not display text. The
# four domain branches keep "Failed to make the profile: <problem>" exactly;
# `other` shows the raw diagnostic as technical details. This is the status-bar
# operation error, distinct from the canvas warning develop-chart-problem.
develop-error-chart-profile = { $kind ->
    [not-found] प्रोफ़ाइल बनाने में विफल: चार्ट इस जगह नहीं है. कोनों को 24 रंग पैच वालों पर ले जाएं
    [too-bright] प्रोफ़ाइल बनाने में विफल: सफ़ेद पैच मापने के लिए बहुत चमकीला है. कम एक्सपोज़र से फ़ोटो लें
    [too-dark] प्रोफ़ाइल बनाने में विफल: चार्ट बहुत गहरा है. अधिक एक्सपोज़र से फ़ोटो लें
    [unusable] प्रोफ़ाइल बनाने में विफल: इन रंगों से कोई प्रोफ़ाइल मेल नहीं खाता. प्रतिबिंब के बिना समान रोशनी में फ़ोटो लें
   *[other] प्रोफ़ाइल बनाने में विफल: { $technical-details }
}
# Raw fallback when a non-chart ServiceError has no shared structured mapping.
develop-error-chart-profile-fallback = प्रोफ़ाइल बनाने में विफल: { $technical-details }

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
    [standard] मानक
    [neutral] न्यूट्रल
    [flat] फ़्लैट
    [linear] लीनियर
    [embedded] फ़ोटो से
   *[file] { $name }
}
develop-profile-hint = { $profile ->
    [standard] कैमरे से मेल खाने वाले रंग और कंट्रास्ट
    [neutral] कम कंट्रास्ट, गहरे और चमकीले क्षेत्रों में अधिक विवरण के साथ
    [flat] कम कंट्रास्ट, अपने संपादनों की शुरुआत के रूप में
    [linear] मापी गई रोशनी, जो गहरी दिखती है
    [embedded] वह प्रोफ़ाइल जो कैमरे या किसी अन्य एप्लिकेशन ने संग्रहीत किया
   *[file] आयात किया गया प्रोफ़ाइल
}
# { $camera-kind } is "known" with the raw camera name in { $camera }, or "any".
develop-profile-imported-hint = { $camera-kind ->
    [known] { $camera } के लिए आयात किया गया प्रोफ़ाइल
   *[any] किसी भी कैमरे के लिए आयात किया गया प्रोफ़ाइल
}

# Copy, paste, reset, and profile choice in the Develop toolbar and the Library
# edits menu. RAW is a technical token.
develop-copy-edits = संपादन कॉपी करें
develop-copy-edits-hint = इस फ़ोटो के समायोजन, लुक और कैमरा प्रोफ़ाइल कॉपी करें. इसकी परतें, क्रॉप, लेंस सुधार और मरम्मत नहीं
develop-paste-edits = संपादन पेस्ट करें
develop-paste-edits-hint = इस फ़ोटो के लिए कॉपी किए गए समायोजन उपयोग करें
develop-paste-edits-disabled-hint = पहले किसी अन्य फ़ोटो के संपादन कॉपी करें
develop-paste-edits-hint-selection = सभी चयनित फ़ोटो के लिए कॉपी किए गए संपादन उपयोग करें
develop-paste-edits-disabled-hint-selection = पहले एक फ़ोटो के संपादन कॉपी करें
develop-paste-repairs = मरम्मत पेस्ट करें
develop-use-preset-menu = प्रीसेट उपयोग करें
develop-reset-edits = संपादन रीसेट करें…
develop-camera-profile-menu = कैमरा प्रोफ़ाइल
develop-camera-profile-disabled-hint = केवल RAW फ़ोटो का कैमरा प्रोफ़ाइल होता है
# { $count } is the numeric number of copied settings.
develop-status-copied-settings = कॉपी की गईं { $count ->
    [one] { $count } सेटिंग
   *[other] { $count } सेटिंग
}
develop-status-nothing-to-copy = इस फ़ोटो में कॉपी करने के लिए कोई समायोजन नहीं है
develop-error-copy-edits = समायोजन कॉपी करने में विफल: { $technical-details }
develop-status-nothing-to-paste = पेस्ट करने के लिए कुछ नहीं. पहले एक फ़ोटो के संपादन कॉपी करें
develop-error-change-edits = संपादन बदलने में विफल: { $technical-details }
# { $count } is the numeric number of photos being checked.
develop-status-checking-profile = { $count ->
    [one] { $count } फ़ोटो
   *[other] { $count } फ़ोटो
} के लिए कैमरा प्रोफ़ाइल जांचा जा रहा है…
develop-error-check-profile = कैमरा प्रोफ़ाइल जांचने में विफल: { $technical-details }

# The result of a change of edits, mapped from the owned PendingOperation
# descriptor in edit_presets.rs. { $changed }, { $unfit }, and { $failed } are
# numeric arguments with their own plurals; { $unfit-kind } and { $failed-kind }
# are stable select keys ("zero"/"nonzero") that include or omit the complete
# clauses. { $settings } is the numeric number of pasted settings; { $name } is
# the raw camera-profile or preset name.
develop-status-pasted = { $settings ->
    [one] { $settings } सेटिंग
   *[other] { $settings } सेटिंग
} { $changed ->
    [one] { $changed } फ़ोटो
   *[other] { $changed } फ़ोटो
} में पेस्ट की गईं{ $unfit-kind ->
    [zero] { "" }
   *[nonzero] { ". " }{ $unfit ->
        [one] { $unfit } फ़ोटो
       *[other] { $unfit } फ़ोटो
    } कैमरा प्रोफ़ाइल उपयोग नहीं कर सकतीं
}{ $failed-kind ->
    [zero] { "" }
   *[nonzero] { ". " }{ $failed ->
        [one] { $failed } फ़ोटो
       *[other] { $failed } फ़ोटो
    } विफल
}
develop-status-profile-used = { $changed ->
    [one] { $changed } फ़ोटो
   *[other] { $changed } फ़ोटो
} के लिए कैमरा प्रोफ़ाइल “{ $name }” उपयोग किया गया{ $unfit-kind ->
    [zero] { "" }
   *[nonzero] { ". " }{ $unfit ->
        [one] { $unfit } फ़ोटो
       *[other] { $unfit } फ़ोटो
    } कैमरा प्रोफ़ाइल उपयोग नहीं कर सकतीं
}{ $failed-kind ->
    [zero] { "" }
   *[nonzero] { ". " }{ $failed ->
        [one] { $failed } फ़ोटो
       *[other] { $failed } फ़ोटो
    } विफल
}
develop-status-preset-used = { $changed ->
    [one] { $changed } फ़ोटो
   *[other] { $changed } फ़ोटो
} के लिए “{ $name }” उपयोग किया गया{ $unfit-kind ->
    [zero] { "" }
   *[nonzero] { ". " }{ $unfit ->
        [one] { $unfit } फ़ोटो
       *[other] { $unfit } फ़ोटो
    } कैमरा प्रोफ़ाइल उपयोग नहीं कर सकतीं
}{ $failed-kind ->
    [zero] { "" }
   *[nonzero] { ". " }{ $failed ->
        [one] { $failed } फ़ोटो
       *[other] { $failed } फ़ोटो
    } विफल
}
develop-status-reset = रीसेट की गईं { $changed ->
    [one] { $changed } फ़ोटो
   *[other] { $changed } फ़ोटो
}{ $unfit-kind ->
    [zero] { "" }
   *[nonzero] { ". " }{ $unfit ->
        [one] { $unfit } फ़ोटो
       *[other] { $unfit } फ़ोटो
    } कैमरा प्रोफ़ाइल उपयोग नहीं कर सकतीं
}{ $failed-kind ->
    [zero] { "" }
   *[nonzero] { ". " }{ $failed ->
        [one] { $failed } फ़ोटो
       *[other] { $failed } फ़ोटो
    } विफल
}
# When nothing changed, the operation does not appear. { $unfit-kind } chooses
# between the two bases; the failed clause follows either.
develop-status-nothing-changed = { $unfit-kind ->
    [zero] कुछ नहीं बदला. फ़ोटो पहले से वैसी ही दिखती हैं
   *[nonzero] कुछ नहीं बदला. { $unfit ->
        [one] { $unfit } फ़ोटो
       *[other] { $unfit } फ़ोटो
    } कैमरा प्रोफ़ाइल उपयोग नहीं कर सकतीं
}{ $failed-kind ->
    [zero] { "" }
   *[nonzero] { ". " }{ $failed ->
        [one] { $failed } फ़ोटो
       *[other] { $failed } फ़ोटो
    } विफल
}

# The reset confirmation, with complete title, text, and accept messages.
# { $count } is the numeric number of photos to reset.
develop-reset-question = { $count ->
    [one] { $count } फ़ोटो
   *[other] { $count } फ़ोटो
} के संपादन रीसेट करें?
develop-reset-text = समायोजन, परतें, क्रॉप और मरम्मत हटा दी जाती हैं. Develop में हर फ़ोटो का इतिहास पहले के संपादन रखता है.
develop-reset-accept = संपादन रीसेट करें

# The presets panel and its save and manage dialogs. DialogCancel is shared;
# the action labels are scoped to the Develop dialogs.
develop-presets-title = प्रीसेट
develop-save-as-preset = प्रीसेट के रूप में सहेजें…
develop-save-as-preset-hint = अन्य फ़ोटो के लिए समायोजन और लुक सहेजें
develop-save-as-preset-disabled-hint = इस फ़ोटो में सहेजने के लिए कोई समायोजन नहीं है
develop-rename-or-delete = नाम बदलें या हटाएं…
develop-no-presets = कोई सहेजे गए प्रीसेट नहीं
develop-save-preset-title = प्रीसेट के रूप में सहेजें
develop-preset-name-hint = नाम
develop-preset-replace-warning = यह एक ही नाम वाले प्रीसेट को बदलता है
develop-action-save = सहेजें
develop-action-replace = बदलें
develop-action-rename = नाम बदलें
develop-action-delete = हटाएं
develop-action-close = बंद करें
develop-action-import = आयात…
develop-action-export = निर्यात…
develop-action-export-all = सभी निर्यात करें…
# { $name } is the raw preset name.
develop-status-preset-saved = प्रीसेट “{ $name }” सहेजा गया
# { $name } is the raw new preset name.
develop-status-preset-renamed = प्रीसेट का नाम “{ $name }” किया गया
develop-status-preset-name-taken = इस नाम का प्रीसेट पहले से है
develop-error-preset-rename = प्रीसेट का नाम बदलने में विफल: { $technical-details }
# { $name } is the raw deleted preset name.
develop-status-preset-deleted = प्रीसेट “{ $name }” हटाया गया
develop-error-import-presets-save = आयात प्रीसेट सहेजने में विफल: { $technical-details }
develop-error-presets-save = प्रीसेट सहेजने में विफल: { $technical-details }
# A standalone count label beside a preset name in the manage list, formatted
# immediately for that widget, never embedded in a status sentence.
develop-setting-count = { $count ->
    [one] { $count } सेटिंग
   *[other] { $count } सेटिंग
}

# The shared manage list of preset_dialog.rs.
develop-manage-empty = कुछ भी सहेजा नहीं गया
develop-rename-disabled-hint = ऐसा नाम दर्ज करें जो अभी उपयोग में न हो

# Layer templates: the toolbar menu, the dialogs, the reports, and the
# mask-doubt signs. Template names and paths are raw values; raw name lists are
# joined only as raw list values when the status is rendered.
develop-add-layer-template-menu = परत टेम्पलेट जोड़ें
develop-templates-menu = टेम्पलेट
develop-templates-menu-hint = कई फ़ोटो में वही परतें उपयोग करें
develop-no-templates = अभी तक कोई टेम्पलेट नहीं
develop-save-as-template = टेम्पलेट के रूप में सहेजें…
develop-save-as-template-hint = अन्य फ़ोटो में उपयोग करने के लिए मास्क के साथ परतें सहेजें
develop-save-as-template-disabled-hint = इस फ़ोटो में कोई परत नहीं है
develop-manage-templates = टेम्पलेट प्रबंधित करें…
# { $count } is the numeric number of layers the template adds.
develop-template-add-hint = { $count ->
    [one] { $count } परत
   *[other] { $count } परतें
} जोड़ें
# A standalone count label beside a template name in the manage list, formatted
# immediately for that widget, never embedded in a status sentence.
develop-layer-count = { $count ->
    [one] { $count } परत
   *[other] { $count } परतें
}
# { $doubt } is a stable select key of the mask doubt; the click instruction is
# part of the complete hint message, after the line break.
develop-mask-doubt-hint = { $doubt ->
    [painted] यह मास्क किसी अन्य फ़ोटो के लिए पेंट किया गया था. जांचें कि यह फिट बैठता है या नहीं
    [found-subject] इसे इस फ़ोटो में फिर खोजा गया. जांचें कि यह सही क्षेत्र है या नहीं
   *[missing-subject] इस फ़ोटो में कुछ उपयुक्त नहीं मिला, इसलिए परत छिपी है. इसका क्षेत्र चुनें, फिर परत दिखाएं
}.{ "\u000A" }यह चिह्न हटाने के लिए क्लिक करें.
# { $added } and { $missing } are numeric; { $missing-kind } and { $check-kind }
# are stable select keys ("zero"/"nonzero") for the complete clauses.
develop-status-layers-added = जोड़ी गईं { $added ->
    [one] { $added } परत
   *[other] { $added } परतें
}{ $missing-kind ->
    [zero] { "" }
   *[nonzero] { ". " }{ $missing ->
        [one] मेल खाने वाले क्षेत्र के बिना { $missing } परत छिपी है
       *[other] मेल खाने वाले क्षेत्र के बिना { $missing } परतें छिपी हैं
    }
}{ $check-kind ->
    [zero] { "" }
   *[nonzero] { ". " }⚠ से चिह्नित मास्क जांचें
}
develop-layer-templates-title = परत टेम्पलेट
# { $name } is the raw template name.
develop-status-template-saved = टेम्पलेट “{ $name }” सहेजा गया
# { $name } is the raw new template name.
develop-status-template-renamed = टेम्पलेट का नाम “{ $name }” किया गया
# { $name } is the raw deleted template name.
develop-status-template-deleted = टेम्पलेट “{ $name }” हटाया गया
develop-status-no-layers-to-save = सहेजने के लिए कोई परत नहीं है
develop-error-template-save = टेम्पलेट सहेजने में विफल: { $technical-details }
develop-error-templates-save = टेम्पलेट सहेजने में विफल: { $technical-details }
develop-error-templates-import = परत टेम्पलेट आयात करने में विफल: { $technical-details }
# { $count } is the numeric number of imported templates; { $path } is the raw
# path; { $renamed-kind } and { $mask-check-kind } are stable select keys;
# { $names } are the raw final template names, joined only at render.
develop-status-templates-imported = { $path } से आयात किए गए { $count ->
    [one] { $count } टेम्पलेट
   *[other] { $count } टेम्पलेट
}{ $renamed-kind ->
    [zero] { "" }
   *[nonzero] { ". " }टकराव के नाम बदले गए; अंतिम नाम: { $names }
}{ $mask-check-kind ->
    [zero] { "" }
   *[nonzero] { ". " }लागू करने के बाद ⚠ चिह्नित मास्क जांचें
}
develop-status-template-gone = एक टेम्पलेट अब सहेजा नहीं गया है
# { $count } is the numeric number of exported templates; { $path } is raw.
develop-status-templates-exported = { $path } पर निर्यात किए गए { $count ->
    [one] { $count } टेम्पलेट
   *[other] { $count } टेम्पलेट
}
develop-error-templates-export = परत टेम्पलेट निर्यात करने में विफल: { $technical-details }
# { $name } is the raw template name.
develop-status-adding-template = “{ $name }” जोड़ रहे हैं…
# { $name } is the raw template name; { $count } is the numeric photo count.
develop-status-adding-template-to = { $count ->
    [one] { $count } फ़ोटो
   *[other] { $count } फ़ोटो
} में “{ $name }” जोड़ रहे हैं…
develop-error-add-layers = परतें जोड़ने में विफल: { $technical-details }
# { $changed }, { $check }, and { $failed } are numeric; { $check-kind } and
# { $failed-kind } are stable select keys ("zero"/"nonzero").
develop-status-templates-added = { $changed ->
    [one] { $changed } फ़ोटो
   *[other] { $changed } फ़ोटो
} में परतें जोड़ी गईं{ $check-kind ->
    [zero] { "" }
   *[nonzero] { ". " }Develop में { $check ->
        [one] { $check } फ़ोटो
       *[other] { $check } फ़ोटो
    } के मास्क जांचें, ⚠ से चिह्नित
}{ $failed-kind ->
    [zero] { "" }
   *[nonzero] { ". " }{ $failed ->
        [one] { $failed } फ़ोटो
       *[other] { $failed } फ़ोटो
    } विफल
}
# The app-supplied filter name of the native template file dialogs. The default
# filename payloads stay unchanged raw values.
develop-template-file-filter = परत टेम्पलेट
develop-save-template-title = परतों को टेम्पलेट के रूप में सहेजें
develop-template-name-hint = नाम, जैसे Portrait
# { $count } is the raw numeric number of selected layers.
develop-template-only-selected = केवल चयनित ({ $count })
# { $count } is the raw numeric number of all layers.
develop-template-whole-stack = पूरा स्टैक ({ $count })
develop-template-masks-note = मास्क भी सहेजे जाते हैं. विषय, लोग और आकाश हर फ़ोटो में फिर खोजे जाते हैं.
develop-template-replace-warning = यह एक ही नाम वाले टेम्पलेट को बदलता है

# The lens panel. Lens names, camera names, and diagnostics are raw values and
# stay verbatim. Unit suffixes (" mm", "f/…") and the numeric slider formats
# stay raw, like the other Develop units. The *-kind arguments are stable
# select keys, so each text is one complete message whose branches a
# translation can reword.
develop-lens-correct = लेंस सुधारें
develop-lens-correct-hint = तुलना करने के लिए बंद करें. सेटिंग रखी जाती हैं.
develop-lens-profile-title = प्रोफ़ाइल
develop-lens-manual-title = मैनुअल
develop-lens-reset = रीसेट करें
develop-lens-fringes-title = चमकीले किनारों पर किनारे
develop-lens-zoom-hint = इसे आंकने के लिए 100% पर ज़ूम करें.
develop-lens-applies-hint = सभी परतों से पहले, पूरी फ़ोटो पर लागू होता है.
# Slider labels shared by the manual group and the profile amounts.
develop-lens-distortion = विकृति
develop-lens-corners = कोने
develop-lens-red-cyan = लाल / सियान
develop-lens-blue-yellow = नीला / पीला
develop-lens-purple = बैंगनी
develop-lens-green = हरा
develop-lens-use-profile = लेंस प्रोफ़ाइल उपयोग करें
develop-lens-use-profile-hint = Lensfun से, आयात किए गए XML प्रोफ़ाइल से, या स्वयं फ़ोटो से
develop-lens-choose = लेंस चुनें…
# The hover text of the Import… button (develop-action-import).
develop-lens-import-hint = Lensfun XML या XML.GZ लेंस प्रोफ़ाइल आयात करें
develop-lens-source-database = डेटाबेस
develop-lens-source-database-hint = Lensfun से, या आपके आयात किए प्रोफ़ाइल से
develop-lens-source-embedded = फ़ोटो से
# Also the weak text below an embedded profile; same words, one message.
develop-lens-source-embedded-hint = कैमरे द्वारा फ़ोटो में संग्रहीत
# { $name } is the raw detected lens name.
develop-lens-found = मिला: { $name }
develop-lens-photo-contains-profile = फ़ोटो में प्रोफ़ाइल है.
# { $stored-kind } is "known" with the raw stored lens name in { $lens }, or
# "unknown" without one.
develop-lens-not-found = { $stored-kind ->
    [known] निश्चित रूप से नहीं मिला: { $lens }
   *[unknown] फ़ोटो में लेंस का नाम नहीं है.
}
develop-lens-finished-photo-hint = कई कैमरे तैयार फ़ोटो पहले ही सुधारते हैं. पहले सीधी रेखाएं जांचें.
develop-lens-search-hint = खोजें, उदाहरण के लिए: 24-70 2.8
# { $source } is a stable select key ("imported"/"lensfun"); { $name } is the
# raw lens name, shown verbatim by both branches.
develop-lens-choice-name = { $source ->
    [imported] { $name } (आयातित)
   *[lensfun] { $name }
}
# { $found-kind } is a stable select key ("none"/"some"/"capped"); { $count }
# and { $shown } are numeric.
develop-lens-search-count = { $found-kind ->
    [none] कोई लेंस नहीं मिला
    [some] { $count } मिले
   *[capped] { $count } में से { $shown } दिखाई गईं
}
develop-lens-focal-length-hint = फ़ोकल लंबाई
develop-lens-aperture-hint = एपर्चर. गहरे कोने सुधारने के लिए चाहिए
# { $profile-kind } is a stable select key ("embedded"/"database").
develop-lens-amount-missing-hint = { $profile-kind ->
    [embedded] फ़ोटो में यह नहीं है, या ज्ञात रूप में नहीं
   *[database] इस लेंस के लिए मापा नहीं गया
}
develop-lens-remove-fringes = रंग किनारे हटाएं
develop-error-lens-correction = यह लेंस सुधार उपयोग नहीं हो सकता: { $technical-details }
develop-status-lens-profile-unusable = यह लेंस प्रोफ़ाइल इस फ़ोटो के लिए उपयोग नहीं हो सकता
develop-error-lens-profiles-import = लेंस प्रोफ़ाइल आयात करने में विफल: { $technical-details }
# The app-supplied filter name of the native lens-profile file dialog.
develop-lens-file-filter = Lensfun XML प्रोफ़ाइल
develop-status-lens-profile-already-imported = यह लेंस प्रोफ़ाइल फ़ाइल पहले से आयात है
# The structured import report. { $added } and { $more } are numeric;
# { $renamed-shape } is a stable select key ("none"/"one"/"two"/"three"/
# "more") that selects how many raw old/new name pairs the message shows, so
# no renamed list is flattened into an English string. The string literals
# keep the exact spaces and punctuation of the previous status.
develop-status-lens-profiles-imported = आयात की गईं { $added ->
    [one] { $added } लेंस प्रोफ़ाइल प्रविष्टि
   *[other] { $added } लेंस प्रोफ़ाइल प्रविष्टियां
}{ $renamed-shape ->
    [none] { "" }
    [one] { "; नाम बदला " }“{ $old-1 }” → “{ $new-1 }”
    [two] { "; नाम बदला " }“{ $old-1 }” → “{ $new-1 }”, “{ $old-2 }” → “{ $new-2 }”
    [three] { "; नाम बदला " }“{ $old-1 }” → “{ $new-1 }”, “{ $old-2 }” → “{ $new-2 }”, “{ $old-3 }” → “{ $new-3 }”
   *[more] { "; नाम बदला " }“{ $old-1 }” → “{ $new-1 }”, “{ $old-2 }” → “{ $new-2 }”, “{ $old-3 }” → “{ $new-3 }”, और { $more } अधिक
}

# The look panel. Look and profile names, camera names, and diagnostics are
# raw values and stay verbatim. Camera-profile presentation reuses the shared
# develop-profile-* messages through develop::profile_text.
develop-look-profile-label = कैमरा प्रोफ़ाइल
develop-look-profile-label-hint = कैमरे ने जो रोशनी मापी वह रंग कैसे बनती है
# The raw file diagnostic is identified as technical details.
develop-look-profile-not-used = ⚠ प्रोफ़ाइल उपयोग नहीं होता: { $technical-details }
# { $camera } is the raw camera name.
develop-look-default-for-camera = { $camera } की नई फ़ोटो के लिए उपयोग करें
# { $group } is a stable select key ("color"/"film"/"cinema"/"black-white"/
# "imported") of the look group, never the translated label.
develop-look-group = { $group ->
    [color] रंग
    [film] फ़िल्म
    [cinema] सिनेमा
    [black-white] B&W
   *[imported] आयातित
}
develop-look-empty-hint = यहां उपयोग करने के लिए रंग टेबल (.cube) आयात करें.
# The hover text of the Import… button (develop-action-import).
develop-look-import-button-hint = रंग टेबल (.cube) और कैमरा प्रोफ़ाइल (.dcp)
# { $name } is the raw look name; the raw file diagnostic is identified as
# technical details.
develop-look-not-used = ⚠ “{ $name }” उपयोग नहीं होता: { $technical-details }
develop-look-amount = मात्रा
# The display name of the tile that stands for the photo without a look. The
# functional name of that synthetic look stays unchanged.
develop-look-none = कोई नहीं
# { $look-kind } is "none" or "some" with the raw look name in { $name }.
develop-look-section-title = { $look-kind ->
    [none] लुक
   *[some] लुक: { $name }
}
develop-look-remove-from-list = सूची से हटाएं
# { $name } is the raw shown name of the imported file. This text came from a
# Rust line-continuation literal; the whitespace is byte-identical.
develop-look-remove-hint = “{ $name }” को सूची से हटाएं. इसका उपयोग करने वाली फ़ोटो जैसी हैं वैसी रहती हैं, और आप इसे फिर आयात कर सकते हैं
develop-error-look-previews = लुक दिखाने में विफल: { $technical-details }
develop-error-look-list-store = लुक की सूची संग्रहीत करने में विफल: { $technical-details }
develop-error-look-import = लुक आयात करने में विफल: { $technical-details }
# The structured import status. { $kind } is a stable select key
# ("look"/"profile-camera"/"profile"); { $name } and { $camera } are raw
# values shown verbatim by the branches that use them.
develop-status-look-imported = { $kind ->
    [look] लुक “{ $name }” आयात किया गया
    [profile-camera] { $camera } के लिए प्रोफ़ाइल “{ $name }” आयात किया गया
   *[profile] प्रोफ़ाइल “{ $name }” आयात किया गया
}
# The app-supplied filter name of the native look file dialog.
develop-look-file-filter = लुक और कैमरा प्रोफ़ाइल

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
develop-layers-add-menu = + परत
develop-layers-add-question = इसे कौन सा क्षेत्र बदलना चाहिए?
develop-layers-whole-photo = पूरी फ़ोटो
develop-layers-add-menu-hint = सभी समायोजन वाली परत जोड़ें, पूरी फ़ोटो या उसके हिस्से के लिए
develop-layers-action-group = समूह
develop-layers-action-duplicate = डुप्लिकेट
develop-layers-action-ungroup = समूह हटाएं
develop-layers-save-as-template = टेम्पलेट के रूप में सहेजें…
# The toolbar button hints, combined with their shortcut by shortcut-hint.
develop-layers-group-hint = चयनित परतों का समूह बनाएं
develop-layers-duplicate-hint = चयनित परतों की डुप्लिकेट बनाएं
develop-layers-delete-hint = चयनित परतें हटाएं
develop-layers-select-first-hint = पहले एक परत चुनें
develop-layers-nodes-toggle = नोड
develop-layers-nodes-toggle-hint = परतें और मास्क जुड़े नोड के रूप में दिखाएं, परतों के बीच मास्क ले जाने के लिए
# Also the hover text of the background node in the node view.
develop-layers-background-hint = पूरी फ़ोटो समायोजित करें
# Also the plain hover text of the eye button in the node view.
develop-layers-show-hide = दिखाएं या छिपाएं
# { $collapsed-kind } is a stable select key ("collapsed"/"expanded").
develop-layers-group-visibility-hint = { $collapsed-kind ->
    [collapsed] इस समूह की परतें दिखाएं
   *[expanded] इस समूह की परतें छिपाएं
}
develop-layers-color-tag-hint = रंग बदलें
develop-layers-move-down-hint = नीचे ले जाएं
develop-layers-move-up-hint = ऊपर ले जाएं
# { $modifiers } is the raw formatted command modifier of the platform. The
# newline is byte-identical to the previous literal.
develop-layers-name-hint = नाम बदलने के लिए डबल-क्लिक करें, अधिक के लिए राइट-क्लिक करें.{ "\u000A" }{ $modifiers }+क्लिक और Shift+क्लिक कई परतें चुनते हैं.
develop-layers-opacity = अपारदर्शिता
develop-layers-blend-mode = ब्लेंड मोड
# { $count } is the numeric number of layers in the group.
develop-layers-group-count = { $count ->
    [one] { $count } परत
   *[other] { $count } परतें
} वाला समूह
develop-layers-add-for = इसके लिए परत जोड़ें

# The mask section, the mask shape settings, and the brush settings.
develop-layers-add-area-menu = + क्षेत्र
develop-layers-add-area-hint = इस परत के मास्क में क्षेत्र जोड़ें
develop-layers-show-mask = मास्क दिखाएं
develop-layers-show-mask-hint = मास्क किए गए क्षेत्र को लाल रंगें. बिना किसी परिवर्तन वाली परतें हमेशा इसे दिखाती हैं
develop-layers-whole-photo-mask-note = परत पूरी फ़ोटो बदलती है.
develop-layers-edit-mask-hint = यह मास्क संपादित करें
develop-layers-remove-hint = हटाएं
develop-layers-feather = फ़ेदर
develop-layers-edge-smoothness = किनारा चिकनापन
develop-layers-edge-smoothness-hint = चमक और रंग सीमाओं में शोर और महीन बनावट अनदेखा करें
develop-layers-density = घनत्व
develop-layers-invert = उलटें
develop-layers-linear-gradient-note = फ़ोटो पर हैंडल खींचें. पूरा प्रभाव हरे से शुरू होता है.
develop-layers-radial-gradient-note = फ़ोटो पर हैंडल खींचें: हरा ले जाता है, लाल आकार बदलता है, नीला घुमाता है.
develop-layers-brush-paint = पेंट करें
develop-layers-brush-paint-hint = मास्क में जोड़ें
develop-layers-brush-erase = मिटाएं
develop-layers-brush-erase-hint = मास्क से हटाएं (या पेंट करते समय Alt दबाए रखें)
develop-layers-brush-clear = साफ़ करें
develop-layers-darkest = सबसे गहरा
develop-layers-brightest = सबसे चमकीला
# Also the smoothness slider of the color range in the area tools.
develop-layers-smoothness = चिकनापन
# Also the pick label of the color range in the area tools.
develop-layers-pick-from-photo = फ़ोटो से चुनें
develop-layers-pick-luminance-hint = वहां की चमक चुनने के लिए फ़ोटो पर क्लिक करें
# This text came from a Rust line-continuation literal; the whitespace is
# byte-identical to the previous text.
develop-layers-subject-note = रंग से चुना गया. अगर कुछ गायब है, तो विषय टूल से दूसरा बॉक्स बनाएं, या ब्रश से पेंट करें.
# Also the weak note of the people mask in the people tool.
develop-layers-sky-note = अगर कुछ गायब है या बहुत अधिक है, तो ब्रश जोड़ें.
develop-layers-brush-size = आकार
develop-layers-brush-hardness = कठोरता
develop-layers-brush-strength = ताकत
develop-layers-pen-pressure = पेन दबाव
develop-layers-brush-note = पेंट करने के लिए फ़ोटो पर खींचें. [ और ] आकार बदलते हैं.

# The area tools: the color range and the canvas note of the active tool.
develop-areas-remove-color-hint = हटाने के लिए क्लिक करें
develop-areas-pick-color-hint = फ़ोटो के रंग पर क्लिक करें. Shift+क्लिक दूसरा रंग जोड़ता है
develop-areas-tolerance = सहनशीलता
# { $note } is a stable select key of the canvas note.
develop-canvas-note = { $note ->
    [camera-jpeg] कैमरे का JPEG
    [before] पहले
    [guides] उन किनारों के साथ रेखाएं खींचें जो ऊर्ध्वाधर या क्षैतिज होनी चाहिए
    [repair] किसी धब्बे या लाल आंख पर क्लिक करें, या उसके ऊपर पेंट करें
    [brush-dodge] हल्का करने के लिए पेंट करें. Alt इसे वापस लेता है
    [brush-burn] गहरा करने के लिए पेंट करें. Alt इसे वापस लेता है
    [brush] पेंट करें. Alt मिटाता है
    [linear] पूरे प्रभाव से वहां तक खींचें जहां यह समाप्त होता है
    [radial] केंद्र से किनारे तक खींचें
    [luminance] चुनने के लिए चमक पर क्लिक करें
    [range-color] चुनने के लिए रंग पर क्लिक करें. Shift+क्लिक दूसरा रंग जोड़ता है
    [hue] रंग पर क्लिक करें, या रंग व्हील में चुनें
    [subject] पूरे विषय के चारों ओर बॉक्स खींचें
    [mixer-color] बदलने के लिए रंग पर क्लिक करें
    [grey] किसी ऐसी चीज़ पर क्लिक करें जो ग्रे होनी चाहिए
   *[color-chart] कोनों को 24 रंग पैच वालों पर ले जाएं
}

# The people tool and the retouch menu. The part and retouch names that are
# stored as layer names stay raw through parts_name and Retouch::name; these
# selects are the display mapping with stable keys.
# { $part } is a stable select key of a person part.
develop-person-part-name = { $part ->
    [person] पूरा व्यक्ति
    [head] सिर
    [hair] बाल
    [clothes] कपड़े
    [face-skin] चेहरे की त्वचा
    [body-skin] शरीर की त्वचा
    [eyes] आंखें
    [irises] आइरिस
    [eyebrows] भौहें
    [lips] होंठ
   *[teeth] दांत
}
# { $part } is a stable select key of a person part.
develop-person-part-hint = { $part ->
    [person] कपड़ों और जो वे पकड़े हैं उसके साथ
    [head] बाल, चेहरा, टोपी और चश्मा, गर्दन के बिना
    [hair] दाढ़ी भी, अगर वे लंबी हैं
    [clothes] वे जो कुछ पहनते हैं सब
    [face-skin] आंखों, भौहों और मुंह के बिना, उदाहरण के लिए इसे चिकना करने के लिए
    [body-skin] गर्दन, बांहें, हाथ और पैर
    [eyes] दोनों आंखों की पलकों के बीच सब कुछ
    [irises] पुतलियों के साथ दोनों आंखों का रंगा हिस्सा
    [eyebrows] दोनों भौहें
    [lips] मुंह के अंदर के बिना
   *[teeth] खुले मुंह का अंदर
}
# Also the "People" menu button of the layers panel.
develop-people-name = लोग
develop-people-retouch-label = रिटच
develop-people-remove-blemishes = दाग हटाएं
develop-people-remove-blemishes-hint = चेहरों पर फुंसी और छोटे धब्बे ठीक करें. फिर आप हर मरम्मत बदल सकते हैं
develop-people-remove-red-eyes = लाल आंखें हटाएं
develop-people-remove-red-eyes-hint = फ़्लैश से लाल हुई पुतलियों को गहरा करें
# { $retouch } is a stable select key. The English branches are
# byte-identical to Retouch::name, which stays the stored layer name.
develop-retouch-name = { $retouch ->
    [smooth-skin] चिकनी त्वचा
    [brighten-eyes] आंखें चमकीली करें
   *[whiten-teeth] दांत सफ़ेद करें
}
# { $retouch } is a stable select key, shared with develop-retouch-name. The
# smooth-skin text came from a Rust line-continuation literal; the whitespace
# is byte-identical.
develop-retouch-hint = { $retouch ->
    [smooth-skin] त्वचा को अधिक समान बनाने और उसके रोमछिद्र रखने वाली परत जोड़ें. इसे विवरण टैब में बदलें
    [brighten-eyes] सभी आंखों को अधिक चमकीली और साफ़ बनाने वाली परत जोड़ें
   *[whiten-teeth] दांतों को अधिक चमकीले और कम पीले बनाने वाली परत जोड़ें
}
develop-people-choose = लोग चुनें…
develop-people-choose-hint = केवल कुछ को चुनने के लिए इस फ़ोटो के लोग फिर खोजें
develop-people-everyone = सभी
develop-people-everyone-hint = सभी लोगों के ये हिस्से चुनें
develop-people-person-hint = केवल इस व्यक्ति को चुनें. उन्हें जोड़ने के लिए दूसरों पर क्लिक करें
# { $number } is the numeric 1-based index of the portrait.
develop-people-person-number = व्यक्ति { $number }

# The node view. The window title is display-only; the window keeps the
# stable identity salt "Nodes" in node_view.rs.
develop-nodes-title = नोड
develop-nodes-photo = फ़ोटो
develop-nodes-look = लुक
develop-nodes-result = परिणाम
develop-nodes-mask = मास्क
develop-nodes-drag-layer-hint = क्रम बदलने के लिए इसे दूसरी परत पर खींचें
develop-nodes-drag-mask-hint = वहां उपयोग करने के लिए इसे दूसरी परत पर खींचें. अगर उसके पास मास्क है, तो वे बदले जाते हैं
# The node summary wrappers take each part as a complete message or raw value
# in a named argument, so translations reorder the parts instead of
# assembling fragments; a single part needs no wrapper.
develop-nodes-summary-two = { $first } · { $second }
develop-nodes-summary-three = { $first } · { $second } · { $third }
# { $count } is the numeric number of layers in the group.
develop-nodes-layer-count = { $count ->
    [one] { $count } परत
   *[other] { $count } परतें
}
develop-nodes-mask-empty = खाली
# { $shape } is the display name of the first mask component, formatted as a
# complete message; { $count } is the numeric number of the other ones.
develop-nodes-mask-summary = { $shape } + { $count }

# Shared selects of the layers and mask UI. The English branches are
# byte-identical to the previous Debug and literal texts.
# { $mode } is a stable select key of a blend mode.
develop-blend-mode-name = { $mode ->
    [normal] सामान्य
    [multiply] मल्टीप्लाई
    [screen] स्क्रीन
    [overlay] ओवरले
    [soft-light] सॉफ्टलाइट
    [hard-light] हार्डलाइट
    [color] रंग
    [luminosity] ल्यूमिनोसिटी
    [hue] ह्यू
    [saturation] सैचुरेशन
    [difference] अंतर
    [lighter-color] लाइटरकलर
   *[darker-color] डार्करकलर
}
# { $combine } is a stable select key of a mask combine mode.
develop-mask-combine-name = { $combine ->
    [add] जोड़ें
    [subtract] घटाएं
   *[intersect] प्रतिच्छेद
}
# { $shape } is a stable select key of a mask shape or area tool; { $parts }
# is the display name of the people parts, formatted as a complete message
# and used only by the people branch. The English branches are byte-identical
# to shape_name, which stays the stored functional name.
develop-mask-shape-name = { $shape ->
    [linear-gradient] लीनियर ग्रेडिएंट
    [radial-gradient] रेडियल ग्रेडिएंट
    [brightness-range] चमक सीमा
    [color-range] रंग सीमा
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
develop-status-layers-deleted = हटाई गईं { $count ->
    [one] { $count } परत
   *[other] { $count } परतें
}
# { $count } is the numeric number of duplicated layers.
develop-status-layers-duplicated = डुप्लिकेट की गईं { $count ->
    [one] { $count } परत
   *[other] { $count } परतें
}
# { $count } is the numeric number of grouped layers.
develop-status-layers-grouped = समूहित की गईं { $count ->
    [one] { $count } परत
   *[other] { $count } परतें
}
develop-status-group-dissolved = समूह भंग किया गया
# { $name } is the raw name of the added layer.
develop-status-layer-added = परत जोड़ी गई: { $name }
develop-status-looking-for-subject = विषय खोज रहे हैं…
develop-status-subject-selected = विषय चुना गया. अधिक बॉक्स या ब्रश से सुधारें
develop-status-looking-for-sky = आकाश खोज रहे हैं…
develop-status-sky-selected = आकाश चुना गया. ब्रश से सुधारें
# Also the label while the people mask searches in the people tool.
develop-status-looking-for-people = लोग खोज रहे हैं…
# { $found-kind } is a stable select key ("none"/"one"/"many"); { $count } is
# the numeric number of faces and is used only by the many branch.
develop-status-faces-found = { $found-kind ->
    [none] कोई चेहरा नहीं मिला
    [one] एक चेहरा मिला
   *[many] { $count } चेहरे मिले
}
develop-status-no-face-found = कोई चेहरा नहीं मिला. जांचें कि सही चीजें चयनित हैं
# { $name } is the raw stored name of the selected parts.
develop-status-parts-selected = चयनित: { $name }. दाएं ओर अधिक हिस्से चुनें
# { $moved-kind } is a stable select key ("exchanged"/"moved").
develop-status-mask-moved = { $moved-kind ->
    [exchanged] दोनों परतों के मास्क बदले गए
   *[moved] मास्क दूसरी परत पर ले जाया गया
}

# Errors of the layers, areas, people, and nodes. Structured service and task
# errors map at the app boundary; unmapped diagnostics stay raw technical
# details after the colon, byte-identical to the old contexts.
develop-error-layers-delete = परतें हटाने में विफल: { $technical-details }
develop-error-layers-duplicate = परतें डुप्लिकेट करने में विफल: { $technical-details }
develop-error-layers-toggle = परतें टॉगल करने में विफल: { $technical-details }
develop-error-layers-group = परतें समूहित करने में विफल: { $technical-details }
develop-error-layers-ungroup = समूह हटाने में विफल: { $technical-details }
# Shared by the layers panel and the node view.
develop-error-layer-toggle = परत टॉगल करने में विफल: { $technical-details }
# Shared by the layers panel and the node view.
develop-error-layer-move = परत ले जाने में विफल: { $technical-details }
develop-error-layer-color-tag = रंग टैग सेट करने में विफल: { $technical-details }
develop-error-layer-thumbnail = परत थंबनेल रेंडर करने में विफल: { $technical-details }
develop-error-layer-rename = परत का नाम बदलने में विफल: { $technical-details }
develop-error-layer-opacity = अपारदर्शिता सेट करने में विफल: { $technical-details }
develop-error-layer-blend-mode = ब्लेंड मोड सेट करने में विफल: { $technical-details }
develop-error-layer-adjustments = समायोजन बदलने में विफल: { $technical-details }
develop-error-mask-combine = संयोजन मोड सेट करने में विफल: { $technical-details }
develop-error-mask-remove = मास्क हटाने में विफल: { $technical-details }
develop-error-mask-feather = फ़ेदर सेट करने में विफल: { $technical-details }
develop-error-mask-edge-smoothness = किनारा चिकनापन सेट करने में विफल: { $technical-details }
develop-error-mask-density = घनत्व सेट करने में विफल: { $technical-details }
develop-error-mask-invert = मास्क उलटने में विफल: { $technical-details }
# Shared by the layers panel, the area tools, and the people tool.
develop-error-mask-change = मास्क बदलने में विफल: { $technical-details }
develop-error-mask-clear-strokes = स्ट्रोक साफ़ करने में विफल: { $technical-details }
develop-error-mask-add = मास्क जोड़ने में विफल: { $technical-details }
develop-error-layer-add = परत जोड़ने में विफल: { $technical-details }
develop-error-range-color-pick = सीमा रंग चुनने में विफल: { $technical-details }
# Shared by the area tools and the people tool.
develop-error-nothing-selected = कुछ चयनित नहीं: { $technical-details }
develop-error-nothing-changed = कुछ नहीं बदला: { $technical-details }
develop-error-mask-move = मास्क ले जाने में विफल: { $technical-details }

# The crop tool. Fixed ratio names are raw numeric readouts in Rust
# ("{long} : {short}"), so only the worded ones are catalog messages.
develop-crop-ratio-label = अनुपात
develop-crop-ratio-free = मुफ़्त
develop-crop-ratio-original = मूल
develop-crop-swap = बदलें
develop-crop-swap-hint = चौड़ाई और ऊंचाई बदलें
develop-crop-straighten = सीधी करें
develop-crop-perspective-vertical = ऊर्ध्वाधर
develop-crop-perspective-horizontal = क्षैतिज
# The turn buttons keep their icons in the catalog message, so Rust does not
# assemble the icon and the word from fragments.
develop-crop-turn-left = ⟲ बाएं
develop-crop-turn-left-hint = 90° वामावर्त घुमाएं
develop-crop-turn-right = ⟳ दाएं
develop-crop-turn-right-hint = 90° दक्षिणावर्त घुमाएं
develop-crop-flip = पलटें
develop-crop-flip-hint = बाएं और दाएं बदलें
develop-crop-reset = रीसेट करें
develop-crop-reset-hint = पूरी फ़ोटो दिखाएं जैसी वह ली गई थी
# Shared by the crop and the repair tool.
develop-done = हो गया
develop-crop-done-hint = क्रॉप टूल बंद करें (Enter)
develop-crop-straighten-by-lines = रेखाओं से सीधी करें
# { $upright } is a stable select key ("level"/"vertical"/"full"). The hints
# are complete messages: the previous ", by lines that are found in it" suffix
# is part of each branch, not assembled in Rust.
develop-crop-upright-name = { $upright ->
    [level] स्तर
    [vertical] ऊर्ध्वाधर
   *[full] पूरा
}
develop-crop-upright-hint = { $upright ->
    [level] इसमें मिली रेखाओं से केवल फ़ोटो घुमाएं
    [vertical] इसमें मिली रेखाओं से दीवारों और अन्य ऊर्ध्वाधर रेखाओं को समानांतर बनाएं
   *[full] इसमें मिली रेखाओं से ऊर्ध्वाधर और क्षैतिज रेखाओं को समानांतर बनाएं
}
develop-crop-draw-lines = रेखाएं खींचें
# The previous Rust line-continuation literal is byte-identical here.
develop-crop-draw-lines-hint = उन किनारों के साथ खींचें जो ऊर्ध्वाधर या क्षैतिज होने चाहिए. एक रेखा फ़ोटो घुमाती है. एक तरह की दो पर्सपेक्टिव भी सुधारती हैं
develop-crop-remove-lines = रेखाएं हटाएं
develop-crop-remove-lines-hint = फ़ोटो जैसी है वैसी रहती है
develop-status-crop-line-too-strong = इस रेखा को बहुत मज़बूत सुधार चाहिए होगा
develop-status-looking-for-lines = रेखाएं खोज रहे हैं…
develop-status-photo-straightened = फ़ोटो सीधी की गई

# The repair tool.
develop-error-repairs-place = मरम्मत रखने में विफल: { $technical-details }
develop-error-repair-move = मरम्मत ले जाने में विफल: { $technical-details }
develop-error-repair-source-move = स्रोत ले जाने में विफल: { $technical-details }
develop-error-nothing-repaired = कुछ मरम्मत नहीं हुआ: { $technical-details }
develop-error-repair-delete = मरम्मत हटाने में विफल: { $technical-details }
develop-status-repair-deleted = मरम्मत हटाई गई
develop-error-repair-change = मरम्मत बदलने में विफल: { $technical-details }
# { $number } is the raw 1-based index of the selected repair, { $count } the
# raw total number of repairs.
develop-repair-selected = { $count } में से मरम्मत { $number }
develop-repair-new = नई मरम्मत
# { $kind } is a stable select key ("heal"/"clone"/"red-eye").
develop-repair-kind-name = { $kind ->
    [heal] हील
    [clone] क्लोन
   *[red-eye] लाल आंख
}
develop-repair-kind-hint = { $kind ->
    [heal] धब्बे के आसपास के रंग और चमक के साथ, दूसरे हिस्से की संरचना उपयोग करें
    [clone] दूसरे हिस्से को जैसा है वैसा कॉपी करें
   *[red-eye] लाल पुतली को गहरा करें. वृत्त में बाकी सब रहता है
}
develop-repair-size = आकार
develop-repair-softness = नरमी
develop-repair-other-source = दूसरा स्रोत
develop-repair-other-source-hint = फ़ोटो का दूसरा हिस्सा उपयोग करें. आप सफ़ेद वृत्त भी खींच सकते हैं
# Combined with its shortcut by shortcut-hint, like the toolbar hints.
develop-repair-delete-hint = यह मरम्मत हटाएं
develop-repair-delete-all = सभी हटाएं
develop-error-repairs-delete = मरम्मत हटाने में विफल: { $technical-details }
# { $count } is the raw number of deleted repairs. The previous English used
# the plural for every count, also for one; that output stays byte-identical.
develop-status-repairs-deleted = { $count } मरम्मत हटाई गईं
develop-repair-note = मरम्मत सभी परतों और समायोजन के नीचे फ़ोटो बदलती हैं.

# The repair search.
develop-repair-search-dust = धूल
develop-repair-search-sensitivity = संवेदनशीलता
develop-repair-search-dust-hint = चिकने क्षेत्रों पर छोटे गहरे धब्बे ठीक करें, उदाहरण के लिए आकाश में
develop-repair-search-find-dust = धूल खोजें
develop-repair-search-skin = त्वचा
# The previous Rust line-continuation literal is byte-identical here.
develop-repair-search-blemishes-hint = चेहरों पर फुंसी और छोटे धब्बे ठीक करें. गहरे तिल रहते हैं. मरम्मत बदलने या हटाने के लिए वृत्त पर क्लिक करें
develop-repair-search-find-blemishes = दाग खोजें
develop-repair-search-eyes = आंखें
develop-repair-search-red-eyes-hint = फ़्लैश से लाल हुई पुतलियों को गहरा करें. एक को हाथ से सुधारने के लिए, ऊपर लाल आंख चुनें और उस पर क्लिक करें
develop-repair-search-find-red-eyes = लाल आंखें खोजें
develop-repair-search-all = सभी मरम्मत
develop-repair-search-copy = कॉपी करें
develop-repair-search-copy-hint = एक ही धूल वाली अन्य फ़ोटो के लिए. कई फ़ोटो में पेस्ट करने के लिए, उन्हें लाइब्रेरी में चुनें और उनमें से एक पर राइट-क्लिक करें
develop-repair-search-paste = पेस्ट करें
develop-repair-search-paste-hint = इस फ़ोटो में कैमरा सेंसर की वही जगहें ठीक करें
develop-status-looking-for-dust = धूल खोज रहे हैं…
develop-status-looking-for-blemishes = दाग खोज रहे हैं…
develop-status-looking-for-red-eyes = लाल आंखें खोज रहे हैं…
develop-status-pasting-repairs = मरम्मत पेस्ट कर रहे हैं…
develop-status-no-repairs-to-copy = कॉपी करने के लिए कुछ नहीं. लाल आंखें अन्य फ़ोटो में दूसरी जगह हैं
# { $count } is the raw number of copied repairs.
develop-status-repairs-copied = { $count ->
    [one] { $count } मरम्मत कॉपी की गई
   *[other] { $count } मरम्मत कॉपी की गईं
}
develop-error-repairs-find = मरम्मत खोजने में विफल: { $technical-details }
# The search results are complete messages with raw numeric arguments, so a
# cached status renders again in another catalog. { $outside } is the raw
# number of found repairs without a source; the previous English used no noun
# for it, and that stays byte-identical.
develop-status-no-red-eyes-found = कोई लाल आंख नहीं मिली
develop-status-no-red-eyes-found-with-outside = कोई लाल आंख नहीं मिली. { $outside } इस फ़ोटो में फिट नहीं हुए
develop-status-nothing-new-to-repair = मरम्मत के लिए कुछ नया नहीं
develop-status-nothing-new-to-repair-with-outside = मरम्मत के लिए कुछ नया नहीं. { $outside } इस फ़ोटो में फिट नहीं हुए
develop-status-repairs-added = { $count ->
    [one] { $count } मरम्मत जोड़ी गई
   *[other] { $count } मरम्मत जोड़ी गईं
}
develop-status-repairs-added-with-outside = { $count ->
    [one] { $count } मरम्मत जोड़ी गई. { $outside } इस फ़ोटो में फिट नहीं हुए
   *[other] { $count } मरम्मत जोड़ी गईं. { $outside } इस फ़ोटो में फिट नहीं हुए
}
# { $count } is the raw number of photos to repair.
develop-status-repairing-photos = { $count ->
    [one] { $count } फ़ोटो ठीक कर रहे हैं…
   *[other] { $count } फ़ोटो ठीक कर रहे हैं…
}
# Shared by pasting into the open photo and into library photos.
develop-error-repairs-paste = मरम्मत पेस्ट करने में विफल: { $technical-details }
# The copy report for library photos. { $changed } is the raw number of
# changed photos, { $outside } of repairs without a source, { $failed } of
# failed photos. Each combination is a complete message; the previous English
# assembled them from fragments.
develop-status-repairs-pasted = { $changed ->
    [one] { $changed } फ़ोटो ठीक की गई
   *[other] { $changed } फ़ोटो ठीक की गईं
}
develop-status-repairs-pasted-with-outside = { $changed ->
    [one] { $changed } फ़ोटो ठीक की गई
   *[other] { $changed } फ़ोटो ठीक की गईं
}. { $outside ->
    [one] { $outside } मरम्मत
   *[other] { $outside } मरम्मत
} फिट नहीं हुईं
develop-status-repairs-pasted-with-failed = { $changed ->
    [one] { $changed } फ़ोटो ठीक की गई
   *[other] { $changed } फ़ोटो ठीक की गईं
}. { $failed ->
    [one] { $failed } फ़ोटो
   *[other] { $failed } फ़ोटो
} विफल
develop-status-repairs-pasted-with-outside-and-failed = { $changed ->
    [one] { $changed } फ़ोटो ठीक की गई
   *[other] { $changed } फ़ोटो ठीक की गईं
}. { $outside ->
    [one] { $outside } मरम्मत
   *[other] { $outside } मरम्मत
} फिट नहीं हुईं. { $failed ->
    [one] { $failed } फ़ोटो
   *[other] { $failed } फ़ोटो
} विफल

# The canvas and its zoom. { $kind } is a stable select key ("fit"/"scale");
# { $percent } is the raw numeric readout, formatted in Rust ("{:.0}") so it
# stays byte-identical; the catalog supplies the wording around it.
develop-canvas-zoom = { $kind ->
    [fit] फ़िट { $percent }%
   *[scale] { $percent }%
}
develop-canvas-zoom-in-hint = ज़ूम इन (स्क्रॉल व्हील)
develop-canvas-fit-hint = विंडो में फ़िट करें (फ़ोटो पर डबल-क्लिक करें)
develop-canvas-zoom-out-hint = ज़ूम आउट (स्क्रॉल व्हील)
# The empty canvas reuses develop-no-photo-open for its label.
develop-canvas-choose-in-library = लाइब्रेरी में एक चुनें

# The focus mode. { $name } is the raw stored filename of the shown photo.
# The separator and wording come from the catalog, not from Rust fragments.
develop-focus-opening = { $name }  ·  खुल रहा है…
# { $zoom } is the complete zoom message, formatted as a named argument.
develop-focus-zoom = { $name }  ·  { $zoom }
develop-focus-before = पहले
develop-focus-before-hint = फ़ोटो बिना संपादन दिखाएं
develop-focus-compare-hint = बाएं असंपादित, दाएं संपादित
# Combined with its shortcut by shortcut-hint, like the toolbar hints.
develop-focus-show-panels = पैनल फिर दिखाएं
# { $hint } is the complete shortcut hint, formatted as a named argument; the
# previous Rust concatenation appended " or Esc" to it.
develop-focus-exit = बाहर निकलें
develop-focus-exit-hint = { $hint } या Esc

# The focus points.
develop-focus-points-name = फ़ोकस बिंदु
develop-focus-points-hint = दिखाएं कि कैमरा कहां फ़ोकस किया
develop-focus-points-unavailable = कैमरे ने इस फ़ोटो में कोई फ़ोकस बिंदु संग्रहीत नहीं किया

# The camera JPEG.
develop-camera-jpeg-name = कैमरा JPEG
develop-camera-jpeg-hint = कैमरे ने जो JPEG बनाया वह दिखाएं, आपके संपादन के बिना
develop-camera-jpeg-opening = JPEG खोल रहे हैं…
develop-error-camera-jpeg-cannot-show = JPEG दिखाया नहीं जा सकता: { $technical-details }
develop-error-camera-jpeg-show = JPEG दिखाने में विफल: { $technical-details }

# The loupe. The "100%" corner label is a pure numeric readout and stays raw.
develop-loupe-hint = दूसरा हिस्सा देखने के लिए खींचें, या फ़ोटो पर क्लिक करें
develop-error-loupe-update = 100% व्यू अपडेट करने में विफल: { $technical-details }

# The filmstrip. All counts and dimensions are raw numbers.
develop-filmstrip-empty = लाइब्रेरी कोई फ़ोटो नहीं दिखाती
# { $position } is the raw 1-based position, { $count } the raw number of photos.
develop-filmstrip-position = { $count } में से { $position }
# { $name } is the raw filename, { $variant } the raw copy number.
develop-filmstrip-variant = { $name }, कॉपी { $variant }
# { $cropped } is a stable select key ("cropped"/"neutral"); { $width } and
# { $height } are the raw pixel dimensions.
develop-filmstrip-size = { $cropped ->
    [cropped] { $width } × { $height }, क्रॉप की गई
   *[neutral] { $width } × { $height }
}

# The Develop tool bar. { $tool } is a stable select key of the button name.
# Names with their own messages reuse them: People (develop-people-name),
# Before (develop-focus-before), Compare (library-compare), Undo and Redo
# (library-undo, library-redo).
develop-tool-name = { $tool ->
    [cursor] कर्सर
    [repair] मरम्मत
    [gray] ग्रे
    [brush] ब्रश
    [linear] लीनियर
    [radial] रेडियल
    [brightness] चमक
    [color] रंग
    [wheel] व्हील
    [subject] विषय
    [dodge] डोज
    [sky] आकाश
   *[filmstrip] फ़िल्मस्ट्रिप
}
# Plain help messages, combined with their shortcut by shortcut-hint.
develop-tool-cursor-help = परतें चुनें और मास्क हैंडल खींचें
develop-tool-repair-help = धूल, दाग और पतली रेखाएं हटाएं
develop-tool-grey-help = व्हाइट बैलेंस सेट करने के लिए किसी ऐसी चीज़ पर क्लिक करें जो न्यूट्रल ग्रे होनी चाहिए
develop-tool-dodge-help = डोज और बर्न: फ़ोटो के हिस्सों को थोड़ा-थोड़ा हल्का या गहरा पेंट करें
develop-tool-compare-hint = स्प्लिट व्यू: बाएं असंपादित, दाएं संपादित. डिवाइडर खींचें
develop-tool-filmstrip-hint = नीचे लाइब्रेरी की फ़ोटो दिखाएं
develop-tool-export-hint = खुली फ़ोटो को निर्यात कतार में जोड़ें
develop-tool-export-name = निर्यात
develop-tool-mask-name = मास्क
develop-tool-people-select-label = चुनें
# Help messages with the mask suffix. { $command } is the raw formatted COMMAND
# modifier; { $shortcut } is the raw formatted key of the action. The bound and
# unbound variants are separate complete messages, so no prelocalized fragment
# is passed into another sentence. The line break after the first line is part
# of the message, byte-identical to the previous Rust "\n".
develop-tool-brush-help = वह क्षेत्र पेंट करें जिसे परत बदलती है ({ $shortcut }).
    चयनित परत के मास्क में जोड़ता है. अगर पृष्ठभूमि चयनित है, तो यह परत बनाता है ({ $command }+Z इसे हटाता है).
develop-tool-brush-help-no-shortcut = वह क्षेत्र पेंट करें जिसे परत बदलती है.
    चयनित परत के मास्क में जोड़ता है. अगर पृष्ठभूमि चयनित है, तो यह परत बनाता है ({ $command }+Z इसे हटाता है).
develop-tool-linear-help = एक तरफ से दूसरी तरफ ग्रेडिएंट के लिए फ़ोटो पर खींचें.
    चयनित परत के मास्क में जोड़ता है. अगर पृष्ठभूमि चयनित है, तो यह परत बनाता है ({ $command }+Z इसे हटाता है).
develop-tool-radial-help = गोल ग्रेडिएंट के लिए फ़ोटो पर खींचें.
    चयनित परत के मास्क में जोड़ता है. अगर पृष्ठभूमि चयनित है, तो यह परत बनाता है ({ $command }+Z इसे हटाता है).
develop-tool-brightness-help = उस चमक वाली सब कुछ चुनने के लिए फ़ोटो पर क्लिक करें.
    चयनित परत के मास्क में जोड़ता है. अगर पृष्ठभूमि चयनित है, तो यह परत बनाता है ({ $command }+Z इसे हटाता है).
develop-tool-color-help = उस रंग वाली सब कुछ चुनने के लिए फ़ोटो पर क्लिक करें.
    चयनित परत के मास्क में जोड़ता है. अगर पृष्ठभूमि चयनित है, तो यह परत बनाता है ({ $command }+Z इसे हटाता है).
develop-tool-wheel-help = रंग व्हील में रंगों की सीमा चुनें.
    चयनित परत के मास्क में जोड़ता है. अगर पृष्ठभूमि चयनित है, तो यह परत बनाता है ({ $command }+Z इसे हटाता है).
develop-tool-subject-help = चुनने के लिए किसी चीज़ के चारों ओर बॉक्स बनाएं.
    चयनित परत के मास्क में जोड़ता है. अगर पृष्ठभूमि चयनित है, तो यह परत बनाता है ({ $command }+Z इसे हटाता है).
develop-tool-sky-help = आकाश चुनें, उसके प्रतिबिंब के बिना.
    चयनित परत के मास्क में जोड़ता है. अगर पृष्ठभूमि चयनित है, तो यह परत बनाता है ({ $command }+Z इसे हटाता है).
develop-tool-people-help = लोगों को रिटच करें, या उनके बाल, त्वचा, आंखें या अन्य हिस्से चुनें.
    चुनना चयनित परत के मास्क में जोड़ता है. अगर पृष्ठभूमि चयनित है, तो यह परत बनाता है ({ $command }+Z इसे हटाता है).
develop-tool-mask-help = चयनित परत के मास्क को लाल रंगें ({ $shortcut }).
    बिना किसी परिवर्तन वाली परतें हमेशा इसे दिखाती हैं.
develop-tool-mask-help-no-shortcut = चयनित परत के मास्क को लाल रंगें.
    बिना किसी परिवर्तन वाली परतें हमेशा इसे दिखाती हैं.

# Print module. Product names, printer names, paper and photo size names,
# units, and symbolic glyphs are not translated.
print-no-photos = प्रिंट करने के लिए लाइब्रेरी में फ़ोटो चुनें या Develop में एक खोलें.
print-photos-not-loaded = चयनित फ़ोटो लोड नहीं हो सकीं.
print-photos-to-print = प्रिंट करने के लिए फ़ोटो:
print-photo-number = फ़ोटो { $number }
print-save-as-pdf = PDF के रूप में सहेजें…
print-print = प्रिंट करें
print-presets-title = प्रीसेट
print-my-presets = मेरे प्रीसेट
print-save-as-preset = प्रीसेट के रूप में सहेजें…
print-save-as-preset-hint = उन्हें फिर उपयोग करने के लिए वर्तमान सेटिंग सहेजें
# { $name } is the raw preset name.
status-print-preset-deleted = प्रिंट प्रीसेट "{ $name }" हटाया गया
error-print-presets-save = प्रीसेट सहेजने में विफल: { $technical-details }
status-print-preset-saved = प्रिंट प्रीसेट "{ $name }" सहेजा गया
print-preset-new-name = "{ $name }" का नया नाम
print-preset-name-label = प्रीसेट का नाम
print-preset-name-taken = दूसरे प्रीसेट का यह नाम है
status-print-preset-renamed = प्रिंट प्रीसेट का नाम "{ $name }" किया गया
print-printer = प्रिंटर
print-no-printers = कोई प्रिंटर नहीं मिला. इसके बजाय PDF के रूप में सहेजें.
print-choose-printer = प्रिंटर चुनें
print-printer-default = { $name } (डिफ़ॉल्ट)
print-copies = कॉपियां:
print-layout = लेआउट
print-template = टेम्पलेट
print-layout-template = { $template ->
    [single-image] एकल छवि
    [contact-sheet] कॉन्टैक्ट शीट
   *[picture-package] पिक्चर पैकेज
}
print-rotate-to-fit = फ़िट करने के लिए घुमाएं
print-alignment = संरेखण
print-alignment-value = { $alignment ->
   *[center] केंद्र
    [top-left] ऊपर बाएं
}
# Widget prefixes keep their trailing space inside a string literal.
print-rows-prefix = { "पंक्तियां: " }
print-columns-prefix = { "कॉलम: " }
print-spacing-prefix = { "अंतर: " }
print-cells = सेल:
print-cell-size = { $width }×{ $height } मिमी
print-add-cell = + सेल जोड़ें
print-page = पृष्ठ
print-paper = कागज़
print-paper-custom = कस्टम
print-orientation = अभिविन्यास
print-orientation-value = { $orientation ->
   *[portrait] पोर्ट्रेट
    [landscape] लैंडस्केप
}
print-margins = मार्जिन (मिमी):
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
    [none] कोई नहीं
    [print-glossy] प्रिंट ग्लॉसी
    [print-matte] प्रिंट मैट
   *[screen] स्क्रीन
}
print-sharpening-amount = मात्रा
print-nothing-to-preview = प्रीव्यू के लिए कुछ नहीं.
print-page-of = { $total } में से पृष्ठ { $current }
print-guides = गाइड
print-choose-printer-first = पहले प्रिंटर चुनें.
print-printer-gone = प्रिंटर गया. दूसरा चुनें.
print-file-filter-pdf = PDF
print-preset-changed-label = { "* " }{ $name }
print-preset-update = वर्तमान सेटिंग से अपडेट करें
print-preset-rename-menu = नाम बदलें…
print-preset-changed-hint = तब से सेटिंग बदलीं. प्रीसेट फिर उपयोग करने के लिए क्लिक करें.
print-preset-apply-hint = यह प्रीसेट लागू करने के लिए क्लिक करें

# Export module. Format and color space names, paths, and units are not translated.
export-format-dng = DNG (मूल कॉपी करें)
export-format-unknown = अज्ञात
export-overwrite-policy = { $policy ->
   *[ask] पूछें
    [rename] नाम बदलें
    [skip] छोड़ें
    [overwrite] ओवरराइट करें
}
export-status-wait-finished = वर्तमान निर्यात समाप्त होने तक प्रतीक्षा करें, या इसे रोकें
export-status-dropped = { $count ->
    [one] पहले की { $count } फ़ोटो, बिना फ़ाइल के: अब कतार में नहीं
   *[other] पहले की { $count } फ़ोटो, बिना फ़ाइल के: अब कतार में नहीं
}
export-status-preset-missing = प्रोजेक्ट का निर्यात प्रीसेट "{ $name }" अब मौजूद नहीं है
# { $filename } is raw. { $copy-kind } is zero or nonzero and gates the raw
# { $copy } variant number. { $project-kind } is same or different.
export-status-queued = { $filename }{ $copy-kind ->
    [zero] { "" }
   *[nonzero] , कॉपी { $copy }
} निर्यात कतार में जोड़ा गया: { $count ->
    [one] { $count } फ़ोटो
   *[other] { $count } फ़ोटो
}{ $project-kind ->
    [same] { "" }
    [folder] . पहली फ़ोटो का प्रोजेक्ट फ़ोल्डर और वॉटरमार्क तय करता है
   *[different] . पहली फ़ोटो का प्रोजेक्ट वॉटरमार्क तय करता है
}
export-status-queued-already = { $filename }{ $copy-kind ->
    [zero] { "" }
   *[nonzero] , कॉपी { $copy }
} पहले से निर्यात कतार में है
export-status-left-over = { $count ->
    [one] पिछले निर्यात से { $count } फ़ोटो बची. दूसरों को निर्यात करने के लिए कतार साफ़ करें
   *[other] पिछले निर्यात से { $count } फ़ोटो बचीं. दूसरों को निर्यात करने के लिए कतार साफ़ करें
}
export-queue-header = { $count ->
    [one] { $count } फ़ोटो कतार में
   *[other] { $count } फ़ोटो कतार में
}
export-queue-clear = साफ़ करें
export-queue-empty = कोई फ़ोटो कतार में नहीं. Develop या लाइब्रेरी में निर्यात चुनें.
export-queue-remove-hint = कतार से हटाएं. फ़ोटो लाइब्रेरी में रहती है
export-queue-photo-label-copy = { $filename }, कॉपी { $number }
export-action-publish = प्रकाशित करें…
export-action-export-and-publish = निर्यात और प्रकाशित करें…
export-action-publish-hint = पहले गैलरी और आगंतुक क्या कर सकते हैं पूछता है
export-action-not-ready-hint = पहले फ़ोटो कतार में लगाएं और चुनें कि उन्हें कहां सहेजें
export-action-export = निर्यात करें
export-action-export-hint = कतार में लगी फ़ोटो निर्यात करें
export-camera-jpeg = RAW+JPEG जोड़े का कैमरा JPEG
export-camera-jpeg-publish-hint = कैमरे ने जो JPEG बनाया वह प्रकाशित करता है, आपके संपादन के बिना
export-camera-jpeg-hint = कैमरे ने जो JPEG बनाया वह निर्यात करता है, आपके संपादन के बिना, लेकिन नीचे की सभी सेटिंग के साथ. अन्य फ़ोटो सामान्य रूप से निर्यात होती हैं.
export-camera-jpeg-disabled-hint = मूल की कॉपियां हमेशा RAW फ़ाइल होती हैं
export-watermark = वॉटरमार्क
export-file = फ़ाइल
export-format = फ़ॉर्मेट
export-quality = गुणवत्ता
export-lossless = लॉसलेस
export-lossless-hint = हर पिक्सेल जैसा है वैसा रखता है. फ़ाइलें बहुत बड़ी होती हैं
export-bit-depth = बिट गहराई
export-bit-depth-value = { $depth ->
    [bits-8] 8 बिट
   *[bits-16] 16 बिट
}
export-hdr-color-space-hint = रंग स्थान: Rec. 2020, 10 बिट
export-hdr-jpeg-hint = फ़ाइल में सामान्य फ़ोटो भी है, इसलिए यह हर जगह सही दिखती है. HDR वाले ऐप और स्क्रीन चमकीले हाइलाइट दिखाते हैं (Ultra HDR, ISO 21496-1).
export-hdr-avif-hint = फ़ाइल में केवल चमकीली फ़ोटो है (HDR10). बिना HDR वाले ऐप इसे बहुत गहरा या बहुत चमकीला दिखा सकते हैं. JPEG फ़ाइलें हर जगह सही दिखती हैं.
export-hdr = HDR: सफ़ेद से अधिक चमकीले हाइलाइट
export-hdr-disabled-hint = पहले अपने प्रोफ़ाइल के बजाय रंग स्थान चुनें
export-color-space = रंग स्थान
export-profile = प्रोफ़ाइल…
export-profile-hint = RGB या CMYK के लिए ICC फ़ाइल उपयोग करें, उदाहरण के लिए आपकी प्रिंट लैब की.
export-intent = इंटेंट
export-intent-hint = उन रंगों का क्या होता है जिन्हें प्रिंट नहीं किया जा सकता. परसेप्चुअल उनके लिए जगह बनाने के लिए सभी रंगों को दबाता है, और रिलेटिव कलरिमेट्रिक केवल उन्हें काटता है. टेबल के बिना प्रोफ़ाइल हमेशा बाद वाला करते हैं.
export-status-cmyk-profile = यह प्रोफ़ाइल CMYK के लिए है. यह JPEG और TIFF फ़ाइलों के साथ काम करता है
error-export-profile = प्रोफ़ाइल उपयोग नहीं हो सकता: { $technical-details }
export-size = आकार
export-resize = आकार बदलें
export-enlarge-hint = चुने आकार से छोटी फ़ोटो को इस कंप्यूटर पर नेटवर्क से नए विवरण मिलते हैं, चौड़ाई का चार गुना तक. ग्राफ़िक्स कार्ड के साथ हर फ़ोटो के लिए सेकंड लगते हैं, और बिना इसके मिनट
export-enlarge-no-size = फ़ोटो बड़ी करने के लिए आकार चुनें
export-sharpen-for = इसके लिए शार्प करें
export-sharpen-preset = { $preset ->
    [off] बंद
    [screen] स्क्रीन
    [print-glossy] प्रिंट ग्लॉसी
   *[print-matte] प्रिंट मैट
}
export-amount = मात्रा
export-metadata = मेटाडेटा
export-metadata-copy-hint = मूल की कॉपी अपना सारा मेटाडेटा रखती है, कस्टम फ़ील्ड और स्थान सहित. निर्यात मेटाडेटा पसंद लागू नहीं होतीं.
error-export-metadata-fields = कस्टम मेटाडेटा फ़ील्ड सूचीबद्ध करने में विफल: { $technical-details }
export-metadata-include = शामिल करें
export-metadata-choice = { $choice ->
   *[all] सभी
    [none] कोई नहीं
    [custom] कस्टम
}
export-metadata-camera = कैमरा, एक्सपोज़र और दिनांक
export-metadata-location = स्थान (GPS)
export-metadata-description = शीर्षक और कैप्शन
export-metadata-comments = टिप्पणियां
export-metadata-copyright = कॉपीराइट और निर्माता
export-metadata-keywords = कीवर्ड
export-metadata-rating = रेटिंग और रंग लेबल
export-metadata-edits = Lumenark के संपादन
export-metadata-edits-hint = दूसरे देख सकते हैं कि आपने फ़ोटो कैसे संपादित की
export-metadata-custom-fields = कस्टम मेटाडेटा फ़ील्ड
export-metadata-no-custom-fields = अभी तक कोई कस्टम फ़ील्ड नहीं. आप उन्हें सेटिंग में, मेटाडेटा पेज पर जोड़ सकते हैं.
export-metadata-select-all = सभी चुनें
export-metadata-select-none = कुछ न चुनें
export-watermark-copy-hint = मूल की कॉपी में वॉटरमार्क नहीं होता.
export-watermark-project-hint = इन फ़ोटो के प्रोजेक्ट का अपना वॉटरमार्क है, जो इसके बजाय उपयोग होता है.
export-save-to = यहां सहेजें
export-destination = { $destination ->
    [folder] एक फ़ोल्डर
    [library-folders] लाइब्रेरी जैसे फ़ोल्डर
   *[originals] मूल के बगल में
}
export-destination-library-folders-hint = हर फ़ोटो चुने फ़ोल्डर के अंदर, अपने वर्चुअल जैसे फ़ोल्डर में जाती है. कई वर्चुअल फ़ोल्डर में फ़ोटो एक बार निर्यात होती है.
export-destination-originals-hint = हर फ़ोटो अपने मूल के फ़ोल्डर में जाती है. वहां फ़ाइलें कभी नहीं बदली जातीं.
export-if-file-exists = अगर फ़ाइल मौजूद है
export-folder = फ़ोल्डर
export-choose-folder = चुनें…
export-no-folder-chosen = कोई फ़ोल्डर नहीं चुना
export-only-for-project = केवल इन फ़ोटो के लिए, क्योंकि उनके प्रोजेक्ट का डिस्क पर अपना फ़ोल्डर है.
# { $kind } is full, long-edge, width, height, or percent. { $pixels } and
# { $percent } are raw numbers; the unused one is 0.
export-resize-label = { $kind ->
    [full] पूरा रिज़ॉल्यूशन
    [long-edge] लंबी भुजा { $pixels } px
    [width] चौड़ाई { $pixels } px
    [height] ऊंचाई { $pixels } px
   *[percent] आकार का { $percent }%
}
export-own-size-long-edge = लंबी भुजा…
export-own-size-width = चौड़ाई…
export-own-size-height = ऊंचाई…
export-own-size-percent = प्रतिशत…
export-resize-drag-hint-enlarged = संख्या दर्ज करने के लिए क्लिक करें, या खींचें. छोटी फ़ोटो AI से बड़ी की जाती हैं
export-resize-drag-hint-not-enlarged = संख्या दर्ज करने के लिए क्लिक करें, या खींचें. छोटी फ़ोटो बड़ी नहीं की जातीं

# Export run: photo states, progress, summaries, and errors. Paths and stored
# failure reasons are raw data and are not translated.
export-state-waiting = प्रतीक्षा
export-state-not-exported = निर्यात नहीं
export-state-stopped-hint = निर्यात रुक गया था
export-state-exporting = निर्यात हो रहा है…
export-state-exported = निर्यात हुआ
export-state-skipped-hint = फ़ाइल मौजूद है: { $path }
export-state-skipped = छोड़ा गया
export-state-failed = विफल
export-status-exported-file = निर्यात किया गया: { $path }
export-status-skipped-file = निर्यात नहीं, फ़ाइल मौजूद है: { $path }
# { $start } is stopped or finished. Each *-kind is zero or nonzero and gates
# its raw count argument.
export-status-summary = { $start ->
    [stopped] निर्यात रुका
   *[finished] निर्यात समाप्त
}: { $written } निर्यात हुए{ $skipped-kind ->
    [zero] { "" }
   *[nonzero] , { $skipped } छोड़े गए
}{ $failed-kind ->
    [zero] { "" }
   *[nonzero] , { $failed } विफल
}{ $remaining-kind ->
    [zero] { "" }
   *[nonzero] , { $remaining } निर्यात नहीं हुए
}
export-progress-photos = { $total } में से { $done }
export-progress-enlarging = { $total } में से { $done }, बड़ा कर रहे हैं { $percent }%
error-export-failed = निर्यात विफल: { $technical-details }
error-export-folder-missing = निर्यात विफल: फ़ोल्डर { $path } नहीं मिला. इसकी ड्राइव कनेक्ट करें या दूसरा चुनें
export-status-exporting = { $count ->
    [one] { $count } फ़ोटो निर्यात हो रही है…
   *[other] { $count } फ़ोटो निर्यात हो रही हैं…
}
export-stopping = रुका जा रहा है…
export-stop = निर्यात रोकें
export-show = दिखाएं
export-continue = निर्यात जारी रखें
export-continue-hint = उसी सेटिंग और नाम से बाकी निर्यात करें
export-left-to-export = { $count ->
    [one] { $count } फ़ोटो निर्यात के लिए बाकी
   *[other] { $count } फ़ोटो निर्यात के लिए बाकी
}
error-export-queue-save = निर्यात कतार रखने में विफल: { $technical-details }
export-stopping-after-current = वर्तमान फ़ोटो के बाद रुक रहा है…
export-cancel-hint = वर्तमान फ़ोटो के बाद, या बड़ा करते समय रोकें. जो फ़ाइलें पहले निर्यात हो चुकीं वे रहती हैं
export-retry-failed = { $count } विफल फिर कोशिश करें
export-retry-remaining = बाकी { $count } निर्यात करें
export-retry-hint = समाप्त फ़ोटो छोड़ देता है. ऊपर की सेटिंग उपयोग करता है

# Export presets. Preset names, watermark text, and folder paths are raw data.
export-preset-summary-camera-jpeg = RAW+JPEG जोड़े का JPEG
export-preset-summary-enlarges = छोटी फ़ोटो AI से बड़ी की जाती हैं
export-preset-summary-watermark = वॉटरमार्क: { $text }
export-preset-summary-destination = { $destination ->
    [folder] यहां सहेजें: एक फ़ोल्डर
    [library-folders] यहां सहेजें: लाइब्रेरी जैसे फ़ोल्डर
   *[originals] यहां सहेजें: मूल के बगल में
}
export-preset-summary-folder = फ़ोल्डर: { $folder }
# Service-owned built-in Export presets use stable owner-side kinds. The raw
# persisted names and descriptions are not these display messages.
export-builtin-preset-name = { $preset ->
    [original] मूल
    [instagram] Instagram
    [web] Web
    [web-webp] Web (WebP)
    [print] प्रिंट
    [print-jpeg] प्रिंट (JPEG)
    [email] ईमेल
   *[dng-archive] DNG (आर्काइव)
}
export-builtin-preset-description = { $preset ->
    [original] पूरा रिज़ॉल्यूशन, न्यूनतम संपीड़न
    [instagram] 1080px JPEG, सोशल मीडिया के लिए अनुकूलित
    [web] वेब गैलरी के लिए 2048px JPEG
    [web-webp] आधुनिक ब्राउज़र के लिए 2048px WebP
    [print] Adobe RGB में पूरा-रिज़ॉल्यूशन 16-बिट TIFF
    [print-jpeg] Adobe RGB में पूरा-रिज़ॉल्यूशन JPEG q95
    [email] साझा करने के लिए 1024px JPEG
   *[dng-archive] मूल RAW फ़ाइल को DNG के रूप में कॉपी करें
}
export-presets-title = प्रीसेट
export-my-presets = मेरे प्रीसेट
export-no-presets = अभी तक कोई नहीं. दाएं ओर सेटिंग चुनें और उन्हें सहेजें.
export-save-as-preset = प्रीसेट के रूप में सहेजें…
export-save-as-preset-hint = उन्हें फिर उपयोग करने के लिए दाएं ओर सेटिंग सहेजें
status-export-preset-deleted = निर्यात प्रीसेट "{ $name }" हटाया गया
error-export-presets-save = प्रीसेट सहेजने में विफल: { $technical-details }
status-export-preset-saved = निर्यात प्रीसेट "{ $name }" सहेजा गया
export-preset-new-name = "{ $name }" का नया नाम
export-preset-name-label = प्रीसेट का नाम
export-preset-destination-hover = { $destination ->
    [folder] एक फ़ोल्डर
    [library-folders] लाइब्रेरी जैसे फ़ोल्डर
   *[originals] मूल के बगल में
}: { $folder }
export-preset-include-destination = कहां सहेजें शामिल करें
export-preset-name-taken = दूसरे प्रीसेट का यह नाम है
status-export-preset-renamed = निर्यात प्रीसेट का नाम "{ $name }" किया गया
error-export-preset-rename = प्रीसेट का नाम बदलने में विफल: { $technical-details }
export-preset-update = वर्तमान सेटिंग से अपडेट करें
export-preset-rename-menu = नाम बदलें…
export-preset-changed-label = { "* " }{ $name }
export-preset-changed-hint = तब से सेटिंग बदलीं. प्रीसेट फिर उपयोग करने के लिए क्लिक करें.

# Galleries and publishing. Gallery names, Hub addresses, links, dates, and
# watermark text are raw data and are not translated.
gallery-link-end = { $end ->
    [week] 7 दिनों में
    [month] 30 दिनों में
    [three-months] 90 दिनों में
    [year] एक साल में
   *[date] एक दिनांक पर
}
gallery-visitors-may = आगंतुक कर सकते हैं
gallery-rights = { $rights ->
   *[view] देखें
    [comment] टिप्पणी
    [comment-and-rate] टिप्पणी और रेट
}
gallery-rights-view-hint = फ़ोटो देखें. कोई उन्हें संपादित नहीं कर सकता.
gallery-rights-comment-hint = फ़ोटो देखें और टिप्पणियां लिखें. कोई उन्हें संपादित नहीं कर सकता.
gallery-rights-comment-and-rate-hint = फ़ोटो देखें, टिप्पणियां लिखें, और तारे और रंग चिह्न दें. कोई उन्हें संपादित नहीं कर सकता.
gallery-bring-back = Lumenark में वापस लाएं
gallery-bring-back-comments = टिप्पणियां
gallery-bring-back-comments-disabled = आगंतुक टिप्पणी नहीं कर सकते
gallery-bring-back-ratings = तारे और रंग
gallery-bring-back-ratings-disabled = आगंतुक रेट नहीं कर सकते
gallery-link-ends = लिंक समाप्त होता है
# The order of year, month, and day must stay.
gallery-date-hint = YYYY-MM-DD
gallery-date-invalid = भविष्य का दिन दर्ज करें, जैसे 2027-01-31
gallery-publish-heading = { $count ->
    [one] { $count } फ़ोटो प्रकाशित करें
   *[other] { $count } फ़ोटो प्रकाशित करें
}
gallery-watermark-value = “{ $text }”
gallery-watermark-none = कोई नहीं. आगंतुक बिना वॉटरमार्क के तस्वीरें डाउनलोड कर सकते हैं
gallery-publish = प्रकाशित करें
gallery-publish-disabled-hint = पहले नाम और लिंक का अंत दर्ज करें
gallery-section = गैलरी
gallery-new-gallery = नई गैलरी
gallery-name = नाम
gallery-name-hint = आगंतुक इसे देखते हैं
gallery-send-with = फ़ोटो के साथ भेजें
gallery-send-with-hint = बाकी सब इस कंप्यूटर पर रहता है. इसे बाद में बदला नहीं जा सकता.
gallery-metadata-title = शीर्षक
gallery-metadata-caption = कैप्शन
gallery-metadata-capture-time = कैप्चर समय
gallery-metadata-camera = कैमरा और एक्सपोज़र
gallery-metadata-copyright = निर्माता और कॉपीराइट
gallery-metadata-copyright-hint = तस्वीरों के अंदर. गैलरी इसे नहीं दिखाती
gallery-metadata-location = स्थान
gallery-metadata-location-hint = आगंतुक देख सकते हैं कि फ़ोटो कहां ली गईं
# { $rights } is a stable key: view, comment, or comment-and-rate. { $end } is
# the raw formatted end date.
gallery-existing-terms = आगंतुक कर सकते हैं: { $rights ->
    [view] देखें
    [comment] टिप्पणी
   *[comment-and-rate] टिप्पणी और रेट
}. लिंक { $end } को समाप्त होता है.
gallery-existing-location-shown = यह गैलरी अपनी फ़ोटो का स्थान दिखाती है.
gallery-existing-location-not-shown = यह गैलरी अपनी फ़ोटो का स्थान नहीं दिखाती.
gallery-existing-photos-hint = जो फ़ोटो पहले से इस गैलरी में हैं उन्हें अपनी नई तस्वीर मिलती है और टिप्पणियां रहती हैं. शीर्षक और अन्य मेटाडेटा जैसे प्रकाशित थे वैसे रहते हैं.
gallery-estimate-now = फ़ोटो भेजे जाते समय आप काम जारी रख सकते हैं.
gallery-estimate-minutes = { $minutes ->
    [one] अगर Hub में अनुरोधों की सामान्य सीमा है तो इसमें लगभग एक मिनट लगता है. आप काम जारी रख सकते हैं, और Lumenark बंद कर सकते हैं. यह अगली शुरुआत में जारी रहता है.
   *[other] अगर Hub में अनुरोधों की सामान्य सीमा है तो इसमें लगभग { $minutes } मिनट लगते हैं. आप काम जारी रख सकते हैं, और Lumenark बंद कर सकते हैं. यह अगली शुरुआत में जारी रहता है.
}
gallery-export-to = इसमें निर्यात करें
gallery-export-to-choice = { $choice ->
   *[files] फ़ाइलें
    [gallery] गैलरी
    [both] दोनों
}
gallery-show-galleries = गैलरी दिखाएं
gallery-pictures = गैलरी तस्वीरें
gallery-colors-hint = रंग sRGB हैं. मूल कभी गैलरी को नहीं भेजे जाते.
gallery-status-watermark-location = वॉटरमार्क दाएं ओर निर्यात मॉड्यूल में है
error-gallery-edits-save = फ़ोटो प्रकाशित नहीं हुईं, क्योंकि संपादन सहेजे नहीं जा सकते: { $technical-details }
gallery-status-connect-hub = पहले Lumenark Hub से कनेक्ट करें
error-gallery-publish = फ़ोटो प्रकाशित नहीं हुईं: { $technical-details }
status-gallery-added = गैलरी “{ $name }” में जोड़ी गईं { $count ->
    [one] { $count } फ़ोटो
   *[other] { $count } फ़ोटो
}

# Gallery window. Dates and server addresses are raw data.
gallery-state-publishing = { $count ->
    [one] प्रकाशित कर रहे हैं, { $count } फ़ोटो बाकी
   *[other] प्रकाशित कर रहे हैं, { $count } फ़ोटो बाकी
}
gallery-state-not-finished = समाप्त नहीं
gallery-state-ended = लिंक समाप्त किया गया था
gallery-state-link-ended-on = लिंक { $end } को समाप्त हुआ
gallery-state-link-works-until = लिंक { $end } तक काम करता है
# { $photos } and { $feedback } are raw counts. { $rights } is a stable key:
# view, comment, or comment-and-rate. { $feedback-kind } is zero or nonzero.
gallery-row-summary = { $photos ->
    [one] { $photos } फ़ोटो
   *[other] { $photos } फ़ोटो
} · आगंतुक कर सकते हैं: { $rights ->
    [view] देखें
    [comment] टिप्पणी
   *[comment-and-rate] टिप्पणी और रेट
}{ $feedback-kind ->
    [zero] { "" }
   *[nonzero] { " · " }{ $feedback ->
        [one] एक टिप्पणी या रेटिंग
       *[other] { $feedback } टिप्पणियां और रेटिंग
    }
}
gallery-copy-link = लिंक कॉपी करें
gallery-open = खोलें
gallery-stop-publishing = प्रकाशित करना रोकें
gallery-continue = जारी रखें
gallery-change-terms = बदलें…
gallery-change-terms-hint = आगंतुक क्या कर सकते हैं, और लिंक कब समाप्त होता है
gallery-change-terms-disabled-hint = लिंक बनने के बाद संभव
gallery-end-link = लिंक समाप्त करें…
gallery-give-up = छोड़ दें…
gallery-hide-photos = फ़ोटो छिपाएं
gallery-photos = फ़ोटो
gallery-retry-failed = { $count } विफल फिर कोशिश करें
gallery-retry-hint = वर्तमान संपादन उपयोग करता है
gallery-take-out = बाहर निकालें…
gallery-take-out-disabled-hint = पहले प्रकाशित करना रोकें
gallery-status-ended = गैलरी समाप्त की गई. आगंतुक इसे अब नहीं खोल सकते
error-gallery-store-change = गैलरी का परिवर्तन संग्रहीत करने में विफल: { $technical-details }
gallery-window-title = गैलरी
gallery-no-galleries = अभी तक कोई गैलरी नहीं.
gallery-no-galleries-hint = फ़ोटो प्रकाशित करने के लिए निर्यात मॉड्यूल में “गैलरी” चुनें.
gallery-on-server = { $server } पर
gallery-other-computers = अन्य कंप्यूटरों से
gallery-other-computers-hint = उनके नाम, लिंक और फ़ोटो केवल वहां ज्ञात हैं.
gallery-share-dates = { $created } को बनाई गई, { $ends } को समाप्त
gallery-question-end-title = “{ $name }” समाप्त करें?
gallery-question-end-body = आगंतुक गैलरी अब नहीं खोल सकते. इसे वापस नहीं लिया जा सकता, लेकिन आप नई लिंक से फ़ोटो फिर प्रकाशित कर सकते हैं.
gallery-question-end-accept = समाप्त करें
gallery-question-end-share-title = यह लिंक समाप्त करें?
gallery-question-end-share-body = आगंतुक गैलरी अब नहीं खोल सकते. इसे वापस नहीं लिया जा सकता.
gallery-question-end-share-accept = लिंक समाप्त करें
gallery-question-take-out-title = इस फ़ोटो को गैलरी से बाहर निकालें?
gallery-question-take-out-body = आगंतुक इसे अब नहीं देखते. फ़ोटो आपकी लाइब्रेरी में रहती है.
gallery-question-take-out-accept = बाहर निकालें
gallery-change-title = गैलरी बदलें

# Publishing notices, progress, and errors. Gallery names and Hub reasons are
# raw data.
publishing-notice-published = “{ $name }” प्रकाशित है
publishing-notice-not-finished = “{ $name }” समाप्त नहीं है
error-galleries-read = गैलरी पढ़ने में विफल: { $technical-details }
error-gallery-read = गैलरी पढ़ने में विफल: { $technical-details }
error-publishing-failed = प्रकाशित करना विफल: { $technical-details }
error-publishing-stop = प्रकाशित करना रोकने में विफल: { $technical-details }
error-publishing-pause-backup = बैकअप की गैलरी रोकनें में विफल: { $technical-details }
publishing-stop-hint = आप बाद में मेनू में “गैलरी” के तहत जारी रख सकते हैं
publishing-progress = { $total } में से { $done }
publishing-continues-in = { $seconds } से में जारी
publishing-publishing = प्रकाशित कर रहे हैं
publishing-hide-message = यह संदेश छिपाएं

# Shared shell controls and Settings child pages in this increment.
action-reset = रीसेट करें
action-export = निर्यात…
action-import = आयात…
# { $name } is the freshly rendered section title, not a cached fragment.
section-reset-hint = { $name } में परिवर्तन वापस लें
settings-name-label = नाम

# Appearance and theme settings. Theme names, paths, and file values are raw data.
theme-title = थीम
theme-save-as = इस रूप में सहेजें…
theme-save-as-hint = वर्तमान रूप को नाम के तहत सहेजें
# { $name } is the raw built-in or user theme name.
theme-reset-hint = “{ $name }” पर वापस जाएं
theme-update = अपडेट करें
# { $name } is the raw built-in or user theme name.
theme-update-hint = वर्तमान रूप “{ $name }” में सहेजें
theme-rename = नाम बदलें…
theme-delete-hint = वर्तमान रूप रहता है
theme-export-hint = वर्तमान रूप को दूसरे कंप्यूटर के लिए फ़ाइल के रूप में सहेजें
theme-import-hint = फ़ाइल से थीम जोड़ें, और उसका उपयोग करें
theme-name-hint = नाम
theme-save-anyway = फिर भी सहेजें
theme-name-disabled-hint = ऐसा नाम चुनें जो किसी अन्य थीम का न हो
theme-faint-warning = ⚠ कुछ पाठ आसानी से पढ़ने के लिए बहुत धुंधला है. नीचे सूची देखें.
# { $name } is the raw built-in or user theme name.
status-theme-saved = थीम “{ $name }” सहेजी गई
# { $name } is the raw new theme name.
status-theme-renamed = थीम का नाम “{ $name }” किया गया
# { $name } is the raw deleted theme name.
status-theme-deleted = थीम “{ $name }” हटाई गई
error-themes-save = थीम सहेजने में विफल: { $technical-details }
# { $path } is the raw export destination.
status-theme-exported = { $path } पर निर्यात किया गया
error-theme-export = थीम निर्यात करने में विफल: { $technical-details }
error-theme-import = थीम आयात करने में विफल: { $technical-details }
# { $name } is the raw imported theme name.
status-theme-imported = थीम “{ $name }” आयात की गई
theme-file-filter = थीम
theme-accent-color = एक्सेंट रंग
theme-choose-color-hint = कोई भी रंग चुनें
theme-other-color = अन्य
theme-around-photo = फ़ोटो के आसपास
theme-around-photo-hint = केवल ग्रे, क्योंकि टिंट आप रंग कैसे देखते हैं यह बदल देगा
theme-spacing = अंतर
# { $density } is a stable select key, not display text.
theme-density = { $density ->
    [comfortable] आरामदायक
   *[compact] कॉम्पैक्ट
}
theme-text-size = पाठ आकार
# { $size } is the raw base-10 percentage, without locale-specific grouping.
theme-text-size-value = { $size } %
# { $key } is the technical platform modifier token.
theme-text-size-shortcut = या { $key } को +, −, या 0 के साथ दबाएं
theme-legibility = पठनीयता
# { $ratio } is pre-rounded by the app to preserve the legacy display exactly.
theme-contrast-ratio = 1 में से { $ratio }
theme-contrast-good = अच्छा
theme-contrast-too-faint = ⚠ बहुत धुंधला
theme-contrast-minimum = कंट्रास्ट कम से कम 4.5 से 1 होना चाहिए.
# { $accent } is a stable service descriptor key, not display text.
theme-accent-name = { $accent ->
    [orange] नारंगी
    [yellow] पीला
    [green] हरा
    [teal] टील
    [blue] नीला
    [violet] वायलेट
   *[pink] गुलाबी
}
# { $gray } is a stable app descriptor key, not display text.
theme-gray-name = { $gray ->
    [black] काला
    [near-black] लगभग काला
    [dark-gray] गहरा ग्रे
    [middle-gray] मध्यम ग्रे
    [light-gray] हल्का ग्रे
   *[white] सफ़ेद
}
# { $contrast } is a stable service descriptor key, not display text.
theme-contrast-name = { $contrast ->
    [text-on-panels] पैनल पर पाठ
    [secondary-text-on-panels] पैनल पर द्वितीयक पाठ
    [accent-on-panels] पैनल पर एक्सेंट रंग
   *[text-on-accent] एक्सेंट रंग पर पाठ
}

# Custom metadata fields and templates. Names, namespaces, and values are raw data.
custom-fields-description = उस जानकारी के लिए फ़ील्ड जिसकी कोई अन्य जगह नहीं है, जैसे क्लाइंट या जॉब नंबर. उन्हें लाइब्रेरी में फ़ोटो के बगल में भरें. वे XMP साइडकार और सभी मेटाडेटा वाले निर्यात का भी हिस्सा हैं.
custom-fields-library-unavailable = लाइब्रेरी उपलब्ध नहीं है.
custom-field-new-name-hint = नए फ़ील्ड का नाम
custom-field-delete-hint = यह फ़ील्ड हटाएं
custom-field-delete-disabled-hint = फ़ोटो या टेम्पलेट इस फ़ील्ड का उपयोग करते हैं, या कभी किया. आप केवल इसका नाम बदल सकते हैं.
custom-field-not-used = उपयोग नहीं
# { $source } is the raw field namespace.
custom-field-not-used-from-source = उपयोग नहीं, { $source } से
# { $count } is numeric and { $source } is the raw field namespace.
custom-field-used-from-source = { $count ->
    [one] { $count } फ़ोटो
   *[other] { $count } फ़ोटो
}, { $source } से
# { $id } is the raw stable custom-field identifier in a diagnostic.
error-custom-field-not-found = कैटलॉग में कस्टम फ़ील्ड नहीं मिला: { $id }
# { $id } is the raw stable custom-field identifier in a diagnostic.
error-custom-field-in-use = कस्टम फ़ील्ड अभी भी मानों या टेम्पलेट द्वारा उपयोग होता है: { $id }
# { $id } is the raw stable custom-template identifier in a diagnostic.
error-custom-template-not-found = कैटलॉग में कस्टम मेटाडेटा टेम्पलेट नहीं मिला: { $id }
# { $name } is the raw conflicting custom-metadata name.
error-custom-metadata-name-exists = कस्टम मेटाडेटा नाम { $name } पहले से यहां उपयोग में है
# Raw inner diagnostic from the structured invalid-metadata variant.
error-custom-metadata-invalid = अमान्य कस्टम मेटाडेटा: { $technical-details }
# Compatibility for an unstructured error; the complete value is raw details.
error-custom-metadata-raw = { $technical-details }
custom-templates-description = वे पाठ जो अक्सर एक जैसे होते हैं, जैसे एक क्लाइंट के लिए. लाइब्रेरी में फ़ोटो के बगल में, या फ़ोटो आयात करते समय टेम्पलेट उपयोग करें. यह कभी मान नहीं बदलता.
custom-templates-add-field-first = पहले कस्टम फ़ील्ड जोड़ें.
custom-template-name-hint = Client X
custom-template-value-hint = भरा नहीं गया
custom-template-save = टेम्पलेट सहेजें
custom-template-save-disabled-hint = नाम, और कम से कम एक फ़ील्ड के लिए पाठ दर्ज करें
custom-template-edit = संपादित करें…
custom-template-edit-hint = यह टेम्पलेट बदलें. फ़ोटो अपने मान रखती हैं
custom-template-delete-hint = यह टेम्पलेट हटाएं. फ़ोटो अपने मान रखती हैं
custom-template-new = नया टेम्पलेट…

# Collaboration name editing. The persisted fallback attribution stays raw.
collaboration-name-description = वह प्रदर्शन नाम जिससे नई टिप्पणियां हस्ताक्षरित होती हैं. इसे बदलने से मौजूदा टिप्पणियां नहीं बदलतीं. नाम इस उपयोगकर्ता और कंप्यूटर के लिए स्थानीय है; सेटिंग प्रोफ़ाइल और निर्यात की गई प्रोफ़ाइल फ़ाइलें इसे नहीं रखतीं. अगर आप Lumenark Hub कनेक्ट करते हैं, तो दूसरे वहां यह नाम देखते हैं.
collaboration-name-title = नई टिप्पणियों के लिए नाम
collaboration-save-name = नाम सहेजें
collaboration-reset-os-name = OS नाम पर रीसेट करें
collaboration-reset-os-name-hint = इस कंप्यूटर के उपयोगकर्ता खाते का नाम फिर उपयोग करें
status-collaboration-name-os = नाम फिर OS खाते का नाम है
status-collaboration-name-saved = सहयोग नाम सहेजा गया
collaboration-name-error-empty = अमान्य टिप्पणी: टिप्पणी लेखक खाली नहीं हो सकता
# { $max } is the raw Unicode-scalar limit from the core validation rule.
collaboration-name-error-too-long = अमान्य टिप्पणी: टिप्पणी लेखक { $max } अक्षरों से अधिक नहीं हो सकता
collaboration-name-error-control = अमान्य टिप्पणी: टिप्पणी लेखक में असमर्थित नियंत्रण अक्षर है

# Shortcut settings. Action/category/context arguments are stable select keys.
# { $action } is a stable ShortcutAction key, never a translated label.
shortcut-action-name = { $action ->
    [undo] वापस लें
    [redo] फिर करें
    [copy-adjustments] समायोजन कॉपी करें
    [paste-adjustments] समायोजन पेस्ट करें
    [new-layer] नई परत
    [group-layers] परतें समूहित करें
    [ungroup-layers] परतों का समूह हटाएं
    [duplicate-layer] परत डुप्लिकेट करें
    [toggle-layer] परत दिखाएं या छिपाएं
    [brush-size-down] ब्रश आकार कम
    [brush-size-up] ब्रश आकार बढ़ाएं
    [previous-photo] पिछली फ़ोटो
    [next-photo] अगली फ़ोटो
    [show-before] पहले दिखाएं
    [toggle-compare] पहले और बाद की तुलना करें
    [toggle-filmstrip] फ़िल्मस्ट्रिप
    [toggle-mask-overlay] मास्क ओवरले
    [toggle-focus-points] फ़ोकस बिंदु
    [show-camera-jpeg] कैमरा JPEG
    [toggle-focus-mode] फ़ोकस मोड
    [toggle-second-window] दूसरी विंडो
    [tool-cursor] कर्सर टूल
    [tool-crop] क्रॉप टूल
    [tool-brush] ब्रश टूल
    [tool-dodge-burn] डोज और बर्न
    [tool-repair] मरम्मत टूल
    [tool-grey] न्यूट्रल ग्रे चुनें
    [show-grid] ग्रिड
    [show-loupe] लूप
    [compare-photos] दो फ़ोटो की तुलना करें
    [select-all] सभी फ़ोटो चुनें
    [open-photo] फ़ोटो खोलें
    [rating-0] रेटिंग: कोई तारा नहीं
    [rating-1] रेटिंग: 1 तारा
    [rating-2] रेटिंग: 2 तारे
    [rating-3] रेटिंग: 3 तारे
    [rating-4] रेटिंग: 4 तारे
    [rating-5] रेटिंग: 5 तारे
    [flag-pick] फ़्लैग: चुनें
    [flag-reject] फ़्लैग: अस्वीकृत करें
    [flag-none] फ़्लैग: कोई नहीं
    [label-red] लेबल: लाल
    [label-orange] लेबल: नारंगी
    [label-yellow] लेबल: पीला
    [label-green] लेबल: हरा
    [label-blue] लेबल: नीला
    [label-purple] लेबल: बैंगनी
    [label-magenta] लेबल: मैजेंटा
    [capture] कैमरे से फ़ोटो लें
    [delete] हटाएं (परत, मरम्मत, या फ़ोटो)
    [cancel] रद्द करें या बंद करें
    [import] फ़ोटो आयात करें
    [export] फ़ोटो निर्यात करें
   *[settings] सेटिंग
}
# { $category } is a stable ShortcutCategory key, never a translated label.
shortcut-category-name = { $category ->
    [general] सामान्य
    [library] लाइब्रेरी
    [rating-flags-labels] रेटिंग, फ़्लैग और लेबल
    [edit] संपादित करें
    [tools] टूल
    [layers] परतें
   *[view] देखें
}
# { $context } is a stable shortcut-context key.
shortcut-context = { $context ->
    [library] लाइब्रेरी में
    [develop] डेवलप में
   *[everywhere] { "" }
}
shortcut-search = खोजें
shortcut-reset-all = सभी रीसेट करें
shortcut-export-hint = शॉर्टकट को दूसरे कंप्यूटर के लिए फ़ाइल के रूप में सहेजें
shortcut-same-key-hint = एक ही कुंजी लाइब्रेरी और डेवलप में अलग काम कर सकती है.
shortcut-nothing-found = कुछ नहीं मिला
shortcut-press-key = कुंजी दबाएं…
shortcut-no-key = कोई कुंजी नहीं
shortcut-no-binding = कोई नहीं
shortcut-choose-key-hint = दूसरी कुंजी चुनने के लिए क्लिक करें
# { $names } is rendered on demand from neutral actions by complete list messages.
shortcut-conflict-also-used = { $names } के लिए भी उपयोग होता है
# { $binding } is a technical key token; { $names } is a freshly rendered list.
shortcut-conflict-description = { $binding } पहले से { $names } के लिए उपयोग होता है.
# { $names } is rendered on demand from neutral actions by complete list messages.
shortcut-conflict-take-hint = फिर { $names } के लिए कोई कुंजी नहीं है
# { $action } is the freshly rendered action label.
shortcut-conflict-take = इसे “{ $action }” के लिए उपयोग करें
shortcut-choose-another-key = दूसरी कुंजी चुनें
# One quoted action name; { $name } is freshly rendered, not cached.
shortcut-list-one = “{ $name }”
# Two quoted action names; both values are freshly rendered, not cached.
shortcut-list-two = “{ $first }” और “{ $second }”
# A complete recursive list message; { $rest } is rendered on demand, not cached.
shortcut-list-many = “{ $first }” और { $rest }
shortcut-file-filter = कीबोर्ड शॉर्टकट
# { $path } is the raw export destination.
status-shortcuts-exported = { $path } पर निर्यात किया गया
error-shortcuts-export = शॉर्टकट निर्यात करने में विफल: { $technical-details }
status-shortcuts-imported = शॉर्टकट आयात किए गए
error-shortcuts-import = शॉर्टकट आयात करने में विफल: { $technical-details }

# Screen colors on the Settings Color page. Color-space names (sRGB, Display
# P3, Adobe RGB), ICC file names, physical screen names, and screen IDs are
# raw technical values and never translated. { $kind } is a stable app-side key.
settings-screen-colors-automatic = स्वचालित
settings-screen-colors-hint = आपकी स्क्रीन जो रंग दिखा सकती है
settings-screen-colors-profile-button = प्रोफ़ाइल…
settings-screen-colors-profile-hint = कैलिब्रेटेड स्क्रीन का प्रोफ़ाइल उपयोग करें (ICC फ़ाइल)
settings-screen-colors-each-screen = हर स्क्रीन की अपनी पसंद है. दूसरी के लिए, पहले Lumenark की विंडो वहां ले जाएं.
settings-screen-colors-note = { $kind ->
    [from-display-p3] macOS आपकी हर स्क्रीन के लिए रंग परिवर्तित करता है, इसलिए चुनने के लिए कुछ नहीं है. यह उन्हें Display P3 में पाता है, जिसमें sRGB से अधिक रंग हैं.
    [from-srgb-macos] macOS आपकी हर स्क्रीन के लिए रंग परिवर्तित करता है, इसलिए चुनने के लिए कुछ नहीं है.
    [from-srgb] इस स्क्रीन के लिए HDR या स्वचालित रंग प्रबंधन चालू है, इसलिए Windows रंग परिवर्तित करता है. दोनों बंद होने पर आपकी अपनी पसंद फिर उपयोग होती है.
    [own-choice] यह आपकी अपनी पसंद है, चाहे सिस्टम में कुछ भी सेट हो.
    [probably-from-srgb] आपका डेस्कटॉप स्क्रीन के लिए रंग परिवर्तित करता है और sRGB की अपेक्षा करता है. केवल कुछ और चुनें अगर आप जानते हैं कि आपका ऐसा नहीं करता.
    [no-profile] सिस्टम में इस स्क्रीन के लिए कोई रंग प्रोफ़ाइल सेट नहीं है, इसलिए sRGB उपयोग होता है.
    [unusable] सिस्टम में सेट रंग प्रोफ़ाइल उपयोग नहीं हो सकता, इसलिए sRGB उपयोग होता है.
   *[system-profile] सिस्टम में इस स्क्रीन के लिए सेट रंग प्रोफ़ाइल उपयोग होता है.
}

# High dynamic range of a window. "HDR", "nits", "DisplayHDR 600", and version
# numbers are technical tokens. { $kind } is a stable app-side key; { $peak }
# is the raw base-10 brightness in nits; { $headroom } is pre-rounded by the
# app to preserve the legacy display exactly.
screens-hdr-button-name = HDR
screens-hdr-show-highlights = सफ़ेद से अधिक चमकीले हाइलाइट दिखाएं
screens-hdr-problem = { $kind ->
    [no-brighter] यह स्क्रीन सफ़ेद से अधिक चमकीला कुछ नहीं दिखाती.
    [off-windows] इस स्क्रीन में HDR नहीं है, या यह Windows की सेटिंग में बंद है, System > Display के तहत.
    [needs-wayland] Linux पर इसके लिए Wayland वाला डेस्कटॉप चाहिए, उदाहरण के लिए GNOME 48 या KDE Plasma 6.3 और बाद वाले.
    [desktop-unsupported] आपका डेस्कटॉप इसका समर्थन नहीं करता. इसे GNOME 48 या KDE Plasma 6.3 और बाद वाले चाहिए.
    [driver-too-old] इस स्क्रीन के लिए HDR बंद है, या ग्राफ़िक्स कार्ड का ड्राइवर बहुत पुराना है. इसे Mesa 25.1 और बाद वाले, या NVIDIA का हालिया चाहिए.
   *[off-system] HDR सिस्टम की सेटिंग में बंद है, Displays के तहत, या स्क्रीन में नहीं है.
}
screens-hdr-peak-label = स्क्रीन के सबसे चमकीले हाइलाइट
screens-hdr-peak-unknown = अज्ञात
screens-hdr-peak-nits = { $peak } निट्स
screens-hdr-peak-hint = आपका डेस्कटॉप यह नहीं बताता. यह स्क्रीन के तकनीकी डेटा में है, उदाहरण के लिए DisplayHDR 600 के लिए 600.
screens-hdr-headroom-note = हाइलाइट सफ़ेद से { $headroom } गुना तक चमकीले हैं. सॉफ्ट प्रूफ़, थंबनेल और सामान्य स्क्रीन के लिए फ़ाइलों में अधिक चमकीले हाइलाइट नहीं होते.

# The color profile of a screen. { $technical-details } is the raw, untranslated
# diagnostic of the image or operating-system library.
error-screen-color-profile = स्क्रीन का रंग प्रोफ़ाइल उपयोग नहीं हो सकता: { $technical-details }

# The screen of the second window. Screen names, connectors, and pixel sizes
# are raw values; the app owns only their presentation. { $screen } is the raw
# label of a screen, { $name } and { $connector } its raw name and connector,
# and { $width }/{ $height } raw pixel counts without locale grouping.
screens-second-screen-desktop = जहां डेस्कटॉप इसे रखता है
screens-second-screen-missing = { $screen }, कनेक्टेड नहीं
screens-second-screen-label = { $name } ({ $connector })
screens-second-screen-size = { $screen }, { $width } × { $height }
screens-second-screen-hint = खुलने पर विंडो यह स्क्रीन भरती है
status-second-screen-disconnected = दूसरी विंडो की स्क्रीन डिस्कनेक्ट हो गई

# The second window. The button label reuses library-second-window and the
# empty canvas reuses develop-no-photo-open. The product name in the titles is
# not translated; { $filename } is the raw file name of the open photo, and
# { $technical-details } a raw, untranslated diagnostic. The dash in the titles
# is an en dash with a space on each side, as before.
screens-second-window-button-hint = दूसरी स्क्रीन के लिए विंडो में फ़ोटो दिखाएं
screens-second-window-title-photo = { $filename } – Lumenark
screens-second-window-title-no-photo = दूसरी विंडो – Lumenark
error-second-window-update = दूसरी विंडो अपडेट करने में विफल: { $technical-details }
screens-second-window-full-screen-hint = फ़्रेम के बिना
screens-second-window-full-screen = पूरी स्क्रीन
screens-second-window-leave-full-screen = पूरी स्क्रीन छोड़ें

# Pen pressure and the Settings Pen page. { $use } is a stable PressureUse
# key; the services crate keeps only its neutral English name, and the app
# maps the key to this message at its boundary. Device and tablet names stay
# raw.
pen-pressure-use = { $use ->
    [nothing] कुछ नहीं
    [size] आकार
    [strength] ताकत
   *[both] आकार और ताकत
}
pen-pressure-use-hint = पेन को ज़ोर से दबाने से क्या बदलता है. तैयार स्ट्रोक जैसे हैं वैसे रहते हैं.
pen-settings-brush-title = ब्रश
pen-settings-pressure-changes = दबाव बदलता है
pen-settings-feel = अनुभव
pen-settings-feel-soft = नरम
pen-settings-feel-firm = दृढ़
pen-settings-feel-hint = आपको कितना ज़ोर से दबाना है. बीच के लिए डबल-क्लिक करें.
pen-settings-smallest-size = सबसे छोटा आकार
pen-settings-smallest-size-hint = बहुत हल्के दबाव वाले ब्रश का आकार
pen-settings-smallest-size-disabled = दबाव आकार नहीं बदलता
pen-settings-smallest-strength = सबसे कम ताकत
pen-settings-smallest-strength-hint = बहुत हल्के दबाव वाले ब्रश की ताकत
pen-settings-smallest-strength-disabled = दबाव ताकत नहीं बदलता
pen-settings-smooth-strokes = चिकने स्ट्रोक
pen-settings-smooth-strokes-hint = हिलते हाथ को संतुलित करता है. रेखा बाद में पेन का अनुसरण करती है.
pen-settings-try-title = पेन आज़माएं
pen-settings-second-window-title = दूसरी विंडो
pen-settings-touch-title = स्पर्श
pen-settings-fingers-move = उंगलियां फ़ोटो ले जाती हैं और ज़ूम करती हैं
pen-settings-fingers-move-hint = अन्यथा, वे पेंट करती हैं. पेन उपयोग होने पर हथेली अनदेखा की जाती है.
pen-settings-found-tablets-title = मिले टैबलेट
pen-settings-tablet-keys-title = टैबलेट की कुंजियां और डायल

# The tablets and the current pen state. { $platform } is a stable key:
# windows, macos, or other. Device names are raw. { $capabilities } is a
# stable key of the reported capability set, in the fixed order pressure,
# tilt, eraser. { $button } is a stable PenButton key. The held-button
# messages are complete, so Rust never joins translated fragments; there are
# at most three buttons.
pen-no-tablets-help = { $platform ->
    [windows] कोई टैबलेट नहीं मिला. Windows पर पेन माउस जैसे काम करते हैं; दबाव के लिए टैबलेट ड्राइवर में "Windows Ink" चाहिए.
    [macos] कोई टैबलेट नहीं मिला. macOS पर, Lumenark अभी पेन नहीं पढ़ सकता; वे माउस जैसे काम करते हैं.
   *[other] कोई टैबलेट नहीं मिला. Wayland पर, डेस्कटॉप को टैबलेट प्रोटोकॉल समर्थित करना होगा. X11 पर, पेन माउस जैसे काम करते हैं. अगर डेस्कटॉप अपनी सेटिंग में कोई टैबलेट नहीं दिखाता, तो ड्राइवर पेन को माउस के रूप में प्रस्तुत कर सकता है.
}
pen-device-capabilities = { $capabilities ->
    [none] कोई क्षमता रिपोर्ट नहीं
    [pressure] दबाव
    [tilt] झुकाव
    [eraser] इरेज़र
    [pressure-tilt] दबाव, झुकाव
    [pressure-eraser] दबाव, इरेज़र
    [tilt-eraser] झुकाव, इरेज़र
   *[pressure-tilt-eraser] दबाव, झुकाव, इरेज़र
}
pen-now-label = अभी पेन:
pen-now-away = दूर
pen-now-tip = टिप
pen-now-eraser = इरेज़र
pen-button-name = { $button ->
    [tip] टिप
    [lower] निचला बटन
   *[upper] ऊपरी बटन
}
pen-now-buttons-one = ({ $first })
pen-now-buttons-two = ({ $first }, { $second })
pen-now-buttons-three = ({ $first }, { $second }, { $third })

# The field to try the pen. { $percent } is pre-formatted in Rust to preserve
# the legacy display exactly, without locale grouping. { $platform } is a
# stable key: windows, macos, or other.
pen-trial-draw-here = यहां बनाएं. कोई फ़ोटो नहीं बदलती.
pen-trial-clear = साफ़ करें
pen-trial-pressure = दबाव { $percent } %
pen-trial-no-pressure = कोई दबाव नहीं मिला
pen-no-pressure-help = { $platform ->
    [windows] यह माउस था, या बिना दबाव वाला पेन. पेन के लिए, टैबलेट ड्राइवर की सेटिंग में "Windows Ink" चालू करें.
    [macos] macOS पर, Lumenark अभी पेन का दबाव नहीं पढ़ सकता.
   *[other] यह माउस था, या बिना दबाव वाला पेन. Lumenark Wayland पर दबाव पढ़ता है, X11 पर अभी नहीं. अगर डेस्कटॉप अपनी सेटिंग में कोई टैबलेट नहीं दिखाता, तो ड्राइवर पेन को माउस के रूप में प्रस्तुत कर सकता है.
}

# The tablet toolbar of the second window. { $tools } is a stable TabletTools
# key. The repair, undo, redo, and full-screen hints reuse
# develop-tool-repair-help, library-undo, library-redo, and
# screens-second-window-full-screen (same concept and exact English).
pen-tablet-tools = { $tools ->
    [with-pen] वहां जब पेन उपयोग हो
    [always] हमेशा
   *[never] कभी नहीं
}
pen-tablet-move-photo-hint = फ़ोटो ले जाएं
pen-tablet-brush-hint = परत का मास्क पेंट करें
pen-tablet-erase-hint = मास्क से मिटाएं
pen-tablet-slider-size = आकार
pen-tablet-slider-strength = ताकत
pen-tablet-mask-hint = चयनित परत के मास्क को लाल रंगें

# The second-window settings on the Pen page. Screen names stay raw.
pen-second-window-description = वही फ़ोटो दिखाता है, स्क्रीन वाले टैबलेट या किसी अन्य के लिए. डेस्कटॉप को मुख्य स्क्रीन विस्तारित करनी होगी, मिरर नहीं.
pen-second-window-screen = स्क्रीन
pen-second-window-tools = टूल
pen-second-window-tools-hint = दूसरी विंडो में ब्रश, इरेज़र और मरम्मत
pen-second-window-side-label = टूल की तरफ
pen-second-window-side-left = बाएं
pen-second-window-side-right = दाएं
pen-second-window-open-with-app = स्क्रीन कनेक्टेड होने पर इसे ऐप से खोलें
pen-second-window-open-with-app-disabled = पहले स्क्रीन चुनें
pen-second-window-show-pen = मुख्य विंडो में भी पेन दिखाएं
pen-second-window-main-follows = मुख्य विंडो फ़ोटो का वही हिस्सा दिखाती है
pen-second-window-main-follows-hint = दूसरी विंडो में ज़ूम और ले जाना मुख्य में भी वही करता है
pen-second-window-close = दूसरी विंडो बंद करें
pen-second-window-open = दूसरी विंडो खोलें

# The keys and dials of a tablet. Tablet names are raw and stay the
# serialization keys; only their display labels are app-owned. { $use } is a
# stable DialUse key. { $platform } is a stable key: linux or other. { $kind }
# is a stable DialKind key: dial, ring, or strip. { $number } is pre-formatted
# in Rust to preserve the legacy display exactly.
pen-dial-use = { $use ->
    [nothing] कुछ नहीं
    [brush-size] ब्रश आकार
    [brush-strength] ब्रश ताकत
    [zoom] ज़ूम
    [photos] अगली और पिछली फ़ोटो
   *[history] फिर करें और वापस लें
}
pen-no-keys-help = { $platform ->
    [linux] डेस्कटॉप कोई कुंजी या डायल रिपोर्ट नहीं करता. यह Wayland पर उन टैबलेट के लिए ऐसा करता है जिन्हें वह जानता है, जब तक उनकी सेटिंग में कोई अन्य उपयोग न हो. अगर ड्राइवर उनके लिए कीबोर्ड शॉर्टकट भेजता है, तो ड्राइवर में ये चुनें, और यहां उन्हें देखें या बदलें:
   *[other] इस सिस्टम पर, टैबलेट का ड्राइवर अपनी कुंजियों और डायल के लिए कीबोर्ड शॉर्टकट भेजता है. ड्राइवर में ये चुनें, और यहां उन्हें देखें या बदलें:
}
pen-tablet-keys-shortcuts-button = शॉर्टकट…
pen-tablet-keys-hint = यहां खोजने के लिए कुंजी दबाएं या डायल घुमाएं. इस बीच, वे कुछ और नहीं करते.
pen-tablet-fallback-name = टैबलेट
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
pen-key-name = कुंजी { $number }
pen-key-action-nothing = कुछ नहीं

# AI capabilities and provider settings. Display keys are stable app-side
# values and are deliberately different from routing/serde keys. Product names,
# endpoints, model names, and provider origins remain raw values.
ai-capability-name = { $capability ->
    [denoise] डेनोइज़
    [sharpen] शार्पन
    [super-resolution] सुपर रिज़ॉल्यूशन
    [subject-masking] विषय मास्किंग
    [sky-masking] आकाश मास्किंग
    [background-masking] पृष्ठभूमि मास्किंग
    [auto-tagging] ऑटो-टैगिंग
    [culling-assist] कलिंग सहायता
    [content-aware-remove] सामग्री-जागरूक हटाना
    [natural-language-edit] प्राकृतिक भाषा संपादन
   *[other] { $capability }
}
ai-feature-suggest-keywords = कीवर्ड सुझाएं
ai-provider-choice = { $provider ->
    [ollama-local] Ollama के साथ
    [mistral-cloud] Mistral AI के साथ ☁
    [claude-cloud] Anthropic Claude के साथ ☁
    [openai-compatible] दूसरे सर्वर के साथ (OpenAI-संगत) ☁
   *[other] { $provider }
}
ai-provider-off = बंद
ai-settings-empty-hint = सुझाए गए कीवर्ड लाइब्रेरी में “कीवर्ड सुझाएं” से जोड़े जाते हैं.
ai-introduction-ollama = Ollama एक मुफ़्त ऐप है जो आपके कंप्यूटर पर AI मॉडल चलाता है. ollama.com से स्थापित करें, और फिर फ़ोटो देख सकने वाला मॉडल, जैसे llava.
ai-introduction-mistral = आपको France की कंपनी Mistral AI पर खाता, और console.mistral.ai से API कुंजी चाहिए. Mistral AI हर फ़ोटो के लिए आपसे शुल्क ले सकता है.
ai-introduction-anthropic = आपको USA की कंपनी Anthropic पर खाता, और platform.claude.com से API कुंजी चाहिए. Anthropic हर फ़ोटो के लिए आपसे शुल्क लेता है. मॉडल claude-haiku-5-5 डिफ़ॉल्ट से बहुत कम खर्चीला है.
ai-introduction-openai-compatible = OpenAI और कई अन्य प्रदाता, और LM Studio जैसे आपके अपने कंप्यूटर के प्रोग्राम भी. अधिकांश प्रदाताओं को API कुंजी चाहिए और हर फ़ोटो के लिए शुल्क लेते हैं.
ai-settings-address = पता
ai-settings-model = मॉडल
ai-settings-endpoint-hint = जैसे https://api.openai.com/v1
ai-settings-model-hint = फ़ोटो देख सकने वाला मॉडल
ai-permission-local = फ़ोटो इस कंप्यूटर पर रहती हैं.
ai-permission-remote = ☁ फ़ोटो { $server } को भेजी जाती हैं
ai-permission-explanation = केवल जब आप कीवर्ड मांगते हैं, या नीचे अनुमति दिया सहायक. वे स्थान और अन्य मेटाडेटा के बिना छोटी कॉपियां हैं. प्रदाता तय करता है कि वह उन्हें कब तक रखता है.
ai-permission-allow = वहां फ़ोटो भेजने की अनुमति दें
ai-permission-assistants = सहायक भी वहां फ़ोटो भेज सकते हैं
ai-permission-assistants-hint = उन सहायकों के लिए जिन्हें आपने सहायकों के तहत कनेक्ट किया. वे फ़ोटो चुनते हैं, और प्रदाता हर एक के लिए आपसे शुल्क ले सकता है
ai-api-key-label = API कुंजी
ai-api-key-temporary = ✔ Lumenark बंद करने तक रखी गई
ai-api-key-keychain = ✔ इस कंप्यूटर की कीचेन में
ai-api-key-remove = कुंजी हटाएं
ai-api-key-save = कुंजी सहेजें
ai-check-connection = कनेक्शन जांचें
ai-check-no-photo-hint = कोई फ़ोटो नहीं भेजता
# Complete health presentation. App-owned health prose is selected by stable
# keys; raw fallback diagnostics, model names, statuses, and installed-model
# lists remain named raw values. The healthy branch owns the check and space.
ai-check-health = { $works-kind ->
    [healthy] { "✔ " }
   *[unavailable] { "" }
}{ $health-kind ->
    [ready] मॉडल { $model } उपयोग के लिए तैयार
    [reachable-unknown] { $provider } तक पहुंचा जा सकता है, लेकिन यह नहीं बताता कि उसके पास { $model } है या नहीं
    [model-missing] { $provider } के पास मॉडल { $model } नहीं है
    [model-cannot-see] मॉडल { $model } फ़ोटो नहीं देख सकता
    [ollama-status] Ollama ने स्थिति { $status } लौटाई
    [ollama-missing] Ollama के पास मॉडल { $model } नहीं है. इसे स्थापित करें: ollama pull { $model }{"\u000A"}स्थापित मॉडल: { $installed-kind ->
        [none] कोई नहीं
       *[present] { $installed }
    }
   *[raw] { $technical-details }
}
ai-choose-provider-first = पहले सेटिंग में चुनें कि कीवर्ड कैसे सुझाएं
ai-allow-photos-first = पहले सेटिंग में प्रदाता को फ़ोटो भेजने की अनुमति दें
ai-no-catalog-open = कोई कैटलॉग खुला नहीं
# The problem is rendered from its own stable source on every rebuild.
ai-keywords-provider-error = कीवर्ड सुझाए नहीं जा सकते: { $problem-kind ->
    [none] { "" }
   *[present] { $problem }
}
ai-key-remove-failed = API कुंजी कीचेन से हटाई नहीं जा सकी: { $kind ->
    [missing] API कुंजी इस कंप्यूटर पर नहीं है. सेटिंग में इसे फिर दर्ज करें
    [locked] इस कंप्यूटर की कीचेन लॉक है या उपलब्ध नहीं
    [not-working] इस कंप्यूटर की कीचेन काम नहीं करती
   *[raw] { $technical-details }
}
# Stable app-owned configuration and keychain failures.
ai-config-enter-address = पहले पता दर्ज करें
ai-config-invalid-address = यह पता नहीं है
ai-config-invalid-endpoint = { $endpoint } पता नहीं है
ai-config-enter-model = फ़ोटो देख सकने वाले मॉडल का नाम दर्ज करें
ai-config-invalid-model = यह मॉडल का नाम नहीं है
ai-config-enter-api-key = पहले अपनी API कुंजी दर्ज करें
ai-config-insecure-api-key-address = पता https:// से शुरू होना चाहिए, क्योंकि अन्यथा दूसरे API कुंजी पढ़ सकते हैं
ai-config-invalid-api-key-characters = API कुंजी में अमान्य अक्षर हैं
ai-config-provider-not-set-up = प्रदाता { $provider } सेट अप नहीं है
ai-keychain-missing = API कुंजी इस कंप्यूटर पर नहीं है. सेटिंग में इसे फिर दर्ज करें
ai-keychain-locked = इस कंप्यूटर की कीचेन लॉक है या उपलब्ध नहीं
ai-keychain-not-working = इस कंप्यूटर की कीचेन काम नहीं करती
ai-keychain-raw = { $technical-details }
ai-error-no-photo = कोई फ़ोटो नहीं है
# Complete hosted/Ollama operation errors. App-owned wrappers are selected by
# stable operation keys. Provider/reqwest payloads stay raw technical details;
# optional-detail punctuation and all other wording belong to this message.
ai-operation-error = { $kind ->
    [timeout] { $server } ने समय पर जवाब नहीं दिया
    [unreachable] { $server } तक नहीं पहुंचा जा सकता. पता और इंटरनेट कनेक्शन जांचें
    [too-much-data] { $server } ने बहुत अधिक डेटा भेजा
    [no-usable-answer] { $provider } ने कोई उपयोगी जवाब नहीं भेजा
    [declined] { $provider } ने यह फ़ोटो अस्वीकार की
    [key-required] { $provider } को API कुंजी चाहिए. सेटिंग में दर्ज करें
    [key-rejected] { $provider } API कुंजी स्वीकार नहीं करता. सेटिंग में जांचें
    [no-credit] { $provider } पर आपके खाते में क्रेडिट नहीं है{ $detail-kind ->
        [none] { "" }
       *[present] { ": " }{ $technical-details }
    }
    [not-allowed] { $provider } आपकी API कुंजी से इसकी अनुमति नहीं देता{ $detail-kind ->
        [none] { "" }
       *[present] { ": " }{ $technical-details }
    }
    [model-or-address-wrong] { $provider } के पास मॉडल { $model } नहीं है, या पता गलत है{ $detail-kind ->
        [none] { "" }
       *[present] { ": " }{ $technical-details }
    }
    [too-many-requests] { $provider } को बहुत अधिक अनुरोध मिले, या आपका क्रेडिट समाप्त हो गया{ $detail-kind ->
        [none] { "" }
       *[present] { ": " }{ $technical-details }
    }
    [moved] { $provider } स्थानांतरित हो गया है. सेटिंग में इसका नया पता दर्ज करें
    [server-problem] { $provider } को इस समय समस्या है ({ $status }){ $detail-kind ->
        [none] { "" }
       *[present] { ": " }{ $technical-details }
    }
    [rejected-photo] { $provider } ने फ़ोटो अस्वीकार की ({ $status }){ $detail-kind ->
        [none] { "" }
       *[present] { ": " }{ $technical-details }
    }
    [ollama-health-unreachable] { $endpoint } पर Ollama तक नहीं पहुंचा जा सकता. ollama.com से स्थापित करें और इसे शुरू करें
    [ollama-health-invalid-response] Ollama से अमान्य जवाब: { $technical-details }
    [ollama-generate-unreachable] { $endpoint } पर Ollama तक पहुंचने में विफल: { $technical-details }. क्या `ollama serve` चल रहा है?
    [ollama-model-missing] Ollama त्रुटि { $status }: { $technical-details }
    [ollama-provider-status] Ollama त्रुटि { $status }: { $technical-details }
    [ollama-invalid-json] Ollama से अमान्य JSON: { $technical-details }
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
    [denoise] डेनोइज़
    [sharpen] शार्पन
    [super-resolution] सुपर रिज़ॉल्यूशन
    [subject-masking] विषय मास्किंग
    [sky-masking] आकाश मास्किंग
    [background-masking] पृष्ठभूमि मास्किंग
    [auto-tagging] ऑटो-टैगिंग
    [culling-assist] कलिंग सहायता
    [content-aware-remove] सामग्री-जागरूक हटाना
    [natural-language-edit] प्राकृतिक भाषा संपादन
   *[other] { $capability }
} समर्थित नहीं करता
ai-error-no-keywords = जवाब में कोई कीवर्ड नहीं है
ai-error-cancelled = क्रिया रद्द की गई
ai-error-no-provider = क्षमता { $capability ->
    [denoise] डेनोइज़
    [sharpen] शार्पन
    [super-resolution] सुपर रिज़ॉल्यूशन
    [subject-masking] विषय मास्किंग
    [sky-masking] आकाश मास्किंग
    [background-masking] पृष्ठभूमि मास्किंग
    [auto-tagging] ऑटो-टैगिंग
    [culling-assist] कलिंग सहायता
    [content-aware-remove] सामग्री-जागरूक हटाना
    [natural-language-edit] प्राकृतिक भाषा संपादन
   *[other] { $capability }
} के लिए कोई प्रदाता नियुक्त नहीं

# AI auto-tagging. The summary is one complete message: Rust supplies stable
# presence keys and numeric operands, never translated fragments or punctuation.
ai-keyword-wait = अन्य फ़ोटो की प्रतीक्षा करें, या कीवर्ड खोजना रोकें
ai-keyword-start = { $provider } से { $count ->
    [one] { $count } फ़ोटो
   *[other] { $count } फ़ोटो
} के लिए कीवर्ड खोज रहे हैं…
ai-tag-summary = { $tagged-kind ->
    [zero] कोई कीवर्ड नहीं जोड़े गए
   *[nonzero] { $tagged ->
        [one] { $tagged } फ़ोटो
       *[other] { $tagged } फ़ोटो
    } में कीवर्ड जोड़े गए
}{ $stopped-kind ->
    [stopped] , और सभी { $total } पूरे होने से पहले रुका
   *[running] { "" }
}{ $problem-kind ->
    [none] { "" }
   *[present] . { $failed ->
        [one] { $failed } फ़ोटो
       *[other] { $failed } फ़ोटो
    } विफल: { $problem }
}
ai-keyword-progress-hint = { $provider } से कीवर्ड खोज रहे हैं
ai-keyword-progress-count = { $total } में से { $done }
ai-keyword-cloud-provider = ☁ { $provider }
ai-keyword-cloud-hint = फ़ोटो { $server } को भेजी जाती हैं

# The assistant audit-log window. Known tool and outcome keys are app-owned;
# unknown tool names and detail payloads stay raw MCP/audit contract data.
assistant-log-window-title = सहायकों द्वारा परिवर्तन
assistant-log-description = इस लाइब्रेरी में सहायकों ने क्या किया, नवीनतम पहले. फ़ोटो के संपादन Develop में वापस लिए जा सकते हैं.
assistant-log-read-error = परिवर्तन पढ़ने में विफल: { $technical-details }
assistant-log-empty = सहायकों ने अभी तक कुछ नहीं बदला
assistant-log-only-last = केवल अंतिम { $count } दिखाई गईं.
assistant-log-title = { $tool ->
    [rating] रेटिंग
    [color-label] रंग लेबल
    [flag] फ़्लैग
    [keywords] कीवर्ड
    [new-folder] नया फ़ोल्डर
    [custom-fields] कस्टम फ़ील्ड
    [preset] प्रीसेट
    [new-layer] नई परत
    [layer] परत
    [import-started] आयात शुरू हुआ
    [import-stopped] आयात रुका
    [import-ended] आयात समाप्त हुआ
    [asked-for-keywords] कीवर्ड मांगे गए
    [ai-keywords] AI कीवर्ड
    [ai-denoise] AI शोर हटाना
    [server-settings] सर्वर की सेटिंग
   *[other] { $tool }
}
assistant-log-title-value = { $tool ->
    [rating] रेटिंग: { $value }
    [color-label] रंग लेबल: { $value }
    [flag] फ़्लैग: { $value }
    [keywords] कीवर्ड: { $value }
    [new-folder] नया फ़ोल्डर: { $value }
    [preset] प्रीसेट: { $value }
    [new-layer] नई परत: { $value }
    [layer] परत: { $value }
    [import-started] आयात शुरू हुआ: { $value }
    [import-ended] आयात समाप्त हुआ: { $value }
    [asked-for-keywords] कीवर्ड मांगे गए: { $value }
    [ai-keywords] AI कीवर्ड: { $value }
    [ai-denoise] AI शोर हटाना: { $value }
   *[other] { $tool }: { $value }
}
assistant-log-outcome = { $outcome ->
    [started] अभी समाप्त नहीं
    [partial] इसका केवल एक हिस्सा काम किया
    [error] विफल
    [rejected] अस्वीकृत, कुछ नहीं बदला
    [unknown] बाधित, कुछ बदला होगा
   *[other] { $outcome }
}
assistant-log-photos-more = { $count ->
    [one] { $count } फ़ोटो या अधिक
   *[other] { $count } फ़ोटो या अधिक
}
assistant-log-show = दिखाएं
assistant-log-show-hint = लाइब्रेरी में ये फ़ोटो चुनें
assistant-log-disabled-import = पहले आयात या तुलना समाप्त करें
assistant-log-disabled-missing = लाइब्रेरी में ये फ़ोटो अब नहीं हैं
assistant-log-no-photos = कोई फ़ोटो नहीं
assistant-log-details = { $tool}{ "\u000A" }{ $detail }

# Lumenark Hub settings, connection, setup, and recovery. Raw server addresses,
# versions, computer names, dates, codes, and unstructured diagnostics stay raw
# named values. Stable select keys are app-side values, never English text.
hub-settings-title = Lumenark Hub
hub-settings-description = एक सर्वर जो आप या आपका कोई परिचित चलाता है, गैलरी और साझा प्रोजेक्ट के लिए. Lumenark इसके बिना पूरी तरह काम करता है.
hub-settings-toggle = Lumenark Hub उपयोग करें
hub-status-waiting = Hub की प्रतीक्षा…
hub-field-server = सर्वर
hub-field-port = पोर्ट
hub-address-https-hint = Lumenark HTTPS से कनेक्ट करता है. अगर आप नहीं जानते तो पोर्ट खाली छोड़ें.
hub-button-connect = कनेक्ट करें
hub-setup-found = ✔ Hub { $version } मिला. आप इस कंप्यूटर को कैसे कनेक्ट करना चाहते हैं?
hub-setup-kind-first = Hub नया है
hub-setup-kind-add = मेरे पास दूसरा कंप्यूटर है
hub-setup-kind-join = मुझे आमंत्रित किया गया
hub-setup-kind-recover = मैंने अपने कंप्यूटर खो दिए
hub-setup-desc-first = यह Hub का पहला कंप्यूटर बनता है. आपको रिकवरी कोड मिलता है जिसे सुरक्षित जगह रखना ज़रूरी है.
hub-setup-desc-add = पहले से कनेक्टेड कंप्यूटर पर यह पेज खोलें, “कंप्यूटर जोड़ें” चुनें, और यहां कोड दर्ज करें. यह कंप्यूटर फिर आपके सभी अधिकार पाता है.
hub-setup-desc-join = किसी ने आपके प्रोजेक्ट के लिए जो कोड दिया वह दर्ज करें. कोड एक बार, और 15 मिनट तक काम करते हैं.
hub-setup-desc-recover = अपना रिकवरी कोड दर्ज करें. आपके अन्य सभी कंप्यूटर पहुंच खो देते हैं. कोड केवल एक बार काम करता है, और आपको नया मिलता है.
hub-field-recovery-code = रिकवरी कोड
hub-field-code = कोड
hub-field-computer-name = इस कंप्यूटर का नाम
hub-field-your-name = आपका नाम
hub-field-your-name-hint = दूसरे इसे देखते हैं
hub-button-set-up = Hub सेट अप करें
hub-button-connect-computer = यह कंप्यूटर कनेक्ट करें
hub-button-join-project = प्रोजेक्ट में जुड़ें
hub-button-recover = पहुंच पुनर्प्राप्त करें
hub-connected-server = सर्वर: { $server }
hub-button-change-server = बदलें…
hub-status-connected = ✔ कनेक्टेड, संस्करण { $version }
hub-guest-description = यह Hub किसी और का है. आप उनके प्रोजेक्ट में भाग ले सकते हैं, लेकिन अपने साझा नहीं कर सकते या गैलरी प्रकाशित नहीं कर सकते.
hub-computers-guest = पहुंच वाले आपके कंप्यूटर:
hub-computers-owner = पहुंच वाले कंप्यूटर:
hub-computer-since = { $date } से
hub-computer-this = यह कंप्यूटर
hub-warning-lost-code = आपके पास काम करने वाला रिकवरी कोड नहीं है, क्योंकि इसके साथ Hub का जवाब खो गया. नया बनाएं, ताकि आप अपनी पहुंच न खोएं.
hub-button-add-computer = कंप्यूटर जोड़ें
hub-button-add-computer-hint = किसी अन्य व्यक्ति के लिए, प्रोजेक्ट साझा करें और वहां उन्हें आमंत्रित करें
hub-button-new-recovery-code = नया रिकवरी कोड…
hub-button-new-recovery-code-hint = अगर आप अपना नहीं ढूंढ पाते, या किसी और ने देखा है
hub-button-disconnect = यह कंप्यूटर डिस्कनेक्ट करें
hub-button-disconnect-local = Hub को बताए बिना डिस्कनेक्ट करें
hub-button-disconnect-local-hint = इस कंप्यूटर से कुंजी हटाता है. Hub कंप्यूटर सूचीबद्ध रखता है जब तक आप इसे दूसरे पर नहीं हटाते
hub-pairing-code-label = दूसरे कंप्यूटर पर यह कोड दर्ज करें:
hub-pairing-code-expiry = यह एक बार, और { $minutes } और मिनट तक काम करता है.
hub-pairing-code-warning = केवल अपने कंप्यूटरों के लिए: जिसके पास यह कोड है उसे आपके सभी अधिकार मिलते हैं.
hub-question-remove-title = “{ $name }” हटाएं?
hub-question-remove-text = यह तुरंत Hub की पहुंच खो देता है. इसकी फ़ोटो और संपादन इस पर रहते हैं.
hub-question-disconnect-title = यह कंप्यूटर डिस्कनेक्ट करें?
# The only-kind select owns the conditional sentence and its leading space.
hub-question-disconnect-text = यह कंप्यूटर Hub की पहुंच खो देता है. आपकी फ़ोटो और संपादन यहां रहते हैं.{ $only-kind ->
    [only] { " " }यह पहुंच वाला एकमात्र कंप्यूटर है, इसलिए आप केवल रिकवरी कोड से वापस पा सकते हैं.
   *[other] { "" }
}
hub-question-change-server-title = सर्वर बदलें?
hub-question-change-server-text = दूसरे सर्वर को अपनी सेट अप चाहिए, और साझा प्रोजेक्ट सिंक करना बंद करते हैं. यह कंप्यूटर वर्तमान वाले की पहुंच रखता है. अगर आप यह नहीं चाहते, तो पहले इसे डिस्कनेक्ट करें.
hub-question-new-recovery-code-title = नया रिकवरी कोड बनाएं?
hub-question-new-recovery-code-text = जो आपके पास अभी है वह तुरंत काम करना बंद करता है. सभी कंप्यूटर अपनी पहुंच रखते हैं.
hub-button-disconnect-confirm = डिस्कनेक्ट करें
hub-button-create-confirm = बनाएं
hub-recovery-code-title = अपना रिकवरी कोड सहेजें
hub-recovery-code-description = अगर आप कभी अपने सभी कंप्यूटर खो दें, तो यह कोड आपके Hub पर वापस जाने का एकमात्र तरीका है. पहले वाले अब काम नहीं करते. यह फिर नहीं दिखाया जाता, और Lumenark इसे संग्रहीत नहीं करता.
hub-recovery-code-saved-toggle = मैंने कोड सुरक्षित जगह सहेजा
hub-button-done = हो गया
hub-status-disconnected = यह कंप्यूटर Hub से डिस्कनेक्ट है
hub-status-disconnected-removal = डिस्कनेक्ट किया गया. इस कंप्यूटर को दूसरे पर सूची से भी हटाएं
hub-status-connected-success = यह कंप्यूटर Hub से कनेक्ट है
# Problem wrappers. The inner problem is rendered fresh from its own stable
# source on every display, never cached as a prelocalized fragment.
hub-problem-uncertain-setup = { $problem }. फिर भी काम हुआ होगा, इसलिए फिर कोशिश करें
hub-problem-name-not-saved = Hub को आपका नाम नहीं मिला. इसे फिर सहेजें. { $problem }
hub-problem-key-refused-access-lost = Hub अब इस कंप्यूटर की कुंजी स्वीकार नहीं करता. इसे फिर कनेक्ट करें. आपकी फ़ोटो और संपादन अभी भी यहां हैं

# Structured HubError variants mapped at the app boundary. String payloads are
# classified by their production origin, never by matching English display
# text. Raw payloads stay technical details.
# kind is a stable AddressProblem key; server and host are raw values.
hub-error-address = { $kind ->
    [empty] सर्वर का पता दर्ज करें
    [invalid] “{ $server }” सर्वर का पता नहीं है
    [has-credentials] पते में उपयोगकर्ता नाम या पासवर्ड नहीं होना चाहिए
    [has-extra] केवल सर्वर दर्ज करें, जैसे { $host }, उसके बाद आने वाले के बिना
    [needs-https] Lumenark केवल HTTPS से कनेक्ट करता है, क्योंकि नेटवर्क में अन्य अन्यथा कुंजी पढ़ सकते हैं. Hub को प्रमाणपत्र चाहिए
    [invalid-port] पोर्ट 1 से 65535 के बीच होना चाहिए
   *[other] { $kind }
}
# kind is a stable ConnectionProblem key; server is the raw origin.
hub-error-connection = { $kind ->
    [disconnected] { $server } ने कनेक्शन समाप्त किया
    [certificate] यह कंप्यूटर { $server } के प्रमाणपत्र पर भरोसा नहीं करता. ऑपरेटिंग सिस्टम में प्रमाणपत्र स्थापित करें, या पता जांचें
    [timeout] { $server } ने समय पर जवाब नहीं दिया
    [unreachable] { $server } तक नहीं पहुंचा जा सकता. पता और कनेक्शन जांचें
   *[raw] { $technical-details }
}
hub-error-not-a-hub = { $server } पर कोई Lumenark Hub नहीं है. पता और पोर्ट जांचें
hub-error-hub-is-newer = यह Hub Lumenark के इस संस्करण के लिए बहुत नया है. Lumenark अपडेट करें (Hub { $version })
hub-error-hub-is-older = यह Hub Lumenark के इस संस्करण के लिए बहुत पुराना है. Hub अपडेट करें (Hub { $version })
hub-error-key-refused = Hub अब इस कंप्यूटर की कुंजी स्वीकार नहीं करता. इसे फिर कनेक्ट करें
hub-error-already-set-up = यह Hub पहले से सेट अप है. कनेक्टेड वाले से कोड के साथ यह कंप्यूटर जोड़ें
hub-error-invalid-code = कोड गलत है, उपयोग हुआ था, या समाप्त हो गया. नया मांगें
hub-error-not-allowed = आपके पास इसकी अनुमति नहीं है. Hub के मालिक से पूछें
hub-error-needs-https = Hub HTTPS के बिना कनेक्शन स्वीकार नहीं करता
hub-error-busy = Hub को बहुत अधिक अनुरोध मिले. { $seconds } सेकंड में फिर कोशिश करें
hub-error-not-found = Hub के पास अब यह नहीं है
hub-error-access-ended = आपके पास अब इस प्रोजेक्ट की पहुंच नहीं है
hub-error-not-ready = फ़ाइल अभी Hub में नहीं है
hub-error-too-large = Hub इस आकार की फ़ाइलें स्वीकार नहीं करता
hub-error-refused = Hub यह नहीं कर सका: { $technical-details }
hub-error-hub = Hub को समस्या है: { $technical-details }
hub-error-local = { $technical-details }

# App-owned Plugin window and effect chrome. Plugin manifest and parameter
# values are raw named arguments, never text for the catalog to translate.
plugin-settings-hint = प्लगइन प्रभाव जोड़ते हैं, जिन्हें आप परत के रूप में उपयोग करते हैं. वे आपकी फ़ाइलें नहीं पढ़ सकते या नेटवर्क उपयोग नहीं कर सकते.
plugin-install = स्थापित करें…
plugin-install-hint = .wasm फ़ाइल चुनें
plugin-none-installed = कोई प्लगइन स्थापित नहीं है.
# name is the raw file name; technical-details is the raw file diagnostic.
plugin-file-problem = { $name }: { $technical-details }
# name is the raw manifest name supplied by the plugin.
plugin-status-installed = प्लगइन “{ $name }” स्थापित किया गया
plugin-status-updated = प्लगइन “{ $name }” अपडेट किया गया
plugin-effect-menu = प्रभाव
plugin-effect-menu-empty = प्रभाव प्लगइन से आते हैं
# technical-details is the raw effect diagnostic, not a translated fragment.
plugin-effect-warning = यह प्रभाव काम नहीं करता: { $technical-details }. फ़ोटो इसके बिना दिखाई जाती है. फ़ोटो निर्यात करने के लिए, यह परत छिपाएं.
# name and id are the raw saved effect name and plugin ID.
plugin-effect-missing = { $name } ({ $id })
plugin-error-change-effect = प्रभाव बदलने में विफल: { $technical-details }
plugin-enabled-hint = प्लगइन उपयोग हो सकता है या नहीं
plugin-remove-confirmation = इस प्रभाव वाली फ़ोटो फिर इसके बिना दिखाई जाती हैं. वे केवल तभी निर्यात हो सकती हैं जब परत छिपी हो.
plugin-remove-confirm = प्लगइन हटाएं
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
plugin-error-not-a-plugin = प्लगइन उपयोग नहीं हो सकता: यह Lumenark का प्लगइन नहीं है
plugin-error-manifest = प्लगइन उपयोग नहीं हो सकता: प्लगइन का विवरण गलत है: { $technical-details }
plugin-error-too-new = प्लगइन उपयोग नहीं हो सकता: प्लगइन को Lumenark का नया संस्करण चाहिए
plugin-error-access = प्लगइन उपयोग नहीं हो सकता: प्लगइन किसी ऐसी चीज़ की पहुंच चाहता है जिसे Lumenark अनुमति नहीं देता: { $technical-details }
plugin-error-incomplete = प्लगइन उपयोग नहीं हो सकता: प्लगइन अधूरा है: { $technical-details }
plugin-error-damaged = प्लगइन उपयोग नहीं हो सकता: प्लगइन क्षतिग्रस्त है: { $technical-details }
plugin-error-too-slow = प्लगइन उपयोग नहीं हो सकता: प्लगइन ने बहुत समय लिया
plugin-error-stopped = प्लगइन उपयोग नहीं हो सकता: प्लगइन त्रुटि के साथ रुका: { $technical-details }
