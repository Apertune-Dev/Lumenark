# lumenark: tag = sv
# lumenark: autonym = Svenska
# lumenark: script = Latn
# lumenark: direction = ltr
# lumenark: origin = ai-assisted
# lumenark: review = unreviewed
# lumenark: technical = validated

# The main window title. The product name is not translated.
main-window-title = Lumenark

# The main window title of a development build, which uses its own catalog and
# settings. The suffix tells development builds apart.
main-window-title-development = Lumenark (utveckling)

# The title of the app-owned startup error dialog. Native buttons and window
# chrome follow the operating system, not this catalog.
startup-error-title = Lumenark

# The message wrapper of the app-owned startup error dialog.
# { $technical-details } is the raw, untranslated diagnostic of the operating
# system or a library. It is identified as technical details and is never
# claimed as translated.
startup-error-description = Lumenark måste avslutas: { $technical-details }

# Application shell and status foundation. Product names, credit names,
# license identifiers, URLs, paths, and raw diagnostics are not translated.
status-ready = Klar
# { $technical-details } is why the graphics card cannot be used.
status-uses-cpu = Använder den långsammare CPU-renderaren ({ $technical-details })
status-without-effect = Effekten ”{ $name }” kan inte användas: { $technical-details }
error-folder-open = Det gick inte att öppna mappen: { $technical-details }
status-with-technical-details = { $status } — { $technical-details }
app-version = Version { $version }
settings-label = Inställningar
shortcut-hint = { $action } ({ $shortcut })
menu-settings = Inställningar…
menu-plugins = Plugin…
menu-galleries = Gallerier…
menu-shared-projects = Delade projekt…
menu-import-history = Importhistorik…
menu-assistant-changes = Ändringar av assistenter…
menu-catalog-backup = Katalogsäkerhetskopia…
menu-about = Om…
menu-exit = Avsluta
menu-tooltip = Meny
module-library = Bibliotek
module-develop = Framkalla
module-export = Exportera
module-print = Skriv ut
module-export-hint-library = Välj först de foton som ska exporteras
module-export-hint-photo = Öppna först ett foto
about-title = Om Lumenark
about-credits = Medverkande
about-license = Licens:
about-home-page = Hemsida
device-lost-saved = Grafikkortet slutade svara och Lumenark måste avslutas. Dina redigeringar är sparade. Starta Lumenark igen.
device-lost-unsaved = Grafikkortet slutade svara och Lumenark måste avslutas. Dina senaste redigeringar kunde inte sparas. Starta Lumenark igen.
exit-save-error = Dina senaste redigeringar kunde inte sparas: { $technical-details }
status-photo-count = { $count ->
    [one] { $count } foto
   *[other] { $count } foton
}
status-video-opened = Videon är öppnad i standardspelaren
error-video-play = Det gick inte att spela upp videon: { $technical-details }
error-thumbnail-create = Det gick inte att skapa miniatyr: { $technical-details }
error-catalog-read = Det gick inte att läsa katalogen: { $technical-details }
status-other-edits = { $author } har också redigerat detta foto. Dessa redigeringar finns i historiken
status-other-edits-assistant = En assistent har också redigerat detta foto. Dessa redigeringar finns i historiken
status-edits-saved-again = Redigeringar sparas igen
error-edits-save-retry = Det gick inte att spara redigeringar, försöker igen: { $technical-details }
status-shared-photo-read-only = Du får inte redigera detta foto från ett delat projekt. Skapa en virtuell kopia för att redigera det
error-edits-read = Det gick inte att läsa redigeringarna: { $technical-details }
error-soft-proof = Softproof är av: { $technical-details }

# A damaged library. Paths and raw diagnostics are values.
recovery-checking = Kontrollerar biblioteket…
recovery-repairing = Reparera biblioteket. Detta kan ta några minuter…
recovery-replacing = Öppnar biblioteket…
# { $kind } is a stable structured-kind key from BackupErrorInfo. The raw
# branch is an unstructured diagnostic and remains verbatim technical details.
# Every branch keeps the legacy "Details: " wrapper byte-identical.
recovery-reason = { $kind ->
    [restore-from-itself] Details: Den här filen är katalogen själv. Välj en säkerhetskopia
    [backup-missing] Details: Säkerhetskopian har försvunnit: { $path }
    [damaged-copy] Details: Kopian skiljer sig från originalfilen
    [catalog-unsupported-version] Details: Katalogschemaversion { $found } är nyare än version { $supported } som stöds
    [catalog-not-found] Details: Katalogen hittades inte på sökvägen: { $path }
    [catalog-in-use] Details: Katalogen används
    [catalog-damaged] Details: Katalogen är skadad: { $technical-details }
   *[raw] Details: { $technical-details }
}
recovery-damaged-title = Ditt bibliotek är skadat
recovery-damaged-text = En del av filen med ditt bibliotek och dina redigeringar kan inte läsas. Dina foton påverkas inte. Lumenark kan försöka reparera den och behåller den skadade filen.
recovery-damaged-open = Du kan fortsätta utan att reparera den, men foton kan saknas, skadan kan förvärras och det du ändrar nu kan gå förlorat.
recovery-wait = För att reparera den, vänta tills importer, exporter och andra uppgifter har avslutats.
recovery-repair = Försök reparera
recovery-show-backups = Visa säkerhetskopior…
recovery-not-now = Inte nu
recovery-close = Stäng Lumenark
recovery-try-again = Försök igen
recovery-incomplete-title = Biblioteket kan bara repareras delvis
recovery-saved-photos = { $count ->
    [one] { $count } foto kan räddas.
   *[other] { $count } foton kan räddas.
}
recovery-lost-photos = { $count ->
    [one] Minst { $count } foto har gått förlorat från biblioteket. Dess fil påverkas inte och du kan importera den igen.
   *[other] Minst { $count } foton har gått förlorade från biblioteket. Deras filer påverkas inte och du kan importera dem igen.
}
recovery-lost-edits = { $count ->
    [one] { $count } foto går tillbaka till tidigare redigeringar eller har inga.
   *[other] { $count } foton går tillbaka till tidigare redigeringar eller har inga.
}
recovery-lost-others = { $count ->
    [one] Minst { $count } annan post har gått förlorad, till exempel ett steg i historiken, en mapp eller ett nyckelord.
   *[other] Minst { $count } andra poster har gått förlorade, till exempel steg i historiken, mappar eller nyckelord.
}
recovery-left-projects = Delade projekt är frånkopplade så att inget tas bort för de andra. Du kan ansluta till dem igen.
recovery-lost-files = Filer för de förlorade fotona
recovery-copy-files = Kopiera lista
recovery-backup = Den senaste fungerande säkerhetskopian är från { $time }, med { $count ->
    [one] { $count } foto.
   *[other] { $count } foton.
}
recovery-no-backup = Det finns ingen fungerande säkerhetskopia i säkerhetskopieringsmappen.
recovery-kept = Den skadade filen behålls, oavsett vad du väljer.
recovery-use-repaired = Använd det reparerade biblioteket
recovery-restore = Återställ den här säkerhetskopian
recovery-failed-title = Biblioteket kan inte repareras
recovery-empty = Börja med ett tomt bibliotek…
recovery-empty-title = Börja med ett tomt bibliotek?
recovery-empty-text = Foton stannar där de är och du kan importera dem igen. Det nya biblioteket har inte dina redigeringar, betyg, mappar och nyckelord. Den skadade filen behålls.
recovery-empty-accept = Börja tomt
recovery-status-repaired = Biblioteket är reparerat och ingen förlust hittades. Det har { $count ->
    [one] { $count } foto.
   *[other] { $count } foton.
} Den skadade filen behålls som { $path }
recovery-status-replaced = Biblioteket är klart. Den skadade filen behålls som { $path }

# Settings window, language selector, and literals owned by settings/window.rs.
# Text inside child settings pages is migrated with those pages.
settings-window-title = Inställningar
settings-page-general = Allmänt
settings-page-appearance = Utseende
settings-page-import = Import
settings-page-metadata = Metadata
settings-page-collaboration = Samarbete
settings-page-color = Skärm och utskrift
settings-page-pen = Penna och surfplatta
settings-page-export = Export
settings-page-codecs = Kodekar

# Codec settings. Provider/library names and versions stay raw at call sites.
# Availability and operation use stable domain keys.
codec-availability = { $status ->
    [built-in] Inbyggd
    [installed] Installerad
    [fallback] Kompatibilitetsreserv
    [not-offered] Erbjuds inte
   *[missing] Saknas
}
codec-operation = { $operation ->
    [opening] Öppnar
   *[exporting] Exporterar
}
codec-provider-built-in = Inbyggd
codec-provider-original-file-copy = Kopiera originalfil
# { $provider } is a raw technical library name, never translated.
codec-provider-bundled = Medföljande { $provider }
# This registry hint was historically the same bytes on every OS. Do not
# substitute the Library's intentionally OS-specific HEIC guidance.
codec-missing-heic-registry = HEIC-foton behöver libheif med en avkodare för HEVC. På Fedora, installera libheif-freeworld från RPM Fusion; på Ubuntu och Debian, libheif1 och libheif-plugin-libde265. Starta sedan om appen
# Known non-missing capability details. Missing guidance reuses the shared
# LibraryMissingCodec messages and their stable MissingCodecKind mapping.
codec-detail = { $detail ->
    [always-available] Alltid tillgänglig
    [installed] Installerad
    [jxl-installed] Installerad. Animering, CMYK och spotfärger stöds inte
    [avif-installed] Installerad. 10-bitars HDR-export använder den medföljande kodaren
    [avif-fallback] Kompatibilitetsreserv: ingen system-AV1-kodare hittades. 10-bitars HDR-export använder alltid den medföljande kodaren
    [dng-copy] DNG-export kopierar originalfilen
    [not-offered] Den här åtgärden erbjuds inte
    [jxl-export-not-offered] JPEG XL-export erbjuds inte
    [heic-export-not-offered] HEIC-export erbjuds inte
    [raw-export-not-offered] RAW-export erbjuds inte; exportera till JPEG, PNG, TIFF, WebP eller AVIF
    [video-opening-not-offered] Videor behålls bredvid foton; andra program spelar upp dem
   *[video-export-not-offered] Videoexport erbjuds inte
}
codec-format-video = Video
# The legacy English description contains literal backslash-n sequences, not
# newline characters. The Fluent string literals preserve those exact bytes.
codec-settings-description = JPEG-, PNG-, TIFF- och RAW-foton är inbyggda. HEIC, AVIF, WebP och JPEG XL använder kodekbiblioteken som är installerade på den här datorn, så vad som öppnas beror på vad som är installerat. Apple ProRAW har sin egen JPEG XL-avkodare inuti Lumenark och behöver inte libjxl. Efter installation av en kodek, tryck på Skanna igen.
codec-settings-rescan = Skanna igen
codec-settings-rescan-hint = Läs in kodekbiblioteken igen, till exempel efter installation av en
codec-settings-rescan-status = Kodekbiblioteken skannades igen
codec-settings-format-header = Format
codec-settings-operation-header = Åtgärd
codec-settings-status-header = Status
codec-settings-provider-header = Leverantör och vägledning
settings-page-backup = Säkerhetskopia
settings-page-ai = AI
settings-page-plugins = Plugin
settings-page-shortcuts = Kortkommandon
settings-metadata-creator = Skapare och upphovsrätt
settings-metadata-custom-fields = Anpassade fält
settings-metadata-custom-templates = Mallar för anpassade fält
settings-metadata-sidecars = XMP-sidovagnar
settings-color-screen = Skärmens färger
settings-color-hdr = Högt dynamiskt omfång
settings-color-soft-proof = Softproof
settings-export-defaults-hint = Det här är samma val som i Exportera. De används för varje foto som exporteras utan en förinställning.
language-title = Språk
language-system-default = Systemstandard
catalog-label-source = { $autonym } · Källa
catalog-label-ai-draft = { $autonym } · AI-utkast
catalog-label-ai-assisted-reviewed = { $autonym } · AI-assisterad · granskad
catalog-label-unreviewed = { $autonym } · Ogranskad
catalog-label-reviewed = { $autonym } · Granskad
language-catalog-not-loaded = Katalogen ”{ $requested }” kunde inte läsas in.
language-explicit-fallback = ”{ $requested }” är otillgänglig; använder { $active-name } ({ $active-tag }).
language-explicit-matched = ”{ $requested }” matchas av { $active-name } ({ $active-tag }).
language-system-fallback = Inget systemspråk matchar en installerad katalog; använder { $active-name } ({ $active-tag }).
# The button opens the folder where users put language files.
language-open-folder = Öppna språkmapp
language-open-folder-hint = Lägg språkfiler (.ftl) i den här mappen för att lägga till eller korrigera ett språk, välj sedan språket igen
language-progress = { $translated } av { $total } texter är översatta. Engelska används för resten.
# { $file } is the name of a language file, and { $technical-details } the untranslated reason.
language-file-broken = ”{ $file }” kan inte användas: { $technical-details }
language-file-says-english = ”{ $file }” anger fortfarande att den är engelska. Ändra raderna högst upp som börjar med ”# lumenark:”
language-file-right-to-left = ”{ $file }” kan inte användas: Lumenark kan inte visa text från höger till vänster ännu
language-file-outdated = { $count ->
    [one] ”{ $file }” har 1 text som inte passar den här versionen av Lumenark. Engelska används för den.
   *[other] ”{ $file }” har { $count } texter som inte passar den här versionen av Lumenark. Engelska används för dem.
}
language-system-effective = Aktivt språk: { $active-name } ({ $active-tag }).
settings-profiles-title = Inställningsprofil
settings-profiles-description = Olika uppsättningar inställningar, till exempel för hemmet och för en studio.
settings-start-with = Starta med
settings-show-filmstrip = Visa filmstripen under fotot
settings-read-ahead = Läs in nästa och föregående foto i förväg
settings-read-ahead-hint = De öppnas snabbare men behöver upp till 1 GB minne
settings-histogram = Histogram
histogram-brightness = Ljus
settings-show-photo-map = Visa en karta för foton med en plats
settings-map-privacy = Kartan kommer från OpenStreetMap, som kan se vilket område du tittar på. Utan kartan kontaktar Lumenark den inte och visar fortfarande koordinaterna och platsen.
settings-restore-panel-layout = Återställ panellayout
settings-restore-panel-layout-hint = Sätt tillbaka panelerna bredvid fotot där de var från början
status-panels-restored = Panelerna är tillbaka på sina första platser
settings-interface-title = Gränssnitt
settings-reset-interface = Återställ gränssnitt…
settings-reset-interface-hint = Gå tillbaka till hur Lumenark såg ut när du startade det första gången
settings-reset-confirmation = Detta återställer temat, textstorleken, panelerna och deras storlekar, filmstripen, histogrammet, miniatyrstorleken, vad Lumenark startar med och språket till Systemstandard. Ändringar av temat som du inte sparade går förlorade.
settings-reset-preserved = Foton, redigeringar, sparade teman, inställningsprofiler, kortkommandon och alla andra inställningar behålls.
settings-reset-confirm = Återställ
dialog-cancel = Avbryt
status-interface-reset = Gränssnittet ser ut som det gjorde från början
settings-import-description = Vad som föreslås när du importerar foton. Du kan ändra det varje gång.
settings-import-photos = Importera foton
settings-new-raw = Nya RAW-foton
settings-sharpen-new-raw = Börja med skärpning och brusreducering
settings-sharpen-new-raw-hint = Kameror gör samma sak med sina JPEG-foton. Brusreduceringen beror på ISO-värdet. Foton som redan finns i biblioteket ändras inte.
settings-correct-lens-new-raw = Börja med korrigerat objektiv
settings-correct-lens-new-raw-hint = Använder objektivdatabasen eller det som kameran lagrade i fotot. Foton som redan finns i biblioteket ändras inte.
settings-watched-folder = Bevakad mapp
settings-files = Filer
settings-tethered-sessions = Tjudrade sessioner

# Settings profiles. Profile names, setting names, paths, and missing-item
# diagnostics are values, not translated fragments.
profile-save-as-menu = Spara som profil…
profile-none = Ingen
profile-selected-changed = { $name } (ändrad)
profile-no-profiles = Inga profiler ännu
profile-save-as = Spara som…
profile-save-as-hint = Spara alla inställningar och panelernas layout under ett namn
profile-import = Importera…
profile-import-hint = Lägg till en profil från en fil och använd den
profile-undo-switch = Ångra byte
profile-undo-switch-hint = Hämta tillbaka inställningarna du hade innan
profile-always-start = Starta alltid med den här profilen
profile-always-start-hint = Ändringar av inställningarna behålls då bara om du uppdaterar profilen
profile-name-hint = Namn
profile-rename = Byt namn
profile-rename-menu = Byt namn…
profile-replace = Ersätt
profile-save = Spara
status-profile-previous-restored = De tidigare inställningarna är tillbaka
status-profile-renamed = Bytte namn på profilen till ”{ $name }”
status-profile-deleted = Tog bort profilen ”{ $name }”
status-profile-start-with = Lumenark startar med profilen ”{ $name }”
status-profile-start-last = Lumenark startar med de senaste inställningarna
error-profile-use = Det gick inte att använda profilen: { $technical-details }
profile-rejected-settings = Den här versionen av Lumenark kan inte använda: { $names }
error-profile-save = Det gick inte att spara profilen: { $technical-details }
status-profile-applied = Inställningarna från ”{ $name }” används
status-profile-saved = Sparade profilen ”{ $name }”
error-profiles-save = Det gick inte att spara profilerna: { $technical-details }
status-profile-exported = Exporterade till { $path }
error-profile-export = Det gick inte att exportera profilen: { $technical-details }
error-profile-import = Det gick inte att importera profilen: { $technical-details }
status-profile-imported = Importerade profilen ”{ $name }”
profile-import-missing-header = Finns inte på den här datorn, så din egen inställning behålls:
# Settings-profile import missing-path problems. { $kind } is the stable
# MissingPathKind key selecting the branch; { $path } is the raw user path,
# never translated. Each branch renders "{label}: { $path }" byte-identical
# to the previous services Display format.
profile-import-missing-path = { $kind ->
    [screen-profile] Skärmens färgprofil: { $path }
    [soft-proof-profile] Profil för softproof: { $path }
    [export-color-profile] Färgprofil för exporter: { $path }
    [export-folder] Mapp för exporter: { $path }
    [import-folder] Mapp för importer: { $path }
    [watched-folder] Bevakad mapp: { $path }
    [watched-destination] Mapp för foton från den bevakade mappen: { $path }
    [tether-folder] Mapp för tjudring: { $path }
   *[profile-import-missing-path-raw] { $path }
}
profile-update = Uppdatera
profile-update-hint = Spara de aktuella inställningarna i ”{ $name }”
profile-update-disabled-hint = Inställningarna är desamma som i profilen
profile-more = Mer
profile-export-menu = Exportera…
profile-export-hint = Spara den som en fil för en annan dator. Den innehåller dina skapar- och upphovsrättstexter och mappnamn, men inte inställningarna för säkerhetskopior
profile-delete = Ta bort
profile-delete-hint = De aktuella inställningarna behålls som de är
profile-file-filter = Inställningsprofiler

# Common black-point, soft-proof, and watermark controls. ICC/RGB/CMYK and
# "version 4" are technical tokens. Enum keys are stable app-side values.
settings-black-point-compensation = Svartpunktskompensation
settings-black-point-compensation-hint = Gör skuggor lite ljusare, eftersom ingen utskrift är lika mörk som en skärm. Utan den går detaljer förlorade i mycket mörka skuggor. Perceptuella tabeller i nyare profiler (version 4) gör alltid detta.
settings-soft-proof-enabled = Visa fotot som det skulle se ut utskrivet
settings-soft-proof-no-profile = Profil: Ingen profil
settings-soft-proof-profile = Profil: { $file-name }
settings-soft-proof-profile-hint = Skrivarens och papperets ICC-profil, för RGB eller CMYK
file-filter-color-profiles = Färgprofiler
settings-soft-proof-intent = Avsikt
rendering-intent = { $intent ->
   *[perceptual] Perceptuell
    [relative-colorimetric] Relativ färgmetrisk
}
settings-gamut-warning = Gamutvarning
settings-gamut-warning-hint = Markera färger som skrivaren inte kan återge.
settings-watermark-enabled = Vattenstämpel vid export
settings-watermark-enabled-hint = Tillämpas på varje export. En projektvattenstämpel åsidosätter detta.
settings-watermark-text = Text
settings-watermark-position = Position
settings-watermark-size = Storlek
settings-watermark-size-value = { $scale } av bredd
settings-watermark-opacity = Opacitet
settings-watermark-color = Färg
watermark-position = { $position ->
   *[top-center] Överst i mitten
    [top-left] Överst till vänster
    [top-right] Överst till höger
    [center-left] Mitten till vänster
    [center] Mitten
    [center-right] Mitten till höger
    [bottom-left] Nederst till vänster
    [bottom-center] Nederst i mitten
    [bottom-right] Nederst till höger
}
watermark-color = { $color ->
   *[white] Vit
    [black] Svart
}

# Assistant and before/after compare feedback. Zero uses a separate complete
# message because English plural rules have no numeric zero category.
status-assistant-changed-library = En assistent ändrade biblioteket
status-assistant-changed = { $count ->
    [one] En assistent ändrade ett foto
   *[other] En assistent ändrade { $count } foton
}
status-assistant-edited-photo = { $author } redigerade detta foto. Du kan ångra det
status-assistant-edited-photo-default = En assistent redigerade detta foto. Du kan ångra det
error-assistant-read-edits = Det gick inte att läsa redigeringar som gjorts någon annanstans: { $technical-details }
error-edited-elsewhere = Fotot redigerades på ett annat ställe samtidigt
settings-assistants-title = Assistenter
settings-assistants-description = Assistenter med MCP, som Claude, kan importera foton, söka i ditt bibliotek samt betygsätta och redigera foton. Detta fungerar också medan Lumenark är öppet.
settings-assistants-allow-changes = Tillåt ändringar
settings-assistants-allow-changes-hint = Assistenter kan aldrig ta bort foton eller ändra originalfilerna
settings-assistants-install-instructions = Lägg till detta i MCP-inställningarna för din assistent och starta om den:
action-copy = Kopiera
status-assistant-settings-copied = Kopierade inställningarna för din assistent
settings-assistants-privacy = Assistenter kan skicka det de ser till sin leverantör, även förhandsvisningar av foton.
settings-assistants-show-changes-hint = Vad assistenter gjorde i det här biblioteket
settings-assistants-show-changes = Visa ändringar…
status-compare-on = Före/efter-jämförelse på — dra i avdelaren
status-compare-off = Före/efter-jämförelse av

# Opening photos and reports. Paths, filenames, preset names, author/field
# names, and raw diagnostics are values. Report keys are stable app values.
file-filter-photos = Foton
error-open-photo = Det gick inte att öppna fotot: { $technical-details }
status-opening-photo = Öppnar { $path }…
status-needs-original = Detta behöver originalet, som finns på en annan dator och inte här ännu
error-open-image = Det gick inte att öppna bilden: { $technical-details }
status-photo-loaded = Inläst: { $filename } ({ $width }x{ $height })
status-photo-loaded-foreign-edits = Inläst: { $filename } ({ $width }x{ $height }). Utländska redigeringar hittades: { $fields }. Globala fält som stöds importeras när de är kompatibla
opening-report-title = { $report-kind ->
   *[develop] Framkallningskompatibilitet för { $filename }
    [combined] Importrapporter för { $filename }
    [comments] Problem med kommentarsimport för { $filename }
}
status-project-preset-applied = Tillämpade projektförinställningen "{ $preset-name }"
error-open-compare-photo = Det gick inte att öppna jämförelsefotot: { $technical-details }
dialog-edits-save-confirm = Dina senaste redigeringar kunde inte sparas: { $technical-details }{ "\u000A\u000A" }Fortsätt och förlora dem?
error-file-missing = Filen saknas eller så är dess enhet inte ansluten: { $path }
error-photo-missing = Fotot saknas eller så är dess enhet inte ansluten
error-file-changed = Filen ändrades av ett annat program efter importen: { $path }
error-project-folder-not-found = Mappen på disk för projektet ”{ $project }” hittades inte: { $path }. Anslut dess enhet eller välj en annan mapp i projektinställningarna
error-image-not-in-catalog = Fotot finns inte i katalogen: { $image }

# Structured service errors: file operations, backup, destination, camera, and
# import/job state. Paths, camera names, and version numbers are values.
error-backup-missing = Säkerhetskopian har försvunnit: { $path }
error-restore-from-itself = Den här filen är katalogen själv. Välj en säkerhetskopia
error-damaged-copy = Kopian skiljer sig från originalfilen
error-would-overwrite-original = Vägrar skriva över en originalbild: { $path }
error-destination-exists = Målfilen finns redan: { $path }
error-destination-required = Foton på en kamera eller ett minneskort måste kopieras till en mapp
error-folder-missing = Den här mappen finns inte: { $path }
error-source-missing = Källmappen saknas eller så är dess enhet inte ansluten: { $path }
error-destination-missing = Målmappen saknas eller så är dess enhet inte ansluten: { $path }
error-copy-changed = Biblioteket har det här fotot, men dess fil saknas eller har ändrats: { $path }
error-camera-locked = Kameran visar inga foton. Lås upp den och tillåt åtkomst till filer om den frågar
error-camera-in-use = Ett annat program använder kameran. Stäng program som visar dess foton och anslut den sedan igen
error-camera-not-allowed = Systemet tillåter inte åtkomst till kameran
error-camera-disconnected = Anslutningen till kameran förlorades
error-camera-missing = Den här kameran är inte ansluten: { $camera }. Anslut den och slå på den, fortsätt sedan
error-photo-not-on-camera = Fotot finns inte längre på kameran
error-job-missing = Den här importen finns inte längre
error-job-running = Den här importen körs redan
error-job-not-startable = Den här importen är klar
error-job-version = Den här importen lagrades av en annan version av appen (format { $version })

# Remaining structured service errors. Paths, preset/camera names, and
# pre-formatted numbers are values. { $technical-details } is the raw,
# untranslated diagnostic payload of a mixed variant; it is identified as
# technical details and is never claimed as translated.
error-still-shared = Projektet delas fortfarande
error-no-camera-jpeg = Det här fotot har ingen JPEG från kameran
error-destination-on-camera = Målmappen finns på en kamera eller ett minneskort
error-camera-not-watchable = Endast mappar kan bevakas, inte kameror
error-relative-destination = Målmappen behöver en fullständig sökväg
error-nested-rule = En smart mapp kan inte baseras på en annan smart mapp
error-no-repair-source = Det finns ingen annan del av fotot som är tillräckligt stor. Använd en mindre storlek
error-repair-not-found = Reparationen finns inte längre
error-unknown-denoise-network = Bruset i det här fotot togs bort med en nyare version av appen
error-cancelled = Avbruten
error-no-subject = Inget motiv sticker ut där. Rita rutan närmare runt det eller använd penseln
error-no-people = Detta hittades inte i fotot. Personer måste vara tillräckligt stora och synliga
error-no-faces = Inga ansikten hittades i fotot. De måste vara tillräckligt stora och synliga
error-no-sky = Ingen himmel hittades i det här fotot. Använd penseln eller en gradient i stället
error-lens-profile-library-full = Objektivprofilbiblioteket nådde sin fil- eller dekodade storleksgräns
error-no-lines = Det finns inte tillräckligt med tydliga linjer. Rita några längs väggar eller kanter
error-nothing-to-group = Inga lager att gruppera
error-reimport-changed = Sidovagnen eller katalogtillståndet ändrades efter förhandsvisningen av ominporten: { $path }. Förhandsvisa igen
error-file-of-other-photo = Den här filen tillhör ett annat foto i biblioteket: { $path }
error-different-file = Detta är inte samma foto eftersom dess innehåll är annorlunda: { $path }
error-different-kind = En RAW-fil och ett annat format kan inte ersätta varandra: { $path }
error-preset-missing = Framkallningsförinställningen "{ $preset }" finns inte längre
error-camera-ambiguous = Flera kameror av den här modellen är anslutna: { $camera }. Anslut bara den rätta
error-not-a-brush = Maskkomponent { $index } är inte en pensel
error-mask-index-out-of-bounds = Maskkomponentindex { $index } utanför gränserna
error-layer-not-found = Lagret hittades inte: { $layer }
error-not-a-group = Lager { $layer } är inte en grupp
error-merged-not-added = Det sammanslagna fotot är sparat men kunde inte läggas till i biblioteket: { $technical-details } ({ $path })
error-camera-reported = Kameran rapporterade ett fel: { $technical-details }
error-job-store = Importens förlopp kunde inte lagras: { $technical-details }
error-job-damaged = Filen för den här importen är skadad: { $technical-details }
error-network = AI-nätverket misslyckades: { $technical-details }

# batch template path (develop/layer_template.rs:832-834) is log-only and
# stays raw.
error-people-model = Det gick inte att söka i fotot: { $technical-details }

# Enlargement and progress of prints. "Print" is the module that puts photos on
# pages, for a printer or a PDF file. Paths and printer names are values.
print-enlarge = Förstora med AI
print-enlarge-hint = Foton med färre pixlar än deras utskrift får nya detaljer från ett nätverk på den här datorn, upp till fyra gånger bredden. Tar sekunder för varje foto med ett grafikkort och minuter utan ett. Förhandsvisningen visar det inte
print-enlarge-count = { $count ->
    [one] Förstorar { $count } foto
   *[other] Förstorar { $count } foton
}
print-enlarge-none = Alla foton har tillräckligt med pixlar för den här utskriften
print-progress-photo = Foto { $current } av { $total }
print-progress-photo-part = Foto { $current } av { $total }, { $percent }%
print-progress-pages = Förbereder sidorna
print-cancel = Avbryt
print-cancel-hint = Stoppa utan att skriva ut eller skriva en fil
# A button in the status bar. It stops preparing the current print.
print-stop = Stoppa utskrift
print-stopping = Stoppar…
status-print-saved = Sparad till { $path }
status-print-sent = Skickad till { $printer }
status-print-stopped = Utskriften stoppades
error-print = Utskriften misslyckades: { $technical-details }
error-printer-list = Det gick inte att lista skrivare: { $technical-details }
# The question when the app is closed while a print is prepared.
closing-print-title = En utskrift förbereds fortfarande
closing-print-waiting = Lumenark stängs efter utskriften
closing-print-hint = Om du stoppar nu skrivs inget ut eller sparas.

# Backup, restore, add-on reports, and Backup-owned closing dialogs. Paths,
# filenames, backup/add-on names, timestamps, and diagnostics are raw values.
backup-window-title = Katalogsäkerhetskopior
backup-content = En säkerhetskopia innehåller ditt bibliotek, alla redigeringar, förinställningar och inställningar. Även importerade utseenden, kamera- och objektivprofiler, plugin och de färgprofiler du valt, men inte fotona själva.
backup-file-filter-catalogs = Kataloger
# { $interval } is a stable BackupInterval key.
backup-interval-name = { $interval ->
    [always] Varje gång
    [daily] En gång om dagen
    [weekly] En gång i veckan
   *[never] Aldrig
}
backup-interval-hint = Endast om något ändrats sedan den senaste säkerhetskopian
# { $kind } is a stable BackupKind key.
backup-kind-name = { $kind ->
    [on-exit] Vid stängning
    [manual] Manuell
    [before-restore] Före återställning
   *[before-update] Före en uppdatering
}
# { $kind } is a stable AddOnKind key.
backup-add-on-kind-name = { $kind ->
    [look] Utseende
    [camera-profile] Kameraprofil
   *[plugin] Plugin
}
# { $size } is the raw numeric readout, formatted before localization.
backup-size-kilobytes = { $size } kB
backup-size-megabytes = { $size } MB
backup-ask-when-closing = Fråga vid stängning
backup-ask-me = Fråga mig
backup-and-keep = och behåll
backup-keep-hint = Äldre tas bort, förutom de du skapar här
backup-folder-button = Mapp…
backup-folder-hint = Välj en på en annan enhet om den här skulle fallera
backup-default-folder = Standard
backup-back-up-now = Säkerhetskopiera nu
backup-no-backups = Inga säkerhetskopior i den här mappen.
backup-restore-button = Återställ…
backup-restore-from-file = Återställ från fil…
backup-restore-from-file-hint = Till exempel efter flytt till en annan dator
backup-restore-page-button = Återställ en säkerhetskopia…
backup-progress = Säkerhetskopierar katalogen…
backup-restoring-progress = Återställer katalogen…
backup-update-progress = Säkerhetskopierar biblioteket innan det uppdateras…
backup-status-backed-up = Säkerhetskopierad till { $path }
backup-status-updated = Biblioteket uppdaterades för den här versionen. En säkerhetskopia finns i { $path }
backup-close-hub-recovery = Spara Hubbens återställningskod innan du stänger Lumenark
backup-catalog-restore-hint = Återställ en säkerhetskopia för att fortsätta. En skadad katalog behålls.
# Error messages use stable structured-kind keys. The raw branch is an
# unstructured diagnostic and remains verbatim technical details. Path,
# version, and diagnostic arguments are raw values, never translated prose.
backup-error-update = { $kind ->
    [restore-from-itself] Den här filen är katalogen själv. Välj en säkerhetskopia
    [backup-missing] Säkerhetskopian har försvunnit: { $path }
    [damaged-copy] Kopian skiljer sig från originalfilen
    [catalog-unsupported-version] Katalogschemaversion { $found } är nyare än version { $supported } som stöds
    [catalog-not-found] Katalogen hittades inte på sökvägen: { $path }
    [catalog-in-use] Katalogen används
    [catalog-damaged] Katalogen är skadad: { $technical-details }
   *[raw] { $technical-details }
}
backup-error-closing = { $kind ->
    [restore-from-itself] Den här filen är katalogen själv. Välj en säkerhetskopia
    [backup-missing] Säkerhetskopian har försvunnit: { $path }
    [damaged-copy] Kopian skiljer sig från originalfilen
    [catalog-unsupported-version] Katalogschemaversion { $found } är nyare än version { $supported } som stöds
    [catalog-not-found] Katalogen hittades inte på sökvägen: { $path }
    [catalog-in-use] Katalogen används
    [catalog-damaged] Katalogen är skadad: { $technical-details }
   *[raw] { $technical-details }
}
backup-error-create = { $kind ->
    [restore-from-itself] Det gick inte att säkerhetskopiera katalogen: Den här filen är katalogen själv. Välj en säkerhetskopia
    [backup-missing] Det gick inte att säkerhetskopiera katalogen: Säkerhetskopian har försvunnit: { $path }
    [damaged-copy] Det gick inte att säkerhetskopiera katalogen: Kopian skiljer sig från originalfilen
    [catalog-unsupported-version] Det gick inte att säkerhetskopiera katalogen: Katalogschemaversion { $found } är nyare än version { $supported } som stöds
    [catalog-not-found] Det gick inte att säkerhetskopiera katalogen: Katalogen hittades inte på sökvägen: { $path }
    [catalog-in-use] Det gick inte att säkerhetskopiera katalogen: Katalogen används
    [catalog-damaged] Det gick inte att säkerhetskopiera katalogen: Katalogen är skadad: { $technical-details }
   *[raw] Det gick inte att säkerhetskopiera katalogen: { $technical-details }
}
backup-error-list = { $kind ->
    [restore-from-itself] Det gick inte att läsa säkerhetskopieringsmappen: Den här filen är katalogen själv. Välj en säkerhetskopia
    [backup-missing] Det gick inte att läsa säkerhetskopieringsmappen: Säkerhetskopian har försvunnit: { $path }
    [damaged-copy] Det gick inte att läsa säkerhetskopieringsmappen: Kopian skiljer sig från originalfilen
    [catalog-unsupported-version] Det gick inte att läsa säkerhetskopieringsmappen: Katalogschemaversion { $found } är nyare än version { $supported } som stöds
    [catalog-not-found] Det gick inte att läsa säkerhetskopieringsmappen: Katalogen hittades inte på sökvägen: { $path }
    [catalog-in-use] Det gick inte att läsa säkerhetskopieringsmappen: Katalogen används
    [catalog-damaged] Det gick inte att läsa säkerhetskopieringsmappen: Katalogen är skadad: { $technical-details }
   *[raw] Det gick inte att läsa säkerhetskopieringsmappen: { $technical-details }
}
backup-error-restore = { $kind ->
    [restore-from-itself] Katalogen återställdes inte: Den här filen är katalogen själv. Välj en säkerhetskopia
    [backup-missing] Katalogen återställdes inte: Säkerhetskopian har försvunnit: { $path }
    [damaged-copy] Katalogen återställdes inte: Kopian skiljer sig från originalfilen
    [catalog-unsupported-version] Katalogen återställdes inte: Katalogschemaversion { $found } är nyare än version { $supported } som stöds
    [catalog-not-found] Katalogen återställdes inte: Katalogen hittades inte på sökvägen: { $path }
    [catalog-in-use] Katalogen återställdes inte: Katalogen används
    [catalog-damaged] Katalogen återställdes inte: Katalogen är skadad: { $technical-details }
   *[raw] Katalogen återställdes inte: { $technical-details }
}
backup-catalog-open-status = { $kind ->
    [restore-from-itself] Katalogen är otillgänglig, redigeringar sparas inte: Den här filen är katalogen själv. Välj en säkerhetskopia
    [backup-missing] Katalogen är otillgänglig, redigeringar sparas inte: Säkerhetskopian har försvunnit: { $path }
    [damaged-copy] Katalogen är otillgänglig, redigeringar sparas inte: Kopian skiljer sig från originalfilen
    [catalog-unsupported-version] Katalogen är otillgänglig, redigeringar sparas inte: Katalogschemaversion { $found } är nyare än version { $supported } som stöds
    [catalog-not-found] Katalogen är otillgänglig, redigeringar sparas inte: Katalogen hittades inte på sökvägen: { $path }
    [catalog-in-use] Katalogen är otillgänglig, redigeringar sparas inte: Katalogen används
    [catalog-damaged] Katalogen är otillgänglig, redigeringar sparas inte: Katalogen är skadad: { $technical-details }
   *[raw] Katalogen är otillgänglig, redigeringar sparas inte: { $technical-details }
}
backup-catalog-open-problem = { $kind ->
    [restore-from-itself] Katalogen kan inte öppnas: Den här filen är katalogen själv. Välj en säkerhetskopia
    [backup-missing] Katalogen kan inte öppnas: Säkerhetskopian har försvunnit: { $path }
    [damaged-copy] Katalogen kan inte öppnas: Kopian skiljer sig från originalfilen
    [catalog-unsupported-version] Katalogen kan inte öppnas: Katalogschemaversion { $found } är nyare än version { $supported } som stöds
    [catalog-not-found] Katalogen kan inte öppnas: Katalogen hittades inte på sökvägen: { $path }
    [catalog-in-use] Katalogen kan inte öppnas: Katalogen används
    [catalog-damaged] Katalogen kan inte öppnas: Katalogen är skadad: { $technical-details }
   *[raw] Katalogen kan inte öppnas: { $technical-details }
}
closing-backup-question = Säkerhetskopiera katalogen innan du stänger?
closing-backup-accept = Säkerhetskopiera och stäng
closing-backup-without = Stäng utan säkerhetskopia
closing-backup-failed-title = Katalogen säkerhetskopierades inte
closing-backup-close-anyway = Stäng ändå
closing-export-title = Foton exporteras fortfarande
closing-export-waiting-current = Lumenark stängs efter det aktuella fotot
closing-export-waiting = Lumenark stängs efter exporten
closing-export-hint = Om du stoppar nu kan du fortsätta med resten nästa gång.
closing-work-finish = Slutför och stäng sedan
closing-work-stop = Stoppa och stäng
closing-work-cancel-hint = Stäng inte
updating-failed-title = Biblioteket säkerhetskopierades inte
updating-warning = Den här versionen av Lumenark måste uppdatera ditt bibliotek. Äldre versioner kan inte öppna det efteråt, och utan en säkerhetskopia kan du inte gå tillbaka.
updating-continue = Uppdatera utan säkerhetskopia
updating-close = Stäng Lumenark
# { $name } is a raw chosen filename; { $time } is a raw formatted timestamp.
backup-restore-file-question = Återställ { $name }?
backup-restore-list-question = Återställ säkerhetskopian från { $time }?
backup-restore-question-text = Biblioteket och alla redigeringar går tillbaka till hur de var då. Ändringar sedan dess går förlorade, om du inte återställer säkerhetskopian som skapas nu. Fotofiler ändras inte. Importhistoriken rensas, även för importer som inte är klara.
backup-restore-accept = Återställ
backup-restore-with-settings = Återställ även inställningar och förinställningar
backup-restore-with-settings-hint = Lägger även till saknade färgprofiler (ICC). Inställningarna för säkerhetskopior behålls som de är
backup-restore-missing-add-ons = Saknade utseenden, kameraprofiler och plugin läggs alltid till.
# One complete message owns all restore-report punctuation and word order.
# Presence keys are stable: zero/nonzero, missing/other, and none/present.
# { $count } and { $added } are numeric plural operands. { $added } is only an
# aggregate count: these legacy aggregate branches do not claim per-kind counts.
# { $damaged } is a raw path; { $problem } is rendered from its own stable status.
backup-restore-summary = Katalog återställd, med { $count ->
    [one] { $count } foto
   *[other] { $count } foton
}{ $damaged-kind ->
    [zero] { "" }
   *[nonzero] . Den skadade behålls som { $damaged }
}{ $settings-kind ->
    [missing] . Säkerhetskopian innehåller inga inställningar och förinställningar
   *[other] { "" }
}{ $problem-kind ->
    [none] { "" }
   *[present] . { $problem }
}{ $added-kind ->
    [zero] { "" }
   *[nonzero] . Lade till { $added ->
        [one] { $added } utseende, profil eller plugin
       *[other] { $added } utseenden, profiler eller plugin
    }
}
backup-settings-restore-failed = Inställningarna och förinställningarna återställdes inte: { $technical-details }
backup-add-ons-title = Vissa foton kan se annorlunda ut
backup-add-ons-missing-label = Foton använder dessa, men de finns inte på den här datorn:
backup-add-ons-missing-help = Importera utseenden och kameraprofiler under ”Utseenden” i Framkalla och installera plugin i inställningarna. Fotona behåller sina redigeringar och ser ut som förut efteråt.
backup-add-ons-failed-label = Dessa är skadade i säkerhetskopian eller kunde inte sparas:
backup-add-ons-other-versions-label = Dessa plugin är installerade i en annan version som behölls:
backup-add-on-failure-look-list = listan över utseenden
backup-add-on-failure-plugin-disabled-list = listan över plugin som är avstängda
# Raw names and freshly rendered stable failure descriptions use these complete
# list messages. The recursive `rest` value is never cached.
backup-add-on-list-one = { $name }
backup-add-on-list-two = { $first }, { $second }
backup-add-on-list-many = { $first }, { $rest }

