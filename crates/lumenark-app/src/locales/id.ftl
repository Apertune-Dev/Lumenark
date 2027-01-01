# lumenark: tag = id
# lumenark: autonym = Bahasa Indonesia
# lumenark: script = Latn
# lumenark: direction = ltr
# lumenark: origin = ai-assisted
# lumenark: review = unreviewed
# lumenark: technical = validated

# The main window title. The product name is not translated.
main-window-title = Lumenark

# The main window title of a development build, which uses its own catalog and
# settings. The suffix tells development builds apart.
main-window-title-development = Lumenark (pengembangan)

# The title of the app-owned startup error dialog. Native buttons and window
# chrome follow the operating system, not this catalog.
startup-error-title = Lumenark

# The message wrapper of the app-owned startup error dialog.
# { $technical-details } is the raw, untranslated diagnostic of the operating
# system or a library. It is identified as technical details and is never
# claimed as translated.
startup-error-description = Lumenark harus ditutup: { $technical-details }

# Application shell and status foundation. Product names, credit names,
# license identifiers, URLs, paths, and raw diagnostics are not translated.
status-ready = Siap
# { $technical-details } is why the graphics card cannot be used.
status-uses-cpu = Menggunakan renderer CPU yang lebih lambat ({ $technical-details })
status-without-effect = Efek “{ $name }” tidak dapat digunakan: { $technical-details }
error-folder-open = Gagal membuka folder: { $technical-details }
status-with-technical-details = { $status } — { $technical-details }
app-version = Versi { $version }
settings-label = Pengaturan
shortcut-hint = { $action } ({ $shortcut })
menu-settings = Pengaturan…
menu-plugins = Plugin…
menu-galleries = Galeri…
menu-shared-projects = Proyek bersama…
menu-import-history = Riwayat impor…
menu-assistant-changes = Perubahan oleh asisten…
menu-catalog-backup = Cadangan katalog…
menu-about = Tentang…
menu-exit = Keluar
menu-tooltip = Menu
module-library = Pustaka
module-develop = Edit
module-export = Ekspor
module-print = Cetak
module-export-hint-library = Pilih foto yang akan diekspor terlebih dahulu
module-export-hint-photo = Buka foto terlebih dahulu
about-title = Tentang Lumenark
about-credits = Kredit
about-license = Lisensi:
about-home-page = Halaman beranda
device-lost-saved = Kartu grafis berhenti merespons, dan Lumenark harus ditutup. Edit Anda tersimpan. Mulai Lumenark lagi.
device-lost-unsaved = Kartu grafis berhenti merespons, dan Lumenark harus ditutup. Edit terbaru Anda tidak dapat disimpan. Mulai Lumenark lagi.
exit-save-error = Edit terbaru Anda tidak dapat disimpan: { $technical-details }
status-photo-count = { $count ->
    [one] { $count } foto
   *[other] { $count } foto
}
status-video-opened = Video terbuka di pemutar bawaan
error-video-play = Gagal memutar video: { $technical-details }
error-thumbnail-create = Gagal membuat gambar mini: { $technical-details }
error-catalog-read = Gagal membaca katalog: { $technical-details }
status-other-edits = { $author } juga mengedit foto ini. Edit tersebut ada di riwayat
status-other-edits-assistant = Seorang asisten juga mengedit foto ini. Edit tersebut ada di riwayat
status-edits-saved-again = Edit tersimpan lagi
error-edits-save-retry = Gagal menyimpan edit, mencoba lagi: { $technical-details }
status-shared-photo-read-only = Anda tidak dapat mengedit foto proyek bersama ini. Buat salinan virtual untuk mengeditnya
error-edits-read = Gagal membaca edit: { $technical-details }
error-soft-proof = Soft proof nonaktif: { $technical-details }

# A damaged library. Paths and raw diagnostics are values.
recovery-checking = Memeriksa pustaka…
recovery-repairing = Memperbaiki pustaka. Ini dapat memakan waktu beberapa menit…
recovery-replacing = Membuka pustaka…
# { $kind } is a stable structured-kind key from BackupErrorInfo. The raw
# branch is an unstructured diagnostic and remains verbatim technical details.
# Every branch keeps the legacy "Details: " wrapper byte-identical.
recovery-reason = { $kind ->
    [restore-from-itself] Details: Berkas ini adalah katalog itu sendiri. Pilih cadangan
    [backup-missing] Details: Cadangan menghilang: { $path }
    [damaged-copy] Details: Salinan berbeda dari berkas asli
    [catalog-unsupported-version] Details: Versi skema katalog { $found } lebih baru dari versi yang didukung { $supported }
    [catalog-not-found] Details: Katalog tidak ditemukan di jalur: { $path }
    [catalog-in-use] Details: Katalog sedang digunakan
    [catalog-damaged] Details: Katalog rusak: { $technical-details }
   *[raw] Details: { $technical-details }
}
recovery-damaged-title = Pustaka Anda rusak
recovery-damaged-text = Sebagian berkas berisi pustaka dan edit Anda tidak dapat dibaca. Foto Anda tidak terpengaruh. Lumenark dapat mencoba memperbaikinya, dan menyimpan berkas yang rusak.
recovery-damaged-open = Anda dapat melanjutkan tanpa memperbaikinya, tetapi foto dapat hilang, kerusakan dapat memburuk, dan perubahan Anda sekarang dapat hilang.
recovery-wait = Untuk memperbaikinya, tunggu hingga impor, ekspor, dan tugas lainnya selesai.
recovery-repair = Coba perbaiki
recovery-show-backups = Tampilkan cadangan…
recovery-not-now = Tidak sekarang
recovery-close = Tutup Lumenark
recovery-try-again = Coba lagi
recovery-incomplete-title = Pustaka hanya dapat diperbaiki sebagian
recovery-saved-photos = { $count ->
    [one] { $count } foto dapat diselamatkan.
   *[other] { $count } foto dapat diselamatkan.
}
recovery-lost-photos = { $count ->
    [one] Setidaknya { $count } foto hilang dari pustaka. Berkasnya tidak terpengaruh, dan Anda dapat mengimpornya lagi.
   *[other] Setidaknya { $count } foto hilang dari pustaka. Berkasnya tidak terpengaruh, dan Anda dapat mengimpornya lagi.
}
recovery-lost-edits = { $count ->
    [one] { $count } foto kembali ke edit sebelumnya, atau tidak memiliki edit.
   *[other] { $count } foto kembali ke edit sebelumnya, atau tidak memiliki edit.
}
recovery-lost-others = { $count ->
    [one] Setidaknya { $count } entri lain hilang, seperti langkah riwayat, folder, atau kata kunci.
   *[other] Setidaknya { $count } entri lain hilang, seperti langkah riwayat, folder, atau kata kunci.
}
recovery-left-projects = Proyek bersama diputuskan, agar tidak ada yang dihapus untuk orang lain. Anda dapat bergabung lagi.
recovery-lost-files = Berkas dari foto yang hilang
recovery-copy-files = Salin daftar
recovery-backup = Cadangan baik terbaru berasal dari { $time }, dengan { $count ->
    [one] { $count } foto.
   *[other] { $count } foto.
}
recovery-no-backup = Tidak ada cadangan yang baik di folder cadangan.
recovery-kept = Berkas yang rusak tetap disimpan, apa pun pilihan Anda.
recovery-use-repaired = Gunakan pustaka yang diperbaiki
recovery-restore = Pulihkan cadangan ini
recovery-failed-title = Pustaka tidak dapat diperbaiki
recovery-empty = Mulai dengan pustaka kosong…
recovery-empty-title = Mulai dengan pustaka kosong?
recovery-empty-text = Foto tetap di tempatnya, dan Anda dapat mengimpornya lagi. Pustaka baru tidak memiliki edit, rating, folder, dan kata kunci Anda. Berkas yang rusak tetap disimpan.
recovery-empty-accept = Mulai kosong
recovery-status-repaired = Pustaka diperbaiki, dan tidak ada kehilangan yang ditemukan. Pustaka memiliki { $count ->
    [one] { $count } foto.
   *[other] { $count } foto.
} Berkas yang rusak disimpan sebagai { $path }
recovery-status-replaced = Pustaka siap. Berkas yang rusak disimpan sebagai { $path }

# Settings window, language selector, and literals owned by settings/window.rs.
# Text inside child settings pages is migrated with those pages.
settings-window-title = Pengaturan
settings-page-general = Umum
settings-page-appearance = Tampilan
settings-page-import = Impor
settings-page-metadata = Metadata
settings-page-collaboration = Kolaborasi
settings-page-color = Layar dan cetak
settings-page-pen = Pena dan tablet
settings-page-export = Ekspor
settings-page-codecs = Kodek

# Codec settings. Provider/library names and versions stay raw at call sites.
# Availability and operation use stable domain keys.
codec-availability = { $status ->
    [built-in] Bawaan
    [installed] Terpasang
    [fallback] Fallback kompatibilitas
    [not-offered] Tidak ditawarkan
   *[missing] Tidak tersedia
}
codec-operation = { $operation ->
    [opening] Membuka
   *[exporting] Mengekspor
}
codec-provider-built-in = Bawaan
codec-provider-original-file-copy = Salinan berkas asli
# { $provider } is a raw technical library name, never translated.
codec-provider-bundled = Disertakan { $provider }
# This registry hint was historically the same bytes on every OS. Do not
# substitute the Library's intentionally OS-specific HEIC guidance.
codec-missing-heic-registry = Foto HEIC memerlukan libheif dengan dekoder untuk HEVC. Di Fedora, pasang libheif-freeworld dari RPM Fusion; di Ubuntu dan Debian, libheif1 dan libheif-plugin-libde265. Setelah itu, mulai ulang aplikasi
# Known non-missing capability details. Missing guidance reuses the shared
# LibraryMissingCodec messages and their stable MissingCodecKind mapping.
codec-detail = { $detail ->
    [always-available] Selalu tersedia
    [installed] Terpasang
    [jxl-installed] Terpasang. Animasi, CMYK, dan warna spot tidak didukung
    [avif-installed] Terpasang. Ekspor HDR 10-bit menggunakan enkoder bawaan
    [avif-fallback] Fallback kompatibilitas: tidak ditemukan enkoder AV1 sistem. Ekspor HDR 10-bit selalu menggunakan enkoder bawaan
    [dng-copy] Ekspor DNG menyalin berkas asli
    [not-offered] Operasi ini tidak ditawarkan
    [jxl-export-not-offered] Ekspor JPEG XL tidak ditawarkan
    [heic-export-not-offered] Ekspor HEIC tidak ditawarkan
    [raw-export-not-offered] Ekspor RAW tidak ditawarkan; ekspor ke JPEG, PNG, TIFF, WebP, atau AVIF
    [video-opening-not-offered] Video disimpan di samping foto; program lain memutarnya
   *[video-export-not-offered] Ekspor video tidak ditawarkan
}
codec-format-video = Video
# The legacy English description contains literal backslash-n sequences, not
# newline characters. The Fluent string literals preserve those exact bytes.
codec-settings-description = Foto JPEG, PNG, TIFF, dan RAW sudah bawaan. HEIC, AVIF, WebP, dan JPEG XL menggunakan pustaka kodek yang terpasang di komputer ini, sehingga yang dapat dibuka tergantung pada yang terpasang. Apple ProRAW memiliki dekoder JPEG XL sendiri di dalam Lumenark dan tidak memerlukan libjxl. Setelah memasang kodek, tekan tombol Pindai ulang.
codec-settings-rescan = Pindai ulang
codec-settings-rescan-hint = Muat ulang pustaka kodek, misalnya setelah memasang satu kodek
codec-settings-rescan-status = Pustaka kodek dipindai ulang
codec-settings-format-header = Format
codec-settings-operation-header = Operasi
codec-settings-status-header = Status
codec-settings-provider-header = Penyedia dan panduan
settings-page-backup = Cadangan
settings-page-ai = AI
settings-page-plugins = Plugin
settings-page-shortcuts = Pintasan
settings-metadata-creator = Pembuat dan hak cipta
settings-metadata-custom-fields = Bidang kustom
settings-metadata-custom-templates = Templat untuk bidang kustom
settings-metadata-sidecars = Sidecar XMP
settings-color-screen = Warna layar
settings-color-hdr = Rentang dinamis tinggi
settings-color-soft-proof = Soft proof
settings-export-defaults-hint = Ini adalah pilihan yang sama seperti di Ekspor. Pilihan ini digunakan untuk setiap foto yang diekspor tanpa preset.
language-title = Bahasa
language-system-default = Bawaan sistem
catalog-label-source = { $autonym } · Sumber
catalog-label-ai-draft = { $autonym } · Draf AI
catalog-label-ai-assisted-reviewed = { $autonym } · Berbantuan AI · sudah ditinjau
catalog-label-unreviewed = { $autonym } · Belum ditinjau
catalog-label-reviewed = { $autonym } · Sudah ditinjau
language-catalog-not-loaded = Katalog “{ $requested }” tidak dapat dimuat.
language-explicit-fallback = “{ $requested }” tidak tersedia; menggunakan { $active-name } ({ $active-tag }).
language-explicit-matched = “{ $requested }” cocok dengan { $active-name } ({ $active-tag }).
language-system-fallback = Tidak ada bahasa sistem yang cocok dengan katalog terpasang; menggunakan { $active-name } ({ $active-tag }).
# The button opens the folder where users put language files.
language-open-folder = Buka folder bahasa
language-open-folder-hint = Letakkan berkas bahasa (.ftl) ke folder ini untuk menambah atau memperbaiki bahasa, lalu pilih bahasa lagi
language-progress = { $translated } dari { $total } teks diterjemahkan. Bahasa Inggris digunakan untuk sisanya.
# { $file } is the name of a language file, and { $technical-details } the untranslated reason.
language-file-broken = “{ $file }” tidak dapat digunakan: { $technical-details }
language-file-says-english = “{ $file }” masih menyatakan bahwa itu bahasa Inggris. Ubah baris di bagian atasnya yang dimulai dengan “# lumenark:”
language-file-right-to-left = “{ $file }” tidak dapat digunakan: Lumenark belum dapat menampilkan teks dari kanan ke kiri
language-file-outdated = { $count ->
    [one] “{ $file }” memiliki 1 teks yang tidak sesuai dengan versi Lumenark ini. Bahasa Inggris digunakan untuk teks itu.
   *[other] “{ $file }” memiliki { $count } teks yang tidak sesuai dengan versi Lumenark ini. Bahasa Inggris digunakan untuk teks-teks itu.
}
language-system-effective = Bahasa efektif: { $active-name } ({ $active-tag }).
settings-profiles-title = Profil pengaturan
settings-profiles-description = Berbagai set pengaturan, misalnya untuk rumah dan untuk studio.
settings-start-with = Mulai dengan
settings-show-filmstrip = Tampilkan strip film di bawah foto
settings-read-ahead = Baca foto berikutnya dan sebelumnya lebih dulu
settings-read-ahead-hint = Foto lebih cepat dibuka, tetapi memerlukan memori hingga 1 GB
settings-histogram = Histogram
histogram-brightness = Cahaya
settings-show-photo-map = Tampilkan peta untuk foto dengan lokasi
settings-map-privacy = Peta berasal dari OpenStreetMap, yang dapat melihat area yang Anda lihat. Tanpa peta, Lumenark tidak menghubunginya, dan tetap menampilkan koordinat dan tempatnya.
settings-restore-panel-layout = Pulihkan tata letak panel
settings-restore-panel-layout-hint = Kembalikan panel di samping foto ke tempat semula
status-panels-restored = Panel kembali ke tempat semula
settings-interface-title = Antarmuka
settings-reset-interface = Atur ulang antarmuka…
settings-reset-interface-hint = Kembali ke tampilan Lumenark saat pertama kali Anda memulainya
settings-reset-confirmation = Ini mengatur ulang tema, ukuran teks, panel dan ukurannya, strip film, histogram, ukuran gambar mini, apa yang dibuka Lumenark saat mulai, dan bahasa ke Bawaan sistem. Perubahan tema yang tidak Anda simpan akan hilang.
settings-reset-preserved = Foto, edit, tema tersimpan, profil pengaturan, pintasan, dan semua pengaturan lain tetap ada.
settings-reset-confirm = Atur ulang
dialog-cancel = Batal
status-interface-reset = Antarmuka kembali seperti semula
settings-import-description = Apa yang disarankan saat Anda mengimpor foto. Anda dapat mengubahnya setiap kali.
settings-import-photos = Impor foto
settings-new-raw = Foto RAW baru
settings-sharpen-new-raw = Mulai dengan penajaman dan pengurangan noise
settings-sharpen-new-raw-hint = Kamera melakukan hal yang sama pada foto JPEG-nya. Pengurangan noise tergantung pada nilai ISO. Foto yang sudah ada di pustaka tidak berubah.
settings-correct-lens-new-raw = Mulai dengan lensa yang dikoreksi
settings-correct-lens-new-raw-hint = Menggunakan basis data lensa, atau yang disimpan kamera dalam foto. Foto yang sudah ada di pustaka tidak berubah.
settings-watched-folder = Folder pantauan
settings-files = Berkas
settings-tethered-sessions = Sesi tethering

# Settings profiles. Profile names, setting names, paths, and missing-item
# diagnostics are values, not translated fragments.
profile-save-as-menu = Simpan sebagai profil…
profile-none = Tidak ada
profile-selected-changed = { $name } (diubah)
profile-no-profiles = Belum ada profil
profile-save-as = Simpan sebagai…
profile-save-as-hint = Simpan semua pengaturan dan tata letak panel dengan satu nama
profile-import = Impor…
profile-import-hint = Tambahkan profil dari berkas, lalu gunakan
profile-undo-switch = Urungkan pergantian
profile-undo-switch-hint = Kembalikan pengaturan yang Anda miliki sebelumnya
profile-always-start = Selalu mulai dengan profil ini
profile-always-start-hint = Perubahan pengaturan hanya disimpan jika Anda memperbarui profil
profile-name-hint = Nama
profile-rename = Ganti nama
profile-rename-menu = Ganti nama…
profile-replace = Ganti
profile-save = Simpan
status-profile-previous-restored = Pengaturan sebelumnya kembali
status-profile-renamed = Profil diganti nama menjadi “{ $name }”
status-profile-deleted = Profil “{ $name }” dihapus
status-profile-start-with = Lumenark mulai dengan profil “{ $name }”
status-profile-start-last = Lumenark mulai dengan pengaturan terakhir
error-profile-use = Gagal menggunakan profil: { $technical-details }
profile-rejected-settings = Versi Lumenark ini tidak dapat menggunakan: { $names }
error-profile-save = Gagal menyimpan profil: { $technical-details }
status-profile-applied = Pengaturan “{ $name }” digunakan
status-profile-saved = Profil “{ $name }” disimpan
error-profiles-save = Gagal menyimpan profil: { $technical-details }
status-profile-exported = Diekspor ke { $path }
error-profile-export = Gagal mengekspor profil: { $technical-details }
error-profile-import = Gagal mengimpor profil: { $technical-details }
status-profile-imported = Profil “{ $name }” diimpor
profile-import-missing-header = Tidak ada di komputer ini, jadi pengaturan Anda tetap:
# Settings-profile import missing-path problems. { $kind } is the stable
# MissingPathKind key selecting the branch; { $path } is the raw user path,
# never translated. Each branch renders "{label}: { $path }" byte-identical
# to the previous services Display format.
profile-import-missing-path = { $kind ->
    [screen-profile] Profil warna layar: { $path }
    [soft-proof-profile] Profil untuk soft proof: { $path }
    [export-color-profile] Profil warna untuk ekspor: { $path }
    [export-folder] Folder untuk ekspor: { $path }
    [import-folder] Folder untuk impor: { $path }
    [watched-folder] Folder pantauan: { $path }
    [watched-destination] Folder untuk foto dari folder pantauan: { $path }
    [tether-folder] Folder untuk tethering: { $path }
   *[profile-import-missing-path-raw] { $path }
}
profile-update = Perbarui
profile-update-hint = Simpan pengaturan saat ini di “{ $name }”
profile-update-disabled-hint = Pengaturan sama seperti di profil
profile-more = Lainnya
profile-export-menu = Ekspor…
profile-export-hint = Simpan sebagai berkas untuk komputer lain. Berkas ini berisi teks pembuat dan hak cipta Anda, serta nama folder, tetapi tidak pengaturan cadangan
profile-delete = Hapus
profile-delete-hint = Pengaturan saat ini tetap seperti adanya
profile-file-filter = Profil pengaturan

# Common black-point, soft-proof, and watermark controls. ICC/RGB/CMYK and
# "version 4" are technical tokens. Enum keys are stable app-side values.
settings-black-point-compensation = Kompensasi titik hitam
settings-black-point-compensation-hint = Membuat bayangan sedikit lebih terang, karena tidak ada cetakan yang setogelap layar. Tanpa ini, detail di bayangan yang sangat gelap hilang. Tabel perseptual pada profil yang lebih baru (versi 4) selalu melakukan ini.
settings-soft-proof-enabled = Tampilkan foto seperti tampilannya saat dicetak
settings-soft-proof-no-profile = Profil: Tanpa profil
settings-soft-proof-profile = Profil: { $file-name }
settings-soft-proof-profile-hint = Profil ICC dari printer dan kertas, untuk RGB atau CMYK
file-filter-color-profiles = Profil warna
settings-soft-proof-intent = Maksud
rendering-intent = { $intent ->
   *[perceptual] Perseptual
    [relative-colorimetric] Colorimetrik relatif
}
settings-gamut-warning = Peringatan gamut
settings-gamut-warning-hint = Sorot warna yang tidak dapat direproduksi printer.
settings-watermark-enabled = Tanda air saat ekspor
settings-watermark-enabled-hint = Diterapkan pada setiap ekspor. Tanda air proyek mengalahkan ini.
settings-watermark-text = Teks
settings-watermark-position = Posisi
settings-watermark-size = Ukuran
settings-watermark-size-value = { $scale } dari lebar
settings-watermark-opacity = Opasitas
settings-watermark-color = Warna
watermark-position = { $position ->
   *[top-center] Tengah atas
    [top-left] Kiri atas
    [top-right] Kanan atas
    [center-left] Kiri tengah
    [center] Tengah
    [center-right] Kanan tengah
    [bottom-left] Kiri bawah
    [bottom-center] Tengah bawah
    [bottom-right] Kanan bawah
}
watermark-color = { $color ->
   *[white] Putih
    [black] Hitam
}

# Assistant and before/after compare feedback. Zero uses a separate complete
# message because English plural rules have no numeric zero category.
status-assistant-changed-library = Asisten mengubah pustaka
status-assistant-changed = { $count ->
    [one] Asisten mengubah satu foto
   *[other] Asisten mengubah { $count } foto
}
status-assistant-edited-photo = { $author } mengedit foto ini. Anda dapat mengurungkannya
status-assistant-edited-photo-default = Asisten mengedit foto ini. Anda dapat mengurungkannya
error-assistant-read-edits = Gagal membaca edit yang dibuat di tempat lain: { $technical-details }
error-edited-elsewhere = Foto diedit di tempat lain pada waktu yang sama
settings-assistants-title = Asisten
settings-assistants-description = Asisten dengan MCP, seperti Claude, dapat mengimpor foto, mencari pustaka Anda, serta memberi rating dan mengedit foto. Ini juga berfungsi saat Lumenark terbuka.
settings-assistants-allow-changes = Izinkan perubahan
settings-assistants-allow-changes-hint = Asisten tidak pernah dapat menghapus foto atau mengubah berkas asli
settings-assistants-install-instructions = Tambahkan ini ke pengaturan MCP asisten Anda, lalu mulai lagi:
action-copy = Salin
status-assistant-settings-copied = Pengaturan untuk asisten Anda disalin
settings-assistants-privacy = Asisten dapat mengirim yang dilihatnya ke penyedianya, termasuk pratinjau foto.
settings-assistants-show-changes-hint = Apa yang dilakukan asisten di pustaka ini
settings-assistants-show-changes = Tampilkan perubahan…
status-compare-on = Perbandingan sebelum/sesudah aktif — geser pembatas
status-compare-off = Perbandingan sebelum/sesudah nonaktif

# Opening photos and reports. Paths, filenames, preset names, author/field
# names, and raw diagnostics are values. Report keys are stable app values.
file-filter-photos = Foto
error-open-photo = Gagal membuka foto: { $technical-details }
status-opening-photo = Membuka { $path }…
status-needs-original = Ini memerlukan berkas asli, yang ada di komputer lain dan belum ada di sini
error-open-image = Gagal membuka gambar: { $technical-details }
status-photo-loaded = Dimuat: { $filename } ({ $width }x{ $height })
status-photo-loaded-foreign-edits = Dimuat: { $filename } ({ $width }x{ $height }). Edit asing ditemukan: { $fields }. Bidang global yang didukung diimpor jika kompatibel
opening-report-title = { $report-kind ->
   *[develop] Kompatibilitas edit untuk { $filename }
    [combined] Laporan impor untuk { $filename }
    [comments] Masalah impor komentar untuk { $filename }
}
status-project-preset-applied = Preset proyek “{ $preset-name }” diterapkan
error-open-compare-photo = Gagal membuka foto pembanding: { $technical-details }
dialog-edits-save-confirm = Edit terbaru Anda tidak dapat disimpan: { $technical-details }{ "\u000A\u000A" }Lanjutkan dan hilangkan edit tersebut?
error-file-missing = Berkas hilang, atau drive-nya tidak terhubung: { $path }
error-photo-missing = Foto hilang, atau drive-nya tidak terhubung
error-file-changed = Berkas diubah oleh program lain setelah diimpor: { $path }
error-project-folder-not-found = Folder di disk dari proyek “{ $project }” tidak ditemukan: { $path }. Hubungkan drive-nya, atau pilih folder lain di pengaturan proyek
error-image-not-in-catalog = Foto tidak ada di katalog: { $image }

# Structured service errors: file operations, backup, destination, camera, and
# import/job state. Paths, camera names, and version numbers are values.
error-backup-missing = Cadangan menghilang: { $path }
error-restore-from-itself = Berkas ini adalah katalog itu sendiri. Pilih cadangan
error-damaged-copy = Salinan berbeda dari berkas asli
error-would-overwrite-original = Menolak menimpa gambar asli: { $path }
error-destination-exists = Berkas tujuan sudah ada: { $path }
error-destination-required = Foto di kamera atau kartu memori harus disalin ke folder
error-folder-missing = Folder ini tidak ada: { $path }
error-source-missing = Folder sumber hilang, atau drive-nya tidak terhubung: { $path }
error-destination-missing = Folder tujuan hilang, atau drive-nya tidak terhubung: { $path }
error-copy-changed = Pustaka memiliki foto ini, tetapi berkasnya hilang atau telah diubah: { $path }
error-camera-locked = Kamera tidak menampilkan foto. Buka kuncinya, dan izinkan akses ke berkas jika diminta
error-camera-in-use = Program lain menggunakan kamera. Tutup program yang menampilkan fotonya, lalu hubungkan lagi
error-camera-not-allowed = Sistem tidak mengizinkan akses ke kamera
error-camera-disconnected = Koneksi ke kamera terputus
error-camera-missing = Kamera ini tidak terhubung: { $camera }. Hubungkan dan nyalakan, lalu lanjutkan
error-photo-not-on-camera = Foto tidak ada lagi di kamera
error-job-missing = Impor ini tidak ada lagi
error-job-running = Impor ini sudah berjalan
error-job-not-startable = Impor ini sudah selesai
error-job-version = Impor ini disimpan oleh versi lain aplikasi (format { $version })

# Remaining structured service errors. Paths, preset/camera names, and
# pre-formatted numbers are values. { $technical-details } is the raw,
# untranslated diagnostic payload of a mixed variant; it is identified as
# technical details and is never claimed as translated.
error-still-shared = Proyek masih dibagikan
error-no-camera-jpeg = Foto ini tidak memiliki JPEG dari kamera
error-destination-on-camera = Folder tujuan ada di kamera atau kartu memori
error-camera-not-watchable = Hanya folder yang dapat dipantau, bukan kamera
error-relative-destination = Folder tujuan memerlukan jalur lengkap
error-nested-rule = Folder cerdas tidak dapat didasarkan pada folder cerdas lain
error-no-repair-source = Tidak ada bagian lain foto yang cukup besar. Gunakan ukuran lebih kecil
error-repair-not-found = Perbaikan tidak ada lagi
error-unknown-denoise-network = Noise foto ini dihilangkan dengan versi aplikasi yang lebih baru
error-cancelled = Dibatalkan
error-no-subject = Tidak ada subjek yang menonjol di sana. Gambar kotak lebih dekat di sekitarnya, atau gunakan kuas
error-no-people = Ini tidak ditemukan dalam foto. Orang harus cukup besar dan terlihat
error-no-faces = Tidak ada wajah ditemukan dalam foto. Wajah harus cukup besar dan terlihat
error-no-sky = Tidak ada langit ditemukan dalam foto ini. Gunakan kuas atau gradasi
error-lens-profile-library-full = Pustaka profil lensa mencapai batas jumlah berkas atau ukuran hasil dekode
error-no-lines = Tidak cukup garis yang jelas. Gambar beberapa garis di sepanjang dinding atau tepi
error-nothing-to-group = Tidak ada lapisan untuk dikelompokkan
error-reimport-changed = Sidecar atau status katalog berubah setelah pratinjau impor ulang: { $path }. Pratinjau lagi
error-file-of-other-photo = Berkas ini milik foto lain di pustaka: { $path }
error-different-file = Ini bukan foto yang sama, karena isinya berbeda: { $path }
error-different-kind = Berkas RAW dan format lain tidak dapat saling menggantikan: { $path }
error-preset-missing = Preset edit “{ $preset }” tidak ada lagi
error-camera-ambiguous = Beberapa kamera model ini terhubung: { $camera }. Hubungkan hanya yang benar
error-not-a-brush = Komponen masker { $index } bukan kuas
error-mask-index-out-of-bounds = Indeks komponen masker { $index } di luar batas
error-layer-not-found = Lapisan tidak ditemukan: { $layer }
error-not-a-group = Lapisan { $layer } bukan grup
error-merged-not-added = Foto gabungan tersimpan, tetapi tidak dapat ditambahkan ke pustaka: { $technical-details } ({ $path })
error-camera-reported = Kamera melaporkan galat: { $technical-details }
error-job-store = Kemajuan impor tidak dapat disimpan: { $technical-details }
error-job-damaged = Berkas impor ini rusak: { $technical-details }
error-network = Jaringan AI gagal: { $technical-details }
# Layer-template file problems. problem-kind selects the branch; problem-index,
# problem-name-debug (Rust {:?} format), problem-version, problem-expected,
# mask-kind, mask-width, and mask-height are raw payloads; technical-details is
# the raw wrapped diagnostic. The wrapper prefix "The template file cannot be
# used: " matches the previous ServiceError Display. The problem() prefix
# "template {index} {name:?}: " is baked into each applicable branch,
# byte-identical to the previous flattened strings.
error-template-file = Berkas templat tidak dapat digunakan: { $problem-kind ->
    [no-templates-to-export] tidak ada templat untuk diekspor
    [export-serialization] { $technical-details }
    [import-json-parse] { $technical-details }
    [import-deserialization] { $technical-details }
    [not-json-object] berkas bukan objek JSON
    [no-valid-format] berkas tidak memiliki format yang valid
    [wrong-file-kind] ini jenis berkas lain
    [no-valid-version] berkas tidak memiliki versi yang valid
    [unsupported-version] versi berkas templat lapisan { $problem-version } tidak didukung; diharapkan { $problem-expected }
    [no-template-array] berkas tidak memiliki larik templat
    [no-templates] berkas tidak berisi templat
    [template-not-object] templat { $problem-index } bukan objek JSON
    [template-unknown-fields] templat { $problem-index } memiliki bidang yang tidak dikenal atau hilang
    [name-empty-or-whitespace] templat { $problem-index } { $problem-name-debug }: nama kosong atau memiliki spasi di sekitarnya
    [source-size-invalid] templat { $problem-index } { $problem-name-debug }: ukuran sumber harus berhingga dan positif
    [mask-image] templat { $problem-index } { $problem-name-debug }: { $mask-kind ->
        [no-image] masker subjek tidak memiliki gambar
        [not-an-object] gambar masker subjek bukan objek
        [no-valid-width] masker subjek tidak memiliki lebar yang valid
        [no-valid-height] masker subjek tidak memiliki tinggi yang valid
        [invalid-dimensions] dimensi masker subjek tidak valid { $mask-width }×{ $mask-height }
        [no-valid-runs] masker subjek tidak memiliki run yang valid
        [incomplete-run] masker subjek memiliki run yang tidak lengkap
        [invalid-value] masker subjek memiliki nilai yang tidak valid
        [invalid-run-length] masker subjek memiliki panjang run yang tidak valid
        [too-large] masker subjek terlalu besar
        [runs-dont-match-dimensions] run masker subjek tidak cocok dengan dimensinya
        [expanded-masks-too-large] masker yang diperluas terlalu besar
        [expanded-masks-exceed-limit] masker subjek yang diperluas melebihi 64 MiB
       *[mask-image-raw] { $technical-details }
    }
    [edit-graph-parse] templat { $problem-index } { $problem-name-debug }: { $technical-details }
    [settings-outside-layers] templat { $problem-index } { $problem-name-debug }: graf edit berisi pengaturan di luar tumpukan lapisan
    [no-layers] templat { $problem-index } { $problem-name-debug }: templat tidak berisi lapisan
    [layer-count-mismatch] templat { $problem-index } { $problem-name-debug }: jumlah lapisan tidak cocok dengan graf editnya
    [edit-graph-validation] templat { $problem-index } { $problem-name-debug }: { $technical-details }
   *[template-file-raw] { $technical-details }
}
error-look-file = “{ $name }” tidak dapat digunakan: { $technical-details }
error-lens-profile-file = “{ $name }” tidak dapat digunakan sebagai profil lensa: { $technical-details }
error-invalid-parameter = Parameter tidak valid: { $technical-details }

# UI-displayed ImageError variants. Paths, format/operation names, and
# pre-formatted numbers are values. { $technical-details } is the raw,
# untranslated diagnostic payload of a mixed variant; it is identified as
# technical details and is never claimed as translated. Only variants with a
# verified mapper-routed UI display path are mapped; internal/log-only/MCP-only
# diagnostics keep the raw fallback. error-image-raw is displayed through the
# ServiceError::Merge delegation (MergeError::Image first-phase);
# ServiceError::Image does not display Raw directly today.
error-image-decode = Gagal mendekode gambar di { $path }: { $technical-details }
error-image-heif = Gagal membuka { $path }: { $technical-details }
error-image-codec = Gagal { $operation } { $format } di { $path }: { $technical-details }
error-image-unsupported-format = Format gambar tidak didukung: { $format }
error-image-lens-correction = Koreksi lensa di luar rentang angka yang didukung
error-image-io = Galat IO: { $technical-details }
error-image-invalid-dimensions = Dimensi gambar tidak valid: { $width }x{ $height }
error-image-raw = Gagal membaca berkas RAW { $path }: { $technical-details }

# UI-displayed MergeError variants. { $name } is the file name only, with the
# same file_name fallback as the previous Display (merge.rs:101-103), so the
# output stays byte-identical. { $technical-details } is the raw, untranslated
# diagnostic payload of a mixed variant. Only variants with a verified
# mapper-routed UI display path are mapped; Cancelled keeps the raw fallback
# because the app guard at merge_window.rs:210-212 discards the error when the
# same progress object is cancelled and shows library-status-merging-stopped
# instead. MergeError::Image delegates to the ImageError messages above.
error-merge-count = Pilih 2 sampai { $count } foto
error-merge-not-raw = Hanya foto RAW yang dapat digabung. { $name } bukan foto RAW
error-merge-other-camera = { $name } berasal dari kamera lain
error-merge-other-size = { $name } berukuran lain
error-merge-unknown-exposure = { $name } tidak menyebutkan bagaimana foto itu diekspos
error-merge-other-scene = { $name } menampilkan hal lain daripada foto-foto lainnya
error-merge-same-exposure = Foto-foto memiliki eksposur yang sama
error-merge-other-focal-length = { $name } diambil dengan panjang fokus lain
error-merge-no-overlap = { $name } tidak cukup tumpang tindih dengan foto-foto lain
error-merge-moved = Foto-foto tidak cocok satu sama lain. Kamera mungkin berpindah tempat di antaranya
error-merge-write = Foto gabungan tidak dapat disimpan: { $technical-details }

# UI-displayed CatalogError variants. { $path } and { $name } are raw values;
# { $found } and { $supported } are pre-formatted numbers; { $technical-details }
# is the raw, untranslated diagnostic payload of a mixed variant. Only variants
# with a verified mapper-routed UI display path are mapped; AlreadyExists,
# InUse, Io, and Audit keep the raw fallback. The five custom-metadata variants
# stay owned by the custom-metadata messages. CatalogError::Edits(CoreError)
# messages bake in the "Cannot read or write edits: " wrapper prefix.
error-catalog-database = Galat basis data: { $technical-details }
error-catalog-not-found = Katalog tidak ditemukan di jalur: { $path }
error-catalog-unsupported-version = Versi skema katalog { $found } lebih baru dari versi yang didukung { $supported }
error-catalog-name-exists = Nama { $name } sudah digunakan di sini
error-catalog-entry-not-found = Folder atau kata kunci tidak ditemukan di katalog
error-catalog-inside-itself = Tidak ada yang dapat dipindahkan ke dalam dirinya sendiri
error-catalog-smart-folder = Folder cerdas berisi foto yang cocok dengan aturannya, tidak lebih
error-catalog-project-nesting = Proyek harus tetap di tingkat teratas, tidak dapat dipindahkan ke dalam folder
error-catalog-rule = Tidak dapat membaca atau menulis aturan folder cerdas: { $technical-details }
error-catalog-invalid-keyword = Kata kunci memerlukan nama tanpa /
error-catalog-damaged = Katalog rusak: { $technical-details }
error-catalog-invalid-comment = Komentar tidak valid: { $technical-details }
error-catalog-edits-serialization = Tidak dapat membaca atau menulis edit: Galat serialisasi: { $technical-details }
error-catalog-edits-unsupported-edit-version = Tidak dapat membaca atau menulis edit: Edit menggunakan versi format { $found }, tetapi aplikasi ini mendukung hingga { $supported }
error-catalog-edits-unsupported-capture-time-version = Tidak dapat membaca atau menulis edit: Detail waktu pengambilan menggunakan versi { $found }, tetapi aplikasi ini mendukung { $supported }
error-catalog-edits-invalid-capture-time-details = Tidak dapat membaca atau menulis edit: Detail waktu pengambilan tidak valid: { $technical-details }

# UI-displayed CoreError variants arriving through ServiceError::Template(CoreError).
# These messages bake in the "The template cannot be used: " wrapper prefix.
# Only Serialization and UnsupportedEditVersion have verified mapper-routed UI
# paths (layer_templates.rs:339, :429, :492); all other inner variants keep the
# raw fallback.
error-template-serialization = Templat tidak dapat digunakan: Galat serialisasi: { $technical-details }
error-template-unsupported-edit-version = Templat tidak dapat digunakan: Edit menggunakan versi format { $found }, tetapi aplikasi ini mendukung hingga { $supported }

