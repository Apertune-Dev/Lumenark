# lumenark: tag = nl
# lumenark: autonym = Nederlands
# lumenark: script = Latn
# lumenark: direction = ltr
# lumenark: origin = ai-assisted
# lumenark: review = unreviewed
# lumenark: technical = validated

# The main window title. The product name is not translated.
main-window-title = Lumenark

# The main window title of a development build, which uses its own catalog and
# settings. The suffix tells development builds apart.
main-window-title-development = Lumenark (ontwikkeling)

# The title of the app-owned startup error dialog. Native buttons and window
# chrome follow the operating system, not this catalog.
startup-error-title = Lumenark

# The message wrapper of the app-owned startup error dialog.
# { $technical-details } is the raw, untranslated diagnostic of the operating
# system or a library. It is identified as technical details and is never
# claimed as translated.
startup-error-description = Lumenark moest worden afgesloten: { $technical-details }

# Application shell and status foundation. Product names, credit names,
# license identifiers, URLs, paths, and raw diagnostics are not translated.
status-ready = Gereed
# { $technical-details } is why the graphics card cannot be used.
status-uses-cpu = De langzamere CPU-renderer wordt gebruikt ({ $technical-details })
status-without-effect = Het effect “{ $name }” kan niet worden gebruikt: { $technical-details }
error-folder-open = De map kon niet worden geopend: { $technical-details }
status-with-technical-details = { $status } — { $technical-details }
app-version = Versie { $version }
settings-label = Instellingen
shortcut-hint = { $action } ({ $shortcut })
menu-settings = Instellingen…
menu-plugins = Plug-ins…
menu-galleries = Galerijen…
menu-shared-projects = Gedeelde projecten…
menu-import-history = Importgeschiedenis…
menu-assistant-changes = Wijzigingen door assistenten…
menu-catalog-backup = Catalogusback-up…
menu-about = Over…
menu-exit = Afsluiten
menu-tooltip = Menu
module-library = Bibliotheek
module-develop = Ontwikkelen
module-export = Exporteren
module-print = Afdrukken
module-export-hint-library = Selecteer eerst de foto's om te exporteren
module-export-hint-photo = Open eerst een foto
about-title = Over Lumenark
about-credits = Credits
about-license = Licentie:
about-home-page = Homepage
device-lost-saved = De videokaart reageerde niet meer en Lumenark moet worden afgesloten. Uw bewerkingen zijn opgeslagen. Start Lumenark opnieuw.
device-lost-unsaved = De videokaart reageerde niet meer en Lumenark moet worden afgesloten. Uw laatste bewerkingen konden niet worden opgeslagen. Start Lumenark opnieuw.
exit-save-error = Uw laatste bewerkingen konden niet worden opgeslagen: { $technical-details }
status-photo-count = { $count ->
    [one] { $count } foto
   *[other] { $count } foto's
}
status-video-opened = De video is geopend in de standaardspeler
error-video-play = De video kon niet worden afgespeeld: { $technical-details }
error-thumbnail-create = De miniatuur kon niet worden gemaakt: { $technical-details }
error-catalog-read = De catalogus kon niet worden gelezen: { $technical-details }
status-other-edits = { $author } heeft deze foto ook bewerkt. Die bewerkingen staan in de geschiedenis
status-other-edits-assistant = Een assistent heeft deze foto ook bewerkt. Die bewerkingen staan in de geschiedenis
status-edits-saved-again = Bewerkingen worden opnieuw opgeslagen
error-edits-save-retry = Opslaan van bewerkingen is mislukt, nieuwe poging: { $technical-details }
status-shared-photo-read-only = U mag deze foto van een gedeeld project niet bewerken. Maak een virtuele kopie om hem te bewerken
error-edits-read = De bewerkingen konden niet worden gelezen: { $technical-details }
error-soft-proof = De softproof is uit: { $technical-details }

# A damaged library. Paths and raw diagnostics are values.
recovery-checking = Bibliotheek wordt gecontroleerd…
recovery-repairing = Bibliotheek wordt gerepareerd. Dit kan een paar minuten duren…
recovery-replacing = Bibliotheek wordt geopend…
# { $kind } is a stable structured-kind key from BackupErrorInfo. The raw
# branch is an unstructured diagnostic and remains verbatim technical details.
# Every branch keeps the legacy "Details: " wrapper byte-identical.
recovery-reason = { $kind ->
    [restore-from-itself] Details: Dit bestand is de catalogus zelf. Kies een back-up
    [backup-missing] Details: De back-up is verdwenen: { $path }
    [damaged-copy] Details: De kopie wijkt af van het originele bestand
    [catalog-unsupported-version] Details: Schemaversie { $found } van de catalogus is nieuwer dan de ondersteunde versie { $supported }
    [catalog-not-found] Details: Catalogus niet gevonden op pad: { $path }
    [catalog-in-use] Details: De catalogus is in gebruik
    [catalog-damaged] Details: De catalogus is beschadigd: { $technical-details }
   *[raw] Details: { $technical-details }
}
recovery-damaged-title = Uw bibliotheek is beschadigd
recovery-damaged-text = Een deel van het bestand met uw bibliotheek en bewerkingen kan niet worden gelezen. Uw foto's zijn niet getroffen. Lumenark kan proberen het te repareren en behoudt het beschadigde bestand.
recovery-damaged-open = U kunt doorgaan zonder reparatie, maar er kunnen foto's ontbreken, de schade kan erger worden en wat u nu wijzigt, kan verloren gaan.
recovery-wait = Wacht met repareren tot imports, exports en andere taken zijn afgerond.
recovery-repair = Reparatie proberen
recovery-show-backups = Back-ups tonen…
recovery-not-now = Niet nu
recovery-close = Lumenark afsluiten
recovery-try-again = Opnieuw proberen
recovery-incomplete-title = De bibliotheek kan maar gedeeltelijk worden gerepareerd
recovery-saved-photos = { $count ->
    [one] { $count } foto kan worden gered.
   *[other] { $count } foto's kunnen worden gered.
}
recovery-lost-photos = { $count ->
    [one] Minstens { $count } foto is uit de bibliotheek verdwenen. Het bestand is niet getroffen en u kunt het opnieuw importeren.
   *[other] Minstens { $count } foto's zijn uit de bibliotheek verdwenen. Hun bestanden zijn niet getroffen en u kunt ze opnieuw importeren.
}
recovery-lost-edits = { $count ->
    [one] { $count } foto gaat terug naar eerdere bewerkingen of heeft er geen.
   *[other] { $count } foto's gaan terug naar eerdere bewerkingen of hebben er geen.
}
recovery-lost-others = { $count ->
    [one] Minstens { $count } ander item is verloren gegaan, zoals een stap in de geschiedenis, een map of een trefwoord.
   *[other] Minstens { $count } andere items zijn verloren gegaan, zoals stappen in de geschiedenis, mappen of trefwoorden.
}
recovery-left-projects = Gedeelde projecten zijn losgekoppeld, zodat er voor de anderen niets wordt verwijderd. U kunt er opnieuw aan deelnemen.
recovery-lost-files = Bestanden van de verloren foto's
recovery-copy-files = Lijst kopiëren
recovery-backup = De laatste goede back-up is van { $time }, met { $count ->
    [one] { $count } foto.
   *[other] { $count } foto's.
}
recovery-no-backup = Er is geen goede back-up in de back-upmap.
recovery-kept = Het beschadigde bestand wordt behouden, wat u ook kiest.
recovery-use-repaired = De gerepareerde bibliotheek gebruiken
recovery-restore = Deze back-up herstellen
recovery-failed-title = De bibliotheek kan niet worden gerepareerd
recovery-empty = Begin met een lege bibliotheek…
recovery-empty-title = Met een lege bibliotheek beginnen?
recovery-empty-text = Foto's blijven waar ze zijn en u kunt ze opnieuw importeren. De nieuwe bibliotheek heeft uw bewerkingen, beoordelingen, mappen en trefwoorden niet. Het beschadigde bestand wordt behouden.
recovery-empty-accept = Leeg beginnen
recovery-status-repaired = De bibliotheek is gerepareerd en er is geen verlies gevonden. Ze heeft { $count ->
    [one] { $count } foto.
   *[other] { $count } foto's.
} Het beschadigde bestand wordt bewaard als { $path }
recovery-status-replaced = De bibliotheek is gereed. Het beschadigde bestand wordt bewaard als { $path }

# Settings window, language selector, and literals owned by settings/window.rs.
# Text inside child settings pages is migrated with those pages.
settings-window-title = Instellingen
settings-page-general = Algemeen
settings-page-appearance = Uiterlijk
settings-page-import = Importeren
settings-page-metadata = Metagegevens
settings-page-collaboration = Samenwerken
settings-page-color = Scherm en afdrukken
settings-page-pen = Pen en tablet
settings-page-export = Exporteren
settings-page-codecs = Codecs

# Codec settings. Provider/library names and versions stay raw at call sites.
# Availability and operation use stable domain keys.
codec-availability = { $status ->
    [built-in] Ingebouwd
    [installed] Geïnstalleerd
    [fallback] Compatibiliteitsfallback
    [not-offered] Niet aangeboden
   *[missing] Ontbreekt
}
codec-operation = { $operation ->
    [opening] Openen
   *[exporting] Exporteren
}
codec-provider-built-in = Ingebouwd
codec-provider-original-file-copy = Kopie van originele bestand
# { $provider } is a raw technical library name, never translated.
codec-provider-bundled = Meegeleverde { $provider }
# This registry hint was historically the same bytes on every OS. Do not
# substitute the Library's intentionally OS-specific HEIC guidance.
codec-missing-heic-registry = HEIC-foto's hebben libheif met een decoder voor HEVC nodig. Installeer op Fedora libheif-freeworld uit RPM Fusion; op Ubuntu en Debian libheif1 en libheif-plugin-libde265. Start de app daarna opnieuw
# Known non-missing capability details. Missing guidance reuses the shared
# LibraryMissingCodec messages and their stable MissingCodecKind mapping.
codec-detail = { $detail ->
    [always-available] Altijd beschikbaar
    [installed] Geïnstalleerd
    [jxl-installed] Geïnstalleerd. Animatie, CMYK en steunkleuren worden niet ondersteund
    [avif-installed] Geïnstalleerd. Exporteren van 10-bit HDR gebruikt de meegeleverde encoder
    [avif-fallback] Compatibiliteitsfallback: er is geen systeem-AV1-encoder gevonden. Exporteren van 10-bit HDR gebruikt altijd de meegeleverde encoder
    [dng-copy] Bij exporteren van DNG wordt het originele bestand gekopieerd
    [not-offered] Deze bewerking wordt niet aangeboden
    [jxl-export-not-offered] Exporteren van JPEG XL wordt niet aangeboden
    [heic-export-not-offered] Exporteren van HEIC wordt niet aangeboden
    [raw-export-not-offered] Exporteren van RAW wordt niet aangeboden; exporteer naar JPEG, PNG, TIFF, WebP of AVIF
    [video-opening-not-offered] Video's blijven naast foto's staan; andere programma's spelen ze af
   *[video-export-not-offered] Exporteren van video wordt niet aangeboden
}
codec-format-video = Video
# The legacy English description contains literal backslash-n sequences, not
# newline characters. The Fluent string literals preserve those exact bytes.
codec-settings-description = JPEG-, PNG-, TIFF- en RAW-foto's zijn ingebouwd. HEIC, AVIF, WebP en JPEG XL gebruiken de codec-bibliotheken die op deze computer zijn geïnstalleerd; wat wordt geopend, hangt dus af van wat is geïnstalleerd. Apple ProRAW heeft een eigen JPEG XL-decoder in Lumenark en heeft libjxl niet nodig. Druk na het installeren van een codec op Opnieuw scannen.
codec-settings-rescan = Opnieuw scannen
codec-settings-rescan-hint = Laad de codec-bibliotheken opnieuw, bijvoorbeeld na het installeren van een
codec-settings-rescan-status = De codec-bibliotheken zijn opnieuw gescand
codec-settings-format-header = Formaat
codec-settings-operation-header = Bewerking
codec-settings-status-header = Status
codec-settings-provider-header = Provider en uitleg
settings-page-backup = Back-up
settings-page-ai = AI
settings-page-plugins = Plug-ins
settings-page-shortcuts = Sneltoetsen
settings-metadata-creator = Maker en auteursrecht
settings-metadata-custom-fields = Aangepaste velden
settings-metadata-custom-templates = Sjablonen voor aangepaste velden
settings-metadata-sidecars = XMP-sidecars
settings-color-screen = Kleuren van het scherm
settings-color-hdr = Hoog dynamisch bereik
settings-color-soft-proof = Softproof
settings-export-defaults-hint = Dit zijn dezelfde keuzes als bij Exporteren. Ze worden gebruikt voor elke foto die zonder voorinstelling wordt geëxporteerd.
language-title = Taal
language-system-default = Systeemstandaard
catalog-label-source = { $autonym } · Bron
catalog-label-ai-draft = { $autonym } · AI-concept
catalog-label-ai-assisted-reviewed = { $autonym } · AI-ondersteund · beoordeeld
catalog-label-unreviewed = { $autonym } · Niet beoordeeld
catalog-label-reviewed = { $autonym } · Beoordeeld
language-catalog-not-loaded = De catalogus “{ $requested }” kon niet worden geladen.
language-explicit-fallback = “{ $requested }” is niet beschikbaar; { $active-name } ({ $active-tag }) wordt gebruikt.
language-explicit-matched = “{ $requested }” wordt gekoppeld aan { $active-name } ({ $active-tag }).
language-system-fallback = Geen systeemtaal komt overeen met een geïnstalleerde catalogus; { $active-name } ({ $active-tag }) wordt gebruikt.
# The button opens the folder where users put language files.
language-open-folder = Map met talen openen
language-open-folder-hint = Plaats taalbestanden (.ftl) in deze map om een taal toe te voegen of te corrigeren en kies de taal daarna opnieuw
language-progress = { $translated } van { $total } teksten zijn vertaald. Voor de overige wordt Engels gebruikt.
# { $file } is the name of a language file, and { $technical-details } the untranslated reason.
language-file-broken = “{ $file }” kan niet worden gebruikt: { $technical-details }
language-file-says-english = “{ $file }” vermeldt nog dat het Engels is. Wijzig de regels bovenin die beginnen met “# lumenark:”
language-file-right-to-left = “{ $file }” kan niet worden gebruikt: Lumenark kan tekst van rechts naar links nog niet weergeven
language-file-outdated = { $count ->
    [one] “{ $file }” heeft 1 tekst die niet bij deze versie van Lumenark past. Voor die tekst wordt Engels gebruikt.
   *[other] “{ $file }” heeft { $count } teksten die niet bij deze versie van Lumenark passen. Voor die teksten wordt Engels gebruikt.
}
language-system-effective = Effectieve taal: { $active-name } ({ $active-tag }).
settings-profiles-title = Instellingenprofiel
settings-profiles-description = Verschillende sets instellingen, bijvoorbeeld voor thuis en voor een studio.
settings-start-with = Beginnen met
settings-show-filmstrip = Toon de filmstrip onder de foto
settings-read-ahead = Lees de volgende en vorige foto vooraf in
settings-read-ahead-hint = Ze openen sneller, maar vereisen tot 1 GB geheugen
settings-histogram = Histogram
histogram-brightness = Licht
settings-show-photo-map = Toon een kaart voor foto's met een locatie
settings-map-privacy = De kaart komt van OpenStreetMap, dat kan zien welk gebied u bekijkt. Zonder de kaart neemt Lumenark geen contact met OpenStreetMap op en toont het nog steeds de coördinaten en de plaats.
settings-restore-panel-layout = Paneelindeling herstellen
settings-restore-panel-layout-hint = Zet de panelen naast de foto terug op hun oorspronkelijke plaats
status-panels-restored = De panelen staan weer op hun oorspronkelijke plaats
settings-interface-title = Interface
settings-reset-interface = Interface opnieuw instellen…
settings-reset-interface-hint = Ga terug naar hoe Lumenark eruitzag toen u het voor het eerst startte
settings-reset-confirmation = Hiermee worden het thema, de tekstgrootte, de panelen en hun groottes, de filmstrip, het histogram, de grootte van miniaturen, waarmee Lumenark start en de taal teruggezet naar Systeemstandaard. Niet-opgeslagen wijzigingen van het thema gaan verloren.
settings-reset-preserved = Foto's, bewerkingen, opgeslagen thema's, instellingenprofielen, sneltoetsen en alle andere instellingen blijven behouden.
settings-reset-confirm = Opnieuw instellen
dialog-cancel = Annuleren
status-interface-reset = De interface ziet eruit zoals in het begin
settings-import-description = Wat wordt voorgesteld wanneer u foto's importeert. U kunt dit elke keer wijzigen.
settings-import-photos = Foto's importeren
settings-new-raw = Nieuwe RAW-foto's
settings-sharpen-new-raw = Begin met verscherping en ruisonderdrukking
settings-sharpen-new-raw-hint = Camera's doen hetzelfde met hun JPEG-foto's. De ruisonderdrukking hangt af van de ISO-waarde. Foto's die al in de bibliotheek staan, veranderen niet.
settings-correct-lens-new-raw = Begin met een gecorrigeerde lens
settings-correct-lens-new-raw-hint = Gebruikt de lensdatabase of wat de camera in de foto heeft opgeslagen. Foto's die al in de bibliotheek staan, veranderen niet.
settings-watched-folder = Bewaakte map
settings-files = Bestanden
settings-tethered-sessions = Tethered sessies

# Settings profiles. Profile names, setting names, paths, and missing-item
# diagnostics are values, not translated fragments.
profile-save-as-menu = Opslaan als profiel…
profile-none = Geen
profile-selected-changed = { $name } (gewijzigd)
profile-no-profiles = Nog geen profielen
profile-save-as = Opslaan als…
profile-save-as-hint = Sla alle instellingen en de indeling van de panelen op onder een naam
profile-import = Importeren…
profile-import-hint = Voeg een profiel uit een bestand toe en gebruik het
profile-undo-switch = Wisselen ongedaan maken
profile-undo-switch-hint = Haal de instellingen terug die u eerder had
profile-always-start = Altijd met dit profiel starten
profile-always-start-hint = Wijzigingen van de instellingen worden dan alleen bewaard als u het profiel bijwerkt
profile-name-hint = Naam
profile-rename = Hernoemen
profile-rename-menu = Hernoemen…
profile-replace = Vervangen
profile-save = Opslaan
status-profile-previous-restored = De vorige instellingen zijn terug
status-profile-renamed = Profiel hernoemd naar “{ $name }”
status-profile-deleted = Profiel “{ $name }” verwijderd
status-profile-start-with = Lumenark start met het profiel “{ $name }”
status-profile-start-last = Lumenark start met de laatste instellingen
error-profile-use = Het profiel kon niet worden gebruikt: { $technical-details }
profile-rejected-settings = Deze versie van Lumenark kan niet gebruiken: { $names }
error-profile-save = Het profiel kon niet worden opgeslagen: { $technical-details }
status-profile-applied = Instellingen van “{ $name }” worden gebruikt
status-profile-saved = Profiel “{ $name }” opgeslagen
error-profiles-save = De profielen konden niet worden opgeslagen: { $technical-details }
status-profile-exported = Geëxporteerd naar { $path }
error-profile-export = Het profiel kon niet worden geëxporteerd: { $technical-details }
error-profile-import = Het profiel kon niet worden geïmporteerd: { $technical-details }
status-profile-imported = Profiel “{ $name }” geïmporteerd
profile-import-missing-header = Niet op deze computer, dus uw eigen instelling blijft:
# Settings-profile import missing-path problems. { $kind } is the stable
# MissingPathKind key selecting the branch; { $path } is the raw user path,
# never translated. Each branch renders "{label}: { $path }" byte-identical
# to the previous services Display format.
profile-import-missing-path = { $kind ->
    [screen-profile] Kleurenprofiel van het scherm: { $path }
    [soft-proof-profile] Profiel voor softproofing: { $path }
    [export-color-profile] Kleurenprofiel voor exports: { $path }
    [export-folder] Map voor exports: { $path }
    [import-folder] Map voor imports: { $path }
    [watched-folder] Bewaakte map: { $path }
    [watched-destination] Map voor foto's van de bewaakte map: { $path }
    [tether-folder] Map voor tethering: { $path }
   *[profile-import-missing-path-raw] { $path }
}
profile-update = Bijwerken
profile-update-hint = Sla de huidige instellingen op in “{ $name }”
profile-update-disabled-hint = De instellingen zijn hetzelfde als in het profiel
profile-more = Meer
profile-export-menu = Exporteren…
profile-export-hint = Sla het op als bestand voor een andere computer. Het bevat uw maker- en auteursrechtteksten en de namen van mappen, maar niet de instellingen voor back-ups
profile-delete = Verwijderen
profile-delete-hint = De huidige instellingen blijven zoals ze zijn
profile-file-filter = Instellingenprofielen

# Common black-point, soft-proof, and watermark controls. ICC/RGB/CMYK and
# "version 4" are technical tokens. Enum keys are stable app-side values.
settings-black-point-compensation = Compensatie voor zwartpunt
settings-black-point-compensation-hint = Maakt schaduwen iets lichter, omdat geen afdruk zo donker is als een scherm. Zonder deze optie gaan details in zeer donkere schaduwen verloren. Perceptuele tabellen van nieuwere profielen (versie 4) doen dit altijd.
settings-soft-proof-enabled = Toon de foto zoals hij eruit zou zien als afdruk
settings-soft-proof-no-profile = Profiel: geen profiel
settings-soft-proof-profile = Profiel: { $file-name }
settings-soft-proof-profile-hint = Het ICC-profiel van de printer en het papier, voor RGB of CMYK
file-filter-color-profiles = Kleurenprofielen
settings-soft-proof-intent = Intentie
rendering-intent = { $intent ->
   *[perceptual] Perceptueel
    [relative-colorimetric] Relatief colorimetrisch
}
settings-gamut-warning = Gamutwaarschuwing
settings-gamut-warning-hint = Markeer kleuren die de printer niet kan reproduceren.
settings-watermark-enabled = Watermerk bij exporteren
settings-watermark-enabled-hint = Wordt op elke export toegepast. Een projectwatermerk overschrijft dit.
settings-watermark-text = Tekst
settings-watermark-position = Positie
settings-watermark-size = Grootte
settings-watermark-size-value = { $scale } van de breedte
settings-watermark-opacity = Dekking
settings-watermark-color = Kleur
watermark-position = { $position ->
   *[top-center] Midden boven
    [top-left] Linksboven
    [top-right] Rechtsboven
    [center-left] Midden links
    [center] Midden
    [center-right] Midden rechts
    [bottom-left] Linksonder
    [bottom-center] Midden onder
    [bottom-right] Rechtsonder
}
watermark-color = { $color ->
   *[white] Wit
    [black] Zwart
}

# Assistant and before/after compare feedback. Zero uses a separate complete
# message because English plural rules have no numeric zero category.
status-assistant-changed-library = Een assistent heeft de bibliotheek gewijzigd
status-assistant-changed = { $count ->
    [one] Een assistent heeft een foto gewijzigd
   *[other] Een assistent heeft { $count } foto's gewijzigd
}
status-assistant-edited-photo = { $author } heeft deze foto bewerkt. U kunt dit ongedaan maken
status-assistant-edited-photo-default = Een assistent heeft deze foto bewerkt. U kunt dit ongedaan maken
error-assistant-read-edits = Het lezen van bewerkingen die elders zijn gemaakt, is mislukt: { $technical-details }
error-edited-elsewhere = De foto is tegelijk op een andere plaats bewerkt
settings-assistants-title = Assistenten
settings-assistants-description = Assistenten met MCP, zoals Claude, kunnen foto's importeren, uw bibliotheek doorzoeken en foto's beoordelen en bewerken. Dit werkt ook terwijl Lumenark open is.
settings-assistants-allow-changes = Wijzigingen toestaan
settings-assistants-allow-changes-hint = Assistenten kunnen nooit foto's verwijderen of de originele bestanden wijzigen
settings-assistants-install-instructions = Voeg dit toe aan de MCP-instellingen van uw assistent en start deze opnieuw:
action-copy = Kopiëren
status-assistant-settings-copied = De instellingen voor uw assistent zijn gekopieerd
settings-assistants-privacy = Assistenten kunnen wat ze zien naar hun provider sturen, ook voorbeelden van foto's.
settings-assistants-show-changes-hint = Wat assistenten in deze bibliotheek hebben gedaan
settings-assistants-show-changes = Wijzigingen tonen…
status-compare-on = Vergelijking voor/na aan — sleep de scheidingslijn
status-compare-off = Vergelijking voor/na uit

# Opening photos and reports. Paths, filenames, preset names, author/field
# names, and raw diagnostics are values. Report keys are stable app values.
file-filter-photos = Foto's
error-open-photo = De foto kon niet worden geopend: { $technical-details }
status-opening-photo = { $path } wordt geopend…
status-needs-original = Hiervoor is het origineel nodig, dat op een andere computer staat en hier nog niet is
error-open-image = De afbeelding kon niet worden geopend: { $technical-details }
status-photo-loaded = Geladen: { $filename } ({ $width }x{ $height })
status-photo-loaded-foreign-edits = Geladen: { $filename } ({ $width }x{ $height }). Vreemde bewerkingen gevonden: { $fields }. Ondersteunde globale velden worden geïmporteerd wanneer ze compatibel zijn
opening-report-title = { $report-kind ->
   *[develop] Ontwikkelcompatibiliteit voor { $filename }
    [combined] Importrapporten voor { $filename }
    [comments] Problemen bij het importeren van reacties voor { $filename }
}
status-project-preset-applied = Projectvoorinstelling “{ $preset-name }” toegepast
error-open-compare-photo = De vergelijkingsfoto kon niet worden geopend: { $technical-details }
dialog-edits-save-confirm = Uw laatste bewerkingen konden niet worden opgeslagen: { $technical-details }{ "\u000A\u000A" }Doorgaan en ze verliezen?
error-file-missing = Het bestand ontbreekt of de schijf is niet gekoppeld: { $path }
error-photo-missing = De foto ontbreekt of de schijf is niet gekoppeld
error-file-changed = Het bestand is na het importeren door een ander programma gewijzigd: { $path }
error-project-folder-not-found = De map op schijf van het project “{ $project }” is niet gevonden: { $path }. Koppel de schijf of kies een andere map in de projectinstellingen
error-image-not-in-catalog = De foto staat niet in de catalogus: { $image }

# Structured service errors: file operations, backup, destination, camera, and
# import/job state. Paths, camera names, and version numbers are values.
error-backup-missing = De back-up is verdwenen: { $path }
error-restore-from-itself = Dit bestand is de catalogus zelf. Kies een back-up
error-damaged-copy = De kopie wijkt af van het originele bestand
error-would-overwrite-original = Weigeren een originele afbeelding te overschrijven: { $path }
error-destination-exists = Het doelbestand bestaat al: { $path }
error-destination-required = Foto's op een camera of geheugenkaart moeten naar een map worden gekopieerd
error-folder-missing = Deze map bestaat niet: { $path }
error-source-missing = De bronmap ontbreekt of de schijf is niet gekoppeld: { $path }
error-destination-missing = De doelmap ontbreekt of de schijf is niet gekoppeld: { $path }
error-copy-changed = De bibliotheek heeft deze foto, maar het bestand ontbreekt of is gewijzigd: { $path }
error-camera-locked = De camera toont geen foto's. Ontgrendel hem en sta toegang tot bestanden toe als daarom wordt gevraagd
error-camera-in-use = Een ander programma gebruikt de camera. Sluit programma's die de foto's ervan tonen en verbind hem opnieuw
error-camera-not-allowed = Het systeem staat geen toegang tot de camera toe
error-camera-disconnected = De verbinding met de camera is verbroken
error-camera-missing = Deze camera is niet verbonden: { $camera }. Verbind hem en zet hem aan, ga daarna verder
error-photo-not-on-camera = De foto staat niet meer op de camera
error-job-missing = Deze import bestaat niet meer
error-job-running = Deze import wordt al uitgevoerd
error-job-not-startable = Deze import is voltooid
error-job-version = Deze import is opgeslagen door een andere versie van de app (formaat { $version })

# Remaining structured service errors. Paths, preset/camera names, and
# pre-formatted numbers are values. { $technical-details } is the raw,
# untranslated diagnostic payload of a mixed variant; it is identified as
# technical details and is never claimed as translated.
error-still-shared = Het project is nog steeds gedeeld
error-no-camera-jpeg = Deze foto heeft geen JPEG van de camera
error-destination-on-camera = De doelmap staat op een camera of geheugenkaart
error-camera-not-watchable = Alleen mappen kunnen worden bewaakt, geen camera's
error-relative-destination = De doelmap heeft een volledig pad nodig
error-nested-rule = Een slimme map kan niet op een andere slimme map zijn gebaseerd
error-no-repair-source = Er is geen ander deel van de foto dat groot genoeg is. Gebruik een kleinere grootte
error-repair-not-found = De reparatie bestaat niet meer
error-unknown-denoise-network = De ruis van deze foto is verwijderd met een nieuwere versie van de app
error-cancelled = Geannuleerd
error-no-subject = Daar springt geen onderwerp uit. Teken het kader er nauwer omheen of gebruik het penseel
error-no-people = Dit is niet in de foto gevonden. Personen moeten groot genoeg en zichtbaar zijn
error-no-faces = Er zijn geen gezichten in de foto gevonden. Ze moeten groot genoeg en zichtbaar zijn
error-no-sky = Er is geen lucht in deze foto gevonden. Gebruik in plaats daarvan het penseel of een verloop
error-lens-profile-library-full = De bibliotheek met lensprofielen heeft de limiet voor bestanden of gedecodeerde grootte bereikt
error-no-lines = Er zijn niet genoeg duidelijke lijnen. Teken er enkele langs muren of randen
error-nothing-to-group = Geen lagen om te groeperen
error-reimport-changed = De sidecar of catalogustoestand is na het voorbeeld van opnieuw importeren gewijzigd: { $path }. Bekijk het voorbeeld opnieuw
error-file-of-other-photo = Dit bestand hoort bij een andere foto van de bibliotheek: { $path }
error-different-file = Dit is niet dezelfde foto, want de inhoud is anders: { $path }
error-different-kind = Een RAW-bestand en een ander formaat kunnen elkaar niet vervangen: { $path }
error-preset-missing = De ontwikkelvoorinstelling “{ $preset }” bestaat niet meer
error-camera-ambiguous = Er zijn meerdere camera's van dit model verbonden: { $camera }. Verbind alleen de juiste
error-not-a-brush = Maskeronderdeel { $index } is geen penseel
error-mask-index-out-of-bounds = Index { $index } van maskeronderdeel valt buiten het bereik
error-layer-not-found = Laag niet gevonden: { $layer }
error-not-a-group = Laag { $layer } is geen groep
error-merged-not-added = De samengevoegde foto is opgeslagen, maar kon niet aan de bibliotheek worden toegevoegd: { $technical-details } ({ $path })
error-camera-reported = De camera heeft een fout gemeld: { $technical-details }
error-job-store = De voortgang van de import kon niet worden opgeslagen: { $technical-details }
error-job-damaged = Het bestand van deze import is beschadigd: { $technical-details }
error-network = Het AI-netwerk is mislukt: { $technical-details }
# Layer-template file problems. problem-kind selects the branch; problem-index,
# problem-name-debug (Rust {:?} format), problem-version, problem-expected,
# mask-kind, mask-width, and mask-height are raw payloads; technical-details is
# the raw wrapped diagnostic. The wrapper prefix "The template file cannot be
# used: " matches the previous ServiceError Display. The problem() prefix
# "template {index} {name:?}: " is baked into each applicable branch,
# byte-identical to the previous flattened strings.
error-template-file = Het sjabloonbestand kan niet worden gebruikt: { $problem-kind ->
    [no-templates-to-export] er zijn geen sjablonen om te exporteren
    [export-serialization] { $technical-details }
    [import-json-parse] { $technical-details }
    [import-deserialization] { $technical-details }
    [not-json-object] het bestand is geen JSON-object
    [no-valid-format] het bestand heeft geen geldig formaat
    [wrong-file-kind] het is een ander soort bestand
    [no-valid-version] het bestand heeft geen geldige versie
    [unsupported-version] niet-ondersteunde versie { $problem-version } van het laagsjabloonbestand; verwacht { $problem-expected }
    [no-template-array] het bestand bevat geen reeks sjablonen
    [no-templates] het bestand bevat geen sjablonen
    [template-not-object] sjabloon { $problem-index } is geen JSON-object
    [template-unknown-fields] sjabloon { $problem-index } heeft onbekende of ontbrekende velden
    [name-empty-or-whitespace] sjabloon { $problem-index } { $problem-name-debug }: de naam is leeg of heeft omringende witruimte
    [source-size-invalid] sjabloon { $problem-index } { $problem-name-debug }: de grootte van de bron moet eindig en positief zijn
    [mask-image] sjabloon { $problem-index } { $problem-name-debug }: { $mask-kind ->
        [no-image] een onderwerpmasker heeft geen afbeelding
        [not-an-object] de afbeelding van een onderwerpmasker is geen object
        [no-valid-width] een onderwerpmasker heeft geen geldige breedte
        [no-valid-height] een onderwerpmasker heeft geen geldige hoogte
        [invalid-dimensions] ongeldige afmetingen van onderwerpmasker { $mask-width }×{ $mask-height }
        [no-valid-runs] een onderwerpmasker heeft geen geldige reeksen
        [incomplete-run] een onderwerpmasker heeft een onvolledige reeks
        [invalid-value] een onderwerpmasker heeft een ongeldige waarde
        [invalid-run-length] een onderwerpmasker heeft een ongeldige reekslengte
        [too-large] een onderwerpmasker is te groot
        [runs-dont-match-dimensions] de reeksen van een onderwerpmasker passen niet bij de afmetingen
        [expanded-masks-too-large] de uitgevouwen maskers zijn te groot
        [expanded-masks-exceed-limit] de uitgevouwen onderwerpmaskers overschrijden 64 MiB
       *[mask-image-raw] { $technical-details }
    }
    [edit-graph-parse] sjabloon { $problem-index } { $problem-name-debug }: { $technical-details }
    [settings-outside-layers] sjabloon { $problem-index } { $problem-name-debug }: de bewerkingsgraaf bevat instellingen buiten de laagstapel
    [no-layers] sjabloon { $problem-index } { $problem-name-debug }: het sjabloon bevat geen lagen
    [layer-count-mismatch] sjabloon { $problem-index } { $problem-name-debug }: het aantal lagen past niet bij de bewerkingsgraaf
    [edit-graph-validation] sjabloon { $problem-index } { $problem-name-debug }: { $technical-details }
   *[template-file-raw] { $technical-details }
}
error-look-file = “{ $name }” kan niet worden gebruikt: { $technical-details }
error-lens-profile-file = “{ $name }” kan niet als lensprofiel worden gebruikt: { $technical-details }
error-invalid-parameter = Ongeldige parameter: { $technical-details }

# UI-displayed ImageError variants. Paths, format/operation names, and
# pre-formatted numbers are values. { $technical-details } is the raw,
# untranslated diagnostic payload of a mixed variant; it is identified as
# technical details and is never claimed as translated. Only variants with a
# verified mapper-routed UI display path are mapped; internal/log-only/MCP-only
# diagnostics keep the raw fallback. error-image-raw is displayed through the
# ServiceError::Merge delegation (MergeError::Image first-phase);
# ServiceError::Image does not display Raw directly today.
error-image-decode = De afbeelding op { $path } kon niet worden gedecodeerd: { $technical-details }
error-image-heif = { $path } kon niet worden geopend: { $technical-details }
error-image-codec = { $operation } van { $format } op { $path } is mislukt: { $technical-details }
error-image-unsupported-format = Niet-ondersteund afbeeldingsformaat: { $format }
error-image-lens-correction = Lenscorrectie valt buiten het ondersteunde numerieke bereik
error-image-io = IO-fout: { $technical-details }
error-image-invalid-dimensions = Ongeldige afbeeldingsafmetingen: { $width }x{ $height }
error-image-raw = RAW-bestand { $path } kon niet worden gelezen: { $technical-details }

# UI-displayed MergeError variants. { $name } is the file name only, with the
# same file_name fallback as the previous Display (merge.rs:101-103), so the
# output stays byte-identical. { $technical-details } is the raw, untranslated
# diagnostic payload of a mixed variant. Only variants with a verified
# mapper-routed UI display path are mapped; Cancelled keeps the raw fallback
# because the app guard at merge_window.rs:210-212 discards the error when the
# same progress object is cancelled and shows library-status-merging-stopped
# instead. MergeError::Image delegates to the ImageError messages above.
error-merge-count = Kies van 2 tot { $count } foto's
error-merge-not-raw = Alleen RAW-foto's kunnen worden samengevoegd. { $name } is er geen
error-merge-other-camera = { $name } komt van een andere camera
error-merge-other-size = { $name } heeft een andere grootte
error-merge-unknown-exposure = { $name } vermeldt niet hoe het is belicht
error-merge-other-scene = { $name } toont iets anders dan de andere foto's
error-merge-same-exposure = De foto's hebben dezelfde belichting
error-merge-other-focal-length = { $name } is met een andere brandpuntsafstand genomen
error-merge-no-overlap = { $name } overlapt niet genoeg met de andere foto's
error-merge-moved = De foto's passen niet bij elkaar. De camera is mogelijk tussen de opnamen verplaatst
error-merge-write = De samengevoegde foto kon niet worden opgeslagen: { $technical-details }

# UI-displayed CatalogError variants. { $path } and { $name } are raw values;
# { $found } and { $supported } are pre-formatted numbers; { $technical-details }
# is the raw, untranslated diagnostic payload of a mixed variant. Only variants
# with a verified mapper-routed UI display path are mapped; AlreadyExists,
# InUse, Io, and Audit keep the raw fallback. The five custom-metadata variants
# stay owned by the custom-metadata messages. CatalogError::Edits(CoreError)
# messages bake in the "Cannot read or write edits: " wrapper prefix.
error-catalog-database = Databasefout: { $technical-details }
error-catalog-not-found = Catalogus niet gevonden op pad: { $path }
error-catalog-unsupported-version = Schemaversie { $found } van de catalogus is nieuwer dan de ondersteunde versie { $supported }
error-catalog-name-exists = De naam { $name } wordt hier al gebruikt
error-catalog-entry-not-found = Map of trefwoord niet gevonden in catalogus
error-catalog-inside-itself = Niets kan in zichzelf worden verplaatst
error-catalog-smart-folder = Een slimme map bevat de foto's die aan de regel voldoen, niets anders
error-catalog-project-nesting = Een project moet op het hoogste niveau blijven; het kan niet in een map worden verplaatst
error-catalog-rule = De regel van een slimme map kan niet worden gelezen of geschreven: { $technical-details }
error-catalog-invalid-keyword = Een trefwoord heeft een naam zonder / nodig
error-catalog-damaged = De catalogus is beschadigd: { $technical-details }
error-catalog-invalid-comment = Ongeldige reactie: { $technical-details }
error-catalog-edits-serialization = Bewerkingen kunnen niet worden gelezen of geschreven: serialisatiefout: { $technical-details }
error-catalog-edits-unsupported-edit-version = Bewerkingen kunnen niet worden gelezen of geschreven: bewerkingen gebruiken formaatversie { $found }, maar deze app ondersteunt tot { $supported }
error-catalog-edits-unsupported-capture-time-version = Bewerkingen kunnen niet worden gelezen of geschreven: details over de opnametijd gebruiken versie { $found }, maar deze app ondersteunt { $supported }
error-catalog-edits-invalid-capture-time-details = Bewerkingen kunnen niet worden gelezen of geschreven: ongeldige details over de opnametijd: { $technical-details }

# UI-displayed CoreError variants arriving through ServiceError::Template(CoreError).
# These messages bake in the "The template cannot be used: " wrapper prefix.
# Only Serialization and UnsupportedEditVersion have verified mapper-routed UI
# paths (layer_templates.rs:339, :429, :492); all other inner variants keep the
# raw fallback.
error-template-serialization = Het sjabloon kan niet worden gebruikt: serialisatiefout: { $technical-details }
error-template-unsupported-edit-version = Het sjabloon kan niet worden gebruikt: bewerkingen gebruiken formaatversie { $found }, maar deze app ondersteunt tot { $supported }

# UI-displayed PeopleError variants. PeopleError has a single variant,
# Model(String): the outer structure maps here and { $technical-details } is
# the raw, untranslated payload string, identified as technical details and
# never claimed as translated. Only variants with a verified mapper-routed UI
# display path are mapped (develop/people_tool.rs:261,
# develop/repair_search.rs:332, develop/area_tools.rs:428,
# develop/layer_templates.rs:460, all via show_task_error); the services-side
# batch template path (develop/layer_template.rs:832-834) is log-only and
# stays raw.
error-people-model = Zoeken in de foto is mislukt: { $technical-details }

# Enlargement and progress of prints. "Print" is the module that puts photos on
# pages, for a printer or a PDF file. Paths and printer names are values.
print-enlarge = Vergroten met AI
print-enlarge-hint = Foto's met minder pixels dan hun afdruk krijgen nieuwe details van een netwerk op deze computer, tot vier keer de breedte. Duurt seconden per foto met een videokaart en minuten zonder. Het voorbeeld toont het niet
print-enlarge-count = { $count ->
    [one] Vergroot { $count } foto
   *[other] Vergroot { $count } foto's
}
print-enlarge-none = Alle foto's hebben genoeg pixels voor deze afdruk
print-progress-photo = Foto { $current } van { $total }
print-progress-photo-part = Foto { $current } van { $total }, { $percent }%
print-progress-pages = Pagina's voorbereiden
print-cancel = Annuleren
print-cancel-hint = Stoppen zonder af te drukken of een bestand te schrijven
# A button in the status bar. It stops preparing the current print.
print-stop = Afdrukken stoppen
print-stopping = Stoppen…
status-print-saved = Opgeslagen in { $path }
status-print-sent = Verzonden naar { $printer }
status-print-stopped = Afdrukken is gestopt
error-print = Afdrukken is mislukt: { $technical-details }
error-printer-list = Printers opvragen is mislukt: { $technical-details }
# The question when the app is closed while a print is prepared.
closing-print-title = Een afdruk wordt nog voorbereid
closing-print-waiting = Lumenark sluit na de afdruk
closing-print-hint = Als u nu stopt, wordt niets afgedrukt of opgeslagen.

# Backup, restore, add-on reports, and Backup-owned closing dialogs. Paths,
# filenames, backup/add-on names, timestamps, and diagnostics are raw values.
backup-window-title = Catalogusback-ups
backup-content = Een back-up bevat uw bibliotheek, alle bewerkingen, voorinstellingen en instellingen. Ook geïmporteerde looks, camera- en lensprofielen, plug-ins en de kleurenprofielen die u heeft gekozen, maar niet de foto's zelf.
backup-file-filter-catalogs = Catalogi
# { $interval } is a stable BackupInterval key.
backup-interval-name = { $interval ->
    [always] Elke keer
    [daily] Eén keer per dag
    [weekly] Eén keer per week
   *[never] Nooit
}
backup-interval-hint = Alleen als er sinds de laatste back-up iets is gewijzigd
# { $kind } is a stable BackupKind key.
backup-kind-name = { $kind ->
    [on-exit] Bij afsluiten
    [manual] Handmatig
    [before-restore] Voor herstellen
   *[before-update] Voor een update
}
# { $kind } is a stable AddOnKind key.
backup-add-on-kind-name = { $kind ->
    [look] Look
    [camera-profile] Cameraprofiel
   *[plugin] Plug-in
}
# { $size } is the raw numeric readout, formatted before localization.
backup-size-kilobytes = { $size } KB
backup-size-megabytes = { $size } MB
backup-ask-when-closing = Vragen bij afsluiten
backup-ask-me = Vraag het me
backup-and-keep = en bewaren
backup-keep-hint = Oudere worden verwijderd, behalve die u hier maakt
backup-folder-button = Map…
backup-folder-hint = Kies er een op een andere schijf, voor het geval deze uitvalt
backup-default-folder = Standaard
backup-back-up-now = Nu back-uppen
backup-no-backups = Geen back-ups in deze map.
backup-restore-button = Herstellen…
backup-restore-from-file = Herstellen uit bestand…
backup-restore-from-file-hint = Bijvoorbeeld na een verhuizing naar een andere computer
backup-restore-page-button = Een back-up herstellen…
backup-progress = Back-up van de catalogus maken…
backup-restoring-progress = Catalogus wordt hersteld…
backup-update-progress = Back-up van de bibliotheek maken voordat deze wordt bijgewerkt…
backup-status-backed-up = Back-up gemaakt in { $path }
backup-status-updated = De bibliotheek is voor deze versie bijgewerkt. Er is een back-up in { $path }
backup-close-hub-recovery = Sla de herstelcode van de Hub op voordat u Lumenark afsluit
backup-catalog-restore-hint = Herstel een back-up om door te gaan. Een beschadigde catalogus wordt bewaard.
# Error messages use stable structured-kind keys. The raw branch is an
# unstructured diagnostic and remains verbatim technical details. Path,
# version, and diagnostic arguments are raw values, never translated prose.
backup-error-update = { $kind ->
    [restore-from-itself] Dit bestand is de catalogus zelf. Kies een back-up
    [backup-missing] De back-up is verdwenen: { $path }
    [damaged-copy] De kopie wijkt af van het originele bestand
    [catalog-unsupported-version] Schemaversie { $found } van de catalogus is nieuwer dan de ondersteunde versie { $supported }
    [catalog-not-found] Catalogus niet gevonden op pad: { $path }
    [catalog-in-use] De catalogus is in gebruik
    [catalog-damaged] De catalogus is beschadigd: { $technical-details }
   *[raw] { $technical-details }
}
backup-error-closing = { $kind ->
    [restore-from-itself] Dit bestand is de catalogus zelf. Kies een back-up
    [backup-missing] De back-up is verdwenen: { $path }
    [damaged-copy] De kopie wijkt af van het originele bestand
    [catalog-unsupported-version] Schemaversie { $found } van de catalogus is nieuwer dan de ondersteunde versie { $supported }
    [catalog-not-found] Catalogus niet gevonden op pad: { $path }
    [catalog-in-use] De catalogus is in gebruik
    [catalog-damaged] De catalogus is beschadigd: { $technical-details }
   *[raw] { $technical-details }
}
backup-error-create = { $kind ->
    [restore-from-itself] Back-up van de catalogus maken is mislukt: dit bestand is de catalogus zelf. Kies een back-up
    [backup-missing] Back-up van de catalogus maken is mislukt: de back-up is verdwenen: { $path }
    [damaged-copy] Back-up van de catalogus maken is mislukt: de kopie wijkt af van het originele bestand
    [catalog-unsupported-version] Back-up van de catalogus maken is mislukt: schemaversie { $found } van de catalogus is nieuwer dan de ondersteunde versie { $supported }
    [catalog-not-found] Back-up van de catalogus maken is mislukt: catalogus niet gevonden op pad: { $path }
    [catalog-in-use] Back-up van de catalogus maken is mislukt: de catalogus is in gebruik
    [catalog-damaged] Back-up van de catalogus maken is mislukt: de catalogus is beschadigd: { $technical-details }
   *[raw] Back-up van de catalogus maken is mislukt: { $technical-details }
}
backup-error-list = { $kind ->
    [restore-from-itself] De back-upmap lezen is mislukt: dit bestand is de catalogus zelf. Kies een back-up
    [backup-missing] De back-upmap lezen is mislukt: de back-up is verdwenen: { $path }
    [damaged-copy] De back-upmap lezen is mislukt: de kopie wijkt af van het originele bestand
    [catalog-unsupported-version] De back-upmap lezen is mislukt: schemaversie { $found } van de catalogus is nieuwer dan de ondersteunde versie { $supported }
    [catalog-not-found] De back-upmap lezen is mislukt: catalogus niet gevonden op pad: { $path }
    [catalog-in-use] De back-upmap lezen is mislukt: de catalogus is in gebruik
    [catalog-damaged] De back-upmap lezen is mislukt: de catalogus is beschadigd: { $technical-details }
   *[raw] De back-upmap lezen is mislukt: { $technical-details }
}
backup-error-restore = { $kind ->
    [restore-from-itself] De catalogus is niet hersteld: dit bestand is de catalogus zelf. Kies een back-up
    [backup-missing] De catalogus is niet hersteld: de back-up is verdwenen: { $path }
    [damaged-copy] De catalogus is niet hersteld: de kopie wijkt af van het originele bestand
    [catalog-unsupported-version] De catalogus is niet hersteld: schemaversie { $found } van de catalogus is nieuwer dan de ondersteunde versie { $supported }
    [catalog-not-found] De catalogus is niet hersteld: catalogus niet gevonden op pad: { $path }
    [catalog-in-use] De catalogus is niet hersteld: de catalogus is in gebruik
    [catalog-damaged] De catalogus is niet hersteld: de catalogus is beschadigd: { $technical-details }
   *[raw] De catalogus is niet hersteld: { $technical-details }
}
backup-catalog-open-status = { $kind ->
    [restore-from-itself] Catalogus niet beschikbaar, bewerkingen worden niet opgeslagen: dit bestand is de catalogus zelf. Kies een back-up
    [backup-missing] Catalogus niet beschikbaar, bewerkingen worden niet opgeslagen: de back-up is verdwenen: { $path }
    [damaged-copy] Catalogus niet beschikbaar, bewerkingen worden niet opgeslagen: de kopie wijkt af van het originele bestand
    [catalog-unsupported-version] Catalogus niet beschikbaar, bewerkingen worden niet opgeslagen: schemaversie { $found } van de catalogus is nieuwer dan de ondersteunde versie { $supported }
    [catalog-not-found] Catalogus niet beschikbaar, bewerkingen worden niet opgeslagen: catalogus niet gevonden op pad: { $path }
    [catalog-in-use] Catalogus niet beschikbaar, bewerkingen worden niet opgeslagen: de catalogus is in gebruik
    [catalog-damaged] Catalogus niet beschikbaar, bewerkingen worden niet opgeslagen: de catalogus is beschadigd: { $technical-details }
   *[raw] Catalogus niet beschikbaar, bewerkingen worden niet opgeslagen: { $technical-details }
}
backup-catalog-open-problem = { $kind ->
    [restore-from-itself] De catalogus kan niet worden geopend: dit bestand is de catalogus zelf. Kies een back-up
    [backup-missing] De catalogus kan niet worden geopend: de back-up is verdwenen: { $path }
    [damaged-copy] De catalogus kan niet worden geopend: de kopie wijkt af van het originele bestand
    [catalog-unsupported-version] De catalogus kan niet worden geopend: schemaversie { $found } van de catalogus is nieuwer dan de ondersteunde versie { $supported }
    [catalog-not-found] De catalogus kan niet worden geopend: catalogus niet gevonden op pad: { $path }
    [catalog-in-use] De catalogus kan niet worden geopend: de catalogus is in gebruik
    [catalog-damaged] De catalogus kan niet worden geopend: de catalogus is beschadigd: { $technical-details }
   *[raw] De catalogus kan niet worden geopend: { $technical-details }
}
closing-backup-question = Back-up van de catalogus maken voor het afsluiten?
closing-backup-accept = Back-uppen en afsluiten
closing-backup-without = Sluiten zonder back-up
closing-backup-failed-title = Er is geen back-up van de catalogus gemaakt
closing-backup-close-anyway = Toch afsluiten
closing-export-title = Foto's worden nog geëxporteerd
closing-export-waiting-current = Lumenark sluit na de huidige foto
closing-export-waiting = Lumenark sluit na de export
closing-export-hint = Als u nu stopt, kunt u de volgende keer met de rest doorgaan.
closing-work-finish = Voltooien en daarna sluiten
closing-work-stop = Stoppen en sluiten
closing-work-cancel-hint = Niet sluiten
updating-failed-title = Er is geen back-up van de bibliotheek gemaakt
updating-warning = Deze versie van Lumenark moet uw bibliotheek bijwerken. Oudere versies kunnen hem daarna niet openen en zonder back-up kunt u niet terug.
updating-continue = Bijwerken zonder back-up
updating-close = Lumenark afsluiten
# { $name } is a raw chosen filename; { $time } is a raw formatted timestamp.
backup-restore-file-question = { $name } herstellen?
backup-restore-list-question = De back-up van { $time } herstellen?
backup-restore-question-text = De bibliotheek en alle bewerkingen gaan terug naar hoe ze toen waren. Wijzigingen sindsdien gaan verloren, tenzij u de back-up herstelt die nu wordt gemaakt. Fotobestanden veranderen niet. De importgeschiedenis wordt gewist, ook van imports die niet zijn afgerond.
backup-restore-accept = Herstellen
backup-restore-with-settings = Ook instellingen en voorinstellingen herstellen
backup-restore-with-settings-hint = Voegt ook ontbrekende kleurenprofielen (ICC) toe. De instellingen van back-ups blijven zoals ze zijn
backup-restore-missing-add-ons = Ontbrekende looks, cameraprofielen en plug-ins worden altijd toegevoegd.
# One complete message owns all restore-report punctuation and word order.
# Presence keys are stable: zero/nonzero, missing/other, and none/present.
# { $count } and { $added } are numeric plural operands. { $added } is only an
# aggregate count: these legacy aggregate branches do not claim per-kind counts.
# { $damaged } is a raw path; { $problem } is rendered from its own stable status.
backup-restore-summary = Catalogus hersteld, met { $count ->
    [one] { $count } foto
   *[other] { $count } foto's
}{ $damaged-kind ->
    [zero] { "" }
   *[nonzero] . Het beschadigde exemplaar wordt bewaard als { $damaged }
}{ $settings-kind ->
    [missing] . De back-up bevat geen instellingen en voorinstellingen
   *[other] { "" }
}{ $problem-kind ->
    [none] { "" }
   *[present] . { $problem }
}{ $added-kind ->
    [zero] { "" }
   *[nonzero] . Toegevoegd { $added ->
        [one] { $added } look, profiel of plug-in
       *[other] { $added } looks, profielen of plug-ins
    }
}
backup-settings-restore-failed = De instellingen en voorinstellingen zijn niet hersteld: { $technical-details }
backup-add-ons-title = Sommige foto's kunnen er anders uitzien
backup-add-ons-missing-label = Foto's gebruiken deze, maar ze staan niet op deze computer:
backup-add-ons-missing-help = Importeer looks en cameraprofielen onder “Looks” in Ontwikkelen en installeer plug-ins in de instellingen. De foto's behouden hun bewerkingen en zien er daarna weer uit als voorheen.
backup-add-ons-failed-label = Deze zijn beschadigd in de back-up of konden niet worden opgeslagen:
backup-add-ons-other-versions-label = Deze plug-ins zijn geïnstalleerd in een andere versie, die is bewaard:
backup-add-on-failure-look-list = de lijst met looks
backup-add-on-failure-plugin-disabled-list = de lijst met plug-ins die zijn uitgeschakeld
# Raw names and freshly rendered stable failure descriptions use these complete
# list messages. The recursive `rest` value is never cached.
backup-add-on-list-one = { $name }
backup-add-on-list-two = { $first }, { $second }
backup-add-on-list-many = { $first }, { $rest }

# Shared with the parent Import session; integration keeps one copy of each.
# { $technical-details } is a raw, untranslated diagnostic, identified as
# technical details and never claimed as translated.
technical-details = Technische details: { $technical-details }

# One foreign develop field issue. { $property } and { $value } are raw,
# untranslated values. { $kind } is a stable app-side key. { $value-kind } is
# "zero" without a value and "nonzero" with one; the punctuation is in
# placeables so no quotation marks render literally.
develop-field-issue = { $property }: { $kind ->
    [invalid-value] ongeldige waarde
    [out-of-range] buiten het ondersteunde bereik
    [duplicate-property] dubbele eigenschap
    [unsupported-process-version] niet-ondersteunde procesversie
    [missing-process-version] procesversie ontbreekt
    [conflicting-settings] conflicterende instellingen
    [native-graph-present] native Lumenark-bewerkingsgraaf heeft voorrang
    [catalog-conflict] catalogusbewerkingen vereisen expliciete bevestiging
   *[unsupported-field] niet-ondersteund ontwikkelveld
}{ $value-kind ->
    [zero] { "" }
   *[nonzero] { " (" }{ $value }{ ")" }
}

# Shared count messages; integration keeps one copy of each. Photo-only counts
# use status-photo-count above.
status-video-count = { $count ->
    [one] { $count } video
   *[other] { $count } video's
}
status-photo-and-video-count = { $photos ->
    [one] { $photos } foto
   *[other] { $photos } foto's
} en { $videos ->
    [one] { $videos } video
   *[other] { $videos } video's
}

# Generic action labels shared by several Library dialogs.
action-save = Opslaan
action-add = Toevoegen
action-delete = Verwijderen
action-edit = Bewerken
action-remove = Verwijderen
action-replace = Vervangen
action-rename = Hernoemen
action-change = Wijzigen
action-stop = Stoppen
action-merge = Samenvoegen
library-stopping = Stoppen…

# Library module: the view, grid, loupe, and compare. Filenames, paths, and
# raw diagnostics are values, not translated fragments.
library-error-read = De bibliotheek kon niet worden gelezen: { $technical-details }
library-error-change = De bibliotheek kon niet worden gewijzigd: { $technical-details }
library-status-opening-video = { $filename } wordt geopend in de videospeler…
library-status-removed-from-folder = Verwijderd uit de map: { $count ->
    [one] { $count } foto
   *[other] { $count } foto's
}
library-status-keyword-removed = Trefwoord verwijderd: { $count ->
    [one] { $count } foto
   *[other] { $count } foto's
}
library-not-available = De bibliotheek is niet beschikbaar. U kunt nog steeds losse foto's openen.
library-open-photo = Foto openen…
library-no-match = Geen foto voldoet aan het filter.
library-no-photos-here = Hier zijn geen foto's. Sleep er enkele naar een map om ze toe te voegen.
library-empty = Uw bibliotheek is leeg
library-import-photos = Foto's importeren…
library-copy-badge = Kopie { $variant }
library-new-feedback-badge = 💬 { $count } nieuw
library-missing = Ontbreekt
library-open = Openen
library-export = Exporteren…
library-export-hint = Exporteer de geselecteerde foto's
library-edits-menu = Bewerkingen
library-edits-menu-hint = Kopieer en plak bewerkingen, gebruik voorinstellingen of stel opnieuw in
library-folders-menu = Mappen
library-change-capture-time = Opnametijd wijzigen…
library-change-capture-time-hint = Als de klok van de camera niet klopte
library-remove-from-library = Uit de bibliotheek verwijderen…
library-delete-from-disk = ⚠ Van schijf verwijderen…
library-delete-from-disk-hint = Verplaats originelen, XMP-sidecars en begeleidende RAW+JPEG-bestanden naar de prullenbak van het besturingssysteem. Dit is geen verwijdering uit alleen de catalogus
library-open-hint-video = Speel deze video af in de standaardspeler van het systeem
library-open-hint-awaited = Toon het voorbeeld van deze foto
library-open-hint-edit = Bewerk deze foto
library-no-preview = Geen voorbeeld
library-missing-codec-heic = { $os ->
    [linux] HEIC-foto's hebben libheif met een decoder voor HEVC nodig. Installeer op Fedora libheif-freeworld uit RPM Fusion; op Ubuntu en Debian libheif1 en libheif-plugin-libde265. Start de app daarna opnieuw
    [windows] HEIC-foto's hebben “HEIF Image Extensions” en “HEVC Video Extensions” uit de Microsoft Store nodig. Start de app daarna opnieuw
    [macos] HEIC-foto's hebben een systeem-HEVC-decoder nodig. Start de app daarna opnieuw
   *[other] HEIC-foto's kunnen op dit systeem niet worden geopend
}
library-missing-codec-avif = { $os ->
    [linux] AVIF-foto's hebben libheif met een AV1-decoder nodig. Installeer libheif en de bijbehorende AV1-decoderplug-in (pakketnamen verschillen per distributie). Start de app daarna opnieuw
    [windows] AVIF-foto's hebben libheif met een geïnstalleerde AV1-decoder nodig. Start de app daarna opnieuw
    [macos] AVIF-foto's hebben libheif met een geïnstalleerde AV1-decoder nodig. Start de app daarna opnieuw
   *[other] AVIF-foto's hebben libheif met een geïnstalleerde AV1-decoder nodig. Start de app daarna opnieuw
}
library-missing-codec-jxl = { $os ->
    [linux] JPEG XL-foto's hebben libjxl nodig. Installeer op Fedora libjxl; op Ubuntu en Debian libjxl0.7 of libjxl0.11. Start de app daarna opnieuw
    [windows] JPEG XL-foto's hebben libjxl nodig. Installeer de JPEG XL-bibliotheek voor uw besturingssysteem, bijvoorbeeld met Homebrew op macOS. Start de app daarna opnieuw
    [macos] JPEG XL-foto's hebben libjxl nodig. Installeer de JPEG XL-bibliotheek voor uw besturingssysteem, bijvoorbeeld met Homebrew op macOS. Start de app daarna opnieuw
   *[other] JPEG XL-foto's hebben libjxl nodig. Installeer de JPEG XL-bibliotheek voor uw besturingssysteem, bijvoorbeeld met Homebrew op macOS. Start de app daarna opnieuw
}
library-missing-codec-webp-decode = { $os ->
    [linux] WebP-foto's hebben libwebp nodig. Installeer op Fedora libwebp; op Ubuntu en Debian libwebp7. Start de app daarna opnieuw
    [windows] WebP-foto's hebben libwebp nodig. Installeer de WebP-bibliotheek voor uw besturingssysteem, bijvoorbeeld met Homebrew op macOS. Start de app daarna opnieuw
    [macos] WebP-foto's hebben libwebp nodig. Installeer de WebP-bibliotheek voor uw besturingssysteem, bijvoorbeeld met Homebrew op macOS. Start de app daarna opnieuw
   *[other] WebP-foto's hebben libwebp nodig. Installeer de WebP-bibliotheek voor uw besturingssysteem, bijvoorbeeld met Homebrew op macOS. Start de app daarna opnieuw
}
library-missing-codec-webp-export = { $os ->
    [linux] WebP-export heeft libwebp en libwebpmux nodig. Installeer op Fedora libwebp; op Ubuntu en Debian libwebp7 en libwebpmux3. Start de app daarna opnieuw
    [windows] WebP-export heeft libwebp en libwebpmux nodig. Installeer beide WebP-bibliotheken voor uw besturingssysteem, bijvoorbeeld met Homebrew op macOS. Start de app daarna opnieuw
    [macos] WebP-export heeft libwebp en libwebpmux nodig. Installeer beide WebP-bibliotheken voor uw besturingssysteem, bijvoorbeeld met Homebrew op macOS. Start de app daarna opnieuw
   *[other] WebP-export heeft libwebp en libwebpmux nodig. Installeer beide WebP-bibliotheken voor uw besturingssysteem, bijvoorbeeld met Homebrew op macOS. Start de app daarna opnieuw
}
library-not-for-videos = Dit werkt alleen met foto's. Dubbelklik op een video om hem af te spelen
library-back-to-grid = Terug naar het raster (Esc)
library-no-reference-photo = Geen referentiefoto
library-loading = Laden…
library-reference = Referentie
library-candidate = Kandidaat
library-previous-candidate = Vorige kandidaat (pijltje links)
library-next-candidate = Volgende kandidaat (pijltje rechts)
library-right-filename = Rechts: { $filename }
library-no-photo-selected = Geen foto geselecteerd
library-back-to-grid-button = Terug naar raster
library-previous-photo = Vorige foto (pijltje links)
library-next-photo = Volgende foto (pijltje rechts)
library-position-of = { $position } van { $total }
library-grid = Raster
library-error-compare-preview = Het vergelijkingsvoorbeeld bijwerken is mislukt: { $technical-details }
library-error-preview-update = Het voorbeeld bijwerken is mislukt: { $technical-details }

# Library sidebar: places, folder and keyword trees, and their menus. Node
# names are user content and stay raw. { $shared } is "yes" or "no".
library-watch-folder = Een map bewaken…
library-watch-folder-hint = Importeer nieuwe foto's zodra ze in een map verschijnen, bijvoorbeeld tijdens het fotograferen met een verbonden camera
library-find-similar = Vergelijkbare foto's zoeken…
library-find-similar-hint = Vergelijkt hoe de foto's die nu worden getoond eruitzien, bijvoorbeeld om kleinere kopieën te vinden. Dit leest elke foto één keer, wat lang kan duren, maar er verandert niets totdat u beslist
library-all-photos = Alle foto's
library-unsorted = In geen map
library-projects = Projecten
library-folders = Mappen
library-keywords = Trefwoorden
library-projects-empty = Maak een project om een reeks werk te groeperen.
library-folders-empty = Maak een map en sleep er foto's naartoe.
library-keywords-empty = Selecteer foto's om er trefwoorden aan toe te voegen.
library-project-settings-title = Projectinstellingen
library-default-develop-preset = Standaardontwikkelvoorinstelling
library-default-develop-preset-hint = Wordt toegepast wanneer een foto zonder bewerkingen binnen dit project wordt geopend
library-export-preset = Exportvoorinstelling
library-export-preset-hint = Wordt toegepast wanneer foto's van dit project worden geëxporteerd
library-project-disk-folder = Map op schijf
library-project-disk-folder-hint = Voor de bestanden van dit project, zoals nieuwe foto's en exports. Bestaande bestanden blijven waar ze zijn
library-project-disk-folder-none = Geen. Kies een map of voer het pad ervan in
library-project-disk-folder-note = Het bevat alleen bestanden. Bewerkingen, beoordelingen en trefwoorden blijven in de bibliotheek, dus een kopie van de map bevat ze niet.
library-project-originals-name = Submap voor nieuwe foto's
library-project-exports-name = Submap voor exports
library-project-folder-used = Deze map hoort bij het project “{ $project }”, ligt in de map ervan of bevat die. Kies een andere.
library-project-folder-names = De submappen hebben twee verschillende namen zonder tekens zoals / of : nodig
library-project-folder-missing = Deze map en de map eromheen bestaan niet of hun schijf is niet gekoppeld.
library-project-folder-relative = Voer het volledige pad van de map in.
library-project-folder-on-camera = Deze map staat op een camera of geheugenkaart. Kies er een op deze computer of een andere schijf.
library-project-folder-failed = De map kon niet worden gemaakt: { $technical-details }
library-project-folder-lost = De map van dit project is er niet. De schijf ervan is misschien niet gekoppeld. Als hij is verplaatst of hernoemd, kies dan de nieuwe plaats en sla op: foto's met dezelfde inhoud worden daar weer gevonden.
library-project-all-inside = Alle foto's van dit project zijn erin opgeslagen
library-project-elsewhere = { $count } van { $total } foto's zijn elders opgeslagen
library-show-them = Toon ze
library-only-elsewhere = Alleen foto's buiten de map op schijf van het project worden getoond
library-show-all-again = Alles tonen
library-status-already-in = Al in { $name }
library-status-added-to = { $count ->
    [one] { $count } foto
   *[other] { $count } foto's
} toegevoegd aan { $name }
library-delete-smart-folder-title = De slimme map { $name } verwijderen?
library-delete-smart-folder-text = { $shared ->
    [yes] Alle foto's blijven in de bibliotheek. Hij wordt hier niet meer gesynchroniseerd, maar blijft in de Hub en op andere computers. U kunt dit ongedaan maken totdat u Lumenark afsluit.
   *[no] Alle foto's blijven in de bibliotheek. U kunt dit ongedaan maken totdat u Lumenark afsluit.
}
library-delete-folder-title = De map { $name } verwijderen?
library-delete-folder-text = { $shared ->
    [yes] De submappen worden ook verwijderd. Alle foto's blijven in de bibliotheek. Hij wordt hier niet meer gesynchroniseerd, maar blijft in de Hub en op andere computers. U kunt dit ongedaan maken totdat u Lumenark afsluit.
   *[no] De submappen worden ook verwijderd. Alle foto's blijven in de bibliotheek. U kunt dit ongedaan maken totdat u Lumenark afsluit.
}
library-delete-keyword-title = Het trefwoord { $name } verwijderen?
library-delete-keyword-text = Het wordt van alle foto's verwijderd, samen met de trefwoorden erin. De foto's blijven in de bibliotheek. U kunt dit ongedaan maken totdat u Lumenark afsluit.
library-folders-hint = Mappen bestaan alleen in Lumenark. Een foto kan in meerdere ervan staan en het bestand wordt nooit verplaatst
library-keywords-hint = Een foto met een trefwoord wordt ook gevonden via de trefwoorden eromheen
library-header-menu-hint = Wijzig wat hieronder is geselecteerd
library-header-menu-disabled-hint = Selecteer hieronder eerst iets
library-new-folder-hint = Nieuwe map
library-new-keyword-hint = Nieuw trefwoord
library-shared-project-locked = U mag dit gedeelde project niet wijzigen
library-shared-project-menu = Gedeeld project…
library-invite-members = Uitnodigen en leden…
library-members = Leden…
library-sync-now = Nu synchroniseren
library-stop-sharing = Delen stoppen…
library-leave = Verlaten…
library-share = Delen…
library-edit-rule = Regel bewerken
library-project-settings-menu = Projectinstellingen…
library-import-into-folder = Importeren in map…
library-new-subfolder = Nieuwe submap
library-new-keyword-inside = Nieuw trefwoord erin
library-move-to = Verplaatsen naar
library-top-level = Hoogste niveau
library-merge-into = Samenvoegen in
library-merge-into-hint = Vervang dit trefwoord op alle foto's door een ander
library-delete-menu = Verwijderen…
library-none-choice = — geen —

# Library filter bar and smart-folder rule editing. { $color } is a stable
# app-side key (the canonical catalog value), not translated data.
library-search-hint = Zoeken
library-at-least = Minstens
library-flag-picks = Uitgelicht
library-flag-none = Geen vlag
library-flag-rejects = Afgewezen
library-flag-pick = Uitlichten
library-flag-reject = Afwijzen
library-date-from = Van
library-date-to = tot
library-any-time = Altijd
library-last-days = Afgelopen { $days } dagen
library-any-camera = Elke camera
library-any-lens = Elke lens
library-selected-cameras = { $count } camera's
library-selected-lenses = { $count } lenzen
library-clear-filter = Filter wissen
library-shown-selected = { $shown } van { $total } getoond, { $selected } geselecteerd
library-select-all = Alles selecteren
library-select-none = Niets selecteren
library-save-as-smart-folder = Opslaan als slimme map
library-save-as-smart-folder-hint = Een map die altijd de foto's bevat die nu worden getoond, en nieuwe die voldoen
library-rule-of = Regel van { $name }:
library-rule-hint = Kies links een map of trefwoord en boven een filter.
library-save-rule = Regel opslaan
library-save-rule-disabled-hint = Een slimme map kan niet op een andere slimme map zijn gebaseerd
library-match-all = Alle
library-match-all-hint = Aan alle voorwaarden moet zijn voldaan (EN)
library-match-any = Een
library-match-any-hint = Aan een voorwaarde kan zijn voldaan (OF)
library-photo-size-hint = Grootte van de foto's
library-second-window-hint = Toon de geselecteerde foto groot op een ander scherm
library-second-window = Tweede venster
library-focus-mode-hint = Toon alleen de foto, zonder panelen
library-focus-mode = Focusmodus
library-select-photo-first = Selecteer eerst een foto
library-compare = Vergelijken
library-compare-hint = Vergelijk twee foto's naast elkaar
library-loupe = Loep
library-loupe-hint = Toon de geselecteerde foto groot
library-grid-hint = Toon kleine foto's
library-date-hint = Jaar-maand-dag
library-color-label = { $color ->
    [red] Rood
    [orange] Oranje
    [yellow] Geel
    [green] Groen
    [blue] Blauw
    [purple] Paars
   *[magenta] Magenta
}

# Library details panel. Keyword paths and file names are user content.
library-select-photo-hint = Selecteer een foto om hem te beoordelen of aan mappen toe te voegen.
library-double-click-hint = Dubbelklik op een foto om hem te bewerken of op een video om hem af te spelen.
library-edits-menu-button = Bewerkingen ⏷
library-folders-menu-button = Mappen ⏷
library-shared-no-edit = U mag sommige van deze foto's van gedeelde projecten niet bewerken.
library-suggest-keywords = Trefwoorden suggereren
library-suggest-keywords-hint = Laat AI trefwoorden voor de geselecteerde foto's vinden
library-file-missing = Het bestand ontbreekt
library-file = Bestand
library-jpeg = JPEG
library-taken = Opgenomen
library-size = Grootte
# An example of a keyword below another one.
library-keyword-example-hint = Plaatsen/Italië
library-keyword-remove-hint = { $path }{ "\u000A" }Klik om te verwijderen
library-keyword-removable = { $name } ✖
library-keyword-removable-count = { $name } ({ $count }) ✖
library-new-folder-button = + Nieuwe map
library-remove-from-folder = Uit deze map verwijderen
library-remove-from-folder-hint = De foto blijft in de bibliotheek en in de andere mappen

# Library capture-time dialog. Dates, offsets, and zone names are raw values;
# EXIF and XMP are technical tokens.
library-capture-time-title = De opnametijd wijzigen van { $count ->
    [one] { $count } foto
   *[other] { $count } foto's
}
library-capture-time-originals-stay = De originele bestanden blijven zoals ze zijn.
library-capture-time-local-unchanged = Lokale datum- en tijdwaarden blijven ongewijzigd.
library-unknown = Onbekend
library-new-utc-offset = Nieuwe UTC-offset: { $offset }
library-capture-time-restore-original = Herstel de waarde van het originele bestand, inclusief de offset en zone.
library-capture-time-offset-error = Voer een offset in zoals +02:00 of -05:30, of laat hem leeg
library-capture-time-exact-error = Voer een datum en tijd in zoals 2025-12-31 18:30:00
library-reset-to-original = Terugzetten naar origineel
library-move-by-amount = Verplaatsen met een hoeveelheid
library-move-by-amount-hint = Bijvoorbeeld na een reis met de verkeerde tijdzone
library-later = Later
library-earlier = Eerder
library-days = Dagen
library-hours = Uren
library-minutes = Minuten
library-seconds = Seconden
library-exact-time-of-photo = Voer de exacte tijd van een foto in
library-exact-time-hint = Bijvoorbeeld van een klok in de foto of van een andere camera
library-others-move-same = De andere verplaatsen met dezelfde hoeveelheid.
library-year-month-day-hours-minutes = Jaar-maand-dag uren:minuten
library-change-utc-offset = De UTC-offset wijzigen
library-change-utc-offset-hint = Bijvoorbeeld +02:00 of -05:30. Benoemde zones worden niet omgezet.
library-offset-empty-hint = Laat leeg wanneer de offset onbekend is. Lokale tijden blijven ongewijzigd.
library-same-offset-all = Dezelfde offset wordt op elke geselecteerde foto toegepast.
library-previous-photo-hint = Vorige foto
library-next-photo-hint = Volgende foto
library-photo = Foto
library-now = Nu
library-new = Nieuw
library-stays-as-it-is = Blijft zoals het is
library-and-more = En { $count } meer
library-no-time-to-change = Zonder een tijd om te wijzigen, dus ze blijven zoals ze zijn: { $count ->
    [one] { $count } foto
   *[other] { $count } foto's
}
library-status-capture-time-changed = Opnametijd gewijzigd: { $count ->
    [one] { $count } foto
   *[other] { $count } foto's
}
library-status-capture-time-offset-changed = Offset van opnametijd gewijzigd: { $count ->
    [one] { $count } foto
   *[other] { $count } foto's
}
library-status-capture-time-reset = Opnametijd teruggezet: { $count ->
    [one] { $count } foto
   *[other] { $count } foto's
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
        [estimated] geschat uit de bestandswijziging
        [edited] bewerkt
       *[legacy] verouderd
    }
    [offset-provenance] { $time } — { $offset }, { $provenance-kind ->
        [none] { "" }
        [exif] EXIF
        [xmp] XMP
        [estimated] geschat uit de bestandswijziging
        [edited] bewerkt
       *[legacy] verouderd
    }
    [zone-provenance] { $time } — { $zone }, { $provenance-kind ->
        [none] { "" }
        [exif] EXIF
        [xmp] XMP
        [estimated] geschat uit de bestandswijziging
        [edited] bewerkt
       *[legacy] verouderd
    }
   *[offset-zone-provenance] { $time } — { $offset }, { $zone }, { $provenance-kind ->
        [none] { "" }
        [exif] EXIF
        [xmp] XMP
        [estimated] geschat uit de bestandswijziging
        [edited] bewerkt
       *[legacy] verouderd
    }
}

# Library comment thread. Author names and comment bodies are user content.
library-comments = Reacties
library-comments-multiple = Reacties worden per foto bewerkt. Selecteer één foto om de reacties ervan te lezen en te schrijven.
library-comments-video = Video's hebben in deze versie geen reacties.
library-no-comments-yet = Nog geen reacties.
library-comment-signed-hint = Nieuwe reacties zijn ondertekend met “{ $author }”. Wijzig de naam in de instellingen voor Samenwerken.
library-write-comment = Reactie schrijven
library-delete-comment-question = Deze reactie verwijderen?
library-status-comment-added = Reactie toegevoegd
library-status-comment-saved = Reactie opgeslagen
library-status-comment-deleted = Reactie verwijderd

# Library description and custom-field editors. { $field } and { $name } are
# stable keys or raw user content; custom field labels are user content.
library-description-field = { $field ->
    [title] Titel
    [caption] Onderschrift
    [creator] Maker
   *[copyright] Auteursrecht
}
library-description-field-in-text = { $field ->
    [title] titel
    [caption] onderschrift
    [creator] maker
   *[copyright] auteursrecht
}
library-gps-location-in-text = GPS-locatie
library-custom-field = Aangepast veld
library-custom-field-in-text = “{ $name }”
library-remove-field-hint = { $field } verwijderen
library-status-description-changed = { $field-kind ->
    [fixed] { $field ->
        [title] Titel
        [caption] Onderschrift
        [creator] Maker
        [location] GPS
       *[copyright] Auteursrecht
    }
    [custom] { $name }
   *[custom-missing] Aangepast veld
} gewijzigd: { $count ->
    [one] { $count } foto
   *[other] { $count } foto's
}
library-remove-field-question = { $field } van { $count ->
    [one] { $count } foto
   *[other] { $count } foto's
} verwijderen?
library-replace-field-question = { $field } van { $count ->
    [one] { $count } foto
   *[other] { $count } foto's
} vervangen?
library-description-question-text = Sommige hebben er al een.
library-fill-creator-copyright = Maker en auteursrecht invullen
library-fill-creator-copyright-hint = Gebruik de teksten uit de instellingen waar ze ontbreken
library-status-creator-copyright-changed = Maker en auteursrecht: { $count ->
    [one] { $count } foto
   *[other] { $count } foto's
} gewijzigd
library-custom-fields-button = Aangepaste velden…
library-custom-fields-hint = Voeg velden toe voor andere informatie, zoals een klant of een opdrachtnummer
library-fill-in-menu = Invullen ⏷
library-fill-in-hint = Gebruik een sjabloon voor aangepaste velden die nog geen waarde hebben
library-status-template-nothing = { $name }: er was niets in te vullen
library-status-template-changed = { $name }: { $count ->
    [one] { $count } foto
   *[other] { $count } foto's
} gewijzigd
library-error-gps-location = Dit is geen GPS-locatie: gebruik graden zoals 48.505, 2.26
library-different-values = Verschillende waarden
library-location-hint = Zoals 48.505, 2.26
library-error-find-photos-without-metadata = Foto's zonder metagegevens vinden is mislukt: { $technical-details }
library-error-read-photos-metadata = De metagegevens van foto's lezen is mislukt: { $technical-details }
library-template-added-hint = Toegevoegd aan geïmporteerde foto's die geen maker of auteursrecht hebben.
library-your-name-hint = Uw naam
library-copyright-hint = © { "{year}" } Uw naam
library-year-hint = { "{year}" } is het jaar waarin een foto is gemaakt.

# Library photo merging. { $kind } and { $projection } are stable app-side
# keys; file names are raw values.
library-merge-to-hdr = Samenvoegen tot HDR…
library-merge-to-hdr-hint = Maakt één foto van RAW-foto's van dezelfde scène met verschillende belichtingen. Hij heeft details in lichte en donkere delen en kan als een RAW-foto worden bewerkt
library-merge-to-panorama = Samenvoegen tot panorama…
library-merge-to-panorama-hint = Maakt één brede foto van overlappende RAW-foto's. Hij kan als een RAW-foto worden bewerkt
library-status-merge-wait = Wacht tot de andere foto's zijn samengevoegd
library-status-merge-select-two = Selecteer minstens twee verschillende foto's
library-merge-title = Samenvoegen van { $count ->
    [one] { $count } foto
   *[other] { $count } foto's
} tot { $kind ->
    [hdr] HDR
   *[panorama] een panorama
}
library-merge-saved-as = Hij wordt als DNG-bestand naast de foto's opgeslagen. Ze blijven zoals ze zijn.
library-merge-problem-raw-only = Alleen RAW-foto's kunnen worden samengevoegd
library-merge-problem-too-many = Selecteer hoogstens { $max } foto's
library-merge-problem-cameras = De foto's komen van verschillende camera's
library-status-merging = Foto's samenvoegen…
library-status-merging-stopped = Samenvoegen is gestopt
library-error-merge = De foto's samenvoegen is mislukt: { $technical-details }
library-merge-progress = Foto's samenvoegen
library-hdr-description = De nieuwe foto lijkt op die met de middelste belichting, maar behoudt details in lichte en donkere delen. Verlaag in Ontwikkelen de Belichting en verhoog de Schaduwen om ze te tonen.
library-hdr-align = Foto's uitlijnen
library-hdr-align-hint = Voor foto's die zonder statief zijn genomen
library-hdr-remove-movement = Beweging verwijderen
library-hdr-remove-movement-hint = Gebruikt alleen één foto waar iets bewoog, bijvoorbeeld personen of bladeren
library-panorama-description = De foto's moeten overlappen, bij voorkeur met een derde, en vanaf dezelfde plaats zijn genomen. Hun volgorde maakt niet uit.
library-projection = Projectie
library-projection-name = { $projection ->
    [automatic] Automatisch
    [perspective] Perspectief
    [cylinder] Cilinder
   *[sphere] Bol
}
library-projection-hint = { $projection ->
    [automatic] Kiest de projectie op basis van hoeveel de foto's tonen
    [perspective] Alle rechte lijnen blijven recht. Voor smalle beelden
    [cylinder] Verticale lijnen blijven recht. Voor brede beelden
   *[sphere] Voor beelden die breed en hoog zijn, tot helemaal rond
}
library-panorama-crop = Lege randen bijsnijden
library-panorama-crop-hint = De randen van een panorama zijn niet recht. Zonder deze optie zijn de delen eromheen zwart
library-status-merged = Samengevoegd tot { $name }{ $not-aligned-kind ->
    [zero] { "" }
   *[nonzero] { ". " }{ $not-aligned ->
        [one] { $not-aligned } foto kon niet worden uitgelijnd
       *[other] { $not-aligned } foto's konden niet worden uitgelijnd
    }
}

# Library missing-file search. Paths and reasons are raw values. { $state } is
# "stopped" or "finished"; the *-kind arguments are "zero" or "nonzero".
library-find-missing-file = Ontbrekend bestand zoeken…
library-find-missing-file-hint = Kies waar het bestand nu is. Andere ontbrekende foto's die op dezelfde manier zijn verplaatst, worden ook gevonden
library-search-folder-button = Een map doorzoeken op ontbrekende bestanden…
library-search-folder-hint = Zoekt alle ontbrekende bestanden van de bibliotheek in een map en de submappen ervan, op naam en inhoud
library-missing-files = Ontbrekende bestanden: { $count }
library-missing-files-hint = Hun bestanden zijn verplaatst, hernoemd of verwijderd, of de schijf is niet gekoppeld
library-show-only-these = Alleen deze tonen
library-status-wait-search-import = Wacht tot de huidige zoekopdracht of import is afgerond
library-status-looking-for-missing = Ontbrekende bestanden zoeken…
library-error-check-files = De bestanden controleren is mislukt: { $technical-details }
library-error-no-file-found = Er is geen bestand teruggevonden: { $technical-details }
library-stop-search = Zoeken stoppen
library-progress-of = { $done } van { $total }
library-status-search-result = { $state ->
    [stopped] Zoeken gestopt
   *[finished] Zoeken afgerond
}: { $found ->
    [one] { $found } foto
   *[other] { $found } foto's
} teruggevonden{ $companions-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $companions } JPEG-bestanden van RAW-foto's
}{ $missing-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $missing } nog steeds ontbrekend
}{ $failed-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $failed } niet gelezen
}{ $details-kind ->
    [zero] { "" }
   *[nonzero] { ": " }{ $technical-details }
}
library-find-file-dialog-title = { $name } zoeken
library-search-folder-dialog-title = Een map doorzoeken op ontbrekende bestanden

# Library RAW+JPEG pairs.
library-combine-pairs = RAW en JPEG combineren
library-combine-pairs-hint = Geselecteerde RAW- en JPEG- of HEIC-foto's met dezelfde naam worden één foto, als ze in dezelfde map staan of op hetzelfde moment zijn genomen. De bestanden blijven waar ze zijn
library-separate-pairs = RAW en JPEG scheiden
library-separate-pairs-hint = De JPEG wordt een eigen foto, met dezelfde metagegevens maar zonder bewerkingen
library-error-find-pairs = RAW- en JPEG-paren vinden is mislukt: { $technical-details }
library-status-pairs-not-combined-copies = Niet gecombineerd, omdat de JPEG virtuele kopieën heeft. Verwijder die eerst
library-status-pairs-none-selected = Er zijn geen RAW- en JPEG-foto's met dezelfde naam geselecteerd
library-status-pairs-combined = RAW en JPEG gecombineerd: { $count ->
    [one] { $count } foto
   *[other] { $count } foto's
}
library-error-combine-pairs = RAW en JPEG combineren is mislukt: { $technical-details }
library-pair-question-title = RAW en JPEG combineren van { $count ->
    [one] { $count } foto
   *[other] { $count } foto's
}?
library-pair-question-text = De RAW- en de JPEG-foto hebben verschillende beoordelingen, labels, vlaggen of teksten, of de JPEG heeft bewerkingen. Welke wilt u bewaren? Trefwoorden en mappen van beide blijven behouden.
action-combine = Combineren
library-pair-raw-choice = Die van de RAW-foto
library-pair-raw-hint = Bewerkingen van de JPEG-foto worden verwijderd. Dit kan niet ongedaan worden gemaakt.
library-pair-jpeg-choice = Die van de JPEG-foto
library-pair-jpeg-hint = Als hij bewerkingen heeft, vervangen die die van de RAW-foto, die in de geschiedenis blijven. Ze kunnen er op een RAW-foto anders uitzien.
library-error-separate-pairs = RAW en JPEG scheiden is mislukt: { $technical-details }
library-status-pairs-separated = RAW en JPEG gescheiden: { $count ->
    [one] { $count } foto
   *[other] { $count } foto's
}{ $failed-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $failed } mislukt
}{ $details-kind ->
    [zero] { "" }
   *[nonzero] { ": " }{ $technical-details }
}

# Library similar-photo search and review. { $state } is "stopped", "no-new",
# "none", or "found"; { $choice } is "skip", "replace", or "keep-both"; the
# *-kind and sep-* arguments are stable app-side keys.
library-status-looking-for-similar = Vergelijkbare foto's zoeken…
library-error-find-similar = Vergelijkbare foto's vinden is mislukt: { $technical-details }
library-similar-photos-button = Vergelijkbare foto's: { $count ->
    [one] { $count } groep
   *[other] { $count } groepen
}…
library-show-kept-button = Toon { $count ->
    [one] { $count } foto
   *[other] { $count } foto's
} van eerder…
library-show-kept-hint = Beslis opnieuw over vergelijkbare foto's die u wilde bewaren
library-similar-stop-hint = Foto's die al zijn vergeleken, worden de volgende keer niet opnieuw gelezen
library-similar-progress-hint = Vergelijkbare foto's zoeken
library-status-similar-found = { $state ->
    [stopped] Zoeken naar vergelijkbare foto's gestopt. De volgende gaat daar verder
    [no-new] Geen nieuwe vergelijkbare foto's tussen { $count ->
        [one] { $count } foto
       *[other] { $count } foto's
    }
    [none] Geen vergelijkbare foto's tussen { $count ->
        [one] { $count } foto
       *[other] { $count } foto's
    }
   *[found] { $groups ->
        [one] { $groups } groep
       *[other] { $groups } groepen
    } met vergelijkbare foto's tussen { $count ->
        [one] { $count } foto
       *[other] { $count } foto's
    }
}{ $kept-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $kept } van eerder
}{ $left-out-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $left-out } niet vergeleken
}
library-similar-choice-name = { $choice ->
    [skip] Verwijderen
    [replace] Vervangen
   *[keep-both] Beide bewaren
}
library-similar-choice-description = { $choice ->
    [skip] Alleen de foto links bewaren
    [replace] Bestand van de foto rechts, bewerkingen van die links
   *[keep-both] Beide blijven en worden niet meer samen gevonden
}
library-similar-choice-key-hint = { $choice ->
    [skip] De foto rechts wordt uit de bibliotheek verwijderd wanneer u het toepast.
    [replace] De foto links behoudt alles behalve het bestand. De vermelding rechts wordt verwijderd met de eigen bewerkingen. Het vorige bestand blijft op schijf.
   *[keep-both] Tot een van beide een ander bestand krijgt.
} Ook toets { $number }
library-similar-choice-disabled-hint = Een RAW-bestand en een ander formaat kunnen elkaar niet vervangen, en foto's die uit een RAW- en een JPEG-bestand bestaan ook niet
library-similar-kept-before = Eerder bewaard
library-similar-undecided = Niet besloten
library-similar-stays = Blijft
library-similar-similar = Vergelijkbaar
library-similar-better-hint = Hij blijft in plaats van de foto links, en u beslist later over die
library-similar-remove-rest = De rest verwijderen
library-similar-remove-rest-hint = Verwijder alle foto's van deze groep waarover u niet heeft besloten. Er gebeurt niets voordat u uw keuzes toepast
library-similar-measuring = De scherpte vergelijken…
library-similar-undecided-count = { $count } niet besloten
library-similar-apply = Keuzes toepassen
library-similar-apply-confirm = Keuzes toepassen…
library-similar-apply-disabled-hint = Er zijn nog geen keuzes. Niet-besliste foto's blijven
library-similar-decisions-summary = Verwijderen: { $removed } · Vervangen: { $replaced } · Bewaren: { $kept }
library-status-similar-applied = Vergelijkbare foto's: { $replaced-kind ->
    [zero] { "" }
   *[nonzero] { $replaced } vervangen
}{ $removed-kind ->
    [zero] { "" }
   *[nonzero] { $sep-removed ->
        [yes] { ", " }
       *[no] { "" }
    }{ $removed } verwijderd
}{ $kept-kind ->
    [zero] { "" }
   *[nonzero] { $sep-kept ->
        [yes] { ", " }
       *[no] { "" }
    }{ $kept } bewaard
}
library-similar-question-text = { $replaced-kind ->
    [zero] { "" }
   *[nonzero] { $replaced ->
        [one] { $replaced } foto krijgt een ander bestand en behoudt de bewerkingen.
       *[other] { $replaced } foto's krijgen een ander bestand en behouden de bewerkingen.
    }
}{ $removed-kind ->
    [zero] { "" }
   *[nonzero] { $sep-removed ->
        [yes] { " " }
       *[no] { "" }
    }{ $removed ->
        [one] { $removed } foto wordt verwijderd, met virtuele kopieën, bewerkingen, beoordelingen en trefwoorden.
       *[other] { $removed } foto's worden verwijderd, met virtuele kopieën, bewerkingen, beoordelingen en trefwoorden.
    }
}{ $kept-kind ->
    [zero] { "" }
   *[nonzero] { $sep-kept ->
        [yes] { " " }
       *[no] { "" }
    }{ $kept ->
        [one] { $kept } foto blijft bewaard en wordt niet meer als vergelijkbaar gevonden.
       *[other] { $kept } foto's blijven bewaard en worden niet meer als vergelijkbaar gevonden.
    }
}
library-similar-close-question = Sluiten zonder { $count ->
    [one] { $count } keuze
   *[other] { $count } keuzes
} toe te passen?
library-similar-close-text = Alle foto's blijven zoals ze zijn.
action-close = Sluiten
library-similar-apply-question = { $count ->
    [one] { $count } keuze
   *[other] { $count } keuzes
} toepassen?
action-apply = Toepassen
library-similar-undo-hint = U kunt dit ongedaan maken totdat u Lumenark afsluit.
library-similar-undo-hover-hint = U kunt dit ongedaan maken totdat u Lumenark afsluit
library-similar-show-kept-button = Toon { $count } van eerder…
library-similar-show-kept-hint = Opnieuw zoeken, met vergelijkbare foto's die u wilde bewaren
library-similar-keep-files = De verwijderde bestanden op schijf bewaren
library-similar-trash-files = De verwijderde bestanden naar de prullenbak verplaatsen
library-similar-trash-warning = ⚠ Origenelen, XMP-sidecars en JPEG-bestanden van RAW-foto's verlaten hun mappen. U kunt dit niet ongedaan maken, en eerdere wijzigingen van de bibliotheek daarna ook niet meer
library-status-similar-wait-loaded = Wacht tot beide foto's zijn geladen en probeer het daarna opnieuw
library-error-similar-save-edits = Er is niets gewijzigd, omdat het opslaan van de bewerkingen is mislukt: { $technical-details }
library-similar-all-photos = Alle foto's
library-similar-all-photos-hint = Terug naar alle foto's (Esc)
library-similar-group-of = Groep { $group } van { $groups }, { $count ->
    [one] { $count } foto
   *[other] { $count } foto's
}
library-similar-identical = De bestanden zijn identiek
library-similar-look-alike = Ze lijken op elkaar. Dit kan een kopie zijn of een andere foto van hetzelfde onderwerp
library-similar-not-compared = Niet vergeleken: { $count ->
    [one] { $count } foto
   *[other] { $count } foto's
}
library-similar-missing-files = Bestanden die ontbreken: { $count }
library-similar-not-read = Niet gelezen
library-similar-apply-first = Pas eerst uw keuzes toe
library-similar-video = Video

# Library undo and redo. { $step } is the stable LibraryStepKind key; { $verb } and
# { $travel } are the stable keys "undo" or "redo".
library-undo = Ongedaan maken
library-redo = Opnieuw doen
library-undo-hint = { $travel ->
    [undo] Ongedaan maken
   *[redo] Opnieuw doen
}: { $step ->
    [add-to-folder] Toevoegen aan een map
    [remove-from-folder] Verwijderen uit een map
    [create-folder] Een map maken
    [create-smart-folder] Een slimme map maken
    [create-project] Een project maken
    [project-settings] Projectinstellingen
    [change-smart-folder] Een slimme map wijzigen
    [move-folder] Een map verplaatsen
    [rename-folder] Een map hernoemen
    [delete-folder] Een map verwijderen
    [add-keyword] Een trefwoord toevoegen
    [create-keyword] Een trefwoord maken
    [remove-keyword] Een trefwoord verwijderen
    [rename-keyword] Een trefwoord hernoemen
    [move-keyword] Een trefwoord verplaatsen
    [merge-keywords] Trefwoorden samenvoegen
    [delete-keyword] Een trefwoord verwijderen
    [custom-field] Aangepast veld
    [metadata-template] Metagegevenssjabloon
    [remove-from-library] Verwijderen uit de bibliotheek
    [resolve-similar] Beslissen over vergelijkbare foto's
    [rating] Beoordeling
    [label] Label
    [flag] Vlag
    [title] Titel
    [caption] Onderschrift
    [creator] Maker
    [copyright] Auteursrecht
    [location] Locatie
    [creator-and-copyright] Maker en auteursrecht
    [capture-time] Opnametijd
    [capture-time-offset] Offset van opnametijd
    [import] Import
   *[reset-capture-time] Opnametijd terugzetten
}
library-nothing-to-undo = { $travel ->
    [undo] Niets om ongedaan te maken
   *[redo] Niets om opnieuw te doen
}
library-status-nothing-to-travel = { $travel ->
    [undo] Niets om ongedaan te maken in de bibliotheek
   *[redo] Niets om opnieuw te doen in de bibliotheek
}
library-status-travel = { $verb ->
    [undo] Ongedaan gemaakt
   *[redo] Opnieuw gedaan
}: { $step ->
    [add-to-folder] Toevoegen aan een map
    [remove-from-folder] Verwijderen uit een map
    [create-folder] Een map maken
    [create-smart-folder] Een slimme map maken
    [create-project] Een project maken
    [project-settings] Projectinstellingen
    [change-smart-folder] Een slimme map wijzigen
    [move-folder] Een map verplaatsen
    [rename-folder] Een map hernoemen
    [delete-folder] Een map verwijderen
    [add-keyword] Een trefwoord toevoegen
    [create-keyword] Een trefwoord maken
    [remove-keyword] Een trefwoord verwijderen
    [rename-keyword] Een trefwoord hernoemen
    [move-keyword] Een trefwoord verplaatsen
    [merge-keywords] Trefwoorden samenvoegen
    [delete-keyword] Een trefwoord verwijderen
    [custom-field] Aangepast veld
    [metadata-template] Metagegevenssjabloon
    [remove-from-library] Verwijderen uit de bibliotheek
    [resolve-similar] Beslissen over vergelijkbare foto's
    [rating] Beoordeling
    [label] Label
    [flag] Vlag
    [title] Titel
    [caption] Onderschrift
    [creator] Maker
    [copyright] Auteursrecht
    [location] Locatie
    [creator-and-copyright] Maker en auteursrecht
    [capture-time] Opnametijd
    [capture-time-offset] Offset van opnametijd
    [import] Import
   *[reset-capture-time] Opnametijd terugzetten
}{ $count-kind ->
    [nodes] { "" }
    [nothing] { ", " }niets meer te wijzigen
   *[count] { ", " }{ $count ->
        [one] { $count } foto
       *[other] { $count } foto's
    }
}

# Library removal and trash. Paths and reasons are raw values. { $note-kind } is
# "zero", "told", or "told-and-deleted".
library-undo-import-question = De import van { $count ->
    [one] { $count } foto
   *[other] { $count } foto's
} ongedaan maken?
library-undo-import-text = Ze worden uit de bibliotheek verwijderd, met alles wat u sinds de import heeft gewijzigd. Hun bestanden blijven op schijf en foto's die de bibliotheek eerder had, blijven zoals ze zijn. Met Opnieuw doen komt alles terug, totdat u iets anders in de bibliotheek wijzigt of Lumenark afsluit.{ $note-kind ->
    [zero] { "" }
    [told] { " " }Anderen met een gedeeld project worden hiervan op de hoogte gesteld en hun bestanden blijven ook.
   *[told-and-deleted] { " " }Anderen met het gedeelde project worden hiervan op de hoogte gesteld en de bestanden die ze hebben ontvangen, gaan naar hun prullenbak.
}
library-undo-import-confirm = Import ongedaan maken
library-undo-import-decline = De foto's bewaren
library-remove-question = { $count ->
    [one] { $count } foto
   *[other] { $count } foto's
} uit de bibliotheek verwijderen?
library-remove-text = Hun bewerkingen, beoordelingen en trefwoorden worden verwijderd. U kunt dit ongedaan maken totdat u Lumenark afsluit. De bestanden blijven op schijf. Om foto's hier alleen te verbergen, verwijdert u ze uit de map.{ $note-kind ->
    [zero] { "" }
    [told] { " " }Anderen met een gedeeld project worden hiervan op de hoogte gesteld en hun bestanden blijven ook.
   *[told-and-deleted] { " " }Anderen met het gedeelde project worden hiervan op de hoogte gesteld en de bestanden die ze hebben ontvangen, gaan naar hun prullenbak.
}
library-remove-confirm = Uit de bibliotheek verwijderen
library-status-removed-from-library = { $count ->
    [one] { $count } foto
   *[other] { $count } foto's
} uit de bibliotheek verwijderd
library-error-save-edits = De bewerkingen opslaan is mislukt: { $technical-details }
library-trash-question = { $count ->
    [one] { $count } foto
   *[other] { $count } foto's
} naar de prullenbak verplaatsen?
library-trash-text = De originele foto's, bestaande XMP-sidecars (beide naamconventies) en RAW+JPEG-begeleiders met hun sidecars worden naar de prullenbak van het besturingssysteem verplaatst, niet definitief gewist. Nadat alle bestanden van een foto succesvol zijn verplaatst, worden de catalogusvermeldingen, bewerkingen, beoordelingen en trefwoorden ervan verwijderd. Gedeelde originelen met niet-geselecteerde virtuele kopieën worden overgeslagen. Als imports, bewaakte mappen, exports, sidecar-schrijfacties of fotoladingen actief zijn, vraagt Lumenark u te wachten en opnieuw te proberen. Lumenark kan deze actie niet ongedaan maken en wist de geschiedenis van ongedaan maken en opnieuw doen van de bibliotheek. Als een bestand mislukt, kunnen eerdere bestanden al in de prullenbak staan; het rapport vermeldt ze. Herstel via het besturingssysteem en importeer opnieuw{ $note-kind ->
    [zero] { "" }
    [told] { " " }Anderen met een gedeeld project worden hiervan op de hoogte gesteld en hun bestanden blijven ook.
   *[told-and-deleted] { " " }Anderen met het gedeelde project worden hiervan op de hoogte gesteld en de bestanden die ze hebben ontvangen, gaan naar hun prullenbak.
}
action-move-to-trash = Naar prullenbak verplaatsen
library-trash-warning = ⚠ Bestanden verlaten hun huidige mappen. Dit is iets anders dan verwijdering uit alleen de catalogus
library-error-trash-save-edits = Bestanden zijn niet verplaatst, omdat het opslaan van de bewerkingen is mislukt: { $technical-details }
library-error-files-not-moved-busy = Bestanden zijn niet verplaatst: wacht tot imports, bewaakte mappen, exports, sidecar-schrijfacties en fotoladingen zijn afgerond en probeer het daarna opnieuw
library-status-trash = { $removed-kind ->
    [zero] Geen foto's uit de bibliotheek verwijderd
   *[nonzero] Verplaatst { $removed ->
        [one] { $removed } foto
       *[other] { $removed } foto's
    } naar de prullenbak
}{ $failed-kind ->
    [zero] { " (" }{ $files } bestanden{ ")" }
   *[nonzero] { "; " }{ $failed ->
        [one] { $failed } foto
       *[other] { $failed } foto's
    } mislukt
}{ $details-kind ->
    [zero] { "" }
   *[nonzero] { ": " }{ $problem-kind ->
        [refresh-failed] Bestanden zijn verplaatst, maar het verversen van de bibliotheek is mislukt: { $technical-details }
        [recheck-photo-failed] De foto kon vóór verwerking niet opnieuw worden gecontroleerd: { $technical-details }
        [changed-before-processing] De catalogus of bestanden zijn vóór verwerking gewijzigd. De vermeldingen ervan zijn behouden; probeer de prullenbakactie opnieuw
        [catalog-changed-during-move] De catalogus is gewijzigd terwijl bestanden werden verplaatst. De vermeldingen ervan zijn behouden; er zijn geen verdere bestanden verplaatst
        [recheck-catalog-failed] De catalogus kon tijdens het verplaatsen van bestanden niet opnieuw worden gecontroleerd: { $technical-details }. De vermeldingen ervan zijn behouden; er zijn geen verdere bestanden verplaatst
        [move-failed] { $problem-path } kon niet naar de prullenbak worden verplaatst: { $technical-details }
        [catalog-changed-retry] De catalogus is gewijzigd terwijl bestanden werden verplaatst. De vermeldingen ervan zijn behouden; probeer de prullenbakactie opnieuw
        [catalog-remove-failed] Bestanden zijn naar de prullenbak verplaatst, maar het verwijderen van de catalogusvermeldingen is mislukt: { $technical-details }
        [same-file-as-companion] Het origineel en de begeleider zijn hetzelfde bestand
        [compare-companion-failed] Het origineel en de begeleider konden niet worden vergeleken: { $technical-details }
        [inspect-sidecars-failed] De sidecars voor { $problem-path } konden niet worden bekeken: { $technical-details }
        [sidecar-cataloged-as-photo] Sidecar { $problem-path } is ook als foto { $problem-other } gecatalogiseerd
        [check-sidecar-cataloged-failed] Kon niet worden gecontroleerd of sidecar { $problem-path } is gecatalogiseerd: { $technical-details }
        [check-sidecar-ownership-failed] Het eigenaarschap van sidecar { $problem-path } kon niet worden gecontroleerd: { $technical-details }
        [sidecar-shared] Sidecar { $problem-path } wordt ook gebruikt door { $problem-other }; selecteer elke foto die hem deelt
        [file-shared] { $problem-path } wordt ook gebruikt door { $problem-other } (catalogus-ID { $problem-catalog-id }). Selecteer elke virtuele kopie en verwijzing voordat u het naar de prullenbak verplaatst
        [not-regular-file] { $problem-path } is geen regulier bestand
        [file-missing] { $problem-path } ontbreekt
        [file-inaccessible] { $problem-path } is niet toegankelijk: { $technical-details }
        [check-shared-failed] Kon niet worden gecontroleerd of { $problem-path } wordt gedeeld: { $technical-details }
        [duplicate-path-in-plan] { $problem-path } heeft meer dan één pad in het verwijderplan; voor de getroffen eenheden is geen bestand verplaatst
        [same-file-check-failed] Kon niet worden gecontroleerd of { $problem-path } en { $problem-other } hetzelfde bestand zijn: { $technical-details }; voor de getroffen eenheden is geen bestand verplaatst
       *[raw] { $technical-details }
    }
}
library-trash-report-title = ⚠ Prullenbakactie vraagt aandacht
library-trash-report-text = Mislukte foto's blijven in de bibliotheek. Al verplaatste bestanden staan in de prullenbak van het besturingssysteem en kunnen door Lumenark niet worden teruggedraaid
library-trash-failure = { $path }{ "\u000A" }Technische details: { $problem-kind ->
    [refresh-failed] Bestanden zijn verplaatst, maar het verversen van de bibliotheek is mislukt: { $technical-details }
    [recheck-photo-failed] De foto kon vóór verwerking niet opnieuw worden gecontroleerd: { $technical-details }
    [changed-before-processing] De catalogus of bestanden zijn vóór verwerking gewijzigd. De vermeldingen ervan zijn behouden; probeer de prullenbakactie opnieuw
    [catalog-changed-during-move] De catalogus is gewijzigd terwijl bestanden werden verplaatst. De vermeldingen ervan zijn behouden; er zijn geen verdere bestanden verplaatst
    [recheck-catalog-failed] De catalogus kon tijdens het verplaatsen van bestanden niet opnieuw worden gecontroleerd: { $technical-details }. De vermeldingen ervan zijn behouden; er zijn geen verdere bestanden verplaatst
    [move-failed] { $problem-path } kon niet naar de prullenbak worden verplaatst: { $technical-details }
    [catalog-changed-retry] De catalogus is gewijzigd terwijl bestanden werden verplaatst. De vermeldingen ervan zijn behouden; probeer de prullenbakactie opnieuw
    [catalog-remove-failed] Bestanden zijn naar de prullenbak verplaatst, maar het verwijderen van de catalogusvermeldingen is mislukt: { $technical-details }
    [same-file-as-companion] Het origineel en de begeleider zijn hetzelfde bestand
    [compare-companion-failed] Het origineel en de begeleider konden niet worden vergeleken: { $technical-details }
    [inspect-sidecars-failed] De sidecars voor { $problem-path } konden niet worden bekeken: { $technical-details }
    [sidecar-cataloged-as-photo] Sidecar { $problem-path } is ook als foto { $problem-other } gecatalogiseerd
    [check-sidecar-cataloged-failed] Kon niet worden gecontroleerd of sidecar { $problem-path } is gecatalogiseerd: { $technical-details }
    [check-sidecar-ownership-failed] Het eigenaarschap van sidecar { $problem-path } kon niet worden gecontroleerd: { $technical-details }
    [sidecar-shared] Sidecar { $problem-path } wordt ook gebruikt door { $problem-other }; selecteer elke foto die hem deelt
    [file-shared] { $problem-path } wordt ook gebruikt door { $problem-other } (catalogus-ID { $problem-catalog-id }). Selecteer elke virtuele kopie en verwijzing voordat u het naar de prullenbak verplaatst
    [not-regular-file] { $problem-path } is geen regulier bestand
    [file-missing] { $problem-path } ontbreekt
    [file-inaccessible] { $problem-path } is niet toegankelijk: { $technical-details }
    [check-shared-failed] Kon niet worden gecontroleerd of { $problem-path } wordt gedeeld: { $technical-details }
    [duplicate-path-in-plan] { $problem-path } heeft meer dan één pad in het verwijderplan; voor de getroffen eenheden is geen bestand verplaatst
    [same-file-check-failed] Kon niet worden gecontroleerd of { $problem-path } en { $problem-other } hetzelfde bestand zijn: { $technical-details }; voor de getroffen eenheden is geen bestand verplaatst
   *[raw] { $technical-details }
}{ $moved-kind ->
    [zero] { "" }
   *[nonzero] { "\u000A" }Al naar de prullenbak verplaatst:{ $moved }
}
library-trash-see-report = Bekijk het rapport
# problem-kind is a stable TrashProblem key; problem-path, problem-other, and
# problem-catalog-id are raw payloads; technical-details is the raw OS or
# service diagnostic. The "Technical details: " prefix matches the previous
# TechnicalDetails wrapper used at the refresh-error display site.
trash-problem-text = Technische details: { $problem-kind ->
    [refresh-failed] Bestanden zijn verplaatst, maar het verversen van de bibliotheek is mislukt: { $technical-details }
    [recheck-photo-failed] De foto kon vóór verwerking niet opnieuw worden gecontroleerd: { $technical-details }
    [changed-before-processing] De catalogus of bestanden zijn vóór verwerking gewijzigd. De vermeldingen ervan zijn behouden; probeer de prullenbakactie opnieuw
    [catalog-changed-during-move] De catalogus is gewijzigd terwijl bestanden werden verplaatst. De vermeldingen ervan zijn behouden; er zijn geen verdere bestanden verplaatst
    [recheck-catalog-failed] De catalogus kon tijdens het verplaatsen van bestanden niet opnieuw worden gecontroleerd: { $technical-details }. De vermeldingen ervan zijn behouden; er zijn geen verdere bestanden verplaatst
    [move-failed] { $problem-path } kon niet naar de prullenbak worden verplaatst: { $technical-details }
    [catalog-changed-retry] De catalogus is gewijzigd terwijl bestanden werden verplaatst. De vermeldingen ervan zijn behouden; probeer de prullenbakactie opnieuw
    [catalog-remove-failed] Bestanden zijn naar de prullenbak verplaatst, maar het verwijderen van de catalogusvermeldingen is mislukt: { $technical-details }
    [same-file-as-companion] Het origineel en de begeleider zijn hetzelfde bestand
    [compare-companion-failed] Het origineel en de begeleider konden niet worden vergeleken: { $technical-details }
    [inspect-sidecars-failed] De sidecars voor { $problem-path } konden niet worden bekeken: { $technical-details }
    [sidecar-cataloged-as-photo] Sidecar { $problem-path } is ook als foto { $problem-other } gecatalogiseerd
    [check-sidecar-cataloged-failed] Kon niet worden gecontroleerd of sidecar { $problem-path } is gecatalogiseerd: { $technical-details }
    [check-sidecar-ownership-failed] Het eigenaarschap van sidecar { $problem-path } kon niet worden gecontroleerd: { $technical-details }
    [sidecar-shared] Sidecar { $problem-path } wordt ook gebruikt door { $problem-other }; selecteer elke foto die hem deelt
    [file-shared] { $problem-path } wordt ook gebruikt door { $problem-other } (catalogus-ID { $problem-catalog-id }). Selecteer elke virtuele kopie en verwijzing voordat u het naar de prullenbak verplaatst
    [not-regular-file] { $problem-path } is geen regulier bestand
    [file-missing] { $problem-path } ontbreekt
    [file-inaccessible] { $problem-path } is niet toegankelijk: { $technical-details }
    [check-shared-failed] Kon niet worden gecontroleerd of { $problem-path } wordt gedeeld: { $technical-details }
    [duplicate-path-in-plan] { $problem-path } heeft meer dan één pad in het verwijderplan; voor de getroffen eenheden is geen bestand verplaatst
    [same-file-check-failed] Kon niet worden gecontroleerd of { $problem-path } en { $problem-other } hetzelfde bestand zijn: { $technical-details }; voor de getroffen eenheden is geen bestand verplaatst
   *[raw] { $technical-details }
}

# Library sidecar writing and re-import. Paths, property names, values, and
# reasons are raw. The *-kind arguments are "zero" or "nonzero".
library-save-sidecars = Bewerkingen en metagegevens naar sidecar opslaan
library-save-sidecars-hint = Maakt of werkt een XMP-bestand naast elke foto bij. Andere programma's kunnen beoordelingen, trefwoorden, titels en meer daaruit lezen. Bewerkingen zijn inbegrepen, maar alleen Lumenark begrijpt ze
library-reimport-sidecars = Metagegevens opnieuw importeren uit sidecar…
library-error-find-sidecar-changes = Wijzigingen voor sidecars vinden is mislukt: { $technical-details }
library-error-write-sidecars = Sidecars schrijven is mislukt: { $technical-details }
library-status-sidecars-not-written = { $count ->
    [one] { $count } sidecar niet geschreven, zie de instellingen
   *[other] { $count } sidecars niet geschreven, zie de instellingen
}{ $details-kind ->
    [zero] { "" }
   *[nonzero] { ": " }{ $technical-details }
}
library-status-sidecars-unread = { $count ->
    [one] { $count } sidecar met andere metagegevens niet overschreven, zie de instellingen
   *[other] { $count } sidecars met andere metagegevens niet overschreven, zie de instellingen
}
library-error-sidecars-save-edits = Sidecars niet opgeslagen, omdat het opslaan van de bewerkingen is mislukt: { $technical-details }
library-status-saving-sidecars = Sidecars opslaan…
library-error-save-sidecars = Sidecars opslaan is mislukt: { $technical-details }
library-status-sidecars-saved = Sidecars: { $saved } opgeslagen{ $empty-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $empty } zonder iets om op te slaan
}{ $copies-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $copies } niet opgeslagen, omdat virtuele kopieën geen sidecar hebben
}{ $unread-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $unread } met andere metagegevens niet overschreven
}{ $failed-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $failed } mislukt
}{ $details-kind ->
    [zero] { "" }
   *[nonzero] { ": " }{ $technical-details }
}
library-overwrite-question = De sidecars van { $count ->
    [one] { $count } foto
   *[other] { $count } foto's
} overschrijven?
library-overwrite-text = Deze bestanden bevatten beoordelingen, trefwoorden, titels of bewerkingen die niet in de bibliotheek staan. Die standaardwaarden kunnen verloren gaan als u de bestanden overschrijft. Om ze te behouden, annuleert u en importeert u de metagegevens eerst opnieuw. Bewerkingen van andere programma's blijven in de bestanden. Onbekende of nieuwere reacties blokkeren het overschrijven nog steeds; importeer ze expliciet opnieuw zodat de threads kunnen worden samengevoegd.
action-overwrite = Overschrijven
library-error-overwrite-sidecars = De sidecars overschrijven is mislukt: { $technical-details }
library-overwrite-sidecars-question = De sidecars overschrijven?
library-overwrite-sidecars-text = Beoordelingen, trefwoorden, titels en andere standaardwaarden die alleen in deze bestanden staan, kunnen verloren gaan. Bewerkingen van andere programma's blijven in de bestanden. Onbekende of nieuwere reacties blokkeren het overschrijven nog steeds en vereisen een expliciete herimport zodat de threads kunnen worden samengevoegd.
library-reimport-question = Metagegevens uit sidecars opnieuw importeren?
library-reimport-text = Standaardmetagegevens in de bibliotheek, zoals beoordelingen en trefwoorden, worden vervangen door die in de XMP-sidecars. Dit kan niet ongedaan worden gemaakt. Bewerkingen worden alleen vervangen als Lumenark ze heeft geschreven en blijven in de geschiedenis. Reacties worden samengevoegd op stabiele ID en revisie in plaats van vervangen; onleesbare reactie-enveloppen worden gemeld en worden niet gedeeltelijk geïmporteerd.
action-reimport = Opnieuw importeren
library-reimport-preview-question = { $count ->
    [one] { $count } foto
   *[other] { $count } foto's
} opnieuw importeren?
library-reimport-preview-text = Standaard- en aangepaste metagegevens worden door deze herimport vervangen. Reacties worden samengevoegd op stabiele ID en revisie, zodat vermeldingen die uniek zijn voor een van beide kanten behouden blijven; een onleesbare envelop wordt gemeld zonder de vermeldingen ervan gedeeltelijk te importeren. Bekijk de vreemde ontwikkeltoewijzingen en alle compatibiliteitsproblemen. Bevestigde vreemde toewijzingen wijzigen alleen de bijbehorende globale bedieningselementen; ongerelateerde ontwikkelbewerkingen en vreemde XMP blijven behouden.
library-error-preview-reimport = Het voorbeeld van opnieuw importeren is mislukt: { $technical-details }
library-error-reimport = Metagegevens opnieuw importeren is mislukt: { $technical-details }
library-status-reimport = Metagegevens: { $replaced } opnieuw geïmporteerd{ $without-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $without } zonder sidecar
}{ $orphaned-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $orphaned } zonder bewerkingen, die bij een verwijderde kopie horen
}{ $developed-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $developed } vreemde ontwikkeltoewijzingen
}{ $comments-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $comments } met niet-geïmporteerde reacties
}{ $failed-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $failed } mislukt
}{ $details-kind ->
    [zero] { "" }
   *[nonzero] { ": " }{ $technical-details }
}
library-sidecar-native-graph = De native Lumenark-graaf heeft voorrang op vreemde instellingen.
library-sidecar-custom-metadata = Aangepaste metagegevens
library-sidecar-custom-metadata-issue = { $field }: { $kind ->
    [invalid-envelope] Ongeldige envelop voor aangepaste metagegevens
    [unsupported-version] Niet-ondersteunde versie van aangepaste metagegevens
    [invalid-definition] Ongeldige definitie van aangepast veld
    [unsupported-definition] Niet-ondersteunde definitie van aangepast veld
    [definition-conflict] Conflicterende definitie van aangepast veld
    [duplicate-field] Dubbel aangepast veld
   *[invalid-value] Ongeldige waarde van aangepast veld
}
library-sidecar-comments-not-imported = Reacties niet geïmporteerd: { $reason }
library-sidecar-assumed-process = verondersteld Process 2012
library-sidecar-unknown-process = onbekend
library-sidecar-mapping-summary = { $source } — toewijzing v{ $mapping-version }, proces { $process }. Parametertoewijzingen zijn geen garantie voor pixelidentiteit.
library-sidecar-not-read = Sidecars niet gelezen
library-sidecar-settings-text = Schrijf XMP-sidecars naast de foto's
library-sidecar-settings-hint = Andere programma's kunnen beoordelingen, trefwoorden, titels en meer daaruit lezen. Bewerkingen zijn inbegrepen, maar alleen Lumenark begrijpt ze. Dit maakt ook bestanden voor foto's die al in de bibliotheek staan.
library-sidecar-naming = Namen van nieuwe bestanden
library-sidecar-naming-with-extension = photo.cr3.xmp (darktable, digiKam)
library-sidecar-naming-without-extension = photo.xmp (Lightroom, Capture One)
library-sidecar-writing = Sidecars schrijven…
library-sidecar-missing-photos = { $count ->
    [one] { $count } foto niet gevonden. Koppel de schijf ervan om de sidecars te schrijven.
   *[other] { $count } foto's niet gevonden. Koppel de schijf ervan om de sidecars te schrijven.
}
library-sidecar-not-written = Niet geschreven
library-sidecar-unread-title = Bevatten metagegevens die niet in de bibliotheek staan
library-sidecar-unread-hint = Om het te behouden, selecteert u de foto's in de bibliotheek en importeert u de metagegevens ervan opnieuw.
action-try-again = Opnieuw proberen
library-sidecar-overwrite = Overschrijven…

# Library gallery feedback. Author and gallery names are user content.
library-feedback-new = Nieuwe feedback van galerijen: { $count ->
    [one] { $count } foto
   *[other] { $count } foto's
}
library-error-feedback-ask = De feedback van galerijen opvragen is mislukt: { $technical-details }
library-error-feedback-store = Een wijziging opslaan is mislukt: { $technical-details }
library-status-feedback-hidden = Bezoekers zien het niet meer
library-status-feedback-shown = Bezoekers zien het weer
library-error-feedback-change-visible = Wijzigen wat bezoekers zien is mislukt: { $technical-details }
library-error-feedback-change-visible-not-found = Wijzigen wat bezoekers zien is mislukt: de Hub kon dit niet doen: de Hub kent het niet
library-status-feedback-one-new = Eén nieuwe reactie of beoordeling in uw galerijen
library-status-feedback-new = { $count } nieuwe reacties of beoordelingen in uw galerijen
library-error-feedback-store-gallery = De feedback van een galerij opslaan is mislukt: { $technical-details }
library-error-feedback-read = De feedback van galerijen lezen is mislukt: { $technical-details }
library-error-feedback-store-seen = Opslaan wat u heeft gezien is mislukt: { $technical-details }
library-status-feedback-busy = Lumenark vraagt het aan de Hub. Probeer het zo opnieuw
library-status-feedback-connect-hub = Verbind eerst met de Hub, in Instellingen op de pagina Samenwerken
library-feedback-from-galleries = Van galerijen
library-feedback-average = ★ { $average } van { $count } bezoekers
action-use = Gebruiken
library-feedback-use-hint = Geef de foto zelf hetzelfde
library-feedback-used-hint = De foto heeft hetzelfde van u
library-feedback-visitor = Bezoeker
library-feedback-author-hint = “{ $author }”, een bezoeker van de galerij “{ $gallery }”, { $time }
library-feedback-new-badge = Nieuw
library-feedback-gallery = Galerij “{ $gallery }”
library-feedback-hidden = Verborgen
action-show-again = Opnieuw tonen
library-feedback-show-again-hint = Alle bezoekers van de galerij zien het weer
action-hide = Verbergen
library-feedback-hide-hint = Geen bezoeker van de galerij ziet het meer

# Library shared projects. Project, member, and author names are user content;
# { $problem } and { $reason } are raw service diagnostics. { $rights } is a
# stable app-side key; the *-kind arguments are stable app-side keys.
library-status-shared-no-access = U heeft geen toegang meer tot “{ $name }”. Het blijft op deze computer staan totdat u het verwijdert
library-status-received-changes = Ontvangen wijzigingen van { $count ->
    [one] { $count } foto
   *[other] { $count } foto's
} in “{ $name }”
library-status-removed-for-everyone = Iemand heeft { $count ->
    [one] { $count } foto
   *[other] { $count } foto's
} voor iedereen verwijderd. De bestanden staan in de prullenbak
library-error-read-shared-projects = De gedeelde projecten lezen is mislukt: { $technical-details }
library-error-shared-not-synced = Gedeelde projecten zijn niet gesynchroniseerd: { $technical-details }
library-shared-removed-by = { $by } heeft deze foto uit het gedeelde project verwijderd
library-shared-removed-note = Het staat nog op deze computer. Wat u ermee doet, wordt niet naar anderen verstuurd.
library-shared-removed-hint = De gedeelde bewerkingen, beoordelingen en beschrijvingen ervan zijn teruggezet
library-shared-bring-back = Bewerkingen terugbrengen
library-shared-remove-here = Hier ook verwijderen…
library-shared-newer-edits = Iemand heeft deze foto bewerkt met een nieuwere versie van Lumenark. Werk Lumenark bij om het te zien. Tot die tijd blijven uw bewerkingen op deze computer.
library-error-bring-edits-back = De bewerkingen terugbrengen is mislukt: { $technical-details }
library-status-edits-back = De bewerkingen zijn terug. U kunt ze in de geschiedenis ongedaan maken
library-shared-limits-view = U kunt deze foto van een gedeeld project alleen bekijken. Om hem te bewerken, maakt u een virtuele kopie die anderen niet zien, of vraagt u de eigenaar van het project om toestemming.
library-shared-limits-comment = U kunt reageren op deze foto van een gedeeld project en hem beoordelen. Om hem te bewerken, maakt u een virtuele kopie die anderen niet zien, of vraagt u de eigenaar van het project om toestemming.
library-note-for-others-delete =  Anderen met het gedeelde project worden hiervan op de hoogte gesteld en de bestanden die ze hebben ontvangen, gaan naar hun prullenbak.
library-note-for-others-keep =  Anderen met een gedeeld project worden hiervan op de hoogte gesteld en hun bestanden blijven ook.
library-error-retry-sync = Opnieuw proberen is mislukt: { $technical-details }
library-sign-synced = Gedeeld, gesynchroniseerd
library-sign-busy = Gedeeld, synchroniseren
library-sign-off = Gedeeld, offline
library-sign-attention = Gedeeld, vraagt aandacht
library-sign-ended = U heeft geen toegang meer tot dit project. Het blijft op deze computer staan totdat u het verwijdert
library-sign-conflict-one = U en iemand anders hebben dezelfde waarde gewijzigd. Klik om te beslissen
library-sign-conflicts = U en anderen hebben dezelfde { $count } waarden gewijzigd. Klik om te beslissen
library-sign-refused = { $count ->
    [one] De Hub heeft één wijziging niet geaccepteerd
   *[other] De Hub heeft { $count } wijzigingen niet geaccepteerd
}
library-sign-too-new = Iemand heeft foto's bewerkt met een nieuwere versie van Lumenark. Werk die bij om ze te zien
library-sign-hub-off = De Lumenark Hub is uit, of dit project staat op een andere{ $waiting-kind ->
    [zero] { "" }
    [one] { ". Eén foto of map wacht om verstuurd te worden" }
   *[many] { ". " }{ $waiting } foto's of mappen wachten om verstuurd te worden
}
library-sign-problem = { $problem }{ $waiting-kind ->
    [zero] { "" }
    [one] { ". Eén foto of map wacht om verstuurd te worden" }
   *[many] { ". " }{ $waiting } foto's of mappen wachten om verstuurd te worden
}
library-sign-trash-problem = Iemand heeft foto's voor iedereen verwijderd, maar { $problem-kind ->
    [refresh-failed] Bestanden zijn verplaatst, maar het verversen van de bibliotheek is mislukt: { $technical-details }
    [recheck-photo-failed] De foto kon vóór verwerking niet opnieuw worden gecontroleerd: { $technical-details }
    [changed-before-processing] De catalogus of bestanden zijn vóór verwerking gewijzigd. De vermeldingen ervan zijn behouden; probeer de prullenbakactie opnieuw
    [catalog-changed-during-move] De catalogus is gewijzigd terwijl bestanden werden verplaatst. De vermeldingen ervan zijn behouden; er zijn geen verdere bestanden verplaatst
    [recheck-catalog-failed] De catalogus kon tijdens het verplaatsen van bestanden niet opnieuw worden gecontroleerd: { $technical-details }. De vermeldingen ervan zijn behouden; er zijn geen verdere bestanden verplaatst
    [move-failed] { $problem-path } kon niet naar de prullenbak worden verplaatst: { $technical-details }
    [catalog-changed-retry] De catalogus is gewijzigd terwijl bestanden werden verplaatst. De vermeldingen ervan zijn behouden; probeer de prullenbakactie opnieuw
    [catalog-remove-failed] Bestanden zijn naar de prullenbak verplaatst, maar het verwijderen van de catalogusvermeldingen is mislukt: { $technical-details }
    [same-file-as-companion] Het origineel en de begeleider zijn hetzelfde bestand
    [compare-companion-failed] Het origineel en de begeleider konden niet worden vergeleken: { $technical-details }
    [inspect-sidecars-failed] De sidecars voor { $problem-path } konden niet worden bekeken: { $technical-details }
    [sidecar-cataloged-as-photo] Sidecar { $problem-path } is ook als foto { $problem-other } gecatalogiseerd
    [check-sidecar-cataloged-failed] Kon niet worden gecontroleerd of sidecar { $problem-path } is gecatalogiseerd: { $technical-details }
    [check-sidecar-ownership-failed] Het eigenaarschap van sidecar { $problem-path } kon niet worden gecontroleerd: { $technical-details }
    [sidecar-shared] Sidecar { $problem-path } wordt ook gebruikt door { $problem-other }; selecteer elke foto die hem deelt
    [file-shared] { $problem-path } wordt ook gebruikt door { $problem-other } (catalogus-ID { $problem-catalog-id }). Selecteer elke virtuele kopie en verwijzing voordat u het naar de prullenbak verplaatst
    [not-regular-file] { $problem-path } is geen regulier bestand
    [file-missing] { $problem-path } ontbreekt
    [file-inaccessible] { $problem-path } is niet toegankelijk: { $technical-details }
    [check-shared-failed] Kon niet worden gecontroleerd of { $problem-path } wordt gedeeld: { $technical-details }
    [duplicate-path-in-plan] { $problem-path } heeft meer dan één pad in het verwijderplan; voor de getroffen eenheden is geen bestand verplaatst
    [same-file-check-failed] Kon niet worden gecontroleerd of { $problem-path } en { $problem-other } hetzelfde bestand zijn: { $technical-details }; voor de getroffen eenheden is geen bestand verplaatst
   *[raw] { $technical-details }
}
library-sign-waiting-files = Gedeeld. Wachten op de bestanden van { $count ->
    [one] { $count } foto
   *[other] { $count } foto's
} van een andere computer
library-sign-synced-time = Gedeeld. Alles is gesynchroniseerd{ $time-kind ->
    [zero] { "" }
   *[nonzero] { ", laatst om " }{ $time }
}
library-sign-syncing = Gedeeld. Synchroniseren{ $waiting-kind ->
    [zero] { "" }
    [one] { ". Eén foto of map wacht om verstuurd te worden" }
   *[many] { ". " }{ $waiting } foto's of mappen wachten om verstuurd te worden
}

# Library awaited-photo previews.
library-awaited-video-short = Niet op deze computer
library-awaited-video-long = Deze video staat op een andere computer. In dit project worden alleen voorbeelden van foto's gedeeld
library-awaited-no-file-short = Bestand is er nog niet
library-awaited-no-file-long = Het bestand staat op een andere computer. Het komt aan wanneer Lumenark daar open is
library-awaited-outdated-short = Wachten op een nieuw voorbeeld
library-awaited-outdated-long = Iemand heeft deze foto bewerkt nadat het voorbeeld is gemaakt. Een nieuw voorbeeld komt aan wanneer Lumenark open is op een computer met het origineel
library-awaited-preview-short = Voorbeeld
library-awaited-preview-original-long = Het origineel is onderweg. U kunt de foto bewerken wanneer het er is
library-awaited-preview-only-long = In dit project worden alleen voorbeelden gedeeld. U kunt de foto beoordelen en beschrijven, maar niet bewerken

# Library shared-projects window. { $rights } and { $field } are stable
# app-side keys.
library-rights-name = { $rights ->
    [owner] Van u
    [edit] U kunt bewerken
    [comment-and-rate] U kunt reageren en beoordelen
   *[view] U kunt bekijken
}
library-connect-hub = Verbind eerst met de Hub, in Instellingen op de pagina Samenwerken
library-connect-hub-page = Verbind eerst met de Hub, in Instellingen op de pagina Samenwerken.
library-shared-projects-title = Gedeelde projecten
library-shared-on-this-computer = Op deze computer
library-shared-none-can-share = Geen. Om een project te delen, kiest u “Delen…” in het menu ervan.
library-shared-none-cannot-share = Geen. Om aan een project deel te nemen, voert u de code van een uitnodiging in.
library-waiting-for-hub = Wachten op de Hub…
library-shared-too-large = { $count ->
    [one] { $count } foto
   *[other] { $count } foto's
} versturen is niet mogelijk, omdat de Hub geen bestanden van deze grootte aanneemt
library-shared-show-photos = Foto's tonen
library-shared-decide = Beslissen…
library-shared-delete-received = Ontvangen bestanden verwijderen…
library-shared-keep-normal = Als normaal project bewaren…
library-shared-keep-only-here = Alleen hier bewaren
library-shared-keep-only-here-hint = Verstuur de wijzigingen die de Hub niet heeft geaccepteerd niet. Anderen zien ze niet
library-shared-only-in-hub = Alleen in de Hub
library-shared-none-other = Geen. Projecten die u op een andere computer deelt of waaraan u deelneemt, verschijnen hier.
library-shared-add-to-computer = Aan deze computer toevoegen
library-shared-join-with-code = Deelnemen met een code
library-shared-code-hint = Code van een uitnodiging
library-shared-join = Deelnemen
library-share-question = “{ $name }” delen?
library-share-question-text = { $count ->
    [one] { $count } foto
   *[other] { $count } foto's
} — de bewerkingen, beoordelingen, trefwoorden, beschrijvingen, locaties en reacties ervan gaan mee naar { $server }, en latere wijzigingen ook. Wie deze Hub beheert, kan alles zien.
library-share-send-originals = Originele bestanden versturen
library-share-originals-hint = Anderen kunnen de foto's bewerken en alle bewerkingen direct zien.
library-share-previews-hint = Anderen krijgen alleen kleinere afbeeldingen, die ze kunnen beoordelen en beschrijven.
library-share-files-hint = Bestanden worden verstuurd terwijl Lumenark op deze computer open is.
action-share = Delen
library-stop-sharing-question = Delen stoppen?
library-stop-sharing-text = Het wordt een normaal project op deze computer, met alle foto's en bewerkingen. Wijzigingen die nog niet zijn verstuurd, blijven alleen hier.{ $without-kind ->
    [zero] { "" }
   *[nonzero] { "\u000A\u000A" }De originelen van { $without ->
        [one] { $without } foto
       *[other] { $without } foto's
    } staan niet op deze computer. Ze komen niet meer aan en er is daarna geen voorbeeld van.
}
library-stop-sharing-accept = Delen stoppen
library-stop-for-everybody = Voor iedereen
library-stop-for-everybody-hint = Anderen behouden wat ze hebben, maar krijgen geen wijzigingen meer.
library-leave-question = Het project verlaten?
library-leave-text = U krijgt geen wijzigingen meer, op geen van uw computers. De eigenaar kan u opnieuw uitnodigen. Uw wijzigingen die nog niet zijn verstuurd, blijven alleen hier.
action-leave = Verlaten
library-leave-delete-received = Verwijderen wat ik heb ontvangen
library-leave-delete-hint = De bestanden van anderen gaan naar de prullenbak en hun foto's en uw bewerkingen ervan worden uit de bibliotheek verwijderd. U kunt dat in Lumenark niet ongedaan maken. Foto's die u heeft toegevoegd, blijven.
library-leave-keep-hint = Het wordt een normaal project op deze computer, met alle foto's en bewerkingen.
library-delete-received-question = Ontvangen bestanden verwijderen?
library-delete-received-text = De bestanden van { $count ->
    [one] { $count } foto
   *[other] { $count } foto's
} van anderen gaan naar de prullenbak. De foto's en uw bewerkingen ervan worden uit de bibliotheek verwijderd. U kunt dat in Lumenark niet ongedaan maken. Foto's die u heeft toegevoegd, blijven.
library-keep-normal-question = Als normaal project bewaren?
library-keep-normal-text = Alle foto's en bewerkingen blijven. Het is niet meer verbonden met het gedeelde project.
action-keep = Bewaren
library-status-project-shared = “{ $name }” is gedeeld
library-error-share-project = Het project delen is mislukt: { $technical-details }
library-status-project-not-shared = Het project wordt op deze computer niet meer gedeeld
library-error-stop-sharing = Delen stoppen is mislukt: { $technical-details }
library-status-project-already-here = Dit project staat al op deze computer
library-status-receiving-project = “{ $name }” ontvangen
library-error-add-project = Het project toevoegen is mislukt: { $technical-details }
library-error-leave-project = Het project verlaten is mislukt: { $technical-details }
library-status-moving-received-files = Ontvangen bestanden naar de prullenbak verplaatsen…
library-error-delete-received-files = De ontvangen bestanden verwijderen is mislukt: { $technical-details }
library-error-received-not-deleted = { $count ->
    [one] { $count } foto kon niet worden verwijderd en blijft in de bibliotheek
   *[other] { $count } foto's konden niet worden verwijderd en blijven in de bibliotheek
}: { $problem-kind ->
    [refresh-failed] Bestanden zijn verplaatst, maar het verversen van de bibliotheek is mislukt: { $technical-details }
    [recheck-photo-failed] De foto kon vóór verwerking niet opnieuw worden gecontroleerd: { $technical-details }
    [changed-before-processing] De catalogus of bestanden zijn vóór verwerking gewijzigd. De vermeldingen ervan zijn behouden; probeer de prullenbakactie opnieuw
    [catalog-changed-during-move] De catalogus is gewijzigd terwijl bestanden werden verplaatst. De vermeldingen ervan zijn behouden; er zijn geen verdere bestanden verplaatst
    [recheck-catalog-failed] De catalogus kon tijdens het verplaatsen van bestanden niet opnieuw worden gecontroleerd: { $technical-details }. De vermeldingen ervan zijn behouden; er zijn geen verdere bestanden verplaatst
    [move-failed] { $problem-path } kon niet naar de prullenbak worden verplaatst: { $technical-details }
    [catalog-changed-retry] De catalogus is gewijzigd terwijl bestanden werden verplaatst. De vermeldingen ervan zijn behouden; probeer de prullenbakactie opnieuw
    [catalog-remove-failed] Bestanden zijn naar de prullenbak verplaatst, maar het verwijderen van de catalogusvermeldingen is mislukt: { $technical-details }
    [same-file-as-companion] Het origineel en de begeleider zijn hetzelfde bestand
    [compare-companion-failed] Het origineel en de begeleider konden niet worden vergeleken: { $technical-details }
    [inspect-sidecars-failed] De sidecars voor { $problem-path } konden niet worden bekeken: { $technical-details }
    [sidecar-cataloged-as-photo] Sidecar { $problem-path } is ook als foto { $problem-other } gecatalogiseerd
    [check-sidecar-cataloged-failed] Kon niet worden gecontroleerd of sidecar { $problem-path } is gecatalogiseerd: { $technical-details }
    [check-sidecar-ownership-failed] Het eigenaarschap van sidecar { $problem-path } kon niet worden gecontroleerd: { $technical-details }
    [sidecar-shared] Sidecar { $problem-path } wordt ook gebruikt door { $problem-other }; selecteer elke foto die hem deelt
    [file-shared] { $problem-path } wordt ook gebruikt door { $problem-other } (catalogus-ID { $problem-catalog-id }). Selecteer elke virtuele kopie en verwijzing voordat u het naar de prullenbak verplaatst
    [not-regular-file] { $problem-path } is geen regulier bestand
    [file-missing] { $problem-path } ontbreekt
    [file-inaccessible] { $problem-path } is niet toegankelijk: { $technical-details }
    [check-shared-failed] Kon niet worden gecontroleerd of { $problem-path } wordt gedeeld: { $technical-details }
    [duplicate-path-in-plan] { $problem-path } heeft meer dan één pad in het verwijderplan; voor de getroffen eenheden is geen bestand verplaatst
    [same-file-check-failed] Kon niet worden gecontroleerd of { $problem-path } en { $problem-other } hetzelfde bestand zijn: { $technical-details }; voor de getroffen eenheden is geen bestand verplaatst
   *[raw] { $technical-details }
}
library-status-removed-others = { $count ->
    [one] { $count } foto
   *[other] { $count } foto's
} van anderen van deze computer verwijderd
library-status-changes-stay-here = Deze wijzigingen blijven alleen op deze computer
library-error-keep-changes = De wijzigingen bewaren is mislukt: { $technical-details }
library-error-store-project-settings = De instellingen van het project opslaan is mislukt: { $technical-details }
library-member-rights = { $rights ->
    [view] Bekijken
    [comment-and-rate] Reageren en beoordelen
    [edit] Bewerken
   *[owner] Eigenaar
}
library-member-rights-hint = { $rights ->
    [view] Ze zien de foto's met alle bewerkingen en krijgen de bestanden.
    [comment-and-rate] Ze kunnen ook reacties schrijven, sterren geven en kleurlabels instellen.
   *[edit] Ze kunnen alles wijzigen en ook foto's toevoegen en verwijderen.
}
library-members-owner-only = Alleen de eigenaar van het project kan personen uitnodigen en verwijderen.
library-members-delete-files = Bestanden voor iedereen verwijderen
library-members-delete-files-hint = Als iemand een foto uit het project verwijdert, gaat het bestand dat anderen hebben ontvangen naar hun prullenbak. Bestanden die ze zelf hebben toegevoegd, blijven altijd, net als foto's met wijzigingen die nog niet zijn verstuurd. Zonder dit worden ontvangen bestanden nooit verwijderd.
library-members-header = Leden
action-refresh = Verversen
library-members-nobody = Niemand anders heeft toegang.
library-members-since = sinds { $date }
library-members-remove = Verwijderen…
library-members-invite = Iemand uitnodigen
library-members-no-permissions = Deze versie van de Hub heeft geen rechten, dus iedereen die u uitnodigt, kan alles wijzigen. Werk de Hub bij om te kiezen wat ze mogen doen.
library-members-they-can = Ze kunnen
library-members-create-code = Een code maken
library-members-invitation-text = Voor één persoon, met de toestemming “{ $rights }”. Hij werkt nog { $minutes } minuten.
library-members-invitation-hint = Ze hebben ook het adres van de Hub nodig. Ze voeren beide in in Instellingen, op de pagina Samenwerken, of alleen de code in “Gedeelde projecten” als ze deze Hub al gebruiken.
library-members-title = Personen in “{ $name }”
library-members-remove-question = { $name } uit het project verwijderen?
library-members-remove-text = Ze krijgen geen wijzigingen meer, op geen van hun computers. De bestanden en bewerkingen die ze al hebben ontvangen, blijven bij hen en niemand kan die terugnemen.
library-conflict-field = { $field ->
    [edits] Bewerkingen
    [rating] Beoordeling
    [color] Kleurlabel
    [flag] Vlag
    [title] Titel
    [caption] Onderschrift
    [creator] Maker
    [copyright] Auteursrecht
    [location] Locatie
    [capture-time] Opnametijd
    [custom] Aangepast veld
    [name] Naam
   *[value] Waarde
}
library-conflict-value-none = Geen
library-conflict-value-rating = { $value } van 5 sterren
library-conflict-value-rejected = Afgewezen
library-conflict-value-picked = Uitgelicht
library-conflict-value-removed = Verwijderd
library-conflicts-title = Gewijzigd door u en anderen
library-conflicts-text = U en iemand anders hebben deze waarden tegelijk gewijzigd. Uw foto's houden uw waarden totdat u beslist, en anderen houden de hare.
library-conflicts-keep-mine = Al mijn waarden bewaren…
library-conflicts-use-theirs = Al hun waarden gebruiken…
library-conflicts-field-of = { $field } van { $name }
library-conflicts-you = U
library-conflicts-keep-mine-button = Mijn waarden bewaren
library-conflicts-use-theirs-button = Hun waarden gebruiken
library-conflicts-use-all-question = De { $count } waarden van anderen gebruiken?
library-conflicts-keep-all-question = { $count } van uw waarden bewaren?
library-conflicts-use-all-text = De uwe worden vervangen. Uw bewerkingen blijven in de geschiedenis van de foto's, maar uw beoordelingen, labels en beschrijvingen kunnen niet worden teruggebracht.
library-conflicts-keep-all-text = Ze vervangen die van anderen op alle computers. Bewerkingen blijven in de geschiedenis van de foto's.
library-conflicts-use-for-all = Voor alles gebruiken
library-error-read-conflicts = Lezen wat u moet beslissen is mislukt: { $technical-details }
library-error-store-decision = Uw beslissing opslaan is mislukt: { $technical-details }

# Import progress, reports, views, and history merged from the parent branch.
import-summary = { $state ->
    [pending] Import niet gestart
    [running] Import wordt uitgevoerd
    [interrupted] Import onderbroken
    [failed] Import mislukt
    [cancelled] Import gestopt
   *[completed] Import afgerond
}: { $added } toegevoegd{ $combined-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $combined } JPEG gecombineerd met RAW
}{ $duplicates-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $duplicates } al in de bibliotheek
}{ $found-again-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $found-again } teruggevonden
}{ $replaced-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $replaced } vervangen
}{ $with-sidecar-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $with-sidecar } met een XMP-sidecar
}{ $unsupported-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $unsupported } in andere formaten overgeslagen
}{ $failed-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $failed } mislukt
}{ $not-removed-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $not-removed } niet uit de bron verwijderd
}{ $developed-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $developed } met vreemde ontwikkeltoewijzingen
}{ $left-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $left } over
}

import-report-title = Imporrapport

import-report-not-imported = Niet geïmporteerd

import-report-not-removed = Geïmporteerd, maar nog op de camera of kaart

import-report-failed-sidecars = Geïmporteerd zonder de XMP-sidecar ervan

import-report-comment-issues = Geïmporteerd zonder reacties (standaardmetagegevens zijn behouden)

import-report-foreign-edits-title = Bewerkingen van andere programma's zijn gevonden

import-report-foreign-edits-description = Ondersteunde globale velden worden waar mogelijk geïmporteerd. Vreemde XMP blijft in de bestanden.

import-report-foreign-edit-count = { $name }: { $count ->
    [one] { $count } foto
   *[other] { $count } foto's
}

import-report-develop-title = Vreemde ontwikkelcompatibiliteit

import-report-develop-summary = { $image } — { $source } (toewijzing v{ $mapping-version }, proces { $process-kind ->
    [version] { $process }
    [assumed-2012] verondersteld Process 2012
   *[unknown] onbekend
})

import-report-develop-counts = { $mapped } toegewezen, { $changed } gewijzigd; { $applied ->
    [applied] toegepast
   *[not-applied] niet toegepast
}

status-importing-photos = Foto's importeren…

status-import-stopping = Stoppen…

import-action-stop = Import stoppen
import-stop-question = Deze import stoppen?
import-stop-text = { $done } van { $total } bestanden zijn klaar. Foto's die al zijn geïmporteerd, blijven in de bibliotheek en u kunt later met de andere doorgaan. De import gaat door totdat u beslist.
import-stop-decline = Blijven importeren

import-progress = { $done } van { $total }

import-job-problem = { $state ->
    [pending] Import niet gestart
    [running] Import wordt uitgevoerd
    [interrupted] Import onderbroken
    [failed] Import mislukt
    [cancelled] Import gestopt
   *[completed] Import afgerond
}: { $technical-details }

error-import-not-finished = De import is niet afgerond: { $technical-details }

error-import-history-read = De laatste imports lezen is mislukt: { $technical-details }

error-import-history = De importgeschiedenis bijwerken is mislukt: { $technical-details }

import-interrupted = Een import is onderbroken

import-left-to-import = { $count ->
    [one] { $count } foto over om te importeren
   *[other] { $count } foto's over om te importeren
}

import-action-show = Tonen

import-action-continue = Doorgaan

import-action-continue-import = Doorgaan met import

import-continue-hint = Importeer de rest met dezelfde keuzes

import-interrupted-count = { $count ->
    [one] { $count } import is onderbroken
   *[other] { $count } imports zijn onderbroken
}

import-history-title = Importgeschiedenis

import-history-preserved = Foto's blijven in de bibliotheek als u een import uit deze lijst verwijdert.

import-history-empty = Nog geen imports

import-history-running = Nu importeren. De statusbalk toont de voortgang

import-history-unreadable = Deze kunnen niet worden gelezen

import-action-retry-failed = Mislukte bestanden opnieuw proberen

import-retry-hint = Importeer de mislukte bestanden opnieuw, bijvoorbeeld nadat u ruimte op de schijf heeft gemaakt

import-action-show-report = Rapport tonen

import-report-hint = Toon de bestanden met problemen

import-action-remove = Verwijderen

import-remove-hint = Vergeet deze import. Foto's blijven in de bibliotheek

import-wait-finished = Wacht tot de huidige import is afgerond

import-dropped-files = { $count ->
    [one] 1 neergezet bestand
   *[other] { $count } neergezette bestanden
}

import-drop-mixed = Sleep bestanden of één map naar hier om ze te importeren

import-none = Geen

import-button = Importeren { $files-kind ->
    [photos] { $photos ->
    [one] { $photos } foto
   *[other] { $photos } foto's
}
    [videos] { $videos ->
    [one] { $videos } video
   *[other] { $videos } video's
}
   *[both] { $photos ->
    [one] { $photos } foto
   *[other] { $photos } foto's
} en { $videos ->
    [one] { $videos } video
   *[other] { $videos } video's
}
}{ $skipped-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $skipped } overslaan
}

import-folder-in-library = Map in de bibliotheek

import-create-folder-inside = Maak er een nieuwe map in

import-create-folder = Een nieuwe map maken

import-folder-name-hint = Naam van de map

import-missing-select-photos = Selecteer eerst de foto's om te importeren

import-missing-destination = Kies eerst de map voor de foto's

import-missing-folder-name = Voer eerst een naam in voor de nieuwe map

import-from = Van

import-folder-with-photos = Map met foto's

import-memory-card = Geheugenkaart: { $name }

import-camera = Camera: { $name }

import-looking-for-devices = Camera's en geheugenkaarten zoeken…

import-no-devices = Er is geen camera of geheugenkaart verbonden.

import-search-again = Opnieuw zoeken

import-include-subfolders = Submappen meenemen

import-create-source-folders = De mappen van de bron maken

import-only-new-photos = Alleen nieuwe foto's

import-only-show-new-photos = Alleen nieuwe foto's tonen

import-all-formats = Alle formaten

import-select-all = Alles selecteren

import-select-none = Niets selecteren

import-photo-size-hint = Grootte van de foto's

import-compare-library = { $count ->
    [one] { $count } foto
   *[other] { $count } foto's
} met de bibliotheek vergelijken…

import-compare-library-hint = De bibliotheek heeft deze foto's misschien al. Kies of u ze overslaat, de foto in de bibliotheek vervangt of beide bewaart

import-filter-shown = { $shown } van { $all } getoond, { $selected } geselecteerd

import-comparing-library = Vergelijken met de bibliotheek: { $checked } van { $all }

import-looking-similar = Vergelijkbare foto's zoeken: nog { $count }

import-library-not-compared = { $count ->
    [one] { $count } foto
   *[other] { $count } foto's
} van de bibliotheek nog niet vergeleken

import-unsupported-count = In andere formaten: { $count }

import-exports-left-out = Mappen met exports, niet getoond: { $count }

import-exports-left-out-hint = Exports van projecten zijn geen foto's om te importeren. Kies zo'n map zelf om ze te importeren.

import-unreadable-folders = Mappen die niet konden worden gelezen: { $count }

import-not-read = Niet gelezen

import-looking-for-photos = Foto's zoeken…

import-choose-source = Kies een camera of een map met foto's.

import-no-photos = Er zijn hier geen foto's.

import-no-filter-match = Geen foto voldoet aan het filter.

import-compare-with-library = Vergelijken met de bibliotheek

import-compare-with-similar-new = Vergelijken met vergelijkbare nieuwe foto's

import-compare-with-similar-new-ellipsis = Vergelijken met vergelijkbare nieuwe foto's…

import-compare-with-library-ellipsis = Vergelijken met de bibliotheek…

import-choose = Kiezen…

import-combine-raw-jpeg = RAW en JPEG combineren

import-combine-raw-jpeg-hint = Een RAW- en een JPEG- of HEIC-bestand met dezelfde naam in dezelfde map worden één foto. Lumenark bewerkt het RAW-bestand en bewaart het andere erbij

import-include-videos = Video's meenemen

import-include-videos-hint = Video's krijgen beoordelingen, trefwoorden en mappen zoals foto's. Ze openen in de standaardspeler van het systeem

import-look-for-similar = Vergelijkbare foto's zoeken

import-look-for-similar-hint = Vergelijkt hoe nieuwe foto's eruitzien met die van de bibliotheek, bijvoorbeeld om kleinere kopieën te vinden. Dit leest elke foto volledig, dus het duurt langer. Vergelijkbare foto's worden geïmporteerd, tenzij u anders beslist

import-similar-library-hint = Vergelijkbare foto's worden alleen gevonden als de bibliotheek eerder is vergeleken. Gebruik daarvoor “Vergelijkbare foto's zoeken…” in de Bibliotheek

import-similar-disabled-camera = Niet voor camera's, omdat hun voorbeelden te klein zijn

import-leave-files = Laat ze waar ze zijn

import-camera-copy-disabled-hint = Foto's op een camera of geheugenkaart moeten worden gekopieerd, omdat die niet altijd verbonden zal zijn

import-copy-to-folder = Kopieer ze naar een map

import-source-stays = De bron blijft zoals hij is

import-move-to-folder = Verplaats ze naar een map

import-move-hint = Elke foto wordt uit de bron verwijderd nadat de kopie ervan is gecontroleerd

import-destination-folder = Map voor de foto's

import-by-date = Gebruik submappen voor jaar, maand en dag

import-back-to-library-hint = Terug naar de bibliotheek (Esc)

import-folder-missing = Deze map bestaat niet: { $path }

import-project-folder = In de map op schijf van het project

import-project-folder-hint = Voorgesteld omdat de foto's voor dit project zijn. Bestanden die al in de map ervan staan, blijven waar ze zijn. Een andere keuze geldt alleen deze keer.

import-new-photos = Nieuwe foto's

import-preset = Voorinstelling

import-edits = Bewerkingen

import-keywords = Trefwoorden

import-keywords-example-hint = Klant X, Plaatsen/Italië

import-keywords-separator-hint = Gescheiden door komma's. Een / plaatst een trefwoord in een ander

import-metadata = Metagegevens

import-template-deleted = Een sjabloon dat is verwijderd

import-custom-template-hint = Vult aangepaste velden in waarvoor de foto's geen waarde hebben

import-same-as-previous = Hetzelfde als de vorige foto

import-previous-edits-hint = De aanpassingen ervan, zonder lagen, reparaties en de uitsnede

import-no-develop-presets = Sla voorinstellingen op in Ontwikkelen om ze hier te kiezen

import-only-watched-folder = Alleen voor een bewaakte map

import-delete = Verwijderen

import-delete-preset-hint = De bibliotheek verandert niet

import-save-ellipsis = Opslaan…

import-save-preset-hint = Sla de keuzes hieronder op om ze opnieuw te gebruiken

import-preset-name-hint = Naam van de voorinstelling

import-action-save = Opslaan

import-action-replace = Vervangen

import-save-presets-error = Voorinstellingen opslaan is mislukt: { $technical-details }

import-edits-as-imported = Zoals geïmporteerd

import-edits-from-library = Die van de foto in de bibliotheek

import-choice-name = { $choice ->
    [skip] Overslaan
    [replace] Vervangen
    [keep-both] Beide bewaren
   *[undecided] Niet besloten
}

import-choice-description = { $choice ->
    [skip] Alleen de foto in de bibliotheek bewaren
    [replace] Gebruik het nieuwe bestand, met de bewerkingen en beoordeling van de bibliotheek
   *[keep-both] Importeer het nieuwe bestand als een andere foto
}

import-badge = { $kind ->
    [replaces] Vervangt
    [keep-both] Beide bewaren
    [keep] Bewaren
    [in-library] In bibliotheek
    [same-shot] Zelfde opname in bibliotheek
    [similar-in-library] Vergelijkbaar in bibliotheek
    [similar-new] Vergelijkbare nieuwe foto
    [sharpest] Scherper
    [stays] Blijft
   *[similar] Vergelijkbaar
}

import-review-title = { $side ->
    [new-file] Nieuw bestand
    [in-library] In de bibliotheek
    [stays] Blijft
   *[similar] Vergelijkbaar
}

import-facts-label = { $field ->
    [name] Naam
    [pixels] Pixels
    [file-size] Bestandsgrootte
    [taken] Opgenomen
    [folder] Map
   *[edits] Bewerkingen
}

import-edits-text = { $state ->
    [edited] Bewerkt
   *[not-edited] Niet bewerkt
}{ $rating-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $rating }
}{ $variant-kind ->
    [zero] { "" }
   *[nonzero] { ", " }virtuele kopie { $variant }
}

import-loading = Laden…

import-only-small-preview = Alleen het kleine voorbeeld, totdat het is geïmporteerd

import-all-photos = Alle foto's

import-back-to-all-photos-hint = Terug naar alle foto's (Esc)

import-previous-photo-hint = Vorige foto (pijltje links)

import-next-photo-hint = Volgende foto (pijltje rechts)

import-review-similar-look = Lijkt erop. Het kan een kopie zijn of een andere foto van hetzelfde onderwerp

import-review-same-shot = Zelfde naam en tijd, maar een ander bestand

import-review-camera-same = Zelfde naam, grootte en tijd

import-review-identical = De bestanden zijn identiek

import-copy-number = Kopie { $number }

import-choice-shortcut-hint = { $choice ->
    [skip] Toets { $number }
    [replace] Het vorige bestand wordt niet verwijderd. Virtuele kopieën gebruiken het nieuwe bestand ook. Toets { $number }
   *[keep-both] De foto in de bibliotheek verandert niet. Toets { $number }
}

import-choice-disabled-hint = De bibliotheek heeft dit bestand als de JPEG van een RAW-foto, of maar een van beide is een RAW-bestand. Dezelfde bewerkingen zouden niet passen

import-use-choice-for-all = Gebruik “{ $choice ->
    [skip] Overslaan
    [replace] Vervangen
   *[keep-both] Beide bewaren
}” voor alle { $count } { $kind ->
    [identical] identieke
   *[matching] overeenkomende
} foto's

import-duplicate-counts = { $skip-kind ->
    [zero] { "" }
   *[nonzero] Overslaan: { $skip }
}{ $replace-kind ->
    [zero] { "" }
   *[nonzero] { $skip-kind ->
    [zero] { "" }
   *[nonzero] { " · " }
}Vervangen: { $replace }
}{ $keep-both-kind ->
    [zero] { "" }
   *[nonzero] { $skip-kind ->
    [zero] { $replace-kind ->
    [zero] { "" }
   *[nonzero] { " · " }
}
   *[nonzero] { " · " }
}Beide bewaren: { $keep-both }
}

import-watch-folder-with-new-photos = Map met nieuwe foto's

import-watch-combine-hint = Het RAW- en het JPEG-bestand van een opname worden één foto

import-watch-show-each-large = Toon elke nieuwe foto groot

import-watch-description = Nieuwe foto's in deze map worden direct geïmporteerd. Kies de map waarin de software van uw camera de foto's opslaat.

import-watch-folder-to-watch = Map om te bewaken

import-watch-import-existing = Importeer de foto's die er al staan

import-watch-missing-folder = Kies eerst de map om te bewaken

import-watch-title = Een map bewaken

import-watch-start = Begin met bewaken

import-watching = Bewaken van { $folder }

import-watching-without-exports = Bewaken van { $folder }, zonder de exports van projecten

import-watch-session-ended = De sessie is beëindigd: { $count ->
    [one] { $count } foto
   *[other] { $count } foto's
} toegevoegd

import-watch-stopped = Bewaken van de map gestopt: { $count ->
    [one] { $count } foto
   *[other] { $count } foto's
} toegevoegd

import-watch-internal-error = Bewaken van de map gestopt: er was een interne fout

import-watch-new-photos = Nieuwe foto's: { $count ->
    [one] { $count } foto
   *[other] { $count } foto's
}

import-watch-stop = Bewaken stoppen

import-watch-show-new-photos = Nieuwe foto's tonen

import-watch-show-new-photos-hint = Toon elke nieuwe foto groot terwijl de Bibliotheek open is

import-watch-not-imported = { $count } niet geïmporteerd

import-watch-retry-hint = Automatisch opnieuw geprobeerd

import-watch-unavailable = Bewaakte map niet beschikbaar

import-watch-session-count = { $name }: { $count } nieuw

import-watch-folder-count = Bewaken van { $name }: { $count } nieuw

# Tethered sessions. Session names, camera models, firmware versions, setting
# values of the camera, and raw diagnostics are values and remain verbatim.
# Select keys are stable app values, not English text. The storage keys match
# the stable capturetarget values of the camera contract.
import-tether-folder-hint = Map voor alle sessies
import-tether-subfolders = { $subfolders ->
    [none] Geen submappen
    [by-hour] Een submap voor elk uur
   *[by-shot-number] Een submap voor elke 100 opnamen
}
import-tether-missing-library = Installeer eerst libgphoto2
import-tether-missing-session-name = Voer eerst een naam in voor de sessie
import-tether-missing-folder = Kies eerst waar de foto's worden opgeslagen
import-tether-install-macos = Installeer het met Homebrew: brew install libgphoto2
import-tether-install-linux = Installeer het pakket libgphoto2 (Fedora) of libgphoto2-6 (Debian en Ubuntu)
import-tether-library-missing = Camera's besturen vereist de vrije bibliotheek libgphoto2, die niet is gevonden.
import-tether-error-library-missing = libgphoto2 is niet geïnstalleerd: { $technical-details }
import-tether-error-in-use = Een ander programma gebruikt de camera. Sluit programma's die de foto's ervan tonen
import-tether-error-disconnected = De verbinding met de camera is verbroken
import-tether-error-busy = De camera is bezig
import-tether-error-not-supported = De camera ondersteunt dit niet
import-tether-check-again = Opnieuw controleren
import-tether-watch-works = “Een map bewaken…” werkt er zonder.
import-tether-description = De foto's van een sessie worden in een eigen map opgeslagen en geïmporteerd.
import-tether-session-label = Sessie
import-tether-session-name-hint = Naam van de sessie
import-tether-save-folder-in = Sla de map ervan op in
import-tether-session-exists = Deze sessie bestaat al en wordt voortgezet.
import-tether-session-title = Tethered sessie
import-tether-start-session = Sessie starten
import-tether-next-photos-title = Volgende foto's
import-tether-next-photos-description = Wat de volgende foto's van deze sessie krijgen wanneer ze worden geïmporteerd.
import-tether-use-for-next = Gebruiken voor volgende foto's
import-tether-setting-name = { $kind ->
    [shutter-speed] Sluitertijd
    [aperture] Diafragma
    [iso] ISO
    [exposure-compensation] Belichtingscompensatie
    [white-balance] Witbalans
    [focus-mode] Focusmodus
   *[storage] Foto's opslaan op
}
import-tether-setting-short-name = { $kind ->
    [iso] ISO
    [exposure-compensation] ±
    [white-balance] WB
    [focus-mode] Focus
   *[storage] Opslaan op
}
import-tether-setting-fixed-hint = { $name }, gekozen door de camera
import-tether-storage-choice = { $storage ->
    [internal-ram] Alleen deze computer
   *[memory-card] Ook de geheugenkaart
}
import-tether-capturing = Opnemen…
import-tether-capture = Opnemen
import-tether-take-photo = Een foto nemen
import-tether-firmware = Firmware { $version }
import-tether-firmware-unknown = Firmware niet bekend
import-tether-live-view = Live view
import-tether-connecting = Verbinden…
import-tether-disconnect = Verbinding verbreken
import-tether-session-ellipsis = Tethered sessie…
import-tether-button-hint = Bedien een camera die via USB is verbonden en importeer de foto's ervan direct
import-tether-session-started = “{ $name }” gestart
import-tether-camera-lost = { $model }: { $technical-details }
import-tether-saving = De laatste foto's opslaan…
import-tether-connect-hint = Verbind een camera met een USB-kabel en zet hem aan.
import-tether-connect-camera = { $model } verbinden
import-tether-next-photos-hint = Kies de bewerkingen en trefwoorden die de volgende foto's krijgen
import-tether-next-photos-ellipsis = Volgende foto's…
import-tether-end-session = Sessie beëindigen
import-tether-live-view-of = Live view van { $model }
import-tether-close-live-view = Live view sluiten

# Stacks in the import view: new photos that look similar are shown as one photo
# until the user opens them. "Decided" groups have a choice for each photo.
import-stacks-toggle = Vergelijkbare foto's stapelen
import-stacks-toggle-hint = Toon nieuwe foto's die op elkaar lijken als één. Ze worden allemaal geïmporteerd, tenzij u anders beslist
import-groups-decided = { $groups ->
    [one] { $groups } groep, { $decided } beslist
   *[other] { $groups } groepen, { $decided } beslist
}
import-groups-review = Groepen beoordelen…
import-groups-review-hint = Vergelijk vergelijkbare nieuwe foto's naast elkaar en kies welke u importeert
# Short labels on a small photo.
import-stack-identical = Identieke bestanden
import-stack-burst = Serie · { $seconds } s
import-stack-same-time = Zelfde tijd
import-stack-similar = Vergelijkbaar
# The same for the title of an open stack.
import-stack-title-identical = { $count ->
    [one] { $count } identiek bestand
   *[other] { $count } identieke bestanden
}
import-stack-title-burst = { $count ->
    [one] Serie · { $count } foto in { $seconds } s
   *[other] Serie · { $count } foto's in { $seconds } s
}
import-stack-title-same-time = { $count ->
    [one] { $count } vergelijkbare foto met dezelfde tijd
   *[other] { $count } vergelijkbare foto's met dezelfde tijd
}
import-stack-title-similar = { $count ->
    [one] { $count } vergelijkbare foto
   *[other] { $count } vergelijkbare foto's
}
# How many photos of a stack are imported.
import-stack-imported = { $imported } van { $count }
import-stack-library = { $count } vergelijkbaar in bibliotheek
import-stack-open-hint = Klik om ze allemaal te tonen
import-stack-close-hint = Klik om ze weer te verbergen
import-stack-compare = Vergelijken…
import-stack-compare-hint = Vergelijk deze foto's naast elkaar (spatiebalk)
import-stack-keep-all = Alles bewaren
import-stack-keep-all-hint = Importeer ze allemaal, ook identieke bestanden, en vind ze niet meer samen
import-stack-collapse = Inklappen
import-stack-collapse-hint = Toon ze weer als één stapel (Esc)

# Comparing the photos of a group with the best one so far. The best photo is on
# the left, and the photo to decide about is on the right.
import-group-best = Tot nu toe best
import-group-number = Groep { $number } van { $total }
import-group-counts = { $kept } bewaard · { $skipped } overgeslagen · { $undecided } niet besloten
import-group-previous-hint = Vorige groep (pijltje omhoog)
import-group-next-hint = Volgende groep (pijltje omlaag)
import-group-skip = Overslaan
import-group-skip-text = Importeer de foto rechts niet
import-group-skip-hint = Het bestand blijft waar het is
import-group-keep = Bewaren
import-group-keep-text = Importeer beide en vind ze niet meer samen
import-group-keep-hint = Foto's zonder beslissing worden ook geïmporteerd, maar de Bibliotheek vindt ze weer
import-group-better = Beter
import-group-better-text = Vergelijk de andere met de foto rechts
import-group-better-hint = Hij wordt de beste foto tot nu toe. U beslist later over de vorige
import-group-undecided = Niet besloten
import-group-skip-rest = De rest overslaan
import-group-skip-rest-hint = Importeer alleen de beste foto van deze groep en die u heeft bewaard
import-group-keep-rest = De rest bewaren
import-group-keep-rest-hint = Bewaar alle foto's van deze groep waarover u niet heeft besloten
import-group-undo = Ongedaan maken
import-group-undo-hint = Neem de laatste beslissing terug (Ctrl+Z, of Cmd+Z op een Mac)
# A button with the key that does the same, like "Skip (X)".
import-group-with-key = { $action } ({ $key })
# The title of a photo that is clearly sharper than others of its group.
import-group-sharpest = { $title } · Scherper
import-sharpest-hint = Duidelijk scherper dan andere foto's van deze groep. Controleer gezichten zelf, want een scherpe achtergrond telt ook mee
import-group-identical-hint = Slechts een van deze bestanden wordt geïmporteerd, tenzij u er meer bewaart
import-groups-all-decided = U heeft over alle groepen beslist
# Develop shell: the tool tabs beside the photo. Widget and scroll identities
# use the stable DevelopTab key, never these labels.
develop-tab-looks = Looks
develop-tab-light = Licht
develop-tab-color = Kleur
develop-tab-detail = Detail
develop-tab-mask = Masker
develop-tab-lens = Lens
develop-tab-crop = Bijsnijden
develop-tab-history = Geschiedenis
develop-tab-looks-help = Cameraprofiel, looks en voorinstellingen
develop-tab-light-help = Belichting, contrast en tooncurves
develop-tab-color-help = Witbalans, verzadiging, zwart-wit, afzonderlijke kleuren en kleurgrading
develop-tab-detail-help = Verscherping, ruisonderdrukking, gladde huid, vignette en korrel
develop-tab-mask-help = Dekking, mengmodus en gebied van de geselecteerde laag
develop-tab-lens-help = Corrigeer vervorming, kleurfranje en donkere hoeken
develop-tab-crop-help = Bijsnijden, rechtzetten, perspectief corrigeren, draaien of spiegelen van de foto
develop-tab-history-photo-help = Momentopnamen, bewerkingsstappen en foto-info

# Develop photo info, in the History tab. The values are raw data: filenames, camera and lens
# metadata, coordinates, and dimensions stay verbatim.
develop-info-title = Info
develop-info-file = Bestand
develop-info-format = Formaat
develop-info-size = Grootte
develop-info-cropped = Bijgesneden
develop-info-hdr = HDR
# { $stops } is the raw number of stops, formatted by the app.
develop-info-hdr-value = Hooglichten tot { $stops } stops boven wit
develop-info-taken = Opgenomen
develop-info-camera = Camera
develop-info-lens = Lens
develop-info-focal-length = Brandpuntsafstand
develop-info-aperture = Diafragma
develop-info-iso = ISO
develop-info-shutter = Sluitertijd
develop-info-location = Locatie
develop-info-focus-area = Focusgebied
develop-info-focus-distance = Focusafstand

# Develop history panel chrome.
develop-history-snapshot-name-hint = Naam van momentopname
develop-history-new-snapshot = Nieuwe momentopname
develop-history-rename-snapshot = Momentopname hernoemen
develop-history-snapshots-section = Momentopnamen
develop-history-steps-section = Stappen

# Develop history step descriptors. Services deliver presentation-neutral
# descriptors, and these complete messages format them. Snapshot names, author
# names, look names, and layer names are raw values and stay verbatim in their
# arguments. Summaries take each part as a complete message in a named
# argument, so translations can reorder them.
develop-history-unedited = Onbewerkt
develop-history-first-edits = Eerste bewerkingen
develop-history-back = Terug naar een eerdere stap
develop-history-one-part = { $part }
develop-history-two-parts = { $first }, { $second }
develop-history-count = { $count ->
    [one] { $count } wijziging
   *[other] { $count } wijzigingen
}
develop-history-author = { $author }: { $step }
develop-history-part-camera-profile = Cameraprofiel
develop-history-part-ai-noise-removal = AI-ruisverwijdering
develop-history-part-repair = Reparatie
develop-history-part-lens-correction = Lenscorrectie
develop-history-part-crop = Uitsnede
# { $kind } is a stable select key of the adjustment group, not display text.
# Shared with the adjustments panels through the same stable mapping.
develop-adjustment-name = { $kind ->
    [noise-reduction] Ruisonderdrukking
    [skin] Huid
    [white-balance] Witbalans
    [light] Licht
    [curves] Tooncurve
    [mixer] Kleurmenger
    [black-white] Zwart-wit
    [color] Kleur
    [grading] Kleurgrading
    [sharpening] Verscherping
    [vignette] Vignette
   *[grain] Korrel
}
# { $slider } is a stable select key of the light slider, not display text.
develop-light-slider-name = { $slider ->
    [exposure] Belichting
    [brightness] Helderheid
    [contrast] Contrast
    [highlights] Hooglichten
    [shadows] Schaduwen
    [whites] Witten
   *[blacks] Zwarten
}
# { $name } is the raw look name.
develop-history-part-look = Look “{ $name }”
develop-history-part-no-look = Geen look
# { $name } is the raw layer name.
develop-history-part-layer-added-one = “{ $name }” toevoegen
develop-history-part-layer-added-count = { $count ->
    [one] { $count } laag toevoegen
   *[other] { $count } lagen toevoegen
}
develop-history-part-layer-removed-one = “{ $name }” verwijderen
develop-history-part-layer-removed-count = { $count ->
    [one] { $count } laag verwijderen
   *[other] { $count } lagen verwijderen
}
develop-history-part-layers-changed = Lagen
develop-history-part-layer-one = Laag “{ $name }”
develop-history-part-layer-order = Volgorde van lagen

# Develop editor shell: dock titles, the variant selector, and statuses.
# Variant numbers, missing add-on names, and diagnostics are raw values and
# stay verbatim in their arguments. Mixer colors use stable select keys.
develop-dock-layers = Lagen
develop-variant-original = Origineel
develop-variant-copy = Kopie { $number }
develop-variant-new-copy = Nieuwe virtuele kopie
develop-variant-new-copy-hint = Bewerk dezelfde foto op een andere manier. Het bestand wordt niet gekopieerd
develop-status-variant-created = Virtuele kopie { $number } gemaakt
develop-error-variant-create = Een virtuele kopie maken is mislukt: { $technical-details }
# { $kind } is a stable select key, not display text; { $number } is the raw
# variant number, supplied for both branches. The status keeps only these
# stable values, so it rerenders after a language change.
develop-status-variant-shown = { $kind ->
    [original] Getoond: origineel
   *[copy] Getoond: kopie { $number }
}
develop-error-variant-open = De kopie openen is mislukt: { $technical-details }
develop-error-histogram = Het histogram berekenen is mislukt: { $technical-details }
develop-no-photo-open = Er is geen foto open
develop-background-title = Achtergrond
develop-background-hint = Wijzigt de hele foto. Voeg een laag toe om een deel ervan te wijzigen.
develop-dust-repair-count = { $count ->
    [one] { $count } reparatie
   *[other] { $count } reparaties
}
develop-error-preview-update = Het voorbeeld bijwerken is mislukt: { $technical-details }
develop-error-preview-before-update = Het vooraanzicht bijwerken is mislukt: { $technical-details }
develop-error-mask-edit = Het masker bewerken is mislukt: { $technical-details }
develop-status-no-mixer-color = Er is geen kleur om te wijzigen. Klik op iets minder grijs
develop-error-mixer-color-pick = Een mengerkleur kiezen is mislukt: { $technical-details }
# { $color } is a stable select key of the mixer color, not display text, so
# the whole status is localized.
develop-status-mixer-color-chosen = { $color ->
    [red] Rood gekozen in de kleurmenger
    [orange] Oranje gekozen in de kleurmenger
    [yellow] Geel gekozen in de kleurmenger
    [green] Groen gekozen in de kleurmenger
    [aqua] Aqua gekozen in de kleurmenger
    [blue] Blauw gekozen in de kleurmenger
    [purple] Paars gekozen in de kleurmenger
   *[magenta] Magenta gekozen in de kleurmenger
}
# { $names } are the raw missing add-on names, joined only at render.
develop-missing-add-ons-warning = Deze foto ziet er anders uit waar hij is bewerkt. Niet op deze computer: { $names }

# Adjustments panel. Section titles reuse develop-adjustment-name and the seven
# light sliders reuse develop-light-slider-name. Kelvin values, pixel and degree
# units, and the numeric curve readout are raw values and stay verbatim.
develop-wb-pick-gray = Grijs kiezen
develop-wb-pick-gray-hint = Klik op iets in de foto dat grijs zou moeten zijn
develop-wb-kelvin = Kelvin
develop-wb-presets = Voorinstellingen:
# { $preset } is a stable select key of a white-balance preset, not display
# text. { $name } is the raw preset name, shown verbatim by the `other` branch
# so an unknown future preset is never mislabeled as a known one.
develop-wb-preset-name = { $preset ->
    [daylight] Daglicht
    [cloudy] Bewolkt
    [shade] Schaduw
    [tungsten] Gloeilamp
    [fluorescent] TL-licht
    [flash] Flits
   *[other] { $name }
}
develop-wb-temperature = Temperatuur
develop-wb-tint = Tint
# { $channel } is a stable select key of a curve channel. RGB is a technical
# token and stays unchanged in every catalog.
develop-channel-name = { $channel ->
    [rgb] RGB
    [red] Rood
    [green] Groen
   *[blue] Blauw
}
# { $name } is a complete channel-name message.
develop-channel-edited = { $name } •
develop-curve-remove-point = Punt verwijderen
develop-curve-remove-point-hint = Klik op de curve om een punt toe te voegen of te selecteren
develop-mixer-not-used-bw = Niet gebruikt in zwart-wit
develop-sharpening-amount = Hoeveelheid
develop-sharpening-radius = Straal
develop-sharpening-threshold = Drempel
develop-sharpening-hint = Straal: grootte van de details. Drempel: laat ruis en gladde gebieden weg.
develop-noise-luminance = Luminantie
develop-noise-keep-detail = Detail behouden
develop-noise-color = Kleur
develop-skin-smoothness = Gladheid
develop-skin-even-color = Egalere kleur
develop-skin-keep-pores = Porien behouden
develop-skin-size = Grootte
develop-skin-hint = Voor een laag die huid selecteert. Egalere kleur: verzwakt rode gebieden. Grootte: van de grootste ongelijkmatigheid in de foto, ongeveer de breedte van een puistje.
develop-vignette-amount = Hoeveelheid
develop-vignette-midpoint = Middelpunt
develop-vignette-roundness = Rondheid
develop-vignette-feather = Vervaging
develop-vignette-hint = Middelpunt: afstand vanaf het midden. Rondheid: links is een rechthoek, rechts een cirkel. Vervaging: hoe zacht de rand is.
develop-grain-amount = Hoeveelheid
develop-grain-size = Grootte
develop-grain-roughness = Ruwheid
develop-grain-hint = Zoom naar 100% om het te beoordelen. Kleine afbeeldingen tonen er minder van.
develop-color-vibrance = Levendigheid
develop-color-saturation = Verzadiging
develop-slider-reset-hint = Dubbelklik om opnieuw in te stellen

# Color tools: the color mixer, color grading, and black and white.
# { $color } is a stable select key of a mixer color, not display text.
develop-mixer-color-name = { $color ->
    [red] Rood
    [orange] Oranje
    [yellow] Geel
    [green] Groen
    [aqua] Aqua
    [blue] Blauw
    [purple] Paars
   *[magenta] Magenta
}
develop-pick-from-photo = Kiezen uit foto
develop-mixer-pick-hint = Klik op een kleur in de foto om die hier te kiezen
develop-mixer-hue = Kleurtint
# { $before } and { $after } are stable select keys of the neighboring mixer
# colors. English lowercases the color names here, unlike the standalone labels.
develop-mixer-hue-hint = Links: meer { $before ->
    [red] rood
    [orange] oranje
    [yellow] geel
    [green] groen
    [aqua] aqua
    [blue] blauw
    [purple] paars
   *[magenta] magenta
}. Rechts: meer { $after ->
    [red] rood
    [orange] oranje
    [yellow] geel
    [green] groen
    [aqua] aqua
    [blue] blauw
    [purple] paars
   *[magenta] magenta
}.
develop-mixer-saturation = Verzadiging
develop-mixer-luminance = Luminantie
# { $tone } is a stable select key of a grading tone, not display text.
develop-tone-name = { $tone ->
    [shadows] Schaduwen
    [midtones] Middentonen
   *[highlights] Hooglichten
}
develop-grading-wheel-hint = Sleep in het wiel om een kleur toe te voegen. Dubbelklik verwijdert die
develop-grading-hue = Kleurtint
develop-grading-saturation = Verzadiging
develop-grading-luminance = Luminantie
develop-grading-blending = Menging
develop-grading-balance = Balans
develop-grading-hint = Menging: hoe ver de tonen overlappen. Balans: links tellen meer tonen als schaduwen, rechts als hooglichten.
develop-bw-remove-color = Kleur verwijderen
develop-bw-remove-color-hint = Kleurgrading werkt nog steeds, bijvoorbeeld voor sepia
develop-bw-filter = Filter
# { $filter } is a stable select key of a black-and-white filter, not display
# text. { $name } is the raw filter name, shown verbatim by the `other` branch
# so an unknown value is never mislabeled as a known filter.
develop-bw-filter-name = { $filter ->
    [none] Geen
    [yellow] Geel
    [orange] Oranje
    [red] Rood
    [green] Groen
    [blue] Blauw
   *[other] { $name }
}
develop-bw-filter-custom = Aangepast
develop-bw-filter-hint = Alsof er een gekleurd filter voor de lens zit

# Hue-range wheel for masks. The degree unit and the color readout are raw.
develop-hue-pick-hint = Klik op een kleur in de foto om het bereik daarheen te verplaatsen
develop-hue-wheel-hint = Sleep het bereik naar andere kleuren, de zijkanten om het breder te maken en de curven om te kiezen hoe verzadigd de kleuren zijn.{ "\u000A" }Grijs zit in het midden. Klik erbuiten om het bereik daarheen te verplaatsen
develop-hue-hue = Kleurtint
develop-hue-width = Breedte
develop-hue-least-saturated = Minst verzadigd
develop-hue-most-saturated = Meest verzadigd
develop-hue-smoothness = Gladheid
develop-error-hue-pick = Een kleur kiezen is mislukt: { $technical-details }
develop-status-hue-gray = Dit is grijs. Klik op iets met een kleur

# Grey picker for the white balance. The RGB percent readout is a raw technical
# value and stays verbatim.
develop-error-grey-pick = Witbalans kiezen is mislukt: { $technical-details }
develop-status-grey-too-dark = Te donker om daar een kleur te zien. Klik op een lichter grijs
develop-status-grey-too-bright = Daar te fel, dus de kleur gaat verloren. Klik op een donkerder grijs
develop-status-grey-out-of-range = Deze kleur is te sterk om grijs te worden. De witbalans is op zijn limiet
develop-status-grey-set = Witbalans ingesteld
develop-grey-hint-too-dark = Te donker
develop-grey-hint-too-bright = Te fel
develop-grey-hint-gray = Al grijs
develop-grey-hint-colorful = Te kleurrijk
develop-grey-hint-click = Klik om grijs te maken

# Histogram. The style choices reuse histogram-brightness and the raw RGB token.
develop-histogram-hint = Klik om tussen kleuren en helderheid te schakelen
# { $stops } is the raw number of stops above white.
develop-histogram-hint-hdr = Klik om tussen kleuren en helderheid te schakelen{ "\u000A" }Rechts van de lichte lijn: hooglichten helderder dan wit, tot { $stops ->
    [one] { $stops } stop
   *[other] { $stops } stops
}
# { $kind } is a stable select key (shadows/highlights); { $percent } is the raw
# formatted percentage or dash.
develop-histogram-clipping = { $kind ->
    [shadows] Schaduwen
   *[highlights] Hooglichten
} { $percent }
develop-histogram-clipping-shadows-hint = Schaduwen: deel van de foto met verloren detail in minstens één kleurkanaal
develop-histogram-clipping-highlights-hint = Hooglichten: deel van de foto met verloren detail in minstens één kleurkanaal
develop-histogram-clipping-highlights-hdr-hint = Hooglichten: deel van de foto dat helderder is dan dit scherm kan tonen

# AI noise removal. The raw fallback problem text goes only through
# technical-details in the localized wrapper.
develop-denoise-toggle = AI-ruisverwijdering
develop-denoise-toggle-hint = Voor foto's die met weinig licht zijn genomen. Een neuraal netwerk op deze computer verwijdert de ruis en behoudt de details. De foto wordt nergens heen verstuurd
develop-denoise-amount = Hoeveelheid
# { $percent } is the raw formatted progress percentage.
develop-denoise-progress = Ruis verwijderen… { $percent }%
develop-error-denoise = De ruis verwijderen is mislukt: { $technical-details }
develop-status-denoise-fallback = Ruis verwijderd zonder de videokaart, wat langzamer is ({ $technical-details })

# Dodge and burn choices. The stored layer names are raw persisted values and
# are never localized; only the choice labels are.
develop-dodge-burn-title = Lichter en donkerder maken
# { $change } is a stable select key (dodge/burn), not display text.
develop-dodge-burn-change = { $change ->
    [dodge] Lichter
   *[burn] Donkerder
}
develop-dodge-burn-dodge-hint = Maak delen van de foto lichter
develop-dodge-burn-burn-hint = Maak delen van de foto donkerder
develop-dodge-burn-change-label = Wijzigen
# { $tones } is a stable select key of the reacting brightness range.
develop-dodge-burn-tones = { $tones ->
    [all] Alle tonen
    [shadows] Schaduwen
    [midtones] Middentonen
   *[highlights] Hooglichten
}
develop-dodge-burn-tones-hint = Welke delen reageren, op basis van hun helderheid in de onbewerkte foto
develop-dodge-burn-hint = Schilder opnieuw over een plek om het sterker te maken. Alt verwijdert er wat van.

# Color chart camera profiles. The editable default profile name and the made
# profile's name are raw persisted values and stay verbatim. Unknown chart
# diagnostics appear only as technical details.
develop-chart-new-profile = Nieuw profiel van een kleurkaart…
develop-chart-new-profile-hint = Maak een profiel voor uw camera van een foto van een kleurkaart met 24 vlakken, zoals de Calibrite ColorChecker Passport Photo 2
develop-chart-not-found = Er is geen kleurkaart gevonden. Verplaats de hoeken naar de vlakken ervan
develop-error-chart-search = Naar een kleurkaart zoeken is mislukt: { $technical-details }
develop-chart-title = Profiel van een kleurkaart
develop-chart-searching = Naar de kaart zoeken…
# { $before } and { $after } are the raw formatted average color differences.
develop-chart-difference = Gemiddeld kleurverschil in deze foto: { $before } zonder en { $after } met het profiel
develop-chart-difference-hint = Gemeten op de 24 vlakken met gecorrigeerde witbalans (CIEDE2000). Ongeveer 1 is nauwelijks zichtbaar
# { $best } is the raw formatted achievable difference.
develop-chart-cast-warning = ⚠ De witbalans van de camera past niet bij dit licht. Als u die in de camera instelt en de foto's opnieuw neemt, kan het verschil { $best } zijn
# { $kind } is a stable select key of the chart problem, not display text. The
# four domain branches keep the exact warning messages; `other` is for
# unstructured errors and shows the raw diagnostic as technical details.
develop-chart-problem = { $kind ->
    [not-found] ⚠ De kaart is niet op deze plaats. Verplaats de hoeken naar die van de 24 kleurvlakken
    [too-bright] ⚠ Het witte vlak is te fel om te meten. Neem de foto met minder belichting
    [too-dark] ⚠ De kaart is te donker. Neem de foto met meer belichting
    [unusable] ⚠ Geen profiel past bij deze kleuren. Neem de foto in egaal licht zonder reflecties
   *[other] ⚠ { $technical-details }
}
develop-chart-move-corners = Verplaats de hoeken naar die van de 24 kleurvlakken
develop-chart-name = Naam
develop-chart-set-wb = Stel de witbalans in
develop-chart-set-wb-hint = Maakt de grijze vlakken grijs in deze foto
develop-chart-set-exposure = Stel de belichting in
develop-chart-set-exposure-hint = Geeft de grijze vlakken het licht dat ze reflecteren, 18% voor middengrijs
develop-chart-make-profile = Profiel maken
develop-chart-find-again = Opnieuw zoeken
# { $name } is the raw made-profile name.
develop-chart-profile-made = Profiel “{ $name }” gemaakt. U kunt het naar de andere foto's in dit licht kopiëren
# { $kind } is a stable select key of the chart problem, not display text. The
# four domain branches keep "Failed to make the profile: <problem>" exactly;
# `other` shows the raw diagnostic as technical details. This is the status-bar
# operation error, distinct from the canvas warning develop-chart-problem.
develop-error-chart-profile = { $kind ->
    [not-found] Profiel maken is mislukt: de kaart is niet op deze plaats. Verplaats de hoeken naar die van de 24 kleurvlakken
    [too-bright] Profiel maken is mislukt: het witte vlak is te fel om te meten. Neem de foto met minder belichting
    [too-dark] Profiel maken is mislukt: de kaart is te donker. Neem de foto met meer belichting
    [unusable] Profiel maken is mislukt: geen profiel past bij deze kleuren. Neem de foto in egaal licht zonder reflecties
   *[other] Profiel maken is mislukt: { $technical-details }
}
# Raw fallback when a non-chart ServiceError has no shared structured mapping.
develop-error-chart-profile-fallback = Profiel maken is mislukt: { $technical-details }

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
    [standard] Standaard
    [neutral] Neutraal
    [flat] Vlak
    [linear] Lineair
    [embedded] Uit de foto
   *[file] { $name }
}
develop-profile-hint = { $profile ->
    [standard] De kleuren en het contrast die bij de camera passen
    [neutral] Minder contrast, met meer details in donkere en lichte gebieden
    [flat] Weinig contrast, als begin voor uw eigen bewerkingen
    [linear] Het licht zoals het is gemeten, wat donker lijkt
    [embedded] Het profiel dat de camera of een ander programma heeft opgeslagen
   *[file] Een geïmporteerd profiel
}
# { $camera-kind } is "known" with the raw camera name in { $camera }, or "any".
develop-profile-imported-hint = { $camera-kind ->
    [known] Een geïmporteerd profiel voor { $camera }
   *[any] Een geïmporteerd profiel voor elke camera
}

# Copy, paste, reset, and profile choice in the Develop toolbar and the Library
# edits menu. RAW is a technical token.
develop-copy-edits = Bewerkingen kopiëren
develop-copy-edits-hint = Kopieer de aanpassingen, de look en het cameraprofiel van deze foto. Niet de lagen, uitsnede, lenscorrectie en reparaties ervan
develop-paste-edits = Bewerkingen plakken
develop-paste-edits-hint = Gebruik de gekopieerde aanpassingen voor deze foto
develop-paste-edits-disabled-hint = Kopieer eerst de bewerkingen van een andere foto
develop-paste-edits-hint-selection = Gebruik de gekopieerde bewerkingen voor alle geselecteerde foto's
develop-paste-edits-disabled-hint-selection = Kopieer eerst de bewerkingen van een foto
develop-paste-repairs = Reparaties plakken
develop-use-preset-menu = Voorinstelling gebruiken
develop-reset-edits = Bewerkingen opnieuw instellen…
develop-camera-profile-menu = Cameraprofiel
develop-camera-profile-disabled-hint = Alleen RAW-foto's hebben een cameraprofiel
# { $count } is the numeric number of copied settings.
develop-status-copied-settings = { $count ->
    [one] { $count } instelling
   *[other] { $count } instellingen
} gekopieerd
develop-status-nothing-to-copy = Deze foto heeft geen aanpassingen om te kopiëren
develop-error-copy-edits = De aanpassingen kopiëren is mislukt: { $technical-details }
develop-status-nothing-to-paste = Niets om te plakken. Kopieer eerst de bewerkingen van een foto
develop-error-change-edits = De bewerkingen wijzigen is mislukt: { $technical-details }
# { $count } is the numeric number of photos being checked.
develop-status-checking-profile = Cameraprofiel controleren voor { $count ->
    [one] { $count } foto
   *[other] { $count } foto's
}…
develop-error-check-profile = Het cameraprofiel controleren is mislukt: { $technical-details }

# The result of a change of edits, mapped from the owned PendingOperation
# descriptor in edit_presets.rs. { $changed }, { $unfit }, and { $failed } are
# numeric arguments with their own plurals; { $unfit-kind } and { $failed-kind }
# are stable select keys ("zero"/"nonzero") that include or omit the complete
# clauses. { $settings } is the numeric number of pasted settings; { $name } is
# the raw camera-profile or preset name.
develop-status-pasted = Geplakt { $settings ->
    [one] { $settings } instelling
   *[other] { $settings } instellingen
} in { $changed ->
    [one] { $changed } foto
   *[other] { $changed } foto's
}{ $unfit-kind ->
    [zero] { "" }
   *[nonzero] { ". " }{ $unfit ->
        [one] { $unfit } foto kan het cameraprofiel niet gebruiken
       *[other] { $unfit } foto's kunnen het cameraprofiel niet gebruiken
    }
}{ $failed-kind ->
    [zero] { "" }
   *[nonzero] { ". " }{ $failed ->
        [one] { $failed } foto
       *[other] { $failed } foto's
    } mislukt
}
develop-status-profile-used = Cameraprofiel “{ $name }” gebruikt voor { $changed ->
    [one] { $changed } foto
   *[other] { $changed } foto's
}{ $unfit-kind ->
    [zero] { "" }
   *[nonzero] { ". " }{ $unfit ->
        [one] { $unfit } foto kan het cameraprofiel niet gebruiken
       *[other] { $unfit } foto's kunnen het cameraprofiel niet gebruiken
    }
}{ $failed-kind ->
    [zero] { "" }
   *[nonzero] { ". " }{ $failed ->
        [one] { $failed } foto
       *[other] { $failed } foto's
    } mislukt
}
develop-status-preset-used = “{ $name }” gebruikt voor { $changed ->
    [one] { $changed } foto
   *[other] { $changed } foto's
}{ $unfit-kind ->
    [zero] { "" }
   *[nonzero] { ". " }{ $unfit ->
        [one] { $unfit } foto kan het cameraprofiel niet gebruiken
       *[other] { $unfit } foto's kunnen het cameraprofiel niet gebruiken
    }
}{ $failed-kind ->
    [zero] { "" }
   *[nonzero] { ". " }{ $failed ->
        [one] { $failed } foto
       *[other] { $failed } foto's
    } mislukt
}
develop-status-reset = Opnieuw ingesteld: { $changed ->
    [one] { $changed } foto
   *[other] { $changed } foto's
}{ $unfit-kind ->
    [zero] { "" }
   *[nonzero] { ". " }{ $unfit ->
        [one] { $unfit } foto kan het cameraprofiel niet gebruiken
       *[other] { $unfit } foto's kunnen het cameraprofiel niet gebruiken
    }
}{ $failed-kind ->
    [zero] { "" }
   *[nonzero] { ". " }{ $failed ->
        [one] { $failed } foto
       *[other] { $failed } foto's
    } mislukt
}
# When nothing changed, the operation does not appear. { $unfit-kind } chooses
# between the two bases; the failed clause follows either.
develop-status-nothing-changed = { $unfit-kind ->
    [zero] Niets gewijzigd. De foto's zien er al zo uit
   *[nonzero] Niets gewijzigd. { $unfit ->
        [one] { $unfit } foto kan het cameraprofiel niet gebruiken
       *[other] { $unfit } foto's kunnen het cameraprofiel niet gebruiken
    }
}{ $failed-kind ->
    [zero] { "" }
   *[nonzero] { ". " }{ $failed ->
        [one] { $failed } foto
       *[other] { $failed } foto's
    } mislukt
}

# The reset confirmation, with complete title, text, and accept messages.
# { $count } is the numeric number of photos to reset.
develop-reset-question = De bewerkingen van { $count ->
    [one] { $count } foto
   *[other] { $count } foto's
} opnieuw instellen?
develop-reset-text = Aanpassingen, lagen, uitsnede en reparaties worden verwijderd. De geschiedenis van elke foto in Ontwikkelen behoudt de eerdere bewerkingen.
develop-reset-accept = Bewerkingen opnieuw instellen

# The presets panel and its save and manage dialogs. DialogCancel is shared;
# the action labels are scoped to the Develop dialogs.
develop-presets-title = Voorinstellingen
develop-save-as-preset = Opslaan als voorinstelling…
develop-save-as-preset-hint = Sla de aanpassingen en de look op voor andere foto's
develop-save-as-preset-disabled-hint = Deze foto heeft geen aanpassingen om op te slaan
develop-rename-or-delete = Hernoemen of verwijderen…
develop-no-presets = Geen opgeslagen voorinstellingen
develop-save-preset-title = Opslaan als voorinstelling
develop-preset-name-hint = Naam
develop-preset-replace-warning = Dit vervangt de voorinstelling met dezelfde naam
develop-action-save = Opslaan
develop-action-replace = Vervangen
develop-action-rename = Hernoemen
develop-action-delete = Verwijderen
develop-action-close = Sluiten
develop-action-import = Importeren…
develop-action-export = Exporteren…
develop-action-export-all = Alles exporteren…
# { $name } is the raw preset name.
develop-status-preset-saved = Voorinstelling “{ $name }” opgeslagen
# { $name } is the raw new preset name.
develop-status-preset-renamed = Voorinstelling hernoemd naar “{ $name }”
develop-status-preset-name-taken = Er is al een voorinstelling met deze naam
develop-error-preset-rename = De voorinstelling hernoemen is mislukt: { $technical-details }
# { $name } is the raw deleted preset name.
develop-status-preset-deleted = Voorinstelling “{ $name }” verwijderd
develop-error-import-presets-save = De importvoorinstellingen opslaan is mislukt: { $technical-details }
develop-error-presets-save = De voorinstellingen opslaan is mislukt: { $technical-details }
# A standalone count label beside a preset name in the manage list, formatted
# immediately for that widget, never embedded in a status sentence.
develop-setting-count = { $count ->
    [one] { $count } instelling
   *[other] { $count } instellingen
}

# The shared manage list of preset_dialog.rs.
develop-manage-empty = Niets is opgeslagen
develop-rename-disabled-hint = Voer een naam in die nog niet wordt gebruikt

# Layer templates: the toolbar menu, the dialogs, the reports, and the
# mask-doubt signs. Template names and paths are raw values; raw name lists are
# joined only as raw list values when the status is rendered.
develop-add-layer-template-menu = Laagsjabloon toevoegen
develop-templates-menu = Sjablonen
develop-templates-menu-hint = Gebruik dezelfde lagen in meerdere foto's
develop-no-templates = Nog geen sjablonen
develop-save-as-template = Opslaan als sjabloon…
develop-save-as-template-hint = Sla de lagen met hun maskers op om ze in andere foto's te gebruiken
develop-save-as-template-disabled-hint = Deze foto heeft geen lagen
develop-manage-templates = Sjablonen beheren…
# { $count } is the numeric number of layers the template adds.
develop-template-add-hint = { $count ->
    [one] { $count } laag
   *[other] { $count } lagen
} toevoegen
# A standalone count label beside a template name in the manage list, formatted
# immediately for that widget, never embedded in a status sentence.
develop-layer-count = { $count ->
    [one] { $count } laag
   *[other] { $count } lagen
}
# { $doubt } is a stable select key of the mask doubt; the click instruction is
# part of the complete hint message, after the line break.
develop-mask-doubt-hint = { $doubt ->
    [painted] Dit masker is geschilderd voor een andere foto. Controleer of het past
    [found-subject] Dit is opnieuw gezocht in deze foto. Controleer of het het juiste gebied is
   *[missing-subject] Niets geschikts is in deze foto gevonden, dus de laag is verborgen. Kies het gebied ervan en toon de laag dan
}.{ "\u000A" }Klik om dit teken te verwijderen.
# { $added } and { $missing } are numeric; { $missing-kind } and { $check-kind }
# are stable select keys ("zero"/"nonzero") for the complete clauses.
develop-status-layers-added = { $added ->
    [one] { $added } laag
   *[other] { $added } lagen
} toegevoegd{ $missing-kind ->
    [zero] { "" }
   *[nonzero] { ". " }{ $missing ->
        [one] { $missing } laag zonder passend gebied is verborgen
       *[other] { $missing } lagen zonder passend gebied zijn verborgen
    }
}{ $check-kind ->
    [zero] { "" }
   *[nonzero] { ". " }Controleer de maskers die met ⚠ zijn gemarkeerd
}
develop-layer-templates-title = Laagsjablonen
# { $name } is the raw template name.
develop-status-template-saved = Sjabloon “{ $name }” opgeslagen
# { $name } is the raw new template name.
develop-status-template-renamed = Sjabloon hernoemd naar “{ $name }”
# { $name } is the raw deleted template name.
develop-status-template-deleted = Sjabloon “{ $name }” verwijderd
develop-status-no-layers-to-save = Er zijn geen lagen om op te slaan
develop-error-template-save = Het sjabloon opslaan is mislukt: { $technical-details }
develop-error-templates-save = De sjablonen opslaan is mislukt: { $technical-details }
develop-error-templates-import = Laagsjablonen importeren is mislukt: { $technical-details }
# { $count } is the numeric number of imported templates; { $path } is the raw
# path; { $renamed-kind } and { $mask-check-kind } are stable select keys;
# { $names } are the raw final template names, joined only at render.
develop-status-templates-imported = { $count ->
    [one] { $count } sjabloon
   *[other] { $count } sjablonen
} geïmporteerd uit { $path }{ $renamed-kind ->
    [zero] { "" }
   *[nonzero] { ". " }Conflicten hernoemd; uiteindelijke namen: { $names }
}{ $mask-check-kind ->
    [zero] { "" }
   *[nonzero] { ". " }Controleer de maskers die met ⚠ zijn gemarkeerd nadat u ze heeft toegepast
}
develop-status-template-gone = Een sjabloon is niet meer opgeslagen
# { $count } is the numeric number of exported templates; { $path } is raw.
develop-status-templates-exported = { $count ->
    [one] { $count } sjabloon
   *[other] { $count } sjablonen
} geëxporteerd naar { $path }
develop-error-templates-export = Laagsjablonen exporteren is mislukt: { $technical-details }
# { $name } is the raw template name.
develop-status-adding-template = “{ $name }” toevoegen…
# { $name } is the raw template name; { $count } is the numeric photo count.
develop-status-adding-template-to = “{ $name }” toevoegen aan { $count ->
    [one] { $count } foto
   *[other] { $count } foto's
}…
develop-error-add-layers = De lagen toevoegen is mislukt: { $technical-details }
# { $changed }, { $check }, and { $failed } are numeric; { $check-kind } and
# { $failed-kind } are stable select keys ("zero"/"nonzero").
develop-status-templates-added = Lagen toegevoegd aan { $changed ->
    [one] { $changed } foto
   *[other] { $changed } foto's
}{ $check-kind ->
    [zero] { "" }
   *[nonzero] { ". " }Controleer de maskers van { $check ->
        [one] { $check } foto
       *[other] { $check } foto's
    } in Ontwikkelen, die met ⚠ zijn gemarkeerd
}{ $failed-kind ->
    [zero] { "" }
   *[nonzero] { ". " }{ $failed ->
        [one] { $failed } foto
       *[other] { $failed } foto's
    } mislukt
}
# The app-supplied filter name of the native template file dialogs. The default
# filename payloads stay unchanged raw values.
develop-template-file-filter = Laagsjablonen
develop-save-template-title = Lagen opslaan als sjabloon
develop-template-name-hint = Naam, zoals Portret
# { $count } is the raw numeric number of selected layers.
develop-template-only-selected = Alleen de geselecteerde ({ $count })
# { $count } is the raw numeric number of all layers.
develop-template-whole-stack = De hele stapel ({ $count })
develop-template-masks-note = Maskers worden ook opgeslagen. Onderwerpen, personen en de lucht worden in elke foto opnieuw gezocht.
develop-template-replace-warning = Dit vervangt het sjabloon met dezelfde naam

# The lens panel. Lens names, camera names, and diagnostics are raw values and
# stay verbatim. Unit suffixes (" mm", "f/…") and the numeric slider formats
# stay raw, like the other Develop units. The *-kind arguments are stable
# select keys, so each text is one complete message whose branches a
# translation can reword.
develop-lens-correct = Corrigeer de lens
develop-lens-correct-hint = Zet uit om te vergelijken. De instellingen blijven behouden.
develop-lens-profile-title = Profiel
develop-lens-manual-title = Handmatig
develop-lens-reset = Opnieuw instellen
develop-lens-fringes-title = Kleurfranje aan lichte randen
develop-lens-zoom-hint = Zoom naar 100% om het te beoordelen.
develop-lens-applies-hint = Wordt op de hele foto toegepast, vóór alle lagen.
# Slider labels shared by the manual group and the profile amounts.
develop-lens-distortion = Vervorming
develop-lens-corners = Hoeken
develop-lens-red-cyan = Rood / Cyaan
develop-lens-blue-yellow = Blauw / Geel
develop-lens-purple = Paars
develop-lens-green = Groen
develop-lens-use-profile = Lensprofiel gebruiken
develop-lens-use-profile-hint = Van Lensfun, een geïmporteerd XML-profiel of de foto zelf
develop-lens-choose = Lens kiezen…
# The hover text of the Import… button (develop-action-import).
develop-lens-import-hint = Importeer Lensfun XML- of XML.GZ-lensprofielen
develop-lens-source-database = Database
develop-lens-source-database-hint = Van Lensfun of van een profiel dat u heeft geïmporteerd
develop-lens-source-embedded = Uit de foto
# Also the weak text below an embedded profile; same words, one message.
develop-lens-source-embedded-hint = Opgeslagen in de foto door de camera
# { $name } is the raw detected lens name.
develop-lens-found = Gevonden: { $name }
develop-lens-photo-contains-profile = De foto bevat een profiel.
# { $stored-kind } is "known" with the raw stored lens name in { $lens }, or
# "unknown" without one.
develop-lens-not-found = { $stored-kind ->
    [known] Zeker niet gevonden: { $lens }
   *[unknown] De foto bevat de naam van de lens niet.
}
develop-lens-finished-photo-hint = Veel camera's corrigeren kant-en-klare foto's al. Controleer eerst rechte lijnen.
develop-lens-search-hint = Zoeken, bijvoorbeeld: 24-70 2.8
# { $source } is a stable select key ("imported"/"lensfun"); { $name } is the
# raw lens name, shown verbatim by both branches.
develop-lens-choice-name = { $source ->
    [imported] { $name } (geïmporteerd)
   *[lensfun] { $name }
}
# { $found-kind } is a stable select key ("none"/"some"/"capped"); { $count }
# and { $shown } are numeric.
develop-lens-search-count = { $found-kind ->
    [none] Geen lens gevonden
    [some] { $count } gevonden
   *[capped] { $shown } van { $count } getoond
}
develop-lens-focal-length-hint = Brandpuntsafstand
develop-lens-aperture-hint = Diafragma. Nodig om donkere hoeken te corrigeren
# { $profile-kind } is a stable select key ("embedded"/"database").
develop-lens-amount-missing-hint = { $profile-kind ->
    [embedded] De foto bevat dit niet of niet in een bekende vorm
   *[database] Niet gemeten voor deze lens
}
develop-lens-remove-fringes = Kleurfranje verwijderen
develop-error-lens-correction = Deze lenscorrectie kan niet worden gebruikt: { $technical-details }
develop-status-lens-profile-unusable = Dit lensprofiel kan niet voor deze foto worden gebruikt
develop-error-lens-profiles-import = Lensprofielen importeren is mislukt: { $technical-details }
# The app-supplied filter name of the native lens-profile file dialog.
develop-lens-file-filter = Lensfun XML-profielen
develop-status-lens-profile-already-imported = Dit lensprofielbestand is al geïmporteerd
# The structured import report. { $added } and { $more } are numeric;
# { $renamed-shape } is a stable select key ("none"/"one"/"two"/"three"/
# "more") that selects how many raw old/new name pairs the message shows, so
# no renamed list is flattened into an English string. The string literals
# keep the exact spaces and punctuation of the previous status.
develop-status-lens-profiles-imported = { $added ->
    [one] { $added } lensprofielvermelding
   *[other] { $added } lensprofielvermeldingen
} geïmporteerd{ $renamed-shape ->
    [none] { "" }
    [one] { "; hernoemd " }“{ $old-1 }” → “{ $new-1 }”
    [two] { "; hernoemd " }“{ $old-1 }” → “{ $new-1 }”, “{ $old-2 }” → “{ $new-2 }”
    [three] { "; hernoemd " }“{ $old-1 }” → “{ $new-1 }”, “{ $old-2 }” → “{ $new-2 }”, “{ $old-3 }” → “{ $new-3 }”
   *[more] { "; hernoemd " }“{ $old-1 }” → “{ $new-1 }”, “{ $old-2 }” → “{ $new-2 }”, “{ $old-3 }” → “{ $new-3 }”, en { $more } meer
}

# The look panel. Look and profile names, camera names, and diagnostics are
# raw values and stay verbatim. Camera-profile presentation reuses the shared
# develop-profile-* messages through develop::profile_text.
develop-look-profile-label = Cameraprofiel
develop-look-profile-label-hint = Hoe het licht dat de camera heeft gemeten kleuren wordt
# The raw file diagnostic is identified as technical details.
develop-look-profile-not-used = ⚠ Het profiel wordt niet gebruikt: { $technical-details }
# { $camera } is the raw camera name.
develop-look-default-for-camera = Gebruiken voor nieuwe foto's van { $camera }
# { $group } is a stable select key ("color"/"film"/"cinema"/"black-white"/
# "imported") of the look group, never the translated label.
develop-look-group = { $group ->
    [color] Kleur
    [film] Film
    [cinema] Cinema
    [black-white] Z&W
   *[imported] Geïmporteerd
}
develop-look-empty-hint = Importeer kleurtabellen (.cube) om ze hier te gebruiken.
# The hover text of the Import… button (develop-action-import).
develop-look-import-button-hint = Kleurtabellen (.cube) en cameraprofielen (.dcp)
# { $name } is the raw look name; the raw file diagnostic is identified as
# technical details.
develop-look-not-used = ⚠ “{ $name }” wordt niet gebruikt: { $technical-details }
develop-look-amount = Hoeveelheid
# The display name of the tile that stands for the photo without a look. The
# functional name of that synthetic look stays unchanged.
develop-look-none = Geen
# { $look-kind } is "none" or "some" with the raw look name in { $name }.
develop-look-section-title = { $look-kind ->
    [none] Looks
   *[some] Looks: { $name }
}
develop-look-remove-from-list = Uit lijst verwijderen
# { $name } is the raw shown name of the imported file. This text came from a
# Rust line-continuation literal; the whitespace is byte-identical.
develop-look-remove-hint = Verwijder “{ $name }” uit de lijst. Foto's die het gebruiken, blijven zoals ze zijn en u kunt het opnieuw importeren
develop-error-look-previews = De looks tonen is mislukt: { $technical-details }
develop-error-look-list-store = De lijst met looks opslaan is mislukt: { $technical-details }
develop-error-look-import = De look importeren is mislukt: { $technical-details }
# The structured import status. { $kind } is a stable select key
# ("look"/"profile-camera"/"profile"); { $name } and { $camera } are raw
# values shown verbatim by the branches that use them.
develop-status-look-imported = { $kind ->
    [look] Look “{ $name }” geïmporteerd
    [profile-camera] Profiel “{ $name }” geïmporteerd voor { $camera }
   *[profile] Profiel “{ $name }” geïmporteerd
}
# The app-supplied filter name of the native look file dialog.
develop-look-file-filter = Looks en cameraprofielen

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
develop-layers-add-menu = + Laag
develop-layers-add-question = Welk gebied moet het wijzigen?
develop-layers-whole-photo = Hele foto
develop-layers-add-menu-hint = Voeg een laag met alle aanpassingen toe, voor de hele foto of een deel ervan
develop-layers-action-group = Groep
develop-layers-action-duplicate = Dupliceren
develop-layers-action-ungroup = Groepering opheffen
develop-layers-save-as-template = Opslaan als sjabloon…
# The toolbar button hints, combined with their shortcut by shortcut-hint.
develop-layers-group-hint = Groepeer de geselecteerde lagen
develop-layers-duplicate-hint = Dupliceer de geselecteerde lagen
develop-layers-delete-hint = Verwijder de geselecteerde lagen
develop-layers-select-first-hint = Selecteer eerst een laag
develop-layers-nodes-toggle = Knooppunten
develop-layers-nodes-toggle-hint = Toon de lagen en maskers als verbonden knooppunten, om maskers tussen lagen te verplaatsen
# Also the hover text of the background node in the node view.
develop-layers-background-hint = Pas de hele foto aan
# Also the plain hover text of the eye button in the node view.
develop-layers-show-hide = Tonen of verbergen
# { $collapsed-kind } is a stable select key ("collapsed"/"expanded").
develop-layers-group-visibility-hint = { $collapsed-kind ->
    [collapsed] Toon de lagen in deze groep
   *[expanded] Verberg de lagen in deze groep
}
develop-layers-color-tag-hint = Kleur wijzigen
develop-layers-move-down-hint = Omlaag verplaatsen
develop-layers-move-up-hint = Omhoog verplaatsen
# { $modifiers } is the raw formatted command modifier of the platform. The
# newline is byte-identical to the previous literal.
develop-layers-name-hint = Dubbelklik om te hernoemen, rechtsklik voor meer.{ "\u000A" }{ $modifiers }+klik en Shift+klik selecteren meerdere lagen.
develop-layers-opacity = Dekking
develop-layers-blend-mode = Mengmodus
# { $count } is the numeric number of layers in the group.
develop-layers-group-count = Groep met { $count ->
    [one] { $count } laag
   *[other] { $count } lagen
}
develop-layers-add-for = Een laag toevoegen voor

# The mask section, the mask shape settings, and the brush settings.
develop-layers-add-area-menu = + Gebied
develop-layers-add-area-hint = Voeg een gebied toe aan het masker van deze laag
develop-layers-show-mask = Masker tonen
develop-layers-show-mask-hint = Kleur het gemaskeerde gebied rood. Lagen zonder wijzigingen tonen het altijd
develop-layers-whole-photo-mask-note = De laag wijzigt de hele foto.
develop-layers-edit-mask-hint = Bewerk dit masker
develop-layers-remove-hint = Verwijderen
develop-layers-feather = Vervaging
develop-layers-edge-smoothness = Randgladheid
develop-layers-edge-smoothness-hint = Negeer ruis en fijne textuur in helderheids- en kleurbereiken
develop-layers-density = Dichtheid
develop-layers-invert = Omkeren
develop-layers-linear-gradient-note = Sleep de handvatten op de foto. Volledig effect begint bij groen.
develop-layers-radial-gradient-note = Sleep de handvatten op de foto: groen verplaatst, rood verandert de grootte, blauw roteert.
develop-layers-brush-paint = Schilderen
develop-layers-brush-paint-hint = Aan het masker toevoegen
develop-layers-brush-erase = Wissen
develop-layers-brush-erase-hint = Uit het masker verwijderen (of houd Alt ingedrukt tijdens het schilderen)
develop-layers-brush-clear = Leegmaken
develop-layers-darkest = Donkerste
develop-layers-brightest = Helderst
# Also the smoothness slider of the color range in the area tools.
develop-layers-smoothness = Gladheid
# Also the pick label of the color range in the area tools.
develop-layers-pick-from-photo = Kiezen uit foto
develop-layers-pick-luminance-hint = Klik op de foto om de helderheid daar te selecteren
# This text came from a Rust line-continuation literal; the whitespace is
# byte-identical to the previous text.
develop-layers-subject-note = Geselecteerd op kleur. Als er iets ontbreekt, teken dan een ander kader met het Onderwerp-gereedschap of schilder met het penseel.
# Also the weak note of the people mask in the people tool.
develop-layers-sky-note = Als er iets ontbreekt of te veel is, voeg een penseel toe.
develop-layers-brush-size = Grootte
develop-layers-brush-hardness = Hardheid
develop-layers-brush-strength = Sterkte
develop-layers-pen-pressure = Pendruk
develop-layers-brush-note = Sleep op de foto om te schilderen. [ en ] wijzigen de grootte.

# The area tools: the color range and the canvas note of the active tool.
develop-areas-remove-color-hint = Klik om te verwijderen
develop-areas-pick-color-hint = Klik op een kleur in de foto. Shift+klik voegt een andere kleur toe
develop-areas-tolerance = Tolerantie
# { $note } is a stable select key of the canvas note.
develop-canvas-note = { $note ->
    [camera-jpeg] JPEG van de camera
    [before] Voor
    [guides] Teken lijnen langs randen die verticaal of horizontaal moeten zijn
    [repair] Klik op een vlek of een rood oog of schilder eroverheen
    [brush-dodge] Schilder om het lichter te maken. Alt neemt het terug
    [brush-burn] Schilder om het donkerder te maken. Alt neemt het terug
    [brush] Schilderen. Alt wist
    [linear] Sleep van het volledige effect naar waar het eindigt
    [radial] Sleep van het midden naar de rand
    [luminance] Klik op de helderheid om te selecteren
    [range-color] Klik op de kleur om te selecteren. Shift+klik voegt een andere kleur toe
    [hue] Klik op een kleur of kies die in het kleurwiel
    [subject] Sleep een kader om het hele onderwerp
    [mixer-color] Klik op de kleur om te wijzigen
    [grey] Klik op iets dat grijs zou moeten zijn
   *[color-chart] Verplaats de hoeken naar die van de 24 kleurvlakken
}

# The people tool and the retouch menu. The part and retouch names that are
# stored as layer names stay raw through parts_name and Retouch::name; these
# selects are the display mapping with stable keys.
# { $part } is a stable select key of a person part.
develop-person-part-name = { $part ->
    [person] Hele persoon
    [head] Hoofd
    [hair] Haar
    [clothes] Kleding
    [face-skin] Gezichtshuid
    [body-skin] Lichaamshuid
    [eyes] Ogen
    [irises] Irissen
    [eyebrows] Wenkbrauwen
    [lips] Lippen
   *[teeth] Tanden
}
# { $part } is a stable select key of a person part.
develop-person-part-hint = { $part ->
    [person] Met kleding en wat ze vasthouden
    [head] Haar, gezicht, hoeden en brillen, zonder de nek
    [hair] Ook baarden, als ze lang zijn
    [clothes] Alles wat ze dragen
    [face-skin] Zonder ogen, wenkbrauwen en mond, bijvoorbeeld om het glad te maken
    [body-skin] Nek, armen, handen en benen
    [eyes] Alles tussen de oogleden van beide ogen
    [irises] Het gekleurde deel van beide ogen, met de pupillen
    [eyebrows] Beide wenkbrauwen
    [lips] Zonder de binnenkant van de mond
   *[teeth] De binnenkant van een open mond
}
# Also the "People" menu button of the layers panel.
develop-people-name = Personen
develop-people-retouch-label = Retoucheren
develop-people-remove-blemishes = Onzuiverheden verwijderen
develop-people-remove-blemishes-hint = Repareer puistjes en kleine vlekjes op gezichten. Daarna kunt u elke reparatie wijzigen
develop-people-remove-red-eyes = Rode ogen verwijderen
develop-people-remove-red-eyes-hint = Maak pupillen donker die rood zijn door een flits
# { $retouch } is a stable select key. The English branches are
# byte-identical to Retouch::name, which stays the stored layer name.
develop-retouch-name = { $retouch ->
    [smooth-skin] Gladde huid
    [brighten-eyes] Ogen ophelderen
   *[whiten-teeth] Tanden witter maken
}
# { $retouch } is a stable select key, shared with develop-retouch-name. The
# smooth-skin text came from a Rust line-continuation literal; the whitespace
# is byte-identical.
develop-retouch-hint = { $retouch ->
    [smooth-skin] Voeg een laag toe die de huid egaler maakt en de poriën behoudt. Wijzig het op het tabblad Detail
    [brighten-eyes] Voeg een laag toe die alle ogen helderder en duidelijker maakt
   *[whiten-teeth] Voeg een laag toe die tanden helderder en minder geel maakt
}
develop-people-choose = Personen kiezen…
develop-people-choose-hint = Zoek de personen in deze foto opnieuw om alleen enkele ervan te selecteren
develop-people-everyone = Iedereen
develop-people-everyone-hint = Selecteer deze delen van alle personen
develop-people-person-hint = Selecteer alleen deze persoon. Klik op anderen om ze toe te voegen
# { $number } is the numeric 1-based index of the portrait.
develop-people-person-number = Persoon { $number }

# The node view. The window title is display-only; the window keeps the
# stable identity salt "Nodes" in node_view.rs.
develop-nodes-title = Knooppunten
develop-nodes-photo = Foto
develop-nodes-look = Look
develop-nodes-result = Resultaat
develop-nodes-mask = Masker
develop-nodes-drag-layer-hint = Sleep het naar een andere laag om de volgorde te wijzigen
develop-nodes-drag-mask-hint = Sleep het naar een andere laag om het daar te gebruiken. Als die een masker heeft, worden ze uitgewisseld
# The node summary wrappers take each part as a complete message or raw value
# in a named argument, so translations reorder the parts instead of
# assembling fragments; a single part needs no wrapper.
develop-nodes-summary-two = { $first } · { $second }
develop-nodes-summary-three = { $first } · { $second } · { $third }
# { $count } is the numeric number of layers in the group.
develop-nodes-layer-count = { $count ->
    [one] { $count } laag
   *[other] { $count } lagen
}
develop-nodes-mask-empty = Leeg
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
    [add] Toevoegen
    [subtract] Aftrekken
   *[intersect] Doorsnijden
}
# { $shape } is a stable select key of a mask shape or area tool; { $parts }
# is the display name of the people parts, formatted as a complete message
# and used only by the people branch. The English branches are byte-identical
# to shape_name, which stays the stored functional name.
develop-mask-shape-name = { $shape ->
    [linear-gradient] Lineair verloop
    [radial-gradient] Radiaal verloop
    [brightness-range] Helderheidsbereik
    [color-range] Kleurbereik
    [color-wheel] Kleurwiel
    [brush] Penseel
    [subject] Onderwerp
    [people] { $parts }
    [sky] Lucht
    [ai-subject] AI-onderwerp
   *[ai-sky] AI-lucht
}

# Statuses of the layers, areas, people, and nodes. Counts are numeric
# arguments with plurals or stable select keys; names are raw values.
# { $count } is the numeric number of deleted layers.
develop-status-layers-deleted = { $count ->
    [one] { $count } laag
   *[other] { $count } lagen
} verwijderd
# { $count } is the numeric number of duplicated layers.
develop-status-layers-duplicated = { $count ->
    [one] { $count } laag
   *[other] { $count } lagen
} gedupliceerd
# { $count } is the numeric number of grouped layers.
develop-status-layers-grouped = { $count ->
    [one] { $count } laag
   *[other] { $count } lagen
} gegroepeerd
develop-status-group-dissolved = Groep opgeheven
# { $name } is the raw name of the added layer.
develop-status-layer-added = Laag toegevoegd: { $name }
develop-status-looking-for-subject = Naar het onderwerp zoeken…
develop-status-subject-selected = Onderwerp geselecteerd. Verbeter het met meer kaders of het penseel
develop-status-looking-for-sky = Naar de lucht zoeken…
develop-status-sky-selected = Lucht geselecteerd. Verbeter het met het penseel
# Also the label while the people mask searches in the people tool.
develop-status-looking-for-people = Naar personen zoeken…
# { $found-kind } is a stable select key ("none"/"one"/"many"); { $count } is
# the numeric number of faces and is used only by the many branch.
develop-status-faces-found = { $found-kind ->
    [none] Geen gezichten gevonden
    [one] Eén gezicht gevonden
   *[many] { $count } gezichten gevonden
}
develop-status-no-face-found = Er is geen gezicht gevonden. Controleer of de juiste dingen zijn geselecteerd
# { $name } is the raw stored name of the selected parts.
develop-status-parts-selected = Geselecteerd: { $name }. Kies meer delen rechts
# { $moved-kind } is a stable select key ("exchanged"/"moved").
develop-status-mask-moved = { $moved-kind ->
    [exchanged] De maskers van beide lagen uitgewisseld
   *[moved] Het masker naar de andere laag verplaatst
}

# Errors of the layers, areas, people, and nodes. Structured service and task
# errors map at the app boundary; unmapped diagnostics stay raw technical
# details after the colon, byte-identical to the old contexts.
develop-error-layers-delete = Lagen verwijderen is mislukt: { $technical-details }
develop-error-layers-duplicate = Lagen dupliceren is mislukt: { $technical-details }
develop-error-layers-toggle = Lagen schakelen is mislukt: { $technical-details }
develop-error-layers-group = Lagen groeperen is mislukt: { $technical-details }
develop-error-layers-ungroup = Groepering opheffen is mislukt: { $technical-details }
# Shared by the layers panel and the node view.
develop-error-layer-toggle = Laag schakelen is mislukt: { $technical-details }
# Shared by the layers panel and the node view.
develop-error-layer-move = Laag verplaatsen is mislukt: { $technical-details }
develop-error-layer-color-tag = Kleurtag instellen is mislukt: { $technical-details }
develop-error-layer-thumbnail = Laagminiatuur renderen is mislukt: { $technical-details }
develop-error-layer-rename = Laag hernoemen is mislukt: { $technical-details }
develop-error-layer-opacity = Dekking instellen is mislukt: { $technical-details }
develop-error-layer-blend-mode = Mengmodus instellen is mislukt: { $technical-details }
develop-error-layer-adjustments = Aanpassingen wijzigen is mislukt: { $technical-details }
develop-error-mask-combine = Combineermodus instellen is mislukt: { $technical-details }
develop-error-mask-remove = Masker verwijderen is mislukt: { $technical-details }
develop-error-mask-feather = Vervaging instellen is mislukt: { $technical-details }
develop-error-mask-edge-smoothness = Randgladheid instellen is mislukt: { $technical-details }
develop-error-mask-density = Dichtheid instellen is mislukt: { $technical-details }
develop-error-mask-invert = Masker omkeren is mislukt: { $technical-details }
# Shared by the layers panel, the area tools, and the people tool.
develop-error-mask-change = Masker wijzigen is mislukt: { $technical-details }
develop-error-mask-clear-strokes = Streken wissen is mislukt: { $technical-details }
develop-error-mask-add = Masker toevoegen is mislukt: { $technical-details }
develop-error-layer-add = Laag toevoegen is mislukt: { $technical-details }
develop-error-range-color-pick = Een bereikkleur kiezen is mislukt: { $technical-details }
# Shared by the area tools and the people tool.
develop-error-nothing-selected = Niets geselecteerd: { $technical-details }
develop-error-nothing-changed = Niets gewijzigd: { $technical-details }
develop-error-mask-move = Het masker verplaatsen is mislukt: { $technical-details }

# The crop tool. Fixed ratio names are raw numeric readouts in Rust
# ("{long} : {short}"), so only the worded ones are catalog messages.
develop-crop-ratio-label = Verhouding
develop-crop-ratio-free = Vrij
develop-crop-ratio-original = Origineel
develop-crop-swap = Wisselen
develop-crop-swap-hint = Wissel breedte en hoogte
develop-crop-straighten = Rechtzetten
develop-crop-perspective-vertical = Verticaal
develop-crop-perspective-horizontal = Horizontaal
# The turn buttons keep their icons in the catalog message, so Rust does not
# assemble the icon and the word from fragments.
develop-crop-turn-left = ⟲ Links
develop-crop-turn-left-hint = Draai 90° tegen de klok in
develop-crop-turn-right = ⟳ Rechts
develop-crop-turn-right-hint = Draai 90° met de klok mee
develop-crop-flip = Spiegelen
develop-crop-flip-hint = Wissel links en rechts
develop-crop-reset = Opnieuw instellen
develop-crop-reset-hint = Toon de hele foto zoals hij is genomen
# Shared by the crop and the repair tool.
develop-done = Gereed
develop-crop-done-hint = Sluit het bijsnijdgereedschap (Enter)
develop-crop-straighten-by-lines = Rechtzetten met lijnen
# { $upright } is a stable select key ("level"/"vertical"/"full"). The hints
# are complete messages: the previous ", by lines that are found in it" suffix
# is part of each branch, not assembled in Rust.
develop-crop-upright-name = { $upright ->
    [level] Waterpas
    [vertical] Verticaal
   *[full] Volledig
}
develop-crop-upright-hint = { $upright ->
    [level] Draai de foto alleen, met lijnen die erin worden gevonden
    [vertical] Maak muren en andere verticale lijnen evenwijdig, met lijnen die erin worden gevonden
   *[full] Maak verticale en horizontale lijnen evenwijdig, met lijnen die erin worden gevonden
}
develop-crop-draw-lines = Lijnen tekenen
# The previous Rust line-continuation literal is byte-identical here.
develop-crop-draw-lines-hint = Teken langs randen die verticaal of horizontaal moeten zijn. Eén lijn draait de foto. Twee van dezelfde soort corrigeren ook het perspectief
develop-crop-remove-lines = Lijnen verwijderen
develop-crop-remove-lines-hint = De foto blijft zoals hij is
develop-status-crop-line-too-strong = Deze lijn zou een te sterke correctie nodig hebben
develop-status-looking-for-lines = Naar lijnen zoeken…
develop-status-photo-straightened = Foto rechtgezet

# The repair tool.
develop-error-repairs-place = Reparaties plaatsen is mislukt: { $technical-details }
develop-error-repair-move = Reparatie verplaatsen is mislukt: { $technical-details }
develop-error-repair-source-move = Bron verplaatsen is mislukt: { $technical-details }
develop-error-nothing-repaired = Niets gerepareerd: { $technical-details }
develop-error-repair-delete = Reparatie verwijderen is mislukt: { $technical-details }
develop-status-repair-deleted = Reparatie verwijderd
develop-error-repair-change = Reparatie wijzigen is mislukt: { $technical-details }
# { $number } is the raw 1-based index of the selected repair, { $count } the
# raw total number of repairs.
develop-repair-selected = Reparatie { $number } van { $count }
develop-repair-new = Nieuwe reparaties
# { $kind } is a stable select key ("heal"/"clone"/"red-eye").
develop-repair-kind-name = { $kind ->
    [heal] Herstellen
    [clone] Klonen
   *[red-eye] Rood oog
}
develop-repair-kind-hint = { $kind ->
    [heal] Gebruik de structuur van een ander deel, met de kleur en helderheid rond de vlek
    [clone] Kopieer een ander deel zoals het is
   *[red-eye] Maak een rode pupil donker. Al het andere in de cirkel blijft
}
develop-repair-size = Grootte
develop-repair-softness = Zachtheid
develop-repair-other-source = Andere bron
develop-repair-other-source-hint = Gebruik een ander deel van de foto. U kunt ook de witte cirkel slepen
# Combined with its shortcut by shortcut-hint, like the toolbar hints.
develop-repair-delete-hint = Verwijder deze reparatie
develop-repair-delete-all = Alles verwijderen
develop-error-repairs-delete = Reparaties verwijderen is mislukt: { $technical-details }
# { $count } is the raw number of deleted repairs. The previous English used
# the plural for every count, also for one; that output stays byte-identical.
develop-status-repairs-deleted = { $count } reparaties verwijderd
develop-repair-note = Reparaties wijzigen de foto onder alle lagen en aanpassingen.

# The repair search.
develop-repair-search-dust = Stof
develop-repair-search-sensitivity = Gevoeligheid
develop-repair-search-dust-hint = Repareer kleine donkere vlekjes op gladde gebieden, bijvoorbeeld in de lucht
develop-repair-search-find-dust = Stof zoeken
develop-repair-search-skin = Huid
# The previous Rust line-continuation literal is byte-identical here.
develop-repair-search-blemishes-hint = Repareer puistjes en kleine vlekjes op gezichten. Donkere moedervlekken blijven. Klik op een cirkel om een reparatie te wijzigen of te verwijderen
develop-repair-search-find-blemishes = Onzuiverheden zoeken
develop-repair-search-eyes = Ogen
develop-repair-search-red-eyes-hint = Maak pupillen donker die rood zijn door een flits. Kies bovenin Rood oog en klik erop om er één met de hand te corrigeren
develop-repair-search-find-red-eyes = Rode ogen zoeken
develop-repair-search-all = Alle reparaties
develop-repair-search-copy = Kopiëren
develop-repair-search-copy-hint = Voor andere foto's met hetzelfde stof. Selecteer ze in de Bibliotheek en rechtsklik op een ervan om in meerdere foto's te plakken
develop-repair-search-paste = Plakken
develop-repair-search-paste-hint = Repareer dezelfde plaatsen van de camerasensor in deze foto
develop-status-looking-for-dust = Naar stof zoeken…
develop-status-looking-for-blemishes = Naar onzuiverheden zoeken…
develop-status-looking-for-red-eyes = Naar rode ogen zoeken…
develop-status-pasting-repairs = Reparaties plakken…
develop-status-no-repairs-to-copy = Niets om te kopiëren. Rode ogen zitten op een andere plaats in andere foto's
# { $count } is the raw number of copied repairs.
develop-status-repairs-copied = { $count ->
    [one] { $count } reparatie gekopieerd
   *[other] { $count } reparaties gekopieerd
}
develop-error-repairs-find = Reparaties zoeken is mislukt: { $technical-details }
# The search results are complete messages with raw numeric arguments, so a
# cached status renders again in another catalog. { $outside } is the raw
# number of found repairs without a source; the previous English used no noun
# for it, and that stays byte-identical.
develop-status-no-red-eyes-found = Geen rode ogen gevonden
develop-status-no-red-eyes-found-with-outside = Geen rode ogen gevonden. { $outside } pasten niet in deze foto
develop-status-nothing-new-to-repair = Niets nieuws om te repareren
develop-status-nothing-new-to-repair-with-outside = Niets nieuws om te repareren. { $outside } pasten niet in deze foto
develop-status-repairs-added = { $count ->
    [one] { $count } reparatie toegevoegd
   *[other] { $count } reparaties toegevoegd
}
develop-status-repairs-added-with-outside = { $count ->
    [one] { $count } reparatie toegevoegd. { $outside } pasten niet in deze foto
   *[other] { $count } reparaties toegevoegd. { $outside } pasten niet in deze foto
}
# { $count } is the raw number of photos to repair.
develop-status-repairing-photos = { $count ->
    [one] { $count } foto repareren…
   *[other] { $count } foto's repareren…
}
# Shared by pasting into the open photo and into library photos.
develop-error-repairs-paste = Reparaties plakken is mislukt: { $technical-details }
# The copy report for library photos. { $changed } is the raw number of
# changed photos, { $outside } of repairs without a source, { $failed } of
# failed photos. Each combination is a complete message; the previous English
# assembled them from fragments.
develop-status-repairs-pasted = { $changed ->
    [one] { $changed } foto gerepareerd
   *[other] { $changed } foto's gerepareerd
}
develop-status-repairs-pasted-with-outside = { $changed ->
    [one] { $changed } foto gerepareerd
   *[other] { $changed } foto's gerepareerd
}. { $outside ->
    [one] { $outside } reparatie paste niet
   *[other] { $outside } reparaties pasten niet
}
develop-status-repairs-pasted-with-failed = { $changed ->
    [one] { $changed } foto gerepareerd
   *[other] { $changed } foto's gerepareerd
}. { $failed ->
    [one] { $failed } foto
   *[other] { $failed } foto's
} mislukt
develop-status-repairs-pasted-with-outside-and-failed = { $changed ->
    [one] { $changed } foto gerepareerd
   *[other] { $changed } foto's gerepareerd
}. { $outside ->
    [one] { $outside } reparatie paste niet
   *[other] { $outside } reparaties pasten niet
}. { $failed ->
    [one] { $failed } foto
   *[other] { $failed } foto's
} mislukt

# The canvas and its zoom. { $kind } is a stable select key ("fit"/"scale");
# { $percent } is the raw numeric readout, formatted in Rust ("{:.0}") so it
# stays byte-identical; the catalog supplies the wording around it.
develop-canvas-zoom = { $kind ->
    [fit] Passend { $percent }%
   *[scale] { $percent }%
}
develop-canvas-zoom-in-hint = Inzoomen (scrollwiel)
develop-canvas-fit-hint = Passend in venster (dubbelklik op de foto)
develop-canvas-zoom-out-hint = Uitzoomen (scrollwiel)
# The empty canvas reuses develop-no-photo-open for its label.
develop-canvas-choose-in-library = Kies er een in de bibliotheek

# The focus mode. { $name } is the raw stored filename of the shown photo.
# The separator and wording come from the catalog, not from Rust fragments.
develop-focus-opening = { $name }  ·  Openen…
# { $zoom } is the complete zoom message, formatted as a named argument.
develop-focus-zoom = { $name }  ·  { $zoom }
develop-focus-before = Voor
develop-focus-before-hint = Toon de foto zonder bewerkingen
develop-focus-compare-hint = Onbewerkt links, bewerkt rechts
# Combined with its shortcut by shortcut-hint, like the toolbar hints.
develop-focus-show-panels = Toon de panelen opnieuw
# { $hint } is the complete shortcut hint, formatted as a named argument; the
# previous Rust concatenation appended " or Esc" to it.
develop-focus-exit = Afsluiten
develop-focus-exit-hint = { $hint } of Esc

# The focus points.
develop-focus-points-name = Focuspunten
develop-focus-points-hint = Toon waar de camera heeft scherpgesteld
develop-focus-points-unavailable = De camera heeft geen focuspunten in deze foto opgeslagen

# The camera JPEG.
develop-camera-jpeg-name = Camera-JPEG
develop-camera-jpeg-hint = Toon de JPEG die de camera heeft gemaakt, zonder uw bewerkingen
develop-camera-jpeg-opening = De JPEG openen…
develop-error-camera-jpeg-cannot-show = De JPEG kan niet worden getoond: { $technical-details }
develop-error-camera-jpeg-show = De JPEG tonen is mislukt: { $technical-details }

# The loupe. The "100%" corner label is a pure numeric readout and stays raw.
develop-loupe-hint = Sleep om een ander deel te zien of klik op de foto
develop-error-loupe-update = De 100%-weergave bijwerken is mislukt: { $technical-details }

# The filmstrip. All counts and dimensions are raw numbers.
develop-filmstrip-empty = De bibliotheek toont geen foto's
# { $position } is the raw 1-based position, { $count } the raw number of photos.
develop-filmstrip-position = { $position } van { $count }
# { $name } is the raw filename, { $variant } the raw copy number.
develop-filmstrip-variant = { $name }, kopie { $variant }
# { $cropped } is a stable select key ("cropped"/"neutral"); { $width } and
# { $height } are the raw pixel dimensions.
develop-filmstrip-size = { $cropped ->
    [cropped] { $width } × { $height }, bijgesneden
   *[neutral] { $width } × { $height }
}

# The Develop tool bar. { $tool } is a stable select key of the button name.
# Names with their own messages reuse them: People (develop-people-name),
# Before (develop-focus-before), Compare (library-compare), Undo and Redo
# (library-undo, library-redo).
develop-tool-name = { $tool ->
    [cursor] Cursor
    [repair] Reparatie
    [gray] Grijs
    [brush] Penseel
    [linear] Lineair
    [radial] Radiaal
    [brightness] Helderheid
    [color] Kleur
    [wheel] Wiel
    [subject] Onderwerp
    [dodge] Lichter/donkerder
    [sky] Lucht
   *[filmstrip] Filmstrip
}
# Plain help messages, combined with their shortcut by shortcut-hint.
develop-tool-cursor-help = Selecteer lagen en sleep maskerhandvatten
develop-tool-repair-help = Verwijder stof, onzuiverheden en dunne lijnen
develop-tool-grey-help = Klik op iets dat neutraal grijs zou moeten zijn om de witbalans in te stellen
develop-tool-dodge-help = Lichter en donkerder maken: schilder delen van de foto beetje bij beetje lichter of donkerder
develop-tool-compare-hint = Gesplitst beeld: onbewerkt links, bewerkt rechts. Sleep de scheidingslijn
develop-tool-filmstrip-hint = Toon de foto's van de bibliotheek hieronder
develop-tool-export-hint = Voeg de open foto toe aan de exportwachtrij
develop-tool-export-name = Exporteren
develop-tool-mask-name = Masker
develop-tool-people-select-label = Selecteren
# Help messages with the mask suffix. { $command } is the raw formatted COMMAND
# modifier; { $shortcut } is the raw formatted key of the action. The bound and
# unbound variants are separate complete messages, so no prelocalized fragment
# is passed into another sentence. The line break after the first line is part
# of the message, byte-identical to the previous Rust "\n".
develop-tool-brush-help = Schilder het gebied dat een laag wijzigt ({ $shortcut }).
    Voegt toe aan het masker van de geselecteerde laag. Als de achtergrond is geselecteerd, maakt het een laag ({ $command }+Z verwijdert die).
develop-tool-brush-help-no-shortcut = Schilder het gebied dat een laag wijzigt.
    Voegt toe aan het masker van de geselecteerde laag. Als de achtergrond is geselecteerd, maakt het een laag ({ $command }+Z verwijdert die).
develop-tool-linear-help = Sleep op de foto voor een verloop van de ene naar de andere kant.
    Voegt toe aan het masker van de geselecteerde laag. Als de achtergrond is geselecteerd, maakt het een laag ({ $command }+Z verwijdert die).
develop-tool-radial-help = Sleep op de foto voor een rond verloop.
    Voegt toe aan het masker van de geselecteerde laag. Als de achtergrond is geselecteerd, maakt het een laag ({ $command }+Z verwijdert die).
develop-tool-brightness-help = Klik op de foto om alles met die helderheid te selecteren.
    Voegt toe aan het masker van de geselecteerde laag. Als de achtergrond is geselecteerd, maakt het een laag ({ $command }+Z verwijdert die).
develop-tool-color-help = Klik op de foto om alles met die kleur te selecteren.
    Voegt toe aan het masker van de geselecteerde laag. Als de achtergrond is geselecteerd, maakt het een laag ({ $command }+Z verwijdert die).
develop-tool-wheel-help = Selecteer een bereik van kleuren in een kleurwiel.
    Voegt toe aan het masker van de geselecteerde laag. Als de achtergrond is geselecteerd, maakt het een laag ({ $command }+Z verwijdert die).
develop-tool-subject-help = Teken een kader rond iets om het te selecteren.
    Voegt toe aan het masker van de geselecteerde laag. Als de achtergrond is geselecteerd, maakt het een laag ({ $command }+Z verwijdert die).
develop-tool-sky-help = Selecteer de lucht, zonder de reflecties ervan.
    Voegt toe aan het masker van de geselecteerde laag. Als de achtergrond is geselecteerd, maakt het een laag ({ $command }+Z verwijdert die).
develop-tool-people-help = Retoucheer personen of selecteer hun haar, huid, ogen of andere delen.
    Selecteren voegt toe aan het masker van de geselecteerde laag. Als de achtergrond is geselecteerd, maakt het een laag ({ $command }+Z verwijdert die).
develop-tool-mask-help = Kleur het masker van de geselecteerde laag rood ({ $shortcut }).
    Lagen zonder wijzigingen tonen het altijd.
develop-tool-mask-help-no-shortcut = Kleur het masker van de geselecteerde laag rood.
    Lagen zonder wijzigingen tonen het altijd.

# Print module. Product names, printer names, paper and photo size names,
# units, and symbolic glyphs are not translated.
print-no-photos = Selecteer foto's in de Bibliotheek of open er een in Ontwikkelen om af te drukken.
print-photos-not-loaded = De geselecteerde foto's konden niet worden geladen.
print-photos-to-print = Foto's om af te drukken:
print-photo-number = Foto { $number }
print-save-as-pdf = Opslaan als PDF…
print-print = Afdrukken
print-presets-title = Voorinstellingen
print-my-presets = Mijn voorinstellingen
print-save-as-preset = Opslaan als voorinstelling…
print-save-as-preset-hint = Sla de huidige instellingen op om ze opnieuw te gebruiken
# { $name } is the raw preset name.
status-print-preset-deleted = Afdrukvoorinstelling “{ $name }” verwijderd
error-print-presets-save = Voorinstellingen opslaan is mislukt: { $technical-details }
status-print-preset-saved = Afdrukvoorinstelling “{ $name }” opgeslagen
print-preset-new-name = Nieuwe naam van “{ $name }”
print-preset-name-label = Naam van de voorinstelling
print-preset-name-taken = Een andere voorinstelling heeft deze naam
status-print-preset-renamed = Afdrukvoorinstelling hernoemd naar “{ $name }”
print-printer = Printer
print-no-printers = Geen printers gevonden. Sla in plaats daarvan op als PDF.
print-choose-printer = Kies een printer
print-printer-default = { $name } (standaard)
print-copies = Exemplaren:
print-layout = Indeling
print-template = Sjabloon
print-layout-template = { $template ->
    [single-image] Enkele afbeelding
    [contact-sheet] Contactvel
   *[picture-package] Afbeeldingspakket
}
print-rotate-to-fit = Draaien om te passen
print-alignment = Uitlijning
print-alignment-value = { $alignment ->
   *[center] Midden
    [top-left] Linksboven
}
# Widget prefixes keep their trailing space inside a string literal.
print-rows-prefix = { "Rijen: " }
print-columns-prefix = { "Kolommen: " }
print-spacing-prefix = { "Tussenruimte: " }
print-cells = Cellen:
print-cell-size = { $width }×{ $height } mm
print-add-cell = + Cel toevoegen
print-page = Pagina
print-paper = Papier
print-paper-custom = Aangepast
print-orientation = Oriëntatie
print-orientation-value = { $orientation ->
   *[portrait] Staand
    [landscape] Liggend
}
print-margins = Marges (mm):
print-margin-side = { $side ->
    [top] { "B " }
    [right] { "R " }
    [bottom] { "O " }
   *[left] { "L " }
}
print-output = Uitvoer
print-dpi-prefix = { "DPI: " }
print-sharpening = Verscherping
print-sharpening-value = { $preset ->
    [none] Geen
    [print-glossy] Afdruk glanzend
    [print-matte] Afdruk mat
   *[screen] Scherm
}
print-sharpening-amount = Hoeveelheid
print-nothing-to-preview = Niets om als voorbeeld te tonen.
print-page-of = Pagina { $current } van { $total }
print-guides = Hulplijnen
print-choose-printer-first = Kies eerst een printer.
print-printer-gone = De printer is weg. Kies een andere.
print-file-filter-pdf = PDF
print-preset-changed-label = { "* " }{ $name }
print-preset-update = Bijwerken met huidige instellingen
print-preset-rename-menu = Hernoemen…
print-preset-changed-hint = De instellingen zijn sindsdien gewijzigd. Klik om de voorinstelling opnieuw te gebruiken.
print-preset-apply-hint = Klik om deze voorinstelling toe te passen

# Export module. Format and color space names, paths, and units are not translated.
export-format-dng = DNG (kopie van origineel)
export-format-unknown = Onbekend
export-overwrite-policy = { $policy ->
   *[ask] Vragen
    [rename] Hernoemen
    [skip] Overslaan
    [overwrite] Overschrijven
}
export-status-wait-finished = Wacht tot de huidige export is afgerond of stop die
export-status-dropped = { $count ->
    [one] { $count } foto van eerder, nog zonder bestand: niet meer in de wachtrij
   *[other] { $count } foto's van eerder, nog zonder bestand: niet meer in de wachtrij
}
export-status-preset-missing = De exportvoorinstelling “{ $name }” van het project bestaat niet meer
# { $filename } is raw. { $copy-kind } is zero or nonzero and gates the raw
# { $copy } variant number. { $project-kind } is same or different.
export-status-queued = { $filename }{ $copy-kind ->
    [zero] { "" }
   *[nonzero] , kopie { $copy }
} toegevoegd aan de exportwachtrij: { $count ->
    [one] { $count } foto
   *[other] { $count } foto's
}{ $project-kind ->
    [same] { "" }
    [folder] . Het project van de eerste foto bepaalt de map en het watermerk
   *[different] . Het project van de eerste foto bepaalt het watermerk
}
export-status-queued-already = { $filename }{ $copy-kind ->
    [zero] { "" }
   *[nonzero] , kopie { $copy }
} staat al in de exportwachtrij
export-status-left-over = { $count ->
    [one] { $count } foto over van de laatste export. Maak de wachtrij leeg om andere te exporteren
   *[other] { $count } foto's over van de laatste export. Maak de wachtrij leeg om andere te exporteren
}
export-queue-header = { $count ->
    [one] { $count } foto in de wachtrij
   *[other] { $count } foto's in de wachtrij
}
export-queue-clear = Leegmaken
export-queue-empty = Geen foto's in de wachtrij. Kies Exporteren in Ontwikkelen of de Bibliotheek.
export-queue-remove-hint = Uit de wachtrij verwijderen. De foto blijft in de bibliotheek
export-queue-photo-label-copy = { $filename }, kopie { $number }
export-action-publish = Publiceren…
export-action-export-and-publish = Exporteren en publiceren…
export-action-publish-hint = Vraagt eerst om de galerij en wat bezoekers mogen doen
export-action-not-ready-hint = Zet foto's in de wachtrij en kies eerst waar u ze opslaat
export-action-export = Exporteren
export-action-export-hint = Exporteer de foto's in de wachtrij
export-camera-jpeg = Camera-JPEG van RAW+JPEG-paren
export-camera-jpeg-publish-hint = Publiceert de JPEG die de camera heeft gemaakt, zonder uw bewerkingen
export-camera-jpeg-hint = Exporteert de JPEG die de camera heeft gemaakt, zonder uw bewerkingen maar met alle instellingen hieronder. Andere foto's worden als gebruikelijk geëxporteerd.
export-camera-jpeg-disabled-hint = Kopieën van het origineel zijn altijd het RAW-bestand
export-watermark = Watermerk
export-file = Bestand
export-format = Formaat
export-quality = Kwaliteit
export-lossless = Verliesvrij
export-lossless-hint = Behoudt elke pixel zoals hij is. De bestanden zijn veel groter
export-bit-depth = Bitdiepte
export-bit-depth-value = { $depth ->
    [bits-8] 8 bits
   *[bits-16] 16 bits
}
export-hdr-color-space-hint = Kleurruimte: Rec. 2020, 10 bits
export-hdr-jpeg-hint = Het bestand bevat ook de gebruikelijke foto, zodat hij overal goed uitziet. Apps en schermen met HDR tonen de helderdere hooglichten (Ultra HDR, ISO 21496-1).
export-hdr-avif-hint = Het bestand bevat alleen de helderdere foto (HDR10). Apps zonder HDR kunnen hem te donker of te fel tonen. JPEG-bestanden zien overal goed uit.
export-hdr = HDR: hooglichten helderder dan wit
export-hdr-disabled-hint = Kies eerst een kleurruimte in plaats van uw eigen profiel
export-color-space = Kleurruimte
export-profile = Profiel…
export-profile-hint = Gebruik een ICC-bestand voor RGB of CMYK, bijvoorbeeld dat van uw drukkerij.
export-intent = Intentie
export-intent-hint = Wat er gebeurt met kleuren die niet kunnen worden afgedrukt. Perceptueel comprimeert alle kleuren om ruimte voor ze te maken en relatief colorimetrisch snijdt ze alleen af. Profielen zonder tabellen doen altijd het laatste.
export-status-cmyk-profile = Dit profiel is voor CMYK. Het werkt met JPEG- en TIFF-bestanden
error-export-profile = Het profiel kan niet worden gebruikt: { $technical-details }
export-size = Grootte
export-resize = Formaat wijzigen
export-enlarge-hint = Foto's die kleiner zijn dan de gekozen grootte krijgen nieuwe details van een netwerk op deze computer, tot vier keer de breedte. Duurt seconden per foto met een videokaart en minuten zonder
export-enlarge-no-size = Kies een grootte om foto's te vergroten
export-sharpen-for = Verscherpen voor
export-sharpen-preset = { $preset ->
    [off] Uit
    [screen] Scherm
    [print-glossy] Afdruk glanzend
   *[print-matte] Afdruk mat
}
export-amount = Hoeveelheid
export-metadata = Metagegevens
export-metadata-copy-hint = Een kopie van het origineel behoudt al zijn metagegevens, inclusief aangepaste velden en locatie. Keuzes voor exportmetagegevens worden niet toegepast.
error-export-metadata-fields = Aangepaste metagegevensvelden opvragen is mislukt: { $technical-details }
export-metadata-include = Opnemen
export-metadata-choice = { $choice ->
   *[all] Alles
    [none] Geen
    [custom] Aangepast
}
export-metadata-camera = Camera, belichting en datum
export-metadata-location = Locatie (GPS)
export-metadata-description = Titel en onderschrift
export-metadata-comments = Reacties
export-metadata-copyright = Auteursrecht en maker
export-metadata-keywords = Trefwoorden
export-metadata-rating = Beoordeling en kleurlabel
export-metadata-edits = Bewerkingen van Lumenark
export-metadata-edits-hint = Anderen zouden kunnen zien hoe u de foto heeft bewerkt
export-metadata-custom-fields = Aangepaste metagegevensvelden
export-metadata-no-custom-fields = Er zijn nog geen aangepaste velden. U kunt ze toevoegen in Instellingen, op de pagina Metagegevens.
export-metadata-select-all = Alles selecteren
export-metadata-select-none = Niets selecteren
export-watermark-copy-hint = Een kopie van het origineel heeft geen watermerk.
export-watermark-project-hint = Het project van deze foto's heeft een eigen watermerk, dat in plaats daarvan wordt gebruikt.
export-save-to = Opslaan in
export-destination = { $destination ->
    [folder] Eén map
    [library-folders] Mappen zoals in de Bibliotheek
   *[originals] Naast de originelen
}
export-destination-library-folders-hint = Elke foto gaat naar een map zoals de virtuele ervan, in de gekozen map. Een foto in meerdere virtuele mappen wordt één keer geëxporteerd.
export-destination-originals-hint = Elke foto gaat naar de map van zijn origineel. Bestanden daar worden nooit vervangen.
export-if-file-exists = Als het bestand bestaat
export-folder = Map
export-choose-folder = Kiezen…
export-no-folder-chosen = Geen map gekozen
export-only-for-project = Alleen voor deze foto's, omdat hun project een eigen map op schijf heeft.
# { $kind } is full, long-edge, width, height, or percent. { $pixels } and
# { $percent } are raw numbers; the unused one is 0.
export-resize-label = { $kind ->
    [full] Volledige resolutie
    [long-edge] Lange kant { $pixels } px
    [width] Breedte { $pixels } px
    [height] Hoogte { $pixels } px
   *[percent] { $percent }% van de grootte
}
export-own-size-long-edge = Lange kant…
export-own-size-width = Breedte…
export-own-size-height = Hoogte…
export-own-size-percent = Percentage…
export-resize-drag-hint-enlarged = Klik om een getal in te voeren of sleep. Kleinere foto's worden met AI vergroot
export-resize-drag-hint-not-enlarged = Klik om een getal in te voeren of sleep. Kleinere foto's worden niet vergroot

# Export run: photo states, progress, summaries, and errors. Paths and stored
# failure reasons are raw data and are not translated.
export-state-waiting = Wachten
export-state-not-exported = Niet geëxporteerd
export-state-stopped-hint = De export is gestopt
export-state-exporting = Exporteren…
export-state-exported = Geëxporteerd
export-state-skipped-hint = Het bestand bestaat: { $path }
export-state-skipped = Overgeslagen
export-state-failed = Mislukt
export-status-exported-file = Geëxporteerd: { $path }
export-status-skipped-file = Niet geëxporteerd, bestand bestaat: { $path }
# { $start } is stopped or finished. Each *-kind is zero or nonzero and gates
# its raw count argument.
export-status-summary = { $start ->
    [stopped] Export gestopt
   *[finished] Export afgerond
}: { $written } geëxporteerd{ $skipped-kind ->
    [zero] { "" }
   *[nonzero] , { $skipped } overgeslagen
}{ $failed-kind ->
    [zero] { "" }
   *[nonzero] , { $failed } mislukt
}{ $remaining-kind ->
    [zero] { "" }
   *[nonzero] , { $remaining } niet geëxporteerd
}
export-progress-photos = { $done } van { $total }
export-progress-enlarging = { $done } van { $total }, vergroten { $percent }%
error-export-failed = Export mislukt: { $technical-details }
error-export-folder-missing = Export mislukt: de map { $path } is niet gevonden. Koppel de schijf ervan of kies een andere
export-status-exporting = { $count ->
    [one] { $count } foto exporteren…
   *[other] { $count } foto's exporteren…
}
export-stopping = Stoppen…
export-stop = Export stoppen
export-show = Tonen
export-continue = Doorgaan met export
export-continue-hint = Exporteer de rest met dezelfde instellingen en namen
export-left-to-export = { $count ->
    [one] { $count } foto over om te exporteren
   *[other] { $count } foto's over om te exporteren
}
error-export-queue-save = De exportwachtrij bewaren is mislukt: { $technical-details }
export-stopping-after-current = Stoppen na de huidige foto…
export-cancel-hint = Stop na de huidige foto of terwijl die wordt vergroot. Bestanden die al zijn geëxporteerd, blijven
export-retry-failed = Opnieuw proberen ({ $count } mislukt)
export-retry-remaining = Exporteer de resterende { $count }
export-retry-hint = Laat de foto's die klaar zijn weg. Gebruikt de instellingen hierboven

# Export presets. Preset names, watermark text, and folder paths are raw data.
export-preset-summary-camera-jpeg = JPEG van RAW+JPEG-paren
export-preset-summary-enlarges = Kleinere foto's worden met AI vergroot
export-preset-summary-watermark = Watermerk: { $text }
export-preset-summary-destination = { $destination ->
    [folder] Opslaan in: één map
    [library-folders] Opslaan in: mappen zoals in de Bibliotheek
   *[originals] Opslaan in: naast de originelen
}
export-preset-summary-folder = Map: { $folder }
# Service-owned built-in Export presets use stable owner-side kinds. The raw
# persisted names and descriptions are not these display messages.
export-builtin-preset-name = { $preset ->
    [original] Origineel
    [instagram] Instagram
    [web] Web
    [web-webp] Web (WebP)
    [print] Afdruk
    [print-jpeg] Afdruk (JPEG)
    [email] E-mail
   *[dng-archive] DNG (archief)
}
export-builtin-preset-description = { $preset ->
    [original] Volledige resolutie, minimale compressie
    [instagram] 1080px JPEG, geoptimaliseerd voor sociale media
    [web] 2048px JPEG voor webgalerijen
    [web-webp] 2048px WebP voor moderne browsers
    [print] TIFF van volledige resolutie, 16-bit, in Adobe RGB
    [print-jpeg] JPEG van volledige resolutie q95 in Adobe RGB
    [email] 1024px JPEG om te delen
   *[dng-archive] Kopieer het originele RAW-bestand als DNG
}
export-presets-title = Voorinstellingen
export-my-presets = Mijn voorinstellingen
export-no-presets = Nog geen. Kies de instellingen rechts en sla ze op.
export-save-as-preset = Opslaan als voorinstelling…
export-save-as-preset-hint = Sla de instellingen rechts op om ze opnieuw te gebruiken
status-export-preset-deleted = Exportvoorinstelling “{ $name }” verwijderd
error-export-presets-save = Voorinstellingen opslaan is mislukt: { $technical-details }
status-export-preset-saved = Exportvoorinstelling “{ $name }” opgeslagen
export-preset-new-name = Nieuwe naam van “{ $name }”
export-preset-name-label = Naam van de voorinstelling
export-preset-destination-hover = { $destination ->
    [folder] Eén map
    [library-folders] Mappen zoals in de Bibliotheek
   *[originals] Naast de originelen
}: { $folder }
export-preset-include-destination = Neem op waar wordt opgeslagen
export-preset-name-taken = Een andere voorinstelling heeft deze naam
status-export-preset-renamed = Exportvoorinstelling hernoemd naar “{ $name }”
error-export-preset-rename = De voorinstelling hernoemen is mislukt: { $technical-details }
export-preset-update = Bijwerken met huidige instellingen
export-preset-rename-menu = Hernoemen…
export-preset-changed-label = { "* " }{ $name }
export-preset-changed-hint = De instellingen zijn sindsdien gewijzigd. Klik om de voorinstelling opnieuw te gebruiken.

# Galleries and publishing. Gallery names, Hub addresses, links, dates, and
# watermark text are raw data and are not translated.
gallery-link-end = { $end ->
    [week] Over 7 dagen
    [month] Over 30 dagen
    [three-months] Over 90 dagen
    [year] Over een jaar
   *[date] Op een datum
}
gallery-visitors-may = Bezoekers mogen
gallery-rights = { $rights ->
   *[view] Bekijken
    [comment] Reageren
    [comment-and-rate] Reageren en beoordelen
}
gallery-rights-view-hint = Bekijk de foto's. Niemand kan ze bewerken.
gallery-rights-comment-hint = Bekijk de foto's en schrijf reacties. Niemand kan ze bewerken.
gallery-rights-comment-and-rate-hint = Bekijk de foto's, schrijf reacties en geef sterren en kleurmarkeringen. Niemand kan ze bewerken.
gallery-bring-back = Terugbrengen in Lumenark
gallery-bring-back-comments = Reacties
gallery-bring-back-comments-disabled = Bezoekers mogen niet reageren
gallery-bring-back-ratings = Sterren en kleuren
gallery-bring-back-ratings-disabled = Bezoekers mogen niet beoordelen
gallery-link-ends = De link eindigt
# The order of year, month, and day must stay.
gallery-date-hint = YYYY-MM-DD
gallery-date-invalid = Voer een dag in de toekomst in, zoals 2027-01-31
gallery-publish-heading = { $count ->
    [one] { $count } foto publiceren
   *[other] { $count } foto's publiceren
}
gallery-watermark-value = “{ $text }”
gallery-watermark-none = Geen. Bezoekers kunnen de afbeeldingen zonder watermerk downloaden
gallery-publish = Publiceren
gallery-publish-disabled-hint = Voer eerst een naam en het einde van de link in
gallery-section = Galerij
gallery-new-gallery = Nieuwe galerij
gallery-name = Naam
gallery-name-hint = Bezoekers zien het
gallery-send-with = Meesturen met de foto's
gallery-send-with-hint = Al het andere blijft op deze computer. Dit kan later niet worden gewijzigd.
gallery-metadata-title = Titel
gallery-metadata-caption = Onderschrift
gallery-metadata-capture-time = Opnametijd
gallery-metadata-camera = Camera en belichting
gallery-metadata-copyright = Maker en auteursrecht
gallery-metadata-copyright-hint = In de afbeeldingen. De galerij toont het niet
gallery-metadata-location = Locatie
gallery-metadata-location-hint = Bezoekers kunnen zien waar de foto's zijn genomen
# { $rights } is a stable key: view, comment, or comment-and-rate. { $end } is
# the raw formatted end date.
gallery-existing-terms = Bezoekers mogen: { $rights ->
    [view] Bekijken
    [comment] Reageren
   *[comment-and-rate] Reageren en beoordelen
}. De link eindigt op { $end }.
gallery-existing-location-shown = Deze galerij toont de locatie van de foto's.
gallery-existing-location-not-shown = Deze galerij toont de locatie van de foto's niet.
gallery-existing-photos-hint = Foto's die al in deze galerij staan, krijgen hun nieuwe afbeelding en behouden de reacties. Titels en andere metagegevens blijven zoals ze zijn gepubliceerd.
gallery-estimate-now = U kunt doorwerken terwijl de foto's worden verstuurd.
gallery-estimate-minutes = { $minutes ->
    [one] Dit duurt ongeveer een minuut als de Hub de gebruikelijke limiet voor verzoeken heeft. U kunt doorwerken en Lumenark afsluiten. Het gaat verder bij de volgende start.
   *[other] Dit duurt ongeveer { $minutes } minuten als de Hub de gebruikelijke limiet voor verzoeken heeft. U kunt doorwerken en Lumenark afsluiten. Het gaat verder bij de volgende start.
}
gallery-export-to = Exporteren naar
gallery-export-to-choice = { $choice ->
   *[files] Bestanden
    [gallery] Galerij
    [both] Beide
}
gallery-show-galleries = Galerijen tonen
gallery-pictures = Galerijafbeeldingen
gallery-colors-hint = Kleuren zijn sRGB. Originele bestanden worden nooit naar een galerij verstuurd.
gallery-status-watermark-location = Het watermerk staat in de module Exporteren, rechts
error-gallery-edits-save = De foto's zijn niet gepubliceerd, omdat bewerkingen niet kunnen worden opgeslagen: { $technical-details }
gallery-status-connect-hub = Verbind eerst met een Lumenark Hub
error-gallery-publish = De foto's zijn niet gepubliceerd: { $technical-details }
status-gallery-added = { $count ->
    [one] { $count } foto
   *[other] { $count } foto's
} toegevoegd aan de galerij “{ $name }”

# Gallery window. Dates and server addresses are raw data.
gallery-state-publishing = { $count ->
    [one] Publiceren, nog { $count } foto
   *[other] Publiceren, nog { $count } foto's
}
gallery-state-not-finished = Niet afgerond
gallery-state-ended = De link is beëindigd
gallery-state-link-ended-on = De link is beëindigd op { $end }
gallery-state-link-works-until = De link werkt tot { $end }
# { $photos } and { $feedback } are raw counts. { $rights } is a stable key:
# view, comment, or comment-and-rate. { $feedback-kind } is zero or nonzero.
gallery-row-summary = { $photos ->
    [one] { $photos } foto
   *[other] { $photos } foto's
} · Bezoekers mogen: { $rights ->
    [view] Bekijken
    [comment] Reageren
   *[comment-and-rate] Reageren en beoordelen
}{ $feedback-kind ->
    [zero] { "" }
   *[nonzero] { " · " }{ $feedback ->
        [one] Eén reactie of beoordeling
       *[other] { $feedback } reacties en beoordelingen
    }
}
gallery-copy-link = Link kopiëren
gallery-open = Openen
gallery-stop-publishing = Publiceren stoppen
gallery-continue = Doorgaan
gallery-change-terms = Wijzigen…
gallery-change-terms-hint = Wat bezoekers mogen doen en wanneer de link eindigt
gallery-change-terms-disabled-hint = Mogelijk zodra de link bestaat
gallery-end-link = Link beëindigen…
gallery-give-up = Opgeven…
gallery-hide-photos = Foto's verbergen
gallery-photos = Foto's
gallery-retry-failed = Opnieuw proberen ({ $count } mislukt)
gallery-retry-hint = Gebruikt de huidige bewerkingen
gallery-take-out = Eruit halen…
gallery-take-out-disabled-hint = Stop eerst met publiceren
gallery-status-ended = De galerij is beëindigd. Bezoekers kunnen hem niet meer openen
error-gallery-store-change = Een wijziging van een galerij opslaan is mislukt: { $technical-details }
gallery-window-title = Galerijen
gallery-no-galleries = Nog geen galerijen.
gallery-no-galleries-hint = Kies “Galerij” in de module Exporteren om foto's te publiceren.
gallery-on-server = Op { $server }
gallery-other-computers = Van andere computers
gallery-other-computers-hint = Hun namen, links en foto's zijn alleen daar bekend.
gallery-share-dates = Gemaakt op { $created }, eindigt op { $ends }
gallery-question-end-title = “{ $name }” beëindigen?
gallery-question-end-body = Bezoekers kunnen de galerij niet meer openen. Dit kan niet ongedaan worden gemaakt, maar u kunt de foto's opnieuw publiceren met een nieuwe link.
gallery-question-end-accept = Beëindigen
gallery-question-end-share-title = Deze link beëindigen?
gallery-question-end-share-body = Bezoekers kunnen de galerij niet meer openen. Dit kan niet ongedaan worden gemaakt.
gallery-question-end-share-accept = Link beëindigen
gallery-question-take-out-title = Deze foto uit de galerij halen?
gallery-question-take-out-body = Bezoekers zien hem niet meer. De foto blijft in uw bibliotheek.
gallery-question-take-out-accept = Eruit halen
gallery-change-title = De galerij wijzigen

# Publishing notices, progress, and errors. Gallery names and Hub reasons are
# raw data.
publishing-notice-published = “{ $name }” is gepubliceerd
publishing-notice-not-finished = “{ $name }” is niet afgerond
error-galleries-read = De galerijen lezen is mislukt: { $technical-details }
error-gallery-read = Een galerij lezen is mislukt: { $technical-details }
error-publishing-failed = Publiceren is mislukt: { $technical-details }
error-publishing-stop = Publiceren stoppen is mislukt: { $technical-details }
error-publishing-pause-backup = De galerijen van de back-up pauzeren is mislukt: { $technical-details }
publishing-stop-hint = U kunt later doorgaan, onder “Galerijen” in het menu
publishing-progress = { $done } van { $total }
publishing-continues-in = Gaat verder over { $seconds } s
publishing-publishing = Publiceren
publishing-hide-message = Dit bericht verbergen

# Shared shell controls and Settings child pages in this increment.
action-reset = Opnieuw instellen
action-export = Exporteren…
action-import = Importeren…
# { $name } is the freshly rendered section title, not a cached fragment.
section-reset-hint = Maak de wijzigingen in { $name } ongedaan
settings-name-label = Naam

# Appearance and theme settings. Theme names, paths, and file values are raw data.
theme-title = Thema
theme-save-as = Opslaan als…
theme-save-as-hint = Sla de huidige weergave onder een naam op
# { $name } is the raw built-in or user theme name.
theme-reset-hint = Ga terug naar “{ $name }”
theme-update = Bijwerken
# { $name } is the raw built-in or user theme name.
theme-update-hint = Sla de huidige weergave op in “{ $name }”
theme-rename = Hernoemen…
theme-delete-hint = De huidige weergave blijft
theme-export-hint = Sla de huidige weergave als bestand op voor een andere computer
theme-import-hint = Voeg een thema uit een bestand toe en gebruik het
theme-name-hint = Naam
theme-save-anyway = Toch opslaan
theme-name-disabled-hint = Kies een naam die geen ander thema heeft
theme-faint-warning = ⚠ Sommige tekst is te vaag om gemakkelijk te lezen. Zie de lijst hieronder.
# { $name } is the raw built-in or user theme name.
status-theme-saved = Thema “{ $name }” opgeslagen
# { $name } is the raw new theme name.
status-theme-renamed = Thema hernoemd naar “{ $name }”
# { $name } is the raw deleted theme name.
status-theme-deleted = Thema “{ $name }” verwijderd
error-themes-save = De thema's opslaan is mislukt: { $technical-details }
# { $path } is the raw export destination.
status-theme-exported = Geëxporteerd naar { $path }
error-theme-export = Het thema exporteren is mislukt: { $technical-details }
error-theme-import = Het thema importeren is mislukt: { $technical-details }
# { $name } is the raw imported theme name.
status-theme-imported = Thema “{ $name }” geïmporteerd
theme-file-filter = Thema's
theme-accent-color = Accentkleur
theme-choose-color-hint = Kies een willekeurige kleur
theme-other-color = Anders
theme-around-photo = Rond de foto
theme-around-photo-hint = Alleen grijs, want een tint zou veranderen hoe u de kleuren ziet
theme-spacing = Tussenruimte
# { $density } is a stable select key, not display text.
theme-density = { $density ->
    [comfortable] Comfortabel
   *[compact] Compact
}
theme-text-size = Tekstgrootte
# { $size } is the raw base-10 percentage, without locale-specific grouping.
theme-text-size-value = { $size } %
# { $key } is the technical platform modifier token.
theme-text-size-shortcut = Of druk op { $key } met +, − of 0
theme-legibility = Leesbaarheid
# { $ratio } is pre-rounded by the app to preserve the legacy display exactly.
theme-contrast-ratio = { $ratio } tegen 1
theme-contrast-good = Goed
theme-contrast-too-faint = ⚠ Te vaag
theme-contrast-minimum = Het contrast moet minstens 4,5 tegen 1 zijn.
# { $accent } is a stable service descriptor key, not display text.
theme-accent-name = { $accent ->
    [orange] Oranje
    [yellow] Geel
    [green] Groen
    [teal] Teal
    [blue] Blauw
    [violet] Violet
   *[pink] Roze
}
# { $gray } is a stable app descriptor key, not display text.
theme-gray-name = { $gray ->
    [black] Zwart
    [near-black] Bijna zwart
    [dark-gray] Donkergrijs
    [middle-gray] Middengrijs
    [light-gray] Lichtgrijs
   *[white] Wit
}
# { $contrast } is a stable service descriptor key, not display text.
theme-contrast-name = { $contrast ->
    [text-on-panels] Tekst op panelen
    [secondary-text-on-panels] Secundaire tekst op panelen
    [accent-on-panels] Accentkleur op panelen
   *[text-on-accent] Tekst op de accentkleur
}

# Custom metadata fields and templates. Names, namespaces, and values are raw data.
custom-fields-description = Velden voor informatie die nergens anders past, zoals een klant of een opdrachtnummer. Vul ze in naast de foto's in de Bibliotheek. Ze maken ook deel uit van XMP-sidecars en van exports met alle metagegevens.
custom-fields-library-unavailable = De bibliotheek is niet beschikbaar.
custom-field-new-name-hint = Naam van een nieuw veld
custom-field-delete-hint = Verwijder dit veld
custom-field-delete-disabled-hint = Foto's of sjablonen gebruiken dit veld of hebben het gebruikt. U kunt het alleen hernoemen.
custom-field-not-used = Niet gebruikt
# { $source } is the raw field namespace.
custom-field-not-used-from-source = Niet gebruikt, van { $source }
# { $count } is numeric and { $source } is the raw field namespace.
custom-field-used-from-source = { $count ->
    [one] { $count } foto
   *[other] { $count } foto's
}, van { $source }
# { $id } is the raw stable custom-field identifier in a diagnostic.
error-custom-field-not-found = Aangepast veld niet gevonden in catalogus: { $id }
# { $id } is the raw stable custom-field identifier in a diagnostic.
error-custom-field-in-use = Aangepast veld wordt nog gebruikt door waarden of sjablonen: { $id }
# { $id } is the raw stable custom-template identifier in a diagnostic.
error-custom-template-not-found = Sjabloon voor aangepaste metagegevens niet gevonden in catalogus: { $id }
# { $name } is the raw conflicting custom-metadata name.
error-custom-metadata-name-exists = De naam { $name } voor aangepaste metagegevens wordt hier al gebruikt
# Raw inner diagnostic from the structured invalid-metadata variant.
error-custom-metadata-invalid = Ongeldige aangepaste metagegevens: { $technical-details }
# Compatibility for an unstructured error; the complete value is raw details.
error-custom-metadata-raw = { $technical-details }
custom-templates-description = Teksten die vaak hetzelfde zijn, zoals die voor één klant. Gebruik een sjabloon naast de foto's in de Bibliotheek of wanneer u foto's importeert. Het vervangt nooit een waarde.
custom-templates-add-field-first = Voeg eerst een aangepast veld toe.
custom-template-name-hint = Klant X
custom-template-value-hint = Niet ingevuld
custom-template-save = Sjabloon opslaan
custom-template-save-disabled-hint = Voer een naam in en een tekst voor minstens één veld
custom-template-edit = Bewerken…
custom-template-edit-hint = Wijzig dit sjabloon. Foto's behouden hun waarden
custom-template-delete-hint = Verwijder dit sjabloon. Foto's behouden hun waarden
custom-template-new = Nieuw sjabloon…

# Collaboration name editing. The persisted fallback attribution stays raw.
collaboration-name-description = De weergavenaam waarmee nieuwe reacties worden ondertekend. Wijzigen verandert bestaande reacties niet. De naam is lokaal voor deze gebruiker en computer; instellingenprofielen en geëxporteerde profielbestanden bevatten hem niet. Als u een Lumenark Hub verbindt, zien anderen deze naam daar.
collaboration-name-title = Naam voor nieuwe reacties
collaboration-save-name = Naam opslaan
collaboration-reset-os-name = Terugzetten naar OS-naam
collaboration-reset-os-name-hint = Gebruik de naam van het gebruikersaccount van deze computer opnieuw
status-collaboration-name-os = De naam is weer de OS-accountnaam
status-collaboration-name-saved = De naam voor samenwerking is opgeslagen
collaboration-name-error-empty = Ongeldige reactie: een reactieauteur kan niet leeg zijn
# { $max } is the raw Unicode-scalar limit from the core validation rule.
collaboration-name-error-too-long = Ongeldige reactie: een reactieauteur kan niet meer dan { $max } tekens bevatten
collaboration-name-error-control = Ongeldige reactie: een reactieauteur bevat een niet-ondersteund stuurteken

# Shortcut settings. Action/category/context arguments are stable select keys.
# { $action } is a stable ShortcutAction key, never a translated label.
shortcut-action-name = { $action ->
    [undo] Ongedaan maken
    [redo] Opnieuw doen
    [copy-adjustments] Aanpassingen kopiëren
    [paste-adjustments] Aanpassingen plakken
    [new-layer] Nieuwe laag
    [group-layers] Lagen groeperen
    [ungroup-layers] Groepering lagen opheffen
    [duplicate-layer] Laag dupliceren
    [toggle-layer] Laag tonen of verbergen
    [brush-size-down] Penselgrootte omlaag
    [brush-size-up] Penselgrootte omhoog
    [previous-photo] Vorige foto
    [next-photo] Volgende foto
    [show-before] Voor tonen
    [toggle-compare] Voor en na vergelijken
    [toggle-filmstrip] Filmstrip
    [toggle-mask-overlay] Maskeroverlay
    [toggle-focus-points] Focuspunten
    [show-camera-jpeg] Camera-JPEG
    [toggle-focus-mode] Focusmodus
    [toggle-second-window] Tweede venster
    [tool-cursor] Cursor-gereedschap
    [tool-crop] Bijsnijdgereedschap
    [tool-brush] Penselgereedschap
    [tool-dodge-burn] Lichter en donkerder maken
    [tool-repair] Reparatiegereedschap
    [tool-grey] Neutraal grijs kiezen
    [show-grid] Raster
    [show-loupe] Loep
    [compare-photos] Twee foto's vergelijken
    [select-all] Alle foto's selecteren
    [open-photo] Foto openen
    [rating-0] Beoordeling: geen sterren
    [rating-1] Beoordeling: 1 ster
    [rating-2] Beoordeling: 2 sterren
    [rating-3] Beoordeling: 3 sterren
    [rating-4] Beoordeling: 4 sterren
    [rating-5] Beoordeling: 5 sterren
    [flag-pick] Vlag: uitlichten
    [flag-reject] Vlag: afwijzen
    [flag-none] Vlag: geen
    [label-red] Label: rood
    [label-orange] Label: oranje
    [label-yellow] Label: geel
    [label-green] Label: groen
    [label-blue] Label: blauw
    [label-purple] Label: paars
    [label-magenta] Label: magenta
    [capture] Een foto nemen met de camera
    [delete] Verwijderen (laag, reparatie of foto)
    [cancel] Annuleren of sluiten
    [import] Foto's importeren
    [export] Foto's exporteren
   *[settings] Instellingen
}
# { $category } is a stable ShortcutCategory key, never a translated label.
shortcut-category-name = { $category ->
    [general] Algemeen
    [library] Bibliotheek
    [rating-flags-labels] Beoordeling, vlaggen en labels
    [edit] Bewerken
    [tools] Gereedschappen
    [layers] Lagen
   *[view] Weergave
}
# { $context } is a stable shortcut-context key.
shortcut-context = { $context ->
    [library] in Bibliotheek
    [develop] in Ontwikkelen
   *[everywhere] { "" }
}
shortcut-search = Zoeken
shortcut-reset-all = Alles opnieuw instellen
shortcut-export-hint = Sla de sneltoetsen als bestand op voor een andere computer
shortcut-same-key-hint = Dezelfde toets kan verschillende dingen doen in de Bibliotheek en in Ontwikkelen.
shortcut-nothing-found = Niets gevonden
shortcut-press-key = Druk op een toets…
shortcut-no-key = Geen toets
shortcut-no-binding = Geen
shortcut-choose-key-hint = Klik om een andere toets te kiezen
# { $names } is rendered on demand from neutral actions by complete list messages.
shortcut-conflict-also-used = Ook gebruikt voor { $names }
# { $binding } is a technical key token; { $names } is a freshly rendered list.
shortcut-conflict-description = { $binding } wordt al gebruikt voor { $names }.
# { $names } is rendered on demand from neutral actions by complete list messages.
shortcut-conflict-take-hint = Dan is er geen toets voor { $names }
# { $action } is the freshly rendered action label.
shortcut-conflict-take = Gebruik hem voor “{ $action }”
shortcut-choose-another-key = Kies een andere toets
# One quoted action name; { $name } is freshly rendered, not cached.
shortcut-list-one = “{ $name }”
# Two quoted action names; both values are freshly rendered, not cached.
shortcut-list-two = “{ $first }” en “{ $second }”
# A complete recursive list message; { $rest } is rendered on demand, not cached.
shortcut-list-many = “{ $first }” en { $rest }
shortcut-file-filter = Sneltoetsen
# { $path } is the raw export destination.
status-shortcuts-exported = Geëxporteerd naar { $path }
error-shortcuts-export = De sneltoetsen exporteren is mislukt: { $technical-details }
status-shortcuts-imported = Sneltoetsen geïmporteerd
error-shortcuts-import = De sneltoetsen importeren is mislukt: { $technical-details }

# Screen colors on the Settings Color page. Color-space names (sRGB, Display
# P3, Adobe RGB), ICC file names, physical screen names, and screen IDs are
# raw technical values and never translated. { $kind } is a stable app-side key.
settings-screen-colors-automatic = Automatisch
settings-screen-colors-hint = De kleuren die uw scherm kan tonen
settings-screen-colors-profile-button = Profiel…
settings-screen-colors-profile-hint = Gebruik het profiel van een gekalibreerd scherm (ICC-bestand)
settings-screen-colors-each-screen = Elk scherm heeft zijn eigen keuze. Verplaats voor een ander scherm eerst het venster van Lumenark daarheen.
settings-screen-colors-note = { $kind ->
    [from-display-p3] macOS zet de kleuren voor elk van uw schermen om, dus er is niets te kiezen. Het krijgt ze in Display P3, dat meer kleuren bevat dan sRGB.
    [from-srgb-macos] macOS zet de kleuren voor elk van uw schermen om, dus er is niets te kiezen.
    [from-srgb] HDR of automatisch kleurbeheer is aan voor dit scherm, dus Windows zet de kleuren om. Uw eigen keuze wordt weer gebruikt wanneer beide uit zijn.
    [own-choice] Dit is uw eigen keuze, wat er ook in het systeem is ingesteld.
    [probably-from-srgb] Uw desktop zet de kleuren voor het scherm om en verwacht sRGB. Kies alleen iets anders als u weet dat die van u dat niet doet.
    [no-profile] Er is geen kleurenprofiel voor dit scherm in het systeem ingesteld, dus sRGB wordt gebruikt.
    [unusable] Het kleurenprofiel dat in het systeem is ingesteld, kan niet worden gebruikt, dus sRGB wordt gebruikt.
   *[system-profile] Het kleurenprofiel dat voor dit scherm in het systeem is ingesteld, wordt gebruikt.
}

# High dynamic range of a window. "HDR", "nits", "DisplayHDR 600", and version
# numbers are technical tokens. { $kind } is a stable app-side key; { $peak }
# is the raw base-10 brightness in nits; { $headroom } is pre-rounded by the
# app to preserve the legacy display exactly.
screens-hdr-button-name = HDR
screens-hdr-show-highlights = Toon hooglichten helderder dan wit
screens-hdr-problem = { $kind ->
    [no-brighter] Dit scherm toont niets helderder dan wit.
    [off-windows] Dit scherm heeft geen HDR of het is uit in de instellingen van Windows, onder Systeem > Beeldscherm.
    [needs-wayland] Op Linux is hiervoor een desktop met Wayland nodig, bijvoorbeeld GNOME 48 of KDE Plasma 6.3 en later.
    [desktop-unsupported] Uw desktop ondersteunt dit niet. Het heeft GNOME 48 of KDE Plasma 6.3 en later nodig.
    [driver-too-old] HDR is uit voor dit scherm of het stuurprogramma van de videokaart is te oud. Het heeft Mesa 25.1 en later nodig, of een recente van NVIDIA.
   *[off-system] HDR is uit in de instellingen van het systeem, onder Beeldschermen, of het scherm heeft het niet.
}
screens-hdr-peak-label = De helderste hooglichten van het scherm
screens-hdr-peak-unknown = Onbekend
screens-hdr-peak-nits = { $peak } nits
screens-hdr-peak-hint = Uw desktop vertelt dit niet. Het staat in de technische gegevens van het scherm, bijvoorbeeld 600 voor DisplayHDR 600.
screens-hdr-headroom-note = Hooglichten zijn tot { $headroom } keer zo helder als wit. Softproofs, miniaturen en bestanden voor gewone schermen hebben geen helderdere hooglichten.

# The color profile of a screen. { $technical-details } is the raw, untranslated
# diagnostic of the image or operating-system library.
error-screen-color-profile = Het kleurenprofiel van het scherm kan niet worden gebruikt: { $technical-details }

# The screen of the second window. Screen names, connectors, and pixel sizes
# are raw values; the app owns only their presentation. { $screen } is the raw
# label of a screen, { $name } and { $connector } its raw name and connector,
# and { $width }/{ $height } raw pixel counts without locale grouping.
screens-second-screen-desktop = Waar de desktop het plaatst
screens-second-screen-missing = { $screen }, niet verbonden
screens-second-screen-label = { $name } ({ $connector })
screens-second-screen-size = { $screen }, { $width } × { $height }
screens-second-screen-hint = Het venster vult dit scherm wanneer het opent
status-second-screen-disconnected = Het scherm van het tweede venster is losgekoppeld

# The second window. The button label reuses library-second-window and the
# empty canvas reuses develop-no-photo-open. The product name in the titles is
# not translated; { $filename } is the raw file name of the open photo, and
# { $technical-details } a raw, untranslated diagnostic. The dash in the titles
# is an en dash with a space on each side, as before.
screens-second-window-button-hint = Toon de foto in een venster voor een ander scherm
screens-second-window-title-photo = { $filename } – Lumenark
screens-second-window-title-no-photo = Tweede venster – Lumenark
error-second-window-update = Het tweede venster bijwerken is mislukt: { $technical-details }
screens-second-window-full-screen-hint = Zonder kader
screens-second-window-full-screen = Volledig scherm
screens-second-window-leave-full-screen = Volledig scherm verlaten

# Pen pressure and the Settings Pen page. { $use } is a stable PressureUse
# key; the services crate keeps only its neutral English name, and the app
# maps the key to this message at its boundary. Device and tablet names stay
# raw.
pen-pressure-use = { $use ->
    [nothing] Niets
    [size] Grootte
    [strength] Sterkte
   *[both] Grootte en sterkte
}
pen-pressure-use-hint = Wat harder drukken met de pen wijzigt. Afgeronde strepen blijven zoals ze zijn.
pen-settings-brush-title = Penseel
pen-settings-pressure-changes = Druk wijzigt
pen-settings-feel = Gevoel
pen-settings-feel-soft = Zacht
pen-settings-feel-firm = Stevig
pen-settings-feel-hint = Hoe hard u moet drukken. Dubbelklik voor het midden.
pen-settings-smallest-size = Kleinste grootte
pen-settings-smallest-size-hint = Grootte van het penseel bij zeer lichte druk
pen-settings-smallest-size-disabled = Druk wijzigt de grootte niet
pen-settings-smallest-strength = Kleinste sterkte
pen-settings-smallest-strength-hint = Sterkte van het penseel bij zeer lichte druk
pen-settings-smallest-strength-disabled = Druk wijzigt de sterkte niet
pen-settings-smooth-strokes = Gladde strepen
pen-settings-smooth-strokes-hint = Maakt een trillende hand glad. De lijn volgt de pen later.
pen-settings-try-title = Probeer de pen
pen-settings-second-window-title = Tweede venster
pen-settings-touch-title = Aanraking
pen-settings-fingers-move = Vingers verplaatsen en zoomen de foto
pen-settings-fingers-move-hint = Anders schilderen ze. De handpalm wordt genegeerd terwijl een pen wordt gebruikt.
pen-settings-found-tablets-title = Gevonden tablets
pen-settings-tablet-keys-title = Toetsen en draaischijf van de tablet

# The tablets and the current pen state. { $platform } is a stable key:
# windows, macos, or other. Device names are raw. { $capabilities } is a
# stable key of the reported capability set, in the fixed order pressure,
# tilt, eraser. { $button } is a stable PenButton key. The held-button
# messages are complete, so Rust never joins translated fragments; there are
# at most three buttons.
pen-no-tablets-help = { $platform ->
    [windows] Geen tablets gevonden. Pennen werken als een muis op Windows; druk heeft “Windows Ink” in het tabletstuurprogramma nodig.
    [macos] Geen tablets gevonden. Op macOS kan Lumenark pennen nog niet lezen; ze werken als een muis.
   *[other] Geen tablets gevonden. Op Wayland moet de desktop het tabletprotocol ondersteunen. Op X11 werken pennen als een muis. Als de desktop geen tablet in zijn instellingen toont, kan het stuurprogramma de pen als een muis presenteren.
}
pen-device-capabilities = { $capabilities ->
    [none] geen mogelijkheden gemeld
    [pressure] druk
    [tilt] kanteling
    [eraser] gum
    [pressure-tilt] druk, kanteling
    [pressure-eraser] druk, gum
    [tilt-eraser] kanteling, gum
   *[pressure-tilt-eraser] druk, kanteling, gum
}
pen-now-label = Pen nu:
pen-now-away = weg
pen-now-tip = punt
pen-now-eraser = gum
pen-button-name = { $button ->
    [tip] Punt
    [lower] Onderste knop
   *[upper] Bovenste knop
}
pen-now-buttons-one = ({ $first })
pen-now-buttons-two = ({ $first }, { $second })
pen-now-buttons-three = ({ $first }, { $second }, { $third })

# The field to try the pen. { $percent } is pre-formatted in Rust to preserve
# the legacy display exactly, without locale grouping. { $platform } is a
# stable key: windows, macos, or other.
pen-trial-draw-here = Teken hier. Er verandert geen foto.
pen-trial-clear = Wissen
pen-trial-pressure = Druk { $percent } %
pen-trial-no-pressure = Geen druk gevonden
pen-no-pressure-help = { $platform ->
    [windows] Dit was een muis of een pen zonder druk. Zet voor een pen “Windows Ink” aan in de instellingen van het tabletstuurprogramma.
    [macos] Op macOS kan Lumenark de druk van pennen nog niet lezen.
   *[other] Dit was een muis of een pen zonder druk. Lumenark leest de druk op Wayland, nog niet op X11. Als de desktop geen tablet in zijn instellingen toont, kan het stuurprogramma de pen als een muis presenteren.
}

# The tablet toolbar of the second window. { $tools } is a stable TabletTools
# key. The repair, undo, redo, and full-screen hints reuse
# develop-tool-repair-help, library-undo, library-redo, and
# screens-second-window-full-screen (same concept and exact English).
pen-tablet-tools = { $tools ->
    [with-pen] Wanneer daar een pen wordt gebruikt
    [always] Altijd
   *[never] Nooit
}
pen-tablet-move-photo-hint = Verplaats de foto
pen-tablet-brush-hint = Schilder het masker van de laag
pen-tablet-erase-hint = Wis uit het masker
pen-tablet-slider-size = Grootte
pen-tablet-slider-strength = Sterkte
pen-tablet-mask-hint = Kleur het masker van de geselecteerde laag rood

# The second-window settings on the Pen page. Screen names stay raw.
pen-second-window-description = Toont dezelfde foto, voor een tablet met een scherm of een ander scherm. De desktop moet het hoofdscherm uitbreiden, niet spiegelen.
pen-second-window-screen = Scherm
pen-second-window-tools = Gereedschappen
pen-second-window-tools-hint = Penseel, gum en reparatie in het tweede venster
pen-second-window-side-label = Kant van de gereedschappen
pen-second-window-side-left = Links
pen-second-window-side-right = Rechts
pen-second-window-open-with-app = Open het met de app als het scherm is verbonden
pen-second-window-open-with-app-disabled = Kies eerst een scherm
pen-second-window-show-pen = Toon de pen ook in het hoofdvenster
pen-second-window-main-follows = Het hoofdvenster toont hetzelfde deel van de foto
pen-second-window-main-follows-hint = Zoomen en verplaatsen in het tweede venster doet hetzelfde in het hoofdvenster
pen-second-window-close = Sluit het tweede venster
pen-second-window-open = Open het tweede venster

# The keys and dials of a tablet. Tablet names are raw and stay the
# serialization keys; only their display labels are app-owned. { $use } is a
# stable DialUse key. { $platform } is a stable key: linux or other. { $kind }
# is a stable DialKind key: dial, ring, or strip. { $number } is pre-formatted
# in Rust to preserve the legacy display exactly.
pen-dial-use = { $use ->
    [nothing] Niets
    [brush-size] Penselgrootte
    [brush-strength] Penselsterkte
    [zoom] Zoomen
    [photos] Volgende en vorige foto
   *[history] Opnieuw doen en ongedaan maken
}
pen-no-keys-help = { $platform ->
    [linux] De desktop meldt geen toetsen of draaischijf. Dat doet hij op Wayland voor tablets die hij kent, zolang ze geen ander gebruik in zijn instellingen hebben. Als een stuurprogramma sneltoetsen voor ze stuurt, kies deze dan in het stuurprogramma en zoek ze hier op of wijzig ze hier:
   *[other] Op dit systeem stuurt het stuurprogramma van de tablet sneltoetsen voor zijn toetsen en draaischijf. Kies deze in het stuurprogramma en zoek ze hier op of wijzig ze hier:
}
pen-tablet-keys-shortcuts-button = Sneltoetsen…
pen-tablet-keys-hint = Druk op een toets of draai aan de draaischijf om die hier te vinden. Ondertussen doen ze niets anders.
pen-tablet-fallback-name = Tablet
pen-dial-kind-name = { $kind ->
    [dial] Draaischijf
    [ring] Ring
   *[strip] Strip
}
pen-dial-kind-name-numbered = { $kind ->
    [dial] Draaischijf { $number }
    [ring] Ring { $number }
   *[strip] Strip { $number }
}
pen-key-name = Toets { $number }
pen-key-action-nothing = Niets

# AI capabilities and provider settings. Display keys are stable app-side
# values and are deliberately different from routing/serde keys. Product names,
# endpoints, model names, and provider origins remain raw values.
ai-capability-name = { $capability ->
    [denoise] Ruisverwijdering
    [sharpen] Verscherpen
    [super-resolution] Superresolutie
    [subject-masking] Onderwerpmaskering
    [sky-masking] Luchtmaskering
    [background-masking] Achtergrondmaskering
    [auto-tagging] Automatisch taggen
    [culling-assist] Selectie-assistentie
    [content-aware-remove] Inhoudsbewust verwijderen
    [natural-language-edit] Bewerken in natuurlijke taal
   *[other] { $capability }
}
ai-feature-suggest-keywords = Trefwoorden suggereren
ai-provider-choice = { $provider ->
    [ollama-local] Met Ollama
    [mistral-cloud] Met Mistral AI ☁
    [claude-cloud] Met Anthropic Claude ☁
    [openai-compatible] Met een andere server (OpenAI-compatibel) ☁
   *[other] { $provider }
}
ai-provider-off = Uit
ai-settings-empty-hint = Voorgestelde trefwoorden worden toegevoegd met “Trefwoorden suggereren” in de Bibliotheek.
ai-introduction-ollama = Ollama is een gratis app die AI-modellen op uw computer draait. Installeer het van ollama.com en daarna een model dat foto's kan zien, zoals llava.
ai-introduction-mistral = U heeft een account nodig bij Mistral AI, een bedrijf in Frankrijk, en een API-sleutel van console.mistral.ai. Mistral AI kan u per foto laten betalen.
ai-introduction-anthropic = U heeft een account nodig bij Anthropic, een bedrijf in de VS, en een API-sleutel van platform.claude.com. Anthropic laat u per foto betalen. Het model claude-haiku-5-5 kost veel minder dan de standaard.
ai-introduction-openai-compatible = OpenAI en vele andere providers, en ook programma's voor uw eigen computer zoals LM Studio. De meeste providers hebben een API-sleutel nodig en laten u per foto betalen.
ai-settings-address = Adres
ai-settings-model = Model
ai-settings-endpoint-hint = Zoals https://api.openai.com/v1
ai-settings-model-hint = Een model dat foto's kan zien
ai-permission-local = Foto's blijven op deze computer.
ai-permission-remote = ☁ Foto's worden naar { $server } verstuurd
ai-permission-explanation = Alleen wanneer u om trefwoorden vraagt of een assistent die u hieronder toestaat. Het zijn verkorte kopieën zonder locatie en andere metagegevens. De provider beslist hoe lang hij ze bewaart.
ai-permission-allow = Sta toe foto's daarheen te versturen
ai-permission-assistants = Assistenten mogen ook foto's daarheen versturen
ai-permission-assistants-hint = Voor assistenten die u onder Assistenten heeft verbonden. Ze kiezen de foto's en de provider kan u per foto laten betalen
ai-api-key-label = API-sleutel
ai-api-key-temporary = ✔ Bewaard totdat u Lumenark afsluit
ai-api-key-keychain = ✔ In de sleutelhanger van deze computer
ai-api-key-remove = Sleutel verwijderen
ai-api-key-save = Sleutel opslaan
ai-check-connection = Verbinding controleren
ai-check-no-photo-hint = Stuurt geen foto
# Complete health presentation. App-owned health prose is selected by stable
# keys; raw fallback diagnostics, model names, statuses, and installed-model
# lists remain named raw values. The healthy branch owns the check and space.
ai-check-health = { $works-kind ->
    [healthy] { "✔ " }
   *[unavailable] { "" }
}{ $health-kind ->
    [ready] Klaar om het model { $model } te gebruiken
    [reachable-unknown] { $provider } is bereikbaar, maar vermeldt niet of het { $model } heeft
    [model-missing] { $provider } heeft het model { $model } niet
    [model-cannot-see] Het model { $model } kan geen foto's zien
    [ollama-status] Ollama gaf status { $status } terug
    [ollama-missing] Ollama heeft het model { $model } niet. Installeer het met: ollama pull { $model }{ "\u000A" }Geïnstalleerde modellen: { $installed-kind ->
        [none] geen
       *[present] { $installed }
    }
   *[raw] { $technical-details }
}
ai-choose-provider-first = Kies eerst in de instellingen hoe trefwoorden worden gesuggereerd
ai-allow-photos-first = Sta eerst in de instellingen toe foto's naar de provider te versturen
ai-no-catalog-open = Geen catalogus open
# The problem is rendered from its own stable source on every rebuild.
ai-keywords-provider-error = Trefwoorden kunnen niet worden gesuggereerd: { $problem-kind ->
    [none] { "" }
   *[present] { $problem }
}
ai-key-remove-failed = De API-sleutel kon niet uit de sleutelhanger worden verwijderd: { $kind ->
    [missing] De API-sleutel staat niet op deze computer. Voer hem opnieuw in in de instellingen
    [locked] De sleutelhanger van deze computer is vergrendeld of niet beschikbaar
    [not-working] De sleutelhanger van deze computer werkt niet
   *[raw] { $technical-details }
}
# Stable app-owned configuration and keychain failures.
ai-config-enter-address = Voer eerst het adres in
ai-config-invalid-address = Dit is geen adres
ai-config-invalid-endpoint = { $endpoint } is geen adres
ai-config-enter-model = Voer de naam in van een model dat foto's kan zien
ai-config-invalid-model = Dit is niet de naam van een model
ai-config-enter-api-key = Voer eerst uw API-sleutel in
ai-config-insecure-api-key-address = Het adres moet met https:// beginnen, want anders kunnen anderen de API-sleutel lezen
ai-config-invalid-api-key-characters = De API-sleutel bevat ongeldige tekens
ai-config-provider-not-set-up = De provider { $provider } is niet ingesteld
ai-keychain-missing = De API-sleutel staat niet op deze computer. Voer hem opnieuw in in de instellingen
ai-keychain-locked = De sleutelhanger van deze computer is vergrendeld of niet beschikbaar
ai-keychain-not-working = De sleutelhanger van deze computer werkt niet
ai-keychain-raw = { $technical-details }
ai-error-no-photo = Er is geen foto
# Complete hosted/Ollama operation errors. App-owned wrappers are selected by
# stable operation keys. Provider/reqwest payloads stay raw technical details;
# optional-detail punctuation and all other wording belong to this message.
ai-operation-error = { $kind ->
    [timeout] { $server } antwoordde niet op tijd
    [unreachable] { $server } is niet bereikbaar. Controleer het adres en de internetverbinding
    [too-much-data] { $server } stuurde te veel gegevens
    [no-usable-answer] { $provider } stuurde geen bruikbaar antwoord
    [declined] { $provider } weigerde deze foto
    [key-required] { $provider } heeft een API-sleutel nodig. Voer die in in de instellingen
    [key-rejected] { $provider } accepteert de API-sleutel niet. Controleer die in de instellingen
    [no-credit] Uw account bij { $provider } heeft geen tegoed{ $detail-kind ->
        [none] { "" }
       *[present] { ": " }{ $technical-details }
    }
    [not-allowed] { $provider } staat dit niet toe met uw API-sleutel{ $detail-kind ->
        [none] { "" }
       *[present] { ": " }{ $technical-details }
    }
    [model-or-address-wrong] { $provider } heeft het model { $model } niet of het adres is fout{ $detail-kind ->
        [none] { "" }
       *[present] { ": " }{ $technical-details }
    }
    [too-many-requests] { $provider } kreeg te veel verzoeken of uw tegoed is op{ $detail-kind ->
        [none] { "" }
       *[present] { ": " }{ $technical-details }
    }
    [moved] { $provider } is verhuisd. Voer het nieuwe adres in in de instellingen
    [server-problem] { $provider } heeft op dit moment een probleem ({ $status }){ $detail-kind ->
        [none] { "" }
       *[present] { ": " }{ $technical-details }
    }
    [rejected-photo] { $provider } wees de foto af ({ $status }){ $detail-kind ->
        [none] { "" }
       *[present] { ": " }{ $technical-details }
    }
    [ollama-health-unreachable] Ollama is niet bereikbaar op { $endpoint }. Installeer het van ollama.com en start het
    [ollama-health-invalid-response] Ongeldig antwoord van Ollama: { $technical-details }
    [ollama-generate-unreachable] Ollama op { $endpoint } bereiken is mislukt: { $technical-details }. Draait `ollama serve`?
    [ollama-model-missing] Ollama-fout { $status }: { $technical-details }
    [ollama-provider-status] Ollama-fout { $status }: { $technical-details }
    [ollama-invalid-json] Ongeldige JSON van Ollama: { $technical-details }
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
ai-error-unsupported-capability = provider ‘{ $provider }’ ondersteunt de mogelijkheid { $capability ->
    [denoise] Ruisverwijdering
    [sharpen] Verscherpen
    [super-resolution] Superresolutie
    [subject-masking] Onderwerpmaskering
    [sky-masking] Luchtmaskering
    [background-masking] Achtergrondmaskering
    [auto-tagging] Automatisch taggen
    [culling-assist] Selectie-assistentie
    [content-aware-remove] Inhoudsbewust verwijderen
    [natural-language-edit] Bewerken in natuurlijke taal
   *[other] { $capability }
} niet
ai-error-no-keywords = Het antwoord heeft geen trefwoorden
ai-error-cancelled = bewerking geannuleerd
ai-error-no-provider = geen provider toegewezen voor mogelijkheid { $capability ->
    [denoise] Ruisverwijdering
    [sharpen] Verscherpen
    [super-resolution] Superresolutie
    [subject-masking] Onderwerpmaskering
    [sky-masking] Luchtmaskering
    [background-masking] Achtergrondmaskering
    [auto-tagging] Automatisch taggen
    [culling-assist] Selectie-assistentie
    [content-aware-remove] Inhoudsbewust verwijderen
    [natural-language-edit] Bewerken in natuurlijke taal
   *[other] { $capability }
}

# AI auto-tagging. The summary is one complete message: Rust supplies stable
# presence keys and numeric operands, never translated fragments or punctuation.
ai-keyword-wait = Wacht op de andere foto's of stop met trefwoorden zoeken
ai-keyword-start = Trefwoorden zoeken voor { $count ->
    [one] { $count } foto
   *[other] { $count } foto's
} met { $provider }…
ai-tag-summary = { $tagged-kind ->
    [zero] Er zijn geen trefwoorden toegevoegd
   *[nonzero] Trefwoorden toegevoegd aan { $tagged ->
        [one] { $tagged } foto
       *[other] { $tagged } foto's
    }
}{ $stopped-kind ->
    [stopped] , en gestopt voordat alle { $total } klaar waren
   *[running] { "" }
}{ $problem-kind ->
    [none] { "" }
   *[present] . { $failed ->
        [one] { $failed } foto
       *[other] { $failed } foto's
    } mislukt: { $problem }
}
ai-keyword-progress-hint = Trefwoorden zoeken met { $provider }
ai-keyword-progress-count = { $done } van { $total }
ai-keyword-cloud-provider = ☁ { $provider }
ai-keyword-cloud-hint = Foto's worden naar { $server } verstuurd

# The assistant audit-log window. Known tool and outcome keys are app-owned;
# unknown tool names and detail payloads stay raw MCP/audit contract data.
assistant-log-window-title = Wijzigingen door assistenten
assistant-log-description = Wat assistenten in deze bibliotheek hebben gedaan, de nieuwste eerst. Bewerkingen van een foto kunnen in Ontwikkelen ongedaan worden gemaakt.
assistant-log-read-error = De wijzigingen lezen is mislukt: { $technical-details }
assistant-log-empty = Assistenten hebben nog niets gewijzigd
assistant-log-only-last = Alleen de laatste { $count } worden getoond.
assistant-log-title = { $tool ->
    [rating] Beoordeling
    [color-label] Kleurlabel
    [flag] Vlag
    [keywords] Trefwoorden
    [new-folder] Nieuwe map
    [custom-fields] Aangepaste velden
    [preset] Voorinstelling
    [new-layer] Nieuwe laag
    [layer] Laag
    [import-started] Import gestart
    [import-stopped] Import gestopt
    [import-ended] Import beëindigd
    [asked-for-keywords] Om trefwoorden gevraagd
    [ai-keywords] AI-trefwoorden
    [ai-denoise] AI-ruisverwijdering
    [server-settings] Instellingen van de server
   *[other] { $tool }
}
assistant-log-title-value = { $tool ->
    [rating] Beoordeling: { $value }
    [color-label] Kleurlabel: { $value }
    [flag] Vlag: { $value }
    [keywords] Trefwoorden: { $value }
    [new-folder] Nieuwe map: { $value }
    [preset] Voorinstelling: { $value }
    [new-layer] Nieuwe laag: { $value }
    [layer] Laag: { $value }
    [import-started] Import gestart: { $value }
    [import-ended] Import beëindigd: { $value }
    [asked-for-keywords] Om trefwoorden gevraagd: { $value }
    [ai-keywords] AI-trefwoorden: { $value }
    [ai-denoise] AI-ruisverwijdering: { $value }
   *[other] { $tool }: { $value }
}
assistant-log-outcome = { $outcome ->
    [started] Nog niet afgerond
    [partial] Slechts een deel werkte
    [error] Mislukt
    [rejected] Geweigerd, niets gewijzigd
    [unknown] Onderbroken, het kan iets hebben gewijzigd
   *[other] { $outcome }
}
assistant-log-photos-more = { $count ->
    [one] { $count } foto of meer
   *[other] { $count } foto's of meer
}
assistant-log-show = Tonen
assistant-log-show-hint = Selecteer deze foto's in de Bibliotheek
assistant-log-disabled-import = Rond eerst de import of de vergelijking af
assistant-log-disabled-missing = De bibliotheek heeft deze foto's niet meer
assistant-log-no-photos = Geen foto's
assistant-log-details = { $tool}{ "\u000A" }{ $detail }

# Lumenark Hub settings, connection, setup, and recovery. Raw server addresses,
# versions, computer names, dates, codes, and unstructured diagnostics stay raw
# named values. Stable select keys are app-side values, never English text.
hub-settings-title = Lumenark Hub
hub-settings-description = Een server die u of iemand die u kent draait, voor galerijen en gedeelde projecten. Lumenark werkt er volledig zonder.
hub-settings-toggle = Een Lumenark Hub gebruiken
hub-status-waiting = Wachten op de Hub…
hub-field-server = Server
hub-field-port = Poort
hub-address-https-hint = Lumenark verbindt met HTTPS. Laat de poort leeg als u die niet kent.
hub-button-connect = Verbinden
hub-setup-found = ✔ Hub { $version } gevonden. Hoe wilt u deze computer verbinden?
hub-setup-kind-first = De Hub is nieuw
hub-setup-kind-add = Ik heb een andere computer
hub-setup-kind-join = Ik ben uitgenodigd
hub-setup-kind-recover = Ik ben mijn computers kwijt
hub-setup-desc-first = Dit wordt de eerste computer van de Hub. U krijgt een herstelcode die u op een veilige plaats moet bewaren.
hub-setup-desc-add = Open deze pagina op een computer die al is verbonden, kies “Een computer toevoegen” en voer de code hier in. Deze computer krijgt dan al uw rechten.
hub-setup-desc-join = Voer de code in die iemand u voor zijn project heeft gegeven. Codes werken één keer en 15 minuten lang.
hub-setup-desc-recover = Voer uw herstelcode in. Al uw andere computers verliezen hun toegang. De code werkt maar één keer en u krijgt een nieuwe.
hub-field-recovery-code = Herstelcode
hub-field-code = Code
hub-field-computer-name = Naam van deze computer
hub-field-your-name = Uw naam
hub-field-your-name-hint = Anderen zien het
hub-button-set-up = De Hub instellen
hub-button-connect-computer = Deze computer verbinden
hub-button-join-project = Aan het project deelnemen
hub-button-recover = Toegang herstellen
hub-connected-server = Server: { $server }
hub-button-change-server = Wijzigen…
hub-status-connected = ✔ Verbonden, versie { $version }
hub-guest-description = Deze Hub is van iemand anders. U kunt aan zijn projecten deelnemen, maar niet uw eigen delen of galerijen publiceren.
hub-computers-guest = Uw computers met toegang:
hub-computers-owner = Computers met toegang:
hub-computer-since = sinds { $date }
hub-computer-this = Deze computer
hub-warning-lost-code = U heeft geen werkende herstelcode, want het antwoord van de Hub daarmee is verloren gegaan. Maak een nieuwe, zodat u uw toegang niet verliest.
hub-button-add-computer = Een computer toevoegen
hub-button-add-computer-hint = Deel voor een andere persoon een project en nodig die daar uit
hub-button-new-recovery-code = Nieuwe herstelcode…
hub-button-new-recovery-code-hint = Als u die van u niet vindt of iemand anders hem heeft gezien
hub-button-disconnect = Deze computer loskoppelen
hub-button-disconnect-local = Loskoppelen zonder het aan de Hub te vertellen
hub-button-disconnect-local-hint = Verwijdert de sleutel van deze computer. De Hub vermeldt de computer nog totdat u hem op een andere verwijdert
hub-pairing-code-label = Voer deze code in op de andere computer:
hub-pairing-code-expiry = Hij werkt één keer en nog { $minutes } minuten.
hub-pairing-code-warning = Alleen voor uw eigen computers: wie deze code heeft, krijgt al uw rechten.
hub-question-remove-title = “{ $name }” verwijderen?
hub-question-remove-text = Hij verliest zijn toegang tot de Hub meteen. Zijn foto's en bewerkingen blijven erop.
hub-question-disconnect-title = Deze computer loskoppelen?
# The only-kind select owns the conditional sentence and its leading space.
hub-question-disconnect-text = Deze computer verliest zijn toegang tot de Hub. Uw foto's en bewerkingen blijven hier.{ $only-kind ->
    [only] { " " }Het is de enige computer met toegang, dus u kunt alleen terug met de herstelcode.
   *[other] { "" }
}
hub-question-change-server-title = De server wijzigen?
hub-question-change-server-text = Een andere server heeft een eigen instelling nodig en gedeelde projecten stoppen met synchroniseren. Deze computer behoudt zijn toegang tot de huidige. Als u dat niet wilt, koppel hem dan eerst los.
hub-question-new-recovery-code-title = Een nieuwe herstelcode maken?
hub-question-new-recovery-code-text = Die u nu heeft, werkt meteen niet meer. Alle computers behouden hun toegang.
hub-button-disconnect-confirm = Loskoppelen
hub-button-create-confirm = Maken
hub-recovery-code-title = Bewaar uw herstelcode
hub-recovery-code-description = Als u ooit al uw computers verliest, is deze code de enige weg terug naar uw Hub. Eerdere werken niet meer. Hij wordt niet opnieuw getoond en Lumenark slaat hem niet op.
hub-recovery-code-saved-toggle = Ik heb de code op een veilige plaats bewaard
hub-button-done = Gereed
hub-status-disconnected = Deze computer is losgekoppeld van de Hub
hub-status-disconnected-removal = Losgekoppeld. Verwijder deze computer ook uit de lijst op een andere
hub-status-connected-success = Deze computer is verbonden met de Hub
# Problem wrappers. The inner problem is rendered fresh from its own stable
# source on every display, never cached as a prelocalized fragment.
hub-problem-uncertain-setup = { $problem }. Het kan toch zijn gelukt, probeer het opnieuw
hub-problem-name-not-saved = De Hub heeft uw naam niet gekregen. Sla hem opnieuw op. { $problem }
hub-problem-key-refused-access-lost = De Hub accepteert de sleutel van deze computer niet meer. Verbind hem opnieuw. Uw foto's en bewerkingen zijn er nog

# Structured HubError variants mapped at the app boundary. String payloads are
# classified by their production origin, never by matching English display
# text. Raw payloads stay technical details.
# kind is a stable AddressProblem key; server and host are raw values.
hub-error-address = { $kind ->
    [empty] Voer het adres van de server in
    [invalid] “{ $server }” is niet het adres van een server
    [has-credentials] Het adres mag geen gebruikersnaam of wachtwoord bevatten
    [has-extra] Voer alleen de server in, zoals { $host }, zonder wat erachter komt
    [needs-https] Lumenark verbindt alleen met HTTPS, want anders zouden anderen in het netwerk de sleutel kunnen lezen. De Hub heeft een certificaat nodig
    [invalid-port] De poort moet van 1 tot 65535 zijn
   *[other] { $kind }
}
# kind is a stable ConnectionProblem key; server is the raw origin.
hub-error-connection = { $kind ->
    [disconnected] { $server } heeft de verbinding beëindigd
    [certificate] Deze computer vertrouwt het certificaat van { $server } niet. Installeer het certificaat in het besturingssysteem of controleer het adres
    [timeout] { $server } antwoordde niet op tijd
    [unreachable] { $server } is niet bereikbaar. Controleer het adres en de verbinding
   *[raw] { $technical-details }
}
hub-error-not-a-hub = Er is geen Lumenark Hub op { $server }. Controleer het adres en de poort
hub-error-hub-is-newer = Deze Hub is te nieuw voor deze versie van Lumenark. Werk Lumenark bij (Hub { $version })
hub-error-hub-is-older = Deze Hub is te oud voor deze versie van Lumenark. Werk de Hub bij (Hub { $version })
hub-error-key-refused = De Hub accepteert de sleutel van deze computer niet meer. Verbind hem opnieuw
hub-error-already-set-up = Deze Hub is al ingesteld. Voeg deze computer toe met een code van een verbonden computer
hub-error-invalid-code = De code is fout, is gebruikt of is verlopen. Vraag een nieuwe aan
hub-error-not-allowed = U heeft geen toestemming om dit te doen. Vraag de eigenaar van de Hub
hub-error-needs-https = De Hub accepteert geen verbindingen zonder HTTPS
hub-error-busy = De Hub kreeg te veel verzoeken. Probeer het over { $seconds } seconden opnieuw
hub-error-not-found = De Hub heeft dit niet meer
hub-error-access-ended = U heeft geen toegang meer tot dit project
hub-error-not-ready = Het bestand staat nog niet in de Hub
hub-error-too-large = De Hub accepteert geen bestanden van deze grootte
hub-error-refused = De Hub kon dit niet doen: { $technical-details }
hub-error-hub = De Hub heeft een probleem: { $technical-details }
hub-error-local = { $technical-details }

# App-owned Plugin window and effect chrome. Plugin manifest and parameter
# values are raw named arguments, never text for the catalog to translate.
plugin-settings-hint = Plug-ins voegen effecten toe die u als lagen gebruikt. Ze kunnen uw bestanden niet lezen of het netwerk niet gebruiken.
plugin-install = Installeren…
plugin-install-hint = Kies een .wasm-bestand
plugin-none-installed = Er zijn geen plug-ins geïnstalleerd.
# name is the raw file name; technical-details is the raw file diagnostic.
plugin-file-problem = { $name }: { $technical-details }
# name is the raw manifest name supplied by the plugin.
plugin-status-installed = Plug-in “{ $name }” geïnstalleerd
plugin-status-updated = Plug-in “{ $name }” bijgewerkt
plugin-effect-menu = Effect
plugin-effect-menu-empty = Effecten komen van plug-ins
# technical-details is the raw effect diagnostic, not a translated fragment.
plugin-effect-warning = Dit effect werkt niet: { $technical-details }. De foto wordt zonder dat effect getoond. Verberg deze laag om de foto te exporteren.
# name and id are the raw saved effect name and plugin ID.
plugin-effect-missing = { $name } ({ $id })
plugin-error-change-effect = Het effect wijzigen is mislukt: { $technical-details }
plugin-enabled-hint = Of de plug-in kan worden gebruikt
plugin-remove-confirmation = Foto's met dit effect worden dan zonder dat effect getoond. Ze kunnen alleen worden geëxporteerd als de laag is verborgen.
plugin-remove-confirm = Plug-in verwijderen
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
plugin-file-filter = Plug-ins
# The raw parameter name passes through unchanged; the slider owns the hint.
plugin-parameter-name = { $name }
# Unstructured app, OS, and task diagnostics remain verbatim technical details.
plugin-error-raw = { $technical-details }
# Structured PluginError kinds. The English text includes the legacy
# ServiceError::Plugin wrapper; payloads remain raw technical details.
plugin-error-not-a-plugin = De plug-in kan niet worden gebruikt: dit is geen plug-in voor Lumenark
plugin-error-manifest = De plug-in kan niet worden gebruikt: de beschrijving van de plug-in is fout: { $technical-details }
plugin-error-too-new = De plug-in kan niet worden gebruikt: de plug-in heeft een nieuwere versie van Lumenark nodig
plugin-error-access = De plug-in kan niet worden gebruikt: de plug-in wil toegang tot iets dat Lumenark niet toestaat: { $technical-details }
plugin-error-incomplete = De plug-in kan niet worden gebruikt: de plug-in is incompleet: { $technical-details }
plugin-error-damaged = De plug-in kan niet worden gebruikt: de plug-in is beschadigd: { $technical-details }
plugin-error-too-slow = De plug-in kan niet worden gebruikt: de plug-in deed er te lang over
plugin-error-stopped = De plug-in kan niet worden gebruikt: de plug-in stopte met een fout: { $technical-details }