# Shared with the parent Import session; integration keeps one copy of each.
# { $technical-details } is a raw, untranslated diagnostic, identified as
# technical details and never claimed as translated.
technical-details = Tekniska detaljer: { $technical-details }

# One foreign develop field issue. { $property } and { $value } are raw,
# untranslated values. { $kind } is a stable app-side key. { $value-kind } is
# "zero" without a value and "nonzero" with one; the punctuation is in
# placeables so no quotation marks render literally.
develop-field-issue = { $property }: { $kind ->
    [invalid-value] ogiltigt värde
    [out-of-range] utanför det stödda intervallet
    [duplicate-property] duplicerad egenskap
    [unsupported-process-version] processversion som inte stöds
    [missing-process-version] processversion saknas
    [conflicting-settings] motstridiga inställningar
    [native-graph-present] inhemsk Lumenark-redigeringsgraf har företräde
    [catalog-conflict] katalogredigeringar kräver uttrycklig bekräftelse
   *[unsupported-field] framkallningsfält som inte stöds
}{ $value-kind ->
    [zero] { "" }
   *[nonzero] { " (" }{ $value }{ ")" }
}

# Shared count messages; integration keeps one copy of each. Photo-only counts
# use status-photo-count above.
status-video-count = { $count ->
    [one] { $count } video
   *[other] { $count } videor
}
status-photo-and-video-count = { $photos ->
    [one] { $photos } foto
   *[other] { $photos } foton
} och { $videos ->
    [one] { $videos } video
   *[other] { $videos } videor
}

# Generic action labels shared by several Library dialogs.
action-save = Spara
action-add = Lägg till
action-delete = Ta bort
action-edit = Redigera
action-remove = Ta bort
action-replace = Ersätt
action-rename = Byt namn
action-change = Ändra
action-stop = Stoppa
action-merge = Slå samman
library-stopping = Stoppar…

# Library module: the view, grid, loupe, and compare. Filenames, paths, and
# raw diagnostics are values, not translated fragments.
library-error-read = Det gick inte att läsa biblioteket: { $technical-details }
library-error-change = Det gick inte att ändra biblioteket: { $technical-details }
library-status-opening-video = Öppnar { $filename } i videospelaren…
library-status-removed-from-folder = Borttagen från mappen: { $count ->
    [one] { $count } foto
   *[other] { $count } foton
}
library-status-keyword-removed = Nyckelord borttaget: { $count ->
    [one] { $count } foto
   *[other] { $count } foton
}
library-not-available = Biblioteket är inte tillgängligt. Du kan fortfarande öppna enstaka foton.
library-open-photo = Öppna foto…
library-no-match = Inget foto matchar filtret.
library-no-photos-here = Inga foton här. Dra några till en mapp för att lägga till dem.
library-empty = Ditt bibliotek är tomt
library-import-photos = Importera foton…
library-copy-badge = Kopia { $variant }
library-new-feedback-badge = 💬 { $count } nya
library-missing = Saknas
library-open = Öppna
library-export = Exportera…
library-export-hint = Exportera de valda fotona
library-edits-menu = Redigeringar
library-edits-menu-hint = Kopiera och klistra in redigeringar, använd förinställningar eller återställ
library-folders-menu = Mappar
library-change-capture-time = Ändra fotograferingstid…
library-change-capture-time-hint = Om kamerans klocka var fel
library-remove-from-library = Ta bort från biblioteket…
library-delete-from-disk = ⚠ Ta bort från disk…
library-delete-from-disk-hint = Flytta original, XMP-sidovagnar och RAW+JPEG-följeslagare till operativsystemets papperskorg. Detta är inte borttagning endast från katalogen
library-open-hint-video = Spela upp den här videon i systemets standardspelare
library-open-hint-awaited = Visa förhandsvisningen av det här fotot
library-open-hint-edit = Redigera det här fotot
library-no-preview = Ingen förhandsvisning
library-missing-codec-heic = { $os ->
    [linux] HEIC-foton behöver libheif med en avkodare för HEVC. På Fedora, installera libheif-freeworld från RPM Fusion; på Ubuntu och Debian, libheif1 och libheif-plugin-libde265. Starta sedan om appen
    [windows] HEIC-foton behöver ”HEIF Image Extensions” och ”HEVC Video Extensions” från Microsoft Store. Starta sedan om appen
    [macos] HEIC-foton behöver en system-HEVC-avkodare. Starta sedan om appen
   *[other] HEIC-foton kan inte öppnas på det här systemet
}
library-missing-codec-avif = { $os ->
    [linux] AVIF-foton behöver libheif med en AV1-avkodare. Installera libheif och dess AV1-avkodarplugin (paketnamn varierar beroende på distribution). Starta sedan om appen
    [windows] AVIF-foton behöver libheif med en AV1-avkodare installerad. Starta sedan om appen
    [macos] AVIF-foton behöver libheif med en AV1-avkodare installerad. Starta sedan om appen
   *[other] AVIF-foton behöver libheif med en AV1-avkodare installerad. Starta sedan om appen
}
library-missing-codec-jxl = { $os ->
    [linux] JPEG XL-foton behöver libjxl. På Fedora, installera libjxl; på Ubuntu och Debian, libjxl0.7 eller libjxl0.11. Starta sedan om appen
    [windows] JPEG XL-foton behöver libjxl. Installera JPEG XL-biblioteket för ditt operativsystem, till exempel med Homebrew på macOS. Starta sedan om appen
    [macos] JPEG XL-foton behöver libjxl. Installera JPEG XL-biblioteket för ditt operativsystem, till exempel med Homebrew på macOS. Starta sedan om appen
   *[other] JPEG XL-foton behöver libjxl. Installera JPEG XL-biblioteket för ditt operativsystem, till exempel med Homebrew på macOS. Starta sedan om appen
}
library-missing-codec-webp-decode = { $os ->
    [linux] WebP-foton behöver libwebp. På Fedora, installera libwebp; på Ubuntu och Debian, libwebp7. Starta sedan om appen
    [windows] WebP-foton behöver libwebp. Installera WebP-biblioteket för ditt operativsystem, till exempel med Homebrew på macOS. Starta sedan om appen
    [macos] WebP-foton behöver libwebp. Installera WebP-biblioteket för ditt operativsystem, till exempel med Homebrew på macOS. Starta sedan om appen
   *[other] WebP-foton behöver libwebp. Installera WebP-biblioteket för ditt operativsystem, till exempel med Homebrew på macOS. Starta sedan om appen
}
library-missing-codec-webp-export = { $os ->
    [linux] WebP-export behöver libwebp och libwebpmux. På Fedora, installera libwebp; på Ubuntu och Debian, libwebp7 och libwebpmux3. Starta sedan om appen
    [windows] WebP-export behöver libwebp och libwebpmux. Installera båda WebP-biblioteken för ditt operativsystem, till exempel med Homebrew på macOS. Starta sedan om appen
    [macos] WebP-export behöver libwebp och libwebpmux. Installera båda WebP-biblioteken för ditt operativsystem, till exempel med Homebrew på macOS. Starta sedan om appen
   *[other] WebP-export behöver libwebp och libwebpmux. Installera båda WebP-biblioteken för ditt operativsystem, till exempel med Homebrew på macOS. Starta sedan om appen
}
library-not-for-videos = Detta fungerar bara med foton. Dubbelklicka på en video för att spela upp den
library-back-to-grid = Tillbaka till rutnätet (Esc)
library-no-reference-photo = Inget referensfoto
library-loading = Läser in…
library-reference = Referens
library-candidate = Kandidat
library-previous-candidate = Föregående kandidat (vänster piltangent)
library-next-candidate = Nästa kandidat (höger piltangent)
library-right-filename = Höger: { $filename }
library-no-photo-selected = Inget foto valt
library-back-to-grid-button = Tillbaka till rutnät
library-previous-photo = Föregående foto (vänster piltangent)
library-next-photo = Nästa foto (höger piltangent)
library-position-of = { $position } av { $total }
library-grid = Rutnät
library-error-compare-preview = Det gick inte att uppdatera jämförelseförhandsvisningen: { $technical-details }
library-error-preview-update = Det gick inte att uppdatera förhandsvisningen: { $technical-details }

# Library sidebar: places, folder and keyword trees, and their menus. Node
# names are user content and stay raw. { $shared } is "yes" or "no".
library-watch-folder = Bevaka en mapp…
library-watch-folder-hint = Importera nya foton så snart de visas i en mapp, till exempel medan du fotograferar med en ansluten kamera
library-find-similar = Hitta liknande foton…
library-find-similar-hint = Jämför hur fotona som visas nu ser ut, till exempel för att hitta mindre kopior. Detta läser varje foto en gång, vilket kan ta lång tid, men inget ändras förrän du bestämmer dig
library-all-photos = Alla foton
library-unsorted = I ingen mapp
library-projects = Projekt
library-folders = Mappar
library-keywords = Nyckelord
library-projects-empty = Skapa ett projekt för att gruppera ett arbete.
library-folders-empty = Skapa en mapp och dra sedan foton till den.
library-keywords-empty = Välj foton för att lägga till nyckelord till dem.
library-project-settings-title = Projektinställningar
library-default-develop-preset = Standardframkallningsförinställning
library-default-develop-preset-hint = Tillämpas när ett foto utan redigeringar öppnas inom det här projektet
library-export-preset = Exportförinställning
library-export-preset-hint = Tillämpas när foton från det här projektet exporteras
library-project-disk-folder = Mapp på disk
library-project-disk-folder-hint = För filerna i det här projektet, som nya foton och exporter. Filer som finns stannar där de är
library-project-disk-folder-none = Ingen. Välj en mapp eller ange dess sökväg
library-project-disk-folder-note = Den innehåller endast filer. Redigeringar, betyg och nyckelord stannar i biblioteket, så en kopia av mappen innehåller inte dem.
library-project-originals-name = Undermapp för nya foton
library-project-exports-name = Undermapp för exporter
library-project-folder-used = Den här mappen tillhör projektet ”{ $project }”, finns inuti dess mapp eller innehåller den. Välj en annan.
library-project-folder-names = Undermapparna behöver två olika namn utan tecken som / eller :
library-project-folder-missing = Den här mappen och den runt den finns inte, eller så är deras enhet inte ansluten.
library-project-folder-relative = Ange hela sökvägen till mappen.
library-project-folder-on-camera = Den här mappen finns på en kamera eller ett minneskort. Välj en på den här datorn eller en annan enhet.
library-project-folder-failed = Mappen kunde inte skapas: { $technical-details }
library-project-folder-lost = Mappen för det här projektet finns inte där. Dess enhet kanske inte är ansluten. Om den flyttades eller bytte namn, välj dess nya plats och spara: foton med samma innehåll hittas där igen.
library-project-all-inside = Alla foton i det här projektet lagras i det
library-project-elsewhere = { $count } av { $total } foton lagras någon annanstans
library-show-them = Visa dem
library-only-elsewhere = Endast foton utanför projektets mapp på disk visas
library-show-all-again = Visa alla
library-status-already-in = Redan i { $name }
library-status-added-to = Lade till { $count ->
    [one] { $count } foto
   *[other] { $count } foton
} i { $name }
library-delete-smart-folder-title = Ta bort den smarta mappen { $name }?
library-delete-smart-folder-text = { $shared ->
    [yes] Alla foton stannar i biblioteket. Den synkroniseras inte här längre men stannar i Hubben och på andra datorer. Du kan ångra detta tills du stänger Lumenark.
   *[no] Alla foton stannar i biblioteket. Du kan ångra detta tills du stänger Lumenark.
}
library-delete-folder-title = Ta bort mappen { $name }?
library-delete-folder-text = { $shared ->
    [yes] Dess undermappar tas också bort. Alla foton stannar i biblioteket. Den synkroniseras inte här längre men stannar i Hubben och på andra datorer. Du kan ångra detta tills du stänger Lumenark.
   *[no] Dess undermappar tas också bort. Alla foton stannar i biblioteket. Du kan ångra detta tills du stänger Lumenark.
}
library-delete-keyword-title = Ta bort nyckelordet { $name }?
library-delete-keyword-text = Det tas bort från alla foton, med nyckelorden inuti det. Fotona stannar i biblioteket. Du kan ångra detta tills du stänger Lumenark.
library-folders-hint = Mappar finns bara i Lumenark. Ett foto kan finnas i flera av dem och dess fil flyttas aldrig
library-keywords-hint = Ett foto med ett nyckelord hittas också av nyckelorden runt det
library-header-menu-hint = Ändra vad som är valt nedan
library-header-menu-disabled-hint = Välj något nedan först
library-new-folder-hint = Ny mapp
library-new-keyword-hint = Nytt nyckelord
library-shared-project-locked = Du får inte ändra det här delade projektet
library-shared-project-menu = Delat projekt…
library-invite-members = Bjud in och medlemmar…
library-members = Medlemmar…
library-sync-now = Synkronisera nu
library-stop-sharing = Sluta dela…
library-leave = Lämna…
library-share = Dela…
library-edit-rule = Redigera regel
library-project-settings-menu = Projektinställningar…
library-import-into-folder = Importera till mapp…
library-new-subfolder = Ny undermapp
library-new-keyword-inside = Nytt nyckelord inuti
library-move-to = Flytta till
library-top-level = Toppnivå
library-merge-into = Slå samman till
library-merge-into-hint = Ersätt det här nyckelordet med ett annat på alla foton
library-delete-menu = Ta bort…
library-none-choice = — ingen —

# Library filter bar and smart-folder rule editing. { $color } is a stable
# app-side key (the canonical catalog value), not translated data.
library-search-hint = Sök
library-at-least = Minst
library-flag-picks = Valda
library-flag-none = Ingen flagga
library-flag-rejects = Ratade
library-flag-pick = Välj
library-flag-reject = Rata
library-date-from = Från
library-date-to = till
library-any-time = När som helst
library-last-days = Senaste { $days } dagarna
library-any-camera = Vilken kamera som helst
library-any-lens = Vilket objektiv som helst
library-selected-cameras = { $count } kameror
library-selected-lenses = { $count } objektiv
library-clear-filter = Rensa filter
library-shown-selected = { $shown } av { $total } visas, { $selected } valda
library-select-all = Markera alla
library-select-none = Avmarkera alla
library-save-as-smart-folder = Spara som smart mapp
library-save-as-smart-folder-hint = En mapp som alltid innehåller fotona som visas nu och nya som matchar
library-rule-of = Regel för { $name }:
library-rule-hint = Välj en mapp eller ett nyckelord till vänster och ett filter ovan.
library-save-rule = Spara regel
library-save-rule-disabled-hint = En smart mapp kan inte baseras på en annan smart mapp
library-match-all = Alla
library-match-all-hint = Alla villkor måste uppfyllas (OCH)
library-match-any = Något
library-match-any-hint = Något villkor kan uppfyllas (ELLER)
library-photo-size-hint = Fotonas storlek
library-second-window-hint = Visa det valda fotot stort på en annan skärm
library-second-window = Andra fönstret
library-focus-mode-hint = Visa bara fotot, utan paneler
library-focus-mode = Fokusläge
library-select-photo-first = Välj ett foto först
library-compare = Jämför
library-compare-hint = Jämför två foton sida vid sida
library-loupe = Lupp
library-loupe-hint = Visa det valda fotot stort
library-grid-hint = Visa små foton
library-date-hint = År-månad-dag
library-color-label = { $color ->
    [red] Röd
    [orange] Orange
    [yellow] Gul
    [green] Grön
    [blue] Blå
    [purple] Lila
   *[magenta] Magenta
}

# Library details panel. Keyword paths and file names are user content.
library-select-photo-hint = Välj ett foto för att betygsätta det eller lägga till det i mappar.
library-double-click-hint = Dubbelklicka på ett foto för att redigera det eller en video för att spela upp den.
library-edits-menu-button = Redigeringar ⏷
library-folders-menu-button = Mappar ⏷
library-shared-no-edit = Du får inte redigera några av dessa foton från delade projekt.
library-suggest-keywords = Föreslå nyckelord
library-suggest-keywords-hint = Låt AI hitta nyckelord för de valda fotona
library-file-missing = Filen saknas
library-file = Fil
library-jpeg = JPEG
library-taken = Fotograferad
library-size = Storlek
# An example of a keyword below another one.
library-keyword-example-hint = Platser/Italien
library-keyword-remove-hint = { $path }{ "\u000A" }Klicka för att ta bort
library-keyword-removable = { $name } ✖
library-keyword-removable-count = { $name } ({ $count }) ✖
library-new-folder-button = + Ny mapp
library-remove-from-folder = Ta bort från den här mappen
library-remove-from-folder-hint = Fotot stannar i biblioteket och i sina andra mappar

# Library capture-time dialog. Dates, offsets, and zone names are raw values;
# EXIF and XMP are technical tokens.
library-capture-time-title = Ändra fotograferingstiden för { $count ->
    [one] { $count } foto
   *[other] { $count } foton
}
library-capture-time-originals-stay = Originalfilerna behålls som de är.
library-capture-time-local-unchanged = Lokala datum- och tidsvärden behålls oförändrade.
library-unknown = Okänd
library-new-utc-offset = Ny UTC-offset: { $offset }
library-capture-time-restore-original = Återställ originalfilens värde, inklusive dess offset och zon.
library-capture-time-offset-error = Ange en offset som +02:00 eller -05:30, eller lämna den tom
library-capture-time-exact-error = Ange ett datum och en tid som 2025-12-31 18:30:00
library-reset-to-original = Återställ till original
library-move-by-amount = Flytta med ett belopp
library-move-by-amount-hint = Till exempel efter en resa med fel tidszon
library-later = Senare
library-earlier = Tidigare
library-days = Dagar
library-hours = Timmar
library-minutes = Minuter
library-seconds = Sekunder
library-exact-time-of-photo = Ange den exakta tiden för ett foto
library-exact-time-hint = Till exempel från en klocka i fotot eller från en annan kamera
library-others-move-same = De andra flyttas med samma belopp.
library-year-month-day-hours-minutes = År-månad-dag timmar:minuter
library-change-utc-offset = Ändra UTC-offset
library-change-utc-offset-hint = Till exempel +02:00 eller -05:30. Namngivna zoner konverteras inte.
library-offset-empty-hint = Lämna tom när offseten är okänd. Lokala tider behålls oförändrade.
library-same-offset-all = Samma offset tillämpas på varje valt foto.
library-previous-photo-hint = Föregående foto
library-next-photo-hint = Nästa foto
library-photo = Foto
library-now = Nu
library-new = Ny
library-stays-as-it-is = Behålls som den är
library-and-more = Och { $count } till
library-no-time-to-change = Utan en tid att ändra, så de behålls som de är: { $count ->
    [one] { $count } foto
   *[other] { $count } foton
}
library-status-capture-time-changed = Fotograferingstid ändrad: { $count ->
    [one] { $count } foto
   *[other] { $count } foton
}
library-status-capture-time-offset-changed = Offset för fotograferingstid ändrad: { $count ->
    [one] { $count } foto
   *[other] { $count } foton
}
library-status-capture-time-reset = Fotograferingstid återställd: { $count ->
    [one] { $count } foto
   *[other] { $count } foton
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
        [estimated] uppskattad från filändring
        [edited] redigerad
       *[legacy] äldre
    }
    [offset-provenance] { $time } — { $offset }, { $provenance-kind ->
        [none] { "" }
        [exif] EXIF
        [xmp] XMP
        [estimated] uppskattad från filändring
        [edited] redigerad
       *[legacy] äldre
    }
    [zone-provenance] { $time } — { $zone }, { $provenance-kind ->
        [none] { "" }
        [exif] EXIF
        [xmp] XMP
        [estimated] uppskattad från filändring
        [edited] redigerad
       *[legacy] äldre
    }
   *[offset-zone-provenance] { $time } — { $offset }, { $zone }, { $provenance-kind ->
        [none] { "" }
        [exif] EXIF
        [xmp] XMP
        [estimated] uppskattad från filändring
        [edited] redigerad
       *[legacy] äldre
    }
}

# Library comment thread. Author names and comment bodies are user content.
library-comments = Kommentarer
library-comments-multiple = Kommentarer redigeras ett foto i taget. Välj ett foto för att läsa och skriva dess kommentarer.
library-comments-video = Videor har inga kommentarer i den här versionen.
library-no-comments-yet = Inga kommentarer ännu.
library-comment-signed-hint = Nya kommentarer signeras ”{ $author }”. Ändra namnet i samarbetsinställningarna.
library-write-comment = Skriv en kommentar
library-delete-comment-question = Ta bort den här kommentaren?
library-status-comment-added = Kommentar tillagd
library-status-comment-saved = Kommentar sparad
library-status-comment-deleted = Kommentar borttagen

# Library description and custom-field editors. { $field } and { $name } are
# stable keys or raw user content; custom field labels are user content.
library-description-field = { $field ->
    [title] Titel
    [caption] Bildtext
    [creator] Skapare
   *[copyright] Upphovsrätt
}
library-description-field-in-text = { $field ->
    [title] titel
    [caption] bildtext
    [creator] skapare
   *[copyright] upphovsrätt
}
library-gps-location-in-text = GPS-plats
library-custom-field = Anpassat fält
library-custom-field-in-text = ”{ $name }”
library-remove-field-hint = Ta bort { $field }
library-status-description-changed = { $field-kind ->
    [fixed] { $field ->
        [title] Titel
        [caption] Bildtext
        [creator] Skapare
        [location] GPS
       *[copyright] Upphovsrätt
    }
    [custom] { $name }
   *[custom-missing] Anpassat fält
} ändrad: { $count ->
    [one] { $count } foto
   *[other] { $count } foton
}
library-remove-field-question = Ta bort { $field } för { $count ->
    [one] { $count } foto
   *[other] { $count } foton
}?
library-replace-field-question = Ersätt { $field } för { $count ->
    [one] { $count } foto
   *[other] { $count } foton
}?
library-description-question-text = Några av dem har redan en.
library-fill-creator-copyright = Fyll i skapare och upphovsrätt
library-fill-creator-copyright-hint = Använd texterna från inställningarna där de saknas
library-status-creator-copyright-changed = Skapare och upphovsrätt: { $count ->
    [one] { $count } foto
   *[other] { $count } foton
} ändrade
library-custom-fields-button = Anpassade fält…
library-custom-fields-hint = Lägg till fält för annan information, som en klient eller ett jobbnummer
library-fill-in-menu = Fyll i ⏷
library-fill-in-hint = Använd en mall för anpassade fält som inte har något värde ännu
library-status-template-nothing = { $name }: det fanns inget att fylla i
library-status-template-changed = { $name }: { $count ->
    [one] { $count } foto
   *[other] { $count } foton
} ändrade
library-error-gps-location = Detta är ingen GPS-plats: använd grader som 48.505, 2.26
library-different-values = Olika värden
library-location-hint = Som 48.505, 2.26
library-error-find-photos-without-metadata = Det gick inte att hitta foton utan metadata: { $technical-details }
library-error-read-photos-metadata = Det gick inte att läsa metadata för foton: { $technical-details }
library-template-added-hint = Tillagd till importerade foton som inte har någon skapare eller upphovsrätt.
library-your-name-hint = Ditt namn
library-copyright-hint = © { "{year}" } Ditt namn
library-year-hint = { "{year}" } är året då ett foto togs.

# Library photo merging. { $kind } and { $projection } are stable app-side
# keys; file names are raw values.
library-merge-to-hdr = Slå samman till HDR…
library-merge-to-hdr-hint = Skapar ett foto från RAW-foton av samma motiv med olika exponeringar. Det har detaljer i ljusa och mörka delar och kan redigeras som ett RAW-foto
library-merge-to-panorama = Slå samman till panorama…
library-merge-to-panorama-hint = Skapar ett brett foto från RAW-foton som överlappar. Det kan redigeras som ett RAW-foto
library-status-merge-wait = Vänta tills de andra fotona har slagits samman
library-status-merge-select-two = Välj minst två olika foton
library-merge-title = Slå samman { $count ->
    [one] { $count } foto
   *[other] { $count } foton
} till { $kind ->
    [hdr] HDR
   *[panorama] ett panorama
}
library-merge-saved-as = Det sparas som en DNG-fil bredvid fotona. De behålls som de är.
library-merge-problem-raw-only = Endast RAW-foton kan slås samman
library-merge-problem-too-many = Välj högst { $max } foton
library-merge-problem-cameras = Fotona kommer från olika kameror
library-status-merging = Slår samman foton…
library-status-merging-stopped = Sammanslagningen stoppades
library-error-merge = Det gick inte att slå samman fotona: { $technical-details }
library-merge-progress = Slår samman foton
library-hdr-description = Det nya fotot ser ut som det med mittexponeringen men behåller detaljer i ljusa och mörka delar. I Framkalla, sänk Exponering och höj Skuggor för att visa dem.
library-hdr-align = Justera foton
library-hdr-align-hint = För foton som togs utan stativ
library-hdr-remove-movement = Ta bort rörelse
library-hdr-remove-movement-hint = Använder bara ett foto där något rörde sig, till exempel personer eller löv
library-panorama-description = Fotona måste överlappa, helst med en tredjedel, och tas från samma plats. Deras ordning spelar ingen roll.
library-projection = Projektion
library-projection-name = { $projection ->
    [automatic] Automatisk
    [perspective] Perspektiv
    [cylinder] Cylinder
   *[sphere] Sfär
}
library-projection-hint = { $projection ->
    [automatic] Väljer projektionen efter hur mycket fotona visar
    [perspective] Alla raka linjer förblir raka. För smala vyer
    [cylinder] Upprätta linjer förblir raka. För breda vyer
   *[sphere] För vyer som är breda och höga, upp till hela runt
}
library-panorama-crop = Beskär tomma kanter
library-panorama-crop-hint = Kanterna på ett panorama är inte raka. Utan detta är delarna runt det svarta
library-status-merged = Sammanslagen till { $name }{ $not-aligned-kind ->
    [zero] { "" }
   *[nonzero] { ". " }{ $not-aligned ->
        [one] { $not-aligned } foto
       *[other] { $not-aligned } foton
    } kunde inte justeras
}

# Library missing-file search. Paths and reasons are raw values. { $state } is
# "stopped" or "finished"; the *-kind arguments are "zero" or "nonzero".
library-find-missing-file = Hitta saknad fil…
library-find-missing-file-hint = Välj var filen finns nu. Andra saknade foton som flyttades på samma sätt hittas också
library-search-folder-button = Sök i en mapp efter saknade filer…
library-search-folder-hint = Letar efter alla saknade filer i biblioteket i en mapp och dess undermappar, efter namn och innehåll
library-missing-files = Saknade filer: { $count }
library-missing-files-hint = Deras filer flyttades, bytte namn eller togs bort, eller så är deras disk inte ansluten
library-show-only-these = Visa bara dessa
library-status-wait-search-import = Vänta tills den aktuella sökningen eller importen är klar
library-status-looking-for-missing = Letar efter saknade filer…
library-error-check-files = Det gick inte att kontrollera filerna: { $technical-details }
library-error-no-file-found = Ingen fil hittades igen: { $technical-details }
library-stop-search = Stoppa sökning
library-progress-of = { $done } av { $total }
library-status-search-result = { $state ->
    [stopped] Sökning stoppad
   *[finished] Sökning klar
}: { $found ->
    [one] { $found } foto
   *[other] { $found } foton
} hittades igen{ $companions-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $companions } JPEG för RAW-foton
}{ $missing-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $missing } saknas fortfarande
}{ $failed-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $failed } inte lästa
}{ $details-kind ->
    [zero] { "" }
   *[nonzero] { ": " }{ $technical-details }
}
library-find-file-dialog-title = Hitta { $name }
library-search-folder-dialog-title = Sök i en mapp efter saknade filer

# Library RAW+JPEG pairs.
library-combine-pairs = Kombinera RAW och JPEG
library-combine-pairs-hint = Valda RAW- och JPEG- eller HEIC-foton med samma namn blir ett foto om de finns i samma mapp eller togs samtidigt. Filerna stannar där de är
library-separate-pairs = Separera RAW och JPEG
library-separate-pairs-hint = JPEG:en blir ett eget foto, med samma metadata men utan redigeringar
library-error-find-pairs = Det gick inte att hitta RAW- och JPEG-par: { $technical-details }
library-status-pairs-not-combined-copies = Inte kombinerade, eftersom JPEG:en har virtuella kopior. Ta bort dem först
library-status-pairs-none-selected = Inga RAW- och JPEG-foton med samma namn är valda
library-status-pairs-combined = RAW och JPEG kombinerade: { $count ->
    [one] { $count } foto
   *[other] { $count } foton
}
library-error-combine-pairs = Det gick inte att kombinera RAW och JPEG: { $technical-details }
library-pair-question-title = Kombinera RAW och JPEG för { $count ->
    [one] { $count } foto
   *[other] { $count } foton
}?
library-pair-question-text = RAW- och JPEG-fotot har olika betyg, etiketter, flaggor eller texter, eller så har JPEG:en redigeringar. Vilka vill du behålla? Nyckelord och mappar från båda behålls.
action-combine = Kombinera
library-pair-raw-choice = De från RAW-fotot
library-pair-raw-hint = Redigeringar av JPEG-fotot tas bort. Detta kan inte ångras.
library-pair-jpeg-choice = De från JPEG-fotot
library-pair-jpeg-hint = Om den har redigeringar ersätter de RAW-fotots, som stannar i historiken. De kan se annorlunda ut på ett RAW-foto.
library-error-separate-pairs = Det gick inte att separera RAW och JPEG: { $technical-details }
library-status-pairs-separated = RAW och JPEG separerade: { $count ->
    [one] { $count } foto
   *[other] { $count } foton
}{ $failed-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $failed } misslyckades
}{ $details-kind ->
    [zero] { "" }
   *[nonzero] { ": " }{ $technical-details }
}