# UI-displayed PeopleError variants. PeopleError has a single variant,
# Model(String): the outer structure maps here and { $technical-details } is
# the raw, untranslated payload string, identified as technical details and
# never claimed as translated. Only variants with a verified mapper-routed UI
# display path are mapped (develop/people_tool.rs:261,
# develop/repair_search.rs:332, develop/area_tools.rs:428,
# develop/layer_templates.rs:460, all via show_task_error); the services-side
# batch template path (develop/layer_template.rs:832-834) is log-only and
# stays raw.
error-people-model = Pencarian dalam foto gagal: { $technical-details }

# Enlargement and progress of prints. "Print" is the module that puts photos on
# pages, for a printer or a PDF file. Paths and printer names are values.
print-enlarge = Perbesar dengan AI
print-enlarge-hint = Foto dengan piksel lebih sedikit dari cetakannya mendapatkan detail baru dari jaringan di komputer ini, hingga empat kali lebarnya. Memakan waktu beberapa detik untuk setiap foto dengan kartu grafis, dan beberapa menit tanpanya. Pratinjau tidak menampilkannya
print-enlarge-count = { $count ->
    [one] Memperbesar { $count } foto
   *[other] Memperbesar { $count } foto
}
print-enlarge-none = Semua foto memiliki piksel yang cukup untuk cetakan ini
print-progress-photo = Foto { $current } dari { $total }
print-progress-photo-part = Foto { $current } dari { $total }, { $percent }%
print-progress-pages = Menyiapkan halaman
print-cancel = Batal
print-cancel-hint = Berhenti tanpa mencetak atau menulis berkas
# A button in the status bar. It stops preparing the current print.
print-stop = Hentikan pencetakan
print-stopping = Menghentikan…
status-print-saved = Disimpan ke { $path }
status-print-sent = Dikirim ke { $printer }
status-print-stopped = Pencetakan dihentikan
error-print = Pencetakan gagal: { $technical-details }
error-printer-list = Gagal mendaftar printer: { $technical-details }
# The question when the app is closed while a print is prepared.
closing-print-title = Cetakan masih disiapkan
closing-print-waiting = Lumenark ditutup setelah pencetakan
closing-print-hint = Jika Anda berhenti sekarang, tidak ada yang dicetak atau disimpan.

# Backup, restore, add-on reports, and Backup-owned closing dialogs. Paths,
# filenames, backup/add-on names, timestamps, and diagnostics are raw values.
backup-window-title = Cadangan katalog
backup-content = Cadangan berisi pustaka Anda, semua edit, preset, dan pengaturan. Juga look yang diimpor, profil kamera dan lensa, plugin, dan profil warna yang Anda pilih, tetapi bukan foto itu sendiri.
backup-file-filter-catalogs = Katalog
# { $interval } is a stable BackupInterval key.
backup-interval-name = { $interval ->
    [always] Setiap kali
    [daily] Sekali sehari
    [weekly] Sekali seminggu
   *[never] Tidak pernah
}
backup-interval-hint = Hanya jika ada yang berubah sejak cadangan terakhir
# { $kind } is a stable BackupKind key.
backup-kind-name = { $kind ->
    [on-exit] Saat menutup
    [manual] Manual
    [before-restore] Sebelum memulihkan
   *[before-update] Sebelum pembaruan
}
# { $kind } is a stable AddOnKind key.
backup-add-on-kind-name = { $kind ->
    [look] Look
    [camera-profile] Profil kamera
   *[plugin] Plugin
}
# { $size } is the raw numeric readout, formatted before localization.
backup-size-kilobytes = { $size } KB
backup-size-megabytes = { $size } MB
backup-ask-when-closing = Tanya saat menutup
backup-ask-me = Tanya saya
backup-and-keep = dan simpan
backup-keep-hint = Yang lebih lama dihapus, kecuali yang Anda buat di sini
backup-folder-button = Folder…
backup-folder-hint = Pilih satu di drive lain, jika drive ini gagal
backup-default-folder = Bawaan
backup-back-up-now = Cadangkan sekarang
backup-no-backups = Tidak ada cadangan di folder ini.
backup-restore-button = Pulihkan…
backup-restore-from-file = Pulihkan dari berkas…
backup-restore-from-file-hint = Misalnya setelah pindah ke komputer lain
backup-restore-page-button = Pulihkan cadangan…
backup-progress = Mencadangkan katalog…
backup-restoring-progress = Memulihkan katalog…
backup-update-progress = Mencadangkan pustaka sebelum diperbarui…
backup-status-backed-up = Dicadangkan ke { $path }
backup-status-updated = Pustaka diperbarui untuk versi ini. Cadangan ada di { $path }
backup-close-hub-recovery = Simpan kode pemulihan Hub sebelum Anda menutup Lumenark
backup-catalog-restore-hint = Pulihkan cadangan untuk melanjutkan. Katalog yang rusak tetap disimpan.
# Error messages use stable structured-kind keys. The raw branch is an
# unstructured diagnostic and remains verbatim technical details. Path,
# version, and diagnostic arguments are raw values, never translated prose.
backup-error-update = { $kind ->
    [restore-from-itself] Berkas ini adalah katalog itu sendiri. Pilih cadangan
    [backup-missing] Cadangan menghilang: { $path }
    [damaged-copy] Salinan berbeda dari berkas asli
    [catalog-unsupported-version] Versi skema katalog { $found } lebih baru dari versi yang didukung { $supported }
    [catalog-not-found] Katalog tidak ditemukan di jalur: { $path }
    [catalog-in-use] Katalog sedang digunakan
    [catalog-damaged] Katalog rusak: { $technical-details }
   *[raw] { $technical-details }
}
backup-error-closing = { $kind ->
    [restore-from-itself] Berkas ini adalah katalog itu sendiri. Pilih cadangan
    [backup-missing] Cadangan menghilang: { $path }
    [damaged-copy] Salinan berbeda dari berkas asli
    [catalog-unsupported-version] Versi skema katalog { $found } lebih baru dari versi yang didukung { $supported }
    [catalog-not-found] Katalog tidak ditemukan di jalur: { $path }
    [catalog-in-use] Katalog sedang digunakan
    [catalog-damaged] Katalog rusak: { $technical-details }
   *[raw] { $technical-details }
}
backup-error-create = { $kind ->
    [restore-from-itself] Gagal mencadangkan katalog: Berkas ini adalah katalog itu sendiri. Pilih cadangan
    [backup-missing] Gagal mencadangkan katalog: Cadangan menghilang: { $path }
    [damaged-copy] Gagal mencadangkan katalog: Salinan berbeda dari berkas asli
    [catalog-unsupported-version] Gagal mencadangkan katalog: Versi skema katalog { $found } lebih baru dari versi yang didukung { $supported }
    [catalog-not-found] Gagal mencadangkan katalog: Katalog tidak ditemukan di jalur: { $path }
    [catalog-in-use] Gagal mencadangkan katalog: Katalog sedang digunakan
    [catalog-damaged] Gagal mencadangkan katalog: Katalog rusak: { $technical-details }
   *[raw] Gagal mencadangkan katalog: { $technical-details }
}
backup-error-list = { $kind ->
    [restore-from-itself] Gagal membaca folder cadangan: Berkas ini adalah katalog itu sendiri. Pilih cadangan
    [backup-missing] Gagal membaca folder cadangan: Cadangan menghilang: { $path }
    [damaged-copy] Gagal membaca folder cadangan: Salinan berbeda dari berkas asli
    [catalog-unsupported-version] Gagal membaca folder cadangan: Versi skema katalog { $found } lebih baru dari versi yang didukung { $supported }
    [catalog-not-found] Gagal membaca folder cadangan: Katalog tidak ditemukan di jalur: { $path }
    [catalog-in-use] Gagal membaca folder cadangan: Katalog sedang digunakan
    [catalog-damaged] Gagal membaca folder cadangan: Katalog rusak: { $technical-details }
   *[raw] Gagal membaca folder cadangan: { $technical-details }
}
backup-error-restore = { $kind ->
    [restore-from-itself] Katalog tidak dipulihkan: Berkas ini adalah katalog itu sendiri. Pilih cadangan
    [backup-missing] Katalog tidak dipulihkan: Cadangan menghilang: { $path }
    [damaged-copy] Katalog tidak dipulihkan: Salinan berbeda dari berkas asli
    [catalog-unsupported-version] Katalog tidak dipulihkan: Versi skema katalog { $found } lebih baru dari versi yang didukung { $supported }
    [catalog-not-found] Katalog tidak dipulihkan: Katalog tidak ditemukan di jalur: { $path }
    [catalog-in-use] Katalog tidak dipulihkan: Katalog sedang digunakan
    [catalog-damaged] Katalog tidak dipulihkan: Katalog rusak: { $technical-details }
   *[raw] Katalog tidak dipulihkan: { $technical-details }
}
backup-catalog-open-status = { $kind ->
    [restore-from-itself] Katalog tidak tersedia, edit tidak akan disimpan: Berkas ini adalah katalog itu sendiri. Pilih cadangan
    [backup-missing] Katalog tidak tersedia, edit tidak akan disimpan: Cadangan menghilang: { $path }
    [damaged-copy] Katalog tidak tersedia, edit tidak akan disimpan: Salinan berbeda dari berkas asli
    [catalog-unsupported-version] Katalog tidak tersedia, edit tidak akan disimpan: Versi skema katalog { $found } lebih baru dari versi yang didukung { $supported }
    [catalog-not-found] Katalog tidak tersedia, edit tidak akan disimpan: Katalog tidak ditemukan di jalur: { $path }
    [catalog-in-use] Katalog tidak tersedia, edit tidak akan disimpan: Katalog sedang digunakan
    [catalog-damaged] Katalog tidak tersedia, edit tidak akan disimpan: Katalog rusak: { $technical-details }
   *[raw] Katalog tidak tersedia, edit tidak akan disimpan: { $technical-details }
}
backup-catalog-open-problem = { $kind ->
    [restore-from-itself] Katalog tidak dapat dibuka: Berkas ini adalah katalog itu sendiri. Pilih cadangan
    [backup-missing] Katalog tidak dapat dibuka: Cadangan menghilang: { $path }
    [damaged-copy] Katalog tidak dapat dibuka: Salinan berbeda dari berkas asli
    [catalog-unsupported-version] Katalog tidak dapat dibuka: Versi skema katalog { $found } lebih baru dari versi yang didukung { $supported }
    [catalog-not-found] Katalog tidak dapat dibuka: Katalog tidak ditemukan di jalur: { $path }
    [catalog-in-use] Katalog tidak dapat dibuka: Katalog sedang digunakan
    [catalog-damaged] Katalog tidak dapat dibuka: Katalog rusak: { $technical-details }
   *[raw] Katalog tidak dapat dibuka: { $technical-details }
}
closing-backup-question = Cadangkan katalog sebelum menutup?
closing-backup-accept = Cadangkan dan tutup
closing-backup-without = Tutup tanpa cadangan
closing-backup-failed-title = Katalog tidak dicadangkan
closing-backup-close-anyway = Tutup saja
closing-export-title = Foto masih diekspor
closing-export-waiting-current = Lumenark ditutup setelah foto saat ini
closing-export-waiting = Lumenark ditutup setelah ekspor
closing-export-hint = Jika Anda berhenti sekarang, Anda dapat melanjutkan sisanya lain kali.
closing-work-finish = Selesaikan, lalu tutup
closing-work-stop = Hentikan dan tutup
closing-work-cancel-hint = Jangan tutup
updating-failed-title = Pustaka tidak dicadangkan
updating-warning = Versi Lumenark ini harus memperbarui pustaka Anda. Versi lebih lama tidak dapat membukanya setelahnya, dan tanpa cadangan Anda tidak dapat kembali.
updating-continue = Perbarui tanpa cadangan
updating-close = Tutup Lumenark
# { $name } is a raw chosen filename; { $time } is a raw formatted timestamp.
backup-restore-file-question = Pulihkan { $name }?
backup-restore-list-question = Pulihkan cadangan dari { $time }?
backup-restore-question-text = Pustaka dan semua edit kembali seperti saat itu. Perubahan sejak saat itu hilang, kecuali Anda memulihkan cadangan yang dibuat sekarang. Berkas foto tidak berubah. Riwayat impor dikosongkan, juga untuk impor yang belum selesai.
backup-restore-accept = Pulihkan
backup-restore-with-settings = Pulihkan juga pengaturan dan preset
backup-restore-with-settings-hint = Juga menambahkan profil warna (ICC) yang hilang. Pengaturan cadangan tetap seperti adanya
backup-restore-missing-add-ons = Look, profil kamera, dan plugin yang hilang selalu ditambahkan.
# One complete message owns all restore-report punctuation and word order.
# Presence keys are stable: zero/nonzero, missing/other, and none/present.
# { $count } and { $added } are numeric plural operands. { $added } is only an
# aggregate count: these legacy aggregate branches do not claim per-kind counts.
# { $damaged } is a raw path; { $problem } is rendered from its own stable status.
backup-restore-summary = Katalog dipulihkan, dengan { $count ->
    [one] { $count } foto
   *[other] { $count } foto
}{ $damaged-kind ->
    [zero] { "" }
   *[nonzero] . Yang rusak disimpan sebagai { $damaged }
}{ $settings-kind ->
    [missing] . Cadangan tidak berisi pengaturan dan preset
   *[other] { "" }
}{ $problem-kind ->
    [none] { "" }
   *[present] . { $problem }
}{ $added-kind ->
    [zero] { "" }
   *[nonzero] . Ditambahkan { $added ->
        [one] { $added } look, profil, atau plugin
       *[other] { $added } look, profil, atau plugin
    }
}
backup-settings-restore-failed = Pengaturan dan preset tidak dipulihkan: { $technical-details }
backup-add-ons-title = Beberapa foto dapat tampil berbeda
backup-add-ons-missing-label = Foto menggunakan ini, tetapi tidak ada di komputer ini:
backup-add-ons-missing-help = Impor look dan profil kamera di bawah “Look” dalam mode Edit, dan pasang plugin di pengaturan. Foto tetap menyimpan editnya, dan tampil seperti sebelumnya setelahnya.
backup-add-ons-failed-label = Ini rusak di cadangan, atau tidak dapat disimpan:
backup-add-ons-other-versions-label = Plugin ini terpasang di versi lain, yang disimpan:
backup-add-on-failure-look-list = daftar look
backup-add-on-failure-plugin-disabled-list = daftar plugin yang dinonaktifkan
# Raw names and freshly rendered stable failure descriptions use these complete
# list messages. The recursive `rest` value is never cached.
backup-add-on-list-one = { $name }
backup-add-on-list-two = { $first }, { $second }
backup-add-on-list-many = { $first }, { $rest }

# Shared with the parent Import session; integration keeps one copy of each.
# { $technical-details } is a raw, untranslated diagnostic, identified as
# technical details and never claimed as translated.
technical-details = Detail teknis: { $technical-details }

# One foreign develop field issue. { $property } and { $value } are raw,
# untranslated values. { $kind } is a stable app-side key. { $value-kind } is
# "zero" without a value and "nonzero" with one; the punctuation is in
# placeables so no quotation marks render literally.
develop-field-issue = { $property }: { $kind ->
    [invalid-value] nilai tidak valid
    [out-of-range] di luar rentang yang didukung
    [duplicate-property] properti duplikat
    [unsupported-process-version] versi proses tidak didukung
    [missing-process-version] versi proses tidak ada
    [conflicting-settings] pengaturan bertentangan
    [native-graph-present] graf edit native Lumenark lebih diutamakan
    [catalog-conflict] edit katalog memerlukan konfirmasi eksplisit
   *[unsupported-field] bidang edit tidak didukung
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
    [one] { $photos } foto
   *[other] { $photos } foto
} dan { $videos ->
    [one] { $videos } video
   *[other] { $videos } video
}

# Generic action labels shared by several Library dialogs.
action-save = Simpan
action-add = Tambah
action-delete = Hapus
action-edit = Edit
action-remove = Keluarkan
action-replace = Ganti
action-rename = Ganti nama
action-change = Ubah
action-stop = Hentikan
action-merge = Gabung
library-stopping = Menghentikan…

# Library module: the view, grid, loupe, and compare. Filenames, paths, and
# raw diagnostics are values, not translated fragments.
library-error-read = Gagal membaca pustaka: { $technical-details }
library-error-change = Gagal mengubah pustaka: { $technical-details }
library-status-opening-video = Membuka { $filename } di pemutar video…
library-status-removed-from-folder = Dikeluarkan dari folder: { $count ->
    [one] { $count } foto
   *[other] { $count } foto
}
library-status-keyword-removed = Kata kunci dihapus: { $count ->
    [one] { $count } foto
   *[other] { $count } foto
}
library-not-available = Pustaka tidak tersedia. Anda tetap dapat membuka foto satu per satu.
library-open-photo = Buka foto…
library-no-match = Tidak ada foto yang cocok dengan filter.
library-no-photos-here = Tidak ada foto di sini. Seret beberapa foto ke folder untuk menambahkannya.
library-empty = Pustaka Anda kosong
library-import-photos = Impor foto…
library-copy-badge = Salinan { $variant }
library-new-feedback-badge = 💬 { $count } baru
library-missing = Hilang
library-open = Buka
library-export = Ekspor…
library-export-hint = Ekspor foto yang dipilih
library-edits-menu = Edit
library-edits-menu-hint = Salin dan tempel edit, gunakan preset, atau atur ulang
library-folders-menu = Folder
library-change-capture-time = Ubah waktu pengambilan…
library-change-capture-time-hint = Jika jam kamera salah
library-remove-from-library = Keluarkan dari pustaka…
library-delete-from-disk = ⚠ Hapus dari disk…
library-delete-from-disk-hint = Pindahkan asli, sidecar XMP, dan pendamping RAW+JPEG ke tong sampah OS. Ini bukan penghapusan hanya dari katalog
library-open-hint-video = Putar video ini di pemutar bawaan sistem
library-open-hint-awaited = Tampilkan pratinjau foto ini
library-open-hint-edit = Edit foto ini
library-no-preview = Tidak ada pratinjau
library-missing-codec-heic = { $os ->
    [linux] Foto HEIC memerlukan libheif dengan dekoder untuk HEVC. Di Fedora, pasang libheif-freeworld dari RPM Fusion; di Ubuntu dan Debian, libheif1 dan libheif-plugin-libde265. Setelah itu, mulai ulang aplikasi
    [windows] Foto HEIC memerlukan “HEIF Image Extensions” dan “HEVC Video Extensions” dari Microsoft Store. Setelah itu, mulai ulang aplikasi
    [macos] Foto HEIC memerlukan dekoder HEVC sistem. Setelah itu, mulai ulang aplikasi
   *[other] Foto HEIC tidak dapat dibuka di sistem ini
}
library-missing-codec-avif = { $os ->
    [linux] Foto AVIF memerlukan libheif dengan dekoder AV1. Pasang libheif dan plugin dekoder AV1-nya (nama paket berbeda menurut distribusi). Setelah itu, mulai ulang aplikasi
    [windows] Foto AVIF memerlukan libheif dengan dekoder AV1 terpasang. Setelah itu, mulai ulang aplikasi
    [macos] Foto AVIF memerlukan libheif dengan dekoder AV1 terpasang. Setelah itu, mulai ulang aplikasi
   *[other] Foto AVIF memerlukan libheif dengan dekoder AV1 terpasang. Setelah itu, mulai ulang aplikasi
}
library-missing-codec-jxl = { $os ->
    [linux] Foto JPEG XL memerlukan libjxl. Di Fedora, pasang libjxl; di Ubuntu dan Debian, libjxl0.7 atau libjxl0.11. Setelah itu, mulai ulang aplikasi
    [windows] Foto JPEG XL memerlukan libjxl. Pasang pustaka JPEG XL untuk sistem operasi Anda, misalnya dengan Homebrew di macOS. Setelah itu, mulai ulang aplikasi
    [macos] Foto JPEG XL memerlukan libjxl. Pasang pustaka JPEG XL untuk sistem operasi Anda, misalnya dengan Homebrew di macOS. Setelah itu, mulai ulang aplikasi
   *[other] Foto JPEG XL memerlukan libjxl. Pasang pustaka JPEG XL untuk sistem operasi Anda, misalnya dengan Homebrew di macOS. Setelah itu, mulai ulang aplikasi
}
library-missing-codec-webp-decode = { $os ->
    [linux] Foto WebP memerlukan libwebp. Di Fedora, pasang libwebp; di Ubuntu dan Debian, libwebp7. Setelah itu, mulai ulang aplikasi
    [windows] Foto WebP memerlukan libwebp. Pasang pustaka WebP untuk sistem operasi Anda, misalnya dengan Homebrew di macOS. Setelah itu, mulai ulang aplikasi
    [macos] Foto WebP memerlukan libwebp. Pasang pustaka WebP untuk sistem operasi Anda, misalnya dengan Homebrew di macOS. Setelah itu, mulai ulang aplikasi
   *[other] Foto WebP memerlukan libwebp. Pasang pustaka WebP untuk sistem operasi Anda, misalnya dengan Homebrew di macOS. Setelah itu, mulai ulang aplikasi
}
library-missing-codec-webp-export = { $os ->
    [linux] Ekspor WebP memerlukan libwebp dan libwebpmux. Di Fedora, pasang libwebp; di Ubuntu dan Debian, libwebp7 dan libwebpmux3. Setelah itu, mulai ulang aplikasi
    [windows] Ekspor WebP memerlukan libwebp dan libwebpmux. Pasang kedua pustaka WebP untuk sistem operasi Anda, misalnya dengan Homebrew di macOS. Setelah itu, mulai ulang aplikasi
    [macos] Ekspor WebP memerlukan libwebp dan libwebpmux. Pasang kedua pustaka WebP untuk sistem operasi Anda, misalnya dengan Homebrew di macOS. Setelah itu, mulai ulang aplikasi
   *[other] Ekspor WebP memerlukan libwebp dan libwebpmux. Pasang kedua pustaka WebP untuk sistem operasi Anda, misalnya dengan Homebrew di macOS. Setelah itu, mulai ulang aplikasi
}
library-not-for-videos = Ini hanya berfungsi dengan foto. Klik dua kali video untuk memutarnya
library-back-to-grid = Kembali ke kisi (Esc)
library-no-reference-photo = Tidak ada foto referensi
library-loading = Memuat…
library-reference = Referensi
library-candidate = Kandidat
library-previous-candidate = Kandidat sebelumnya (tombol panah kiri)
library-next-candidate = Kandidat berikutnya (tombol panah kanan)
library-right-filename = Kanan: { $filename }
library-no-photo-selected = Tidak ada foto dipilih
library-back-to-grid-button = Kembali ke kisi
library-previous-photo = Foto sebelumnya (tombol panah kiri)
library-next-photo = Foto berikutnya (tombol panah kanan)
library-position-of = { $position } dari { $total }
library-grid = Kisi
library-error-compare-preview = Gagal memperbarui pratinjau perbandingan: { $technical-details }
library-error-preview-update = Gagal memperbarui pratinjau: { $technical-details }

# Library sidebar: places, folder and keyword trees, and their menus. Node
# names are user content and stay raw. { $shared } is "yes" or "no".
library-watch-folder = Pantau folder…
library-watch-folder-hint = Impor foto baru segera setelah muncul di folder, misalnya saat memotret dengan kamera terhubung
library-find-similar = Cari foto serupa…
library-find-similar-hint = Membandingkan tampilan foto yang ditampilkan sekarang, misalnya untuk menemukan salinan lebih kecil. Ini membaca setiap foto satu kali, yang dapat memakan waktu lama, tetapi tidak ada yang berubah sampai Anda memutuskan
library-all-photos = Semua foto
library-unsorted = Tanpa folder
library-projects = Proyek
library-folders = Folder
library-keywords = Kata kunci
library-projects-empty = Buat proyek untuk mengelompokkan suatu kumpulan karya.
library-folders-empty = Buat folder, lalu seret foto ke atasnya.
library-keywords-empty = Pilih foto untuk menambahkan kata kunci padanya.
library-project-settings-title = Pengaturan proyek
library-default-develop-preset = Preset edit bawaan
library-default-develop-preset-hint = Diterapkan saat foto tanpa edit dibuka dalam proyek ini
library-export-preset = Preset ekspor
library-export-preset-hint = Diterapkan saat foto proyek ini diekspor
library-project-disk-folder = Folder di disk
library-project-disk-folder-hint = Untuk berkas proyek ini, seperti foto baru dan ekspor. Berkas yang sudah ada tetap di tempatnya
library-project-disk-folder-none = Tidak ada. Pilih folder atau masukkan jalurnya
library-project-disk-folder-note = Isinya hanya berkas. Edit, rating, dan kata kunci tetap di pustaka, jadi salinan folder tidak berisi semua itu.
library-project-originals-name = Subfolder untuk foto baru
library-project-exports-name = Subfolder untuk ekspor
library-project-folder-used = Folder ini milik proyek “{ $project }”, berada di dalam foldernya, atau memuatnya. Pilih yang lain.
library-project-folder-names = Subfolder memerlukan dua nama berbeda tanpa karakter seperti / atau :
library-project-folder-missing = Folder ini dan folder di sekitarnya tidak ada, atau drive-nya tidak terhubung.
library-project-folder-relative = Masukkan seluruh jalur folder.
library-project-folder-on-camera = Folder ini ada di kamera atau kartu memori. Pilih yang ada di komputer ini atau drive lain.
library-project-folder-failed = Folder tidak dapat dibuat: { $technical-details }
library-project-folder-lost = Folder proyek ini tidak ada. Drive-nya mungkin tidak terhubung. Jika dipindahkan atau diganti nama, pilih tempat barunya dan simpan: foto dengan isi yang sama ditemukan lagi di sana.
library-project-all-inside = Semua foto proyek ini disimpan di dalamnya
library-project-elsewhere = { $count } dari { $total } foto disimpan di tempat lain
library-show-them = Tampilkan
library-only-elsewhere = Hanya foto di luar folder di disk proyek yang ditampilkan
library-show-all-again = Tampilkan semua
library-status-already-in = Sudah ada di { $name }
library-status-added-to = Ditambahkan { $count ->
    [one] { $count } foto
   *[other] { $count } foto
} ke { $name }
library-delete-smart-folder-title = Hapus folder cerdas { $name }?
library-delete-smart-folder-text = { $shared ->
    [yes] Semua foto tetap di pustaka. Folder ini tidak lagi disinkronkan di sini, tetapi tetap ada di Hub dan komputer lain. Anda dapat mengurungkannya hingga menutup Lumenark.
   *[no] Semua foto tetap di pustaka. Anda dapat mengurungkannya hingga menutup Lumenark.
}
library-delete-folder-title = Hapus folder { $name }?
library-delete-folder-text = { $shared ->
    [yes] Subfoldernya juga dihapus. Semua foto tetap di pustaka. Folder ini tidak lagi disinkronkan di sini, tetapi tetap ada di Hub dan komputer lain. Anda dapat mengurungkannya hingga menutup Lumenark.
   *[no] Subfoldernya juga dihapus. Semua foto tetap di pustaka. Anda dapat mengurungkannya hingga menutup Lumenark.
}
library-delete-keyword-title = Hapus kata kunci { $name }?
library-delete-keyword-text = Kata kunci dihapus dari semua foto, beserta kata kunci di dalamnya. Foto tetap di pustaka. Anda dapat mengurungkannya hingga menutup Lumenark.
library-folders-hint = Folder hanya ada di Lumenark. Foto dapat berada di beberapa folder, dan berkasnya tidak pernah dipindahkan
library-keywords-hint = Foto dengan kata kunci juga ditemukan melalui kata kunci di sekitarnya
library-header-menu-hint = Ubah yang dipilih di bawah
library-header-menu-disabled-hint = Pilih sesuatu di bawah terlebih dahulu
library-new-folder-hint = Folder baru
library-new-keyword-hint = Kata kunci baru
library-shared-project-locked = Anda tidak dapat mengubah proyek bersama ini
library-shared-project-menu = Proyek bersama…
library-invite-members = Undang dan anggota…
library-members = Anggota…
library-sync-now = Sinkronkan sekarang
library-stop-sharing = Berhenti berbagi…
library-leave = Keluar…
library-share = Bagikan…
library-edit-rule = Edit aturan
library-project-settings-menu = Pengaturan proyek…
library-import-into-folder = Impor ke folder…
library-new-subfolder = Subfolder baru
library-new-keyword-inside = Kata kunci baru di dalam
library-move-to = Pindahkan ke
library-top-level = Tingkat teratas
library-merge-into = Gabung ke
library-merge-into-hint = Ganti kata kunci ini dengan yang lain di semua foto
library-delete-menu = Hapus…
library-none-choice = — tidak ada —

# Library filter bar and smart-folder rule editing. { $color } is a stable
# app-side key (the canonical catalog value), not translated data.
library-search-hint = Cari
library-at-least = Setidaknya
library-flag-picks = Pilihan
library-flag-none = Tanpa tanda
library-flag-rejects = Ditolak
library-flag-pick = Pilih
library-flag-reject = Tolak
library-date-from = Dari
library-date-to = sampai
library-any-time = Kapan saja
library-last-days = { $days } hari terakhir
library-any-camera = Kamera apa pun
library-any-lens = Lensa apa pun
library-selected-cameras = { $count } kamera
library-selected-lenses = { $count } lensa
library-clear-filter = Hapus filter
library-shown-selected = { $shown } dari { $total } ditampilkan, { $selected } dipilih
library-select-all = Pilih semua
library-select-none = Kosongkan pilihan
library-save-as-smart-folder = Simpan sebagai folder cerdas
library-save-as-smart-folder-hint = Folder yang selalu berisi foto yang ditampilkan sekarang, dan foto baru yang cocok
library-rule-of = Aturan { $name }:
library-rule-hint = Pilih folder atau kata kunci di kiri, dan filter di atas.
library-save-rule = Simpan aturan
library-save-rule-disabled-hint = Folder cerdas tidak dapat didasarkan pada folder cerdas lain
library-match-all = Semua
library-match-all-hint = Semua kondisi harus terpenuhi (AND)
library-match-any = Apa pun
library-match-any-hint = Kondisi apa pun dapat terpenuhi (OR)
library-photo-size-hint = Ukuran foto
library-second-window-hint = Tampilkan foto yang dipilih besar di layar lain
library-second-window = Jendela kedua
library-focus-mode-hint = Tampilkan hanya foto, tanpa panel
library-focus-mode = Mode fokus
library-select-photo-first = Pilih foto terlebih dahulu
library-compare = Bandingkan
library-compare-hint = Bandingkan dua foto berdampingan
library-loupe = Lupe
library-loupe-hint = Tampilkan foto yang dipilih besar
library-grid-hint = Tampilkan foto kecil
library-date-hint = Tahun-bulan-tanggal
library-color-label = { $color ->
    [red] Merah
    [orange] Oranye
    [yellow] Kuning
    [green] Hijau
    [blue] Biru
    [purple] Ungu
   *[magenta] Magenta
}

# Library details panel. Keyword paths and file names are user content.
library-select-photo-hint = Pilih foto untuk memberi rating atau menambahkannya ke folder.
library-double-click-hint = Klik dua kali foto untuk mengeditnya, atau video untuk memutarnya.
library-edits-menu-button = Edit ⏷
library-folders-menu-button = Folder ⏷
library-shared-no-edit = Anda tidak dapat mengedit beberapa foto proyek bersama ini.
library-suggest-keywords = Sarankan kata kunci
library-suggest-keywords-hint = Biarkan AI mencari kata kunci untuk foto yang dipilih
library-file-missing = Berkas hilang
library-file = Berkas
library-jpeg = JPEG
library-taken = Diambil
library-size = Ukuran
# An example of a keyword below another one.
library-keyword-example-hint = Tempat/Italia
library-keyword-remove-hint = { $path }{ "\u000A" }Klik untuk menghapus
library-keyword-removable = { $name } ✖
library-keyword-removable-count = { $name } ({ $count }) ✖
library-new-folder-button = + Folder baru
library-remove-from-folder = Keluarkan dari folder ini
library-remove-from-folder-hint = Foto tetap di pustaka dan di folder lainnya

# Library capture-time dialog. Dates, offsets, and zone names are raw values;
# EXIF and XMP are technical tokens.
library-capture-time-title = Ubah waktu pengambilan dari { $count ->
    [one] { $count } foto
   *[other] { $count } foto
}
library-capture-time-originals-stay = Berkas asli tetap seperti adanya.
library-capture-time-local-unchanged = Nilai tanggal dan waktu lokal tetap tidak berubah.
library-unknown = Tidak diketahui
library-new-utc-offset = Offset UTC baru: { $offset }
library-capture-time-restore-original = Pulihkan nilai berkas asli, termasuk offset dan zonanya.
library-capture-time-offset-error = Masukkan offset seperti +02:00 atau -05:30, atau kosongkan
library-capture-time-exact-error = Masukkan tanggal dan waktu seperti 2025-12-31 18:30:00
library-reset-to-original = Atur ulang ke asli
library-move-by-amount = Geser sebesar suatu jumlah
library-move-by-amount-hint = Misalnya setelah perjalanan dengan zona waktu yang salah
library-later = Kemudian
library-earlier = Lebih awal
library-days = Hari
library-hours = Jam
library-minutes = Menit
library-seconds = Detik
library-exact-time-of-photo = Masukkan waktu tepat sebuah foto
library-exact-time-hint = Misalnya dari jam dalam foto, atau dari kamera lain
library-others-move-same = Yang lain bergeser sebesar jumlah yang sama.
library-year-month-day-hours-minutes = Tahun-bulan-tanggal jam:menit
library-change-utc-offset = Ubah offset UTC
library-change-utc-offset-hint = Misalnya +02:00 atau -05:30. Zona bernama tidak dikonversi.
library-offset-empty-hint = Kosongkan jika offset tidak diketahui. Waktu lokal tetap tidak berubah.
library-same-offset-all = Offset yang sama diterapkan ke setiap foto yang dipilih.
library-previous-photo-hint = Foto sebelumnya
library-next-photo-hint = Foto berikutnya
library-photo = Foto
library-now = Sekarang
library-new = Baru
library-stays-as-it-is = Tetap seperti adanya
library-and-more = Dan { $count } lainnya
library-no-time-to-change = Tanpa waktu untuk diubah, jadi tetap seperti adanya: { $count ->
    [one] { $count } foto
   *[other] { $count } foto
}
library-status-capture-time-changed = Waktu pengambilan diubah: { $count ->
    [one] { $count } foto
   *[other] { $count } foto
}
library-status-capture-time-offset-changed = Offset waktu pengambilan diubah: { $count ->
    [one] { $count } foto
   *[other] { $count } foto
}
library-status-capture-time-reset = Waktu pengambilan diatur ulang: { $count ->
    [one] { $count } foto
   *[other] { $count } foto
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
        [estimated] diperkirakan dari modifikasi berkas
        [edited] diedit
       *[legacy] legacy
    }
    [offset-provenance] { $time } — { $offset }, { $provenance-kind ->
        [none] { "" }
        [exif] EXIF
        [xmp] XMP
        [estimated] diperkirakan dari modifikasi berkas
        [edited] diedit
       *[legacy] legacy
    }
    [zone-provenance] { $time } — { $zone }, { $provenance-kind ->
        [none] { "" }
        [exif] EXIF
        [xmp] XMP
        [estimated] diperkirakan dari modifikasi berkas
        [edited] diedit
       *[legacy] legacy
    }
   *[offset-zone-provenance] { $time } — { $offset }, { $zone }, { $provenance-kind ->
        [none] { "" }
        [exif] EXIF
        [xmp] XMP
        [estimated] diperkirakan dari modifikasi berkas
        [edited] diedit
       *[legacy] legacy
    }
}

# Library comment thread. Author names and comment bodies are user content.
library-comments = Komentar
library-comments-multiple = Komentar diedit satu foto pada satu waktu. Pilih satu foto untuk membaca dan menulis komentarnya.
library-comments-video = Video tidak memiliki komentar di versi ini.
library-no-comments-yet = Belum ada komentar.
library-comment-signed-hint = Komentar baru ditandatangani “{ $author }”. Ubah nama di pengaturan Kolaborasi.
library-write-comment = Tulis komentar
library-delete-comment-question = Hapus komentar ini?
library-status-comment-added = Komentar ditambahkan
library-status-comment-saved = Komentar disimpan
library-status-comment-deleted = Komentar dihapus

# Library description and custom-field editors. { $field } and { $name } are
# stable keys or raw user content; custom field labels are user content.
library-description-field = { $field ->
    [title] Judul
    [caption] Keterangan
    [creator] Pembuat
   *[copyright] Hak cipta
}
library-description-field-in-text = { $field ->
    [title] judul
    [caption] keterangan
    [creator] pembuat
   *[copyright] hak cipta
}
library-gps-location-in-text = Lokasi GPS
library-custom-field = Bidang kustom
library-custom-field-in-text = “{ $name }”
library-remove-field-hint = Hapus { $field }
library-status-description-changed = { $field-kind ->
    [fixed] { $field ->
        [title] Judul
        [caption] Keterangan
        [creator] Pembuat
        [location] GPS
       *[copyright] Hak cipta
    }
    [custom] { $name }
   *[custom-missing] Bidang kustom
} diubah: { $count ->
    [one] { $count } foto
   *[other] { $count } foto
}
library-remove-field-question = Hapus { $field } dari { $count ->
    [one] { $count } foto
   *[other] { $count } foto
}?
library-replace-field-question = Ganti { $field } dari { $count ->
    [one] { $count } foto
   *[other] { $count } foto
}?
library-description-question-text = Beberapa di antaranya sudah memilikinya.
library-fill-creator-copyright = Isi pembuat dan hak cipta
library-fill-creator-copyright-hint = Gunakan teks dari pengaturan di tempat yang kosong
library-status-creator-copyright-changed = Pembuat dan hak cipta: { $count ->
    [one] { $count } foto
   *[other] { $count } foto
} diubah
library-custom-fields-button = Bidang kustom…
library-custom-fields-hint = Tambahkan bidang untuk informasi lain, seperti klien atau nomor pekerjaan
library-fill-in-menu = Isi ⏷
library-fill-in-hint = Gunakan templat untuk bidang kustom yang belum memiliki nilai
library-status-template-nothing = { $name }: tidak ada yang perlu diisi
library-status-template-changed = { $name }: { $count ->
    [one] { $count } foto
   *[other] { $count } foto
} diubah
library-error-gps-location = Ini bukan lokasi GPS: gunakan derajat seperti 48.505, 2.26
library-different-values = Nilai berbeda
library-location-hint = Seperti 48.505, 2.26
library-error-find-photos-without-metadata = Gagal menemukan foto tanpa metadata: { $technical-details }
library-error-read-photos-metadata = Gagal membaca metadata foto: { $technical-details }
library-template-added-hint = Ditambahkan ke foto impor yang tidak memiliki pembuat atau hak cipta.
library-your-name-hint = Nama Anda
library-copyright-hint = © { "{year}" } Nama Anda
library-year-hint = { "{year}" } adalah tahun saat foto diambil.

