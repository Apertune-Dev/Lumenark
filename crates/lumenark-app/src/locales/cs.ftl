# lumenark: tag = cs
# lumenark: autonym = Čeština
# lumenark: script = Latn
# lumenark: direction = ltr
# lumenark: origin = ai-assisted
# lumenark: review = unreviewed
# lumenark: technical = validated

# The main window title. The product name is not translated.
main-window-title = Lumenark

# The main window title of a development build, which uses its own catalog and
# settings. The suffix tells development builds apart.
main-window-title-development = Lumenark (vývojová verze)

# The title of the app-owned startup error dialog. Native buttons and window
# chrome follow the operating system, not this catalog.
startup-error-title = Lumenark

# The message wrapper of the app-owned startup error dialog.
# { $technical-details } is the raw, untranslated diagnostic of the operating
# system or a library. It is identified as technical details and is never
# claimed as translated.
startup-error-description = Lumenark se musel zavřít: { $technical-details }

# Application shell and status foundation. Product names, credit names,
# license identifiers, URLs, paths, and raw diagnostics are not translated.
status-ready = Připraveno
# { $technical-details } is why the graphics card cannot be used.
status-uses-cpu = Používá se pomalejší vykreslování procesorem ({ $technical-details })
status-without-effect = Efekt „{ $name }“ nelze použít: { $technical-details }
error-folder-open = Nepodařilo se otevřít složku: { $technical-details }
status-with-technical-details = { $status } — { $technical-details }
app-version = Verze { $version }
settings-label = Nastavení
shortcut-hint = { $action } ({ $shortcut })
menu-settings = Nastavení…
menu-plugins = Zásuvné moduly…
menu-galleries = Galerie…
menu-shared-projects = Sdílené projekty…
menu-import-history = Historie importu…
menu-assistant-changes = Změny asistentů…
menu-catalog-backup = Záloha katalogu…
menu-about = O aplikaci…
menu-exit = Ukončit
menu-tooltip = Nabídka
module-library = Knihovna
module-develop = Vyvolání
module-export = Export
module-print = Tisk
module-export-hint-library = Nejprve vyberte fotky k exportu
module-export-hint-photo = Nejprve otevřete fotku
about-title = O aplikaci Lumenark
about-credits = Poděkování
about-license = Licence:
about-home-page = Domovská stránka
device-lost-saved = Grafická karta přestala reagovat a Lumenark se musí zavřít. Vaše úpravy jsou uložené. Spusťte Lumenark znovu.
device-lost-unsaved = Grafická karta přestala reagovat a Lumenark se musí zavřít. Vaše poslední úpravy se nepodařilo uložit. Spusťte Lumenark znovu.
exit-save-error = Vaše poslední úpravy se nepodařilo uložit: { $technical-details }
status-photo-count = { $count ->
    [one] { $count } fotka
    [few] { $count } fotky
   *[other] { $count } fotek
}
status-video-opened = Video je otevřené ve výchozím přehrávači
error-video-play = Nepodařilo se přehrát video: { $technical-details }
error-thumbnail-create = Nepodařilo se vytvořit náhled: { $technical-details }
error-catalog-read = Nepodařilo se přečíst katalog: { $technical-details }
status-other-edits = Další úpravy této fotky od { $author } jsou v historii
status-other-edits-assistant = Další úpravy této fotky od asistenta jsou v historii
status-edits-saved-again = Úpravy jsou opět uložené
error-edits-save-retry = Nepodařilo se uložit úpravy, opakuje se pokus: { $technical-details }
status-shared-photo-read-only = Tuto fotku ze sdíleného projektu nesmíte upravovat. Vytvořte virtuální kopii, kterou můžete upravit
error-edits-read = Nepodařilo se přečíst úpravy: { $technical-details }
error-soft-proof = Soft proof je vypnutý: { $technical-details }

# A damaged library. Paths and raw diagnostics are values.
recovery-checking = Kontrola knihovny…
recovery-repairing = Oprava knihovny. Může to trvat několik minut…
recovery-replacing = Otevírání knihovny…
# { $kind } is a stable structured-kind key from BackupErrorInfo. The raw
# branch is an unstructured diagnostic and remains verbatim technical details.
# Every branch keeps the legacy "Details: " wrapper byte-identical.
recovery-reason = { $kind ->
    [restore-from-itself] Details: Tento soubor je sám katalog. Vyberte zálohu
    [backup-missing] Details: Záloha zmizela: { $path }
    [damaged-copy] Details: Kopie se liší od původního souboru
    [catalog-unsupported-version] Details: Verze schématu katalogu { $found } je novější než podporovaná verze { $supported }
    [catalog-not-found] Details: Katalog nebyl na cestě nalezen: { $path }
    [catalog-in-use] Details: Katalog se právě používá
    [catalog-damaged] Details: Katalog je poškozený: { $technical-details }
   *[raw] Details: { $technical-details }
}
recovery-damaged-title = Vaše knihovna je poškozená
recovery-damaged-text = Část souboru s vaší knihovnou a úpravami nelze přečíst. Vaše fotky nejsou postižené. Lumenark se může pokusit soubor opravit a poškozený soubor si ponechá.
recovery-damaged-open = Můžete pokračovat i bez opravy, ale fotky mohou chybět, poškození se může zhoršit a to, co teď změníte, se může ztratit.
recovery-wait = Než knihovnu opravíte, počkejte, až skončí importy, exporty a další úlohy.
recovery-repair = Pokusit se o opravu
recovery-show-backups = Zobrazit zálohy…
recovery-not-now = Teď ne
recovery-close = Zavřít Lumenark
recovery-try-again = Zkusit znovu
recovery-incomplete-title = Knihovnu lze opravit jen částečně
recovery-saved-photos = { $count ->
    [one] { $count } fotku lze uložit.
    [few] { $count } fotky lze uložit.
   *[other] { $count } fotek lze uložit.
}
recovery-lost-photos = { $count ->
    [one] Z knihovny se ztratila alespoň { $count } fotka. Její soubor není postižený a můžete ji importovat znovu.
    [few] Z knihovny se ztratily alespoň { $count } fotky. Jejich soubory nejsou postižené a můžete je importovat znovu.
   *[other] Z knihovny se ztratilo alespoň { $count } fotek. Jejich soubory nejsou postižené a můžete je importovat znovu.
}
recovery-lost-edits = { $count ->
    [one] { $count } fotka se vrátí k dřívějším úpravám, nebo žádné nemá.
    [few] { $count } fotky se vrátí k dřívějším úpravám, nebo žádné nemají.
   *[other] { $count } fotek se vrátí k dřívějším úpravám, nebo žádné nemají.
}
recovery-lost-others = { $count ->
    [one] Ztratila se alespoň { $count } další položka, například krok historie, složka nebo klíčové slovo.
    [few] Ztratily se alespoň { $count } další položky, například kroky historie, složky nebo klíčová slova.
   *[other] Ztratilo se alespoň { $count } dalších položek, například kroků historie, složek nebo klíčových slov.
}
recovery-left-projects = Sdílené projekty jsou odpojené, aby se ostatním nic neodstranilo. Můžete se k nim znovu připojit.
recovery-lost-files = Soubory ztracených fotek
recovery-copy-files = Kopírovat seznam
recovery-backup = Poslední dobrá záloha je z { $time } a obsahuje { $count ->
    [one] { $count } fotku.
    [few] { $count } fotky.
   *[other] { $count } fotek.
}
recovery-no-backup = Ve složce se zálohami není žádná dobrá záloha.
recovery-kept = Poškozený soubor se ponechá, ať vyberete cokoli.
recovery-use-repaired = Použít opravenou knihovnu
recovery-restore = Obnovit tuto zálohu
recovery-failed-title = Knihovnu nelze opravit
recovery-empty = Začít s prázdnou knihovnou…
recovery-empty-title = Začít s prázdnou knihovnou?
recovery-empty-text = Fotky zůstanou na svém místě a můžete je importovat znovu. Nová knihovna nebude mít vaše úpravy, hodnocení, složky ani klíčová slova. Poškozený soubor se ponechá.
recovery-empty-accept = Začít s prázdnou
recovery-status-repaired = Knihovna je opravená a nebyla nalezena žádná ztráta. Obsahuje { $count ->
    [one] { $count } fotku.
    [few] { $count } fotky.
   *[other] { $count } fotek.
} Poškozený soubor je uložen jako { $path }
recovery-status-replaced = Knihovna je připravená. Poškozený soubor je uložen jako { $path }

# Settings window, language selector, and literals owned by settings/window.rs.
# Text inside child settings pages is migrated with those pages.
settings-window-title = Nastavení
settings-page-general = Obecné
settings-page-appearance = Vzhled
settings-page-import = Import
settings-page-metadata = Metadata
settings-page-collaboration = Spolupráce
settings-page-color = Obrazovka a tisk
settings-page-pen = Pero a tablet
settings-page-export = Export
settings-page-codecs = Kodeky

# Codec settings. Provider/library names and versions stay raw at call sites.
# Availability and operation use stable domain keys.
codec-availability = { $status ->
    [built-in] Vestavěný
    [installed] Nainstalovaný
    [fallback] Záložní režim kompatibility
    [not-offered] Nenabízeno
   *[missing] Chybí
}
codec-operation = { $operation ->
    [opening] Otevírání
   *[exporting] Exportování
}
codec-provider-built-in = Vestavěný
codec-provider-original-file-copy = Kopie původního souboru
# { $provider } is a raw technical library name, never translated.
codec-provider-bundled = Přibalený { $provider }
# This registry hint was historically the same bytes on every OS. Do not
# substitute the Library's intentionally OS-specific HEIC guidance.
codec-missing-heic-registry = Fotky HEIC potřebují libheif s dekodérem pro HEVC. Na Fedory nainstalujte libheif-freeworld z RPM Fusion; na Ubuntu a Debianu libheif1 a libheif-plugin-libde265. Poté restartujte aplikaci
# Known non-missing capability details. Missing guidance reuses the shared
# LibraryMissingCodec messages and their stable MissingCodecKind mapping.
codec-detail = { $detail ->
    [always-available] Vždy dostupné
    [installed] Nainstalováno
    [jxl-installed] Nainstalováno. Animace, CMYK a přímé barvy nejsou podporovány
    [avif-installed] Nainstalováno. 10bitový HDR export používá přibalený enkodér
    [avif-fallback] Záložní režim kompatibility: nebyl nalezen systémový AV1 enkodér. 10bitový HDR export vždy používá přibalený enkodér
    [dng-copy] Export DNG kopíruje původní soubor
    [not-offered] Tato operace se nenabízí
    [jxl-export-not-offered] Export JPEG XL se nenabízí
    [heic-export-not-offered] Export HEIC se nenabízí
    [raw-export-not-offered] Export RAW se nenabízí; exportujte do JPEG, PNG, TIFF, WebP nebo AVIF
    [video-opening-not-offered] Videa se uchovávají vedle fotek; přehrávají je jiné programy
   *[video-export-not-offered] Export videa se nenabízí
}
codec-format-video = Video
# The legacy English description contains literal backslash-n sequences, not
# newline characters. The Fluent string literals preserve those exact bytes.
codec-settings-description = Fotky JPEG, PNG, TIFF a RAW jsou vestavěné. HEIC, AVIF, WebP a JPEG XL používají knihovny kodeků nainstalované na tomto počítači, takže to, co se otevře, závisí na tom, co je nainstalované. Apple ProRAW má vlastní dekodér JPEG XL uvnitř Lumenark a nepotřebuje libjxl. Po instalaci kodeku stiskněte „Znovu naskenovat“.
codec-settings-rescan = Znovu naskenovat
codec-settings-rescan-hint = Znovu načíst knihovny kodeků, například po instalaci jednoho
codec-settings-rescan-status = Knihovny kodeků byly znovu naskenovány
codec-settings-format-header = Formát
codec-settings-operation-header = Operace
codec-settings-status-header = Stav
codec-settings-provider-header = Poskytovatel a pokyny
settings-page-backup = Zálohování
settings-page-ai = AI
settings-page-plugins = Zásuvné moduly
settings-page-shortcuts = Klávesové zkratky
settings-metadata-creator = Autor a autorská práva
settings-metadata-custom-fields = Vlastní pole
settings-metadata-custom-templates = Šablony vlastních polí
settings-metadata-sidecars = Sidecary XMP
settings-color-screen = Barvy obrazovky
settings-color-hdr = Vysoký dynamický rozsah
settings-color-soft-proof = Soft proof
settings-export-defaults-hint = Jde o stejné volby jako v Exportu. Použijí se pro každou fotku exportovanou bez předvolby.
language-title = Jazyk
language-system-default = Podle systému
catalog-label-source = { $autonym } · Zdroj
catalog-label-ai-draft = { $autonym } · AI návrh
catalog-label-ai-assisted-reviewed = { $autonym } · S asistencí AI · recenzováno
catalog-label-unreviewed = { $autonym } · Nerecenzováno
catalog-label-reviewed = { $autonym } · Recenzováno
language-catalog-not-loaded = Katalog „{ $requested }“ se nepodařilo načíst.
language-explicit-fallback = „{ $requested }“ není dostupný; používá se { $active-name } ({ $active-tag }).
language-explicit-matched = Pro „{ $requested }“ se používá { $active-name } ({ $active-tag }).
language-system-fallback = Žádný systémový jazyk neodpovídá nainstalovanému katalogu; používá se { $active-name } ({ $active-tag }).
# The button opens the folder where users put language files.
language-open-folder = Otevřít složku jazyků
language-open-folder-hint = Vložte do této složky soubory jazyků (.ftl), abyste přidali nebo opravili jazyk, a poté jazyk znovu vyberte
language-progress = Přeloženo je { $translated } z { $total } textů. U ostatních se použije angličtina.
# { $file } is the name of a language file, and { $technical-details } the untranslated reason.
language-file-broken = „{ $file }“ nelze použít: { $technical-details }
language-file-says-english = „{ $file }“ stále uvádí, že je anglický. Změňte řádky na jeho začátku, které začínají na „# lumenark:“
language-file-right-to-left = „{ $file }“ nelze použít: Lumenark zatím neumí zobrazit text zprava doleva
language-file-outdated = { $count ->
    [one] „{ $file }“ obsahuje 1 text, který neodpovídá této verzi Lumenark. Použije se pro něj angličtina.
    [few] „{ $file }“ obsahuje { $count } texty, které neodpovídají této verzi Lumenark. Použije se pro ně angličtina.
   *[other] „{ $file }“ obsahuje { $count } textů, které neodpovídají této verzi Lumenark. Použije se pro ně angličtina.
}
language-system-effective = Použitý jazyk: { $active-name } ({ $active-tag }).
settings-profiles-title = Profil nastavení
settings-profiles-description = Různé sady nastavení, například pro domov a pro studio.
settings-start-with = Spouštět s
settings-show-filmstrip = Zobrazit pod fotkou filmový proužek
settings-read-ahead = Načítat předem další a předchozí fotku
settings-read-ahead-hint = Otevírají se rychleji, ale potřebují až 1 GB paměti
settings-histogram = Histogram
histogram-brightness = Světlo
settings-show-photo-map = Zobrazit mapu u fotek s polohou
settings-map-privacy = Mapa pochází z OpenStreetMap, který vidí, na jakou oblast se díváte. Bez mapy Lumenark OpenStreetMap nekontaktuje a přesto zobrazí souřadnice a místo.
settings-restore-panel-layout = Obnovit rozložení panelů
settings-restore-panel-layout-hint = Vrátit panely vedle fotky na jejich původní místa
status-panels-restored = Panely jsou zpět na původních místech
settings-interface-title = Rozhraní
settings-reset-interface = Resetovat rozhraní…
settings-reset-interface-hint = Vrátit se k vzhledu, který měl Lumenark při prvním spuštění
settings-reset-confirmation = Tím se resetuje motiv, velikost textu, panely a jejich velikosti, filmový proužek, histogram, velikost náhledů, to, s čím Lumenark startuje, a jazyk na „Podle systému“. Neuložené změny motivu se ztratí.
settings-reset-preserved = Fotky, úpravy, uložené motivy, profily nastavení, klávesové zkratky a všechna ostatní nastavení zůstanou.
settings-reset-confirm = Resetovat
dialog-cancel = Zrušit
status-interface-reset = Rozhraní vypadá jako na začátku
settings-import-description = Co se navrhne při importu fotek. Můžete to pokaždé změnit.
settings-import-photos = Importovat fotky
settings-new-raw = Nové RAW fotky
settings-sharpen-new-raw = Začít doostřením a redukcí šumu
settings-sharpen-new-raw-hint = Fotoaparáty totéž dělají se svými JPEG fotkami. Redukce šumu závisí na hodnotě ISO. Fotky, které už jsou v knihovně, se nezmění.
settings-correct-lens-new-raw = Začít s opraveným objektivem
settings-correct-lens-new-raw-hint = Používá databázi objektivů, nebo to, co fotoaparát uložil do fotky. Fotky, které už jsou v knihovně, se nezmění.
settings-watched-folder = Sledovaná složka
settings-files = Soubory
settings-tethered-sessions = Relace tetheringu

# Settings profiles. Profile names, setting names, paths, and missing-item
# diagnostics are values, not translated fragments.
profile-save-as-menu = Uložit jako profil…
profile-none = Žádný
profile-selected-changed = { $name } (změněno)
profile-no-profiles = Zatím žádné profily
profile-save-as = Uložit jako…
profile-save-as-hint = Uložit všechna nastavení a rozložení panelů pod jedním názvem
profile-import = Importovat…
profile-import-hint = Přidat profil ze souboru a použít ho
profile-undo-switch = Vrátit přepnutí
profile-undo-switch-hint = Získat zpět nastavení, která jste měli předtím
profile-always-start = Vždy spouštět s tímto profilem
profile-always-start-hint = Změny nastavení se pak uloží jen tehdy, když profil aktualizujete
profile-name-hint = Název
profile-rename = Přejmenovat
profile-rename-menu = Přejmenovat…
profile-replace = Nahradit
profile-save = Uložit
status-profile-previous-restored = Předchozí nastavení jsou zpět
status-profile-renamed = Profil přejmenován na „{ $name }“
status-profile-deleted = Profil „{ $name }“ odstraněn
status-profile-start-with = Lumenark startuje s profilem „{ $name }“
status-profile-start-last = Lumenark startuje s posledním nastavením
error-profile-use = Nepodařilo se použít profil: { $technical-details }
profile-rejected-settings = Tato verze Lumenark nemůže použít: { $names }
error-profile-save = Nepodařilo se uložit profil: { $technical-details }
status-profile-applied = Používá se nastavení z „{ $name }“
status-profile-saved = Profil „{ $name }“ uložen
error-profiles-save = Nepodařilo se uložit profily: { $technical-details }
status-profile-exported = Exportováno do { $path }
error-profile-export = Nepodařilo se exportovat profil: { $technical-details }
error-profile-import = Nepodařilo se importovat profil: { $technical-details }
status-profile-imported = Profil „{ $name }“ importován
profile-import-missing-header = Na tomto počítači není, takže zůstane vaše vlastní nastavení:
# Settings-profile import missing-path problems. { $kind } is the stable
# MissingPathKind key selecting the branch; { $path } is the raw user path,
# never translated. Each branch renders "{label}: { $path }" byte-identical
# to the previous services Display format.
profile-import-missing-path = { $kind ->
    [screen-profile] Barevný profil obrazovky: { $path }
    [soft-proof-profile] Profil pro soft proof: { $path }
    [export-color-profile] Barevný profil pro exporty: { $path }
    [export-folder] Složka pro exporty: { $path }
    [import-folder] Složka pro importy: { $path }
    [watched-folder] Sledovaná složka: { $path }
    [watched-destination] Složka pro fotky ze sledované složky: { $path }
    [tether-folder] Složka pro tethering: { $path }
   *[profile-import-missing-path-raw] { $path }
}
profile-update = Aktualizovat
profile-update-hint = Uložit aktuální nastavení do „{ $name }“
profile-update-disabled-hint = Nastavení jsou stejná jako v profilu
profile-more = Více
profile-export-menu = Exportovat…
profile-export-hint = Uložit jako soubor pro jiný počítač. Obsahuje vaše texty autora a autorských práv a názvy složek, ale ne nastavení záloh
profile-delete = Odstranit
profile-delete-hint = Aktuální nastavení zůstanou beze změny
profile-file-filter = Profily nastavení

# Common black-point, soft-proof, and watermark controls. ICC/RGB/CMYK and
# "version 4" are technical tokens. Enum keys are stable app-side values.
settings-black-point-compensation = Kompenzace černého bodu
settings-black-point-compensation-hint = Mírně zesvětlí stíny, protože žádný tisk není tak tmavý jako obrazovka. Bez ní se ztratí detaily ve velmi tmavých stínech. Percepční tabulky novějších profilů (verze 4) to dělají vždy.
settings-soft-proof-enabled = Zobrazit fotku tak, jak by vypadala vytištěná
settings-soft-proof-no-profile = Profil: Žádný profil
settings-soft-proof-profile = Profil: { $file-name }
settings-soft-proof-profile-hint = ICC profil tiskárny a papíru, pro RGB nebo CMYK
file-filter-color-profiles = Barevné profily
settings-soft-proof-intent = Záměr
rendering-intent = { $intent ->
   *[perceptual] Percepční
    [relative-colorimetric] Relativní kolorimetrický
}
settings-gamut-warning = Upozornění na gamut
settings-gamut-warning-hint = Zvýrazní barvy, které tiskárna neumí reprodukovat.
settings-watermark-enabled = Vodoznak při exportu
settings-watermark-enabled-hint = Použije se na každý export. Vodoznak projektu to přepíše.
settings-watermark-text = Text
settings-watermark-position = Poloha
settings-watermark-size = Velikost
settings-watermark-size-value = { $scale } šířky
settings-watermark-opacity = Krytí
settings-watermark-color = Barva
watermark-position = { $position ->
   *[top-center] Horní střed
    [top-left] Vlevo nahoře
    [top-right] Vpravo nahoře
    [center-left] Vlevo na středu
    [center] Na středu
    [center-right] Vpravo na středu
    [bottom-left] Vlevo dole
    [bottom-center] Dolní střed
    [bottom-right] Vpravo dole
}
watermark-color = { $color ->
   *[white] Bílá
    [black] Černá
}

# Assistant and before/after compare feedback. Zero uses a separate complete
# message because English plural rules have no numeric zero category.
status-assistant-changed-library = Asistent změnil knihovnu
status-assistant-changed = { $count ->
    [one] Asistent změnil fotku
    [few] Asistent změnil { $count } fotky
   *[other] Asistent změnil { $count } fotek
}
status-assistant-edited-photo = Fotka má nové úpravy od { $author }. Můžete je vrátit zpět
status-assistant-edited-photo-default = Fotka má nové úpravy od asistenta. Můžete je vrátit zpět
error-assistant-read-edits = Nepodařilo se přečíst úpravy provedené jinde: { $technical-details }
error-edited-elsewhere = Fotka byla ve stejnou dobu upravena někde jinde
settings-assistants-title = Asistenti
settings-assistants-description = Asistenti s MCP, například Claude, mohou importovat fotky, prohledávat vaši knihovnu a hodnotit a upravovat fotky. Funguje to i tehdy, když je Lumenark otevřený.
settings-assistants-allow-changes = Povolit změny
settings-assistants-allow-changes-hint = Asistenti nikdy nemohou odstranit fotky ani změnit původní soubory
settings-assistants-install-instructions = Přidejte to do nastavení MCP svého asistenta a spusťte ho znovu:
action-copy = Kopírovat
status-assistant-settings-copied = Nastavení pro vašeho asistenta zkopírována
settings-assistants-privacy = Asistenti mohou svému poskytovateli poslat to, co vidí, včetně náhledů fotek.
settings-assistants-show-changes-hint = Co asistenti udělali v této knihovně
settings-assistants-show-changes = Zobrazit změny…
status-compare-on = Porovnání před/po zapnuté — táhněte dělicí čáru
status-compare-off = Porovnání před/po vypnuté

# Opening photos and reports. Paths, filenames, preset names, author/field
# names, and raw diagnostics are values. Report keys are stable app values.
file-filter-photos = Fotky
error-open-photo = Nepodařilo se otevřít fotku: { $technical-details }
status-opening-photo = Otevírání { $path }…
status-needs-original = To potřebuje originál, který je na jiném počítači a zatím tu není
error-open-image = Nepodařilo se otevřít obrázek: { $technical-details }
status-photo-loaded = Načteno: { $filename } ({ $width }x{ $height })
status-photo-loaded-foreign-edits = Načteno: { $filename } ({ $width }x{ $height }). Nalezeny cizí úpravy: { $fields }. Podporovaná globální pole se importují, když jsou kompatibilní
opening-report-title = { $report-kind ->
   *[develop] Kompatibilita vyvolání pro { $filename }
    [combined] Importní hlášení pro { $filename }
    [comments] Problémy s importem komentářů pro { $filename }
}
status-project-preset-applied = Použita předvolba projektu „{ $preset-name }“
error-open-compare-photo = Nepodařilo se otevřít fotku k porovnání: { $technical-details }
dialog-edits-save-confirm = Vaše poslední úpravy se nepodařilo uložit: { $technical-details }{ "\u000A\u000A" }Pokračovat a přijít o ně?
error-file-missing = Soubor chybí, nebo není připojený jeho disk: { $path }
error-photo-missing = Fotka chybí, nebo není připojený její disk
error-file-changed = Soubor byl po importu změněn jiným programem: { $path }
error-project-folder-not-found = Složka projektu „{ $project }“ na disku nebyla nalezena: { $path }. Připojte jeho disk, nebo vyberte jinou složku v nastavení projektu
error-image-not-in-catalog = Fotka není v katalogu: { $image }

# Structured service errors: file operations, backup, destination, camera, and
# import/job state. Paths, camera names, and version numbers are values.
error-backup-missing = Záloha zmizela: { $path }
error-restore-from-itself = Tento soubor je sám katalog. Vyberte zálohu
error-damaged-copy = Kopie se liší od původního souboru
error-would-overwrite-original = Odmítá se přepsat původní obrázek: { $path }
error-destination-exists = Cílový soubor už existuje: { $path }
error-destination-required = Fotky na fotoaparátu nebo paměťové kartě se musí zkopírovat do složky
error-folder-missing = Tato složka neexistuje: { $path }
error-source-missing = Zdrojová složka chybí, nebo není připojený její disk: { $path }
error-destination-missing = Cílová složka chybí, nebo není připojený její disk: { $path }
error-copy-changed = Knihovna tuto fotku má, ale její soubor chybí nebo byl změněn: { $path }
error-camera-locked = Fotoaparát neukazuje žádné fotky. Odemkněte ho a povolte přístup k souborům, pokud se zeptá
error-camera-in-use = Jiný program používá fotoaparát. Zavřete programy, které jeho fotky zobrazují, a pak ho znovu připojte
error-camera-not-allowed = Systém nedovoluje přístup k fotoaparátu
error-camera-disconnected = Připojení k fotoaparátu se ztratilo
error-camera-missing = Tento fotoaparát není připojený: { $camera }. Připojte ho a zapněte ho, pak pokračujte
error-photo-not-on-camera = Fotka už na fotoaparátu není
error-job-missing = Tento import už neexistuje
error-job-running = Tento import už běží
error-job-not-startable = Tento import je dokončený
error-job-version = Tento import uložila jiná verze aplikace (formát { $version })

# Remaining structured service errors. Paths, preset/camera names, and
# pre-formatted numbers are values. { $technical-details } is the raw,
# untranslated diagnostic payload of a mixed variant; it is identified as
# technical details and is never claimed as translated.
error-still-shared = Projekt je stále sdílený
error-no-camera-jpeg = Tato fotka nemá JPEG z fotoaparátu
error-destination-on-camera = Cílová složka je na fotoaparátu nebo paměťové kartě
error-camera-not-watchable = Sledovat lze jen složky, ne fotoaparáty
error-relative-destination = Cílová složka potřebuje úplnou cestu
error-nested-rule = Inteligentní složka nemůže být založená na jiné inteligentní složce
error-no-repair-source = Ve fotce není jiná dostatečně velká část. Použijte menší velikost
error-repair-not-found = Oprava už neexistuje
error-unknown-denoise-network = Šum této fotky odstranila novější verze aplikace
error-cancelled = Zrušeno
error-no-subject = Žádný objekt tam nevyniká. Nakreslete rámeček blíž kolem něj, nebo použijte štětec
error-no-people = To nebylo ve fotce nalezeno. Osoby musí být dostatečně velké a viditelné
error-no-faces = Ve fotce nebyly nalezeny žádné obličeje. Musí být dostatečně velké a viditelné
error-no-sky = V této fotce nebyla nalezena žádná obloha. Místo toho použijte štětec nebo přechod
error-lens-profile-library-full = Knihovna profilů objektivů dosáhla limitu souborů nebo dekódované velikosti
error-no-lines = Není dostatek jasných linií. Nakreslete nějaké podél stěn nebo hran
error-nothing-to-group = Žádné vrstvy ke seskupení
error-reimport-changed = Sidecar nebo stav katalogu se změnil po náhledu reimportu: { $path }. Zobrazte náhled znovu
error-file-of-other-photo = Tento soubor patří jiné fotce z knihovny: { $path }
error-different-file = Není to stejná fotka, protože její obsah je jiný: { $path }
error-different-kind = Soubor RAW a jiný formát se nemohou navzájem nahradit: { $path }
error-preset-missing = Předvolba vyvolání „{ $preset }“ už neexistuje
error-camera-ambiguous = Je připojeno několik fotoaparátů tohoto modelu: { $camera }. Připojte jen ten správný
error-not-a-brush = Komponenta masky { $index } není štětec
error-mask-index-out-of-bounds = Index komponenty masky { $index } je mimo rozsah
error-layer-not-found = Vrstva nebyla nalezena: { $layer }
error-not-a-group = Vrstva { $layer } není skupina
error-merged-not-added = Sloučená fotka je uložená, ale nepodařilo se ji přidat do knihovny: { $technical-details } ({ $path })
error-camera-reported = Fotoaparát hlásí chybu: { $technical-details }
error-job-store = Průběh importu se nepodařilo uložit: { $technical-details }
error-job-damaged = Soubor tohoto importu je poškozený: { $technical-details }
error-network = AI síť selhala: { $technical-details }
# Layer-template file problems. problem-kind selects the branch; problem-index,
# problem-name-debug (Rust {:?} format), problem-version, problem-expected,
# mask-kind, mask-width, and mask-height are raw payloads; technical-details is
# the raw wrapped diagnostic. The wrapper prefix "The template file cannot be
# used: " matches the previous ServiceError Display. The problem() prefix
# "template {index} {name:?}: " is baked into each applicable branch,
# byte-identical to the previous flattened strings.
error-template-file = Soubor šablony nelze použít: { $problem-kind ->
    [no-templates-to-export] nejsou žádné šablony k exportu
    [export-serialization] { $technical-details }
    [import-json-parse] { $technical-details }
    [import-deserialization] { $technical-details }
    [not-json-object] soubor není JSON objekt
    [no-valid-format] soubor nemá platný formát
    [wrong-file-kind] jde o jiný druh souboru
    [no-valid-version] soubor nemá platnou verzi
    [unsupported-version] nepodporovaná verze souboru šablon vrstev { $problem-version }; očekává se { $problem-expected }
    [no-template-array] soubor nemá pole šablon
    [no-templates] soubor neobsahuje žádné šablony
    [template-not-object] šablona { $problem-index } není JSON objekt
    [template-unknown-fields] šablona { $problem-index } má neznámá nebo chybějící pole
    [name-empty-or-whitespace] šablona { $problem-index } { $problem-name-debug }: název je prázdný nebo má okolní bílé znaky
    [source-size-invalid] šablona { $problem-index } { $problem-name-debug }: zdrojová velikost musí být konečná a kladná
    [mask-image] šablona { $problem-index } { $problem-name-debug }: { $mask-kind ->
        [no-image] maska objektu nemá obrázek
        [not-an-object] obrázek masky objektu není objekt
        [no-valid-width] maska objektu nemá platnou šířku
        [no-valid-height] maska objektu nemá platnou výšku
        [invalid-dimensions] neplatné rozměry masky objektu { $mask-width }×{ $mask-height }
        [no-valid-runs] maska objektu nemá platné úseky
        [incomplete-run] maska objektu má neúplný úsek
        [invalid-value] maska objektu má neplatnou hodnotu
        [invalid-run-length] maska objektu má neplatnou délku úseku
        [too-large] maska objektu je příliš velká
        [runs-dont-match-dimensions] úseky masky objektu neodpovídají jejím rozměrům
        [expanded-masks-too-large] rozbalené masky jsou příliš velké
        [expanded-masks-exceed-limit] rozbalené masky objektu překračují 64 MiB
       *[mask-image-raw] { $technical-details }
    }
    [edit-graph-parse] šablona { $problem-index } { $problem-name-debug }: { $technical-details }
    [settings-outside-layers] šablona { $problem-index } { $problem-name-debug }: graf úprav obsahuje nastavení mimo zásobník vrstev
    [no-layers] šablona { $problem-index } { $problem-name-debug }: šablona neobsahuje žádné vrstvy
    [layer-count-mismatch] šablona { $problem-index } { $problem-name-debug }: počet vrstev neodpovídá jejímu grafu úprav
    [edit-graph-validation] šablona { $problem-index } { $problem-name-debug }: { $technical-details }
   *[template-file-raw] { $technical-details }
}
error-look-file = „{ $name }“ nelze použít: { $technical-details }
error-lens-profile-file = „{ $name }“ nelze použít jako profil objektivu: { $technical-details }
error-invalid-parameter = Neplatný parametr: { $technical-details }

# UI-displayed ImageError variants. Paths, format/operation names, and
# pre-formatted numbers are values. { $technical-details } is the raw,
# untranslated diagnostic payload of a mixed variant; it is identified as
# technical details and is never claimed as translated. Only variants with a
# verified mapper-routed UI display path are mapped; internal/log-only/MCP-only
# diagnostics keep the raw fallback. error-image-raw is displayed through the
# ServiceError::Merge delegation (MergeError::Image first-phase);
# ServiceError::Image does not display Raw directly today.
error-image-decode = Nepodařilo se dekódovat obrázek na cestě { $path }: { $technical-details }
error-image-heif = Nepodařilo se otevřít { $path }: { $technical-details }
error-image-codec = Nepodařilo se { $operation } { $format } na cestě { $path }: { $technical-details }
error-image-unsupported-format = Nepodporovaný formát obrázku: { $format }
error-image-lens-correction = Korekce objektivu je mimo podporovaný číselný rozsah
error-image-io = Chyba IO: { $technical-details }
error-image-invalid-dimensions = Neplatné rozměry obrázku: { $width }x{ $height }
error-image-raw = Nepodařilo se přečíst RAW soubor { $path }: { $technical-details }

# UI-displayed MergeError variants. { $name } is the file name only, with the
# same file_name fallback as the previous Display (merge.rs:101-103), so the
# output stays byte-identical. { $technical-details } is the raw, untranslated
# diagnostic payload of a mixed variant. Only variants with a verified
# mapper-routed UI display path are mapped; Cancelled keeps the raw fallback
# because the app guard at merge_window.rs:210-212 discards the error when the
# same progress object is cancelled and shows library-status-merging-stopped
# instead. MergeError::Image delegates to the ImageError messages above.
error-merge-count = Vyberte 2 až { $count } fotek
error-merge-not-raw = Sloučit lze jen RAW fotky. { $name } není
error-merge-other-camera = { $name } je z jiného fotoaparátu
error-merge-other-size = { $name } má jinou velikost
error-merge-unknown-exposure = { $name } neuvádí, jak byla exponována
error-merge-other-scene = { $name } ukazuje něco jiného než ostatní fotky
error-merge-same-exposure = Fotky mají stejnou expozici
error-merge-other-focal-length = { $name } byla pořízena s jinou ohniskovou vzdáleností
error-merge-no-overlap = { $name } se dostatečně nepřekrývá s ostatními fotkami
error-merge-moved = Fotky k sobě nepasují. Fotoaparát se mezi nimi mohl přesunout na jiné místo
error-merge-write = Sloučenou fotku se nepodařilo uložit: { $technical-details }

# UI-displayed CatalogError variants. { $path } and { $name } are raw values;
# { $found } and { $supported } are pre-formatted numbers; { $technical-details }
# is the raw, untranslated diagnostic payload of a mixed variant. Only variants
# with a verified mapper-routed UI display path are mapped; AlreadyExists,
# InUse, Io, and Audit keep the raw fallback. The five custom-metadata variants
# stay owned by the custom-metadata messages. CatalogError::Edits(CoreError)
# messages bake in the "Cannot read or write edits: " wrapper prefix.
error-catalog-database = Chyba databáze: { $technical-details }
error-catalog-not-found = Katalog nebyl na cestě nalezen: { $path }
error-catalog-unsupported-version = Verze schématu katalogu { $found } je novější než podporovaná verze { $supported }
error-catalog-name-exists = Název { $name } se tu už používá
error-catalog-entry-not-found = Složka nebo klíčové slovo nebyly v katalogu nalezeny
error-catalog-inside-itself = Nic nelze přesunout samo do sebe
error-catalog-smart-folder = Inteligentní složka obsahuje fotky, které odpovídají jejímu pravidlu, a nic jiného
error-catalog-project-nesting = Projekt musí zůstat na nejvyšší úrovni, nelze ho přesunout do složky
error-catalog-rule = Nelze číst ani zapisovat pravidlo inteligentní složky: { $technical-details }
error-catalog-invalid-keyword = Klíčové slovo potřebuje název bez /
error-catalog-damaged = Katalog je poškozený: { $technical-details }
error-catalog-invalid-comment = Neplatný komentář: { $technical-details }
error-catalog-edits-serialization = Úpravy nelze číst ani zapisovat: Chyba serializace: { $technical-details }
error-catalog-edits-unsupported-edit-version = Úpravy nelze číst ani zapisovat: Úpravy používají verzi formátu { $found }, ale tato aplikace podporuje maximálně { $supported }
error-catalog-edits-unsupported-capture-time-version = Úpravy nelze číst ani zapisovat: Podrobnosti času pořízení používají verzi { $found }, ale tato aplikace podporuje { $supported }
error-catalog-edits-invalid-capture-time-details = Úpravy nelze číst ani zapisovat: Neplatné podrobnosti času pořízení: { $technical-details }

# UI-displayed CoreError variants arriving through ServiceError::Template(CoreError).
# These messages bake in the "The template cannot be used: " wrapper prefix.
# Only Serialization and UnsupportedEditVersion have verified mapper-routed UI
# paths (layer_templates.rs:339, :429, :492); all other inner variants keep the
# raw fallback.
error-template-serialization = Šablonu nelze použít: Chyba serializace: { $technical-details }
error-template-unsupported-edit-version = Šablonu nelze použít: Úpravy používají verzi formátu { $found }, ale tato aplikace podporuje maximálně { $supported }

# UI-displayed PeopleError variants. PeopleError has a single variant,
# Model(String): the outer structure maps here and { $technical-details } is
# the raw, untranslated payload string, identified as technical details and
# never claimed as translated. Only variants with a verified mapper-routed UI
# display path are mapped (develop/people_tool.rs:261,
# develop/repair_search.rs:332, develop/area_tools.rs:428,
# develop/layer_templates.rs:460, all via show_task_error); the services-side
# batch template path (develop/layer_template.rs:832-834) is log-only and
# stays raw.
error-people-model = Hledání ve fotce selhalo: { $technical-details }

# Enlargement and progress of prints. "Print" is the module that puts photos on
# pages, for a printer or a PDF file. Paths and printer names are values.
print-enlarge = Zvětšit pomocí AI
print-enlarge-hint = Fotky s méně pixely, než má jejich tisk, získají nové detaily ze sítě na tomto počítači, až čtyřnásobek šířky. S grafickou kartou to trvá u každé fotky sekundy, bez ní minuty. Náhled to neukazuje
print-enlarge-count = { $count ->
    [one] Zvětší { $count } fotku
    [few] Zvětší { $count } fotky
   *[other] Zvětší { $count } fotek
}
print-enlarge-none = Všechny fotky mají pro tento tisk dostatek pixelů
print-progress-photo = Fotka { $current } z { $total }
print-progress-photo-part = Fotka { $current } z { $total }, { $percent }%
print-progress-pages = Příprava stránek
print-cancel = Zrušit
print-cancel-hint = Zastavit bez tisku nebo zápisu souboru
# A button in the status bar. It stops preparing the current print.
print-stop = Zastavit tisk
print-stopping = Zastavování…
status-print-saved = Uloženo do { $path }
status-print-sent = Odesláno do { $printer }
status-print-stopped = Tisk byl zastaven
error-print = Tisk selhal: { $technical-details }
error-printer-list = Nepodařilo se vypsat tiskárny: { $technical-details }
# The question when the app is closed while a print is prepared.
closing-print-title = Tisk se ještě připravuje
closing-print-waiting = Lumenark se zavře po tisku
closing-print-hint = Pokud to teď zastavíte, nic se nevytiskne ani neuloží.

# Backup, restore, add-on reports, and Backup-owned closing dialogs. Paths,
# filenames, backup/add-on names, timestamps, and diagnostics are raw values.
backup-window-title = Zálohy katalogu
backup-content = Záloha obsahuje vaši knihovnu, všechny úpravy, předvolby a nastavení. Také importované looky, profily fotoaparátů a objektivů, zásuvné moduly a barevné profily, které jste vybrali, ale ne samotné fotky.
backup-file-filter-catalogs = Katalogy
# { $interval } is a stable BackupInterval key.
backup-interval-name = { $interval ->
    [always] Pokaždé
    [daily] Jednou denně
    [weekly] Jednou týdně
   *[never] Nikdy
}
backup-interval-hint = Jen pokud se od poslední zálohy něco změnilo
# { $kind } is a stable BackupKind key.
backup-kind-name = { $kind ->
    [on-exit] Při zavírání
    [manual] Ruční
    [before-restore] Před obnovením
   *[before-update] Před aktualizací
}
# { $kind } is a stable AddOnKind key.
backup-add-on-kind-name = { $kind ->
    [look] Look
    [camera-profile] Profil fotoaparátu
   *[plugin] Zásuvný modul
}
# { $size } is the raw numeric readout, formatted before localization.
backup-size-kilobytes = { $size } KB
backup-size-megabytes = { $size } MB
backup-ask-when-closing = Zeptat se při zavírání
backup-ask-me = Zeptejte se mě
backup-and-keep = a ponechat
backup-keep-hint = Starší se odstraní, kromě těch, které vytvoříte tady
backup-folder-button = Složka…
backup-folder-hint = Vyberte jednu na jiném disku, pro případ selhání tohoto
backup-default-folder = Výchozí
backup-back-up-now = Zálohovat teď
backup-no-backups = V této složce nejsou žádné zálohy.
backup-restore-button = Obnovit…
backup-restore-from-file = Obnovit ze souboru…
backup-restore-from-file-hint = Například po přestěhování na jiný počítač
backup-restore-page-button = Obnovit zálohu…
backup-progress = Zálohování katalogu…
backup-restoring-progress = Obnovování katalogu…
backup-update-progress = Zálohování knihovny před aktualizací…
backup-status-backed-up = Zálohováno do { $path }
backup-status-updated = Knihovna byla aktualizována pro tuto verzi. Záloha je v { $path }
backup-close-hub-recovery = Před zavřením Lumenark si uložte obnovovací kód Hubu
backup-catalog-restore-hint = Pro pokračování obnovte zálohu. Poškozený katalog se ponechá.
# Error messages use stable structured-kind keys. The raw branch is an
# unstructured diagnostic and remains verbatim technical details. Path,
# version, and diagnostic arguments are raw values, never translated prose.
backup-error-update = { $kind ->
    [restore-from-itself] Tento soubor je sám katalog. Vyberte zálohu
    [backup-missing] Záloha zmizela: { $path }
    [damaged-copy] Kopie se liší od původního souboru
    [catalog-unsupported-version] Verze schématu katalogu { $found } je novější než podporovaná verze { $supported }
    [catalog-not-found] Katalog nebyl na cestě nalezen: { $path }
    [catalog-in-use] Katalog se používá
    [catalog-damaged] Katalog je poškozený: { $technical-details }
   *[raw] { $technical-details }
}
backup-error-closing = { $kind ->
    [restore-from-itself] Tento soubor je sám katalog. Vyberte zálohu
    [backup-missing] Záloha zmizela: { $path }
    [damaged-copy] Kopie se liší od původního souboru
    [catalog-unsupported-version] Verze schématu katalogu { $found } je novější než podporovaná verze { $supported }
    [catalog-not-found] Katalog nebyl na cestě nalezen: { $path }
    [catalog-in-use] Katalog se používá
    [catalog-damaged] Katalog je poškozený: { $technical-details }
   *[raw] { $technical-details }
}
backup-error-create = { $kind ->
    [restore-from-itself] Zálohování katalogu se nepodařilo: Tento soubor je sám katalog. Vyberte zálohu
    [backup-missing] Zálohování katalogu se nepodařilo: Záloha zmizela: { $path }
    [damaged-copy] Zálohování katalogu se nepodařilo: Kopie se liší od původního souboru
    [catalog-unsupported-version] Zálohování katalogu se nepodařilo: Verze schématu katalogu { $found } je novější než podporovaná verze { $supported }
    [catalog-not-found] Zálohování katalogu se nepodařilo: Katalog nebyl na cestě nalezen: { $path }
    [catalog-in-use] Zálohování katalogu se nepodařilo: Katalog se používá
    [catalog-damaged] Zálohování katalogu se nepodařilo: Katalog je poškozený: { $technical-details }
   *[raw] Zálohování katalogu se nepodařilo: { $technical-details }
}
backup-error-list = { $kind ->
    [restore-from-itself] Nepodařilo se přečíst složku se zálohami: Tento soubor je sám katalog. Vyberte zálohu
    [backup-missing] Nepodařilo se přečíst složku se zálohami: Záloha zmizela: { $path }
    [damaged-copy] Nepodařilo se přečíst složku se zálohami: Kopie se liší od původního souboru
    [catalog-unsupported-version] Nepodařilo se přečíst složku se zálohami: Verze schématu katalogu { $found } je novější než podporovaná verze { $supported }
    [catalog-not-found] Nepodařilo se přečíst složku se zálohami: Katalog nebyl na cestě nalezen: { $path }
    [catalog-in-use] Nepodařilo se přečíst složku se zálohami: Katalog se používá
    [catalog-damaged] Nepodařilo se přečíst složku se zálohami: Katalog je poškozený: { $technical-details }
   *[raw] Nepodařilo se přečíst složku se zálohami: { $technical-details }
}
backup-error-restore = { $kind ->
    [restore-from-itself] Katalog nebyl obnoven: Tento soubor je sám katalog. Vyberte zálohu
    [backup-missing] Katalog nebyl obnoven: Záloha zmizela: { $path }
    [damaged-copy] Katalog nebyl obnoven: Kopie se liší od původního souboru
    [catalog-unsupported-version] Katalog nebyl obnoven: Verze schématu katalogu { $found } je novější než podporovaná verze { $supported }
    [catalog-not-found] Katalog nebyl obnoven: Katalog nebyl na cestě nalezen: { $path }
    [catalog-in-use] Katalog nebyl obnoven: Katalog se používá
    [catalog-damaged] Katalog nebyl obnoven: Katalog je poškozený: { $technical-details }
   *[raw] Katalog nebyl obnoven: { $technical-details }
}
backup-catalog-open-status = { $kind ->
    [restore-from-itself] Katalog není dostupný, úpravy se neuloží: Tento soubor je sám katalog. Vyberte zálohu
    [backup-missing] Katalog není dostupný, úpravy se neuloží: Záloha zmizela: { $path }
    [damaged-copy] Katalog není dostupný, úpravy se neuloží: Kopie se liší od původního souboru
    [catalog-unsupported-version] Katalog není dostupný, úpravy se neuloží: Verze schématu katalogu { $found } je novější než podporovaná verze { $supported }
    [catalog-not-found] Katalog není dostupný, úpravy se neuloží: Katalog nebyl na cestě nalezen: { $path }
    [catalog-in-use] Katalog není dostupný, úpravy se neuloží: Katalog se používá
    [catalog-damaged] Katalog není dostupný, úpravy se neuloží: Katalog je poškozený: { $technical-details }
   *[raw] Katalog není dostupný, úpravy se neuloží: { $technical-details }
}
backup-catalog-open-problem = { $kind ->
    [restore-from-itself] Katalog nelze otevřít: Tento soubor je sám katalog. Vyberte zálohu
    [backup-missing] Katalog nelze otevřít: Záloha zmizela: { $path }
    [damaged-copy] Katalog nelze otevřít: Kopie se liší od původního souboru
    [catalog-unsupported-version] Katalog nelze otevřít: Verze schématu katalogu { $found } je novější než podporovaná verze { $supported }
    [catalog-not-found] Katalog nelze otevřít: Katalog nebyl na cestě nalezen: { $path }
    [catalog-in-use] Katalog nelze otevřít: Katalog se používá
    [catalog-damaged] Katalog nelze otevřít: Katalog je poškozený: { $technical-details }
   *[raw] Katalog nelze otevřít: { $technical-details }
}
closing-backup-question = Zálohovat katalog před zavřením?
closing-backup-accept = Zálohovat a zavřít
closing-backup-without = Zavřít bez zálohy
closing-backup-failed-title = Katalog nebyl zálohován
closing-backup-close-anyway = Přesto zavřít
closing-export-title = Fotky se ještě exportují
closing-export-waiting-current = Lumenark se zavře po aktuální fotce
closing-export-waiting = Lumenark se zavře po exportu
closing-export-hint = Pokud to teď zastavíte, zbytek můžete dokončit příště.
closing-work-finish = Dokončit a zavřít
closing-work-stop = Zastavit a zavřít
closing-work-cancel-hint = Nezavírat
updating-failed-title = Knihovna nebyla zálohována
updating-warning = Tato verze Lumenark musí vaši knihovnu aktualizovat. Starší verze ji potom neotevřou a bez zálohy se nevrátíte zpět.
updating-continue = Aktualizovat bez zálohy
updating-close = Zavřít Lumenark
# { $name } is a raw chosen filename; { $time } is a raw formatted timestamp.
backup-restore-file-question = Obnovit { $name }?
backup-restore-list-question = Obnovit zálohu z { $time }?
backup-restore-question-text = Knihovna a všechny úpravy se vrátí do stavu, jaký tehdy měly. Změny od té doby se ztratí, pokud neobnovíte zálohu, která se teď vytvoří. Soubory fotek se nezmění. Historie importu se vymaže, i u nedokončených importů.
backup-restore-accept = Obnovit
backup-restore-with-settings = Obnovit také nastavení a předvolby
backup-restore-with-settings-hint = Přidá také chybějící barevné profily (ICC). Nastavení záloh zůstanou beze změny
backup-restore-missing-add-ons = Chybějící looky, profily fotoaparátů a zásuvné moduly se vždy přidají.
# One complete message owns all restore-report punctuation and word order.
# Presence keys are stable: zero/nonzero, missing/other, and none/present.
# { $count } and { $added } are numeric plural operands. { $added } is only an
# aggregate count: these legacy aggregate branches do not claim per-kind counts.
# { $damaged } is a raw path; { $problem } is rendered from its own stable status.
backup-restore-summary = Katalog obnoven, s { $count ->
    [one] { $count } fotkou
    [few] { $count } fotkami
   *[other] { $count } fotkami
}{ $damaged-kind ->
    [zero] { "" }
   *[nonzero] . Poškozený soubor je uložen jako { $damaged }
}{ $settings-kind ->
    [missing] . Záloha neobsahuje nastavení a předvolby
   *[other] { "" }
}{ $problem-kind ->
    [none] { "" }
   *[present] . { $problem }
}{ $added-kind ->
    [zero] { "" }
   *[nonzero] . Přidáno: { $added ->
        [one] { $added } look, profil nebo zásuvný modul
        [few] { $added } looky, profily nebo zásuvné moduly
       *[other] { $added } looků, profilů nebo zásuvných modulů
    }
}
backup-settings-restore-failed = Nastavení a předvolby nebyly obnoveny: { $technical-details }
backup-add-ons-title = Některé fotky mohou vypadat jinak
backup-add-ons-missing-label = Fotky je používají, ale na tomto počítači nejsou:
backup-add-ons-missing-help = Importujte looky a profily fotoaparátů pod „Looky“ ve Vyvolání a zásuvné moduly nainstalujte v nastavení. Fotky si zachovají úpravy a potom vypadají jako dřív.
backup-add-ons-failed-label = Tyto jsou v záloze poškozené, nebo je nebylo možné uložit:
backup-add-ons-other-versions-label = Tyto zásuvné moduly jsou nainstalované v jiné verzi, která byla ponechána:
backup-add-on-failure-look-list = seznam looků
backup-add-on-failure-plugin-disabled-list = seznam vypnutých zásuvných modulů
# Raw names and freshly rendered stable failure descriptions use these complete
# list messages. The recursive `rest` value is never cached.
backup-add-on-list-one = { $name }
backup-add-on-list-two = { $first }, { $second }
backup-add-on-list-many = { $first }, { $rest }

# Shared with the parent Import session; integration keeps one copy of each.
# { $technical-details } is a raw, untranslated diagnostic, identified as
# technical details and never claimed as translated.
technical-details = Technické podrobnosti: { $technical-details }

# One foreign develop field issue. { $property } and { $value } are raw,
# untranslated values. { $kind } is a stable app-side key. { $value-kind } is
# "zero" without a value and "nonzero" with one; the punctuation is in
# placeables so no quotation marks render literally.
develop-field-issue = { $property }: { $kind ->
    [invalid-value] neplatná hodnota
    [out-of-range] mimo podporovaný rozsah
    [duplicate-property] duplicitní vlastnost
    [unsupported-process-version] nepodporovaná verze procesu
    [missing-process-version] verze procesu chybí
    [conflicting-settings] konfliktní nastavení
    [native-graph-present] nativní graf úprav Lumenark má přednost
    [catalog-conflict] úpravy katalogu vyžadují výslovné potvrzení
   *[unsupported-field] nepodporované pole vyvolání
}{ $value-kind ->
    [zero] { "" }
   *[nonzero] { " (" }{ $value }{ ")" }
}

# Shared count messages; integration keeps one copy of each. Photo-only counts
# use status-photo-count above.
status-video-count = { $count ->
    [one] { $count } video
    [few] { $count } videa
   *[other] { $count } videí
}
status-photo-and-video-count = { $photos ->
    [one] { $photos } fotka
    [few] { $photos } fotky
   *[other] { $photos } fotek
} a { $videos ->
    [one] { $videos } video
    [few] { $videos } videa
   *[other] { $videos } videí
}

# Generic action labels shared by several Library dialogs.
action-save = Uložit
action-add = Přidat
action-delete = Odstranit
action-edit = Upravit
action-remove = Odebrat
action-replace = Nahradit
action-rename = Přejmenovat
action-change = Změnit
action-stop = Zastavit
action-merge = Sloučit
library-stopping = Zastavování…

# Library module: the view, grid, loupe, and compare. Filenames, paths, and
# raw diagnostics are values, not translated fragments.
library-error-read = Nepodařilo se přečíst knihovnu: { $technical-details }
library-error-change = Nepodařilo se změnit knihovnu: { $technical-details }
library-status-opening-video = Otevírání { $filename } v přehrávači videa…
library-status-removed-from-folder = Odebráno ze složky: { $count ->
    [one] { $count } fotka
    [few] { $count } fotky
   *[other] { $count } fotek
}
library-status-keyword-removed = Klíčové slovo odebráno: { $count ->
    [one] { $count } fotka
    [few] { $count } fotky
   *[other] { $count } fotek
}
library-not-available = Knihovna není dostupná. Jednotlivé fotky přesto můžete otevřít.
library-open-photo = Otevřít fotku…
library-no-match = Žádná fotka neodpovídá filtru.
library-no-photos-here = Zde nejsou žádné fotky. Přetáhněte nějaké na složku, abyste je přidali.
library-empty = Vaše knihovna je prázdná
library-import-photos = Importovat fotky…
library-copy-badge = Kopie { $variant }
library-new-feedback-badge = 💬 Nové: { $count }
library-missing = Chybí
library-open = Otevřít
library-export = Exportovat…
library-export-hint = Exportovat vybrané fotky
library-edits-menu = Úpravy
library-edits-menu-hint = Kopírovat a vložit úpravy, použít předvolby, nebo resetovat
library-folders-menu = Složky
library-change-capture-time = Změnit čas pořízení…
library-change-capture-time-hint = Pokud měl fotoaparát špatně nastavené hodiny
library-remove-from-library = Odebrat z knihovny…
library-delete-from-disk = ⚠ Odstranit z disku…
library-delete-from-disk-hint = Přesunout originály, sidecary XMP a doprovodné soubory RAW+JPEG do koše systému. Nejde jen o odebrání z katalogu
library-open-hint-video = Přehrát toto video ve výchozím přehrávači systému
library-open-hint-awaited = Zobrazit náhled této fotky
library-open-hint-edit = Upravit tuto fotku
library-no-preview = Žádný náhled
library-missing-codec-heic = { $os ->
    [linux] Fotky HEIC potřebují libheif s dekodérem pro HEVC. Na Fedory nainstalujte libheif-freeworld z RPM Fusion; na Ubuntu a Debianu libheif1 a libheif-plugin-libde265. Poté restartujte aplikaci
    [windows] Fotky HEIC potřebují „HEIF Image Extensions“ a „HEVC Video Extensions“ z Microsoft Store. Poté restartujte aplikaci
    [macos] Fotky HEIC potřebují systémový dekodér HEVC. Poté restartujte aplikaci
   *[other] Fotky HEIC nelze na tomto systému otevřít
}
library-missing-codec-avif = { $os ->
    [linux] Fotky AVIF potřebují libheif s AV1 dekodérem. Nainstalujte libheif a jeho AV1 dekodérový plugin (názvy balíčků se liší podle distribuce). Poté restartujte aplikaci
    [windows] Fotky AVIF potřebují nainstalovaný libheif s AV1 dekodérem. Poté restartujte aplikaci
    [macos] Fotky AVIF potřebují nainstalovaný libheif s AV1 dekodérem. Poté restartujte aplikaci
   *[other] Fotky AVIF potřebují nainstalovaný libheif s AV1 dekodérem. Poté restartujte aplikaci
}
library-missing-codec-jxl = { $os ->
    [linux] Fotky JPEG XL potřebují libjxl. Na Fedory nainstalujte libjxl; na Ubuntu a Debianu libjxl0.7 nebo libjxl0.11. Poté restartujte aplikaci
    [windows] Fotky JPEG XL potřebují libjxl. Nainstalujte knihovnu JPEG XL pro váš operační systém, například pomocí Homebrew na macOS. Poté restartujte aplikaci
    [macos] Fotky JPEG XL potřebují libjxl. Nainstalujte knihovnu JPEG XL pro váš operační systém, například pomocí Homebrew na macOS. Poté restartujte aplikaci
   *[other] Fotky JPEG XL potřebují libjxl. Nainstalujte knihovnu JPEG XL pro váš operační systém, například pomocí Homebrew na macOS. Poté restartujte aplikaci
}
library-missing-codec-webp-decode = { $os ->
    [linux] Fotky WebP potřebují libwebp. Na Fedory nainstalujte libwebp; na Ubuntu a Debianu libwebp7. Poté restartujte aplikaci
    [windows] Fotky WebP potřebují libwebp. Nainstalujte knihovnu WebP pro váš operační systém, například pomocí Homebrew na macOS. Poté restartujte aplikaci
    [macos] Fotky WebP potřebují libwebp. Nainstalujte knihovnu WebP pro váš operační systém, například pomocí Homebrew na macOS. Poté restartujte aplikaci
   *[other] Fotky WebP potřebují libwebp. Nainstalujte knihovnu WebP pro váš operační systém, například pomocí Homebrew na macOS. Poté restartujte aplikaci
}
library-missing-codec-webp-export = { $os ->
    [linux] Export WebP potřebuje libwebp a libwebpmux. Na Fedory nainstalujte libwebp; na Ubuntu a Debianu libwebp7 a libwebpmux3. Poté restartujte aplikaci
    [windows] Export WebP potřebuje libwebp a libwebpmux. Nainstalujte obě knihovny WebP pro váš operační systém, například pomocí Homebrew na macOS. Poté restartujte aplikaci
    [macos] Export WebP potřebuje libwebp a libwebpmux. Nainstalujte obě knihovny WebP pro váš operační systém, například pomocí Homebrew na macOS. Poté restartujte aplikaci
   *[other] Export WebP potřebuje libwebp a libwebpmux. Nainstalujte obě knihovny WebP pro váš operační systém, například pomocí Homebrew na macOS. Poté restartujte aplikaci
}
library-not-for-videos = Toto funguje jen s fotkami. Video přehrajete dvojklikem
library-back-to-grid = Zpět do mřížky (Esc)
library-no-reference-photo = Žádná referenční fotka
library-loading = Načítání…
library-reference = Reference
library-candidate = Kandidát
library-previous-candidate = Předchozí kandidát (šipka doleva)
library-next-candidate = Další kandidát (šipka doprava)
library-right-filename = Vpravo: { $filename }
library-no-photo-selected = Žádná fotka není vybraná
library-back-to-grid-button = Zpět do mřížky
library-previous-photo = Předchozí fotka (šipka doleva)
library-next-photo = Další fotka (šipka doprava)
library-position-of = { $position } z { $total }
library-grid = Mřížka
library-error-compare-preview = Nepodařilo se aktualizovat náhled porovnání: { $technical-details }
library-error-preview-update = Nepodařilo se aktualizovat náhled: { $technical-details }

# Library sidebar: places, folder and keyword trees, and their menus. Node
# names are user content and stay raw. { $shared } is "yes" or "no".
library-watch-folder = Sledovat složku…
library-watch-folder-hint = Importovat nové fotky, jakmile se objeví ve složce, například při focení s připojeným fotoaparátem
library-find-similar = Najít podobné fotky…
library-find-similar-hint = Porovná vzhled právě zobrazených fotek, například pro nalezení menších kopií. Každou fotku přečte jednou, což může trvat dlouho, ale nic se nezmění, dokud nerozhodnete
library-all-photos = Všechny fotky
library-unsorted = V žádné složce
library-projects = Projekty
library-folders = Složky
library-keywords = Klíčová slova
library-projects-empty = Vytvořte projekt, který seskupí soubor prací.
library-folders-empty = Vytvořte složku a přetáhněte na ni fotky.
library-keywords-empty = Vyberte fotky, kterým chcete přidat klíčová slova.
library-project-settings-title = Nastavení projektu
library-default-develop-preset = Výchozí předvolba vyvolání
library-default-develop-preset-hint = Použije se při otevření fotky bez úprav v tomto projektu
library-export-preset = Předvolba exportu
library-export-preset-hint = Použije se při exportu fotek tohoto projektu
library-project-disk-folder = Složka na disku
library-project-disk-folder-hint = Pro soubory tohoto projektu, například nové fotky a exporty. Existující soubory zůstanou na svém místě
library-project-disk-folder-none = Žádná. Vyberte složku, nebo zadejte její cestu
library-project-disk-folder-note = Obsahuje jen soubory. Úpravy, hodnocení a klíčová slova zůstávají v knihovně, takže kopie složky je neobsahuje.
library-project-originals-name = Podsložka pro nové fotky
library-project-exports-name = Podsložka pro exporty
library-project-folder-used = Tato složka patří projektu „{ $project }“, je uvnitř jeho složky, nebo ji obsahuje. Vyberte jinou.
library-project-folder-names = Podsložky potřebují dva různé názvy bez znaků jako / nebo :
library-project-folder-missing = Tato složka a složka kolem ní neexistují, nebo jejich disk není připojený.
library-project-folder-relative = Zadejte úplnou cestu složky.
library-project-folder-on-camera = Tato složka je na fotoaparátu nebo paměťové kartě. Vyberte složku na tomto počítači nebo jiném disku.
library-project-folder-failed = Složku se nepodařilo vytvořit: { $technical-details }
library-project-folder-lost = Složka tohoto projektu tam není. Její disk možná není připojený. Pokud byla přesunuta nebo přejmenována, vyberte její nové místo a uložte: fotky se stejným obsahem se tam znovu najdou.
library-project-all-inside = Všechny fotky tohoto projektu jsou v ní uložené
library-project-elsewhere = Uloženo jinde: { $count } z { $total } fotek
library-show-them = Zobrazit je
library-only-elsewhere = Zobrazují se jen fotky mimo složku projektu na disku
library-show-all-again = Zobrazit vše
library-status-already-in = Už v { $name }
library-status-added-to = { $count ->
    [one] Přidána { $count } fotka
    [few] Přidány { $count } fotky
   *[other] Přidáno { $count } fotek
} do { $name }
library-delete-smart-folder-title = Odstranit inteligentní složku { $name }?
library-delete-smart-folder-text = { $shared ->
    [yes] Všechny fotky zůstanou v knihovně. Už se tu nesynchronizuje, ale zůstává v Hubu a na jiných počítačích. Do zavření Lumenark to můžete vrátit zpět.
   *[no] Všechny fotky zůstanou v knihovně. Do zavření Lumenark to můžete vrátit zpět.
}
library-delete-folder-title = Odstranit složku { $name }?
library-delete-folder-text = { $shared ->
    [yes] Její podsložky se také odstraní. Všechny fotky zůstanou v knihovně. Už se tu nesynchronizuje, ale zůstává v Hubu a na jiných počítačích. Do zavření Lumenark to můžete vrátit zpět.
   *[no] Její podsložky se také odstraní. Všechny fotky zůstanou v knihovně. Do zavření Lumenark to můžete vrátit zpět.
}
library-delete-keyword-title = Odstranit klíčové slovo { $name }?
library-delete-keyword-text = Odstraní se ze všech fotek i s klíčovými slovy uvnitř. Fotky zůstanou v knihovně. Do zavření Lumenark to můžete vrátit zpět.
library-folders-hint = Složky existují jen v Lumenark. Fotka může být v několika z nich a její soubor se nikdy nepřesune
library-keywords-hint = Fotka s klíčovým slovem se najde i podle klíčových slov kolem něj
library-header-menu-hint = Změnit, co je dole vybrané
library-header-menu-disabled-hint = Nejprve dole něco vyberte
library-new-folder-hint = Nová složka
library-new-keyword-hint = Nové klíčové slovo
library-shared-project-locked = Tento sdílený projekt nesmíte měnit
library-shared-project-menu = Sdílený projekt…
library-invite-members = Pozvat a členové…
library-members = Členové…
library-sync-now = Synchronizovat teď
library-stop-sharing = Zastavit sdílení…
library-leave = Opustit…
library-share = Sdílet…
library-edit-rule = Upravit pravidlo
library-project-settings-menu = Nastavení projektu…
library-import-into-folder = Importovat do složky…
library-new-subfolder = Nová podsložka
library-new-keyword-inside = Nové klíčové slovo uvnitř
library-move-to = Přesunout do
library-top-level = Nejvyšší úroveň
library-merge-into = Sloučit do
library-merge-into-hint = Nahradit toto klíčové slovo jiným na všech fotkách
library-delete-menu = Odstranit…
library-none-choice = — žádné —

# Library filter bar and smart-folder rule editing. { $color } is a stable
# app-side key (the canonical catalog value), not translated data.
library-search-hint = Hledat
library-at-least = Alespoň
library-flag-picks = Vybrané
library-flag-none = Bez příznaku
library-flag-rejects = Zamítnuté
library-flag-pick = Vybrat
library-flag-reject = Zamítnout
library-date-from = Od
library-date-to = do
library-any-time = Kdykoli
library-last-days = Posledních { $days } dní
library-any-camera = Jakýkoli fotoaparát
library-any-lens = Jakýkoli objektiv
library-selected-cameras = Fotoaparáty: { $count }
library-selected-lenses = Objektivy: { $count }
library-clear-filter = Vymazat filtr
library-shown-selected = Zobrazeno { $shown } z { $total }, vybráno { $selected }
library-select-all = Vybrat vše
library-select-none = Zrušit výběr
library-save-as-smart-folder = Uložit jako inteligentní složku
library-save-as-smart-folder-hint = Složka, která vždy obsahuje právě zobrazené fotky a nové, které odpovídají
library-rule-of = Pravidlo { $name }:
library-rule-hint = Vlevo vyberte složku nebo klíčové slovo a nahoře filtr.
library-save-rule = Uložit pravidlo
library-save-rule-disabled-hint = Inteligentní složka nemůže být založená na jiné inteligentní složce
library-match-all = Vše
library-match-all-hint = Musí být splněny všechny podmínky (AND)
library-match-any = Některá
library-match-any-hint = Stačí splnit kteroukoli podmínku (OR)
library-photo-size-hint = Velikost fotek
library-second-window-hint = Zobrazit vybranou fotku velkou na jiném monitoru
library-second-window = Druhé okno
library-focus-mode-hint = Zobrazit jen fotku, bez panelů
library-focus-mode = Režim soustředění
library-select-photo-first = Nejprve vyberte fotku
library-compare = Porovnat
library-compare-hint = Porovnat dvě fotky vedle sebe
library-loupe = Lupa
library-loupe-hint = Zobrazit vybranou fotku velkou
library-grid-hint = Zobrazit malé fotky
library-date-hint = Rok-měsíc-den
library-color-label = { $color ->
    [red] Červená
    [orange] Oranžová
    [yellow] Žlutá
    [green] Zelená
    [blue] Modrá
    [purple] Fialová
   *[magenta] Purpurová
}

# Library details panel. Keyword paths and file names are user content.
library-select-photo-hint = Vyberte fotku, abyste ji ohodnotili nebo přidali do složek.
library-double-click-hint = Dvojklikem fotku upravíte, video přehrajete.
library-edits-menu-button = Úpravy ⏷
library-folders-menu-button = Složky ⏷
library-shared-no-edit = Některé z těchto fotek sdílených projektů nesmíte upravovat.
library-suggest-keywords = Navrhnout klíčová slova
library-suggest-keywords-hint = Nechat AI najít klíčová slova pro vybrané fotky
library-file-missing = Soubor chybí
library-file = Soubor
library-jpeg = JPEG
library-taken = Pořízeno
library-size = Velikost
# An example of a keyword below another one.
library-keyword-example-hint = Místa/Itálie
library-keyword-remove-hint = { $path }{ "\u000A" }Kliknutím odeberete
library-keyword-removable = { $name } ✖
library-keyword-removable-count = { $name } ({ $count }) ✖
library-new-folder-button = + Nová složka
library-remove-from-folder = Odebrat z této složky
library-remove-from-folder-hint = Fotka zůstane v knihovně a ve svých dalších složkách

# Library capture-time dialog. Dates, offsets, and zone names are raw values;
# EXIF and XMP are technical tokens.
library-capture-time-title = Změna času pořízení: { $count ->
    [one] { $count } fotka
    [few] { $count } fotky
   *[other] { $count } fotek
}
library-capture-time-originals-stay = Původní soubory zůstanou beze změny.
library-capture-time-local-unchanged = Místní hodnoty data a času zůstanou beze změny.
library-unknown = Neznámé
library-new-utc-offset = Nový posun UTC: { $offset }
library-capture-time-restore-original = Obnovit původní hodnotu souboru včetně posunu a zóny.
library-capture-time-offset-error = Zadejte posun jako +02:00 nebo -05:30, nebo nechte prázdné
library-capture-time-exact-error = Zadejte datum a čas jako 2025-12-31 18:30:00
library-reset-to-original = Obnovit původní
library-move-by-amount = Posunout o hodnotu
library-move-by-amount-hint = Například po cestě se špatným časovým pásmem
library-later = Později
library-earlier = Dříve
library-days = Dny
library-hours = Hodiny
library-minutes = Minuty
library-seconds = Sekundy
library-exact-time-of-photo = Zadejte přesný čas fotky
library-exact-time-hint = Například hodin na fotce, nebo z jiného fotoaparátu
library-others-move-same = Ostatní se posunou o stejnou hodnotu.
library-year-month-day-hours-minutes = Rok-měsíc-den hodiny:minuty
library-change-utc-offset = Změnit posun UTC
library-change-utc-offset-hint = Například +02:00 nebo -05:30. Pojmenované zóny se nepřevádějí.
library-offset-empty-hint = Nechte prázdné, když je posun neznámý. Místní časy zůstanou beze změny.
library-same-offset-all = Stejný posun se použije na každou vybranou fotku.
library-previous-photo-hint = Předchozí fotka
library-next-photo-hint = Další fotka
library-photo = Fotka
library-now = Nyní
library-new = Nové
library-stays-as-it-is = Zůstává beze změny
library-and-more = A další: { $count }
library-no-time-to-change = Bez času ke změně, takže zůstanou beze změny: { $count ->
    [one] { $count } fotka
    [few] { $count } fotky
   *[other] { $count } fotek
}
library-status-capture-time-changed = Čas pořízení změněn: { $count ->
    [one] { $count } fotka
    [few] { $count } fotky
   *[other] { $count } fotek
}
library-status-capture-time-offset-changed = Posun času pořízení změněn: { $count ->
    [one] { $count } fotka
    [few] { $count } fotky
   *[other] { $count } fotek
}
library-status-capture-time-reset = Čas pořízení obnoven: { $count ->
    [one] { $count } fotka
    [few] { $count } fotky
   *[other] { $count } fotek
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
        [estimated] odhadnuto podle úpravy souboru
        [edited] upraveno
       *[legacy] starší záznam
    }
    [offset-provenance] { $time } — { $offset }, { $provenance-kind ->
        [none] { "" }
        [exif] EXIF
        [xmp] XMP
        [estimated] odhadnuto podle úpravy souboru
        [edited] upraveno
       *[legacy] starší záznam
    }
    [zone-provenance] { $time } — { $zone }, { $provenance-kind ->
        [none] { "" }
        [exif] EXIF
        [xmp] XMP
        [estimated] odhadnuto podle úpravy souboru
        [edited] upraveno
       *[legacy] starší záznam
    }
   *[offset-zone-provenance] { $time } — { $offset }, { $zone }, { $provenance-kind ->
        [none] { "" }
        [exif] EXIF
        [xmp] XMP
        [estimated] odhadnuto podle úpravy souboru
        [edited] upraveno
       *[legacy] starší záznam
    }
}

# Library comment thread. Author names and comment bodies are user content.
library-comments = Komentáře
library-comments-multiple = Komentáře se upravují po jedné fotce. Vyberte jednu fotku, abyste její komentáře četli a psali.
library-comments-video = Videa v této verzi nemají komentáře.
library-no-comments-yet = Zatím žádné komentáře.
library-comment-signed-hint = Nové komentáře jsou podepsané „{ $author }“. Jméno změňte v nastavení Spolupráce.
library-write-comment = Napsat komentář
library-delete-comment-question = Odstranit tento komentář?
library-status-comment-added = Komentář přidán
library-status-comment-saved = Komentář uložen
library-status-comment-deleted = Komentář odstraněn

# Library description and custom-field editors. { $field } and { $name } are
# stable keys or raw user content; custom field labels are user content.
library-description-field = { $field ->
    [title] Název
    [caption] Popisek
    [creator] Autor
   *[copyright] Autorská práva
}
library-description-field-in-text = { $field ->
    [title] název
    [caption] popisek
    [creator] autor
   *[copyright] autorská práva
}
library-gps-location-in-text = GPS poloha
library-custom-field = Vlastní pole
library-custom-field-in-text = „{ $name }“
library-remove-field-hint = Odebrat { $field }
library-status-description-changed = { $field-kind ->
    [fixed] { $field ->
        [title] Název
        [caption] Popisek
        [creator] Autor
        [location] GPS
       *[copyright] Autorská práva
    }
    [custom] { $name }
   *[custom-missing] Vlastní pole
} — změna: { $count ->
    [one] { $count } fotka
    [few] { $count } fotky
   *[other] { $count } fotek
}
library-remove-field-question = Odebrat { $field } u { $count ->
    [one] { $count } fotky
    [few] { $count } fotek
   *[other] { $count } fotek
}?
library-replace-field-question = Nahradit { $field } u { $count ->
    [one] { $count } fotky
    [few] { $count } fotek
   *[other] { $count } fotek
}?
library-description-question-text = Některé z nich už jeden mají.
library-fill-creator-copyright = Vyplnit autora a autorská práva
library-fill-creator-copyright-hint = Použít texty z nastavení tam, kde chybí
library-status-creator-copyright-changed = Změna autora a autorských práv: { $count ->
    [one] { $count } fotka
    [few] { $count } fotky
   *[other] { $count } fotek
}
library-custom-fields-button = Vlastní pole…
library-custom-fields-hint = Přidat pole pro další informace, například klienta nebo číslo zakázky
library-fill-in-menu = Vyplnit ⏷
library-fill-in-hint = Použít šablonu pro vlastní pole, která zatím nemají hodnotu
library-status-template-nothing = { $name }: nebylo co vyplnit
library-status-template-changed = { $name } — změna: { $count ->
    [one] { $count } fotka
    [few] { $count } fotky
   *[other] { $count } fotek
}
library-error-gps-location = Toto není GPS poloha: použijte stupně jako 48.505, 2.26
library-different-values = Různé hodnoty
library-location-hint = Jako 48.505, 2.26
library-error-find-photos-without-metadata = Nepodařilo se najít fotky bez metadat: { $technical-details }
library-error-read-photos-metadata = Nepodařilo se přečíst metadata fotek: { $technical-details }
library-template-added-hint = Přidáno importovaným fotkám, které nemají autora ani autorská práva.
library-your-name-hint = Vaše jméno
library-copyright-hint = © { "{year}" } Vaše jméno
library-year-hint = { "{year}" } je rok, ve kterém byla fotka pořízena.

# Library photo merging. { $kind } and { $projection } are stable app-side
# keys; file names are raw values.
library-merge-to-hdr = Sloučit do HDR…
library-merge-to-hdr-hint = Vytvoří jednu fotku z RAW fotek stejné scény s různými expozicemi. Má detaily ve světlých i tmavých částech a lze ji upravovat jako RAW fotku
library-merge-to-panorama = Sloučit do panorámy…
library-merge-to-panorama-hint = Vytvoří jednu širokou fotku z překrývajících se RAW fotek. Lze ji upravovat jako RAW fotku
library-status-merge-wait = Počkejte, až se ostatní fotky sloučí
library-status-merge-select-two = Vyberte alespoň dvě různé fotky
library-merge-title = Sloučit { $count ->
    [one] { $count } fotku
    [few] { $count } fotky
   *[other] { $count } fotek
} do { $kind ->
    [hdr] HDR
   *[panorama] panorámy
}
library-merge-saved-as = Uloží se jako soubor DNG vedle fotek. Ty zůstanou beze změny.
library-merge-problem-raw-only = Sloučit lze jen RAW fotky
library-merge-problem-too-many = Vyberte nejvýše { $max } fotek
library-merge-problem-cameras = Fotky jsou z různých fotoaparátů
library-status-merging = Slučování fotek…
library-status-merging-stopped = Slučování bylo zastaveno
library-error-merge = Nepodařilo se sloučit fotky: { $technical-details }
library-merge-progress = Slučování fotek
library-hdr-description = Nová fotka vypadá jako ta se střední expozicí, ale zachovává detaily ve světlých i tmavých částech. Ve Vyvolání snižte Expozici a zvyšte Stíny, abyste je ukázali.
library-hdr-align = Zarovnat fotky
library-hdr-align-hint = Pro fotky pořízené bez stativu
library-hdr-remove-movement = Odstranit pohyb
library-hdr-remove-movement-hint = Použije jen jednu fotku, kde se něco pohnulo, například osoby nebo listí
library-panorama-description = Fotky se musí překrývat, nejlépe o třetinu, a být pořízené ze stejného místa. Jejich pořadí nehraje roli.
library-projection = Projekce
library-projection-name = { $projection ->
    [automatic] Automatická
    [perspective] Perspektiva
    [cylinder] Válec
   *[sphere] Koule
}
library-projection-hint = { $projection ->
    [automatic] Vybere projekci podle toho, co fotky ukazují
    [perspective] Všechny přímé linie zůstanou přímé. Pro úzké pohledy
    [cylinder] Svislé linie zůstanou přímé. Pro široké pohledy
   *[sphere] Pro pohledy široké i vysoké, až do všech stran
}
library-panorama-crop = Oříznout prázdné okraje
library-panorama-crop-hint = Okraje panorámy nejsou rovné. Bez tohoto jsou části kolem ní černé
library-status-merged = Sloučeno do { $name }{ $not-aligned-kind ->
    [zero] { "" }
   *[nonzero] { ". " }{ $not-aligned ->
        [one] { $not-aligned } fotku
        [few] { $not-aligned } fotky
       *[other] { $not-aligned } fotek
    } se nepodařilo zarovnat
}

# Library missing-file search. Paths and reasons are raw values. { $state } is
# "stopped" or "finished"; the *-kind arguments are "zero" or "nonzero".
library-find-missing-file = Najít chybějící soubor…
library-find-missing-file-hint = Vyberte, kde soubor teď je. Najdou se i další chybějící fotky, které byly přesunuty stejně
library-search-folder-button = Prohledat složku na chybějící soubory…
library-search-folder-hint = Hledá všechny chybějící soubory knihovny ve složce a jejích podsložkách, podle názvu a obsahu
library-missing-files = Chybějící soubory: { $count }
library-missing-files-hint = Jejich soubory byly přesunuty, přejmenovány nebo odstraněny, nebo jejich disk není připojený
library-show-only-these = Zobrazit jen tyto
library-status-wait-search-import = Počkejte, až se dokončí aktuální hledání nebo import
library-status-looking-for-missing = Hledání chybějících souborů…
library-error-check-files = Nepodařilo se zkontrolovat soubory: { $technical-details }
library-error-no-file-found = Žádný soubor se znovu nenašel: { $technical-details }
library-stop-search = Zastavit hledání
library-progress-of = { $done } z { $total }
library-status-search-result = { $state ->
    [stopped] Hledání zastaveno
   *[finished] Hledání dokončeno
}: { $found ->
    [one] { $found } fotka nalezena znovu
    [few] { $found } fotky nalezeny znovu
   *[other] { $found } fotek nalezeno znovu
}{ $companions-kind ->
    [zero] { "" }
   *[nonzero] { ", " }JPEG u RAW fotek: { $companions }
}{ $missing-kind ->
    [zero] { "" }
   *[nonzero] { ", " }stále chybí: { $missing }
}{ $failed-kind ->
    [zero] { "" }
   *[nonzero] { ", " }nepřečteno: { $failed }
}{ $details-kind ->
    [zero] { "" }
   *[nonzero] { ": " }{ $technical-details }
}
library-find-file-dialog-title = Najít { $name }
library-search-folder-dialog-title = Prohledat složku na chybějící soubory

# Library RAW+JPEG pairs.
library-combine-pairs = Kombinovat RAW a JPEG
library-combine-pairs-hint = Vybrané RAW a JPEG nebo HEIC fotky se stejným názvem se stanou jednou fotkou, pokud jsou ve stejné složce nebo byly pořízené ve stejnou dobu. Soubory zůstanou na svém místě
library-separate-pairs = Oddělit RAW a JPEG
library-separate-pairs-hint = JPEG se stane samostatnou fotkou se stejnými metadaty, ale bez úprav
library-error-find-pairs = Nepodařilo se najít páry RAW a JPEG: { $technical-details }
library-status-pairs-not-combined-copies = Nekombinováno, protože JPEG má virtuální kopie. Nejprve je odstraňte
library-status-pairs-none-selected = Nejsou vybrané žádné RAW a JPEG fotky se stejným názvem
library-status-pairs-combined = Sloučení RAW a JPEG: { $count ->
    [one] { $count } fotka
    [few] { $count } fotky
   *[other] { $count } fotek
}
library-error-combine-pairs = Nepodařilo se kombinovat RAW a JPEG: { $technical-details }
library-pair-question-title = Kombinace RAW a JPEG: { $count ->
    [one] { $count } fotka
    [few] { $count } fotky
   *[other] { $count } fotek
}?
library-pair-question-text = RAW a JPEG fotka mají různá hodnocení, štítky, příznaky nebo texty, nebo JPEG má úpravy. Které chcete ponechat? Klíčová slova a složky obou se zachovají.
action-combine = Kombinovat
library-pair-raw-choice = Ty z RAW fotky
library-pair-raw-hint = Úpravy JPEG fotky se odstraní. Nelze to vrátit zpět.
library-pair-jpeg-choice = Ty z JPEG fotky
library-pair-jpeg-hint = Pokud má úpravy, nahradí jimi úpravy RAW fotky, které zůstanou v historii. Na RAW fotce mohou vypadat jinak.
library-error-separate-pairs = Nepodařilo se oddělit RAW a JPEG: { $technical-details }
library-status-pairs-separated = Oddělení RAW a JPEG: { $count ->
    [one] { $count } fotka
    [few] { $count } fotky
   *[other] { $count } fotek
}{ $failed-kind ->
    [zero] { "" }
   *[nonzero] { ", " }selhalo: { $failed }
}{ $details-kind ->
    [zero] { "" }
   *[nonzero] { ": " }{ $technical-details }
}

# Library similar-photo search and review. { $state } is "stopped", "no-new",
# "none", or "found"; { $choice } is "skip", "replace", or "keep-both"; the
# *-kind and sep-* arguments are stable app-side keys.
library-status-looking-for-similar = Hledání podobných fotek…
library-error-find-similar = Nepodařilo se najít podobné fotky: { $technical-details }
library-similar-photos-button = Podobné fotky: { $count ->
    [one] { $count } skupina
    [few] { $count } skupiny
   *[other] { $count } skupin
}…
library-show-kept-button = Zobrazit { $count ->
    [one] { $count } dříve uchovanou fotku
    [few] { $count } dříve uchované fotky
   *[other] { $count } dříve uchovaných fotek
}…
library-show-kept-hint = Rozhodněte znovu o podobných fotkách, které jste chtěli ponechat
library-similar-stop-hint = Fotky, které už byly porovnány, se příště znovu nečtou
library-similar-progress-hint = Hledání podobných fotek
library-status-similar-found = { $state ->
    [stopped] Hledání podobných fotek zastaveno. Další pokračuje odtud
    [no-new] Žádné nové podobné fotky mezi { $count ->
        [one] { $count } fotkou
        [few] { $count } fotkami
       *[other] { $count } fotkami
    }
    [none] Žádné podobné fotky mezi { $count ->
        [one] { $count } fotkou
        [few] { $count } fotkami
       *[other] { $count } fotkami
    }
   *[found] { $groups ->
        [one] { $groups } skupina
        [few] { $groups } skupiny
       *[other] { $groups } skupin
    } podobných fotek mezi { $count ->
        [one] { $count } fotkou
        [few] { $count } fotkami
       *[other] { $count } fotkami
    }
}{ $kept-kind ->
    [zero] { "" }
   *[nonzero] { ", " }dříve uchováno: { $kept }
}{ $left-out-kind ->
    [zero] { "" }
   *[nonzero] { ", " }nelze porovnat: { $left-out }
}
library-similar-choice-name = { $choice ->
    [skip] Odstranit
    [replace] Nahradit
   *[keep-both] Ponechat obě
}
library-similar-choice-description = { $choice ->
    [skip] Ponechat jen fotku vlevo
    [replace] Soubor pravé fotky, úpravy levé
   *[keep-both] Obě zůstanou a znovu se nenajdou spolu
}
library-similar-choice-key-hint = { $choice ->
    [skip] Pravá fotka se při použití odstraní z knihovny.
    [replace] Levá fotka si ponechá vše kromě souboru. Záznam vpravo se odstraní se svými úpravami. Předchozí soubor zůstane na disku.
   *[keep-both] Dokud jedna z nich nedostane jiný soubor.
} Také klávesa { $number }
library-similar-choice-disabled-hint = Soubor RAW a jiný formát se nemohou navzájem nahradit, a totéž platí pro fotky složené ze souboru RAW a JPEG
library-similar-kept-before = Dříve uchováno
library-similar-undecided = Nerozhodnuto
library-similar-stays = Zůstává
library-similar-similar = Podobné
library-similar-better-hint = Zůstane místo fotky vlevo a o té rozhodnete později
library-similar-remove-rest = Odstranit zbytek
library-similar-remove-rest-hint = Odstranit všechny fotky této skupiny, o kterých jste nerozhodli. Nic se nestane, dokud volby nepoužijete
library-similar-measuring = Porovnávání ostrosti…
library-similar-undecided-count = Nerozhodnuto: { $count }
library-similar-apply = Použít volby
library-similar-apply-confirm = Použít volby…
library-similar-apply-disabled-hint = Zatím nejsou žádné volby. Nerozhodnuté fotky zůstanou
library-similar-decisions-summary = Odstranit: { $removed } · Nahradit: { $replaced } · Ponechat: { $kept }
library-status-similar-applied = Podobné fotky: { $replaced-kind ->
    [zero] { "" }
   *[nonzero] nahrazeno: { $replaced }
}{ $removed-kind ->
    [zero] { "" }
   *[nonzero] { $sep-removed ->
        [yes] { ", " }
       *[no] { "" }
    }odstraněno: { $removed }
}{ $kept-kind ->
    [zero] { "" }
   *[nonzero] { $sep-kept ->
        [yes] { ", " }
       *[no] { "" }
    }ponecháno: { $kept }
}
library-similar-question-text = { $replaced-kind ->
    [zero] { "" }
   *[nonzero] { $replaced ->
        [one] { $replaced } fotka použije jiný soubor a zachová úpravy.
        [few] { $replaced } fotky použijí jiný soubor a zachovají úpravy.
       *[other] { $replaced } fotek použije jiný soubor a zachová úpravy.
    }
}{ $removed-kind ->
    [zero] { "" }
   *[nonzero] { $sep-removed ->
        [yes] { " " }
       *[no] { "" }
    }{ $removed ->
        [one] { $removed } fotka bude odstraněna i s virtuálními kopiemi, úpravami, hodnocením a klíčovými slovy.
        [few] { $removed } fotky budou odstraněny i s virtuálními kopiemi, úpravami, hodnocením a klíčovými slovy.
       *[other] { $removed } fotek bude odstraněno i s virtuálními kopiemi, úpravami, hodnocením a klíčovými slovy.
    }
}{ $kept-kind ->
    [zero] { "" }
   *[nonzero] { $sep-kept ->
        [yes] { " " }
       *[no] { "" }
    }{ $kept ->
        [one] { $kept } fotka zůstane zachována a znovu se nenajde jako podobná.
        [few] { $kept } fotky zůstanou zachovány a znovu se nenajdou jako podobné.
       *[other] { $kept } fotek zůstane zachováno a znovu se nenajde jako podobné.
    }
}
library-similar-close-question = Zavřít a nepoužít { $count ->
    [one] { $count } volbu
    [few] { $count } volby
   *[other] { $count } voleb
}?
library-similar-close-text = Všechny fotky zůstanou beze změny.
action-close = Zavřít
library-similar-apply-question = Použít { $count ->
    [one] { $count } volbu
    [few] { $count } volby
   *[other] { $count } voleb
}?
action-apply = Použít
library-similar-undo-hint = Do zavření Lumenark to můžete vrátit zpět.
library-similar-undo-hover-hint = Do zavření Lumenark to můžete vrátit zpět
library-similar-show-kept-button = Zobrazit dříve uchované: { $count }…
library-similar-show-kept-hint = Hledat znovu, včetně podobných fotek, které jste chtěli ponechat
library-similar-keep-files = Ponechat odstraněné soubory na disku
library-similar-trash-files = Přesunout odstraněné soubory do koše
library-similar-trash-warning = ⚠ Originály, sidecary XMP a JPEG soubory RAW fotek opustí své složky. Nelze to vrátit zpět a později nelze vrátit ani dřívější změny knihovny
library-status-similar-wait-loaded = Počkejte, až se obě fotky načtou, a zkuste to znovu
library-error-similar-save-edits = Nic se nezměnilo, protože uložení úprav selhalo: { $technical-details }
library-similar-all-photos = Všechny fotky
library-similar-all-photos-hint = Zpět na všechny fotky (Esc)
library-similar-group-of = Skupina { $group } z { $groups }, { $count ->
    [one] { $count } fotka
    [few] { $count } fotky
   *[other] { $count } fotek
}
library-similar-identical = Soubory jsou identické
library-similar-look-alike = Vypadají podobně. Může to být kopie, nebo jiná fotka stejného objektu
library-similar-not-compared = Neporovnáno: { $count ->
    [one] { $count } fotka
    [few] { $count } fotky
   *[other] { $count } fotek
}
library-similar-missing-files = Chybějící soubory: { $count }
library-similar-not-read = Nepřečteno
library-similar-apply-first = Nejprve použijte své volby
library-similar-video = Video

# Library undo and redo. { $step } is the stable LibraryStepKind key; { $verb } and
# { $travel } are the stable keys "undo" or "redo".
library-undo = Zpět
library-redo = Vpřed
library-undo-hint = { $travel ->
    [undo] Zpět
   *[redo] Vpřed
}: { $step ->
    [add-to-folder] Přidání do složky
    [remove-from-folder] Odebrání ze složky
    [create-folder] Vytvoření složky
    [create-smart-folder] Vytvoření inteligentní složky
    [create-project] Vytvoření projektu
    [project-settings] Nastavení projektu
    [change-smart-folder] Změna inteligentní složky
    [move-folder] Přesun složky
    [rename-folder] Přejmenování složky
    [delete-folder] Odstranění složky
    [add-keyword] Přidání klíčového slova
    [create-keyword] Vytvoření klíčového slova
    [remove-keyword] Odebrání klíčového slova
    [rename-keyword] Přejmenování klíčového slova
    [move-keyword] Přesun klíčového slova
    [merge-keywords] Sloučení klíčových slov
    [delete-keyword] Odstranění klíčového slova
    [custom-field] Vlastní pole
    [metadata-template] Šablona metadat
    [remove-from-library] Odebrání z knihovny
    [resolve-similar] Rozhodování o podobných fotkách
    [rating] Hodnocení
    [label] Štítek
    [flag] Příznak
    [title] Název
    [caption] Popisek
    [creator] Autor
    [copyright] Autorská práva
    [location] Poloha
    [creator-and-copyright] Autor a autorská práva
    [capture-time] Čas pořízení
    [capture-time-offset] Posun času pořízení
    [import] Import
   *[reset-capture-time] Obnovení času pořízení
}
library-nothing-to-undo = { $travel ->
    [undo] Není co vrátit
   *[redo] Není co znovu provést
}
library-status-nothing-to-travel = { $travel ->
    [undo] V knihovně není co vrátit
   *[redo] V knihovně není co znovu provést
}
library-status-travel = { $verb ->
    [undo] Vráceno
   *[redo] Znovu provedeno
}: { $step ->
    [add-to-folder] Přidání do složky
    [remove-from-folder] Odebrání ze složky
    [create-folder] Vytvoření složky
    [create-smart-folder] Vytvoření inteligentní složky
    [create-project] Vytvoření projektu
    [project-settings] Nastavení projektu
    [change-smart-folder] Změna inteligentní složky
    [move-folder] Přesun složky
    [rename-folder] Přejmenování složky
    [delete-folder] Odstranění složky
    [add-keyword] Přidání klíčového slova
    [create-keyword] Vytvoření klíčového slova
    [remove-keyword] Odebrání klíčového slova
    [rename-keyword] Přejmenování klíčového slova
    [move-keyword] Přesun klíčového slova
    [merge-keywords] Sloučení klíčových slov
    [delete-keyword] Odstranění klíčového slova
    [custom-field] Vlastní pole
    [metadata-template] Šablona metadat
    [remove-from-library] Odebrání z knihovny
    [resolve-similar] Rozhodování o podobných fotkách
    [rating] Hodnocení
    [label] Štítek
    [flag] Příznak
    [title] Název
    [caption] Popisek
    [creator] Autor
    [copyright] Autorská práva
    [location] Poloha
    [creator-and-copyright] Autor a autorská práva
    [capture-time] Čas pořízení
    [capture-time-offset] Posun času pořízení
    [import] Import
   *[reset-capture-time] Obnovení času pořízení
}{ $count-kind ->
    [nodes] { "" }
    [nothing] { ", " }už nic není ke změně
   *[count] { ", " }{ $count ->
        [one] { $count } fotka
        [few] { $count } fotky
       *[other] { $count } fotek
    }
}

# Library removal and trash. Paths and reasons are raw values. { $note-kind } is
# "zero", "told", or "told-and-deleted".
library-undo-import-question = Vrátit import { $count ->
    [one] { $count } fotky
    [few] { $count } fotek
   *[other] { $count } fotek
}?
library-undo-import-text = Odeberou se z knihovny se vším, co jste od importu změnili. Jejich soubory zůstanou na disku a fotky, které knihovna měla předtím, zůstanou beze změny. Dokud v knihovně nezměníte něco jiného nebo Lumenark nezavřete, vrátí příkaz Vpřed vše zpět.{ $note-kind ->
    [zero] { "" }
    [told] { " " }Ostatním se sdíleným projektem se oznámí a jejich soubory také zůstanou.
   *[told-and-deleted] { " " }Ostatním se sdíleným projektem se oznámí a soubory, které dostali, se přesunou do jejich koše.
}
library-undo-import-confirm = Vrátit import
library-undo-import-decline = Ponechat fotky
library-remove-question = Odebrat { $count ->
    [one] { $count } fotku
    [few] { $count } fotky
   *[other] { $count } fotek
} z knihovny?
library-remove-text = Jejich úpravy, hodnocení a klíčová slova se odstraní. Do zavření Lumenark to můžete vrátit zpět. Soubory zůstanou na disku. Pokud chcete fotky skrýt jen tady, odeberte je raději ze složky.{ $note-kind ->
    [zero] { "" }
    [told] { " " }Ostatním se sdíleným projektem se oznámí a jejich soubory také zůstanou.
   *[told-and-deleted] { " " }Ostatním se sdíleným projektem se oznámí a soubory, které dostali, se přesunou do jejich koše.
}
library-remove-confirm = Odebrat z knihovny
library-status-removed-from-library = Odebráno z knihovny: { $count ->
    [one] { $count } fotka
    [few] { $count } fotky
   *[other] { $count } fotek
}
library-error-save-edits = Nepodařilo se uložit úpravy: { $technical-details }
library-trash-question = Přesunout { $count ->
    [one] { $count } fotku
    [few] { $count } fotky
   *[other] { $count } fotek
} do koše?
library-trash-text = Původní fotky, existující sidecary XMP (obě konvence pojmenování) a doprovodné soubory RAW+JPEG se svými sidecary se přesunou do koše operačního systému, ne trvale se vymažou. Po úspěšném přesunu všech souborů fotky se odstraní její záznamy v katalogu, úpravy, hodnocení a klíčová slova. Sdílené originály s nevybranými virtuálními kopiemi se přeskočí. Pokud jsou aktivní importy, sledované složky, exporty, zápis sidecarů nebo načítání fotek, Lumenark vás požádá, abyste počkali a zkusili to znovu. Lumenark tuto akci nemůže vrátit zpět a vymaže historii Zpět/Vpřed v knihovně. Pokud se některý soubor nepřesune, dřívější soubory už možná v koši jsou; hlášení je vypíše. Obnovte je přes operační systém a importujte znovu{ $note-kind ->
    [zero] { "" }
    [told] { " " }Ostatním se sdíleným projektem se oznámí a jejich soubory také zůstanou.
   *[told-and-deleted] { " " }Ostatním se sdíleným projektem se oznámí a soubory, které dostali, se přesunou do jejich koše.
}
action-move-to-trash = Přesunout do koše
library-trash-warning = ⚠ Soubory opustí své aktuální složky. Jde o něco jiného než odebrání jen z katalogu
library-error-trash-save-edits = Soubory se nepřesunuly, protože uložení úprav selhalo: { $technical-details }
library-error-files-not-moved-busy = Soubory se nepřesunuly: Počkejte, až skončí importy, sledované složky, exporty, zápis sidecarů a načítání fotek, a zkuste to znovu
library-status-trash = { $removed-kind ->
    [zero] Z knihovny nebyly odstraněny žádné fotky
   *[nonzero] Přesunuto do koše: { $removed ->
        [one] { $removed } fotka
        [few] { $removed } fotky
       *[other] { $removed } fotek
    }
}{ $failed-kind ->
    [zero] { " (" }soubory: { $files }{ ")" }
   *[nonzero] { "; " }selhalo: { $failed ->
        [one] { $failed } fotka
        [few] { $failed } fotky
       *[other] { $failed } fotek
    }
}{ $details-kind ->
    [zero] { "" }
   *[nonzero] { ": " }{ $problem-kind ->
        [refresh-failed] Soubory byly přesunuty, ale obnovení knihovny selhalo: { $technical-details }
        [recheck-photo-failed] Fotku nebylo možné před zpracováním znovu zkontrolovat: { $technical-details }
        [changed-before-processing] Katalog nebo soubory se změnily před zpracováním. Jeho záznamy byly ponechány; akci koše opakujte
        [catalog-changed-during-move] Katalog se změnil během přesouvání souborů. Jeho záznamy byly ponechány; další soubory se nepřesunuly
        [recheck-catalog-failed] Katalog nebylo možné během přesouvání souborů znovu zkontrolovat: { $technical-details }. Jeho záznamy byly ponechány; další soubory se nepřesunuly
        [move-failed] Soubor { $problem-path } nebylo možné přesunout do koše: { $technical-details }
        [catalog-changed-retry] Katalog se změnil během přesouvání souborů. Jeho záznamy byly ponechány; akci koše opakujte
        [catalog-remove-failed] Soubory byly přesunuty do koše, ale odstranění záznamů katalogu selhalo: { $technical-details }
        [same-file-as-companion] Originál a jeho doprovodný soubor jsou stejný soubor
        [compare-companion-failed] Originál a jeho doprovodný soubor nebylo možné porovnat: { $technical-details }
        [inspect-sidecars-failed] Sidecary pro { $problem-path } nebylo možné prohlédnout: { $technical-details }
        [sidecar-cataloged-as-photo] Sidecar { $problem-path } je také katalogizován jako fotka { $problem-other }
        [check-sidecar-cataloged-failed] Nebylo možné zkontrolovat, zda je sidecar { $problem-path } katalogizován: { $technical-details }
        [check-sidecar-ownership-failed] Nebylo možné zkontrolovat vlastnictví sidecaru pro { $problem-path }: { $technical-details }
        [sidecar-shared] Sidecar { $problem-path } používá také { $problem-other }; vyberte každou fotku, která ho sdílí
        [file-shared] { $problem-path } používá také { $problem-other } (ID katalogu { $problem-catalog-id }). Před přesunem do koše vyberte každou virtuální kopii a referenci
        [not-regular-file] { $problem-path } není běžný soubor
        [file-missing] { $problem-path } chybí
        [file-inaccessible] K { $problem-path } nelze přistoupit: { $technical-details }
        [check-shared-failed] Nebylo možné zkontrolovat, zda je { $problem-path } sdílený: { $technical-details }
        [duplicate-path-in-plan] { $problem-path } má v plánu odstranění více než jednu cestu; pro dotčené jednotky se nepřesunul žádný soubor
        [same-file-check-failed] Nebylo možné zkontrolovat, zda jsou { $problem-path } a { $problem-other } stejný soubor: { $technical-details }; pro dotčené jednotky se nepřesunul žádný soubor
       *[raw] { $technical-details }
    }
}
library-trash-report-title = ⚠ Akce koše vyžaduje pozornost
library-trash-report-text = Fotky, které selhaly, zůstanou v knihovně. Už přesunuté soubory jsou v koši systému a Lumenark je nemůže vrátit zpět
library-trash-failure = { $path }{ "\u000A" }Technické podrobnosti: { $problem-kind ->
    [refresh-failed] Soubory byly přesunuty, ale obnovení knihovny selhalo: { $technical-details }
    [recheck-photo-failed] Fotku nebylo možné před zpracováním znovu zkontrolovat: { $technical-details }
    [changed-before-processing] Katalog nebo soubory se změnily před zpracováním. Jeho záznamy byly ponechány; akci koše opakujte
    [catalog-changed-during-move] Katalog se změnil během přesouvání souborů. Jeho záznamy byly ponechány; další soubory se nepřesunuly
    [recheck-catalog-failed] Katalog nebylo možné během přesouvání souborů znovu zkontrolovat: { $technical-details }. Jeho záznamy byly ponechány; další soubory se nepřesunuly
    [move-failed] Soubor { $problem-path } nebylo možné přesunout do koše: { $technical-details }
    [catalog-changed-retry] Katalog se změnil během přesouvání souborů. Jeho záznamy byly ponechány; akci koše opakujte
    [catalog-remove-failed] Soubory byly přesunuty do koše, ale odstranění záznamů katalogu selhalo: { $technical-details }
    [same-file-as-companion] Originál a jeho doprovodný soubor jsou stejný soubor
    [compare-companion-failed] Originál a jeho doprovodný soubor nebylo možné porovnat: { $technical-details }
    [inspect-sidecars-failed] Sidecary pro { $problem-path } nebylo možné prohlédnout: { $technical-details }
    [sidecar-cataloged-as-photo] Sidecar { $problem-path } je také katalogizován jako fotka { $problem-other }
    [check-sidecar-cataloged-failed] Nebylo možné zkontrolovat, zda je sidecar { $problem-path } katalogizován: { $technical-details }
    [check-sidecar-ownership-failed] Nebylo možné zkontrolovat vlastnictví sidecaru pro { $problem-path }: { $technical-details }
    [sidecar-shared] Sidecar { $problem-path } používá také { $problem-other }; vyberte každou fotku, která ho sdílí
    [file-shared] { $problem-path } používá také { $problem-other } (ID katalogu { $problem-catalog-id }). Před přesunem do koše vyberte každou virtuální kopii a referenci
    [not-regular-file] { $problem-path } není běžný soubor
    [file-missing] { $problem-path } chybí
    [file-inaccessible] K { $problem-path } nelze přistoupit: { $technical-details }
    [check-shared-failed] Nebylo možné zkontrolovat, zda je { $problem-path } sdílený: { $technical-details }
    [duplicate-path-in-plan] { $problem-path } má v plánu odstranění více než jednu cestu; pro dotčené jednotky se nepřesunul žádný soubor
    [same-file-check-failed] Nebylo možné zkontrolovat, zda jsou { $problem-path } a { $problem-other } stejný soubor: { $technical-details }; pro dotčené jednotky se nepřesunul žádný soubor
   *[raw] { $technical-details }
}{ $moved-kind ->
    [zero] { "" }
   *[nonzero] { "\u000A" }Už přesunuto do koše:{ $moved }
}
library-trash-see-report = Zobrazit hlášení
# problem-kind is a stable TrashProblem key; problem-path, problem-other, and
# problem-catalog-id are raw payloads; technical-details is the raw OS or
# service diagnostic. The "Technical details: " prefix matches the previous
# TechnicalDetails wrapper used at the refresh-error display site.
trash-problem-text = Technické podrobnosti: { $problem-kind ->
    [refresh-failed] Soubory byly přesunuty, ale obnovení knihovny selhalo: { $technical-details }
    [recheck-photo-failed] Fotku nebylo možné před zpracováním znovu zkontrolovat: { $technical-details }
    [changed-before-processing] Katalog nebo soubory se změnily před zpracováním. Jeho záznamy byly ponechány; akci koše opakujte
    [catalog-changed-during-move] Katalog se změnil během přesouvání souborů. Jeho záznamy byly ponechány; další soubory se nepřesunuly
    [recheck-catalog-failed] Katalog nebylo možné během přesouvání souborů znovu zkontrolovat: { $technical-details }. Jeho záznamy byly ponechány; další soubory se nepřesunuly
    [move-failed] Soubor { $problem-path } nebylo možné přesunout do koše: { $technical-details }
    [catalog-changed-retry] Katalog se změnil během přesouvání souborů. Jeho záznamy byly ponechány; akci koše opakujte
    [catalog-remove-failed] Soubory byly přesunuty do koše, ale odstranění záznamů katalogu selhalo: { $technical-details }
    [same-file-as-companion] Originál a jeho doprovodný soubor jsou stejný soubor
    [compare-companion-failed] Originál a jeho doprovodný soubor nebylo možné porovnat: { $technical-details }
    [inspect-sidecars-failed] Sidecary pro { $problem-path } nebylo možné prohlédnout: { $technical-details }
    [sidecar-cataloged-as-photo] Sidecar { $problem-path } je také katalogizován jako fotka { $problem-other }
    [check-sidecar-cataloged-failed] Nebylo možné zkontrolovat, zda je sidecar { $problem-path } katalogizován: { $technical-details }
    [check-sidecar-ownership-failed] Nebylo možné zkontrolovat vlastnictví sidecaru pro { $problem-path }: { $technical-details }
    [sidecar-shared] Sidecar { $problem-path } používá také { $problem-other }; vyberte každou fotku, která ho sdílí
    [file-shared] { $problem-path } používá také { $problem-other } (ID katalogu { $problem-catalog-id }). Před přesunem do koše vyberte každou virtuální kopii a referenci
    [not-regular-file] { $problem-path } není běžný soubor
    [file-missing] { $problem-path } chybí
    [file-inaccessible] K { $problem-path } nelze přistoupit: { $technical-details }
    [check-shared-failed] Nebylo možné zkontrolovat, zda je { $problem-path } sdílený: { $technical-details }
    [duplicate-path-in-plan] { $problem-path } má v plánu odstranění více než jednu cestu; pro dotčené jednotky se nepřesunul žádný soubor
    [same-file-check-failed] Nebylo možné zkontrolovat, zda jsou { $problem-path } a { $problem-other } stejný soubor: { $technical-details }; pro dotčené jednotky se nepřesunul žádný soubor
   *[raw] { $technical-details }
}

# Library sidecar writing and re-import. Paths, property names, values, and
# reasons are raw. The *-kind arguments are "zero" or "nonzero".
library-save-sidecars = Uložit úpravy a metadata do sidecaru
library-save-sidecars-hint = Vytvoří nebo aktualizuje soubor XMP vedle každé fotky. Jiné aplikace z něj mohou číst hodnocení, klíčová slova, názvy a další. Úpravy jsou zahrnuté, ale rozumí jim jen Lumenark
library-reimport-sidecars = Znovu importovat metadata ze sidecaru…
library-error-find-sidecar-changes = Nepodařilo se najít změny sidecarů: { $technical-details }
library-error-write-sidecars = Nepodařilo se zapsat sidecary: { $technical-details }
library-status-sidecars-not-written = { $count ->
    [one] { $count } sidecar nebyl zapsán, viz nastavení
    [few] { $count } sidecary nebyly zapsány, viz nastavení
   *[other] { $count } sidecarů nebylo zapsáno, viz nastavení
}{ $details-kind ->
    [zero] { "" }
   *[nonzero] { ": " }{ $technical-details }
}
library-status-sidecars-unread = { $count ->
    [one] { $count } sidecar s jinými metadaty nebyl přepsán, viz nastavení
    [few] { $count } sidecary s jinými metadaty nebyly přepsány, viz nastavení
   *[other] { $count } sidecarů s jinými metadaty nebylo přepsáno, viz nastavení
}
library-error-sidecars-save-edits = Sidecary nebyly uloženy, protože uložení úprav selhalo: { $technical-details }
library-status-saving-sidecars = Ukládání sidecarů…
library-error-save-sidecars = Nepodařilo se uložit sidecary: { $technical-details }
library-status-sidecars-saved = Sidecary: uloženo { $saved }{ $empty-kind ->
    [zero] { "" }
   *[nonzero] { ", " }bez čeho ukládat: { $empty }
}{ $copies-kind ->
    [zero] { "" }
   *[nonzero] { ", " }neuloženo, virtuální kopie nemají sidecar: { $copies }
}{ $unread-kind ->
    [zero] { "" }
   *[nonzero] { ", " }s jinými metadaty nepřepsáno: { $unread }
}{ $failed-kind ->
    [zero] { "" }
   *[nonzero] { ", " }selhalo: { $failed }
}{ $details-kind ->
    [zero] { "" }
   *[nonzero] { ": " }{ $technical-details }
}
library-overwrite-question = Přepsat sidecary u { $count ->
    [one] { $count } fotky
    [few] { $count } fotek
   *[other] { $count } fotek
}?
library-overwrite-text = Tyto soubory obsahují hodnocení, klíčová slova, názvy nebo úpravy, které nejsou v knihovně. Tyto standardní hodnoty se mohou při přepsání souborů ztratit. Abyste je zachovali, zrušte to a nejprve znovu importujte metadata. Úpravy jiných aplikací zůstanou v souborech. Neznámé nebo novější komentáře přepisování stále blokují; importujte je výslovně znovu, aby se vlákna sloučila.
action-overwrite = Přepsat
library-error-overwrite-sidecars = Nepodařilo se přepsat sidecary: { $technical-details }
library-overwrite-sidecars-question = Přepsat sidecary?
library-overwrite-sidecars-text = Hodnocení, klíčová slova, názvy a další standardní hodnoty, které existují jen v těchto souborech, se mohou ztratit. Úpravy jiných aplikací zůstanou v souborech. Neznámé nebo novější komentáře přepisování stále blokují a vyžadují výslovný opětovný import, aby se vlákna sloučila.
library-reimport-question = Znovu importovat metadata ze sidecarů?
library-reimport-text = Standardní metadata v knihovně, jako hodnocení a klíčová slova, se nahradí těmi ze sidecarů XMP. Nelze to vrátit zpět. Úpravy se nahradí jen tehdy, když je zapsal Lumenark, a zůstanou v historii. Komentáře se sloučí podle stabilního ID a revize místo nahrazení; nečitelné obálky komentářů se nahlásí a neimportují se částečně.
action-reimport = Znovu importovat
library-reimport-preview-question = Znovu importovat { $count ->
    [one] { $count } fotku
    [few] { $count } fotky
   *[other] { $count } fotek
}?
library-reimport-preview-text = Tímto opětovným importem se nahradí standardní i vlastní metadata. Komentáře se sloučí podle stabilního ID a revize, takže záznamy jedinečné pro jednu stranu přežijí; nečitelná obálka se nahlásí bez částečného importu jejích záznamů. Projděte cizí mapování vyvolání a všechny problémy kompatibility. Potvrzená cizí mapování změní jen odpovídající globální ovládací prvky; nesouvisející úpravy vyvolání a cizí XMP se zachovají.
library-error-preview-reimport = Nepodařilo se zobrazit náhled opětovného importu: { $technical-details }
library-error-reimport = Nepodařilo se znovu importovat metadata: { $technical-details }
library-status-reimport = Metadata: znovu importováno { $replaced }{ $without-kind ->
    [zero] { "" }
   *[nonzero] { ", " }bez sidecaru: { $without }
}{ $orphaned-kind ->
    [zero] { "" }
   *[nonzero] { ", " }bez úprav, které patří odstraněné kopii: { $orphaned }
}{ $developed-kind ->
    [zero] { "" }
   *[nonzero] { ", " }cizí mapování vyvolání: { $developed }
}{ $comments-kind ->
    [zero] { "" }
   *[nonzero] { ", " }s neimportovanými komentáři: { $comments }
}{ $failed-kind ->
    [zero] { "" }
   *[nonzero] { ", " }selhalo: { $failed }
}{ $details-kind ->
    [zero] { "" }
   *[nonzero] { ": " }{ $technical-details }
}
library-sidecar-native-graph = Nativní graf Lumenark má přednost před cizími nastaveními.
library-sidecar-custom-metadata = Vlastní metadata
library-sidecar-custom-metadata-issue = { $field }: { $kind ->
    [invalid-envelope] Neplatná obálka vlastních metadat
    [unsupported-version] Nepodporovaná verze vlastních metadat
    [invalid-definition] Neplatná definice vlastního pole
    [unsupported-definition] Nepodporovaná definice vlastního pole
    [definition-conflict] Konfliktní definice vlastního pole
    [duplicate-field] Duplicitní vlastní pole
   *[invalid-value] Neplatná hodnota vlastního pole
}
library-sidecar-comments-not-imported = Komentáře neimportovány: { $reason }
library-sidecar-assumed-process = předpokládaný Process 2012
library-sidecar-unknown-process = neznámý
library-sidecar-mapping-summary = { $source } — mapování v{ $mapping-version }, proces { $process }. Mapování parametrů není zárukou shody pixelů.
library-sidecar-not-read = Sidecary nepřečteny
library-sidecar-settings-text = Zapisovat sidecary XMP vedle fotek
library-sidecar-settings-hint = Jiné aplikace z nich mohou číst hodnocení, klíčová slova, názvy a další. Úpravy jsou zahrnuté, ale rozumí jim jen Lumenark. Vytvoří se také soubory pro fotky, které už v knihovně jsou.
library-sidecar-naming = Názvy nových souborů
library-sidecar-naming-with-extension = photo.cr3.xmp (darktable, digiKam)
library-sidecar-naming-without-extension = photo.xmp (Lightroom, Capture One)
library-sidecar-writing = Zápis sidecarů…
library-sidecar-missing-photos = { $count ->
    [one] { $count } fotka nebyla nalezena. Připojte její disk, abyste zapsali sidecary.
    [few] { $count } fotky nebyly nalezeny. Připojte jejich disk, abyste zapsali sidecary.
   *[other] { $count } fotek nebylo nalezeno. Připojte jejich disk, abyste zapsali sidecary.
}
library-sidecar-not-written = Nezapsáno
library-sidecar-unread-title = Obsahují metadata, která nejsou v knihovně
library-sidecar-unread-hint = Abyste je zachovali, vyberte fotky v knihovně a znovu importujte jejich metadata.
action-try-again = Zkusit znovu
library-sidecar-overwrite = Přepsat…

# Library gallery feedback. Author and gallery names are user content.
library-feedback-new = Nová zpětná vazba z galerií: { $count ->
    [one] { $count } fotka
    [few] { $count } fotky
   *[other] { $count } fotek
}
library-error-feedback-ask = Nepodařilo se požádat o zpětnou vazbu galerií: { $technical-details }
library-error-feedback-store = Nepodařilo se uložit změnu: { $technical-details }
library-status-feedback-hidden = Návštěvníci ji už nevidí
library-status-feedback-shown = Návštěvníci ji znovu vidí
library-error-feedback-change-visible = Nepodařilo se změnit, co návštěvníci vidí: { $technical-details }
library-error-feedback-change-visible-not-found = Nepodařilo se změnit, co návštěvníci vidí: Hub to nemohl provést: Hub to nezná
library-status-feedback-one-new = Jeden nový komentář nebo hodnocení ve vašich galeriích
library-status-feedback-new = Nové komentáře nebo hodnocení ve vašich galeriích: { $count }
library-error-feedback-store-gallery = Nepodařilo se uložit zpětnou vazbu galerie: { $technical-details }
library-error-feedback-read = Nepodařilo se přečíst zpětnou vazbu galerií: { $technical-details }
library-error-feedback-store-seen = Nepodařilo se uložit, co jste viděli: { $technical-details }
library-status-feedback-busy = Lumenark se ptá Hubu. Zkuste to za chvíli znovu
library-status-feedback-connect-hub = Nejprve se připojte k Hubu, v Nastavení na stránce Spolupráce
library-feedback-from-galleries = Z galerií
library-feedback-average = ★ { $average }, návštěvníků: { $count }
action-use = Použít
library-feedback-use-hint = Dejte fotce totéž sami
library-feedback-used-hint = Fotka to má od vás stejné
library-feedback-visitor = Návštěvník
library-feedback-author-hint = „{ $author }“, návštěvník galerie „{ $gallery }“, { $time }
library-feedback-new-badge = Nové
library-feedback-gallery = Galerie „{ $gallery }“
library-feedback-hidden = Skryté
action-show-again = Zobrazit znovu
library-feedback-show-again-hint = Všichni návštěvníci galerie ji znovu vidí
action-hide = Skrýt
library-feedback-hide-hint = Žádný návštěvník galerie ji už nevidí

# Library shared projects. Project, member, and author names are user content;
# { $problem } and { $reason } are raw service diagnostics. { $rights } is a
# stable app-side key; the *-kind arguments are stable app-side keys.
library-status-shared-no-access = K „{ $name }“ už nemáte přístup. Na tomto počítači zůstane, dokud ho neodstraníte
library-status-received-changes = Přijaté změny: { $count ->
    [one] { $count } fotka
    [few] { $count } fotky
   *[other] { $count } fotek
} v „{ $name }“
library-status-removed-for-everyone = Někdo odstranil { $count ->
    [one] { $count } fotku
    [few] { $count } fotky
   *[other] { $count } fotek
} pro všechny. Soubory jsou v koši
library-error-read-shared-projects = Nepodařilo se přečíst sdílené projekty: { $technical-details }
library-error-shared-not-synced = Sdílené projekty nejsou synchronizované: { $technical-details }
library-shared-removed-by = Odstranění této fotky ze sdíleného projektu — { $by }
library-shared-removed-note = Na tomto počítači je stále. Co s ní uděláte, se ostatním neposílá.
library-shared-removed-hint = Její sdílené úpravy, hodnocení a popisy byly resetovány
library-shared-bring-back = Vrátit úpravy
library-shared-remove-here = Odstranit i zde…
library-shared-newer-edits = Někdo upravil tuto fotku novější verzí Lumenark. Aktualizujte Lumenark, abyste ji viděli. Do té doby zůstanou vaše úpravy na tomto počítači.
library-error-bring-edits-back = Nepodařilo se vrátit úpravy: { $technical-details }
library-status-edits-back = Úpravy jsou zpět. V historii je můžete vrátit
library-shared-limits-view = Tuto fotku sdíleného projektu můžete jen prohlížet. Chcete-li ji upravit, vytvořte virtuální kopii, kterou ostatní nevidí, nebo požádejte vlastníka projektu o oprávnění.
library-shared-limits-comment = Tuto fotku sdíleného projektu můžete komentovat a hodnotit. Chcete-li ji upravit, vytvořte virtuální kopii, kterou ostatní nevidí, nebo požádejte vlastníka projektu o oprávnění.
library-note-for-others-delete =  Ostatním se sdíleným projektem se oznámí a soubory, které dostali, se přesunou do jejich koše.
library-note-for-others-keep =  Ostatním se sdíleným projektem se oznámí a jejich soubory také zůstanou.
library-error-retry-sync = Nepodařilo se to zkusit znovu: { $technical-details }
library-sign-synced = Sdíleno, synchronizováno
library-sign-busy = Sdíleno, synchronizuje se
library-sign-off = Sdíleno, offline
library-sign-attention = Sdíleno, vyžaduje pozornost
library-sign-ended = K tomuto projektu už nemáte přístup. Na tomto počítači zůstane, dokud ho neodstraníte
library-sign-conflict-one = Vy i někdo jiný jste změnili stejnou hodnotu. Kliknutím rozhodněte
library-sign-conflicts = Vy i ostatní jste změnili stejné hodnoty: { $count }. Kliknutím rozhodněte
library-sign-refused = { $count ->
    [one] Hub nepřijal jednu změnu
    [few] Hub nepřijal { $count } změny
   *[other] Hub nepřijal { $count } změn
}
library-sign-too-new = Někdo upravil fotky novější verzí Lumenark. Aktualizujte ji, abyste je viděli
library-sign-hub-off = Lumenark Hub je vypnutý, nebo je tento projekt na jiném{ $waiting-kind ->
    [zero] { "" }
    [one] { ". Jedna fotka nebo složka čeká na odeslání" }
   *[many] { ". " }Na odeslání čekají fotky nebo složky: { $waiting }
}
library-sign-problem = { $problem }{ $waiting-kind ->
    [zero] { "" }
    [one] { ". Jedna fotka nebo složka čeká na odeslání" }
   *[many] { ". " }Na odeslání čekají fotky nebo složky: { $waiting }
}
library-sign-trash-problem = Někdo odstranil fotky pro všechny, ale { $problem-kind ->
    [refresh-failed] Soubory byly přesunuty, ale obnovení knihovny selhalo: { $technical-details }
    [recheck-photo-failed] Fotku nebylo možné před zpracováním znovu zkontrolovat: { $technical-details }
    [changed-before-processing] Katalog nebo soubory se změnily před zpracováním. Jeho záznamy byly ponechány; akci koše opakujte
    [catalog-changed-during-move] Katalog se změnil během přesouvání souborů. Jeho záznamy byly ponechány; další soubory se nepřesunuly
    [recheck-catalog-failed] Katalog nebylo možné během přesouvání souborů znovu zkontrolovat: { $technical-details }. Jeho záznamy byly ponechány; další soubory se nepřesunuly
    [move-failed] Soubor { $problem-path } nebylo možné přesunout do koše: { $technical-details }
    [catalog-changed-retry] Katalog se změnil během přesouvání souborů. Jeho záznamy byly ponechány; akci koše opakujte
    [catalog-remove-failed] Soubory byly přesunuty do koše, ale odstranění záznamů katalogu selhalo: { $technical-details }
    [same-file-as-companion] Originál a jeho doprovodný soubor jsou stejný soubor
    [compare-companion-failed] Originál a jeho doprovodný soubor nebylo možné porovnat: { $technical-details }
    [inspect-sidecars-failed] Sidecary pro { $problem-path } nebylo možné prohlédnout: { $technical-details }
    [sidecar-cataloged-as-photo] Sidecar { $problem-path } je také katalogizován jako fotka { $problem-other }
    [check-sidecar-cataloged-failed] Nebylo možné zkontrolovat, zda je sidecar { $problem-path } katalogizován: { $technical-details }
    [check-sidecar-ownership-failed] Nebylo možné zkontrolovat vlastnictví sidecaru pro { $problem-path }: { $technical-details }
    [sidecar-shared] Sidecar { $problem-path } používá také { $problem-other }; vyberte každou fotku, která ho sdílí
    [file-shared] { $problem-path } používá také { $problem-other } (ID katalogu { $problem-catalog-id }). Před přesunem do koše vyberte každou virtuální kopii a referenci
    [not-regular-file] { $problem-path } není běžný soubor
    [file-missing] { $problem-path } chybí
    [file-inaccessible] K { $problem-path } nelze přistoupit: { $technical-details }
    [check-shared-failed] Nebylo možné zkontrolovat, zda je { $problem-path } sdílený: { $technical-details }
    [duplicate-path-in-plan] { $problem-path } má v plánu odstranění více než jednu cestu; pro dotčené jednotky se nepřesunul žádný soubor
    [same-file-check-failed] Nebylo možné zkontrolovat, zda jsou { $problem-path } a { $problem-other } stejný soubor: { $technical-details }; pro dotčené jednotky se nepřesunul žádný soubor
   *[raw] { $technical-details }
}
library-sign-waiting-files = Sdíleno. Čeká se na soubory: { $count ->
    [one] { $count } fotka
    [few] { $count } fotky
   *[other] { $count } fotek
} z jiného počítače
library-sign-synced-time = Sdíleno. Vše je synchronizováno{ $time-kind ->
    [zero] { "" }
   *[nonzero] { ", naposledy " }{ $time }
}
library-sign-syncing = Sdíleno. Synchronizuje se{ $waiting-kind ->
    [zero] { "" }
    [one] { ". Jedna fotka nebo složka čeká na odeslání" }
   *[many] { ". " }Na odeslání čekají fotky nebo složky: { $waiting }
}

# Library awaited-photo previews.
library-awaited-video-short = Není na tomto počítači
library-awaited-video-long = Toto video je na jiném počítači. V tomto projektu se sdílejí jen náhledy fotek
library-awaited-no-file-short = Soubor tu zatím není
library-awaited-no-file-long = Soubor je na jiném počítači. Dorazí, až tam bude Lumenark otevřený
library-awaited-outdated-short = Čeká se na nový náhled
library-awaited-outdated-long = Někdo upravil tuto fotku po vytvoření náhledu. Nový dorazí, až bude Lumenark otevřený na počítači s originálem
library-awaited-preview-short = Náhled
library-awaited-preview-original-long = Originál je na cestě. Fotku můžete upravit, až bude tady
library-awaited-preview-only-long = V tomto projektu se sdílejí jen náhledy. Fotku můžete hodnotit a popisovat, ale ne upravovat

# Library shared-projects window. { $rights } and { $field } are stable
# app-side keys.
library-rights-name = { $rights ->
    [owner] Vaše
    [edit] Můžete upravovat
    [comment-and-rate] Můžete komentovat a hodnotit
   *[view] Můžete prohlížet
}
library-connect-hub = Nejprve se připojte k Hubu, v Nastavení na stránce Spolupráce
library-connect-hub-page = Nejprve se připojte k Hubu, v Nastavení na stránce Spolupráce.
library-shared-projects-title = Sdílené projekty
library-shared-on-this-computer = Na tomto počítači
library-shared-none-can-share = Žádné. Projekt sdílíte volbou „Sdílet…“ v jeho nabídce.
library-shared-none-cannot-share = Žádné. Chcete-li se projektu účastnit, zadejte kód pozvánky.
library-waiting-for-hub = Čekání na Hub…
library-shared-too-large = { $count ->
    [one] { $count } fotka
    [few] { $count } fotky
   *[other] { $count } fotek
} nelze odeslat, protože Hub nepřijímá soubory této velikosti
library-shared-show-photos = Zobrazit fotky
library-shared-decide = Rozhodnout…
library-shared-delete-received = Odstranit přijaté soubory…
library-shared-keep-normal = Ponechat jako běžný projekt…
library-shared-keep-only-here = Ponechat jen zde
library-shared-keep-only-here-hint = Neposílat změny, které Hub nepřijal. Ostatní je nevidí
library-shared-only-in-hub = Jen v Hubu
library-shared-none-other = Žádné. Projekty, které sdílíte nebo ke kterým se připojíte na jiném počítači, se zobrazí zde.
library-shared-add-to-computer = Přidat na tento počítač
library-shared-join-with-code = Připojit se s kódem
library-shared-code-hint = Kód pozvánky
library-shared-join = Připojit se
library-share-question = Sdílet „{ $name }“?
library-share-question-text = { $count ->
    [one] { $count } fotka se svými úpravami, hodnocením, klíčovými slovy, popisy, polohami a komentáři odešle
    [few] { $count } fotky se svými úpravami, hodnocením, klíčovými slovy, popisy, polohami a komentáři odešlou
   *[other] { $count } fotek se svými úpravami, hodnocením, klíčovými slovy, popisy, polohami a komentáři odešle
} na { $server } a později i změny. Kdokoli tento Hub provozuje, je může vidět.
library-share-send-originals = Odeslat původní soubory
library-share-originals-hint = Ostatní mohou fotky upravovat a hned vidět všechny úpravy.
library-share-previews-hint = Ostatní dostanou jen menší obrázky, které mohou hodnotit a popisovat.
library-share-files-hint = Soubory se odesílají, dokud je Lumenark na tomto počítači otevřený.
action-share = Sdílet
library-stop-sharing-question = Zastavit sdílení?
library-stop-sharing-text = Stane se z něj běžný projekt na tomto počítači se všemi fotkami a úpravami. Změny, které ještě nebyly odeslány, zůstanou jen zde.{ $without-kind ->
    [zero] { "" }
   *[nonzero] { "\u000A\u000A" }Originály { $without ->
        [one] { $without } fotky
        [few] { $without } fotek
       *[other] { $without } fotek
    } nejsou na tomto počítači. Už nedorazí a potom už k nim nebude náhled.
}
library-stop-sharing-accept = Zastavit sdílení
library-stop-for-everybody = Pro všechny
library-stop-for-everybody-hint = Ostatní si ponechají, co mají, ale nedostanou další změny.
library-leave-question = Opustit projekt?
library-leave-text = Už nedostanete žádné změny, na žádném ze svých počítačů. Vlastník vás může znovu pozvat. Vaše změny, které ještě nebyly odeslány, zůstanou jen zde.
action-leave = Opustit
library-leave-delete-received = Odstranit přijaté soubory
library-leave-delete-hint = Soubory ostatních se přesunou do koše a jejich fotky a vaše úpravy je se odstraní z knihovny. V Lumenark to nelze vrátit zpět. Fotky, které jste přidali, zůstanou.
library-leave-keep-hint = Stane se z něj běžný projekt na tomto počítači se všemi fotkami a úpravami.
library-delete-received-question = Odstranit přijaté soubory?
library-delete-received-text = Soubory { $count ->
    [one] { $count } fotky
    [few] { $count } fotek
   *[other] { $count } fotek
} od ostatních se přesunou do koše. Fotky a vaše úpravy je se odstraní z knihovny. V Lumenark to nelze vrátit zpět. Fotky, které jste přidali, zůstanou.
library-keep-normal-question = Ponechat jako běžný projekt?
library-keep-normal-text = Všechny fotky a úpravy zůstanou. Už není propojený se sdíleným projektem.
action-keep = Ponechat
library-status-project-shared = „{ $name }“ je sdílený
library-error-share-project = Nepodařilo se projekt sdílet: { $technical-details }
library-status-project-not-shared = Projekt už na tomto počítači není sdílený
library-error-stop-sharing = Nepodařilo se zastavit sdílení: { $technical-details }
library-status-project-already-here = Tento projekt už na tomto počítači je
library-status-receiving-project = Příjem „{ $name }“
library-error-add-project = Nepodařilo se projekt přidat: { $technical-details }
library-error-leave-project = Nepodařilo se projekt opustit: { $technical-details }
library-status-moving-received-files = Přesouvání přijatých souborů do koše…
library-error-delete-received-files = Nepodařilo se odstranit přijaté soubory: { $technical-details }
library-error-received-not-deleted = { $count ->
    [one] { $count } fotku se nepodařilo odstranit, zůstává v knihovně:
    [few] { $count } fotky se nepodařilo odstranit, zůstávají v knihovně:
   *[other] { $count } fotek se nepodařilo odstranit, zůstává v knihovně:
} { $problem-kind ->
    [refresh-failed] Soubory byly přesunuty, ale obnovení knihovny selhalo: { $technical-details }
    [recheck-photo-failed] Fotku nebylo možné před zpracováním znovu zkontrolovat: { $technical-details }
    [changed-before-processing] Katalog nebo soubory se změnily před zpracováním. Jeho záznamy byly ponechány; akci koše opakujte
    [catalog-changed-during-move] Katalog se změnil během přesouvání souborů. Jeho záznamy byly ponechány; další soubory se nepřesunuly
    [recheck-catalog-failed] Katalog nebylo možné během přesouvání souborů znovu zkontrolovat: { $technical-details }. Jeho záznamy byly ponechány; další soubory se nepřesunuly
    [move-failed] Soubor { $problem-path } nebylo možné přesunout do koše: { $technical-details }
    [catalog-changed-retry] Katalog se změnil během přesouvání souborů. Jeho záznamy byly ponechány; akci koše opakujte
    [catalog-remove-failed] Soubory byly přesunuty do koše, ale odstranění záznamů katalogu selhalo: { $technical-details }
    [same-file-as-companion] Originál a jeho doprovodný soubor jsou stejný soubor
    [compare-companion-failed] Originál a jeho doprovodný soubor nebylo možné porovnat: { $technical-details }
    [inspect-sidecars-failed] Sidecary pro { $problem-path } nebylo možné prohlédnout: { $technical-details }
    [sidecar-cataloged-as-photo] Sidecar { $problem-path } je také katalogizován jako fotka { $problem-other }
    [check-sidecar-cataloged-failed] Nebylo možné zkontrolovat, zda je sidecar { $problem-path } katalogizován: { $technical-details }
    [check-sidecar-ownership-failed] Nebylo možné zkontrolovat vlastnictví sidecaru pro { $problem-path }: { $technical-details }
    [sidecar-shared] Sidecar { $problem-path } používá také { $problem-other }; vyberte každou fotku, která ho sdílí
    [file-shared] { $problem-path } používá také { $problem-other } (ID katalogu { $problem-catalog-id }). Před přesunem do koše vyberte každou virtuální kopii a referenci
    [not-regular-file] { $problem-path } není běžný soubor
    [file-missing] { $problem-path } chybí
    [file-inaccessible] K { $problem-path } nelze přistoupit: { $technical-details }
    [check-shared-failed] Nebylo možné zkontrolovat, zda je { $problem-path } sdílený: { $technical-details }
    [duplicate-path-in-plan] { $problem-path } má v plánu odstranění více než jednu cestu; pro dotčené jednotky se nepřesunul žádný soubor
    [same-file-check-failed] Nebylo možné zkontrolovat, zda jsou { $problem-path } a { $problem-other } stejný soubor: { $technical-details }; pro dotčené jednotky se nepřesunul žádný soubor
   *[raw] { $technical-details }
}
library-status-removed-others = Odstraněno od ostatních: { $count ->
    [one] { $count } fotka
    [few] { $count } fotky
   *[other] { $count } fotek
} z tohoto počítače
library-status-changes-stay-here = Tyto změny zůstanou jen na tomto počítači
library-error-keep-changes = Nepodařilo se zachovat změny: { $technical-details }
library-error-store-project-settings = Nepodařilo se uložit nastavení projektu: { $technical-details }
library-member-rights = { $rights ->
    [view] Prohlížení
    [comment-and-rate] Komentování a hodnocení
    [edit] Úpravy
   *[owner] Vlastník
}
library-member-rights-hint = { $rights ->
    [view] Vidí fotky se všemi úpravami a dostanou soubory.
    [comment-and-rate] Mohou také psát komentáře, dávat hvězdičky a nastavovat barevné štítky.
   *[edit] Mohou měnit vše a také přidávat a odstraňovat fotky.
}
library-members-owner-only = Lidi může pozvat a odstranit jen vlastník projektu.
library-members-delete-files = Odstranit soubory pro všechny
library-members-delete-files-hint = Pokud někdo odstraní fotku z projektu, soubor, který ostatní dostali, se přesune do jejich koše. Soubory, které si sami přidali, vždy zůstanou, a stejně tak fotky se změnami, které ještě nebyly odeslány. Bez tohoto se přijaté soubory nikdy neodstraní.
library-members-header = Členové
action-refresh = Obnovit
library-members-nobody = Nikdo jiný nemá přístup.
library-members-since = od { $date }
library-members-remove = Odstranit…
library-members-invite = Pozvat někoho
library-members-no-permissions = Tato verze Hubu nemá oprávnění, takže všichni, které pozvete, mohou měnit vše. Aktualizujte Hub, abyste mohli vybrat, co smí dělat.
library-members-they-can = Mohou
library-members-create-code = Vytvořit kód
library-members-invitation-text = Pro jednu osobu, s oprávněním „{ $rights }“. Platnost ještě { $minutes } min.
library-members-invitation-hint = Potřebují také adresu Hubu. Obojí zadají v Nastavení na stránce Spolupráce, nebo jen kód v „Sdílených projektech“, pokud už tento Hub používají.
library-members-title = Lidé v „{ $name }“
library-members-remove-question = Odstranit { $name } z projektu?
library-members-remove-text = Už nedostanou žádné změny, na žádném ze svých počítačů. Soubory a úpravy, které už dostali, jim zůstanou a nikdo je nemůže vzít zpět.
library-conflict-field = { $field ->
    [edits] Úpravy
    [rating] Hodnocení
    [color] Barevný štítek
    [flag] Příznak
    [title] Název
    [caption] Popisek
    [creator] Autor
    [copyright] Autorská práva
    [location] Poloha
    [capture-time] Čas pořízení
    [custom] Vlastní pole
    [name] Název
   *[value] Hodnota
}
library-conflict-value-none = Žádná
library-conflict-value-rating = { $value } z 5 hvězd
library-conflict-value-rejected = Zamítnuto
library-conflict-value-picked = Vybráno
library-conflict-value-removed = Odstraněno
library-conflicts-title = Změněno vámi i ostatními
library-conflicts-text = Vy i někdo jiný jste ve stejnou dobu změnili tyto hodnoty. Vaše fotky si ponechají vaše hodnoty, dokud nerozhodnete, a ostatní si ponechají své.
library-conflicts-keep-mine = Ponechat všechny mé…
library-conflicts-use-theirs = Použít všechny jejich…
library-conflicts-field-of = { $field } u { $name }
library-conflicts-you = Vy
library-conflicts-keep-mine-button = Ponechat mé
library-conflicts-use-theirs-button = Použít jejich
library-conflicts-use-all-question = Použít hodnoty ostatních: { $count }?
library-conflicts-keep-all-question = Ponechat vaše hodnoty: { $count }?
library-conflicts-use-all-text = Vaše se nahradí. Vaše úpravy zůstanou v historii fotek, ale vaše hodnocení, štítky a popisy nelze vrátit.
library-conflicts-keep-all-text = Nahradí hodnoty ostatních na všech počítačích. Úpravy zůstanou v historii fotek.
library-conflicts-use-for-all = Použít pro všechny
library-error-read-conflicts = Nepodařilo se přečíst, o čem máte rozhodnout: { $technical-details }
library-error-store-decision = Nepodařilo se uložit vaše rozhodnutí: { $technical-details }

# Import progress, reports, views, and history merged from the parent branch.
import-summary = { $state ->
    [pending] Import nebyl spuštěn
    [running] Import běží
    [interrupted] Import byl přerušen
    [failed] Import selhal
    [cancelled] Import zastaven
   *[completed] Import dokončen
}: přidáno { $added }{ $combined-kind ->
    [zero] { "" }
   *[nonzero] { ", " }JPEG sloučen s RAW: { $combined }
}{ $duplicates-kind ->
    [zero] { "" }
   *[nonzero] { ", " }už v knihovně: { $duplicates }
}{ $found-again-kind ->
    [zero] { "" }
   *[nonzero] { ", " }znovu nalezeno: { $found-again }
}{ $replaced-kind ->
    [zero] { "" }
   *[nonzero] { ", " }nahrazeno: { $replaced }
}{ $with-sidecar-kind ->
    [zero] { "" }
   *[nonzero] { ", " }s XMP sidecarem: { $with-sidecar }
}{ $unsupported-kind ->
    [zero] { "" }
   *[nonzero] { ", " }v jiných formátech přeskočeno: { $unsupported }
}{ $failed-kind ->
    [zero] { "" }
   *[nonzero] { ", " }selhalo: { $failed }
}{ $not-removed-kind ->
    [zero] { "" }
   *[nonzero] { ", " }neodstraněno ze zdroje: { $not-removed }
}{ $developed-kind ->
    [zero] { "" }
   *[nonzero] { ", " }s cizími mapováními vyvolání: { $developed }
}{ $left-kind ->
    [zero] { "" }
   *[nonzero] { ", " }zbývá: { $left }
}

import-report-title = Hlášení importu

import-report-not-imported = Neimportováno

import-report-not-removed = Importováno, ale stále na fotoaparátu nebo kartě

import-report-failed-sidecars = Importováno bez XMP sidecaru

import-report-comment-issues = Importováno bez komentářů (standardní metadata zůstala zachována)

import-report-foreign-edits-title = Byly nalezeny úpravy jiných aplikací

import-report-foreign-edits-description = Podporovaná globální pole se importují, když je to možné. Cizí XMP zůstane v souborech.

import-report-foreign-edit-count = { $name }: { $count ->
    [one] { $count } fotka
    [few] { $count } fotky
   *[other] { $count } fotek
}

import-report-develop-title = Kompatibilita cizího vyvolání

import-report-develop-summary = { $image } — { $source } (mapování v{ $mapping-version }, proces { $process-kind ->
    [version] { $process }
    [assumed-2012] předpokládaný Process 2012
   *[unknown] neznámý
})

import-report-develop-counts = { $mapped } mapováno, { $changed } změněno; { $applied ->
    [applied] použito
   *[not-applied] nepoužito
}

status-importing-photos = Importování fotek…

status-import-stopping = Zastavování…

import-action-stop = Zastavit import
import-stop-question = Zastavit tento import?
import-stop-text = Hotovo je { $done } z { $total } souborů. Fotky, které už jsou importované, zůstanou v knihovně a se zbytkem můžete pokračovat později. Import pokračuje, dokud nerozhodnete.
import-stop-decline = Pokračovat v importu

import-progress = { $done } z { $total }

import-job-problem = { $state ->
    [pending] Import nebyl spuštěn
    [running] Import běží
    [interrupted] Import byl přerušen
    [failed] Import selhal
    [cancelled] Import zastaven
   *[completed] Import dokončen
}: { $technical-details }

error-import-not-finished = Import není dokončen: { $technical-details }

error-import-history-read = Nepodařilo se přečíst poslední importy: { $technical-details }

error-import-history = Nepodařilo se aktualizovat historii importů: { $technical-details }

import-interrupted = Import byl přerušen

import-left-to-import = { $count ->
    [one] Zbývá { $count } fotka k importu
    [few] Zbývají { $count } fotky k importu
   *[other] Zbývá { $count } fotek k importu
}

import-action-show = Zobrazit

import-action-continue = Pokračovat

import-action-continue-import = Pokračovat v importu

import-continue-hint = Importovat zbytek se stejnými volbami

import-interrupted-count = { $count ->
    [one] { $count } import byl přerušen
    [few] { $count } importy byly přerušeny
   *[other] { $count } importů bylo přerušeno
}

import-history-title = Historie importů

import-history-preserved = Fotky zůstanou v knihovně, i když import z tohoto seznamu odstraníte.

import-history-empty = Zatím žádné importy

import-history-running = Právě se importuje. Stavový řádek ukazuje průběh

import-history-unreadable = Tyto nelze přečíst

import-action-retry-failed = Zkusit chybné soubory znovu

import-retry-hint = Importovat chybné soubory znovu, například poté, co jste uvolnili místo na disku

import-action-show-report = Zobrazit hlášení

import-report-hint = Vypsat soubory s problémy

import-action-remove = Odstranit

import-remove-hint = Zapomenout tento import. Fotky zůstanou v knihovně

import-wait-finished = Počkejte, až se aktuální import dokončí

import-dropped-files = { $count ->
    [one] 1 přetažený soubor
    [few] { $count } přetažené soubory
   *[other] { $count } přetažených souborů
}

import-drop-mixed = Přetáhněte sem soubory, nebo jednu složku, abyste je importovali

import-none = Žádné

import-button = Importovat { $files-kind ->
    [photos] { $photos ->
    [one] { $photos } fotka
    [few] { $photos } fotky
   *[other] { $photos } fotek
}
    [videos] { $videos ->
    [one] { $videos } video
    [few] { $videos } videa
   *[other] { $videos } videí
}
   *[both] { $photos ->
    [one] { $photos } fotka
    [few] { $photos } fotky
   *[other] { $photos } fotek
} a { $videos ->
    [one] { $videos } video
    [few] { $videos } videa
   *[other] { $videos } videí
}
}{ $skipped-kind ->
    [zero] { "" }
   *[nonzero] { ", " }přeskočit { $skipped }
}

import-folder-in-library = Složka v knihovně

import-create-folder-inside = Vytvořit v ní novou složku

import-create-folder = Vytvořit novou složku

import-folder-name-hint = Název složky

import-missing-select-photos = Nejprve vyberte fotky k importu

import-missing-destination = Nejprve vyberte složku pro fotky

import-missing-folder-name = Nejprve zadejte název nové složky

import-from = Z

import-folder-with-photos = Složka s fotkami

import-memory-card = Paměťová karta: { $name }

import-camera = Fotoaparát: { $name }

import-looking-for-devices = Hledání fotoaparátů a paměťových karet…

import-no-devices = Není připojený žádný fotoaparát ani paměťová karta.

import-search-again = Hledat znovu

import-include-subfolders = Zahrnout podsložky

import-create-source-folders = Vytvořit složky zdroje

import-only-new-photos = Jen nové fotky

import-only-show-new-photos = Zobrazit jen nové fotky

import-all-formats = Všechny formáty

import-select-all = Vybrat vše

import-select-none = Zrušit výběr

import-photo-size-hint = Velikost fotek

import-compare-library = Porovnat { $count ->
    [one] { $count } fotku
    [few] { $count } fotky
   *[other] { $count } fotek
} s knihovnou…

import-compare-library-hint = Knihovna už tyto fotky možná má. Vyberte, zda je přeskočit, nahradit fotku v knihovně, nebo ponechat obě

import-filter-shown = Zobrazeno { $shown } z { $all }, vybráno { $selected }

import-comparing-library = Porovnávání s knihovnou: { $checked } z { $all }

import-looking-similar = Hledání podobných fotek, zbývá: { $count }

import-library-not-compared = { $count ->
    [one] { $count } fotka
    [few] { $count } fotky
   *[other] { $count } fotek
} z knihovny zatím bez porovnání

import-unsupported-count = V jiných formátech: { $count }

import-exports-left-out = Složky s exporty, nezobrazeno: { $count }

import-exports-left-out-hint = Exporty projektů nejsou fotky k importu. Chcete-li je importovat, vyberte takovou složku samotnou.

import-unreadable-folders = Složky, které nebylo možné přečíst: { $count }

import-not-read = Nepřečteno

import-looking-for-photos = Hledání fotek…

import-choose-source = Vyberte fotoaparát, nebo složku s fotkami.

import-no-photos = Zde nejsou žádné fotky.

import-no-filter-match = Žádná fotka neodpovídá filtru.

import-compare-with-library = Porovnat s knihovnou

import-compare-with-similar-new = Porovnat s podobnými novými fotkami

import-compare-with-similar-new-ellipsis = Porovnat s podobnými novými fotkami…

import-compare-with-library-ellipsis = Porovnat s knihovnou…

import-choose = Vybrat…

import-combine-raw-jpeg = Kombinovat RAW a JPEG

import-combine-raw-jpeg-hint = Soubor RAW a JPEG nebo HEIC se stejným názvem ve stejné složce se stanou jednou fotkou. Lumenark upravuje soubor RAW a druhý si u něj ponechá

import-include-videos = Zahrnout videa

import-include-videos-hint = Videa dostanou hodnocení, klíčová slova a složky jako fotky. Otevírají se ve výchozím přehrávači systému

import-look-for-similar = Hledat podobné fotky

import-look-for-similar-hint = Porovná vzhled nových fotek s fotkami v knihovně, například pro nalezení menších kopií. Každou fotku přečte celou, takže to trvá déle. Podobné fotky se importují, pokud nerozhodnete jinak

import-similar-library-hint = Podobné fotky se najdou jen tehdy, když byla knihovna předtím porovnána. K tomu použijte „Najít podobné fotky…“ v Knihovně

import-similar-disabled-camera = Ne pro fotoaparáty, protože jejich náhledy jsou příliš malé

import-leave-files = Ponechat je na místě

import-camera-copy-disabled-hint = Fotky na fotoaparátu nebo paměťové kartě se musí zkopírovat, protože nebude vždy připojený

import-copy-to-folder = Zkopírovat je do složky

import-source-stays = Zdroj zůstane beze změny

import-move-to-folder = Přesunout je do složky

import-move-hint = Každá fotka se po kontrole své kopie odstraní ze zdroje

import-destination-folder = Složka pro fotky

import-by-date = Použít podsložky pro rok, měsíc a den

import-back-to-library-hint = Zpět do knihovny (Esc)

import-folder-missing = Tato složka neexistuje: { $path }

import-project-folder = Ve složce projektu na disku

import-project-folder-hint = Navrženo, protože fotky jsou pro tento projekt. Soubory, které už v její složce jsou, zůstanou na místě. Jiná volba platí jen tentokrát.

import-new-photos = Nové fotky

import-preset = Předvolba

import-edits = Úpravy

import-keywords = Klíčová slova

import-keywords-example-hint = Klient X, Místa/Itálie

import-keywords-separator-hint = Odděleno čárkami. / vloží klíčové slovo do jiného

import-metadata = Metadata

import-template-deleted = Šablona, která byla odstraněna

import-custom-template-hint = Vyplní vlastní pole, pro která fotky nemají hodnotu

import-same-as-previous = Stejné jako předchozí fotka

import-previous-edits-hint = Jeho úpravy, bez vrstev, oprav a ořezu

import-no-develop-presets = Uložte předvolby ve Vyvolání, abyste je mohli vybrat zde

import-only-watched-folder = Jen pro sledovanou složku

import-delete = Odstranit

import-delete-preset-hint = Knihovna se nezmění

import-save-ellipsis = Uložit…

import-save-preset-hint = Uložit níže uvedené volby, abyste je mohli použít znovu

import-preset-name-hint = Název předvolby

import-action-save = Uložit

import-action-replace = Nahradit

import-save-presets-error = Nepodařilo se uložit předvolby: { $technical-details }

import-edits-as-imported = Jak se importuje

import-edits-from-library = Ty fotky v knihovně

import-choice-name = { $choice ->
    [skip] Přeskočit
    [replace] Nahradit
    [keep-both] Ponechat obě
   *[undecided] Nerozhodnuto
}

import-choice-description = { $choice ->
    [skip] Ponechat jen fotku v knihovně
    [replace] Použít nový soubor s úpravami a hodnocením knihovny
   *[keep-both] Importovat nový soubor jako další fotku
}

import-badge = { $kind ->
    [replaces] Nahrazuje
    [keep-both] Ponechat obě
    [keep] Ponechat
    [in-library] V knihovně
    [same-shot] Stejný záběr v knihovně
    [similar-in-library] Podobné v knihovně
    [similar-new] Podobná nová fotka
    [sharpest] Ostřejší
    [stays] Zůstává
   *[similar] Podobné
}

import-review-title = { $side ->
    [new-file] Nový soubor
    [in-library] V knihovně
    [stays] Zůstává
   *[similar] Podobné
}

import-facts-label = { $field ->
    [name] Název
    [pixels] Pixely
    [file-size] Velikost souboru
    [taken] Pořízeno
    [folder] Složka
   *[edits] Úpravy
}

import-edits-text = { $state ->
    [edited] Upraveno
   *[not-edited] Neupraveno
}{ $rating-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $rating }
}{ $variant-kind ->
    [zero] { "" }
   *[nonzero] { ", " }virtuální kopie { $variant }
}

import-loading = Načítání…

import-only-small-preview = Jen malý náhled, dokud se neimportuje

import-all-photos = Všechny fotky

import-back-to-all-photos-hint = Zpět na všechny fotky (Esc)

import-previous-photo-hint = Předchozí fotka (šipka doleva)

import-next-photo-hint = Další fotka (šipka doprava)

import-review-similar-look = Vypadá podobně. Může to být kopie, nebo jiná fotka stejného objektu

import-review-same-shot = Stejný název a čas, ale jiný soubor

import-review-camera-same = Stejný název, velikost a čas

import-review-identical = Soubory jsou identické

import-copy-number = Kopie { $number }

import-choice-shortcut-hint = { $choice ->
    [skip] Klávesa { $number }
    [replace] Předchozí soubor se neodstraní. Virtuální kopie používají také nový soubor. Klávesa { $number }
   *[keep-both] Fotka v knihovně se nezmění. Klávesa { $number }
}

import-choice-disabled-hint = Knihovna má tento soubor jako JPEG RAW fotky, nebo je RAW jen jeden z obou. Stejné úpravy by nepasovaly

import-use-choice-for-all = Použít „{ $choice ->
    [skip] Přeskočit
    [replace] Nahradit
   *[keep-both] Ponechat obě
}“ pro všechny { $count } { $kind ->
    [identical] stejné
   *[matching] odpovídající
} fotky

import-duplicate-counts = { $skip-kind ->
    [zero] { "" }
   *[nonzero] Přeskočit: { $skip }
}{ $replace-kind ->
    [zero] { "" }
   *[nonzero] { $skip-kind ->
    [zero] { "" }
   *[nonzero] { " · " }
}Nahradit: { $replace }
}{ $keep-both-kind ->
    [zero] { "" }
   *[nonzero] { $skip-kind ->
    [zero] { $replace-kind ->
    [zero] { "" }
   *[nonzero] { " · " }
}
   *[nonzero] { " · " }
}Ponechat obě: { $keep-both }
}

import-watch-folder-with-new-photos = Složka s novými fotkami

import-watch-combine-hint = Soubor RAW a JPEG jednoho záběru se stanou jednou fotkou

import-watch-show-each-large = Zobrazit každou novou fotku velkou

import-watch-description = Nové fotky v této složce se importují hned. Vyberte složku, kam software vašeho fotoaparátu ukládá fotky.

import-watch-folder-to-watch = Složka ke sledování

import-watch-import-existing = Importovat fotky, které už tam jsou

import-watch-missing-folder = Nejprve vyberte složku ke sledování

import-watch-title = Sledovat složku

import-watch-start = Začít sledovat

import-watching = Sledování { $folder }

import-watching-without-exports = Sledování { $folder }, bez exportů projektů

import-watch-session-ended = Relace skončila: { $count ->
    [one] { $count } fotka
    [few] { $count } fotky
   *[other] { $count } fotek
} přidáno

import-watch-stopped = Sledování složky zastaveno: { $count ->
    [one] { $count } fotka
    [few] { $count } fotky
   *[other] { $count } fotek
} přidáno

import-watch-internal-error = Sledování složky zastaveno: došlo k interní chybě

import-watch-new-photos = Nové fotky: { $count ->
    [one] { $count } fotka
    [few] { $count } fotky
   *[other] { $count } fotek
}

import-watch-stop = Zastavit sledování

import-watch-show-new-photos = Zobrazit nové fotky

import-watch-show-new-photos-hint = Zobrazit každou novou fotku velkou, dokud je Knihovna otevřená

import-watch-not-imported = Neimportováno: { $count }

import-watch-retry-hint = Zkuseno znovu automaticky

import-watch-unavailable = Sledovaná složka není dostupná

import-watch-session-count = { $name } — nové: { $count }

import-watch-folder-count = Sledování { $name } — nové: { $count }

# Tethered sessions. Session names, camera models, firmware versions, setting
# values of the camera, and raw diagnostics are values and remain verbatim.
# Select keys are stable app values, not English text. The storage keys match
# the stable capturetarget values of the camera contract.
import-tether-folder-hint = Složka pro všechny relace
import-tether-subfolders = { $subfolders ->
    [none] Žádné podsložky
    [by-hour] Podsložka pro každou hodinu
   *[by-shot-number] Podsložka pro každých 100 snímků
}
import-tether-missing-library = Nejprve nainstalujte libgphoto2
import-tether-missing-session-name = Nejprve zadejte název relace
import-tether-missing-folder = Nejprve vyberte, kam fotky ukládat
import-tether-install-macos = Nainstalujte to pomocí Homebrew: brew install libgphoto2
import-tether-install-linux = Nainstalujte balíček libgphoto2 (Fedora) nebo libgphoto2-6 (Debian a Ubuntu)
import-tether-library-missing = Ovládání fotoaparátů potřebuje svobodnou knihovnu libgphoto2, která nebyla nalezena.
import-tether-error-library-missing = libgphoto2 není nainstalovaný: { $technical-details }
import-tether-error-in-use = Jiný program používá fotoaparát. Zavřete programy, které jeho fotky zobrazují
import-tether-error-disconnected = Připojení k fotoaparátu se ztratilo
import-tether-error-busy = Fotoaparát je zaneprázdněný
import-tether-error-not-supported = Fotoaparát to nepodporuje
import-tether-check-again = Zkontrolovat znovu
import-tether-watch-works = „Sledovat složku…“ funguje i bez ní.
import-tether-description = Fotky relace se uloží do vlastní složky a importují.
import-tether-session-label = Relace
import-tether-session-name-hint = Název relace
import-tether-save-folder-in = Uložit její složku do
import-tether-session-exists = Tato relace už existuje a pokračuje se.
import-tether-session-title = Relace tetheringu
import-tether-start-session = Spustit relaci
import-tether-next-photos-title = Další fotky
import-tether-next-photos-description = Co dostanou další fotky této relace při importu.
import-tether-use-for-next = Použít pro další fotky
import-tether-setting-name = { $kind ->
    [shutter-speed] Čas závěrky
    [aperture] Clona
    [iso] ISO
    [exposure-compensation] Korekce expozice
    [white-balance] Vyvážení bílé
    [focus-mode] Režim zaostření
   *[storage] Ukládat fotky na
}
import-tether-setting-short-name = { $kind ->
    [iso] ISO
    [exposure-compensation] ±
    [white-balance] VB
    [focus-mode] Zaostření
   *[storage] Uložit na
}
import-tether-setting-fixed-hint = { $name }, vybráno fotoaparátem
import-tether-storage-choice = { $storage ->
    [internal-ram] Jen tento počítač
   *[memory-card] I paměťová karta
}
import-tether-capturing = Snímání…
import-tether-capture = Vyfotit
import-tether-take-photo = Vyfotit fotku
import-tether-firmware = Firmware { $version }
import-tether-firmware-unknown = Firmware neznámý
import-tether-live-view = Živý náhled
import-tether-connecting = Připojování…
import-tether-disconnect = Odpojit
import-tether-session-ellipsis = Relace tetheringu…
import-tether-button-hint = Ovládat fotoaparát připojený přes USB a hned importovat jeho fotky
import-tether-session-started = Spuštěno „{ $name }“
import-tether-camera-lost = { $model }: { $technical-details }
import-tether-saving = Ukládání posledních fotek…
import-tether-connect-hint = Připojte fotoaparát USB kabelem a zapněte ho.
import-tether-connect-camera = Připojit { $model }
import-tether-next-photos-hint = Vyberte úpravy a klíčová slova, která dostanou další fotky
import-tether-next-photos-ellipsis = Další fotky…
import-tether-end-session = Ukončit relaci
import-tether-live-view-of = Živý náhled { $model }
import-tether-close-live-view = Zavřít živý náhled

# Stacks in the import view: new photos that look similar are shown as one photo
# until the user opens them. "Decided" groups have a choice for each photo.
import-stacks-toggle = Seskupit podobné fotky
import-stacks-toggle-hint = Zobrazit podobně vypadající nové fotky jako jednu. Všechny se importují, pokud nerozhodnete jinak
import-groups-decided = { $groups ->
    [one] { $groups } skupina, { $decided } rozhodnuto
    [few] { $groups } skupiny, { $decided } rozhodnuto
   *[other] { $groups } skupin, { $decided } rozhodnuto
}
import-groups-review = Zkontrolovat skupiny…
import-groups-review-hint = Porovnat podobné nové fotky vedle sebe a vybrat, které importovat
# Short labels on a small photo.
import-stack-identical = Identické soubory
import-stack-burst = Sekvence · { $seconds } s
import-stack-same-time = Stejný čas
import-stack-similar = Podobné
# The same for the title of an open stack.
import-stack-title-identical = { $count ->
    [one] { $count } identický soubor
    [few] { $count } identické soubory
   *[other] { $count } identických souborů
}
import-stack-title-burst = { $count ->
    [one] Sekvence · { $count } fotka za { $seconds } s
    [few] Sekvence · { $count } fotky za { $seconds } s
   *[other] Sekvence · { $count } fotek za { $seconds } s
}
import-stack-title-same-time = { $count ->
    [one] { $count } podobná fotka se stejným časem
    [few] { $count } podobné fotky se stejným časem
   *[other] { $count } podobných fotek se stejným časem
}
import-stack-title-similar = { $count ->
    [one] { $count } podobná fotka
    [few] { $count } podobné fotky
   *[other] { $count } podobných fotek
}
# How many photos of a stack are imported.
import-stack-imported = { $imported } z { $count }
import-stack-library = Podobné v knihovně: { $count }
import-stack-open-hint = Kliknutím zobrazíte všechny
import-stack-close-hint = Kliknutím je znovu skryjete
import-stack-compare = Porovnat…
import-stack-compare-hint = Porovnat tyto fotky vedle sebe (mezerník)
import-stack-keep-all = Ponechat vše
import-stack-keep-all-hint = Importovat všechny, i identické soubory, a už je spolu nenalézat
import-stack-collapse = Sbalit
import-stack-collapse-hint = Zobrazit je znovu jako jednu sérii (Esc)

# Comparing the photos of a group with the best one so far. The best photo is on
# the left, and the photo to decide about is on the right.
import-group-best = Zatím nejlepší
import-group-number = Skupina { $number } z { $total }
import-group-counts = Ponecháno: { $kept } · Přeskočeno: { $skipped } · Nerozhodnuto: { $undecided }
import-group-previous-hint = Předchozí skupina (šipka nahoru)
import-group-next-hint = Další skupina (šipka dolů)
import-group-skip = Přeskočit
import-group-skip-text = Neimportovat fotku vpravo
import-group-skip-hint = Soubor zůstane na místě
import-group-keep = Ponechat
import-group-keep-text = Importovat obě a už je spolu nenalézat
import-group-keep-hint = Fotky bez rozhodnutí se také importují, ale Knihovna je znovu najde
import-group-better = Lepší
import-group-better-text = Porovnat ostatní s fotkou vpravo
import-group-better-hint = Stane se zatím nejlepší fotkou. O předchozí rozhodnete později
import-group-undecided = Nerozhodnuto
import-group-skip-rest = Přeskočit zbytek
import-group-skip-rest-hint = Importovat jen nejlepší fotku této skupiny a ty, které jste ponechali
import-group-keep-rest = Ponechat zbytek
import-group-keep-rest-hint = Ponechat všechny fotky této skupiny, o kterých jste nerozhodli
import-group-undo = Zpět
import-group-undo-hint = Vzít zpět poslední rozhodnutí (Ctrl+Z, na Macu Cmd+Z)
# A button with the key that does the same, like "Skip (X)".
import-group-with-key = { $action } ({ $key })
# The title of a photo that is clearly sharper than others of its group.
import-group-sharpest = { $title } · Ostřejší
import-sharpest-hint = Zřetelně ostřejší než ostatní fotky této skupiny. Obličeje zkontrolujte sami, protože se počítá i ostré pozadí
import-group-identical-hint = Jen jeden z těchto souborů se importuje, pokud jich neponecháte více
import-groups-all-decided = Rozhodli jste o všech skupinách
# Develop shell: the tool tabs beside the photo. Widget and scroll identities
# use the stable DevelopTab key, never these labels.
develop-tab-looks = Looky
develop-tab-light = Světlo
develop-tab-color = Barva
develop-tab-detail = Detail
develop-tab-mask = Maska
develop-tab-lens = Objektiv
develop-tab-crop = Ořez
develop-tab-history = Historie
develop-tab-looks-help = Profil fotoaparátu, looky a předvolby
develop-tab-light-help = Expozice, kontrast a křivky
develop-tab-color-help = Vyvážení bílé, sytost, černá a bílá, jednotlivé barvy a tónování barev
develop-tab-detail-help = Doostření, redukce šumu, hladká pleť, vinětace a zrno
develop-tab-mask-help = Krytí, režim prolínání a oblast vybrané vrstvy
develop-tab-lens-help = Oprava zkreslení, barevných okrajů a tmavých rohů
develop-tab-crop-help = Ořez, narovnání, oprava perspektivy, otočení nebo převrácení fotky
develop-tab-history-photo-help = Snímky, kroky úprav a informace o fotce

# Develop photo info, in the History tab. The values are raw data: filenames, camera and lens
# metadata, coordinates, and dimensions stay verbatim.
develop-info-title = Informace
develop-info-file = Soubor
develop-info-format = Formát
develop-info-size = Velikost
develop-info-cropped = Oříznuto
develop-info-hdr = HDR
# { $stops } is the raw number of stops, formatted by the app.
develop-info-hdr-value = Světla až { $stops } EV nad bílou
develop-info-taken = Pořízeno
develop-info-camera = Fotoaparát
develop-info-lens = Objektiv
develop-info-focal-length = Ohnisková vzdálenost
develop-info-aperture = Clona
develop-info-iso = ISO
develop-info-shutter = Závěrka
develop-info-location = Poloha
develop-info-focus-area = Oblast zaostření
develop-info-focus-distance = Vzdálenost zaostření

# Develop history panel chrome.
develop-history-snapshot-name-hint = Název snímku
develop-history-new-snapshot = Nový snímek
develop-history-rename-snapshot = Přejmenovat snímek
develop-history-snapshots-section = Snímky
develop-history-steps-section = Kroky

# Develop history step descriptors. Services deliver presentation-neutral
# descriptors, and these complete messages format them. Snapshot names, author
# names, look names, and layer names are raw values and stay verbatim in their
# arguments. Summaries take each part as a complete message in a named
# argument, so translations can reorder them.
develop-history-unedited = Neupraveno
develop-history-first-edits = První úpravy
develop-history-back = Zpět na dřívější krok
develop-history-one-part = { $part }
develop-history-two-parts = { $first }, { $second }
develop-history-count = { $count ->
    [one] { $count } změna
    [few] { $count } změny
   *[other] { $count } změn
}
develop-history-author = { $author }: { $step }
develop-history-part-camera-profile = Profil fotoaparátu
develop-history-part-ai-noise-removal = Odšumění AI
develop-history-part-repair = Oprava
develop-history-part-lens-correction = Korekce objektivu
develop-history-part-crop = Ořez
# { $kind } is a stable select key of the adjustment group, not display text.
# Shared with the adjustments panels through the same stable mapping.
develop-adjustment-name = { $kind ->
    [noise-reduction] Redukce šumu
    [skin] Pleť
    [white-balance] Vyvážení bílé
    [light] Světlo
    [curves] Křivky
    [mixer] Míchání barev
    [black-white] Černá a bílá
    [color] Barva
    [grading] Tónování barev
    [sharpening] Doostření
    [vignette] Vinětace
   *[grain] Zrno
}
# { $slider } is a stable select key of the light slider, not display text.
develop-light-slider-name = { $slider ->
    [exposure] Expozice
    [brightness] Jas
    [contrast] Kontrast
    [highlights] Světla
    [shadows] Stíny
    [whites] Bílé
   *[blacks] Černé
}
# { $name } is the raw look name.
develop-history-part-look = Look „{ $name }“
develop-history-part-no-look = Bez looku
# { $name } is the raw layer name.
develop-history-part-layer-added-one = Přidat „{ $name }“
develop-history-part-layer-added-count = { $count ->
    [one] Přidat { $count } vrstvu
    [few] Přidat { $count } vrstvy
   *[other] Přidat { $count } vrstev
}
develop-history-part-layer-removed-one = Odstranit „{ $name }“
develop-history-part-layer-removed-count = { $count ->
    [one] Odstranit { $count } vrstvu
    [few] Odstranit { $count } vrstvy
   *[other] Odstranit { $count } vrstev
}
develop-history-part-layers-changed = Vrstvy
develop-history-part-layer-one = Vrstva „{ $name }“
develop-history-part-layer-order = Pořadí vrstev

# Develop editor shell: dock titles, the variant selector, and statuses.
# Variant numbers, missing add-on names, and diagnostics are raw values and
# stay verbatim in their arguments. Mixer colors use stable select keys.
develop-dock-layers = Vrstvy
develop-variant-original = Originál
develop-variant-copy = Kopie { $number }
develop-variant-new-copy = Nová virtuální kopie
develop-variant-new-copy-hint = Upravit stejnou fotku jinak. Soubor se nekopíruje
develop-status-variant-created = Vytvořena virtuální kopie { $number }
develop-error-variant-create = Nepodařilo se vytvořit virtuální kopii: { $technical-details }
# { $kind } is a stable select key, not display text; { $number } is the raw
# variant number, supplied for both branches. The status keeps only these
# stable values, so it rerenders after a language change.
develop-status-variant-shown = { $kind ->
    [original] Zobrazeno: Originál
   *[copy] Zobrazeno: Kopie { $number }
}
develop-error-variant-open = Nepodařilo se otevřít kopii: { $technical-details }
develop-error-histogram = Nepodařilo se vypočítat histogram: { $technical-details }
develop-no-photo-open = Žádná fotka není otevřená
develop-background-title = Pozadí
develop-background-hint = Mění celou fotku. Přidejte vrstvu, abyste změnili její část.
develop-dust-repair-count = { $count ->
    [one] { $count } oprava
    [few] { $count } opravy
   *[other] { $count } oprav
}
develop-error-preview-update = Nepodařilo se aktualizovat náhled: { $technical-details }
develop-error-preview-before-update = Nepodařilo se aktualizovat před náhledem: { $technical-details }
develop-error-mask-edit = Nepodařilo se upravit masku: { $technical-details }
develop-status-no-mixer-color = Není tu barva ke změně. Klikněte na něco méně šedého
develop-error-mixer-color-pick = Nepodařilo se vybrat barvu míchání: { $technical-details }
# { $color } is a stable select key of the mixer color, not display text, so
# the whole status is localized.
develop-status-mixer-color-chosen = { $color ->
    [red] Vybrána červená v míchání barev
    [orange] Vybrána oranžová v míchání barev
    [yellow] Vybrána žlutá v míchání barev
    [green] Vybrána zelená v míchání barev
    [aqua] Vybrána azurová v míchání barev
    [blue] Vybrána modrá v míchání barev
    [purple] Vybrána fialová v míchání barev
   *[magenta] Vybrána purpurová v míchání barev
}
# { $names } are the raw missing add-on names, joined only at render.
develop-missing-add-ons-warning = Tato fotka vypadá jinak tam, kde byla upravena. Na tomto počítači nejsou: { $names }

# Adjustments panel. Section titles reuse develop-adjustment-name and the seven
# light sliders reuse develop-light-slider-name. Kelvin values, pixel and degree
# units, and the numeric curve readout are raw values and stay verbatim.
develop-wb-pick-gray = Vybrat šedou
develop-wb-pick-gray-hint = Klikněte na něco ve fotce, co má být šedé
develop-wb-kelvin = Kelvin
develop-wb-presets = Předvolby:
# { $preset } is a stable select key of a white-balance preset, not display
# text. { $name } is the raw preset name, shown verbatim by the `other` branch
# so an unknown future preset is never mislabeled as a known one.
develop-wb-preset-name = { $preset ->
    [daylight] Denní světlo
    [cloudy] Zataženo
    [shade] Stín
    [tungsten] Wolfram
    [fluorescent] Zářivka
    [flash] Blesk
   *[other] { $name }
}
develop-wb-temperature = Teplota
develop-wb-tint = Nádech
# { $channel } is a stable select key of a curve channel. RGB is a technical
# token and stays unchanged in every catalog.
develop-channel-name = { $channel ->
    [rgb] RGB
    [red] Červený
    [green] Zelený
   *[blue] Modrý
}
# { $name } is a complete channel-name message.
develop-channel-edited = { $name } •
develop-curve-remove-point = Odstranit bod
develop-curve-remove-point-hint = Kliknutím na křivku přidáte nebo vyberete bod
develop-mixer-not-used-bw = Nepoužívá se v černé a bílé
develop-sharpening-amount = Míra
develop-sharpening-radius = Poloměr
develop-sharpening-threshold = Prah
develop-sharpening-hint = Poloměr: velikost detailů. Prah: vynechá šum a hladké plochy.
develop-noise-luminance = Luminance
develop-noise-keep-detail = Zachovat detaily
develop-noise-color = Barva
develop-skin-smoothness = Hladkost
develop-skin-even-color = Jednotná barva
develop-skin-keep-pores = Zachovat póry
develop-skin-size = Velikost
develop-skin-hint = Pro vrstvu, která vybírá pleť. Jednotná barva: oslabí červené plochy. Velikost: největší nerovnosti ve fotce, zhruba šířka pupínku.
develop-vignette-amount = Míra
develop-vignette-midpoint = Střed
develop-vignette-roundness = Kulatost
develop-vignette-feather = Měkkost okraje
develop-vignette-hint = Střed: vzdálenost od středu. Kulatost: vlevo obdélník, vpravo kruh. Měkkost okraje: jak je okraj měkký.
develop-grain-amount = Míra
develop-grain-size = Velikost
develop-grain-roughness = Drsnost
develop-grain-hint = Pro posouzení přibližte na 100 %. Malé obrázky ho ukazují méně.
develop-color-vibrance = Vibrance
develop-color-saturation = Sytost
develop-slider-reset-hint = Dvojklikem resetujete

# Color tools: the color mixer, color grading, and black and white.
# { $color } is a stable select key of a mixer color, not display text.
develop-mixer-color-name = { $color ->
    [red] Červená
    [orange] Oranžová
    [yellow] Žlutá
    [green] Zelená
    [aqua] Azurová
    [blue] Modrá
    [purple] Fialová
   *[magenta] Purpurová
}
develop-pick-from-photo = Vybrat z fotky
develop-mixer-pick-hint = Klikněte na barvu ve fotce, abyste ji vybrali zde
develop-mixer-hue = Odstín
# { $before } and { $after } are stable select keys of the neighboring mixer
# colors. English lowercases the color names here, unlike the standalone labels.
develop-mixer-hue-hint = Vlevo: více { $before ->
    [red] červené
    [orange] oranžové
    [yellow] žluté
    [green] zelené
    [aqua] azurové
    [blue] modré
    [purple] fialové
   *[magenta] purpurové
}. Vpravo: více { $after ->
    [red] červené
    [orange] oranžové
    [yellow] žluté
    [green] zelené
    [aqua] azurové
    [blue] modré
    [purple] fialové
   *[magenta] purpurové
}.
develop-mixer-saturation = Sytost
develop-mixer-luminance = Luminance
# { $tone } is a stable select key of a grading tone, not display text.
develop-tone-name = { $tone ->
    [shadows] Stíny
    [midtones] Střední tóny
   *[highlights] Světla
}
develop-grading-wheel-hint = Tažením v kolečku přidáte barvu. Dvojklikem ji odstraníte
develop-grading-hue = Odstín
develop-grading-saturation = Sytost
develop-grading-luminance = Luminance
develop-grading-blending = Prolínání
develop-grading-balance = Vyvážení
develop-grading-hint = Prolínání: jak daleko se tóny překrývají. Vyvážení: vlevo se více tónů počítá jako stíny, vpravo jako světla.
develop-bw-remove-color = Odstranit barvu
develop-bw-remove-color-hint = Tónování barev stále funguje, například pro sépii
develop-bw-filter = Filtr
# { $filter } is a stable select key of a black-and-white filter, not display
# text. { $name } is the raw filter name, shown verbatim by the `other` branch
# so an unknown value is never mislabeled as a known filter.
develop-bw-filter-name = { $filter ->
    [none] Žádný
    [yellow] Žlutý
    [orange] Oranžový
    [red] Červený
    [green] Zelený
    [blue] Modrý
   *[other] { $name }
}
develop-bw-filter-custom = Vlastní
develop-bw-filter-hint = Jako barevný filtr před objektivem

# Hue-range wheel for masks. The degree unit and the color readout are raw.
develop-hue-pick-hint = Klikněte na barvu ve fotce, abyste tam přesunuli rozsah
develop-hue-wheel-hint = Tažením přesunete rozsah na jiné barvy, jeho stranami ho rozšíříte a jeho křivkami vyberete, jak syté barvy mají být.{ "\u000A" }Šedá je uprostřed. Kliknutím mimo přesunete rozsah tam
develop-hue-hue = Odstín
develop-hue-width = Šířka
develop-hue-least-saturated = Nejméně syté
develop-hue-most-saturated = Nejvíce syté
develop-hue-smoothness = Hladkost
develop-error-hue-pick = Nepodařilo se vybrat barvu: { $technical-details }
develop-status-hue-gray = Toto je šedá. Klikněte na něco s barvou

# Grey picker for the white balance. The RGB percent readout is a raw technical
# value and stays verbatim.
develop-error-grey-pick = Nepodařilo se vybrat vyvážení bílé: { $technical-details }
develop-status-grey-too-dark = Příliš tmavé na to, aby tam byla vidět barva. Klikněte na světlejší šedou
develop-status-grey-too-bright = Tam je příliš světlé, takže se barva ztrácí. Klikněte na tmavší šedou
develop-status-grey-out-of-range = Tato barva je příliš silná na to, aby se stala šedou. Vyvážení bílé je na hranici
develop-status-grey-set = Vyvážení bílé nastaveno
develop-grey-hint-too-dark = Příliš tmavé
develop-grey-hint-too-bright = Příliš světlé
develop-grey-hint-gray = Už šedá
develop-grey-hint-colorful = Příliš barevné
develop-grey-hint-click = Kliknutím zešednete

# Histogram. The style choices reuse histogram-brightness and the raw RGB token.
develop-histogram-hint = Kliknutím přepínáte mezi barvami a jasem
# { $stops } is the raw number of stops above white.
develop-histogram-hint-hdr = Kliknutím přepínáte mezi barvami a jasem{ "\u000A" }Vpravo od světlé čáry: světla jasnější než bílá, až { $stops ->
    [one] { $stops } stupeň
    [few] { $stops } stupně
   *[other] { $stops } stupňů
}
# { $kind } is a stable select key (shadows/highlights); { $percent } is the raw
# formatted percentage or dash.
develop-histogram-clipping = { $kind ->
    [shadows] Stíny
   *[highlights] Světla
} { $percent }
develop-histogram-clipping-shadows-hint = Stíny: část fotky se ztraceným detailem v alespoň jednom barevném kanálu
develop-histogram-clipping-highlights-hint = Světla: část fotky se ztraceným detailem v alespoň jednom barevném kanálu
develop-histogram-clipping-highlights-hdr-hint = Světla: část fotky, která je jasnější, než tento monitor umí zobrazit

# AI noise removal. The raw fallback problem text goes only through
# technical-details in the localized wrapper.
develop-denoise-toggle = Odšumění AI
develop-denoise-toggle-hint = Pro fotky pořízené při malém světle. Neuronová síť na tomto počítači odstraní šum a zachová detaily. Fotka se nikam neodesílá
develop-denoise-amount = Míra
# { $percent } is the raw formatted progress percentage.
develop-denoise-progress = Odstraňování šumu… { $percent }%
develop-error-denoise = Nepodařilo se odstranit šum: { $technical-details }
develop-status-denoise-fallback = Odstraněn šum bez grafické karty, což je pomalejší ({ $technical-details })

# Dodge and burn choices. The stored layer names are raw persisted values and
# are never localized; only the choice labels are.
develop-dodge-burn-title = Zesvětlení a ztmavení
# { $change } is a stable select key (dodge/burn), not display text.
develop-dodge-burn-change = { $change ->
    [dodge] Zesvětlení
   *[burn] Ztmavení
}
develop-dodge-burn-dodge-hint = Zesvětlete části fotky
develop-dodge-burn-burn-hint = Ztmavěte části fotky
develop-dodge-burn-change-label = Změna
# { $tones } is a stable select key of the reacting brightness range.
develop-dodge-burn-tones = { $tones ->
    [all] Všechny tóny
    [shadows] Stíny
    [midtones] Střední tóny
   *[highlights] Světla
}
develop-dodge-burn-tones-hint = Které části reagují podle jasu v neupravené fotce
develop-dodge-burn-hint = Přetřete místo znovu, aby byl účinek silnější. Klávesa Alt část účinku ubere.

# Color chart camera profiles. The editable default profile name and the made
# profile's name are raw persisted values and stay verbatim. Unknown chart
# diagnostics appear only as technical details.
develop-chart-new-profile = Nový profil z barevné karty…
develop-chart-new-profile-hint = Vytvořte profil pro svůj fotoaparát z fotky barevné karty se 24 políčky, například Calibrite ColorChecker Passport Photo 2
develop-chart-not-found = Barevná karta nebyla nalezena. Přesuňte rohy na její políčka
develop-error-chart-search = Nepodařilo se hledat barevnou kartu: { $technical-details }
develop-chart-title = Profil z barevné karty
develop-chart-searching = Hledání karty…
# { $before } and { $after } are the raw formatted average color differences.
develop-chart-difference = Průměrný barevný rozdíl na této fotce: { $before } bez a { $after } s profilem
develop-chart-difference-hint = Měřeno na 24 políčkách s opraveným vyvážením bílé (CIEDE2000). Hodnota kolem 1 je sotva viditelná
# { $best } is the raw formatted achievable difference.
develop-chart-cast-warning = ⚠ Vyvážení bílé fotoaparátu neodpovídá tomuto světlu. Nastavíte-li je ve fotoaparátu a fotky pořídíte znovu, rozdíl může být { $best }
# { $kind } is a stable select key of the chart problem, not display text. The
# four domain branches keep the exact warning messages; `other` is for
# unstructured errors and shows the raw diagnostic as technical details.
develop-chart-problem = { $kind ->
    [not-found] ⚠ Karta není na tomto místě. Přesuňte rohy na rohy 24 barevných políček
    [too-bright] ⚠ Bílé políčko je příliš světlé na změření. Pořiďte fotku s menší expozicí
    [too-dark] ⚠ Karta je příliš tmavá. Pořiďte fotku s větší expozicí
    [unusable] ⚠ Žádný profil neodpovídá těmto barvám. Pořiďte fotku v rovnoměrném světle bez odlesků
   *[other] ⚠ { $technical-details }
}
develop-chart-move-corners = Přesuňte rohy na rohy 24 barevných políček
develop-chart-name = Název
develop-chart-set-wb = Nastavit vyvážení bílé
develop-chart-set-wb-hint = Způsobí, že šedá políčka budou na této fotce šedá
develop-chart-set-exposure = Nastavit expozici
develop-chart-set-exposure-hint = Dá šedým políčkům světlo, které odrážejí, 18 % pro střední šedou
develop-chart-make-profile = Vytvořit profil
develop-chart-find-again = Hledat znovu
# { $name } is the raw made-profile name.
develop-chart-profile-made = Vytvořen profil „{ $name }“. Můžete ho zkopírovat na ostatní fotky v tomto světle
# { $kind } is a stable select key of the chart problem, not display text. The
# four domain branches keep "Failed to make the profile: <problem>" exactly;
# `other` shows the raw diagnostic as technical details. This is the status-bar
# operation error, distinct from the canvas warning develop-chart-problem.
develop-error-chart-profile = { $kind ->
    [not-found] Nepodařilo se vytvořit profil: Karta není na tomto místě. Přesuňte rohy na rohy 24 barevných políček
    [too-bright] Nepodařilo se vytvořit profil: Bílé políčko je příliš světlé na změření. Pořiďte fotku s menší expozicí
    [too-dark] Nepodařilo se vytvořit profil: Karta je příliš tmavá. Pořiďte fotku s větší expozicí
    [unusable] Nepodařilo se vytvořit profil: Žádný profil neodpovídá těmto barvám. Pořiďte fotku v rovnoměrném světle bez odlesků
   *[other] Nepodařilo se vytvořit profil: { $technical-details }
}
# Raw fallback when a non-chart ServiceError has no shared structured mapping.
develop-error-chart-profile-fallback = Nepodařilo se vytvořit profil: { $technical-details }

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
    [standard] Standardní
    [neutral] Neutrální
    [flat] Ploché
    [linear] Lineární
    [embedded] Z fotky
   *[file] { $name }
}
develop-profile-hint = { $profile ->
    [standard] Barvy a kontrast, které odpovídají fotoaparátu
    [neutral] Menší kontrast, více detailů v tmavých a světlých partiích
    [flat] Malý kontrast jako výchozí bod pro vlastní úpravy
    [linear] Světlo tak, jak bylo změřeno, což vypadá tmavě
    [embedded] Profil, který uložil fotoaparát nebo jiná aplikace
   *[file] Importovaný profil
}
# { $camera-kind } is "known" with the raw camera name in { $camera }, or "any".
develop-profile-imported-hint = { $camera-kind ->
    [known] Importovaný profil pro { $camera }
   *[any] Importovaný profil pro libovolný fotoaparát
}

# Copy, paste, reset, and profile choice in the Develop toolbar and the Library
# edits menu. RAW is a technical token.
develop-copy-edits = Kopírovat úpravy
develop-copy-edits-hint = Zkopírujte úpravy, look a profil fotoaparátu této fotky. Ne její vrstvy, ořez, korekci objektivu a opravy
develop-paste-edits = Vložit úpravy
develop-paste-edits-hint = Použijte zkopírované úpravy pro tuto fotku
develop-paste-edits-disabled-hint = Nejprve zkopírujte úpravy jiné fotky
develop-paste-edits-hint-selection = Použijte zkopírované úpravy pro všechny vybrané fotky
develop-paste-edits-disabled-hint-selection = Nejprve zkopírujte úpravy fotky
develop-paste-repairs = Vložit opravy
develop-use-preset-menu = Použít předvolbu
develop-reset-edits = Resetovat úpravy…
develop-camera-profile-menu = Profil fotoaparátu
develop-camera-profile-disabled-hint = Profil fotoaparátu mají jen fotky RAW
# { $count } is the numeric number of copied settings.
develop-status-copied-settings = { $count ->
    [one] Zkopírováno { $count } nastavení
    [few] Zkopírována { $count } nastavení
   *[other] Zkopírováno { $count } nastavení
}
develop-status-nothing-to-copy = Tato fotka nemá žádné úpravy ke zkopírování
develop-error-copy-edits = Nepodařilo se zkopírovat úpravy: { $technical-details }
develop-status-nothing-to-paste = Není co vložit. Nejprve zkopírujte úpravy fotky
develop-error-change-edits = Nepodařilo se změnit úpravy: { $technical-details }
# { $count } is the numeric number of photos being checked.
develop-status-checking-profile = Kontrola profilu fotoaparátu pro { $count ->
    [one] { $count } fotku
    [few] { $count } fotky
   *[other] { $count } fotek
}…
develop-error-check-profile = Nepodařilo se zkontrolovat profil fotoaparátu: { $technical-details }

# The result of a change of edits, mapped from the owned PendingOperation
# descriptor in edit_presets.rs. { $changed }, { $unfit }, and { $failed } are
# numeric arguments with their own plurals; { $unfit-kind } and { $failed-kind }
# are stable select keys ("zero"/"nonzero") that include or omit the complete
# clauses. { $settings } is the numeric number of pasted settings; { $name } is
# the raw camera-profile or preset name.
develop-status-pasted = { $settings ->
    [one] Vloženo { $settings } nastavení
    [few] Vložena { $settings } nastavení
   *[other] Vloženo { $settings } nastavení
} do { $changed ->
    [one] { $changed } fotky
    [few] { $changed } fotek
   *[other] { $changed } fotek
}{ $unfit-kind ->
    [zero] { "" }
   *[nonzero] { ". " }{ $unfit ->
        [one] { $unfit } fotka nemůže použít profil fotoaparátu
        [few] { $unfit } fotky nemohou použít profil fotoaparátu
       *[other] { $unfit } fotek nemůže použít profil fotoaparátu
    }
}{ $failed-kind ->
    [zero] { "" }
   *[nonzero] { ". " }{ $failed ->
        [one] Selhala { $failed } fotka
        [few] Selhaly { $failed } fotky
       *[other] Selhalo { $failed } fotek
    }
}
develop-status-profile-used = Použit profil fotoaparátu „{ $name }“ pro { $changed ->
    [one] { $changed } fotku
    [few] { $changed } fotky
   *[other] { $changed } fotek
}{ $unfit-kind ->
    [zero] { "" }
   *[nonzero] { ". " }{ $unfit ->
        [one] { $unfit } fotka nemůže použít profil fotoaparátu
        [few] { $unfit } fotky nemohou použít profil fotoaparátu
       *[other] { $unfit } fotek nemůže použít profil fotoaparátu
    }
}{ $failed-kind ->
    [zero] { "" }
   *[nonzero] { ". " }{ $failed ->
        [one] Selhala { $failed } fotka
        [few] Selhaly { $failed } fotky
       *[other] Selhalo { $failed } fotek
    }
}
develop-status-preset-used = Použita předvolba „{ $name }“ pro { $changed ->
    [one] { $changed } fotku
    [few] { $changed } fotky
   *[other] { $changed } fotek
}{ $unfit-kind ->
    [zero] { "" }
   *[nonzero] { ". " }{ $unfit ->
        [one] { $unfit } fotka nemůže použít profil fotoaparátu
        [few] { $unfit } fotky nemohou použít profil fotoaparátu
       *[other] { $unfit } fotek nemůže použít profil fotoaparátu
    }
}{ $failed-kind ->
    [zero] { "" }
   *[nonzero] { ". " }{ $failed ->
        [one] Selhala { $failed } fotka
        [few] Selhaly { $failed } fotky
       *[other] Selhalo { $failed } fotek
    }
}
develop-status-reset = Resetovány úpravy { $changed ->
    [one] { $changed } fotky
    [few] { $changed } fotek
   *[other] { $changed } fotek
}{ $unfit-kind ->
    [zero] { "" }
   *[nonzero] { ". " }{ $unfit ->
        [one] { $unfit } fotka nemůže použít profil fotoaparátu
        [few] { $unfit } fotky nemohou použít profil fotoaparátu
       *[other] { $unfit } fotek nemůže použít profil fotoaparátu
    }
}{ $failed-kind ->
    [zero] { "" }
   *[nonzero] { ". " }{ $failed ->
        [one] Selhala { $failed } fotka
        [few] Selhaly { $failed } fotky
       *[other] Selhalo { $failed } fotek
    }
}
# When nothing changed, the operation does not appear. { $unfit-kind } chooses
# between the two bases; the failed clause follows either.
develop-status-nothing-changed = { $unfit-kind ->
    [zero] Nic se nezměnilo. Fotky už tak vypadají
   *[nonzero] Nic se nezměnilo. { $unfit ->
        [one] { $unfit } fotka nemůže použít profil fotoaparátu
        [few] { $unfit } fotky nemohou použít profil fotoaparátu
       *[other] { $unfit } fotek nemůže použít profil fotoaparátu
    }
}{ $failed-kind ->
    [zero] { "" }
   *[nonzero] { ". " }{ $failed ->
        [one] Selhala { $failed } fotka
        [few] Selhaly { $failed } fotky
       *[other] Selhalo { $failed } fotek
    }
}

# The reset confirmation, with complete title, text, and accept messages.
# { $count } is the numeric number of photos to reset.
develop-reset-question = Resetovat úpravy { $count ->
    [one] { $count } fotky
    [few] { $count } fotek
   *[other] { $count } fotek
}?
develop-reset-text = Úpravy, vrstvy, ořez a opravy se odstraní. Historie každé fotky ve Vyvolání uchovává dřívější úpravy.
develop-reset-accept = Resetovat úpravy

# The presets panel and its save and manage dialogs. DialogCancel is shared;
# the action labels are scoped to the Develop dialogs.
develop-presets-title = Předvolby
develop-save-as-preset = Uložit jako předvolbu…
develop-save-as-preset-hint = Uložte úpravy a look pro další fotky
develop-save-as-preset-disabled-hint = Tato fotka nemá žádné úpravy k uložení
develop-rename-or-delete = Přejmenovat nebo odstranit…
develop-no-presets = Žádné uložené předvolby
develop-save-preset-title = Uložit jako předvolbu
develop-preset-name-hint = Název
develop-preset-replace-warning = Tím se nahradí předvolba se stejným názvem
develop-action-save = Uložit
develop-action-replace = Nahradit
develop-action-rename = Přejmenovat
develop-action-delete = Odstranit
develop-action-close = Zavřít
develop-action-import = Importovat…
develop-action-export = Exportovat…
develop-action-export-all = Exportovat vše…
# { $name } is the raw preset name.
develop-status-preset-saved = Uložena předvolba „{ $name }“
# { $name } is the raw new preset name.
develop-status-preset-renamed = Předvolba přejmenována na „{ $name }“
develop-status-preset-name-taken = Předvolba s tímto názvem už existuje
develop-error-preset-rename = Nepodařilo se přejmenovat předvolbu: { $technical-details }
# { $name } is the raw deleted preset name.
develop-status-preset-deleted = Odstraněna předvolba „{ $name }“
develop-error-import-presets-save = Nepodařilo se uložit předvolby importu: { $technical-details }
develop-error-presets-save = Nepodařilo se uložit předvolby: { $technical-details }
# A standalone count label beside a preset name in the manage list, formatted
# immediately for that widget, never embedded in a status sentence.
develop-setting-count = { $count ->
    [one] { $count } nastavení
    [few] { $count } nastavení
   *[other] { $count } nastavení
}

# The shared manage list of preset_dialog.rs.
develop-manage-empty = Nic není uloženo
develop-rename-disabled-hint = Zadejte název, který se ještě nepoužívá

# Layer templates: the toolbar menu, the dialogs, the reports, and the
# mask-doubt signs. Template names and paths are raw values; raw name lists are
# joined only as raw list values when the status is rendered.
develop-add-layer-template-menu = Přidat šablonu vrstev
develop-templates-menu = Šablony
develop-templates-menu-hint = Použijte stejné vrstvy ve více fotkách
develop-no-templates = Zatím žádné šablony
develop-save-as-template = Uložit jako šablonu…
develop-save-as-template-hint = Uložte vrstvy s jejich maskami pro použití v dalších fotkách
develop-save-as-template-disabled-hint = Tato fotka nemá žádné vrstvy
develop-manage-templates = Spravovat šablony…
# { $count } is the numeric number of layers the template adds.
develop-template-add-hint = Přidat { $count ->
    [one] { $count } vrstvu
    [few] { $count } vrstvy
   *[other] { $count } vrstev
}
# A standalone count label beside a template name in the manage list, formatted
# immediately for that widget, never embedded in a status sentence.
develop-layer-count = { $count ->
    [one] { $count } vrstva
    [few] { $count } vrstvy
   *[other] { $count } vrstev
}
# { $doubt } is a stable select key of the mask doubt; the click instruction is
# part of the complete hint message, after the line break.
develop-mask-doubt-hint = { $doubt ->
    [painted] Tato maska byla namalována pro jinou fotku. Zkontrolujte, zda sedí
    [found-subject] Toto bylo v této fotce hledáno znovu. Zkontrolujte, zda jde o správnou oblast
   *[missing-subject] V této fotce nebylo nalezeno nic vhodného, proto je vrstva skrytá. Zvolte její oblast a poté vrstvu zobrazte
}.{ "\u000A" }Klikněte pro odstranění tohoto znaku.
# { $added } and { $missing } are numeric; { $missing-kind } and { $check-kind }
# are stable select keys ("zero"/"nonzero") for the complete clauses.
develop-status-layers-added = { $added ->
    [one] Přidána { $added } vrstva
    [few] Přidány { $added } vrstvy
   *[other] Přidáno { $added } vrstev
}{ $missing-kind ->
    [zero] { "" }
   *[nonzero] { ". " }{ $missing ->
        [one] { $missing } vrstva bez odpovídající oblasti je skrytá
        [few] { $missing } vrstvy bez odpovídající oblasti jsou skryté
       *[other] { $missing } vrstev bez odpovídající oblasti je skrytých
    }
}{ $check-kind ->
    [zero] { "" }
   *[nonzero] { ". " }Zkontrolujte masky označené ⚠
}
develop-layer-templates-title = Šablony vrstev
# { $name } is the raw template name.
develop-status-template-saved = Uložena šablona „{ $name }“
# { $name } is the raw new template name.
develop-status-template-renamed = Šablona přejmenována na „{ $name }“
# { $name } is the raw deleted template name.
develop-status-template-deleted = Odstraněna šablona „{ $name }“
develop-status-no-layers-to-save = Nejsou žádné vrstvy k uložení
develop-error-template-save = Nepodařilo se uložit šablonu: { $technical-details }
develop-error-templates-save = Nepodařilo se uložit šablony: { $technical-details }
develop-error-templates-import = Nepodařilo se importovat šablony vrstev: { $technical-details }
# { $count } is the numeric number of imported templates; { $path } is the raw
# path; { $renamed-kind } and { $mask-check-kind } are stable select keys;
# { $names } are the raw final template names, joined only at render.
develop-status-templates-imported = { $count ->
    [one] Importována { $count } šablona
    [few] Importovány { $count } šablony
   *[other] Importováno { $count } šablon
} z { $path }{ $renamed-kind ->
    [zero] { "" }
   *[nonzero] { ". " }Konflikty přejmenovány; výsledné názvy: { $names }
}{ $mask-check-kind ->
    [zero] { "" }
   *[nonzero] { ". " }Po použití zkontrolujte masky označené ⚠
}
develop-status-template-gone = Šablona už není uložená
# { $count } is the numeric number of exported templates; { $path } is raw.
develop-status-templates-exported = { $count ->
    [one] Exportována { $count } šablona
    [few] Exportovány { $count } šablony
   *[other] Exportováno { $count } šablon
} do { $path }
develop-error-templates-export = Nepodařilo se exportovat šablony vrstev: { $technical-details }
# { $name } is the raw template name.
develop-status-adding-template = Přidávání „{ $name }“…
# { $name } is the raw template name; { $count } is the numeric photo count.
develop-status-adding-template-to = Přidávání „{ $name }“ do { $count ->
    [one] { $count } fotky
    [few] { $count } fotek
   *[other] { $count } fotek
}…
develop-error-add-layers = Nepodařilo se přidat vrstvy: { $technical-details }
# { $changed }, { $check }, and { $failed } are numeric; { $check-kind } and
# { $failed-kind } are stable select keys ("zero"/"nonzero").
develop-status-templates-added = Přidány vrstvy do { $changed ->
    [one] { $changed } fotky
    [few] { $changed } fotek
   *[other] { $changed } fotek
}{ $check-kind ->
    [zero] { "" }
   *[nonzero] { ". " }Zkontrolujte masky { $check ->
        [one] { $check } fotky
        [few] { $check } fotek
       *[other] { $check } fotek
    } ve Vyvolání, označené ⚠
}{ $failed-kind ->
    [zero] { "" }
   *[nonzero] { ". " }{ $failed ->
        [one] Selhala { $failed } fotka
        [few] Selhaly { $failed } fotky
       *[other] Selhalo { $failed } fotek
    }
}
# The app-supplied filter name of the native template file dialogs. The default
# filename payloads stay unchanged raw values.
develop-template-file-filter = Šablony vrstev
develop-save-template-title = Uložit vrstvy jako šablonu
develop-template-name-hint = Název, například Portrét
# { $count } is the raw numeric number of selected layers.
develop-template-only-selected = Jen vybrané ({ $count })
# { $count } is the raw numeric number of all layers.
develop-template-whole-stack = Všechny vrstvy ({ $count })
develop-template-masks-note = Masky se ukládají také. Objekty, osoby a obloha se v každé fotce hledají znovu.
develop-template-replace-warning = Tím se nahradí šablona se stejným názvem

# The lens panel. Lens names, camera names, and diagnostics are raw values and
# stay verbatim. Unit suffixes (" mm", "f/…") and the numeric slider formats
# stay raw, like the other Develop units. The *-kind arguments are stable
# select keys, so each text is one complete message whose branches a
# translation can reword.
develop-lens-correct = Korekce objektivu
develop-lens-correct-hint = Vypnutím porovnáte. Nastavení se zachovají.
develop-lens-profile-title = Profil
develop-lens-manual-title = Ruční
develop-lens-reset = Resetovat
develop-lens-fringes-title = Barevné okraje na světlých hranách
develop-lens-zoom-hint = Přibližte na 100 %, abyste to posoudili.
develop-lens-applies-hint = Platí pro celou fotku, před všemi vrstvami.
# Slider labels shared by the manual group and the profile amounts.
develop-lens-distortion = Zkreslení
develop-lens-corners = Rohy
develop-lens-red-cyan = Červená / azurová
develop-lens-blue-yellow = Modrá / žlutá
develop-lens-purple = Fialová
develop-lens-green = Zelená
develop-lens-use-profile = Použít profil objektivu
develop-lens-use-profile-hint = Z Lensfun, importovaného profilu XML nebo z samotné fotky
develop-lens-choose = Vybrat objektiv…
# The hover text of the Import… button (develop-action-import).
develop-lens-import-hint = Importovat profily objektivů Lensfun XML nebo XML.GZ
develop-lens-source-database = Databáze
develop-lens-source-database-hint = Z Lensfun nebo z profilu, který jste importovali
develop-lens-source-embedded = Z fotky
# Also the weak text below an embedded profile; same words, one message.
develop-lens-source-embedded-hint = Uloženo ve fotce fotoaparátem
# { $name } is the raw detected lens name.
develop-lens-found = Nalezeno: { $name }
develop-lens-photo-contains-profile = Fotka obsahuje profil.
# { $stored-kind } is "known" with the raw stored lens name in { $lens }, or
# "unknown" without one.
develop-lens-not-found = { $stored-kind ->
    [known] Určitě nenalezeno: { $lens }
   *[unknown] Fotka neobsahuje název objektivu.
}
develop-lens-finished-photo-hint = Mnoho fotoaparátů už hotové fotky koriguje. Nejprve zkontrolujte rovné čáry.
develop-lens-search-hint = Hledat, například: 24-70 2.8
# { $source } is a stable select key ("imported"/"lensfun"); { $name } is the
# raw lens name, shown verbatim by both branches.
develop-lens-choice-name = { $source ->
    [imported] { $name } (importovaný)
   *[lensfun] { $name }
}
# { $found-kind } is a stable select key ("none"/"some"/"capped"); { $count }
# and { $shown } are numeric.
develop-lens-search-count = { $found-kind ->
    [none] Žádný objektiv nenalezen
    [some] Nalezeno: { $count }
   *[capped] Zobrazeno { $shown } z { $count }
}
develop-lens-focal-length-hint = Ohnisková vzdálenost
develop-lens-aperture-hint = Clona. Potřebná k opravě tmavých rohů
# { $profile-kind } is a stable select key ("embedded"/"database").
develop-lens-amount-missing-hint = { $profile-kind ->
    [embedded] Fotka to neobsahuje, nebo ne v známé podobě
   *[database] Pro tento objektiv nezměřeno
}
develop-lens-remove-fringes = Odstranit barevné okraje
develop-error-lens-correction = Tuto korekci objektivu nelze použít: { $technical-details }
develop-status-lens-profile-unusable = Tento profil objektivu nelze pro tuto fotku použít
develop-error-lens-profiles-import = Nepodařilo se importovat profily objektivů: { $technical-details }
# The app-supplied filter name of the native lens-profile file dialog.
develop-lens-file-filter = Profily Lensfun XML
develop-status-lens-profile-already-imported = Tento soubor profilu objektivu je už importovaný
# The structured import report. { $added } and { $more } are numeric;
# { $renamed-shape } is a stable select key ("none"/"one"/"two"/"three"/
# "more") that selects how many raw old/new name pairs the message shows, so
# no renamed list is flattened into an English string. The string literals
# keep the exact spaces and punctuation of the previous status.
develop-status-lens-profiles-imported = { $added ->
    [one] Importován { $added } záznam profilu objektivu
    [few] Importovány { $added } záznamy profilu objektivu
   *[other] Importováno { $added } záznamů profilu objektivu
}{ $renamed-shape ->
    [none] { "" }
    [one] { "; přejmenováno " }„{ $old-1 }“ → „{ $new-1 }“
    [two] { "; přejmenováno " }„{ $old-1 }“ → „{ $new-1 }“, „{ $old-2 }“ → „{ $new-2 }“
    [three] { "; přejmenováno " }„{ $old-1 }“ → „{ $new-1 }“, „{ $old-2 }“ → „{ $new-2 }“, „{ $old-3 }“ → „{ $new-3 }“
   *[more] { "; přejmenováno " }„{ $old-1 }“ → „{ $new-1 }“, „{ $old-2 }“ → „{ $new-2 }“, „{ $old-3 }“ → „{ $new-3 }“ a další: { $more }
}

# The look panel. Look and profile names, camera names, and diagnostics are
# raw values and stay verbatim. Camera-profile presentation reuses the shared
# develop-profile-* messages through develop::profile_text.
develop-look-profile-label = Profil fotoaparátu
develop-look-profile-label-hint = Jak se světlo změřené fotoaparátem stane barvami
# The raw file diagnostic is identified as technical details.
develop-look-profile-not-used = ⚠ Profil se nepoužívá: { $technical-details }
# { $camera } is the raw camera name.
develop-look-default-for-camera = Použít pro nové fotky z { $camera }
# { $group } is a stable select key ("color"/"film"/"cinema"/"black-white"/
# "imported") of the look group, never the translated label.
develop-look-group = { $group ->
    [color] Barva
    [film] Film
    [cinema] Kino
    [black-white] ČB
   *[imported] Importovaný
}
develop-look-empty-hint = Importujte barevné tabulky (.cube), abyste je mohli použít zde.
# The hover text of the Import… button (develop-action-import).
develop-look-import-button-hint = Barevné tabulky (.cube) a profily fotoaparátů (.dcp)
# { $name } is the raw look name; the raw file diagnostic is identified as
# technical details.
develop-look-not-used = ⚠ „{ $name }“ se nepoužívá: { $technical-details }
develop-look-amount = Množství
# The display name of the tile that stands for the photo without a look. The
# functional name of that synthetic look stays unchanged.
develop-look-none = Žádný
# { $look-kind } is "none" or "some" with the raw look name in { $name }.
develop-look-section-title = { $look-kind ->
    [none] Looky
   *[some] Looky: { $name }
}
develop-look-remove-from-list = Odebrat ze seznamu
# { $name } is the raw shown name of the imported file. This text came from a
# Rust line-continuation literal; the whitespace is byte-identical.
develop-look-remove-hint = Odebrat „{ $name }“ ze seznamu. Fotky, které ho používají, zůstanou jak jsou, a můžete ho importovat znovu
develop-error-look-previews = Nepodařilo se zobrazit looky: { $technical-details }
develop-error-look-list-store = Nepodařilo se uložit seznam looků: { $technical-details }
develop-error-look-import = Nepodařilo se importovat look: { $technical-details }
# The structured import status. { $kind } is a stable select key
# ("look"/"profile-camera"/"profile"); { $name } and { $camera } are raw
# values shown verbatim by the branches that use them.
develop-status-look-imported = { $kind ->
    [look] Importován look „{ $name }“
    [profile-camera] Importován profil „{ $name }“ pro { $camera }
   *[profile] Importován profil „{ $name }“
}
# The app-supplied filter name of the native look file dialog.
develop-look-file-filter = Looky a profily fotoaparátů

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
develop-layers-add-menu = + Vrstva
develop-layers-add-question = Kterou oblast má změnit?
develop-layers-whole-photo = Celá fotka
develop-layers-add-menu-hint = Přidat vrstvu se všemi úpravami, pro celou fotku nebo její část
develop-layers-action-group = Skupina
develop-layers-action-duplicate = Duplikovat
develop-layers-action-ungroup = Zrušit skupinu
develop-layers-save-as-template = Uložit jako šablonu…
# The toolbar button hints, combined with their shortcut by shortcut-hint.
develop-layers-group-hint = Seskupit vybrané vrstvy
develop-layers-duplicate-hint = Duplikovat vybrané vrstvy
develop-layers-delete-hint = Odstranit vybrané vrstvy
develop-layers-select-first-hint = Nejprve vyberte vrstvu
develop-layers-nodes-toggle = Uzly
develop-layers-nodes-toggle-hint = Zobrazit vrstvy a masky jako propojené uzly, aby se masky daly přesouvat mezi vrstvami
# Also the hover text of the background node in the node view.
develop-layers-background-hint = Upravit celou fotku
# Also the plain hover text of the eye button in the node view.
develop-layers-show-hide = Zobrazit nebo skrýt
# { $collapsed-kind } is a stable select key ("collapsed"/"expanded").
develop-layers-group-visibility-hint = { $collapsed-kind ->
    [collapsed] Zobrazit vrstvy v této skupině
   *[expanded] Skrýt vrstvy v této skupině
}
develop-layers-color-tag-hint = Změnit barvu
develop-layers-move-down-hint = Posunout dolů
develop-layers-move-up-hint = Posunout nahoru
# { $modifiers } is the raw formatted command modifier of the platform. The
# newline is byte-identical to the previous literal.
develop-layers-name-hint = Dvojklikem přejmenujete, pravým tlačítkem zobrazíte další možnosti.{ "\u000A" }{ $modifiers }+klik a Shift+klik vyberou několik vrstev.
develop-layers-opacity = Krytí
develop-layers-blend-mode = Režim prolínání
# { $count } is the numeric number of layers in the group.
develop-layers-group-count = Skupina: { $count ->
    [one] { $count } vrstva
    [few] { $count } vrstvy
   *[other] { $count } vrstev
}
develop-layers-add-for = Přidat vrstvu pro

# The mask section, the mask shape settings, and the brush settings.
develop-layers-add-area-menu = + Oblast
develop-layers-add-area-hint = Přidat oblast do masky této vrstvy
develop-layers-show-mask = Zobrazit masku
develop-layers-show-mask-hint = Obarvit maskovanou oblast červeně. Vrstvy bez změn ji zobrazují vždy
develop-layers-whole-photo-mask-note = Vrstva mění celou fotku.
develop-layers-edit-mask-hint = Upravit tuto masku
develop-layers-remove-hint = Odebrat
develop-layers-feather = Prolnutí
develop-layers-edge-smoothness = Hladkost okraje
develop-layers-edge-smoothness-hint = Ignorovat šum a jemnou texturu v jasových a barevných rozsazích
develop-layers-density = Hustota
develop-layers-invert = Invertovat
develop-layers-linear-gradient-note = Tahem za úchyty na fotce. Plný účinek začíná u zelené.
develop-layers-radial-gradient-note = Tahem za úchyty na fotce: zelená posouvá, červená mění velikost, modrá otáčí.
develop-layers-brush-paint = Malovat
develop-layers-brush-paint-hint = Přidat do masky
develop-layers-brush-erase = Mazat
develop-layers-brush-erase-hint = Odebrat z masky (nebo podržte Alt při malování)
develop-layers-brush-clear = Vymazat
develop-layers-darkest = Nejtmavší
develop-layers-brightest = Nejsvětlejší
# Also the smoothness slider of the color range in the area tools.
develop-layers-smoothness = Hladkost
# Also the pick label of the color range in the area tools.
develop-layers-pick-from-photo = Vybrat z fotky
develop-layers-pick-luminance-hint = Klikněte na fotku, abyste tam vybrali její jas
# This text came from a Rust line-continuation literal; the whitespace is
# byte-identical to the previous text.
develop-layers-subject-note = Vybráno podle barvy. Pokud něco chybí, nakreslete další obdélník nástrojem Objekt, nebo malujte štětcem.
# Also the weak note of the people mask in the people tool.
develop-layers-sky-note = Pokud něco chybí nebo je toho moc, přidejte štětec.
develop-layers-brush-size = Velikost
develop-layers-brush-hardness = Tvrdost
develop-layers-brush-strength = Síla
develop-layers-pen-pressure = Tlak pera
develop-layers-brush-note = Tahem po fotce malujete. Klávesy [ a ] mění velikost.

# The area tools: the color range and the canvas note of the active tool.
develop-areas-remove-color-hint = Kliknutím odeberete
develop-areas-pick-color-hint = Klikněte na barvu ve fotce. Shift+klik přidá další barvu
develop-areas-tolerance = Tolerance
# { $note } is a stable select key of the canvas note.
develop-canvas-note = { $note ->
    [camera-jpeg] JPEG fotoaparátu
    [before] Před
    [guides] Kreslete čáry podél hran, které mají být svislé nebo vodorovné
    [repair] Klikněte na skvrnu nebo červené oko, nebo je přemalujte
    [brush-dodge] Malujte, aby to bylo světlejší. Alt to vrátí
    [brush-burn] Malujte, aby to bylo tmavší. Alt to vrátí
    [brush] Malujte. Alt maže
    [linear] Táhněte od plného účinku do místa, kde končí
    [radial] Táhněte od středu k okraji
    [luminance] Klikněte na jas, abyste ho vybrali
    [range-color] Klikněte na barvu, abyste ji vybrali. Shift+klik přidá další barvu
    [hue] Klikněte na barvu, nebo ji zvolte v barevném kolečku
    [subject] Táhněte obdélník kolem celého objektu
    [mixer-color] Klikněte na barvu, kterou chcete změnit
    [grey] Klikněte na něco, co má být šedé
   *[color-chart] Přesuňte rohy na rohy 24 barevných políček
}

# The people tool and the retouch menu. The part and retouch names that are
# stored as layer names stay raw through parts_name and Retouch::name; these
# selects are the display mapping with stable keys.
# { $part } is a stable select key of a person part.
develop-person-part-name = { $part ->
    [person] Celá osoba
    [head] Hlava
    [hair] Vlasy
    [clothes] Oblečení
    [face-skin] Pleť obličeje
    [body-skin] Pleť těla
    [eyes] Oči
    [irises] Duhovky
    [eyebrows] Obočí
    [lips] Rty
   *[teeth] Zuby
}
# { $part } is a stable select key of a person part.
develop-person-part-hint = { $part ->
    [person] S oblečením a tím, co drží
    [head] Vlasy, obličej, klobouky a brýle, bez krku
    [hair] I vousy, pokud jsou dlouhé
    [clothes] Vše, co má na sobě
    [face-skin] Bez očí, obočí a úst, například pro vyhlazení
    [body-skin] Krk, paže, ruce a nohy
    [eyes] Vše mezi víčky obou očí
    [irises] Barevná část obou očí se zornicemi
    [eyebrows] Obě obočí
    [lips] Bez vnitřku úst
   *[teeth] Vnitřek otevřených úst
}
# Also the "People" menu button of the layers panel.
develop-people-name = Lidé
develop-people-retouch-label = Retuš
develop-people-remove-blemishes = Odstranit nedokonalosti
develop-people-remove-blemishes-hint = Opravit pupínky a malé skvrny na obličejích. Potom můžete změnit každou opravu
develop-people-remove-red-eyes = Odstranit červené oči
develop-people-remove-red-eyes-hint = Ztmavit zornice, které jsou červené od blesku
# { $retouch } is a stable select key. The English branches are
# byte-identical to Retouch::name, which stays the stored layer name.
develop-retouch-name = { $retouch ->
    [smooth-skin] Vyhlazení pleti
    [brighten-eyes] Zesvětlení očí
   *[whiten-teeth] Zbělení zubů
}
# { $retouch } is a stable select key, shared with develop-retouch-name. The
# smooth-skin text came from a Rust line-continuation literal; the whitespace
# is byte-identical.
develop-retouch-hint = { $retouch ->
    [smooth-skin] Přidá vrstvu, která pleť vyhladí a zachová její póry. Změňte ji na kartě Detail
    [brighten-eyes] Přidá vrstvu, která všechny oči zesvětlí a vyjasní
   *[whiten-teeth] Přidá vrstvu, která zuby zesvětlí a zbaví žlutého nádechu
}
develop-people-choose = Vybrat lidi…
develop-people-choose-hint = Najít lidi na této fotce znovu, abyste vybrali jen některé z nich
develop-people-everyone = Všichni
develop-people-everyone-hint = Vybrat tyto části všech lidí
develop-people-person-hint = Vybrat jen tuto osobu. Kliknutím na další je přidáte
# { $number } is the numeric 1-based index of the portrait.
develop-people-person-number = Osoba { $number }

# The node view. The window title is display-only; the window keeps the
# stable identity salt "Nodes" in node_view.rs.
develop-nodes-title = Uzly
develop-nodes-photo = Fotka
develop-nodes-look = Look
develop-nodes-result = Výsledek
develop-nodes-mask = Maska
develop-nodes-drag-layer-hint = Přetáhněte ji na jinou vrstvu, abyste změnili pořadí
develop-nodes-drag-mask-hint = Přetáhněte ji na jinou vrstvu, abyste ji tam použili. Pokud má masku, vymění se
# The node summary wrappers take each part as a complete message or raw value
# in a named argument, so translations reorder the parts instead of
# assembling fragments; a single part needs no wrapper.
develop-nodes-summary-two = { $first } · { $second }
develop-nodes-summary-three = { $first } · { $second } · { $third }
# { $count } is the numeric number of layers in the group.
develop-nodes-layer-count = { $count ->
    [one] { $count } vrstva
    [few] { $count } vrstvy
   *[other] { $count } vrstev
}
develop-nodes-mask-empty = Prázdná
# { $shape } is the display name of the first mask component, formatted as a
# complete message; { $count } is the numeric number of the other ones.
develop-nodes-mask-summary = { $shape } + { $count }

# Shared selects of the layers and mask UI. The English branches are
# byte-identical to the previous Debug and literal texts.
# { $mode } is a stable select key of a blend mode.
develop-blend-mode-name = { $mode ->
    [normal] Normální
    [multiply] Násobení
    [screen] Clona
    [overlay] Překrytí
    [soft-light] Měkké světlo
    [hard-light] Tvrdé světlo
    [color] Barva
    [luminosity] Jas
    [hue] Odstín
    [saturation] Sytost
    [difference] Rozdíl
    [lighter-color] Světlejší barva
   *[darker-color] Tmavší barva
}
# { $combine } is a stable select key of a mask combine mode.
develop-mask-combine-name = { $combine ->
    [add] Přidat
    [subtract] Odebrat
   *[intersect] Protnout
}
# { $shape } is a stable select key of a mask shape or area tool; { $parts }
# is the display name of the people parts, formatted as a complete message
# and used only by the people branch. The English branches are byte-identical
# to shape_name, which stays the stored functional name.
develop-mask-shape-name = { $shape ->
    [linear-gradient] Lineární přechod
    [radial-gradient] Radiální přechod
    [brightness-range] Jasový rozsah
    [color-range] Barevný rozsah
    [color-wheel] Barevné kolečko
    [brush] Štětec
    [subject] Objekt
    [people] { $parts }
    [sky] Obloha
    [ai-subject] AI objekt
   *[ai-sky] AI obloha
}

# Statuses of the layers, areas, people, and nodes. Counts are numeric
# arguments with plurals or stable select keys; names are raw values.
# { $count } is the numeric number of deleted layers.
develop-status-layers-deleted = { $count ->
    [one] Odstraněna { $count } vrstva
    [few] Odstraněny { $count } vrstvy
   *[other] Odstraněno { $count } vrstev
}
# { $count } is the numeric number of duplicated layers.
develop-status-layers-duplicated = { $count ->
    [one] Duplikována { $count } vrstva
    [few] Duplikovány { $count } vrstvy
   *[other] Duplikováno { $count } vrstev
}
# { $count } is the numeric number of grouped layers.
develop-status-layers-grouped = { $count ->
    [one] Seskupena { $count } vrstva
    [few] Seskupeny { $count } vrstvy
   *[other] Seskupeno { $count } vrstev
}
develop-status-group-dissolved = Skupina rozpuštěna
# { $name } is the raw name of the added layer.
develop-status-layer-added = Přidána vrstva: { $name }
develop-status-looking-for-subject = Hledání objektu…
develop-status-subject-selected = Objekt vybrán. Upřesněte ho dalšími obdélníky nebo štětcem
develop-status-looking-for-sky = Hledání oblohy…
develop-status-sky-selected = Obloha vybrána. Upřesněte ji štětcem
# Also the label while the people mask searches in the people tool.
develop-status-looking-for-people = Hledání lidí…
# { $found-kind } is a stable select key ("none"/"one"/"many"); { $count } is
# the numeric number of faces and is used only by the many branch.
develop-status-faces-found = { $found-kind ->
    [none] Nebyly nalezeny žádné obličeje
    [one] Nalezen jeden obličej
   *[many] Nalezeno obličejů: { $count }
}
develop-status-no-face-found = Nebyl nalezen žádný obličej. Zkontrolujte, zda jsou vybrané správné věci
# { $name } is the raw stored name of the selected parts.
develop-status-parts-selected = Vybráno: { $name }. Vpravo zvolte další části
# { $moved-kind } is a stable select key ("exchanged"/"moved").
develop-status-mask-moved = { $moved-kind ->
    [exchanged] Vyměněny masky obou vrstev
   *[moved] Maska přesunuta na druhou vrstvu
}

# Errors of the layers, areas, people, and nodes. Structured service and task
# errors map at the app boundary; unmapped diagnostics stay raw technical
# details after the colon, byte-identical to the old contexts.
develop-error-layers-delete = Nepodařilo se odstranit vrstvy: { $technical-details }
develop-error-layers-duplicate = Nepodařilo se duplikovat vrstvy: { $technical-details }
develop-error-layers-toggle = Nepodařilo se přepnout vrstvy: { $technical-details }
develop-error-layers-group = Nepodařilo se seskupit vrstvy: { $technical-details }
develop-error-layers-ungroup = Nepodařilo se zrušit skupinu: { $technical-details }
# Shared by the layers panel and the node view.
develop-error-layer-toggle = Nepodařilo se přepnout vrstvu: { $technical-details }
# Shared by the layers panel and the node view.
develop-error-layer-move = Nepodařilo se přesunout vrstvu: { $technical-details }
develop-error-layer-color-tag = Nepodařilo se nastavit barevný štítek: { $technical-details }
develop-error-layer-thumbnail = Nepodařilo se vykreslit náhled vrstvy: { $technical-details }
develop-error-layer-rename = Nepodařilo se přejmenovat vrstvu: { $technical-details }
develop-error-layer-opacity = Nepodařilo se nastavit krytí: { $technical-details }
develop-error-layer-blend-mode = Nepodařilo se nastavit režim prolínání: { $technical-details }
develop-error-layer-adjustments = Nepodařilo se změnit úpravy: { $technical-details }
develop-error-mask-combine = Nepodařilo se nastavit režim kombinování: { $technical-details }
develop-error-mask-remove = Nepodařilo se odebrat masku: { $technical-details }
develop-error-mask-feather = Nepodařilo se nastavit prolnutí: { $technical-details }
develop-error-mask-edge-smoothness = Nepodařilo se nastavit hladkost okraje: { $technical-details }
develop-error-mask-density = Nepodařilo se nastavit hustotu: { $technical-details }
develop-error-mask-invert = Nepodařilo se invertovat masku: { $technical-details }
# Shared by the layers panel, the area tools, and the people tool.
develop-error-mask-change = Nepodařilo se změnit masku: { $technical-details }
develop-error-mask-clear-strokes = Nepodařilo se vymazat tahy: { $technical-details }
develop-error-mask-add = Nepodařilo se přidat masku: { $technical-details }
develop-error-layer-add = Nepodařilo se přidat vrstvu: { $technical-details }
develop-error-range-color-pick = Nepodařilo se vybrat barvu rozsahu: { $technical-details }
# Shared by the area tools and the people tool.
develop-error-nothing-selected = Nic nevybráno: { $technical-details }
develop-error-nothing-changed = Nic se nezměnilo: { $technical-details }
develop-error-mask-move = Nepodařilo se přesunout masku: { $technical-details }

# The crop tool. Fixed ratio names are raw numeric readouts in Rust
# ("{long} : {short}"), so only the worded ones are catalog messages.
develop-crop-ratio-label = Poměr
develop-crop-ratio-free = Volný
develop-crop-ratio-original = Původní
develop-crop-swap = Prohodit
develop-crop-swap-hint = Prohodit šířku a výšku
develop-crop-straighten = Narovnat
develop-crop-perspective-vertical = Svislé
develop-crop-perspective-horizontal = Vodorovné
# The turn buttons keep their icons in the catalog message, so Rust does not
# assemble the icon and the word from fragments.
develop-crop-turn-left = ⟲ Vlevo
develop-crop-turn-left-hint = Otočit o 90° proti směru hodinových ručiček
develop-crop-turn-right = ⟳ Vpravo
develop-crop-turn-right-hint = Otočit o 90° po směru hodinových ručiček
develop-crop-flip = Převrátit
develop-crop-flip-hint = Prohodit levou a pravou stranu
develop-crop-reset = Resetovat
develop-crop-reset-hint = Zobrazit celou fotku tak, jak byla pořízena
# Shared by the crop and the repair tool.
develop-done = Hotovo
develop-crop-done-hint = Zavřít nástroj ořezu (Enter)
develop-crop-straighten-by-lines = Narovnat podle čar
# { $upright } is a stable select key ("level"/"vertical"/"full"). The hints
# are complete messages: the previous ", by lines that are found in it" suffix
# is part of each branch, not assembled in Rust.
develop-crop-upright-name = { $upright ->
    [level] Vodováha
    [vertical] Svisle
   *[full] Plné
}
develop-crop-upright-hint = { $upright ->
    [level] Jen otočit fotku podle čar, které se v ní najdou
    [vertical] Udělat stěny a další svislé čáry rovnoběžnými podle čar, které se v ní najdou
   *[full] Udělat svislé a vodorovné čáry rovnoběžnými podle čar, které se v ní najdou
}
develop-crop-draw-lines = Kreslit čáry
# The previous Rust line-continuation literal is byte-identical here.
develop-crop-draw-lines-hint = Kreslete podél hran, které mají být svislé nebo vodorovné. Jedna čára fotku otočí. Dvě stejného druhu opraví i perspektivu
develop-crop-remove-lines = Odebrat čáry
develop-crop-remove-lines-hint = Fotka zůstane jak je
develop-status-crop-line-too-strong = Tato čára by potřebovala příliš silnou korekci
develop-status-looking-for-lines = Hledání čar…
develop-status-photo-straightened = Fotka narovnána

# The repair tool.
develop-error-repairs-place = Nepodařilo se umístit opravy: { $technical-details }
develop-error-repair-move = Nepodařilo se přesunout opravu: { $technical-details }
develop-error-repair-source-move = Nepodařilo se přesunout zdroj: { $technical-details }
develop-error-nothing-repaired = Nic neopraveno: { $technical-details }
develop-error-repair-delete = Nepodařilo se odstranit opravu: { $technical-details }
develop-status-repair-deleted = Oprava odstraněna
develop-error-repair-change = Nepodařilo se změnit opravu: { $technical-details }
# { $number } is the raw 1-based index of the selected repair, { $count } the
# raw total number of repairs.
develop-repair-selected = Oprava { $number } z { $count }
develop-repair-new = Nové opravy
# { $kind } is a stable select key ("heal"/"clone"/"red-eye").
develop-repair-kind-name = { $kind ->
    [heal] Retušování
    [clone] Klonování
   *[red-eye] Červené oči
}
develop-repair-kind-hint = { $kind ->
    [heal] Použije strukturu jiné části s barvou a jasem kolem skvrny
    [clone] Zkopíruje jinou část tak, jak je
   *[red-eye] Ztmaví červenou zornici. Vše ostatní v kruhu zůstane
}
develop-repair-size = Velikost
develop-repair-softness = Měkkost
develop-repair-other-source = Jiný zdroj
develop-repair-other-source-hint = Použijte jinou část fotky. Můžete také táhnout bílý kruh
# Combined with its shortcut by shortcut-hint, like the toolbar hints.
develop-repair-delete-hint = Odstranit tuto opravu
develop-repair-delete-all = Odstranit vše
develop-error-repairs-delete = Nepodařilo se odstranit opravy: { $technical-details }
# { $count } is the raw number of deleted repairs. The previous English used
# the plural for every count, also for one; that output stays byte-identical.
develop-status-repairs-deleted = Odstraněny opravy: { $count }
develop-repair-note = Opravy mění fotku pod všemi vrstvami a úpravami.

# The repair search.
develop-repair-search-dust = Prach
develop-repair-search-sensitivity = Citlivost
develop-repair-search-dust-hint = Opravit malé tmavé skvrny na hladkých plochách, například na obloze
develop-repair-search-find-dust = Najít prach
develop-repair-search-skin = Pleť
# The previous Rust line-continuation literal is byte-identical here.
develop-repair-search-blemishes-hint = Opravit pupínky a malé skvrny na obličejích. Tmavá mateřská znaménka zůstanou. Kliknutím na kruh opravu změníte nebo odstraníte
develop-repair-search-find-blemishes = Najít nedokonalosti
develop-repair-search-eyes = Oči
develop-repair-search-red-eyes-hint = Ztmavit zornice, které jsou červené od blesku. Chcete-li jednu opravit ručně, zvolte výše Červené oči a klikněte na ni
develop-repair-search-find-red-eyes = Najít červené oči
develop-repair-search-all = Všechny opravy
develop-repair-search-copy = Kopírovat
develop-repair-search-copy-hint = Pro jiné fotky se stejným prachem. Chcete-li vložit do více fotek, vyberte je v Knihovně a klikněte pravým tlačítkem na jednu z nich
develop-repair-search-paste = Vložit
develop-repair-search-paste-hint = Opravit stejná místa snímače fotoaparátu na této fotce
develop-status-looking-for-dust = Hledání prachu…
develop-status-looking-for-blemishes = Hledání nedokonalostí…
develop-status-looking-for-red-eyes = Hledání červených očí…
develop-status-pasting-repairs = Vkládání oprav…
develop-status-no-repairs-to-copy = Není co kopírovat. Červené oči jsou na jiných fotkách na jiném místě
# { $count } is the raw number of copied repairs.
develop-status-repairs-copied = { $count ->
    [one] Zkopírována { $count } oprava
    [few] Zkopírovány { $count } opravy
   *[other] Zkopírováno { $count } oprav
}
develop-error-repairs-find = Nepodařilo se najít opravy: { $technical-details }
# The search results are complete messages with raw numeric arguments, so a
# cached status renders again in another catalog. { $outside } is the raw
# number of found repairs without a source; the previous English used no noun
# for it, and that stays byte-identical.
develop-status-no-red-eyes-found = Nebyly nalezeny žádné červené oči
develop-status-no-red-eyes-found-with-outside = Nebyly nalezeny žádné červené oči. Do této fotky se nehodilo: { $outside }
develop-status-nothing-new-to-repair = Není nic nového k opravě
develop-status-nothing-new-to-repair-with-outside = Není nic nového k opravě. Do této fotky se nehodilo: { $outside }
develop-status-repairs-added = { $count ->
    [one] Přidána { $count } oprava
    [few] Přidány { $count } opravy
   *[other] Přidáno { $count } oprav
}
develop-status-repairs-added-with-outside = { $count ->
    [one] Přidána { $count } oprava. Do této fotky se nehodilo: { $outside }
    [few] Přidány { $count } opravy. Do této fotky se nehodilo: { $outside }
   *[other] Přidáno { $count } oprav. Do této fotky se nehodilo: { $outside }
}
# { $count } is the raw number of photos to repair.
develop-status-repairing-photos = { $count ->
    [one] Opravování { $count } fotky…
    [few] Opravování { $count } fotek…
   *[other] Opravování { $count } fotek…
}
# Shared by pasting into the open photo and into library photos.
develop-error-repairs-paste = Nepodařilo se vložit opravy: { $technical-details }
# The copy report for library photos. { $changed } is the raw number of
# changed photos, { $outside } of repairs without a source, { $failed } of
# failed photos. Each combination is a complete message; the previous English
# assembled them from fragments.
develop-status-repairs-pasted = { $changed ->
    [one] Opravena { $changed } fotka
    [few] Opraveny { $changed } fotky
   *[other] Opraveno { $changed } fotek
}
develop-status-repairs-pasted-with-outside = { $changed ->
    [one] Opravena { $changed } fotka
    [few] Opraveny { $changed } fotky
   *[other] Opraveno { $changed } fotek
}. { $outside ->
    [one] { $outside } oprava se do této fotky nehodila
    [few] { $outside } opravy se do této fotky nehodily
   *[other] { $outside } oprav se do této fotky nehodilo
}
develop-status-repairs-pasted-with-failed = { $changed ->
    [one] Opravena { $changed } fotka
    [few] Opraveny { $changed } fotky
   *[other] Opraveno { $changed } fotek
}. { $failed ->
    [one] Selhala { $failed } fotka
    [few] Selhaly { $failed } fotky
   *[other] Selhalo { $failed } fotek
}
develop-status-repairs-pasted-with-outside-and-failed = { $changed ->
    [one] Opravena { $changed } fotka
    [few] Opraveny { $changed } fotky
   *[other] Opraveno { $changed } fotek
}. { $outside ->
    [one] { $outside } oprava se do této fotky nehodila
    [few] { $outside } opravy se do této fotky nehodily
   *[other] { $outside } oprav se do této fotky nehodilo
}. { $failed ->
    [one] Selhala { $failed } fotka
    [few] Selhaly { $failed } fotky
   *[other] Selhalo { $failed } fotek
}

# The canvas and its zoom. { $kind } is a stable select key ("fit"/"scale");
# { $percent } is the raw numeric readout, formatted in Rust ("{:.0}") so it
# stays byte-identical; the catalog supplies the wording around it.
develop-canvas-zoom = { $kind ->
    [fit] Přizpůsobit { $percent }%
   *[scale] { $percent }%
}
develop-canvas-zoom-in-hint = Přiblížit (kolečko myši)
develop-canvas-fit-hint = Přizpůsobit oknu (dvojklik na fotku)
develop-canvas-zoom-out-hint = Oddálit (kolečko myši)
# The empty canvas reuses develop-no-photo-open for its label.
develop-canvas-choose-in-library = Vyberte jednu v knihovně

# The focus mode. { $name } is the raw stored filename of the shown photo.
# The separator and wording come from the catalog, not from Rust fragments.
develop-focus-opening = { $name }  ·  Otevírání…
# { $zoom } is the complete zoom message, formatted as a named argument.
develop-focus-zoom = { $name }  ·  { $zoom }
develop-focus-before = Před
develop-focus-before-hint = Zobrazit fotku bez úprav
develop-focus-compare-hint = Neupravená vlevo, upravená vpravo
# Combined with its shortcut by shortcut-hint, like the toolbar hints.
develop-focus-show-panels = Znovu zobrazit panely
# { $hint } is the complete shortcut hint, formatted as a named argument; the
# previous Rust concatenation appended " or Esc" to it.
develop-focus-exit = Ukončit
develop-focus-exit-hint = { $hint } nebo Esc

# The focus points.
develop-focus-points-name = Zaostřovací body
develop-focus-points-hint = Zobrazit, kam fotoaparát zaostřil
develop-focus-points-unavailable = Fotoaparát do této fotky neuložil žádné zaostřovací body

# The camera JPEG.
develop-camera-jpeg-name = JPEG fotoaparátu
develop-camera-jpeg-hint = Zobrazit JPEG, který vytvořil fotoaparát, bez vašich úprav
develop-camera-jpeg-opening = Otevírání JPEG…
develop-error-camera-jpeg-cannot-show = JPEG nelze zobrazit: { $technical-details }
develop-error-camera-jpeg-show = Nepodařilo se zobrazit JPEG: { $technical-details }

# The loupe. The "100%" corner label is a pure numeric readout and stays raw.
develop-loupe-hint = Tahem uvidíte jinou část, nebo klikněte na fotku
develop-error-loupe-update = Nepodařilo se obnovit zobrazení 100 %: { $technical-details }

# The filmstrip. All counts and dimensions are raw numbers.
develop-filmstrip-empty = Knihovna nezobrazuje žádné fotky
# { $position } is the raw 1-based position, { $count } the raw number of photos.
develop-filmstrip-position = { $position } z { $count }
# { $name } is the raw filename, { $variant } the raw copy number.
develop-filmstrip-variant = { $name }, kopie { $variant }
# { $cropped } is a stable select key ("cropped"/"neutral"); { $width } and
# { $height } are the raw pixel dimensions.
develop-filmstrip-size = { $cropped ->
    [cropped] { $width } × { $height }, oříznuto
   *[neutral] { $width } × { $height }
}

# The Develop tool bar. { $tool } is a stable select key of the button name.
# Names with their own messages reuse them: People (develop-people-name),
# Before (develop-focus-before), Compare (library-compare), Undo and Redo
# (library-undo, library-redo).
develop-tool-name = { $tool ->
    [cursor] Kurzor
    [repair] Oprava
    [gray] Šedá
    [brush] Štětec
    [linear] Lineární
    [radial] Radiální
    [brightness] Jas
    [color] Barva
    [wheel] Kolečko
    [subject] Objekt
    [dodge] Zesvětlení
    [sky] Obloha
   *[filmstrip] Filmový proužek
}
# Plain help messages, combined with their shortcut by shortcut-hint.
develop-tool-cursor-help = Vybrat vrstvy a táhnout úchyty masky
develop-tool-repair-help = Odstranit prach, nedokonalosti a tenké čáry
develop-tool-grey-help = Klikněte na něco, co má být neutrálně šedé, abyste nastavili vyvážení bílé
develop-tool-dodge-help = Zesvětlení a ztmavení: malujte části fotky světlejší nebo tmavší, postupně
develop-tool-compare-hint = Rozdělené zobrazení: neupravená vlevo, upravená vpravo. Táhněte dělítko
develop-tool-filmstrip-hint = Zobrazit fotky knihovny dole
develop-tool-export-hint = Přidat otevřenou fotku do fronty exportu
develop-tool-export-name = Export
develop-tool-mask-name = Maska
develop-tool-people-select-label = Vybrat
# Help messages with the mask suffix. { $command } is the raw formatted COMMAND
# modifier; { $shortcut } is the raw formatted key of the action. The bound and
# unbound variants are separate complete messages, so no prelocalized fragment
# is passed into another sentence. The line break after the first line is part
# of the message, byte-identical to the previous Rust "\n".
develop-tool-brush-help = Malujte oblast, kterou vrstva mění ({ $shortcut }).
    Přidává do masky vybrané vrstvy. Je-li vybrané pozadí, vytvoří vrstvu ({ $command }+Z ji odstraní).
develop-tool-brush-help-no-shortcut = Malujte oblast, kterou vrstva mění.
    Přidává do masky vybrané vrstvy. Je-li vybrané pozadí, vytvoří vrstvu ({ $command }+Z ji odstraní).
develop-tool-linear-help = Táhněte po fotce pro přechod z jedné strany na druhou.
    Přidává do masky vybrané vrstvy. Je-li vybrané pozadí, vytvoří vrstvu ({ $command }+Z ji odstraní).
develop-tool-radial-help = Táhněte po fotce pro kulatý přechod.
    Přidává do masky vybrané vrstvy. Je-li vybrané pozadí, vytvoří vrstvu ({ $command }+Z ji odstraní).
develop-tool-brightness-help = Klikněte na fotku, abyste vybrali vše se stejným jasem.
    Přidává do masky vybrané vrstvy. Je-li vybrané pozadí, vytvoří vrstvu ({ $command }+Z ji odstraní).
develop-tool-color-help = Klikněte na fotku, abyste vybrali vše se stejnou barvou.
    Přidává do masky vybrané vrstvy. Je-li vybrané pozadí, vytvoří vrstvu ({ $command }+Z ji odstraní).
develop-tool-wheel-help = Vyberte rozsah barev v barevném kolečku.
    Přidává do masky vybrané vrstvy. Je-li vybrané pozadí, vytvoří vrstvu ({ $command }+Z ji odstraní).
develop-tool-subject-help = Nakreslete obdélník kolem něčeho, abyste to vybrali.
    Přidává do masky vybrané vrstvy. Je-li vybrané pozadí, vytvoří vrstvu ({ $command }+Z ji odstraní).
develop-tool-sky-help = Vyberte oblohu bez jejích odlesků.
    Přidává do masky vybrané vrstvy. Je-li vybrané pozadí, vytvoří vrstvu ({ $command }+Z ji odstraní).
develop-tool-people-help = Retušujte osoby, nebo vyberte jejich vlasy, pleť, oči nebo jiné části.
    Výběr přidává do masky vybrané vrstvy. Je-li vybrané pozadí, vytvoří vrstvu ({ $command }+Z ji odstraní).
develop-tool-mask-help = Obarvěte masku vybrané vrstvy červeně ({ $shortcut }).
    Vrstvy bez změn ji zobrazují vždy.
develop-tool-mask-help-no-shortcut = Obarvěte masku vybrané vrstvy červeně.
    Vrstvy bez změn ji zobrazují vždy.

# Print module. Product names, printer names, paper and photo size names,
# units, and symbolic glyphs are not translated.
print-no-photos = Vyberte fotky v Knihovně, nebo otevřete jednu ve Vyvolání pro tisk.
print-photos-not-loaded = Vybrané fotky se nepodařilo načíst.
print-photos-to-print = Fotky k tisku:
print-photo-number = Fotka { $number }
print-save-as-pdf = Uložit jako PDF…
print-print = Tisk
print-presets-title = Předvolby
print-my-presets = Moje předvolby
print-save-as-preset = Uložit jako předvolbu…
print-save-as-preset-hint = Uložit aktuální nastavení pro pozdější použití
# { $name } is the raw preset name.
status-print-preset-deleted = Odstraněna předvolba tisku „{ $name }“
error-print-presets-save = Nepodařilo se uložit předvolby: { $technical-details }
status-print-preset-saved = Uložena předvolba tisku „{ $name }“
print-preset-new-name = Nový název pro „{ $name }“
print-preset-name-label = Název předvolby
print-preset-name-taken = Jiná předvolba už má tento název
status-print-preset-renamed = Předvolba tisku přejmenována na „{ $name }“
print-printer = Tiskárna
print-no-printers = Nebyly nalezeny žádné tiskárny. Místo toho uložte jako PDF.
print-choose-printer = Vyberte tiskárnu
print-printer-default = { $name } (výchozí)
print-copies = Kopie:
print-layout = Rozvržení
print-template = Šablona
print-layout-template = { $template ->
    [single-image] Jedna fotka
    [contact-sheet] Kontaktní list
   *[picture-package] Balíček fotek
}
print-rotate-to-fit = Otočit pro přizpůsobení
print-alignment = Zarovnání
print-alignment-value = { $alignment ->
   *[center] Na středu
    [top-left] Vlevo nahoře
}
# Widget prefixes keep their trailing space inside a string literal.
print-rows-prefix = { "Řádky: " }
print-columns-prefix = { "Sloupce: " }
print-spacing-prefix = { "Rozestupy: " }
print-cells = Buňky:
print-cell-size = { $width }×{ $height } mm
print-add-cell = + Přidat buňku
print-page = Strana
print-paper = Papír
print-paper-custom = Vlastní
print-orientation = Orientace
print-orientation-value = { $orientation ->
   *[portrait] Na výšku
    [landscape] Na šířku
}
print-margins = Okraje (mm):
print-margin-side = { $side ->
    [top] { "H " }
    [right] { "P " }
    [bottom] { "D " }
   *[left] { "L " }
}
print-output = Výstup
print-dpi-prefix = { "DPI: " }
print-sharpening = Doostření
print-sharpening-value = { $preset ->
    [none] Žádné
    [print-glossy] Tisk lesklý
    [print-matte] Tisk matný
   *[screen] Obrazovka
}
print-sharpening-amount = Množství
print-nothing-to-preview = Nic k náhledu.
print-page-of = Strana { $current } z { $total }
print-guides = Vodicí čáry
print-choose-printer-first = Nejprve vyberte tiskárnu.
print-printer-gone = Tiskárna už není. Vyberte jinou.
print-file-filter-pdf = PDF
print-preset-changed-label = { "* " }{ $name }
print-preset-update = Aktualizovat aktuálním nastavením
print-preset-rename-menu = Přejmenovat…
print-preset-changed-hint = Nastavení se od té doby změnila. Kliknutím předvolbu znovu použijete.
print-preset-apply-hint = Kliknutím předvolbu použijete

# Export module. Format and color space names, paths, and units are not translated.
export-format-dng = DNG (kopie originálu)
export-format-unknown = Neznámý
export-overwrite-policy = { $policy ->
   *[ask] Zeptat se
    [rename] Přejmenovat
    [skip] Přeskočit
    [overwrite] Přepsat
}
export-status-wait-finished = Počkejte, až aktuální export skončí, nebo ho zastavte
export-status-dropped = { $count ->
    [one] { $count } fotka z dřívějška, ještě bez souboru: už ne ve frontě
    [few] { $count } fotky z dřívějška, ještě bez souboru: už ne ve frontě
   *[other] { $count } fotek z dřívějška, ještě bez souboru: už ne ve frontě
}
export-status-preset-missing = Předvolba exportu „{ $name }“ projektu už neexistuje
# { $filename } is raw. { $copy-kind } is zero or nonzero and gates the raw
# { $copy } variant number. { $project-kind } is same or different.
export-status-queued = { $filename }{ $copy-kind ->
    [zero] { "" }
   *[nonzero] , kopie { $copy }
} přidáno do fronty exportu: { $count ->
    [one] { $count } fotka
    [few] { $count } fotky
   *[other] { $count } fotek
}{ $project-kind ->
    [same] { "" }
    [folder] . Projekt první fotky rozhoduje o složce a vodoznaku
   *[different] . Projekt první fotky rozhoduje o vodoznaku
}
export-status-queued-already = { $filename }{ $copy-kind ->
    [zero] { "" }
   *[nonzero] , kopie { $copy }
} už je ve frontě exportu
export-status-left-over = { $count ->
    [one] Zbyla { $count } fotka z posledního exportu. Vymažte frontu, abyste exportovali další
    [few] Zbyly { $count } fotky z posledního exportu. Vymažte frontu, abyste exportovali další
   *[other] Zbylo { $count } fotek z posledního exportu. Vymažte frontu, abyste exportovali další
}
export-queue-header = { $count ->
    [one] { $count } fotka ve frontě
    [few] { $count } fotky ve frontě
   *[other] { $count } fotek ve frontě
}
export-queue-clear = Vymazat
export-queue-empty = Ve frontě nejsou žádné fotky. Zvolte Export ve Vyvolání nebo v Knihovně.
export-queue-remove-hint = Odebrat z fronty. Fotka zůstane v knihovně
export-queue-photo-label-copy = { $filename }, kopie { $number }
export-action-publish = Publikovat…
export-action-export-and-publish = Exportovat a publikovat…
export-action-publish-hint = Nejprve se zeptá na galerii a na to, co návštěvníci smějí dělat
export-action-not-ready-hint = Nejprve zařaďte fotky do fronty a zvolte, kam je uložit
export-action-export = Export
export-action-export-hint = Exportovat fotky ve frontě
export-camera-jpeg = JPEG fotoaparátu u párů RAW+JPEG
export-camera-jpeg-publish-hint = Publikuje JPEG, který vytvořil fotoaparát, bez vašich úprav
export-camera-jpeg-hint = Exportuje JPEG, který vytvořil fotoaparát, bez vašich úprav, ale se vším nastavením níže. Ostatní fotky se exportují jako obvykle.
export-camera-jpeg-disabled-hint = Kopie originálu je vždy soubor RAW
export-watermark = Vodoznak
export-file = Soubor
export-format = Formát
export-quality = Kvalita
export-lossless = Bezeztrátový
export-lossless-hint = Zachová každý pixel tak, jak je. Soubory jsou mnohem větší
export-bit-depth = Bitová hloubka
export-bit-depth-value = { $depth ->
    [bits-8] 8 bitů
   *[bits-16] 16 bitů
}
export-hdr-color-space-hint = Barevný prostor: Rec. 2020, 10 bitů
export-hdr-jpeg-hint = Soubor obsahuje i běžnou fotku, takže vypadá správně všude. Aplikace a obrazovky s HDR zobrazí jasnější světla (Ultra HDR, ISO 21496-1).
export-hdr-avif-hint = Soubor obsahuje jen jasnější fotku (HDR10). Aplikace bez HDR ji mohou zobrazit příliš tmavou nebo příliš světlou. Soubory JPEG vypadají správně všude.
export-hdr = HDR: světla jasnější než bílá
export-hdr-disabled-hint = Nejprve zvolte barevný prostor místo vlastního profilu
export-color-space = Barevný prostor
export-profile = Profil…
export-profile-hint = Použijte soubor ICC pro RGB nebo CMYK, například od své fotolaboratoře.
export-intent = Záměr
export-intent-hint = Co se stane s barvami, které nelze vytisknout. Percepční zkomprimuje všechny barvy, aby pro ně udělal místo, a relativní kolorimetrický je jen ořízne. Profily bez tabulek vždy dělají to druhé.
export-status-cmyk-profile = Tento profil je pro CMYK. Funguje se soubory JPEG a TIFF
error-export-profile = Profil nelze použít: { $technical-details }
export-size = Velikost
export-resize = Změnit velikost
export-enlarge-hint = Fotky menší než zvolená velikost dostanou nové detaily ze sítě na tomto počítači, až čtyřnásobek šířky. S grafickou kartou to trvá sekundy na fotku, bez ní minuty
export-enlarge-no-size = Zvolte velikost pro zvětšení fotek
export-sharpen-for = Doostřit pro
export-sharpen-preset = { $preset ->
    [off] Vypnuto
    [screen] Obrazovka
    [print-glossy] Tisk lesklý
   *[print-matte] Tisk matný
}
export-amount = Množství
export-metadata = Metadata
export-metadata-copy-hint = Kopie originálu zachová všechna jeho metadata včetně vlastních polí a polohy. Volby metadat exportu se nepoužijí.
error-export-metadata-fields = Nepodařilo se vypsat vlastní pole metadat: { $technical-details }
export-metadata-include = Zahrnout
export-metadata-choice = { $choice ->
   *[all] Vše
    [none] Nic
    [custom] Vlastní
}
export-metadata-camera = Fotoaparát, expozice a datum
export-metadata-location = Poloha (GPS)
export-metadata-description = Název a popisek
export-metadata-comments = Komentáře
export-metadata-copyright = Autorská práva a autor
export-metadata-keywords = Klíčová slova
export-metadata-rating = Hodnocení a barevný štítek
export-metadata-edits = Úpravy Lumenark
export-metadata-edits-hint = Ostatní mohou vidět, jak jste fotku upravili
export-metadata-custom-fields = Vlastní pole metadat
export-metadata-no-custom-fields = Zatím nejsou žádná vlastní pole. Můžete je přidat v Nastavení na stránce Metadata.
export-metadata-select-all = Vybrat vše
export-metadata-select-none = Nevybrat nic
export-watermark-copy-hint = Kopie originálu nemá vodoznak.
export-watermark-project-hint = Projekt těchto fotek má vlastní vodoznak, který se použije místo něj.
export-save-to = Uložit do
export-destination = { $destination ->
    [folder] Jedna složka
    [library-folders] Složky jako v Knihovně
   *[originals] Vedle originálů
}
export-destination-library-folders-hint = Každá fotka jde do složky jako její virtuální, uvnitř zvolené složky. Fotka ve více virtuálních složkách se exportuje jednou.
export-destination-originals-hint = Každá fotka jde do složky svého originálu. Soubory tam se nikdy nenahrazují.
export-if-file-exists = Pokud soubor existuje
export-folder = Složka
export-choose-folder = Vybrat…
export-no-folder-chosen = Nebyla zvolena složka
export-only-for-project = Jen pro tyto fotky, protože jejich projekt má na disku vlastní složku.
# { $kind } is full, long-edge, width, height, or percent. { $pixels } and
# { $percent } are raw numbers; the unused one is 0.
export-resize-label = { $kind ->
    [full] Plné rozlišení
    [long-edge] Delší strana { $pixels } px
    [width] Šířka { $pixels } px
    [height] Výška { $pixels } px
   *[percent] { $percent }% velikosti
}
export-own-size-long-edge = Delší strana…
export-own-size-width = Šířka…
export-own-size-height = Výška…
export-own-size-percent = Procenta…
export-resize-drag-hint-enlarged = Kliknutím zadáte číslo, nebo táhněte. Menší fotky se zvětší pomocí AI
export-resize-drag-hint-not-enlarged = Kliknutím zadáte číslo, nebo táhněte. Menší fotky se nezvětší

# Export run: photo states, progress, summaries, and errors. Paths and stored
# failure reasons are raw data and are not translated.
export-state-waiting = Čeká
export-state-not-exported = Neexportováno
export-state-stopped-hint = Export byl zastaven
export-state-exporting = Exportování…
export-state-exported = Exportováno
export-state-skipped-hint = Soubor existuje: { $path }
export-state-skipped = Přeskočeno
export-state-failed = Selhalo
export-status-exported-file = Exportováno: { $path }
export-status-skipped-file = Neexportováno, soubor existuje: { $path }
# { $start } is stopped or finished. Each *-kind is zero or nonzero and gates
# its raw count argument.
export-status-summary = { $start ->
    [stopped] Export zastaven
   *[finished] Export dokončen
}: exportováno { $written }{ $skipped-kind ->
    [zero] { "" }
   *[nonzero] , přeskočeno { $skipped }
}{ $failed-kind ->
    [zero] { "" }
   *[nonzero] , selhalo { $failed }
}{ $remaining-kind ->
    [zero] { "" }
   *[nonzero] , neexportováno { $remaining }
}
export-progress-photos = { $done } z { $total }
export-progress-enlarging = { $done } z { $total }, zvětšování { $percent }%
error-export-failed = Export selhal: { $technical-details }
error-export-folder-missing = Export selhal: složka { $path } nebyla nalezena. Připojte její disk, nebo zvolte jinou
export-status-exporting = { $count ->
    [one] Exportování { $count } fotky…
    [few] Exportování { $count } fotek…
   *[other] Exportování { $count } fotek…
}
export-stopping = Zastavování…
export-stop = Zastavit export
export-show = Zobrazit
export-continue = Pokračovat v exportu
export-continue-hint = Exportovat zbytek se stejným nastavením a názvy
export-left-to-export = { $count ->
    [one] Zbyla { $count } fotka k exportu
    [few] Zbyly { $count } fotky k exportu
   *[other] Zbylo { $count } fotek k exportu
}
error-export-queue-save = Nepodařilo se uchovat frontu exportu: { $technical-details }
export-stopping-after-current = Zastavení po aktuální fotce…
export-cancel-hint = Zastavit po aktuální fotce, nebo během jejího zvětšování. Soubory, které jsou už exportované, zůstanou
export-retry-failed = Zopakovat selhalé: { $count }
export-retry-remaining = Exportovat zbývající: { $count }
export-retry-hint = Vynechá fotky, které jsou hotové. Použije nastavení výše

# Export presets. Preset names, watermark text, and folder paths are raw data.
export-preset-summary-camera-jpeg = JPEG u párů RAW+JPEG
export-preset-summary-enlarges = Menší fotky se zvětší pomocí AI
export-preset-summary-watermark = Vodoznak: { $text }
export-preset-summary-destination = { $destination ->
    [folder] Uložit do: Jedna složka
    [library-folders] Uložit do: Složky jako v Knihovně
   *[originals] Uložit do: Vedle originálů
}
export-preset-summary-folder = Složka: { $folder }
# Service-owned built-in Export presets use stable owner-side kinds. The raw
# persisted names and descriptions are not these display messages.
export-builtin-preset-name = { $preset ->
    [original] Originál
    [instagram] Instagram
    [web] Web
    [web-webp] Web (WebP)
    [print] Tisk
    [print-jpeg] Tisk (JPEG)
    [email] E-mail
   *[dng-archive] DNG (Archiv)
}
export-builtin-preset-description = { $preset ->
    [original] Plné rozlišení, minimální komprese
    [instagram] 1080px JPEG, optimalizováno pro sociální sítě
    [web] 2048px JPEG pro webové galerie
    [web-webp] 2048px WebP pro moderní prohlížeče
    [print] Plněrozlišový 16bitový TIFF v Adobe RGB
    [print-jpeg] Plněrozlišový JPEG q95 v Adobe RGB
    [email] 1024px JPEG pro sdílení
   *[dng-archive] Kopie originálního souboru RAW jako DNG
}
export-presets-title = Předvolby
export-my-presets = Moje předvolby
export-no-presets = Zatím žádné. Zvolte nastavení vpravo a uložte je.
export-save-as-preset = Uložit jako předvolbu…
export-save-as-preset-hint = Uložit nastavení vpravo pro pozdější použití
status-export-preset-deleted = Odstraněna předvolba exportu „{ $name }“
error-export-presets-save = Nepodařilo se uložit předvolby: { $technical-details }
status-export-preset-saved = Uložena předvolba exportu „{ $name }“
export-preset-new-name = Nový název pro „{ $name }“
export-preset-name-label = Název předvolby
export-preset-destination-hover = { $destination ->
    [folder] Jedna složka
    [library-folders] Složky jako v Knihovně
   *[originals] Vedle originálů
}: { $folder }
export-preset-include-destination = Zahrnout, kam ukládat
export-preset-name-taken = Jiná předvolba už má tento název
status-export-preset-renamed = Předvolba exportu přejmenována na „{ $name }“
error-export-preset-rename = Nepodařilo se přejmenovat předvolbu: { $technical-details }
export-preset-update = Aktualizovat aktuálním nastavením
export-preset-rename-menu = Přejmenovat…
export-preset-changed-label = { "* " }{ $name }
export-preset-changed-hint = Nastavení se od té doby změnila. Kliknutím předvolbu znovu použijete.

# Galleries and publishing. Gallery names, Hub addresses, links, dates, and
# watermark text are raw data and are not translated.
gallery-link-end = { $end ->
    [week] Za 7 dní
    [month] Za 30 dní
    [three-months] Za 90 dní
    [year] Za rok
   *[date] Na datum
}
gallery-visitors-may = Návštěvníci mohou
gallery-rights = { $rights ->
   *[view] Prohlížet
    [comment] Komentovat
    [comment-and-rate] Komentovat a hodnotit
}
gallery-rights-view-hint = Prohlížet fotky. Nikdo je nemůže upravovat.
gallery-rights-comment-hint = Prohlížet fotky a psát komentáře. Nikdo je nemůže upravovat.
gallery-rights-comment-and-rate-hint = Prohlížet fotky, psát komentáře a dávat hvězdičky a barevné značky. Nikdo je nemůže upravovat.
gallery-bring-back = Přinést zpět do Lumenark
gallery-bring-back-comments = Komentáře
gallery-bring-back-comments-disabled = Návštěvníci nesmějí komentovat
gallery-bring-back-ratings = Hvězdičky a barvy
gallery-bring-back-ratings-disabled = Návštěvníci nesmějí hodnotit
gallery-link-ends = Konec odkazu
# The order of year, month, and day must stay.
gallery-date-hint = YYYY-MM-DD
gallery-date-invalid = Zadejte den v budoucnosti, například 2027-01-31
gallery-publish-heading = { $count ->
    [one] Publikovat { $count } fotku
    [few] Publikovat { $count } fotky
   *[other] Publikovat { $count } fotek
}
gallery-watermark-value = „{ $text }“
gallery-watermark-none = Žádný. Návštěvníci mohou obrázky stáhnout bez něj
gallery-publish = Publikovat
gallery-publish-disabled-hint = Nejprve zadejte název a konec odkazu
gallery-section = Galerie
gallery-new-gallery = Nová galerie
gallery-name = Název
gallery-name-hint = Návštěvníci ho vidí
gallery-send-with = Odeslat s fotkami
gallery-send-with-hint = Všechno ostatní zůstane na tomto počítači. Později to nelze změnit.
gallery-metadata-title = Název
gallery-metadata-caption = Popisek
gallery-metadata-capture-time = Čas pořízení
gallery-metadata-camera = Fotoaparát a expozice
gallery-metadata-copyright = Autor a autorská práva
gallery-metadata-copyright-hint = Uvnitř obrázků. Galerie to nezobrazuje
gallery-metadata-location = Poloha
gallery-metadata-location-hint = Návštěvníci vidí, kde byly fotky pořízeny
# { $rights } is a stable key: view, comment, or comment-and-rate. { $end } is
# the raw formatted end date.
gallery-existing-terms = Návštěvníci mohou: { $rights ->
    [view] Prohlížet
    [comment] Komentovat
   *[comment-and-rate] Komentovat a hodnotit
}. Odkaz končí { $end }.
gallery-existing-location-shown = Tato galerie zobrazuje polohu svých fotek.
gallery-existing-location-not-shown = Tato galerie nezobrazuje polohu svých fotek.
gallery-existing-photos-hint = Fotky, které už v této galerii jsou, dostanou nový obrázek a komentáře si ponechají. Názvy a další metadata zůstanou tak, jak byly publikovány.
gallery-estimate-now = Můžete dál pracovat, zatímco se fotky odesílají.
gallery-estimate-minutes = { $minutes ->
    [one] To trvá asi minutu, pokud má Hub obvyklý limit požadavků. Můžete dál pracovat a zavřít Lumenark. Pokračuje při dalším spuštění.
    [few] To trvá asi { $minutes } minuty, pokud má Hub obvyklý limit požadavků. Můžete dál pracovat a zavřít Lumenark. Pokračuje při dalším spuštění.
   *[other] To trvá asi { $minutes } minut, pokud má Hub obvyklý limit požadavků. Můžete dál pracovat a zavřít Lumenark. Pokračuje při dalším spuštění.
}
gallery-export-to = Exportovat do
gallery-export-to-choice = { $choice ->
   *[files] Soubory
    [gallery] Galerie
    [both] Obojí
}
gallery-show-galleries = Zobrazit galerie
gallery-pictures = Obrázky galerie
gallery-colors-hint = Barvy jsou sRGB. Originály se do galerie nikdy neodesílají.
gallery-status-watermark-location = Vodoznak je v modulu Export vpravo
error-gallery-edits-save = Fotky nebyly publikovány, protože úpravy nelze uložit: { $technical-details }
gallery-status-connect-hub = Nejprve se připojte k Lumenark Hub
error-gallery-publish = Fotky nebyly publikovány: { $technical-details }
status-gallery-added = { $count ->
    [one] Přidána { $count } fotka
    [few] Přidány { $count } fotky
   *[other] Přidáno { $count } fotek
} do galerie „{ $name }“

# Gallery window. Dates and server addresses are raw data.
gallery-state-publishing = { $count ->
    [one] Publikování, zbyla { $count } fotka
    [few] Publikování, zbyly { $count } fotky
   *[other] Publikování, zbylo { $count } fotek
}
gallery-state-not-finished = Nedokončeno
gallery-state-ended = Odkaz byl ukončen
gallery-state-link-ended-on = Odkaz skončil { $end }
gallery-state-link-works-until = Odkaz funguje do { $end }
# { $photos } and { $feedback } are raw counts. { $rights } is a stable key:
# view, comment, or comment-and-rate. { $feedback-kind } is zero or nonzero.
gallery-row-summary = { $photos ->
    [one] { $photos } fotka
    [few] { $photos } fotky
   *[other] { $photos } fotek
} · Návštěvníci mohou: { $rights ->
    [view] Prohlížet
    [comment] Komentovat
   *[comment-and-rate] Komentovat a hodnotit
}{ $feedback-kind ->
    [zero] { "" }
   *[nonzero] { " · " }{ $feedback ->
        [one] Jeden komentář nebo hodnocení
        [few] { $feedback } komentáře a hodnocení
       *[other] { $feedback } komentářů a hodnocení
    }
}
gallery-copy-link = Kopírovat odkaz
gallery-open = Otevřít
gallery-stop-publishing = Zastavit publikování
gallery-continue = Pokračovat
gallery-change-terms = Změnit…
gallery-change-terms-hint = Co návštěvníci smějí dělat a kdy odkaz končí
gallery-change-terms-disabled-hint = Možné, až odkaz existuje
gallery-end-link = Ukončit odkaz…
gallery-give-up = Vzdát to…
gallery-hide-photos = Skrýt fotky
gallery-photos = Fotky
gallery-retry-failed = Zopakovat selhalé: { $count }
gallery-retry-hint = Použije aktuální úpravy
gallery-take-out = Vyjmout…
gallery-take-out-disabled-hint = Nejprve zastavte publikování
gallery-status-ended = Galerie byla ukončena. Návštěvníci ji už nemohou otevřít
error-gallery-store-change = Nepodařilo se uložit změnu galerie: { $technical-details }
gallery-window-title = Galerie
gallery-no-galleries = Zatím žádné galerie.
gallery-no-galleries-hint = Pro publikování fotek zvolte v modulu Export „Galerii“.
gallery-on-server = Na { $server }
gallery-other-computers = Z jiných počítačů
gallery-other-computers-hint = Jejich názvy, odkazy a fotky jsou známé jen tam.
gallery-share-dates = Vytvořeno { $created }, končí { $ends }
gallery-question-end-title = Ukončit „{ $name }“?
gallery-question-end-body = Návštěvníci už galerii nemohou otevřít. Nelze to vrátit zpět, ale fotky můžete znovu publikovat s novým odkazem.
gallery-question-end-accept = Ukončit
gallery-question-end-share-title = Ukončit tento odkaz?
gallery-question-end-share-body = Návštěvníci už galerii nemohou otevřít. Nelze to vrátit zpět.
gallery-question-end-share-accept = Ukončit odkaz
gallery-question-take-out-title = Vyjmout tuto fotku z galerie?
gallery-question-take-out-body = Návštěvníci ji už neuvidí. Fotka zůstane ve vaší knihovně.
gallery-question-take-out-accept = Vyjmout
gallery-change-title = Změnit galerii

# Publishing notices, progress, and errors. Gallery names and Hub reasons are
# raw data.
publishing-notice-published = „{ $name }“ je publikováno
publishing-notice-not-finished = „{ $name }“ není dokončeno
error-galleries-read = Nepodařilo se přečíst galerie: { $technical-details }
error-gallery-read = Nepodařilo se přečíst galerii: { $technical-details }
error-publishing-failed = Publikování selhalo: { $technical-details }
error-publishing-stop = Nepodařilo se zastavit publikování: { $technical-details }
error-publishing-pause-backup = Nepodařilo se pozastavit galerie zálohy: { $technical-details }
publishing-stop-hint = Můžete pokračovat později v nabídce pod „Galeriemi“
publishing-progress = { $done } z { $total }
publishing-continues-in = Pokračuje za { $seconds } s
publishing-publishing = Publikování
publishing-hide-message = Skrýt tuto zprávu

# Shared shell controls and Settings child pages in this increment.
action-reset = Resetovat
action-export = Exportovat…
action-import = Importovat…
# { $name } is the freshly rendered section title, not a cached fragment.
section-reset-hint = Vrátit změny v { $name }
settings-name-label = Název

# Appearance and theme settings. Theme names, paths, and file values are raw data.
theme-title = Motiv
theme-save-as = Uložit jako…
theme-save-as-hint = Uložit aktuální vzhled pod názvem
# { $name } is the raw built-in or user theme name.
theme-reset-hint = Vrátit se k „{ $name }“
theme-update = Aktualizovat
# { $name } is the raw built-in or user theme name.
theme-update-hint = Uložit aktuální vzhled do „{ $name }“
theme-rename = Přejmenovat…
theme-delete-hint = Aktuální vzhled zůstane
theme-export-hint = Uložit aktuální vzhled jako soubor pro jiný počítač
theme-import-hint = Přidat motiv ze souboru a použít ho
theme-name-hint = Název
theme-save-anyway = Přesto uložit
theme-name-disabled-hint = Zvolte název, který žádný jiný motiv nemá
theme-faint-warning = ⚠ Některý text je příliš bledý na snadné čtení. Viz seznam níže.
# { $name } is the raw built-in or user theme name.
status-theme-saved = Uložen motiv „{ $name }“
# { $name } is the raw new theme name.
status-theme-renamed = Motiv přejmenován na „{ $name }“
# { $name } is the raw deleted theme name.
status-theme-deleted = Odstraněn motiv „{ $name }“
error-themes-save = Nepodařilo se uložit motivy: { $technical-details }
# { $path } is the raw export destination.
status-theme-exported = Exportováno do { $path }
error-theme-export = Nepodařilo se exportovat motiv: { $technical-details }
error-theme-import = Nepodařilo se importovat motiv: { $technical-details }
# { $name } is the raw imported theme name.
status-theme-imported = Importován motiv „{ $name }“
theme-file-filter = Motivy
theme-accent-color = Barva akcentu
theme-choose-color-hint = Zvolte libovolnou barvu
theme-other-color = Jiná
theme-around-photo = Kolem fotky
theme-around-photo-hint = Jen šedá, protože odstín by změnil, jak vidíte barvy
theme-spacing = Rozestupy
# { $density } is a stable select key, not display text.
theme-density = { $density ->
    [comfortable] Pohodlné
   *[compact] Kompaktní
}
theme-text-size = Velikost textu
# { $size } is the raw base-10 percentage, without locale-specific grouping.
theme-text-size-value = { $size } %
# { $key } is the technical platform modifier token.
theme-text-size-shortcut = Nebo stiskněte { $key } s +, − nebo 0
theme-legibility = Čitelnost
# { $ratio } is pre-rounded by the app to preserve the legacy display exactly.
theme-contrast-ratio = { $ratio } ku 1
theme-contrast-good = Dobrý
theme-contrast-too-faint = ⚠ Příliš bledý
theme-contrast-minimum = Kontrast má být alespoň 4,5 ku 1.
# { $accent } is a stable service descriptor key, not display text.
theme-accent-name = { $accent ->
    [orange] Oranžová
    [yellow] Žlutá
    [green] Zelená
    [teal] Tyrkysová
    [blue] Modrá
    [violet] Fialová
   *[pink] Růžová
}
# { $gray } is a stable app descriptor key, not display text.
theme-gray-name = { $gray ->
    [black] Černá
    [near-black] Téměř černá
    [dark-gray] Tmavě šedá
    [middle-gray] Středně šedá
    [light-gray] Světle šedá
   *[white] Bílá
}
# { $contrast } is a stable service descriptor key, not display text.
theme-contrast-name = { $contrast ->
    [text-on-panels] Text na panelech
    [secondary-text-on-panels] Sekundární text na panelech
    [accent-on-panels] Barva akcentu na panelech
   *[text-on-accent] Text na barvě akcentu
}

# Custom metadata fields and templates. Names, namespaces, and values are raw data.
custom-fields-description = Pole pro informace, které nemají jiné místo, například klient nebo číslo zakázky. Vyplňte je vedle fotek v Knihovně. Jsou také součástí sidecarů XMP a exportů se všemi metadaty.
custom-fields-library-unavailable = Knihovna není dostupná.
custom-field-new-name-hint = Název nového pole
custom-field-delete-hint = Odstranit toto pole
custom-field-delete-disabled-hint = Fotky nebo šablony toto pole používají, nebo používaly. Můžete ho jen přejmenovat.
custom-field-not-used = Nepoužívá se
# { $source } is the raw field namespace.
custom-field-not-used-from-source = Nepoužívá se, z { $source }
# { $count } is numeric and { $source } is the raw field namespace.
custom-field-used-from-source = { $count ->
    [one] { $count } fotka
    [few] { $count } fotky
   *[other] { $count } fotek
}, z { $source }
# { $id } is the raw stable custom-field identifier in a diagnostic.
error-custom-field-not-found = Vlastní pole nebylo v katalogu nalezeno: { $id }
# { $id } is the raw stable custom-field identifier in a diagnostic.
error-custom-field-in-use = Vlastní pole stále používají hodnoty nebo šablony: { $id }
# { $id } is the raw stable custom-template identifier in a diagnostic.
error-custom-template-not-found = Šablona vlastních metadat nebyla v katalogu nalezena: { $id }
# { $name } is the raw conflicting custom-metadata name.
error-custom-metadata-name-exists = Název vlastních metadat { $name } se zde už používá
# Raw inner diagnostic from the structured invalid-metadata variant.
error-custom-metadata-invalid = Neplatná vlastní metadata: { $technical-details }
# Compatibility for an unstructured error; the complete value is raw details.
error-custom-metadata-raw = { $technical-details }
custom-templates-description = Texty, které jsou často stejné, například pro jednoho klienta. Použijte šablonu vedle fotek v Knihovně nebo při importu fotek. Nikdy nenahradí hodnotu.
custom-templates-add-field-first = Nejprve přidejte vlastní pole.
custom-template-name-hint = Klient X
custom-template-value-hint = Nevyplněno
custom-template-save = Uložit šablonu
custom-template-save-disabled-hint = Zadejte název a text alespoň pro jedno pole
custom-template-edit = Upravit…
custom-template-edit-hint = Změnit tuto šablonu. Fotky si hodnoty ponechají
custom-template-delete-hint = Odstranit tuto šablonu. Fotky si hodnoty ponechají
custom-template-new = Nová šablona…

# Collaboration name editing. The persisted fallback attribution stays raw.
collaboration-name-description = Zobrazované jméno, kterým se podepisují nové komentáře. Změna nezmění existující komentáře. Jméno je místní pro tohoto uživatele a počítač; profily nastavení a exportované soubory profilů ho neobsahují. Pokud se připojíte k Lumenark Hub, ostatní tam toto jméno uvidí.
collaboration-name-title = Jméno pro nové komentáře
collaboration-save-name = Uložit jméno
collaboration-reset-os-name = Resetovat na jméno OS
collaboration-reset-os-name-hint = Znovu použít jméno uživatelského účtu tohoto počítače
status-collaboration-name-os = Jméno je znovu jméno účtu OS
status-collaboration-name-saved = Jméno pro spolupráci je uloženo
collaboration-name-error-empty = Neplatný komentář: autor komentáře nemůže být prázdný
# { $max } is the raw Unicode-scalar limit from the core validation rule.
collaboration-name-error-too-long = Neplatný komentář: autor komentáře nemůže mít více než { $max } znaků
collaboration-name-error-control = Neplatný komentář: autor komentáře obsahuje nepodporovaný řídicí znak

# Shortcut settings. Action/category/context arguments are stable select keys.
# { $action } is a stable ShortcutAction key, never a translated label.
shortcut-action-name = { $action ->
    [undo] Zpět
    [redo] Vpřed
    [copy-adjustments] Kopírovat úpravy
    [paste-adjustments] Vložit úpravy
    [new-layer] Nová vrstva
    [group-layers] Seskupit vrstvy
    [ungroup-layers] Zrušit skupinu vrstev
    [duplicate-layer] Duplikovat vrstvu
    [toggle-layer] Zobrazit nebo skrýt vrstvu
    [brush-size-down] Zmenšit štětec
    [brush-size-up] Zvětšit štětec
    [previous-photo] Předchozí fotka
    [next-photo] Další fotka
    [show-before] Zobrazit před
    [toggle-compare] Porovnat před a po
    [toggle-filmstrip] Filmový proužek
    [toggle-mask-overlay] Překryv masky
    [toggle-focus-points] Zaostřovací body
    [show-camera-jpeg] JPEG fotoaparátu
    [toggle-focus-mode] Režim zaostření
    [toggle-second-window] Druhé okno
    [tool-cursor] Nástroj kurzor
    [tool-crop] Nástroj ořez
    [tool-brush] Nástroj štětec
    [tool-dodge-burn] Zesvětlení a ztmavení
    [tool-repair] Nástroj oprava
    [tool-grey] Vybrat neutrální šedou
    [show-grid] Mřížka
    [show-loupe] Lupa
    [compare-photos] Porovnat dvě fotky
    [select-all] Vybrat všechny fotky
    [open-photo] Otevřít fotku
    [rating-0] Hodnocení: bez hvězd
    [rating-1] Hodnocení: 1 hvězda
    [rating-2] Hodnocení: 2 hvězdy
    [rating-3] Hodnocení: 3 hvězdy
    [rating-4] Hodnocení: 4 hvězdy
    [rating-5] Hodnocení: 5 hvězd
    [flag-pick] Příznak: vybrat
    [flag-reject] Příznak: zamítnout
    [flag-none] Příznak: žádný
    [label-red] Štítek: červený
    [label-orange] Štítek: oranžový
    [label-yellow] Štítek: žlutý
    [label-green] Štítek: zelený
    [label-blue] Štítek: modrý
    [label-purple] Štítek: fialový
    [label-magenta] Štítek: purpurový
    [capture] Pořídit fotku fotoaparátem
    [delete] Odstranit (vrstvu, opravu nebo fotku)
    [cancel] Zrušit nebo zavřít
    [import] Importovat fotky
    [export] Exportovat fotky
   *[settings] Nastavení
}
# { $category } is a stable ShortcutCategory key, never a translated label.
shortcut-category-name = { $category ->
    [general] Obecné
    [library] Knihovna
    [rating-flags-labels] Hodnocení, příznaky a štítky
    [edit] Úpravy
    [tools] Nástroje
    [layers] Vrstvy
   *[view] Zobrazení
}
# { $context } is a stable shortcut-context key.
shortcut-context = { $context ->
    [library] v Knihovně
    [develop] ve Vyvolání
   *[everywhere] { "" }
}
shortcut-search = Hledat
shortcut-reset-all = Resetovat vše
shortcut-export-hint = Uložit klávesové zkratky jako soubor pro jiný počítač
shortcut-same-key-hint = Stejná klávesa může dělat různé věci v Knihovně a ve Vyvolání.
shortcut-nothing-found = Nic nebylo nalezeno
shortcut-press-key = Stiskněte klávesu…
shortcut-no-key = Žádná klávesa
shortcut-no-binding = Žádné
shortcut-choose-key-hint = Kliknutím zvolíte jinou klávesu
# { $names } is rendered on demand from neutral actions by complete list messages.
shortcut-conflict-also-used = Používá se také pro { $names }
# { $binding } is a technical key token; { $names } is a freshly rendered list.
shortcut-conflict-description = { $binding } už používá { $names }.
# { $names } is rendered on demand from neutral actions by complete list messages.
shortcut-conflict-take-hint = Potom pro { $names } není klávesa
# { $action } is the freshly rendered action label.
shortcut-conflict-take = Použít pro „{ $action }“
shortcut-choose-another-key = Zvolit jinou klávesu
# One quoted action name; { $name } is freshly rendered, not cached.
shortcut-list-one = „{ $name }“
# Two quoted action names; both values are freshly rendered, not cached.
shortcut-list-two = „{ $first }“ a „{ $second }“
# A complete recursive list message; { $rest } is rendered on demand, not cached.
shortcut-list-many = „{ $first }“ a { $rest }
shortcut-file-filter = Klávesové zkratky
# { $path } is the raw export destination.
status-shortcuts-exported = Exportováno do { $path }
error-shortcuts-export = Nepodařilo se exportovat klávesové zkratky: { $technical-details }
status-shortcuts-imported = Klávesové zkratky importovány
error-shortcuts-import = Nepodařilo se importovat klávesové zkratky: { $technical-details }

# Screen colors on the Settings Color page. Color-space names (sRGB, Display
# P3, Adobe RGB), ICC file names, physical screen names, and screen IDs are
# raw technical values and never translated. { $kind } is a stable app-side key.
settings-screen-colors-automatic = Automaticky
settings-screen-colors-hint = Barvy, které může zobrazit váš monitor
settings-screen-colors-profile-button = Profil…
settings-screen-colors-profile-hint = Použít profil kalibrovaného monitoru (soubor ICC)
settings-screen-colors-each-screen = Každý monitor má vlastní volbu. Pro jiný nejprve přesuňte okno Lumenark tam.
settings-screen-colors-note = { $kind ->
    [from-display-p3] macOS převádí barvy pro každý váš monitor, takže není co volit. Dostává je v Display P3, který obsahuje více barev než sRGB.
    [from-srgb-macos] macOS převádí barvy pro každý váš monitor, takže není co volit.
    [from-srgb] Pro tento monitor je zapnuté HDR nebo automatická správa barev, takže barvy převádí Windows. Vlastní volba se znovu použije, až obojí vypnete.
    [own-choice] Toto je vaše vlastní volba, ať je v systému nastaveno cokoli.
    [probably-from-srgb] Váš desktop převádí barvy pro monitor a očekává sRGB. Něco jiného volejte jen tehdy, pokud víte, že to váš nedělá.
    [no-profile] Pro tento monitor není v systému nastavený žádný barevný profil, takže se použije sRGB.
    [unusable] Barevný profil nastavený v systému nelze použít, takže se použije sRGB.
   *[system-profile] Použije se barevný profil, který je pro tento monitor nastavený v systému.
}

# High dynamic range of a window. "HDR", "nits", "DisplayHDR 600", and version
# numbers are technical tokens. { $kind } is a stable app-side key; { $peak }
# is the raw base-10 brightness in nits; { $headroom } is pre-rounded by the
# app to preserve the legacy display exactly.
screens-hdr-button-name = HDR
screens-hdr-show-highlights = Zobrazit světla jasnější než bílá
screens-hdr-problem = { $kind ->
    [no-brighter] Tento monitor nezobrazuje nic jasnějšího než bílou.
    [off-windows] Tento monitor nemá HDR, nebo je vypnuté v nastavení Windows pod Systém > Obrazovka.
    [needs-wayland] Na Linuxu to vyžaduje desktop s Waylandem, například GNOME 48 nebo KDE Plasma 6.3 a novější.
    [desktop-unsupported] Váš desktop to nepodporuje. Vyžaduje GNOME 48 nebo KDE Plasma 6.3 a novější.
    [driver-too-old] HDR je pro tento monitor vypnuté, nebo je ovladač grafické karty příliš starý. Vyžaduje Mesa 25.1 a novější, nebo nový od NVIDIA.
   *[off-system] HDR je vypnuté v nastavení systému pod Displeje, nebo ho monitor nemá.
}
screens-hdr-peak-label = Nejjasnější světla monitoru
screens-hdr-peak-unknown = Neznámé
screens-hdr-peak-nits = { $peak } nits
screens-hdr-peak-hint = Váš desktop to neuvádí. Je to v technických datech monitoru, například 600 pro DisplayHDR 600.
screens-hdr-headroom-note = Světla jsou až { $headroom }krát jasnější než bílá. Soft proofy, náhledy a soubory pro běžné monitory nemají jasnější světla.

# The color profile of a screen. { $technical-details } is the raw, untranslated
# diagnostic of the image or operating-system library.
error-screen-color-profile = Barevný profil monitoru nelze použít: { $technical-details }

# The screen of the second window. Screen names, connectors, and pixel sizes
# are raw values; the app owns only their presentation. { $screen } is the raw
# label of a screen, { $name } and { $connector } its raw name and connector,
# and { $width }/{ $height } raw pixel counts without locale grouping.
screens-second-screen-desktop = Kam ho desktop umístí
screens-second-screen-missing = { $screen }, není připojen
screens-second-screen-label = { $name } ({ $connector })
screens-second-screen-size = { $screen }, { $width } × { $height }
screens-second-screen-hint = Okno při otevření vyplní tento monitor
status-second-screen-disconnected = Monitor druhého okna byl odpojen

# The second window. The button label reuses library-second-window and the
# empty canvas reuses develop-no-photo-open. The product name in the titles is
# not translated; { $filename } is the raw file name of the open photo, and
# { $technical-details } a raw, untranslated diagnostic. The dash in the titles
# is an en dash with a space on each side, as before.
screens-second-window-button-hint = Zobrazit fotku v okně pro jiný monitor
screens-second-window-title-photo = { $filename } – Lumenark
screens-second-window-title-no-photo = Druhé okno – Lumenark
error-second-window-update = Nepodařilo se obnovit druhé okno: { $technical-details }
screens-second-window-full-screen-hint = Bez rámečku
screens-second-window-full-screen = Celá obrazovka
screens-second-window-leave-full-screen = Opustit celou obrazovku

# Pen pressure and the Settings Pen page. { $use } is a stable PressureUse
# key; the services crate keeps only its neutral English name, and the app
# maps the key to this message at its boundary. Device and tablet names stay
# raw.
pen-pressure-use = { $use ->
    [nothing] Nic
    [size] Velikost
    [strength] Síla
   *[both] Velikost a síla
}
pen-pressure-use-hint = Co se změní při silnějším přítlaku pera. Hotové tahy zůstanou jak jsou.
pen-settings-brush-title = Štětec
pen-settings-pressure-changes = Přítlak mění
pen-settings-feel = Pocit
pen-settings-feel-soft = Měkký
pen-settings-feel-firm = Tvrdý
pen-settings-feel-hint = Jak silně musíte tlačit. Dvojklikem na střed.
pen-settings-smallest-size = Nejmenší velikost
pen-settings-smallest-size-hint = Velikost štětce při velmi lehkém přítlaku
pen-settings-smallest-size-disabled = Přítlak nemění velikost
pen-settings-smallest-strength = Nejmenší síla
pen-settings-smallest-strength-hint = Síla štětce při velmi lehkém přítlaku
pen-settings-smallest-strength-disabled = Přítlak nemění sílu
pen-settings-smooth-strokes = Hladké tahy
pen-settings-smooth-strokes-hint = Vyrovnává třesoucí se ruku. Čára následuje pero později.
pen-settings-try-title = Vyzkoušet pero
pen-settings-second-window-title = Druhé okno
pen-settings-touch-title = Dotyk
pen-settings-fingers-move = Prsty posouvají a přibližují fotku
pen-settings-fingers-move-hint = Jinak malují. Dlaň se při použití pera ignoruje.
pen-settings-found-tablets-title = Nalezené tablety
pen-settings-tablet-keys-title = Klávesy a kolečko tabletu

# The tablets and the current pen state. { $platform } is a stable key:
# windows, macos, or other. Device names are raw. { $capabilities } is a
# stable key of the reported capability set, in the fixed order pressure,
# tilt, eraser. { $button } is a stable PenButton key. The held-button
# messages are complete, so Rust never joins translated fragments; there are
# at most three buttons.
pen-no-tablets-help = { $platform ->
    [windows] Nebyly nalezeny žádné tablety. Pero na Windows funguje jako myš; přítlak vyžaduje „Windows Ink“ v ovladači tabletu.
    [macos] Nebyly nalezeny žádné tablety. Na macOS Lumenark pera zatím neumí číst; fungují jako myš.
   *[other] Nebyly nalezeny žádné tablety. Na Waylandu musí desktop podporovat protokol tabletu. Na X11 pera fungují jako myš. Pokud desktop v nastavení neukazuje žádný tablet, ovladač může pero představit jako myš.
}
pen-device-capabilities = { $capabilities ->
    [none] nehlášeny žádné schopnosti
    [pressure] přítlak
    [tilt] náklon
    [eraser] guma
    [pressure-tilt] přítlak, náklon
    [pressure-eraser] přítlak, guma
    [tilt-eraser] náklon, guma
   *[pressure-tilt-eraser] přítlak, náklon, guma
}
pen-now-label = Pero nyní:
pen-now-away = mimo
pen-now-tip = hrot
pen-now-eraser = guma
pen-button-name = { $button ->
    [tip] Hrot
    [lower] Dolní tlačítko
   *[upper] Horní tlačítko
}
pen-now-buttons-one = ({ $first })
pen-now-buttons-two = ({ $first }, { $second })
pen-now-buttons-three = ({ $first }, { $second }, { $third })

# The field to try the pen. { $percent } is pre-formatted in Rust to preserve
# the legacy display exactly, without locale grouping. { $platform } is a
# stable key: windows, macos, or other.
pen-trial-draw-here = Kreslete sem. Fotka se nezmění.
pen-trial-clear = Vymazat
pen-trial-pressure = Přítlak { $percent } %
pen-trial-no-pressure = Nebyl nalezen přítlak
pen-no-pressure-help = { $platform ->
    [windows] To byla myš, nebo pero bez přítlaku. Pro pero zapněte „Windows Ink“ v nastavení ovladače tabletu.
    [macos] Na macOS Lumenark zatím neumí číst přítlak per.
   *[other] To byla myš, nebo pero bez přítlaku. Lumenark čte přítlak na Waylandu, zatím ne na X11. Pokud desktop v nastavení neukazuje žádný tablet, ovladač může pero představit jako myš.
}

# The tablet toolbar of the second window. { $tools } is a stable TabletTools
# key. The repair, undo, redo, and full-screen hints reuse
# develop-tool-repair-help, library-undo, library-redo, and
# screens-second-window-full-screen (same concept and exact English).
pen-tablet-tools = { $tools ->
    [with-pen] Když se tam použije pero
    [always] Vždy
   *[never] Nikdy
}
pen-tablet-move-photo-hint = Posunout fotku
pen-tablet-brush-hint = Malovat masku vrstvy
pen-tablet-erase-hint = Mazat z masky
pen-tablet-slider-size = Velikost
pen-tablet-slider-strength = Síla
pen-tablet-mask-hint = Obarvit masku vybrané vrstvy červeně

# The second-window settings on the Pen page. Screen names stay raw.
pen-second-window-description = Zobrazuje stejnou fotku, pro tablet s obrazovkou nebo jakýkoli jiný. Desktop musí hlavní monitor rozšířit, ne zrcadlit.
pen-second-window-screen = Monitor
pen-second-window-tools = Nástroje
pen-second-window-tools-hint = Štětec, guma a oprava ve druhém okně
pen-second-window-side-label = Strana nástrojů
pen-second-window-side-left = Vlevo
pen-second-window-side-right = Vpravo
pen-second-window-open-with-app = Otevřít ho aplikací, pokud je monitor připojen
pen-second-window-open-with-app-disabled = Nejprve zvolte monitor
pen-second-window-show-pen = Zobrazit pero i v hlavním okně
pen-second-window-main-follows = Hlavní okno zobrazuje stejnou část fotky
pen-second-window-main-follows-hint = Přibližování a posun ve druhém okně dělá totéž v hlavním
pen-second-window-close = Zavřít druhé okno
pen-second-window-open = Otevřít druhé okno

# The keys and dials of a tablet. Tablet names are raw and stay the
# serialization keys; only their display labels are app-owned. { $use } is a
# stable DialUse key. { $platform } is a stable key: linux or other. { $kind }
# is a stable DialKind key: dial, ring, or strip. { $number } is pre-formatted
# in Rust to preserve the legacy display exactly.
pen-dial-use = { $use ->
    [nothing] Nic
    [brush-size] Velikost štětce
    [brush-strength] Síla štětce
    [zoom] Přiblížení
    [photos] Další a předchozí fotka
   *[history] Vpřed a zpět
}
pen-no-keys-help = { $platform ->
    [linux] Desktop nehlásí žádné klávesy ani kolečko. Dělá to na Waylandu pro tablety, které zná, pokud nemají v jeho nastavení jiné použití. Pokud ovladač posílá klávesové zkratky, zvolte je v ovladači a zde je vyhledejte nebo změňte:
   *[other] Na tomto systému ovladač tabletu posílá klávesové zkratky pro jeho klávesy a kolečko. Zvolte je v ovladači a zde je vyhledejte nebo změňte:
}
pen-tablet-keys-shortcuts-button = Zkratky…
pen-tablet-keys-hint = Stiskněte klávesu nebo otočte kolečkem, abyste je zde našli. Zatím nedělají nic jiného.
pen-tablet-fallback-name = Tablet
pen-dial-kind-name = { $kind ->
    [dial] Kolečko
    [ring] Kroužek
   *[strip] Pás
}
pen-dial-kind-name-numbered = { $kind ->
    [dial] Kolečko { $number }
    [ring] Kroužek { $number }
   *[strip] Pás { $number }
}
pen-key-name = Klávesa { $number }
pen-key-action-nothing = Nic

# AI capabilities and provider settings. Display keys are stable app-side
# values and are deliberately different from routing/serde keys. Product names,
# endpoints, model names, and provider origins remain raw values.
ai-capability-name = { $capability ->
    [denoise] Odšumění
    [sharpen] Doostření
    [super-resolution] Super rozlišení
    [subject-masking] Maskování objektu
    [sky-masking] Maskování oblohy
    [background-masking] Maskování pozadí
    [auto-tagging] Automatické tagování
    [culling-assist] Asistent výběru
    [content-aware-remove] Odstranění s ohledem na obsah
    [natural-language-edit] Úpravy přirozeným jazykem
   *[other] { $capability }
}
ai-feature-suggest-keywords = Navrhnout klíčová slova
ai-provider-choice = { $provider ->
    [ollama-local] Pomocí Ollama
    [mistral-cloud] Pomocí Mistral AI ☁
    [claude-cloud] Pomocí Anthropic Claude ☁
    [openai-compatible] Pomocí jiného serveru (kompatibilního s OpenAI) ☁
   *[other] { $provider }
}
ai-provider-off = Vypnuto
ai-settings-empty-hint = Navržená klíčová slova se přidají pomocí „Navrhnout klíčová slova“ v Knihovně.
ai-introduction-ollama = Ollama je bezplatná aplikace, která spouští modely AI na vašem počítači. Nainstalujte ji z ollama.com a poté model, který umí vidět fotky, například llava.
ai-introduction-mistral = Potřebujete účet u Mistral AI, firmy ve Francii, a API klíč z console.mistral.ai. Mistral AI vám může účtovat za každou fotku.
ai-introduction-anthropic = Potřebujete účet u Anthropic, firmy v USA, a API klíč z platform.claude.com. Anthropic vám účtuje za každou fotku. Model claude-haiku-5-5 stojí mnohem méně než výchozí.
ai-introduction-openai-compatible = OpenAI a mnoho dalších poskytovatelů, a také programy pro váš počítač jako LM Studio. Většina poskytovatelů potřebuje API klíč a účtuje si za každou fotku.
ai-settings-address = Adresa
ai-settings-model = Model
ai-settings-endpoint-hint = Například https://api.openai.com/v1
ai-settings-model-hint = Model, který umí vidět fotky
ai-permission-local = Fotky zůstanou na tomto počítači.
ai-permission-remote = ☁ Fotky se odesílají na { $server }
ai-permission-explanation = Jen když požádáte o klíčová slova, nebo o asistenta, kterého níže povolíte. Jsou to zmenšené kopie bez polohy a dalších metadat. Poskytovatel rozhoduje, jak dlouho je uchová.
ai-permission-allow = Povolit odesílání fotek tam
ai-permission-assistants = Assistenti tam mohou také odesílat fotky
ai-permission-assistants-hint = Pro asistenty, které jste připojili pod Asistenty. Vybírají fotky a poskytovatel vám může účtovat za každou
ai-api-key-label = API klíč
ai-api-key-temporary = ✔ Uchováno, dokud nezavřete Lumenark
ai-api-key-keychain = ✔ V klíčence tohoto počítače
ai-api-key-remove = Odebrat klíč
ai-api-key-save = Uložit klíč
ai-check-connection = Zkontrolovat připojení
ai-check-no-photo-hint = Neodesílá fotku
# Complete health presentation. App-owned health prose is selected by stable
# keys; raw fallback diagnostics, model names, statuses, and installed-model
# lists remain named raw values. The healthy branch owns the check and space.
ai-check-health = { $works-kind ->
    [healthy] { "✔ " }
   *[unavailable] { "" }
}{ $health-kind ->
    [ready] Model { $model } je připraven k použití
    [reachable-unknown] { $provider } je dosažitelný, ale neříká, zda má { $model }
    [model-missing] { $provider } nemá model { $model }
    [model-cannot-see] Model { $model } neumí vidět fotky
    [ollama-status] Ollama vrátila stav { $status }
    [ollama-missing] Ollama nemá model { $model }. Nainstalujte ho pomocí: ollama pull { $model }{"\u000A"}Nainstalované modely: { $installed-kind ->
        [none] žádné
       *[present] { $installed }
    }
   *[raw] { $technical-details }
}
ai-choose-provider-first = Nejprve v nastavení zvolte, jak navrhovat klíčová slova
ai-allow-photos-first = Nejprve v nastavení povolte odesílání fotek poskytovateli
ai-no-catalog-open = Žádný katalog není otevřen
# The problem is rendered from its own stable source on every rebuild.
ai-keywords-provider-error = Klíčová slova nelze navrhnout: { $problem-kind ->
    [none] { "" }
   *[present] { $problem }
}
ai-key-remove-failed = API klíč se nepodařilo odstranit z klíčenky: { $kind ->
    [missing] API klíč není na tomto počítači. Zadejte ho znovu v nastavení
    [locked] Klíčenka tohoto počítače je zamčená nebo není dostupná
    [not-working] Klíčenka tohoto počítače nefunguje
   *[raw] { $technical-details }
}
# Stable app-owned configuration and keychain failures.
ai-config-enter-address = Nejprve zadejte adresu
ai-config-invalid-address = Toto není adresa
ai-config-invalid-endpoint = { $endpoint } není adresa
ai-config-enter-model = Zadejte název modelu, který umí vidět fotky
ai-config-invalid-model = Toto není název modelu
ai-config-enter-api-key = Nejprve zadejte svůj API klíč
ai-config-insecure-api-key-address = Adresa musí začínat https://, jinak by ostatní mohli přečíst API klíč
ai-config-invalid-api-key-characters = API klíč obsahuje neplatné znaky
ai-config-provider-not-set-up = Poskytovatel { $provider } není nastaven
ai-keychain-missing = API klíč není na tomto počítači. Zadejte ho znovu v nastavení
ai-keychain-locked = Klíčenka tohoto počítače je zamčená nebo není dostupná
ai-keychain-not-working = Klíčenka tohoto počítače nefunguje
ai-keychain-raw = { $technical-details }
ai-error-no-photo = Není žádná fotka
# Complete hosted/Ollama operation errors. App-owned wrappers are selected by
# stable operation keys. Provider/reqwest payloads stay raw technical details;
# optional-detail punctuation and all other wording belong to this message.
ai-operation-error = { $kind ->
    [timeout] { $server } neodpověděl včas
    [unreachable] { $server } nelze dosáhnout. Zkontrolujte adresu a připojení k internetu
    [too-much-data] { $server } poslal příliš mnoho dat
    [no-usable-answer] { $provider } neposlal použitelnou odpověď
    [declined] { $provider } tuto fotku odmítl
    [key-required] { $provider } potřebuje API klíč. Zadejte ho v nastavení
    [key-rejected] { $provider } API klíč nepřijímá. Zkontrolujte ho v nastavení
    [no-credit] Účet u { $provider } nemá kredit{ $detail-kind ->
        [none] { "" }
       *[present] { ": " }{ $technical-details }
    }
    [not-allowed] { $provider } to s vaším API klíčem nedovoluje{ $detail-kind ->
        [none] { "" }
       *[present] { ": " }{ $technical-details }
    }
    [model-or-address-wrong] { $provider } nemá model { $model }, nebo je adresa špatně{ $detail-kind ->
        [none] { "" }
       *[present] { ": " }{ $technical-details }
    }
    [too-many-requests] { $provider } dostal příliš mnoho požadavků, nebo je váš kredit vyčerpán{ $detail-kind ->
        [none] { "" }
       *[present] { ": " }{ $technical-details }
    }
    [moved] { $provider } se přestěhoval. Zadejte jeho novou adresu v nastavení
    [server-problem] { $provider } má momentálně problém ({ $status }){ $detail-kind ->
        [none] { "" }
       *[present] { ": " }{ $technical-details }
    }
    [rejected-photo] { $provider } fotku odmítl ({ $status }){ $detail-kind ->
        [none] { "" }
       *[present] { ": " }{ $technical-details }
    }
    [ollama-health-unreachable] Nelze dosáhnout Ollama na { $endpoint }. Nainstalujte ji z ollama.com a spusťte ji
    [ollama-health-invalid-response] Neplatná odpověď od Ollama: { $technical-details }
    [ollama-generate-unreachable] Nepodařilo se dosáhnout Ollama na { $endpoint }: { $technical-details }. Běží `ollama serve`?
    [ollama-model-missing] Chyba Ollama { $status }: { $technical-details }
    [ollama-provider-status] Chyba Ollama { $status }: { $technical-details }
    [ollama-invalid-json] Neplatný JSON od Ollama: { $technical-details }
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
ai-error-unsupported-capability = provider '{ $provider }' nepodporuje schopnost { $capability ->
    [denoise] Odšumění
    [sharpen] Doostření
    [super-resolution] Super rozlišení
    [subject-masking] Maskování objektu
    [sky-masking] Maskování oblohy
    [background-masking] Maskování pozadí
    [auto-tagging] Automatické tagování
    [culling-assist] Asistent výběru
    [content-aware-remove] Odstranění s ohledem na obsah
    [natural-language-edit] Úpravy přirozeným jazykem
   *[other] { $capability }
}
ai-error-no-keywords = Odpověď nemá klíčová slova
ai-error-cancelled = operace zrušena
ai-error-no-provider = žádný poskytovatel přiřazen pro schopnost { $capability ->
    [denoise] Odšumění
    [sharpen] Doostření
    [super-resolution] Super rozlišení
    [subject-masking] Maskování objektu
    [sky-masking] Maskování oblohy
    [background-masking] Maskování pozadí
    [auto-tagging] Automatické tagování
    [culling-assist] Asistent výběru
    [content-aware-remove] Odstranění s ohledem na obsah
    [natural-language-edit] Úpravy přirozeným jazykem
   *[other] { $capability }
}

# AI auto-tagging. The summary is one complete message: Rust supplies stable
# presence keys and numeric operands, never translated fragments or punctuation.
ai-keyword-wait = Počkejte na ostatní fotky, nebo zastavte hledání klíčových slov
ai-keyword-start = Hledání klíčových slov pro { $count ->
    [one] { $count } fotku
    [few] { $count } fotky
   *[other] { $count } fotek
} s { $provider }…
ai-tag-summary = { $tagged-kind ->
    [zero] Nebyla přidána žádná klíčová slova
   *[nonzero] Přidána klíčová slova do { $tagged ->
        [one] { $tagged } fotky
        [few] { $tagged } fotek
       *[other] { $tagged } fotek
    }
}{ $stopped-kind ->
    [stopped] , a zastaveno před dokončením všech { $total }
   *[running] { "" }
}{ $problem-kind ->
    [none] { "" }
   *[present] . { $failed ->
        [one] Selhala { $failed } fotka
        [few] Selhaly { $failed } fotky
       *[other] Selhalo { $failed } fotek
    }: { $problem }
}
ai-keyword-progress-hint = Hledání klíčových slov s { $provider }
ai-keyword-progress-count = { $done } z { $total }
ai-keyword-cloud-provider = ☁ { $provider }
ai-keyword-cloud-hint = Fotky se odesílají na { $server }

# The assistant audit-log window. Known tool and outcome keys are app-owned;
# unknown tool names and detail payloads stay raw MCP/audit contract data.
assistant-log-window-title = Změny asistentů
assistant-log-description = Co asistenti udělali v této knihovně, nejnovější první. Úpravy fotky lze ve Vyvolání vrátit zpět.
assistant-log-read-error = Nepodařilo se přečíst změny: { $technical-details }
assistant-log-empty = Assistenti zatím nic nezměnili
assistant-log-only-last = Zobrazuje se pouze posledních { $count }.
assistant-log-title = { $tool ->
    [rating] Hodnocení
    [color-label] Barevný štítek
    [flag] Příznak
    [keywords] Klíčová slova
    [new-folder] Nová složka
    [custom-fields] Vlastní pole
    [preset] Předvolba
    [new-layer] Nová vrstva
    [layer] Vrstva
    [import-started] Import zahájen
    [import-stopped] Import zastaven
    [import-ended] Import ukončen
    [asked-for-keywords] Požádáno o klíčová slova
    [ai-keywords] Klíčová slova AI
    [ai-denoise] Odšumění AI
    [server-settings] Nastavení serveru
   *[other] { $tool }
}
assistant-log-title-value = { $tool ->
    [rating] Hodnocení: { $value }
    [color-label] Barevný štítek: { $value }
    [flag] Příznak: { $value }
    [keywords] Klíčová slova: { $value }
    [new-folder] Nová složka: { $value }
    [preset] Předvolba: { $value }
    [new-layer] Nová vrstva: { $value }
    [layer] Vrstva: { $value }
    [import-started] Import zahájen: { $value }
    [import-ended] Import ukončen: { $value }
    [asked-for-keywords] Požádáno o klíčová slova: { $value }
    [ai-keywords] Klíčová slova AI: { $value }
    [ai-denoise] Odšumění AI: { $value }
   *[other] { $tool }: { $value }
}
assistant-log-outcome = { $outcome ->
    [started] Zatím nedokončeno
    [partial] Fungovala jen část
    [error] Selhalo
    [rejected] Odmítnuto, nic se nezměnilo
    [unknown] Přerušeno, mohlo něco změnit
   *[other] { $outcome }
}
assistant-log-photos-more = { $count ->
    [one] { $count } fotka nebo více
    [few] { $count } fotky nebo více
   *[other] { $count } fotek nebo více
}
assistant-log-show = Zobrazit
assistant-log-show-hint = Vybrat tyto fotky v Knihovně
assistant-log-disabled-import = Nejprve dokončete import nebo porovnání
assistant-log-disabled-missing = Knihovna už tyto fotky nemá
assistant-log-no-photos = Žádné fotky
assistant-log-details = { $tool}{ "\u000A" }{ $detail }

# Lumenark Hub settings, connection, setup, and recovery. Raw server addresses,
# versions, computer names, dates, codes, and unstructured diagnostics stay raw
# named values. Stable select keys are app-side values, never English text.
hub-settings-title = Lumenark Hub
hub-settings-description = Server, který provozujete vy nebo někdo, koho znáte, pro galerie a sdílené projekty. Lumenark funguje plně i bez něj.
hub-settings-toggle = Používat Lumenark Hub
hub-status-waiting = Čekání na Hub…
hub-field-server = Server
hub-field-port = Port
hub-address-https-hint = Lumenark se připojuje přes HTTPS. Pokud port neznáte, nechte ho prázdný.
hub-button-connect = Připojit
hub-setup-found = ✔ Nalezen Hub { $version }. Jak chcete tento počítač připojit?
hub-setup-kind-first = Hub je nový
hub-setup-kind-add = Mám jiný počítač
hub-setup-kind-join = Byl jsem pozván
hub-setup-kind-recover = Ztratil jsem své počítače
hub-setup-desc-first = Tento počítač se stane prvním počítačem Hubu. Dostanete obnovovací kód, který musíte uchovat na bezpečném místě.
hub-setup-desc-add = Otevřete tuto stránku na počítači, který už je připojen, zvolte „Přidat počítač“ a zadejte kód zde. Tento počítač pak získá všechna vaše práva.
hub-setup-desc-join = Zadejte kód, který vám někdo dal ke svému projektu. Kódy fungují jednou a 15 minut.
hub-setup-desc-recover = Zadejte svůj obnovovací kód. Všechny vaše ostatní počítače ztratí přístup. Kód funguje jen jednou a dostanete nový.
hub-field-recovery-code = Obnovovací kód
hub-field-code = Kód
hub-field-computer-name = Název tohoto počítače
hub-field-your-name = Vaše jméno
hub-field-your-name-hint = Ostatní ho vidí
hub-button-set-up = Nastavit Hub
hub-button-connect-computer = Připojit tento počítač
hub-button-join-project = Připojit se k projektu
hub-button-recover = Obnovit přístup
hub-connected-server = Server: { $server }
hub-button-change-server = Změnit…
hub-status-connected = ✔ Připojeno, verze { $version }
hub-guest-description = Tento Hub patří někomu jinému. Můžete se účastnit jeho projektů, ale nesmíte sdílet vlastní ani publikovat galerie.
hub-computers-guest = Vaše počítače s přístupem:
hub-computers-owner = Počítače s přístupem:
hub-computer-since = od { $date }
hub-computer-this = Tento počítač
hub-warning-lost-code = Nemáte funkční obnovovací kód, protože se ztratila odpověď Hubu s ním. Vytvořte nový, abyste nepřišli o přístup.
hub-button-add-computer = Přidat počítač
hub-button-add-computer-hint = Pro jinou osobu sdílejte projekt a pozvěte ji tam
hub-button-new-recovery-code = Nový obnovovací kód…
hub-button-new-recovery-code-hint = Pokud svůj nenajdete, nebo ho někdo jiný viděl
hub-button-disconnect = Odpojit tento počítač
hub-button-disconnect-local = Odpojit bez oznámení Hubu
hub-button-disconnect-local-hint = Smaže klíč z tohoto počítače. Hub počítač stále uvádí, dokud ho neodstraníte na jiném
hub-pairing-code-label = Zadejte tento kód na druhém počítači:
hub-pairing-code-expiry = Funguje jednou a ještě { $minutes } minut.
hub-pairing-code-warning = Jen pro vaše vlastní počítače: kdo má tento kód, získá všechna vaše práva.
hub-question-remove-title = Odebrat „{ $name }“?
hub-question-remove-text = Okamžitě ztratí přístup k Hubu. Jeho fotky a úpravy na něm zůstanou.
hub-question-disconnect-title = Odpojit tento počítač?
# The only-kind select owns the conditional sentence and its leading space.
hub-question-disconnect-text = Tento počítač ztratí přístup k Hubu. Vaše fotky a úpravy zůstanou zde.{ $only-kind ->
    [only] { " " }Je to jediný počítač s přístupem, takže se vrátíte jen obnovovacím kódem.
   *[other] { "" }
}
hub-question-change-server-title = Změnit server?
hub-question-change-server-text = Jiný server potřebuje vlastní nastavení a sdílené projekty přestanou synchronizovat. Tento počítač si zachová přístup k tomu stávajícímu. Pokud to nechcete, nejprve ho odpojte.
hub-question-new-recovery-code-title = Vytvořit nový obnovovací kód?
hub-question-new-recovery-code-text = Ten, který máte teď, okamžitě přestane fungovat. Všechny počítače si zachovají přístup.
hub-button-disconnect-confirm = Odpojit
hub-button-create-confirm = Vytvořit
hub-recovery-code-title = Uložte si svůj obnovovací kód
hub-recovery-code-description = Pokud někdy ztratíte všechny své počítače, je tento kód jediná cesta zpět k vašemu Hubu. Dřívější už nefungují. Znovu se nezobrazí a Lumenark ho neukládá.
hub-recovery-code-saved-toggle = Kód jsem uložil na bezpečné místo
hub-button-done = Hotovo
hub-status-disconnected = Tento počítač je odpojen od Hubu
hub-status-disconnected-removal = Odpojeno. Odstraňte tento počítač ze seznamu i na jiném
hub-status-connected-success = Tento počítač je připojen k Hubu
# Problem wrappers. The inner problem is rendered fresh from its own stable
# source on every display, never cached as a prelocalized fragment.
hub-problem-uncertain-setup = { $problem }. Možná to přesto fungovalo, zkuste to znovu
hub-problem-name-not-saved = Hub nedostal vaše jméno. Uložte ho znovu. { $problem }
hub-problem-key-refused-access-lost = Hub už nepřijímá klíč tohoto počítače. Připojte ho znovu. Vaše fotky a úpravy jsou stále zde

# Structured HubError variants mapped at the app boundary. String payloads are
# classified by their production origin, never by matching English display
# text. Raw payloads stay technical details.
# kind is a stable AddressProblem key; server and host are raw values.
hub-error-address = { $kind ->
    [empty] Zadejte adresu serveru
    [invalid] „{ $server }“ není adresa serveru
    [has-credentials] Adresa nesmí obsahovat uživatelské jméno ani heslo
    [has-extra] Zadejte jen server, například { $host }, bez toho, co následuje
    [needs-https] Lumenark se připojuje jen přes HTTPS, jinak by ostatní v síti mohli přečíst klíč. Hub potřebuje certifikát
    [invalid-port] Port musí být od 1 do 65535
   *[other] { $kind }
}
# kind is a stable ConnectionProblem key; server is the raw origin.
hub-error-connection = { $kind ->
    [disconnected] { $server } ukončil spojení
    [certificate] Tento počítač nedůvěřuje certifikátu { $server }. Nainstalujte certifikát v operačním systému, nebo zkontrolujte adresu
    [timeout] { $server } neodpověděl včas
    [unreachable] { $server } nelze dosáhnout. Zkontrolujte adresu a připojení
   *[raw] { $technical-details }
}
hub-error-not-a-hub = Na { $server } není žádný Lumenark Hub. Zkontrolujte adresu a port
hub-error-hub-is-newer = Tento Hub je příliš nový pro tuto verzi Lumenark. Aktualizujte Lumenark (Hub { $version })
hub-error-hub-is-older = Tento Hub je příliš starý pro tuto verzi Lumenark. Aktualizujte Hub (Hub { $version })
hub-error-key-refused = Hub už nepřijímá klíč tohoto počítače. Připojte ho znovu
hub-error-already-set-up = Tento Hub už je nastaven. Přidejte tento počítač kódem z připojeného
hub-error-invalid-code = Kód je špatný, byl použit, nebo vypršel. Požádejte o nový
hub-error-not-allowed = Nemáte oprávnění to udělat. Zeptejte se vlastníka Hubu
hub-error-needs-https = Hub nepřijímá spojení bez HTTPS
hub-error-busy = Hub dostal příliš mnoho požadavků. Zkuste to znovu za { $seconds } sekund
hub-error-not-found = Hub to už nemá
hub-error-access-ended = Už nemáte přístup k tomuto projektu
hub-error-not-ready = Soubor ještě není v Hubu
hub-error-too-large = Hub nepřijímá soubory této velikosti
hub-error-refused = Hub to nedokázal: { $technical-details }
hub-error-hub = Hub má problém: { $technical-details }
hub-error-local = { $technical-details }

# App-owned Plugin window and effect chrome. Plugin manifest and parameter
# values are raw named arguments, never text for the catalog to translate.
plugin-settings-hint = Zásuvné moduly přidávají efekty, které používáte jako vrstvy. Nemohou číst vaše soubory ani používat síť.
plugin-install = Instalovat…
plugin-install-hint = Zvolte soubor .wasm
plugin-none-installed = Nejsou nainstalované žádné zásuvné moduly.
# name is the raw file name; technical-details is the raw file diagnostic.
plugin-file-problem = { $name }: { $technical-details }
# name is the raw manifest name supplied by the plugin.
plugin-status-installed = Nainstalován zásuvný modul „{ $name }“
plugin-status-updated = Zásuvný modul „{ $name }“ aktualizován
plugin-effect-menu = Efekt
plugin-effect-menu-empty = Efekty pocházejí ze zásuvných modulů
# technical-details is the raw effect diagnostic, not a translated fragment.
plugin-effect-warning = Tento efekt nefunguje: { $technical-details }. Fotka se zobrazí bez něj. Pro export fotky skryjte tuto vrstvu.
# name and id are the raw saved effect name and plugin ID.
plugin-effect-missing = { $name } ({ $id })
plugin-error-change-effect = Nepodařilo se změnit efekt: { $technical-details }
plugin-enabled-hint = Zda lze zásuvný modul použít
plugin-remove-confirmation = Fotky s tímto efektem se pak zobrazí bez něj. Exportovat je lze jen tehdy, je-li vrstva skrytá.
plugin-remove-confirm = Odebrat zásuvný modul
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
plugin-file-filter = Zásuvné moduly
# The raw parameter name passes through unchanged; the slider owns the hint.
plugin-parameter-name = { $name }
# Unstructured app, OS, and task diagnostics remain verbatim technical details.
plugin-error-raw = { $technical-details }
# Structured PluginError kinds. The English text includes the legacy
# ServiceError::Plugin wrapper; payloads remain raw technical details.
plugin-error-not-a-plugin = Zásuvný modul nelze použít: nejde o zásuvný modul pro Lumenark
plugin-error-manifest = Zásuvný modul nelze použít: popis zásuvného modulu je špatně: { $technical-details }
plugin-error-too-new = Zásuvný modul nelze použít: zásuvný modul potřebuje novější verzi Lumenark
plugin-error-access = Zásuvný modul nelze použít: zásuvný modul žádá přístup k něčemu, co Lumenark nedovoluje: { $technical-details }
plugin-error-incomplete = Zásuvný modul nelze použít: zásuvný modul je neúplný: { $technical-details }
plugin-error-damaged = Zásuvný modul nelze použít: zásuvný modul je poškozený: { $technical-details }
plugin-error-too-slow = Zásuvný modul nelze použít: zásuvný modul trval příliš dlouho
plugin-error-stopped = Zásuvný modul nelze použít: zásuvný modul se zastavil s chybou: { $technical-details }