# Library similar-photo search and review. { $state } is "stopped", "no-new",
# "none", or "found"; { $choice } is "skip", "replace", or "keep-both"; the
# *-kind and sep-* arguments are stable app-side keys.
library-status-looking-for-similar = Letar efter liknande foton…
library-error-find-similar = Det gick inte att hitta liknande foton: { $technical-details }
library-similar-photos-button = Liknande foton: { $count ->
    [one] { $count } grupp
   *[other] { $count } grupper
}…
library-show-kept-button = Visa { $count ->
    [one] { $count } foto
   *[other] { $count } foton
} som behölls tidigare…
library-show-kept-hint = Bestäm igen om liknande foton som du ville behålla
library-similar-stop-hint = Foton som redan jämförts läses inte igen nästa gång
library-similar-progress-hint = Letar efter liknande foton
library-status-similar-found = { $state ->
    [stopped] Sökningen efter liknande foton stoppades. Nästa fortsätter där
    [no-new] Inga nya liknande foton bland { $count ->
        [one] { $count } foto
       *[other] { $count } foton
    }
    [none] Inga liknande foton bland { $count ->
        [one] { $count } foto
       *[other] { $count } foton
    }
   *[found] { $groups ->
        [one] { $groups } grupp
       *[other] { $groups } grupper
    } med liknande foton bland { $count ->
        [one] { $count } foto
       *[other] { $count } foton
    }
}{ $kept-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $kept } behölls tidigare
}{ $left-out-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $left-out } kunde inte jämföras
}
library-similar-choice-name = { $choice ->
    [skip] Ta bort
    [replace] Ersätt
   *[keep-both] Behåll båda
}
library-similar-choice-description = { $choice ->
    [skip] Behåll bara fotot till vänster
    [replace] Fil från högra fotot, redigeringar från det vänstra
   *[keep-both] Båda stannar och hittas inte tillsammans igen
}
library-similar-choice-key-hint = { $choice ->
    [skip] Fotot till höger tas bort från biblioteket när du tillämpar det.
    [replace] Det vänstra fotot behåller allt utom sin fil. Posten till höger tas bort med sina egna redigeringar. Den tidigare filen stannar på disk.
   *[keep-both] Tills ett av dem får en annan fil.
} Även tangent { $number }
library-similar-choice-disabled-hint = En RAW-fil och ett annat format kan inte ersätta varandra, och inte heller foton som består av en RAW- och en JPEG-fil
library-similar-kept-before = Behölls tidigare
library-similar-undecided = Obestämd
library-similar-stays = Stannar
library-similar-similar = Liknande
library-similar-better-hint = Den stannar i stället för fotot till vänster, och du bestämmer om det senare
library-similar-remove-rest = Ta bort resten
library-similar-remove-rest-hint = Ta bort alla foton i den här gruppen som du inte bestämt om. Inget händer förrän du tillämpar dina val
library-similar-measuring = Jämför skärpan…
library-similar-undecided-count = { $count } obestämda
library-similar-apply = Tillämpa val
library-similar-apply-confirm = Tillämpa val…
library-similar-apply-disabled-hint = Det finns inga val ännu. Obestämda foton stannar
library-similar-decisions-summary = Ta bort: { $removed } · Ersätt: { $replaced } · Behåll: { $kept }
library-status-similar-applied = Liknande foton: { $replaced-kind ->
    [zero] { "" }
   *[nonzero] { $replaced } ersatta
}{ $removed-kind ->
    [zero] { "" }
   *[nonzero] { $sep-removed ->
        [yes] { ", " }
       *[no] { "" }
    }{ $removed } borttagna
}{ $kept-kind ->
    [zero] { "" }
   *[nonzero] { $sep-kept ->
        [yes] { ", " }
       *[no] { "" }
    }{ $kept } behållna
}
library-similar-question-text = { $replaced-kind ->
    [zero] { "" }
   *[nonzero] { $replaced ->
        [one] { $replaced } foto
       *[other] { $replaced } foton
    } kommer att använda en annan fil och behålla redigeringarna.
}{ $removed-kind ->
    [zero] { "" }
   *[nonzero] { $sep-removed ->
        [yes] { " " }
       *[no] { "" }
    }{ $removed ->
        [one] { $removed } foto
       *[other] { $removed } foton
    } kommer att tas bort, med virtuella kopior, redigeringar, betyg och nyckelord.
}{ $kept-kind ->
    [zero] { "" }
   *[nonzero] { $sep-kept ->
        [yes] { " " }
       *[no] { "" }
    }{ $kept ->
        [one] { $kept } foto
       *[other] { $kept } foton
    } kommer att behållas och inte hittas som liknande igen.
}
library-similar-close-question = Stäng utan att tillämpa { $count ->
    [one] { $count } val
   *[other] { $count } val
}?
library-similar-close-text = Alla foton stannar som de är.
action-close = Stäng
library-similar-apply-question = Tillämpa { $count ->
    [one] { $count } val
   *[other] { $count } val
}?
action-apply = Tillämpa
library-similar-undo-hint = Du kan ångra detta tills du stänger Lumenark.
library-similar-undo-hover-hint = Du kan ångra detta tills du stänger Lumenark
library-similar-show-kept-button = Visa { $count } som behölls tidigare…
library-similar-show-kept-hint = Sök igen, med liknande foton som du ville behålla
library-similar-keep-files = Behåll de borttagna filerna på disk
library-similar-trash-files = Flytta de borttagna filerna till papperskorgen
library-similar-trash-warning = ⚠ Original, XMP-sidovagnar och JPEG-filer för RAW-foton lämnar sina mappar. Du kan inte ångra detta, och tidigare ändringar i biblioteket kan inte heller ångras efteråt
library-status-similar-wait-loaded = Vänta tills båda fotona är inlästa och försök sedan igen
library-error-similar-save-edits = Inget ändrades, eftersom sparandet av redigeringarna misslyckades: { $technical-details }
library-similar-all-photos = Alla foton
library-similar-all-photos-hint = Tillbaka till alla foton (Esc)
library-similar-group-of = Grupp { $group } av { $groups }, { $count ->
    [one] { $count } foto
   *[other] { $count } foton
}
library-similar-identical = Filerna är identiska
library-similar-look-alike = De ser likadana ut. Detta kan vara en kopia eller ett annat foto av samma motiv
library-similar-not-compared = Inte jämförda: { $count ->
    [one] { $count } foto
   *[other] { $count } foton
}
library-similar-missing-files = Filer som saknas: { $count }
library-similar-not-read = Inte läst
library-similar-apply-first = Tillämpa dina val först
library-similar-video = Video

# Library undo and redo. { $step } is the stable LibraryStepKind key; { $verb } and
# { $travel } are the stable keys "undo" or "redo".
library-undo = Ångra
library-redo = Gör om
library-undo-hint = { $travel ->
    [undo] Ångra
   *[redo] Gör om
}: { $step ->
    [add-to-folder] Lägga till i en mapp
    [remove-from-folder] Ta bort från en mapp
    [create-folder] Skapa en mapp
    [create-smart-folder] Skapa en smart mapp
    [create-project] Skapa ett projekt
    [project-settings] Projektinställningar
    [change-smart-folder] Ändra en smart mapp
    [move-folder] Flytta en mapp
    [rename-folder] Byta namn på en mapp
    [delete-folder] Ta bort en mapp
    [add-keyword] Lägga till ett nyckelord
    [create-keyword] Skapa ett nyckelord
    [remove-keyword] Ta bort ett nyckelord
    [rename-keyword] Byta namn på ett nyckelord
    [move-keyword] Flytta ett nyckelord
    [merge-keywords] Slå samman nyckelord
    [delete-keyword] Ta bort ett nyckelord
    [custom-field] Anpassat fält
    [metadata-template] Metadata-mall
    [remove-from-library] Ta bort från biblioteket
    [resolve-similar] Bestämma om liknande foton
    [rating] Betyg
    [label] Etikett
    [flag] Flagga
    [title] Titel
    [caption] Bildtext
    [creator] Skapare
    [copyright] Upphovsrätt
    [location] Plats
    [creator-and-copyright] Skapare och upphovsrätt
    [capture-time] Fotograferingstid
    [capture-time-offset] Offset för fotograferingstid
    [import] Import
   *[reset-capture-time] Återställa fotograferingstid
}
library-nothing-to-undo = { $travel ->
    [undo] Inget att ångra
   *[redo] Inget att göra om
}
library-status-nothing-to-travel = { $travel ->
    [undo] Inget att ångra i biblioteket
   *[redo] Inget att göra om i biblioteket
}
library-status-travel = { $verb ->
    [undo] Ångrat
   *[redo] Omgjort
}: { $step ->
    [add-to-folder] Lägga till i en mapp
    [remove-from-folder] Ta bort från en mapp
    [create-folder] Skapa en mapp
    [create-smart-folder] Skapa en smart mapp
    [create-project] Skapa ett projekt
    [project-settings] Projektinställningar
    [change-smart-folder] Ändra en smart mapp
    [move-folder] Flytta en mapp
    [rename-folder] Byta namn på en mapp
    [delete-folder] Ta bort en mapp
    [add-keyword] Lägga till ett nyckelord
    [create-keyword] Skapa ett nyckelord
    [remove-keyword] Ta bort ett nyckelord
    [rename-keyword] Byta namn på ett nyckelord
    [move-keyword] Flytta ett nyckelord
    [merge-keywords] Slå samman nyckelord
    [delete-keyword] Ta bort ett nyckelord
    [custom-field] Anpassat fält
    [metadata-template] Metadata-mall
    [remove-from-library] Ta bort från biblioteket
    [resolve-similar] Bestämma om liknande foton
    [rating] Betyg
    [label] Etikett
    [flag] Flagga
    [title] Titel
    [caption] Bildtext
    [creator] Skapare
    [copyright] Upphovsrätt
    [location] Plats
    [creator-and-copyright] Skapare och upphovsrätt
    [capture-time] Fotograferingstid
    [capture-time-offset] Offset för fotograferingstid
    [import] Import
   *[reset-capture-time] Återställa fotograferingstid
}{ $count-kind ->
    [nodes] { "" }
    [nothing] { ", " }inget kvar att ändra
   *[count] { ", " }{ $count ->
        [one] { $count } foto
       *[other] { $count } foton
    }
}

# Library removal and trash. Paths and reasons are raw values. { $note-kind } is
# "zero", "told", or "told-and-deleted".
library-undo-import-question = Ångra importen av { $count ->
    [one] { $count } foto
   *[other] { $count } foton
}?
library-undo-import-text = De tas bort från biblioteket, med allt du ändrat sedan importen. Deras filer stannar på disk, och foton som biblioteket hade innan behålls som de är. Gör om tar tillbaka allt, tills du ändrar något annat i biblioteket eller stänger Lumenark.{ $note-kind ->
    [zero] { "" }
    [told] { " " }Andra med ett delat projekt informeras, och deras filer stannar också.
   *[told-and-deleted] { " " }Andra med det delade projektet informeras, och filerna de tog emot går till deras papperskorg.
}
library-undo-import-confirm = Ångra import
library-undo-import-decline = Behåll fotona
library-remove-question = Ta bort { $count ->
    [one] { $count } foto
   *[other] { $count } foton
} från biblioteket?
library-remove-text = Deras redigeringar, betyg och nyckelord tas bort. Du kan ångra detta tills du stänger Lumenark. Filerna stannar på disk. För att bara dölja foton här, ta bort dem från mappen i stället.{ $note-kind ->
    [zero] { "" }
    [told] { " " }Andra med ett delat projekt informeras, och deras filer stannar också.
   *[told-and-deleted] { " " }Andra med det delade projektet informeras, och filerna de tog emot går till deras papperskorg.
}
library-remove-confirm = Ta bort från biblioteket
library-status-removed-from-library = Tog bort { $count ->
    [one] { $count } foto
   *[other] { $count } foton
} från biblioteket
library-error-save-edits = Det gick inte att spara redigeringarna: { $technical-details }
library-trash-question = Flytta { $count ->
    [one] { $count } foto
   *[other] { $count } foton
} till papperskorgen?
library-trash-text = Originalfotona, befintliga XMP-sidovagnar (båda namngivningskonventionerna) och RAW+JPEG-följeslagare med sina sidovagnar flyttas till operativsystemets papperskorg, inte raderas permanent. Efter att alla filer för ett foto flyttats lyckas tas dess katalogposter, redigeringar, betyg och nyckelord bort. Delade original med ovalda virtuella kopior hoppas över. Om importer, bevakade mappar, exporter, sidovagnsskrivning eller fot inläsning är aktiva ber Lumenark dig vänta och försöka igen. Lumenark kan inte ångra den här åtgärden och rensar bibliotekets ångra/gör-om-historik. Om en fil misslyckas kan tidigare filer redan ligga i papperskorgen; rapporten listar dem. Återställ via operativsystemet och importera igen{ $note-kind ->
    [zero] { "" }
    [told] { " " }Andra med ett delat projekt informeras, och deras filer stannar också.
   *[told-and-deleted] { " " }Andra med det delade projektet informeras, och filerna de tog emot går till deras papperskorg.
}
action-move-to-trash = Flytta till papperskorgen
library-trash-warning = ⚠ Filer lämnar sina aktuella mappar. Detta är skilt från borttagning endast från katalogen
library-error-trash-save-edits = Filer flyttades inte eftersom sparandet av redigeringarna misslyckades: { $technical-details }
library-error-files-not-moved-busy = Filer flyttades inte: Vänta tills importer, bevakade mappar, exporter, sidovagnsskrivning och fot inläsning är klara och försök sedan igen
library-status-trash = { $removed-kind ->
    [zero] Inga foton borttagna från biblioteket
   *[nonzero] Flyttade { $removed ->
        [one] { $removed } foto
       *[other] { $removed } foton
    } till papperskorgen
}{ $failed-kind ->
    [zero] { " (" }{ $files } filer{ ")" }
   *[nonzero] { "; " }{ $failed ->
        [one] { $failed } foto
       *[other] { $failed } foton
    } misslyckades
}{ $details-kind ->
    [zero] { "" }
   *[nonzero] { ": " }{ $problem-kind ->
        [refresh-failed] Filer flyttades, men uppdateringen av biblioteket misslyckades: { $technical-details }
        [recheck-photo-failed] Kunde inte kontrollera fotot igen före bearbetning: { $technical-details }
        [changed-before-processing] Katalogen eller filerna ändrades före bearbetning. Dess poster behölls; försök papperskorgsåtgärden igen
        [catalog-changed-during-move] Katalogen ändrades medan filer flyttades. Dess poster behölls; inga fler filer flyttades
        [recheck-catalog-failed] Kunde inte kontrollera katalogen igen medan filer flyttades: { $technical-details }. Dess poster behölls; inga fler filer flyttades
        [move-failed] Kunde inte flytta { $problem-path } till papperskorgen: { $technical-details }
        [catalog-changed-retry] Katalogen ändrades medan filer flyttades. Dess poster behölls; försök papperskorgsåtgärden igen
        [catalog-remove-failed] Filer flyttades till papperskorgen, men borttagningen av katalogposterna misslyckades: { $technical-details }
        [same-file-as-companion] Originalet och dess följeslagare är samma fil
        [compare-companion-failed] Kunde inte jämföra originalet och dess följeslagare: { $technical-details }
        [inspect-sidecars-failed] Kunde inte inspektera sidovagnar för { $problem-path }: { $technical-details }
        [sidecar-cataloged-as-photo] Sidovagn { $problem-path } är också katalogiserad som foto { $problem-other }
        [check-sidecar-cataloged-failed] Kunde inte kontrollera om sidovagn { $problem-path } är katalogiserad: { $technical-details }
        [check-sidecar-ownership-failed] Kunde inte kontrollera sidovagnsägarskap för { $problem-path }: { $technical-details }
        [sidecar-shared] Sidovagn { $problem-path } används också av { $problem-other }; välj varje foto som delar den
        [file-shared] { $problem-path } används också av { $problem-other } (katalog-ID { $problem-catalog-id }). Välj varje virtuell kopia och referens innan du flyttar den till papperskorgen
        [not-regular-file] { $problem-path } är inte en vanlig fil
        [file-missing] { $problem-path } saknas
        [file-inaccessible] { $problem-path } kan inte nås: { $technical-details }
        [check-shared-failed] Kunde inte kontrollera om { $problem-path } är delad: { $technical-details }
        [duplicate-path-in-plan] { $problem-path } har mer än en sökväg i borttagningsplanen; ingen fil flyttades för de berörda enheterna
        [same-file-check-failed] Kunde inte kontrollera om { $problem-path } och { $problem-other } är samma fil: { $technical-details }; ingen fil flyttades för de berörda enheterna
       *[raw] { $technical-details }
    }
}
library-trash-report-title = ⚠ Papperskorgsåtgärden kräver uppmärksamhet
library-trash-report-text = Misslyckade foton stannar i biblioteket. Redan flyttade filer ligger i operativsystemets papperskorg och kan inte rullas tillbaka av Lumenark
library-trash-failure = { $path }{ "\u000A" }Tekniska detaljer: { $problem-kind ->
    [refresh-failed] Filer flyttades, men uppdateringen av biblioteket misslyckades: { $technical-details }
    [recheck-photo-failed] Kunde inte kontrollera fotot igen före bearbetning: { $technical-details }
    [changed-before-processing] Katalogen eller filerna ändrades före bearbetning. Dess poster behölls; försök papperskorgsåtgärden igen
    [catalog-changed-during-move] Katalogen ändrades medan filer flyttades. Dess poster behölls; inga fler filer flyttades
    [recheck-catalog-failed] Kunde inte kontrollera katalogen igen medan filer flyttades: { $technical-details }. Dess poster behölls; inga fler filer flyttades
    [move-failed] Kunde inte flytta { $problem-path } till papperskorgen: { $technical-details }
    [catalog-changed-retry] Katalogen ändrades medan filer flyttades. Dess poster behölls; försök papperskorgsåtgärden igen
    [catalog-remove-failed] Filer flyttades till papperskorgen, men borttagningen av katalogposterna misslyckades: { $technical-details }
    [same-file-as-companion] Originalet och dess följeslagare är samma fil
    [compare-companion-failed] Kunde inte jämföra originalet och dess följeslagare: { $technical-details }
    [inspect-sidecars-failed] Kunde inte inspektera sidovagnar för { $problem-path }: { $technical-details }
    [sidecar-cataloged-as-photo] Sidovagn { $problem-path } är också katalogiserad som foto { $problem-other }
    [check-sidecar-cataloged-failed] Kunde inte kontrollera om sidovagn { $problem-path } är katalogiserad: { $technical-details }
    [check-sidecar-ownership-failed] Kunde inte kontrollera sidovagnsägarskap för { $problem-path }: { $technical-details }
    [sidecar-shared] Sidovagn { $problem-path } används också av { $problem-other }; välj varje foto som delar den
    [file-shared] { $problem-path } används också av { $problem-other } (katalog-ID { $problem-catalog-id }). Välj varje virtuell kopia och referens innan du flyttar den till papperskorgen
    [not-regular-file] { $problem-path } är inte en vanlig fil
    [file-missing] { $problem-path } saknas
    [file-inaccessible] { $problem-path } kan inte nås: { $technical-details }
    [check-shared-failed] Kunde inte kontrollera om { $problem-path } är delad: { $technical-details }
    [duplicate-path-in-plan] { $problem-path } har mer än en sökväg i borttagningsplanen; ingen fil flyttades för de berörda enheterna
    [same-file-check-failed] Kunde inte kontrollera om { $problem-path } och { $problem-other } är samma fil: { $technical-details }; ingen fil flyttades för de berörda enheterna
   *[raw] { $technical-details }
}{ $moved-kind ->
    [zero] { "" }
   *[nonzero] { "\u000A" }Redan flyttade till papperskorgen:{ $moved }
}
library-trash-see-report = Se rapporten
# problem-kind is a stable TrashProblem key; problem-path, problem-other, and
# problem-catalog-id are raw payloads; technical-details is the raw OS or
# service diagnostic. The "Technical details: " prefix matches the previous
# TechnicalDetails wrapper used at the refresh-error display site.
trash-problem-text = Tekniska detaljer: { $problem-kind ->
    [refresh-failed] Filer flyttades, men uppdateringen av biblioteket misslyckades: { $technical-details }
    [recheck-photo-failed] Kunde inte kontrollera fotot igen före bearbetning: { $technical-details }
    [changed-before-processing] Katalogen eller filerna ändrades före bearbetning. Dess poster behölls; försök papperskorgsåtgärden igen
    [catalog-changed-during-move] Katalogen ändrades medan filer flyttades. Dess poster behölls; inga fler filer flyttades
    [recheck-catalog-failed] Kunde inte kontrollera katalogen igen medan filer flyttades: { $technical-details }. Dess poster behölls; inga fler filer flyttades
    [move-failed] Kunde inte flytta { $problem-path } till papperskorgen: { $technical-details }
    [catalog-changed-retry] Katalogen ändrades medan filer flyttades. Dess poster behölls; försök papperskorgsåtgärden igen
    [catalog-remove-failed] Filer flyttades till papperskorgen, men borttagningen av katalogposterna misslyckades: { $technical-details }
    [same-file-as-companion] Originalet och dess följeslagare är samma fil
    [compare-companion-failed] Kunde inte jämföra originalet och dess följeslagare: { $technical-details }
    [inspect-sidecars-failed] Kunde inte inspektera sidovagnar för { $problem-path }: { $technical-details }
    [sidecar-cataloged-as-photo] Sidovagn { $problem-path } är också katalogiserad som foto { $problem-other }
    [check-sidecar-cataloged-failed] Kunde inte kontrollera om sidovagn { $problem-path } är katalogiserad: { $technical-details }
    [check-sidecar-ownership-failed] Kunde inte kontrollera sidovagnsägarskap för { $problem-path }: { $technical-details }
    [sidecar-shared] Sidovagn { $problem-path } används också av { $problem-other }; välj varje foto som delar den
    [file-shared] { $problem-path } används också av { $problem-other } (katalog-ID { $problem-catalog-id }). Välj varje virtuell kopia och referens innan du flyttar den till papperskorgen
    [not-regular-file] { $problem-path } är inte en vanlig fil
    [file-missing] { $problem-path } saknas
    [file-inaccessible] { $problem-path } kan inte nås: { $technical-details }
    [check-shared-failed] Kunde inte kontrollera om { $problem-path } är delad: { $technical-details }
    [duplicate-path-in-plan] { $problem-path } har mer än en sökväg i borttagningsplanen; ingen fil flyttades för de berörda enheterna
    [same-file-check-failed] Kunde inte kontrollera om { $problem-path } och { $problem-other } är samma fil: { $technical-details }; ingen fil flyttades för de berörda enheterna
   *[raw] { $technical-details }
}

# Library sidecar writing and re-import. Paths, property names, values, and
# reasons are raw. The *-kind arguments are "zero" or "nonzero".
library-save-sidecars = Spara redigeringar och metadata till sidovagn
library-save-sidecars-hint = Skapar eller uppdaterar en XMP-fil bredvid varje foto. Andra program kan läsa betyg, nyckelord, titlar och mer från den. Redigeringar ingår, men bara Lumenark förstår dem
library-reimport-sidecars = Importera om metadata från sidovagn…
library-error-find-sidecar-changes = Det gick inte att hitta ändringar för sidovagnar: { $technical-details }
library-error-write-sidecars = Det gick inte att skriva sidovagnar: { $technical-details }
library-status-sidecars-not-written = { $count ->
    [one] { $count } sidovagn inte skriven, se inställningarna
   *[other] { $count } sidovagnar inte skrivna, se inställningarna
}{ $details-kind ->
    [zero] { "" }
   *[nonzero] { ": " }{ $technical-details }
}
library-status-sidecars-unread = { $count ->
    [one] { $count } sidovagn med annan metadata inte överskriven, se inställningarna
   *[other] { $count } sidovagnar med annan metadata inte överskrivna, se inställningarna
}
library-error-sidecars-save-edits = Sidovagnar inte sparade, eftersom sparandet av redigeringarna misslyckades: { $technical-details }
library-status-saving-sidecars = Sparar sidovagnar…
library-error-save-sidecars = Det gick inte att spara sidovagnar: { $technical-details }
library-status-sidecars-saved = Sidovagnar: { $saved } sparade{ $empty-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $empty } utan något att spara
}{ $copies-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $copies } inte sparade, eftersom virtuella kopior inte har någon sidovagn
}{ $unread-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $unread } med annan metadata inte överskriven
}{ $failed-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $failed } misslyckades
}{ $details-kind ->
    [zero] { "" }
   *[nonzero] { ": " }{ $technical-details }
}
library-overwrite-question = Skriv över sidovagnarna för { $count ->
    [one] { $count } foto
   *[other] { $count } foton
}?
library-overwrite-text = Dessa filer innehåller betyg, nyckelord, titlar eller redigeringar som inte finns i biblioteket. Dessa standardvärden kan gå förlorade om du skriver över filerna. För att behålla dem, avbryt och importera om metadata först. Redigeringar från andra program stannar i filerna. Okända eller nyare kommentarer blockerar fortfarande överskrivning; importera om dem uttryckligen så att trådarna kan slås samman.
action-overwrite = Skriv över
library-error-overwrite-sidecars = Det gick inte att skriva över sidovagnarna: { $technical-details }
library-overwrite-sidecars-question = Skriva över sidovagnarna?
library-overwrite-sidecars-text = Betyg, nyckelord, titlar och andra standardvärden som bara finns i dessa filer kan gå förlorade. Redigeringar från andra program stannar i filerna. Okända eller nyare kommentarer blockerar fortfarande överskrivning och kräver en uttrycklig ominportering så att trådarna kan slås samman.
library-reimport-question = Importera om metadata från sidovagnar?
library-reimport-text = Standardmetadata i biblioteket, som betyg och nyckelord, ersätts med dem i XMP-sidovagnarna. Detta kan inte ångras. Redigeringar ersätts bara om Lumenark skrev dem och stannar i historiken. Kommentarer slås samman efter stabilt ID och revision i stället för att ersättas; oläsbara kommentarkuvert rapporteras och importeras inte delvis.
action-reimport = Importera om
library-reimport-preview-question = Importera om { $count ->
    [one] { $count } foto
   *[other] { $count } foton
}?
library-reimport-preview-text = Standard- och anpassad metadata ersätts av den här ominporteringen. Kommentarer slås samman efter stabilt ID och revision, så poster som är unika för endera sidan överlever; ett oläsbart kuvert rapporteras utan att delvis importera dess poster. Granska de utländska framkallningsmappningarna och alla kompatibilitetsproblem. Bekräftade utländska mappningar ändrar bara sina motsvarande globala kontroller; orelaterade framkallningsredigeringar och utländsk XMP bevaras.
library-error-preview-reimport = Det gick inte att förhandsvisa ominportering: { $technical-details }
library-error-reimport = Det gick inte att importera om metadata: { $technical-details }
library-status-reimport = Metadata: { $replaced } ominporterade{ $without-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $without } utan sidovagn
}{ $orphaned-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $orphaned } utan redigeringar, som tillhör en borttagen kopia
}{ $developed-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $developed } utländska framkallningsmappningar
}{ $comments-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $comments } med kommentarer inte importerade
}{ $failed-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $failed } misslyckades
}{ $details-kind ->
    [zero] { "" }
   *[nonzero] { ": " }{ $technical-details }
}
library-sidecar-native-graph = Den inhemska Lumenark-grafen har företräde framför utländska inställningar.
library-sidecar-custom-metadata = Anpassad metadata
library-sidecar-custom-metadata-issue = { $field }: { $kind ->
    [invalid-envelope] Ogiltigt kuvert för anpassad metadata
    [unsupported-version] Version av anpassad metadata som inte stöds
    [invalid-definition] Ogiltig definition av anpassat fält
    [unsupported-definition] Definition av anpassat fält som inte stöds
    [definition-conflict] Motstridig definition av anpassat fält
    [duplicate-field] Duplicerat anpassat fält
   *[invalid-value] Ogiltigt värde för anpassat fält
}
library-sidecar-comments-not-imported = Kommentarer inte importerade: { $reason }
library-sidecar-assumed-process = antagen Process 2012
library-sidecar-unknown-process = okänd
library-sidecar-mapping-summary = { $source } — mappning v{ $mapping-version }, process { $process }. Parametermappningar är ingen garanti för pixelidentitet.
library-sidecar-not-read = Sidovagnar inte lästa
library-sidecar-settings-text = Skriv XMP-sidovagnar bredvid fotona
library-sidecar-settings-hint = Andra program kan läsa betyg, nyckelord, titlar och mer från dem. Redigeringar ingår, men bara Lumenark förstår dem. Detta skapar också filer för foton som redan finns i biblioteket.
library-sidecar-naming = Namn på nya filer
library-sidecar-naming-with-extension = foto.cr3.xmp (darktable, digiKam)
library-sidecar-naming-without-extension = foto.xmp (Lightroom, Capture One)
library-sidecar-writing = Skriver sidovagnar…
library-sidecar-missing-photos = { $count ->
    [one] { $count } foto hittades inte. Anslut dess enhet för att skriva sidovagnarna.
   *[other] { $count } foton hittades inte. Anslut deras enhet för att skriva sidovagnarna.
}
library-sidecar-not-written = Inte skriven
library-sidecar-unread-title = Innehåller metadata som inte finns i biblioteket
library-sidecar-unread-hint = För att behålla den, välj fotona i biblioteket och importera om deras metadata.
action-try-again = Försök igen
library-sidecar-overwrite = Skriv över…

# Library gallery feedback. Author and gallery names are user content.
library-feedback-new = Ny feedback från gallerier: { $count ->
    [one] { $count } foto
   *[other] { $count } foton
}
library-error-feedback-ask = Det gick inte att fråga efter feedback från gallerier: { $technical-details }
library-error-feedback-store = Det gick inte att lagra en ändring: { $technical-details }
library-status-feedback-hidden = Besökare ser den inte längre
library-status-feedback-shown = Besökare ser den igen
library-error-feedback-change-visible = Det gick inte att ändra vad besökare ser: { $technical-details }
library-error-feedback-change-visible-not-found = Det gick inte att ändra vad besökare ser: Hubben kunde inte göra detta: Hubben känner inte till den
library-status-feedback-one-new = En ny kommentar eller ett nytt betyg i dina gallerier
library-status-feedback-new = { $count } nya kommentarer eller betyg i dina gallerier
library-error-feedback-store-gallery = Det gick inte att lagra feedbacken för ett galleri: { $technical-details }
library-error-feedback-read = Det gick inte att läsa feedback från gallerier: { $technical-details }
library-error-feedback-store-seen = Det gick inte att lagra vad du har sett: { $technical-details }
library-status-feedback-busy = Lumenark frågar Hubben. Försök igen om en stund
library-status-feedback-connect-hub = Anslut till Hubben först, i Inställningar på sidan Samarbete
library-feedback-from-galleries = Från gallerier
library-feedback-average = ★ { $average } från { $count } besökare
action-use = Använd
library-feedback-use-hint = Ge fotot samma själv
library-feedback-used-hint = Fotot har samma från dig
library-feedback-visitor = Besökare
library-feedback-author-hint = ”{ $author }”, en besökare i galleriet ”{ $gallery }”, { $time }
library-feedback-new-badge = Ny
library-feedback-gallery = Galleri ”{ $gallery }”
library-feedback-hidden = Dold
action-show-again = Visa igen
library-feedback-show-again-hint = Alla besökare i galleriet ser den igen
action-hide = Dölj
library-feedback-hide-hint = Ingen besökare i galleriet ser den längre

# Library shared projects. Project, member, and author names are user content;
# { $problem } and { $reason } are raw service diagnostics. { $rights } is a
# stable app-side key; the *-kind arguments are stable app-side keys.
library-status-shared-no-access = Du har inte längre åtkomst till ”{ $name }”. Den stannar på den här datorn tills du tar bort den
library-status-received-changes = Tog emot ändringar av { $count ->
    [one] { $count } foto
   *[other] { $count } foton
} i ”{ $name }”
library-status-removed-for-everyone = Någon tog bort { $count ->
    [one] { $count } foto
   *[other] { $count } foton
} för alla. Filerna ligger i papperskorgen
library-error-read-shared-projects = Det gick inte att läsa de delade projekten: { $technical-details }
library-error-shared-not-synced = Delade projekt synkroniseras inte: { $technical-details }
library-shared-removed-by = { $by } tog bort det här fotot från det delade projektet
library-shared-removed-note = Det finns fortfarande på den här datorn. Vad du gör med det skickas inte till andra.
library-shared-removed-hint = Dess delade redigeringar, betyg och beskrivningar återställdes
library-shared-bring-back = Ta tillbaka redigeringar
library-shared-remove-here = Ta bort här också…
library-shared-newer-edits = Någon redigerade det här fotot med en nyare version av Lumenark. Uppdatera Lumenark för att se det. Tills dess stannar dina redigeringar på den här datorn.
library-error-bring-edits-back = Det gick inte att ta tillbaka redigeringarna: { $technical-details }
library-status-edits-back = Redigeringarna är tillbaka. Du kan ångra dem i historiken
library-shared-limits-view = Du kan bara visa det här fotot från ett delat projekt. För att redigera det, skapa en virtuell kopia som andra inte ser, eller be projektets ägare om behörighet.
library-shared-limits-comment = Du kan kommentera det här fotot från ett delat projekt och betygsätta det. För att redigera det, skapa en virtuell kopia som andra inte ser, eller be projektets ägare om behörighet.
library-note-for-others-delete =  Andra med det delade projektet informeras, och filerna de tog emot går till deras papperskorg.
library-note-for-others-keep =  Andra med ett delat projekt informeras, och deras filer stannar också.
library-error-retry-sync = Det gick inte att försöka igen: { $technical-details }
library-sign-synced = Delad, synkroniserad
library-sign-busy = Delad, synkroniserar
library-sign-off = Delad, offline
library-sign-attention = Delad, kräver uppmärksamhet
library-sign-ended = Du har inte längre åtkomst till det här projektet. Det stannar på den här datorn tills du tar bort det
library-sign-conflict-one = Du och någon annan ändrade samma värde. Klicka för att bestämma
library-sign-conflicts = Du och andra ändrade samma { $count } värden. Klicka för att bestämma
library-sign-refused = { $count ->
    [one] Hubben accepterade inte en ändring
   *[other] Hubben accepterade inte { $count } ändringar
}
library-sign-too-new = Någon redigerade foton med en nyare version av Lumenark. Uppdatera den för att se dem
library-sign-hub-off = Lumenark Hub är av, eller så finns det här projektet på en annan{ $waiting-kind ->
    [zero] { "" }
    [one] { ". Ett foto eller en mapp väntar på att skickas" }
   *[many] { ". " }{ $waiting } foton eller mappar väntar på att skickas
}
library-sign-problem = { $problem }{ $waiting-kind ->
    [zero] { "" }
    [one] { ". Ett foto eller en mapp väntar på att skickas" }
   *[many] { ". " }{ $waiting } foton eller mappar väntar på att skickas
}
library-sign-waiting-files = Delad. Väntar på filerna för { $count ->
    [one] { $count } foto
   *[other] { $count } foton
} från en annan dator
library-sign-synced-time = Delad. Allt är synkroniserat{ $time-kind ->
    [zero] { "" }
   *[nonzero] { ", senast " }{ $time }
}
library-sign-syncing = Delad. Synkroniserar{ $waiting-kind ->
    [zero] { "" }
    [one] { ". Ett foto eller en mapp väntar på att skickas" }
   *[many] { ". " }{ $waiting } foton eller mappar väntar på att skickas
}

# Library awaited-photo previews.
library-awaited-video-short = Inte på den här datorn
library-awaited-video-long = Den här videon finns på en annan dator. Endast förhandsvisningar av foton delas i det här projektet
library-awaited-no-file-short = Filen finns inte här ännu
library-awaited-no-file-long = Filen finns på en annan dator. Den kommer när Lumenark är öppet där
library-awaited-outdated-short = Väntar på en ny förhandsvisning
library-awaited-outdated-long = Någon redigerade det här fotot efter att förhandsvisningen gjordes. En ny kommer när Lumenark är öppet på en dator med originalet
library-awaited-preview-short = Förhandsvisning
library-awaited-preview-original-long = Originalet är på väg. Du kan redigera fotot när det är här
library-awaited-preview-only-long = Endast förhandsvisningar delas i det här projektet. Du kan betygsätta och beskriva fotot, men inte redigera det