# Library photo merging. { $kind } and { $projection } are stable app-side
# keys; file names are raw values.
library-merge-to-hdr = Gabung ke HDR…
library-merge-to-hdr-hint = Membuat satu foto dari foto RAW pemandangan yang sama dengan eksposur berbeda. Foto ini memiliki detail di bagian terang dan gelap, dan dapat diedit seperti foto RAW
library-merge-to-panorama = Gabung ke Panorama…
library-merge-to-panorama-hint = Membuat satu foto lebar dari foto RAW yang tumpang tindih. Foto ini dapat diedit seperti foto RAW
library-status-merge-wait = Tunggu hingga foto lainnya digabung
library-status-merge-select-two = Pilih setidaknya dua foto berbeda
library-merge-title = Gabung { $count ->
    [one] { $count } foto
   *[other] { $count } foto
} ke { $kind ->
    [hdr] HDR
   *[panorama] panorama
}
library-merge-saved-as = Foto disimpan sebagai berkas DNG di samping foto-foto. Foto-foto tetap seperti adanya.
library-merge-problem-raw-only = Hanya foto RAW yang dapat digabung
library-merge-problem-too-many = Pilih paling banyak { $max } foto
library-merge-problem-cameras = Foto-foto berasal dari kamera berbeda
library-status-merging = Menggabungkan foto…
library-status-merging-stopped = Penggabungan dihentikan
library-error-merge = Gagal menggabungkan foto: { $technical-details }
library-merge-progress = Menggabungkan foto
library-hdr-description = Foto baru tampil seperti foto dengan eksposur tengah, tetapi menyimpan detail di bagian terang dan gelap. Di mode Edit, turunkan Eksposur dan naikkan Bayangan untuk menampilkannya.
library-hdr-align = Sejajarkan foto
library-hdr-align-hint = Untuk foto yang diambil tanpa tripod
library-hdr-remove-movement = Hapus gerakan
library-hdr-remove-movement-hint = Hanya menggunakan satu foto tempat sesuatu bergerak, misalnya orang atau daun
library-panorama-description = Foto-foto harus tumpang tindih, sebaiknya sepertiga, dan diambil dari tempat yang sama. Urutannya tidak penting.
library-projection = Proyeksi
library-projection-name = { $projection ->
    [automatic] Otomatis
    [perspective] Perspektif
    [cylinder] Silinder
   *[sphere] Bola
}
library-projection-hint = { $projection ->
    [automatic] Memilih proyeksi berdasarkan seberapa banyak yang ditampilkan foto
    [perspective] Semua garis lurus tetap lurus. Untuk pandangan sempit
    [cylinder] Garis tegak tetap lurus. Untuk pandangan lebar
   *[sphere] Untuk pandangan yang lebar dan tinggi, hingga sekeliling
}
library-panorama-crop = Pangkas tepi kosong
library-panorama-crop-hint = Tepi panorama tidak lurus. Tanpa ini, bagian di sekitarnya hitam
library-status-merged = Digabung ke { $name }{ $not-aligned-kind ->
    [zero] { "" }
   *[nonzero] { ". " }{ $not-aligned ->
        [one] { $not-aligned } foto
       *[other] { $not-aligned } foto
    } tidak dapat disejajarkan
}

# Library missing-file search. Paths and reasons are raw values. { $state } is
# "stopped" or "finished"; the *-kind arguments are "zero" or "nonzero".
library-find-missing-file = Cari berkas hilang…
library-find-missing-file-hint = Pilih tempat berkas sekarang. Foto hilang lain yang dipindahkan dengan cara sama juga ditemukan
library-search-folder-button = Cari folder untuk berkas hilang…
library-search-folder-hint = Mencari semua berkas hilang pustaka di sebuah folder dan subfoldernya, berdasarkan nama dan isi
library-missing-files = Berkas hilang: { $count }
library-missing-files-hint = Berkasnya dipindahkan, diganti nama, atau dihapus, atau disknya tidak terhubung
library-show-only-these = Tampilkan hanya ini
library-status-wait-search-import = Tunggu hingga pencarian atau impor saat ini selesai
library-status-looking-for-missing = Mencari berkas hilang…
library-error-check-files = Gagal memeriksa berkas: { $technical-details }
library-error-no-file-found = Tidak ada berkas ditemukan lagi: { $technical-details }
library-stop-search = Hentikan pencarian
library-progress-of = { $done } dari { $total }
library-status-search-result = { $state ->
    [stopped] Pencarian dihentikan
   *[finished] Pencarian selesai
}: { $found ->
    [one] { $found } foto
   *[other] { $found } foto
} ditemukan lagi{ $companions-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $companions } JPEG dari foto RAW
}{ $missing-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $missing } masih hilang
}{ $failed-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $failed } tidak terbaca
}{ $details-kind ->
    [zero] { "" }
   *[nonzero] { ": " }{ $technical-details }
}
library-find-file-dialog-title = Cari { $name }
library-search-folder-dialog-title = Cari folder untuk berkas hilang

# Library RAW+JPEG pairs.
library-combine-pairs = Satukan RAW dan JPEG
library-combine-pairs-hint = Foto RAW dan JPEG atau HEIC yang dipilih dengan nama sama menjadi satu foto, jika berada di folder sama atau diambil pada waktu sama. Berkas tetap di tempatnya
library-separate-pairs = Pisahkan RAW dan JPEG
library-separate-pairs-hint = JPEG menjadi foto tersendiri, dengan metadata sama tetapi tanpa edit
library-error-find-pairs = Gagal menemukan pasangan RAW dan JPEG: { $technical-details }
library-status-pairs-not-combined-copies = Tidak disatukan, karena JPEG memiliki salinan virtual. Keluarkan dulu
library-status-pairs-none-selected = Tidak ada foto RAW dan JPEG dengan nama sama yang dipilih
library-status-pairs-combined = RAW dan JPEG disatukan: { $count ->
    [one] { $count } foto
   *[other] { $count } foto
}
library-error-combine-pairs = Gagal menyatukan RAW dan JPEG: { $technical-details }
library-pair-question-title = Satukan RAW dan JPEG dari { $count ->
    [one] { $count } foto
   *[other] { $count } foto
}?
library-pair-question-text = Foto RAW dan JPEG memiliki rating, label, tanda, atau teks berbeda, atau JPEG memiliki edit. Mana yang ingin Anda simpan? Kata kunci dan folder keduanya tetap disimpan.
action-combine = Satukan
library-pair-raw-choice = Milik foto RAW
library-pair-raw-hint = Edit foto JPEG dihapus. Ini tidak dapat diurungkan.
library-pair-jpeg-choice = Milik foto JPEG
library-pair-jpeg-hint = Jika memiliki edit, edit tersebut menggantikan edit foto RAW, yang tetap ada di riwayat. Hasilnya dapat tampil berbeda pada foto RAW.
library-error-separate-pairs = Gagal memisahkan RAW dan JPEG: { $technical-details }
library-status-pairs-separated = RAW dan JPEG dipisahkan: { $count ->
    [one] { $count } foto
   *[other] { $count } foto
}{ $failed-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $failed } gagal
}{ $details-kind ->
    [zero] { "" }
   *[nonzero] { ": " }{ $technical-details }
}

# Library similar-photo search and review. { $state } is "stopped", "no-new",
# "none", or "found"; { $choice } is "skip", "replace", or "keep-both"; the
# *-kind and sep-* arguments are stable app-side keys.
library-status-looking-for-similar = Mencari foto serupa…
library-error-find-similar = Gagal menemukan foto serupa: { $technical-details }
library-similar-photos-button = Foto serupa: { $count ->
    [one] { $count } grup
   *[other] { $count } grup
}…
library-show-kept-button = Tampilkan { $count ->
    [one] { $count } foto
   *[other] { $count } foto
} yang disimpan sebelumnya…
library-show-kept-hint = Putuskan lagi tentang foto serupa yang ingin Anda simpan
library-similar-stop-hint = Foto yang sudah dibandingkan tidak dibaca lagi pada pencarian berikutnya
library-similar-progress-hint = Mencari foto serupa
library-status-similar-found = { $state ->
    [stopped] Pencarian foto serupa dihentikan. Berikutnya melanjutkan dari sana
    [no-new] Tidak ada foto serupa baru di antara { $count ->
        [one] { $count } foto
       *[other] { $count } foto
    }
    [none] Tidak ada foto serupa di antara { $count ->
        [one] { $count } foto
       *[other] { $count } foto
    }
   *[found] { $groups ->
        [one] { $groups } grup
       *[other] { $groups } grup
    } foto serupa di antara { $count ->
        [one] { $count } foto
       *[other] { $count } foto
    }
}{ $kept-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $kept } disimpan sebelumnya
}{ $left-out-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $left-out } tidak dapat dibandingkan
}
library-similar-choice-name = { $choice ->
    [skip] Hapus
    [replace] Ganti
   *[keep-both] Simpan keduanya
}
library-similar-choice-description = { $choice ->
    [skip] Simpan hanya foto di kiri
    [replace] Berkas foto kanan, edit foto kiri
   *[keep-both] Keduanya tetap ada, dan tidak ditemukan bersama lagi
}
library-similar-choice-key-hint = { $choice ->
    [skip] Foto di kanan dikeluarkan dari pustaka saat Anda menerapkannya.
    [replace] Foto kiri menyimpan segalanya kecuali berkasnya. Entri di kanan dikeluarkan beserta editnya sendiri. Berkas sebelumnya tetap di disk.
   *[keep-both] Hingga salah satunya mendapat berkas lain.
} Juga tombol { $number }
library-similar-choice-disabled-hint = Berkas RAW dan format lain tidak dapat saling menggantikan, dan demikian juga foto yang terdiri dari berkas RAW dan JPEG
library-similar-kept-before = Disimpan sebelumnya
library-similar-undecided = Belum diputuskan
library-similar-stays = Tetap ada
library-similar-similar = Serupa
library-similar-better-hint = Foto ini tetap ada menggantikan foto di kiri, dan Anda memutuskan foto itu nanti
library-similar-remove-rest = Hapus sisanya
library-similar-remove-rest-hint = Hapus semua foto grup ini yang belum Anda putuskan. Tidak ada yang terjadi sebelum Anda menerapkan pilihan
library-similar-measuring = Membandingkan ketajaman…
library-similar-undecided-count = { $count } belum diputuskan
library-similar-apply = Terapkan pilihan
library-similar-apply-confirm = Terapkan pilihan…
library-similar-apply-disabled-hint = Belum ada pilihan. Foto yang belum diputuskan tetap ada
library-similar-decisions-summary = Hapus: { $removed } · Ganti: { $replaced } · Simpan: { $kept }
library-status-similar-applied = Foto serupa: { $replaced-kind ->
    [zero] { "" }
   *[nonzero] { $replaced } diganti
}{ $removed-kind ->
    [zero] { "" }
   *[nonzero] { $sep-removed ->
        [yes] { ", " }
       *[no] { "" }
    }{ $removed } dihapus
}{ $kept-kind ->
    [zero] { "" }
   *[nonzero] { $sep-kept ->
        [yes] { ", " }
       *[no] { "" }
    }{ $kept } disimpan
}
library-similar-question-text = { $replaced-kind ->
    [zero] { "" }
   *[nonzero] { $replaced ->
        [one] { $replaced } foto
       *[other] { $replaced } foto
    } akan menggunakan berkas lain dan menyimpan editnya.
}{ $removed-kind ->
    [zero] { "" }
   *[nonzero] { $sep-removed ->
        [yes] { " " }
       *[no] { "" }
    }{ $removed ->
        [one] { $removed } foto
       *[other] { $removed } foto
    } akan dihapus, beserta salinan virtual, edit, rating, dan kata kunci.
}{ $kept-kind ->
    [zero] { "" }
   *[nonzero] { $sep-kept ->
        [yes] { " " }
       *[no] { "" }
    }{ $kept ->
        [one] { $kept } foto
       *[other] { $kept } foto
    } akan disimpan, dan tidak ditemukan sebagai serupa lagi.
}
library-similar-close-question = Tutup tanpa menerapkan { $count ->
    [one] { $count } pilihan
   *[other] { $count } pilihan
}?
library-similar-close-text = Semua foto tetap seperti adanya.
action-close = Tutup
library-similar-apply-question = Terapkan { $count ->
    [one] { $count } pilihan
   *[other] { $count } pilihan
}?
action-apply = Terapkan
library-similar-undo-hint = Anda dapat mengurungkannya hingga menutup Lumenark.
library-similar-undo-hover-hint = Anda dapat mengurungkannya hingga menutup Lumenark
library-similar-show-kept-button = Tampilkan { $count } yang disimpan sebelumnya…
library-similar-show-kept-hint = Cari lagi, dengan foto serupa yang ingin Anda simpan
library-similar-keep-files = Simpan berkas yang dihapus di disk
library-similar-trash-files = Pindahkan berkas yang dihapus ke tong sampah
library-similar-trash-warning = ⚠ Asli, sidecar XMP, dan berkas JPEG foto RAW keluar dari foldernya. Ini tidak dapat diurungkan, dan perubahan pustaka sebelumnya juga tidak dapat diurungkan setelahnya
library-status-similar-wait-loaded = Tunggu hingga kedua foto dimuat, lalu coba lagi
library-error-similar-save-edits = Tidak ada yang berubah, karena penyimpanan edit gagal: { $technical-details }
library-similar-all-photos = Semua foto
library-similar-all-photos-hint = Kembali ke semua foto (Esc)
library-similar-group-of = Grup { $group } dari { $groups }, { $count ->
    [one] { $count } foto
   *[other] { $count } foto
}
library-similar-identical = Berkasnya identik
library-similar-look-alike = Tampil serupa. Ini dapat berupa salinan, atau foto lain dari subjek yang sama
library-similar-not-compared = Tidak dibandingkan: { $count ->
    [one] { $count } foto
   *[other] { $count } foto
}
library-similar-missing-files = Berkas yang hilang: { $count }
library-similar-not-read = Tidak terbaca
library-similar-apply-first = Terapkan pilihan Anda terlebih dahulu
library-similar-video = Video

# Library undo and redo. { $step } is the stable LibraryStepKind key; { $verb } and
# { $travel } are the stable keys "undo" or "redo".
library-undo = Urungkan
library-redo = Ulangi
library-undo-hint = { $travel ->
    [undo] Urungkan
   *[redo] Ulangi
}: { $step ->
    [add-to-folder] Menambahkan ke folder
    [remove-from-folder] Mengeluarkan dari folder
    [create-folder] Membuat folder
    [create-smart-folder] Membuat folder cerdas
    [create-project] Membuat proyek
    [project-settings] Pengaturan proyek
    [change-smart-folder] Mengubah folder cerdas
    [move-folder] Memindahkan folder
    [rename-folder] Mengganti nama folder
    [delete-folder] Menghapus folder
    [add-keyword] Menambahkan kata kunci
    [create-keyword] Membuat kata kunci
    [remove-keyword] Mengeluarkan kata kunci
    [rename-keyword] Mengganti nama kata kunci
    [move-keyword] Memindahkan kata kunci
    [merge-keywords] Menggabungkan kata kunci
    [delete-keyword] Menghapus kata kunci
    [custom-field] Bidang kustom
    [metadata-template] Templat metadata
    [remove-from-library] Mengeluarkan dari pustaka
    [resolve-similar] Memutuskan foto serupa
    [rating] Rating
    [label] Label
    [flag] Tanda
    [title] Judul
    [caption] Keterangan
    [creator] Pembuat
    [copyright] Hak cipta
    [location] Lokasi
    [creator-and-copyright] Pembuat dan hak cipta
    [capture-time] Waktu pengambilan
    [capture-time-offset] Offset waktu pengambilan
    [import] Impor
   *[reset-capture-time] Atur ulang waktu pengambilan
}
library-nothing-to-undo = { $travel ->
    [undo] Tidak ada yang diurungkan
   *[redo] Tidak ada yang diulangi
}
library-status-nothing-to-travel = { $travel ->
    [undo] Tidak ada yang diurungkan di pustaka
   *[redo] Tidak ada yang diulangi di pustaka
}
library-status-travel = { $verb ->
    [undo] Diurungkan
   *[redo] Diulangi
}: { $step ->
    [add-to-folder] Menambahkan ke folder
    [remove-from-folder] Mengeluarkan dari folder
    [create-folder] Membuat folder
    [create-smart-folder] Membuat folder cerdas
    [create-project] Membuat proyek
    [project-settings] Pengaturan proyek
    [change-smart-folder] Mengubah folder cerdas
    [move-folder] Memindahkan folder
    [rename-folder] Mengganti nama folder
    [delete-folder] Menghapus folder
    [add-keyword] Menambahkan kata kunci
    [create-keyword] Membuat kata kunci
    [remove-keyword] Mengeluarkan kata kunci
    [rename-keyword] Mengganti nama kata kunci
    [move-keyword] Memindahkan kata kunci
    [merge-keywords] Menggabungkan kata kunci
    [delete-keyword] Menghapus kata kunci
    [custom-field] Bidang kustom
    [metadata-template] Templat metadata
    [remove-from-library] Mengeluarkan dari pustaka
    [resolve-similar] Memutuskan foto serupa
    [rating] Rating
    [label] Label
    [flag] Tanda
    [title] Judul
    [caption] Keterangan
    [creator] Pembuat
    [copyright] Hak cipta
    [location] Lokasi
    [creator-and-copyright] Pembuat dan hak cipta
    [capture-time] Waktu pengambilan
    [capture-time-offset] Offset waktu pengambilan
    [import] Impor
   *[reset-capture-time] Atur ulang waktu pengambilan
}{ $count-kind ->
    [nodes] { "" }
    [nothing] { ", " }tidak ada lagi yang dapat diubah
   *[count] { ", " }{ $count ->
        [one] { $count } foto
       *[other] { $count } foto
    }
}

# Library removal and trash. Paths and reasons are raw values. { $note-kind } is
# "zero", "told", or "told-and-deleted".
library-undo-import-question = Urungkan impor dari { $count ->
    [one] { $count } foto
   *[other] { $count } foto
}?
library-undo-import-text = Foto dikeluarkan dari pustaka, beserta semua yang Anda ubah sejak impor. Berkasnya tetap di disk, dan foto yang sudah ada di pustaka sebelumnya tetap seperti adanya. Ulangi mengembalikan segalanya, hingga Anda mengubah hal lain di pustaka atau menutup Lumenark.{ $note-kind ->
    [zero] { "" }
    [told] { " " }Orang lain dengan proyek bersama diberi tahu, dan berkasnya juga tetap ada.
   *[told-and-deleted] { " " }Orang lain dengan proyek bersama diberi tahu, dan berkas yang mereka terima masuk ke tong sampah mereka.
}
library-undo-import-confirm = Urungkan impor
library-undo-import-decline = Simpan foto
library-remove-question = Keluarkan { $count ->
    [one] { $count } foto
   *[other] { $count } foto
} dari pustaka?
library-remove-text = Edit, rating, dan kata kuncinya dihapus. Anda dapat mengurungkannya hingga menutup Lumenark. Berkas tetap di disk. Untuk menyembunyikan foto hanya di sini, keluarkan dari folder.{ $note-kind ->
    [zero] { "" }
    [told] { " " }Orang lain dengan proyek bersama diberi tahu, dan berkasnya juga tetap ada.
   *[told-and-deleted] { " " }Orang lain dengan proyek bersama diberi tahu, dan berkas yang mereka terima masuk ke tong sampah mereka.
}
library-remove-confirm = Keluarkan dari pustaka
library-status-removed-from-library = Dikeluarkan { $count ->
    [one] { $count } foto
   *[other] { $count } foto
} dari pustaka
library-error-save-edits = Gagal menyimpan edit: { $technical-details }
library-trash-question = Pindahkan { $count ->
    [one] { $count } foto
   *[other] { $count } foto
} ke tong sampah?
library-trash-text = Foto asli, sidecar XMP yang ada (kedua konvensi penamaan), dan pendamping RAW+JPEG beserta sidecarnya dipindahkan ke tong sampah OS, tidak dihapus permanen. Setelah semua berkas foto berhasil dipindahkan, entri katalognya, edit, rating, dan kata kunci dihapus. Berkas asli bersama dengan salinan virtual yang tidak dipilih dilewati. Jika impor, folder pantauan, ekspor, penulisan sidecar, atau pemuatan foto sedang aktif, Lumenark meminta Anda menunggu dan mencoba lagi. Lumenark tidak dapat mengurungkan tindakan ini dan mengosongkan riwayat urung/ulangi pustaka. Jika sebuah berkas gagal, berkas sebelumnya mungkin sudah ada di tong sampah; laporan mencantumkannya. Pulihkan melalui OS dan impor ulang{ $note-kind ->
    [zero] { "" }
    [told] { " " }Orang lain dengan proyek bersama diberi tahu, dan berkasnya juga tetap ada.
   *[told-and-deleted] { " " }Orang lain dengan proyek bersama diberi tahu, dan berkas yang mereka terima masuk ke tong sampah mereka.
}
action-move-to-trash = Pindahkan ke tong sampah
library-trash-warning = ⚠ Berkas keluar dari folder saat ini. Ini terpisah dari penghapusan hanya dari katalog
library-error-trash-save-edits = Berkas tidak dipindahkan karena penyimpanan edit gagal: { $technical-details }
library-error-files-not-moved-busy = Berkas tidak dipindahkan: Tunggu impor, folder pantauan, ekspor, penulisan sidecar, dan pemuatan foto selesai, lalu coba lagi
library-status-trash = { $removed-kind ->
    [zero] Tidak ada foto dikeluarkan dari pustaka
   *[nonzero] { $removed ->
        [one] { $removed } foto
       *[other] { $removed } foto
    } dipindahkan ke tong sampah
}{ $failed-kind ->
    [zero] { " (" }{ $files } berkas{ ")" }
   *[nonzero] { "; " }{ $failed ->
        [one] { $failed } foto
       *[other] { $failed } foto
    } gagal
}{ $details-kind ->
    [zero] { "" }
   *[nonzero] { ": " }{ $problem-kind ->
        [refresh-failed] Berkas dipindahkan, tetapi penyegaran pustaka gagal: { $technical-details }
        [recheck-photo-failed] Tidak dapat memeriksa ulang foto sebelum diproses: { $technical-details }
        [changed-before-processing] Katalog atau berkas berubah sebelum diproses. Entri tetap disimpan; coba lagi tindakan tong sampah
        [catalog-changed-during-move] Katalog berubah saat berkas dipindahkan. Entri tetap disimpan; tidak ada berkas lain yang dipindahkan
        [recheck-catalog-failed] Tidak dapat memeriksa ulang katalog saat berkas dipindahkan: { $technical-details }. Entri tetap disimpan; tidak ada berkas lain yang dipindahkan
        [move-failed] Tidak dapat memindahkan { $problem-path } ke tong sampah: { $technical-details }
        [catalog-changed-retry] Katalog berubah saat berkas dipindahkan. Entri tetap disimpan; coba lagi tindakan tong sampah
        [catalog-remove-failed] Berkas dipindahkan ke tong sampah, tetapi penghapusan entri katalog gagal: { $technical-details }
        [same-file-as-companion] Berkas asli dan pendampingnya adalah berkas yang sama
        [compare-companion-failed] Tidak dapat membandingkan berkas asli dan pendampingnya: { $technical-details }
        [inspect-sidecars-failed] Tidak dapat memeriksa sidecar untuk { $problem-path }: { $technical-details }
        [sidecar-cataloged-as-photo] Sidecar { $problem-path } juga tercatat sebagai foto { $problem-other }
        [check-sidecar-cataloged-failed] Tidak dapat memeriksa apakah sidecar { $problem-path } tercatat: { $technical-details }
        [check-sidecar-ownership-failed] Tidak dapat memeriksa kepemilikan sidecar untuk { $problem-path }: { $technical-details }
        [sidecar-shared] Sidecar { $problem-path } juga digunakan oleh { $problem-other }; pilih setiap foto yang menggunakannya
        [file-shared] { $problem-path } juga digunakan oleh { $problem-other } (ID katalog { $problem-catalog-id }). Pilih setiap salinan virtual dan referensi sebelum memindahkannya ke tong sampah
        [not-regular-file] { $problem-path } bukan berkas biasa
        [file-missing] { $problem-path } hilang
        [file-inaccessible] { $problem-path } tidak dapat diakses: { $technical-details }
        [check-shared-failed] Tidak dapat memeriksa apakah { $problem-path } digunakan bersama: { $technical-details }
        [duplicate-path-in-plan] { $problem-path } memiliki lebih dari satu jalur dalam rencana hapus; tidak ada berkas yang dipindahkan untuk unit terkait
        [same-file-check-failed] Tidak dapat memeriksa apakah { $problem-path } dan { $problem-other } adalah berkas yang sama: { $technical-details }; tidak ada berkas yang dipindahkan untuk unit terkait
       *[raw] { $technical-details }
    }
}
library-trash-report-title = ⚠ Tindakan tong sampah perlu perhatian
library-trash-report-text = Foto yang gagal tetap di pustaka. Berkas yang sudah dipindahkan ada di tong sampah OS dan tidak dapat dikembalikan oleh Lumenark
library-trash-failure = { $path }{ "\u000A" }Detail teknis: { $problem-kind ->
    [refresh-failed] Berkas dipindahkan, tetapi penyegaran pustaka gagal: { $technical-details }
    [recheck-photo-failed] Tidak dapat memeriksa ulang foto sebelum diproses: { $technical-details }
    [changed-before-processing] Katalog atau berkas berubah sebelum diproses. Entri tetap disimpan; coba lagi tindakan tong sampah
    [catalog-changed-during-move] Katalog berubah saat berkas dipindahkan. Entri tetap disimpan; tidak ada berkas lain yang dipindahkan
    [recheck-catalog-failed] Tidak dapat memeriksa ulang katalog saat berkas dipindahkan: { $technical-details }. Entri tetap disimpan; tidak ada berkas lain yang dipindahkan
    [move-failed] Tidak dapat memindahkan { $problem-path } ke tong sampah: { $technical-details }
    [catalog-changed-retry] Katalog berubah saat berkas dipindahkan. Entri tetap disimpan; coba lagi tindakan tong sampah
    [catalog-remove-failed] Berkas dipindahkan ke tong sampah, tetapi penghapusan entri katalog gagal: { $technical-details }
    [same-file-as-companion] Berkas asli dan pendampingnya adalah berkas yang sama
    [compare-companion-failed] Tidak dapat membandingkan berkas asli dan pendampingnya: { $technical-details }
    [inspect-sidecars-failed] Tidak dapat memeriksa sidecar untuk { $problem-path }: { $technical-details }
    [sidecar-cataloged-as-photo] Sidecar { $problem-path } juga tercatat sebagai foto { $problem-other }
    [check-sidecar-cataloged-failed] Tidak dapat memeriksa apakah sidecar { $problem-path } tercatat: { $technical-details }
    [check-sidecar-ownership-failed] Tidak dapat memeriksa kepemilikan sidecar untuk { $problem-path }: { $technical-details }
    [sidecar-shared] Sidecar { $problem-path } juga digunakan oleh { $problem-other }; pilih setiap foto yang menggunakannya
    [file-shared] { $problem-path } juga digunakan oleh { $problem-other } (ID katalog { $problem-catalog-id }). Pilih setiap salinan virtual dan referensi sebelum memindahkannya ke tong sampah
    [not-regular-file] { $problem-path } bukan berkas biasa
    [file-missing] { $problem-path } hilang
    [file-inaccessible] { $problem-path } tidak dapat diakses: { $technical-details }
    [check-shared-failed] Tidak dapat memeriksa apakah { $problem-path } digunakan bersama: { $technical-details }
    [duplicate-path-in-plan] { $problem-path } memiliki lebih dari satu jalur dalam rencana hapus; tidak ada berkas yang dipindahkan untuk unit terkait
    [same-file-check-failed] Tidak dapat memeriksa apakah { $problem-path } dan { $problem-other } adalah berkas yang sama: { $technical-details }; tidak ada berkas yang dipindahkan untuk unit terkait
   *[raw] { $technical-details }
}{ $moved-kind ->
    [zero] { "" }
   *[nonzero] { "\u000A" }Sudah dipindahkan ke tong sampah:{ $moved }
}
library-trash-see-report = Lihat laporan
# problem-kind is a stable TrashProblem key; problem-path, problem-other, and
# problem-catalog-id are raw payloads; technical-details is the raw OS or
# service diagnostic. The "Technical details: " prefix matches the previous
# TechnicalDetails wrapper used at the refresh-error display site.
trash-problem-text = Detail teknis: { $problem-kind ->
    [refresh-failed] Berkas dipindahkan, tetapi penyegaran pustaka gagal: { $technical-details }
    [recheck-photo-failed] Tidak dapat memeriksa ulang foto sebelum diproses: { $technical-details }
    [changed-before-processing] Katalog atau berkas berubah sebelum diproses. Entri tetap disimpan; coba lagi tindakan tong sampah
    [catalog-changed-during-move] Katalog berubah saat berkas dipindahkan. Entri tetap disimpan; tidak ada berkas lain yang dipindahkan
    [recheck-catalog-failed] Tidak dapat memeriksa ulang katalog saat berkas dipindahkan: { $technical-details }. Entri tetap disimpan; tidak ada berkas lain yang dipindahkan
    [move-failed] Tidak dapat memindahkan { $problem-path } ke tong sampah: { $technical-details }
    [catalog-changed-retry] Katalog berubah saat berkas dipindahkan. Entri tetap disimpan; coba lagi tindakan tong sampah
    [catalog-remove-failed] Berkas dipindahkan ke tong sampah, tetapi penghapusan entri katalog gagal: { $technical-details }
    [same-file-as-companion] Berkas asli dan pendampingnya adalah berkas yang sama
    [compare-companion-failed] Tidak dapat membandingkan berkas asli dan pendampingnya: { $technical-details }
    [inspect-sidecars-failed] Tidak dapat memeriksa sidecar untuk { $problem-path }: { $technical-details }
    [sidecar-cataloged-as-photo] Sidecar { $problem-path } juga tercatat sebagai foto { $problem-other }
    [check-sidecar-cataloged-failed] Tidak dapat memeriksa apakah sidecar { $problem-path } tercatat: { $technical-details }
    [check-sidecar-ownership-failed] Tidak dapat memeriksa kepemilikan sidecar untuk { $problem-path }: { $technical-details }
    [sidecar-shared] Sidecar { $problem-path } juga digunakan oleh { $problem-other }; pilih setiap foto yang menggunakannya
    [file-shared] { $problem-path } juga digunakan oleh { $problem-other } (ID katalog { $problem-catalog-id }). Pilih setiap salinan virtual dan referensi sebelum memindahkannya ke tong sampah
    [not-regular-file] { $problem-path } bukan berkas biasa
    [file-missing] { $problem-path } hilang
    [file-inaccessible] { $problem-path } tidak dapat diakses: { $technical-details }
    [check-shared-failed] Tidak dapat memeriksa apakah { $problem-path } digunakan bersama: { $technical-details }
    [duplicate-path-in-plan] { $problem-path } memiliki lebih dari satu jalur dalam rencana hapus; tidak ada berkas yang dipindahkan untuk unit terkait
    [same-file-check-failed] Tidak dapat memeriksa apakah { $problem-path } dan { $problem-other } adalah berkas yang sama: { $technical-details }; tidak ada berkas yang dipindahkan untuk unit terkait
   *[raw] { $technical-details }
}

# Library sidecar writing and re-import. Paths, property names, values, and
# reasons are raw. The *-kind arguments are "zero" or "nonzero".
library-save-sidecars = Simpan edit dan metadata ke sidecar
library-save-sidecars-hint = Membuat atau memperbarui berkas XMP di samping setiap foto. Aplikasi lain dapat membaca rating, kata kunci, judul, dan lainnya darinya. Edit disertakan, tetapi hanya Lumenark yang memahaminya
library-reimport-sidecars = Impor ulang metadata dari sidecar…
library-error-find-sidecar-changes = Gagal menemukan perubahan untuk sidecar: { $technical-details }
library-error-write-sidecars = Gagal menulis sidecar: { $technical-details }
library-status-sidecars-not-written = { $count ->
    [one] { $count } sidecar tidak ditulis, lihat pengaturan
   *[other] { $count } sidecar tidak ditulis, lihat pengaturan
}{ $details-kind ->
    [zero] { "" }
   *[nonzero] { ": " }{ $technical-details }
}
library-status-sidecars-unread = { $count ->
    [one] { $count } sidecar dengan metadata lain tidak ditimpa, lihat pengaturan
   *[other] { $count } sidecar dengan metadata lain tidak ditimpa, lihat pengaturan
}
library-error-sidecars-save-edits = Sidecar tidak disimpan, karena penyimpanan edit gagal: { $technical-details }
library-status-saving-sidecars = Menyimpan sidecar…
library-error-save-sidecars = Gagal menyimpan sidecar: { $technical-details }
library-status-sidecars-saved = Sidecar: { $saved } disimpan{ $empty-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $empty } tanpa apa pun untuk disimpan
}{ $copies-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $copies } tidak disimpan, karena salinan virtual tidak memiliki sidecar
}{ $unread-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $unread } dengan metadata lain tidak ditimpa
}{ $failed-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $failed } gagal
}{ $details-kind ->
    [zero] { "" }
   *[nonzero] { ": " }{ $technical-details }
}
library-overwrite-question = Timpa sidecar dari { $count ->
    [one] { $count } foto
   *[other] { $count } foto
}?
library-overwrite-text = Berkas ini berisi rating, kata kunci, judul, atau edit yang tidak ada di pustaka. Nilai standar tersebut dapat hilang jika Anda menimpa berkas. Untuk menyimpannya, batalkan dan impor ulang metadata terlebih dahulu. Edit aplikasi lain tetap ada di berkas. Komentar yang tidak dikenal atau lebih baru tetap menghalangi penimpaan; impor ulang secara eksplisit agar utas dapat digabung.
action-overwrite = Timpa
library-error-overwrite-sidecars = Gagal menimpa sidecar: { $technical-details }
library-overwrite-sidecars-question = Timpa sidecar?
library-overwrite-sidecars-text = Rating, kata kunci, judul, dan nilai standar lain yang hanya ada di berkas ini dapat hilang. Edit aplikasi lain tetap ada di berkas. Komentar yang tidak dikenal atau lebih baru tetap menghalangi penimpaan dan memerlukan impor ulang eksplisit agar utas dapat digabung.
library-reimport-question = Impor ulang metadata dari sidecar?
library-reimport-text = Metadata standar di pustaka, seperti rating dan kata kunci, digantikan dengan yang ada di sidecar XMP. Ini tidak dapat diurungkan. Edit digantikan hanya jika Lumenark yang menulisnya, dan tetap ada di riwayat. Komentar digabung berdasarkan ID dan revisi stabil, bukan digantikan; amplop komentar yang tidak terbaca dilaporkan dan tidak diimpor sebagian.
action-reimport = Impor ulang
library-reimport-preview-question = Impor ulang { $count ->
    [one] { $count } foto
   *[other] { $count } foto
}?
library-reimport-preview-text = Metadata standar dan kustom digantikan oleh impor ulang ini. Komentar digabung berdasarkan ID dan revisi stabil, sehingga entri unik di salah satu sisi tetap ada; amplop yang tidak terbaca dilaporkan tanpa mengimpor entri sebagian. Tinjau pemetaan edit asing dan semua masalah kompatibilitas. Pemetaan asing yang dikonfirmasi hanya mengubah kontrol global yang bersangkutan; edit yang tidak terkait dan XMP asing tetap dipertahankan.
library-error-preview-reimport = Gagal mempratinjau impor ulang: { $technical-details }
library-error-reimport = Gagal mengimpor ulang metadata: { $technical-details }
library-status-reimport = Metadata: { $replaced } diimpor ulang{ $without-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $without } tanpa sidecar
}{ $orphaned-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $orphaned } tanpa edit, yang milik salinan yang dihapus
}{ $developed-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $developed } pemetaan edit asing
}{ $comments-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $comments } dengan komentar tidak diimpor
}{ $failed-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $failed } gagal
}{ $details-kind ->
    [zero] { "" }
   *[nonzero] { ": " }{ $technical-details }
}
library-sidecar-native-graph = Graf native Lumenark lebih diutamakan daripada pengaturan asing.
library-sidecar-custom-metadata = Metadata kustom
library-sidecar-custom-metadata-issue = { $field }: { $kind ->
    [invalid-envelope] Amplop metadata kustom tidak valid
    [unsupported-version] Versi metadata kustom tidak didukung
    [invalid-definition] Definisi bidang kustom tidak valid
    [unsupported-definition] Definisi bidang kustom tidak didukung
    [definition-conflict] Definisi bidang kustom bertentangan
    [duplicate-field] Bidang kustom duplikat
   *[invalid-value] Nilai bidang kustom tidak valid
}
library-sidecar-comments-not-imported = Komentar tidak diimpor: { $reason }
library-sidecar-assumed-process = diasumsikan Process 2012
library-sidecar-unknown-process = tidak diketahui
library-sidecar-mapping-summary = { $source } — pemetaan v{ $mapping-version }, proses { $process }. Pemetaan parameter bukan jaminan identitas piksel.
library-sidecar-not-read = Sidecar tidak terbaca
library-sidecar-settings-text = Tulis sidecar XMP di samping foto
library-sidecar-settings-hint = Aplikasi lain dapat membaca rating, kata kunci, judul, dan lainnya darinya. Edit disertakan, tetapi hanya Lumenark yang memahaminya. Ini juga membuat berkas untuk foto yang sudah ada di pustaka.
library-sidecar-naming = Nama berkas baru
library-sidecar-naming-with-extension = photo.cr3.xmp (darktable, digiKam)
library-sidecar-naming-without-extension = photo.xmp (Lightroom, Capture One)
library-sidecar-writing = Menulis sidecar…
library-sidecar-missing-photos = { $count ->
    [one] { $count } foto tidak ditemukan. Hubungkan drive-nya untuk menulis sidecar.
   *[other] { $count } foto tidak ditemukan. Hubungkan drive-nya untuk menulis sidecar.
}
library-sidecar-not-written = Tidak ditulis
library-sidecar-unread-title = Berisi metadata yang tidak ada di pustaka
library-sidecar-unread-hint = Untuk menyimpannya, pilih foto di pustaka dan impor ulang metadatanya.
action-try-again = Coba lagi
library-sidecar-overwrite = Timpa…

