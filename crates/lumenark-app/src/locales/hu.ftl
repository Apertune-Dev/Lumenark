# lumenark: tag = hu
# lumenark: autonym = Magyar
# lumenark: script = Latn
# lumenark: direction = ltr
# lumenark: origin = ai-assisted
# lumenark: review = unreviewed
# lumenark: technical = validated

# The main window title. The product name is not translated.
main-window-title = Lumenark

# The main window title of a development build, which uses its own catalog and
# settings. The suffix tells development builds apart.
main-window-title-development = Lumenark (fejlesztői)

# The title of the app-owned startup error dialog. Native buttons and window
# chrome follow the operating system, not this catalog.
startup-error-title = Lumenark

# The message wrapper of the app-owned startup error dialog.
# { $technical-details } is the raw, untranslated diagnostic of the operating
# system or a library. It is identified as technical details and is never
# claimed as translated.
startup-error-description = A Lumenark bezárásra kényszerült: { $technical-details }

# Application shell and status foundation. Product names, credit names,
# license identifiers, URLs, paths, and raw diagnostics are not translated.
status-ready = Kész
# { $technical-details } is why the graphics card cannot be used.
status-uses-cpu = A lassabb CPU-renderelő használata ({ $technical-details })
status-without-effect = A(z) „{ $name }” effekt nem használható: { $technical-details }
error-folder-open = A mappa megnyitása nem sikerült: { $technical-details }
status-with-technical-details = { $status } — { $technical-details }
app-version = { $version } verzió
settings-label = Beállítások
shortcut-hint = { $action } ({ $shortcut })
menu-settings = Beállítások…
menu-plugins = Bővítmények…
menu-galleries = Galériák…
menu-shared-projects = Megosztott projektek…
menu-import-history = Importálási előzmények…
menu-assistant-changes = Asszisztensek módosításai…
menu-catalog-backup = Katalógus biztonsági mentése…
menu-about = Névjegy…
menu-exit = Kilépés
menu-tooltip = Menü
module-library = Könyvtár
module-develop = Előhívás
module-export = Exportálás
module-print = Nyomtatás
module-export-hint-library = Először válassza ki az exportálandó fényképeket
module-export-hint-photo = Először nyisson meg egy fényképet
about-title = A Lumenark névjegye
about-credits = Készítők
about-license = Licenc:
about-home-page = Honlap
device-lost-saved = A grafikus kártya nem válaszol, és a Lumenark bezárásra kényszerül. A módosítások mentve lettek. Indítsa újra a Lumenarkot.
device-lost-unsaved = A grafikus kártya nem válaszol, és a Lumenark bezárásra kényszerül. Az utolsó módosítások nem menthetők. Indítsa újra a Lumenarkot.
exit-save-error = Az utolsó módosítások nem menthetők: { $technical-details }
status-photo-count = { $count ->
    [one] { $count } fénykép
   *[other] { $count } fénykép
}
status-video-opened = A videó megnyílt az alapértelmezett lejátszóban
error-video-play = A videó lejátszása nem sikerült: { $technical-details }
error-thumbnail-create = A miniatűr létrehozása nem sikerült: { $technical-details }
error-catalog-read = A katalógus olvasása nem sikerült: { $technical-details }
status-other-edits = { $author } is szerkesztette ezt a fényképet. Ezek a módosítások az előzményekben vannak
status-other-edits-assistant = Egy asszisztens is szerkesztette ezt a fényképet. Ezek a módosítások az előzményekben vannak
status-edits-saved-again = A módosítások újra mentésre kerülnek
error-edits-save-retry = A módosítások mentése nem sikerült, újrapróbálkozás: { $technical-details }
status-shared-photo-read-only = Egy megosztott projekt fényképét nem szerkesztheti. Hozzon létre egy virtuális másolatot a szerkesztéshez
error-edits-read = A módosítások olvasása nem sikerült: { $technical-details }
error-soft-proof = A lágy próba ki van kapcsolva: { $technical-details }

# A damaged library. Paths and raw diagnostics are values.
recovery-checking = A könyvtár ellenőrzése…
recovery-repairing = A könyvtár javítása. Ez néhány percig tarthat…
recovery-replacing = A könyvtár megnyitása…
# { $kind } is a stable structured-kind key from BackupErrorInfo. The raw
# branch is an unstructured diagnostic and remains verbatim technical details.
# Every branch keeps the legacy "Details: " wrapper byte-identical.
recovery-reason = { $kind ->
    [restore-from-itself] Részletek: Ez a fájl maga a katalógus. Válasszon biztonsági mentést
    [backup-missing] Részletek: A biztonsági mentés eltűnt: { $path }
    [damaged-copy] Részletek: A másolat eltér az eredeti fájltól
    [catalog-unsupported-version] Részletek: A katalógus séma verziója ({ $found }) újabb, mint a támogatott verzió ({ $supported })
    [catalog-not-found] Részletek: A katalógus nem található ezen az elérési úton: { $path }
    [catalog-in-use] Részletek: A katalógus használatban van
    [catalog-damaged] Részletek: A katalógus sérült: { $technical-details }
   *[raw] Részletek: { $technical-details }
}
recovery-damaged-title = A könyvtár sérült
recovery-damaged-text = A könyvtárat és a módosításokat tartalmazó fájl egy része nem olvasható. A fényképei nem érintettek. A Lumenark megpróbálhatja javítani, és megőrzi a sérült fájlt.
recovery-damaged-open = Javítás nélkül is folytathatja, de fényképek hiányozhatnak, a sérülés súlyosbodhat, és a mostani módosítások elveszhetnek.
recovery-wait = A javításhoz várja meg, amíg az importálások, exportálások és egyéb feladatok befejeződnek.
recovery-repair = Javítás megpróbálása
recovery-show-backups = Biztonsági mentések megjelenítése…
recovery-not-now = Most nem
recovery-close = A Lumenark bezárása
recovery-try-again = Újra
recovery-incomplete-title = A könyvtár csak részben javítható
recovery-saved-photos = { $count ->
    [one] { $count } fénykép menthető.
   *[other] { $count } fénykép menthető.
}
recovery-lost-photos = { $count ->
    [one] Legalább { $count } fénykép elveszett a könyvtárból. A fájlja nem érintett, és újra importálhatja.
   *[other] Legalább { $count } fénykép elveszett a könyvtárból. A fájljaik nem érintettek, és újra importálhatja őket.
}
recovery-lost-edits = { $count ->
    [one] { $count } fénykép visszatér a korábbi módosításokhoz, vagy nincsenek neki.
   *[other] { $count } fénykép visszatér a korábbi módosításokhoz, vagy nincsenek nekik.
}
recovery-lost-others = { $count ->
    [one] Legalább { $count } egyéb bejegyzés elveszett, például az előzmények egy lépése, egy mappa vagy egy kulcsszó.
   *[other] Legalább { $count } egyéb bejegyzés elveszett, például az előzmények lépései, mappák vagy kulcsszavak.
}
recovery-left-projects = A megosztott projektek leválasztásra kerültek, hogy másoknál semmi ne törlődjön. Újra csatlakozhat hozzájuk.
recovery-lost-files = Az elveszett fényképek fájljai
recovery-copy-files = Lista másolása
recovery-backup = A legutolsó jó biztonsági mentés időpontja: { $time }, { $count ->
    [one] { $count } fényképpel.
   *[other] { $count } fényképpel.
}
recovery-no-backup = Nincs jó biztonsági mentés a biztonsági mentések mappájában.
recovery-kept = A sérült fájl megmarad, bármit is választ.
recovery-use-repaired = A javított könyvtár használata
recovery-restore = Ennek a biztonsági mentésnek a visszaállítása
recovery-failed-title = A könyvtár nem javítható
recovery-empty = Üres könyvtárral kezdés…
recovery-empty-title = Üres könyvtárral kezd?
recovery-empty-text = A fényképek a helyükön maradnak, és újra importálhatja őket. Az új könyvtár nem tartalmazza a módosításait, értékeléseit, mappáit és kulcsszavait. A sérült fájl megmarad.
recovery-empty-accept = Üres kezdés
recovery-status-repaired = A könyvtár javítva lett, és nem található veszteség. { $count ->
    [one] { $count } fényképet tartalmaz.
   *[other] { $count } fényképet tartalmaz.
} A sérült fájl megmarad itt: { $path }
recovery-status-replaced = A könyvtár készen áll. A sérült fájl megmarad itt: { $path }

# Settings window, language selector, and literals owned by settings/window.rs.
# Text inside child settings pages is migrated with those pages.
settings-window-title = Beállítások
settings-page-general = Általános
settings-page-appearance = Megjelenés
settings-page-import = Importálás
settings-page-metadata = Metaadatok
settings-page-collaboration = Együttműködés
settings-page-color = Képernyő és nyomtatás
settings-page-pen = Toll és tábla
settings-page-export = Exportálás
settings-page-codecs = Kodekek

# Codec settings. Provider/library names and versions stay raw at call sites.
# Availability and operation use stable domain keys.
codec-availability = { $status ->
    [built-in] Beépített
    [installed] Telepítve
    [fallback] Kompatibilitási tartalék
    [not-offered] Nem ajánlott
   *[missing] Hiányzik
}
codec-operation = { $operation ->
    [opening] Megnyitás
   *[exporting] Exportálás
}
codec-provider-built-in = Beépített
codec-provider-original-file-copy = Eredeti fájl másolata
# { $provider } is a raw technical library name, never translated.
codec-provider-bundled = Mellékelt { $provider }
# This registry hint was historically the same bytes on every OS. Do not
# substitute the Library's intentionally OS-specific HEIC guidance.
codec-missing-heic-registry = A HEIC fényképekhez libheif szükséges HEVC dekóderrel. Fedorán telepítse a libheif-freeworld csomagot az RPM Fusionből; Ubuntun és Debianon a libheif1 és libheif-plugin-libde265 csomagokat. Ezután indítsa újra az alkalmazást
# Known non-missing capability details. Missing guidance reuses the shared
# LibraryMissingCodec messages and their stable MissingCodecKind mapping.
codec-detail = { $detail ->
    [always-available] Mindig elérhető
    [installed] Telepítve
    [jxl-installed] Telepítve. Animáció, CMYK és direkt színek nem támogatottak
    [avif-installed] Telepítve. A 10 bites HDR export a mellékelt kódolót használja
    [avif-fallback] Kompatibilitási tartalék: nem található rendszer AV1 kódoló. A 10 bites HDR export mindig a mellékelt kódolót használja
    [dng-copy] A DNG export az eredeti fájlt másolja
    [not-offered] Ez a művelet nem ajánlott
    [jxl-export-not-offered] A JPEG XL export nem ajánlott
    [heic-export-not-offered] A HEIC export nem ajánlott
    [raw-export-not-offered] A RAW export nem ajánlott; exportáljon JPEG, PNG, TIFF, WebP vagy AVIF formátumba
    [video-opening-not-offered] A videók a fényképek mellett maradnak; más programok játsszák le őket
   *[video-export-not-offered] A videó export nem ajánlott
}
codec-format-video = Videó
# The legacy English description contains literal backslash-n sequences, not
# newline characters. The Fluent string literals preserve those exact bytes.
codec-settings-description = A JPEG, PNG, TIFF és RAW fényképek beépítettek. A HEIC, AVIF, WebP és JPEG XL a számítógépre telepített kodek könyvtárakat használja, így a megnyitható formátumok a telepítettektől függenek. Az Apple ProRAW saját JPEG XL dekóderrel rendelkezik a Lumenarkban, és nem igényel libjxl-t. Egy kodek telepítése után nyomja meg az Újravizsgálás gombot.
codec-settings-rescan = Újravizsgálás
codec-settings-rescan-hint = A kodek könyvtárak újratöltése, például egy telepítés után
codec-settings-rescan-status = A kodek könyvtárak újravizsgálva
codec-settings-format-header = Formátum
codec-settings-operation-header = Művelet
codec-settings-status-header = Állapot
codec-settings-provider-header = Szolgáltató és útmutató
settings-page-backup = Biztonsági mentés
settings-page-ai = MI
settings-page-plugins = Bővítmények
settings-page-shortcuts = Gyorsbillentyűk
settings-metadata-creator = Készítő és szerzői jog
settings-metadata-custom-fields = Egyéni mezők
settings-metadata-custom-templates = Egyéni mezők sablonjai
settings-metadata-sidecars = XMP oldalfájlok
settings-color-screen = A képernyő színei
settings-color-hdr = Nagy dinamikatartomány
settings-color-soft-proof = Lágy próba
settings-export-defaults-hint = Ezek ugyanazok a választások, mint az Exportálásban. Minden preset nélküli exportálásnál használatosak.
language-title = Nyelv
language-system-default = Rendszer alapértelmezett
catalog-label-source = { $autonym } · Forrás
catalog-label-ai-draft = { $autonym } · MI vázlat
catalog-label-ai-assisted-reviewed = { $autonym } · MI-asszisztált · ellenőrzött
catalog-label-unreviewed = { $autonym } · Ellenőrizetlen
catalog-label-reviewed = { $autonym } · Ellenőrzött
language-catalog-not-loaded = A(z) „{ $requested }” katalógus nem tölthető be.
language-explicit-fallback = A(z) „{ $requested }” nem érhető el; a(z) { $active-name } ({ $active-tag }) használata.
language-explicit-matched = A(z) „{ $requested }” egyezik a(z) { $active-name } ({ $active-tag }) katalógussal.
language-system-fallback = Egyik rendszer nyelv sem egyezik telepített katalógussal; a(z) { $active-name } ({ $active-tag }) használata.
# The button opens the folder where users put language files.
language-open-folder = Nyelvi mappa megnyitása
language-open-folder-hint = Helyezze a nyelvi fájlokat (.ftl) ebbe a mappába egy nyelv hozzáadásához vagy javításához, majd válassza újra a nyelvet
language-progress = { $translated } / { $total } szöveg lefordítva. A többihez az angol használatos.
# { $file } is the name of a language file, and { $technical-details } the untranslated reason.
language-file-broken = A(z) „{ $file }” nem használható: { $technical-details }
language-file-says-english = A(z) „{ $file }” még mindig angolként azonosítja magát. Módosítsa a tetején a „# lumenark:” kezdetű sorokat
language-file-right-to-left = A(z) „{ $file }” nem használható: a Lumenark még nem tud jobbról balra író szöveget megjeleníteni
language-file-outdated = { $count ->
    [one] A(z) „{ $file }” 1 olyan szöveget tartalmaz, amely nem illik ehhez a Lumenark verzióhoz. Ehhez az angol használatos.
   *[other] A(z) „{ $file }” { $count } olyan szöveget tartalmaz, amelyek nem illenek ehhez a Lumenark verzióhoz. Ezekhez az angol használatos.
}
language-system-effective = Tényleges nyelv: { $active-name } ({ $active-tag }).
settings-profiles-title = Beállítás profil
settings-profiles-description = Különböző beállításkészletek, például otthonra és stúdióba.
settings-start-with = Indítás ezzel
settings-show-filmstrip = A filmszalag megjelenítése a fénykép alatt
settings-read-ahead = A következő és előző fénykép előzetes beolvasása
settings-read-ahead-hint = Gyorsabban nyílnak meg, de akár 1 GB memóriát igényelnek
settings-histogram = Hisztogram
histogram-brightness = Fényerő
settings-show-photo-map = Térkép megjelenítése a helyadattal rendelkező fényképekhez
settings-map-privacy = A térkép az OpenStreetMap-ről származik, amely láthatja, melyik területet nézi. Térkép nélkül a Lumenark nem kapcsolatba lép vele, és továbbra is megjeleníti a koordinátákat és a helyet.
settings-restore-panel-layout = Panxelrendezés visszaállítása
settings-restore-panel-layout-hint = A fénykép melletti panelek visszahelyezése az eredeti helyükre
status-panels-restored = A panelek visszakerültek az eredeti helyükre
settings-interface-title = Felület
settings-reset-interface = Felület visszaállítása…
settings-reset-interface-hint = Visszatérés ahhoz, ahogy a Lumenark az első indításkor kinézett
settings-reset-confirmation = Ez visszaállítja a témát, a szövegméretet, a paneleket és méreteiket, a filmszalagot, a hisztogramot, a miniatűrök méretét, a Lumenark indítási viselkedését és a nyelvet Rendszer alapértelmezettre. A nem mentett téma módosítások elvesznek.
settings-reset-preserved = A fényképek, módosítások, mentett témák, beállítás profilok, gyorsbillentyűk és minden egyéb beállítás megmarad.
settings-reset-confirm = Visszaállítás
dialog-cancel = Mégse
status-interface-reset = A felület úgy néz ki, mint kezdetben
settings-import-description = Mit javasoljon a fényképek importálásakor. Minden alkalommal módosíthatja.
settings-import-photos = Fényképek importálása
settings-new-raw = Új RAW fényképek
settings-sharpen-new-raw = Élesítéssel és zajcsökkentéssel kezdés
settings-sharpen-new-raw-hint = A fényképezőgépek is ezt teszik a JPEG fényképeikkel. A zajcsökkentés az ISO értéktől függ. A már könyvtárban lévő fényképek nem változnak.
settings-correct-lens-new-raw = Korrigált objektívvel kezdés
settings-correct-lens-new-raw-hint = Az objektív adatbázist vagy a fényképbe mentett adatokat használja. A már könyvtárban lévő fényképek nem változnak.
settings-watched-folder = Figyelt mappa
settings-files = Fájlok
settings-tethered-sessions = Tethered munkamenetek

# Settings profiles. Profile names, setting names, paths, and missing-item
# diagnostics are values, not translated fragments.
profile-save-as-menu = Mentés profilként…
profile-none = Nincs
profile-selected-changed = { $name } (módosítva)
profile-no-profiles = Még nincsenek profilok
profile-save-as = Mentés másként…
profile-save-as-hint = Minden beállítás és a panelek elrendezésének mentése név alatt
profile-import = Importálás…
profile-import-hint = Profil hozzáadása fájlból és használata
profile-undo-switch = Váltás visszavonása
profile-undo-switch-hint = Az előző beállítások visszaállítása
profile-always-start = Mindig ezzel a profillal induljon
profile-always-start-hint = A beállítások módosításai csak a profil frissítésekor maradnak meg
profile-name-hint = Név
profile-rename = Átnevezés
profile-rename-menu = Átnevezés…
profile-replace = Csere
profile-save = Mentés
status-profile-previous-restored = Az előző beállítások visszaállítva
status-profile-renamed = A profil átnevezve erre: „{ $name }”
status-profile-deleted = A(z) „{ $name }” profil törölve
status-profile-start-with = A Lumenark a(z) „{ $name }” profillal indul
status-profile-start-last = A Lumenark az utolsó beállításokkal indul
error-profile-use = A profil használata nem sikerült: { $technical-details }
profile-rejected-settings = A Lumenark ezen verziója nem tudja használni: { $names }
error-profile-save = A profil mentése nem sikerült: { $technical-details }
status-profile-applied = A(z) „{ $name }” beállításai használatban
status-profile-saved = A(z) „{ $name }” profil mentve
error-profiles-save = A profilok mentése nem sikerült: { $technical-details }
status-profile-exported = Exportálva ide: { $path }
error-profile-export = A profil exportálása nem sikerült: { $technical-details }
error-profile-import = A profil importálása nem sikerült: { $technical-details }
status-profile-imported = A(z) „{ $name }” profil importálva
profile-import-missing-header = Ezen a számítógépen nincs, így a saját beállítása marad:
# Settings-profile import missing-path problems. { $kind } is the stable
# MissingPathKind key selecting the branch; { $path } is the raw user path,
# never translated. Each branch renders "{label}: { $path }" byte-identical
# to the previous services Display format.
profile-import-missing-path = { $kind ->
    [screen-profile] A képernyő színprofilja: { $path }
    [soft-proof-profile] Profil a lágy próbához: { $path }
    [export-color-profile] Színprofil az exportálásokhoz: { $path }
    [export-folder] Mappa az exportálásokhoz: { $path }
    [import-folder] Mappa az importálásokhoz: { $path }
    [watched-folder] Figyelt mappa: { $path }
    [watched-destination] A figyelt mappa fényképeinek mappája: { $path }
    [tether-folder] Mappa a tetheringhez: { $path }
   *[profile-import-missing-path-raw] { $path }
}
profile-update = Frissítés
profile-update-hint = A jelenlegi beállítások mentése a(z) „{ $name }” profilba
profile-update-disabled-hint = A beállítások megegyeznek a profillal
profile-more = Több
profile-export-menu = Exportálás…
profile-export-hint = Mentse fájlként egy másik számítógépre. Tartalmazza a készítői és szerzői jogi szövegeit, valamint a mappák neveit, de a biztonsági mentések beállításait nem
profile-delete = Törlés
profile-delete-hint = A jelenlegi beállítások változatlanok maradnak
profile-file-filter = Beállítás profilok

# Common black-point, soft-proof, and watermark controls. ICC/RGB/CMYK and
# "version 4" are technical tokens. Enum keys are stable app-side values.
settings-black-point-compensation = Feketepont-kompenzáció
settings-black-point-compensation-hint = Kissé világosabbá teszi az árnyékokat, mert egyetlen nyomat sem olyan sötét, mint egy képernyő. Nélküle a nagyon sötét árnyékok részletei elvesznek. Az újabb profilok (4-es verzió) perceptuális táblái mindig ezt teszik.
settings-soft-proof-enabled = A fénykép megjelenítése nyomtatott állapotban
settings-soft-proof-no-profile = Profil: Nincs profil
settings-soft-proof-profile = Profil: { $file-name }
settings-soft-proof-profile-hint = A nyomtató és a papír ICC profilja, RGB vagy CMYK esetén
file-filter-color-profiles = Színprofilok
settings-soft-proof-intent = Cél
rendering-intent = { $intent ->
   *[perceptual] Perceptuális
    [relative-colorimetric] Relatív kolorimetrikus
}
settings-gamut-warning = Színterjedelem figyelmeztetés
settings-gamut-warning-hint = A nyomtató által nem reprodukálható színek kiemelése.
settings-watermark-enabled = Vízjel exportáláskor
settings-watermark-enabled-hint = Minden exportálásra alkalmazva. Egy projekt vízjele felülírja ezt.
settings-watermark-text = Szöveg
settings-watermark-position = Pozíció
settings-watermark-size = Méret
settings-watermark-size-value = A szélesség { $scale }%-a
settings-watermark-opacity = Átlátszatlanság
settings-watermark-color = Szín
watermark-position = { $position ->
   *[top-center] Felül középen
    [top-left] Balra felül
    [top-right] Jobbra felül
    [center-left] Balra középen
    [center] Középen
    [center-right] Jobbra középen
    [bottom-left] Balra alul
    [bottom-center] Alul középen
    [bottom-right] Jobbra alul
}
watermark-color = { $color ->
   *[white] Fehér
    [black] Fekete
}

# Assistant and before/after compare feedback. Zero uses a separate complete
# message because English plural rules have no numeric zero category.
status-assistant-changed-library = Egy asszisztens módosította a könyvtárat
status-assistant-changed = { $count ->
    [one] Egy asszisztens módosított egy fényképet
   *[other] Egy asszisztens { $count } fényképet módosított
}
status-assistant-edited-photo = { $author } szerkesztette ezt a fényképet. Visszavonhatja
status-assistant-edited-photo-default = Egy asszisztens szerkesztette ezt a fényképet. Visszavonhatja
error-assistant-read-edits = A máshol végzett módosítások olvasása nem sikerült: { $technical-details }
error-edited-elsewhere = A fényképet egyidejűleg máshol is szerkesztették
settings-assistants-title = Asszisztensek
settings-assistants-description = Az MCP-vel rendelkező asszisztensek, például a Claude, importálhatnak fényképeket, kereshetnek a könyvtárban, értékelhetnek és szerkeszthetnek fényképeket. Ez akkor is működik, amikor a Lumenark nyitva van.
settings-assistants-allow-changes = Módosítások engedélyezése
settings-assistants-allow-changes-hint = Az asszisztensek soha nem törölhetnek fényképeket és nem módosíthatják az eredeti fájlokat
settings-assistants-install-instructions = Adja hozzá ezt az asszisztens MCP beállításaihoz, és indítsa újra:
action-copy = Másolás
status-assistant-settings-copied = Az asszisztens beállításai másolva
settings-assistants-privacy = Az asszisztensek elküldhetik a látottakat a szolgáltatójuknak, beleértve a fényképek előnézeteit is.
settings-assistants-show-changes-hint = Mit tettek az asszisztensek ebben a könyvtárban
settings-assistants-show-changes = Módosítások megjelenítése…
status-compare-on = Előtte/utána összehasonlítás be — húzza az elválasztót
status-compare-off = Előtte/utána összehasonlítás ki

# Opening photos and reports. Paths, filenames, preset names, author/field
# names, and raw diagnostics are values. Report keys are stable app values.
file-filter-photos = Fényképek
error-open-photo = A fénykép megnyitása nem sikerült: { $technical-details }
status-opening-photo = { $path } megnyitása…
status-needs-original = Ez az eredetit igényli, amely egy másik számítógépen van, és még nincs itt
error-open-image = A kép megnyitása nem sikerült: { $technical-details }
status-photo-loaded = Betöltve: { $filename } ({ $width }x{ $height })
status-photo-loaded-foreign-edits = Betöltve: { $filename } ({ $width }x{ $height }). Idegen módosítások találhatók: { $fields }. A támogatott globális mezők importálásra kerülnek, ha kompatibilisek
opening-report-title = { $report-kind ->
   *[develop] Előhívási kompatibilitás ennek: { $filename }
    [combined] Importálási jelentések ennek: { $filename }
    [comments] Megjegyzés importálási problémák ennek: { $filename }
}
status-project-preset-applied = A(z) "{ $preset-name }" projekt preset alkalmazva
error-open-compare-photo = Az összehasonlító fénykép megnyitása nem sikerült: { $technical-details }
dialog-edits-save-confirm = Az utolsó módosítások nem menthetők: { $technical-details }{"\u000A\u000A"}Folytatja és elveszíti őket?
error-file-missing = A fájl hiányzik, vagy a meghajtója nincs csatlakoztatva: { $path }
error-photo-missing = A fénykép hiányzik, vagy a meghajtója nincs csatlakoztatva
error-file-changed = A fájlt egy másik program módosította az importálás után: { $path }
error-project-folder-not-found = A(z) „{ $project }” projekt lemezen lévő mappája nem található: { $path }. Csatlakoztassa a meghajtóját, vagy válasszon másik mappát a projekt beállításaiban
error-image-not-in-catalog = A fénykép nincs a katalógusban: { $image }

# Structured service errors: file operations, backup, destination, camera, and
# import/job state. Paths, camera names, and version numbers are values.
error-backup-missing = A biztonsági mentés eltűnt: { $path }
error-restore-from-itself = Ez a fájl maga a katalógus. Válasszon biztonsági mentést
error-damaged-copy = A másolat eltér az eredeti fájltól
error-would-overwrite-original = Eredeti kép felülírásának megtagadása: { $path }
error-destination-exists = A célfájl már létezik: { $path }
error-destination-required = A fényképezőgépen vagy memóriakártyán lévő fényképeket egy mappába kell másolni
error-folder-missing = Ez a mappa nem létezik: { $path }
error-source-missing = A forrásmappa hiányzik, vagy a meghajtója nincs csatlakoztatva: { $path }
error-destination-missing = A célmappa hiányzik, vagy a meghajtója nincs csatlakoztatva: { $path }
error-copy-changed = A könyvtár tartalmazza ezt a fényképet, de a fájlja hiányzik vagy módosult: { $path }
error-camera-locked = A fényképezőgép nem mutat fényképeket. Oldja fel a zárat, és engedélyezze a fájlokhoz való hozzáférést, ha kéri
error-camera-in-use = Egy másik program használja a fényképezőgépet. Zárja be a fényképeit megjelenítő programokat, majd csatlakoztassa újra
error-camera-not-allowed = A rendszer nem engedélyezi a fényképezőgéphez való hozzáférést
error-camera-disconnected = A fényképezőgép kapcsolata megszakadt
error-camera-missing = Ez a fényképezőgép nincs csatlakoztatva: { $camera }. Csatlakoztassa és kapcsolja be, majd folytassa
error-photo-not-on-camera = A fénykép már nincs a fényképezőgépen
error-job-missing = Ez az importálás már nem létezik
error-job-running = Ez az importálás már fut
error-job-not-startable = Ez az importálás befejeződött
error-job-version = Ezt az importálást az alkalmazás egy másik verziója tárolta ({ $version } formátum)

# Remaining structured service errors. Paths, preset/camera names, and
# pre-formatted numbers are values. { $technical-details } is the raw,
# untranslated diagnostic payload of a mixed variant; it is identified as
# technical details and is never claimed as translated.
error-still-shared = A projekt még megosztott
error-no-camera-jpeg = Ennek a fényképnek nincs fényképezőgépes JPEG-je
error-destination-on-camera = A célmappa egy fényképezőgépen vagy memóriakártyán van
error-camera-not-watchable = Csak mappák figyelhetők, fényképezőgépek nem
error-relative-destination = A célmappának teljes elérési útra van szüksége
error-nested-rule = Egy intelligens mappa nem alapulhat egy másik intelligens mappán
error-no-repair-source = Nincs más, elég nagy része a fényképnek. Használjon kisebb méretet
error-repair-not-found = A javítás már nem létezik
error-unknown-denoise-network = A fénykép zaját az alkalmazás egy újabb verziójával távolították el
error-cancelled = Megszakítva
error-no-subject = Ott nem emelkedik ki téma. Rajzolja közelebb a keretet köré, vagy használja az ecsetet
error-no-people = Ez nem található a fényképen. Az embereknek elég nagynak és láthatónak kell lenniük
error-no-faces = Nem találhatók arcok a fényképen. Elég nagynak és láthatónak kell lenniük
error-no-sky = Nem található égbolt ezen a fényképen. Használja az ecsetet vagy egy átmenetet
error-lens-profile-library-full = Az objektív profil könyvtár elérte a fájl- vagy dekódolt méretkorlátját
error-no-lines = Nincs elég tiszta vonal. Rajzoljon néhányat falak vagy élek mentén
error-nothing-to-group = Nincsenek csoportosítandó rétegek
error-reimport-changed = Az oldalfájl vagy a katalógus állapota megváltozott az újraimportálás előnézete után: { $path }. Nézze meg újra az előnézetet
error-file-of-other-photo = Ez a fájl a könyvtár egy másik fényképéhez tartozik: { $path }
error-different-file = Ez nem ugyanaz a fénykép, mert a tartalma különbözik: { $path }
error-different-kind = Egy RAW fájl és egy másik formátum nem helyettesítheti egymást: { $path }
error-preset-missing = A(z) "{ $preset }" előhívási preset már nem létezik
error-camera-ambiguous = Több fényképezőgép is csatlakoztatva van ebből a modellből: { $camera }. Csak a megfelelőt csatlakoztassa
error-not-a-brush = A(z) { $index }. maszk komponens nem ecset
error-mask-index-out-of-bounds = A(z) { $index } maszk komponens index a határokon kívül esik
error-layer-not-found = Réteg nem található: { $layer }
error-not-a-group = A(z) { $layer } réteg nem csoport
error-merged-not-added = Az egyesített fénykép mentve lett, de nem adható hozzá a könyvtárhoz: { $technical-details } ({ $path })
error-camera-reported = A fényképezőgép hibát jelzett: { $technical-details }
error-job-store = Az importálás előrehaladása nem tárolható: { $technical-details }
error-job-damaged = Ennek az importálásnak a fájlja sérült: { $technical-details }
error-network = Az MI hálózat hibája: { $technical-details }
# Layer-template file problems. problem-kind selects the branch; problem-index,
# problem-name-debug (Rust {:?} format), problem-version, problem-expected,
# mask-kind, mask-width, and mask-height are raw payloads; technical-details is
# the raw wrapped diagnostic. The wrapper prefix "The template file cannot be
# used: " matches the previous ServiceError Display. The problem() prefix
# "template {index} {name:?}: " is baked into each applicable branch,
# byte-identical to the previous flattened strings.
error-template-file = A sablonfájl nem használható: { $problem-kind ->
    [no-templates-to-export] nincsenek exportálandó sablonok
    [export-serialization] { $technical-details }
    [import-json-parse] { $technical-details }
    [import-deserialization] { $technical-details }
    [not-json-object] a fájl nem JSON objektum
    [no-valid-format] a fájlnak nincs érvényes formátuma
    [wrong-file-kind] ez egy másik típusú fájl
    [no-valid-version] a fájlnak nincs érvényes verziója
    [unsupported-version] nem támogatott rétegsablon fájl verzió: { $problem-version }; várt: { $problem-expected }
    [no-template-array] a fájlnak nincs sablon tömbje
    [no-templates] a fájl nem tartalmaz sablonokat
    [template-not-object] a(z) { $problem-index }. sablon nem JSON objektum
    [template-unknown-fields] a(z) { $problem-index }. sablonnak ismeretlen vagy hiányzó mezői vannak
    [name-empty-or-whitespace] { $problem-index }. sablon { $problem-name-debug }: a név üres vagy körülötte szóközök vannak
    [source-size-invalid] { $problem-index }. sablon { $problem-name-debug }: a forrás méretének végesnek és pozitívnak kell lennie
    [mask-image] { $problem-index }. sablon { $problem-name-debug }: { $mask-kind ->
        [no-image] egy téma maszknak nincs képe
        [not-an-object] egy téma maszk képe nem objektum
        [no-valid-width] egy téma maszknak nincs érvényes szélessége
        [no-valid-height] egy téma maszknak nincs érvényes magassága
        [invalid-dimensions] érvénytelen téma maszk méretek: { $mask-width }×{ $mask-height }
        [no-valid-runs] egy téma maszknak nincsenek érvényes futásai
        [incomplete-run] egy téma maszknak hiányos futása van
        [invalid-value] egy téma maszknak érvénytelen értéke van
        [invalid-run-length] egy téma maszknak érvénytelen futáshossza van
        [too-large] egy téma maszk túl nagy
        [runs-dont-match-dimensions] egy téma maszk futásai nem egyeznek a méreteivel
        [expanded-masks-too-large] a kibontott maszkok túl nagyok
        [expanded-masks-exceed-limit] a kibontott téma maszkok meghaladják a 64 MiB-t
       *[mask-image-raw] { $technical-details }
    }
    [edit-graph-parse] { $problem-index }. sablon { $problem-name-debug }: { $technical-details }
    [settings-outside-layers] { $problem-index }. sablon { $problem-name-debug }: a szerkesztési gráf beállításokat tartalmaz a rétegveremen kívül
    [no-layers] { $problem-index }. sablon { $problem-name-debug }: a sablon nem tartalmaz rétegeket
    [layer-count-mismatch] { $problem-index }. sablon { $problem-name-debug }: a rétegek száma nem egyezik a szerkesztési gráffal
    [edit-graph-validation] { $problem-index }. sablon { $problem-name-debug }: { $technical-details }
   *[template-file-raw] { $technical-details }
}
error-look-file = A(z) „{ $name }” nem használható: { $technical-details }
error-lens-profile-file = A(z) „{ $name }” nem használható objektív profilként: { $technical-details }
error-invalid-parameter = Érvénytelen paraméter: { $technical-details }

# UI-displayed ImageError variants. Paths, format/operation names, and
# pre-formatted numbers are values. { $technical-details } is the raw,
# untranslated diagnostic payload of a mixed variant; it is identified as
# technical details and is never claimed as translated. Only variants with a
# verified mapper-routed UI display path are mapped; internal/log-only/MCP-only
# diagnostics keep the raw fallback. error-image-raw is displayed through the
# ServiceError::Merge delegation (MergeError::Image first-phase);
# ServiceError::Image does not display Raw directly today.
error-image-decode = A kép dekódolása nem sikerült itt: { $path }: { $technical-details }
error-image-heif = A megnyitás nem sikerült: { $path }: { $technical-details }
error-image-codec = A(z) { $operation } { $format } nem sikerült itt: { $path }: { $technical-details }
error-image-unsupported-format = Nem támogatott képformátum: { $format }
error-image-lens-correction = Az objektívkorrekció a támogatott numerikus tartományon kívül esik
error-image-io = IO hiba: { $technical-details }
error-image-invalid-dimensions = Érvénytelen képméretek: { $width }x{ $height }
error-image-raw = A RAW fájl olvasása nem sikerült: { $path }: { $technical-details }

# UI-displayed MergeError variants. { $name } is the file name only, with the
# same file_name fallback as the previous Display (merge.rs:101-103), so the
# output stays byte-identical. { $technical-details } is the raw, untranslated
# diagnostic payload of a mixed variant. Only variants with a verified
# mapper-routed UI display path are mapped; Cancelled keeps the raw fallback
# because the app guard at merge_window.rs:210-212 discards the error when the
# same progress object is cancelled and shows library-status-merging-stopped
# instead. MergeError::Image delegates to the ImageError messages above.
error-merge-count = Válasszon 2 és { $count } közötti fényképet
error-merge-not-raw = Csak RAW fényképek egyesíthetők. A(z) { $name } nem az
error-merge-other-camera = A(z) { $name } másik fényképezőgépről származik
error-merge-other-size = A(z) { $name } mérete más
error-merge-unknown-exposure = A(z) { $name } nem mondja meg, hogyan volt exponálva
error-merge-other-scene = A(z) { $name } mást mutat, mint a többi fénykép
error-merge-same-exposure = A fényképek expozíciója azonos
error-merge-other-focal-length = A(z) { $name } másik gyújtótávolsággal készült
error-merge-no-overlap = A(z) { $name } nem fed át eléggé a többi fényképpel
error-merge-moved = A fényképek nem illenek össze. A fényképezőgép elképzelhető, hogy máshová mozdult közöttük
error-merge-write = Az egyesített fénykép nem menthető: { $technical-details }

# UI-displayed CatalogError variants. { $path } and { $name } are raw values;
# { $found } and { $supported } are pre-formatted numbers; { $technical-details }
# is the raw, untranslated diagnostic payload of a mixed variant. Only variants
# with a verified mapper-routed UI display path are mapped; AlreadyExists,
# InUse, Io, and Audit keep the raw fallback. The five custom-metadata variants
# stay owned by the custom-metadata messages. CatalogError::Edits(CoreError)
# messages bake in the "Cannot read or write edits: " wrapper prefix.
error-catalog-database = Adatbázis hiba: { $technical-details }
error-catalog-not-found = A katalógus nem található ezen az elérési úton: { $path }
error-catalog-unsupported-version = A katalógus séma verziója ({ $found }) újabb, mint a támogatott verzió ({ $supported })
error-catalog-name-exists = A(z) { $name } név már használatban van itt
error-catalog-entry-not-found = Mappa vagy kulcsszó nem található a katalógusban
error-catalog-inside-itself = Semmi sem mozgatható önmagába
error-catalog-smart-folder = Egy intelligens mappa a szabályának megfelelő fényképeket tartalmazza, semmi mást
error-catalog-project-nesting = Egy projektnek a legfelső szinten kell maradnia, nem mozgatható mappába
error-catalog-rule = Egy intelligens mappa szabályának olvasása vagy írása nem lehetséges: { $technical-details }
error-catalog-invalid-keyword = Egy kulcsszónak /-t nem tartalmazó névre van szüksége
error-catalog-damaged = A katalógus sérült: { $technical-details }
error-catalog-invalid-comment = Érvénytelen megjegyzés: { $technical-details }
error-catalog-edits-serialization = A módosítások olvasása vagy írása nem lehetséges: Szerializációs hiba: { $technical-details }
error-catalog-edits-unsupported-edit-version = A módosítások olvasása vagy írása nem lehetséges: A módosítások { $found } formátumverziót használnak, de ez az alkalmazás legfeljebb a(z) { $supported } verziót támogatja
error-catalog-edits-unsupported-capture-time-version = A módosítások olvasása vagy írása nem lehetséges: A rögzítési idő részletei { $found } verziót használnak, de ez az alkalmazás a(z) { $supported } verziót támogatja
error-catalog-edits-invalid-capture-time-details = A módosítások olvasása vagy írása nem lehetséges: Érvénytelen rögzítési idő részletek: { $technical-details }

# UI-displayed CoreError variants arriving through ServiceError::Template(CoreError).
# These messages bake in the "The template cannot be used: " wrapper prefix.
# Only Serialization and UnsupportedEditVersion have verified mapper-routed UI
# paths (layer_templates.rs:339, :429, :492); all other inner variants keep the
# raw fallback.
error-template-serialization = A sablon nem használható: Szerializációs hiba: { $technical-details }
error-template-unsupported-edit-version = A sablon nem használható: A módosítások { $found } formátumverziót használnak, de ez az alkalmazás legfeljebb a(z) { $supported } verziót támogatja

# UI-displayed PeopleError variants. PeopleError has a single variant,
# Model(String): the outer structure maps here and { $technical-details } is
# the raw, untranslated payload string, identified as technical details and
# never claimed as translated. Only variants with a verified mapper-routed UI
# display path are mapped (develop/people_tool.rs:261,
# develop/repair_search.rs:332, develop/area_tools.rs:428,
# develop/layer_templates.rs:460, all via show_task_error); the services-side
# batch template path (develop/layer_template.rs:832-834) is log-only and
# stays raw.
error-people-model = A fénykép keresése nem sikerült: { $technical-details }

# Enlargement and progress of prints. "Print" is the module that puts photos on
# pages, for a printer or a PDF file. Paths and printer names are values.
print-enlarge = Nagyítás MI-vel
print-enlarge-hint = A nyomatnál kevesebb pixellel rendelkező fényképek új részleteket kapnak egy hálózattól ezen a számítógépen, akár a szélesség négyszereséig. Másodpercekig tart fényképenként grafikus kártyával, és percekig anélkül. Az előnézet nem mutatja
print-enlarge-count = { $count ->
    [one] { $count } fénykép nagyítása
   *[other] { $count } fénykép nagyítása
}
print-enlarge-none = Minden fényképnek elég pixele van ehhez a nyomathoz
print-progress-photo = { $current }. fénykép a(z) { $total } összesből
print-progress-photo-part = { $current }. fénykép a(z) { $total } összesből, { $percent }%
print-progress-pages = Az oldalak előkészítése
print-cancel = Mégse
print-cancel-hint = Leállítás nyomtatás vagy fájl írása nélkül
# A button in the status bar. It stops preparing the current print.
print-stop = Nyomtatás leállítása
print-stopping = Leállítás…
status-print-saved = Mentve ide: { $path }
status-print-sent = Elküldve ide: { $printer }
status-print-stopped = A nyomtatás leállítva
error-print = A nyomtatás nem sikerült: { $technical-details }
error-printer-list = A nyomtatók listázása nem sikerült: { $technical-details }
# The question when the app is closed while a print is prepared.
closing-print-title = Egy nyomat még előkészítés alatt áll
closing-print-waiting = A Lumenark a nyomat után zár be
closing-print-hint = Ha most állítja le, semmi sem nyomtatódik vagy mentődik.

# Backup, restore, add-on reports, and Backup-owned closing dialogs. Paths,
# filenames, backup/add-on names, timestamps, and diagnostics are raw values.
backup-window-title = Katalógus biztonsági mentések
backup-content = Egy biztonsági mentés tartalmazza a könyvtárat, az összes módosítást, presetet és beállítást. Továbbá az importált lookokat, kamera- és objektív profilokat, bővítményeket és a kiválasztott színprofilokat, de magukat a fényképeket nem.
backup-file-filter-catalogs = Katalógusok
# { $interval } is a stable BackupInterval key.
backup-interval-name = { $interval ->
    [always] Minden alkalommal
    [daily] Naponta egyszer
    [weekly] Hetente egyszer
   *[never] Soha
}
backup-interval-hint = Csak akkor, ha valami változott az utolsó biztonsági mentés óta
# { $kind } is a stable BackupKind key.
backup-kind-name = { $kind ->
    [on-exit] Bezáráskor
    [manual] Kézi
    [before-restore] Visszaállítás előtt
   *[before-update] Frissítés előtt
}
# { $kind } is a stable AddOnKind key.
backup-add-on-kind-name = { $kind ->
    [look] Look
    [camera-profile] Kamera profil
   *[plugin] Bővítmény
}
# { $size } is the raw numeric readout, formatted before localization.
backup-size-kilobytes = { $size } KB
backup-size-megabytes = { $size } MB
backup-ask-when-closing = Kérdezzen bezáráskor
backup-ask-me = Kérdezzen meg
backup-and-keep = és megtartás
backup-keep-hint = A régiebbek törlődnek, kivéve azokat, amelyeket itt hoz létre
backup-folder-button = Mappa…
backup-folder-hint = Válasszon egyet egy másik meghajtón, arra az esetre, ha ez meghibásodna
backup-default-folder = Alapértelmezett
backup-back-up-now = Biztonsági mentés most
backup-no-backups = Nincsenek biztonsági mentések ebben a mappában.
backup-restore-button = Visszaállítás…
backup-restore-from-file = Visszaállítás fájlból…
backup-restore-from-file-hint = Például egy másik számítógépre költözés után
backup-restore-page-button = Biztonsági mentés visszaállítása…
backup-progress = A katalógus biztonsági mentése…
backup-restoring-progress = A katalógus visszaállítása…
backup-update-progress = A könyvtár biztonsági mentése a frissítés előtt…
backup-status-backed-up = Biztonsági mentés ide: { $path }
backup-status-updated = A könyvtár frissítve lett ehhez a verzióhoz. A biztonsági mentés itt van: { $path }
backup-close-hub-recovery = Mentse a Hub helyreállítási kódját, mielőtt bezárja a Lumenarkot
backup-catalog-restore-hint = Állítson vissza egy biztonsági mentést a folytatáshoz. A sérült katalógus megmarad.
# Error messages use stable structured-kind keys. The raw branch is an
# unstructured diagnostic and remains verbatim technical details. Path,
# version, and diagnostic arguments are raw values, never translated prose.
backup-error-update = { $kind ->
    [restore-from-itself] Ez a fájl maga a katalógus. Válasszon biztonsági mentést
    [backup-missing] A biztonsági mentés eltűnt: { $path }
    [damaged-copy] A másolat eltér az eredeti fájltól
    [catalog-unsupported-version] A katalógus séma verziója ({ $found }) újabb, mint a támogatott verzió ({ $supported })
    [catalog-not-found] A katalógus nem található ezen az elérési úton: { $path }
    [catalog-in-use] A katalógus használatban van
    [catalog-damaged] A katalógus sérült: { $technical-details }
   *[raw] { $technical-details }
}
backup-error-closing = { $kind ->
    [restore-from-itself] Ez a fájl maga a katalógus. Válasszon biztonsági mentést
    [backup-missing] A biztonsági mentés eltűnt: { $path }
    [damaged-copy] A másolat eltér az eredeti fájltól
    [catalog-unsupported-version] A katalógus séma verziója ({ $found }) újabb, mint a támogatott verzió ({ $supported })
    [catalog-not-found] A katalógus nem található ezen az elérési úton: { $path }
    [catalog-in-use] A katalógus használatban van
    [catalog-damaged] A katalógus sérült: { $technical-details }
   *[raw] { $technical-details }
}
backup-error-create = { $kind ->
    [restore-from-itself] A katalógus biztonsági mentése nem sikerült: Ez a fájl maga a katalógus. Válasszon biztonsági mentést
    [backup-missing] A katalógus biztonsági mentése nem sikerült: A biztonsági mentés eltűnt: { $path }
    [damaged-copy] A katalógus biztonsági mentése nem sikerült: A másolat eltér az eredeti fájltól
    [catalog-unsupported-version] A katalógus biztonsági mentése nem sikerült: A katalógus séma verziója ({ $found }) újabb, mint a támogatott verzió ({ $supported })
    [catalog-not-found] A katalógus biztonsági mentése nem sikerült: A katalógus nem található ezen az elérési úton: { $path }
    [catalog-in-use] A katalógus biztonsági mentése nem sikerült: A katalógus használatban van
    [catalog-damaged] A katalógus biztonsági mentése nem sikerült: A katalógus sérült: { $technical-details }
   *[raw] A katalógus biztonsági mentése nem sikerült: { $technical-details }
}
backup-error-list = { $kind ->
    [restore-from-itself] A biztonsági mentés mappa olvasása nem sikerült: Ez a fájl maga a katalógus. Válasszon biztonsági mentést
    [backup-missing] A biztonsági mentés mappa olvasása nem sikerült: A biztonsági mentés eltűnt: { $path }
    [damaged-copy] A biztonsági mentés mappa olvasása nem sikerült: A másolat eltér az eredeti fájltól
    [catalog-unsupported-version] A biztonsági mentés mappa olvasása nem sikerült: A katalógus séma verziója ({ $found }) újabb, mint a támogatott verzió ({ $supported })
    [catalog-not-found] A biztonsági mentés mappa olvasása nem sikerült: A katalógus nem található ezen az elérési úton: { $path }
    [catalog-in-use] A biztonsági mentés mappa olvasása nem sikerült: A katalógus használatban van
    [catalog-damaged] A biztonsági mentés mappa olvasása nem sikerült: A katalógus sérült: { $technical-details }
   *[raw] A biztonsági mentés mappa olvasása nem sikerült: { $technical-details }
}
backup-error-restore = { $kind ->
    [restore-from-itself] A katalógus nem állítható vissza: Ez a fájl maga a katalógus. Válasszon biztonsági mentést
    [backup-missing] A katalógus nem állítható vissza: A biztonsági mentés eltűnt: { $path }
    [damaged-copy] A katalógus nem állítható vissza: A másolat eltér az eredeti fájltól
    [catalog-unsupported-version] A katalógus nem állítható vissza: A katalógus séma verziója ({ $found }) újabb, mint a támogatott verzió ({ $supported })
    [catalog-not-found] A katalógus nem állítható vissza: A katalógus nem található ezen az elérési úton: { $path }
    [catalog-in-use] A katalógus nem állítható vissza: A katalógus használatban van
    [catalog-damaged] A katalógus nem állítható vissza: A katalógus sérült: { $technical-details }
   *[raw] A katalógus nem állítható vissza: { $technical-details }
}
backup-catalog-open-status = { $kind ->
    [restore-from-itself] A katalógus nem érhető el, a módosítások nem mentődnek: Ez a fájl maga a katalógus. Válasszon biztonsági mentést
    [backup-missing] A katalógus nem érhető el, a módosítások nem mentődnek: A biztonsági mentés eltűnt: { $path }
    [damaged-copy] A katalógus nem érhető el, a módosítások nem mentődnek: A másolat eltér az eredeti fájltól
    [catalog-unsupported-version] A katalógus nem érhető el, a módosítások nem mentődnek: A katalógus séma verziója ({ $found }) újabb, mint a támogatott verzió ({ $supported })
    [catalog-not-found] A katalógus nem érhető el, a módosítások nem mentődnek: A katalógus nem található ezen az elérési úton: { $path }
    [catalog-in-use] A katalógus nem érhető el, a módosítások nem mentődnek: A katalógus használatban van
    [catalog-damaged] A katalógus nem érhető el, a módosítások nem mentődnek: A katalógus sérült: { $technical-details }
   *[raw] A katalógus nem érhető el, a módosítások nem mentődnek: { $technical-details }
}
backup-catalog-open-problem = { $kind ->
    [restore-from-itself] A katalógus nem nyitható meg: Ez a fájl maga a katalógus. Válasszon biztonsági mentést
    [backup-missing] A katalógus nem nyitható meg: A biztonsági mentés eltűnt: { $path }
    [damaged-copy] A katalógus nem nyitható meg: A másolat eltér az eredeti fájltól
    [catalog-unsupported-version] A katalógus nem nyitható meg: A katalógus séma verziója ({ $found }) újabb, mint a támogatott verzió ({ $supported })
    [catalog-not-found] A katalógus nem nyitható meg: A katalógus nem található ezen az elérési úton: { $path }
    [catalog-in-use] A katalógus nem nyitható meg: A katalógus használatban van
    [catalog-damaged] A katalógus nem nyitható meg: A katalógus sérült: { $technical-details }
   *[raw] A katalógus nem nyitható meg: { $technical-details }
}
closing-backup-question = Készítsen biztonsági mentést a katalógusról bezárás előtt?
closing-backup-accept = Biztonsági mentés és bezárás
closing-backup-without = Bezárás mentés nélkül
closing-backup-failed-title = A katalógus biztonsági mentése nem történt meg
closing-backup-close-anyway = Bezárás mindenképpen
closing-export-title = Fényképek exportálása még folyamatban
closing-export-waiting-current = A Lumenark az aktuális fénykép után zár be
closing-export-waiting = A Lumenark az exportálás után zár be
closing-export-hint = Ha most állítja le, a többi folytatása a következő alkalommal lehetséges.
closing-work-finish = Befejezés, majd bezárás
closing-work-stop = Leállítás és bezárás
closing-work-cancel-hint = Ne zárja be
updating-failed-title = A könyvtár biztonsági mentése nem történt meg
updating-warning = A Lumenark ezen verziójának frissítenie kell a könyvtárát. A régebbi verziók ezután nem tudják megnyitni, és biztonsági mentés nélkül nem tud visszatérni.
updating-continue = Frissítés biztonsági mentés nélkül
updating-close = A Lumenark bezárása
# { $name } is a raw chosen filename; { $time } is a raw formatted timestamp.
backup-restore-file-question = Visszaállítja a(z) { $name } fájlt?
backup-restore-list-question = Visszaállítja a(z) { $time } időpontú biztonsági mentést?
backup-restore-question-text = A könyvtár és az összes módosítás visszatér az akkori állapotba. Az azóta végzett változtatások elvesznek, hacsak nem állítja vissza a most létrehozott biztonsági mentést. A fénykép fájlok nem változnak. Az importálási előzmények törlődnek, beleértve a befejezetlen importálásokat is.
backup-restore-accept = Visszaállítás
backup-restore-with-settings = Beállítások és presetek visszaállítása is
backup-restore-with-settings-hint = A hiányzó színprofilokat (ICC) is hozzáadja. A biztonsági mentések beállításai változatlanok maradnak
backup-restore-missing-add-ons = A hiányzó lookok, kamera profilok és bővítmények mindig hozzáadódnak.
# One complete message owns all restore-report punctuation and word order.
# Presence keys are stable: zero/nonzero, missing/other, and none/present.
# { $count } and { $added } are numeric plural operands. { $added } is only an
# aggregate count: these legacy aggregate branches do not claim per-kind counts.
# { $damaged } is a raw path; { $problem } is rendered from its own stable status.
backup-restore-summary = Katalógus visszaállítva, { $count ->
    [one] { $count } fényképpel
   *[other] { $count } fényképpel
}{ $damaged-kind ->
    [zero] { "" }
   *[nonzero] . A sérült megmarad itt: { $damaged }
}{ $settings-kind ->
    [missing] . A biztonsági mentés nem tartalmaz beállításokat és preseteket
   *[other] { "" }
}{ $problem-kind ->
    [none] { "" }
   *[present] . { $problem }
}{ $added-kind ->
    [zero] { "" }
   *[nonzero] . Hozzáadva: { $added ->
        [one] { $added } look, profil vagy bővítmény
       *[other] { $added } look, profil vagy bővítmény
    }
}
backup-settings-restore-failed = A beállítások és presetek visszaállítása nem sikerült: { $technical-details }
backup-add-ons-title = Néhány fénykép másképp nézhet ki
backup-add-ons-missing-label = A fényképek ezeket használják, de nincsenek ezen a számítógépen:
backup-add-ons-missing-help = Importálja a lookokat és kamera profilokat az Előhívás „Lookok” részében, és telepítse a bővítményeket a beállításokban. A fényképek megőrzik a módosításaikat, és utána úgy néznek ki, mint korábban.
backup-add-ons-failed-label = Ezek sérültek a biztonsági mentésben, vagy nem menthetők:
backup-add-ons-other-versions-label = Ezek a bővítmények egy másik verzióban vannak telepítve, amely megmaradt:
backup-add-on-failure-look-list = a lookok listája
backup-add-on-failure-plugin-disabled-list = a kikapcsolt bővítmények listája
# Raw names and freshly rendered stable failure descriptions use these complete
# list messages. The recursive `rest` value is never cached.
backup-add-on-list-one = { $name }
backup-add-on-list-two = { $first }, { $second }
backup-add-on-list-many = { $first }, { $rest }

# Shared with the parent Import session; integration keeps one copy of each.
# { $technical-details } is a raw, untranslated diagnostic, identified as
# technical details and never claimed as translated.
technical-details = Technikai részletek: { $technical-details }

# One foreign develop field issue. { $property } and { $value } are raw,
# untranslated values. { $kind } is a stable app-side key. { $value-kind } is
# "zero" without a value and "nonzero" with one; the punctuation is in
# placeables so no quotation marks render literally.
develop-field-issue = { $property }: { $kind ->
    [invalid-value] érvénytelen érték
    [out-of-range] a támogatott tartományon kívül
    [duplicate-property] duplikált tulajdonság
    [unsupported-process-version] nem támogatott feldolgozási verzió
    [missing-process-version] a feldolgozási verzió hiányzik
    [conflicting-settings] ütköző beállítások
    [native-graph-present] a natív Lumenark szerkesztési gráf elsőbbséget élvez
    [catalog-conflict] a katalógus módosításai kifejezett megerősítést igényelnek
   *[unsupported-field] nem támogatott előhívási mező
}{ $value-kind ->
    [zero] { "" }
   *[nonzero] { " (" }{ $value }{ ")" }
}

# Shared count messages; integration keeps one copy of each. Photo-only counts
# use status-photo-count above.
status-video-count = { $count ->
    [one] { $count } videó
   *[other] { $count } videó
}
status-photo-and-video-count = { $photos ->
    [one] { $photos } fénykép
   *[other] { $photos } fénykép
} és { $videos ->
    [one] { $videos } videó
   *[other] { $videos } videó
}

# Generic action labels shared by several Library dialogs.
action-save = Mentés
action-add = Hozzáadás
action-delete = Törlés
action-edit = Szerkesztés
action-remove = Eltávolítás
action-replace = Csere
action-rename = Átnevezés
action-change = Módosítás
action-stop = Leállítás
action-merge = Egyesítés
library-stopping = Leállítás…

# Library module: the view, grid, loupe, and compare. Filenames, paths, and
# raw diagnostics are values, not translated fragments.
library-error-read = A könyvtár olvasása nem sikerült: { $technical-details }
library-error-change = A könyvtár módosítása nem sikerült: { $technical-details }
library-status-opening-video = { $filename } megnyitása a videolejátszóban…
library-status-removed-from-folder = Eltávolítva a mappából: { $count ->
    [one] { $count } fénykép
   *[other] { $count } fénykép
}
library-status-keyword-removed = Kulcsszó eltávolítva: { $count ->
    [one] { $count } fénykép
   *[other] { $count } fénykép
}
library-not-available = A könyvtár nem érhető el. Továbbra is megnyithat egyes fényképeket.
library-open-photo = Fénykép megnyitása…
library-no-match = Egyik fénykép sem felel meg a szűrőnek.
library-no-photos-here = Itt nincsenek fényképek. Húzzon néhányat egy mappára a hozzáadásukhoz.
library-empty = A könyvtár üres
library-import-photos = Fényképek importálása…
library-copy-badge = { $variant }. másolat
library-new-feedback-badge = 💬 { $count } új
library-missing = Hiányzik
library-open = Megnyitás
library-export = Exportálás…
library-export-hint = A kijelölt fényképek exportálása
library-edits-menu = Módosítások
library-edits-menu-hint = Módosítások másolása és beillesztése, presetek használata vagy visszaállítás
library-folders-menu = Mappák
library-change-capture-time = Rögzítési idő módosítása…
library-change-capture-time-hint = Ha a fényképezőgép órája helytelen volt
library-remove-from-library = Eltávolítás a könyvtárból…
library-delete-from-disk = ⚠ Törlés a lemezről…
library-delete-from-disk-hint = Eredetik, XMP oldalfájlok és RAW+JPEG társak áthelyezése az OS kukájába. Ez nem csak katalógusbeli eltávolítás
library-open-hint-video = Videó lejátszása a rendszer alapértelmezett lejátszójában
library-open-hint-awaited = A fénykép előnézetének megjelenítése
library-open-hint-edit = Fénykép szerkesztése
library-no-preview = Nincs előnézet
library-missing-codec-heic = { $os ->
    [linux] A HEIC fényképekhez libheif szükséges HEVC dekóderrel. Fedorán telepítse a libheif-freeworld csomagot az RPM Fusionből; Ubuntun és Debianon a libheif1 és libheif-plugin-libde265 csomagokat. Ezután indítsa újra az alkalmazást
    [windows] A HEIC fényképekhez a „HEIF Image Extensions” és „HEVC Video Extensions” szükséges a Microsoft Store-ból. Ezután indítsa újra az alkalmazást
    [macos] A HEIC fényképekhez rendszer HEVC dekóder szükséges. Ezután indítsa újra az alkalmazást
   *[other] A HEIC fényképek nem nyithatók meg ezen a rendszeren
}
library-missing-codec-avif = { $os ->
    [linux] Az AVIF fényképekhez libheif szükséges AV1 dekóderrel. Telepítse a libheifet és az AV1 dekóder bővítményét (a csomagnevek disztribúciónként eltérnek). Ezután indítsa újra az alkalmazást
    [windows] Az AVIF fényképekhez telepített libheif szükséges AV1 dekóderrel. Ezután indítsa újra az alkalmazást
    [macos] Az AVIF fényképekhez telepített libheif szükséges AV1 dekóderrel. Ezután indítsa újra az alkalmazást
   *[other] Az AVIF fényképekhez telepített libheif szükséges AV1 dekóderrel. Ezután indítsa újra az alkalmazást
}
library-missing-codec-jxl = { $os ->
    [linux] A JPEG XL fényképekhez libjxl szükséges. Fedorán telepítse a libjxl csomagot; Ubuntun és Debianon a libjxl0.7 vagy libjxl0.11 csomagot. Ezután indítsa újra az alkalmazást
    [windows] A JPEG XL fényképekhez libjxl szükséges. Telepítse a JPEG XL könyvtárat az operációs rendszeréhez, például Homebrew-vel macOS-en. Ezután indítsa újra az alkalmazást
    [macos] A JPEG XL fényképekhez libjxl szükséges. Telepítse a JPEG XL könyvtárat az operációs rendszeréhez, például Homebrew-vel macOS-en. Ezután indítsa újra az alkalmazást
   *[other] A JPEG XL fényképekhez libjxl szükséges. Telepítse a JPEG XL könyvtárat az operációs rendszeréhez, például Homebrew-vel macOS-en. Ezután indítsa újra az alkalmazást
}
library-missing-codec-webp-decode = { $os ->
    [linux] A WebP fényképekhez libwebp szükséges. Fedorán telepítse a libwebp csomagot; Ubuntun és Debianon a libwebp7 csomagot. Ezután indítsa újra az alkalmazást
    [windows] A WebP fényképekhez libwebp szükséges. Telepítse a WebP könyvtárat az operációs rendszeréhez, például Homebrew-vel macOS-en. Ezután indítsa újra az alkalmazást
    [macos] A WebP fényképekhez libwebp szükséges. Telepítse a WebP könyvtárat az operációs rendszeréhez, például Homebrew-vel macOS-en. Ezután indítsa újra az alkalmazást
   *[other] A WebP fényképekhez libwebp szükséges. Telepítse a WebP könyvtárat az operációs rendszeréhez, például Homebrew-vel macOS-en. Ezután indítsa újra az alkalmazást
}
library-missing-codec-webp-export = { $os ->
    [linux] A WebP exporthoz libwebp és libwebpmux szükséges. Fedorán telepítse a libwebp csomagot; Ubuntun és Debianon a libwebp7 és libwebpmux3 csomagokat. Ezután indítsa újra az alkalmazást
    [windows] A WebP exporthoz libwebp és libwebpmux szükséges. Telepítse mindkét WebP könyvtárat az operációs rendszeréhez, például Homebrew-vel macOS-en. Ezután indítsa újra az alkalmazást
    [macos] A WebP exporthoz libwebp és libwebpmux szükséges. Telepítse mindkét WebP könyvtárat az operációs rendszeréhez, például Homebrew-vel macOS-en. Ezután indítsa újra az alkalmazást
   *[other] A WebP exporthoz libwebp és libwebpmux szükséges. Telepítse mindkét WebP könyvtárat az operációs rendszeréhez, például Homebrew-vel macOS-en. Ezután indítsa újra az alkalmazást
}
library-not-for-videos = Ez csak fényképekkel működik. Kattintson duplán egy videóra a lejátszásához
library-back-to-grid = Vissza a rácshoz (Esc)
library-no-reference-photo = Nincs referencia fénykép
library-loading = Betöltés…
library-reference = Referencia
library-candidate = Jelölt
library-previous-candidate = Előző jelölt (bal nyíl)
library-next-candidate = Következő jelölt (jobb nyíl)
library-right-filename = Jobb: { $filename }
library-no-photo-selected = Nincs fénykép kiválasztva
library-back-to-grid-button = Vissza a rácshoz
library-previous-photo = Előző fénykép (bal nyíl)
library-next-photo = Következő fénykép (jobb nyíl)
library-position-of = { $position } / { $total }
library-grid = Rács
library-error-compare-preview = Az összehasonlító előnézet frissítése nem sikerült: { $technical-details }
library-error-preview-update = Az előnézet frissítése nem sikerült: { $technical-details }

# Library sidebar: places, folder and keyword trees, and their menus. Node
# names are user content and stay raw. { $shared } is "yes" or "no".
library-watch-folder = Mappa figyelése…
library-watch-folder-hint = Új fényképek importálása amint megjelennek egy mappában, például csatlakoztatott fényképezőgéppel való fényképezés közben
library-find-similar = Hasonló fényképek keresése…
library-find-similar-hint = Összehasonlítja a most megjelenített fényképek kinézetét, például kisebb másolatok kereséséhez. Minden fényképet egyszer olvas be, ami sokáig tarthat, de semmi sem változik, amíg Ön nem dönt
library-all-photos = Összes fénykép
library-unsorted = Nincs mappában
library-projects = Projektek
library-folders = Mappák
library-keywords = Kulcsszavak
library-projects-empty = Hozzon létre egy projektet egy munkatest csoportosításához.
library-folders-empty = Hozzon létre egy mappát, majd húzzon rá fényképeket.
library-keywords-empty = Válasszon fényképeket kulcsszavak hozzáadásához.
library-project-settings-title = Projekt beállításai
library-default-develop-preset = Alapértelmezett előhívási preset
library-default-develop-preset-hint = Alkalmazva, amikor módosítások nélküli fénykép nyílik meg ezen a projekten belül
library-export-preset = Export preset
library-export-preset-hint = Alkalmazva, amikor ennek a projektnek a fényképei exportálásra kerülnek
library-project-disk-folder = Mappa a lemezen
library-project-disk-folder-hint = Ennek a projektnek a fájljaihoz, például új fényképekhez és exportálásokhoz. A létező fájlok a helyükön maradnak
library-project-disk-folder-none = Nincs. Válasszon mappát vagy adja meg az elérési útját
library-project-disk-folder-note = Csak fájlokat tartalmaz. A módosítások, értékelések és kulcsszavak a könyvtárban maradnak, így a mappa másolata nem tartalmazza őket.
library-project-originals-name = Almappa az új fényképekhez
library-project-exports-name = Almappa az exportálásokhoz
library-project-folder-used = Ez a mappa a(z) „{ $project }” projekthez tartozik, annak mappáján belül van, vagy tartalmazza azt. Válasszon másikat.
library-project-folder-names = Az almappáknak két különböző névre van szükségük / vagy : karakterek nélkül
library-project-folder-missing = Ez a mappa és a körülötte lévő nem létezik, vagy a meghajtójuk nincs csatlakoztatva.
library-project-folder-relative = Adja meg a mappa teljes elérési útját.
library-project-folder-on-camera = Ez a mappa egy fényképezőgépen vagy memóriakártyán van. Válasszon egyet ezen a számítógépen vagy egy másik meghajtón.
library-project-folder-failed = A mappa létrehozása nem sikerült: { $technical-details }
library-project-folder-lost = Ennek a projektnek a mappája nincs ott. Lehet, hogy a meghajtója nincs csatlakoztatva. Ha áthelyezték vagy átnevezték, válassza ki az új helyét és mentse: az azonos tartalmú fényképek ott újra megtalálhatók.
library-project-all-inside = A projekt összes fényképe benne tárolódik
library-project-elsewhere = { $count } / { $total } fénykép máshol tárolódik
library-show-them = Megjelenítésük
library-only-elsewhere = Csak a projekt lemezen lévő mappáján kívüli fényképek jelennek meg
library-show-all-again = Összes megjelenítése
library-status-already-in = Már itt van: { $name }
library-status-added-to = Hozzáadva { $count ->
    [one] { $count } fénykép
   *[other] { $count } fénykép
} ide: { $name }
library-delete-smart-folder-title = Törli a(z) { $name } intelligens mappát?
library-delete-smart-folder-text = { $shared ->
    [yes] Minden fénykép a könyvtárban marad. Itt már nem szinkronizálódik, de a Hubon és más számítógépeken megmarad. Visszavonhatja, amíg bezárja a Lumenarkot.
   *[no] Minden fénykép a könyvtárban marad. Visszavonhatja, amíg bezárja a Lumenarkot.
}
library-delete-folder-title = Törli a(z) { $name } mappát?
library-delete-folder-text = { $shared ->
    [yes] Almappái is törlődnek. Minden fénykép a könyvtárban marad. Itt már nem szinkronizálódik, de a Hubon és más számítógépeken megmarad. Visszavonhatja, amíg bezárja a Lumenarkot.
   *[no] Almappái is törlődnek. Minden fénykép a könyvtárban marad. Visszavonhatja, amíg bezárja a Lumenarkot.
}
library-delete-keyword-title = Törli a(z) { $name } kulcsszót?
library-delete-keyword-text = Eltávolításra kerül az összes fényképről, a benne lévő kulcsszavakkal együtt. A fényképek a könyvtárban maradnak. Visszavonhatja, amíg bezárja a Lumenarkot.
library-folders-hint = A mappák csak a Lumenarkban léteznek. Egy fénykép több mappában is lehet, és a fájlja soha nem mozog
library-keywords-hint = Egy kulcsszóval rendelkező fénykép a körülötte lévő kulcsszavakkal is megtalálható
library-header-menu-hint = Módosítsa, mi legyen kiválasztva alul
library-header-menu-disabled-hint = Először válasszon ki valamit alul
library-new-folder-hint = Új mappa
library-new-keyword-hint = Új kulcsszó
library-shared-project-locked = Ezt a megosztott projektet nem módosíthatja
library-shared-project-menu = Megosztott projekt…
library-invite-members = Meghívás és tagok…
library-members = Tagok…
library-sync-now = Szinkronizálás most
library-stop-sharing = Megosztás leállítása…
library-leave = Kilépés…
library-share = Megosztás…
library-edit-rule = Szabály szerkesztése
library-project-settings-menu = Projekt beállításai…
library-import-into-folder = Importálás mappába…
library-new-subfolder = Új almappa
library-new-keyword-inside = Új kulcsszó belül
library-move-to = Áthelyezés ide
library-top-level = Legfelső szint
library-merge-into = Egyesítés ide
library-merge-into-hint = Ennek a kulcsszónak a cseréje egy másikra az összes fényképen
library-delete-menu = Törlés…
library-none-choice = — nincs —

# Library filter bar and smart-folder rule editing. { $color } is a stable
# app-side key (the canonical catalog value), not translated data.
library-search-hint = Keresés
library-at-least = Legalább
library-flag-picks = Kiválasztottak
library-flag-none = Nincs jelző
library-flag-rejects = Elutasítottak
library-flag-pick = Kiválasztás
library-flag-reject = Elutasítás
library-date-from = Ettől
library-date-to = eddig
library-any-time = Bármikor
library-last-days = Utolsó { $days } nap
library-any-camera = Bármely fényképezőgép
library-any-lens = Bármely objektív
library-selected-cameras = { $count } fényképezőgép
library-selected-lenses = { $count } objektív
library-clear-filter = Szűrő törlése
library-shown-selected = { $shown } / { $total } megjelenítve, { $selected } kiválasztva
library-select-all = Összes kiválasztása
library-select-none = Kijelölés törlése
library-save-as-smart-folder = Mentés intelligens mappaként
library-save-as-smart-folder-hint = Egy mappa, amely mindig a most megjelenített fényképeket és az új, egyező fényképeket tartalmazza
library-rule-of = A(z) { $name } szabálya:
library-rule-hint = Válasszon mappát vagy kulcsszót balra, és szűrőt felül.
library-save-rule = Szabály mentése
library-save-rule-disabled-hint = Egy intelligens mappa nem alapulhat egy másik intelligens mappán
library-match-all = Összes
library-match-all-hint = Minden feltételnek teljesülnie kell (ÉS)
library-match-any = Bármelyik
library-match-any-hint = Bármelyik feltétel teljesülhet (VAGY)
library-photo-size-hint = A fényképek mérete
library-second-window-hint = A kijelölt fénykép nagy megjelenítése egy másik képernyőn
library-second-window = Második ablak
library-focus-mode-hint = Csak a fénykép megjelenítése, panelek nélkül
library-focus-mode = Fókusz mód
library-select-photo-first = Először válasszon fényképet
library-compare = Összehasonlítás
library-compare-hint = Két fénykép összehasonlítása egymás mellett
library-loupe = Nagyító
library-loupe-hint = A kijelölt fénykép nagy megjelenítése
library-grid-hint = Kis fényképek megjelenítése
library-date-hint = Év-hónap-nap
library-color-label = { $color ->
    [red] Piros
    [orange] Narancs
    [yellow] Sárga
    [green] Zöld
    [blue] Kék
    [purple] Lila
   *[magenta] Magenta
}

# Library details panel. Keyword paths and file names are user content.
library-select-photo-hint = Válasszon fényképet az értékeléséhez vagy mappákhoz adásához.
library-double-click-hint = Kattintson duplán egy fényképre a szerkesztéséhez, vagy egy videóra a lejátszásához.
library-edits-menu-button = Módosítások ⏷
library-folders-menu-button = Mappák ⏷
library-shared-no-edit = Ezeknek a megosztott projekteknek a fényképeit nem szerkesztheti.
library-suggest-keywords = Kulcsszavak javaslása
library-suggest-keywords-hint = Engedje, hogy az MI kulcsszavakat találjon a kijelölt fényképekhez
library-file-missing = A fájl hiányzik
library-file = Fájl
library-jpeg = JPEG
library-taken = Készült
library-size = Méret
# An example of a keyword below another one.
library-keyword-example-hint = Helyek/Olaszország
library-keyword-remove-hint = { $path }{"\u000A"}Kattintson az eltávolításhoz
library-keyword-removable = { $name } ✖
library-keyword-removable-count = { $name } ({ $count }) ✖
library-new-folder-button = + Új mappa
library-remove-from-folder = Eltávolítás ebből a mappából
library-remove-from-folder-hint = A fénykép a könyvtárban és a többi mappájában marad

# Library capture-time dialog. Dates, offsets, and zone names are raw values;
# EXIF and XMP are technical tokens.
library-capture-time-title = A rögzítési idő módosítása ennyi fényképnél: { $count ->
    [one] { $count } fénykép
   *[other] { $count } fénykép
}
library-capture-time-originals-stay = Az eredeti fájlok változatlanok maradnak.
library-capture-time-local-unchanged = A helyi dátum- és időértékek változatlanok maradnak.
library-unknown = Ismeretlen
library-new-utc-offset = Új UTC eltolás: { $offset }
library-capture-time-restore-original = Az eredeti fájl értékének visszaállítása, beleértve az eltolását és zónáját.
library-capture-time-offset-error = Adjon meg egy eltolást, például +02:00 vagy -05:30, vagy hagyja üresen
library-capture-time-exact-error = Adjon meg dátumot és időt, például 2025-12-31 18:30:00
library-reset-to-original = Visszaállítás az eredetire
library-move-by-amount = Eltolás mértékkel
library-move-by-amount-hint = Például rossz időzónával való utazás után
library-later = Később
library-earlier = Korábban
library-days = Napok
library-hours = Órák
library-minutes = Perceknél
library-seconds = Másodpercek
library-exact-time-of-photo = Adja meg egy fénykép pontos idejét
library-exact-time-hint = Például egy fényképen lévő óráról, vagy egy másik fényképezőgépről
library-others-move-same = A többi ugyanannyival mozdul.
library-year-month-day-hours-minutes = Év-hónap-nap órák:percek
library-change-utc-offset = UTC eltolás módosítása
library-change-utc-offset-hint = Például +02:00 vagy -05:30. A neves zónák nem konvertálódnak.
library-offset-empty-hint = Hagyja üresen, ha az eltolás ismeretlen. A helyi idők változatlanok maradnak.
library-same-offset-all = Ugyanaz az eltolás alkalmazásra kerül minden kijelölt fényképre.
library-previous-photo-hint = Előző fénykép
library-next-photo-hint = Következő fénykép
library-photo = Fénykép
library-now = Most
library-new = Új
library-stays-as-it-is = Változatlan marad
library-and-more = És még { $count } további
library-no-time-to-change = Módosítandó idő nélkül, így változatlanok maradnak: { $count ->
    [one] { $count } fénykép
   *[other] { $count } fénykép
}
library-status-capture-time-changed = Rögzítési idő módosítva: { $count ->
    [one] { $count } fénykép
   *[other] { $count } fénykép
}
library-status-capture-time-offset-changed = Rögzítési idő eltolás módosítva: { $count ->
    [one] { $count } fénykép
   *[other] { $count } fénykép
}
library-status-capture-time-reset = Rögzítési idő visszaállítva: { $count ->
    [one] { $count } fénykép
   *[other] { $count } fénykép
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
        [estimated] a fájl módosításából becsült
        [edited] szerkesztett
       *[legacy] örökölt
    }
    [offset-provenance] { $time } — { $offset }, { $provenance-kind ->
        [none] { "" }
        [exif] EXIF
        [xmp] XMP
        [estimated] a fájl módosításából becsült
        [edited] szerkesztett
       *[legacy] örökölt
    }
    [zone-provenance] { $time } — { $zone }, { $provenance-kind ->
        [none] { "" }
        [exif] EXIF
        [xmp] XMP
        [estimated] a fájl módosításából becsült
        [edited] szerkesztett
       *[legacy] örökölt
    }
   *[offset-zone-provenance] { $time } — { $offset }, { $zone }, { $provenance-kind ->
        [none] { "" }
        [exif] EXIF
        [xmp] XMP
        [estimated] a fájl módosításából becsült
        [edited] szerkesztett
       *[legacy] örökölt
    }
}

# Library comment thread. Author names and comment bodies are user content.
library-comments = Megjegyzések
library-comments-multiple = A megjegyzések egyszerre egy fényképen szerkeszthetők. Válasszon egy fényképet a megjegyzései olvasásához és írásához.
library-comments-video = A videóknak ebben a verzióban nincsenek megjegyzései.
library-no-comments-yet = Még nincsenek megjegyzések.
library-comment-signed-hint = Az új megjegyzések aláírása: „{ $author }”. Módosítsa a nevet az Együttműködés beállításaiban.
library-write-comment = Megjegyzés írása
library-delete-comment-question = Törli ezt a megjegyzést?
library-status-comment-added = Megjegyzés hozzáadva
library-status-comment-saved = Megjegyzés mentve
library-status-comment-deleted = Megjegyzés törölve

# Library description and custom-field editors. { $field } and { $name } are
# stable keys or raw user content; custom field labels are user content.
library-description-field = { $field ->
    [title] Cím
    [caption] Felirat
    [creator] Készítő
   *[copyright] Szerzői jog
}
library-description-field-in-text = { $field ->
    [title] cím
    [caption] felirat
    [creator] készítő
   *[copyright] szerzői jog
}
library-gps-location-in-text = GPS hely
library-custom-field = Egyéni mező
library-custom-field-in-text = „{ $name }”
library-remove-field-hint = A(z) { $field } eltávolítása
library-status-description-changed = { $field-kind ->
    [fixed] { $field ->
        [title] Cím
        [caption] Felirat
        [creator] Készítő
        [location] GPS
       *[copyright] Szerzői jog
    }
    [custom] { $name }
   *[custom-missing] Egyéni mező
} módosítva: { $count ->
    [one] { $count } fénykép
   *[other] { $count } fénykép
}
library-remove-field-question = Eltávolítja a(z) { $field } mezőt ennyi fényképnél: { $count ->
    [one] { $count } fénykép
   *[other] { $count } fénykép
}?
library-replace-field-question = Kicseréli a(z) { $field } mezőt ennyi fényképnél: { $count ->
    [one] { $count } fénykép
   *[other] { $count } fénykép
}?
library-description-question-text = Néhánynak már van ilyenje.
library-fill-creator-copyright = Készítő és szerzői jog kitöltése
library-fill-creator-copyright-hint = Használja a beállítások szövegeit, ahol hiányoznak
library-status-creator-copyright-changed = Készítő és szerzői jog: { $count ->
    [one] { $count } fénykép
   *[other] { $count } fénykép
} módosítva
library-custom-fields-button = Egyéni mezők…
library-custom-fields-hint = Adjon hozzá mezőket egyéb információkhoz, például ügyfélhez vagy munkaszámhoz
library-fill-in-menu = Kitöltés ⏷
library-fill-in-hint = Használjon sablont az még értékkel nem rendelkező egyéni mezőkhöz
library-status-template-nothing = { $name }: nem volt mit kitölteni
library-status-template-changed = { $name }: { $count ->
    [one] { $count } fénykép
   *[other] { $count } fénykép
} módosítva
library-error-gps-location = Ez nem GPS hely: fokokat használjon, például 48.505, 2.26
library-different-values = Különböző értékek
library-location-hint = Mint 48.505, 2.26
library-error-find-photos-without-metadata = A metaadatok nélküli fényképek keresése nem sikerült: { $technical-details }
library-error-read-photos-metadata = A fényképek metaadatainak olvasása nem sikerült: { $technical-details }
library-template-added-hint = Hozzáadva az importált fényképekhez, amelyeknek nincs készítője vagy szerzői joga.
library-your-name-hint = Az Ön neve
library-copyright-hint = © { "{year}" } Az Ön neve
library-year-hint = A { "{year}" } az az év, amikor egy fénykép készült.

# Library photo merging. { $kind } and { $projection } are stable app-side
# keys; file names are raw values.
library-merge-to-hdr = Egyesítés HDR-vé…
library-merge-to-hdr-hint = Egy fényképet készít ugyanannak a jelenetnek a különböző expozíciójú RAW fényképeiből. Részleteket tartalmaz a világos és sötét részeken, és úgy szerkeszthető, mint egy RAW fénykép
library-merge-to-panorama = Egyesítés panorámává…
library-merge-to-panorama-hint = Egy széles fényképet készít átfedő RAW fényképekből. Úgy szerkeszthető, mint egy RAW fénykép
library-status-merge-wait = Várjon, amíg a többi fénykép egyesítése befejeződik
library-status-merge-select-two = Válasszon legalább két különböző fényképet
library-merge-title = { $count ->
    [one] { $count } fénykép
   *[other] { $count } fénykép
} egyesítése ide: { $kind ->
    [hdr] HDR
   *[panorama] panoráma
}
library-merge-saved-as = DNG fájlként mentésre kerül a fényképek mellé. Azok változatlanok maradnak.
library-merge-problem-raw-only = Csak RAW fényképek egyesíthetők
library-merge-problem-too-many = Legfeljebb { $max } fényképet válasszon
library-merge-problem-cameras = A fényképek különböző fényképezőgépekből származnak
library-status-merging = Fényképek egyesítése…
library-status-merging-stopped = Az egyesítés leállítva
library-error-merge = A fényképek egyesítése nem sikerült: { $technical-details }
library-merge-progress = Fényképek egyesítése
library-hdr-description = Az új fénykép a középső expozíciójúhoz hasonlít, de megőrzi a részleteket a világos és sötét részeken. Az Előhívásban csökkentse az Expozíciót és növelje az Árnyékokat a megjelenítésükhöz.
library-hdr-align = Fényképek igazítása
library-hdr-align-hint = Állvány nélkül készült fényképekhez
library-hdr-remove-movement = Mozgás eltávolítása
library-hdr-remove-movement-hint = Csak egy fényképet használ, ahol valami mozgott, például emberek vagy levelek
library-panorama-description = A fényképeknek át kell fedniük, legjobb esetben egy harmadával, és ugyanarról a helyről kell készülniük. A sorrendjük nem számít.
library-projection = Vetítés
library-projection-name = { $projection ->
    [automatic] Automatikus
    [perspective] Perspektíva
    [cylinder] Henger
   *[sphere] Gömb
}
library-projection-hint = { $projection ->
    [automatic] A vetítést a fényképek által mutatott mennyiség alapján választja
    [perspective] Minden egyenes vonal egyenes marad. Szűk nézetekhez
    [cylinder] A függőleges vonalak egyenesek maradnak. Széles nézetekhez
   *[sphere] Széles és magas nézetekhez, akár kör panorámáig
}
library-panorama-crop = Üres szélek levágása
library-panorama-crop-hint = Egy panoráma szélei nem egyenesek. Enélkül a körülötte lévő részek feketék
library-status-merged = Egyesítve ide: { $name }{ $not-aligned-kind ->
    [zero] { "" }
   *[nonzero] { ". " }{ $not-aligned ->
        [one] { $not-aligned } fénykép
       *[other] { $not-aligned } fénykép
    } nem igazítható
}

# Library missing-file search. Paths and reasons are raw values. { $state } is
# "stopped" or "finished"; the *-kind arguments are "zero" or "nonzero".
library-find-missing-file = Hiányzó fájl keresése…
library-find-missing-file-hint = Válassza ki, hol van most a fájl. A hasonlóan áthelyezett többi hiányzó fénykép is megtalálásra kerül
library-search-folder-button = Mappa keresése hiányzó fájlokhoz…
library-search-folder-hint = A könyvtár összes hiányzó fájlját keresi egy mappában és annak almappáiban, név és tartalom szerint
library-missing-files = Hiányzó fájlok: { $count }
library-missing-files-hint = Fájljaikat áthelyezték, átnevezték vagy törölték, vagy a lemezük nincs csatlakoztatva
library-show-only-these = Csak ezek megjelenítése
library-status-wait-search-import = Várjon, amíg az aktuális keresés vagy importálás befejeződik
library-status-looking-for-missing = Hiányzó fájlok keresése…
library-error-check-files = A fájlok ellenőrzése nem sikerült: { $technical-details }
library-error-no-file-found = Egy fájl sem található újra: { $technical-details }
library-stop-search = Keresés leállítása
library-progress-of = { $done } / { $total }
library-status-search-result = { $state ->
    [stopped] Keresés leállítva
   *[finished] Keresés befejezve
}: { $found ->
    [one] { $found } fénykép
   *[other] { $found } fénykép
} újra megtalálva{ $companions-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $companions } JPEG RAW fényképekhez
}{ $missing-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $missing } még hiányzik
}{ $failed-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $failed } nem olvasott
}{ $details-kind ->
    [zero] { "" }
   *[nonzero] { ": " }{ $technical-details }
}
library-find-file-dialog-title = { $name } keresése
library-search-folder-dialog-title = Mappa keresése hiányzó fájlokhoz

# Library RAW+JPEG pairs.
library-combine-pairs = RAW és JPEG egyesítése
library-combine-pairs-hint = A kijelölt, azonos nevű RAW és JPEG vagy HEIC fényképek egy fényképpé válnak, ha ugyanabban a mappában vannak vagy ugyanakkor készültek. A fájlok a helyükön maradnak
library-separate-pairs = RAW és JPEG szétválasztása
library-separate-pairs-hint = A JPEG önálló fényképpé válik, azonos metaadatokkal, de módosítások nélkül
library-error-find-pairs = A RAW és JPEG párok keresése nem sikerült: { $technical-details }
library-status-pairs-not-combined-copies = Nem egyesítve, mert a JPEG-nek virtuális másolatai vannak. Először távolítsa el őket
library-status-pairs-none-selected = Nincsenek azonos nevű RAW és JPEG fényképek kiválasztva
library-status-pairs-combined = RAW és JPEG egyesítve: { $count ->
    [one] { $count } fénykép
   *[other] { $count } fénykép
}
library-error-combine-pairs = A RAW és JPEG egyesítése nem sikerült: { $technical-details }
library-pair-question-title = Egyesíti a RAW és JPEG párokat ennyi fényképnél: { $count ->
    [one] { $count } fénykép
   *[other] { $count } fénykép
}?
library-pair-question-text = A RAW és a JPEG fényképnek különböző értékelései, címkéi, jelzői vagy szövegei vannak, vagy a JPEG-nek vannak módosításai. Melyiket szeretné megtartani? Mindkettő kulcsszavai és mappái megmaradnak.
action-combine = Egyesítés
library-pair-raw-choice = A RAW fényképéi
library-pair-raw-hint = A JPEG fénykép módosításai törlődnek. Ez nem vonható vissza.
library-pair-jpeg-choice = A JPEG fényképéi
library-pair-jpeg-hint = Ha vannak módosításai, azok felülírják a RAW fényképét, amelyek az előzményekben maradnak. RAW fényképen másképp nézhetnek ki.
library-error-separate-pairs = A RAW és JPEG szétválasztása nem sikerült: { $technical-details }
library-status-pairs-separated = RAW és JPEG szétválasztva: { $count ->
    [one] { $count } fénykép
   *[other] { $count } fénykép
}{ $failed-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $failed } sikertelen
}{ $details-kind ->
    [zero] { "" }
   *[nonzero] { ": " }{ $technical-details }
}

# Library similar-photo search and review. { $state } is "stopped", "no-new",
# "none", or "found"; { $choice } is "skip", "replace", or "keep-both"; the
# *-kind and sep-* arguments are stable app-side keys.
library-status-looking-for-similar = Hasonló fényképek keresése…
library-error-find-similar = A hasonló fényképek keresése nem sikerült: { $technical-details }
library-similar-photos-button = Hasonló fényképek: { $count ->
    [one] { $count } csoport
   *[other] { $count } csoport
}…
library-show-kept-button = Korábban megtartott { $count ->
    [one] { $count } fénykép
   *[other] { $count } fénykép
} megjelenítése…
library-show-kept-hint = Döntse újra el a hasonló fényképek sorsát, amelyeket meg akart tartani
library-similar-stop-hint = A már összehasonlított fényképek a következő alkalommal nem olvasódnak be újra
library-similar-progress-hint = Hasonló fényképek keresése
library-status-similar-found = { $state ->
    [stopped] A hasonló fényképek keresése leállítva. A következő ott folytatja
    [no-new] Nincs új hasonló fénykép ennyi között: { $count ->
        [one] { $count } fénykép
       *[other] { $count } fénykép
    }
    [none] Nincs hasonló fénykép ennyi között: { $count ->
        [one] { $count } fénykép
       *[other] { $count } fénykép
    }
   *[found] { $groups ->
        [one] { $groups } csoport
       *[other] { $groups } csoport
    } hasonló fénykép ennyi között: { $count ->
        [one] { $count } fénykép
       *[other] { $count } fénykép
    }
}{ $kept-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $kept } korábban megtartva
}{ $left-out-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $left-out } nem hasonlítható össze
}
library-similar-choice-name = { $choice ->
    [skip] Eltávolítás
    [replace] Csere
   *[keep-both] Mindkettő megtartása
}
library-similar-choice-description = { $choice ->
    [skip] Csak a bal oldali fénykép marad meg
    [replace] A jobb fénykép fájlja, a bal fénykép módosításai
   *[keep-both] Mindkettő megmarad, és nem találhatók együtt újra
}
library-similar-choice-key-hint = { $choice ->
    [skip] A jobb oldali fénykép eltávolításra kerül a könyvtárból az alkalmazáskor.
    [replace] A bal fénykép mindent megtart, kivéve a fájlját. A jobb oldali bejegyzés a saját módosításaival együtt eltávolításra kerül. Az előző fájl a lemezen marad.
   *[keep-both] Amíg egyikük másik fájlt nem kap.
} Továbbá a(z) { $number }. billentyű
library-similar-choice-disabled-hint = Egy RAW fájl és egy másik formátum nem helyettesítheti egymást, és egy RAW és egy JPEG fájlból álló fényképek sem
library-similar-kept-before = Korábban megtartva
library-similar-undecided = Eldöntetlen
library-similar-stays = Megmarad
library-similar-similar = Hasonló
library-similar-better-hint = A bal oldali fénykép helyett marad meg, és arról később dönt
library-similar-remove-rest = Többi eltávolítása
library-similar-remove-rest-hint = A csoport összes olyan fényképének eltávolítása, amelyről nem döntött. Semmi sem történik, amíg nem alkalmazza a választásait
library-similar-measuring = Az élesség összehasonlítása…
library-similar-undecided-count = { $count } eldöntetlen
library-similar-apply = Választások alkalmazása
library-similar-apply-confirm = Választások alkalmazása…
library-similar-apply-disabled-hint = Még nincsenek választások. Az eldöntetlen fényképek megmaradnak
library-similar-decisions-summary = Eltávolítás: { $removed } · Csere: { $replaced } · Megtartás: { $kept }
library-status-similar-applied = Hasonló fényképek: { $replaced-kind ->
    [zero] { "" }
   *[nonzero] { $replaced } kicserélve
}{ $removed-kind ->
    [zero] { "" }
   *[nonzero] { $sep-removed ->
        [yes] { ", " }
       *[no] { "" }
    }{ $removed } eltávolítva
}{ $kept-kind ->
    [zero] { "" }
   *[nonzero] { $sep-kept ->
        [yes] { ", " }
       *[no] { "" }
    }{ $kept } megtartva
}
library-similar-question-text = { $replaced-kind ->
    [zero] { "" }
   *[nonzero] { $replaced ->
        [one] { $replaced } fénykép
       *[other] { $replaced } fénykép
    } másik fájlt fog használni és megtartja a módosításokat.
}{ $removed-kind ->
    [zero] { "" }
   *[nonzero] { $sep-removed ->
        [yes] { " " }
       *[no] { "" }
    }{ $removed ->
        [one] { $removed } fénykép
       *[other] { $removed } fénykép
    } eltávolításra kerül, virtuális másolatokkal, módosításokkal, értékelésekkel és kulcsszavakkal együtt.
}{ $kept-kind ->
    [zero] { "" }
   *[nonzero] { $sep-kept ->
        [yes] { " " }
       *[no] { "" }
    }{ $kept ->
        [one] { $kept } fénykép
       *[other] { $kept } fénykép
    } megmarad, és nem található hasonlóként újra.
}
library-similar-close-question = Bezárás { $count ->
    [one] { $count } választás
   *[other] { $count } választás
} alkalmazása nélkül?
library-similar-close-text = Minden fénykép változatlan marad.
action-close = Bezárás
library-similar-apply-question = Alkalmazza a(z) { $count ->
    [one] { $count } választást
   *[other] { $count } választást
}?
action-apply = Alkalmazás
library-similar-undo-hint = Visszavonhatja, amíg bezárja a Lumenarkot.
library-similar-undo-hover-hint = Visszavonhatja, amíg bezárja a Lumenarkot
library-similar-show-kept-button = Korábban megtartott { $count } megjelenítése…
library-similar-show-kept-hint = Keresés újra, a megtartani kívánt hasonló fényképekkel
library-similar-keep-files = Az eltávolított fájlok megtartása a lemezen
library-similar-trash-files = Az eltávolított fájlok áthelyezése a kukába
library-similar-trash-warning = ⚠ Eredetik, XMP oldalfájlok és RAW fényképek JPEG fájljai elhagyják a mappáikat. Ez nem vonható vissza, és a könyvtár korábbi változásai sem vonhatók vissza ezután
library-status-similar-wait-loaded = Várjon, amíg mindkét fénykép betöltődik, majd próbálja újra
library-error-similar-save-edits = Semmi sem változott, mert a módosítások mentése nem sikerült: { $technical-details }
library-similar-all-photos = Összes fénykép
library-similar-all-photos-hint = Vissza az összes fényképhez (Esc)
library-similar-group-of = { $group }. csoport a(z) { $groups } összesből, { $count ->
    [one] { $count } fénykép
   *[other] { $count } fénykép
}
library-similar-identical = A fájlok azonosak
library-similar-look-alike = Hasonlónak néznek ki. Ez lehet másolat, vagy ugyanarról a témáról készült másik fénykép
library-similar-not-compared = Nem összehasonlítva: { $count ->
    [one] { $count } fénykép
   *[other] { $count } fénykép
}
library-similar-missing-files = Hiányzó fájlok: { $count }
library-similar-not-read = Nem olvasott
library-similar-apply-first = Először alkalmazza a választásait
library-similar-video = Videó

# Library undo and redo. { $step } is the stable LibraryStepKind key; { $verb } and
# { $travel } are the stable keys "undo" or "redo".
library-undo = Visszavonás
library-redo = Újra
library-undo-hint = { $travel ->
    [undo] Visszavonás
   *[redo] Újra
}: { $step ->
    [add-to-folder] Mappához adás
    [remove-from-folder] Mappából eltávolítás
    [create-folder] Mappa létrehozása
    [create-smart-folder] Intelligens mappa létrehozása
    [create-project] Projekt létrehozása
    [project-settings] Projekt beállításai
    [change-smart-folder] Intelligens mappa módosítása
    [move-folder] Mappa áthelyezése
    [rename-folder] Mappa átnevezése
    [delete-folder] Mappa törlése
    [add-keyword] Kulcsszó hozzáadása
    [create-keyword] Kulcsszó létrehozása
    [remove-keyword] Kulcsszó eltávolítása
    [rename-keyword] Kulcsszó átnevezése
    [move-keyword] Kulcsszó áthelyezése
    [merge-keywords] Kulcsszavak egyesítése
    [delete-keyword] Kulcsszó törlése
    [custom-field] Egyéni mező
    [metadata-template] Metaadat sablon
    [remove-from-library] Eltávolítás a könyvtárból
    [resolve-similar] Döntés hasonló fényképekről
    [rating] Értékelés
    [label] Címke
    [flag] Jelző
    [title] Cím
    [caption] Felirat
    [creator] Készítő
    [copyright] Szerzői jog
    [location] Hely
    [creator-and-copyright] Készítő és szerzői jog
    [capture-time] Rögzítési idő
    [capture-time-offset] Rögzítési idő eltolás
    [import] Importálás
   *[reset-capture-time] Rögzítési idő visszaállítása
}
library-nothing-to-undo = { $travel ->
    [undo] Nincs mit visszavonni
   *[redo] Nincs mit újra csinálni
}
library-status-nothing-to-travel = { $travel ->
    [undo] Nincs mit visszavonni a könyvtárban
   *[redo] Nincs mit újra csinálni a könyvtárban
}
library-status-travel = { $verb ->
    [undo] Visszavonva
   *[redo] Újra csinálva
}: { $step ->
    [add-to-folder] Mappához adás
    [remove-from-folder] Mappából eltávolítás
    [create-folder] Mappa létrehozása
    [create-smart-folder] Intelligens mappa létrehozása
    [create-project] Projekt létrehozása
    [project-settings] Projekt beállításai
    [change-smart-folder] Intelligens mappa módosítása
    [move-folder] Mappa áthelyezése
    [rename-folder] Mappa átnevezése
    [delete-folder] Mappa törlése
    [add-keyword] Kulcsszó hozzáadása
    [create-keyword] Kulcsszó létrehozása
    [remove-keyword] Kulcsszó eltávolítása
    [rename-keyword] Kulcsszó átnevezése
    [move-keyword] Kulcsszó áthelyezése
    [merge-keywords] Kulcsszavak egyesítése
    [delete-keyword] Kulcsszó törlése
    [custom-field] Egyéni mező
    [metadata-template] Metaadat sablon
    [remove-from-library] Eltávolítás a könyvtárból
    [resolve-similar] Döntés hasonló fényképekről
    [rating] Értékelés
    [label] Címke
    [flag] Jelző
    [title] Cím
    [caption] Felirat
    [creator] Készítő
    [copyright] Szerzői jog
    [location] Hely
    [creator-and-copyright] Készítő és szerzői jog
    [capture-time] Rögzítési idő
    [capture-time-offset] Rögzítési idő eltolás
    [import] Importálás
   *[reset-capture-time] Rögzítési idő visszaállítása
}{ $count-kind ->
    [nodes] { "" }
    [nothing] { ", " }nincs több módosítandó
   *[count] { ", " }{ $count ->
        [one] { $count } fénykép
       *[other] { $count } fénykép
    }
}

# Library removal and trash. Paths and reasons are raw values. { $note-kind } is
# "zero", "told", or "told-and-deleted".
library-undo-import-question = Visszavonja ennyi fénykép importálását: { $count ->
    [one] { $count } fénykép
   *[other] { $count } fénykép
}?
library-undo-import-text = Eltávolításra kerülnek a könyvtárból, mindazzal együtt, amit az importálás óta módosított. Fájljaik a lemezen maradnak, és a könyvtár korábban már tartalmazott fényképei változatlanok maradnak. Az újra csinálás mindent visszahoz, amíg mást nem módosít a könyvtárban vagy bezárja a Lumenarkot.{ $note-kind ->
    [zero] { "" }
    [told] { " " }A megosztott projekttel rendelkező másokat értesítjük, és fájljaik is megmaradnak.
   *[told-and-deleted] { " " }A megosztott projekttel rendelkező másokat értesítjük, és az általuk kapott fájlok a kukájukba kerülnek.
}
library-undo-import-confirm = Importálás visszavonása
library-undo-import-decline = Fényképek megtartása
library-remove-question = Eltávolít ennyi fényképet a könyvtárból: { $count ->
    [one] { $count } fénykép
   *[other] { $count } fénykép
}?
library-remove-text = Módosításaik, értékeléseik és kulcsszavaik törlődnek. Visszavonhatja, amíg bezárja a Lumenarkot. A fájlok a lemezen maradnak. Ha csak itt szeretné elrejteni a fényképeket, inkább távolítsa el őket a mappából.{ $note-kind ->
    [zero] { "" }
    [told] { " " }A megosztott projekttel rendelkező másokat értesítjük, és fájljaik is megmaradnak.
   *[told-and-deleted] { " " }A megosztott projekttel rendelkező másokat értesítjük, és az általuk kapott fájlok a kukájukba kerülnek.
}
library-remove-confirm = Eltávolítás a könyvtárból
library-status-removed-from-library = Eltávolítva { $count ->
    [one] { $count } fénykép
   *[other] { $count } fénykép
} a könyvtárból
library-error-save-edits = A módosítások mentése nem sikerült: { $technical-details }
library-trash-question = Áthelyez ennyi fényképet a kukába: { $count ->
    [one] { $count } fénykép
   *[other] { $count } fénykép
}?
library-trash-text = Az eredeti fényképek, a létező XMP oldalfájlok (mindkét elnevezési konvenció), és a RAW+JPEG társak a sidecarjaikkal együtt az OS kukájába/lomtárába kerülnek, nem véglegesen törlődnek. Miután egy fénykép összes fájlja sikeresen áthelyezésre került, katalógus bejegyzései, módosításai, értékelései és kulcsszavai eltávolításra kerülnek. A ki nem választott virtuális másolatokkal rendelkező megosztott eredetik kihagyásra kerülnek. Ha importálások, figyelt mappák, exportálások, oldalfájl írás vagy fénykép betöltések aktívak, a Lumenark megkéri Önt, hogy várjon és próbálja újra. A Lumenark nem tudja visszavonni ezt a műveletet, és törli a könyvtár visszavonási/újra előzményeit. Ha egy fájl meghibásodik, a korábbi fájlok már a kukában lehetnek; a jelentés felsorolja őket. Állítsa helyre az OS-en keresztül és importálja újra{ $note-kind ->
    [zero] { "" }
    [told] { " " }A megosztott projekttel rendelkező másokat értesítjük, és fájljaik is megmaradnak.
   *[told-and-deleted] { " " }A megosztott projekttel rendelkező másokat értesítjük, és az általuk kapott fájlok a kukájukba kerülnek.
}
action-move-to-trash = Áthelyezés a kukába
library-trash-warning = ⚠ A fájlok elhagyják a jelenlegi mappáikat. Ez különálló a csak katalógusbeli eltávolítástól
library-error-trash-save-edits = A fájlok nem kerültek áthelyezésre, mert a módosítások mentése nem sikerült: { $technical-details }
library-error-files-not-moved-busy = A fájlok nem kerültek áthelyezésre: Várja meg, amíg az importálások, figyelt mappák, exportálások, oldalfájl írás és fénykép betöltések befejeződnek, majd próbálja újra
library-status-trash = { $removed-kind ->
    [zero] Nincs fénykép eltávolítva a könyvtárból
   *[nonzero] Áthelyezve { $removed ->
        [one] { $removed } fénykép
       *[other] { $removed } fénykép
    } a kukába
}{ $failed-kind ->
    [zero] { " (" }{ $files } fájl{ ")" }
   *[nonzero] { "; " }{ $failed ->
        [one] { $failed } fénykép
       *[other] { $failed } fénykép
    } sikertelen
}{ $details-kind ->
    [zero] { "" }
   *[nonzero] { ": " }{ $problem-kind ->
        [refresh-failed] A fájlok áthelyezésre kerültek, de a könyvtár frissítése nem sikerült: { $technical-details }
        [recheck-photo-failed] A fénykép feldolgozás előtti újraellenőrzése nem lehetséges: { $technical-details }
        [changed-before-processing] A katalógus vagy a fájlok megváltoztak a feldolgozás előtt. Bejegyzései megmaradtak; próbálja újra a kuka műveletet
        [catalog-changed-during-move] A katalógus megváltozott a fájlok áthelyezése közben. Bejegyzései megmaradtak; további fájlok nem kerültek áthelyezésre
        [recheck-catalog-failed] A katalógus újraellenőrzése nem lehetséges a fájlok áthelyezése közben: { $technical-details }. Bejegyzései megmaradtak; további fájlok nem kerültek áthelyezésre
        [move-failed] A(z) { $problem-path } áthelyezése a kukába nem lehetséges: { $technical-details }
        [catalog-changed-retry] A katalógus megváltozott a fájlok áthelyezése közben. Bejegyzései megmaradtak; próbálja újra a kuka műveletet
        [catalog-remove-failed] A fájlok a kukába kerültek, de a katalógus bejegyzések eltávolítása nem sikerült: { $technical-details }
        [same-file-as-companion] Az eredeti és a társa ugyanaz a fájl
        [compare-companion-failed] Az eredeti és a társának összehasonlítása nem lehetséges: { $technical-details }
        [inspect-sidecars-failed] A(z) { $problem-path } oldalfájljainak vizsgálata nem lehetséges: { $technical-details }
        [sidecar-cataloged-as-photo] A(z) { $problem-path } oldalfájl fényképként is katalogizálva van itt: { $problem-other }
        [check-sidecar-cataloged-failed] Nem ellenőrizhető, hogy a(z) { $problem-path } oldalfájl katalogizálva van-e: { $technical-details }
        [check-sidecar-ownership-failed] A(z) { $problem-path } oldalfájl tulajdonjogának ellenőrzése nem lehetséges: { $technical-details }
        [sidecar-shared] A(z) { $problem-path } oldalfájlt { $problem-other } is használja; válassza ki az összes fényképet, amely megosztja
        [file-shared] A(z) { $problem-path } fájlt { $problem-other } is használja (katalógus ID: { $problem-catalog-id }). Válassza ki az összes virtuális másolatot és referenciát, mielőtt a kukába helyezi
        [not-regular-file] A(z) { $problem-path } nem szabályos fájl
        [file-missing] A(z) { $problem-path } hiányzik
        [file-inaccessible] A(z) { $problem-path } nem érhető el: { $technical-details }
        [check-shared-failed] Nem ellenőrizhető, hogy a(z) { $problem-path } megosztott-e: { $technical-details }
        [duplicate-path-in-plan] A(z) { $problem-path } egynél több elérési úttal rendelkezik a törlési tervben; az érintett egységekhez egy fájl sem került áthelyezésre
        [same-file-check-failed] Nem ellenőrizhető, hogy a(z) { $problem-path } és a(z) { $problem-other } ugyanaz a fájl-e: { $technical-details }; az érintett egységekhez egy fájl sem került áthelyezésre
       *[raw] { $technical-details }
    }
}
library-trash-report-title = ⚠ A kuka művelet figyelmet igényel
library-trash-report-text = A sikertelen fényképek a könyvtárban maradnak. A már áthelyezett fájlok az OS kukájában vannak, és a Lumenark nem tudja visszagörgetni őket
library-trash-failure = { $path }{"\u000A"}Technikai részletek: { $problem-kind ->
    [refresh-failed] A fájlok áthelyezésre kerültek, de a könyvtár frissítése nem sikerült: { $technical-details }
    [recheck-photo-failed] A fénykép feldolgozás előtti újraellenőrzése nem lehetséges: { $technical-details }
    [changed-before-processing] A katalógus vagy a fájlok megváltoztak a feldolgozás előtt. Bejegyzései megmaradtak; próbálja újra a kuka műveletet
    [catalog-changed-during-move] A katalógus megváltozott a fájlok áthelyezése közben. Bejegyzései megmaradtak; további fájlok nem kerültek áthelyezésre
    [recheck-catalog-failed] A katalógus újraellenőrzése nem lehetséges a fájlok áthelyezése közben: { $technical-details }. Bejegyzései megmaradtak; további fájlok nem kerültek áthelyezésre
    [move-failed] A(z) { $problem-path } áthelyezése a kukába nem lehetséges: { $technical-details }
    [catalog-changed-retry] A katalógus megváltozott a fájlok áthelyezése közben. Bejegyzései megmaradtak; próbálja újra a kuka műveletet
    [catalog-remove-failed] A fájlok a kukába kerültek, de a katalógus bejegyzések eltávolítása nem sikerült: { $technical-details }
    [same-file-as-companion] Az eredeti és a társa ugyanaz a fájl
    [compare-companion-failed] Az eredeti és a társának összehasonlítása nem lehetséges: { $technical-details }
    [inspect-sidecars-failed] A(z) { $problem-path } oldalfájljainak vizsgálata nem lehetséges: { $technical-details }
    [sidecar-cataloged-as-photo] A(z) { $problem-path } oldalfájl fényképként is katalogizálva van itt: { $problem-other }
    [check-sidecar-cataloged-failed] Nem ellenőrizhető, hogy a(z) { $problem-path } oldalfájl katalogizálva van-e: { $technical-details }
    [check-sidecar-ownership-failed] A(z) { $problem-path } oldalfájl tulajdonjogának ellenőrzése nem lehetséges: { $technical-details }
    [sidecar-shared] A(z) { $problem-path } oldalfájlt { $problem-other } is használja; válassza ki az összes fényképet, amely megosztja
    [file-shared] A(z) { $problem-path } fájlt { $problem-other } is használja (katalógus ID: { $problem-catalog-id }). Válassza ki az összes virtuális másolatot és referenciát, mielőtt a kukába helyezi
    [not-regular-file] A(z) { $problem-path } nem szabályos fájl
    [file-missing] A(z) { $problem-path } hiányzik
    [file-inaccessible] A(z) { $problem-path } nem érhető el: { $technical-details }
    [check-shared-failed] Nem ellenőrizhető, hogy a(z) { $problem-path } megosztott-e: { $technical-details }
    [duplicate-path-in-plan] A(z) { $problem-path } egynél több elérési úttal rendelkezik a törlési tervben; az érintett egységekhez egy fájl sem került áthelyezésre
    [same-file-check-failed] Nem ellenőrizhető, hogy a(z) { $problem-path } és a(z) { $problem-other } ugyanaz a fájl-e: { $technical-details }; az érintett egységekhez egy fájl sem került áthelyezésre
   *[raw] { $technical-details }
}{ $moved-kind ->
    [zero] { "" }
   *[nonzero] { "\u000A" }Már a kukába helyezve:{ $moved }
}
library-trash-see-report = Jelentés megtekintése
# problem-kind is a stable TrashProblem key; problem-path, problem-other, and
# problem-catalog-id are raw payloads; technical-details is the raw OS or
# service diagnostic. The "Technical details: " prefix matches the previous
# TechnicalDetails wrapper used at the refresh-error display site.
trash-problem-text = Technikai részletek: { $problem-kind ->
    [refresh-failed] A fájlok áthelyezésre kerültek, de a könyvtár frissítése nem sikerült: { $technical-details }
    [recheck-photo-failed] A fénykép feldolgozás előtti újraellenőrzése nem lehetséges: { $technical-details }
    [changed-before-processing] A katalógus vagy a fájlok megváltoztak a feldolgozás előtt. Bejegyzései megmaradtak; próbálja újra a kuka műveletet
    [catalog-changed-during-move] A katalógus megváltozott a fájlok áthelyezése közben. Bejegyzései megmaradtak; további fájlok nem kerültek áthelyezésre
    [recheck-catalog-failed] A katalógus újraellenőrzése nem lehetséges a fájlok áthelyezése közben: { $technical-details }. Bejegyzései megmaradtak; további fájlok nem kerültek áthelyezésre
    [move-failed] A(z) { $problem-path } áthelyezése a kukába nem lehetséges: { $technical-details }
    [catalog-changed-retry] A katalógus megváltozott a fájlok áthelyezése közben. Bejegyzései megmaradtak; próbálja újra a kuka műveletet
    [catalog-remove-failed] A fájlok a kukába kerültek, de a katalógus bejegyzések eltávolítása nem sikerült: { $technical-details }
    [same-file-as-companion] Az eredeti és a társa ugyanaz a fájl
    [compare-companion-failed] Az eredeti és a társának összehasonlítása nem lehetséges: { $technical-details }
    [inspect-sidecars-failed] A(z) { $problem-path } oldalfájljainak vizsgálata nem lehetséges: { $technical-details }
    [sidecar-cataloged-as-photo] A(z) { $problem-path } oldalfájl fényképként is katalogizálva van itt: { $problem-other }
    [check-sidecar-cataloged-failed] Nem ellenőrizhető, hogy a(z) { $problem-path } oldalfájl katalogizálva van-e: { $technical-details }
    [check-sidecar-ownership-failed] A(z) { $problem-path } oldalfájl tulajdonjogának ellenőrzése nem lehetséges: { $technical-details }
    [sidecar-shared] A(z) { $problem-path } oldalfájlt { $problem-other } is használja; válassza ki az összes fényképet, amely megosztja
    [file-shared] A(z) { $problem-path } fájlt { $problem-other } is használja (katalógus ID: { $problem-catalog-id }). Válassza ki az összes virtuális másolatot és referenciát, mielőtt a kukába helyezi
    [not-regular-file] A(z) { $problem-path } nem szabályos fájl
    [file-missing] A(z) { $problem-path } hiányzik
    [file-inaccessible] A(z) { $problem-path } nem érhető el: { $technical-details }
    [check-shared-failed] Nem ellenőrizhető, hogy a(z) { $problem-path } megosztott-e: { $technical-details }
    [duplicate-path-in-plan] A(z) { $problem-path } egynél több elérési úttal rendelkezik a törlési tervben; az érintett egységekhez egy fájl sem került áthelyezésre
    [same-file-check-failed] Nem ellenőrizhető, hogy a(z) { $problem-path } és a(z) { $problem-other } ugyanaz a fájl-e: { $technical-details }; az érintett egységekhez egy fájl sem került áthelyezésre
   *[raw] { $technical-details }
}

# Library sidecar writing and re-import. Paths, property names, values, and
# reasons are raw. The *-kind arguments are "zero" or "nonzero".
library-save-sidecars = Módosítások és metaadatok mentése oldalfájlba
library-save-sidecars-hint = XMP fájlt hoz létre vagy frissít minden fénykép mellett. Más alkalmazások olvashatják belőle az értékeléseket, kulcsszavakat, címeket és egyebeket. A módosítások is benne vannak, de csak a Lumenark érti őket
library-reimport-sidecars = Metaadatok újraimportálása oldalfájlból…
library-error-find-sidecar-changes = Az oldalfájlok változásainak keresése nem sikerült: { $technical-details }
library-error-write-sidecars = Az oldalfájlok írása nem sikerült: { $technical-details }
library-status-sidecars-not-written = { $count ->
    [one] { $count } oldalfájl nem íródott, lásd a beállításokat
   *[other] { $count } oldalfájl nem íródott, lásd a beállításokat
}{ $details-kind ->
    [zero] { "" }
   *[nonzero] { ": " }{ $technical-details }
}
library-status-sidecars-unread = { $count ->
    [one] { $count } oldalfájl más metaadatokkal nem íródott felül, lásd a beállításokat
   *[other] { $count } oldalfájl más metaadatokkal nem íródott felül, lásd a beállításokat
}
library-error-sidecars-save-edits = Az oldalfájlok nem mentődtek, mert a módosítások mentése nem sikerült: { $technical-details }
library-status-saving-sidecars = Oldalfájlok mentése…
library-error-save-sidecars = Az oldalfájlok mentése nem sikerült: { $technical-details }
library-status-sidecars-saved = Oldalfájlok: { $saved } mentve{ $empty-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $empty } mentendő nélkül
}{ $copies-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $copies } nem mentve, mert a virtuális másolatoknak nincs oldalfájlja
}{ $unread-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $unread } más metaadatokkal nem felülírva
}{ $failed-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $failed } sikertelen
}{ $details-kind ->
    [zero] { "" }
   *[nonzero] { ": " }{ $technical-details }
}
library-overwrite-question = Felülírja ennyi fénykép oldalfájljait: { $count ->
    [one] { $count } fénykép
   *[other] { $count } fénykép
}?
library-overwrite-text = Ezek a fájlok olyan értékeléseket, kulcsszavakat, címeket vagy módosításokat tartalmaznak, amelyek nincsenek a könyvtárban. Ezek a standard értékek elveszhetnek, ha felülírja a fájlokat. Megtartásukhoz szakítsa meg, és először importálja újra a metaadatokat. Más alkalmazások módosításai a fájlokban maradnak. Az ismeretlen vagy újabb megjegyzések továbbra is blokkolják a felülírást; kifejezetten importálja újra őket, hogy a szálak egyesíthetők legyenek.
action-overwrite = Felülírás
library-error-overwrite-sidecars = Az oldalfájlok felülírása nem sikerült: { $technical-details }
library-overwrite-sidecars-question = Felülírja az oldalfájlokat?
library-overwrite-sidecars-text = Az csak ezekben a fájlokban létező értékelések, kulcsszavak, címek és egyéb standard értékek elveszhetnek. Más alkalmazások módosításai a fájlokban maradnak. Az ismeretlen vagy újabb megjegyzések továbbra is blokkolják a felülírást, és kifejezett újraimportálást igényelnek a szálak egyesítéséhez.
library-reimport-question = Újraimportálja a metaadatokat az oldalfájlokból?
library-reimport-text = A könyvtár standard metaadatai, például az értékelések és kulcsszavak, felülírásra kerülnek az XMP oldalfájlokban lévőkkel. Ez nem vonható vissza. A módosítások csak akkor íródnak felül, ha a Lumenark írta őket, és az előzményekben maradnak. A megjegyzések stabil azonosító és revízió alapján egyesülnek a csere helyett; az olvashatatlan megjegyzés borítékok jelentésre kerülnek, és részlegesen nem importálódnak.
action-reimport = Újraimportálás
library-reimport-preview-question = Újraimportál ennyi fényképet: { $count ->
    [one] { $count } fénykép
   *[other] { $count } fénykép
}?
library-reimport-preview-text = A standard és egyéni metaadatok felülírásra kerülnek ezzel az újraimportálással. A megjegyzések stabil azonosító és revízió alapján egyesülnek, így mindkét oldal egyedi bejegyzései túlélnek; egy olvashatatlan boríték jelentésre kerül anélkül, hogy bejegyzései részlegesen importálódnának. Tekintse át az idegen előhívási leképezéseket és az összes kompatibilitási problémát. A megerősített idegen leképezések csak a megfelelő globális vezérlőiket módosítják; a nem kapcsolódó előhívási módosítások és az idegen XMP megmaradnak.
library-error-preview-reimport = Az újraimportálás előnézete nem sikerült: { $technical-details }
library-error-reimport = A metaadatok újraimportálása nem sikerült: { $technical-details }
library-status-reimport = Metaadatok: { $replaced } újraimportálva{ $without-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $without } oldalfájl nélkül
}{ $orphaned-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $orphaned } módosítások nélkül, amelyek egy eltávolított másolathoz tartoznak
}{ $developed-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $developed } idegen előhívási leképezés
}{ $comments-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $comments } nem importált megjegyzésekkel
}{ $failed-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $failed } sikertelen
}{ $details-kind ->
    [zero] { "" }
   *[nonzero] { ": " }{ $technical-details }
}
library-sidecar-native-graph = A natív Lumenark gráf elsőbbséget élvez az idegen beállításokkal szemben.
library-sidecar-custom-metadata = Egyéni metaadatok
library-sidecar-custom-metadata-issue = { $field }: { $kind ->
    [invalid-envelope] Érvénytelen egyéni metaadat boríték
    [unsupported-version] Nem támogatott egyéni metaadat verzió
    [invalid-definition] Érvénytelen egyéni mező definíció
    [unsupported-definition] Nem támogatott egyéni mező definíció
    [definition-conflict] Ütköző egyéni mező definíció
    [duplicate-field] Duplikált egyéni mező
   *[invalid-value] Érvénytelen egyéni mező érték
}
library-sidecar-comments-not-imported = Nem importált megjegyzések: { $reason }
library-sidecar-assumed-process = feltételezett 2012-es folyamat
library-sidecar-unknown-process = ismeretlen
library-sidecar-mapping-summary = { $source } — { $mapping-version }. leképezés, { $process } folyamat. A paraméter leképezések nem garantálják a pixelazonosságot.
library-sidecar-not-read = Nem olvasott oldalfájlok
library-sidecar-settings-text = XMP oldalfájlok írása a fényképek mellé
library-sidecar-settings-hint = Más alkalmazások olvashatják belőlük az értékeléseket, kulcsszavakat, címeket és egyebeket. A módosítások is benne vannak, de csak a Lumenark érti őket. Ez fájlokat is létrehoz a már könyvtárban lévő fényképekhez.
library-sidecar-naming = Új fájlok nevei
library-sidecar-naming-with-extension = photo.cr3.xmp (darktable, digiKam)
library-sidecar-naming-without-extension = photo.xmp (Lightroom, Capture One)
library-sidecar-writing = Oldalfájlok írása…
library-sidecar-missing-photos = { $count ->
    [one] { $count } fénykép nem található. Csatlakoztassa a meghajtójukat az oldalfájlok írásához.
   *[other] { $count } fénykép nem található. Csatlakoztassa a meghajtójukat az oldalfájlok írásához.
}
library-sidecar-not-written = Nem íródott
library-sidecar-unread-title = Olyan metaadatokat tartalmaznak, amelyek nincsenek a könyvtárban
library-sidecar-unread-hint = Megtartásukhoz válassza ki a fényképeket a könyvtárban, és importálja újra a metaadataikat.
action-try-again = Újra
library-sidecar-overwrite = Felülírás…

# Library gallery feedback. Author and gallery names are user content.
library-feedback-new = Új visszajelzés a galériákból: { $count ->
    [one] { $count } fénykép
   *[other] { $count } fénykép
}
library-error-feedback-ask = A galériák visszajelzésének kérése nem sikerült: { $technical-details }
library-error-feedback-store = Egy változás tárolása nem sikerült: { $technical-details }
library-status-feedback-hidden = A látogatók már nem látják
library-status-feedback-shown = A látogatók újra látják
library-error-feedback-change-visible = A látogatók által látottak módosítása nem sikerült: { $technical-details }
library-error-feedback-change-visible-not-found = A látogatók által látottak módosítása nem sikerült: A Hub nem tudta megtenni: A Hub nem ismeri
library-status-feedback-one-new = Egy új megjegyzés vagy értékelés a galériáiban
library-status-feedback-new = { $count } új megjegyzés vagy értékelés a galériáiban
library-error-feedback-store-gallery = Egy galéria visszajelzésének tárolása nem sikerült: { $technical-details }
library-error-feedback-read = A galériák visszajelzésének olvasása nem sikerült: { $technical-details }
library-error-feedback-store-seen = A látottak tárolása nem sikerült: { $technical-details }
library-status-feedback-busy = A Lumenark a Hubot kérdezi. Próbálja újra egy pillanat múlva
library-status-feedback-connect-hub = Először csatlakozzon a Hubhoz, a Beállítások Együttműködés oldalán
library-feedback-from-galleries = Galériákból
library-feedback-average = ★ { $average } { $count } látogatótól
action-use = Használat
library-feedback-use-hint = Adja meg ugyanazt Ön is a fényképnek
library-feedback-used-hint = A fényképnek Ön is megadta ugyanazt
library-feedback-visitor = Látogató
library-feedback-author-hint = „{ $author }”, a(z) „{ $gallery }” galéria látogatója, { $time }
library-feedback-new-badge = Új
library-feedback-gallery = „{ $gallery }” galéria
library-feedback-hidden = Elrejtve
action-show-again = Újra megjelenítés
library-feedback-show-again-hint = A galéria összes látogatója újra látja
action-hide = Elrejtés
library-feedback-hide-hint = A galéria egyetlen látogatója sem látja többé

# Library shared projects. Project, member, and author names are user content;
# { $problem } and { $reason } are raw service diagnostics. { $rights } is a
# stable app-side key; the *-kind arguments are stable app-side keys.
library-status-shared-no-access = Már nincs hozzáférése a(z) „{ $name }” projekthez. Ezen a számítógépen marad, amíg nem törli
library-status-received-changes = { $count ->
    [one] { $count } fénykép
   *[other] { $count } fénykép
} változásai megérkeztek itt: „{ $name }”
library-status-removed-for-everyone = Valaki eltávolított { $count ->
    [one] { $count } fényképet
   *[other] { $count } fényképet
} mindenki számára. A fájlok a kukában vannak
library-error-read-shared-projects = A megosztott projektek olvasása nem sikerült: { $technical-details }
library-error-shared-not-synced = A megosztott projektek nincsenek szinkronizálva: { $technical-details }
library-shared-removed-by = { $by } eltávolította ezt a fényképet a megosztott projektből
library-shared-removed-note = Még ezen a számítógépen van. Amit tesz vele, nem kerül elküldésre másoknak.
library-shared-removed-hint = Megosztott módosításai, értékelései és leírásai visszaállításra kerültek
library-shared-bring-back = Módosítások visszahozása
library-shared-remove-here = Itt is eltávolítás…
library-shared-newer-edits = Valaki a Lumenark egy újabb verziójával szerkesztette ezt a fényképet. Frissítse a Lumenarkot a megtekintéséhez. Addig a módosításai ezen a számítógépen maradnak.
library-error-bring-edits-back = A módosítások visszahozása nem sikerült: { $technical-details }
library-status-edits-back = A módosítások visszakerültek. Az előzményekben visszavonhatja őket
library-shared-limits-view = Egy megosztott projekt fényképét csak megtekintheti. Szerkesztéséhez hozzon létre egy virtuális másolatot, amelyet mások nem látnak, vagy kérjen engedélyt a projekt tulajdonosától.
library-shared-limits-comment = Egy megosztott projekt fényképét megjegyzésekkel láthatja el és értékelheti. Szerkesztéséhez hozzon létre egy virtuális másolatot, amelyet mások nem látnak, vagy kérjen engedélyt a projekt tulajdonosától.
library-note-for-others-delete =  A megosztott projekttel rendelkező másokat értesítjük, és az általuk kapott fájlok a kukájukba kerülnek.
library-note-for-others-keep =  A megosztott projekttel rendelkező másokat értesítjük, és fájljaik is megmaradnak.
library-error-retry-sync = Az újrapróbálkozás nem sikerült: { $technical-details }
library-sign-synced = Megosztott, szinkronizálva
library-sign-busy = Megosztott, szinkronizálás alatt
library-sign-off = Megosztott, offline
library-sign-attention = Megosztott, figyelmet igényel
library-sign-ended = Már nincs hozzáférése ehhez a projekthez. Ezen a számítógépen marad, amíg nem törli
library-sign-conflict-one = Ön és valaki más ugyanazt az értéket módosította. Kattintson a döntéshez
library-sign-conflicts = Ön és mások ugyanazt a(z) { $count } értéket módosították. Kattintson a döntéshez
library-sign-refused = { $count ->
    [one] A Hub egy változást nem fogadott el
   *[other] A Hub { $count } változást nem fogadott el
}
library-sign-too-new = Valaki a Lumenark egy újabb verziójával szerkesztett fényképeket. Frissítse a megtekintésükhöz
library-sign-hub-off = A Lumenark Hub ki van kapcsolva, vagy ez a projekt egy másikon van{ $waiting-kind ->
    [zero] { "" }
    [one] { ". Egy fénykép vagy mappa küldésre vár" }
   *[many] { ". " }{ $waiting } fénykép vagy mappa küldésre vár
}
library-sign-problem = { $problem }{ $waiting-kind ->
    [zero] { "" }
    [one] { ". Egy fénykép vagy mappa küldésre vár" }
   *[many] { ". " }{ $waiting } fénykép vagy mappa küldésre vár
}
library-sign-trash-problem = Valaki fényképeket távolított el mindenki számára, de { $problem-kind ->
    [refresh-failed] A fájlok áthelyezésre kerültek, de a könyvtár frissítése nem sikerült: { $technical-details }
    [recheck-photo-failed] A fénykép feldolgozás előtti újraellenőrzése nem lehetséges: { $technical-details }
    [changed-before-processing] A katalógus vagy a fájlok megváltoztak a feldolgozás előtt. Bejegyzései megmaradtak; próbálja újra a kuka műveletet
    [catalog-changed-during-move] A katalógus megváltozott a fájlok áthelyezése közben. Bejegyzései megmaradtak; további fájlok nem kerültek áthelyezésre
    [recheck-catalog-failed] A katalógus újraellenőrzése nem lehetséges a fájlok áthelyezése közben: { $technical-details }. Bejegyzései megmaradtak; további fájlok nem kerültek áthelyezésre
    [move-failed] A(z) { $problem-path } áthelyezése a kukába nem lehetséges: { $technical-details }
    [catalog-changed-retry] A katalógus megváltozott a fájlok áthelyezése közben. Bejegyzései megmaradtak; próbálja újra a kuka műveletet
    [catalog-remove-failed] A fájlok a kukába kerültek, de a katalógus bejegyzések eltávolítása nem sikerült: { $technical-details }
    [same-file-as-companion] Az eredeti és a társa ugyanaz a fájl
    [compare-companion-failed] Az eredeti és a társának összehasonlítása nem lehetséges: { $technical-details }
    [inspect-sidecars-failed] A(z) { $problem-path } oldalfájljainak vizsgálata nem lehetséges: { $technical-details }
    [sidecar-cataloged-as-photo] A(z) { $problem-path } oldalfájl fényképként is katalogizálva van itt: { $problem-other }
    [check-sidecar-cataloged-failed] Nem ellenőrizhető, hogy a(z) { $problem-path } oldalfájl katalogizálva van-e: { $technical-details }
    [check-sidecar-ownership-failed] A(z) { $problem-path } oldalfájl tulajdonjogának ellenőrzése nem lehetséges: { $technical-details }
    [sidecar-shared] A(z) { $problem-path } oldalfájlt { $problem-other } is használja; válassza ki az összes fényképet, amely megosztja
    [file-shared] A(z) { $problem-path } fájlt { $problem-other } is használja (katalógus ID: { $problem-catalog-id }). Válassza ki az összes virtuális másolatot és referenciát, mielőtt a kukába helyezi
    [not-regular-file] A(z) { $problem-path } nem szabályos fájl
    [file-missing] A(z) { $problem-path } hiányzik
    [file-inaccessible] A(z) { $problem-path } nem érhető el: { $technical-details }
    [check-shared-failed] Nem ellenőrizhető, hogy a(z) { $problem-path } megosztott-e: { $technical-details }
    [duplicate-path-in-plan] A(z) { $problem-path } egynél több elérési úttal rendelkezik a törlési tervben; az érintett egységekhez egy fájl sem került áthelyezésre
    [same-file-check-failed] Nem ellenőrizhető, hogy a(z) { $problem-path } és a(z) { $problem-other } ugyanaz a fájl-e: { $technical-details }; az érintett egységekhez egy fájl sem került áthelyezésre
   *[raw] { $technical-details }
}
library-sign-waiting-files = Megosztott. Várakozás ennyi fénykép fájljaira: { $count ->
    [one] { $count } fénykép
   *[other] { $count } fénykép
} egy másik számítógépről
library-sign-synced-time = Megosztott. Minden szinkronizálva{ $time-kind ->
    [zero] { "" }
   *[nonzero] { ", utoljára: " }{ $time }
}
library-sign-syncing = Megosztott. Szinkronizálás{ $waiting-kind ->
    [zero] { "" }
    [one] { ". Egy fénykép vagy mappa küldésre vár" }
   *[many] { ". " }{ $waiting } fénykép vagy mappa küldésre vár
}

# Library awaited-photo previews.
library-awaited-video-short = Nincs ezen a számítógépen
library-awaited-video-long = Ez a videó egy másik számítógépen van. Ebben a projektben csak fényképek előnézetei kerülnek megosztásra
library-awaited-no-file-short = A fájl még nincs itt
library-awaited-no-file-long = A fájl egy másik számítógépen van. Akkor érkezik meg, amikor ott nyitva van a Lumenark
library-awaited-outdated-short = Új előnézetre vár
library-awaited-outdated-long = Valaki szerkesztette ezt a fényképet az előnézet készítése után. Új érkezik, amikor a Lumenark nyitva van egy olyan számítógépen, amelyen az eredeti megvan
library-awaited-preview-short = Előnézet
library-awaited-preview-original-long = Az eredeti úton van. Akkor szerkesztheti a fényképet, amikor itt van
library-awaited-preview-only-long = Ebben a projektben csak előnézetek kerülnek megosztásra. Értékelheti és leírhatja a fényképet, de nem szerkesztheti

# Library shared-projects window. { $rights } and { $field } are stable
# app-side keys.
library-rights-name = { $rights ->
    [owner] Öné
    [edit] Szerkesztheti
    [comment-and-rate] Megjegyzéseket írhat és értékelhet
   *[view] Megtekintheti
}
library-connect-hub = Először csatlakozzon a Hubhoz, a Beállítások Együttműködés oldalán
library-connect-hub-page = Először csatlakozzon a Hubhoz, a Beállítások Együttműködés oldalán.
library-shared-projects-title = Megosztott projektek
library-shared-on-this-computer = Ezen a számítógépen
library-shared-none-can-share = Nincs. Egy projekt megosztásához válassza a „Megosztás…” lehetőséget a menüjében.
library-shared-none-cannot-share = Nincs. Egy projektben való részvételhez adjon meg egy meghívó kódot.
library-waiting-for-hub = Várakozás a Hubra…
library-shared-too-large = { $count ->
    [one] { $count } fénykép
   *[other] { $count } fénykép
} nem küldhető el, mert a Hub nem fogad ekkora fájlokat
library-shared-show-photos = Fényképek megjelenítése
library-shared-decide = Döntés…
library-shared-delete-received = Kapott fájlok törlése…
library-shared-keep-normal = Megtartás normál projektként…
library-shared-keep-only-here = Csak itt megtartás
library-shared-keep-only-here-hint = Ne küldje el azokat a változásokat, amelyeket a Hub nem fogadott el. Mások nem látják őket
library-shared-only-in-hub = Csak a Hubon
library-shared-none-other = Nincs. Az más számítógépeken megosztott vagy csatlakozott projektjei itt jelennek meg.
library-shared-add-to-computer = Hozzáadás ehhez a számítógéphez
library-shared-join-with-code = Csatlakozás kóddal
library-shared-code-hint = Meghívó kódja
library-shared-join = Csatlakozás
library-share-question = Megosztja a(z) „{ $name }” projektet?
library-share-question-text = { $count ->
    [one] { $count } fénykép
   *[other] { $count } fénykép
} módosításaival, értékeléseivel, kulcsszavaival, leírásaival, helyeivel és megjegyzéseivel együtt elküldésre kerül ide: { $server }, és a későbbi változások is. Aki ezt a Hubot futtatja, láthatja őket.
library-share-send-originals = Eredeti fájlok küldése
library-share-originals-hint = Mások szerkeszthetik a fényképeket, és azonnal láthatják az összes módosítást.
library-share-previews-hint = Mások csak kisebb képeket kapnak, amelyeket értékelhetnek és leírhatnak.
library-share-files-hint = A fájlok elküldésre kerülnek, amíg a Lumenark nyitva van ezen a számítógépen.
action-share = Megosztás
library-stop-sharing-question = Leállítja a megosztást?
library-stop-sharing-text = Normál projektté válik ezen a számítógépen, az összes fényképpel és módosítással. A még el nem küldött változások csak itt maradnak.{ $without-kind ->
    [zero] { "" }
   *[nonzero] { "\u000A\u000A" }Ennyi fénykép eredetije: { $without ->
        [one] { $without } fénykép
       *[other] { $without } fénykép
    } nincs ezen a számítógépen. Többé nem érkeznek meg, és ezután nincs róluk előnézet.
}
library-stop-sharing-accept = Megosztás leállítása
library-stop-for-everybody = Mindenkinek
library-stop-for-everybody-hint = Mások megtartják, amijük van, de több változást nem kapnak.
library-leave-question = Kilép a projektből?
library-leave-text = Több változást nem kap, egyik számítógépén sem. A tulajdonos újra meghívhatja. A még el nem küldött változásai csak itt maradnak.
action-leave = Kilépés
library-leave-delete-received = A kapottak törlése
library-leave-delete-hint = Mások fájljai a kukába kerülnek, és fényképeik valamint az Ön róluk szóló módosításai eltávolításra kerülnek a könyvtárból. Ezt a Lumenarkban nem vonhatja vissza. Az Ön által hozzáadott fényképek megmaradnak.
library-leave-keep-hint = Normál projektté válik ezen a számítógépen, az összes fényképpel és módosítással.
library-delete-received-question = Törli a kapott fájlokat?
library-delete-received-text = Mások ennyi fényképének fájljai: { $count ->
    [one] { $count } fénykép
   *[other] { $count } fénykép
} a kukába kerülnek. A fényképek és az Ön róluk szóló módosításai eltávolításra kerülnek a könyvtárból. Ezt a Lumenarkban nem vonhatja vissza. Az Ön által hozzáadott fényképek megmaradnak.
library-keep-normal-question = Megtartja normál projektként?
library-keep-normal-text = Minden fénykép és módosítás megmarad. Többé nem kapcsolódik a megosztott projekthez.
action-keep = Megtartás
library-status-project-shared = A(z) „{ $name }” megosztott
library-error-share-project = A projekt megosztása nem sikerült: { $technical-details }
library-status-project-not-shared = A projekt többé nem megosztott ezen a számítógépen
library-error-stop-sharing = A megosztás leállítása nem sikerült: { $technical-details }
library-status-project-already-here = Ez a projekt már ezen a számítógépen van
library-status-receiving-project = „{ $name }” fogadása
library-error-add-project = A projekt hozzáadása nem sikerült: { $technical-details }
library-error-leave-project = A projekt elhagyása nem sikerült: { $technical-details }
library-status-moving-received-files = A kapott fájlok áthelyezése a kukába…
library-error-delete-received-files = A kapott fájlok törlése nem sikerült: { $technical-details }
library-error-received-not-deleted = { $count ->
    [one] { $count } fénykép
   *[other] { $count } fénykép
} nem törölhető és a könyvtárban marad: { $problem-kind ->
    [refresh-failed] A fájlok áthelyezésre kerültek, de a könyvtár frissítése nem sikerült: { $technical-details }
    [recheck-photo-failed] A fénykép feldolgozás előtti újraellenőrzése nem lehetséges: { $technical-details }
    [changed-before-processing] A katalógus vagy a fájlok megváltoztak a feldolgozás előtt. Bejegyzései megmaradtak; próbálja újra a kuka műveletet
    [catalog-changed-during-move] A katalógus megváltozott a fájlok áthelyezése közben. Bejegyzései megmaradtak; további fájlok nem kerültek áthelyezésre
    [recheck-catalog-failed] A katalógus újraellenőrzése nem lehetséges a fájlok áthelyezése közben: { $technical-details }. Bejegyzései megmaradtak; további fájlok nem kerültek áthelyezésre
    [move-failed] A(z) { $problem-path } áthelyezése a kukába nem lehetséges: { $technical-details }
    [catalog-changed-retry] A katalógus megváltozott a fájlok áthelyezése közben. Bejegyzései megmaradtak; próbálja újra a kuka műveletet
    [catalog-remove-failed] A fájlok a kukába kerültek, de a katalógus bejegyzések eltávolítása nem sikerült: { $technical-details }
    [same-file-as-companion] Az eredeti és a társa ugyanaz a fájl
    [compare-companion-failed] Az eredeti és a társának összehasonlítása nem lehetséges: { $technical-details }
    [inspect-sidecars-failed] A(z) { $problem-path } oldalfájljainak vizsgálata nem lehetséges: { $technical-details }
    [sidecar-cataloged-as-photo] A(z) { $problem-path } oldalfájl fényképként is katalogizálva van itt: { $problem-other }
    [check-sidecar-cataloged-failed] Nem ellenőrizhető, hogy a(z) { $problem-path } oldalfájl katalogizálva van-e: { $technical-details }
    [check-sidecar-ownership-failed] A(z) { $problem-path } oldalfájl tulajdonjogának ellenőrzése nem lehetséges: { $technical-details }
    [sidecar-shared] A(z) { $problem-path } oldalfájlt { $problem-other } is használja; válassza ki az összes fényképet, amely megosztja
    [file-shared] A(z) { $problem-path } fájlt { $problem-other } is használja (katalógus ID: { $problem-catalog-id }). Válassza ki az összes virtuális másolatot és referenciát, mielőtt a kukába helyezi
    [not-regular-file] A(z) { $problem-path } nem szabályos fájl
    [file-missing] A(z) { $problem-path } hiányzik
    [file-inaccessible] A(z) { $problem-path } nem érhető el: { $technical-details }
    [check-shared-failed] Nem ellenőrizhető, hogy a(z) { $problem-path } megosztott-e: { $technical-details }
    [duplicate-path-in-plan] A(z) { $problem-path } egynél több elérési úttal rendelkezik a törlési tervben; az érintett egységekhez egy fájl sem került áthelyezésre
    [same-file-check-failed] Nem ellenőrizhető, hogy a(z) { $problem-path } és a(z) { $problem-other } ugyanaz a fájl-e: { $technical-details }; az érintett egységekhez egy fájl sem került áthelyezésre
   *[raw] { $technical-details }
}
library-status-removed-others = Mások { $count ->
    [one] { $count } fényképe
   *[other] { $count } fényképe
} eltávolítva erről a számítógépről
library-status-changes-stay-here = Ezek a változások csak ezen a számítógépen maradnak
library-error-keep-changes = A változások megtartása nem sikerült: { $technical-details }
library-error-store-project-settings = A projekt beállításainak tárolása nem sikerült: { $technical-details }
library-member-rights = { $rights ->
    [view] Megtekintés
    [comment-and-rate] Megjegyzés és értékelés
    [edit] Szerkesztés
   *[owner] Tulajdonos
}
library-member-rights-hint = { $rights ->
    [view] Látják a fényképeket az összes módosítással, és megkapják a fájlokat.
    [comment-and-rate] Megjegyzéseket is írhatnak, csillagokat adhatnak, és színcímkéket állíthatnak be.
   *[edit] Mindent módosíthatnak, és fényképeket is hozzáadhatnak és eltávolíthatnak.
}
library-members-owner-only = Csak a projekt tulajdonosa hívhat meg és távolíthat el embereket.
library-members-delete-files = Fájlok törlése mindenki számára
library-members-delete-files-hint = Ha valaki eltávolít egy fényképet a projektből, a mások által kapott fájl a kukájukba kerül. Az általuk saját maguk hozzáadott fájlok mindig megmaradnak, és a még el nem küldött változásokkal rendelkező fényképek is. Enélkül a kapott fájlok soha nem törlődnek.
library-members-header = Tagok
action-refresh = Frissítés
library-members-nobody = Másnak nincs hozzáférése.
library-members-since = { $date } óta
library-members-remove = Eltávolítás…
library-members-invite = Valaki meghívása
library-members-no-permissions = A Hub ezen verziójának nincsenek engedélyei, így minden meghívott mindent módosíthat. Frissítse a Hubot, hogy kiválaszthassa, mit tehetnek.
library-members-they-can = Ők tudnak
library-members-create-code = Kód létrehozása
library-members-invitation-text = Egy személynek, a(z) „{ $rights }” engedéllyel. Még { $minutes } percig működik.
library-members-invitation-hint = Szükségük van a Hub címére is. Mindkettőt a Beállítások Együttműködés oldalán adják meg, vagy csak a kódot a „Megosztott projektek” részben, ha már ezt a Hubot használják.
library-members-title = Emberek itt: „{ $name }”
library-members-remove-question = Eltávolítja { $name } személyt a projektből?
library-members-remove-text = Több változást nem kap, egyik számítógépén sem. A már megkapott fájlok és módosítások nála maradnak, és senki sem veheti el azokat.
library-conflict-field = { $field ->
    [edits] Módosítások
    [rating] Értékelés
    [color] Színcímke
    [flag] Jelző
    [title] Cím
    [caption] Felirat
    [creator] Készítő
    [copyright] Szerzői jog
    [location] Hely
    [capture-time] Rögzítési idő
    [custom] Egyéni mező
    [name] Név
   *[value] Érték
}
library-conflict-value-none = Nincs
library-conflict-value-rating = { $value } / 5 csillag
library-conflict-value-rejected = Elutasítva
library-conflict-value-picked = Kiválasztva
library-conflict-value-removed = Eltávolítva
library-conflicts-title = Ön és mások által módosítva
library-conflicts-text = Ön és valaki más egyszerre módosította ezeket az értékeket. Fényképei az Ön értékeit tartják meg, amíg nem dönt, és mások a sajátjukat.
library-conflicts-keep-mine = Összes saját megtartása…
library-conflicts-use-theirs = Összes másik használata…
library-conflicts-field-of = { $field } ennek: { $name }
library-conflicts-you = Ön
library-conflicts-keep-mine-button = Saját megtartása
library-conflicts-use-theirs-button = Másik használata
library-conflicts-use-all-question = Használja mások { $count } értékét?
library-conflicts-keep-all-question = Megtartja a saját { $count } értékét?
library-conflicts-use-all-text = Az Önéi felülírásra kerülnek. Módosításai a fényképek előzményeiben maradnak, de értékelései, címkéi és leírásai nem hozhatók vissza.
library-conflicts-keep-all-text = Mások értékeit felülírják az összes számítógépen. A módosítások a fényképek előzményeiben maradnak.
library-conflicts-use-for-all = Használat mindenre
library-error-read-conflicts = A döntendők olvasása nem sikerült: { $technical-details }
library-error-store-decision = A döntés tárolása nem sikerült: { $technical-details }

# Import progress, reports, views, and history merged from the parent branch.
import-summary = { $state ->
    [pending] Importálás nem indult
    [running] Importálás fut
    [interrupted] Importálás megszakítva
    [failed] Importálás sikertelen
    [cancelled] Importálás leállítva
   *[completed] Importálás befejezve
}: { $added } hozzáadva{ $combined-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $combined } JPEG egyesítve RAW-val
}{ $duplicates-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $duplicates } már a könyvtárban
}{ $found-again-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $found-again } újra megtalálva
}{ $replaced-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $replaced } kicserélve
}{ $with-sidecar-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $with-sidecar } XMP oldalfájllal
}{ $unsupported-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $unsupported } más formátumban kihagyva
}{ $failed-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $failed } sikertelen
}{ $not-removed-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $not-removed } nem eltávolítva a forrásból
}{ $developed-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $developed } idegen előhívási leképezésekkel
}{ $left-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $left } hátrahagyva
}

import-report-title = Importálási jelentés

import-report-not-imported = Nem importált

import-report-not-removed = Importálva, de még a fényképezőgépen vagy kártyán

import-report-failed-sidecars = Importálva XMP oldalfájl nélkül

import-report-comment-issues = Importálva megjegyzések nélkül (a standard metaadatok megmaradtak)

import-report-foreign-edits-title = Más alkalmazások módosításai találhatók

import-report-foreign-edits-description = A támogatott globális mezők importálásra kerülnek, amikor lehetséges. Az idegen XMP a fájlokban marad.

import-report-foreign-edit-count = { $name }: { $count ->
    [one] { $count } fénykép
   *[other] { $count } fénykép
}

import-report-develop-title = Idegen előhívási kompatibilitás

import-report-develop-summary = { $image } — { $source } ({ $mapping-version }. leképezés, { $process-kind ->
    [version] { $process } folyamat
    [assumed-2012] feltételezett 2012-es folyamat
   *[unknown] ismeretlen folyamat
})

import-report-develop-counts = { $mapped } leképezve, { $changed } módosítva; { $applied ->
    [applied] alkalmazva
   *[not-applied] nem alkalmazva
}

status-importing-photos = Fényképek importálása…

status-import-stopping = Leállítás…

import-action-stop = Importálás leállítása
import-stop-question = Leállítja ezt az importálást?
import-stop-text = { $done } / { $total } fájl kész. A már importált fényképek a könyvtárban maradnak, és később folytathatja a többit. Az importálás addig folytatódik, amíg nem dönt.
import-stop-decline = Importálás folytatása

import-progress = { $done } / { $total }

import-job-problem = { $state ->
    [pending] Importálás nem indult
    [running] Importálás fut
    [interrupted] Importálás megszakítva
    [failed] Importálás sikertelen
    [cancelled] Importálás leállítva
   *[completed] Importálás befejezve
}: { $technical-details }

error-import-not-finished = Az importálás nincs befejezve: { $technical-details }

error-import-history-read = Az utolsó importálások olvasása nem sikerült: { $technical-details }

error-import-history = Az importálási előzmények frissítése nem sikerült: { $technical-details }

import-interrupted = Egy importálás megszakítva

import-left-to-import = { $count ->
    [one] { $count } fénykép hátra importálásra
   *[other] { $count } fénykép hátra importálásra
}

import-action-show = Megjelenítés

import-action-continue = Folytatás

import-action-continue-import = Importálás folytatása

import-continue-hint = A többi importálása ugyanazokkal a választásokkal

import-interrupted-count = { $count ->
    [one] { $count } importálás megszakítva
   *[other] { $count } importálás megszakítva
}

import-history-title = Importálási előzmények

import-history-preserved = A fényképek a könyvtárban maradnak, ha eltávolít egy importálást erről a listáról.

import-history-empty = Még nincsenek importálások

import-history-running = Importálás most. Az állapotsor mutatja az előrehaladást

import-history-unreadable = Ezek nem olvashatók

import-action-retry-failed = Sikertelen fájlok újrapróbálása

import-retry-hint = A sikertelen fájlok újraimportálása, például miután helyet csinált a lemezen

import-action-show-report = Jelentés megjelenítése

import-report-hint = A problémás fájlok listázása

import-action-remove = Eltávolítás

import-remove-hint = Ennek az importálásnak az elfelejtése. A fényképek a könyvtárban maradnak

import-wait-finished = Várjon, amíg az aktuális importálás befejeződik

import-dropped-files = { $count ->
    [one] 1 ejtett fájl
   *[other] { $count } ejtett fájl
}

import-drop-mixed = Ejtsen fájlokat vagy egyetlen mappát az importálásukhoz

import-none = Nincs

import-button = { $files-kind ->
    [photos] { $photos ->
    [one] { $photos } fénykép
   *[other] { $photos } fénykép
} importálása
    [videos] { $videos ->
    [one] { $videos } videó
   *[other] { $videos } videó
} importálása
   *[both] { $photos ->
    [one] { $photos } fénykép
   *[other] { $photos } fénykép
} és { $videos ->
    [one] { $videos } videó
   *[other] { $videos } videó
} importálása
}{ $skipped-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $skipped } kihagyása
}

import-folder-in-library = Mappa a könyvtárban

import-create-folder-inside = Új mappa létrehozása benne

import-create-folder = Új mappa létrehozása

import-folder-name-hint = A mappa neve

import-missing-select-photos = Először válassza ki az importálandó fényképeket

import-missing-destination = Először válassza ki a fényképek mappáját

import-missing-folder-name = Először adjon nevet az új mappának

import-from = Honnan

import-folder-with-photos = Fényképeket tartalmazó mappa

import-memory-card = Memóriakártya: { $name }

import-camera = Fényképezőgép: { $name }

import-looking-for-devices = Fényképezőgépek és memóriakártyák keresése…

import-no-devices = Nincs csatlakoztatott fényképezőgép vagy memóriakártya.

import-search-again = Újra keresés

import-include-subfolders = Almappák bevonása

import-create-source-folders = A forrás mappáinak létrehozása

import-only-new-photos = Csak új fényképek

import-only-show-new-photos = Csak új fényképek megjelenítése

import-all-formats = Összes formátum

import-select-all = Összes kiválasztása

import-select-none = Kijelölés törlése

import-photo-size-hint = A fényképek mérete

import-compare-library = { $count ->
    [one] { $count } fénykép
   *[other] { $count } fénykép
} összehasonlítása a könyvtárral…

import-compare-library-hint = Lehet, hogy a könyvtár már tartalmazza ezeket a fényképeket. Válassza ki, kihagyja-e őket, kicseréli-e a könyvtárban lévő fényképet, vagy mindkettőt megtartja

import-filter-shown = { $shown } / { $all } megjelenítve, { $selected } kiválasztva

import-comparing-library = Összehasonlítás a könyvtárral: { $checked } / { $all }

import-looking-similar = Hasonló fényképek keresése: { $count } hátra

import-library-not-compared = { $count ->
    [one] { $count } fénykép
   *[other] { $count } fénykép
} a könyvtárból még nem összehasonlítva

import-unsupported-count = Más formátumokban: { $count }

import-exports-left-out = Exportálásokat tartalmazó mappák, nem megjelenítve: { $count }

import-exports-left-out-hint = A projektek exportálásai nem importálandó fényképek. Válasszon ki egy ilyen mappát magát az importálásukhoz.

import-unreadable-folders = Nem olvasható mappák: { $count }

import-not-read = Nem olvasott

import-looking-for-photos = Fényképek keresése…

import-choose-source = Válasszon fényképezőgépet vagy fényképeket tartalmazó mappát.

import-no-photos = Itt nincsenek fényképek.

import-no-filter-match = Egyik fénykép sem felel meg a szűrőnek.

import-compare-with-library = Összehasonlítás a könyvtárral

import-compare-with-similar-new = Összehasonlítás hasonló új fényképekkel

import-compare-with-similar-new-ellipsis = Összehasonlítás hasonló új fényképekkel…

import-compare-with-library-ellipsis = Összehasonlítás a könyvtárral…

import-choose = Választás…

import-combine-raw-jpeg = RAW és JPEG egyesítése
import-combine-raw-jpeg-hint = Egy azonos nevű RAW és JPEG vagy HEIC fájl ugyanabban a mappában egy fényképpé válik. A Lumenark a RAW fájlt szerkeszti, és a másikat megtartja vele

import-include-videos = Videók bevonása
import-include-videos-hint = A videók értékeléseket, kulcsszavakat és mappákat kapnak, mint a fényképek. A rendszer alapértelmezett lejátszójában nyílnak meg

import-look-for-similar = Hasonló fényképek keresése
import-look-for-similar-hint = Összehasonlítja az új fényképek kinézetét a könyvtárbeliakkal, például kisebb másolatok kereséséhez. Minden fényképet teljesen beolvas, így tovább tart. A hasonló fényképek importálásra kerülnek, hacsak másképp nem dönt

import-similar-library-hint = Hasonló fényképek csak akkor találhatók, ha a könyvtárat korábban összehasonlították. Használja a „Hasonló fényképek keresése…” lehetőséget a Könyvtárban ehhez

import-similar-disabled-camera = Fényképezőgépekhez nem, mert előnézeteik túl kicsik

import-leave-files = Ott hagyás, ahol vannak

import-camera-copy-disabled-hint = A fényképezőgépen vagy memóriakártyán lévő fényképeket másolni kell, mert nem mindig lesz csatlakoztatva

import-copy-to-folder = Másolásuk mappába

import-source-stays = A forrás változatlan marad

import-move-to-folder = Áthelyezésük mappába

import-move-hint = Minden fénykép törlődik a forrásból a másolatának ellenőrzése után

import-destination-folder = Mappa a fényképekhez

import-by-date = Almappák használata évhez, hónaphoz és naphoz

import-back-to-library-hint = Vissza a könyvtárhoz (Esc)

import-folder-missing = Ez a mappa nem létezik: { $path }

import-project-folder = A projekt lemezen lévő mappájában
import-project-folder-hint = Azért javasolt, mert a fényképek ehhez a projekthez tartoznak. A már a mappájában lévő fájlok a helyükön maradnak. Egy másik választás csak erre az alkalomra számít.

import-new-photos = Új fényképek

import-preset = Preset

import-edits = Módosítások

import-keywords = Kulcsszavak

import-keywords-example-hint = X ügyfél, Helyek/Olaszország

import-keywords-separator-hint = Vesszőkkel elválasztva. Egy / egy kulcsszót helyez egy másikba

import-metadata = Metaadatok

import-template-deleted = Egy törölt sablon

import-custom-template-hint = Kitölti azokat az egyéni mezőket, amelyekhez a fényképeknek nincs értékük

import-same-as-previous = Ugyanaz, mint az előző fénykép

import-previous-edits-hint = Beállításai, rétegek, javítások és kivágás nélkül

import-no-develop-presets = Mentsen preseteket az Előhívásban, hogy itt kiválaszthassa őket

import-only-watched-folder = Csak figyelt mappához

import-delete = Törlés

import-delete-preset-hint = A könyvtár nem változik

import-save-ellipsis = Mentés…

import-save-preset-hint = Az alábbi választások mentése az újrahasznosításukhoz

import-preset-name-hint = Preset neve

import-action-save = Mentés

import-action-replace = Csere

import-save-presets-error = A presetek mentése nem sikerült: { $technical-details }

import-edits-as-imported = Ahogy importálva van

import-edits-from-library = A könyvtárban lévő fényképéi

import-choice-name = { $choice ->
    [skip] Kihagyás
    [replace] Csere
    [keep-both] Mindkettő megtartása
   *[undecided] Eldöntetlen
}

import-choice-description = { $choice ->
    [skip] Csak a könyvtárban lévő fénykép marad meg
    [replace] Az új fájl használata, a könyvtár módosításaival és értékelésével
   *[keep-both] Az új fájl importálása másik fényképként
}

import-badge = { $kind ->
    [replaces] Kicseréli
    [keep-both] Mindkettő megtartása
    [keep] Megtartás
    [in-library] Könyvtárban
    [same-shot] Ugyanaz a felvétel a könyvtárban
    [similar-in-library] Hasonló a könyvtárban
    [similar-new] Hasonló új fénykép
    [sharpest] Élesebb
    [stays] Megmarad
   *[similar] Hasonló
}

import-review-title = { $side ->
    [new-file] Új fájl
    [in-library] A könyvtárban
    [stays] Megmarad
   *[similar] Hasonló
}

import-facts-label = { $field ->
    [name] Név
    [pixels] Pixelek
    [file-size] Fájlméret
    [taken] Készült
    [folder] Mappa
   *[edits] Módosítások
}

import-edits-text = { $state ->
    [edited] Szerkesztett
   *[not-edited] Nem szerkesztett
}{ $rating-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $rating }
}{ $variant-kind ->
    [zero] { "" }
   *[nonzero] { ", " }virtuális másolat: { $variant }
}

import-loading = Betöltés…

import-only-small-preview = Csak a kis előnézet, amíg importálásra nem kerül

import-all-photos = Összes fénykép

import-back-to-all-photos-hint = Vissza az összes fényképhez (Esc)

import-previous-photo-hint = Előző fénykép (bal nyíl)

import-next-photo-hint = Következő fénykép (jobb nyíl)

import-review-similar-look = Hasonlónak néz ki. Lehet másolat, vagy ugyanarról a témáról készült másik fénykép

import-review-same-shot = Azonos név és idő, de másik fájl

import-review-camera-same = Azonos név, méret és idő

import-review-identical = A fájlok azonosak

import-copy-number = { $number }. másolat

import-choice-shortcut-hint = { $choice ->
    [skip] { $number }. billentyű
    [replace] Az előző fájl nem törlődik. A virtuális másolatok is az új fájlt használják. { $number }. billentyű
   *[keep-both] A könyvtárban lévő fénykép nem változik. { $number }. billentyű
}

import-choice-disabled-hint = A könyvtár ezt a fájlt egy RAW fénykép JPEG-jeként tartalmazza, vagy csak az egyik kettő közül RAW fájl. Ugyanazok a módosítások nem illenének

import-use-choice-for-all = A(z) „{ $choice ->
    [skip] Kihagyás
    [replace] Csere
   *[keep-both] Mindkettő megtartása
}” használata mind a(z) { $count } { $kind ->
    [identical] azonos
   *[matching] egyező
} fényképre

import-duplicate-counts = { $skip-kind ->
    [zero] { "" }
   *[nonzero] Kihagyás: { $skip }
}{ $replace-kind ->
    [zero] { "" }
   *[nonzero] { $skip-kind ->
    [zero] { "" }
   *[nonzero] { " · " }
}Csere: { $replace }
}{ $keep-both-kind ->
    [zero] { "" }
   *[nonzero] { $skip-kind ->
    [zero] { $replace-kind ->
    [zero] { "" }
   *[nonzero] { " · " }
}
   *[nonzero] { " · " }
}Mindkettő megtartása: { $keep-both }
}

import-watch-folder-with-new-photos = Mappa új fényképekkel

import-watch-combine-hint = Egy felvétel RAW és JPEG fájlja egy fényképpé válik

import-watch-show-each-large = Minden új fénykép nagy megjelenítése

import-watch-description = A mappában lévő új fényképek azonnal importálásra kerülnek. Válassza ki azt a mappát, ahová a fényképezőgépe szoftvere menti a fényképeit.

import-watch-folder-to-watch = Figyelendő mappa

import-watch-import-existing = A már ott lévő fényképek importálása

import-watch-missing-folder = Először válassza ki a figyelendő mappát

import-watch-title = Mappa figyelése

import-watch-start = Figyelés indítása

import-watching = { $folder } figyelése

import-watching-without-exports = { $folder } figyelése, a projektek exportálásai nélkül

import-watch-session-ended = A munkamenet befejeződött: { $count ->
    [one] { $count } fénykép
   *[other] { $count } fénykép
} hozzáadva

import-watch-stopped = A mappa figyelése leállítva: { $count ->
    [one] { $count } fénykép
   *[other] { $count } fénykép
} hozzáadva

import-watch-internal-error = A mappa figyelése leállítva: belső hiba történt

import-watch-new-photos = Új fényképek: { $count ->
    [one] { $count } fénykép
   *[other] { $count } fénykép
}

import-watch-stop = Figyelés leállítása

import-watch-show-new-photos = Új fényképek megjelenítése

import-watch-show-new-photos-hint = Minden új fénykép nagy megjelenítése, amíg a Könyvtár nyitva van

import-watch-not-imported = { $count } nem importált

import-watch-retry-hint = Automatikusan újrapróbálva

import-watch-unavailable = A figyelt mappa nem érhető el

import-watch-session-count = { $name }: { $count } új

import-watch-folder-count = { $name } figyelése: { $count } új

# Tethered sessions. Session names, camera models, firmware versions, setting
# values of the camera, and raw diagnostics are values and remain verbatim.
# Select keys are stable app values, not English text. The storage keys match
# the stable capturetarget values of the camera contract.
import-tether-folder-hint = Mappa az összes munkamenethez
import-tether-subfolders = { $subfolders ->
    [none] Nincs almappa
    [by-hour] Almappa minden órához
   *[by-shot-number] Almappa minden 100 felvételhez
}
import-tether-missing-library = Először telepítse a libgphoto2-t
import-tether-missing-session-name = Először adjon nevet a munkamenetnek
import-tether-missing-folder = Először válassza ki, hová mentse a fényképeket
import-tether-install-macos = Telepítse Homebrew-vel: brew install libgphoto2
import-tether-install-linux = Telepítse a libgphoto2 (Fedora) vagy libgphoto2-6 (Debian és Ubuntu) csomagot
import-tether-library-missing = A fényképezőgépek vezérléséhez a szabad libgphoto2 könyvtár szükséges, amely nem található.
import-tether-error-library-missing = A libgphoto2 nincs telepítve: { $technical-details }
import-tether-error-in-use = Egy másik program használja a fényképezőgépet. Zárja be a fényképeit megjelenítő programokat
import-tether-error-disconnected = A fényképezőgép kapcsolata megszakadt
import-tether-error-busy = A fényképezőgép foglalt
import-tether-error-not-supported = A fényképezőgép ezt nem támogatja
import-tether-check-again = Újra ellenőrzés
import-tether-watch-works = A „Mappa figyelése…” nélküle is működik.
import-tether-description = Egy munkamenet fényképei a saját mappájukban mentődnek, és importálásra kerülnek.
import-tether-session-label = Munkamenet
import-tether-session-name-hint = A munkamenet neve
import-tether-save-folder-in = Mappájának mentése ide
import-tether-session-exists = Ez a munkamenet már létezik, és folytatódik.
import-tether-session-title = Tethered munkamenet
import-tether-start-session = Munkamenet indítása
import-tether-next-photos-title = Következő fényképek
import-tether-next-photos-description = Mit kapnak a munkamenet következő fényképei az importáláskor.
import-tether-use-for-next = Használat a következő fényképekhez
import-tether-setting-name = { $kind ->
    [shutter-speed] Záridő
    [aperture] Rekesz
    [iso] ISO
    [exposure-compensation] Expozíció kompenzáció
    [white-balance] Fehéregyensúly
    [focus-mode] Fókusz mód
   *[storage] Fényképek mentése ide
}
import-tether-setting-short-name = { $kind ->
    [iso] ISO
    [exposure-compensation] ±
    [white-balance] FE
    [focus-mode] Fókusz
   *[storage] Mentés ide
}
import-tether-setting-fixed-hint = { $name }, a fényképezőgép által választva
import-tether-storage-choice = { $storage ->
    [internal-ram] Csak ez a számítógép
   *[memory-card] A memóriakártya is
}
import-tether-capturing = Rögzítés…
import-tether-capture = Rögzítés
import-tether-take-photo = Fénykép készítése
import-tether-firmware = { $version } firmware
import-tether-firmware-unknown = Firmware ismeretlen
import-tether-live-view = Élőkép
import-tether-connecting = Csatlakozás…
import-tether-disconnect = Leválasztás
import-tether-session-ellipsis = Tethered munkamenet…
import-tether-button-hint = USB-n csatlakoztatott fényképezőgép vezérlése és fényképeinek azonnali importálása
import-tether-session-started = „{ $name }” elindítva
import-tether-camera-lost = { $model }: { $technical-details }
import-tether-saving = Az utolsó fényképek mentése…
import-tether-connect-hint = Csatlakoztasson egy fényképezőgépet USB kábellel, és kapcsolja be.
import-tether-connect-camera = { $model } csatlakoztatása
import-tether-next-photos-hint = Válassza ki a következő fényképek módosításait és kulcsszavait
import-tether-next-photos-ellipsis = Következő fényképek…
import-tether-end-session = Munkamenet befejezése
import-tether-live-view-of = { $model } élőképe
import-tether-close-live-view = Élőkép bezárása

# Stacks in the import view: new photos that look similar are shown as one photo
# until the user opens them. "Decided" groups have a choice for each photo.
import-stacks-toggle = Hasonló fényképek csoportosítása
import-stacks-toggle-hint = A hasonló kinézetű új fényképek megjelenítése egyként. Mind importálásra kerülnek, hacsak másképp nem dönt
import-groups-decided = { $groups ->
    [one] { $groups } csoport, { $decided } eldöntve
   *[other] { $groups } csoport, { $decided } eldöntve
}
import-groups-review = Csoportok áttekintése…
import-groups-review-hint = Hasonló új fényképek összehasonlítása egymás mellett, és annak kiválasztása, melyiket importálja
# Short labels on a small photo.
import-stack-identical = Azonos fájlok
import-stack-burst = Sorozat · { $seconds } mp
import-stack-same-time = Azonos idő
import-stack-similar = Hasonló
# The same for the title of an open stack.
import-stack-title-identical = { $count ->
    [one] { $count } azonos fájl
   *[other] { $count } azonos fájl
}
import-stack-title-burst = { $count ->
    [one] Sorozat · { $count } fénykép { $seconds } mp alatt
   *[other] Sorozat · { $count } fénykép { $seconds } mp alatt
}
import-stack-title-same-time = { $count ->
    [one] { $count } hasonló fénykép azonos idővel
   *[other] { $count } hasonló fénykép azonos idővel
}
import-stack-title-similar = { $count ->
    [one] { $count } hasonló fénykép
   *[other] { $count } hasonló fénykép
}
# How many photos of a stack are imported.
import-stack-imported = { $imported } / { $count }
import-stack-library = { $count } hasonló a könyvtárban
import-stack-open-hint = Kattintson az összes megjelenítéséhez
import-stack-close-hint = Kattintson az újbóli elrejtésükhöz
import-stack-compare = Összehasonlítás…
import-stack-compare-hint = Ezeknek a fényképeknek az összehasonlítása egymás mellett (szóköz)
import-stack-keep-all = Összes megtartása
import-stack-keep-all-hint = Mind importálása, az azonos fájlokat is beleértve, és többé nem találhatók együtt
import-stack-collapse = Összecsukás
import-stack-collapse-hint = Újbóli megjelenítésük egy csoportként (Esc)

# Comparing the photos of a group with the best one so far. The best photo is on
# the left, and the photo to decide about is on the right.
import-group-best = Eddigi legjobb
import-group-number = { $number }. csoport a(z) { $total } összesből
import-group-counts = { $kept } megtartva · { $skipped } kihagyva · { $undecided } eldöntetlen
import-group-previous-hint = Előző csoport (fel nyíl)
import-group-next-hint = Következő csoport (le nyíl)
import-group-skip = Kihagyás
import-group-skip-text = A jobb oldali fénykép ne kerüljön importálásra
import-group-skip-hint = A fájl a helyén marad
import-group-keep = Megtartás
import-group-keep-text = Mindkettő importálása, és többé nem találhatók együtt
import-group-keep-hint = A döntés nélküli fényképek is importálásra kerülnek, de a Könyvtár újra megtalálja őket
import-group-better = Jobb
import-group-better-text = A többi összehasonlítása a jobb oldali fényképpel
import-group-better-hint = Az eddigi legjobb fényképpé válik. Az előzőről később dönt
import-group-undecided = Eldöntetlen
import-group-skip-rest = Többi kihagyása
import-group-skip-rest-hint = Csak a csoport legjobb fényképének és az Ön által megtartottaknak az importálása
import-group-keep-rest = Többi megtartása
import-group-keep-rest-hint = A csoport összes olyan fényképének megtartása, amelyről nem döntött
import-group-undo = Visszavonás
import-group-undo-hint = Az utolsó döntés visszavétele (Ctrl+Z, vagy Cmd+Z Mac-en)
# A button with the key that does the same, like "Skip (X)".
import-group-with-key = { $action } ({ $key })
# The title of a photo that is clearly sharper than others of its group.
import-group-sharpest = { $title } · Élesebb
import-sharpest-hint = Egyértelműen élesebb, mint a csoport többi fényképe. Ellenőrizze az arcokat maga, mert az éles háttér is számít
import-group-identical-hint = Csak egy ezek közül a fájlok közül kerül importálásra, hacsak többet nem tart meg
import-groups-all-decided = Minden csoportról döntött

# Develop shell: the tool tabs beside the photo. Widget and scroll identities
# use the stable DevelopTab key, never these labels.
develop-tab-looks = Lookok
develop-tab-light = Fény
develop-tab-color = Szín
develop-tab-detail = Részlet
develop-tab-mask = Maszk
develop-tab-lens = Objektív
develop-tab-crop = Kivágás
develop-tab-history = Előzmények
develop-tab-looks-help = Kamera profil, lookok és presetek
develop-tab-light-help = Expozíció, kontraszt és görbék
develop-tab-color-help = Fehéregyensúly, telítettség, fekete-fehér, egyes színek és színosztályozás
develop-tab-detail-help = Élesítés, zajcsökkentés, sima bőr, vignetta és szemcse
develop-tab-mask-help = Átlátszatlanság, keverési mód és a kijelölt réteg területe
develop-tab-lens-help = Torzítás, színes szegélyek és sötét sarkok korrekciója
develop-tab-crop-help = Kivágás, kiegyenesítés, perspektíva korrekció, forgatás vagy tükrözés
develop-tab-history-photo-help = Pillanatképek, szerkesztési lépések és a fénykép adatai

# Develop photo info, in the History tab. The values are raw data: filenames, camera and lens
# metadata, coordinates, and dimensions stay verbatim.
develop-info-title = Info
develop-info-file = Fájl
develop-info-format = Formátum
develop-info-size = Méret
develop-info-cropped = Kivágott
develop-info-hdr = HDR
# { $stops } is the raw number of stops, formatted by the app.
develop-info-hdr-value = Csúcsfények akár { $stops } blendével a fehér fölött
develop-info-taken = Készült
develop-info-camera = Fényképezőgép
develop-info-lens = Objektív
develop-info-focal-length = Gyújtótávolság
develop-info-aperture = Rekesz
develop-info-iso = ISO
develop-info-shutter = Zár
develop-info-location = Hely
develop-info-focus-area = Fókusz terület
develop-info-focus-distance = Fókusztávolság

# Develop history panel chrome.
develop-history-snapshot-name-hint = Pillanatkép neve
develop-history-new-snapshot = Új pillanatkép
develop-history-rename-snapshot = Pillanatkép átnevezése
develop-history-snapshots-section = Pillanatképek
develop-history-steps-section = Lépések

# Develop history step descriptors. Services deliver presentation-neutral
# descriptors, and these complete messages format them. Snapshot names, author
# names, look names, and layer names are raw values and stay verbatim in their
# arguments. Summaries take each part as a complete message in a named
# argument, so translations can reorder them.
develop-history-unedited = Szerkesztetlen
develop-history-first-edits = Első módosítások
develop-history-back = Vissza egy korábbi lépéshez
develop-history-one-part = { $part }
develop-history-two-parts = { $first }, { $second }
develop-history-count = { $count ->
    [one] { $count } módosítás
   *[other] { $count } módosítás
}
develop-history-author = { $author }: { $step }
develop-history-part-camera-profile = Kamera profil
develop-history-part-ai-noise-removal = MI zajeltávolítás
develop-history-part-repair = Javítás
develop-history-part-lens-correction = Objektívkorrekció
develop-history-part-crop = Kivágás
# { $kind } is a stable select key of the adjustment group, not display text.
# Shared with the adjustments panels through the same stable mapping.
develop-adjustment-name = { $kind ->
    [noise-reduction] Zajcsökkentés
    [skin] Bőr
    [white-balance] Fehéregyensúly
    [light] Fény
    [curves] Görbék
    [mixer] Színkeverő
    [black-white] Fekete-fehér
    [color] Szín
    [grading] Színosztályozás
    [sharpening] Élesítés
    [vignette] Vignetta
   *[grain] Szemcse
}
# { $slider } is a stable select key of the light slider, not display text.
develop-light-slider-name = { $slider ->
    [exposure] Expozíció
    [brightness] Fényerő
    [contrast] Kontraszt
    [highlights] Csúcsfények
    [shadows] Árnyékok
    [whites] Fehérek
   *[blacks] Feketék
}
# { $name } is the raw look name.
develop-history-part-look = „{ $name }” look
develop-history-part-no-look = Nincs look
# { $name } is the raw layer name.
develop-history-part-layer-added-one = „{ $name }” hozzáadása
develop-history-part-layer-added-count = { $count ->
    [one] { $count } réteg hozzáadása
   *[other] { $count } réteg hozzáadása
}
develop-history-part-layer-removed-one = „{ $name }” törlése
develop-history-part-layer-removed-count = { $count ->
    [one] { $count } réteg törlése
   *[other] { $count } réteg törlése
}
develop-history-part-layers-changed = Rétegek
develop-history-part-layer-one = „{ $name }” réteg
develop-history-part-layer-order = Rétegek sorrendje

# Develop editor shell: dock titles, the variant selector, and statuses.
# Variant numbers, missing add-on names, and diagnostics are raw values and
# stay verbatim in their arguments. Mixer colors use stable select keys.
develop-dock-layers = Rétegek
develop-variant-original = Eredeti
develop-variant-copy = { $number }. másolat
develop-variant-new-copy = Új virtuális másolat
develop-variant-new-copy-hint = Ugyanannak a fényképnek más módon való szerkesztése. A fájl nem másolódik
develop-status-variant-created = { $number }. virtuális másolat létrehozva
develop-error-variant-create = A virtuális másolat létrehozása nem sikerült: { $technical-details }
# { $kind } is a stable select key, not display text; { $number } is the raw
# variant number, supplied for both branches. The status keeps only these
# stable values, so it rerenders after a language change.
develop-status-variant-shown = { $kind ->
    [original] Megjelenítve: Eredeti
   *[copy] Megjelenítve: { $number }. másolat
}
develop-error-variant-open = A másolat megnyitása nem sikerült: { $technical-details }
develop-error-histogram = A hisztogram kiszámítása nem sikerült: { $technical-details }
develop-no-photo-open = Nincs megnyitott fénykép
develop-background-title = Háttér
develop-background-hint = Az egész fényképet módosítja. Adjon hozzá réteget egy részének módosításához.
develop-dust-repair-count = { $count ->
    [one] { $count } javítás
   *[other] { $count } javítás
}
develop-error-preview-update = Az előnézet frissítése nem sikerült: { $technical-details }
develop-error-preview-before-update = Az előtti előnézet frissítése nem sikerült: { $technical-details }
develop-error-mask-edit = A maszk szerkesztése nem sikerült: { $technical-details }
develop-status-no-mixer-color = Nincs módosítandó szín. Kattintson valami kevésbé szürkére
develop-error-mixer-color-pick = A keverő szín kiválasztása nem sikerült: { $technical-details }
# { $color } is a stable select key of the mixer color, not display text, so
# the whole status is localized.
develop-status-mixer-color-chosen = { $color ->
    [red] Piros kiválasztva a színkeverőben
    [orange] Narancs kiválasztva a színkeverőben
    [yellow] Sárga kiválasztva a színkeverőben
    [green] Zöld kiválasztva a színkeverőben
    [aqua] Türkiz kiválasztva a színkeverőben
    [blue] Kék kiválasztva a színkeverőben
    [purple] Lila kiválasztva a színkeverőben
   *[magenta] Magenta kiválasztva a színkeverőben
}
# { $names } are the raw missing add-on names, joined only at render.
develop-missing-add-ons-warning = Ez a fénykép másképp néz ki ott, ahol szerkesztették. Nincs ezen a számítógépen: { $names }

# Adjustments panel. Section titles reuse develop-adjustment-name and the seven
# light sliders reuse develop-light-slider-name. Kelvin values, pixel and degree
# units, and the numeric curve readout are raw values and stay verbatim.
develop-wb-pick-gray = Szürke kiválasztása
develop-wb-pick-gray-hint = Kattintson a fénykép egy olyan részére, amelynek szürkének kellene lennie
develop-wb-kelvin = Kelvin
develop-wb-presets = Presetek:
# { $preset } is a stable select key of a white-balance preset, not display
# text. { $name } is the raw preset name, shown verbatim by the `other` branch
# so an unknown future preset is never mislabeled as a known one.
develop-wb-preset-name = { $preset ->
    [daylight] Nappali fény
    [cloudy] Felhős
    [shade] Árnyék
    [tungsten] Volfrám
    [fluorescent] Fluoreszkáló
    [flash] Vaku
   *[other] { $name }
}
develop-wb-temperature = Hőmérséklet
develop-wb-tint = Színezet
# { $channel } is a stable select key of a curve channel. RGB is a technical
# token and stays unchanged in every catalog.
develop-channel-name = { $channel ->
    [rgb] RGB
    [red] Piros
    [green] Zöld
   *[blue] Kék
}
# { $name } is a complete channel-name message.
develop-channel-edited = { $name } •
develop-curve-remove-point = Pont eltávolítása
develop-curve-remove-point-hint = Kattintson a görbére pont hozzáadásához vagy kiválasztásához
develop-mixer-not-used-bw = Fekete-fehérben nem használt
develop-sharpening-amount = Mennyiség
develop-sharpening-radius = Sugár
develop-sharpening-threshold = Küszöb
develop-sharpening-hint = Sugár: a részletek mérete. Küszöb: kihagyja a zajt és a sima területeket.
develop-noise-luminance = Fényerő
develop-noise-keep-detail = Részlet megtartása
develop-noise-color = Szín
develop-skin-smoothness = Simaság
develop-skin-even-color = Egyenletes szín
develop-skin-keep-pores = Pórusok megtartása
develop-skin-size = Méret
develop-skin-hint = Bőrt kijelölő réteghez. Egyenletes szín: gyengíti a piros területeket. Méret: a fénykép legnagyobb egyenetlenségéé, körülbelül egy pattanás szélessége.
develop-vignette-amount = Mennyiség
develop-vignette-midpoint = Középpont
develop-vignette-roundness = Kerekség
develop-vignette-feather = Lágyítás
develop-vignette-hint = Középpont: távolság a középtől. Kerekség: balra téglalap, jobbra kör. Lágyítás: mennyire lágy a széle.
develop-grain-amount = Mennyiség
develop-grain-size = Méret
develop-grain-roughness = Érdesség
develop-grain-hint = Nagyítson 100%-ra a megítéléséhez. A kis képek kevesebbet mutatnak belőle.
develop-color-vibrance = Élénkség
develop-color-saturation = Telítettség
develop-slider-reset-hint = Kattintson duplán a visszaállításhoz

# Color tools: the color mixer, color grading, and black and white.
# { $color } is a stable select key of a mixer color, not display text.
develop-mixer-color-name = { $color ->
    [red] Piros
    [orange] Narancs
    [yellow] Sárga
    [green] Zöld
    [aqua] Türkiz
    [blue] Kék
    [purple] Lila
   *[magenta] Magenta
}
develop-pick-from-photo = Kiválasztás a fényképből
develop-mixer-pick-hint = Kattintson a fénykép egy színére a kiválasztásához
develop-mixer-hue = Színárnyalat
# { $before } and { $after } are stable select keys of the neighboring mixer
# colors. English lowercases the color names here, unlike the standalone labels.
develop-mixer-hue-hint = Balra: több { $before ->
    [red] piros
    [orange] narancs
    [yellow] sárga
    [green] zöld
    [aqua] türkiz
    [blue] kék
    [purple] lila
   *[magenta] magenta
}. Jobbra: több { $after ->
    [red] piros
    [orange] narancs
    [yellow] sárga
    [green] zöld
    [aqua] türkiz
    [blue] kék
    [purple] lila
   *[magenta] magenta
}.
develop-mixer-saturation = Telítettség
develop-mixer-luminance = Fényerő
# { $tone } is a stable select key of a grading tone, not display text.
develop-tone-name = { $tone ->
    [shadows] Árnyékok
    [midtones] Középtónusok
   *[highlights] Csúcsfények
}
develop-grading-wheel-hint = Húzza a kerékben szín hozzáadásához. Kattintson duplán az eltávolításához
develop-grading-hue = Színárnyalat
develop-grading-saturation = Telítettség
develop-grading-luminance = Fényerő
develop-grading-blending = Keverés
develop-grading-balance = Egyensúly
develop-grading-hint = Keverés: mennyire fedik át egymást a tónusok. Egyensúly: balra több tónus számít árnyéknak, jobbra csúcsfénynek.
develop-bw-remove-color = Szín eltávolítása
develop-bw-remove-color-hint = A színosztályozás továbbra is működik, például szepiához
develop-bw-filter = Szűrő
# { $filter } is a stable select key of a black-and-white filter, not display
# text. { $name } is the raw filter name, shown verbatim by the `other` branch
# so an unknown value is never mislabeled as a known filter.
develop-bw-filter-name = { $filter ->
    [none] Nincs
    [yellow] Sárga
    [orange] Narancs
    [red] Piros
    [green] Zöld
    [blue] Kék
   *[other] { $name }
}
develop-bw-filter-custom = Egyéni
develop-bw-filter-hint = Mint egy színes szűrő az objektív előtt

# Hue-range wheel for masks. The degree unit and the color readout are raw.
develop-hue-pick-hint = Kattintson a fénykép egy színére a tartomány oda mozgatásához
develop-hue-wheel-hint = Húzza a tartományt más színekhez, az oldalait a szélesítéséhez, és a görbéit a színek telítettségének kiválasztásához.{"\u000A"}A szürke középen van. Kattintson kívülre a tartomány oda mozgatásához
develop-hue-hue = Színárnyalat
develop-hue-width = Szélesség
develop-hue-least-saturated = Legkevésbé telített
develop-hue-most-saturated = Legtelítettebb
develop-hue-smoothness = Simaság
develop-error-hue-pick = A szín kiválasztása nem sikerült: { $technical-details }
develop-status-hue-gray = Ez szürke. Kattintson valamire, aminek van színe

# Grey picker for the white balance. The RGB percent readout is a raw technical
# value and stays verbatim.
develop-error-grey-pick = A fehéregyensúly kiválasztása nem sikerült: { $technical-details }
develop-status-grey-too-dark = Túl sötét ahhoz, hogy színt lásson ott. Kattintson egy világosabb szürkére
develop-status-grey-too-bright = Túl világos ott, így a színe elveszik. Kattintson egy sötétebb szürkére
develop-status-grey-out-of-range = Ez a szín túl erős ahhoz, hogy szürkévé váljon. A fehéregyensúly a határán van
develop-status-grey-set = Fehéregyensúly beállítva
develop-grey-hint-too-dark = Túl sötét
develop-grey-hint-too-bright = Túl világos
develop-grey-hint-gray = Már szürke
develop-grey-hint-colorful = Túl színes
develop-grey-hint-click = Kattintson a szürkévé tételhez

# Histogram. The style choices reuse histogram-brightness and the raw RGB token.
develop-histogram-hint = Kattintson a színek és a fényerő közötti váltáshoz
# { $stops } is the raw number of stops above white.
develop-histogram-hint-hdr = Kattintson a színek és a fényerő közötti váltáshoz{"\u000A"}A világos vonaltól jobbra: a fehérnél világosabb csúcsfények, akár { $stops ->
    [one] { $stops } blende
   *[other] { $stops } blende
}
# { $kind } is a stable select key (shadows/highlights); { $percent } is the raw
# formatted percentage or dash.
develop-histogram-clipping = { $kind ->
    [shadows] Árnyékok
   *[highlights] Csúcsfények
} { $percent }
develop-histogram-clipping-shadows-hint = Árnyékok: a fénykép része, ahol legalább egy színcsatornában elveszett részlet
develop-histogram-clipping-highlights-hint = Csúcsfények: a fénykép része, ahol legalább egy színcsatornában elveszett részlet
develop-histogram-clipping-highlights-hdr-hint = Csúcsfények: a fénykép része, amely világosabb, mint amit ez a képernyő meg tud jeleníteni

# AI noise removal. The raw fallback problem text goes only through
# technical-details in the localized wrapper.
develop-denoise-toggle = MI zajeltávolítás
develop-denoise-toggle-hint = Kevés fényben készült fényképekhez. Egy neurális hálózat ezen a számítógépen eltávolítja a zajt és megőrzi a részleteket. A fénykép sehová nem kerül elküldésre
develop-denoise-amount = Mennyiség
# { $percent } is the raw formatted progress percentage.
develop-denoise-progress = Zaj eltávolítása… { $percent }%
develop-error-denoise = A zaj eltávolítása nem sikerült: { $technical-details }
develop-status-denoise-fallback = Zaj eltávolítva grafikus kártya nélkül, ami lassabb ({ $technical-details })

# Dodge and burn choices. The stored layer names are raw persisted values and
# are never localized; only the choice labels are.
develop-dodge-burn-title = Világosítás és sötétítés
# { $change } is a stable select key (dodge/burn), not display text.
develop-dodge-burn-change = { $change ->
    [dodge] Világosítás
   *[burn] Sötétítés
}
develop-dodge-burn-dodge-hint = A fénykép részeinek világosabbá tétele
develop-dodge-burn-burn-hint = A fénykép részeinek sötétebbé tétele
develop-dodge-burn-change-label = Módosítás
# { $tones } is a stable select key of the reacting brightness range.
develop-dodge-burn-tones = { $tones ->
    [all] Összes tónus
    [shadows] Árnyékok
    [midtones] Középtónusok
   *[highlights] Csúcsfények
}
develop-dodge-burn-tones-hint = Mely részek reagálnak, a szerkesztetlen fénykép fényerejük szerint
develop-dodge-burn-hint = Fessen át egy helyet újra az erősítéséhez. Alt eltávolít belőle.

# Color chart camera profiles. The editable default profile name and the made
# profile's name are raw persisted values and stay verbatim. Unknown chart
# diagnostics appear only as technical details.
develop-chart-new-profile = Új profil színtáblából…
develop-chart-new-profile-hint = Készítsen profilt a fényképezőgépéhez egy 24 mezős színtábla fényképéből, például a Calibrite ColorChecker Passport Photo 2-ből
develop-chart-not-found = Nem található színtábla. Mozgassa a sarkokat a mezőihez
develop-error-chart-search = A színtábla keresése nem sikerült: { $technical-details }
develop-chart-title = Profil színtáblából
develop-chart-searching = A tábla keresése…
# { $before } and { $after } are the raw formatted average color differences.
develop-chart-difference = Átlagos színkülönbség ezen a fényképen: { $before } profil nélkül és { $after } profillal
develop-chart-difference-hint = A 24 mezőn mérve, korrigált fehéregyensúllyal (CIEDE2000). A körülbelül 1 alig látható
# { $best } is the raw formatted achievable difference.
develop-chart-cast-warning = ⚠ A fényképezőgép fehéregyensúlya nem illik ehhez a fényhez. Ha a fényképezőgépen beállítja és újra elkészíti a fényképeket, a különbség { $best } lehet
# { $kind } is a stable select key of the chart problem, not display text. The
# four domain branches keep the exact warning messages; `other` is for
# unstructured errors and shows the raw diagnostic as technical details.
develop-chart-problem = { $kind ->
    [not-found] ⚠ A tábla nincs ezen a helyen. Mozgassa a sarkokat a 24 színmezőéhez
    [too-bright] ⚠ A fehér mező túl világos a méréshez. Készítse a fényképet kisebb expozícióval
    [too-dark] ⚠ A tábla túl sötét. Készítse a fényképet nagyobb expozícióval
    [unusable] ⚠ Egyik profil sem illik ezekhez a színekhez. Készítse a fényképet egyenletes fényben, tükröződések nélkül
   *[other] ⚠ { $technical-details }
}
develop-chart-move-corners = Mozgassa a sarkokat a 24 színmezőéhez
develop-chart-name = Név
develop-chart-set-wb = Fehéregyensúly beállítása
develop-chart-set-wb-hint = Szürkévé teszi a szürke mezőket ezen a fényképen
develop-chart-set-exposure = Expozíció beállítása
develop-chart-set-exposure-hint = Megadja a szürke mezőknek azt a fényt, amelyet visszavernek, 18%-ot a középszürkéhez
develop-chart-make-profile = Profil készítése
develop-chart-find-again = Újra keresés
# { $name } is the raw made-profile name.
develop-chart-profile-made = A(z) „{ $name }” profil elkészítve. Átmásolhatja a fényben lévő többi fényképre
# { $kind } is a stable select key of the chart problem, not display text. The
# four domain branches keep "Failed to make the profile: <problem>" exactly;
# `other` shows the raw diagnostic as technical details. This is the status-bar
# operation error, distinct from the canvas warning develop-chart-problem.
develop-error-chart-profile = { $kind ->
    [not-found] A profil készítése nem sikerült: A tábla nincs ezen a helyen. Mozgassa a sarkokat a 24 színmezőéhez
    [too-bright] A profil készítése nem sikerült: A fehér mező túl világos a méréshez. Készítse a fényképet kisebb expozícióval
    [too-dark] A profil készítése nem sikerült: A tábla túl sötét. Készítse a fényképet nagyobb expozícióval
    [unusable] A profil készítése nem sikerült: Egyik profil sem illik ezekhez a színekhez. Készítse a fényképet egyenletes fényben, tükröződések nélkül
   *[other] A profil készítése nem sikerült: { $technical-details }
}
# Raw fallback when a non-chart ServiceError has no shared structured mapping.
develop-error-chart-profile-fallback = A profil készítése nem sikerült: { $technical-details }

# Shared camera-profile presentation (develop/profile_text.rs). { $profile } is
# a stable select key; { $name } is the raw stored name, shown verbatim by the
# file branch so an imported profile is never mislabeled as a built-in one.
develop-profile-name = { $profile ->
    [standard] Standard
    [neutral] Semleges
    [flat] Lapos
    [linear] Lineáris
    [embedded] A fényképből
   *[file] { $name }
}
develop-profile-hint = { $profile ->
    [standard] A fényképezőgéphez illő színek és kontraszt
    [neutral] Kevesebb kontraszt, több részlettel a sötét és világos területeken
    [flat] Kevés kontraszt, kezdésként a saját módosításaihoz
    [linear] A mért fény, ami sötétnek néz ki
    [embedded] A fényképezőgép vagy egy másik alkalmazás által tárolt profil
   *[file] Egy importált profil
}
# { $camera-kind } is "known" with the raw camera name in { $camera }, or "any".
develop-profile-imported-hint = { $camera-kind ->
    [known] Importált profil ennek: { $camera }
   *[any] Importált profil bármely fényképezőgéphez
}

# Copy, paste, reset, and profile choice in the Develop toolbar and the Library
# edits menu. RAW is a technical token.
develop-copy-edits = Módosítások másolása
develop-copy-edits-hint = A fénykép beállításainak, lookjának és kamera profiljának másolása. Rétegei, kivágása, objektívkorrekciója és javításai nem
develop-paste-edits = Módosítások beillesztése
develop-paste-edits-hint = A másolt beállítások használata ehhez a fényképhez
develop-paste-edits-disabled-hint = Először másolja egy másik fénykép módosításait
develop-paste-edits-hint-selection = A másolt módosítások használata az összes kijelölt fényképhez
develop-paste-edits-disabled-hint-selection = Először másolja egy fénykép módosításait
develop-paste-repairs = Javítások beillesztése
develop-use-preset-menu = Preset használata
develop-reset-edits = Módosítások visszaállítása…
develop-camera-profile-menu = Kamera profil
develop-camera-profile-disabled-hint = Csak RAW fényképeknek van kamera profilja
# { $count } is the numeric number of copied settings.
develop-status-copied-settings = Másolva { $count ->
    [one] { $count } beállítás
   *[other] { $count } beállítás
}
develop-status-nothing-to-copy = Ennek a fényképnek nincsenek másolandó beállításai
develop-error-copy-edits = A beállítások másolása nem sikerült: { $technical-details }
develop-status-nothing-to-paste = Nincs mit beilleszteni. Először másolja egy fénykép módosításait
develop-error-change-edits = A módosítások változtatása nem sikerült: { $technical-details }
# { $count } is the numeric number of photos being checked.
develop-status-checking-profile = A kamera profil ellenőrzése ennyi fényképhez: { $count ->
    [one] { $count } fénykép
   *[other] { $count } fénykép
}…
develop-error-check-profile = A kamera profil ellenőrzése nem sikerült: { $technical-details }

# The result of a change of edits, mapped from the owned PendingOperation
# descriptor in edit_presets.rs. { $changed }, { $unfit }, and { $failed } are
# numeric arguments with their own plurals; { $unfit-kind } and { $failed-kind }
# are stable select keys ("zero"/"nonzero") that include or omit the complete
# clauses. { $settings } is the numeric number of pasted settings; { $name } is
# the raw camera-profile or preset name.
develop-status-pasted = Beillesztve { $settings ->
    [one] { $settings } beállítás
   *[other] { $settings } beállítás
} ide: { $changed ->
    [one] { $changed } fénykép
   *[other] { $changed } fénykép
}{ $unfit-kind ->
    [zero] { "" }
   *[nonzero] { ". " }{ $unfit ->
        [one] { $unfit } fénykép
       *[other] { $unfit } fénykép
    } nem tudja használni a kamera profilt
}{ $failed-kind ->
    [zero] { "" }
   *[nonzero] { ". " }{ $failed ->
        [one] { $failed } fénykép
       *[other] { $failed } fénykép
    } sikertelen
}
develop-status-profile-used = A(z) „{ $name }” kamera profil használata ennyi fényképhez: { $changed ->
    [one] { $changed } fénykép
   *[other] { $changed } fénykép
}{ $unfit-kind ->
    [zero] { "" }
   *[nonzero] { ". " }{ $unfit ->
        [one] { $unfit } fénykép
       *[other] { $unfit } fénykép
    } nem tudja használni a kamera profilt
}{ $failed-kind ->
    [zero] { "" }
   *[nonzero] { ". " }{ $failed ->
        [one] { $failed } fénykép
       *[other] { $failed } fénykép
    } sikertelen
}
develop-status-preset-used = A(z) „{ $name }” használata ennyi fényképhez: { $changed ->
    [one] { $changed } fénykép
   *[other] { $changed } fénykép
}{ $unfit-kind ->
    [zero] { "" }
   *[nonzero] { ". " }{ $unfit ->
        [one] { $unfit } fénykép
       *[other] { $unfit } fénykép
    } nem tudja használni a kamera profilt
}{ $failed-kind ->
    [zero] { "" }
   *[nonzero] { ". " }{ $failed ->
        [one] { $failed } fénykép
       *[other] { $failed } fénykép
    } sikertelen
}
develop-status-reset = Visszaállítva { $changed ->
    [one] { $changed } fénykép
   *[other] { $changed } fénykép
}{ $unfit-kind ->
    [zero] { "" }
   *[nonzero] { ". " }{ $unfit ->
        [one] { $unfit } fénykép
       *[other] { $unfit } fénykép
    } nem tudja használni a kamera profilt
}{ $failed-kind ->
    [zero] { "" }
   *[nonzero] { ". " }{ $failed ->
        [one] { $failed } fénykép
       *[other] { $failed } fénykép
    } sikertelen
}
# When nothing changed, the operation does not appear. { $unfit-kind } chooses
# between the two bases; the failed clause follows either.
develop-status-nothing-changed = { $unfit-kind ->
    [zero] Semmi sem változott. A fényképek már így néznek ki
   *[nonzero] Semmi sem változott. { $unfit ->
        [one] { $unfit } fénykép
       *[other] { $unfit } fénykép
    } nem tudja használni a kamera profilt
}{ $failed-kind ->
    [zero] { "" }
   *[nonzero] { ". " }{ $failed ->
        [one] { $failed } fénykép
       *[other] { $failed } fénykép
    } sikertelen
}

# The reset confirmation, with complete title, text, and accept messages.
# { $count } is the numeric number of photos to reset.
develop-reset-question = Visszaállítja ennyi fénykép módosításait: { $count ->
    [one] { $count } fénykép
   *[other] { $count } fénykép
}?
develop-reset-text = A beállítások, rétegek, kivágás és javítások eltávolításra kerülnek. Minden fénykép előzményei az Előhívásban megőrzik a korábbi módosításokat.
develop-reset-accept = Módosítások visszaállítása

# The presets panel and its save and manage dialogs. DialogCancel is shared;
# the action labels are scoped to the Develop dialogs.
develop-presets-title = Presetek
develop-save-as-preset = Mentés presetként…
develop-save-as-preset-hint = A beállítások és a look mentése más fényképekhez
develop-save-as-preset-disabled-hint = Ennek a fényképnek nincsenek mentendő beállításai
develop-rename-or-delete = Átnevezés vagy törlés…
develop-no-presets = Nincsenek mentett presetek
develop-save-preset-title = Mentés presetként
develop-preset-name-hint = Név
develop-preset-replace-warning = Ez felülírja az azonos nevű presetet
develop-action-save = Mentés
develop-action-replace = Csere
develop-action-rename = Átnevezés
develop-action-delete = Törlés
develop-action-close = Bezárás
develop-action-import = Importálás…
develop-action-export = Exportálás…
develop-action-export-all = Összes exportálása…
# { $name } is the raw preset name.
develop-status-preset-saved = A(z) „{ $name }” preset mentve
# { $name } is the raw new preset name.
develop-status-preset-renamed = A preset átnevezve erre: „{ $name }”
develop-status-preset-name-taken = Már létezik preset ezzel a névvel
develop-error-preset-rename = A preset átnevezése nem sikerült: { $technical-details }
# { $name } is the raw deleted preset name.
develop-status-preset-deleted = A(z) „{ $name }” preset törölve
develop-error-import-presets-save = Az import presetek mentése nem sikerült: { $technical-details }
develop-error-presets-save = A presetek mentése nem sikerült: { $technical-details }
# A standalone count label beside a preset name in the manage list, formatted
# immediately for that widget, never embedded in a status sentence.
develop-setting-count = { $count ->
    [one] { $count } beállítás
   *[other] { $count } beállítás
}

# The shared manage list of preset_dialog.rs.
develop-manage-empty = Semmi sincs mentve
develop-rename-disabled-hint = Adjon meg egy még nem használt nevet

# Layer templates: the toolbar menu, the dialogs, the reports, and the
# mask-doubt signs. Template names and paths are raw values; raw name lists are
# joined only as raw list values when the status is rendered.
develop-add-layer-template-menu = Rétegsablon hozzáadása
develop-templates-menu = Sablonok
develop-templates-menu-hint = Ugyanazok a rétegek használata több fényképben
develop-no-templates = Még nincsenek sablonok
develop-save-as-template = Mentés sablonként…
develop-save-as-template-hint = A rétegek mentése maszkjaikkal együtt más fényképekben való használathoz
develop-save-as-template-disabled-hint = Ennek a fényképnek nincsenek rétegei
develop-manage-templates = Sablonok kezelése…
# { $count } is the numeric number of layers the template adds.
develop-template-add-hint = { $count ->
    [one] { $count } réteg hozzáadása
   *[other] { $count } réteg hozzáadása
}
# A standalone count label beside a template name in the manage list, formatted
# immediately for that widget, never embedded in a status sentence.
develop-layer-count = { $count ->
    [one] { $count } réteg
   *[other] { $count } réteg
}
# { $doubt } is a stable select key of the mask doubt; the click instruction is
# part of the complete hint message, after the line break.
develop-mask-doubt-hint = { $doubt ->
    [painted] Ezt a maszkot egy másik fényképhez festették. Ellenőrizze, hogy illik-e
    [found-subject] Ezt újra keresték ebben a fényképben. Ellenőrizze, hogy a megfelelő terület-e
   *[missing-subject] Nem található megfelelő ebben a fényképben, így a réteg el van rejtve. Válassza ki a területét, majd jelenítse meg a réteget
}.{"\u000A"}Kattintson a jel eltávolításához.
# { $added } and { $missing } are numeric; { $missing-kind } and { $check-kind }
# are stable select keys ("zero"/"nonzero") for the complete clauses.
develop-status-layers-added = Hozzáadva { $added ->
    [one] { $added } réteg
   *[other] { $added } réteg
}{ $missing-kind ->
    [zero] { "" }
   *[nonzero] { ". " }{ $missing ->
        [one] { $missing } réteg el van rejtve egyező terület nélkül
       *[other] { $missing } réteg el van rejtve egyező terület nélkül
    }
}{ $check-kind ->
    [zero] { "" }
   *[nonzero] { ". " }Ellenőrizze a ⚠-jelzésű maszkokat
}
develop-layer-templates-title = Rétegsablonok
# { $name } is the raw template name.
develop-status-template-saved = A(z) „{ $name }” sablon mentve
# { $name } is the raw new template name.
develop-status-template-renamed = A sablon átnevezve erre: „{ $name }”
# { $name } is the raw deleted template name.
develop-status-template-deleted = A(z) „{ $name }” sablon törölve
develop-status-no-layers-to-save = Nincsenek mentendő rétegek
develop-error-template-save = A sablon mentése nem sikerült: { $technical-details }
develop-error-templates-save = A sablonok mentése nem sikerült: { $technical-details }
develop-error-templates-import = A rétegsablonok importálása nem sikerült: { $technical-details }
# { $count } is the numeric number of imported templates; { $path } is the raw
# path; { $renamed-kind } and { $mask-check-kind } are stable select keys;
# { $names } are the raw final template names, joined only at render.
develop-status-templates-imported = Importálva { $count ->
    [one] { $count } sablon
   *[other] { $count } sablon
} innen: { $path }{ $renamed-kind ->
    [zero] { "" }
   *[nonzero] { ". " }Ütközések átnevezve; végleges nevek: { $names }
}{ $mask-check-kind ->
    [zero] { "" }
   *[nonzero] { ". " }Ellenőrizze a ⚠-jelzésű maszkokat alkalmazásuk után
}
develop-status-template-gone = Egy sablon többé nincs mentve
# { $count } is the numeric number of exported templates; { $path } is raw.
develop-status-templates-exported = Exportálva { $count ->
    [one] { $count } sablon
   *[other] { $count } sablon
} ide: { $path }
develop-error-templates-export = A rétegsablonok exportálása nem sikerült: { $technical-details }
# { $name } is the raw template name.
develop-status-adding-template = „{ $name }” hozzáadása…
# { $name } is the raw template name; { $count } is the numeric photo count.
develop-status-adding-template-to = „{ $name }” hozzáadása ennyi fényképhez: { $count ->
    [one] { $count } fénykép
   *[other] { $count } fénykép
}…
develop-error-add-layers = A rétegek hozzáadása nem sikerült: { $technical-details }
# { $changed }, { $check }, and { $failed } are numeric; { $check-kind } and
# { $failed-kind } are stable select keys ("zero"/"nonzero").
develop-status-templates-added = Rétegek hozzáadva ennyi fényképhez: { $changed ->
    [one] { $changed } fénykép
   *[other] { $changed } fénykép
}{ $check-kind ->
    [zero] { "" }
   *[nonzero] { ". " }Ellenőrizze ennyi fénykép maszkjait: { $check ->
        [one] { $check } fénykép
       *[other] { $check } fénykép
    } az Előhívásban, ⚠-jelzéssel
}{ $failed-kind ->
    [zero] { "" }
   *[nonzero] { ". " }{ $failed ->
        [one] { $failed } fénykép
       *[other] { $failed } fénykép
    } sikertelen
}
# The app-supplied filter name of the native template file dialogs. The default
# filename payloads stay unchanged raw values.
develop-template-file-filter = Rétegsablonok
develop-save-template-title = Rétegek mentése sablonként
develop-template-name-hint = Név, például Portré
# { $count } is the raw numeric number of selected layers.
develop-template-only-selected = Csak a kijelöltek ({ $count })
# { $count } is the raw numeric number of all layers.
develop-template-whole-stack = A teljes verem ({ $count })
develop-template-masks-note = A maszkok is mentésre kerülnek. A témákat, embereket és az égboltot minden fényképben újra keresik.
develop-template-replace-warning = Ez felülírja az azonos nevű sablont

# The lens panel. Lens names, camera names, and diagnostics are raw values and
# stay verbatim. Unit suffixes (" mm", "f/…") and the numeric slider formats
# stay raw, like the other Develop units. The *-kind arguments are stable
# select keys, so each text is one complete message whose branches a
# translation can reword.
develop-lens-correct = Objektív korrekciója
develop-lens-correct-hint = Kapcsolja ki az összehasonlításhoz. A beállítások megmaradnak.
develop-lens-profile-title = Profil
develop-lens-manual-title = Kézi
develop-lens-reset = Visszaállítás
develop-lens-fringes-title = Színes szegélyek világos éleknél
develop-lens-zoom-hint = Nagyítson 100%-ra a megítéléséhez.
develop-lens-applies-hint = Az egész fényképre vonatkozik, az összes réteg előtt.
# Slider labels shared by the manual group and the profile amounts.
develop-lens-distortion = Torzítás
develop-lens-corners = Sarkok
develop-lens-red-cyan = Piros / Cián
develop-lens-blue-yellow = Kék / Sárga
develop-lens-purple = Lila
develop-lens-green = Zöld
develop-lens-use-profile = Objektív profil használata
develop-lens-use-profile-hint = Lensfunból, importált XML profilból vagy magából a fényképből
develop-lens-choose = Objektív választása…
# The hover text of the Import… button (develop-action-import).
develop-lens-import-hint = Lensfun XML vagy XML.GZ objektív profilok importálása
develop-lens-source-database = Adatbázis
develop-lens-source-database-hint = Lensfunból vagy egy Ön által importált profilból
develop-lens-source-embedded = A fényképből
# Also the weak text below an embedded profile; same words, one message.
develop-lens-source-embedded-hint = A fényképezőgép által a fényképbe tárolva
# { $name } is the raw detected lens name.
develop-lens-found = Megtalálva: { $name }
develop-lens-photo-contains-profile = A fénykép profilt tartalmaz.
# { $stored-kind } is "known" with the raw stored lens name in { $lens }, or
# "unknown" without one.
develop-lens-not-found = { $stored-kind ->
    [known] Biztosan nem található: { $lens }
   *[unknown] A fénykép nem tartalmazza az objektív nevét.
}
develop-lens-finished-photo-hint = Sok fényképezőgép már a kész fényképeket is korrigálja. Először az egyenes vonalakat ellenőrizze.
develop-lens-search-hint = Keresés, például: 24-70 2.8
# { $source } is a stable select key ("imported"/"lensfun"); { $name } is the
# raw lens name, shown verbatim by both branches.
develop-lens-choice-name = { $source ->
    [imported] { $name } (importált)
   *[lensfun] { $name }
}
# { $found-kind } is a stable select key ("none"/"some"/"capped"); { $count }
# and { $shown } are numeric.
develop-lens-search-count = { $found-kind ->
    [none] Nem található objektív
    [some] { $count } található
   *[capped] { $shown } / { $count } megjelenítve
}
develop-lens-focal-length-hint = Gyújtótávolság
develop-lens-aperture-hint = Rekesz. A sötét sarkok korrekciójához szükséges
# { $profile-kind } is a stable select key ("embedded"/"database").
develop-lens-amount-missing-hint = { $profile-kind ->
    [embedded] A fénykép ezt nem tartalmazza, vagy nem ismert formában
   *[database] Ehhez az objektívhez nincs mérve
}
develop-lens-remove-fringes = Színes szegélyek eltávolítása
develop-error-lens-correction = Ez az objektívkorrekció nem használható: { $technical-details }
develop-status-lens-profile-unusable = Ez az objektív profil nem használható ehhez a fényképhez
develop-error-lens-profiles-import = Az objektív profilok importálása nem sikerült: { $technical-details }
# The app-supplied filter name of the native lens-profile file dialog.
develop-lens-file-filter = Lensfun XML profilok
develop-status-lens-profile-already-imported = Ez az objektív profil fájl már importálva van
# The structured import report. { $added } and { $more } are numeric;
# { $renamed-shape } is a stable select key ("none"/"one"/"two"/"three"/
# "more") that selects how many raw old/new name pairs the message shows, so
# no renamed list is flattened into an English string. The string literals
# keep the exact spaces and punctuation of the previous status.
develop-status-lens-profiles-imported = Importálva { $added ->
    [one] { $added } objektív profil bejegyzés
   *[other] { $added } objektív profil bejegyzés
}{ $renamed-shape ->
    [none] { "" }
    [one] { "; átnevezve " }„{ $old-1 }” → „{ $new-1 }”
    [two] { "; átnevezve " }„{ $old-1 }” → „{ $new-1 }”, „{ $old-2 }” → „{ $new-2 }”
    [three] { "; átnevezve " }„{ $old-1 }” → „{ $new-1 }”, „{ $old-2 }” → „{ $new-2 }”, „{ $old-3 }” → „{ $new-3 }”
   *[more] { "; átnevezve " }„{ $old-1 }” → „{ $new-1 }”, „{ $old-2 }” → „{ $new-2 }”, „{ $old-3 }” → „{ $new-3 }”, és még { $more } további
}

# The look panel. Look and profile names, camera names, and diagnostics are
# raw values and stay verbatim. Camera-profile presentation reuses the shared
# develop-profile-* messages through develop::profile_text.
develop-look-profile-label = Kamera profil
develop-look-profile-label-hint = Hogyan válnak a fényképezőgép által mért fényből színek
# The raw file diagnostic is identified as technical details.
develop-look-profile-not-used = ⚠ A profil nem használt: { $technical-details }
# { $camera } is the raw camera name.
develop-look-default-for-camera = Használat új fényképekhez innen: { $camera }
# { $group } is a stable select key ("color"/"film"/"cinema"/"black-white"/
# "imported") of the look group, never the translated label.
develop-look-group = { $group ->
    [color] Szín
    [film] Film
    [cinema] Mozi
    [black-white] F-F
   *[imported] Importált
}
develop-look-empty-hint = Importáljon színtáblákat (.cube) a használatukhoz itt.
# The hover text of the Import… button (develop-action-import).
develop-look-import-button-hint = Színtáblák (.cube) és kamera profilok (.dcp)
# { $name } is the raw look name; the raw file diagnostic is identified as
# technical details.
develop-look-not-used = ⚠ A(z) „{ $name }” nem használt: { $technical-details }
develop-look-amount = Mennyiség
# The display name of the tile that stands for the photo without a look. The
# functional name of that synthetic look stays unchanged.
develop-look-none = Nincs
# { $look-kind } is "none" or "some" with the raw look name in { $name }.
develop-look-section-title = { $look-kind ->
    [none] Lookok
   *[some] Lookok: { $name }
}
develop-look-remove-from-list = Eltávolítás a listából
# { $name } is the raw shown name of the imported file. This text came from a
# Rust line-continuation literal; the whitespace is byte-identical.
develop-look-remove-hint = A(z) „{ $name }” eltávolítása a listából. Az azt használó fényképek változatlanok maradnak, és újra importálhatja
develop-error-look-previews = A lookok megjelenítése nem sikerült: { $technical-details }
develop-error-look-list-store = A lookok listájának tárolása nem sikerült: { $technical-details }
develop-error-look-import = A look importálása nem sikerült: { $technical-details }
# The structured import status. { $kind } is a stable select key
# ("look"/"profile-camera"/"profile"); { $name } and { $camera } are raw
# values shown verbatim by the branches that use them.
develop-status-look-imported = { $kind ->
    [look] A(z) „{ $name }” look importálva
    [profile-camera] A(z) „{ $name }” profil importálva ennek: { $camera }
   *[profile] A(z) „{ $name }” profil importálva
}
# The app-supplied filter name of the native look file dialog.
develop-look-file-filter = Lookok és kamera profilok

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
develop-layers-add-menu = + Réteg
develop-layers-add-question = Melyik területet módosítsa?
develop-layers-whole-photo = Egész fénykép
develop-layers-add-menu-hint = Réteg hozzáadása az összes beállítással, az egész fényképhez vagy egy részéhez
develop-layers-action-group = Csoport
develop-layers-action-duplicate = Duplikálás
develop-layers-action-ungroup = Csoport bontása
develop-layers-save-as-template = Mentés sablonként…
# The toolbar button hints, combined with their shortcut by shortcut-hint.
develop-layers-group-hint = A kijelölt rétegek csoportosítása
develop-layers-duplicate-hint = A kijelölt rétegek duplikálása
develop-layers-delete-hint = A kijelölt rétegek törlése
develop-layers-select-first-hint = Először válasszon réteget
develop-layers-nodes-toggle = Csomópontok
develop-layers-nodes-toggle-hint = A rétegek és maszkok megjelenítése összekapcsolt csomópontokként, maszkok rétegek közötti mozgatásához
# Also the hover text of the background node in the node view.
develop-layers-background-hint = Az egész fénykép beállítása
# Also the plain hover text of the eye button in the node view.
develop-layers-show-hide = Megjelenítés vagy elrejtés
# { $collapsed-kind } is a stable select key ("collapsed"/"expanded").
develop-layers-group-visibility-hint = { $collapsed-kind ->
    [collapsed] A csoport rétegeinek megjelenítése
   *[expanded] A csoport rétegeinek elrejtése
}
develop-layers-color-tag-hint = Szín módosítása
develop-layers-move-down-hint = Lefelé mozgatás
develop-layers-move-up-hint = Felfelé mozgatás
# { $modifiers } is the raw formatted command modifier of the platform. The
# newline is byte-identical to the previous literal.
develop-layers-name-hint = Kattintson duplán az átnevezéshez, jobb klikk a többhöz.{"\u000A"}{ $modifiers }+kattintás és Shift+kattintás több réteg kiválasztásához.
develop-layers-opacity = Átlátszatlanság
develop-layers-blend-mode = Keverési mód
# { $count } is the numeric number of layers in the group.
develop-layers-group-count = Csoport { $count ->
    [one] { $count } réteggel
   *[other] { $count } réteggel
}
develop-layers-add-for = Réteg hozzáadása ehhez

# The mask section, the mask shape settings, and the brush settings.
develop-layers-add-area-menu = + Terület
develop-layers-add-area-hint = Terület hozzáadása ennek a rétegnek a maszkjához
develop-layers-show-mask = Maszk megjelenítése
develop-layers-show-mask-hint = A maszkolt terület piros színezése. A változás nélküli rétegek mindig megjelenítik
develop-layers-whole-photo-mask-note = A réteg az egész fényképet módosítja.
develop-layers-edit-mask-hint = Maszk szerkesztése
develop-layers-remove-hint = Eltávolítás
develop-layers-feather = Lágyítás
develop-layers-edge-smoothness = Él simaság
develop-layers-edge-smoothness-hint = Zaj és finom textúra figyelmen kívül hagyása a fényerő és szín tartományokban
develop-layers-density = Sűrűség
develop-layers-invert = Megfordítás
develop-layers-linear-gradient-note = Húzza a fogantyúkat a fényképen. A teljes hatás a zöldnél kezdődik.
develop-layers-radial-gradient-note = Húzza a fogantyúkat a fényképen: zöld mozgat, piros méretez, kék forgat.
develop-layers-brush-paint = Festés
develop-layers-brush-paint-hint = Hozzáadás a maszkhoz
develop-layers-brush-erase = Törlés
develop-layers-brush-erase-hint = Eltávolítás a maszkból (vagy tartsa lenyomva az Alt-ot festés közben)
develop-layers-brush-clear = Törlés
develop-layers-darkest = Legsötétebb
develop-layers-brightest = Legvilágosabb
# Also the smoothness slider of the color range in the area tools.
develop-layers-smoothness = Simaság
# Also the pick label of the color range in the area tools.
develop-layers-pick-from-photo = Kiválasztás a fényképből
develop-layers-pick-luminance-hint = Kattintson a fényképre a fényerő ottani kiválasztásához
# This text came from a Rust line-continuation literal; the whitespace is
# byte-identical to the previous text.
develop-layers-subject-note = Szín alapján kiválasztva. Ha valami hiányzik, rajzoljon egy másik keretet a Téma eszközzel, vagy fessen az ecsettel.
# Also the weak note of the people mask in the people tool.
develop-layers-sky-note = Ha valami hiányzik vagy túl sok, adjon hozzá ecsetet.
develop-layers-brush-size = Méret
develop-layers-brush-hardness = Keménység
develop-layers-brush-strength = Erősség
develop-layers-pen-pressure = Toll nyomás
develop-layers-brush-note = Húzza a fényképen a festéshez. A [ és ] megváltoztatja a méretet.

# The area tools: the color range and the canvas note of the active tool.
develop-areas-remove-color-hint = Kattintson az eltávolításhoz
develop-areas-pick-color-hint = Kattintson a fénykép egy színére. Shift+kattintás másik szín hozzáadásához
develop-areas-tolerance = Tűrés
# { $note } is a stable select key of the canvas note.
develop-canvas-note = { $note ->
    [camera-jpeg] A fényképezőgép JPEG-je
    [before] Előtte
    [guides] Rajzoljon vonalakat a függőleges vagy vízszintes élek mentén
    [repair] Kattintson egy foltra vagy piros szemre, vagy fessen át rajta
    [brush-dodge] Fessen a világosításhoz. Alt visszaveszi
    [brush-burn] Fessen a sötétítéshez. Alt visszaveszi
    [brush] Festés. Alt töröl
    [linear] Húzza a teljes hatástól a végéig
    [radial] Húzza a középtől a szélig
    [luminance] Kattintson a fényerőre a kiválasztáshoz
    [range-color] Kattintson a színre a kiválasztáshoz. Shift+kattintás másik szín hozzáadásához
    [hue] Kattintson egy színre, vagy válassza ki a színkerékben
    [subject] Rajzoljon keretet a teljes téma köré
    [mixer-color] Kattintson a módosítandó színre
    [grey] Kattintson valamire, aminek szürkének kellene lennie
   *[color-chart] Mozgassa a sarkokat a 24 színmezőéhez
}

# The people tool and the retouch menu. The part and retouch names that are
# stored as layer names stay raw through parts_name and Retouch::name; these
# selects are the display mapping with stable keys.
# { $part } is a stable select key of a person part.
develop-person-part-name = { $part ->
    [person] Egész személy
    [head] Fej
    [hair] Haj
    [clothes] Ruházat
    [face-skin] Arbőr
    [body-skin] Testbőr
    [eyes] Szemek
    [irises] Íriszek
    [eyebrows] Szemöldökök
    [lips] Ajkak
   *[teeth] Fogak
}
# { $part } is a stable select key of a person part.
develop-person-part-hint = { $part ->
    [person] Ruházattal és azzal, amit tart
    [head] Haj, arc, kalapok és szemüvegek, nyak nélkül
    [hair] Szakállak is, ha hosszúak
    [clothes] Minden, amit visel
    [face-skin] Szemek, szemöldökök és száj nélkül, például simításhoz
    [body-skin] Nyak, karok, kezek és lábak
    [eyes] Minden a két szem szemhéjai között
    [irises] Mindkét szem színes része, a pupillákkal
    [eyebrows] Mindkét szemöldök
    [lips] A száj belseje nélkül
   *[teeth] Egy nyitott száj belseje
}
# Also the "People" menu button of the layers panel.
develop-people-name = Emberek
develop-people-retouch-label = Retusálás
develop-people-remove-blemishes = Hibák eltávolítása
develop-people-remove-blemishes-hint = Pattanások és kis foltok javítása arcokon. Utána minden javítást módosíthat
develop-people-remove-red-eyes = Piros szemek eltávolítása
develop-people-remove-red-eyes-hint = Vakutól piros pupillák sötétítése
# { $retouch } is a stable select key. The English branches are
# byte-identical to Retouch::name, which stays the stored layer name.
develop-retouch-name = { $retouch ->
    [smooth-skin] Sima bőr
    [brighten-eyes] Szemek világosítása
   *[whiten-teeth] Fogak fehérítése
}
# { $retouch } is a stable select key, shared with develop-retouch-name. The
# smooth-skin text came from a Rust line-continuation literal; the whitespace
# is byte-identical.
develop-retouch-hint = { $retouch ->
    [smooth-skin] Réteg hozzáadása, amely egyenletesebbé teszi a bőrt és megőrzi pórusait. Módosítsa a Részlet lapon
    [brighten-eyes] Réteg hozzáadása, amely minden szemet világosabbá és tisztábbá tesz
   *[whiten-teeth] Réteg hozzáadása, amely a fogakat világosabbá és kevésbé sárgává teszi
}
develop-people-choose = Emberek kiválasztása…
develop-people-choose-hint = Az emberek újra megtalálása ezen a fényképen, csak néhányuk kiválasztásához
develop-people-everyone = Mindenki
develop-people-everyone-hint = Ezeknek a részeknek a kiválasztása az összes embernél
develop-people-person-hint = Csak ennek a személynek a kiválasztása. Kattintson másokra a hozzáadásukhoz
# { $number } is the numeric 1-based index of the portrait.
develop-people-person-number = { $number }. személy

# The node view. The window title is display-only; the window keeps the
# stable identity salt "Nodes" in node_view.rs.
develop-nodes-title = Csomópontok
develop-nodes-photo = Fénykép
develop-nodes-look = Look
develop-nodes-result = Eredmény
develop-nodes-mask = Maszk
develop-nodes-drag-layer-hint = Húzza egy másik rétegre a sorrend megváltoztatásához
develop-nodes-drag-mask-hint = Húzza egy másik rétegre a használatához ott. Ha annak van maszkja, kicserélődnek
# The node summary wrappers take each part as a complete message or raw value
# in a named argument, so translations reorder the parts instead of
# assembling fragments; a single part needs no wrapper.
develop-nodes-summary-two = { $first } · { $second }
develop-nodes-summary-three = { $first } · { $second } · { $third }
# { $count } is the numeric number of layers in the group.
develop-nodes-layer-count = { $count ->
    [one] { $count } réteg
   *[other] { $count } réteg
}
develop-nodes-mask-empty = Üres
# { $shape } is the display name of the first mask component, formatted as a
# complete message; { $count } is the numeric number of the other ones.
develop-nodes-mask-summary = { $shape } + { $count }

# Shared selects of the layers and mask UI. The English branches are
# byte-identical to the previous Debug and literal texts.
# { $mode } is a stable select key of a blend mode.
develop-blend-mode-name = { $mode ->
    [normal] Normál
    [multiply] Szorzás
    [screen] Képernyő
    [overlay] Átfedés
    [soft-light] LágyFény
    [hard-light] KeményFény
    [color] Szín
    [luminosity] Fényerő
    [hue] Színárnyalat
    [saturation] Telítettség
    [difference] Különbség
    [lighter-color] VilágosabbSzín
   *[darker-color] SötétebbSzín
}
# { $combine } is a stable select key of a mask combine mode.
develop-mask-combine-name = { $combine ->
    [add] Hozzáadás
    [subtract] Kivonás
   *[intersect] Metszet
}
# { $shape } is a stable select key of a mask shape or area tool; { $parts }
# is the display name of the people parts, formatted as a complete message
# and used only by the people branch. The English branches are byte-identical
# to shape_name, which stays the stored functional name.
develop-mask-shape-name = { $shape ->
    [linear-gradient] Lineáris átmenet
    [radial-gradient] Radiális átmenet
    [brightness-range] Fényerő tartomány
    [color-range] Szín tartomány
    [color-wheel] Színkerék
    [brush] Ecset
    [subject] Téma
    [people] { $parts }
    [sky] Égbolt
    [ai-subject] MI Téma
   *[ai-sky] MI Égbolt
}

# Statuses of the layers, areas, people, and nodes. Counts are numeric
# arguments with plurals or stable select keys; names are raw values.
# { $count } is the numeric number of deleted layers.
develop-status-layers-deleted = Törölve { $count ->
    [one] { $count } réteg
   *[other] { $count } réteg
}
# { $count } is the numeric number of duplicated layers.
develop-status-layers-duplicated = Duplikálva { $count ->
    [one] { $count } réteg
   *[other] { $count } réteg
}
# { $count } is the numeric number of grouped layers.
develop-status-layers-grouped = Csoportosítva { $count ->
    [one] { $count } réteg
   *[other] { $count } réteg
}
develop-status-group-dissolved = Csoport feloldva
# { $name } is the raw name of the added layer.
develop-status-layer-added = Réteg hozzáadva: { $name }
develop-status-looking-for-subject = A téma keresése…
develop-status-subject-selected = Téma kiválasztva. Javítsa további keretekkel vagy az ecsettel
develop-status-looking-for-sky = Az égbolt keresése…
develop-status-sky-selected = Égbolt kiválasztva. Javítsa az ecsettel
# Also the label while the people mask searches in the people tool.
develop-status-looking-for-people = Emberek keresése…
# { $found-kind } is a stable select key ("none"/"one"/"many"); { $count } is
# the numeric number of faces and is used only by the many branch.
develop-status-faces-found = { $found-kind ->
    [none] Nem található arc
    [one] Egy arc található
   *[many] { $count } arc található
}
develop-status-no-face-found = Nem található arc. Ellenőrizze, hogy a megfelelő dolgok vannak-e kiválasztva
# { $name } is the raw stored name of the selected parts.
develop-status-parts-selected = Kiválasztva: { $name }. Válasszon több részt jobbra
# { $moved-kind } is a stable select key ("exchanged"/"moved").
develop-status-mask-moved = { $moved-kind ->
    [exchanged] Mindkét réteg maszkjai kicserélve
   *[moved] A maszk áthelyezve a másik rétegre
}

# Errors of the layers, areas, people, and nodes. Structured service and task
# errors map at the app boundary; unmapped diagnostics stay raw technical
# details after the colon, byte-identical to the old contexts.
develop-error-layers-delete = A rétegek törlése nem sikerült: { $technical-details }
develop-error-layers-duplicate = A rétegek duplikálása nem sikerült: { $technical-details }
develop-error-layers-toggle = A rétegek váltása nem sikerült: { $technical-details }
develop-error-layers-group = A rétegek csoportosítása nem sikerült: { $technical-details }
develop-error-layers-ungroup = A csoport bontása nem sikerült: { $technical-details }
# Shared by the layers panel and the node view.
develop-error-layer-toggle = A réteg váltása nem sikerült: { $technical-details }
# Shared by the layers panel and the node view.
develop-error-layer-move = A réteg mozgatása nem sikerült: { $technical-details }
develop-error-layer-color-tag = A színcímke beállítása nem sikerült: { $technical-details }
develop-error-layer-thumbnail = A réteg miniatűrjének renderelése nem sikerült: { $technical-details }
develop-error-layer-rename = A réteg átnevezése nem sikerült: { $technical-details }
develop-error-layer-opacity = Az átlátszatlanság beállítása nem sikerült: { $technical-details }
develop-error-layer-blend-mode = A keverési mód beállítása nem sikerült: { $technical-details }
develop-error-layer-adjustments = A beállítások módosítása nem sikerült: { $technical-details }
develop-error-mask-combine = A kombinálási mód beállítása nem sikerült: { $technical-details }
develop-error-mask-remove = A maszk eltávolítása nem sikerült: { $technical-details }
develop-error-mask-feather = A lágyítás beállítása nem sikerült: { $technical-details }
develop-error-mask-edge-smoothness = Az él simaság beállítása nem sikerült: { $technical-details }
develop-error-mask-density = A sűrűség beállítása nem sikerült: { $technical-details }
develop-error-mask-invert = A maszk megfordítása nem sikerült: { $technical-details }
# Shared by the layers panel, the area tools, and the people tool.
develop-error-mask-change = A maszk módosítása nem sikerült: { $technical-details }
develop-error-mask-clear-strokes = A vonások törlése nem sikerült: { $technical-details }
develop-error-mask-add = A maszk hozzáadása nem sikerült: { $technical-details }
develop-error-layer-add = A réteg hozzáadása nem sikerült: { $technical-details }
develop-error-range-color-pick = A tartomány szín kiválasztása nem sikerült: { $technical-details }
# Shared by the area tools and the people tool.
develop-error-nothing-selected = Nincs kiválasztva: { $technical-details }
develop-error-nothing-changed = Semmi sem változott: { $technical-details }
develop-error-mask-move = A maszk mozgatása nem sikerült: { $technical-details }

# The crop tool. Fixed ratio names are raw numeric readouts in Rust
# ("{long} : {short}"), so only the worded ones are catalog messages.
develop-crop-ratio-label = Arány
develop-crop-ratio-free = Szabad
develop-crop-ratio-original = Eredeti
develop-crop-swap = Csere
develop-crop-swap-hint = Szélesség és magasság felcserélése
develop-crop-straighten = Kiegyenesítés
develop-crop-perspective-vertical = Függőleges
develop-crop-perspective-horizontal = Vízszintes
# The turn buttons keep their icons in the catalog message, so Rust does not
# assemble the icon and the word from fragments.
develop-crop-turn-left = ⟲ Balra
develop-crop-turn-left-hint = Forgatás 90°-kal az óramutató járásával ellentétesen
develop-crop-turn-right = ⟳ Jobbra
develop-crop-turn-right-hint = Forgatás 90°-kal az óramutató járásával megegyezően
develop-crop-flip = Tükrözés
develop-crop-flip-hint = Bal és jobb felcserélése
develop-crop-reset = Visszaállítás
develop-crop-reset-hint = A teljes fénykép megjelenítése, ahogy készült
# Shared by the crop and the repair tool.
develop-done = Kész
develop-crop-done-hint = A kivágás eszköz bezárása (Enter)
develop-crop-straighten-by-lines = Kiegyenesítés vonalakkal
# { $upright } is a stable select key ("level"/"vertical"/"full"). The hints
# are complete messages: the previous ", by lines that are found in it" suffix
# is part of each branch, not assembled in Rust.
develop-crop-upright-name = { $upright ->
    [level] Szint
    [vertical] Függőleges
   *[full] Teljes
}
develop-crop-upright-hint = { $upright ->
    [level] Csak a fénykép forgatása, a benne talált vonalak alapján
    [vertical] Falak és más függőleges vonalak párhuzamossá tétele, a benne talált vonalak alapján
   *[full] Függőleges és vízszintes vonalak párhuzamossá tétele, a benne talált vonalak alapján
}
develop-crop-draw-lines = Vonalak rajzolása
# The previous Rust line-continuation literal is byte-identical here.
develop-crop-draw-lines-hint = Rajzoljon a függőleges vagy vízszintes élek mentén. Egy vonal forgatja a fényképet. Kettő egyfajtából perspektívát is korrigál
develop-crop-remove-lines = Vonalak eltávolítása
develop-crop-remove-lines-hint = A fénykép változatlan marad
develop-status-crop-line-too-strong = Ez a vonal túl erős korrekciót igényelne
develop-status-looking-for-lines = Vonalak keresése…
develop-status-photo-straightened = Fénykép kiegyenesítve

# The repair tool.
develop-error-repairs-place = A javítások elhelyezése nem sikerült: { $technical-details }
develop-error-repair-move = A javítás mozgatása nem sikerült: { $technical-details }
develop-error-repair-source-move = A forrás mozgatása nem sikerült: { $technical-details }
develop-error-nothing-repaired = Semmi sem javítva: { $technical-details }
develop-error-repair-delete = A javítás törlése nem sikerült: { $technical-details }
develop-status-repair-deleted = Javítás törölve
develop-error-repair-change = A javítás módosítása nem sikerült: { $technical-details }
# { $number } is the raw 1-based index of the selected repair, { $count } the
# raw total number of repairs.
develop-repair-selected = { $number }. javítás a(z) { $count } összesből
develop-repair-new = Új javítások
# { $kind } is a stable select key ("heal"/"clone"/"red-eye").
develop-repair-kind-name = { $kind ->
    [heal] Gyógyítás
    [clone] Klónozás
   *[red-eye] Piros szem
}
develop-repair-kind-hint = { $kind ->
    [heal] Másik rész struktúrájának használata, a folt körüli színnel és fényerővel
    [clone] Másik rész másolása úgy, ahogy van
   *[red-eye] Piros pupilla sötétítése. A körön belül minden más változatlan marad
}
develop-repair-size = Méret
develop-repair-softness = Lágyság
develop-repair-other-source = Másik forrás
develop-repair-other-source-hint = A fénykép másik részének használata. A fehér kört is húzhatja
# Combined with its shortcut by shortcut-hint, like the toolbar hints.
develop-repair-delete-hint = Javítás törlése
develop-repair-delete-all = Összes törlése
develop-error-repairs-delete = A javítások törlése nem sikerült: { $technical-details }
# { $count } is the raw number of deleted repairs. The previous English used
# the plural for every count, also for one; that output stays byte-identical.
develop-status-repairs-deleted = Törölve { $count } javítás
develop-repair-note = A javítások az összes réteg és beállítás alatt módosítják a fényképet.

# The repair search.
develop-repair-search-dust = Por
develop-repair-search-sensitivity = Érzékenység
develop-repair-search-dust-hint = Kis sötét foltok javítása sima területeken, például az égbolton
develop-repair-search-find-dust = Por keresése
develop-repair-search-skin = Bőr
# The previous Rust line-continuation literal is byte-identical here.
develop-repair-search-blemishes-hint = Pattanások és kis foltok javítása arcokon. A sötét anyajegyek megmaradnak. Kattintson egy körre a javítás módosításához vagy törléséhez
develop-repair-search-find-blemishes = Hibák keresése
develop-repair-search-eyes = Szemek
develop-repair-search-red-eyes-hint = Vakutól piros pupillák sötétítése. Kézi korrekcióhoz válassza a Piros szem lehetőséget felül, és kattintson rá
develop-repair-search-find-red-eyes = Piros szemek keresése
develop-repair-search-all = Összes javítás
develop-repair-search-copy = Másolás
develop-repair-search-copy-hint = Más fényképekhez ugyanazzal a porral. Több fényképbe való beillesztéshez válassza ki őket a Könyvtárban, és jobb klikkeljen az egyikre
develop-repair-search-paste = Beillesztés
develop-repair-search-paste-hint = A fényképezőgép érzékelőjének ugyanazon helyeinek javítása ezen a fényképen
develop-status-looking-for-dust = Por keresése…
develop-status-looking-for-blemishes = Hibák keresése…
develop-status-looking-for-red-eyes = Piros szemek keresése…
develop-status-pasting-repairs = Javítások beillesztése…
develop-status-no-repairs-to-copy = Nincs mit másolni. A piros szemek máshol vannak más fényképeken
# { $count } is the raw number of copied repairs.
develop-status-repairs-copied = { $count ->
    [one] Másolva { $count } javítás
   *[other] Másolva { $count } javítás
}
develop-error-repairs-find = A javítások keresése nem sikerült: { $technical-details }
# The search results are complete messages with raw numeric arguments, so a
# cached status renders again in another catalog. { $outside } is the raw
# number of found repairs without a source; the previous English used no noun
# for it, and that stays byte-identical.
develop-status-no-red-eyes-found = Nem található piros szem
develop-status-no-red-eyes-found-with-outside = Nem található piros szem. { $outside } nem illeszkedett ebbe a fényképbe
develop-status-nothing-new-to-repair = Nincs új javítandó
develop-status-nothing-new-to-repair-with-outside = Nincs új javítandó. { $outside } nem illeszkedett ebbe a fényképbe
develop-status-repairs-added = { $count ->
    [one] Hozzáadva { $count } javítás
   *[other] Hozzáadva { $count } javítás
}
develop-status-repairs-added-with-outside = { $count ->
    [one] Hozzáadva { $count } javítás. { $outside } nem illeszkedett ebbe a fényképbe
   *[other] Hozzáadva { $count } javítás. { $outside } nem illeszkedett ebbe a fényképbe
}
# { $count } is the raw number of photos to repair.
develop-status-repairing-photos = { $count ->
    [one] { $count } fénykép javítása…
   *[other] { $count } fénykép javítása…
}
# Shared by pasting into the open photo and into library photos.
develop-error-repairs-paste = A javítások beillesztése nem sikerült: { $technical-details }
# The copy report for library photos. { $changed } is the raw number of
# changed photos, { $outside } of repairs without a source, { $failed } of
# failed photos. Each combination is a complete message; the previous English
# assembled them from fragments.
develop-status-repairs-pasted = { $changed ->
    [one] Javítva { $changed } fénykép
   *[other] Javítva { $changed } fénykép
}
develop-status-repairs-pasted-with-outside = { $changed ->
    [one] Javítva { $changed } fénykép
   *[other] Javítva { $changed } fénykép
}. { $outside ->
    [one] { $outside } javítás
   *[other] { $outside } javítás
} nem illeszkedett
develop-status-repairs-pasted-with-failed = { $changed ->
    [one] Javítva { $changed } fénykép
   *[other] Javítva { $changed } fénykép
}. { $failed ->
    [one] { $failed } fénykép
   *[other] { $failed } fénykép
} sikertelen
develop-status-repairs-pasted-with-outside-and-failed = { $changed ->
    [one] Javítva { $changed } fénykép
   *[other] Javítva { $changed } fénykép
}. { $outside ->
    [one] { $outside } javítás
   *[other] { $outside } javítás
} nem illeszkedett. { $failed ->
    [one] { $failed } fénykép
   *[other] { $failed } fénykép
} sikertelen

# The canvas and its zoom. { $kind } is a stable select key ("fit"/"scale");
# { $percent } is the raw numeric readout, formatted in Rust ("{:.0}") so it
# stays byte-identical; the catalog supplies the wording around it.
develop-canvas-zoom = { $kind ->
    [fit] Illesztés { $percent }%
   *[scale] { $percent }%
}
develop-canvas-zoom-in-hint = Nagyítás (görgő)
develop-canvas-fit-hint = Ablakhoz illesztés (kattintson duplán a fényképre)
develop-canvas-zoom-out-hint = Kicsinyítés (görgő)
# The empty canvas reuses develop-no-photo-open for its label.
develop-canvas-choose-in-library = Válasszon egyet a könyvtárban

# The focus mode. { $name } is the raw stored filename of the shown photo.
# The separator and wording come from the catalog, not from Rust fragments.
develop-focus-opening = { $name }  ·  Megnyitás…
# { $zoom } is the complete zoom message, formatted as a named argument.
develop-focus-zoom = { $name }  ·  { $zoom }
develop-focus-before = Előtte
develop-focus-before-hint = A fénykép megjelenítése módosítások nélkül
develop-focus-compare-hint = Szerkesztetlen balra, szerkesztett jobbra
# Combined with its shortcut by shortcut-hint, like the toolbar hints.
develop-focus-show-panels = Panelek újbóli megjelenítése
# { $hint } is the complete shortcut hint, formatted as a named argument; the
# previous Rust concatenation appended " or Esc" to it.
develop-focus-exit = Kilépés
develop-focus-exit-hint = { $hint } vagy Esc

# The focus points.
develop-focus-points-name = Fókuszpontok
develop-focus-points-hint = Megjelenítés, hová fókuszált a fényképezőgép
develop-focus-points-unavailable = A fényképezőgép nem tárolt fókuszpontokat ebben a fényképben

# The camera JPEG.
develop-camera-jpeg-name = Fényképezőgép JPEG
develop-camera-jpeg-hint = A fényképezőgép által készített JPEG megjelenítése, módosításai nélkül
develop-camera-jpeg-opening = A JPEG megnyitása…
develop-error-camera-jpeg-cannot-show = A JPEG nem jeleníthető meg: { $technical-details }
develop-error-camera-jpeg-show = A JPEG megjelenítése nem sikerült: { $technical-details }

# The loupe. The "100%" corner label is a pure numeric readout and stays raw.
develop-loupe-hint = Húzza másik rész megtekintéséhez, vagy kattintson a fényképre
develop-error-loupe-update = A 100%-os nézet frissítése nem sikerült: { $technical-details }

# The filmstrip. All counts and dimensions are raw numbers.
develop-filmstrip-empty = A könyvtár nem mutat fényképeket
# { $position } is the raw 1-based position, { $count } the raw number of photos.
develop-filmstrip-position = { $position } / { $count }
# { $name } is the raw filename, { $variant } the raw copy number.
develop-filmstrip-variant = { $name }, { $variant }. másolat
# { $cropped } is a stable select key ("cropped"/"neutral"); { $width } and
# { $height } are the raw pixel dimensions.
develop-filmstrip-size = { $cropped ->
    [cropped] { $width } × { $height }, kivágva
   *[neutral] { $width } × { $height }
}

# The Develop tool bar. { $tool } is a stable select key of the button name.
# Names with their own messages reuse them: People (develop-people-name),
# Before (develop-focus-before), Compare (library-compare), Undo and Redo
# (library-undo, library-redo).
develop-tool-name = { $tool ->
    [cursor] Kurzor
    [repair] Javítás
    [gray] Szürke
    [brush] Ecset
    [linear] Lineáris
    [radial] Radiális
    [brightness] Fényerő
    [color] Szín
    [wheel] Kerék
    [subject] Téma
    [dodge] Világosítás
    [sky] Égbolt
   *[filmstrip] Filmszalag
}
# Plain help messages, combined with their shortcut by shortcut-hint.
develop-tool-cursor-help = Rétegek kiválasztása és maszk fogantyúk húzása
develop-tool-repair-help = Por, hibák és vékony vonalak eltávolítása
develop-tool-grey-help = Kattintson valami semleges szürkére a fehéregyensúly beállításához
develop-tool-dodge-help = Világosítás és sötétítés: a fénykép részeinek fokozatos világosítása vagy sötétítése festéssel
develop-tool-compare-hint = Osztott nézet: szerkesztetlen balra, szerkesztett jobbra. Húzza az elválasztót
develop-tool-filmstrip-hint = A könyvtár fényképeinek megjelenítése alul
develop-tool-export-hint = A megnyitott fénykép hozzáadása az exportálási sorhoz
develop-tool-export-name = Exportálás
develop-tool-mask-name = Maszk
develop-tool-people-select-label = Kiválasztás
# Help messages with the mask suffix. { $command } is the raw formatted COMMAND
# modifier; { $shortcut } is the raw formatted key of the action. The bound and
# unbound variants are separate complete messages, so no prelocalized fragment
# is passed into another sentence. The line break after the first line is part
# of the message, byte-identical to the previous Rust "\n".
develop-tool-brush-help = Annak a területnek a festése, amelyet egy réteg módosít ({ $shortcut }).
    Hozzáad a kijelölt réteg maszkjához. Ha a háttér van kiválasztva, réteget hoz létre ({ $command }+Z eltávolítja).
develop-tool-brush-help-no-shortcut = Annak a területnek a festése, amelyet egy réteg módosít.
    Hozzáad a kijelölt réteg maszkjához. Ha a háttér van kiválasztva, réteget hoz létre ({ $command }+Z eltávolítja).
develop-tool-linear-help = Húzza a fényképen egy átmenethez az egyik oldaltól a másikig.
    Hozzáad a kijelölt réteg maszkjához. Ha a háttér van kiválasztva, réteget hoz létre ({ $command }+Z eltávolítja).
develop-tool-radial-help = Húzza a fényképen egy körkörös átmenethez.
    Hozzáad a kijelölt réteg maszkjához. Ha a háttér van kiválasztva, réteget hoz létre ({ $command }+Z eltávolítja).
develop-tool-brightness-help = Kattintson a fényképre az azonos fényerejűek kiválasztásához.
    Hozzáad a kijelölt réteg maszkjához. Ha a háttér van kiválasztva, réteget hoz létre ({ $command }+Z eltávolítja).
develop-tool-color-help = Kattintson a fényképre az azonos színűek kiválasztásához.
    Hozzáad a kijelölt réteg maszkjához. Ha a háttér van kiválasztva, réteget hoz létre ({ $command }+Z eltávolítja).
develop-tool-wheel-help = Színtartomány kiválasztása egy színkerékben.
    Hozzáad a kijelölt réteg maszkjához. Ha a háttér van kiválasztva, réteget hoz létre ({ $command }+Z eltávolítja).
develop-tool-subject-help = Rajzoljon keretet valami köré a kiválasztásához.
    Hozzáad a kijelölt réteg maszkjához. Ha a háttér van kiválasztva, réteget hoz létre ({ $command }+Z eltávolítja).
develop-tool-sky-help = Az égbolt kiválasztása, tükröződései nélkül.
    Hozzáad a kijelölt réteg maszkjához. Ha a háttér van kiválasztva, réteget hoz létre ({ $command }+Z eltávolítja).
develop-tool-people-help = Emberek retusálása, vagy hajuk, bőrük, szemük vagy más részeik kiválasztása.
    A kiválasztás hozzáad a kijelölt réteg maszkjához. Ha a háttér van kiválasztva, réteget hoz létre ({ $command }+Z eltávolítja).
develop-tool-mask-help = A kijelölt réteg maszkjának piros színezése ({ $shortcut }).
    A változás nélküli rétegek mindig megjelenítik.
develop-tool-mask-help-no-shortcut = A kijelölt réteg maszkjának piros színezése.
    A változás nélküli rétegek mindig megjelenítik.

# Print module. Product names, printer names, paper and photo size names,
# units, and symbolic glyphs are not translated.
print-no-photos = Válasszon fényképeket a Könyvtárban vagy nyisson meg egyet az Előhívásban a nyomtatáshoz.
print-photos-not-loaded = A kijelölt fényképek nem tölthetők be.
print-photos-to-print = Nyomtatandó fényképek:
print-photo-number = { $number }. fénykép
print-save-as-pdf = Mentés PDF-ként…
print-print = Nyomtatás
print-presets-title = Presetek
print-my-presets = Saját presetek
print-save-as-preset = Mentés presetként…
print-save-as-preset-hint = A jelenlegi beállítások mentése az újrahasznosításukhoz
# { $name } is the raw preset name.
status-print-preset-deleted = A(z) "{ $name }" nyomtatási preset törölve
error-print-presets-save = A presetek mentése nem sikerült: { $technical-details }
status-print-preset-saved = A(z) "{ $name }" nyomtatási preset mentve
print-preset-new-name = A(z) "{ $name }" új neve
print-preset-name-label = A preset neve
print-preset-name-taken = Másik presetnek van ez a neve
status-print-preset-renamed = A nyomtatási preset átnevezve erre: "{ $name }"
print-printer = Nyomtató
print-no-printers = Nem található nyomtató. Mentse PDF-ként inkább.
print-choose-printer = Válasszon nyomtatót
print-printer-default = { $name } (alapértelmezett)
print-copies = Példányszám:
print-layout = Elrendezés
print-template = Sablon
print-layout-template = { $template ->
    [single-image] Egyetlen kép
    [contact-sheet] Kontaktlap
   *[picture-package] Képcsomag
}
print-rotate-to-fit = Forgatás az illeszkedéshez
print-alignment = Igazítás
print-alignment-value = { $alignment ->
   *[center] Középen
    [top-left] Balra felül
}
# Widget prefixes keep their trailing space inside a string literal.
print-rows-prefix = { "Sorok: " }
print-columns-prefix = { "Oszlopok: " }
print-spacing-prefix = { "Térköz: " }
print-cells = Cellák:
print-cell-size = { $width }×{ $height } mm
print-add-cell = + Cella hozzáadása
print-page = Oldal
print-paper = Papír
print-paper-custom = Egyéni
print-orientation = Tájolás
print-orientation-value = { $orientation ->
   *[portrait] Álló
    [landscape] Fekvő
}
print-margins = Margók (mm):
print-margin-side = { $side ->
    [top] { "F " }
    [right] { "J " }
    [bottom] { "A " }
   *[left] { "B " }
}
print-output = Kimenet
print-dpi-prefix = { "DPI: " }
print-sharpening = Élesítés
print-sharpening-value = { $preset ->
    [none] Nincs
    [print-glossy] Nyomat fényes
    [print-matte] Nyomat matt
   *[screen] Képernyő
}
print-sharpening-amount = Mennyiség
print-nothing-to-preview = Nincs mit előnézni.
print-page-of = { $current }. oldal a(z) { $total } összesből
print-guides = Segédvonalak
print-choose-printer-first = Először válasszon nyomtatót.
print-printer-gone = A nyomtató eltűnt. Válasszon másikat.
print-file-filter-pdf = PDF
print-preset-changed-label = { "* " }{ $name }
print-preset-update = Frissítés jelenlegi beállításokkal
print-preset-rename-menu = Átnevezés…
print-preset-changed-hint = A beállítások azóta megváltoztak. Kattintson a preset újbóli használatához.
print-preset-apply-hint = Kattintson a preset alkalmazásához

# Export module. Format and color space names, paths, and units are not translated.
export-format-dng = DNG (eredeti másolata)
export-format-unknown = Ismeretlen
export-overwrite-policy = { $policy ->
   *[ask] Kérdezés
    [rename] Átnevezés
    [skip] Kihagyás
    [overwrite] Felülírás
}
export-status-wait-finished = Várjon, amíg az aktuális exportálás befejeződik, vagy állítsa le
export-status-dropped = { $count ->
    [one] { $count } korábbi fénykép, fájl nélkül: már nem sorban
   *[other] { $count } korábbi fénykép, fájl nélkül: már nem sorban
}
export-status-preset-missing = A projekt "{ $name }" export presetje már nem létezik
# { $filename } is raw. { $copy-kind } is zero or nonzero and gates the raw
# { $copy } variant number. { $project-kind } is same or different.
export-status-queued = { $filename }{ $copy-kind ->
    [zero] { "" }
   *[nonzero] , { $copy }. másolat
} hozzáadva az exportálási sorhoz: { $count ->
    [one] { $count } fénykép
   *[other] { $count } fénykép
}{ $project-kind ->
    [same] { "" }
    [folder] . Az első fénykép projektje dönti el a mappát és a vízjelet
   *[different] . Az első fénykép projektje dönti el a vízjelet
}
export-status-queued-already = { $filename }{ $copy-kind ->
    [zero] { "" }
   *[nonzero] , { $copy }. másolat
} már az exportálási sorban van
export-status-left-over = { $count ->
    [one] { $count } fénykép maradt az utolsó exportálásból. Törölje a sort mások exportálásához
   *[other] { $count } fénykép maradt az utolsó exportálásból. Törölje a sort mások exportálásához
}
export-queue-header = { $count ->
    [one] { $count } fénykép sorban
   *[other] { $count } fénykép sorban
}
export-queue-clear = Törlés
export-queue-empty = Nincsenek sorban lévő fényképek. Válassza az Exportálás lehetőséget az Előhívásban vagy a Könyvtárban.
export-queue-remove-hint = Eltávolítás a sorból. A fénykép a könyvtárban marad
export-queue-photo-label-copy = { $filename }, { $number }. másolat
export-action-publish = Közzététel…
export-action-export-and-publish = Exportálás és közzététel…
export-action-publish-hint = Először a galériát és a látogatók jogait kéri
export-action-not-ready-hint = Először sorba állítson fényképeket és válassza ki, hová mentse őket
export-action-export = Exportálás
export-action-export-hint = A sorban lévő fényképek exportálása
export-camera-jpeg = Fényképezőgép JPEG RAW+JPEG párokhoz
export-camera-jpeg-publish-hint = A fényképezőgép által készített JPEG közzététele, módosításai nélkül
export-camera-jpeg-hint = A fényképezőgép által készített JPEG exportálása, módosításai nélkül, de az alábbi összes beállítással. Más fényképek szokás szerint exportálódnak.
export-camera-jpeg-disabled-hint = Az eredeti másolatai mindig a RAW fájlok
export-watermark = Vízjel
export-file = Fájl
export-format = Formátum
export-quality = Minőség
export-lossless = Veszteségmentes
export-lossless-hint = Minden pixelt úgy tart meg, ahogy van. A fájlok sokkal nagyobbak
export-bit-depth = Bitmélység
export-bit-depth-value = { $depth ->
    [bits-8] 8 bit
   *[bits-16] 16 bit
}
export-hdr-color-space-hint = Színter: Rec. 2020, 10 bit
export-hdr-jpeg-hint = A fájl a szokásos fényképet is tartalmazza, így mindenhol jól néz ki. HDR-rel rendelkező alkalmazások és képernyők a világosabb csúcsfényeket mutatják (Ultra HDR, ISO 21496-1).
export-hdr-avif-hint = A fájl csak a világosabb fényképet tartalmazza (HDR10). HDR nélküli alkalmazások túl sötétnek vagy túl világosnak mutathatják. A JPEG fájlok mindenhol jól néznek ki.
export-hdr = HDR: a fehérnél világosabb csúcsfények
export-hdr-disabled-hint = Először válasszon színteret a saját profilja helyett
export-color-space = Színter
export-profile = Profil…
export-profile-hint = ICC fájl használata RGB vagy CMYK esetén, például a nyomdai laboratóriumáé.
export-intent = Cél
export-intent-hint = Mi történjen a nem nyomtatható színekkel. A perceptuális az összes színt összenyomja helyet csinálva nekik, a relatív kolorimetrikus csak levágja őket. A táblázatok nélküli profilok mindig az utóbbit teszik.
export-status-cmyk-profile = Ez a profil CMYK-hoz való. JPEG és TIFF fájlokkal működik
error-export-profile = A profil nem használható: { $technical-details }
export-size = Méret
export-resize = Átméretezés
export-enlarge-hint = A választott méretnél kisebb fényképek új részleteket kapnak egy hálózattól ezen a számítógépen, akár a szélesség négyszereséig. Másodpercekig tart fényképenként grafikus kártyával, és percekig anélkül
export-enlarge-no-size = Válasszon méretet a fényképek nagyításához
export-sharpen-for = Élesítés erre
export-sharpen-preset = { $preset ->
    [off] Ki
    [screen] Képernyő
    [print-glossy] Nyomat fényes
   *[print-matte] Nyomat matt
}
export-amount = Mennyiség
export-metadata = Metaadatok
export-metadata-copy-hint = Az eredeti másolata megőrzi az összes metaadatát, beleértve az egyéni mezőket és a helyet. Az export metaadat választásai nem alkalmazódnak.
error-export-metadata-fields = Az egyéni metaadat mezők listázása nem sikerült: { $technical-details }
export-metadata-include = Bevonás
export-metadata-choice = { $choice ->
   *[all] Összes
    [none] Nincs
    [custom] Egyéni
}
export-metadata-camera = Fényképezőgép, expozíció és dátum
export-metadata-location = Hely (GPS)
export-metadata-description = Cím és felirat
export-metadata-comments = Megjegyzések
export-metadata-copyright = Szerzői jog és készítő
export-metadata-keywords = Kulcsszavak
export-metadata-rating = Értékelés és színcímke
export-metadata-edits = Lumenark módosítások
export-metadata-edits-hint = Mások láthatják, hogyan szerkesztette a fényképet
export-metadata-custom-fields = Egyéni metaadat mezők
export-metadata-no-custom-fields = Még nincsenek egyéni mezők. Hozzáadhatja őket a Beállítások Metaadatok oldalán.
export-metadata-select-all = Összes kiválasztása
export-metadata-select-none = Kijelölés törlése
export-watermark-copy-hint = Az eredeti másolatának nincs vízjele.
export-watermark-project-hint = Ezeknek a fényképeknek a projektjének saját vízjele van, amely helyette használatos.
export-save-to = Mentés ide
export-destination = { $destination ->
    [folder] Egy mappa
    [library-folders] Mappák, mint a Könyvtárban
   *[originals] Az eredetik mellé
}
export-destination-library-folders-hint = Minden fénykép egy olyan mappába kerül, mint a virtuálisa, a választott mappán belül. A több virtuális mappában lévő fényképek egyszer exportálódnak.
export-destination-originals-hint = Minden fénykép az eredetije mappájába kerül. Az ott lévő fájlok soha nem íródnak felül.
export-if-file-exists = Ha a fájl létezik
export-folder = Mappa
export-choose-folder = Választás…
export-no-folder-chosen = Nincs mappa kiválasztva
export-only-for-project = Csak ezekhez a fényképekhez, mert projektjüknek saját mappája van a lemezen.
# { $kind } is full, long-edge, width, height, or percent. { $pixels } and
# { $percent } are raw numbers; the unused one is 0.
export-resize-label = { $kind ->
    [full] Teljes felbontás
    [long-edge] Hosszú él { $pixels } px
    [width] Szélesség { $pixels } px
    [height] Magasság { $pixels } px
   *[percent] A méret { $percent }%-a
}
export-own-size-long-edge = Hosszú él…
export-own-size-width = Szélesség…
export-own-size-height = Magasság…
export-own-size-percent = Százalék…
export-resize-drag-hint-enlarged = Kattintson szám megadásához, vagy húzza. A kisebb fényképek MI-vel nagyítódnak
export-resize-drag-hint-not-enlarged = Kattintson szám megadásához, vagy húzza. A kisebb fényképek nem nagyítódnak

# Export run: photo states, progress, summaries, and errors. Paths and stored
# failure reasons are raw data and are not translated.
export-state-waiting = Várakozás
export-state-not-exported = Nem exportált
export-state-stopped-hint = Az exportálás leállítva
export-state-exporting = Exportálás…
export-state-exported = Exportálva
export-state-skipped-hint = A fájl létezik: { $path }
export-state-skipped = Kihagyva
export-state-failed = Sikertelen
export-status-exported-file = Exportálva: { $path }
export-status-skipped-file = Nem exportált, a fájl létezik: { $path }
# { $start } is stopped or finished. Each *-kind is zero or nonzero and gates
# its raw count argument.
export-status-summary = { $start ->
    [stopped] Exportálás leállítva
   *[finished] Exportálás befejezve
}: { $written } exportálva{ $skipped-kind ->
    [zero] { "" }
   *[nonzero] , { $skipped } kihagyva
}{ $failed-kind ->
    [zero] { "" }
   *[nonzero] , { $failed } sikertelen
}{ $remaining-kind ->
    [zero] { "" }
   *[nonzero] , { $remaining } nem exportált
}
export-progress-photos = { $done } / { $total }
export-progress-enlarging = { $done } / { $total }, nagyítás: { $percent }%
error-export-failed = Az exportálás nem sikerült: { $technical-details }
error-export-folder-missing = Az exportálás nem sikerült: a(z) { $path } mappa nem található. Csatlakoztassa a meghajtóját vagy válasszon másikat
export-status-exporting = { $count ->
    [one] { $count } fénykép exportálása…
   *[other] { $count } fénykép exportálása…
}
export-stopping = Leállítás…
export-stop = Exportálás leállítása
export-show = Megjelenítés
export-continue = Exportálás folytatása
export-continue-hint = A többi exportálása ugyanazokkal a beállításokkal és nevekkel
export-left-to-export = { $count ->
    [one] { $count } fénykép hátra exportálásra
   *[other] { $count } fénykép hátra exportálásra
}
error-export-queue-save = Az exportálási sor megőrzése nem sikerült: { $technical-details }
export-stopping-after-current = Leállítás az aktuális fénykép után…
export-cancel-hint = Leállítás az aktuális fénykép után, vagy nagyítás közben. A már exportált fájlok megmaradnak
export-retry-failed = { $count } sikertelen újra
export-retry-remaining = A hátralévő { $count } exportálása
export-retry-hint = Kihagyja a kész fényképeket. A fenti beállításokat használja

# Export presets. Preset names, watermark text, and folder paths are raw data.
export-preset-summary-camera-jpeg = RAW+JPEG párok JPEG-je
export-preset-summary-enlarges = A kisebb fényképek MI-vel nagyítódnak
export-preset-summary-watermark = Vízjel: { $text }
export-preset-summary-destination = { $destination ->
    [folder] Mentés ide: Egy mappa
    [library-folders] Mentés ide: Mappák, mint a Könyvtárban
   *[originals] Mentés ide: Az eredetik mellé
}
export-preset-summary-folder = Mappa: { $folder }
# Service-owned built-in Export presets use stable owner-side kinds. The raw
# persisted names and descriptions are not these display messages.
export-builtin-preset-name = { $preset ->
    [original] Eredeti
    [instagram] Instagram
    [web] Web
    [web-webp] Web (WebP)
    [print] Nyomtatás
    [print-jpeg] Nyomtatás (JPEG)
    [email] E-mail
   *[dng-archive] DNG (Archívum)
}
export-builtin-preset-description = { $preset ->
    [original] Teljes felbontás, minimális tömörítés
    [instagram] 1080px JPEG, közösségi médiához optimalizálva
    [web] 2048px JPEG webgalériákhoz
    [web-webp] 2048px WebP modern böngészőkhöz
    [print] Teljes felbontású 16 bites TIFF Adobe RGB-ben
    [print-jpeg] Teljes felbontású JPEG q95 Adobe RGB-ben
    [email] 1024px JPEG megosztáshoz
   *[dng-archive] Az eredeti RAW fájl másolása DNG-ként
}
export-presets-title = Presetek
export-my-presets = Saját presetek
export-no-presets = Még nincs. Válassza ki a beállításokat jobbra és mentse őket.
export-save-as-preset = Mentés presetként…
export-save-as-preset-hint = A jobb oldali beállítások mentése az újrahasznosításukhoz
status-export-preset-deleted = A(z) "{ $name }" export preset törölve
error-export-presets-save = A presetek mentése nem sikerült: { $technical-details }
status-export-preset-saved = A(z) "{ $name }" export preset mentve
export-preset-new-name = A(z) "{ $name }" új neve
export-preset-name-label = A preset neve
export-preset-destination-hover = { $destination ->
    [folder] Egy mappa
    [library-folders] Mappák, mint a Könyvtárban
   *[originals] Az eredetik mellé
}: { $folder }
export-preset-include-destination = Mentési hely bevonása
export-preset-name-taken = Másik presetnek van ez a neve
status-export-preset-renamed = Az export preset átnevezve erre: "{ $name }"
error-export-preset-rename = A preset átnevezése nem sikerült: { $technical-details }
export-preset-update = Frissítés jelenlegi beállításokkal
export-preset-rename-menu = Átnevezés…
export-preset-changed-label = { "* " }{ $name }
export-preset-changed-hint = A beállítások azóta megváltoztak. Kattintson a preset újbóli használatához.

# Galleries and publishing. Gallery names, Hub addresses, links, dates, and
# watermark text are raw data and are not translated.
gallery-link-end = { $end ->
    [week] 7 nap múlva
    [month] 30 nap múlva
    [three-months] 90 nap múlva
    [year] Egy év múlva
   *[date] Egy dátumon
}
gallery-visitors-may = A látogatók jogosultak
gallery-rights = { $rights ->
   *[view] Megtekintés
    [comment] Megjegyzés
    [comment-and-rate] Megjegyzés és értékelés
}
gallery-rights-view-hint = A fényképek megtekintése. Senki sem szerkesztheti őket.
gallery-rights-comment-hint = A fényképek megtekintése és megjegyzések írása. Senki sem szerkesztheti őket.
gallery-rights-comment-and-rate-hint = A fényképek megtekintése, megjegyzések írása, csillagok és színjelölések adása. Senki sem szerkesztheti őket.
gallery-bring-back = Visszahozás a Lumenarkba
gallery-bring-back-comments = Megjegyzések
gallery-bring-back-comments-disabled = A látogatók nem írhatnak megjegyzéseket
gallery-bring-back-ratings = Csillagok és színek
gallery-bring-back-ratings-disabled = A látogatók nem értékelhetnek
gallery-link-ends = A link vége
# The order of year, month, and day must stay.
gallery-date-hint = ÉÉÉÉ-HH-NN
gallery-date-invalid = Adjon meg egy jövőbeli napot, például 2027-01-31
gallery-publish-heading = { $count ->
    [one] { $count } fénykép közzététele
   *[other] { $count } fénykép közzététele
}
gallery-watermark-value = „{ $text }”
gallery-watermark-none = Nincs. A látogatók vízjel nélkül tölthetik le a képeket
gallery-publish = Közzététel
gallery-publish-disabled-hint = Először adjon meg nevet és a link végét
gallery-section = Galéria
gallery-new-gallery = Új galéria
gallery-name = Név
gallery-name-hint = A látogatók látják
gallery-send-with = Küldés a fényképekkel
gallery-send-with-hint = Minden más ezen a számítógépen marad. Ez később nem módosítható.
gallery-metadata-title = Cím
gallery-metadata-caption = Felirat
gallery-metadata-capture-time = Rögzítési idő
gallery-metadata-camera = Fényképezőgép és expozíció
gallery-metadata-copyright = Készítő és szerzői jog
gallery-metadata-copyright-hint = A képek belsejében. A galéria nem mutatja
gallery-metadata-location = Hely
gallery-metadata-location-hint = A látogatók láthatják, hol készültek a fényképek
# { $rights } is a stable key: view, comment, or comment-and-rate. { $end } is
# the raw formatted end date.
gallery-existing-terms = A látogatók jogosultak: { $rights ->
    [view] Megtekintés
    [comment] Megjegyzés
   *[comment-and-rate] Megjegyzés és értékelés
}. A link vége: { $end }.
gallery-existing-location-shown = Ez a galéria megjeleníti a fényképei helyét.
gallery-existing-location-not-shown = Ez a galéria nem jeleníti meg a fényképei helyét.
gallery-existing-photos-hint = A galériában már lévő fényképek új képüket kapják és megőrzik a megjegyzéseket. Címeik és más metaadataik úgy maradnak, ahogy közzé voltak téve.
gallery-estimate-now = Dolgozhat tovább, amíg a fényképek elküldésre kerülnek.
gallery-estimate-minutes = { $minutes ->
    [one] Körülbelül egy percig tart, ha a Hub a szokásos kéréskorláttal rendelkezik. Dolgozhat tovább, és bezárhatja a Lumenarkot. A következő indításkor folytatódik.
   *[other] Körülbelül { $minutes } percig tart, ha a Hub a szokásos kéréskorláttal rendelkezik. Dolgozhat tovább, és bezárhatja a Lumenarkot. A következő indításkor folytatódik.
}
gallery-export-to = Exportálás ide
gallery-export-to-choice = { $choice ->
   *[files] Fájlok
    [gallery] Galéria
    [both] Mindkettő
}
gallery-show-galleries = Galériák megjelenítése
gallery-pictures = Galéria képek
gallery-colors-hint = A színek sRGB-k. Eredetik soha nem kerülnek elküldésre egy galériába.
gallery-status-watermark-location = A vízjel az Exportálás modulban van jobbra
error-gallery-edits-save = A fényképek nem kerültek közzétételre, mert a módosítások nem menthetők: { $technical-details }
gallery-status-connect-hub = Először csatlakozzon egy Lumenark Hubhoz
error-gallery-publish = A fényképek nem kerültek közzétételre: { $technical-details }
status-gallery-added = { $count ->
    [one] { $count } fénykép
   *[other] { $count } fénykép
} hozzáadva a(z) „{ $name }” galériához

# Gallery window. Dates and server addresses are raw data.
gallery-state-publishing = { $count ->
    [one] Közzététel, { $count } fénykép hátra
   *[other] Közzététel, { $count } fénykép hátra
}
gallery-state-not-finished = Nincs befejezve
gallery-state-ended = A link befejezve
gallery-state-link-ended-on = A link ekkor ért véget: { $end }
gallery-state-link-works-until = A link eddig működik: { $end }
# { $photos } and { $feedback } are raw counts. { $rights } is a stable key:
# view, comment, or comment-and-rate. { $feedback-kind } is zero or nonzero.
gallery-row-summary = { $photos ->
    [one] { $photos } fénykép
   *[other] { $photos } fénykép
} · A látogatók jogosultak: { $rights ->
    [view] Megtekintés
    [comment] Megjegyzés
   *[comment-and-rate] Megjegyzés és értékelés
}{ $feedback-kind ->
    [zero] { "" }
   *[nonzero] { " · " }{ $feedback ->
        [one] Egy megjegyzés vagy értékelés
       *[other] { $feedback } megjegyzés és értékelés
    }
}
gallery-copy-link = Link másolása
gallery-open = Megnyitás
gallery-stop-publishing = Közzététel leállítása
gallery-continue = Folytatás
gallery-change-terms = Módosítás…
gallery-change-terms-hint = Mit tehetnek a látogatók, és mikor ér véget a link
gallery-change-terms-disabled-hint = Lehetővé válik, amint a link létezik
gallery-end-link = Link befejezése…
gallery-give-up = Feladás…
gallery-hide-photos = Fényképek elrejtése
gallery-photos = Fényképek
gallery-retry-failed = { $count } sikertelen újra
gallery-retry-hint = A jelenlegi módosításokat használja
gallery-take-out = Kivétel…
gallery-take-out-disabled-hint = Először állítsa le a közzétételt
gallery-status-ended = A galéria befejezve. A látogatók többé nem nyithatják meg
error-gallery-store-change = Egy galéria változásának tárolása nem sikerült: { $technical-details }
gallery-window-title = Galériák
gallery-no-galleries = Még nincsenek galériák.
gallery-no-galleries-hint = Válassza a „Galéria” lehetőséget az Exportálás modulban a fényképek közzétételéhez.
gallery-on-server = Itt: { $server }
gallery-other-computers = Más számítógépekből
gallery-other-computers-hint = Neveik, linkjeik és fényképeik csak ott ismertek.
gallery-share-dates = Létrehozva: { $created }, vége: { $ends }
gallery-question-end-title = Befejezi a(z) „{ $name }” galériát?
gallery-question-end-body = A látogatók többé nem nyithatják meg a galériát. Ez nem vonható vissza, de újra közzéteheti a fényképeket egy új linkkel.
gallery-question-end-accept = Befejezés
gallery-question-end-share-title = Befejezi ezt a linket?
gallery-question-end-share-body = A látogatók többé nem nyithatják meg a galériát. Ez nem vonható vissza.
gallery-question-end-share-accept = Link befejezése
gallery-question-take-out-title = Kiveszi ezt a fényképet a galériából?
gallery-question-take-out-body = A látogatók többé nem látják. A fénykép a könyvtárában marad.
gallery-question-take-out-accept = Kivétel
gallery-change-title = A galéria módosítása

# Publishing notices, progress, and errors. Gallery names and Hub reasons are
# raw data.
publishing-notice-published = A(z) „{ $name }” közzétéve
publishing-notice-not-finished = A(z) „{ $name }” nincs befejezve
error-galleries-read = A galériák olvasása nem sikerült: { $technical-details }
error-gallery-read = Egy galéria olvasása nem sikerült: { $technical-details }
error-publishing-failed = A közzététel nem sikerült: { $technical-details }
error-publishing-stop = A közzététel leállítása nem sikerült: { $technical-details }
error-publishing-pause-backup = A biztonsági mentés galériáinak szüneteltetése nem sikerült: { $technical-details }
publishing-stop-hint = Később folytathatja, a menü „Galériák” részében
publishing-progress = { $done } / { $total }
publishing-continues-in = Folytatódik { $seconds } mp múlva
publishing-publishing = Közzététel
publishing-hide-message = Üzenet elrejtése

# Shared shell controls and Settings child pages in this increment.
action-reset = Visszaállítás
action-export = Exportálás…
action-import = Importálás…
# { $name } is the freshly rendered section title, not a cached fragment.
section-reset-hint = A(z) { $name } változásainak visszavonása
settings-name-label = Név

# Appearance and theme settings. Theme names, paths, and file values are raw data.
theme-title = Téma
theme-save-as = Mentés másként…
theme-save-as-hint = A jelenlegi megjelenés mentése név alatt
# { $name } is the raw built-in or user theme name.
theme-reset-hint = Visszatérés ehhez: „{ $name }”
theme-update = Frissítés
# { $name } is the raw built-in or user theme name.
theme-update-hint = A jelenlegi megjelenés mentése ide: „{ $name }”
theme-rename = Átnevezés…
theme-delete-hint = A jelenlegi megjelenés megmarad
theme-export-hint = A jelenlegi megjelenés mentése fájlként egy másik számítógépre
theme-import-hint = Téma hozzáadása fájlból és használata
theme-name-hint = Név
theme-save-anyway = Mentés mindenképpen
theme-name-disabled-hint = Válasszon olyan nevet, amelyiknek még nincs témája
theme-faint-warning = ⚠ Néhány szöveg túl halvány a könnyű olvasáshoz. Lásd az alábbi listát.
# { $name } is the raw built-in or user theme name.
status-theme-saved = A(z) „{ $name }” téma mentve
# { $name } is the raw new theme name.
status-theme-renamed = A téma átnevezve erre: „{ $name }”
# { $name } is the raw deleted theme name.
status-theme-deleted = A(z) „{ $name }” téma törölve
error-themes-save = A témák mentése nem sikerült: { $technical-details }
# { $path } is the raw export destination.
status-theme-exported = Exportálva ide: { $path }
error-theme-export = A téma exportálása nem sikerült: { $technical-details }
error-theme-import = A téma importálása nem sikerült: { $technical-details }
# { $name } is the raw imported theme name.
status-theme-imported = A(z) „{ $name }” téma importálva
theme-file-filter = Témák
theme-accent-color = Kiemelő szín
theme-choose-color-hint = Válasszon bármilyen színt
theme-other-color = Másik
theme-around-photo = A fénykép körül
theme-around-photo-hint = Csak szürke, mert egy árnyalat megváltoztatná a színek látását
theme-spacing = Térköz
# { $density } is a stable select key, not display text.
theme-density = { $density ->
    [comfortable] Kényelmes
   *[compact] Kompakt
}
theme-text-size = Szövegméret
# { $size } is the raw base-10 percentage, without locale-specific grouping.
theme-text-size-value = { $size } %
# { $key } is the technical platform modifier token.
theme-text-size-shortcut = Vagy nyomja meg a(z) { $key } billentyűt +, − vagy 0-val
theme-legibility = Olvashatóság
# { $ratio } is pre-rounded by the app to preserve the legacy display exactly.
theme-contrast-ratio = { $ratio } : 1
theme-contrast-good = Jó
theme-contrast-too-faint = ⚠ Túl halvány
theme-contrast-minimum = A kontraszt legalább 4,5 : 1 legyen.
# { $accent } is a stable service descriptor key, not display text.
theme-accent-name = { $accent ->
    [orange] Narancs
    [yellow] Sárga
    [green] Zöld
    [teal] Türkiz
    [blue] Kék
    [violet] Viola
   *[pink] Rózsaszín
}
# { $gray } is a stable app descriptor key, not display text.
theme-gray-name = { $gray ->
    [black] Fekete
    [near-black] Majdnem fekete
    [dark-gray] Sötétszürke
    [middle-gray] Középszürke
    [light-gray] Világosszürke
   *[white] Fehér
}
# { $contrast } is a stable service descriptor key, not display text.
theme-contrast-name = { $contrast ->
    [text-on-panels] Szöveg a paneleken
    [secondary-text-on-panels] Másodlagos szöveg a paneleken
    [accent-on-panels] Kiemelő szín a paneleken
   *[text-on-accent] Szöveg a kiemelő színen
}

# Custom metadata fields and templates. Names, namespaces, and values are raw data.
custom-fields-description = Mezők olyan információkhoz, amelyeknek nincs más helyük, például ügyfélhez vagy munkaszámhoz. Töltse ki őket a fényképek mellett a Könyvtárban. Az XMP oldalfájlok és az összes metaadattal rendelkező exportálások részei is.
custom-fields-library-unavailable = A könyvtár nem érhető el.
custom-field-new-name-hint = Új mező neve
custom-field-delete-hint = Mező törlése
custom-field-delete-disabled-hint = Fényképek vagy sablonok használják ezt a mezőt, vagy használták valamikor. Csak átnevezheti.
custom-field-not-used = Nem használt
# { $source } is the raw field namespace.
custom-field-not-used-from-source = Nem használt, innen: { $source }
# { $count } is numeric and { $source } is the raw field namespace.
custom-field-used-from-source = { $count ->
    [one] { $count } fénykép
   *[other] { $count } fénykép
}, innen: { $source }
# { $id } is the raw stable custom-field identifier in a diagnostic.
error-custom-field-not-found = Egyéni mező nem található a katalógusban: { $id }
# { $id } is the raw stable custom-field identifier in a diagnostic.
error-custom-field-in-use = Az egyéni mezőt még értékek vagy sablonok használják: { $id }
# { $id } is the raw stable custom-template identifier in a diagnostic.
error-custom-template-not-found = Egyéni metaadat sablon nem található a katalógusban: { $id }
# { $name } is the raw conflicting custom-metadata name.
error-custom-metadata-name-exists = Az egyéni metaadat neve ({ $name }) már használatban van itt
# Raw inner diagnostic from the structured invalid-metadata variant.
error-custom-metadata-invalid = Érvénytelen egyéni metaadatok: { $technical-details }
# Compatibility for an unstructured error; the complete value is raw details.
error-custom-metadata-raw = { $technical-details }
custom-templates-description = Gyakran azonos szövegek, például egy ügyfélhez. Használjon sablont a fényképek mellett a Könyvtárban, vagy fényképek importálásakor. Soha nem ír felül értéket.
custom-templates-add-field-first = Először adjon hozzá egyéni mezőt.
custom-template-name-hint = X ügyfél
custom-template-value-hint = Nincs kitöltve
custom-template-save = Sablon mentése
custom-template-save-disabled-hint = Adjon meg nevet és szöveget legalább egy mezőhöz
custom-template-edit = Szerkesztés…
custom-template-edit-hint = Sablon módosítása. A fényképek megőrzik értékeiket
custom-template-delete-hint = Sablon törlése. A fényképek megőrzik értékeiket
custom-template-new = Új sablon…

# Collaboration name editing. The persisted fallback attribution stays raw.
collaboration-name-description = Az a megjelenítési név, amellyel az új megjegyzéseket aláírják. Módosítása nem változtatja meg a meglévő megjegyzéseket. A név helyi ehhez a felhasználóhoz és számítógéphez; a beállítás profilok és exportált profil fájlok nem tartalmazzák. Ha Lumenark Hubhoz csatlakozik, mások ott látják ezt a nevet.
collaboration-name-title = Név az új megjegyzésekhez
collaboration-save-name = Név mentése
collaboration-reset-os-name = Visszaállítás az OS nevére
collaboration-reset-os-name-hint = A számítógép felhasználói fiókjának nevének újbóli használata
status-collaboration-name-os = A név újra az OS fiók neve
status-collaboration-name-saved = Az együttműködési név mentve
collaboration-name-error-empty = Érvénytelen megjegyzés: a megjegyzés szerzője nem lehet üres
# { $max } is the raw Unicode-scalar limit from the core validation rule.
collaboration-name-error-too-long = Érvénytelen megjegyzés: a megjegyzés szerzője nem haladhatja meg a(z) { $max } karaktert
collaboration-name-error-control = Érvénytelen megjegyzés: a megjegyzés szerzője nem támogatott vezérlőkaraktert tartalmaz

# Shortcut settings. Action/category/context arguments are stable select keys.
# { $action } is a stable ShortcutAction key, never a translated label.
shortcut-action-name = { $action ->
    [undo] Visszavonás
    [redo] Újra
    [copy-adjustments] Beállítások másolása
    [paste-adjustments] Beállítások beillesztése
    [new-layer] Új réteg
    [group-layers] Rétegek csoportosítása
    [ungroup-layers] Rétegek csoportjának bontása
    [duplicate-layer] Réteg duplikálása
    [toggle-layer] Réteg megjelenítése vagy elrejtése
    [brush-size-down] Ecset méret csökkentése
    [brush-size-up] Ecset méret növelése
    [previous-photo] Előző fénykép
    [next-photo] Következő fénykép
    [show-before] Előtte megjelenítése
    [toggle-compare] Előtte és utána összehasonlítása
    [toggle-filmstrip] Filmszalag
    [toggle-mask-overlay] Maszk fedvény
    [toggle-focus-points] Fókuszpontok
    [show-camera-jpeg] Fényképezőgép JPEG
    [toggle-focus-mode] Fókusz mód
    [toggle-second-window] Második ablak
    [tool-cursor] Kurzor eszköz
    [tool-crop] Kivágás eszköz
    [tool-brush] Ecset eszköz
    [tool-dodge-burn] Világosítás és sötétítés
    [tool-repair] Javítás eszköz
    [tool-grey] Semleges szürke kiválasztása
    [show-grid] Rács
    [show-loupe] Nagyító
    [compare-photos] Két fénykép összehasonlítása
    [select-all] Összes fénykép kiválasztása
    [open-photo] Fénykép megnyitása
    [rating-0] Értékelés: nincs csillag
    [rating-1] Értékelés: 1 csillag
    [rating-2] Értékelés: 2 csillag
    [rating-3] Értékelés: 3 csillag
    [rating-4] Értékelés: 4 csillag
    [rating-5] Értékelés: 5 csillag
    [flag-pick] Jelző: kiválasztás
    [flag-reject] Jelző: elutasítás
    [flag-none] Jelző: nincs
    [label-red] Címke: piros
    [label-orange] Címke: narancs
    [label-yellow] Címke: sárga
    [label-green] Címke: zöld
    [label-blue] Címke: kék
    [label-purple] Címke: lila
    [label-magenta] Címke: magenta
    [capture] Fénykép készítése a fényképezőgéppel
    [delete] Törlés (réteg, javítás vagy fénykép)
    [cancel] Mégse vagy bezárás
    [import] Fényképek importálása
    [export] Fényképek exportálása
   *[settings] Beállítások
}
# { $category } is a stable ShortcutCategory key, never a translated label.
shortcut-category-name = { $category ->
    [general] Általános
    [library] Könyvtár
    [rating-flags-labels] Értékelés, jelzők és címkék
    [edit] Szerkesztés
    [tools] Eszközök
    [layers] Rétegek
   *[view] Nézet
}
# { $context } is a stable shortcut-context key.
shortcut-context = { $context ->
    [library] a Könyvtárban
    [develop] az Előhívásban
   *[everywhere] { "" }
}
shortcut-search = Keresés
shortcut-reset-all = Összes visszaállítása
shortcut-export-hint = A gyorsbillentyűk mentése fájlként egy másik számítógépre
shortcut-same-key-hint = Ugyanaz a billentyű különböző dolgokat tehet a Könyvtárban és az Előhívásban.
shortcut-nothing-found = Nem található semmi
shortcut-press-key = Nyomjon meg egy billentyűt…
shortcut-no-key = Nincs billentyű
shortcut-no-binding = Nincs
shortcut-choose-key-hint = Kattintson másik billentyű választásához
# { $names } is rendered on demand from neutral actions by complete list messages.
shortcut-conflict-also-used = Ezenkívül használva erre: { $names }
# { $binding } is a technical key token; { $names } is a freshly rendered list.
shortcut-conflict-description = A(z) { $binding } már használatban van erre: { $names }.
# { $names } is rendered on demand from neutral actions by complete list messages.
shortcut-conflict-take-hint = Akkor nincs billentyű erre: { $names }
# { $action } is the freshly rendered action label.
shortcut-conflict-take = Használat erre: „{ $action }”
shortcut-choose-another-key = Másik billentyű választása
# One quoted action name; { $name } is freshly rendered, not cached.
shortcut-list-one = „{ $name }”
# Two quoted action names; both values are freshly rendered, not cached.
shortcut-list-two = „{ $first }” és „{ $second }”
# A complete recursive list message; { $rest } is rendered on demand, not cached.
shortcut-list-many = „{ $first }” és { $rest }
shortcut-file-filter = Billentyűparancsok
# { $path } is the raw export destination.
status-shortcuts-exported = Exportálva ide: { $path }
error-shortcuts-export = A gyorsbillentyűk exportálása nem sikerült: { $technical-details }
status-shortcuts-imported = A gyorsbillentyűk importálva
error-shortcuts-import = A gyorsbillentyűk importálása nem sikerült: { $technical-details }

# Screen colors on the Settings Color page. Color-space names (sRGB, Display
# P3, Adobe RGB), ICC file names, physical screen names, and screen IDs are
# raw technical values and never translated. { $kind } is a stable app-side key.
settings-screen-colors-automatic = Automatikus
settings-screen-colors-hint = A képernyője által megjeleníthető színek
settings-screen-colors-profile-button = Profil…
settings-screen-colors-profile-hint = Kalibrált képernyő profiljának használata (ICC fájl)
settings-screen-colors-each-screen = Minden képernyőnek saját választása van. Másikhoz először mozgassa oda a Lumenark ablakát.
settings-screen-colors-note = { $kind ->
    [from-display-p3] A macOS minden képernyőjéhez konvertálja a színeket, így nincs mit választani. Display P3-ban kapja meg őket, amely több színt tartalmaz, mint az sRGB.
    [from-srgb-macos] A macOS minden képernyőjéhez konvertálja a színeket, így nincs mit választani.
    [from-srgb] Ennek a képernyőnek HDR vagy automatikus színkezelése be van kapcsolva, így a Windows konvertálja a színeket. Saját választása újra használatos, amikor mindkettő ki van kapcsolva.
    [own-choice] Ez a saját választása, bármi is van beállítva a rendszerben.
    [probably-from-srgb] Az asztala konvertálja a színeket a képernyőhöz és sRGB-t vár. Csak akkor válasszon mást, ha tudja, hogy az Öné nem ezt teszi.
    [no-profile] Nincs színprofil beállítva ehhez a képernyőhöz a rendszerben, így sRGB használatos.
    [unusable] A rendszerben beállított színprofil nem használható, így sRGB használatos.
   *[system-profile] A rendszerben ehhez a képernyőhöz beállított színprofil használatos.
}

# High dynamic range of a window. "HDR", "nits", "DisplayHDR 600", and version
# numbers are technical tokens. { $kind } is a stable app-side key; { $peak }
# is the raw base-10 brightness in nits; { $headroom } is pre-rounded by the
# app to preserve the legacy display exactly.
screens-hdr-button-name = HDR
screens-hdr-show-highlights = A fehérnél világosabb csúcsfények megjelenítése
screens-hdr-problem = { $kind ->
    [no-brighter] Ez a képernyő nem mutat semmi világosabbat a fehérnél.
    [off-windows] Ennek a képernyőnek nincs HDR-je, vagy ki van kapcsolva a Windows beállításaiban, a Rendszer > Kijelző alatt.
    [needs-wayland] Linuxon ez Wayland-del rendelkező asztalt igényel, például GNOME 48 vagy KDE Plasma 6.3 és újabb.
    [desktop-unsupported] Az asztala ezt nem támogatja. GNOME 48 vagy KDE Plasma 6.3 és újabb szükséges.
    [driver-too-old] A HDR ki van kapcsolva ehhez a képernyőhöz, vagy a grafikus kártya illesztőprogramja túl régi. Mesa 25.1 és újabb, vagy egy új NVIDIA szükséges.
   *[off-system] A HDR ki van kapcsolva a rendszer beállításaiban, a Kijelzők alatt, vagy a képernyőnek nincs.
}
screens-hdr-peak-label = A képernyő legvilágosabb csúcsfényei
screens-hdr-peak-unknown = Ismeretlen
screens-hdr-peak-nits = { $peak } nit
screens-hdr-peak-hint = Az asztala ezt nem mondja meg. A képernyő műszaki adataiban van, például 600 a DisplayHDR 600-hoz.
screens-hdr-headroom-note = A csúcsfények akár { $headroom }-szor olyan világosak, mint a fehér. A lágy próbák, miniatűrök és normál képernyőkhöz való fájlok nem rendelkeznek világosabb csúcsfényekkel.

# The color profile of a screen. { $technical-details } is the raw, untranslated
# diagnostic of the image or operating-system library.
error-screen-color-profile = A képernyő színprofilja nem használható: { $technical-details }

# The screen of the second window. Screen names, connectors, and pixel sizes
# are raw values; the app owns only their presentation. { $screen } is the raw
# label of a screen, { $name } and { $connector } its raw name and connector,
# and { $width }/{ $height } raw pixel counts without locale grouping.
screens-second-screen-desktop = Ahová az asztal teszi
screens-second-screen-missing = { $screen }, nincs csatlakoztatva
screens-second-screen-label = { $name } ({ $connector })
screens-second-screen-size = { $screen }, { $width } × { $height }
screens-second-screen-hint = Az ablak kitölti ezt a képernyőt megnyitáskor
status-second-screen-disconnected = A második ablak képernyője leválasztásra került

# The second window. The button label reuses library-second-window and the
# empty canvas reuses develop-no-photo-open. The product name in the titles is
# not translated; { $filename } is the raw file name of the open photo, and
# { $technical-details } a raw, untranslated diagnostic. The dash in the titles
# is an en dash with a space on each side, as before.
screens-second-window-button-hint = A fénykép megjelenítése egy másik képernyő ablakában
screens-second-window-title-photo = { $filename } – Lumenark
screens-second-window-title-no-photo = Második ablak – Lumenark
error-second-window-update = A második ablak frissítése nem sikerült: { $technical-details }
screens-second-window-full-screen-hint = Keret nélkül
screens-second-window-full-screen = Teljes képernyő
screens-second-window-leave-full-screen = Teljes képernyő elhagyása

# Pen pressure and the Settings Pen page. { $use } is a stable PressureUse
# key; the services crate keeps only its neutral English name, and the app
# maps the key to this message at its boundary. Device and tablet names stay
# raw.
pen-pressure-use = { $use ->
    [nothing] Semmi
    [size] Méret
    [strength] Erősség
   *[both] Méret és erősség
}
pen-pressure-use-hint = Mit változtat meg a toll erősebb nyomása. A kész vonások változatlanok maradnak.
pen-settings-brush-title = Ecset
pen-settings-pressure-changes = A nyomás változtatja
pen-settings-feel = Érzés
pen-settings-feel-soft = Lágy
pen-settings-feel-firm = Kemény
pen-settings-feel-hint = Mennyire erősen kell nyomni. Kattintson duplán a középre.
pen-settings-smallest-size = Legkisebb méret
pen-settings-smallest-size-hint = Az ecset mérete nagyon könnyű nyomással
pen-settings-smallest-size-disabled = A nyomás nem változtatja a méretet
pen-settings-smallest-strength = Legkisebb erősség
pen-settings-smallest-strength-hint = Az ecset erőssége nagyon könnyű nyomással
pen-settings-smallest-strength-disabled = A nyomás nem változtatja az erősséget
pen-settings-smooth-strokes = Vonások simítása
pen-settings-smooth-strokes-hint = Kiegyenlíti a remegő kezet. A vonal később követi a tollat.
pen-settings-try-title = A toll kipróbálása
pen-settings-second-window-title = Második ablak
pen-settings-touch-title = Érintés
pen-settings-fingers-move = Ujjak mozgatják és nagyítják a fényképet
pen-settings-fingers-move-hint = Különben festenek. A tenyér figyelmen kívül marad, amíg tollat használnak.
pen-settings-found-tablets-title = Talált táblák
pen-settings-tablet-keys-title = A tábla billentyűi és tárcsája

# The tablets and the current pen state. { $platform } is a stable key:
# windows, macos, or other. Device names are raw. { $capabilities } is a
# stable key of the reported capability set, in the fixed order pressure,
# tilt, eraser. { $button } is a stable PenButton key. The held-button
# messages are complete, so Rust never joins translated fragments; there are
# at most three buttons.
pen-no-tablets-help = { $platform ->
    [windows] Nem található tábla. A tollak egérként működnek Windowsen; a nyomás "Windows Ink"-et igényel a tábla illesztőprogramjában.
    [macos] Nem található tábla. macOS-en a Lumenark még nem tud tollakat olvasni; egérként működnek.
   *[other] Nem található tábla. Wayland-en az asztalnak támogatnia kell a tábla protokollt. X11-en a tollak egérként működnek. Ha az asztal nem mutat táblát a beállításaiban, az illesztőprogram egérként mutathatja be a tollat.
}
pen-device-capabilities = { $capabilities ->
    [none] nincs jelentett képesség
    [pressure] nyomás
    [tilt] dőlés
    [eraser] radír
    [pressure-tilt] nyomás, dőlés
    [pressure-eraser] nyomás, radír
    [tilt-eraser] dőlés, radír
   *[pressure-tilt-eraser] nyomás, dőlés, radír
}
pen-now-label = Toll most:
pen-now-away = távol
pen-now-tip = hegy
pen-now-eraser = radír
pen-button-name = { $button ->
    [tip] Hegy
    [lower] Alsó gomb
   *[upper] Felső gomb
}
pen-now-buttons-one = ({ $first })
pen-now-buttons-two = ({ $first }, { $second })
pen-now-buttons-three = ({ $first }, { $second }, { $third })

# The field to try the pen. { $percent } is pre-formatted in Rust to preserve
# the legacy display exactly, without locale grouping. { $platform } is a
# stable key: windows, macos, or other.
pen-trial-draw-here = Rajzoljon ide. Fénykép nem változik.
pen-trial-clear = Törlés
pen-trial-pressure = Nyomás: { $percent } %
pen-trial-no-pressure = Nem található nyomás
pen-no-pressure-help = { $platform ->
    [windows] Ez egér volt, vagy nyomás nélküli toll. Tollhoz kapcsolja be a "Windows Ink"-et a tábla illesztőprogramjának beállításaiban.
    [macos] macOS-en a Lumenark még nem tudja olvasni a tollak nyomását.
   *[other] Ez egér volt, vagy nyomás nélküli toll. A Lumenark Wayland-en olvassa a nyomást, X11-en még nem. Ha az asztal nem mutat táblát a beállításaiban, az illesztőprogram egérként mutathatja be a tollat.
}

# The tablet toolbar of the second window. { $tools } is a stable TabletTools
# key. The repair, undo, redo, and full-screen hints reuse
# develop-tool-repair-help, library-undo, library-redo, and
# screens-second-window-full-screen (same concept and exact English).
pen-tablet-tools = { $tools ->
    [with-pen] Amikor tollat használnak ott
    [always] Mindig
   *[never] Soha
}
pen-tablet-move-photo-hint = Fénykép mozgatása
pen-tablet-brush-hint = A réteg maszkjának festése
pen-tablet-erase-hint = Törlés a maszkból
pen-tablet-slider-size = Méret
pen-tablet-slider-strength = Erősség
pen-tablet-mask-hint = A kijelölt réteg maszkjának piros színezése

# The second-window settings on the Pen page. Screen names stay raw.
pen-second-window-description = Ugyanazt a fényképet mutatja, képernyővel rendelkező tábla vagy bármely más számára. Az asztalnak ki kell terjesztenie a főképernyőt, nem tükröznie.
pen-second-window-screen = Képernyő
pen-second-window-tools = Eszközök
pen-second-window-tools-hint = Ecset, radír és javítás a második ablakban
pen-second-window-side-label = Az eszközök oldala
pen-second-window-side-left = Bal
pen-second-window-side-right = Jobb
pen-second-window-open-with-app = Megnyitása az alkalmazással, ha a képernyő csatlakoztatva van
pen-second-window-open-with-app-disabled = Először válasszon képernyőt
pen-second-window-show-pen = A toll megjelenítése a főablakban is
pen-second-window-main-follows = A főablak a fénykép ugyanazon részét mutatja
pen-second-window-main-follows-hint = A második ablakban való nagyítás és mozgatás ugyanezt teszi a főablakban
pen-second-window-close = Második ablak bezárása
pen-second-window-open = Második ablak megnyitása

# The keys and dials of a tablet. Tablet names are raw and stay the
# serialization keys; only their display labels are app-owned. { $use } is a
# stable DialUse key. { $platform } is a stable key: linux or other. { $kind }
# is a stable DialKind key: dial, ring, or strip. { $number } is pre-formatted
# in Rust to preserve the legacy display exactly.
pen-dial-use = { $use ->
    [nothing] Semmi
    [brush-size] Ecset méret
    [brush-strength] Ecset erősség
    [zoom] Nagyítás
    [photos] Következő és előző fénykép
   *[history] Újra és visszavonás
}
pen-no-keys-help = { $platform ->
    [linux] Az asztal nem jelent billentyűket vagy tárcsát. Wayland-en ezt olyan táblákhoz teszi, amelyeket ismer, amíg nincs más használatuk a beállításaiban. Ha egy illesztőprogram billentyűparancsokat küld értük, válassza ezeket az illesztőprogramban, és keresse meg vagy módosítsa őket itt:
   *[other] Ezen a rendszeren a tábla illesztőprogramja billentyűparancsokat küld a billentyűihez és tárcsájához. Válassza ezeket az illesztőprogramban, és keresse meg vagy módosítsa őket itt:
}
pen-tablet-keys-shortcuts-button = Gyorsbillentyűk…
pen-tablet-keys-hint = Nyomjon meg egy billentyűt vagy forgassa a tárcsát a megtalálásához itt. Addig mást nem csinálnak.
pen-tablet-fallback-name = Tábla
pen-dial-kind-name = { $kind ->
    [dial] Tárcsa
    [ring] Gyűrű
   *[strip] Szalag
}
pen-dial-kind-name-numbered = { $kind ->
    [dial] { $number }. tárcsa
    [ring] { $number }. gyűrű
   *[strip] { $number }. szalag
}
pen-key-name = { $number }. billentyű
pen-key-action-nothing = Semmi

# AI capabilities and provider settings. Display keys are stable app-side
# values and are deliberately different from routing/serde keys. Product names,
# endpoints, model names, and provider origins remain raw values.
ai-capability-name = { $capability ->
    [denoise] Zajeltávolítás
    [sharpen] Élesítés
    [super-resolution] Szuperfelbontás
    [subject-masking] Téma maszkolás
    [sky-masking] Égbolt maszkolás
    [background-masking] Háttér maszkolás
    [auto-tagging] Automatikus címkézés
    [culling-assist] Válogatási asszisztens
    [content-aware-remove] Tartalomtudatos eltávolítás
    [natural-language-edit] Természetes nyelvi szerkesztés
   *[other] { $capability }
}
ai-feature-suggest-keywords = Kulcsszavak javaslása
ai-provider-choice = { $provider ->
    [ollama-local] Ollama-val
    [mistral-cloud] Mistral AI-jal ☁
    [claude-cloud] Anthropic Claude-nal ☁
    [openai-compatible] Másik szerverrel (OpenAI-kompatibilis) ☁
   *[other] { $provider }
}
ai-provider-off = Ki
ai-settings-empty-hint = A javasolt kulcsszavak a „Kulcsszavak javaslása” lehetőséggel adódnak hozzá a Könyvtárban.
ai-introduction-ollama = Az Ollama egy ingyenes alkalmazás, amely MI modelleket futtat a számítógépén. Telepítse az ollama.com-ról, majd egy modellt, amely lát fényképeket, például llava.
ai-introduction-mistral = Szüksége van egy fiókra a Mistral AI-nál, egy franciaországi cégnél, és egy API kulcsra a console.mistral.ai-ról. A Mistral AI felszámíthatja Önt fényképenként.
ai-introduction-anthropic = Szüksége van egy fiókra az Anthropic-nál, egy USA-beli cégnél, és egy API kulcsra a platform.claude.com-ról. Az Anthropic felszámítja Önt fényképenként. A claude-haiku-5-5 modell sokkal olcsóbb, mint az alapértelmezett.
ai-introduction-openai-compatible = OpenAI és sok más szolgáltató, valamint programok a saját számítógépéhez, mint az LM Studio. A legtöbb szolgáltató API kulcsot igényel és felszámítja Önt fényképenként.
ai-settings-address = Cím
ai-settings-model = Modell
ai-settings-endpoint-hint = Mint https://api.openai.com/v1
ai-settings-model-hint = Egy modell, amely lát fényképeket
ai-permission-local = A fényképek ezen a számítógépen maradnak.
ai-permission-remote = ☁ A fényképek elküldésre kerülnek ide: { $server }
ai-permission-explanation = Csak akkor, amikor kulcsszavakat kér, vagy egy alább engedélyezett asszisztens. Csökkentett másolatok hely és más metaadatok nélkül. A szolgáltató dönti el, meddig őrzi meg őket.
ai-permission-allow = Fényképek küldésének engedélyezése oda
ai-permission-assistants = Az asszisztensek is küldhetnek fényképeket oda
ai-permission-assistants-hint = Az Asszisztensek alatt csatlakoztatott asszisztensekhez. Ők választják a fényképeket, és a szolgáltató felszámíthatja Önt mindegyikért
ai-api-key-label = API kulcs
ai-api-key-temporary = ✔ Megőrizve, amíg bezárja a Lumenarkot
ai-api-key-keychain = ✔ A számítógép kulcstartójában
ai-api-key-remove = Kulcs eltávolítása
ai-api-key-save = Kulcs mentése
ai-check-connection = Kapcsolat ellenőrzése
ai-check-no-photo-hint = Nem küld fényképet
# Complete health presentation. App-owned health prose is selected by stable
# keys; raw fallback diagnostics, model names, statuses, and installed-model
# lists remain named raw values. The healthy branch owns the check and space.
ai-check-health = { $works-kind ->
    [healthy] { "✔ " }
   *[unavailable] { "" }
}{ $health-kind ->
    [ready] Kész a(z) { $model } modell használatára
    [reachable-unknown] A(z) { $provider } elérhető, de nem mondja meg, hogy van-e { $model } modellje
    [model-missing] A(z) { $provider } nem rendelkezik a(z) { $model } modellel
    [model-cannot-see] A(z) { $model } modell nem lát fényképeket
    [ollama-status] Az Ollama { $status } állapotot adott vissza
    [ollama-missing] Az Ollama nem rendelkezik a(z) { $model } modellel. Telepítse ezzel: ollama pull { $model }{"\u000A"}Telepített modellek: { $installed-kind ->
        [none] nincs
       *[present] { $installed }
    }
   *[raw] { $technical-details }
}
ai-choose-provider-first = Először válassza ki, hogyan javasoljon kulcsszavakat a beállításokban
ai-allow-photos-first = Először engedélyezze a fényképek küldését a szolgáltatóhoz a beállításokban
ai-no-catalog-open = Nincs megnyitott katalógus
# The problem is rendered from its own stable source on every rebuild.
ai-keywords-provider-error = Kulcsszavak nem javasolhatók: { $problem-kind ->
    [none] { "" }
   *[present] { $problem }
}
ai-key-remove-failed = Az API kulcs nem törölhető a kulcstartóból: { $kind ->
    [missing] Az API kulcs nincs ezen a számítógépen. Adja meg újra a beállításokban
    [locked] A számítógép kulcstartója zárolva van vagy nem érhető el
    [not-working] A számítógép kulcstartója nem működik
   *[raw] { $technical-details }
}
# Stable app-owned configuration and keychain failures.
ai-config-enter-address = Először adja meg a címet
ai-config-invalid-address = Ez nem cím
ai-config-invalid-endpoint = A(z) { $endpoint } nem cím
ai-config-enter-model = Adja meg egy fényképeket látó modell nevét
ai-config-invalid-model = Ez nem egy modell neve
ai-config-enter-api-key = Először adja meg API kulcsát
ai-config-insecure-api-key-address = A címnek https://-vel kell kezdődnie, mert mások különben olvashatnák az API kulcsot
ai-config-invalid-api-key-characters = Az API kulcs érvénytelen karaktereket tartalmaz
ai-config-provider-not-set-up = A(z) { $provider } szolgáltató nincs beállítva
ai-keychain-missing = Az API kulcs nincs ezen a számítógépen. Adja meg újra a beállításokban
ai-keychain-locked = A számítógép kulcstartója zárolva van vagy nem érhető el
ai-keychain-not-working = A számítógép kulcstartója nem működik
ai-keychain-raw = { $technical-details }
ai-error-no-photo = Nincs fénykép
# Complete hosted/Ollama operation errors. App-owned wrappers are selected by
# stable operation keys. Provider/reqwest payloads stay raw technical details;
# optional-detail punctuation and all other wording belong to this message.
ai-operation-error = { $kind ->
    [timeout] A(z) { $server } nem válaszolt időben
    [unreachable] A(z) { $server } nem érhető el. Ellenőrizze a címet és az internetkapcsolatot
    [too-much-data] A(z) { $server } túl sok adatot küldött
    [no-usable-answer] A(z) { $provider } nem küldött használható választ
    [declined] A(z) { $provider } elutasította ezt a fényképet
    [key-required] A(z) { $provider } API kulcsot igényel. Adja meg a beállításokban
    [key-rejected] A(z) { $provider } nem fogadja el az API kulcsot. Ellenőrizze a beállításokban
    [no-credit] A(z) { $provider } fiókjának nincs egyenlege{ $detail-kind ->
        [none] { "" }
       *[present] { ": " }{ $technical-details }
    }
    [not-allowed] A(z) { $provider } ezt nem engedélyezi az API kulcsával{ $detail-kind ->
        [none] { "" }
       *[present] { ": " }{ $technical-details }
    }
    [model-or-address-wrong] A(z) { $provider } nem rendelkezik a(z) { $model } modellel, vagy a cím hibás{ $detail-kind ->
        [none] { "" }
       *[present] { ": " }{ $technical-details }
    }
    [too-many-requests] A(z) { $provider } túl sok kérést kapott, vagy az egyenlege elfogyott{ $detail-kind ->
        [none] { "" }
       *[present] { ": " }{ $technical-details }
    }
    [moved] A(z) { $provider } elköltözött. Adja meg az új címét a beállításokban
    [server-problem] A(z) { $provider } jelenleg problémával küzd ({ $status }){ $detail-kind ->
        [none] { "" }
       *[present] { ": " }{ $technical-details }
    }
    [rejected-photo] A(z) { $provider } elutasította a fényképet ({ $status }){ $detail-kind ->
        [none] { "" }
       *[present] { ": " }{ $technical-details }
    }
    [ollama-health-unreachable] Az Ollama nem érhető el itt: { $endpoint }. Telepítse az ollama.com-ról és indítsa el
    [ollama-health-invalid-response] Érvénytelen válasz az Ollama-tól: { $technical-details }
    [ollama-generate-unreachable] Az Ollama elérése nem sikerült itt: { $endpoint }: { $technical-details }. Fut az `ollama serve`?
    [ollama-model-missing] Ollama hiba: { $status }: { $technical-details }
    [ollama-provider-status] Ollama hiba: { $status }: { $technical-details }
    [ollama-invalid-json] Érvénytelen JSON az Ollama-tól: { $technical-details }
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
ai-error-unsupported-capability = a(z) '{ $provider }' szolgáltató nem támogatja a(z) { $capability ->
    [denoise] Zajeltávolítás
    [sharpen] Élesítés
    [super-resolution] Szuperfelbontás
    [subject-masking] Téma maszkolás
    [sky-masking] Égbolt maszkolás
    [background-masking] Háttér maszkolás
    [auto-tagging] Automatikus címkézés
    [culling-assist] Válogatási asszisztens
    [content-aware-remove] Tartalomtudatos eltávolítás
    [natural-language-edit] Természetes nyelvi szerkesztés
   *[other] { $capability }
} képességet
ai-error-no-keywords = A válasz nem tartalmaz kulcsszavakat
ai-error-cancelled = művelet megszakítva
ai-error-no-provider = nincs szolgáltató hozzárendelve a(z) { $capability ->
    [denoise] Zajeltávolítás
    [sharpen] Élesítés
    [super-resolution] Szuperfelbontás
    [subject-masking] Téma maszkolás
    [sky-masking] Égbolt maszkolás
    [background-masking] Háttér maszkolás
    [auto-tagging] Automatikus címkézés
    [culling-assist] Válogatási asszisztens
    [content-aware-remove] Tartalomtudatos eltávolítás
    [natural-language-edit] Természetes nyelvi szerkesztés
   *[other] { $capability }
} képességhez

# AI auto-tagging. The summary is one complete message: Rust supplies stable
# presence keys and numeric operands, never translated fragments or punctuation.
ai-keyword-wait = Várjon a többi fényképre, vagy állítsa le a kulcsszavak keresését
ai-keyword-start = Kulcsszavak keresése ennyi fényképhez: { $count ->
    [one] { $count } fénykép
   *[other] { $count } fénykép
} ezzel: { $provider }…
ai-tag-summary = { $tagged-kind ->
    [zero] Nem adódtak hozzá kulcsszavak
   *[nonzero] Kulcsszavak hozzáadva ennyi fényképhez: { $tagged ->
        [one] { $tagged } fénykép
       *[other] { $tagged } fénykép
    }
}{ $stopped-kind ->
    [stopped] , és leállt, mielőtt az összes { $total } kész lett volna
   *[running] { "" }
}{ $problem-kind ->
    [none] { "" }
   *[present] . { $failed ->
        [one] { $failed } fénykép
       *[other] { $failed } fénykép
    } sikertelen: { $problem }
}
ai-keyword-progress-hint = Kulcsszavak keresése ezzel: { $provider }
ai-keyword-progress-count = { $done } / { $total }
ai-keyword-cloud-provider = ☁ { $provider }
ai-keyword-cloud-hint = A fényképek elküldésre kerülnek ide: { $server }

# The assistant audit-log window. Known tool and outcome keys are app-owned;
# unknown tool names and detail payloads stay raw MCP/audit contract data.
assistant-log-window-title = Asszisztensek módosításai
assistant-log-description = Mit tettek az asszisztensek ebben a könyvtárban, a legújabbal kezdve. Egy fénykép módosításai visszavonhatók az Előhívásban.
assistant-log-read-error = A módosítások olvasása nem sikerült: { $technical-details }
assistant-log-empty = Az asszisztensek még nem módosítottak semmit
assistant-log-only-last = Csak az utolsó { $count } látható.
assistant-log-title = { $tool ->
    [rating] Értékelés
    [color-label] Színcímke
    [flag] Jelző
    [keywords] Kulcsszavak
    [new-folder] Új mappa
    [custom-fields] Egyéni mezők
    [preset] Preset
    [new-layer] Új réteg
    [layer] Réteg
    [import-started] Importálás elindítva
    [import-stopped] Importálás leállítva
    [import-ended] Importálás befejezve
    [asked-for-keywords] Kulcsszavakat kért
    [ai-keywords] MI kulcsszavak
    [ai-denoise] MI zajeltávolítás
    [server-settings] A szerver beállításai
   *[other] { $tool }
}
assistant-log-title-value = { $tool ->
    [rating] Értékelés: { $value }
    [color-label] Színcímke: { $value }
    [flag] Jelző: { $value }
    [keywords] Kulcsszavak: { $value }
    [new-folder] Új mappa: { $value }
    [preset] Preset: { $value }
    [new-layer] Új réteg: { $value }
    [layer] Réteg: { $value }
    [import-started] Importálás elindítva: { $value }
    [import-ended] Importálás befejezve: { $value }
    [asked-for-keywords] Kulcsszavakat kért: { $value }
    [ai-keywords] MI kulcsszavak: { $value }
    [ai-denoise] MI zajeltávolítás: { $value }
   *[other] { $tool }: { $value }
}
assistant-log-outcome = { $outcome ->
    [started] Még nincs befejezve
    [partial] Csak egy része működött
    [error] Sikertelen
    [rejected] Elutasítva, semmi sem változott
    [unknown] Megszakítva, lehet, hogy módosított valamit
   *[other] { $outcome }
}
assistant-log-photos-more = { $count ->
    [one] { $count } fénykép vagy több
   *[other] { $count } fénykép vagy több
}
assistant-log-show = Megjelenítés
assistant-log-show-hint = Ezeknek a fényképeknek a kiválasztása a Könyvtárban
assistant-log-disabled-import = Először fejezze be az importálást vagy az összehasonlítást
assistant-log-disabled-missing = A könyvtár többé nem tartalmazza ezeket a fényképeket
assistant-log-no-photos = Nincsenek fényképek
assistant-log-details = { $tool}{ "\u000A" }{ $detail }

# Lumenark Hub settings, connection, setup, and recovery. Raw server addresses,
# versions, computer names, dates, codes, and unstructured diagnostics stay raw
# named values. Stable select keys are app-side values, never English text.
hub-settings-title = Lumenark Hub
hub-settings-description = Egy szerver, amelyet Ön vagy egy ismerőse futtat, galériákhoz és megosztott projektekhez. A Lumenark nélküle is teljesen működik.
hub-settings-toggle = Lumenark Hub használata
hub-status-waiting = Várakozás a Hubra…
hub-field-server = Szerver
hub-field-port = Port
hub-address-https-hint = A Lumenark HTTPS-sel csatlakozik. Hagyja üresen a portot, ha nem ismeri.
hub-button-connect = Csatlakozás
hub-setup-found = ✔ { $version } Hub található. Hogyan szeretne csatlakoztatni ezt a számítógépet?
hub-setup-kind-first = A Hub új
hub-setup-kind-add = Van másik számítógépem
hub-setup-kind-join = Meghívtak
hub-setup-kind-recover = Elvesztettem a számítógépeimet
hub-setup-desc-first = Ez lesz a Hub első számítógépe. Kap egy helyreállítási kódot, amelyet biztonságos helyen kell tartania.
hub-setup-desc-add = Nyissa meg ezt az oldalt egy már csatlakoztatott számítógépen, válassza a „Számítógép hozzáadása” lehetőséget, és adja meg a kódot itt. Ez a számítógép ezután megkapja az összes jogát.
hub-setup-desc-join = Adja meg a kódot, amelyet valaki adott Önnek a projektjéhez. A kódok egyszer működnek, és 15 percig.
hub-setup-desc-recover = Adja meg helyreállítási kódját. Minden más számítógépe elveszíti hozzáférését. A kód csak egyszer működik, és újat kap.
hub-field-recovery-code = Helyreállítási kód
hub-field-code = Kód
hub-field-computer-name = Ennek a számítógépnek a neve
hub-field-your-name = Az Ön neve
hub-field-your-name-hint = Mások látják
hub-button-set-up = Hub beállítása
hub-button-connect-computer = Számítógép csatlakoztatása
hub-button-join-project = Csatlakozás a projekthez
hub-button-recover = Hozzáférés helyreállítása
hub-connected-server = Szerver: { $server }
hub-button-change-server = Módosítás…
hub-status-connected = ✔ Csatlakoztatva, { $version } verzió
hub-guest-description = Ez a Hub valaki másé. Részt vehet projektjeiben, de nem oszthatja meg sajátjait és nem tehet közzé galériákat.
hub-computers-guest = Számítógépei hozzáféréssel:
hub-computers-owner = Számítógépek hozzáféréssel:
hub-computer-since = { $date } óta
hub-computer-this = Ez a számítógép
hub-warning-lost-code = Nincs működő helyreállítási kódja, mert a Hub válasza vele elveszett. Hozzon létre újat, hogy ne veszítse el hozzáférését.
hub-button-add-computer = Számítógép hozzáadása
hub-button-add-computer-hint = Másik személyhez osszon meg projektet és hívja meg ott
hub-button-new-recovery-code = Új helyreállítási kód…
hub-button-new-recovery-code-hint = Ha nem találja a sajátját, vagy valaki más látta
hub-button-disconnect = Számítógép leválasztása
hub-button-disconnect-local = Leválasztás a Hub értesítése nélkül
hub-button-disconnect-local-hint = Törli a kulcsot erről a számítógépről. A Hub továbbra is listázza a számítógépet, amíg egy másikon el nem távolítja
hub-pairing-code-label = Adja meg ezt a kódot a másik számítógépen:
hub-pairing-code-expiry = Egyszer működik, és még { $minutes } percig.
hub-pairing-code-warning = Csak saját számítógépeihez: akié ez a kód, megkapja az összes jogát.
hub-question-remove-title = Eltávolítja a(z) „{ $name }” számítógépet?
hub-question-remove-text = Azonnal elveszíti hozzáférését a Hubhoz. Fényképei és módosításai rajta maradnak.
hub-question-disconnect-title = Leválasztja ezt a számítógépet?
# The only-kind select owns the conditional sentence and its leading space.
hub-question-disconnect-text = Ez a számítógép elveszíti hozzáférését a Hubhoz. Fényképei és módosításai itt maradnak.{ $only-kind ->
    [only] { " " }Ez az egyetlen számítógép hozzáféréssel, így csak a helyreállítási kóddal szerezheti vissza.
   *[other] { "" }
}
hub-question-change-server-title = Módosítja a szervert?
hub-question-change-server-text = Másik szerver saját beállítást igényel, és a megosztott projektek leállnak a szinkronizálással. Ez a számítógép megőrzi hozzáférését a jelenlegihez. Ha ezt nem szeretné, először válassza le.
hub-question-new-recovery-code-title = Új helyreállítási kódot hoz létre?
hub-question-new-recovery-code-text = A jelenlegi azonnal leáll a működéssel. Minden számítógép megőrzi hozzáférését.
hub-button-disconnect-confirm = Leválasztás
hub-button-create-confirm = Létrehozás
hub-recovery-code-title = Mentse helyreállítási kódját
hub-recovery-code-description = Ha valaha elveszíti az összes számítógépét, ez a kód az egyetlen visszaút a Hubjához. A korábbiak többé nem működnek. Többé nem jelenik meg, és a Lumenark nem tárolja.
hub-recovery-code-saved-toggle = Biztonságos helyen mentettem a kódot
hub-button-done = Kész
hub-status-disconnected = Ez a számítógép le van választva a Hubról
hub-status-disconnected-removal = Leválasztva. Távolítsa el ezt a számítógépet a listáról egy másikon is
hub-status-connected-success = Ez a számítógép csatlakoztatva van a Hubhoz
# Problem wrappers. The inner problem is rendered fresh from its own stable
# source on every display, never cached as a prelocalized fragment.
hub-problem-uncertain-setup = { $problem }. Lehet, hogy mégis működött, így próbálja újra
hub-problem-name-not-saved = A Hub nem kapta meg a nevét. Mentse újra. { $problem }
hub-problem-key-refused-access-lost = A Hub többé nem fogadja el ennek a számítógépnek a kulcsát. Csatlakoztassa újra. Fényképei és módosításai még itt vannak

# Structured HubError variants mapped at the app boundary. String payloads are
# classified by their production origin, never by matching English display
# text. Raw payloads stay technical details.
# kind is a stable AddressProblem key; server and host are raw values.
hub-error-address = { $kind ->
    [empty] Adja meg a szerver címét
    [invalid] A(z) „{ $server }” nem szerver címe
    [has-credentials] A cím nem tartalmazhat felhasználónevet vagy jelszót
    [has-extra] Csak a szervert adja meg, mint { $host }, az utána jövő nélkül
    [needs-https] A Lumenark csak HTTPS-sel csatlakozik, mert mások a hálózaton különben olvashatnák a kulcsot. A Hubnak tanúsítványra van szüksége
    [invalid-port] A port 1 és 65535 között kell legyen
   *[other] { $kind }
}
# kind is a stable ConnectionProblem key; server is the raw origin.
hub-error-connection = { $kind ->
    [disconnected] A(z) { $server } befejezte a kapcsolatot
    [certificate] Ez a számítógép nem bízik a(z) { $server } tanúsítványában. Telepítse a tanúsítványt az operációs rendszerbe, vagy ellenőrizze a címet
    [timeout] A(z) { $server } nem válaszolt időben
    [unreachable] A(z) { $server } nem érhető el. Ellenőrizze a címet és a kapcsolatot
   *[raw] { $technical-details }
}
hub-error-not-a-hub = Nincs Lumenark Hub itt: { $server }. Ellenőrizze a címet és a portot
hub-error-hub-is-newer = Ez a Hub túl új a Lumenark ezen verziójához. Frissítse a Lumenarkot (Hub: { $version })
hub-error-hub-is-older = Ez a Hub túl régi a Lumenark ezen verziójához. Frissítse a Hubot (Hub: { $version })
hub-error-key-refused = A Hub többé nem fogadja el ennek a számítógépnek a kulcsát. Csatlakoztassa újra
hub-error-already-set-up = Ez a Hub már be van állítva. Adja hozzá ezt a számítógépet egy csatlakoztatott kóddal
hub-error-invalid-code = A kód hibás, használt vagy lejárt. Kérjen újat
hub-error-not-allowed = Nincs engedélye ehhez. Kérje a Hub tulajdonosát
hub-error-needs-https = A Hub nem fogad HTTPS nélküli kapcsolatokat
hub-error-busy = A Hub túl sok kérést kapott. Próbálja újra { $seconds } másodperc múlva
hub-error-not-found = A Hub többé nem rendelkezik ezzel
hub-error-access-ended = Többé nincs hozzáférése ehhez a projekthez
hub-error-not-ready = A fájl még nincs a Hubban
hub-error-too-large = A Hub nem fogad ekkora fájlokat
hub-error-refused = A Hub nem tudta megtenni: { $technical-details }
hub-error-hub = A Hubnak problémája van: { $technical-details }
hub-error-local = { $technical-details }

# App-owned Plugin window and effect chrome. Plugin manifest and parameter
# values are raw named arguments, never text for the catalog to translate.
plugin-settings-hint = A bővítmények effekteket adnak hozzá, amelyeket rétegekként használ. Nem olvashatják fájljait és nem használhatják a hálózatot.
plugin-install = Telepítés…
plugin-install-hint = Válasszon .wasm fájlt
plugin-none-installed = Nincsenek telepített bővítmények.
# name is the raw file name; technical-details is the raw file diagnostic.
plugin-file-problem = { $name }: { $technical-details }
# name is the raw manifest name supplied by the plugin.
plugin-status-installed = A(z) „{ $name }” bővítmény telepítve
plugin-status-updated = A(z) „{ $name }” bővítmény frissítve
plugin-effect-menu = Effektek
plugin-effect-menu-empty = Az effektek bővítményekből származnak
# technical-details is the raw effect diagnostic, not a translated fragment.
plugin-effect-warning = Ez az effekt nem működik: { $technical-details }. A fénykép nélküle jelenik meg. A fénykép exportálásához rejtse el ezt a réteget.
# name and id are the raw saved effect name and plugin ID.
plugin-effect-missing = { $name } ({ $id })
plugin-error-change-effect = Az effekt módosítása nem sikerült: { $technical-details }
plugin-enabled-hint = Használhatja-e a bővítményt
plugin-remove-confirmation = Az ezzel az effekttel rendelkező fényképek ezután nélküle jelennek meg. Csak akkor exportálhatók, ha a réteg el van rejtve.
plugin-remove-confirm = Bővítmény eltávolítása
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
plugin-file-filter = Bővítmények
# The raw parameter name passes through unchanged; the slider owns the hint.
plugin-parameter-name = { $name }
# Unstructured app, OS, and task diagnostics remain verbatim technical details.
plugin-error-raw = { $technical-details }
# Structured PluginError kinds. The English text includes the legacy
# ServiceError::Plugin wrapper; payloads remain raw technical details.
plugin-error-not-a-plugin = A bővítmény nem használható: ez nem Lumenark bővítmény
plugin-error-manifest = A bővítmény nem használható: a bővítmény leírása hibás: { $technical-details }
plugin-error-too-new = A bővítmény nem használható: a bővítmény a Lumenark egy újabb verzióját igényli
plugin-error-access = A bővítmény nem használható: a bővítmény hozzáférést szeretne valamihez, amit a Lumenark nem engedélyez: { $technical-details }
plugin-error-incomplete = A bővítmény nem használható: a bővítmény hiányos: { $technical-details }
plugin-error-damaged = A bővítmény nem használható: a bővítmény sérült: { $technical-details }
plugin-error-too-slow = A bővítmény nem használható: a bővítmény túl sokáig tartott
plugin-error-stopped = A bővítmény nem használható: a bővítmény hibával állt le: { $technical-details }