# Library shared-projects window. { $rights } and { $field } are stable
# app-side keys.
library-rights-name = { $rights ->
    [owner] Din
    [edit] Du kan redigera
    [comment-and-rate] Du kan kommentera och betygsätta
   *[view] Du kan visa
}
library-connect-hub = Anslut till Hubben först, i Inställningar på sidan Samarbete
library-connect-hub-page = Anslut till Hubben först, i Inställningar på sidan Samarbete.
library-shared-projects-title = Delade projekt
library-shared-on-this-computer = På den här datorn
library-shared-none-can-share = Inga. För att dela ett projekt, välj ”Dela…” i dess meny.
library-shared-none-cannot-share = Inga. För att delta i ett projekt, ange koden för en inbjudan.
library-waiting-for-hub = Väntar på Hubben…
library-shared-too-large = { $count ->
    [one] { $count } foto
   *[other] { $count } foton
} kan inte skickas, eftersom Hubben inte tar emot filer av den här storleken
library-shared-show-photos = Visa foton
library-shared-decide = Bestäm…
library-shared-delete-received = Ta bort mottagna filer…
library-shared-keep-normal = Behåll som ett vanligt projekt…
library-shared-keep-only-here = Behåll bara här
library-shared-keep-only-here-hint = Skicka inte ändringarna som Hubben inte accepterade. Andra ser dem inte
library-shared-only-in-hub = Endast i Hubben
library-shared-none-other = Inga. Projekt som du delar eller går med i på en annan dator visas här.
library-shared-add-to-computer = Lägg till på den här datorn
library-shared-join-with-code = Gå med med en kod
library-shared-code-hint = Kod för en inbjudan
library-shared-join = Gå med
library-share-question = Dela ”{ $name }”?
library-share-question-text = { $count ->
    [one] { $count } foto
   *[other] { $count } foton
} med sina redigeringar, betyg, nyckelord, beskrivningar, platser och kommentarer skickas till { $server }, och senare ändringar också. Den som driver den här Hubben kan se dem.
library-share-send-originals = Skicka originalfiler
library-share-originals-hint = Andra kan redigera fotona och se alla redigeringar direkt.
library-share-previews-hint = Andra får bara mindre bilder som de kan betygsätta och beskriva.
library-share-files-hint = Filer skickas medan Lumenark är öppet på den här datorn.
action-share = Dela
library-stop-sharing-question = Sluta dela?
library-stop-sharing-text = Det blir ett vanligt projekt på den här datorn, med alla foton och redigeringar. Ändringar som inte skickats ännu stannar bara här.{ $without-kind ->
    [zero] { "" }
   *[nonzero] { "\u000A\u000A" }Originalen för { $without ->
        [one] { $without } foto
       *[other] { $without } foton
    } finns inte på den här datorn. De kommer inte längre, och det finns ingen förhandsvisning av dem efter detta.
}
library-stop-sharing-accept = Sluta dela
library-stop-for-everybody = För alla
library-stop-for-everybody-hint = Andra behåller vad de har, men får inga fler ändringar.
library-leave-question = Lämna projektet?
library-leave-text = Du får inga fler ändringar, på ingen av dina datorer. Ägaren kan bjuda in dig igen. Dina ändringar som inte skickats ännu stannar bara här.
action-leave = Lämna
library-leave-delete-received = Ta bort det jag tog emot
library-leave-delete-hint = Andras filer går till papperskorgen, och deras foton och dina redigeringar av dem tas bort från biblioteket. Du kan inte ångra det i Lumenark. Foton som du lade till stannar.
library-leave-keep-hint = Det blir ett vanligt projekt på den här datorn, med alla foton och redigeringar.
library-delete-received-question = Ta bort mottagna filer?
library-delete-received-text = Filerna för { $count ->
    [one] { $count } foto
   *[other] { $count } foton
} från andra går till papperskorgen. Fotona och dina redigeringar av dem tas bort från biblioteket. Du kan inte ångra det i Lumenark. Foton som du lade till stannar.
library-keep-normal-question = Behålla det som ett vanligt projekt?
library-keep-normal-text = Alla foton och redigeringar stannar. Det är inte längre anslutet till det delade projektet.
action-keep = Behåll
library-status-project-shared = ”{ $name }” är delat
library-error-share-project = Det gick inte att dela projektet: { $technical-details }
library-status-project-not-shared = Projektet delas inte längre på den här datorn
library-error-stop-sharing = Det gick inte att sluta dela: { $technical-details }
library-status-project-already-here = Det här projektet finns redan på den här datorn
library-status-receiving-project = Tar emot ”{ $name }”
library-error-add-project = Det gick inte att lägga till projektet: { $technical-details }
library-error-leave-project = Det gick inte att lämna projektet: { $technical-details }
library-status-moving-received-files = Flyttar mottagna filer till papperskorgen…
library-error-delete-received-files = Det gick inte att ta bort de mottagna filerna: { $technical-details }
library-status-removed-others = Tog bort { $count ->
    [one] { $count } foto
   *[other] { $count } foton
} från andra från den här datorn
library-status-changes-stay-here = Dessa ändringar stannar bara på den här datorn
library-error-keep-changes = Det gick inte att behålla ändringarna: { $technical-details }
library-error-store-project-settings = Det gick inte att lagra projektets inställningar: { $technical-details }
library-member-rights = { $rights ->
    [view] Visa
    [comment-and-rate] Kommentera och betygsätta
    [edit] Redigera
   *[owner] Ägare
}
library-member-rights-hint = { $rights ->
    [view] De ser fotona med alla redigeringar och får filerna.
    [comment-and-rate] De kan också skriva kommentarer, ge stjärnor och sätta färgetiketter.
   *[edit] De kan ändra allt och också lägga till och ta bort foton.
}
library-members-owner-only = Endast projektets ägare kan bjuda in och ta bort personer.
library-members-delete-files = Ta bort filer för alla
library-members-delete-files-hint = Om någon tar bort ett foto från projektet går filen som andra tog emot till deras papperskorg. Filer som de själva lade till stannar alltid, liksom foton med ändringar som inte skickats ännu. Utan detta tas mottagna filer aldrig bort.
library-members-header = Medlemmar
action-refresh = Uppdatera
library-members-nobody = Ingen annan har åtkomst.
library-members-since = sedan { $date }
library-members-remove = Ta bort…
library-members-invite = Bjud in någon
library-members-no-permissions = Den här versionen av Hubben har inga behörigheter, så alla du bjuder in kan ändra allt. Uppdatera Hubben för att välja vad de får göra.
library-members-they-can = De kan
library-members-create-code = Skapa en kod
library-members-invitation-text = För en person, med behörigheten ”{ $rights }”. Den fungerar i { $minutes } minuter till.
library-members-invitation-hint = De behöver också Hubbens adress. De anger båda i Inställningar, på sidan Samarbete, eller bara koden i ”Delade projekt” om de redan använder den här Hubben.
library-members-title = Personer i ”{ $name }”
library-members-remove-question = Ta bort { $name } från projektet?
library-members-remove-text = De får inga fler ändringar, på ingen av sina datorer. Filerna och redigeringarna de redan tog emot stannar hos dem, och ingen kan ta tillbaka dem.
library-conflict-field = { $field ->
    [edits] Redigeringar
    [rating] Betyg
    [color] Färgetikett
    [flag] Flagga
    [title] Titel
    [caption] Bildtext
    [creator] Skapare
    [copyright] Upphovsrätt
    [location] Plats
    [capture-time] Fotograferingstid
    [custom] Anpassat fält
    [name] Namn
   *[value] Värde
}
library-conflict-value-none = Inget
library-conflict-value-rating = { $value } av 5 stjärnor
library-conflict-value-rejected = Ratad
library-conflict-value-picked = Vald
library-conflict-value-removed = Borttagen
library-conflicts-title = Ändrad av dig och andra
library-conflicts-text = Du och någon annan ändrade dessa värden samtidigt. Dina foton behåller dina värden tills du bestämmer dig, och andra behåller sina.
library-conflicts-keep-mine = Behåll alla mina…
library-conflicts-use-theirs = Använd alla deras…
library-conflicts-field-of = { $field } för { $name }
library-conflicts-you = Du
library-conflicts-keep-mine-button = Behåll mina
library-conflicts-use-theirs-button = Använd deras
library-conflicts-use-all-question = Använda { $count } värden från andra?
library-conflicts-keep-all-question = Behålla { $count } av dina värden?
library-conflicts-use-all-text = Dina ersätts. Dina redigeringar stannar i fotonas historik, men dina betyg, etiketter och beskrivningar kan inte tas tillbaka.
library-conflicts-keep-all-text = De ersätter andras på alla datorer. Redigeringar stannar i fotonas historik.
library-conflicts-use-for-all = Använd för alla
library-error-read-conflicts = Det gick inte att läsa vad du måste bestämma om: { $technical-details }
library-error-store-decision = Det gick inte att lagra ditt beslut: { $technical-details }

# Import progress, reports, views, and history merged from the parent branch.
import-summary = { $state ->
    [pending] Import inte startad
    [running] Import körs
    [interrupted] Import avbruten
    [failed] Import misslyckades
    [cancelled] Import stoppad
   *[completed] Import klar
}: { $added } tillagda{ $combined-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $combined } JPEG kombinerade med RAW
}{ $duplicates-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $duplicates } redan i biblioteket
}{ $found-again-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $found-again } hittade igen
}{ $replaced-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $replaced } ersatta
}{ $with-sidecar-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $with-sidecar } med en XMP-sidovagn
}{ $unsupported-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $unsupported } i andra format överhoppade
}{ $failed-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $failed } misslyckades
}{ $not-removed-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $not-removed } inte borttagna från källan
}{ $developed-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $developed } med utländska framkallningsmappningar
}{ $left-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $left } kvar
}

import-report-title = Importrapport

import-report-not-imported = Inte importerade

import-report-not-removed = Importerade, men fortfarande på kameran eller kortet

import-report-failed-sidecars = Importerade utan sin XMP-sidovagn

import-report-comment-issues = Importerade utan kommentarer (standardmetadata behölls)

import-report-foreign-edits-title = Redigeringar från andra program hittades

import-report-foreign-edits-description = Globala fält som stöds importeras när det är möjligt. Utländsk XMP stannar i filerna.

import-report-foreign-edit-count = { $name }: { $count ->
    [one] { $count } foto
   *[other] { $count } foton
}

import-report-develop-title = Utländsk framkallningskompatibilitet

import-report-develop-summary = { $image } — { $source } (mappning v{ $mapping-version }, process { $process-kind ->
    [version] { $process }
    [assumed-2012] antagen Process 2012
   *[unknown] okänd
})

import-report-develop-counts = { $mapped } mappade, { $changed } ändrade; { $applied ->
    [applied] tillämpade
   *[not-applied] inte tillämpade
}

status-importing-photos = Importerar foton…

status-import-stopping = Stoppar…

import-action-stop = Stoppa import
import-stop-question = Stoppa den här importen?
import-stop-text = { $done } av { $total } filer är klara. Foton som redan importerats stannar i biblioteket, och du kan fortsätta med de andra senare. Importen fortsätter tills du bestämmer dig.
import-stop-decline = Fortsätt importera

import-progress = { $done } av { $total }

import-job-problem = { $state ->
    [pending] Import inte startad
    [running] Import körs
    [interrupted] Import avbruten
    [failed] Import misslyckades
    [cancelled] Import stoppad
   *[completed] Import klar
}: { $technical-details }

error-import-not-finished = Importen är inte klar: { $technical-details }

error-import-history-read = Det gick inte att läsa de senaste importerna: { $technical-details }

error-import-history = Det gick inte att uppdatera importhistoriken: { $technical-details }

import-interrupted = En import avbröts

import-left-to-import = { $count ->
    [one] { $count } foto kvar att importera
   *[other] { $count } foton kvar att importera
}

import-action-show = Visa

import-action-continue = Fortsätt

import-action-continue-import = Fortsätt import

import-continue-hint = Importera resten med samma val

import-interrupted-count = { $count ->
    [one] { $count } import avbröts
   *[other] { $count } importer avbröts
}

import-history-title = Importhistorik

import-history-preserved = Foton stannar i biblioteket om du tar bort en import från den här listan.

import-history-empty = Inga importer ännu

import-history-running = Importerar nu. Statusfältet visar förloppet

import-history-unreadable = Dessa kan inte läsas

import-action-retry-failed = Försök med misslyckade filer igen

import-retry-hint = Importera de misslyckade filerna igen, till exempel efter att du gjort plats på disken

import-action-show-report = Visa rapport

import-report-hint = Lista filerna med problem

import-action-remove = Ta bort

import-remove-hint = Glöm den här importen. Foton stannar i biblioteket

import-wait-finished = Vänta tills den aktuella importen är klar

import-dropped-files = { $count ->
    [one] 1 släppt fil
   *[other] { $count } släppta filer
}

import-drop-mixed = Släpp antingen filer eller en enda mapp för att importera dem

import-none = Inga

import-button = Importera { $files-kind ->
    [photos] { $photos ->
    [one] { $photos } foto
   *[other] { $photos } foton
}
    [videos] { $videos ->
    [one] { $videos } video
   *[other] { $videos } videor
}
   *[both] { $photos ->
    [one] { $photos } foto
   *[other] { $photos } foton
} och { $videos ->
    [one] { $videos } video
   *[other] { $videos } videor
}
}{ $skipped-kind ->
    [zero] { "" }
   *[nonzero] { ", " }hoppa över { $skipped }
}

import-folder-in-library = Mapp i biblioteket

import-create-folder-inside = Skapa en ny mapp i den

import-create-folder = Skapa en ny mapp

import-folder-name-hint = Mappens namn

import-missing-select-photos = Välj fotona att importera först

import-missing-destination = Välj mappen för fotona först

import-missing-folder-name = Ange ett namn för den nya mappen först

import-from = Från

import-folder-with-photos = Mapp med foton

import-memory-card = Minneskort: { $name }

import-camera = Kamera: { $name }

import-looking-for-devices = Letar efter kameror och minneskort…

import-no-devices = Ingen kamera eller minneskort är anslutet.

import-search-again = Sök igen

import-include-subfolders = Inkludera undermappar

import-create-source-folders = Skapa källans mappar

import-only-new-photos = Endast nya foton

import-only-show-new-photos = Visa endast nya foton

import-all-formats = Alla format

import-select-all = Markera alla

import-select-none = Avmarkera alla

import-photo-size-hint = Fotonas storlek

import-compare-library = Jämför { $count ->
    [one] { $count } foto
   *[other] { $count } foton
} med biblioteket…

import-compare-library-hint = Biblioteket kan redan ha dessa foton. Välj om du vill hoppa över dem, ersätta fotot i biblioteket eller behålla båda

import-filter-shown = { $shown } av { $all } visas, { $selected } valda

import-comparing-library = Jämför med biblioteket: { $checked } av { $all }

import-looking-similar = Letar efter liknande foton: { $count } kvar

import-library-not-compared = { $count ->
    [one] { $count } foto
   *[other] { $count } foton
} i biblioteket inte jämförda ännu

import-unsupported-count = I andra format: { $count }

import-exports-left-out = Mappar med exporter, visas inte: { $count }

import-exports-left-out-hint = Exporter från projekt är inte foton att importera. Välj en sådan mapp själv för att importera dem.

import-unreadable-folders = Mappar som inte kunde läsas: { $count }

import-not-read = Inte läst

import-looking-for-photos = Letar efter foton…

import-choose-source = Välj en kamera eller en mapp med foton.

import-no-photos = Det finns inga foton här.

import-no-filter-match = Inget foto matchar filtret.

import-compare-with-library = Jämför med biblioteket

import-compare-with-similar-new = Jämför med liknande nya foton

import-compare-with-similar-new-ellipsis = Jämför med liknande nya foton…

import-compare-with-library-ellipsis = Jämför med biblioteket…

import-choose = Välj…

import-combine-raw-jpeg = Kombinera RAW och JPEG

import-combine-raw-jpeg-hint = En RAW- och en JPEG- eller HEIC-fil med samma namn i samma mapp blir ett foto. Lumenark redigerar RAW-filen och behåller den andra med den

import-include-videos = Inkludera videor

import-include-videos-hint = Videor får betyg, nyckelord och mappar som foton. De öppnas i systemets standardspelare

import-look-for-similar = Leta efter liknande foton

import-look-for-similar-hint = Jämför hur nya foton ser ut med dem i biblioteket, till exempel för att hitta mindre kopior. Detta läser varje foto fullständigt, så det tar längre tid. Liknande foton importeras om du inte bestämmer annat

import-similar-library-hint = Liknande foton hittas bara om biblioteket jämfördes innan. Använd ”Hitta liknande foton…” i Biblioteket för det

import-similar-disabled-camera = Inte för kameror, eftersom deras förhandsvisningar är för små

import-leave-files = Lämna dem där de är

import-camera-copy-disabled-hint = Foton på en kamera eller ett minneskort måste kopieras, eftersom den inte alltid kommer att vara ansluten

import-copy-to-folder = Kopiera dem till en mapp

import-source-stays = Källan behålls som den är

import-move-to-folder = Flytta dem till en mapp

import-move-hint = Varje foto tas bort från källan efter kontroll av dess kopia

import-destination-folder = Mapp för fotona

import-by-date = Använd undermappar för år, månad och dag

import-back-to-library-hint = Tillbaka till biblioteket (Esc)

import-folder-missing = Den här mappen finns inte: { $path }

import-project-folder = I projektets mapp på disk

import-project-folder-hint = Föreslagen eftersom fotona är för det här projektet. Filer som redan finns i dess mapp stannar där de är. Ett annat val gäller bara den här gången.

import-new-photos = Nya foton

import-preset = Förinställning

import-edits = Redigeringar

import-keywords = Nyckelord

import-keywords-example-hint = Klient X, Platser/Italien

import-keywords-separator-hint = Avgränsade med kommatecken. Ett / placerar ett nyckelord i ett annat

import-metadata = Metadata

import-template-deleted = En mall som togs bort

import-custom-template-hint = Fyller i anpassade fält som fotona inte har något värde för

import-same-as-previous = Samma som föregående foto

import-previous-edits-hint = Dess justeringar, utan lager, reparationer och beskärningen

import-no-develop-presets = Spara förinställningar i Framkalla för att välja dem här

import-only-watched-folder = Endast för en bevakad mapp

import-delete = Ta bort

import-delete-preset-hint = Biblioteket ändras inte

import-save-ellipsis = Spara…

import-save-preset-hint = Spara valen nedan för att använda dem igen

import-preset-name-hint = Förinställningens namn

import-action-save = Spara

import-action-replace = Ersätt

import-save-presets-error = Det gick inte att spara förinställningar: { $technical-details }

import-edits-as-imported = Som den importeras

import-edits-from-library = Dem från fotot i biblioteket

import-choice-name = { $choice ->
    [skip] Hoppa över
    [replace] Ersätt
    [keep-both] Behåll båda
   *[undecided] Obestämd
}

import-choice-description = { $choice ->
    [skip] Behåll bara fotot i biblioteket
    [replace] Använd den nya filen, med redigeringarna och betyget från biblioteket
   *[keep-both] Importera den nya filen som ett annat foto
}

import-badge = { $kind ->
    [replaces] Ersätter
    [keep-both] Behåll båda
    [keep] Behåll
    [in-library] I biblioteket
    [same-shot] Samma tagning i biblioteket
    [similar-in-library] Liknande i biblioteket
    [similar-new] Liknande nytt foto
    [sharpest] Skarpare
    [stays] Stannar
   *[similar] Liknande
}

import-review-title = { $side ->
    [new-file] Ny fil
    [in-library] I biblioteket
    [stays] Stannar
   *[similar] Liknande
}

import-facts-label = { $field ->
    [name] Namn
    [pixels] Pixlar
    [file-size] Filstorlek
    [taken] Fotograferad
    [folder] Mapp
   *[edits] Redigeringar
}

import-edits-text = { $state ->
    [edited] Redigerad
   *[not-edited] Inte redigerad
}{ $rating-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $rating }
}{ $variant-kind ->
    [zero] { "" }
   *[nonzero] { ", " }virtuell kopia { $variant }
}

import-loading = Läser in…

import-only-small-preview = Endast den lilla förhandsvisningen, tills den importeras

import-all-photos = Alla foton

import-back-to-all-photos-hint = Tillbaka till alla foton (Esc)

import-previous-photo-hint = Föregående foto (vänster piltangent)

import-next-photo-hint = Nästa foto (höger piltangent)

import-review-similar-look = Ser likadan ut. Det kan vara en kopia eller ett annat foto av samma motiv

import-review-same-shot = Samma namn och tid, men en annan fil

import-review-camera-same = Samma namn, storlek och tid

import-review-identical = Filerna är identiska

import-copy-number = Kopia { $number }

import-choice-shortcut-hint = { $choice ->
    [skip] Tangent { $number }
    [replace] Den tidigare filen tas inte bort. Virtuella kopior använder den nya filen också. Tangent { $number }
   *[keep-both] Fotot i biblioteket ändras inte. Tangent { $number }
}

import-choice-disabled-hint = Biblioteket har den här filen som JPEG för ett RAW-foto, eller så är bara en av båda en RAW-fil. Samma redigeringar skulle inte passa

import-use-choice-for-all = Använd ”{ $choice ->
    [skip] Hoppa över
    [replace] Ersätt
   *[keep-both] Behåll båda
}” för alla { $count } { $kind ->
    [identical] identiska
   *[matching] matchande
} foton

import-duplicate-counts = { $skip-kind ->
    [zero] { "" }
   *[nonzero] Hoppa över: { $skip }
}{ $replace-kind ->
    [zero] { "" }
   *[nonzero] { $skip-kind ->
    [zero] { "" }
   *[nonzero] { " · " }
}Ersätt: { $replace }
}{ $keep-both-kind ->
    [zero] { "" }
   *[nonzero] { $skip-kind ->
    [zero] { $replace-kind ->
    [zero] { "" }
   *[nonzero] { " · " }
}
   *[nonzero] { " · " }
}Behåll båda: { $keep-both }
}

import-watch-folder-with-new-photos = Mapp med nya foton

import-watch-combine-hint = RAW- och JPEG-filen för en tagning blir ett foto

import-watch-show-each-large = Visa varje nytt foto stort

import-watch-description = Nya foton i den här mappen importeras direkt. Välj mappen där din kameras programvara sparar sina foton.

import-watch-folder-to-watch = Mapp att bevaka

import-watch-import-existing = Importera fotona som redan finns där

import-watch-missing-folder = Välj mappen att bevaka först

import-watch-title = Bevaka en mapp

import-watch-start = Börja bevaka

import-watching = Bevakar { $folder }

import-watching-without-exports = Bevakar { $folder }, utan projektens exporter

import-watch-session-ended = Sessionen har avslutats: { $count ->
    [one] { $count } foto
   *[other] { $count } foton
} tillagda

import-watch-stopped = Slutade bevaka mappen: { $count ->
    [one] { $count } foto
   *[other] { $count } foton
} tillagda

import-watch-internal-error = Slutade bevaka mappen: det uppstod ett internt fel

import-watch-new-photos = Nya foton: { $count ->
    [one] { $count } foto
   *[other] { $count } foton
}

import-watch-stop = Sluta bevaka

import-watch-show-new-photos = Visa nya foton

import-watch-show-new-photos-hint = Visa varje nytt foto stort medan Biblioteket är öppet

import-watch-not-imported = { $count } inte importerade

import-watch-retry-hint = Försökte igen automatiskt

import-watch-unavailable = Bevakad mapp inte tillgänglig

import-watch-session-count = { $name }: { $count } nya

import-watch-folder-count = Bevakar { $name }: { $count } nya

# Tethered sessions. Session names, camera models, firmware versions, setting
# values of the camera, and raw diagnostics are values and remain verbatim.
# Select keys are stable app values, not English text. The storage keys match
# the stable capturetarget values of the camera contract.
import-tether-folder-hint = Mapp för alla sessioner
import-tether-subfolders = { $subfolders ->
    [none] Inga undermappar
    [by-hour] En undermapp för varje timme
   *[by-shot-number] En undermapp för var 100:e tagning
}
import-tether-missing-library = Installera libgphoto2 först
import-tether-missing-session-name = Ange ett namn för sessionen först
import-tether-missing-folder = Välj var fotona ska sparas först
import-tether-install-macos = Installera det med Homebrew: brew install libgphoto2
import-tether-install-linux = Installera paketet libgphoto2 (Fedora) eller libgphoto2-6 (Debian och Ubuntu)
import-tether-library-missing = Att styra kameror behöver det fria biblioteket libgphoto2, som inte hittades.
import-tether-error-library-missing = libgphoto2 är inte installerat: { $technical-details }
import-tether-error-in-use = Ett annat program använder kameran. Stäng program som visar dess foton
import-tether-error-disconnected = Anslutningen till kameran förlorades
import-tether-error-busy = Kameran är upptagen
import-tether-error-not-supported = Kameran stöder inte detta
import-tether-check-again = Kontrollera igen
import-tether-watch-works = ”Bevaka en mapp…” fungerar utan det.
import-tether-description = Fotona från en session sparas i en egen mapp och importeras.
import-tether-session-label = Session
import-tether-session-name-hint = Sessionens namn
import-tether-save-folder-in = Spara dess mapp i
import-tether-session-exists = Den här sessionen finns redan och fortsätts.
import-tether-session-title = Tjudrad session
import-tether-start-session = Starta session
import-tether-next-photos-title = Nästa foton
import-tether-next-photos-description = Vad nästa foton i den här sessionen får när de importeras.
import-tether-use-for-next = Använd för nästa foton
import-tether-setting-name = { $kind ->
    [shutter-speed] Slutartid
    [aperture] Bländare
    [iso] ISO
    [exposure-compensation] Exponeringskompensation
    [white-balance] Vitbalans
    [focus-mode] Fokusläge
   *[storage] Spara foton på
}
import-tether-setting-short-name = { $kind ->
    [iso] ISO
    [exposure-compensation] ±
    [white-balance] VB
    [focus-mode] Fokus
   *[storage] Spara på
}
import-tether-setting-fixed-hint = { $name }, valt av kameran
import-tether-storage-choice = { $storage ->
    [internal-ram] Endast den här datorn
   *[memory-card] Även minneskortet
}
import-tether-capturing = Tar bild…
import-tether-capture = Ta bild
import-tether-take-photo = Ta ett foto
import-tether-firmware = Fast programvara { $version }
import-tether-firmware-unknown = Fast programvara okänd
import-tether-live-view = Livevy
import-tether-connecting = Ansluter…
import-tether-disconnect = Koppla från
import-tether-session-ellipsis = Tjudrad session…
import-tether-button-hint = Styr en kamera som är ansluten via USB och importera dess foton direkt
import-tether-session-started = Startade ”{ $name }”
import-tether-camera-lost = { $model }: { $technical-details }
import-tether-saving = Sparar de sista fotona…
import-tether-connect-hint = Anslut en kamera med en USB-kabel och slå på den.
import-tether-connect-camera = Anslut { $model }
import-tether-next-photos-hint = Välj redigeringarna och nyckelorden som nästa foton får
import-tether-next-photos-ellipsis = Nästa foton…
import-tether-end-session = Avsluta session
import-tether-live-view-of = Livevy för { $model }
import-tether-close-live-view = Stäng livevy

# Stacks in the import view: new photos that look similar are shown as one photo
# until the user opens them. "Decided" groups have a choice for each photo.
import-stacks-toggle = Stapla liknande foton
import-stacks-toggle-hint = Visa nya foton som ser likadana ut som ett. Alla importeras om du inte bestämmer annat
import-groups-decided = { $groups ->
    [one] { $groups } grupp, { $decided } bestämda
   *[other] { $groups } grupper, { $decided } bestämda
}
import-groups-review = Granska grupper…
import-groups-review-hint = Jämför liknande nya foton sida vid sida och välj vilka som ska importeras
# Short labels on a small photo.
import-stack-identical = Identiska filer
import-stack-burst = Serie · { $seconds } s
import-stack-same-time = Samma tid
import-stack-similar = Liknande
# The same for the title of an open stack.
import-stack-title-identical = { $count ->
    [one] { $count } identisk fil
   *[other] { $count } identiska filer
}
import-stack-title-burst = { $count ->
    [one] Serie · { $count } foto på { $seconds } s
   *[other] Serie · { $count } foton på { $seconds } s
}
import-stack-title-same-time = { $count ->
    [one] { $count } liknande foto med samma tid
   *[other] { $count } liknande foton med samma tid
}
import-stack-title-similar = { $count ->
    [one] { $count } liknande foto
   *[other] { $count } liknande foton
}
# How many photos of a stack are imported.
import-stack-imported = { $imported } av { $count }
import-stack-library = { $count } liknande i biblioteket
import-stack-open-hint = Klicka för att visa alla
import-stack-close-hint = Klicka för att dölja dem igen
import-stack-compare = Jämför…
import-stack-compare-hint = Jämför dessa foton sida vid sida (mellanslag)
import-stack-keep-all = Behåll alla
import-stack-keep-all-hint = Importera alla, även identiska filer, och hitta dem inte tillsammans igen
import-stack-collapse = Fäll ihop
import-stack-collapse-hint = Visa dem som en stapel igen (Esc)

# Comparing the photos of a group with the best one so far. The best photo is on
# the left, and the photo to decide about is on the right.
import-group-best = Bäst hittills
import-group-number = Grupp { $number } av { $total }
import-group-counts = { $kept } behållna · { $skipped } överhoppade · { $undecided } obestämda
import-group-previous-hint = Föregående grupp (uppåtpil)
import-group-next-hint = Nästa grupp (nedåtpil)
import-group-skip = Hoppa över
import-group-skip-text = Importera inte fotot till höger
import-group-skip-hint = Filen stannar där den är
import-group-keep = Behåll
import-group-keep-text = Importera båda och hitta dem inte tillsammans igen
import-group-keep-hint = Foton utan ett beslut importeras också, men Biblioteket hittar dem igen
import-group-better = Bättre
import-group-better-text = Jämför de andra med fotot till höger
import-group-better-hint = Det blir det bästa fotot hittills. Du bestämmer om det föregående senare
import-group-undecided = Obestämd
import-group-skip-rest = Hoppa över resten
import-group-skip-rest-hint = Importera bara det bästa fotot i den här gruppen och dem du behöll
import-group-keep-rest = Behåll resten
import-group-keep-rest-hint = Behåll alla foton i den här gruppen som du inte bestämt om
import-group-undo = Ångra
import-group-undo-hint = Ta tillbaka det senaste beslutet (Ctrl+Z eller Cmd+Z på en Mac)
# A button with the key that does the same, like "Skip (X)".
import-group-with-key = { $action } ({ $key })
# The title of a photo that is clearly sharper than others of its group.
import-group-sharpest = { $title } · Skarpare
import-sharpest-hint = Tydligt skarpare än andra foton i den här gruppen. Kontrollera ansikten själv, eftersom en skarp bakgrund också räknas
import-group-identical-hint = Endast en av dessa filer importeras om du inte behåller fler
import-groups-all-decided = Du bestämde om alla grupper

# Develop shell: the tool tabs beside the photo. Widget and scroll identities
# use the stable DevelopTab key, never these labels.
develop-tab-looks = Utseenden
develop-tab-light = Ljus
develop-tab-color = Färg
develop-tab-detail = Detalj
develop-tab-mask = Mask
develop-tab-lens = Objektiv
develop-tab-crop = Beskär
develop-tab-history = Historik
develop-tab-looks-help = Kameraprofil, utseenden och förinställningar
develop-tab-light-help = Exponering, kontrast och kurvor
develop-tab-color-help = Vitbalans, mättnad, svartvitt, enskilda färger och färggradering
develop-tab-detail-help = Skärpning, brusreducering, slät hud, vinjettering och korn
develop-tab-mask-help = Opacitet, blandningsläge och område för det valda lagret
develop-tab-lens-help = Korrigera förvrängning, färgkanter och mörka hörn
develop-tab-crop-help = Beskär, räta upp, korrigera perspektiv, vrid eller vänd fotot
develop-tab-history-photo-help = Ögonblicksbilder, redigeringssteg och info om fotot

# Develop photo info, in the History tab. The values are raw data: filenames, camera and lens
# metadata, coordinates, and dimensions stay verbatim.
develop-info-title = Info
develop-info-file = Fil
develop-info-format = Format
develop-info-size = Storlek
develop-info-cropped = Beskuren
develop-info-hdr = HDR
# { $stops } is the raw number of stops, formatted by the app.
develop-info-hdr-value = Högdagrar upp till { $stops } steg över vitt
develop-info-taken = Fotograferad
develop-info-camera = Kamera
develop-info-lens = Objektiv
develop-info-focal-length = Brännvidd
develop-info-aperture = Bländare
develop-info-iso = ISO
develop-info-shutter = Slutare
develop-info-location = Plats
develop-info-focus-area = Fokusområde
develop-info-focus-distance = Fokusavstånd

# Develop history panel chrome.
develop-history-snapshot-name-hint = Ögonblicksbildens namn
develop-history-new-snapshot = Ny ögonblicksbild
develop-history-rename-snapshot = Byt namn på ögonblicksbild
develop-history-snapshots-section = Ögonblicksbilder
develop-history-steps-section = Steg

# Develop history step descriptors. Services deliver presentation-neutral
# descriptors, and these complete messages format them. Snapshot names, author
# names, look names, and layer names are raw values and stay verbatim in their
# arguments. Summaries take each part as a complete message in a named
# argument, so translations can reorder them.
develop-history-unedited = Oredigerad
develop-history-first-edits = Första redigeringarna
develop-history-back = Tillbaka till ett tidigare steg
develop-history-one-part = { $part }
develop-history-two-parts = { $first }, { $second }
develop-history-count = { $count ->
    [one] { $count } ändring
   *[other] { $count } ändringar
}
develop-history-author = { $author }: { $step }
develop-history-part-camera-profile = Kameraprofil
develop-history-part-ai-noise-removal = AI-brusreducering
develop-history-part-repair = Reparation
develop-history-part-lens-correction = Objektivkorrigering
develop-history-part-crop = Beskärning
# { $kind } is a stable select key of the adjustment group, not display text.
# Shared with the adjustments panels through the same stable mapping.
develop-adjustment-name = { $kind ->
    [noise-reduction] Brusreducering
    [skin] Hud
    [white-balance] Vitbalans
    [light] Ljus
    [curves] Kurvor
    [mixer] Färgblandare
    [black-white] Svartvit
    [color] Färg
    [grading] Färggradering
    [sharpening] Skärpning
    [vignette] Vinjettering
   *[grain] Korn
}
# { $slider } is a stable select key of the light slider, not display text.
develop-light-slider-name = { $slider ->
    [exposure] Exponering
    [brightness] Ljusstyrka
    [contrast] Kontrast
    [highlights] Högdagrar
    [shadows] Skuggor
    [whites] Vita
   *[blacks] Svarta
}
# { $name } is the raw look name.
develop-history-part-look = Utseende ”{ $name }”
develop-history-part-no-look = Inget utseende
# { $name } is the raw layer name.
develop-history-part-layer-added-one = Lägg till ”{ $name }”
develop-history-part-layer-added-count = { $count ->
    [one] Lägg till { $count } lager
   *[other] Lägg till { $count } lager
}
develop-history-part-layer-removed-one = Ta bort ”{ $name }”
develop-history-part-layer-removed-count = { $count ->
    [one] Ta bort { $count } lager
   *[other] Ta bort { $count } lager
}
develop-history-part-layers-changed = Lager
develop-history-part-layer-one = Lager ”{ $name }”
develop-history-part-layer-order = Lagerordning

# Develop editor shell: dock titles, the variant selector, and statuses.
# Variant numbers, missing add-on names, and diagnostics are raw values and
# stay verbatim in their arguments. Mixer colors use stable select keys.
develop-dock-layers = Lager
develop-variant-original = Original
develop-variant-copy = Kopia { $number }
develop-variant-new-copy = Ny virtuell kopia
develop-variant-new-copy-hint = Redigera samma foto på ett annat sätt. Filen kopieras inte
develop-status-variant-created = Skapade virtuell kopia { $number }
develop-error-variant-create = Det gick inte att skapa en virtuell kopia: { $technical-details }
# { $kind } is a stable select key, not display text; { $number } is the raw
# variant number, supplied for both branches. The status keeps only these
# stable values, so it rerenders after a language change.
develop-status-variant-shown = { $kind ->
    [original] Visad: Original
   *[copy] Visad: Kopia { $number }
}
develop-error-variant-open = Det gick inte att öppna kopian: { $technical-details }
develop-error-histogram = Det gick inte att beräkna histogram: { $technical-details }
develop-no-photo-open = Inget foto är öppet
develop-background-title = Bakgrund
develop-background-hint = Ändrar hela fotot. Lägg till ett lager för att ändra en del av det.
develop-dust-repair-count = { $count ->
    [one] { $count } reparation
   *[other] { $count } reparationer
}
develop-error-preview-update = Det gick inte att uppdatera förhandsvisningen: { $technical-details }
develop-error-preview-before-update = Det gick inte att uppdatera före-förhandsvisningen: { $technical-details }
develop-error-mask-edit = Det gick inte att redigera masken: { $technical-details }
develop-status-no-mixer-color = Det finns ingen färg att ändra. Klicka på något mindre grått
develop-error-mixer-color-pick = Det gick inte att välja en blandarfärg: { $technical-details }
# { $color } is a stable select key of the mixer color, not display text, so
# the whole status is localized.
develop-status-mixer-color-chosen = { $color ->
    [red] Röd vald i färgblandaren
    [orange] Orange vald i färgblandaren
    [yellow] Gul vald i färgblandaren
    [green] Grön vald i färgblandaren
    [aqua] Aqua vald i färgblandaren
    [blue] Blå vald i färgblandaren
    [purple] Lila vald i färgblandaren
   *[magenta] Magenta vald i färgblandaren
}
# { $names } are the raw missing add-on names, joined only at render.
develop-missing-add-ons-warning = Det här fotot ser annorlunda ut där det redigerades. Inte på den här datorn: { $names }

# Adjustments panel. Section titles reuse develop-adjustment-name and the seven
# light sliders reuse develop-light-slider-name. Kelvin values, pixel and degree
# units, and the numeric curve readout are raw values and stay verbatim.
develop-wb-pick-gray = Välj grått
develop-wb-pick-gray-hint = Klicka på något i fotot som ska vara grått
develop-wb-kelvin = Kelvin
develop-wb-presets = Förinställningar:
# { $preset } is a stable select key of a white-balance preset, not display
# text. { $name } is the raw preset name, shown verbatim by the `other` branch
# so an unknown future preset is never mislabeled as a known one.
develop-wb-preset-name = { $preset ->
    [daylight] Dagsljus
    [cloudy] Molnigt
    [shade] Skugga
    [tungsten] Volfram
    [fluorescent] Fluorescerande
    [flash] Blixt
   *[other] { $name }
}
develop-wb-temperature = Temperatur
develop-wb-tint = Ton
# { $channel } is a stable select key of a curve channel. RGB is a technical
# token and stays unchanged in every catalog.
develop-channel-name = { $channel ->
    [rgb] RGB
    [red] Röd
    [green] Grön
   *[blue] Blå
}
# { $name } is a complete channel-name message.
develop-channel-edited = { $name } •
develop-curve-remove-point = Ta bort punkt
develop-curve-remove-point-hint = Klicka på kurvan för att lägga till eller välja en punkt
develop-mixer-not-used-bw = Används inte i svartvitt
develop-sharpening-amount = Mängd
develop-sharpening-radius = Radie
develop-sharpening-threshold = Tröskel
develop-sharpening-hint = Radie: detaljernas storlek. Tröskel: utelämnar brus och släta områden.
develop-noise-luminance = Luminans
develop-noise-keep-detail = Behåll detalj
develop-noise-color = Färg
develop-skin-smoothness = Släthet
develop-skin-even-color = Jämn färg
develop-skin-keep-pores = Behåll porer
develop-skin-size = Storlek
develop-skin-hint = För ett lager som väljer hud. Jämn färg: försvagar röda områden. Storlek: på den största ojämnheten i fotot, ungefär bredden på en finne.
develop-vignette-amount = Mängd
develop-vignette-midpoint = Mittpunkt
develop-vignette-roundness = Rundhet
develop-vignette-feather = Mjuk kant
develop-vignette-hint = Mittpunkt: avstånd från centrum. Rundhet: vänster är en rektangel, höger en cirkel. Mjuk kant: hur mjuk kanten är.
develop-grain-amount = Mängd
develop-grain-size = Storlek
develop-grain-roughness = Grovhet
develop-grain-hint = Zooma till 100 % för att bedöma det. Små bilder visar mindre av det.
develop-color-vibrance = Vibrans
develop-color-saturation = Mättnad
develop-slider-reset-hint = Dubbelklicka för att återställa