# Library gallery feedback. Author and gallery names are user content.
library-feedback-new = Umpan balik baru dari galeri: { $count ->
    [one] { $count } foto
   *[other] { $count } foto
}
library-error-feedback-ask = Gagal meminta umpan balik galeri: { $technical-details }
library-error-feedback-store = Gagal menyimpan perubahan: { $technical-details }
library-status-feedback-hidden = Pengunjung tidak lagi melihatnya
library-status-feedback-shown = Pengunjung melihatnya lagi
library-error-feedback-change-visible = Gagal mengubah yang dilihat pengunjung: { $technical-details }
library-error-feedback-change-visible-not-found = Gagal mengubah yang dilihat pengunjung: Hub tidak dapat melakukan ini: Hub tidak mengenalinya
library-status-feedback-one-new = Satu komentar atau rating baru di galeri Anda
library-status-feedback-new = { $count } komentar atau rating baru di galeri Anda
library-error-feedback-store-gallery = Gagal menyimpan umpan balik galeri: { $technical-details }
library-error-feedback-read = Gagal membaca umpan balik galeri: { $technical-details }
library-error-feedback-store-seen = Gagal menyimpan yang telah Anda lihat: { $technical-details }
library-status-feedback-busy = Lumenark sedang meminta Hub. Coba lagi sebentar lagi
library-status-feedback-connect-hub = Hubungkan ke Hub terlebih dahulu, di Pengaturan pada halaman Kolaborasi
library-feedback-from-galleries = Dari galeri
library-feedback-average = ★ { $average } dari { $count } pengunjung
action-use = Gunakan
library-feedback-use-hint = Beri foto yang sama sendiri
library-feedback-used-hint = Foto memiliki yang sama dari Anda
library-feedback-visitor = Pengunjung
library-feedback-author-hint = “{ $author }”, pengunjung galeri “{ $gallery }”, { $time }
library-feedback-new-badge = Baru
library-feedback-gallery = Galeri “{ $gallery }”
library-feedback-hidden = Tersembunyi
action-show-again = Tampilkan lagi
library-feedback-show-again-hint = Semua pengunjung galeri melihatnya lagi
action-hide = Sembunyikan
library-feedback-hide-hint = Tidak ada pengunjung galeri yang melihatnya lagi

# Library shared projects. Project, member, and author names are user content;
# { $problem } and { $reason } are raw service diagnostics. { $rights } is a
# stable app-side key; the *-kind arguments are stable app-side keys.
library-status-shared-no-access = Anda tidak lagi memiliki akses ke “{ $name }”. Proyek tetap di komputer ini hingga Anda menghapusnya
library-status-received-changes = Perubahan diterima dari { $count ->
    [one] { $count } foto
   *[other] { $count } foto
} di “{ $name }”
library-status-removed-for-everyone = Seseorang menghapus { $count ->
    [one] { $count } foto
   *[other] { $count } foto
} untuk semua orang. Berkasnya ada di tong sampah
library-error-read-shared-projects = Gagal membaca proyek bersama: { $technical-details }
library-error-shared-not-synced = Proyek bersama tidak disinkronkan: { $technical-details }
library-shared-removed-by = { $by } menghapus foto ini dari proyek bersama
library-shared-removed-note = Foto masih ada di komputer ini. Yang Anda lakukan padanya tidak dikirim ke orang lain.
library-shared-removed-hint = Edit, rating, dan deskripsi bersama-nya diatur ulang
library-shared-bring-back = Kembalikan edit
library-shared-remove-here = Keluarkan di sini juga…
library-shared-newer-edits = Seseorang mengedit foto ini dengan versi Lumenark yang lebih baru. Perbarui Lumenark untuk melihatnya. Hingga saat itu, edit Anda tetap di komputer ini.
library-error-bring-edits-back = Gagal mengembalikan edit: { $technical-details }
library-status-edits-back = Edit kembali. Anda dapat mengurungkannya di riwayat
library-shared-limits-view = Anda hanya dapat melihat foto proyek bersama ini. Untuk mengeditnya, buat salinan virtual, yang tidak dilihat orang lain, atau minta izin kepada pemilik proyek.
library-shared-limits-comment = Anda dapat mengomentari foto proyek bersama ini, dan memberi rating. Untuk mengeditnya, buat salinan virtual, yang tidak dilihat orang lain, atau minta izin kepada pemilik proyek.
library-note-for-others-delete =  Orang lain dengan proyek bersama diberi tahu, dan berkas yang mereka terima masuk ke tong sampah mereka.
library-note-for-others-keep =  Orang lain dengan proyek bersama diberi tahu, dan berkasnya juga tetap ada.
library-error-retry-sync = Gagal mencoba lagi: { $technical-details }
library-sign-synced = Dibagikan, tersinkronkan
library-sign-busy = Dibagikan, menyinkronkan
library-sign-off = Dibagikan, offline
library-sign-attention = Dibagikan, perlu perhatian
library-sign-ended = Anda tidak lagi memiliki akses ke proyek ini. Proyek tetap di komputer ini hingga Anda menghapusnya
library-sign-conflict-one = Anda dan orang lain mengubah nilai yang sama. Klik untuk memutuskan
library-sign-conflicts = Anda dan orang lain mengubah { $count } nilai yang sama. Klik untuk memutuskan
library-sign-refused = { $count ->
    [one] Hub tidak menerima satu perubahan
   *[other] Hub tidak menerima { $count } perubahan
}
library-sign-too-new = Seseorang mengedit foto dengan versi Lumenark yang lebih baru. Perbarui untuk melihatnya
library-sign-hub-off = Lumenark Hub nonaktif, atau proyek ini ada di Hub lain{ $waiting-kind ->
    [zero] { "" }
    [one] { ". Satu foto atau folder menunggu untuk dikirim" }
   *[many] { ". " }{ $waiting } foto atau folder menunggu untuk dikirim
}
library-sign-problem = { $problem }{ $waiting-kind ->
    [zero] { "" }
    [one] { ". Satu foto atau folder menunggu untuk dikirim" }
   *[many] { ". " }{ $waiting } foto atau folder menunggu untuk dikirim
}
library-sign-trash-problem = Seseorang menghapus foto untuk semua orang, tetapi { $problem-kind ->
    [refresh-failed] Berkas dipindahkan, tetapi penyegaran pustaka gagal: { $technical-details }
    [recheck-photo-failed] Tidak dapat memeriksa ulang foto sebelum diproses: { $technical-details }
    [changed-before-processing] Katalog atau berkas berubah sebelum diproses. Entri tetap disimpan; coba lagi tindakan tong sampah
    [catalog-changed-during-move] Katalog berubah saat berkas dipindahkan. Entri tetap disimpan; tidak ada berkas lain yang dipindahkan
    [recheck-catalog-failed] Tidak dapat memeriksa ulang katalog saat berkas dipindahkan: { $technical-details }. Entri tetap disimpan; tidak ada berkas lain yang dipindahkan
    [move-failed] Tidak dapat memindahkan { $problem-path } ke tong sampah: { $technical-details }
    [catalog-changed-retry] Katalog berubah saat berkas dipindahkan. Entri tetap disimpan; coba lagi tindakan tong sampah
    [catalog-remove-failed] Berkas dipindahkan ke tong sampah, tetapi penghapusan entri katalog gagal: { $technical-details }
    [same-file-as-companion] Berkas asli dan pendampingnya adalah berkas yang sama
    [compare-companion-failed] Tidak dapat membandingkan berkas asli dan pendampingnya: { $technical-details }
    [inspect-sidecars-failed] Tidak dapat memeriksa sidecar untuk { $problem-path }: { $technical-details }
    [sidecar-cataloged-as-photo] Sidecar { $problem-path } juga tercatat sebagai foto { $problem-other }
    [check-sidecar-cataloged-failed] Tidak dapat memeriksa apakah sidecar { $problem-path } tercatat: { $technical-details }
    [check-sidecar-ownership-failed] Tidak dapat memeriksa kepemilikan sidecar untuk { $problem-path }: { $technical-details }
    [sidecar-shared] Sidecar { $problem-path } juga digunakan oleh { $problem-other }; pilih setiap foto yang menggunakannya
    [file-shared] { $problem-path } juga digunakan oleh { $problem-other } (ID katalog { $problem-catalog-id }). Pilih setiap salinan virtual dan referensi sebelum memindahkannya ke tong sampah
    [not-regular-file] { $problem-path } bukan berkas biasa
    [file-missing] { $problem-path } hilang
    [file-inaccessible] { $problem-path } tidak dapat diakses: { $technical-details }
    [check-shared-failed] Tidak dapat memeriksa apakah { $problem-path } digunakan bersama: { $technical-details }
    [duplicate-path-in-plan] { $problem-path } memiliki lebih dari satu jalur dalam rencana hapus; tidak ada berkas yang dipindahkan untuk unit terkait
    [same-file-check-failed] Tidak dapat memeriksa apakah { $problem-path } dan { $problem-other } adalah berkas yang sama: { $technical-details }; tidak ada berkas yang dipindahkan untuk unit terkait
   *[raw] { $technical-details }
}
library-sign-waiting-files = Dibagikan. Menunggu berkas dari { $count ->
    [one] { $count } foto
   *[other] { $count } foto
} di komputer lain
library-sign-synced-time = Dibagikan. Semuanya tersinkronkan{ $time-kind ->
    [zero] { "" }
   *[nonzero] { ", terakhir pada " }{ $time }
}
library-sign-syncing = Dibagikan. Menyinkronkan{ $waiting-kind ->
    [zero] { "" }
    [one] { ". Satu foto atau folder menunggu untuk dikirim" }
   *[many] { ". " }{ $waiting } foto atau folder menunggu untuk dikirim
}

# Library awaited-photo previews.
library-awaited-video-short = Tidak ada di komputer ini
library-awaited-video-long = Video ini ada di komputer lain. Hanya pratinjau foto yang dibagikan di proyek ini
library-awaited-no-file-short = Berkas belum ada di sini
library-awaited-no-file-long = Berkas ada di komputer lain. Berkas tiba saat Lumenark terbuka di sana
library-awaited-outdated-short = Menunggu pratinjau baru
library-awaited-outdated-long = Seseorang mengedit foto ini setelah pratinjau dibuat. Pratinjau baru tiba saat Lumenark terbuka di komputer dengan berkas asli
library-awaited-preview-short = Pratinjau
library-awaited-preview-original-long = Berkas asli sedang dalam perjalanan. Anda dapat mengedit foto saat berkas sudah ada di sini
library-awaited-preview-only-long = Hanya pratinjau yang dibagikan di proyek ini. Anda dapat memberi rating dan mendeskripsikan foto, tetapi tidak mengeditnya

# Library shared-projects window. { $rights } and { $field } are stable
# app-side keys.
library-rights-name = { $rights ->
    [owner] Milik Anda
    [edit] Anda dapat mengedit
    [comment-and-rate] Anda dapat mengomentari dan memberi rating
   *[view] Anda dapat melihat
}
library-connect-hub = Hubungkan ke Hub terlebih dahulu, di Pengaturan pada halaman Kolaborasi
library-connect-hub-page = Hubungkan ke Hub terlebih dahulu, di Pengaturan pada halaman Kolaborasi.
library-shared-projects-title = Proyek bersama
library-shared-on-this-computer = Di komputer ini
library-shared-none-can-share = Tidak ada. Untuk membagikan proyek, pilih “Bagikan…” di menunya.
library-shared-none-cannot-share = Tidak ada. Untuk ikut serta dalam proyek, masukkan kode undangan.
library-waiting-for-hub = Menunggu Hub…
library-shared-too-large = { $count ->
    [one] { $count } foto
   *[other] { $count } foto
} tidak dapat dikirim, karena Hub tidak menerima berkas sebesar ini
library-shared-show-photos = Tampilkan foto
library-shared-decide = Putuskan…
library-shared-delete-received = Hapus berkas yang diterima…
library-shared-keep-normal = Simpan sebagai proyek biasa…
library-shared-keep-only-here = Simpan hanya di sini
library-shared-keep-only-here-hint = Jangan kirim perubahan yang tidak diterima Hub. Orang lain tidak melihatnya
library-shared-only-in-hub = Hanya di Hub
library-shared-none-other = Tidak ada. Proyek yang Anda bagikan atau ikuti di komputer lain muncul di sini.
library-shared-add-to-computer = Tambahkan ke komputer ini
library-shared-join-with-code = Gabung dengan kode
library-shared-code-hint = Kode undangan
library-shared-join = Gabung
library-share-question = Bagikan “{ $name }”?
library-share-question-text = { $count ->
    [one] { $count } foto
   *[other] { $count } foto
} beserta edit, rating, kata kunci, deskripsi, lokasi, dan komentarnya dikirim ke { $server }, dan perubahan berikutnya juga. Siapa pun yang menjalankan Hub ini dapat melihatnya.
library-share-send-originals = Kirim berkas asli
library-share-originals-hint = Orang lain dapat mengedit foto, dan melihat semua edit segera.
library-share-previews-hint = Orang lain hanya mendapat gambar lebih kecil, yang dapat diberi rating dan dideskripsikan.
library-share-files-hint = Berkas dikirim saat Lumenark terbuka di komputer ini.
action-share = Bagikan
library-stop-sharing-question = Berhenti berbagi?
library-stop-sharing-text = Proyek menjadi proyek biasa di komputer ini, dengan semua foto dan edit. Perubahan yang belum dikirim tetap hanya di sini.{ $without-kind ->
    [zero] { "" }
   *[nonzero] { "\u000A\u000A" }Berkas asli dari { $without ->
        [one] { $without } foto
       *[other] { $without } foto
    } tidak ada di komputer ini. Berkas tidak akan tiba lagi, dan tidak ada pratinjaunya setelah ini.
}
library-stop-sharing-accept = Berhenti berbagi
library-stop-for-everybody = Untuk semua orang
library-stop-for-everybody-hint = Orang lain menyimpan yang mereka miliki, tetapi tidak mendapat perubahan lagi.
library-leave-question = Keluar dari proyek?
library-leave-text = Anda tidak mendapat perubahan lagi, di komputer mana pun. Pemilik dapat mengundang Anda lagi. Perubahan Anda yang belum dikirim tetap hanya di sini.
action-leave = Keluar
library-leave-delete-received = Hapus yang saya terima
library-leave-delete-hint = Berkas orang lain masuk ke tong sampah, dan foto mereka beserta edit Anda padanya dikeluarkan dari pustaka. Ini tidak dapat diurungkan di Lumenark. Foto yang Anda tambahkan tetap ada.
library-leave-keep-hint = Proyek menjadi proyek biasa di komputer ini, dengan semua foto dan edit.
library-delete-received-question = Hapus berkas yang diterima?
library-delete-received-text = Berkas dari { $count ->
    [one] { $count } foto
   *[other] { $count } foto
} milik orang lain masuk ke tong sampah. Foto dan edit Anda padanya dikeluarkan dari pustaka. Ini tidak dapat diurungkan di Lumenark. Foto yang Anda tambahkan tetap ada.
library-keep-normal-question = Simpan sebagai proyek biasa?
library-keep-normal-text = Semua foto dan edit tetap ada. Proyek tidak lagi terhubung dengan proyek bersama.
action-keep = Simpan
library-status-project-shared = “{ $name }” dibagikan
library-error-share-project = Gagal membagikan proyek: { $technical-details }
library-status-project-not-shared = Proyek tidak lagi dibagikan di komputer ini
library-error-stop-sharing = Gagal berhenti berbagi: { $technical-details }
library-status-project-already-here = Proyek ini sudah ada di komputer ini
library-status-receiving-project = Menerima “{ $name }”
library-error-add-project = Gagal menambahkan proyek: { $technical-details }
library-error-leave-project = Gagal keluar dari proyek: { $technical-details }
library-status-moving-received-files = Memindahkan berkas yang diterima ke tong sampah…
library-error-delete-received-files = Gagal menghapus berkas yang diterima: { $technical-details }
library-error-received-not-deleted = { $count ->
    [one] { $count } foto
   *[other] { $count } foto
} tidak dapat dihapus dan tetap di pustaka: { $problem-kind ->
    [refresh-failed] Berkas dipindahkan, tetapi penyegaran pustaka gagal: { $technical-details }
    [recheck-photo-failed] Tidak dapat memeriksa ulang foto sebelum diproses: { $technical-details }
    [changed-before-processing] Katalog atau berkas berubah sebelum diproses. Entri tetap disimpan; coba lagi tindakan tong sampah
    [catalog-changed-during-move] Katalog berubah saat berkas dipindahkan. Entri tetap disimpan; tidak ada berkas lain yang dipindahkan
    [recheck-catalog-failed] Tidak dapat memeriksa ulang katalog saat berkas dipindahkan: { $technical-details }. Entri tetap disimpan; tidak ada berkas lain yang dipindahkan
    [move-failed] Tidak dapat memindahkan { $problem-path } ke tong sampah: { $technical-details }
    [catalog-changed-retry] Katalog berubah saat berkas dipindahkan. Entri tetap disimpan; coba lagi tindakan tong sampah
    [catalog-remove-failed] Berkas dipindahkan ke tong sampah, tetapi penghapusan entri katalog gagal: { $technical-details }
    [same-file-as-companion] Berkas asli dan pendampingnya adalah berkas yang sama
    [compare-companion-failed] Tidak dapat membandingkan berkas asli dan pendampingnya: { $technical-details }
    [inspect-sidecars-failed] Tidak dapat memeriksa sidecar untuk { $problem-path }: { $technical-details }
    [sidecar-cataloged-as-photo] Sidecar { $problem-path } juga tercatat sebagai foto { $problem-other }
    [check-sidecar-cataloged-failed] Tidak dapat memeriksa apakah sidecar { $problem-path } tercatat: { $technical-details }
    [check-sidecar-ownership-failed] Tidak dapat memeriksa kepemilikan sidecar untuk { $problem-path }: { $technical-details }
    [sidecar-shared] Sidecar { $problem-path } juga digunakan oleh { $problem-other }; pilih setiap foto yang menggunakannya
    [file-shared] { $problem-path } juga digunakan oleh { $problem-other } (ID katalog { $problem-catalog-id }). Pilih setiap salinan virtual dan referensi sebelum memindahkannya ke tong sampah
    [not-regular-file] { $problem-path } bukan berkas biasa
    [file-missing] { $problem-path } hilang
    [file-inaccessible] { $problem-path } tidak dapat diakses: { $technical-details }
    [check-shared-failed] Tidak dapat memeriksa apakah { $problem-path } digunakan bersama: { $technical-details }
    [duplicate-path-in-plan] { $problem-path } memiliki lebih dari satu jalur dalam rencana hapus; tidak ada berkas yang dipindahkan untuk unit terkait
    [same-file-check-failed] Tidak dapat memeriksa apakah { $problem-path } dan { $problem-other } adalah berkas yang sama: { $technical-details }; tidak ada berkas yang dipindahkan untuk unit terkait
   *[raw] { $technical-details }
}
library-status-removed-others = Dihapus { $count ->
    [one] { $count } foto
   *[other] { $count } foto
} milik orang lain dari komputer ini
library-status-changes-stay-here = Perubahan ini tetap hanya di komputer ini
library-error-keep-changes = Gagal menyimpan perubahan: { $technical-details }
library-error-store-project-settings = Gagal menyimpan pengaturan proyek: { $technical-details }
library-member-rights = { $rights ->
    [view] Lihat
    [comment-and-rate] Komentar dan rating
    [edit] Edit
   *[owner] Pemilik
}
library-member-rights-hint = { $rights ->
    [view] Mereka melihat foto dengan semua edit, dan mendapat berkasnya.
    [comment-and-rate] Mereka juga dapat menulis komentar, memberi bintang, dan mengatur label warna.
   *[edit] Mereka dapat mengubah segalanya, serta menambah dan mengeluarkan foto.
}
library-members-owner-only = Hanya pemilik proyek yang dapat mengundang dan mengeluarkan orang.
library-members-delete-files = Hapus berkas untuk semua orang
library-members-delete-files-hint = Jika seseorang menghapus foto dari proyek, berkas yang diterima orang lain masuk ke tong sampah mereka. Berkas yang mereka tambahkan sendiri selalu tetap ada, demikian juga foto dengan perubahan yang belum dikirim. Tanpa ini, berkas yang diterima tidak pernah dihapus.
library-members-header = Anggota
action-refresh = Segarkan
library-members-nobody = Tidak ada orang lain yang memiliki akses.
library-members-since = sejak { $date }
library-members-remove = Keluarkan…
library-members-invite = Undang seseorang
library-members-no-permissions = Versi Hub ini tidak memiliki izin, jadi semua orang yang Anda undang dapat mengubah segalanya. Perbarui Hub untuk memilih apa yang boleh mereka lakukan.
library-members-they-can = Mereka dapat
library-members-create-code = Buat kode
library-members-invitation-text = Untuk satu orang, dengan izin “{ $rights }”. Berlaku { $minutes } menit lagi.
library-members-invitation-hint = Mereka juga memerlukan alamat Hub. Mereka memasukkan keduanya di Pengaturan, pada halaman Kolaborasi, atau hanya kode di “Proyek bersama” jika mereka sudah menggunakan Hub ini.
library-members-title = Orang di “{ $name }”
library-members-remove-question = Keluarkan { $name } dari proyek?
library-members-remove-text = Mereka tidak mendapat perubahan lagi, di komputer mana pun. Berkas dan edit yang sudah mereka terima tetap pada mereka, dan tidak ada yang dapat mengambilnya kembali.
library-conflict-field = { $field ->
    [edits] Edit
    [rating] Rating
    [color] Label warna
    [flag] Tanda
    [title] Judul
    [caption] Keterangan
    [creator] Pembuat
    [copyright] Hak cipta
    [location] Lokasi
    [capture-time] Waktu pengambilan
    [custom] Bidang kustom
    [name] Nama
   *[value] Nilai
}
library-conflict-value-none = Tidak ada
library-conflict-value-rating = { $value } dari 5 bintang
library-conflict-value-rejected = Ditolak
library-conflict-value-picked = Dipilih
library-conflict-value-removed = Dikeluarkan
library-conflicts-title = Diubah oleh Anda dan orang lain
library-conflicts-text = Anda dan orang lain mengubah nilai-nilai ini pada waktu bersamaan. Foto Anda menyimpan nilai Anda hingga Anda memutuskan, dan orang lain menyimpan nilai mereka.
library-conflicts-keep-mine = Simpan semua milik saya…
library-conflicts-use-theirs = Gunakan semua milik mereka…
library-conflicts-field-of = { $field } dari { $name }
library-conflicts-you = Anda
library-conflicts-keep-mine-button = Simpan milik saya
library-conflicts-use-theirs-button = Gunakan milik mereka
library-conflicts-use-all-question = Gunakan { $count } nilai milik orang lain?
library-conflicts-keep-all-question = Simpan { $count } nilai Anda?
library-conflicts-use-all-text = Nilai Anda digantikan. Edit Anda tetap ada di riwayat foto, tetapi rating, label, dan deskripsi Anda tidak dapat dikembalikan.
library-conflicts-keep-all-text = Nilai Anda menggantikan nilai orang lain di semua komputer. Edit tetap ada di riwayat foto.
library-conflicts-use-for-all = Gunakan untuk semua
library-error-read-conflicts = Gagal membaca yang harus Anda putuskan: { $technical-details }
library-error-store-decision = Gagal menyimpan keputusan Anda: { $technical-details }

# Import progress, reports, views, and history merged from the parent branch.
import-summary = { $state ->
    [pending] Impor belum dimulai
    [running] Impor berjalan
    [interrupted] Impor terputus
    [failed] Impor gagal
    [cancelled] Impor dihentikan
   *[completed] Impor selesai
}: { $added } ditambahkan{ $combined-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $combined } JPEG digabung dengan RAW
}{ $duplicates-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $duplicates } sudah ada di pustaka
}{ $found-again-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $found-again } ditemukan lagi
}{ $replaced-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $replaced } diganti
}{ $with-sidecar-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $with-sidecar } dengan sidecar XMP
}{ $unsupported-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $unsupported } dalam format lain dilewati
}{ $failed-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $failed } gagal
}{ $not-removed-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $not-removed } tidak dikeluarkan dari sumber
}{ $developed-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $developed } dengan pemetaan edit asing
}{ $left-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $left } tersisa
}

import-report-title = Laporan impor

import-report-not-imported = Tidak diimpor

import-report-not-removed = Diimpor, tetapi masih ada di kamera atau kartu

import-report-failed-sidecars = Diimpor tanpa sidecar XMP-nya

import-report-comment-issues = Diimpor tanpa komentar (metadata standar tetap disimpan)

import-report-foreign-edits-title = Edit aplikasi lain ditemukan

import-report-foreign-edits-description = Bidang global yang didukung diimpor jika memungkinkan. XMP asing tetap ada di berkas.

import-report-foreign-edit-count = { $name }: { $count ->
    [one] { $count } foto
   *[other] { $count } foto
}

import-report-develop-title = Kompatibilitas edit asing

import-report-develop-summary = { $image } — { $source } (pemetaan v{ $mapping-version }, proses { $process-kind ->
    [version] { $process }
    [assumed-2012] diasumsikan Process 2012
   *[unknown] tidak diketahui
})

import-report-develop-counts = { $mapped } dipetakan, { $changed } diubah; { $applied ->
    [applied] diterapkan
   *[not-applied] tidak diterapkan
}

status-importing-photos = Mengimpor foto…

status-import-stopping = Menghentikan…

import-action-stop = Hentikan impor
import-stop-question = Hentikan impor ini?
import-stop-text = { $done } dari { $total } berkas selesai. Foto yang sudah diimpor tetap di pustaka, dan Anda dapat melanjutkan yang lain nanti. Impor berjalan hingga Anda memutuskan.
import-stop-decline = Lanjutkan impor

import-progress = { $done } dari { $total }

import-job-problem = { $state ->
    [pending] Impor belum dimulai
    [running] Impor berjalan
    [interrupted] Impor terputus
    [failed] Impor gagal
    [cancelled] Impor dihentikan
   *[completed] Impor selesai
}: { $technical-details }

error-import-not-finished = Impor belum selesai: { $technical-details }

error-import-history-read = Gagal membaca impor terakhir: { $technical-details }

error-import-history = Gagal memperbarui riwayat impor: { $technical-details }

import-interrupted = Sebuah impor terputus

import-left-to-import = { $count ->
    [one] { $count } foto tersisa untuk diimpor
   *[other] { $count } foto tersisa untuk diimpor
}

import-action-show = Tampilkan

import-action-continue = Lanjutkan

import-action-continue-import = Lanjutkan impor

import-continue-hint = Impor sisanya dengan pilihan yang sama

import-interrupted-count = { $count ->
    [one] { $count } impor terputus
   *[other] { $count } impor terputus
}

import-history-title = Riwayat impor

import-history-preserved = Foto tetap di pustaka jika Anda menghapus impor dari daftar ini.

import-history-empty = Belum ada impor

import-history-running = Sedang mengimpor. Bilah status menampilkan kemajuan

import-history-unreadable = Ini tidak dapat dibaca

import-action-retry-failed = Coba lagi berkas yang gagal

import-retry-hint = Impor lagi berkas yang gagal, misalnya setelah Anda mengosongkan ruang di disk

import-action-show-report = Tampilkan laporan

import-report-hint = Cantumkan berkas dengan masalah

import-action-remove = Hapus

import-remove-hint = Lupakan impor ini. Foto tetap di pustaka

import-wait-finished = Tunggu hingga impor saat ini selesai

import-dropped-files = { $count ->
    [one] 1 berkas yang dijatuhkan
   *[other] { $count } berkas yang dijatuhkan
}

import-drop-mixed = Jatuhkan berkas atau satu folder untuk mengimpornya

import-none = Tidak ada

import-button = Impor { $files-kind ->
    [photos] { $photos ->
    [one] { $photos } foto
   *[other] { $photos } foto
}
    [videos] { $videos ->
    [one] { $videos } video
   *[other] { $videos } video
}
   *[both] { $photos ->
    [one] { $photos } foto
   *[other] { $photos } foto
} dan { $videos ->
    [one] { $videos } video
   *[other] { $videos } video
}
}{ $skipped-kind ->
    [zero] { "" }
   *[nonzero] { ", " }lewati { $skipped }
}

import-folder-in-library = Folder di pustaka

import-create-folder-inside = Buat folder baru di dalamnya

import-create-folder = Buat folder baru

import-folder-name-hint = Nama folder

import-missing-select-photos = Pilih foto yang akan diimpor terlebih dahulu

import-missing-destination = Pilih folder untuk foto terlebih dahulu

import-missing-folder-name = Masukkan nama untuk folder baru terlebih dahulu

import-from = Dari

import-folder-with-photos = Folder berisi foto

import-memory-card = Kartu memori: { $name }

import-camera = Kamera: { $name }

import-looking-for-devices = Mencari kamera dan kartu memori…

import-no-devices = Tidak ada kamera atau kartu memori yang terhubung.

import-search-again = Cari lagi

import-include-subfolders = Sertakan subfolder

import-create-source-folders = Buat folder dari sumber

import-only-new-photos = Hanya foto baru

import-only-show-new-photos = Hanya tampilkan foto baru

import-all-formats = Semua format

import-select-all = Pilih semua

import-select-none = Kosongkan pilihan

import-photo-size-hint = Ukuran foto

import-compare-library = Bandingkan { $count ->
    [one] { $count } foto
   *[other] { $count } foto
} dengan pustaka…

import-compare-library-hint = Pustaka mungkin sudah memiliki foto ini. Pilih apakah akan melewatinya, mengganti foto di pustaka, atau menyimpan keduanya

import-filter-shown = { $shown } dari { $all } ditampilkan, { $selected } dipilih

import-comparing-library = Membandingkan dengan pustaka: { $checked } dari { $all }

import-looking-similar = Mencari foto serupa: { $count } tersisa

import-library-not-compared = { $count ->
    [one] { $count } foto
   *[other] { $count } foto
} di pustaka belum dibandingkan

import-unsupported-count = Dalam format lain: { $count }

import-exports-left-out = Folder berisi ekspor, tidak ditampilkan: { $count }

import-exports-left-out-hint = Ekspor proyek bukan foto untuk diimpor. Pilih folder tersebut sendiri untuk mengimpornya.

import-unreadable-folders = Folder yang tidak dapat dibaca: { $count }

import-not-read = Tidak terbaca

import-looking-for-photos = Mencari foto…

import-choose-source = Pilih kamera atau folder berisi foto.

import-no-photos = Tidak ada foto di sini.

import-no-filter-match = Tidak ada foto yang cocok dengan filter.

import-compare-with-library = Bandingkan dengan pustaka

import-compare-with-similar-new = Bandingkan dengan foto baru serupa

import-compare-with-similar-new-ellipsis = Bandingkan dengan foto baru serupa…

import-compare-with-library-ellipsis = Bandingkan dengan pustaka…

import-choose = Pilih…

import-combine-raw-jpeg = Satukan RAW dan JPEG

import-combine-raw-jpeg-hint = Berkas RAW dan JPEG atau HEIC dengan nama sama dalam folder sama menjadi satu foto. Lumenark mengedit berkas RAW dan menyimpan yang lain bersamanya

import-include-videos = Sertakan video

import-include-videos-hint = Video mendapat rating, kata kunci, dan folder seperti foto. Video terbuka di pemutar bawaan sistem

import-look-for-similar = Cari foto serupa

import-look-for-similar-hint = Membandingkan tampilan foto baru dengan foto pustaka, misalnya untuk menemukan salinan lebih kecil. Ini membaca setiap foto sepenuhnya, jadi lebih lama. Foto serupa diimpor kecuali Anda memutuskan lain

import-similar-library-hint = Foto serupa hanya ditemukan jika pustaka sudah dibandingkan sebelumnya. Gunakan “Cari foto serupa…” di Pustaka untuk itu

import-similar-disabled-camera = Tidak untuk kamera, karena pratinjaunya terlalu kecil

import-leave-files = Biarkan di tempatnya

import-camera-copy-disabled-hint = Foto di kamera atau kartu memori harus disalin, karena tidak selalu terhubung

import-copy-to-folder = Salin ke folder

import-source-stays = Sumber tetap seperti adanya

import-move-to-folder = Pindahkan ke folder

import-move-hint = Setiap foto dihapus dari sumber setelah salinannya diperiksa

import-destination-folder = Folder untuk foto

import-by-date = Gunakan subfolder untuk tahun, bulan, dan hari

import-back-to-library-hint = Kembali ke pustaka (Esc)

import-folder-missing = Folder ini tidak ada: { $path }

import-project-folder = Di folder di disk proyek

import-project-folder-hint = Disarankan karena foto untuk proyek ini. Berkas yang sudah ada di foldernya tetap di tempatnya. Pilihan lain hanya berlaku kali ini.

import-new-photos = Foto baru

import-preset = Preset

import-edits = Edit

import-keywords = Kata kunci

import-keywords-example-hint = Klien X, Tempat/Italia

import-keywords-separator-hint = Dipisahkan dengan koma. Tanda / memasukkan kata kunci ke dalam kata kunci lain

import-metadata = Metadata

import-template-deleted = Templat yang telah dihapus

import-custom-template-hint = Mengisi bidang kustom yang belum memiliki nilai pada foto

import-same-as-previous = Sama seperti foto sebelumnya

import-previous-edits-hint = Penyesuaiannya, tanpa lapisan, perbaikan, dan pangkasan

import-no-develop-presets = Simpan preset di mode Edit untuk memilihnya di sini

import-only-watched-folder = Hanya untuk folder pantauan

import-delete = Hapus

import-delete-preset-hint = Pustaka tidak berubah

import-save-ellipsis = Simpan…

import-save-preset-hint = Simpan pilihan di bawah untuk digunakan lagi

import-preset-name-hint = Nama preset

import-action-save = Simpan

import-action-replace = Ganti

import-save-presets-error = Gagal menyimpan preset: { $technical-details }

import-edits-as-imported = Sebagaimana diimpor

import-edits-from-library = Milik foto di pustaka

import-choice-name = { $choice ->
    [skip] Lewati
    [replace] Ganti
    [keep-both] Simpan keduanya
   *[undecided] Belum diputuskan
}

import-choice-description = { $choice ->
    [skip] Simpan hanya foto di pustaka
    [replace] Gunakan berkas baru, dengan edit dan rating pustaka
   *[keep-both] Impor berkas baru sebagai foto lain
}

import-badge = { $kind ->
    [replaces] Menggantikan
    [keep-both] Simpan keduanya
    [keep] Simpan
    [in-library] Di pustaka
    [same-shot] Bidikan sama di pustaka
    [similar-in-library] Serupa di pustaka
    [similar-new] Foto baru serupa
    [sharpest] Lebih tajam
    [stays] Tetap ada
   *[similar] Serupa
}

import-review-title = { $side ->
    [new-file] Berkas baru
    [in-library] Di pustaka
    [stays] Tetap ada
   *[similar] Serupa
}

import-facts-label = { $field ->
    [name] Nama
    [pixels] Piksel
    [file-size] Ukuran berkas
    [taken] Diambil
    [folder] Folder
   *[edits] Edit
}

import-edits-text = { $state ->
    [edited] Diedit
   *[not-edited] Tidak diedit
}{ $rating-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $rating }
}{ $variant-kind ->
    [zero] { "" }
   *[nonzero] { ", " }salinan virtual { $variant }
}

import-loading = Memuat…

import-only-small-preview = Hanya pratinjau kecil, hingga diimpor

import-all-photos = Semua foto

import-back-to-all-photos-hint = Kembali ke semua foto (Esc)

import-previous-photo-hint = Foto sebelumnya (tombol panah kiri)

import-next-photo-hint = Foto berikutnya (tombol panah kanan)

import-review-similar-look = Tampak serupa. Ini dapat berupa salinan, atau foto lain dari subjek yang sama

import-review-same-shot = Nama dan waktu sama, tetapi berkas lain

import-review-camera-same = Nama, ukuran, dan waktu sama

import-review-identical = Berkasnya identik

import-copy-number = Salinan { $number }

import-choice-shortcut-hint = { $choice ->
    [skip] Tombol { $number }
    [replace] Berkas sebelumnya tidak dihapus. Salinan virtual juga menggunakan berkas baru. Tombol { $number }
   *[keep-both] Foto di pustaka tidak berubah. Tombol { $number }
}

import-choice-disabled-hint = Pustaka memiliki berkas ini sebagai JPEG dari foto RAW, atau hanya salah satu yang berkas RAW. Edit yang sama tidak akan cocok

import-use-choice-for-all = Gunakan “{ $choice ->
    [skip] Lewati
    [replace] Ganti
   *[keep-both] Simpan keduanya
}” untuk semua { $count } foto { $kind ->
    [identical] identik
   *[matching] yang cocok
}

import-duplicate-counts = { $skip-kind ->
    [zero] { "" }
   *[nonzero] Lewati: { $skip }
}{ $replace-kind ->
    [zero] { "" }
   *[nonzero] { $skip-kind ->
    [zero] { "" }
   *[nonzero] { " · " }
}Ganti: { $replace }
}{ $keep-both-kind ->
    [zero] { "" }
   *[nonzero] { $skip-kind ->
    [zero] { $replace-kind ->
    [zero] { "" }
   *[nonzero] { " · " }
}
   *[nonzero] { " · " }
}Simpan keduanya: { $keep-both }
}

import-watch-folder-with-new-photos = Folder dengan foto baru

import-watch-combine-hint = Berkas RAW dan JPEG dari satu bidikan menjadi satu foto

import-watch-show-each-large = Tampilkan setiap foto baru besar

import-watch-description = Foto baru di folder ini diimpor sekaligus. Pilih folder tempat perangkat lunak kamera Anda menyimpan fotonya.

import-watch-folder-to-watch = Folder untuk dipantau

import-watch-import-existing = Impor foto yang sudah ada di sana

import-watch-missing-folder = Pilih folder untuk dipantau terlebih dahulu

import-watch-title = Pantau folder

import-watch-start = Mulai memantau

import-watching = Memantau { $folder }

import-watching-without-exports = Memantau { $folder }, tanpa ekspor proyek

import-watch-session-ended = Sesi berakhir: { $count ->
    [one] { $count } foto
   *[other] { $count } foto
} ditambahkan

import-watch-stopped = Berhenti memantau folder: { $count ->
    [one] { $count } foto
   *[other] { $count } foto
} ditambahkan

import-watch-internal-error = Berhenti memantau folder: terjadi galat internal

import-watch-new-photos = Foto baru: { $count ->
    [one] { $count } foto
   *[other] { $count } foto
}

import-watch-stop = Berhenti memantau

import-watch-show-new-photos = Tampilkan foto baru

import-watch-show-new-photos-hint = Tampilkan setiap foto baru besar saat Pustaka terbuka

import-watch-not-imported = { $count } tidak diimpor

import-watch-retry-hint = Dicoba lagi secara otomatis

import-watch-unavailable = Folder pantauan tidak tersedia

import-watch-session-count = { $name }: { $count } baru

import-watch-folder-count = Memantau { $name }: { $count } baru

