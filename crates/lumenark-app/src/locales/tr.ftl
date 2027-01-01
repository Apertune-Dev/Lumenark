# lumenark: tag = tr
# lumenark: autonym = Türkçe
# lumenark: script = Latn
# lumenark: direction = ltr
# lumenark: origin = ai-assisted
# lumenark: review = unreviewed
# lumenark: technical = validated

# The main window title. The product name is not translated.
main-window-title = Lumenark

# The main window title of a development build, which uses its own catalog and
# settings. The suffix tells development builds apart.
main-window-title-development = Lumenark (geliştirme)

# The title of the app-owned startup error dialog. Native buttons and window
# chrome follow the operating system, not this catalog.
startup-error-title = Lumenark

# The message wrapper of the app-owned startup error dialog.
# { $technical-details } is the raw, untranslated diagnostic of the operating
# system or a library. It is identified as technical details and is never
# claimed as translated.
startup-error-description = Lumenark kapanmak zorunda kaldı: { $technical-details }

# Application shell and status foundation. Product names, credit names,
# license identifiers, URLs, paths, and raw diagnostics are not translated.
status-ready = Hazır
# { $technical-details } is why the graphics card cannot be used.
status-uses-cpu = Daha yavaş CPU oluşturucusu kullanılıyor ({ $technical-details })
status-without-effect = “{ $name }” efekti kullanılamıyor: { $technical-details }
error-folder-open = Klasör açılamadı: { $technical-details }
status-with-technical-details = { $status } — { $technical-details }
app-version = Sürüm { $version }
settings-label = Ayarlar
shortcut-hint = { $action } ({ $shortcut })
menu-settings = Ayarlar…
menu-plugins = Eklentiler…
menu-galleries = Galeriler…
menu-shared-projects = Paylaşılan projeler…
menu-import-history = İçe aktarma geçmişi…
menu-assistant-changes = Asistanların değişiklikleri…
menu-catalog-backup = Katalog yedeği…
menu-about = Hakkında…
menu-exit = Çıkış
menu-tooltip = Menü
module-library = Kitaplık
module-develop = Geliştir
module-export = Dışa Aktar
module-print = Yazdır
module-export-hint-library = Önce dışa aktarılacak fotoğrafları seçin
module-export-hint-photo = Önce bir fotoğraf açın
about-title = Lumenark Hakkında
about-credits = Katkıda bulunanlar
about-license = Lisans:
about-home-page = Ana sayfa
device-lost-saved = Grafik kartı yanıt vermeyi kesti ve Lumenark kapanmak zorunda. Düzenlemeleriniz kaydedildi. Lütfen Lumenark'ı yeniden başlatın.
device-lost-unsaved = Grafik kartı yanıt vermeyi kesti ve Lumenark kapanmak zorunda. Son düzenlemeleriniz kaydedilemedi. Lütfen Lumenark'ı yeniden başlatın.
exit-save-error = Son düzenlemeleriniz kaydedilemedi: { $technical-details }
status-photo-count = { $count ->
    [one] { $count } fotoğraf
   *[other] { $count } fotoğraf
}
status-video-opened = Video varsayılan oynatıcıda açık
error-video-play = Video oynatılamadı: { $technical-details }
error-thumbnail-create = Küçük resim oluşturulamadı: { $technical-details }
error-catalog-read = Katalog okunamadı: { $technical-details }
status-other-edits = { $author } bu fotoğrafı da düzenledi. Bu düzenlemeler geçmişte
status-other-edits-assistant = Bir asistan bu fotoğrafı da düzenledi. Bu düzenlemeler geçmişte
status-edits-saved-again = Düzenlemeler yeniden kaydedildi
error-edits-save-retry = Düzenlemeler kaydedilemedi, yeniden deneniyor: { $technical-details }
status-shared-photo-read-only = Paylaşılan bir projenin bu fotoğrafını düzenleyemezsiniz. Düzenlemek için sanal kopya oluşturun
error-edits-read = Düzenlemeler okunamadı: { $technical-details }
error-soft-proof = Yumuşak prova kapalı: { $technical-details }

# A damaged library. Paths and raw diagnostics are values.
recovery-checking = Kitaplık kontrol ediliyor…
recovery-repairing = Kitaplık onarılıyor. Bu birkaç dakika sürebilir…
recovery-replacing = Kitaplık açılıyor…
# { $kind } is a stable structured-kind key from BackupErrorInfo. The raw
# branch is an unstructured diagnostic and remains verbatim technical details.
# Every branch keeps the legacy "Details: " wrapper byte-identical.
recovery-reason = { $kind ->
    [restore-from-itself] Details: Bu dosya katalogun kendisidir. Bir yedek seçin
    [backup-missing] Details: Yedek kayboldu: { $path }
    [damaged-copy] Details: Kopya, özgün dosyadan farklı
    [catalog-unsupported-version] Details: Katalog şema sürümü { $found }, desteklenen { $supported } sürümünden daha yeni
    [catalog-not-found] Details: Katalog şu yolda bulunamadı: { $path }
    [catalog-in-use] Details: Katalog kullanımda
    [catalog-damaged] Details: Katalog hasarlı: { $technical-details }
   *[raw] Details: { $technical-details }
}
recovery-damaged-title = Kitaplığınız hasarlı
recovery-damaged-text = Kitaplığınızı ve düzenlemelerinizi içeren dosyanın bir bölümü okunamıyor. Fotoğraflarınız etkilenmedi. Lumenark onarmayı deneyebilir ve hasarlı dosyayı saklar.
recovery-damaged-open = Onarmadan devam edebilirsiniz, ancak fotoğraflar eksik olabilir, hasar büyüyebilir ve şimdi yaptığınız değişiklikler kaybolabilir.
recovery-wait = Onarmak için içe aktarmaların, dışa aktarmaların ve diğer görevlerin bitmesini bekleyin.
recovery-repair = Onarmayı dene
recovery-show-backups = Yedekleri göster…
recovery-not-now = Şimdi değil
recovery-close = Lumenark'ı kapat
recovery-try-again = Tekrar dene
recovery-incomplete-title = Kitaplık yalnızca kısmen onarılabilir
recovery-saved-photos = { $count ->
    [one] { $count } fotoğraf kurtarılabilir.
   *[other] { $count } fotoğraf kurtarılabilir.
}
recovery-lost-photos = { $count ->
    [one] Kitaplıktan en az { $count } fotoğraf kayboldu. Dosyaları etkilenmedi, yeniden içe aktarabilirsiniz.
   *[other] Kitaplıktan en az { $count } fotoğraf kayboldu. Dosyaları etkilenmedi, yeniden içe aktarabilirsiniz.
}
recovery-lost-edits = { $count ->
    [one] { $count } fotoğraf önceki düzenlemelere döner veya düzenlemesi yoktur.
   *[other] { $count } fotoğraf önceki düzenlemelere döner veya düzenlemesi yoktur.
}
recovery-lost-others = { $count ->
    [one] En az { $count } başka kayıt kayboldu; geçmiş adımı, klasör veya anahtar sözcük gibi.
   *[other] En az { $count } başka kayıt kayboldu; geçmiş adımı, klasör veya anahtar sözcük gibi.
}
recovery-left-projects = Paylaşılan projelerin bağlantısı kesildi; böylece başkaları için hiçbir şey silinmez. Onlara yeniden katılabilirsiniz.
recovery-lost-files = Kaybolan fotoğrafların dosyaları
recovery-copy-files = Listeyi kopyala
recovery-backup = En son sağlam yedek { $time } tarihinden kalma; içinde { $count ->
    [one] { $count } fotoğraf var.
   *[other] { $count } fotoğraf var.
}
recovery-no-backup = Yedek klasöründe sağlam bir yedek yok.
recovery-kept = Ne seçerseniz seçin, hasarlı dosya saklanır.
recovery-use-repaired = Onarılan kitaplığı kullan
recovery-restore = Bu yedeği geri yükle
recovery-failed-title = Kitaplık onarılamıyor
recovery-empty = Boş bir kitaplıkla başla…
recovery-empty-title = Boş bir kitaplıkla başlansın mı?
recovery-empty-text = Fotoğraflar oldukları yerde kalır, yeniden içe aktarabilirsiniz. Yeni kitaplıkta düzenlemeleriniz, derecelendirmeleriniz, klasörleriniz ve anahtar sözcükleriniz olmaz. Hasarlı dosya saklanır.
recovery-empty-accept = Boş başla
recovery-status-repaired = Kitaplık onarıldı, kayıp bulunmadı. İçinde { $count ->
    [one] { $count } fotoğraf var.
   *[other] { $count } fotoğraf var.
} Hasarlı dosya { $path } olarak saklandı
recovery-status-replaced = Kitaplık hazır. Hasarlı dosya { $path } olarak saklandı

# Settings window, language selector, and literals owned by settings/window.rs.
# Text inside child settings pages is migrated with those pages.
settings-window-title = Ayarlar
settings-page-general = Genel
settings-page-appearance = Görünüm
settings-page-import = İçe Aktar
settings-page-metadata = Meta Veri
settings-page-collaboration = İş Birliği
settings-page-color = Ekran ve Yazdırma
settings-page-pen = Kalem ve Tablet
settings-page-export = Dışa Aktar
settings-page-codecs = Kodekler

# Codec settings. Provider/library names and versions stay raw at call sites.
# Availability and operation use stable domain keys.
codec-availability = { $status ->
    [built-in] Yerleşik
    [installed] Kurulu
    [fallback] Uyumluluk yedeği
    [not-offered] Sunulmuyor
   *[missing] Eksik
}
codec-operation = { $operation ->
    [opening] Açılıyor
   *[exporting] Dışa aktarılıyor
}
codec-provider-built-in = Yerleşik
codec-provider-original-file-copy = Özgün dosya kopyası
# { $provider } is a raw technical library name, never translated.
codec-provider-bundled = Birlikte gelen { $provider }
# This registry hint was historically the same bytes on every OS. Do not
# substitute the Library's intentionally OS-specific HEIC guidance.
codec-missing-heic-registry = HEIC fotoğraflar için HEVC kod çözücülü libheif gerekir. Fedora'da RPM Fusion'dan libheif-freeworld kurun; Ubuntu ve Debian'da libheif1 ve libheif-plugin-libde265. Ardından uygulamayı yeniden başlatın
# Known non-missing capability details. Missing guidance reuses the shared
# LibraryMissingCodec messages and their stable MissingCodecKind mapping.
codec-detail = { $detail ->
    [always-available] Her zaman kullanılabilir
    [installed] Kurulu
    [jxl-installed] Kurulu. Animasyon, CMYK ve spot renkler desteklenmiyor
    [avif-installed] Kurulu. 10 bit HDR dışa aktarma, birlikte gelen kodlayıcıyı kullanır
    [avif-fallback] Uyumluluk yedeği: sistem AV1 kodlayıcısı bulunamadı. 10 bit HDR dışa aktarma her zaman birlikte gelen kodlayıcıyı kullanır
    [dng-copy] DNG dışa aktarma özgün dosyayı kopyalar
    [not-offered] Bu işlem sunulmuyor
    [jxl-export-not-offered] JPEG XL dışa aktarma sunulmuyor
    [heic-export-not-offered] HEIC dışa aktarma sunulmuyor
    [raw-export-not-offered] RAW dışa aktarma sunulmuyor; JPEG, PNG, TIFF, WebP veya AVIF biçimine dışa aktarın
    [video-opening-not-offered] Videolar fotoğrafların yanında tutulur; onları başka programlar oynatır
   *[video-export-not-offered] Video dışa aktarma sunulmuyor
}
codec-format-video = Video
# The legacy English description contains literal backslash-n sequences, not
# newline characters. The Fluent string literals preserve those exact bytes.
codec-settings-description = JPEG, PNG, TIFF ve RAW fotoğraflar yerleşiktir. HEIC, AVIF, WebP ve JPEG XL bu bilgisayarda kurulu kodek kitaplıklarını kullanır; neyin açılacağı kurulu olanlara bağlıdır. Apple ProRAW'ın kendi JPEG XL kod çözücüsü Lumenark içindedir ve libjxl gerektirmez. Bir kodek kurduktan sonra Yeniden tara düğmesine basın.
codec-settings-rescan = Yeniden tara
codec-settings-rescan-hint = Kodek kitaplıklarını yeniden yükler; örneğin birini kurduktan sonra
codec-settings-rescan-status = Kodek kitaplıkları yeniden tarandı
codec-settings-format-header = Biçim
codec-settings-operation-header = İşlem
codec-settings-status-header = Durum
codec-settings-provider-header = Sağlayıcı ve yönergeler
settings-page-backup = Yedekleme
settings-page-ai = Yapay Zeka
settings-page-plugins = Eklentiler
settings-page-shortcuts = Kısayollar
settings-metadata-creator = Oluşturan ve telif hakkı
settings-metadata-custom-fields = Özel alanlar
settings-metadata-custom-templates = Özel alanlar için şablonlar
settings-metadata-sidecars = XMP yan dosyaları
settings-color-screen = Ekran renkleri
settings-color-hdr = Yüksek dinamik aralık
settings-color-soft-proof = Yumuşak prova
settings-export-defaults-hint = Bunlar Dışa Aktar'daki seçimlerle aynıdır. Hazır ayar olmadan dışa aktarılan her fotoğraf için kullanılırlar.
language-title = Dil
language-system-default = Sistem varsayılanı
catalog-label-source = { $autonym } · Kaynak
catalog-label-ai-draft = { $autonym } · Yapay zeka taslağı
catalog-label-ai-assisted-reviewed = { $autonym } · Yapay zeka destekli · incelendi
catalog-label-unreviewed = { $autonym } · İncelenmedi
catalog-label-reviewed = { $autonym } · İncelendi
language-catalog-not-loaded = “{ $requested }” katalogu yüklenemedi.
language-explicit-fallback = “{ $requested }” kullanılamıyor; { $active-name } ({ $active-tag }) kullanılıyor.
language-explicit-matched = “{ $requested }” için { $active-name } ({ $active-tag }) eşleşti.
language-system-fallback = Hiçbir sistem dili kurulu bir katalogla eşleşmiyor; { $active-name } ({ $active-tag }) kullanılıyor.
# The button opens the folder where users put language files.
language-open-folder = Dil klasörünü aç
language-open-folder-hint = Bir dil eklemek veya düzeltmek için dil dosyalarını (.ftl) bu klasöre koyun, sonra dili yeniden seçin
language-progress = { $total } metnin { $translated } kadarı çevrildi. Diğerleri için İngilizce kullanılır.
# { $file } is the name of a language file, and { $technical-details } the untranslated reason.
language-file-broken = “{ $file }” kullanılamıyor: { $technical-details }
language-file-says-english = “{ $file }” hâlâ İngilizce olduğunu söylüyor. Başındaki “# lumenark:” ile başlayan satırları değiştirin
language-file-right-to-left = “{ $file }” kullanılamıyor: Lumenark henüz sağdan sola metin gösteremiyor
language-file-outdated = { $count ->
    [one] “{ $file }” bu Lumenark sürümüne uymayan 1 metin içeriyor. İngilizce kullanılır.
   *[other] “{ $file }” bu Lumenark sürümüne uymayan { $count } metin içeriyor. İngilizce kullanılır.
}
language-system-effective = Etkin dil: { $active-name } ({ $active-tag }).
settings-profiles-title = Ayarlar profili
settings-profiles-description = Farklı ayarlar kümeleri; örneğin ev ve stüdyo için.
settings-start-with = Şununla başla:
settings-show-filmstrip = Fotoğrafın altında film şeridini göster
settings-read-ahead = Sonraki ve önceki fotoğrafı önceden oku
settings-read-ahead-hint = Daha hızlı açılırlar, ancak 1 GB'a kadar bellek gerekir
settings-histogram = Histogram
histogram-brightness = Işık
settings-show-photo-map = Konumu olan fotoğraflar için harita göster
settings-map-privacy = Harita OpenStreetMap'ten gelir; baktığınız alanı görebilir. Harita olmadan Lumenark onunla bağlantı kurmaz ve koordinatları ile yeri yine de gösterir.
settings-restore-panel-layout = Panel düzenini geri yükle
settings-restore-panel-layout-hint = Fotoğrafın yanındaki panelleri ilk yerlerine geri getir
status-panels-restored = Paneller ilk yerlerine döndü
settings-interface-title = Arayüz
settings-reset-interface = Arayüzü sıfırla…
settings-reset-interface-hint = Lumenark'ı ilk kez başlattığınız görünümüne dönün
settings-reset-confirmation = Bu; temayı, metin boyutunu, panelleri ve boyutlarını, film şeridini, histogramı, küçük resimlerin boyutunu, Lumenark'ın neyle başlayacağını ve dili Sistem varsayılanına sıfırlar. Kaydetmediğiniz tema değişiklikleri kaybolur.
settings-reset-preserved = Fotoğraflar, düzenlemeler, kaydedilmiş temalar, ayarlar profilleri, kısayollar ve diğer tüm ayarlar kalır.
settings-reset-confirm = Sıfırla
dialog-cancel = İptal
status-interface-reset = Arayüz ilk görünümüne döndü
settings-import-description = Fotoğraf içe aktarırken önerilenler. Her seferinde değiştirebilirsiniz.
settings-import-photos = Fotoğrafları içe aktar
settings-new-raw = Yeni RAW fotoğraflar
settings-sharpen-new-raw = Keskinleştirme ve gürültü azaltmayla başla
settings-sharpen-new-raw-hint = Kameralar JPEG fotoğraflarında da aynısını yapar. Gürültü azaltma ISO değerine bağlıdır. Kitaplıkta zaten bulunan fotoğraflar değişmez.
settings-correct-lens-new-raw = Düzeltilmiş objektifle başla
settings-correct-lens-new-raw-hint = Objektif veritabanını veya kameranın fotoğrafa kaydettiklerini kullanır. Kitaplıkta zaten bulunan fotoğraflar değişmez.
settings-watched-folder = İzlenen klasör
settings-files = Dosyalar
settings-tethered-sessions = Bağlı çekim oturumları

# Settings profiles. Profile names, setting names, paths, and missing-item
# diagnostics are values, not translated fragments.
profile-save-as-menu = Profil olarak kaydet…
profile-none = Yok
profile-selected-changed = { $name } (değiştirildi)
profile-no-profiles = Henüz profil yok
profile-save-as = Farklı kaydet…
profile-save-as-hint = Tüm ayarları ve panel düzenini bir ad altında kaydet
profile-import = İçe aktar…
profile-import-hint = Dosyadan profil ekle ve kullan
profile-undo-switch = Değişikliği geri al
profile-undo-switch-hint = Önceki ayarlarını geri getir
profile-always-start = Her zaman bu profille başla
profile-always-start-hint = Ayar değişiklikleri ancak profili güncellerseniz saklanır
profile-name-hint = Ad
profile-rename = Yeniden adlandır
profile-rename-menu = Yeniden adlandır…
profile-replace = Değiştir
profile-save = Kaydet
status-profile-previous-restored = Önceki ayarlar geri geldi
status-profile-renamed = Profil “{ $name }” olarak yeniden adlandırıldı
status-profile-deleted = “{ $name }” profili silindi
status-profile-start-with = Lumenark “{ $name }” profili ile başlar
status-profile-start-last = Lumenark son ayarlarla başlar
error-profile-use = Profil kullanılamadı: { $technical-details }
profile-rejected-settings = Lumenark'ın bu sürümü şunları kullanamaz: { $names }
error-profile-save = Profil kaydedilemedi: { $technical-details }
status-profile-applied = “{ $name }” ayarları kullanılıyor
status-profile-saved = “{ $name }” profili kaydedildi
error-profiles-save = Profiller kaydedilemedi: { $technical-details }
status-profile-exported = { $path } konumuna dışa aktarıldı
error-profile-export = Profil dışa aktarılamadı: { $technical-details }
error-profile-import = Profil içe aktarılamadı: { $technical-details }
status-profile-imported = “{ $name }” profili içe aktarıldı
profile-import-missing-header = Bu bilgisayarda yok, bu nedenle kendi ayarınız kalır:
# Settings-profile import missing-path problems. { $kind } is the stable
# MissingPathKind key selecting the branch; { $path } is the raw user path,
# never translated. Each branch renders "{label}: { $path }" byte-identical
# to the previous services Display format.
profile-import-missing-path = { $kind ->
    [screen-profile] Ekranın renk profili: { $path }
    [soft-proof-profile] Yumuşak prova profili: { $path }
    [export-color-profile] Dışa aktarmalar için renk profili: { $path }
    [export-folder] Dışa aktarma klasörü: { $path }
    [import-folder] İçe aktarma klasörü: { $path }
    [watched-folder] İzlenen klasör: { $path }
    [watched-destination] İzlenen klasörün fotoğrafları için klasör: { $path }
    [tether-folder] Bağlı çekim klasörü: { $path }
   *[profile-import-missing-path-raw] { $path }
}
profile-update = Güncelle
profile-update-hint = Geçerli ayarları “{ $name }” içine kaydet
profile-update-disabled-hint = Ayarlar profildekilerle aynı
profile-more = Daha fazla
profile-export-menu = Dışa aktar…
profile-export-hint = Başka bir bilgisayar için dosya olarak kaydet. Oluşturan ve telif hakkı metinlerinizi ve klasör adlarını içerir, ancak yedekleme ayarlarını içermez
profile-delete = Sil
profile-delete-hint = Geçerli ayarlar oldukları gibi kalır
profile-file-filter = Ayarlar profilleri

# Common black-point, soft-proof, and watermark controls. ICC/RGB/CMYK and
# "version 4" are technical tokens. Enum keys are stable app-side values.
settings-black-point-compensation = Siyah nokta telafisi
settings-black-point-compensation-hint = Gölgeleri biraz açar, çünkü hiçbir baskı ekran kadar koyu değildir. Onsuz, çok koyu gölgelerdeki ayrıntılar kaybolur. Yeni profillerin (sürüm 4) algısal tabloları bunu her zaman yapar.
settings-soft-proof-enabled = Fotoğrafı baskıdaki gibi göster
settings-soft-proof-no-profile = Profil: Profil yok
settings-soft-proof-profile = Profil: { $file-name }
settings-soft-proof-profile-hint = Yazıcı ve kağıdın ICC profili; RGB veya CMYK için
file-filter-color-profiles = Renk profilleri
settings-soft-proof-intent = Amaç
rendering-intent = { $intent ->
   *[perceptual] Algısal
    [relative-colorimetric] Göreli kolorimetrik
}
settings-gamut-warning = Gamut uyarısı
settings-gamut-warning-hint = Yazıcının yeniden üretemediği renkleri vurgular.
settings-watermark-enabled = Dışa aktarmada filigran
settings-watermark-enabled-hint = Her dışa aktarmaya uygulanır. Proje filigranı bunu geçersiz kılar.
settings-watermark-text = Metin
settings-watermark-position = Konum
settings-watermark-size = Boyut
settings-watermark-size-value = Genişliğin { $scale } kadarı
settings-watermark-opacity = Opaklık
settings-watermark-color = Renk
watermark-position = { $position ->
   *[top-center] Üst orta
    [top-left] Sol üst
    [top-right] Sağ üst
    [center-left] Sol orta
    [center] Orta
    [center-right] Sağ orta
    [bottom-left] Sol alt
    [bottom-center] Alt orta
    [bottom-right] Sağ alt
}
watermark-color = { $color ->
   *[white] Beyaz
    [black] Siyah
}

# Assistant and before/after compare feedback. Zero uses a separate complete
# message because English plural rules have no numeric zero category.
status-assistant-changed-library = Bir asistan kitaplığı değiştirdi
status-assistant-changed = { $count ->
    [one] Bir asistan bir fotoğrafı değiştirdi
   *[other] Bir asistan { $count } fotoğrafı değiştirdi
}
status-assistant-edited-photo = { $author } bu fotoğrafı düzenledi. Geri alabilirsiniz
status-assistant-edited-photo-default = Bir asistan bu fotoğrafı düzenledi. Geri alabilirsiniz
error-assistant-read-edits = Başka yerde yapılan düzenlemeler okunamadı: { $technical-details }
error-edited-elsewhere = Fotoğraf aynı anda başka bir yerde düzenlendi
settings-assistants-title = Asistanlar
settings-assistants-description = Claude gibi MCP'li asistanlar fotoğraf içe aktarabilir, kitaplığınızda arama yapabilir, fotoğrafları derecelendirebilir ve düzenleyebilir. Lumenark açıkken de çalışır.
settings-assistants-allow-changes = Değişikliklere izin ver
settings-assistants-allow-changes-hint = Asistanlar fotoğrafları asla silemez veya özgün dosyaları değiştiremez
settings-assistants-install-instructions = Bunu asistanınızın MCP ayarlarına ekleyin ve yeniden başlatın:
action-copy = Kopyala
status-assistant-settings-copied = Asistanınız için ayarlar kopyalandı
settings-assistants-privacy = Asistanlar gördüklerini sağlayıcılarına gönderebilir; fotoğraf önizlemeleri de dahil.
settings-assistants-show-changes-hint = Asistanların bu kitaplıkta yaptıkları
settings-assistants-show-changes = Değişiklikleri göster…
status-compare-on = Önce/sonra karşılaştırması açık — ayırıcıyı sürükleyin
status-compare-off = Önce/sonra karşılaştırması kapalı

# Opening photos and reports. Paths, filenames, preset names, author/field
# names, and raw diagnostics are values. Report keys are stable app values.
file-filter-photos = Fotoğraflar
error-open-photo = Fotoğraf açılamadı: { $technical-details }
status-opening-photo = { $path } açılıyor…
status-needs-original = Bu, başka bir bilgisayarda olan ve henüz burada olmayan özgün dosyayı gerektirir
error-open-image = Görüntü açılamadı: { $technical-details }
status-photo-loaded = Yüklendi: { $filename } ({ $width }x{ $height })
status-photo-loaded-foreign-edits = Yüklendi: { $filename } ({ $width }x{ $height }). Dış düzenlemeler bulundu: { $fields }. Uyumlu olduğunda desteklenen genel alanlar içe aktarılır
opening-report-title = { $report-kind ->
   *[develop] { $filename } için Geliştir uyumluluğu
    [combined] { $filename } için içe aktarma raporları
    [comments] { $filename } için yorum içe aktarma sorunları
}
status-project-preset-applied = Proje hazır ayarı “{ $preset-name }” uygulandı
error-open-compare-photo = Karşılaştırma fotoğrafı açılamadı: { $technical-details }
dialog-edits-save-confirm = Son düzenlemeleriniz kaydedilemedi: { $technical-details }{ "\u000A\u000A" }Devam edip onları kaybetmek istiyor musunuz?
error-file-missing = Dosya eksik veya sürücüsü bağlı değil: { $path }
error-photo-missing = Fotoğraf eksik veya sürücüsü bağlı değil
error-file-changed = Dosya, içe aktarıldıktan sonra başka bir program tarafından değiştirildi: { $path }
error-project-folder-not-found = “{ $project }” projesinin diskteki klasörü bulunamadı: { $path }. Sürücüsünü bağlayın veya proje ayarlarında başka bir klasör seçin
error-image-not-in-catalog = Fotoğraf katalogda değil: { $image }

# Structured service errors: file operations, backup, destination, camera, and
# import/job state. Paths, camera names, and version numbers are values.
error-backup-missing = Yedek kayboldu: { $path }
error-restore-from-itself = Bu dosya katalogun kendisidir. Bir yedek seçin
error-damaged-copy = Kopya, özgün dosyadan farklı
error-would-overwrite-original = Özgün görüntünün üzerine yazılması reddedildi: { $path }
error-destination-exists = Hedef dosya zaten var: { $path }
error-destination-required = Kameradaki veya bellek kartındaki fotoğraflar bir klasöre kopyalanmalıdır
error-folder-missing = Bu klasör yok: { $path }
error-source-missing = Kaynak klasör eksik veya sürücüsü bağlı değil: { $path }
error-destination-missing = Hedef klasör eksik veya sürücüsü bağlı değil: { $path }
error-copy-changed = Kitaplıkta bu fotoğraf var, ancak dosyası eksik veya değiştirilmiş: { $path }
error-camera-locked = Kamera fotoğraf göstermiyor. Kilidini açın ve isterse dosya erişimine izin verin
error-camera-in-use = Başka bir program kamerayı kullanıyor. Fotoğraflarını gösteren programları kapatın, sonra kamerayı yeniden bağlayın
error-camera-not-allowed = Sistem kameraya erişime izin vermiyor
error-camera-disconnected = Kamera bağlantısı kesildi
error-camera-missing = Bu kamera bağlı değil: { $camera }. Bağlayın ve açın, sonra devam edin
error-photo-not-on-camera = Fotoğraf artık kamerada değil
error-job-missing = Bu içe aktarma artık yok
error-job-running = Bu içe aktarma zaten çalışıyor
error-job-not-startable = Bu içe aktarma tamamlandı
error-job-version = Bu içe aktarma uygulamanın başka bir sürümü tarafından kaydedildi (biçim { $version })

# Remaining structured service errors. Paths, preset/camera names, and
# pre-formatted numbers are values. { $technical-details } is the raw,
# untranslated diagnostic payload of a mixed variant; it is identified as
# technical details and is never claimed as translated.
error-still-shared = Proje hâlâ paylaşılıyor
error-no-camera-jpeg = Bu fotoğrafın kameraya ait JPEG'i yok
error-destination-on-camera = Hedef klasör bir kamera veya bellek kartında
error-camera-not-watchable = Yalnızca klasörler izlenebilir, kameralar değil
error-relative-destination = Hedef klasör tam bir yol gerektirir
error-nested-rule = Akıllı klasör başka bir akıllı klasöre dayandırılamaz
error-no-repair-source = Fotoğrafın yeterince büyük başka bir bölümü yok. Daha küçük bir boyut kullanın
error-repair-not-found = Onarım artık yok
error-unknown-denoise-network = Bu fotoğrafın gürültüsü uygulamanın daha yeni bir sürümüyle giderildi
error-cancelled = İptal edildi
error-no-subject = Orada belirgin bir konu yok. Kutuyu etrafına daha yakın çizin veya fırçayı kullanın
error-no-people = Fotoğrafta bu bulunamadı. Kişiler yeterince büyük ve görünür olmalıdır
error-no-faces = Fotoğrafta yüz bulunamadı. Yüzler yeterince büyük ve görünür olmalıdır
error-no-sky = Bu fotoğrafta gökyüzü bulunamadı. Bunun yerine fırça veya gradyan kullanın
error-lens-profile-library-full = Objektif profili kitaplığı dosya veya çözülmüş boyut sınırına ulaştı
error-no-lines = Yeterince net çizgi yok. Duvarlar veya kenarlar boyunca çizin
error-nothing-to-group = Gruplanacak katman yok
error-reimport-changed = Yeniden içe aktarma önizlemesinden sonra yan dosya veya katalog durumu değişti: { $path }. Yeniden önizleyin
error-file-of-other-photo = Bu dosya kitaplığın başka bir fotoğrafına ait: { $path }
error-different-file = İçeriği farklı olduğu için bu aynı fotoğraf değil: { $path }
error-different-kind = RAW dosyası ve başka bir biçim birbirinin yerine geçemez: { $path }
error-preset-missing = Geliştir hazır ayarı “{ $preset }” artık yok
error-camera-ambiguous = Bu modelden birkaç kamera bağlı: { $camera }. Yalnızca doğrusunu bağlayın
error-not-a-brush = Maske bileşeni { $index } bir fırça değil
error-mask-index-out-of-bounds = Maske bileşeni dizini { $index } sınırların dışında
error-layer-not-found = Katman bulunamadı: { $layer }
error-not-a-group = { $layer } katmanı bir grup değil
error-merged-not-added = Birleştirilen fotoğraf kaydedildi, ancak kitaplığa eklenemedi: { $technical-details } ({ $path })
error-camera-reported = Kamera bir hata bildirdi: { $technical-details }
error-job-store = İçe aktarma ilerlemesi kaydedilemedi: { $technical-details }
error-job-damaged = Bu içe aktarma dosyası hasarlı: { $technical-details }
error-network = Yapay zeka ağı başarısız oldu: { $technical-details }
# Layer-template file problems. problem-kind selects the branch; problem-index,
# problem-name-debug (Rust {:?} format), problem-version, problem-expected,
# mask-kind, mask-width, and mask-height are raw payloads; technical-details is
# the raw wrapped diagnostic. The wrapper prefix "The template file cannot be
# used: " matches the previous ServiceError Display. The problem() prefix
# "template {index} {name:?}: " is baked into each applicable branch,
# byte-identical to the previous flattened strings.
error-template-file = Şablon dosyası kullanılamıyor: { $problem-kind ->
    [no-templates-to-export] dışa aktarılacak şablon yok
    [export-serialization] { $technical-details }
    [import-json-parse] { $technical-details }
    [import-deserialization] { $technical-details }
    [not-json-object] dosya bir JSON nesnesi değil
    [no-valid-format] dosyanın geçerli bir biçimi yok
    [wrong-file-kind] başka türde bir dosya
    [no-valid-version] dosyanın geçerli bir sürümü yok
    [unsupported-version] desteklenmeyen katman şablonu dosya sürümü { $problem-version }; beklenen { $problem-expected }
    [no-template-array] dosyada şablon dizisi yok
    [no-templates] dosya şablon içermiyor
    [template-not-object] şablon { $problem-index } bir JSON nesnesi değil
    [template-unknown-fields] şablon { $problem-index } bilinmeyen veya eksik alanlar içeriyor
    [name-empty-or-whitespace] şablon { $problem-index } { $problem-name-debug }: ad boş veya çevresinde boşluk var
    [source-size-invalid] şablon { $problem-index } { $problem-name-debug }: kaynak boyutu sonlu ve pozitif olmalıdır
    [mask-image] şablon { $problem-index } { $problem-name-debug }: { $mask-kind ->
        [no-image] bir konu maskesinin görüntüsü yok
        [not-an-object] konu maskesi görüntüsü bir nesne değil
        [no-valid-width] konu maskesinin geçerli genişliği yok
        [no-valid-height] konu maskesinin geçerli yüksekliği yok
        [invalid-dimensions] geçersiz konu maskesi boyutları { $mask-width }×{ $mask-height }
        [no-valid-runs] konu maskesinin geçerli bölümleri yok
        [incomplete-run] konu maskesinin eksik bir bölümü var
        [invalid-value] konu maskesi geçersiz bir değer içeriyor
        [invalid-run-length] konu maskesinin geçersiz bir bölüm uzunluğu var
        [too-large] konu maskesi çok büyük
        [runs-dont-match-dimensions] konu maskesinin bölümleri boyutlarıyla uyuşmuyor
        [expanded-masks-too-large] genişletilmiş maskeler çok büyük
        [expanded-masks-exceed-limit] genişletilmiş konu maskeleri 64 MiB sınırını aşıyor
       *[mask-image-raw] { $technical-details }
    }
    [edit-graph-parse] şablon { $problem-index } { $problem-name-debug }: { $technical-details }
    [settings-outside-layers] şablon { $problem-index } { $problem-name-debug }: düzenleme grafiği katman yığınının dışında ayarlar içeriyor
    [no-layers] şablon { $problem-index } { $problem-name-debug }: şablon katman içermiyor
    [layer-count-mismatch] şablon { $problem-index } { $problem-name-debug }: katman sayısı düzenleme grafiğiyle uyuşmuyor
    [edit-graph-validation] şablon { $problem-index } { $problem-name-debug }: { $technical-details }
   *[template-file-raw] { $technical-details }
}
error-look-file = “{ $name }” kullanılamıyor: { $technical-details }
error-lens-profile-file = “{ $name }” objektif profili olarak kullanılamıyor: { $technical-details }
error-invalid-parameter = Geçersiz parametre: { $technical-details }

# UI-displayed ImageError variants. Paths, format/operation names, and
# pre-formatted numbers are values. { $technical-details } is the raw,
# untranslated diagnostic payload of a mixed variant; it is identified as
# technical details and is never claimed as translated. Only variants with a
# verified mapper-routed UI display path are mapped; internal/log-only/MCP-only
# diagnostics keep the raw fallback. error-image-raw is displayed through the
# ServiceError::Merge delegation (MergeError::Image first-phase);
# ServiceError::Image does not display Raw directly today.
error-image-decode = { $path } konumundaki görüntü çözülemedi: { $technical-details }
error-image-heif = { $path } açılamadı: { $technical-details }
error-image-codec = { $path } konumunda { $format } ({ $operation }) hatası: { $technical-details }
error-image-unsupported-format = Desteklenmeyen görüntü biçimi: { $format }
error-image-lens-correction = Objektif düzeltmesi desteklenen sayısal aralığın dışında
error-image-io = G/Ç hatası: { $technical-details }
error-image-invalid-dimensions = Geçersiz görüntü boyutları: { $width }x{ $height }
error-image-raw = RAW dosyası { $path } okunamadı: { $technical-details }

# UI-displayed MergeError variants. { $name } is the file name only, with the
# same file_name fallback as the previous Display (merge.rs:101-103), so the
# output stays byte-identical. { $technical-details } is the raw, untranslated
# diagnostic payload of a mixed variant. Only variants with a verified
# mapper-routed UI display path are mapped; Cancelled keeps the raw fallback
# because the app guard at merge_window.rs:210-212 discards the error when the
# same progress object is cancelled and shows library-status-merging-stopped
# instead. MergeError::Image delegates to the ImageError messages above.
error-merge-count = 2 ile { $count } arasında fotoğraf seçin
error-merge-not-raw = Yalnızca RAW fotoğraflar birleştirilebilir. { $name } RAW değil
error-merge-other-camera = { $name } başka bir kameradan
error-merge-other-size = { $name } başka bir boyutta
error-merge-unknown-exposure = { $name } nasıl pozlandığını belirtmiyor
error-merge-other-scene = { $name } diğer fotoğraflardan farklı bir şey gösteriyor
error-merge-same-exposure = Fotoğraflar aynı pozlamaya sahip
error-merge-other-focal-length = { $name } başka bir odak uzaklığıyla çekildi
error-merge-no-overlap = { $name } diğer fotoğraflarla yeterince örtüşmüyor
error-merge-moved = Fotoğraflar birbirine uymuyor. Kamera aralarında başka bir yere taşınmış olabilir
error-merge-write = Birleştirilen fotoğraf kaydedilemedi: { $technical-details }

# UI-displayed CatalogError variants. { $path } and { $name } are raw values;
# { $found } and { $supported } are pre-formatted numbers; { $technical-details }
# is the raw, untranslated diagnostic payload of a mixed variant. Only variants
# with a verified mapper-routed UI display path are mapped; AlreadyExists,
# InUse, Io, and Audit keep the raw fallback. The five custom-metadata variants
# stay owned by the custom-metadata messages. CatalogError::Edits(CoreError)
# messages bake in the "Cannot read or write edits: " wrapper prefix.
error-catalog-database = Veritabanı hatası: { $technical-details }
error-catalog-not-found = Katalog şu yolda bulunamadı: { $path }
error-catalog-unsupported-version = Katalog şema sürümü { $found }, desteklenen { $supported } sürümünden daha yeni
error-catalog-name-exists = { $name } adı burada zaten kullanılıyor
error-catalog-entry-not-found = Klasör veya anahtar sözcük katalogda bulunamadı
error-catalog-inside-itself = Hiçbir şey kendisinin içine taşınamaz
error-catalog-smart-folder = Akıllı klasör, kuralıyla eşleşen fotoğrafları içerir, başka bir şey değil
error-catalog-project-nesting = Proje en üst düzeyde kalmalıdır, bir klasöre taşınamaz
error-catalog-rule = Akıllı klasörün kuralı okunamıyor veya yazılamıyor: { $technical-details }
error-catalog-invalid-keyword = Anahtar sözcük / içermeyen bir ada ihtiyaç duyar
error-catalog-damaged = Katalog hasarlı: { $technical-details }
error-catalog-invalid-comment = Geçersiz yorum: { $technical-details }
error-catalog-edits-serialization = Düzenlemeler okunamıyor veya yazılamıyor: Serileştirme hatası: { $technical-details }
error-catalog-edits-unsupported-edit-version = Düzenlemeler okunamıyor veya yazılamıyor: Düzenlemeler { $found } biçim sürümünü kullanıyor, ancak bu uygulama en fazla { $supported } sürümünü destekliyor
error-catalog-edits-unsupported-capture-time-version = Düzenlemeler okunamıyor veya yazılamıyor: Çekim zamanı ayrıntıları { $found } sürümünü kullanıyor, ancak bu uygulama { $supported } sürümünü destekliyor
error-catalog-edits-invalid-capture-time-details = Düzenlemeler okunamıyor veya yazılamıyor: Geçersiz çekim zamanı ayrıntıları: { $technical-details }

# UI-displayed CoreError variants arriving through ServiceError::Template(CoreError).
# These messages bake in the "The template cannot be used: " wrapper prefix.
# Only Serialization and UnsupportedEditVersion have verified mapper-routed UI
# paths (layer_templates.rs:339, :429, :492); all other inner variants keep the
# raw fallback.
error-template-serialization = Şablon kullanılamıyor: Serileştirme hatası: { $technical-details }
error-template-unsupported-edit-version = Şablon kullanılamıyor: Düzenlemeler { $found } biçim sürümünü kullanıyor, ancak bu uygulama en fazla { $supported } sürümünü destekliyor

# UI-displayed PeopleError variants. PeopleError has a single variant,
# Model(String): the outer structure maps here and { $technical-details } is
# the raw, untranslated payload string, identified as technical details and
# never claimed as translated. Only variants with a verified mapper-routed UI
# display path are mapped (develop/people_tool.rs:261,
# develop/repair_search.rs:332, develop/area_tools.rs:428,
# develop/layer_templates.rs:460, all via show_task_error); the services-side
# batch template path (develop/layer_template.rs:832-834) is log-only and
# stays raw.
error-people-model = Fotoğrafta arama başarısız oldu: { $technical-details }

# Enlargement and progress of prints. "Print" is the module that puts photos on
# pages, for a printer or a PDF file. Paths and printer names are values.
print-enlarge = Yapay zeka ile büyüt
print-enlarge-hint = Baskısından daha az piksele sahip fotoğraflar, bu bilgisayardaki bir ağdan yeni ayrıntılar kazanır; genişliğin dört katına kadar. Grafik kartıyla her fotoğraf için saniyeler, grafik kartsız dakikalar sürer. Önizleme bunu göstermez
print-enlarge-count = { $count ->
    [one] { $count } fotoğrafı büyütür
   *[other] { $count } fotoğrafı büyütür
}
print-enlarge-none = Tüm fotoğraflar bu baskı için yeterli piksele sahip
print-progress-photo = Fotoğraf { $current } / { $total }
print-progress-photo-part = Fotoğraf { $current } / { $total }, %{ $percent }
print-progress-pages = Sayfalar hazırlanıyor
print-cancel = İptal
print-cancel-hint = Yazdırmadan veya dosya yazmadan durdur
# A button in the status bar. It stops preparing the current print.
print-stop = Yazdırmayı durdur
print-stopping = Durduruluyor…
status-print-saved = { $path } konumuna kaydedildi
status-print-sent = { $printer } yazıcısına gönderildi
status-print-stopped = Yazdırma durduruldu
error-print = Yazdırma başarısız: { $technical-details }
error-printer-list = Yazıcılar listelenemedi: { $technical-details }
# The question when the app is closed while a print is prepared.
closing-print-title = Bir baskı hâlâ hazırlanıyor
closing-print-waiting = Lumenark baskıdan sonra kapanır
closing-print-hint = Şimdi durdurursanız hiçbir şey yazdırılmaz veya kaydedilmez.

# Backup, restore, add-on reports, and Backup-owned closing dialogs. Paths,
# filenames, backup/add-on names, timestamps, and diagnostics are raw values.
backup-window-title = Katalog yedekleri
backup-content = Bir yedek kitaplığınızı, tüm düzenlemeleri, hazır ayarları ve ayarları içerir. Ayrıca içe aktarılan görünümleri, kamera ve objektif profillerini, eklentileri ve seçtiğiniz renk profillerini içerir, ancak fotoğrafların kendilerini içermez.
backup-file-filter-catalogs = Kataloglar
# { $interval } is a stable BackupInterval key.
backup-interval-name = { $interval ->
    [always] Her seferinde
    [daily] Günde bir kez
    [weekly] Haftada bir kez
   *[never] Asla
}
backup-interval-hint = Yalnızca son yedekten sonra bir şey değiştiyse
# { $kind } is a stable BackupKind key.
backup-kind-name = { $kind ->
    [on-exit] Kapanırken
    [manual] Elle
    [before-restore] Geri yüklemeden önce
   *[before-update] Güncellemeden önce
}
# { $kind } is a stable AddOnKind key.
backup-add-on-kind-name = { $kind ->
    [look] Görünüm
    [camera-profile] Kamera profili
   *[plugin] Eklenti
}
# { $size } is the raw numeric readout, formatted before localization.
backup-size-kilobytes = { $size } KB
backup-size-megabytes = { $size } MB
backup-ask-when-closing = Kapanırken sor
backup-ask-me = Bana sor
backup-and-keep = ve sakla
backup-keep-hint = Buradan oluşturduklarınız dışında eskiler silinir
backup-folder-button = Klasör…
backup-folder-hint = Bu sürücü bozulursa diye başka bir sürücüde birini seçin
backup-default-folder = Varsayılan
backup-back-up-now = Şimdi yedekle
backup-no-backups = Bu klasörde yedek yok.
backup-restore-button = Geri yükle…
backup-restore-from-file = Dosyadan geri yükle…
backup-restore-from-file-hint = Örneğin başka bir bilgisayara taşındıktan sonra
backup-restore-page-button = Bir yedeği geri yükle…
backup-progress = Katalog yedekleniyor…
backup-restoring-progress = Katalog geri yükleniyor…
backup-update-progress = Güncellenmeden önce kitaplık yedekleniyor…
backup-status-backed-up = { $path } konumuna yedeklendi
backup-status-updated = Kitaplık bu sürüm için güncellendi. Bir yedek { $path } konumunda
backup-close-hub-recovery = Lumenark'ı kapatmadan önce Hub'ın kurtarma kodunu kaydedin
backup-catalog-restore-hint = Devam etmek için bir yedeği geri yükleyin. Hasarlı katalog saklanır.
# Error messages use stable structured-kind keys. The raw branch is an
# unstructured diagnostic and remains verbatim technical details. Path,
# version, and diagnostic arguments are raw values, never translated prose.
backup-error-update = { $kind ->
    [restore-from-itself] Bu dosya katalogun kendisidir. Bir yedek seçin
    [backup-missing] Yedek kayboldu: { $path }
    [damaged-copy] Kopya, özgün dosyadan farklı
    [catalog-unsupported-version] Katalog şema sürümü { $found }, desteklenen { $supported } sürümünden daha yeni
    [catalog-not-found] Katalog şu yolda bulunamadı: { $path }
    [catalog-in-use] Katalog kullanımda
    [catalog-damaged] Katalog hasarlı: { $technical-details }
   *[raw] { $technical-details }
}
backup-error-closing = { $kind ->
    [restore-from-itself] Bu dosya katalogun kendisidir. Bir yedek seçin
    [backup-missing] Yedek kayboldu: { $path }
    [damaged-copy] Kopya, özgün dosyadan farklı
    [catalog-unsupported-version] Katalog şema sürümü { $found }, desteklenen { $supported } sürümünden daha yeni
    [catalog-not-found] Katalog şu yolda bulunamadı: { $path }
    [catalog-in-use] Katalog kullanımda
    [catalog-damaged] Katalog hasarlı: { $technical-details }
   *[raw] { $technical-details }
}
backup-error-create = { $kind ->
    [restore-from-itself] Katalog yedeklenemedi: Bu dosya katalogun kendisidir. Bir yedek seçin
    [backup-missing] Katalog yedeklenemedi: Yedek kayboldu: { $path }
    [damaged-copy] Katalog yedeklenemedi: Kopya, özgün dosyadan farklı
    [catalog-unsupported-version] Katalog yedeklenemedi: Katalog şema sürümü { $found }, desteklenen { $supported } sürümünden daha yeni
    [catalog-not-found] Katalog yedeklenemedi: Katalog şu yolda bulunamadı: { $path }
    [catalog-in-use] Katalog yedeklenemedi: Katalog kullanımda
    [catalog-damaged] Katalog yedeklenemedi: Katalog hasarlı: { $technical-details }
   *[raw] Katalog yedeklenemedi: { $technical-details }
}
backup-error-list = { $kind ->
    [restore-from-itself] Yedek klasörü okunamadı: Bu dosya katalogun kendisidir. Bir yedek seçin
    [backup-missing] Yedek klasörü okunamadı: Yedek kayboldu: { $path }
    [damaged-copy] Yedek klasörü okunamadı: Kopya, özgün dosyadan farklı
    [catalog-unsupported-version] Yedek klasörü okunamadı: Katalog şema sürümü { $found }, desteklenen { $supported } sürümünden daha yeni
    [catalog-not-found] Yedek klasörü okunamadı: Katalog şu yolda bulunamadı: { $path }
    [catalog-in-use] Yedek klasörü okunamadı: Katalog kullanımda
    [catalog-damaged] Yedek klasörü okunamadı: Katalog hasarlı: { $technical-details }
   *[raw] Yedek klasörü okunamadı: { $technical-details }
}
backup-error-restore = { $kind ->
    [restore-from-itself] Katalog geri yüklenmedi: Bu dosya katalogun kendisidir. Bir yedek seçin
    [backup-missing] Katalog geri yüklenmedi: Yedek kayboldu: { $path }
    [damaged-copy] Katalog geri yüklenmedi: Kopya, özgün dosyadan farklı
    [catalog-unsupported-version] Katalog geri yüklenmedi: Katalog şema sürümü { $found }, desteklenen { $supported } sürümünden daha yeni
    [catalog-not-found] Katalog geri yüklenmedi: Katalog şu yolda bulunamadı: { $path }
    [catalog-in-use] Katalog geri yüklenmedi: Katalog kullanımda
    [catalog-damaged] Katalog geri yüklenmedi: Katalog hasarlı: { $technical-details }
   *[raw] Katalog geri yüklenmedi: { $technical-details }
}
backup-catalog-open-status = { $kind ->
    [restore-from-itself] Katalog kullanılamıyor, düzenlemeler kaydedilmeyecek: Bu dosya katalogun kendisidir. Bir yedek seçin
    [backup-missing] Katalog kullanılamıyor, düzenlemeler kaydedilmeyecek: Yedek kayboldu: { $path }
    [damaged-copy] Katalog kullanılamıyor, düzenlemeler kaydedilmeyecek: Kopya, özgün dosyadan farklı
    [catalog-unsupported-version] Katalog kullanılamıyor, düzenlemeler kaydedilmeyecek: Katalog şema sürümü { $found }, desteklenen { $supported } sürümünden daha yeni
    [catalog-not-found] Katalog kullanılamıyor, düzenlemeler kaydedilmeyecek: Katalog şu yolda bulunamadı: { $path }
    [catalog-in-use] Katalog kullanılamıyor, düzenlemeler kaydedilmeyecek: Katalog kullanımda
    [catalog-damaged] Katalog kullanılamıyor, düzenlemeler kaydedilmeyecek: Katalog hasarlı: { $technical-details }
   *[raw] Katalog kullanılamıyor, düzenlemeler kaydedilmeyecek: { $technical-details }
}
backup-catalog-open-problem = { $kind ->
    [restore-from-itself] Katalog açılamıyor: Bu dosya katalogun kendisidir. Bir yedek seçin
    [backup-missing] Katalog açılamıyor: Yedek kayboldu: { $path }
    [damaged-copy] Katalog açılamıyor: Kopya, özgün dosyadan farklı
    [catalog-unsupported-version] Katalog açılamıyor: Katalog şema sürümü { $found }, desteklenen { $supported } sürümünden daha yeni
    [catalog-not-found] Katalog açılamıyor: Katalog şu yolda bulunamadı: { $path }
    [catalog-in-use] Katalog açılamıyor: Katalog kullanımda
    [catalog-damaged] Katalog açılamıyor: Katalog hasarlı: { $technical-details }
   *[raw] Katalog açılamıyor: { $technical-details }
}
closing-backup-question = Kapatmadan önce katalog yedeklensin mi?
closing-backup-accept = Yedekle ve kapat
closing-backup-without = Yedeklemeden kapat
closing-backup-failed-title = Katalog yedeklenmedi
closing-backup-close-anyway = Yine de kapat
closing-export-title = Fotoğraflar hâlâ dışa aktarılıyor
closing-export-waiting-current = Lumenark geçerli fotoğraftan sonra kapanır
closing-export-waiting = Lumenark dışa aktarmadan sonra kapanır
closing-export-hint = Şimdi durdurursanız kalanlarla bir sonraki sefere devam edebilirsiniz.
closing-work-finish = Bitir, sonra kapat
closing-work-stop = Durdur ve kapat
closing-work-cancel-hint = Kapatma
updating-failed-title = Kitaplık yedeklenmedi
updating-warning = Lumenark'ın bu sürümü kitaplığınızı güncellemek zorunda. Sonrasında eski sürümler açamaz ve yedek olmadan geri dönemezsiniz.
updating-continue = Yedeklemeden güncelle
updating-close = Lumenark'ı kapat
# { $name } is a raw chosen filename; { $time } is a raw formatted timestamp.
backup-restore-file-question = { $name } geri yüklensin mi?
backup-restore-list-question = { $time } tarihli yedek geri yüklensin mi?
backup-restore-question-text = Kitaplık ve tüm düzenlemeler o zamanki hallerine döner. O zamandan beri yapılan değişiklikler kaybolur; şimdi oluşturulan yedeği geri yüklemezseniz. Fotoğraf dosyaları değişmez. İçe aktarma geçmişi temizlenir; bitmemiş içe aktarmalarınki de dahil.
backup-restore-accept = Geri yükle
backup-restore-with-settings = Ayarları ve hazır ayarları da geri yükle
backup-restore-with-settings-hint = Eksik renk profillerini (ICC) de ekler. Yedeklerin ayarları oldukları gibi kalır
backup-restore-missing-add-ons = Eksik görünümler, kamera profilleri ve eklentiler her zaman eklenir.
# One complete message owns all restore-report punctuation and word order.
# Presence keys are stable: zero/nonzero, missing/other, and none/present.
# { $count } and { $added } are numeric plural operands. { $added } is only an
# aggregate count: these legacy aggregate branches do not claim per-kind counts.
# { $damaged } is a raw path; { $problem } is rendered from its own stable status.
backup-restore-summary = Katalog geri yüklendi, { $count ->
    [one] { $count } fotoğrafla
   *[other] { $count } fotoğrafla
}{ $damaged-kind ->
    [zero] { "" }
   *[nonzero] . Hasarlı olan { $damaged } olarak saklandı
}{ $settings-kind ->
    [missing] . Yedek ayar ve hazır ayar içermiyor
   *[other] { "" }
}{ $problem-kind ->
    [none] { "" }
   *[present] . { $problem }
}{ $added-kind ->
    [zero] { "" }
   *[nonzero] . Eklendi: { $added ->
        [one] { $added } görünüm, profil veya eklenti
       *[other] { $added } görünüm, profil veya eklenti
    }
}
backup-settings-restore-failed = Ayarlar ve hazır ayarlar geri yüklenmedi: { $technical-details }
backup-add-ons-title = Bazı fotoğraflar farklı görünebilir
backup-add-ons-missing-label = Fotoğraflar bunları kullanıyor, ancak bu bilgisayarda değiller:
backup-add-ons-missing-help = Geliştir'de “Görünümler” altında görünümleri ve kamera profillerini içe aktarın, ayarlarda eklentileri kurun. Fotoğraflar düzenlemelerini korur ve sonrasında önceki gibi görünür.
backup-add-ons-failed-label = Bunlar yedekte hasarlı veya kaydedilemedi:
backup-add-ons-other-versions-label = Bu eklentiler başka bir sürümde kurulu; o sürüm saklandı:
backup-add-on-failure-look-list = görünümlerin listesi
backup-add-on-failure-plugin-disabled-list = kapalı olan eklentilerin listesi
# Raw names and freshly rendered stable failure descriptions use these complete
# list messages. The recursive `rest` value is never cached.
backup-add-on-list-one = { $name }
backup-add-on-list-two = { $first }, { $second }
backup-add-on-list-many = { $first }, { $rest }

# Shared with the parent Import session; integration keeps one copy of each.
# { $technical-details } is a raw, untranslated diagnostic, identified as
# technical details and never claimed as translated.
technical-details = Teknik ayrıntılar: { $technical-details }

# One foreign develop field issue. { $property } and { $value } are raw,
# untranslated values. { $kind } is a stable app-side key. { $value-kind } is
# "zero" without a value and "nonzero" with one; the punctuation is in
# placeables so no quotation marks render literally.
develop-field-issue = { $property }: { $kind ->
    [invalid-value] geçersiz değer
    [out-of-range] desteklenen aralığın dışında
    [duplicate-property] yinelenen özellik
    [unsupported-process-version] desteklenmeyen işlem sürümü
    [missing-process-version] işlem sürümü eksik
    [conflicting-settings] çelişen ayarlar
    [native-graph-present] yerel Lumenark düzenleme grafiği önceliklidir
    [catalog-conflict] katalog düzenlemeleri açık onay gerektirir
   *[unsupported-field] desteklenmeyen geliştirme alanı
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
    [one] { $photos } fotoğraf
   *[other] { $photos } fotoğraf
} ve { $videos ->
    [one] { $videos } video
   *[other] { $videos } video
}

# Generic action labels shared by several Library dialogs.
action-save = Kaydet
action-add = Ekle
action-delete = Sil
action-edit = Düzenle
action-remove = Kaldır
action-replace = Değiştir
action-rename = Yeniden adlandır
action-change = Değiştir
action-stop = Durdur
action-merge = Birleştir
library-stopping = Durduruluyor…

# Library module: the view, grid, loupe, and compare. Filenames, paths, and
# raw diagnostics are values, not translated fragments.
library-error-read = Kitaplık okunamadı: { $technical-details }
library-error-change = Kitaplık değiştirilemedi: { $technical-details }
library-status-opening-video = { $filename } video oynatıcıda açılıyor…
library-status-removed-from-folder = Klasörden kaldırıldı: { $count ->
    [one] { $count } fotoğraf
   *[other] { $count } fotoğraf
}
library-status-keyword-removed = Anahtar sözcük kaldırıldı: { $count ->
    [one] { $count } fotoğraf
   *[other] { $count } fotoğraf
}
library-not-available = Kitaplık kullanılamıyor. Yine de tek fotoğrafları açabilirsiniz.
library-open-photo = Fotoğraf aç…
library-no-match = Filtreyle eşleşen fotoğraf yok.
library-no-photos-here = Burada fotoğraf yok. Eklemek için bir klasöre sürükleyin.
library-empty = Kitaplığınız boş
library-import-photos = Fotoğrafları içe aktar…
library-copy-badge = Kopya { $variant }
library-new-feedback-badge = 💬 { $count } yeni
library-missing = Eksik
library-open = Aç
library-export = Dışa aktar…
library-export-hint = Seçili fotoğrafları dışa aktar
library-edits-menu = Düzenlemeler
library-edits-menu-hint = Düzenlemeleri kopyala ve yapıştır, hazır ayarları kullan veya sıfırla
library-folders-menu = Klasörler
library-change-capture-time = Çekim zamanını değiştir…
library-change-capture-time-hint = Kameranın saati yanlışsa
library-remove-from-library = Kitaplıktan kaldır…
library-delete-from-disk = ⚠ Diskten sil…
library-delete-from-disk-hint = Özgünleri, XMP yan dosyalarını ve RAW+JPEG eşlikçilerini işletim sistemi çöp kutusuna taşı. Bu yalnızca katalogdan kaldırma değildir
library-open-hint-video = Bu videoyu sistemin varsayılan oynatıcısında oynat
library-open-hint-awaited = Bu fotoğrafın önizlemesini göster
library-open-hint-edit = Bu fotoğrafı düzenle
library-no-preview = Önizleme yok
library-missing-codec-heic = { $os ->
    [linux] HEIC fotoğraflar için HEVC kod çözücülü libheif gerekir. Fedora'da RPM Fusion'dan libheif-freeworld kurun; Ubuntu ve Debian'da libheif1 ve libheif-plugin-libde265. Ardından uygulamayı yeniden başlatın
    [windows] HEIC fotoğraflar Microsoft Store'dan “HEIF Image Extensions” ve “HEVC Video Extensions” gerektirir. Ardından uygulamayı yeniden başlatın
    [macos] HEIC fotoğraflar için sistem HEVC kod çözücüsü gerekir. Ardından uygulamayı yeniden başlatın
   *[other] HEIC fotoğraflar bu sistemde açılamıyor
}
library-missing-codec-avif = { $os ->
    [linux] AVIF fotoğraflar için AV1 kod çözücülü libheif gerekir. libheif ve AV1 kod çözücü eklentisini kurun (paket adları dağıtıma göre değişir). Ardından uygulamayı yeniden başlatın
    [windows] AVIF fotoğraflar için kurulu AV1 kod çözücülü libheif gerekir. Ardından uygulamayı yeniden başlatın
    [macos] AVIF fotoğraflar için kurulu AV1 kod çözücülü libheif gerekir. Ardından uygulamayı yeniden başlatın
   *[other] AVIF fotoğraflar için kurulu AV1 kod çözücülü libheif gerekir. Ardından uygulamayı yeniden başlatın
}
library-missing-codec-jxl = { $os ->
    [linux] JPEG XL fotoğraflar için libjxl gerekir. Fedora'da libjxl kurun; Ubuntu ve Debian'da libjxl0.7 veya libjxl0.11. Ardından uygulamayı yeniden başlatın
    [windows] JPEG XL fotoğraflar için libjxl gerekir. İşletim sisteminiz için JPEG XL kitaplığını kurun; örneğin macOS'ta Homebrew ile. Ardından uygulamayı yeniden başlatın
    [macos] JPEG XL fotoğraflar için libjxl gerekir. İşletim sisteminiz için JPEG XL kitaplığını kurun; örneğin macOS'ta Homebrew ile. Ardından uygulamayı yeniden başlatın
   *[other] JPEG XL fotoğraflar için libjxl gerekir. İşletim sisteminiz için JPEG XL kitaplığını kurun; örneğin macOS'ta Homebrew ile. Ardından uygulamayı yeniden başlatın
}
library-missing-codec-webp-decode = { $os ->
    [linux] WebP fotoğraflar için libwebp gerekir. Fedora'da libwebp kurun; Ubuntu ve Debian'da libwebp7. Ardından uygulamayı yeniden başlatın
    [windows] WebP fotoğraflar için libwebp gerekir. İşletim sisteminiz için WebP kitaplığını kurun; örneğin macOS'ta Homebrew ile. Ardından uygulamayı yeniden başlatın
    [macos] WebP fotoğraflar için libwebp gerekir. İşletim sisteminiz için WebP kitaplığını kurun; örneğin macOS'ta Homebrew ile. Ardından uygulamayı yeniden başlatın
   *[other] WebP fotoğraflar için libwebp gerekir. İşletim sisteminiz için WebP kitaplığını kurun; örneğin macOS'ta Homebrew ile. Ardından uygulamayı yeniden başlatın
}
library-missing-codec-webp-export = { $os ->
    [linux] WebP dışa aktarma için libwebp ve libwebpmux gerekir. Fedora'da libwebp kurun; Ubuntu ve Debian'da libwebp7 ve libwebpmux3. Ardından uygulamayı yeniden başlatın
    [windows] WebP dışa aktarma için libwebp ve libwebpmux gerekir. İşletim sisteminiz için iki WebP kitaplığını da kurun; örneğin macOS'ta Homebrew ile. Ardından uygulamayı yeniden başlatın
    [macos] WebP dışa aktarma için libwebp ve libwebpmux gerekir. İşletim sisteminiz için iki WebP kitaplığını da kurun; örneğin macOS'ta Homebrew ile. Ardından uygulamayı yeniden başlatın
   *[other] WebP dışa aktarma için libwebp ve libwebpmux gerekir. İşletim sisteminiz için iki WebP kitaplığını da kurun; örneğin macOS'ta Homebrew ile. Ardından uygulamayı yeniden başlatın
}
library-not-for-videos = Bu yalnızca fotoğraflarla çalışır. Oynatmak için bir videoya çift tıklayın
library-back-to-grid = Izgaraya dön (Esc)
library-no-reference-photo = Referans fotoğraf yok
library-loading = Yükleniyor…
library-reference = Referans
library-candidate = Aday
library-previous-candidate = Önceki aday (sol ok tuşu)
library-next-candidate = Sonraki aday (sağ ok tuşu)
library-right-filename = Sağ: { $filename }
library-no-photo-selected = Fotoğraf seçilmedi
library-back-to-grid-button = Izgaraya dön
library-previous-photo = Önceki fotoğraf (sol ok tuşu)
library-next-photo = Sonraki fotoğraf (sağ ok tuşu)
library-position-of = { $position } / { $total }
library-grid = Izgara
library-error-compare-preview = Karşılaştırma önizlemesi güncellenemedi: { $technical-details }
library-error-preview-update = Önizleme güncellenemedi: { $technical-details }

# Library sidebar: places, folder and keyword trees, and their menus. Node
# names are user content and stay raw. { $shared } is "yes" or "no".
library-watch-folder = Klasör izle…
library-watch-folder-hint = Bir klasörde göründükleri anda yeni fotoğrafları içe aktar; örneğin bağlı bir kamerayla çekim yaparken
library-find-similar = Benzer fotoğrafları bul…
library-find-similar-hint = Şu anda gösterilen fotoğrafların görünümünü karşılaştırır; örneğin daha küçük kopyaları bulmak için. Her fotoğrafı bir kez okur, bu uzun sürebilir, ancak siz karar verene kadar hiçbir şey değişmez
library-all-photos = Tüm fotoğraflar
library-unsorted = Hiçbir klasörde değil
library-projects = Projeler
library-folders = Klasörler
library-keywords = Anahtar sözcükler
library-projects-empty = Bir çalışma bütününü gruplamak için proje oluşturun.
library-folders-empty = Bir klasör oluşturun, sonra fotoğrafları üzerine sürükleyin.
library-keywords-empty = Anahtar sözcük eklemek için fotoğrafları seçin.
library-project-settings-title = Proje ayarları
library-default-develop-preset = Varsayılan geliştir hazır ayarı
library-default-develop-preset-hint = Bu projede düzenlemesi olmayan bir fotoğraf açıldığında uygulanır
library-export-preset = Dışa aktarma hazır ayarı
library-export-preset-hint = Bu projenin fotoğrafları dışa aktarıldığında uygulanır
library-project-disk-folder = Diskteki klasör
library-project-disk-folder-hint = Bu projenin dosyaları için; yeni fotoğraflar ve dışa aktarmalar gibi. Var olan dosyalar oldukları yerde kalır
library-project-disk-folder-none = Yok. Bir klasör seçin veya yolunu girin
library-project-disk-folder-note = Yalnızca dosyaları içerir. Düzenlemeler, derecelendirmeler ve anahtar sözcükler kitaplıkta kalır; bu nedenle klasörün bir kopyası onları içermez.
library-project-originals-name = Yeni fotoğraflar için alt klasör
library-project-exports-name = Dışa aktarmalar için alt klasör
library-project-folder-used = Bu klasör “{ $project }” projesine ait, klasörünün içinde veya onu içeriyor. Başka birini seçin.
library-project-folder-names = Alt klasörlerin / veya : gibi karakterler içermeyen iki farklı ada ihtiyacı var
library-project-folder-missing = Bu klasör ve çevresindeki klasör yok veya sürücüleri bağlı değil.
library-project-folder-relative = Klasörün tam yolunu girin.
library-project-folder-on-camera = Bu klasör bir kamera veya bellek kartında. Bu bilgisayarda veya başka bir sürücüde birini seçin.
library-project-folder-failed = Klasör oluşturulamadı: { $technical-details }
library-project-folder-lost = Bu projenin klasörü orada değil. Sürücüsü bağlı olmayabilir. Taşındıysa veya yeniden adlandırıldıysa yeni yerini seçin ve kaydedin: aynı içeriğe sahip fotoğraflar orada yeniden bulunur.
library-project-all-inside = Bu projenin tüm fotoğrafları onda saklanır
library-project-elsewhere = { $total } fotoğraftan { $count } kadarı başka yerde saklanır
library-show-them = Onları göster
library-only-elsewhere = Yalnızca projenin diskteki klasörünün dışındaki fotoğraflar gösterilir
library-show-all-again = Tümünü göster
library-status-already-in = Zaten { $name } içinde
library-status-added-to = { $count ->
    [one] { $count } fotoğraf
   *[other] { $count } fotoğraf
} { $name } içine eklendi
library-delete-smart-folder-title = Akıllı klasör { $name } silinsin mi?
library-delete-smart-folder-text = { $shared ->
    [yes] Tüm fotoğraflar kitaplıkta kalır. Burada artık eşitlemez, ancak Hub'da ve diğer bilgisayarlarda kalır. Lumenark'ı kapatana kadar geri alabilirsiniz.
   *[no] Tüm fotoğraflar kitaplıkta kalır. Lumenark'ı kapatana kadar geri alabilirsiniz.
}
library-delete-folder-title = { $name } klasörü silinsin mi?
library-delete-folder-text = { $shared ->
    [yes] Alt klasörleri de silinir. Tüm fotoğraflar kitaplıkta kalır. Burada artık eşitlemez, ancak Hub'da ve diğer bilgisayarlarda kalır. Lumenark'ı kapatana kadar geri alabilirsiniz.
   *[no] Alt klasörleri de silinir. Tüm fotoğraflar kitaplıkta kalır. Lumenark'ı kapatana kadar geri alabilirsiniz.
}
library-delete-keyword-title = { $name } anahtar sözcüğü silinsin mi?
library-delete-keyword-text = İçindeki anahtar sözcüklerle birlikte tüm fotoğraflardan kaldırılır. Fotoğraflar kitaplıkta kalır. Lumenark'ı kapatana kadar geri alabilirsiniz.
library-folders-hint = Klasörler yalnızca Lumenark'ta vardır. Bir fotoğraf birkaçında olabilir ve dosyası asla taşınmaz
library-keywords-hint = Anahtar sözcüğü olan bir fotoğraf, çevresindeki anahtar sözcüklerle de bulunur
library-header-menu-hint = Aşağıda seçilenleri değiştir
library-header-menu-disabled-hint = Önce aşağıdan bir şey seçin
library-new-folder-hint = Yeni klasör
library-new-keyword-hint = Yeni anahtar sözcük
library-shared-project-locked = Bu paylaşılan projeyi değiştiremezsiniz
library-shared-project-menu = Paylaşılan proje…
library-invite-members = Davet et ve üyeler…
library-members = Üyeler…
library-sync-now = Şimdi eşitle
library-stop-sharing = Paylaşımı durdur…
library-leave = Ayrıl…
library-share = Paylaş…
library-edit-rule = Kuralı düzenle
library-project-settings-menu = Proje ayarları…
library-import-into-folder = Klasöre içe aktar…
library-new-subfolder = Yeni alt klasör
library-new-keyword-inside = İçine yeni anahtar sözcük
library-move-to = Şuraya taşı:
library-top-level = En üst düzey
library-merge-into = Şununla birleştir:
library-merge-into-hint = Bu anahtar sözcüğü tüm fotoğraflarda başka biriyle değiştir
library-delete-menu = Sil…
library-none-choice = — yok —

# Library filter bar and smart-folder rule editing. { $color } is a stable
# app-side key (the canonical catalog value), not translated data.
library-search-hint = Ara
library-at-least = En az
library-flag-picks = Seçilenler
library-flag-none = Bayrak yok
library-flag-rejects = Reddedilenler
library-flag-pick = Seç
library-flag-reject = Reddet
library-date-from = Başlangıç
library-date-to = Bitiş
library-any-time = Her zaman
library-last-days = Son { $days } gün
library-any-camera = Her kamera
library-any-lens = Her objektif
library-selected-cameras = { $count } kamera
library-selected-lenses = { $count } objektif
library-clear-filter = Filtreyi temizle
library-shown-selected = { $total } içinden { $shown } gösteriliyor, { $selected } seçili
library-select-all = Tümünü seç
library-select-none = Hiçbirini seçme
library-save-as-smart-folder = Akıllı klasör olarak kaydet
library-save-as-smart-folder-hint = Her zaman şu anda gösterilen fotoğrafları ve eşleşen yenilerini içeren bir klasör
library-rule-of = { $name } kuralı:
library-rule-hint = Solda bir klasör veya anahtar sözcük, yukarıda bir filtre seçin.
library-save-rule = Kuralı kaydet
library-save-rule-disabled-hint = Akıllı klasör başka bir akıllı klasöre dayandırılamaz
library-match-all = Tümü
library-match-all-hint = Tüm koşullar karşılanmalıdır (VE)
library-match-any = Herhangi
library-match-any-hint = Herhangi bir koşul karşılanabilir (VEYA)
library-photo-size-hint = Fotoğrafların boyutu
library-second-window-hint = Seçili fotoğrafı başka bir ekranda büyük göster
library-second-window = İkinci pencere
library-focus-mode-hint = Yalnızca fotoğrafı göster, paneller olmadan
library-focus-mode = Odak modu
library-select-photo-first = Önce bir fotoğraf seçin
library-compare = Karşılaştır
library-compare-hint = İki fotoğrafı yan yana karşılaştır
library-loupe = Lup
library-loupe-hint = Seçili fotoğrafı büyük göster
library-grid-hint = Küçük fotoğrafları göster
library-date-hint = Yıl-ay-gün
library-color-label = { $color ->
    [red] Kırmızı
    [orange] Turuncu
    [yellow] Sarı
    [green] Yeşil
    [blue] Mavi
    [purple] Mor
   *[magenta] Magenta
}

# Library details panel. Keyword paths and file names are user content.
library-select-photo-hint = Derecelendirmek veya klasörlere eklemek için bir fotoğraf seçin.
library-double-click-hint = Düzenlemek için bir fotoğrafa, oynatmak için bir videoya çift tıklayın.
library-edits-menu-button = Düzenlemeler ⏷
library-folders-menu-button = Klasörler ⏷
library-shared-no-edit = Paylaşılan projelerin bu fotoğraflarından bazılarını düzenleyemezsiniz.
library-suggest-keywords = Anahtar sözcük öner
library-suggest-keywords-hint = Yapay zekanın seçili fotoğraflar için anahtar sözcük bulmasına izin ver
library-file-missing = Dosya eksik
library-file = Dosya
library-jpeg = JPEG
library-taken = Çekildi
library-size = Boyut
# An example of a keyword below another one.
library-keyword-example-hint = Yerler/İtalya
library-keyword-remove-hint = { $path }{ "\u000A" }Kaldırmak için tıklayın
library-keyword-removable = { $name } ✖
library-keyword-removable-count = { $name } ({ $count }) ✖
library-new-folder-button = + Yeni klasör
library-remove-from-folder = Bu klasörden kaldır
library-remove-from-folder-hint = Fotoğraf kitaplıkta ve diğer klasörlerinde kalır

# Library capture-time dialog. Dates, offsets, and zone names are raw values;
# EXIF and XMP are technical tokens.
library-capture-time-title = { $count ->
    [one] { $count } fotoğrafın
   *[other] { $count } fotoğrafın
} çekim zamanını değiştir
library-capture-time-originals-stay = Özgün dosyalar oldukları gibi kalır.
library-capture-time-local-unchanged = Yerel tarih ve saat değerleri değişmeden kalır.
library-unknown = Bilinmiyor
library-new-utc-offset = Yeni UTC farkı: { $offset }
library-capture-time-restore-original = Farkı ve bölgesi dahil özgün dosya değerini geri yükle.
library-capture-time-offset-error = +02:00 veya -05:30 gibi bir fark girin veya boş bırakın
library-capture-time-exact-error = 2025-12-31 18:30:00 gibi bir tarih ve saat girin
library-reset-to-original = Özgüne sıfırla
library-move-by-amount = Bir miktar kaydır
library-move-by-amount-hint = Örneğin yanlış saat dilimiyle bir seyahatten sonra
library-later = Sonra
library-earlier = Önce
library-days = Gün
library-hours = Saat
library-minutes = Dakika
library-seconds = Saniye
library-exact-time-of-photo = Bir fotoğrafın tam zamanını girin
library-exact-time-hint = Örneğin fotoğraftaki bir saatin veya başka bir kameranın
library-others-move-same = Diğerleri aynı miktarda kayar.
library-year-month-day-hours-minutes = Yıl-ay-gün saat:dakika
library-change-utc-offset = UTC farkını değiştir
library-change-utc-offset-hint = Örneğin +02:00 veya -05:30. Adlandırılmış bölgeler dönüştürülmez.
library-offset-empty-hint = Fark bilinmiyorsa boş bırakın. Yerel saatler değişmeden kalır.
library-same-offset-all = Aynı fark her seçili fotoğrafa uygulanır.
library-previous-photo-hint = Önceki fotoğraf
library-next-photo-hint = Sonraki fotoğraf
library-photo = Fotoğraf
library-now = Şimdi
library-new = Yeni
library-stays-as-it-is = Olduğu gibi kalır
library-and-more = Ve { $count } tane daha
library-no-time-to-change = Değiştirilecek zamanı olmayan, olduğu gibi kalanlar: { $count ->
    [one] { $count } fotoğraf
   *[other] { $count } fotoğraf
}
library-status-capture-time-changed = Çekim zamanı değiştirildi: { $count ->
    [one] { $count } fotoğraf
   *[other] { $count } fotoğraf
}
library-status-capture-time-offset-changed = Çekim zamanı farkı değiştirildi: { $count ->
    [one] { $count } fotoğraf
   *[other] { $count } fotoğraf
}
library-status-capture-time-reset = Çekim zamanı sıfırlandı: { $count ->
    [one] { $count } fotoğraf
   *[other] { $count } fotoğraf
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
        [estimated] dosya değişikliğinden tahmin edildi
        [edited] düzenlendi
       *[legacy] eski
    }
    [offset-provenance] { $time } — { $offset }, { $provenance-kind ->
        [none] { "" }
        [exif] EXIF
        [xmp] XMP
        [estimated] dosya değişikliğinden tahmin edildi
        [edited] düzenlendi
       *[legacy] eski
    }
    [zone-provenance] { $time } — { $zone }, { $provenance-kind ->
        [none] { "" }
        [exif] EXIF
        [xmp] XMP
        [estimated] dosya değişikliğinden tahmin edildi
        [edited] düzenlendi
       *[legacy] eski
    }
   *[offset-zone-provenance] { $time } — { $offset }, { $zone }, { $provenance-kind ->
        [none] { "" }
        [exif] EXIF
        [xmp] XMP
        [estimated] dosya değişikliğinden tahmin edildi
        [edited] düzenlendi
       *[legacy] eski
    }
}

# Library comment thread. Author names and comment bodies are user content.
library-comments = Yorumlar
library-comments-multiple = Yorumlar bir kerede bir fotoğraf için düzenlenir. Yorumlarını okumak ve yazmak için bir fotoğraf seçin.
library-comments-video = Videoların bu sürümde yorumu yoktur.
library-no-comments-yet = Henüz yorum yok.
library-comment-signed-hint = Yeni yorumlar “{ $author }” imzasıyla eklenir. Adı İş Birliği ayarlarından değiştirin.
library-write-comment = Yorum yaz
library-delete-comment-question = Bu yorum silinsin mi?
library-status-comment-added = Yorum eklendi
library-status-comment-saved = Yorum kaydedildi
library-status-comment-deleted = Yorum silindi

# Library description and custom-field editors. { $field } and { $name } are
# stable keys or raw user content; custom field labels are user content.
library-description-field = { $field ->
    [title] Başlık
    [caption] Açıklama
    [creator] Oluşturan
   *[copyright] Telif hakkı
}
library-description-field-in-text = { $field ->
    [title] başlık
    [caption] açıklama
    [creator] oluşturan
   *[copyright] telif hakkı
}
library-gps-location-in-text = GPS konumu
library-custom-field = Özel alan
library-custom-field-in-text = “{ $name }”
library-remove-field-hint = { $field } alanını kaldır
library-status-description-changed = { $field-kind ->
    [fixed] { $field ->
        [title] Başlık
        [caption] Açıklama
        [creator] Oluşturan
        [location] GPS
       *[copyright] Telif hakkı
    }
    [custom] { $name }
   *[custom-missing] Özel alan
} değiştirildi: { $count ->
    [one] { $count } fotoğraf
   *[other] { $count } fotoğraf
}
library-remove-field-question = { $field } alanını { $count ->
    [one] { $count } fotoğraftan
   *[other] { $count } fotoğraftan
} kaldır?
library-replace-field-question = { $field } alanını { $count ->
    [one] { $count } fotoğrafta
   *[other] { $count } fotoğrafta
} değiştir?
library-description-question-text = Bazıları zaten bir tane içeriyor.
library-fill-creator-copyright = Oluşturan ve telif hakkını doldur
library-fill-creator-copyright-hint = Eksik olduğu yerlerde ayarların metinlerini kullan
library-status-creator-copyright-changed = Oluşturan ve telif hakkı: { $count ->
    [one] { $count } fotoğraf
   *[other] { $count } fotoğraf
} değiştirildi
library-custom-fields-button = Özel alanlar…
library-custom-fields-hint = Müşteri veya iş numarası gibi diğer bilgiler için alanlar ekle
library-fill-in-menu = Doldur ⏷
library-fill-in-hint = Henüz değeri olmayan özel alanlar için bir şablon kullan
library-status-template-nothing = { $name }: doldurulacak bir şey yoktu
library-status-template-changed = { $name }: { $count ->
    [one] { $count } fotoğraf
   *[other] { $count } fotoğraf
} değiştirildi
library-error-gps-location = Bu bir GPS konumu değil: 48.505, 2.26 gibi derece kullanın
library-different-values = Farklı değerler
library-location-hint = 48.505, 2.26 gibi
library-error-find-photos-without-metadata = Meta verisiz fotoğraflar bulunamadı: { $technical-details }
library-error-read-photos-metadata = Fotoğrafların meta verileri okunamadı: { $technical-details }
library-template-added-hint = Oluşturan veya telif hakkı olmayan içe aktarılan fotoğraflara eklendi.
library-your-name-hint = Adınız
library-copyright-hint = © { "{year}" } Adınız
library-year-hint = { "{year}" } bir fotoğrafın çekildiği yıldır.

# Library photo merging. { $kind } and { $projection } are stable app-side
# keys; file names are raw values.
library-merge-to-hdr = HDR'ye birleştir…
library-merge-to-hdr-hint = Farklı pozlamalara sahip aynı sahnenin RAW fotoğraflarından tek fotoğraf oluşturur. Aydınlık ve karanlık bölümlerde ayrıntıları vardır ve RAW fotoğraf gibi düzenlenebilir
library-merge-to-panorama = Panoramaya birleştir…
library-merge-to-panorama-hint = Örtüşen RAW fotoğraflardan tek geniş bir fotoğraf oluşturur. RAW fotoğraf gibi düzenlenebilir
library-status-merge-wait = Diğer fotoğraflar birleştirilene kadar bekleyin
library-status-merge-select-two = En az iki farklı fotoğraf seçin
library-merge-title = { $count ->
    [one] { $count } fotoğrafı
   *[other] { $count } fotoğrafı
} { $kind ->
    [hdr] HDR'ye birleştir
   *[panorama] panoramaya birleştir
}
library-merge-saved-as = Fotoğrafların yanında DNG dosyası olarak kaydedilir. Onlar oldukları gibi kalır.
library-merge-problem-raw-only = Yalnızca RAW fotoğraflar birleştirilebilir
library-merge-problem-too-many = En fazla { $max } fotoğraf seçin
library-merge-problem-cameras = Fotoğraflar farklı kameralardan
library-status-merging = Fotoğraflar birleştiriliyor…
library-status-merging-stopped = Birleştirme durduruldu
library-error-merge = Fotoğraflar birleştirilemedi: { $technical-details }
library-merge-progress = Fotoğraflar birleştiriliyor
library-hdr-description = Yeni fotoğraf, orta pozlamalı olan gibi görünür, ancak aydınlık ve karanlık bölümlerdeki ayrıntıları korur. Geliştir'de onları göstermek için Pozlamayı azaltın ve Gölgeleri artırın.
library-hdr-align = Fotoğrafları hizala
library-hdr-align-hint = Tripod olmadan çekilen fotoğraflar için
library-hdr-remove-movement = Hareketi kaldır
library-hdr-remove-movement-hint = Bir şeyin hareket ettiği yerlerde yalnızca bir fotoğraf kullanır; örneğin kişiler veya yapraklar
library-panorama-description = Fotoğraflar örtüşmelidir; en iyisi üçte bir oranında, ve aynı yerden çekilmelidir. Sıraları önemli değildir.
library-projection = İzdüşüm
library-projection-name = { $projection ->
    [automatic] Otomatik
    [perspective] Perspektif
    [cylinder] Silindir
   *[sphere] Küre
}
library-projection-hint = { $projection ->
    [automatic] Fotoğrafların ne kadarını gösterdiğine göre izdüşümü seçer
    [perspective] Tüm düz çizgiler düz kalır. Dar görünümler için
    [cylinder] Dik çizgiler düz kalır. Geniş görünümler için
   *[sphere] Geniş ve yüksek görünümler için; tüm çevreme kadar
}
library-panorama-crop = Boş kenarları kırp
library-panorama-crop-hint = Panoramanın kenarları düz değildir. Bu olmadan çevresindeki bölümler siyah olur
library-status-merged = { $name } olarak birleştirildi{ $not-aligned-kind ->
    [zero] { "" }
   *[nonzero] { ". " }{ $not-aligned ->
        [one] { $not-aligned } fotoğraf
       *[other] { $not-aligned } fotoğraf
    } hizalanamadı
}

# Library missing-file search. Paths and reasons are raw values. { $state } is
# "stopped" or "finished"; the *-kind arguments are "zero" or "nonzero".
library-find-missing-file = Eksik dosyayı bul…
library-find-missing-file-hint = Dosyanın şimdi nerede olduğunu seçin. Aynı şekilde taşınan diğer eksik fotoğraflar da bulunur
library-search-folder-button = Eksik dosyalar için klasör ara…
library-search-folder-hint = Kitaplığın tüm eksik dosyalarını bir klasörde ve alt klasörlerinde ada ve içeriğe göre arar
library-missing-files = Eksik dosyalar: { $count }
library-missing-files-hint = Dosyaları taşındı, yeniden adlandırıldı veya silindi, ya da diskleri bağlı değil
library-show-only-these = Yalnızca bunları göster
library-status-wait-search-import = Geçerli arama veya içe aktarma bitene kadar bekleyin
library-status-looking-for-missing = Eksik dosyalar aranıyor…
library-error-check-files = Dosyalar kontrol edilemedi: { $technical-details }
library-error-no-file-found = Dosya yeniden bulunamadı: { $technical-details }
library-stop-search = Aramayı durdur
library-progress-of = { $done } / { $total }
library-status-search-result = { $state ->
    [stopped] Arama durduruldu
   *[finished] Arama bitti
}: { $found ->
    [one] { $found } fotoğraf
   *[other] { $found } fotoğraf
} yeniden bulundu{ $companions-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $companions } RAW fotoğrafın JPEG'i
}{ $missing-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $missing } hâlâ eksik
}{ $failed-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $failed } okunamadı
}{ $details-kind ->
    [zero] { "" }
   *[nonzero] { ": " }{ $technical-details }
}
library-find-file-dialog-title = { $name } bul
library-search-folder-dialog-title = Eksik dosyalar için klasör ara

# Library RAW+JPEG pairs.
library-combine-pairs = RAW ve JPEG'i birleştir
library-combine-pairs-hint = Aynı ada sahip seçili RAW ve JPEG veya HEIC fotoğrafları, aynı klasördeyseler veya aynı anda çekildilerse tek fotoğraf olur. Dosyalar oldukları yerde kalır
library-separate-pairs = RAW ve JPEG'i ayır
library-separate-pairs-hint = JPEG, aynı meta veriye sahip ancak düzenlemesiz kendi fotoğrafı olur
library-error-find-pairs = RAW ve JPEG çiftleri bulunamadı: { $technical-details }
library-status-pairs-not-combined-copies = Birleştirilmedi, çünkü JPEG'in sanal kopyaları var. Önce onları kaldırın
library-status-pairs-none-selected = Aynı ada sahip RAW ve JPEG fotoğrafları seçili değil
library-status-pairs-combined = RAW ve JPEG birleştirildi: { $count ->
    [one] { $count } fotoğraf
   *[other] { $count } fotoğraf
}
library-error-combine-pairs = RAW ve JPEG birleştirilemedi: { $technical-details }
library-pair-question-title = { $count ->
    [one] { $count } fotoğrafın
   *[other] { $count } fotoğrafın
} RAW ve JPEG'ini birleştir?
library-pair-question-text = RAW ve JPEG fotoğrafın derecelendirmeleri, etiketleri, bayrakları veya metinleri farklı, ya da JPEG'in düzenlemeleri var. Hangilerini tutmak istersiniz? İkisinin de anahtar sözcükleri ve klasörleri korunur.
action-combine = Birleştir
library-pair-raw-choice = RAW fotoğrafınkileri
library-pair-raw-hint = JPEG fotoğrafın düzenlemeleri silinir. Bu geri alınamaz.
library-pair-jpeg-choice = JPEG fotoğrafınkileri
library-pair-jpeg-hint = Düzenlemeleri varsa, RAW fotoğrafınkilerin yerine geçer; onlar geçmişte kalır. RAW fotoğrafta farklı görünebilirler.
library-error-separate-pairs = RAW ve JPEG ayrılamadı: { $technical-details }
library-status-pairs-separated = RAW ve JPEG ayrıldı: { $count ->
    [one] { $count } fotoğraf
   *[other] { $count } fotoğraf
}{ $failed-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $failed } başarısız
}{ $details-kind ->
    [zero] { "" }
   *[nonzero] { ": " }{ $technical-details }
}

# Library similar-photo search and review. { $state } is "stopped", "no-new",
# "none", or "found"; { $choice } is "skip", "replace", or "keep-both"; the
# *-kind and sep-* arguments are stable app-side keys.
library-status-looking-for-similar = Benzer fotoğraflar aranıyor…
library-error-find-similar = Benzer fotoğraflar bulunamadı: { $technical-details }
library-similar-photos-button = Benzer fotoğraflar: { $count ->
    [one] { $count } grup
   *[other] { $count } grup
}…
library-show-kept-button = Daha önce tutulan { $count ->
    [one] { $count } fotoğrafı
   *[other] { $count } fotoğrafı
} göster…
library-show-kept-hint = Tutmak istediğiniz benzer fotoğraflar hakkında yeniden karar verin
library-similar-stop-hint = Daha önce karşılaştırılan fotoğraflar bir sonraki sefere yeniden okunmaz
library-similar-progress-hint = Benzer fotoğraflar aranıyor
library-status-similar-found = { $state ->
    [stopped] Benzer fotoğraf araması durduruldu. Bir sonraki oradan devam eder
    [no-new] { $count ->
        [one] { $count } fotoğraf arasında
       *[other] { $count } fotoğraf arasında
    } yeni benzer fotoğraf yok
    [none] { $count ->
        [one] { $count } fotoğraf arasında
       *[other] { $count } fotoğraf arasında
    } benzer fotoğraf yok
   *[found] { $groups ->
        [one] { $groups } tane
       *[other] { $groups } tane
    } benzer fotoğraf grubu, { $count ->
        [one] { $count } fotoğraf arasında
       *[other] { $count } fotoğraf arasında
    } bulundu
}{ $kept-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $kept } daha önce tutulan
}{ $left-out-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $left-out } karşılaştırılamadı
}
library-similar-choice-name = { $choice ->
    [skip] Kaldır
    [replace] Değiştir
   *[keep-both] İkisini de tut
}
library-similar-choice-description = { $choice ->
    [skip] Yalnızca soldaki fotoğraf kalsın
    [replace] Sağ fotoğrafın dosyası, soldakinin düzenlemeleri
   *[keep-both] İkisi de kalır ve bir daha birlikte bulunmazlar
}
library-similar-choice-key-hint = { $choice ->
    [skip] Uyguladığınızda sağdaki fotoğraf kitaplıktan kaldırılır.
    [replace] Soldaki fotoğraf dosyası dışında her şeyi korur. Sağdaki girdi kendi düzenlemeleriyle kaldırılır. Önceki dosya diskte kalır.
   *[keep-both] Birine başka bir dosya verilene kadar.
} Ayrıca { $number } tuşu
library-similar-choice-disabled-hint = RAW dosyası ve başka bir biçim birbirinin yerine geçemez; RAW ve JPEG dosyasından oluşan fotoğraflar da geçemez
library-similar-kept-before = Daha önce tutulan
library-similar-undecided = Kararsız
library-similar-stays = Kalır
library-similar-similar = Benzer
library-similar-better-hint = Soldaki fotoğrafın yerine kalır, ona sonra karar verirsiniz
library-similar-remove-rest = Kalanları kaldır
library-similar-remove-rest-hint = Karar vermediğiniz bu grubun tüm fotoğraflarını kaldırın. Seçimlerinizi uygulamadan önce hiçbir şey olmaz
library-similar-measuring = Keskinlik karşılaştırılıyor…
library-similar-undecided-count = { $count } kararsız
library-similar-apply = Seçimleri uygula
library-similar-apply-confirm = Seçimleri uygula…
library-similar-apply-disabled-hint = Henüz seçim yok. Kararsız fotoğraflar kalır
library-similar-decisions-summary = Kaldır: { $removed } · Değiştir: { $replaced } · Tut: { $kept }
library-status-similar-applied = Benzer fotoğraflar: { $replaced-kind ->
    [zero] { "" }
   *[nonzero] { $replaced } değiştirildi
}{ $removed-kind ->
    [zero] { "" }
   *[nonzero] { $sep-removed ->
        [yes] { ", " }
       *[no] { "" }
    }{ $removed } kaldırıldı
}{ $kept-kind ->
    [zero] { "" }
   *[nonzero] { $sep-kept ->
        [yes] { ", " }
       *[no] { "" }
    }{ $kept } tutuldu
}
library-similar-question-text = { $replaced-kind ->
    [zero] { "" }
   *[nonzero] { $replaced ->
        [one] { $replaced } fotoğraf
       *[other] { $replaced } fotoğraf
    } başka dosya kullanacak ve düzenlemeleri koruyacak.
}{ $removed-kind ->
    [zero] { "" }
   *[nonzero] { $sep-removed ->
        [yes] { " " }
       *[no] { "" }
    }{ $removed ->
        [one] { $removed } fotoğraf
       *[other] { $removed } fotoğraf
    } sanal kopyalarıyla, düzenlemeleriyle, derecelendirmeleriyle ve anahtar sözcükleriyle kaldırılacak.
}{ $kept-kind ->
    [zero] { "" }
   *[nonzero] { $sep-kept ->
        [yes] { " " }
       *[no] { "" }
    }{ $kept ->
        [one] { $kept } fotoğraf
       *[other] { $kept } fotoğraf
    } tutulacak ve bir daha benzer olarak bulunmayacak.
}
library-similar-close-question = { $count ->
    [one] { $count } seçimi
   *[other] { $count } seçimi
} uygulamadan kapat?
library-similar-close-text = Tüm fotoğraflar oldukları gibi kalır.
action-close = Kapat
library-similar-apply-question = { $count ->
    [one] { $count } seçimi
   *[other] { $count } seçimi
} uygula?
action-apply = Uygula
library-similar-undo-hint = Lumenark'ı kapatana kadar bunu geri alabilirsiniz.
library-similar-undo-hover-hint = Lumenark'ı kapatana kadar bunu geri alabilirsiniz
library-similar-show-kept-button = Daha önce tutulan { $count } öğeyi göster…
library-similar-show-kept-hint = Tutmak istediğiniz benzer fotoğraflarla yeniden ara
library-similar-keep-files = Kaldırılan dosyaları diskte tut
library-similar-trash-files = Kaldırılan dosyaları çöp kutusuna taşı
library-similar-trash-warning = ⚠ Özgünler, XMP yan dosyaları ve RAW fotoğrafların JPEG dosyaları klasörlerinden çıkar. Bunu geri alamazsınız; kitaplığın önceki değişiklikleri de sonrasında geri alınamaz
library-status-similar-wait-loaded = İki fotoğraf da yüklenene kadar bekleyin, sonra tekrar deneyin
library-error-similar-save-edits = Düzenlemeleri kaydetme başarısız olduğu için hiçbir şey değişmedi: { $technical-details }
library-similar-all-photos = Tüm fotoğraflar
library-similar-all-photos-hint = Tüm fotoğraflara dön (Esc)
library-similar-group-of = Grup { $group } / { $groups }, { $count ->
    [one] { $count } fotoğraf
   *[other] { $count } fotoğraf
}
library-similar-identical = Dosyalar aynı
library-similar-look-alike = Benzer görünüyorlar. Bir kopya veya aynı konunun başka bir fotoğrafı olabilir
library-similar-not-compared = Karşılaştırılmadı: { $count ->
    [one] { $count } fotoğraf
   *[other] { $count } fotoğraf
}
library-similar-missing-files = Eksik olan dosyalar: { $count }
library-similar-not-read = Okunmadı
library-similar-apply-first = Önce seçimlerinizi uygulayın
library-similar-video = Video

# Library undo and redo. { $step } is the stable LibraryStepKind key; { $verb } and
# { $travel } are the stable keys "undo" or "redo".
library-undo = Geri al
library-redo = Yinele
library-undo-hint = { $travel ->
    [undo] Geri al
   *[redo] Yinele
}: { $step ->
    [add-to-folder] Klasöre ekleme
    [remove-from-folder] Klasörden kaldırma
    [create-folder] Klasör oluşturma
    [create-smart-folder] Akıllı klasör oluşturma
    [create-project] Proje oluşturma
    [project-settings] Proje ayarları
    [change-smart-folder] Akıllı klasör değiştirme
    [move-folder] Klasör taşıma
    [rename-folder] Klasör yeniden adlandırma
    [delete-folder] Klasör silme
    [add-keyword] Anahtar sözcük ekleme
    [create-keyword] Anahtar sözcük oluşturma
    [remove-keyword] Anahtar sözcük kaldırma
    [rename-keyword] Anahtar sözcük yeniden adlandırma
    [move-keyword] Anahtar sözcük taşıma
    [merge-keywords] Anahtar sözcükleri birleştirme
    [delete-keyword] Anahtar sözcük silme
    [custom-field] Özel alan
    [metadata-template] Meta veri şablonu
    [remove-from-library] Kitaplıktan kaldırma
    [resolve-similar] Benzer fotoğraflara karar verme
    [rating] Derecelendirme
    [label] Etiket
    [flag] Bayrak
    [title] Başlık
    [caption] Açıklama
    [creator] Oluşturan
    [copyright] Telif hakkı
    [location] Konum
    [creator-and-copyright] Oluşturan ve telif hakkı
    [capture-time] Çekim zamanı
    [capture-time-offset] Çekim zamanı farkı
    [import] İçe aktarma
   *[reset-capture-time] Çekim zamanı sıfırlama
}
library-nothing-to-undo = { $travel ->
    [undo] Geri alınacak bir şey yok
   *[redo] Yinelenecek bir şey yok
}
library-status-nothing-to-travel = { $travel ->
    [undo] Kitaplıkta geri alınacak bir şey yok
   *[redo] Kitaplıkta yinelenecek bir şey yok
}
library-status-travel = { $verb ->
    [undo] Geri alındı
   *[redo] Yinelendi
}: { $step ->
    [add-to-folder] Klasöre ekleme
    [remove-from-folder] Klasörden kaldırma
    [create-folder] Klasör oluşturma
    [create-smart-folder] Akıllı klasör oluşturma
    [create-project] Proje oluşturma
    [project-settings] Proje ayarları
    [change-smart-folder] Akıllı klasör değiştirme
    [move-folder] Klasör taşıma
    [rename-folder] Klasör yeniden adlandırma
    [delete-folder] Klasör silme
    [add-keyword] Anahtar sözcük ekleme
    [create-keyword] Anahtar sözcük oluşturma
    [remove-keyword] Anahtar sözcük kaldırma
    [rename-keyword] Anahtar sözcük yeniden adlandırma
    [move-keyword] Anahtar sözcük taşıma
    [merge-keywords] Anahtar sözcükleri birleştirme
    [delete-keyword] Anahtar sözcük silme
    [custom-field] Özel alan
    [metadata-template] Meta veri şablonu
    [remove-from-library] Kitaplıktan kaldırma
    [resolve-similar] Benzer fotoğraflara karar verme
    [rating] Derecelendirme
    [label] Etiket
    [flag] Bayrak
    [title] Başlık
    [caption] Açıklama
    [creator] Oluşturan
    [copyright] Telif hakkı
    [location] Konum
    [creator-and-copyright] Oluşturan ve telif hakkı
    [capture-time] Çekim zamanı
    [capture-time-offset] Çekim zamanı farkı
    [import] İçe aktarma
   *[reset-capture-time] Çekim zamanı sıfırlama
}{ $count-kind ->
    [nodes] { "" }
    [nothing] { ", " }değiştirilecek bir şey kalmadı
   *[count] { ", " }{ $count ->
        [one] { $count } fotoğraf
       *[other] { $count } fotoğraf
    }
}

# Library removal and trash. Paths and reasons are raw values. { $note-kind } is
# "zero", "told", or "told-and-deleted".
library-undo-import-question = { $count ->
    [one] { $count } fotoğrafın
   *[other] { $count } fotoğrafın
} içe aktarmasını geri al?
library-undo-import-text = Kitaplıktan kaldırılırlar; içe aktarmadan beri değiştirdiğiniz her şeyle birlikte. Dosyaları diskte kalır ve kitaplığın önceden sahip olduğu fotoğraflar oldukları gibi kalır. Yinele, kitaplıkta başka bir şey değiştirene veya Lumenark'ı kapatana kadar her şeyi geri getirir.{ $note-kind ->
    [zero] { "" }
    [told] { " " }Paylaşılan bir projesi olan diğerlerine bildirilir, dosyaları da kalır.
   *[told-and-deleted] { " " }Paylaşılan projedeki diğerlerine bildirilir, aldıkları dosyalar kendi çöp kutularına gider.
}
library-undo-import-confirm = İçe aktarmayı geri al
library-undo-import-decline = Fotoğrafları tut
library-remove-question = { $count ->
    [one] { $count } fotoğrafı
   *[other] { $count } fotoğrafı
} kitaplıktan kaldır?
library-remove-text = Düzenlemeleri, derecelendirmeleri ve anahtar sözcükleri silinir. Lumenark'ı kapatana kadar bunu geri alabilirsiniz. Dosyalar diskte kalır. Fotoğrafları yalnızca burada gizlemek için bunun yerine klasörden kaldırın.{ $note-kind ->
    [zero] { "" }
    [told] { " " }Paylaşılan bir projesi olan diğerlerine bildirilir, dosyaları da kalır.
   *[told-and-deleted] { " " }Paylaşılan projedeki diğerlerine bildirilir, aldıkları dosyalar kendi çöp kutularına gider.
}
library-remove-confirm = Kitaplıktan kaldır
library-status-removed-from-library = { $count ->
    [one] { $count } fotoğraf
   *[other] { $count } fotoğraf
} kitaplıktan kaldırıldı
library-error-save-edits = Düzenlemeler kaydedilemedi: { $technical-details }
library-trash-question = { $count ->
    [one] { $count } fotoğrafı
   *[other] { $count } fotoğrafı
} çöp kutusuna taşı?
library-trash-text = Özgün fotoğraflar, var olan XMP yan dosyaları (her iki adlandırma kuralı) ve yan dosyalarıyla RAW+JPEG eşlikçileri işletim sistemi çöp kutusuna/geri dönüşüm kutusuna taşınır, kalıcı olarak silinmez. Bir fotoğrafın tüm dosyaları başarıyla taşındıktan sonra katalog girdileri, düzenlemeleri, derecelendirmeleri ve anahtar sözcükleri kaldırılır. Seçilmemiş sanal kopyaları olan paylaşılan özgünler atlanır. İçe aktarmalar, izlenen klasörler, dışa aktarmalar, yan dosya yazma veya fotoğraf yüklemeleri etkinse Lumenark beklemenizi ve yeniden denemenizi ister. Lumenark bu işlemi geri alamaz ve kitaplık geri al/yinele geçmişini temizler. Bir dosya başarısız olursa önceki dosyalar çoktan çöp kutusunda olabilir; rapor onları listeler. İşletim sistemi üzerinden kurtarın ve yeniden içe aktarın{ $note-kind ->
    [zero] { "" }
    [told] { " " }Paylaşılan bir projesi olan diğerlerine bildirilir, dosyaları da kalır.
   *[told-and-deleted] { " " }Paylaşılan projedeki diğerlerine bildirilir, aldıkları dosyalar kendi çöp kutularına gider.
}
action-move-to-trash = Çöp kutusuna taşı
library-trash-warning = ⚠ Dosyalar mevcut klasörlerinden çıkar. Bu, yalnızca katalogdan kaldırmadan ayrıdır
library-error-trash-save-edits = Düzenlemeleri kaydetme başarısız olduğu için dosyalar taşınmadı: { $technical-details }
library-error-files-not-moved-busy = Dosyalar taşınmadı: İçe aktarmaların, izlenen klasörlerin, dışa aktarmaların, yan dosya yazmanın ve fotoğraf yüklemelerinin bitmesini bekleyin, sonra tekrar deneyin
library-status-trash = { $removed-kind ->
    [zero] Kitaplıktan fotoğraf kaldırılmadı
   *[nonzero] { $removed ->
        [one] { $removed } fotoğraf
       *[other] { $removed } fotoğraf
    } çöp kutusuna taşındı
}{ $failed-kind ->
    [zero] { " (" }{ $files } dosya{ ")" }
   *[nonzero] { "; " }{ $failed ->
        [one] { $failed } fotoğraf
       *[other] { $failed } fotoğraf
    } başarısız
}{ $details-kind ->
    [zero] { "" }
   *[nonzero] { ": " }{ $problem-kind ->
        [refresh-failed] Dosyalar taşındı, ancak kitaplığı yenileme başarısız: { $technical-details }
        [recheck-photo-failed] İşlemeden önce fotoğraf yeniden kontrol edilemedi: { $technical-details }
        [changed-before-processing] İşlemeden önce katalog veya dosyalar değişti. Girdileri korundu; çöp kutusu işlemini yeniden deneyin
        [catalog-changed-during-move] Dosyalar taşınırken katalog değişti. Girdileri korundu; başka dosya taşınmadı
        [recheck-catalog-failed] Dosyalar taşınırken katalog yeniden kontrol edilemedi: { $technical-details }. Girdileri korundu; başka dosya taşınmadı
        [move-failed] { $problem-path } çöp kutusuna taşınamadı: { $technical-details }
        [catalog-changed-retry] Dosyalar taşınırken katalog değişti. Girdileri korundu; çöp kutusu işlemini yeniden deneyin
        [catalog-remove-failed] Dosyalar çöp kutusuna taşındı, ancak katalog girdilerini kaldırma başarısız: { $technical-details }
        [same-file-as-companion] Özgün ve eşlikçisi aynı dosya
        [compare-companion-failed] Özgün ve eşlikçisi karşılaştırılamadı: { $technical-details }
        [inspect-sidecars-failed] { $problem-path } için yan dosyalar incelenemedi: { $technical-details }
        [sidecar-cataloged-as-photo] Yan dosya { $problem-path } aynı zamanda { $problem-other } fotoğrafı olarak kataloglandı
        [check-sidecar-cataloged-failed] Yan dosyanın { $problem-path } kataloglanıp kataloglanmadığı kontrol edilemedi: { $technical-details }
        [check-sidecar-ownership-failed] { $problem-path } için yan dosya sahipliği kontrol edilemedi: { $technical-details }
        [sidecar-shared] Yan dosya { $problem-path } aynı zamanda { $problem-other } tarafından kullanılıyor; onu paylaşan her fotoğrafı seçin
        [file-shared] { $problem-path } aynı zamanda { $problem-other } tarafından kullanılıyor (katalog kimliği { $problem-catalog-id }). Çöp kutusuna taşımadan önce her sanal kopyayı ve referansı seçin
        [not-regular-file] { $problem-path } düzenli bir dosya değil
        [file-missing] { $problem-path } eksik
        [file-inaccessible] { $problem-path } erişilemiyor: { $technical-details }
        [check-shared-failed] { $problem-path } paylaşılıp paylaşılmadığı kontrol edilemedi: { $technical-details }
        [duplicate-path-in-plan] { $problem-path } silme planında birden fazla yola sahip; etkilenen birimler için dosya taşınmadı
        [same-file-check-failed] { $problem-path } ve { $problem-other } aynı dosya mı kontrol edilemedi: { $technical-details }; etkilenen birimler için dosya taşınmadı
       *[raw] { $technical-details }
    }
}
library-trash-report-title = ⚠ Çöp kutusu işlemi ilgi gerektiriyor
library-trash-report-text = Başarısız fotoğraflar kitaplıkta kalır. Taşınmış dosyalar işletim sistemi çöp kutusundadır ve Lumenark tarafından geri alınamaz
library-trash-failure = { $path }{ "\u000A" }Teknik ayrıntılar: { $problem-kind ->
    [refresh-failed] Dosyalar taşındı, ancak kitaplığı yenileme başarısız: { $technical-details }
    [recheck-photo-failed] İşlemeden önce fotoğraf yeniden kontrol edilemedi: { $technical-details }
    [changed-before-processing] İşlemeden önce katalog veya dosyalar değişti. Girdileri korundu; çöp kutusu işlemini yeniden deneyin
    [catalog-changed-during-move] Dosyalar taşınırken katalog değişti. Girdileri korundu; başka dosya taşınmadı
    [recheck-catalog-failed] Dosyalar taşınırken katalog yeniden kontrol edilemedi: { $technical-details }. Girdileri korundu; başka dosya taşınmadı
    [move-failed] { $problem-path } çöp kutusuna taşınamadı: { $technical-details }
    [catalog-changed-retry] Dosyalar taşınırken katalog değişti. Girdileri korundu; çöp kutusu işlemini yeniden deneyin
    [catalog-remove-failed] Dosyalar çöp kutusuna taşındı, ancak katalog girdilerini kaldırma başarısız: { $technical-details }
    [same-file-as-companion] Özgün ve eşlikçisi aynı dosya
    [compare-companion-failed] Özgün ve eşlikçisi karşılaştırılamadı: { $technical-details }
    [inspect-sidecars-failed] { $problem-path } için yan dosyalar incelenemedi: { $technical-details }
    [sidecar-cataloged-as-photo] Yan dosya { $problem-path } aynı zamanda { $problem-other } fotoğrafı olarak kataloglandı
    [check-sidecar-cataloged-failed] Yan dosyanın { $problem-path } kataloglanıp kataloglanmadığı kontrol edilemedi: { $technical-details }
    [check-sidecar-ownership-failed] { $problem-path } için yan dosya sahipliği kontrol edilemedi: { $technical-details }
    [sidecar-shared] Yan dosya { $problem-path } aynı zamanda { $problem-other } tarafından kullanılıyor; onu paylaşan her fotoğrafı seçin
    [file-shared] { $problem-path } aynı zamanda { $problem-other } tarafından kullanılıyor (katalog kimliği { $problem-catalog-id }). Çöp kutusuna taşımadan önce her sanal kopyayı ve referansı seçin
    [not-regular-file] { $problem-path } düzenli bir dosya değil
    [file-missing] { $problem-path } eksik
    [file-inaccessible] { $problem-path } erişilemiyor: { $technical-details }
    [check-shared-failed] { $problem-path } paylaşılıp paylaşılmadığı kontrol edilemedi: { $technical-details }
    [duplicate-path-in-plan] { $problem-path } silme planında birden fazla yola sahip; etkilenen birimler için dosya taşınmadı
    [same-file-check-failed] { $problem-path } ve { $problem-other } aynı dosya mı kontrol edilemedi: { $technical-details }; etkilenen birimler için dosya taşınmadı
   *[raw] { $technical-details }
}{ $moved-kind ->
    [zero] { "" }
   *[nonzero] { "\u000A" }Çöp kutusuna taşındı:{ $moved }
}
library-trash-see-report = Raporu gör
# problem-kind is a stable TrashProblem key; problem-path, problem-other, and
# problem-catalog-id are raw payloads; technical-details is the raw OS or
# service diagnostic. The "Technical details: " prefix matches the previous
# TechnicalDetails wrapper used at the refresh-error display site.
trash-problem-text = Teknik ayrıntılar: { $problem-kind ->
    [refresh-failed] Dosyalar taşındı, ancak kitaplığı yenileme başarısız: { $technical-details }
    [recheck-photo-failed] İşlemeden önce fotoğraf yeniden kontrol edilemedi: { $technical-details }
    [changed-before-processing] İşlemeden önce katalog veya dosyalar değişti. Girdileri korundu; çöp kutusu işlemini yeniden deneyin
    [catalog-changed-during-move] Dosyalar taşınırken katalog değişti. Girdileri korundu; başka dosya taşınmadı
    [recheck-catalog-failed] Dosyalar taşınırken katalog yeniden kontrol edilemedi: { $technical-details }. Girdileri korundu; başka dosya taşınmadı
    [move-failed] { $problem-path } çöp kutusuna taşınamadı: { $technical-details }
    [catalog-changed-retry] Dosyalar taşınırken katalog değişti. Girdileri korundu; çöp kutusu işlemini yeniden deneyin
    [catalog-remove-failed] Dosyalar çöp kutusuna taşındı, ancak katalog girdilerini kaldırma başarısız: { $technical-details }
    [same-file-as-companion] Özgün ve eşlikçisi aynı dosya
    [compare-companion-failed] Özgün ve eşlikçisi karşılaştırılamadı: { $technical-details }
    [inspect-sidecars-failed] { $problem-path } için yan dosyalar incelenemedi: { $technical-details }
    [sidecar-cataloged-as-photo] Yan dosya { $problem-path } aynı zamanda { $problem-other } fotoğrafı olarak kataloglandı
    [check-sidecar-cataloged-failed] Yan dosyanın { $problem-path } kataloglanıp kataloglanmadığı kontrol edilemedi: { $technical-details }
    [check-sidecar-ownership-failed] { $problem-path } için yan dosya sahipliği kontrol edilemedi: { $technical-details }
    [sidecar-shared] Yan dosya { $problem-path } aynı zamanda { $problem-other } tarafından kullanılıyor; onu paylaşan her fotoğrafı seçin
    [file-shared] { $problem-path } aynı zamanda { $problem-other } tarafından kullanılıyor (katalog kimliği { $problem-catalog-id }). Çöp kutusuna taşımadan önce her sanal kopyayı ve referansı seçin
    [not-regular-file] { $problem-path } düzenli bir dosya değil
    [file-missing] { $problem-path } eksik
    [file-inaccessible] { $problem-path } erişilemiyor: { $technical-details }
    [check-shared-failed] { $problem-path } paylaşılıp paylaşılmadığı kontrol edilemedi: { $technical-details }
    [duplicate-path-in-plan] { $problem-path } silme planında birden fazla yola sahip; etkilenen birimler için dosya taşınmadı
    [same-file-check-failed] { $problem-path } ve { $problem-other } aynı dosya mı kontrol edilemedi: { $technical-details }; etkilenen birimler için dosya taşınmadı
   *[raw] { $technical-details }
}

# Library sidecar writing and re-import. Paths, property names, values, and
# reasons are raw. The *-kind arguments are "zero" or "nonzero".
library-save-sidecars = Düzenlemeleri ve meta veriyi yan dosyaya kaydet
library-save-sidecars-hint = Her fotoğrafın yanında bir XMP dosyası oluşturur veya günceller. Diğer uygulamalar ondan derecelendirmeleri, anahtar sözcükleri, başlıkları ve daha fazlasını okuyabilir. Düzenlemeler dahil edilir, ancak onları yalnızca Lumenark anlar
library-reimport-sidecars = Yan dosyadan meta veriyi yeniden içe aktar…
library-error-find-sidecar-changes = Yan dosyalar için değişiklikler bulunamadı: { $technical-details }
library-error-write-sidecars = Yan dosyalar yazılamadı: { $technical-details }
library-status-sidecars-not-written = { $count ->
    [one] { $count } yan dosya yazılmadı, ayarlara bakın
   *[other] { $count } yan dosya yazılmadı, ayarlara bakın
}{ $details-kind ->
    [zero] { "" }
   *[nonzero] { ": " }{ $technical-details }
}
library-status-sidecars-unread = { $count ->
    [one] { $count } başka meta verili yan dosya üzerine yazılmadı, ayarlara bakın
   *[other] { $count } başka meta verili yan dosya üzerine yazılmadı, ayarlara bakın
}
library-error-sidecars-save-edits = Düzenlemeleri kaydetme başarısız olduğu için yan dosyalar kaydedilmedi: { $technical-details }
library-status-saving-sidecars = Yan dosyalar kaydediliyor…
library-error-save-sidecars = Yan dosyalar kaydedilemedi: { $technical-details }
library-status-sidecars-saved = Yan dosyalar: { $saved } kaydedildi{ $empty-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $empty } kaydedilecek bir şey yok
}{ $copies-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $copies } kaydedilmedi, çünkü sanal kopyaların yan dosyası yok
}{ $unread-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $unread } başka meta veriyle üzerine yazılmadı
}{ $failed-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $failed } başarısız
}{ $details-kind ->
    [zero] { "" }
   *[nonzero] { ": " }{ $technical-details }
}
library-overwrite-question = { $count ->
    [one] { $count } fotoğrafın
   *[other] { $count } fotoğrafın
} yan dosyalarının üzerine yaz?
library-overwrite-text = Bu dosyalar kitaplıkta olmayan derecelendirmeler, anahtar sözcükler, başlıklar veya düzenlemeler içerir. Dosyaların üzerine yazarsanız bu standart değerler kaybolabilir. Korumak için vazgeçin ve önce meta veriyi yeniden içe aktarın. Diğer uygulamaların düzenlemeleri dosyalarda kalır. Bilinmeyen veya daha yeni yorumlar yine de üzerine yazmayı engeller; yorum dizilerinin birleştirilebilmesi için onları açıkça yeniden içe aktarın.
action-overwrite = Üzerine yaz
library-error-overwrite-sidecars = Yan dosyaların üzerine yazılamadı: { $technical-details }
library-overwrite-sidecars-question = Yan dosyaların üzerine yazılsın mı?
library-overwrite-sidecars-text = Yalnızca bu dosyalarda bulunan derecelendirmeler, anahtar sözcükler, başlıklar ve diğer standart değerler kaybolabilir. Diğer uygulamaların düzenlemeleri dosyalarda kalır. Bilinmeyen veya daha yeni yorumlar yine de üzerine yazmayı engeller ve dizilerin birleştirilebilmesi için açık bir yeniden içe aktarma gerektirir.
library-reimport-question = Yan dosyalardan meta veri yeniden içe aktarılsın mı?
library-reimport-text = Kitaplıktaki derecelendirmeler ve anahtar sözcükler gibi standart meta veri, XMP yan dosyalarındakilerle değiştirilir. Bu geri alınamaz. Düzenlemeler yalnızca Lumenark yazdıysa değiştirilir ve geçmişte kalır. Yorumlar değiştirilmek yerine kararlı kimlik ve revizyona göre birleştirilir; okunamayan yorum zarfları bildirilir ve kısmen içe aktarılmaz.
action-reimport = Yeniden içe aktar
library-reimport-preview-question = { $count ->
    [one] { $count } fotoğrafı
   *[other] { $count } fotoğrafı
} yeniden içe aktar?
library-reimport-preview-text = Standart ve özel meta veri bu yeniden içe aktarmayla değiştirilir. Yorumlar kararlı kimlik ve revizyona göre birleştirilir; böylece her iki tarafa özgü girdiler korunur; okunamayan bir zarf, girdileri kısmen içe aktarılmadan bildirilir. Yabancı geliştir eşlemelerini ve tüm uyumluluk sorunlarını gözden geçirin. Onaylanan yabancı eşlemeler yalnızca ilgili genel denetimleri değiştirir; ilgisiz geliştir düzenlemeleri ve yabancı XMP korunur.
library-error-preview-reimport = Yeniden içe aktarma önizlenemedi: { $technical-details }
library-error-reimport = Meta veri yeniden içe aktarılamadı: { $technical-details }
library-status-reimport = Meta veri: { $replaced } yeniden içe aktarıldı{ $without-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $without } yan dosyası yok
}{ $orphaned-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $orphaned } düzenlemesiz, kaldırılan bir kopyaya ait
}{ $developed-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $developed } yabancı geliştir eşlemeleri
}{ $comments-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $comments } içe aktarılmayan yorumlarla
}{ $failed-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $failed } başarısız
}{ $details-kind ->
    [zero] { "" }
   *[nonzero] { ": " }{ $technical-details }
}
library-sidecar-native-graph = Yerel Lumenark grafiği yabancı ayarlara göre önceliklidir.
library-sidecar-custom-metadata = Özel meta veri
library-sidecar-custom-metadata-issue = { $field }: { $kind ->
    [invalid-envelope] Geçersiz özel meta veri zarfı
    [unsupported-version] Desteklenmeyen özel meta veri sürümü
    [invalid-definition] Geçersiz özel alan tanımı
    [unsupported-definition] Desteklenmeyen özel alan tanımı
    [definition-conflict] Çelişen özel alan tanımı
    [duplicate-field] Yinelenen özel alan
   *[invalid-value] Geçersiz özel alan değeri
}
library-sidecar-comments-not-imported = İçe aktarılmayan yorumlar: { $reason }
library-sidecar-assumed-process = varsayılan Process 2012
library-sidecar-unknown-process = bilinmiyor
library-sidecar-mapping-summary = { $source } — eşleme v{ $mapping-version }, işlem { $process }. Parametre eşlemeleri piksel özdeşliği garantisi değildir.
library-sidecar-not-read = Yan dosyalar okunmadı
library-sidecar-settings-text = Fotoğrafların yanına XMP yan dosyaları yaz
library-sidecar-settings-hint = Diğer uygulamalar onlardan derecelendirmeleri, anahtar sözcükleri, başlıkları ve daha fazlasını okuyabilir. Düzenlemeler dahil edilir, ancak onları yalnızca Lumenark anlar. Bu, kitaplıkta zaten bulunan fotoğraflar için de dosyalar oluşturur.
library-sidecar-naming = Yeni dosyaların adları
library-sidecar-naming-with-extension = photo.cr3.xmp (darktable, digiKam)
library-sidecar-naming-without-extension = photo.xmp (Lightroom, Capture One)
library-sidecar-writing = Yan dosyalar yazılıyor…
library-sidecar-missing-photos = { $count ->
    [one] { $count } fotoğraf bulunamadı. Yan dosyaları yazmak için sürücüsünü bağlayın.
   *[other] { $count } fotoğraf bulunamadı. Yan dosyaları yazmak için sürücülerini bağlayın.
}
library-sidecar-not-written = Yazılmadı
library-sidecar-unread-title = Kitaplıkta olmayan meta veri içerir
library-sidecar-unread-hint = Korumak için kitaplıktaki fotoğrafları seçin ve meta verilerini yeniden içe aktarın.
action-try-again = Tekrar dene
library-sidecar-overwrite = Üzerine yaz…

# Library gallery feedback. Author and gallery names are user content.
library-feedback-new = Galerilerden yeni geri bildirim: { $count ->
    [one] { $count } fotoğraf
   *[other] { $count } fotoğraf
}
library-error-feedback-ask = Galerilerin geri bildirimi sorulamadı: { $technical-details }
library-error-feedback-store = Bir değişiklik saklanamadı: { $technical-details }
library-status-feedback-hidden = Ziyaretçiler artık görmüyor
library-status-feedback-shown = Ziyaretçiler yeniden görüyor
library-error-feedback-change-visible = Ziyaretçilerin gördüğü değiştirilemedi: { $technical-details }
library-error-feedback-change-visible-not-found = Ziyaretçilerin gördüğü değiştirilemedi: Hub bunu yapamadı: Hub onu bilmiyor
library-status-feedback-one-new = Galerilerinizde bir yeni yorum veya derecelendirme
library-status-feedback-new = Galerilerinizde { $count } yeni yorum veya derecelendirme
library-error-feedback-store-gallery = Bir galerin geri bildirimi saklanamadı: { $technical-details }
library-error-feedback-read = Galerilerin geri bildirimi okunamadı: { $technical-details }
library-error-feedback-store-seen = Gördükleriniz saklanamadı: { $technical-details }
library-status-feedback-busy = Lumenark Hub'a soruyor. Biraz sonra tekrar deneyin
library-status-feedback-connect-hub = Önce Ayarlar'da İş Birliği sayfasından Hub'a bağlanın
library-feedback-from-galleries = Galerilerden
library-feedback-average = ★ { $count } ziyaretçiden { $average }
action-use = Kullan
library-feedback-use-hint = Fotoğrafa kendiniz de aynısını verin
library-feedback-used-hint = Fotoğraf sizden de aynısını aldı
library-feedback-visitor = Ziyaretçi
library-feedback-author-hint = “{ $author }”, “{ $gallery }” galerisinin ziyaretçisi, { $time }
library-feedback-new-badge = Yeni
library-feedback-gallery = “{ $gallery }” galerisi
library-feedback-hidden = Gizli
action-show-again = Yeniden göster
library-feedback-show-again-hint = Galerinin tüm ziyaretçileri onu yeniden görür
action-hide = Gizle
library-feedback-hide-hint = Galerinin hiçbir ziyaretçisi onu artık görmüyor

# Library shared projects. Project, member, and author names are user content;
# { $problem } and { $reason } are raw service diagnostics. { $rights } is a
# stable app-side key; the *-kind arguments are stable app-side keys.
library-status-shared-no-access = Artık “{ $name }” erişiminiz yok. Silene kadar bu bilgisayarda kalır
library-status-received-changes = { $count ->
    [one] { $count } fotoğrafın
   *[other] { $count } fotoğrafın
} değişiklikleri “{ $name }” içinde alındı
library-status-removed-for-everyone = Birisi { $count ->
    [one] { $count } fotoğrafı
   *[other] { $count } fotoğrafı
} herkes için kaldırdı. Dosyalar çöp kutusunda
library-error-read-shared-projects = Paylaşılan projeler okunamadı: { $technical-details }
library-error-shared-not-synced = Paylaşılan projeler eşitlenmiyor: { $technical-details }
library-shared-removed-by = { $by } bu fotoğrafı paylaşılan projeden kaldırdı
library-shared-removed-note = Hâlâ bu bilgisayarda. Onunla yaptıklarınız diğerlerine gönderilmez.
library-shared-removed-hint = Paylaşılan düzenlemeleri, derecelendirmeleri ve açıklamaları sıfırlandı
library-shared-bring-back = Düzenlemeleri geri getir
library-shared-remove-here = Burada da kaldır…
library-shared-newer-edits = Birisi bu fotoğrafı Lumenark'ın daha yeni bir sürümüyle düzenledi. Görmek için Lumenark'ı güncelleyin. O zamana kadar düzenlemeleriniz bu bilgisayarda kalır.
library-error-bring-edits-back = Düzenlemeler geri getirilemedi: { $technical-details }
library-status-edits-back = Düzenlemeler geri geldi. Geçmişten geri alabilirsiniz
library-shared-limits-view = Paylaşılan bir projenin bu fotoğrafını yalnızca görüntüleyebilirsiniz. Düzenlemek için diğerlerinin görmediği bir sanal kopya oluşturun veya proje sahibinden izin isteyin.
library-shared-limits-comment = Paylaşılan bir projenin bu fotoğrafına yorum yapabilir ve derecelendirebilirsiniz. Düzenlemek için diğerlerinin görmediği bir sanal kopya oluşturun veya proje sahibinden izin isteyin.
library-note-for-others-delete =  Paylaşılan projedeki diğerlerine bildirilir, aldıkları dosyalar kendi çöp kutularına gider.
library-note-for-others-keep =  Paylaşılan bir projesi olan diğerlerine bildirilir, dosyaları da kalır.
library-error-retry-sync = Yeniden deneme başarısız: { $technical-details }
library-sign-synced = Paylaşıldı, eşitlendi
library-sign-busy = Paylaşıldı, eşitleniyor
library-sign-off = Paylaşıldı, çevrimdışı
library-sign-attention = Paylaşıldı, ilgi gerekiyor
library-sign-ended = Bu projeye artık erişiminiz yok. Silene kadar bu bilgisayarda kalır
library-sign-conflict-one = Siz ve bir başkası aynı değeri değiştirdi. Karar vermek için tıklayın
library-sign-conflicts = Siz ve diğerleri aynı { $count } değeri değiştirdi. Karar vermek için tıklayın
library-sign-refused = { $count ->
    [one] Hub bir değişikliği kabul etmedi
   *[other] Hub { $count } değişikliği kabul etmedi
}
library-sign-too-new = Birisi fotoğrafları Lumenark'ın daha yeni bir sürümüyle düzenledi. Görmek için güncelleyin
library-sign-hub-off = Lumenark Hub kapalı veya bu proje başka bir Hub'da{ $waiting-kind ->
    [zero] { "" }
    [one] { ". Bir fotoğraf veya klasör gönderilmeyi bekliyor" }
   *[many] { ". " }{ $waiting } fotoğraf veya klasör gönderilmeyi bekliyor
}
library-sign-problem = { $problem }{ $waiting-kind ->
    [zero] { "" }
    [one] { ". Bir fotoğraf veya klasör gönderilmeyi bekliyor" }
   *[many] { ". " }{ $waiting } fotoğraf veya klasör gönderilmeyi bekliyor
}
library-sign-trash-problem = Birisi fotoğrafları herkes için kaldırdı, ancak { $problem-kind ->
    [refresh-failed] Dosyalar taşındı, ancak kitaplığı yenileme başarısız: { $technical-details }
    [recheck-photo-failed] İşlemeden önce fotoğraf yeniden kontrol edilemedi: { $technical-details }
    [changed-before-processing] İşlemeden önce katalog veya dosyalar değişti. Girdileri korundu; çöp kutusu işlemini yeniden deneyin
    [catalog-changed-during-move] Dosyalar taşınırken katalog değişti. Girdileri korundu; başka dosya taşınmadı
    [recheck-catalog-failed] Dosyalar taşınırken katalog yeniden kontrol edilemedi: { $technical-details }. Girdileri korundu; başka dosya taşınmadı
    [move-failed] { $problem-path } çöp kutusuna taşınamadı: { $technical-details }
    [catalog-changed-retry] Dosyalar taşınırken katalog değişti. Girdileri korundu; çöp kutusu işlemini yeniden deneyin
    [catalog-remove-failed] Dosyalar çöp kutusuna taşındı, ancak katalog girdilerini kaldırma başarısız: { $technical-details }
    [same-file-as-companion] Özgün ve eşlikçisi aynı dosya
    [compare-companion-failed] Özgün ve eşlikçisi karşılaştırılamadı: { $technical-details }
    [inspect-sidecars-failed] { $problem-path } için yan dosyalar incelenemedi: { $technical-details }
    [sidecar-cataloged-as-photo] Yan dosya { $problem-path } aynı zamanda { $problem-other } fotoğrafı olarak kataloglandı
    [check-sidecar-cataloged-failed] Yan dosyanın { $problem-path } kataloglanıp kataloglanmadığı kontrol edilemedi: { $technical-details }
    [check-sidecar-ownership-failed] { $problem-path } için yan dosya sahipliği kontrol edilemedi: { $technical-details }
    [sidecar-shared] Yan dosya { $problem-path } aynı zamanda { $problem-other } tarafından kullanılıyor; onu paylaşan her fotoğrafı seçin
    [file-shared] { $problem-path } aynı zamanda { $problem-other } tarafından kullanılıyor (katalog kimliği { $problem-catalog-id }). Çöp kutusuna taşımadan önce her sanal kopyayı ve referansı seçin
    [not-regular-file] { $problem-path } düzenli bir dosya değil
    [file-missing] { $problem-path } eksik
    [file-inaccessible] { $problem-path } erişilemiyor: { $technical-details }
    [check-shared-failed] { $problem-path } paylaşılıp paylaşılmadığı kontrol edilemedi: { $technical-details }
    [duplicate-path-in-plan] { $problem-path } silme planında birden fazla yola sahip; etkilenen birimler için dosya taşınmadı
    [same-file-check-failed] { $problem-path } ve { $problem-other } aynı dosya mı kontrol edilemedi: { $technical-details }; etkilenen birimler için dosya taşınmadı
   *[raw] { $technical-details }
}
library-sign-waiting-files = Paylaşıldı. Başka bir bilgisayardan { $count ->
    [one] { $count } fotoğrafın
   *[other] { $count } fotoğrafın
} dosyaları bekleniyor
library-sign-synced-time = Paylaşıldı. Her şey eşitlendi{ $time-kind ->
    [zero] { "" }
   *[nonzero] { ", son: " }{ $time }
}
library-sign-syncing = Paylaşıldı. Eşitleniyor{ $waiting-kind ->
    [zero] { "" }
    [one] { ". Bir fotoğraf veya klasör gönderilmeyi bekliyor" }
   *[many] { ". " }{ $waiting } fotoğraf veya klasör gönderilmeyi bekliyor
}

# Library awaited-photo previews.
library-awaited-video-short = Bu bilgisayarda değil
library-awaited-video-long = Bu video başka bir bilgisayarda. Bu projede yalnızca fotoğraf önizlemeleri paylaşılır
library-awaited-no-file-short = Dosya henüz burada değil
library-awaited-no-file-long = Dosya başka bir bilgisayarda. Lumenark orada açıldığında gelir
library-awaited-outdated-short = Yeni önizleme bekleniyor
library-awaited-outdated-long = Birisi önizleme oluşturulduktan sonra bu fotoğrafı düzenledi. Özgünün olduğu bir bilgisayarda Lumenark açıldığında yeni bir tane gelir
library-awaited-preview-short = Önizleme
library-awaited-preview-original-long = Özgün yolda. Buraya geldiğinde fotoğrafı düzenleyebilirsiniz
library-awaited-preview-only-long = Bu projede yalnızca önizlemeler paylaşılır. Fotoğrafı derecelendirebilir ve tanımlayabilirsiniz, ancak düzenleyemezsiniz

# Library shared-projects window. { $rights } and { $field } are stable
# app-side keys.
library-rights-name = { $rights ->
    [owner] Sizin
    [edit] Düzenleyebilirsiniz
    [comment-and-rate] Yorum yapabilir ve derecelendirebilirsiniz
   *[view] Görüntüleyebilirsiniz
}
library-connect-hub = Önce Ayarlar'da İş Birliği sayfasından Hub'a bağlanın
library-connect-hub-page = Önce Ayarlar'da İş Birliği sayfasından Hub'a bağlanın.
library-shared-projects-title = Paylaşılan projeler
library-shared-on-this-computer = Bu bilgisayarda
library-shared-none-can-share = Yok. Bir projeyi paylaşmak için menüsünden “Paylaş…” seçin.
library-shared-none-cannot-share = Yok. Bir projeye katılmak için davet kodunu girin.
library-waiting-for-hub = Hub bekleniyor…
library-shared-too-large = { $count ->
    [one] { $count } fotoğraf
   *[other] { $count } fotoğraf
} gönderilemez, çünkü Hub bu boyuttaki dosyaları almıyor
library-shared-show-photos = Fotoğrafları göster
library-shared-decide = Karar ver…
library-shared-delete-received = Alınan dosyaları sil…
library-shared-keep-normal = Normal proje olarak tut…
library-shared-keep-only-here = Yalnızca burada tut
library-shared-keep-only-here-hint = Hub'ın kabul etmediği değişiklikleri gönderme. Diğerleri onları görmez
library-shared-only-in-hub = Yalnızca Hub'da
library-shared-none-other = Yok. Başka bir bilgisayarda paylaştığınız veya katıldığınız projeler burada görünür.
library-shared-add-to-computer = Bu bilgisayara ekle
library-shared-join-with-code = Kodla katıl
library-shared-code-hint = Davet kodu
library-shared-join = Katıl
library-share-question = “{ $name }” paylaşılsın mı?
library-share-question-text = { $count ->
    [one] { $count } fotoğraf
   *[other] { $count } fotoğraf
} düzenlemeleri, derecelendirmeleri, anahtar sözcükleri, açıklamaları, konumları ve yorumlarıyla { $server } sunucusuna gönderilir; sonraki değişiklikler de. Bu Hub'ı çalıştıran herkes onları görebilir.
library-share-send-originals = Özgün dosyaları gönder
library-share-originals-hint = Diğerleri fotoğrafları düzenleyebilir ve tüm düzenlemeleri hemen görür.
library-share-previews-hint = Diğerleri yalnızca derecelendirebilecekleri ve tanımlayabilecekleri daha küçük resimler alır.
library-share-files-hint = Dosyalar, Lumenark bu bilgisayarda açıkken gönderilir.
action-share = Paylaş
library-stop-sharing-question = Paylaşım durdurulsun mu?
library-stop-sharing-text = Bu bilgisayarda tüm fotoğraflar ve düzenlemelerle normal bir proje olur. Henüz gönderilmemiş değişiklikler yalnızca burada kalır.{ $without-kind ->
    [zero] { "" }
   *[nonzero] { "\u000A\u000A" }Bu bilgisayarda olmayan { $without ->
        [one] { $without } fotoğrafın
       *[other] { $without } fotoğrafın
    } özgünleri artık gelmeyecek ve bundan sonra önizlemeleri de olmayacak.
}
library-stop-sharing-accept = Paylaşımı durdur
library-stop-for-everybody = Herkes için
library-stop-for-everybody-hint = Diğerleri sahip olduklarını tutar, ancak başka değişiklik almaz.
library-leave-question = Projeden ayrıl?
library-leave-text = Hiçbir bilgisayarınızda başka değişiklik almazsınız. Sahibi sizi yeniden davet edebilir. Henüz gönderilmemiş değişiklikleriniz yalnızca burada kalır.
action-leave = Ayrıl
library-leave-delete-received = Aldıklarımı sil
library-leave-delete-hint = Diğerlerinin dosyaları çöp kutusuna gider; fotoğrafları ve onlara ait düzenlemeleriniz kitaplıktan kaldırılır. Bunu Lumenark'ta geri alamazsınız. Eklediğiniz fotoğraflar kalır.
library-leave-keep-hint = Tüm fotoğraflar ve düzenlemelerle bu bilgisayarda normal bir proje olur.
library-delete-received-question = Alınan dosyalar silinsin mi?
library-delete-received-text = Başkalarının { $count ->
    [one] { $count } fotoğrafının
   *[other] { $count } fotoğrafının
} dosyaları çöp kutusuna gider. Fotoğraflar ve onlara ait düzenlemeleriniz kitaplıktan kaldırılır. Bunu Lumenark'ta geri alamazsınız. Eklediğiniz fotoğraflar kalır.
library-keep-normal-question = Normal proje olarak tutulsun mu?
library-keep-normal-text = Tüm fotoğraflar ve düzenlemeler kalır. Paylaşılan projeyle bağlantısı artık yoktur.
action-keep = Tut
library-status-project-shared = “{ $name }” paylaşıldı
library-error-share-project = Proje paylaşılamadı: { $technical-details }
library-status-project-not-shared = Proje bu bilgisayarda artık paylaşılmıyor
library-error-stop-sharing = Paylaşım durdurulamadı: { $technical-details }
library-status-project-already-here = Bu proje zaten bu bilgisayarda
library-status-receiving-project = “{ $name }” alınıyor
library-error-add-project = Proje eklenemedi: { $technical-details }
library-error-leave-project = Projeden ayrılamadı: { $technical-details }
library-status-moving-received-files = Alınan dosyalar çöp kutusuna taşınıyor…
library-error-delete-received-files = Alınan dosyalar silinemedi: { $technical-details }
library-error-received-not-deleted = { $count ->
    [one] { $count } fotoğraf
   *[other] { $count } fotoğraf
} silinemedi ve kitaplıkta kalır: { $problem-kind ->
    [refresh-failed] Dosyalar taşındı, ancak kitaplığı yenileme başarısız: { $technical-details }
    [recheck-photo-failed] İşlemeden önce fotoğraf yeniden kontrol edilemedi: { $technical-details }
    [changed-before-processing] İşlemeden önce katalog veya dosyalar değişti. Girdileri korundu; çöp kutusu işlemini yeniden deneyin
    [catalog-changed-during-move] Dosyalar taşınırken katalog değişti. Girdileri korundu; başka dosya taşınmadı
    [recheck-catalog-failed] Dosyalar taşınırken katalog yeniden kontrol edilemedi: { $technical-details }. Girdileri korundu; başka dosya taşınmadı
    [move-failed] { $problem-path } çöp kutusuna taşınamadı: { $technical-details }
    [catalog-changed-retry] Dosyalar taşınırken katalog değişti. Girdileri korundu; çöp kutusu işlemini yeniden deneyin
    [catalog-remove-failed] Dosyalar çöp kutusuna taşındı, ancak katalog girdilerini kaldırma başarısız: { $technical-details }
    [same-file-as-companion] Özgün ve eşlikçisi aynı dosya
    [compare-companion-failed] Özgün ve eşlikçisi karşılaştırılamadı: { $technical-details }
    [inspect-sidecars-failed] { $problem-path } için yan dosyalar incelenemedi: { $technical-details }
    [sidecar-cataloged-as-photo] Yan dosya { $problem-path } aynı zamanda { $problem-other } fotoğrafı olarak kataloglandı
    [check-sidecar-cataloged-failed] Yan dosyanın { $problem-path } kataloglanıp kataloglanmadığı kontrol edilemedi: { $technical-details }
    [check-sidecar-ownership-failed] { $problem-path } için yan dosya sahipliği kontrol edilemedi: { $technical-details }
    [sidecar-shared] Yan dosya { $problem-path } aynı zamanda { $problem-other } tarafından kullanılıyor; onu paylaşan her fotoğrafı seçin
    [file-shared] { $problem-path } aynı zamanda { $problem-other } tarafından kullanılıyor (katalog kimliği { $problem-catalog-id }). Çöp kutusuna taşımadan önce her sanal kopyayı ve referansı seçin
    [not-regular-file] { $problem-path } düzenli bir dosya değil
    [file-missing] { $problem-path } eksik
    [file-inaccessible] { $problem-path } erişilemiyor: { $technical-details }
    [check-shared-failed] { $problem-path } paylaşılıp paylaşılmadığı kontrol edilemedi: { $technical-details }
    [duplicate-path-in-plan] { $problem-path } silme planında birden fazla yola sahip; etkilenen birimler için dosya taşınmadı
    [same-file-check-failed] { $problem-path } ve { $problem-other } aynı dosya mı kontrol edilemedi: { $technical-details }; etkilenen birimler için dosya taşınmadı
   *[raw] { $technical-details }
}
library-status-removed-others = Başkalarının { $count ->
    [one] { $count } fotoğrafı
   *[other] { $count } fotoğrafı
} bu bilgisayardan kaldırıldı
library-status-changes-stay-here = Bu değişiklikler yalnızca bu bilgisayarda kalır
library-error-keep-changes = Değişiklikler tutulamadı: { $technical-details }
library-error-store-project-settings = Projenin ayarları saklanamadı: { $technical-details }
library-member-rights = { $rights ->
    [view] Görüntüle
    [comment-and-rate] Yorum yap ve derecelendir
    [edit] Düzenle
   *[owner] Sahip
}
library-member-rights-hint = { $rights ->
    [view] Fotoğrafları tüm düzenlemeleriyle görür ve dosyaları alır.
    [comment-and-rate] Ayrıca yorum yazabilir, yıldız verebilir ve renk etiketleri ayarlayabilir.
   *[edit] Her şeyi değiştirebilir, ayrıca fotoğraf ekleyip kaldırabilir.
}
library-members-owner-only = Yalnızca projenin sahibi kişi davet edebilir ve kaldırabilir.
library-members-delete-files = Dosyaları herkes için sil
library-members-delete-files-hint = Birisi projeden bir fotoğraf kaldırırsa diğerlerinin aldığı dosya kendi çöp kutularına gider. Kendilerinin eklediği dosyalar her zaman kalır; henüz gönderilmemiş değişiklikleri olan fotoğraflar da. Bu olmadan alınan dosyalar asla silinmez.
library-members-header = Üyeler
action-refresh = Yenile
library-members-nobody = Başka kimsenin erişimi yok.
library-members-since = { $date } tarihinden beri
library-members-remove = Kaldır…
library-members-invite = Birini davet et
library-members-no-permissions = Hub'ın bu sürümünde izinler yok; bu nedenle davet ettiğiniz herkes her şeyi değiştirebilir. Ne yapabileceklerini seçmek için Hub'ı güncelleyin.
library-members-they-can = Yapabilecekleri
library-members-create-code = Kod oluştur
library-members-invitation-text = Bir kişi için, “{ $rights }” izniyle. { $minutes } dakika daha çalışır.
library-members-invitation-hint = Ayrıca Hub'ın adresine ihtiyaçları var. İkisini de Ayarlar'da İş Birliği sayfasında girerler; bu Hub'ı zaten kullanıyorlarsa yalnızca kodu “Paylaşılan projeler” içinde girerler.
library-members-title = “{ $name }” içindeki kişiler
library-members-remove-question = { $name } projeden kaldırılsın mı?
library-members-remove-text = Hiçbir bilgisayarlarında başka değişiklik almazlar. Zaten aldıkları dosyalar ve düzenlemeler onlarda kalır; kimse onları geri alamaz.
library-conflict-field = { $field ->
    [edits] Düzenlemeler
    [rating] Derecelendirme
    [color] Renk etiketi
    [flag] Bayrak
    [title] Başlık
    [caption] Açıklama
    [creator] Oluşturan
    [copyright] Telif hakkı
    [location] Konum
    [capture-time] Çekim zamanı
    [custom] Özel alan
    [name] Ad
   *[value] Değer
}
library-conflict-value-none = Yok
library-conflict-value-rating = { $value } / 5 yıldız
library-conflict-value-rejected = Reddedildi
library-conflict-value-picked = Seçildi
library-conflict-value-removed = Kaldırıldı
library-conflicts-title = Siz ve diğerleri tarafından değiştirilenler
library-conflicts-text = Siz ve bir başkası bu değerleri aynı anda değiştirdi. Karar verene kadar fotoğraflarınız kendi değerlerinizi korur, diğerleri kendi değerlerini korur.
library-conflicts-keep-mine = Tüm kendi değerlerimi tut…
library-conflicts-use-theirs = Tüm onlarınkini kullan…
library-conflicts-field-of = { $name } içindeki { $field }
library-conflicts-you = Siz
library-conflicts-keep-mine-button = Kendiminkini tut
library-conflicts-use-theirs-button = Onlarınkini kullan
library-conflicts-use-all-question = Başkalarının { $count } değerini kullan?
library-conflicts-keep-all-question = Kendi { $count } değerinizi tut?
library-conflicts-use-all-text = Sizin değerleriniz değiştirilir. Düzenlemeleriniz fotoğrafların geçmişinde kalır, ancak derecelendirmeleriniz, etiketleriniz ve açıklamalarınız geri getirilemez.
library-conflicts-keep-all-text = Tüm bilgisayarlarda diğerlerininkilerin yerine geçer. Düzenlemeler fotoğrafların geçmişinde kalır.
library-conflicts-use-for-all = Tümü için kullan
library-error-read-conflicts = Karar vermeniz gerekenler okunamadı: { $technical-details }
library-error-store-decision = Kararınız saklanamadı: { $technical-details }

# Import progress, reports, views, and history merged from the parent branch.
import-summary = { $state ->
    [pending] İçe aktarma başlatılmadı
    [running] İçe aktarma çalışıyor
    [interrupted] İçe aktarma kesildi
    [failed] İçe aktarma başarısız
    [cancelled] İçe aktarma durduruldu
   *[completed] İçe aktarma bitti
}: { $added } eklendi{ $combined-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $combined } JPEG, RAW ile birleştirildi
}{ $duplicates-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $duplicates } zaten kitaplıkta
}{ $found-again-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $found-again } yeniden bulundu
}{ $replaced-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $replaced } değiştirildi
}{ $with-sidecar-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $with-sidecar } XMP yan dosyasıyla
}{ $unsupported-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $unsupported } diğer biçimlerde atlandı
}{ $failed-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $failed } başarısız
}{ $not-removed-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $not-removed } kaynaktan kaldırılmadı
}{ $developed-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $developed } yabancı geliştir eşlemeleriyle
}{ $left-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $left } kaldı
}

import-report-title = İçe aktarma raporu

import-report-not-imported = İçe aktarılmadı

import-report-not-removed = İçe aktarıldı, ancak hâlâ kamera veya kartta

import-report-failed-sidecars = XMP yan dosyası olmadan içe aktarıldı

import-report-comment-issues = Yorumlar olmadan içe aktarıldı (standart meta veri korundu)

import-report-foreign-edits-title = Diğer uygulamaların düzenlemeleri bulundu

import-report-foreign-edits-description = Desteklenen genel alanlar mümkün olduğunda içe aktarılır. Yabancı XMP dosyalarda kalır.

import-report-foreign-edit-count = { $name }: { $count ->
    [one] { $count } fotoğraf
   *[other] { $count } fotoğraf
}

import-report-develop-title = Yabancı geliştir uyumluluğu

import-report-develop-summary = { $image } — { $source } (eşleme v{ $mapping-version }, işlem { $process-kind ->
    [version] { $process }
    [assumed-2012] varsayılan Process 2012
   *[unknown] bilinmiyor
})

import-report-develop-counts = { $mapped } eşlendi, { $changed } değiştirildi; { $applied ->
    [applied] uygulandı
   *[not-applied] uygulanmadı
}

status-importing-photos = Fotoğraflar içe aktarılıyor…

status-import-stopping = Durduruluyor…

import-action-stop = İçe aktarmayı durdur
import-stop-question = Bu içe aktarma durdurulsun mu?
import-stop-text = { $total } dosyadan { $done } kadarı bitti. Zaten içe aktarılan fotoğraflar kitaplıkta kalır ve diğerleriyle daha sonra devam edebilirsiniz. İçe aktarma, siz karar verene kadar sürer.
import-stop-decline = İçe aktarmaya devam et

import-progress = { $done } / { $total }

import-job-problem = { $state ->
    [pending] İçe aktarma başlatılmadı
    [running] İçe aktarma çalışıyor
    [interrupted] İçe aktarma kesildi
    [failed] İçe aktarma başarısız
    [cancelled] İçe aktarma durduruldu
   *[completed] İçe aktarma bitti
}: { $technical-details }

error-import-not-finished = İçe aktarma bitmedi: { $technical-details }

error-import-history-read = Son içe aktarmalar okunamadı: { $technical-details }

error-import-history = İçe aktarma geçmişi güncellenemedi: { $technical-details }

import-interrupted = Bir içe aktarma kesildi

import-left-to-import = { $count ->
    [one] { $count } fotoğraf içe aktarılmayı bekliyor
   *[other] { $count } fotoğraf içe aktarılmayı bekliyor
}

import-action-show = Göster

import-action-continue = Devam et

import-action-continue-import = İçe aktarmaya devam et

import-continue-hint = Kalanları aynı seçimlerle içe aktar

import-interrupted-count = { $count ->
    [one] { $count } içe aktarma kesildi
   *[other] { $count } içe aktarma kesildi
}

import-history-title = İçe aktarma geçmişi

import-history-preserved = Bu listeden bir içe aktarmayı kaldırırsanız fotoğraflar kitaplıkta kalır.

import-history-empty = Henüz içe aktarma yok

import-history-running = Şimdi içe aktarılıyor. Durum çubuğu ilerlemeyi gösterir

import-history-unreadable = Bunlar okunamıyor

import-action-retry-failed = Başarısız dosyaları yeniden dene

import-retry-hint = Başarısız dosyaları yeniden içe aktarın; örneğin diskte yer açtıktan sonra

import-action-show-report = Raporu göster

import-report-hint = Sorunlu dosyaları listele

import-action-remove = Kaldır

import-remove-hint = Bu içe aktarmayı unut. Fotoğraflar kitaplıkta kalır

import-wait-finished = Geçerli içe aktarma bitene kadar bekleyin

import-dropped-files = { $count ->
    [one] 1 bırakılan dosya
   *[other] { $count } bırakılan dosya
}

import-drop-mixed = İçe aktarmak için dosyaları veya tek bir klasörü bırakın

import-none = Yok

import-button = { $files-kind ->
    [photos] { $photos ->
    [one] { $photos } fotoğrafı
   *[other] { $photos } fotoğrafı
} içe aktar
    [videos] { $videos ->
    [one] { $videos } videoyu
   *[other] { $videos } videoyu
} içe aktar
   *[both] { $photos ->
    [one] { $photos } fotoğrafı
   *[other] { $photos } fotoğrafı
} ve { $videos ->
    [one] { $videos } videoyu
   *[other] { $videos } videoyu
} içe aktar
}{ $skipped-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $skipped } atlanacak
}

import-folder-in-library = Kitaplıktaki klasör

import-create-folder-inside = İçinde yeni klasör oluştur

import-create-folder = Yeni klasör oluştur

import-folder-name-hint = Klasörün adı

import-missing-select-photos = Önce içe aktarılacak fotoğrafları seçin

import-missing-destination = Önce fotoğraflar için klasörü seçin

import-missing-folder-name = Önce yeni klasör için bir ad girin

import-from = Kaynak

import-folder-with-photos = Fotoğraf içeren klasör

import-memory-card = Bellek kartı: { $name }

import-camera = Kamera: { $name }

import-looking-for-devices = Kameralar ve bellek kartları aranıyor…

import-no-devices = Bağlı kamera veya bellek kartı yok.

import-search-again = Yeniden ara

import-include-subfolders = Alt klasörleri dahil et

import-create-source-folders = Kaynağın klasörlerini oluştur

import-only-new-photos = Yalnızca yeni fotoğraflar

import-only-show-new-photos = Yalnızca yeni fotoğrafları göster

import-all-formats = Tüm biçimler

import-select-all = Tümünü seç

import-select-none = Hiçbirini seçme

import-photo-size-hint = Fotoğrafların boyutu

import-compare-library = { $count ->
    [one] { $count } fotoğrafı
   *[other] { $count } fotoğrafı
} kitaplıkla karşılaştır…

import-compare-library-hint = Kitaplıkta bu fotoğraflar zaten olabilir. Atlayıp atlamayacağınızı, kitaplıktaki fotoğrafı değiştirip değiştirmeyeceğinizi veya ikisini birden tutacağınızı seçin

import-filter-shown = { $all } içinden { $shown } gösteriliyor, { $selected } seçili

import-comparing-library = Kitaplıkla karşılaştırılıyor: { $checked } / { $all }

import-looking-similar = Benzer fotoğraflar aranıyor: { $count } kaldı

import-library-not-compared = { $count ->
    [one] { $count } fotoğraf
   *[other] { $count } fotoğraf
} kitaplıktan henüz karşılaştırılmadı

import-unsupported-count = Diğer biçimlerde: { $count }

import-exports-left-out = Dışa aktarma içeren klasörler, gösterilmiyor: { $count }

import-exports-left-out-hint = Projelerin dışa aktarmaları içe aktarılacak fotoğraflar değildir. Onları içe aktarmak için böyle bir klasörü doğrudan seçin.

import-unreadable-folders = Okunamayan klasörler: { $count }

import-not-read = Okunmadı

import-looking-for-photos = Fotoğraflar aranıyor…

import-choose-source = Bir kamera veya fotoğraf içeren bir klasör seçin.

import-no-photos = Burada fotoğraf yok.

import-no-filter-match = Filtreyle eşleşen fotoğraf yok.

import-compare-with-library = Kitaplıkla karşılaştır

import-compare-with-similar-new = Benzer yeni fotoğraflarla karşılaştır

import-compare-with-similar-new-ellipsis = Benzer yeni fotoğraflarla karşılaştır…

import-compare-with-library-ellipsis = Kitaplıkla karşılaştır…

import-choose = Seç…

import-combine-raw-jpeg = RAW ve JPEG'i birleştir

import-combine-raw-jpeg-hint = Aynı klasörde aynı ada sahip bir RAW ve bir JPEG veya HEIC dosyası tek fotoğraf olur. Lumenark RAW dosyasını düzenler ve diğerini onunla birlikte tutar

import-include-videos = Videoları dahil et

import-include-videos-hint = Videolar fotoğraflar gibi derecelendirmeler, anahtar sözcükler ve klasörler alır. Sistemin varsayılan oynatıcısında açılırlar

import-look-for-similar = Benzer fotoğraflara bak

import-look-for-similar-hint = Yeni fotoğrafların görünümünü kitaplıktakilerle karşılaştırır; örneğin daha küçük kopyaları bulmak için. Her fotoğrafı tamamen okur, bu nedenle daha uzun sürer. Aksi yönde karar vermediğiniz sürece benzer fotoğraflar içe aktarılır

import-similar-library-hint = Benzer fotoğraflar yalnızca kitaplık daha önce karşılaştırıldıysa bulunur. Bunun için Kitaplık'ta “Benzer fotoğrafları bul…” kullanın

import-similar-disabled-camera = Kameralar için değil, çünkü önizlemeleri çok küçük

import-leave-files = Oldukları yerde bırak

import-camera-copy-disabled-hint = Kameradaki veya bellek kartındaki fotoğraflar kopyalanmalıdır, çünkü her zaman bağlı olmayacak

import-copy-to-folder = Bir klasöre kopyala

import-source-stays = Kaynak olduğu gibi kalır

import-move-to-folder = Bir klasöre taşı

import-move-hint = Her fotoğraf, kopyası kontrol edildikten sonra kaynaktan silinir

import-destination-folder = Fotoğraflar için klasör

import-by-date = Yıl, ay ve gün için alt klasörler kullan

import-back-to-library-hint = Kitaplığa dön (Esc)

import-folder-missing = Bu klasör yok: { $path }

import-project-folder = Projenin diskteki klasöründe

import-project-folder-hint = Fotoğraflar bu proje için olduğu için önerilir. Klasöründe zaten bulunan dosyalar oldukları yerde kalır. Başka bir seçim yalnızca bu seferlik geçerlidir.

import-new-photos = Yeni fotoğraflar

import-preset = Hazır ayar

import-edits = Düzenlemeler

import-keywords = Anahtar sözcükler

import-keywords-example-hint = Müşteri X, Yerler/İtalya

import-keywords-separator-hint = Virgülle ayrılır. / bir anahtar sözcüğü başka birinin içine koyar

import-metadata = Meta veri

import-template-deleted = Silinmiş bir şablon

import-custom-template-hint = Fotoğrafların değeri olmayan özel alanları doldurur

import-same-as-previous = Önceki fotoğrafla aynı

import-previous-edits-hint = Katmanlar, onarımlar ve kırpma olmadan ayarları

import-no-develop-presets = Burada seçmek için Geliştir'de hazır ayarlar kaydedin

import-only-watched-folder = Yalnızca izlenen bir klasör için

import-delete = Sil

import-delete-preset-hint = Kitaplık değişmez

import-save-ellipsis = Kaydet…

import-save-preset-hint = Aşağıdaki seçimleri yeniden kullanmak için kaydet

import-preset-name-hint = Hazır ayar adı

import-action-save = Kaydet

import-action-replace = Değiştir

import-save-presets-error = Hazır ayarlar kaydedilemedi: { $technical-details }

import-edits-as-imported = İçe aktarıldığı gibi

import-edits-from-library = Kitaplıktaki fotoğrafınkiler

import-choice-name = { $choice ->
    [skip] Atla
    [replace] Değiştir
    [keep-both] İkisini de tut
   *[undecided] Kararsız
}

import-choice-description = { $choice ->
    [skip] Yalnızca kitaplıktaki fotoğraf kalsın
    [replace] Yeni dosyayı, kitaplığın düzenlemeleri ve derecelendirmesiyle kullan
   *[keep-both] Yeni dosyayı başka bir fotoğraf olarak içe aktar
}

import-badge = { $kind ->
    [replaces] Yerine geçer
    [keep-both] İkisini de tut
    [keep] Tut
    [in-library] Kitaplıkta
    [same-shot] Kitaplıkta aynı çekim
    [similar-in-library] Kitaplıkta benzer
    [similar-new] Benzer yeni fotoğraf
    [sharpest] Daha keskin
    [stays] Kalır
   *[similar] Benzer
}

import-review-title = { $side ->
    [new-file] Yeni dosya
    [in-library] Kitaplıkta
    [stays] Kalır
   *[similar] Benzer
}

import-facts-label = { $field ->
    [name] Ad
    [pixels] Pikseller
    [file-size] Dosya boyutu
    [taken] Çekildi
    [folder] Klasör
   *[edits] Düzenlemeler
}

import-edits-text = { $state ->
    [edited] Düzenlendi
   *[not-edited] Düzenlenmedi
}{ $rating-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $rating }
}{ $variant-kind ->
    [zero] { "" }
   *[nonzero] { ", " }sanal kopya { $variant }
}

import-loading = Yükleniyor…

import-only-small-preview = İçe aktarılana kadar yalnızca küçük önizleme

import-all-photos = Tüm fotoğraflar

import-back-to-all-photos-hint = Tüm fotoğraflara dön (Esc)

import-previous-photo-hint = Önceki fotoğraf (sol ok tuşu)

import-next-photo-hint = Sonraki fotoğraf (sağ ok tuşu)

import-review-similar-look = Benzer görünüyor. Bir kopya veya aynı konunun başka bir fotoğrafı olabilir

import-review-same-shot = Aynı ad ve zaman, ancak başka dosya

import-review-camera-same = Aynı ad, boyut ve zaman

import-review-identical = Dosyalar aynı

import-copy-number = Kopya { $number }

import-choice-shortcut-hint = { $choice ->
    [skip] { $number } tuşu
    [replace] Önceki dosya silinmez. Sanal kopyalar da yeni dosyayı kullanır. { $number } tuşu
   *[keep-both] Kitaplıktaki fotoğraf değişmez. { $number } tuşu
}

import-choice-disabled-hint = Kitaplık bu dosyayı bir RAW fotoğrafın JPEG'i olarak tutuyor veya ikisinden yalnızca biri RAW dosyası. Aynı düzenlemeler uymaz

import-use-choice-for-all = “{ $choice ->
    [skip] Atla
    [replace] Değiştir
   *[keep-both] İkisini de tut
}” tüm { $count } { $kind ->
    [identical] aynı
   *[matching] eşleşen
} fotoğraf için kullan

import-duplicate-counts = { $skip-kind ->
    [zero] { "" }
   *[nonzero] Atla: { $skip }
}{ $replace-kind ->
    [zero] { "" }
   *[nonzero] { $skip-kind ->
    [zero] { "" }
   *[nonzero] { " · " }
}Değiştir: { $replace }
}{ $keep-both-kind ->
    [zero] { "" }
   *[nonzero] { $skip-kind ->
    [zero] { $replace-kind ->
    [zero] { "" }
   *[nonzero] { " · " }
}
   *[nonzero] { " · " }
}İkisini de tut: { $keep-both }
}

import-watch-folder-with-new-photos = Yeni fotoğraflı klasör

import-watch-combine-hint = Bir çekimin RAW ve JPEG dosyası tek fotoğraf olur

import-watch-show-each-large = Her yeni fotoğrafı büyük göster

import-watch-description = Bu klasördeki yeni fotoğraflar hemen içe aktarılır. Kameranızın yazılımının fotoğraflarını kaydettiği klasörü seçin.

import-watch-folder-to-watch = İzlenecek klasör

import-watch-import-existing = Orada zaten bulunan fotoğrafları içe aktar

import-watch-missing-folder = Önce izlenecek klasörü seçin

import-watch-title = Klasör izle

import-watch-start = İzlemeyi başlat

import-watching = { $folder } izleniyor

import-watching-without-exports = { $folder } izleniyor, projelerin dışa aktarmaları olmadan

import-watch-session-ended = Oturum bitti: { $count ->
    [one] { $count } fotoğraf
   *[other] { $count } fotoğraf
} eklendi

import-watch-stopped = Klasör izleme durduruldu: { $count ->
    [one] { $count } fotoğraf
   *[other] { $count } fotoğraf
} eklendi

import-watch-internal-error = Klasör izleme durduruldu: iç hata oluştu

import-watch-new-photos = Yeni fotoğraflar: { $count ->
    [one] { $count } fotoğraf
   *[other] { $count } fotoğraf
}

import-watch-stop = İzlemeyi durdur

import-watch-show-new-photos = Yeni fotoğrafları göster

import-watch-show-new-photos-hint = Kitaplık açıkken her yeni fotoğrafı büyük göster

import-watch-not-imported = { $count } içe aktarılmadı

import-watch-retry-hint = Otomatik olarak yeniden denendi

import-watch-unavailable = İzlenen klasör kullanılamıyor

import-watch-session-count = { $name }: { $count } yeni

import-watch-folder-count = { $name } izleniyor: { $count } yeni

# Tethered sessions. Session names, camera models, firmware versions, setting
# values of the camera, and raw diagnostics are values and remain verbatim.
# Select keys are stable app values, not English text. The storage keys match
# the stable capturetarget values of the camera contract.
import-tether-folder-hint = Tüm oturumlar için klasör
import-tether-subfolders = { $subfolders ->
    [none] Alt klasör yok
    [by-hour] Her saat için bir alt klasör
   *[by-shot-number] Her 100 çekim için bir alt klasör
}
import-tether-missing-library = Önce libgphoto2 kurun
import-tether-missing-session-name = Önce oturum için bir ad girin
import-tether-missing-folder = Önce fotoğrafların nereye kaydedileceğini seçin
import-tether-install-macos = Homebrew ile kurun: brew install libgphoto2
import-tether-install-linux = libgphoto2 paketini (Fedora) veya libgphoto2-6 paketini (Debian ve Ubuntu) kurun
import-tether-library-missing = Kamera kontrolü, bulunamayan özgür libgphoto2 kitaplığını gerektirir.
import-tether-error-library-missing = libgphoto2 kurulu değil: { $technical-details }
import-tether-error-in-use = Başka bir program kamerayı kullanıyor. Fotoğraflarını gösteren programları kapatın
import-tether-error-disconnected = Kamera bağlantısı kesildi
import-tether-error-busy = Kamera meşgul
import-tether-error-not-supported = Kamera bunu desteklemiyor
import-tether-check-again = Yeniden kontrol et
import-tether-watch-works = “Klasör izle…” onsuz çalışır.
import-tether-description = Bir oturumun fotoğrafları kendi klasörüne kaydedilir ve içe aktarılır.
import-tether-session-label = Oturum
import-tether-session-name-hint = Oturumun adı
import-tether-save-folder-in = Klasörünü şuraya kaydet:
import-tether-session-exists = Bu oturum zaten var ve devam ettirilir.
import-tether-session-title = Bağlı çekim oturumu
import-tether-start-session = Oturumu başlat
import-tether-next-photos-title = Sonraki fotoğraflar
import-tether-next-photos-description = Bu oturumun sonraki fotoğrafları içe aktarıldığında ne aldıkları.
import-tether-use-for-next = Sonraki fotoğraflar için kullan
import-tether-setting-name = { $kind ->
    [shutter-speed] Enstantane hızı
    [aperture] Diyafram
    [iso] ISO
    [exposure-compensation] Pozlama telafisi
    [white-balance] Beyaz dengesi
    [focus-mode] Odak modu
   *[storage] Fotoğrafları şuraya kaydet
}
import-tether-setting-short-name = { $kind ->
    [iso] ISO
    [exposure-compensation] ±
    [white-balance] WB
    [focus-mode] Odak
   *[storage] Şuraya kaydet
}
import-tether-setting-fixed-hint = { $name }, kameranın seçtiği
import-tether-storage-choice = { $storage ->
    [internal-ram] Yalnızca bu bilgisayar
   *[memory-card] Bellek kartı da
}
import-tether-capturing = Çekiliyor…
import-tether-capture = Çek
import-tether-take-photo = Fotoğraf çek
import-tether-firmware = Bellenim { $version }
import-tether-firmware-unknown = Bellenim bilinmiyor
import-tether-live-view = Canlı görünüm
import-tether-connecting = Bağlanıyor…
import-tether-disconnect = Bağlantıyı kes
import-tether-session-ellipsis = Bağlı çekim oturumu…
import-tether-button-hint = USB ile bağlı bir kamerayı kontrol et ve fotoğraflarını hemen içe aktar
import-tether-session-started = “{ $name }” başlatıldı
import-tether-camera-lost = { $model }: { $technical-details }
import-tether-saving = Son fotoğraflar kaydediliyor…
import-tether-connect-hint = Bir kamerayı USB kablosuyla bağlayın ve açın.
import-tether-connect-camera = { $model } bağla
import-tether-next-photos-hint = Sonraki fotoğrafların alacağı düzenlemeleri ve anahtar sözcükleri seçin
import-tether-next-photos-ellipsis = Sonraki fotoğraflar…
import-tether-end-session = Oturumu bitir
import-tether-live-view-of = { $model } canlı görünümü
import-tether-close-live-view = Canlı görünümü kapat

# Stacks in the import view: new photos that look similar are shown as one photo
# until the user opens them. "Decided" groups have a choice for each photo.
import-stacks-toggle = Benzer fotoğrafları yığınla
import-stacks-toggle-hint = Benzer görünen yeni fotoğrafları bir olarak göster. Aksi yönde karar vermediğiniz sürece hepsi içe aktarılır
import-groups-decided = { $groups ->
    [one] { $groups } grup, { $decided } karar verildi
   *[other] { $groups } grup, { $decided } karar verildi
}
import-groups-review = Grupları gözden geçir…
import-groups-review-hint = Benzer yeni fotoğrafları yan yana karşılaştır ve hangilerini içe aktaracağını seç
# Short labels on a small photo.
import-stack-identical = Aynı dosyalar
import-stack-burst = Seri çekim · { $seconds } sn
import-stack-same-time = Aynı zaman
import-stack-similar = Benzer
# The same for the title of an open stack.
import-stack-title-identical = { $count ->
    [one] { $count } aynı dosya
   *[other] { $count } aynı dosya
}
import-stack-title-burst = { $count ->
    [one] Seri çekim · { $seconds } sn içinde { $count } fotoğraf
   *[other] Seri çekim · { $seconds } sn içinde { $count } fotoğraf
}
import-stack-title-same-time = { $count ->
    [one] { $count } aynı zamanlı benzer fotoğraf
   *[other] { $count } aynı zamanlı benzer fotoğraf
}
import-stack-title-similar = { $count ->
    [one] { $count } benzer fotoğraf
   *[other] { $count } benzer fotoğraf
}
# How many photos of a stack are imported.
import-stack-imported = { $imported } / { $count }
import-stack-library = Kitaplıkta { $count } benzer
import-stack-open-hint = Hepsini göstermek için tıklayın
import-stack-close-hint = Onları yeniden gizlemek için tıklayın
import-stack-compare = Karşılaştır…
import-stack-compare-hint = Bu fotoğrafları yan yana karşılaştır (boşluk tuşu)
import-stack-keep-all = Tümünü tut
import-stack-keep-all-hint = Aynı dosyalar dahil hepsini içe aktar ve onları bir daha birlikte bulma
import-stack-collapse = Daralt
import-stack-collapse-hint = Onları yeniden tek yığın olarak göster (Esc)

# Comparing the photos of a group with the best one so far. The best photo is on
# the left, and the photo to decide about is on the right.
import-group-best = Şimdiye kadarki en iyi
import-group-number = Grup { $number } / { $total }
import-group-counts = { $kept } tutulan · { $skipped } atlanan · { $undecided } kararsız
import-group-previous-hint = Önceki grup (yukarı ok tuşu)
import-group-next-hint = Sonraki grup (aşağı ok tuşu)
import-group-skip = Atla
import-group-skip-text = Sağdaki fotoğrafı içe aktarma
import-group-skip-hint = Dosya olduğu yerde kalır
import-group-keep = Tut
import-group-keep-text = İkisini de içe aktar ve onları bir daha birlikte bulma
import-group-keep-hint = Karar verilmeyen fotoğraflar da içe aktarılır, ancak Kitaplık onları yeniden bulur
import-group-better = Daha iyi
import-group-better-text = Diğerlerini sağdaki fotoğrafla karşılaştır
import-group-better-hint = Şimdiye kadarki en iyi fotoğraf olur. Önceki hakkında sonra karar verirsiniz
import-group-undecided = Kararsız
import-group-skip-rest = Kalanları atla
import-group-skip-rest-hint = Bu grubun yalnızca en iyi fotoğrafını ve tuttuklarınızı içe aktar
import-group-keep-rest = Kalanları tut
import-group-keep-rest-hint = Karar vermediğiniz bu grubun tüm fotoğraflarını tutun
import-group-undo = Geri al
import-group-undo-hint = Son kararı geri al (Ctrl+Z, Mac'te Cmd+Z)
# A button with the key that does the same, like "Skip (X)".
import-group-with-key = { $action } ({ $key })
# The title of a photo that is clearly sharper than others of its group.
import-group-sharpest = { $title } · Daha keskin
import-sharpest-hint = Bu grubun diğer fotoğraflarından belirgin şekilde daha keskin. Yüzleri kendiniz kontrol edin, çünkü keskin bir arka plan da sayılır
import-group-identical-hint = Daha fazlasını tutmadığınız sürece bu dosyalardan yalnızca biri içe aktarılır
import-groups-all-decided = Tüm gruplar hakkında karar verdiniz
# Develop shell: the tool tabs beside the photo. Widget and scroll identities
# use the stable DevelopTab key, never these labels.
develop-tab-looks = Görünümler
develop-tab-light = Işık
develop-tab-color = Renk
develop-tab-detail = Ayrıntı
develop-tab-mask = Maske
develop-tab-lens = Objektif
develop-tab-crop = Kırpma
develop-tab-history = Geçmiş
develop-tab-looks-help = Kamera profili, görünümler ve hazır ayarlar
develop-tab-light-help = Pozlama, kontrast ve eğriler
develop-tab-color-help = Beyaz dengesi, doygunluk, siyah beyaz, tek renkler ve renk derecelendirme
develop-tab-detail-help = Keskinleştirme, gürültü azaltma, pürüzsüz cilt, vinyet ve gren
develop-tab-mask-help = Opaklık, harmanlama kipi ve seçili katmanın alanı
develop-tab-lens-help = Bozulmayı, renk saçaklarını ve karanlık köşeleri düzelt
develop-tab-crop-help = Fotoğrafı kırp, doğrult, perspektifi düzelt, döndür veya çevir
develop-tab-history-photo-help = Anlık görüntüler, düzenleme adımları ve fotoğraf bilgileri

# Develop photo info, in the History tab. The values are raw data: filenames, camera and lens
# metadata, coordinates, and dimensions stay verbatim.
develop-info-title = Bilgi
develop-info-file = Dosya
develop-info-format = Biçim
develop-info-size = Boyut
develop-info-cropped = Kırpıldı
develop-info-hdr = HDR
# { $stops } is the raw number of stops, formatted by the app.
develop-info-hdr-value = Beyazın { $stops } stop üstündeki vurgular
develop-info-taken = Çekildi
develop-info-camera = Kamera
develop-info-lens = Objektif
develop-info-focal-length = Odak uzaklığı
develop-info-aperture = Diyafram
develop-info-iso = ISO
develop-info-shutter = Enstantane
develop-info-location = Konum
develop-info-focus-area = Odak alanı
develop-info-focus-distance = Odak mesafesi

# Develop history panel chrome.
develop-history-snapshot-name-hint = Anlık görüntü adı
develop-history-new-snapshot = Yeni anlık görüntü
develop-history-rename-snapshot = Anlık görüntüyü yeniden adlandır
develop-history-snapshots-section = Anlık görüntüler
develop-history-steps-section = Adımlar

# Develop history step descriptors. Services deliver presentation-neutral
# descriptors, and these complete messages format them. Snapshot names, author
# names, look names, and layer names are raw values and stay verbatim in their
# arguments. Summaries take each part as a complete message in a named
# argument, so translations can reorder them.
develop-history-unedited = Düzenlenmemiş
develop-history-first-edits = İlk düzenlemeler
develop-history-back = Daha önceki bir adıma dön
develop-history-one-part = { $part }
develop-history-two-parts = { $first }, { $second }
develop-history-count = { $count ->
    [one] { $count } değişiklik
   *[other] { $count } değişiklik
}
develop-history-author = { $author }: { $step }
develop-history-part-camera-profile = Kamera profili
develop-history-part-ai-noise-removal = Yapay zeka gürültü giderme
develop-history-part-repair = Onarım
develop-history-part-lens-correction = Objektif düzeltmesi
develop-history-part-crop = Kırpma
# { $kind } is a stable select key of the adjustment group, not display text.
# Shared with the adjustments panels through the same stable mapping.
develop-adjustment-name = { $kind ->
    [noise-reduction] Gürültü azaltma
    [skin] Cilt
    [white-balance] Beyaz dengesi
    [light] Işık
    [curves] Eğriler
    [mixer] Renk karıştırıcı
    [black-white] Siyah beyaz
    [color] Renk
    [grading] Renk derecelendirme
    [sharpening] Keskinleştirme
    [vignette] Vinyet
   *[grain] Gren
}
# { $slider } is a stable select key of the light slider, not display text.
develop-light-slider-name = { $slider ->
    [exposure] Pozlama
    [brightness] Parlaklık
    [contrast] Kontrast
    [highlights] Vurgular
    [shadows] Gölgeler
    [whites] Beyazlar
   *[blacks] Siyahlar
}
# { $name } is the raw look name.
develop-history-part-look = Görünüm “{ $name }”
develop-history-part-no-look = Görünüm yok
# { $name } is the raw layer name.
develop-history-part-layer-added-one = “{ $name }” ekle
develop-history-part-layer-added-count = { $count ->
    [one] { $count } katman ekle
   *[other] { $count } katman ekle
}
develop-history-part-layer-removed-one = “{ $name }” sil
develop-history-part-layer-removed-count = { $count ->
    [one] { $count } katman sil
   *[other] { $count } katman sil
}
develop-history-part-layers-changed = Katmanlar
develop-history-part-layer-one = “{ $name }” katmanı
develop-history-part-layer-order = Katman sırası

# Develop editor shell: dock titles, the variant selector, and statuses.
# Variant numbers, missing add-on names, and diagnostics are raw values and
# stay verbatim in their arguments. Mixer colors use stable select keys.
develop-dock-layers = Katmanlar
develop-variant-original = Özgün
develop-variant-copy = Kopya { $number }
develop-variant-new-copy = Yeni sanal kopya
develop-variant-new-copy-hint = Aynı fotoğrafı başka bir şekilde düzenleyin. Dosya kopyalanmaz
develop-status-variant-created = Sanal kopya { $number } oluşturuldu
develop-error-variant-create = Sanal kopya oluşturulamadı: { $technical-details }
# { $kind } is a stable select key, not display text; { $number } is the raw
# variant number, supplied for both branches. The status keeps only these
# stable values, so it rerenders after a language change.
develop-status-variant-shown = { $kind ->
    [original] Gösterilen: Özgün
   *[copy] Gösterilen: Kopya { $number }
}
develop-error-variant-open = Kopya açılamadı: { $technical-details }
develop-error-histogram = Histogram hesaplanamadı: { $technical-details }
develop-no-photo-open = Açık fotoğraf yok
develop-background-title = Arka plan
develop-background-hint = Tüm fotoğrafı değiştirir. Bir bölümünü değiştirmek için katman ekleyin.
develop-dust-repair-count = { $count ->
    [one] { $count } onarım
   *[other] { $count } onarım
}
develop-error-preview-update = Önizleme güncellenemedi: { $technical-details }
develop-error-preview-before-update = Önizlemeden önceki güncelleme başarısız: { $technical-details }
develop-error-mask-edit = Maske düzenlenemedi: { $technical-details }
develop-status-no-mixer-color = Değiştirilecek renk yok. Daha az gri bir şeye tıklayın
develop-error-mixer-color-pick = Karıştırıcı rengi seçilemedi: { $technical-details }
# { $color } is a stable select key of the mixer color, not display text, so
# the whole status is localized.
develop-status-mixer-color-chosen = { $color ->
    [red] Renk karıştırıcıda kırmızı seçildi
    [orange] Renk karıştırıcıda turuncu seçildi
    [yellow] Renk karıştırıcıda sarı seçildi
    [green] Renk karıştırıcıda yeşil seçildi
    [aqua] Renk karıştırıcıda turkuaz seçildi
    [blue] Renk karıştırıcıda mavi seçildi
    [purple] Renk karıştırıcıda mor seçildi
   *[magenta] Renk karıştırıcıda magenta seçildi
}
# { $names } are the raw missing add-on names, joined only at render.
develop-missing-add-ons-warning = Bu fotoğraf, düzenlendiği yerde farklı görünüyor. Bu bilgisayarda yok: { $names }

# Adjustments panel. Section titles reuse develop-adjustment-name and the seven
# light sliders reuse develop-light-slider-name. Kelvin values, pixel and degree
# units, and the numeric curve readout are raw values and stay verbatim.
develop-wb-pick-gray = Gri seç
develop-wb-pick-gray-hint = Fotoğrafta gri olması gereken bir şeye tıklayın
develop-wb-kelvin = Kelvin
develop-wb-presets = Hazır ayarlar:
# { $preset } is a stable select key of a white-balance preset, not display
# text. { $name } is the raw preset name, shown verbatim by the `other` branch
# so an unknown future preset is never mislabeled as a known one.
develop-wb-preset-name = { $preset ->
    [daylight] Gün ışığı
    [cloudy] Bulutlu
    [shade] Gölge
    [tungsten] Tungsten
    [fluorescent] Floresan
    [flash] Flaş
   *[other] { $name }
}
develop-wb-temperature = Sıcaklık
develop-wb-tint = Ton
# { $channel } is a stable select key of a curve channel. RGB is a technical
# token and stays unchanged in every catalog.
develop-channel-name = { $channel ->
    [rgb] RGB
    [red] Kırmızı
    [green] Yeşil
   *[blue] Mavi
}
# { $name } is a complete channel-name message.
develop-channel-edited = { $name } •
develop-curve-remove-point = Noktayı kaldır
develop-curve-remove-point-hint = Nokta eklemek veya seçmek için eğriye tıklayın
develop-mixer-not-used-bw = Siyah beyazda kullanılmaz
develop-sharpening-amount = Miktar
develop-sharpening-radius = Yarıçap
develop-sharpening-threshold = Eşik
develop-sharpening-hint = Yarıçap: ayrıntıların boyutu. Eşik: gürültüyü ve düz alanları hariç tutar.
develop-noise-luminance = Parlaklık
develop-noise-keep-detail = Ayrıntıyı koru
develop-noise-color = Renk
develop-skin-smoothness = Pürüzsüzlük
develop-skin-even-color = Düzgün renk
develop-skin-keep-pores = Gözenekleri koru
develop-skin-size = Boyut
develop-skin-hint = Cilt seçen bir katman için. Düzgün renk: kırmızı alanları zayıflatır. Boyut: fotoğraftaki en büyük düzensizliğin boyutu; bir sivilcenin genişliği kadar.
develop-vignette-amount = Miktar
develop-vignette-midpoint = Orta nokta
develop-vignette-roundness = Yuvarlaklık
develop-vignette-feather = Tüy
develop-vignette-hint = Orta nokta: merkezden uzaklık. Yuvarlaklık: sol dikdörtgen, sağ dairedir. Tüy: kenarın ne kadar yumuşak olduğu.
develop-grain-amount = Miktar
develop-grain-size = Boyut
develop-grain-roughness = Pürüzlülük
develop-grain-hint = Değerlendirmek için %100'e yakınlaştırın. Küçük resimler daha azını gösterir.
develop-color-vibrance = Canlılık
develop-color-saturation = Doygunluk
develop-slider-reset-hint = Sıfırlamak için çift tıklayın

# Color tools: the color mixer, color grading, and black and white.
# { $color } is a stable select key of a mixer color, not display text.
develop-mixer-color-name = { $color ->
    [red] Kırmızı
    [orange] Turuncu
    [yellow] Sarı
    [green] Yeşil
    [aqua] Turkuaz
    [blue] Mavi
    [purple] Mor
   *[magenta] Magenta
}
develop-pick-from-photo = Fotoğraftan seç
develop-mixer-pick-hint = Buraya seçmek için fotoğraftaki bir renge tıklayın
develop-mixer-hue = Ton
# { $before } and { $after } are stable select keys of the neighboring mixer
# colors. English lowercases the color names here, unlike the standalone labels.
develop-mixer-hue-hint = Sol: daha fazla { $before ->
    [red] kırmızı
    [orange] turuncu
    [yellow] sarı
    [green] yeşil
    [aqua] turkuaz
    [blue] mavi
    [purple] mor
   *[magenta] magenta
}. Sağ: daha fazla { $after ->
    [red] kırmızı
    [orange] turuncu
    [yellow] sarı
    [green] yeşil
    [aqua] turkuaz
    [blue] mavi
    [purple] mor
   *[magenta] magenta
}.
develop-mixer-saturation = Doygunluk
develop-mixer-luminance = Parlaklık
# { $tone } is a stable select key of a grading tone, not display text.
develop-tone-name = { $tone ->
    [shadows] Gölgeler
    [midtones] Orta tonlar
   *[highlights] Vurgular
}
develop-grading-wheel-hint = Renk eklemek için tekerlekte sürükleyin. Çift tıklama kaldırır
develop-grading-hue = Ton
develop-grading-saturation = Doygunluk
develop-grading-luminance = Parlaklık
develop-grading-blending = Harmanlama
develop-grading-balance = Denge
develop-grading-hint = Harmanlama: tonların ne kadar örtüştüğü. Denge: sol daha fazla tonu gölge, sağ vurgu sayar.
develop-bw-remove-color = Rengi kaldır
develop-bw-remove-color-hint = Renk derecelendirme hâlâ çalışır; örneğin sepya için
develop-bw-filter = Filtre
# { $filter } is a stable select key of a black-and-white filter, not display
# text. { $name } is the raw filter name, shown verbatim by the `other` branch
# so an unknown value is never mislabeled as a known filter.
develop-bw-filter-name = { $filter ->
    [none] Yok
    [yellow] Sarı
    [orange] Turuncu
    [red] Kırmızı
    [green] Yeşil
    [blue] Mavi
   *[other] { $name }
}
develop-bw-filter-custom = Özel
develop-bw-filter-hint = Objektifin önündeki renkli bir filtre gibi

# Hue-range wheel for masks. The degree unit and the color readout are raw.
develop-hue-pick-hint = Aralığı oraya taşımak için fotoğraftaki bir renge tıklayın
develop-hue-wheel-hint = Aralığı başka renklere sürükleyin, kenarlarını genişletmek için, eğrilerini renklerin ne kadar doygun olduğunu seçmek için kullanın.{ "\u000A" }Gri ortadadır. Aralığı oraya taşımak için dışarıya tıklayın
develop-hue-hue = Ton
develop-hue-width = Genişlik
develop-hue-least-saturated = En az doygun
develop-hue-most-saturated = En çok doygun
develop-hue-smoothness = Pürüzsüzlük
develop-error-hue-pick = Renk seçilemedi: { $technical-details }
develop-status-hue-gray = Bu gri. Renkli bir şeye tıklayın

# Grey picker for the white balance. The RGB percent readout is a raw technical
# value and stays verbatim.
develop-error-grey-pick = Beyaz dengesi seçilemedi: { $technical-details }
develop-status-grey-too-dark = Orada renk görmek için çok karanlık. Daha açık bir griye tıklayın
develop-status-grey-too-bright = Orada çok aydınlık, bu nedenle rengi kayboluyor. Daha koyu bir griye tıklayın
develop-status-grey-out-of-range = Bu renk gri olmak için çok güçlü. Beyaz dengesi sınırında
develop-status-grey-set = Beyaz dengesi ayarlandı
develop-grey-hint-too-dark = Çok karanlık
develop-grey-hint-too-bright = Çok aydınlık
develop-grey-hint-gray = Zaten gri
develop-grey-hint-colorful = Çok renkli
develop-grey-hint-click = Gri yapmak için tıklayın

# Histogram. The style choices reuse histogram-brightness and the raw RGB token.
develop-histogram-hint = Renkler ve parlaklık arasında geçiş yapmak için tıklayın
# { $stops } is the raw number of stops above white.
develop-histogram-hint-hdr = Renkler ve parlaklık arasında geçiş yapmak için tıklayın{ "\u000A" }Parlak çizginin sağında: beyazdan daha parlak vurgular, en fazla { $stops ->
    [one] { $stops } stop
   *[other] { $stops } stop
}
# { $kind } is a stable select key (shadows/highlights); { $percent } is the raw
# formatted percentage or dash.
develop-histogram-clipping = { $kind ->
    [shadows] Gölgeler
   *[highlights] Vurgular
} { $percent }
develop-histogram-clipping-shadows-hint = Gölgeler: en az bir renk kanalında ayrıntısı kaybolmuş fotoğraf bölümü
develop-histogram-clipping-highlights-hint = Vurgular: en az bir renk kanalında ayrıntısı kaybolmuş fotoğraf bölümü
develop-histogram-clipping-highlights-hdr-hint = Vurgular: bu ekranın gösterebileceğinden daha parlak fotoğraf bölümü

# AI noise removal. The raw fallback problem text goes only through
# technical-details in the localized wrapper.
develop-denoise-toggle = Yapay zeka gürültü giderme
develop-denoise-toggle-hint = Az ışıkla çekilen fotoğraflar için. Bu bilgisayardaki bir sinir ağı gürültüyü giderir ve ayrıntıları korur. Fotoğraf hiçbir yere gönderilmez
develop-denoise-amount = Miktar
# { $percent } is the raw formatted progress percentage.
develop-denoise-progress = Gürültü gideriliyor… %{ $percent }
develop-error-denoise = Gürültü giderilemedi: { $technical-details }
develop-status-denoise-fallback = Grafik kartı olmadan gürültü giderildi; bu daha yavaştır ({ $technical-details })

# Dodge and burn choices. The stored layer names are raw persisted values and
# are never localized; only the choice labels are.
develop-dodge-burn-title = Açma ve yakma
# { $change } is a stable select key (dodge/burn), not display text.
develop-dodge-burn-change = { $change ->
    [dodge] Açma
   *[burn] Yakma
}
develop-dodge-burn-dodge-hint = Fotoğrafın bölümlerini aydınlat
develop-dodge-burn-burn-hint = Fotoğrafın bölümlerini karart
develop-dodge-burn-change-label = Değişiklik
# { $tones } is a stable select key of the reacting brightness range.
develop-dodge-burn-tones = { $tones ->
    [all] Tüm tonlar
    [shadows] Gölgeler
    [midtones] Orta tonlar
   *[highlights] Vurgular
}
develop-dodge-burn-tones-hint = Hangi bölümlerin tepki verdiği; düzenlenmemiş fotoğraftaki parlaklıklarına göre
develop-dodge-burn-hint = Güçlendirmek için bir yerin üzerinden tekrar geçin. Alt tuşu bir kısmını kaldırır.

# Color chart camera profiles. The editable default profile name and the made
# profile's name are raw persisted values and stay verbatim. Unknown chart
# diagnostics appear only as technical details.
develop-chart-new-profile = Renk kartından yeni profil…
develop-chart-new-profile-hint = Calibrite ColorChecker Passport Photo 2 gibi 24 yamalı bir renk kartının fotoğrafından kameranız için profil oluşturun
develop-chart-not-found = Renk kartı bulunamadı. Köşeleri yamalarına taşıyın
develop-error-chart-search = Renk kartı aranamadı: { $technical-details }
develop-chart-title = Renk kartından profil
develop-chart-searching = Kart aranıyor…
# { $before } and { $after } are the raw formatted average color differences.
develop-chart-difference = Bu fotoğrafta ortalama renk farkı: profilsüz { $before }, profilli { $after }
develop-chart-difference-hint = Beyaz dengesi düzeltilmiş 24 yamada ölçüldü (CIEDE2000). Yaklaşık 1 zorlukla görünür
# { $best } is the raw formatted achievable difference.
develop-chart-cast-warning = ⚠ Kameranın beyaz dengesi bu ışığa uymuyor. Kamerada ayarlayıp fotoğrafları yeniden çekerseniz fark { $best } olabilir
# { $kind } is a stable select key of the chart problem, not display text. The
# four domain branches keep the exact warning messages; `other` is for
# unstructured errors and shows the raw diagnostic as technical details.
develop-chart-problem = { $kind ->
    [not-found] ⚠ Kart bu yerde değil. Köşeleri 24 renk yamasının köşelerine taşıyın
    [too-bright] ⚠ Beyaz yama ölçülmek için çok parlak. Fotoğrafı daha az pozlamayla çekin
    [too-dark] ⚠ Kart çok karanlık. Fotoğrafı daha fazla pozlamayla çekin
    [unusable] ⚠ Bu renklere uyan profil yok. Fotoğrafı yansımalar olmadan eşit ışıkta çekin
   *[other] ⚠ { $technical-details }
}
develop-chart-move-corners = Köşeleri 24 renk yamasının köşelerine taşıyın
develop-chart-name = Ad
develop-chart-set-wb = Beyaz dengesini ayarla
develop-chart-set-wb-hint = Bu fotoğrafta gri yamaları gri yapar
develop-chart-set-exposure = Pozlamayı ayarla
develop-chart-set-exposure-hint = Gri yamalara yansıttıkları ışığı verir; orta gri için %18
develop-chart-make-profile = Profil oluştur
develop-chart-find-again = Yeniden bul
# { $name } is the raw made-profile name.
develop-chart-profile-made = “{ $name }” profili oluşturuldu. Bu ışıktaki diğer fotoğraflara kopyalayabilirsiniz
# { $kind } is a stable select key of the chart problem, not display text. The
# four domain branches keep "Failed to make the profile: <problem>" exactly;
# `other` shows the raw diagnostic as technical details. This is the status-bar
# operation error, distinct from the canvas warning develop-chart-problem.
develop-error-chart-profile = { $kind ->
    [not-found] Profil oluşturulamadı: Kart bu yerde değil. Köşeleri 24 renk yamasının köşelerine taşıyın
    [too-bright] Profil oluşturulamadı: Beyaz yama ölçülmek için çok parlak. Fotoğrafı daha az pozlamayla çekin
    [too-dark] Profil oluşturulamadı: Kart çok karanlık. Fotoğrafı daha fazla pozlamayla çekin
    [unusable] Profil oluşturulamadı: Bu renklere uyan profil yok. Fotoğrafı yansımalar olmadan eşit ışıkta çekin
   *[other] Profil oluşturulamadı: { $technical-details }
}
# Raw fallback when a non-chart ServiceError has no shared structured mapping.
develop-error-chart-profile-fallback = Profil oluşturulamadı: { $technical-details }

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
    [standard] Standart
    [neutral] Nötr
    [flat] Düz
    [linear] Doğrusal
    [embedded] Fotoğraftan
   *[file] { $name }
}
develop-profile-hint = { $profile ->
    [standard] Kameraya uyan renkler ve kontrast
    [neutral] Daha az kontrast, karanlık ve aydınlık alanlarda daha fazla ayrıntı
    [flat] Az kontrast; kendi düzenlemeleriniz için bir başlangıç
    [linear] Ölçüldüğü gibi ışık; karanlık görünür
    [embedded] Kameranın veya başka bir uygulamanın kaydettiği profil
   *[file] İçe aktarılan bir profil
}
# { $camera-kind } is "known" with the raw camera name in { $camera }, or "any".
develop-profile-imported-hint = { $camera-kind ->
    [known] { $camera } için içe aktarılan bir profil
   *[any] Herhangi bir kamera için içe aktarılan bir profil
}

# Copy, paste, reset, and profile choice in the Develop toolbar and the Library
# edits menu. RAW is a technical token.
develop-copy-edits = Düzenlemeleri kopyala
develop-copy-edits-hint = Bu fotoğrafın ayarlarını, görünümünü ve kamera profilini kopyala. Katmanlarını, kırpmasını, objektif düzeltmesini ve onarımlarını değil
develop-paste-edits = Düzenlemeleri yapıştır
develop-paste-edits-hint = Kopyalanan ayarları bu fotoğraf için kullan
develop-paste-edits-disabled-hint = Önce başka bir fotoğrafın düzenlemelerini kopyalayın
develop-paste-edits-hint-selection = Kopyalanan düzenlemeleri tüm seçili fotoğraflar için kullan
develop-paste-edits-disabled-hint-selection = Önce bir fotoğrafın düzenlemelerini kopyalayın
develop-paste-repairs = Onarımları yapıştır
develop-use-preset-menu = Hazır ayar kullan
develop-reset-edits = Düzenlemeleri sıfırla…
develop-camera-profile-menu = Kamera profili
develop-camera-profile-disabled-hint = Yalnızca RAW fotoğrafların kamera profili vardır
# { $count } is the numeric number of copied settings.
develop-status-copied-settings = { $count ->
    [one] { $count } ayar
   *[other] { $count } ayar
} kopyalandı
develop-status-nothing-to-copy = Bu fotoğrafın kopyalanacak ayarı yok
develop-error-copy-edits = Ayarlar kopyalanamadı: { $technical-details }
develop-status-nothing-to-paste = Yapıştırılacak bir şey yok. Önce bir fotoğrafın düzenlemelerini kopyalayın
develop-error-change-edits = Düzenlemeler değiştirilemedi: { $technical-details }
# { $count } is the numeric number of photos being checked.
develop-status-checking-profile = { $count ->
    [one] { $count } fotoğraf
   *[other] { $count } fotoğraf
} için kamera profili kontrol ediliyor…
develop-error-check-profile = Kamera profili kontrol edilemedi: { $technical-details }

# The result of a change of edits, mapped from the owned PendingOperation
# descriptor in edit_presets.rs. { $changed }, { $unfit }, and { $failed } are
# numeric arguments with their own plurals; { $unfit-kind } and { $failed-kind }
# are stable select keys ("zero"/"nonzero") that include or omit the complete
# clauses. { $settings } is the numeric number of pasted settings; { $name } is
# the raw camera-profile or preset name.
develop-status-pasted = { $settings ->
    [one] { $settings } ayar
   *[other] { $settings } ayar
} { $changed ->
    [one] { $changed } fotoğrafa
   *[other] { $changed } fotoğrafa
} yapıştırıldı{ $unfit-kind ->
    [zero] { "" }
   *[nonzero] { ". " }{ $unfit ->
        [one] { $unfit } fotoğraf
       *[other] { $unfit } fotoğraf
    } kamera profilini kullanamaz
}{ $failed-kind ->
    [zero] { "" }
   *[nonzero] { ". " }{ $failed ->
        [one] { $failed } fotoğraf
       *[other] { $failed } fotoğraf
    } başarısız
}
develop-status-profile-used = “{ $name }” kamera profili { $changed ->
    [one] { $changed } fotoğraf için
   *[other] { $changed } fotoğraf için
} kullanıldı{ $unfit-kind ->
    [zero] { "" }
   *[nonzero] { ". " }{ $unfit ->
        [one] { $unfit } fotoğraf
       *[other] { $unfit } fotoğraf
    } kamera profilini kullanamaz
}{ $failed-kind ->
    [zero] { "" }
   *[nonzero] { ". " }{ $failed ->
        [one] { $failed } fotoğraf
       *[other] { $failed } fotoğraf
    } başarısız
}
develop-status-preset-used = “{ $name }” { $changed ->
    [one] { $changed } fotoğraf için
   *[other] { $changed } fotoğraf için
} kullanıldı{ $unfit-kind ->
    [zero] { "" }
   *[nonzero] { ". " }{ $unfit ->
        [one] { $unfit } fotoğraf
       *[other] { $unfit } fotoğraf
    } kamera profilini kullanamaz
}{ $failed-kind ->
    [zero] { "" }
   *[nonzero] { ". " }{ $failed ->
        [one] { $failed } fotoğraf
       *[other] { $failed } fotoğraf
    } başarısız
}
develop-status-reset = { $changed ->
    [one] { $changed } fotoğraf
   *[other] { $changed } fotoğraf
} sıfırlandı{ $unfit-kind ->
    [zero] { "" }
   *[nonzero] { ". " }{ $unfit ->
        [one] { $unfit } fotoğraf
       *[other] { $unfit } fotoğraf
    } kamera profilini kullanamaz
}{ $failed-kind ->
    [zero] { "" }
   *[nonzero] { ". " }{ $failed ->
        [one] { $failed } fotoğraf
       *[other] { $failed } fotoğraf
    } başarısız
}
# When nothing changed, the operation does not appear. { $unfit-kind } chooses
# between the two bases; the failed clause follows either.
develop-status-nothing-changed = { $unfit-kind ->
    [zero] Bir şey değişmedi. Fotoğraflar zaten böyle görünüyor
   *[nonzero] Bir şey değişmedi. { $unfit ->
        [one] { $unfit } fotoğraf
       *[other] { $unfit } fotoğraf
    } kamera profilini kullanamaz
}{ $failed-kind ->
    [zero] { "" }
   *[nonzero] { ". " }{ $failed ->
        [one] { $failed } fotoğraf
       *[other] { $failed } fotoğraf
    } başarısız
}

# The reset confirmation, with complete title, text, and accept messages.
# { $count } is the numeric number of photos to reset.
develop-reset-question = { $count ->
    [one] { $count } fotoğrafın
   *[other] { $count } fotoğrafın
} düzenlemeleri sıfırlansın mı?
develop-reset-text = Ayarlar, katmanlar, kırpma ve onarımlar kaldırılır. Geliştir'deki her fotoğrafın geçmişi önceki düzenlemeleri korur.
develop-reset-accept = Düzenlemeleri sıfırla

# The presets panel and its save and manage dialogs. DialogCancel is shared;
# the action labels are scoped to the Develop dialogs.
develop-presets-title = Hazır ayarlar
develop-save-as-preset = Hazır ayar olarak kaydet…
develop-save-as-preset-hint = Ayarları ve görünümü diğer fotoğraflar için kaydet
develop-save-as-preset-disabled-hint = Bu fotoğrafın kaydedilecek ayarı yok
develop-rename-or-delete = Yeniden adlandır veya sil…
develop-no-presets = Kaydedilmiş hazır ayar yok
develop-save-preset-title = Hazır ayar olarak kaydet
develop-preset-name-hint = Ad
develop-preset-replace-warning = Bu, aynı ada sahip hazır ayarın yerini alır
develop-action-save = Kaydet
develop-action-replace = Değiştir
develop-action-rename = Yeniden adlandır
develop-action-delete = Sil
develop-action-close = Kapat
develop-action-import = İçe aktar…
develop-action-export = Dışa aktar…
develop-action-export-all = Tümünü dışa aktar…
# { $name } is the raw preset name.
develop-status-preset-saved = “{ $name }” hazır ayarı kaydedildi
# { $name } is the raw new preset name.
develop-status-preset-renamed = Hazır ayar “{ $name }” olarak yeniden adlandırıldı
develop-status-preset-name-taken = Bu ada sahip bir hazır ayar zaten var
develop-error-preset-rename = Hazır ayar yeniden adlandırılamadı: { $technical-details }
# { $name } is the raw deleted preset name.
develop-status-preset-deleted = “{ $name }” hazır ayarı silindi
develop-error-import-presets-save = İçe aktarma hazır ayarları kaydedilemedi: { $technical-details }
develop-error-presets-save = Hazır ayarlar kaydedilemedi: { $technical-details }
# A standalone count label beside a preset name in the manage list, formatted
# immediately for that widget, never embedded in a status sentence.
develop-setting-count = { $count ->
    [one] { $count } ayar
   *[other] { $count } ayar
}

# The shared manage list of preset_dialog.rs.
develop-manage-empty = Hiçbir şey kaydedilmedi
develop-rename-disabled-hint = Henüz kullanılmayan bir ad girin

# Layer templates: the toolbar menu, the dialogs, the reports, and the
# mask-doubt signs. Template names and paths are raw values; raw name lists are
# joined only as raw list values when the status is rendered.
develop-add-layer-template-menu = Katman şablonu ekle
develop-templates-menu = Şablonlar
develop-templates-menu-hint = Aynı katmanları birkaç fotoğrafta kullan
develop-no-templates = Henüz şablon yok
develop-save-as-template = Şablon olarak kaydet…
develop-save-as-template-hint = Katmanları maskeleriyle birlikte diğer fotoğraflarda kullanmak için kaydet
develop-save-as-template-disabled-hint = Bu fotoğrafın katmanı yok
develop-manage-templates = Şablonları yönet…
# { $count } is the numeric number of layers the template adds.
develop-template-add-hint = { $count ->
    [one] { $count } katman
   *[other] { $count } katman
} ekle
# A standalone count label beside a template name in the manage list, formatted
# immediately for that widget, never embedded in a status sentence.
develop-layer-count = { $count ->
    [one] { $count } katman
   *[other] { $count } katman
}
# { $doubt } is a stable select key of the mask doubt; the click instruction is
# part of the complete hint message, after the line break.
develop-mask-doubt-hint = { $doubt ->
    [painted] Bu maske başka bir fotoğraf için boyandı. Uyup uymadığını kontrol edin
    [found-subject] Bu, bu fotoğrafta yeniden arandı. Doğru alan olup olmadığını kontrol edin
   *[missing-subject] Bu fotoğrafta uygun bir şey bulunamadı, bu nedenle katman gizli. Alanını seçin, sonra katmanı gösterin
}.{ "\u000A" }Bu işareti kaldırmak için tıklayın.
# { $added } and { $missing } are numeric; { $missing-kind } and { $check-kind }
# are stable select keys ("zero"/"nonzero") for the complete clauses.
develop-status-layers-added = { $added ->
    [one] { $added } katman
   *[other] { $added } katman
} eklendi{ $missing-kind ->
    [zero] { "" }
   *[nonzero] { ". " }{ $missing ->
        [one] { $missing } eşleşen alanı olmayan katman gizli
       *[other] { $missing } eşleşen alanı olmayan katman gizli
    }
}{ $check-kind ->
    [zero] { "" }
   *[nonzero] { ". " }⚠ ile işaretlenen maskeleri kontrol edin
}
develop-layer-templates-title = Katman şablonları
# { $name } is the raw template name.
develop-status-template-saved = “{ $name }” şablonu kaydedildi
# { $name } is the raw new template name.
develop-status-template-renamed = Şablon “{ $name }” olarak yeniden adlandırıldı
# { $name } is the raw deleted template name.
develop-status-template-deleted = “{ $name }” şablonu silindi
develop-status-no-layers-to-save = Kaydedilecek katman yok
develop-error-template-save = Şablon kaydedilemedi: { $technical-details }
develop-error-templates-save = Şablonlar kaydedilemedi: { $technical-details }
develop-error-templates-import = Katman şablonları içe aktarılamadı: { $technical-details }
# { $count } is the numeric number of imported templates; { $path } is the raw
# path; { $renamed-kind } and { $mask-check-kind } are stable select keys;
# { $names } are the raw final template names, joined only at render.
develop-status-templates-imported = { $count ->
    [one] { $count } şablon
   *[other] { $count } şablon
} { $path } konumundan içe aktarıldı{ $renamed-kind ->
    [zero] { "" }
   *[nonzero] { ". " }Çakışanlar yeniden adlandırıldı; son adlar: { $names }
}{ $mask-check-kind ->
    [zero] { "" }
   *[nonzero] { ". " }Uyguladıktan sonra ⚠ ile işaretlenen maskeleri kontrol edin
}
develop-status-template-gone = Bir şablon artık kaydedilmiş değil
# { $count } is the numeric number of exported templates; { $path } is raw.
develop-status-templates-exported = { $count ->
    [one] { $count } şablon
   *[other] { $count } şablon
} { $path } konumuna dışa aktarıldı
develop-error-templates-export = Katman şablonları dışa aktarılamadı: { $technical-details }
# { $name } is the raw template name.
develop-status-adding-template = “{ $name }” ekleniyor…
# { $name } is the raw template name; { $count } is the numeric photo count.
develop-status-adding-template-to = “{ $name }” { $count ->
    [one] { $count } fotoğrafa
   *[other] { $count } fotoğrafa
} ekleniyor…
develop-error-add-layers = Katmanlar eklenemedi: { $technical-details }
# { $changed }, { $check }, and { $failed } are numeric; { $check-kind } and
# { $failed-kind } are stable select keys ("zero"/"nonzero").
develop-status-templates-added = { $changed ->
    [one] { $changed } fotoğrafa
   *[other] { $changed } fotoğrafa
} katman eklendi{ $check-kind ->
    [zero] { "" }
   *[nonzero] { ". " }Geliştir'de ⚠ ile işaretlenen { $check ->
        [one] { $check } fotoğrafın
       *[other] { $check } fotoğrafın
    } maskelerini kontrol edin
}{ $failed-kind ->
    [zero] { "" }
   *[nonzero] { ". " }{ $failed ->
        [one] { $failed } fotoğraf
       *[other] { $failed } fotoğraf
    } başarısız
}
# The app-supplied filter name of the native template file dialogs. The default
# filename payloads stay unchanged raw values.
develop-template-file-filter = Katman şablonları
develop-save-template-title = Katmanları şablon olarak kaydet
develop-template-name-hint = Ad; örneğin Portre
# { $count } is the raw numeric number of selected layers.
develop-template-only-selected = Yalnızca seçilenler ({ $count })
# { $count } is the raw numeric number of all layers.
develop-template-whole-stack = Tüm yığın ({ $count })
develop-template-masks-note = Maskeler de kaydedilir. Konular, kişiler ve gökyüzü her fotoğrafta yeniden aranır.
develop-template-replace-warning = Bu, aynı ada sahip şablonun yerini alır

# The lens panel. Lens names, camera names, and diagnostics are raw values and
# stay verbatim. Unit suffixes (" mm", "f/…") and the numeric slider formats
# stay raw, like the other Develop units. The *-kind arguments are stable
# select keys, so each text is one complete message whose branches a
# translation can reword.
develop-lens-correct = Objektifi düzelt
develop-lens-correct-hint = Karşılaştırmak için kapatın. Ayarlar korunur.
develop-lens-profile-title = Profil
develop-lens-manual-title = Elle
develop-lens-reset = Sıfırla
develop-lens-fringes-title = Aydınlık kenarlardaki saçaklar
develop-lens-zoom-hint = Değerlendirmek için %100'e yakınlaştırın.
develop-lens-applies-hint = Tüm katmanlardan önce tüm fotoğrafa uygulanır.
# Slider labels shared by the manual group and the profile amounts.
develop-lens-distortion = Bozulma
develop-lens-corners = Köşeler
develop-lens-red-cyan = Kırmızı / Camgöbeği
develop-lens-blue-yellow = Mavi / Sarı
develop-lens-purple = Mor
develop-lens-green = Yeşil
develop-lens-use-profile = Objektif profili kullan
develop-lens-use-profile-hint = Lensfun'dan, içe aktarılan bir XML profilinden veya fotoğrafın kendisinden
develop-lens-choose = Objektif seç…
# The hover text of the Import… button (develop-action-import).
develop-lens-import-hint = Lensfun XML veya XML.GZ objektif profillerini içe aktar
develop-lens-source-database = Veritabanı
develop-lens-source-database-hint = Lensfun'dan veya içe aktardığınız bir profilden
develop-lens-source-embedded = Fotoğraftan
# Also the weak text below an embedded profile; same words, one message.
develop-lens-source-embedded-hint = Kamera tarafından fotoğrafa kaydedildi
# { $name } is the raw detected lens name.
develop-lens-found = Bulundu: { $name }
develop-lens-photo-contains-profile = Fotoğraf bir profil içeriyor.
# { $stored-kind } is "known" with the raw stored lens name in { $lens }, or
# "unknown" without one.
develop-lens-not-found = { $stored-kind ->
    [known] Kesin olarak bulunamadı: { $lens }
   *[unknown] Fotoğraf objektifin adını içermiyor.
}
develop-lens-finished-photo-hint = Birçok kamera bitmiş fotoğrafları zaten düzeltir. Önce düz çizgileri kontrol edin.
develop-lens-search-hint = Ara; örneğin: 24-70 2.8
# { $source } is a stable select key ("imported"/"lensfun"); { $name } is the
# raw lens name, shown verbatim by both branches.
develop-lens-choice-name = { $source ->
    [imported] { $name } (içe aktarılan)
   *[lensfun] { $name }
}
# { $found-kind } is a stable select key ("none"/"some"/"capped"); { $count }
# and { $shown } are numeric.
develop-lens-search-count = { $found-kind ->
    [none] Objektif bulunamadı
    [some] { $count } bulundu
   *[capped] { $count } içinden { $shown } gösteriliyor
}
develop-lens-focal-length-hint = Odak uzaklığı
develop-lens-aperture-hint = Diyafram. Karanlık köşeleri düzeltmek için gerekir
# { $profile-kind } is a stable select key ("embedded"/"database").
develop-lens-amount-missing-hint = { $profile-kind ->
    [embedded] Fotoğraf bunu içermiyor veya bilinen bir biçimde değil
   *[database] Bu objektif için ölçülmedi
}
develop-lens-remove-fringes = Renk saçaklarını kaldır
develop-error-lens-correction = Bu objektif düzeltmesi kullanılamıyor: { $technical-details }
develop-status-lens-profile-unusable = Bu objektif profili bu fotoğraf için kullanılamıyor
develop-error-lens-profiles-import = Objektif profilleri içe aktarılamadı: { $technical-details }
# The app-supplied filter name of the native lens-profile file dialog.
develop-lens-file-filter = Lensfun XML profilleri
develop-status-lens-profile-already-imported = Bu objektif profili dosyası zaten içe aktarıldı
# The structured import report. { $added } and { $more } are numeric;
# { $renamed-shape } is a stable select key ("none"/"one"/"two"/"three"/
# "more") that selects how many raw old/new name pairs the message shows, so
# no renamed list is flattened into an English string. The string literals
# keep the exact spaces and punctuation of the previous status.
develop-status-lens-profiles-imported = { $added ->
    [one] { $added } objektif profili girdisi
   *[other] { $added } objektif profili girdisi
} içe aktarıldı{ $renamed-shape ->
    [none] { "" }
    [one] { "; yeniden adlandırıldı: " }“{ $old-1 }” → “{ $new-1 }”
    [two] { "; yeniden adlandırıldı: " }“{ $old-1 }” → “{ $new-1 }”, “{ $old-2 }” → “{ $new-2 }”
    [three] { "; yeniden adlandırıldı: " }“{ $old-1 }” → “{ $new-1 }”, “{ $old-2 }” → “{ $new-2 }”, “{ $old-3 }” → “{ $new-3 }”
   *[more] { "; yeniden adlandırıldı: " }“{ $old-1 }” → “{ $new-1 }”, “{ $old-2 }” → “{ $new-2 }”, “{ $old-3 }” → “{ $new-3 }”, ve { $more } tane daha
}

# The look panel. Look and profile names, camera names, and diagnostics are
# raw values and stay verbatim. Camera-profile presentation reuses the shared
# develop-profile-* messages through develop::profile_text.
develop-look-profile-label = Kamera profili
develop-look-profile-label-hint = Kameranın ölçtüğü ışığın nasıl renklere dönüştüğü
# The raw file diagnostic is identified as technical details.
develop-look-profile-not-used = ⚠ Profil kullanılmıyor: { $technical-details }
# { $camera } is the raw camera name.
develop-look-default-for-camera = { $camera } kaynaklı yeni fotoğraflar için kullan
# { $group } is a stable select key ("color"/"film"/"cinema"/"black-white"/
# "imported") of the look group, never the translated label.
develop-look-group = { $group ->
    [color] Renk
    [film] Film
    [cinema] Sinema
    [black-white] SB
   *[imported] İçe aktarılan
}
develop-look-empty-hint = Burada kullanmak için renk tabloları (.cube) içe aktarın.
# The hover text of the Import… button (develop-action-import).
develop-look-import-button-hint = Renk tabloları (.cube) ve kamera profilleri (.dcp)
# { $name } is the raw look name; the raw file diagnostic is identified as
# technical details.
develop-look-not-used = ⚠ “{ $name }” kullanılmıyor: { $technical-details }
develop-look-amount = Miktar
# The display name of the tile that stands for the photo without a look. The
# functional name of that synthetic look stays unchanged.
develop-look-none = Yok
# { $look-kind } is "none" or "some" with the raw look name in { $name }.
develop-look-section-title = { $look-kind ->
    [none] Görünümler
   *[some] Görünümler: { $name }
}
develop-look-remove-from-list = Listeden kaldır
# { $name } is the raw shown name of the imported file. This text came from a
# Rust line-continuation literal; the whitespace is byte-identical.
develop-look-remove-hint = “{ $name }” listeden kaldır. Onu kullanan fotoğraflar oldukları gibi kalır ve yeniden içe aktarabilirsiniz
develop-error-look-previews = Görünümler gösterilemedi: { $technical-details }
develop-error-look-list-store = Görünüm listesi saklanamadı: { $technical-details }
develop-error-look-import = Görünüm içe aktarılamadı: { $technical-details }
# The structured import status. { $kind } is a stable select key
# ("look"/"profile-camera"/"profile"); { $name } and { $camera } are raw
# values shown verbatim by the branches that use them.
develop-status-look-imported = { $kind ->
    [look] “{ $name }” görünümü içe aktarıldı
    [profile-camera] { $camera } için “{ $name }” profili içe aktarıldı
   *[profile] “{ $name }” profili içe aktarıldı
}
# The app-supplied filter name of the native look file dialog.
develop-look-file-filter = Görünümler ve kamera profilleri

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
develop-layers-add-menu = + Katman
develop-layers-add-question = Hangi alanı değiştirmeli?
develop-layers-whole-photo = Tüm fotoğraf
develop-layers-add-menu-hint = Tüm fotoğraf veya bir bölümü için tüm ayarları içeren bir katman ekle
develop-layers-action-group = Grupla
develop-layers-action-duplicate = Çoğalt
develop-layers-action-ungroup = Grubu çöz
develop-layers-save-as-template = Şablon olarak kaydet…
# The toolbar button hints, combined with their shortcut by shortcut-hint.
develop-layers-group-hint = Seçili katmanları grupla
develop-layers-duplicate-hint = Seçili katmanları çoğalt
develop-layers-delete-hint = Seçili katmanları sil
develop-layers-select-first-hint = Önce bir katman seçin
develop-layers-nodes-toggle = Düğümler
develop-layers-nodes-toggle-hint = Katmanları ve maskeleri bağlı düğümler olarak göster; maskeleri katmanlar arasında taşımak için
# Also the hover text of the background node in the node view.
develop-layers-background-hint = Tüm fotoğrafı ayarla
# Also the plain hover text of the eye button in the node view.
develop-layers-show-hide = Göster veya gizle
# { $collapsed-kind } is a stable select key ("collapsed"/"expanded").
develop-layers-group-visibility-hint = { $collapsed-kind ->
    [collapsed] Bu gruptaki katmanları göster
   *[expanded] Bu gruptaki katmanları gizle
}
develop-layers-color-tag-hint = Rengi değiştir
develop-layers-move-down-hint = Aşağı taşı
develop-layers-move-up-hint = Yukarı taşı
# { $modifiers } is the raw formatted command modifier of the platform. The
# newline is byte-identical to the previous literal.
develop-layers-name-hint = Yeniden adlandırmak için çift tıklayın, daha fazlası için sağ tıklayın.{ "\u000A" }{ $modifiers }+tıklama ve Shift+tıklama birkaç katman seçer.
develop-layers-opacity = Opaklık
develop-layers-blend-mode = Harmanlama kipi
# { $count } is the numeric number of layers in the group.
develop-layers-group-count = { $count ->
    [one] { $count } katman
   *[other] { $count } katman
} içeren grup
develop-layers-add-for = Şunun için katman ekle:

# The mask section, the mask shape settings, and the brush settings.
develop-layers-add-area-menu = + Alan
develop-layers-add-area-hint = Bu katmanın maskesine bir alan ekle
develop-layers-show-mask = Maskeyi göster
develop-layers-show-mask-hint = Maskeli alanı kırmızı boya. Hiç değişikliği olmayan katmanlar her zaman gösterir
develop-layers-whole-photo-mask-note = Katman tüm fotoğrafı değiştirir.
develop-layers-edit-mask-hint = Bu maskeyi düzenle
develop-layers-remove-hint = Kaldır
develop-layers-feather = Tüy
develop-layers-edge-smoothness = Kenar pürüzsüzlüğü
develop-layers-edge-smoothness-hint = Parlaklık ve renk aralıklarında gürültüyü ve ince dokuyu yoksay
develop-layers-density = Yoğunluk
develop-layers-invert = Ters çevir
develop-layers-linear-gradient-note = Fotoğraftaki tutamaçları sürükleyin. Tam etki yeşilden başlar.
develop-layers-radial-gradient-note = Fotoğraftaki tutamaçları sürükleyin: yeşil taşır, kırmızı boyutlandırır, mavi döndürür.
develop-layers-brush-paint = Boya
develop-layers-brush-paint-hint = Maskeye ekle
develop-layers-brush-erase = Sil
develop-layers-brush-erase-hint = Maskeden kaldır (veya boyarken Alt tuşunu basılı tutun)
develop-layers-brush-clear = Temizle
develop-layers-darkest = En koyu
develop-layers-brightest = En aydınlık
# Also the smoothness slider of the color range in the area tools.
develop-layers-smoothness = Pürüzsüzlük
# Also the pick label of the color range in the area tools.
develop-layers-pick-from-photo = Fotoğraftan seç
develop-layers-pick-luminance-hint = Oradaki parlaklığı seçmek için fotoğrafa tıklayın
# This text came from a Rust line-continuation literal; the whitespace is
# byte-identical to the previous text.
develop-layers-subject-note = Renge göre seçildi. Bir şey eksikse Konu aracıyla başka bir kutu çizin veya fırçayla boyayın.
# Also the weak note of the people mask in the people tool.
develop-layers-sky-note = Bir şey eksikse veya fazlaysa fırça ekleyin.
develop-layers-brush-size = Boyut
develop-layers-brush-hardness = Sertlik
develop-layers-brush-strength = Güç
develop-layers-pen-pressure = Kalem baskısı
develop-layers-brush-note = Boyamak için fotoğrafta sürükleyin. [ ve ] boyutu değiştirir.

# The area tools: the color range and the canvas note of the active tool.
develop-areas-remove-color-hint = Kaldırmak için tıklayın
develop-areas-pick-color-hint = Fotoğraftaki bir renge tıklayın. Shift+tıklama başka renk ekler
develop-areas-tolerance = Tolerans
# { $note } is a stable select key of the canvas note.
develop-canvas-note = { $note ->
    [camera-jpeg] Kameranın JPEG'i
    [before] Önce
    [guides] Dikey veya yatay olması gereken kenarlar boyunca çizgiler çizin
    [repair] Bir lekeye veya kırmızı göze tıklayın veya üzerini boyayın
    [brush-dodge] Aydınlatmak için boyayın. Alt geri alır
    [brush-burn] Karartmak için boyayın. Alt geri alır
    [brush] Boya. Alt siler
    [linear] Tam etkiden bittiği yere kadar sürükleyin
    [radial] Merkezden kenara kadar sürükleyin
    [luminance] Seçmek için parlaklığa tıklayın
    [range-color] Seçmek için renge tıklayın. Shift+tıklama başka renk ekler
    [hue] Bir renge tıklayın veya renk tekerleğinden seçin
    [subject] Tüm konunun etrafına bir kutu sürükleyin
    [mixer-color] Değiştirmek için renge tıklayın
    [grey] Gri olması gereken bir şeye tıklayın
   *[color-chart] Köşeleri 24 renk yamasının köşelerine taşıyın
}

# The people tool and the retouch menu. The part and retouch names that are
# stored as layer names stay raw through parts_name and Retouch::name; these
# selects are the display mapping with stable keys.
# { $part } is a stable select key of a person part.
develop-person-part-name = { $part ->
    [person] Tüm kişi
    [head] Baş
    [hair] Saç
    [clothes] Giysiler
    [face-skin] Yüz cildi
    [body-skin] Vücut cildi
    [eyes] Gözler
    [irises] İrisler
    [eyebrows] Kaşlar
    [lips] Dudaklar
   *[teeth] Dişler
}
# { $part } is a stable select key of a person part.
develop-person-part-hint = { $part ->
    [person] Giysileriyle ve tuttuklarıyla
    [head] Boyun olmadan saç, yüz, şapkalar ve gözlükler
    [hair] Uzunsa sakallar da
    [clothes] Giydiği her şey
    [face-skin] Gözler, kaşlar ve ağız olmadan; örneğin düzleştirmek için
    [body-skin] Boyun, kollar, eller ve bacaklar
    [eyes] İki gözün göz kapakları arası her şey
    [irises] Göz bebekleriyle iki gözün renkli kısmı
    [eyebrows] İki kaş
    [lips] Ağzın içi olmadan
   *[teeth] Açık ağzın içi
}
# Also the "People" menu button of the layers panel.
develop-people-name = Kişiler
develop-people-retouch-label = Rötuş
develop-people-remove-blemishes = Lekeleri kaldır
develop-people-remove-blemishes-hint = Yüzlerdeki sivilceleri ve küçük lekeleri onarır. Sonra her onarımı değiştirebilirsiniz
develop-people-remove-red-eyes = Kırmızı gözleri kaldır
develop-people-remove-red-eyes-hint = Flaş nedeniyle kırmızı olan göz bebeklerini koyulaştır
# { $retouch } is a stable select key. The English branches are
# byte-identical to Retouch::name, which stays the stored layer name.
develop-retouch-name = { $retouch ->
    [smooth-skin] Pürüzsüz cilt
    [brighten-eyes] Gözleri aydınlat
   *[whiten-teeth] Dişleri beyazlat
}
# { $retouch } is a stable select key, shared with develop-retouch-name. The
# smooth-skin text came from a Rust line-continuation literal; the whitespace
# is byte-identical.
develop-retouch-hint = { $retouch ->
    [smooth-skin] Cildi daha düzgün yapan ve gözeneklerini koruyan bir katman ekler. Ayrıntı sekmesinde değiştirin
    [brighten-eyes] Tüm gözleri daha aydınlık ve net yapan bir katman ekler
   *[whiten-teeth] Dişleri daha aydınlık ve daha az sarı yapan bir katman ekler
}
develop-people-choose = Kişileri seç…
develop-people-choose-hint = Yalnızca bazılarını seçmek için bu fotoğraftaki kişileri yeniden bul
develop-people-everyone = Herkes
develop-people-everyone-hint = Tüm kişilerin bu bölümlerini seç
develop-people-person-hint = Yalnızca bu kişiyi seç. Eklemek için diğerlerine tıklayın
# { $number } is the numeric 1-based index of the portrait.
develop-people-person-number = Kişi { $number }

# The node view. The window title is display-only; the window keeps the
# stable identity salt "Nodes" in node_view.rs.
develop-nodes-title = Düğümler
develop-nodes-photo = Fotoğraf
develop-nodes-look = Görünüm
develop-nodes-result = Sonuç
develop-nodes-mask = Maske
develop-nodes-drag-layer-hint = Sırayı değiştirmek için başka bir katmanın üzerine sürükleyin
develop-nodes-drag-mask-hint = Orada kullanmak için başka bir katmanın üzerine sürükleyin. Onda maske varsa değiştirilirler
# The node summary wrappers take each part as a complete message or raw value
# in a named argument, so translations reorder the parts instead of
# assembling fragments; a single part needs no wrapper.
develop-nodes-summary-two = { $first } · { $second }
develop-nodes-summary-three = { $first } · { $second } · { $third }
# { $count } is the numeric number of layers in the group.
develop-nodes-layer-count = { $count ->
    [one] { $count } katman
   *[other] { $count } katman
}
develop-nodes-mask-empty = Boş
# { $shape } is the display name of the first mask component, formatted as a
# complete message; { $count } is the numeric number of the other ones.
develop-nodes-mask-summary = { $shape } + { $count }

# Shared selects of the layers and mask UI. The English branches are
# byte-identical to the previous Debug and literal texts.
# { $mode } is a stable select key of a blend mode.
develop-blend-mode-name = { $mode ->
    [normal] Normal
    [multiply] Çarpma
    [screen] Perde
    [overlay] Bindirme
    [soft-light] Yumuşak ışık
    [hard-light] Sert ışık
    [color] Renk
    [luminosity] Parlaklık
    [hue] Ton
    [saturation] Doygunluk
    [difference] Fark
    [lighter-color] Daha açık renk
   *[darker-color] Daha koyu renk
}
# { $combine } is a stable select key of a mask combine mode.
develop-mask-combine-name = { $combine ->
    [add] Ekle
    [subtract] Çıkar
   *[intersect] Kesiştir
}
# { $shape } is a stable select key of a mask shape or area tool; { $parts }
# is the display name of the people parts, formatted as a complete message
# and used only by the people branch. The English branches are byte-identical
# to shape_name, which stays the stored functional name.
develop-mask-shape-name = { $shape ->
    [linear-gradient] Doğrusal gradyan
    [radial-gradient] Radyal gradyan
    [brightness-range] Parlaklık aralığı
    [color-range] Renk aralığı
    [color-wheel] Renk tekerleği
    [brush] Fırça
    [subject] Konu
    [people] { $parts }
    [sky] Gökyüzü
    [ai-subject] Yapay zeka konu
   *[ai-sky] Yapay zeka gökyüzü
}

# Statuses of the layers, areas, people, and nodes. Counts are numeric
# arguments with plurals or stable select keys; names are raw values.
# { $count } is the numeric number of deleted layers.
develop-status-layers-deleted = { $count ->
    [one] { $count } katman
   *[other] { $count } katman
} silindi
# { $count } is the numeric number of duplicated layers.
develop-status-layers-duplicated = { $count ->
    [one] { $count } katman
   *[other] { $count } katman
} çoğaltıldı
# { $count } is the numeric number of grouped layers.
develop-status-layers-grouped = { $count ->
    [one] { $count } katman
   *[other] { $count } katman
} gruplandı
develop-status-group-dissolved = Grup çözüldü
# { $name } is the raw name of the added layer.
develop-status-layer-added = Katman eklendi: { $name }
develop-status-looking-for-subject = Konu aranıyor…
develop-status-subject-selected = Konu seçildi. Daha fazla kutu veya fırçayla iyileştirin
develop-status-looking-for-sky = Gökyüzü aranıyor…
develop-status-sky-selected = Gökyüzü seçildi. Fırçayla iyileştirin
# Also the label while the people mask searches in the people tool.
develop-status-looking-for-people = Kişiler aranıyor…
# { $found-kind } is a stable select key ("none"/"one"/"many"); { $count } is
# the numeric number of faces and is used only by the many branch.
develop-status-faces-found = { $found-kind ->
    [none] Yüz bulunamadı
    [one] Bir yüz bulundu
   *[many] { $count } yüz bulundu
}
develop-status-no-face-found = Yüz bulunamadı. Doğru şeylerin seçili olup olmadığını kontrol edin
# { $name } is the raw stored name of the selected parts.
develop-status-parts-selected = Seçilen: { $name }. Sağda daha fazla bölüm seçin
# { $moved-kind } is a stable select key ("exchanged"/"moved").
develop-status-mask-moved = { $moved-kind ->
    [exchanged] İki katmanın maskeleri değiştirildi
   *[moved] Maske diğer katmana taşındı
}

# Errors of the layers, areas, people, and nodes. Structured service and task
# errors map at the app boundary; unmapped diagnostics stay raw technical
# details after the colon, byte-identical to the old contexts.
develop-error-layers-delete = Katmanlar silinemedi: { $technical-details }
develop-error-layers-duplicate = Katmanlar çoğaltılamadı: { $technical-details }
develop-error-layers-toggle = Katman görünürlüğü değiştirilemedi: { $technical-details }
develop-error-layers-group = Katmanlar gruplanamadı: { $technical-details }
develop-error-layers-ungroup = Grup çözülemedi: { $technical-details }
# Shared by the layers panel and the node view.
develop-error-layer-toggle = Katman görünürlüğü değiştirilemedi: { $technical-details }
# Shared by the layers panel and the node view.
develop-error-layer-move = Katman taşınamadı: { $technical-details }
develop-error-layer-color-tag = Renk etiketi ayarlanamadı: { $technical-details }
develop-error-layer-thumbnail = Katman küçük resmi oluşturulamadı: { $technical-details }
develop-error-layer-rename = Katman yeniden adlandırılamadı: { $technical-details }
develop-error-layer-opacity = Opaklık ayarlanamadı: { $technical-details }
develop-error-layer-blend-mode = Harmanlama kipi ayarlanamadı: { $technical-details }
develop-error-layer-adjustments = Ayarlar değiştirilemedi: { $technical-details }
develop-error-mask-combine = Birleştirme kipi ayarlanamadı: { $technical-details }
develop-error-mask-remove = Maske kaldırılamadı: { $technical-details }
develop-error-mask-feather = Tüy ayarlanamadı: { $technical-details }
develop-error-mask-edge-smoothness = Kenar pürüzsüzlüğü ayarlanamadı: { $technical-details }
develop-error-mask-density = Yoğunluk ayarlanamadı: { $technical-details }
develop-error-mask-invert = Maske ters çevrilemedi: { $technical-details }
# Shared by the layers panel, the area tools, and the people tool.
develop-error-mask-change = Maske değiştirilemedi: { $technical-details }
develop-error-mask-clear-strokes = Vuruşlar temizlenemedi: { $technical-details }
develop-error-mask-add = Maske eklenemedi: { $technical-details }
develop-error-layer-add = Katman eklenemedi: { $technical-details }
develop-error-range-color-pick = Aralık rengi seçilemedi: { $technical-details }
# Shared by the area tools and the people tool.
develop-error-nothing-selected = Hiçbir şey seçilmedi: { $technical-details }
develop-error-nothing-changed = Hiçbir şey değişmedi: { $technical-details }
develop-error-mask-move = Maske taşınamadı: { $technical-details }

# The crop tool. Fixed ratio names are raw numeric readouts in Rust
# ("{long} : {short}"), so only the worded ones are catalog messages.
develop-crop-ratio-label = Oran
develop-crop-ratio-free = Serbest
develop-crop-ratio-original = Özgün
develop-crop-swap = Değiştir
develop-crop-swap-hint = Genişlik ve yüksekliği değiştir
develop-crop-straighten = Doğrult
develop-crop-perspective-vertical = Dikey
develop-crop-perspective-horizontal = Yatay
# The turn buttons keep their icons in the catalog message, so Rust does not
# assemble the icon and the word from fragments.
develop-crop-turn-left = ⟲ Sol
develop-crop-turn-left-hint = 90° saat yönünün tersine döndür
develop-crop-turn-right = ⟳ Sağ
develop-crop-turn-right-hint = 90° saat yönünde döndür
develop-crop-flip = Çevir
develop-crop-flip-hint = Sol ve sağı değiştir
develop-crop-reset = Sıfırla
develop-crop-reset-hint = Tüm fotoğrafı çekildiği gibi göster
# Shared by the crop and the repair tool.
develop-done = Bitti
develop-crop-done-hint = Kırpma aracını kapat (Enter)
develop-crop-straighten-by-lines = Çizgilerle doğrult
# { $upright } is a stable select key ("level"/"vertical"/"full"). The hints
# are complete messages: the previous ", by lines that are found in it" suffix
# is part of each branch, not assembled in Rust.
develop-crop-upright-name = { $upright ->
    [level] Düzey
    [vertical] Dikey
   *[full] Tam
}
develop-crop-upright-hint = { $upright ->
    [level] Yalnızca fotoğrafı, içinde bulunan çizgilere göre döndür
    [vertical] Duvarları ve diğer dikey çizgileri, içinde bulunan çizgilere göre paralel yap
   *[full] Dikey ve yatay çizgileri, içinde bulunan çizgilere göre paralel yap
}
develop-crop-draw-lines = Çizgiler çiz
# The previous Rust line-continuation literal is byte-identical here.
develop-crop-draw-lines-hint = Dikey veya yatay olması gereken kenarlar boyunca çizin. Bir çizgi fotoğrafı döndürür. Aynı türden iki çizgi perspektifi de düzeltir
develop-crop-remove-lines = Çizgileri kaldır
develop-crop-remove-lines-hint = Fotoğraf olduğu gibi kalır
develop-status-crop-line-too-strong = Bu çizgi çok güçlü bir düzeltme gerektirir
develop-status-looking-for-lines = Çizgiler aranıyor…
develop-status-photo-straightened = Fotoğraf doğrultuldu

# The repair tool.
develop-error-repairs-place = Onarımlar yerleştirilemedi: { $technical-details }
develop-error-repair-move = Onarım taşınamadı: { $technical-details }
develop-error-repair-source-move = Kaynak taşınamadı: { $technical-details }
develop-error-nothing-repaired = Hiçbir şey onarılmadı: { $technical-details }
develop-error-repair-delete = Onarım silinemedi: { $technical-details }
develop-status-repair-deleted = Onarım silindi
develop-error-repair-change = Onarım değiştirilemedi: { $technical-details }
# { $number } is the raw 1-based index of the selected repair, { $count } the
# raw total number of repairs.
develop-repair-selected = Onarım { $number } / { $count }
develop-repair-new = Yeni onarımlar
# { $kind } is a stable select key ("heal"/"clone"/"red-eye").
develop-repair-kind-name = { $kind ->
    [heal] İyileştir
    [clone] Kopyala
   *[red-eye] Kırmızı göz
}
develop-repair-kind-hint = { $kind ->
    [heal] Lekenin çevresindeki renk ve parlaklıkla başka bir bölümün yapısını kullan
    [clone] Başka bir bölümü olduğu gibi kopyala
   *[red-eye] Kırmızı göz bebeğini koyulaştır. Dairedeki diğer her şey kalır
}
develop-repair-size = Boyut
develop-repair-softness = Yumuşaklık
develop-repair-other-source = Başka kaynak
develop-repair-other-source-hint = Fotoğrafın başka bir bölümünü kullanın. Beyaz daireyi de sürükleyebilirsiniz
# Combined with its shortcut by shortcut-hint, like the toolbar hints.
develop-repair-delete-hint = Bu onarımı sil
develop-repair-delete-all = Tümünü sil
develop-error-repairs-delete = Onarımlar silinemedi: { $technical-details }
# { $count } is the raw number of deleted repairs. The previous English used
# the plural for every count, also for one; that output stays byte-identical.
develop-status-repairs-deleted = { $count } onarım silindi
develop-repair-note = Onarımlar tüm katmanların ve ayarların altındaki fotoğrafı değiştirir.

# The repair search.
develop-repair-search-dust = Toz
develop-repair-search-sensitivity = Duyarlılık
develop-repair-search-dust-hint = Düz alanlardaki küçük karanlık lekeleri onarır; örneğin gökyüzünde
develop-repair-search-find-dust = Toz bul
develop-repair-search-skin = Cilt
# The previous Rust line-continuation literal is byte-identical here.
develop-repair-search-blemishes-hint = Yüzlerdeki sivilceleri ve küçük lekeleri onarır. Koyu benler kalır. Bir onarımı değiştirmek veya silmek için daireye tıklayın
develop-repair-search-find-blemishes = Lekeleri bul
develop-repair-search-eyes = Gözler
develop-repair-search-red-eyes-hint = Flaş nedeniyle kırmızı olan göz bebeklerini koyulaştırır. Elle düzeltmek için yukarıdan Kırmızı göz seçin ve üzerine tıklayın
develop-repair-search-find-red-eyes = Kırmızı gözleri bul
develop-repair-search-all = Tüm onarımlar
develop-repair-search-copy = Kopyala
develop-repair-search-copy-hint = Aynı toza sahip diğer fotoğraflar için. Birkaç fotoğrafa yapıştırmak için Kitaplık'ta onları seçin ve birine sağ tıklayın
develop-repair-search-paste = Yapıştır
develop-repair-search-paste-hint = Bu fotoğrafta kamera sensörünün aynı yerlerini onar
develop-status-looking-for-dust = Toz aranıyor…
develop-status-looking-for-blemishes = Lekeler aranıyor…
develop-status-looking-for-red-eyes = Kırmızı gözler aranıyor…
develop-status-pasting-repairs = Onarımlar yapıştırılıyor…
develop-status-no-repairs-to-copy = Kopyalanacak bir şey yok. Kırmızı gözler diğer fotoğraflarda başka yerdedir
# { $count } is the raw number of copied repairs.
develop-status-repairs-copied = { $count ->
    [one] { $count } onarım kopyalandı
   *[other] { $count } onarım kopyalandı
}
develop-error-repairs-find = Onarımlar bulunamadı: { $technical-details }
# The search results are complete messages with raw numeric arguments, so a
# cached status renders again in another catalog. { $outside } is the raw
# number of found repairs without a source; the previous English used no noun
# for it, and that stays byte-identical.
develop-status-no-red-eyes-found = Kırmızı göz bulunamadı
develop-status-no-red-eyes-found-with-outside = Kırmızı göz bulunamadı. { $outside } bu fotoğrafa uymadı
develop-status-nothing-new-to-repair = Onarılacak yeni bir şey yok
develop-status-nothing-new-to-repair-with-outside = Onarılacak yeni bir şey yok. { $outside } bu fotoğrafa uymadı
develop-status-repairs-added = { $count ->
    [one] { $count } onarım eklendi
   *[other] { $count } onarım eklendi
}
develop-status-repairs-added-with-outside = { $count ->
    [one] { $count } onarım eklendi. { $outside } bu fotoğrafa uymadı
   *[other] { $count } onarım eklendi. { $outside } bu fotoğrafa uymadı
}
# { $count } is the raw number of photos to repair.
develop-status-repairing-photos = { $count ->
    [one] { $count } fotoğraf onarılıyor…
   *[other] { $count } fotoğraf onarılıyor…
}
# Shared by pasting into the open photo and into library photos.
develop-error-repairs-paste = Onarımlar yapıştırılamadı: { $technical-details }
# The copy report for library photos. { $changed } is the raw number of
# changed photos, { $outside } of repairs without a source, { $failed } of
# failed photos. Each combination is a complete message; the previous English
# assembled them from fragments.
develop-status-repairs-pasted = { $changed ->
    [one] { $changed } fotoğraf
   *[other] { $changed } fotoğraf
} onarıldı
develop-status-repairs-pasted-with-outside = { $changed ->
    [one] { $changed } fotoğraf
   *[other] { $changed } fotoğraf
} onarıldı. { $outside ->
    [one] { $outside } onarım
   *[other] { $outside } onarım
} uymadı
develop-status-repairs-pasted-with-failed = { $changed ->
    [one] { $changed } fotoğraf
   *[other] { $changed } fotoğraf
} onarıldı. { $failed ->
    [one] { $failed } fotoğraf
   *[other] { $failed } fotoğraf
} başarısız
develop-status-repairs-pasted-with-outside-and-failed = { $changed ->
    [one] { $changed } fotoğraf
   *[other] { $changed } fotoğraf
} onarıldı. { $outside ->
    [one] { $outside } onarım
   *[other] { $outside } onarım
} uymadı. { $failed ->
    [one] { $failed } fotoğraf
   *[other] { $failed } fotoğraf
} başarısız

# The canvas and its zoom. { $kind } is a stable select key ("fit"/"scale");
# { $percent } is the raw numeric readout, formatted in Rust ("{:.0}") so it
# stays byte-identical; the catalog supplies the wording around it.
develop-canvas-zoom = { $kind ->
    [fit] Sığdır %{ $percent }
   *[scale] %{ $percent }
}
develop-canvas-zoom-in-hint = Yakınlaştır (kaydırma tekerleği)
develop-canvas-fit-hint = Pencereye sığdır (fotoğrafa çift tıklayın)
develop-canvas-zoom-out-hint = Uzaklaştır (kaydırma tekerleği)
# The empty canvas reuses develop-no-photo-open for its label.
develop-canvas-choose-in-library = Kitaplıktan birini seçin

# The focus mode. { $name } is the raw stored filename of the shown photo.
# The separator and wording come from the catalog, not from Rust fragments.
develop-focus-opening = { $name }  ·  Açılıyor…
# { $zoom } is the complete zoom message, formatted as a named argument.
develop-focus-zoom = { $name }  ·  { $zoom }
develop-focus-before = Önce
develop-focus-before-hint = Fotoğrafı düzenlemesiz göster
develop-focus-compare-hint = Sol düzenlenmemiş, sağ düzenlenmiş
# Combined with its shortcut by shortcut-hint, like the toolbar hints.
develop-focus-show-panels = Panelleri yeniden göster
# { $hint } is the complete shortcut hint, formatted as a named argument; the
# previous Rust concatenation appended " or Esc" to it.
develop-focus-exit = Çıkış
develop-focus-exit-hint = { $hint } veya Esc

# The focus points.
develop-focus-points-name = Odak noktaları
develop-focus-points-hint = Kameranın nereye odaklandığını göster
develop-focus-points-unavailable = Kamera bu fotoğrafta odak noktası kaydetmedi

# The camera JPEG.
develop-camera-jpeg-name = Kamera JPEG'i
develop-camera-jpeg-hint = Kameranın oluşturduğu JPEG'i düzenlemeleriniz olmadan göster
develop-camera-jpeg-opening = JPEG açılıyor…
develop-error-camera-jpeg-cannot-show = JPEG gösterilemiyor: { $technical-details }
develop-error-camera-jpeg-show = JPEG gösterilemedi: { $technical-details }

# The loupe. The "100%" corner label is a pure numeric readout and stays raw.
develop-loupe-hint = Başka bir bölümü görmek için sürükleyin veya fotoğrafa tıklayın
develop-error-loupe-update = %100 görünümü güncellenemedi: { $technical-details }

# The filmstrip. All counts and dimensions are raw numbers.
develop-filmstrip-empty = Kitaplık fotoğraf göstermiyor
# { $position } is the raw 1-based position, { $count } the raw number of photos.
develop-filmstrip-position = { $position } / { $count }
# { $name } is the raw filename, { $variant } the raw copy number.
develop-filmstrip-variant = { $name }, kopya { $variant }
# { $cropped } is a stable select key ("cropped"/"neutral"); { $width } and
# { $height } are the raw pixel dimensions.
develop-filmstrip-size = { $cropped ->
    [cropped] { $width } × { $height }, kırpılmış
   *[neutral] { $width } × { $height }
}

# The Develop tool bar. { $tool } is a stable select key of the button name.
# Names with their own messages reuse them: People (develop-people-name),
# Before (develop-focus-before), Compare (library-compare), Undo and Redo
# (library-undo, library-redo).
develop-tool-name = { $tool ->
    [cursor] İmleç
    [repair] Onarım
    [gray] Gri
    [brush] Fırça
    [linear] Doğrusal
    [radial] Radyal
    [brightness] Parlaklık
    [color] Renk
    [wheel] Tekerlek
    [subject] Konu
    [dodge] Açma
    [sky] Gökyüzü
   *[filmstrip] Film şeridi
}
# Plain help messages, combined with their shortcut by shortcut-hint.
develop-tool-cursor-help = Katmanları seçin ve maske tutamaçlarını sürükleyin
develop-tool-repair-help = Tozu, lekeleri ve ince çizgileri kaldır
develop-tool-grey-help = Beyaz dengesini ayarlamak için nötr gri olması gereken bir şeye tıklayın
develop-tool-dodge-help = Açma ve yakma: fotoğrafın bölümlerini yavaş yavaş aydınlatın veya karartın
develop-tool-compare-hint = Bölünmüş görünüm: sol düzenlenmemiş, sağ düzenlenmiş. Ayırıcıyı sürükleyin
develop-tool-filmstrip-hint = Kitaplığın fotoğraflarını altta göster
develop-tool-export-hint = Açık fotoğrafı dışa aktarma kuyruğuna ekle
develop-tool-export-name = Dışa aktar
develop-tool-mask-name = Maske
develop-tool-people-select-label = Seç
# Help messages with the mask suffix. { $command } is the raw formatted COMMAND
# modifier; { $shortcut } is the raw formatted key of the action. The bound and
# unbound variants are separate complete messages, so no prelocalized fragment
# is passed into another sentence. The line break after the first line is part
# of the message, byte-identical to the previous Rust "\n".
develop-tool-brush-help = Bir katmanın değiştirdiği alanı boyayın ({ $shortcut }).
    Seçili katmanın maskesine ekler. Arka plan seçiliyse bir katman oluşturur ({ $command }+Z onu kaldırır).
develop-tool-brush-help-no-shortcut = Bir katmanın değiştirdiği alanı boyayın.
    Seçili katmanın maskesine ekler. Arka plan seçiliyse bir katman oluşturur ({ $command }+Z onu kaldırır).
develop-tool-linear-help = Fotoğrafta bir yandan diğerine gradyan için sürükleyin.
    Seçili katmanın maskesine ekler. Arka plan seçiliyse bir katman oluşturur ({ $command }+Z onu kaldırır).
develop-tool-radial-help = Fotoğrafta yuvarlak bir gradyan için sürükleyin.
    Seçili katmanın maskesine ekler. Arka plan seçiliyse bir katman oluşturur ({ $command }+Z onu kaldırır).
develop-tool-brightness-help = O parlaklıktaki her şeyi seçmek için fotoğrafa tıklayın.
    Seçili katmanın maskesine ekler. Arka plan seçiliyse bir katman oluşturur ({ $command }+Z onu kaldırır).
develop-tool-color-help = O renkteki her şeyi seçmek için fotoğrafa tıklayın.
    Seçili katmanın maskesine ekler. Arka plan seçiliyse bir katman oluşturur ({ $command }+Z onu kaldırır).
develop-tool-wheel-help = Renk tekerleğinde bir renk aralığı seçin.
    Seçili katmanın maskesine ekler. Arka plan seçiliyse bir katman oluşturur ({ $command }+Z onu kaldırır).
develop-tool-subject-help = Seçmek için bir şeyin etrafına kutu çizin.
    Seçili katmanın maskesine ekler. Arka plan seçiliyse bir katman oluşturur ({ $command }+Z onu kaldırır).
develop-tool-sky-help = Yansımaları olmadan gökyüzünü seçin.
    Seçili katmanın maskesine ekler. Arka plan seçiliyse bir katman oluşturur ({ $command }+Z onu kaldırır).
develop-tool-people-help = Kişileri rötuşlayın veya saçlarını, ciltlerini, gözlerini ya da diğer bölümlerini seçin.
    Seçmek, seçili katmanın maskesine ekler. Arka plan seçiliyse bir katman oluşturur ({ $command }+Z onu kaldırır).
develop-tool-mask-help = Seçili katmanın maskesini kırmızı boyayın ({ $shortcut }).
    Hiç değişikliği olmayan katmanlar her zaman gösterir.
develop-tool-mask-help-no-shortcut = Seçili katmanın maskesini kırmızı boyayın.
    Hiç değişikliği olmayan katmanlar her zaman gösterir.

# Print module. Product names, printer names, paper and photo size names,
# units, and symbolic glyphs are not translated.
print-no-photos = Yazdırmak için Kitaplık'ta fotoğraflar seçin veya Geliştir'de birini açın.
print-photos-not-loaded = Seçili fotoğraflar yüklenemedi.
print-photos-to-print = Yazdırılacak fotoğraflar:
print-photo-number = Fotoğraf { $number }
print-save-as-pdf = PDF olarak kaydet…
print-print = Yazdır
print-presets-title = Hazır ayarlar
print-my-presets = Hazır ayarlarım
print-save-as-preset = Hazır ayar olarak kaydet…
print-save-as-preset-hint = Yeniden kullanmak için geçerli ayarları kaydet
# { $name } is the raw preset name.
status-print-preset-deleted = Yazdırma hazır ayarı “{ $name }” silindi
error-print-presets-save = Hazır ayarlar kaydedilemedi: { $technical-details }
status-print-preset-saved = Yazdırma hazır ayarı “{ $name }” kaydedildi
print-preset-new-name = “{ $name }” için yeni ad
print-preset-name-label = Hazır ayarın adı
print-preset-name-taken = Başka bir hazır ayar bu ada sahip
status-print-preset-renamed = Yazdırma hazır ayarı “{ $name }” olarak yeniden adlandırıldı
print-printer = Yazıcı
print-no-printers = Yazıcı bulunamadı. Bunun yerine PDF olarak kaydedin.
print-choose-printer = Yazıcı seçin
print-printer-default = { $name } (varsayılan)
print-copies = Kopya:
print-layout = Düzen
print-template = Şablon
print-layout-template = { $template ->
    [single-image] Tek Resim
    [contact-sheet] Kontak Baskı
   *[picture-package] Resim Paketi
}
print-rotate-to-fit = Sığdırmak için döndür
print-alignment = Hizalama
print-alignment-value = { $alignment ->
   *[center] Orta
    [top-left] Sol üst
}
# Widget prefixes keep their trailing space inside a string literal.
print-rows-prefix = { "Satır: " }
print-columns-prefix = { "Sütun: " }
print-spacing-prefix = { "Aralık: " }
print-cells = Hücreler:
print-cell-size = { $width }×{ $height } mm
print-add-cell = + Hücre ekle
print-page = Sayfa
print-paper = Kağıt
print-paper-custom = Özel
print-orientation = Yönlendirme
print-orientation-value = { $orientation ->
   *[portrait] Dikey
    [landscape] Yatay
}
print-margins = Kenar boşlukları (mm):
print-margin-side = { $side ->
    [top] { "T " }
    [right] { "R " }
    [bottom] { "B " }
   *[left] { "L " }
}
print-output = Çıktı
print-dpi-prefix = { "DPI: " }
print-sharpening = Keskinleştirme
print-sharpening-value = { $preset ->
    [none] Yok
    [print-glossy] Parlak baskı
    [print-matte] Mat baskı
   *[screen] Ekran
}
print-sharpening-amount = Miktar
print-nothing-to-preview = Önizlenecek bir şey yok.
print-page-of = Sayfa { $current } / { $total }
print-guides = Kılavuzlar
print-choose-printer-first = Önce bir yazıcı seçin.
print-printer-gone = Yazıcı gitti. Başka birini seçin.
print-file-filter-pdf = PDF
print-preset-changed-label = { "* " }{ $name }
print-preset-update = Geçerli ayarlarla güncelle
print-preset-rename-menu = Yeniden adlandır…
print-preset-changed-hint = O zamandan beri ayarlar değişti. Hazır ayarı yeniden kullanmak için tıklayın.
print-preset-apply-hint = Bu hazır ayarı uygulamak için tıklayın

# Export module. Format and color space names, paths, and units are not translated.
export-format-dng = DNG (özgünü kopyala)
export-format-unknown = Bilinmiyor
export-overwrite-policy = { $policy ->
   *[ask] Sor
    [rename] Yeniden adlandır
    [skip] Atla
    [overwrite] Üzerine yaz
}
export-status-wait-finished = Geçerli dışa aktarma bitene kadar bekleyin veya durdurun
export-status-dropped = { $count ->
    [one] { $count } önceki fotoğraf, henüz dosyası olmadan: artık kuyrukta değil
   *[other] { $count } önceki fotoğraf, henüz dosyası olmadan: artık kuyrukta değil
}
export-status-preset-missing = Projenin “{ $name }” dışa aktarma hazır ayarı artık yok
# { $filename } is raw. { $copy-kind } is zero or nonzero and gates the raw
# { $copy } variant number. { $project-kind } is same or different.
export-status-queued = { $filename }{ $copy-kind ->
    [zero] { "" }
   *[nonzero] , kopya { $copy }
} dışa aktarma kuyruğuna eklendi: { $count ->
    [one] { $count } fotoğraf
   *[other] { $count } fotoğraf
}{ $project-kind ->
    [same] { "" }
    [folder] . İlk fotoğrafın projesi klasörü ve filigranı belirler
   *[different] . İlk fotoğrafın projesi filigranı belirler
}
export-status-queued-already = { $filename }{ $copy-kind ->
    [zero] { "" }
   *[nonzero] , kopya { $copy }
} zaten dışa aktarma kuyruğunda
export-status-left-over = { $count ->
    [one] { $count } fotoğraf son dışa aktarmadan kaldı. Diğerlerini dışa aktarmak için kuyruğu temizleyin
   *[other] { $count } fotoğraf son dışa aktarmadan kaldı. Diğerlerini dışa aktarmak için kuyruğu temizleyin
}
export-queue-header = { $count ->
    [one] { $count } fotoğraf kuyrukta
   *[other] { $count } fotoğraf kuyrukta
}
export-queue-clear = Temizle
export-queue-empty = Kuyrukta fotoğraf yok. Geliştir'de veya Kitaplık'ta Dışa Aktar seçin.
export-queue-remove-hint = Kuyruktan kaldır. Fotoğraf kitaplıkta kalır
export-queue-photo-label-copy = { $filename }, kopya { $number }
export-action-publish = Yayımla…
export-action-export-and-publish = Dışa aktar ve yayımla…
export-action-publish-hint = Önce galeriyi ve ziyaretçilerin ne yapabileceğini sorar
export-action-not-ready-hint = Önce fotoğrafları kuyruğa alın ve nereye kaydedileceğini seçin
export-action-export = Dışa aktar
export-action-export-hint = Kuyruktaki fotoğrafları dışa aktar
export-camera-jpeg = RAW+JPEG çiftlerinin kamera JPEG'i
export-camera-jpeg-publish-hint = Kameranın oluşturduğu JPEG'i düzenlemeleriniz olmadan yayımlar
export-camera-jpeg-hint = Kameranın oluşturduğu JPEG'i düzenlemeleriniz olmadan, ancak aşağıdaki tüm ayarlarla dışa aktarır. Diğer fotoğraflar her zamanki gibi dışa aktarılır.
export-camera-jpeg-disabled-hint = Özgünün kopyaları her zaman RAW dosyasıdır
export-watermark = Filigran
export-file = Dosya
export-format = Biçim
export-quality = Kalite
export-lossless = Kayıpsız
export-lossless-hint = Her pikseli olduğu gibi korur. Dosyalar çok daha büyüktür
export-bit-depth = Bit derinliği
export-bit-depth-value = { $depth ->
    [bits-8] 8 bit
   *[bits-16] 16 bit
}
export-hdr-color-space-hint = Renk uzayı: Rec. 2020, 10 bit
export-hdr-jpeg-hint = Dosya ayrıca olağan fotoğrafı da içerir, bu nedenle her yerde doğru görünür. HDR'li uygulamalar ve ekranlar daha parlak vurguları gösterir (Ultra HDR, ISO 21496-1).
export-hdr-avif-hint = Dosya yalnızca daha parlak fotoğrafı içerir (HDR10). HDR'siz uygulamalar onu çok karanlık veya çok parlak gösterebilir. JPEG dosyaları her yerde doğru görünür.
export-hdr = HDR: beyazdan daha parlak vurgular
export-hdr-disabled-hint = Önce kendi profiliniz yerine bir renk uzayı seçin
export-color-space = Renk uzayı
export-profile = Profil…
export-profile-hint = RGB veya CMYK için bir ICC dosyası kullanın; örneğin baskı laboratuvarınızın.
export-intent = Amaç
export-intent-hint = Basılamayan renklere ne olduğu. Algısal, onlara yer açmak için tüm renkleri sıkıştırır; göreli kolorimetrik yalnızca onları keser. Tabloları olmayan profiller her zaman ikincisini yapar.
export-status-cmyk-profile = Bu profil CMYK içindir. JPEG ve TIFF dosyalarıyla çalışır
error-export-profile = Profil kullanılamıyor: { $technical-details }
export-size = Boyut
export-resize = Yeniden boyutlandır
export-enlarge-hint = Seçilen boyuttan küçük fotoğraflar, bu bilgisayardaki bir ağdan yeni ayrıntılar kazanır; genişliğin dört katına kadar. Grafik kartıyla her fotoğraf için saniyeler, grafik kartsız dakikalar sürer
export-enlarge-no-size = Fotoğrafları büyütmek için bir boyut seçin
export-sharpen-for = Şunun için keskinleştir:
export-sharpen-preset = { $preset ->
    [off] Kapalı
    [screen] Ekran
    [print-glossy] Parlak baskı
   *[print-matte] Mat baskı
}
export-amount = Miktar
export-metadata = Meta veri
export-metadata-copy-hint = Özgünün bir kopyası özel alanlar ve konum dahil tüm meta verisini korur. Dışa aktarma meta veri seçimleri uygulanmaz.
error-export-metadata-fields = Özel meta veri alanları listelenemedi: { $technical-details }
export-metadata-include = Dahil et
export-metadata-choice = { $choice ->
   *[all] Tümü
    [none] Hiçbiri
    [custom] Özel
}
export-metadata-camera = Kamera, pozlama ve tarih
export-metadata-location = Konum (GPS)
export-metadata-description = Başlık ve açıklama
export-metadata-comments = Yorumlar
export-metadata-copyright = Telif hakkı ve oluşturan
export-metadata-keywords = Anahtar sözcükler
export-metadata-rating = Derecelendirme ve renk etiketi
export-metadata-edits = Lumenark düzenlemeleri
export-metadata-edits-hint = Diğerleri fotoğrafı nasıl düzenlediğinizi görebilir
export-metadata-custom-fields = Özel meta veri alanları
export-metadata-no-custom-fields = Henüz özel alan yok. Ayarlar'da Meta Veri sayfasından ekleyebilirsiniz.
export-metadata-select-all = Tümünü seç
export-metadata-select-none = Hiçbirini seçme
export-watermark-copy-hint = Özgünün bir kopyasında filigran olmaz.
export-watermark-project-hint = Bu fotoğrafların projesinin kendi filigranı var; onun yerine o kullanılır.
export-save-to = Şuraya kaydet:
export-destination = { $destination ->
    [folder] Tek klasör
    [library-folders] Kitaplık'taki gibi klasörler
   *[originals] Özgünlerin yanına
}
export-destination-library-folders-hint = Her fotoğraf, seçilen klasörün içinde sanal klasörü gibi bir klasöre gider. Birkaç sanal klasördeki bir fotoğraf bir kez dışa aktarılır.
export-destination-originals-hint = Her fotoğraf özgününün klasörüne gider. Oradaki dosyalar asla değiştirilmez.
export-if-file-exists = Dosya varsa
export-folder = Klasör
export-choose-folder = Seç…
export-no-folder-chosen = Klasör seçilmedi
export-only-for-project = Yalnızca bu fotoğraflar için; çünkü projelerinin diskte kendi klasörü var.
# { $kind } is full, long-edge, width, height, or percent. { $pixels } and
# { $percent } are raw numbers; the unused one is 0.
export-resize-label = { $kind ->
    [full] Tam çözünürlük
    [long-edge] Uzun kenar { $pixels } px
    [width] Genişlik { $pixels } px
    [height] Yükseklik { $pixels } px
   *[percent] Boyutun %{ $percent } kadarı
}
export-own-size-long-edge = Uzun kenar…
export-own-size-width = Genişlik…
export-own-size-height = Yükseklik…
export-own-size-percent = Yüzde…
export-resize-drag-hint-enlarged = Sayı girmek için tıklayın veya sürükleyin. Küçük fotoğraflar yapay zeka ile büyütülür
export-resize-drag-hint-not-enlarged = Sayı girmek için tıklayın veya sürükleyin. Küçük fotoğraflar büyütülmez

# Export run: photo states, progress, summaries, and errors. Paths and stored
# failure reasons are raw data and are not translated.
export-state-waiting = Bekliyor
export-state-not-exported = Dışa aktarılmadı
export-state-stopped-hint = Dışa aktarma durduruldu
export-state-exporting = Dışa aktarılıyor…
export-state-exported = Dışa aktarıldı
export-state-skipped-hint = Dosya var: { $path }
export-state-skipped = Atlandı
export-state-failed = Başarısız
export-status-exported-file = Dışa aktarıldı: { $path }
export-status-skipped-file = Dışa aktarılmadı, dosya var: { $path }
# { $start } is stopped or finished. Each *-kind is zero or nonzero and gates
# its raw count argument.
export-status-summary = { $start ->
    [stopped] Dışa aktarma durduruldu
   *[finished] Dışa aktarma bitti
}: { $written } dışa aktarıldı{ $skipped-kind ->
    [zero] { "" }
   *[nonzero] , { $skipped } atlandı
}{ $failed-kind ->
    [zero] { "" }
   *[nonzero] , { $failed } başarısız
}{ $remaining-kind ->
    [zero] { "" }
   *[nonzero] , { $remaining } dışa aktarılmadı
}
export-progress-photos = { $done } / { $total }
export-progress-enlarging = { $done } / { $total }, büyütülüyor %{ $percent }
error-export-failed = Dışa aktarma başarısız: { $technical-details }
error-export-folder-missing = Dışa aktarma başarısız: { $path } klasörü bulunamadı. Sürücüsünü bağlayın veya başka birini seçin
export-status-exporting = { $count ->
    [one] { $count } fotoğraf dışa aktarılıyor…
   *[other] { $count } fotoğraf dışa aktarılıyor…
}
export-stopping = Durduruluyor…
export-stop = Dışa aktarmayı durdur
export-show = Göster
export-continue = Dışa aktarmaya devam et
export-continue-hint = Kalanları aynı ayar ve adlarla dışa aktar
export-left-to-export = { $count ->
    [one] { $count } fotoğraf dışa aktarılmayı bekliyor
   *[other] { $count } fotoğraf dışa aktarılmayı bekliyor
}
error-export-queue-save = Dışa aktarma kuyruğu saklanamadı: { $technical-details }
export-stopping-after-current = Geçerli fotoğraftan sonra durduruluyor…
export-cancel-hint = Geçerli fotoğraftan sonra veya büyütülürken durdur. Zaten dışa aktarılan dosyalar kalır
export-retry-failed = { $count } başarısızı yeniden dene
export-retry-remaining = Kalan { $count } tanesini dışa aktar
export-retry-hint = Bitmiş fotoğrafları hariç tutar. Yukarıdaki ayarları kullanır

# Export presets. Preset names, watermark text, and folder paths are raw data.
export-preset-summary-camera-jpeg = RAW+JPEG çiftlerinin JPEG'i
export-preset-summary-enlarges = Küçük fotoğraflar yapay zeka ile büyütülür
export-preset-summary-watermark = Filigran: { $text }
export-preset-summary-destination = { $destination ->
    [folder] Şuraya kaydet: Tek klasör
    [library-folders] Şuraya kaydet: Kitaplık'taki gibi klasörler
   *[originals] Şuraya kaydet: Özgünlerin yanına
}
export-preset-summary-folder = Klasör: { $folder }
# Service-owned built-in Export presets use stable owner-side kinds. The raw
# persisted names and descriptions are not these display messages.
export-builtin-preset-name = { $preset ->
    [original] Özgün
    [instagram] Instagram
    [web] Web
    [web-webp] Web (WebP)
    [print] Yazdır
    [print-jpeg] Yazdır (JPEG)
    [email] E-posta
   *[dng-archive] DNG (Arşiv)
}
export-builtin-preset-description = { $preset ->
    [original] Tam çözünürlük, en az sıkıştırma
    [instagram] Sosyal medya için optimize edilmiş 1080 piksel JPEG
    [web] Web galerileri için 2048 piksel JPEG
    [web-webp] Modern tarayıcılar için 2048 piksel WebP
    [print] Adobe RGB'de tam çözünürlüklü 16 bit TIFF
    [print-jpeg] Adobe RGB'de tam çözünürlüklü JPEG q95
    [email] Paylaşım için 1024 piksel JPEG
   *[dng-archive] Özgün RAW dosyasını DNG olarak kopyala
}
export-presets-title = Hazır ayarlar
export-my-presets = Hazır ayarlarım
export-no-presets = Henüz yok. Sağdaki ayarları seçin ve kaydedin.
export-save-as-preset = Hazır ayar olarak kaydet…
export-save-as-preset-hint = Yeniden kullanmak için sağdaki ayarları kaydet
status-export-preset-deleted = Dışa aktarma hazır ayarı “{ $name }” silindi
error-export-presets-save = Hazır ayarlar kaydedilemedi: { $technical-details }
status-export-preset-saved = Dışa aktarma hazır ayarı “{ $name }” kaydedildi
export-preset-new-name = “{ $name }” için yeni ad
export-preset-name-label = Hazır ayarın adı
export-preset-destination-hover = { $destination ->
    [folder] Tek klasör
    [library-folders] Kitaplık'taki gibi klasörler
   *[originals] Özgünlerin yanına
}: { $folder }
export-preset-include-destination = Nereye kaydedileceğini dahil et
export-preset-name-taken = Başka bir hazır ayar bu ada sahip
status-export-preset-renamed = Dışa aktarma hazır ayarı “{ $name }” olarak yeniden adlandırıldı
error-export-preset-rename = Hazır ayar yeniden adlandırılamadı: { $technical-details }
export-preset-update = Geçerli ayarlarla güncelle
export-preset-rename-menu = Yeniden adlandır…
export-preset-changed-label = { "* " }{ $name }
export-preset-changed-hint = O zamandan beri ayarlar değişti. Hazır ayarı yeniden kullanmak için tıklayın.

# Galleries and publishing. Gallery names, Hub addresses, links, dates, and
# watermark text are raw data and are not translated.
gallery-link-end = { $end ->
    [week] 7 gün içinde
    [month] 30 gün içinde
    [three-months] 90 gün içinde
    [year] Bir yıl içinde
   *[date] Belirli bir tarihte
}
gallery-visitors-may = Ziyaretçiler şunları yapabilir:
gallery-rights = { $rights ->
   *[view] Görüntüle
    [comment] Yorum yap
    [comment-and-rate] Yorum yap ve derecelendir
}
gallery-rights-view-hint = Fotoğrafları görür. Kimse düzenleyemez.
gallery-rights-comment-hint = Fotoğrafları görür ve yorum yazar. Kimse düzenleyemez.
gallery-rights-comment-and-rate-hint = Fotoğrafları görür, yorum yazar, yıldız ve renk işaretleri verir. Kimse düzenleyemez.
gallery-bring-back = Lumenark'a geri getir
gallery-bring-back-comments = Yorumlar
gallery-bring-back-comments-disabled = Ziyaretçiler yorum yapamaz
gallery-bring-back-ratings = Yıldızlar ve renkler
gallery-bring-back-ratings-disabled = Ziyaretçiler derecelendiremez
gallery-link-ends = Bağlantı sona erer
# The order of year, month, and day must stay.
gallery-date-hint = YYYY-MM-DD
gallery-date-invalid = Gelecekte bir gün girin; örneğin 2027-01-31
gallery-publish-heading = { $count ->
    [one] { $count } fotoğrafı yayımla
   *[other] { $count } fotoğrafı yayımla
}
gallery-watermark-value = “{ $text }”
gallery-watermark-none = Yok. Ziyaretçiler resimleri filigransız indirebilir
gallery-publish = Yayımla
gallery-publish-disabled-hint = Önce bir ad ve bağlantının sonu girin
gallery-section = Galeri
gallery-new-gallery = Yeni galeri
gallery-name = Ad
gallery-name-hint = Ziyaretçiler görür
gallery-send-with = Fotoğraflarla birlikte gönder
gallery-send-with-hint = Geri kalan her şey bu bilgisayarda kalır. Bu daha sonra değiştirilemez.
gallery-metadata-title = Başlık
gallery-metadata-caption = Açıklama
gallery-metadata-capture-time = Çekim zamanı
gallery-metadata-camera = Kamera ve pozlama
gallery-metadata-copyright = Oluşturan ve telif hakkı
gallery-metadata-copyright-hint = Resimlerin içinde. Galeri onu göstermez
gallery-metadata-location = Konum
gallery-metadata-location-hint = Ziyaretçiler fotoğrafların nerede çekildiğini görebilir
# { $rights } is a stable key: view, comment, or comment-and-rate. { $end } is
# the raw formatted end date.
gallery-existing-terms = Ziyaretçiler şunları yapabilir: { $rights ->
    [view] Görüntüle
    [comment] Yorum yap
   *[comment-and-rate] Yorum yap ve derecelendir
}. Bağlantı { $end } tarihinde sona erer.
gallery-existing-location-shown = Bu galeri fotoğraflarının konumunu gösterir.
gallery-existing-location-not-shown = Bu galeri fotoğraflarının konumunu göstermez.
gallery-existing-photos-hint = Bu galeride zaten bulunan fotoğraflar yeni resimlerini alır ve yorumları korur. Başlıklar ve diğer meta veri yayımlanmış halleriyle kalır.
gallery-estimate-now = Fotoğraflar gönderilirken çalışmaya devam edebilirsiniz.
gallery-estimate-minutes = { $minutes ->
    [one] Hub'ın olağan istek sınırı varsa bu yaklaşık bir dakika sürer. Çalışmaya devam edebilir ve Lumenark'ı kapatabilirsiniz. Bir sonraki başlangıçta devam eder.
   *[other] Hub'ın olağan istek sınırı varsa bu yaklaşık { $minutes } dakika sürer. Çalışmaya devam edebilir ve Lumenark'ı kapatabilirsiniz. Bir sonraki başlangıçta devam eder.
}
gallery-export-to = Şuraya dışa aktar:
gallery-export-to-choice = { $choice ->
   *[files] Dosyalar
    [gallery] Galeri
    [both] İkisi de
}
gallery-show-galleries = Galerileri göster
gallery-pictures = Galeri resimleri
gallery-colors-hint = Renkler sRGB'dir. Özgünler asla bir galeriye gönderilmez.
gallery-status-watermark-location = Filigran sağdaki Dışa Aktar modülündedir
error-gallery-edits-save = Düzenlemeler kaydedilemediği için fotoğraflar yayımlanmadı: { $technical-details }
gallery-status-connect-hub = Önce bir Lumenark Hub'a bağlanın
error-gallery-publish = Fotoğraflar yayımlanmadı: { $technical-details }
status-gallery-added = { $count ->
    [one] { $count } fotoğraf
   *[other] { $count } fotoğraf
} “{ $name }” galerisine eklendi

# Gallery window. Dates and server addresses are raw data.
gallery-state-publishing = { $count ->
    [one] Yayımlanıyor, { $count } fotoğraf kaldı
   *[other] Yayımlanıyor, { $count } fotoğraf kaldı
}
gallery-state-not-finished = Bitmedi
gallery-state-ended = Bağlantı sona erdirildi
gallery-state-link-ended-on = Bağlantı { $end } tarihinde sona erdi
gallery-state-link-works-until = Bağlantı { $end } tarihine kadar çalışır
# { $photos } and { $feedback } are raw counts. { $rights } is a stable key:
# view, comment, or comment-and-rate. { $feedback-kind } is zero or nonzero.
gallery-row-summary = { $photos ->
    [one] { $photos } fotoğraf
   *[other] { $photos } fotoğraf
} · Ziyaretçiler şunları yapabilir: { $rights ->
    [view] Görüntüle
    [comment] Yorum yap
   *[comment-and-rate] Yorum yap ve derecelendir
}{ $feedback-kind ->
    [zero] { "" }
   *[nonzero] { " · " }{ $feedback ->
        [one] Bir yorum veya derecelendirme
       *[other] { $feedback } yorum ve derecelendirme
    }
}
gallery-copy-link = Bağlantıyı kopyala
gallery-open = Aç
gallery-stop-publishing = Yayımlamayı durdur
gallery-continue = Devam et
gallery-change-terms = Değiştir…
gallery-change-terms-hint = Ziyaretçilerin ne yapabileceği ve bağlantının ne zaman sona ereceği
gallery-change-terms-disabled-hint = Bağlantı oluştuktan sonra mümkün
gallery-end-link = Bağlantıyı sonlandır…
gallery-give-up = Vazgeç…
gallery-hide-photos = Fotoğrafları gizle
gallery-photos = Fotoğraflar
gallery-retry-failed = { $count } başarısızı yeniden dene
gallery-retry-hint = Geçerli düzenlemeleri kullanır
gallery-take-out = Çıkar…
gallery-take-out-disabled-hint = Önce yayımlamayı durdurun
gallery-status-ended = Galeri sona erdirildi. Ziyaretçiler artık açamaz
error-gallery-store-change = Galerin bir değişikliği saklanamadı: { $technical-details }
gallery-window-title = Galeriler
gallery-no-galleries = Henüz galeri yok.
gallery-no-galleries-hint = Fotoğrafları yayımlamak için Dışa Aktar modülünde “Galeri” seçin.
gallery-on-server = { $server } sunucusunda
gallery-other-computers = Diğer bilgisayarlardan
gallery-other-computers-hint = Adları, bağlantıları ve fotoğrafları yalnızca orada bilinir.
gallery-share-dates = { $created } tarihinde oluşturuldu, { $ends } tarihinde sona erer
gallery-question-end-title = “{ $name }” sonlandırılsın mı?
gallery-question-end-body = Ziyaretçiler galeriyi artık açamaz. Bu geri alınamaz, ancak fotoğrafları yeni bir bağlantıyla yeniden yayımlayabilirsiniz.
gallery-question-end-accept = Sonlandır
gallery-question-end-share-title = Bu bağlantı sonlandırılsın mı?
gallery-question-end-share-body = Ziyaretçiler galeriyi artık açamaz. Bu geri alınamaz.
gallery-question-end-share-accept = Bağlantıyı sonlandır
gallery-question-take-out-title = Bu fotoğraf galeriden çıkarılsın mı?
gallery-question-take-out-body = Ziyaretçiler onu artık görmez. Fotoğraf kitaplığınızda kalır.
gallery-question-take-out-accept = Çıkar
gallery-change-title = Galeriyi değiştir

# Publishing notices, progress, and errors. Gallery names and Hub reasons are
# raw data.
publishing-notice-published = “{ $name }” yayımlandı
publishing-notice-not-finished = “{ $name }” bitmedi
error-galleries-read = Galeriler okunamadı: { $technical-details }
error-gallery-read = Galeri okunamadı: { $technical-details }
error-publishing-failed = Yayımlama başarısız: { $technical-details }
error-publishing-stop = Yayımlama durdurulamadı: { $technical-details }
error-publishing-pause-backup = Yedeğin galerileri duraklatılamadı: { $technical-details }
publishing-stop-hint = Daha sonra menüdeki “Galeriler” altında devam edebilirsiniz
publishing-progress = { $done } / { $total }
publishing-continues-in = { $seconds } sn içinde devam eder
publishing-publishing = Yayımlanıyor
publishing-hide-message = Bu mesajı gizle

# Shared shell controls and Settings child pages in this increment.
action-reset = Sıfırla
action-export = Dışa aktar…
action-import = İçe aktar…
# { $name } is the freshly rendered section title, not a cached fragment.
section-reset-hint = { $name } içindeki değişiklikleri geri al
settings-name-label = Ad

# Appearance and theme settings. Theme names, paths, and file values are raw data.
theme-title = Tema
theme-save-as = Farklı kaydet…
theme-save-as-hint = Geçerli görünümü bir ad altında kaydet
# { $name } is the raw built-in or user theme name.
theme-reset-hint = “{ $name }” temasına dön
theme-update = Güncelle
# { $name } is the raw built-in or user theme name.
theme-update-hint = Geçerli görünümü “{ $name }” içine kaydet
theme-rename = Yeniden adlandır…
theme-delete-hint = Geçerli görünüm kalır
theme-export-hint = Geçerli görünümü başka bir bilgisayar için dosya olarak kaydet
theme-import-hint = Dosyadan tema ekle ve kullan
theme-name-hint = Ad
theme-save-anyway = Yine de kaydet
theme-name-disabled-hint = Başka hiçbir temanın olmayan bir ad seçin
theme-faint-warning = ⚠ Bazı metinler kolay okunamayacak kadar soluk. Aşağıdaki listeye bakın.
# { $name } is the raw built-in or user theme name.
status-theme-saved = “{ $name }” teması kaydedildi
# { $name } is the raw new theme name.
status-theme-renamed = Tema “{ $name }” olarak yeniden adlandırıldı
# { $name } is the raw deleted theme name.
status-theme-deleted = “{ $name }” teması silindi
error-themes-save = Temalar kaydedilemedi: { $technical-details }
# { $path } is the raw export destination.
status-theme-exported = { $path } konumuna dışa aktarıldı
error-theme-export = Tema dışa aktarılamadı: { $technical-details }
error-theme-import = Tema içe aktarılamadı: { $technical-details }
# { $name } is the raw imported theme name.
status-theme-imported = “{ $name }” teması içe aktarıldı
theme-file-filter = Temalar
theme-accent-color = Vurgu rengi
theme-choose-color-hint = Herhangi bir renk seçin
theme-other-color = Diğer
theme-around-photo = Fotoğrafın çevresi
theme-around-photo-hint = Yalnızca gri; çünkü bir ton renkleri görme şeklinizi değiştirir
theme-spacing = Aralık
# { $density } is a stable select key, not display text.
theme-density = { $density ->
    [comfortable] Rahat
   *[compact] Kompakt
}
theme-text-size = Metin boyutu
# { $size } is the raw base-10 percentage, without locale-specific grouping.
theme-text-size-value = %{ $size }
# { $key } is the technical platform modifier token.
theme-text-size-shortcut = Veya { $key } ile +, − veya 0 tuşlarına basın
theme-legibility = Okunabilirlik
# { $ratio } is pre-rounded by the app to preserve the legacy display exactly.
theme-contrast-ratio = { $ratio } : 1
theme-contrast-good = İyi
theme-contrast-too-faint = ⚠ Çok soluk
theme-contrast-minimum = Kontrast en az 4.5 : 1 olmalıdır.
# { $accent } is a stable service descriptor key, not display text.
theme-accent-name = { $accent ->
    [orange] Turuncu
    [yellow] Sarı
    [green] Yeşil
    [teal] Camgöbeği
    [blue] Mavi
    [violet] Menekşe
   *[pink] Pembe
}
# { $gray } is a stable app descriptor key, not display text.
theme-gray-name = { $gray ->
    [black] Siyah
    [near-black] Neredeyse siyah
    [dark-gray] Koyu gri
    [middle-gray] Orta gri
    [light-gray] Açık gri
   *[white] Beyaz
}
# { $contrast } is a stable service descriptor key, not display text.
theme-contrast-name = { $contrast ->
    [text-on-panels] Panellerdeki metin
    [secondary-text-on-panels] Panellerdeki ikincil metin
    [accent-on-panels] Panellerdeki vurgu rengi
   *[text-on-accent] Vurgu rengi üzerindeki metin
}

# Custom metadata fields and templates. Names, namespaces, and values are raw data.
custom-fields-description = Başka yeri olmayan bilgiler için alanlar; örneğin bir müşteri veya iş numarası. Kitaplık'ta fotoğrafların yanında doldurun. XMP yan dosyalarının ve tüm meta veriyle dışa aktarmaların da parçasıdırlar.
custom-fields-library-unavailable = Kitaplık kullanılamıyor.
custom-field-new-name-hint = Yeni alanın adı
custom-field-delete-hint = Bu alanı sil
custom-field-delete-disabled-hint = Fotoğraflar veya şablonlar bu alanı kullanıyor veya bir zamanlar kullandı. Yalnızca yeniden adlandırabilirsiniz.
custom-field-not-used = Kullanılmıyor
# { $source } is the raw field namespace.
custom-field-not-used-from-source = Kullanılmıyor, kaynak: { $source }
# { $count } is numeric and { $source } is the raw field namespace.
custom-field-used-from-source = { $count ->
    [one] { $count } fotoğraf
   *[other] { $count } fotoğraf
}, kaynak: { $source }
# { $id } is the raw stable custom-field identifier in a diagnostic.
error-custom-field-not-found = Özel alan katalogda bulunamadı: { $id }
# { $id } is the raw stable custom-field identifier in a diagnostic.
error-custom-field-in-use = Özel alan hâlâ değerler veya şablonlar tarafından kullanılıyor: { $id }
# { $id } is the raw stable custom-template identifier in a diagnostic.
error-custom-template-not-found = Özel meta veri şablonu katalogda bulunamadı: { $id }
# { $name } is the raw conflicting custom-metadata name.
error-custom-metadata-name-exists = { $name } özel meta veri adı burada zaten kullanılıyor
# Raw inner diagnostic from the structured invalid-metadata variant.
error-custom-metadata-invalid = Geçersiz özel meta veri: { $technical-details }
# Compatibility for an unstructured error; the complete value is raw details.
error-custom-metadata-raw = { $technical-details }
custom-templates-description = Sıklıkla aynı olan metinler; örneğin bir müşteri için olanlar. Kitaplık'ta fotoğrafların yanında veya fotoğraf içe aktarırken bir şablon kullanın. Bir değerin yerini asla almaz.
custom-templates-add-field-first = Önce bir özel alan ekleyin.
custom-template-name-hint = Müşteri X
custom-template-value-hint = Doldurulmadı
custom-template-save = Şablonu kaydet
custom-template-save-disabled-hint = Bir ad ve en az bir alan için metin girin
custom-template-edit = Düzenle…
custom-template-edit-hint = Bu şablonu değiştir. Fotoğraflar değerlerini korur
custom-template-delete-hint = Bu şablonu sil. Fotoğraflar değerlerini korur
custom-template-new = Yeni şablon…

# Collaboration name editing. The persisted fallback attribution stays raw.
collaboration-name-description = Yeni yorumların imzalandığı görünen ad. Değiştirmek mevcut yorumları değiştirmez. Ad bu kullanıcıya ve bilgisayara özeldir; ayarlar profilleri ve dışa aktarılan profil dosyaları onu içermez. Bir Lumenark Hub'a bağlanırsanız diğerleri bu adı orada görür.
collaboration-name-title = Yeni yorumlar için ad
collaboration-save-name = Adı kaydet
collaboration-reset-os-name = İşletim sistemi adına sıfırla
collaboration-reset-os-name-hint = Bu bilgisayarın kullanıcı hesabının adını yeniden kullan
status-collaboration-name-os = Ad yeniden işletim sistemi hesap adı
status-collaboration-name-saved = İş birliği adı kaydedildi
collaboration-name-error-empty = Geçersiz yorum: yorum yazarı boş olamaz
# { $max } is the raw Unicode-scalar limit from the core validation rule.
collaboration-name-error-too-long = Geçersiz yorum: yorum yazarı { $max } karakteri aşamaz
collaboration-name-error-control = Geçersiz yorum: yorum yazarı desteklenmeyen bir denetim karakteri içeriyor

# Shortcut settings. Action/category/context arguments are stable select keys.
# { $action } is a stable ShortcutAction key, never a translated label.
shortcut-action-name = { $action ->
    [undo] Geri al
    [redo] Yinele
    [copy-adjustments] Ayarları kopyala
    [paste-adjustments] Ayarları yapıştır
    [new-layer] Yeni katman
    [group-layers] Katmanları grupla
    [ungroup-layers] Katmanların grubunu çöz
    [duplicate-layer] Katmanı çoğalt
    [toggle-layer] Katmanı göster veya gizle
    [brush-size-down] Fırça boyutunu küçült
    [brush-size-up] Fırça boyutunu büyüt
    [previous-photo] Önceki fotoğraf
    [next-photo] Sonraki fotoğraf
    [show-before] Önceki hali göster
    [toggle-compare] Önce ve sonrayı karşılaştır
    [toggle-filmstrip] Film şeridi
    [toggle-mask-overlay] Maske bindirmesi
    [toggle-focus-points] Odak noktaları
    [show-camera-jpeg] Kamera JPEG'i
    [toggle-focus-mode] Odak modu
    [toggle-second-window] İkinci pencere
    [tool-cursor] İmleç aracı
    [tool-crop] Kırpma aracı
    [tool-brush] Fırça aracı
    [tool-dodge-burn] Açma ve yakma
    [tool-repair] Onarım aracı
    [tool-grey] Nötr gri seç
    [show-grid] Izgara
    [show-loupe] Lup
    [compare-photos] İki fotoğrafı karşılaştır
    [select-all] Tüm fotoğrafları seç
    [open-photo] Fotoğraf aç
    [rating-0] Derecelendirme: yıldız yok
    [rating-1] Derecelendirme: 1 yıldız
    [rating-2] Derecelendirme: 2 yıldız
    [rating-3] Derecelendirme: 3 yıldız
    [rating-4] Derecelendirme: 4 yıldız
    [rating-5] Derecelendirme: 5 yıldız
    [flag-pick] Bayrak: seç
    [flag-reject] Bayrak: reddet
    [flag-none] Bayrak: yok
    [label-red] Etiket: kırmızı
    [label-orange] Etiket: turuncu
    [label-yellow] Etiket: sarı
    [label-green] Etiket: yeşil
    [label-blue] Etiket: mavi
    [label-purple] Etiket: mor
    [label-magenta] Etiket: magenta
    [capture] Kamera ile fotoğraf çek
    [delete] Sil (katman, onarım veya fotoğraf)
    [cancel] İptal et veya kapat
    [import] Fotoğrafları içe aktar
    [export] Fotoğrafları dışa aktar
   *[settings] Ayarlar
}
# { $category } is a stable ShortcutCategory key, never a translated label.
shortcut-category-name = { $category ->
    [general] Genel
    [library] Kitaplık
    [rating-flags-labels] Derecelendirme, bayraklar ve etiketler
    [edit] Düzenle
    [tools] Araçlar
    [layers] Katmanlar
   *[view] Görünüm
}
# { $context } is a stable shortcut-context key.
shortcut-context = { $context ->
    [library] Kitaplık'ta
    [develop] Geliştir'de
   *[everywhere] { "" }
}
shortcut-search = Ara
shortcut-reset-all = Tümünü sıfırla
shortcut-export-hint = Kısayolları başka bir bilgisayar için dosya olarak kaydet
shortcut-same-key-hint = Aynı tuş Kitaplık'ta ve Geliştir'de farklı şeyler yapabilir.
shortcut-nothing-found = Bir şey bulunamadı
shortcut-press-key = Bir tuşa basın…
shortcut-no-key = Tuş yok
shortcut-no-binding = Yok
shortcut-choose-key-hint = Başka bir tuş seçmek için tıklayın
# { $names } is rendered on demand from neutral actions by complete list messages.
shortcut-conflict-also-used = Ayrıca { $names } için kullanılıyor
# { $binding } is a technical key token; { $names } is a freshly rendered list.
shortcut-conflict-description = { $binding } zaten { $names } için kullanılıyor.
# { $names } is rendered on demand from neutral actions by complete list messages.
shortcut-conflict-take-hint = O zaman { $names } için tuş olmaz
# { $action } is the freshly rendered action label.
shortcut-conflict-take = “{ $action }” için kullan
shortcut-choose-another-key = Başka bir tuş seçin
# One quoted action name; { $name } is freshly rendered, not cached.
shortcut-list-one = “{ $name }”
# Two quoted action names; both values are freshly rendered, not cached.
shortcut-list-two = “{ $first }” ve “{ $second }”
# A complete recursive list message; { $rest } is rendered on demand, not cached.
shortcut-list-many = “{ $first }” ve { $rest }
shortcut-file-filter = Klavye kısayolları
# { $path } is the raw export destination.
status-shortcuts-exported = { $path } konumuna dışa aktarıldı
error-shortcuts-export = Kısayollar dışa aktarılamadı: { $technical-details }
status-shortcuts-imported = Kısayollar içe aktarıldı
error-shortcuts-import = Kısayollar içe aktarılamadı: { $technical-details }

# Screen colors on the Settings Color page. Color-space names (sRGB, Display
# P3, Adobe RGB), ICC file names, physical screen names, and screen IDs are
# raw technical values and never translated. { $kind } is a stable app-side key.
settings-screen-colors-automatic = Otomatik
settings-screen-colors-hint = Ekranınızın gösterebileceği renkler
settings-screen-colors-profile-button = Profil…
settings-screen-colors-profile-hint = Kalibre edilmiş bir ekranın profilini kullan (ICC dosyası)
settings-screen-colors-each-screen = Her ekranın kendi seçimi vardır. Başkası için önce Lumenark penceresini oraya taşıyın.
settings-screen-colors-note = { $kind ->
    [from-display-p3] macOS renkleri her ekranınız için dönüştürür, bu nedenle seçilecek bir şey yok. Onları sRGB'den daha fazla renk içeren Display P3 olarak alır.
    [from-srgb-macos] macOS renkleri her ekranınız için dönüştürür, bu nedenle seçilecek bir şey yok.
    [from-srgb] Bu ekran için HDR veya otomatik renk yönetimi açık, bu nedenle Windows renkleri dönüştürür. İkisi de kapalıyken kendi seçiminiz yeniden kullanılır.
    [own-choice] Sistemde ne ayarlı olursa olsun bu kendi seçiminizdir.
    [probably-from-srgb] Masaüstünüz ekran için renkleri dönüştürür ve sRGB bekler. Sizinkinin bunu yapmadığını biliyorsanız başka bir şey seçin.
    [no-profile] Sistemde bu ekran için renk profili ayarlı değil, bu nedenle sRGB kullanılır.
    [unusable] Sistemde ayarlı renk profili kullanılamıyor, bu nedenle sRGB kullanılır.
   *[system-profile] Sistemde bu ekran için ayarlı renk profili kullanılır.
}

# High dynamic range of a window. "HDR", "nits", "DisplayHDR 600", and version
# numbers are technical tokens. { $kind } is a stable app-side key; { $peak }
# is the raw base-10 brightness in nits; { $headroom } is pre-rounded by the
# app to preserve the legacy display exactly.
screens-hdr-button-name = HDR
screens-hdr-show-highlights = Beyazdan daha parlak vurguları göster
screens-hdr-problem = { $kind ->
    [no-brighter] Bu ekran beyazdan daha parlak bir şey göstermez.
    [off-windows] Bu ekranda HDR yok veya Windows ayarlarında Sistem > Ekran altında kapalı.
    [needs-wayland] Linux'ta bu, Wayland'li bir masaüstü gerektirir; örneğin GNOME 48 veya KDE Plasma 6.3 ve sonrası.
    [desktop-unsupported] Masaüstünüz bunu desteklemiyor. GNOME 48 veya KDE Plasma 6.3 ve sonrası gerekir.
    [driver-too-old] Bu ekran için HDR kapalı veya grafik kartının sürücüsü çok eski. Mesa 25.1 ve sonrası veya NVIDIA'dan güncel bir sürücü gerekir.
   *[off-system] HDR sistem ayarlarında Ekranlar altında kapalı veya ekranda HDR yok.
}
screens-hdr-peak-label = Ekranın en parlak vurguları
screens-hdr-peak-unknown = Bilinmiyor
screens-hdr-peak-nits = { $peak } nits
screens-hdr-peak-hint = Masaüstünüz bunu söylemez. Ekranın teknik verilerindedir; örneğin DisplayHDR 600 için 600.
screens-hdr-headroom-note = Vurgular, beyazdan { $headroom } kat daha parlak olabilir. Yumuşak provlar, küçük resimler ve olağan ekranlar için dosyalar daha parlak vurgulara sahip değildir.

# The color profile of a screen. { $technical-details } is the raw, untranslated
# diagnostic of the image or operating-system library.
error-screen-color-profile = Ekranın renk profili kullanılamıyor: { $technical-details }

# The screen of the second window. Screen names, connectors, and pixel sizes
# are raw values; the app owns only their presentation. { $screen } is the raw
# label of a screen, { $name } and { $connector } its raw name and connector,
# and { $width }/{ $height } raw pixel counts without locale grouping.
screens-second-screen-desktop = Masaüstünün koyduğu yer
screens-second-screen-missing = { $screen }, bağlı değil
screens-second-screen-label = { $name } ({ $connector })
screens-second-screen-size = { $screen }, { $width } × { $height }
screens-second-screen-hint = Pencere açıldığında bu ekranı doldurur
status-second-screen-disconnected = İkinci pencerenin ekranının bağlantısı kesildi

# The second window. The button label reuses library-second-window and the
# empty canvas reuses develop-no-photo-open. The product name in the titles is
# not translated; { $filename } is the raw file name of the open photo, and
# { $technical-details } a raw, untranslated diagnostic. The dash in the titles
# is an en dash with a space on each side, as before.
screens-second-window-button-hint = Fotoğrafı başka bir ekran için pencerede göster
screens-second-window-title-photo = { $filename } – Lumenark
screens-second-window-title-no-photo = İkinci pencere – Lumenark
error-second-window-update = İkinci pencere güncellenemedi: { $technical-details }
screens-second-window-full-screen-hint = Çerçevesiz
screens-second-window-full-screen = Tam ekran
screens-second-window-leave-full-screen = Tam ekrandan çık

# Pen pressure and the Settings Pen page. { $use } is a stable PressureUse
# key; the services crate keeps only its neutral English name, and the app
# maps the key to this message at its boundary. Device and tablet names stay
# raw.
pen-pressure-use = { $use ->
    [nothing] Hiçbiri
    [size] Boyut
    [strength] Güç
   *[both] Boyut ve güç
}
pen-pressure-use-hint = Kalemi daha sert bastığınızda neyin değiştiği. Bitmiş vuruşlar oldukları gibi kalır.
pen-settings-brush-title = Fırça
pen-settings-pressure-changes = Basınç değişiklikleri
pen-settings-feel = Hissiyat
pen-settings-feel-soft = Yumuşak
pen-settings-feel-firm = Sert
pen-settings-feel-hint = Ne kadar sert basmanız gerektiği. Ortası için çift tıklayın.
pen-settings-smallest-size = En küçük boyut
pen-settings-smallest-size-hint = Çok hafif basınçla fırçanın boyutu
pen-settings-smallest-size-disabled = Basınç boyutu değiştirmez
pen-settings-smallest-strength = En küçük güç
pen-settings-smallest-strength-hint = Çok hafif basınçla fırçanın gücü
pen-settings-smallest-strength-disabled = Basınç gücü değiştirmez
pen-settings-smooth-strokes = Düzgün vuruşlar
pen-settings-smooth-strokes-hint = Titreyen eli dengeler. Çizgi kalemi sonradan izler.
pen-settings-try-title = Kalemi deneyin
pen-settings-second-window-title = İkinci pencere
pen-settings-touch-title = Dokunma
pen-settings-fingers-move = Parmaklar fotoğrafı hareket ettirir ve yakınlaştırır
pen-settings-fingers-move-hint = Aksi halde boyarlar. Kalem kullanılırken avuç içi yoksayılır.
pen-settings-found-tablets-title = Bulunan tabletler
pen-settings-tablet-keys-title = Tablet tuşları ve kadranı

# The tablets and the current pen state. { $platform } is a stable key:
# windows, macos, or other. Device names are raw. { $capabilities } is a
# stable key of the reported capability set, in the fixed order pressure,
# tilt, eraser. { $button } is a stable PenButton key. The held-button
# messages are complete, so Rust never joins translated fragments; there are
# at most three buttons.
pen-no-tablets-help = { $platform ->
    [windows] Tablet bulunamadı. Windows'ta kalemler fare gibi çalışır; basınç, tablet sürücüsünde “Windows Ink” gerektirir.
    [macos] Tablet bulunamadı. macOS'ta Lumenark henüz kalemleri okuyamaz; fare gibi çalışırlar.
   *[other] Tablet bulunamadı. Wayland'de masaüstünün tablet protokolünü desteklemesi gerekir. X11'de kalemler fare gibi çalışır. Masaüstü ayarlarında tablet görünmüyorsa sürücü kalemi fare olarak sunabilir.
}
pen-device-capabilities = { $capabilities ->
    [none] bildirilen yetenek yok
    [pressure] basınç
    [tilt] eğme
    [eraser] silgi
    [pressure-tilt] basınç, eğme
    [pressure-eraser] basınç, silgi
    [tilt-eraser] eğme, silgi
   *[pressure-tilt-eraser] basınç, eğme, silgi
}
pen-now-label = Kalem şimdi:
pen-now-away = uzakta
pen-now-tip = uç
pen-now-eraser = silgi
pen-button-name = { $button ->
    [tip] Uç
    [lower] Alt düğme
   *[upper] Üst düğme
}
pen-now-buttons-one = ({ $first })
pen-now-buttons-two = ({ $first }, { $second })
pen-now-buttons-three = ({ $first }, { $second }, { $third })

# The field to try the pen. { $percent } is pre-formatted in Rust to preserve
# the legacy display exactly, without locale grouping. { $platform } is a
# stable key: windows, macos, or other.
pen-trial-draw-here = Buraya çizin. Fotoğraf değişmez.
pen-trial-clear = Temizle
pen-trial-pressure = Basınç %{ $percent }
pen-trial-no-pressure = Basınç bulunamadı
pen-no-pressure-help = { $platform ->
    [windows] Bu bir fareydi veya basınçsız bir kalemdi. Kalem için tablet sürücüsünün ayarlarında “Windows Ink” açın.
    [macos] macOS'ta Lumenark henüz kalemlerin basıncını okuyamaz.
   *[other] Bu bir fareydi veya basınçsız bir kalemdi. Lumenark basıncı Wayland'de okur, henüz X11'de değil. Masaüstü ayarlarında tablet görünmüyorsa sürücü kalemi fare olarak sunabilir.
}

# The tablet toolbar of the second window. { $tools } is a stable TabletTools
# key. The repair, undo, redo, and full-screen hints reuse
# develop-tool-repair-help, library-undo, library-redo, and
# screens-second-window-full-screen (same concept and exact English).
pen-tablet-tools = { $tools ->
    [with-pen] Orada kalem kullanıldığında
    [always] Her zaman
   *[never] Asla
}
pen-tablet-move-photo-hint = Fotoğrafı hareket ettir
pen-tablet-brush-hint = Katmanın maskesini boya
pen-tablet-erase-hint = Maskeden sil
pen-tablet-slider-size = Boyut
pen-tablet-slider-strength = Güç
pen-tablet-mask-hint = Seçili katmanın maskesini kırmızı boya

# The second-window settings on the Pen page. Screen names stay raw.
pen-second-window-description = Ekranlı bir tablet veya herhangi bir başkası için aynı fotoğrafı gösterir. Masaüstü ana ekranı genişletmelidir, yansıtmamalıdır.
pen-second-window-screen = Ekran
pen-second-window-tools = Araçlar
pen-second-window-tools-hint = İkinci pencerede fırça, silgi ve onarım
pen-second-window-side-label = Araçların tarafı
pen-second-window-side-left = Sol
pen-second-window-side-right = Sağ
pen-second-window-open-with-app = Ekran bağlıysa onu uygulamayla aç
pen-second-window-open-with-app-disabled = Önce bir ekran seçin
pen-second-window-show-pen = Kalemi ana pencerede de göster
pen-second-window-main-follows = Ana pencere fotoğrafın aynı bölümünü gösterir
pen-second-window-main-follows-hint = İkinci pencerede yakınlaştırma ve hareket ettirme ana pencerede de aynısını yapar
pen-second-window-close = İkinci pencereyi kapat
pen-second-window-open = İkinci pencereyi aç

# The keys and dials of a tablet. Tablet names are raw and stay the
# serialization keys; only their display labels are app-owned. { $use } is a
# stable DialUse key. { $platform } is a stable key: linux or other. { $kind }
# is a stable DialKind key: dial, ring, or strip. { $number } is pre-formatted
# in Rust to preserve the legacy display exactly.
pen-dial-use = { $use ->
    [nothing] Hiçbiri
    [brush-size] Fırça boyutu
    [brush-strength] Fırça gücü
    [zoom] Yakınlaştırma
    [photos] Sonraki ve önceki fotoğraf
   *[history] Yinele ve geri al
}
pen-no-keys-help = { $platform ->
    [linux] Masaüstü tuş veya kadran bildirmiyor. Bunu, ayarlarında başka kullanımı olmadığı sürece bildiği tabletler için Wayland'de yapar. Bir sürücü onlar için klavye kısayolları gönderiyorsa bunları sürücüde seçin ve burada arayın veya değiştirin:
   *[other] Bu sistemde tabletin sürücüsü tuşları ve kadranı için klavye kısayolları gönderir. Bunları sürücüde seçin ve burada arayın veya değiştirin:
}
pen-tablet-keys-shortcuts-button = Kısayollar…
pen-tablet-keys-hint = Burada bulmak için bir tuşa basın veya kadranı çevirin. Bu sırada başka bir şey yapmazlar.
pen-tablet-fallback-name = Tablet
pen-dial-kind-name = { $kind ->
    [dial] Kadran
    [ring] Halka
   *[strip] Şerit
}
pen-dial-kind-name-numbered = { $kind ->
    [dial] Kadran { $number }
    [ring] Halka { $number }
   *[strip] Şerit { $number }
}
pen-key-name = Tuş { $number }
pen-key-action-nothing = Hiçbiri

# AI capabilities and provider settings. Display keys are stable app-side
# values and are deliberately different from routing/serde keys. Product names,
# endpoints, model names, and provider origins remain raw values.
ai-capability-name = { $capability ->
    [denoise] Gürültü giderme
    [sharpen] Keskinleştirme
    [super-resolution] Süper çözünürlük
    [subject-masking] Konu maskeleme
    [sky-masking] Gökyüzü maskeleme
    [background-masking] Arka plan maskeleme
    [auto-tagging] Otomatik etiketleme
    [culling-assist] Seçim yardımı
    [content-aware-remove] İçerik duyarlı kaldırma
    [natural-language-edit] Doğal dil düzenleme
   *[other] { $capability }
}
ai-feature-suggest-keywords = Anahtar sözcük öner
ai-provider-choice = { $provider ->
    [ollama-local] Ollama ile
    [mistral-cloud] Mistral AI ile ☁
    [claude-cloud] Anthropic Claude ile ☁
    [openai-compatible] Başka bir sunucu ile (OpenAI uyumlu) ☁
   *[other] { $provider }
}
ai-provider-off = Kapalı
ai-settings-empty-hint = Önerilen anahtar sözcükler Kitaplık'ta “Anahtar sözcük öner” ile eklenir.
ai-introduction-ollama = Ollama, yapay zeka modellerini bilgisayarınızda çalıştıran ücretsiz bir uygulamadır. ollama.com'dan kurun ve ardından fotoğrafları görebilen bir model kurun; örneğin llava.
ai-introduction-mistral = Mistral AI'da, Fransa'da bir şirket olan, bir hesaba ve console.mistral.ai'den bir API anahtarına ihtiyacınız var. Mistral AI her fotoğraf için sizden ücret alabilir.
ai-introduction-anthropic = Anthropic'te, ABD'de bir şirket olan, bir hesaba ve platform.claude.com'dan bir API anahtarına ihtiyacınız var. Anthropic her fotoğraf için sizden ücret alır. claude-haiku-5-5 modeli varsayılandan çok daha ucuzdur.
ai-introduction-openai-compatible = OpenAI ve diğer birçok sağlayıcı, ayrıca LM Studio gibi kendi bilgisayarınız için programlar. Çoğu sağlayıcı bir API anahtarı gerektirir ve her fotoğraf için sizden ücret alır.
ai-settings-address = Adres
ai-settings-model = Model
ai-settings-endpoint-hint = https://api.openai.com/v1 gibi
ai-settings-model-hint = Fotoğrafları görebilen bir model
ai-permission-local = Fotoğraflar bu bilgisayarda kalır.
ai-permission-remote = ☁ Fotoğraflar { $server } sunucusuna gönderilir
ai-permission-explanation = Yalnızca anahtar sözcük istediğinizde veya aşağıda izin verdiğiniz bir asistanda. Konum ve diğer meta veri olmadan küçültülmüş kopyalardır. Sağlayıcı onları ne kadar saklayacağına karar verir.
ai-permission-allow = Oraya fotoğraf gönderilmesine izin ver
ai-permission-assistants = Asistanlar da oraya fotoğraf gönderebilir
ai-permission-assistants-hint = Asistanlar altında bağladığınız asistanlar için. Fotoğrafları onlar seçer ve sağlayıcı her biri için sizden ücret alabilir
ai-api-key-label = API anahtarı
ai-api-key-temporary = ✔ Lumenark'ı kapatana kadar saklanır
ai-api-key-keychain = ✔ Bu bilgisayarın anahtar zincirinde
ai-api-key-remove = Anahtarı kaldır
ai-api-key-save = Anahtarı kaydet
ai-check-connection = Bağlantıyı kontrol et
ai-check-no-photo-hint = Fotoğraf göndermez
# Complete health presentation. App-owned health prose is selected by stable
# keys; raw fallback diagnostics, model names, statuses, and installed-model
# lists remain named raw values. The healthy branch owns the check and space.
ai-check-health = { $works-kind ->
    [healthy] { "✔ " }
   *[unavailable] { "" }
}{ $health-kind ->
    [ready] { $model } modelini kullanmaya hazır
    [reachable-unknown] { $provider } erişilebilir, ancak { $model } modeline sahip olup olmadığını söylemiyor
    [model-missing] { $provider } { $model } modeline sahip değil
    [model-cannot-see] { $model } modeli fotoğrafları göremiyor
    [ollama-status] Ollama { $status } durumunu döndürdü
    [ollama-missing] Ollama { $model } modeline sahip değil. Şununla kurun: ollama pull { $model }{ "\u000A" }Kurulu modeller: { $installed-kind ->
        [none] yok
       *[present] { $installed }
    }
   *[raw] { $technical-details }
}
ai-choose-provider-first = Önce ayarlarda anahtar sözcüklerin nasıl önerileceğini seçin
ai-allow-photos-first = Önce ayarlarda sağlayıcıya fotoğraf gönderilmesine izin verin
ai-no-catalog-open = Açık katalog yok
# The problem is rendered from its own stable source on every rebuild.
ai-keywords-provider-error = Anahtar sözcükler önerilemiyor: { $problem-kind ->
    [none] { "" }
   *[present] { $problem }
}
ai-key-remove-failed = API anahtarı anahtar zincirinden silinemedi: { $kind ->
    [missing] API anahtarı bu bilgisayarda değil. Ayarlarda yeniden girin
    [locked] Bu bilgisayarın anahtar zinciri kilitli veya kullanılamıyor
    [not-working] Bu bilgisayarın anahtar zinciri çalışmıyor
   *[raw] { $technical-details }
}
# Stable app-owned configuration and keychain failures.
ai-config-enter-address = Önce adresi girin
ai-config-invalid-address = Bu bir adres değil
ai-config-invalid-endpoint = { $endpoint } bir adres değil
ai-config-enter-model = Fotoğrafları görebilen bir modelin adını girin
ai-config-invalid-model = Bu bir model adı değil
ai-config-enter-api-key = Önce API anahtarınızı girin
ai-config-insecure-api-key-address = Adres https:// ile başlamalıdır; çünkü aksi halde diğerleri API anahtarını okuyabilir
ai-config-invalid-api-key-characters = API anahtarı geçersiz karakterler içeriyor
ai-config-provider-not-set-up = { $provider } sağlayıcısı kurulmadı
ai-keychain-missing = API anahtarı bu bilgisayarda değil. Ayarlarda yeniden girin
ai-keychain-locked = Bu bilgisayarın anahtar zinciri kilitli veya kullanılamıyor
ai-keychain-not-working = Bu bilgisayarın anahtar zinciri çalışmıyor
ai-keychain-raw = { $technical-details }
ai-error-no-photo = Fotoğraf yok
# Complete hosted/Ollama operation errors. App-owned wrappers are selected by
# stable operation keys. Provider/reqwest payloads stay raw technical details;
# optional-detail punctuation and all other wording belong to this message.
ai-operation-error = { $kind ->
    [timeout] { $server } zamanında yanıt vermedi
    [unreachable] { $server } erişilemiyor. Adresi ve internet bağlantısını kontrol edin
    [too-much-data] { $server } çok fazla veri gönderdi
    [no-usable-answer] { $provider } kullanılabilir yanıt göndermedi
    [declined] { $provider } bu fotoğrafı reddetti
    [key-required] { $provider } bir API anahtarı gerektiriyor. Ayarlarda girin
    [key-rejected] { $provider } API anahtarını kabul etmiyor. Ayarlarda kontrol edin
    [no-credit] { $provider } hesabınızda kredi yok{ $detail-kind ->
        [none] { "" }
       *[present] { ": " }{ $technical-details }
    }
    [not-allowed] { $provider } API anahtarınızla buna izin vermiyor{ $detail-kind ->
        [none] { "" }
       *[present] { ": " }{ $technical-details }
    }
    [model-or-address-wrong] { $provider } { $model } modeline sahip değil veya adres yanlış{ $detail-kind ->
        [none] { "" }
       *[present] { ": " }{ $technical-details }
    }
    [too-many-requests] { $provider } çok fazla istek aldı veya krediniz bitti{ $detail-kind ->
        [none] { "" }
       *[present] { ": " }{ $technical-details }
    }
    [moved] { $provider } taşındı. Yeni adresini ayarlarda girin
    [server-problem] { $provider } şu anda bir sorun yaşıyor ({ $status }){ $detail-kind ->
        [none] { "" }
       *[present] { ": " }{ $technical-details }
    }
    [rejected-photo] { $provider } fotoğrafı reddetti ({ $status }){ $detail-kind ->
        [none] { "" }
       *[present] { ": " }{ $technical-details }
    }
    [ollama-health-unreachable] { $endpoint } adresindeki Ollama'ya ulaşılamıyor. ollama.com'dan kurun ve başlatın
    [ollama-health-invalid-response] Ollama'dan geçersiz yanıt: { $technical-details }
    [ollama-generate-unreachable] { $endpoint } adresindeki Ollama'ya ulaşılamadı: { $technical-details }. `ollama serve` çalışıyor mu?
    [ollama-model-missing] Ollama hatası { $status }: { $technical-details }
    [ollama-provider-status] Ollama hatası { $status }: { $technical-details }
    [ollama-invalid-json] Ollama'dan geçersiz JSON: { $technical-details }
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
ai-error-unsupported-capability = sağlayıcı “{ $provider }” { $capability ->
    [denoise] Gürültü giderme
    [sharpen] Keskinleştirme
    [super-resolution] Süper çözünürlük
    [subject-masking] Konu maskeleme
    [sky-masking] Gökyüzü maskeleme
    [background-masking] Arka plan maskeleme
    [auto-tagging] Otomatik etiketleme
    [culling-assist] Seçim yardımı
    [content-aware-remove] İçerik duyarlı kaldırma
    [natural-language-edit] Doğal dil düzenleme
   *[other] { $capability }
} yeteneğini desteklemiyor
ai-error-no-keywords = Yanıtta anahtar sözcük yok
ai-error-cancelled = işlem iptal edildi
ai-error-no-provider = { $capability ->
    [denoise] Gürültü giderme
    [sharpen] Keskinleştirme
    [super-resolution] Süper çözünürlük
    [subject-masking] Konu maskeleme
    [sky-masking] Gökyüzü maskeleme
    [background-masking] Arka plan maskeleme
    [auto-tagging] Otomatik etiketleme
    [culling-assist] Seçim yardımı
    [content-aware-remove] İçerik duyarlı kaldırma
    [natural-language-edit] Doğal dil düzenleme
   *[other] { $capability }
} yeteneği için sağlayıcı atanmadı

# AI auto-tagging. The summary is one complete message: Rust supplies stable
# presence keys and numeric operands, never translated fragments or punctuation.
ai-keyword-wait = Diğer fotoğrafları bekleyin veya anahtar sözcük aramayı durdurun
ai-keyword-start = { $count ->
    [one] { $count } fotoğraf
   *[other] { $count } fotoğraf
} için { $provider } ile anahtar sözcük aranıyor…
ai-tag-summary = { $tagged-kind ->
    [zero] Anahtar sözcük eklenmedi
   *[nonzero] { $tagged ->
        [one] { $tagged } fotoğrafa
       *[other] { $tagged } fotoğrafa
    } anahtar sözcük eklendi
}{ $stopped-kind ->
    [stopped] , ve tüm { $total } bitmeden durduruldu
   *[running] { "" }
}{ $problem-kind ->
    [none] { "" }
   *[present] . { $failed ->
        [one] { $failed } fotoğraf
       *[other] { $failed } fotoğraf
    } başarısız: { $problem }
}
ai-keyword-progress-hint = { $provider } ile anahtar sözcük aranıyor
ai-keyword-progress-count = { $done } / { $total }
ai-keyword-cloud-provider = ☁ { $provider }
ai-keyword-cloud-hint = Fotoğraflar { $server } sunucusuna gönderilir

# The assistant audit-log window. Known tool and outcome keys are app-owned;
# unknown tool names and detail payloads stay raw MCP/audit contract data.
assistant-log-window-title = Asistanların değişiklikleri
assistant-log-description = Asistanların bu kitaplıkta yaptıkları; en yeniler önce. Bir fotoğrafın düzenlemeleri Geliştir'de geri alınabilir.
assistant-log-read-error = Değişiklikler okunamadı: { $technical-details }
assistant-log-empty = Asistanlar henüz bir şey değiştirmedi
assistant-log-only-last = Yalnızca son { $count } tanesi gösteriliyor.
assistant-log-title = { $tool ->
    [rating] Derecelendirme
    [color-label] Renk etiketi
    [flag] Bayrak
    [keywords] Anahtar sözcükler
    [new-folder] Yeni klasör
    [custom-fields] Özel alanlar
    [preset] Hazır ayar
    [new-layer] Yeni katman
    [layer] Katman
    [import-started] İçe aktarma başladı
    [import-stopped] İçe aktarma durduruldu
    [import-ended] İçe aktarma bitti
    [asked-for-keywords] Anahtar sözcük istendi
    [ai-keywords] Yapay zeka anahtar sözcükleri
    [ai-denoise] Yapay zeka gürültü giderme
    [server-settings] Sunucu ayarları
   *[other] { $tool }
}
assistant-log-title-value = { $tool ->
    [rating] Derecelendirme: { $value }
    [color-label] Renk etiketi: { $value }
    [flag] Bayrak: { $value }
    [keywords] Anahtar sözcükler: { $value }
    [new-folder] Yeni klasör: { $value }
    [preset] Hazır ayar: { $value }
    [new-layer] Yeni katman: { $value }
    [layer] Katman: { $value }
    [import-started] İçe aktarma başladı: { $value }
    [import-ended] İçe aktarma bitti: { $value }
    [asked-for-keywords] Anahtar sözcük istendi: { $value }
    [ai-keywords] Yapay zeka anahtar sözcükleri: { $value }
    [ai-denoise] Yapay zeka gürültü giderme: { $value }
   *[other] { $tool }: { $value }
}
assistant-log-outcome = { $outcome ->
    [started] Henüz bitmedi
    [partial] Yalnızca bir kısmı çalıştı
    [error] Başarısız
    [rejected] Reddedildi, bir şey değişmedi
    [unknown] Kesildi, bir şey değişmiş olabilir
   *[other] { $outcome }
}
assistant-log-photos-more = { $count ->
    [one] { $count } fotoğraf veya daha fazla
   *[other] { $count } fotoğraf veya daha fazla
}
assistant-log-show = Göster
assistant-log-show-hint = Bu fotoğrafları Kitaplık'ta seçin
assistant-log-disabled-import = Önce içe aktarmayı veya karşılaştırmayı bitirin
assistant-log-disabled-missing = Kitaplıkta bu fotoğraflar artık yok
assistant-log-no-photos = Fotoğraf yok
assistant-log-details = { $tool}{ "\u000A" }{ $detail }

# Lumenark Hub settings, connection, setup, and recovery. Raw server addresses,
# versions, computer names, dates, codes, and unstructured diagnostics stay raw
# named values. Stable select keys are app-side values, never English text.
hub-settings-title = Lumenark Hub
hub-settings-description = Sizin veya tanıdığınız birinin çalıştırdığı, galeriler ve paylaşılan projeler için bir sunucu. Lumenark onsuz tam çalışır.
hub-settings-toggle = Lumenark Hub kullan
hub-status-waiting = Hub bekleniyor…
hub-field-server = Sunucu
hub-field-port = Bağlantı noktası
hub-address-https-hint = Lumenark HTTPS ile bağlanır. Bilmiyorsanız bağlantı noktasını boş bırakın.
hub-button-connect = Bağlan
hub-setup-found = ✔ Hub { $version } bulundu. Bu bilgisayarı nasıl bağlamak istersiniz?
hub-setup-kind-first = Hub yeni
hub-setup-kind-add = Başka bir bilgisayarım var
hub-setup-kind-join = Davet edildim
hub-setup-kind-recover = Bilgisayarlarımı kaybettim
hub-setup-desc-first = Bu, Hub'ın ilk bilgisayarı olur. Güvenli bir yerde saklamanız gereken bir kurtarma kodu alırsınız.
hub-setup-desc-add = Bu sayfayı zaten bağlı bir bilgisayarda açın, “Bilgisayar ekle” seçin ve kodu buraya girin. Bu bilgisayar sonra tüm haklarınızı alır.
hub-setup-desc-join = Birinin projesi için size verdiği kodu girin. Kodlar bir kez ve 15 dakika çalışır.
hub-setup-desc-recover = Kurtarma kodunuzu girin. Diğer tüm bilgisayarlarınız erişimini kaybeder. Kod yalnızca bir kez çalışır ve yeni bir tane alırsınız.
hub-field-recovery-code = Kurtarma kodu
hub-field-code = Kod
hub-field-computer-name = Bu bilgisayarın adı
hub-field-your-name = Adınız
hub-field-your-name-hint = Diğerleri görür
hub-button-set-up = Hub'ı kur
hub-button-connect-computer = Bu bilgisayarı bağla
hub-button-join-project = Projeye katıl
hub-button-recover = Erişimi kurtar
hub-connected-server = Sunucu: { $server }
hub-button-change-server = Değiştir…
hub-status-connected = ✔ Bağlı, sürüm { $version }
hub-guest-description = Bu Hub başkasına ait. Onların projelerine katılabilirsiniz, ancak kendi projelerinizi paylaşamaz veya galeri yayımlayamazsınız.
hub-computers-guest = Erişimi olan bilgisayarlarınız:
hub-computers-owner = Erişimi olan bilgisayarlar:
hub-computer-since = { $date } tarihinden beri
hub-computer-this = Bu bilgisayar
hub-warning-lost-code = Çalışan bir kurtarma kodunuz yok; çünkü Hub'ın onunla verdiği yanıt kayboldu. Erişiminizi kaybetmemeniz için yeni bir tane oluşturun.
hub-button-add-computer = Bilgisayar ekle
hub-button-add-computer-hint = Başka bir kişi için bir proje paylaşın ve onu orada davet edin
hub-button-new-recovery-code = Yeni kurtarma kodu…
hub-button-new-recovery-code-hint = Kendinizi bulamıyorsanız veya bir başkası görmüşse
hub-button-disconnect = Bu bilgisayarın bağlantısını kes
hub-button-disconnect-local = Hub'a söylemeden bağlantıyı kes
hub-button-disconnect-local-hint = Anahtarı bu bilgisayardan siler. Hub, başka bir bilgisayarda kaldırmanıza kadar bilgisayarı listeler
hub-pairing-code-label = Bu kodu diğer bilgisayara girin:
hub-pairing-code-expiry = Bir kez ve { $minutes } dakika daha çalışır.
hub-pairing-code-warning = Yalnızca kendi bilgisayarlarınız için: bu koda sahip olan tüm haklarınızı alır.
hub-question-remove-title = “{ $name }” kaldırılsın mı?
hub-question-remove-text = Hub'a erişimini hemen kaybeder. Fotoğrafları ve düzenlemeleri onda kalır.
hub-question-disconnect-title = Bu bilgisayarın bağlantısı kesilsin mi?
# The only-kind select owns the conditional sentence and its leading space.
hub-question-disconnect-text = Bu bilgisayar Hub'a erişimini kaybeder. Fotoğraflarınız ve düzenlemeleriniz burada kalır.{ $only-kind ->
    [only] { " " }Erişimi olan tek bilgisayardır; bu nedenle yalnızca kurtarma koduyla geri dönebilirsiniz.
   *[other] { "" }
}
hub-question-change-server-title = Sunucu değiştirilsin mi?
hub-question-change-server-text = Başka bir sunucu kendi kurulumunu gerektirir ve paylaşılan projeler eşitlemeyi durdurur. Bu bilgisayar geçerli olana erişimini korur. Bunu istemiyorsanız önce bağlantısını kesin.
hub-question-new-recovery-code-title = Yeni bir kurtarma kodu oluşturulsun mu?
hub-question-new-recovery-code-text = Şimdiki kodunuz hemen çalışmayı durdurur. Tüm bilgisayarlar erişimlerini korur.
hub-button-disconnect-confirm = Bağlantıyı kes
hub-button-create-confirm = Oluştur
hub-recovery-code-title = Kurtarma kodunuzu kaydedin
hub-recovery-code-description = Tüm bilgisayarlarınızı bir gün kaybederseniz bu kod Hub'ınıza dönüşün tek yoludur. Öncekiler artık çalışmaz. Bir daha gösterilmez ve Lumenark onu saklamaz.
hub-recovery-code-saved-toggle = Kodu güvenli bir yere kaydettim
hub-button-done = Bitti
hub-status-disconnected = Bu bilgisayarın Hub bağlantısı kesildi
hub-status-disconnected-removal = Bağlantı kesildi. Bu bilgisayarı başka bir bilgisayardaki listeden de kaldırın
hub-status-connected-success = Bu bilgisayar Hub'a bağlı
# Problem wrappers. The inner problem is rendered fresh from its own stable
# source on every display, never cached as a prelocalized fragment.
hub-problem-uncertain-setup = { $problem }. Yine de çalışmış olabilir; tekrar deneyin
hub-problem-name-not-saved = Hub adınızı almadı. Yeniden kaydedin. { $problem }
hub-problem-key-refused-access-lost = Hub bu bilgisayarın anahtarını artık kabul etmiyor. Yeniden bağlayın. Fotoğraflarınız ve düzenlemeleriniz hâlâ burada

# Structured HubError variants mapped at the app boundary. String payloads are
# classified by their production origin, never by matching English display
# text. Raw payloads stay technical details.
# kind is a stable AddressProblem key; server and host are raw values.
hub-error-address = { $kind ->
    [empty] Sunucunun adresini girin
    [invalid] “{ $server }” bir sunucu adresi değil
    [has-credentials] Adres bir kullanıcı adı veya parola içermemelidir
    [has-extra] Yalnızca sunucuyu girin; { $host } gibi, sonrasındakiler olmadan
    [needs-https] Lumenark yalnızca HTTPS ile bağlanır; çünkü aksi halde ağdaki diğerleri anahtarı okuyabilir. Hub'ın bir sertifikası gerekir
    [invalid-port] Bağlantı noktası 1 ile 65535 arasında olmalıdır
   *[other] { $kind }
}
# kind is a stable ConnectionProblem key; server is the raw origin.
hub-error-connection = { $kind ->
    [disconnected] { $server } bağlantıyı sonlandırdı
    [certificate] Bu bilgisayar { $server } sertifikasına güvenmiyor. Sertifikayı işletim sistemine kurun veya adresi kontrol edin
    [timeout] { $server } zamanında yanıt vermedi
    [unreachable] { $server } erişilemiyor. Adresi ve bağlantıyı kontrol edin
   *[raw] { $technical-details }
}
hub-error-not-a-hub = { $server } adresinde Lumenark Hub yok. Adresi ve bağlantı noktasını kontrol edin
hub-error-hub-is-newer = Bu Hub, Lumenark'ın bu sürümü için çok yeni. Lumenark'ı güncelleyin (Hub { $version })
hub-error-hub-is-older = Bu Hub, Lumenark'ın bu sürümü için çok eski. Hub'ı güncelleyin (Hub { $version })
hub-error-key-refused = Hub bu bilgisayarın anahtarını artık kabul etmiyor. Yeniden bağlayın
hub-error-already-set-up = Bu Hub zaten kurulu. Bu bilgisayarı bağlı bir bilgisayardan alınan kodla ekleyin
hub-error-invalid-code = Kod yanlış, kullanılmış veya süresi dolmuş. Yeni bir tane isteyin
hub-error-not-allowed = Bunu yapmak için izniniz yok. Hub'ın sahibine sorun
hub-error-needs-https = Hub, HTTPS'siz bağlantıları kabul etmiyor
hub-error-busy = Hub çok fazla istek aldı. { $seconds } saniye sonra tekrar deneyin
hub-error-not-found = Hub'da bu artık yok
hub-error-access-ended = Bu projeye artık erişiminiz yok
hub-error-not-ready = Dosya henüz Hub'da değil
hub-error-too-large = Hub bu boyuttaki dosyaları kabul etmiyor
hub-error-refused = Hub bunu yapamadı: { $technical-details }
hub-error-hub = Hub'da bir sorun var: { $technical-details }
hub-error-local = { $technical-details }

# App-owned Plugin window and effect chrome. Plugin manifest and parameter
# values are raw named arguments, never text for the catalog to translate.
plugin-settings-hint = Eklentiler katman olarak kullandığınız efektler ekler. Dosyalarınızı okuyamaz veya ağı kullanamazlar.
plugin-install = Kur…
plugin-install-hint = Bir .wasm dosyası seçin
plugin-none-installed = Kurulu eklenti yok.
# name is the raw file name; technical-details is the raw file diagnostic.
plugin-file-problem = { $name }: { $technical-details }
# name is the raw manifest name supplied by the plugin.
plugin-status-installed = “{ $name }” eklentisi kuruldu
plugin-status-updated = “{ $name }” eklentisi güncellendi
plugin-effect-menu = Efekt
plugin-effect-menu-empty = Efektler eklentilerden gelir
# technical-details is the raw effect diagnostic, not a translated fragment.
plugin-effect-warning = Bu efekt çalışmıyor: { $technical-details }. Fotoğraf onsuz gösterilir. Fotoğrafı dışa aktarmak için bu katmanı gizleyin.
# name and id are the raw saved effect name and plugin ID.
plugin-effect-missing = { $name } ({ $id })
plugin-error-change-effect = Efekt değiştirilemedi: { $technical-details }
plugin-enabled-hint = Eklentinin kullanılıp kullanılamayacağı
plugin-remove-confirmation = Bu efektli fotoğraflar sonra onsuz gösterilir. Yalnızca katman gizliysa dışa aktarılabilirler.
plugin-remove-confirm = Eklentiyi kaldır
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
plugin-file-filter = Eklentiler
# The raw parameter name passes through unchanged; the slider owns the hint.
plugin-parameter-name = { $name }
# Unstructured app, OS, and task diagnostics remain verbatim technical details.
plugin-error-raw = { $technical-details }
# Structured PluginError kinds. The English text includes the legacy
# ServiceError::Plugin wrapper; payloads remain raw technical details.
plugin-error-not-a-plugin = Eklenti kullanılamıyor: bu, Lumenark için bir eklenti değil
plugin-error-manifest = Eklenti kullanılamıyor: eklentinin açıklaması yanlış: { $technical-details }
plugin-error-too-new = Eklenti kullanılamıyor: eklenti daha yeni bir Lumenark sürümü gerektiriyor
plugin-error-access = Eklenti kullanılamıyor: eklenti, Lumenark'ın izin vermediği bir şeye erişmek istiyor: { $technical-details }
plugin-error-incomplete = Eklenti kullanılamıyor: eklenti eksik: { $technical-details }
plugin-error-damaged = Eklenti kullanılamıyor: eklenti bozuk: { $technical-details }
plugin-error-too-slow = Eklenti kullanılamıyor: eklenti çok uzun sürdü
plugin-error-stopped = Eklenti kullanılamıyor: eklenti bir hatayla durdu: { $technical-details }