# Color tools: the color mixer, color grading, and black and white.
# { $color } is a stable select key of a mixer color, not display text.
develop-mixer-color-name = { $color ->
    [red] Röd
    [orange] Orange
    [yellow] Gul
    [green] Grön
    [aqua] Aqua
    [blue] Blå
    [purple] Lila
   *[magenta] Magenta
}
develop-pick-from-photo = Välj från foto
develop-mixer-pick-hint = Klicka på en färg i fotot för att välja den här
develop-mixer-hue = Nyans
# { $before } and { $after } are stable select keys of the neighboring mixer
# colors. English lowercases the color names here, unlike the standalone labels.
develop-mixer-hue-hint = Vänster: mer { $before ->
    [red] rött
    [orange] orange
    [yellow] gult
    [green] grönt
    [aqua] aqua
    [blue] blått
    [purple] lila
   *[magenta] magenta
}. Höger: mer { $after ->
    [red] rött
    [orange] orange
    [yellow] gult
    [green] grönt
    [aqua] aqua
    [blue] blått
    [purple] lila
   *[magenta] magenta
}.
develop-mixer-saturation = Mättnad
develop-mixer-luminance = Luminans
# { $tone } is a stable select key of a grading tone, not display text.
develop-tone-name = { $tone ->
    [shadows] Skuggor
    [midtones] Mellantoner
   *[highlights] Högdagrar
}
develop-grading-wheel-hint = Dra i hjulet för att lägga till en färg. Dubbelklicka tar bort den
develop-grading-hue = Nyans
develop-grading-saturation = Mättnad
develop-grading-luminance = Luminans
develop-grading-blending = Blandning
develop-grading-balance = Balans
develop-grading-hint = Blandning: hur långt tonerna överlappar. Balans: vänster räknar fler toner som skuggor, höger som högdagrar.
develop-bw-remove-color = Ta bort färg
develop-bw-remove-color-hint = Färggradering fungerar fortfarande, till exempel för sepia
develop-bw-filter = Filter
# { $filter } is a stable select key of a black-and-white filter, not display
# text. { $name } is the raw filter name, shown verbatim by the `other` branch
# so an unknown value is never mislabeled as a known filter.
develop-bw-filter-name = { $filter ->
    [none] Inget
    [yellow] Gul
    [orange] Orange
    [red] Röd
    [green] Grön
    [blue] Blå
   *[other] { $name }
}
develop-bw-filter-custom = Anpassad
develop-bw-filter-hint = Som ett färgat filter framför objektivet

# Hue-range wheel for masks. The degree unit and the color readout are raw.
develop-hue-pick-hint = Klicka på en färg i fotot för att flytta intervallet dit
develop-hue-wheel-hint = Dra intervallet till andra färger, dess sidor för att göra det bredare och dess kurvor för att välja hur mättade färgerna är.{ "\u000A" }Grått är i mitten. Klicka utanför för att flytta intervallet dit
develop-hue-hue = Nyans
develop-hue-width = Bredd
develop-hue-least-saturated = Minst mättad
develop-hue-most-saturated = Mest mättad
develop-hue-smoothness = Släthet
develop-error-hue-pick = Det gick inte att välja en färg: { $technical-details }
develop-status-hue-gray = Detta är grått. Klicka på något med en färg

# Grey picker for the white balance. The RGB percent readout is a raw technical
# value and stays verbatim.
develop-error-grey-pick = Det gick inte att välja vitbalans: { $technical-details }
develop-status-grey-too-dark = För mörkt för att se en färg där. Klicka på ett ljusare grått
develop-status-grey-too-bright = För ljust där, så dess färg går förlorad. Klicka på ett mörkare grått
develop-status-grey-out-of-range = Den här färgen är för stark för att bli grå. Vitbalansen är vid sin gräns
develop-status-grey-set = Vitbalans inställd
develop-grey-hint-too-dark = För mörkt
develop-grey-hint-too-bright = För ljust
develop-grey-hint-gray = Redan grått
develop-grey-hint-colorful = För färgstarkt
develop-grey-hint-click = Klicka för att göra grått

# Histogram. The style choices reuse histogram-brightness and the raw RGB token.
develop-histogram-hint = Klicka för att växla mellan färger och ljusstyrka
# { $stops } is the raw number of stops above white.
develop-histogram-hint-hdr = Klicka för att växla mellan färger och ljusstyrka{ "\u000A" }Till höger om den ljusa linjen: högdagrar ljusare än vitt, upp till { $stops ->
    [one] { $stops } steg
   *[other] { $stops } steg
}
# { $kind } is a stable select key (shadows/highlights); { $percent } is the raw
# formatted percentage or dash.
develop-histogram-clipping = { $kind ->
    [shadows] Skuggor
   *[highlights] Högdagrar
} { $percent }
develop-histogram-clipping-shadows-hint = Skuggor: del av fotot med förlorad detalj i minst en färgkanal
develop-histogram-clipping-highlights-hint = Högdagrar: del av fotot med förlorad detalj i minst en färgkanal
develop-histogram-clipping-highlights-hdr-hint = Högdagrar: del av fotot som är ljusare än den här skärmen kan visa

# AI noise removal. The raw fallback problem text goes only through
# technical-details in the localized wrapper.
develop-denoise-toggle = AI-brusreducering
develop-denoise-toggle-hint = För foton tagna med lite ljus. Ett neuralt nätverk på den här datorn tar bort bruset och behåller detaljerna. Fotot skickas ingenstans
develop-denoise-amount = Mängd
# { $percent } is the raw formatted progress percentage.
develop-denoise-progress = Tar bort brus… { $percent }%
develop-error-denoise = Det gick inte att ta bort bruset: { $technical-details }
develop-status-denoise-fallback = Tog bort brus utan grafikkortet, vilket är långsammare ({ $technical-details })

# Dodge and burn choices. The stored layer names are raw persisted values and
# are never localized; only the choice labels are.
develop-dodge-burn-title = Efterbelysning och förbelysning
# { $change } is a stable select key (dodge/burn), not display text.
develop-dodge-burn-change = { $change ->
    [dodge] Efterbelysning
   *[burn] Förbelysning
}
develop-dodge-burn-dodge-hint = Gör delar av fotot ljusare
develop-dodge-burn-burn-hint = Gör delar av fotot mörkare
develop-dodge-burn-change-label = Ändring
# { $tones } is a stable select key of the reacting brightness range.
develop-dodge-burn-tones = { $tones ->
    [all] Alla toner
    [shadows] Skuggor
    [midtones] Mellantoner
   *[highlights] Högdagrar
}
develop-dodge-burn-tones-hint = Vilka delar som reagerar, efter deras ljusstyrka i det oredigerade fotot
develop-dodge-burn-hint = Måla över en plats igen för att göra den starkare. Alt tar bort lite av den.

# Color chart camera profiles. The editable default profile name and the made
# profile's name are raw persisted values and stay verbatim. Unknown chart
# diagnostics appear only as technical details.
develop-chart-new-profile = Ny profil från en färgkarta…
develop-chart-new-profile-hint = Skapa en profil för din kamera från ett foto av en färgkarta med 24 fält, som Calibrite ColorChecker Passport Photo 2
develop-chart-not-found = Ingen färgkarta hittades. Flytta hörnen till dess fält
develop-error-chart-search = Det gick inte att leta efter en färgkarta: { $technical-details }
develop-chart-title = Profil från en färgkarta
develop-chart-searching = Letar efter kartan…
# { $before } and { $after } are the raw formatted average color differences.
develop-chart-difference = Genomsnittlig färgskillnad i det här fotot: { $before } utan och { $after } med profilen
develop-chart-difference-hint = Mätt på de 24 fälten med korrigerad vitbalans (CIEDE2000). Ungefär 1 är knappt synligt
# { $best } is the raw formatted achievable difference.
develop-chart-cast-warning = ⚠ Kamerans vitbalans passar inte till det här ljuset. Om du ställer in den i kameran och tar fotona igen kan skillnaden bli { $best }
# { $kind } is a stable select key of the chart problem, not display text. The
# four domain branches keep the exact warning messages; `other` is for
# unstructured errors and shows the raw diagnostic as technical details.
develop-chart-problem = { $kind ->
    [not-found] ⚠ Kartan finns inte på den här platsen. Flytta hörnen till de 24 färgfälten
    [too-bright] ⚠ Det vita fältet är för ljust för att mätas. Ta fotot med mindre exponering
    [too-dark] ⚠ Kartan är för mörk. Ta fotot med mer exponering
    [unusable] ⚠ Ingen profil passar till dessa färger. Ta fotot i jämnt ljus utan reflektioner
   *[other] ⚠ { $technical-details }
}
develop-chart-move-corners = Flytta hörnen till de 24 färgfälten
develop-chart-name = Namn
develop-chart-set-wb = Ställ in vitbalansen
develop-chart-set-wb-hint = Gör de grå fälten grå i det här fotot
develop-chart-set-exposure = Ställ in exponeringen
develop-chart-set-exposure-hint = Ger de grå fälten det ljus de reflekterar, 18 % för mellangrått
develop-chart-make-profile = Skapa profil
develop-chart-find-again = Hitta igen
# { $name } is the raw made-profile name.
develop-chart-profile-made = Skapade profilen ”{ $name }”. Du kan kopiera den till de andra fotona i det här ljuset
# { $kind } is a stable select key of the chart problem, not display text. The
# four domain branches keep "Failed to make the profile: <problem>" exactly;
# `other` shows the raw diagnostic as technical details. This is the status-bar
# operation error, distinct from the canvas warning develop-chart-problem.
develop-error-chart-profile = { $kind ->
    [not-found] Det gick inte att skapa profilen: Kartan finns inte på den här platsen. Flytta hörnen till de 24 färgfälten
    [too-bright] Det gick inte att skapa profilen: Det vita fältet är för ljust för att mätas. Ta fotot med mindre exponering
    [too-dark] Det gick inte att skapa profilen: Kartan är för mörk. Ta fotot med mer exponering
    [unusable] Det gick inte att skapa profilen: Ingen profil passar till dessa färger. Ta fotot i jämnt ljus utan reflektioner
   *[other] Det gick inte att skapa profilen: { $technical-details }
}
# Raw fallback when a non-chart ServiceError has no shared structured mapping.
develop-error-chart-profile-fallback = Det gick inte att skapa profilen: { $technical-details }

# Shared camera-profile presentation (develop/profile_text.rs). { $profile } is
# a stable select key; { $name } is the raw stored name, shown verbatim by the
# file branch so an imported profile is never mislabeled as a built-in one.
develop-profile-name = { $profile ->
    [standard] Standard
    [neutral] Neutral
    [flat] Platt
    [linear] Linjär
    [embedded] Från fotot
   *[file] { $name }
}
develop-profile-hint = { $profile ->
    [standard] Färgerna och kontrasten som passar till kameran
    [neutral] Mindre kontrast, med fler detaljer i mörka och ljusa områden
    [flat] Lite kontrast, som en start för dina egna redigeringar
    [linear] Ljuset som det mättes, vilket ser mörkt ut
    [embedded] Profilen som kameran eller ett annat program lagrade
   *[file] En importerad profil
}
# { $camera-kind } is "known" with the raw camera name in { $camera }, or "any".
develop-profile-imported-hint = { $camera-kind ->
    [known] En importerad profil för { $camera }
   *[any] En importerad profil för vilken kamera som helst
}

# Copy, paste, reset, and profile choice in the Develop toolbar and the Library
# edits menu. RAW is a technical token.
develop-copy-edits = Kopiera redigeringar
develop-copy-edits-hint = Kopiera justeringarna, utseendet och kameraprofilen för det här fotot. Inte dess lager, beskärning, objektivkorrigering och reparationer
develop-paste-edits = Klistra in redigeringar
develop-paste-edits-hint = Använd de kopierade justeringarna för det här fotot
develop-paste-edits-disabled-hint = Kopiera redigeringarna från ett annat foto först
develop-paste-edits-hint-selection = Använd de kopierade redigeringarna för alla valda foton
develop-paste-edits-disabled-hint-selection = Kopiera redigeringarna från ett foto först
develop-paste-repairs = Klistra in reparationer
develop-use-preset-menu = Använd förinställning
develop-reset-edits = Återställ redigeringar…
develop-camera-profile-menu = Kameraprofil
develop-camera-profile-disabled-hint = Endast RAW-foton har en kameraprofil
# { $count } is the numeric number of copied settings.
develop-status-copied-settings = Kopierade { $count ->
    [one] { $count } inställning
   *[other] { $count } inställningar
}
develop-status-nothing-to-copy = Det här fotot har inga justeringar att kopiera
develop-error-copy-edits = Det gick inte att kopiera justeringarna: { $technical-details }
develop-status-nothing-to-paste = Inget att klistra in. Kopiera redigeringarna från ett foto först
develop-error-change-edits = Det gick inte att ändra redigeringarna: { $technical-details }
# { $count } is the numeric number of photos being checked.
develop-status-checking-profile = Kontrollerar kameraprofilen för { $count ->
    [one] { $count } foto
   *[other] { $count } foton
}…
develop-error-check-profile = Det gick inte att kontrollera kameraprofilen: { $technical-details }

# The result of a change of edits, mapped from the owned PendingOperation
# descriptor in edit_presets.rs. { $changed }, { $unfit }, and { $failed } are
# numeric arguments with their own plurals; { $unfit-kind } and { $failed-kind }
# are stable select keys ("zero"/"nonzero") that include or omit the complete
# clauses. { $settings } is the numeric number of pasted settings; { $name } is
# the raw camera-profile or preset name.
develop-status-pasted = Klistrade in { $settings ->
    [one] { $settings } inställning
   *[other] { $settings } inställningar
} i { $changed ->
    [one] { $changed } foto
   *[other] { $changed } foton
}{ $unfit-kind ->
    [zero] { "" }
   *[nonzero] { ". " }{ $unfit ->
        [one] { $unfit } foto
       *[other] { $unfit } foton
    } kan inte använda kameraprofilen
}{ $failed-kind ->
    [zero] { "" }
   *[nonzero] { ". " }{ $failed ->
        [one] { $failed } foto
       *[other] { $failed } foton
    } misslyckades
}
develop-status-profile-used = Använde kameraprofilen ”{ $name }” för { $changed ->
    [one] { $changed } foto
   *[other] { $changed } foton
}{ $unfit-kind ->
    [zero] { "" }
   *[nonzero] { ". " }{ $unfit ->
        [one] { $unfit } foto
       *[other] { $unfit } foton
    } kan inte använda kameraprofilen
}{ $failed-kind ->
    [zero] { "" }
   *[nonzero] { ". " }{ $failed ->
        [one] { $failed } foto
       *[other] { $failed } foton
    } misslyckades
}
develop-status-preset-used = Använde ”{ $name }” för { $changed ->
    [one] { $changed } foto
   *[other] { $changed } foton
}{ $unfit-kind ->
    [zero] { "" }
   *[nonzero] { ". " }{ $unfit ->
        [one] { $unfit } foto
       *[other] { $unfit } foton
    } kan inte använda kameraprofilen
}{ $failed-kind ->
    [zero] { "" }
   *[nonzero] { ". " }{ $failed ->
        [one] { $failed } foto
       *[other] { $failed } foton
    } misslyckades
}
develop-status-reset = Återställde { $changed ->
    [one] { $changed } foto
   *[other] { $changed } foton
}{ $unfit-kind ->
    [zero] { "" }
   *[nonzero] { ". " }{ $unfit ->
        [one] { $unfit } foto
       *[other] { $unfit } foton
    } kan inte använda kameraprofilen
}{ $failed-kind ->
    [zero] { "" }
   *[nonzero] { ". " }{ $failed ->
        [one] { $failed } foto
       *[other] { $failed } foton
    } misslyckades
}
# When nothing changed, the operation does not appear. { $unfit-kind } chooses
# between the two bases; the failed clause follows either.
develop-status-nothing-changed = { $unfit-kind ->
    [zero] Inget ändrades. Fotona ser redan ut så
   *[nonzero] Inget ändrades. { $unfit ->
        [one] { $unfit } foto
       *[other] { $unfit } foton
    } kan inte använda kameraprofilen
}{ $failed-kind ->
    [zero] { "" }
   *[nonzero] { ". " }{ $failed ->
        [one] { $failed } foto
       *[other] { $failed } foton
    } misslyckades
}

# The reset confirmation, with complete title, text, and accept messages.
# { $count } is the numeric number of photos to reset.
develop-reset-question = Återställa redigeringarna för { $count ->
    [one] { $count } foto
   *[other] { $count } foton
}?
develop-reset-text = Justeringar, lager, beskärning och reparationer tas bort. Historiken för varje foto i Framkalla behåller de tidigare redigeringarna.
develop-reset-accept = Återställ redigeringar

# The presets panel and its save and manage dialogs. DialogCancel is shared;
# the action labels are scoped to the Develop dialogs.
develop-presets-title = Förinställningar
develop-save-as-preset = Spara som förinställning…
develop-save-as-preset-hint = Spara justeringarna och utseendet för andra foton
develop-save-as-preset-disabled-hint = Det här fotot har inga justeringar att spara
develop-rename-or-delete = Byt namn eller ta bort…
develop-no-presets = Inga sparade förinställningar
develop-save-preset-title = Spara som förinställning
develop-preset-name-hint = Namn
develop-preset-replace-warning = Detta ersätter förinställningen med samma namn
develop-action-save = Spara
develop-action-replace = Ersätt
develop-action-rename = Byt namn
develop-action-delete = Ta bort
develop-action-close = Stäng
develop-action-import = Importera…
develop-action-export = Exportera…
develop-action-export-all = Exportera alla…
# { $name } is the raw preset name.
develop-status-preset-saved = Sparade förinställningen ”{ $name }”
# { $name } is the raw new preset name.
develop-status-preset-renamed = Bytte namn på förinställningen till ”{ $name }”
develop-status-preset-name-taken = Det finns redan en förinställning med det här namnet
develop-error-preset-rename = Det gick inte att byta namn på förinställningen: { $technical-details }
# { $name } is the raw deleted preset name.
develop-status-preset-deleted = Tog bort förinställningen ”{ $name }”
develop-error-import-presets-save = Det gick inte att spara importförinställningarna: { $technical-details }
develop-error-presets-save = Det gick inte att spara förinställningarna: { $technical-details }
# A standalone count label beside a preset name in the manage list, formatted
# immediately for that widget, never embedded in a status sentence.
develop-setting-count = { $count ->
    [one] { $count } inställning
   *[other] { $count } inställningar
}

# The shared manage list of preset_dialog.rs.
develop-manage-empty = Inget är sparat
develop-rename-disabled-hint = Ange ett namn som inte används ännu

# Layer templates: the toolbar menu, the dialogs, the reports, and the
# mask-doubt signs. Template names and paths are raw values; raw name lists are
# joined only as raw list values when the status is rendered.
develop-add-layer-template-menu = Lägg till lagermall
develop-templates-menu = Mallar
develop-templates-menu-hint = Använd samma lager i flera foton
develop-no-templates = Inga mallar ännu
develop-save-as-template = Spara som mall…
develop-save-as-template-hint = Spara lagren med sina masker för att använda dem i andra foton
develop-save-as-template-disabled-hint = Det här fotot har inga lager
develop-manage-templates = Hantera mallar…
# { $count } is the numeric number of layers the template adds.
develop-template-add-hint = Lägg till { $count ->
    [one] { $count } lager
   *[other] { $count } lager
}
# A standalone count label beside a template name in the manage list, formatted
# immediately for that widget, never embedded in a status sentence.
develop-layer-count = { $count ->
    [one] { $count } lager
   *[other] { $count } lager
}
# { $doubt } is a stable select key of the mask doubt; the click instruction is
# part of the complete hint message, after the line break.
develop-mask-doubt-hint = { $doubt ->
    [painted] Den här masken målades för ett annat foto. Kontrollera om den passar
    [found-subject] Detta söktes igen i det här fotot. Kontrollera om det är rätt område
   *[missing-subject] Inget lämpligt hittades i det här fotot, så lagret är dolt. Välj dess område och visa sedan lagret
}.{ "\u000A" }Klicka för att ta bort det här tecknet.
# { $added } and { $missing } are numeric; { $missing-kind } and { $check-kind }
# are stable select keys ("zero"/"nonzero") for the complete clauses.
develop-status-layers-added = Lade till { $added ->
    [one] { $added } lager
   *[other] { $added } lager
}{ $missing-kind ->
    [zero] { "" }
   *[nonzero] { ". " }{ $missing ->
        [one] { $missing } lager utan ett matchande område är dolt
       *[other] { $missing } lager utan matchande områden är dolda
    }
}{ $check-kind ->
    [zero] { "" }
   *[nonzero] { ". " }Kontrollera maskerna markerade med ⚠
}
develop-layer-templates-title = Lagermallar
# { $name } is the raw template name.
develop-status-template-saved = Sparade mallen ”{ $name }”
# { $name } is the raw new template name.
develop-status-template-renamed = Bytte namn på mallen till ”{ $name }”
# { $name } is the raw deleted template name.
develop-status-template-deleted = Tog bort mallen ”{ $name }”
develop-status-no-layers-to-save = Det finns inga lager att spara
develop-error-template-save = Det gick inte att spara mallen: { $technical-details }
develop-error-templates-save = Det gick inte att spara mallarna: { $technical-details }
develop-error-templates-import = Det gick inte att importera lagermallar: { $technical-details }
# { $count } is the numeric number of imported templates; { $path } is the raw
# path; { $renamed-kind } and { $mask-check-kind } are stable select keys;
# { $names } are the raw final template names, joined only at render.
develop-status-templates-imported = Importerade { $count ->
    [one] { $count } mall
   *[other] { $count } mallar
} från { $path }{ $renamed-kind ->
    [zero] { "" }
   *[nonzero] { ". " }Konflikter bytte namn; slutliga namn: { $names }
}{ $mask-check-kind ->
    [zero] { "" }
   *[nonzero] { ". " }Kontrollera masker markerade ⚠ efter att ha tillämpat dem
}
develop-status-template-gone = En mall sparas inte längre
# { $count } is the numeric number of exported templates; { $path } is raw.
develop-status-templates-exported = Exporterade { $count ->
    [one] { $count } mall
   *[other] { $count } mallar
} till { $path }
develop-error-templates-export = Det gick inte att exportera lagermallar: { $technical-details }
# { $name } is the raw template name.
develop-status-adding-template = Lägger till ”{ $name }”…
# { $name } is the raw template name; { $count } is the numeric photo count.
develop-status-adding-template-to = Lägger till ”{ $name }” i { $count ->
    [one] { $count } foto
   *[other] { $count } foton
}…
develop-error-add-layers = Det gick inte att lägga till lagren: { $technical-details }
# { $changed }, { $check }, and { $failed } are numeric; { $check-kind } and
# { $failed-kind } are stable select keys ("zero"/"nonzero").
develop-status-templates-added = Lade till lager i { $changed ->
    [one] { $changed } foto
   *[other] { $changed } foton
}{ $check-kind ->
    [zero] { "" }
   *[nonzero] { ". " }Kontrollera maskerna för { $check ->
        [one] { $check } foto
       *[other] { $check } foton
    } i Framkalla, markerade med ⚠
}{ $failed-kind ->
    [zero] { "" }
   *[nonzero] { ". " }{ $failed ->
        [one] { $failed } foto
       *[other] { $failed } foton
    } misslyckades
}
# The app-supplied filter name of the native template file dialogs. The default
# filename payloads stay unchanged raw values.
develop-template-file-filter = Lagermallar
develop-save-template-title = Spara lager som en mall
develop-template-name-hint = Namn, som Porträtt
# { $count } is the raw numeric number of selected layers.
develop-template-only-selected = Endast de valda ({ $count })
# { $count } is the raw numeric number of all layers.
develop-template-whole-stack = Hela stacken ({ $count })
develop-template-masks-note = Masker sparas också. Motiv, personer och himlen söks igen i varje foto.
develop-template-replace-warning = Detta ersätter mallen med samma namn

# The lens panel. Lens names, camera names, and diagnostics are raw values and
# stay verbatim. Unit suffixes (" mm", "f/…") and the numeric slider formats
# stay raw, like the other Develop units. The *-kind arguments are stable
# select keys, so each text is one complete message whose branches a
# translation can reword.
develop-lens-correct = Korrigera objektivet
develop-lens-correct-hint = Stäng av för att jämföra. Inställningarna behålls.
develop-lens-profile-title = Profil
develop-lens-manual-title = Manuell
develop-lens-reset = Återställ
develop-lens-fringes-title = Kanter vid ljusa kanter
develop-lens-zoom-hint = Zooma till 100 % för att bedöma det.
develop-lens-applies-hint = Gäller hela fotot, före alla lager.
# Slider labels shared by the manual group and the profile amounts.
develop-lens-distortion = Förvrängning
develop-lens-corners = Hörn
develop-lens-red-cyan = Röd / Cyan
develop-lens-blue-yellow = Blå / Gul
develop-lens-purple = Lila
develop-lens-green = Grön
develop-lens-use-profile = Använd objektivprofil
develop-lens-use-profile-hint = Från Lensfun, en importerad XML-profil eller fotot självt
develop-lens-choose = Välj objektiv…
# The hover text of the Import… button (develop-action-import).
develop-lens-import-hint = Importera Lensfun XML- eller XML.GZ-objektivprofiler
develop-lens-source-database = Databas
develop-lens-source-database-hint = Från Lensfun eller från en profil du importerade
develop-lens-source-embedded = Från fotot
# Also the weak text below an embedded profile; same words, one message.
develop-lens-source-embedded-hint = Lagrad i fotot av kameran
# { $name } is the raw detected lens name.
develop-lens-found = Hittade: { $name }
develop-lens-photo-contains-profile = Fotot innehåller en profil.
# { $stored-kind } is "known" with the raw stored lens name in { $lens }, or
# "unknown" without one.
develop-lens-not-found = { $stored-kind ->
    [known] Hittades inte säkert: { $lens }
   *[unknown] Fotot innehåller inte objektivets namn.
}
develop-lens-finished-photo-hint = Många kameror korrigerar färdiga foton redan. Kontrollera raka linjer först.
develop-lens-search-hint = Sök, till exempel: 24-70 2.8
# { $source } is a stable select key ("imported"/"lensfun"); { $name } is the
# raw lens name, shown verbatim by both branches.
develop-lens-choice-name = { $source ->
    [imported] { $name } (importerad)
   *[lensfun] { $name }
}
# { $found-kind } is a stable select key ("none"/"some"/"capped"); { $count }
# and { $shown } are numeric.
develop-lens-search-count = { $found-kind ->
    [none] Inget objektiv hittat
    [some] { $count } hittade
   *[capped] { $shown } av { $count } visas
}
develop-lens-focal-length-hint = Brännvidd
develop-lens-aperture-hint = Bländare. Behövs för att korrigera mörka hörn
# { $profile-kind } is a stable select key ("embedded"/"database").
develop-lens-amount-missing-hint = { $profile-kind ->
    [embedded] Fotot innehåller inte detta, eller inte i en känd form
   *[database] Inte mätt för det här objektivet
}
develop-lens-remove-fringes = Ta bort färgkanter
develop-error-lens-correction = Den här objektivkorrigeringen kan inte användas: { $technical-details }
develop-status-lens-profile-unusable = Den här objektivprofilen kan inte användas för det här fotot
develop-error-lens-profiles-import = Det gick inte att importera objektivprofiler: { $technical-details }
# The app-supplied filter name of the native lens-profile file dialog.
develop-lens-file-filter = Lensfun XML-profiler
develop-status-lens-profile-already-imported = Den här objektivprofilfilen är redan importerad
# The structured import report. { $added } and { $more } are numeric;
# { $renamed-shape } is a stable select key ("none"/"one"/"two"/"three"/
# "more") that selects how many raw old/new name pairs the message shows, so
# no renamed list is flattened into an English string. The string literals
# keep the exact spaces and punctuation of the previous status.
develop-status-lens-profiles-imported = Importerade { $added ->
    [one] { $added } objektivprofilpost
   *[other] { $added } objektivprofilposter
}{ $renamed-shape ->
    [none] { "" }
    [one] { "; bytte namn " }“{ $old-1 }” → “{ $new-1 }”
    [two] { "; bytte namn " }“{ $old-1 }” → “{ $new-1 }”, “{ $old-2 }” → “{ $new-2 }”
    [three] { "; bytte namn " }“{ $old-1 }” → “{ $new-1 }”, “{ $old-2 }” → “{ $new-2 }”, “{ $old-3 }” → “{ $new-3 }”
   *[more] { "; bytte namn " }“{ $old-1 }” → “{ $new-1 }”, “{ $old-2 }” → “{ $new-2 }”, “{ $old-3 }” → “{ $new-3 }”, och { $more } till
}

# The look panel. Look and profile names, camera names, and diagnostics are
# raw values and stay verbatim. Camera-profile presentation reuses the shared
# develop-profile-* messages through develop::profile_text.
develop-look-profile-label = Kameraprofil
develop-look-profile-label-hint = Hur ljuset som kameran mätte blir färger
# The raw file diagnostic is identified as technical details.
develop-look-profile-not-used = ⚠ Profilen används inte: { $technical-details }
# { $camera } is the raw camera name.
develop-look-default-for-camera = Använd för nya foton från { $camera }
# { $group } is a stable select key ("color"/"film"/"cinema"/"black-white"/
# "imported") of the look group, never the translated label.
develop-look-group = { $group ->
    [color] Färg
    [film] Film
    [cinema] Cinema
    [black-white] SV
   *[imported] Importerad
}
develop-look-empty-hint = Importera färgtabeller (.cube) för att använda dem här.
# The hover text of the Import… button (develop-action-import).
develop-look-import-button-hint = Färgtabeller (.cube) och kameraprofiler (.dcp)
# { $name } is the raw look name; the raw file diagnostic is identified as
# technical details.
develop-look-not-used = ⚠ ”{ $name }” används inte: { $technical-details }
develop-look-amount = Mängd
# The display name of the tile that stands for the photo without a look. The
# functional name of that synthetic look stays unchanged.
develop-look-none = Inget
# { $look-kind } is "none" or "some" with the raw look name in { $name }.
develop-look-section-title = { $look-kind ->
    [none] Utseenden
   *[some] Utseenden: { $name }
}
develop-look-remove-from-list = Ta bort från listan
# { $name } is the raw shown name of the imported file. This text came from a
# Rust line-continuation literal; the whitespace is byte-identical.
develop-look-remove-hint = Ta bort ”{ $name }” från listan. Foton som använder den behålls som de är, och du kan importera den igen
develop-error-look-previews = Det gick inte att visa utseendena: { $technical-details }
develop-error-look-list-store = Det gick inte att lagra listan över utseenden: { $technical-details }
develop-error-look-import = Det gick inte att importera utseendet: { $technical-details }
# The structured import status. { $kind } is a stable select key
# ("look"/"profile-camera"/"profile"); { $name } and { $camera } are raw
# values shown verbatim by the branches that use them.
develop-status-look-imported = { $kind ->
    [look] Importerade utseendet ”{ $name }”
    [profile-camera] Importerade profilen ”{ $name }” för { $camera }
   *[profile] Importerade profilen ”{ $name }”
}
# The app-supplied filter name of the native look file dialog.
develop-look-file-filter = Utseenden och kameraprofiler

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
develop-layers-add-menu = + Lager
develop-layers-add-question = Vilket område ska det ändra?
develop-layers-whole-photo = Hela fotot
develop-layers-add-menu-hint = Lägg till ett lager med alla justeringar, för hela fotot eller en del av det
develop-layers-action-group = Grupp
develop-layers-action-duplicate = Duplicera
develop-layers-action-ungroup = Dela upp grupp
develop-layers-save-as-template = Spara som mall…
# The toolbar button hints, combined with their shortcut by shortcut-hint.
develop-layers-group-hint = Gruppera de valda lagren
develop-layers-duplicate-hint = Duplicera de valda lagren
develop-layers-delete-hint = Ta bort de valda lagren
develop-layers-select-first-hint = Välj ett lager först
develop-layers-nodes-toggle = Noder
develop-layers-nodes-toggle-hint = Visa lagren och maskerna som anslutna noder, för att flytta masker mellan lager
# Also the hover text of the background node in the node view.
develop-layers-background-hint = Justera hela fotot
# Also the plain hover text of the eye button in the node view.
develop-layers-show-hide = Visa eller dölj
# { $collapsed-kind } is a stable select key ("collapsed"/"expanded").
develop-layers-group-visibility-hint = { $collapsed-kind ->
    [collapsed] Visa lagren i den här gruppen
   *[expanded] Dölj lagren i den här gruppen
}
develop-layers-color-tag-hint = Ändra färg
develop-layers-move-down-hint = Flytta ner
develop-layers-move-up-hint = Flytta upp
# { $modifiers } is the raw formatted command modifier of the platform. The
# newline is byte-identical to the previous literal.
develop-layers-name-hint = Dubbelklicka för att byta namn, högerklicka för mer.{ "\u000A" }{ $modifiers }+klick och Shift+klick väljer flera lager.
develop-layers-opacity = Opacitet
develop-layers-blend-mode = Blandningsläge
# { $count } is the numeric number of layers in the group.
develop-layers-group-count = Grupp med { $count ->
    [one] { $count } lager
   *[other] { $count } lager
}
develop-layers-add-for = Lägg till ett lager för

# The mask section, the mask shape settings, and the brush settings.
develop-layers-add-area-menu = + Område
develop-layers-add-area-hint = Lägg till ett område i masken för det här lagret
develop-layers-show-mask = Visa mask
develop-layers-show-mask-hint = Färga det maskade området rött. Lager utan några ändringar visar det alltid
develop-layers-whole-photo-mask-note = Lagret ändrar hela fotot.
develop-layers-edit-mask-hint = Redigera den här masken
develop-layers-remove-hint = Ta bort
develop-layers-feather = Mjuk kant
develop-layers-edge-smoothness = Kantsläthet
develop-layers-edge-smoothness-hint = Ignorera brus och fin textur i ljusstyrke- och färgintervall
develop-layers-density = Densitet
develop-layers-invert = Invertera
develop-layers-linear-gradient-note = Dra i handtagen på fotot. Full effekt börjar vid grönt.
develop-layers-radial-gradient-note = Dra i handtagen på fotot: grönt flyttar, rött ändrar storlek, blått roterar.
develop-layers-brush-paint = Måla
develop-layers-brush-paint-hint = Lägg till i masken
develop-layers-brush-erase = Sudda
develop-layers-brush-erase-hint = Ta bort från masken (eller håll Alt medan du målar)
develop-layers-brush-clear = Rensa
develop-layers-darkest = Mörkaste
develop-layers-brightest = Ljusaste
# Also the smoothness slider of the color range in the area tools.
develop-layers-smoothness = Släthet
# Also the pick label of the color range in the area tools.
develop-layers-pick-from-photo = Välj från foto
develop-layers-pick-luminance-hint = Klicka på fotot för att välja dess ljusstyrka där
# This text came from a Rust line-continuation literal; the whitespace is
# byte-identical to the previous text.
develop-layers-subject-note = Valt efter färg. Om något saknas, rita en annan ruta med Motivverktyget eller måla med penseln.
# Also the weak note of the people mask in the people tool.
develop-layers-sky-note = Om något saknas eller är för mycket, lägg till en pensel.
develop-layers-brush-size = Storlek
develop-layers-brush-hardness = Hårdhet
develop-layers-brush-strength = Styrka
develop-layers-pen-pressure = Penntryck
develop-layers-brush-note = Dra på fotot för att måla. [ och ] ändrar storleken.

# The area tools: the color range and the canvas note of the active tool.
develop-areas-remove-color-hint = Klicka för att ta bort
develop-areas-pick-color-hint = Klicka på en färg i fotot. Shift+klick lägger till en annan färg
develop-areas-tolerance = Tolerans
# { $note } is a stable select key of the canvas note.
develop-canvas-note = { $note ->
    [camera-jpeg] Kamerans JPEG
    [before] Före
    [guides] Rita linjer längs kanter som ska vara vertikala eller horisontella
    [repair] Klicka på en fläck eller ett rött öga, eller måla över det
    [brush-dodge] Måla för att göra det ljusare. Alt tar tillbaka det
    [brush-burn] Måla för att göra det mörkare. Alt tar tillbaka det
    [brush] Måla. Alt suddar
    [linear] Dra från full effekt till där den slutar
    [radial] Dra från centrum till kanten
    [luminance] Klicka på ljusstyrkan för att välja
    [range-color] Klicka på färgen för att välja. Shift+klick lägger till en annan färg
    [hue] Klicka på en färg eller välj den i färghjulet
    [subject] Dra en ruta runt hela motivet
    [mixer-color] Klicka på färgen att ändra
    [grey] Klicka på något som ska vara grått
   *[color-chart] Flytta hörnen till de 24 färgfälten
}