# Tethered sessions. Session names, camera models, firmware versions, setting
# values of the camera, and raw diagnostics are values and remain verbatim.
# Select keys are stable app values, not English text. The storage keys match
# the stable capturetarget values of the camera contract.
import-tether-folder-hint = Folder untuk semua sesi
import-tether-subfolders = { $subfolders ->
    [none] Tanpa subfolder
    [by-hour] Subfolder untuk setiap jam
   *[by-shot-number] Subfolder untuk setiap 100 bidikan
}
import-tether-missing-library = Pasang libgphoto2 terlebih dahulu
import-tether-missing-session-name = Masukkan nama untuk sesi terlebih dahulu
import-tether-missing-folder = Pilih tempat menyimpan foto terlebih dahulu
import-tether-install-macos = Pasang dengan Homebrew: brew install libgphoto2
import-tether-install-linux = Pasang paket libgphoto2 (Fedora) atau libgphoto2-6 (Debian dan Ubuntu)
import-tether-library-missing = Mengendalikan kamera memerlukan pustaka bebas libgphoto2, yang tidak ditemukan.
import-tether-error-library-missing = libgphoto2 tidak terpasang: { $technical-details }
import-tether-error-in-use = Program lain menggunakan kamera. Tutup program yang menampilkan fotonya
import-tether-error-disconnected = Koneksi ke kamera terputus
import-tether-error-busy = Kamera sedang sibuk
import-tether-error-not-supported = Kamera tidak mendukung ini
import-tether-check-again = Periksa lagi
import-tether-watch-works = “Pantau folder…” berfungsi tanpanya.
import-tether-description = Foto sesi disimpan di foldernya sendiri, dan diimpor.
import-tether-session-label = Sesi
import-tether-session-name-hint = Nama sesi
import-tether-save-folder-in = Simpan foldernya di
import-tether-session-exists = Sesi ini sudah ada, dan dilanjutkan.
import-tether-session-title = Sesi tethering
import-tether-start-session = Mulai sesi
import-tether-next-photos-title = Foto berikutnya
import-tether-next-photos-description = Apa yang didapat foto berikutnya sesi ini saat diimpor.
import-tether-use-for-next = Gunakan untuk foto berikutnya
import-tether-setting-name = { $kind ->
    [shutter-speed] Kecepatan rana
    [aperture] Diafragma
    [iso] ISO
    [exposure-compensation] Kompensasi eksposur
    [white-balance] Keseimbangan putih
    [focus-mode] Mode fokus
   *[storage] Simpan foto di
}
import-tether-setting-short-name = { $kind ->
    [iso] ISO
    [exposure-compensation] ±
    [white-balance] WB
    [focus-mode] Fokus
   *[storage] Simpan di
}
import-tether-setting-fixed-hint = { $name }, dipilih oleh kamera
import-tether-storage-choice = { $storage ->
    [internal-ram] Hanya komputer ini
   *[memory-card] Juga kartu memori
}
import-tether-capturing = Mengambil…
import-tether-capture = Ambil
import-tether-take-photo = Ambil foto
import-tether-firmware = Firmware { $version }
import-tether-firmware-unknown = Firmware tidak diketahui
import-tether-live-view = Live view
import-tether-connecting = Menghubungkan…
import-tether-disconnect = Putuskan
import-tether-session-ellipsis = Sesi tethering…
import-tether-button-hint = Kendalikan kamera yang terhubung via USB, dan impor fotonya sekaligus
import-tether-session-started = “{ $name }” dimulai
import-tether-camera-lost = { $model }: { $technical-details }
import-tether-saving = Menyimpan foto terakhir…
import-tether-connect-hint = Hubungkan kamera dengan kabel USB, dan nyalakan.
import-tether-connect-camera = Hubungkan { $model }
import-tether-next-photos-hint = Pilih edit dan kata kunci yang didapat foto berikutnya
import-tether-next-photos-ellipsis = Foto berikutnya…
import-tether-end-session = Akhiri sesi
import-tether-live-view-of = Live view { $model }
import-tether-close-live-view = Tutup live view

# Stacks in the import view: new photos that look similar are shown as one photo
# until the user opens them. "Decided" groups have a choice for each photo.
import-stacks-toggle = Tumpuk foto serupa
import-stacks-toggle-hint = Tampilkan foto baru yang tampak serupa sebagai satu. Semuanya diimpor kecuali Anda memutuskan lain
import-groups-decided = { $groups ->
    [one] { $groups } grup, { $decided } diputuskan
   *[other] { $groups } grup, { $decided } diputuskan
}
import-groups-review = Tinjau grup…
import-groups-review-hint = Bandingkan foto baru serupa berdampingan, dan pilih yang mana diimpor
# Short labels on a small photo.
import-stack-identical = Berkas identik
import-stack-burst = Beruntun · { $seconds } s
import-stack-same-time = Waktu sama
import-stack-similar = Serupa
# The same for the title of an open stack.
import-stack-title-identical = { $count ->
    [one] { $count } berkas identik
   *[other] { $count } berkas identik
}
import-stack-title-burst = { $count ->
    [one] Beruntun · { $count } foto dalam { $seconds } s
   *[other] Beruntun · { $count } foto dalam { $seconds } s
}
import-stack-title-same-time = { $count ->
    [one] { $count } foto serupa dengan waktu sama
   *[other] { $count } foto serupa dengan waktu sama
}
import-stack-title-similar = { $count ->
    [one] { $count } foto serupa
   *[other] { $count } foto serupa
}
# How many photos of a stack are imported.
import-stack-imported = { $imported } dari { $count }
import-stack-library = { $count } serupa di pustaka
import-stack-open-hint = Klik untuk menampilkan semuanya
import-stack-close-hint = Klik untuk menyembunyikannya lagi
import-stack-compare = Bandingkan…
import-stack-compare-hint = Bandingkan foto ini berdampingan (bilah spasi)
import-stack-keep-all = Simpan semua
import-stack-keep-all-hint = Impor semuanya, termasuk berkas identik, dan jangan temukan bersama lagi
import-stack-collapse = Ciutkan
import-stack-collapse-hint = Tampilkan sebagai satu tumpukan lagi (Esc)

# Comparing the photos of a group with the best one so far. The best photo is on
# the left, and the photo to decide about is on the right.
import-group-best = Terbaik sejauh ini
import-group-number = Grup { $number } dari { $total }
import-group-counts = { $kept } disimpan · { $skipped } dilewati · { $undecided } belum diputuskan
import-group-previous-hint = Grup sebelumnya (tombol panah atas)
import-group-next-hint = Grup berikutnya (tombol panah bawah)
import-group-skip = Lewati
import-group-skip-text = Jangan impor foto di kanan
import-group-skip-hint = Berkas tetap di tempatnya
import-group-keep = Simpan
import-group-keep-text = Impor keduanya, dan jangan temukan bersama lagi
import-group-keep-hint = Foto tanpa keputusan juga diimpor, tetapi Pustaka menemukannya lagi
import-group-better = Lebih baik
import-group-better-text = Bandingkan yang lain dengan foto di kanan
import-group-better-hint = Foto ini menjadi yang terbaik sejauh ini. Anda memutuskan yang sebelumnya nanti
import-group-undecided = Belum diputuskan
import-group-skip-rest = Lewati sisanya
import-group-skip-rest-hint = Impor hanya foto terbaik grup ini, dan yang Anda simpan
import-group-keep-rest = Simpan sisanya
import-group-keep-rest-hint = Simpan semua foto grup ini yang belum Anda putuskan
import-group-undo = Urungkan
import-group-undo-hint = Tarik kembali keputusan terakhir (Ctrl+Z, atau Cmd+Z di Mac)
# A button with the key that does the same, like "Skip (X)".
import-group-with-key = { $action } ({ $key })
# The title of a photo that is clearly sharper than others of its group.
import-group-sharpest = { $title } · Lebih tajam
import-sharpest-hint = Jelas lebih tajam dari foto lain grup ini. Periksa wajah sendiri, karena latar tajam juga dihitung
import-group-identical-hint = Hanya satu dari berkas ini diimpor kecuali Anda menyimpan lebih banyak
import-groups-all-decided = Anda telah memutuskan semua grup
# Develop shell: the tool tabs beside the photo. Widget and scroll identities
# use the stable DevelopTab key, never these labels.
develop-tab-looks = Look
develop-tab-light = Cahaya
develop-tab-color = Warna
develop-tab-detail = Detail
develop-tab-mask = Masker
develop-tab-lens = Lensa
develop-tab-crop = Pangkas
develop-tab-history = Riwayat
develop-tab-looks-help = Profil kamera, look, dan preset
develop-tab-light-help = Eksposur, kontras, dan kurva
develop-tab-color-help = Keseimbangan putih, saturasi, hitam dan putih, warna tunggal, dan gradasi warna
develop-tab-detail-help = Penajaman, pengurangan noise, kulit halus, vignette, dan butir
develop-tab-mask-help = Opasitas, mode campur, dan area lapisan yang dipilih
develop-tab-lens-help = Koreksi distorsi, pinggiran warna, dan sudut gelap
develop-tab-crop-help = Pangkas, luruskan, koreksi perspektif, putar, atau balik foto
develop-tab-history-photo-help = Snapshot, langkah edit, dan info foto

# Develop photo info, in the History tab. The values are raw data: filenames, camera and lens
# metadata, coordinates, and dimensions stay verbatim.
develop-info-title = Info
develop-info-file = Berkas
develop-info-format = Format
develop-info-size = Ukuran
develop-info-cropped = Dipangkas
develop-info-hdr = HDR
# { $stops } is the raw number of stops, formatted by the app.
develop-info-hdr-value = Sorotan hingga { $stops } stop di atas putih
develop-info-taken = Diambil
develop-info-camera = Kamera
develop-info-lens = Lensa
develop-info-focal-length = Panjang fokus
develop-info-aperture = Diafragma
develop-info-iso = ISO
develop-info-shutter = Rana
develop-info-location = Lokasi
develop-info-focus-area = Area fokus
develop-info-focus-distance = Jarak fokus

# Develop history panel chrome.
develop-history-snapshot-name-hint = Nama snapshot
develop-history-new-snapshot = Snapshot baru
develop-history-rename-snapshot = Ganti nama snapshot
develop-history-snapshots-section = Snapshot
develop-history-steps-section = Langkah

# Develop history step descriptors. Services deliver presentation-neutral
# descriptors, and these complete messages format them. Snapshot names, author
# names, look names, and layer names are raw values and stay verbatim in their
# arguments. Summaries take each part as a complete message in a named
# argument, so translations can reorder them.
develop-history-unedited = Belum diedit
develop-history-first-edits = Edit pertama
develop-history-back = Kembali ke langkah sebelumnya
develop-history-one-part = { $part }
develop-history-two-parts = { $first }, { $second }
develop-history-count = { $count ->
    [one] { $count } perubahan
   *[other] { $count } perubahan
}
develop-history-author = { $author }: { $step }
develop-history-part-camera-profile = Profil kamera
develop-history-part-ai-noise-removal = Penghapusan noise AI
develop-history-part-repair = Perbaikan
develop-history-part-lens-correction = Koreksi lensa
develop-history-part-crop = Pangkas
# { $kind } is a stable select key of the adjustment group, not display text.
# Shared with the adjustments panels through the same stable mapping.
develop-adjustment-name = { $kind ->
    [noise-reduction] Pengurangan noise
    [skin] Kulit
    [white-balance] Keseimbangan putih
    [light] Cahaya
    [curves] Kurva
    [mixer] Mixer warna
    [black-white] Hitam & putih
    [color] Warna
    [grading] Gradasi warna
    [sharpening] Penajaman
    [vignette] Vignette
   *[grain] Butir
}
# { $slider } is a stable select key of the light slider, not display text.
develop-light-slider-name = { $slider ->
    [exposure] Eksposur
    [brightness] Kecerahan
    [contrast] Kontras
    [highlights] Sorotan
    [shadows] Bayangan
    [whites] Putih
   *[blacks] Hitam
}
# { $name } is the raw look name.
develop-history-part-look = Look “{ $name }”
develop-history-part-no-look = Tanpa look
# { $name } is the raw layer name.
develop-history-part-layer-added-one = Tambah “{ $name }”
develop-history-part-layer-added-count = { $count ->
    [one] Tambah { $count } lapisan
   *[other] Tambah { $count } lapisan
}
develop-history-part-layer-removed-one = Hapus “{ $name }”
develop-history-part-layer-removed-count = { $count ->
    [one] Hapus { $count } lapisan
   *[other] Hapus { $count } lapisan
}
develop-history-part-layers-changed = Lapisan
develop-history-part-layer-one = Lapisan “{ $name }”
develop-history-part-layer-order = Urutan lapisan

# Develop editor shell: dock titles, the variant selector, and statuses.
# Variant numbers, missing add-on names, and diagnostics are raw values and
# stay verbatim in their arguments. Mixer colors use stable select keys.
develop-dock-layers = Lapisan
develop-variant-original = Asli
develop-variant-copy = Salinan { $number }
develop-variant-new-copy = Salinan virtual baru
develop-variant-new-copy-hint = Edit foto yang sama dengan cara lain. Berkas tidak disalin
develop-status-variant-created = Salinan virtual { $number } dibuat
develop-error-variant-create = Gagal membuat salinan virtual: { $technical-details }
# { $kind } is a stable select key, not display text; { $number } is the raw
# variant number, supplied for both branches. The status keeps only these
# stable values, so it rerenders after a language change.
develop-status-variant-shown = { $kind ->
    [original] Ditampilkan: Asli
   *[copy] Ditampilkan: Salinan { $number }
}
develop-error-variant-open = Gagal membuka salinan: { $technical-details }
develop-error-histogram = Gagal menghitung histogram: { $technical-details }
develop-no-photo-open = Tidak ada foto terbuka
develop-background-title = Latar
develop-background-hint = Mengubah seluruh foto. Tambahkan lapisan untuk mengubah bagiannya.
develop-dust-repair-count = { $count ->
    [one] { $count } perbaikan
   *[other] { $count } perbaikan
}
develop-error-preview-update = Gagal memperbarui pratinjau: { $technical-details }
develop-error-preview-before-update = Gagal memperbarui sebelum pratinjau: { $technical-details }
develop-error-mask-edit = Gagal mengedit masker: { $technical-details }
develop-status-no-mixer-color = Tidak ada warna untuk diubah. Klik sesuatu yang kurang abu-abu
develop-error-mixer-color-pick = Gagal memilih warna mixer: { $technical-details }
# { $color } is a stable select key of the mixer color, not display text, so
# the whole status is localized.
develop-status-mixer-color-chosen = { $color ->
    [red] Merah dipilih di mixer warna
    [orange] Oranye dipilih di mixer warna
    [yellow] Kuning dipilih di mixer warna
    [green] Hijau dipilih di mixer warna
    [aqua] Aqua dipilih di mixer warna
    [blue] Biru dipilih di mixer warna
    [purple] Ungu dipilih di mixer warna
   *[magenta] Magenta dipilih di mixer warna
}
# { $names } are the raw missing add-on names, joined only at render.
develop-missing-add-ons-warning = Foto ini tampil berbeda di tempat yang diedit. Tidak ada di komputer ini: { $names }

# Adjustments panel. Section titles reuse develop-adjustment-name and the seven
# light sliders reuse develop-light-slider-name. Kelvin values, pixel and degree
# units, and the numeric curve readout are raw values and stay verbatim.
develop-wb-pick-gray = Pilih abu-abu
develop-wb-pick-gray-hint = Klik sesuatu dalam foto yang seharusnya abu-abu
develop-wb-kelvin = Kelvin
develop-wb-presets = Preset:
# { $preset } is a stable select key of a white-balance preset, not display
# text. { $name } is the raw preset name, shown verbatim by the `other` branch
# so an unknown future preset is never mislabeled as a known one.
develop-wb-preset-name = { $preset ->
    [daylight] Siang hari
    [cloudy] Berawan
    [shade] Teduh
    [tungsten] Tungsten
    [fluorescent] Fluoresen
    [flash] Flash
   *[other] { $name }
}
develop-wb-temperature = Suhu
develop-wb-tint = Tint
# { $channel } is a stable select key of a curve channel. RGB is a technical
# token and stays unchanged in every catalog.
develop-channel-name = { $channel ->
    [rgb] RGB
    [red] Merah
    [green] Hijau
   *[blue] Biru
}
# { $name } is a complete channel-name message.
develop-channel-edited = { $name } •
develop-curve-remove-point = Hapus titik
develop-curve-remove-point-hint = Klik kurva untuk menambah atau memilih titik
develop-mixer-not-used-bw = Tidak digunakan dalam hitam dan putih
develop-sharpening-amount = Jumlah
develop-sharpening-radius = Radius
develop-sharpening-threshold = Ambang
develop-sharpening-hint = Radius: ukuran detail. Ambang: melewati noise dan area halus.
develop-noise-luminance = Luminans
develop-noise-keep-detail = Pertahankan detail
develop-noise-color = Warna
develop-skin-smoothness = Kehalusan
develop-skin-even-color = Warna merata
develop-skin-keep-pores = Pertahankan pori
develop-skin-size = Ukuran
develop-skin-hint = Untuk lapisan yang memilih kulit. Warna merata: melemahkan area merah. Ukuran: ketidakrataan terbesar dalam foto, sekitar lebar jerawat.
develop-vignette-amount = Jumlah
develop-vignette-midpoint = Titik tengah
develop-vignette-roundness = Kebundaran
develop-vignette-feather = Feather
develop-vignette-hint = Titik tengah: jarak dari pusat. Kebundaran: kiri persegi panjang, kanan lingkaran. Feather: seberapa halus tepinya.
develop-grain-amount = Jumlah
develop-grain-size = Ukuran
develop-grain-roughness = Kekasaran
develop-grain-hint = Perbesar ke 100% untuk menilainya. Gambar kecil menampilkannya lebih sedikit.
develop-color-vibrance = Vibrance
develop-color-saturation = Saturasi
develop-slider-reset-hint = Klik dua kali untuk mengatur ulang

# Color tools: the color mixer, color grading, and black and white.
# { $color } is a stable select key of a mixer color, not display text.
develop-mixer-color-name = { $color ->
    [red] Merah
    [orange] Oranye
    [yellow] Kuning
    [green] Hijau
    [aqua] Aqua
    [blue] Biru
    [purple] Ungu
   *[magenta] Magenta
}
develop-pick-from-photo = Pilih dari foto
develop-mixer-pick-hint = Klik warna dalam foto untuk memilihnya di sini
develop-mixer-hue = Rona
# { $before } and { $after } are stable select keys of the neighboring mixer
# colors. English lowercases the color names here, unlike the standalone labels.
develop-mixer-hue-hint = Kiri: lebih { $before ->
    [red] merah
    [orange] oranye
    [yellow] kuning
    [green] hijau
    [aqua] aqua
    [blue] biru
    [purple] ungu
   *[magenta] magenta
}. Kanan: lebih { $after ->
    [red] merah
    [orange] oranye
    [yellow] kuning
    [green] hijau
    [aqua] aqua
    [blue] biru
    [purple] ungu
   *[magenta] magenta
}.
develop-mixer-saturation = Saturasi
develop-mixer-luminance = Luminans
# { $tone } is a stable select key of a grading tone, not display text.
develop-tone-name = { $tone ->
    [shadows] Bayangan
    [midtones] Nada tengah
   *[highlights] Sorotan
}
develop-grading-wheel-hint = Seret di roda untuk menambah warna. Klik dua kali menghapusnya
develop-grading-hue = Rona
develop-grading-saturation = Saturasi
develop-grading-luminance = Luminans
develop-grading-blending = Pencampuran
develop-grading-balance = Keseimbangan
develop-grading-hint = Pencampuran: seberapa jauh nada tumpang tindih. Keseimbangan: kiri menghitung lebih banyak nada sebagai bayangan, kanan sebagai sorotan.
develop-bw-remove-color = Hapus warna
develop-bw-remove-color-hint = Gradasi warna tetap berfungsi, misalnya untuk sepia
develop-bw-filter = Filter
# { $filter } is a stable select key of a black-and-white filter, not display
# text. { $name } is the raw filter name, shown verbatim by the `other` branch
# so an unknown value is never mislabeled as a known filter.
develop-bw-filter-name = { $filter ->
    [none] Tidak ada
    [yellow] Kuning
    [orange] Oranye
    [red] Merah
    [green] Hijau
    [blue] Biru
   *[other] { $name }
}
develop-bw-filter-custom = Kustom
develop-bw-filter-hint = Seperti filter berwarna di depan lensa

# Hue-range wheel for masks. The degree unit and the color readout are raw.
develop-hue-pick-hint = Klik warna dalam foto untuk memindahkan rentang ke sana
develop-hue-wheel-hint = Seret rentang ke warna lain, sisinya untuk memperlebar, dan kurvanya untuk memilih seberapa jenuh warnanya.{ "\u000A" }Abu-abu ada di tengah. Klik di luar untuk memindahkan rentang ke sana
develop-hue-hue = Rona
develop-hue-width = Lebar
develop-hue-least-saturated = Paling tidak jenuh
develop-hue-most-saturated = Paling jenuh
develop-hue-smoothness = Kehalusan
develop-error-hue-pick = Gagal memilih warna: { $technical-details }
develop-status-hue-gray = Ini abu-abu. Klik sesuatu yang berwarna

# Grey picker for the white balance. The RGB percent readout is a raw technical
# value and stays verbatim.
develop-error-grey-pick = Gagal memilih keseimbangan putih: { $technical-details }
develop-status-grey-too-dark = Terlalu gelap untuk melihat warna di sana. Klik abu-abu yang lebih terang
develop-status-grey-too-bright = Terlalu terang di sana, sehingga warnanya hilang. Klik abu-abu yang lebih gelap
develop-status-grey-out-of-range = Warna ini terlalu kuat untuk menjadi abu-abu. Keseimbangan putih berada di batasnya
develop-status-grey-set = Keseimbangan putih diatur
develop-grey-hint-too-dark = Terlalu gelap
develop-grey-hint-too-bright = Terlalu terang
develop-grey-hint-gray = Sudah abu-abu
develop-grey-hint-colorful = Terlalu berwarna
develop-grey-hint-click = Klik untuk menjadikan abu-abu

# Histogram. The style choices reuse histogram-brightness and the raw RGB token.
develop-histogram-hint = Klik untuk beralih antara warna dan kecerahan
# { $stops } is the raw number of stops above white.
develop-histogram-hint-hdr = Klik untuk beralih antara warna dan kecerahan{ "\u000A" }Di kanan garis terang: sorotan lebih terang dari putih, hingga { $stops ->
    [one] { $stops } stop
   *[other] { $stops } stop
}
# { $kind } is a stable select key (shadows/highlights); { $percent } is the raw
# formatted percentage or dash.
develop-histogram-clipping = { $kind ->
    [shadows] Bayangan
   *[highlights] Sorotan
} { $percent }
develop-histogram-clipping-shadows-hint = Bayangan: bagian foto dengan detail hilang di setidaknya satu kanal warna
develop-histogram-clipping-highlights-hint = Sorotan: bagian foto dengan detail hilang di setidaknya satu kanal warna
develop-histogram-clipping-highlights-hdr-hint = Sorotan: bagian foto yang lebih terang dari yang dapat ditampilkan layar ini

# AI noise removal. The raw fallback problem text goes only through
# technical-details in the localized wrapper.
develop-denoise-toggle = Penghapusan noise AI
develop-denoise-toggle-hint = Untuk foto yang diambil dengan cahaya sedikit. Jaringan neural di komputer ini menghilangkan noise dan menjaga detail. Foto tidak dikirim ke mana pun
develop-denoise-amount = Jumlah
# { $percent } is the raw formatted progress percentage.
develop-denoise-progress = Menghilangkan noise… { $percent }%
develop-error-denoise = Gagal menghilangkan noise: { $technical-details }
develop-status-denoise-fallback = Noise dihilangkan tanpa kartu grafis, yang lebih lambat ({ $technical-details })

# Dodge and burn choices. The stored layer names are raw persisted values and
# are never localized; only the choice labels are.
develop-dodge-burn-title = Cerahkan dan gelapkan
# { $change } is a stable select key (dodge/burn), not display text.
develop-dodge-burn-change = { $change ->
    [dodge] Cerahkan
   *[burn] Gelapkan
}
develop-dodge-burn-dodge-hint = Membuat bagian foto lebih terang
develop-dodge-burn-burn-hint = Membuat bagian foto lebih gelap
develop-dodge-burn-change-label = Ubah
# { $tones } is a stable select key of the reacting brightness range.
develop-dodge-burn-tones = { $tones ->
    [all] Semua nada
    [shadows] Bayangan
    [midtones] Nada tengah
   *[highlights] Sorotan
}
develop-dodge-burn-tones-hint = Bagian mana yang bereaksi, berdasarkan kecerahannya di foto yang belum diedit
develop-dodge-burn-hint = Lukis ulang suatu tempat untuk memperkuatnya. Alt menguranginya.

# Color chart camera profiles. The editable default profile name and the made
# profile's name are raw persisted values and stay verbatim. Unknown chart
# diagnostics appear only as technical details.
develop-chart-new-profile = Profil baru dari bagan warna…
develop-chart-new-profile-hint = Buat profil untuk kamera Anda dari foto bagan warna dengan 24 petak, seperti Calibrite ColorChecker Passport Photo 2
develop-chart-not-found = Tidak ada bagan warna ditemukan. Pindahkan sudut ke petaknya
develop-error-chart-search = Gagal mencari bagan warna: { $technical-details }
develop-chart-title = Profil dari bagan warna
develop-chart-searching = Mencari bagan…
# { $before } and { $after } are the raw formatted average color differences.
develop-chart-difference = Perbedaan warna rata-rata dalam foto ini: { $before } tanpa dan { $after } dengan profil
develop-chart-difference-hint = Diukur pada 24 petak dengan keseimbangan putih dikoreksi (CIEDE2000). Sekitar 1 hampir tidak terlihat
# { $best } is the raw formatted achievable difference.
develop-chart-cast-warning = ⚠ Keseimbangan putih kamera tidak cocok dengan cahaya ini. Jika Anda mengaturnya di kamera dan mengambil foto lagi, perbedaannya dapat menjadi { $best }
# { $kind } is a stable select key of the chart problem, not display text. The
# four domain branches keep the exact warning messages; `other` is for
# unstructured errors and shows the raw diagnostic as technical details.
develop-chart-problem = { $kind ->
    [not-found] ⚠ Bagan tidak ada di tempat ini. Pindahkan sudut ke sudut 24 petak warna
    [too-bright] ⚠ Petak putih terlalu terang untuk diukur. Ambil foto dengan eksposur lebih kecil
    [too-dark] ⚠ Bagan terlalu gelap. Ambil foto dengan eksposur lebih besar
    [unusable] ⚠ Tidak ada profil yang cocok dengan warna ini. Ambil foto dalam cahaya merata tanpa pantulan
   *[other] ⚠ { $technical-details }
}
develop-chart-move-corners = Pindahkan sudut ke sudut 24 petak warna
develop-chart-name = Nama
develop-chart-set-wb = Atur keseimbangan putih
develop-chart-set-wb-hint = Membuat petak abu-abu menjadi abu-abu dalam foto ini
develop-chart-set-exposure = Atur eksposur
develop-chart-set-exposure-hint = Memberi petak abu-abu cahaya yang dipantulkannya, 18% untuk abu-abu tengah
develop-chart-make-profile = Buat profil
develop-chart-find-again = Cari lagi
# { $name } is the raw made-profile name.
develop-chart-profile-made = Profil “{ $name }” dibuat. Anda dapat menyalinnya ke foto lain dalam cahaya ini
# { $kind } is a stable select key of the chart problem, not display text. The
# four domain branches keep "Failed to make the profile: <problem>" exactly;
# `other` shows the raw diagnostic as technical details. This is the status-bar
# operation error, distinct from the canvas warning develop-chart-problem.
develop-error-chart-profile = { $kind ->
    [not-found] Gagal membuat profil: Bagan tidak ada di tempat ini. Pindahkan sudut ke sudut 24 petak warna
    [too-bright] Gagal membuat profil: Petak putih terlalu terang untuk diukur. Ambil foto dengan eksposur lebih kecil
    [too-dark] Gagal membuat profil: Bagan terlalu gelap. Ambil foto dengan eksposur lebih besar
    [unusable] Gagal membuat profil: Tidak ada profil yang cocok dengan warna ini. Ambil foto dalam cahaya merata tanpa pantulan
   *[other] Gagal membuat profil: { $technical-details }
}
# Raw fallback when a non-chart ServiceError has no shared structured mapping.
develop-error-chart-profile-fallback = Gagal membuat profil: { $technical-details }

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
    [standard] Standar
    [neutral] Netral
    [flat] Datar
    [linear] Linear
    [embedded] Dari foto
   *[file] { $name }
}
develop-profile-hint = { $profile ->
    [standard] Warna dan kontras yang cocok dengan kamera
    [neutral] Kontras lebih rendah, dengan lebih banyak detail di area gelap dan terang
    [flat] Kontras sedikit, sebagai awal untuk edit Anda sendiri
    [linear] Cahaya sebagaimana diukur, yang tampak gelap
    [embedded] Profil yang disimpan kamera atau aplikasi lain
   *[file] Profil yang diimpor
}
# { $camera-kind } is "known" with the raw camera name in { $camera }, or "any".
develop-profile-imported-hint = { $camera-kind ->
    [known] Profil impor untuk { $camera }
   *[any] Profil impor untuk kamera apa pun
}

# Copy, paste, reset, and profile choice in the Develop toolbar and the Library
# edits menu. RAW is a technical token.
develop-copy-edits = Salin edit
develop-copy-edits-hint = Salin penyesuaian, look, dan profil kamera foto ini. Bukan lapisan, pangkasan, koreksi lensa, dan perbaikan
develop-paste-edits = Tempel edit
develop-paste-edits-hint = Gunakan penyesuaian yang disalin untuk foto ini
develop-paste-edits-disabled-hint = Salin edit foto lain terlebih dahulu
develop-paste-edits-hint-selection = Gunakan edit yang disalin untuk semua foto yang dipilih
develop-paste-edits-disabled-hint-selection = Salin edit sebuah foto terlebih dahulu
develop-paste-repairs = Tempel perbaikan
develop-use-preset-menu = Gunakan preset
develop-reset-edits = Atur ulang edit…
develop-camera-profile-menu = Profil kamera
develop-camera-profile-disabled-hint = Hanya foto RAW yang memiliki profil kamera
# { $count } is the numeric number of copied settings.
develop-status-copied-settings = Disalin { $count ->
    [one] { $count } pengaturan
   *[other] { $count } pengaturan
}
develop-status-nothing-to-copy = Foto ini tidak memiliki penyesuaian untuk disalin
develop-error-copy-edits = Gagal menyalin penyesuaian: { $technical-details }
develop-status-nothing-to-paste = Tidak ada yang ditempel. Salin edit sebuah foto terlebih dahulu
develop-error-change-edits = Gagal mengubah edit: { $technical-details }
# { $count } is the numeric number of photos being checked.
develop-status-checking-profile = Memeriksa profil kamera untuk { $count ->
    [one] { $count } foto
   *[other] { $count } foto
}…
develop-error-check-profile = Gagal memeriksa profil kamera: { $technical-details }

# The result of a change of edits, mapped from the owned PendingOperation
# descriptor in edit_presets.rs. { $changed }, { $unfit }, and { $failed } are
# numeric arguments with their own plurals; { $unfit-kind } and { $failed-kind }
# are stable select keys ("zero"/"nonzero") that include or omit the complete
# clauses. { $settings } is the numeric number of pasted settings; { $name } is
# the raw camera-profile or preset name.
develop-status-pasted = Ditempel { $settings ->
    [one] { $settings } pengaturan
   *[other] { $settings } pengaturan
} ke { $changed ->
    [one] { $changed } foto
   *[other] { $changed } foto
}{ $unfit-kind ->
    [zero] { "" }
   *[nonzero] { ". " }{ $unfit ->
        [one] { $unfit } foto
       *[other] { $unfit } foto
    } tidak dapat menggunakan profil kamera
}{ $failed-kind ->
    [zero] { "" }
   *[nonzero] { ". " }{ $failed ->
        [one] { $failed } foto
       *[other] { $failed } foto
    } gagal
}
develop-status-profile-used = Profil kamera “{ $name }” digunakan untuk { $changed ->
    [one] { $changed } foto
   *[other] { $changed } foto
}{ $unfit-kind ->
    [zero] { "" }
   *[nonzero] { ". " }{ $unfit ->
        [one] { $unfit } foto
       *[other] { $unfit } foto
    } tidak dapat menggunakan profil kamera
}{ $failed-kind ->
    [zero] { "" }
   *[nonzero] { ". " }{ $failed ->
        [one] { $failed } foto
       *[other] { $failed } foto
    } gagal
}
develop-status-preset-used = “{ $name }” digunakan untuk { $changed ->
    [one] { $changed } foto
   *[other] { $changed } foto
}{ $unfit-kind ->
    [zero] { "" }
   *[nonzero] { ". " }{ $unfit ->
        [one] { $unfit } foto
       *[other] { $unfit } foto
    } tidak dapat menggunakan profil kamera
}{ $failed-kind ->
    [zero] { "" }
   *[nonzero] { ". " }{ $failed ->
        [one] { $failed } foto
       *[other] { $failed } foto
    } gagal
}
develop-status-reset = Diatur ulang { $changed ->
    [one] { $changed } foto
   *[other] { $changed } foto
}{ $unfit-kind ->
    [zero] { "" }
   *[nonzero] { ". " }{ $unfit ->
        [one] { $unfit } foto
       *[other] { $unfit } foto
    } tidak dapat menggunakan profil kamera
}{ $failed-kind ->
    [zero] { "" }
   *[nonzero] { ". " }{ $failed ->
        [one] { $failed } foto
       *[other] { $failed } foto
    } gagal
}
# When nothing changed, the operation does not appear. { $unfit-kind } chooses
# between the two bases; the failed clause follows either.
develop-status-nothing-changed = { $unfit-kind ->
    [zero] Tidak ada yang berubah. Foto sudah tampil seperti itu
   *[nonzero] Tidak ada yang berubah. { $unfit ->
        [one] { $unfit } foto
       *[other] { $unfit } foto
    } tidak dapat menggunakan profil kamera
}{ $failed-kind ->
    [zero] { "" }
   *[nonzero] { ". " }{ $failed ->
        [one] { $failed } foto
       *[other] { $failed } foto
    } gagal
}

# The reset confirmation, with complete title, text, and accept messages.
# { $count } is the numeric number of photos to reset.
develop-reset-question = Atur ulang edit dari { $count ->
    [one] { $count } foto
   *[other] { $count } foto
}?
develop-reset-text = Penyesuaian, lapisan, pangkasan, dan perbaikan dihapus. Riwayat setiap foto di mode Edit menyimpan edit sebelumnya.
develop-reset-accept = Atur ulang edit

# The presets panel and its save and manage dialogs. DialogCancel is shared;
# the action labels are scoped to the Develop dialogs.
develop-presets-title = Preset
develop-save-as-preset = Simpan sebagai preset…
develop-save-as-preset-hint = Simpan penyesuaian dan look untuk foto lain
develop-save-as-preset-disabled-hint = Foto ini tidak memiliki penyesuaian untuk disimpan
develop-rename-or-delete = Ganti nama atau hapus…
develop-no-presets = Tidak ada preset tersimpan
develop-save-preset-title = Simpan sebagai preset
develop-preset-name-hint = Nama
develop-preset-replace-warning = Ini menggantikan preset dengan nama yang sama
develop-action-save = Simpan
develop-action-replace = Ganti
develop-action-rename = Ganti nama
develop-action-delete = Hapus
develop-action-close = Tutup
develop-action-import = Impor…
develop-action-export = Ekspor…
develop-action-export-all = Ekspor semua…
# { $name } is the raw preset name.
develop-status-preset-saved = Preset “{ $name }” disimpan
# { $name } is the raw new preset name.
develop-status-preset-renamed = Preset diganti nama menjadi “{ $name }”
develop-status-preset-name-taken = Sudah ada preset dengan nama ini
develop-error-preset-rename = Gagal mengganti nama preset: { $technical-details }
# { $name } is the raw deleted preset name.
develop-status-preset-deleted = Preset “{ $name }” dihapus
develop-error-import-presets-save = Gagal menyimpan preset impor: { $technical-details }
develop-error-presets-save = Gagal menyimpan preset: { $technical-details }
# A standalone count label beside a preset name in the manage list, formatted
# immediately for that widget, never embedded in a status sentence.
develop-setting-count = { $count ->
    [one] { $count } pengaturan
   *[other] { $count } pengaturan
}

# The shared manage list of preset_dialog.rs.
develop-manage-empty = Tidak ada yang disimpan
develop-rename-disabled-hint = Masukkan nama yang belum digunakan

# Layer templates: the toolbar menu, the dialogs, the reports, and the
# mask-doubt signs. Template names and paths are raw values; raw name lists are
# joined only as raw list values when the status is rendered.
develop-add-layer-template-menu = Tambah templat lapisan
develop-templates-menu = Templat
develop-templates-menu-hint = Gunakan lapisan yang sama di beberapa foto
develop-no-templates = Belum ada templat
develop-save-as-template = Simpan sebagai templat…
develop-save-as-template-hint = Simpan lapisan beserta maskernya untuk digunakan di foto lain
develop-save-as-template-disabled-hint = Foto ini tidak memiliki lapisan
develop-manage-templates = Kelola templat…
# { $count } is the numeric number of layers the template adds.
develop-template-add-hint = Tambah { $count ->
    [one] { $count } lapisan
   *[other] { $count } lapisan
}
# A standalone count label beside a template name in the manage list, formatted
# immediately for that widget, never embedded in a status sentence.
develop-layer-count = { $count ->
    [one] { $count } lapisan
   *[other] { $count } lapisan
}
# { $doubt } is a stable select key of the mask doubt; the click instruction is
# part of the complete hint message, after the line break.
develop-mask-doubt-hint = { $doubt ->
    [painted] Masker ini dilukis untuk foto lain. Periksa apakah cocok
    [found-subject] Ini dicari lagi dalam foto ini. Periksa apakah area yang benar
   *[missing-subject] Tidak ada yang cocok ditemukan dalam foto ini, jadi lapisan disembunyikan. Pilih areanya, lalu tampilkan lapisan
}.{ "\u000A" }Klik untuk menghapus tanda ini.
# { $added } and { $missing } are numeric; { $missing-kind } and { $check-kind }
# are stable select keys ("zero"/"nonzero") for the complete clauses.
develop-status-layers-added = Ditambahkan { $added ->
    [one] { $added } lapisan
   *[other] { $added } lapisan
}{ $missing-kind ->
    [zero] { "" }
   *[nonzero] { ". " }{ $missing ->
        [one] { $missing } lapisan tanpa area yang cocok disembunyikan
       *[other] { $missing } lapisan tanpa area yang cocok disembunyikan
    }
}{ $check-kind ->
    [zero] { "" }
   *[nonzero] { ". " }Periksa masker yang ditandai ⚠
}
develop-layer-templates-title = Templat lapisan
# { $name } is the raw template name.
develop-status-template-saved = Templat “{ $name }” disimpan
# { $name } is the raw new template name.
develop-status-template-renamed = Templat diganti nama menjadi “{ $name }”
# { $name } is the raw deleted template name.
develop-status-template-deleted = Templat “{ $name }” dihapus
develop-status-no-layers-to-save = Tidak ada lapisan untuk disimpan
develop-error-template-save = Gagal menyimpan templat: { $technical-details }
develop-error-templates-save = Gagal menyimpan templat: { $technical-details }
develop-error-templates-import = Gagal mengimpor templat lapisan: { $technical-details }
# { $count } is the numeric number of imported templates; { $path } is the raw
# path; { $renamed-kind } and { $mask-check-kind } are stable select keys;
# { $names } are the raw final template names, joined only at render.
develop-status-templates-imported = Diimpor { $count ->
    [one] { $count } templat
   *[other] { $count } templat
} dari { $path }{ $renamed-kind ->
    [zero] { "" }
   *[nonzero] { ". " }Konflik diganti nama; nama akhir: { $names }
}{ $mask-check-kind ->
    [zero] { "" }
   *[nonzero] { ". " }Periksa masker bertanda ⚠ setelah menerapkannya
}
develop-status-template-gone = Templat tidak disimpan lagi
# { $count } is the numeric number of exported templates; { $path } is raw.
develop-status-templates-exported = Diekspor { $count ->
    [one] { $count } templat
   *[other] { $count } templat
} ke { $path }
develop-error-templates-export = Gagal mengekspor templat lapisan: { $technical-details }
# { $name } is the raw template name.
develop-status-adding-template = Menambahkan “{ $name }”…
# { $name } is the raw template name; { $count } is the numeric photo count.
develop-status-adding-template-to = Menambahkan “{ $name }” ke { $count ->
    [one] { $count } foto
   *[other] { $count } foto
}…
develop-error-add-layers = Gagal menambahkan lapisan: { $technical-details }
# { $changed }, { $check }, and { $failed } are numeric; { $check-kind } and
# { $failed-kind } are stable select keys ("zero"/"nonzero").
develop-status-templates-added = Lapisan ditambahkan ke { $changed ->
    [one] { $changed } foto
   *[other] { $changed } foto
}{ $check-kind ->
    [zero] { "" }
   *[nonzero] { ". " }Periksa masker dari { $check ->
        [one] { $check } foto
       *[other] { $check } foto
    } di mode Edit, yang ditandai ⚠
}{ $failed-kind ->
    [zero] { "" }
   *[nonzero] { ". " }{ $failed ->
        [one] { $failed } foto
       *[other] { $failed } foto
    } gagal
}
# The app-supplied filter name of the native template file dialogs. The default
# filename payloads stay unchanged raw values.
develop-template-file-filter = Templat lapisan
develop-save-template-title = Simpan lapisan sebagai templat
develop-template-name-hint = Nama, seperti Portrait
# { $count } is the raw numeric number of selected layers.
develop-template-only-selected = Hanya yang dipilih ({ $count })
# { $count } is the raw numeric number of all layers.
develop-template-whole-stack = Seluruh tumpukan ({ $count })
develop-template-masks-note = Masker juga disimpan. Subjek, orang, dan langit dicari lagi di setiap foto.
develop-template-replace-warning = Ini menggantikan templat dengan nama yang sama

