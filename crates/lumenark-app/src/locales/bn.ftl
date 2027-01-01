# lumenark: tag = bn
# lumenark: autonym = বাংলা
# lumenark: script = Beng
# lumenark: direction = ltr
# lumenark: origin = ai-assisted
# lumenark: review = unreviewed
# lumenark: technical = validated

# The main window title. The product name is not translated.
main-window-title = Lumenark

# The main window title of a development build, which uses its own catalog and
# settings. The suffix tells development builds apart.
main-window-title-development = Lumenark (উন্নয়ন)

# The title of the app-owned startup error dialog. Native buttons and window
# chrome follow the operating system, not this catalog.
startup-error-title = Lumenark

# The message wrapper of the app-owned startup error dialog.
# { $technical-details } is the raw, untranslated diagnostic of the operating
# system or a library. It is identified as technical details and is never
# claimed as translated.
startup-error-description = Lumenark বন্ধ করতে হয়েছে: { $technical-details }

# Application shell and status foundation. Product names, credit names,
# license identifiers, URLs, paths, and raw diagnostics are not translated.
status-ready = প্রস্তুত
# { $technical-details } is why the graphics card cannot be used.
status-uses-cpu = ধীর CPU রেন্ডারার ব্যবহার করা হচ্ছে ({ $technical-details })
status-without-effect = “{ $name }” এফেক্ট ব্যবহার করা যাচ্ছে না: { $technical-details }
error-folder-open = ফোল্ডার খুলতে ব্যর্থ: { $technical-details }
status-with-technical-details = { $status } — { $technical-details }
app-version = সংস্করণ { $version }
settings-label = সেটিংস
shortcut-hint = { $action } ({ $shortcut })
menu-settings = সেটিংস…
menu-plugins = প্লাগইন…
menu-galleries = গ্যালারি…
menu-shared-projects = শেয়ার করা প্রোজেক্ট…
menu-import-history = ইম্পোর্টের ইতিহাস…
menu-assistant-changes = অ্যাসিস্ট্যান্টের পরিবর্তন…
menu-catalog-backup = ক্যাটালগ ব্যাকআপ…
menu-about = সম্পর্কে…
menu-exit = প্রস্থান
menu-tooltip = মেনু
module-library = লাইব্রেরি
module-develop = ডেভেলপ
module-export = এক্সপোর্ট
module-print = প্রিন্ট
module-export-hint-library = আগে এক্সপোর্ট করার জন্য ছবি নির্বাচন করুন
module-export-hint-photo = আগে একটি ছবি খুলুন
about-title = Lumenark সম্পর্কে
about-credits = ক্রেডিট
about-license = লাইসেন্স:
about-home-page = হোম পেজ
device-lost-saved = গ্রাফিক্স কার্ড সাড়া দেওয়া বন্ধ করেছে, এবং Lumenark বন্ধ করতে হবে। আপনার সম্পাদনা সংরক্ষিত আছে। অনুগ্রহ করে Lumenark আবার চালু করুন।
device-lost-unsaved = গ্রাফিক্স কার্ড সাড়া দেওয়া বন্ধ করেছে, এবং Lumenark বন্ধ করতে হবে। আপনার সর্বশেষ সম্পাদনা সংরক্ষণ করা যায়নি। অনুগ্রহ করে Lumenark আবার চালু করুন।
exit-save-error = আপনার সর্বশেষ সম্পাদনা সংরক্ষণ করা যায়নি: { $technical-details }
status-photo-count = { $count ->
    [one] { $count }টি ছবি
   *[other] { $count }টি ছবি
}
status-video-opened = ভিডিওটি ডিফল্ট প্লেয়ারে খোলা হয়েছে
error-video-play = ভিডিও চালাতে ব্যর্থ: { $technical-details }
error-thumbnail-create = থাম্বনেইল তৈরি করতে ব্যর্থ: { $technical-details }
error-catalog-read = ক্যাটালগ পড়তে ব্যর্থ: { $technical-details }
status-other-edits = { $author } এই ছবিটিও সম্পাদনা করেছেন। সেই সম্পাদনাগুলো ইতিহাসে আছে
status-other-edits-assistant = একজন অ্যাসিস্ট্যান্ট এই ছবিটিও সম্পাদনা করেছেন। সেই সম্পাদনাগুলো ইতিহাসে আছে
status-edits-saved-again = সম্পাদনা আবার সংরক্ষিত হয়েছে
error-edits-save-retry = সম্পাদনা সংরক্ষণ করতে ব্যর্থ, আবার চেষ্টা করা হচ্ছে: { $technical-details }
status-shared-photo-read-only = আপনি এই শেয়ার করা প্রোজেক্টের ছবি সম্পাদনা করতে পারবেন না। সম্পাদনা করতে একটি ভার্চুয়াল কপি তৈরি করুন
error-edits-read = সম্পাদনা পড়তে ব্যর্থ: { $technical-details }
error-soft-proof = সফট প্রুফ বন্ধ: { $technical-details }

# A damaged library. Paths and raw diagnostics are values.
recovery-checking = লাইব্রেরি পরীক্ষা করা হচ্ছে…
recovery-repairing = লাইব্রেরি মেরামত করা হচ্ছে। এতে কয়েক মিনিট লাগতে পারে…
recovery-replacing = লাইব্রেরি খোলা হচ্ছে…
# { $kind } is a stable structured-kind key from BackupErrorInfo. The raw
# branch is an unstructured diagnostic and remains verbatim technical details.
# Every branch keeps the legacy "Details: " wrapper byte-identical.
recovery-reason = { $kind ->
    [restore-from-itself] Details: এই ফাইলটিই ক্যাটালগ। একটি ব্যাকআপ বেছে নিন
    [backup-missing] Details: ব্যাকআপটি হারিয়ে গেছে: { $path }
    [damaged-copy] Details: কপিটি মূল ফাইলের থেকে আলাদা
    [catalog-unsupported-version] Details: ক্যাটালগ স্কিমা সংস্করণ { $found } সমর্থিত সংস্করণ { $supported }-এর চেয়ে নতুন
    [catalog-not-found] Details: ক্যাটালগ এই পথে পাওয়া যায়নি: { $path }
    [catalog-in-use] Details: ক্যাটালগটি ব্যবহৃত হচ্ছে
    [catalog-damaged] Details: ক্যাটালগটি ক্ষতিগ্রস্ত: { $technical-details }
   *[raw] Details: { $technical-details }
}
recovery-damaged-title = আপনার লাইব্রেরি ক্ষতিগ্রস্ত
recovery-damaged-text = আপনার লাইব্রেরি ও সম্পাদনা সহ ফাইলের একটি অংশ পড়া যাচ্ছে না। আপনার ছবিগুলো প্রভাবিত হয়নি। Lumenark এটি মেরামত করার চেষ্টা করতে পারে, এবং ক্ষতিগ্রস্ত ফাইলটি রাখে।
recovery-damaged-open = আপনি মেরামত না করেই চালিয়ে যেতে পারেন, কিন্তু ছবি হারিয়ে যেতে পারে, ক্ষতি আরও বাড়তে পারে, এবং এখন আপনি যা পরিবর্তন করবেন তা হারিয়ে যেতে পারে।
recovery-wait = মেরামত করতে, ইম্পোর্ট, এক্সপোর্ট এবং অন্যান্য কাজ শেষ হওয়া পর্যন্ত অপেক্ষা করুন।
recovery-repair = মেরামতের চেষ্টা করুন
recovery-show-backups = ব্যাকআপ দেখান…
recovery-not-now = এখন না
recovery-close = Lumenark বন্ধ করুন
recovery-try-again = আবার চেষ্টা করুন
recovery-incomplete-title = লাইব্রেরি শুধু আংশিকভাবে মেরামত করা যাবে
recovery-saved-photos = { $count ->
    [one] { $count }টি ছবি উদ্ধার করা যাবে।
   *[other] { $count }টি ছবি উদ্ধার করা যাবে।
}
recovery-lost-photos = { $count ->
    [one] লাইব্রেরি থেকে কমপক্ষে { $count }টি ছবি হারিয়ে গেছে। ফাইলটি প্রভাবিত হয়নি, এবং আপনি এটি আবার ইম্পোর্ট করতে পারেন।
   *[other] লাইব্রেরি থেকে কমপক্ষে { $count }টি ছবি হারিয়ে গেছে। ফাইলগুলো প্রভাবিত হয়নি, এবং আপনি সেগুলো আবার ইম্পোর্ট করতে পারেন।
}
recovery-lost-edits = { $count ->
    [one] { $count }টি ছবি আগের সম্পাদনায় ফিরে গেছে, অথবা কোনো সম্পাদনা নেই।
   *[other] { $count }টি ছবি আগের সম্পাদনায় ফিরে গেছে, অথবা কোনো সম্পাদনা নেই।
}
recovery-lost-others = { $count ->
    [one] কমপক্ষে { $count }টি অন্যান্য এন্ট্রি হারিয়ে গেছে, যেমন ইতিহাসের একটি ধাপ, একটি ফোল্ডার, বা একটি কীওয়ার্ড।
   *[other] কমপক্ষে { $count }টি অন্যান্য এন্ট্রি হারিয়ে গেছে, যেমন ইতিহাসের ধাপ, ফোল্ডার, বা কীওয়ার্ড।
}
recovery-left-projects = শেয়ার করা প্রোজেক্টগুলো বিচ্ছিন্ন করা হয়েছে, যাতে অন্যদের জন্য কিছু মুছে না যায়। আপনি আবার যোগ দিতে পারেন।
recovery-lost-files = হারিয়ে যাওয়া ছবির ফাইল
recovery-copy-files = তালিকা কপি করুন
recovery-backup = সর্বশেষ ভালো ব্যাকআপটি { $time }-এর, যাতে { $count ->
    [one] { $count }টি ছবি আছে।
   *[other] { $count }টি ছবি আছে।
}
recovery-no-backup = ব্যাকআপ ফোল্ডারে কোনো ভালো ব্যাকআপ নেই।
recovery-kept = আপনি যা-ই বেছে নিন, ক্ষতিগ্রস্ত ফাইলটি রাখা হবে।
recovery-use-repaired = মেরামত করা লাইব্রেরি ব্যবহার করুন
recovery-restore = এই ব্যাকআপ পুনরুদ্ধার করুন
recovery-failed-title = লাইব্রেরি মেরামত করা যাচ্ছে না
recovery-empty = খালি লাইব্রেরি দিয়ে শুরু করুন…
recovery-empty-title = খালি লাইব্রেরি দিয়ে শুরু করবেন?
recovery-empty-text = ছবিগুলো যেখানে আছে সেখানেই থাকবে, এবং আপনি সেগুলো আবার ইম্পোর্ট করতে পারবেন। নতুন লাইব্রেরিতে আপনার সম্পাদনা, রেটিং, ফোল্ডার এবং কীওয়ার্ড থাকবে না। ক্ষতিগ্রস্ত ফাইলটি রাখা হবে।
recovery-empty-accept = খালি দিয়ে শুরু করুন
recovery-status-repaired = লাইব্রেরি মেরামত হয়েছে, এবং কোনো ক্ষতি পাওয়া যায়নি। এতে { $count ->
    [one] { $count }টি ছবি আছে।
   *[other] { $count }টি ছবি আছে।
} ক্ষতিগ্রস্ত ফাইলটি { $path } হিসেবে রাখা হয়েছে
recovery-status-replaced = লাইব্রেরি প্রস্তুত। ক্ষতিগ্রস্ত ফাইলটি { $path } হিসেবে রাখা হয়েছে

# Settings window, language selector, and literals owned by settings/window.rs.
# Text inside child settings pages is migrated with those pages.
settings-window-title = সেটিংস
settings-page-general = সাধারণ
settings-page-appearance = চেহারা
settings-page-import = ইম্পোর্ট
settings-page-metadata = মেটাডেটা
settings-page-collaboration = সহযোগিতা
settings-page-color = স্ক্রিন ও প্রিন্ট
settings-page-pen = পেন ও ট্যাবলেট
settings-page-export = এক্সপোর্ট
settings-page-codecs = কোডেক

# Codec settings. Provider/library names and versions stay raw at call sites.
# Availability and operation use stable domain keys.
codec-availability = { $status ->
    [built-in] অন্তর্নির্মিত
    [installed] ইনস্টল করা
    [fallback] সামঞ্জস্য ফলব্যাক
    [not-offered] অফার করা হয় না
   *[missing] অনুপস্থিত
}
codec-operation = { $operation ->
    [opening] খোলা হচ্ছে
   *[exporting] এক্সপোর্ট করা হচ্ছে
}
codec-provider-built-in = অন্তর্নির্মিত
codec-provider-original-file-copy = মূল ফাইলের কপি
# { $provider } is a raw technical library name, never translated.
codec-provider-bundled = সঙ্গে দেওয়া { $provider }
# This registry hint was historically the same bytes on every OS. Do not
# substitute the Library's intentionally OS-specific HEIC guidance.
codec-missing-heic-registry = HEIC ছবির জন্য HEVC-এর ডিকোডার সহ libheif প্রয়োজন। Fedora-তে RPM Fusion থেকে libheif-freeworld ইনস্টল করুন; Ubuntu এবং Debian-এ libheif1 এবং libheif-plugin-libde265। তারপর অ্যাপটি রিস্টার্ট করুন
# Known non-missing capability details. Missing guidance reuses the shared
# LibraryMissingCodec messages and their stable MissingCodecKind mapping.
codec-detail = { $detail ->
    [always-available] সর্বদা উপলব্ধ
    [installed] ইনস্টল করা
    [jxl-installed] ইনস্টল করা। অ্যানিমেশন, CMYK এবং স্পট রঙ সমর্থিত নয়
    [avif-installed] ইনস্টল করা। 10-বিট HDR এক্সপোর্টে বান্ডলড এনকোডার ব্যবহৃত হয়
    [avif-fallback] সামঞ্জস্য ফলব্যাক: কোনো সিস্টেম AV1 এনকোডার পাওয়া যায়নি। 10-বিট HDR এক্সপোর্টে সর্বদা বান্ডলড এনকোডার ব্যবহৃত হয়
    [dng-copy] DNG এক্সপোর্ট মূল ফাইল কপি করে
    [not-offered] এই অপারেশন অফার করা হয় না
    [jxl-export-not-offered] JPEG XL এক্সপোর্ট অফার করা হয় না
    [heic-export-not-offered] HEIC এক্সপোর্ট অফার করা হয় না
    [raw-export-not-offered] RAW এক্সপোর্ট অফার করা হয় না; JPEG, PNG, TIFF, WebP বা AVIF-এ এক্সপোর্ট করুন
    [video-opening-not-offered] ভিডিওগুলো ছবির পাশে রাখা হয়; অন্যান্য প্রোগ্রাম সেগুলো চালায়
   *[video-export-not-offered] ভিডিও এক্সপোর্ট অফার করা হয় না
}
codec-format-video = ভিডিও
# The legacy English description contains literal backslash-n sequences, not
# newline characters. The Fluent string literals preserve those exact bytes.
codec-settings-description = JPEG, PNG, TIFF এবং RAW ছবি অন্তর্নির্মিত। HEIC, AVIF, WebP এবং JPEG XL এই কম্পিউটারে ইনস্টল করা কোডেক লাইব্রেরি ব্যবহার করে, তাই কী খুলবে তা নির্ভর করে কী ইনস্টল করা আছে তার উপর। Apple ProRAW-এর নিজস্ব JPEG XL ডিকোডার Lumenark-এর ভিতরে আছে এবং libjxl প্রয়োজন হয় না। একটি কোডেক ইনস্টল করার পর Rescan চাপুন।
codec-settings-rescan = আবার স্ক্যান করুন
codec-settings-rescan-hint = কোডেক লাইব্রেরি আবার লোড করুন, যেমন একটি ইনস্টল করার পর
codec-settings-rescan-status = কোডেক লাইব্রেরি আবার স্ক্যান করা হয়েছে
codec-settings-format-header = ফরম্যাট
codec-settings-operation-header = অপারেশন
codec-settings-status-header = অবস্থা
codec-settings-provider-header = প্রোভাইডার ও নির্দেশনা
settings-page-backup = ব্যাকআপ
settings-page-ai = AI
settings-page-plugins = প্লাগইন
settings-page-shortcuts = শর্টকাট
settings-metadata-creator = নির্মাতা ও কপিরাইট
settings-metadata-custom-fields = কাস্টম ফিল্ড
settings-metadata-custom-templates = কাস্টম ফিল্ডের টেমপ্লেট
settings-metadata-sidecars = XMP সাইডকার
settings-color-screen = স্ক্রিনের রঙ
settings-color-hdr = উচ্চ ডায়নামিক রেঞ্জ
settings-color-soft-proof = সফট প্রুফ
settings-export-defaults-hint = এগুলো Export-এর একই পছন্দ। প্রিসেট ছাড়া এক্সপোর্ট করা প্রতিটি ছবির জন্য এগুলো ব্যবহৃত হয়।
language-title = ভাষা
language-system-default = সিস্টেম ডিফল্ট
catalog-label-source = { $autonym } · উৎস
catalog-label-ai-draft = { $autonym } · AI ড্রাফট
catalog-label-ai-assisted-reviewed = { $autonym } · AI-সহায়িত · পর্যালোচিত
catalog-label-unreviewed = { $autonym } · অপর্যালোচিত
catalog-label-reviewed = { $autonym } · পর্যালোচিত
language-catalog-not-loaded = “{ $requested }” ক্যাটালগটি লোড করা যায়নি।
language-explicit-fallback = “{ $requested }” উপলভ্য নয়; { $active-name } ({ $active-tag }) ব্যবহার করা হচ্ছে।
language-explicit-matched = “{ $requested }” { $active-name } ({ $active-tag }) দ্বারা মিলে গেছে।
language-system-fallback = কোনো সিস্টেম ভাষা ইনস্টল করা ক্যাটালগের সাথে মেলে না; { $active-name } ({ $active-tag }) ব্যবহার করা হচ্ছে।
# The button opens the folder where users put language files.
language-open-folder = ভাষার ফোল্ডার খুলুন
language-open-folder-hint = একটি ভাষা যোগ করতে বা সংশোধন করতে এই ফোল্ডারে ভাষার ফাইল (.ftl) রাখুন, তারপর ভাষাটি আবার বেছে নিন
language-progress = { $total }টির মধ্যে { $translated }টি টেক্সট অনূদিত। বাকিগুলোর জন্য ইংরেজি ব্যবহৃত হয়।
# { $file } is the name of a language file, and { $technical-details } the untranslated reason.
language-file-broken = “{ $file }” ব্যবহার করা যাচ্ছে না: { $technical-details }
language-file-says-english = “{ $file }”-এ এখনও লেখা আছে যে এটি ইংরেজি। উপরের “# lumenark:” দিয়ে শুরু হওয়া লাইনগুলো পরিবর্তন করুন
language-file-right-to-left = “{ $file }” ব্যবহার করা যাচ্ছে না: Lumenark এখনও ডান থেকে বামে টেক্সট দেখাতে পারে না
language-file-outdated = { $count ->
    [one] “{ $file }”-এ { $count }টি টেক্সট আছে যা Lumenark-এর এই সংস্করণের সাথে মেলে না। এর জন্য ইংরেজি ব্যবহৃত হয়।
   *[other] “{ $file }”-এ { $count }টি টেক্সট আছে যা Lumenark-এর এই সংস্করণের সাথে মেলে না। সেগুলোর জন্য ইংরেজি ব্যবহৃত হয়।
}
language-system-effective = কার্যকর ভাষা: { $active-name } ({ $active-tag })।
settings-profiles-title = সেটিংস প্রোফাইল
settings-profiles-description = সেটিংসের বিভিন্ন সেট, যেমন বাড়ি এবং স্টুডিওর জন্য।
settings-start-with = শুরু করুন
settings-show-filmstrip = ছবির নিচে ফিল্মস্ট্রিপ দেখান
settings-read-ahead = পরবর্তী ও পূর্ববর্তী ছবি আগে থেকে পড়ুন
settings-read-ahead-hint = এগুলো দ্রুত খোলে, কিন্তু 1 GB পর্যন্ত মেমরি প্রয়োজন
settings-histogram = হিস্টোগ্রাম
histogram-brightness = আলো
settings-show-photo-map = অবস্থান সহ ছবির জন্য একটি মানচিত্র দেখান
settings-map-privacy = মানচিত্রটি OpenStreetMap থেকে আসে, যা দেখতে পারে আপনি কোন এলাকা দেখছেন। মানচিত্র ছাড়া, Lumenark এটির সাথে যোগাযোগ করে না, এবং তবুও স্থানাঙ্ক ও স্থান দেখায়।
settings-restore-panel-layout = প্যানেল লেআউট পুনরুদ্ধার করুন
settings-restore-panel-layout-hint = ছবির পাশের প্যানেলগুলো প্রথম যেখানে ছিল সেখানে ফিরিয়ে আনুন
status-panels-restored = প্যানেলগুলো তাদের প্রথম জায়গায় ফিরে এসেছে
settings-interface-title = ইন্টারফেস
settings-reset-interface = ইন্টারফেস রিসেট করুন…
settings-reset-interface-hint = Lumenark প্রথমবার চালু করার সময় যেমন ছিল সেখানে ফিরে যান
settings-reset-confirmation = এটি থিম, টেক্সটের আকার, প্যানেল ও তাদের আকার, ফিল্মস্ট্রিপ, হিস্টোগ্রাম, থাম্বনেইলের আকার, Lumenark কী দিয়ে শুরু হয়, এবং ভাষাকে সিস্টেম ডিফল্টে রিসেট করে। থিমের যে পরিবর্তন আপনি সংরক্ষণ করেননি তা হারিয়ে যাবে।
settings-reset-preserved = ছবি, সম্পাদনা, সংরক্ষিত থিম, সেটিংস প্রোফাইল, শর্টকাট এবং অন্যান্য সকল সেটিংস থাকে।
settings-reset-confirm = রিসেট
dialog-cancel = বাতিল
status-interface-reset = ইন্টারফেসটি প্রথম যেমন ছিল তেমন দেখাচ্ছে
settings-import-description = আপনি যখন ছবি ইম্পোর্ট করেন তখন কী প্রস্তাবিত হয়। আপনি প্রতি বার এটি পরিবর্তন করতে পারেন।
settings-import-photos = ছবি ইম্পোর্ট করুন
settings-new-raw = নতুন RAW ছবি
settings-sharpen-new-raw = শার্পেনিং ও নয়েজ রিডাকশন দিয়ে শুরু করুন
settings-sharpen-new-raw-hint = ক্যামেরাগুলো তাদের JPEG ছবির জন্য একই কাজ করে। নয়েজ রিডাকশন ISO মানের উপর নির্ভর করে। লাইব্রেরিতে ইতিমধ্যে থাকা ছবিগুলো পরিবর্তন হয় না।
settings-correct-lens-new-raw = সংশোধিত লেন্স দিয়ে শুরু করুন
settings-correct-lens-new-raw-hint = লেন্স ডাটাবেস, অথবা ক্যামেরা ছবিতে যা সংরক্ষণ করেছে তা ব্যবহার করে। লাইব্রেরিতে ইতিমধ্যে থাকা ছবিগুলো পরিবর্তন হয় না।
settings-watched-folder = নজরে রাখা ফোল্ডার
settings-files = ফাইল
settings-tethered-sessions = টেথার্ড সেশন

# Settings profiles. Profile names, setting names, paths, and missing-item
# diagnostics are values, not translated fragments.
profile-save-as-menu = প্রোফাইল হিসেবে সংরক্ষণ করুন…
profile-none = কিছুই না
profile-selected-changed = { $name } (পরিবর্তিত)
profile-no-profiles = এখনও কোনো প্রোফাইল নেই
profile-save-as = এভাবে সংরক্ষণ করুন…
profile-save-as-hint = সকল সেটিংস এবং প্যানেলের লেআউট একটি নামে সংরক্ষণ করুন
profile-import = ইম্পোর্ট…
profile-import-hint = একটি ফাইল থেকে প্রোফাইল যোগ করুন, এবং এটি ব্যবহার করুন
profile-undo-switch = সুইচ পূর্বাবস্থায় ফিরুন
profile-undo-switch-hint = আগের সেটিংগুলো ফিরিয়ে আনুন
profile-always-start = সর্বদা এই প্রোফাইল দিয়ে শুরু করুন
profile-always-start-hint = সেটিংসের পরিবর্তন তখনই রাখা হবে যদি আপনি প্রোফাইল আপডেট করেন
profile-name-hint = নাম
profile-rename = নাম পরিবর্তন
profile-rename-menu = নাম পরিবর্তন…
profile-replace = প্রতিস্থাপন
profile-save = সংরক্ষণ
status-profile-previous-restored = আগের সেটিংগুলো ফিরে এসেছে
status-profile-renamed = প্রোফাইলের নাম “{ $name }” রাখা হয়েছে
status-profile-deleted = “{ $name }” প্রোফাইলটি মুছে ফেলা হয়েছে
status-profile-start-with = Lumenark “{ $name }” প্রোফাইল দিয়ে শুরু হয়
status-profile-start-last = Lumenark শেষ সেটিংস দিয়ে শুরু হয়
error-profile-use = প্রোফাইল ব্যবহার করতে ব্যর্থ: { $technical-details }
profile-rejected-settings = Lumenark-এর এই সংস্করণ ব্যবহার করতে পারে না: { $names }
error-profile-save = প্রোফাইল সংরক্ষণ করতে ব্যর্থ: { $technical-details }
status-profile-applied = “{ $name }”-এর সেটিংস ব্যবহৃত হচ্ছে
status-profile-saved = “{ $name }” প্রোফাইলটি সংরক্ষিত হয়েছে
error-profiles-save = প্রোফাইলগুলো সংরক্ষণ করতে ব্যর্থ: { $technical-details }
status-profile-exported = { $path }-এ এক্সপোর্ট করা হয়েছে
error-profile-export = প্রোফাইল এক্সপোর্ট করতে ব্যর্থ: { $technical-details }
error-profile-import = প্রোফাইল ইম্পোর্ট করতে ব্যর্থ: { $technical-details }
status-profile-imported = “{ $name }” প্রোফাইলটি ইম্পোর্ট করা হয়েছে
profile-import-missing-header = এই কম্পিউটারে নেই, তাই আপনার নিজস্ব সেটিং থাকে:
# Settings-profile import missing-path problems. { $kind } is the stable
# MissingPathKind key selecting the branch; { $path } is the raw user path,
# never translated. Each branch renders "{label}: { $path }" byte-identical
# to the previous services Display format.
profile-import-missing-path = { $kind ->
    [screen-profile] স্ক্রিনের রঙের প্রোফাইল: { $path }
    [soft-proof-profile] সফট প্রুফিংয়ের প্রোফাইল: { $path }
    [export-color-profile] এক্সপোর্টের জন্য রঙের প্রোফাইল: { $path }
    [export-folder] এক্সপোর্টের ফোল্ডার: { $path }
    [import-folder] ইম্পোর্টের ফোল্ডার: { $path }
    [watched-folder] নজরে রাখা ফোল্ডার: { $path }
    [watched-destination] নজরে রাখা ফোল্ডারের ছবির ফোল্ডার: { $path }
    [tether-folder] টেথারিংয়ের ফোল্ডার: { $path }
   *[profile-import-missing-path-raw] { $path }
}
profile-update = আপডেট
profile-update-hint = “{ $name }”-এ বর্তমান সেটিংস সংরক্ষণ করুন
profile-update-disabled-hint = সেটিংস প্রোফাইলের মতোই আছে
profile-more = আরও
profile-export-menu = এক্সপোর্ট…
profile-export-hint = অন্য কম্পিউটারের জন্য একটি ফাইল হিসেবে সংরক্ষণ করুন। এতে আপনার নির্মাতা ও কপিরাইট টেক্সট, এবং ফোল্ডারের নাম আছে, কিন্তু ব্যাকআপের সেটিংস নেই
profile-delete = মুছুন
profile-delete-hint = বর্তমান সেটিংস যেমন আছে তেমনই থাকে
profile-file-filter = সেটিংস প্রোফাইল

# Common black-point, soft-proof, and watermark controls. ICC/RGB/CMYK and
# "version 4" are technical tokens. Enum keys are stable app-side values.
settings-black-point-compensation = ব্ল্যাক পয়েন্ট কমপেনসেশন
settings-black-point-compensation-hint = ছায়াগুলোকে একটু হালকা করে, কারণ কোনো প্রিন্ট স্ক্রিনের মতো গাঢ় হয় না। এটি ছাড়া, খুব গাঢ় ছায়ার বিবরণ হারিয়ে যায়। নতুন প্রোফাইলের (সংস্করণ 4) পারসেপচুয়াল টেবিল সর্বদা এটি করে।
settings-soft-proof-enabled = ছবিটি প্রিন্ট করলে যেমন দেখাবে তেমন দেখান
settings-soft-proof-no-profile = প্রোফাইল: কোনো প্রোফাইল নেই
settings-soft-proof-profile = প্রোফাইল: { $file-name }
settings-soft-proof-profile-hint = প্রিন্টার ও কাগজের ICC প্রোফাইল, RGB বা CMYK-এর জন্য
file-filter-color-profiles = রঙের প্রোফাইল
settings-soft-proof-intent = ইন্টেন্ট
rendering-intent = { $intent ->
   *[perceptual] পারসেপচুয়াল
    [relative-colorimetric] রিলেটিভ কালারিমেট্রিক
}
settings-gamut-warning = গ্যামাট সতর্কতা
settings-gamut-warning-hint = প্রিন্টার যে রঙগুলো পুনরুৎপাদন করতে পারে না সেগুলো হাইলাইট করুন।
settings-watermark-enabled = এক্সপোর্টে ওয়াটারমার্ক
settings-watermark-enabled-hint = প্রতিটি এক্সপোর্টে প্রয়োগ করা হয়। একটি প্রোজেক্ট ওয়াটারমার্ক এটিকে অগ্রাহ্য করে।
settings-watermark-text = টেক্সট
settings-watermark-position = অবস্থান
settings-watermark-size = আকার
settings-watermark-size-value = প্রস্থের { $scale }
settings-watermark-opacity = অস্বচ্ছতা
settings-watermark-color = রঙ
watermark-position = { $position ->
   *[top-center] উপরে মাঝখানে
    [top-left] উপরে বামে
    [top-right] উপরে ডানে
    [center-left] মাঝখানে বামে
    [center] মাঝখানে
    [center-right] মাঝখানে ডানে
    [bottom-left] নিচে বামে
    [bottom-center] নিচে মাঝখানে
    [bottom-right] নিচে ডানে
}
watermark-color = { $color ->
   *[white] সাদা
    [black] কালো
}

# Assistant and before/after compare feedback. Zero uses a separate complete
# message because English plural rules have no numeric zero category.
status-assistant-changed-library = একজন অ্যাসিস্ট্যান্ট লাইব্রেরি পরিবর্তন করেছেন
status-assistant-changed = { $count ->
    [one] একজন অ্যাসিস্ট্যান্ট একটি ছবি পরিবর্তন করেছেন
   *[other] একজন অ্যাসিস্ট্যান্ট { $count }টি ছবি পরিবর্তন করেছেন
}
status-assistant-edited-photo = { $author } এই ছবি সম্পাদনা করেছেন। আপনি এটি পূর্বাবস্থায় ফিরিয়ে আনতে পারেন
status-assistant-edited-photo-default = একজন অ্যাসিস্ট্যান্ট এই ছবি সম্পাদনা করেছেন। আপনি এটি পূর্বাবস্থায় ফিরিয়ে আনতে পারেন
error-assistant-read-edits = অন্য কোথাও করা সম্পাদনা পড়তে ব্যর্থ: { $technical-details }
error-edited-elsewhere = ছবিটি একই সাথে অন্য কোথাও সম্পাদনা করা হয়েছে
settings-assistants-title = অ্যাসিস্ট্যান্ট
settings-assistants-description = MCP সহ অ্যাসিস্ট্যান্ট, যেমন Claude, ছবি ইম্পোর্ট করতে, আপনার লাইব্রেরি খুঁজতে, এবং ছবি রেট ও সম্পাদনা করতে পারে। Lumenark খোলা থাকা অবস্থাতেও এটি কাজ করে।
settings-assistants-allow-changes = পরিবর্তনের অনুমতি দিন
settings-assistants-allow-changes-hint = অ্যাসিস্ট্যান্ট কখনো ছবি মুছতে বা মূল ফাইল পরিবর্তন করতে পারে না
settings-assistants-install-instructions = এটি আপনার অ্যাসিস্ট্যান্টের MCP সেটিংসে যোগ করুন, এবং এটি আবার চালু করুন:
action-copy = কপি
status-assistant-settings-copied = আপনার অ্যাসিস্ট্যান্টের সেটিংস কপি করা হয়েছে
settings-assistants-privacy = অ্যাসিস্ট্যান্ট তারা যা দেখে তা তাদের প্রোভাইডারের কাছে পাঠাতে পারে, ছবির প্রিভিউও।
settings-assistants-show-changes-hint = এই লাইব্রেরিতে অ্যাসিস্ট্যান্ট কী করেছে
settings-assistants-show-changes = পরিবর্তন দেখান…
status-compare-on = আগে/পরে তুলনা চালু — বিভাজকটি টেনে আনুন
status-compare-off = আগে/পরে তুলনা বন্ধ

# Opening photos and reports. Paths, filenames, preset names, author/field
# names, and raw diagnostics are values. Report keys are stable app values.
file-filter-photos = ছবি
error-open-photo = ছবি খুলতে ব্যর্থ: { $technical-details }
status-opening-photo = { $path } খোলা হচ্ছে…
status-needs-original = এটি মূল ফাইল প্রয়োজন, যা অন্য কম্পিউটারে আছে এবং এখানে এখনও আসেনি
error-open-image = ছবি খুলতে ব্যর্থ: { $technical-details }
status-photo-loaded = লোড হয়েছে: { $filename } ({ $width }x{ $height })
status-photo-loaded-foreign-edits = লোড হয়েছে: { $filename } ({ $width }x{ $height })। বিদেশী সম্পাদনা পাওয়া গেছে: { $fields }। সমর্থিত গ্লোবাল ফিল্ড সামঞ্জস্যপূর্ণ হলে ইম্পোর্ট করা হয়
opening-report-title = { $report-kind ->
   *[develop] { $filename }-এর জন্য ডেভেলপ সামঞ্জস্য
    [combined] { $filename }-এর জন্য ইম্পোর্ট রিপোর্ট
    [comments] { $filename }-এর জন্য মন্তব্য ইম্পোর্ট সমস্যা
}
status-project-preset-applied = প্রোজেক্ট প্রিসেট "{ $preset-name }" প্রয়োগ করা হয়েছে
error-open-compare-photo = তুলনার ছবি খুলতে ব্যর্থ: { $technical-details }
dialog-edits-save-confirm = আপনার সর্বশেষ সম্পাদনা সংরক্ষণ করা যায়নি: { $technical-details }{ "\\\u000A\\\u000A" }চালিয়ে গিয়ে সেগুলো হারাতে চান?
error-file-missing = ফাইলটি নেই, অথবা এর ড্রাইভ সংযুক্ত নয়: { $path }
error-photo-missing = ছবিটি নেই, অথবা এর ড্রাইভ সংযুক্ত নয়
error-file-changed = ইম্পোর্টের পর অন্য একটি প্রোগ্রাম ফাইলটি পরিবর্তন করেছে: { $path }
error-project-folder-not-found = প্রোজেক্ট “{ $project }”-এর ডিস্কের ফোল্ডার পাওয়া যায়নি: { $path }। এর ড্রাইভ সংযুক্ত করুন, অথবা প্রোজেক্ট সেটিংসে অন্য ফোল্ডার বেছে নিন
error-image-not-in-catalog = ছবিটি ক্যাটালগে নেই: { $image }

# Structured service errors: file operations, backup, destination, camera, and
# import/job state. Paths, camera names, and version numbers are values.
error-backup-missing = ব্যাকআপটি হারিয়ে গেছে: { $path }
error-restore-from-itself = এই ফাইলটিই ক্যাটালগ। একটি ব্যাকআপ বেছে নিন
error-damaged-copy = কপিটি মূল ফাইলের থেকে আলাদা
error-would-overwrite-original = মূল ছবি ওভাররাইট করতে অস্বীকার করা হচ্ছে: { $path }
error-destination-exists = গন্তব্য ফাইল ইতিমধ্যে আছে: { $path }
error-destination-required = ক্যামেরা বা মেমরি কার্ডের ছবিগুলো একটি ফোল্ডারে কপি করতে হবে
error-folder-missing = এই ফোল্ডারটি নেই: { $path }
error-source-missing = উৎস ফোল্ডারটি নেই, অথবা এর ড্রাইভ সংযুক্ত নয়: { $path }
error-destination-missing = গন্তব্য ফোল্ডারটি নেই, অথবা এর ড্রাইভ সংযুক্ত নয়: { $path }
error-copy-changed = লাইব্রেরিতে এই ছবিটি আছে, কিন্তু এর ফাইলটি নেই বা পরিবর্তন করা হয়েছে: { $path }
error-camera-locked = ক্যামেরা কোনো ছবি দেখাচ্ছে না। এটি আনলক করুন, এবং চাইলে ফাইলে অ্যাক্সেসের অনুমতি দিন
error-camera-in-use = অন্য একটি প্রোগ্রাম ক্যামেরা ব্যবহার করছে। এর ছবি দেখায় এমন প্রোগ্রাম বন্ধ করুন, তারপর আবার সংযুক্ত করুন
error-camera-not-allowed = সিস্টেম ক্যামেরায় অ্যাক্সেসের অনুমতি দেয় না
error-camera-disconnected = ক্যামেরার সংযোগ হারিয়ে গেছে
error-camera-missing = এই ক্যামেরাটি সংযুক্ত নয়: { $camera }। এটি সংযুক্ত করুন এবং চালু করুন, তারপর চালিয়ে যান
error-photo-not-on-camera = ছবিটি আর ক্যামেরায় নেই
error-job-missing = এই ইম্পোর্টটি আর নেই
error-job-running = এই ইম্পোর্টটি ইতিমধ্যে চলছে
error-job-not-startable = এই ইম্পোর্টটি সম্পন্ন হয়েছে
error-job-version = এই ইম্পোর্টটি অ্যাপের অন্য সংস্করণ দ্বারা সংরক্ষিত হয়েছে (ফরম্যাট { $version })

# Remaining structured service errors. Paths, preset/camera names, and
# pre-formatted numbers are values. { $technical-details } is the raw,
# untranslated diagnostic payload of a mixed variant; it is identified as
# technical details and is never claimed as translated.
error-still-shared = প্রোজেক্টটি এখনও শেয়ার করা আছে
error-no-camera-jpeg = এই ছবির ক্যামেরার কোনো JPEG নেই
error-destination-on-camera = গন্তব্য ফোল্ডারটি একটি ক্যামেরা বা মেমরি কার্ডে
error-camera-not-watchable = শুধু ফোল্ডার নজরে রাখা যায়, ক্যামেরা নয়
error-relative-destination = গন্তব্য ফোল্ডারের একটি সম্পূর্ণ পথ প্রয়োজন
error-nested-rule = একটি স্মার্ট ফোল্ডার অন্য স্মার্ট ফোল্ডারের উপর ভিত্তি করে হতে পারে না
error-no-repair-source = ছবির অন্য কোনো অংশ যথেষ্ট বড় নেই। ছোট আকার ব্যবহার করুন
error-repair-not-found = মেরামতটি আর নেই
error-unknown-denoise-network = এই ছবির নয়েজ অ্যাপের নতুন সংস্করণ দিয়ে সরানো হয়েছে
error-cancelled = বাতিল করা হয়েছে
error-no-subject = সেখানে কোনো বিষয় স্পষ্ট নয়। বক্সটি এর চারপাশে কাছাকাছি আঁকুন, অথবা ব্রাশ ব্যবহার করুন
error-no-people = এটি ছবিতে পাওয়া যায়নি। মানুষ যথেষ্ট বড় এবং দৃশ্যমান হতে হবে
error-no-faces = ছবিতে কোনো মুখ পাওয়া যায়নি। সেগুলো যথেষ্ট বড় এবং দৃশ্যমান হতে হবে
error-no-sky = এই ছবিতে কোনো আকাশ পাওয়া যায়নি। এর পরিবর্তে ব্রাশ বা গ্রেডিয়েন্ট ব্যবহার করুন
error-lens-profile-library-full = লেন্স প্রোফাইল লাইব্রেরি তার ফাইল বা ডিকোড করা আকারের সীমায় পৌঁছেছে
error-no-lines = যথেষ্ট স্পষ্ট রেখা নেই। দেয়াল বা প্রান্ত বরাবর কিছু আঁকুন
error-nothing-to-group = গ্রুপ করার মতো কোনো লেয়ার নেই
error-reimport-changed = রি-ইম্পোর্ট প্রিভিউর পর সাইডকার বা ক্যাটালগের অবস্থা পরিবর্তন হয়েছে: { $path }। আবার প্রিভিউ করুন
error-file-of-other-photo = এই ফাইলটি লাইব্রেরির অন্য একটি ছবির: { $path }
error-different-file = এটি একই ছবি নয়, কারণ এর বিষয়বস্তু আলাদা: { $path }
error-different-kind = একটি RAW ফাইল এবং অন্য ফরম্যাট একে অপরকে প্রতিস্থাপন করতে পারে না: { $path }
error-preset-missing = ডেভেলপ প্রিসেট "{ $preset }" আর নেই
error-camera-ambiguous = এই মডেলের কয়েকটি ক্যামেরা সংযুক্ত আছে: { $camera }। শুধু সঠিকটি সংযুক্ত করুন
error-not-a-brush = মাস্ক কম্পোনেন্ট { $index } একটি ব্রাশ নয়
error-mask-index-out-of-bounds = মাস্ক কম্পোনেন্ট ইনডেক্স { $index } সীমার বাইরে
error-layer-not-found = লেয়ার পাওয়া যায়নি: { $layer }
error-not-a-group = লেয়ার { $layer } একটি গ্রুপ নয়
error-merged-not-added = মার্জ করা ছবিটি সংরক্ষিত হয়েছে, কিন্তু লাইব্রেরিতে যোগ করা যায়নি: { $technical-details } ({ $path })
error-camera-reported = ক্যামেরা একটি ত্রুটি রিপোর্ট করেছে: { $technical-details }
error-job-store = ইম্পোর্টের অগ্রগতি সংরক্ষণ করা যায়নি: { $technical-details }
error-job-damaged = এই ইম্পোর্টের ফাইলটি ক্ষতিগ্রস্ত: { $technical-details }
error-network = AI নেটওয়ার্ক ব্যর্থ হয়েছে: { $technical-details }
# Layer-template file problems. problem-kind selects the branch; problem-index,
# problem-name-debug (Rust {:?} format), problem-version, problem-expected,
# mask-kind, mask-width, and mask-height are raw payloads; technical-details is
# the raw wrapped diagnostic. The wrapper prefix "The template file cannot be
# used: " matches the previous ServiceError Display. The problem() prefix
# "template {index} {name:?}: " is baked into each applicable branch,
# byte-identical to the previous flattened strings.
error-template-file = টেমপ্লেট ফাইলটি ব্যবহার করা যাচ্ছে না: { $problem-kind ->
    [no-templates-to-export] এক্সপোর্ট করার মতো কোনো টেমপ্লেট নেই
    [export-serialization] { $technical-details }
    [import-json-parse] { $technical-details }
    [import-deserialization] { $technical-details }
    [not-json-object] ফাইলটি একটি JSON অবজেক্ট নয়
    [no-valid-format] ফাইলটির কোনো বৈধ ফরম্যাট নেই
    [wrong-file-kind] এটি অন্য ধরনের ফাইল
    [no-valid-version] ফাইলটির কোনো বৈধ সংস্করণ নেই
    [unsupported-version] অসমর্থিত লেয়ার-টেমপ্লেট ফাইল সংস্করণ { $problem-version }; প্রত্যাশিত { $problem-expected }
    [no-template-array] ফাইলটিতে কোনো টেমপ্লেট অ্যারে নেই
    [no-templates] ফাইলটিতে কোনো টেমপ্লেট নেই
    [template-not-object] টেমপ্লেট { $problem-index } একটি JSON অবজেক্ট নয়
    [template-unknown-fields] টেমপ্লেট { $problem-index }-এ অজানা বা অনুপস্থিত ফিল্ড আছে
    [name-empty-or-whitespace] টেমপ্লেট { $problem-index } { $problem-name-debug }: নামটি খালি বা চারপাশে স্পেস আছে
    [source-size-invalid] টেমপ্লেট { $problem-index } { $problem-name-debug }: উৎসের আকার সসীম এবং ধনাত্মক হতে হবে
    [mask-image] টেমপ্লেট { $problem-index } { $problem-name-debug }: { $mask-kind ->
        [no-image] একটি বিষয় মাস্কের কোনো ছবি নেই
        [not-an-object] একটি বিষয় মাস্কের ছবি একটি অবজেক্ট নয়
        [no-valid-width] একটি বিষয় মাস্কের কোনো বৈধ প্রস্থ নেই
        [no-valid-height] একটি বিষয় মাস্কের কোনো বৈধ উচ্চতা নেই
        [invalid-dimensions] অবৈধ বিষয় মাস্কের মাত্রা { $mask-width }×{ $mask-height }
        [no-valid-runs] একটি বিষয় মাস্কের কোনো বৈধ রান নেই
        [incomplete-run] একটি বিষয় মাস্কের একটি অসম্পূর্ণ রান আছে
        [invalid-value] একটি বিষয় মাস্কের একটি অবৈধ মান আছে
        [invalid-run-length] একটি বিষয় মাস্কের একটি অবৈধ রানের দৈর্ঘ্য আছে
        [too-large] একটি বিষয় মাস্ক খুব বড়
        [runs-dont-match-dimensions] একটি বিষয় মাস্কের রান তার মাত্রার সাথে মেলে না
        [expanded-masks-too-large] প্রসারিত মাস্কগুলো খুব বড়
        [expanded-masks-exceed-limit] প্রসারিত বিষয় মাস্ক 64 MiB অতিক্রম করে
       *[mask-image-raw] { $technical-details }
    }
    [edit-graph-parse] টেমপ্লেট { $problem-index } { $problem-name-debug }: { $technical-details }
    [settings-outside-layers] টেমপ্লেট { $problem-index } { $problem-name-debug }: এডিট গ্রাফে লেয়ার স্ট্যাকের বাইরে সেটিংস আছে
    [no-layers] টেমপ্লেট { $problem-index } { $problem-name-debug }: টেমপ্লেটে কোনো লেয়ার নেই
    [layer-count-mismatch] টেমপ্লেট { $problem-index } { $problem-name-debug }: লেয়ারের সংখ্যা তার এডিট গ্রাফের সাথে মেলে না
    [edit-graph-validation] টেমপ্লেট { $problem-index } { $problem-name-debug }: { $technical-details }
   *[template-file-raw] { $technical-details }
}
error-look-file = “{ $name }” ব্যবহার করা যাচ্ছে না: { $technical-details }
error-lens-profile-file = “{ $name }” লেন্স প্রোফাইল হিসেবে ব্যবহার করা যাচ্ছে না: { $technical-details }
error-invalid-parameter = অবৈধ প্যারামিটার: { $technical-details }

# UI-displayed ImageError variants. Paths, format/operation names, and
# pre-formatted numbers are values. { $technical-details } is the raw,
# untranslated diagnostic payload of a mixed variant; it is identified as
# technical details and is never claimed as translated. Only variants with a
# verified mapper-routed UI display path are mapped; internal/log-only/MCP-only
# diagnostics keep the raw fallback. error-image-raw is displayed through the
# ServiceError::Merge delegation (MergeError::Image first-phase);
# ServiceError::Image does not display Raw directly today.
error-image-decode = { $path }-এ ছবি ডিকোড করতে ব্যর্থ: { $technical-details }
error-image-heif = { $path } খুলতে ব্যর্থ: { $technical-details }
error-image-codec = { $path }-এ { $format } { $operation } করতে ব্যর্থ: { $technical-details }
error-image-unsupported-format = অসমর্থিত ছবির ফরম্যাট: { $format }
error-image-lens-correction = লেন্স সংশোধন সমর্থিত সংখ্যাসীমার বাইরে
error-image-io = IO ত্রুটি: { $technical-details }
error-image-invalid-dimensions = অবৈধ ছবির মাত্রা: { $width }x{ $height }
error-image-raw = RAW ফাইল { $path } পড়তে ব্যর্থ: { $technical-details }

# UI-displayed MergeError variants. { $name } is the file name only, with the
# same file_name fallback as the previous Display (merge.rs:101-103), so the
# output stays byte-identical. { $technical-details } is the raw, untranslated
# diagnostic payload of a mixed variant. Only variants with a verified
# mapper-routed UI display path are mapped; Cancelled keeps the raw fallback
# because the app guard at merge_window.rs:210-212 discards the error when the
# same progress object is cancelled and shows library-status-merging-stopped
# instead. MergeError::Image delegates to the ImageError messages above.
error-merge-count = 2 থেকে { $count }টি ছবির মধ্য থেকে বেছে নিন
error-merge-not-raw = শুধু RAW ছবি মার্জ করা যায়। { $name } তা নয়
error-merge-other-camera = { $name } অন্য ক্যামেরার
error-merge-other-size = { $name }-এর আকার অন্য
error-merge-unknown-exposure = { $name } বলে না এটি কীভাবে এক্সপোজ করা হয়েছিল
error-merge-other-scene = { $name } অন্য ছবিগুলোর থেকে আলাদা কিছু দেখায়
error-merge-same-exposure = ছবিগুলোর এক্সপোজার একই
error-merge-other-focal-length = { $name } অন্য ফোকাল দৈর্ঘ্যে তোলা হয়েছে
error-merge-no-overlap = { $name } অন্য ছবিগুলোর সাথে যথেষ্ট ওভারল্যাপ করে না
error-merge-moved = ছবিগুলো একসাথে মেলে না। তাদের মধ্যে ক্যামেরা অন্য জায়গায় সরে থাকতে পারে
error-merge-write = মার্জ করা ছবিটি সংরক্ষণ করা যায়নি: { $technical-details }

# UI-displayed CatalogError variants. { $path } and { $name } are raw values;
# { $found } and { $supported } are pre-formatted numbers; { $technical-details }
# is the raw, untranslated diagnostic payload of a mixed variant. Only variants
# with a verified mapper-routed UI display path are mapped; AlreadyExists,
# InUse, Io, and Audit keep the raw fallback. The five custom-metadata variants
# stay owned by the custom-metadata messages. CatalogError::Edits(CoreError)
# messages bake in the "Cannot read or write edits: " wrapper prefix.
error-catalog-database = ডাটাবেস ত্রুটি: { $technical-details }
error-catalog-not-found = এই পথে ক্যাটালগ পাওয়া যায়নি: { $path }
error-catalog-unsupported-version = ক্যাটালগ স্কিমা সংস্করণ { $found } সমর্থিত সংস্করণ { $supported }-এর চেয়ে নতুন
error-catalog-name-exists = { $name } নামটি এখানে ইতিমধ্যে ব্যবহৃত
error-catalog-entry-not-found = ক্যাটালগে ফোল্ডার বা কীওয়ার্ড পাওয়া যায়নি
error-catalog-inside-itself = কোনো কিছু নিজের ভিতরে সরানো যায় না
error-catalog-smart-folder = একটি স্মার্ট ফোল্ডারে তার নিয়মের সাথে মেলে এমন ছবি থাকে, আর কিছু নয়
error-catalog-project-nesting = একটি প্রোজেক্ট শীর্ষ স্তরে থাকতে হবে, এটি ফোল্ডারে সরানো যায় না
error-catalog-rule = স্মার্ট ফোল্ডারের নিয়ম পড়া বা লেখা যাচ্ছে না: { $technical-details }
error-catalog-invalid-keyword = একটি কীওয়ার্ডের নামে / ছাড়া নাম প্রয়োজন
error-catalog-damaged = ক্যাটালগটি ক্ষতিগ্রস্ত: { $technical-details }
error-catalog-invalid-comment = অবৈধ মন্তব্য: { $technical-details }
error-catalog-edits-serialization = সম্পাদনা পড়া বা লেখা যাচ্ছে না: সিরিয়ালাইজেশন ত্রুটি: { $technical-details }
error-catalog-edits-unsupported-edit-version = সম্পাদনা পড়া বা লেখা যাচ্ছে না: সম্পাদনাগুলো ফরম্যাট সংস্করণ { $found } ব্যবহার করে, কিন্তু এই অ্যাপ { $supported } পর্যন্ত সমর্থন করে
error-catalog-edits-unsupported-capture-time-version = সম্পাদনা পড়া বা লেখা যাচ্ছে না: ক্যাপচার-সময়ের বিবরণ সংস্করণ { $found } ব্যবহার করে, কিন্তু এই অ্যাপ { $supported } সমর্থন করে
error-catalog-edits-invalid-capture-time-details = সম্পাদনা পড়া বা লেখা যাচ্ছে না: অবৈধ ক্যাপচার-সময়ের বিবরণ: { $technical-details }

# UI-displayed CoreError variants arriving through ServiceError::Template(CoreError).
# These messages bake in the "The template cannot be used: " wrapper prefix.
# Only Serialization and UnsupportedEditVersion have verified mapper-routed UI
# paths (layer_templates.rs:339, :429, :492); all other inner variants keep the
# raw fallback.
error-template-serialization = টেমপ্লেটটি ব্যবহার করা যাচ্ছে না: সিরিয়ালাইজেশন ত্রুটি: { $technical-details }
error-template-unsupported-edit-version = টেমপ্লেটটি ব্যবহার করা যাচ্ছে না: সম্পাদনাগুলো ফরম্যাট সংস্করণ { $found } ব্যবহার করে, কিন্তু এই অ্যাপ { $supported } পর্যন্ত সমর্থন করে

# UI-displayed PeopleError variants. PeopleError has a single variant,
# Model(String): the outer structure maps here and { $technical-details } is
# the raw, untranslated payload string, identified as technical details and
# never claimed as translated. Only variants with a verified mapper-routed UI
# display path are mapped (develop/people_tool.rs:261,
# develop/repair_search.rs:332, develop/area_tools.rs:428,
# develop/layer_templates.rs:460, all via show_task_error); the services-side
# batch template path (develop/layer_template.rs:832-834) is log-only and
# stays raw.
error-people-model = ছবি খুঁজতে ব্যর্থ: { $technical-details }

# Enlargement and progress of prints. "Print" is the module that puts photos on
# pages, for a printer or a PDF file. Paths and printer names are values.
print-enlarge = AI দিয়ে বড় করুন
print-enlarge-hint = প্রিন্টের চেয়ে কম পিক্সেল সহ ছবিগুলো এই কম্পিউটারের একটি নেটওয়ার্ক থেকে নতুন বিবরণ পায়, প্রস্থের চার গুণ পর্যন্ত। গ্রাফিক্স কার্ড সহ প্রতিটি ছবির জন্য সেকেন্ড, এবং ছাড়া মিনিট লাগে। প্রিভিউ এটি দেখায় না
print-enlarge-count = { $count ->
    [one] { $count }টি ছবি বড় করে
   *[other] { $count }টি ছবি বড় করে
}
print-enlarge-none = সকল ছবির এই প্রিন্টের জন্য যথেষ্ট পিক্সেল আছে
print-progress-photo = { $total }টির মধ্যে { $current } নম্বর ছবি
print-progress-photo-part = { $total }টির মধ্যে { $current } নম্বর ছবি, { $percent }%
print-progress-pages = পেজ প্রস্তুত করা হচ্ছে
print-cancel = বাতিল
print-cancel-hint = প্রিন্ট বা ফাইল লেখা ছাড়াই থামান
# A button in the status bar. It stops preparing the current print.
print-stop = প্রিন্টিং থামান
print-stopping = থামানো হচ্ছে…
status-print-saved = { $path }-এ সংরক্ষিত
status-print-sent = { $printer }-এ পাঠানো হয়েছে
status-print-stopped = প্রিন্টিং থামানো হয়েছে
error-print = প্রিন্টিং ব্যর্থ: { $technical-details }
error-printer-list = প্রিন্টার তালিকা করতে ব্যর্থ: { $technical-details }
# The question when the app is closed while a print is prepared.
closing-print-title = একটি প্রিন্ট এখনও প্রস্তুত হচ্ছে
closing-print-waiting = প্রিন্টের পর Lumenark বন্ধ হবে
closing-print-hint = আপনি এখন থামালে, কিছু প্রিন্ট বা সংরক্ষণ হবে না।

# Backup, restore, add-on reports, and Backup-owned closing dialogs. Paths,
# filenames, backup/add-on names, timestamps, and diagnostics are raw values.
backup-window-title = ক্যাটালগ ব্যাকআপ
backup-content = একটি ব্যাকআপে আপনার লাইব্রেরি, সকল সম্পাদনা, প্রিসেট এবং সেটিংস থাকে। এছাড়া ইম্পোর্ট করা লুক, ক্যামেরা ও লেন্স প্রোফাইল, প্লাগইন, এবং আপনার বেছে নেওয়া রঙের প্রোফাইলও থাকে, কিন্তু ছবিগুলো নিজে নয়।
backup-file-filter-catalogs = ক্যাটালগ
# { $interval } is a stable BackupInterval key.
backup-interval-name = { $interval ->
    [always] প্রতি বার
    [daily] দিনে একবার
    [weekly] সপ্তাহে একবার
   *[never] কখনো না
}
backup-interval-hint = শেষ ব্যাকআপের পর কিছু পরিবর্তন হলেই শুধু
# { $kind } is a stable BackupKind key.
backup-kind-name = { $kind ->
    [on-exit] বন্ধ করার সময়
    [manual] ম্যানুয়াল
    [before-restore] পুনরুদ্ধারের আগে
   *[before-update] আপডেটের আগে
}
# { $kind } is a stable AddOnKind key.
backup-add-on-kind-name = { $kind ->
    [look] লুক
    [camera-profile] ক্যামেরা প্রোফাইল
   *[plugin] প্লাগইন
}
# { $size } is the raw numeric readout, formatted before localization.
backup-size-kilobytes = { $size } KB
backup-size-megabytes = { $size } MB
backup-ask-when-closing = বন্ধ করার সময় জিজ্ঞাসা করুন
backup-ask-me = আমাকে জিজ্ঞাসা করুন
backup-and-keep = এবং রাখুন
backup-keep-hint = পুরনোগুলো মুছে ফেলা হয়, আপনি এখানে যেগুলো তৈরি করেন সেগুলো ছাড়া
backup-folder-button = ফোল্ডার…
backup-folder-hint = অন্য ড্রাইভে একটি বেছে নিন, যদি এইটি ব্যর্থ হয়
backup-default-folder = ডিফল্ট
backup-back-up-now = এখন ব্যাকআপ করুন
backup-no-backups = এই ফোল্ডারে কোনো ব্যাকআপ নেই।
backup-restore-button = পুনরুদ্ধার…
backup-restore-from-file = ফাইল থেকে পুনরুদ্ধার…
backup-restore-from-file-hint = যেমন অন্য কম্পিউটারে যাওয়ার পর
backup-restore-page-button = একটি ব্যাকআপ পুনরুদ্ধার করুন…
backup-progress = ক্যাটালগ ব্যাকআপ করা হচ্ছে…
backup-restoring-progress = ক্যাটালগ পুনরুদ্ধার করা হচ্ছে…
backup-update-progress = আপডেট করার আগে লাইব্রেরি ব্যাকআপ করা হচ্ছে…
backup-status-backed-up = { $path }-এ ব্যাকআপ করা হয়েছে
backup-status-updated = লাইব্রেরি এই সংস্করণের জন্য আপডেট করা হয়েছে। একটি ব্যাকআপ { $path }-এ আছে
backup-close-hub-recovery = Lumenark বন্ধ করার আগে Hub-এর রিকভারি কোড সংরক্ষণ করুন
backup-catalog-restore-hint = চালিয়ে যেতে একটি ব্যাকআপ পুনরুদ্ধার করুন। একটি ক্ষতিগ্রস্ত ক্যাটালগ রাখা হয়।
# Error messages use stable structured-kind keys. The raw branch is an
# unstructured diagnostic and remains verbatim technical details. Path,
# version, and diagnostic arguments are raw values, never translated prose.
backup-error-update = { $kind ->
    [restore-from-itself] এই ফাইলটিই ক্যাটালগ। একটি ব্যাকআপ বেছে নিন
    [backup-missing] ব্যাকআপটি হারিয়ে গেছে: { $path }
    [damaged-copy] কপিটি মূল ফাইলের থেকে আলাদা
    [catalog-unsupported-version] ক্যাটালগ স্কিমা সংস্করণ { $found } সমর্থিত সংস্করণ { $supported }-এর চেয়ে নতুন
    [catalog-not-found] এই পথে ক্যাটালগ পাওয়া যায়নি: { $path }
    [catalog-in-use] ক্যাটালগটি ব্যবহৃত হচ্ছে
    [catalog-damaged] ক্যাটালগটি ক্ষতিগ্রস্ত: { $technical-details }
   *[raw] { $technical-details }
}
backup-error-closing = { $kind ->
    [restore-from-itself] এই ফাইলটিই ক্যাটালগ। একটি ব্যাকআপ বেছে নিন
    [backup-missing] ব্যাকআপটি হারিয়ে গেছে: { $path }
    [damaged-copy] কপিটি মূল ফাইলের থেকে আলাদা
    [catalog-unsupported-version] ক্যাটালগ স্কিমা সংস্করণ { $found } সমর্থিত সংস্করণ { $supported }-এর চেয়ে নতুন
    [catalog-not-found] এই পথে ক্যাটালগ পাওয়া যায়নি: { $path }
    [catalog-in-use] ক্যাটালগটি ব্যবহৃত হচ্ছে
    [catalog-damaged] ক্যাটালগটি ক্ষতিগ্রস্ত: { $technical-details }
   *[raw] { $technical-details }
}
backup-error-create = { $kind ->
    [restore-from-itself] ক্যাটালগ ব্যাকআপ করতে ব্যর্থ: এই ফাইলটিই ক্যাটালগ। একটি ব্যাকআপ বেছে নিন
    [backup-missing] ক্যাটালগ ব্যাকআপ করতে ব্যর্থ: ব্যাকআপটি হারিয়ে গেছে: { $path }
    [damaged-copy] ক্যাটালগ ব্যাকআপ করতে ব্যর্থ: কপিটি মূল ফাইলের থেকে আলাদা
    [catalog-unsupported-version] ক্যাটালগ ব্যাকআপ করতে ব্যর্থ: ক্যাটালগ স্কিমা সংস্করণ { $found } সমর্থিত সংস্করণ { $supported }-এর চেয়ে নতুন
    [catalog-not-found] ক্যাটালগ ব্যাকআপ করতে ব্যর্থ: এই পথে ক্যাটালগ পাওয়া যায়নি: { $path }
    [catalog-in-use] ক্যাটালগ ব্যাকআপ করতে ব্যর্থ: ক্যাটালগটি ব্যবহৃত হচ্ছে
    [catalog-damaged] ক্যাটালগ ব্যাকআপ করতে ব্যর্থ: ক্যাটালগটি ক্ষতিগ্রস্ত: { $technical-details }
   *[raw] ক্যাটালগ ব্যাকআপ করতে ব্যর্থ: { $technical-details }
}
backup-error-list = { $kind ->
    [restore-from-itself] ব্যাকআপ ফোল্ডার পড়তে ব্যর্থ: এই ফাইলটিই ক্যাটালগ। একটি ব্যাকআপ বেছে নিন
    [backup-missing] ব্যাকআপ ফোল্ডার পড়তে ব্যর্থ: ব্যাকআপটি হারিয়ে গেছে: { $path }
    [damaged-copy] ব্যাকআপ ফোল্ডার পড়তে ব্যর্থ: কপিটি মূল ফাইলের থেকে আলাদা
    [catalog-unsupported-version] ব্যাকআপ ফোল্ডার পড়তে ব্যর্থ: ক্যাটালগ স্কিমা সংস্করণ { $found } সমর্থিত সংস্করণ { $supported }-এর চেয়ে নতুন
    [catalog-not-found] ব্যাকআপ ফোল্ডার পড়তে ব্যর্থ: এই পথে ক্যাটালগ পাওয়া যায়নি: { $path }
    [catalog-in-use] ব্যাকআপ ফোল্ডার পড়তে ব্যর্থ: ক্যাটালগটি ব্যবহৃত হচ্ছে
    [catalog-damaged] ব্যাকআপ ফোল্ডার পড়তে ব্যর্থ: ক্যাটালগটি ক্ষতিগ্রস্ত: { $technical-details }
   *[raw] ব্যাকআপ ফোল্ডার পড়তে ব্যর্থ: { $technical-details }
}
backup-error-restore = { $kind ->
    [restore-from-itself] ক্যাটালগ পুনরুদ্ধার করা হয়নি: এই ফাইলটিই ক্যাটালগ। একটি ব্যাকআপ বেছে নিন
    [backup-missing] ক্যাটালগ পুনরুদ্ধার করা হয়নি: ব্যাকআপটি হারিয়ে গেছে: { $path }
    [damaged-copy] ক্যাটালগ পুনরুদ্ধার করা হয়নি: কপিটি মূল ফাইলের থেকে আলাদা
    [catalog-unsupported-version] ক্যাটালগ পুনরুদ্ধার করা হয়নি: ক্যাটালগ স্কিমা সংস্করণ { $found } সমর্থিত সংস্করণ { $supported }-এর চেয়ে নতুন
    [catalog-not-found] ক্যাটালগ পুনরুদ্ধার করা হয়নি: এই পথে ক্যাটালগ পাওয়া যায়নি: { $path }
    [catalog-in-use] ক্যাটালগ পুনরুদ্ধার করা হয়নি: ক্যাটালগটি ব্যবহৃত হচ্ছে
    [catalog-damaged] ক্যাটালগ পুনরুদ্ধার করা হয়নি: ক্যাটালগটি ক্ষতিগ্রস্ত: { $technical-details }
   *[raw] ক্যাটালগ পুনরুদ্ধার করা হয়নি: { $technical-details }
}
backup-catalog-open-status = { $kind ->
    [restore-from-itself] ক্যাটালগ উপলভ্য নয়, সম্পাদনা সংরক্ষণ হবে না: এই ফাইলটিই ক্যাটালগ। একটি ব্যাকআপ বেছে নিন
    [backup-missing] ক্যাটালগ উপলভ্য নয়, সম্পাদনা সংরক্ষণ হবে না: ব্যাকআপটি হারিয়ে গেছে: { $path }
    [damaged-copy] ক্যাটালগ উপলভ্য নয়, সম্পাদনা সংরক্ষণ হবে না: কপিটি মূল ফাইলের থেকে আলাদা
    [catalog-unsupported-version] ক্যাটালগ উপলভ্য নয়, সম্পাদনা সংরক্ষণ হবে না: ক্যাটালগ স্কিমা সংস্করণ { $found } সমর্থিত সংস্করণ { $supported }-এর চেয়ে নতুন
    [catalog-not-found] ক্যাটালগ উপলভ্য নয়, সম্পাদনা সংরক্ষণ হবে না: এই পথে ক্যাটালগ পাওয়া যায়নি: { $path }
    [catalog-in-use] ক্যাটালগ উপলভ্য নয়, সম্পাদনা সংরক্ষণ হবে না: ক্যাটালগটি ব্যবহৃত হচ্ছে
    [catalog-damaged] ক্যাটালগ উপলভ্য নয়, সম্পাদনা সংরক্ষণ হবে না: ক্যাটালগটি ক্ষতিগ্রস্ত: { $technical-details }
   *[raw] ক্যাটালগ উপলভ্য নয়, সম্পাদনা সংরক্ষণ হবে না: { $technical-details }
}
backup-catalog-open-problem = { $kind ->
    [restore-from-itself] ক্যাটালগ খোলা যাচ্ছে না: এই ফাইলটিই ক্যাটালগ। একটি ব্যাকআপ বেছে নিন
    [backup-missing] ক্যাটালগ খোলা যাচ্ছে না: ব্যাকআপটি হারিয়ে গেছে: { $path }
    [damaged-copy] ক্যাটালগ খোলা যাচ্ছে না: কপিটি মূল ফাইলের থেকে আলাদা
    [catalog-unsupported-version] ক্যাটালগ খোলা যাচ্ছে না: ক্যাটালগ স্কিমা সংস্করণ { $found } সমর্থিত সংস্করণ { $supported }-এর চেয়ে নতুন
    [catalog-not-found] ক্যাটালগ খোলা যাচ্ছে না: এই পথে ক্যাটালগ পাওয়া যায়নি: { $path }
    [catalog-in-use] ক্যাটালগ খোলা যাচ্ছে না: ক্যাটালগটি ব্যবহৃত হচ্ছে
    [catalog-damaged] ক্যাটালগ খোলা যাচ্ছে না: ক্যাটালগটি ক্ষতিগ্রস্ত: { $technical-details }
   *[raw] ক্যাটালগ খোলা যাচ্ছে না: { $technical-details }
}
closing-backup-question = বন্ধ করার আগে ক্যাটালগ ব্যাকআপ করবেন?
closing-backup-accept = ব্যাকআপ করুন এবং বন্ধ করুন
closing-backup-without = ব্যাকআপ ছাড়া বন্ধ করুন
closing-backup-failed-title = ক্যাটালগ ব্যাকআপ করা হয়নি
closing-backup-close-anyway = তবুও বন্ধ করুন
closing-export-title = ছবিগুলো এখনও এক্সপোর্ট হচ্ছে
closing-export-waiting-current = বর্তমান ছবির পর Lumenark বন্ধ হবে
closing-export-waiting = এক্সপোর্টের পর Lumenark বন্ধ হবে
closing-export-hint = আপনি এখন থামালে, পরের বার বাকি গুলো দিয়ে চালিয়ে যেতে পারবেন।
closing-work-finish = শেষ করুন, তারপর বন্ধ করুন
closing-work-stop = থামান এবং বন্ধ করুন
closing-work-cancel-hint = বন্ধ করবেন না
updating-failed-title = লাইব্রেরি ব্যাকআপ করা হয়নি
updating-warning = Lumenark-এর এই সংস্করণটি আপনার লাইব্রেরি আপডেট করতে হবে। এরপর পুরানো সংস্করণগুলো এটি খুলতে পারবে না, এবং ব্যাকআপ ছাড়া আপনি ফিরে যেতে পারবেন না।
updating-continue = ব্যাকআপ ছাড়া আপডেট করুন
updating-close = Lumenark বন্ধ করুন
# { $name } is a raw chosen filename; { $time } is a raw formatted timestamp.
backup-restore-file-question = { $name } পুনরুদ্ধার করবেন?
backup-restore-list-question = { $time }-এর ব্যাকআপ পুনরুদ্ধার করবেন?
backup-restore-question-text = লাইব্রেরি এবং সকল সম্পাদনা তখন যেমন ছিল সেখানে ফিরে যায়। তারপরের পরিবর্তন হারিয়ে যায়, যদি না আপনি এখন যে ব্যাকআপ তৈরি হচ্ছে তা পুনরুদ্ধার করেন। ছবির ফাইল পরিবর্তন হয় না। ইম্পোর্টের ইতিহাস মুছে ফেলা হয়, অসম্পূর্ণ ইম্পোর্টগুলোরও।
backup-restore-accept = পুনরুদ্ধার
backup-restore-with-settings = সেটিংস ও প্রিসেটও পুনরুদ্ধার করুন
backup-restore-with-settings-hint = অনুপস্থিত রঙের প্রোফাইল (ICC)ও যোগ করে। ব্যাকআপের সেটিংস যেমন আছে তেমনই থাকে
backup-restore-missing-add-ons = অনুপস্থিত লুক, ক্যামেরা প্রোফাইল এবং প্লাগইন সর্বদা যোগ করা হয়।
# One complete message owns all restore-report punctuation and word order.
# Presence keys are stable: zero/nonzero, missing/other, and none/present.
# { $count } and { $added } are numeric plural operands. { $added } is only an
# aggregate count: these legacy aggregate branches do not claim per-kind counts.
# { $damaged } is a raw path; { $problem } is rendered from its own stable status.
backup-restore-summary = ক্যাটালগ পুনরুদ্ধার করা হয়েছে, সাথে { $count ->
    [one] { $count }টি ছবি
   *[other] { $count }টি ছবি
}{ $damaged-kind ->
    [zero] { "" }
   *[nonzero] . ক্ষতিগ্রস্তটি { $damaged } হিসেবে রাখা হয়েছে
}{ $settings-kind ->
    [missing] . ব্যাকআপে কোনো সেটিংস ও প্রিসেট নেই
   *[other] { "" }
}{ $problem-kind ->
    [none] { "" }
   *[present] . { $problem }
}{ $added-kind ->
    [zero] { "" }
   *[nonzero] . যোগ করা হয়েছে { $added ->
        [one] { $added }টি লুক, প্রোফাইল বা প্লাগইন
       *[other] { $added }টি লুক, প্রোফাইল বা প্লাগইন
    }
}
backup-settings-restore-failed = সেটিংস ও প্রিসেট পুনরুদ্ধার করা হয়নি: { $technical-details }
backup-add-ons-title = কিছু ছবি আলাদা দেখাতে পারে
backup-add-ons-missing-label = ছবিগুলো এগুলো ব্যবহার করে, কিন্তু এই কম্পিউটারে নেই:
backup-add-ons-missing-help = Develop-এর “Looks”-এর অধীনে লুক ও ক্যামেরা প্রোফাইল ইম্পোর্ট করুন, এবং সেটিংসে প্লাগইন ইনস্টল করুন। ছবিগুলো তাদের সম্পাদনা রাখে, এবং তারপর আগের মতো দেখায়।
backup-add-ons-failed-label = এগুলো ব্যাকআপে ক্ষতিগ্রস্ত, অথবা সংরক্ষণ করা যায়নি:
backup-add-ons-other-versions-label = এই প্লাগইনগুলো অন্য সংস্করণে ইনস্টল করা, যা রাখা হয়েছে:
backup-add-on-failure-look-list = লুকের তালিকা
backup-add-on-failure-plugin-disabled-list = বন্ধ করা প্লাগইনের তালিকা
# Raw names and freshly rendered stable failure descriptions use these complete
# list messages. The recursive `rest` value is never cached.
backup-add-on-list-one = { $name }
backup-add-on-list-two = { $first }, { $second }
backup-add-on-list-many = { $first }, { $rest }

# Shared with the parent Import session; integration keeps one copy of each.
# { $technical-details } is a raw, untranslated diagnostic, identified as
# technical details and never claimed as translated.
technical-details = প্রযুক্তিগত বিবরণ: { $technical-details }

# One foreign develop field issue. { $property } and { $value } are raw,
# untranslated values. { $kind } is a stable app-side key. { $value-kind } is
# "zero" without a value and "nonzero" with one; the punctuation is in
# placeables so no quotation marks render literally.
develop-field-issue = { $property }: { $kind ->
    [invalid-value] অবৈধ মান
    [out-of-range] সমর্থিত সীমার বাইরে
    [duplicate-property] নকল প্রপার্টি
    [unsupported-process-version] অসমর্থিত প্রসেস সংস্করণ
    [missing-process-version] প্রসেস সংস্করণ অনুপস্থিত
    [conflicting-settings] সাংঘর্ষিক সেটিংস
    [native-graph-present] স্থানীয় Lumenark এডিট গ্রাফ অগ্রাধিকার পায়
    [catalog-conflict] ক্যাটালগ সম্পাদনায় স্পষ্ট নিশ্চিতকরণ প্রয়োজন
   *[unsupported-field] অসমর্থিত ডেভেলপ ফিল্ড
}{ $value-kind ->
    [zero] { "" }
   *[nonzero] { " (" }{ $value }{ ")" }
}

# Shared count messages; integration keeps one copy of each. Photo-only counts
# use status-photo-count above.
status-video-count = { $count ->
    [one] { $count }টি ভিডিও
   *[other] { $count }টি ভিডিও
}
status-photo-and-video-count = { $photos ->
    [one] { $photos }টি ছবি
   *[other] { $photos }টি ছবি
} এবং { $videos ->
    [one] { $videos }টি ভিডিও
   *[other] { $videos }টি ভিডিও
}

# Generic action labels shared by several Library dialogs.
action-save = সংরক্ষণ
action-add = যোগ
action-delete = মুছুন
action-edit = সম্পাদনা
action-remove = সরান
action-replace = প্রতিস্থাপন
action-rename = নাম পরিবর্তন
action-change = পরিবর্তন
action-stop = থামান
action-merge = মার্জ
library-stopping = থামানো হচ্ছে…

# Library module: the view, grid, loupe, and compare. Filenames, paths, and
# raw diagnostics are values, not translated fragments.
library-error-read = লাইব্রেরি পড়তে ব্যর্থ: { $technical-details }
library-error-change = লাইব্রেরি পরিবর্তন করতে ব্যর্থ: { $technical-details }
library-status-opening-video = ভিডিও প্লেয়ারে { $filename } খোলা হচ্ছে…
library-status-removed-from-folder = ফোল্ডার থেকে সরানো হয়েছে: { $count ->
    [one] { $count }টি ছবি
   *[other] { $count }টি ছবি
}
library-status-keyword-removed = কীওয়ার্ড সরানো হয়েছে: { $count ->
    [one] { $count }টি ছবি
   *[other] { $count }টি ছবি
}
library-not-available = লাইব্রেরি উপলভ্য নয়। আপনি তবুও একক ছবি খুলতে পারেন।
library-open-photo = ছবি খুলুন…
library-no-match = কোনো ছবি ফিল্টারের সাথে মেলে না।
library-no-photos-here = এখানে কোনো ছবি নেই। যোগ করতে কিছু ছবি একটি ফোল্ডারে টেনে আনুন।
library-empty = আপনার লাইব্রেরি খালি
library-import-photos = ছবি ইম্পোর্ট করুন…
library-copy-badge = কপি { $variant }
library-new-feedback-badge = 💬 { $count } নতুন
library-missing = অনুপস্থিত
library-open = খুলুন
library-export = এক্সপোর্ট…
library-export-hint = নির্বাচিত ছবি এক্সপোর্ট করুন
library-edits-menu = সম্পাদনা
library-edits-menu-hint = সম্পাদনা কপি ও পেস্ট করুন, প্রিসেট ব্যবহার করুন, বা রিসেট করুন
library-folders-menu = ফোল্ডার
library-change-capture-time = ক্যাপচারের সময় পরিবর্তন…
library-change-capture-time-hint = ক্যামেরার ঘড়ি ভুল থাকলে
library-remove-from-library = লাইব্রেরি থেকে সরান…
library-delete-from-disk = ⚠ ডিস্ক থেকে মুছুন…
library-delete-from-disk-hint = মূল, XMP সাইডকার, এবং RAW+JPEG সঙ্গীদের OS ট্র্যাশে সরান। এটি শুধু ক্যাটালগ থেকে সরানো নয়
library-open-hint-video = সিস্টেমের ডিফল্ট প্লেয়ারে এই ভিডিও চালান
library-open-hint-awaited = এই ছবির প্রিভিউ দেখান
library-open-hint-edit = এই ছবি সম্পাদনা করুন
library-no-preview = কোনো প্রিভিউ নেই
library-missing-codec-heic = { $os ->
    [linux] HEIC ছবির জন্য HEVC-এর ডিকোডার সহ libheif প্রয়োজন। Fedora-তে RPM Fusion থেকে libheif-freeworld ইনস্টল করুন; Ubuntu এবং Debian-এ libheif1 এবং libheif-plugin-libde265। তারপর অ্যাপটি রিস্টার্ট করুন
    [windows] HEIC ছবির জন্য Microsoft Store থেকে “HEIF Image Extensions” এবং “HEVC Video Extensions” প্রয়োজন। তারপর অ্যাপটি রিস্টার্ট করুন
    [macos] HEIC ছবির জন্য একটি সিস্টেম HEVC ডিকোডার প্রয়োজন। তারপর অ্যাপটি রিস্টার্ট করুন
   *[other] এই সিস্টেমে HEIC ছবি খোলা যায় না
}
library-missing-codec-avif = { $os ->
    [linux] AVIF ছবির জন্য AV1 ডিকোডার সহ libheif প্রয়োজন। libheif এবং এর AV1 ডিকোডার প্লাগইন ইনস্টল করুন (প্যাকেজের নাম ডিস্ট্রিবিউশন অনুযায়ী ভিন্ন)। তারপর অ্যাপটি রিস্টার্ট করুন
    [windows] AVIF ছবির জন্য AV1 ডিকোডার সহ libheif ইনস্টল করা প্রয়োজন। তারপর অ্যাপটি রিস্টার্ট করুন
    [macos] AVIF ছবির জন্য AV1 ডিকোডার সহ libheif ইনস্টল করা প্রয়োজন। তারপর অ্যাপটি রিস্টার্ট করুন
   *[other] AVIF ছবির জন্য AV1 ডিকোডার সহ libheif ইনস্টল করা প্রয়োজন। তারপর অ্যাপটি রিস্টার্ট করুন
}
library-missing-codec-jxl = { $os ->
    [linux] JPEG XL ছবির জন্য libjxl প্রয়োজন। Fedora-তে libjxl ইনস্টল করুন; Ubuntu এবং Debian-এ libjxl0.7 বা libjxl0.11। তারপর অ্যাপটি রিস্টার্ট করুন
    [windows] JPEG XL ছবির জন্য libjxl প্রয়োজন। আপনার অপারেটিং সিস্টেমের জন্য JPEG XL লাইব্রেরি ইনস্টল করুন, যেমন macOS-এ Homebrew দিয়ে। তারপর অ্যাপটি রিস্টার্ট করুন
    [macos] JPEG XL ছবির জন্য libjxl প্রয়োজন। আপনার অপারেটিং সিস্টেমের জন্য JPEG XL লাইব্রেরি ইনস্টল করুন, যেমন macOS-এ Homebrew দিয়ে। তারপর অ্যাপটি রিস্টার্ট করুন
   *[other] JPEG XL ছবির জন্য libjxl প্রয়োজন। আপনার অপারেটিং সিস্টেমের জন্য JPEG XL লাইব্রেরি ইনস্টল করুন, যেমন macOS-এ Homebrew দিয়ে। তারপর অ্যাপটি রিস্টার্ট করুন
}
library-missing-codec-webp-decode = { $os ->
    [linux] WebP ছবির জন্য libwebp প্রয়োজন। Fedora-তে libwebp ইনস্টল করুন; Ubuntu এবং Debian-এ libwebp7। তারপর অ্যাপটি রিস্টার্ট করুন
    [windows] WebP ছবির জন্য libwebp প্রয়োজন। আপনার অপারেটিং সিস্টেমের জন্য WebP লাইব্রেরি ইনস্টল করুন, যেমন macOS-এ Homebrew দিয়ে। তারপর অ্যাপটি রিস্টার্ট করুন
    [macos] WebP ছবির জন্য libwebp প্রয়োজন। আপনার অপারেটিং সিস্টেমের জন্য WebP লাইব্রেরি ইনস্টল করুন, যেমন macOS-এ Homebrew দিয়ে। তারপর অ্যাপটি রিস্টার্ট করুন
   *[other] WebP ছবির জন্য libwebp প্রয়োজন। আপনার অপারেটিং সিস্টেমের জন্য WebP লাইব্রেরি ইনস্টল করুন, যেমন macOS-এ Homebrew দিয়ে। তারপর অ্যাপটি রিস্টার্ট করুন
}
library-missing-codec-webp-export = { $os ->
    [linux] WebP এক্সপোর্টের জন্য libwebp এবং libwebpmux প্রয়োজন। Fedora-তে libwebp ইনস্টল করুন; Ubuntu এবং Debian-এ libwebp7 এবং libwebpmux3। তারপর অ্যাপটি রিস্টার্ট করুন
    [windows] WebP এক্সপোর্টের জন্য libwebp এবং libwebpmux প্রয়োজন। আপনার অপারেটিং সিস্টেমের জন্য উভয় WebP লাইব্রেরি ইনস্টল করুন, যেমন macOS-এ Homebrew দিয়ে। তারপর অ্যাপটি রিস্টার্ট করুন
    [macos] WebP এক্সপোর্টের জন্য libwebp এবং libwebpmux প্রয়োজন। আপনার অপারেটিং সিস্টেমের জন্য উভয় WebP লাইব্রেরি ইনস্টল করুন, যেমন macOS-এ Homebrew দিয়ে। তারপর অ্যাপটি রিস্টার্ট করুন
   *[other] WebP এক্সপোর্টের জন্য libwebp এবং libwebpmux প্রয়োজন। আপনার অপারেটিং সিস্টেমের জন্য উভয় WebP লাইব্রেরি ইনস্টল করুন, যেমন macOS-এ Homebrew দিয়ে। তারপর অ্যাপটি রিস্টার্ট করুন
}
library-not-for-videos = এটি শুধু ছবির সাথে কাজ করে। চালাতে একটি ভিডিওতে ডাবল-ক্লিক করুন
library-back-to-grid = গ্রিডে ফিরে যান (Esc)
library-no-reference-photo = কোনো রেফারেন্স ছবি নেই
library-loading = লোড হচ্ছে…
library-reference = রেফারেন্স
library-candidate = প্রার্থী
library-previous-candidate = আগের প্রার্থী (বাম তীর কী)
library-next-candidate = পরবর্তী প্রার্থী (ডান তীর কী)
library-right-filename = ডান: { $filename }
library-no-photo-selected = কোনো ছবি নির্বাচিত নয়
library-back-to-grid-button = গ্রিডে ফিরে যান
library-previous-photo = আগের ছবি (বাম তীর কী)
library-next-photo = পরবর্তী ছবি (ডান তীর কী)
library-position-of = { $total }টির মধ্যে { $position }
library-grid = গ্রিড
library-error-compare-preview = তুলনার প্রিভিউ আপডেট করতে ব্যর্থ: { $technical-details }
library-error-preview-update = প্রিভিউ আপডেট করতে ব্যর্থ: { $technical-details }

# Library sidebar: places, folder and keyword trees, and their menus. Node
# names are user content and stay raw. { $shared } is "yes" or "no".
library-watch-folder = একটি ফোল্ডার নজরে রাখুন…
library-watch-folder-hint = একটি ফোল্ডারে নতুন ছবি আসতে সাথে সাথে ইম্পোর্ট করুন, যেমন সংযুক্ত ক্যামেরা দিয়ে ছবি তোলার সময়
library-find-similar = অনুরূপ ছবি খুঁজুন…
library-find-similar-hint = এখন দেখানো ছবিগুলো কেমন দেখায় তা তুলনা করে, যেমন ছোট কপি খুঁজতে। এটি প্রতিটি ছবি একবার পড়ে, যা দীর্ঘ সময় নিতে পারে, কিন্তু আপনি সিদ্ধান্ত না নেওয়া পর্যন্ত কিছু পরিবর্তন হয় না
library-all-photos = সকল ছবি
library-unsorted = কোনো ফোল্ডারে নেই
library-projects = প্রোজেক্ট
library-folders = ফোল্ডার
library-keywords = কীওয়ার্ড
library-projects-empty = একটি কাজের দেহ গ্রুপ করতে একটি প্রোজেক্ট তৈরি করুন।
library-folders-empty = একটি ফোল্ডার তৈরি করুন, তারপর তাতে ছবি টেনে আনুন।
library-keywords-empty = কীওয়ার্ড যোগ করতে ছবি নির্বাচন করুন।
library-project-settings-title = প্রোজেক্ট সেটিংস
library-default-develop-preset = ডিফল্ট ডেভেলপ প্রিসেট
library-default-develop-preset-hint = এই প্রোজেক্টের মধ্যে সম্পাদনা ছাড়া ছবি খুললে প্রয়োগ করা হয়
library-export-preset = এক্সপোর্ট প্রিসেট
library-export-preset-hint = এই প্রোজেক্টের ছবি এক্সপোর্ট করার সময় প্রয়োগ করা হয়
library-project-disk-folder = ডিস্কের ফোল্ডার
library-project-disk-folder-hint = এই প্রোজেক্টের ফাইলের জন্য, যেমন নতুন ছবি এবং এক্সপোর্ট। বিদ্যমান ফাইলগুলো যেখানে আছে সেখানেই থাকে
library-project-disk-folder-none = কিছুই না। একটি ফোল্ডার বেছে নিন বা এর পথ লিখুন
library-project-disk-folder-note = এতে শুধু ফাইল থাকে। সম্পাদনা, রেটিং এবং কীওয়ার্ড লাইব্রেরিতে থাকে, তাই ফোল্ডারের কপি এগুলোর থাকে না।
library-project-originals-name = নতুন ছবির সাবফোল্ডার
library-project-exports-name = এক্সপোর্টের সাবফোল্ডার
library-project-folder-used = এই ফোল্ডারটি প্রোজেক্ট “{ $project }”-এর, এর ফোল্ডারের ভিতরে, বা এটি ধারণ করে। অন্যটি বেছে নিন।
library-project-folder-names = সাবফোল্ডারগুলোর / বা : ছাড়া দুটি ভিন্ন নাম প্রয়োজন
library-project-folder-missing = এই ফোল্ডার এবং এর চারপাশেরটি নেই, বা তাদের ড্রাইভ সংযুক্ত নয়।
library-project-folder-relative = ফোল্ডারের সম্পূর্ণ পথ লিখুন।
library-project-folder-on-camera = এই ফোল্ডারটি একটি ক্যামেরা বা মেমরি কার্ডে। এই কম্পিউটার বা অন্য ড্রাইভে একটি বেছে নিন।
library-project-folder-failed = ফোল্ডার তৈরি করা যায়নি: { $technical-details }
library-project-folder-lost = এই প্রোজেক্টের ফোল্ডারটি নেই। এর ড্রাইভ সংযুক্ত নাও হতে পারে। যদি এটি সরানো বা নাম পরিবর্তন করা হয়ে থাকে, এর নতুন জায়গা বেছে নিন এবং সংরক্ষণ করুন: একই বিষয়বস্তু সহ ছবি সেখানে আবার পাওয়া যাবে।
library-project-all-inside = এই প্রোজেক্টের সকল ছবি এতে সংরক্ষিত
library-project-elsewhere = { $total }টির মধ্যে { $count }টি ছবি অন্যত্র সংরক্ষিত
library-show-them = সেগুলো দেখান
library-only-elsewhere = শুধু প্রোজেক্টের ডিস্কের ফোল্ডারের বাইরের ছবি দেখানো হয়
library-show-all-again = সকল দেখান
library-status-already-in = ইতিমধ্যে { $name }-এ আছে
library-status-added-to = { $name }-এ { $count ->
    [one] { $count }টি ছবি
   *[other] { $count }টি ছবি
} যোগ করা হয়েছে
library-delete-smart-folder-title = স্মার্ট ফোল্ডার { $name } মুছবেন?
library-delete-smart-folder-text = { $shared ->
    [yes] সকল ছবি লাইব্রেরিতে থাকে। এটি এখানে আর সিঙ্ক হয় না, কিন্তু Hub এবং অন্যান্য কম্পিউটারে থাকে। Lumenark বন্ধ করার পর্যন্ত আপনি এটি পূর্বাবস্থায় ফিরিয়ে আনতে পারেন।
   *[no] সকল ছবি লাইব্রেরিতে থাকে। Lumenark বন্ধ করার পর্যন্ত আপনি এটি পূর্বাবস্থায় ফিরিয়ে আনতে পারেন।
}
library-delete-folder-title = ফোল্ডার { $name } মুছবেন?
library-delete-folder-text = { $shared ->
    [yes] এর সাবফোল্ডারগুলোও মুছে ফেলা হয়। সকল ছবি লাইব্রেরিতে থাকে। এটি এখানে আর সিঙ্ক হয় না, কিন্তু Hub এবং অন্যান্য কম্পিউটারে থাকে। Lumenark বন্ধ করার পর্যন্ত আপনি এটি পূর্বাবস্থায় ফিরিয়ে আনতে পারেন।
   *[no] এর সাবফোল্ডারগুলোও মুছে ফেলা হয়। সকল ছবি লাইব্রেরিতে থাকে। Lumenark বন্ধ করার পর্যন্ত আপনি এটি পূর্বাবস্থায় ফিরিয়ে আনতে পারেন।
}
library-delete-keyword-title = কীওয়ার্ড { $name } মুছবেন?
library-delete-keyword-text = এটি সকল ছবি থেকে সরানো হয়, এর ভিতরের কীওয়ার্ড সহ। ছবিগুলো লাইব্রেরিতে থাকে। Lumenark বন্ধ করার পর্যন্ত আপনি এটি পূর্বাবস্থায় ফিরিয়ে আনতে পারেন।
library-folders-hint = ফোল্ডার শুধু Lumenark-এ থাকে। একটি ছবি কয়েকটিতে থাকতে পারে, এবং এর ফাইল কখনো সরানো হয় না
library-keywords-hint = কীওয়ার্ড সহ একটি ছবি তার চারপাশের কীওয়ার্ড দিয়েও পাওয়া যায়
library-header-menu-hint = নিচে যা নির্বাচিত আছে তা পরিবর্তন করুন
library-header-menu-disabled-hint = আগে নিচে কিছু নির্বাচন করুন
library-new-folder-hint = নতুন ফোল্ডার
library-new-keyword-hint = নতুন কীওয়ার্ড
library-shared-project-locked = আপনি এই শেয়ার করা প্রোজেক্ট পরিবর্তন করতে পারবেন না
library-shared-project-menu = শেয়ার করা প্রোজেক্ট…
library-invite-members = আমন্ত্রণ ও সদস্য…
library-members = সদস্য…
library-sync-now = এখন সিঙ্ক করুন
library-stop-sharing = শেয়ারিং থামান…
library-leave = ছেড়ে যান…
library-share = শেয়ার…
library-edit-rule = নিয়ম সম্পাদনা
library-project-settings-menu = প্রোজেক্ট সেটিংস…
library-import-into-folder = ফোল্ডারে ইম্পোর্ট…
library-new-subfolder = নতুন সাবফোল্ডার
library-new-keyword-inside = ভিতরে নতুন কীওয়ার্ড
library-move-to = এখানে সরান
library-top-level = শীর্ষ স্তর
library-merge-into = এতে মার্জ
library-merge-into-hint = সকল ছবিতে এই কীওয়ার্ডটি অন্য একটি দিয়ে প্রতিস্থাপন করুন
library-delete-menu = মুছুন…
library-none-choice = — কিছুই না —

# Library filter bar and smart-folder rule editing. { $color } is a stable
# app-side key (the canonical catalog value), not translated data.
library-search-hint = খুঁজুন
library-at-least = কমপক্ষে
library-flag-picks = বাছাই
library-flag-none = কোনো ফ্ল্যাগ নেই
library-flag-rejects = বাতিল
library-flag-pick = বাছাই
library-flag-reject = বাতিল
library-date-from = থেকে
library-date-to = পর্যন্ত
library-any-time = যেকোনো সময়
library-last-days = শেষ { $days } দিন
library-any-camera = যেকোনো ক্যামেরা
library-any-lens = যেকোনো লেন্স
library-selected-cameras = { $count }টি ক্যামেরা
library-selected-lenses = { $count }টি লেন্স
library-clear-filter = ফিল্টার মুছুন
library-shown-selected = { $total }টির মধ্যে { $shown }টি দেখানো, { $selected }টি নির্বাচিত
library-select-all = সকল নির্বাচন
library-select-none = কিছুই নির্বাচন না
library-save-as-smart-folder = স্মার্ট ফোল্ডার হিসেবে সংরক্ষণ
library-save-as-smart-folder-hint = একটি ফোল্ডার যাতে সর্বদা এখন দেখানো ছবি এবং মিলে যাওয়া নতুন ছবি থাকে
library-rule-of = { $name }-এর নিয়ম:
library-rule-hint = বামে একটি ফোল্ডার বা কীওয়ার্ড, এবং উপরে একটি ফিল্টার বেছে নিন।
library-save-rule = নিয়ম সংরক্ষণ
library-save-rule-disabled-hint = একটি স্মার্ট ফোল্ডার অন্য স্মার্ট ফোল্ডারের উপর ভিত্তি করে হতে পারে না
library-match-all = সকল
library-match-all-hint = সকল শর্ত পূরণ হতে হবে (AND)
library-match-any = যেকোনো
library-match-any-hint = যেকোনো শর্ত পূরণ হতে পারে (OR)
library-photo-size-hint = ছবির আকার
library-second-window-hint = নির্বাচিত ছবি অন্য স্ক্রিনে বড় করে দেখান
library-second-window = দ্বিতীয় উইন্ডো
library-focus-mode-hint = শুধু ছবি দেখান, প্যানেল ছাড়া
library-focus-mode = ফোকাস মোড
library-select-photo-first = আগে একটি ছবি নির্বাচন করুন
library-compare = তুলনা
library-compare-hint = দুটি ছবি পাশাপাশি তুলনা করুন
library-loupe = লুপ
library-loupe-hint = নির্বাচিত ছবি বড় করে দেখান
library-grid-hint = ছোট ছবি দেখান
library-date-hint = বছর-মাস-দিন
library-color-label = { $color ->
    [red] লাল
    [orange] কমলা
    [yellow] হলুদ
    [green] সবুজ
    [blue] নীল
    [purple] বেগুনি
   *[magenta] ম্যাজেন্টা
}

# Library details panel. Keyword paths and file names are user content.
library-select-photo-hint = রেট করতে বা ফোল্ডারে যোগ করতে একটি ছবি নির্বাচন করুন।
library-double-click-hint = সম্পাদনা করতে একটি ছবিতে, বা চালাতে একটি ভিডিওতে ডাবল-ক্লিক করুন।
library-edits-menu-button = সম্পাদনা ⏷
library-folders-menu-button = ফোল্ডার ⏷
library-shared-no-edit = আপনি শেয়ার করা প্রোজেক্টের কিছু ছবি সম্পাদনা করতে পারবেন না।
library-suggest-keywords = কীওয়ার্ড প্রস্তাব করুন
library-suggest-keywords-hint = নির্বাচিত ছবির জন্য AI কীওয়ার্ড খুঁজুক
library-file-missing = ফাইলটি নেই
library-file = ফাইল
library-jpeg = JPEG
library-taken = তোলার সময়
library-size = আকার
# An example of a keyword below another one.
library-keyword-example-hint = Places/Italy
library-keyword-remove-hint = { $path }{ "\\\u000A" }সরাতে ক্লিক করুন
library-keyword-removable = { $name } ✖
library-keyword-removable-count = { $name } ({ $count }) ✖
library-new-folder-button = + নতুন ফোল্ডার
library-remove-from-folder = এই ফোল্ডার থেকে সরান
library-remove-from-folder-hint = ছবিটি লাইব্রেরিতে এবং এর অন্যান্য ফোল্ডারে থাকে

# Library capture-time dialog. Dates, offsets, and zone names are raw values;
# EXIF and XMP are technical tokens.
library-capture-time-title = { $count ->
    [one] { $count }টি ছবি
   *[other] { $count }টি ছবি
}-এর ক্যাপচারের সময় পরিবর্তন করুন
library-capture-time-originals-stay = মূল ফাইলগুলো যেমন আছে তেমনই থাকে।
library-capture-time-local-unchanged = স্থানীয় তারিখ ও সময়ের মান অপরিবর্তিত থাকে।
library-unknown = অজানা
library-new-utc-offset = নতুন UTC অফসেট: { $offset }
library-capture-time-restore-original = অফসেট ও জোন সহ মূল ফাইলের মান পুনরুদ্ধার করুন।
library-capture-time-offset-error = +02:00 বা -05:30-এর মতো একটি অফসেট লিখুন, বা খালি রাখুন
library-capture-time-exact-error = 2025-12-31 18:30:00-এর মতো একটি তারিখ ও সময় লিখুন
library-reset-to-original = মূল-এ রিসেট
library-move-by-amount = একটি পরিমাণ দ্বারা সরান
library-move-by-amount-hint = যেমন ভুল টাইম জোন সহ একটি ভ্রমণের পর
library-later = পরে
library-earlier = আগে
library-days = দিন
library-hours = ঘন্টা
library-minutes = মিনিট
library-seconds = সেকেন্ড
library-exact-time-of-photo = একটি ছবির সঠিক সময় লিখুন
library-exact-time-hint = যেমন ছবিতে একটি ঘড়ির, বা অন্য ক্যামেরা থেকে
library-others-move-same = অন্যগুলো একই পরিমাণ দ্বারা সরে।
library-year-month-day-hours-minutes = বছর-মাস-দিন ঘন্টা:মিনিট
library-change-utc-offset = UTC অফসেট পরিবর্তন
library-change-utc-offset-hint = যেমন +02:00 বা -05:30। নামযুক্ত জোন রূপান্তর করা হয় না।
library-offset-empty-hint = অফসেট অজানা হলে খালি রাখুন। স্থানীয় সময় অপরিবর্তিত থাকে।
library-same-offset-all = একই অফসেট প্রতিটি নির্বাচিত ছবিতে প্রয়োগ করা হয়।
library-previous-photo-hint = আগের ছবি
library-next-photo-hint = পরবর্তী ছবি
library-photo = ছবি
library-now = এখন
library-new = নতুন
library-stays-as-it-is = যেমন আছে তেমনই থাকে
library-and-more = এবং আরও { $count }টি
library-no-time-to-change = পরিবর্তনের সময় ছাড়া, তাই সেগুলো যেমন আছে তেমনই থাকে: { $count ->
    [one] { $count }টি ছবি
   *[other] { $count }টি ছবি
}
library-status-capture-time-changed = ক্যাপচারের সময় পরিবর্তিত: { $count ->
    [one] { $count }টি ছবি
   *[other] { $count }টি ছবি
}
library-status-capture-time-offset-changed = ক্যাপচারের সময়ের অফসেট পরিবর্তিত: { $count ->
    [one] { $count }টি ছবি
   *[other] { $count }টি ছবি
}
library-status-capture-time-reset = ক্যাপচারের সময় রিসেট: { $count ->
    [one] { $count }টি ছবি
   *[other] { $count }টি ছবি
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
        [estimated] ফাইল পরিবর্তিত থেকে অনুমান করা
        [edited] সম্পাদিত
       *[legacy] লিগ্যাসি
    }
    [offset-provenance] { $time } — { $offset }, { $provenance-kind ->
        [none] { "" }
        [exif] EXIF
        [xmp] XMP
        [estimated] ফাইল পরিবর্তিত থেকে অনুমান করা
        [edited] সম্পাদিত
       *[legacy] লিগ্যাসি
    }
    [zone-provenance] { $time } — { $zone }, { $provenance-kind ->
        [none] { "" }
        [exif] EXIF
        [xmp] XMP
        [estimated] ফাইল পরিবর্তিত থেকে অনুমান করা
        [edited] সম্পাদিত
       *[legacy] লিগ্যাসি
    }
   *[offset-zone-provenance] { $time } — { $offset }, { $zone }, { $provenance-kind ->
        [none] { "" }
        [exif] EXIF
        [xmp] XMP
        [estimated] ফাইল পরিবর্তিত থেকে অনুমান করা
        [edited] সম্পাদিত
       *[legacy] লিগ্যাসি
    }
}

# Library comment thread. Author names and comment bodies are user content.
library-comments = মন্তব্য
library-comments-multiple = মন্তব্য এক সময়ে একটি ছবি করে সম্পাদনা করা হয়। এর মন্তব্য পড়তে ও লিখতে একটি ছবি নির্বাচন করুন।
library-comments-video = এই সংস্করণে ভিডিওর মন্তব্য নেই।
library-no-comments-yet = এখনও কোনো মন্তব্য নেই।
library-comment-signed-hint = নতুন মন্তব্য “{ $author }” হিসেবে স্বাক্ষরিত হয়। সহযোগিতা সেটিংসে নাম পরিবর্তন করুন।
library-write-comment = একটি মন্তব্য লিখুন
library-delete-comment-question = এই মন্তব্য মুছবেন?
library-status-comment-added = মন্তব্য যোগ করা হয়েছে
library-status-comment-saved = মন্তব্য সংরক্ষিত
library-status-comment-deleted = মন্তব্য মুছে ফেলা হয়েছে

# Library description and custom-field editors. { $field } and { $name } are
# stable keys or raw user content; custom field labels are user content.
library-description-field = { $field ->
    [title] শিরোনাম
    [caption] ক্যাপশন
    [creator] নির্মাতা
   *[copyright] কপিরাইট
}
library-description-field-in-text = { $field ->
    [title] শিরোনাম
    [caption] ক্যাপশন
    [creator] নির্মাতা
   *[copyright] কপিরাইট
}
library-gps-location-in-text = GPS অবস্থান
library-custom-field = কাস্টম ফিল্ড
library-custom-field-in-text = “{ $name }”
library-remove-field-hint = { $field } সরান
library-status-description-changed = { $field-kind ->
    [fixed] { $field ->
        [title] শিরোনাম
        [caption] ক্যাপশন
        [creator] নির্মাতা
        [location] GPS
       *[copyright] কপিরাইট
    }
    [custom] { $name }
   *[custom-missing] কাস্টম ফিল্ড
} পরিবর্তিত: { $count ->
    [one] { $count }টি ছবি
   *[other] { $count }টি ছবি
}
library-remove-field-question = { $count ->
    [one] { $count }টি ছবি
   *[other] { $count }টি ছবি
}-এর { $field } সরাবেন?
library-replace-field-question = { $count ->
    [one] { $count }টি ছবি
   *[other] { $count }টি ছবি
}-এর { $field } প্রতিস্থাপন করবেন?
library-description-question-text = কয়েকটির ইতিমধ্যে একটি আছে।
library-fill-creator-copyright = নির্মাতা ও কপিরাইট পূরণ করুন
library-fill-creator-copyright-hint = যেখানে অনুপস্থিত সেখানে সেটিংসের টেক্সট ব্যবহার করুন
library-status-creator-copyright-changed = নির্মাতা ও কপিরাইট: { $count ->
    [one] { $count }টি ছবি
   *[other] { $count }টি ছবি
} পরিবর্তিত
library-custom-fields-button = কাস্টম ফিল্ড…
library-custom-fields-hint = অন্যান্য তথ্যের জন্য ফিল্ড যোগ করুন, যেমন একটি ক্লায়েন্ট বা কাজের নম্বর
library-fill-in-menu = পূরণ করুন ⏷
library-fill-in-hint = এখনও কোনো মান নেই এমন কাস্টম ফিল্ডের জন্য একটি টেমপ্লেট ব্যবহার করুন
library-status-template-nothing = { $name }: পূরণ করার কিছু ছিল না
library-status-template-changed = { $name }: { $count ->
    [one] { $count }টি ছবি
   *[other] { $count }টি ছবি
} পরিবর্তিত
library-error-gps-location = এটি একটি GPS অবস্থান নয়: 48.505, 2.26-এর মতো ডিগ্রি ব্যবহার করুন
library-different-values = ভিন্ন মান
library-location-hint = যেমন 48.505, 2.26
library-error-find-photos-without-metadata = মেটাডেটা ছাড়া ছবি খুঁজতে ব্যর্থ: { $technical-details }
library-error-read-photos-metadata = ছবির মেটাডেটা পড়তে ব্যর্থ: { $technical-details }
library-template-added-hint = নির্মাতা বা কপিরাইট নেই এমন ইম্পোর্ট করা ছবিতে যোগ করা হয়েছে।
library-your-name-hint = আপনার নাম
library-copyright-hint = © { "{year}" } আপনার নাম
library-year-hint = { "{year}" } হলো যে বছর ছবিটি তোলা হয়েছিল।

# Library photo merging. { $kind } and { $projection } are stable app-side
# keys; file names are raw values.
library-merge-to-hdr = HDR-এ মার্জ…
library-merge-to-hdr-hint = ভিন্ন এক্সপোজার সহ একই দৃশ্যের RAW ছবি থেকে একটি ছবি তৈরি করে। এতে উজ্জ্বল ও গাঢ় অংশে বিবরণ আছে, এবং RAW ছবির মতো সম্পাদনা করা যায়
library-merge-to-panorama = প্যানোরামায় মার্জ…
library-merge-to-panorama-hint = ওভারল্যাপ করা RAW ছবি থেকে একটি প্রশস্ত ছবি তৈরি করে। RAW ছবির মতো সম্পাদনা করা যায়
library-status-merge-wait = অন্যান্য ছবি মার্জ হওয়া পর্যন্ত অপেক্ষা করুন
library-status-merge-select-two = কমপক্ষে দুটি ভিন্ন ছবি নির্বাচন করুন
library-merge-title = { $count ->
    [one] { $count }টি ছবি
   *[other] { $count }টি ছবি
} { $kind ->
    [hdr] HDR
   *[panorama] একটি প্যানোরামা
}-এ মার্জ করুন
library-merge-saved-as = এটি ছবির পাশে একটি DNG ফাইল হিসেবে সংরক্ষিত হয়। সেগুলো যেমন আছে তেমনই থাকে।
library-merge-problem-raw-only = শুধু RAW ছবি মার্জ করা যায়
library-merge-problem-too-many = সর্বাধিক { $max }টি ছবি নির্বাচন করুন
library-merge-problem-cameras = ছবিগুলো ভিন্ন ক্যামেরার
library-status-merging = ছবি মার্জ করা হচ্ছে…
library-status-merging-stopped = মার্জ থামানো হয়েছে
library-error-merge = ছবি মার্জ করতে ব্যর্থ: { $technical-details }
library-merge-progress = ছবি মার্জ করা হচ্ছে
library-hdr-description = নতুন ছবিটি মধ্যম এক্সপোজারের মতো দেখায়, কিন্তু উজ্জ্বল ও গাঢ় অংশে বিবরণ রাখে। সেগুলো দেখাতে Develop-এ Exposure কমিয়ে এবং Shadows বাড়িয়ে দিন।
library-hdr-align = ছবি সারিবদ্ধ করুন
library-hdr-align-hint = ট্রিপড ছাড়া তোলা ছবির জন্য
library-hdr-remove-movement = নড়াচড়া সরান
library-hdr-remove-movement-hint = যেখানে কিছু নড়েছে সেখানে শুধু একটি ছবি ব্যবহার করে, যেমন মানুষ বা পাতা
library-panorama-description = ছবিগুলো ওভারল্যাপ করতে হবে, সর্বোত্তমভাবে এক-তৃতীয়াংশ দ্বারা, এবং একই জায়গা থেকে তোলা হতে হবে। তাদের ক্রম কোনো ব্যাপার নয়।
library-projection = প্রজেকশন
library-projection-name = { $projection ->
    [automatic] স্বয়ংক্রিয়
    [perspective] পার্সপেকটিভ
    [cylinder] সিলিন্ডার
   *[sphere] স্ফিয়ার
}
library-projection-hint = { $projection ->
    [automatic] ছবিগুলো কতটা দেখায় তার দ্বারা প্রজেকশন বেছে নেয়
    [perspective] সকল সোজা রেখা সোজা থাকে। সংকীর্ণ ভিউর জন্য
    [cylinder] খাড়া রেখা সোজা থাকে। প্রশস্ত ভিউর জন্য
   *[sphere] প্রশস্ত ও উঁচু ভিউর জন্য, চারপাশ পর্যন্ত
}
library-panorama-crop = খালি প্রান্ত ক্রপ করুন
library-panorama-crop-hint = একটি প্যানোরামার প্রান্ত সোজা নয়। এটি ছাড়া, চারপাশের অংশ কালো হয়
library-status-merged = { $name }-এ মার্জ করা হয়েছে{ $not-aligned-kind ->
    [zero] { "" }
   *[nonzero] { ". " }{ $not-aligned ->
        [one] { $not-aligned }টি ছবি
       *[other] { $not-aligned }টি ছবি
    } সারিবদ্ধ করা যায়নি
}

# Library missing-file search. Paths and reasons are raw values. { $state } is
# "stopped" or "finished"; the *-kind arguments are "zero" or "nonzero".
library-find-missing-file = অনুপস্থিত ফাইল খুঁজুন…
library-find-missing-file-hint = ফাইলটি এখন কোথায় আছে বেছে নিন। একইভাবে সরানো অন্যান্য অনুপস্থিত ছবিও পাওয়া যাবে
library-search-folder-button = অনুপস্থিত ফাইলের জন্য একটি ফোল্ডার খুঁজুন…
library-search-folder-hint = নাম ও বিষয়বস্তু দ্বারা একটি ফোল্ডার এবং এর সাবফোল্ডারে লাইব্রেরির সকল অনুপস্থিত ফাইল খোঁজে
library-missing-files = অনুপস্থিত ফাইল: { $count }
library-missing-files-hint = তাদের ফাইল সরানো, নাম পরিবর্তন বা মুছে ফেলা হয়েছে, বা তাদের ডিস্ক সংযুক্ত নয়
library-show-only-these = শুধু এগুলো দেখান
library-status-wait-search-import = বর্তমান খোঁজ বা ইম্পোর্ট শেষ হওয়া পর্যন্ত অপেক্ষা করুন
library-status-looking-for-missing = অনুপস্থিত ফাইল খোঁজা হচ্ছে…
library-error-check-files = ফাইল পরীক্ষা করতে ব্যর্থ: { $technical-details }
library-error-no-file-found = কোনো ফাইল আবার পাওয়া যায়নি: { $technical-details }
library-stop-search = খোঁজ থামান
library-progress-of = { $total }টির মধ্যে { $done }
library-status-search-result = { $state ->
    [stopped] খোঁজ থামানো হয়েছে
   *[finished] খোঁজ শেষ
}: { $found ->
    [one] { $found }টি ছবি
   *[other] { $found }টি ছবি
} আবার পাওয়া গেছে{ $companions-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $companions }টি RAW ছবির JPEG
}{ $missing-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $missing }টি এখনও অনুপস্থিত
}{ $failed-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $failed }টি পড়া হয়নি
}{ $details-kind ->
    [zero] { "" }
   *[nonzero] { ": " }{ $technical-details }
}
library-find-file-dialog-title = { $name } খুঁজুন
library-search-folder-dialog-title = অনুপস্থিত ফাইলের জন্য একটি ফোল্ডার খুঁজুন

# Library RAW+JPEG pairs.
library-combine-pairs = RAW এবং JPEG একত্র করুন
library-combine-pairs-hint = একই নামের নির্বাচিত RAW এবং JPEG বা HEIC ছবি একটি ছবি হয়ে যায়, যদি তারা একই ফোল্ডারে থাকে বা একই সময়ে তোলা হয়ে থাকে। ফাইলগুলো যেখানে আছে সেখানেই থাকে
library-separate-pairs = RAW এবং JPEG আলাদা করুন
library-separate-pairs-hint = JPEGটি একই মেটাডেটা সহ কিন্তু সম্পাদনা ছাড়া নিজস্ব একটি ছবি হয়ে যায়
library-error-find-pairs = RAW এবং JPEG জোড়া খুঁজতে ব্যর্থ: { $technical-details }
library-status-pairs-not-combined-copies = একত্র করা হয়নি, কারণ JPEG-এ ভার্চুয়াল কপি আছে। আগে সেগুলো সরান
library-status-pairs-none-selected = একই নামের কোনো RAW এবং JPEG ছবি নির্বাচিত নয়
library-status-pairs-combined = RAW এবং JPEG একত্র করা হয়েছে: { $count ->
    [one] { $count }টি ছবি
   *[other] { $count }টি ছবি
}
library-error-combine-pairs = RAW এবং JPEG একত্র করতে ব্যর্থ: { $technical-details }
library-pair-question-title = { $count ->
    [one] { $count }টি ছবি
   *[other] { $count }টি ছবি
}-এর RAW এবং JPEG একত্র করবেন?
library-pair-question-text = RAW এবং JPEG ছবির রেটিং, লেবেল, ফ্ল্যাগ বা টেক্সট ভিন্ন, বা JPEG-এ সম্পাদনা আছে। আপনি কোনগুলো রাখতে চান? উভয়টির কীওয়ার্ড ও ফোল্ডার রাখা হয়।
action-combine = একত্র
library-pair-raw-choice = RAW ছবিরগুলো
library-pair-raw-hint = JPEG ছবির সম্পাদনাগুলো মুছে ফেলা হয়। এটি পূর্বাবস্থায় ফেরানো যায় না।
library-pair-jpeg-choice = JPEG ছবিরগুলো
library-pair-jpeg-hint = যদি এতে সম্পাদনা থাকে, সেগুলো RAW ছবির সম্পাদনাকে প্রতিস্থাপন করে, যা ইতিহাসে থাকে। RAW ছবিতে সেগুলো আলাদা দেখাতে পারে।
library-error-separate-pairs = RAW এবং JPEG আলাদা করতে ব্যর্থ: { $technical-details }
library-status-pairs-separated = RAW এবং JPEG আলাদা করা হয়েছে: { $count ->
    [one] { $count }টি ছবি
   *[other] { $count }টি ছবি
}{ $failed-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $failed }টি ব্যর্থ
}{ $details-kind ->
    [zero] { "" }
   *[nonzero] { ": " }{ $technical-details }
}

# Library similar-photo search and review. { $state } is "stopped", "no-new",
# "none", or "found"; { $choice } is "skip", "replace", or "keep-both"; the
# *-kind and sep-* arguments are stable app-side keys.
library-status-looking-for-similar = অনুরূপ ছবি খোঁজা হচ্ছে…
library-error-find-similar = অনুরূপ ছবি খুঁজতে ব্যর্থ: { $technical-details }
library-similar-photos-button = অনুরূপ ছবি: { $count ->
    [one] { $count }টি গ্রুপ
   *[other] { $count }টি গ্রুপ
}…
library-show-kept-button = আগে রাখা { $count ->
    [one] { $count }টি ছবি
   *[other] { $count }টি ছবি
} দেখান…
library-show-kept-hint = আপনি রাখতে চেয়েছিলেন এমন অনুরূপ ছবি সম্পর্কে আবার সিদ্ধান্ত নিন
library-similar-stop-hint = ইতিমধ্যে তুলনা করা ছবি পরের বার আবার পড়া হয় না
library-similar-progress-hint = অনুরূপ ছবি খোঁজা হচ্ছে
library-status-similar-found = { $state ->
    [stopped] অনুরূপ ছবির খোঁজ থামানো হয়েছে। পরেরটি সেখান থেকে চালিয়ে যাবে
    [no-new] { $count ->
        [one] { $count }টি ছবি
       *[other] { $count }টি ছবি
    }-এর মধ্যে কোনো নতুন অনুরূপ ছবি নেই
    [none] { $count ->
        [one] { $count }টি ছবি
       *[other] { $count }টি ছবি
    }-এর মধ্যে কোনো অনুরূপ ছবি নেই
   *[found] { $groups ->
        [one] { $groups }টি গ্রুপ
       *[other] { $groups }টি গ্রুপ
    } অনুরূপ ছবি { $count ->
        [one] { $count }টি ছবি
       *[other] { $count }টি ছবি
    }-এর মধ্যে
}{ $kept-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $kept }টি আগে রাখা
}{ $left-out-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $left-out }টি তুলনা করা যায়নি
}
library-similar-choice-name = { $choice ->
    [skip] সরান
    [replace] প্রতিস্থাপন
   *[keep-both] উভয় রাখুন
}
library-similar-choice-description = { $choice ->
    [skip] শুধু বামদিকের ছবি রাখুন
    [replace] ডান ছবির ফাইল, বামটির সম্পাদনা
   *[keep-both] উভয় থাকে, এবং আবার একসাথে পাওয়া যায় না
}
library-similar-choice-key-hint = { $choice ->
    [skip] আপনি প্রয়োগ করলে ডানদিকের ছবিটি লাইব্রেরি থেকে সরানো হয়।
    [replace] বাম ছবিটি তার ফাইল ছাড়া সব কিছু রাখে। ডানদিকের এন্ট্রি তার নিজস্ব সম্পাদনা সহ সরানো হয়। আগের ফাইলটি ডিস্কে থাকে।
   *[keep-both] যতক্ষণ না তাদের একটি অন্য ফাইল পায়।
} এছাড়াও কী { $number }
library-similar-choice-disabled-hint = একটি RAW ফাইল এবং অন্য ফরম্যাট একে অপরকে প্রতিস্থাপন করতে পারে না, এবং RAW ও JPEG ফাইল নিয়ে গঠিত ছবিও নয়
library-similar-kept-before = আগে রাখা
library-similar-undecided = অনির্ধারিত
library-similar-stays = থাকে
library-similar-similar = অনুরূপ
library-similar-better-hint = এটি বামদিকের ছবির পরিবর্তে থাকে, এবং আপনি সেটি পরে সিদ্ধান্ত নেবেন
library-similar-remove-rest = বাকি সরান
library-similar-remove-rest-hint = এই গ্রুপের যে ছবিগুলো সম্পর্কে আপনি সিদ্ধান্ত নেননি সেগুলো সরান। আপনি আপনার পছন্দ প্রয়োগ করার আগে কিছু হয় না
library-similar-measuring = শার্পনেস তুলনা করা হচ্ছে…
library-similar-undecided-count = { $count }টি অনির্ধারিত
library-similar-apply = পছন্দ প্রয়োগ করুন
library-similar-apply-confirm = পছন্দ প্রয়োগ করুন…
library-similar-apply-disabled-hint = এখনও কোনো পছন্দ নেই। অনির্ধারিত ছবি থাকে
library-similar-decisions-summary = সরান: { $removed } · প্রতিস্থাপন: { $replaced } · রাখুন: { $kept }
library-status-similar-applied = অনুরূপ ছবি: { $replaced-kind ->
    [zero] { "" }
   *[nonzero] { $replaced }টি প্রতিস্থাপিত
}{ $removed-kind ->
    [zero] { "" }
   *[nonzero] { $sep-removed ->
        [yes] { ", " }
       *[no] { "" }
    }{ $removed }টি সরানো
}{ $kept-kind ->
    [zero] { "" }
   *[nonzero] { $sep-kept ->
        [yes] { ", " }
       *[no] { "" }
    }{ $kept }টি রাখা
}
library-similar-question-text = { $replaced-kind ->
    [zero] { "" }
   *[nonzero] { $replaced ->
        [one] { $replaced }টি ছবি
       *[other] { $replaced }টি ছবি
    } অন্য ফাইল ব্যবহার করবে এবং সম্পাদনা রাখবে।
}{ $removed-kind ->
    [zero] { "" }
   *[nonzero] { $sep-removed ->
        [yes] { " " }
       *[no] { "" }
    }{ $removed ->
        [one] { $removed }টি ছবি
       *[other] { $removed }টি ছবি
    } ভার্চুয়াল কপি, সম্পাদনা, রেটিং এবং কীওয়ার্ড সহ সরানো হবে।
}{ $kept-kind ->
    [zero] { "" }
   *[nonzero] { $sep-kept ->
        [yes] { " " }
       *[no] { "" }
    }{ $kept ->
        [one] { $kept }টি ছবি
       *[other] { $kept }টি ছবি
    } রাখা হবে, এবং আবার অনুরূপ হিসেবে পাওয়া যাবে না।
}
library-similar-close-question = { $count ->
    [one] { $count }টি পছন্দ
   *[other] { $count }টি পছন্দ
} প্রয়োগ না করে বন্ধ করবেন?
library-similar-close-text = সকল ছবি যেমন আছে তেমনই থাকে।
action-close = বন্ধ
library-similar-apply-question = { $count ->
    [one] { $count }টি পছন্দ
   *[other] { $count }টি পছন্দ
} প্রয়োগ করবেন?
action-apply = প্রয়োগ
library-similar-undo-hint = Lumenark বন্ধ করার পর্যন্ত আপনি এটি পূর্বাবস্থায় ফিরিয়ে আনতে পারেন।
library-similar-undo-hover-hint = Lumenark বন্ধ করার পর্যন্ত আপনি এটি পূর্বাবস্থায় ফিরিয়ে আনতে পারেন
library-similar-show-kept-button = আগে রাখা { $count }টি দেখান…
library-similar-show-kept-hint = আপনি রাখতে চেয়েছিলেন এমন অনুরূপ ছবি সহ আবার খুঁজুন
library-similar-keep-files = সরানো ফাইলগুলো ডিস্কে রাখুন
library-similar-trash-files = সরানো ফাইলগুলো ট্র্যাশে সরান
library-similar-trash-warning = ⚠ মূল, XMP সাইডকার, এবং RAW ছবির JPEG ফাইল তাদের ফোল্ডার ছেড়ে যায়। আপনি এটি পূর্বাবস্থায় ফিরিয়ে আনতে পারবেন না, এবং পরে লাইব্রেরির আগের পরিবর্তনও পূর্বাবস্থায় ফেরানো যাবে না
library-status-similar-wait-loaded = উভয় ছবি লোড হওয়া পর্যন্ত অপেক্ষা করুন, তারপর আবার চেষ্টা করুন
library-error-similar-save-edits = কিছু পরিবর্তন হয়নি, কারণ সম্পাদনা সংরক্ষণ ব্যর্থ হয়েছে: { $technical-details }
library-similar-all-photos = সকল ছবি
library-similar-all-photos-hint = সকল ছবিতে ফিরে যান (Esc)
library-similar-group-of = { $groups }টির মধ্যে { $group } নম্বর গ্রুপ, { $count ->
    [one] { $count }টি ছবি
   *[other] { $count }টি ছবি
}
library-similar-identical = ফাইলগুলো অভিন্ন
library-similar-look-alike = সেগুলো অনুরূপ দেখায়। এটি একটি কপি, বা একই বিষয়ের অন্য ছবি হতে পারে
library-similar-not-compared = তুলনা করা হয়নি: { $count ->
    [one] { $count }টি ছবি
   *[other] { $count }টি ছবি
}
library-similar-missing-files = যে ফাইলগুলো অনুপস্থিত: { $count }
library-similar-not-read = পড়া হয়নি
library-similar-apply-first = আগে আপনার পছন্দ প্রয়োগ করুন
library-similar-video = ভিডিও

# Library undo and redo. { $step } is the stable LibraryStepKind key; { $verb } and
# { $travel } are the stable keys "undo" or "redo".
library-undo = পূর্বাবস্থা
library-redo = পুনরায়
library-undo-hint = { $travel ->
    [undo] পূর্বাবস্থা
   *[redo] পুনরায়
}: { $step ->
    [add-to-folder] ফোল্ডারে যোগ করা
    [remove-from-folder] ফোল্ডার থেকে সরানো
    [create-folder] ফোল্ডার তৈরি করা
    [create-smart-folder] স্মার্ট ফোল্ডার তৈরি করা
    [create-project] প্রোজেক্ট তৈরি করা
    [project-settings] প্রোজেক্ট সেটিংস
    [change-smart-folder] স্মার্ট ফোল্ডার পরিবর্তন করা
    [move-folder] ফোল্ডার সরানো
    [rename-folder] ফোল্ডারের নাম পরিবর্তন
    [delete-folder] ফোল্ডার মুছে ফেলা
    [add-keyword] কীওয়ার্ড যোগ করা
    [create-keyword] কীওয়ার্ড তৈরি করা
    [remove-keyword] কীওয়ার্ড সরানো
    [rename-keyword] কীওয়ার্ডের নাম পরিবর্তন
    [move-keyword] কীওয়ার্ড সরানো
    [merge-keywords] কীওয়ার্ড মার্জ করা
    [delete-keyword] কীওয়ার্ড মুছে ফেলা
    [custom-field] কাস্টম ফিল্ড
    [metadata-template] মেটাডেটা টেমপ্লেট
    [remove-from-library] লাইব্রেরি থেকে সরানো
    [resolve-similar] অনুরূপ ছবি সম্পর্কে সিদ্ধান্ত
    [rating] রেটিং
    [label] লেবেল
    [flag] ফ্ল্যাগ
    [title] শিরোনাম
    [caption] ক্যাপশন
    [creator] নির্মাতা
    [copyright] কপিরাইট
    [location] অবস্থান
    [creator-and-copyright] নির্মাতা ও কপিরাইট
    [capture-time] ক্যাপচারের সময়
    [capture-time-offset] ক্যাপচারের সময়ের অফসেট
    [import] ইম্পোর্ট
   *[reset-capture-time] ক্যাপচারের সময় রিসেট
}
library-nothing-to-undo = { $travel ->
    [undo] পূর্বাবস্থায় ফেরানোর কিছু নেই
   *[redo] পুনরায় করার কিছু নেই
}
library-status-nothing-to-travel = { $travel ->
    [undo] লাইব্রেরিতে পূর্বাবস্থায় ফেরানোর কিছু নেই
   *[redo] লাইব্রেরিতে পুনরায় করার কিছু নেই
}
library-status-travel = { $verb ->
    [undo] পূর্বাবস্থায় ফেরানো হয়েছে
   *[redo] পুনরায় করা হয়েছে
}: { $step ->
    [add-to-folder] ফোল্ডারে যোগ করা
    [remove-from-folder] ফোল্ডার থেকে সরানো
    [create-folder] ফোল্ডার তৈরি করা
    [create-smart-folder] স্মার্ট ফোল্ডার তৈরি করা
    [create-project] প্রোজেক্ট তৈরি করা
    [project-settings] প্রোজেক্ট সেটিংস
    [change-smart-folder] স্মার্ট ফোল্ডার পরিবর্তন করা
    [move-folder] ফোল্ডার সরানো
    [rename-folder] ফোল্ডারের নাম পরিবর্তন
    [delete-folder] ফোল্ডার মুছে ফেলা
    [add-keyword] কীওয়ার্ড যোগ করা
    [create-keyword] কীওয়ার্ড তৈরি করা
    [remove-keyword] কীওয়ার্ড সরানো
    [rename-keyword] কীওয়ার্ডের নাম পরিবর্তন
    [move-keyword] কীওয়ার্ড সরানো
    [merge-keywords] কীওয়ার্ড মার্জ করা
    [delete-keyword] কীওয়ার্ড মুছে ফেলা
    [custom-field] কাস্টম ফিল্ড
    [metadata-template] মেটাডেটা টেমপ্লেট
    [remove-from-library] লাইব্রেরি থেকে সরানো
    [resolve-similar] অনুরূপ ছবি সম্পর্কে সিদ্ধান্ত
    [rating] রেটিং
    [label] লেবেল
    [flag] ফ্ল্যাগ
    [title] শিরোনাম
    [caption] ক্যাপশন
    [creator] নির্মাতা
    [copyright] কপিরাইট
    [location] অবস্থান
    [creator-and-copyright] নির্মাতা ও কপিরাইট
    [capture-time] ক্যাপচারের সময়
    [capture-time-offset] ক্যাপচারের সময়ের অফসেট
    [import] ইম্পোর্ট
   *[reset-capture-time] ক্যাপচারের সময় রিসেট
}{ $count-kind ->
    [nodes] { "" }
    [nothing] { ", " }পরিবর্তন করার কিছু বাকি নেই
   *[count] { ", " }{ $count ->
        [one] { $count }টি ছবি
       *[other] { $count }টি ছবি
    }
}

# Library removal and trash. Paths and reasons are raw values. { $note-kind } is
# "zero", "told", or "told-and-deleted".
library-undo-import-question = { $count ->
    [one] { $count }টি ছবি
   *[other] { $count }টি ছবি
}-এর ইম্পোর্ট পূর্বাবস্থায় ফেরাবেন?
library-undo-import-text = সেগুলো লাইব্রেরি থেকে সরানো হয়, ইম্পোর্টের পর আপনি যা পরিবর্তন করেছেন সব সহ। তাদের ফাইল ডিস্কে থাকে, এবং লাইব্রেরিতে আগে যে ছবিগুলো ছিল সেগুলো যেমন আছে তেমনই থাকে। পুনরায় করা সব কিছু ফিরিয়ে আনে, যতক্ষণ না আপনি লাইব্রেরিতে অন্য কিছু পরিবর্তন করেন বা Lumenark বন্ধ করেন।{ $note-kind ->
    [zero] { "" }
    [told] { " " }শেয়ার করা প্রোজেক্ট সহ অন্যদের জানানো হয়, এবং তাদের ফাইলও থাকে।
   *[told-and-deleted] { " " }শেয়ার করা প্রোজেক্ট সহ অন্যদের জানানো হয়, এবং তারা যে ফাইল পেয়েছে সেগুলো তাদের ট্র্যাশে যায়।
}
library-undo-import-confirm = ইম্পোর্ট পূর্বাবস্থায় ফেরান
library-undo-import-decline = ছবি রাখুন
library-remove-question = লাইব্রেরি থেকে { $count ->
    [one] { $count }টি ছবি
   *[other] { $count }টি ছবি
} সরাবেন?
library-remove-text = তাদের সম্পাদনা, রেটিং এবং কীওয়ার্ড মুছে ফেলা হয়। Lumenark বন্ধ করার পর্যন্ত আপনি এটি পূর্বাবস্থায় ফিরিয়ে আনতে পারেন। ফাইলগুলো ডিস্কে থাকে। শুধু এখানে ছবি লুকাতে, এর পরিবর্তে ফোল্ডার থেকে সরান।{ $note-kind ->
    [zero] { "" }
    [told] { " " }শেয়ার করা প্রোজেক্ট সহ অন্যদের জানানো হয়, এবং তাদের ফাইলও থাকে।
   *[told-and-deleted] { " " }শেয়ার করা প্রোজেক্ট সহ অন্যদের জানানো হয়, এবং তারা যে ফাইল পেয়েছে সেগুলো তাদের ট্র্যাশে যায়।
}
library-remove-confirm = লাইব্রেরি থেকে সরান
library-status-removed-from-library = লাইব্রেরি থেকে { $count ->
    [one] { $count }টি ছবি
   *[other] { $count }টি ছবি
} সরানো হয়েছে
library-error-save-edits = সম্পাদনা সংরক্ষণ করতে ব্যর্থ: { $technical-details }
library-trash-question = { $count ->
    [one] { $count }টি ছবি
   *[other] { $count }টি ছবি
} ট্র্যাশে সরাবেন?
library-trash-text = মূল ছবি, বিদ্যমান XMP সাইডকার (উভয় নামকরণ প্রথা), এবং তাদের সাইডকার সহ RAW+JPEG সঙ্গীদের OS ট্র্যাশ/রিসাইকেল বিনে সরানো হবে, স্থায়ীভাবে মুছে ফেলা হবে না। একটি ছবির সকল ফাইল সফলভাবে সরার পর, এর ক্যাটালগ এন্ট্রি, সম্পাদনা, রেটিং এবং কীওয়ার্ড সরানো হয়। অনির্বাচিত ভার্চুয়াল কপি সহ শেয়ার করা মূলগুলো এড়িয়ে যাওয়া হয়। যদি ইম্পোর্ট, নজরে রাখা ফোল্ডার, এক্সপোর্ট, সাইডকার লেখা বা ছবি লোড সক্রিয় থাকে, Lumenark আপনাকে অপেক্ষা করতে এবং আবার চেষ্টা করতে বলে। Lumenark এই কাজ পূর্বাবস্থায় ফিরিয়ে আনতে পারে না এবং লাইব্রেরির পূর্বাবস্থা/পুনরায় ইতিহাস মুছে ফেলে। যদি একটি ফাইল ব্যর্থ হয়, আগের ফাইলগুলো ইতিমধ্যে ট্র্যাশে থাকতে পারে; রিপোর্টে সেগুলো তালিকাভুক্ত হয়। OS-এর মাধ্যমে পুনরুদ্ধার করুন এবং পুনরায় ইম্পোর্ট করুন{ $note-kind ->
    [zero] { "" }
    [told] { " " }শেয়ার করা প্রোজেক্ট সহ অন্যদের জানানো হয়, এবং তাদের ফাইলও থাকে।
   *[told-and-deleted] { " " }শেয়ার করা প্রোজেক্ট সহ অন্যদের জানানো হয়, এবং তারা যে ফাইল পেয়েছে সেগুলো তাদের ট্র্যাশে যায়।
}
action-move-to-trash = ট্র্যাশে সরান
library-trash-warning = ⚠ ফাইল তাদের বর্তমান ফোল্ডার ছেড়ে যায়। এটি শুধু ক্যাটালগ থেকে সরানো থেকে আলাদা
library-error-trash-save-edits = ফাইল সরানো হয়নি কারণ সম্পাদনা সংরক্ষণ ব্যর্থ হয়েছে: { $technical-details }
library-error-files-not-moved-busy = ফাইল সরানো হয়নি: ইম্পোর্ট, নজরে রাখা ফোল্ডার, এক্সপোর্ট, সাইডকার লেখা এবং ছবি লোড শেষ হওয়া পর্যন্ত অপেক্ষা করুন, তারপর আবার চেষ্টা করুন
library-status-trash = { $removed-kind ->
    [zero] লাইব্রেরি থেকে কোনো ছবি সরানো হয়নি
   *[nonzero] { $removed ->
        [one] { $removed }টি ছবি
       *[other] { $removed }টি ছবি
    } ট্র্যাশে সরানো হয়েছে
}{ $failed-kind ->
    [zero] { " (" }{ $files }টি ফাইল{ ")" }
   *[nonzero] { "; " }{ $failed ->
        [one] { $failed }টি ছবি
       *[other] { $failed }টি ছবি
    } ব্যর্থ
}{ $details-kind ->
    [zero] { "" }
   *[nonzero] { ": " }{ $problem-kind ->
        [refresh-failed] ফাইল সরানো হয়েছে, কিন্তু লাইব্রেরি রিফ্রেশ ব্যর্থ হয়েছে: { $technical-details }
        [recheck-photo-failed] প্রক্রিয়াকরণের আগে ছবি পুনরায় পরীক্ষা করা যায়নি: { $technical-details }
        [changed-before-processing] প্রক্রিয়াকরণের আগে ক্যাটালগ বা ফাইল পরিবর্তিত হয়েছে। এর এন্ট্রি রাখা হয়েছে; ট্র্যাশ কাজ আবার চেষ্টা করুন
        [catalog-changed-during-move] ফাইল সরানোর সময় ক্যাটালগ পরিবর্তিত হয়েছে। এর এন্ট্রি রাখা হয়েছে; আর কোনো ফাইল সরানো হয়নি
        [recheck-catalog-failed] ফাইল সরানোর সময় ক্যাটালগ পুনরায় পরীক্ষা করা যায়নি: { $technical-details }। এর এন্ট্রি রাখা হয়েছে; আর কোনো ফাইল সরানো হয়নি
        [move-failed] { $problem-path } ট্র্যাশে সরানো যায়নি: { $technical-details }
        [catalog-changed-retry] ফাইল সরানোর সময় ক্যাটালগ পরিবর্তিত হয়েছে। এর এন্ট্রি রাখা হয়েছে; ট্র্যাশ কাজ আবার চেষ্টা করুন
        [catalog-remove-failed] ফাইল ট্র্যাশে সরানো হয়েছে, কিন্তু ক্যাটালগ এন্ট্রি সরানো ব্যর্থ হয়েছে: { $technical-details }
        [same-file-as-companion] মূল এবং এর সঙ্গী একই ফাইল
        [compare-companion-failed] মূল এবং এর সঙ্গী তুলনা করা যায়নি: { $technical-details }
        [inspect-sidecars-failed] { $problem-path }-এর সাইডকার পরীক্ষা করা যায়নি: { $technical-details }
        [sidecar-cataloged-as-photo] সাইডকার { $problem-path } ছবি { $problem-other } হিসেবেও ক্যাটালগ করা আছে
        [check-sidecar-cataloged-failed] সাইডকার { $problem-path } ক্যাটালগ করা আছে কিনা পরীক্ষা করা যায়নি: { $technical-details }
        [check-sidecar-ownership-failed] { $problem-path }-এর সাইডকার মালিকানা পরীক্ষা করা যায়নি: { $technical-details }
        [sidecar-shared] সাইডকার { $problem-path } { $problem-other } দ্বারাও ব্যবহৃত হয়; এটি শেয়ার করে এমন প্রতিটি ছবি নির্বাচন করুন
        [file-shared] { $problem-path } { $problem-other } দ্বারাও ব্যবহৃত হয় (ক্যাটালগ ID { $problem-catalog-id })। ট্র্যাশে সরানোর আগে প্রতিটি ভার্চুয়াল কপি এবং রেফারেন্স নির্বাচন করুন
        [not-regular-file] { $problem-path } একটি নিয়মিত ফাইল নয়
        [file-missing] { $problem-path } অনুপস্থিত
        [file-inaccessible] { $problem-path } অ্যাক্সেস করা যাচ্ছে না: { $technical-details }
        [check-shared-failed] { $problem-path } শেয়ার করা কিনা পরীক্ষা করা যায়নি: { $technical-details }
        [duplicate-path-in-plan] { $problem-path }-এর মুছে ফেলার পরিকল্পনায় একের বেশি পথ আছে; প্রভাবিত ইউনিটগুলোর জন্য কোনো ফাইল সরানো হয়নি
        [same-file-check-failed] { $problem-path } এবং { $problem-other } একই ফাইল কিনা পরীক্ষা করা যায়নি: { $technical-details }; প্রভাবিত ইউনিটগুলোর জন্য কোনো ফাইল সরানো হয়নি
       *[raw] { $technical-details }
    }
}
library-trash-report-title = ⚠ ট্র্যাশ কাজের জন্য মনোযোগ প্রয়োজন
library-trash-report-text = ব্যর্থ ছবিগুলো লাইব্রেরিতে থাকে। ইতিমধ্যে সরানো ফাইলগুলো OS ট্র্যাশে আছে এবং Lumenark দ্বারা পিছিয়ে নেওয়া যায় না
library-trash-failure = { $path }{ "\\\u000A" }প্রযুক্তিগত বিবরণ: { $problem-kind ->
    [refresh-failed] ফাইল সরানো হয়েছে, কিন্তু লাইব্রেরি রিফ্রেশ ব্যর্থ হয়েছে: { $technical-details }
    [recheck-photo-failed] প্রক্রিয়াকরণের আগে ছবি পুনরায় পরীক্ষা করা যায়নি: { $technical-details }
    [changed-before-processing] প্রক্রিয়াকরণের আগে ক্যাটালগ বা ফাইল পরিবর্তিত হয়েছে। এর এন্ট্রি রাখা হয়েছে; ট্র্যাশ কাজ আবার চেষ্টা করুন
    [catalog-changed-during-move] ফাইল সরানোর সময় ক্যাটালগ পরিবর্তিত হয়েছে। এর এন্ট্রি রাখা হয়েছে; আর কোনো ফাইল সরানো হয়নি
    [recheck-catalog-failed] ফাইল সরানোর সময় ক্যাটালগ পুনরায় পরীক্ষা করা যায়নি: { $technical-details }। এর এন্ট্রি রাখা হয়েছে; আর কোনো ফাইল সরানো হয়নি
    [move-failed] { $problem-path } ট্র্যাশে সরানো যায়নি: { $technical-details }
    [catalog-changed-retry] ফাইল সরানোর সময় ক্যাটালগ পরিবর্তিত হয়েছে। এর এন্ট্রি রাখা হয়েছে; ট্র্যাশ কাজ আবার চেষ্টা করুন
    [catalog-remove-failed] ফাইল ট্র্যাশে সরানো হয়েছে, কিন্তু ক্যাটালগ এন্ট্রি সরানো ব্যর্থ হয়েছে: { $technical-details }
    [same-file-as-companion] মূল এবং এর সঙ্গী একই ফাইল
    [compare-companion-failed] মূল এবং এর সঙ্গী তুলনা করা যায়নি: { $technical-details }
    [inspect-sidecars-failed] { $problem-path }-এর সাইডকার পরীক্ষা করা যায়নি: { $technical-details }
    [sidecar-cataloged-as-photo] সাইডকার { $problem-path } ছবি { $problem-other } হিসেবেও ক্যাটালগ করা আছে
    [check-sidecar-cataloged-failed] সাইডকার { $problem-path } ক্যাটালগ করা আছে কিনা পরীক্ষা করা যায়নি: { $technical-details }
    [check-sidecar-ownership-failed] { $problem-path }-এর সাইডকার মালিকানা পরীক্ষা করা যায়নি: { $technical-details }
    [sidecar-shared] সাইডকার { $problem-path } { $problem-other } দ্বারাও ব্যবহৃত হয়; এটি শেয়ার করে এমন প্রতিটি ছবি নির্বাচন করুন
    [file-shared] { $problem-path } { $problem-other } দ্বারাও ব্যবহৃত হয় (ক্যাটালগ ID { $problem-catalog-id })। ট্র্যাশে সরানোর আগে প্রতিটি ভার্চুয়াল কপি এবং রেফারেন্স নির্বাচন করুন
    [not-regular-file] { $problem-path } একটি নিয়মিত ফাইল নয়
    [file-missing] { $problem-path } অনুপস্থিত
    [file-inaccessible] { $problem-path } অ্যাক্সেস করা যাচ্ছে না: { $technical-details }
    [check-shared-failed] { $problem-path } শেয়ার করা কিনা পরীক্ষা করা যায়নি: { $technical-details }
    [duplicate-path-in-plan] { $problem-path }-এর মুছে ফেলার পরিকল্পনায় একের বেশি পথ আছে; প্রভাবিত ইউনিটগুলোর জন্য কোনো ফাইল সরানো হয়নি
    [same-file-check-failed] { $problem-path } এবং { $problem-other } একই ফাইল কিনা পরীক্ষা করা যায়নি: { $technical-details }; প্রভাবিত ইউনিটগুলোর জন্য কোনো ফাইল সরানো হয়নি
   *[raw] { $technical-details }
}{ $moved-kind ->
    [zero] { "" }
   *[nonzero] { "\\\u000A" }ইতিমধ্যে ট্র্যাশে সরানো হয়েছে:{ $moved }
}
library-trash-see-report = রিপোর্ট দেখুন
# problem-kind is a stable TrashProblem key; problem-path, problem-other, and
# problem-catalog-id are raw payloads; technical-details is the raw OS or
# service diagnostic. The "Technical details: " prefix matches the previous
# TechnicalDetails wrapper used at the refresh-error display site.
trash-problem-text = প্রযুক্তিগত বিবরণ: { $problem-kind ->
    [refresh-failed] ফাইল সরানো হয়েছে, কিন্তু লাইব্রেরি রিফ্রেশ ব্যর্থ হয়েছে: { $technical-details }
    [recheck-photo-failed] প্রক্রিয়াকরণের আগে ছবি পুনরায় পরীক্ষা করা যায়নি: { $technical-details }
    [changed-before-processing] প্রক্রিয়াকরণের আগে ক্যাটালগ বা ফাইল পরিবর্তিত হয়েছে। এর এন্ট্রি রাখা হয়েছে; ট্র্যাশ কাজ আবার চেষ্টা করুন
    [catalog-changed-during-move] ফাইল সরানোর সময় ক্যাটালগ পরিবর্তিত হয়েছে। এর এন্ট্রি রাখা হয়েছে; আর কোনো ফাইল সরানো হয়নি
    [recheck-catalog-failed] ফাইল সরানোর সময় ক্যাটালগ পুনরায় পরীক্ষা করা যায়নি: { $technical-details }। এর এন্ট্রি রাখা হয়েছে; আর কোনো ফাইল সরানো হয়নি
    [move-failed] { $problem-path } ট্র্যাশে সরানো যায়নি: { $technical-details }
    [catalog-changed-retry] ফাইল সরানোর সময় ক্যাটালগ পরিবর্তিত হয়েছে। এর এন্ট্রি রাখা হয়েছে; ট্র্যাশ কাজ আবার চেষ্টা করুন
    [catalog-remove-failed] ফাইল ট্র্যাশে সরানো হয়েছে, কিন্তু ক্যাটালগ এন্ট্রি সরানো ব্যর্থ হয়েছে: { $technical-details }
    [same-file-as-companion] মূল এবং এর সঙ্গী একই ফাইল
    [compare-companion-failed] মূল এবং এর সঙ্গী তুলনা করা যায়নি: { $technical-details }
    [inspect-sidecars-failed] { $problem-path }-এর সাইডকার পরীক্ষা করা যায়নি: { $technical-details }
    [sidecar-cataloged-as-photo] সাইডকার { $problem-path } ছবি { $problem-other } হিসেবেও ক্যাটালগ করা আছে
    [check-sidecar-cataloged-failed] সাইডকার { $problem-path } ক্যাটালগ করা আছে কিনা পরীক্ষা করা যায়নি: { $technical-details }
    [check-sidecar-ownership-failed] { $problem-path }-এর সাইডকার মালিকানা পরীক্ষা করা যায়নি: { $technical-details }
    [sidecar-shared] সাইডকার { $problem-path } { $problem-other } দ্বারাও ব্যবহৃত হয়; এটি শেয়ার করে এমন প্রতিটি ছবি নির্বাচন করুন
    [file-shared] { $problem-path } { $problem-other } দ্বারাও ব্যবহৃত হয় (ক্যাটালগ ID { $problem-catalog-id })। ট্র্যাশে সরানোর আগে প্রতিটি ভার্চুয়াল কপি এবং রেফারেন্স নির্বাচন করুন
    [not-regular-file] { $problem-path } একটি নিয়মিত ফাইল নয়
    [file-missing] { $problem-path } অনুপস্থিত
    [file-inaccessible] { $problem-path } অ্যাক্সেস করা যাচ্ছে না: { $technical-details }
    [check-shared-failed] { $problem-path } শেয়ার করা কিনা পরীক্ষা করা যায়নি: { $technical-details }
    [duplicate-path-in-plan] { $problem-path }-এর মুছে ফেলার পরিকল্পনায় একের বেশি পথ আছে; প্রভাবিত ইউনিটগুলোর জন্য কোনো ফাইল সরানো হয়নি
    [same-file-check-failed] { $problem-path } এবং { $problem-other } একই ফাইল কিনা পরীক্ষা করা যায়নি: { $technical-details }; প্রভাবিত ইউনিটগুলোর জন্য কোনো ফাইল সরানো হয়নি
   *[raw] { $technical-details }
}

# Library sidecar writing and re-import. Paths, property names, values, and
# reasons are raw. The *-kind arguments are "zero" or "nonzero".
library-save-sidecars = সাইডকারে সম্পাদনা ও মেটাডেটা সংরক্ষণ
library-save-sidecars-hint = প্রতিটি ছবির পাশে একটি XMP ফাইল তৈরি বা আপডেট করে। অন্যান্য অ্যাপ্লিকেশন থেকে রেটিং, কীওয়ার্ড, শিরোনাম এবং আরও অনেক কিছু পড়তে পারে। সম্পাদনা অন্তর্ভুক্ত, কিন্তু শুধু Lumenark সেগুলো বোঝে
library-reimport-sidecars = সাইডকার থেকে মেটাডেটা পুনরায় ইম্পোর্ট…
library-error-find-sidecar-changes = সাইডকারের জন্য পরিবর্তন খুঁজতে ব্যর্থ: { $technical-details }
library-error-write-sidecars = সাইডকার লিখতে ব্যর্থ: { $technical-details }
library-status-sidecars-not-written = { $count ->
    [one] { $count }টি সাইডকার লেখা হয়নি, সেটিংস দেখুন
   *[other] { $count }টি সাইডকার লেখা হয়নি, সেটিংস দেখুন
}{ $details-kind ->
    [zero] { "" }
   *[nonzero] { ": " }{ $technical-details }
}
library-status-sidecars-unread = { $count ->
    [one] { $count }টি সাইডকার অন্যান্য মেটাডেটা সহ ওভাররাইট করা হয়নি, সেটিংস দেখুন
   *[other] { $count }টি সাইডকার অন্যান্য মেটাডেটা সহ ওভাররাইট করা হয়নি, সেটিংস দেখুন
}
library-error-sidecars-save-edits = সাইডকার সংরক্ষিত হয়নি, কারণ সম্পাদনা সংরক্ষণ ব্যর্থ হয়েছে: { $technical-details }
library-status-saving-sidecars = সাইডকার সংরক্ষণ করা হচ্ছে…
library-error-save-sidecars = সাইডকার সংরক্ষণ করতে ব্যর্থ: { $technical-details }
library-status-sidecars-saved = সাইডকার: { $saved } সংরক্ষিত{ $empty-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $empty } সংরক্ষণ করার কিছু নেই
}{ $copies-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $copies } সংরক্ষিত নয়, কারণ ভার্চুয়াল কপির সাইডকার নেই
}{ $unread-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $unread } অন্যান্য মেটাডেটা সহ ওভাররাইট করা হয়নি
}{ $failed-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $failed } ব্যর্থ
}{ $details-kind ->
    [zero] { "" }
   *[nonzero] { ": " }{ $technical-details }
}
library-overwrite-question = { $count ->
    [one] { $count }টি ছবি
   *[other] { $count }টি ছবি
}-এর সাইডকার ওভাররাইট করবেন?
library-overwrite-text = এই ফাইলগুলোতে রেটিং, কীওয়ার্ড, শিরোনাম বা সম্পাদনা আছে যা লাইব্রেরিতে নেই। ফাইল ওভাররাইট করলে সেই স্ট্যান্ডার্ড মানগুলো হারিয়ে যেতে পারে। সেগুলো রাখতে, বাতিল করুন এবং আগে মেটাডেটা পুনরায় ইম্পোর্ট করুন। অন্যান্য অ্যাপ্লিকেশনের সম্পাদনা ফাইলেই থাকে। অজানা বা নতুন মন্তব্য এখনও ওভাররাইট ব্লক করে; থ্রেড মার্জ করার জন্য সেগুলো স্পষ্টভাবে পুনরায় ইম্পোর্ট করুন।
action-overwrite = ওভাররাইট
library-error-overwrite-sidecars = সাইডকার ওভাররাইট করতে ব্যর্থ: { $technical-details }
library-overwrite-sidecars-question = সাইডকার ওভাররাইট করবেন?
library-overwrite-sidecars-text = রেটিং, কীওয়ার্ড, শিরোনাম এবং অন্যান্য স্ট্যান্ডার্ড মান যা শুধু এই ফাইলগুলোতে আছে তা হারিয়ে যেতে পারে। অন্যান্য অ্যাপ্লিকেশনের সম্পাদনা ফাইলেই থাকে। অজানা বা নতুন মন্তব্য এখনও ওভাররাইট ব্লক করে এবং থ্রেড মার্জ করার জন্য স্পষ্ট পুনরায় ইম্পোর্ট প্রয়োজন।
library-reimport-question = সাইডকার থেকে মেটাডেটা পুনরায় ইম্পোর্ট করবেন?
library-reimport-text = লাইব্রেরির স্ট্যান্ডার্ড মেটাডেটা, যেমন রেটিং এবং কীওয়ার্ড, XMP সাইডকারেরগুলো দিয়ে প্রতিস্থাপিত হয়। এটি পূর্বাবস্থায় ফেরানো যায় না। সম্পাদনা শুধু তখনই প্রতিস্থাপিত হয় যদি Lumenark সেগুলো লিখে থাকে, এবং ইতিহাসে থাকে। মন্তব্য স্থিতিশীল ID এবং রিভিশন দ্বারা মার্জ করা হয়, প্রতিস্থাপিত নয়; অপাঠ্য মন্তব্য খাম রিপোর্ট করা হয় এবং আংশিকভাবে ইম্পোর্ট করা হয় না।
action-reimport = পুনরায় ইম্পোর্ট
library-reimport-preview-question = { $count ->
    [one] { $count }টি ছবি
   *[other] { $count }টি ছবি
} পুনরায় ইম্পোর্ট করবেন?
library-reimport-preview-text = স্ট্যান্ডার্ড এবং কাস্টম মেটাডেটা এই পুনরায় ইম্পোর্ট দ্বারা প্রতিস্থাপিত হয়। মন্তব্য স্থিতিশীল ID এবং রিভিশন দ্বারা মার্জ করা হয়, তাই যেকোনও পাশের অনন্য এন্ট্রি টিকে থাকে; একটি অপাঠ্য খাম তার এন্ট্রি আংশিকভাবে ইম্পোর্ট না করেই রিপোর্ট করা হয়। বিদেশী ডেভেলপ ম্যাপিং এবং সকল সামঞ্জস্য সমস্যা পর্যালোচনা করুন। নিশ্চিত বিদেশী ম্যাপিং শুধু তাদের সংশ্লিষ্ট গ্লোবাল নিয়ন্ত্রণ পরিবর্তন করে; অসম্পর্কিত ডেভেলপ সম্পাদনা এবং বিদেশী XMP সংরক্ষিত থাকে।
library-error-preview-reimport = পুনরায় ইম্পোর্টের প্রিভিউ করতে ব্যর্থ: { $technical-details }
library-error-reimport = মেটাডেটা পুনরায় ইম্পোর্ট করতে ব্যর্থ: { $technical-details }
library-status-reimport = মেটাডেটা: { $replaced } পুনরায় ইম্পোর্ট করা হয়েছে{ $without-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $without } সাইডকার ছাড়া
}{ $orphaned-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $orphaned } সম্পাদনা ছাড়া, যা একটি সরানো কপির
}{ $developed-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $developed } বিদেশী ডেভেলপ ম্যাপিং
}{ $comments-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $comments } মন্তব্য সহ ইম্পোর্ট করা হয়নি
}{ $failed-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $failed } ব্যর্থ
}{ $details-kind ->
    [zero] { "" }
   *[nonzero] { ": " }{ $technical-details }
}
library-sidecar-native-graph = স্থানীয় Lumenark গ্রাফ বিদেশী সেটিংসের উপর অগ্রাধিকার পায়।
library-sidecar-custom-metadata = কাস্টম মেটাডেটা
library-sidecar-custom-metadata-issue = { $field }: { $kind ->
    [invalid-envelope] অবৈধ কাস্টম-মেটাডেটা খাম
    [unsupported-version] অসমর্থিত কাস্টম-মেটাডেটা সংস্করণ
    [invalid-definition] অবৈধ কাস্টম-ফিল্ড সংজ্ঞা
    [unsupported-definition] অসমর্থিত কাস্টম-ফিল্ড সংজ্ঞা
    [definition-conflict] সাংঘর্ষিক কাস্টম-ফিল্ড সংজ্ঞা
    [duplicate-field] নকল কাস্টম ফিল্ড
   *[invalid-value] অবৈধ কাস্টম-ফিল্ড মান
}
library-sidecar-comments-not-imported = মন্তব্য ইম্পোর্ট করা হয়নি: { $reason }
library-sidecar-assumed-process = অনুমান করা Process 2012
library-sidecar-unknown-process = অজানা
library-sidecar-mapping-summary = { $source } — ম্যাপিং v{ $mapping-version }, প্রসেস { $process }। প্যারামিটার ম্যাপিং পিক্সেল-অভিন্নতার নিশ্চয়তা নয়।
library-sidecar-not-read = সাইডকার পড়া হয়নি
library-sidecar-settings-text = ছবির পাশে XMP সাইডকার লিখুন
library-sidecar-settings-hint = অন্যান্য অ্যাপ্লিকেশন সেগুলো থেকে রেটিং, কীওয়ার্ড, শিরোনাম এবং আরও অনেক কিছু পড়তে পারে। সম্পাদনা অন্তর্ভুক্ত, কিন্তু শুধু Lumenark সেগুলো বোঝে। এটি লাইব্রেরিতে ইতিমধ্যে থাকা ছবির জন্যও ফাইল তৈরি করে।
library-sidecar-naming = নতুন ফাইলের নাম
library-sidecar-naming-with-extension = photo.cr3.xmp (darktable, digiKam)
library-sidecar-naming-without-extension = photo.xmp (Lightroom, Capture One)
library-sidecar-writing = সাইডকার লেখা হচ্ছে…
library-sidecar-missing-photos = { $count ->
    [one] { $count }টি ছবি পাওয়া যায়নি। সাইডকার লিখতে তাদের ড্রাইভ সংযুক্ত করুন।
   *[other] { $count }টি ছবি পাওয়া যায়নি। সাইডকার লিখতে তাদের ড্রাইভ সংযুক্ত করুন।
}
library-sidecar-not-written = লেখা হয়নি
library-sidecar-unread-title = লাইব্রেরিতে নেই এমন মেটাডেটা রয়েছে
library-sidecar-unread-hint = এটি রাখতে, লাইব্রেরিতে ছবিগুলো নির্বাচন করুন এবং তাদের মেটাডেটা পুনরায় ইম্পোর্ট করুন।
action-try-again = আবার চেষ্টা করুন
library-sidecar-overwrite = ওভাররাইট…

# Library gallery feedback. Author and gallery names are user content.
library-feedback-new = গ্যালারি থেকে নতুন প্রতিক্রিয়া: { $count ->
    [one] { $count }টি ছবি
   *[other] { $count }টি ছবি
}
library-error-feedback-ask = গ্যালারির প্রতিক্রিয়া জিজ্ঞাসা করতে ব্যর্থ: { $technical-details }
library-error-feedback-store = একটি পরিবর্তন সংরক্ষণ করতে ব্যর্থ: { $technical-details }
library-status-feedback-hidden = দর্শনার্থীরা এটি আর দেখতে পায় না
library-status-feedback-shown = দর্শনার্থীরা এটি আবার দেখতে পায়
library-error-feedback-change-visible = দর্শনার্থীরা কী দেখে তা পরিবর্তন করতে ব্যর্থ: { $technical-details }
library-error-feedback-change-visible-not-found = দর্শনার্থীরা কী দেখে তা পরিবর্তন করতে ব্যর্থ: Hub এটি করতে পারেনি: Hub এটি চেনে না
library-status-feedback-one-new = আপনার গ্যালারিতে একটি নতুন মন্তব্য বা রেটিং
library-status-feedback-new = আপনার গ্যালারিতে { $count }টি নতুন মন্তব্য বা রেটিং
library-error-feedback-store-gallery = একটি গ্যালারির প্রতিক্রিয়া সংরক্ষণ করতে ব্যর্থ: { $technical-details }
library-error-feedback-read = গ্যালারির প্রতিক্রিয়া পড়তে ব্যর্থ: { $technical-details }
library-error-feedback-store-seen = আপনি যা দেখেছেন তা সংরক্ষণ করতে ব্যর্থ: { $technical-details }
library-status-feedback-busy = Lumenark Hub-কে জিজ্ঞাসা করছে। একটু পরে আবার চেষ্টা করুন
library-status-feedback-connect-hub = আগে Hub-এ সংযোগ করুন, সহযোগিতা পৃষ্ঠার সেটিংসে
library-feedback-from-galleries = গ্যালারি থেকে
library-feedback-average = ★ { $count } দর্শনার্থীর থেকে { $average }
action-use = ব্যবহার
library-feedback-use-hint = নিজেই ছবিটিকে একই দিন
library-feedback-used-hint = ছবিটিতে আপনার থেকে একই আছে
library-feedback-visitor = দর্শনার্থী
library-feedback-author-hint = “{ $author }”, গ্যালারি “{ $gallery }”-এর একজন দর্শনার্থী, { $time }
library-feedback-new-badge = নতুন
library-feedback-gallery = গ্যালারি “{ $gallery }”
library-feedback-hidden = লুকানো
action-show-again = আবার দেখান
library-feedback-show-again-hint = গ্যালারির সকল দর্শনার্থী এটি আবার দেখতে পায়
action-hide = লুকান
library-feedback-hide-hint = গ্যালারির কোনো দর্শনার্থী এটি আর দেখতে পায় না

# Library shared projects. Project, member, and author names are user content;
# { $problem } and { $reason } are raw service diagnostics. { $rights } is a
# stable app-side key; the *-kind arguments are stable app-side keys.
library-status-shared-no-access = আপনার “{ $name }”-এ আর অ্যাক্সেস নেই। আপনি এটি মুছে ফেলা পর্যন্ত এটি এই কম্পিউটারে থাকে
library-status-received-changes = “{ $name }”-এ { $count ->
    [one] { $count }টি ছবি
   *[other] { $count }টি ছবি
}-এর পরিবর্তন পাওয়া গেছে
library-status-removed-for-everyone = কেউ সবার জন্য { $count ->
    [one] { $count }টি ছবি
   *[other] { $count }টি ছবি
} সরিয়েছে। ফাইলগুলো ট্র্যাশে আছে
library-error-read-shared-projects = শেয়ার করা প্রোজেক্ট পড়তে ব্যর্থ: { $technical-details }
library-error-shared-not-synced = শেয়ার করা প্রোজেক্ট সিঙ্ক হয়নি: { $technical-details }
library-shared-removed-by = { $by } শেয়ার করা প্রোজেক্ট থেকে এই ছবি সরিয়েছে
library-shared-removed-note = এটি এখনও এই কম্পিউটারে আছে। আপনি এটি দিয়ে যা করেন তা অন্যদের পাঠানো হয় না।
library-shared-removed-hint = এর শেয়ার করা সম্পাদনা, রেটিং এবং বিবরণ রিসেট করা হয়েছে
library-shared-bring-back = সম্পাদনা ফিরিয়ে আনুন
library-shared-remove-here = এখানেও সরান…
library-shared-newer-edits = কেউ Lumenark-এর নতুন সংস্করণ দিয়ে এই ছবি সম্পাদনা করেছে। এটি দেখতে Lumenark আপডেট করুন। ততক্ষণ পর্যন্ত, আপনার সম্পাদনা এই কম্পিউটারে থাকে।
library-error-bring-edits-back = সম্পাদনা ফিরিয়ে আনতে ব্যর্থ: { $technical-details }
library-status-edits-back = সম্পাদনা ফিরে এসেছে। আপনি ইতিহাসে সেগুলো পূর্বাবস্থায় ফিরিয়ে আনতে পারেন
library-shared-limits-view = আপনি শেয়ার করা প্রোজেক্টের এই ছবি শুধু দেখতে পারেন। সম্পাদনা করতে, একটি ভার্চুয়াল কপি তৈরি করুন, যা অন্যরা দেখতে পায় না, বা প্রোজেক্টের মালিকের কাছে অনুমতি চান।
library-shared-limits-comment = আপনি শেয়ার করা প্রোজেক্টের এই ছবিতে মন্তব্য করতে এবং রেট করতে পারেন। সম্পাদনা করতে, একটি ভার্চুয়াল কপি তৈরি করুন, যা অন্যরা দেখতে পায় না, বা প্রোজেক্টের মালিকের কাছে অনুমতি চান।
library-note-for-others-delete =   শেয়ার করা প্রোজেক্ট সহ অন্যদের জানানো হয়, এবং তারা যে ফাইল পেয়েছে সেগুলো তাদের ট্র্যাশে যায়।
library-note-for-others-keep =   শেয়ার করা প্রোজেক্ট সহ অন্যদের জানানো হয়, এবং তাদের ফাইলও থাকে।
library-error-retry-sync = আবার চেষ্টা করতে ব্যর্থ: { $technical-details }
library-sign-synced = শেয়ার করা, সিঙ্ক করা
library-sign-busy = শেয়ার করা, সিঙ্ক হচ্ছে
library-sign-off = শেয়ার করা, অফলাইন
library-sign-attention = শেয়ার করা, মনোযোগ প্রয়োজন
library-sign-ended = আপনার এই প্রোজেক্টে আর অ্যাক্সেস নেই। আপনি এটি মুছে ফেলা পর্যন্ত এটি এই কম্পিউটারে থাকে
library-sign-conflict-one = আপনি এবং অন্য কেউ একই মান পরিবর্তন করেছেন। সিদ্ধান্ত নিতে ক্লিক করুন
library-sign-conflicts = আপনি এবং অন্যরা একই { $count }টি মান পরিবর্তন করেছেন। সিদ্ধান্ত নিতে ক্লিক করুন
library-sign-refused = { $count ->
    [one] Hub { $count }টি পরিবর্তন গ্রহণ করেনি
   *[other] Hub { $count }টি পরিবর্তন গ্রহণ করেনি
}
library-sign-too-new = কেউ Lumenark-এর নতুন সংস্করণ দিয়ে ছবি সম্পাদনা করেছে। সেগুলো দেখতে এটি আপডেট করুন
library-sign-hub-off = Lumenark Hub বন্ধ, বা এই প্রোজেক্টটি অন্য একটিতে আছে{ $waiting-kind ->
    [zero] { "" }
    [one] { ". একটি ছবি বা ফোল্ডার পাঠানোর জন্য অপেক্ষা করছে" }
   *[many] { ". " }{ $waiting }টি ছবি বা ফোল্ডার পাঠানোর জন্য অপেক্ষা করছে
}
library-sign-problem = { $problem }{ $waiting-kind ->
    [zero] { "" }
    [one] { ". একটি ছবি বা ফোল্ডার পাঠানোর জন্য অপেক্ষা করছে" }
   *[many] { ". " }{ $waiting }টি ছবি বা ফোল্ডার পাঠানোর জন্য অপেক্ষা করছে
}
library-sign-trash-problem = কেউ সবার জন্য ছবি সরিয়েছে, কিন্তু { $problem-kind ->
    [refresh-failed] ফাইল সরানো হয়েছে, কিন্তু লাইব্রেরি রিফ্রেশ ব্যর্থ হয়েছে: { $technical-details }
    [recheck-photo-failed] প্রক্রিয়াকরণের আগে ছবি পুনরায় পরীক্ষা করা যায়নি: { $technical-details }
    [changed-before-processing] প্রক্রিয়াকরণের আগে ক্যাটালগ বা ফাইল পরিবর্তিত হয়েছে। এর এন্ট্রি রাখা হয়েছে; ট্র্যাশ কাজ আবার চেষ্টা করুন
    [catalog-changed-during-move] ফাইল সরানোর সময় ক্যাটালগ পরিবর্তিত হয়েছে। এর এন্ট্রি রাখা হয়েছে; আর কোনো ফাইল সরানো হয়নি
    [recheck-catalog-failed] ফাইল সরানোর সময় ক্যাটালগ পুনরায় পরীক্ষা করা যায়নি: { $technical-details }। এর এন্ট্রি রাখা হয়েছে; আর কোনো ফাইল সরানো হয়নি
    [move-failed] { $problem-path } ট্র্যাশে সরানো যায়নি: { $technical-details }
    [catalog-changed-retry] ফাইল সরানোর সময় ক্যাটালগ পরিবর্তিত হয়েছে। এর এন্ট্রি রাখা হয়েছে; ট্র্যাশ কাজ আবার চেষ্টা করুন
    [catalog-remove-failed] ফাইল ট্র্যাশে সরানো হয়েছে, কিন্তু ক্যাটালগ এন্ট্রি সরানো ব্যর্থ হয়েছে: { $technical-details }
    [same-file-as-companion] মূল এবং এর সঙ্গী একই ফাইল
    [compare-companion-failed] মূল এবং এর সঙ্গী তুলনা করা যায়নি: { $technical-details }
    [inspect-sidecars-failed] { $problem-path }-এর সাইডকার পরীক্ষা করা যায়নি: { $technical-details }
    [sidecar-cataloged-as-photo] সাইডকার { $problem-path } ছবি { $problem-other } হিসেবেও ক্যাটালগ করা আছে
    [check-sidecar-cataloged-failed] সাইডকার { $problem-path } ক্যাটালগ করা আছে কিনা পরীক্ষা করা যায়নি: { $technical-details }
    [check-sidecar-ownership-failed] { $problem-path }-এর সাইডকার মালিকানা পরীক্ষা করা যায়নি: { $technical-details }
    [sidecar-shared] সাইডকার { $problem-path } { $problem-other } দ্বারাও ব্যবহৃত হয়; এটি শেয়ার করে এমন প্রতিটি ছবি নির্বাচন করুন
    [file-shared] { $problem-path } { $problem-other } দ্বারাও ব্যবহৃত হয় (ক্যাটালগ ID { $problem-catalog-id })। ট্র্যাশে সরানোর আগে প্রতিটি ভার্চুয়াল কপি এবং রেফারেন্স নির্বাচন করুন
    [not-regular-file] { $problem-path } একটি নিয়মিত ফাইল নয়
    [file-missing] { $problem-path } অনুপস্থিত
    [file-inaccessible] { $problem-path } অ্যাক্সেস করা যাচ্ছে না: { $technical-details }
    [check-shared-failed] { $problem-path } শেয়ার করা কিনা পরীক্ষা করা যায়নি: { $technical-details }
    [duplicate-path-in-plan] { $problem-path }-এর মুছে ফেলার পরিকল্পনায় একের বেশি পথ আছে; প্রভাবিত ইউনিটগুলোর জন্য কোনো ফাইল সরানো হয়নি
    [same-file-check-failed] { $problem-path } এবং { $problem-other } একই ফাইল কিনা পরীক্ষা করা যায়নি: { $technical-details }; প্রভাবিত ইউনিটগুলোর জন্য কোনো ফাইল সরানো হয়নি
   *[raw] { $technical-details }
}
library-sign-waiting-files = শেয়ার করা। অন্য কম্পিউটার থেকে { $count ->
    [one] { $count }টি ছবি
   *[other] { $count }টি ছবি
}-এর ফাইলের জন্য অপেক্ষা করছে
library-sign-synced-time = শেয়ার করা। সব কিছু সিঙ্ক করা{ $time-kind ->
    [zero] { "" }
   *[nonzero] { ", সর্বশেষ " }{ $time }
}
library-sign-syncing = শেয়ার করা। সিঙ্ক হচ্ছে{ $waiting-kind ->
    [zero] { "" }
    [one] { ". একটি ছবি বা ফোল্ডার পাঠানোর জন্য অপেক্ষা করছে" }
   *[many] { ". " }{ $waiting }টি ছবি বা ফোল্ডার পাঠানোর জন্য অপেক্ষা করছে
}

# Library awaited-photo previews.
library-awaited-video-short = এই কম্পিউটারে নেই
library-awaited-video-long = এই ভিডিওটি অন্য কম্পিউটারে আছে। এই প্রোজেক্টে শুধু ছবির প্রিভিউ শেয়ার করা হয়
library-awaited-no-file-short = ফাইল এখনও এখানে নেই
library-awaited-no-file-long = ফাইলটি অন্য কম্পিউটারে আছে। সেখানে Lumenark খোলা হলে এটি আসে
library-awaited-outdated-short = নতুন প্রিভিউর জন্য অপেক্ষা করছে
library-awaited-outdated-long = প্রিভিউ তৈরি করার পর কেউ এই ছবি সম্পাদনা করেছে। মূল সহ কম্পিউটারে Lumenark খোলা হলে একটি নতুন আসে
library-awaited-preview-short = প্রিভিউ
library-awaited-preview-original-long = মূলটি পথে আছে। এটি এখানে এলে আপনি ছবি সম্পাদনা করতে পারবেন
library-awaited-preview-only-long = এই প্রোজেক্টে শুধু প্রিভিউ শেয়ার করা হয়। আপনি ছবিটি রেট এবং বর্ণনা করতে পারেন, কিন্তু সম্পাদনা করতে পারবেন না

# Library shared-projects window. { $rights } and { $field } are stable
# app-side keys.
library-rights-name = { $rights ->
    [owner] আপনার
    [edit] আপনি সম্পাদনা করতে পারেন
    [comment-and-rate] আপনি মন্তব্য ও রেট করতে পারেন
   *[view] আপনি দেখতে পারেন
}
library-connect-hub = আগে Hub-এ সংযোগ করুন, সহযোগিতা পৃষ্ঠার সেটিংসে
library-connect-hub-page = আগে Hub-এ সংযোগ করুন, সহযোগিতা পৃষ্ঠার সেটিংসে।
library-shared-projects-title = শেয়ার করা প্রোজেক্ট
library-shared-on-this-computer = এই কম্পিউটারে
library-shared-none-can-share = কিছুই না। একটি প্রোজেক্ট শেয়ার করতে, এর মেনুতে “Share…” বেছে নিন।
library-shared-none-cannot-share = কিছুই না। একটি প্রোজেক্টে অংশ নিতে, একটি আমন্ত্রণের কোড লিখুন।
library-waiting-for-hub = Hub-এর জন্য অপেক্ষা করছে…
library-shared-too-large = { $count ->
    [one] { $count }টি ছবি
   *[other] { $count }টি ছবি
} পাঠানো যাবে না, কারণ Hub এই আকারের ফাইল নেয় না
library-shared-show-photos = ছবি দেখান
library-shared-decide = সিদ্ধান্ত নিন…
library-shared-delete-received = প্রাপ্ত ফাইল মুছুন…
library-shared-keep-normal = সাধারণ প্রোজেক্ট হিসেবে রাখুন…
library-shared-keep-only-here = শুধু এখানে রাখুন
library-shared-keep-only-here-hint = Hub যে পরিবর্তন গ্রহণ করেনি সেগুলো পাঠাবেন না। অন্যরা সেগুলো দেখতে পায় না
library-shared-only-in-hub = শুধু Hub-এ
library-shared-none-other = কিছুই না। অন্য কম্পিউটারে আপনি যে প্রোজেক্ট শেয়ার বা যোগ দেন সেগুলো এখানে দেখা যায়।
library-shared-add-to-computer = এই কম্পিউটারে যোগ করুন
library-shared-join-with-code = একটি কোড দিয়ে যোগ দিন
library-shared-code-hint = একটি আমন্ত্রণের কোড
library-shared-join = যোগ দিন
library-share-question = “{ $name }” শেয়ার করবেন?
library-share-question-text = { $count ->
    [one] { $count }টি ছবি
   *[other] { $count }টি ছবি
} তাদের সম্পাদনা, রেটিং, কীওয়ার্ড, বিবরণ, অবস্থান এবং মন্তব্য সহ { $server }-এ পাঠানো হয়, এবং পরের পরিবর্তনও। এই Hub যিনি চালান তিনি সেগুলো দেখতে পারেন।
library-share-send-originals = মূল ফাইল পাঠান
library-share-originals-hint = অন্যরা ছবি সম্পাদনা করতে পারে, এবং সব সম্পাদনা সাথে সাথে দেখতে পায়।
library-share-previews-hint = অন্যরা শুধু ছোট ছবি পায়, যা তারা রেট এবং বর্ণনা করতে পারে।
library-share-files-hint = এই কম্পিউটারে Lumenark খোলা থাকা অবস্থায় ফাইল পাঠানো হয়।
action-share = শেয়ার
library-stop-sharing-question = শেয়ারিং থামাবেন?
library-stop-sharing-text = এটি এই কম্পিউটারে সকল ছবি এবং সম্পাদনা সহ একটি সাধারণ প্রোজেক্ট হয়ে যায়। এখনও পাঠানো হয়নি এমন পরিবর্তন শুধু এখানেই থাকে।{ $without-kind ->
    [zero] { "" }
   *[nonzero] { "\\u000A\\u000A" }{ $without ->
        [one] { $without }টি ছবি
       *[other] { $without }টি ছবি
    }-এর মূল এই কম্পিউটারে নেই। সেগুলো আর আসবে না, এবং এরপর তাদের কোনো প্রিভিউ নেই।
}
library-stop-sharing-accept = শেয়ারিং থামান
library-stop-for-everybody = সবার জন্য
library-stop-for-everybody-hint = অন্যরা যা আছে তা রাখে, কিন্তু আর কোনো পরিবর্তন পায় না।
library-leave-question = প্রোজেক্ট ছেড়ে যাবেন?
library-leave-text = আপনি আর কোনো পরিবর্তন পাবেন না, আপনার কোনো কম্পিউটারে। মালিক আপনাকে আবার আমন্ত্রণ জানাতে পারেন। এখনও পাঠানো হয়নি এমন আপনার পরিবর্তন শুধু এখানেই থাকে।
action-leave = ছেড়ে যান
library-leave-delete-received = আমি যা পেয়েছি তা মুছুন
library-leave-delete-hint = অন্যদের ফাইল ট্র্যাশে যায়, এবং তাদের ছবি এবং সেগুলোর আপনার সম্পাদনা লাইব্রেরি থেকে সরানো হয়। আপনি Lumenark-এ তা পূর্বাবস্থায় ফিরিয়ে আনতে পারবেন না। আপনি যে ছবি যোগ করেছেন সেগুলো থাকে।
library-leave-keep-hint = এটি এই কম্পিউটারে সকল ছবি এবং সম্পাদনা সহ একটি সাধারণ প্রোজেক্ট হয়ে যায়।
library-delete-received-question = প্রাপ্ত ফাইল মুছবেন?
library-delete-received-text = অন্যদের থেকে { $count ->
    [one] { $count }টি ছবি
   *[other] { $count }টি ছবি
}-এর ফাইল ট্র্যাশে যায়। ছবিগুলো এবং সেগুলোর আপনার সম্পাদনা লাইব্রেরি থেকে সরানো হয়। আপনি Lumenark-এ তা পূর্বাবস্থায় ফিরিয়ে আনতে পারবেন না। আপনি যে ছবি যোগ করেছেন সেগুলো থাকে।
library-keep-normal-question = এটি সাধারণ প্রোজেক্ট হিসেবে রাখবেন?
library-keep-normal-text = সকল ছবি এবং সম্পাদনা থাকে। এটি আর শেয়ার করা প্রোজেক্টের সাথে সংযুক্ত নয়।
action-keep = রাখুন
library-status-project-shared = “{ $name }” শেয়ার করা হয়েছে
library-error-share-project = প্রোজেক্ট শেয়ার করতে ব্যর্থ: { $technical-details }
library-status-project-not-shared = প্রোজেক্টটি এই কম্পিউটারে আর শেয়ার করা নেই
library-error-stop-sharing = শেয়ারিং থামাতে ব্যর্থ: { $technical-details }
library-status-project-already-here = এই প্রোজেক্টটি ইতিমধ্যে এই কম্পিউটারে আছে
library-status-receiving-project = “{ $name }” পাওয়া যাচ্ছে
library-error-add-project = প্রোজেক্ট যোগ করতে ব্যর্থ: { $technical-details }
library-error-leave-project = প্রোজেক্ট ছেড়ে যেতে ব্যর্থ: { $technical-details }
library-status-moving-received-files = প্রাপ্ত ফাইল ট্র্যাশে সরানো হচ্ছে…
library-error-delete-received-files = প্রাপ্ত ফাইল মুছতে ব্যর্থ: { $technical-details }
library-error-received-not-deleted = { $count ->
    [one] { $count }টি ছবি
   *[other] { $count }টি ছবি
} মুছে ফেলা যায়নি এবং লাইব্রেরিতে থাকে: { $problem-kind ->
    [refresh-failed] ফাইল সরানো হয়েছে, কিন্তু লাইব্রেরি রিফ্রেশ ব্যর্থ হয়েছে: { $technical-details }
    [recheck-photo-failed] প্রক্রিয়াকরণের আগে ছবি পুনরায় পরীক্ষা করা যায়নি: { $technical-details }
    [changed-before-processing] প্রক্রিয়াকরণের আগে ক্যাটালগ বা ফাইল পরিবর্তিত হয়েছে। এর এন্ট্রি রাখা হয়েছে; ট্র্যাশ কাজ আবার চেষ্টা করুন
    [catalog-changed-during-move] ফাইল সরানোর সময় ক্যাটালগ পরিবর্তিত হয়েছে। এর এন্ট্রি রাখা হয়েছে; আর কোনো ফাইল সরানো হয়নি
    [recheck-catalog-failed] ফাইল সরানোর সময় ক্যাটালগ পুনরায় পরীক্ষা করা যায়নি: { $technical-details }। এর এন্ট্রি রাখা হয়েছে; আর কোনো ফাইল সরানো হয়নি
    [move-failed] { $problem-path } ট্র্যাশে সরানো যায়নি: { $technical-details }
    [catalog-changed-retry] ফাইল সরানোর সময় ক্যাটালগ পরিবর্তিত হয়েছে। এর এন্ট্রি রাখা হয়েছে; ট্র্যাশ কাজ আবার চেষ্টা করুন
    [catalog-remove-failed] ফাইল ট্র্যাশে সরানো হয়েছে, কিন্তু ক্যাটালগ এন্ট্রি সরানো ব্যর্থ হয়েছে: { $technical-details }
    [same-file-as-companion] মূল এবং এর সঙ্গী একই ফাইল
    [compare-companion-failed] মূল এবং এর সঙ্গী তুলনা করা যায়নি: { $technical-details }
    [inspect-sidecars-failed] { $problem-path }-এর সাইডকার পরীক্ষা করা যায়নি: { $technical-details }
    [sidecar-cataloged-as-photo] সাইডকার { $problem-path } ছবি { $problem-other } হিসেবেও ক্যাটালগ করা আছে
    [check-sidecar-cataloged-failed] সাইডকার { $problem-path } ক্যাটালগ করা আছে কিনা পরীক্ষা করা যায়নি: { $technical-details }
    [check-sidecar-ownership-failed] { $problem-path }-এর সাইডকার মালিকানা পরীক্ষা করা যায়নি: { $technical-details }
    [sidecar-shared] সাইডকার { $problem-path } { $problem-other } দ্বারাও ব্যবহৃত হয়; এটি শেয়ার করে এমন প্রতিটি ছবি নির্বাচন করুন
    [file-shared] { $problem-path } { $problem-other } দ্বারাও ব্যবহৃত হয় (ক্যাটালগ ID { $problem-catalog-id })। ট্র্যাশে সরানোর আগে প্রতিটি ভার্চুয়াল কপি এবং রেফারেন্স নির্বাচন করুন
    [not-regular-file] { $problem-path } একটি নিয়মিত ফাইল নয়
    [file-missing] { $problem-path } অনুপস্থিত
    [file-inaccessible] { $problem-path } অ্যাক্সেস করা যাচ্ছে না: { $technical-details }
    [check-shared-failed] { $problem-path } শেয়ার করা কিনা পরীক্ষা করা যায়নি: { $technical-details }
    [duplicate-path-in-plan] { $problem-path }-এর মুছে ফেলার পরিকল্পনায় একের বেশি পথ আছে; প্রভাবিত ইউনিটগুলোর জন্য কোনো ফাইল সরানো হয়নি
    [same-file-check-failed] { $problem-path } এবং { $problem-other } একই ফাইল কিনা পরীক্ষা করা যায়নি: { $technical-details }; প্রভাবিত ইউনিটগুলোর জন্য কোনো ফাইল সরানো হয়নি
   *[raw] { $technical-details }
}
library-status-removed-others = এই কম্পিউটার থেকে অন্যদের { $count ->
    [one] { $count }টি ছবি
   *[other] { $count }টি ছবি
} সরানো হয়েছে
library-status-changes-stay-here = এই পরিবর্তনগুলো শুধু এই কম্পিউটারে থাকে
library-error-keep-changes = পরিবর্তন রাখতে ব্যর্থ: { $technical-details }
library-error-store-project-settings = প্রোজেক্টের সেটিংস সংরক্ষণ করতে ব্যর্থ: { $technical-details }
library-member-rights = { $rights ->
    [view] দেখুন
    [comment-and-rate] মন্তব্য ও রেট
    [edit] সম্পাদনা
   *[owner] মালিক
}
library-member-rights-hint = { $rights ->
    [view] তারা সকল সম্পাদনা সহ ছবি দেখে, এবং ফাইল পায়।
    [comment-and-rate] তারা মন্তব্য লিখতে, তারা দিতে এবং রঙের লেবেল সেট করতে পারে।
   *[edit] তারা সব কিছু পরিবর্তন করতে পারে, এবং ছবিও যোগ ও সরাতে পারে।
}
library-members-owner-only = শুধু প্রোজেক্টের মালিক মানুষকে আমন্ত্রণ জানাতে এবং সরাতে পারে।
library-members-delete-files = সবার জন্য ফাইল মুছুন
library-members-delete-files-hint = যদি কেউ প্রোজেক্ট থেকে একটি ছবি সরায়, অন্যরা যে ফাইল পেয়েছে তা তাদের ট্র্যাশে যায়। তারা নিজেরা যে ফাইল যোগ করেছে সেগুলো সর্বদা থাকে, এবং এখনও পাঠানো হয়নি এমন পরিবর্তন সহ ছবিও। এটি ছাড়া, প্রাপ্ত ফাইল কখনো মুছে ফেলা হয় না।
library-members-header = সদস্য
action-refresh = রিফ্রেশ
library-members-nobody = আর কেউ অ্যাক্সেস পায় না।
library-members-since = { $date } থেকে
library-members-remove = সরান…
library-members-invite = কাউকে আমন্ত্রণ জানান
library-members-no-permissions = Hub-এর এই সংস্করণে কোনো অনুমতি নেই, তাই আপনি যাদের আমন্ত্রণ জানান তারা সব কিছু পরিবর্তন করতে পারে। তারা কী করতে পারে তা বেছে নিতে Hub আপডেট করুন।
library-members-they-can = তারা পারে
library-members-create-code = একটি কোড তৈরি করুন
library-members-invitation-text = একজন ব্যক্তির জন্য, “{ $rights }” অনুমতি সহ। এটি আরও { $minutes } মিনিট কাজ করে।
library-members-invitation-hint = তাদের Hub-এর ঠিকানাও প্রয়োজন। তারা উভয়ই সেটিংসে, সহযোগিতা পৃষ্ঠায় প্রবেশ করে, বা তারা ইতিমধ্যে এই Hub ব্যবহার করলে “শেয়ার করা প্রোজেক্ট”-এ শুধু কোড।
library-members-title = “{ $name }”-এ মানুষ
library-members-remove-question = প্রোজেক্ট থেকে { $name } সরাবেন?
library-members-remove-text = তারা আর কোনো পরিবর্তন পায় না, তাদের কোনো কম্পিউটারে। তারা ইতিমধ্যে যে ফাইল এবং সম্পাদনা পেয়েছে সেগুলো তাদের কাছে থাকে, এবং কেউ সেগুলো ফিরিয়ে নিতে পারে না।
library-conflict-field = { $field ->
    [edits] সম্পাদনা
    [rating] রেটিং
    [color] রঙের লেবেল
    [flag] ফ্ল্যাগ
    [title] শিরোনাম
    [caption] ক্যাপশন
    [creator] নির্মাতা
    [copyright] কপিরাইট
    [location] অবস্থান
    [capture-time] ক্যাপচারের সময়
    [custom] কাস্টম ফিল্ড
    [name] নাম
   *[value] মান
}
library-conflict-value-none = কিছুই না
library-conflict-value-rating = 5 তারার মধ্যে { $value }
library-conflict-value-rejected = বাতিল
library-conflict-value-picked = বাছাই করা
library-conflict-value-removed = সরানো
library-conflicts-title = আপনি এবং অন্যদের দ্বারা পরিবর্তিত
library-conflicts-text = আপনি এবং অন্য কেউ একই সময়ে এই মানগুলো পরিবর্তন করেছেন। আপনি সিদ্ধান্ত না নেওয়া পর্যন্ত আপনার ছবি আপনার মান রাখে, এবং অন্যরা তাদের রাখে।
library-conflicts-keep-mine = আমার সব রাখুন…
library-conflicts-use-theirs = তাদের সব ব্যবহার করুন…
library-conflicts-field-of = { $name }-এর { $field }
library-conflicts-you = আপনি
library-conflicts-keep-mine-button = আমার রাখুন
library-conflicts-use-theirs-button = তাদের ব্যবহার করুন
library-conflicts-use-all-question = অন্যদের { $count }টি মান ব্যবহার করবেন?
library-conflicts-keep-all-question = আপনার { $count }টি মান রাখবেন?
library-conflicts-use-all-text = আপনারগুলো প্রতিস্থাপিত হয়। আপনার সম্পাদনা ছবির ইতিহাসে থাকে, কিন্তু আপনার রেটিং, লেবেল এবং বিবরণ ফিরিয়ে আনা যায় না।
library-conflicts-keep-all-text = সেগুলো সকল কম্পিউটারে অন্যদেরগুলো প্রতিস্থাপন করে। সম্পাদনা ছবির ইতিহাসে থাকে।
library-conflicts-use-for-all = সবার জন্য ব্যবহার করুন
library-error-read-conflicts = আপনি যা সিদ্ধান্ত নিতে হবে তা পড়তে ব্যর্থ: { $technical-details }
library-error-store-decision = আপনার সিদ্ধান্ত সংরক্ষণ করতে ব্যর্থ: { $technical-details }

# Import progress, reports, views, and history merged from the parent branch.
import-summary = { $state ->
    [pending] ইম্পোর্ট শুরু হয়নি
    [running] ইম্পোর্ট চলছে
    [interrupted] ইম্পোর্ট বাধাগ্রস্ত
    [failed] ইম্পোর্ট ব্যর্থ
    [cancelled] ইম্পোর্ট থামানো হয়েছে
   *[completed] ইম্পোর্ট শেষ
}: { $added } যোগ করা হয়েছে{ $combined-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $combined } JPEG RAW-এর সাথে একত্র
}{ $duplicates-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $duplicates } ইতিমধ্যে লাইব্রেরিতে
}{ $found-again-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $found-again } আবার পাওয়া গেছে
}{ $replaced-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $replaced } প্রতিস্থাপিত
}{ $with-sidecar-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $with-sidecar } XMP সাইডকার সহ
}{ $unsupported-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $unsupported } অন্যান্য ফরম্যাটে এড়িয়ে গেছে
}{ $failed-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $failed } ব্যর্থ
}{ $not-removed-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $not-removed } উৎস থেকে সরানো হয়নি
}{ $developed-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $developed } বিদেশী ডেভেলপ ম্যাপিং সহ
}{ $left-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $left } বাকি
}

import-report-title = ইম্পোর্ট রিপোর্ট

import-report-not-imported = ইম্পোর্ট করা হয়নি

import-report-not-removed = ইম্পোর্ট করা হয়েছে, কিন্তু এখনও ক্যামেরা বা কার্ডে

import-report-failed-sidecars = তাদের XMP সাইডকার ছাড়া ইম্পোর্ট করা হয়েছে

import-report-comment-issues = মন্তব্য ছাড়া ইম্পোর্ট করা হয়েছে (স্ট্যান্ডার্ড মেটাডেটা রাখা হয়েছে)

import-report-foreign-edits-title = অন্যান্য অ্যাপ্লিকেশনের সম্পাদনা পাওয়া গেছে

import-report-foreign-edits-description = সমর্থিত গ্লোবাল ফিল্ড সম্ভব হলে ইম্পোর্ট করা হয়। বিদেশী XMP ফাইলেই থাকে।

import-report-foreign-edit-count = { $name }: { $count ->
    [one] { $count }টি ছবি
   *[other] { $count }টি ছবি
}

import-report-develop-title = বিদেশী ডেভেলপ সামঞ্জস্য

import-report-develop-summary = { $image } — { $source } (ম্যাপিং v{ $mapping-version }, প্রসেস { $process-kind ->
    [version] { $process }
    [assumed-2012] অনুমান করা Process 2012
   *[unknown] অজানা
})

import-report-develop-counts = { $mapped } ম্যাপ করা, { $changed } পরিবর্তিত; { $applied ->
    [applied] প্রয়োগ করা
   *[not-applied] প্রয়োগ করা হয়নি
}

status-importing-photos = ছবি ইম্পোর্ট করা হচ্ছে…

status-import-stopping = থামানো হচ্ছে…

import-action-stop = ইম্পোর্ট থামান
import-stop-question = এই ইম্পোর্ট থামাবেন?
import-stop-text = { $total }টির মধ্যে { $done }টি ফাইল শেষ। ইতিমধ্যে ইম্পোর্ট করা ছবি লাইব্রেরিতে থাকে, এবং আপনি পরে অন্যগুলো দিয়ে চালিয়ে যেতে পারেন। আপনি সিদ্ধান্ত না নেওয়া পর্যন্ত ইম্পোর্ট চলতে থাকে।
import-stop-decline = ইম্পোর্ট চালিয়ে যান

import-progress = { $total }টির মধ্যে { $done }

import-job-problem = { $state ->
    [pending] ইম্পোর্ট শুরু হয়নি
    [running] ইম্পোর্ট চলছে
    [interrupted] ইম্পোর্ট বাধাগ্রস্ত
    [failed] ইম্পোর্ট ব্যর্থ
    [cancelled] ইম্পোর্ট থামানো হয়েছে
   *[completed] ইম্পোর্ট শেষ
}: { $technical-details }

error-import-not-finished = ইম্পোর্ট শেষ হয়নি: { $technical-details }

error-import-history-read = শেষ ইম্পোর্টগুলো পড়তে ব্যর্থ: { $technical-details }

error-import-history = ইম্পোর্টের ইতিহাস আপডেট করতে ব্যর্থ: { $technical-details }

import-interrupted = একটি ইম্পোর্ট বাধাগ্রস্ত হয়েছে

import-left-to-import = { $count ->
    [one] { $count }টি ছবি ইম্পোর্ট করার বাকি
   *[other] { $count }টি ছবি ইম্পোর্ট করার বাকি
}

import-action-show = দেখান

import-action-continue = চালিয়ে যান

import-action-continue-import = ইম্পোর্ট চালিয়ে যান

import-continue-hint = একই পছন্দ দিয়ে বাকি ইম্পোর্ট করুন

import-interrupted-count = { $count ->
    [one] { $count }টি ইম্পোর্ট বাধাগ্রস্ত হয়েছে
   *[other] { $count }টি ইম্পোর্ট বাধাগ্রস্ত হয়েছে
}

import-history-title = ইম্পোর্টের ইতিহাস

import-history-preserved = আপনি এই তালিকা থেকে একটি ইম্পোর্ট সরালে ছবি লাইব্রেরিতে থাকে।

import-history-empty = এখনও কোনো ইম্পোর্ট নেই

import-history-running = এখন ইম্পোর্ট হচ্ছে। স্ট্যাটাস বার অগ্রগতি দেখায়

import-history-unreadable = এগুলো পড়া যাচ্ছে না

import-action-retry-failed = ব্যর্থ ফাইল আবার চেষ্টা করুন

import-retry-hint = ব্যর্থ ফাইল আবার ইম্পোর্ট করুন, যেমন ডিস্কে জায়গা করার পর

import-action-show-report = রিপোর্ট দেখান

import-report-hint = সমস্যা সহ ফাইল তালিকাভুক্ত করুন

import-action-remove = সরান

import-remove-hint = এই ইম্পোর্ট ভুলে যান। ছবি লাইব্রেরিতে থাকে

import-wait-finished = বর্তমান ইম্পোর্ট শেষ হওয়া পর্যন্ত অপেক্ষা করুন

import-dropped-files = { $count ->
    [one] { $count }টি ড্রপ করা ফাইল
   *[other] { $count }টি ড্রপ করা ফাইল
}

import-drop-mixed = ইম্পোর্ট করতে ফাইল বা একটি একক ফোল্ডার ড্রপ করুন

import-none = কিছুই না

import-button = ইম্পোর্ট { $files-kind ->
    [photos] { $photos ->
    [one] { $photos }টি ছবি
   *[other] { $photos }টি ছবি
}
    [videos] { $videos ->
    [one] { $videos }টি ভিডিও
   *[other] { $videos }টি ভিডিও
}
   *[both] { $photos ->
    [one] { $photos }টি ছবি
   *[other] { $photos }টি ছবি
} এবং { $videos ->
    [one] { $videos }টি ভিডিও
   *[other] { $videos }টি ভিডিও
}
}{ $skipped-kind ->
    [zero] { "" }
   *[nonzero] { ", " }এড়িয়ে যান { $skipped }
}

import-folder-in-library = লাইব্রেরিতে ফোল্ডার

import-create-folder-inside = এতে একটি নতুন ফোল্ডার তৈরি করুন

import-create-folder = একটি নতুন ফোল্ডার তৈরি করুন

import-folder-name-hint = ফোল্ডারের নাম

import-missing-select-photos = আগে ইম্পোর্ট করার ছবি নির্বাচন করুন

import-missing-destination = আগে ছবির জন্য ফোল্ডার বেছে নিন

import-missing-folder-name = আগে নতুন ফোল্ডারের জন্য একটি নাম লিখুন

import-from = থেকে

import-folder-with-photos = ছবি সহ ফোল্ডার

import-memory-card = মেমরি কার্ড: { $name }

import-camera = ক্যামেরা: { $name }

import-looking-for-devices = ক্যামেরা ও মেমরি কার্ড খোঁজা হচ্ছে…

import-no-devices = কোনো ক্যামেরা বা মেমরি কার্ড সংযুক্ত নেই।

import-search-again = আবার খুঁজুন

import-include-subfolders = সাবফোল্ডার অন্তর্ভুক্ত করুন

import-create-source-folders = উৎসের ফোল্ডার তৈরি করুন

import-only-new-photos = শুধু নতুন ছবি

import-only-show-new-photos = শুধু নতুন ছবি দেখান

import-all-formats = সকল ফরম্যাট

import-select-all = সকল নির্বাচন

import-select-none = কিছুই নির্বাচন না

import-photo-size-hint = ছবির আকার

import-compare-library = লাইব্রেরির সাথে { $count ->
    [one] { $count }টি ছবি
   *[other] { $count }টি ছবি
} তুলনা করুন…

import-compare-library-hint = লাইব্রেরিতে ইতিমধ্যে এই ছবি থাকতে পারে। সেগুলো এড়িয়ে যাবেন, লাইব্রেরির ছবি প্রতিস্থাপন করবেন, নাকি উভয় রাখবেন তা বেছে নিন

import-filter-shown = { $all }টির মধ্যে { $shown }টি দেখানো, { $selected }টি নির্বাচিত

import-comparing-library = লাইব্রেরির সাথে তুলনা করা হচ্ছে: { $all }টির মধ্যে { $checked }

import-looking-similar = অনুরূপ ছবি খোঁজা হচ্ছে: { $count } বাকি

import-library-not-compared = লাইব্রেরির { $count ->
    [one] { $count }টি ছবি
   *[other] { $count }টি ছবি
} এখনও তুলনা করা হয়নি

import-unsupported-count = অন্যান্য ফরম্যাটে: { $count }

import-exports-left-out = এক্সপোর্ট সহ ফোল্ডার, দেখানো হয়নি: { $count }

import-exports-left-out-hint = প্রোজেক্টের এক্সপোর্ট ইম্পোর্ট করার ছবি নয়। সেগুলো ইম্পোর্ট করতে এমন একটি ফোল্ডার নিজে বেছে নিন।

import-unreadable-folders = যে ফোল্ডারগুলো পড়া যায়নি: { $count }

import-not-read = পড়া হয়নি

import-looking-for-photos = ছবি খোঁজা হচ্ছে…

import-choose-source = একটি ক্যামেরা বা ছবি সহ একটি ফোল্ডার বেছে নিন।

import-no-photos = এখানে কোনো ছবি নেই।

import-no-filter-match = কোনো ছবি ফিল্টারের সাথে মেলে না।

import-compare-with-library = লাইব্রেরির সাথে তুলনা করুন

import-compare-with-similar-new = অনুরূপ নতুন ছবির সাথে তুলনা করুন

import-compare-with-similar-new-ellipsis = অনুরূপ নতুন ছবির সাথে তুলনা করুন…

import-compare-with-library-ellipsis = লাইব্রেরির সাথে তুলনা করুন…

import-choose = বেছে নিন…

import-combine-raw-jpeg = RAW এবং JPEG একত্র করুন

import-combine-raw-jpeg-hint = একই ফোল্ডারে একই নামের একটি RAW এবং একটি JPEG বা HEIC ফাইল একটি ছবি হয়ে যায়। Lumenark RAW ফাইল সম্পাদনা করে এবং অন্যটি এর সাথে রাখে

import-include-videos = ভিডিও অন্তর্ভুক্ত করুন

import-include-videos-hint = ভিডিও ছবির মতো রেটিং, কীওয়ার্ড এবং ফোল্ডার পায়। সেগুলো সিস্টেমের ডিফল্ট প্লেয়ারে খোলে

import-look-for-similar = অনুরূপ ছবি খুঁজুন

import-look-for-similar-hint = নতুন ছবি লাইব্রেরিরগুলোর সাথে কেমন দেখায় তা তুলনা করে, যেমন ছোট কপি খুঁজতে। এটি প্রতিটি ছবি সম্পূর্ণ পড়ে, তাই বেশি সময় লাগে। আপনি অন্যথায় সিদ্ধান্ত না নিলে অনুরূপ ছবি ইম্পোর্ট করা হয়

import-similar-library-hint = লাইব্রেরি আগে তুলনা করা হলেই শুধু অনুরূপ ছবি পাওয়া যায়। এর জন্য লাইব্রেরিতে “অনুরূপ ছবি খুঁজুন…” ব্যবহার করুন

import-similar-disabled-camera = ক্যামেরার জন্য নয়, কারণ তাদের প্রিভিউ খুব ছোট

import-leave-files = সেগুলো যেখানে আছে সেখানে রাখুন

import-camera-copy-disabled-hint = ক্যামেরা বা মেমরি কার্ডের ছবি কপি করতে হবে, কারণ এটি সর্বদা সংযুক্ত থাকবে না

import-copy-to-folder = সেগুলো একটি ফোল্ডারে কপি করুন

import-source-stays = উৎস যেমন আছে তেমনই থাকে

import-move-to-folder = সেগুলো একটি ফোল্ডারে সরান

import-move-hint = এর কপি পরীক্ষা করার পর প্রতিটি ছবি উৎস থেকে মুছে ফেলা হয়

import-destination-folder = ছবির জন্য ফোল্ডার

import-by-date = বছর, মাস এবং দিনের জন্য সাবফোল্ডার ব্যবহার করুন

import-back-to-library-hint = লাইব্রেরিতে ফিরে যান (Esc)

import-folder-missing = এই ফোল্ডারটি নেই: { $path }

import-project-folder = প্রোজেক্টের ডিস্কের ফোল্ডারে

import-project-folder-hint = প্রস্তাবিত কারণ ছবিগুলো এই প্রোজেক্টের জন্য। এর ফোল্ডারে ইতিমধ্যে থাকা ফাইল যেখানে আছে সেখানেই থাকে। অন্য পছন্দ শুধু এই বার গণনা হয়।

import-new-photos = নতুন ছবি

import-preset = প্রিসেট

import-edits = সম্পাদনা

import-keywords = কীওয়ার্ড

import-keywords-example-hint = Client X, Places/Italy

import-keywords-separator-hint = কমা দ্বারা পৃথক। একটি / একটি কীওয়ার্ডকে অন্যটির ভিতরে রাখে

import-metadata = মেটাডেটা

import-template-deleted = একটি টেমপ্লেট যা মুছে ফেলা হয়েছে

import-custom-template-hint = যে কাস্টম ফিল্ডগুলোর জন্য ছবির কোনো মান নেই সেগুলো পূরণ করে

import-same-as-previous = আগের ছবির মতো

import-previous-edits-hint = এর সমন্বয়, লেয়ার, মেরামত এবং ক্রপ ছাড়া

import-no-develop-presets = এখানে বেছে নিতে Develop-এ প্রিসেট সংরক্ষণ করুন

import-only-watched-folder = শুধু একটি নজরে রাখা ফোল্ডারের জন্য

import-delete = মুছুন

import-delete-preset-hint = লাইব্রেরি পরিবর্তন হয় না

import-save-ellipsis = সংরক্ষণ…

import-save-preset-hint = আবার ব্যবহার করতে নিচের পছন্দগুলো সংরক্ষণ করুন

import-preset-name-hint = প্রিসেটের নাম

import-action-save = সংরক্ষণ

import-action-replace = প্রতিস্থাপন

import-save-presets-error = প্রিসেট সংরক্ষণ করতে ব্যর্থ: { $technical-details }

import-edits-as-imported = যেমন ইম্পোর্ট করা হয়

import-edits-from-library = লাইব্রেরির ছবিরগুলো

import-choice-name = { $choice ->
    [skip] এড়িয়ে যান
    [replace] প্রতিস্থাপন
    [keep-both] উভয় রাখুন
   *[undecided] অনির্ধারিত
}

import-choice-description = { $choice ->
    [skip] শুধু লাইব্রেরির ছবি রাখুন
    [replace] লাইব্রেরির সম্পাদনা ও রেটিং সহ নতুন ফাইল ব্যবহার করুন
   *[keep-both] নতুন ফাইলটি অন্য ছবি হিসেবে ইম্পোর্ট করুন
}

import-badge = { $kind ->
    [replaces] প্রতিস্থাপন করে
    [keep-both] উভয় রাখুন
    [keep] রাখুন
    [in-library] লাইব্রেরিতে
    [same-shot] লাইব্রেরিতে একই শট
    [similar-in-library] লাইব্রেরিতে অনুরূপ
    [similar-new] অনুরূপ নতুন ছবি
    [sharpest] বেশি শার্প
    [stays] থাকে
   *[similar] অনুরূপ
}

import-review-title = { $side ->
    [new-file] নতুন ফাইল
    [in-library] লাইব্রেরিতে
    [stays] থাকে
   *[similar] অনুরূপ
}

import-facts-label = { $field ->
    [name] নাম
    [pixels] পিক্সেল
    [file-size] ফাইলের আকার
    [taken] তোলার সময়
    [folder] ফোল্ডার
   *[edits] সম্পাদনা
}

import-edits-text = { $state ->
    [edited] সম্পাদিত
   *[not-edited] সম্পাদিত নয়
}{ $rating-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $rating }
}{ $variant-kind ->
    [zero] { "" }
   *[nonzero] { ", " }ভার্চুয়াল কপি { $variant }
}

import-loading = লোড হচ্ছে…

import-only-small-preview = শুধু ছোট প্রিভিউ, ইম্পোর্ট হওয়া পর্যন্ত

import-all-photos = সকল ছবি

import-back-to-all-photos-hint = সকল ছবিতে ফিরে যান (Esc)

import-previous-photo-hint = আগের ছবি (বাম তীর কী)

import-next-photo-hint = পরবর্তী ছবি (ডান তীর কী)

import-review-similar-look = অনুরূপ দেখায়। এটি একটি কপি, বা একই বিষয়ের অন্য ছবি হতে পারে

import-review-same-shot = একই নাম ও সময়, কিন্তু অন্য ফাইল

import-review-camera-same = একই নাম, আকার এবং সময়

import-review-identical = ফাইলগুলো অভিন্ন

import-copy-number = কপি { $number }

import-choice-shortcut-hint = { $choice ->
    [skip] কী { $number }
    [replace] আগের ফাইল মুছে ফেলা হয় না। ভার্চুয়াল কপিও নতুন ফাইল ব্যবহার করে। কী { $number }
   *[keep-both] লাইব্রেরির ছবি পরিবর্তন হয় না। কী { $number }
}

import-choice-disabled-hint = লাইব্রেরিতে এই ফাইলটি একটি RAW ছবির JPEG হিসেবে আছে, বা উভয়টির শুধু একটি RAW ফাইল। একই সম্পাদনা মানাবে না

import-use-choice-for-all = “{ $choice ->
    [skip] এড়িয়ে যান
    [replace] প্রতিস্থাপন
   *[keep-both] উভয় রাখুন
}” ব্যবহার করুন সকল { $count }টি { $kind ->
    [identical] অভিন্ন
   *[matching] মিলে যাওয়া
} ছবির জন্য

import-duplicate-counts = { $skip-kind ->
    [zero] { "" }
   *[nonzero] এড়িয়ে যান: { $skip }
}{ $replace-kind ->
    [zero] { "" }
   *[nonzero] { $skip-kind ->
    [zero] { "" }
   *[nonzero] { " · " }
}প্রতিস্থাপন: { $replace }
}{ $keep-both-kind ->
    [zero] { "" }
   *[nonzero] { $skip-kind ->
    [zero] { $replace-kind ->
    [zero] { "" }
   *[nonzero] { " · " }
}
   *[nonzero] { " · " }
}উভয় রাখুন: { $keep-both }
}

import-watch-folder-with-new-photos = নতুন ছবি সহ ফোল্ডার

import-watch-combine-hint = একটি শটের RAW এবং JPEG ফাইল একটি ছবি হয়ে যায়

import-watch-show-each-large = প্রতিটি নতুন ছবি বড় করে দেখান

import-watch-description = এই ফোল্ডারের নতুন ছবি সাথে সাথে ইম্পোর্ট করা হয়। আপনার ক্যামেরার সফটওয়্যার যেখানে ছবি সংরক্ষণ করে সেই ফোল্ডার বেছে নিন।

import-watch-folder-to-watch = নজরে রাখার ফোল্ডার

import-watch-import-existing = সেখানে ইতিমধ্যে থাকা ছবি ইম্পোর্ট করুন

import-watch-missing-folder = আগে নজরে রাখার ফোল্ডার বেছে নিন

import-watch-title = একটি ফোল্ডার নজরে রাখুন

import-watch-start = নজরে রাখা শুরু করুন

import-watching = { $folder } নজরে রাখা হচ্ছে

import-watching-without-exports = { $folder } নজরে রাখা হচ্ছে, প্রোজেক্টের এক্সপোর্ট ছাড়া

import-watch-session-ended = সেশন শেষ হয়েছে: { $count ->
    [one] { $count }টি ছবি
   *[other] { $count }টি ছবি
} যোগ করা হয়েছে

import-watch-stopped = ফোল্ডার নজরে রাখা থামানো হয়েছে: { $count ->
    [one] { $count }টি ছবি
   *[other] { $count }টি ছবি
} যোগ করা হয়েছে

import-watch-internal-error = ফোল্ডার নজরে রাখা থামানো হয়েছে: একটি অভ্যন্তরীণ ত্রুটি ছিল

import-watch-new-photos = নতুন ছবি: { $count ->
    [one] { $count }টি ছবি
   *[other] { $count }টি ছবি
}

import-watch-stop = নজরে রাখা থামান

import-watch-show-new-photos = নতুন ছবি দেখান

import-watch-show-new-photos-hint = লাইব্রেরি খোলা থাকা অবস্থায় প্রতিটি নতুন ছবি বড় করে দেখান

import-watch-not-imported = { $count } ইম্পোর্ট করা হয়নি

import-watch-retry-hint = স্বয়ংক্রিয়ভাবে আবার চেষ্টা করা হয়েছে

import-watch-unavailable = নজরে রাখা ফোল্ডার উপলভ্য নয়

import-watch-session-count = { $name }: { $count } নতুন

import-watch-folder-count = { $name } নজরে রাখা হচ্ছে: { $count } নতুন

# Tethered sessions. Session names, camera models, firmware versions, setting
# values of the camera, and raw diagnostics are values and remain verbatim.
# Select keys are stable app values, not English text. The storage keys match
# the stable capturetarget values of the camera contract.
import-tether-folder-hint = সকল সেশনের জন্য ফোল্ডার
import-tether-subfolders = { $subfolders ->
    [none] কোনো সাবফোল্ডার নেই
    [by-hour] প্রতি ঘন্টার জন্য একটি সাবফোল্ডার
   *[by-shot-number] প্রতি 100 শটের জন্য একটি সাবফোল্ডার
}
import-tether-missing-library = আগে libgphoto2 ইনস্টল করুন
import-tether-missing-session-name = আগে সেশনের জন্য একটি নাম লিখুন
import-tether-missing-folder = আগে ছবি কোথায় সংরক্ষণ করবেন তা বেছে নিন
import-tether-install-macos = Homebrew দিয়ে ইনস্টল করুন: brew install libgphoto2
import-tether-install-linux = প্যাকেজ libgphoto2 (Fedora) বা libgphoto2-6 (Debian এবং Ubuntu) ইনস্টল করুন
import-tether-library-missing = ক্যামেরা নিয়ন্ত্রণের জন্য বিনামূল্য লাইব্রেরি libgphoto2 প্রয়োজন, যা পাওয়া যায়নি।
import-tether-error-library-missing = libgphoto2 ইনস্টল করা নেই: { $technical-details }
import-tether-error-in-use = অন্য একটি প্রোগ্রাম ক্যামেরা ব্যবহার করছে। এর ছবি দেখায় এমন প্রোগ্রাম বন্ধ করুন
import-tether-error-disconnected = ক্যামেরার সংযোগ হারিয়ে গেছে
import-tether-error-busy = ক্যামেরা ব্যস্ত
import-tether-error-not-supported = ক্যামেরা এটি সমর্থন করে না
import-tether-check-again = আবার পরীক্ষা করুন
import-tether-watch-works = “একটি ফোল্ডার নজরে রাখুন…” এটি ছাড়া কাজ করে।
import-tether-description = একটি সেশনের ছবি তাদের নিজস্ব একটি ফোল্ডারে সংরক্ষিত এবং ইম্পোর্ট করা হয়।
import-tether-session-label = সেশন
import-tether-session-name-hint = সেশনের নাম
import-tether-save-folder-in = এর ফোল্ডার এখানে সংরক্ষণ করুন
import-tether-session-exists = এই সেশনটি ইতিমধ্যে আছে, এবং চালিয়ে যাওয়া হয়।
import-tether-session-title = টেথার্ড সেশন
import-tether-start-session = সেশন শুরু করুন
import-tether-next-photos-title = পরবর্তী ছবি
import-tether-next-photos-description = ইম্পোর্ট করার সময় এই সেশনের পরবর্তী ছবিগুলো কী পায়।
import-tether-use-for-next = পরবর্তী ছবির জন্য ব্যবহার করুন
import-tether-setting-name = { $kind ->
    [shutter-speed] শাটার স্পিড
    [aperture] অ্যাপারচার
    [iso] ISO
    [exposure-compensation] এক্সপোজার কমপেনসেশন
    [white-balance] হোয়াইট ব্যালেন্স
    [focus-mode] ফোকাস মোড
   *[storage] ছবি এখানে সংরক্ষণ করুন
}
import-tether-setting-short-name = { $kind ->
    [iso] ISO
    [exposure-compensation] ±
    [white-balance] WB
    [focus-mode] ফোকাস
   *[storage] এখানে সংরক্ষণ
}
import-tether-setting-fixed-hint = { $name }, ক্যামেরা দ্বারা নির্বাচিত
import-tether-storage-choice = { $storage ->
    [internal-ram] শুধু এই কম্পিউটার
   *[memory-card] মেমরি কার্ডও
}
import-tether-capturing = ক্যাপচার করা হচ্ছে…
import-tether-capture = ক্যাপচার
import-tether-take-photo = একটি ছবি তুলুন
import-tether-firmware = ফার্মওয়্যার { $version }
import-tether-firmware-unknown = ফার্মওয়্যার অজানা
import-tether-live-view = লাইভ ভিউ
import-tether-connecting = সংযুক্ত হচ্ছে…
import-tether-disconnect = বিচ্ছিন্ন করুন
import-tether-session-ellipsis = টেথার্ড সেশন…
import-tether-button-hint = USB দ্বারা সংযুক্ত একটি ক্যামেরা নিয়ন্ত্রণ করুন, এবং এর ছবি সাথে সাথে ইম্পোর্ট করুন
import-tether-session-started = “{ $name }” শুরু হয়েছে
import-tether-camera-lost = { $model }: { $technical-details }
import-tether-saving = শেষ ছবি সংরক্ষণ করা হচ্ছে…
import-tether-connect-hint = একটি USB কেবল দিয়ে একটি ক্যামেরা সংযুক্ত করুন, এবং এটি চালু করুন।
import-tether-connect-camera = { $model } সংযুক্ত করুন
import-tether-next-photos-hint = পরবর্তী ছবিগুলো যে সম্পাদনা এবং কীওয়ার্ড পায় তা বেছে নিন
import-tether-next-photos-ellipsis = পরবর্তী ছবি…
import-tether-end-session = সেশন শেষ করুন
import-tether-live-view-of = { $model }-এর লাইভ ভিউ
import-tether-close-live-view = লাইভ ভিউ বন্ধ করুন

# Stacks in the import view: new photos that look similar are shown as one photo
# until the user opens them. "Decided" groups have a choice for each photo.
import-stacks-toggle = অনুরূপ ছবি স্ট্যাক করুন
import-stacks-toggle-hint = অনুরূপ দেখায় এমন নতুন ছবি একটি হিসেবে দেখান। আপনি অন্যথায় সিদ্ধান্ত না নিলে সেগুলো সব ইম্পোর্ট করা হয়
import-groups-decided = { $groups ->
    [one] { $groups }টি গ্রুপ, { $decided } সিদ্ধান্ত নেওয়া
   *[other] { $groups }টি গ্রুপ, { $decided } সিদ্ধান্ত নেওয়া
}
import-groups-review = গ্রুপ পর্যালোচনা করুন…
import-groups-review-hint = অনুরূপ নতুন ছবি পাশাপাশি তুলনা করুন, এবং কোনগুলো ইম্পোর্ট করবেন তা বেছে নিন
# Short labels on a small photo.
import-stack-identical = অভিন্ন ফাইল
import-stack-burst = বার্স্ট · { $seconds } s
import-stack-same-time = একই সময়
import-stack-similar = অনুরূপ
# The same for the title of an open stack.
import-stack-title-identical = { $count ->
    [one] { $count }টি অভিন্ন ফাইল
   *[other] { $count }টি অভিন্ন ফাইল
}
import-stack-title-burst = { $count ->
    [one] বার্স্ট · { $seconds } s-এ { $count }টি ছবি
   *[other] বার্স্ট · { $seconds } s-এ { $count }টি ছবি
}
import-stack-title-same-time = { $count ->
    [one] একই সময়ে { $count }টি অনুরূপ ছবি
   *[other] একই সময়ে { $count }টি অনুরূপ ছবি
}
import-stack-title-similar = { $count ->
    [one] { $count }টি অনুরূপ ছবি
   *[other] { $count }টি অনুরূপ ছবি
}
# How many photos of a stack are imported.
import-stack-imported = { $count }টির মধ্যে { $imported }
import-stack-library = লাইব্রেরিতে { $count }টি অনুরূপ
import-stack-open-hint = সব দেখাতে ক্লিক করুন
import-stack-close-hint = আবার লুকাতে ক্লিক করুন
import-stack-compare = তুলনা করুন…
import-stack-compare-hint = এই ছবিগুলো পাশাপাশি তুলনা করুন (স্পেস বার)
import-stack-keep-all = সব রাখুন
import-stack-keep-all-hint = অভিন্ন ফাইল সহ সব ইম্পোর্ট করুন, এবং আবার একসাথে খুঁজে পাবেন না
import-stack-collapse = সংকুচিত করুন
import-stack-collapse-hint = সেগুলো আবার একটি স্ট্যাক হিসেবে দেখান (Esc)

# Comparing the photos of a group with the best one so far. The best photo is on
# the left, and the photo to decide about is on the right.
import-group-best = এখন পর্যন্ত সেরা
import-group-number = { $total }টির মধ্যে { $number } নম্বর গ্রুপ
import-group-counts = { $kept } রাখা · { $skipped } এড়িয়ে গেছে · { $undecided } অনির্ধারিত
import-group-previous-hint = আগের গ্রুপ (উপরের তীর কী)
import-group-next-hint = পরবর্তী গ্রুপ (নিচের তীর কী)
import-group-skip = এড়িয়ে যান
import-group-skip-text = ডানদিকের ছবি ইম্পোর্ট করবেন না
import-group-skip-hint = ফাইলটি যেখানে আছে সেখানেই থাকে
import-group-keep = রাখুন
import-group-keep-text = উভয় ইম্পোর্ট করুন, এবং আবার একসাথে খুঁজে পাবেন না
import-group-keep-hint = সিদ্ধান্ত ছাড়া ছবিও ইম্পোর্ট করা হয়, কিন্তু লাইব্রেরি আবার সেগুলো খুঁজে পায়
import-group-better = ভালো
import-group-better-text = অন্যগুলো ডানদিকের ছবির সাথে তুলনা করুন
import-group-better-hint = এটি এখন পর্যন্ত সেরা ছবি হয়ে যায়। আপনি আগেরটি পরে সিদ্ধান্ত নেবেন
import-group-undecided = অনির্ধারিত
import-group-skip-rest = বাকি এড়িয়ে যান
import-group-skip-rest-hint = শুধু এই গ্রুপের সেরা ছবি, এবং আপনি যেগুলো রেখেছেন সেগুলো ইম্পোর্ট করুন
import-group-keep-rest = বাকি রাখুন
import-group-keep-rest-hint = এই গ্রুপের যে ছবিগুলো সম্পর্কে আপনি সিদ্ধান্ত নেননি সেগুলো রাখুন
import-group-undo = পূর্বাবস্থা
import-group-undo-hint = শেষ সিদ্ধান্ত ফিরিয়ে নিন (Ctrl+Z, বা Mac-এ Cmd+Z)
# A button with the key that does the same, like "Skip (X)".
import-group-with-key = { $action } ({ $key })
# The title of a photo that is clearly sharper than others of its group.
import-group-sharpest = { $title } · বেশি শার্প
import-sharpest-hint = এই গ্রুপের অন্যান্য ছবির চেয়ে স্পষ্টভাবে বেশি শার্প। মুখ নিজে পরীক্ষা করুন, কারণ একটি শার্প পটভূমিও গণনা হয়
import-group-identical-hint = আপনি আরও না রাখলে এই ফাইলগুলোর শুধু একটি ইম্পোর্ট করা হয়
import-groups-all-decided = আপনি সকল গ্রুপ সম্পর্কে সিদ্ধান্ত নিয়েছেন
# Develop shell: the tool tabs beside the photo. Widget and scroll identities
# use the stable DevelopTab key, never these labels.
develop-tab-looks = লুক
develop-tab-light = আলো
develop-tab-color = রঙ
develop-tab-detail = বিবরণ
develop-tab-mask = মাস্ক
develop-tab-lens = লেন্স
develop-tab-crop = ক্রপ
develop-tab-history = ইতিহাস
develop-tab-looks-help = ক্যামেরা প্রোফাইল, লুক এবং প্রিসেট
develop-tab-light-help = এক্সপোজার, কনট্রাস্ট এবং কার্ভ
develop-tab-color-help = হোয়াইট ব্যালেন্স, স্যাচুরেশন, কালো ও সাদা, একক রঙ এবং কালার গ্রেডিং
develop-tab-detail-help = শার্পেনিং, নয়েজ রিডাকশন, মসৃণ ত্বক, ভিগনেট এবং গ্রেইন
develop-tab-mask-help = স্বচ্ছতা, ব্লেন্ড মোড এবং নির্বাচিত লেয়ারের এলাকা
develop-tab-lens-help = বিকৃতি, রঙের প্রান্ত এবং গাঢ় কোণ সংশোধন করুন
develop-tab-crop-help = ছবি ক্রপ, সোজা, পার্সপেকটিভ সংশোধন, ঘোরান বা উল্টান
develop-tab-history-photo-help = স্ন্যাপশট, সম্পাদনার ধাপ এবং ছবির তথ্য

# Develop photo info, in the History tab. The values are raw data: filenames, camera and lens
# metadata, coordinates, and dimensions stay verbatim.
develop-info-title = তথ্য
develop-info-file = ফাইল
develop-info-format = ফরম্যাট
develop-info-size = আকার
develop-info-cropped = ক্রপ করা
develop-info-hdr = HDR
# { $stops } is the raw number of stops, formatted by the app.
develop-info-hdr-value = সাদা থেকে { $stops } স্টপ পর্যন্ত হাইলাইটস
develop-info-taken = তোলার সময়
develop-info-camera = ক্যামেরা
develop-info-lens = লেন্স
develop-info-focal-length = ফোকাল দৈর্ঘ্য
develop-info-aperture = অ্যাপারচার
develop-info-iso = ISO
develop-info-shutter = শাটার
develop-info-location = অবস্থান
develop-info-focus-area = ফোকাস এলাকা
develop-info-focus-distance = ফোকাস দূরত্ব

# Develop history panel chrome.
develop-history-snapshot-name-hint = স্ন্যাপশটের নাম
develop-history-new-snapshot = নতুন স্ন্যাপশট
develop-history-rename-snapshot = স্ন্যাপশটের নাম পরিবর্তন
develop-history-snapshots-section = স্ন্যাপশট
develop-history-steps-section = ধাপ

# Develop history step descriptors. Services deliver presentation-neutral
# descriptors, and these complete messages format them. Snapshot names, author
# names, look names, and layer names are raw values and stay verbatim in their
# arguments. Summaries take each part as a complete message in a named
# argument, so translations can reorder them.
develop-history-unedited = অসম্পাদিত
develop-history-first-edits = প্রথম সম্পাদনা
develop-history-back = আগের ধাপে ফিরে যান
develop-history-one-part = { $part }
develop-history-two-parts = { $first }, { $second }
develop-history-count = { $count ->
    [one] { $count }টি পরিবর্তন
   *[other] { $count }টি পরিবর্তন
}
develop-history-author = { $author }: { $step }
develop-history-part-camera-profile = ক্যামেরা প্রোফাইল
develop-history-part-ai-noise-removal = AI নয়েজ রিমুভাল
develop-history-part-repair = মেরামত
develop-history-part-lens-correction = লেন্স সংশোধন
develop-history-part-crop = ক্রপ
# { $kind } is a stable select key of the adjustment group, not display text.
# Shared with the adjustments panels through the same stable mapping.
develop-adjustment-name = { $kind ->
    [noise-reduction] নয়েজ রিডাকশন
    [skin] ত্বক
    [white-balance] হোয়াইট ব্যালেন্স
    [light] আলো
    [curves] কার্ভ
    [mixer] কালার মিক্সার
    [black-white] কালো ও সাদা
    [color] রঙ
    [grading] কালার গ্রেডিং
    [sharpening] শার্পেনিং
    [vignette] ভিগনেট
   *[grain] গ্রেইন
}
# { $slider } is a stable select key of the light slider, not display text.
develop-light-slider-name = { $slider ->
    [exposure] এক্সপোজার
    [brightness] উজ্জ্বলতা
    [contrast] কনট্রাস্ট
    [highlights] হাইলাইটস
    [shadows] শ্যাডো
    [whites] সাদা
   *[blacks] কালো
}
# { $name } is the raw look name.
develop-history-part-look = লুক “{ $name }”
develop-history-part-no-look = কোনো লুক নেই
# { $name } is the raw layer name.
develop-history-part-layer-added-one = “{ $name }” যোগ করুন
develop-history-part-layer-added-count = { $count ->
    [one] { $count }টি লেয়ার যোগ করুন
   *[other] { $count }টি লেয়ার যোগ করুন
}
develop-history-part-layer-removed-one = “{ $name }” মুছুন
develop-history-part-layer-removed-count = { $count ->
    [one] { $count }টি লেয়ার মুছুন
   *[other] { $count }টি লেয়ার মুছুন
}
develop-history-part-layers-changed = লেয়ার
develop-history-part-layer-one = লেয়ার “{ $name }”
develop-history-part-layer-order = লেয়ারের ক্রম

# Develop editor shell: dock titles, the variant selector, and statuses.
# Variant numbers, missing add-on names, and diagnostics are raw values and
# stay verbatim in their arguments. Mixer colors use stable select keys.
develop-dock-layers = লেয়ার
develop-variant-original = মূল
develop-variant-copy = কপি { $number }
develop-variant-new-copy = নতুন ভার্চুয়াল কপি
develop-variant-new-copy-hint = একই ছবি অন্যভাবে সম্পাদনা করুন। ফাইল কপি করা হয় না
develop-status-variant-created = ভার্চুয়াল কপি { $number } তৈরি করা হয়েছে
develop-error-variant-create = ভার্চুয়াল কপি তৈরি করতে ব্যর্থ: { $technical-details }
# { $kind } is a stable select key, not display text; { $number } is the raw
# variant number, supplied for both branches. The status keeps only these
# stable values, so it rerenders after a language change.
develop-status-variant-shown = { $kind ->
    [original] দেখানো হচ্ছে: মূল
   *[copy] দেখানো হচ্ছে: কপি { $number }
}
develop-error-variant-open = কপি খুলতে ব্যর্থ: { $technical-details }
develop-error-histogram = হিস্টোগ্রাম গণনা করতে ব্যর্থ: { $technical-details }
develop-no-photo-open = কোনো ছবি খোলা নেই
develop-background-title = পটভূমি
develop-background-hint = পুরো ছবি পরিবর্তন করে। এর একটি অংশ পরিবর্তন করতে একটি লেয়ার যোগ করুন।
develop-dust-repair-count = { $count ->
    [one] { $count }টি মেরামত
   *[other] { $count }টি মেরামত
}
develop-error-preview-update = প্রিভিউ আপডেট করতে ব্যর্থ: { $technical-details }
develop-error-preview-before-update = আগে প্রিভিউ আপডেট করতে ব্যর্থ: { $technical-details }
develop-error-mask-edit = মাস্ক সম্পাদনা করতে ব্যর্থ: { $technical-details }
develop-status-no-mixer-color = পরিবর্তন করার মতো কোনো রঙ নেই। কম ধূসর কিছুতে ক্লিক করুন
develop-error-mixer-color-pick = মিক্সার রঙ বেছে নিতে ব্যর্থ: { $technical-details }
# { $color } is a stable select key of the mixer color, not display text, so
# the whole status is localized.
develop-status-mixer-color-chosen = { $color ->
    [red] কালার মিক্সারে লাল নির্বাচিত
    [orange] কালার মিক্সারে কমলা নির্বাচিত
    [yellow] কালার মিক্সারে হলুদ নির্বাচিত
    [green] কালার মিক্সারে সবুজ নির্বাচিত
    [aqua] কালার মিক্সারে অ্যাকোয়া নির্বাচিত
    [blue] কালার মিক্সারে নীল নির্বাচিত
    [purple] কালার মিক্সারে বেগুনি নির্বাচিত
   *[magenta] কালার মিক্সারে ম্যাজেন্টা নির্বাচিত
}
# { $names } are the raw missing add-on names, joined only at render.
develop-missing-add-ons-warning = যেখানে সম্পাদনা করা হয়েছে সেখানে এই ছবি আলাদা দেখায়। এই কম্পিউটারে নেই: { $names }

# Adjustments panel. Section titles reuse develop-adjustment-name and the seven
# light sliders reuse develop-light-slider-name. Kelvin values, pixel and degree
# units, and the numeric curve readout are raw values and stay verbatim.
develop-wb-pick-gray = ধূসর বেছে নিন
develop-wb-pick-gray-hint = ছবির এমন কিছুতে ক্লিক করুন যা ধূসর হওয়া উচিত
develop-wb-kelvin = কেলভিন
develop-wb-presets = প্রিসেট:
# { $preset } is a stable select key of a white-balance preset, not display
# text. { $name } is the raw preset name, shown verbatim by the `other` branch
# so an unknown future preset is never mislabeled as a known one.
develop-wb-preset-name = { $preset ->
    [daylight] দিবালোক
    [cloudy] মেঘলা
    [shade] ছায়া
    [tungsten] টাংস্টেন
    [fluorescent] ফ্লুরোসেন্ট
    [flash] ফ্ল্যাশ
   *[other] { $name }
}
develop-wb-temperature = তাপমাত্রা
develop-wb-tint = টিন্ট
# { $channel } is a stable select key of a curve channel. RGB is a technical
# token and stays unchanged in every catalog.
develop-channel-name = { $channel ->
    [rgb] RGB
    [red] লাল
    [green] সবুজ
   *[blue] নীল
}
# { $name } is a complete channel-name message.
develop-channel-edited = { $name } •
develop-curve-remove-point = পয়েন্ট সরান
develop-curve-remove-point-hint = একটি পয়েন্ট যোগ বা নির্বাচন করতে কার্ভে ক্লিক করুন
develop-mixer-not-used-bw = কালো ও সাদায় ব্যবহৃত হয় না
develop-sharpening-amount = পরিমাণ
develop-sharpening-radius = ব্যাসার্ধ
develop-sharpening-threshold = থ্রেশহোল্ড
develop-sharpening-hint = ব্যাসার্ধ: বিবরণের আকার। থ্রেশহোল্ড: নয়েজ এবং মসৃণ এলাকা বাদ দেয়।
develop-noise-luminance = লুমিন্যান্স
develop-noise-keep-detail = বিবরণ রাখুন
develop-noise-color = রঙ
develop-skin-smoothness = মসৃণতা
develop-skin-even-color = সমান রঙ
develop-skin-keep-pores = ছিদ্র রাখুন
develop-skin-size = আকার
develop-skin-hint = ত্বক নির্বাচন করে এমন লেয়ারের জন্য। সমান রঙ: লাল এলাকা দুর্বল করে। আকার: ছবির সবচেয়ে বড় অসমতার, একটি ব্রণের প্রস্থের প্রায়।
develop-vignette-amount = পরিমাণ
develop-vignette-midpoint = মধ্যবিন্দু
develop-vignette-roundness = গোলত্ব
develop-vignette-feather = ফেদার
develop-vignette-hint = মধ্যবিন্দু: কেন্দ্র থেকে দূরত্ব। গোলত্ব: বামে আয়তক্ষেত্র, ডানে বৃত্ত। ফেদার: প্রান্ত কতটা নরম।
develop-grain-amount = পরিমাণ
develop-grain-size = আকার
develop-grain-roughness = রুক্ষতা
develop-grain-hint = এটি বিচার করতে 100% এ জুম করুন। ছোট ছবি এর কম দেখায়।
develop-color-vibrance = ভাইব্রেন্স
develop-color-saturation = স্যাচুরেশন
develop-slider-reset-hint = রিসেট করতে ডাবল-ক্লিক করুন

# Color tools: the color mixer, color grading, and black and white.
# { $color } is a stable select key of a mixer color, not display text.
develop-mixer-color-name = { $color ->
    [red] লাল
    [orange] কমলা
    [yellow] হলুদ
    [green] সবুজ
    [aqua] অ্যাকোয়া
    [blue] নীল
    [purple] বেগুনি
   *[magenta] ম্যাজেন্টা
}
develop-pick-from-photo = ছবি থেকে বেছে নিন
develop-mixer-pick-hint = এখানে বেছে নিতে ছবির একটি রঙে ক্লিক করুন
develop-mixer-hue = হিউ
# { $before } and { $after } are stable select keys of the neighboring mixer
# colors. English lowercases the color names here, unlike the standalone labels.
develop-mixer-hue-hint = বাম: আরও { $before ->
    [red] লাল
    [orange] কমলা
    [yellow] হলুদ
    [green] সবুজ
    [aqua] অ্যাকোয়া
    [blue] নীল
    [purple] বেগুনি
   *[magenta] ম্যাজেন্টা
}। ডান: আরও { $after ->
    [red] লাল
    [orange] কমলা
    [yellow] হলুদ
    [green] সবুজ
    [aqua] অ্যাকোয়া
    [blue] নীল
    [purple] বেগুনি
   *[magenta] ম্যাজেন্টা
}।
develop-mixer-saturation = স্যাচুরেশন
develop-mixer-luminance = লুমিন্যান্স
# { $tone } is a stable select key of a grading tone, not display text.
develop-tone-name = { $tone ->
    [shadows] শ্যাডো
    [midtones] মিডটোন
   *[highlights] হাইলাইটস
}
develop-grading-wheel-hint = একটি রঙ যোগ করতে হুইলে টেনে আনুন। ডাবল-ক্লিক এটি সরায়
develop-grading-hue = হিউ
develop-grading-saturation = স্যাচুরেশন
develop-grading-luminance = লুমিন্যান্স
develop-grading-blending = ব্লেন্ডিং
develop-grading-balance = ব্যালেন্স
develop-grading-hint = ব্লেন্ডিং: টোন কতটা ওভারল্যাপ করে। ব্যালেন্স: বামে আরও টোন শ্যাডো হিসেবে, ডানে হাইলাইটস হিসেবে গণনা হয়।
develop-bw-remove-color = রঙ সরান
develop-bw-remove-color-hint = কালার গ্রেডিং এখনও কাজ করে, যেমন সেপিয়ার জন্য
develop-bw-filter = ফিল্টার
# { $filter } is a stable select key of a black-and-white filter, not display
# text. { $name } is the raw filter name, shown verbatim by the `other` branch
# so an unknown value is never mislabeled as a known filter.
develop-bw-filter-name = { $filter ->
    [none] কিছুই না
    [yellow] হলুদ
    [orange] কমলা
    [red] লাল
    [green] সবুজ
    [blue] নীল
   *[other] { $name }
}
develop-bw-filter-custom = কাস্টম
develop-bw-filter-hint = লেন্সের সামনে একটি রঙিন ফিল্টারের মতো

# Hue-range wheel for masks. The degree unit and the color readout are raw.
develop-hue-pick-hint = রেঞ্জ সেখানে সরাতে ছবির একটি রঙে ক্লিক করুন
develop-hue-wheel-hint = রেঞ্জ অন্য রঙে টেনে আনুন, এটি প্রশস্ত করতে এর পাশ, এবং রঙ কতটা স্যাচুরেটেড তা বেছে নিতে এর কার্ভ।{ "\\u000A" }ধূসর মাঝখানে। রেঞ্জ সেখানে সরাতে বাইরে ক্লিক করুন
develop-hue-hue = হিউ
develop-hue-width = প্রস্থ
develop-hue-least-saturated = সবচেয়ে কম স্যাচুরেটেড
develop-hue-most-saturated = সবচেয়ে বেশি স্যাচুরেটেড
develop-hue-smoothness = মসৃণতা
develop-error-hue-pick = রঙ বেছে নিতে ব্যর্থ: { $technical-details }
develop-status-hue-gray = এটি ধূসর। একটি রঙ সহ কিছুতে ক্লিক করুন

# Grey picker for the white balance. The RGB percent readout is a raw technical
# value and stays verbatim.
develop-error-grey-pick = হোয়াইট ব্যালেন্স বেছে নিতে ব্যর্থ: { $technical-details }
develop-status-grey-too-dark = সেখানে রঙ দেখতে খুব গাঢ়। একটি উজ্জ্বল ধূসরে ক্লিক করুন
develop-status-grey-too-bright = সেখানে খুব উজ্জ্বল, তাই এর রঙ হারিয়ে গেছে। একটি গাঢ় ধূসরে ক্লিক করুন
develop-status-grey-out-of-range = এই রঙ ধূসর হওয়ার জন্য খুব শক্তিশালী। হোয়াইট ব্যালেন্স তার সীমায়
develop-status-grey-set = হোয়াইট ব্যালেন্স সেট করা হয়েছে
develop-grey-hint-too-dark = খুব গাঢ়
develop-grey-hint-too-bright = খুব উজ্জ্বল
develop-grey-hint-gray = ইতিমধ্যে ধূসর
develop-grey-hint-colorful = খুব রঙিন
develop-grey-hint-click = ধূসর করতে ক্লিক করুন

# Histogram. The style choices reuse histogram-brightness and the raw RGB token.
develop-histogram-hint = রঙ এবং উজ্জ্বলতার মধ্যে সুইচ করতে ক্লিক করুন
# { $stops } is the raw number of stops above white.
develop-histogram-hint-hdr = রঙ এবং উজ্জ্বলতার মধ্যে সুইচ করতে ক্লিক করুন{ "\\u000A" }উজ্জ্বল রেখার ডানে: সাদা থেকে উজ্জ্বল হাইলাইটস, { $stops ->
    [one] { $stops } স্টপ
   *[other] { $stops } স্টপ
} পর্যন্ত
# { $kind } is a stable select key (shadows/highlights); { $percent } is the raw
# formatted percentage or dash.
develop-histogram-clipping = { $kind ->
    [shadows] শ্যাডো
   *[highlights] হাইলাইটস
} { $percent }
develop-histogram-clipping-shadows-hint = শ্যাডো: অন্তত একটি রঙ চ্যানেলে হারানো বিবরণ সহ ছবির অংশ
develop-histogram-clipping-highlights-hint = হাইলাইটস: অন্তত একটি রঙ চ্যানেলে হারানো বিবরণ সহ ছবির অংশ
develop-histogram-clipping-highlights-hdr-hint = হাইলাইটস: এই স্ক্রিন যা দেখাতে পারে তার চেয়ে উজ্জ্বল ছবির অংশ

# AI noise removal. The raw fallback problem text goes only through
# technical-details in the localized wrapper.
develop-denoise-toggle = AI নয়েজ রিমুভাল
develop-denoise-toggle-hint = কম আলোতে তোলা ছবির জন্য। এই কম্পিউটারের একটি নিউরাল নেটওয়ার্ক নয়েজ সরায় এবং বিবরণ রাখে। ছবি কোথাও পাঠানো হয় না
develop-denoise-amount = পরিমাণ
# { $percent } is the raw formatted progress percentage.
develop-denoise-progress = নয়েজ সরানো হচ্ছে… { $percent }%
develop-error-denoise = নয়েজ সরাতে ব্যর্থ: { $technical-details }
develop-status-denoise-fallback = গ্রাফিক্স কার্ড ছাড়া নয়েজ সরানো হয়েছে, যা ধীর ({ $technical-details })

# Dodge and burn choices. The stored layer names are raw persisted values and
# are never localized; only the choice labels are.
develop-dodge-burn-title = Dodge এবং burn
# { $change } is a stable select key (dodge/burn), not display text.
develop-dodge-burn-change = { $change ->
    [dodge] Dodge
   *[burn] Burn
}
develop-dodge-burn-dodge-hint = ছবির অংশ হালকা করুন
develop-dodge-burn-burn-hint = ছবির অংশ গাঢ় করুন
develop-dodge-burn-change-label = পরিবর্তন
# { $tones } is a stable select key of the reacting brightness range.
develop-dodge-burn-tones = { $tones ->
    [all] সকল টোন
    [shadows] শ্যাডো
    [midtones] মিডটোন
   *[highlights] হাইলাইটস
}
develop-dodge-burn-tones-hint = অসম্পাদিত ছবিতে তাদের উজ্জ্বলতা দ্বারা কোন অংশ প্রতিক্রিয়া করে
develop-dodge-burn-hint = এটি শক্তিশালী করতে একটি জায়গার উপর আবার রং করুন। Alt কিছু সরায়।

# Color chart camera profiles. The editable default profile name and the made
# profile's name are raw persisted values and stay verbatim. Unknown chart
# diagnostics appear only as technical details.
develop-chart-new-profile = একটি রঙের চার্ট থেকে নতুন প্রোফাইল…
develop-chart-new-profile-hint = 24টি প্যাচ সহ একটি রঙের চার্টের ছবি থেকে আপনার ক্যামেরার জন্য একটি প্রোফাইল তৈরি করুন, যেমন Calibrite ColorChecker Passport Photo 2
develop-chart-not-found = কোনো রঙের চার্ট পাওয়া যায়নি। কোণগুলো এর প্যাচে সরান
develop-error-chart-search = রঙের চার্ট খুঁজতে ব্যর্থ: { $technical-details }
develop-chart-title = একটি রঙের চার্ট থেকে প্রোফাইল
develop-chart-searching = চার্ট খোঁজা হচ্ছে…
# { $before } and { $after } are the raw formatted average color differences.
develop-chart-difference = এই ছবিতে গড় রঙের পার্থক্য: প্রোফাইল ছাড়া { $before } এবং সহ { $after }
develop-chart-difference-hint = হোয়াইট ব্যালেন্স সংশোধিত 24টি প্যাচে পরিমাপ করা (CIEDE2000)। প্রায় 1 কষ্টে দৃশ্যমান
# { $best } is the raw formatted achievable difference.
develop-chart-cast-warning = ⚠ ক্যামেরার হোয়াইট ব্যালেন্স এই আলোর সাথে মেলে না। আপনি যদি ক্যামেরায় এটি সেট করেন এবং আবার ছবি তোলেন, পার্থক্য { $best } হতে পারে
# { $kind } is a stable select key of the chart problem, not display text. The
# four domain branches keep the exact warning messages; `other` is for
# unstructured errors and shows the raw diagnostic as technical details.
develop-chart-problem = { $kind ->
    [not-found] ⚠ চার্টটি এই জায়গায় নেই। কোণগুলো 24টি রঙের প্যাচেরগুলোতে সরান
    [too-bright] ⚠ সাদা প্যাচ পরিমাপ করার জন্য খুব উজ্জ্বল। কম এক্সপোজারে ছবি তুলুন
    [too-dark] ⚠ চার্টটি খুব গাঢ়। বেশি এক্সপোজারে ছবি তুলুন
    [unusable] ⚠ এই রঙগুলোর সাথে কোনো প্রোফাইল মেলে না। প্রতিফলন ছাড়া সমান আলোতে ছবি তুলুন
   *[other] ⚠ { $technical-details }
}
develop-chart-move-corners = কোণগুলো 24টি রঙের প্যাচেরগুলোতে সরান
develop-chart-name = নাম
develop-chart-set-wb = হোয়াইট ব্যালেন্স সেট করুন
develop-chart-set-wb-hint = এই ছবিতে ধূসর প্যাচগুলোকে ধূসর করে
develop-chart-set-exposure = এক্সপোজার সেট করুন
develop-chart-set-exposure-hint = ধূসর প্যাচগুলোকে তারা যে আলো প্রতিফলিত করে তা দেয়, মধ্যম ধূসরের জন্য 18%
develop-chart-make-profile = প্রোফাইল তৈরি করুন
develop-chart-find-again = আবার খুঁজুন
# { $name } is the raw made-profile name.
develop-chart-profile-made = প্রোফাইল “{ $name }” তৈরি করা হয়েছে। আপনি এটি এই আলোতে অন্যান্য ছবিতে কপি করতে পারেন
# { $kind } is a stable select key of the chart problem, not display text. The
# four domain branches keep "Failed to make the profile: <problem>" exactly;
# `other` shows the raw diagnostic as technical details. This is the status-bar
# operation error, distinct from the canvas warning develop-chart-problem.
develop-error-chart-profile = { $kind ->
    [not-found] প্রোফাইল তৈরি করতে ব্যর্থ: চার্টটি এই জায়গায় নেই। কোণগুলো 24টি রঙের প্যাচেরগুলোতে সরান
    [too-bright] প্রোফাইল তৈরি করতে ব্যর্থ: সাদা প্যাচ পরিমাপ করার জন্য খুব উজ্জ্বল। কম এক্সপোজারে ছবি তুলুন
    [too-dark] প্রোফাইল তৈরি করতে ব্যর্থ: চার্টটি খুব গাঢ়। বেশি এক্সপোজারে ছবি তুলুন
    [unusable] প্রোফাইল তৈরি করতে ব্যর্থ: এই রঙগুলোর সাথে কোনো প্রোফাইল মেলে না। প্রতিফলন ছাড়া সমান আলোতে ছবি তুলুন
   *[other] প্রোফাইল তৈরি করতে ব্যর্থ: { $technical-details }
}
# Raw fallback when a non-chart ServiceError has no shared structured mapping.
develop-error-chart-profile-fallback = প্রোফাইল তৈরি করতে ব্যর্থ: { $technical-details }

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
    [standard] স্ট্যান্ডার্ড
    [neutral] নিউট্রাল
    [flat] ফ্ল্যাট
    [linear] লিনিয়ার
    [embedded] ছবি থেকে
   *[file] { $name }
}
develop-profile-hint = { $profile ->
    [standard] ক্যামেরার সাথে মানানসই রঙ এবং কনট্রাস্ট
    [neutral] কম কনট্রাস্ট, গাঢ় ও উজ্জ্বল এলাকায় আরও বিবরণ সহ
    [flat] কম কনট্রাস্ট, আপনার নিজস্ব সম্পাদনার শুরু হিসেবে
    [linear] যেমন পরিমাপ করা হয়েছিল সেই আলো, যা গাঢ় দেখায়
    [embedded] ক্যামেরা বা অন্য অ্যাপ্লিকেশন যে প্রোফাইল সংরক্ষণ করেছে
   *[file] একটি ইম্পোর্ট করা প্রোফাইল
}
# { $camera-kind } is "known" with the raw camera name in { $camera }, or "any".
develop-profile-imported-hint = { $camera-kind ->
    [known] { $camera }-এর জন্য একটি ইম্পোর্ট করা প্রোফাইল
   *[any] যেকোনো ক্যামেরার জন্য একটি ইম্পোর্ট করা প্রোফাইল
}

# Copy, paste, reset, and profile choice in the Develop toolbar and the Library
# edits menu. RAW is a technical token.
develop-copy-edits = সম্পাদনা কপি করুন
develop-copy-edits-hint = এই ছবির সমন্বয়, লুক এবং ক্যামেরা প্রোফাইল কপি করুন। এর লেয়ার, ক্রপ, লেন্স সংশোধন এবং মেরামত নয়
develop-paste-edits = সম্পাদনা পেস্ট করুন
develop-paste-edits-hint = এই ছবির জন্য কপি করা সমন্বয় ব্যবহার করুন
develop-paste-edits-disabled-hint = আগে অন্য ছবির সম্পাদনা কপি করুন
develop-paste-edits-hint-selection = সকল নির্বাচিত ছবির জন্য কপি করা সম্পাদনা ব্যবহার করুন
develop-paste-edits-disabled-hint-selection = আগে একটি ছবির সম্পাদনা কপি করুন
develop-paste-repairs = মেরামত পেস্ট করুন
develop-use-preset-menu = প্রিসেট ব্যবহার করুন
develop-reset-edits = সম্পাদনা রিসেট করুন…
develop-camera-profile-menu = ক্যামেরা প্রোফাইল
develop-camera-profile-disabled-hint = শুধু RAW ছবির ক্যামেরা প্রোফাইল আছে
# { $count } is the numeric number of copied settings.
develop-status-copied-settings = { $count ->
    [one] { $count }টি সেটিং
   *[other] { $count }টি সেটিং
} কপি করা হয়েছে
develop-status-nothing-to-copy = কপি করার মতো এই ছবিতে কোনো সমন্বয় নেই
develop-error-copy-edits = সমন্বয় কপি করতে ব্যর্থ: { $technical-details }
develop-status-nothing-to-paste = পেস্ট করার কিছু নেই। আগে একটি ছবির সম্পাদনা কপি করুন
develop-error-change-edits = সম্পাদনা পরিবর্তন করতে ব্যর্থ: { $technical-details }
# { $count } is the numeric number of photos being checked.
develop-status-checking-profile = { $count ->
    [one] { $count }টি ছবি
   *[other] { $count }টি ছবি
}-এর জন্য ক্যামেরা প্রোফাইল পরীক্ষা করা হচ্ছে…
develop-error-check-profile = ক্যামেরা প্রোফাইল পরীক্ষা করতে ব্যর্থ: { $technical-details }

# The result of a change of edits, mapped from the owned PendingOperation
# descriptor in edit_presets.rs. { $changed }, { $unfit }, and { $failed } are
# numeric arguments with their own plurals; { $unfit-kind } and { $failed-kind }
# are stable select keys ("zero"/"nonzero") that include or omit the complete
# clauses. { $settings } is the numeric number of pasted settings; { $name } is
# the raw camera-profile or preset name.
develop-status-pasted = { $settings ->
    [one] { $settings }টি সেটিং
   *[other] { $settings }টি সেটিং
} পেস্ট করা হয়েছে { $changed ->
    [one] { $changed }টি ছবি
   *[other] { $changed }টি ছবি
}-এ{ $unfit-kind ->
    [zero] { "" }
   *[nonzero] { ". " }{ $unfit ->
        [one] { $unfit }টি ছবি
       *[other] { $unfit }টি ছবি
    } ক্যামেরা প্রোফাইল ব্যবহার করতে পারে না
}{ $failed-kind ->
    [zero] { "" }
   *[nonzero] { ". " }{ $failed ->
        [one] { $failed }টি ছবি
       *[other] { $failed }টি ছবি
    } ব্যর্থ
}
develop-status-profile-used = { $changed ->
    [one] { $changed }টি ছবি
   *[other] { $changed }টি ছবি
}-এর জন্য ক্যামেরা প্রোফাইল “{ $name }” ব্যবহৃত{ $unfit-kind ->
    [zero] { "" }
   *[nonzero] { ". " }{ $unfit ->
        [one] { $unfit }টি ছবি
       *[other] { $unfit }টি ছবি
    } ক্যামেরা প্রোফাইল ব্যবহার করতে পারে না
}{ $failed-kind ->
    [zero] { "" }
   *[nonzero] { ". " }{ $failed ->
        [one] { $failed }টি ছবি
       *[other] { $failed }টি ছবি
    } ব্যর্থ
}
develop-status-preset-used = { $changed ->
    [one] { $changed }টি ছবি
   *[other] { $changed }টি ছবি
}-এর জন্য “{ $name }” ব্যবহৃত{ $unfit-kind ->
    [zero] { "" }
   *[nonzero] { ". " }{ $unfit ->
        [one] { $unfit }টি ছবি
       *[other] { $unfit }টি ছবি
    } ক্যামেরা প্রোফাইল ব্যবহার করতে পারে না
}{ $failed-kind ->
    [zero] { "" }
   *[nonzero] { ". " }{ $failed ->
        [one] { $failed }টি ছবি
       *[other] { $failed }টি ছবি
    } ব্যর্থ
}
develop-status-reset = { $changed ->
    [one] { $changed }টি ছবি
   *[other] { $changed }টি ছবি
} রিসেট করা হয়েছে{ $unfit-kind ->
    [zero] { "" }
   *[nonzero] { ". " }{ $unfit ->
        [one] { $unfit }টি ছবি
       *[other] { $unfit }টি ছবি
    } ক্যামেরা প্রোফাইল ব্যবহার করতে পারে না
}{ $failed-kind ->
    [zero] { "" }
   *[nonzero] { ". " }{ $failed ->
        [one] { $failed }টি ছবি
       *[other] { $failed }টি ছবি
    } ব্যর্থ
}
# When nothing changed, the operation does not appear. { $unfit-kind } chooses
# between the two bases; the failed clause follows either.
develop-status-nothing-changed = { $unfit-kind ->
    [zero] কিছু পরিবর্তন হয়নি। ছবিগুলো ইতিমধ্যে তেমন দেখায়
   *[nonzero] কিছু পরিবর্তন হয়নি। { $unfit ->
        [one] { $unfit }টি ছবি
       *[other] { $unfit }টি ছবি
    } ক্যামেরা প্রোফাইল ব্যবহার করতে পারে না
}{ $failed-kind ->
    [zero] { "" }
   *[nonzero] { ". " }{ $failed ->
        [one] { $failed }টি ছবি
       *[other] { $failed }টি ছবি
    } ব্যর্থ
}

# The reset confirmation, with complete title, text, and accept messages.
# { $count } is the numeric number of photos to reset.
develop-reset-question = { $count ->
    [one] { $count }টি ছবি
   *[other] { $count }টি ছবি
}-এর সম্পাদনা রিসেট করবেন?
develop-reset-text = সমন্বয়, লেয়ার, ক্রপ এবং মেরামত সরানো হয়। Develop-এ প্রতিটি ছবির ইতিহাস আগের সম্পাদনা রাখে।
develop-reset-accept = সম্পাদনা রিসেট করুন

# The presets panel and its save and manage dialogs. DialogCancel is shared;
# the action labels are scoped to the Develop dialogs.
develop-presets-title = প্রিসেট
develop-save-as-preset = প্রিসেট হিসেবে সংরক্ষণ…
develop-save-as-preset-hint = অন্যান্য ছবির জন্য সমন্বয় এবং লুক সংরক্ষণ করুন
develop-save-as-preset-disabled-hint = সংরক্ষণ করার মতো এই ছবিতে কোনো সমন্বয় নেই
develop-rename-or-delete = নাম পরিবর্তন বা মুছুন…
develop-no-presets = কোনো সংরক্ষিত প্রিসেট নেই
develop-save-preset-title = প্রিসেট হিসেবে সংরক্ষণ
develop-preset-name-hint = নাম
develop-preset-replace-warning = এটি একই নামের প্রিসেট প্রতিস্থাপন করে
develop-action-save = সংরক্ষণ
develop-action-replace = প্রতিস্থাপন
develop-action-rename = নাম পরিবর্তন
develop-action-delete = মুছুন
develop-action-close = বন্ধ
develop-action-import = ইম্পোর্ট…
develop-action-export = এক্সপোর্ট…
develop-action-export-all = সব এক্সপোর্ট…
# { $name } is the raw preset name.
develop-status-preset-saved = প্রিসেট “{ $name }” সংরক্ষিত হয়েছে
# { $name } is the raw new preset name.
develop-status-preset-renamed = প্রিসেটের নাম “{ $name }” রাখা হয়েছে
develop-status-preset-name-taken = এই নামে ইতিমধ্যে একটি প্রিসেট আছে
develop-error-preset-rename = প্রিসেটের নাম পরিবর্তন করতে ব্যর্থ: { $technical-details }
# { $name } is the raw deleted preset name.
develop-status-preset-deleted = প্রিসেট “{ $name }” মুছে ফেলা হয়েছে
develop-error-import-presets-save = ইম্পোর্ট প্রিসেট সংরক্ষণ করতে ব্যর্থ: { $technical-details }
develop-error-presets-save = প্রিসেট সংরক্ষণ করতে ব্যর্থ: { $technical-details }
# A standalone count label beside a preset name in the manage list, formatted
# immediately for that widget, never embedded in a status sentence.
develop-setting-count = { $count ->
    [one] { $count }টি সেটিং
   *[other] { $count }টি সেটিং
}

# The shared manage list of preset_dialog.rs.
develop-manage-empty = কিছুই সংরক্ষিত নেই
develop-rename-disabled-hint = একটি নাম লিখুন যা এখনও ব্যবহৃত হয়নি

# Layer templates: the toolbar menu, the dialogs, the reports, and the
# mask-doubt signs. Template names and paths are raw values; raw name lists are
# joined only as raw list values when the status is rendered.
develop-add-layer-template-menu = লেয়ার টেমপ্লেট যোগ করুন
develop-templates-menu = টেমপ্লেট
develop-templates-menu-hint = কয়েকটি ছবিতে একই লেয়ার ব্যবহার করুন
develop-no-templates = এখনও কোনো টেমপ্লেট নেই
develop-save-as-template = টেমপ্লেট হিসেবে সংরক্ষণ…
develop-save-as-template-hint = অন্যান্য ছবিতে ব্যবহার করতে মাস্ক সহ লেয়ার সংরক্ষণ করুন
develop-save-as-template-disabled-hint = এই ছবিতে কোনো লেয়ার নেই
develop-manage-templates = টেমপ্লেট পরিচালনা করুন…
# { $count } is the numeric number of layers the template adds.
develop-template-add-hint = { $count ->
    [one] { $count }টি লেয়ার
   *[other] { $count }টি লেয়ার
} যোগ করুন
# A standalone count label beside a template name in the manage list, formatted
# immediately for that widget, never embedded in a status sentence.
develop-layer-count = { $count ->
    [one] { $count }টি লেয়ার
   *[other] { $count }টি লেয়ার
}
# { $doubt } is a stable select key of the mask doubt; the click instruction is
# part of the complete hint message, after the line break.
develop-mask-doubt-hint = { $doubt ->
    [painted] এই মাস্ক অন্য ছবির জন্য আঁকা হয়েছিল। এটি মানানসই কিনা পরীক্ষা করুন
    [found-subject] এটি এই ছবিতে আবার খোঁজা হয়েছিল। এটি সঠিক এলাকা কিনা পরীক্ষা করুন
   *[missing-subject] এই ছবিতে উপযুক্ত কিছু পাওয়া যায়নি, তাই লেয়ারটি লুকানো। এর এলাকা বেছে নিন, তারপর লেয়ার দেখান
}.{ "\\u000A" }এই চিহ্ন সরাতে ক্লিক করুন।
# { $added } and { $missing } are numeric; { $missing-kind } and { $check-kind }
# are stable select keys ("zero"/"nonzero") for the complete clauses.
develop-status-layers-added = { $added ->
    [one] { $added }টি লেয়ার
   *[other] { $added }টি লেয়ার
} যোগ করা হয়েছে{ $missing-kind ->
    [zero] { "" }
   *[nonzero] { ". " }{ $missing ->
        [one] মিলে যাওয়া এলাকা ছাড়া { $missing }টি লেয়ার লুকানো
       *[other] মিলে যাওয়া এলাকা ছাড়া { $missing }টি লেয়ার লুকানো
    }
}{ $check-kind ->
    [zero] { "" }
   *[nonzero] { ". " }⚠ দিয়ে চিহ্নিত মাস্ক পরীক্ষা করুন
}
develop-layer-templates-title = লেয়ার টেমপ্লেট
# { $name } is the raw template name.
develop-status-template-saved = টেমপ্লেট “{ $name }” সংরক্ষিত হয়েছে
# { $name } is the raw new template name.
develop-status-template-renamed = টেমপ্লেটের নাম “{ $name }” রাখা হয়েছে
# { $name } is the raw deleted template name.
develop-status-template-deleted = টেমপ্লেট “{ $name }” মুছে ফেলা হয়েছে
develop-status-no-layers-to-save = সংরক্ষণ করার মতো কোনো লেয়ার নেই
develop-error-template-save = টেমপ্লেট সংরক্ষণ করতে ব্যর্থ: { $technical-details }
develop-error-templates-save = টেমপ্লেট সংরক্ষণ করতে ব্যর্থ: { $technical-details }
develop-error-templates-import = লেয়ার টেমপ্লেট ইম্পোর্ট করতে ব্যর্থ: { $technical-details }
# { $count } is the numeric number of imported templates; { $path } is the raw
# path; { $renamed-kind } and { $mask-check-kind } are stable select keys;
# { $names } are the raw final template names, joined only at render.
develop-status-templates-imported = { $path } থেকে { $count ->
    [one] { $count }টি টেমপ্লেট
   *[other] { $count }টি টেমপ্লেট
} ইম্পোর্ট করা হয়েছে{ $renamed-kind ->
    [zero] { "" }
   *[nonzero] { ". " }সাংঘর্ষিক নাম পরিবর্তন করা হয়েছে; চূড়ান্ত নাম: { $names }
}{ $mask-check-kind ->
    [zero] { "" }
   *[nonzero] { ". " }প্রয়োগ করার পর ⚠ চিহ্নিত মাস্ক পরীক্ষা করুন
}
develop-status-template-gone = একটি টেমপ্লেট আর সংরক্ষিত নেই
# { $count } is the numeric number of exported templates; { $path } is raw.
develop-status-templates-exported = { $path }-এ { $count ->
    [one] { $count }টি টেমপ্লেট
   *[other] { $count }টি টেমপ্লেট
} এক্সপোর্ট করা হয়েছে
develop-error-templates-export = লেয়ার টেমপ্লেট এক্সপোর্ট করতে ব্যর্থ: { $technical-details }
# { $name } is the raw template name.
develop-status-adding-template = “{ $name }” যোগ করা হচ্ছে…
# { $name } is the raw template name; { $count } is the numeric photo count.
develop-status-adding-template-to = { $count ->
    [one] { $count }টি ছবি
   *[other] { $count }টি ছবি
}-এ “{ $name }” যোগ করা হচ্ছে…
develop-error-add-layers = লেয়ার যোগ করতে ব্যর্থ: { $technical-details }
# { $changed }, { $check }, and { $failed } are numeric; { $check-kind } and
# { $failed-kind } are stable select keys ("zero"/"nonzero").
develop-status-templates-added = { $changed ->
    [one] { $changed }টি ছবি
   *[other] { $changed }টি ছবি
}-এ লেয়ার যোগ করা হয়েছে{ $check-kind ->
    [zero] { "" }
   *[nonzero] { ". " }Develop-এ ⚠ দিয়ে চিহ্নিত { $check ->
        [one] { $check }টি ছবি
       *[other] { $check }টি ছবি
    }-এর মাস্ক পরীক্ষা করুন
}{ $failed-kind ->
    [zero] { "" }
   *[nonzero] { ". " }{ $failed ->
        [one] { $failed }টি ছবি
       *[other] { $failed }টি ছবি
    } ব্যর্থ
}
# The app-supplied filter name of the native template file dialogs. The default
# filename payloads stay unchanged raw values.
develop-template-file-filter = লেয়ার টেমপ্লেট
develop-save-template-title = লেয়ার টেমপ্লেট হিসেবে সংরক্ষণ
develop-template-name-hint = নাম, যেমন Portrait
# { $count } is the raw numeric number of selected layers.
develop-template-only-selected = শুধু নির্বাচিতগুলো ({ $count })
# { $count } is the raw numeric number of all layers.
develop-template-whole-stack = পুরো স্ট্যাক ({ $count })
develop-template-masks-note = মাস্কও সংরক্ষিত হয়। বিষয়, মানুষ এবং আকাশ প্রতিটি ছবিতে আবার খোঁজা হয়।
develop-template-replace-warning = এটি একই নামের টেমপ্লেট প্রতিস্থাপন করে

# The lens panel. Lens names, camera names, and diagnostics are raw values and
# stay verbatim. Unit suffixes (" mm", "f/…") and the numeric slider formats
# stay raw, like the other Develop units. The *-kind arguments are stable
# select keys, so each text is one complete message whose branches a
# translation can reword.
develop-lens-correct = লেন্স সংশোধন করুন
develop-lens-correct-hint = তুলনা করতে বন্ধ করুন। সেটিংস রাখা হয়।
develop-lens-profile-title = প্রোফাইল
develop-lens-manual-title = ম্যানুয়াল
develop-lens-reset = রিসেট
develop-lens-fringes-title = উজ্জ্বল প্রান্তে ফ্রিঞ্জ
develop-lens-zoom-hint = এটি বিচার করতে 100% এ জুম করুন।
develop-lens-applies-hint = সকল লেয়ারের আগে পুরো ছবিতে প্রয়োগ হয়।
# Slider labels shared by the manual group and the profile amounts.
develop-lens-distortion = বিকৃতি
develop-lens-corners = কোণ
develop-lens-red-cyan = লাল / সায়ান
develop-lens-blue-yellow = নীল / হলুদ
develop-lens-purple = বেগুনি
develop-lens-green = সবুজ
develop-lens-use-profile = লেন্স প্রোফাইল ব্যবহার করুন
develop-lens-use-profile-hint = Lensfun থেকে, একটি ইম্পোর্ট করা XML প্রোফাইল, বা ছবি নিজেই
develop-lens-choose = লেন্স বেছে নিন…
# The hover text of the Import… button (develop-action-import).
develop-lens-import-hint = Lensfun XML বা XML.GZ লেন্স প্রোফাইল ইম্পোর্ট করুন
develop-lens-source-database = ডাটাবেস
develop-lens-source-database-hint = Lensfun থেকে, বা আপনি যে প্রোফাইল ইম্পোর্ট করেছেন
develop-lens-source-embedded = ছবি থেকে
# Also the weak text below an embedded profile; same words, one message.
develop-lens-source-embedded-hint = ক্যামেরা দ্বারা ছবিতে সংরক্ষিত
# { $name } is the raw detected lens name.
develop-lens-found = পাওয়া গেছে: { $name }
develop-lens-photo-contains-profile = ছবিতে একটি প্রোফাইল রয়েছে।
# { $stored-kind } is "known" with the raw stored lens name in { $lens }, or
# "unknown" without one.
develop-lens-not-found = { $stored-kind ->
    [known] নিশ্চিতভাবে পাওয়া যায়নি: { $lens }
   *[unknown] ছবিতে লেন্সের নাম নেই।
}
develop-lens-finished-photo-hint = অনেক ক্যামেরা ইতিমধ্যে শেষ ছবি সংশোধন করে। প্রথমে সোজা রেখা পরীক্ষা করুন।
develop-lens-search-hint = খুঁজুন, যেমন: 24-70 2.8
# { $source } is a stable select key ("imported"/"lensfun"); { $name } is the
# raw lens name, shown verbatim by both branches.
develop-lens-choice-name = { $source ->
    [imported] { $name } (ইম্পোর্ট করা)
   *[lensfun] { $name }
}
# { $found-kind } is a stable select key ("none"/"some"/"capped"); { $count }
# and { $shown } are numeric.
develop-lens-search-count = { $found-kind ->
    [none] কোনো লেন্স পাওয়া যায়নি
    [some] { $count }টি পাওয়া গেছে
   *[capped] { $count }টির মধ্যে { $shown }টি দেখানো
}
develop-lens-focal-length-hint = ফোকাল দৈর্ঘ্য
develop-lens-aperture-hint = অ্যাপারচার। গাঢ় কোণ সংশোধন করতে প্রয়োজন
# { $profile-kind } is a stable select key ("embedded"/"database").
develop-lens-amount-missing-hint = { $profile-kind ->
    [embedded] ছবিতে এটি নেই, বা জানা ফর্মে নেই
   *[database] এই লেন্সের জন্য পরিমাপ করা হয়নি
}
develop-lens-remove-fringes = রঙের ফ্রিঞ্জ সরান
develop-error-lens-correction = এই লেন্স সংশোধন ব্যবহার করা যাচ্ছে না: { $technical-details }
develop-status-lens-profile-unusable = এই লেন্স প্রোফাইল এই ছবির জন্য ব্যবহার করা যাচ্ছে না
develop-error-lens-profiles-import = লেন্স প্রোফাইল ইম্পোর্ট করতে ব্যর্থ: { $technical-details }
# The app-supplied filter name of the native lens-profile file dialog.
develop-lens-file-filter = Lensfun XML প্রোফাইল
develop-status-lens-profile-already-imported = এই লেন্স প্রোফাইল ফাইল ইতিমধ্যে ইম্পোর্ট করা হয়েছে
# The structured import report. { $added } and { $more } are numeric;
# { $renamed-shape } is a stable select key ("none"/"one"/"two"/"three"/
# "more") that selects how many raw old/new name pairs the message shows, so
# no renamed list is flattened into an English string. The string literals
# keep the exact spaces and punctuation of the previous status.
develop-status-lens-profiles-imported = { $added ->
    [one] { $added }টি লেন্স প্রোফাইল এন্ট্রি
   *[other] { $added }টি লেন্স প্রোফাইল এন্ট্রি
} ইম্পোর্ট করা হয়েছে{ $renamed-shape ->
    [none] { "" }
    [one] { "; নাম পরিবর্তন করা " }“{ $old-1 }” → “{ $new-1 }”
    [two] { "; নাম পরিবর্তন করা " }“{ $old-1 }” → “{ $new-1 }”, “{ $old-2 }” → “{ $new-2 }”
    [three] { "; নাম পরিবর্তন করা " }“{ $old-1 }” → “{ $new-1 }”, “{ $old-2 }” → “{ $new-2 }”, “{ $old-3 }” → “{ $new-3 }”
   *[more] { "; নাম পরিবর্তন করা " }“{ $old-1 }” → “{ $new-1 }”, “{ $old-2 }” → “{ $new-2 }”, “{ $old-3 }” → “{ $new-3 }”, এবং আরও { $more }টি
}

# The look panel. Look and profile names, camera names, and diagnostics are
# raw values and stay verbatim. Camera-profile presentation reuses the shared
# develop-profile-* messages through develop::profile_text.
develop-look-profile-label = ক্যামেরা প্রোফাইল
develop-look-profile-label-hint = ক্যামেরা যে আলো পরিমাপ করেছে তা কীভাবে রঙ হয়
# The raw file diagnostic is identified as technical details.
develop-look-profile-not-used = ⚠ প্রোফাইল ব্যবহৃত হয় না: { $technical-details }
# { $camera } is the raw camera name.
develop-look-default-for-camera = { $camera } থেকে নতুন ছবির জন্য ব্যবহার করুন
# { $group } is a stable select key ("color"/"film"/"cinema"/"black-white"/
# "imported") of the look group, never the translated label.
develop-look-group = { $group ->
    [color] রঙ
    [film] ফিল্ম
    [cinema] সিনেমা
    [black-white] B&W
   *[imported] ইম্পোর্ট করা
}
develop-look-empty-hint = এখানে ব্যবহার করতে রঙের টেবিল (.cube) ইম্পোর্ট করুন।
# The hover text of the Import… button (develop-action-import).
develop-look-import-button-hint = রঙের টেবিল (.cube) এবং ক্যামেরা প্রোফাইল (.dcp)
# { $name } is the raw look name; the raw file diagnostic is identified as
# technical details.
develop-look-not-used = ⚠ “{ $name }” ব্যবহৃত হয় না: { $technical-details }
develop-look-amount = পরিমাণ
# The display name of the tile that stands for the photo without a look. The
# functional name of that synthetic look stays unchanged.
develop-look-none = কিছুই না
# { $look-kind } is "none" or "some" with the raw look name in { $name }.
develop-look-section-title = { $look-kind ->
    [none] লুক
   *[some] লুক: { $name }
}
develop-look-remove-from-list = তালিকা থেকে সরান
# { $name } is the raw shown name of the imported file. This text came from a
# Rust line-continuation literal; the whitespace is byte-identical.
develop-look-remove-hint = তালিকা থেকে “{ $name }” সরান। এটি ব্যবহার করে এমন ছবি যেমন আছে তেমনই থাকে, এবং আপনি এটি আবার ইম্পোর্ট করতে পারেন
develop-error-look-previews = লুক দেখাতে ব্যর্থ: { $technical-details }
develop-error-look-list-store = লুকের তালিকা সংরক্ষণ করতে ব্যর্থ: { $technical-details }
develop-error-look-import = লুক ইম্পোর্ট করতে ব্যর্থ: { $technical-details }
# The structured import status. { $kind } is a stable select key
# ("look"/"profile-camera"/"profile"); { $name } and { $camera } are raw
# values shown verbatim by the branches that use them.
develop-status-look-imported = { $kind ->
    [look] লুক “{ $name }” ইম্পোর্ট করা হয়েছে
    [profile-camera] { $camera }-এর জন্য প্রোফাইল “{ $name }” ইম্পোর্ট করা হয়েছে
   *[profile] প্রোফাইল “{ $name }” ইম্পোর্ট করা হয়েছে
}
# The app-supplied filter name of the native look file dialog.
develop-look-file-filter = লুক এবং ক্যামেরা প্রোফাইল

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
develop-layers-add-menu = + লেয়ার
develop-layers-add-question = কোন এলাকা পরিবর্তন করা উচিত?
develop-layers-whole-photo = পুরো ছবি
develop-layers-add-menu-hint = পুরো ছবি বা এর একটি অংশের জন্য সকল সমন্বয় সহ একটি লেয়ার যোগ করুন
develop-layers-action-group = গ্রুপ
develop-layers-action-duplicate = নকল
develop-layers-action-ungroup = গ্রুপ ভাঙুন
develop-layers-save-as-template = টেমপ্লেট হিসেবে সংরক্ষণ…
# The toolbar button hints, combined with their shortcut by shortcut-hint.
develop-layers-group-hint = নির্বাচিত লেয়ার গ্রুপ করুন
develop-layers-duplicate-hint = নির্বাচিত লেয়ার নকল করুন
develop-layers-delete-hint = নির্বাচিত লেয়ার মুছুন
develop-layers-select-first-hint = আগে একটি লেয়ার নির্বাচন করুন
develop-layers-nodes-toggle = নোড
develop-layers-nodes-toggle-hint = লেয়ার এবং মাস্ক সংযুক্ত নোড হিসেবে দেখান, লেয়ারগুলোর মধ্যে মাস্ক সরাতে
# Also the hover text of the background node in the node view.
develop-layers-background-hint = পুরো ছবি সমন্বয় করুন
# Also the plain hover text of the eye button in the node view.
develop-layers-show-hide = দেখান বা লুকান
# { $collapsed-kind } is a stable select key ("collapsed"/"expanded").
develop-layers-group-visibility-hint = { $collapsed-kind ->
    [collapsed] এই গ্রুপের লেয়ার দেখান
   *[expanded] এই গ্রুপের লেয়ার লুকান
}
develop-layers-color-tag-hint = রঙ পরিবর্তন করুন
develop-layers-move-down-hint = নিচে সরান
develop-layers-move-up-hint = উপরে সরান
# { $modifiers } is the raw formatted command modifier of the platform. The
# newline is byte-identical to the previous literal.
develop-layers-name-hint = নাম পরিবর্তন করতে ডাবল-ক্লিক করুন, আরও জন্য রাইট-ক্লিক করুন।{ "\\u000A" }{ $modifiers }+click এবং Shift+click কয়েকটি লেয়ার নির্বাচন করে।
develop-layers-opacity = স্বচ্ছতা
develop-layers-blend-mode = ব্লেন্ড মোড
# { $count } is the numeric number of layers in the group.
develop-layers-group-count = { $count ->
    [one] { $count }টি লেয়ার
   *[other] { $count }টি লেয়ার
} সহ গ্রুপ
develop-layers-add-for = এর জন্য একটি লেয়ার যোগ করুন

# The mask section, the mask shape settings, and the brush settings.
develop-layers-add-area-menu = + এলাকা
develop-layers-add-area-hint = এই লেয়ারের মাস্কে একটি এলাকা যোগ করুন
develop-layers-show-mask = মাস্ক দেখান
develop-layers-show-mask-hint = মাস্ক করা এলাকা লাল রং করুন। কোনো পরিবর্তন ছাড়া লেয়ার সর্বদা এটি দেখায়
develop-layers-whole-photo-mask-note = লেয়ারটি পুরো ছবি পরিবর্তন করে।
develop-layers-edit-mask-hint = এই মাস্ক সম্পাদনা করুন
develop-layers-remove-hint = সরান
develop-layers-feather = ফেদার
develop-layers-edge-smoothness = প্রান্তের মসৃণতা
develop-layers-edge-smoothness-hint = উজ্জ্বলতা ও রঙের রেঞ্জে নয়েজ এবং সূক্ষ্ম টেক্সচার উপেক্ষা করুন
develop-layers-density = ঘনত্ব
develop-layers-invert = উল্টান
develop-layers-linear-gradient-note = ছবিতে হ্যান্ডেল টেনে আনুন। পূর্ণ প্রভাব সবুজে শুরু হয়।
develop-layers-radial-gradient-note = ছবিতে হ্যান্ডেল টেনে আনুন: সবুজ সরায়, লাল আকার পরিবর্তন করে, নীল ঘোরায়।
develop-layers-brush-paint = রং করুন
develop-layers-brush-paint-hint = মাস্কে যোগ করুন
develop-layers-brush-erase = মুছুন
develop-layers-brush-erase-hint = মাস্ক থেকে সরান (বা রং করার সময় Alt চেপে ধরুন)
develop-layers-brush-clear = মুছুন
develop-layers-darkest = সবচেয়ে গাঢ়
develop-layers-brightest = সবচেয়ে উজ্জ্বল
# Also the smoothness slider of the color range in the area tools.
develop-layers-smoothness = মসৃণতা
# Also the pick label of the color range in the area tools.
develop-layers-pick-from-photo = ছবি থেকে বেছে নিন
develop-layers-pick-luminance-hint = সেখানে উজ্জ্বলতা নির্বাচন করতে ছবিতে ক্লিক করুন
# This text came from a Rust line-continuation literal; the whitespace is
# byte-identical to the previous text.
develop-layers-subject-note = রঙ দ্বারা নির্বাচিত। কিছু অনুপস্থিত থাকলে, Subject টুল দিয়ে অন্য বক্স আঁকুন, বা ব্রাশ দিয়ে রং করুন।
# Also the weak note of the people mask in the people tool.
develop-layers-sky-note = কিছু অনুপস্থিত বা বেশি থাকলে, একটি ব্রাশ যোগ করুন।
develop-layers-brush-size = আকার
develop-layers-brush-hardness = কঠিনতা
develop-layers-brush-strength = শক্তি
develop-layers-pen-pressure = পেনের চাপ
develop-layers-brush-note = রং করতে ছবিতে টেনে আনুন। [ এবং ] আকার পরিবর্তন করে।

# The area tools: the color range and the canvas note of the active tool.
develop-areas-remove-color-hint = সরাতে ক্লিক করুন
develop-areas-pick-color-hint = ছবির একটি রঙে ক্লিক করুন। Shift+click অন্য রঙ যোগ করে
develop-areas-tolerance = সহনশীলতা
# { $note } is a stable select key of the canvas note.
develop-canvas-note = { $note ->
    [camera-jpeg] ক্যামেরার JPEG
    [before] আগে
    [guides] খাড়া বা অনুভূমিক হওয়া উচিত এমন প্রান্ত বরাবর রেখা আঁকুন
    [repair] একটি দাগ বা লাল চোখে ক্লিক করুন, বা এর উপর রং করুন
    [brush-dodge] হালকা করতে রং করুন। Alt এটি ফিরিয়ে নেয়
    [brush-burn] গাঢ় করতে রং করুন। Alt এটি ফিরিয়ে নেয়
    [brush] রং করুন। Alt মুছে দেয়
    [linear] পূর্ণ প্রভাব থেকে যেখানে শেষ হয় সেখানে টেনে আনুন
    [radial] কেন্দ্র থেকে প্রান্তে টেনে আনুন
    [luminance] নির্বাচন করতে উজ্জ্বলতায় ক্লিক করুন
    [range-color] নির্বাচন করতে রঙে ক্লিক করুন। Shift+click অন্য রঙ যোগ করে
    [hue] একটি রঙে ক্লিক করুন, বা রঙের হুইলে বেছে নিন
    [subject] পুরো বিষয়ের চারপাশে একটি বক্স আঁকুন
    [mixer-color] পরিবর্তন করতে রঙে ক্লিক করুন
    [grey] ধূসর হওয়া উচিত এমন কিছুতে ক্লিক করুন
   *[color-chart] কোণগুলো 24টি রঙের প্যাচেরগুলোতে সরান
}

# The people tool and the retouch menu. The part and retouch names that are
# stored as layer names stay raw through parts_name and Retouch::name; these
# selects are the display mapping with stable keys.
# { $part } is a stable select key of a person part.
develop-person-part-name = { $part ->
    [person] পুরো মানুষ
    [head] মাথা
    [hair] চুল
    [clothes] পোশাক
    [face-skin] মুখের ত্বক
    [body-skin] শরীরের ত্বক
    [eyes] চোখ
    [irises] আইরিস
    [eyebrows] ভ্রু
    [lips] ঠোঁট
   *[teeth] দাঁত
}
# { $part } is a stable select key of a person part.
develop-person-part-hint = { $part ->
    [person] পোশাক এবং তারা যা ধরে
    [head] চুল, মুখ, টুপি এবং চশমা, ঘাড় ছাড়া
    [hair] দাড়িও, যদি লম্বা হয়
    [clothes] তারা যা পরে সব কিছু
    [face-skin] চোখ, ভ্রু এবং মুখ ছাড়া, যেমন মসৃণ করতে
    [body-skin] ঘাড়, বাহু, হাত এবং পা
    [eyes] উভয় চোখের পাতার মধ্যবর্তী সব কিছু
    [irises] উভয় চোখের রঙিন অংশ, পিউপিল সহ
    [eyebrows] উভয় ভ্রু
    [lips] মুখের ভিতর ছাড়া
   *[teeth] খোলা মুখের ভিতর
}
# Also the "People" menu button of the layers panel.
develop-people-name = মানুষ
develop-people-retouch-label = রিটাচ
develop-people-remove-blemishes = দাগ সরান
develop-people-remove-blemishes-hint = মুখে ব্রণ এবং ছোট দাগ মেরামত করুন। তারপর আপনি প্রতিটি মেরামত পরিবর্তন করতে পারেন
develop-people-remove-red-eyes = লাল চোখ সরান
develop-people-remove-red-eyes-hint = ফ্ল্যাশ থেকে লাল হওয়া পিউপিল গাঢ় করুন
# { $retouch } is a stable select key. The English branches are
# byte-identical to Retouch::name, which stays the stored layer name.
develop-retouch-name = { $retouch ->
    [smooth-skin] মসৃণ ত্বক
    [brighten-eyes] চোখ উজ্জ্বল করুন
   *[whiten-teeth] দাঁত সাদা করুন
}
# { $retouch } is a stable select key, shared with develop-retouch-name. The
# smooth-skin text came from a Rust line-continuation literal; the whitespace
# is byte-identical.
develop-retouch-hint = { $retouch ->
    [smooth-skin] একটি লেয়ার যোগ করুন যা ত্বককে আরও সমান করে এবং এর ছিদ্র রাখে। Detail ট্যাবে এটি পরিবর্তন করুন
    [brighten-eyes] একটি লেয়ার যোগ করুন যা সকল চোখকে আরও উজ্জ্বল ও স্পষ্ট করে
   *[whiten-teeth] একটি লেয়ার যোগ করুন যা দাঁতকে আরও উজ্জ্বল ও কম হলুদ করে
}
develop-people-choose = মানুষ বেছে নিন…
develop-people-choose-hint = শুধু কিছু নির্বাচন করতে এই ছবিতে মানুষ আবার খুঁজুন
develop-people-everyone = সবাই
develop-people-everyone-hint = সকল মানুষের এই অংশ নির্বাচন করুন
develop-people-person-hint = শুধু এই মানুষ নির্বাচন করুন। যোগ করতে অন্যদের ক্লিক করুন
# { $number } is the numeric 1-based index of the portrait.
develop-people-person-number = মানুষ { $number }

# The node view. The window title is display-only; the window keeps the
# stable identity salt "Nodes" in node_view.rs.
develop-nodes-title = নোড
develop-nodes-photo = ছবি
develop-nodes-look = লুক
develop-nodes-result = ফলাফল
develop-nodes-mask = মাস্ক
develop-nodes-drag-layer-hint = ক্রম পরিবর্তন করতে এটি অন্য লেয়ারে টেনে আনুন
develop-nodes-drag-mask-hint = সেখানে ব্যবহার করতে এটি অন্য লেয়ারে টেনে আনুন। যদি সেটির মাস্ক থাকে, সেগুলো বিনিময় হয়
# The node summary wrappers take each part as a complete message or raw value
# in a named argument, so translations reorder the parts instead of
# assembling fragments; a single part needs no wrapper.
develop-nodes-summary-two = { $first } · { $second }
develop-nodes-summary-three = { $first } · { $second } · { $third }
# { $count } is the numeric number of layers in the group.
develop-nodes-layer-count = { $count ->
    [one] { $count }টি লেয়ার
   *[other] { $count }টি লেয়ার
}
develop-nodes-mask-empty = খালি
# { $shape } is the display name of the first mask component, formatted as a
# complete message; { $count } is the numeric number of the other ones.
develop-nodes-mask-summary = { $shape } + { $count }

# Shared selects of the layers and mask UI. The English branches are
# byte-identical to the previous Debug and literal texts.
# { $mode } is a stable select key of a blend mode.
develop-blend-mode-name = { $mode ->
    [normal] স্বাভাবিক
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
    [add] যোগ
    [subtract] বিয়োগ
   *[intersect] ছেদ
}
# { $shape } is a stable select key of a mask shape or area tool; { $parts }
# is the display name of the people parts, formatted as a complete message
# and used only by the people branch. The English branches are byte-identical
# to shape_name, which stays the stored functional name.
develop-mask-shape-name = { $shape ->
    [linear-gradient] লিনিয়ার গ্রেডিয়েন্ট
    [radial-gradient] রেডিয়াল গ্রেডিয়েন্ট
    [brightness-range] উজ্জ্বলতা রেঞ্জ
    [color-range] রঙের রেঞ্জ
    [color-wheel] রঙের হুইল
    [brush] ব্রাশ
    [subject] বিষয়
    [people] { $parts }
    [sky] আকাশ
    [ai-subject] AI বিষয়
   *[ai-sky] AI আকাশ
}

# Statuses of the layers, areas, people, and nodes. Counts are numeric
# arguments with plurals or stable select keys; names are raw values.
# { $count } is the numeric number of deleted layers.
develop-status-layers-deleted = { $count ->
    [one] { $count }টি লেয়ার
   *[other] { $count }টি লেয়ার
} মুছে ফেলা হয়েছে
# { $count } is the numeric number of duplicated layers.
develop-status-layers-duplicated = { $count ->
    [one] { $count }টি লেয়ার
   *[other] { $count }টি লেয়ার
} নকল করা হয়েছে
# { $count } is the numeric number of grouped layers.
develop-status-layers-grouped = { $count ->
    [one] { $count }টি লেয়ার
   *[other] { $count }টি লেয়ার
} গ্রুপ করা হয়েছে
develop-status-group-dissolved = গ্রুপ ভাঙা হয়েছে
# { $name } is the raw name of the added layer.
develop-status-layer-added = লেয়ার যোগ করা হয়েছে: { $name }
develop-status-looking-for-subject = বিষয় খোঁজা হচ্ছে…
develop-status-subject-selected = বিষয় নির্বাচিত। আরও বক্স বা ব্রাশ দিয়ে উন্নত করুন
develop-status-looking-for-sky = আকাশ খোঁজা হচ্ছে…
develop-status-sky-selected = আকাশ নির্বাচিত। ব্রাশ দিয়ে উন্নত করুন
# Also the label while the people mask searches in the people tool.
develop-status-looking-for-people = মানুষ খোঁজা হচ্ছে…
# { $found-kind } is a stable select key ("none"/"one"/"many"); { $count } is
# the numeric number of faces and is used only by the many branch.
develop-status-faces-found = { $found-kind ->
    [none] কোনো মুখ পাওয়া যায়নি
    [one] একটি মুখ পাওয়া গেছে
   *[many] { $count }টি মুখ পাওয়া গেছে
}
develop-status-no-face-found = কোনো মুখ পাওয়া যায়নি। সঠিক জিনিস নির্বাচিত কিনা পরীক্ষা করুন
# { $name } is the raw stored name of the selected parts.
develop-status-parts-selected = নির্বাচিত: { $name }। ডানে আরও অংশ বেছে নিন
# { $moved-kind } is a stable select key ("exchanged"/"moved").
develop-status-mask-moved = { $moved-kind ->
    [exchanged] উভয় লেয়ারের মাস্ক বিনিময় করা হয়েছে
   *[moved] মাস্ক অন্য লেয়ারে সরানো হয়েছে
}

# Errors of the layers, areas, people, and nodes. Structured service and task
# errors map at the app boundary; unmapped diagnostics stay raw technical
# details after the colon, byte-identical to the old contexts.
develop-error-layers-delete = লেয়ার মুছতে ব্যর্থ: { $technical-details }
develop-error-layers-duplicate = লেয়ার নকল করতে ব্যর্থ: { $technical-details }
develop-error-layers-toggle = লেয়ার টগল করতে ব্যর্থ: { $technical-details }
develop-error-layers-group = লেয়ার গ্রুপ করতে ব্যর্থ: { $technical-details }
develop-error-layers-ungroup = গ্রুপ ভাঙতে ব্যর্থ: { $technical-details }
# Shared by the layers panel and the node view.
develop-error-layer-toggle = লেয়ার টগল করতে ব্যর্থ: { $technical-details }
# Shared by the layers panel and the node view.
develop-error-layer-move = লেয়ার সরাতে ব্যর্থ: { $technical-details }
develop-error-layer-color-tag = রঙের ট্যাগ সেট করতে ব্যর্থ: { $technical-details }
develop-error-layer-thumbnail = লেয়ার থাম্বনেইল রেন্ডার করতে ব্যর্থ: { $technical-details }
develop-error-layer-rename = লেয়ারের নাম পরিবর্তন করতে ব্যর্থ: { $technical-details }
develop-error-layer-opacity = স্বচ্ছতা সেট করতে ব্যর্থ: { $technical-details }
develop-error-layer-blend-mode = ব্লেন্ড মোড সেট করতে ব্যর্থ: { $technical-details }
develop-error-layer-adjustments = সমন্বয় পরিবর্তন করতে ব্যর্থ: { $technical-details }
develop-error-mask-combine = কম্বাইন মোড সেট করতে ব্যর্থ: { $technical-details }
develop-error-mask-remove = মাস্ক সরাতে ব্যর্থ: { $technical-details }
develop-error-mask-feather = ফেদার সেট করতে ব্যর্থ: { $technical-details }
develop-error-mask-edge-smoothness = প্রান্তের মসৃণতা সেট করতে ব্যর্থ: { $technical-details }
develop-error-mask-density = ঘনত্ব সেট করতে ব্যর্থ: { $technical-details }
develop-error-mask-invert = মাস্ক উল্টাতে ব্যর্থ: { $technical-details }
# Shared by the layers panel, the area tools, and the people tool.
develop-error-mask-change = মাস্ক পরিবর্তন করতে ব্যর্থ: { $technical-details }
develop-error-mask-clear-strokes = স্ট্রোক মুছতে ব্যর্থ: { $technical-details }
develop-error-mask-add = মাস্ক যোগ করতে ব্যর্থ: { $technical-details }
develop-error-layer-add = লেয়ার যোগ করতে ব্যর্থ: { $technical-details }
develop-error-range-color-pick = রেঞ্জ রঙ বেছে নিতে ব্যর্থ: { $technical-details }
# Shared by the area tools and the people tool.
develop-error-nothing-selected = কিছুই নির্বাচিত নয়: { $technical-details }
develop-error-nothing-changed = কিছুই পরিবর্তন হয়নি: { $technical-details }
develop-error-mask-move = মাস্ক সরাতে ব্যর্থ: { $technical-details }

# The crop tool. Fixed ratio names are raw numeric readouts in Rust
# ("{long} : {short}"), so only the worded ones are catalog messages.
develop-crop-ratio-label = অনুপাত
develop-crop-ratio-free = মুক্ত
develop-crop-ratio-original = মূল
develop-crop-swap = অদলবদল
develop-crop-swap-hint = প্রস্থ ও উচ্চতা অদলবদল করুন
develop-crop-straighten = সোজা করুন
develop-crop-perspective-vertical = খাড়া
develop-crop-perspective-horizontal = অনুভূমিক
# The turn buttons keep their icons in the catalog message, so Rust does not
# assemble the icon and the word from fragments.
develop-crop-turn-left = ⟲ বাম
develop-crop-turn-left-hint = 90° ঘড়ির কাঁটার বিপরীতে ঘোরান
develop-crop-turn-right = ⟳ ডান
develop-crop-turn-right-hint = 90° ঘড়ির কাঁটার দিকে ঘোরান
develop-crop-flip = উল্টান
develop-crop-flip-hint = বাম ও ডান অদলবদল করুন
develop-crop-reset = রিসেট
develop-crop-reset-hint = তোলা যেমন ছিল পুরো ছবি দেখান
# Shared by the crop and the repair tool.
develop-done = সম্পন্ন
develop-crop-done-hint = ক্রপ টুল বন্ধ করুন (Enter)
develop-crop-straighten-by-lines = রেখা দিয়ে সোজা করুন
# { $upright } is a stable select key ("level"/"vertical"/"full"). The hints
# are complete messages: the previous ", by lines that are found in it" suffix
# is part of each branch, not assembled in Rust.
develop-crop-upright-name = { $upright ->
    [level] লেভেল
    [vertical] খাড়া
   *[full] পূর্ণ
}
develop-crop-upright-hint = { $upright ->
    [level] এতে পাওয়া রেখা দিয়ে শুধু ছবি ঘোরান
    [vertical] এতে পাওয়া রেখা দিয়ে দেয়াল এবং অন্যান্য খাড়া রেখা সমান্তরাল করুন
   *[full] এতে পাওয়া রেখা দিয়ে খাড়া এবং অনুভূমিক রেখা সমান্তরাল করুন
}
develop-crop-draw-lines = রেখা আঁকুন
# The previous Rust line-continuation literal is byte-identical here.
develop-crop-draw-lines-hint = খাড়া বা অনুভূমিক হওয়া উচিত এমন প্রান্ত বরাবর আঁকুন। একটি রেখা ছবি ঘোরায়। এক ধরনের দুটি পার্সপেকটিভও সংশোধন করে
develop-crop-remove-lines = রেখা সরান
develop-crop-remove-lines-hint = ছবি যেমন আছে তেমনই থাকে
develop-status-crop-line-too-strong = এই রেখার জন্য খুব শক্তিশালী সংশোধন প্রয়োজন
develop-status-looking-for-lines = রেখা খোঁজা হচ্ছে…
develop-status-photo-straightened = ছবি সোজা করা হয়েছে

# The repair tool.
develop-error-repairs-place = মেরামত স্থাপন করতে ব্যর্থ: { $technical-details }
develop-error-repair-move = মেরামত সরাতে ব্যর্থ: { $technical-details }
develop-error-repair-source-move = উৎস সরাতে ব্যর্থ: { $technical-details }
develop-error-nothing-repaired = কিছুই মেরামত হয়নি: { $technical-details }
develop-error-repair-delete = মেরামত মুছতে ব্যর্থ: { $technical-details }
develop-status-repair-deleted = মেরামত মুছে ফেলা হয়েছে
develop-error-repair-change = মেরামত পরিবর্তন করতে ব্যর্থ: { $technical-details }
# { $number } is the raw 1-based index of the selected repair, { $count } the
# raw total number of repairs.
develop-repair-selected = { $count }টির মধ্যে { $number } নম্বর মেরামত
develop-repair-new = নতুন মেরামত
# { $kind } is a stable select key ("heal"/"clone"/"red-eye").
develop-repair-kind-name = { $kind ->
    [heal] Heal
    [clone] Clone
   *[red-eye] লাল চোখ
}
develop-repair-kind-hint = { $kind ->
    [heal] দাগের চারপাশের রঙ ও উজ্জ্বলতা সহ অন্য অংশের কাঠামো ব্যবহার করুন
    [clone] অন্য অংশ যেমন আছে তেমনই কপি করুন
   *[red-eye] একটি লাল পিউপিল গাঢ় করুন। বৃত্তের অন্য সব কিছু থাকে
}
develop-repair-size = আকার
develop-repair-softness = নরমতা
develop-repair-other-source = অন্য উৎস
develop-repair-other-source-hint = ছবির অন্য অংশ ব্যবহার করুন। আপনি সাদা বৃত্তও টেনে আনতে পারেন
# Combined with its shortcut by shortcut-hint, like the toolbar hints.
develop-repair-delete-hint = এই মেরামত মুছুন
develop-repair-delete-all = সব মুছুন
develop-error-repairs-delete = মেরামত মুছতে ব্যর্থ: { $technical-details }
# { $count } is the raw number of deleted repairs. The previous English used
# the plural for every count, also for one; that output stays byte-identical.
develop-status-repairs-deleted = { $count }টি মেরামত মুছে ফেলা হয়েছে
develop-repair-note = মেরামত সকল লেয়ার এবং সমন্বয়ের নিচে ছবি পরিবর্তন করে।

# The repair search.
develop-repair-search-dust = ধুলো
develop-repair-search-sensitivity = সংবেদনশীলতা
develop-repair-search-dust-hint = মসৃণ এলাকায় ছোট গাঢ় দাগ মেরামত করুন, যেমন আকাশে
develop-repair-search-find-dust = ধুলো খুঁজুন
develop-repair-search-skin = ত্বক
# The previous Rust line-continuation literal is byte-identical here.
develop-repair-search-blemishes-hint = মুখে ব্রণ এবং ছোট দাগ মেরামত করুন। গাঢ় তিল থাকে। পরিবর্তন বা মুছতে একটি বৃত্তে ক্লিক করুন
develop-repair-search-find-blemishes = দাগ খুঁজুন
develop-repair-search-eyes = চোখ
develop-repair-search-red-eyes-hint = ফ্ল্যাশ থেকে লাল হওয়া পিউপিল গাঢ় করুন। হাতে সংশোধন করতে, উপরে লাল চোখ বেছে নিন এবং এতে ক্লিক করুন
develop-repair-search-find-red-eyes = লাল চোখ খুঁজুন
develop-repair-search-all = সকল মেরামত
develop-repair-search-copy = কপি
develop-repair-search-copy-hint = একই ধুলো সহ অন্য ছবির জন্য। কয়েকটি ছবিতে পেস্ট করতে, লাইব্রেরিতে সেগুলো নির্বাচন করুন এবং একটিতে রাইট-ক্লিক করুন
develop-repair-search-paste = পেস্ট
develop-repair-search-paste-hint = এই ছবিতে ক্যামেরা সেন্সরের একই জায়গা মেরামত করুন
develop-status-looking-for-dust = ধুলো খোঁজা হচ্ছে…
develop-status-looking-for-blemishes = দাগ খোঁজা হচ্ছে…
develop-status-looking-for-red-eyes = লাল চোখ খোঁজা হচ্ছে…
develop-status-pasting-repairs = মেরামত পেস্ট করা হচ্ছে…
develop-status-no-repairs-to-copy = কপি করার কিছু নেই। লাল চোখ অন্য ছবিতে অন্য জায়গায়
# { $count } is the raw number of copied repairs.
develop-status-repairs-copied = { $count ->
    [one] { $count }টি মেরামত
   *[other] { $count }টি মেরামত
} কপি করা হয়েছে
develop-error-repairs-find = মেরামত খুঁজতে ব্যর্থ: { $technical-details }
# The search results are complete messages with raw numeric arguments, so a
# cached status renders again in another catalog. { $outside } is the raw
# number of found repairs without a source; the previous English used no noun
# for it, and that stays byte-identical.
develop-status-no-red-eyes-found = কোনো লাল চোখ পাওয়া যায়নি
develop-status-no-red-eyes-found-with-outside = কোনো লাল চোখ পাওয়া যায়নি। { $outside } এই ছবিতে মানায়নি
develop-status-nothing-new-to-repair = মেরামত করার নতুন কিছু নেই
develop-status-nothing-new-to-repair-with-outside = মেরামত করার নতুন কিছু নেই। { $outside } এই ছবিতে মানায়নি
develop-status-repairs-added = { $count ->
    [one] { $count }টি মেরামত
   *[other] { $count }টি মেরামত
} যোগ করা হয়েছে
develop-status-repairs-added-with-outside = { $count ->
    [one] { $count }টি মেরামত
   *[other] { $count }টি মেরামত
} যোগ করা হয়েছে। { $outside } এই ছবিতে মানায়নি
# { $count } is the raw number of photos to repair.
develop-status-repairing-photos = { $count ->
    [one] { $count }টি ছবি
   *[other] { $count }টি ছবি
} মেরামত করা হচ্ছে…
# Shared by pasting into the open photo and into library photos.
develop-error-repairs-paste = মেরামত পেস্ট করতে ব্যর্থ: { $technical-details }
# The copy report for library photos. { $changed } is the raw number of
# changed photos, { $outside } of repairs without a source, { $failed } of
# failed photos. Each combination is a complete message; the previous English
# assembled them from fragments.
develop-status-repairs-pasted = { $changed ->
    [one] { $changed }টি ছবি
   *[other] { $changed }টি ছবি
} মেরামত করা হয়েছে
develop-status-repairs-pasted-with-outside = { $changed ->
    [one] { $changed }টি ছবি
   *[other] { $changed }টি ছবি
} মেরামত করা হয়েছে। { $outside ->
    [one] { $outside }টি মেরামত
   *[other] { $outside }টি মেরামত
} মানায়নি
develop-status-repairs-pasted-with-failed = { $changed ->
    [one] { $changed }টি ছবি
   *[other] { $changed }টি ছবি
} মেরামত করা হয়েছে। { $failed ->
    [one] { $failed }টি ছবি
   *[other] { $failed }টি ছবি
} ব্যর্থ
develop-status-repairs-pasted-with-outside-and-failed = { $changed ->
    [one] { $changed }টি ছবি
   *[other] { $changed }টি ছবি
} মেরামত করা হয়েছে। { $outside ->
    [one] { $outside }টি মেরামত
   *[other] { $outside }টি মেরামত
} মানায়নি। { $failed ->
    [one] { $failed }টি ছবি
   *[other] { $failed }টি ছবি
} ব্যর্থ

# The canvas and its zoom. { $kind } is a stable select key ("fit"/"scale");
# { $percent } is the raw numeric readout, formatted in Rust ("{:.0}") so it
# stays byte-identical; the catalog supplies the wording around it.
develop-canvas-zoom = { $kind ->
    [fit] ফিট { $percent }%
   *[scale] { $percent }%
}
develop-canvas-zoom-in-hint = জুম ইন (স্ক্রল হুইল)
develop-canvas-fit-hint = উইন্ডোতে ফিট করুন (ছবিতে ডাবল-ক্লিক)
develop-canvas-zoom-out-hint = জুম আউট (স্ক্রল হুইল)
# The empty canvas reuses develop-no-photo-open for its label.
develop-canvas-choose-in-library = লাইব্রেরিতে একটি বেছে নিন

# The focus mode. { $name } is the raw stored filename of the shown photo.
# The separator and wording come from the catalog, not from Rust fragments.
develop-focus-opening = { $name }  ·  খোলা হচ্ছে…
# { $zoom } is the complete zoom message, formatted as a named argument.
develop-focus-zoom = { $name }  ·  { $zoom }
develop-focus-before = আগে
develop-focus-before-hint = সম্পাদনা ছাড়া ছবি দেখান
develop-focus-compare-hint = বামে অসম্পাদিত, ডানে সম্পাদিত
# Combined with its shortcut by shortcut-hint, like the toolbar hints.
develop-focus-show-panels = আবার প্যানেল দেখান
# { $hint } is the complete shortcut hint, formatted as a named argument; the
# previous Rust concatenation appended " or Esc" to it.
develop-focus-exit = প্রস্থান
develop-focus-exit-hint = { $hint } বা Esc

# The focus points.
develop-focus-points-name = ফোকাস পয়েন্ট
develop-focus-points-hint = ক্যামেরা কোথায় ফোকাস করেছে তা দেখান
develop-focus-points-unavailable = ক্যামেরা এই ছবিতে কোনো ফোকাস পয়েন্ট সংরক্ষণ করেনি

# The camera JPEG.
develop-camera-jpeg-name = ক্যামেরা JPEG
develop-camera-jpeg-hint = আপনার সম্পাদনা ছাড়া ক্যামেরা যে JPEG তৈরি করেছে তা দেখান
develop-camera-jpeg-opening = JPEG খোলা হচ্ছে…
develop-error-camera-jpeg-cannot-show = JPEG দেখানো যাচ্ছে না: { $technical-details }
develop-error-camera-jpeg-show = JPEG দেখাতে ব্যর্থ: { $technical-details }

# The loupe. The "100%" corner label is a pure numeric readout and stays raw.
develop-loupe-hint = অন্য অংশ দেখতে টেনে আনুন, বা ছবিতে ক্লিক করুন
develop-error-loupe-update = 100% ভিউ আপডেট করতে ব্যর্থ: { $technical-details }

# The filmstrip. All counts and dimensions are raw numbers.
develop-filmstrip-empty = লাইব্রেরি কোনো ছবি দেখায় না
# { $position } is the raw 1-based position, { $count } the raw number of photos.
develop-filmstrip-position = { $count }টির মধ্যে { $position }
# { $name } is the raw filename, { $variant } the raw copy number.
develop-filmstrip-variant = { $name }, কপি { $variant }
# { $cropped } is a stable select key ("cropped"/"neutral"); { $width } and
# { $height } are the raw pixel dimensions.
develop-filmstrip-size = { $cropped ->
    [cropped] { $width } × { $height }, ক্রপ করা
   *[neutral] { $width } × { $height }
}

# The Develop tool bar. { $tool } is a stable select key of the button name.
# Names with their own messages reuse them: People (develop-people-name),
# Before (develop-focus-before), Compare (library-compare), Undo and Redo
# (library-undo, library-redo).
develop-tool-name = { $tool ->
    [cursor] কার্সর
    [repair] মেরামত
    [gray] ধূসর
    [brush] ব্রাশ
    [linear] লিনিয়ার
    [radial] রেডিয়াল
    [brightness] উজ্জ্বলতা
    [color] রঙ
    [wheel] হুইল
    [subject] বিষয়
    [dodge] Dodge
    [sky] আকাশ
   *[filmstrip] ফিল্মস্ট্রিপ
}
# Plain help messages, combined with their shortcut by shortcut-hint.
develop-tool-cursor-help = লেয়ার নির্বাচন করুন এবং মাস্ক হ্যান্ডেল টেনে আনুন
develop-tool-repair-help = ধুলো, দাগ এবং পাতলা রেখা সরান
develop-tool-grey-help = হোয়াইট ব্যালেন্স সেট করতে নিরপেক্ষ ধূসর হওয়া উচিত এমন কিছুতে ক্লিক করুন
develop-tool-dodge-help = Dodge এবং burn: ছবির অংশ ধীরে ধীরে হালকা বা গাঢ় করতে রং করুন
develop-tool-compare-hint = স্প্লিট ভিউ: বামে অসম্পাদিত, ডানে সম্পাদিত। বিভাজক টেনে আনুন
develop-tool-filmstrip-hint = নিচে লাইব্রেরির ছবি দেখান
develop-tool-export-hint = খোলা ছবি এক্সপোর্ট কিউয়ে যোগ করুন
develop-tool-export-name = এক্সপোর্ট
develop-tool-mask-name = মাস্ক
develop-tool-people-select-label = নির্বাচন
# Help messages with the mask suffix. { $command } is the raw formatted COMMAND
# modifier; { $shortcut } is the raw formatted key of the action. The bound and
# unbound variants are separate complete messages, so no prelocalized fragment
# is passed into another sentence. The line break after the first line is part
# of the message, byte-identical to the previous Rust "\n".
develop-tool-brush-help = একটি লেয়ার যে এলাকা পরিবর্তন করে তা রং করুন ({ $shortcut })।
    নির্বাচিত লেয়ারের মাস্কে যোগ করে। পটভূমি নির্বাচিত হলে, এটি একটি লেয়ার তৈরি করে ({ $command }+Z এটি সরায়)।
develop-tool-brush-help-no-shortcut = একটি লেয়ার যে এলাকা পরিবর্তন করে তা রং করুন।
    নির্বাচিত লেয়ারের মাস্কে যোগ করে। পটভূমি নির্বাচিত হলে, এটি একটি লেয়ার তৈরি করে ({ $command }+Z এটি সরায়)।
develop-tool-linear-help = এক পাশ থেকে অন্য পাশে গ্রেডিয়েন্টের জন্য ছবিতে টেনে আনুন।
    নির্বাচিত লেয়ারের মাস্কে যোগ করে। পটভূমি নির্বাচিত হলে, এটি একটি লেয়ার তৈরি করে ({ $command }+Z এটি সরায়)।
develop-tool-radial-help = বৃত্তাকার গ্রেডিয়েন্টের জন্য ছবিতে টেনে আনুন।
    নির্বাচিত লেয়ারের মাস্কে যোগ করে। পটভূমি নির্বাচিত হলে, এটি একটি লেয়ার তৈরি করে ({ $command }+Z এটি সরায়)।
develop-tool-brightness-help = সেই উজ্জ্বলতা সহ সব কিছু নির্বাচন করতে ছবিতে ক্লিক করুন।
    নির্বাচিত লেয়ারের মাস্কে যোগ করে। পটভূমি নির্বাচিত হলে, এটি একটি লেয়ার তৈরি করে ({ $command }+Z এটি সরায়)।
develop-tool-color-help = সেই রঙ সহ সব কিছু নির্বাচন করতে ছবিতে ক্লিক করুন।
    নির্বাচিত লেয়ারের মাস্কে যোগ করে। পটভূমি নির্বাচিত হলে, এটি একটি লেয়ার তৈরি করে ({ $command }+Z এটি সরায়)।
develop-tool-wheel-help = একটি রঙের হুইলে রঙের একটি রেঞ্জ নির্বাচন করুন।
    নির্বাচিত লেয়ারের মাস্কে যোগ করে। পটভূমি নির্বাচিত হলে, এটি একটি লেয়ার তৈরি করে ({ $command }+Z এটি সরায়)।
develop-tool-subject-help = কিছু নির্বাচন করতে এর চারপাশে একটি বক্স আঁকুন।
    নির্বাচিত লেয়ারের মাস্কে যোগ করে। পটভূমি নির্বাচিত হলে, এটি একটি লেয়ার তৈরি করে ({ $command }+Z এটি সরায়)।
develop-tool-sky-help = এর প্রতিফলন ছাড়া আকাশ নির্বাচন করুন।
    নির্বাচিত লেয়ারের মাস্কে যোগ করে। পটভূমি নির্বাচিত হলে, এটি একটি লেয়ার তৈরি করে ({ $command }+Z এটি সরায়)।
develop-tool-people-help = মানুষ রিটাচ করুন, বা তাদের চুল, ত্বক, চোখ বা অন্যান্য অংশ নির্বাচন করুন।
    নির্বাচন নির্বাচিত লেয়ারের মাস্কে যোগ করে। পটভূমি নির্বাচিত হলে, এটি একটি লেয়ার তৈরি করে ({ $command }+Z এটি সরায়)।
develop-tool-mask-help = নির্বাচিত লেয়ারের মাস্ক লাল রং করুন ({ $shortcut })।
    কোনো পরিবর্তন ছাড়া লেয়ার সর্বদা এটি দেখায়।
develop-tool-mask-help-no-shortcut = নির্বাচিত লেয়ারের মাস্ক লাল রং করুন।
    কোনো পরিবর্তন ছাড়া লেয়ার সর্বদা এটি দেখায়।

# Print module. Product names, printer names, paper and photo size names,
# units, and symbolic glyphs are not translated.
print-no-photos = প্রিন্ট করতে লাইব্রেরিতে ছবি নির্বাচন করুন বা Develop-এ একটি খুলুন।
print-photos-not-loaded = নির্বাচিত ছবি লোড করা যায়নি।
print-photos-to-print = প্রিন্ট করার ছবি:
print-photo-number = ছবি { $number }
print-save-as-pdf = PDF হিসেবে সংরক্ষণ…
print-print = প্রিন্ট
print-presets-title = প্রিসেট
print-my-presets = আমার প্রিসেট
print-save-as-preset = প্রিসেট হিসেবে সংরক্ষণ…
print-save-as-preset-hint = আবার ব্যবহার করতে বর্তমান সেটিংস সংরক্ষণ করুন
# { $name } is the raw preset name.
status-print-preset-deleted = প্রিন্ট প্রিসেট "{ $name }" মুছে ফেলা হয়েছে
error-print-presets-save = প্রিসেট সংরক্ষণ করতে ব্যর্থ: { $technical-details }
status-print-preset-saved = প্রিন্ট প্রিসেট "{ $name }" সংরক্ষিত হয়েছে
print-preset-new-name = "{ $name }"-এর নতুন নাম
print-preset-name-label = প্রিসেটের নাম
print-preset-name-taken = অন্য একটি প্রিসেটের এই নাম আছে
status-print-preset-renamed = প্রিন্ট প্রিসেটের নাম "{ $name }" রাখা হয়েছে
print-printer = প্রিন্টার
print-no-printers = কোনো প্রিন্টার পাওয়া যায়নি। এর পরিবর্তে PDF হিসেবে সংরক্ষণ করুন।
print-choose-printer = একটি প্রিন্টার বেছে নিন
print-printer-default = { $name } (ডিফল্ট)
print-copies = কপি:
print-layout = লেআউট
print-template = টেমপ্লেট
print-layout-template = { $template ->
    [single-image] একক ছবি
    [contact-sheet] কন্টাক্ট শিট
   *[picture-package] পিকচার প্যাকেজ
}
print-rotate-to-fit = মানানসই করতে ঘোরান
print-alignment = সারিবদ্ধকরণ
print-alignment-value = { $alignment ->
   *[center] মাঝখানে
    [top-left] উপরে বামে
}
# Widget prefixes keep their trailing space inside a string literal.
print-rows-prefix = { "সারি: " }
print-columns-prefix = { "কলাম: " }
print-spacing-prefix = { "ফাঁক: " }
print-cells = কক্ষ:
print-cell-size = { $width }×{ $height } mm
print-add-cell = + কক্ষ যোগ করুন
print-page = পেজ
print-paper = কাগজ
print-paper-custom = কাস্টম
print-orientation = ওরিয়েন্টেশন
print-orientation-value = { $orientation ->
   *[portrait] পোর্ট্রেট
    [landscape] ল্যান্ডস্কেপ
}
print-margins = মার্জিন (mm):
print-margin-side = { $side ->
    [top] { "T " }
    [right] { "R " }
    [bottom] { "B " }
   *[left] { "L " }
}
print-output = আউটপুট
print-dpi-prefix = { "DPI: " }
print-sharpening = শার্পেনিং
print-sharpening-value = { $preset ->
    [none] কিছুই না
    [print-glossy] প্রিন্ট গ্লসি
    [print-matte] প্রিন্ট ম্যাট
   *[screen] স্ক্রিন
}
print-sharpening-amount = পরিমাণ
print-nothing-to-preview = প্রিভিউ করার কিছু নেই।
print-page-of = { $total }টির মধ্যে { $current } নম্বর পেজ
print-guides = গাইড
print-choose-printer-first = আগে একটি প্রিন্টার বেছে নিন।
print-printer-gone = প্রিন্টারটি নেই। অন্যটি বেছে নিন।
print-file-filter-pdf = PDF
print-preset-changed-label = { "* " }{ $name }
print-preset-update = বর্তমান সেটিংস দিয়ে আপডেট করুন
print-preset-rename-menu = নাম পরিবর্তন…
print-preset-changed-hint = তখন থেকে সেটিংস পরিবর্তিত হয়েছে। প্রিসেট আবার ব্যবহার করতে ক্লিক করুন।
print-preset-apply-hint = এই প্রিসেট প্রয়োগ করতে ক্লিক করুন

# Export module. Format and color space names, paths, and units are not translated.
export-format-dng = DNG (মূল কপি)
export-format-unknown = অজানা
export-overwrite-policy = { $policy ->
   *[ask] জিজ্ঞাসা করুন
    [rename] নাম পরিবর্তন
    [skip] এড়িয়ে যান
    [overwrite] ওভাররাইট
}
export-status-wait-finished = বর্তমান এক্সপোর্ট শেষ হওয়া পর্যন্ত অপেক্ষা করুন, বা থামান
export-status-dropped = { $count ->
    [one] আগ থেকে { $count }টি ছবি, ফাইল ছাড়া: আর কিউ করা নেই
   *[other] আগ থেকে { $count }টি ছবি, ফাইল ছাড়া: আর কিউ করা নেই
}
export-status-preset-missing = প্রোজেক্টের এক্সপোর্ট প্রিসেট "{ $name }" আর নেই
# { $filename } is raw. { $copy-kind } is zero or nonzero and gates the raw
# { $copy } variant number. { $project-kind } is same or different.
export-status-queued = { $filename }{ $copy-kind ->
    [zero] { "" }
   *[nonzero] , কপি { $copy }
} এক্সপোর্ট কিউয়ে যোগ করা হয়েছে: { $count ->
    [one] { $count }টি ছবি
   *[other] { $count }টি ছবি
}{ $project-kind ->
    [same] { "" }
    [folder] . প্রথম ছবির প্রোজেক্ট ফোল্ডার এবং ওয়াটারমার্ক সিদ্ধান্ত নেয়
   *[different] . প্রথম ছবির প্রোজেক্ট ওয়াটারমার্ক সিদ্ধান্ত নেয়
}
export-status-queued-already = { $filename }{ $copy-kind ->
    [zero] { "" }
   *[nonzero] , কপি { $copy }
} ইতিমধ্যে এক্সপোর্ট কিউতে আছে
export-status-left-over = { $count ->
    [one] শেষ এক্সপোর্ট থেকে { $count }টি ছবি বাকি। অন্য এক্সপোর্ট করতে কিউ মুছুন
   *[other] শেষ এক্সপোর্ট থেকে { $count }টি ছবি বাকি। অন্য এক্সপোর্ট করতে কিউ মুছুন
}
export-queue-header = { $count ->
    [one] { $count }টি ছবি কিউ করা
   *[other] { $count }টি ছবি কিউ করা
}
export-queue-clear = মুছুন
export-queue-empty = কোনো ছবি কিউ করা নেই। Develop বা লাইব্রেরিতে এক্সপোর্ট বেছে নিন।
export-queue-remove-hint = কিউ থেকে সরান। ছবি লাইব্রেরিতে থাকে
export-queue-photo-label-copy = { $filename }, কপি { $number }
export-action-publish = প্রকাশ করুন…
export-action-export-and-publish = এক্সপোর্ট এবং প্রকাশ করুন…
export-action-publish-hint = আগে গ্যালারি এবং দর্শনার্থীরা কী করতে পারে তা জিজ্ঞাসা করে
export-action-not-ready-hint = আগে ছবি কিউ করুন এবং কোথায় সংরক্ষণ করবেন তা বেছে নিন
export-action-export = এক্সপোর্ট
export-action-export-hint = কিউ করা ছবি এক্সপোর্ট করুন
export-camera-jpeg = RAW+JPEG জোড়ার ক্যামেরা JPEG
export-camera-jpeg-publish-hint = আপনার সম্পাদনা ছাড়া ক্যামেরা যে JPEG তৈরি করেছে তা প্রকাশ করে
export-camera-jpeg-hint = আপনার সম্পাদনা ছাড়া কিন্তু নিচের সকল সেটিংস সহ ক্যামেরা যে JPEG তৈরি করেছে তা এক্সপোর্ট করে। অন্যান্য ছবি স্বাভাবিকভাবে এক্সপোর্ট করা হয়।
export-camera-jpeg-disabled-hint = মূলের কপি সর্বদা RAW ফাইল
export-watermark = ওয়াটারমার্ক
export-file = ফাইল
export-format = ফরম্যাট
export-quality = মান
export-lossless = লসलेस
export-lossless-hint = প্রতিটি পিক্সেল যেমন আছে তেমনই রাখে। ফাইলগুলো অনেক বড়
export-bit-depth = বিট গভীরতা
export-bit-depth-value = { $depth ->
    [bits-8] 8 বিট
   *[bits-16] 16 বিট
}
export-hdr-color-space-hint = রঙের স্পেস: Rec. 2020, 10 বিট
export-hdr-jpeg-hint = ফাইলটিতে স্বাভাবিক ছবিও রয়েছে, তাই এটি সর্বত্র সঠিক দেখায়। HDR সহ অ্যাপ এবং স্ক্রিন উজ্জ্বল হাইলাইটস দেখায় (Ultra HDR, ISO 21496-1)।
export-hdr-avif-hint = ফাইলটিতে শুধু উজ্জ্বল ছবি রয়েছে (HDR10)। HDR ছাড়া অ্যাপ এটি খুব গাঢ় বা খুব উজ্জ্বল দেখাতে পারে। JPEG ফাইল সর্বত্র সঠিক দেখায়।
export-hdr = HDR: সাদা থেকে উজ্জ্বল হাইলাইটস
export-hdr-disabled-hint = আগে আপনার নিজস্ব প্রোফাইলের পরিবর্তে একটি রঙের স্পেস বেছে নিন
export-color-space = রঙের স্পেস
export-profile = প্রোফাইল…
export-profile-hint = RGB বা CMYK-এর জন্য একটি ICC ফাইল ব্যবহার করুন, যেমন আপনার প্রিন্ট ল্যাবের
export-intent = ইন্টেন্ট
export-intent-hint = প্রিন্ট করা যায় না এমন রঙের কী হয়। Perceptual তাদের জন্য জায়গা করতে সকল রঙ সংকুচিত করে, এবং relative colorimetric শুধু সেগুলো কেটে দেয়। টেবিল ছাড়া প্রোফাইল সর্বদা পরেরটি করে।
export-status-cmyk-profile = এই প্রোফাইলটি CMYK-এর জন্য। এটি JPEG এবং TIFF ফাইলের সাথে কাজ করে
error-export-profile = প্রোফাইল ব্যবহার করা যাচ্ছে না: { $technical-details }
export-size = আকার
export-resize = আকার পরিবর্তন
export-enlarge-hint = নির্বাচিত আকারের চেয়ে ছোট ছবিগুলো এই কম্পিউটারের একটি নেটওয়ার্ক থেকে নতুন বিবরণ পায়, প্রস্থের চার গুণ পর্যন্ত। গ্রাফিক্স কার্ড সহ প্রতিটি ছবির জন্য সেকেন্ড, এবং ছাড়া মিনিট লাগে
export-enlarge-no-size = ছবি বড় করতে একটি আকার বেছে নিন
export-sharpen-for = এর জন্য শার্প করুন
export-sharpen-preset = { $preset ->
    [off] বন্ধ
    [screen] স্ক্রিন
    [print-glossy] প্রিন্ট গ্লসি
   *[print-matte] প্রিন্ট ম্যাট
}
export-amount = পরিমাণ
export-metadata = মেটাডেটা
export-metadata-copy-hint = মূলের একটি কপি কাস্টম ফিল্ড এবং অবস্থান সহ এর সকল মেটাডেটা রাখে। এক্সপোর্ট মেটাডেটা পছন্দ প্রয়োগ করা হয় না।
error-export-metadata-fields = কাস্টম মেটাডেটা ফিল্ড তালিকাভুক্ত করতে ব্যর্থ: { $technical-details }
export-metadata-include = অন্তর্ভুক্ত করুন
export-metadata-choice = { $choice ->
   *[all] সব
    [none] কিছুই না
    [custom] কাস্টম
}
export-metadata-camera = ক্যামেরা, এক্সপোজার এবং তারিখ
export-metadata-location = অবস্থান (GPS)
export-metadata-description = শিরোনাম এবং ক্যাপশন
export-metadata-comments = মন্তব্য
export-metadata-copyright = কপিরাইট এবং নির্মাতা
export-metadata-keywords = কীওয়ার্ড
export-metadata-rating = রেটিং এবং রঙের লেবেল
export-metadata-edits = Lumenark-এর সম্পাদনা
export-metadata-edits-hint = অন্যরা দেখতে পারে আপনি কীভাবে ছবি সম্পাদনা করেছেন
export-metadata-custom-fields = কাস্টম মেটাডেটা ফিল্ড
export-metadata-no-custom-fields = এখনও কোনো কাস্টম ফিল্ড নেই। আপনি মেটাডেটা পৃষ্ঠার সেটিংসে সেগুলো যোগ করতে পারেন।
export-metadata-select-all = সকল নির্বাচন
export-metadata-select-none = কিছুই নির্বাচন না
export-watermark-copy-hint = মূলের একটি কপিতে ওয়াটারমার্ক নেই।
export-watermark-project-hint = এই ছবিগুলোর প্রোজেক্টের নিজস্ব ওয়াটারমার্ক আছে, যা এর পরিবর্তে ব্যবহৃত হয়।
export-save-to = এখানে সংরক্ষণ করুন
export-destination = { $destination ->
    [folder] একটি ফোল্ডার
    [library-folders] লাইব্রেরির মতো ফোল্ডার
   *[originals] মূলের পাশে
}
export-destination-library-folders-hint = প্রতিটি ছবি নির্বাচিত ফোল্ডারের ভিতরে তার ভার্চুয়াল ফোল্ডারের মতো একটি ফোল্ডারে যায়। কয়েকটি ভার্চুয়াল ফোল্ডারে একটি ছবি একবার এক্সপোর্ট করা হয়।
export-destination-originals-hint = প্রতিটি ছবি তার মূলের ফোল্ডারে যায়। त्यहाँको ফাইল কখনো প্রতিস্থাপিত হয় না।
export-if-file-exists = ফাইল থাকলে
export-folder = ফোল্ডার
export-choose-folder = বেছে নিন…
export-no-folder-chosen = কোনো ফোল্ডার নির্বাচিত নয়
export-only-for-project = শুধু এই ছবিগুলোর জন্য, কারণ তাদের প্রোজেক্টের ডিস্কে নিজস্ব ফোল্ডার আছে।
# { $kind } is full, long-edge, width, height, or percent. { $pixels } and
# { $percent } are raw numbers; the unused one is 0.
export-resize-label = { $kind ->
    [full] পূর্ণ রেজোলিউশন
    [long-edge] লম্বা প্রান্ত { $pixels } px
    [width] প্রস্থ { $pixels } px
    [height] উচ্চতা { $pixels } px
   *[percent] আকারের { $percent }%
}
export-own-size-long-edge = লম্বা প্রান্ত…
export-own-size-width = প্রস্থ…
export-own-size-height = উচ্চতা…
export-own-size-percent = শতাংশ…
export-resize-drag-hint-enlarged = একটি সংখ্যা লিখতে ক্লিক করুন, বা টেনে আনুন। ছোট ছবি AI দিয়ে বড় করা হয়
export-resize-drag-hint-not-enlarged = একটি সংখ্যা লিখতে ক্লিক করুন, বা টেনে আনুন। ছোট ছবি বড় করা হয় না

# Export run: photo states, progress, summaries, and errors. Paths and stored
# failure reasons are raw data and are not translated.
export-state-waiting = অপেক্ষা করছে
export-state-not-exported = এক্সপোর্ট করা হয়নি
export-state-stopped-hint = এক্সপোর্ট থামানো হয়েছে
export-state-exporting = এক্সপোর্ট করা হচ্ছে…
export-state-exported = এক্সপোর্ট করা হয়েছে
export-state-skipped-hint = ফাইলটি আছে: { $path }
export-state-skipped = এড়িয়ে গেছে
export-state-failed = ব্যর্থ
export-status-exported-file = এক্সপোর্ট করা হয়েছে: { $path }
export-status-skipped-file = এক্সপোর্ট করা হয়নি, ফাইল আছে: { $path }
# { $start } is stopped or finished. Each *-kind is zero or nonzero and gates
# its raw count argument.
export-status-summary = { $start ->
    [stopped] এক্সপোর্ট থামানো হয়েছে
   *[finished] এক্সপোর্ট শেষ
}: { $written } এক্সপোর্ট করা হয়েছে{ $skipped-kind ->
    [zero] { "" }
   *[nonzero] , { $skipped } এড়িয়ে গেছে
}{ $failed-kind ->
    [zero] { "" }
   *[nonzero] , { $failed } ব্যর্থ
}{ $remaining-kind ->
    [zero] { "" }
   *[nonzero] , { $remaining } এক্সপোর্ট করা হয়নি
}
export-progress-photos = { $total }টির মধ্যে { $done }
export-progress-enlarging = { $total }টির মধ্যে { $done }, { $percent }% বড় করা হচ্ছে
error-export-failed = এক্সপোর্ট ব্যর্থ: { $technical-details }
error-export-folder-missing = এক্সপোর্ট ব্যর্থ: ফোল্ডার { $path } পাওয়া যায়নি। এর ড্রাইভ সংযুক্ত করুন বা অন্য বেছে নিন
export-status-exporting = { $count ->
    [one] { $count }টি ছবি
   *[other] { $count }টি ছবি
} এক্সপোর্ট করা হচ্ছে…
export-stopping = থামানো হচ্ছে…
export-stop = এক্সপোর্ট থামান
export-show = দেখান
export-continue = এক্সপোর্ট চালিয়ে যান
export-continue-hint = একই সেটিংস এবং নাম দিয়ে বাকি এক্সপোর্ট করুন
export-left-to-export = { $count ->
    [one] { $count }টি ছবি
   *[other] { $count }টি ছবি
} এক্সপোর্ট করার বাকি
error-export-queue-save = এক্সপোর্ট কিউ রাখতে ব্যর্থ: { $technical-details }
export-stopping-after-current = বর্তমান ছবির পর থামানো হচ্ছে…
export-cancel-hint = বর্তমান ছবির পর, বা এটি বড় করার সময় থামান। ইতিমধ্যে এক্সপোর্ট করা ফাইল থাকে
export-retry-failed = { $count } ব্যর্থ আবার চেষ্টা করুন
export-retry-remaining = বাকি { $count } এক্সপোর্ট করুন
export-retry-hint = শেষ ছবি বাদ দেয়। উপরের সেটিংস ব্যবহার করে

# Export presets. Preset names, watermark text, and folder paths are raw data.
export-preset-summary-camera-jpeg = RAW+JPEG জোড়ার JPEG
export-preset-summary-enlarges = ছোট ছবি AI দিয়ে বড় করা হয়
export-preset-summary-watermark = ওয়াটারমার্ক: { $text }
export-preset-summary-destination = { $destination ->
    [folder] এখানে সংরক্ষণ: একটি ফোল্ডার
    [library-folders] এখানে সংরক্ষণ: লাইব্রেরির মতো ফোল্ডার
   *[originals] এখানে সংরক্ষণ: মূলের পাশে
}
export-preset-summary-folder = ফোল্ডার: { $folder }
# Service-owned built-in Export presets use stable owner-side kinds. The raw
# persisted names and descriptions are not these display messages.
export-builtin-preset-name = { $preset ->
    [original] মূল
    [instagram] Instagram
    [web] Web
    [web-webp] Web (WebP)
    [print] Print
    [print-jpeg] Print (JPEG)
    [email] Email
   *[dng-archive] DNG (Archive)
}
export-builtin-preset-description = { $preset ->
    [original] পূর্ণ রেজোলিউশন, ন্যূনতম কম্প্রেশন
    [instagram] 1080px JPEG, সোশ্যাল মিডিয়ার জন্য অপ্টিমাইজড
    [web] ওয়েব গ্যালারির জন্য 2048px JPEG
    [web-webp] আধুনিক ব্রাউজারের জন্য 2048px WebP
    [print] Adobe RGB-তে পূর্ণ-রেজোলিউশন 16-বিট TIFF
    [print-jpeg] Adobe RGB-তে পূর্ণ-রেজোলিউশন JPEG q95
    [email] শেয়ারের জন্য 1024px JPEG
   *[dng-archive] মূল RAW ফাইল DNG হিসেবে কপি করুন
}
export-presets-title = প্রিসেট
export-my-presets = আমার প্রিসেট
export-no-presets = এখনও কিছুই না। ডানে সেটিংস বেছে নিন এবং সংরক্ষণ করুন।
export-save-as-preset = প্রিসেট হিসেবে সংরক্ষণ…
export-save-as-preset-hint = আবার ব্যবহার করতে ডানের সেটিংস সংরক্ষণ করুন
status-export-preset-deleted = এক্সপোর্ট প্রিসেট "{ $name }" মুছে ফেলা হয়েছে
error-export-presets-save = প্রিসেট সংরক্ষণ করতে ব্যর্থ: { $technical-details }
status-export-preset-saved = এক্সপোর্ট প্রিসেট "{ $name }" সংরক্ষিত হয়েছে
export-preset-new-name = "{ $name }"-এর নতুন নাম
export-preset-name-label = প্রিসেটের নাম
export-preset-destination-hover = { $destination ->
    [folder] একটি ফোল্ডার
    [library-folders] লাইব্রেরির মতো ফোল্ডার
   *[originals] মূলের পাশে
}: { $folder }
export-preset-include-destination = কোথায় সংরক্ষণ করবেন তা অন্তর্ভুক্ত করুন
export-preset-name-taken = অন্য একটি প্রিসেটের এই নাম আছে
status-export-preset-renamed = এক্সপোর্ট প্রিসেটের নাম "{ $name }" রাখা হয়েছে
error-export-preset-rename = প্রিসেটের নাম পরিবর্তন করতে ব্যর্থ: { $technical-details }
export-preset-update = বর্তমান সেটিংস দিয়ে আপডেট করুন
export-preset-rename-menu = নাম পরিবর্তন…
export-preset-changed-label = { "* " }{ $name }
export-preset-changed-hint = তখন থেকে সেটিংস পরিবর্তিত হয়েছে। প্রিসেট আবার ব্যবহার করতে ক্লিক করুন।

# Galleries and publishing. Gallery names, Hub addresses, links, dates, and
# watermark text are raw data and are not translated.
gallery-link-end = { $end ->
    [week] 7 দিনে
    [month] 30 দিনে
    [three-months] 90 দিনে
    [year] এক বছরে
   *[date] একটি তারিখে
}
gallery-visitors-may = দর্শনার্থীরা পারে
gallery-rights = { $rights ->
   *[view] দেখুন
    [comment] মন্তব্য
    [comment-and-rate] মন্তব্য ও রেট
}
gallery-rights-view-hint = ছবি দেখুন। কেউ সেগুলো সম্পাদনা করতে পারে না।
gallery-rights-comment-hint = ছবি দেখুন এবং মন্তব্য লিখুন। কেউ সেগুলো সম্পাদনা করতে পারে না।
gallery-rights-comment-and-rate-hint = ছবি দেখুন, মন্তব্য লিখুন এবং তারা ও রঙের চিহ্ন দিন। কেউ সেগুলো সম্পাদনা করতে পারে না।
gallery-bring-back = Lumenark-এ ফিরিয়ে আনুন
gallery-bring-back-comments = মন্তব্য
gallery-bring-back-comments-disabled = দর্শনার্থীরা মন্তব্য করতে পারে না
gallery-bring-back-ratings = তারা এবং রঙ
gallery-bring-back-ratings-disabled = দর্শনার্থীরা রেট করতে পারে না
gallery-link-ends = লিংক শেষ হয়
# The order of year, month, and day must stay.
gallery-date-hint = YYYY-MM-DD
gallery-date-invalid = ভবিষ্যতের একটি দিন লিখুন, যেমন 2027-01-31
gallery-publish-heading = { $count ->
    [one] { $count }টি ছবি
   *[other] { $count }টি ছবি
} প্রকাশ করুন
gallery-watermark-value = “{ $text }”
gallery-watermark-none = কিছুই না। দর্শনার্থীরা এটি ছাড়া ছবি ডাউনলোড করতে পারে
gallery-publish = প্রকাশ করুন
gallery-publish-disabled-hint = আগে একটি নাম এবং লিংকের শেষ লিখুন
gallery-section = গ্যালারি
gallery-new-gallery = নতুন গ্যালারি
gallery-name = নাম
gallery-name-hint = দর্শনার্থীরা এটি দেখে
gallery-send-with = ছবির সাথে পাঠান
gallery-send-with-hint = অন্য সব কিছু এই কম্পিউটারে থাকে। এটি পরে পরিবর্তন করা যায় না।
gallery-metadata-title = শিরোনাম
gallery-metadata-caption = ক্যাপশন
gallery-metadata-capture-time = ক্যাপচারের সময়
gallery-metadata-camera = ক্যামেরা এবং এক্সপোজার
gallery-metadata-copyright = নির্মাতা এবং কপিরাইট
gallery-metadata-copyright-hint = ছবির ভিতরে। গ্যালারি এটি দেখায় না
gallery-metadata-location = অবস্থান
gallery-metadata-location-hint = দর্শনার্থীরা দেখতে পারে ছবি কোথায় তোলা হয়েছে
# { $rights } is a stable key: view, comment, or comment-and-rate. { $end } is
# the raw formatted end date.
gallery-existing-terms = দর্শনার্থীরা পারে: { $rights ->
    [view] দেখুন
    [comment] মন্তব্য
   *[comment-and-rate] মন্তব্য ও রেট
}। লিংক { $end } তারিখে শেষ হয়।
gallery-existing-location-shown = এই গ্যালারি এর ছবির অবস্থান দেখায়।
gallery-existing-location-not-shown = এই গ্যালারি এর ছবির অবস্থান দেখায় না।
gallery-existing-photos-hint = এই গ্যালারিতে ইতিমধ্যে থাকা ছবি তাদের নতুন ছবি পায় এবং মন্তব্য রাখে। শিরোনাম এবং অন্যান্য মেটাডেটা যেমন প্রকাশিত হয়েছিল তেমনই থাকে।
gallery-estimate-now = ছবি পাঠানো হওয়ার সময় আপনি কাজ চালিয়ে যেতে পারেন।
gallery-estimate-minutes = { $minutes ->
    [one] Hub-এর অনুরোধের স্বাভাবিক সীমা থাকলে এটি প্রায় এক মিনিট নেয়। আপনি কাজ চালিয়ে যেতে পারেন, এবং Lumenark বন্ধ করতে পারেন। পরের শুরুতে এটি চলতে থাকে।
   *[other] Hub-এর অনুরোধের স্বাভাবিক সীমা থাকলে এটি প্রায় { $minutes } মিনিট নেয়। আপনি কাজ চালিয়ে যেতে পারেন, এবং Lumenark বন্ধ করতে পারেন। পরের শুরুতে এটি চলতে থাকে।
}
gallery-export-to = এতে এক্সপোর্ট করুন
gallery-export-to-choice = { $choice ->
   *[files] ফাইল
    [gallery] গ্যালারি
    [both] উভয়
}
gallery-show-galleries = গ্যালারি দেখান
gallery-pictures = গ্যালারির ছবি
gallery-colors-hint = রঙ sRGB। মূল কখনো গ্যালারিতে পাঠানো হয় না।
gallery-status-watermark-location = ওয়াটারমার্ক ডানে এক্সপোর্ট মডিউলে
error-gallery-edits-save = ছবি প্রকাশিত হয়নি, কারণ সম্পাদনা সংরক্ষণ করা যাচ্ছে না: { $technical-details }
gallery-status-connect-hub = আগে একটি Lumenark Hub-এ সংযোগ করুন
error-gallery-publish = ছবি প্রকাশিত হয়নি: { $technical-details }
status-gallery-added = গ্যালারি “{ $name }”-এ { $count ->
    [one] { $count }টি ছবি
   *[other] { $count }টি ছবি
} যোগ করা হয়েছে

# Gallery window. Dates and server addresses are raw data.
gallery-state-publishing = { $count ->
    [one] প্রকাশ করা হচ্ছে, { $count }টি ছবি বাকি
   *[other] প্রকাশ করা হচ্ছে, { $count }টি ছবি বাকি
}
gallery-state-not-finished = শেষ হয়নি
gallery-state-ended = লিংক শেষ করা হয়েছে
gallery-state-link-ended-on = লিংক { $end } তারিখে শেষ হয়েছে
gallery-state-link-works-until = লিংক { $end } পর্যন্ত কাজ করে
# { $photos } and { $feedback } are raw counts. { $rights } is a stable key:
# view, comment, or comment-and-rate. { $feedback-kind } is zero or nonzero.
gallery-row-summary = { $photos ->
    [one] { $photos }টি ছবি
   *[other] { $photos }টি ছবি
} · দর্শনার্থীরা পারে: { $rights ->
    [view] দেখুন
    [comment] মন্তব্য
   *[comment-and-rate] মন্তব্য ও রেট
}{ $feedback-kind ->
    [zero] { "" }
   *[nonzero] { " · " }{ $feedback ->
        [one] একটি মন্তব্য বা রেটিং
       *[other] { $feedback }টি মন্তব্য এবং রেটিং
    }
}
gallery-copy-link = লিংক কপি করুন
gallery-open = খুলুন
gallery-stop-publishing = প্রকাশনা থামান
gallery-continue = চালিয়ে যান
gallery-change-terms = পরিবর্তন…
gallery-change-terms-hint = দর্শনার্থীরা কী করতে পারে, এবং লিংক কখন শেষ হয়
gallery-change-terms-disabled-hint = লিংক বিদ্যমান থাকলেই সম্ভব
gallery-end-link = লিংক শেষ করুন…
gallery-give-up = হাল ছেড়ে দিন…
gallery-hide-photos = ছবি লুকান
gallery-photos = ছবি
gallery-retry-failed = { $count } ব্যর্থ আবার চেষ্টা করুন
gallery-retry-hint = বর্তমান সম্পাদনা ব্যবহার করে
gallery-take-out = বের করুন…
gallery-take-out-disabled-hint = আগে প্রকাশনা থামান
gallery-status-ended = গ্যালারি শেষ করা হয়েছে। দর্শনার্থীরা আর এটি খুলতে পারে না
error-gallery-store-change = গ্যালারির একটি পরিবর্তন সংরক্ষণ করতে ব্যর্থ: { $technical-details }
gallery-window-title = গ্যালারি
gallery-no-galleries = এখনও কোনো গ্যালারি নেই।
gallery-no-galleries-hint = ছবি প্রকাশ করতে এক্সপোর্ট মডিউলে “গ্যালারি” বেছে নিন।
gallery-on-server = { $server }-এ
gallery-other-computers = অন্যান্য কম্পিউটার থেকে
gallery-other-computers-hint = তাদের নাম, লিংক এবং ছবি শুধু সেখানে জানা
gallery-share-dates = { $created } তারিখে তৈরি, { $ends } তারিখে শেষ
gallery-question-end-title = “{ $name }” শেষ করবেন?
gallery-question-end-body = দর্শনার্থীরা আর গ্যালারি খুলতে পারে না। এটি পূর্বাবস্থায় ফেরানো যায় না, কিন্তু আপনি একটি নতুন লিংক দিয়ে আবার ছবি প্রকাশ করতে পারেন।
gallery-question-end-accept = শেষ করুন
gallery-question-end-share-title = এই লিংক শেষ করবেন?
gallery-question-end-share-body = দর্শনার্থীরা আর গ্যালারি খুলতে পারে না। এটি পূর্বাবস্থায় ফেরানো যায় না।
gallery-question-end-share-accept = লিংক শেষ করুন
gallery-question-take-out-title = গ্যালারি থেকে এই ছবি বের করবেন?
gallery-question-take-out-body = দর্শনার্থীরা আর এটি দেখতে পায় না। ছবি আপনার লাইব্রেরিতে থাকে।
gallery-question-take-out-accept = বের করুন
gallery-change-title = গ্যালারি পরিবর্তন করুন

# Publishing notices, progress, and errors. Gallery names and Hub reasons are
# raw data.
publishing-notice-published = “{ $name }” প্রকাশিত
publishing-notice-not-finished = “{ $name }” শেষ হয়নি
error-galleries-read = গ্যালারি পড়তে ব্যর্থ: { $technical-details }
error-gallery-read = একটি গ্যালারি পড়তে ব্যর্থ: { $technical-details }
error-publishing-failed = প্রকাশনা ব্যর্থ: { $technical-details }
error-publishing-stop = প্রকাশনা থামাতে ব্যর্থ: { $technical-details }
error-publishing-pause-backup = ব্যাকআপের গ্যালারি থামাতে ব্যর্থ: { $technical-details }
publishing-stop-hint = আপনি পরে মেনুতে “গ্যালারি”-এর অধীনে চালিয়ে যেতে পারেন
publishing-progress = { $total }টির মধ্যে { $done }
publishing-continues-in = { $seconds } s-এ চলে
publishing-publishing = প্রকাশ করা হচ্ছে
publishing-hide-message = এই বার্তা লুকান

# Shared shell controls and Settings child pages in this increment.
action-reset = রিসেট
action-export = এক্সপোর্ট…
action-import = ইম্পোর্ট…
# { $name } is the freshly rendered section title, not a cached fragment.
section-reset-hint = { $name }-এ পরিবর্তন পূর্বাবস্থায় ফেরান
settings-name-label = নাম

# Appearance and theme settings. Theme names, paths, and file values are raw data.
theme-title = থিম
theme-save-as = এভাবে সংরক্ষণ…
theme-save-as-hint = বর্তমান চেহারা একটি নামে সংরক্ষণ করুন
# { $name } is the raw built-in or user theme name.
theme-reset-hint = “{ $name }”-এ ফিরে যান
theme-update = আপডেট
# { $name } is the raw built-in or user theme name.
theme-update-hint = “{ $name }”-এ বর্তমান চেহারা সংরক্ষণ করুন
theme-rename = নাম পরিবর্তন…
theme-delete-hint = বর্তমান চেহারা থাকে
theme-export-hint = অন্য কম্পিউটারের জন্য বর্তমান চেহারা একটি ফাইল হিসেবে সংরক্ষণ করুন
theme-import-hint = একটি ফাইল থেকে থিম যোগ করুন, এবং ব্যবহার করুন
theme-name-hint = নাম
theme-save-anyway = তবুও সংরক্ষণ করুন
theme-name-disabled-hint = একটি নাম বেছে নিন যা অন্য কোনো থিমের নেই
theme-faint-warning = ⚠ কিছু টেক্সট সহজে পড়ার জন্য খুব ফ্যাকাশে। নিচের তালিকা দেখুন।
# { $name } is the raw built-in or user theme name.
status-theme-saved = থিম “{ $name }” সংরক্ষিত হয়েছে
# { $name } is the raw new theme name.
status-theme-renamed = থিমের নাম “{ $name }” রাখা হয়েছে
# { $name } is the raw deleted theme name.
status-theme-deleted = থিম “{ $name }” মুছে ফেলা হয়েছে
error-themes-save = থিম সংরক্ষণ করতে ব্যর্থ: { $technical-details }
# { $path } is the raw export destination.
status-theme-exported = { $path }-এ এক্সপোর্ট করা হয়েছে
error-theme-export = থিম এক্সপোর্ট করতে ব্যর্থ: { $technical-details }
error-theme-import = থিম ইম্পোর্ট করতে ব্যর্থ: { $technical-details }
# { $name } is the raw imported theme name.
status-theme-imported = থিম “{ $name }” ইম্পোর্ট করা হয়েছে
theme-file-filter = থিম
theme-accent-color = অ্যাকসেন্ট রঙ
theme-choose-color-hint = যেকোনো রঙ বেছে নিন
theme-other-color = অন্যান্য
theme-around-photo = ছবির চারপাশে
theme-around-photo-hint = শুধু ধূসর, কারণ একটি টিন্ট আপনি কীভাবে রঙ দেখেন তা পরিবর্তন করবে
theme-spacing = ফাঁক
# { $density } is a stable select key, not display text.
theme-density = { $density ->
    [comfortable] আরামদায়ক
   *[compact] কম্প্যাক্ট
}
theme-text-size = টেক্সটের আকার
# { $size } is the raw base-10 percentage, without locale-specific grouping.
theme-text-size-value = { $size } %
# { $key } is the technical platform modifier token.
theme-text-size-shortcut = বা { $key } সাথে +, −, বা 0 চাপুন
theme-legibility = পাঠযোগ্যতা
# { $ratio } is pre-rounded by the app to preserve the legacy display exactly.
theme-contrast-ratio = 1-এর মধ্যে { $ratio }
theme-contrast-good = ভালো
theme-contrast-too-faint = ⚠ খুব ফ্যাকাশে
theme-contrast-minimum = কনট্রাস্ট কমপক্ষে 4.5 থেকে 1 হওয়া উচিত।
# { $accent } is a stable service descriptor key, not display text.
theme-accent-name = { $accent ->
    [orange] কমলা
    [yellow] হলুদ
    [green] সবুজ
    [teal] টিল
    [blue] নীল
    [violet] ভায়োলেট
   *[pink] গোলাপি
}
# { $gray } is a stable app descriptor key, not display text.
theme-gray-name = { $gray ->
    [black] কালো
    [near-black] প্রায় কালো
    [dark-gray] গাঢ় ধূসর
    [middle-gray] মধ্যম ধূসর
    [light-gray] হালকা ধূসর
   *[white] সাদা
}
# { $contrast } is a stable service descriptor key, not display text.
theme-contrast-name = { $contrast ->
    [text-on-panels] প্যানেলে টেক্সট
    [secondary-text-on-panels] প্যানেলে মাধ্যমিক টেক্সট
    [accent-on-panels] প্যানেলে অ্যাকসেন্ট রঙ
   *[text-on-accent] অ্যাকসেন্ট রঙে টেক্সট
}

# Custom metadata fields and templates. Names, namespaces, and values are raw data.
custom-fields-description = অন্যান্য জায়গায় নেই এমন তথ্যের জন্য ফিল্ড, যেমন একটি ক্লায়েন্ট বা কাজের নম্বর। লাইব্রেরিতে ছবির পাশে সেগুলো পূরণ করুন। সেগুলো XMP সাইডকারের এবং সকল মেটাডেটা সহ এক্সপোর্টেরও অংশ।
custom-fields-library-unavailable = লাইব্রেরি উপলভ্য নয়।
custom-field-new-name-hint = একটি নতুন ফিল্ডের নাম
custom-field-delete-hint = এই ফিল্ড মুছুন
custom-field-delete-disabled-hint = ছবি বা টেমপ্লেট এই ফিল্ড ব্যবহার করে, বা একবার করেছিল। আপনি শুধু নাম পরিবর্তন করতে পারেন।
custom-field-not-used = ব্যবহৃত নয়
# { $source } is the raw field namespace.
custom-field-not-used-from-source = ব্যবহৃত নয়, { $source } থেকে
# { $count } is numeric and { $source } is the raw field namespace.
custom-field-used-from-source = { $count ->
    [one] { $count }টি ছবি
   *[other] { $count }টি ছবি
}, { $source } থেকে
# { $id } is the raw stable custom-field identifier in a diagnostic.
error-custom-field-not-found = ক্যাটালগে কাস্টম ফিল্ড পাওয়া যায়নি: { $id }
# { $id } is the raw stable custom-field identifier in a diagnostic.
error-custom-field-in-use = কাস্টম ফিল্ড এখনও মান বা টেমপ্লেট দ্বারা ব্যবহৃত: { $id }
# { $id } is the raw stable custom-template identifier in a diagnostic.
error-custom-template-not-found = ক্যাটালগে কাস্টম মেটাডেটা টেমপ্লেট পাওয়া যায়নি: { $id }
# { $name } is the raw conflicting custom-metadata name.
error-custom-metadata-name-exists = কাস্টম মেটাডেটা নাম { $name } ইতিমধ্যে এখানে ব্যবহৃত
# Raw inner diagnostic from the structured invalid-metadata variant.
error-custom-metadata-invalid = অবৈধ কাস্টম মেটাডেটা: { $technical-details }
# Compatibility for an unstructured error; the complete value is raw details.
error-custom-metadata-raw = { $technical-details }
custom-templates-description = প্রায়ই একই টেক্সট, যেমন একটি ক্লায়েন্টের জন্য। লাইব্রেরিতে ছবির পাশে একটি টেমপ্লেট ব্যবহার করুন, বা ছবি ইম্পোর্ট করার সময়। এটি কখনো একটি মান প্রতিস্থাপন করে না।
custom-templates-add-field-first = আগে একটি কাস্টম ফিল্ড যোগ করুন।
custom-template-name-hint = Client X
custom-template-value-hint = পূরণ করা হয়নি
custom-template-save = টেমপ্লেট সংরক্ষণ করুন
custom-template-save-disabled-hint = একটি নাম, এবং কমপক্ষে একটি ফিল্ডের জন্য টেক্সট লিখুন
custom-template-edit = সম্পাদনা…
custom-template-edit-hint = এই টেমপ্লেট পরিবর্তন করুন। ছবি তাদের মান রাখে
custom-template-delete-hint = এই টেমপ্লেট মুছুন। ছবি তাদের মান রাখে
custom-template-new = নতুন টেমপ্লেট…

# Collaboration name editing. The persisted fallback attribution stays raw.
collaboration-name-description = নতুন মন্তব্য যে ডিসপ্লে নাম দিয়ে স্বাক্ষরিত হয়। এটি পরিবর্তন বিদ্যমান মন্তব্য পরিবর্তন করে না। নামটি এই ব্যবহারকারী এবং কম্পিউটারের স্থানীয়; সেটিংস প্রোফাইল এবং এক্সপোর্ট করা প্রোফাইল ফাইলে এটি নেই। যদি আপনি একটি Lumenark Hub-এ সংযোগ করেন, অন্যরা সেখানে এই নাম দেখে।
collaboration-name-title = নতুন মন্তব্যের জন্য নাম
collaboration-save-name = নাম সংরক্ষণ করুন
collaboration-reset-os-name = OS নামে রিসেট করুন
collaboration-reset-os-name-hint = এই কম্পিউটারের ব্যবহারকারী অ্যাকাউন্টের নাম আবার ব্যবহার করুন
status-collaboration-name-os = নামটি আবার OS অ্যাকাউন্ট নাম
status-collaboration-name-saved = সহযোগিতার নাম সংরক্ষিত
collaboration-name-error-empty = অবৈধ মন্তব্য: একটি মন্তব্য লেখক খালি হতে পারে না
# { $max } is the raw Unicode-scalar limit from the core validation rule.
collaboration-name-error-too-long = অবৈধ মন্তব্য: একটি মন্তব্য লেখক { $max } অক্ষরের বেশি হতে পারে না
collaboration-name-error-control = অবৈধ মন্তব্য: একটি মন্তব্য লেখক-এ অসমর্থিত নিয়ন্ত্রণ অক্ষর আছে

# Shortcut settings. Action/category/context arguments are stable select keys.
# { $action } is a stable ShortcutAction key, never a translated label.
shortcut-action-name = { $action ->
    [undo] পূর্বাবস্থা
    [redo] পুনরায়
    [copy-adjustments] সমন্বয় কপি করুন
    [paste-adjustments] সমন্বয় পেস্ট করুন
    [new-layer] নতুন লেয়ার
    [group-layers] লেয়ার গ্রুপ করুন
    [ungroup-layers] লেয়ারের গ্রুপ ভাঙুন
    [duplicate-layer] লেয়ার নকল করুন
    [toggle-layer] লেয়ার দেখান বা লুকান
    [brush-size-down] ব্রাশের আকার কমান
    [brush-size-up] ব্রাশের আকার বাড়ান
    [previous-photo] আগের ছবি
    [next-photo] পরবর্তী ছবি
    [show-before] আগে দেখান
    [toggle-compare] আগে ও পরে তুলনা করুন
    [toggle-filmstrip] ফিল্মস্ট্রিপ
    [toggle-mask-overlay] মাস্ক ওভারলে
    [toggle-focus-points] ফোকাস পয়েন্ট
    [show-camera-jpeg] ক্যামেরা JPEG
    [toggle-focus-mode] ফোকাস মোড
    [toggle-second-window] দ্বিতীয় উইন্ডো
    [tool-cursor] কার্সর টুল
    [tool-crop] ক্রপ টুল
    [tool-brush] ব্রাশ টুল
    [tool-dodge-burn] Dodge এবং burn
    [tool-repair] মেরামত টুল
    [tool-grey] নিরপেক্ষ ধূসর বেছে নিন
    [show-grid] গ্রিড
    [show-loupe] লুপ
    [compare-photos] দুটি ছবি তুলনা করুন
    [select-all] সকল ছবি নির্বাচন করুন
    [open-photo] ছবি খুলুন
    [rating-0] রেটিং: কোনো তারা না
    [rating-1] রেটিং: 1 তারা
    [rating-2] রেটিং: 2 তারা
    [rating-3] রেটিং: 3 তারা
    [rating-4] রেটিং: 4 তারা
    [rating-5] রেটিং: 5 তারা
    [flag-pick] ফ্ল্যাগ: বাছাই
    [flag-reject] ফ্ল্যাগ: বাতিল
    [flag-none] ফ্ল্যাগ: কোনোটি না
    [label-red] লেবেল: লাল
    [label-orange] লেবেল: কমলা
    [label-yellow] লেবেল: হলুদ
    [label-green] লেবেল: সবুজ
    [label-blue] লেবেল: নীল
    [label-purple] লেবেল: বেগুনি
    [label-magenta] লেবেল: ম্যাজেন্টা
    [capture] ক্যামেরা দিয়ে ছবি তুলুন
    [delete] মুছুন (লেয়ার, মেরামত বা ছবি)
    [cancel] বাতিল বা বন্ধ
    [import] ছবি ইম্পোর্ট করুন
    [export] ছবি এক্সপোর্ট করুন
   *[settings] সেটিংস
}
# { $category } is a stable ShortcutCategory key, never a translated label.
shortcut-category-name = { $category ->
    [general] সাধারণ
    [library] লাইব্রেরি
    [rating-flags-labels] রেটিং, ফ্ল্যাগ এবং লেবেল
    [edit] সম্পাদনা
    [tools] টুল
    [layers] লেয়ার
   *[view] ভিউ
}
# { $context } is a stable shortcut-context key.
shortcut-context = { $context ->
    [library] লাইব্রেরিতে
    [develop] ডেভেলপে
   *[everywhere] { "" }
}
shortcut-search = খুঁজুন
shortcut-reset-all = সব রিসেট করুন
shortcut-export-hint = অন্য কম্পিউটারের জন্য শর্টকাট একটি ফাইল হিসেবে সংরক্ষণ করুন
shortcut-same-key-hint = একই কী লাইব্রেরি এবং ডেভেলপে ভিন্ন কাজ করতে পারে।
shortcut-nothing-found = কিছু পাওয়া যায়নি
shortcut-press-key = একটি কী চাপুন…
shortcut-no-key = কোনো কী না
shortcut-no-binding = কিছুই না
shortcut-choose-key-hint = অন্য কী বেছে নিতে ক্লিক করুন
# { $names } is rendered on demand from neutral actions by complete list messages.
shortcut-conflict-also-used = এছাড়াও ব্যবহৃত { $names }-এর জন্য
# { $binding } is a technical key token; { $names } is a freshly rendered list.
shortcut-conflict-description = { $binding } ইতিমধ্যে { $names }-এর জন্য ব্যবহৃত।
# { $names } is rendered on demand from neutral actions by complete list messages.
shortcut-conflict-take-hint = তখন { $names }-এর জন্য কোনো কী নেই
# { $action } is the freshly rendered action label.
shortcut-conflict-take = “{ $action }”-এর জন্য ব্যবহার করুন
shortcut-choose-another-key = অন্য কী বেছে নিন
# One quoted action name; { $name } is freshly rendered, not cached.
shortcut-list-one = “{ $name }”
# Two quoted action names; both values are freshly rendered, not cached.
shortcut-list-two = “{ $first }” এবং “{ $second }”
# A complete recursive list message; { $rest } is rendered on demand, not cached.
shortcut-list-many = “{ $first }” এবং { $rest }
shortcut-file-filter = কীবোর্ড শর্টকাট
# { $path } is the raw export destination.
status-shortcuts-exported = { $path }-এ এক্সপোর্ট করা হয়েছে
error-shortcuts-export = শর্টকাট এক্সপোর্ট করতে ব্যর্থ: { $technical-details }
status-shortcuts-imported = শর্টকাট ইম্পোর্ট করা হয়েছে
error-shortcuts-import = শর্টকাট ইম্পোর্ট করতে ব্যর্থ: { $technical-details }

# Screen colors on the Settings Color page. Color-space names (sRGB, Display
# P3, Adobe RGB), ICC file names, physical screen names, and screen IDs are
# raw technical values and never translated. { $kind } is a stable app-side key.
settings-screen-colors-automatic = স্বয়ংক্রিয়
settings-screen-colors-hint = আপনার স্ক্রিন যে রঙ দেখাতে পারে
settings-screen-colors-profile-button = প্রোফাইল…
settings-screen-colors-profile-hint = একটি ক্যালিব্রেটেড স্ক্রিনের প্রোফাইল ব্যবহার করুন (ICC ফাইল)
settings-screen-colors-each-screen = প্রতিটি স্ক্রিনের নিজস্ব পছন্দ আছে। অন্যটির জন্য, আগে Lumenark-এর উইন্ডো সেখানে সরান।
settings-screen-colors-note = { $kind ->
    [from-display-p3] macOS আপনার প্রতিটি স্ক্রিনের জন্য রঙ রূপান্তর করে, তাই বেছে নেওয়ার কিছু নেই। এটি সেগুলো Display P3-তে পায়, যাতে sRGB-এর চেয়ে বেশি রঙ আছে।
    [from-srgb-macos] macOS আপনার প্রতিটি স্ক্রিনের জন্য রঙ রূপান্তর করে, তাই বেছে নেওয়ার কিছু নেই।
    [from-srgb] এই স্ক্রিনের জন্য HDR বা স্বয়ংক্রিয় রঙ পরিচালনা চালু, তাই Windows রঙ রূপান্তর করে। উভয় বন্ধ হলে আপনার নিজস্ব পছন্দ আবার ব্যবহৃত হয়।
    [own-choice] এটি আপনার নিজস্ব পছন্দ, সিস্টেমে যা সেট করা থাকুক না কেন।
    [probably-from-srgb] আপনার ডেস্কটপ স্ক্রিনের জন্য রঙ রূপান্তর করে এবং sRGB প্রত্যাশা করে। আপনি নিশ্চিত না হলে অন্য কিছু বেছে নেবেন না যে yours তেমন করে না।
    [no-profile] সিস্টেমে এই স্ক্রিনের জন্য কোনো রঙ প্রোফাইল সেট নেই, তাই sRGB ব্যবহৃত হয়।
    [unusable] সিস্টেমে সেট করা রঙ প্রোফাইল ব্যবহার করা যাচ্ছে না, তাই sRGB ব্যবহৃত হয়।
   *[system-profile] সিস্টেমে এই স্ক্রিনের জন্য সেট করা রঙ প্রোফাইল ব্যবহৃত হয়।
}

# High dynamic range of a window. "HDR", "nits", "DisplayHDR 600", and version
# numbers are technical tokens. { $kind } is a stable app-side key; { $peak }
# is the raw base-10 brightness in nits; { $headroom } is pre-rounded by the
# app to preserve the legacy display exactly.
screens-hdr-button-name = HDR
screens-hdr-show-highlights = সাদা থেকে উজ্জ্বল হাইলাইটস দেখান
screens-hdr-problem = { $kind ->
    [no-brighter] এই স্ক্রিন সাদা থেকে উজ্জ্বল কিছু দেখায় না।
    [off-windows] এই স্ক্রিনে HDR নেই, বা Windows সেটিংসে, System > Display-এর অধীনে বন্ধ।
    [needs-wayland] Linux-এ এটি Wayland সহ একটি ডেস্কটপ প্রয়োজন, যেমন GNOME 48 বা KDE Plasma 6.3 এবং পরে।
    [desktop-unsupported] আপনার ডেস্কটপ এটি সমর্থন করে না। এটি GNOME 48 বা KDE Plasma 6.3 এবং পরে প্রয়োজন।
    [driver-too-old] এই স্ক্রিনের জন্য HDR বন্ধ, বা গ্রাফিক্স কার্ডের ড্রাইভার খুব পুরানো। এটি Mesa 25.1 এবং পরে, বা NVIDIA থেকে একটি সাম্প্রতিক প্রয়োজন।
   *[off-system] সিস্টেম সেটিংসে, Displays-এর অধীনে HDR বন্ধ, বা স্ক্রিনে কোনোটি নেই।
}
screens-hdr-peak-label = স্ক্রিনের সবচেয়ে উজ্জ্বল হাইলাইটস
screens-hdr-peak-unknown = অজানা
screens-hdr-peak-nits = { $peak } nits
screens-hdr-peak-hint = আপনার ডেস্কটপ এটি বলে না। এটি স্ক্রিনের প্রযুক্তিগত ডেটায়, যেমন DisplayHDR 600-এর জন্য 600।
screens-hdr-headroom-note = হাইলাইটস সাদা থেকে { $headroom } গুণ পর্যন্ত উজ্জ্বল। সফট প্রুফ, থাম্বনেইল এবং সাধারণ স্ক্রিনের ফাইলের উজ্জ্বল হাইলাইটস নেই।

# The color profile of a screen. { $technical-details } is the raw, untranslated
# diagnostic of the image or operating-system library.
error-screen-color-profile = স্ক্রিনের রঙ প্রোফাইল ব্যবহার করা যাচ্ছে না: { $technical-details }

# The screen of the second window. Screen names, connectors, and pixel sizes
# are raw values; the app owns only their presentation. { $screen } is the raw
# label of a screen, { $name } and { $connector } its raw name and connector,
# and { $width }/{ $height } raw pixel counts without locale grouping.
screens-second-screen-desktop = ডেস্কটপ যেখানে রাখে
screens-second-screen-missing = { $screen }, সংযুক্ত নয়
screens-second-screen-label = { $name } ({ $connector })
screens-second-screen-size = { $screen }, { $width } × { $height }
screens-second-screen-hint = খোলার সময় উইন্ডো এই স্ক্রিন পূর্ণ করে
status-second-screen-disconnected = দ্বিতীয় উইন্ডোর স্ক্রিন বিচ্ছিন্ন হয়েছে

# The second window. The button label reuses library-second-window and the
# empty canvas reuses develop-no-photo-open. The product name in the titles is
# not translated; { $filename } is the raw file name of the open photo, and
# { $technical-details } a raw, untranslated diagnostic. The dash in the titles
# is an en dash with a space on each side, as before.
screens-second-window-button-hint = অন্য স্ক্রিনের জন্য একটি উইন্ডোতে ছবি দেখান
screens-second-window-title-photo = { $filename } – Lumenark
screens-second-window-title-no-photo = দ্বিতীয় উইন্ডো – Lumenark
error-second-window-update = দ্বিতীয় উইন্ডো আপডেট করতে ব্যর্থ: { $technical-details }
screens-second-window-full-screen-hint = ফ্রেম ছাড়া
screens-second-window-full-screen = পূর্ণ স্ক্রিন
screens-second-window-leave-full-screen = পূর্ণ স্ক্রিন ছাড়ুন

# Pen pressure and the Settings Pen page. { $use } is a stable PressureUse
# key; the services crate keeps only its neutral English name, and the app
# maps the key to this message at its boundary. Device and tablet names stay
# raw.
pen-pressure-use = { $use ->
    [nothing] কিছুই না
    [size] আকার
    [strength] শক্তি
   *[both] আকার এবং শক্তি
}
pen-pressure-use-hint = পেন আরও জোরে চাপলে কী পরিবর্তন হয়। শেষ স্ট্রোক যেমন আছে তেমনই থাকে।
pen-settings-brush-title = ব্রাশ
pen-settings-pressure-changes = চাপ পরিবর্তন করে
pen-settings-feel = অনুভূতি
pen-settings-feel-soft = নরম
pen-settings-feel-firm = শক্ত
pen-settings-feel-hint = আপনাকে কতটা জোরে চাপতে হবে। মধ্যম জন্য ডাবল-ক্লিক করুন।
pen-settings-smallest-size = সবচেয়ে ছোট আকার
pen-settings-smallest-size-hint = খুব হালকা চাপে ব্রাশের আকার
pen-settings-smallest-size-disabled = চাপ আকার পরিবর্তন করে না
pen-settings-smallest-strength = সবচেয়ে ছোট শক্তি
pen-settings-smallest-strength-hint = খুব হালকা চাপে ব্রাশের শক্তি
pen-settings-smallest-strength-disabled = চাপ শক্তি পরিবর্তন করে না
pen-settings-smooth-strokes = মসৃণ স্ট্রোক
pen-settings-smooth-strokes-hint = একটি কাঁপা হাত সমান করে। রেখা পরে পেন অনুসরণ করে।
pen-settings-try-title = পেন চেষ্টা করুন
pen-settings-second-window-title = দ্বিতীয় উইন্ডো
pen-settings-touch-title = স্পর্শ
pen-settings-fingers-move = আঙুল ছবি সরায় এবং জুম করে
pen-settings-fingers-move-hint = অন্যথায়, তারা রং করে। একটি পেন ব্যবহৃত হওয়ার সময় তালু উপেক্ষা করা হয়।
pen-settings-found-tablets-title = পাওয়া ট্যাবলেট
pen-settings-tablet-keys-title = ট্যাবলেটের কী এবং ডায়াল

# The tablets and the current pen state. { $platform } is a stable key:
# windows, macos, or other. Device names are raw. { $capabilities } is a
# stable key of the reported capability set, in the fixed order pressure,
# tilt, eraser. { $button } is a stable PenButton key. The held-button
# messages are complete, so Rust never joins translated fragments; there are
# at most three buttons.
pen-no-tablets-help = { $platform ->
    [windows] কোনো ট্যাবলেট পাওয়া যায়নি। Windows-এ পেন মাউসের মতো কাজ করে; চাপের জন্য ট্যাবলেট ড্রাইভারে "Windows Ink" প্রয়োজন।
    [macos] কোনো ট্যাবলেট পাওয়া যায়নি। macOS-এ, Lumenark এখনও পেন পড়তে পারে না; সেগুলো মাউসের মতো কাজ করে।
   *[other] কোনো ট্যাবলেট পাওয়া যায়নি। Wayland-এ, ডেস্কটপকে ট্যাবলেট প্রোটোকল সমর্থন করতে হবে। X11-এ, পেন মাউসের মতো কাজ করে। ডেস্কটপ সেটিংসে কোনো ট্যাবলেট না দেখালে, ড্রাইভার পেনকে মাউস হিসেবে উপস্থাপন করতে পারে।
}
pen-device-capabilities = { $capabilities ->
    [none] কোনো ক্ষমতা রিপোর্ট করা হয়নি
    [pressure] চাপ
    [tilt] কাত
    [eraser] ইরেজার
    [pressure-tilt] চাপ, কাত
    [pressure-eraser] চাপ, ইরেজার
    [tilt-eraser] কাত, ইরেজার
   *[pressure-tilt-eraser] চাপ, কাত, ইরেজার
}
pen-now-label = এখন পেন:
pen-now-away = দূরে
pen-now-tip = টিপ
pen-now-eraser = ইরেজার
pen-button-name = { $button ->
    [tip] টিপ
    [lower] নিচের বোতাম
   *[upper] উপরের বোতাম
}
pen-now-buttons-one = ({ $first })
pen-now-buttons-two = ({ $first }, { $second })
pen-now-buttons-three = ({ $first }, { $second }, { $third })

# The field to try the pen. { $percent } is pre-formatted in Rust to preserve
# the legacy display exactly, without locale grouping. { $platform } is a
# stable key: windows, macos, or other.
pen-trial-draw-here = এখানে আঁকুন। কোনো ছবি পরিবর্তন হয় না।
pen-trial-clear = মুছুন
pen-trial-pressure = চাপ { $percent } %
pen-trial-no-pressure = কোনো চাপ পাওয়া যায়নি
pen-no-pressure-help = { $platform ->
    [windows] এটি একটি মাউস ছিল, বা চাপ ছাড়া একটি পেন। একটি পেনের জন্য, ট্যাবলেট ড্রাইভারের সেটিংসে "Windows Ink" চালু করুন।
    [macos] macOS-এ, Lumenark এখনও পেনের চাপ পড়তে পারে না।
   *[other] এটি একটি মাউস ছিল, বা চাপ ছাড়া একটি পেন। Lumenark Wayland-এ চাপ পড়ে, এখনও X11-এ নয়। ডেস্কটপ সেটিংসে কোনো ট্যাবলেট না দেখালে, ড্রাইভার পেনকে মাউস হিসেবে উপস্থাপন করতে পারে।
}

# The tablet toolbar of the second window. { $tools } is a stable TabletTools
# key. The repair, undo, redo, and full-screen hints reuse
# develop-tool-repair-help, library-undo, library-redo, and
# screens-second-window-full-screen (same concept and exact English).
pen-tablet-tools = { $tools ->
    [with-pen] সেখানে পেন ব্যবহৃত হলে
    [always] সর্বদা
   *[never] কখনো না
}
pen-tablet-move-photo-hint = ছবি সরান
pen-tablet-brush-hint = লেয়ারের মাস্ক রং করুন
pen-tablet-erase-hint = মাস্ক থেকে মুছুন
pen-tablet-slider-size = আকার
pen-tablet-slider-strength = শক্তি
pen-tablet-mask-hint = নির্বাচিত লেয়ারের মাস্ক লাল রং করুন

# The second-window settings on the Pen page. Screen names stay raw.
pen-second-window-description = একই ছবি দেখায়, স্ক্রিন সহ একটি ট্যাবলেটের জন্য বা অন্য যেকোনো। ডেস্কটপকে প্রধান স্ক্রিন প্রসারিত করতে হবে, মিরর না করতে।
pen-second-window-screen = স্ক্রিন
pen-second-window-tools = টুল
pen-second-window-tools-hint = দ্বিতীয় উইন্ডোতে ব্রাশ, ইরেজার এবং মেরামত
pen-second-window-side-label = টুলের পাশ
pen-second-window-side-left = বাম
pen-second-window-side-right = ডান
pen-second-window-open-with-app = স্ক্রিন সংযুক্ত থাকলে অ্যাপের সাথে খুলুন
pen-second-window-open-with-app-disabled = আগে একটি স্ক্রিন বেছে নিন
pen-second-window-show-pen = প্রধান উইন্ডোতেও পেন দেখান
pen-second-window-main-follows = প্রধান উইন্ডো ছবির একই অংশ দেখায়
pen-second-window-main-follows-hint = দ্বিতীয় উইন্ডোতে জুমিং এবং সরানো প্রধানটিতেও একই করে
pen-second-window-close = দ্বিতীয় উইন্ডো বন্ধ করুন
pen-second-window-open = দ্বিতীয় উইন্ডো খুলুন

# The keys and dials of a tablet. Tablet names are raw and stay the
# serialization keys; only their display labels are app-owned. { $use } is a
# stable DialUse key. { $platform } is a stable key: linux or other. { $kind }
# is a stable DialKind key: dial, ring, or strip. { $number } is pre-formatted
# in Rust to preserve the legacy display exactly.
pen-dial-use = { $use ->
    [nothing] কিছুই না
    [brush-size] ব্রাশের আকার
    [brush-strength] ব্রাশের শক্তি
    [zoom] জুম
    [photos] পরবর্তী এবং আগের ছবি
   *[history] পুনরায় এবং পূর্বাবস্থা
}
pen-no-keys-help = { $platform ->
    [linux] ডেস্কটপ কোনো কী বা ডায়াল রিপোর্ট করে না। এটি Wayland-এ ট্যাবলেটের জন্য করে যা এটি চেনে, যতক্ষণ তাদের সেটিংসে অন্য ব্যবহার না থাকে। যদি একটি ড্রাইভার তাদের জন্য কীবোর্ড শর্টকাট পাঠায়, ড্রাইভারে সেগুলো বেছে নিন, এবং এখানে খুঁজুন বা পরিবর্তন করুন:
   *[other] এই সিস্টেমে, ট্যাবলেটের ড্রাইভার এর কী এবং ডায়ালের জন্য কীবোর্ড শর্টকাট পাঠায়। ড্রাইভারে সেগুলো বেছে নিন, এবং এখানে খুঁজুন বা পরিবর্তন করুন:
}
pen-tablet-keys-shortcuts-button = শর্টকাট…
pen-tablet-keys-hint = এখানে খুঁজে পেতে একটি কী চাপুন বা ডায়াল ঘোরান। ইতিমধ্যে, তারা অন্য কিছু করে না।
pen-tablet-fallback-name = ট্যাবলেট
pen-dial-kind-name = { $kind ->
    [dial] ডায়াল
    [ring] রিং
   *[strip] স্ট্রিপ
}
pen-dial-kind-name-numbered = { $kind ->
    [dial] ডায়াল { $number }
    [ring] রিং { $number }
   *[strip] স্ট্রিপ { $number }
}
pen-key-name = কী { $number }
pen-key-action-nothing = কিছুই না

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
ai-feature-suggest-keywords = কীওয়ার্ড প্রস্তাব করুন
ai-provider-choice = { $provider ->
    [ollama-local] Ollama দিয়ে
    [mistral-cloud] Mistral AI দিয়ে ☁
    [claude-cloud] Anthropic Claude দিয়ে ☁
    [openai-compatible] অন্য সার্ভার দিয়ে (OpenAI-compatible) ☁
   *[other] { $provider }
}
ai-provider-off = বন্ধ
ai-settings-empty-hint = প্রস্তাবিত কীওয়ার্ড লাইব্রেরিতে “কীওয়ার্ড প্রস্তাব করুন” দিয়ে যোগ করা হয়।
ai-introduction-ollama = Ollama একটি বিনামূল্য অ্যাপ যা আপনার কম্পিউটারে AI মডেল চালায়। ollama.com থেকে ইনস্টল করুন, এবং তারপর ছবি দেখতে পারে এমন একটি মডেল, যেমন llava।
ai-introduction-mistral = আপনার ফ্রান্সের একটি কোম্পানি Mistral AI-তে একটি অ্যাকাউন্ট এবং console.mistral.ai থেকে একটি API কী প্রয়োজন। Mistral AI প্রতিটি ছবির জন্য চার্জ করতে পারে।
ai-introduction-anthropic = আপনার USA-এর একটি কোম্পানি Anthropic-এ একটি অ্যাকাউন্ট এবং platform.claude.com থেকে একটি API কী প্রয়োজন। Anthropic প্রতিটি ছবির জন্য চার্জ করে। মডেল claude-haiku-5-5 ডিফল্টের চেয়ে অনেক কম খরচ করে।
ai-introduction-openai-compatible = OpenAI এবং অন্যান্য অনেক প্রোভাইডার, এবং LM Studio-এর মতো আপনার নিজস্ব কম্পিউটারের প্রোগ্রামও। বেশিরভাগ প্রোভাইডারের একটি API কী প্রয়োজন এবং প্রতিটি ছবির জন্য চার্জ করে।
ai-settings-address = ঠিকানা
ai-settings-model = মডেল
ai-settings-endpoint-hint = যেমন https://api.openai.com/v1
ai-settings-model-hint = একটি মডেল যা ছবি দেখতে পারে
ai-permission-local = ছবি এই কম্পিউটারে থাকে।
ai-permission-remote = ☁ ছবি { $server }-এ পাঠানো হয়
ai-permission-explanation = শুধু যখন আপনি কীওয়ার্ড চান, বা নিচে যে অ্যাসিস্ট্যান্টকে অনুমতি দেন। সেগুলো অবস্থান এবং অন্যান্য মেটাডেটা ছাড়া ছোট কপি। প্রোভাইডার সিদ্ধান্ত নেয় সেগুলো কতক্ষণ রাখে।
ai-permission-allow = সেখানে ছবি পাঠানোর অনুমতি দিন
ai-permission-assistants = অ্যাসিস্ট্যান্টও সেখানে ছবি পাঠাতে পারে
ai-permission-assistants-hint = অ্যাসিস্ট্যান্টস-এর অধীনে আপনি যে অ্যাসিস্ট্যান্ট সংযুক্ত করেছেন তাদের জন্য। তারা ছবি বেছে নেয়, এবং প্রোভাইডার প্রতিটির জন্য চার্জ করতে পারে
ai-api-key-label = API কী
ai-api-key-temporary = ✔ Lumenark বন্ধ করার পর্যন্ত রাখা
ai-api-key-keychain = ✔ এই কম্পিউটারের কীচেইনে
ai-api-key-remove = কী সরান
ai-api-key-save = কী সংরক্ষণ করুন
ai-check-connection = সংযোগ পরীক্ষা করুন
ai-check-no-photo-hint = কোনো ছবি পাঠায় না
# Complete health presentation. App-owned health prose is selected by stable
# keys; raw fallback diagnostics, model names, statuses, and installed-model
# lists remain named raw values. The healthy branch owns the check and space.
ai-check-health = { $works-kind ->
    [healthy] { "✔ " }
   *[unavailable] { "" }
}{ $health-kind ->
    [ready] মডেল { $model } ব্যবহার করতে প্রস্তুত
    [reachable-unknown] { $provider }-এ পৌঁছানো যায়, কিন্তু বলে না এতে { $model } আছে কিনা
    [model-missing] { $provider }-এর মডেল { $model } নেই
    [model-cannot-see] মডেল { $model } ছবি দেখতে পারে না
    [ollama-status] Ollama স্ট্যাটাস { $status } ফেরত দিয়েছে
    [ollama-missing] Ollama-এর মডেল { $model } নেই। এটি ইনস্টল করুন: ollama pull { $model }{"\\u000A"}ইনস্টল করা মডেল: { $installed-kind ->
        [none] কোনোটি না
       *[present] { $installed }
    }
   *[raw] { $technical-details }
}
ai-choose-provider-first = আগে সেটিংসে কীভাবে কীওয়ার্ড প্রস্তাব করবেন তা বেছে নিন
ai-allow-photos-first = আগে সেটিংসে প্রোভাইডারে ছবি পাঠানোর অনুমতি দিন
ai-no-catalog-open = কোনো ক্যাটালগ খোলা নেই
# The problem is rendered from its own stable source on every rebuild.
ai-keywords-provider-error = কীওয়ার্ড প্রস্তাব করা যাচ্ছে না: { $problem-kind ->
    [none] { "" }
   *[present] { $problem }
}
ai-key-remove-failed = API কী কীচেইন থেকে মোছা যায়নি: { $kind ->
    [missing] API কী এই কম্পিউটারে নেই। সেটিংসে আবার লিখুন
    [locked] এই কম্পিউটারের কীচেইন লক বা উপলভ্য নয়
    [not-working] এই কম্পিউটারের কীচেইন কাজ করে না
   *[raw] { $technical-details }
}
# Stable app-owned configuration and keychain failures.
ai-config-enter-address = আগে ঠিকানা লিখুন
ai-config-invalid-address = এটি একটি ঠিকানা নয়
ai-config-invalid-endpoint = { $endpoint } একটি ঠিকানা নয়
ai-config-enter-model = ছবি দেখতে পারে এমন একটি মডেলের নাম লিখুন
ai-config-invalid-model = এটি একটি মডেলের নাম নয়
ai-config-enter-api-key = আগে আপনার API কী লিখুন
ai-config-insecure-api-key-address = ঠিকানা https:// দিয়ে শুরু হতে হবে, কারণ অন্যথায় অন্যরা API কী পড়তে পারে
ai-config-invalid-api-key-characters = API কী-তে অবৈধ অক্ষর আছে
ai-config-provider-not-set-up = প্রোভাইডার { $provider } সেট আপ করা নয়
ai-keychain-missing = API কী এই কম্পিউটারে নেই। সেটিংসে আবার লিখুন
ai-keychain-locked = এই কম্পিউটারের কীচেইন লক বা উপলভ্য নয়
ai-keychain-not-working = এই কম্পিউটারের কীচেইন কাজ করে না
ai-keychain-raw = { $technical-details }
ai-error-no-photo = কোনো ছবি নেই
# Complete hosted/Ollama operation errors. App-owned wrappers are selected by
# stable operation keys. Provider/reqwest payloads stay raw technical details;
# optional-detail punctuation and all other wording belong to this message.
ai-operation-error = { $kind ->
    [timeout] { $server } সময়মতো উত্তর দেয়নি
    [unreachable] { $server }-এ পৌঁছানো যাচ্ছে না। ঠিকানা এবং ইন্টারনেট সংযোগ পরীক্ষা করুন
    [too-much-data] { $server } অনেক ডেটা পাঠিয়েছে
    [no-usable-answer] { $provider } কোনো ব্যবহারযোগ্য উত্তর পাঠায়নি
    [declined] { $provider } এই ছবি প্রত্যাখ্যান করেছে
    [key-required] { $provider }-এর একটি API কী প্রয়োজন। সেটিংসে লিখুন
    [key-rejected] { $provider } API কী গ্রহণ করে না। সেটিংসে পরীক্ষা করুন
    [no-credit] { $provider }-এ আপনার অ্যাকাউন্টে ক্রেডিট নেই{ $detail-kind ->
        [none] { "" }
       *[present] { ": " }{ $technical-details }
    }
    [not-allowed] { $provider } আপনার API কী দিয়ে এটি অনুমতি দেয় না{ $detail-kind ->
        [none] { "" }
       *[present] { ": " }{ $technical-details }
    }
    [model-or-address-wrong] { $provider }-এর মডেল { $model } নেই, বা ঠিকানা ভুল{ $detail-kind ->
        [none] { "" }
       *[present] { ": " }{ $technical-details }
    }
    [too-many-requests] { $provider } অনেক অনুরোধ পেয়েছে, বা আপনার ক্রেডিট শেষ{ $detail-kind ->
        [none] { "" }
       *[present] { ": " }{ $technical-details }
    }
    [moved] { $provider } সরে গেছে। সেটিংসে এর নতুন ঠিকানা লিখুন
    [server-problem] { $provider }-এর এখন সমস্যা আছে ({ $status }){ $detail-kind ->
        [none] { "" }
       *[present] { ": " }{ $technical-details }
    }
    [rejected-photo] { $provider } ছবি প্রত্যাখ্যান করেছে ({ $status }){ $detail-kind ->
        [none] { "" }
       *[present] { ": " }{ $technical-details }
    }
    [ollama-health-unreachable] { $endpoint }-এ Ollama-তে পৌঁছানো যাচ্ছে না। ollama.com থেকে ইনস্টল করুন এবং শুরু করুন
    [ollama-health-invalid-response] Ollama থেকে অবৈধ উত্তর: { $technical-details }
    [ollama-generate-unreachable] { $endpoint }-এ Ollama-তে পৌঁছাতে ব্যর্থ: { $technical-details }। `ollama serve` চলছে?
    [ollama-model-missing] Ollama ত্রুটি { $status }: { $technical-details }
    [ollama-provider-status] Ollama ত্রুটি { $status }: { $technical-details }
    [ollama-invalid-json] Ollama থেকে অবৈধ JSON: { $technical-details }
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
ai-error-unsupported-capability = প্রোভাইডার '{ $provider }' ক্ষমতা সমর্থন করে না { $capability ->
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
ai-error-no-keywords = উত্তরে কোনো কীওয়ার্ড নেই
ai-error-cancelled = অপারেশন বাতিল
ai-error-no-provider = ক্ষমতা { $capability ->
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
}-এর জন্য কোনো প্রোভাইডার নির্ধারিত নেই

# AI auto-tagging. The summary is one complete message: Rust supplies stable
# presence keys and numeric operands, never translated fragments or punctuation.
ai-keyword-wait = অন্যান্য ছবির জন্য অপেক্ষা করুন, বা কীওয়ার্ড খোঁজা থামান
ai-keyword-start = { $provider } দিয়ে { $count ->
    [one] { $count }টি ছবি
   *[other] { $count }টি ছবি
}-এর জন্য কীওয়ার্ড খোঁজা হচ্ছে…
ai-tag-summary = { $tagged-kind ->
    [zero] কোনো কীওয়ার্ড যোগ করা হয়নি
   *[nonzero] { $tagged ->
        [one] { $tagged }টি ছবি
       *[other] { $tagged }টি ছবি
    }-এ কীওয়ার্ড যোগ করা হয়েছে
}{ $stopped-kind ->
    [stopped] , এবং সকল { $total } শেষ হওয়ার আগে থামানো হয়েছে
   *[running] { "" }
}{ $problem-kind ->
    [none] { "" }
   *[present] . { $failed ->
        [one] { $failed }টি ছবি
       *[other] { $failed }টি ছবি
    } ব্যর্থ: { $problem }
}
ai-keyword-progress-hint = { $provider } দিয়ে কীওয়ার্ড খোঁজা হচ্ছে
ai-keyword-progress-count = { $total }টির মধ্যে { $done }
ai-keyword-cloud-provider = ☁ { $provider }
ai-keyword-cloud-hint = ছবি { $server }-এ পাঠানো হয়

# The assistant audit-log window. Known tool and outcome keys are app-owned;
# unknown tool names and detail payloads stay raw MCP/audit contract data.
assistant-log-window-title = অ্যাসিস্ট্যান্টের পরিবর্তন
assistant-log-description = এই লাইব্রেরিতে অ্যাসিস্ট্যান্ট কী করেছে, সর্বশেষ আগে। Develop-এ একটি ছবির সম্পাদনা পূর্বাবস্থায় ফেরানো যায়।
assistant-log-read-error = পরিবর্তন পড়তে ব্যর্থ: { $technical-details }
assistant-log-empty = অ্যাসিস্ট্যান্ট এখনও কিছু পরিবর্তন করেনি
assistant-log-only-last = শুধু শেষ { $count }টি দেখানো হয়।
assistant-log-title = { $tool ->
    [rating] রেটিং
    [color-label] রঙের লেবেল
    [flag] ফ্ল্যাগ
    [keywords] কীওয়ার্ড
    [new-folder] নতুন ফোল্ডার
    [custom-fields] কাস্টম ফিল্ড
    [preset] প্রিসেট
    [new-layer] নতুন লেয়ার
    [layer] লেয়ার
    [import-started] ইম্পোর্ট শুরু
    [import-stopped] ইম্পোর্ট থামানো
    [import-ended] ইম্পোর্ট শেষ
    [asked-for-keywords] কীওয়ার্ড জিজ্ঞাসা
    [ai-keywords] AI কীওয়ার্ড
    [ai-denoise] AI নয়েজ রিমুভাল
    [server-settings] সার্ভারের সেটিংস
   *[other] { $tool }
}
assistant-log-title-value = { $tool ->
    [rating] রেটিং: { $value }
    [color-label] রঙের লেবেল: { $value }
    [flag] ফ্ল্যাগ: { $value }
    [keywords] কীওয়ার্ড: { $value }
    [new-folder] নতুন ফোল্ডার: { $value }
    [preset] প্রিসেট: { $value }
    [new-layer] নতুন লেয়ার: { $value }
    [layer] লেয়ার: { $value }
    [import-started] ইম্পোর্ট শুরু: { $value }
    [import-ended] ইম্পোর্ট শেষ: { $value }
    [asked-for-keywords] কীওয়ার্ড জিজ্ঞাসা: { $value }
    [ai-keywords] AI কীওয়ার্ড: { $value }
    [ai-denoise] AI নয়েজ রিমুভাল: { $value }
   *[other] { $tool }: { $value }
}
assistant-log-outcome = { $outcome ->
    [started] এখনও শেষ হয়নি
    [partial] শুধু একটি অংশ কাজ করেছে
    [error] ব্যর্থ
    [rejected] প্রত্যাখ্যান, কিছু পরিবর্তন হয়নি
    [unknown] বাধাগ্রস্ত, কিছু পরিবর্তন করে থাকতে পারে
   *[other] { $outcome }
}
assistant-log-photos-more = { $count ->
    [one] { $count }টি ছবি বা আরও
   *[other] { $count }টি ছবি বা আরও
}
assistant-log-show = দেখান
assistant-log-show-hint = লাইব্রেরিতে এই ছবি নির্বাচন করুন
assistant-log-disabled-import = আগে ইম্পোর্ট বা তুলনা শেষ করুন
assistant-log-disabled-missing = লাইব্রেরিতে এই ছবি আর নেই
assistant-log-no-photos = কোনো ছবি নেই
assistant-log-details = { $tool}{ "\\u000A" }{ $detail }

# Lumenark Hub settings, connection, setup, and recovery. Raw server addresses,
# versions, computer names, dates, codes, and unstructured diagnostics stay raw
# named values. Stable select keys are app-side values, never English text.
hub-settings-title = Lumenark Hub
hub-settings-description = একটি সার্ভার যা আপনি বা আপনার পরিচিত কেউ চালায়, গ্যালারি এবং শেয়ার করা প্রোজেক্টের জন্য। Lumenark এটি ছাড়া সম্পূর্ণ কাজ করে।
hub-settings-toggle = একটি Lumenark Hub ব্যবহার করুন
hub-status-waiting = Hub-এর জন্য অপেক্ষা করছে…
hub-field-server = সার্ভার
hub-field-port = পোর্ট
hub-address-https-hint = Lumenark HTTPS দিয়ে সংযোগ করে। আপনি না জানলে পোর্ট খালি রাখুন।
hub-button-connect = সংযোগ করুন
hub-setup-found = ✔ Hub { $version } পাওয়া গেছে। আপনি কীভাবে এই কম্পিউটার সংযোগ করতে চান?
hub-setup-kind-first = Hub নতুন
hub-setup-kind-add = আমার অন্য কম্পিউটার আছে
hub-setup-kind-join = আমি আমন্ত্রিত
hub-setup-kind-recover = আমি আমার কম্পিউটার হারিয়েছি
hub-setup-desc-first = এটি Hub-এর প্রথম কম্পিউটার হয়ে যায়। আপনি একটি রিকভারি কোড পান যা নিরাপদ জায়গায় রাখতে হবে।
hub-setup-desc-add = ইতিমধ্যে সংযুক্ত কম্পিউটারে এই পৃষ্ঠা খুলুন, “একটি কম্পিউটার যোগ করুন” বেছে নিন, এবং এখানে কোড লিখুন। এই কম্পিউটার তখন আপনার সকল অধিকার পায়।
hub-setup-desc-join = কেউ তাদের প্রোজেক্টের জন্য আপনাকে যে কোড দিয়েছে তা লিখুন। কোড একবার কাজ করে, এবং 15 মিনিটের জন্য।
hub-setup-desc-recover = আপনার রিকভারি কোড লিখুন। আপনার অন্যান্য সকল কম্পিউটার অ্যাক্সেস হারায়। কোড শুধু একবার কাজ করে, এবং আপনি একটি নতুন পান।
hub-field-recovery-code = রিকভারি কোড
hub-field-code = কোড
hub-field-computer-name = এই কম্পিউটারের নাম
hub-field-your-name = আপনার নাম
hub-field-your-name-hint = অন্যরা এটি দেখে
hub-button-set-up = Hub সেট আপ করুন
hub-button-connect-computer = এই কম্পিউটার সংযোগ করুন
hub-button-join-project = প্রোজেক্টে যোগ দিন
hub-button-recover = অ্যাক্সেস পুনরুদ্ধার করুন
hub-connected-server = সার্ভার: { $server }
hub-button-change-server = পরিবর্তন…
hub-status-connected = ✔ সংযুক্ত, সংস্করণ { $version }
hub-guest-description = এই Hub অন্য কারোর। আপনি তাদের প্রোজেক্টে অংশ নিতে পারেন, কিন্তু নিজের শেয়ার বা গ্যালারি প্রকাশ করতে পারবেন না।
hub-computers-guest = অ্যাক্সেস সহ আপনার কম্পিউটার:
hub-computers-owner = অ্যাক্সেস সহ কম্পিউটার:
hub-computer-since = { $date } থেকে
hub-computer-this = এই কম্পিউটার
hub-warning-lost-code = আপনার কাজ করে এমন কোনো রিকভারি কোড নেই, কারণ এর সাথে Hub-এর উত্তর হারিয়ে গেছে। একটি নতুন তৈরি করুন, যাতে আপনি অ্যাক্সেস না হারান।
hub-button-add-computer = একটি কম্পিউটার যোগ করুন
hub-button-add-computer-hint = অন্য ব্যক্তির জন্য, একটি প্রোজেক্ট শেয়ার করুন এবং সেখানে আমন্ত্রণ জানান
hub-button-new-recovery-code = নতুন রিকভারি কোড…
hub-button-new-recovery-code-hint = যদি আপনি আপনারটি না পান, বা অন্য কেউ এটি দেখে থাকে
hub-button-disconnect = এই কম্পিউটার বিচ্ছিন্ন করুন
hub-button-disconnect-local = Hub-কে না জানিয়ে বিচ্ছিন্ন করুন
hub-button-disconnect-local-hint = এই কম্পিউটার থেকে কী মুছে দেয়। আপনি অন্য একটিতে সরানোর পর্যন্ত Hub কম্পিউটারটি তালিকাভুক্ত রাখে
hub-pairing-code-label = অন্য কম্পিউটারে এই কোড লিখুন:
hub-pairing-code-expiry = এটি একবার কাজ করে, এবং আরও { $minutes } মিনিটের জন্য।
hub-pairing-code-warning = শুধু আপনার নিজস্ব কম্পিউটারের জন্য: এই কোড যে পায় সে আপনার সকল অধিকার পায়।
hub-question-remove-title = “{ $name }” সরাবেন?
hub-question-remove-text = এটি সাথে সাথে Hub-এ অ্যাক্সেস হারায়। এর ছবি এবং সম্পাদনা এতে থাকে।
hub-question-disconnect-title = এই কম্পিউটার বিচ্ছিন্ন করবেন?
# The only-kind select owns the conditional sentence and its leading space.
hub-question-disconnect-text = এই কম্পিউটার Hub-এ অ্যাক্সেস হারায়। আপনার ছবি এবং সম্পাদনা এখানেই থাকে।{ $only-kind ->
    [only] { " " }এটি অ্যাক্সেস সহ একমাত্র কম্পিউটার, তাই আপনি শুধু রিকভারি কোড দিয়ে ফিরে পেতে পারেন।
   *[other] { "" }
}
hub-question-change-server-title = সার্ভার পরিবর্তন করবেন?
hub-question-change-server-text = অন্য সার্ভারের নিজস্ব সেটআপ প্রয়োজন, এবং শেয়ার করা প্রোজেক্ট সিঙ্কিং থামে। এই কম্পিউটার বর্তমানটিতে অ্যাক্সেস রাখে। আপনি এটি না চাইলে, আগে বিচ্ছিন্ন করুন।
hub-question-new-recovery-code-title = একটি নতুন রিকভারি কোড তৈরি করবেন?
hub-question-new-recovery-code-text = এখন যেটি আছে তা সাথে সাথে কাজ করা বন্ধ করে। সকল কম্পিউটার অ্যাক্সেস রাখে।
hub-button-disconnect-confirm = বিচ্ছিন্ন করুন
hub-button-create-confirm = তৈরি করুন
hub-recovery-code-title = আপনার রিকভারি কোড সংরক্ষণ করুন
hub-recovery-code-description = যদি আপনি কখনও আপনার সকল কম্পিউটার হারান, এই কোডটি আপনার Hub-এ ফিরে যাওয়ার একমাত্র উপায়। আগেরগুলো আর কাজ করে না। এটি আবার দেখানো হয় না, এবং Lumenark এটি সংরক্ষণ করে না।
hub-recovery-code-saved-toggle = আমি কোডটি নিরাপদ জায়গায় সংরক্ষণ করেছি
hub-button-done = সম্পন্ন
hub-status-disconnected = এই কম্পিউটার Hub থেকে বিচ্ছিন্ন
hub-status-disconnected-removal = বিচ্ছিন্ন। অন্য একটিতেও তালিকা থেকে এই কম্পিউটার সরান
hub-status-connected-success = এই কম্পিউটার Hub-এ সংযুক্ত
# Problem wrappers. The inner problem is rendered fresh from its own stable
# source on every display, never cached as a prelocalized fragment.
hub-problem-uncertain-setup = { $problem }। এটি তবুও কাজ করে থাকতে পারে, তাই আবার চেষ্টা করুন
hub-problem-name-not-saved = Hub আপনার নাম পায়নি। আবার সংরক্ষণ করুন। { $problem }
hub-problem-key-refused-access-lost = Hub আর এই কম্পিউটারের কী গ্রহণ করে না। আবার সংযোগ করুন। আপনার ছবি এবং সম্পাদনা এখনও এখানেই

# Structured HubError variants mapped at the app boundary. String payloads are
# classified by their production origin, never by matching English display
# text. Raw payloads stay technical details.
# kind is a stable AddressProblem key; server and host are raw values.
hub-error-address = { $kind ->
    [empty] সার্ভারের ঠিকানা লিখুন
    [invalid] “{ $server }” একটি সার্ভারের ঠিকানা নয়
    [has-credentials] ঠিকানায় ব্যবহারকারীর নাম বা পাসওয়ার্ড থাকা উচিত নয়
    [has-extra] শুধু সার্ভার লিখুন, যেমন { $host }, এর পরের কিছু ছাড়া
    [needs-https] Lumenark শুধু HTTPS দিয়ে সংযোগ করে, কারণ অন্যথায় নেটওয়ার্কের অন্যরা কী পড়তে পারে। Hub-এর একটি সার্টিফিকেট প্রয়োজন
    [invalid-port] পোর্ট 1 থেকে 65535-এর মধ্যে হতে হবে
   *[other] { $kind }
}
# kind is a stable ConnectionProblem key; server is the raw origin.
hub-error-connection = { $kind ->
    [disconnected] { $server } সংযোগ শেষ করেছে
    [certificate] এই কম্পিউটার { $server }-এর সার্টিফিকেট বিশ্বাস করে না। অপারেটিং সিস্টেমে সার্টিফিকেট ইনস্টল করুন, বা ঠিকানা পরীক্ষা করুন
    [timeout] { $server } সময়মতো উত্তর দেয়নি
    [unreachable] { $server }-এ পৌঁছানো যাচ্ছে না। ঠিকানা এবং সংযোগ পরীক্ষা করুন
   *[raw] { $technical-details }
}
hub-error-not-a-hub = { $server }-এ কোনো Lumenark Hub নেই। ঠিকানা এবং পোর্ট পরীক্ষা করুন
hub-error-hub-is-newer = এই Hub Lumenark-এর এই সংস্করণের জন্য খুব নতুন। Lumenark আপডেট করুন (Hub { $version })
hub-error-hub-is-older = এই Hub Lumenark-এর এই সংস্করণের জন্য খুব পুরানো। Hub আপডেট করুন (Hub { $version })
hub-error-key-refused = Hub আর এই কম্পিউটারের কী গ্রহণ করে না। আবার সংযোগ করুন
hub-error-already-set-up = এই Hub ইতিমধ্যে সেট আপ করা। একটি সংযুক্তটি থেকে একটি কোড দিয়ে এই কম্পিউটার যোগ করুন
hub-error-invalid-code = কোডটি ভুল, ব্যবহৃত, বা মেয়াদোত্তীর্ণ। একটি নতুন চান
hub-error-not-allowed = আপনার এটি করার অনুমতি নেই। Hub-এর মালিকের কাছে চান
hub-error-needs-https = Hub HTTPS ছাড়া সংযোগ গ্রহণ করে না
hub-error-busy = Hub অনেক অনুরোধ পেয়েছে। { $seconds } সেকেন্ডে আবার চেষ্টা করুন
hub-error-not-found = Hub-এর এটি আর নেই
hub-error-access-ended = আপনার এই প্রোজেক্টে আর অ্যাক্সেস নেই
hub-error-not-ready = ফাইলটি এখনও Hub-এ নেই
hub-error-too-large = Hub এই আকারের ফাইল গ্রহণ করে না
hub-error-refused = Hub এটি করতে পারেনি: { $technical-details }
hub-error-hub = Hub-এ একটি সমস্যা আছে: { $technical-details }
hub-error-local = { $technical-details }

# App-owned Plugin window and effect chrome. Plugin manifest and parameter
# values are raw named arguments, never text for the catalog to translate.
plugin-settings-hint = প্লাগইন এফেক্ট যোগ করে, যা আপনি লেয়ার হিসেবে ব্যবহার করেন। তারা আপনার ফাইল পড়তে বা নেটওয়ার্ক ব্যবহার করতে পারে না।
plugin-install = ইনস্টল…
plugin-install-hint = একটি .wasm ফাইল বেছে নিন
plugin-none-installed = কোনো প্লাগইন ইনস্টল করা নেই।
# name is the raw file name; technical-details is the raw file diagnostic.
plugin-file-problem = { $name }: { $technical-details }
# name is the raw manifest name supplied by the plugin.
plugin-status-installed = প্লাগইন “{ $name }” ইনস্টল করা হয়েছে
plugin-status-updated = প্লাগইন “{ $name }” আপডেট করা হয়েছে
plugin-effect-menu = এফেক্ট
plugin-effect-menu-empty = এফেক্ট প্লাগইন থেকে আসে
# technical-details is the raw effect diagnostic, not a translated fragment.
plugin-effect-warning = এই এফেক্ট কাজ করে না: { $technical-details }। ছবি এটি ছাড়া দেখানো হয়। ছবি এক্সপোর্ট করতে, এই লেয়ার লুকান।
# name and id are the raw saved effect name and plugin ID.
plugin-effect-missing = { $name } ({ $id })
plugin-error-change-effect = এফেক্ট পরিবর্তন করতে ব্যর্থ: { $technical-details }
plugin-enabled-hint = প্লাগইন ব্যবহার করা যাবে কিনা
plugin-remove-confirmation = এই এফেক্ট সহ ছবি তখন এটি ছাড়া দেখানো হয়। লেয়ার লুকানো থাকলেই শুধু সেগুলো এক্সপোর্ট করা যায়।
plugin-remove-confirm = প্লাগইন সরান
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
plugin-file-filter = প্লাগইন
# The raw parameter name passes through unchanged; the slider owns the hint.
plugin-parameter-name = { $name }
# Unstructured app, OS, and task diagnostics remain verbatim technical details.
plugin-error-raw = { $technical-details }
# Structured PluginError kinds. The English text includes the legacy
# ServiceError::Plugin wrapper; payloads remain raw technical details.
plugin-error-not-a-plugin = প্লাগইন ব্যবহার করা যাচ্ছে না: এটি Lumenark-এর জন্য একটি প্লাগইন নয়
plugin-error-manifest = প্লাগইন ব্যবহার করা যাচ্ছে না: প্লাগইনের বিবরণ ভুল: { $technical-details }
plugin-error-too-new = প্লাগইন ব্যবহার করা যাচ্ছে না: প্লাগইনের Lumenark-এর নতুন সংস্করণ প্রয়োজন
plugin-error-access = প্লাগইন ব্যবহার করা যাচ্ছে না: প্লাগইন এমন কিছুতে অ্যাক্সেস চায় যা Lumenark অনুমতি দেয় না: { $technical-details }
plugin-error-incomplete = প্লাগইন ব্যবহার করা যাচ্ছে না: প্লাগইন অসম্পূর্ণ: { $technical-details }
plugin-error-damaged = প্লাগইন ব্যবহার করা যাচ্ছে না: প্লাগইন ক্ষতিগ্রস্ত: { $technical-details }
plugin-error-too-slow = প্লাগইন ব্যবহার করা যাচ্ছে না: প্লাগইন অনেক সময় নিয়েছে
plugin-error-stopped = প্লাগইন ব্যবহার করা যাচ্ছে না: প্লাগইন একটি ত্রুটি দিয়ে থেমেছে: { $technical-details }