# The people tool and the retouch menu. The part and retouch names that are
# stored as layer names stay raw through parts_name and Retouch::name; these
# selects are the display mapping with stable keys.
# { $part } is a stable select key of a person part.
develop-person-part-name = { $part ->
    [person] Hela personen
    [head] Huvud
    [hair] Hår
    [clothes] Kläder
    [face-skin] Ansiktshud
    [body-skin] Kroppshud
    [eyes] Ögon
    [irises] Irisar
    [eyebrows] Ögonbryn
    [lips] Läppar
   *[teeth] Tänder
}
# { $part } is a stable select key of a person part.
develop-person-part-hint = { $part ->
    [person] Med kläder och det de håller
    [head] Hår, ansikte, hattar och glasögon, utan halsen
    [hair] Även skägg, om de är långa
    [clothes] Allt de bär
    [face-skin] Utan ögon, ögonbryn och mun, till exempel för att släta ut den
    [body-skin] Hals, armar, händer och ben
    [eyes] Allt mellan ögonlocken på båda ögonen
    [irises] Den färgade delen av båda ögonen, med pupillerna
    [eyebrows] Båda ögonbrynen
    [lips] Utan insidan av munnen
   *[teeth] Insidan av en öppen mun
}
# Also the "People" menu button of the layers panel.
develop-people-name = Personer
develop-people-retouch-label = Retusch
develop-people-remove-blemishes = Ta bort fläckar
develop-people-remove-blemishes-hint = Reparera finnar och små fläckar i ansikten. Sedan kan du ändra varje reparation
develop-people-remove-red-eyes = Ta bort röda ögon
develop-people-remove-red-eyes-hint = Gör pupiller mörka som är röda från en blixt
# { $retouch } is a stable select key. The English branches are
# byte-identical to Retouch::name, which stays the stored layer name.
develop-retouch-name = { $retouch ->
    [smooth-skin] Slät hud
    [brighten-eyes] Ljusare ögon
   *[whiten-teeth] Vitare tänder
}
# { $retouch } is a stable select key, shared with develop-retouch-name. The
# smooth-skin text came from a Rust line-continuation literal; the whitespace
# is byte-identical.
develop-retouch-hint = { $retouch ->
    [smooth-skin] Lägg till ett lager som gör huden jämnare och behåller dess porer. Ändra det på fliken Detalj
    [brighten-eyes] Lägg till ett lager som gör alla ögon ljusare och tydligare
   *[whiten-teeth] Lägg till ett lager som gör tänder ljusare och mindre gula
}
develop-people-choose = Välj personer…
develop-people-choose-hint = Hitta personerna i det här fotot igen, för att bara välja några av dem
develop-people-everyone = Alla
develop-people-everyone-hint = Välj dessa delar av alla personer
develop-people-person-hint = Välj bara den här personen. Klicka på andra för att lägga till dem
# { $number } is the numeric 1-based index of the portrait.
develop-people-person-number = Person { $number }

# The node view. The window title is display-only; the window keeps the
# stable identity salt "Nodes" in node_view.rs.
develop-nodes-title = Noder
develop-nodes-photo = Foto
develop-nodes-look = Utseende
develop-nodes-result = Resultat
develop-nodes-mask = Mask
develop-nodes-drag-layer-hint = Dra det till ett annat lager för att ändra ordningen
develop-nodes-drag-mask-hint = Dra det till ett annat lager för att använda det där. Om det har en mask byts de ut
# The node summary wrappers take each part as a complete message or raw value
# in a named argument, so translations reorder the parts instead of
# assembling fragments; a single part needs no wrapper.
develop-nodes-summary-two = { $first } · { $second }
develop-nodes-summary-three = { $first } · { $second } · { $third }
# { $count } is the numeric number of layers in the group.
develop-nodes-layer-count = { $count ->
    [one] { $count } lager
   *[other] { $count } lager
}
develop-nodes-mask-empty = Tom
# { $shape } is the display name of the first mask component, formatted as a
# complete message; { $count } is the numeric number of the other ones.
develop-nodes-mask-summary = { $shape } + { $count }

# Shared selects of the layers and mask UI. The English branches are
# byte-identical to the previous Debug and literal texts.
# { $mode } is a stable select key of a blend mode.
develop-blend-mode-name = { $mode ->
    [normal] Normal
    [multiply] Multiplicera
    [screen] Skärm
    [overlay] Överlägg
    [soft-light] Mjukt ljus
    [hard-light] Hårt ljus
    [color] Färg
    [luminosity] Luminans
    [hue] Nyans
    [saturation] Mättnad
    [difference] Skillnad
    [lighter-color] Ljusare färg
   *[darker-color] Mörkare färg
}
# { $combine } is a stable select key of a mask combine mode.
develop-mask-combine-name = { $combine ->
    [add] Lägg till
    [subtract] Dra ifrån
   *[intersect] Skär
}
# { $shape } is a stable select key of a mask shape or area tool; { $parts }
# is the display name of the people parts, formatted as a complete message
# and used only by the people branch. The English branches are byte-identical
# to shape_name, which stays the stored functional name.
develop-mask-shape-name = { $shape ->
    [linear-gradient] Linjär gradient
    [radial-gradient] Radiell gradient
    [brightness-range] Ljusstyrkeintervall
    [color-range] Färgintervall
    [color-wheel] Färghjul
    [brush] Pensel
    [subject] Motiv
    [people] { $parts }
    [sky] Himmel
    [ai-subject] AI-motiv
   *[ai-sky] AI-himmel
}

# Statuses of the layers, areas, people, and nodes. Counts are numeric
# arguments with plurals or stable select keys; names are raw values.
# { $count } is the numeric number of deleted layers.
develop-status-layers-deleted = Tog bort { $count ->
    [one] { $count } lager
   *[other] { $count } lager
}
# { $count } is the numeric number of duplicated layers.
develop-status-layers-duplicated = Duplicerade { $count ->
    [one] { $count } lager
   *[other] { $count } lager
}
# { $count } is the numeric number of grouped layers.
develop-status-layers-grouped = Grupperade { $count ->
    [one] { $count } lager
   *[other] { $count } lager
}
develop-status-group-dissolved = Grupp upplöst
# { $name } is the raw name of the added layer.
develop-status-layer-added = Lade till lager: { $name }
develop-status-looking-for-subject = Letar efter motivet…
develop-status-subject-selected = Motiv valt. Förbättra det med fler rutor eller penseln
develop-status-looking-for-sky = Letar efter himlen…
develop-status-sky-selected = Himmel vald. Förbättra den med penseln
# Also the label while the people mask searches in the people tool.
develop-status-looking-for-people = Letar efter personer…
# { $found-kind } is a stable select key ("none"/"one"/"many"); { $count } is
# the numeric number of faces and is used only by the many branch.
develop-status-faces-found = { $found-kind ->
    [none] Inga ansikten hittades
    [one] Ett ansikte hittades
   *[many] { $count } ansikten hittades
}
develop-status-no-face-found = Inget ansikte hittades. Kontrollera om rätt saker är valda
# { $name } is the raw stored name of the selected parts.
develop-status-parts-selected = Valda: { $name }. Välj fler delar till höger
# { $moved-kind } is a stable select key ("exchanged"/"moved").
develop-status-mask-moved = { $moved-kind ->
    [exchanged] Bytte maskerna för båda lagren
   *[moved] Flyttade masken till det andra lagret
}

# Errors of the layers, areas, people, and nodes. Structured service and task
# errors map at the app boundary; unmapped diagnostics stay raw technical
# details after the colon, byte-identical to the old contexts.
develop-error-layers-delete = Det gick inte att ta bort lager: { $technical-details }
develop-error-layers-duplicate = Det gick inte att duplicera lager: { $technical-details }
develop-error-layers-toggle = Det gick inte att växla lager: { $technical-details }
develop-error-layers-group = Det gick inte att gruppera lager: { $technical-details }
develop-error-layers-ungroup = Det gick inte att dela upp gruppen: { $technical-details }
# Shared by the layers panel and the node view.
develop-error-layer-toggle = Det gick inte att växla lager: { $technical-details }
# Shared by the layers panel and the node view.
develop-error-layer-move = Det gick inte att flytta lager: { $technical-details }
develop-error-layer-color-tag = Det gick inte att ställa in färgetikett: { $technical-details }
develop-error-layer-thumbnail = Det gick inte att rendera lagerminiatyr: { $technical-details }
develop-error-layer-rename = Det gick inte att byta namn på lager: { $technical-details }
develop-error-layer-opacity = Det gick inte att ställa in opacitet: { $technical-details }
develop-error-layer-blend-mode = Det gick inte att ställa in blandningsläge: { $technical-details }
develop-error-layer-adjustments = Det gick inte att ändra justeringar: { $technical-details }
develop-error-mask-combine = Det gick inte att ställa in kombineringsläge: { $technical-details }
develop-error-mask-remove = Det gick inte att ta bort mask: { $technical-details }
develop-error-mask-feather = Det gick inte att ställa in mjuk kant: { $technical-details }
develop-error-mask-edge-smoothness = Det gick inte att ställa in kantsläthet: { $technical-details }
develop-error-mask-density = Det gick inte att ställa in densitet: { $technical-details }
develop-error-mask-invert = Det gick inte att invertera mask: { $technical-details }
# Shared by the layers panel, the area tools, and the people tool.
develop-error-mask-change = Det gick inte att ändra mask: { $technical-details }
develop-error-mask-clear-strokes = Det gick inte att rensa drag: { $technical-details }
develop-error-mask-add = Det gick inte att lägga till mask: { $technical-details }
develop-error-layer-add = Det gick inte att lägga till lager: { $technical-details }
develop-error-range-color-pick = Det gick inte att välja en intervallfärg: { $technical-details }
# Shared by the area tools and the people tool.
develop-error-nothing-selected = Inget valt: { $technical-details }
develop-error-nothing-changed = Inget ändrades: { $technical-details }
develop-error-mask-move = Det gick inte att flytta masken: { $technical-details }

# The crop tool. Fixed ratio names are raw numeric readouts in Rust
# ("{long} : {short}"), so only the worded ones are catalog messages.
develop-crop-ratio-label = Förhållande
develop-crop-ratio-free = Fritt
develop-crop-ratio-original = Original
develop-crop-swap = Byt
develop-crop-swap-hint = Byt bredd och höjd
develop-crop-straighten = Räta upp
develop-crop-perspective-vertical = Vertikal
develop-crop-perspective-horizontal = Horisontell
# The turn buttons keep their icons in the catalog message, so Rust does not
# assemble the icon and the word from fragments.
develop-crop-turn-left = ⟲ Vänster
develop-crop-turn-left-hint = Vrid 90° moturs
develop-crop-turn-right = ⟳ Höger
develop-crop-turn-right-hint = Vrid 90° medurs
develop-crop-flip = Vänd
develop-crop-flip-hint = Byt vänster och höger
develop-crop-reset = Återställ
develop-crop-reset-hint = Visa hela fotot som det togs
# Shared by the crop and the repair tool.
develop-done = Klar
develop-crop-done-hint = Stäng beskärningsverktyget (Enter)
develop-crop-straighten-by-lines = Räta upp efter linjer
# { $upright } is a stable select key ("level"/"vertical"/"full"). The hints
# are complete messages: the previous ", by lines that are found in it" suffix
# is part of each branch, not assembled in Rust.
develop-crop-upright-name = { $upright ->
    [level] Nivå
    [vertical] Vertikal
   *[full] Full
}
develop-crop-upright-hint = { $upright ->
    [level] Rotera bara fotot, efter linjer som hittas i det
    [vertical] Gör väggar och andra vertikala linjer parallella, efter linjer som hittas i det
   *[full] Gör vertikala och horisontella linjer parallella, efter linjer som hittas i det
}
develop-crop-draw-lines = Rita linjer
# The previous Rust line-continuation literal is byte-identical here.
develop-crop-draw-lines-hint = Rita längs kanter som ska vara vertikala eller horisontella. En linje roterar fotot. Två av samma slag korrigerar också perspektivet
develop-crop-remove-lines = Ta bort linjer
develop-crop-remove-lines-hint = Fotot behålls som det är
develop-status-crop-line-too-strong = Den här linjen skulle behöva en korrigering som är för stark
develop-status-looking-for-lines = Letar efter linjer…
develop-status-photo-straightened = Foto upprätat

# The repair tool.
develop-error-repairs-place = Det gick inte att placera reparationer: { $technical-details }
develop-error-repair-move = Det gick inte att flytta reparation: { $technical-details }
develop-error-repair-source-move = Det gick inte att flytta källa: { $technical-details }
develop-error-nothing-repaired = Inget reparerat: { $technical-details }
develop-error-repair-delete = Det gick inte att ta bort reparation: { $technical-details }
develop-status-repair-deleted = Tog bort reparation
develop-error-repair-change = Det gick inte att ändra reparation: { $technical-details }
# { $number } is the raw 1-based index of the selected repair, { $count } the
# raw total number of repairs.
develop-repair-selected = Reparation { $number } av { $count }
develop-repair-new = Nya reparationer
# { $kind } is a stable select key ("heal"/"clone"/"red-eye").
develop-repair-kind-name = { $kind ->
    [heal] Laga
    [clone] Klona
   *[red-eye] Rött öga
}
develop-repair-kind-hint = { $kind ->
    [heal] Använd strukturen från en annan del, med färgen och ljusstyrkan runt fläcken
    [clone] Kopiera en annan del som den är
   *[red-eye] Gör en röd pupill mörk. Allt annat i cirkeln behålls
}
develop-repair-size = Storlek
develop-repair-softness = Mjukhet
develop-repair-other-source = Annan källa
develop-repair-other-source-hint = Använd en annan del av fotot. Du kan också dra den vita cirkeln
# Combined with its shortcut by shortcut-hint, like the toolbar hints.
develop-repair-delete-hint = Ta bort den här reparationen
develop-repair-delete-all = Ta bort alla
develop-error-repairs-delete = Det gick inte att ta bort reparationer: { $technical-details }
# { $count } is the raw number of deleted repairs. The previous English used
# the plural for every count, also for one; that output stays byte-identical.
develop-status-repairs-deleted = Tog bort { $count } reparationer
develop-repair-note = Reparationer ändrar fotot under alla lager och justeringar.

# The repair search.
develop-repair-search-dust = Damm
develop-repair-search-sensitivity = Känslighet
develop-repair-search-dust-hint = Reparera små mörka fläckar på släta områden, till exempel i himlen
develop-repair-search-find-dust = Hitta damm
develop-repair-search-skin = Hud
# The previous Rust line-continuation literal is byte-identical here.
develop-repair-search-blemishes-hint = Reparera finnar och små fläckar i ansikten. Mörka födelsemärken behålls. Klicka på en cirkel för att ändra eller ta bort en reparation
develop-repair-search-find-blemishes = Hitta fläckar
develop-repair-search-eyes = Ögon
develop-repair-search-red-eyes-hint = Gör pupiller mörka som är röda från en blixt. För att korrigera en för hand, välj Rött öga ovan och klicka på den
develop-repair-search-find-red-eyes = Hitta röda ögon
develop-repair-search-all = Alla reparationer
develop-repair-search-copy = Kopiera
develop-repair-search-copy-hint = För andra foton med samma damm. För att klistra in i flera foton, välj dem i Biblioteket och högerklicka på ett av dem
develop-repair-search-paste = Klistra in
develop-repair-search-paste-hint = Reparera samma platser på kamerans sensor i det här fotot
develop-status-looking-for-dust = Letar efter damm…
develop-status-looking-for-blemishes = Letar efter fläckar…
develop-status-looking-for-red-eyes = Letar efter röda ögon…
develop-status-pasting-repairs = Klistrar in reparationer…
develop-status-no-repairs-to-copy = Inget att kopiera. Röda ögon finns på en annan plats i andra foton
# { $count } is the raw number of copied repairs.
develop-status-repairs-copied = { $count ->
    [one] Kopierade { $count } reparation
   *[other] Kopierade { $count } reparationer
}
develop-error-repairs-find = Det gick inte att hitta reparationer: { $technical-details }
# The search results are complete messages with raw numeric arguments, so a
# cached status renders again in another catalog. { $outside } is the raw
# number of found repairs without a source; the previous English used no noun
# for it, and that stays byte-identical.
develop-status-no-red-eyes-found = Inga röda ögon hittades
develop-status-no-red-eyes-found-with-outside = Inga röda ögon hittades. { $outside } passade inte in i det här fotot
develop-status-nothing-new-to-repair = Inget nytt att reparera
develop-status-nothing-new-to-repair-with-outside = Inget nytt att reparera. { $outside } passade inte in i det här fotot
develop-status-repairs-added = { $count ->
    [one] Lade till { $count } reparation
   *[other] Lade till { $count } reparationer
}
develop-status-repairs-added-with-outside = { $count ->
    [one] Lade till { $count } reparation. { $outside } passade inte in i det här fotot
   *[other] Lade till { $count } reparationer. { $outside } passade inte in i det här fotot
}
# { $count } is the raw number of photos to repair.
develop-status-repairing-photos = { $count ->
    [one] Reparerar { $count } foto…
   *[other] Reparerar { $count } foton…
}
# Shared by pasting into the open photo and into library photos.
develop-error-repairs-paste = Det gick inte att klistra in reparationer: { $technical-details }
# The copy report for library photos. { $changed } is the raw number of
# changed photos, { $outside } of repairs without a source, { $failed } of
# failed photos. Each combination is a complete message; the previous English
# assembled them from fragments.
develop-status-repairs-pasted = { $changed ->
    [one] Reparerade { $changed } foto
   *[other] Reparerade { $changed } foton
}
develop-status-repairs-pasted-with-outside = { $changed ->
    [one] Reparerade { $changed } foto
   *[other] Reparerade { $changed } foton
}. { $outside ->
    [one] { $outside } reparation
   *[other] { $outside } reparationer
} passade inte in
develop-status-repairs-pasted-with-failed = { $changed ->
    [one] Reparerade { $changed } foto
   *[other] Reparerade { $changed } foton
}. { $failed ->
    [one] { $failed } foto
   *[other] { $failed } foton
} misslyckades
develop-status-repairs-pasted-with-outside-and-failed = { $changed ->
    [one] Reparerade { $changed } foto
   *[other] Reparerade { $changed } foton
}. { $outside ->
    [one] { $outside } reparation
   *[other] { $outside } reparationer
} passade inte in. { $failed ->
    [one] { $failed } foto
   *[other] { $failed } foton
} misslyckades

# The canvas and its zoom. { $kind } is a stable select key ("fit"/"scale");
# { $percent } is the raw numeric readout, formatted in Rust ("{:.0}") so it
# stays byte-identical; the catalog supplies the wording around it.
develop-canvas-zoom = { $kind ->
    [fit] Anpassa { $percent }%
   *[scale] { $percent }%
}
develop-canvas-zoom-in-hint = Zooma in (rullhjul)
develop-canvas-fit-hint = Anpassa till fönster (dubbelklicka på fotot)
develop-canvas-zoom-out-hint = Zooma ut (rullhjul)
# The empty canvas reuses develop-no-photo-open for its label.
develop-canvas-choose-in-library = Välj ett i biblioteket

# The focus mode. { $name } is the raw stored filename of the shown photo.
# The separator and wording come from the catalog, not from Rust fragments.
develop-focus-opening = { $name }  ·  Öppnar…
# { $zoom } is the complete zoom message, formatted as a named argument.
develop-focus-zoom = { $name }  ·  { $zoom }
develop-focus-before = Före
develop-focus-before-hint = Visa fotot utan redigeringar
develop-focus-compare-hint = Oredigerat till vänster, redigerat till höger
# Combined with its shortcut by shortcut-hint, like the toolbar hints.
develop-focus-show-panels = Visa panelerna igen
# { $hint } is the complete shortcut hint, formatted as a named argument; the
# previous Rust concatenation appended " or Esc" to it.
develop-focus-exit = Avsluta
develop-focus-exit-hint = { $hint } eller Esc

# The focus points.
develop-focus-points-name = Fokuspunkter
develop-focus-points-hint = Visa var kameran fokuserade
develop-focus-points-unavailable = Kameran lagrade inga fokuspunkter i det här fotot

# The camera JPEG.
develop-camera-jpeg-name = Kamerans JPEG
develop-camera-jpeg-hint = Visa JPEG:en som kameran gjorde, utan dina redigeringar
develop-camera-jpeg-opening = Öppnar JPEG:en…
develop-error-camera-jpeg-cannot-show = JPEG:en kan inte visas: { $technical-details }
develop-error-camera-jpeg-show = Det gick inte att visa JPEG:en: { $technical-details }

# The loupe. The "100%" corner label is a pure numeric readout and stays raw.
develop-loupe-hint = Dra för att se en annan del eller klicka på fotot
develop-error-loupe-update = Det gick inte att uppdatera 100 %-vyn: { $technical-details }

# The filmstrip. All counts and dimensions are raw numbers.
develop-filmstrip-empty = Biblioteket visar inga foton
# { $position } is the raw 1-based position, { $count } the raw number of photos.
develop-filmstrip-position = { $position } av { $count }
# { $name } is the raw filename, { $variant } the raw copy number.
develop-filmstrip-variant = { $name }, kopia { $variant }
# { $cropped } is a stable select key ("cropped"/"neutral"); { $width } and
# { $height } are the raw pixel dimensions.
develop-filmstrip-size = { $cropped ->
    [cropped] { $width } × { $height }, beskuren
   *[neutral] { $width } × { $height }
}

# The Develop tool bar. { $tool } is a stable select key of the button name.
# Names with their own messages reuse them: People (develop-people-name),
# Before (develop-focus-before), Compare (library-compare), Undo and Redo
# (library-undo, library-redo).
develop-tool-name = { $tool ->
    [cursor] Markör
    [repair] Reparera
    [gray] Grått
    [brush] Pensel
    [linear] Linjär
    [radial] Radiell
    [brightness] Ljusstyrka
    [color] Färg
    [wheel] Hjul
    [subject] Motiv
    [dodge] Efterbelysning
    [sky] Himmel
   *[filmstrip] Filmstrip
}
# Plain help messages, combined with their shortcut by shortcut-hint.
develop-tool-cursor-help = Välj lager och dra i maskhandtag
develop-tool-repair-help = Ta bort damm, fläckar och tunna linjer
develop-tool-grey-help = Klicka på något som ska vara neutralt grått för att ställa in vitbalansen
develop-tool-dodge-help = Efterbelysning och förbelysning: måla delar av fotot ljusare eller mörkare, lite i taget
develop-tool-compare-hint = Delad vy: oredigerat till vänster, redigerat till höger. Dra i avdelaren
develop-tool-filmstrip-hint = Visa bibliotekets foton nedan
develop-tool-export-hint = Lägg det öppna fotot i exportkön
develop-tool-export-name = Exportera
develop-tool-mask-name = Mask
develop-tool-people-select-label = Välj
# Help messages with the mask suffix. { $command } is the raw formatted COMMAND
# modifier; { $shortcut } is the raw formatted key of the action. The bound and
# unbound variants are separate complete messages, so no prelocalized fragment
# is passed into another sentence. The line break after the first line is part
# of the message, byte-identical to the previous Rust "\n".
develop-tool-brush-help = Måla området som ett lager ändrar ({ $shortcut }).
    Lägger till i masken för det valda lagret. Om bakgrunden är vald skapar den ett lager ({ $command }+Z tar bort det).
develop-tool-brush-help-no-shortcut = Måla området som ett lager ändrar.
    Lägger till i masken för det valda lagret. Om bakgrunden är vald skapar den ett lager ({ $command }+Z tar bort det).
develop-tool-linear-help = Dra på fotot för en gradient från ena sidan till den andra.
    Lägger till i masken för det valda lagret. Om bakgrunden är vald skapar den ett lager ({ $command }+Z tar bort det).
develop-tool-radial-help = Dra på fotot för en rund gradient.
    Lägger till i masken för det valda lagret. Om bakgrunden är vald skapar den ett lager ({ $command }+Z tar bort det).
develop-tool-brightness-help = Klicka på fotot för att välja allt med den ljusstyrkan.
    Lägger till i masken för det valda lagret. Om bakgrunden är vald skapar den ett lager ({ $command }+Z tar bort det).
develop-tool-color-help = Klicka på fotot för att välja allt med den färgen.
    Lägger till i masken för det valda lagret. Om bakgrunden är vald skapar den ett lager ({ $command }+Z tar bort det).
develop-tool-wheel-help = Välj ett färgintervall i ett färghjul.
    Lägger till i masken för det valda lagret. Om bakgrunden är vald skapar den ett lager ({ $command }+Z tar bort det).
develop-tool-subject-help = Rita en ruta runt något för att välja det.
    Lägger till i masken för det valda lagret. Om bakgrunden är vald skapar den ett lager ({ $command }+Z tar bort det).
develop-tool-sky-help = Välj himlen, utan dess reflektioner.
    Lägger till i masken för det valda lagret. Om bakgrunden är vald skapar den ett lager ({ $command }+Z tar bort det).
develop-tool-people-help = Retuschera personer eller välj deras hår, hud, ögon eller andra delar.
    Val lägger till i masken för det valda lagret. Om bakgrunden är vald skapar den ett lager ({ $command }+Z tar bort det).
develop-tool-mask-help = Färga masken för det valda lagret röd ({ $shortcut }).
    Lager utan några ändringar visar den alltid.
develop-tool-mask-help-no-shortcut = Färga masken för det valda lagret röd.
    Lager utan några ändringar visar den alltid.

# Print module. Product names, printer names, paper and photo size names,
# units, and symbolic glyphs are not translated.
print-no-photos = Välj foton i Biblioteket eller öppna ett i Framkalla för att skriva ut.
print-photos-not-loaded = Kunde inte läsa in de valda fotona.
print-photos-to-print = Foton att skriva ut:
print-photo-number = Foto { $number }
print-save-as-pdf = Spara som PDF…
print-print = Skriv ut
print-presets-title = Förinställningar
print-my-presets = Mina förinställningar
print-save-as-preset = Spara som förinställning…
print-save-as-preset-hint = Spara de aktuella inställningarna för att använda dem igen
# { $name } is the raw preset name.
status-print-preset-deleted = Tog bort utskriftsförinställningen "{ $name }"
error-print-presets-save = Det gick inte att spara förinställningar: { $technical-details }
status-print-preset-saved = Sparade utskriftsförinställningen "{ $name }"
print-preset-new-name = Nytt namn för "{ $name }"
print-preset-name-label = Förinställningens namn
print-preset-name-taken = En annan förinställning har det här namnet
status-print-preset-renamed = Bytte namn på utskriftsförinställningen till "{ $name }"
print-printer = Skrivare
print-no-printers = Inga skrivare hittades. Spara som PDF i stället.
print-choose-printer = Välj en skrivare
print-printer-default = { $name } (standard)
print-copies = Kopior:
print-layout = Layout
print-template = Mall
print-layout-template = { $template ->
    [single-image] Enkel bild
    [contact-sheet] Kontaktkarta
   *[picture-package] Bildpaket
}
print-rotate-to-fit = Rotera för att passa
print-alignment = Justering
print-alignment-value = { $alignment ->
   *[center] Mitten
    [top-left] Överst till vänster
}
# Widget prefixes keep their trailing space inside a string literal.
print-rows-prefix = { "Rader: " }
print-columns-prefix = { "Kolumner: " }
print-spacing-prefix = { "Avstånd: " }
print-cells = Celler:
print-cell-size = { $width }×{ $height } mm
print-add-cell = + Lägg till cell
print-page = Sida
print-paper = Papper
print-paper-custom = Anpassat
print-orientation = Orientering
print-orientation-value = { $orientation ->
   *[portrait] Stående
    [landscape] Liggande
}
print-margins = Marginaler (mm):
print-margin-side = { $side ->
    [top] { "Ö " }
    [right] { "H " }
    [bottom] { "N " }
   *[left] { "V " }
}
print-output = Utdata
print-dpi-prefix = { "DPI: " }
print-sharpening = Skärpning
print-sharpening-value = { $preset ->
    [none] Ingen
    [print-glossy] Utskrift blank
    [print-matte] Utskrift matt
   *[screen] Skärm
}
print-sharpening-amount = Mängd
print-nothing-to-preview = Inget att förhandsvisa.
print-page-of = Sida { $current } av { $total }
print-guides = Stödlinjer
print-choose-printer-first = Välj en skrivare först.
print-printer-gone = Skrivaren är borta. Välj en annan.
print-file-filter-pdf = PDF
print-preset-changed-label = { "* " }{ $name }
print-preset-update = Uppdatera med aktuella inställningar
print-preset-rename-menu = Byt namn…
print-preset-changed-hint = Inställningarna ändrades sedan. Klicka för att använda förinställningen igen.
print-preset-apply-hint = Klicka för att tillämpa den här förinställningen

# Export module. Format and color space names, paths, and units are not translated.
export-format-dng = DNG (kopiera original)
export-format-unknown = Okänt
export-overwrite-policy = { $policy ->
   *[ask] Fråga
    [rename] Byt namn
    [skip] Hoppa över
    [overwrite] Skriv över
}
export-status-wait-finished = Vänta tills den aktuella exporten är klar eller stoppa den
export-status-dropped = { $count ->
    [one] { $count } foto från tidigare, utan fil ännu: inte längre i kön
   *[other] { $count } foton från tidigare, utan fil ännu: inte längre i kön
}
export-status-preset-missing = Exportförinställningen "{ $name }" för projektet finns inte längre
# { $filename } is raw. { $copy-kind } is zero or nonzero and gates the raw
# { $copy } variant number. { $project-kind } is same or different.
export-status-queued = { $filename }{ $copy-kind ->
    [zero] { "" }
   *[nonzero] , kopia { $copy }
} lades till i exportkön: { $count ->
    [one] { $count } foto
   *[other] { $count } foton
}{ $project-kind ->
    [same] { "" }
    [folder] . Projektet för det första fotot bestämmer mappen och vattenstämpeln
   *[different] . Projektet för det första fotot bestämmer vattenstämpeln
}
export-status-queued-already = { $filename }{ $copy-kind ->
    [zero] { "" }
   *[nonzero] , kopia { $copy }
} finns redan i exportkön
export-status-left-over = { $count ->
    [one] { $count } foto kvar från den senaste exporten. Rensa kön för att exportera andra
   *[other] { $count } foton kvar från den senaste exporten. Rensa kön för att exportera andra
}
export-queue-header = { $count ->
    [one] { $count } foto i kön
   *[other] { $count } foton i kön
}
export-queue-clear = Rensa
export-queue-empty = Inga foton i kön. Välj Exportera i Framkalla eller Biblioteket.
export-queue-remove-hint = Ta bort från kön. Fotot stannar i biblioteket
export-queue-photo-label-copy = { $filename }, kopia { $number }
export-action-publish = Publicera…
export-action-export-and-publish = Exportera och publicera…
export-action-publish-hint = Frågar först efter galleriet och vad besökare får göra
export-action-not-ready-hint = Lägg foton i kön och välj var de ska sparas först
export-action-export = Exportera
export-action-export-hint = Exportera fotona i kön
export-camera-jpeg = Kamerans JPEG för RAW+JPEG-par
export-camera-jpeg-publish-hint = Publicerar JPEG:en som kameran gjorde, utan dina redigeringar
export-camera-jpeg-hint = Exporterar JPEG:en som kameran gjorde, utan dina redigeringar men med alla inställningar nedan. Andra foton exporteras som vanligt.
export-camera-jpeg-disabled-hint = Kopior av originalet är alltid RAW-filen
export-watermark = Vattenstämpel
export-file = Fil
export-format = Format
export-quality = Kvalitet
export-lossless = Förlustfri
export-lossless-hint = Behåller varje pixel som den är. Filerna blir mycket större
export-bit-depth = Bittdjup
export-bit-depth-value = { $depth ->
    [bits-8] 8 bitar
   *[bits-16] 16 bitar
}
export-hdr-color-space-hint = Färgrymd: Rec. 2020, 10 bitar
export-hdr-jpeg-hint = Filen innehåller också den vanliga bilden, så den ser rätt ut överallt. Appar och skärmar med HDR visar de ljusare högdagrarna (Ultra HDR, ISO 21496-1).
export-hdr-avif-hint = Filen innehåller bara den ljusare bilden (HDR10). Appar utan HDR kan visa den för mörk eller för ljus. JPEG-filer ser rätt ut överallt.
export-hdr = HDR: högdagrar ljusare än vitt
export-hdr-disabled-hint = Välj en färgrymd i stället för din egen profil först
export-color-space = Färgrymd
export-profile = Profil…
export-profile-hint = Använd en ICC-fil för RGB eller CMYK, till exempel den från ditt tryckeri.
export-intent = Avsikt
export-intent-hint = Vad som händer med färger som inte kan skrivas ut. Perceptuell komprimerar alla färger för att göra plats för dem, och relativ färgmetrisk klipper bara av dem. Profiler utan tabeller gör alltid det senare.
export-status-cmyk-profile = Den här profilen är för CMYK. Den fungerar med JPEG- och TIFF-filer
error-export-profile = Profilen kan inte användas: { $technical-details }
export-size = Storlek
export-resize = Ändra storlek
export-enlarge-hint = Foton som är mindre än den valda storleken får nya detaljer från ett nätverk på den här datorn, upp till fyra gånger bredden. Tar sekunder för varje foto med ett grafikkort och minuter utan ett
export-enlarge-no-size = Välj en storlek för att förstora foton
export-sharpen-for = Skärp för
export-sharpen-preset = { $preset ->
    [off] Av
    [screen] Skärm
    [print-glossy] Utskrift blank
   *[print-matte] Utskrift matt
}
export-amount = Mängd
export-metadata = Metadata
export-metadata-copy-hint = En kopia av originalet behåller all dess metadata, inklusive anpassade fält och plats. Exportens metadata-val tillämpas inte.
error-export-metadata-fields = Det gick inte att lista anpassade metadatafält: { $technical-details }
export-metadata-include = Inkludera
export-metadata-choice = { $choice ->
   *[all] Alla
    [none] Inga
    [custom] Anpassade
}
export-metadata-camera = Kamera, exponering och datum
export-metadata-location = Plats (GPS)
export-metadata-description = Titel och bildtext
export-metadata-comments = Kommentarer
export-metadata-copyright = Upphovsrätt och skapare
export-metadata-keywords = Nyckelord
export-metadata-rating = Betyg och färgetikett
export-metadata-edits = Redigeringar från Lumenark
export-metadata-edits-hint = Andra kan se hur du redigerade fotot
export-metadata-custom-fields = Anpassade metadatafält
export-metadata-no-custom-fields = Det finns inga anpassade fält ännu. Du kan lägga till dem i Inställningar, på sidan Metadata.
export-metadata-select-all = Markera alla
export-metadata-select-none = Avmarkera alla
export-watermark-copy-hint = En kopia av originalet har ingen vattenstämpel.
export-watermark-project-hint = Projektet för dessa foton har sin egen vattenstämpel, som används i stället.
export-save-to = Spara till
export-destination = { $destination ->
    [folder] En mapp
    [library-folders] Mappar som i Biblioteket
   *[originals] Bredvid originalen
}
export-destination-library-folders-hint = Varje foto går in i en mapp som dess virtuella, inuti den valda mappen. Ett foto i flera virtuella mappar exporteras en gång.
export-destination-originals-hint = Varje foto går in i mappen för sitt original. Filer där ersätts aldrig.
export-if-file-exists = Om filen finns
export-folder = Mapp
export-choose-folder = Välj…
export-no-folder-chosen = Ingen mapp vald
export-only-for-project = Endast för dessa foton, eftersom deras projekt har sin egen mapp på disk.
# { $kind } is full, long-edge, width, height, or percent. { $pixels } and
# { $percent } are raw numbers; the unused one is 0.
export-resize-label = { $kind ->
    [full] Full upplösning
    [long-edge] Lång sida { $pixels } px
    [width] Bredd { $pixels } px
    [height] Höjd { $pixels } px
   *[percent] { $percent }% av storleken
}
export-own-size-long-edge = Lång sida…
export-own-size-width = Bredd…
export-own-size-height = Höjd…
export-own-size-percent = Procent…
export-resize-drag-hint-enlarged = Klicka för att ange ett nummer eller dra. Mindre foton förstoras med AI
export-resize-drag-hint-not-enlarged = Klicka för att ange ett nummer eller dra. Mindre foton förstoras inte