# The lens panel. Lens names, camera names, and diagnostics are raw values and
# stay verbatim. Unit suffixes (" mm", "f/…") and the numeric slider formats
# stay raw, like the other Develop units. The *-kind arguments are stable
# select keys, so each text is one complete message whose branches a
# translation can reword.
develop-lens-correct = Koreksi lensa
develop-lens-correct-hint = Matikan untuk membandingkan. Pengaturan disimpan.
develop-lens-profile-title = Profil
develop-lens-manual-title = Manual
develop-lens-reset = Atur ulang
develop-lens-fringes-title = Pinggiran di tepi terang
develop-lens-zoom-hint = Perbesar ke 100% untuk menilainya.
develop-lens-applies-hint = Berlaku untuk seluruh foto, sebelum semua lapisan.
# Slider labels shared by the manual group and the profile amounts.
develop-lens-distortion = Distorsi
develop-lens-corners = Sudut
develop-lens-red-cyan = Merah / Cyan
develop-lens-blue-yellow = Biru / Kuning
develop-lens-purple = Ungu
develop-lens-green = Hijau
develop-lens-use-profile = Gunakan profil lensa
develop-lens-use-profile-hint = Dari Lensfun, profil XML impor, atau foto itu sendiri
develop-lens-choose = Pilih lensa…
# The hover text of the Import… button (develop-action-import).
develop-lens-import-hint = Impor profil lensa Lensfun XML atau XML.GZ
develop-lens-source-database = Basis data
develop-lens-source-database-hint = Dari Lensfun, atau dari profil yang Anda impor
develop-lens-source-embedded = Dari foto
# Also the weak text below an embedded profile; same words, one message.
develop-lens-source-embedded-hint = Disimpan dalam foto oleh kamera
# { $name } is the raw detected lens name.
develop-lens-found = Ditemukan: { $name }
develop-lens-photo-contains-profile = Foto berisi profil.
# { $stored-kind } is "known" with the raw stored lens name in { $lens }, or
# "unknown" without one.
develop-lens-not-found = { $stored-kind ->
    [known] Tidak ditemukan dengan pasti: { $lens }
   *[unknown] Foto tidak berisi nama lensa.
}
develop-lens-finished-photo-hint = Banyak kamera sudah mengoreksi foto jadi. Periksa garis lurus terlebih dahulu.
develop-lens-search-hint = Cari, misalnya: 24-70 2.8
# { $source } is a stable select key ("imported"/"lensfun"); { $name } is the
# raw lens name, shown verbatim by both branches.
develop-lens-choice-name = { $source ->
    [imported] { $name } (diimpor)
   *[lensfun] { $name }
}
# { $found-kind } is a stable select key ("none"/"some"/"capped"); { $count }
# and { $shown } are numeric.
develop-lens-search-count = { $found-kind ->
    [none] Tidak ada lensa ditemukan
    [some] { $count } ditemukan
   *[capped] { $shown } dari { $count } ditampilkan
}
develop-lens-focal-length-hint = Panjang fokus
develop-lens-aperture-hint = Diafragma. Diperlukan untuk mengoreksi sudut gelap
# { $profile-kind } is a stable select key ("embedded"/"database").
develop-lens-amount-missing-hint = { $profile-kind ->
    [embedded] Foto tidak berisi ini, atau tidak dalam bentuk yang dikenal
   *[database] Tidak diukur untuk lensa ini
}
develop-lens-remove-fringes = Hapus pinggiran warna
develop-error-lens-correction = Koreksi lensa ini tidak dapat digunakan: { $technical-details }
develop-status-lens-profile-unusable = Profil lensa ini tidak dapat digunakan untuk foto ini
develop-error-lens-profiles-import = Gagal mengimpor profil lensa: { $technical-details }
# The app-supplied filter name of the native lens-profile file dialog.
develop-lens-file-filter = Profil XML Lensfun
develop-status-lens-profile-already-imported = Berkas profil lensa ini sudah diimpor
# The structured import report. { $added } and { $more } are numeric;
# { $renamed-shape } is a stable select key ("none"/"one"/"two"/"three"/
# "more") that selects how many raw old/new name pairs the message shows, so
# no renamed list is flattened into an English string. The string literals
# keep the exact spaces and punctuation of the previous status.
develop-status-lens-profiles-imported = Diimpor { $added ->
    [one] { $added } entri profil lensa
   *[other] { $added } entri profil lensa
}{ $renamed-shape ->
    [none] { "" }
    [one] { "; diganti nama " }“{ $old-1 }” → “{ $new-1 }”
    [two] { "; diganti nama " }“{ $old-1 }” → “{ $new-1 }”, “{ $old-2 }” → “{ $new-2 }”
    [three] { "; diganti nama " }“{ $old-1 }” → “{ $new-1 }”, “{ $old-2 }” → “{ $new-2 }”, “{ $old-3 }” → “{ $new-3 }”
   *[more] { "; diganti nama " }“{ $old-1 }” → “{ $new-1 }”, “{ $old-2 }” → “{ $new-2 }”, “{ $old-3 }” → “{ $new-3 }”, dan { $more } lagi
}

# The look panel. Look and profile names, camera names, and diagnostics are
# raw values and stay verbatim. Camera-profile presentation reuses the shared
# develop-profile-* messages through develop::profile_text.
develop-look-profile-label = Profil kamera
develop-look-profile-label-hint = Bagaimana cahaya yang diukur kamera menjadi warna
# The raw file diagnostic is identified as technical details.
develop-look-profile-not-used = ⚠ Profil tidak digunakan: { $technical-details }
# { $camera } is the raw camera name.
develop-look-default-for-camera = Gunakan untuk foto baru dari { $camera }
# { $group } is a stable select key ("color"/"film"/"cinema"/"black-white"/
# "imported") of the look group, never the translated label.
develop-look-group = { $group ->
    [color] Warna
    [film] Film
    [cinema] Sinema
    [black-white] B&W
   *[imported] Diimpor
}
develop-look-empty-hint = Impor tabel warna (.cube) untuk menggunakannya di sini.
# The hover text of the Import… button (develop-action-import).
develop-look-import-button-hint = Tabel warna (.cube) dan profil kamera (.dcp)
# { $name } is the raw look name; the raw file diagnostic is identified as
# technical details.
develop-look-not-used = ⚠ “{ $name }” tidak digunakan: { $technical-details }
develop-look-amount = Jumlah
# The display name of the tile that stands for the photo without a look. The
# functional name of that synthetic look stays unchanged.
develop-look-none = Tidak ada
# { $look-kind } is "none" or "some" with the raw look name in { $name }.
develop-look-section-title = { $look-kind ->
    [none] Look
   *[some] Look: { $name }
}
develop-look-remove-from-list = Keluarkan dari daftar
# { $name } is the raw shown name of the imported file. This text came from a
# Rust line-continuation literal; the whitespace is byte-identical.
develop-look-remove-hint = Keluarkan “{ $name }” dari daftar. Foto yang menggunakannya tetap seperti adanya, dan Anda dapat mengimpornya lagi
develop-error-look-previews = Gagal menampilkan look: { $technical-details }
develop-error-look-list-store = Gagal menyimpan daftar look: { $technical-details }
develop-error-look-import = Gagal mengimpor look: { $technical-details }
# The structured import status. { $kind } is a stable select key
# ("look"/"profile-camera"/"profile"); { $name } and { $camera } are raw
# values shown verbatim by the branches that use them.
develop-status-look-imported = { $kind ->
    [look] Look “{ $name }” diimpor
    [profile-camera] Profil “{ $name }” diimpor untuk { $camera }
   *[profile] Profil “{ $name }” diimpor
}
# The app-supplied filter name of the native look file dialog.
develop-look-file-filter = Look dan profil kamera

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
develop-layers-add-menu = + Lapisan
develop-layers-add-question = Area mana yang harus diubahnya?
develop-layers-whole-photo = Seluruh foto
develop-layers-add-menu-hint = Tambah lapisan dengan semua penyesuaian, untuk seluruh foto atau bagiannya
develop-layers-action-group = Grup
develop-layers-action-duplicate = Duplikat
develop-layers-action-ungroup = Lepas grup
develop-layers-save-as-template = Simpan sebagai templat…
# The toolbar button hints, combined with their shortcut by shortcut-hint.
develop-layers-group-hint = Kelompokkan lapisan yang dipilih
develop-layers-duplicate-hint = Duplikat lapisan yang dipilih
develop-layers-delete-hint = Hapus lapisan yang dipilih
develop-layers-select-first-hint = Pilih lapisan terlebih dahulu
develop-layers-nodes-toggle = Node
develop-layers-nodes-toggle-hint = Tampilkan lapisan dan masker sebagai node terhubung, untuk memindahkan masker antar lapisan
# Also the hover text of the background node in the node view.
develop-layers-background-hint = Sesuaikan seluruh foto
# Also the plain hover text of the eye button in the node view.
develop-layers-show-hide = Tampilkan atau sembunyikan
# { $collapsed-kind } is a stable select key ("collapsed"/"expanded").
develop-layers-group-visibility-hint = { $collapsed-kind ->
    [collapsed] Tampilkan lapisan dalam grup ini
   *[expanded] Sembunyikan lapisan dalam grup ini
}
develop-layers-color-tag-hint = Ubah warna
develop-layers-move-down-hint = Pindah ke bawah
develop-layers-move-up-hint = Pindah ke atas
# { $modifiers } is the raw formatted command modifier of the platform. The
# newline is byte-identical to the previous literal.
develop-layers-name-hint = Klik dua kali untuk mengganti nama, klik kanan untuk lainnya.{ "\u000A" }{ $modifiers }+klik dan Shift+klik memilih beberapa lapisan.
develop-layers-opacity = Opasitas
develop-layers-blend-mode = Mode campur
# { $count } is the numeric number of layers in the group.
develop-layers-group-count = Grup dengan { $count ->
    [one] { $count } lapisan
   *[other] { $count } lapisan
}
develop-layers-add-for = Tambah lapisan untuk

# The mask section, the mask shape settings, and the brush settings.
develop-layers-add-area-menu = + Area
develop-layers-add-area-hint = Tambah area ke masker lapisan ini
develop-layers-show-mask = Tampilkan masker
develop-layers-show-mask-hint = Warnai area bertopeng merah. Lapisan tanpa perubahan selalu menampilkannya
develop-layers-whole-photo-mask-note = Lapisan mengubah seluruh foto.
develop-layers-edit-mask-hint = Edit masker ini
develop-layers-remove-hint = Keluarkan
develop-layers-feather = Feather
develop-layers-edge-smoothness = Kehalusan tepi
develop-layers-edge-smoothness-hint = Abaikan noise dan tekstur halus dalam rentang kecerahan dan warna
develop-layers-density = Kepadatan
develop-layers-invert = Balik
develop-layers-linear-gradient-note = Seret pegangan pada foto. Efek penuh mulai dari hijau.
develop-layers-radial-gradient-note = Seret pegangan pada foto: hijau memindahkan, merah mengubah ukuran, biru memutar.
develop-layers-brush-paint = Lukis
develop-layers-brush-paint-hint = Tambah ke masker
develop-layers-brush-erase = Hapus
develop-layers-brush-erase-hint = Keluarkan dari masker (atau tahan Alt saat melukis)
develop-layers-brush-clear = Bersihkan
develop-layers-darkest = Tergelap
develop-layers-brightest = Terterang
# Also the smoothness slider of the color range in the area tools.
develop-layers-smoothness = Kehalusan
# Also the pick label of the color range in the area tools.
develop-layers-pick-from-photo = Pilih dari foto
develop-layers-pick-luminance-hint = Klik pada foto untuk memilih kecerahannya di sana
# This text came from a Rust line-continuation literal; the whitespace is
# byte-identical to the previous text.
develop-layers-subject-note = Dipilih berdasarkan warna. Jika ada yang kurang, gambar kotak lain dengan alat Subjek, atau lukis dengan kuas.
# Also the weak note of the people mask in the people tool.
develop-layers-sky-note = Jika ada yang kurang atau berlebih, tambahkan kuas.
develop-layers-brush-size = Ukuran
develop-layers-brush-hardness = Kekerasan
develop-layers-brush-strength = Kekuatan
develop-layers-pen-pressure = Tekanan pena
develop-layers-brush-note = Seret pada foto untuk melukis. [ dan ] mengubah ukuran.

# The area tools: the color range and the canvas note of the active tool.
develop-areas-remove-color-hint = Klik untuk menghapus
develop-areas-pick-color-hint = Klik warna dalam foto. Shift+klik menambah warna lain
develop-areas-tolerance = Toleransi
# { $note } is a stable select key of the canvas note.
develop-canvas-note = { $note ->
    [camera-jpeg] JPEG dari kamera
    [before] Sebelum
    [guides] Gambar garis di sepanjang tepi yang seharusnya vertikal atau horisontal
    [repair] Klik pada noda atau mata merah, atau lukis di atasnya
    [brush-dodge] Lukis untuk membuatnya lebih terang. Alt mengembalikannya
    [brush-burn] Lukis untuk membuatnya lebih gelap. Alt mengembalikannya
    [brush] Lukis. Alt menghapus
    [linear] Seret dari efek penuh ke tempat berakhirnya
    [radial] Seret dari tengah ke tepi
    [luminance] Klik kecerahan untuk memilih
    [range-color] Klik warna untuk memilih. Shift+klik menambah warna lain
    [hue] Klik warna, atau pilih di roda warna
    [subject] Seret kotak di sekitar seluruh subjek
    [mixer-color] Klik warna untuk diubah
    [grey] Klik sesuatu yang seharusnya abu-abu
   *[color-chart] Pindahkan sudut ke sudut 24 petak warna
}

# The people tool and the retouch menu. The part and retouch names that are
# stored as layer names stay raw through parts_name and Retouch::name; these
# selects are the display mapping with stable keys.
# { $part } is a stable select key of a person part.
develop-person-part-name = { $part ->
    [person] Seluruh orang
    [head] Kepala
    [hair] Rambut
    [clothes] Pakaian
    [face-skin] Kulit wajah
    [body-skin] Kulit tubuh
    [eyes] Mata
    [irises] Iris
    [eyebrows] Alis
    [lips] Bibir
   *[teeth] Gigi
}
# { $part } is a stable select key of a person part.
develop-person-part-hint = { $part ->
    [person] Dengan pakaian dan yang dipegangnya
    [head] Rambut, wajah, topi, dan kacamata, tanpa leher
    [hair] Juga janggut, jika panjang
    [clothes] Semua yang dipakainya
    [face-skin] Tanpa mata, alis, dan mulut, misalnya untuk menghaluskannya
    [body-skin] Leher, lengan, tangan, dan kaki
    [eyes] Semua di antara kelopak kedua mata
    [irises] Bagian berwarna kedua mata, dengan pupilnya
    [eyebrows] Kedua alis
    [lips] Tanpa bagian dalam mulut
   *[teeth] Bagian dalam mulut terbuka
}
# Also the "People" menu button of the layers panel.
develop-people-name = Orang
develop-people-retouch-label = Retus
develop-people-remove-blemishes = Hapus noda
develop-people-remove-blemishes-hint = Perbaiki jerawat dan noda kecil di wajah. Setelah itu Anda dapat mengubah setiap perbaikan
develop-people-remove-red-eyes = Hapus mata merah
develop-people-remove-red-eyes-hint = Gelapkan pupil yang merah karena flash
# { $retouch } is a stable select key. The English branches are
# byte-identical to Retouch::name, which stays the stored layer name.
develop-retouch-name = { $retouch ->
    [smooth-skin] Kulit halus
    [brighten-eyes] Cerahkan mata
   *[whiten-teeth] Putihkan gigi
}
# { $retouch } is a stable select key, shared with develop-retouch-name. The
# smooth-skin text came from a Rust line-continuation literal; the whitespace
# is byte-identical.
develop-retouch-hint = { $retouch ->
    [smooth-skin] Tambah lapisan yang membuat kulit lebih merata dan menjaga porinya. Ubah di tab Detail
    [brighten-eyes] Tambah lapisan yang membuat semua mata lebih terang dan jelas
   *[whiten-teeth] Tambah lapisan yang membuat gigi lebih terang dan kurang kuning
}
develop-people-choose = Pilih orang…
develop-people-choose-hint = Cari lagi orang dalam foto ini, untuk memilih hanya beberapa
develop-people-everyone = Semua orang
develop-people-everyone-hint = Pilih bagian ini dari semua orang
develop-people-person-hint = Pilih hanya orang ini. Klik yang lain untuk menambahkannya
# { $number } is the numeric 1-based index of the portrait.
develop-people-person-number = Orang { $number }

# The node view. The window title is display-only; the window keeps the
# stable identity salt "Nodes" in node_view.rs.
develop-nodes-title = Node
develop-nodes-photo = Foto
develop-nodes-look = Look
develop-nodes-result = Hasil
develop-nodes-mask = Masker
develop-nodes-drag-layer-hint = Seret ke lapisan lain untuk mengubah urutan
develop-nodes-drag-mask-hint = Seret ke lapisan lain untuk menggunakannya di sana. Jika lapisan itu memiliki masker, keduanya ditukar
# The node summary wrappers take each part as a complete message or raw value
# in a named argument, so translations reorder the parts instead of
# assembling fragments; a single part needs no wrapper.
develop-nodes-summary-two = { $first } · { $second }
develop-nodes-summary-three = { $first } · { $second } · { $third }
# { $count } is the numeric number of layers in the group.
develop-nodes-layer-count = { $count ->
    [one] { $count } lapisan
   *[other] { $count } lapisan
}
develop-nodes-mask-empty = Kosong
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
    [color] Warna
    [luminosity] Luminans
    [hue] Rona
    [saturation] Saturasi
    [difference] Perbedaan
    [lighter-color] LighterColor
   *[darker-color] DarkerColor
}
# { $combine } is a stable select key of a mask combine mode.
develop-mask-combine-name = { $combine ->
    [add] Tambah
    [subtract] Kurangi
   *[intersect] Irisan
}
# { $shape } is a stable select key of a mask shape or area tool; { $parts }
# is the display name of the people parts, formatted as a complete message
# and used only by the people branch. The English branches are byte-identical
# to shape_name, which stays the stored functional name.
develop-mask-shape-name = { $shape ->
    [linear-gradient] Gradasi linear
    [radial-gradient] Gradasi radial
    [brightness-range] Rentang kecerahan
    [color-range] Rentang warna
    [color-wheel] Roda warna
    [brush] Kuas
    [subject] Subjek
    [people] { $parts }
    [sky] Langit
    [ai-subject] Subjek AI
   *[ai-sky] Langit AI
}

# Statuses of the layers, areas, people, and nodes. Counts are numeric
# arguments with plurals or stable select keys; names are raw values.
# { $count } is the numeric number of deleted layers.
develop-status-layers-deleted = Dihapus { $count ->
    [one] { $count } lapisan
   *[other] { $count } lapisan
}
# { $count } is the numeric number of duplicated layers.
develop-status-layers-duplicated = Diduplikasi { $count ->
    [one] { $count } lapisan
   *[other] { $count } lapisan
}
# { $count } is the numeric number of grouped layers.
develop-status-layers-grouped = Dikelompokkan { $count ->
    [one] { $count } lapisan
   *[other] { $count } lapisan
}
develop-status-group-dissolved = Grup dibubarkan
# { $name } is the raw name of the added layer.
develop-status-layer-added = Lapisan ditambahkan: { $name }
develop-status-looking-for-subject = Mencari subjek…
develop-status-subject-selected = Subjek dipilih. Perbaiki dengan kotak lain atau kuas
develop-status-looking-for-sky = Mencari langit…
develop-status-sky-selected = Langit dipilih. Perbaiki dengan kuas
# Also the label while the people mask searches in the people tool.
develop-status-looking-for-people = Mencari orang…
# { $found-kind } is a stable select key ("none"/"one"/"many"); { $count } is
# the numeric number of faces and is used only by the many branch.
develop-status-faces-found = { $found-kind ->
    [none] Tidak ada wajah ditemukan
    [one] Satu wajah ditemukan
   *[many] { $count } wajah ditemukan
}
develop-status-no-face-found = Tidak ada wajah ditemukan. Periksa apakah yang benar dipilih
# { $name } is the raw stored name of the selected parts.
develop-status-parts-selected = Dipilih: { $name }. Pilih bagian lain di kanan
# { $moved-kind } is a stable select key ("exchanged"/"moved").
develop-status-mask-moved = { $moved-kind ->
    [exchanged] Masker kedua lapisan ditukar
   *[moved] Masker dipindahkan ke lapisan lain
}

# Errors of the layers, areas, people, and nodes. Structured service and task
# errors map at the app boundary; unmapped diagnostics stay raw technical
# details after the colon, byte-identical to the old contexts.
develop-error-layers-delete = Gagal menghapus lapisan: { $technical-details }
develop-error-layers-duplicate = Gagal menduplikasi lapisan: { $technical-details }
develop-error-layers-toggle = Gagal mengalihkan lapisan: { $technical-details }
develop-error-layers-group = Gagal mengelompokkan lapisan: { $technical-details }
develop-error-layers-ungroup = Gagal melepaskan grup: { $technical-details }
# Shared by the layers panel and the node view.
develop-error-layer-toggle = Gagal mengalihkan lapisan: { $technical-details }
# Shared by the layers panel and the node view.
develop-error-layer-move = Gagal memindahkan lapisan: { $technical-details }
develop-error-layer-color-tag = Gagal mengatur tag warna: { $technical-details }
develop-error-layer-thumbnail = Gagal merender gambar mini lapisan: { $technical-details }
develop-error-layer-rename = Gagal mengganti nama lapisan: { $technical-details }
develop-error-layer-opacity = Gagal mengatur opasitas: { $technical-details }
develop-error-layer-blend-mode = Gagal mengatur mode campur: { $technical-details }
develop-error-layer-adjustments = Gagal mengubah penyesuaian: { $technical-details }
develop-error-mask-combine = Gagal mengatur mode gabung: { $technical-details }
develop-error-mask-remove = Gagal mengeluarkan masker: { $technical-details }
develop-error-mask-feather = Gagal mengatur feather: { $technical-details }
develop-error-mask-edge-smoothness = Gagal mengatur kehalusan tepi: { $technical-details }
develop-error-mask-density = Gagal mengatur kepadatan: { $technical-details }
develop-error-mask-invert = Gagal membalik masker: { $technical-details }
# Shared by the layers panel, the area tools, and the people tool.
develop-error-mask-change = Gagal mengubah masker: { $technical-details }
develop-error-mask-clear-strokes = Gagal membersihkan goresan: { $technical-details }
develop-error-mask-add = Gagal menambahkan masker: { $technical-details }
develop-error-layer-add = Gagal menambahkan lapisan: { $technical-details }
develop-error-range-color-pick = Gagal memilih warna rentang: { $technical-details }
# Shared by the area tools and the people tool.
develop-error-nothing-selected = Tidak ada yang dipilih: { $technical-details }
develop-error-nothing-changed = Tidak ada yang berubah: { $technical-details }
develop-error-mask-move = Gagal memindahkan masker: { $technical-details }

# The crop tool. Fixed ratio names are raw numeric readouts in Rust
# ("{long} : {short}"), so only the worded ones are catalog messages.
develop-crop-ratio-label = Rasio
develop-crop-ratio-free = Bebas
develop-crop-ratio-original = Asli
develop-crop-swap = Tukar
develop-crop-swap-hint = Tukar lebar dan tinggi
develop-crop-straighten = Luruskan
develop-crop-perspective-vertical = Vertikal
develop-crop-perspective-horizontal = Horisontal
# The turn buttons keep their icons in the catalog message, so Rust does not
# assemble the icon and the word from fragments.
develop-crop-turn-left = ⟲ Kiri
develop-crop-turn-left-hint = Putar 90° berlawanan arah jarum jam
develop-crop-turn-right = ⟳ Kanan
develop-crop-turn-right-hint = Putar 90° searah jarum jam
develop-crop-flip = Balik
develop-crop-flip-hint = Tukar kiri dan kanan
develop-crop-reset = Atur ulang
develop-crop-reset-hint = Tampilkan seluruh foto sebagaimana diambil
# Shared by the crop and the repair tool.
develop-done = Selesai
develop-crop-done-hint = Tutup alat pangkas (Enter)
develop-crop-straighten-by-lines = Luruskan dengan garis
# { $upright } is a stable select key ("level"/"vertical"/"full"). The hints
# are complete messages: the previous ", by lines that are found in it" suffix
# is part of each branch, not assembled in Rust.
develop-crop-upright-name = { $upright ->
    [level] Rata
    [vertical] Vertikal
   *[full] Penuh
}
develop-crop-upright-hint = { $upright ->
    [level] Hanya putar foto, dengan garis yang ditemukan di dalamnya
    [vertical] Jadikan dinding dan garis vertikal lain sejajar, dengan garis yang ditemukan di dalamnya
   *[full] Jadikan garis vertikal dan horisontal sejajar, dengan garis yang ditemukan di dalamnya
}
develop-crop-draw-lines = Gambar garis
# The previous Rust line-continuation literal is byte-identical here.
develop-crop-draw-lines-hint = Gambar di sepanjang tepi yang seharusnya vertikal atau horisontal. Satu garis memutar foto. Dua sejenis juga mengoreksi perspektif
develop-crop-remove-lines = Hapus garis
develop-crop-remove-lines-hint = Foto tetap seperti adanya
develop-status-crop-line-too-strong = Garis ini memerlukan koreksi yang terlalu kuat
develop-status-looking-for-lines = Mencari garis…
develop-status-photo-straightened = Foto diluruskan

# The repair tool.
develop-error-repairs-place = Gagal menempatkan perbaikan: { $technical-details }
develop-error-repair-move = Gagal memindahkan perbaikan: { $technical-details }
develop-error-repair-source-move = Gagal memindahkan sumber: { $technical-details }
develop-error-nothing-repaired = Tidak ada yang diperbaiki: { $technical-details }
develop-error-repair-delete = Gagal menghapus perbaikan: { $technical-details }
develop-status-repair-deleted = Perbaikan dihapus
develop-error-repair-change = Gagal mengubah perbaikan: { $technical-details }
# { $number } is the raw 1-based index of the selected repair, { $count } the
# raw total number of repairs.
develop-repair-selected = Perbaikan { $number } dari { $count }
develop-repair-new = Perbaikan baru
# { $kind } is a stable select key ("heal"/"clone"/"red-eye").
develop-repair-kind-name = { $kind ->
    [heal] Heal
    [clone] Kloning
   *[red-eye] Mata merah
}
develop-repair-kind-hint = { $kind ->
    [heal] Gunakan struktur bagian lain, dengan warna dan kecerahan di sekitar noda
    [clone] Salin bagian lain sebagaimana adanya
   *[red-eye] Gelapkan pupil merah. Yang lain dalam lingkaran tetap
}
develop-repair-size = Ukuran
develop-repair-softness = Kelembutan
develop-repair-other-source = Sumber lain
develop-repair-other-source-hint = Gunakan bagian lain foto. Anda juga dapat menyeret lingkaran putih
# Combined with its shortcut by shortcut-hint, like the toolbar hints.
develop-repair-delete-hint = Hapus perbaikan ini
develop-repair-delete-all = Hapus semua
develop-error-repairs-delete = Gagal menghapus perbaikan: { $technical-details }
# { $count } is the raw number of deleted repairs. The previous English used
# the plural for every count, also for one; that output stays byte-identical.
develop-status-repairs-deleted = Dihapus { $count } perbaikan
develop-repair-note = Perbaikan mengubah foto di bawah semua lapisan dan penyesuaian.

# The repair search.
develop-repair-search-dust = Debu
develop-repair-search-sensitivity = Sensitivitas
develop-repair-search-dust-hint = Perbaiki noda gelap kecil di area halus, misalnya di langit
develop-repair-search-find-dust = Cari debu
develop-repair-search-skin = Kulit
# The previous Rust line-continuation literal is byte-identical here.
develop-repair-search-blemishes-hint = Perbaiki jerawat dan noda kecil di wajah. Tahi lalat gelap tetap ada. Klik lingkaran untuk mengubah atau menghapus perbaikan
develop-repair-search-find-blemishes = Cari noda
develop-repair-search-eyes = Mata
develop-repair-search-red-eyes-hint = Gelapkan pupil yang merah karena flash. Untuk mengoreksi satu secara manual, pilih Mata merah di atas dan klik
develop-repair-search-find-red-eyes = Cari mata merah
develop-repair-search-all = Semua perbaikan
develop-repair-search-copy = Salin
develop-repair-search-copy-hint = Untuk foto lain dengan debu yang sama. Untuk menempel ke beberapa foto, pilih di Pustaka dan klik kanan salah satunya
develop-repair-search-paste = Tempel
develop-repair-search-paste-hint = Perbaiki tempat yang sama dari sensor kamera dalam foto ini
develop-status-looking-for-dust = Mencari debu…
develop-status-looking-for-blemishes = Mencari noda…
develop-status-looking-for-red-eyes = Mencari mata merah…
develop-status-pasting-repairs = Menempel perbaikan…
develop-status-no-repairs-to-copy = Tidak ada yang disalin. Mata merah berada di tempat lain di foto lain
# { $count } is the raw number of copied repairs.
develop-status-repairs-copied = { $count ->
    [one] Disalin { $count } perbaikan
   *[other] Disalin { $count } perbaikan
}
develop-error-repairs-find = Gagal menemukan perbaikan: { $technical-details }
# The search results are complete messages with raw numeric arguments, so a
# cached status renders again in another catalog. { $outside } is the raw
# number of found repairs without a source; the previous English used no noun
# for it, and that stays byte-identical.
develop-status-no-red-eyes-found = Tidak ada mata merah ditemukan
develop-status-no-red-eyes-found-with-outside = Tidak ada mata merah ditemukan. { $outside } tidak cocok dengan foto ini
develop-status-nothing-new-to-repair = Tidak ada yang baru untuk diperbaiki
develop-status-nothing-new-to-repair-with-outside = Tidak ada yang baru untuk diperbaiki. { $outside } tidak cocok dengan foto ini
develop-status-repairs-added = { $count ->
    [one] Ditambahkan { $count } perbaikan
   *[other] Ditambahkan { $count } perbaikan
}
develop-status-repairs-added-with-outside = { $count ->
    [one] Ditambahkan { $count } perbaikan. { $outside } tidak cocok dengan foto ini
   *[other] Ditambahkan { $count } perbaikan. { $outside } tidak cocok dengan foto ini
}
# { $count } is the raw number of photos to repair.
develop-status-repairing-photos = { $count ->
    [one] Memperbaiki { $count } foto…
   *[other] Memperbaiki { $count } foto…
}
# Shared by pasting into the open photo and into library photos.
develop-error-repairs-paste = Gagal menempel perbaikan: { $technical-details }
# The copy report for library photos. { $changed } is the raw number of
# changed photos, { $outside } of repairs without a source, { $failed } of
# failed photos. Each combination is a complete message; the previous English
# assembled them from fragments.
develop-status-repairs-pasted = { $changed ->
    [one] Diperbaiki { $changed } foto
   *[other] Diperbaiki { $changed } foto
}
develop-status-repairs-pasted-with-outside = { $changed ->
    [one] Diperbaiki { $changed } foto
   *[other] Diperbaiki { $changed } foto
}. { $outside ->
    [one] { $outside } perbaikan
   *[other] { $outside } perbaikan
} tidak cocok
develop-status-repairs-pasted-with-failed = { $changed ->
    [one] Diperbaiki { $changed } foto
   *[other] Diperbaiki { $changed } foto
}. { $failed ->
    [one] { $failed } foto
   *[other] { $failed } foto
} gagal
develop-status-repairs-pasted-with-outside-and-failed = { $changed ->
    [one] Diperbaiki { $changed } foto
   *[other] Diperbaiki { $changed } foto
}. { $outside ->
    [one] { $outside } perbaikan
   *[other] { $outside } perbaikan
} tidak cocok. { $failed ->
    [one] { $failed } foto
   *[other] { $failed } foto
} gagal

# The canvas and its zoom. { $kind } is a stable select key ("fit"/"scale");
# { $percent } is the raw numeric readout, formatted in Rust ("{:.0}") so it
# stays byte-identical; the catalog supplies the wording around it.
develop-canvas-zoom = { $kind ->
    [fit] Sesuai { $percent }%
   *[scale] { $percent }%
}
develop-canvas-zoom-in-hint = Perbesar (roda gulir)
develop-canvas-fit-hint = Sesuaikan dengan jendela (klik dua kali foto)
develop-canvas-zoom-out-hint = Perkecil (roda gulir)
# The empty canvas reuses develop-no-photo-open for its label.
develop-canvas-choose-in-library = Pilih satu di pustaka

# The focus mode. { $name } is the raw stored filename of the shown photo.
# The separator and wording come from the catalog, not from Rust fragments.
develop-focus-opening = { $name }  ·  Membuka…
# { $zoom } is the complete zoom message, formatted as a named argument.
develop-focus-zoom = { $name }  ·  { $zoom }
develop-focus-before = Sebelum
develop-focus-before-hint = Tampilkan foto tanpa edit
develop-focus-compare-hint = Belum diedit di kiri, diedit di kanan
# Combined with its shortcut by shortcut-hint, like the toolbar hints.
develop-focus-show-panels = Tampilkan panel lagi
# { $hint } is the complete shortcut hint, formatted as a named argument; the
# previous Rust concatenation appended " or Esc" to it.
develop-focus-exit = Keluar
develop-focus-exit-hint = { $hint } atau Esc

# The focus points.
develop-focus-points-name = Titik fokus
develop-focus-points-hint = Tampilkan tempat kamera memfokus
develop-focus-points-unavailable = Kamera tidak menyimpan titik fokus dalam foto ini

# The camera JPEG.
develop-camera-jpeg-name = JPEG kamera
develop-camera-jpeg-hint = Tampilkan JPEG buatan kamera, tanpa edit Anda
develop-camera-jpeg-opening = Membuka JPEG…
develop-error-camera-jpeg-cannot-show = JPEG tidak dapat ditampilkan: { $technical-details }
develop-error-camera-jpeg-show = Gagal menampilkan JPEG: { $technical-details }

# The loupe. The "100%" corner label is a pure numeric readout and stays raw.
develop-loupe-hint = Seret untuk melihat bagian lain, atau klik foto
develop-error-loupe-update = Gagal memperbarui tampilan 100%: { $technical-details }

# The filmstrip. All counts and dimensions are raw numbers.
develop-filmstrip-empty = Pustaka tidak menampilkan foto
# { $position } is the raw 1-based position, { $count } the raw number of photos.
develop-filmstrip-position = { $position } dari { $count }
# { $name } is the raw filename, { $variant } the raw copy number.
develop-filmstrip-variant = { $name }, salinan { $variant }
# { $cropped } is a stable select key ("cropped"/"neutral"); { $width } and
# { $height } are the raw pixel dimensions.
develop-filmstrip-size = { $cropped ->
    [cropped] { $width } × { $height }, dipangkas
   *[neutral] { $width } × { $height }
}

# The Develop tool bar. { $tool } is a stable select key of the button name.
# Names with their own messages reuse them: People (develop-people-name),
# Before (develop-focus-before), Compare (library-compare), Undo and Redo
# (library-undo, library-redo).
develop-tool-name = { $tool ->
    [cursor] Kursor
    [repair] Perbaikan
    [gray] Abu-abu
    [brush] Kuas
    [linear] Linear
    [radial] Radial
    [brightness] Kecerahan
    [color] Warna
    [wheel] Roda
    [subject] Subjek
    [dodge] Cerahkan
    [sky] Langit
   *[filmstrip] Strip film
}
# Plain help messages, combined with their shortcut by shortcut-hint.
develop-tool-cursor-help = Pilih lapisan dan seret pegangan masker
develop-tool-repair-help = Hapus debu, noda, dan garis tipis
develop-tool-grey-help = Klik sesuatu yang seharusnya abu-abu netral untuk mengatur keseimbangan putih
develop-tool-dodge-help = Cerahkan dan gelapkan: lukis bagian foto lebih terang atau gelap, sedikit demi sedikit
develop-tool-compare-hint = Tampilan belah: belum diedit di kiri, diedit di kanan. Seret pembatas
develop-tool-filmstrip-hint = Tampilkan foto pustaka di bawah
develop-tool-export-hint = Tambah foto terbuka ke antrean ekspor
develop-tool-export-name = Ekspor
develop-tool-mask-name = Masker
develop-tool-people-select-label = Pilih
# Help messages with the mask suffix. { $command } is the raw formatted COMMAND
# modifier; { $shortcut } is the raw formatted key of the action. The bound and
# unbound variants are separate complete messages, so no prelocalized fragment
# is passed into another sentence. The line break after the first line is part
# of the message, byte-identical to the previous Rust "\n".
develop-tool-brush-help = Lukis area yang diubah lapisan ({ $shortcut }).
    Menambah ke masker lapisan yang dipilih. Jika latar dipilih, ini membuat lapisan ({ $command }+Z menghapusnya).
