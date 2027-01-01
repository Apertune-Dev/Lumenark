# lumenark: tag = th
# lumenark: autonym = ไทย
# lumenark: script = Thai
# lumenark: direction = ltr
# lumenark: origin = ai-assisted
# lumenark: review = unreviewed
# lumenark: technical = validated

# The main window title. The product name is not translated.
main-window-title = Lumenark

# The main window title of a development build, which uses its own catalog and
# settings. The suffix tells development builds apart.
main-window-title-development = Lumenark (รุ่นพัฒนา)

# The title of the app-owned startup error dialog. Native buttons and window
# chrome follow the operating system, not this catalog.
startup-error-title = Lumenark

# The message wrapper of the app-owned startup error dialog.
# { $technical-details } is the raw, untranslated diagnostic of the operating
# system or a library. It is identified as technical details and is never
# claimed as translated.
startup-error-description = Lumenark จำเป็นต้องปิด: { $technical-details }

# Application shell and status foundation. Product names, credit names,
# license identifiers, URLs, paths, and raw diagnostics are not translated.
status-ready = พร้อม
# { $technical-details } is why the graphics card cannot be used.
status-uses-cpu = กำลังใช้ตัวเรนเดอร์ CPU ที่ช้ากว่า ({ $technical-details })
status-without-effect = ไม่สามารถใช้เอฟเฟกต์ "{ $name }" ได้: { $technical-details }
error-folder-open = เปิดโฟลเดอร์ไม่สำเร็จ: { $technical-details }
status-with-technical-details = { $status } — { $technical-details }
app-version = เวอร์ชัน { $version }
settings-label = ตั้งค่า
shortcut-hint = { $action } ({ $shortcut })
menu-settings = ตั้งค่า…
menu-plugins = ปลั๊กอิน…
menu-galleries = แกลเลอรี…
menu-shared-projects = โปรเจกต์ที่แชร์…
menu-import-history = ประวัตินำเข้า…
menu-assistant-changes = การเปลี่ยนแปลงโดยผู้ช่วย…
menu-catalog-backup = สำรองแคตตาล็อก…
menu-about = เกี่ยวกับ…
menu-exit = ออก
menu-tooltip = เมนู
module-library = คลังภาพ
module-develop = ปรับแต่ง
module-export = ส่งออก
module-print = พิมพ์
module-export-hint-library = เลือกภาพที่จะส่งออกก่อน
module-export-hint-photo = เปิดภาพก่อน
about-title = เกี่ยวกับ Lumenark
about-credits = เครดิต
about-license = สิทธิ์การใช้งาน:
about-home-page = หน้าแรก
device-lost-saved = การ์ดจอหยุดตอบสนอง และ Lumenark ต้องปิด การแก้ไขของคุณถูกบันทึกแล้ว โปรดเริ่ม Lumenark ใหม่
device-lost-unsaved = การ์ดจอหยุดตอบสนอง และ Lumenark ต้องปิด การแก้ไขล่าสุดของคุณไม่สามารถบันทึกได้ โปรดเริ่ม Lumenark ใหม่
exit-save-error = ไม่สามารถบันทึกการแก้ไขล่าสุดของคุณได้: { $technical-details }
status-photo-count = { $count } ภาพ
status-video-opened = วิดีโอเปิดในเครื่องเล่นเริ่มต้นแล้ว
error-video-play = เล่นวิดีโอไม่สำเร็จ: { $technical-details }
error-thumbnail-create = สร้างภาพย่อไม่สำเร็จ: { $technical-details }
error-catalog-read = อ่านแคตตาล็อกไม่สำเร็จ: { $technical-details }
status-other-edits = { $author } แก้ไขภาพนี้ด้วย การแก้ไขเหล่านั้นอยู่ในประวัติ
status-other-edits-assistant = ผู้ช่วยแก้ไขภาพนี้ด้วย การแก้ไขเหล่านั้นอยู่ในประวัติ
status-edits-saved-again = บันทึกการแก้ไขอีกครั้งแล้ว
error-edits-save-retry = บันทึกการแก้ไขไม่สำเร็จ กำลังลองใหม่: { $technical-details }
status-shared-photo-read-only = คุณไม่สามารถแก้ไขภาพนี้ในโปรเจกต์ที่แชร์ได้ สร้างสำเนาเสมือนเพื่อแก้ไข
error-edits-read = อ่านการแก้ไขไม่สำเร็จ: { $technical-details }
error-soft-proof = Soft proof ปิดอยู่: { $technical-details }

# A damaged library. Paths and raw diagnostics are values.
recovery-checking = กำลังตรวจสอบคลังภาพ…
recovery-repairing = กำลังซ่อมแซมคลังภาพ อาจใช้เวลาสักครู่…
recovery-replacing = กำลังเปิดคลังภาพ…
# { $kind } is a stable structured-kind key from BackupErrorInfo. The raw
# branch is an unstructured diagnostic and remains verbatim technical details.
# Every branch keeps the legacy "Details: " wrapper byte-identical.
recovery-reason = { $kind ->
    [restore-from-itself] รายละเอียด: ไฟล์นี้คือแคตตาล็อกเอง เลือกข้อมูลสำรอง
    [backup-missing] รายละเอียด: ข้อมูลสำรองหายไป: { $path }
    [damaged-copy] รายละเอียด: สำเนาแตกต่างจากไฟล์ต้นฉบับ
    [catalog-unsupported-version] รายละเอียด: เวอร์ชันสคีมาแคตตาล็อก { $found } ใหม่กว่าเวอร์ชันที่รองรับ { $supported }
    [catalog-not-found] รายละเอียด: ไม่พบแคตตาล็อกที่เส้นทาง: { $path }
    [catalog-in-use] รายละเอียด: แคตตาล็อกกำลังถูกใช้งาน
    [catalog-damaged] รายละเอียด: แคตตาล็อกเสียหาย: { $technical-details }
   *[raw] รายละเอียด: { $technical-details }
}
recovery-damaged-title = คลังภาพของคุณเสียหาย
recovery-damaged-text = ส่วนหนึ่งของไฟล์ที่เก็บคลังภาพและการแก้ไขของคุณไม่สามารถอ่านได้ ภาพของคุณไม่ได้รับผลกระทบ Lumenark สามารถลองซ่อมแซมได้ และจะเก็บไฟล์ที่เสียหายไว้
recovery-damaged-open = คุณสามารถทำต่อโดยไม่ซ่อมแซมได้ แต่ภาพอาจหาย ความเสียหายอาจแย่ลง และสิ่งที่คุณเปลี่ยนตอนนี้อาจสูญหาย
recovery-wait = หากต้องการซ่อมแซม โปรดรอจนกว่าการนำเข้า การส่งออก และงานอื่นๆ จะเสร็จสิ้น
recovery-repair = ลองซ่อมแซม
recovery-show-backups = แสดงข้อมูลสำรอง…
recovery-not-now = ยังไม่ใช่ตอนนี้
recovery-close = ปิด Lumenark
recovery-try-again = ลองใหม่
recovery-incomplete-title = คลังภาพซ่อมแซมได้บางส่วนเท่านั้น
recovery-saved-photos = { $count } ภาพสามารถกู้คืนได้
recovery-lost-photos = อย่างน้อย { $count } ภาพสูญหายจากคลังภาพ ไฟล์ของภาพเหล่านั้นไม่ได้รับผลกระทบ และคุณสามารถนำเข้าอีกครั้งได้
recovery-lost-edits = { $count } ภาพกลับไปเป็นการแก้ไขก่อนหน้า หรือไม่มีการแก้ไข
recovery-lost-others = อย่างน้อย { $count } รายการอื่นสูญหาย เช่น ขั้นตอนในประวัติ โฟลเดอร์ หรือคำสำคัญ
recovery-left-projects = โปรเจกต์ที่แชร์ถูกตัดการเชื่อมต่อ เพื่อไม่ให้มีอะไรถูกลบสำหรับผู้อื่น คุณสามารถเข้าร่วมอีกครั้งได้
recovery-lost-files = ไฟล์ของภาพที่สูญหาย
recovery-copy-files = คัดลอกรายการ
recovery-backup = ข้อมูลสำรองที่ดีล่าสุดมาจาก { $time } มี { $count } ภาพ
recovery-no-backup = ไม่มีข้อมูลสำรองที่ดีในโฟลเดอร์สำรอง
recovery-kept = ไฟล์ที่เสียหายจะถูกเก็บไว้ ไม่ว่าคุณจะเลือกอะไร
recovery-use-repaired = ใช้คลังภาพที่ซ่อมแซมแล้ว
recovery-restore = กู้คืนข้อมูลสำรองนี้
recovery-failed-title = ไม่สามารถซ่อมแซมคลังภาพได้
recovery-empty = เริ่มด้วยคลังภาพว่าง…
recovery-empty-title = เริ่มด้วยคลังภาพว่าง?
recovery-empty-text = ภาพจะอยู่ที่เดิม และคุณสามารถนำเข้าอีกครั้งได้ คลังภาพใหม่จะไม่มีการแก้ไข การให้คะแนน โฟลเดอร์ และคำสำคัญของคุณ ไฟล์ที่เสียหายจะถูกเก็บไว้
recovery-empty-accept = เริ่มแบบว่าง
recovery-status-repaired = ซ่อมแซมคลังภาพแล้ว ไม่พบการสูญหาย มี { $count } ภาพ ไฟล์ที่เสียหายถูกเก็บไว้เป็น { $path }
recovery-status-replaced = คลังภาพพร้อมแล้ว ไฟล์ที่เสียหายถูกเก็บไว้เป็น { $path }

# Settings window, language selector, and literals owned by settings/window.rs.
# Text inside child settings pages is migrated with those pages.
settings-window-title = ตั้งค่า
settings-page-general = ทั่วไป
settings-page-appearance = ลักษณะที่ปรากฏ
settings-page-import = นำเข้า
settings-page-metadata = เมทาดาทา
settings-page-collaboration = การทำงานร่วมกัน
settings-page-color = หน้าจอและการพิมพ์
settings-page-pen = ปากกาและแท็บเล็ต
settings-page-export = ส่งออก
settings-page-codecs = ตัวแปลงสัญญาณ

# Codec settings. Provider/library names and versions stay raw at call sites.
# Availability and operation use stable domain keys.
codec-availability = { $status ->
    [built-in] ในตัว
    [installed] ติดตั้งแล้ว
    [fallback] ตัวสำรองเพื่อความเข้ากันได้
    [not-offered] ไม่รองรับ
   *[missing] ขาดหาย
}
codec-operation = { $operation ->
    [opening] กำลังเปิด
   *[exporting] กำลังส่งออก
}
codec-provider-built-in = ในตัว
codec-provider-original-file-copy = สำเนาไฟล์ต้นฉบับ
# { $provider } is a raw technical library name, never translated.
codec-provider-bundled = รวมมาให้ { $provider }
# This registry hint was historically the same bytes on every OS. Do not
# substitute the Library's intentionally OS-specific HEIC guidance.
codec-missing-heic-registry = ภาพ HEIC ต้องใช้ libheif พร้อมตัวถอดรหัส HEVC บน Fedora ติดตั้ง libheif-freeworld จาก RPM Fusion บน Ubuntu และ Debian ติดตั้ง libheif1 และ libheif-plugin-libde265 จากนั้นรีสตาร์ทแอป
# Known non-missing capability details. Missing guidance reuses the shared
# LibraryMissingCodec messages and their stable MissingCodecKind mapping.
codec-detail = { $detail ->
    [always-available] พร้อมใช้งานเสมอ
    [installed] ติดตั้งแล้ว
    [jxl-installed] ติดตั้งแล้ว ไม่รองรับภาพเคลื่อนไหว CMYK และสีสปอต
    [avif-installed] ติดตั้งแล้ว การส่งออก HDR 10-bit ใช้ตัวเข้ารหัสที่รวมมาให้
    [avif-fallback] ตัวสำรองเพื่อความเข้ากันได้: ไม่พบตัวเข้ารหัส AV1 ของระบบ การส่งออก HDR 10-bit ใช้ตัวเข้ารหัสที่รวมมาให้เสมอ
    [dng-copy] การส่งออก DNG คัดลอกไฟล์ต้นฉบับ
    [not-offered] ไม่รองรับดำเนินการนี้
    [jxl-export-not-offered] ไม่รองรับการส่งออก JPEG XL
    [heic-export-not-offered] ไม่รองรับการส่งออก HEIC
    [raw-export-not-offered] ไม่รองรับการส่งออก RAW ส่งออกเป็น JPEG, PNG, TIFF, WebP หรือ AVIF
    [video-opening-not-offered] วิดีโอจะถูกเก็บไว้ข้างภาพ โปรแกรมอื่นเล่นวิดีโอ
   *[video-export-not-offered] ไม่รองรับการส่งออกวิดีโอ
}
codec-format-video = วิดีโอ
# The legacy English description contains literal backslash-n sequences, not
# newline characters. The Fluent string literals preserve those exact bytes.
codec-settings-description = ภาพ JPEG, PNG, TIFF และ RAW มีในตัว HEIC, AVIF, WebP และ JPEG XL ใช้ไลบรารีตัวแปลงสัญญาณที่ติดตั้งบนคอมพิวเตอร์นี้ ดังนั้นสิ่งที่เปิดได้ขึ้นอยู่กับสิ่งที่ติดตั้งไว้ Apple ProRAW มีตัวถอดรหัส JPEG XL ของตัวเองภายใน Lumenark และไม่ต้องใช้ libjxl หลังจากติดตั้งตัวแปลงสัญญาณ ให้กดสแกนใหม่
codec-settings-rescan = สแกนใหม่
codec-settings-rescan-hint = โหลดไลบรารีตัวแปลงสัญญาณอีกครั้ง เช่น หลังจากติดตั้งตัวใหม่
codec-settings-rescan-status = สแกนไลบรารีตัวแปลงสัญญาณอีกครั้งแล้ว
codec-settings-format-header = รูปแบบ
codec-settings-operation-header = การดำเนินการ
codec-settings-status-header = สถานะ
codec-settings-provider-header = ผู้ให้บริการและคำแนะนำ
settings-page-backup = สำรองข้อมูล
settings-page-ai = AI
settings-page-plugins = ปลั๊กอิน
settings-page-shortcuts = ทางลัด
settings-metadata-creator = ผู้สร้างและลิขสิทธิ์
settings-metadata-custom-fields = ฟิลด์กำหนดเอง
settings-metadata-custom-templates = เทมเพลตสำหรับฟิลด์กำหนดเอง
settings-metadata-sidecars = ไฟล์ข้างเคียง XMP
settings-color-screen = สีของหน้าจอ
settings-color-hdr = ช่วงไดนามิกสูง
settings-color-soft-proof = Soft proof
settings-export-defaults-hint = ตัวเลือกเหล่านี้เหมือนกับในส่งออก ใช้สำหรับทุกภาพที่ส่งออกโดยไม่มีพรีเซ็ต
language-title = ภาษา
language-system-default = ค่าเริ่มต้นของระบบ
catalog-label-source = { $autonym } · ต้นฉบับ
catalog-label-ai-draft = { $autonym } · ฉบับร่าง AI
catalog-label-ai-assisted-reviewed = { $autonym } · ช่วยโดย AI · ตรวจสอบแล้ว
catalog-label-unreviewed = { $autonym } · ยังไม่ได้ตรวจสอบ
catalog-label-reviewed = { $autonym } · ตรวจสอบแล้ว
language-catalog-not-loaded = ไม่สามารถโหลดแคตตาล็อก "{ $requested }" ได้
language-explicit-fallback = "{ $requested }" ไม่มีให้ใช้งาน กำลังใช้ { $active-name } ({ $active-tag })
language-explicit-matched = "{ $requested }" ตรงกับ { $active-name } ({ $active-tag })
language-system-fallback = ไม่มีภาษาระบบที่ตรงกับแคตตาล็อกที่ติดตั้ง กำลังใช้ { $active-name } ({ $active-tag })
# The button opens the folder where users put language files.
language-open-folder = เปิดโฟลเดอร์ภาษา
language-open-folder-hint = วางไฟล์ภาษา (.ftl) ลงในโฟลเดอร์นี้เพื่อเพิ่มหรือแก้ไขภาษา จากนั้นเลือกภาษาอีกครั้ง
language-progress = แปลแล้ว { $translated } จาก { $total } ข้อความ ใช้ภาษาอังกฤษสำหรับข้อความที่เหลือ
# { $file } is the name of a language file, and { $technical-details } the untranslated reason.
language-file-broken = ไม่สามารถใช้ "{ $file }" ได้: { $technical-details }
language-file-says-english = "{ $file }" ยังระบุว่าเป็นภาษาอังกฤษ เปลี่ยนบรรทัดที่ขึ้นต้นด้วย "# lumenark:" ที่ด้านบน
language-file-right-to-left = ไม่สามารถใช้ "{ $file }" ได้: Lumenark ยังไม่สามารถแสดงข้อความจากขวาไปซ้ายได้
language-file-outdated = "{ $file }" มี { $count } ข้อความที่ไม่เข้ากับเวอร์ชันนี้ของ Lumenark ใช้ภาษาอังกฤษสำหรับข้อความเหล่านั้น
language-system-effective = ภาษาที่ใช้งาน: { $active-name } ({ $active-tag })
settings-profiles-title = โปรไฟล์การตั้งค่า
settings-profiles-description = ชุดการตั้งค่าต่างๆ เช่น สำหรับที่บ้านและสำหรับสตูดิโอ
settings-start-with = เริ่มต้นด้วย
settings-show-filmstrip = แสดงฟิล์มสตริปด้านล่างภาพ
settings-read-ahead = อ่านภาพถัดไปและก่อนหน้าล่วงหน้า
settings-read-ahead-hint = เปิดเร็วขึ้น แต่ใช้หน่วยความจำสูงสุด 1 GB
settings-histogram = ฮิสโตแกรม
histogram-brightness = ความสว่าง
settings-show-photo-map = แสดงแผนที่สำหรับภาพที่มีตำแหน่ง
settings-map-privacy = แผนที่มาจาก OpenStreetMap ซึ่งสามารถเห็นพื้นที่ที่คุณดู โดยไม่มีแผนที่ Lumenark จะไม่ติดต่อและยังคงแสดงพิกัดและสถานที่
settings-restore-panel-layout = คืนค่าเค้าโครงแผง
settings-restore-panel-layout-hint = นำแผงข้างภาพกลับไปยังตำแหน่งเริ่มต้น
status-panels-restored = แผงกลับมาที่ตำแหน่งเริ่มต้นแล้ว
settings-interface-title = ส่วนติดต่อ
settings-reset-interface = รีเซ็ตส่วนติดต่อ…
settings-reset-interface-hint = กลับไปเป็นแบบที่ Lumenark ดูเมื่อคุณเริ่มใช้ครั้งแรก
settings-reset-confirmation = การดำเนินการนี้จะรีเซ็ตธีม ขนาดข้อความ แผงและขนาด ฟิล์มสตริป ฮิสโตแกรม ขนาดภาพย่อ สิ่งที่ Lumenark เริ่มต้นด้วย และภาษาเป็นค่าเริ่มต้นของระบบ การเปลี่ยนแปลงธีมที่คุณไม่ได้บันทึกจะสูญหาย
settings-reset-preserved = ภาพ การแก้ไข ธีมที่บันทึก โปรไฟล์การตั้งค่า ทางลัด และการตั้งค่าอื่นๆ ทั้งหมดจะคงอยู่
settings-reset-confirm = รีเซ็ต
dialog-cancel = ยกเลิก
status-interface-reset = ส่วนติดต่อกลับมาเหมือนเดิมแล้ว
settings-import-description = สิ่งที่แนะนำเมื่อคุณนำเข้าภาพ คุณสามารถเปลี่ยนได้ทุกครั้ง
settings-import-photos = นำเข้าภาพ
settings-new-raw = ภาพ RAW ใหม่
settings-sharpen-new-raw = เริ่มด้วยการเพิ่มความคมและลดสัญญาณรบกวน
settings-sharpen-new-raw-hint = กล้องทำแบบเดียวกันกับภาพ JPEG การลดสัญญาณรบกวนขึ้นอยู่กับค่า ISO ภาพที่อยู่ในคลังแล้วจะไม่เปลี่ยนแปลง
settings-correct-lens-new-raw = เริ่มด้วยเลนส์ที่แก้ไขแล้ว
settings-correct-lens-new-raw-hint = ใช้ฐานข้อมูลเลนส์ หรือสิ่งที่กล้องบันทึกไว้ในภาพ ภาพที่อยู่ในคลังแล้วจะไม่เปลี่ยนแปลง
settings-watched-folder = โฟลเดอร์ที่เฝ้าดู
settings-files = ไฟล์
settings-tethered-sessions = เซสชันเชื่อมต่อกล้อง

# Settings profiles. Profile names, setting names, paths, and missing-item
# diagnostics are values, not translated fragments.
profile-save-as-menu = บันทึกเป็นโปรไฟล์…
profile-none = ไม่มี
profile-selected-changed = { $name } (เปลี่ยนแปลง)
profile-no-profiles = ยังไม่มีโปรไฟล์
profile-save-as = บันทึกเป็น…
profile-save-as-hint = บันทึกการตั้งค่าทั้งหมดและเค้าโครงแผงภายใต้ชื่อ
profile-import = นำเข้า…
profile-import-hint = เพิ่มโปรไฟล์จากไฟล์ และใช้งาน
profile-undo-switch = เลิกทำการสลับ
profile-undo-switch-hint = นำการตั้งค่าที่คุณมีก่อนหน้ากลับมา
profile-always-start = เริ่มต้นด้วยโปรไฟล์นี้เสมอ
profile-always-start-hint = การเปลี่ยนแปลงการตั้งค่าจะถูกเก็บไว้ก็ต่อเมื่อคุณอัปเดตโปรไฟล์
profile-name-hint = ชื่อ
profile-rename = เปลี่ยนชื่อ
profile-rename-menu = เปลี่ยนชื่อ…
profile-replace = แทนที่
profile-save = บันทึก
status-profile-previous-restored = การตั้งค่าก่อนหน้ากลับมาแล้ว
status-profile-renamed = เปลี่ยนชื่อโปรไฟล์เป็น "{ $name }" แล้ว
status-profile-deleted = ลบโปรไฟล์ "{ $name }" แล้ว
status-profile-start-with = Lumenark เริ่มต้นด้วยโปรไฟล์ "{ $name }"
status-profile-start-last = Lumenark เริ่มต้นด้วยการตั้งค่าล่าสุด
error-profile-use = ใช้โปรไฟล์ไม่สำเร็จ: { $technical-details }
profile-rejected-settings = เวอร์ชันนี้ของ Lumenark ไม่สามารถใช้: { $names }
error-profile-save = บันทึกโปรไฟล์ไม่สำเร็จ: { $technical-details }
status-profile-applied = กำลังใช้การตั้งค่าของ "{ $name }"
status-profile-saved = บันทึกโปรไฟล์ "{ $name }" แล้ว
error-profiles-save = บันทึกโปรไฟล์ไม่สำเร็จ: { $technical-details }
status-profile-exported = ส่งออกไปยัง { $path } แล้ว
error-profile-export = ส่งออกโปรไฟล์ไม่สำเร็จ: { $technical-details }
error-profile-import = นำเข้าโปรไฟล์ไม่สำเร็จ: { $technical-details }
status-profile-imported = นำเข้าโปรไฟล์ "{ $name }" แล้ว
profile-import-missing-header = ไม่มีบนคอมพิวเตอร์นี้ ดังนั้นการตั้งค่าของคุณยังคงอยู่:
# Settings-profile import missing-path problems. { $kind } is the stable
# MissingPathKind key selecting the branch; { $path } is the raw user path,
# never translated. Each branch renders "{label}: { $path }" byte-identical
# to the previous services Display format.
profile-import-missing-path = { $kind ->
    [screen-profile] โปรไฟล์สีของหน้าจอ: { $path }
    [soft-proof-profile] โปรไฟล์สำหรับ soft proofing: { $path }
    [export-color-profile] โปรไฟล์สีสำหรับการส่งออก: { $path }
    [export-folder] โฟลเดอร์สำหรับการส่งออก: { $path }
    [import-folder] โฟลเดอร์สำหรับการนำเข้า: { $path }
    [watched-folder] โฟลเดอร์ที่เฝ้าดู: { $path }
    [watched-destination] โฟลเดอร์สำหรับภาพของโฟลเดอร์ที่เฝ้าดู: { $path }
    [tether-folder] โฟลเดอร์สำหรับการเชื่อมต่อกล้อง: { $path }
   *[profile-import-missing-path-raw] { $path }
}
profile-update = อัปเดต
profile-update-hint = บันทึกการตั้งค่าปัจจุบันใน "{ $name }"
profile-update-disabled-hint = การตั้งค่าเหมือนกับในโปรไฟล์
profile-more = เพิ่มเติม
profile-export-menu = ส่งออก…
profile-export-hint = บันทึกเป็นไฟล์สำหรับคอมพิวเตอร์เครื่องอื่น มีข้อความผู้สร้างและลิขสิทธิ์ของคุณ และชื่อโฟลเดอร์ แต่ไม่มีการตั้งค่าสำหรับการสำรองข้อมูล
profile-delete = ลบ
profile-delete-hint = การตั้งค่าปัจจุบันยังคงอยู่
profile-file-filter = โปรไฟล์การตั้งค่า

# Common black-point, soft-proof, and watermark controls. ICC/RGB/CMYK and
# "version 4" are technical tokens. Enum keys are stable app-side values.
settings-black-point-compensation = ชดเชยจุดดำ
settings-black-point-compensation-hint = ทำเงาให้สว่างขึ้นเล็กน้อย เพราะไม่มีงานพิมพ์ใดมืดเท่าหน้าจอ หากไม่มีรายละเอียดในเงาที่มืดมากจะสูญหาย ตาราง Perceptual ของโปรไฟล์ใหม่กว่า (เวอร์ชัน 4) ทำสิ่งนี้เสมอ
settings-soft-proof-enabled = แสดงภาพเหมือนเมื่อพิมพ์ออกมา
settings-soft-proof-no-profile = โปรไฟล์: ไม่มีโปรไฟล์
settings-soft-proof-profile = โปรไฟล์: { $file-name }
settings-soft-proof-profile-hint = โปรไฟล์ ICC ของเครื่องพิมพ์และกระดาษ สำหรับ RGB หรือ CMYK
file-filter-color-profiles = โปรไฟล์สี
settings-soft-proof-intent = เจตนา
rendering-intent = { $intent ->
   *[perceptual] Perceptual
    [relative-colorimetric] Relative colorimetric
}
settings-gamut-warning = คำเตือน Gamut
settings-gamut-warning-hint = เน้นสีที่เครื่องพิมพ์ไม่สามารถทำซ้ำได้
settings-watermark-enabled = ลายน้ำเมื่อส่งออก
settings-watermark-enabled-hint = ใช้กับทุกการส่งออก ลายน้ำของโปรเจกต์จะแทนที่ค่านี้
settings-watermark-text = ข้อความ
settings-watermark-position = ตำแหน่ง
settings-watermark-size = ขนาด
settings-watermark-size-value = { $scale } ของความกว้าง
settings-watermark-opacity = ความทึบแสง
settings-watermark-color = สี
watermark-position = { $position ->
   *[top-center] บนกลาง
    [top-left] บนซ้าย
    [top-right] บนขวา
    [center-left] กลางซ้าย
    [center] กลาง
    [center-right] กลางขวา
    [bottom-left] ล่างซ้าย
    [bottom-center] ล่างกลาง
    [bottom-right] ล่างขวา
}
watermark-color = { $color ->
   *[white] ขาว
    [black] ดำ
}

# Assistant and before/after compare feedback. Zero uses a separate complete
# message because English plural rules have no numeric zero category.
status-assistant-changed-library = ผู้ช่วยเปลี่ยนแปลงคลังภาพ
status-assistant-changed = ผู้ช่วยเปลี่ยนแปลง { $count } ภาพ
status-assistant-edited-photo = { $author } แก้ไขภาพนี้ คุณสามารถเลิกทำได้
status-assistant-edited-photo-default = ผู้ช่วยแก้ไขภาพนี้ คุณสามารถเลิกทำได้
error-assistant-read-edits = อ่านการแก้ไขที่ทำจากที่อื่นไม่สำเร็จ: { $technical-details }
error-edited-elsewhere = ภาพถูกแก้ไขจากที่อื่นในเวลาเดียวกัน
settings-assistants-title = ผู้ช่วย
settings-assistants-description = ผู้ช่วยที่มี MCP เช่น Claude สามารถนำเข้าภาพ ค้นหาคลังภาพ และให้คะแนนและแก้ไขภาพได้ สิ่งนี้ทำงานได้แม้ขณะ Lumenark เปิดอยู่
settings-assistants-allow-changes = อนุญาตการเปลี่ยนแปลง
settings-assistants-allow-changes-hint = ผู้ช่วยไม่สามารถลบภาพหรือเปลี่ยนไฟล์ต้นฉบับได้เลย
settings-assistants-install-instructions = เพิ่มสิ่งนี้ในการตั้งค่า MCP ของผู้ช่วยของคุณ และเริ่มใหม่:
action-copy = คัดลอก
status-assistant-settings-copied = คัดลอกการตั้งค่าสำหรับผู้ช่วยของคุณแล้ว
settings-assistants-privacy = ผู้ช่วยสามารถส่งสิ่งที่เห็นไปยังผู้ให้บริการ รวมถึงภาพตัวอย่างของภาพ
settings-assistants-show-changes-hint = สิ่งที่ผู้ช่วยทำในคลังภาพนี้
settings-assistants-show-changes = แสดงการเปลี่ยนแปลง…
status-compare-on = เปิดการเปรียบเทียบก่อน/หลัง — ลากตัวแบ่ง
status-compare-off = ปิดการเปรียบเทียบก่อน/หลัง

# Opening photos and reports. Paths, filenames, preset names, author/field
# names, and raw diagnostics are values. Report keys are stable app values.
file-filter-photos = ภาพ
error-open-photo = เปิดภาพไม่สำเร็จ: { $technical-details }
status-opening-photo = กำลังเปิด { $path }…
status-needs-original = สิ่งนี้ต้องใช้ต้นฉบับ ซึ่งอยู่บนคอมพิวเตอร์เครื่องอื่นและยังไม่มาที่นี่
error-open-image = เปิดภาพไม่สำเร็จ: { $technical-details }
status-photo-loaded = โหลดแล้ว: { $filename } ({ $width }x{ $height })
status-photo-loaded-foreign-edits = โหลดแล้ว: { $filename } ({ $width }x{ $height }) พบการแก้ไขจากภายนอก: { $fields } ฟิลด์ส่วนกลางที่รองรับจะถูกนำเข้าเมื่อเข้ากันได้
opening-report-title = { $report-kind ->
   *[develop] ความเข้ากันได้ในการปรับแต่งสำหรับ { $filename }
    [combined] รายงานการนำเข้าสำหรับ { $filename }
    [comments] ปัญหาการนำเข้าคอมเมนต์สำหรับ { $filename }
}
status-project-preset-applied = ใช้พรีเซ็ตโปรเจกต์ "{ $preset-name }" แล้ว
error-open-compare-photo = เปิดภาพเปรียบเทียบไม่สำเร็จ: { $technical-details }
dialog-edits-save-confirm = ไม่สามารถบันทึกการแก้ไขล่าสุดของคุณได้: { $technical-details }{ "\u000A\u000A" }ทำต่อและสูญเสียการแก้ไขหรือไม่?
error-file-missing = ไฟล์หายไป หรือไดรฟ์ไม่ได้เชื่อมต่อ: { $path }
error-photo-missing = ภาพหายไป หรือไดรฟ์ไม่ได้เชื่อมต่อ
error-file-changed = ไฟล์ถูกเปลี่ยนโดยโปรแกรมอื่นหลังจากนำเข้า: { $path }
error-project-folder-not-found = ไม่พบโฟลเดอร์บนดิสก์ของโปรเจกต์ "{ $project }": { $path } เชื่อมต่อไดรฟ์ หรือเลือกโฟลเดอร์อื่นในการตั้งค่าโปรเจกต์
error-image-not-in-catalog = ภาพไม่มีในแคตตาล็อก: { $image }

# Structured service errors: file operations, backup, destination, camera, and
# import/job state. Paths, camera names, and version numbers are values.
error-backup-missing = ข้อมูลสำรองหายไป: { $path }
error-restore-from-itself = ไฟล์นี้คือแคตตาล็อกเอง เลือกข้อมูลสำรอง
error-damaged-copy = สำเนาแตกต่างจากไฟล์ต้นฉบับ
error-would-overwrite-original = ปฏิเสธที่จะเขียนทับภาพต้นฉบับ: { $path }
error-destination-exists = มีไฟล์ปลายทางอยู่แล้ว: { $path }
error-destination-required = ภาพบนกล้องหรือการ์ดหน่วยความจำต้องถูกคัดลอกไปยังโฟลเดอร์
error-folder-missing = ไม่มีโฟลเดอร์นี้: { $path }
error-source-missing = โฟลเดอร์ต้นทางหายไป หรือไดรฟ์ไม่ได้เชื่อมต่อ: { $path }
error-destination-missing = โฟลเดอร์ปลายทางหายไป หรือไดรฟ์ไม่ได้เชื่อมต่อ: { $path }
error-copy-changed = คลังภาพมีภาพนี้ แต่ไฟล์หายไปหรือถูกเปลี่ยน: { $path }
error-camera-locked = กล้องไม่แสดงภาพ ปลดล็อก และอนุญาตการเข้าถึงไฟล์หากถาม
error-camera-in-use = โปรแกรมอื่นกำลังใช้กล้อง ปิดโปรแกรมที่แสดงภาพ แล้วเชื่อมต่อใหม่
error-camera-not-allowed = ระบบไม่อนุญาตการเข้าถึงกล้อง
error-camera-disconnected = การเชื่อมต่อกับกล้องขาดหาย
error-camera-missing = ไม่ได้เชื่อมต่อกล้องนี้: { $camera } เชื่อมต่อและเปิดเครื่อง แล้วทำต่อ
error-photo-not-on-camera = ภาพไม่มีบนกล้องอีกต่อไป
error-job-missing = การนำเข้านี้ไม่มีอยู่อีกต่อไป
error-job-running = การนำเข้านี้กำลังทำงานอยู่แล้ว
error-job-not-startable = การนำเข้านี้เสร็จสมบูรณ์แล้ว
error-job-version = การนำเข้านี้ถูกจัดเก็บโดยเวอร์ชันอื่นของแอป (รูปแบบ { $version })

# Remaining structured service errors. Paths, preset/camera names, and
# pre-formatted numbers are values. { $technical-details } is the raw,
# untranslated diagnostic payload of a mixed variant; it is identified as
# technical details and is never claimed as translated.
error-still-shared = โปรเจกต์ยังคงถูกแชร์อยู่
error-no-camera-jpeg = ภาพนี้ไม่มี JPEG ของกล้อง
error-destination-on-camera = โฟลเดอร์ปลายทางอยู่บนกล้องหรือการ์ดหน่วยความจำ
error-camera-not-watchable = เฝ้าดูได้เฉพาะโฟลเดอร์ ไม่ใช่กล้อง
error-relative-destination = โฟลเดอร์ปลายทางต้องมีเส้นทางแบบเต็ม
error-nested-rule = โฟลเดอร์อัจฉริยะไม่สามารถอิงตามโฟลเดอร์อัจฉริยะอื่นได้
error-no-repair-source = ไม่มีส่วนอื่นของภาพที่ใหญ่พอ ใช้ขนาดที่เล็กลง
error-repair-not-found = การซ่อมแซมไม่มีอยู่อีกต่อไป
error-unknown-denoise-network = สัญญาณรบกวนของภาพนี้ถูกลบด้วยเวอร์ชันที่ใหม่กว่าของแอป
error-cancelled = ยกเลิกแล้ว
error-no-subject = ไม่มีวัตถุโดดเด่นที่นั่น วาดกรอบให้ใกล้ขึ้น หรือใช้แปรง
error-no-people = ไม่พบสิ่งนี้ในภาพ ผู้คนต้องมีขนาดใหญ่พอและมองเห็นได้
error-no-faces = ไม่พบใบหน้าในภาพ ใบหน้าต้องมีขนาดใหญ่พอและมองเห็นได้
error-no-sky = ไม่พบท้องฟ้าในภาพนี้ ใช้แปรงหรือเกรเดียนต์แทน
error-lens-profile-library-full = คลังโปรไฟล์เลนส์ถึงขีดจำกัดไฟล์หรือขนาดที่ถอดรหัสแล้ว
error-no-lines = มีเส้นที่ชัดเจนไม่เพียงพอ วาดเส้นตามกำแพงหรือขอบ
error-nothing-to-group = ไม่มีเลเยอร์ให้จัดกลุ่ม
error-reimport-changed = sidecar หรือสถานะแคตตาล็อกเปลี่ยนหลังจากดูตัวอย่างการนำเข้าซ้ำ: { $path } ดูตัวอย่างอีกครั้ง
error-file-of-other-photo = ไฟล์นี้เป็นของภาพอื่นในคลังภาพ: { $path }
error-different-file = นี่ไม่ใช่ภาพเดียวกัน เพราะเนื้อหาแตกต่างกัน: { $path }
error-different-kind = ไฟล์ RAW และรูปแบบอื่นไม่สามารถแทนที่กันได้: { $path }
error-preset-missing = พรีเซ็ตการปรับแต่ง "{ $preset }" ไม่มีอยู่อีกต่อไป
error-camera-ambiguous = มีกล้องหลายตัวรุ่นนี้เชื่อมต่ออยู่: { $camera } เชื่อมต่อเฉพาะตัวที่ถูกต้อง
error-not-a-brush = ส่วนประกอบมาสก์ { $index } ไม่ใช่แปรง
error-mask-index-out-of-bounds = ดัชนีส่วนประกอบมาสก์ { $index } เกินขอบเขต
error-layer-not-found = ไม่พบเลเยอร์: { $layer }
error-not-a-group = เลเยอร์ { $layer } ไม่ใช่กลุ่ม
error-merged-not-added = บันทึกภาพที่รวมแล้ว แต่ไม่สามารถเพิ่มลงในคลังภาพได้: { $technical-details } ({ $path })
error-camera-reported = กล้องรายงานข้อผิดพลาด: { $technical-details }
error-job-store = ไม่สามารถจัดเก็บความคืบหน้าของการนำเข้าได้: { $technical-details }
error-job-damaged = ไฟล์ของการนำเข้านีเสียหาย: { $technical-details }
error-network = เครือข่าย AI ล้มเหลว: { $technical-details }

# Layer-template file problems. problem-kind selects the branch; problem-index,
# problem-name-debug (Rust {:?} format), problem-version, problem-expected,
# mask-kind, mask-width, and mask-height are raw payloads; technical-details is
# the raw wrapped diagnostic.
error-template-file = ใช้ไฟล์เทมเพลตไม่ได้: { $problem-kind ->
    [no-templates-to-export] ไม่มีเทมเพลตให้ส่งออก
    [export-serialization] { $technical-details }
    [import-json-parse] { $technical-details }
    [import-deserialization] { $technical-details }
    [not-json-object] ไฟล์ไม่ใช่ JSON object
    [no-valid-format] ไฟล์ไม่มีรูปแบบที่ถูกต้อง
    [wrong-file-kind] เป็นไฟล์ประเภทอื่น
    [no-valid-version] ไฟล์ไม่มีเวอร์ชันที่ถูกต้อง
    [unsupported-version] เวอร์ชันไฟล์เทมเพลตเลเยอร์ { $problem-version } ไม่รองรับ คาดหวัง { $problem-expected }
    [no-template-array] ไฟล์ไม่มีอาร์เรย์เทมเพลต
    [no-templates] ไฟล์ไม่มีเทมเพลต
    [template-not-object] เทมเพลต { $problem-index } ไม่ใช่ JSON object
    [template-unknown-fields] เทมเพลต { $problem-index } มีฟิลด์ที่ไม่รู้จักหรือขาดหาย
    [name-empty-or-whitespace] เทมเพลต { $problem-index } { $problem-name-debug }: ชื่อว่างเปล่าหรือมีช่องว่างรอบๆ
    [source-size-invalid] เทมเพลต { $problem-index } { $problem-name-debug }: ขนาดต้นทางต้องเป็นจำนวนจำกัดและเป็นบวก
    [mask-image] เทมเพลต { $problem-index } { $problem-name-debug }: { $mask-kind ->
        [no-image] มาสก์วัตถุ ไม่มีภาพ
        [not-an-object] ภาพมาสก์วัตถุ ไม่ใช่ object
        [no-valid-width] มาสก์วัตถุ ไม่มีความกว้างที่ถูกต้อง
        [no-valid-height] มาสก์วัตถุ ไม่มีความสูงที่ถูกต้อง
        [invalid-dimensions] มิติของมาสก์วัตถุ ไม่ถูกต้อง { $mask-width }×{ $mask-height }
        [no-valid-runs] มาสก์วัตถุ ไม่มีรันที่ถูกต้อง
        [incomplete-run] มาสก์วัตถุ มีรันที่ไม่สมบูรณ์
        [invalid-value] มาสก์วัตถุ มีค่าที่ไม่ถูกต้อง
        [invalid-run-length] มาสก์วัตถุ มีความยาวรันที่ไม่ถูกต้อง
        [too-large] มาสก์วัตถุ ใหญ่เกินไป
        [runs-dont-match-dimensions] รันของมาสก์วัตถุ ไม่ตรงกับมิติ
        [expanded-masks-too-large] มาสก์ที่ขยายแล้วใหญ่เกินไป
        [expanded-masks-exceed-limit] มาสก์วัตถุ ที่ขยายแล้วเกิน 64 MiB
       *[mask-image-raw] { $technical-details }
    }
    [edit-graph-parse] เทมเพลต { $problem-index } { $problem-name-debug }: { $technical-details }
    [settings-outside-layers] เทมเพลต { $problem-index } { $problem-name-debug }: กราฟการแก้ไขมีการตั้งค่าภายนอกสแตกเลเยอร์
    [no-layers] เทมเพลต { $problem-index } { $problem-name-debug }: เทมเพลตไม่มีเลเยอร์
    [layer-count-mismatch] เทมเพลต { $problem-index } { $problem-name-debug }: จำนวนเลเยอร์ไม่ตรงกับกราฟการแก้ไข
    [edit-graph-validation] เทมเพลต { $problem-index } { $problem-name-debug }: { $technical-details }
   *[template-file-raw] { $technical-details }
}
error-look-file = ไม่สามารถใช้ "{ $name }" ได้: { $technical-details }
error-lens-profile-file = ไม่สามารถใช้ "{ $name }" เป็นโปรไฟล์เลนส์ได้: { $technical-details }
error-invalid-parameter = พารามิเตอร์ไม่ถูกต้อง: { $technical-details }

# UI-displayed ImageError variants.
error-image-decode = ถอดรหัสภาพที่ { $path } ไม่สำเร็จ: { $technical-details }
error-image-heif = เปิด { $path } ไม่สำเร็จ: { $technical-details }
error-image-codec = { $operation } { $format } ที่ { $path } ไม่สำเร็จ: { $technical-details }
error-image-unsupported-format = รูปแบบภาพที่ไม่รองรับ: { $format }
error-image-lens-correction = การแก้ไขเลนส์อยู่นอกช่วงตัวเลขที่รองรับ
error-image-io = ข้อผิดพลาด IO: { $technical-details }
error-image-invalid-dimensions = มิติภาพไม่ถูกต้อง: { $width }x{ $height }
error-image-raw = อ่านไฟล์ RAW { $path } ไม่สำเร็จ: { $technical-details }

# UI-displayed MergeError variants.
error-merge-count = เลือกจาก 2 ถึง { $count } ภาพ
error-merge-not-raw = รวมได้เฉพาะภาพ RAW { $name } ไม่ใช่
error-merge-other-camera = { $name } มาจากกล้องอื่น
error-merge-other-size = { $name } มีขนาดอื่น
error-merge-unknown-exposure = { $name } ไม่ระบุวิธีการเปิดรับแสง
error-merge-other-scene = { $name } แสดงสิ่งอื่นนอกเหนือจากภาพอื่นๆ
error-merge-same-exposure = ภาพมีการเปิดรับแสงเท่ากัน
error-merge-other-focal-length = { $name } ถ่ายด้วยความยาวโฟกัสอื่น
error-merge-no-overlap = { $name } ซ้อนทับกับภาพอื่นไม่เพียงพอ
error-merge-moved = ภาพเข้ากันไม่ได้ กล้องอาจเคลื่อนที่ไปยังตำแหน่งอื่นระหว่างถ่าย
error-merge-write = ไม่สามารถบันทึกภาพที่รวมแล้วได้: { $technical-details }

# UI-displayed CatalogError variants.
error-catalog-database = ข้อผิดพลาดฐานข้อมูล: { $technical-details }
error-catalog-not-found = ไม่พบแคตตาล็อกที่เส้นทาง: { $path }
error-catalog-unsupported-version = เวอร์ชันสคีมาแคตตาล็อก { $found } ใหม่กว่าเวอร์ชันที่รองรับ { $supported }
error-catalog-name-exists = ชื่อ { $name } ถูกใช้ที่นี่แล้ว
error-catalog-entry-not-found = ไม่พบโฟลเดอร์หรือคำสำคัญในแคตตาล็อก
error-catalog-inside-itself = ไม่มีอะไรย้ายเข้าไปในตัวเองได้
error-catalog-smart-folder = โฟลเดอร์อัจฉริยะมีภาพที่ตรงกับกฎเท่านั้น ไม่มีอย่างอื่น
error-catalog-project-nesting = โปรเจกต์ต้องอยู่ที่ระดับบนสุด ย้ายเข้าไปในโฟลเดอร์ไม่ได้
error-catalog-rule = อ่านหรือเขียนกฎของโฟลเดอร์อัจฉริยะไม่ได้: { $technical-details }
error-catalog-invalid-keyword = คำสำคัญต้องมีชื่อที่ไม่มี /
error-catalog-damaged = แคตตาล็อกเสียหาย: { $technical-details }
error-catalog-invalid-comment = คอมเมนต์ไม่ถูกต้อง: { $technical-details }
error-catalog-edits-serialization = อ่านหรือเขียนการแก้ไขไม่ได้: ข้อผิดพลาดการจัดลำดับ: { $technical-details }
error-catalog-edits-unsupported-edit-version = อ่านหรือเขียนการแก้ไขไม่ได้: การแก้ไขใช้รูปแบบเวอร์ชัน { $found } แต่แอปนี้รองรับถึง { $supported }
error-catalog-edits-unsupported-capture-time-version = อ่านหรือเขียนการแก้ไขไม่ได้: รายละเอียดเวลาถ่ายใช้เวอร์ชัน { $found } แต่แอปนี้รองรับ { $supported }
error-catalog-edits-invalid-capture-time-details = อ่านหรือเขียนการแก้ไขไม่ได้: รายละเอียดเวลาถ่ายไม่ถูกต้อง: { $technical-details }

# UI-displayed CoreError variants arriving through ServiceError::Template(CoreError).
error-template-serialization = ใช้เทมเพลตไม่ได้: ข้อผิดพลาดการจัดลำดับ: { $technical-details }
error-template-unsupported-edit-version = ใช้เทมเพลตไม่ได้: การแก้ไขใช้รูปแบบเวอร์ชัน { $found } แต่แอปนี้รองรับถึง { $supported }

# UI-displayed PeopleError variants.
error-people-model = ค้นหาภาพไม่สำเร็จ: { $technical-details }

# Enlargement and progress of prints. "Print" is the module that puts photos on
# pages, for a printer or a PDF file. Paths and printer names are values.
print-enlarge = ขยายด้วย AI
print-enlarge-hint = ภาพที่มีพิกเซลน้อยกว่างานพิมพ์จะได้รายละเอียดใหม่จากเครือข่ายบนคอมพิวเตอร์นี้ สูงสุดสี่เท่าของความกว้าง ใช้เวลาไม่กี่วินาทีต่อภาพเมื่อมีการ์ดจอ และหลายนาทีเมื่อไม่มี ภาพตัวอย่างไม่แสดงผลนี้
print-enlarge-count = ขยาย { $count } ภาพ
print-enlarge-none = ทุกภาพมีพิกเซลเพียงพอสำหรับงานพิมพ์นี้
print-progress-photo = ภาพ { $current } จาก { $total }
print-progress-photo-part = ภาพ { $current } จาก { $total }, { $percent }%
print-progress-pages = กำลังเตรียมหน้า
print-cancel = ยกเลิก
print-cancel-hint = หยุดโดยไม่พิมพ์หรือเขียนไฟล์
# A button in the status bar. It stops preparing the current print.
print-stop = หยุดพิมพ์
print-stopping = กำลังหยุด…
status-print-saved = บันทึกไปยัง { $path } แล้ว
status-print-sent = ส่งไปยัง { $printer } แล้ว
status-print-stopped = หยุดพิมพ์แล้ว
error-print = พิมพ์ไม่สำเร็จ: { $technical-details }
error-printer-list = แสดงรายการเครื่องพิมพ์ไม่สำเร็จ: { $technical-details }
# The question when the app is closed while a print is prepared.
closing-print-title = ยังมีงานพิมพ์ที่กำลังเตรียมอยู่
closing-print-waiting = Lumenark จะปิดหลังจากงานพิมพ์
closing-print-hint = หากคุณหยุดตอนนี้ จะไม่มีอะไรถูกพิมพ์หรือบันทึก

# Backup, restore, add-on reports, and Backup-owned closing dialogs.
backup-window-title = ข้อมูลสำรองแคตตาล็อก
backup-content = ข้อมูลสำรองมีคลังภาพของคุณ การแก้ไขทั้งหมด พรีเซ็ต และการตั้งค่า รวมถึงลุคที่นำเข้า โปรไฟล์กล้องและเลนส์ ปลั๊กอิน และโปรไฟล์สีที่คุณเลือก แต่ไม่มีภาพเอง
backup-file-filter-catalogs = แคตตาล็อก
# { $interval } is a stable BackupInterval key.
backup-interval-name = { $interval ->
    [always] ทุกครั้ง
    [daily] วันละครั้ง
    [weekly] สัปดาห์ละครั้ง
   *[never] ไม่เลย
}
backup-interval-hint = เฉพาะเมื่อมีการเปลี่ยนแปลงตั้งแต่การสำรองครั้งล่าสุด
# { $kind } is a stable BackupKind key.
backup-kind-name = { $kind ->
    [on-exit] เมื่อปิด
    [manual] ด้วยตนเอง
    [before-restore] ก่อนกู้คืน
   *[before-update] ก่อนอัปเดต
}
# { $kind } is a stable AddOnKind key.
backup-add-on-kind-name = { $kind ->
    [look] ลุค
    [camera-profile] โปรไฟล์กล้อง
   *[plugin] ปลั๊กอิน
}
# { $size } is the raw numeric readout, formatted before localization.
backup-size-kilobytes = { $size } KB
backup-size-megabytes = { $size } MB
backup-ask-when-closing = ถามเมื่อปิด
backup-ask-me = ถามฉัน
backup-and-keep = และเก็บไว้
backup-keep-hint = ข้อมูลเก่าจะถูกลบ ยกเว้นที่คุณสร้างที่นี่
backup-folder-button = โฟลเดอร์…
backup-folder-hint = เลือกบนไดรฟ์อื่น เผื่อไดรฟ์นี้เสีย
backup-default-folder = ค่าเริ่มต้น
backup-back-up-now = สำรองตอนนี้
backup-no-backups = ไม่มีข้อมูลสำรองในโฟลเดอร์นี้
backup-restore-button = กู้คืน…
backup-restore-from-file = กู้คืนจากไฟล์…
backup-restore-from-file-hint = เช่น หลังจากย้ายไปคอมพิวเตอร์เครื่องอื่น
backup-restore-page-button = กู้คืนข้อมูลสำรอง…
backup-progress = กำลังสำรองแคตตาล็อก…
backup-restoring-progress = กำลังกู้คืนแคตตาล็อก…
backup-update-progress = กำลังสำรองคลังภาพก่อนอัปเดต…
backup-status-backed-up = สำรองไปยัง { $path } แล้ว
backup-status-updated = อัปเดตคลังภาพสำหรับเวอร์ชันนี้แล้ว ข้อมูลสำรองอยู่ที่ { $path }
backup-close-hub-recovery = บันทึกรหัสกู้คืนของ Hub ก่อนปิด Lumenark
backup-catalog-restore-hint = กู้คืนข้อมูลสำรองเพื่อทำต่อ แคตตาล็อกที่เสียหายจะถูกเก็บไว้
# Error messages use stable structured-kind keys.
backup-error-update = { $kind ->
    [restore-from-itself] ไฟล์นี้คือแคตตาล็อกเอง เลือกข้อมูลสำรอง
    [backup-missing] ข้อมูลสำรองหายไป: { $path }
    [damaged-copy] สำเนาแตกต่างจากไฟล์ต้นฉบับ
    [catalog-unsupported-version] เวอร์ชันสคีมาแคตตาล็อก { $found } ใหม่กว่าเวอร์ชันที่รองรับ { $supported }
    [catalog-not-found] ไม่พบแคตตาล็อกที่เส้นทาง: { $path }
    [catalog-in-use] แคตตาล็อกกำลังถูกใช้งาน
    [catalog-damaged] แคตตาล็อกเสียหาย: { $technical-details }
   *[raw] { $technical-details }
}
backup-error-closing = { $kind ->
    [restore-from-itself] ไฟล์นี้คือแคตตาล็อกเอง เลือกข้อมูลสำรอง
    [backup-missing] ข้อมูลสำรองหายไป: { $path }
    [damaged-copy] สำเนาแตกต่างจากไฟล์ต้นฉบับ
    [catalog-unsupported-version] เวอร์ชันสคีมาแคตตาล็อก { $found } ใหม่กว่าเวอร์ชันที่รองรับ { $supported }
    [catalog-not-found] ไม่พบแคตตาล็อกที่เส้นทาง: { $path }
    [catalog-in-use] แคตตาล็อกกำลังถูกใช้งาน
    [catalog-damaged] แคตตาล็อกเสียหาย: { $technical-details }
   *[raw] { $technical-details }
}
backup-error-create = { $kind ->
    [restore-from-itself] สำรองแคตตาล็อกไม่สำเร็จ: ไฟล์นี้คือแคตตาล็อกเอง เลือกข้อมูลสำรอง
    [backup-missing] สำรองแคตตาล็อกไม่สำเร็จ: ข้อมูลสำรองหายไป: { $path }
    [damaged-copy] สำรองแคตตาล็อกไม่สำเร็จ: สำเนาแตกต่างจากไฟล์ต้นฉบับ
    [catalog-unsupported-version] สำรองแคตตาล็อกไม่สำเร็จ: เวอร์ชันสคีมาแคตตาล็อก { $found } ใหม่กว่าเวอร์ชันที่รองรับ { $supported }
    [catalog-not-found] สำรองแคตตาล็อกไม่สำเร็จ: ไม่พบแคตตาล็อกที่เส้นทาง: { $path }
    [catalog-in-use] สำรองแคตตาล็อกไม่สำเร็จ: แคตตาล็อกกำลังถูกใช้งาน
    [catalog-damaged] สำรองแคตตาล็อกไม่สำเร็จ: แคตตาล็อกเสียหาย: { $technical-details }
   *[raw] สำรองแคตตาล็อกไม่สำเร็จ: { $technical-details }
}
backup-error-list = { $kind ->
    [restore-from-itself] อ่านโฟลเดอร์สำรองไม่สำเร็จ: ไฟล์นี้คือแคตตาล็อกเอง เลือกข้อมูลสำรอง
    [backup-missing] อ่านโฟลเดอร์สำรองไม่สำเร็จ: ข้อมูลสำรองหายไป: { $path }
    [damaged-copy] อ่านโฟลเดอร์สำรองไม่สำเร็จ: สำเนาแตกต่างจากไฟล์ต้นฉบับ
    [catalog-unsupported-version] อ่านโฟลเดอร์สำรองไม่สำเร็จ: เวอร์ชันสคีมาแคตตาล็อก { $found } ใหม่กว่าเวอร์ชันที่รองรับ { $supported }
    [catalog-not-found] อ่านโฟลเดอร์สำรองไม่สำเร็จ: ไม่พบแคตตาล็อกที่เส้นทาง: { $path }
    [catalog-in-use] อ่านโฟลเดอร์สำรองไม่สำเร็จ: แคตตาล็อกกำลังถูกใช้งาน
    [catalog-damaged] อ่านโฟลเดอร์สำรองไม่สำเร็จ: แคตตาล็อกเสียหาย: { $technical-details }
   *[raw] อ่านโฟลเดอร์สำรองไม่สำเร็จ: { $technical-details }
}
backup-error-restore = { $kind ->
    [restore-from-itself] ไม่ได้กู้คืนแคตตาล็อก: ไฟล์นี้คือแคตตาล็อกเอง เลือกข้อมูลสำรอง
    [backup-missing] ไม่ได้กู้คืนแคตตาล็อก: ข้อมูลสำรองหายไป: { $path }
    [damaged-copy] ไม่ได้กู้คืนแคตตาล็อก: สำเนาแตกต่างจากไฟล์ต้นฉบับ
    [catalog-unsupported-version] ไม่ได้กู้คืนแคตตาล็อก: เวอร์ชันสคีมาแคตตาล็อก { $found } ใหม่กว่าเวอร์ชันที่รองรับ { $supported }
    [catalog-not-found] ไม่ได้กู้คืนแคตตาล็อก: ไม่พบแคตตาล็อกที่เส้นทาง: { $path }
    [catalog-in-use] ไม่ได้กู้คืนแคตตาล็อก: แคตตาล็อกกำลังถูกใช้งาน
    [catalog-damaged] ไม่ได้กู้คืนแคตตาล็อก: แคตตาล็อกเสียหาย: { $technical-details }
   *[raw] ไม่ได้กู้คืนแคตตาล็อก: { $technical-details }
}
backup-catalog-open-status = { $kind ->
    [restore-from-itself] แคตตาล็อกใช้งานไม่ได้ การแก้ไขจะไม่ถูกบันทึก: ไฟล์นี้คือแคตตาล็อกเอง เลือกข้อมูลสำรอง
    [backup-missing] แคตตาล็อกใช้งานไม่ได้ การแก้ไขจะไม่ถูกบันทึก: ข้อมูลสำรองหายไป: { $path }
    [damaged-copy] แคตตาล็อกใช้งานไม่ได้ การแก้ไขจะไม่ถูกบันทึก: สำเนาแตกต่างจากไฟล์ต้นฉบับ
    [catalog-unsupported-version] แคตตาล็อกใช้งานไม่ได้ การแก้ไขจะไม่ถูกบันทึก: เวอร์ชันสคีมาแคตตาล็อก { $found } ใหม่กว่าเวอร์ชันที่รองรับ { $supported }
    [catalog-not-found] แคตตาล็อกใช้งานไม่ได้ การแก้ไขจะไม่ถูกบันทึก: ไม่พบแคตตาล็อกที่เส้นทาง: { $path }
    [catalog-in-use] แคตตาล็อกใช้งานไม่ได้ การแก้ไขจะไม่ถูกบันทึก: แคตตาล็อกกำลังถูกใช้งาน
    [catalog-damaged] แคตตาล็อกใช้งานไม่ได้ การแก้ไขจะไม่ถูกบันทึก: แคตตาล็อกเสียหาย: { $technical-details }
   *[raw] แคตตาล็อกใช้งานไม่ได้ การแก้ไขจะไม่ถูกบันทึก: { $technical-details }
}
backup-catalog-open-problem = { $kind ->
    [restore-from-itself] เปิดแคตตาล็อกไม่ได้: ไฟล์นี้คือแคตตาล็อกเอง เลือกข้อมูลสำรอง
    [backup-missing] เปิดแคตตาล็อกไม่ได้: ข้อมูลสำรองหายไป: { $path }
    [damaged-copy] เปิดแคตตาล็อกไม่ได้: สำเนาแตกต่างจากไฟล์ต้นฉบับ
    [catalog-unsupported-version] เปิดแคตตาล็อกไม่ได้: เวอร์ชันสคีมาแคตตาล็อก { $found } ใหม่กว่าเวอร์ชันที่รองรับ { $supported }
    [catalog-not-found] เปิดแคตตาล็อกไม่ได้: ไม่พบแคตตาล็อกที่เส้นทาง: { $path }
    [catalog-in-use] เปิดแคตตาล็อกไม่ได้: แคตตาล็อกกำลังถูกใช้งาน
    [catalog-damaged] เปิดแคตตาล็อกไม่ได้: แคตตาล็อกเสียหาย: { $technical-details }
   *[raw] เปิดแคตตาล็อกไม่ได้: { $technical-details }
}
closing-backup-question = สำรองแคตตาล็อกก่อนปิด?
closing-backup-accept = สำรองและปิด
closing-backup-without = ปิดโดยไม่สำรอง
closing-backup-failed-title = ไม่ได้สำรองแคตตาล็อก
closing-backup-close-anyway = ปิดอยู่ดี
closing-export-title = ยังมีภาพที่กำลังส่งออกอยู่
closing-export-waiting-current = Lumenark จะปิดหลังจากภาพปัจจุบัน
closing-export-waiting = Lumenark จะปิดหลังจากการส่งออก
closing-export-hint = หากคุณหยุดตอนนี้ คุณสามารถทำต่อกับส่วนที่เหลือในครั้งถัดไป
closing-work-finish = ทำเสร็จแล้วปิด
closing-work-stop = หยุดและปิด
closing-work-cancel-hint = อย่าปิด
updating-failed-title = ไม่ได้สำรองคลังภาพ
updating-warning = เวอร์ชันนี้ของ Lumenark ต้องอัปเดตคลังภาพของคุณ เวอร์ชันเก่าจะเปิดไม่ได้อีกต่อไป และหากไม่มีข้อมูลสำรองคุณจะย้อนกลับไม่ได้
updating-continue = อัปเดตโดยไม่สำรอง
updating-close = ปิด Lumenark
# { $name } is a raw chosen filename; { $time } is a raw formatted timestamp.
backup-restore-file-question = กู้คืน { $name }?
backup-restore-list-question = กู้คืนข้อมูลสำรองจาก { $time }?
backup-restore-question-text = คลังภาพและการแก้ไขทั้งหมดจะกลับไปเป็นแบบนั้น การเปลี่ยนแปลงตั้งแต่นั้นจะสูญหาย เว้นแต่คุณกู้คืนข้อมูลสำรองที่สร้างตอนนี้ ไฟล์ภาพไม่เปลี่ยนแปลง ประวัตินำเข้าจะถูกล้าง รวมถึงการนำเข้าที่ยังไม่เสร็จ
backup-restore-accept = กู้คืน
backup-restore-with-settings = กู้คืนการตั้งค่าและพรีเซ็ตด้วย
backup-restore-with-settings-hint = เพิ่มโปรไฟล์สี (ICC) ที่ขาดหายด้วย การตั้งค่าของข้อมูลสำรองยังคงอยู่
backup-restore-missing-add-ons = ลุค โปรไฟล์กล้อง และปลั๊กอินที่ขาดหายจะถูกเพิ่มเสมอ
# One complete message owns all restore-report punctuation and word order.
backup-restore-summary = กู้คืนแคตตาล็อกแล้ว มี { $count } ภาพ{ $damaged-kind ->
    [zero] { "" }
   *[nonzero] เก็บตัวที่เสียหายไว้เป็น { $damaged }
}{ $settings-kind ->
    [missing] ข้อมูลสำรองไม่มีการตั้งค่าและพรีเซ็ต
   *[other] { "" }
}{ $problem-kind ->
    [none] { "" }
   *[present] { $problem }
}{ $added-kind ->
    [zero] { "" }
   *[nonzero] เพิ่ม { $added } ลุค โปรไฟล์ หรือปลั๊กอิน
}
backup-settings-restore-failed = ไม่ได้กู้คืนการตั้งค่าและพรีเซ็ต: { $technical-details }
backup-add-ons-title = ภาพบางภาพอาจดูแตกต่าง
backup-add-ons-missing-label = ภาพใช้สิ่งเหล่านี้ แต่ไม่มีบนคอมพิวเตอร์นี้:
backup-add-ons-missing-help = นำเข้าลุคและโปรไฟล์กล้องภายใต้ "ลุค" ในการปรับแต่ง และติดตั้งปลั๊กอินในการตั้งค่า ภาพยังคงการแก้ไขและจะดูเหมือนเดิมหลังจากนั้น
backup-add-ons-failed-label = สิ่งเหล่านี้เสียหายในข้อมูลสำรอง หรือบันทึกไม่ได้:
backup-add-ons-other-versions-label = ปลั๊กอินเหล่านี้ติดตั้งในเวอร์ชันอื่น ซึ่งถูกเก็บไว้:
backup-add-on-failure-look-list = รายการลุค
backup-add-on-failure-plugin-disabled-list = รายการปลั๊กอินที่ปิดอยู่
# Raw names and freshly rendered stable failure descriptions use these complete
# list messages.
backup-add-on-list-one = { $name }
backup-add-on-list-two = { $first }, { $second }
backup-add-on-list-many = { $first }, { $rest }

# Shared with the parent Import session; integration keeps one copy of each.
technical-details = รายละเอียดทางเทคนิค: { $technical-details }

# One foreign develop field issue.
develop-field-issue = { $property }: { $kind ->
    [invalid-value] ค่าที่ไม่ถูกต้อง
    [out-of-range] อยู่นอกช่วงที่รองรับ
    [duplicate-property] คุณสมบัติซ้ำ
    [unsupported-process-version] เวอร์ชันกระบวนการที่ไม่รองรับ
    [missing-process-version] ขาดเวอร์ชันกระบวนการ
    [conflicting-settings] การตั้งค่าที่ขัดแย้งกัน
    [native-graph-present] กราฟการแก้ไข Lumenark แบบเนทีฟมีความสำคัญกว่า
    [catalog-conflict] การแก้ไขแคตตาล็อกต้องยืนยันอย่างชัดเจน
   *[unsupported-field] ฟิลด์การปรับแต่งที่ไม่รองรับ
}{ $value-kind ->
    [zero] { "" }
   *[nonzero] { " (" }{ $value }{ ")" }
}

# Shared count messages; integration keeps one copy of each.
status-video-count = { $count } วิดีโอ
status-photo-and-video-count = { $photos } ภาพ และ { $videos } วิดีโอ

# Generic action labels shared by several Library dialogs.
action-save = บันทึก
action-add = เพิ่ม
action-delete = ลบ
action-edit = แก้ไข
action-remove = เอาออก
action-replace = แทนที่
action-rename = เปลี่ยนชื่อ
action-change = เปลี่ยน
action-stop = หยุด
action-merge = รวม
library-stopping = กำลังหยุด…

# Library module: the view, grid, loupe, and compare.
library-error-read = อ่านคลังภาพไม่สำเร็จ: { $technical-details }
library-error-change = เปลี่ยนแปลงคลังภาพไม่สำเร็จ: { $technical-details }
library-status-opening-video = กำลังเปิด { $filename } ในเครื่องเล่นวิดีโอ…
library-status-removed-from-folder = เอาออกจากโฟลเดอร์แล้ว: { $count } ภาพ
library-status-keyword-removed = ลบคำสำคัญแล้ว: { $count } ภาพ
library-not-available = คลังภาพใช้งานไม่ได้ คุณยังสามารถเปิดภาพเดี่ยวได้
library-open-photo = เปิดภาพ…
library-no-match = ไม่มีภาพที่ตรงกับตัวกรอง
library-no-photos-here = ไม่มีภาพที่นี่ ลากภาพมาที่โฟลเดอร์เพื่อเพิ่ม
library-empty = คลังภาพของคุณว่างเปล่า
library-import-photos = นำเข้าภาพ…
library-copy-badge = สำเนา { $variant }
library-new-feedback-badge = 💬 { $count } ใหม่
library-missing = ขาดหาย
library-open = เปิด
library-export = ส่งออก…
library-export-hint = ส่งออกภาพที่เลือก
library-edits-menu = การแก้ไข
library-edits-menu-hint = คัดลอกและวางการแก้ไข ใช้พรีเซ็ต หรือรีเซ็ต
library-folders-menu = โฟลเดอร์
library-change-capture-time = เปลี่ยนเวลาถ่าย…
library-change-capture-time-hint = หากนาฬิกาของกล้องไม่ถูกต้อง
library-remove-from-library = เอาออกจากคลังภาพ…
library-delete-from-disk = ⚠ ลบจากดิสก์…
library-delete-from-disk-hint = ย้ายต้นฉบับ ไฟล์ข้างเคียง XMP และไฟล์คู่ RAW+JPEG ไปยังถังขยะของ OS นี่ไม่ใช่การเอาออกเฉพาะแคตตาล็อก
library-open-hint-video = เล่นวิดีโอนี้ในเครื่องเล่นเริ่มต้นของระบบ
library-open-hint-awaited = แสดงภาพตัวอย่างของภาพนี้
library-open-hint-edit = แก้ไขภาพนี้
library-no-preview = ไม่มีภาพตัวอย่าง
library-missing-codec-heic = { $os ->
    [linux] ภาพ HEIC ต้องใช้ libheif พร้อมตัวถอดรหัส HEVC บน Fedora ติดตั้ง libheif-freeworld จาก RPM Fusion บน Ubuntu และ Debian ติดตั้ง libheif1 และ libheif-plugin-libde265 จากนั้นรีสตาร์ทแอป
    [windows] ภาพ HEIC ต้องใช้ "HEIF Image Extensions" และ "HEVC Video Extensions" จาก Microsoft Store จากนั้นรีสตาร์ทแอป
    [macos] ภาพ HEIC ต้องใช้ตัวถอดรหัส HEVC ของระบบ จากนั้นรีสตาร์ทแอป
   *[other] ไม่สามารถเปิดภาพ HEIC บนระบบนี้ได้
}
library-missing-codec-avif = { $os ->
    [linux] ภาพ AVIF ต้องใช้ libheif พร้อมตัวถอดรหัส AV1 ติดตั้ง libheif และปลั๊กอินตัวถอดรหัส AV1 (ชื่อแพ็กเกจแตกต่างกันตามดิสทริบิวชัน) จากนั้นรีสตาร์ทแอป
    [windows] ภาพ AVIF ต้องใช้ libheif พร้อมตัวถอดรหัส AV1 ที่ติดตั้งแล้ว จากนั้นรีสตาร์ทแอป
    [macos] ภาพ AVIF ต้องใช้ libheif พร้อมตัวถอดรหัส AV1 ที่ติดตั้งแล้ว จากนั้นรีสตาร์ทแอป
   *[other] ภาพ AVIF ต้องใช้ libheif พร้อมตัวถอดรหัส AV1 ที่ติดตั้งแล้ว จากนั้นรีสตาร์ทแอป
}
library-missing-codec-jxl = { $os ->
    [linux] ภาพ JPEG XL ต้องใช้ libjxl บน Fedora ติดตั้ง libjxl บน Ubuntu และ Debian ติดตั้ง libjxl0.7 หรือ libjxl0.11 จากนั้นรีสตาร์ทแอป
    [windows] ภาพ JPEG XL ต้องใช้ libjxl ติดตั้งไลบรารี JPEG XL สำหรับระบบปฏิบัติการของคุณ เช่น ด้วย Homebrew บน macOS จากนั้นรีสตาร์ทแอป
    [macos] ภาพ JPEG XL ต้องใช้ libjxl ติดตั้งไลบรารี JPEG XL สำหรับระบบปฏิบัติการของคุณ เช่น ด้วย Homebrew บน macOS จากนั้นรีสตาร์ทแอป
   *[other] ภาพ JPEG XL ต้องใช้ libjxl ติดตั้งไลบรารี JPEG XL สำหรับระบบปฏิบัติการของคุณ เช่น ด้วย Homebrew บน macOS จากนั้นรีสตาร์ทแอป
}
library-missing-codec-webp-decode = { $os ->
    [linux] ภาพ WebP ต้องใช้ libwebp บน Fedora ติดตั้ง libwebp บน Ubuntu และ Debian ติดตั้ง libwebp7 จากนั้นรีสตาร์ทแอป
    [windows] ภาพ WebP ต้องใช้ libwebp ติดตั้งไลบรารี WebP สำหรับระบบปฏิบัติการของคุณ เช่น ด้วย Homebrew บน macOS จากนั้นรีสตาร์ทแอป
    [macos] ภาพ WebP ต้องใช้ libwebp ติดตั้งไลบรารี WebP สำหรับระบบปฏิบัติการของคุณ เช่น ด้วย Homebrew บน macOS จากนั้นรีสตาร์ทแอป
   *[other] ภาพ WebP ต้องใช้ libwebp ติดตั้งไลบรารี WebP สำหรับระบบปฏิบัติการของคุณ เช่น ด้วย Homebrew บน macOS จากนั้นรีสตาร์ทแอป
}
library-missing-codec-webp-export = { $os ->
    [linux] การส่งออก WebP ต้องใช้ libwebp และ libwebpmux บน Fedora ติดตั้ง libwebp บน Ubuntu และ Debian ติดตั้ง libwebp7 และ libwebpmux3 จากนั้นรีสตาร์ทแอป
    [windows] การส่งออก WebP ต้องใช้ libwebp และ libwebpmux ติดตั้งไลบรารี WebP ทั้งสองสำหรับระบบปฏิบัติการของคุณ เช่น ด้วย Homebrew บน macOS จากนั้นรีสตาร์ทแอป
    [macos] การส่งออก WebP ต้องใช้ libwebp และ libwebpmux ติดตั้งไลบรารี WebP ทั้งสองสำหรับระบบปฏิบัติการของคุณ เช่น ด้วย Homebrew บน macOS จากนั้นรีสตาร์ทแอป
   *[other] การส่งออก WebP ต้องใช้ libwebp และ libwebpmux ติดตั้งไลบรารี WebP ทั้งสองสำหรับระบบปฏิบัติการของคุณ เช่น ด้วย Homebrew บน macOS จากนั้นรีสตาร์ทแอป
}
library-not-for-videos = ใช้ได้เฉพาะกับภาพ ดับเบิลคลิกวิดีโอเพื่อเล่น
library-back-to-grid = กลับไปตาราง (Esc)
library-no-reference-photo = ไม่มีภาพอ้างอิง
library-loading = กำลังโหลด…
library-reference = อ้างอิง
library-candidate = ตัวเลือก
library-previous-candidate = ตัวเลือกก่อนหน้า (ปุ่มลูกศรซ้าย)
library-next-candidate = ตัวเลือกถัดไป (ปุ่มลูกศรขวา)
library-right-filename = ขวา: { $filename }
library-no-photo-selected = ไม่ได้เลือกภาพ
library-back-to-grid-button = กลับไปตาราง
library-previous-photo = ภาพก่อนหน้า (ปุ่มลูกศรซ้าย)
library-next-photo = ภาพถัดไป (ปุ่มลูกศรขวา)
library-position-of = { $position } จาก { $total }
library-grid = ตาราง
library-error-compare-preview = อัปเดตภาพตัวอย่างเปรียบเทียบไม่สำเร็จ: { $technical-details }
library-error-preview-update = อัปเดตภาพตัวอย่างไม่สำเร็จ: { $technical-details }

# Library sidebar: places, folder and keyword trees, and their menus.
library-watch-folder = เฝ้าดูโฟลเดอร์…
library-watch-folder-hint = นำเข้าภาพใหม่ทันทีที่ปรากฏในโฟลเดอร์ เช่น ขณะถ่ายภาพด้วยกล้องที่เชื่อมต่อ
library-find-similar = ค้นหาภาพที่คล้ายกัน…
library-find-similar-hint = เปรียบเทียบลักษณะของภาพที่แสดงอยู่ในตอนนี้ เช่น เพื่อค้นหาสำเนาที่เล็กลง อ่านภาพแต่ละภาพครั้งเดียว ซึ่งอาจใช้เวลานาน แต่ไม่มีอะไรเปลี่ยนแปลงจนกว่าคุณจะตัดสินใจ
library-all-photos = ภาพทั้งหมด
library-unsorted = ไม่อยู่ในโฟลเดอร์
library-projects = โปรเจกต์
library-folders = โฟลเดอร์
library-keywords = คำสำคัญ
library-projects-empty = สร้างโปรเจกต์เพื่อจัดกลุ่มผลงาน
library-folders-empty = สร้างโฟลเดอร์ แล้วลากภาพมาที่โฟลเดอร์
library-keywords-empty = เลือกภาพเพื่อเพิ่มคำสำคัญ
library-project-settings-title = การตั้งค่าโปรเจกต์
library-default-develop-preset = พรีเซ็ตการปรับแต่งเริ่มต้น
library-default-develop-preset-hint = ใช้เมื่อเปิดภาพที่ไม่มีการแก้ไขภายในโปรเจกต์นี้
library-export-preset = พรีเซ็ตส่งออก
library-export-preset-hint = ใช้เมื่อส่งออกภาพของโปรเจกต์นี้
library-project-disk-folder = โฟลเดอร์บนดิสก์
library-project-disk-folder-hint = สำหรับไฟล์ของโปรเจกต์นี้ เช่น ภาพใหม่และการส่งออก ไฟล์ที่มีอยู่จะอยู่ที่เดิม
library-project-disk-folder-none = ไม่มี เลือกโฟลเดอร์หรือป้อนเส้นทาง
library-project-disk-folder-note = มีเฉพาะไฟล์ การแก้ไข การให้คะแนน และคำสำคัญอยู่ในคลังภาพ ดังนั้นสำเนาของโฟลเดอร์จะไม่มีสิ่งเหล่านี้
library-project-originals-name = โฟลเดอร์ย่อยสำหรับภาพใหม่
library-project-exports-name = โฟลเดอร์ย่อยสำหรับการส่งออก
library-project-folder-used = โฟลเดอร์นี้เป็นของโปรเจกต์ "{ $project }" อยู่ภายในโฟลเดอร์ของโปรเจกต์ หรือมีโฟลเดอร์ของโปรเจกต์อยู่ข้างใน เลือกโฟลเดอร์อื่น
library-project-folder-names = โฟลเดอร์ย่อยต้องมีชื่อต่างกันสองชื่อโดยไม่มีอักขระเช่น / หรือ :
library-project-folder-missing = โฟลเดอร์นี้และโฟลเดอร์รอบๆ ไม่มีอยู่ หรือไดรฟ์ไม่ได้เชื่อมต่อ
library-project-folder-relative = ป้อนเส้นทางทั้งหมดของโฟลเดอร์
library-project-folder-on-camera = โฟลเดอร์นี้อยู่บนกล้องหรือการ์ดหน่วยความจำ เลือกโฟลเดอร์บนคอมพิวเตอร์นี้หรือไดรฟ์อื่น
library-project-folder-failed = สร้างโฟลเดอร์ไม่สำเร็จ: { $technical-details }
library-project-folder-lost = ไม่มีโฟลเดอร์ของโปรเจกต์นี้ ไดรฟ์อาจไม่ได้เชื่อมต่อ หากย้ายหรือเปลี่ยนชื่อแล้ว ให้เลือกตำแหน่งใหม่และบันทึก: จะพบภาพที่มีเนื้อหาเดียวกันที่นั่นอีกครั้ง
library-project-all-inside = ภาพทั้งหมดของโปรเจกต์นี้จัดเก็บอยู่ภายใน
library-project-elsewhere = { $count } จาก { $total } ภาพจัดเก็บอยู่ที่อื่น
library-show-them = แสดงภาพเหล่านั้น
library-only-elsewhere = แสดงเฉพาะภาพนอกโฟลเดอร์บนดิสก์ของโปรเจกต์
library-show-all-again = แสดงทั้งหมด
library-status-already-in = อยู่ใน { $name } แล้ว
library-status-added-to = เพิ่ม { $count } ภาพไปยัง { $name } แล้ว
library-delete-smart-folder-title = ลบโฟลเดอร์อัจฉริยะ { $name }?
library-delete-smart-folder-text = { $shared ->
    [yes] ภาพทั้งหมดอยู่ในคลังภาพ ไม่ซิงค์ที่นี่อีกต่อไป แต่ยังคงอยู่ใน Hub และบนคอมพิวเตอร์เครื่องอื่น คุณสามารถเลิกทำได้จนกว่าจะปิด Lumenark
   *[no] ภาพทั้งหมดอยู่ในคลังภาพ คุณสามารถเลิกทำได้จนกว่าจะปิด Lumenark
}
library-delete-folder-title = ลบโฟลเดอร์ { $name }?
library-delete-folder-text = { $shared ->
    [yes] โฟลเดอร์ย่อยจะถูกลบด้วย ภาพทั้งหมดอยู่ในคลังภาพ ไม่ซิงค์ที่นี่อีกต่อไป แต่ยังคงอยู่ใน Hub และบนคอมพิวเตอร์เครื่องอื่น คุณสามารถเลิกทำได้จนกว่าจะปิด Lumenark
   *[no] โฟลเดอร์ย่อยจะถูกลบด้วย ภาพทั้งหมดอยู่ในคลังภาพ คุณสามารถเลิกทำได้จนกว่าจะปิด Lumenark
}
library-delete-keyword-title = ลบคำสำคัญ { $name }?
library-delete-keyword-text = จะถูกลบออกจากภาพทั้งหมด พร้อมกับคำสำคัญที่อยู่ข้างใน ภาพอยู่ในคลังภาพ คุณสามารถเลิกทำได้จนกว่าจะปิด Lumenark
library-folders-hint = โฟลเดอร์มีอยู่เฉพาะใน Lumenark ภาพสามารถอยู่ในหลายโฟลเดอร์ และไฟล์จะไม่ถูกย้ายเลย
library-keywords-hint = ภาพที่มีคำสำคัญจะถูกค้นพบด้วยคำสำคัญรอบๆ ด้วย
library-header-menu-hint = เปลี่ยนสิ่งที่เลือกด้านล่าง
library-header-menu-disabled-hint = เลือกบางอย่างด้านล่างก่อน
library-new-folder-hint = โฟลเดอร์ใหม่
library-new-keyword-hint = คำสำคัญใหม่
library-shared-project-locked = คุณไม่สามารถเปลี่ยนแปลงโปรเจกต์ที่แชร์นี้ได้
library-shared-project-menu = โปรเจกต์ที่แชร์…
library-invite-members = เชิญและสมาชิก…
library-members = สมาชิก…
library-sync-now = ซิงค์ตอนนี้
library-stop-sharing = หยุดแชร์…
library-leave = ออก…
library-share = แชร์…
library-edit-rule = แก้ไขกฎ
library-project-settings-menu = การตั้งค่าโปรเจกต์…
library-import-into-folder = นำเข้าสู่โฟลเดอร์…
library-new-subfolder = โฟลเดอร์ย่อยใหม่
library-new-keyword-inside = คำสำคัญใหม่ข้างใน
library-move-to = ย้ายไป
library-top-level = ระดับบนสุด
library-merge-into = รวมเข้า
library-merge-into-hint = แทนที่คำสำคัญนี้ด้วยคำอื่นในภาพทั้งหมด
library-delete-menu = ลบ…
library-none-choice = — ไม่มี —

# Library filter bar and smart-folder rule editing.
library-search-hint = ค้นหา
library-at-least = อย่างน้อย
library-flag-picks = ที่เลือก
library-flag-none = ไม่มีธง
library-flag-rejects = ที่ปฏิเสธ
library-flag-pick = เลือก
library-flag-reject = ปฏิเสธ
library-date-from = จาก
library-date-to = ถึง
library-any-time = ทุกเวลา
library-last-days = { $days } วันล่าสุด
library-any-camera = กล้องใดก็ได้
library-any-lens = เลนส์ใดก็ได้
library-selected-cameras = { $count } กล้อง
library-selected-lenses = { $count } เลนส์
library-clear-filter = ล้างตัวกรอง
library-shown-selected = แสดง { $shown } จาก { $total }, เลือก { $selected }
library-select-all = เลือกทั้งหมด
library-select-none = ไม่เลือกเลย
library-save-as-smart-folder = บันทึกเป็นโฟลเดอร์อัจฉริยะ
library-save-as-smart-folder-hint = โฟลเดอร์ที่มีภาพที่แสดงอยู่ในตอนนีเสมอ และภาพใหม่ที่ตรงกัน
library-rule-of = กฎของ { $name }:
library-rule-hint = เลือกโฟลเดอร์หรือคำสำคัญทางซ้าย และตัวกรองด้านบน
library-save-rule = บันทึกกฎ
library-save-rule-disabled-hint = โฟลเดอร์อัจฉริยะไม่สามารถอิงตามโฟลเดอร์อัจฉริยะอื่นได้
library-match-all = ทั้งหมด
library-match-all-hint = เงื่อนไขทั้งหมดต้องเป็นจริง (AND)
library-match-any = ใดก็ได้
library-match-any-hint = เงื่อนไขใดก็ได้เป็นจริง (OR)
library-photo-size-hint = ขนาดของภาพ
library-second-window-hint = แสดงภาพที่เลือกขนาดใหญ่บนหน้าจออื่น
library-second-window = หน้าต่างที่สอง
library-focus-mode-hint = แสดงเฉพาะภาพ โดยไม่มีแผง
library-focus-mode = โหมดโฟกัส
library-select-photo-first = เลือกภาพก่อน
library-compare = เปรียบเทียบ
library-compare-hint = เปรียบเทียบสองภาพเคียงข้างกัน
library-loupe = แว่นขยาย
library-loupe-hint = แสดงภาพที่เลือกขนาดใหญ่
library-grid-hint = แสดงภาพขนาดเล็ก
library-date-hint = ปี-เดือน-วัน
library-color-label = { $color ->
    [red] แดง
    [orange] ส้ม
    [yellow] เหลือง
    [green] เขียว
    [blue] น้ำเงิน
    [purple] ม่วง
   *[magenta] ม่วงแดง
}

# Library details panel.
library-select-photo-hint = เลือกภาพเพื่อให้คะแนนหรือเพิ่มลงในโฟลเดอร์
library-double-click-hint = ดับเบิลคลิกภาพเพื่อแก้ไข หรือวิดีโอเพื่อเล่น
library-edits-menu-button = การแก้ไข ⏷
library-folders-menu-button = โฟลเดอร์ ⏷
library-shared-no-edit = คุณไม่สามารถแก้ไขภาพบางภาพเหล่านี้ในโปรเจกต์ที่แชร์ได้
library-suggest-keywords = แนะนำคำสำคัญ
library-suggest-keywords-hint = ให้ AI ค้นหาคำสำคัญสำหรับภาพที่เลือก
library-file-missing = ไฟล์หายไป
library-file = ไฟล์
library-jpeg = JPEG
library-taken = ถ่ายเมื่อ
library-size = ขนาด
# An example of a keyword below another one.
library-keyword-example-hint = สถานที่/อิตาลี
library-keyword-remove-hint = { $path }{ "\u000A" }คลิกเพื่อลบ
library-keyword-removable = { $name } ✖
library-keyword-removable-count = { $name } ({ $count }) ✖
library-new-folder-button = + โฟลเดอร์ใหม่
library-remove-from-folder = เอาออกจากโฟลเดอร์นี้
library-remove-from-folder-hint = ภาพยังคงอยู่ในคลังภาพและในโฟลเดอร์อื่นๆ

# Library capture-time dialog.
library-capture-time-title = เปลี่ยนเวลาถ่ายของ { $count } ภาพ
library-capture-time-originals-stay = ไฟล์ต้นฉบับยังคงเดิม
library-capture-time-local-unchanged = ค่าวันที่และเวลาท้องถิ่นยังคงเดิม
library-unknown = ไม่ทราบ
library-new-utc-offset = ออฟเซ็ต UTC ใหม่: { $offset }
library-capture-time-restore-original = คืนค่าจากไฟล์ต้นฉบับ รวมถึงออฟเซ็ตและโซน
library-capture-time-offset-error = ป้อนออฟเซ็ตเช่น +02:00 หรือ -05:30 หรือเว้นว่างไว้
library-capture-time-exact-error = ป้อนวันที่และเวลาเช่น 2025-12-31 18:30:00
library-reset-to-original = รีเซ็ตเป็นต้นฉบับ
library-move-by-amount = เลื่อนตามจำนวน
library-move-by-amount-hint = เช่น หลังจากเดินทางที่เขตเวลาไม่ถูกต้อง
library-later = ภายหลัง
library-earlier = ก่อนหน้า
library-days = วัน
library-hours = ชั่วโมง
library-minutes = นาที
library-seconds = วินาที
library-exact-time-of-photo = ป้อนเวลาที่แน่นอนของภาพ
library-exact-time-hint = เช่น จากนาฬิกาในภาพ หรือจากกล้องอื่น
library-others-move-same = ภาพอื่นๆ เลื่อนตามจำนวนเดียวกัน
library-year-month-day-hours-minutes = ปี-เดือน-วัน ชั่วโมง:นาที
library-change-utc-offset = เปลี่ยนออฟเซ็ต UTC
library-change-utc-offset-hint = เช่น +02:00 หรือ -05:30 โซนที่มีชื่อจะไม่ถูกแปลง
library-offset-empty-hint = เว้นว่างไว้เมื่อไม่ทราบออฟเซ็ต เวลาท้องถิ่นยังคงเดิม
library-same-offset-all = ใช้ออฟเซ็ตเดียวกันกับทุกภาพที่เลือก
library-previous-photo-hint = ภาพก่อนหน้า
library-next-photo-hint = ภาพถัดไป
library-photo = ภาพ
library-now = ตอนนี้
library-new = ใหม่
library-stays-as-it-is = คงเดิม
library-and-more = และอีก { $count }
library-no-time-to-change = ไม่มีเวลาที่จะเปลี่ยน ดังนั้นจึงคงเดิม: { $count } ภาพ
library-status-capture-time-changed = เปลี่ยนเวลาถ่ายแล้ว: { $count } ภาพ
library-status-capture-time-offset-changed = เปลี่ยนออฟเซ็ตเวลาถ่ายแล้ว: { $count } ภาพ
library-status-capture-time-reset = รีเซ็ตเวลาถ่ายแล้ว: { $count } ภาพ

library-capture-time-description = { $suffix-kind ->
    [none] { $time }
    [offset] { $time } — { $offset }
    [zone] { $time } — { $zone }
    [offset-zone] { $time } — { $offset }, { $zone }
    [provenance] { $time } — { $provenance-kind ->
        [none] { "" }
        [exif] EXIF
        [xmp] XMP
        [estimated] ประเมินจากการแก้ไขไฟล์
        [edited] แก้ไขแล้ว
       *[legacy] แบบเก่า
    }
    [offset-provenance] { $time } — { $offset }, { $provenance-kind ->
        [none] { "" }
        [exif] EXIF
        [xmp] XMP
        [estimated] ประเมินจากการแก้ไขไฟล์
        [edited] แก้ไขแล้ว
       *[legacy] แบบเก่า
    }
    [zone-provenance] { $time } — { $zone }, { $provenance-kind ->
        [none] { "" }
        [exif] EXIF
        [xmp] XMP
        [estimated] ประเมินจากการแก้ไขไฟล์
        [edited] แก้ไขแล้ว
       *[legacy] แบบเก่า
    }
   *[offset-zone-provenance] { $time } — { $offset }, { $zone }, { $provenance-kind ->
        [none] { "" }
        [exif] EXIF
        [xmp] XMP
        [estimated] ประเมินจากการแก้ไขไฟล์
        [edited] แก้ไขแล้ว
       *[legacy] แบบเก่า
    }
}

# Library comment thread.
library-comments = คอมเมนต์
library-comments-multiple = แก้ไขคอมเมนต์ทีละภาพ เลือกภาพหนึ่งภาพเพื่ออ่านและเขียนคอมเมนต์
library-comments-video = วิดีโอไม่มีคอมเมนต์ในเวอร์ชันนี้
library-no-comments-yet = ยังไม่มีคอมเมนต์
library-comment-signed-hint = คอมเมนต์ใหม่จะลงชื่อ "{ $author }" เปลี่ยนชื่อในการตั้งค่าการทำงานร่วมกัน
library-write-comment = เขียนคอมเมนต์
library-delete-comment-question = ลบคอมเมนต์นี้?
library-status-comment-added = เพิ่มคอมเมนต์แล้ว
library-status-comment-saved = บันทึกคอมเมนต์แล้ว
library-status-comment-deleted = ลบคอมเมนต์แล้ว

# Library description and custom-field editors.
library-description-field = { $field ->
    [title] ชื่อเรื่อง
    [caption] คำบรรยาย
    [creator] ผู้สร้าง
   *[copyright] ลิขสิทธิ์
}
library-description-field-in-text = { $field ->
    [title] ชื่อเรื่อง
    [caption] คำบรรยาย
    [creator] ผู้สร้าง
   *[copyright] ลิขสิทธิ์
}
library-gps-location-in-text = ตำแหน่ง GPS
library-custom-field = ฟิลด์กำหนดเอง
library-custom-field-in-text = "{ $name }"
library-remove-field-hint = เอา{ $field }ออก
library-status-description-changed = { $field-kind ->
    [fixed] { $field ->
        [title] ชื่อเรื่อง
        [caption] คำบรรยาย
        [creator] ผู้สร้าง
        [location] GPS
       *[copyright] ลิขสิทธิ์
    }
    [custom] { $name }
   *[custom-missing] ฟิลด์กำหนดเอง
} เปลี่ยนแล้ว: { $count } ภาพ
library-remove-field-question = เอา{ $field }ของ { $count } ภาพออก?
library-replace-field-question = แทนที่{ $field }ของ { $count } ภาพ?
library-description-question-text = บางภาพมีอยู่แล้ว
library-fill-creator-copyright = กรอกผู้สร้างและลิขสิทธิ์
library-fill-creator-copyright-hint = ใช้ข้อความจากการตั้งค่าในที่ที่ขาดหาย
library-status-creator-copyright-changed = ผู้สร้างและลิขสิทธิ์: เปลี่ยน { $count } ภาพแล้ว
library-custom-fields-button = ฟิลด์กำหนดเอง…
library-custom-fields-hint = เพิ่มฟิลด์สำหรับข้อมูลอื่นๆ เช่น ลูกค้าหรือหมายเลขงาน
library-fill-in-menu = กรอก ⏷
library-fill-in-hint = ใช้เทมเพลตสำหรับฟิลด์กำหนดเองที่ยังไม่มีค่า
library-status-template-nothing = { $name }: ไม่มีอะไรให้กรอก
library-status-template-changed = { $name }: เปลี่ยน { $count } ภาพแล้ว
library-error-gps-location = นี่ไม่ใช่ตำแหน่ง GPS ใช้องศาเช่น 48.505, 2.26
library-different-values = ค่าต่างกัน
library-location-hint = เช่น 48.505, 2.26
library-error-find-photos-without-metadata = ค้นหาภาพที่ไม่มีเมทาดาทาไม่สำเร็จ: { $technical-details }
library-error-read-photos-metadata = อ่านเมทาดาทาของภาพไม่สำเร็จ: { $technical-details }
library-template-added-hint = เพิ่มในภาพที่นำเข้าที่ไม่มีผู้สร้างหรือลิขสิทธิ์
library-your-name-hint = ชื่อของคุณ
library-copyright-hint = © { "{year}" } ชื่อของคุณ
library-year-hint = { "{year}" } คือปีที่ถ่ายภาพ

# Library photo merging.
library-merge-to-hdr = รวมเป็น HDR…
library-merge-to-hdr-hint = สร้างภาพเดียวจากภาพ RAW ของฉากเดียวกันที่มีการเปิดรับแสงต่างกัน มีรายละเอียดในส่วนสว่างและมืด และแก้ไขได้เหมือนภาพ RAW
library-merge-to-panorama = รวมเป็นพาโนรามา…
library-merge-to-panorama-hint = สร้างภาพกว้างเดียวจากภาพ RAW ที่ซ้อนทับกัน แก้ไขได้เหมือนภาพ RAW
library-status-merge-wait = รอจนกว่าภาพอื่นจะถูกรวมเสร็จ
library-status-merge-select-two = เลือกภาพต่างกันอย่างน้อยสองภาพ
library-merge-title = รวม { $count } ภาพเป็น { $kind ->
    [hdr] HDR
   *[panorama] พาโนรามา
}
library-merge-saved-as = บันทึกเป็นไฟล์ DNG ข้างภาพแล้ว ภาพเหล่านั้นยังคงเดิม
library-merge-problem-raw-only = รวมได้เฉพาะภาพ RAW
library-merge-problem-too-many = เลือกภาพได้สูงสุด { $max } ภาพ
library-merge-problem-cameras = ภาพมาจากกล้องต่างกัน
library-status-merging = กำลังรวมภาพ…
library-status-merging-stopped = หยุดรวมแล้ว
library-error-merge = รวมภาพไม่สำเร็จ: { $technical-details }
library-merge-progress = กำลังรวมภาพ
library-hdr-description = ภาพใหม่ดูเหมือนภาพที่มีการเปิดรับแสงกลาง แต่เก็บรายละเอียดในส่วนสว่างและมืด ในการปรับแต่ง ลด Exposure และเพิ่ม Shadows เพื่อแสดงรายละเอียด
library-hdr-align = จัดแนวภาพ
library-hdr-align-hint = สำหรับภาพที่ถ่ายโดยไม่มีขาตั้งกล้อง
library-hdr-remove-movement = ลบการเคลื่อนไหว
library-hdr-remove-movement-hint = ใช้เฉพาะภาพเดียวที่มีบางอย่างเคลื่อนไหว เช่น คนหรือใบไม้
library-panorama-description = ภาพต้องซ้อนทับกัน ดีที่สุดคือหนึ่งในสาม และถ่ายจากตำแหน่งเดียวกัน ลำดับไม่สำคัญ
library-projection = การฉายภาพ
library-projection-name = { $projection ->
    [automatic] อัตโนมัติ
    [perspective] Perspective
    [cylinder] ทรงกระบอก
   *[sphere] ทรงกลม
}
library-projection-hint = { $projection ->
    [automatic] เลือกการฉายภาพตามปริมาณที่ภาพแสดง
    [perspective] เส้นตรงทั้งหมดคงตรง สำหรับมุมมองแคบ
    [cylinder] เส้นตั้งคงตรง สำหรับมุมมองกว้าง
   *[sphere] สำหรับมุมมองที่กว้างและสูง ถึงรอบตัว
}
library-panorama-crop = ครอปขอบว่าง
library-panorama-crop-hint = ขอบของพาโนรามาไม่ตรง หากไม่มีค่านี้ ส่วนรอบๆ จะเป็นสีดำ
library-status-merged = รวมเป็น { $name } แล้ว{ $not-aligned-kind ->
    [zero] { "" }
   *[nonzero] { ". " }{ $not-aligned } ภาพจัดแนวไม่ได้
}

# Library missing-file search.
library-find-missing-file = ค้นหาไฟล์ที่หาย…
library-find-missing-file-hint = เลือกตำแหน่งปัจจุบันของไฟล์ ภาพที่หายอื่นๆ ที่ย้ายแบบเดียวกันจะถูกค้นพบด้วย
library-search-folder-button = ค้นหาโฟลเดอร์สำหรับไฟล์ที่หาย…
library-search-folder-hint = ค้นหาไฟล์ที่หายทั้งหมดของคลังภาพในโฟลเดอร์และโฟลเดอร์ย่อย ตามชื่อและเนื้อหา
library-missing-files = ไฟล์ที่หาย: { $count }
library-missing-files-hint = ไฟล์ถูกย้าย เปลี่ยนชื่อ หรือลบ หรือดิสก์ไม่ได้เชื่อมต่อ
library-show-only-these = แสดงเฉพาะเหล่านี้
library-status-wait-search-import = รอจนกว่าการค้นหาหรือการนำเข้าปัจจุบันจะเสร็จ
library-status-looking-for-missing = กำลังค้นหาไฟล์ที่หาย…
library-error-check-files = ตรวจสอบไฟล์ไม่สำเร็จ: { $technical-details }
library-error-no-file-found = ไม่พบไฟล์อีกครั้ง: { $technical-details }
library-stop-search = หยุดค้นหา
library-progress-of = { $done } จาก { $total }
library-status-search-result = { $state ->
    [stopped] หยุดค้นหาแล้ว
   *[finished] ค้นหาเสร็จแล้ว
}: พบ { $found } ภาพอีกครั้ง{ $companions-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $companions } JPEG ของภาพ RAW
}{ $missing-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $missing } ยังหายอยู่
}{ $failed-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $failed } อ่านไม่ได้
}{ $details-kind ->
    [zero] { "" }
   *[nonzero] { ": " }{ $technical-details }
}
library-find-file-dialog-title = ค้นหา { $name }
library-search-folder-dialog-title = ค้นหาโฟลเดอร์สำหรับไฟล์ที่หาย

# Library RAW+JPEG pairs.
library-combine-pairs = รวม RAW และ JPEG
library-combine-pairs-hint = ภาพ RAW และ JPEG หรือ HEIC ที่เลือกซึ่งมีชื่อเดียวกันจะกลายเป็นภาพเดียว หากอยู่ในโฟลเดอร์เดียวกันหรือถ่ายในเวลาเดียวกัน ไฟล์จะอยู่ที่เดิม
library-separate-pairs = แยก RAW และ JPEG
library-separate-pairs-hint = JPEG จะกลายเป็นภาพของตัวเอง มีเมทาดาทาเดียวกันแต่ไม่มีการแก้ไข
library-error-find-pairs = ค้นหาคู่ RAW และ JPEG ไม่สำเร็จ: { $technical-details }
library-status-pairs-not-combined-copies = ไม่รวม เพราะ JPEG มีสำเนาเสมือน เอาออกก่อน
library-status-pairs-none-selected = ไม่ได้เลือกภาพ RAW และ JPEG ที่มีชื่อเดียวกัน
library-status-pairs-combined = รวม RAW และ JPEG แล้ว: { $count } ภาพ
library-error-combine-pairs = รวม RAW และ JPEG ไม่สำเร็จ: { $technical-details }
library-pair-question-title = รวม RAW และ JPEG ของ { $count } ภาพ?
library-pair-question-text = ภาพ RAW และ JPEG มีการให้คะแนน ป้ายกำกับ ธง หรือข้อความต่างกัน หรือ JPEG มีการแก้ไข คุณต้องการเก็บสิ่งใดไว้ คำสำคัญและโฟลเดอร์ของทั้งสองจะถูกเก็บไว้
action-combine = รวม
library-pair-raw-choice = ของภาพ RAW
library-pair-raw-hint = การแก้ไขของภาพ JPEG จะถูกลบ ไม่สามารถเลิกทำได้
library-pair-jpeg-choice = ของภาพ JPEG
library-pair-jpeg-hint = หากมีการแก้ไข จะแทนที่ของภาพ RAW ซึ่งยังคงอยู่ในประวัติ อาจดูแตกต่างบนภาพ RAW
library-error-separate-pairs = แยก RAW และ JPEG ไม่สำเร็จ: { $technical-details }
library-status-pairs-separated = แยก RAW และ JPEG แล้ว: { $count } ภาพ{ $failed-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $failed } ล้มเหลว
}{ $details-kind ->
    [zero] { "" }
   *[nonzero] { ": " }{ $technical-details }
}

# Library similar-photo search and review.
library-status-looking-for-similar = กำลังค้นหาภาพที่คล้ายกัน…
library-error-find-similar = ค้นหาภาพที่คล้ายกันไม่สำเร็จ: { $technical-details }
library-similar-photos-button = ภาพที่คล้ายกัน: { $count } กลุ่ม…
library-show-kept-button = แสดง { $count } ภาพที่เก็บไว้ก่อนหน้า…
library-show-kept-hint = ตัดสินใจอีกครั้งเกี่ยวกับภาพที่คล้ายกันที่คุณต้องการเก็บไว้
library-similar-stop-hint = ภาพที่เปรียบเทียบแล้วจะไม่ถูกอ่านอีกในครั้งถัดไป
library-similar-progress-hint = กำลังค้นหาภาพที่คล้ายกัน
library-status-similar-found = { $state ->
    [stopped] หยุดค้นหาภาพที่คล้ายกันแล้ว ครั้งถัดไปจะทำต่อจากที่นี่
    [no-new] ไม่มีภาพที่คล้ายกันใหม่ใน { $count } ภาพ
    [none] ไม่มีภาพที่คล้ายกันใน { $count } ภาพ
   *[found] { $groups } กลุ่มของภาพที่คล้ายกันใน { $count } ภาพ
}{ $kept-kind ->
    [zero] { "" }
   *[nonzero] { ", " }เก็บไว้ก่อนหน้า { $kept }
}{ $left-out-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $left-out } เปรียบเทียบไม่ได้
}
library-similar-choice-name = { $choice ->
    [skip] เอาออก
    [replace] แทนที่
   *[keep-both] เก็บทั้งสอง
}
library-similar-choice-description = { $choice ->
    [skip] เก็บเฉพาะภาพทางซ้าย
    [replace] ไฟล์ของภาพขวา การแก้ไขของภาพซ้าย
   *[keep-both] ทั้งสองอยู่ และจะไม่ถูกพบด้วยกันอีก
}
library-similar-choice-key-hint = { $choice ->
    [skip] ภาพทางขวาจะถูกเอาออกจากคลังภาพเมื่อคุณใช้
    [replace] ภาพซ้ายเก็บทุกอย่างยกเว้นไฟล์ รายการทางขวาจะถูกลบพร้อมการแก้ไขของตัวเอง ไฟล์ก่อนหน้าจะอยู่บนดิสก์
   *[keep-both] จนกว่าภาพใดภาพหนึ่งจะได้ไฟล์อื่น
} ปุ่ม { $number } ด้วย
library-similar-choice-disabled-hint = ไฟล์ RAW และรูปแบบอื่นไม่สามารถแทนที่กันได้ และภาพที่ประกอบด้วยไฟล์ RAW และ JPEG ก็เช่นกัน
library-similar-kept-before = เก็บไว้ก่อนหน้า
library-similar-undecided = ยังไม่ตัดสินใจ
library-similar-stays = คงอยู่
library-similar-similar = คล้ายกัน
library-similar-better-hint = จะคงอยู่แทนภาพทางซ้าย และคุณจะตัดสินใจเกี่ยวกับภาพนั้นทีหลัง
library-similar-remove-rest = เอาส่วนที่เหลือออก
library-similar-remove-rest-hint = เอาภาพทั้งหมดในกลุ่มนี้ออกที่คุณยังไม่ได้ตัดสินใจ ไม่มีอะไรเกิดขึ้นก่อนที่คุณจะใช้ตัวเลือก
library-similar-measuring = กำลังเปรียบเทียบความคม…
library-similar-undecided-count = { $count } ยังไม่ตัดสินใจ
library-similar-apply = ใช้ตัวเลือก
library-similar-apply-confirm = ใช้ตัวเลือก…
library-similar-apply-disabled-hint = ยังไม่มีตัวเลือก ภาพที่ยังไม่ตัดสินใจจะคงอยู่
library-similar-decisions-summary = เอาออก: { $removed } · แทนที่: { $replaced } · เก็บ: { $kept }
library-status-similar-applied = ภาพที่คล้ายกัน:{ $replaced-kind ->
    [zero] { "" }
   *[nonzero] แทนที่ { $replaced }
}{ $removed-kind ->
    [zero] { "" }
   *[nonzero] { $sep-removed ->
        [yes] { ", " }
       *[no] { "" }
    }เอาออก { $removed }
}{ $kept-kind ->
    [zero] { "" }
   *[nonzero] { $sep-kept ->
        [yes] { ", " }
       *[no] { "" }
    }เก็บ { $kept }
}
library-similar-question-text = { $replaced-kind ->
    [zero] { "" }
   *[nonzero] { $replaced } ภาพจะใช้ไฟล์อื่นและเก็บการแก้ไขไว้
}{ $removed-kind ->
    [zero] { "" }
   *[nonzero] { $sep-removed ->
        [yes] { " " }
       *[no] { "" }
    }{ $removed } ภาพจะถูกลบ พร้อมกับสำเนาเสมือน การแก้ไข การให้คะแนน และคำสำคัญ
}{ $kept-kind ->
    [zero] { "" }
   *[nonzero] { $sep-kept ->
        [yes] { " " }
       *[no] { "" }
    }{ $kept } ภาพจะถูกเก็บไว้ และจะไม่ถูกพบว่าเหมือนกันอีก
}
library-similar-close-question = ปิดโดยไม่ใช้ { $count } ตัวเลือก?
library-similar-close-text = ภาพทั้งหมดคงเดิม
action-close = ปิด
library-similar-apply-question = ใช้ { $count } ตัวเลือก?
action-apply = ใช้
library-similar-undo-hint = คุณสามารถเลิกทำได้จนกว่าจะปิด Lumenark
library-similar-undo-hover-hint = คุณสามารถเลิกทำได้จนกว่าจะปิด Lumenark
library-similar-show-kept-button = แสดง { $count } ที่เก็บไว้ก่อนหน้า…
library-similar-show-kept-hint = ค้นหาอีกครั้ง พร้อมภาพที่คล้ายกันที่คุณต้องการเก็บไว้
library-similar-keep-files = เก็บไฟล์ที่ลบไว้บนดิสก์
library-similar-trash-files = ย้ายไฟล์ที่ลบไปถังขยะ
library-similar-trash-warning = ⚠ ต้นฉบับ ไฟล์ข้างเคียง XMP และไฟล์ JPEG ของภาพ RAW จะออกจากโฟลเดอร์ ไม่สามารถเลิกทำได้ และการเปลี่ยนแปลงคลังภาพก่อนหน้าจะเลิกทำไม่ได้อีกด้วย
library-status-similar-wait-loaded = รอจนกว่าภาพทั้งสองจะโหลด แล้วลองใหม่
library-error-similar-save-edits = ไม่มีอะไรเปลี่ยนแปลง เพราะบันทึกการแก้ไขไม่สำเร็จ: { $technical-details }
library-similar-all-photos = ภาพทั้งหมด
library-similar-all-photos-hint = กลับไปภาพทั้งหมด (Esc)
library-similar-group-of = กลุ่ม { $group } จาก { $groups }, { $count } ภาพ
library-similar-identical = ไฟล์เหมือนกัน
library-similar-look-alike = ดูคล้ายกัน อาจเป็นสำเนา หรือภาพอื่นของวัตถุเดียวกัน
library-similar-not-compared = ไม่ได้เปรียบเทียบ: { $count } ภาพ
library-similar-missing-files = ไฟล์ที่หาย: { $count }
library-similar-not-read = ไม่ได้อ่าน
library-similar-apply-first = ใช้ตัวเลือกของคุณก่อน
library-similar-video = วิดีโอ

# Library undo and redo.
library-undo = เลิกทำ
library-redo = ทำซ้ำ
library-undo-hint = { $travel ->
    [undo] เลิกทำ
   *[redo] ทำซ้ำ
}: { $step ->
    [add-to-folder] เพิ่มลงในโฟลเดอร์
    [remove-from-folder] เอาออกจากโฟลเดอร์
    [create-folder] สร้างโฟลเดอร์
    [create-smart-folder] สร้างโฟลเดอร์อัจฉริยะ
    [create-project] สร้างโปรเจกต์
    [project-settings] การตั้งค่าโปรเจกต์
    [change-smart-folder] เปลี่ยนโฟลเดอร์อัจฉริยะ
    [move-folder] ย้ายโฟลเดอร์
    [rename-folder] เปลี่ยนชื่อโฟลเดอร์
    [delete-folder] ลบโฟลเดอร์
    [add-keyword] เพิ่มคำสำคัญ
    [create-keyword] สร้างคำสำคัญ
    [remove-keyword] เอาคำสำคัญออก
    [rename-keyword] เปลี่ยนชื่อคำสำคัญ
    [move-keyword] ย้ายคำสำคัญ
    [merge-keywords] รวมคำสำคัญ
    [delete-keyword] ลบคำสำคัญ
    [custom-field] ฟิลด์กำหนดเอง
    [metadata-template] เทมเพลตเมทาดาทา
    [remove-from-library] เอาออกจากคลังภาพ
    [resolve-similar] ตัดสินใจเกี่ยวกับภาพที่คล้ายกัน
    [rating] การให้คะแนน
    [label] ป้ายกำกับ
    [flag] ธง
    [title] ชื่อเรื่อง
    [caption] คำบรรยาย
    [creator] ผู้สร้าง
    [copyright] ลิขสิทธิ์
    [location] ตำแหน่ง
    [creator-and-copyright] ผู้สร้างและลิขสิทธิ์
    [capture-time] เวลาถ่าย
    [capture-time-offset] ออฟเซ็ตเวลาถ่าย
    [import] นำเข้า
   *[reset-capture-time] รีเซ็ตเวลาถ่าย
}
library-nothing-to-undo = { $travel ->
    [undo] ไม่มีอะไรให้เลิกทำ
   *[redo] ไม่มีอะไรให้ทำซ้ำ
}
library-status-nothing-to-travel = { $travel ->
    [undo] ไม่มีอะไรให้เลิกทำในคลังภาพ
   *[redo] ไม่มีอะไรให้ทำซ้ำในคลังภาพ
}
library-status-travel = { $verb ->
    [undo] เลิกทำแล้ว
   *[redo] ทำซ้ำแล้ว
}: { $step ->
    [add-to-folder] เพิ่มลงในโฟลเดอร์
    [remove-from-folder] เอาออกจากโฟลเดอร์
    [create-folder] สร้างโฟลเดอร์
    [create-smart-folder] สร้างโฟลเดอร์อัจฉริยะ
    [create-project] สร้างโปรเจกต์
    [project-settings] การตั้งค่าโปรเจกต์
    [change-smart-folder] เปลี่ยนโฟลเดอร์อัจฉริยะ
    [move-folder] ย้ายโฟลเดอร์
    [rename-folder] เปลี่ยนชื่อโฟลเดอร์
    [delete-folder] ลบโฟลเดอร์
    [add-keyword] เพิ่มคำสำคัญ
    [create-keyword] สร้างคำสำคัญ
    [remove-keyword] เอาคำสำคัญออก
    [rename-keyword] เปลี่ยนชื่อคำสำคัญ
    [move-keyword] ย้ายคำสำคัญ
    [merge-keywords] รวมคำสำคัญ
    [delete-keyword] ลบคำสำคัญ
    [custom-field] ฟิลด์กำหนดเอง
    [metadata-template] เทมเพลตเมทาดาทา
    [remove-from-library] เอาออกจากคลังภาพ
    [resolve-similar] ตัดสินใจเกี่ยวกับภาพที่คล้ายกัน
    [rating] การให้คะแนน
    [label] ป้ายกำกับ
    [flag] ธง
    [title] ชื่อเรื่อง
    [caption] คำบรรยาย
    [creator] ผู้สร้าง
    [copyright] ลิขสิทธิ์
    [location] ตำแหน่ง
    [creator-and-copyright] ผู้สร้างและลิขสิทธิ์
    [capture-time] เวลาถ่าย
    [capture-time-offset] ออฟเซ็ตเวลาถ่าย
    [import] นำเข้า
   *[reset-capture-time] รีเซ็ตเวลาถ่าย
}{ $count-kind ->
    [nodes] { "" }
    [nothing] { ", " }ไม่มีอะไรเหลือให้เปลี่ยน
   *[count] { ", " }{ $count } ภาพ
}

# Library removal and trash.
library-undo-import-question = เลิกทำการนำเข้า { $count } ภาพ?
library-undo-import-text = จะถูกลบออกจากคลังภาพ พร้อมกับทุกอย่างที่คุณเปลี่ยนตั้งแต่นำเข้า ไฟล์จะอยู่บนดิสก์ และภาพที่คลังภาพมีก่อนหน้าจะคงเดิม ทำซ้ำจะนำทุกอย่างกลับมา จนกว่าคุณจะเปลี่ยนอย่างอื่นในคลังภาพหรือปิด Lumenark.{ $note-kind ->
    [zero] { "" }
    [told] { " " }ผู้อื่นที่มีโปรเจกต์ที่แชร์จะได้รับแจ้ง และไฟล์ของพวกเขาจะคงอยู่ด้วย
   *[told-and-deleted] { " " }ผู้อื่นที่มีโปรเจกต์ที่แชร์จะได้รับแจ้ง และไฟล์ที่พวกเขาได้รับจะไปยังถังขยะ
}
library-undo-import-confirm = เลิกทำการนำเข้า
library-undo-import-decline = เก็บภาพไว้
library-remove-question = เอา { $count } ภาพออกจากคลังภาพ?
library-remove-text = การแก้ไข การให้คะแนน และคำสำคัญจะถูกลบ คุณสามารถเลิกทำได้จนกว่าจะปิด Lumenark ไฟล์จะอยู่บนดิสก์ หากต้องการซ่อนภาพเฉพาะที่นี่ ให้เอาออกจากโฟลเดอร์แทน{ $note-kind ->
    [zero] { "" }
    [told] { " " }ผู้อื่นที่มีโปรเจกต์ที่แชร์จะได้รับแจ้ง และไฟล์ของพวกเขาจะคงอยู่ด้วย
   *[told-and-deleted] { " " }ผู้อื่นที่มีโปรเจกต์ที่แชร์จะได้รับแจ้ง และไฟล์ที่พวกเขาได้รับจะไปยังถังขยะ
}
library-remove-confirm = เอาออกจากคลังภาพ
library-status-removed-from-library = เอา { $count } ภาพออกจากคลังภาพแล้ว
library-error-save-edits = บันทึกการแก้ไขไม่สำเร็จ: { $technical-details }
library-trash-question = ย้าย { $count } ภาพไปถังขยะ?
library-trash-text = ภาพต้นฉบับ ไฟล์ข้างเคียง XMP ที่มีอยู่ (ทั้งสองรูปแบบการตั้งชื่อ) และไฟล์คู่ RAW+JPEG พร้อม sidecar จะถูกย้ายไปยังถังขยะ/recycle bin ของ OS ไม่ได้ถูกลบอย่างถาวร หลังจากไฟล์ทั้งหมดของภาพย้ายสำเร็จ รายการแคตตาล็อก การแก้ไข การให้คะแนน และคำสำคัญจะถูกลบ ต้นฉบับที่แชร์พร้อมสำเนาเสมือนที่ไม่ได้เลือกจะถูกข้าม หากการนำเข้า โฟลเดอร์ที่เฝ้าดู การส่งออก การเขียน sidecar หรือการโหลดภาพกำลังทำงานอยู่ Lumenark จะขอให้คุณรอและลองใหม่ Lumenark ไม่สามารถเลิกทำการนี้ได้และล้างประวัติเลิกทำ/ทำซ้ำของคลังภาพ หากไฟล์ล้มเหลว ไฟล์ก่อนหน้าอาจอยู่ในถังขยะแล้ว รายงานจะแสดงรายการ กู้คืนผ่าน OS และนำเข้าใหม่{ $note-kind ->
    [zero] { "" }
    [told] { " " }ผู้อื่นที่มีโปรเจกต์ที่แชร์จะได้รับแจ้ง และไฟล์ของพวกเขาจะคงอยู่ด้วย
   *[told-and-deleted] { " " }ผู้อื่นที่มีโปรเจกต์ที่แชร์จะได้รับแจ้ง และไฟล์ที่พวกเขาได้รับจะไปยังถังขยะ
}
action-move-to-trash = ย้ายไปถังขยะ
library-trash-warning = ⚠ ไฟล์จะออกจากโฟลเดอร์ปัจจุบัน แยกจากการเอาออกเฉพาะแคตตาล็อก
library-error-trash-save-edits = ไม่ได้ย้ายไฟล์เพราะบันทึกการแก้ไขไม่สำเร็จ: { $technical-details }
library-error-files-not-moved-busy = ไม่ได้ย้ายไฟล์: รอให้การนำเข้า โฟลเดอร์ที่เฝ้าดู การส่งออก การเขียน sidecar และการโหลดภาพเสร็จ แล้วลองใหม่
library-status-trash = { $removed-kind ->
    [zero] ไม่ได้เอาภาพออกจากคลังภาพ
   *[nonzero] ย้าย { $removed } ภาพไปถังขยะแล้ว
}{ $failed-kind ->
    [zero] { " (" }{ $files } ไฟล์{ ")" }
   *[nonzero] { "; " }{ $failed } ภาพล้มเหลว
}{ $details-kind ->
    [zero] { "" }
   *[nonzero] { ": " }{ $problem-kind ->
        [refresh-failed] ย้ายไฟล์แล้ว แต่รีเฟรชคลังภาพไม่สำเร็จ: { $technical-details }
        [recheck-photo-failed] ตรวจสอบภาพอีกครั้งก่อนประมวลผลไม่ได้: { $technical-details }
        [changed-before-processing] แคตตาล็อกหรือไฟล์เปลี่ยนก่อนประมวลผล เก็บรายการไว้ ลองการกระทำถังขยะใหม่
        [catalog-changed-during-move] แคตตาล็อกเปลี่ยนขณะย้ายไฟล์ เก็บรายการไว้ ไม่ได้ย้ายไฟล์เพิ่มเติม
        [recheck-catalog-failed] ตรวจสอบแคตตาล็อกอีกครั้งขณะย้ายไฟล์ไม่ได้: { $technical-details } เก็บรายการไว้ ไม่ได้ย้ายไฟล์เพิ่มเติม
        [move-failed] ย้าย { $problem-path } ไปถังขยะไม่ได้: { $technical-details }
        [catalog-changed-retry] แคตตาล็อกเปลี่ยนขณะย้ายไฟล์ เก็บรายการไว้ ลองการกระทำถังขยะใหม่
        [catalog-remove-failed] ย้ายไฟล์ไปถังขยะแล้ว แต่ลบรายการแคตตาล็อกไม่สำเร็จ: { $technical-details }
        [same-file-as-companion] ต้นฉบับและไฟล์คู่เป็นไฟล์เดียวกัน
        [compare-companion-failed] เปรียบเทียบต้นฉบับและไฟล์คู่ไม่ได้: { $technical-details }
        [inspect-sidecars-failed] ตรวจสอบ sidecar สำหรับ { $problem-path } ไม่ได้: { $technical-details }
        [sidecar-cataloged-as-photo] Sidecar { $problem-path } ถูกจัดทำรายการเป็นภาพ { $problem-other } ด้วย
        [check-sidecar-cataloged-failed] ตรวจสอบว่า sidecar { $problem-path } ถูกจัดทำรายการหรือไม่ไม่ได้: { $technical-details }
        [check-sidecar-ownership-failed] ตรวจสอบความเป็นเจ้าของ sidecar สำหรับ { $problem-path } ไม่ได้: { $technical-details }
        [sidecar-shared] Sidecar { $problem-path } ถูกใช้โดย { $problem-other } ด้วย เลือกทุกภาพที่ใช้ร่วมกัน
        [file-shared] { $problem-path } ถูกใช้โดย { $problem-other } ด้วย (ID แคตตาล็อก { $problem-catalog-id }) เลือกสำเนาเสมือนและการอ้างอิงทุกตัวก่อนย้ายไปถังขยะ
        [not-regular-file] { $problem-path } ไม่ใช่ไฟล์ปกติ
        [file-missing] { $problem-path } หายไป
        [file-inaccessible] เข้าถึง { $problem-path } ไม่ได้: { $technical-details }
        [check-shared-failed] ตรวจสอบว่า { $problem-path } ถูกแชร์หรือไม่ไม่ได้: { $technical-details }
        [duplicate-path-in-plan] { $problem-path } มีเส้นทางมากกว่าหนึ่งในแผนการลบ ไม่ได้ย้ายไฟล์สำหรับหน่วยที่ได้รับผลกระทบ
        [same-file-check-failed] ตรวจสอบว่า { $problem-path } และ { $problem-other } เป็นไฟล์เดียวกันหรือไม่ไม่ได้: { $technical-details }; ไม่ได้ย้ายไฟล์สำหรับหน่วยที่ได้รับผลกระทบ
       *[raw] { $technical-details }
    }
}
library-trash-report-title = ⚠ การกระทำถังขยะต้องการความสนใจ
library-trash-report-text = ภาพที่ล้มเหลวยังคงอยู่ในคลังภาพ ไฟล์ที่ย้ายแล้วอยู่ในถังขยะของ OS และ Lumenark ไม่สามารถย้อนกลับได้
library-trash-failure = { $path }{ "\u000A" }รายละเอียดทางเทคนิค: { $problem-kind ->
    [refresh-failed] ย้ายไฟล์แล้ว แต่รีเฟรชคลังภาพไม่สำเร็จ: { $technical-details }
    [recheck-photo-failed] ตรวจสอบภาพอีกครั้งก่อนประมวลผลไม่ได้: { $technical-details }
    [changed-before-processing] แคตตาล็อกหรือไฟล์เปลี่ยนก่อนประมวลผล เก็บรายการไว้ ลองการกระทำถังขยะใหม่
    [catalog-changed-during-move] แคตตาล็อกเปลี่ยนขณะย้ายไฟล์ เก็บรายการไว้ ไม่ได้ย้ายไฟล์เพิ่มเติม
    [recheck-catalog-failed] ตรวจสอบแคตตาล็อกอีกครั้งขณะย้ายไฟล์ไม่ได้: { $technical-details } เก็บรายการไว้ ไม่ได้ย้ายไฟล์เพิ่มเติม
    [move-failed] ย้าย { $problem-path } ไปถังขยะไม่ได้: { $technical-details }
    [catalog-changed-retry] แคตตาล็อกเปลี่ยนขณะย้ายไฟล์ เก็บรายการไว้ ลองการกระทำถังขยะใหม่
    [catalog-remove-failed] ย้ายไฟล์ไปถังขยะแล้ว แต่ลบรายการแคตตาล็อกไม่สำเร็จ: { $technical-details }
    [same-file-as-companion] ต้นฉบับและไฟล์คู่เป็นไฟล์เดียวกัน
    [compare-companion-failed] เปรียบเทียบต้นฉบับและไฟล์คู่ไม่ได้: { $technical-details }
    [inspect-sidecars-failed] ตรวจสอบ sidecar สำหรับ { $problem-path } ไม่ได้: { $technical-details }
    [sidecar-cataloged-as-photo] Sidecar { $problem-path } ถูกจัดทำรายการเป็นภาพ { $problem-other } ด้วย
    [check-sidecar-cataloged-failed] ตรวจสอบว่า sidecar { $problem-path } ถูกจัดทำรายการหรือไม่ไม่ได้: { $technical-details }
    [check-sidecar-ownership-failed] ตรวจสอบความเป็นเจ้าของ sidecar สำหรับ { $problem-path } ไม่ได้: { $technical-details }
    [sidecar-shared] Sidecar { $problem-path } ถูกใช้โดย { $problem-other } ด้วย เลือกทุกภาพที่ใช้ร่วมกัน
    [file-shared] { $problem-path } ถูกใช้โดย { $problem-other } ด้วย (ID แคตตาล็อก { $problem-catalog-id }) เลือกสำเนาเสมือนและการอ้างอิงทุกตัวก่อนย้ายไปถังขยะ
    [not-regular-file] { $problem-path } ไม่ใช่ไฟล์ปกติ
    [file-missing] { $problem-path } หายไป
    [file-inaccessible] เข้าถึง { $problem-path } ไม่ได้: { $technical-details }
    [check-shared-failed] ตรวจสอบว่า { $problem-path } ถูกแชร์หรือไม่ไม่ได้: { $technical-details }
    [duplicate-path-in-plan] { $problem-path } มีเส้นทางมากกว่าหนึ่งในแผนการลบ ไม่ได้ย้ายไฟล์สำหรับหน่วยที่ได้รับผลกระทบ
    [same-file-check-failed] ตรวจสอบว่า { $problem-path } และ { $problem-other } เป็นไฟล์เดียวกันหรือไม่ไม่ได้: { $technical-details }; ไม่ได้ย้ายไฟล์สำหรับหน่วยที่ได้รับผลกระทบ
   *[raw] { $technical-details }
}{ $moved-kind ->
    [zero] { "" }
   *[nonzero] { "\u000A" }ย้ายไปถังขยะแล้ว:{ $moved }
}
library-trash-see-report = ดูรายงาน
trash-problem-text = รายละเอียดทางเทคนิค: { $problem-kind ->
    [refresh-failed] ย้ายไฟล์แล้ว แต่รีเฟรชคลังภาพไม่สำเร็จ: { $technical-details }
    [recheck-photo-failed] ตรวจสอบภาพอีกครั้งก่อนประมวลผลไม่ได้: { $technical-details }
    [changed-before-processing] แคตตาล็อกหรือไฟล์เปลี่ยนก่อนประมวลผล เก็บรายการไว้ ลองการกระทำถังขยะใหม่
    [catalog-changed-during-move] แคตตาล็อกเปลี่ยนขณะย้ายไฟล์ เก็บรายการไว้ ไม่ได้ย้ายไฟล์เพิ่มเติม
    [recheck-catalog-failed] ตรวจสอบแคตตาล็อกอีกครั้งขณะย้ายไฟล์ไม่ได้: { $technical-details } เก็บรายการไว้ ไม่ได้ย้ายไฟล์เพิ่มเติม
    [move-failed] ย้าย { $problem-path } ไปถังขยะไม่ได้: { $technical-details }
    [catalog-changed-retry] แคตตาล็อกเปลี่ยนขณะย้ายไฟล์ เก็บรายการไว้ ลองการกระทำถังขยะใหม่
    [catalog-remove-failed] ย้ายไฟล์ไปถังขยะแล้ว แต่ลบรายการแคตตาล็อกไม่สำเร็จ: { $technical-details }
    [same-file-as-companion] ต้นฉบับและไฟล์คู่เป็นไฟล์เดียวกัน
    [compare-companion-failed] เปรียบเทียบต้นฉบับและไฟล์คู่ไม่ได้: { $technical-details }
    [inspect-sidecars-failed] ตรวจสอบ sidecar สำหรับ { $problem-path } ไม่ได้: { $technical-details }
    [sidecar-cataloged-as-photo] Sidecar { $problem-path } ถูกจัดทำรายการเป็นภาพ { $problem-other } ด้วย
    [check-sidecar-cataloged-failed] ตรวจสอบว่า sidecar { $problem-path } ถูกจัดทำรายการหรือไม่ไม่ได้: { $technical-details }
    [check-sidecar-ownership-failed] ตรวจสอบความเป็นเจ้าของ sidecar สำหรับ { $problem-path } ไม่ได้: { $technical-details }
    [sidecar-shared] Sidecar { $problem-path } ถูกใช้โดย { $problem-other } ด้วย เลือกทุกภาพที่ใช้ร่วมกัน
    [file-shared] { $problem-path } ถูกใช้โดย { $problem-other } ด้วย (ID แคตตาล็อก { $problem-catalog-id }) เลือกสำเนาเสมือนและการอ้างอิงทุกตัวก่อนย้ายไปถังขยะ
    [not-regular-file] { $problem-path } ไม่ใช่ไฟล์ปกติ
    [file-missing] { $problem-path } หายไป
    [file-inaccessible] เข้าถึง { $problem-path } ไม่ได้: { $technical-details }
    [check-shared-failed] ตรวจสอบว่า { $problem-path } ถูกแชร์หรือไม่ไม่ได้: { $technical-details }
    [duplicate-path-in-plan] { $problem-path } มีเส้นทางมากกว่าหนึ่งในแผนการลบ ไม่ได้ย้ายไฟล์สำหรับหน่วยที่ได้รับผลกระทบ
    [same-file-check-failed] ตรวจสอบว่า { $problem-path } และ { $problem-other } เป็นไฟล์เดียวกันหรือไม่ไม่ได้: { $technical-details }; ไม่ได้ย้ายไฟล์สำหรับหน่วยที่ได้รับผลกระทบ
   *[raw] { $technical-details }
}

# Library sidecar writing and re-import.
library-save-sidecars = บันทึกการแก้ไขและเมทาดาทาลง sidecar
library-save-sidecars-hint = สร้างหรืออัปเดตไฟล์ XMP ข้างแต่ละภาพ แอปพลิเคชันอื่นสามารถอ่านการให้คะแนน คำสำคัญ ชื่อเรื่อง และอื่นๆ ได้ การแก้ไขรวมอยู่ด้วย แต่มีเพียง Lumenark ที่เข้าใจ
library-reimport-sidecars = นำเข้าเมทาดาทาจาก sidecar ซ้ำ…
library-error-find-sidecar-changes = ค้นหาการเปลี่ยนแปลงสำหรับ sidecar ไม่สำเร็จ: { $technical-details }
library-error-write-sidecars = เขียน sidecar ไม่สำเร็จ: { $technical-details }
library-status-sidecars-not-written = { $count } sidecar ไม่ได้เขียน ดูการตั้งค่า{ $details-kind ->
    [zero] { "" }
   *[nonzero] { ": " }{ $technical-details }
}
library-status-sidecars-unread = { $count } sidecar ที่มีเมทาดาทาอื่นไม่ได้เขียนทับ ดูการตั้งค่า
library-error-sidecars-save-edits = ไม่ได้บันทึก sidecar เพราะบันทึกการแก้ไขไม่สำเร็จ: { $technical-details }
library-status-saving-sidecars = กำลังบันทึก sidecar…
library-error-save-sidecars = บันทึก sidecar ไม่สำเร็จ: { $technical-details }
library-status-sidecars-saved = Sidecar: บันทึก { $saved } แล้ว{ $empty-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $empty } ไม่มีอะไรให้บันทึก
}{ $copies-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $copies } ไม่ได้บันทึก เพราะสำเนาเสมือนไม่มี sidecar
}{ $unread-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $unread } ที่มีเมทาดาทาอื่นไม่ได้เขียนทับ
}{ $failed-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $failed } ล้มเหลว
}{ $details-kind ->
    [zero] { "" }
   *[nonzero] { ": " }{ $technical-details }
}
library-overwrite-question = เขียนทับ sidecar ของ { $count } ภาพ?
library-overwrite-text = ไฟล์เหล่านี้มีการให้คะแนน คำสำคัญ ชื่อเรื่อง หรือการแก้ไขที่ไม่มีในคลังภาพ ค่ามาตรฐานเหล่านั้นอาจสูญหายหากคุณเขียนทับไฟล์ หากต้องการเก็บไว้ ให้ยกเลิกและนำเข้าเมทาดาทาก่อน การแก้ไขของแอปพลิเคชันอื่นจะอยู่ในไฟล์ คอมเมนต์ที่ไม่รู้จักหรือใหม่กว่ายังบล็อกการเขียนทับ นำเข้าซ้ำอย่างชัดเจนเพื่อรวมเธรด
action-overwrite = เขียนทับ
library-error-overwrite-sidecars = เขียนทับ sidecar ไม่สำเร็จ: { $technical-details }
library-overwrite-sidecars-question = เขียนทับ sidecar?
library-overwrite-sidecars-text = การให้คะแนน คำสำคัญ ชื่อเรื่อง และค่ามาตรฐานอื่นๆ ที่มีเฉพาะในไฟล์เหล่านี้อาจสูญหาย การแก้ไขของแอปพลิเคชันอื่นจะอยู่ในไฟล์ คอมเมนต์ที่ไม่รู้จักหรือใหม่กว่ายังบล็อกการเขียนทับและต้องนำเข้าซ้ำอย่างชัดเจนเพื่อรวมเธรด
library-reimport-question = นำเข้าเมทาดาทาจาก sidecar ซ้ำ?
library-reimport-text = เมทาดาทามาตรฐานในคลังภาพ เช่น การให้คะแนนและคำสำคัญ จะถูกแทนที่ด้วยค่าใน XMP sidecar ไม่สามารถเลิกทำได้ การแก้ไขจะถูกแทนที่เฉพาะเมื่อ Lumenark เขียน และจะอยู่ในประวัติ คอมเมนต์จะถูกรวมตาม ID และ revision ที่เสถียรแทนการแทนที่ ซองคอมเมนต์ที่อ่านไม่ได้จะถูกรายงานและไม่นำเข้าบางส่วน
action-reimport = นำเข้าซ้ำ
library-reimport-preview-question = นำเข้า { $count } ภาพซ้ำ?
library-reimport-preview-text = เมทาดาทามาตรฐานและกำหนดเองจะถูกแทนที่ด้วยการนำเข้าซ้ำนี้ คอมเมนต์จะถูกรวมตาม ID และ revision ที่เสถียร ดังนั้นรายการที่เป็นเอกลักษณ์ของฝ่ายใดฝ่ายหนึ่งจะคงอยู่ ซองที่อ่านไม่ได้จะถูกรายงานโดยไม่นำเข้ารายการบางส่วน ตรวจสอบการแมปการปรับแต่งจากภายนอกและปัญหาความเข้ากันได้ทั้งหมด การแมปจากภายนอกที่ยืนยันแล้วจะเปลี่ยนเฉพาะตัวควบคุมส่วนกลางที่เกี่ยวข้อง การแก้ไขการปรับแต่งที่ไม่เกี่ยวข้องและ XMP จากภายนอกจะถูกเก็บไว้
library-error-preview-reimport = ดูตัวอย่างการนำเข้าซ้ำไม่สำเร็จ: { $technical-details }
library-error-reimport = นำเข้าเมทาดาทาซ้ำไม่สำเร็จ: { $technical-details }
library-status-reimport = เมทาดาทา: นำเข้า { $replaced } ซ้ำแล้ว{ $without-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $without } ไม่มี sidecar
}{ $orphaned-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $orphaned } ไม่มีการแก้ไข ซึ่งเป็นของสำเนาที่ถูกลบ
}{ $developed-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $developed } การแมปการปรับแต่งจากภายนอก
}{ $comments-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $comments } ที่มีคอมเมนต์ไม่ได้นำเข้า
}{ $failed-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $failed } ล้มเหลว
}{ $details-kind ->
    [zero] { "" }
   *[nonzero] { ": " }{ $technical-details }
}
library-sidecar-native-graph = กราฟ Lumenark แบบเนทีฟมีความสำคัญกว่าการตั้งค่าจากภายนอก
library-sidecar-custom-metadata = เมทาดาทากำหนดเอง
library-sidecar-custom-metadata-issue = { $field }: { $kind ->
    [invalid-envelope] ซองเมทาดาทากำหนดเองไม่ถูกต้อง
    [unsupported-version] เวอร์ชันเมทาดาทากำหนดเองที่ไม่รองรับ
    [invalid-definition] คำจำกัดความฟิลด์กำหนดเองไม่ถูกต้อง
    [unsupported-definition] คำจำกัดความฟิลด์กำหนดเองที่ไม่รองรับ
    [definition-conflict] คำจำกัดความฟิลด์กำหนดเองที่ขัดแย้งกัน
    [duplicate-field] ฟิลด์กำหนดเองซ้ำ
   *[invalid-value] ค่าฟิลด์กำหนดเองไม่ถูกต้อง
}
library-sidecar-comments-not-imported = ไม่ได้นำเข้าคอมเมนต์: { $reason }
library-sidecar-assumed-process = สันนิษฐาน Process 2012
library-sidecar-unknown-process = ไม่ทราบ
library-sidecar-mapping-summary = { $source } — การแมป v{ $mapping-version }, กระบวนการ { $process } การแมปพารามิเตอร์ไม่ใช่การรับประกันความเหมือนของพิกเซล
library-sidecar-not-read = ไม่ได้อ่าน sidecar
library-sidecar-settings-text = เขียน XMP sidecar ข้างภาพ
library-sidecar-settings-hint = แอปพลิเคชันอื่นสามารถอ่านการให้คะแนน คำสำคัญ ชื่อเรื่อง และอื่นๆ ได้ การแก้ไขรวมอยู่ด้วย แต่มีเพียง Lumenark ที่เข้าใจ สิ่งนี้ยังสร้างไฟล์สำหรับภาพที่อยู่ในคลังภาพแล้วด้วย
library-sidecar-naming = ชื่อไฟล์ใหม่
library-sidecar-naming-with-extension = photo.cr3.xmp (darktable, digiKam)
library-sidecar-naming-without-extension = photo.xmp (Lightroom, Capture One)
library-sidecar-writing = กำลังเขียน sidecar…
library-sidecar-missing-photos = ไม่พบ { $count } ภาพ เชื่อมต่อไดรฟ์เพื่อเขียน sidecar
library-sidecar-not-written = ไม่ได้เขียน
library-sidecar-unread-title = มีเมทาดาทาที่ไม่มีในคลังภาพ
library-sidecar-unread-hint = หากต้องการเก็บไว้ เลือกภาพในคลังภาพและนำเข้าเมทาดาทาซ้ำ
action-try-again = ลองใหม่
library-sidecar-overwrite = เขียนทับ…

# Library gallery feedback.
library-feedback-new = ความคิดเห็นใหม่จากแกลเลอรี: { $count } ภาพ
library-error-feedback-ask = ขอความคิดเห็นของแกลเลอรีไม่สำเร็จ: { $technical-details }
library-error-feedback-store = จัดเก็บการเปลี่ยนแปลงไม่สำเร็จ: { $technical-details }
library-status-feedback-hidden = ผู้เยี่ยมชมไม่เห็นอีกต่อไป
library-status-feedback-shown = ผู้เยี่ยมชมเห็นอีกครั้ง
library-error-feedback-change-visible = เปลี่ยนสิ่งที่ผู้เยี่ยมชมเห็นไม่สำเร็จ: { $technical-details }
library-error-feedback-change-visible-not-found = เปลี่ยนสิ่งที่ผู้เยี่ยมชมเห็นไม่สำเร็จ: Hub ทำสิ่งนี้ไม่ได้: Hub ไม่รู้จัก
library-status-feedback-one-new = หนึ่งคอมเมนต์หรือการให้คะแนนใหม่ในแกลเลอรีของคุณ
library-status-feedback-new = { $count } คอมเมนต์หรือการให้คะแนนใหม่ในแกลเลอรีของคุณ
library-error-feedback-store-gallery = จัดเก็บความคิดเห็นของแกลเลอรีไม่สำเร็จ: { $technical-details }
library-error-feedback-read = อ่านความคิดเห็นของแกลเลอรีไม่สำเร็จ: { $technical-details }
library-error-feedback-store-seen = จัดเก็บสิ่งที่คุณเห็นไม่สำเร็จ: { $technical-details }
library-status-feedback-busy = Lumenark กำลังถาม Hub ลองใหม่สักครู่
library-status-feedback-connect-hub = เชื่อมต่อกับ Hub ก่อน ในการตั้งค่าที่หน้า การทำงานร่วมกัน
library-feedback-from-galleries = จากแกลเลอรี
library-feedback-average = ★ { $average } จาก { $count } ผู้เยี่ยมชม
action-use = ใช้
library-feedback-use-hint = ให้ภาพเหมือนกันด้วยตัวคุณเอง
library-feedback-used-hint = ภาพมีเหมือนกันจากคุณแล้ว
library-feedback-visitor = ผู้เยี่ยมชม
library-feedback-author-hint = "{ $author }", ผู้เยี่ยมชมแกลเลอรี "{ $gallery }", { $time }
library-feedback-new-badge = ใหม่
library-feedback-gallery = แกลเลอรี "{ $gallery }"
library-feedback-hidden = ซ่อนแล้ว
action-show-again = แสดงอีกครั้ง
library-feedback-show-again-hint = ผู้เยี่ยมชมทั้งหมดของแกลเลอรีเห็นอีกครั้ง
action-hide = ซ่อน
library-feedback-hide-hint = ไม่มีผู้เยี่ยมชมของแกลเลอรีเห็นอีกต่อไป

# Library shared projects.
library-status-shared-no-access = คุณไม่มีสิทธิ์เข้าถึง "{ $name }" อีกต่อไป จะอยู่บนคอมพิวเตอร์นี้จนกว่าคุณจะลบ
library-status-received-changes = ได้รับการเปลี่ยนแปลงของ { $count } ภาพใน "{ $name }"
library-status-removed-for-everyone = มีคนลบ { $count } ภาพสำหรับทุกคน ไฟล์อยู่ในถังขยะ
library-error-read-shared-projects = อ่านโปรเจกต์ที่แชร์ไม่สำเร็จ: { $technical-details }
library-error-shared-not-synced = โปรเจกต์ที่แชร์ไม่ได้ซิงค์: { $technical-details }
library-shared-removed-by = { $by } ลบภาพนี้ออกจากโปรเจกต์ที่แชร์
library-shared-removed-note = ยังอยู่บนคอมพิวเตอร์นี้ สิ่งที่คุณทำกับภาพจะไม่ถูกส่งไปยังผู้อื่น
library-shared-removed-hint = การแก้ไข การให้คะแนน และคำอธิบายที่แชร์ถูกรีเซ็ตแล้ว
library-shared-bring-back = นำการแก้ไขกลับมา
library-shared-remove-here = เอาออกที่นี่ด้วย…
library-shared-newer-edits = มีคนแก้ไขภาพนี้ด้วยเวอร์ชันที่ใหม่กว่าของ Lumenark อัปเดต Lumenark เพื่อดู จนกว่าจะถึงตอนนั้น การแก้ไขของคุณจะอยู่บนคอมพิวเตอร์นี้
library-error-bring-edits-back = นำการแก้ไขกลับมาไม่สำเร็จ: { $technical-details }
library-status-edits-back = การแก้ไขกลับมาแล้ว คุณสามารถเลิกทำได้ในประวัติ
library-shared-limits-view = คุณดูภาพนี้ในโปรเจกต์ที่แชร์ได้เท่านั้น หากต้องการแก้ไข สร้างสำเนาเสมือน ซึ่งผู้อื่นไม่เห็น หรือขอสิทธิ์จากเจ้าของโปรเจกต์
library-shared-limits-comment = คุณคอมเมนต์ภาพนี้ในโปรเจกต์ที่แชร์และให้คะแนนได้ หากต้องการแก้ไข สร้างสำเนาเสมือน ซึ่งผู้อื่นไม่เห็น หรือขอสิทธิ์จากเจ้าของโปรเจกต์
library-note-for-others-delete =  ผู้อื่นที่มีโปรเจกต์ที่แชร์จะได้รับแจ้ง และไฟล์ที่พวกเขาได้รับจะไปยังถังขยะ
library-note-for-others-keep =  ผู้อื่นที่มีโปรเจกต์ที่แชร์จะได้รับแจ้ง และไฟล์ของพวกเขาจะคงอยู่ด้วย
library-error-retry-sync = ลองใหม่ไม่สำเร็จ: { $technical-details }
library-sign-synced = แชร์แล้ว ซิงค์แล้ว
library-sign-busy = แชร์แล้ว กำลังซิงค์
library-sign-off = แชร์แล้ว ออฟไลน์
library-sign-attention = แชร์แล้ว ต้องการความสนใจ
library-sign-ended = คุณไม่มีสิทธิ์เข้าถึงโปรเจกต์นี้อีกต่อไป จะอยู่บนคอมพิวเตอร์นี้จนกว่าคุณจะลบ
library-sign-conflict-one = คุณและคนอื่นเปลี่ยนค่าเดียวกัน คลิกเพื่อตัดสินใจ
library-sign-conflicts = คุณและผู้อื่นเปลี่ยน { $count } ค่าเดียวกัน คลิกเพื่อตัดสินใจ
library-sign-refused = { $count ->
    [one] Hub ไม่ยอมรับการเปลี่ยนแปลงหนึ่งรายการ
   *[other] Hub ไม่ยอมรับ { $count } การเปลี่ยนแปลง
}
library-sign-too-new = มีคนแก้ไขภาพด้วยเวอร์ชันที่ใหม่กว่าของ Lumenark อัปเดตเพื่อดู
library-sign-hub-off = Lumenark Hub ปิดอยู่ หรือโปรเจกต์นี้อยู่บนอีก Hub หนึ่ง{ $waiting-kind ->
    [zero] { "" }
    [one] { ". ภาพหรือโฟลเดอร์หนึ่งรอถูกส่ง" }
   *[many] { ". " }{ $waiting } ภาพหรือโฟลเดอร์รอถูกส่ง
}
library-sign-problem = { $problem }{ $waiting-kind ->
    [zero] { "" }
    [one] { ". ภาพหรือโฟลเดอร์หนึ่งรอถูกส่ง" }
   *[many] { ". " }{ $waiting } ภาพหรือโฟลเดอร์รอถูกส่ง
}
library-sign-trash-problem = มีคนลบภาพสำหรับทุกคน แต่ { $problem-kind ->
    [refresh-failed] ย้ายไฟล์แล้ว แต่รีเฟรชคลังภาพไม่สำเร็จ: { $technical-details }
    [recheck-photo-failed] ตรวจสอบภาพอีกครั้งก่อนประมวลผลไม่ได้: { $technical-details }
    [changed-before-processing] แคตตาล็อกหรือไฟล์เปลี่ยนก่อนประมวลผล เก็บรายการไว้ ลองการกระทำถังขยะใหม่
    [catalog-changed-during-move] แคตตาล็อกเปลี่ยนขณะย้ายไฟล์ เก็บรายการไว้ ไม่ได้ย้ายไฟล์เพิ่มเติม
    [recheck-catalog-failed] ตรวจสอบแคตตาล็อกอีกครั้งขณะย้ายไฟล์ไม่ได้: { $technical-details } เก็บรายการไว้ ไม่ได้ย้ายไฟล์เพิ่มเติม
    [move-failed] ย้าย { $problem-path } ไปถังขยะไม่ได้: { $technical-details }
    [catalog-changed-retry] แคตตาล็อกเปลี่ยนขณะย้ายไฟล์ เก็บรายการไว้ ลองการกระทำถังขยะใหม่
    [catalog-remove-failed] ย้ายไฟล์ไปถังขยะแล้ว แต่ลบรายการแคตตาล็อกไม่สำเร็จ: { $technical-details }
    [same-file-as-companion] ต้นฉบับและไฟล์คู่เป็นไฟล์เดียวกัน
    [compare-companion-failed] เปรียบเทียบต้นฉบับและไฟล์คู่ไม่ได้: { $technical-details }
    [inspect-sidecars-failed] ตรวจสอบ sidecar สำหรับ { $problem-path } ไม่ได้: { $technical-details }
    [sidecar-cataloged-as-photo] Sidecar { $problem-path } ถูกจัดทำรายการเป็นภาพ { $problem-other } ด้วย
    [check-sidecar-cataloged-failed] ตรวจสอบว่า sidecar { $problem-path } ถูกจัดทำรายการหรือไม่ไม่ได้: { $technical-details }
    [check-sidecar-ownership-failed] ตรวจสอบความเป็นเจ้าของ sidecar สำหรับ { $problem-path } ไม่ได้: { $technical-details }
    [sidecar-shared] Sidecar { $problem-path } ถูกใช้โดย { $problem-other } ด้วย เลือกทุกภาพที่ใช้ร่วมกัน
    [file-shared] { $problem-path } ถูกใช้โดย { $problem-other } ด้วย (ID แคตตาล็อก { $problem-catalog-id }) เลือกสำเนาเสมือนและการอ้างอิงทุกตัวก่อนย้ายไปถังขยะ
    [not-regular-file] { $problem-path } ไม่ใช่ไฟล์ปกติ
    [file-missing] { $problem-path } หายไป
    [file-inaccessible] เข้าถึง { $problem-path } ไม่ได้: { $technical-details }
    [check-shared-failed] ตรวจสอบว่า { $problem-path } ถูกแชร์หรือไม่ไม่ได้: { $technical-details }
    [duplicate-path-in-plan] { $problem-path } มีเส้นทางมากกว่าหนึ่งในแผนการลบ ไม่ได้ย้ายไฟล์สำหรับหน่วยที่ได้รับผลกระทบ
    [same-file-check-failed] ตรวจสอบว่า { $problem-path } และ { $problem-other } เป็นไฟล์เดียวกันหรือไม่ไม่ได้: { $technical-details }; ไม่ได้ย้ายไฟล์สำหรับหน่วยที่ได้รับผลกระทบ
   *[raw] { $technical-details }
}
library-sign-waiting-files = แชร์แล้ว กำลังรอไฟล์ของ { $count } ภาพจากคอมพิวเตอร์เครื่องอื่น
library-sign-synced-time = แชร์แล้ว ทุกอย่างซิงค์แล้ว{ $time-kind ->
    [zero] { "" }
   *[nonzero] { ", ล่าสุดเมื่อ " }{ $time }
}
library-sign-syncing = แชร์แล้ว กำลังซิงค์{ $waiting-kind ->
    [zero] { "" }
    [one] { ". ภาพหรือโฟลเดอร์หนึ่งรอถูกส่ง" }
   *[many] { ". " }{ $waiting } ภาพหรือโฟลเดอร์รอถูกส่ง
}

# Library awaited-photo previews.
library-awaited-video-short = ไม่มีบนคอมพิวเตอร์นี้
library-awaited-video-long = วิดีโอนี้อยู่บนคอมพิวเตอร์เครื่องอื่น แชร์เฉพาะภาพตัวอย่างของภาพในโปรเจกต์นี้
library-awaited-no-file-short = ไฟล์ยังไม่มาที่นี่
library-awaited-no-file-long = ไฟล์อยู่บนคอมพิวเตอร์เครื่องอื่น จะมาถึงเมื่อ Lumenark เปิดอยู่ที่นั่น
library-awaited-outdated-short = กำลังรอภาพตัวอย่างใหม่
library-awaited-outdated-long = มีคนแก้ไขภาพนี้หลังจากสร้างภาพตัวอย่าง ภาพใหม่จะมาถึงเมื่อ Lumenark เปิดบนคอมพิวเตอร์ที่มีต้นฉบับ
library-awaited-preview-short = ภาพตัวอย่าง
library-awaited-preview-original-long = ต้นฉบับกำลังมา คุณแก้ไขภาพได้เมื่อมาถึง
library-awaited-preview-only-long = แชร์เฉพาะภาพตัวอย่างในโปรเจกต์นี้ คุณให้คะแนนและอธิบายภาพได้ แต่แก้ไขไม่ได้

# Library shared-projects window.
library-rights-name = { $rights ->
    [owner] ของคุณ
    [edit] คุณแก้ไขได้
    [comment-and-rate] คุณคอมเมนต์และให้คะแนนได้
   *[view] คุณดูได้
}
library-connect-hub = เชื่อมต่อกับ Hub ก่อน ในการตั้งค่าที่หน้า การทำงานร่วมกัน
library-connect-hub-page = เชื่อมต่อกับ Hub ก่อน ในการตั้งค่าที่หน้า การทำงานร่วมกัน
library-shared-projects-title = โปรเจกต์ที่แชร์
library-shared-on-this-computer = บนคอมพิวเตอร์นี้
library-shared-none-can-share = ไม่มี หากต้องการแชร์โปรเจกต์ เลือก "แชร์…" ในเมนู
library-shared-none-cannot-share = ไม่มี หากต้องการเข้าร่วมโปรเจกต์ ป้อนรหัสคำเชิญ
library-waiting-for-hub = กำลังรอ Hub…
library-shared-too-large = { $count } ภาพส่งไม่ได้ เพราะ Hub ไม่รับไฟล์ขนาดนี้
library-shared-show-photos = แสดงภาพ
library-shared-decide = ตัดสินใจ…
library-shared-delete-received = ลบไฟล์ที่ได้รับ…
library-shared-keep-normal = เก็บเป็นโปรเจกต์ปกติ…
library-shared-keep-only-here = เก็บเฉพาะที่นี่
library-shared-keep-only-here-hint = ไม่ส่งการเปลี่ยนแปลงที่ Hub ไม่ยอมรับ ผู้อื่นไม่เห็น
library-shared-only-in-hub = เฉพาะใน Hub
library-shared-none-other = ไม่มี โปรเจกต์ที่คุณแชร์หรือเข้าร่วมบนคอมพิวเตอร์เครื่องอื่นจะปรากฏที่นี่
library-shared-add-to-computer = เพิ่มลงในคอมพิวเตอร์นี้
library-shared-join-with-code = เข้าร่วมด้วยรหัส
library-shared-code-hint = รหัสคำเชิญ
library-shared-join = เข้าร่วม
library-share-question = แชร์ "{ $name }"?
library-share-question-text = { $count } ภาพ พร้อมการแก้ไข การให้คะแนน คำสำคัญ คำอธิบาย ตำแหน่ง และคอมเมนต์ จะถูกส่งไปยัง { $server } และการเปลี่ยนแปลงในภายหลังด้วย ผู้ที่เรียกใช้ Hub นี้สามารถเห็นได้
library-share-send-originals = ส่งไฟล์ต้นฉบับ
library-share-originals-hint = ผู้อื่นแก้ไขภาพได้ และเห็นการแก้ไขทั้งหมดทันที
library-share-previews-hint = ผู้อื่นได้เฉพาะภาพที่เล็กลง ซึ่งให้คะแนนและอธิบายได้
library-share-files-hint = ไฟล์ถูกส่งขณะ Lumenark เปิดบนคอมพิวเตอร์นี้
action-share = แชร์
library-stop-sharing-question = หยุดแชร์?
library-stop-sharing-text = จะกลายเป็นโปรเจกต์ปกติบนคอมพิวเตอร์นี้ พร้อมภาพและการแก้ไขทั้งหมด การเปลี่ยนแปลงที่ยังไม่ได้ส่งจะอยู่ที่นี่เท่านั้น{ $without-kind ->
    [zero] { "" }
   *[nonzero] { "\u000A\u000A" }ต้นฉบับของ { $without } ภาพไม่มีบนคอมพิวเตอร์นี้ จะไม่มาถึงอีกต่อไป และจะไม่มีภาพตัวอย่างหลังจากนี้
}
library-stop-sharing-accept = หยุดแชร์
library-stop-for-everybody = สำหรับทุกคน
library-stop-for-everybody-hint = ผู้อื่นเก็บสิ่งที่มีไว้ แต่ไม่ได้รับการเปลี่ยนแปลงอีก
library-leave-question = ออกจากโปรเจกต์?
library-leave-text = คุณจะไม่ได้รับการเปลี่ยนแปลงอีก บนคอมพิวเตอร์ใดๆ ของคุณ เจ้าของเชิญคุณอีกได้ การเปลี่ยนแปลงของคุณที่ยังไม่ได้ส่งจะอยู่ที่นี่เท่านั้น
action-leave = ออก
library-leave-delete-received = ลบสิ่งที่ฉันได้รับ
library-leave-delete-hint = ไฟล์ของผู้อื่นจะไปถังขยะ และภาพของพวกเขากับการแก้ไขของคุณจะถูกลบออกจากคลังภาพ ไม่สามารถเลิกทำใน Lumenark ได้ ภาพที่คุณเพิ่มจะคงอยู่
library-leave-keep-hint = จะกลายเป็นโปรเจกต์ปกติบนคอมพิวเตอร์นี้ พร้อมภาพและการแก้ไขทั้งหมด
library-delete-received-question = ลบไฟล์ที่ได้รับ?
library-delete-received-text = ไฟล์ของ { $count } ภาพจากผู้อื่นจะไปถังขยะ ภาพและการแก้ไขของคุณจะถูกลบออกจากคลังภาพ ไม่สามารถเลิกทำใน Lumenark ได้ ภาพที่คุณเพิ่มจะคงอยู่
library-keep-normal-question = เก็บเป็นโปรเจกต์ปกติ?
library-keep-normal-text = ภาพและการแก้ไขทั้งหมดคงอยู่ ไม่เชื่อมต่อกับโปรเจกต์ที่แชร์อีกต่อไป
action-keep = เก็บ
library-status-project-shared = "{ $name }" ถูกแชร์แล้ว
library-error-share-project = แชร์โปรเจกต์ไม่สำเร็จ: { $technical-details }
library-status-project-not-shared = โปรเจกต์ไม่ได้แชร์บนคอมพิวเตอร์นี้อีกต่อไป
library-error-stop-sharing = หยุดแชร์ไม่สำเร็จ: { $technical-details }
library-status-project-already-here = โปรเจกต์นี้อยู่บนคอมพิวเตอร์นี้แล้ว
library-status-receiving-project = กำลังรับ "{ $name }"
library-error-add-project = เพิ่มโปรเจกต์ไม่สำเร็จ: { $technical-details }
library-error-leave-project = ออกจากโปรเจกต์ไม่สำเร็จ: { $technical-details }
library-status-moving-received-files = กำลังย้ายไฟล์ที่ได้รับไปถังขยะ…
library-error-delete-received-files = ลบไฟล์ที่ได้รับไม่สำเร็จ: { $technical-details }
library-error-received-not-deleted = { $count } ภาพลบไม่ได้และอยู่ในคลังภาพ: { $problem-kind ->
    [refresh-failed] ย้ายไฟล์แล้ว แต่รีเฟรชคลังภาพไม่สำเร็จ: { $technical-details }
    [recheck-photo-failed] ตรวจสอบภาพอีกครั้งก่อนประมวลผลไม่ได้: { $technical-details }
    [changed-before-processing] แคตตาล็อกหรือไฟล์เปลี่ยนก่อนประมวลผล เก็บรายการไว้ ลองการกระทำถังขยะใหม่
    [catalog-changed-during-move] แคตตาล็อกเปลี่ยนขณะย้ายไฟล์ เก็บรายการไว้ ไม่ได้ย้ายไฟล์เพิ่มเติม
    [recheck-catalog-failed] ตรวจสอบแคตตาล็อกอีกครั้งขณะย้ายไฟล์ไม่ได้: { $technical-details } เก็บรายการไว้ ไม่ได้ย้ายไฟล์เพิ่มเติม
    [move-failed] ย้าย { $problem-path } ไปถังขยะไม่ได้: { $technical-details }
    [catalog-changed-retry] แคตตาล็อกเปลี่ยนขณะย้ายไฟล์ เก็บรายการไว้ ลองการกระทำถังขยะใหม่
    [catalog-remove-failed] ย้ายไฟล์ไปถังขยะแล้ว แต่ลบรายการแคตตาล็อกไม่สำเร็จ: { $technical-details }
    [same-file-as-companion] ต้นฉบับและไฟล์คู่เป็นไฟล์เดียวกัน
    [compare-companion-failed] เปรียบเทียบต้นฉบับและไฟล์คู่ไม่ได้: { $technical-details }
    [inspect-sidecars-failed] ตรวจสอบ sidecar สำหรับ { $problem-path } ไม่ได้: { $technical-details }
    [sidecar-cataloged-as-photo] Sidecar { $problem-path } ถูกจัดทำรายการเป็นภาพ { $problem-other } ด้วย
    [check-sidecar-cataloged-failed] ตรวจสอบว่า sidecar { $problem-path } ถูกจัดทำรายการหรือไม่ไม่ได้: { $technical-details }
    [check-sidecar-ownership-failed] ตรวจสอบความเป็นเจ้าของ sidecar สำหรับ { $problem-path } ไม่ได้: { $technical-details }
    [sidecar-shared] Sidecar { $problem-path } ถูกใช้โดย { $problem-other } ด้วย เลือกทุกภาพที่ใช้ร่วมกัน
    [file-shared] { $problem-path } ถูกใช้โดย { $problem-other } ด้วย (ID แคตตาล็อก { $problem-catalog-id }) เลือกสำเนาเสมือนและการอ้างอิงทุกตัวก่อนย้ายไปถังขยะ
    [not-regular-file] { $problem-path } ไม่ใช่ไฟล์ปกติ
    [file-missing] { $problem-path } หายไป
    [file-inaccessible] เข้าถึง { $problem-path } ไม่ได้: { $technical-details }
    [check-shared-failed] ตรวจสอบว่า { $problem-path } ถูกแชร์หรือไม่ไม่ได้: { $technical-details }
    [duplicate-path-in-plan] { $problem-path } มีเส้นทางมากกว่าหนึ่งในแผนการลบ ไม่ได้ย้ายไฟล์สำหรับหน่วยที่ได้รับผลกระทบ
    [same-file-check-failed] ตรวจสอบว่า { $problem-path } และ { $problem-other } เป็นไฟล์เดียวกันหรือไม่ไม่ได้: { $technical-details }; ไม่ได้ย้ายไฟล์สำหรับหน่วยที่ได้รับผลกระทบ
   *[raw] { $technical-details }
}
library-status-removed-others = ลบ { $count } ภาพของผู้อื่นออกจากคอมพิวเตอร์นี้แล้ว
library-status-changes-stay-here = การเปลี่ยนแปลงเหล่านี้อยู่บนคอมพิวเตอร์นี้เท่านั้น
library-error-keep-changes = เก็บการเปลี่ยนแปลงไม่สำเร็จ: { $technical-details }
library-error-store-project-settings = จัดเก็บการตั้งค่าของโปรเจกต์ไม่สำเร็จ: { $technical-details }
library-member-rights = { $rights ->
    [view] ดู
    [comment-and-rate] คอมเมนต์และให้คะแนน
    [edit] แก้ไข
   *[owner] เจ้าของ
}
library-member-rights-hint = { $rights ->
    [view] พวกเขาเห็นภาพพร้อมการแก้ไขทั้งหมด และได้รับไฟล์
    [comment-and-rate] พวกเขายังเขียนคอมเมนต์ ให้ดาว และตั้งป้ายสีได้
   *[edit] พวกเขาเปลี่ยนทุกอย่างได้ และยังเพิ่มและลบภาพได้
}
library-members-owner-only = เฉพาะเจ้าของโปรเจกต์เท่านั้นที่เชิญและลบคนได้
library-members-delete-files = ลบไฟล์สำหรับทุกคน
library-members-delete-files-hint = หากมีคนลบภาพออกจากโปรเจกต์ ไฟล์ที่ผู้อื่นได้รับจะไปถังขยะ ไฟล์ที่พวกเขาเพิ่มเองจะคงอยู่เสมอ และภาพที่มีการเปลี่ยนแปลงที่ยังไม่ได้ส่งก็เช่นกัน หากไม่มีค่านี้ ไฟล์ที่ได้รับจะไม่ถูกลบเลย
library-members-header = สมาชิก
action-refresh = รีเฟรช
library-members-nobody = ไม่มีคนอื่นมีสิทธิ์เข้าถึง
library-members-since = ตั้งแต่ { $date }
library-members-remove = ลบ…
library-members-invite = เชิญบางคน
library-members-no-permissions = เวอร์ชันนี้ของ Hub ไม่มีสิทธิ์ ดังนั้นทุกคนที่คุณเชิญเปลี่ยนทุกอย่างได้ อัปเดต Hub เพื่อเลือกสิ่งที่พวกเขาทำได้
library-members-they-can = พวกเขาทำได้
library-members-create-code = สร้างรหัส
library-members-invitation-text = สำหรับคนหนึ่งคน ด้วยสิทธิ์ "{ $rights }" ใช้ได้ต่ออีก { $minutes } นาที
library-members-invitation-hint = พวกเขายังต้องการที่อยู่ของ Hub ป้อนทั้งสองในการตั้งค่าที่หน้า การทำงานร่วมกัน หรือเฉพาะรหัสใน "โปรเจกต์ที่แชร์" หากใช้ Hub นี้อยู่แล้ว
library-members-title = คนใน "{ $name }"
library-members-remove-question = ลบ { $name } ออกจากโปรเจกต์?
library-members-remove-text = พวกเขาจะไม่ได้รับการเปลี่ยนแปลงอีก บนคอมพิวเตอร์ใดๆ ของพวกเขา ไฟล์และการแก้ไขที่ได้รับแล้วจะอยู่กับพวกเขา และไม่มีใครเอาคืนได้
library-conflict-field = { $field ->
    [edits] การแก้ไข
    [rating] การให้คะแนน
    [color] ป้ายสี
    [flag] ธง
    [title] ชื่อเรื่อง
    [caption] คำบรรยาย
    [creator] ผู้สร้าง
    [copyright] ลิขสิทธิ์
    [location] ตำแหน่ง
    [capture-time] เวลาถ่าย
    [custom] ฟิลด์กำหนดเอง
    [name] ชื่อ
   *[value] ค่า
}
library-conflict-value-none = ไม่มี
library-conflict-value-rating = { $value } จาก 5 ดาว
library-conflict-value-rejected = ปฏิเสธแล้ว
library-conflict-value-picked = เลือกแล้ว
library-conflict-value-removed = ลบแล้ว
library-conflicts-title = เปลี่ยนโดยคุณและผู้อื่น
library-conflicts-text = คุณและคนอื่นเปลี่ยนค่าเหล่านี้ในเวลาเดียวกัน ภาพของคุณเก็บค่าของคุณจนกว่าคุณจะตัดสินใจ และผู้อื่นเก็บค่าของพวกเขา
library-conflicts-keep-mine = เก็บทั้งหมดของฉัน…
library-conflicts-use-theirs = ใช้ทั้งหมดของพวกเขา…
library-conflicts-field-of = { $field } ของ { $name }
library-conflicts-you = คุณ
library-conflicts-keep-mine-button = เก็บของฉัน
library-conflicts-use-theirs-button = ใช้ของพวกเขา
library-conflicts-use-all-question = ใช้ { $count } ค่าของผู้อื่น?
library-conflicts-keep-all-question = เก็บ { $count } ค่าของคุณ?
library-conflicts-use-all-text = ของคุณจะถูกแทนที่ การแก้ไขของคุณอยู่ในประวัติของภาพ แต่การให้คะแนน ป้ายกำกับ และคำอธิบายของคุณนำกลับมาไม่ได้
library-conflicts-keep-all-text = พวกเขาแทนที่ของผู้อื่นบนคอมพิวเตอร์ทั้งหมด การแก้ไขอยู่ในประวัติของภาพ
library-conflicts-use-for-all = ใช้สำหรับทั้งหมด
library-error-read-conflicts = อ่านสิ่งที่คุณต้องตัดสินใจไม่สำเร็จ: { $technical-details }
library-error-store-decision = จัดเก็บการตัดสินใจของคุณไม่สำเร็จ: { $technical-details }

# Import progress, reports, views, and history.
import-summary = { $state ->
    [pending] ยังไม่เริ่มนำเข้า
    [running] กำลังนำเข้า
    [interrupted] การนำเข้าถูกขัดจังหวะ
    [failed] การนำเข้าล้มเหลว
    [cancelled] หยุดนำเข้าแล้ว
   *[completed] นำเข้าเสร็จแล้ว
}: เพิ่ม { $added } แล้ว{ $combined-kind ->
    [zero] { "" }
   *[nonzero] { ", " }รวม { $combined } JPEG กับ RAW
}{ $duplicates-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $duplicates } อยู่ในคลังภาพแล้ว
}{ $found-again-kind ->
    [zero] { "" }
   *[nonzero] { ", " }พบ { $found-again } อีกครั้ง
}{ $replaced-kind ->
    [zero] { "" }
   *[nonzero] { ", " }แทนที่ { $replaced }
}{ $with-sidecar-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $with-sidecar } พร้อม XMP sidecar
}{ $unsupported-kind ->
    [zero] { "" }
   *[nonzero] { ", " }ข้าม { $unsupported } ในรูปแบบอื่น
}{ $failed-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $failed } ล้มเหลว
}{ $not-removed-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $not-removed } ไม่ได้ลบจากต้นทาง
}{ $developed-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $developed } พร้อมการแมปการปรับแต่งจากภายนอก
}{ $left-kind ->
    [zero] { "" }
   *[nonzero] { ", " }เหลือ { $left }
}
import-report-title = รายงานการนำเข้า
import-report-not-imported = ไม่ได้นำเข้า
import-report-not-removed = นำเข้าแล้ว แต่ยังอยู่บนกล้องหรือการ์ด
import-report-failed-sidecars = นำเข้าโดยไม่มี XMP sidecar
import-report-comment-issues = นำเข้าโดยไม่มีคอมเมนต์ (เก็บเมทาดาทามาตรฐานไว้)
import-report-foreign-edits-title = พบการแก้ไขของแอปพลิเคชันอื่น
import-report-foreign-edits-description = ฟิลด์ส่วนกลางที่รองรับจะถูกนำเข้าเมื่อเป็นไปได้ XMP จากภายนอกอยู่ในไฟล์
import-report-foreign-edit-count = { $name }: { $count } ภาพ
import-report-develop-title = ความเข้ากันได้การปรับแต่งจากภายนอก
import-report-develop-summary = { $image } — { $source } (การแมป v{ $mapping-version }, กระบวนการ { $process-kind ->
    [version] { $process }
    [assumed-2012] สันนิษฐาน Process 2012
   *[unknown] ไม่ทราบ
})
import-report-develop-counts = แมป { $mapped } แล้ว, เปลี่ยน { $changed } แล้ว; { $applied ->
    [applied] ใช้แล้ว
   *[not-applied] ไม่ได้ใช้
}
status-importing-photos = กำลังนำเข้าภาพ…
status-import-stopping = กำลังหยุด…
import-action-stop = หยุดนำเข้า
import-stop-question = หยุดการนำเข้านี้?
import-stop-text = { $done } จาก { $total } ไฟล์เสร็จแล้ว ภาพที่นำเข้าแล้วอยู่ในคลังภาพ และคุณทำต่อกับภาพอื่นได้ในภายหลัง การนำเข้าจะดำเนินต่อไปจนกว่าคุณจะตัดสินใจ
import-stop-decline = นำเข้าต่อ
import-progress = { $done } จาก { $total }
import-job-problem = { $state ->
    [pending] ยังไม่เริ่มนำเข้า
    [running] กำลังนำเข้า
    [interrupted] การนำเข้าถูกขัดจังหวะ
    [failed] การนำเข้าล้มเหลว
    [cancelled] หยุดนำเข้าแล้ว
   *[completed] นำเข้าเสร็จแล้ว
}: { $technical-details }
error-import-not-finished = การนำเข้าไม่เสร็จ: { $technical-details }
error-import-history-read = อ่านการนำเข้าล่าสุดไม่สำเร็จ: { $technical-details }
error-import-history = อัปเดตประวัติการนำเข้าไม่สำเร็จ: { $technical-details }
import-interrupted = การนำเข้าถูกขัดจังหวะ
import-left-to-import = เหลือ { $count } ภาพให้ นำเข้า
import-action-show = แสดง
import-action-continue = ทำต่อ
import-action-continue-import = นำเข้าต่อ
import-continue-hint = นำเข้าส่วนที่เหลือด้วยตัวเลือกเดิม
import-interrupted-count = { $count } การนำเข้าถูกขัดจังหวะ
import-history-title = ประวัติการนำเข้า
import-history-preserved = ภาพอยู่ในคลังภาพหากคุณลบการนำเข้าออกจากรายการนี้
import-history-empty = ยังไม่มีการนำเข้า
import-history-running = กำลังนำเข้าตอนนี้ แถบสถานะแสดงความคืบหน้า
import-history-unreadable = สิ่งเหล่านี้อ่านไม่ได้
import-action-retry-failed = ลองไฟล์ที่ล้มเหลวอีกครั้ง
import-retry-hint = นำเข้าไฟล์ที่ล้มเหลวอีกครั้ง เช่น หลังจากคุณทำพื้นที่ว่างบนดิสก์
import-action-show-report = แสดงรายงาน
import-report-hint = แสดงรายการไฟล์ที่มีปัญหา
import-action-remove = ลบ
import-remove-hint = ลืมการนำเข้านี้ ภาพอยู่ในคลังภาพ
import-wait-finished = รอจนกว่าการนำเข้าปัจจุบันจะเสร็จ
import-none = ไม่มี
import-button = นำเข้า { $files-kind ->
    [photos] { $photos } ภาพ
    [videos] { $videos } วิดีโอ
   *[both] { $photos } ภาพ และ { $videos } วิดีโอ
}{ $skipped-kind ->
    [zero] { "" }
   *[nonzero] { ", " }ข้าม { $skipped }
}
import-folder-in-library = โฟลเดอร์ในคลังภาพ
import-create-folder-inside = สร้างโฟลเดอร์ใหม่ข้างใน
import-create-folder = สร้างโฟลเดอร์ใหม่
import-folder-name-hint = ชื่อโฟลเดอร์
import-missing-select-photos = เลือกภาพที่จะนำเข้าก่อน
import-missing-destination = เลือกโฟลเดอร์สำหรับภาพก่อน
import-missing-folder-name = ป้อนชื่อสำหรับโฟลเดอร์ใหม่ก่อน
import-from = จาก
import-folder-with-photos = โฟลเดอร์ที่มีภาพ
import-memory-card = การ์ดหน่วยความจำ: { $name }
import-camera = กล้อง: { $name }
import-looking-for-devices = กำลังค้นหากล้องและการ์ดหน่วยความจำ…
import-no-devices = ไม่มีกล้องหรือการ์ดหน่วยความจำเชื่อมต่อ
import-search-again = ค้นหาอีกครั้ง
import-include-subfolders = รวมโฟลเดอร์ย่อย
import-create-source-folders = สร้างโฟลเดอร์ของต้นทาง
import-only-new-photos = เฉพาะภาพใหม่
import-only-show-new-photos = แสดงเฉพาะภาพใหม่
import-all-formats = ทุกรูปแบบ
import-select-all = เลือกทั้งหมด
import-select-none = ไม่เลือกเลย
import-photo-size-hint = ขนาดของภาพ
import-compare-library = เปรียบเทียบ { $count } ภาพกับคลังภาพ…
import-compare-library-hint = คลังภาพอาจมีภาพเหล่านี้อยู่แล้ว เลือกว่าจะข้าม แทนที่ภาพในคลังภาพ หรือเก็บทั้งสอง
import-filter-shown = แสดง { $shown } จาก { $all }, เลือก { $selected }
import-comparing-library = กำลังเปรียบเทียบกับคลังภาพ: { $checked } จาก { $all }
import-looking-similar = กำลังค้นหาภาพที่คล้ายกัน: เหลือ { $count }
import-library-not-compared = { $count } ภาพของคลังภาพยังไม่ได้เปรียบเทียบ
import-unsupported-count = ในรูปแบบอื่น: { $count }
import-exports-left-out = โฟลเดอร์ที่มีการส่งออก ไม่ได้แสดง: { $count }
import-exports-left-out-hint = การส่งออกของโปรเจกต์ไม่ใช่ภาพที่จะนำเข้า เลือกโฟลเดอร์เช่นนั้นเองเพื่อนำเข้า
import-unreadable-folders = โฟลเดอร์ที่อ่านไม่ได้: { $count }
import-not-read = ไม่ได้อ่าน
import-looking-for-photos = กำลังค้นหาภาพ…
import-choose-source = เลือกกล้องหรือโฟลเดอร์ที่มีภาพ
import-no-photos = ไม่มีภาพที่นี่
import-no-filter-match = ไม่มีภาพที่ตรงกับตัวกรอง
import-compare-with-library = เปรียบเทียบกับคลังภาพ
import-compare-with-similar-new = เปรียบเทียบกับภาพใหม่ที่คล้ายกัน
import-compare-with-similar-new-ellipsis = เปรียบเทียบกับภาพใหม่ที่คล้ายกัน…
import-compare-with-library-ellipsis = เปรียบเทียบกับคลังภาพ…
import-choose = เลือก…
import-combine-raw-jpeg = รวม RAW และ JPEG
import-combine-raw-jpeg-hint = ไฟล์ RAW และ JPEG หรือ HEIC ที่มีชื่อเดียวกันในโฟลเดอร์เดียวกันจะกลายเป็นภาพเดียว Lumenark แก้ไขไฟล์ RAW และเก็บไฟล์อื่นไว้กับภาพ
import-include-videos = รวมวิดีโอ
import-include-videos-hint = วิดีโอได้รับการให้คะแนน คำสำคัญ และโฟลเดอร์เหมือนภาพ เปิดในเครื่องเล่นเริ่มต้นของระบบ
import-look-for-similar = ค้นหาภาพที่คล้ายกัน
import-look-for-similar-hint = เปรียบเทียบลักษณะของภาพใหม่กับภาพในคลังภาพ เช่น เพื่อค้นหาสำเนาที่เล็กลง อ่านภาพแต่ละภาพทั้งหมด จึงใช้เวลานานกว่า ภาพที่คล้ายกันจะถูกนำเข้าเว้นแต่คุณจะตัดสินใจเป็นอย่างอื่น
import-similar-library-hint = พบภาพที่คล้ายกันเฉพาะเมื่อเปรียบเทียบคลังภาพก่อนหน้า ใช้ "ค้นหาภาพที่คล้ายกัน…" ในคลังภาพสำหรับสิ่งนั้น
import-similar-disabled-camera = ไม่สำหรับกล้อง เพราะภาพตัวอย่างเล็กเกินไป
import-leave-files = ปล่อยไว้ที่เดิม
import-camera-copy-disabled-hint = ภาพบนกล้องหรือการ์ดหน่วยความจำต้องถูกคัดลอก เพราะจะไม่เชื่อมต่อเสมอไป
import-copy-to-folder = คัดลอกไปยังโฟลเดอร์
import-source-stays = ต้นทางคงเดิม
import-move-to-folder = ย้ายไปยังโฟลเดอร์
import-move-hint = แต่ละภาพถูกลบจากต้นทางหลังจากตรวจสอบสำเนา
import-destination-folder = โฟลเดอร์สำหรับภาพ
import-by-date = ใช้โฟลเดอร์ย่อยสำหรับปี เดือน และวัน
import-back-to-library-hint = กลับไปคลังภาพ (Esc)
import-folder-missing = ไม่มีโฟลเดอร์นี้: { $path }
import-project-folder = ในโฟลเดอร์บนดิสก์ของโปรเจกต์
import-project-folder-hint = แนะนำเพราะภาพเป็นของโปรเจกต์นี้ ไฟล์ที่อยู่ในโฟลเดอร์แล้วจะอยู่ที่เดิม ตัวเลือกอื่นนับเฉพาะครั้งนี้
import-new-photos = ภาพใหม่
import-preset = พรีเซ็ต
import-edits = การแก้ไข
import-keywords = คำสำคัญ
import-keywords-example-hint = ลูกค้า X, สถานที่/อิตาลี
import-keywords-separator-hint = คั่นด้วยจุลภาค / ใส่คำสำคัญไว้ในอีกคำหนึ่ง
import-metadata = เมทาดาทา
import-template-deleted = เทมเพลตที่ถูกลบ
import-custom-template-hint = กรอกฟิลด์กำหนดเองที่ภาพไม่มีค่าสำหรับ
import-same-as-previous = เหมือนภาพก่อนหน้า
import-previous-edits-hint = การปรับแต่ง โดยไม่มีเลเยอร์ การซ่อมแซม และการครอป
import-no-develop-presets = บันทึกพรีเซ็ตในการปรับแต่งเพื่อเลือกที่นี่
import-only-watched-folder = เฉพาะสำหรับโฟลเดอร์ที่เฝ้าดู
import-delete = ลบ
import-delete-preset-hint = คลังภาพไม่เปลี่ยนแปลง
import-save-ellipsis = บันทึก…
import-save-preset-hint = บันทึกตัวเลือกด้านล่างเพื่อใช้ใหม่
import-preset-name-hint = ชื่อพรีเซ็ต
import-action-save = บันทึก
import-action-replace = แทนที่
import-save-presets-error = บันทึกพรีเซ็ตไม่สำเร็จ: { $technical-details }
import-edits-as-imported = ตามที่นำเข้า
import-edits-from-library = ของภาพในคลังภาพ
import-choice-name = { $choice ->
    [skip] ข้าม
    [replace] แทนที่
    [keep-both] เก็บทั้งสอง
   *[undecided] ยังไม่ตัดสินใจ
}
import-choice-description = { $choice ->
    [skip] เก็บเฉพาะภาพในคลังภาพ
    [replace] ใช้ไฟล์ใหม่ พร้อมการแก้ไขและการให้คะแนนของคลังภาพ
   *[keep-both] นำเข้าไฟล์ใหม่เป็นภาพอื่น
}
import-badge = { $kind ->
    [replaces] แทนที่
    [keep-both] เก็บทั้งสอง
    [keep] เก็บ
    [in-library] ในคลังภาพ
    [same-shot] ช็อตเดียวกันในคลังภาพ
    [similar-in-library] คล้ายกันในคลังภาพ
    [similar-new] ภาพใหม่ที่คล้ายกัน
    [sharpest] คมกว่า
    [stays] คงอยู่
   *[similar] คล้ายกัน
}
import-review-title = { $side ->
    [new-file] ไฟล์ใหม่
    [in-library] ในคลังภาพ
    [stays] คงอยู่
   *[similar] คล้ายกัน
}
import-facts-label = { $field ->
    [name] ชื่อ
    [pixels] พิกเซล
    [file-size] ขนาดไฟล์
    [taken] ถ่ายเมื่อ
    [folder] โฟลเดอร์
   *[edits] การแก้ไข
}
import-edits-text = { $state ->
    [edited] แก้ไขแล้ว
   *[not-edited] ไม่ได้แก้ไข
}{ $rating-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $rating }
}{ $variant-kind ->
    [zero] { "" }
   *[nonzero] { ", " }สำเนาเสมือน { $variant }
}
import-loading = กำลังโหลด…
import-only-small-preview = เฉพาะภาพตัวอย่างเล็ก จนกว่าจะนำเข้า
import-all-photos = ภาพทั้งหมด
import-back-to-all-photos-hint = กลับไปภาพทั้งหมด (Esc)
import-previous-photo-hint = ภาพก่อนหน้า (ปุ่มลูกศรซ้าย)
import-next-photo-hint = ภาพถัดไป (ปุ่มลูกศรขวา)
import-review-similar-look = ดูคล้ายกัน อาจเป็นสำเนา หรือภาพอื่นของวัตถุเดียวกัน
import-review-same-shot = ชื่อและเวลาเดียวกัน แต่ไฟล์อื่น
import-review-camera-same = ชื่อ ขนาด และเวลาเดียวกัน
import-review-identical = ไฟล์เหมือนกัน
import-copy-number = สำเนา { $number }
import-choice-shortcut-hint = { $choice ->
    [skip] ปุ่ม { $number }
    [replace] ไฟล์ก่อนหน้าไม่ถูกลบ สำเนาเสมือนใช้ไฟล์ใหม่ด้วย ปุ่ม { $number }
   *[keep-both] ภาพในคลังภาพไม่เปลี่ยนแปลง ปุ่ม { $number }
}
import-choice-disabled-hint = คลังภาพมีไฟล์นี้เป็น JPEG ของภาพ RAW หรือมีเพียงฝ่ายใดฝ่ายหนึ่งเป็น RAW การแก้ไขเดียวกันจะไม่เข้ากัน
import-use-choice-for-all = ใช้ "{ $choice ->
    [skip] ข้าม
    [replace] แทนที่
   *[keep-both] เก็บทั้งสอง
}" สำหรับ { $count } ภาพ{ $kind ->
    [identical] ที่เหมือนกัน
   *[matching] ที่ตรงกัน
}
import-duplicate-counts = { $skip-kind ->
    [zero] { "" }
   *[nonzero] ข้าม: { $skip }
}{ $replace-kind ->
    [zero] { "" }
   *[nonzero] { $skip-kind ->
    [zero] { "" }
   *[nonzero] { " · " }
}แทนที่: { $replace }
}{ $keep-both-kind ->
    [zero] { "" }
   *[nonzero] { $skip-kind ->
    [zero] { $replace-kind ->
    [zero] { "" }
   *[nonzero] { " · " }
}
   *[nonzero] { " · " }
}เก็บทั้งสอง: { $keep-both }
}
import-watch-folder-with-new-photos = โฟลเดอร์ที่มีภาพใหม่
import-watch-combine-hint = ไฟล์ RAW และ JPEG ของช็อตกลายเป็นภาพเดียว
import-watch-show-each-large = แสดงภาพใหม่แต่ละภาพขนาดใหญ่
import-watch-description = ภาพใหม่ในโฟลเดอร์นี้จะถูกนำเข้าทันที เลือกโฟลเดอร์ที่ซอฟต์แวร์ของกล้องบันทึกภาพ
import-watch-folder-to-watch = โฟลเดอร์ที่จะเฝ้าดู
import-watch-import-existing = นำเข้าภาพที่มีอยู่แล้ว
import-watch-missing-folder = เลือกโฟลเดอร์ที่จะเฝ้าดูก่อน
import-watch-title = เฝ้าดูโฟลเดอร์
import-watch-start = เริ่มเฝ้าดู
import-watching = กำลังเฝ้าดู { $folder }
import-watching-without-exports = กำลังเฝ้าดู { $folder } โดยไม่มีการส่งออกของโปรเจกต์
import-watch-session-ended = เซสชันสิ้นสุดแล้ว: เพิ่ม { $count } ภาพ
import-watch-stopped = หยุดเฝ้าดูโฟลเดอร์แล้ว: เพิ่ม { $count } ภาพ
import-watch-internal-error = หยุดเฝ้าดูโฟลเดอร์แล้ว: มีข้อผิดพลาดภายใน
import-watch-new-photos = ภาพใหม่: { $count }
import-watch-stop = หยุดเฝ้าดู
import-watch-show-new-photos = แสดงภาพใหม่
import-watch-show-new-photos-hint = แสดงภาพใหม่แต่ละภาพขนาดใหญ่ขณะคลังภาพเปิดอยู่
import-watch-not-imported = { $count } ไม่ได้นำเข้า
import-watch-retry-hint = ลองใหม่โดยอัตโนมัติ
import-watch-unavailable = โฟลเดอร์ที่เฝ้าดูใช้งานไม่ได้
import-watch-session-count = { $name }: { $count } ใหม่
import-watch-folder-count = กำลังเฝ้าดู { $name }: { $count } ใหม่

# Tethered sessions.
import-tether-folder-hint = โฟลเดอร์สำหรับทุกเซสชัน
import-tether-subfolders = { $subfolders ->
    [none] ไม่มีโฟลเดอร์ย่อย
    [by-hour] โฟลเดอร์ย่อยสำหรับแต่ละชั่วโมง
   *[by-shot-number] โฟลเดอร์ย่อยสำหรับทุก 100 ช็อต
}
import-tether-missing-library = ติดตั้ง libgphoto2 ก่อน
import-tether-missing-session-name = ป้อนชื่อสำหรับเซสชันก่อน
import-tether-missing-folder = เลือกตำแหน่งบันทึกภาพก่อน
import-tether-install-macos = ติดตั้งด้วย Homebrew: brew install libgphoto2
import-tether-install-linux = ติดตั้งแพ็กเกจ libgphoto2 (Fedora) หรือ libgphoto2-6 (Debian และ Ubuntu)
import-tether-library-missing = การควบคุมกล้องต้องใช้ไลบรารีฟรี libgphoto2 ซึ่งไม่พบ
import-tether-error-library-missing = ไม่ได้ติดตั้ง libgphoto2: { $technical-details }
import-tether-error-in-use = โปรแกรมอื่นกำลังใช้กล้อง ปิดโปรแกรมที่แสดงภาพ
import-tether-error-disconnected = การเชื่อมต่อกับกล้องขาดหาย
import-tether-error-busy = กล้องกำลังทำงาน
import-tether-error-not-supported = กล้องไม่รองรับสิ่งนี้
import-tether-check-again = ตรวจสอบอีกครั้ง
import-tether-watch-works = "เฝ้าดูโฟลเดอร์…" ทำงานได้โดยไม่ต้องใช้
import-tether-description = ภาพของเซสชันจะบันทึกในโฟลเดอร์ของตัวเอง และนำเข้า
import-tether-session-label = เซสชัน
import-tether-session-name-hint = ชื่อเซสชัน
import-tether-save-folder-in = บันทึกโฟลเดอร์ใน
import-tether-session-exists = เซสชันนี้มีอยู่แล้ว และทำต่อ
import-tether-session-title = เซสชันเชื่อมต่อกล้อง
import-tether-start-session = เริ่มเซสชัน
import-tether-next-photos-title = ภาพถัดไป
import-tether-next-photos-description = สิ่งที่ภาพถัดไปของเซสชันนี้ได้รับเมื่อนำเข้า
import-tether-use-for-next = ใช้สำหรับภาพถัดไป
import-tether-setting-name = { $kind ->
    [shutter-speed] ความเร็วชัตเตอร์
    [aperture] รูรับแสง
    [iso] ISO
    [exposure-compensation] ชดเชยแสง
    [white-balance] สมดุลสีขาว
    [focus-mode] โหมดโฟกัส
   *[storage] บันทึกภาพบน
}
import-tether-setting-short-name = { $kind ->
    [iso] ISO
    [exposure-compensation] ±
    [white-balance] WB
    [focus-mode] โฟกัส
   *[storage] บันทึกบน
}
import-tether-setting-fixed-hint = { $name }, เลือกโดยกล้อง
import-tether-storage-choice = { $storage ->
    [internal-ram] คอมพิวเตอร์นี้เท่านั้น
   *[memory-card] รวมถึงการ์ดหน่วยความจำ
}
import-tether-capturing = กำลังจับภาพ…
import-tether-capture = จับภาพ
import-tether-take-photo = ถ่ายภาพ
import-tether-firmware = เฟิร์มแวร์ { $version }
import-tether-firmware-unknown = ไม่ทราบเฟิร์มแวร์
import-tether-live-view = ดูสด
import-tether-connecting = กำลังเชื่อมต่อ…
import-tether-disconnect = ตัดการเชื่อมต่อ
import-tether-session-ellipsis = เซสชันเชื่อมต่อกล้อง…
import-tether-button-hint = ควบคุมกล้องที่เชื่อมต่อผ่าน USB และนำเข้าภันทันที
import-tether-session-started = เริ่ม "{ $name }" แล้ว
import-tether-camera-lost = { $model }: { $technical-details }
import-tether-saving = กำลังบันทึกภาพสุดท้าย…
import-tether-connect-hint = เชื่อมต่อกล้องด้วยสาย USB และเปิดเครื่อง
import-tether-connect-camera = เชื่อมต่อ { $model }
import-tether-next-photos-hint = เลือกการแก้ไขและคำสำคัญที่ภาพถัดไปได้รับ
import-tether-next-photos-ellipsis = ภาพถัดไป…
import-tether-end-session = จบเซสชัน
import-tether-live-view-of = ดูสดของ { $model }
import-tether-close-live-view = ปิดดูสด

# Stacks in the import view.
import-stacks-toggle = ซ้อนภาพที่คล้ายกัน
import-stacks-toggle-hint = แสดงภาพใหม่ที่คล้ายกันเป็นภาพเดียว ทั้งหมดถูกนำเข้าเว้นแต่คุณจะตัดสินใจเป็นอย่างอื่น
import-groups-decided = { $groups } กลุ่ม, ตัดสินใจ { $decided } แล้ว
import-groups-review = ตรวจสอบกลุ่ม…
import-groups-review-hint = เปรียบเทียบภาพใหม่ที่คล้ายกันเคียงข้างกัน และเลือกภาพที่จะนำเข้า
import-stack-identical = ไฟล์เหมือนกัน
import-stack-burst = ถ่ายรัว · { $seconds } วิ
import-stack-same-time = เวลาเดียวกัน
import-stack-similar = คล้ายกัน
import-stack-title-identical = { $count } ไฟล์ที่เหมือนกัน
import-stack-title-burst = ถ่ายรัว · { $count } ภาพใน { $seconds } วิ
import-stack-title-same-time = { $count } ภาพที่คล้ายกันเวลาเดียวกัน
import-stack-title-similar = { $count } ภาพที่คล้ายกัน
import-stack-imported = { $imported } จาก { $count }
import-stack-library = { $count } คล้ายกันในคลังภาพ
import-stack-open-hint = คลิกเพื่อแสดงทั้งหมด
import-stack-close-hint = คลิกเพื่อซ่อนอีกครั้ง
import-stack-compare = เปรียบเทียบ…
import-stack-compare-hint = เปรียบเทียบภาพเหล่านี้เคียงข้างกัน (space bar)
import-stack-keep-all = เก็บทั้งหมด
import-stack-keep-all-hint = นำเข้าทั้งหมด รวมถึงไฟล์ที่เหมือนกัน และไม่พบด้วยกันอีก
import-stack-collapse = ยุบ
import-stack-collapse-hint = แสดงเป็นกองเดียวอีกครั้ง (Esc)

# Comparing the photos of a group with the best one so far.
import-group-best = ดีที่สุดจนถึงตอนนี้
import-group-number = กลุ่ม { $number } จาก { $total }
import-group-counts = เก็บ { $kept } · ข้าม { $skipped } · ยังไม่ตัดสินใจ { $undecided }
import-group-previous-hint = กลุ่มก่อนหน้า (ปุ่มลูกศรขึ้น)
import-group-next-hint = กลุ่มถัดไป (ปุ่มลูกศรลง)
import-group-skip = ข้าม
import-group-skip-text = ไม่นำเข้าภาพทางขวา
import-group-skip-hint = ไฟล์อยู่ที่เดิม
import-group-keep = เก็บ
import-group-keep-text = นำเข้าทั้งสอง และไม่พบด้วยกันอีก
import-group-keep-hint = ภาพที่ไม่มีการตัดสินใจจะถูกนำเข้าด้วย แต่คลังภาพจะพบอีกครั้ง
import-group-better = ดีกว่า
import-group-better-text = เปรียบเทียบภาพอื่นกับภาพทางขวา
import-group-better-hint = จะกลายเป็นภาพที่ดีที่สุดจนถึงตอนนี้ คุณตัดสินใจเกี่ยวกับภาพก่อนหน้าทีหลัง
import-group-undecided = ยังไม่ตัดสินใจ
import-group-skip-rest = ข้ามส่วนที่เหลือ
import-group-skip-rest-hint = นำเข้าเฉพาะภาพที่ดีที่สุดของกลุ่มนี้ และภาพที่คุณเก็บไว้
import-group-keep-rest = เก็บส่วนที่เหลือ
import-group-keep-rest-hint = เก็บภาพทั้งหมดของกลุ่มนี้ที่คุณยังไม่ได้ตัดสินใจ
import-group-undo = เลิกทำ
import-group-undo-hint = เอาการตัดสินใจล่าสุดคืน (Ctrl+Z หรือ Cmd+Z บน Mac)
import-group-with-key = { $action } ({ $key })
import-group-sharpest = { $title } · คมกว่า
import-sharpest-hint = คมกว่าภาพอื่นของกลุ่มนี้อย่างชัดเจน ตรวจสอบใบหน้าด้วยตัวเอง เพราะพื้นหลังที่คมก็นับด้วย
import-group-identical-hint = นำเข้าเฉพาะไฟล์เดียวเว้นแต่คุณจะเก็บมากกว่านั้น
import-groups-all-decided = คุณตัดสินใจเกี่ยวกับทุกกลุ่มแล้ว

# Develop shell: the tool tabs beside the photo.
develop-tab-looks = ลุค
develop-tab-light = แสง
develop-tab-color = สี
develop-tab-detail = รายละเอียด
develop-tab-mask = มาสก์
develop-tab-lens = เลนส์
develop-tab-crop = ครอป
develop-tab-history = ประวัติ
develop-tab-looks-help = โปรไฟล์กล้อง ลุค และพรีเซ็ต
develop-tab-light-help = การเปิดรับแสง คอนทราสต์ และเส้นโค้ง
develop-tab-color-help = สมดุลสีขาว ความอิ่มตัว ขาวดำ สีเดี่ยว และการจัดระดับสี
develop-tab-detail-help = เพิ่มความคม ลดสัญญาณรบกวน ผิวเรียบ vignette และเกรน
develop-tab-mask-help = ความทึบแสง โหมดผสม และพื้นที่ของเลเยอร์ที่เลือก
develop-tab-lens-help = แก้ไขความบิดเบือน ขอบสี และมุมมืด
develop-tab-crop-help = ครอป ทำตรง แก้ไขมุมมอง หมุน หรือพลิกภาพ
develop-tab-history-photo-help = สแนปชอต ขั้นตอนการแก้ไข และข้อมูลภาพ

# Develop photo info, in the History tab.
develop-info-title = ข้อมูล
develop-info-file = ไฟล์
develop-info-format = รูปแบบ
develop-info-size = ขนาด
develop-info-cropped = ครอปแล้ว
develop-info-hdr = HDR
develop-info-hdr-value = ไฮไลต์สูงสุด { $stops } สต็อปเหนือสีขาว
develop-info-taken = ถ่ายเมื่อ
develop-info-camera = กล้อง
develop-info-lens = เลนส์
develop-info-focal-length = ความยาวโฟกัส
develop-info-aperture = รูรับแสง
develop-info-iso = ISO
develop-info-shutter = ชัตเตอร์
develop-info-location = ตำแหน่ง
develop-info-focus-area = พื้นที่โฟกัส
develop-info-focus-distance = ระยะโฟกัส

# Develop history panel chrome.
develop-history-snapshot-name-hint = ชื่อสแนปชอต
develop-history-new-snapshot = สแนปชอตใหม่
develop-history-rename-snapshot = เปลี่ยนชื่อสแนปชอต
develop-history-snapshots-section = สแนปชอต
develop-history-steps-section = ขั้นตอน

# Develop history step descriptors.
develop-history-unedited = ยังไม่ได้แก้ไข
develop-history-first-edits = การแก้ไขแรก
develop-history-back = กลับไปขั้นตอนก่อนหน้า
develop-history-one-part = { $part }
develop-history-two-parts = { $first }, { $second }
develop-history-count = { $count } การเปลี่ยนแปลง
develop-history-author = { $author }: { $step }
develop-history-part-camera-profile = โปรไฟล์กล้อง
develop-history-part-ai-noise-removal = ลบสัญญาณรบกวน AI
develop-history-part-repair = ซ่อมแซม
develop-history-part-lens-correction = แก้ไขเลนส์
develop-history-part-crop = ครอป
develop-adjustment-name = { $kind ->
    [noise-reduction] ลดสัญญาณรบกวน
    [skin] ผิว
    [white-balance] สมดุลสีขาว
    [light] แสง
    [curves] เส้นโค้ง
    [mixer] มิกเซอร์สี
    [black-white] ขาวดำ
    [color] สี
    [grading] จัดระดับสี
    [sharpening] เพิ่มความคม
    [vignette] Vignette
   *[grain] เกรน
}
develop-light-slider-name = { $slider ->
    [exposure] การเปิดรับแสง
    [brightness] ความสว่าง
    [contrast] คอนทราสต์
    [highlights] ไฮไลต์
    [shadows] เงา
    [whites] สีขาว
   *[blacks] สีดำ
}
develop-history-part-look = ลุค "{ $name }"
develop-history-part-no-look = ไม่มีลุค
develop-history-part-layer-added-one = เพิ่ม "{ $name }"
develop-history-part-layer-added-count = เพิ่ม { $count } เลเยอร์
develop-history-part-layer-removed-one = ลบ "{ $name }"
develop-history-part-layer-removed-count = ลบ { $count } เลเยอร์
develop-history-part-layers-changed = เลเยอร์
develop-history-part-layer-one = เลเยอร์ "{ $name }"
develop-history-part-layer-order = ลำดับเลเยอร์

# Develop editor shell.
develop-dock-layers = เลเยอร์
develop-variant-original = ต้นฉบับ
develop-variant-copy = สำเนา { $number }
develop-variant-new-copy = สำเนาเสมือนใหม่
develop-variant-new-copy-hint = แก้ไขภาพเดียวกันในอีกแบบ ไฟล์ไม่ถูกคัดลอก
develop-status-variant-created = สร้างสำเนาเสมือน { $number } แล้ว
develop-error-variant-create = สร้างสำเนาเสมือนไม่สำเร็จ: { $technical-details }
develop-status-variant-shown = { $kind ->
    [original] แสดง: ต้นฉบับ
   *[copy] แสดง: สำเนา { $number }
}
develop-error-variant-open = เปิดสำเนาไม่สำเร็จ: { $technical-details }
develop-error-histogram = คำนวณฮิสโตแกรมไม่สำเร็จ: { $technical-details }
develop-no-photo-open = ไม่มีภาพเปิดอยู่
develop-background-title = พื้นหลัง
develop-background-hint = เปลี่ยนทั้งภาพ เพิ่มเลเยอร์เพื่อเปลี่ยนบางส่วน
develop-dust-repair-count = { $count } การซ่อมแซม
develop-error-preview-update = อัปเดตภาพตัวอย่างไม่สำเร็จ: { $technical-details }
develop-error-preview-before-update = อัปเดตก่อนภาพตัวอย่างไม่สำเร็จ: { $technical-details }
develop-error-mask-edit = แก้ไขมาสก์ไม่สำเร็จ: { $technical-details }
develop-status-no-mixer-color = ไม่มีสีให้เปลี่ยน คลิกที่สิ่งที่เทาน้อยกว่า
develop-error-mixer-color-pick = เลือกสีมิกเซอร์ไม่สำเร็จ: { $technical-details }
develop-status-mixer-color-chosen = { $color ->
    [red] เลือกสีแดงในมิกเซอร์สีแล้ว
    [orange] เลือกสีส้มในมิกเซอร์สีแล้ว
    [yellow] เลือกสีเหลืองในมิกเซอร์สีแล้ว
    [green] เลือกสีเขียวในมิกเซอร์สีแล้ว
    [aqua] เลือกสีฟ้าในมิกเซอร์สีแล้ว
    [blue] เลือกสีน้ำเงินในมิกเซอร์สีแล้ว
    [purple] เลือกสีม่วงในมิกเซอร์สีแล้ว
   *[magenta] เลือกสีม่วงแดงในมิกเซอร์สีแล้ว
}
develop-missing-add-ons-warning = ภาพนี้ดูแตกต่างที่ที่แก้ไข ไม่มีบนคอมพิวเตอร์นี้: { $names }

# Adjustments panel.
develop-wb-pick-gray = เลือกสีเทา
develop-wb-pick-gray-hint = คลิกที่สิ่งในภาพที่ควรเป็นสีเทา
develop-wb-kelvin = เคลวิน
develop-wb-presets = พรีเซ็ต:
develop-wb-preset-name = { $preset ->
    [daylight] แสงแดด
    [cloudy] เมฆมาก
    [shade] ร่มเงา
    [tungsten] ทังสเตน
    [fluorescent] ฟลูออเรสเซนต์
    [flash] แฟลช
   *[other] { $name }
}
develop-wb-temperature = อุณหภูมิ
develop-wb-tint = เฉดสี
develop-channel-name = { $channel ->
    [rgb] RGB
    [red] แดง
    [green] เขียว
   *[blue] น้ำเงิน
}
develop-channel-edited = { $name } •
develop-curve-remove-point = ลบจุด
develop-curve-remove-point-hint = คลิกเส้นโค้งเพื่อเพิ่มหรือเลือกจุด
develop-mixer-not-used-bw = ไม่ใช้ในขาวดำ
develop-sharpening-amount = ปริมาณ
develop-sharpening-radius = รัศมี
develop-sharpening-threshold = เกณฑ์
develop-sharpening-hint = รัศมี: ขนาดของรายละเอียด เกณฑ์: เว้นสัญญาณรบกวนและพื้นที่เรียบ
develop-noise-luminance = ความสว่าง
develop-noise-keep-detail = เก็บรายละเอียด
develop-noise-color = สี
develop-skin-smoothness = ความเรียบ
develop-skin-even-color = สีสม่ำเสมอ
develop-skin-keep-pores = เก็บรูขุมขน
develop-skin-size = ขนาด
develop-skin-hint = สำหรับเลเยอร์ที่เลือกผิว สีสม่ำเสมอ: ลดพื้นที่แดง ขนาด: ของความไม่สม่ำเสมอที่ใหญ่ที่สุดในภาพ ประมาณความกว้างของสิว
develop-vignette-amount = ปริมาณ
develop-vignette-midpoint = จุดกลาง
develop-vignette-roundness = ความกลม
develop-vignette-feather = ขอบนุ่ม
develop-vignette-hint = จุดกลาง: ระยะจากจุดศูนย์กลาง ความกลม: ซ้ายเป็นสี่เหลี่ยม ขวาเป็นวงกลม ขอบนุ่ม: ขอบนุ่มแค่ไหน
develop-grain-amount = ปริมาณ
develop-grain-size = ขนาด
develop-grain-roughness = ความหยาบ
develop-grain-hint = ซูม 100% เพื่อตัดสิน ขนาดเล็กแสดงน้อยกว่า
develop-color-vibrance = ความสดใส
develop-color-saturation = ความอิ่มตัว
develop-slider-reset-hint = ดับเบิลคลิกเพื่อรีเซ็ต

# Color tools: the color mixer, color grading, and black and white.
develop-mixer-color-name = { $color ->
    [red] แดง
    [orange] ส้ม
    [yellow] เหลือง
    [green] เขียว
    [aqua] ฟ้า
    [blue] น้ำเงิน
    [purple] ม่วง
   *[magenta] ม่วงแดง
}
develop-pick-from-photo = เลือกจากภาพ
develop-mixer-pick-hint = คลิกที่สีในภาพเพื่อเลือกที่นี่
develop-mixer-hue = เฉดสี
develop-mixer-hue-hint = ซ้าย: { $before ->
    [red] แดง
    [orange] ส้ม
    [yellow] เหลือง
    [green] เขียว
    [aqua] ฟ้า
    [blue] น้ำเงิน
    [purple] ม่วง
   *[magenta] ม่วงแดง
} มากขึ้น ขวา: { $after ->
    [red] แดง
    [orange] ส้ม
    [yellow] เหลือง
    [green] เขียว
    [aqua] ฟ้า
    [blue] น้ำเงิน
    [purple] ม่วง
   *[magenta] ม่วงแดง
} มากขึ้น
develop-mixer-saturation = ความอิ่มตัว
develop-mixer-luminance = ความสว่าง
develop-tone-name = { $tone ->
    [shadows] เงา
    [midtones] โทนกลาง
   *[highlights] ไฮไลต์
}
develop-grading-wheel-hint = ลากในวงล้อเพื่อเพิ่มสี ดับเบิลคลิกลบออก
develop-grading-hue = เฉดสี
develop-grading-saturation = ความอิ่มตัว
develop-grading-luminance = ความสว่าง
develop-grading-blending = การผสม
develop-grading-balance = สมดุล
develop-grading-hint = การผสม: โทนซ้อนทับกันแค่ไหน สมดุล: ซ้ายนับโทนเป็นเงามากขึ้น ขวาเป็นไฮไลต์
develop-bw-remove-color = ลบสี
develop-bw-remove-color-hint = การจัดระดับสียังทำงาน เช่น สำหรับซีเปีย
develop-bw-filter = ฟิลเตอร์
develop-bw-filter-name = { $filter ->
    [none] ไม่มี
    [yellow] เหลือง
    [orange] ส้ม
    [red] แดง
    [green] เขียว
    [blue] น้ำเงิน
   *[other] { $name }
}
develop-bw-filter-custom = กำหนดเอง
develop-bw-filter-hint = เหมือนฟิลเตอร์สีหน้าเลนส์

# Hue-range wheel for masks.
develop-hue-pick-hint = คลิกที่สีในภาพเพื่อย้ายช่วงไปที่นั่น
develop-hue-wheel-hint = ลากช่วงไปยังสีอื่น ด้านข้างเพื่อให้กว้างขึ้น และเส้นโค้งเพื่อเลือกความอิ่มตัวของสี{ "\u000A" }สีเทาอยู่ตรงกลาง คลิกด้านนอกเพื่อย้ายช่วงไปที่นั่น
develop-hue-hue = เฉดสี
develop-hue-width = ความกว้าง
develop-hue-least-saturated = อิ่มตัวน้อยที่สุด
develop-hue-most-saturated = อิ่มตัวมากที่สุด
develop-hue-smoothness = ความนุ่มนวล
develop-error-hue-pick = เลือกสีไม่สำเร็จ: { $technical-details }
develop-status-hue-gray = นี่คือสีเทา คลิกที่สิ่งที่มีสี

# Grey picker for the white balance.
develop-error-grey-pick = เลือกสมดุลสีขาวไม่สำเร็จ: { $technical-details }
develop-status-grey-too-dark = มืดเกินไปที่จะเห็นสีที่นั่น คลิกที่สีเทาที่สว่างกว่า
develop-status-grey-too-bright = สว่างเกินไปที่นั่น สีจึงหายไป คลิกที่สีเทาที่มืดกว่า
develop-status-grey-out-of-range = สีนี้เข้มเกินไปที่จะเป็นสีเทา สมดุลสีขาวถึงขีดจำกัดแล้ว
develop-status-grey-set = ตั้งสมดุลสีขาวแล้ว
develop-grey-hint-too-dark = มืดเกินไป
develop-grey-hint-too-bright = สว่างเกินไป
develop-grey-hint-gray = เป็นสีเทาอยู่แล้ว
develop-grey-hint-colorful = มีสีสันเกินไป
develop-grey-hint-click = คลิกเพื่อทำเป็นสีเทา

# Histogram.
develop-histogram-hint = คลิกเพื่อสลับระหว่างสีและความสว่าง
develop-histogram-hint-hdr = คลิกเพื่อสลับระหว่างสีและความสว่าง{ "\u000A" }ขวาของเส้นสว่าง: ไฮไลต์ที่สว่างกว่าสีขาว สูงสุด { $stops } สต็อป
develop-histogram-clipping = { $kind ->
    [shadows] เงา
   *[highlights] ไฮไลต์
} { $percent }
develop-histogram-clipping-shadows-hint = เงา: ส่วนของภาพที่สูญเสียรายละเอียดในช่องสีอย่างน้อยหนึ่งช่อง
develop-histogram-clipping-highlights-hint = ไฮไลต์: ส่วนของภาพที่สูญเสียรายละเอียดในช่องสีอย่างน้อยหนึ่งช่อง
develop-histogram-clipping-highlights-hdr-hint = ไฮไลต์: ส่วนของภาพที่สว่างกว่าที่หน้าจอนี้แสดงได้

# AI noise removal.
develop-denoise-toggle = ลบสัญญาณรบกวน AI
develop-denoise-toggle-hint = สำหรับภาพที่ถ่ายในแสงน้อย เครือข่ายประสาทบนคอมพิวเตอร์นี้ลบสัญญาณรบกวนและเก็บรายละเอียด ภาพไม่ถูกส่งไปที่ใด
develop-denoise-amount = ปริมาณ
develop-denoise-progress = กำลังลบสัญญาณรบกวน… { $percent }%
develop-error-denoise = ลบสัญญาณรบกวนไม่สำเร็จ: { $technical-details }
develop-status-denoise-fallback = ลบสัญญาณรบกวนโดยไม่ใช้การ์ดจอ ซึ่งช้ากว่า ({ $technical-details })

# Dodge and burn choices.
develop-dodge-burn-title = Dodge และ burn
develop-dodge-burn-change = { $change ->
    [dodge] Dodge
   *[burn] Burn
}
develop-dodge-burn-dodge-hint = ทำให้บางส่วนของภาพสว่างขึ้น
develop-dodge-burn-burn-hint = ทำให้บางส่วนของภาพมืดลง
develop-dodge-burn-change-label = เปลี่ยน
develop-dodge-burn-tones = { $tones ->
    [all] ทุกโทน
    [shadows] เงา
    [midtones] โทนกลาง
   *[highlights] ไฮไลต์
}
develop-dodge-burn-tones-hint = ส่วนใดตอบสนอง ตามความสว่างในภาพที่ยังไม่ได้แก้ไข
develop-dodge-burn-hint = ระบายทับที่เดิมอีกครั้งเพื่อให้แรงขึ้น Alt ลบบางส่วนออก

# Color chart camera profiles.
develop-chart-new-profile = โปรไฟล์ใหม่จากชาร์ตสี…
develop-chart-new-profile-hint = สร้างโปรไฟล์สำหรับกล้องของคุณจากภาพชาร์ตสี 24 แพตช์ เช่น Calibrite ColorChecker Passport Photo 2
develop-chart-not-found = ไม่พบชาร์ตสี ย้ายมุมไปยังแพตช์
develop-error-chart-search = ค้นหาชาร์ตสีไม่สำเร็จ: { $technical-details }
develop-chart-title = โปรไฟล์จากชาร์ตสี
develop-chart-searching = กำลังค้นหาชาร์ต…
develop-chart-difference = ความแตกต่างสีเฉลี่ยในภาพนี้: { $before } โดยไม่มี และ { $after } พร้อมโปรไฟล์
develop-chart-difference-hint = วัดบน 24 แพตช์พร้อมแก้สมดุลสีขาวแล้ว (CIEDE2000) ประมาณ 1 แทบมองไม่เห็น
develop-chart-cast-warning = ⚠ สมดุลสีขาวของกล้องไม่เข้ากับแสงนี้ หากคุณตั้งในกล้องและถ่ายภาพอีกครั้ง ความแตกต่างอาจเป็น { $best }
develop-chart-problem = { $kind ->
    [not-found] ⚠ ชาร์ตไม่อยู่ที่ตำแหน่งนี้ ย้ายมุมไปยัง 24 แพตช์สี
    [too-bright] ⚠ แพตช์สีขาวสว่างเกินไปที่จะวัด ถ่ายภาพด้วยการเปิดรับแสงน้อยลง
    [too-dark] ⚠ ชาร์ตมืดเกินไป ถ่ายภาพด้วยการเปิดรับแสงมากขึ้น
    [unusable] ⚠ ไม่มีโปรไฟล์เข้ากับสีเหล่านี้ ถ่ายภาพในแสงสม่ำเสมอไม่มีแสงสะท้อน
   *[other] ⚠ { $technical-details }
}
develop-chart-move-corners = ย้ายมุมไปยัง 24 แพตช์สี
develop-chart-name = ชื่อ
develop-chart-set-wb = ตั้งสมดุลสีขาว
develop-chart-set-wb-hint = ทำแพตช์สีเทาเป็นสีเทาในภาพนี้
develop-chart-set-exposure = ตั้งการเปิดรับแสง
develop-chart-set-exposure-hint = ให้แพตช์สีเทาแสงที่สะท้อน 18% สำหรับสีเทากลาง
develop-chart-make-profile = สร้างโปรไฟล์
develop-chart-find-again = ค้นหาอีกครั้ง
develop-chart-profile-made = สร้างโปรไฟล์ "{ $name }" แล้ว คุณคัดลอกไปยังภาพอื่นในแสงนี้ได้
develop-error-chart-profile = { $kind ->
    [not-found] สร้างโปรไฟล์ไม่สำเร็จ: ชาร์ตไม่อยู่ที่ตำแหน่งนี้ ย้ายมุมไปยัง 24 แพตช์สี
    [too-bright] สร้างโปรไฟล์ไม่สำเร็จ: แพตช์สีขาวสว่างเกินไปที่จะวัด ถ่ายภาพด้วยการเปิดรับแสงน้อยลง
    [too-dark] สร้างโปรไฟล์ไม่สำเร็จ: ชาร์ตมืดเกินไป ถ่ายภาพด้วยการเปิดรับแสงมากขึ้น
    [unusable] สร้างโปรไฟล์ไม่สำเร็จ: ไม่มีโปรไฟล์เข้ากับสีเหล่านี้ ถ่ายภาพในแสงสม่ำเสมอไม่มีแสงสะท้อน
   *[other] สร้างโปรไฟล์ไม่สำเร็จ: { $technical-details }
}
develop-error-chart-profile-fallback = สร้างโปรไฟล์ไม่สำเร็จ: { $technical-details }

# Shared camera-profile presentation.
develop-profile-name = { $profile ->
    [standard] มาตรฐาน
    [neutral] เป็นกลาง
    [flat] แบน
    [linear] เชิงเส้น
    [embedded] จากภาพ
   *[file] { $name }
}
develop-profile-hint = { $profile ->
    [standard] สีและคอนทราสต์ที่เข้ากับกล้อง
    [neutral] คอนทราสต์น้อยลง มีรายละเอียดในพื้นที่มืดและสว่างมากขึ้น
    [flat] คอนทราสต์น้อย เป็นจุดเริ่มต้นสำหรับการแก้ไขของคุณเอง
    [linear] แสงตามที่วัดได้ ซึ่งดูมืด
    [embedded] โปรไฟล์ที่กล้องหรือแอปพลิเคชันอื่นจัดเก็บ
   *[file] โปรไฟล์ที่นำเข้า
}
develop-profile-imported-hint = { $camera-kind ->
    [known] โปรไฟล์ที่นำเข้าสำหรับ { $camera }
   *[any] โปรไฟล์ที่นำเข้าสำหรับกล้องใดก็ได้
}

# Copy, paste, reset, and profile choice in the Develop toolbar.
develop-copy-edits = คัดลอกการแก้ไข
develop-copy-edits-hint = คัดลอกการปรับแต่ง ลุค และโปรไฟล์กล้องของภาพนี้ ไม่รวมเลเยอร์ ครอป การแก้ไขเลนส์ และการซ่อมแซม
develop-paste-edits = วางการแก้ไข
develop-paste-edits-hint = ใช้การปรับแต่งที่คัดลอกสำหรับภาพนี้
develop-paste-edits-disabled-hint = คัดลอกการแก้ไขของภาพอื่นก่อน
develop-paste-edits-hint-selection = ใช้การแก้ไขที่คัดลอกสำหรับภาพที่เลือกทั้งหมด
develop-paste-edits-disabled-hint-selection = คัดลอกการแก้ไขของภาพก่อน
develop-paste-repairs = วางการซ่อมแซม
develop-use-preset-menu = ใช้พรีเซ็ต
develop-reset-edits = รีเซ็ตการแก้ไข…
develop-camera-profile-menu = โปรไฟล์กล้อง
develop-camera-profile-disabled-hint = เฉพาะภาพ RAW ที่มีโปรไฟล์กล้อง
develop-status-copied-settings = คัดลอก { $count } การตั้งค่าแล้ว
develop-status-nothing-to-copy = ภาพนี้ไม่มีการปรับแต่งให้คัดลอก
develop-error-copy-edits = คัดลอกการปรับแต่งไม่สำเร็จ: { $technical-details }
develop-status-nothing-to-paste = ไม่มีอะไรให้วาง คัดลอกการแก้ไขของภาพก่อน
develop-error-change-edits = เปลี่ยนการแก้ไขไม่สำเร็จ: { $technical-details }
develop-status-checking-profile = กำลังตรวจสอบโปรไฟล์กล้องสำหรับ { $count } ภาพ…
develop-error-check-profile = ตรวจสอบโปรไฟล์กล้องไม่สำเร็จ: { $technical-details }
develop-status-pasted = วาง { $settings } การตั้งค่าลงใน { $changed } ภาพแล้ว{ $unfit-kind ->
    [zero] { "" }
   *[nonzero] { ". " }{ $unfit } ภาพใช้โปรไฟล์กล้องไม่ได้
}{ $failed-kind ->
    [zero] { "" }
   *[nonzero] { ". " }{ $failed } ภาพล้มเหลว
}
develop-status-profile-used = ใช้โปรไฟล์กล้อง "{ $name }" สำหรับ { $changed } ภาพแล้ว{ $unfit-kind ->
    [zero] { "" }
   *[nonzero] { ". " }{ $unfit } ภาพใช้โปรไฟล์กล้องไม่ได้
}{ $failed-kind ->
    [zero] { "" }
   *[nonzero] { ". " }{ $failed } ภาพล้มเหลว
}
develop-status-preset-used = ใช้ "{ $name }" สำหรับ { $changed } ภาพแล้ว{ $unfit-kind ->
    [zero] { "" }
   *[nonzero] { ". " }{ $unfit } ภาพใช้โปรไฟล์กล้องไม่ได้
}{ $failed-kind ->
    [zero] { "" }
   *[nonzero] { ". " }{ $failed } ภาพล้มเหลว
}
develop-status-reset = รีเซ็ต { $changed } ภาพแล้ว{ $unfit-kind ->
    [zero] { "" }
   *[nonzero] { ". " }{ $unfit } ภาพใช้โปรไฟล์กล้องไม่ได้
}{ $failed-kind ->
    [zero] { "" }
   *[nonzero] { ". " }{ $failed } ภาพล้มเหลว
}
develop-status-nothing-changed = { $unfit-kind ->
    [zero] ไม่มีอะไรเปลี่ยนแปลง ภาพดูเหมือนนั้นอยู่แล้ว
   *[nonzero] ไม่มีอะไรเปลี่ยนแปลง { $unfit } ภาพใช้โปรไฟล์กล้องไม่ได้
}{ $failed-kind ->
    [zero] { "" }
   *[nonzero] { ". " }{ $failed } ภาพล้มเหลว
}
develop-reset-question = รีเซ็ตการแก้ไขของ { $count } ภาพ?
develop-reset-text = การปรับแต่ง เลเยอร์ ครอป และการซ่อมแซมจะถูกลบ ประวัติของแต่ละภาพในการปรับแต่งเก็บการแก้ไขก่อนหน้าไว้
develop-reset-accept = รีเซ็ตการแก้ไข

# The presets panel and its save and manage dialogs.
develop-presets-title = พรีเซ็ต
develop-save-as-preset = บันทึกเป็นพรีเซ็ต…
develop-save-as-preset-hint = บันทึกการปรับแต่งและลุคสำหรับภาพอื่น
develop-save-as-preset-disabled-hint = ภาพนี้ไม่มีการปรับแต่งให้บันทึก
develop-rename-or-delete = เปลี่ยนชื่อหรือลบ…
develop-no-presets = ไม่มีพรีเซ็ตที่บันทึก
develop-save-preset-title = บันทึกเป็นพรีเซ็ต
develop-preset-name-hint = ชื่อ
develop-preset-replace-warning = การดำเนินการนี้แทนที่พรีเซ็ตที่มีชื่อเดียวกัน
develop-action-save = บันทึก
develop-action-replace = แทนที่
develop-action-rename = เปลี่ยนชื่อ
develop-action-delete = ลบ
develop-action-close = ปิด
develop-action-import = นำเข้า…
develop-action-export = ส่งออก…
develop-action-export-all = ส่งออกทั้งหมด…
develop-status-preset-saved = บันทึกพรีเซ็ต "{ $name }" แล้ว
develop-status-preset-renamed = เปลี่ยนชื่อพรีเซ็ตเป็น "{ $name }" แล้ว
develop-status-preset-name-taken = มีพรีเซ็ตชื่อนี้อยู่แล้ว
develop-error-preset-rename = เปลี่ยนชื่อพรีเซ็ตไม่สำเร็จ: { $technical-details }
develop-status-preset-deleted = ลบพรีเซ็ต "{ $name }" แล้ว
develop-error-import-presets-save = บันทึกพรีเซ็ตนำเข้าไม่สำเร็จ: { $technical-details }
develop-error-presets-save = บันทึกพรีเซ็ตไม่สำเร็จ: { $technical-details }
develop-setting-count = { $count } การตั้งค่า
develop-manage-empty = ไม่มีอะไรบันทึก
develop-rename-disabled-hint = ป้อนชื่อที่ยังไม่ได้ใช้

# Layer templates.
develop-add-layer-template-menu = เพิ่มเทมเพลตเลเยอร์
develop-templates-menu = เทมเพลต
develop-templates-menu-hint = ใช้เลเยอร์เดียวกันในหลายภาพ
develop-no-templates = ยังไม่มีเทมเพลต
develop-save-as-template = บันทึกเป็นเทมเพลต…
develop-save-as-template-hint = บันทึกเลเยอร์พร้อมมาสก์เพื่อใช้ในภาพอื่น
develop-save-as-template-disabled-hint = ภาพนี้ไม่มีเลเยอร์
develop-manage-templates = จัดการเทมเพลต…
develop-template-add-hint = เพิ่ม { $count } เลเยอร์
develop-layer-count = { $count } เลเยอร์
develop-mask-doubt-hint = { $doubt ->
    [painted] มาสก์นี้ระบายสำหรับภาพอื่น ตรวจสอบว่าเข้ากันหรือไม่
    [found-subject] ค้นหาสิ่งนี้ในภาพนี้อีกครั้ง ตรวจสอบว่าเป็นพื้นที่ที่ถูกต้อง
   *[missing-subject] ไม่พบสิ่งที่เหมาะสมในภาพนี้ เลเยอร์จึงถูกซ่อน เลือกพื้นที่ แล้วแสดงเลเยอร์
}.{ "\u000A" }คลิกเพื่อลบเครื่องหมายนี้
develop-status-layers-added = เพิ่ม { $added } เลเยอร์แล้ว{ $missing-kind ->
    [zero] { "" }
   *[nonzero] { ". " }{ $missing } เลเยอร์ที่ไม่มีพื้นที่ตรงกันถูกซ่อน
}{ $check-kind ->
    [zero] { "" }
   *[nonzero] { ". " }ตรวจสอบมาสก์ที่ทำเครื่องหมาย ⚠
}
develop-layer-templates-title = เทมเพลตเลเยอร์
develop-status-template-saved = บันทึกเทมเพลต "{ $name }" แล้ว
develop-status-template-renamed = เปลี่ยนชื่อเทมเพลตเป็น "{ $name }" แล้ว
develop-status-template-deleted = ลบเทมเพลต "{ $name }" แล้ว
develop-status-no-layers-to-save = ไม่มีเลเยอร์ให้บันทึก
develop-error-template-save = บันทึกเทมเพลตไม่สำเร็จ: { $technical-details }
develop-error-templates-save = บันทึกเทมเพลตไม่สำเร็จ: { $technical-details }
develop-error-templates-import = นำเข้าเทมเพลตเลเยอร์ไม่สำเร็จ: { $technical-details }
develop-status-templates-imported = นำเข้า { $count } เทมเพลตจาก { $path } แล้ว{ $renamed-kind ->
    [zero] { "" }
   *[nonzero] { ". " }เปลี่ยนชื่อที่ขัดแย้งกัน ชื่อสุดท้าย: { $names }
}{ $mask-check-kind ->
    [zero] { "" }
   *[nonzero] { ". " }ตรวจสอบมาสก์ที่ทำเครื่องหมาย ⚠ หลังจากใช้
}
develop-status-template-gone = เทมเพลตไม่ได้บันทึกอีกต่อไป
develop-status-templates-exported = ส่งออก { $count } เทมเพลตไปยัง { $path } แล้ว
develop-error-templates-export = ส่งออกเทมเพลตเลเยอร์ไม่สำเร็จ: { $technical-details }
develop-status-adding-template = กำลังเพิ่ม "{ $name }”…
develop-status-adding-template-to = กำลังเพิ่ม "{ $name }" ลงใน { $count } ภาพ…
develop-error-add-layers = เพิ่มเลเยอร์ไม่สำเร็จ: { $technical-details }
develop-status-templates-added = เพิ่มเลเยอร์ลงใน { $changed } ภาพแล้ว{ $check-kind ->
    [zero] { "" }
   *[nonzero] { ". " }ตรวจสอบมาสก์ของ { $check } ภาพในการปรับแต่ง ทำเครื่องหมาย ⚠
}{ $failed-kind ->
    [zero] { "" }
   *[nonzero] { ". " }{ $failed } ภาพล้มเหลว
}
develop-template-file-filter = เทมเพลตเลเยอร์
develop-save-template-title = บันทึกเลเยอร์เป็นเทมเพลต
develop-template-name-hint = ชื่อ เช่น ภาพบุคคล
develop-template-only-selected = เฉพาะที่เลือก ({ $count })
develop-template-whole-stack = ทั้งสแตก ({ $count })
develop-template-masks-note = มาสก์ถูกบันทึกด้วย Subject ผู้คน และท้องฟ้าจะถูกค้นหาใหม่ในทุกภาพ
develop-template-replace-warning = การดำเนินการนี้แทนที่เทมเพลตที่มีชื่อเดียวกัน

# The lens panel.
develop-lens-correct = แก้ไขเลนส์
develop-lens-correct-hint = ปิดเพื่อเปรียบเทียบ เก็บการตั้งค่าไว้
develop-lens-profile-title = โปรไฟล์
develop-lens-manual-title = ด้วยตนเอง
develop-lens-reset = รีเซ็ต
develop-lens-fringes-title = ขอบสีที่ขอบสว่าง
develop-lens-zoom-hint = ซูม 100% เพื่อตัดสิน
develop-lens-applies-hint = ใช้กับทั้งภาพ ก่อนเลเยอร์ทั้งหมด
develop-lens-distortion = ความบิดเบือน
develop-lens-corners = มุม
develop-lens-red-cyan = แดง / ฟ้า
develop-lens-blue-yellow = น้ำเงิน / เหลือง
develop-lens-purple = ม่วง
develop-lens-green = เขียว
develop-lens-use-profile = ใช้โปรไฟล์เลนส์
develop-lens-use-profile-hint = จาก Lensfun โปรไฟล์ XML ที่นำเข้า หรือจากภาพเอง
develop-lens-choose = เลือกเลนส์…
develop-lens-import-hint = นำเข้าโปรไฟล์เลนส์ Lensfun XML หรือ XML.GZ
develop-lens-source-database = ฐานข้อมูล
develop-lens-source-database-hint = จาก Lensfun หรือจากโปรไฟล์ที่คุณนำเข้า
develop-lens-source-embedded = จากภาพ
develop-lens-source-embedded-hint = จัดเก็บในภาพโดยกล้อง
develop-lens-found = พบ: { $name }
develop-lens-photo-contains-profile = ภาพมีโปรไฟล์
develop-lens-not-found = { $stored-kind ->
    [known] ไม่พบแน่นอน: { $lens }
   *[unknown] ภาพไม่มีชื่อเลนส์
}
develop-lens-finished-photo-hint = กล้องหลายตัวแก้ไขภาพที่เสร็จแล้ว ตรวจสอบเส้นตรงก่อน
develop-lens-search-hint = ค้นหา เช่น: 24-70 2.8
develop-lens-choice-name = { $source ->
    [imported] { $name } (นำเข้า)
   *[lensfun] { $name }
}
develop-lens-search-count = { $found-kind ->
    [none] ไม่พบเลนส์
    [some] พบ { $count }
   *[capped] แสดง { $shown } จาก { $count }
}
develop-lens-focal-length-hint = ความยาวโฟกัส
develop-lens-aperture-hint = รูรับแสง จำเป็นเพื่อแก้ไขมุมมืด
develop-lens-amount-missing-hint = { $profile-kind ->
    [embedded] ภาพไม่มีค่านี้ หรือไม่ใช่ในรูปแบบที่รู้จัก
   *[database] ไม่ได้วัดสำหรับเลนส์นี้
}
develop-lens-remove-fringes = ลบขอบสี
develop-error-lens-correction = ใช้การแก้ไขเลนส์นี้ไม่ได้: { $technical-details }
develop-status-lens-profile-unusable = ใช้โปรไฟล์เลนส์นี้กับภาพนี้ไม่ได้
develop-error-lens-profiles-import = นำเข้าโปรไฟล์เลนส์ไม่สำเร็จ: { $technical-details }
develop-lens-file-filter = โปรไฟล์ Lensfun XML
develop-status-lens-profile-already-imported = นำเข้าไฟล์โปรไฟล์เลนส์นี้แล้ว
develop-status-lens-profiles-imported = นำเข้า { $added } รายการโปรไฟล์เลนส์แล้ว{ $renamed-shape ->
    [none] { "" }
    [one] { "; เปลี่ยนชื่อ " }"{ $old-1 }" → "{ $new-1 }"
    [two] { "; เปลี่ยนชื่อ " }"{ $old-1 }" → "{ $new-1 }", "{ $old-2 }" → "{ $new-2 }"
    [three] { "; เปลี่ยนชื่อ " }"{ $old-1 }" → "{ $new-1 }", "{ $old-2 }" → "{ $new-2 }", "{ $old-3 }" → "{ $new-3 }"
   *[more] { "; เปลี่ยนชื่อ " }"{ $old-1 }" → "{ $new-1 }", "{ $old-2 }" → "{ $new-2 }", "{ $old-3 }" → "{ $new-3 }" และอีก { $more }
}

# The look panel.
develop-look-profile-label = โปรไฟล์กล้อง
develop-look-profile-label-hint = แสงที่กล้องวัดได้กลายเป็นสีอย่างไร
develop-look-profile-not-used = ⚠ ไม่ได้ โปรไฟล์: { $technical-details }
develop-look-default-for-camera = ใช้สำหรับภาพใหม่จาก { $camera }
develop-look-group = { $group ->
    [color] สี
    [film] ฟิล์ม
    [cinema] ภาพยนตร์
    [black-white] ขาวดำ
   *[imported] นำเข้า
}
develop-look-empty-hint = นำเข้าตารางสี (.cube) เพื่อใช้ที่นี่
develop-look-import-button-hint = ตารางสี (.cube) และโปรไฟล์กล้อง (.dcp)
develop-look-not-used = ⚠ ไม่ได้ "{ $name }": { $technical-details }
develop-look-amount = ปริมาณ
develop-look-none = ไม่มี
develop-look-section-title = { $look-kind ->
    [none] ลุค
   *[some] ลุค: { $name }
}
develop-look-remove-from-list = ลบจากรายการ
develop-look-remove-hint = ลบ "{ $name }" ออกจากรายการ ภาพที่ใช้ยังคงเดิม และคุณนำเข้าอีกครั้งได้
develop-error-look-previews = แสดงลุคไม่สำเร็จ: { $technical-details }
develop-error-look-list-store = จัดเก็บรายการลุคไม่สำเร็จ: { $technical-details }
develop-error-look-import = นำเข้าลุคไม่สำเร็จ: { $technical-details }
develop-status-look-imported = { $kind ->
    [look] นำเข้าลุค "{ $name }" แล้ว
    [profile-camera] นำเข้าโปรไฟล์ "{ $name }" สำหรับ { $camera } แล้ว
   *[profile] นำเข้าโปรไฟล์ "{ $name }" แล้ว
}
develop-look-file-filter = ลุคและโปรไฟล์กล้อง

# The Layers panel, the area tools, the people tool, and the node view.
develop-layers-add-menu = + เลเยอร์
develop-layers-add-question = ควรเปลี่ยนพื้นที่ใด?
develop-layers-whole-photo = ทั้งภาพ
develop-layers-add-menu-hint = เพิ่มเลเยอร์พร้อมการปรับแต่งทั้งหมด สำหรับทั้งภาพหรือบางส่วน
develop-layers-action-group = จัดกลุ่ม
develop-layers-action-duplicate = ทำซ้ำ
develop-layers-action-ungroup = ยกเลิกกลุ่ม
develop-layers-save-as-template = บันทึกเป็นเทมเพลต…
develop-layers-group-hint = จัดกลุ่มเลเยอร์ที่เลือก
develop-layers-duplicate-hint = ทำซ้ำเลเยอร์ที่เลือก
develop-layers-delete-hint = ลบเลเยอร์ที่เลือก
develop-layers-select-first-hint = เลือกเลเยอร์ก่อน
develop-layers-nodes-toggle = โหนด
develop-layers-nodes-toggle-hint = แสดงเลเยอร์และมาสก์เป็นโหนดที่เชื่อมต่อ เพื่อย้ายมาสก์ระหว่างเลเยอร์
develop-layers-background-hint = ปรับทั้งภาพ
develop-layers-show-hide = แสดงหรือซ่อน
develop-layers-group-visibility-hint = { $collapsed-kind ->
    [collapsed] แสดงเลเยอร์ในกลุ่มนี้
   *[expanded] ซ่อนเลเยอร์ในกลุ่มนี้
}
develop-layers-color-tag-hint = เปลี่ยนสี
develop-layers-move-down-hint = ย้ายลง
develop-layers-move-up-hint = ย้ายขึ้น
develop-layers-name-hint = ดับเบิลคลิกเพื่อเปลี่ยนชื่อ คลิกขวาสำหรับเพิ่มเติม{ "\u000A" }{ $modifiers }+คลิก และ Shift+คลิก เลือกหลายเลเยอร์
develop-layers-opacity = ความทึบแสง
develop-layers-blend-mode = โหมดผสม
develop-layers-group-count = กลุ่มที่มี { $count } เลเยอร์
develop-layers-add-for = เพิ่มเลเยอร์สำหรับ

# The mask section, the mask shape settings, and the brush settings.
develop-layers-add-area-menu = + พื้นที่
develop-layers-add-area-hint = เพิ่มพื้นที่ลงในมาสก์ของเลเยอร์นี้
develop-layers-show-mask = แสดงมาสก์
develop-layers-show-mask-hint = ระบายพื้นที่มาสก์เป็นสีแดง เลเยอร์ที่ไม่มีการเปลี่ยนแปลงจะแสดงเสมอ
develop-layers-whole-photo-mask-note = เลเยอร์เปลี่ยนทั้งภาพ
develop-layers-edit-mask-hint = แก้ไขมาสก์นี้
develop-layers-remove-hint = ลบ
develop-layers-feather = ขอบนุ่ม
develop-layers-edge-smoothness = ความนุ่มนวลของขอบ
develop-layers-edge-smoothness-hint = ละเว้นสัญญาณรบกวนและพื้นผิวละเอียดในช่วงความสว่างและสี
develop-layers-density = ความหนาแน่น
develop-layers-invert = กลับด้าน
develop-layers-linear-gradient-note = ลากที่จับบนภาพ เอฟเฟกต์เต็มเริ่มที่สีเขียว
develop-layers-radial-gradient-note = ลากที่จับบนภาพ: สีเขียวย้าย สีแดงปรับขนาด สีน้ำเงินหมุน
develop-layers-brush-paint = ระบาย
develop-layers-brush-paint-hint = เพิ่มลงในมาสก์
develop-layers-brush-erase = ลบ
develop-layers-brush-erase-hint = ลบออกจากมาสก์ (หรือกด Alt ขณะระบาย)
develop-layers-brush-clear = ล้าง
develop-layers-darkest = มืดที่สุด
develop-layers-brightest = สว่างที่สุด
develop-layers-smoothness = ความนุ่มนวล
develop-layers-pick-from-photo = เลือกจากภาพ
develop-layers-pick-luminance-hint = คลิกที่ภาพเพื่อเลือกความสว่างที่นั่น
develop-layers-subject-note = เลือกตามสี หากขาดบางอย่าง วาดกรอบอีกกรอบด้วยเครื่องมือ Subject หรือระบายด้วยแปรง
develop-layers-sky-note = หากขาดหรือเกิน เพิ่มแปรง
develop-layers-brush-size = ขนาด
develop-layers-brush-hardness = ความแข็ง
develop-layers-brush-strength = ความแรง
develop-layers-pen-pressure = แรงกดปากกา
develop-layers-brush-note = ลากบนภาพเพื่อระบาย [ และ ] เปลี่ยนขนาด

# The area tools.
develop-areas-remove-color-hint = คลิกเพื่อลบ
develop-areas-pick-color-hint = คลิกที่สีในภาพ Shift+คลิก เพิ่มสีอื่น
develop-areas-tolerance = ความคลาดเคลื่อน
develop-canvas-note = { $note ->
    [camera-jpeg] JPEG ของกล้อง
    [before] ก่อน
    [guides] วาดเส้นตามขอบที่ควรเป็นแนวตั้งหรือแนวนอน
    [repair] คลิกที่จุดหรือตาแดง หรือระบายทับ
    [brush-dodge] ระบายเพื่อให้สว่างขึ้น Alt เอาคืน
    [brush-burn] ระบายเพื่อให้มืดลง Alt เอาคืน
    [brush] ระบาย Alt ลบ
    [linear] ลากจากเอฟเฟกต์เต็มไปยังที่สิ้นสุด
    [radial] ลากจากจุดศูนย์กลางไปยังขอบ
    [luminance] คลิกที่ความสว่างเพื่อเลือก
    [range-color] คลิกที่สีเพื่อเลือก Shift+คลิก เพิ่มสีอื่น
    [hue] คลิกที่สี หรือเลือกในวงล้อสี
    [subject] ลากกรอบรอบ Subject ทั้งหมด
    [mixer-color] คลิกที่สีเพื่อเปลี่ยน
    [grey] คลิกที่สิ่งที่ควรเป็นสีเทา
   *[color-chart] ย้ายมุมไปยัง 24 แพตช์สี
}

# The people tool and the retouch menu.
develop-person-part-name = { $part ->
    [person] ทั้งคน
    [head] ศีรษะ
    [hair] ผม
    [clothes] เสื้อผ้า
    [face-skin] ผิวหน้า
    [body-skin] ผิวกาย
    [eyes] ตา
    [irises] ม่านตา
    [eyebrows] คิ้ว
    [lips] ริมฝีปาก
   *[teeth] ฟัน
}
develop-person-part-hint = { $part ->
    [person] พร้อมเสื้อผ้าและสิ่งที่ถือ
    [head] ผม ใบหน้า หมวก และแว่นตา โดยไม่มีคอ
    [hair] รวมเครา หากยาว
    [clothes] ทุกสิ่งที่สวม
    [face-skin] ไม่มีตา คิ้ว และปาก เช่น เพื่อทำให้เรียบ
    [body-skin] คอ แขน มือ และขา
    [eyes] ทุกสิ่งระหว่างเปลือกตาของตาทั้งสองข้าง
    [irises] ส่วนที่มีสีของตาทั้งสองข้าง พร้อมรูม่านตา
    [eyebrows] คิ้วทั้งสองข้าง
    [lips] ไม่มีด้านในปาก
   *[teeth] ด้านในของปากที่เปิด
}
develop-people-name = ผู้คน
develop-people-retouch-label = รีทัช
develop-people-remove-blemishes = ลบตำหนิ
develop-people-remove-blemishes-hint = ซ่อมแซมสิวและจุดเล็กๆ บนใบหน้า จากนั้นคุณเปลี่ยนแต่ละการซ่อมแซมได้
develop-people-remove-red-eyes = ลบตาแดง
develop-people-remove-red-eyes-hint = ทำรูม่านตาที่แดงจากแฟลชให้มืด
develop-retouch-name = { $retouch ->
    [smooth-skin] ผิวเรียบ
    [brighten-eyes] ทำให้ตาสว่าง
   *[whiten-teeth] ทำให้ฟันขาว
}
develop-retouch-hint = { $retouch ->
    [smooth-skin] เพิ่มเลเยอร์ที่ทำผิวสม่ำเสมอขึ้นและเก็บรูขุมขน เปลี่ยนในแท็บรายละเอียด
    [brighten-eyes] เพิ่มเลเยอร์ที่ทำให้ตาทั้งหมดสว่างและชัดขึ้น
   *[whiten-teeth] เพิ่มเลเยอร์ที่ทำให้ฟันสว่างและเหลืองน้อยลง
}
develop-people-choose = เลือกผู้คน…
develop-people-choose-hint = ค้นหาผู้คนในภาพนี้อีกครั้ง เพื่อเลือกเฉพาะบางคน
develop-people-everyone = ทุกคน
develop-people-everyone-hint = เลือกส่วนเหล่านี้ของผู้คนทั้งหมด
develop-people-person-hint = เลือกเฉพาะคนนี้ คลิกที่คนอื่นเพื่อเพิ่ม
develop-people-person-number = คนที่ { $number }

# The node view.
develop-nodes-title = โหนด
develop-nodes-photo = ภาพ
develop-nodes-look = ลุค
develop-nodes-result = ผลลัพธ์
develop-nodes-mask = มาสก์
develop-nodes-drag-layer-hint = ลากไปยังเลเยอร์อื่นเพื่อเปลี่ยนลำดับ
develop-nodes-drag-mask-hint = ลากไปยังเลเยอร์อื่นเพื่อใช้ที่นั่น หากมีมาสก์ จะแลกเปลี่ยนกัน
develop-nodes-summary-two = { $first } · { $second }
develop-nodes-summary-three = { $first } · { $second } · { $third }
develop-nodes-layer-count = { $count } เลเยอร์
develop-nodes-mask-empty = ว่าง
develop-nodes-mask-summary = { $shape } + { $count }

# Shared selects of the layers and mask UI.
develop-blend-mode-name = { $mode ->
    [normal] ปกติ
    [multiply] Multiply
    [screen] Screen
    [overlay] Overlay
    [soft-light] SoftLight
    [hard-light] HardLight
    [color] สี
    [luminosity] Luminosity
    [hue] เฉดสี
    [saturation] ความอิ่มตัว
    [difference] Difference
    [lighter-color] LighterColor
   *[darker-color] DarkerColor
}
develop-mask-combine-name = { $combine ->
    [add] เพิ่ม
    [subtract] ลบ
   *[intersect] ตัดกัน
}
develop-mask-shape-name = { $shape ->
    [linear-gradient] เกรเดียนต์เชิงเส้น
    [radial-gradient] เกรเดียนต์วงกลม
    [brightness-range] ช่วงความสว่าง
    [color-range] ช่วงสี
    [color-wheel] วงล้อสี
    [brush] แปรง
    [subject] Subject
    [people] { $parts }
    [sky] ท้องฟ้า
    [ai-subject] AI Subject
   *[ai-sky] AI Sky
}

# Statuses of the layers, areas, people, and nodes.
develop-status-layers-deleted = ลบ { $count } เลเยอร์แล้ว
develop-status-layers-duplicated = ทำซ้ำ { $count } เลเยอร์แล้ว
develop-status-layers-grouped = จัดกลุ่ม { $count } เลเยอร์แล้ว
develop-status-group-dissolved = ยกเลิกกลุ่มแล้ว
develop-status-layer-added = เพิ่มเลเยอร์แล้ว: { $name }
develop-status-looking-for-subject = กำลังค้นหา Subject…
develop-status-subject-selected = เลือก Subject แล้ว ปรับปรุงด้วยกรอบเพิ่มเติมหรือแปรง
develop-status-looking-for-sky = กำลังค้นหาท้องฟ้า…
develop-status-sky-selected = เลือกท้องฟ้าแล้ว ปรับปรุงด้วยแปรง
develop-status-looking-for-people = กำลังค้นหาผู้คน…
develop-status-faces-found = { $found-kind ->
    [none] ไม่พบใบหน้า
    [one] พบใบหน้าหนึ่งใบหน้า
   *[many] พบ { $count } ใบหน้า
}
develop-status-no-face-found = ไม่พบใบหน้า ตรวจสอบว่าสิ่งที่ถูกต้องถูกเลือก
develop-status-parts-selected = เลือกแล้ว: { $name } เลือกส่วนเพิ่มเติมทางขวา
develop-status-mask-moved = { $moved-kind ->
    [exchanged] แลกเปลี่ยนมาสก์ของทั้งสองเลเยอร์แล้ว
   *[moved] ย้ายมาสก์ไปยังเลเยอร์อื่นแล้ว
}

# Errors of the layers, areas, people, and nodes.
develop-error-layers-delete = ลบเลเยอร์ไม่สำเร็จ: { $technical-details }
develop-error-layers-duplicate = ทำซ้ำเลเยอร์ไม่สำเร็จ: { $technical-details }
develop-error-layers-toggle = สลับเลเยอร์ไม่สำเร็จ: { $technical-details }
develop-error-layers-group = จัดกลุ่มเลเยอร์ไม่สำเร็จ: { $technical-details }
develop-error-layers-ungroup = ยกเลิกกลุ่มไม่สำเร็จ: { $technical-details }
develop-error-layer-toggle = สลับเลเยอร์ไม่สำเร็จ: { $technical-details }
develop-error-layer-move = ย้ายเลเยอร์ไม่สำเร็จ: { $technical-details }
develop-error-layer-color-tag = ตั้งแท็กสีไม่สำเร็จ: { $technical-details }
develop-error-layer-thumbnail = เรนเดอร์ภาพย่อเลเยอร์ไม่สำเร็จ: { $technical-details }
develop-error-layer-rename = เปลี่ยนชื่อเลเยอร์ไม่สำเร็จ: { $technical-details }
develop-error-layer-opacity = ตั้งความทึบแสงไม่สำเร็จ: { $technical-details }
develop-error-layer-blend-mode = ตั้งโหมดผสมไม่สำเร็จ: { $technical-details }
develop-error-layer-adjustments = เปลี่ยนการปรับแต่งไม่สำเร็จ: { $technical-details }
develop-error-mask-combine = ตั้งโหมดรวมไม่สำเร็จ: { $technical-details }
develop-error-mask-remove = ลบมาสก์ไม่สำเร็จ: { $technical-details }
develop-error-mask-feather = ตั้งขอบนุ่มไม่สำเร็จ: { $technical-details }
develop-error-mask-edge-smoothness = ตั้งความนุ่มนวลของขอบไม่สำเร็จ: { $technical-details }
develop-error-mask-density = ตั้งความหนาแน่นไม่สำเร็จ: { $technical-details }
develop-error-mask-invert = กลับด้านมาสก์ไม่สำเร็จ: { $technical-details }
develop-error-mask-change = เปลี่ยนมาสก์ไม่สำเร็จ: { $technical-details }
develop-error-mask-clear-strokes = ล้างเส้นไม่สำเร็จ: { $technical-details }
develop-error-mask-add = เพิ่มมาสก์ไม่สำเร็จ: { $technical-details }
develop-error-layer-add = เพิ่มเลเยอร์ไม่สำเร็จ: { $technical-details }
develop-error-range-color-pick = เลือกสีช่วงไม่สำเร็จ: { $technical-details }
develop-error-nothing-selected = ไม่ได้เลือกอะไร: { $technical-details }
develop-error-nothing-changed = ไม่มีอะไรเปลี่ยนแปลง: { $technical-details }
develop-error-mask-move = ย้ายมาสก์ไม่สำเร็จ: { $technical-details }

# The crop tool.
develop-crop-ratio-label = อัตราส่วน
develop-crop-ratio-free = อิสระ
develop-crop-ratio-original = ต้นฉบับ
develop-crop-swap = สลับ
develop-crop-swap-hint = สลับความกว้างและความสูง
develop-crop-straighten = ทำตรง
develop-crop-perspective-vertical = แนวตั้ง
develop-crop-perspective-horizontal = แนวนอน
develop-crop-turn-left = ⟲ ซ้าย
develop-crop-turn-left-hint = หมุน 90° ทวนเข็มนาฬิกา
develop-crop-turn-right = ⟳ ขวา
develop-crop-turn-right-hint = หมุน 90° ตามเข็มนาฬิกา
develop-crop-flip = พลิก
develop-crop-flip-hint = สลับซ้ายและขวา
develop-crop-reset = รีเซ็ต
develop-crop-reset-hint = แสดงทั้งภาพตามที่ถ่าย
develop-done = เสร็จ
develop-crop-done-hint = ปิดเครื่องมือครอป (Enter)
develop-crop-straighten-by-lines = ทำตรงด้วยเส้น
develop-crop-upright-name = { $upright ->
    [level] ระดับ
    [vertical] แนวตั้ง
   *[full] เต็ม
}
develop-crop-upright-hint = { $upright ->
    [level] หมุนภาพเท่านั้น ตามเส้นที่พบในภาพ
    [vertical] ทำให้กำแพงและเส้นแนวตั้งอื่นขนานกัน ตามเส้นที่พบในภาพ
   *[full] ทำให้เส้นแนวตั้งและแนวนอนขนานกัน ตามเส้นที่พบในภาพ
}
develop-crop-draw-lines = วาดเส้น
develop-crop-draw-lines-hint = วาดตามขอบที่ควรเป็นแนวตั้งหรือแนวนอน เส้นหนึ่งเส้นหมุนภาพ สองเส้นประเภทเดียวกันแก้ไขมุมมองด้วย
develop-crop-remove-lines = ลบเส้น
develop-crop-remove-lines-hint = ภาพคงเดิม
develop-status-crop-line-too-strong = เส้นนี้ต้องการการแก้ไขที่แรงเกินไป
develop-status-looking-for-lines = กำลังค้นหาเส้น…
develop-status-photo-straightened = ทำภาพตรงแล้ว

# The repair tool.
develop-error-repairs-place = วางการซ่อมแซมไม่สำเร็จ: { $technical-details }
develop-error-repair-move = ย้ายการซ่อมแซมไม่สำเร็จ: { $technical-details }
develop-error-repair-source-move = ย้ายต้นทางไม่สำเร็จ: { $technical-details }
develop-error-nothing-repaired = ไม่ได้ซ่อมแซมอะไร: { $technical-details }
develop-error-repair-delete = ลบการซ่อมแซมไม่สำเร็จ: { $technical-details }
develop-status-repair-deleted = ลบการซ่อมแซมแล้ว
develop-error-repair-change = เปลี่ยนการซ่อมแซมไม่สำเร็จ: { $technical-details }
develop-repair-selected = การซ่อมแซม { $number } จาก { $count }
develop-repair-new = การซ่อมแซมใหม่
develop-repair-kind-name = { $kind ->
    [heal] Heal
    [clone] Clone
   *[red-eye] ตาแดง
}
develop-repair-kind-hint = { $kind ->
    [heal] ใช้โครงสร้างของส่วนอื่น พร้อมสีและความสว่างรอบจุด
    [clone] คัดลอกส่วนอื่นตามที่เป็น
   *[red-eye] ทำรูม่านตาที่แดงให้มืด ทุกอย่างอื่นในวงกลมคงเดิม
}
develop-repair-size = ขนาด
develop-repair-softness = ความนุ่ม
develop-repair-other-source = ต้นทางอื่น
develop-repair-other-source-hint = ใช้ส่วนอื่นของภาพ ลากวงกลมสีขาวได้ด้วย
develop-repair-delete-hint = ลบการซ่อมแซมนี้
develop-repair-delete-all = ลบทั้งหมด
develop-error-repairs-delete = ลบการซ่อมแซมไม่สำเร็จ: { $technical-details }
develop-status-repairs-deleted = ลบ { $count } การซ่อมแซมแล้ว
develop-repair-note = การซ่อมแซมเปลี่ยนภาพใต้เลเยอร์และการปรับแต่งทั้งหมด

# The repair search.
develop-repair-search-dust = ฝุ่น
develop-repair-search-sensitivity = ความไว
develop-repair-search-dust-hint = ซ่อมแซมจุดมืดเล็กๆ บนพื้นที่เรียบ เช่น ในท้องฟ้า
develop-repair-search-find-dust = ค้นหาฝุ่น
develop-repair-search-skin = ผิว
develop-repair-search-blemishes-hint = ซ่อมแซมสิวและจุดเล็กๆ บนใบหน้า ไฝมืดคงอยู่ คลิกที่วงกลมเพื่อเปลี่ยนหรือลบการซ่อมแซม
develop-repair-search-find-blemishes = ค้นหาตำหนิ
develop-repair-search-eyes = ตา
develop-repair-search-red-eyes-hint = ทำรูม่านตาที่แดงจากแฟลชให้มืด หากต้องการแก้ไขด้วยตนเอง เลือกตาแดงด้านบนและคลิกที่ตา
develop-repair-search-find-red-eyes = ค้นหาตาแดง
develop-repair-search-all = การซ่อมแซมทั้งหมด
develop-repair-search-copy = คัดลอก
develop-repair-search-copy-hint = สำหรับภาพอื่นที่มีฝุ่นเดียวกัน หากต้องการวางลงในหลายภาพ เลือกในคลังภาพและคลิกขวาที่ภาพหนึ่ง
develop-repair-search-paste = วาง
develop-repair-search-paste-hint = ซ่อมแซมตำแหน่งเดียวกันของเซ็นเซอร์กล้องในภาพนี้
develop-status-looking-for-dust = กำลังค้นหาฝุ่น…
develop-status-looking-for-blemishes = กำลังค้นหาตำหนิ…
develop-status-looking-for-red-eyes = กำลังค้นหาตาแดง…
develop-status-pasting-repairs = กำลังวางการซ่อมแซม…
develop-status-no-repairs-to-copy = ไม่มีอะไรให้คัดลอก ตาแดงอยู่ที่ตำแหน่งอื่นในภาพอื่น
develop-status-repairs-copied = คัดลอก { $count } การซ่อมแซมแล้ว
develop-error-repairs-find = ค้นหาการซ่อมแซมไม่สำเร็จ: { $technical-details }
develop-status-no-red-eyes-found = ไม่พบตาแดง
develop-status-no-red-eyes-found-with-outside = ไม่พบตาแดง { $outside } ไม่เข้ากับภาพนี้
develop-status-nothing-new-to-repair = ไม่มีอะไรใหม่ให้ซ่อมแซม
develop-status-nothing-new-to-repair-with-outside = ไม่มีอะไรใหม่ให้ซ่อมแซม { $outside } ไม่เข้ากับภาพนี้
develop-status-repairs-added = เพิ่ม { $count } การซ่อมแซมแล้ว
develop-status-repairs-added-with-outside = เพิ่ม { $count } การซ่อมแซมแล้ว { $outside } ไม่เข้ากับภาพนี้
develop-status-repairing-photos = กำลังซ่อมแซม { $count } ภาพ…
develop-error-repairs-paste = วางการซ่อมแซมไม่สำเร็จ: { $technical-details }
develop-status-repairs-pasted = ซ่อมแซม { $changed } ภาพแล้ว
develop-status-repairs-pasted-with-outside = ซ่อมแซม { $changed } ภาพแล้ว { $outside } การซ่อมแซมไม่เข้ากัน
develop-status-repairs-pasted-with-failed = ซ่อมแซม { $changed } ภาพแล้ว { $failed } ภาพล้มเหลว
develop-status-repairs-pasted-with-outside-and-failed = ซ่อมแซม { $changed } ภาพแล้ว { $outside } การซ่อมแซมไม่เข้ากัน { $failed } ภาพล้มเหลว

# The canvas and its zoom.
develop-canvas-zoom = { $kind ->
    [fit] พอดี { $percent }%
   *[scale] { $percent }%
}
develop-canvas-zoom-in-hint = ซูมเข้า (ล้อเลื่อน)
develop-canvas-fit-hint = พอดีหน้าต่าง (ดับเบิลคลิกภาพ)
develop-canvas-zoom-out-hint = ซูมออก (ล้อเลื่อน)
develop-canvas-choose-in-library = เลือกหนึ่งภาพในคลังภาพ

# The focus mode.
develop-focus-opening = { $name }  ·  กำลังเปิด…
develop-focus-zoom = { $name }  ·  { $zoom }
develop-focus-before = ก่อน
develop-focus-before-hint = แสดงภาพโดยไม่มีการแก้ไข
develop-focus-compare-hint = ยังไม่ได้แก้ไขซ้าย แก้ไขแล้วขวา
develop-focus-show-panels = แสดงแผงอีกครั้ง
develop-focus-exit = ออก
develop-focus-exit-hint = { $hint } หรือ Esc

# The focus points.
develop-focus-points-name = จุดโฟกัส
develop-focus-points-hint = แสดงตำแหน่งที่กล้องโฟกัส
develop-focus-points-unavailable = กล้องไม่ได้จัดเก็บจุดโฟกัสในภาพนี้

# The camera JPEG.
develop-camera-jpeg-name = JPEG ของกล้อง
develop-camera-jpeg-hint = แสดง JPEG ที่กล้องสร้าง โดยไม่มีการแก้ไขของคุณ
develop-camera-jpeg-opening = กำลังเปิด JPEG…
develop-error-camera-jpeg-cannot-show = แสดง JPEG ไม่ได้: { $technical-details }
develop-error-camera-jpeg-show = แสดง JPEG ไม่สำเร็จ: { $technical-details }

# The loupe.
develop-loupe-hint = ลากเพื่อดูส่วนอื่น หรือคลิกภาพ
develop-error-loupe-update = อัปเดตมุมมอง 100% ไม่สำเร็จ: { $technical-details }

# The filmstrip.
develop-filmstrip-empty = คลังภาพไม่แสดงภาพ
develop-filmstrip-position = { $position } จาก { $count }
develop-filmstrip-variant = { $name }, สำเนา { $variant }
develop-filmstrip-size = { $cropped ->
    [cropped] { $width } × { $height }, ครอปแล้ว
   *[neutral] { $width } × { $height }
}

# The Develop tool bar.
develop-tool-name = { $tool ->
    [cursor] เคอร์เซอร์
    [repair] ซ่อมแซม
    [gray] เทา
    [brush] แปรง
    [linear] เชิงเส้น
    [radial] วงกลม
    [brightness] ความสว่าง
    [color] สี
    [wheel] วงล้อ
    [subject] Subject
    [dodge] Dodge
    [sky] ท้องฟ้า
   *[filmstrip] ฟิล์มสตริป
}
develop-tool-cursor-help = เลือกเลเยอร์และลากที่จับมาสก์
develop-tool-repair-help = ลบฝุ่น ตำหนิ และเส้นบาง
develop-tool-grey-help = คลิกที่สิ่งที่ควรเป็นสีเทากลางเพื่อตั้งสมดุลสีขาว
develop-tool-dodge-help = Dodge และ burn: ระบายส่วนของภาพให้สว่างหรือมืดลง ทีละน้อย
develop-tool-compare-hint = มุมมองแยก: ยังไม่ได้แก้ไขซ้าย แก้ไขแล้วขวา ลากตัวแบ่ง
develop-tool-filmstrip-hint = แสดงภาพของคลังภาพด้านล่าง
develop-tool-export-hint = เพิ่มภาพที่เปิดอยู่ลงในคิวส่งออก
develop-tool-export-name = ส่งออก
develop-tool-mask-name = มาสก์
develop-tool-people-select-label = เลือก
develop-tool-brush-help = ระบายพื้นที่ที่เลเยอร์เปลี่ยน ({ $shortcut })
    เพิ่มลงในมาสก์ของเลเยอร์ที่เลือก หากเลือกพื้นหลัง จะสร้างเลเยอร์ ({ $command }+Z ลบออก)
develop-tool-brush-help-no-shortcut = ระบายพื้นที่ที่เลเยอร์เปลี่ยน
    เพิ่มลงในมาสก์ของเลเยอร์ที่เลือก หากเลือกพื้นหลัง จะสร้างเลเยอร์ ({ $command }+Z ลบออก)
develop-tool-linear-help = ลากบนภาพสำหรับเกรเดียนต์จากด้านหนึ่งไปอีกด้าน
    เพิ่มลงในมาสก์ของเลเยอร์ที่เลือก หากเลือกพื้นหลัง จะสร้างเลเยอร์ ({ $command }+Z ลบออก)
develop-tool-radial-help = ลากบนภาพสำหรับเกรเดียนต์วงกลม
    เพิ่มลงในมาสก์ของเลเยอร์ที่เลือก หากเลือกพื้นหลัง จะสร้างเลเยอร์ ({ $command }+Z ลบออก)
develop-tool-brightness-help = คลิกที่ภาพเพื่อเลือกทุกอย่างที่มีความสว่างนั้น
    เพิ่มลงในมาสก์ของเลเยอร์ที่เลือก หากเลือกพื้นหลัง จะสร้างเลเยอร์ ({ $command }+Z ลบออก)
develop-tool-color-help = คลิกที่ภาพเพื่อเลือกทุกอย่างที่มีสีนั้น
    เพิ่มลงในมาสก์ของเลเยอร์ที่เลือก หากเลือกพื้นหลัง จะสร้างเลเยอร์ ({ $command }+Z ลบออก)
develop-tool-wheel-help = เลือกช่วงสีในวงล้อสี
    เพิ่มลงในมาสก์ของเลเยอร์ที่เลือก หากเลือกพื้นหลัง จะสร้างเลเยอร์ ({ $command }+Z ลบออก)
develop-tool-subject-help = วาดกรอบรอบบางอย่างเพื่อเลือก
    เพิ่มลงในมาสก์ของเลเยอร์ที่เลือก หากเลือกพื้นหลัง จะสร้างเลเยอร์ ({ $command }+Z ลบออก)
develop-tool-sky-help = เลือกท้องฟ้า โดยไม่มีแสงสะท้อน
    เพิ่มลงในมาสก์ของเลเยอร์ที่เลือก หากเลือกพื้นหลัง จะสร้างเลเยอร์ ({ $command }+Z ลบออก)
develop-tool-people-help = รีทัชผู้คน หรือเลือกผม ผิว ตา หรือส่วนอื่น
    การเลือกเพิ่มลงในมาสก์ของเลเยอร์ที่เลือก หากเลือกพื้นหลัง จะสร้างเลเยอร์ ({ $command }+Z ลบออก)
develop-tool-mask-help = ระบายมาสก์ของเลเยอร์ที่เลือกเป็นสีแดง ({ $shortcut })
    เลเยอร์ที่ไม่มีการเปลี่ยนแปลงจะแสดงเสมอ
develop-tool-mask-help-no-shortcut = ระบายมาสก์ของเลเยอร์ที่เลือกเป็นสีแดง
    เลเยอร์ที่ไม่มีการเปลี่ยนแปลงจะแสดงเสมอ

# Print module.
print-no-photos = เลือกภาพในคลังภาพ หรือเปิดภาพในการปรับแต่งเพื่อพิมพ์
print-photos-not-loaded = โหลดภาพที่เลือกไม่ได้
print-photos-to-print = ภาพที่จะพิมพ์:
print-photo-number = ภาพ { $number }
print-save-as-pdf = บันทึกเป็น PDF…
print-print = พิมพ์
print-presets-title = พรีเซ็ต
print-my-presets = พรีเซ็ตของฉัน
print-save-as-preset = บันทึกเป็นพรีเซ็ต…
print-save-as-preset-hint = บันทึกการตั้งค่าปัจจุบันเพื่อใช้ใหม่
status-print-preset-deleted = ลบพรีเซ็ตพิมพ์ "{ $name }" แล้ว
error-print-presets-save = บันทึกพรีเซ็ตไม่สำเร็จ: { $technical-details }
status-print-preset-saved = บันทึกพรีเซ็ตพิมพ์ "{ $name }" แล้ว
print-preset-new-name = ชื่อใหม่ของ "{ $name }"
print-preset-name-label = ชื่อพรีเซ็ต
print-preset-name-taken = พรีเซ็ตอื่นมีชื่อนี้
status-print-preset-renamed = เปลี่ยนชื่อพรีเซ็ตพิมพ์เป็น "{ $name }" แล้ว
print-printer = เครื่องพิมพ์
print-no-printers = ไม่พบเครื่องพิมพ์ บันทึกเป็น PDF แทน
print-choose-printer = เลือกเครื่องพิมพ์
print-printer-default = { $name } (ค่าเริ่มต้น)
print-copies = สำเนา:
print-layout = เค้าโครง
print-template = เทมเพลต
print-layout-template = { $template ->
    [single-image] ภาพเดียว
    [contact-sheet] Contact Sheet
   *[picture-package] Picture Package
}
print-rotate-to-fit = หมุนให้พอดี
print-alignment = การจัดแนว
print-alignment-value = { $alignment ->
   *[center] กลาง
    [top-left] บนซ้าย
}
print-rows-prefix = { "แถว: " }
print-columns-prefix = { "คอลัมน์: " }
print-spacing-prefix = { "ระยะห่าง: " }
print-cells = เซลล์:
print-cell-size = { $width }×{ $height } มม.
print-add-cell = + เพิ่มเซลล์
print-page = หน้า
print-paper = กระดาษ
print-paper-custom = กำหนดเอง
print-orientation = การวางแนว
print-orientation-value = { $orientation ->
   *[portrait] แนวตั้ง
    [landscape] แนวนอน
}
print-margins = ระยะขอบ (มม.):
print-margin-side = { $side ->
    [top] { "บ " }
    [right] { "ข " }
    [bottom] { "ล " }
   *[left] { "ซ " }
}
print-output = ผลลัพธ์
print-dpi-prefix = { "DPI: " }
print-sharpening = เพิ่มความคม
print-sharpening-value = { $preset ->
    [none] ไม่มี
    [print-glossy] พิมพ์มันเงา
    [print-matte] พิมพ์ด้าน
   *[screen] หน้าจอ
}
print-sharpening-amount = ปริมาณ
print-nothing-to-preview = ไม่มีอะไรให้ดูตัวอย่าง
print-page-of = หน้า { $current } จาก { $total }
print-guides = เส้นนำทาง
print-choose-printer-first = เลือกเครื่องพิมพ์ก่อน
print-printer-gone = เครื่องพิมพ์หายไป เลือกเครื่องอื่น
print-file-filter-pdf = PDF
print-preset-changed-label = { "* " }{ $name }
print-preset-update = อัปเดตด้วยการตั้งค่าปัจจุบัน
print-preset-rename-menu = เปลี่ยนชื่อ…
print-preset-changed-hint = การตั้งค่าเปลี่ยนตั้งแต่นั้น คลิกเพื่อใช้พรีเซ็ตอีกครั้ง
print-preset-apply-hint = คลิกเพื่อใช้พรีเซ็ตนี้

# Export module.
export-format-dng = DNG (คัดลอกต้นฉบับ)
export-format-unknown = ไม่ทราบ
export-overwrite-policy = { $policy ->
   *[ask] ถาม
    [rename] เปลี่ยนชื่อ
    [skip] ข้าม
    [overwrite] เขียนทับ
}
export-status-wait-finished = รอจนกว่าการส่งออกปัจจุบันจะเสร็จ หรือหยุด
export-status-dropped = { $count } ภาพจากก่อนหน้า ยังไม่มีไฟล์: ไม่อยู่ในคิวอีกต่อไป
export-status-preset-missing = พรีเซ็ตส่งออก "{ $name }" ของโปรเจกต์ไม่มีอยู่อีกต่อไป
export-status-queued = { $filename }{ $copy-kind ->
    [zero] { "" }
   *[nonzero] , สำเนา { $copy }
} เพิ่มลงในคิวส่งออกแล้ว: { $count } ภาพ{ $project-kind ->
    [same] { "" }
    [folder] . โปรเจกต์ของภาพแรกตัดสินใจโฟลเดอร์และลายน้ำ
   *[different] . โปรเจกต์ของภาพแรกตัดสินใจลายน้ำ
}
export-status-queued-already = { $filename }{ $copy-kind ->
    [zero] { "" }
   *[nonzero] , สำเนา { $copy }
} อยู่ในคิวส่งออกแล้ว
export-status-left-over = เหลือ { $count } ภาพจากการส่งออกครั้งล่าสุด ล้างคิวเพื่อส่งออกภาพอื่น
export-queue-header = { $count } ภาพในคิว
export-queue-clear = ล้าง
export-queue-empty = ไม่มีภาพในคิว เลือกส่งออกในการปรับแต่งหรือคลังภาพ
export-queue-remove-hint = ลบออกจากคิว ภาพอยู่ในคลังภาพ
export-queue-photo-label-copy = { $filename }, สำเนา { $number }
export-action-publish = เผยแพร่…
export-action-export-and-publish = ส่งออกและเผยแพร่…
export-action-publish-hint = ถามหาแกลเลอรีและสิ่งที่ผู้เยี่ยมชมทำได้ก่อน
export-action-not-ready-hint = จัดคิวภาพและเลือกตำแหน่งบันทึกก่อน
export-action-export = ส่งออก
export-action-export-hint = ส่งออกภาพที่จัดคิว
export-camera-jpeg = JPEG ของกล้องสำหรับคู่ RAW+JPEG
export-camera-jpeg-publish-hint = เผยแพร่ JPEG ที่กล้องสร้าง โดยไม่มีการแก้ไขของคุณ
export-camera-jpeg-hint = ส่งออก JPEG ที่กล้องสร้าง โดยไม่มีการแก้ไขของคุณ แต่พร้อมการตั้งค่าทั้งหมดด้านล่าง ภาพอื่นส่งออกตามปกติ
export-camera-jpeg-disabled-hint = สำเนาของต้นฉบับเป็นไฟล์ RAW เสมอ
export-watermark = ลายน้ำ
export-file = ไฟล์
export-format = รูปแบบ
export-quality = คุณภาพ
export-lossless = ไม่สูญเสีย
export-lossless-hint = เก็บทุกพิกเซลตามเดิม ไฟล์ใหญ่กว่ามาก
export-bit-depth = ความลึกบิต
export-bit-depth-value = { $depth ->
    [bits-8] 8 บิต
   *[bits-16] 16 บิต
}
export-hdr-color-space-hint = พื้นที่สี: Rec. 2020, 10 บิต
export-hdr-jpeg-hint = ไฟล์ยังมีภาพปกติด้วย จึงดูถูกต้องทุกที่ แอปและหน้าจอที่มี HDR แสดงไฮไลต์ที่สว่างกว่า (Ultra HDR, ISO 21496-1)
export-hdr-avif-hint = ไฟล์มีเฉพาะภาพที่สว่างกว่า (HDR10) แอปที่ไม่มี HDR อาจแสดงมืดหรือสว่างเกินไป ไฟล์ JPEG ดูถูกต้องทุกที่
export-hdr = HDR: ไฮไลต์สว่างกว่าสีขาว
export-hdr-disabled-hint = เลือกพื้นที่สีก่อนแทนโปรไฟล์ของคุณเอง
export-color-space = พื้นที่สี
export-profile = โปรไฟล์…
export-profile-hint = ใช้ไฟล์ ICC สำหรับ RGB หรือ CMYK เช่น ของแล็บพิมพ์ของคุณ
export-intent = เจตนา
export-intent-hint = เกิดอะไรขึ้นกับสีที่พิมพ์ไม่ได้ Perceptual บีบอัดสีทั้งหมดเพื่อทำที่ว่าง และ relative colorimetric ตัดเฉพาะส่วนเกิน โปรไฟล์ที่ไม่มีตารางทำอย่างหลังเสมอ
export-status-cmyk-profile = โปรไฟล์นี้สำหรับ CMYK ใช้กับไฟล์ JPEG และ TIFF ได้
error-export-profile = ใช้โปรไฟล์ไม่ได้: { $technical-details }
export-size = ขนาด
export-resize = ปรับขนาด
export-enlarge-hint = ภาพที่เล็กกว่าขนาดที่เลือกจะได้รายละเอียดใหม่จากเครือข่ายบนคอมพิวเตอร์นี้ สูงสุดสี่เท่าของความกว้าง ใช้เวลาไม่กี่วินาทีต่อภาพเมื่อมีการ์ดจอ และหลายนาทีเมื่อไม่มี
export-enlarge-no-size = เลือกขนาดเพื่อขยายภาพ
export-sharpen-for = เพิ่มความคมสำหรับ
export-sharpen-preset = { $preset ->
    [off] ปิด
    [screen] หน้าจอ
    [print-glossy] พิมพ์มันเงา
   *[print-matte] พิมพ์ด้าน
}
export-amount = ปริมาณ
export-metadata = เมทาดาทา
export-metadata-copy-hint = สำเนาของต้นฉบับเก็บเมทาดาทาทั้งหมด รวมถึงฟิลด์กำหนดเองและตำแหน่ง ตัวเลือกเมทาดาทาการส่งออกไม่ถูกใช้
error-export-metadata-fields = แสดงรายการฟิลด์เมทาดาทากำหนดเองไม่สำเร็จ: { $technical-details }
export-metadata-include = รวม
export-metadata-choice = { $choice ->
   *[all] ทั้งหมด
    [none] ไม่มี
    [custom] กำหนดเอง
}
export-metadata-camera = กล้อง การเปิดรับแสง และวันที่
export-metadata-location = ตำแหน่ง (GPS)
export-metadata-description = ชื่อเรื่องและคำบรรยาย
export-metadata-comments = คอมเมนต์
export-metadata-copyright = ลิขสิทธิ์และผู้สร้าง
export-metadata-keywords = คำสำคัญ
export-metadata-rating = การให้คะแนนและป้ายสี
export-metadata-edits = การแก้ไขของ Lumenark
export-metadata-edits-hint = ผู้อื่นอาจเห็นว่าคุณแก้ไขภาพอย่างไร
export-metadata-custom-fields = ฟิลด์เมทาดาทากำหนดเอง
export-metadata-no-custom-fields = ยังไม่มีฟิลด์กำหนดเอง คุณเพิ่มได้ในการตั้งค่าที่หน้าเมทาดาทา
export-metadata-select-all = เลือกทั้งหมด
export-metadata-select-none = ไม่เลือกเลย
export-watermark-copy-hint = สำเนาของต้นฉบับไม่มีลายน้ำ
export-watermark-project-hint = โปรเจกต์ของภาพเหล่านี้มีลายน้ำของตัวเอง ซึ่งใช้แทน
export-save-to = บันทึกไปยัง
export-destination = { $destination ->
    [folder] โฟลเดอร์เดียว
    [library-folders] โฟลเดอร์เหมือนในคลังภาพ
   *[originals] ข้างต้นฉบับ
}
export-destination-library-folders-hint = แต่ละภาพไปยังโฟลเดอร์เหมือนเสมือนของภาพ ข้างในโฟลเดอร์ที่เลือก ภาพในหลายโฟลเดอร์เสมือนส่งออกครั้งเดียว
export-destination-originals-hint = แต่ละภาพไปยังโฟลเดอร์ของต้นฉบับ ไฟล์ที่นั่นไม่ถูกแทนที่เลย
export-if-file-exists = หากไฟล์มีอยู่
export-folder = โฟลเดอร์
export-choose-folder = เลือก…
export-no-folder-chosen = ไม่ได้เลือกโฟลเดอร์
export-only-for-project = เฉพาะสำหรับภาพเหล่านี้ เพราะโปรเจกต์มีโฟลเดอร์บนดิสก์ของตัวเอง
export-resize-label = { $kind ->
    [full] ความละเอียดเต็ม
    [long-edge] ด้านยาว { $pixels } พิกเซล
    [width] ความกว้าง { $pixels } พิกเซล
    [height] ความสูง { $pixels } พิกเซล
   *[percent] { $percent }% ของขนาด
}
export-own-size-long-edge = ด้านยาว…
export-own-size-width = ความกว้าง…
export-own-size-height = ความสูง…
export-own-size-percent = เปอร์เซ็นต์…
export-resize-drag-hint-enlarged = คลิกเพื่อป้อนตัวเลข หรือลาก ภาพที่เล็กลงถูกขยายด้วย AI
export-resize-drag-hint-not-enlarged = คลิกเพื่อป้อนตัวเลข หรือลาก ภาพที่เล็กลงไม่ถูกขยาย

# Export run.
export-state-waiting = กำลังรอ
export-state-not-exported = ไม่ได้ส่งออก
export-state-stopped-hint = หยุดส่งออกแล้ว
export-state-exporting = กำลังส่งออก…
export-state-exported = ส่งออกแล้ว
export-state-skipped-hint = ไฟล์มีอยู่: { $path }
export-state-skipped = ข้ามแล้ว
export-state-failed = ล้มเหลว
export-status-exported-file = ส่งออกแล้ว: { $path }
export-status-skipped-file = ไม่ได้ส่งออก ไฟล์มีอยู่: { $path }
export-status-summary = { $start ->
    [stopped] หยุดส่งออกแล้ว
   *[finished] ส่งออกเสร็จแล้ว
}: ส่งออก { $written } แล้ว{ $skipped-kind ->
    [zero] { "" }
   *[nonzero] , ข้าม { $skipped }
}{ $failed-kind ->
    [zero] { "" }
   *[nonzero] , ล้มเหลว { $failed }
}{ $remaining-kind ->
    [zero] { "" }
   *[nonzero] , ไม่ได้ส่งออก { $remaining }
}
export-progress-photos = { $done } จาก { $total }
export-progress-enlarging = { $done } จาก { $total }, กำลังขยาย { $percent }%
error-export-failed = ส่งออกล้มเหลว: { $technical-details }
error-export-folder-missing = ส่งออกล้มเหลว: ไม่พบโฟลเดอร์ { $path } เชื่อมต่อไดรฟ์หรือเลือกโฟลเดอร์อื่น
export-status-exporting = กำลังส่งออก { $count } ภาพ…
export-stopping = กำลังหยุด…
export-stop = หยุดส่งออก
export-show = แสดง
export-continue = ส่งออกต่อ
export-continue-hint = ส่งออกส่วนที่เหลือด้วยการตั้งค่าและชื่อเดิม
export-left-to-export = เหลือ { $count } ภาพให้ส่งออก
error-export-queue-save = เก็บคิวส่งออกไม่สำเร็จ: { $technical-details }
export-stopping-after-current = กำลังหยุดหลังภาพปัจจุบัน…
export-cancel-hint = หยุดหลังภาพปัจจุบัน หรือขณะกำลังขยาย ไฟล์ที่ส่งออกแล้วคงอยู่
export-retry-failed = ลอง { $count } ที่ล้มเหลวใหม่
export-retry-remaining = ส่งออก { $count } ที่เหลือ
export-retry-hint = เว้นภาพที่เสร็จแล้ว ใช้การตั้งค่าด้านบน

# Export presets.
export-preset-summary-camera-jpeg = JPEG ของคู่ RAW+JPEG
export-preset-summary-enlarges = ภาพที่เล็กลงถูกขยายด้วย AI
export-preset-summary-watermark = ลายน้ำ: { $text }
export-preset-summary-destination = { $destination ->
    [folder] บันทึกไปยัง: โฟลเดอร์เดียว
    [library-folders] บันทึกไปยัง: โฟลเดอร์เหมือนในคลังภาพ
   *[originals] บันทึกไปยัง: ข้างต้นฉบับ
}
export-preset-summary-folder = โฟลเดอร์: { $folder }
export-builtin-preset-name = { $preset ->
    [original] ต้นฉบับ
    [instagram] Instagram
    [web] Web
    [web-webp] Web (WebP)
    [print] พิมพ์
    [print-jpeg] พิมพ์ (JPEG)
    [email] Email
   *[dng-archive] DNG (Archive)
}
export-builtin-preset-description = { $preset ->
    [original] ความละเอียดเต็ม การบีบอัดน้อยที่สุด
    [instagram] JPEG 1080px ปรับให้เหมาะสำหรับโซเชียลมีเดีย
    [web] JPEG 2048px สำหรับแกลเลอรีเว็บ
    [web-webp] WebP 2048px สำหรับเบราว์เซอร์สมัยใหม่
    [print] TIFF 16-bit ความละเอียดเต็มใน Adobe RGB
    [print-jpeg] JPEG q95 ความละเอียดเต็มใน Adobe RGB
    [email] JPEG 1024px สำหรับแชร์
   *[dng-archive] คัดลอกไฟล์ RAW ต้นฉบับเป็น DNG
}
export-presets-title = พรีเซ็ต
export-my-presets = พรีเซ็ตของฉัน
export-no-presets = ยังไม่มี เลือกการตั้งค่าทางขวาและบันทึก
export-save-as-preset = บันทึกเป็นพรีเซ็ต…
export-save-as-preset-hint = บันทึกการตั้งค่าทางขวาเพื่อใช้ใหม่
status-export-preset-deleted = ลบพรีเซ็ตส่งออก "{ $name }" แล้ว
error-export-presets-save = บันทึกพรีเซ็ตไม่สำเร็จ: { $technical-details }
status-export-preset-saved = บันทึกพรีเซ็ตส่งออก "{ $name }" แล้ว
export-preset-new-name = ชื่อใหม่ของ "{ $name }"
export-preset-name-label = ชื่อพรีเซ็ต
export-preset-destination-hover = { $destination ->
    [folder] โฟลเดอร์เดียว
    [library-folders] โฟลเดอร์เหมือนในคลังภาพ
   *[originals] ข้างต้นฉบับ
}: { $folder }
export-preset-include-destination = รวมตำแหน่งบันทึก
export-preset-name-taken = พรีเซ็ตอื่นมีชื่อนี้
status-export-preset-renamed = เปลี่ยนชื่อพรีเซ็ตส่งออกเป็น "{ $name }" แล้ว
error-export-preset-rename = เปลี่ยนชื่อพรีเซ็ตไม่สำเร็จ: { $technical-details }
export-preset-update = อัปเดตด้วยการตั้งค่าปัจจุบัน
export-preset-rename-menu = เปลี่ยนชื่อ…
export-preset-changed-label = { "* " }{ $name }
export-preset-changed-hint = การตั้งค่าเปลี่ยนตั้งแต่นั้น คลิกเพื่อใช้พรีเซ็ตอีกครั้ง

# Galleries and publishing.
gallery-link-end = { $end ->
    [week] ใน 7 วัน
    [month] ใน 30 วัน
    [three-months] ใน 90 วัน
    [year] ในหนึ่งปี
   *[date] ในวันที่
}
gallery-visitors-may = ผู้เยี่ยมชมทำได้
gallery-rights = { $rights ->
   *[view] ดู
    [comment] คอมเมนต์
    [comment-and-rate] คอมเมนต์และให้คะแนน
}
gallery-rights-view-hint = เห็นภาพ ไม่มีใครแก้ไขได้
gallery-rights-comment-hint = เห็นภาพและเขียนคอมเมนต์ ไม่มีใครแก้ไขได้
gallery-rights-comment-and-rate-hint = เห็นภาพ เขียนคอมเมนต์ และให้ดาวและเครื่องหมายสี ไม่มีใครแก้ไขได้
gallery-bring-back = นำกลับเข้า Lumenark
gallery-bring-back-comments = คอมเมนต์
gallery-bring-back-comments-disabled = ผู้เยี่ยมชมคอมเมนต์ไม่ได้
gallery-bring-back-ratings = ดาวและสี
gallery-bring-back-ratings-disabled = ผู้เยี่ยมชมให้คะแนนไม่ได้
gallery-link-ends = ลิงก์สิ้นสุด
gallery-date-hint = YYYY-MM-DD
gallery-date-invalid = ป้อนวันในอนาคต เช่น 2027-01-31
gallery-publish-heading = เผยแพร่ { $count } ภาพ
gallery-watermark-value = "{ $text }"
gallery-watermark-none = ไม่มี ผู้เยี่ยมชมดาวน์โหลดภาพโดยไม่มีลายน้ำได้
gallery-publish = เผยแพร่
gallery-publish-disabled-hint = ป้อนชื่อและจุดสิ้นสุดของลิงก์ก่อน
gallery-section = แกลเลอรี
gallery-new-gallery = แกลเลอรีใหม่
gallery-name = ชื่อ
gallery-name-hint = ผู้เยี่ยมชมเห็น
gallery-send-with = ส่งพร้อมภาพ
gallery-send-with-hint = ทุกอย่างอื่นอยู่บนคอมพิวเตอร์นี้ เปลี่ยนภายหลังไม่ได้
gallery-metadata-title = ชื่อเรื่อง
gallery-metadata-caption = คำบรรยาย
gallery-metadata-capture-time = เวลาถ่าย
gallery-metadata-camera = กล้องและการเปิดรับแสง
gallery-metadata-copyright = ผู้สร้างและลิขสิทธิ์
gallery-metadata-copyright-hint = ข้างในภาพ แกลเลอรีไม่แสดง
gallery-metadata-location = ตำแหน่ง
gallery-metadata-location-hint = ผู้เยี่ยมชมเห็นตำแหน่งที่ถ่ายภาพ
gallery-existing-terms = ผู้เยี่ยมชมทำได้: { $rights ->
    [view] ดู
    [comment] คอมเมนต์
   *[comment-and-rate] คอมเมนต์และให้คะแนน
}. ลิงก์สิ้นสุด { $end }
gallery-existing-location-shown = แกลเลอรีนี้แสดงตำแหน่งของภาพ
gallery-existing-location-not-shown = แกลเลอรีนี้ไม่แสดงตำแหน่งของภาพ
gallery-existing-photos-hint = ภาพที่อยู่ในแกลเลอรีนี้แล้วได้ภาพใหม่และเก็บคอมเมนต์ ชื่อเรื่องและเมทาดาทาอื่นคงเดิมตามที่เผยแพร่
gallery-estimate-now = คุณทำงานต่อได้ขณะภาพถูกส่ง
gallery-estimate-minutes = { $minutes ->
    [one] ใช้เวลาประมาณหนึ่งนาทีหาก Hub มีขีดจำกัดคำขอปกติ คุณทำงานต่อและปิด Lumenark ได้ ทำต่อในการเริ่มครั้งถัดไป
   *[other] ใช้เวลาประมาณ { $minutes } นาทีหาก Hub มีขีดจำกัดคำขอปกติ คุณทำงานต่อและปิด Lumenark ได้ ทำต่อในการเริ่มครั้งถัดไป
}
gallery-export-to = ส่งออกไปยัง
gallery-export-to-choice = { $choice ->
   *[files] ไฟล์
    [gallery] แกลเลอรี
    [both] ทั้งสอง
}
gallery-show-galleries = แสดงแกลเลอรี
gallery-pictures = ภาพแกลเลอรี
gallery-colors-hint = สีเป็น sRGB ต้นฉบับไม่ถูกส่งไปยังแกลเลอรีเลย
gallery-status-watermark-location = ลายน้ำอยู่ในโมดูลส่งออกทางขวา
error-gallery-edits-save = ไม่ได้เผยแพร่ภาพ เพราะบันทึกการแก้ไขไม่ได้: { $technical-details }
gallery-status-connect-hub = เชื่อมต่อกับ Lumenark Hub ก่อน
error-gallery-publish = ไม่ได้เผยแพร่ภาพ: { $technical-details }
status-gallery-added = เพิ่ม { $count } ภาพลงในแกลเลอรี "{ $name }" แล้ว

# Gallery window.
gallery-state-publishing = กำลังเผยแพร่ เหลือ { $count } ภาพ
gallery-state-not-finished = ยังไม่เสร็จ
gallery-state-ended = ลิงก์สิ้นสุดแล้ว
gallery-state-link-ended-on = ลิงก์สิ้นสุด { $end }
gallery-state-link-works-until = ลิงก์ใช้ได้ถึง { $end }
gallery-row-summary = { $photos } ภาพ · ผู้เยี่ยมชมทำได้: { $rights ->
    [view] ดู
    [comment] คอมเมนต์
   *[comment-and-rate] คอมเมนต์และให้คะแนน
}{ $feedback-kind ->
    [zero] { "" }
   *[nonzero] { " · " }{ $feedback ->
        [one] หนึ่งคอมเมนต์หรือการให้คะแนน
       *[other] { $feedback } คอมเมนต์และการให้คะแนน
    }
}
gallery-copy-link = คัดลอกลิงก์
gallery-open = เปิด
gallery-stop-publishing = หยุดเผยแพร่
gallery-continue = ทำต่อ
gallery-change-terms = เปลี่ยน…
gallery-change-terms-hint = สิ่งที่ผู้เยี่ยมชมทำได้ และลิงก์สิ้นสุดเมื่อใด
gallery-change-terms-disabled-hint = ทำได้เมื่อลิงก์มีอยู่แล้ว
gallery-end-link = สิ้นสุดลิงก์…
gallery-give-up = ยกเลิก…
gallery-hide-photos = ซ่อนภาพ
gallery-photos = ภาพ
gallery-retry-failed = ลอง { $count } ที่ล้มเหลวใหม่
gallery-retry-hint = ใช้การแก้ไขปัจจุบัน
gallery-take-out = เอาออก…
gallery-take-out-disabled-hint = หยุดเผยแพร่ก่อน
gallery-status-ended = สิ้นสุดแกลเลอรีแล้ว ผู้เยี่ยมชมเปิดไม่ได้อีกต่อไป
error-gallery-store-change = จัดเก็บการเปลี่ยนแปลงของแกลเลอรีไม่สำเร็จ: { $technical-details }
gallery-window-title = แกลเลอรี
gallery-no-galleries = ยังไม่มีแกลเลอรี
gallery-no-galleries-hint = เลือก "แกลเลอรี" ในโมดูลส่งออกเพื่อเผยแพร่ภาพ
gallery-on-server = บน { $server }
gallery-other-computers = จากคอมพิวเตอร์เครื่องอื่น
gallery-other-computers-hint = ชื่อ ลิงก์ และภาพรู้จักเฉพาะที่นั่น
gallery-share-dates = สร้าง { $created }, สิ้นสุด { $ends }
gallery-question-end-title = สิ้นสุด "{ $name }"?
gallery-question-end-body = ผู้เยี่ยมชมเปิดแกลเลอรีไม่ได้อีกต่อไป ไม่สามารถเลิกทำได้ แต่คุณเผยแพร่ภาพอีกครั้งด้วยลิงก์ใหม่ได้
gallery-question-end-accept = สิ้นสุด
gallery-question-end-share-title = สิ้นสุดลิงก์นี้?
gallery-question-end-share-body = ผู้เยี่ยมชมเปิดแกลเลอรีไม่ได้อีกต่อไป ไม่สามารถเลิกทำได้
gallery-question-end-share-accept = สิ้นสุดลิงก์
gallery-question-take-out-title = เอาภาพนี้ออกจากแกลเลอรี?
gallery-question-take-out-body = ผู้เยี่ยมชมไม่เห็นอีกต่อไป ภาพอยู่ในคลังภาพของคุณ
gallery-question-take-out-accept = เอาออก
gallery-change-title = เปลี่ยนแกลเลอรี

# Publishing notices, progress, and errors.
publishing-notice-published = "{ $name }" เผยแพร่แล้ว
publishing-notice-not-finished = "{ $name }" ยังไม่เสร็จ
error-galleries-read = อ่านแกลเลอรีไม่สำเร็จ: { $technical-details }
error-gallery-read = อ่านแกลเลอรีไม่สำเร็จ: { $technical-details }
error-publishing-failed = เผยแพร่ล้มเหลว: { $technical-details }
error-publishing-stop = หยุดเผยแพร่ไม่สำเร็จ: { $technical-details }
error-publishing-pause-backup = หยุดแกลเลอรีของข้อมูลสำรองชั่วคราวไม่สำเร็จ: { $technical-details }
publishing-stop-hint = คุณทำต่อภายหลังได้ ภายใต้ "แกลเลอรี" ในเมนู
publishing-progress = { $done } จาก { $total }
publishing-continues-in = ทำต่อใน { $seconds } วิ
publishing-publishing = กำลังเผยแพร่
publishing-hide-message = ซ่อนข้อความนี้

# Shared shell controls and Settings child pages.
action-reset = รีเซ็ต
action-export = ส่งออก…
action-import = นำเข้า…
section-reset-hint = เลิกทำการเปลี่ยนแปลงใน { $name }
settings-name-label = ชื่อ

# Appearance and theme settings.
theme-title = ธีม
theme-save-as = บันทึกเป็น…
theme-save-as-hint = บันทึกลักษณะปัจจุบันภายใต้ชื่อ
theme-reset-hint = กลับไป "{ $name }"
theme-update = อัปเดต
theme-update-hint = บันทึกลักษณะปัจจุบันใน "{ $name }"
theme-rename = เปลี่ยนชื่อ…
theme-delete-hint = ลักษณะปัจจุบันคงอยู่
theme-export-hint = บันทึกลักษณะปัจจุบันเป็นไฟล์สำหรับคอมพิวเตอร์เครื่องอื่น
theme-import-hint = เพิ่มธีมจากไฟล์ และใช้
theme-name-hint = ชื่อ
theme-save-anyway = บันทึกอยู่ดี
theme-name-disabled-hint = เลือกชื่อที่ธีมอื่นไม่มี
theme-faint-warning = ⚠ ข้อความบางส่วนจางเกินไปอ่านง่าย ดูรายการด้านล่าง
status-theme-saved = บันทึกธีม "{ $name }" แล้ว
status-theme-renamed = เปลี่ยนชื่อธีมเป็น "{ $name }" แล้ว
status-theme-deleted = ลบธีม "{ $name }" แล้ว
error-themes-save = บันทึกธีมไม่สำเร็จ: { $technical-details }
status-theme-exported = ส่งออกไปยัง { $path } แล้ว
error-theme-export = ส่งออกธีมไม่สำเร็จ: { $technical-details }
error-theme-import = นำเข้าธีมไม่สำเร็จ: { $technical-details }
status-theme-imported = นำเข้าธีม "{ $name }" แล้ว
theme-file-filter = ธีม
theme-accent-color = สีเน้น
theme-choose-color-hint = เลือกสีใดก็ได้
theme-other-color = อื่นๆ
theme-around-photo = รอบภาพ
theme-around-photo-hint = เฉพาะสีเทา เพราะเฉดสีจะเปลี่ยนวิธีที่คุณเห็นสี
theme-spacing = ระยะห่าง
theme-density = { $density ->
    [comfortable] สบาย
   *[compact] กะทัดรัด
}
theme-text-size = ขนาดข้อความ
theme-text-size-value = { $size } %
theme-text-size-shortcut = หรือกด { $key } กับ +, − หรือ 0
theme-legibility = ความอ่านง่าย
theme-contrast-ratio = { $ratio } ต่อ 1
theme-contrast-good = ดี
theme-contrast-too-faint = ⚠ จางเกินไป
theme-contrast-minimum = คอนทราสต์ควรอย่างน้อย 4.5 ต่อ 1
theme-accent-name = { $accent ->
    [orange] ส้ม
    [yellow] เหลือง
    [green] เขียว
    [teal] เขียวอมฟ้า
    [blue] น้ำเงิน
    [violet] ม่วง
   *[pink] ชมพู
}
theme-gray-name = { $gray ->
    [black] ดำ
    [near-black] ใกล้ดำ
    [dark-gray] เทาเข้ม
    [middle-gray] เทากลาง
    [light-gray] เทาอ่อน
   *[white] ขาว
}
theme-contrast-name = { $contrast ->
    [text-on-panels] ข้อความบนแผง
    [secondary-text-on-panels] ข้อความรองบนแผง
    [accent-on-panels] สีเน้นบนแผง
   *[text-on-accent] ข้อความบนสีเน้น
}

# Custom metadata fields and templates.
custom-fields-description = ฟิลด์สำหรับข้อมูลที่ไม่มีที่อื่น เช่น ลูกค้าหรือหมายเลขงาน กรอกข้างภาพในคลังภาพ เป็นส่วนหนึ่งของ XMP sidecar และของการส่งออกที่มีเมทาดาทาทั้งหมดด้วย
custom-fields-library-unavailable = คลังภาพใช้งานไม่ได้
custom-field-new-name-hint = ชื่อฟิลด์ใหม่
custom-field-delete-hint = ลบฟิลด์นี้
custom-field-delete-disabled-hint = ภาพหรือเทมเพลตใช้ฟิลด์นี้ หรือเคยใช้ คุณเปลี่ยนชื่อได้เท่านั้น
custom-field-not-used = ไม่ได้ โปรด
custom-field-not-used-from-source = ไม่ได้ โปรด จาก { $source }
custom-field-used-from-source = { $count } ภาพ จาก { $source }
error-custom-field-not-found = ไม่พบฟิลด์กำหนดเองในแคตตาล็อก: { $id }
error-custom-field-in-use = ฟิลด์กำหนดเองยังถูกใช้โดยค่าหรือเทมเพลต: { $id }
error-custom-template-not-found = ไม่พบเทมเพลตเมทาดาทากำหนดเองในแคตตาล็อก: { $id }
error-custom-metadata-name-exists = ชื่อเมทาดาทากำหนดเอง { $name } ถูกใช้ที่นี่แล้ว
error-custom-metadata-invalid = เมทาดาทากำหนดเองไม่ถูกต้อง: { $technical-details }
error-custom-metadata-raw = { $technical-details }
custom-templates-description = ข้อความที่มักเหมือนกัน เช่น ของลูกค้าคนหนึ่ง ใช้เทมเพลตข้างภาพในคลังภาพ หรือเมื่อนำเข้าภาพ ไม่แทนที่ค่าเลย
custom-templates-add-field-first = เพิ่มฟิลด์กำหนดเองก่อน
custom-template-name-hint = ลูกค้า X
custom-template-value-hint = ไม่ได้กรอก
custom-template-save = บันทึกเทมเพลต
custom-template-save-disabled-hint = ป้อนชื่อ และข้อความสำหรับอย่างน้อยหนึ่งฟิลด์
custom-template-edit = แก้ไข…
custom-template-edit-hint = เปลี่ยนเทมเพลตนี้ ภาพเก็บค่าไว้
custom-template-delete-hint = ลบเทมเพลตนี้ ภาพเก็บค่าไว้
custom-template-new = เทมเพลตใหม่…

# Collaboration name editing.
collaboration-name-description = ชื่อที่แสดงซึ่งคอมเมนต์ใหม่ลงชื่อ การเปลี่ยนไม่เปลี่ยนคอมเมนต์ที่มีอยู่ ชื่อนี้เฉพาะสำหรับผู้ใช้และคอมพิวเตอร์นี้ โปรไฟล์การตั้งค่าและไฟล์โปรไฟล์ที่ส่งออกไม่มี หากคุณเชื่อมต่อ Lumenark Hub ผู้อื่นเห็นชื่อนี้ที่นั่น
collaboration-name-title = ชื่อสำหรับคอมเมนต์ใหม่
collaboration-save-name = บันทึกชื่อ
collaboration-reset-os-name = รีเซ็ตเป็นชื่อ OS
collaboration-reset-os-name-hint = ใช้ชื่อบัญชีผู้ใช้ของคอมพิวเตอร์นี้อีกครั้ง
status-collaboration-name-os = ชื่อเป็นชื่อบัญชี OS อีกครั้ง
status-collaboration-name-saved = บันทึกชื่อการทำงานร่วมกันแล้ว
collaboration-name-error-empty = คอมเมนต์ไม่ถูกต้อง: ผู้เขียนคอมเมนต์ว่างเปล่าไม่ได้
collaboration-name-error-too-long = คอมเมนต์ไม่ถูกต้อง: ผู้เขียนคอมเมนต์เกิน { $max } อักขระไม่ได้
collaboration-name-error-control = คอมเมนต์ไม่ถูกต้อง: ผู้เขียนคอมเมนต์มีอักขระควบคุมที่ไม่รองรับ

# Shortcut settings.
shortcut-action-name = { $action ->
    [undo] เลิกทำ
    [redo] ทำซ้ำ
    [copy-adjustments] คัดลอกการปรับแต่ง
    [paste-adjustments] วางการปรับแต่ง
    [new-layer] เลเยอร์ใหม่
    [group-layers] จัดกลุ่มเลเยอร์
    [ungroup-layers] ยกเลิกกลุ่มเลเยอร์
    [duplicate-layer] ทำซ้ำเลเยอร์
    [toggle-layer] แสดงหรือซ่อนเลเยอร์
    [brush-size-down] ขนาดแปรงลด
    [brush-size-up] ขนาดแปรงเพิ่ม
    [previous-photo] ภาพก่อนหน้า
    [next-photo] ภาพถัดไป
    [show-before] แสดงก่อน
    [toggle-compare] เปรียบเทียบก่อนและหลัง
    [toggle-filmstrip] ฟิล์มสตริป
    [toggle-mask-overlay] ซ้อนทับมาสก์
    [toggle-focus-points] จุดโฟกัส
    [show-camera-jpeg] JPEG ของกล้อง
    [toggle-focus-mode] โหมดโฟกัส
    [toggle-second-window] หน้าต่างที่สอง
    [tool-cursor] เครื่องมือเคอร์เซอร์
    [tool-crop] เครื่องมือครอป
    [tool-brush] เครื่องมือแปรง
    [tool-dodge-burn] Dodge และ burn
    [tool-repair] เครื่องมือซ่อมแซม
    [tool-grey] เลือกสีเทากลาง
    [show-grid] ตาราง
    [show-loupe] แว่นขยาย
    [compare-photos] เปรียบเทียบสองภาพ
    [select-all] เลือกภาพทั้งหมด
    [open-photo] เปิดภาพ
    [rating-0] การให้คะแนน: ไม่มีดาว
    [rating-1] การให้คะแนน: 1 ดาว
    [rating-2] การให้คะแนน: 2 ดาว
    [rating-3] การให้คะแนน: 3 ดาว
    [rating-4] การให้คะแนน: 4 ดาว
    [rating-5] การให้คะแนน: 5 ดาว
    [flag-pick] ธง: เลือก
    [flag-reject] ธง: ปฏิเสธ
    [flag-none] ธง: ไม่มี
    [label-red] ป้ายกำกับ: แดง
    [label-orange] ป้ายกำกับ: ส้ม
    [label-yellow] ป้ายกำกับ: เหลือง
    [label-green] ป้ายกำกับ: เขียว
    [label-blue] ป้ายกำกับ: น้ำเงิน
    [label-purple] ป้ายกำกับ: ม่วง
    [label-magenta] ป้ายกำกับ: ม่วงแดง
    [capture] ถ่ายภาพด้วยกล้อง
    [delete] ลบ (เลเยอร์ การซ่อมแซม หรือภาพ)
    [cancel] ยกเลิกหรือปิด
    [import] นำเข้าภาพ
    [export] ส่งออกภาพ
   *[settings] ตั้งค่า
}
shortcut-category-name = { $category ->
    [general] ทั่วไป
    [library] คลังภาพ
    [rating-flags-labels] การให้คะแนน ธง และป้ายกำกับ
    [edit] แก้ไข
    [tools] เครื่องมือ
    [layers] เลเยอร์
   *[view] มุมมอง
}
shortcut-context = { $context ->
    [library] ในคลังภาพ
    [develop] ในการปรับแต่ง
   *[everywhere] { "" }
}
shortcut-search = ค้นหา
shortcut-reset-all = รีเซ็ตทั้งหมด
shortcut-export-hint = บันทึกทางลัดเป็นไฟล์สำหรับคอมพิวเตอร์เครื่องอื่น
shortcut-same-key-hint = ปุ่มเดียวกันทำสิ่งต่างกันในคลังภาพและในการปรับแต่ง
shortcut-nothing-found = ไม่พบอะไร
shortcut-press-key = กดปุ่ม…
shortcut-no-key = ไม่มีปุ่ม
shortcut-no-binding = ไม่มี
shortcut-choose-key-hint = คลิกเพื่อเลือกปุ่มอื่น
shortcut-conflict-also-used = ใช้สำหรับ { $names } ด้วย
shortcut-conflict-description = { $binding } ถูกใช้สำหรับ { $names } แล้ว
shortcut-conflict-take-hint = จากนั้นไม่มีปุ่มสำหรับ { $names }
shortcut-conflict-take = ใช้สำหรับ "{ $action }"
shortcut-choose-another-key = เลือกปุ่มอื่น
shortcut-list-one = "{ $name }"
shortcut-list-two = "{ $first }" และ "{ $second }"
shortcut-list-many = "{ $first }" และ { $rest }
shortcut-file-filter = ทางลัดแป้นพิมพ์
status-shortcuts-exported = ส่งออกไปยัง { $path } แล้ว
error-shortcuts-export = ส่งออกทางลัดไม่สำเร็จ: { $technical-details }
status-shortcuts-imported = นำเข้าทางลัดแล้ว
error-shortcuts-import = นำเข้าทางลัดไม่สำเร็จ: { $technical-details }

# Screen colors on the Settings Color page.
settings-screen-colors-automatic = อัตโนมัติ
settings-screen-colors-hint = สีที่หน้าจอของคุณแสดงได้
settings-screen-colors-profile-button = โปรไฟล์…
settings-screen-colors-profile-hint = ใช้โปรไฟล์ของหน้าจอที่สอบเทียบแล้ว (ไฟล์ ICC)
settings-screen-colors-each-screen = แต่ละหน้าจอมีตัวเลือกของตัวเอง สำหรับหน้าจออื่น ย้ายหน้าต่าง Lumenark ไปที่นั่นก่อน
settings-screen-colors-note = { $kind ->
    [from-display-p3] macOS แปลงสีสำหรับแต่ละหน้าจอของคุณ จึงไม่มีอะไรให้เลือก ได้รับใน Display P3 ซึ่งมีสีมากกว่า sRGB
    [from-srgb-macos] macOS แปลงสีสำหรับแต่ละหน้าจอของคุณ จึงไม่มีอะไรให้เลือก
    [from-srgb] HDR หรือการจัดการสีอัตโนมัติเปิดสำหรับหน้าจอนี้ Windows จึงแปลงสี ตัวเลือกของคุณใช้ again เมื่อทั้งสองปิด
    [own-choice] นี่คือตัวเลือกของคุณ ไม่ว่าสิ่งใดตั้งในระบบ
    [probably-from-srgb] เดสก์ท็อปของคุณแปลงสีสำหรับหน้าจอและคาดหวัง sRGB เลือกอย่างอื่นเฉพาะเมื่อคุณรู้ว่าของคุณไม่ทำเช่นนั้น
    [no-profile] ไม่มีโปรไฟล์สีตั้งสำหรับหน้าจอนี้ในระบบ sRGB จึงถูกใช้
    [unusable] โปรไฟล์สีที่ตั้งในระบบใช้ไม่ได้ sRGB จึงถูกใช้
   *[system-profile] โปรไฟล์สีที่ตั้งสำหรับหน้าจอนี้ในระบบถูกใช้
}

# High dynamic range of a window.
screens-hdr-button-name = HDR
screens-hdr-show-highlights = แสดงไฮไลต์ที่สว่างกว่าสีขาว
screens-hdr-problem = { $kind ->
    [no-brighter] หน้าจอนี้ไม่แสดงอะไรที่สว่างกว่าสีขาว
    [off-windows] หน้าจอนี้ไม่มี HDR หรือปิดในการตั้งค่าของ Windows ใต้ System > Display
    [needs-wayland] บน Linux ต้องใช้เดสก์ท็อปที่มี Wayland เช่น GNOME 48 หรือ KDE Plasma 6.3 ขึ้นไป
    [desktop-unsupported] เดสก์ท็อปของคุณไม่รองรับสิ่งนี้ ต้องใช้ GNOME 48 หรือ KDE Plasma 6.3 ขึ้นไป
    [driver-too-old] HDR ปิดสำหรับหน้าจอนี้ หรือไดรเวอร์ของการ์ดจอเก่าเกินไป ต้องใช้ Mesa 25.1 ขึ้นไป หรือตัวล่าสุดจาก NVIDIA
   *[off-system] HDR ปิดในการตั้งค่าของระบบ ใต้ Displays หรือหน้าจอไม่มี
}
screens-hdr-peak-label = ไฮไลต์สว่างที่สุดของหน้าจอ
screens-hdr-peak-unknown = ไม่ทราบ
screens-hdr-peak-nits = { $peak } nits
screens-hdr-peak-hint = เดสก์ท็อปของคุณไม่บอกค่านี้ อยู่ในข้อมูลทางเทคนิคของหน้าจอ เช่น 600 สำหรับ DisplayHDR 600
screens-hdr-headroom-note = ไฮไลต์สว่างได้ถึง { $headroom } เท่าของสีขาว Soft proof ภาพย่อ และไฟล์สำหรับหน้าจอธรรมดาไม่มีไฮไลต์ที่สว่างกว่า

# The color profile of a screen.
error-screen-color-profile = ใช้โปรไฟล์สีของหน้าจอไม่ได้: { $technical-details }

# The screen of the second window.
screens-second-screen-desktop = ที่ที่เดสก์ท็อปวางไว้
screens-second-screen-missing = { $screen }, ไม่ได้เชื่อมต่อ
screens-second-screen-label = { $name } ({ $connector })
screens-second-screen-size = { $screen }, { $width } × { $height }
screens-second-screen-hint = หน้าต่างเติมหน้าจอนี้เมื่อเปิด
status-second-screen-disconnected = หน้าจอของหน้าต่างที่สองถูกตัดการเชื่อมต่อ

# The second window.
screens-second-window-button-hint = แสดงภาพในหน้าต่างสำหรับหน้าจออื่น
screens-second-window-title-photo = { $filename } – Lumenark
screens-second-window-title-no-photo = หน้าต่างที่สอง – Lumenark
error-second-window-update = อัปเดตหน้าต่างที่สองไม่สำเร็จ: { $technical-details }
screens-second-window-full-screen-hint = ไม่มีกรอบ
screens-second-window-full-screen = เต็มหน้าจอ
screens-second-window-leave-full-screen = ออกจากเต็มหน้าจอ

# Pen pressure and the Settings Pen page.
pen-pressure-use = { $use ->
    [nothing] ไม่มีอะไร
    [size] ขนาด
    [strength] ความแรง
   *[both] ขนาดและความแรง
}
pen-pressure-use-hint = สิ่งที่เปลี่ยนเมื่อกดปากกาแรงขึ้น เส้นที่เสร็จแล้วคงเดิม
pen-settings-brush-title = แปรง
pen-settings-pressure-changes = แรงกดเปลี่ยน
pen-settings-feel = ความรู้สึก
pen-settings-feel-soft = นุ่ม
pen-settings-feel-firm = แน่น
pen-settings-feel-hint = คุณต้องกดแรงแค่ไหน ดับเบิลคลิกสำหรับตรงกลาง
pen-settings-smallest-size = ขนาดเล็กที่สุด
pen-settings-smallest-size-hint = ขนาดแปรงเมื่อกดเบามาก
pen-settings-smallest-size-disabled = แรงกดไม่เปลี่ยนขนาด
pen-settings-smallest-strength = ความแรงน้อยที่สุด
pen-settings-smallest-strength-hint = ความแรงของแปรงเมื่อกดเบามาก
pen-settings-smallest-strength-disabled = แรงกดไม่เปลี่ยนความแรง
pen-settings-smooth-strokes = เส้นเรียบ
pen-settings-smooth-strokes-hint = ทำมือที่สั่นให้เรียบ เส้นตามปากกาทีหลัง
pen-settings-try-title = ลองปากกา
pen-settings-second-window-title = หน้าต่างที่สอง
pen-settings-touch-title = สัมผัส
pen-settings-fingers-move = นิ้วย้ายและซูมภาพ
pen-settings-fingers-move-hint = มิฉะนั้น จะระบาย ฝ่ามือถูกละเว้นขณะใช้ปากกา
pen-settings-found-tablets-title = แท็บเล็ตที่พบ
pen-settings-tablet-keys-title = ปุ่มและแป้นหมุนของแท็บเล็ต

# The tablets and the current pen state.
pen-no-tablets-help = { $platform ->
    [windows] ไม่พบแท็บเล็ต ปากกาทำงานเหมือนเมาส์บน Windows แรงกดต้องใช้ "Windows Ink" ในไดรเวอร์แท็บเล็ต
    [macos] ไม่พบแท็บเล็ต บน macOS Lumenark ยังอ่านปากกาไม่ได้ ทำงานเหมือนเมาส์
   *[other] ไม่พบแท็บเล็ต บน Wayland เดสก์ท็อปต้องรองรับโปรโตคอลแท็บเล็ต บน X11 ปากกาทำงานเหมือนเมาส์ หากเดสก์ท็อปไม่แสดงแท็บเล็ตในการตั้งค่า ไดรเวอร์อาจแสดงปากกาเป็นเมาส์
}
pen-device-capabilities = { $capabilities ->
    [none] ไม่มีความสามารถรายงาน
    [pressure] แรงกด
    [tilt] เอียง
    [eraser] ยางลบ
    [pressure-tilt] แรงกด เอียง
    [pressure-eraser] แรงกด ยางลบ
    [tilt-eraser] เอียง ยางลบ
   *[pressure-tilt-eraser] แรงกด เอียง ยางลบ
}
pen-now-label = ปากกาตอนนี้:
pen-now-away = ห่าง
pen-now-tip = ปลาย
pen-now-eraser = ยางลบ
pen-button-name = { $button ->
    [tip] ปลาย
    [lower] ปุ่มล่าง
   *[upper] ปุ่มบน
}
pen-now-buttons-one = ({ $first })
pen-now-buttons-two = ({ $first }, { $second })
pen-now-buttons-three = ({ $first }, { $second }, { $third })

# The field to try the pen.
pen-trial-draw-here = วาดที่นี่ ไม่มีภาพเปลี่ยน
pen-trial-clear = ล้าง
pen-trial-pressure = แรงกด { $percent } %
pen-trial-no-pressure = ไม่พบแรงกด
pen-no-pressure-help = { $platform ->
    [windows] นี่คือเมาส์ หรือปากกาที่ไม่มีแรงกด สำหรับปากกา เปิด "Windows Ink" ในการตั้งค่าของไดรเวอร์แท็บเล็ต
    [macos] บน macOS Lumenark ยังอ่านแรงกดของปากกาไม่ได้
   *[other] นี่คือเมาส์ หรือปากกาที่ไม่มีแรงกด Lumenark อ่านแรงกดบน Wayland ยังไม่ใช่บน X11 หากเดสก์ท็อปไม่แสดงแท็บเล็ตในการตั้งค่า ไดรเวอร์อาจแสดงปากกาเป็นเมาส์
}

# The tablet toolbar of the second window.
pen-tablet-tools = { $tools ->
    [with-pen] เมื่อใช้ปากกาที่นั่น
    [always] เสมอ
   *[never] ไม่เลย
}
pen-tablet-move-photo-hint = ย้ายภาพ
pen-tablet-brush-hint = ระบายมาสก์ของเลเยอร์
pen-tablet-erase-hint = ลบออกจากมาสก์
pen-tablet-slider-size = ขนาด
pen-tablet-slider-strength = ความแรง
pen-tablet-mask-hint = ระบายมาสก์ของเลเยอร์ที่เลือกเป็นสีแดง

# The second-window settings on the Pen page.
pen-second-window-description = แสดงภาพเดียวกัน สำหรับแท็บเล็ตที่มีหน้าจอหรือหน้าจออื่น เดสก์ท็อปต้องขยายหน้าจอหลัก ไม่ใช่ทำซ้ำ
pen-second-window-screen = หน้าจอ
pen-second-window-tools = เครื่องมือ
pen-second-window-tools-hint = แปรง ยางลบ และซ่อมแซมในหน้าต่างที่สอง
pen-second-window-side-label = ด้านของเครื่องมือ
pen-second-window-side-left = ซ้าย
pen-second-window-side-right = ขวา
pen-second-window-open-with-app = เปิดด้วยแอปหากหน้าจอเชื่อมต่อ
pen-second-window-open-with-app-disabled = เลือกหน้าจอก่อน
pen-second-window-show-pen = แสดงปากกาในหน้าต่างหลักด้วย
pen-second-window-main-follows = หน้าต่างหลักแสดงส่วนเดียวกันของภาพ
pen-second-window-main-follows-hint = การซูมและย้ายในหน้าต่างที่สองทำเช่นเดียวกันในหน้าต่างหลัก
pen-second-window-close = ปิดหน้าต่างที่สอง
pen-second-window-open = เปิดหน้าต่างที่สอง

# The keys and dials of a tablet.
pen-dial-use = { $use ->
    [nothing] ไม่มีอะไร
    [brush-size] ขนาดแปรง
    [brush-strength] ความแรงแปรง
    [zoom] ซูม
    [photos] ภาพถัดไปและก่อนหน้า
   *[history] ทำซ้ำและเลิกทำ
}
pen-no-keys-help = { $platform ->
    [linux] เดสก์ท็อปรายงานไม่มีปุ่มหรือแป้นหมุน ทำเช่นนั้นบน Wayland สำหรับแท็บเล็ตที่รู้จัก ตราบใดที่ไม่มีการใช้งานอื่นในการตั้งค่า หากไดรเวอร์ส่งทางลัดแป้นพิมพ์สำหรับสิ่งเหล่านี้ เลือกในไดรเวอร์ และค้นหาหรือเปลี่ยนที่นี่:
   *[other] บนระบบนี้ ไดรเวอร์ของแท็บเล็ตส่งทางลัดแป้นพิมพ์สำหรับปุ่มและแป้นหมุน เลือกในไดรเวอร์ และค้นหาหรือเปลี่ยนที่นี่:
}
pen-tablet-keys-shortcuts-button = ทางลัด…
pen-tablet-keys-hint = กดปุ่มหรือหมุนแป้นหมุนเพื่อค้นหาที่นี่ ขณะนี้ จะไม่ทำอย่างอื่น
pen-tablet-fallback-name = แท็บเล็ต
pen-dial-kind-name = { $kind ->
    [dial] แป้นหมุน
    [ring] วงแหวน
   *[strip] แถบ
}
pen-dial-kind-name-numbered = { $kind ->
    [dial] แป้นหมุน { $number }
    [ring] วงแหวน { $number }
   *[strip] แถบ { $number }
}
pen-key-name = ปุ่ม { $number }
pen-key-action-nothing = ไม่มีอะไร

# AI capabilities and provider settings.
ai-capability-name = { $capability ->
    [denoise] ลบสัญญาณรบกวน
    [sharpen] เพิ่มความคม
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
ai-feature-suggest-keywords = แนะนำคำสำคัญ
ai-provider-choice = { $provider ->
    [ollama-local] กับ Ollama
    [mistral-cloud] กับ Mistral AI ☁
    [claude-cloud] กับ Anthropic Claude ☁
    [openai-compatible] กับเซิร์ฟเวอร์อื่น (เข้ากันได้กับ OpenAI) ☁
   *[other] { $provider }
}
ai-provider-off = ปิด
ai-settings-empty-hint = คำสำคัญที่แนะนำถูกเพิ่มด้วย "แนะนำคำสำคัญ" ในคลังภาพ
ai-introduction-ollama = Ollama เป็นแอปฟรีที่รันโมเดล AI บนคอมพิวเตอร์ของคุณ ติดตั้งจาก ollama.com แล้วติดตั้งโมเดลที่ดูภาพได้ เช่น llava
ai-introduction-mistral = คุณต้องมีบัญชีที่ Mistral AI บริษัทในฝรั่งเศส และ API key จาก console.mistral.ai Mistral AI อาจเรียกเก็บเงินคุณต่อภาพ
ai-introduction-anthropic = คุณต้องมีบัญชีที่ Anthropic บริษัทในสหรัฐอเมริกา และ API key จาก platform.claude.com Anthropic เรียกเก็บเงินคุณต่อภาพ โมเดล claude-haiku-5-5 ราคาถูกกว่าค่าเริ่มต้นมาก
ai-introduction-openai-compatible = OpenAI และผู้ให้บริการอื่นๆ อีกมาก รวมถึงโปรแกรมสำหรับคอมพิวเตอร์ของคุณเองเช่น LM Studio ผู้ให้บริการส่วนใหญ่ต้องใช้ API key และเรียกเก็บเงินคุณต่อภาพ
ai-settings-address = ที่อยู่
ai-settings-model = โมเดล
ai-settings-endpoint-hint = เช่น https://api.openai.com/v1
ai-settings-model-hint = โมเดลที่ดูภาพได้
ai-permission-local = ภาพอยู่บนคอมพิวเตอร์นี้
ai-permission-remote = ☁ ภาพถูกส่งไปยัง { $server }
ai-permission-explanation = เฉพาะเมื่อคุณขอคำสำคัญ หรือผู้ช่วยที่คุณอนุญาตด้านล่าง เป็นสำเนาที่ลดขนาดโดยไม่มีตำแหน่งและเมทาดาทาอื่น ผู้ให้บริการตัดสินใจว่าจะเก็บไว้นานแค่ไหน
ai-permission-allow = อนุญาตส่งภาพไปที่นั่น
ai-permission-assistants = ผู้ช่วยยังส่งภาพไปที่นั่นได้
ai-permission-assistants-hint = สำหรับผู้ช่วยที่คุณเชื่อมต่อภายใต้ผู้ช่วย พวกเขาเลือกภาพ และผู้ให้บริการอาจเรียกเก็บเงินคุณต่อภาพ
ai-api-key-label = API key
ai-api-key-temporary = ✔ เก็บไว้จนกว่าคุณจะปิด Lumenark
ai-api-key-keychain = ✔ ในพวงกุญแจของคอมพิวเตอร์นี้
ai-api-key-remove = ลบ key
ai-api-key-save = บันทึก key
ai-check-connection = ตรวจสอบการเชื่อมต่อ
ai-check-no-photo-hint = ไม่ส่งภาพ
ai-check-health = { $works-kind ->
    [healthy] { "✔ " }
   *[unavailable] { "" }
}{ $health-kind ->
    [ready] พร้อมใช้โมเดล { $model }
    [reachable-unknown] เข้าถึง { $provider } ได้ แต่ไม่บอกว่ามี { $model } หรือไม่
    [model-missing] { $provider } ไม่มีโมเดล { $model }
    [model-cannot-see] โมเดล { $model } ดูภาพไม่ได้
    [ollama-status] Ollama ส่งคืนสถานะ { $status }
    [ollama-missing] Ollama ไม่มีโมเดล { $model } ติดตั้งด้วย: ollama pull { $model }{"\u000A"}โมเดลที่ติดตั้ง: { $installed-kind ->
        [none] ไม่มี
       *[present] { $installed }
    }
   *[raw] { $technical-details }
}
ai-choose-provider-first = เลือกวิธีแนะนำคำสำคัญในการตั้งค่าก่อน
ai-allow-photos-first = อนุญาตส่งภาพไปยังผู้ให้บริการในการตั้งค่าก่อน
ai-no-catalog-open = ไม่มีแคตตาล็อกเปิด
ai-keywords-provider-error = แนะนำคำสำคัญไม่ได้: { $problem-kind ->
    [none] { "" }
   *[present] { $problem }
}
ai-key-remove-failed = ลบ API key จากพวงกุญแจไม่ได้: { $kind ->
    [missing] ไม่มี API key บนคอมพิวเตอร์นี้ ป้อนอีกครั้งในการตั้งค่า
    [locked] พวงกุญแจของคอมพิวเตอร์นี้ล็อกหรือไม่พร้อมใช้งาน
    [not-working] พวงกุญแจของคอมพิวเตอร์นี้ไม่ทำงาน
   *[raw] { $technical-details }
}
ai-config-enter-address = ป้อนที่อยู่ก่อน
ai-config-invalid-address = นี่ไม่ใช่ที่อยู่
ai-config-invalid-endpoint = { $endpoint } ไม่ใช่ที่อยู่
ai-config-enter-model = ป้อนชื่อโมเดลที่ดูภาพได้
ai-config-invalid-model = นี่ไม่ใช่ชื่อโมเดล
ai-config-enter-api-key = ป้อน API key ของคุณก่อน
ai-config-insecure-api-key-address = ที่อยู่ต้องขึ้นต้นด้วย https:// มิฉะนั้นผู้อื่นอาจอ่าน API key ได้
ai-config-invalid-api-key-characters = API key มีอักขระที่ไม่ถูกต้อง
ai-config-provider-not-set-up = ยังไม่ได้ตั้งค่าผู้ให้บริการ { $provider }
ai-keychain-missing = ไม่มี API key บนคอมพิวเตอร์นี้ ป้อนอีกครั้งในการตั้งค่า
ai-keychain-locked = พวงกุญแจของคอมพิวเตอร์นี้ล็อกหรือไม่พร้อมใช้งาน
ai-keychain-not-working = พวงกุญแจของคอมพิวเตอร์นี้ไม่ทำงาน
ai-keychain-raw = { $technical-details }
ai-error-no-photo = ไม่มีภาพ
ai-operation-error = { $kind ->
    [timeout] { $server } ไม่ตอบทันเวลา
    [unreachable] เข้าถึง { $server } ไม่ได้ ตรวจสอบที่อยู่และการเชื่อมต่ออินเทอร์เน็ต
    [too-much-data] { $server } ส่งข้อมูลมากเกินไป
    [no-usable-answer] { $provider } ไม่ส่งคำตอบที่ใช้งานได้
    [declined] { $provider } ปฏิเสธภาพนี้
    [key-required] { $provider } ต้องใช้ API key ป้อนในการตั้งค่า
    [key-rejected] { $provider } ไม่ยอมรับ API key ตรวจสอบในการตั้งค่า
    [no-credit] บัญชีของคุณที่ { $provider } ไม่มีเครดิต{ $detail-kind ->
        [none] { "" }
       *[present] { ": " }{ $technical-details }
    }
    [not-allowed] { $provider } ไม่อนุญาตสิ่งนี้กับ API key ของคุณ{ $detail-kind ->
        [none] { "" }
       *[present] { ": " }{ $technical-details }
    }
    [model-or-address-wrong] { $provider } ไม่มีโมเดล { $model } หรือที่อยู่ผิด{ $detail-kind ->
        [none] { "" }
       *[present] { ": " }{ $technical-details }
    }
    [too-many-requests] { $provider } ได้รับคำขอมากเกินไป หรือเครดิตของคุณหมด{ $detail-kind ->
        [none] { "" }
       *[present] { ": " }{ $technical-details }
    }
    [moved] { $provider } ย้ายแล้ว ป้อนที่อยู่ใหม่ในการตั้งค่า
    [server-problem] { $provider } มีปัญหาขณะนี้ ({ $status }){ $detail-kind ->
        [none] { "" }
       *[present] { ": " }{ $technical-details }
    }
    [rejected-photo] { $provider } ปฏิเสธภาพ ({ $status }){ $detail-kind ->
        [none] { "" }
       *[present] { ": " }{ $technical-details }
    }
    [ollama-health-unreachable] เข้าถึง Ollama ที่ { $endpoint } ไม่ได้ ติดตั้งจาก ollama.com และเริ่ม
    [ollama-health-invalid-response] การตอบกลับไม่ถูกต้องจาก Ollama: { $technical-details }
    [ollama-generate-unreachable] เข้าถึง Ollama ที่ { $endpoint } ไม่สำเร็จ: { $technical-details } `ollama serve` กำลังทำงานอยู่หรือไม่?
    [ollama-model-missing] ข้อผิดพลาด Ollama { $status }: { $technical-details }
    [ollama-provider-status] ข้อผิดพลาด Ollama { $status }: { $technical-details }
    [ollama-invalid-json] JSON ไม่ถูกต้องจาก Ollama: { $technical-details }
   *[raw] { $technical-details }
}
ai-problem-raw = { $technical-details }
ai-error-not-configured = { $technical-details }
ai-error-provider = { $technical-details }
ai-error-unusable = { $technical-details }
ai-error-health-check = { $technical-details }
ai-error-unsupported-capability = provider '{ $provider }' ไม่รองรับความสามารถ { $capability ->
    [denoise] ลบสัญญาณรบกวน
    [sharpen] เพิ่มความคม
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
ai-error-no-keywords = คำตอบไม่มีคำสำคัญ
ai-error-cancelled = ยกเลิกการดำเนินการแล้ว
ai-error-no-provider = ไม่มี provider ที่กำหนดสำหรับความสามารถ { $capability ->
    [denoise] ลบสัญญาณรบกวน
    [sharpen] เพิ่มความคม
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

# AI auto-tagging.
ai-keyword-wait = รอภาพอื่น หรือหยุดค้นหาคำสำคัญ
ai-keyword-start = กำลังค้นหาคำสำคัญสำหรับ { $count } ภาพด้วย { $provider }…
ai-tag-summary = { $tagged-kind ->
    [zero] ไม่ได้เพิ่มคำสำคัญ
   *[nonzero] เพิ่มคำสำคัญลงใน { $tagged } ภาพแล้ว
}{ $stopped-kind ->
    [stopped] , และหยุดก่อน { $total } ทั้งหมดเสร็จ
   *[running] { "" }
}{ $problem-kind ->
    [none] { "" }
   *[present] . { $failed } ภาพล้มเหลว: { $problem }
}
ai-keyword-progress-hint = กำลังค้นหาคำสำคัญด้วย { $provider }
ai-keyword-progress-count = { $done } จาก { $total }
ai-keyword-cloud-provider = ☁ { $provider }
ai-keyword-cloud-hint = ภาพถูกส่งไปยัง { $server }

# The assistant audit-log window.
assistant-log-window-title = การเปลี่ยนแปลงโดยผู้ช่วย
assistant-log-description = สิ่งที่ผู้ช่วยทำในคลังภาพนี้ ล่าสุดก่อน การแก้ไขภาพเลิกทำได้ในการปรับแต่ง
assistant-log-read-error = อ่านการเปลี่ยนแปลงไม่สำเร็จ: { $technical-details }
assistant-log-empty = ผู้ช่วยยังไม่ได้เปลี่ยนแปลงอะไร
assistant-log-only-last = แสดงเฉพาะ { $count } ล่าสุด
assistant-log-title = { $tool ->
    [rating] การให้คะแนน
    [color-label] ป้ายสี
    [flag] ธง
    [keywords] คำสำคัญ
    [new-folder] โฟลเดอร์ใหม่
    [custom-fields] ฟิลด์กำหนดเอง
    [preset] พรีเซ็ต
    [new-layer] เลเยอร์ใหม่
    [layer] เลเยอร์
    [import-started] เริ่มนำเข้าแล้ว
    [import-stopped] หยุดนำเข้าแล้ว
    [import-ended] นำเข้าเสร็จแล้ว
    [asked-for-keywords] ขอคำสำคัญแล้ว
    [ai-keywords] คำสำคัญ AI
    [ai-denoise] ลบสัญญาณรบกวน AI
    [server-settings] การตั้งค่าเซิร์ฟเวอร์
   *[other] { $tool }
}
assistant-log-title-value = { $tool ->
    [rating] การให้คะแนน: { $value }
    [color-label] ป้ายสี: { $value }
    [flag] ธง: { $value }
    [keywords] คำสำคัญ: { $value }
    [new-folder] โฟลเดอร์ใหม่: { $value }
    [preset] พรีเซ็ต: { $value }
    [new-layer] เลเยอร์ใหม่: { $value }
    [layer] เลเยอร์: { $value }
    [import-started] เริ่มนำเข้าแล้ว: { $value }
    [import-ended] นำเข้าเสร็จแล้ว: { $value }
    [asked-for-keywords] ขอคำสำคัญแล้ว: { $value }
    [ai-keywords] คำสำคัญ AI: { $value }
    [ai-denoise] ลบสัญญาณรบกวน AI: { $value }
   *[other] { $tool }: { $value }
}
assistant-log-outcome = { $outcome ->
    [started] ยังไม่เสร็จ
    [partial] ทำงานได้บางส่วน
    [error] ล้มเหลว
    [rejected] ปฏิเสธ ไม่มีอะไรเปลี่ยน
    [unknown] ขัดจังหวะ อาจเปลี่ยนบางอย่าง
   *[other] { $outcome }
}
assistant-log-photos-more = { $count } ภาพหรือมากกว่า
assistant-log-show = แสดง
assistant-log-show-hint = เลือกภาพเหล่านี้ในคลังภาพ
assistant-log-disabled-import = ทำการนำเข้าหรือการเปรียบเทียบให้เสร็จก่อน
assistant-log-disabled-missing = คลังภาพไม่มีภาพเหล่านี้อีกต่อไป
assistant-log-no-photos = ไม่มีภาพ
assistant-log-details = { $tool}{ "\u000A" }{ $detail }

# Lumenark Hub settings, connection, setup, and recovery.
hub-settings-title = Lumenark Hub
hub-settings-description = เซิร์ฟเวอร์ที่คุณหรือคนที่คุณรู้จักเรียกใช้ สำหรับแกลเลอรีและโปรเจกต์ที่แชร์ Lumenark ทำงานได้อย่างสมบูรณ์โดยไม่ต้องใช้
hub-settings-toggle = ใช้ Lumenark Hub
hub-status-waiting = กำลังรอ Hub…
hub-field-server = เซิร์ฟเวอร์
hub-field-port = พอร์ต
hub-address-https-hint = Lumenark เชื่อมต่อด้วย HTTPS เว้นพอร์ตว่างหากคุณไม่ทราบ
hub-button-connect = เชื่อมต่อ
hub-setup-found = ✔ พบ Hub { $version } คุณต้องการเชื่อมต่อคอมพิวเตอร์นี้อย่างไร?
hub-setup-kind-first = Hub ใหม่
hub-setup-kind-add = ฉันมีคอมพิวเตอร์เครื่องอื่น
hub-setup-kind-join = ฉันได้รับเชิญ
hub-setup-kind-recover = ฉันทำคอมพิวเตอร์หาย
hub-setup-desc-first = คอมพิวเตอร์นี้กลายเป็นคอมพิวเตอร์แรกของ Hub คุณได้รับรหัสกู้คืนที่ต้องเก็บในที่ปลอดภัย
hub-setup-desc-add = เปิดหน้านี้บนคอมพิวเตอร์ที่เชื่อมต่ออยู่แล้ว เลือก "เพิ่มคอมพิวเตอร์" และป้อนรหัสที่นี่ คอมพิวเตอร์นี้ได้รับสิทธิ์ทั้งหมดของคุณ
hub-setup-desc-join = ป้อนรหัสที่มีคนให้คุณสำหรับโปรเจกต์ของพวกเขา รหัสใช้ได้ครั้งเดียว และ 15 นาที
hub-setup-desc-recover = ป้อนรหัสกู้คืนของคุณ คอมพิวเตอร์เครื่องอื่นทั้งหมดของคุณสูญเสียสิทธิ์เข้าถึง รหัสใช้ได้ครั้งเดียว และคุณได้รับรหัสใหม่
hub-field-recovery-code = รหัสกู้คืน
hub-field-code = รหัส
hub-field-computer-name = ชื่อคอมพิวเตอร์นี้
hub-field-your-name = ชื่อของคุณ
hub-field-your-name-hint = ผู้อื่นเห็น
hub-button-set-up = ตั้งค่า Hub
hub-button-connect-computer = เชื่อมต่อคอมพิวเตอร์นี้
hub-button-join-project = เข้าร่วมโปรเจกต์
hub-button-recover = กู้คืนสิทธิ์เข้าถึง
hub-connected-server = เซิร์ฟเวอร์: { $server }
hub-button-change-server = เปลี่ยน…
hub-status-connected = ✔ เชื่อมต่อแล้ว เวอร์ชัน { $version }
hub-guest-description = Hub นี้เป็นของคนอื่น คุณเข้าร่วมโปรเจกต์ของพวกเขาได้ แต่แชร์โปรเจกต์ของตัวเองหรือเผยแพร่แกลเลอรีไม่ได้
hub-computers-guest = คอมพิวเตอร์ของคุณที่มีสิทธิ์เข้าถึง:
hub-computers-owner = คอมพิวเตอร์ที่มีสิทธิ์เข้าถึง:
hub-computer-since = ตั้งแต่ { $date }
hub-computer-this = คอมพิวเตอร์นี้
hub-warning-lost-code = คุณไม่มีรหัสกู้คืนที่ใช้งานได้ เพราะคำตอบของ Hub พร้อมรหัสหาย สร้างรหัสใหม่ เพื่อไม่ให้สูญเสียสิทธิ์เข้าถึง
hub-button-add-computer = เพิ่มคอมพิวเตอร์
hub-button-add-computer-hint = สำหรับบุคคลอื่น แชร์โปรเจกต์และเชิญที่นั่น
hub-button-new-recovery-code = รหัสกู้คืนใหม่…
hub-button-new-recovery-code-hint = หากคุณหารหัสไม่พบ หรือมีคนอื่นเห็น
hub-button-disconnect = ตัดการเชื่อมต่อคอมพิวเตอร์นี้
hub-button-disconnect-local = ตัดการเชื่อมต่อโดยไม่บอก Hub
hub-button-disconnect-local-hint = ลบ key จากคอมพิวเตอร์นี้ Hub ยังแสดงรายการคอมพิวเตอร์จนกว่าคุณจะลบบนเครื่องอื่น
hub-pairing-code-label = ป้อนรหัสนี้บนคอมพิวเตอร์อีกเครื่อง:
hub-pairing-code-expiry = ใช้ได้ครั้งเดียว และต่ออีก { $minutes } นาที
hub-pairing-code-warning = เฉพาะสำหรับคอมพิวเตอร์ของคุณเอง: ผู้ใดมีรหัสนี้ได้สิทธิ์ทั้งหมดของคุณ
hub-question-remove-title = ลบ "{ $name }"?
hub-question-remove-text = สูญเสียสิทธิ์เข้าถึง Hub ทันที ภาพและการแก้ไขอยู่บนเครื่องนั้น
hub-question-disconnect-title = ตัดการเชื่อมต่อคอมพิวเตอร์นี้?
hub-question-disconnect-text = คอมพิวเตอร์นี้สูญเสียสิทธิ์เข้าถึง Hub ภาพและการแก้ไขของคุณอยู่ที่นี่{ $only-kind ->
    [only] { " " }เป็นคอมพิวเตอร์เครื่องเดียวที่มีสิทธิ์เข้าถึง ดังนั้นคุณกู้คืนได้เฉพาะด้วยรหัสกู้คืน
   *[other] { "" }
}
hub-question-change-server-title = เปลี่ยนเซิร์ฟเวอร์?
hub-question-change-server-text = เซิร์ฟเวอร์อื่นต้องตั้งค่าของตัวเอง และโปรเจกต์ที่แชร์หยุดซิงค์ คอมพิวเตอร์นี้เก็บสิทธิ์เข้าถึงปัจจุบัน หากคุณไม่ต้องการ ตัดการเชื่อมต่อก่อน
hub-question-new-recovery-code-title = สร้างรหัสกู้คืนใหม่?
hub-question-new-recovery-code-text = รหัสปัจจุบันหยุดทำงานทันที คอมพิวเตอร์ทั้งหมดเก็บสิทธิ์เข้าถึง
hub-button-disconnect-confirm = ตัดการเชื่อมต่อ
hub-button-create-confirm = สร้าง
hub-recovery-code-title = บันทึกรหัสกู้คืนของคุณ
hub-recovery-code-description = หากคุณทำคอมพิวเตอร์ทั้งหมดหาย รหัสนี้เป็นวิธีกับคืน Hub เดียว รหัสก่อนหน้าไม่ทำงานอีกต่อไป ไม่แสดงอีก และ Lumenark ไม่จัดเก็บ
hub-recovery-code-saved-toggle = ฉันบันทึกรหัสในที่ปลอดภัยแล้ว
hub-button-done = เสร็จ
hub-status-disconnected = คอมพิวเตอร์นี้ตัดการเชื่อมต่อจาก Hub แล้ว
hub-status-disconnected-removal = ตัดการเชื่อมต่อแล้ว ลบคอมพิวเตอร์นี้ออกจากรายการบนเครื่องอื่นด้วย
hub-status-connected-success = คอมพิวเตอร์นี้เชื่อมต่อกับ Hub แล้ว
hub-problem-uncertain-setup = { $problem } อาจทำงานอยู่ดี ลองใหม่
hub-problem-name-not-saved = Hub ไม่ได้ โปรดชื่อของคุณ บันทึกอีกครั้ง { $problem }
hub-problem-key-refused-access-lost = Hub ไม่ยอมรับ key ของคอมพิวเตอร์นี้อีกต่อไป เชื่อมต่อใหม่ ภาพและการแก้ไขของคุณยังอยู่ที่นี่

# Structured HubError variants mapped at the app boundary.
hub-error-address = { $kind ->
    [empty] ป้อนที่อยู่เซิร์ฟเวอร์
    [invalid] "{ $server }" ไม่ใช่ที่อยู่เซิร์ฟเวอร์
    [has-credentials] ที่อยู่ต้องไม่มีชื่อผู้ใช้หรือรหัสผ่าน
    [has-extra] ป้อนเฉพาะเซิร์ฟเวอร์ เช่น { $host } โดยไม่มีสิ่งที่ตามมา
    [needs-https] Lumenark เชื่อมต่อด้วย HTTPS เท่านั้น มิฉะนั้นผู้อื่นในเครือข่ายอาจอ่าน key ได้ Hub ต้องมีใบรับรอง
    [invalid-port] พอร์ตต้องเป็น 1 ถึง 65535
   *[other] { $kind }
}
hub-error-connection = { $kind ->
    [disconnected] { $server } สิ้นสุดการเชื่อมต่อแล้ว
    [certificate] คอมพิวเตอร์นี้ไม่เชื่อถือใบรับรองของ { $server } ติดตั้งใบรับรองในระบบปฏิบัติการ หรือตรวจสอบที่อยู่
    [timeout] { $server } ไม่ตอบทันเวลา
    [unreachable] เข้าถึง { $server } ไม่ได้ ตรวจสอบที่อยู่และการเชื่อมต่อ
   *[raw] { $technical-details }
}
hub-error-not-a-hub = ไม่มี Lumenark Hub ที่ { $server } ตรวจสอบที่อยู่และพอร์ต
hub-error-hub-is-newer = Hub นี้ใหม่เกินไปสำหรับเวอร์ชันนี้ของ Lumenark อัปเดต Lumenark (Hub { $version })
hub-error-hub-is-older = Hub นี้เก่าเกินไปสำหรับเวอร์ชันนี้ของ Lumenark อัปเดต Hub (Hub { $version })
hub-error-key-refused = Hub ไม่ยอมรับ key ของคอมพิวเตอร์นี้อีกต่อไป เชื่อมต่อใหม่
hub-error-already-set-up = ตั้งค่า Hub นี้แล้ว เพิ่มคอมพิวเตอร์นี้ด้วยรหัสจากเครื่องที่เชื่อมต่อ
hub-error-invalid-code = รหัสผิด ใช้แล้ว หรือหมดอายุ ขอรหัสใหม่
hub-error-not-allowed = คุณไม่มีสิทธิ์ทำสิ่งนี้ ขอเจ้าของ Hub
hub-error-needs-https = Hub ไม่ยอมรับการเชื่อมต่อที่ไม่มี HTTPS
hub-error-busy = Hub ได้รับคำขอมากเกินไป ลองใหม่ใน { $seconds } วินาที
hub-error-not-found = Hub ไม่มีสิ่งนี้อีกต่อไป
hub-error-access-ended = คุณไม่มีสิทธิ์เข้าถึงโปรเจกต์นี้อีกต่อไป
hub-error-not-ready = ไฟล์ยังไม่อยู่ใน Hub
hub-error-too-large = Hub ไม่รับไฟล์ขนาดนี้
hub-error-refused = Hub ทำสิ่งนี้ไม่ได้: { $technical-details }
hub-error-hub = Hub มีปัญหา: { $technical-details }
hub-error-local = { $technical-details }

# App-owned Plugin window and effect chrome.
plugin-settings-hint = ปลั๊กอินเพิ่มเอฟเฟกต์ ซึ่งคุณใช้เป็นเลเยอร์ อ่านไฟล์ของคุณหรือใช้เครือข่ายไม่ได้
plugin-install = ติดตั้ง…
plugin-install-hint = เลือกไฟล์ .wasm
plugin-none-installed = ไม่มีปลั๊กอินติดตั้ง
plugin-file-problem = { $name }: { $technical-details }
plugin-status-installed = ติดตั้งปลั๊กอิน "{ $name }" แล้ว
plugin-status-updated = อัปเดตปลั๊กอิน "{ $name }" แล้ว
plugin-effect-menu = เอฟเฟกต์
plugin-effect-menu-empty = เอฟเฟกต์มาจากปลั๊กอิน
plugin-effect-warning = เอฟเฟกต์นี้ไม่ทำงาน: { $technical-details } ภาพแสดงโดยไม่มีเอฟเฟกต์ หากต้องการส่งออกภาพ ซ่อนเลเยอร์นี้
plugin-effect-missing = { $name } ({ $id })
plugin-error-change-effect = เปลี่ยนเอฟเฟกต์ไม่สำเร็จ: { $technical-details }
plugin-enabled-hint = ปลั๊กอินใช้งานได้หรือไม่
plugin-remove-confirmation = ภาพที่มีเอฟเฟกต์นี้จะแสดงโดยไม่มีเอฟเฟกต์ ส่งออกได้เฉพาะเมื่อเลเยอร์ถูกซ่อน
plugin-remove-confirm = ลบปลั๊กอิน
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
plugin-file-filter = ปลั๊กอิน
plugin-parameter-name = { $name }
plugin-error-raw = { $technical-details }
plugin-error-not-a-plugin = ใช้ปลั๊กอินไม่ได้: นี่ไม่ใช่ปลั๊กอินสำหรับ Lumenark
plugin-error-manifest = ใช้ปลั๊กอินไม่ได้: คำอธิบายของปลั๊กอินผิด: { $technical-details }
plugin-error-too-new = ใช้ปลั๊กอินไม่ได้: ปลั๊กอินต้องใช้เวอร์ชันที่ใหม่กว่าของ Lumenark
plugin-error-access = ใช้ปลั๊กอินไม่ได้: ปลั๊กอินต้องการเข้าถึงบางสิ่งที่ Lumenark ไม่อนุญาต: { $technical-details }
plugin-error-incomplete = ใช้ปลั๊กอินไม่ได้: ปลั๊กอินไม่สมบูรณ์: { $technical-details }
plugin-error-damaged = ใช้ปลั๊กอินไม่ได้: ปลั๊กอินเสียหาย: { $technical-details }
plugin-error-too-slow = ใช้ปลั๊กอินไม่ได้: ปลั๊กอินใช้เวลานานเกินไป
plugin-error-stopped = ใช้ปลั๊กอินไม่ได้: ปลั๊กอินหยุดด้วยข้อผิดพลาด: { $technical-details }