# Export run: photo states, progress, summaries, and errors. Paths and stored
# failure reasons are raw data and are not translated.
export-state-waiting = Väntar
export-state-not-exported = Inte exporterad
export-state-stopped-hint = Exporten stoppades
export-state-exporting = Exporterar…
export-state-exported = Exporterad
export-state-skipped-hint = Filen finns: { $path }
export-state-skipped = Överhoppad
export-state-failed = Misslyckades
export-status-exported-file = Exporterad: { $path }
export-status-skipped-file = Inte exporterad, filen finns: { $path }
# { $start } is stopped or finished. Each *-kind is zero or nonzero and gates
# its raw count argument.
export-status-summary = { $start ->
    [stopped] Export stoppad
   *[finished] Export klar
}: { $written } exporterade{ $skipped-kind ->
    [zero] { "" }
   *[nonzero] , { $skipped } överhoppade
}{ $failed-kind ->
    [zero] { "" }
   *[nonzero] , { $failed } misslyckades
}{ $remaining-kind ->
    [zero] { "" }
   *[nonzero] , { $remaining } inte exporterade
}
export-progress-photos = { $done } av { $total }
export-progress-enlarging = { $done } av { $total }, förstorar { $percent }%
error-export-failed = Export misslyckades: { $technical-details }
error-export-folder-missing = Export misslyckades: mappen { $path } hittades inte. Anslut dess enhet eller välj en annan
export-status-exporting = { $count ->
    [one] Exporterar { $count } foto…
   *[other] Exporterar { $count } foton…
}
export-stopping = Stoppar…
export-stop = Stoppa export
export-show = Visa
export-continue = Fortsätt export
export-continue-hint = Exportera resten med samma inställningar och namn
export-left-to-export = { $count ->
    [one] { $count } foto kvar att exportera
   *[other] { $count } foton kvar att exportera
}
error-export-queue-save = Det gick inte att behålla exportkön: { $technical-details }
export-stopping-after-current = Stoppar efter det aktuella fotot…
export-cancel-hint = Stoppa efter det aktuella fotot eller medan det förstoras. Filer som redan exporterats stannar
export-retry-failed = Försök igen med { $count } misslyckade
export-retry-remaining = Exportera de återstående { $count }
export-retry-hint = Utelämnar fotona som är klara. Använder inställningarna ovan

# Export presets. Preset names, watermark text, and folder paths are raw data.
export-preset-summary-camera-jpeg = JPEG för RAW+JPEG-par
export-preset-summary-enlarges = Mindre foton förstoras med AI
export-preset-summary-watermark = Vattenstämpel: { $text }
export-preset-summary-destination = { $destination ->
    [folder] Spara till: En mapp
    [library-folders] Spara till: Mappar som i Biblioteket
   *[originals] Spara till: Bredvid originalen
}
export-preset-summary-folder = Mapp: { $folder }
# Service-owned built-in Export presets use stable owner-side kinds. The raw
# persisted names and descriptions are not these display messages.
export-builtin-preset-name = { $preset ->
    [original] Original
    [instagram] Instagram
    [web] Webb
    [web-webp] Webb (WebP)
    [print] Utskrift
    [print-jpeg] Utskrift (JPEG)
    [email] E-post
   *[dng-archive] DNG (Arkiv)
}
export-builtin-preset-description = { $preset ->
    [original] Full upplösning, minimal komprimering
    [instagram] 1080px JPEG, optimerad för sociala medier
    [web] 2048px JPEG för webbgallerier
    [web-webp] 2048px WebP för moderna webbläsare
    [print] Fullupplöst 16-bitars TIFF i Adobe RGB
    [print-jpeg] Fullupplöst JPEG q95 i Adobe RGB
    [email] 1024px JPEG för delning
   *[dng-archive] Kopiera originalets RAW-fil som DNG
}
export-presets-title = Förinställningar
export-my-presets = Mina förinställningar
export-no-presets = Inga ännu. Välj inställningarna till höger och spara dem.
export-save-as-preset = Spara som förinställning…
export-save-as-preset-hint = Spara inställningarna till höger för att använda dem igen
status-export-preset-deleted = Tog bort exportförinställningen "{ $name }"
error-export-presets-save = Det gick inte att spara förinställningar: { $technical-details }
status-export-preset-saved = Sparade exportförinställningen "{ $name }"
export-preset-new-name = Nytt namn för "{ $name }"
export-preset-name-label = Förinställningens namn
export-preset-destination-hover = { $destination ->
    [folder] En mapp
    [library-folders] Mappar som i Biblioteket
   *[originals] Bredvid originalen
}: { $folder }
export-preset-include-destination = Inkludera var den sparas
export-preset-name-taken = En annan förinställning har det här namnet
status-export-preset-renamed = Bytte namn på exportförinställningen till "{ $name }"
error-export-preset-rename = Det gick inte att byta namn på förinställningen: { $technical-details }
export-preset-update = Uppdatera med aktuella inställningar
export-preset-rename-menu = Byt namn…
export-preset-changed-label = { "* " }{ $name }
export-preset-changed-hint = Inställningarna ändrades sedan. Klicka för att använda förinställningen igen.

# Galleries and publishing. Gallery names, Hub addresses, links, dates, and
# watermark text are raw data and are not translated.
gallery-link-end = { $end ->
    [week] Om 7 dagar
    [month] Om 30 dagar
    [three-months] Om 90 dagar
    [year] Om ett år
   *[date] På ett datum
}
gallery-visitors-may = Besökare får
gallery-rights = { $rights ->
   *[view] Visa
    [comment] Kommentera
    [comment-and-rate] Kommentera och betygsätta
}
gallery-rights-view-hint = Se fotona. Ingen kan redigera dem.
gallery-rights-comment-hint = Se fotona och skriva kommentarer. Ingen kan redigera dem.
gallery-rights-comment-and-rate-hint = Se fotona, skriva kommentarer och ge stjärnor och färgmarkeringar. Ingen kan redigera dem.
gallery-bring-back = Ta tillbaka till Lumenark
gallery-bring-back-comments = Kommentarer
gallery-bring-back-comments-disabled = Besökare får inte kommentera
gallery-bring-back-ratings = Stjärnor och färger
gallery-bring-back-ratings-disabled = Besökare får inte betygsätta
gallery-link-ends = Länken slutar
# The order of year, month, and day must stay.
gallery-date-hint = ÅÅÅÅ-MM-DD
gallery-date-invalid = Ange en dag i framtiden, som 2027-01-31
gallery-publish-heading = { $count ->
    [one] Publicera { $count } foto
   *[other] Publicera { $count } foton
}
gallery-watermark-value = ”{ $text }”
gallery-watermark-none = Inget. Besökare kan ladda ner bilderna utan en
gallery-publish = Publicera
gallery-publish-disabled-hint = Ange ett namn och slutet för länken först
gallery-section = Galleri
gallery-new-gallery = Nytt galleri
gallery-name = Namn
gallery-name-hint = Besökare ser det
gallery-send-with = Skicka med fotona
gallery-send-with-hint = Allt annat stannar på den här datorn. Detta kan inte ändras senare.
gallery-metadata-title = Titel
gallery-metadata-caption = Bildtext
gallery-metadata-capture-time = Fotograferingstid
gallery-metadata-camera = Kamera och exponering
gallery-metadata-copyright = Skapare och upphovsrätt
gallery-metadata-copyright-hint = Inuti bilderna. Galleriet visar det inte
gallery-metadata-location = Plats
gallery-metadata-location-hint = Besökare kan se var fotona togs
# { $rights } is a stable key: view, comment, or comment-and-rate. { $end } is
# the raw formatted end date.
gallery-existing-terms = Besökare får: { $rights ->
    [view] Visa
    [comment] Kommentera
   *[comment-and-rate] Kommentera och betygsätta
}. Länken slutar den { $end }.
gallery-existing-location-shown = Det här galleriet visar platsen för sina foton.
gallery-existing-location-not-shown = Det här galleriet visar inte platsen för sina foton.
gallery-existing-photos-hint = Foton som redan finns i det här galleriet får sin nya bild och behåller kommentarerna. Titlar och annan metadata behålls som de publicerades.
gallery-estimate-now = Du kan fortsätta arbeta medan fotona skickas.
gallery-estimate-minutes = { $minutes ->
    [one] Detta tar ungefär en minut om Hubben har den vanliga gränsen för förfrågningar. Du kan fortsätta arbeta och stänga Lumenark. Det fortsätter vid nästa start.
   *[other] Detta tar ungefär { $minutes } minuter om Hubben har den vanliga gränsen för förfrågningar. Du kan fortsätta arbeta och stänga Lumenark. Det fortsätter vid nästa start.
}
gallery-export-to = Exportera till
gallery-export-to-choice = { $choice ->
   *[files] Filer
    [gallery] Galleri
    [both] Båda
}
gallery-show-galleries = Visa gallerier
gallery-pictures = Galleribilder
gallery-colors-hint = Färger är sRGB. Original skickas aldrig till ett galleri.
gallery-status-watermark-location = Vattenstämpeln finns i modulen Exportera till höger
error-gallery-edits-save = Fotona publicerades inte, eftersom redigeringar inte kan sparas: { $technical-details }
gallery-status-connect-hub = Anslut till en Lumenark Hub först
error-gallery-publish = Fotona publicerades inte: { $technical-details }
status-gallery-added = { $count ->
    [one] { $count } foto
   *[other] { $count } foton
} lades till i galleriet ”{ $name }”

# Gallery window. Dates and server addresses are raw data.
gallery-state-publishing = { $count ->
    [one] Publicerar, { $count } foto kvar
   *[other] Publicerar, { $count } foton kvar
}
gallery-state-not-finished = Inte klar
gallery-state-ended = Länken avslutades
gallery-state-link-ended-on = Länken slutade den { $end }
gallery-state-link-works-until = Länken fungerar till { $end }
# { $photos } and { $feedback } are raw counts. { $rights } is a stable key:
# view, comment, or comment-and-rate. { $feedback-kind } is zero or nonzero.
gallery-row-summary = { $photos ->
    [one] { $photos } foto
   *[other] { $photos } foton
} · Besökare får: { $rights ->
    [view] Visa
    [comment] Kommentera
   *[comment-and-rate] Kommentera och betygsätta
}{ $feedback-kind ->
    [zero] { "" }
   *[nonzero] { " · " }{ $feedback ->
        [one] En kommentar eller ett betyg
       *[other] { $feedback } kommentarer och betyg
    }
}
gallery-copy-link = Kopiera länk
gallery-open = Öppna
gallery-stop-publishing = Sluta publicera
gallery-continue = Fortsätt
gallery-change-terms = Ändra…
gallery-change-terms-hint = Vad besökare får göra och när länken slutar
gallery-change-terms-disabled-hint = Möjligt när länken finns
gallery-end-link = Avsluta länk…
gallery-give-up = Ge upp…
gallery-hide-photos = Dölj foton
gallery-photos = Foton
gallery-retry-failed = Försök igen med { $count } misslyckade
gallery-retry-hint = Använder de aktuella redigeringarna
gallery-take-out = Ta ut…
gallery-take-out-disabled-hint = Sluta publicera först
gallery-status-ended = Galleriet avslutades. Besökare kan inte öppna det längre
error-gallery-store-change = Det gick inte att lagra en ändring av ett galleri: { $technical-details }
gallery-window-title = Gallerier
gallery-no-galleries = Inga gallerier ännu.
gallery-no-galleries-hint = Välj ”Galleri” i modulen Exportera för att publicera foton.
gallery-on-server = På { $server }
gallery-other-computers = Från andra datorer
gallery-other-computers-hint = Deras namn, länkar och foton är bara kända där.
gallery-share-dates = Skapad den { $created }, slutar den { $ends }
gallery-question-end-title = Avsluta ”{ $name }”?
gallery-question-end-body = Besökare kan inte öppna galleriet längre. Detta kan inte ångras, men du kan publicera fotona igen med en ny länk.
gallery-question-end-accept = Avsluta
gallery-question-end-share-title = Avsluta den här länken?
gallery-question-end-share-body = Besökare kan inte öppna galleriet längre. Detta kan inte ångras.
gallery-question-end-share-accept = Avsluta länk
gallery-question-take-out-title = Ta ut det här fotot ur galleriet?
gallery-question-take-out-body = Besökare ser det inte längre. Fotot stannar i ditt bibliotek.
gallery-question-take-out-accept = Ta ut
gallery-change-title = Ändra galleriet

# Publishing notices, progress, and errors. Gallery names and Hub reasons are
# raw data.
publishing-notice-published = ”{ $name }” är publicerat
publishing-notice-not-finished = ”{ $name }” är inte klart
error-galleries-read = Det gick inte att läsa gallerierna: { $technical-details }
error-gallery-read = Det gick inte att läsa ett galleri: { $technical-details }
error-publishing-failed = Publicering misslyckades: { $technical-details }
error-publishing-stop = Det gick inte att sluta publicera: { $technical-details }
error-publishing-pause-backup = Det gick inte att pausa gallerierna för säkerhetskopian: { $technical-details }
publishing-stop-hint = Du kan fortsätta senare, under ”Gallerier” i menyn
publishing-progress = { $done } av { $total }
publishing-continues-in = Fortsätter om { $seconds } s
publishing-publishing = Publicerar
publishing-hide-message = Dölj det här meddelandet

# Shared shell controls and Settings child pages in this increment.
action-reset = Återställ
action-export = Exportera…
action-import = Importera…
# { $name } is the freshly rendered section title, not a cached fragment.
section-reset-hint = Ångra ändringarna i { $name }
settings-name-label = Namn

# Appearance and theme settings. Theme names, paths, and file values are raw data.
theme-title = Tema
theme-save-as = Spara som…
theme-save-as-hint = Spara det aktuella utseendet under ett namn
# { $name } is the raw built-in or user theme name.
theme-reset-hint = Gå tillbaka till ”{ $name }”
theme-update = Uppdatera
# { $name } is the raw built-in or user theme name.
theme-update-hint = Spara det aktuella utseendet i ”{ $name }”
theme-rename = Byt namn…
theme-delete-hint = Det aktuella utseendet behålls
theme-export-hint = Spara det aktuella utseendet som en fil för en annan dator
theme-import-hint = Lägg till ett tema från en fil och använd det
theme-name-hint = Namn
theme-save-anyway = Spara ändå
theme-name-disabled-hint = Välj ett namn som inget annat tema har
theme-faint-warning = ⚠ Viss text är för svag för att läsas lätt. Se listan nedan.
# { $name } is the raw built-in or user theme name.
status-theme-saved = Sparade temat ”{ $name }”
# { $name } is the raw new theme name.
status-theme-renamed = Bytte namn på temat till ”{ $name }”
# { $name } is the raw deleted theme name.
status-theme-deleted = Tog bort temat ”{ $name }”
error-themes-save = Det gick inte att spara temana: { $technical-details }
# { $path } is the raw export destination.
status-theme-exported = Exporterade till { $path }
error-theme-export = Det gick inte att exportera temat: { $technical-details }
error-theme-import = Det gick inte att importera temat: { $technical-details }
# { $name } is the raw imported theme name.
status-theme-imported = Importerade temat ”{ $name }”
theme-file-filter = Teman
theme-accent-color = Accentfärg
theme-choose-color-hint = Välj vilken färg som helst
theme-other-color = Annan
theme-around-photo = Runt fotot
theme-around-photo-hint = Bara grått, eftersom en ton skulle ändra hur du ser färgerna
theme-spacing = Avstånd
# { $density } is a stable select key, not display text.
theme-density = { $density ->
    [comfortable] Bekväm
   *[compact] Kompakt
}
theme-text-size = Textstorlek
# { $size } is the raw base-10 percentage, without locale-specific grouping.
theme-text-size-value = { $size } %
# { $key } is the technical platform modifier token.
theme-text-size-shortcut = Eller tryck på { $key } med +, − eller 0
theme-legibility = Läsbarhet
# { $ratio } is pre-rounded by the app to preserve the legacy display exactly.
theme-contrast-ratio = { $ratio } till 1
theme-contrast-good = Bra
theme-contrast-too-faint = ⚠ För svag
theme-contrast-minimum = Kontrasten bör vara minst 4,5 till 1.
# { $accent } is a stable service descriptor key, not display text.
theme-accent-name = { $accent ->
    [orange] Orange
    [yellow] Gul
    [green] Grön
    [teal] Teal
    [blue] Blå
    [violet] Violett
   *[pink] Rosa
}
# { $gray } is a stable app descriptor key, not display text.
theme-gray-name = { $gray ->
    [black] Svart
    [near-black] Nästan svart
    [dark-gray] Mörkgrå
    [middle-gray] Mellangrå
    [light-gray] Ljusgrå
   *[white] Vit
}
# { $contrast } is a stable service descriptor key, not display text.
theme-contrast-name = { $contrast ->
    [text-on-panels] Text på paneler
    [secondary-text-on-panels] Sekundär text på paneler
    [accent-on-panels] Accentfärg på paneler
   *[text-on-accent] Text på accentfärgen
}

# Custom metadata fields and templates. Names, namespaces, and values are raw data.
custom-fields-description = Fält för information som inte har någon annan plats, som en klient eller ett jobbnummer. Fyll i dem bredvid fotona i Biblioteket. De ingår också i XMP-sidovagnar och i exporter med all metadata.
custom-fields-library-unavailable = Biblioteket är inte tillgängligt.
custom-field-new-name-hint = Namn på ett nytt fält
custom-field-delete-hint = Ta bort det här fältet
custom-field-delete-disabled-hint = Foton eller mallar använder det här fältet eller gjorde det en gång. Du kan bara byta namn på det.
custom-field-not-used = Inte använt
# { $source } is the raw field namespace.
custom-field-not-used-from-source = Inte använt, från { $source }
# { $count } is numeric and { $source } is the raw field namespace.
custom-field-used-from-source = { $count ->
    [one] { $count } foto
   *[other] { $count } foton
}, från { $source }
# { $id } is the raw stable custom-field identifier in a diagnostic.
error-custom-field-not-found = Anpassat fält hittades inte i katalogen: { $id }
# { $id } is the raw stable custom-field identifier in a diagnostic.
error-custom-field-in-use = Anpassat fält används fortfarande av värden eller mallar: { $id }
# { $id } is the raw stable custom-template identifier in a diagnostic.
error-custom-template-not-found = Mall för anpassad metadata hittades inte i katalogen: { $id }
# { $name } is the raw conflicting custom-metadata name.
error-custom-metadata-name-exists = Namnet på anpassad metadata { $name } används redan här
# Raw inner diagnostic from the structured invalid-metadata variant.
error-custom-metadata-invalid = Ogiltig anpassad metadata: { $technical-details }
# Compatibility for an unstructured error; the complete value is raw details.
error-custom-metadata-raw = { $technical-details }
custom-templates-description = Texter som ofta är desamma, som de för en klient. Använd en mall bredvid fotona i Biblioteket eller när du importerar foton. Den ersätter aldrig ett värde.
custom-templates-add-field-first = Lägg till ett anpassat fält först.
custom-template-name-hint = Klient X
custom-template-value-hint = Inte ifyllt
custom-template-save = Spara mall
custom-template-save-disabled-hint = Ange ett namn och en text för minst ett fält
custom-template-edit = Redigera…
custom-template-edit-hint = Ändra den här mallen. Foton behåller sina värden
custom-template-delete-hint = Ta bort den här mallen. Foton behåller sina värden
custom-template-new = Ny mall…

# Collaboration name editing. The persisted fallback attribution stays raw.
collaboration-name-description = Visningsnamnet som nya kommentarer signeras med. Att ändra det ändrar inte befintliga kommentarer. Namnet är lokalt för den här användaren och datorn; inställningsprofiler och exporterade profilfiler innehåller det inte. Om du ansluter en Lumenark Hub ser andra det här namnet där.
collaboration-name-title = Namn för nya kommentarer
collaboration-save-name = Spara namn
collaboration-reset-os-name = Återställ till OS-namn
collaboration-reset-os-name-hint = Använd namnet på den här datorns användarkonto igen
status-collaboration-name-os = Namnet är OS-kontots namn igen
status-collaboration-name-saved = Samarbetsnamnet är sparat
collaboration-name-error-empty = Ogiltig kommentar: en kommentarsförfattare kan inte vara tom
# { $max } is the raw Unicode-scalar limit from the core validation rule.
collaboration-name-error-too-long = Ogiltig kommentar: en kommentarsförfattare kan inte överskrida { $max } tecken
collaboration-name-error-control = Ogiltig kommentar: en kommentarsförfattare innehåller ett tecken som inte stöds

# Shortcut settings. Action/category/context arguments are stable select keys.
# { $action } is a stable ShortcutAction key, never a translated label.
shortcut-action-name = { $action ->
    [undo] Ångra
    [redo] Gör om
    [copy-adjustments] Kopiera justeringar
    [paste-adjustments] Klistra in justeringar
    [new-layer] Nytt lager
    [group-layers] Gruppera lager
    [ungroup-layers] Dela upp lager
    [duplicate-layer] Duplicera lager
    [toggle-layer] Visa eller dölj lager
    [brush-size-down] Penselstorlek ner
    [brush-size-up] Penselstorlek upp
    [previous-photo] Föregående foto
    [next-photo] Nästa foto
    [show-before] Visa före
    [toggle-compare] Jämför före och efter
    [toggle-filmstrip] Filmstrip
    [toggle-mask-overlay] Masköverlägg
    [toggle-focus-points] Fokuspunkter
    [show-camera-jpeg] Kamerans JPEG
    [toggle-focus-mode] Fokusläge
    [toggle-second-window] Andra fönstret
    [tool-cursor] Markörverktyg
    [tool-crop] Beskärningsverktyg
    [tool-brush] Penselverktyg
    [tool-dodge-burn] Efterbelysning och förbelysning
    [tool-repair] Reparationsverktyg
    [tool-grey] Välj neutralt grått
    [show-grid] Rutnät
    [show-loupe] Lupp
    [compare-photos] Jämför två foton
    [select-all] Markera alla foton
    [open-photo] Öppna foto
    [rating-0] Betyg: inga stjärnor
    [rating-1] Betyg: 1 stjärna
    [rating-2] Betyg: 2 stjärnor
    [rating-3] Betyg: 3 stjärnor
    [rating-4] Betyg: 4 stjärnor
    [rating-5] Betyg: 5 stjärnor
    [flag-pick] Flagga: välj
    [flag-reject] Flagga: rata
    [flag-none] Flagga: ingen
    [label-red] Etikett: röd
    [label-orange] Etikett: orange
    [label-yellow] Etikett: gul
    [label-green] Etikett: grön
    [label-blue] Etikett: blå
    [label-purple] Etikett: lila
    [label-magenta] Etikett: magenta
    [capture] Ta ett foto med kameran
    [delete] Ta bort (lager, reparation eller foto)
    [cancel] Avbryt eller stäng
    [import] Importera foton
    [export] Exportera foton
   *[settings] Inställningar
}
# { $category } is a stable ShortcutCategory key, never a translated label.
shortcut-category-name = { $category ->
    [general] Allmänt
    [library] Bibliotek
    [rating-flags-labels] Betyg, flaggor och etiketter
    [edit] Redigera
    [tools] Verktyg
    [layers] Lager
   *[view] Visa
}
# { $context } is a stable shortcut-context key.
shortcut-context = { $context ->
    [library] i Biblioteket
    [develop] i Framkalla
   *[everywhere] { "" }
}
shortcut-search = Sök
shortcut-reset-all = Återställ alla
shortcut-export-hint = Spara kortkommandona som en fil för en annan dator
shortcut-same-key-hint = Samma tangent kan göra olika saker i Biblioteket och i Framkalla.
shortcut-nothing-found = Inget hittat
shortcut-press-key = Tryck på en tangent…
shortcut-no-key = Ingen tangent
shortcut-no-binding = Ingen
shortcut-choose-key-hint = Klicka för att välja en annan tangent
# { $names } is rendered on demand from neutral actions by complete list messages.
shortcut-conflict-also-used = Används också för { $names }
# { $binding } is a technical key token; { $names } is a freshly rendered list.
shortcut-conflict-description = { $binding } används redan för { $names }.
# { $names } is rendered on demand from neutral actions by complete list messages.
shortcut-conflict-take-hint = Då finns det ingen tangent för { $names }
# { $action } is the freshly rendered action label.
shortcut-conflict-take = Använd den för ”{ $action }”
shortcut-choose-another-key = Välj en annan tangent
# One quoted action name; { $name } is freshly rendered, not cached.
shortcut-list-one = ”{ $name }”
# Two quoted action names; both values are freshly rendered, not cached.
shortcut-list-two = ”{ $first }” och ”{ $second }”
# A complete recursive list message; { $rest } is rendered on demand, not cached.
shortcut-list-many = ”{ $first }” och { $rest }
shortcut-file-filter = Kortkommandon
# { $path } is the raw export destination.
status-shortcuts-exported = Exporterade till { $path }
error-shortcuts-export = Det gick inte att exportera kortkommandona: { $technical-details }
status-shortcuts-imported = Importerade kortkommandona
error-shortcuts-import = Det gick inte att importera kortkommandona: { $technical-details }

# Screen colors on the Settings Color page. Color-space names (sRGB, Display
# P3, Adobe RGB), ICC file names, physical screen names, and screen IDs are
# raw technical values and never translated. { $kind } is a stable app-side key.
settings-screen-colors-automatic = Automatisk
settings-screen-colors-hint = Färgerna din skärm kan visa
settings-screen-colors-profile-button = Profil…
settings-screen-colors-profile-hint = Använd profilen för en kalibrerad skärm (ICC-fil)
settings-screen-colors-each-screen = Varje skärm har sitt eget val. För en annan, flytta Lumenarks fönster dit först.
settings-screen-colors-note = { $kind ->
    [from-display-p3] macOS konverterar färgerna för var och en av dina skärmar, så det finns inget att välja. Den får dem i Display P3, som innehåller fler färger än sRGB.
    [from-srgb-macos] macOS konverterar färgerna för var och en av dina skärmar, så det finns inget att välja.
    [from-srgb] HDR eller automatisk färghantering är på för den här skärmen, så Windows konverterar färgerna. Ditt eget val används igen när båda är av.
    [own-choice] Detta är ditt eget val, oavsett vad som är inställt i systemet.
    [probably-from-srgb] Ditt skrivbord konverterar färgerna för skärmen och förväntar sig sRGB. Välj bara något annat om du vet att ditt inte gör det.
    [no-profile] Ingen färgprofil är inställd för den här skärmen i systemet, så sRGB används.
    [unusable] Färgprofilen som är inställd i systemet kan inte användas, så sRGB används.
   *[system-profile] Färgprofilen som är inställd för den här skärmen i systemet används.
}

# High dynamic range of a window. "HDR", "nits", "DisplayHDR 600", and version
# numbers are technical tokens. { $kind } is a stable app-side key; { $peak }
# is the raw base-10 brightness in nits; { $headroom } is pre-rounded by the
# app to preserve the legacy display exactly.
screens-hdr-button-name = HDR
screens-hdr-show-highlights = Visa högdagrar ljusare än vitt
screens-hdr-problem = { $kind ->
    [no-brighter] Den här skärmen visar inget ljusare än vitt.
    [off-windows] Den här skärmen har ingen HDR, eller så är den av i Windows inställningar, under System > Skärm.
    [needs-wayland] På Linux behöver detta ett skrivbord med Wayland, till exempel GNOME 48 eller KDE Plasma 6.3 och senare.
    [desktop-unsupported] Ditt skrivbord stöder inte detta. Det behöver GNOME 48 eller KDE Plasma 6.3 och senare.
    [driver-too-old] HDR är av för den här skärmen, eller så är drivrutinen för grafikkortet för gammal. Det behöver Mesa 25.1 och senare, eller en ny från NVIDIA.
   *[off-system] HDR är av i systemets inställningar, under Skärmar, eller så har skärmen ingen.
}
screens-hdr-peak-label = Ljusaste högdagrar på skärmen
screens-hdr-peak-unknown = Okänd
screens-hdr-peak-nits = { $peak } nits
screens-hdr-peak-hint = Ditt skrivbord talar inte om detta. Det finns i skärmens tekniska data, till exempel 600 för DisplayHDR 600.
screens-hdr-headroom-note = Högdagrar är upp till { $headroom } gånger så ljusa som vitt. Softproofs, miniatyrer och filer för vanliga skärmar har inga ljusare högdagrar.

# The color profile of a screen. { $technical-details } is the raw, untranslated
# diagnostic of the image or operating-system library.
error-screen-color-profile = Skärmens färgprofil kan inte användas: { $technical-details }

# The screen of the second window. Screen names, connectors, and pixel sizes
# are raw values; the app owns only their presentation. { $screen } is the raw
# label of a screen, { $name } and { $connector } its raw name and connector,
# and { $width }/{ $height } raw pixel counts without locale grouping.
screens-second-screen-desktop = Där skrivbordet placerar den
screens-second-screen-missing = { $screen }, inte ansluten
screens-second-screen-label = { $name } ({ $connector })
screens-second-screen-size = { $screen }, { $width } × { $height }
screens-second-screen-hint = Fönstret fyller den här skärmen när det öppnas
status-second-screen-disconnected = Skärmen för det andra fönstret kopplades från

# The second window. The button label reuses library-second-window and the
# empty canvas reuses develop-no-photo-open. The product name in the titles is
# not translated; { $filename } is the raw file name of the open photo, and
# { $technical-details } a raw, untranslated diagnostic. The dash in the titles
# is an en dash with a space on each side, as before.
screens-second-window-button-hint = Visa fotot i ett fönster för en annan skärm
screens-second-window-title-photo = { $filename } – Lumenark
screens-second-window-title-no-photo = Andra fönstret – Lumenark
error-second-window-update = Det gick inte att uppdatera det andra fönstret: { $technical-details }
screens-second-window-full-screen-hint = Utan ram
screens-second-window-full-screen = Helskärm
screens-second-window-leave-full-screen = Lämna helskärm

# Pen pressure and the Settings Pen page. { $use } is a stable PressureUse
# key; the services crate keeps only its neutral English name, and the app
# maps the key to this message at its boundary. Device and tablet names stay
# raw.
pen-pressure-use = { $use ->
    [nothing] Inget
    [size] Storlek
    [strength] Styrka
   *[both] Storlek och styrka
}
pen-pressure-use-hint = Vad som ändras när du trycker hårdare med pennan. Färdiga drag behålls som de är.
pen-settings-brush-title = Pensel
pen-settings-pressure-changes = Tryck ändrar
pen-settings-feel = Känsla
pen-settings-feel-soft = Mjuk
pen-settings-feel-firm = Fast
pen-settings-feel-hint = Hur hårt du måste trycka. Dubbelklicka för mitten.
pen-settings-smallest-size = Minsta storlek
pen-settings-smallest-size-hint = Penselns storlek med mycket lätt tryck
pen-settings-smallest-size-disabled = Tryck ändrar inte storleken
pen-settings-smallest-strength = Minsta styrka
pen-settings-smallest-strength-hint = Penselns styrka med mycket lätt tryck
pen-settings-smallest-strength-disabled = Tryck ändrar inte styrkan
pen-settings-smooth-strokes = Släta drag
pen-settings-smooth-strokes-hint = Jämnar ut en skakig hand. Linjen följer pennan senare.
pen-settings-try-title = Prova pennan
pen-settings-second-window-title = Andra fönstret
pen-settings-touch-title = Touch
pen-settings-fingers-move = Fingrar flyttar och zoomar fotot
pen-settings-fingers-move-hint = Annars målar de. Handflatan ignoreras medan en penna används.
pen-settings-found-tablets-title = Hittade surfplattor
pen-settings-tablet-keys-title = Tangenter och ratt på surfplattan

# The tablets and the current pen state. { $platform } is a stable key:
# windows, macos, or other. Device names are raw. { $capabilities } is a
# stable key of the reported capability set, in the fixed order pressure,
# tilt, eraser. { $button } is a stable PenButton key. The held-button
# messages are complete, so Rust never joins translated fragments; there are
# at most three buttons.
pen-no-tablets-help = { $platform ->
    [windows] Inga surfplattor hittades. Pennor fungerar som en mus på Windows; tryck behöver "Windows Ink" i surfplattans drivrutin.
    [macos] Inga surfplattor hittades. På macOS kan Lumenark inte läsa pennor ännu; de fungerar som en mus.
   *[other] Inga surfplattor hittades. På Wayland måste skrivbordet stöda surfplatte-protokollet. På X11 fungerar pennor som en mus. Om skrivbordet inte visar någon surfplatta i sina inställningar kan drivrutinen presentera pennan som en mus.
}
pen-device-capabilities = { $capabilities ->
    [none] inga funktioner rapporterade
    [pressure] tryck
    [tilt] lutning
    [eraser] suddgummi
    [pressure-tilt] tryck, lutning
    [pressure-eraser] tryck, suddgummi
    [tilt-eraser] lutning, suddgummi
   *[pressure-tilt-eraser] tryck, lutning, suddgummi
}
pen-now-label = Penna nu:
pen-now-away = borta
pen-now-tip = spets
pen-now-eraser = suddgummi
pen-button-name = { $button ->
    [tip] Spets
    [lower] Nedre knapp
   *[upper] Övre knapp
}
pen-now-buttons-one = ({ $first })
pen-now-buttons-two = ({ $first }, { $second })
pen-now-buttons-three = ({ $first }, { $second }, { $third })

# The field to try the pen. { $percent } is pre-formatted in Rust to preserve
# the legacy display exactly, without locale grouping. { $platform } is a
# stable key: windows, macos, or other.
pen-trial-draw-here = Rita här. Inget foto ändras.
pen-trial-clear = Rensa
pen-trial-pressure = Tryck { $percent } %
pen-trial-no-pressure = Inget tryck hittat
pen-no-pressure-help = { $platform ->
    [windows] Detta var en mus eller en penna utan tryck. För en penna, slå på "Windows Ink" i surfplattans drivrutins inställningar.
    [macos] På macOS kan Lumenark inte läsa pennors tryck ännu.
   *[other] Detta var en mus eller en penna utan tryck. Lumenark läser trycket på Wayland, inte på X11 ännu. Om skrivbordet inte visar någon surfplatta i sina inställningar kan drivrutinen presentera pennan som en mus.
}

# The tablet toolbar of the second window. { $tools } is a stable TabletTools
# key. The repair, undo, redo, and full-screen hints reuse
# develop-tool-repair-help, library-undo, library-redo, and
# screens-second-window-full-screen (same concept and exact English).
pen-tablet-tools = { $tools ->
    [with-pen] När en penna används där
    [always] Alltid
   *[never] Aldrig
}
pen-tablet-move-photo-hint = Flytta fotot
pen-tablet-brush-hint = Måla lagrets mask
pen-tablet-erase-hint = Sudda från masken
pen-tablet-slider-size = Storlek
pen-tablet-slider-strength = Styrka
pen-tablet-mask-hint = Färga masken för det valda lagret röd

# The second-window settings on the Pen page. Screen names stay raw.
pen-second-window-description = Visar samma foto, för en surfplatta med en skärm eller någon annan. Skrivbordet måste utöka huvudskärmen, inte spegla den.
pen-second-window-screen = Skärm
pen-second-window-tools = Verktyg
pen-second-window-tools-hint = Pensel, suddgummi och reparation i det andra fönstret
pen-second-window-side-label = Verktygens sida
pen-second-window-side-left = Vänster
pen-second-window-side-right = Höger
pen-second-window-open-with-app = Öppna den med appen om skärmen är ansluten
pen-second-window-open-with-app-disabled = Välj en skärm först
pen-second-window-show-pen = Visa pennan i huvudfönstret också
pen-second-window-main-follows = Huvudfönstret visar samma del av fotot
pen-second-window-main-follows-hint = Zoomning och flyttning i det andra fönstret gör samma sak i huvudfönstret
pen-second-window-close = Stäng det andra fönstret
pen-second-window-open = Öppna det andra fönstret

# The keys and dials of a tablet. Tablet names are raw and stay the
# serialization keys; only their display labels are app-owned. { $use } is a
# stable DialUse key. { $platform } is a stable key: linux or other. { $kind }
# is a stable DialKind key: dial, ring, or strip. { $number } is pre-formatted
# in Rust to preserve the legacy display exactly.
pen-dial-use = { $use ->
    [nothing] Inget
    [brush-size] Penselstorlek
    [brush-strength] Penselstyrka
    [zoom] Zoom
    [photos] Nästa och föregående foto
   *[history] Gör om och ångra
}
pen-no-keys-help = { $platform ->
    [linux] Skrivbordet rapporterar inga tangenter eller ratt. Det gör det på Wayland för surfplattor som det känner till, så länge de inte har någon annan användning i dess inställningar. Om en drivrutin skickar kortkommandon för dem, välj dessa i drivrutinen och slå upp eller ändra dem här:
   *[other] På det här systemet skickar surfplattans drivrutin kortkommandon för dess tangenter och ratt. Välj dessa i drivrutinen och slå upp eller ändra dem här:
}
pen-tablet-keys-shortcuts-button = Kortkommandon…
pen-tablet-keys-hint = Tryck på en tangent eller vrid ratten för att hitta den här. Under tiden gör de inget annat.
pen-tablet-fallback-name = Surfplatta
pen-dial-kind-name = { $kind ->
    [dial] Ratt
    [ring] Ring
   *[strip] List
}
pen-dial-kind-name-numbered = { $kind ->
    [dial] Ratt { $number }
    [ring] Ring { $number }
   *[strip] List { $number }
}
pen-key-name = Tangent { $number }
pen-key-action-nothing = Inget