develop-tool-brush-help-no-shortcut = Lukis area yang diubah lapisan.
    Menambah ke masker lapisan yang dipilih. Jika latar dipilih, ini membuat lapisan ({ $command }+Z menghapusnya).
develop-tool-linear-help = Seret pada foto untuk gradasi dari satu sisi ke sisi lain.
    Menambah ke masker lapisan yang dipilih. Jika latar dipilih, ini membuat lapisan ({ $command }+Z menghapusnya).
develop-tool-radial-help = Seret pada foto untuk gradasi bundar.
    Menambah ke masker lapisan yang dipilih. Jika latar dipilih, ini membuat lapisan ({ $command }+Z menghapusnya).
develop-tool-brightness-help = Klik pada foto untuk memilih semua dengan kecerahan itu.
    Menambah ke masker lapisan yang dipilih. Jika latar dipilih, ini membuat lapisan ({ $command }+Z menghapusnya).
develop-tool-color-help = Klik pada foto untuk memilih semua dengan warna itu.
    Menambah ke masker lapisan yang dipilih. Jika latar dipilih, ini membuat lapisan ({ $command }+Z menghapusnya).
develop-tool-wheel-help = Pilih rentang warna dalam roda warna.
    Menambah ke masker lapisan yang dipilih. Jika latar dipilih, ini membuat lapisan ({ $command }+Z menghapusnya).
develop-tool-subject-help = Gambar kotak di sekitar sesuatu untuk memilihnya.
    Menambah ke masker lapisan yang dipilih. Jika latar dipilih, ini membuat lapisan ({ $command }+Z menghapusnya).
develop-tool-sky-help = Pilih langit, tanpa pantulannya.
    Menambah ke masker lapisan yang dipilih. Jika latar dipilih, ini membuat lapisan ({ $command }+Z menghapusnya).
develop-tool-people-help = Retus orang, atau pilih rambut, kulit, mata, atau bagian lain.
    Memilih menambah ke masker lapisan yang dipilih. Jika latar dipilih, ini membuat lapisan ({ $command }+Z menghapusnya).
develop-tool-mask-help = Warnai masker lapisan yang dipilih merah ({ $shortcut }).
    Lapisan tanpa perubahan selalu menampilkannya.
develop-tool-mask-help-no-shortcut = Warnai masker lapisan yang dipilih merah.
    Lapisan tanpa perubahan selalu menampilkannya.

# Print module. Product names, printer names, paper and photo size names,
# units, and symbolic glyphs are not translated.
print-no-photos = Pilih foto di Pustaka atau buka satu di mode Edit untuk mencetak.
print-photos-not-loaded = Tidak dapat memuat foto yang dipilih.
print-photos-to-print = Foto untuk dicetak:
print-photo-number = Foto { $number }
print-save-as-pdf = Simpan sebagai PDF…
print-print = Cetak
print-presets-title = Preset
print-my-presets = Preset saya
print-save-as-preset = Simpan sebagai preset…
print-save-as-preset-hint = Simpan pengaturan saat ini untuk digunakan lagi
# { $name } is the raw preset name.
status-print-preset-deleted = Preset cetak “{ $name }” dihapus
error-print-presets-save = Gagal menyimpan preset: { $technical-details }
status-print-preset-saved = Preset cetak “{ $name }” disimpan
print-preset-new-name = Nama baru dari “{ $name }”
print-preset-name-label = Nama preset
print-preset-name-taken = Preset lain memiliki nama ini
status-print-preset-renamed = Preset cetak diganti nama menjadi “{ $name }”
print-printer = Printer
print-no-printers = Tidak ada printer ditemukan. Simpan sebagai PDF.
print-choose-printer = Pilih printer
print-printer-default = { $name } (bawaan)
print-copies = Salinan:
print-layout = Tata letak
print-template = Templat
print-layout-template = { $template ->
    [single-image] Gambar Tunggal
    [contact-sheet] Lembar Kontak
   *[picture-package] Paket Gambar
}
print-rotate-to-fit = Putar agar muat
print-alignment = Perataan
print-alignment-value = { $alignment ->
   *[center] Tengah
    [top-left] Kiri atas
}
# Widget prefixes keep their trailing space inside a string literal.
print-rows-prefix = { "Baris: " }
print-columns-prefix = { "Kolom: " }
print-spacing-prefix = { "Spasi: " }
print-cells = Sel:
print-cell-size = { $width }×{ $height } mm
print-add-cell = + Tambah sel
print-page = Halaman
print-paper = Kertas
print-paper-custom = Kustom
print-orientation = Orientasi
print-orientation-value = { $orientation ->
   *[portrait] Potret
    [landscape] Lanskap
}
print-margins = Margin (mm):
print-margin-side = { $side ->
    [top] { "T " }
    [right] { "R " }
    [bottom] { "B " }
   *[left] { "L " }
}
print-output = Keluaran
print-dpi-prefix = { "DPI: " }
print-sharpening = Penajaman
print-sharpening-value = { $preset ->
    [none] Tidak ada
    [print-glossy] Cetak glossy
    [print-matte] Cetak matte
   *[screen] Layar
}
print-sharpening-amount = Jumlah
print-nothing-to-preview = Tidak ada untuk dipratinjau.
print-page-of = Halaman { $current } dari { $total }
print-guides = Panduan
print-choose-printer-first = Pilih printer terlebih dahulu.
print-printer-gone = Printer tidak ada. Pilih yang lain.
print-file-filter-pdf = PDF
print-preset-changed-label = { "* " }{ $name }
print-preset-update = Perbarui dengan pengaturan saat ini
print-preset-rename-menu = Ganti nama…
print-preset-changed-hint = Pengaturan berubah sejak itu. Klik untuk menggunakan preset lagi.
print-preset-apply-hint = Klik untuk menerapkan preset ini

# Export module. Format and color space names, paths, and units are not translated.
export-format-dng = DNG (salin asli)
export-format-unknown = Tidak diketahui
export-overwrite-policy = { $policy ->
   *[ask] Tanya
    [rename] Ganti nama
    [skip] Lewati
    [overwrite] Timpa
}
export-status-wait-finished = Tunggu hingga ekspor saat ini selesai, atau hentikan
export-status-dropped = { $count ->
    [one] { $count } foto dari sebelumnya, tanpa berkas: tidak diantre lagi
   *[other] { $count } foto dari sebelumnya, tanpa berkas: tidak diantre lagi
}
export-status-preset-missing = Preset ekspor “{ $name }” proyek tidak ada lagi
# { $filename } is raw. { $copy-kind } is zero or nonzero and gates the raw
# { $copy } variant number. { $project-kind } is same or different.
export-status-queued = { $filename }{ $copy-kind ->
    [zero] { "" }
   *[nonzero] , salinan { $copy }
} ditambahkan ke antrean ekspor: { $count ->
    [one] { $count } foto
   *[other] { $count } foto
}{ $project-kind ->
    [same] { "" }
    [folder] . Proyek foto pertama menentukan folder dan tanda air
   *[different] . Proyek foto pertama menentukan tanda air
}
export-status-queued-already = { $filename }{ $copy-kind ->
    [zero] { "" }
   *[nonzero] , salinan { $copy }
} sudah ada di antrean ekspor
export-status-left-over = { $count ->
    [one] { $count } foto tersisa dari ekspor terakhir. Kosongkan antrean untuk mengekspor yang lain
   *[other] { $count } foto tersisa dari ekspor terakhir. Kosongkan antrean untuk mengekspor yang lain
}
export-queue-header = { $count ->
    [one] { $count } foto diantre
   *[other] { $count } foto diantre
}
export-queue-clear = Kosongkan
export-queue-empty = Tidak ada foto diantre. Pilih Ekspor di mode Edit atau Pustaka.
export-queue-remove-hint = Keluarkan dari antrean. Foto tetap di pustaka
export-queue-photo-label-copy = { $filename }, salinan { $number }
export-action-publish = Terbitkan…
export-action-export-and-publish = Ekspor dan terbitkan…
export-action-publish-hint = Meminta galeri dan yang boleh dilakukan pengunjung terlebih dahulu
export-action-not-ready-hint = Antre foto dan pilih tempat menyimpannya terlebih dahulu
export-action-export = Ekspor
export-action-export-hint = Ekspor foto yang diantre
export-camera-jpeg = JPEG kamera dari pasangan RAW+JPEG
export-camera-jpeg-publish-hint = Menerbitkan JPEG buatan kamera, tanpa edit Anda
export-camera-jpeg-hint = Mengekspor JPEG buatan kamera, tanpa edit Anda, tetapi dengan semua pengaturan di bawah. Foto lain diekspor seperti biasa.
export-camera-jpeg-disabled-hint = Salinan dari asli selalu berupa berkas RAW
export-watermark = Tanda air
export-file = Berkas
export-format = Format
export-quality = Kualitas
export-lossless = Lossless
export-lossless-hint = Menjaga setiap piksel apa adanya. Berkas jauh lebih besar
export-bit-depth = Kedalaman bit
export-bit-depth-value = { $depth ->
    [bits-8] 8 bit
   *[bits-16] 16 bit
}
export-hdr-color-space-hint = Ruang warna: Rec. 2020, 10 bit
export-hdr-jpeg-hint = Berkas juga berisi foto biasa, sehingga tampil benar di mana pun. Aplikasi dan layar dengan HDR menampilkan sorotan lebih terang (Ultra HDR, ISO 21496-1).
export-hdr-avif-hint = Berkas hanya berisi foto lebih terang (HDR10). Aplikasi tanpa HDR dapat menampilkannya terlalu gelap atau terlalu terang. Berkas JPEG tampil benar di mana pun.
export-hdr = HDR: sorotan lebih terang dari putih
export-hdr-disabled-hint = Pilih ruang warna, bukan profil Anda sendiri, terlebih dahulu
export-color-space = Ruang warna
export-profile = Profil…
export-profile-hint = Gunakan berkas ICC untuk RGB atau CMYK, misalnya milik lab cetak Anda.
export-intent = Maksud
export-intent-hint = Apa yang terjadi pada warna yang tidak dapat dicetak. Perseptual memampatkan semua warna agar muat, dan colorimetrik relatif hanya memotongnya. Profil tanpa tabel selalu melakukan yang terakhir.
export-status-cmyk-profile = Profil ini untuk CMYK. Berfungsi dengan berkas JPEG dan TIFF
error-export-profile = Profil tidak dapat digunakan: { $technical-details }
export-size = Ukuran
export-resize = Ubah ukuran
export-enlarge-hint = Foto yang lebih kecil dari ukuran pilihan mendapat detail baru dari jaringan di komputer ini, hingga empat kali lebarnya. Memakan waktu beberapa detik untuk setiap foto dengan kartu grafis, dan beberapa menit tanpanya
export-enlarge-no-size = Pilih ukuran untuk memperbesar foto
export-sharpen-for = Tajamkan untuk
export-sharpen-preset = { $preset ->
    [off] Nonaktif
    [screen] Layar
    [print-glossy] Cetak glossy
   *[print-matte] Cetak matte
}
export-amount = Jumlah
export-metadata = Metadata
export-metadata-copy-hint = Salinan dari asli menyimpan semua metadatanya, termasuk bidang kustom dan lokasi. Pilihan metadata ekspor tidak diterapkan.
error-export-metadata-fields = Gagal mendaftar bidang metadata kustom: { $technical-details }
export-metadata-include = Sertakan
export-metadata-choice = { $choice ->
   *[all] Semua
    [none] Tidak ada
    [custom] Kustom
}
export-metadata-camera = Kamera, eksposur, dan tanggal
export-metadata-location = Lokasi (GPS)
export-metadata-description = Judul dan keterangan
export-metadata-comments = Komentar
export-metadata-copyright = Hak cipta dan pembuat
export-metadata-keywords = Kata kunci
export-metadata-rating = Rating dan label warna
export-metadata-edits = Edit Lumenark
export-metadata-edits-hint = Orang lain dapat melihat cara Anda mengedit foto
export-metadata-custom-fields = Bidang metadata kustom
export-metadata-no-custom-fields = Belum ada bidang kustom. Anda dapat menambahkannya di Pengaturan, pada halaman Metadata.
export-metadata-select-all = Pilih semua
export-metadata-select-none = Kosongkan pilihan
export-watermark-copy-hint = Salinan dari asli tidak memiliki tanda air.
export-watermark-project-hint = Proyek foto ini memiliki tanda air sendiri, yang digunakan.
export-save-to = Simpan ke
export-destination = { $destination ->
    [folder] Satu folder
    [library-folders] Folder seperti di Pustaka
   *[originals] Di samping asli
}
export-destination-library-folders-hint = Setiap foto masuk ke folder seperti folder virtualnya, di dalam folder pilihan. Foto di beberapa folder virtual diekspor sekali.
export-destination-originals-hint = Setiap foto masuk ke folder asalnya. Berkas di sana tidak pernah diganti.
export-if-file-exists = Jika berkas ada
export-folder = Folder
export-choose-folder = Pilih…
export-no-folder-chosen = Tidak ada folder dipilih
export-only-for-project = Hanya untuk foto ini, karena proyeknya memiliki folder sendiri di disk.
# { $kind } is full, long-edge, width, height, or percent. { $pixels } and
# { $percent } are raw numbers; the unused one is 0.
export-resize-label = { $kind ->
    [full] Resolusi penuh
    [long-edge] Sisi panjang { $pixels } px
    [width] Lebar { $pixels } px
    [height] Tinggi { $pixels } px
   *[percent] { $percent }% dari ukuran
}
export-own-size-long-edge = Sisi panjang…
export-own-size-width = Lebar…
export-own-size-height = Tinggi…
export-own-size-percent = Persentase…
export-resize-drag-hint-enlarged = Klik untuk memasukkan angka, atau seret. Foto lebih kecil diperbesar dengan AI
export-resize-drag-hint-not-enlarged = Klik untuk memasukkan angka, atau seret. Foto lebih kecil tidak diperbesar

# Export run: photo states, progress, summaries, and errors. Paths and stored
# failure reasons are raw data and are not translated.
export-state-waiting = Menunggu
export-state-not-exported = Tidak diekspor
export-state-stopped-hint = Ekspor dihentikan
export-state-exporting = Mengekspor…
export-state-exported = Diekspor
export-state-skipped-hint = Berkas ada: { $path }
export-state-skipped = Dilewati
export-state-failed = Gagal
export-status-exported-file = Diekspor: { $path }
export-status-skipped-file = Tidak diekspor, berkas ada: { $path }
# { $start } is stopped or finished. Each *-kind is zero or nonzero and gates
# its raw count argument.
export-status-summary = { $start ->
    [stopped] Ekspor dihentikan
   *[finished] Ekspor selesai
}: { $written } diekspor{ $skipped-kind ->
    [zero] { "" }
   *[nonzero] , { $skipped } dilewati
}{ $failed-kind ->
    [zero] { "" }
   *[nonzero] , { $failed } gagal
}{ $remaining-kind ->
    [zero] { "" }
   *[nonzero] , { $remaining } tidak diekspor
}
export-progress-photos = { $done } dari { $total }
export-progress-enlarging = { $done } dari { $total }, memperbesar { $percent }%
error-export-failed = Ekspor gagal: { $technical-details }
error-export-folder-missing = Ekspor gagal: folder { $path } tidak ditemukan. Hubungkan drive-nya atau pilih yang lain
export-status-exporting = { $count ->
    [one] Mengekspor { $count } foto…
   *[other] Mengekspor { $count } foto…
}
export-stopping = Menghentikan…
export-stop = Hentikan ekspor
export-show = Tampilkan
export-continue = Lanjutkan ekspor
export-continue-hint = Ekspor sisanya dengan pengaturan dan nama yang sama
export-left-to-export = { $count ->
    [one] { $count } foto tersisa untuk diekspor
   *[other] { $count } foto tersisa untuk diekspor
}
error-export-queue-save = Gagal menyimpan antrean ekspor: { $technical-details }
export-stopping-after-current = Menghentikan setelah foto saat ini…
export-cancel-hint = Berhenti setelah foto saat ini, atau saat diperbesar. Berkas yang sudah diekspor tetap ada
export-retry-failed = Coba lagi { $count } yang gagal
export-retry-remaining = Ekspor { $count } yang tersisa
export-retry-hint = Melewati foto yang selesai. Menggunakan pengaturan di atas

# Export presets. Preset names, watermark text, and folder paths are raw data.
export-preset-summary-camera-jpeg = JPEG dari pasangan RAW+JPEG
export-preset-summary-enlarges = Foto lebih kecil diperbesar dengan AI
export-preset-summary-watermark = Tanda air: { $text }
export-preset-summary-destination = { $destination ->
    [folder] Simpan ke: Satu folder
    [library-folders] Simpan ke: Folder seperti di Pustaka
   *[originals] Simpan ke: Di samping asli
}
export-preset-summary-folder = Folder: { $folder }
# Service-owned built-in Export presets use stable owner-side kinds. The raw
# persisted names and descriptions are not these display messages.
export-builtin-preset-name = { $preset ->
    [original] Asli
    [instagram] Instagram
    [web] Web
    [web-webp] Web (WebP)
    [print] Cetak
    [print-jpeg] Cetak (JPEG)
    [email] Email
   *[dng-archive] DNG (Arsip)
}
export-builtin-preset-description = { $preset ->
    [original] Resolusi penuh, kompresi minimal
    [instagram] JPEG 1080px, dioptimalkan untuk media sosial
    [web] JPEG 2048px untuk galeri web
    [web-webp] WebP 2048px untuk peramban modern
    [print] TIFF 16-bit resolusi penuh dalam Adobe RGB
    [print-jpeg] JPEG q95 resolusi penuh dalam Adobe RGB
    [email] JPEG 1024px untuk berbagi
   *[dng-archive] Salin berkas RAW asli sebagai DNG
}
export-presets-title = Preset
export-my-presets = Preset saya
export-no-presets = Belum ada. Pilih pengaturan di kanan dan simpan.
export-save-as-preset = Simpan sebagai preset…
export-save-as-preset-hint = Simpan pengaturan di kanan untuk digunakan lagi
status-export-preset-deleted = Preset ekspor “{ $name }” dihapus
error-export-presets-save = Gagal menyimpan preset: { $technical-details }
status-export-preset-saved = Preset ekspor “{ $name }” disimpan
export-preset-new-name = Nama baru dari “{ $name }”
export-preset-name-label = Nama preset
export-preset-destination-hover = { $destination ->
    [folder] Satu folder
    [library-folders] Folder seperti di Pustaka
   *[originals] Di samping asli
}: { $folder }
export-preset-include-destination = Sertakan tempat menyimpan
export-preset-name-taken = Preset lain memiliki nama ini
status-export-preset-renamed = Preset ekspor diganti nama menjadi “{ $name }”
error-export-preset-rename = Gagal mengganti nama preset: { $technical-details }
export-preset-update = Perbarui dengan pengaturan saat ini
export-preset-rename-menu = Ganti nama…
export-preset-changed-label = { "* " }{ $name }
export-preset-changed-hint = Pengaturan berubah sejak itu. Klik untuk menggunakan preset lagi.

# Galleries and publishing. Gallery names, Hub addresses, links, dates, and
# watermark text are raw data and are not translated.
gallery-link-end = { $end ->
    [week] Dalam 7 hari
    [month] Dalam 30 hari
    [three-months] Dalam 90 hari
    [year] Dalam setahun
   *[date] Pada tanggal
}
gallery-visitors-may = Pengunjung boleh
gallery-rights = { $rights ->
   *[view] Lihat
    [comment] Komentar
    [comment-and-rate] Komentar dan rating
}
gallery-rights-view-hint = Melihat foto. Tidak ada yang dapat mengeditnya.
gallery-rights-comment-hint = Melihat foto dan menulis komentar. Tidak ada yang dapat mengeditnya.
gallery-rights-comment-and-rate-hint = Melihat foto, menulis komentar, dan memberi bintang serta tanda warna. Tidak ada yang dapat mengeditnya.
gallery-bring-back = Bawa kembali ke Lumenark
gallery-bring-back-comments = Komentar
gallery-bring-back-comments-disabled = Pengunjung tidak boleh mengomentari
gallery-bring-back-ratings = Bintang dan warna
gallery-bring-back-ratings-disabled = Pengunjung tidak boleh memberi rating
gallery-link-ends = Tautan berakhir
# The order of year, month, and day must stay.
gallery-date-hint = YYYY-MM-DD
gallery-date-invalid = Masukkan hari di masa depan, seperti 2027-01-31
gallery-publish-heading = { $count ->
    [one] Terbitkan { $count } foto
   *[other] Terbitkan { $count } foto
}
gallery-watermark-value = “{ $text }”
gallery-watermark-none = Tidak ada. Pengunjung dapat mengunduh gambar tanpanya
gallery-publish = Terbitkan
gallery-publish-disabled-hint = Masukkan nama dan akhir tautan terlebih dahulu
gallery-section = Galeri
gallery-new-gallery = Galeri baru
gallery-name = Nama
gallery-name-hint = Pengunjung melihatnya
gallery-send-with = Kirim bersama foto
gallery-send-with-hint = Yang lain tetap di komputer ini. Ini tidak dapat diubah nanti.
gallery-metadata-title = Judul
gallery-metadata-caption = Keterangan
gallery-metadata-capture-time = Waktu pengambilan
gallery-metadata-camera = Kamera dan eksposur
gallery-metadata-copyright = Pembuat dan hak cipta
gallery-metadata-copyright-hint = Di dalam gambar. Galeri tidak menampilkannya
gallery-metadata-location = Lokasi
gallery-metadata-location-hint = Pengunjung dapat melihat tempat foto diambil
# { $rights } is a stable key: view, comment, or comment-and-rate. { $end } is
# the raw formatted end date.
gallery-existing-terms = Pengunjung boleh: { $rights ->
    [view] Lihat
    [comment] Komentar
   *[comment-and-rate] Komentar dan rating
}. Tautan berakhir pada { $end }.
gallery-existing-location-shown = Galeri ini menampilkan lokasi fotonya.
gallery-existing-location-not-shown = Galeri ini tidak menampilkan lokasi fotonya.
gallery-existing-photos-hint = Foto yang sudah ada di galeri ini mendapat gambar baru dan menyimpan komentarnya. Judul dan metadata lain tetap seperti saat diterbitkan.
gallery-estimate-now = Anda dapat terus bekerja sementara foto dikirim.
gallery-estimate-minutes = { $minutes ->
    [one] Ini memakan waktu sekitar satu menit jika Hub memiliki batas permintaan biasa. Anda dapat terus bekerja, dan menutup Lumenark. Ini berlanjut pada mulai berikutnya.
   *[other] Ini memakan waktu sekitar { $minutes } menit jika Hub memiliki batas permintaan biasa. Anda dapat terus bekerja, dan menutup Lumenark. Ini berlanjut pada mulai berikutnya.
}
gallery-export-to = Ekspor ke
gallery-export-to-choice = { $choice ->
   *[files] Berkas
    [gallery] Galeri
    [both] Keduanya
}
gallery-show-galleries = Tampilkan galeri
gallery-pictures = Gambar galeri
gallery-colors-hint = Warna adalah sRGB. Asli tidak pernah dikirim ke galeri.
gallery-status-watermark-location = Tanda air ada di modul Ekspor di kanan
error-gallery-edits-save = Foto tidak diterbitkan, karena edit tidak dapat disimpan: { $technical-details }
gallery-status-connect-hub = Hubungkan ke Lumenark Hub terlebih dahulu
error-gallery-publish = Foto tidak diterbitkan: { $technical-details }
status-gallery-added = { $count ->
    [one] { $count } foto
   *[other] { $count } foto
} ditambahkan ke galeri “{ $name }”

# Gallery window. Dates and server addresses are raw data.
gallery-state-publishing = { $count ->
    [one] Menerbitkan, { $count } foto tersisa
   *[other] Menerbitkan, { $count } foto tersisa
}
gallery-state-not-finished = Belum selesai
gallery-state-ended = Tautan telah diakhiri
gallery-state-link-ended-on = Tautan berakhir pada { $end }
gallery-state-link-works-until = Tautan berlaku hingga { $end }
# { $photos } and { $feedback } are raw counts. { $rights } is a stable key:
# view, comment, or comment-and-rate. { $feedback-kind } is zero or nonzero.
gallery-row-summary = { $photos ->
    [one] { $photos } foto
   *[other] { $photos } foto
} · Pengunjung boleh: { $rights ->
    [view] Lihat
    [comment] Komentar
   *[comment-and-rate] Komentar dan rating
}{ $feedback-kind ->
    [zero] { "" }
   *[nonzero] { " · " }{ $feedback ->
        [one] Satu komentar atau rating
       *[other] { $feedback } komentar dan rating
    }
}
gallery-copy-link = Salin tautan
gallery-open = Buka
gallery-stop-publishing = Berhenti menerbitkan
gallery-continue = Lanjutkan
gallery-change-terms = Ubah…
gallery-change-terms-hint = Apa yang boleh dilakukan pengunjung, dan kapan tautan berakhir
gallery-change-terms-disabled-hint = Mungkin setelah tautan ada
gallery-end-link = Akhiri tautan…
gallery-give-up = Batalkan…
gallery-hide-photos = Sembunyikan foto
gallery-photos = Foto
gallery-retry-failed = Coba lagi { $count } yang gagal
gallery-retry-hint = Menggunakan edit saat ini
gallery-take-out = Keluarkan…
gallery-take-out-disabled-hint = Berhenti menerbitkan terlebih dahulu
gallery-status-ended = Galeri telah diakhiri. Pengunjung tidak dapat membukanya lagi
error-gallery-store-change = Gagal menyimpan perubahan galeri: { $technical-details }
gallery-window-title = Galeri
gallery-no-galleries = Belum ada galeri.
gallery-no-galleries-hint = Pilih “Galeri” di modul Ekspor untuk menerbitkan foto.
gallery-on-server = Di { $server }
gallery-other-computers = Dari komputer lain
gallery-other-computers-hint = Nama, tautan, dan fotonya hanya dikenal di sana.
gallery-share-dates = Dibuat pada { $created }, berakhir pada { $ends }
gallery-question-end-title = Akhiri “{ $name }”?
gallery-question-end-body = Pengunjung tidak dapat membuka galeri lagi. Ini tidak dapat diurungkan, tetapi Anda dapat menerbitkan foto lagi dengan tautan baru.
gallery-question-end-accept = Akhiri
gallery-question-end-share-title = Akhiri tautan ini?
gallery-question-end-share-body = Pengunjung tidak dapat membuka galeri lagi. Ini tidak dapat diurungkan.
gallery-question-end-share-accept = Akhiri tautan
gallery-question-take-out-title = Keluarkan foto ini dari galeri?
gallery-question-take-out-body = Pengunjung tidak lagi melihatnya. Foto tetap di pustaka Anda.
gallery-question-take-out-accept = Keluarkan
gallery-change-title = Ubah galeri

# Publishing notices, progress, and errors. Gallery names and Hub reasons are
# raw data.
publishing-notice-published = “{ $name }” diterbitkan
publishing-notice-not-finished = “{ $name }” belum selesai
error-galleries-read = Gagal membaca galeri: { $technical-details }
error-gallery-read = Gagal membaca galeri: { $technical-details }
error-publishing-failed = Penerbitan gagal: { $technical-details }
error-publishing-stop = Gagal berhenti menerbitkan: { $technical-details }
error-publishing-pause-backup = Gagal menjeda galeri cadangan: { $technical-details }
publishing-stop-hint = Anda dapat melanjutkan nanti, di bawah “Galeri” dalam menu
publishing-progress = { $done } dari { $total }
publishing-continues-in = Berlanjut dalam { $seconds } s
publishing-publishing = Menerbitkan
publishing-hide-message = Sembunyikan pesan ini

# Shared shell controls and Settings child pages in this increment.
action-reset = Atur ulang
action-export = Ekspor…
action-import = Impor…
# { $name } is the freshly rendered section title, not a cached fragment.
section-reset-hint = Urungkan perubahan di { $name }
settings-name-label = Nama

# Appearance and theme settings. Theme names, paths, and file values are raw data.
theme-title = Tema
theme-save-as = Simpan sebagai…
theme-save-as-hint = Simpan tampilan saat ini dengan satu nama
# { $name } is the raw built-in or user theme name.
theme-reset-hint = Kembali ke “{ $name }”
theme-update = Perbarui
# { $name } is the raw built-in or user theme name.
theme-update-hint = Simpan tampilan saat ini di “{ $name }”
theme-rename = Ganti nama…
theme-delete-hint = Tampilan saat ini tetap ada
theme-export-hint = Simpan tampilan saat ini sebagai berkas untuk komputer lain
theme-import-hint = Tambah tema dari berkas, lalu gunakan
theme-name-hint = Nama
theme-save-anyway = Simpan saja
theme-name-disabled-hint = Pilih nama yang tidak dimiliki tema lain
theme-faint-warning = ⚠ Beberapa teks terlalu samar untuk dibaca dengan mudah. Lihat daftar di bawah.
# { $name } is the raw built-in or user theme name.
status-theme-saved = Tema “{ $name }” disimpan
# { $name } is the raw new theme name.
status-theme-renamed = Tema diganti nama menjadi “{ $name }”
# { $name } is the raw deleted theme name.
status-theme-deleted = Tema “{ $name }” dihapus
error-themes-save = Gagal menyimpan tema: { $technical-details }
# { $path } is the raw export destination.
status-theme-exported = Diekspor ke { $path }
error-theme-export = Gagal mengekspor tema: { $technical-details }
error-theme-import = Gagal mengimpor tema: { $technical-details }
# { $name } is the raw imported theme name.
status-theme-imported = Tema “{ $name }” diimpor
theme-file-filter = Tema
theme-accent-color = Warna aksen
theme-choose-color-hint = Pilih warna apa pun
theme-other-color = Lainnya
theme-around-photo = Di sekitar foto
theme-around-photo-hint = Hanya abu-abu, karena rona akan mengubah cara Anda melihat warna
theme-spacing = Spasi
# { $density } is a stable select key, not display text.
theme-density = { $density ->
    [comfortable] Nyaman
   *[compact] Ringkas
}
theme-text-size = Ukuran teks
# { $size } is the raw base-10 percentage, without locale-specific grouping.
theme-text-size-value = { $size } %
# { $key } is the technical platform modifier token.
theme-text-size-shortcut = Atau tekan { $key } dengan +, −, atau 0
theme-legibility = Keterbacaan
# { $ratio } is pre-rounded by the app to preserve the legacy display exactly.
theme-contrast-ratio = { $ratio } banding 1
theme-contrast-good = Baik
theme-contrast-too-faint = ⚠ Terlalu samar
theme-contrast-minimum = Kontras setidaknya 4,5 banding 1.
# { $accent } is a stable service descriptor key, not display text.
theme-accent-name = { $accent ->
    [orange] Oranye
    [yellow] Kuning
    [green] Hijau
    [teal] Teal
    [blue] Biru
    [violet] Violet
   *[pink] Merah muda
}
# { $gray } is a stable app descriptor key, not display text.
theme-gray-name = { $gray ->
    [black] Hitam
    [near-black] Hampir hitam
    [dark-gray] Abu-abu gelap
    [middle-gray] Abu-abu tengah
    [light-gray] Abu-abu terang
   *[white] Putih
}
# { $contrast } is a stable service descriptor key, not display text.
theme-contrast-name = { $contrast ->
    [text-on-panels] Teks pada panel
    [secondary-text-on-panels] Teks sekunder pada panel
    [accent-on-panels] Warna aksen pada panel
   *[text-on-accent] Teks pada warna aksen
}

# Custom metadata fields and templates. Names, namespaces, and values are raw data.
custom-fields-description = Bidang untuk informasi yang tidak memiliki tempat lain, seperti klien atau nomor pekerjaan. Isi di samping foto di Pustaka. Bidang ini juga bagian dari sidecar XMP, dan dari ekspor dengan semua metadata.
custom-fields-library-unavailable = Pustaka tidak tersedia.
custom-field-new-name-hint = Nama bidang baru
custom-field-delete-hint = Hapus bidang ini
custom-field-delete-disabled-hint = Foto atau templat menggunakan bidang ini, atau pernah. Anda hanya dapat mengganti namanya.
custom-field-not-used = Tidak digunakan
# { $source } is the raw field namespace.
custom-field-not-used-from-source = Tidak digunakan, dari { $source }
# { $count } is numeric and { $source } is the raw field namespace.
custom-field-used-from-source = { $count ->
    [one] { $count } foto
   *[other] { $count } foto
}, dari { $source }
# { $id } is the raw stable custom-field identifier in a diagnostic.
error-custom-field-not-found = Bidang kustom tidak ditemukan di katalog: { $id }
# { $id } is the raw stable custom-field identifier in a diagnostic.
error-custom-field-in-use = Bidang kustom masih digunakan oleh nilai atau templat: { $id }
# { $id } is the raw stable custom-template identifier in a diagnostic.
error-custom-template-not-found = Templat metadata kustom tidak ditemukan di katalog: { $id }
# { $name } is the raw conflicting custom-metadata name.
error-custom-metadata-name-exists = Nama metadata kustom { $name } sudah digunakan di sini
# Raw inner diagnostic from the structured invalid-metadata variant.
error-custom-metadata-invalid = Metadata kustom tidak valid: { $technical-details }
# Compatibility for an unstructured error; the complete value is raw details.
error-custom-metadata-raw = { $technical-details }
custom-templates-description = Teks yang sering sama, seperti untuk satu klien. Gunakan templat di samping foto di Pustaka, atau saat mengimpor foto. Templat tidak pernah menggantikan nilai.
custom-templates-add-field-first = Tambah bidang kustom terlebih dahulu.
custom-template-name-hint = Klien X
custom-template-value-hint = Belum diisi
custom-template-save = Simpan templat
custom-template-save-disabled-hint = Masukkan nama, dan teks untuk setidaknya satu bidang
custom-template-edit = Edit…
custom-template-edit-hint = Ubah templat ini. Foto menyimpan nilainya
custom-template-delete-hint = Hapus templat ini. Foto menyimpan nilainya
custom-template-new = Templat baru…

# Collaboration name editing. The persisted fallback attribution stays raw.
collaboration-name-description = Nama tampilan yang digunakan untuk menandatangani komentar baru. Mengubahnya tidak mengubah komentar yang ada. Nama ini lokal untuk pengguna dan komputer ini; profil pengaturan dan berkas profil ekspor tidak memuatnya. Jika Anda menghubungkan Lumenark Hub, orang lain melihat nama ini di sana.
collaboration-name-title = Nama untuk komentar baru
collaboration-save-name = Simpan nama
collaboration-reset-os-name = Atur ulang ke nama OS
collaboration-reset-os-name-hint = Gunakan lagi nama akun pengguna komputer ini
status-collaboration-name-os = Nama kembali menjadi nama akun OS
status-collaboration-name-saved = Nama kolaborasi disimpan
collaboration-name-error-empty = Komentar tidak valid: penulis komentar tidak boleh kosong
# { $max } is the raw Unicode-scalar limit from the core validation rule.
collaboration-name-error-too-long = Komentar tidak valid: penulis komentar tidak boleh melebihi { $max } karakter
collaboration-name-error-control = Komentar tidak valid: penulis komentar mengandung karakter kontrol yang tidak didukung

# Shortcut settings. Action/category/context arguments are stable select keys.
# { $action } is a stable ShortcutAction key, never a translated label.
shortcut-action-name = { $action ->
    [undo] Urungkan
    [redo] Ulangi
    [copy-adjustments] Salin penyesuaian
    [paste-adjustments] Tempel penyesuaian
    [new-layer] Lapisan baru
    [group-layers] Kelompokkan lapisan
    [ungroup-layers] Lepas grup lapisan
    [duplicate-layer] Duplikat lapisan
    [toggle-layer] Tampilkan atau sembunyikan lapisan
    [brush-size-down] Ukuran kuas turun
    [brush-size-up] Ukuran kuas naik
    [previous-photo] Foto sebelumnya
    [next-photo] Foto berikutnya
    [show-before] Tampilkan sebelum
    [toggle-compare] Bandingkan sebelum dan sesudah
    [toggle-filmstrip] Strip film
    [toggle-mask-overlay] Overlay masker
    [toggle-focus-points] Titik fokus
    [show-camera-jpeg] JPEG kamera
    [toggle-focus-mode] Mode fokus
    [toggle-second-window] Jendela kedua
    [tool-cursor] Alat kursor
    [tool-crop] Alat pangkas
    [tool-brush] Alat kuas
    [tool-dodge-burn] Cerahkan dan gelapkan
    [tool-repair] Alat perbaikan
    [tool-grey] Pilih abu-abu netral
    [show-grid] Kisi
    [show-loupe] Lupe
    [compare-photos] Bandingkan dua foto
    [select-all] Pilih semua foto
    [open-photo] Buka foto
    [rating-0] Rating: tanpa bintang
    [rating-1] Rating: 1 bintang
    [rating-2] Rating: 2 bintang
    [rating-3] Rating: 3 bintang
    [rating-4] Rating: 4 bintang
    [rating-5] Rating: 5 bintang
    [flag-pick] Tanda: pilih
    [flag-reject] Tanda: tolak
    [flag-none] Tanda: tidak ada
    [label-red] Label: merah
    [label-orange] Label: oranye
    [label-yellow] Label: kuning
    [label-green] Label: hijau
    [label-blue] Label: biru
    [label-purple] Label: ungu
    [label-magenta] Label: magenta
    [capture] Ambil foto dengan kamera
    [delete] Hapus (lapisan, perbaikan, atau foto)
    [cancel] Batal atau tutup
    [import] Impor foto
    [export] Ekspor foto
   *[settings] Pengaturan
}
# { $category } is a stable ShortcutCategory key, never a translated label.
shortcut-category-name = { $category ->
    [general] Umum
    [library] Pustaka
    [rating-flags-labels] Rating, tanda, dan label
    [edit] Edit
    [tools] Alat
    [layers] Lapisan
   *[view] Tampilan
}
# { $context } is a stable shortcut-context key.
shortcut-context = { $context ->
    [library] di Pustaka
    [develop] di mode Edit
   *[everywhere] { "" }
}
shortcut-search = Cari
shortcut-reset-all = Atur ulang semua
shortcut-export-hint = Simpan pintasan sebagai berkas untuk komputer lain
shortcut-same-key-hint = Tombol yang sama dapat melakukan hal berbeda di Pustaka dan di mode Edit.
shortcut-nothing-found = Tidak ada yang ditemukan
shortcut-press-key = Tekan tombol…
shortcut-no-key = Tanpa tombol
shortcut-no-binding = Tidak ada
shortcut-choose-key-hint = Klik untuk memilih tombol lain
# { $names } is rendered on demand from neutral actions by complete list messages.
shortcut-conflict-also-used = Juga digunakan untuk { $names }
# { $binding } is a technical key token; { $names } is a freshly rendered list.
shortcut-conflict-description = { $binding } sudah digunakan untuk { $names }.
# { $names } is rendered on demand from neutral actions by complete list messages.
shortcut-conflict-take-hint = Maka tidak ada tombol untuk { $names }
# { $action } is the freshly rendered action label.
shortcut-conflict-take = Gunakan untuk “{ $action }”
shortcut-choose-another-key = Pilih tombol lain
# One quoted action name; { $name } is freshly rendered, not cached.
shortcut-list-one = “{ $name }”
# Two quoted action names; both values are freshly rendered, not cached.
shortcut-list-two = “{ $first }” dan “{ $second }”
# A complete recursive list message; { $rest } is rendered on demand, not cached.
shortcut-list-many = “{ $first }” dan { $rest }
shortcut-file-filter = Pintasan keyboard
# { $path } is the raw export destination.
status-shortcuts-exported = Diekspor ke { $path }
error-shortcuts-export = Gagal mengekspor pintasan: { $technical-details }
status-shortcuts-imported = Pintasan diimpor
error-shortcuts-import = Gagal mengimpor pintasan: { $technical-details }