# AI capabilities and provider settings. Display keys are stable app-side
# values and are deliberately different from routing/serde keys. Product names,
# endpoints, model names, and provider origins remain raw values.
ai-capability-name = { $capability ->
    [denoise] Brusreducering
    [sharpen] Skärpa
    [super-resolution] Superupplösning
    [subject-masking] Motivmaskning
    [sky-masking] Himmelmaskning
    [background-masking] Bakgrundsmaskning
    [auto-tagging] Automatisk taggning
    [culling-assist] Urvalsassistans
    [content-aware-remove] Innehållsmedveten borttagning
    [natural-language-edit] Redigering med naturligt språk
   *[other] { $capability }
}
ai-feature-suggest-keywords = Föreslå nyckelord
ai-provider-choice = { $provider ->
    [ollama-local] Med Ollama
    [mistral-cloud] Med Mistral AI ☁
    [claude-cloud] Med Anthropic Claude ☁
    [openai-compatible] Med en annan server (OpenAI-kompatibel) ☁
   *[other] { $provider }
}
ai-provider-off = Av
ai-settings-empty-hint = Föreslagna nyckelord läggs till med ”Föreslå nyckelord” i Biblioteket.
ai-introduction-ollama = Ollama är en gratis app som kör AI-modeller på din dator. Installera den från ollama.com och sedan en modell som kan se foton, som llava.
ai-introduction-mistral = Du behöver ett konto hos Mistral AI, ett företag i Frankrike, och en API-nyckel från console.mistral.ai. Mistral AI kan debitera dig för varje foto.
ai-introduction-anthropic = Du behöver ett konto hos Anthropic, ett företag i USA, och en API-nyckel från platform.claude.com. Anthropic debiterar dig för varje foto. Modellen claude-haiku-5-5 kostar mycket mindre än standard.
ai-introduction-openai-compatible = OpenAI och många andra leverantörer, och också program för din egen dator som LM Studio. De flesta leverantörer behöver en API-nyckel och debiterar dig för varje foto.
ai-settings-address = Adress
ai-settings-model = Modell
ai-settings-endpoint-hint = Som https://api.openai.com/v1
ai-settings-model-hint = En modell som kan se foton
ai-permission-local = Foton stannar på den här datorn.
ai-permission-remote = ☁ Foton skickas till { $server }
ai-permission-explanation = Endast när du ber om nyckelord eller en assistent som du tillåter nedan. De är förminskade kopior utan plats och annan metadata. Leverantören bestämmer hur länge den behåller dem.
ai-permission-allow = Tillåt att skicka foton dit
ai-permission-assistants = Assistenter får också skicka foton dit
ai-permission-assistants-hint = För assistenter som du anslutit under Assistenter. De väljer fotona och leverantören kan debitera dig för varje
ai-api-key-label = API-nyckel
ai-api-key-temporary = ✔ Behålls tills du stänger Lumenark
ai-api-key-keychain = ✔ I den här datorns nyckelring
ai-api-key-remove = Ta bort nyckel
ai-api-key-save = Spara nyckel
ai-check-connection = Kontrollera anslutning
ai-check-no-photo-hint = Skickar inget foto
# Complete health presentation. App-owned health prose is selected by stable
# keys; raw fallback diagnostics, model names, statuses, and installed-model
# lists remain named raw values. The healthy branch owns the check and space.
ai-check-health = { $works-kind ->
    [healthy] { "✔ " }
   *[unavailable] { "" }
}{ $health-kind ->
    [ready] Redo att använda modellen { $model }
    [reachable-unknown] { $provider } kan nås men säger inte om den har { $model }
    [model-missing] { $provider } har inte modellen { $model }
    [model-cannot-see] Modellen { $model } kan inte se foton
    [ollama-status] Ollama returnerade status { $status }
    [ollama-missing] Ollama har inte modellen { $model }. Installera den med: ollama pull { $model }{"\u000A"}Installerade modeller: { $installed-kind ->
        [none] inga
       *[present] { $installed }
    }
   *[raw] { $technical-details }
}
ai-choose-provider-first = Välj först hur nyckelord ska föreslås i inställningarna
ai-allow-photos-first = Tillåt först att skicka foton till leverantören i inställningarna
ai-no-catalog-open = Ingen katalog öppen
# The problem is rendered from its own stable source on every rebuild.
ai-keywords-provider-error = Nyckelord kan inte föreslås: { $problem-kind ->
    [none] { "" }
   *[present] { $problem }
}
ai-key-remove-failed = API-nyckeln kunde inte tas bort från nyckelringen: { $kind ->
    [missing] API-nyckeln finns inte på den här datorn. Ange den igen i inställningarna
    [locked] Den här datorns nyckelring är låst eller inte tillgänglig
    [not-working] Den här datorns nyckelring fungerar inte
   *[raw] { $technical-details }
}
# Stable app-owned configuration and keychain failures.
ai-config-enter-address = Ange adressen först
ai-config-invalid-address = Detta är ingen adress
ai-config-invalid-endpoint = { $endpoint } är ingen adress
ai-config-enter-model = Ange namnet på en modell som kan se foton
ai-config-invalid-model = Detta är inte namnet på en modell
ai-config-enter-api-key = Ange din API-nyckel först
ai-config-insecure-api-key-address = Adressen måste börja med https://, eftersom andra annars kunde läsa API-nyckeln
ai-config-invalid-api-key-characters = API-nyckeln innehåller ogiltiga tecken
ai-config-provider-not-set-up = Leverantören { $provider } är inte inställd
ai-keychain-missing = API-nyckeln finns inte på den här datorn. Ange den igen i inställningarna
ai-keychain-locked = Den här datorns nyckelring är låst eller inte tillgänglig
ai-keychain-not-working = Den här datorns nyckelring fungerar inte
ai-keychain-raw = { $technical-details }
ai-error-no-photo = Det finns inget foto
# Complete hosted/Ollama operation errors. App-owned wrappers are selected by
# stable operation keys. Provider/reqwest payloads stay raw technical details;
# optional-detail punctuation and all other wording belong to this message.
ai-operation-error = { $kind ->
    [timeout] { $server } svarade inte i tid
    [unreachable] { $server } kan inte nås. Kontrollera adressen och internetanslutningen
    [too-much-data] { $server } skickade för mycket data
    [no-usable-answer] { $provider } skickade inget användbart svar
    [declined] { $provider } nekade detta foto
    [key-required] { $provider } behöver en API-nyckel. Ange den i inställningarna
    [key-rejected] { $provider } accepterar inte API-nyckeln. Kontrollera den i inställningarna
    [no-credit] Ditt konto hos { $provider } har ingen kredit{ $detail-kind ->
        [none] { "" }
       *[present] { ": " }{ $technical-details }
    }
    [not-allowed] { $provider } tillåter inte detta med din API-nyckel{ $detail-kind ->
        [none] { "" }
       *[present] { ": " }{ $technical-details }
    }
    [model-or-address-wrong] { $provider } har inte modellen { $model } eller så är adressen fel{ $detail-kind ->
        [none] { "" }
       *[present] { ": " }{ $technical-details }
    }
    [too-many-requests] { $provider } fick för många förfrågningar eller så är din kredit slut{ $detail-kind ->
        [none] { "" }
       *[present] { ": " }{ $technical-details }
    }
    [moved] { $provider } har flyttat. Ange dess nya adress i inställningarna
    [server-problem] { $provider } har ett problem just nu ({ $status }){ $detail-kind ->
        [none] { "" }
       *[present] { ": " }{ $technical-details }
    }
    [rejected-photo] { $provider } nekade fotot ({ $status }){ $detail-kind ->
        [none] { "" }
       *[present] { ": " }{ $technical-details }
    }
    [ollama-health-unreachable] Kan inte nå Ollama på { $endpoint }. Installera det från ollama.com och starta det
    [ollama-health-invalid-response] Ogiltigt svar från Ollama: { $technical-details }
    [ollama-generate-unreachable] Det gick inte att nå Ollama på { $endpoint }: { $technical-details }. Körs `ollama serve`?
    [ollama-model-missing] Ollama-fel { $status }: { $technical-details }
    [ollama-provider-status] Ollama-fel { $status }: { $technical-details }
    [ollama-invalid-json] Ogiltig JSON från Ollama: { $technical-details }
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
ai-error-unsupported-capability = leverantör '{ $provider }' stöder inte funktionen { $capability ->
    [denoise] Brusreducering
    [sharpen] Skärpa
    [super-resolution] Superupplösning
    [subject-masking] Motivmaskning
    [sky-masking] Himmelmaskning
    [background-masking] Bakgrundsmaskning
    [auto-tagging] Automatisk taggning
    [culling-assist] Urvalsassistans
    [content-aware-remove] Innehållsmedveten borttagning
    [natural-language-edit] Redigering med naturligt språk
   *[other] { $capability }
}
ai-error-no-keywords = Svaret har inga nyckelord
ai-error-cancelled = åtgärd avbruten
ai-error-no-provider = ingen leverantör tilldelad för funktionen { $capability ->
    [denoise] Brusreducering
    [sharpen] Skärpa
    [super-resolution] Superupplösning
    [subject-masking] Motivmaskning
    [sky-masking] Himmelmaskning
    [background-masking] Bakgrundsmaskning
    [auto-tagging] Automatisk taggning
    [culling-assist] Urvalsassistans
    [content-aware-remove] Innehållsmedveten borttagning
    [natural-language-edit] Redigering med naturligt språk
   *[other] { $capability }
}

# AI auto-tagging. The summary is one complete message: Rust supplies stable
# presence keys and numeric operands, never translated fragments or punctuation.
ai-keyword-wait = Vänta på de andra fotona eller sluta leta efter nyckelord
ai-keyword-start = Letar efter nyckelord för { $count ->
    [one] { $count } foto
   *[other] { $count } foton
} med { $provider }…
ai-tag-summary = { $tagged-kind ->
    [zero] Inga nyckelord lades till
   *[nonzero] Lade till nyckelord till { $tagged ->
        [one] { $tagged } foto
       *[other] { $tagged } foton
    }
}{ $stopped-kind ->
    [stopped] , och stoppade innan alla { $total } var klara
   *[running] { "" }
}{ $problem-kind ->
    [none] { "" }
   *[present] . { $failed ->
        [one] { $failed } foto
       *[other] { $failed } foton
    } misslyckades: { $problem }
}
ai-keyword-progress-hint = Letar efter nyckelord med { $provider }
ai-keyword-progress-count = { $done } av { $total }
ai-keyword-cloud-provider = ☁ { $provider }
ai-keyword-cloud-hint = Foton skickas till { $server }

# The assistant audit-log window. Known tool and outcome keys are app-owned;
# unknown tool names and detail payloads stay raw MCP/audit contract data.
assistant-log-window-title = Ändringar av assistenter
assistant-log-description = Vad assistenter gjorde i det här biblioteket, de senaste först. Redigeringar av ett foto kan ångras i Framkalla.
assistant-log-read-error = Det gick inte att läsa ändringarna: { $technical-details }
assistant-log-empty = Assistenter har inte ändrat något ännu
assistant-log-only-last = Endast de senaste { $count } visas.
assistant-log-title = { $tool ->
    [rating] Betyg
    [color-label] Färgetikett
    [flag] Flagga
    [keywords] Nyckelord
    [new-folder] Ny mapp
    [custom-fields] Anpassade fält
    [preset] Förinställning
    [new-layer] Nytt lager
    [layer] Lager
    [import-started] Import startad
    [import-stopped] Import stoppad
    [import-ended] Import avslutad
    [asked-for-keywords] Bad om nyckelord
    [ai-keywords] AI-nyckelord
    [ai-denoise] AI-brusreducering
    [server-settings] Serverns inställningar
   *[other] { $tool }
}
assistant-log-title-value = { $tool ->
    [rating] Betyg: { $value }
    [color-label] Färgetikett: { $value }
    [flag] Flagga: { $value }
    [keywords] Nyckelord: { $value }
    [new-folder] Ny mapp: { $value }
    [preset] Förinställning: { $value }
    [new-layer] Nytt lager: { $value }
    [layer] Lager: { $value }
    [import-started] Import startad: { $value }
    [import-ended] Import avslutad: { $value }
    [asked-for-keywords] Bad om nyckelord: { $value }
    [ai-keywords] AI-nyckelord: { $value }
    [ai-denoise] AI-brusreducering: { $value }
   *[other] { $tool }: { $value }
}
assistant-log-outcome = { $outcome ->
    [started] Inte klar ännu
    [partial] Bara en del av den fungerade
    [error] Misslyckades
    [rejected] Nekad, inget ändrades
    [unknown] Avbruten, den kan ha ändrat något
   *[other] { $outcome }
}
assistant-log-photos-more = { $count ->
    [one] { $count } foto eller fler
   *[other] { $count } foton eller fler
}
assistant-log-show = Visa
assistant-log-show-hint = Välj dessa foton i Biblioteket
assistant-log-disabled-import = Slutför importen eller jämförelsen först
assistant-log-disabled-missing = Biblioteket har inte dessa foton längre
assistant-log-no-photos = Inga foton
assistant-log-details = { $tool}{ "\u000A" }{ $detail }

# Lumenark Hub settings, connection, setup, and recovery. Raw server addresses,
# versions, computer names, dates, codes, and unstructured diagnostics stay raw
# named values. Stable select keys are app-side values, never English text.
hub-settings-title = Lumenark Hub
hub-settings-description = En server som du eller någon du känner driver, för gallerier och delade projekt. Lumenark fungerar fullt ut utan den.
hub-settings-toggle = Använd en Lumenark Hub
hub-status-waiting = Väntar på Hubben…
hub-field-server = Server
hub-field-port = Port
hub-address-https-hint = Lumenark ansluter med HTTPS. Lämna porten tom om du inte vet den.
hub-button-connect = Anslut
hub-setup-found = ✔ Hittade Hub { $version }. Hur vill du ansluta den här datorn?
hub-setup-kind-first = Hubben är ny
hub-setup-kind-add = Jag har en annan dator
hub-setup-kind-join = Jag blev inbjuden
hub-setup-kind-recover = Jag förlorade mina datorer
hub-setup-desc-first = Detta blir Hubbens första dator. Du får en återställningskod som du behöver behålla på ett säkert ställe.
hub-setup-desc-add = Öppna den här sidan på en dator som redan är ansluten, välj ”Lägg till en dator” och ange koden här. Den här datorn får då alla dina rättigheter.
hub-setup-desc-join = Ange koden som någon gav dig för deras projekt. Koder fungerar en gång och i 15 minuter.
hub-setup-desc-recover = Ange din återställningskod. Alla dina andra datorer förlorar sin åtkomst. Koden fungerar bara en gång och du får en ny.
hub-field-recovery-code = Återställningskod
hub-field-code = Kod
hub-field-computer-name = Den här datorns namn
hub-field-your-name = Ditt namn
hub-field-your-name-hint = Andra ser det
hub-button-set-up = Ställ in Hubben
hub-button-connect-computer = Anslut den här datorn
hub-button-join-project = Gå med i projektet
hub-button-recover = Återställ åtkomst
hub-connected-server = Server: { $server }
hub-button-change-server = Ändra…
hub-status-connected = ✔ Ansluten, version { $version }
hub-guest-description = Den här Hubben tillhör någon annan. Du kan delta i deras projekt men inte dela dina egna eller publicera gallerier.
hub-computers-guest = Dina datorer med åtkomst:
hub-computers-owner = Datorer med åtkomst:
hub-computer-since = sedan { $date }
hub-computer-this = Den här datorn
hub-warning-lost-code = Du har ingen återställningskod som fungerar, eftersom Hubbens svar med den gick förlorat. Skapa en ny så att du inte förlorar din åtkomst.
hub-button-add-computer = Lägg till en dator
hub-button-add-computer-hint = För en annan person, dela ett projekt och bjud in dem där
hub-button-new-recovery-code = Ny återställningskod…
hub-button-new-recovery-code-hint = Om du inte hittar din eller någon annan har sett den
hub-button-disconnect = Koppla från den här datorn
hub-button-disconnect-local = Koppla från utan att tala om det för Hubben
hub-button-disconnect-local-hint = Tar bort nyckeln från den här datorn. Hubben listar fortfarande datorn tills du tar bort den på en annan
hub-pairing-code-label = Ange den här koden på den andra datorn:
hub-pairing-code-expiry = Den fungerar en gång och i { $minutes } minuter till.
hub-pairing-code-warning = Endast för dina egna datorer: den som har den här koden får alla dina rättigheter.
hub-question-remove-title = Ta bort ”{ $name }”?
hub-question-remove-text = Den förlorar sin åtkomst till Hubben omedelbart. Dess foton och redigeringar stannar på den.
hub-question-disconnect-title = Koppla från den här datorn?
# The only-kind select owns the conditional sentence and its leading space.
hub-question-disconnect-text = Den här datorn förlorar sin åtkomst till Hubben. Dina foton och redigeringar stannar här.{ $only-kind ->
    [only] { " " }Det är den enda datorn med åtkomst, så du kan bara komma tillbaka med återställningskoden.
   *[other] { "" }
}
hub-question-change-server-title = Ändra servern?
hub-question-change-server-text = En annan server behöver sin egen inställning och delade projekt slutar synkronisera. Den här datorn behåller sin åtkomst till den aktuella. Om du inte vill det, koppla från den först.
hub-question-new-recovery-code-title = Skapa en ny återställningskod?
hub-question-new-recovery-code-text = Den du har nu slutar fungera omedelbart. Alla datorer behåller sin åtkomst.
hub-button-disconnect-confirm = Koppla från
hub-button-create-confirm = Skapa
hub-recovery-code-title = Spara din återställningskod
hub-recovery-code-description = Om du någonsin förlorar alla dina datorer är den här koden det enda sättet tillbaka till din Hubb. Tidigare fungerar inte längre. Den visas inte igen och Lumenark lagrar den inte.
hub-recovery-code-saved-toggle = Jag sparade koden på ett säkert ställe
hub-button-done = Klar
hub-status-disconnected = Den här datorn är frånkopplad från Hubben
hub-status-disconnected-removal = Frånkopplad. Ta bort den här datorn från listan på en annan också
hub-status-connected-success = Den här datorn är ansluten till Hubben
# Problem wrappers. The inner problem is rendered fresh from its own stable
# source on every display, never cached as a prelocalized fragment.
hub-problem-uncertain-setup = { $problem }. Det kan ha fungerat ändå, så försök igen
hub-problem-name-not-saved = Hubben fick inte ditt namn. Spara det igen. { $problem }
hub-problem-key-refused-access-lost = Hubben accepterar inte den här datorns nyckel längre. Anslut den igen. Dina foton och redigeringar finns fortfarande här

# Structured HubError variants mapped at the app boundary. String payloads are
# classified by their production origin, never by matching English display
# text. Raw payloads stay technical details.
# kind is a stable AddressProblem key; server and host are raw values.
hub-error-address = { $kind ->
    [empty] Ange serverns adress
    [invalid] ”{ $server }” är inte adressen till en server
    [has-credentials] Adressen får inte innehålla ett användarnamn eller lösenord
    [has-extra] Ange bara servern, som { $host }, utan det som kommer efter
    [needs-https] Lumenark ansluter bara med HTTPS, eftersom andra i nätverket annars kunde läsa nyckeln. Hubben behöver ett certifikat
    [invalid-port] Porten måste vara från 1 till 65535
   *[other] { $kind }
}
# kind is a stable ConnectionProblem key; server is the raw origin.
hub-error-connection = { $kind ->
    [disconnected] { $server } avslutade anslutningen
    [certificate] Den här datorn litar inte på certifikatet från { $server }. Installera certifikatet i operativsystemet eller kontrollera adressen
    [timeout] { $server } svarade inte i tid
    [unreachable] { $server } kan inte nås. Kontrollera adressen och anslutningen
   *[raw] { $technical-details }
}
hub-error-not-a-hub = Det finns ingen Lumenark Hub på { $server }. Kontrollera adressen och porten
hub-error-hub-is-newer = Den här Hubben är för ny för den här versionen av Lumenark. Uppdatera Lumenark (Hubb { $version })
hub-error-hub-is-older = Den här Hubben är för gammal för den här versionen av Lumenark. Uppdatera Hubben (Hubb { $version })
hub-error-key-refused = Hubben accepterar inte den här datorns nyckel längre. Anslut den igen
hub-error-already-set-up = Den här Hubben är redan inställd. Lägg till den här datorn med en kod från en ansluten
hub-error-invalid-code = Koden är fel, har använts eller har gått ut. Be om en ny
hub-error-not-allowed = Du har inte behörighet att göra detta. Fråga Hubbens ägare
hub-error-needs-https = Hubben accepterar inte anslutningar utan HTTPS
hub-error-busy = Hubben fick för många förfrågningar. Försök igen om { $seconds } sekunder
hub-error-not-found = Hubben har inte detta längre
hub-error-access-ended = Du har inte längre åtkomst till det här projektet
hub-error-not-ready = Filen finns inte i Hubben ännu
hub-error-too-large = Hubben accepterar inte filer av den här storleken
hub-error-refused = Hubben kunde inte göra detta: { $technical-details }
hub-error-hub = Hubben har ett problem: { $technical-details }
hub-error-local = { $technical-details }

# App-owned Plugin window and effect chrome. Plugin manifest and parameter
# values are raw named arguments, never text for the catalog to translate.
plugin-settings-hint = Plugin lägger till effekter som du använder som lager. De kan inte läsa dina filer eller använda nätverket.
plugin-install = Installera…
plugin-install-hint = Välj en .wasm-fil
plugin-none-installed = Inga plugin är installerade.
# name is the raw file name; technical-details is the raw file diagnostic.
plugin-file-problem = { $name }: { $technical-details }
# name is the raw manifest name supplied by the plugin.
plugin-status-installed = Installerade pluginet ”{ $name }”
plugin-status-updated = Uppdaterade pluginet ”{ $name }”
plugin-effect-menu = Effekt
plugin-effect-menu-empty = Effekter kommer från plugin
# technical-details is the raw effect diagnostic, not a translated fragment.
plugin-effect-warning = Den här effekten fungerar inte: { $technical-details }. Fotot visas utan den. För att exportera fotot, dölj det här lagret.
# name and id are the raw saved effect name and plugin ID.
plugin-effect-missing = { $name } ({ $id })
plugin-error-change-effect = Det gick inte att ändra effekten: { $technical-details }
plugin-enabled-hint = Om pluginet kan användas
plugin-remove-confirmation = Foton med den här effekten visas då utan den. De kan bara exporteras om lagret är dolt.
plugin-remove-confirm = Ta bort plugin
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
plugin-error-not-a-plugin = Pluginet kan inte användas: detta är inte ett plugin för Lumenark
plugin-error-manifest = Pluginet kan inte användas: beskrivningen av pluginet är fel: { $technical-details }
plugin-error-too-new = Pluginet kan inte användas: pluginet behöver en nyare version av Lumenark
plugin-error-access = Pluginet kan inte användas: pluginet vill ha åtkomst till något som Lumenark inte tillåter: { $technical-details }
plugin-error-incomplete = Pluginet kan inte användas: pluginet är ofullständigt: { $technical-details }
plugin-error-damaged = Pluginet kan inte användas: pluginet är skadat: { $technical-details }
plugin-error-too-slow = Pluginet kan inte användas: pluginet tog för lång tid
plugin-error-stopped = Pluginet kan inte användas: pluginet stoppade med ett fel: { $technical-details }

# UI-displayed CatalogError variants. { $path } and { $name } are raw values;
# { $found } and { $supported } are pre-formatted numbers; { $technical-details }
# is the raw, untranslated diagnostic payload of a mixed variant. Only variants
# with a verified mapper-routed UI display path are mapped; AlreadyExists,
# InUse, Io, and Audit keep the raw fallback. The five custom-metadata variants
# stay owned by the custom-metadata messages. CatalogError::Edits(CoreError)
# messages bake in the "Cannot read or write edits: " wrapper prefix.
error-catalog-database = Databasfel: { $technical-details }
error-catalog-not-found = Katalogen hittades inte på sökvägen: { $path }
error-catalog-unsupported-version = Katalogschemaversion { $found } är nyare än version { $supported } som stöds
error-catalog-name-exists = Namnet { $name } används redan här
error-catalog-entry-not-found = Mapp eller nyckelord hittades inte i katalogen
error-catalog-inside-itself = Inget kan flyttas in i sig självt
error-catalog-smart-folder = En smart mapp innehåller fotona som matchar dess regel, inget annat
error-catalog-project-nesting = Ett projekt måste stanna på toppnivån, det kan inte flyttas in i en mapp
error-catalog-rule = Kan inte läsa eller skriva regeln för en smart mapp: { $technical-details }
error-catalog-invalid-keyword = Ett nyckelord behöver ett namn utan /
error-catalog-damaged = Katalogen är skadad: { $technical-details }
error-catalog-invalid-comment = Ogiltig kommentar: { $technical-details }
error-catalog-edits-serialization = Kan inte läsa eller skriva redigeringar: Serialiseringsfel: { $technical-details }
error-catalog-edits-unsupported-edit-version = Kan inte läsa eller skriva redigeringar: Redigeringar använder formatversion { $found }, men den här appen stöder upp till { $supported }
error-catalog-edits-unsupported-capture-time-version = Kan inte läsa eller skriva redigeringar: Detaljer för fotograferingstid använder version { $found }, men den här appen stöder { $supported }
error-catalog-edits-invalid-capture-time-details = Kan inte läsa eller skriva redigeringar: Ogiltiga detaljer för fotograferingstid: { $technical-details }

# UI-displayed CoreError variants arriving through ServiceError::Template(CoreError).
# These messages bake in the "The template cannot be used: " wrapper prefix.
# Only Serialization and UnsupportedEditVersion have verified mapper-routed UI
# paths (layer_templates.rs:339, :429, :492); all other inner variants keep the
# raw fallback.
error-template-serialization = Mallen kan inte användas: Serialiseringsfel: { $technical-details }
error-template-unsupported-edit-version = Mallen kan inte användas: Redigeringar använder formatversion { $found }, men den här appen stöder upp till { $supported }

# Layer-template file problems. problem-kind selects the branch; problem-index,
# problem-name-debug (Rust {:?} format), problem-version, problem-expected,
# mask-kind, mask-width, and mask-height are raw payloads; technical-details is
# the raw wrapped diagnostic. The wrapper prefix "The template file cannot be
# used: " matches the previous ServiceError Display. The problem() prefix
# "template {index} {name:?}: " is baked into each applicable branch,
# byte-identical to the previous flattened strings.
error-template-file = Mallfilen kan inte användas: { $problem-kind ->
    [no-templates-to-export] det finns inga mallar att exportera
    [export-serialization] { $technical-details }
    [import-json-parse] { $technical-details }
    [import-deserialization] { $technical-details }
    [not-json-object] filen är inget JSON-objekt
    [no-valid-format] filen har inget giltigt format
    [wrong-file-kind] det är en annan sorts fil
    [no-valid-version] filen har ingen giltig version
    [unsupported-version] lagermallfilversion { $problem-version } stöds inte; förväntad { $problem-expected }
    [no-template-array] filen har ingen mallarray
    [no-templates] filen innehåller inga mallar
    [template-not-object] mall { $problem-index } är inget JSON-objekt
    [template-unknown-fields] mall { $problem-index } har okända eller saknade fält
    [name-empty-or-whitespace] mall { $problem-index } { $problem-name-debug }: namnet är tomt eller har omgivande blanksteg
    [source-size-invalid] mall { $problem-index } { $problem-name-debug }: källstorleken måste vara ändlig och positiv
    [mask-image] mall { $problem-index } { $problem-name-debug }: { $mask-kind ->
        [no-image] en motivmask har ingen bild
        [not-an-object] en motivmaskbild är inget objekt
        [no-valid-width] en motivmask har ingen giltig bredd
        [no-valid-height] en motivmask har ingen giltig höjd
        [invalid-dimensions] ogiltiga motivmaskdimensioner { $mask-width }×{ $mask-height }
        [no-valid-runs] en motivmask har inga giltiga körningar
        [incomplete-run] en motivmask har en ofullständig körning
        [invalid-value] en motivmask har ett ogiltigt värde
        [invalid-run-length] en motivmask har en ogiltig körningslängd
        [too-large] en motivmask är för stor
        [runs-dont-match-dimensions] en motivmasks körningar matchar inte dess dimensioner
        [expanded-masks-too-large] de expanderade maskerna är för stora
        [expanded-masks-exceed-limit] de expanderade motivmaskerna överskrider 64 MiB
       *[mask-image-raw] { $technical-details }
    }
    [edit-graph-parse] mall { $problem-index } { $problem-name-debug }: { $technical-details }
    [settings-outside-layers] mall { $problem-index } { $problem-name-debug }: redigeringsgrafen innehåller inställningar utanför lagerstacken
    [no-layers] mall { $problem-index } { $problem-name-debug }: mallen innehåller inga lager
    [layer-count-mismatch] mall { $problem-index } { $problem-name-debug }: lagerantalet matchar inte dess redigeringsgraf
    [edit-graph-validation] mall { $problem-index } { $problem-name-debug }: { $technical-details }
   *[template-file-raw] { $technical-details }
}
error-look-file = ”{ $name }” kan inte användas: { $technical-details }
error-lens-profile-file = ”{ $name }” kan inte användas som objektivprofil: { $technical-details }
error-invalid-parameter = Ogiltig parameter: { $technical-details }

# UI-displayed ImageError variants. Paths, format/operation names, and
# pre-formatted numbers are values. { $technical-details } is the raw,
# untranslated diagnostic payload of a mixed variant; it is identified as
# technical details and is never claimed as translated. Only variants with a
# verified mapper-routed UI display path are mapped; internal/log-only/MCP-only
# diagnostics keep the raw fallback. error-image-raw is displayed through the
# ServiceError::Merge delegation (MergeError::Image first-phase);
# ServiceError::Image does not display Raw directly today.
error-image-decode = Det gick inte att avkoda bilden vid { $path }: { $technical-details }
error-image-heif = Det gick inte att öppna { $path }: { $technical-details }
error-image-codec = Det gick inte att { $operation } { $format } vid { $path }: { $technical-details }
error-image-unsupported-format = Bildformat som inte stöds: { $format }
error-image-lens-correction = Objektivkorrigeringen ligger utanför det stödda numeriska intervallet
error-image-io = IO-fel: { $technical-details }
error-image-invalid-dimensions = Ogiltiga bilddimensioner: { $width }x{ $height }
error-image-raw = Det gick inte att läsa RAW-filen { $path }: { $technical-details }

# UI-displayed MergeError variants. { $name } is the file name only, with the
# same file_name fallback as the previous Display (merge.rs:101-103), so the
# output stays byte-identical. { $technical-details } is the raw, untranslated
# diagnostic payload of a mixed variant. Only variants with a verified
# mapper-routed UI display path are mapped; Cancelled keeps the raw fallback
# because the app guard at merge_window.rs:210-212 discards the error when the
# same progress object is cancelled and shows library-status-merging-stopped
# instead. MergeError::Image delegates to the ImageError messages above.
error-merge-count = Välj från 2 till { $count } foton
error-merge-not-raw = Endast RAW-foton kan slås samman. { $name } är inget
error-merge-other-camera = { $name } kommer från en annan kamera
error-merge-other-size = { $name } har en annan storlek
error-merge-unknown-exposure = { $name } anger inte hur den exponerades
error-merge-other-scene = { $name } visar något annat än de andra fotona
error-merge-same-exposure = Fotona har samma exponering
error-merge-other-focal-length = { $name } togs med en annan brännvidd
error-merge-no-overlap = { $name } överlappar inte tillräckligt med de andra fotona
error-merge-moved = Fotona passar inte ihop. Kameran kan ha flyttats till en annan plats mellan dem
error-merge-write = Det sammanslagna fotot kunde inte sparas: { $technical-details }

library-error-received-not-deleted = { $count ->
    [one] { $count } foto
   *[other] { $count } foton
} kunde inte tas bort och stannar i biblioteket: { $problem-kind ->
    [refresh-failed] Filer flyttades, men uppdateringen av biblioteket misslyckades: { $technical-details }
    [recheck-photo-failed] Kunde inte kontrollera fotot igen före bearbetning: { $technical-details }
    [changed-before-processing] Katalogen eller filerna ändrades före bearbetning. Dess poster behölls; försök papperskorgsåtgärden igen
    [catalog-changed-during-move] Katalogen ändrades medan filer flyttades. Dess poster behölls; inga fler filer flyttades
    [recheck-catalog-failed] Kunde inte kontrollera katalogen igen medan filer flyttades: { $technical-details }. Dess poster behölls; inga fler filer flyttades
    [move-failed] Kunde inte flytta { $problem-path } till papperskorgen: { $technical-details }
    [catalog-changed-retry] Katalogen ändrades medan filer flyttades. Dess poster behölls; försök papperskorgsåtgärden igen
    [catalog-remove-failed] Filer flyttades till papperskorgen, men borttagningen av katalogposterna misslyckades: { $technical-details }
    [same-file-as-companion] Originalet och dess följeslagare är samma fil
    [compare-companion-failed] Kunde inte jämföra originalet och dess följeslagare: { $technical-details }
    [inspect-sidecars-failed] Kunde inte inspektera sidovagnar för { $problem-path }: { $technical-details }
    [sidecar-cataloged-as-photo] Sidovagn { $problem-path } är också katalogiserad som foto { $problem-other }
    [check-sidecar-cataloged-failed] Kunde inte kontrollera om sidovagn { $problem-path } är katalogiserad: { $technical-details }
    [check-sidecar-ownership-failed] Kunde inte kontrollera sidovagnsägarskap för { $problem-path }: { $technical-details }
    [sidecar-shared] Sidovagn { $problem-path } används också av { $problem-other }; välj varje foto som delar den
    [file-shared] { $problem-path } används också av { $problem-other } (katalog-ID { $problem-catalog-id }). Välj varje virtuell kopia och referens innan du flyttar den till papperskorgen
    [not-regular-file] { $problem-path } är inte en vanlig fil
    [file-missing] { $problem-path } saknas
    [file-inaccessible] { $problem-path } kan inte nås: { $technical-details }
    [check-shared-failed] Kunde inte kontrollera om { $problem-path } är delad: { $technical-details }
    [duplicate-path-in-plan] { $problem-path } har mer än en sökväg i borttagningsplanen; ingen fil flyttades för de berörda enheterna
    [same-file-check-failed] Kunde inte kontrollera om { $problem-path } och { $problem-other } är samma fil: { $technical-details }; ingen fil flyttades för de berörda enheterna
   *[raw] { $technical-details }
}
library-sign-trash-problem = Någon tog bort foton för alla, men { $problem-kind ->
    [refresh-failed] Filer flyttades, men uppdateringen av biblioteket misslyckades: { $technical-details }
    [recheck-photo-failed] Kunde inte kontrollera fotot igen före bearbetning: { $technical-details }
    [changed-before-processing] Katalogen eller filerna ändrades före bearbetning. Dess poster behölls; försök papperskorgsåtgärden igen
    [catalog-changed-during-move] Katalogen ändrades medan filer flyttades. Dess poster behölls; inga fler filer flyttades
    [recheck-catalog-failed] Kunde inte kontrollera katalogen igen medan filer flyttades: { $technical-details }. Dess poster behölls; inga fler filer flyttades
    [move-failed] Kunde inte flytta { $problem-path } till papperskorgen: { $technical-details }
    [catalog-changed-retry] Katalogen ändrades medan filer flyttades. Dess poster behölls; försök papperskorgsåtgärden igen
    [catalog-remove-failed] Filer flyttades till papperskorgen, men borttagningen av katalogposterna misslyckades: { $technical-details }
    [same-file-as-companion] Originalet och dess följeslagare är samma fil
    [compare-companion-failed] Kunde inte jämföra originalet och dess följeslagare: { $technical-details }
    [inspect-sidecars-failed] Kunde inte inspektera sidovagnar för { $problem-path }: { $technical-details }
    [sidecar-cataloged-as-photo] Sidovagn { $problem-path } är också katalogiserad som foto { $problem-other }
    [check-sidecar-cataloged-failed] Kunde inte kontrollera om sidovagn { $problem-path } är katalogiserad: { $technical-details }
    [check-sidecar-ownership-failed] Kunde inte kontrollera sidovagnsägarskap för { $problem-path }: { $technical-details }
    [sidecar-shared] Sidovagn { $problem-path } används också av { $problem-other }; välj varje foto som delar den
    [file-shared] { $problem-path } används också av { $problem-other } (katalog-ID { $problem-catalog-id }). Välj varje virtuell kopia och referens innan du flyttar den till papperskorgen
    [not-regular-file] { $problem-path } är inte en vanlig fil
    [file-missing] { $problem-path } saknas
    [file-inaccessible] { $problem-path } kan inte nås: { $technical-details }
    [check-shared-failed] Kunde inte kontrollera om { $problem-path } är delad: { $technical-details }
    [duplicate-path-in-plan] { $problem-path } har mer än en sökväg i borttagningsplanen; ingen fil flyttades för de berörda enheterna
    [same-file-check-failed] Kunde inte kontrollera om { $problem-path } och { $problem-other } är samma fil: { $technical-details }; ingen fil flyttades för de berörda enheterna
   *[raw] { $technical-details }
}