# Screen colors on the Settings Color page. Color-space names (sRGB, Display
# P3, Adobe RGB), ICC file names, physical screen names, and screen IDs are
# raw technical values and never translated. { $kind } is a stable app-side key.
settings-screen-colors-automatic = Otomatis
settings-screen-colors-hint = Warna yang dapat ditampilkan layar Anda
settings-screen-colors-profile-button = Profil…
settings-screen-colors-profile-hint = Gunakan profil layar terkalibrasi (berkas ICC)
settings-screen-colors-each-screen = Setiap layar memiliki pilihan sendiri. Untuk yang lain, pindahkan jendela Lumenark ke sana terlebih dahulu.
settings-screen-colors-note = { $kind ->
    [from-display-p3] macOS mengonversi warna untuk setiap layar Anda, jadi tidak ada yang perlu dipilih. Layar mendapatkannya dalam Display P3, yang berisi lebih banyak warna daripada sRGB.
    [from-srgb-macos] macOS mengonversi warna untuk setiap layar Anda, jadi tidak ada yang perlu dipilih.
    [from-srgb] HDR atau manajemen warna otomatis aktif untuk layar ini, jadi Windows mengonversi warna. Pilihan Anda digunakan lagi saat keduanya nonaktif.
    [own-choice] Ini pilihan Anda sendiri, apa pun yang diatur di sistem.
    [probably-from-srgb] Desktop Anda mengonversi warna untuk layar dan mengharapkan sRGB. Pilih yang lain hanya jika Anda tahu desktop Anda tidak melakukan itu.
    [no-profile] Tidak ada profil warna diatur untuk layar ini di sistem, jadi sRGB digunakan.
    [unusable] Profil warna yang diatur di sistem tidak dapat digunakan, jadi sRGB digunakan.
   *[system-profile] Profil warna yang diatur untuk layar ini di sistem digunakan.
}

# High dynamic range of a window. "HDR", "nits", "DisplayHDR 600", and version
# numbers are technical tokens. { $kind } is a stable app-side key; { $peak }
# is the raw base-10 brightness in nits; { $headroom } is pre-rounded by the
# app to preserve the legacy display exactly.
screens-hdr-button-name = HDR
screens-hdr-show-highlights = Tampilkan sorotan lebih terang dari putih
screens-hdr-problem = { $kind ->
    [no-brighter] Layar ini tidak menampilkan apa pun yang lebih terang dari putih.
    [off-windows] Layar ini tidak memiliki HDR, atau nonaktif di pengaturan Windows, di bawah System > Display.
    [needs-wayland] Di Linux ini memerlukan desktop dengan Wayland, misalnya GNOME 48 atau KDE Plasma 6.3 dan lebih baru.
    [desktop-unsupported] Desktop Anda tidak mendukung ini. Diperlukan GNOME 48 atau KDE Plasma 6.3 dan lebih baru.
    [driver-too-old] HDR nonaktif untuk layar ini, atau driver kartu grafis terlalu lama. Diperlukan Mesa 25.1 dan lebih baru, atau yang terbaru dari NVIDIA.
   *[off-system] HDR nonaktif di pengaturan sistem, di bawah Displays, atau layar tidak memilikinya.
}
screens-hdr-peak-label = Sorotan terterang layar
screens-hdr-peak-unknown = Tidak diketahui
screens-hdr-peak-nits = { $peak } nits
screens-hdr-peak-hint = Desktop Anda tidak memberitahukannya. Ini ada di data teknis layar, misalnya 600 untuk DisplayHDR 600.
screens-hdr-headroom-note = Sorotan hingga { $headroom } kali seterang putih. Soft proof, gambar mini, dan berkas untuk layar biasa tidak memiliki sorotan lebih terang.

# The color profile of a screen. { $technical-details } is the raw, untranslated
# diagnostic of the image or operating-system library.
error-screen-color-profile = Profil warna layar tidak dapat digunakan: { $technical-details }

# The screen of the second window. Screen names, connectors, and pixel sizes
# are raw values; the app owns only their presentation. { $screen } is the raw
# label of a screen, { $name } and { $connector } its raw name and connector,
# and { $width }/{ $height } raw pixel counts without locale grouping.
screens-second-screen-desktop = Tempat desktop meletakkannya
screens-second-screen-missing = { $screen }, tidak terhubung
screens-second-screen-label = { $name } ({ $connector })
screens-second-screen-size = { $screen }, { $width } × { $height }
screens-second-screen-hint = Jendela memenuhi layar ini saat dibuka
status-second-screen-disconnected = Layar jendela kedua terputus

# The second window. The button label reuses library-second-window and the
# empty canvas reuses develop-no-photo-open. The product name in the titles is
# not translated; { $filename } is the raw file name of the open photo, and
# { $technical-details } a raw, untranslated diagnostic. The dash in the titles
# is an en dash with a space on each side, as before.
screens-second-window-button-hint = Tampilkan foto di jendela untuk layar lain
screens-second-window-title-photo = { $filename } – Lumenark
screens-second-window-title-no-photo = Jendela kedua – Lumenark
error-second-window-update = Gagal memperbarui jendela kedua: { $technical-details }
screens-second-window-full-screen-hint = Tanpa bingkai
screens-second-window-full-screen = Layar penuh
screens-second-window-leave-full-screen = Keluar dari layar penuh

# Pen pressure and the Settings Pen page. { $use } is a stable PressureUse
# key; the services crate keeps only its neutral English name, and the app
# maps the key to this message at its boundary. Device and tablet names stay
# raw.
pen-pressure-use = { $use ->
    [nothing] Tidak ada
    [size] Ukuran
    [strength] Kekuatan
   *[both] Ukuran dan kekuatan
}
pen-pressure-use-hint = Apa yang diubah saat pena ditekan lebih keras. Goresan selesai tetap seperti adanya.
pen-settings-brush-title = Kuas
pen-settings-pressure-changes = Perubahan tekanan
pen-settings-feel = Rasa
pen-settings-feel-soft = Lembut
pen-settings-feel-firm = Keras
pen-settings-feel-hint = Seberapa keras Anda harus menekan. Klik dua kali untuk tengah.
pen-settings-smallest-size = Ukuran terkecil
pen-settings-smallest-size-hint = Ukuran kuas dengan tekanan sangat ringan
pen-settings-smallest-size-disabled = Tekanan tidak mengubah ukuran
pen-settings-smallest-strength = Kekuatan terkecil
pen-settings-smallest-strength-hint = Kekuatan kuas dengan tekanan sangat ringan
pen-settings-smallest-strength-disabled = Tekanan tidak mengubah kekuatan
pen-settings-smooth-strokes = Goresan halus
pen-settings-smooth-strokes-hint = Meratakan tangan yang gemetar. Garis mengikuti pena kemudian.
pen-settings-try-title = Coba pena
pen-settings-second-window-title = Jendela kedua
pen-settings-touch-title = Sentuh
pen-settings-fingers-move = Jari menggeser dan memperbesar foto
pen-settings-fingers-move-hint = Jika tidak, jari melukis. Telapak tangan diabaikan saat pena digunakan.
pen-settings-found-tablets-title = Tablet ditemukan
pen-settings-tablet-keys-title = Tombol dan dial tablet

# The tablets and the current pen state. { $platform } is a stable key:
# windows, macos, or other. Device names are raw. { $capabilities } is a
# stable key of the reported capability set, in the fixed order pressure,
# tilt, eraser. { $button } is a stable PenButton key. The held-button
# messages are complete, so Rust never joins translated fragments; there are
# at most three buttons.
pen-no-tablets-help = { $platform ->
    [windows] Tidak ada tablet ditemukan. Pena berfungsi seperti mouse di Windows; tekanan memerlukan “Windows Ink” di driver tablet.
    [macos] Tidak ada tablet ditemukan. Di macOS, Lumenark belum dapat membaca pena; pena berfungsi seperti mouse.
   *[other] Tidak ada tablet ditemukan. Di Wayland, desktop harus mendukung protokol tablet. Di X11, pena berfungsi seperti mouse. Jika desktop tidak menampilkan tablet di pengaturannya, driver dapat menyajikan pena sebagai mouse.
}
pen-device-capabilities = { $capabilities ->
    [none] tidak ada kemampuan dilaporkan
    [pressure] tekanan
    [tilt] kemiringan
    [eraser] penghapus
    [pressure-tilt] tekanan, kemiringan
    [pressure-eraser] tekanan, penghapus
    [tilt-eraser] kemiringan, penghapus
   *[pressure-tilt-eraser] tekanan, kemiringan, penghapus
}
pen-now-label = Pena sekarang:
pen-now-away = jauh
pen-now-tip = ujung
pen-now-eraser = penghapus
pen-button-name = { $button ->
    [tip] Ujung
    [lower] Tombol bawah
   *[upper] Tombol atas
}
pen-now-buttons-one = ({ $first })
pen-now-buttons-two = ({ $first }, { $second })
pen-now-buttons-three = ({ $first }, { $second }, { $third })

# The field to try the pen. { $percent } is pre-formatted in Rust to preserve
# the legacy display exactly, without locale grouping. { $platform } is a
# stable key: windows, macos, or other.
pen-trial-draw-here = Gambar di sini. Foto tidak berubah.
pen-trial-clear = Bersihkan
pen-trial-pressure = Tekanan { $percent } %
pen-trial-no-pressure = Tidak ada tekanan ditemukan
pen-no-pressure-help = { $platform ->
    [windows] Ini mouse, atau pena tanpa tekanan. Untuk pena, aktifkan “Windows Ink” di pengaturan driver tablet.
    [macos] Di macOS, Lumenark belum dapat membaca tekanan pena.
   *[other] Ini mouse, atau pena tanpa tekanan. Lumenark membaca tekanan di Wayland, belum di X11. Jika desktop tidak menampilkan tablet di pengaturannya, driver dapat menyajikan pena sebagai mouse.
}

# The tablet toolbar of the second window. { $tools } is a stable TabletTools
# key. The repair, undo, redo, and full-screen hints reuse
# develop-tool-repair-help, library-undo, library-redo, and
# screens-second-window-full-screen (same concept and exact English).
pen-tablet-tools = { $tools ->
    [with-pen] Saat pena digunakan di sana
    [always] Selalu
   *[never] Tidak pernah
}
pen-tablet-move-photo-hint = Geser foto
pen-tablet-brush-hint = Lukis masker lapisan
pen-tablet-erase-hint = Hapus dari masker
pen-tablet-slider-size = Ukuran
pen-tablet-slider-strength = Kekuatan
pen-tablet-mask-hint = Warnai masker lapisan yang dipilih merah

# The second-window settings on the Pen page. Screen names stay raw.
pen-second-window-description = Menampilkan foto yang sama, untuk tablet dengan layar atau layar lain. Desktop harus memperluas layar utama, bukan mencerminkannya.
pen-second-window-screen = Layar
pen-second-window-tools = Alat
pen-second-window-tools-hint = Kuas, penghapus, dan perbaikan di jendela kedua
pen-second-window-side-label = Sisi alat
pen-second-window-side-left = Kiri
pen-second-window-side-right = Kanan
pen-second-window-open-with-app = Buka dengan aplikasi jika layar terhubung
pen-second-window-open-with-app-disabled = Pilih layar terlebih dahulu
pen-second-window-show-pen = Tampilkan pena di jendela utama juga
pen-second-window-main-follows = Jendela utama menampilkan bagian foto yang sama
pen-second-window-main-follows-hint = Memperbesar dan menggeser di jendela kedua melakukan hal sama di jendela utama
pen-second-window-close = Tutup jendela kedua
pen-second-window-open = Buka jendela kedua

# The keys and dials of a tablet. Tablet names are raw and stay the
# serialization keys; only their display labels are app-owned. { $use } is a
# stable DialUse key. { $platform } is a stable key: linux or other. { $kind }
# is a stable DialKind key: dial, ring, or strip. { $number } is pre-formatted
# in Rust to preserve the legacy display exactly.
pen-dial-use = { $use ->
    [nothing] Tidak ada
    [brush-size] Ukuran kuas
    [brush-strength] Kekuatan kuas
    [zoom] Zum
    [photos] Foto berikutnya dan sebelumnya
   *[history] Ulangi dan urungkan
}
pen-no-keys-help = { $platform ->
    [linux] Desktop melaporkan tidak ada tombol atau dial. Ini terjadi di Wayland untuk tablet yang dikenalnya, selama tidak memiliki penggunaan lain di pengaturannya. Jika driver mengirim pintasan keyboard untuknya, pilih di driver, dan cari atau ubah di sini:
   *[other] Di sistem ini, driver tablet mengirim pintasan keyboard untuk tombol dan dialnya. Pilih di driver, dan cari atau ubah di sini:
}
pen-tablet-keys-shortcuts-button = Pintasan…
pen-tablet-keys-hint = Tekan tombol atau putar dial untuk menemukannya di sini. Sementara itu, tombol tidak melakukan apa pun.
pen-tablet-fallback-name = Tablet
pen-dial-kind-name = { $kind ->
    [dial] Dial
    [ring] Cincin
   *[strip] Strip
}
pen-dial-kind-name-numbered = { $kind ->
    [dial] Dial { $number }
    [ring] Cincin { $number }
   *[strip] Strip { $number }
}
pen-key-name = Tombol { $number }
pen-key-action-nothing = Tidak ada

# AI capabilities and provider settings. Display keys are stable app-side
# values and are deliberately different from routing/serde keys. Product names,
# endpoints, model names, and provider origins remain raw values.
ai-capability-name = { $capability ->
    [denoise] Penghilang noise
    [sharpen] Penajaman
    [super-resolution] Resolusi super
    [subject-masking] Masker subjek
    [sky-masking] Masker langit
    [background-masking] Masker latar
    [auto-tagging] Penandaan otomatis
    [culling-assist] Asisten seleksi
    [content-aware-remove] Hapus sadar konten
    [natural-language-edit] Edit bahasa alami
   *[other] { $capability }
}
ai-feature-suggest-keywords = Sarankan kata kunci
ai-provider-choice = { $provider ->
    [ollama-local] Dengan Ollama
    [mistral-cloud] Dengan Mistral AI ☁
    [claude-cloud] Dengan Anthropic Claude ☁
    [openai-compatible] Dengan server lain (kompatibel OpenAI) ☁
   *[other] { $provider }
}
ai-provider-off = Nonaktif
ai-settings-empty-hint = Kata kunci saran ditambahkan dengan “Sarankan kata kunci” di Pustaka.
ai-introduction-ollama = Ollama adalah aplikasi gratis yang menjalankan model AI di komputer Anda. Pasang dari ollama.com, lalu model yang dapat melihat foto, seperti llava.
ai-introduction-mistral = Anda memerlukan akun di Mistral AI, perusahaan di Prancis, dan kunci API dari console.mistral.ai. Mistral AI dapat menagih Anda untuk setiap foto.
ai-introduction-anthropic = Anda memerlukan akun di Anthropic, perusahaan di AS, dan kunci API dari platform.claude.com. Anthropic menagih Anda untuk setiap foto. Model claude-haiku-5-5 jauh lebih murah daripada bawaan.
ai-introduction-openai-compatible = OpenAI dan banyak penyedia lain, serta program untuk komputer Anda sendiri seperti LM Studio. Sebagian besar penyedia memerlukan kunci API dan menagih Anda untuk setiap foto.
ai-settings-address = Alamat
ai-settings-model = Model
ai-settings-endpoint-hint = Seperti https://api.openai.com/v1
ai-settings-model-hint = Model yang dapat melihat foto
ai-permission-local = Foto tetap di komputer ini.
ai-permission-remote = ☁ Foto dikirim ke { $server }
ai-permission-explanation = Hanya saat Anda meminta kata kunci, atau asisten yang Anda izinkan di bawah. Foto berupa salinan kecil tanpa lokasi dan metadata lain. Penyedia memutuskan berapa lama menyimpannya.
ai-permission-allow = Izinkan mengirim foto ke sana
ai-permission-assistants = Asisten juga boleh mengirim foto ke sana
ai-permission-assistants-hint = Untuk asisten yang Anda hubungkan di bawah Asisten. Mereka memilih foto, dan penyedia dapat menagih Anda untuk setiap foto
ai-api-key-label = Kunci API
ai-api-key-temporary = ✔ Disimpan hingga Anda menutup Lumenark
ai-api-key-keychain = ✔ Di gantungan kunci komputer ini
ai-api-key-remove = Hapus kunci
ai-api-key-save = Simpan kunci
ai-check-connection = Periksa koneksi
ai-check-no-photo-hint = Tidak mengirim foto
# Complete health presentation. App-owned health prose is selected by stable
# keys; raw fallback diagnostics, model names, statuses, and installed-model
# lists remain named raw values. The healthy branch owns the check and space.
ai-check-health = { $works-kind ->
    [healthy] { "✔ " }
   *[unavailable] { "" }
}{ $health-kind ->
    [ready] Siap menggunakan model { $model }
    [reachable-unknown] { $provider } dapat dihubungi, tetapi tidak menyebutkan apakah memiliki { $model }
    [model-missing] { $provider } tidak memiliki model { $model }
    [model-cannot-see] Model { $model } tidak dapat melihat foto
    [ollama-status] Ollama mengembalikan status { $status }
    [ollama-missing] Ollama tidak memiliki model { $model }. Pasang dengan: ollama pull { $model }{"\u000A"}Model terpasang: { $installed-kind ->
        [none] tidak ada
       *[present] { $installed }
    }
   *[raw] { $technical-details }
}
ai-choose-provider-first = Pilih cara menyarankan kata kunci di pengaturan terlebih dahulu
ai-allow-photos-first = Izinkan mengirim foto ke penyedia di pengaturan terlebih dahulu
ai-no-catalog-open = Tidak ada katalog terbuka
# The problem is rendered from its own stable source on every rebuild.
ai-keywords-provider-error = Kata kunci tidak dapat disarankan: { $problem-kind ->
    [none] { "" }
   *[present] { $problem }
}
ai-key-remove-failed = Kunci API tidak dapat dihapus dari gantungan kunci: { $kind ->
    [missing] Kunci API tidak ada di komputer ini. Masukkan lagi di pengaturan
    [locked] Gantungan kunci komputer ini terkunci atau tidak tersedia
    [not-working] Gantungan kunci komputer ini tidak berfungsi
   *[raw] { $technical-details }
}
# Stable app-owned configuration and keychain failures.
ai-config-enter-address = Masukkan alamat terlebih dahulu
ai-config-invalid-address = Ini bukan alamat
ai-config-invalid-endpoint = { $endpoint } bukan alamat
ai-config-enter-model = Masukkan nama model yang dapat melihat foto
ai-config-invalid-model = Ini bukan nama model
ai-config-enter-api-key = Masukkan kunci API Anda terlebih dahulu
ai-config-insecure-api-key-address = Alamat harus diawali https://, karena yang lain dapat membaca kunci API
ai-config-invalid-api-key-characters = Kunci API berisi karakter tidak valid
ai-config-provider-not-set-up = Penyedia { $provider } belum diatur
ai-keychain-missing = Kunci API tidak ada di komputer ini. Masukkan lagi di pengaturan
ai-keychain-locked = Gantungan kunci komputer ini terkunci atau tidak tersedia
ai-keychain-not-working = Gantungan kunci komputer ini tidak berfungsi
ai-keychain-raw = { $technical-details }
ai-error-no-photo = Tidak ada foto
# Complete hosted/Ollama operation errors. App-owned wrappers are selected by
# stable operation keys. Provider/reqwest payloads stay raw technical details;
# optional-detail punctuation and all other wording belong to this message.
ai-operation-error = { $kind ->
    [timeout] { $server } tidak menjawab tepat waktu
    [unreachable] { $server } tidak dapat dihubungi. Periksa alamat dan koneksi internet
    [too-much-data] { $server } mengirim terlalu banyak data
    [no-usable-answer] { $provider } tidak mengirim jawaban yang dapat digunakan
    [declined] { $provider } menolak foto ini
    [key-required] { $provider } memerlukan kunci API. Masukkan di pengaturan
    [key-rejected] { $provider } tidak menerima kunci API. Periksa di pengaturan
    [no-credit] Akun Anda di { $provider } tidak memiliki kredit{ $detail-kind ->
        [none] { "" }
       *[present] { ": " }{ $technical-details }
    }
    [not-allowed] { $provider } tidak mengizinkan ini dengan kunci API Anda{ $detail-kind ->
        [none] { "" }
       *[present] { ": " }{ $technical-details }
    }
    [model-or-address-wrong] { $provider } tidak memiliki model { $model }, atau alamat salah{ $detail-kind ->
        [none] { "" }
       *[present] { ": " }{ $technical-details }
    }
    [too-many-requests] { $provider } menerima terlalu banyak permintaan, atau kredit Anda habis{ $detail-kind ->
        [none] { "" }
       *[present] { ": " }{ $technical-details }
    }
    [moved] { $provider } telah pindah. Masukkan alamat barunya di pengaturan
    [server-problem] { $provider } sedang bermasalah ({ $status }){ $detail-kind ->
        [none] { "" }
       *[present] { ": " }{ $technical-details }
    }
    [rejected-photo] { $provider } menolak foto ({ $status }){ $detail-kind ->
        [none] { "" }
       *[present] { ": " }{ $technical-details }
    }
    [ollama-health-unreachable] Tidak dapat menghubungi Ollama di { $endpoint }. Pasang dari ollama.com dan jalankan
    [ollama-health-invalid-response] Respons tidak valid dari Ollama: { $technical-details }
    [ollama-generate-unreachable] Gagal menghubungi Ollama di { $endpoint }: { $technical-details }. Apakah `ollama serve` berjalan?
    [ollama-model-missing] Galat Ollama { $status }: { $technical-details }
    [ollama-provider-status] Galat Ollama { $status }: { $technical-details }
    [ollama-invalid-json] JSON tidak valid dari Ollama: { $technical-details }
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
ai-error-unsupported-capability = penyedia ‘{ $provider }’ tidak mendukung kemampuan { $capability ->
    [denoise] Penghilang noise
    [sharpen] Penajaman
    [super-resolution] Resolusi super
    [subject-masking] Masker subjek
    [sky-masking] Masker langit
    [background-masking] Masker latar
    [auto-tagging] Penandaan otomatis
    [culling-assist] Asisten seleksi
    [content-aware-remove] Hapus sadar konten
    [natural-language-edit] Edit bahasa alami
   *[other] { $capability }
}
ai-error-no-keywords = Jawaban tidak memiliki kata kunci
ai-error-cancelled = operasi dibatalkan
ai-error-no-provider = tidak ada penyedia ditugaskan untuk kemampuan { $capability ->
    [denoise] Penghilang noise
    [sharpen] Penajaman
    [super-resolution] Resolusi super
    [subject-masking] Masker subjek
    [sky-masking] Masker langit
    [background-masking] Masker latar
    [auto-tagging] Penandaan otomatis
    [culling-assist] Asisten seleksi
    [content-aware-remove] Hapus sadar konten
    [natural-language-edit] Edit bahasa alami
   *[other] { $capability }
}

# AI auto-tagging. The summary is one complete message: Rust supplies stable
# presence keys and numeric operands, never translated fragments or punctuation.
ai-keyword-wait = Tunggu foto lain, atau berhenti mencari kata kunci
ai-keyword-start = Mencari kata kunci untuk { $count ->
    [one] { $count } foto
   *[other] { $count } foto
} dengan { $provider }…
ai-tag-summary = { $tagged-kind ->
    [zero] Tidak ada kata kunci ditambahkan
   *[nonzero] Kata kunci ditambahkan ke { $tagged ->
        [one] { $tagged } foto
       *[other] { $tagged } foto
    }
}{ $stopped-kind ->
    [stopped] , dan berhenti sebelum semua { $total } selesai
   *[running] { "" }
}{ $problem-kind ->
    [none] { "" }
   *[present] . { $failed ->
        [one] { $failed } foto
       *[other] { $failed } foto
    } gagal: { $problem }
}
ai-keyword-progress-hint = Mencari kata kunci dengan { $provider }
ai-keyword-progress-count = { $done } dari { $total }
ai-keyword-cloud-provider = ☁ { $provider }
ai-keyword-cloud-hint = Foto dikirim ke { $server }

# The assistant audit-log window. Known tool and outcome keys are app-owned;
# unknown tool names and detail payloads stay raw MCP/audit contract data.
assistant-log-window-title = Perubahan oleh asisten
assistant-log-description = Apa yang dilakukan asisten di pustaka ini, yang terbaru dahulu. Edit foto dapat diurungkan di mode Edit.
assistant-log-read-error = Gagal membaca perubahan: { $technical-details }
assistant-log-empty = Asisten belum mengubah apa pun
assistant-log-only-last = Hanya { $count } terakhir ditampilkan.
assistant-log-title = { $tool ->
    [rating] Rating
    [color-label] Label warna
    [flag] Tanda
    [keywords] Kata kunci
    [new-folder] Folder baru
    [custom-fields] Bidang kustom
    [preset] Preset
    [new-layer] Lapisan baru
    [layer] Lapisan
    [import-started] Impor dimulai
    [import-stopped] Impor dihentikan
    [import-ended] Impor berakhir
    [asked-for-keywords] Meminta kata kunci
    [ai-keywords] Kata kunci AI
    [ai-denoise] Penghapusan noise AI
    [server-settings] Pengaturan server
   *[other] { $tool }
}
assistant-log-title-value = { $tool ->
    [rating] Rating: { $value }
    [color-label] Label warna: { $value }
    [flag] Tanda: { $value }
    [keywords] Kata kunci: { $value }
    [new-folder] Folder baru: { $value }
    [preset] Preset: { $value }
    [new-layer] Lapisan baru: { $value }
    [layer] Lapisan: { $value }
    [import-started] Impor dimulai: { $value }
    [import-ended] Impor berakhir: { $value }
    [asked-for-keywords] Meminta kata kunci: { $value }
    [ai-keywords] Kata kunci AI: { $value }
    [ai-denoise] Penghapusan noise AI: { $value }
   *[other] { $tool }: { $value }
}
assistant-log-outcome = { $outcome ->
    [started] Belum selesai
    [partial] Hanya sebagian yang berhasil
    [error] Gagal
    [rejected] Ditolak, tidak ada yang berubah
    [unknown] Terputus, mungkin telah mengubah sesuatu
   *[other] { $outcome }
}
assistant-log-photos-more = { $count ->
    [one] { $count } foto atau lebih
   *[other] { $count } foto atau lebih
}
assistant-log-show = Tampilkan
assistant-log-show-hint = Pilih foto ini di Pustaka
assistant-log-disabled-import = Selesaikan impor atau perbandingan terlebih dahulu
assistant-log-disabled-missing = Pustaka tidak lagi memiliki foto ini
assistant-log-no-photos = Tidak ada foto
assistant-log-details = { $tool}{ "\u000A" }{ $detail }

# Lumenark Hub settings, connection, setup, and recovery. Raw server addresses,
# versions, computer names, dates, codes, and unstructured diagnostics stay raw
# named values. Stable select keys are app-side values, never English text.
hub-settings-title = Lumenark Hub
hub-settings-description = Server yang Anda atau seseorang yang Anda kenal jalankan, untuk galeri dan proyek bersama. Lumenark berfungsi penuh tanpanya.
hub-settings-toggle = Gunakan Lumenark Hub
hub-status-waiting = Menunggu Hub…
hub-field-server = Server
hub-field-port = Port
hub-address-https-hint = Lumenark terhubung dengan HTTPS. Kosongkan port jika Anda tidak mengetahuinya.
hub-button-connect = Hubungkan
hub-setup-found = ✔ Hub { $version } ditemukan. Bagaimana Anda ingin menghubungkan komputer ini?
hub-setup-kind-first = Hub baru
hub-setup-kind-add = Saya memiliki komputer lain
hub-setup-kind-join = Saya diundang
hub-setup-kind-recover = Saya kehilangan komputer saya
hub-setup-desc-first = Ini menjadi komputer pertama Hub. Anda mendapat kode pemulihan yang perlu disimpan di tempat aman.
hub-setup-desc-add = Buka halaman ini di komputer yang sudah terhubung, pilih “Tambah komputer”, dan masukkan kode di sini. Komputer ini kemudian mendapat semua hak Anda.
hub-setup-desc-join = Masukkan kode yang seseorang berikan untuk proyeknya. Kode berlaku sekali, dan selama 15 menit.
hub-setup-desc-recover = Masukkan kode pemulihan Anda. Semua komputer lain kehilangan aksesnya. Kode hanya berlaku sekali, dan Anda mendapat yang baru.
hub-field-recovery-code = Kode pemulihan
hub-field-code = Kode
hub-field-computer-name = Nama komputer ini
hub-field-your-name = Nama Anda
hub-field-your-name-hint = Orang lain melihatnya
hub-button-set-up = Atur Hub
hub-button-connect-computer = Hubungkan komputer ini
hub-button-join-project = Gabung ke proyek
hub-button-recover = Pulihkan akses
hub-connected-server = Server: { $server }
hub-button-change-server = Ubah…
hub-status-connected = ✔ Terhubung, versi { $version }
hub-guest-description = Hub ini milik orang lain. Anda dapat ikut serta dalam proyeknya, tetapi tidak membagikan milik Anda atau menerbitkan galeri.
hub-computers-guest = Komputer Anda dengan akses:
hub-computers-owner = Komputer dengan akses:
hub-computer-since = sejak { $date }
hub-computer-this = Komputer ini
hub-warning-lost-code = Anda tidak memiliki kode pemulihan yang berfungsi, karena jawaban Hub dengannya hilang. Buat yang baru, agar Anda tidak kehilangan akses.
hub-button-add-computer = Tambah komputer
hub-button-add-computer-hint = Untuk orang lain, bagikan proyek dan undang di sana
hub-button-new-recovery-code = Kode pemulihan baru…
hub-button-new-recovery-code-hint = Jika Anda tidak menemukan milik Anda, atau orang lain telah melihatnya
hub-button-disconnect = Putuskan komputer ini
hub-button-disconnect-local = Putuskan tanpa memberi tahu Hub
hub-button-disconnect-local-hint = Menghapus kunci dari komputer ini. Hub tetap mencantumkan komputer hingga Anda menghapusnya di komputer lain
hub-pairing-code-label = Masukkan kode ini di komputer lain:
hub-pairing-code-expiry = Berlaku sekali, dan selama { $minutes } menit lagi.
hub-pairing-code-warning = Hanya untuk komputer Anda sendiri: siapa pun yang memiliki kode ini mendapat semua hak Anda.
hub-question-remove-title = Hapus “{ $name }”?
hub-question-remove-text = Aksesnya ke Hub segera hilang. Foto dan editnya tetap ada di sana.
hub-question-disconnect-title = Putuskan komputer ini?
# The only-kind select owns the conditional sentence and its leading space.
hub-question-disconnect-text = Komputer ini kehilangan aksesnya ke Hub. Foto dan edit Anda tetap di sini.{ $only-kind ->
    [only] { " " }Ini satu-satunya komputer dengan akses, jadi Anda hanya dapat kembali dengan kode pemulihan.
   *[other] { "" }
}
hub-question-change-server-title = Ubah server?
hub-question-change-server-text = Server lain memerlukan pengaturan sendiri, dan proyek bersama berhenti menyinkronkan. Komputer ini menyimpan aksesnya ke yang saat ini. Jika Anda tidak menginginkannya, putuskan terlebih dahulu.
hub-question-new-recovery-code-title = Buat kode pemulihan baru?
hub-question-new-recovery-code-text = Kode yang Anda miliki sekarang segera berhenti berfungsi. Semua komputer menyimpan aksesnya.
hub-button-disconnect-confirm = Putuskan
hub-button-create-confirm = Buat
hub-recovery-code-title = Simpan kode pemulihan Anda
hub-recovery-code-description = Jika Anda pernah kehilangan semua komputer, kode ini satu-satunya jalan kembali ke Hub Anda. Kode sebelumnya tidak berfungsi lagi. Kode tidak ditampilkan lagi, dan Lumenark tidak menyimpannya.
hub-recovery-code-saved-toggle = Saya menyimpan kode di tempat aman
hub-button-done = Selesai
hub-status-disconnected = Komputer ini terputus dari Hub
hub-status-disconnected-removal = Terputus. Hapus komputer ini dari daftar di komputer lain juga
hub-status-connected-success = Komputer ini terhubung ke Hub
# Problem wrappers. The inner problem is rendered fresh from its own stable
# source on every display, never cached as a prelocalized fragment.
hub-problem-uncertain-setup = { $problem }. Mungkin tetap berhasil, jadi coba lagi
hub-problem-name-not-saved = Hub tidak menerima nama Anda. Simpan lagi. { $problem }
hub-problem-key-refused-access-lost = Hub tidak lagi menerima kunci komputer ini. Hubungkan lagi. Foto dan edit Anda masih di sini

# Structured HubError variants mapped at the app boundary. String payloads are
# classified by their production origin, never by matching English display
# text. Raw payloads stay technical details.
# kind is a stable AddressProblem key; server and host are raw values.
hub-error-address = { $kind ->
    [empty] Masukkan alamat server
    [invalid] “{ $server }” bukan alamat server
    [has-credentials] Alamat tidak boleh berisi nama pengguna atau kata sandi
    [has-extra] Masukkan hanya server, seperti { $host }, tanpa yang mengikutinya
    [needs-https] Lumenark hanya terhubung dengan HTTPS, karena yang lain di jaringan dapat membaca kunci. Hub memerlukan sertifikat
    [invalid-port] Port harus dari 1 hingga 65535
   *[other] { $kind }
}
# kind is a stable ConnectionProblem key; server is the raw origin.
hub-error-connection = { $kind ->
    [disconnected] { $server } telah mengakhiri koneksi
    [certificate] Komputer ini tidak memercayai sertifikat { $server }. Pasang sertifikat di sistem operasi, atau periksa alamat
    [timeout] { $server } tidak menjawab tepat waktu
    [unreachable] { $server } tidak dapat dihubungi. Periksa alamat dan koneksi
   *[raw] { $technical-details }
}
hub-error-not-a-hub = Tidak ada Lumenark Hub di { $server }. Periksa alamat dan port
hub-error-hub-is-newer = Hub ini terlalu baru untuk versi Lumenark ini. Perbarui Lumenark (Hub { $version })
hub-error-hub-is-older = Hub ini terlalu lama untuk versi Lumenark ini. Perbarui Hub (Hub { $version })
hub-error-key-refused = Hub tidak lagi menerima kunci komputer ini. Hubungkan lagi
hub-error-already-set-up = Hub ini sudah diatur. Tambah komputer ini dengan kode dari yang terhubung
hub-error-invalid-code = Kode salah, sudah digunakan, atau kedaluwarsa. Minta yang baru
hub-error-not-allowed = Anda tidak memiliki izin untuk ini. Tanyakan kepada pemilik Hub
hub-error-needs-https = Hub tidak menerima koneksi tanpa HTTPS
hub-error-busy = Hub menerima terlalu banyak permintaan. Coba lagi dalam { $seconds } detik
hub-error-not-found = Hub tidak lagi memiliki ini
hub-error-access-ended = Anda tidak lagi memiliki akses ke proyek ini
hub-error-not-ready = Berkas belum ada di Hub
hub-error-too-large = Hub tidak menerima berkas sebesar ini
hub-error-refused = Hub tidak dapat melakukan ini: { $technical-details }
hub-error-hub = Hub bermasalah: { $technical-details }
hub-error-local = { $technical-details }

# App-owned Plugin window and effect chrome. Plugin manifest and parameter
# values are raw named arguments, never text for the catalog to translate.
plugin-settings-hint = Plugin menambahkan efek, yang Anda gunakan sebagai lapisan. Plugin tidak dapat membaca berkas Anda atau menggunakan jaringan.
plugin-install = Pasang…
plugin-install-hint = Pilih berkas .wasm
plugin-none-installed = Tidak ada plugin terpasang.
# name is the raw file name; technical-details is the raw file diagnostic.
plugin-file-problem = { $name }: { $technical-details }
# name is the raw manifest name supplied by the plugin.
plugin-status-installed = Plugin “{ $name }” dipasang
plugin-status-updated = Plugin “{ $name }” diperbarui
plugin-effect-menu = Efek
plugin-effect-menu-empty = Efek berasal dari plugin
# technical-details is the raw effect diagnostic, not a translated fragment.
plugin-effect-warning = Efek ini tidak berfungsi: { $technical-details }. Foto ditampilkan tanpanya. Untuk mengekspor foto, sembunyikan lapisan ini.
# name and id are the raw saved effect name and plugin ID.
plugin-effect-missing = { $name } ({ $id })
plugin-error-change-effect = Gagal mengubah efek: { $technical-details }
plugin-enabled-hint = Apakah plugin dapat digunakan
plugin-remove-confirmation = Foto dengan efek ini kemudian ditampilkan tanpanya. Foto hanya dapat diekspor jika lapisan disembunyikan.
plugin-remove-confirm = Hapus plugin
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
plugin-file-filter = Plugin
# The raw parameter name passes through unchanged; the slider owns the hint.
plugin-parameter-name = { $name }
# Unstructured app, OS, and task diagnostics remain verbatim technical details.
plugin-error-raw = { $technical-details }
# Structured PluginError kinds. The English text includes the legacy
# ServiceError::Plugin wrapper; payloads remain raw technical details.
plugin-error-not-a-plugin = Plugin tidak dapat digunakan: ini bukan plugin untuk Lumenark
plugin-error-manifest = Plugin tidak dapat digunakan: deskripsi plugin salah: { $technical-details }
plugin-error-too-new = Plugin tidak dapat digunakan: plugin memerlukan versi Lumenark yang lebih baru
plugin-error-access = Plugin tidak dapat digunakan: plugin ingin mengakses sesuatu yang tidak diizinkan Lumenark: { $technical-details }
plugin-error-incomplete = Plugin tidak dapat digunakan: plugin tidak lengkap: { $technical-details }
plugin-error-damaged = Plugin tidak dapat digunakan: plugin rusak: { $technical-details }
plugin-error-too-slow = Plugin tidak dapat digunakan: plugin terlalu lama
plugin-error-stopped = Plugin tidak dapat digunakan: plugin berhenti dengan galat: { $technical-details }
