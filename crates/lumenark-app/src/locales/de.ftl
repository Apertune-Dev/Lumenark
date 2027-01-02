# lumenark: tag = de
# lumenark: autonym = Deutsch
# lumenark: script = Latn
# lumenark: direction = ltr
# lumenark: origin = ai-assisted
# lumenark: review = unreviewed
# lumenark: technical = validated

# The main window title. The product name is not translated.
main-window-title = Lumenark

# The main window title of a development build, which uses its own catalog and
# settings. The suffix tells development builds apart.
main-window-title-development = Lumenark (Entwicklung)

# The title of the app-owned startup error dialog. Native buttons and window
# chrome follow the operating system, not this catalog.
startup-error-title = Lumenark

# The message wrapper of the app-owned startup error dialog.
# { $technical-details } is the raw, untranslated diagnostic of the operating
# system or a library. It is identified as technical details and is never
# claimed as translated.
startup-error-description = Lumenark musste beendet werden: { $technical-details }
# { $path } is a file with technical details, in English.
startup-error-log = Wenn Sie dieses Problem melden, fügen Sie die Datei { $path } hinzu. Löschen Sie vorher, was andere darin nicht sehen sollen, zum Beispiel Ihren Namen.

# Application shell and status foundation. Product names, credit names,
# license identifiers, URLs, paths, and raw diagnostics are not translated.
status-ready = Bereit

# { $technical-details } is why the graphics card cannot be used.
status-uses-cpu = Die langsamere Berechnung mit dem Prozessor wird verwendet ({ $technical-details })
status-without-effect = Der Effekt „{ $name }“ kann nicht verwendet werden: { $technical-details }
error-folder-open = Der Ordner konnte nicht geöffnet werden: { $technical-details }
status-with-technical-details = { $status } — { $technical-details }
app-version = Version { $version }
settings-label = Einstellungen
shortcut-hint = { $action } ({ $shortcut })
menu-settings = Einstellungen…
menu-plugins = Plugins…
menu-galleries = Galerien…
menu-shared-projects = Geteilte Projekte…
menu-import-history = Importverlauf…
menu-assistant-changes = Änderungen durch Assistenten…
menu-catalog-backup = Katalogsicherung…
menu-report-problem = Problem melden…
menu-about = Über…
menu-exit = Beenden
menu-tooltip = Menü
module-library = Bibliothek
module-develop = Entwickeln
module-export = Export
module-print = Drucken
module-export-hint-library = Wählen Sie zuerst die Fotos für den Export aus
module-export-hint-photo = Öffnen Sie zuerst ein Foto
about-title = Über Lumenark
about-credits = Mitwirkende und Quellen
about-license = Lizenz:
about-home-page = Webseite
# After Lumenark crashed, at its next start.
crash-title = Lumenark wurde nicht normal beendet
crash-text = Falls es abgestürzt ist, hilft uns ein Bericht, das zu beheben. Sie sehen ihn, bevor Sie ihn senden. Wenn Sie den Computer heruntergefahren oder Lumenark selbst beendet haben, können Sie das ignorieren.
crash-show-report = Bericht anzeigen
crash-not-now = Nicht jetzt
report-title = Problem melden
report-introduction = Lumenark sendet nichts von selbst. Lesen Sie den Bericht, der für die Entwickler auf Englisch ist, und löschen Sie, was andere nicht sehen sollen, zum Beispiel Namen von Fotos und Ordnern.
# What the report is about.
report-current-session = Diese Sitzung
# { $time } is when Lumenark was started.
report-crashed-session = Vor dem unerwarteten Ende (gestartet { $time })
report-form-hint = Das Formular ist auf GitHub, wo es alle lesen können, und braucht ein Konto. Beschreiben Sie dort, was Sie getan haben, und fügen Sie den Bericht ein.
report-copy-and-open-form = Kopieren und Formular öffnen
report-copied = Kopiert
device-lost-saved = Die Grafikkarte reagiert nicht mehr, und Lumenark muss beendet werden. Ihre Bearbeitungen sind gespeichert. Bitte starten Sie Lumenark neu.
device-lost-unsaved = Die Grafikkarte reagiert nicht mehr, und Lumenark muss beendet werden. Ihre letzten Bearbeitungen konnten nicht gespeichert werden. Bitte starten Sie Lumenark neu.
exit-save-error = Ihre letzten Bearbeitungen konnten nicht gespeichert werden: { $technical-details }
status-photo-count =
    { $count ->
        [one] { $count } Foto
       *[other] { $count } Fotos
    }
status-video-opened = Das Video ist im Standardplayer geöffnet
error-video-play = Das Video konnte nicht abgespielt werden: { $technical-details }
error-thumbnail-create = Die Miniatur konnte nicht erstellt werden: { $technical-details }
error-catalog-read = Der Katalog konnte nicht gelesen werden: { $technical-details }
status-other-edits = { $author } hat dieses Foto ebenfalls bearbeitet. Diese Bearbeitungen stehen im Verlauf
status-other-edits-assistant = Ein Assistent hat dieses Foto ebenfalls bearbeitet. Diese Bearbeitungen stehen im Verlauf
status-edits-saved-again = Bearbeitungen werden wieder gespeichert
error-edits-save-retry = Bearbeitungen konnten nicht gespeichert werden, neuer Versuch folgt: { $technical-details }
status-shared-photo-read-only = Sie dürfen dieses Foto eines geteilten Projekts nicht bearbeiten. Erstellen Sie dafür eine virtuelle Kopie
error-edits-read = Die Bearbeitungen konnten nicht gelesen werden: { $technical-details }
error-soft-proof = Der Softproof ist aus: { $technical-details }

# A damaged library. Paths and raw diagnostics are values.
recovery-checking = Bibliothek wird geprüft…
recovery-repairing = Bibliothek wird repariert. Das kann einige Minuten dauern…
recovery-replacing = Bibliothek wird geöffnet…

# { $kind } is a stable structured-kind key from BackupErrorInfo. The raw
# branch is an unstructured diagnostic and remains verbatim technical details.
# Every branch keeps the legacy "Details: " wrapper byte-identical.
recovery-reason =
    { $kind ->
        [restore-from-itself] Details: Diese Datei ist der Katalog selbst. Wählen Sie eine Sicherung
        [backup-missing] Details: Die Sicherung ist verschwunden: { $path }
        [damaged-copy] Details: Die Kopie weicht von der Originaldatei ab
        [catalog-unsupported-version] Details: Die Schemaversion { $found } des Katalogs ist neuer als die unterstützte Version { $supported }
        [catalog-not-found] Details: Unter diesem Pfad gibt es keinen Katalog: { $path }
        [catalog-in-use] Details: Der Katalog wird gerade verwendet
        [catalog-damaged] Details: Der Katalog ist beschädigt: { $technical-details }
       *[raw] Details: { $technical-details }
    }
recovery-damaged-title = Ihre Bibliothek ist beschädigt
recovery-damaged-text = Ein Teil der Datei mit Ihrer Bibliothek und Ihren Bearbeitungen ist nicht lesbar. Ihre Fotos sind nicht betroffen. Lumenark kann eine Reparatur versuchen und bewahrt die beschädigte Datei auf.
recovery-damaged-open = Sie können ohne Reparatur fortfahren, aber es können Fotos fehlen, der Schaden kann größer werden, und Ihre jetzigen Änderungen können verloren gehen.
recovery-wait = Warten Sie mit der Reparatur, bis Importe, Exporte und andere Aufgaben beendet sind.
recovery-repair = Reparatur versuchen
recovery-show-backups = Sicherungen anzeigen…
recovery-not-now = Nicht jetzt
recovery-close = Lumenark beenden
recovery-try-again = Erneut versuchen
recovery-incomplete-title = Die Bibliothek kann nur teilweise repariert werden
recovery-saved-photos =
    { $count ->
        [one] { $count } Foto kann gerettet werden.
       *[other] { $count } Fotos können gerettet werden.
    }
recovery-lost-photos =
    { $count ->
        [one] Mindestens { $count } Foto fehlt danach in der Bibliothek. Die Datei ist nicht betroffen, und Sie können sie erneut importieren.
       *[other] Mindestens { $count } Fotos fehlen danach in der Bibliothek. Die Dateien sind nicht betroffen, und Sie können sie erneut importieren.
    }
recovery-lost-edits =
    { $count ->
        [one] { $count } Foto fällt auf frühere Bearbeitungen zurück oder hat keine mehr.
       *[other] { $count } Fotos fallen auf frühere Bearbeitungen zurück oder haben keine mehr.
    }
recovery-lost-others =
    { $count ->
        [one] Mindestens { $count } anderer Eintrag geht verloren, etwa ein Schritt des Verlaufs, ein Ordner oder ein Stichwort.
       *[other] Mindestens { $count } andere Einträge gehen verloren, etwa Schritte des Verlaufs, Ordner oder Stichwörter.
    }
recovery-left-projects = Geteilte Projekte werden getrennt, damit bei den anderen nichts entfernt wird. Sie können ihnen wieder beitreten.
recovery-lost-files = Dateien der verlorenen Fotos
recovery-copy-files = Liste kopieren
recovery-backup =
    Die neueste brauchbare Sicherung ist vom { $time } und enthält { $count ->
        [one] { $count } Foto.
       *[other] { $count } Fotos.
    }
recovery-no-backup = Im Sicherungsordner gibt es keine brauchbare Sicherung.
recovery-kept = Die beschädigte Datei bleibt in jedem Fall erhalten.
recovery-use-repaired = Reparierte Bibliothek verwenden
recovery-restore = Diese Sicherung wiederherstellen
recovery-failed-title = Die Bibliothek kann nicht repariert werden
recovery-empty = Mit leerer Bibliothek beginnen…
recovery-empty-title = Mit einer leeren Bibliothek beginnen?
recovery-empty-text = Die Fotos bleiben, wo sie sind, und Sie können sie erneut importieren. Die neue Bibliothek enthält Ihre Bearbeitungen, Bewertungen, Ordner und Stichwörter nicht. Die beschädigte Datei bleibt erhalten.
recovery-empty-accept = Leer beginnen
recovery-status-repaired =
    Die Bibliothek ist repariert, und es wurde kein Verlust gefunden. Sie enthält { $count ->
        [one] { $count } Foto.
       *[other] { $count } Fotos.
    } Die beschädigte Datei liegt unter { $path }
recovery-status-replaced = Die Bibliothek ist bereit. Die beschädigte Datei liegt unter { $path }

# Settings window, language selector, and literals owned by settings/window.rs.
# Text inside child settings pages is migrated with those pages.
settings-window-title = Einstellungen
settings-page-general = Allgemein
settings-page-appearance = Darstellung
settings-page-import = Import
settings-page-metadata = Metadaten
settings-page-collaboration = Zusammenarbeit
settings-page-color = Bildschirm und Druck
settings-page-pen = Stift und Tablet
settings-page-export = Export
settings-page-codecs = Codecs
settings-page-content-credentials = Inhaltsnachweise

# Content Credentials: updating the trust lists (ADR-065). Updates are off by
# default; the request contains nothing about photos, the user, or the library.
content-credentials-updates-description = Inhaltsnachweise sagen, wer ein Foto signiert hat und was geändert wurde. Das Prüfen geschieht auf diesem Computer, ohne Verbindung. Die Liste der vertrauenswürdigen Signierer kommt mit dem Programm; Updates laden eine neuere Liste von der Adresse, an der C2PA sie veröffentlicht, über eine verschlüsselte Verbindung. Nichts über Fotos, Sie oder Ihre Bibliothek wird gesendet.
content-credentials-updates = Liste der Signierer aktualisieren
content-credentials-update-now = Jetzt aktualisieren
# { $date } is the issue date of the trust list that is used, as YYYY-MM-DD.
content-credentials-list-date = Verwendete Liste, vom { $date }
# { $error } is the raw, untranslated reason why an update failed.
content-credentials-update-failed = Das Update ist fehlgeschlagen: { $error }. Die bisherige Liste wird weiter verwendet.
# { $date } is the issue date of the new list, as YYYY-MM-DD.
content-credentials-updated = Die Liste der Signierer wurde auf { $date } aktualisiert
# { $date } is the issue date of the list in use, as YYYY-MM-DD.
content-credentials-already-newest = Die verwendete Liste ist bereits die neueste (vom { $date }); es wurde nichts geändert
# { $error } is the problem that kept the downloaded lists from being removed.
content-credentials-remove-failed = Die heruntergeladenen Listen konnten nicht entfernt werden: { $error }. Sie werden weiter verwendet.

# Content Credentials of a photo. Names, times, and edit labels come from the
# file and stay raw values, shown as plain text. The app never says that
# content is "real" or "authentic": a signature says who signed, not whether
# the content is true.
# { $signer } is the name the signer gave, from the file.
credentials-mark-signed = Signiert von { $signer }
credentials-mark-signed-no-name = Signiert
credentials-mark-unknown-signer = Von einem unbekannten Signierer signiert
credentials-mark-changed = Nach dem Signieren geändert
credentials-mark-unreadable = Die Inhaltsnachweise können nicht gelesen werden
credentials-mark-stored-elsewhere = Die Inhaltsnachweise sind woanders gespeichert
credentials-details-title = Inhaltsnachweise
credentials-details-state-trusted = Die Signatur passt, und der Signierer steht auf der Vertrauensliste
credentials-details-state-unknown = Die Signatur passt, aber der Signierer steht nicht auf der Vertrauensliste. Der angegebene Name ist nicht bestätigt
credentials-details-state-changed = Das Foto oder seine Inhaltsnachweise wurden nach dem Signieren geändert
credentials-signer = Signierer
credentials-signer-issuer = Ausgestellt von
credentials-signing-time = Signiert am
credentials-generator = Gerät oder Programm
credentials-actions = Bearbeitungen
credentials-ai-used = KI wurde verwendet
credentials-ingredients = Frühere Versionen
credentials-ingredient-valid = Signatur passt
credentials-ingredient-changed = nach dem Signieren geändert
credentials-ingredient-unknown = konnte nicht geprüft werden
# { $date } is the issue date of the trust list that was used, as YYYY-MM-DD.
credentials-trust-list-date = Vertrauensliste vom { $date }

# Codec settings. Provider/library names and versions stay raw at call sites.
# Availability and operation use stable domain keys.
codec-availability =
    { $status ->
        [built-in] Eingebaut
        [installed] Installiert
        [fallback] Kompatibler Ersatz
        [not-offered] Nicht angeboten
       *[missing] Fehlt
    }
codec-operation =
    { $operation ->
        [opening] Öffnen
       *[exporting] Exportieren
    }
codec-provider-built-in = Eingebaut
codec-provider-original-file-copy = Kopie der Originaldatei

# { $provider } is a raw technical library name, never translated.
codec-provider-bundled = Mitgeliefert: { $provider }

# This registry hint was historically the same bytes on every OS. Do not
# substitute the Library's intentionally OS-specific HEIC guidance.
codec-missing-heic-registry = HEIC-Fotos benötigen libheif mit einem Decoder für HEVC. Installieren Sie unter Fedora libheif-freeworld aus RPM Fusion, unter Ubuntu und Debian libheif1 und libheif-plugin-libde265. Starten Sie danach die App neu

# Known non-missing capability details. Missing guidance reuses the shared
# LibraryMissingCodec messages and their stable MissingCodecKind mapping.
codec-detail =
    { $detail ->
        [always-available] Immer verfügbar
        [installed] Installiert
        [jxl-installed] Installiert. Animationen, CMYK und Schmuckfarben werden nicht unterstützt
        [avif-installed] Installiert. Der HDR-Export mit 10 Bit verwendet den mitgelieferten Encoder
        [avif-fallback] Kompatibler Ersatz: Im System wurde kein AV1-Encoder gefunden. Der HDR-Export mit 10 Bit verwendet immer den mitgelieferten Encoder
        [dng-copy] Der DNG-Export kopiert die Originaldatei
        [not-offered] Diese Funktion wird nicht angeboten
        [jxl-export-not-offered] Der Export als JPEG XL wird nicht angeboten
        [heic-export-not-offered] Der Export als HEIC wird nicht angeboten
        [raw-export-not-offered] Der Export als RAW wird nicht angeboten. Exportieren Sie als JPEG, PNG, TIFF, WebP oder AVIF
        [video-opening-not-offered] Videos werden neben den Fotos verwaltet, andere Programme spielen sie ab
       *[video-export-not-offered] Der Export von Videos wird nicht angeboten
    }
codec-format-video = Video

# The legacy English description contains literal backslash-n sequences, not
# newline characters. The Fluent string literals preserve those exact bytes.
codec-settings-description = JPEG-, PNG-, TIFF- und RAW-Fotos werden immer unterstützt. HEIC, AVIF, WebP und JPEG XL verwenden die Codec-Bibliotheken dieses Computers. Was sich öffnen lässt, hängt also davon ab, was installiert ist. Für Apple ProRAW enthält Lumenark einen eigenen Decoder für JPEG XL und benötigt libjxl nicht. Drücken Sie nach der Installation eines Codecs auf „Neu suchen“.
codec-settings-rescan = Neu suchen
codec-settings-rescan-hint = Lädt die Codec-Bibliotheken erneut, zum Beispiel nach einer Installation
codec-settings-rescan-status = Die Codec-Bibliotheken wurden neu gesucht
codec-settings-format-header = Format
codec-settings-operation-header = Funktion
codec-settings-status-header = Status
codec-settings-provider-header = Anbieter und Hinweise
settings-page-backup = Sicherung
settings-page-ai = KI
settings-page-plugins = Plugins
settings-page-shortcuts = Tastenkürzel
settings-metadata-creator = Urheber und Copyright
settings-metadata-custom-fields = Eigene Felder
settings-metadata-custom-templates = Vorlagen für eigene Felder
settings-metadata-sidecars = XMP-Begleitdateien
settings-color-screen = Farben des Bildschirms
settings-color-hdr = Hoher Dynamikumfang (HDR)
settings-color-soft-proof = Softproof
settings-export-defaults-hint = Das sind dieselben Optionen wie im Export. Sie gelten für jedes Foto, das ohne Vorgabe exportiert wird.
language-title = Sprache
language-system-default = Systemstandard
catalog-label-source = { $autonym } · Original
catalog-label-ai-draft = { $autonym } · KI-Entwurf
catalog-label-ai-assisted-reviewed = { $autonym } · KI-unterstützt, geprüft
catalog-label-unreviewed = { $autonym } · Ungeprüft
catalog-label-reviewed = { $autonym } · Geprüft
language-catalog-not-loaded = Die Sprachdatei „{ $requested }“ konnte nicht geladen werden.
language-explicit-fallback = „{ $requested }“ ist nicht verfügbar. Verwendet wird { $active-name } ({ $active-tag }).
language-explicit-matched = Für „{ $requested }“ wird { $active-name } ({ $active-tag }) verwendet.
language-system-fallback = Für keine Systemsprache gibt es eine Übersetzung. Verwendet wird { $active-name } ({ $active-tag }).

# The button opens the folder where users put language files.
language-open-folder = Sprachordner öffnen
language-open-folder-hint = Legen Sie Sprachdateien (.ftl) in diesen Ordner, um eine Sprache hinzuzufügen oder zu korrigieren, und wählen Sie die Sprache danach erneut
language-progress = { $translated } von { $total } Texten sind übersetzt. Die übrigen erscheinen auf Englisch.

# { $file } is the name of a language file, and { $technical-details } the untranslated reason.
language-file-broken = „{ $file }“ kann nicht verwendet werden: { $technical-details }
language-file-says-english = „{ $file }“ gibt noch an, Englisch zu sein. Ändern Sie die Zeilen am Anfang, die mit „# lumenark:“ beginnen
language-file-right-to-left = „{ $file }“ kann nicht verwendet werden: Lumenark kann noch keinen Text von rechts nach links anzeigen
language-file-outdated =
    { $count ->
        [one] „{ $file }“ enthält 1 Text, der nicht zu dieser Version von Lumenark passt. Er erscheint auf Englisch.
       *[other] „{ $file }“ enthält { $count } Texte, die nicht zu dieser Version von Lumenark passen. Sie erscheinen auf Englisch.
    }
language-system-effective = Verwendete Sprache: { $active-name } ({ $active-tag }).
settings-profiles-title = Einstellungsprofil
settings-profiles-description = Verschiedene Sätze von Einstellungen, zum Beispiel für zu Hause und für ein Studio.
settings-start-with = Starten mit
settings-show-filmstrip = Filmstreifen unter dem Foto anzeigen
settings-read-ahead = Nächstes und vorheriges Foto vorab laden
settings-read-ahead-hint = Sie öffnen sich schneller, brauchen aber bis zu 1 GB Arbeitsspeicher
settings-histogram = Histogramm
histogram-brightness = Helligkeit
settings-show-photo-map = Karte für Fotos mit Standort anzeigen
settings-map-privacy = Die Karte kommt von OpenStreetMap. Der Dienst kann sehen, welches Gebiet Sie betrachten. Ohne Karte nimmt Lumenark keine Verbindung auf und zeigt trotzdem die Koordinaten und den Ort.
settings-restore-panel-layout = Anordnung der Bereiche zurücksetzen
settings-restore-panel-layout-hint = Setzt die Bereiche neben dem Foto an ihre ursprünglichen Plätze
status-panels-restored = Die Bereiche sind wieder an ihren ursprünglichen Plätzen
settings-interface-title = Oberfläche
settings-reset-interface = Oberfläche zurücksetzen…
settings-reset-interface-hint = Zurück zum Aussehen beim ersten Start von Lumenark
settings-reset-confirmation = Dies setzt das Design, die Textgröße, die Bereiche und ihre Größen, den Filmstreifen, das Histogramm, die Größe der Miniaturen, die Startansicht und die Sprache (auf Systemstandard) zurück. Nicht gespeicherte Änderungen am Design gehen verloren.
settings-reset-preserved = Fotos, Bearbeitungen, gespeicherte Designs, Einstellungsprofile, Tastenkürzel und alle anderen Einstellungen bleiben erhalten.
settings-reset-confirm = Zurücksetzen
dialog-cancel = Abbrechen
status-interface-reset = Die Oberfläche sieht wieder aus wie am Anfang
settings-import-description = Das wird beim Import von Fotos vorgeschlagen. Sie können es jedes Mal ändern.
settings-import-photos = Fotos importieren
settings-new-raw = Neue RAW-Fotos
settings-sharpen-new-raw = Mit Schärfung und Rauschminderung beginnen
settings-sharpen-new-raw-hint = Kameras tun das auch bei ihren JPEG-Fotos. Die Rauschminderung hängt vom ISO-Wert ab. Fotos, die schon in der Bibliothek sind, ändern sich nicht.
settings-correct-lens-new-raw = Mit korrigiertem Objektiv beginnen
settings-correct-lens-new-raw-hint = Verwendet die Objektivdatenbank oder die Angaben der Kamera im Foto. Fotos, die schon in der Bibliothek sind, ändern sich nicht.
settings-watched-folder = Überwachter Ordner
settings-files = Dateien
settings-tethered-sessions = Aufnahmen mit verbundener Kamera

# Settings profiles. Profile names, setting names, paths, and missing-item
# diagnostics are values, not translated fragments.
profile-save-as-menu = Als Profil speichern…
profile-none = Keines
profile-selected-changed = { $name } (geändert)
profile-no-profiles = Noch keine Profile
profile-save-as = Speichern unter…
profile-save-as-hint = Alle Einstellungen und die Anordnung der Bereiche unter einem Namen speichern
profile-import = Importieren…
profile-import-hint = Ein Profil aus einer Datei hinzufügen und verwenden
profile-undo-switch = Wechsel rückgängig machen
profile-undo-switch-hint = Die vorherigen Einstellungen zurückholen
profile-always-start = Immer mit diesem Profil starten
profile-always-start-hint = Geänderte Einstellungen bleiben dann nur erhalten, wenn Sie das Profil aktualisieren
profile-name-hint = Name
profile-rename = Umbenennen
profile-rename-menu = Umbenennen…
profile-replace = Ersetzen
profile-save = Speichern
status-profile-previous-restored = Die vorherigen Einstellungen sind zurück
status-profile-renamed = Das Profil heißt jetzt „{ $name }“
status-profile-deleted = Profil „{ $name }“ gelöscht
status-profile-start-with = Lumenark startet mit dem Profil „{ $name }“
status-profile-start-last = Lumenark startet mit den letzten Einstellungen
error-profile-use = Das Profil konnte nicht verwendet werden: { $technical-details }
profile-rejected-settings = Diese Version von Lumenark kann nicht verwenden: { $names }
error-profile-save = Das Profil konnte nicht gespeichert werden: { $technical-details }
status-profile-applied = Die Einstellungen von „{ $name }“ werden verwendet
status-profile-saved = Profil „{ $name }“ gespeichert
error-profiles-save = Die Profile konnten nicht gespeichert werden: { $technical-details }
status-profile-exported = Exportiert nach { $path }
error-profile-export = Das Profil konnte nicht exportiert werden: { $technical-details }
error-profile-import = Das Profil konnte nicht importiert werden: { $technical-details }
status-profile-imported = Profil „{ $name }“ importiert
profile-import-missing-header = Auf diesem Computer nicht vorhanden, daher bleibt Ihre eigene Einstellung:

# Settings-profile import missing-path problems. { $kind } is the stable
# MissingPathKind key selecting the branch; { $path } is the raw user path,
# never translated. Each branch renders "{label}: { $path }" byte-identical
# to the previous services Display format.
profile-import-missing-path =
    { $kind ->
        [screen-profile] Farbprofil des Bildschirms: { $path }
        [soft-proof-profile] Profil für den Softproof: { $path }
        [export-color-profile] Farbprofil für Exporte: { $path }
        [export-folder] Ordner für Exporte: { $path }
        [import-folder] Ordner für Importe: { $path }
        [watched-folder] Überwachter Ordner: { $path }
        [watched-destination] Ordner für Fotos aus dem überwachten Ordner: { $path }
        [tether-folder] Ordner für Aufnahmen mit verbundener Kamera: { $path }
       *[profile-import-missing-path-raw] { $path }
    }
profile-update = Aktualisieren
profile-update-hint = Die aktuellen Einstellungen in „{ $name }“ speichern
profile-update-disabled-hint = Die Einstellungen sind dieselben wie im Profil
profile-more = Mehr
profile-export-menu = Exportieren…
profile-export-hint = Als Datei für einen anderen Computer speichern. Sie enthält Ihre Texte für Urheber und Copyright und die Namen von Ordnern, aber nicht die Einstellungen für Sicherungen
profile-delete = Löschen
profile-delete-hint = Die aktuellen Einstellungen bleiben unverändert
profile-file-filter = Einstellungsprofile

# Common black-point, soft-proof, and watermark controls. ICC/RGB/CMYK and
# "version 4" are technical tokens. Enum keys are stable app-side values.
settings-black-point-compensation = Tiefenkompensierung
settings-black-point-compensation-hint = Hellt die Tiefen etwas auf, weil kein Druck so dunkel ist wie ein Bildschirm. Ohne sie gehen Details in sehr dunklen Tiefen verloren. Perzeptive Tabellen neuerer Profile (Version 4) tun das immer.
settings-soft-proof-enabled = Foto so anzeigen, wie es gedruckt aussieht
settings-soft-proof-no-profile = Profil: Kein Profil
settings-soft-proof-profile = Profil: { $file-name }
settings-soft-proof-profile-hint = Das ICC-Profil für Drucker und Papier, für RGB oder CMYK
file-filter-color-profiles = Farbprofile
settings-soft-proof-intent = Priorität
rendering-intent =
    { $intent ->
       *[perceptual] Perzeptiv
        [relative-colorimetric] Relativ farbmetrisch
    }
settings-gamut-warning = Farbumfang-Warnung
settings-gamut-warning-hint = Farben hervorheben, die der Drucker nicht wiedergeben kann.
settings-watermark-enabled = Wasserzeichen beim Export
settings-watermark-enabled-hint = Gilt für jeden Export. Das Wasserzeichen eines Projekts hat Vorrang.
settings-watermark-text = Text
settings-watermark-position = Position
settings-watermark-size = Größe
settings-watermark-opacity = Deckkraft
settings-watermark-color = Farbe
settings-watermark-kind = Inhalt
settings-watermark-logo = Logo
settings-watermark-text-hint = Ihr Name oder Studio
settings-watermark-font = Schrift
settings-watermark-font-standard = Standard
settings-watermark-choose-logo = Logo auswählen…
settings-watermark-choose-logo-hint = Eine PNG-, JPEG-, WebP- oder TIFF-Datei. Transparente Teile bleiben transparent. Lumenark behält eine Kopie davon.
settings-watermark-no-logo = Noch kein Logo
settings-watermark-copying-logo = Das Logo wird kopiert…
settings-watermark-logo-filter = Bilder
settings-watermark-size-hint = Die Höhe einer Textzeile oder die Breite eines Logos, verglichen mit der Breite des Fotos
settings-watermark-move-sideways = Seitlich verschieben
settings-watermark-move-upright = Senkrecht verschieben
settings-watermark-move-hint = Ziehen, um das Wasserzeichen zu verschieben
settings-watermark-unknown-characters = Diese Schrift hat nicht alle Zeichen des Textes. Wählen Sie eine andere Schrift
watermark-position =
    { $position ->
       *[top-center] Oben Mitte
        [top-left] Oben links
        [top-right] Oben rechts
        [center-left] Mitte links
        [center] Mitte
        [center-right] Mitte rechts
        [bottom-left] Unten links
        [bottom-center] Unten Mitte
        [bottom-right] Unten rechts
    }
watermark-color =
    { $color ->
       *[white] Weiß
        [black] Schwarz
    }

# Assistant and before/after compare feedback. Zero uses a separate complete
# message because English plural rules have no numeric zero category.
status-assistant-changed-library = Ein Assistent hat die Bibliothek geändert
status-assistant-changed =
    { $count ->
        [one] Ein Assistent hat ein Foto geändert
       *[other] Ein Assistent hat { $count } Fotos geändert
    }
status-assistant-edited-photo = { $author } hat dieses Foto bearbeitet. Sie können das rückgängig machen
status-assistant-edited-photo-default = Ein Assistent hat dieses Foto bearbeitet. Sie können das rückgängig machen
error-assistant-read-edits = Bearbeitungen von anderer Stelle konnten nicht gelesen werden: { $technical-details }
error-edited-elsewhere = Das Foto wurde gleichzeitig an anderer Stelle bearbeitet
settings-assistants-title = Assistenten
settings-assistants-description = Assistenten mit MCP, etwa Claude, können Fotos importieren, Ihre Bibliothek durchsuchen und Fotos bewerten und bearbeiten. Das geht auch, während Lumenark geöffnet ist.
settings-assistants-allow-changes = Änderungen erlauben
settings-assistants-allow-changes-hint = Assistenten können niemals Fotos löschen oder die Originaldateien ändern
settings-assistants-install-instructions = Fügen Sie dies in die MCP-Einstellungen Ihres Assistenten ein, und starten Sie ihn neu:
action-copy = Kopieren
status-assistant-settings-copied = Einstellungen für Ihren Assistenten kopiert
settings-assistants-privacy = Assistenten können alles, was sie sehen, an ihren Anbieter senden, auch Vorschaubilder von Fotos.
settings-assistants-show-changes-hint = Was Assistenten in dieser Bibliothek getan haben
settings-assistants-show-changes = Änderungen anzeigen…
status-compare-on = Vorher/Nachher-Vergleich an — ziehen Sie die Trennlinie
status-compare-off = Vorher/Nachher-Vergleich aus

# Opening photos and reports. Paths, filenames, preset names, author/field
# names, and raw diagnostics are values. Report keys are stable app values.
file-filter-photos = Fotos
error-open-photo = Das Foto konnte nicht geöffnet werden: { $technical-details }
status-opening-photo = { $path } wird geöffnet…
status-needs-original = Dafür wird das Original benötigt. Es liegt auf einem anderen Computer und ist noch nicht hier
error-open-image = Das Bild konnte nicht geöffnet werden: { $technical-details }
status-photo-loaded = Geladen: { $filename } ({ $width }x{ $height })
status-photo-loaded-foreign-edits = Geladen: { $filename } ({ $width }x{ $height }). Bearbeitungen aus einem anderen Programm gefunden: { $fields }. Unterstützte globale Felder werden importiert, wenn sie kompatibel sind
opening-report-title =
    { $report-kind ->
       *[develop] Kompatibilität der Bearbeitungen von { $filename }
        [combined] Importberichte für { $filename }
        [comments] Probleme beim Import der Kommentare von { $filename }
    }
status-project-preset-applied = Projektvorgabe „{ $preset-name }“ angewendet
error-open-compare-photo = Das Vergleichsfoto konnte nicht geöffnet werden: { $technical-details }
dialog-edits-save-confirm = Ihre letzten Bearbeitungen konnten nicht gespeichert werden: { $technical-details }{ "\u000A\u000A" }Fortfahren und sie verlieren?
error-file-missing = Die Datei fehlt, oder ihr Laufwerk ist nicht verbunden: { $path }
error-watermark-logo = Das Logo konnte nicht hinzugefügt werden: { $technical-details }
error-watermark-preview = Das Wasserzeichen kann nicht angezeigt werden: { $technical-details }
error-watermark-logo-missing = Das Logo „{ $name }“ fehlt. Wählen Sie es erneut aus
error-watermark-logo-not-chosen = Das Wasserzeichen hat noch kein Logo. Wählen Sie eines aus, oder schalten Sie das Wasserzeichen aus
error-watermark-logo-invisible = „{ $name }“ ist vollständig durchsichtig. Wählen Sie ein anderes Logo
error-watermark-logo-format = „{ $name }“ kann kein Logo sein. Wählen Sie eine PNG-, JPEG-, WebP- oder TIFF-Datei
error-watermark-logo-too-large = „{ $name }“ ist zu groß für ein Logo. Es kann bis zu 20 MB haben
error-watermark-font-missing = Die Schrift „{ $font }“ ist nicht auf diesem Computer. Wählen Sie eine andere
error-photo-missing = Das Foto fehlt, oder sein Laufwerk ist nicht verbunden
error-file-changed = Die Datei wurde nach dem Import von einem anderen Programm geändert: { $path }
error-project-folder-not-found = Der Ordner des Projekts „{ $project }“ auf dem Datenträger wurde nicht gefunden: { $path }. Verbinden Sie sein Laufwerk, oder wählen Sie in den Projekteinstellungen einen anderen Ordner
error-image-not-in-catalog = Das Foto ist nicht im Katalog: { $image }

# Structured service errors: file operations, backup, destination, camera, and
# import/job state. Paths, camera names, and version numbers are values.
error-backup-missing = Die Sicherung ist verschwunden: { $path }
error-restore-from-itself = Diese Datei ist der Katalog selbst. Wählen Sie eine Sicherung
error-damaged-copy = Die Kopie weicht von der Originaldatei ab
error-would-overwrite-original = Ein Originalbild wird nicht überschrieben: { $path }
error-destination-exists = Die Zieldatei gibt es schon: { $path }
error-destination-required = Fotos auf einer Kamera oder Speicherkarte müssen in einen Ordner kopiert werden
error-folder-missing = Diesen Ordner gibt es nicht: { $path }
error-source-missing = Der Quellordner fehlt, oder sein Laufwerk ist nicht verbunden: { $path }
error-destination-missing = Der Zielordner fehlt, oder sein Laufwerk ist nicht verbunden: { $path }
error-copy-changed = Dieses Foto ist in der Bibliothek, aber seine Datei fehlt oder wurde geändert: { $path }
error-camera-locked = Die Kamera zeigt keine Fotos. Entsperren Sie sie, und erlauben Sie den Zugriff auf Dateien, falls sie danach fragt
error-camera-in-use = Ein anderes Programm verwendet die Kamera. Schließen Sie Programme, die ihre Fotos anzeigen, und verbinden Sie sie erneut
error-camera-not-allowed = Das System erlaubt keinen Zugriff auf die Kamera
error-camera-disconnected = Die Verbindung zur Kamera wurde unterbrochen
error-camera-missing = Diese Kamera ist nicht verbunden: { $camera }. Verbinden Sie sie, schalten Sie sie ein, und fahren Sie dann fort
error-photo-not-on-camera = Das Foto ist nicht mehr auf der Kamera
error-job-missing = Diesen Import gibt es nicht mehr
error-job-running = Dieser Import läuft bereits
error-job-not-startable = Dieser Import ist abgeschlossen
error-job-version = Dieser Import wurde von einer anderen Version der App gespeichert (Format { $version })

# Remaining structured service errors. Paths, preset/camera names, and
# pre-formatted numbers are values. { $technical-details } is the raw,
# untranslated diagnostic payload of a mixed variant; it is identified as
# technical details and is never claimed as translated.
error-still-shared = Das Projekt ist noch geteilt
error-no-camera-jpeg = Zu diesem Foto gibt es kein JPEG der Kamera
error-destination-on-camera = Der Zielordner liegt auf einer Kamera oder Speicherkarte
error-camera-not-watchable = Nur Ordner können überwacht werden, keine Kameras
error-relative-destination = Für den Zielordner wird ein vollständiger Pfad benötigt
error-nested-rule = Ein intelligenter Ordner kann nicht auf einem anderen intelligenten Ordner beruhen
error-no-repair-source = Kein anderer Teil des Fotos ist groß genug. Verwenden Sie eine kleinere Größe
error-repair-not-found = Diese Reparatur gibt es nicht mehr
error-unknown-denoise-network = Das Rauschen dieses Fotos wurde mit einer neueren Version der App entfernt
error-unknown-enlargement-network = Dieses Foto wurde mit einer neueren Version der App vergrößert
error-cancelled = Abgebrochen
error-no-subject = Dort hebt sich kein Motiv ab. Ziehen Sie den Rahmen enger darum, oder verwenden Sie den Pinsel
error-no-people = Das wurde im Foto nicht gefunden. Personen müssen groß genug und sichtbar sein
error-no-faces = Im Foto wurden keine Gesichter gefunden. Sie müssen groß genug und sichtbar sein
error-no-sky = In diesem Foto wurde kein Himmel gefunden. Verwenden Sie stattdessen den Pinsel oder einen Verlauf
error-lens-profile-library-full = Die Sammlung der Objektivprofile hat ihre maximale Größe erreicht
error-no-lines = Es gibt nicht genug deutliche Linien. Zeichnen Sie einige entlang von Wänden oder Kanten
error-nothing-to-group = Keine Ebenen zum Gruppieren
error-reimport-changed = Die Begleitdatei oder der Katalog hat sich seit der Vorschau geändert: { $path }. Rufen Sie die Vorschau erneut auf
error-file-of-other-photo = Diese Datei gehört zu einem anderen Foto der Bibliothek: { $path }
error-different-file = Das ist nicht dasselbe Foto, weil der Inhalt anders ist: { $path }
error-different-kind = Eine RAW-Datei und ein anderes Format können einander nicht ersetzen: { $path }
error-preset-missing = Die Entwicklungsvorgabe „{ $preset }“ gibt es nicht mehr
error-camera-ambiguous = Mehrere Kameras dieses Modells sind verbunden: { $camera }. Verbinden Sie nur die richtige
error-not-a-brush = Der Maskenteil { $index } ist kein Pinsel
error-mask-index-out-of-bounds = Den Maskenteil { $index } gibt es nicht
error-layer-not-found = Ebene nicht gefunden: { $layer }
error-not-a-group = Die Ebene { $layer } ist keine Gruppe
error-merged-not-added = Das zusammengefügte Foto ist gespeichert, konnte aber nicht zur Bibliothek hinzugefügt werden: { $technical-details } ({ $path })
error-camera-reported = Die Kamera hat einen Fehler gemeldet: { $technical-details }
error-job-store = Der Fortschritt des Imports konnte nicht gespeichert werden: { $technical-details }
error-job-damaged = Die Datei dieses Imports ist beschädigt: { $technical-details }
error-network = Das KI-Netz ist fehlgeschlagen: { $technical-details }

# Layer-template file problems. problem-kind selects the branch; problem-index,
# problem-name-debug (Rust {:?} format), problem-version, problem-expected,
# mask-kind, mask-width, and mask-height are raw payloads; technical-details is
# the raw wrapped diagnostic. The wrapper prefix "The template file cannot be
# used: " matches the previous ServiceError Display. The problem() prefix
# "template {index} {name:?}: " is baked into each applicable branch,
# byte-identical to the previous flattened strings.
error-template-file =
    Die Vorlagendatei kann nicht verwendet werden: { $problem-kind ->
        [no-templates-to-export] Es gibt keine Vorlagen zum Exportieren
        [export-serialization] { $technical-details }
        [import-json-parse] { $technical-details }
        [import-deserialization] { $technical-details }
        [not-json-object] Die Datei ist kein JSON-Objekt
        [no-valid-format] Die Datei hat kein gültiges Format
        [wrong-file-kind] Es ist eine andere Art von Datei
        [no-valid-version] Die Datei hat keine gültige Version
        [unsupported-version] Version { $problem-version } der Vorlagendatei wird nicht unterstützt, erwartet wird { $problem-expected }
        [no-template-array] Die Datei enthält keine Liste von Vorlagen
        [no-templates] Die Datei enthält keine Vorlagen
        [template-not-object] Vorlage { $problem-index } ist kein JSON-Objekt
        [template-unknown-fields] Vorlage { $problem-index } hat unbekannte oder fehlende Felder
        [name-empty-or-whitespace] Vorlage { $problem-index } { $problem-name-debug }: Der Name ist leer oder beginnt oder endet mit Leerzeichen
        [source-size-invalid] Vorlage { $problem-index } { $problem-name-debug }: Die Größe der Quelle muss endlich und positiv sein
        [mask-image]
            Vorlage { $problem-index } { $problem-name-debug }: { $mask-kind ->
                [no-image] Eine Motivmaske hat kein Bild
                [not-an-object] Das Bild einer Motivmaske ist kein Objekt
                [no-valid-width] Eine Motivmaske hat keine gültige Breite
                [no-valid-height] Eine Motivmaske hat keine gültige Höhe
                [invalid-dimensions] Ungültige Größe einer Motivmaske: { $mask-width }×{ $mask-height }
                [no-valid-runs] Eine Motivmaske hat keine gültigen Abschnitte
                [incomplete-run] Eine Motivmaske hat einen unvollständigen Abschnitt
                [invalid-value] Eine Motivmaske hat einen ungültigen Wert
                [invalid-run-length] Eine Motivmaske hat eine ungültige Abschnittslänge
                [too-large] Eine Motivmaske ist zu groß
                [runs-dont-match-dimensions] Die Abschnitte einer Motivmaske passen nicht zu ihrer Größe
                [expanded-masks-too-large] Die entpackten Masken sind zu groß
                [expanded-masks-exceed-limit] Die entpackten Motivmasken sind größer als 64 MiB
               *[mask-image-raw] { $technical-details }
            }
        [edit-graph-parse] Vorlage { $problem-index } { $problem-name-debug }: { $technical-details }
        [settings-outside-layers] Vorlage { $problem-index } { $problem-name-debug }: Die Bearbeitungen enthalten Einstellungen außerhalb der Ebenen
        [no-layers] Vorlage { $problem-index } { $problem-name-debug }: Die Vorlage enthält keine Ebenen
        [layer-count-mismatch] Vorlage { $problem-index } { $problem-name-debug }: Die Zahl der Ebenen passt nicht zu ihren Bearbeitungen
        [edit-graph-validation] Vorlage { $problem-index } { $problem-name-debug }: { $technical-details }
       *[template-file-raw] { $technical-details }
    }
error-look-file = „{ $name }“ kann nicht verwendet werden: { $technical-details }
error-lens-profile-file = „{ $name }“ kann nicht als Objektivprofil verwendet werden: { $technical-details }
error-invalid-parameter = Ungültiger Parameter: { $technical-details }

# UI-displayed ImageError variants. Paths, format/operation names, and
# pre-formatted numbers are values. { $technical-details } is the raw,
# untranslated diagnostic payload of a mixed variant; it is identified as
# technical details and is never claimed as translated. Only variants with a
# verified mapper-routed UI display path are mapped; internal/log-only/MCP-only
# diagnostics keep the raw fallback. error-image-raw is displayed through the
# ServiceError::Merge delegation (MergeError::Image first-phase);
# ServiceError::Image does not display Raw directly today.
error-image-decode = Das Bild { $path } konnte nicht gelesen werden: { $technical-details }
error-image-heif = { $path } konnte nicht geöffnet werden: { $technical-details }
error-image-codec = Fehler bei { $path } ({ $format }, { $operation }): { $technical-details }
error-image-unsupported-format = Nicht unterstütztes Bildformat: { $format }
error-image-lens-correction = Die Objektivkorrektur liegt außerhalb des unterstützten Zahlenbereichs
error-image-io = Ein-/Ausgabefehler: { $technical-details }
error-image-invalid-dimensions = Ungültige Bildgröße: { $width }x{ $height }
error-image-raw = Die RAW-Datei { $path } konnte nicht gelesen werden: { $technical-details }

# UI-displayed MergeError variants. { $name } is the file name only, with the
# same file_name fallback as the previous Display (merge.rs:101-103), so the
# output stays byte-identical. { $technical-details } is the raw, untranslated
# diagnostic payload of a mixed variant. Only variants with a verified
# mapper-routed UI display path are mapped; Cancelled keeps the raw fallback
# because the app guard at merge_window.rs:210-212 discards the error when the
# same progress object is cancelled and shows library-status-merging-stopped
# instead. MergeError::Image delegates to the ImageError messages above.
error-merge-count = Wählen Sie 2 bis { $count } Fotos
error-merge-not-raw = Nur RAW-Fotos können zusammengefügt werden. { $name } ist keines
error-merge-other-camera = { $name } stammt von einer anderen Kamera
error-merge-other-size = { $name } hat eine andere Größe
error-merge-unknown-exposure = { $name } enthält keine Angaben zur Belichtung
error-merge-other-scene = { $name } zeigt etwas anderes als die übrigen Fotos
error-merge-same-exposure = Die Fotos sind gleich belichtet
error-merge-other-focal-length = { $name } wurde mit einer anderen Brennweite aufgenommen
error-merge-no-overlap = { $name } überlappt nicht genug mit den übrigen Fotos
error-merge-moved = Die Fotos passen nicht zusammen. Vielleicht wurde die Kamera dazwischen an einen anderen Ort bewegt
error-merge-write = Das zusammengefügte Foto konnte nicht gespeichert werden: { $technical-details }

# UI-displayed CatalogError variants. { $path } and { $name } are raw values;
# { $found } and { $supported } are pre-formatted numbers; { $technical-details }
# is the raw, untranslated diagnostic payload of a mixed variant. Only variants
# with a verified mapper-routed UI display path are mapped; AlreadyExists,
# InUse, Io, and Audit keep the raw fallback. The five custom-metadata variants
# stay owned by the custom-metadata messages. CatalogError::Edits(CoreError)
# messages bake in the "Cannot read or write edits: " wrapper prefix.
error-catalog-database = Datenbankfehler: { $technical-details }
error-catalog-not-found = Unter diesem Pfad gibt es keinen Katalog: { $path }
error-catalog-unsupported-version = Die Schemaversion { $found } des Katalogs ist neuer als die unterstützte Version { $supported }
error-catalog-name-exists = Der Name { $name } wird hier schon verwendet
error-catalog-entry-not-found = Ordner oder Stichwort nicht im Katalog gefunden
error-catalog-inside-itself = Nichts kann in sich selbst verschoben werden
error-catalog-smart-folder = Ein intelligenter Ordner enthält nur die Fotos, die zu seiner Regel passen
error-catalog-project-nesting = Ein Projekt bleibt auf der obersten Ebene und kann nicht in einen Ordner verschoben werden
error-catalog-rule = Die Regel eines intelligenten Ordners kann nicht gelesen oder geschrieben werden: { $technical-details }
error-catalog-invalid-keyword = Ein Stichwort braucht einen Namen ohne /
error-catalog-damaged = Der Katalog ist beschädigt: { $technical-details }
error-catalog-invalid-comment = Ungültiger Kommentar: { $technical-details }
error-catalog-edits-serialization = Bearbeitungen können nicht gelesen oder geschrieben werden: { $technical-details }
error-catalog-edits-unsupported-edit-version = Bearbeitungen können nicht gelesen oder geschrieben werden: Sie verwenden die Formatversion { $found }, aber diese App unterstützt höchstens { $supported }
error-catalog-edits-unsupported-capture-time-version = Bearbeitungen können nicht gelesen oder geschrieben werden: Die Angaben zur Aufnahmezeit verwenden Version { $found }, aber diese App unterstützt { $supported }
error-catalog-edits-invalid-capture-time-details = Bearbeitungen können nicht gelesen oder geschrieben werden: Ungültige Angaben zur Aufnahmezeit: { $technical-details }

# UI-displayed CoreError variants arriving through ServiceError::Template(CoreError).
# These messages bake in the "The template cannot be used: " wrapper prefix.
# Only Serialization and UnsupportedEditVersion have verified mapper-routed UI
# paths (layer_templates.rs:339, :429, :492); all other inner variants keep the
# raw fallback.
error-template-serialization = Die Vorlage kann nicht verwendet werden: { $technical-details }
error-template-unsupported-edit-version = Die Vorlage kann nicht verwendet werden: Ihre Bearbeitungen verwenden die Formatversion { $found }, aber diese App unterstützt höchstens { $supported }

# UI-displayed PeopleError variants. PeopleError has a single variant,
# Model(String): the outer structure maps here and { $technical-details } is
# the raw, untranslated payload string, identified as technical details and
# never claimed as translated. Only variants with a verified mapper-routed UI
# display path are mapped (develop/people_tool.rs:261,
# develop/repair_search.rs:332, develop/area_tools.rs:428,
# develop/layer_templates.rs:460, all via show_task_error); the services-side
# batch template path (develop/layer_template.rs:832-834) is log-only and
# stays raw.
error-people-model = Die Suche im Foto ist fehlgeschlagen: { $technical-details }

# Enlargement and progress of prints. "Print" is the module that puts photos on
# pages, for a printer or a PDF file. Paths and printer names are values.
print-enlarge = Mit KI vergrößern
print-enlarge-hint = Fotos mit weniger Pixeln als ihr Druck erhalten neue Details durch ein Netz auf diesem Computer, bis zur vierfachen Breite. Das dauert pro Foto mit Grafikkarte Sekunden, ohne Grafikkarte Minuten. Die Vorschau zeigt es nicht
print-enlarge-count =
    { $count ->
        [one] Vergrößert { $count } Foto
       *[other] Vergrößert { $count } Fotos
    }
print-enlarge-none = Alle Fotos haben genug Pixel für diesen Druck
print-progress-photo = Foto { $current } von { $total }
print-progress-photo-part = Foto { $current } von { $total }, { $percent } %
print-progress-pages = Seiten werden vorbereitet
print-cancel = Abbrechen
print-cancel-hint = Beenden, ohne zu drucken oder eine Datei zu schreiben

# A button in the status bar. It stops preparing the current print.
print-stop = Druck stoppen
print-stopping = Wird gestoppt…
status-print-saved = Gespeichert unter { $path }
status-print-sent = An { $printer } gesendet
status-print-stopped = Der Druck wurde gestoppt
error-print = Der Druck ist fehlgeschlagen: { $technical-details }
error-printer-list = Die Drucker konnten nicht aufgelistet werden: { $technical-details }

# The question when the app is closed while a print is prepared.
closing-print-title = Ein Druck wird noch vorbereitet
closing-print-waiting = Lumenark wird nach dem Druck beendet
closing-print-hint = Wenn Sie jetzt stoppen, wird nichts gedruckt oder gespeichert.

# Backup, restore, add-on reports, and Backup-owned closing dialogs. Paths,
# filenames, backup/add-on names, timestamps, and diagnostics are raw values.
backup-window-title = Katalogsicherungen
backup-contents = Eine Sicherung enthält Ihre Bibliothek, alle Bearbeitungen, Vorgaben und Einstellungen, außerdem importierte Looks, Kamera- und Objektivprofile, Plugins, Logos für Wasserzeichen und die von Ihnen gewählten Farbprofile, aber nicht die Fotos selbst.
backup-file-filter-catalogs = Kataloge

# { $interval } is a stable BackupInterval key.
backup-interval-name =
    { $interval ->
        [always] Jedes Mal
        [daily] Einmal am Tag
        [weekly] Einmal in der Woche
       *[never] Nie
    }
backup-interval-hint = Nur, wenn sich seit der letzten Sicherung etwas geändert hat

# { $kind } is a stable BackupKind key.
backup-kind-name =
    { $kind ->
        [on-exit] Beim Beenden
        [manual] Manuell
        [before-restore] Vor dem Wiederherstellen
       *[before-update] Vor einem Update
    }

# { $kind } is a stable AddOnKind key.
backup-add-on-kind-name =
    { $kind ->
        [look] Look
        [camera-profile] Kameraprofil
       *[plugin] Plugin
    }

# { $size } is the raw numeric readout, formatted before localization.
backup-size-kilobytes = { $size } KB
backup-size-megabytes = { $size } MB
backup-ask-when-closing = Beim Beenden fragen
backup-ask-me = Nachfragen
backup-and-keep = und behalten:
backup-keep-hint = Ältere werden gelöscht, außer denen, die Sie hier erstellen
backup-folder-button = Ordner…
backup-folder-hint = Wählen Sie einen auf einem anderen Laufwerk, falls dieses ausfällt
backup-default-folder = Standard
backup-back-up-now = Jetzt sichern
backup-no-backups = Keine Sicherungen in diesem Ordner.
backup-restore-button = Wiederherstellen…
backup-restore-from-file = Aus Datei wiederherstellen…
backup-restore-from-file-hint = Zum Beispiel nach dem Umzug auf einen anderen Computer
backup-restore-page-button = Sicherung wiederherstellen…
backup-progress = Katalog wird gesichert…
backup-restoring-progress = Katalog wird wiederhergestellt…
backup-update-progress = Bibliothek wird vor der Aktualisierung gesichert…
backup-status-backed-up = Gesichert unter { $path }
backup-status-updated = Die Bibliothek wurde für diese Version aktualisiert. Eine Sicherung liegt unter { $path }
backup-close-hub-recovery = Speichern Sie den Wiederherstellungscode des Hubs, bevor Sie Lumenark beenden
backup-catalog-restore-hint = Stellen Sie eine Sicherung wieder her, um fortzufahren. Ein beschädigter Katalog bleibt erhalten.

# Error messages use stable structured-kind keys. The raw branch is an
# unstructured diagnostic and remains verbatim technical details. Path,
# version, and diagnostic arguments are raw values, never translated prose.
backup-error-update =
    { $kind ->
        [restore-from-itself] Diese Datei ist der Katalog selbst. Wählen Sie eine Sicherung
        [backup-missing] Die Sicherung ist verschwunden: { $path }
        [damaged-copy] Die Kopie weicht von der Originaldatei ab
        [catalog-unsupported-version] Die Schemaversion { $found } des Katalogs ist neuer als die unterstützte Version { $supported }
        [catalog-not-found] Unter diesem Pfad gibt es keinen Katalog: { $path }
        [catalog-in-use] Der Katalog wird gerade verwendet
        [catalog-damaged] Der Katalog ist beschädigt: { $technical-details }
       *[raw] { $technical-details }
    }
backup-error-closing =
    { $kind ->
        [restore-from-itself] Diese Datei ist der Katalog selbst. Wählen Sie eine Sicherung
        [backup-missing] Die Sicherung ist verschwunden: { $path }
        [damaged-copy] Die Kopie weicht von der Originaldatei ab
        [catalog-unsupported-version] Die Schemaversion { $found } des Katalogs ist neuer als die unterstützte Version { $supported }
        [catalog-not-found] Unter diesem Pfad gibt es keinen Katalog: { $path }
        [catalog-in-use] Der Katalog wird gerade verwendet
        [catalog-damaged] Der Katalog ist beschädigt: { $technical-details }
       *[raw] { $technical-details }
    }
backup-error-create =
    Der Katalog konnte nicht gesichert werden: { $kind ->
        [restore-from-itself] Diese Datei ist der Katalog selbst. Wählen Sie eine Sicherung
        [backup-missing] Die Sicherung ist verschwunden: { $path }
        [damaged-copy] Die Kopie weicht von der Originaldatei ab
        [catalog-unsupported-version] Die Schemaversion { $found } des Katalogs ist neuer als die unterstützte Version { $supported }
        [catalog-not-found] Unter diesem Pfad gibt es keinen Katalog: { $path }
        [catalog-in-use] Der Katalog wird gerade verwendet
        [catalog-damaged] Der Katalog ist beschädigt: { $technical-details }
       *[raw] { $technical-details }
    }
backup-error-list =
    Der Sicherungsordner konnte nicht gelesen werden: { $kind ->
        [restore-from-itself] Diese Datei ist der Katalog selbst. Wählen Sie eine Sicherung
        [backup-missing] Die Sicherung ist verschwunden: { $path }
        [damaged-copy] Die Kopie weicht von der Originaldatei ab
        [catalog-unsupported-version] Die Schemaversion { $found } des Katalogs ist neuer als die unterstützte Version { $supported }
        [catalog-not-found] Unter diesem Pfad gibt es keinen Katalog: { $path }
        [catalog-in-use] Der Katalog wird gerade verwendet
        [catalog-damaged] Der Katalog ist beschädigt: { $technical-details }
       *[raw] { $technical-details }
    }
backup-error-restore =
    Der Katalog wurde nicht wiederhergestellt: { $kind ->
        [restore-from-itself] Diese Datei ist der Katalog selbst. Wählen Sie eine Sicherung
        [backup-missing] Die Sicherung ist verschwunden: { $path }
        [damaged-copy] Die Kopie weicht von der Originaldatei ab
        [catalog-unsupported-version] Die Schemaversion { $found } des Katalogs ist neuer als die unterstützte Version { $supported }
        [catalog-not-found] Unter diesem Pfad gibt es keinen Katalog: { $path }
        [catalog-in-use] Der Katalog wird gerade verwendet
        [catalog-damaged] Der Katalog ist beschädigt: { $technical-details }
       *[raw] { $technical-details }
    }
backup-catalog-open-status =
    Katalog nicht verfügbar, Bearbeitungen werden nicht gespeichert: { $kind ->
        [restore-from-itself] Diese Datei ist der Katalog selbst. Wählen Sie eine Sicherung
        [backup-missing] Die Sicherung ist verschwunden: { $path }
        [damaged-copy] Die Kopie weicht von der Originaldatei ab
        [catalog-unsupported-version] Die Schemaversion { $found } des Katalogs ist neuer als die unterstützte Version { $supported }
        [catalog-not-found] Unter diesem Pfad gibt es keinen Katalog: { $path }
        [catalog-in-use] Der Katalog wird gerade verwendet
        [catalog-damaged] Der Katalog ist beschädigt: { $technical-details }
       *[raw] { $technical-details }
    }
backup-catalog-open-problem =
    Der Katalog kann nicht geöffnet werden: { $kind ->
        [restore-from-itself] Diese Datei ist der Katalog selbst. Wählen Sie eine Sicherung
        [backup-missing] Die Sicherung ist verschwunden: { $path }
        [damaged-copy] Die Kopie weicht von der Originaldatei ab
        [catalog-unsupported-version] Die Schemaversion { $found } des Katalogs ist neuer als die unterstützte Version { $supported }
        [catalog-not-found] Unter diesem Pfad gibt es keinen Katalog: { $path }
        [catalog-in-use] Der Katalog wird gerade verwendet
        [catalog-damaged] Der Katalog ist beschädigt: { $technical-details }
       *[raw] { $technical-details }
    }
closing-backup-question = Katalog vor dem Beenden sichern?
closing-backup-accept = Sichern und beenden
closing-backup-without = Ohne Sicherung beenden
closing-backup-failed-title = Der Katalog wurde nicht gesichert
closing-backup-close-anyway = Trotzdem beenden
closing-export-title = Es werden noch Fotos exportiert
closing-export-waiting-current = Lumenark wird nach dem aktuellen Foto beendet
closing-export-waiting = Lumenark wird nach dem Export beendet
closing-export-hint = Wenn Sie jetzt stoppen, können Sie beim nächsten Mal mit dem Rest fortfahren.
closing-work-finish = Fertigstellen, dann beenden
closing-work-stop = Stoppen und beenden
closing-work-cancel-hint = Nicht beenden
updating-failed-title = Die Bibliothek wurde nicht gesichert
updating-warning = Diese Version von Lumenark muss Ihre Bibliothek aktualisieren. Ältere Versionen können sie danach nicht mehr öffnen, und ohne Sicherung können Sie nicht zurück.
updating-continue = Ohne Sicherung aktualisieren
updating-close = Lumenark beenden

# { $name } is a raw chosen filename; { $time } is a raw formatted timestamp.
backup-restore-file-question = { $name } wiederherstellen?
backup-restore-list-question = Die Sicherung vom { $time } wiederherstellen?
backup-restore-question-text = Die Bibliothek und alle Bearbeitungen werden auf den damaligen Stand zurückgesetzt. Spätere Änderungen gehen verloren, außer Sie stellen die Sicherung wieder her, die jetzt erstellt wird. Fotodateien ändern sich nicht. Der Importverlauf wird geleert, auch von noch nicht beendeten Importen.
backup-restore-accept = Wiederherstellen
backup-restore-with-settings = Auch Einstellungen und Vorgaben wiederherstellen
backup-restore-with-settings-hint = Fügt auch fehlende Farbprofile (ICC) hinzu. Die Einstellungen der Sicherungen bleiben unverändert
backup-restore-adds-missing = Fehlende Looks, Kameraprofile, Plugins und Logos werden immer hinzugefügt.

# One complete message owns all restore-report punctuation and word order.
# Presence keys are stable: zero/nonzero, missing/other, and none/present.
# { $count } and { $added } are numeric plural operands. { $added } is only an
# aggregate count: these legacy aggregate branches do not claim per-kind counts.
# { $damaged } is a raw path; { $problem } is rendered from its own stable status.
backup-restore-result =
    Katalog wiederhergestellt, mit { $count ->
        [one] { $count } Foto
       *[other] { $count } Fotos
    }{ $damaged-kind ->
        [zero] { "" }
       *[nonzero] . Der beschädigte liegt unter { $damaged }
    }{ $settings-kind ->
        [missing] . Die Sicherung enthält keine Einstellungen und Vorgaben
       *[other] { "" }
    }{ $problem-kind ->
        [none] { "" }
       *[present] . { $problem }
    }{ $added-kind ->
        [zero] { "" }
       *[nonzero] . Hinzugefügt: { $added ->
                [one] { $added } Look, Profil, Plugin oder Logo
               *[other] { $added } Looks, Profile, Plugins oder Logos
            }
    }
backup-settings-restore-failed = Die Einstellungen und Vorgaben wurden nicht wiederhergestellt: { $technical-details }
backup-add-ons-title = Einige Fotos können anders aussehen
backup-add-ons-missing-label = Fotos verwenden diese, aber sie sind nicht auf diesem Computer:
backup-add-ons-missing-help = Importieren Sie Looks und Kameraprofile unter „Looks“ in „Entwickeln“, und installieren Sie Plugins in den Einstellungen. Die Fotos behalten ihre Bearbeitungen und sehen danach wieder aus wie vorher.
backup-add-ons-failed-label = Diese sind in der Sicherung beschädigt oder konnten nicht gespeichert werden:
backup-add-ons-other-versions-label = Diese Plugins sind in einer anderen Version installiert, die beibehalten wurde:
backup-add-on-failure-look-list = die Liste der Looks
backup-add-on-failure-plugin-disabled-list = die Liste der ausgeschalteten Plugins

# Raw names and freshly rendered stable failure descriptions use these complete
# list messages. The recursive `rest` value is never cached.
backup-add-on-list-one = { $name }
backup-add-on-list-two = { $first }, { $second }
backup-add-on-list-many = { $first }, { $rest }

# Shared with the parent Import session; integration keeps one copy of each.
# { $technical-details } is a raw, untranslated diagnostic, identified as
# technical details and never claimed as translated.
technical-details = Technische Details: { $technical-details }

# One foreign develop field issue. { $property } and { $value } are raw,
# untranslated values. { $kind } is a stable app-side key. { $value-kind } is
# "zero" without a value and "nonzero" with one; the punctuation is in
# placeables so no quotation marks render literally.
develop-field-issue =
    { $property }: { $kind ->
        [invalid-value] ungültiger Wert
        [out-of-range] außerhalb des unterstützten Bereichs
        [duplicate-property] doppelte Eigenschaft
        [unsupported-process-version] nicht unterstützte Prozessversion
        [missing-process-version] Prozessversion fehlt
        [conflicting-settings] widersprüchliche Einstellungen
        [native-graph-present] die eigenen Bearbeitungen von Lumenark haben Vorrang
        [catalog-conflict] Bearbeitungen im Katalog müssen ausdrücklich bestätigt werden
       *[unsupported-field] nicht unterstütztes Entwicklungsfeld
    }{ $value-kind ->
        [zero] { "" }
       *[nonzero] { " (" }{ $value }{ ")" }
    }

# Shared count messages; integration keeps one copy of each. Photo-only counts
# use status-photo-count above.
status-video-count =
    { $count ->
        [one] { $count } Video
       *[other] { $count } Videos
    }
status-photo-and-video-count =
    { $photos ->
        [one] { $photos } Foto
       *[other] { $photos } Fotos
    } und { $videos ->
        [one] { $videos } Video
       *[other] { $videos } Videos
    }

# Generic action labels shared by several Library dialogs.
action-save = Speichern
action-add = Hinzufügen
action-delete = Löschen
action-edit = Bearbeiten
action-remove = Entfernen
action-replace = Ersetzen
action-rename = Umbenennen
action-change = Ändern
action-stop = Stoppen
action-merge = Zusammenfügen
library-stopping = Wird gestoppt…

# Library module: the view, grid, loupe, and compare. Filenames, paths, and
# raw diagnostics are values, not translated fragments.
library-error-read = Die Bibliothek konnte nicht gelesen werden: { $technical-details }
library-error-change = Die Bibliothek konnte nicht geändert werden: { $technical-details }
library-status-opening-video = { $filename } wird im Videoplayer geöffnet…
library-status-removed-from-folder =
    Aus dem Ordner entfernt: { $count ->
        [one] { $count } Foto
       *[other] { $count } Fotos
    }
library-status-keyword-removed =
    Stichwort entfernt: { $count ->
        [one] { $count } Foto
       *[other] { $count } Fotos
    }
library-not-available = Die Bibliothek ist nicht verfügbar. Sie können trotzdem einzelne Fotos öffnen.
library-open-photo = Foto öffnen…
library-no-match = Kein Foto entspricht dem Filter.
library-no-photos-here = Hier sind keine Fotos. Ziehen Sie welche auf einen Ordner, um sie hinzuzufügen.
library-empty = Ihre Bibliothek ist leer
library-import-photos = Fotos importieren…
library-copy-badge = Kopie { $variant }
library-new-feedback-badge = 💬 { $count } neu
library-missing = Fehlt
library-open = Öffnen
library-export = Exportieren…
library-export-hint = Die ausgewählten Fotos exportieren
library-edits-menu = Bearbeitungen
library-edits-menu-hint = Bearbeitungen kopieren und einfügen, Vorgaben verwenden oder zurücksetzen
library-folders-menu = Ordner
library-change-capture-time = Aufnahmezeit ändern…
library-change-capture-time-hint = Falls die Uhr der Kamera falsch ging
library-remove-from-library = Aus der Bibliothek entfernen…
library-delete-from-disk = ⚠ Vom Datenträger löschen…
library-delete-from-disk-hint = Originale, XMP-Begleitdateien und zugehörige RAW+JPEG-Dateien in den Papierkorb des Systems verschieben. Das entfernt die Fotos nicht nur aus dem Katalog
library-open-hint-video = Dieses Video im Standardplayer des Systems abspielen
library-open-hint-awaited = Vorschau dieses Fotos anzeigen
library-open-hint-edit = Dieses Foto bearbeiten
library-no-preview = Keine Vorschau
library-missing-codec-heic =
    { $os ->
        [linux] HEIC-Fotos benötigen libheif mit einem Decoder für HEVC. Installieren Sie unter Fedora libheif-freeworld aus RPM Fusion, unter Ubuntu und Debian libheif1 und libheif-plugin-libde265. Starten Sie danach die App neu
        [windows] HEIC-Fotos benötigen „HEIF-Bilderweiterungen“ und „HEVC-Videoerweiterungen“ aus dem Microsoft Store. Starten Sie danach die App neu
        [macos] HEIC-Fotos benötigen einen HEVC-Decoder des Systems. Starten Sie danach die App neu
       *[other] HEIC-Fotos können auf diesem System nicht geöffnet werden
    }
library-missing-codec-avif =
    { $os ->
        [linux] AVIF-Fotos benötigen libheif mit einem AV1-Decoder. Installieren Sie libheif und sein Plugin für AV1 (die Paketnamen hängen von der Distribution ab). Starten Sie danach die App neu
       *[other] AVIF-Fotos benötigen libheif mit einem AV1-Decoder. Installieren Sie beides, und starten Sie danach die App neu
    }
library-missing-codec-jxl =
    { $os ->
        [linux] JPEG-XL-Fotos benötigen libjxl. Installieren Sie unter Fedora libjxl, unter Ubuntu und Debian libjxl0.7 oder libjxl0.11. Starten Sie danach die App neu
       *[other] JPEG-XL-Fotos benötigen libjxl. Installieren Sie die Bibliothek für Ihr Betriebssystem, unter macOS zum Beispiel mit Homebrew. Starten Sie danach die App neu
    }
library-missing-codec-webp-decode =
    { $os ->
        [linux] WebP-Fotos benötigen libwebp. Installieren Sie unter Fedora libwebp, unter Ubuntu und Debian libwebp7. Starten Sie danach die App neu
       *[other] WebP-Fotos benötigen libwebp. Installieren Sie die Bibliothek für Ihr Betriebssystem, unter macOS zum Beispiel mit Homebrew. Starten Sie danach die App neu
    }
library-missing-codec-webp-export =
    { $os ->
        [linux] Der WebP-Export benötigt libwebp und libwebpmux. Installieren Sie unter Fedora libwebp, unter Ubuntu und Debian libwebp7 und libwebpmux3. Starten Sie danach die App neu
       *[other] Der WebP-Export benötigt libwebp und libwebpmux. Installieren Sie beide Bibliotheken für Ihr Betriebssystem, unter macOS zum Beispiel mit Homebrew. Starten Sie danach die App neu
    }
library-not-for-videos = Das geht nur mit Fotos. Doppelklicken Sie auf ein Video, um es abzuspielen
library-back-to-grid = Zurück zum Raster (Esc)
library-no-reference-photo = Kein Referenzfoto
library-loading = Wird geladen…
library-reference = Referenz
library-candidate = Kandidat
library-previous-candidate = Vorheriger Kandidat (Pfeiltaste links)
library-next-candidate = Nächster Kandidat (Pfeiltaste rechts)
library-right-filename = Rechts: { $filename }
library-no-photo-selected = Kein Foto ausgewählt
library-back-to-grid-button = Zurück zum Raster
library-previous-photo = Vorheriges Foto (Pfeiltaste links)
library-next-photo = Nächstes Foto (Pfeiltaste rechts)
library-position-of = { $position } von { $total }
library-grid = Raster
library-error-compare-preview = Die Vergleichsvorschau konnte nicht aktualisiert werden: { $technical-details }
library-error-preview-update = Die Vorschau konnte nicht aktualisiert werden: { $technical-details }

# Library sidebar: places, folder and keyword trees, and their menus. Node
# names are user content and stay raw. { $shared } is "yes" or "no".
library-watch-folder = Ordner überwachen…
library-watch-folder-hint = Neue Fotos importieren, sobald sie in einem Ordner erscheinen, zum Beispiel beim Fotografieren mit verbundener Kamera
library-find-similar = Ähnliche Fotos suchen…
library-find-similar-hint = Vergleicht das Aussehen der gerade angezeigten Fotos, um zum Beispiel kleinere Kopien zu finden. Dafür wird jedes Foto einmal gelesen, was lange dauern kann, aber nichts ändert sich, bis Sie entscheiden
library-all-photos = Alle Fotos
library-unsorted = In keinem Ordner
library-projects = Projekte
library-folders = Ordner
library-keywords = Stichwörter
library-projects-empty = Erstellen Sie ein Projekt, um zusammengehörige Arbeiten zu bündeln.
library-folders-empty = Erstellen Sie einen Ordner, und ziehen Sie Fotos darauf.
library-keywords-empty = Wählen Sie Fotos aus, um ihnen Stichwörter zu geben.
library-project-settings-title = Projekteinstellungen
library-default-develop-preset = Standardvorgabe zum Entwickeln
library-default-develop-preset-hint = Wird angewendet, wenn ein Foto ohne Bearbeitungen in diesem Projekt geöffnet wird
library-export-preset = Exportvorgabe
library-export-preset-hint = Wird angewendet, wenn Fotos dieses Projekts exportiert werden
library-project-disk-folder = Ordner auf dem Datenträger
library-project-disk-folder-hint = Für die Dateien dieses Projekts, etwa neue Fotos und Exporte. Vorhandene Dateien bleiben, wo sie sind
library-project-disk-folder-none = Keiner. Wählen Sie einen Ordner, oder geben Sie seinen Pfad ein
library-project-disk-folder-note = Er enthält nur Dateien. Bearbeitungen, Bewertungen und Stichwörter bleiben in der Bibliothek und sind daher in einer Kopie des Ordners nicht enthalten.
library-project-originals-name = Unterordner für neue Fotos
library-project-exports-name = Unterordner für Exporte
library-project-folder-used = Dieser Ordner gehört zum Projekt „{ $project }“, liegt in dessen Ordner oder enthält ihn. Wählen Sie einen anderen.
library-project-folder-names = Die Unterordner brauchen zwei verschiedene Namen ohne Zeichen wie / oder :
library-project-folder-missing = Diesen Ordner und den übergeordneten gibt es nicht, oder ihr Laufwerk ist nicht verbunden.
library-project-folder-relative = Geben Sie den vollständigen Pfad des Ordners ein.
library-project-folder-on-camera = Dieser Ordner liegt auf einer Kamera oder Speicherkarte. Wählen Sie einen auf diesem Computer oder einem anderen Laufwerk.
library-project-folder-failed = Der Ordner konnte nicht erstellt werden: { $technical-details }
library-project-folder-lost = Der Ordner dieses Projekts ist nicht da. Vielleicht ist sein Laufwerk nicht verbunden. Wurde er verschoben oder umbenannt, wählen Sie seinen neuen Platz und speichern Sie: Fotos mit demselben Inhalt werden dort wiedergefunden.
library-project-all-inside = Alle Fotos dieses Projekts liegen darin
library-project-elsewhere = { $count } von { $total } Fotos liegen woanders
library-show-them = Anzeigen
library-only-elsewhere = Es werden nur Fotos außerhalb des Projektordners auf dem Datenträger angezeigt
library-show-all-again = Alle anzeigen
library-status-already-in = Bereits in { $name }
library-status-added-to =
    { $count ->
        [one] { $count } Foto
       *[other] { $count } Fotos
    } zu { $name } hinzugefügt
library-delete-smart-folder-title = Den intelligenten Ordner { $name } löschen?
library-delete-smart-folder-text =
    { $shared ->
        [yes] Alle Fotos bleiben in der Bibliothek. Er wird hier nicht mehr synchronisiert, bleibt aber im Hub und auf anderen Computern. Sie können das rückgängig machen, bis Sie Lumenark beenden.
       *[no] Alle Fotos bleiben in der Bibliothek. Sie können das rückgängig machen, bis Sie Lumenark beenden.
    }
library-delete-folder-title = Den Ordner { $name } löschen?
library-delete-folder-text =
    { $shared ->
        [yes] Seine Unterordner werden ebenfalls gelöscht. Alle Fotos bleiben in der Bibliothek. Er wird hier nicht mehr synchronisiert, bleibt aber im Hub und auf anderen Computern. Sie können das rückgängig machen, bis Sie Lumenark beenden.
       *[no] Seine Unterordner werden ebenfalls gelöscht. Alle Fotos bleiben in der Bibliothek. Sie können das rückgängig machen, bis Sie Lumenark beenden.
    }
library-delete-keyword-title = Das Stichwort { $name } löschen?
library-delete-keyword-text = Es wird mit den darin enthaltenen Stichwörtern von allen Fotos entfernt. Die Fotos bleiben in der Bibliothek. Sie können das rückgängig machen, bis Sie Lumenark beenden.
library-folders-hint = Ordner gibt es nur in Lumenark. Ein Foto kann in mehreren sein, und seine Datei wird nie verschoben
library-keywords-hint = Ein Foto mit einem Stichwort wird auch über die übergeordneten Stichwörter gefunden
library-header-menu-hint = Ändern, was unten ausgewählt ist
library-header-menu-disabled-hint = Wählen Sie zuerst unten etwas aus
library-new-folder-hint = Neuer Ordner
library-new-keyword-hint = Neues Stichwort
library-shared-project-locked = Sie dürfen dieses geteilte Projekt nicht ändern
library-shared-project-menu = Geteiltes Projekt…
library-invite-members = Einladen und Mitglieder…
library-members = Mitglieder…
library-sync-now = Jetzt synchronisieren
library-stop-sharing = Nicht mehr teilen…
library-leave = Verlassen…
library-share = Teilen…
library-edit-rule = Regel bearbeiten
library-project-settings-menu = Projekteinstellungen…
library-import-into-folder = In Ordner importieren…
library-new-subfolder = Neuer Unterordner
library-new-keyword-inside = Neues Stichwort darin
library-move-to = Verschieben nach
library-top-level = Oberste Ebene
library-merge-into = Zusammenführen mit
library-merge-into-hint = Dieses Stichwort bei allen Fotos durch ein anderes ersetzen
library-delete-menu = Löschen…
library-none-choice = — keine —

# Library filter bar and smart-folder rule editing. { $color } is a stable
# app-side key (the canonical catalog value), not translated data.
library-search-hint = Suchen
library-at-least = Mindestens
library-flag-picks = Favoriten
library-flag-none = Ohne Markierung
library-flag-rejects = Abgelehnte
library-flag-pick = Favorit
library-flag-reject = Abgelehnt
library-date-from = Von
library-date-to = bis
library-any-time = Beliebige Zeit
library-last-days = Letzte { $days } Tage
library-any-camera = Alle Kameras
library-any-lens = Alle Objektive
library-selected-cameras = { $count } Kameras
library-selected-lenses = { $count } Objektive
library-clear-filter = Filter löschen
library-sort-chosen = { $key } · { $direction }
library-sort-hint = Die Reihenfolge der Fotos, auch im Filmstreifen. Nach neuen Bewertungen oder Farben noch einmal wählen, um neu zu sortieren
library-sort-capture-time = Aufnahmezeit
library-sort-import-time = Importzeit
library-sort-file-name = Dateiname
library-sort-rating = Bewertung
library-sort-color-label = Farbmarkierung
library-sort-latest = Neueste zuerst
library-sort-oldest = Älteste zuerst
library-sort-a-to-z = A bis Z
library-sort-z-to-a = Z bis A
library-sort-highest = Höchste zuerst
library-sort-lowest = Niedrigste zuerst
library-sort-red = Rot zuerst
library-sort-magenta = Magenta zuerst
library-shown-selected = { $shown } von { $total } angezeigt, { $selected } ausgewählt
library-select-all = Alle auswählen
library-select-none = Auswahl aufheben
library-save-as-smart-folder = Als intelligenten Ordner speichern
library-save-as-smart-folder-hint = Ein Ordner, der immer die gerade angezeigten Fotos enthält und neue, die dazu passen
library-rule-of = Regel von { $name }:
library-rule-hint = Wählen Sie links einen Ordner oder ein Stichwort und oben einen Filter.
library-save-rule = Regel speichern
library-save-rule-disabled-hint = Ein intelligenter Ordner kann nicht auf einem anderen intelligenten Ordner beruhen
library-match-all = Alle
library-match-all-hint = Alle Bedingungen müssen erfüllt sein (UND)
library-match-any = Eine
library-match-any-hint = Mindestens eine Bedingung muss erfüllt sein (ODER)
library-photo-size-hint = Größe der Fotos
library-second-window-hint = Das ausgewählte Foto groß auf einem anderen Bildschirm anzeigen
library-second-window = Zweites Fenster
library-focus-mode-hint = Nur das Foto anzeigen, ohne Bereiche
library-focus-mode = Fokusmodus
library-select-photo-first = Wählen Sie zuerst ein Foto aus
library-compare = Vergleichen
library-compare-hint = Zwei Fotos nebeneinander vergleichen
library-loupe = Lupe
library-loupe-hint = Das ausgewählte Foto groß anzeigen
library-grid-hint = Fotos klein anzeigen
library-date-hint = Jahr-Monat-Tag
library-color-label =
    { $color ->
        [red] Rot
        [orange] Orange
        [yellow] Gelb
        [green] Grün
        [blue] Blau
        [purple] Violett
       *[magenta] Magenta
    }

# Library details panel. Keyword paths and file names are user content.
library-select-photo-hint = Wählen Sie ein Foto aus, um es zu bewerten oder zu Ordnern hinzuzufügen.
library-double-click-hint = Doppelklicken Sie auf ein Foto, um es zu bearbeiten, oder auf ein Video, um es abzuspielen.
library-edits-menu-button = Bearbeitungen ⏷
library-folders-menu-button = Ordner ⏷
library-shared-no-edit = Einige dieser Fotos aus geteilten Projekten dürfen Sie nicht bearbeiten.
library-suggest-keywords = Stichwörter vorschlagen
library-suggest-keywords-hint = Die KI sucht Stichwörter für die ausgewählten Fotos
library-file-missing = Die Datei fehlt
library-file = Datei
library-jpeg = JPEG
library-taken = Aufgenommen
library-size = Größe

# An example of a keyword below another one.
library-keyword-example-hint = Orte/Italien
library-keyword-remove-hint = { $path }{ "\u000A" }Zum Entfernen klicken
library-keyword-removable = { $name } ✖
library-keyword-removable-count = { $name } ({ $count }) ✖
library-new-folder-button = + Neuer Ordner
library-remove-from-folder = Aus diesem Ordner entfernen
library-remove-from-folder-hint = Das Foto bleibt in der Bibliothek und in seinen anderen Ordnern

# Library capture-time dialog. Dates, offsets, and zone names are raw values;
# EXIF and XMP are technical tokens.
library-capture-time-title =
    Aufnahmezeit von { $count ->
        [one] { $count } Foto
       *[other] { $count } Fotos
    } ändern
library-capture-time-originals-stay = Die Originaldateien bleiben unverändert.
library-capture-time-local-unchanged = Datum und Uhrzeit vor Ort bleiben unverändert.
library-unknown = Unbekannt
library-new-utc-offset = Neuer UTC-Versatz: { $offset }
library-capture-time-restore-original = Den Wert der Originaldatei mit Versatz und Zeitzone wiederherstellen.
library-capture-time-offset-error = Geben Sie einen Versatz wie +02:00 oder -05:30 ein, oder lassen Sie das Feld leer
library-capture-time-exact-error = Geben Sie Datum und Uhrzeit ein, zum Beispiel 2025-12-31 18:30:00
library-reset-to-original = Auf Original zurücksetzen
library-move-by-amount = Verschieben um
library-move-by-amount-hint = Zum Beispiel nach einer Reise mit falscher Zeitzone
library-later = Später
library-earlier = Früher
library-days = Tage
library-hours = Stunden
library-minutes = Minuten
library-seconds = Sekunden
library-exact-time-of-photo = Genaue Zeit eines Fotos eingeben
library-exact-time-hint = Zum Beispiel von einer Uhr im Foto oder aus einer anderen Kamera
library-others-move-same = Die übrigen verschieben sich um denselben Betrag.
library-year-month-day-hours-minutes = Jahr-Monat-Tag Stunden:Minuten
library-change-utc-offset = UTC-Versatz ändern
library-change-utc-offset-hint = Zum Beispiel +02:00 oder -05:30. Benannte Zeitzonen werden nicht umgerechnet.
library-offset-empty-hint = Lassen Sie das Feld leer, wenn der Versatz unbekannt ist. Die Zeiten vor Ort bleiben unverändert.
library-same-offset-all = Alle ausgewählten Fotos erhalten denselben Versatz.
library-previous-photo-hint = Vorheriges Foto
library-next-photo-hint = Nächstes Foto
library-photo = Foto
library-now = Jetzt
library-new = Neu
library-stays-as-it-is = Bleibt unverändert
library-and-more = Und { $count } weitere
library-no-time-to-change =
    Ohne Aufnahmezeit und daher unverändert: { $count ->
        [one] { $count } Foto
       *[other] { $count } Fotos
    }
library-status-capture-time-changed =
    Aufnahmezeit geändert: { $count ->
        [one] { $count } Foto
       *[other] { $count } Fotos
    }
library-status-capture-time-offset-changed =
    Versatz der Aufnahmezeit geändert: { $count ->
        [one] { $count } Foto
       *[other] { $count } Fotos
    }
library-status-capture-time-reset =
    Aufnahmezeit zurückgesetzt: { $count ->
        [one] { $count } Foto
       *[other] { $count } Fotos
    }

# The capture-time description is one complete message: the catalog controls
# the wording, punctuation, separators, and order. { $time }, { $offset }, and
# { $zone } are raw formatted values and stay verbatim; { $suffix-kind } and
# { $provenance-kind } are stable select keys computed from the actual optional
# values, never display text. EXIF and XMP are raw technical tokens.
library-capture-time-description =
    { $suffix-kind ->
        [none] { $time }
        [offset] { $time } — { $offset }
        [zone] { $time } — { $zone }
        [offset-zone] { $time } — { $offset }, { $zone }
        [provenance]
            { $time } — { $provenance-kind ->
                [none] { "" }
                [exif] EXIF
                [xmp] XMP
                [estimated] aus dem Änderungsdatum der Datei geschätzt
                [edited] bearbeitet
               *[legacy] aus früherer Version
            }
        [offset-provenance]
            { $time } — { $offset }, { $provenance-kind ->
                [none] { "" }
                [exif] EXIF
                [xmp] XMP
                [estimated] aus dem Änderungsdatum der Datei geschätzt
                [edited] bearbeitet
               *[legacy] aus früherer Version
            }
        [zone-provenance]
            { $time } — { $zone }, { $provenance-kind ->
                [none] { "" }
                [exif] EXIF
                [xmp] XMP
                [estimated] aus dem Änderungsdatum der Datei geschätzt
                [edited] bearbeitet
               *[legacy] aus früherer Version
            }
       *[offset-zone-provenance]
            { $time } — { $offset }, { $zone }, { $provenance-kind ->
                [none] { "" }
                [exif] EXIF
                [xmp] XMP
                [estimated] aus dem Änderungsdatum der Datei geschätzt
                [edited] bearbeitet
               *[legacy] aus früherer Version
            }
    }

# Library comment thread. Author names and comment bodies are user content.
library-comments = Kommentare
library-comments-multiple = Kommentare werden für jedes Foto einzeln bearbeitet. Wählen Sie ein Foto aus, um seine Kommentare zu lesen und zu schreiben.
library-comments-video = Videos haben in dieser Version keine Kommentare.
library-no-comments-yet = Noch keine Kommentare.
library-comment-signed-hint = Neue Kommentare sind mit „{ $author }“ unterzeichnet. Den Namen ändern Sie in den Einstellungen unter „Zusammenarbeit“.
library-write-comment = Kommentar schreiben
library-delete-comment-question = Diesen Kommentar löschen?
library-status-comment-added = Kommentar hinzugefügt
library-status-comment-saved = Kommentar gespeichert
library-status-comment-deleted = Kommentar gelöscht

# Library description and custom-field editors. { $field } and { $name } are
# stable keys or raw user content; custom field labels are user content.
library-description-field =
    { $field ->
        [title] Titel
        [caption] Beschreibung
        [creator] Urheber
       *[copyright] Copyright
    }
library-description-field-in-text =
    { $field ->
        [title] Titel
        [caption] Beschreibung
        [creator] Urheber
       *[copyright] Copyright
    }
library-gps-location-in-text = GPS-Position
library-custom-field = Eigenes Feld
library-custom-field-in-text = „{ $name }“
library-remove-field-hint = { $field } entfernen
library-status-description-changed =
    { $field-kind ->
        [fixed]
            { $field ->
                [title] Titel
                [caption] Beschreibung
                [creator] Urheber
                [location] GPS
               *[copyright] Copyright
            }
        [custom] { $name }
       *[custom-missing] Eigenes Feld
    } geändert: { $count ->
        [one] { $count } Foto
       *[other] { $count } Fotos
    }
library-remove-field-question =
    { $field } von { $count ->
        [one] { $count } Foto
       *[other] { $count } Fotos
    } entfernen?
library-replace-field-question =
    { $field } von { $count ->
        [one] { $count } Foto
       *[other] { $count } Fotos
    } ersetzen?
library-description-question-text = Einige davon haben schon einen Eintrag.
library-fill-creator-copyright = Urheber und Copyright ausfüllen
library-fill-creator-copyright-hint = Die Texte aus den Einstellungen verwenden, wo sie fehlen
library-status-creator-copyright-changed =
    Urheber und Copyright: { $count ->
        [one] { $count } Foto
       *[other] { $count } Fotos
    } geändert
library-custom-fields-button = Eigene Felder…
library-custom-fields-hint = Felder für andere Angaben hinzufügen, etwa einen Kunden oder eine Auftragsnummer
library-fill-in-menu = Ausfüllen ⏷
library-fill-in-hint = Eine Vorlage für eigene Felder verwenden, die noch leer sind
library-status-template-nothing = { $name }: Es gab nichts auszufüllen
library-status-template-changed =
    { $name }: { $count ->
        [one] { $count } Foto
       *[other] { $count } Fotos
    } geändert
library-error-gps-location = Das ist keine GPS-Position. Verwenden Sie Grad wie 48.505, 2.26
library-different-values = Verschiedene Werte
library-location-hint = Wie 48.505, 2.26
library-error-find-photos-without-metadata = Fotos ohne Metadaten konnten nicht gesucht werden: { $technical-details }
library-error-read-photos-metadata = Die Metadaten von Fotos konnten nicht gelesen werden: { $technical-details }
library-template-added-hint = Wird importierten Fotos ohne Urheber oder Copyright hinzugefügt.
library-your-name-hint = Ihr Name
library-copyright-hint = © { "{year}" } Ihr Name
library-year-hint = { "{year}" } ist das Jahr, in dem ein Foto aufgenommen wurde.

# Library photo merging. { $kind } and { $projection } are stable app-side
# keys; file names are raw values.
library-merge-to-hdr = Zu HDR zusammenfügen…
library-merge-to-hdr-hint = Erstellt ein Foto aus verschieden belichteten RAW-Fotos derselben Szene. Es hat Details in hellen und dunklen Bereichen und lässt sich wie ein RAW-Foto bearbeiten
library-merge-to-panorama = Zu Panorama zusammenfügen…
library-merge-to-panorama-hint = Erstellt ein breites Foto aus RAW-Fotos, die sich überlappen. Es lässt sich wie ein RAW-Foto bearbeiten
library-status-merge-wait = Warten Sie, bis die anderen Fotos zusammengefügt sind
library-status-merge-select-two = Wählen Sie mindestens zwei verschiedene Fotos aus
library-merge-title =
    { $count ->
        [one] { $count } Foto
       *[other] { $count } Fotos
    } zu { $kind ->
        [hdr] HDR
       *[panorama] einem Panorama
    } zusammenfügen
library-merge-saved-as = Es wird als DNG-Datei neben den Fotos gespeichert. Diese bleiben unverändert.
library-merge-problem-raw-only = Nur RAW-Fotos können zusammengefügt werden
library-merge-problem-too-many = Wählen Sie höchstens { $max } Fotos aus
library-merge-problem-cameras = Die Fotos stammen von verschiedenen Kameras
library-status-merging = Fotos werden zusammengefügt…
library-status-merging-stopped = Das Zusammenfügen wurde gestoppt
library-error-merge = Die Fotos konnten nicht zusammengefügt werden: { $technical-details }
library-merge-progress = Fotos werden zusammengefügt
library-hdr-description = Das neue Foto sieht aus wie das mit der mittleren Belichtung, behält aber Details in hellen und dunklen Bereichen. Verringern Sie unter „Entwickeln“ die Belichtung und hellen Sie die Tiefen auf, um sie sichtbar zu machen.
library-hdr-align = Fotos ausrichten
library-hdr-align-hint = Für Fotos, die ohne Stativ aufgenommen wurden
library-hdr-remove-movement = Bewegung entfernen
library-hdr-remove-movement-hint = Verwendet nur ein Foto, wo sich etwas bewegt hat, zum Beispiel Menschen oder Blätter
library-panorama-description = Die Fotos müssen sich überlappen, am besten um ein Drittel, und vom selben Ort aufgenommen sein. Die Reihenfolge ist egal.
library-projection = Projektion
library-projection-name =
    { $projection ->
        [automatic] Automatisch
        [perspective] Perspektivisch
        [cylinder] Zylinder
       *[sphere] Kugel
    }
library-projection-hint =
    { $projection ->
        [automatic] Wählt die Projektion danach, wie viel die Fotos zeigen
        [perspective] Alle geraden Linien bleiben gerade. Für schmale Ansichten
        [cylinder] Senkrechte Linien bleiben gerade. Für breite Ansichten
       *[sphere] Für breite und hohe Ansichten bis hin zum Rundumblick
    }
library-panorama-crop = Leere Ränder abschneiden
library-panorama-crop-hint = Die Ränder eines Panoramas sind nicht gerade. Ohne diese Option sind die Bereiche darum herum schwarz
library-status-merged =
    Zusammengefügt zu { $name }{ $not-aligned-kind ->
        [zero] { "" }
       *[nonzero]
            { ". " }{ $not-aligned ->
                [one] { $not-aligned } Foto konnte
               *[other] { $not-aligned } Fotos konnten
            } nicht ausgerichtet werden
    }

# Library missing-file search. Paths and reasons are raw values. { $state } is
# "stopped" or "finished"; the *-kind arguments are "zero" or "nonzero".
library-find-missing-file = Fehlende Datei suchen…
library-find-missing-file-hint = Wählen Sie, wo die Datei jetzt liegt. Andere fehlende Fotos, die auf dieselbe Weise verschoben wurden, werden ebenfalls gefunden
library-search-folder-button = Ordner nach fehlenden Dateien durchsuchen…
library-search-folder-hint = Sucht alle fehlenden Dateien der Bibliothek in einem Ordner und seinen Unterordnern, nach Name und Inhalt
library-missing-files = Fehlende Dateien: { $count }
library-missing-files-hint = Ihre Dateien wurden verschoben, umbenannt oder gelöscht, oder ihr Datenträger ist nicht verbunden
library-show-only-these = Nur diese anzeigen
library-status-wait-search-import = Warten Sie, bis die laufende Suche oder der Import beendet ist
library-status-looking-for-missing = Fehlende Dateien werden gesucht…
library-error-check-files = Die Dateien konnten nicht geprüft werden: { $technical-details }
library-error-no-file-found = Keine Datei wurde wiedergefunden: { $technical-details }
library-stop-search = Suche stoppen
library-progress-of = { $done } von { $total }
library-status-search-result =
    { $state ->
        [stopped] Suche gestoppt
       *[finished] Suche beendet
    }: { $found ->
        [one] { $found } Foto
       *[other] { $found } Fotos
    } wiedergefunden{ $companions-kind ->
        [zero] { "" }
       *[nonzero] { ", " }{ $companions } JPEG von RAW-Fotos
    }{ $missing-kind ->
        [zero] { "" }
       *[nonzero] { ", " }{ $missing } fehlen noch
    }{ $failed-kind ->
        [zero] { "" }
       *[nonzero] { ", " }{ $failed } nicht gelesen
    }{ $details-kind ->
        [zero] { "" }
       *[nonzero] { ": " }{ $technical-details }
    }
library-find-file-dialog-title = { $name } suchen
library-search-folder-dialog-title = Ordner nach fehlenden Dateien durchsuchen

# Library RAW+JPEG pairs.
library-combine-pairs = RAW und JPEG verbinden
library-combine-pairs-hint = Ausgewählte RAW- und JPEG- oder HEIC-Fotos mit demselben Namen werden zu einem Foto, wenn sie im selben Ordner liegen oder zur selben Zeit aufgenommen wurden. Die Dateien bleiben, wo sie sind
library-separate-pairs = RAW und JPEG trennen
library-separate-pairs-hint = Das JPEG wird ein eigenes Foto mit denselben Metadaten, aber ohne Bearbeitungen
library-error-find-pairs = Paare aus RAW und JPEG konnten nicht gesucht werden: { $technical-details }
library-status-pairs-not-combined-copies = Nicht verbunden, weil das JPEG virtuelle Kopien hat. Entfernen Sie diese zuerst
library-status-pairs-none-selected = Es sind keine RAW- und JPEG-Fotos mit demselben Namen ausgewählt
library-status-pairs-combined =
    RAW und JPEG verbunden: { $count ->
        [one] { $count } Foto
       *[other] { $count } Fotos
    }
library-error-combine-pairs = RAW und JPEG konnten nicht verbunden werden: { $technical-details }
library-pair-question-title =
    RAW und JPEG von { $count ->
        [one] { $count } Foto
       *[other] { $count } Fotos
    } verbinden?
library-pair-question-text = RAW- und JPEG-Foto haben verschiedene Bewertungen, Farben, Markierungen oder Texte, oder das JPEG hat Bearbeitungen. Welche möchten Sie behalten? Stichwörter und Ordner bleiben von beiden erhalten.
action-combine = Verbinden
library-pair-raw-choice = Die des RAW-Fotos
library-pair-raw-hint = Bearbeitungen des JPEG-Fotos werden gelöscht. Das lässt sich nicht rückgängig machen.
library-pair-jpeg-choice = Die des JPEG-Fotos
library-pair-jpeg-hint = Hat es Bearbeitungen, ersetzen sie die des RAW-Fotos, die im Verlauf bleiben. Auf einem RAW-Foto können sie anders aussehen.
library-error-separate-pairs = RAW und JPEG konnten nicht getrennt werden: { $technical-details }
library-status-pairs-separated =
    RAW und JPEG getrennt: { $count ->
        [one] { $count } Foto
       *[other] { $count } Fotos
    }{ $failed-kind ->
        [zero] { "" }
       *[nonzero] { ", " }{ $failed } fehlgeschlagen
    }{ $details-kind ->
        [zero] { "" }
       *[nonzero] { ": " }{ $technical-details }
    }

# Library similar-photo search and review. { $state } is "stopped", "no-new",
# "none", or "found"; { $choice } is "skip", "replace", or "keep-both"; the
# *-kind and sep-* arguments are stable app-side keys.
library-status-looking-for-similar = Ähnliche Fotos werden gesucht…
library-error-find-similar = Ähnliche Fotos konnten nicht gesucht werden: { $technical-details }
library-similar-photos-button =
    Ähnliche Fotos: { $count ->
        [one] { $count } Gruppe
       *[other] { $count } Gruppen
    }…
library-show-kept-button =
    { $count ->
        [one] { $count } früher behaltenes Foto
       *[other] { $count } früher behaltene Fotos
    } anzeigen…
library-show-kept-hint = Neu über ähnliche Fotos entscheiden, die Sie behalten wollten
library-similar-stop-hint = Bereits verglichene Fotos werden beim nächsten Mal nicht erneut gelesen
library-similar-progress-hint = Ähnliche Fotos werden gesucht
library-status-similar-found =
    { $state ->
        [stopped] Suche nach ähnlichen Fotos gestoppt. Die nächste macht dort weiter
        [no-new]
            Keine neuen ähnlichen Fotos unter { $count ->
                [one] { $count } Foto
               *[other] { $count } Fotos
            }
        [none]
            Keine ähnlichen Fotos unter { $count ->
                [one] { $count } Foto
               *[other] { $count } Fotos
            }
       *[found]
            { $groups ->
                [one] { $groups } Gruppe
               *[other] { $groups } Gruppen
            } ähnlicher Fotos unter { $count ->
                [one] { $count } Foto
               *[other] { $count } Fotos
            }
    }{ $kept-kind ->
        [zero] { "" }
       *[nonzero] { ", " }{ $kept } früher behalten
    }{ $left-out-kind ->
        [zero] { "" }
       *[nonzero] { ", " }{ $left-out } nicht vergleichbar
    }
library-similar-choice-name =
    { $choice ->
        [skip] Entfernen
        [replace] Ersetzen
       *[keep-both] Beide behalten
    }
library-similar-choice-description =
    { $choice ->
        [skip] Nur das linke Foto behalten
        [replace] Datei des rechten Fotos, Bearbeitungen des linken
       *[keep-both] Beide bleiben und werden nicht mehr zusammen gefunden
    }
library-similar-choice-key-hint =
    { $choice ->
        [skip] Das rechte Foto wird beim Anwenden aus der Bibliothek entfernt.
        [replace] Das linke Foto behält alles außer seiner Datei. Der rechte Eintrag wird mit seinen eigenen Bearbeitungen entfernt. Die bisherige Datei bleibt auf dem Datenträger.
       *[keep-both] Bis eines von ihnen eine andere Datei erhält.
    } Auch mit Taste { $number }
library-similar-choice-disabled-hint = Eine RAW-Datei und ein anderes Format können einander nicht ersetzen, ebenso wenig Fotos, die aus einer RAW- und einer JPEG-Datei bestehen
library-similar-kept-before = Früher behalten
library-similar-undecided = Offen
library-similar-stays = Bleibt
library-similar-similar = Ähnlich
library-similar-better-hint = Es bleibt anstelle des linken Fotos, und über jenes entscheiden Sie später
library-similar-remove-rest = Übrige entfernen
library-similar-remove-rest-hint = Alle Fotos dieser Gruppe entfernen, über die Sie noch nicht entschieden haben. Es passiert nichts, bevor Sie Ihre Auswahl anwenden
library-similar-measuring = Schärfe wird verglichen…
library-similar-undecided-count = { $count } offen
library-similar-apply = Auswahl anwenden
library-similar-apply-confirm = Auswahl anwenden…
library-similar-apply-disabled-hint = Es gibt noch keine Auswahl. Offene Fotos bleiben
library-similar-decisions-summary = Entfernen: { $removed } · Ersetzen: { $replaced } · Behalten: { $kept }
library-status-similar-applied =
    Ähnliche Fotos: { $replaced-kind ->
        [zero] { "" }
       *[nonzero] { $replaced } ersetzt
    }{ $removed-kind ->
        [zero] { "" }
       *[nonzero]
            { $sep-removed ->
                [yes] { ", " }
               *[no] { "" }
            }{ $removed } entfernt
    }{ $kept-kind ->
        [zero] { "" }
       *[nonzero]
            { $sep-kept ->
                [yes] { ", " }
               *[no] { "" }
            }{ $kept } behalten
    }
library-similar-question-text =
    { $replaced-kind ->
        [zero] { "" }
       *[nonzero]
            { $replaced ->
                [one] { $replaced } Foto erhält eine andere Datei und behält seine Bearbeitungen.
               *[other] { $replaced } Fotos erhalten eine andere Datei und behalten ihre Bearbeitungen.
            }
    }{ $removed-kind ->
        [zero] { "" }
       *[nonzero]
            { $sep-removed ->
                [yes] { " " }
               *[no] { "" }
            }{ $removed ->
                [one] { $removed } Foto wird
               *[other] { $removed } Fotos werden
            } mit virtuellen Kopien, Bearbeitungen, Bewertungen und Stichwörtern entfernt.
    }{ $kept-kind ->
        [zero] { "" }
       *[nonzero]
            { $sep-kept ->
                [yes] { " " }
               *[no] { "" }
            }{ $kept ->
                [one] { $kept } Foto bleibt und wird
               *[other] { $kept } Fotos bleiben und werden
            } nicht mehr als ähnlich gefunden.
    }
library-similar-close-question =
    Schließen, ohne { $count ->
        [one] { $count } Entscheidung
       *[other] { $count } Entscheidungen
    } anzuwenden?
library-similar-close-text = Alle Fotos bleiben, wie sie sind.
action-close = Schließen
library-similar-apply-question =
    { $count ->
        [one] { $count } Entscheidung
       *[other] { $count } Entscheidungen
    } anwenden?
action-apply = Anwenden
library-similar-undo-hint = Sie können das rückgängig machen, bis Sie Lumenark beenden.
library-similar-undo-hover-hint = Sie können das rückgängig machen, bis Sie Lumenark beenden
library-similar-show-kept-button = { $count } früher behaltene anzeigen…
library-similar-show-kept-hint = Erneut suchen, einschließlich ähnlicher Fotos, die Sie behalten wollten
library-similar-keep-files = Die entfernten Dateien auf dem Datenträger behalten
library-similar-trash-files = Die entfernten Dateien in den Papierkorb verschieben
library-similar-trash-warning = ⚠ Originale, XMP-Begleitdateien und JPEG-Dateien von RAW-Fotos verlassen ihre Ordner. Das lässt sich nicht rückgängig machen, und frühere Änderungen der Bibliothek danach auch nicht mehr
library-status-similar-wait-loaded = Warten Sie, bis beide Fotos geladen sind, und versuchen Sie es dann erneut
library-error-similar-save-edits = Nichts wurde geändert, weil die Bearbeitungen nicht gespeichert werden konnten: { $technical-details }
library-similar-all-photos = Alle Fotos
library-similar-all-photos-hint = Zurück zu allen Fotos (Esc)
library-similar-group-of =
    Gruppe { $group } von { $groups }, { $count ->
        [one] { $count } Foto
       *[other] { $count } Fotos
    }
library-similar-identical = Die Dateien sind identisch
library-similar-look-alike = Sie sehen ähnlich aus. Das kann eine Kopie sein oder ein anderes Foto desselben Motivs
library-similar-not-compared =
    Nicht verglichen: { $count ->
        [one] { $count } Foto
       *[other] { $count } Fotos
    }
library-similar-missing-files = Fehlende Dateien: { $count }
library-similar-not-read = Nicht gelesen
library-similar-apply-first = Wenden Sie zuerst Ihre Auswahl an
library-similar-video = Video

# Library undo and redo. { $step } is the stable LibraryStepKind key; { $verb } and
# { $travel } are the stable keys "undo" or "redo".
library-undo = Rückgängig
library-redo = Wiederholen
library-undo-hint =
    { $travel ->
        [undo] Rückgängig
       *[redo] Wiederholen
    }: { $step ->
        [add-to-folder] Zu Ordner hinzufügen
        [remove-from-folder] Aus Ordner entfernen
        [create-folder] Ordner erstellen
        [create-smart-folder] Intelligenten Ordner erstellen
        [create-project] Projekt erstellen
        [project-settings] Projekteinstellungen
        [change-smart-folder] Intelligenten Ordner ändern
        [move-folder] Ordner verschieben
        [rename-folder] Ordner umbenennen
        [delete-folder] Ordner löschen
        [add-keyword] Stichwort hinzufügen
        [create-keyword] Stichwort erstellen
        [remove-keyword] Stichwort entfernen
        [rename-keyword] Stichwort umbenennen
        [move-keyword] Stichwort verschieben
        [merge-keywords] Stichwörter zusammenführen
        [delete-keyword] Stichwort löschen
        [custom-field] Eigenes Feld
        [metadata-template] Metadatenvorlage
        [remove-from-library] Aus der Bibliothek entfernen
        [resolve-similar] Über ähnliche Fotos entscheiden
        [rating] Bewertung
        [label] Farbe
        [flag] Markierung
        [title] Titel
        [caption] Beschreibung
        [creator] Urheber
        [copyright] Copyright
        [location] Standort
        [creator-and-copyright] Urheber und Copyright
        [capture-time] Aufnahmezeit
        [capture-time-offset] Versatz der Aufnahmezeit
        [import] Import
       *[reset-capture-time] Aufnahmezeit zurücksetzen
    }
library-nothing-to-undo =
    { $travel ->
        [undo] Nichts rückgängig zu machen
       *[redo] Nichts zu wiederholen
    }
library-status-nothing-to-travel =
    { $travel ->
        [undo] In der Bibliothek gibt es nichts rückgängig zu machen
       *[redo] In der Bibliothek gibt es nichts zu wiederholen
    }
library-status-travel =
    { $verb ->
        [undo] Rückgängig gemacht
       *[redo] Wiederholt
    }: { $step ->
        [add-to-folder] Zu Ordner hinzufügen
        [remove-from-folder] Aus Ordner entfernen
        [create-folder] Ordner erstellen
        [create-smart-folder] Intelligenten Ordner erstellen
        [create-project] Projekt erstellen
        [project-settings] Projekteinstellungen
        [change-smart-folder] Intelligenten Ordner ändern
        [move-folder] Ordner verschieben
        [rename-folder] Ordner umbenennen
        [delete-folder] Ordner löschen
        [add-keyword] Stichwort hinzufügen
        [create-keyword] Stichwort erstellen
        [remove-keyword] Stichwort entfernen
        [rename-keyword] Stichwort umbenennen
        [move-keyword] Stichwort verschieben
        [merge-keywords] Stichwörter zusammenführen
        [delete-keyword] Stichwort löschen
        [custom-field] Eigenes Feld
        [metadata-template] Metadatenvorlage
        [remove-from-library] Aus der Bibliothek entfernen
        [resolve-similar] Über ähnliche Fotos entscheiden
        [rating] Bewertung
        [label] Farbe
        [flag] Markierung
        [title] Titel
        [caption] Beschreibung
        [creator] Urheber
        [copyright] Copyright
        [location] Standort
        [creator-and-copyright] Urheber und Copyright
        [capture-time] Aufnahmezeit
        [capture-time-offset] Versatz der Aufnahmezeit
        [import] Import
       *[reset-capture-time] Aufnahmezeit zurücksetzen
    }{ $count-kind ->
        [nodes] { "" }
        [nothing] { ", " }nichts mehr zu ändern
       *[count]
            { ", " }{ $count ->
                [one] { $count } Foto
               *[other] { $count } Fotos
            }
    }

# Library removal and trash. Paths and reasons are raw values. { $note-kind } is
# "zero", "told", or "told-and-deleted".
library-undo-import-question =
    Den Import von { $count ->
        [one] { $count } Foto
       *[other] { $count } Fotos
    } rückgängig machen?
library-undo-import-text =
    Sie werden aus der Bibliothek entfernt, mit allem, was Sie seit dem Import geändert haben. Ihre Dateien bleiben auf dem Datenträger, und Fotos, die schon vorher in der Bibliothek waren, bleiben unverändert. „Wiederholen“ bringt alles zurück, bis Sie etwas anderes in der Bibliothek ändern oder Lumenark beenden.{ $note-kind ->
        [zero] { "" }
        [told] { " " }Andere Mitglieder eines geteilten Projekts werden informiert, und ihre Dateien bleiben erhalten.
       *[told-and-deleted] { " " }Andere Mitglieder des geteilten Projekts werden informiert, und die Dateien, die sie erhalten haben, kommen in ihren Papierkorb.
    }
library-undo-import-confirm = Import rückgängig machen
library-undo-import-decline = Fotos behalten
library-remove-question =
    { $count ->
        [one] { $count } Foto
       *[other] { $count } Fotos
    } aus der Bibliothek entfernen?
library-remove-text =
    Ihre Bearbeitungen, Bewertungen und Stichwörter werden gelöscht. Sie können das rückgängig machen, bis Sie Lumenark beenden. Die Dateien bleiben auf dem Datenträger. Um Fotos nur hier auszublenden, entfernen Sie sie stattdessen aus dem Ordner.{ $note-kind ->
        [zero] { "" }
        [told] { " " }Andere Mitglieder eines geteilten Projekts werden informiert, und ihre Dateien bleiben erhalten.
       *[told-and-deleted] { " " }Andere Mitglieder des geteilten Projekts werden informiert, und die Dateien, die sie erhalten haben, kommen in ihren Papierkorb.
    }
library-remove-confirm = Aus der Bibliothek entfernen
library-status-removed-from-library =
    { $count ->
        [one] { $count } Foto
       *[other] { $count } Fotos
    } aus der Bibliothek entfernt
library-error-save-edits = Die Bearbeitungen konnten nicht gespeichert werden: { $technical-details }
library-trash-question =
    { $count ->
        [one] { $count } Foto
       *[other] { $count } Fotos
    } in den Papierkorb verschieben?
library-trash-text =
    Die Originalfotos, vorhandene XMP-Begleitdateien (beide Namensarten) und zugehörige RAW+JPEG-Dateien mit ihren Begleitdateien werden in den Papierkorb des Systems verschoben, nicht endgültig gelöscht. Sobald alle Dateien eines Fotos verschoben sind, werden seine Einträge im Katalog, Bearbeitungen, Bewertungen und Stichwörter entfernt. Gemeinsame Originale mit nicht ausgewählten virtuellen Kopien werden übersprungen. Laufen noch Importe, überwachte Ordner, Exporte, das Schreiben von Begleitdateien oder das Laden von Fotos, bittet Lumenark Sie zu warten und es erneut zu versuchen. Lumenark kann diese Aktion nicht rückgängig machen und leert den Verlauf zum Rückgängigmachen der Bibliothek. Schlägt eine Datei fehl, können frühere Dateien schon im Papierkorb sein. Der Bericht führt sie auf. Stellen Sie sie über das System wieder her, und importieren Sie sie erneut.{ $note-kind ->
        [zero] { "" }
        [told] { " " }Andere Mitglieder eines geteilten Projekts werden informiert, und ihre Dateien bleiben erhalten.
       *[told-and-deleted] { " " }Andere Mitglieder des geteilten Projekts werden informiert, und die Dateien, die sie erhalten haben, kommen in ihren Papierkorb.
    }
action-move-to-trash = In den Papierkorb
library-trash-warning = ⚠ Die Dateien verlassen ihre jetzigen Ordner. Das ist etwas anderes als das Entfernen nur aus dem Katalog
library-error-trash-save-edits = Es wurden keine Dateien verschoben, weil die Bearbeitungen nicht gespeichert werden konnten: { $technical-details }
library-error-files-not-moved-busy = Es wurden keine Dateien verschoben: Warten Sie, bis Importe, überwachte Ordner, Exporte, das Schreiben von Begleitdateien und das Laden von Fotos beendet sind, und versuchen Sie es dann erneut
library-status-trash =
    { $removed-kind ->
        [zero] Keine Fotos aus der Bibliothek entfernt
       *[nonzero]
            { $removed ->
                [one] { $removed } Foto
               *[other] { $removed } Fotos
            } in den Papierkorb verschoben
    }{ $failed-kind ->
        [zero] { " (" }{ $files } Dateien{ ")" }
       *[nonzero]
            { "; " }{ $failed ->
                [one] { $failed } Foto
               *[other] { $failed } Fotos
            } fehlgeschlagen
    }{ $details-kind ->
        [zero] { "" }
       *[nonzero]
            { ": " }{ $problem-kind ->
                [refresh-failed] Die Dateien wurden verschoben, aber die Bibliothek konnte nicht aktualisiert werden: { $technical-details }
                [recheck-photo-failed] Das Foto konnte vor der Verarbeitung nicht erneut geprüft werden: { $technical-details }
                [changed-before-processing] Katalog oder Dateien haben sich vor der Verarbeitung geändert. Die Einträge blieben erhalten. Versuchen Sie es erneut
                [catalog-changed-during-move] Der Katalog hat sich beim Verschieben der Dateien geändert. Die Einträge blieben erhalten, und es wurden keine weiteren Dateien verschoben
                [recheck-catalog-failed] Der Katalog konnte beim Verschieben der Dateien nicht erneut geprüft werden: { $technical-details }. Die Einträge blieben erhalten, und es wurden keine weiteren Dateien verschoben
                [move-failed] { $problem-path } konnte nicht in den Papierkorb verschoben werden: { $technical-details }
                [catalog-changed-retry] Der Katalog hat sich beim Verschieben der Dateien geändert. Die Einträge blieben erhalten. Versuchen Sie es erneut
                [catalog-remove-failed] Die Dateien wurden in den Papierkorb verschoben, aber die Einträge konnten nicht aus dem Katalog entfernt werden: { $technical-details }
                [same-file-as-companion] Das Original und die zugehörige Datei sind dieselbe Datei
                [compare-companion-failed] Das Original und die zugehörige Datei konnten nicht verglichen werden: { $technical-details }
                [inspect-sidecars-failed] Die Begleitdateien von { $problem-path } konnten nicht geprüft werden: { $technical-details }
                [sidecar-cataloged-as-photo] Die Begleitdatei { $problem-path } ist auch als Foto { $problem-other } im Katalog
                [check-sidecar-cataloged-failed] Es konnte nicht geprüft werden, ob die Begleitdatei { $problem-path } im Katalog ist: { $technical-details }
                [check-sidecar-ownership-failed] Die Zugehörigkeit der Begleitdatei { $problem-path } konnte nicht geprüft werden: { $technical-details }
                [sidecar-shared] Die Begleitdatei { $problem-path } wird auch von { $problem-other } verwendet. Wählen Sie jedes Foto aus, das sie verwendet
                [file-shared] { $problem-path } wird auch von { $problem-other } verwendet (Katalog-ID { $problem-catalog-id }). Wählen Sie jede virtuelle Kopie und jeden Verweis aus, bevor Sie die Datei in den Papierkorb verschieben
                [not-regular-file] { $problem-path } ist keine normale Datei
                [file-missing] { $problem-path } fehlt
                [file-inaccessible] Auf { $problem-path } kann nicht zugegriffen werden: { $technical-details }
                [check-shared-failed] Es konnte nicht geprüft werden, ob { $problem-path } mehrfach verwendet wird: { $technical-details }
                [duplicate-path-in-plan] { $problem-path } kommt im Löschplan mit mehreren Pfaden vor. Für die betroffenen Fotos wurde keine Datei verschoben
                [same-file-check-failed] Es konnte nicht geprüft werden, ob { $problem-path } und { $problem-other } dieselbe Datei sind: { $technical-details }. Für die betroffenen Fotos wurde keine Datei verschoben
               *[raw] { $technical-details }
            }
    }
library-trash-report-title = ⚠ Der Papierkorb-Vorgang braucht Ihre Aufmerksamkeit
library-trash-report-text = Fehlgeschlagene Fotos bleiben in der Bibliothek. Bereits verschobene Dateien liegen im Papierkorb des Systems, und Lumenark kann sie nicht zurückholen
library-trash-failure =
    { $path }{ "\u000A" }Technische Details: { $problem-kind ->
        [refresh-failed] Die Dateien wurden verschoben, aber die Bibliothek konnte nicht aktualisiert werden: { $technical-details }
        [recheck-photo-failed] Das Foto konnte vor der Verarbeitung nicht erneut geprüft werden: { $technical-details }
        [changed-before-processing] Katalog oder Dateien haben sich vor der Verarbeitung geändert. Die Einträge blieben erhalten. Versuchen Sie es erneut
        [catalog-changed-during-move] Der Katalog hat sich beim Verschieben der Dateien geändert. Die Einträge blieben erhalten, und es wurden keine weiteren Dateien verschoben
        [recheck-catalog-failed] Der Katalog konnte beim Verschieben der Dateien nicht erneut geprüft werden: { $technical-details }. Die Einträge blieben erhalten, und es wurden keine weiteren Dateien verschoben
        [move-failed] { $problem-path } konnte nicht in den Papierkorb verschoben werden: { $technical-details }
        [catalog-changed-retry] Der Katalog hat sich beim Verschieben der Dateien geändert. Die Einträge blieben erhalten. Versuchen Sie es erneut
        [catalog-remove-failed] Die Dateien wurden in den Papierkorb verschoben, aber die Einträge konnten nicht aus dem Katalog entfernt werden: { $technical-details }
        [same-file-as-companion] Das Original und die zugehörige Datei sind dieselbe Datei
        [compare-companion-failed] Das Original und die zugehörige Datei konnten nicht verglichen werden: { $technical-details }
        [inspect-sidecars-failed] Die Begleitdateien von { $problem-path } konnten nicht geprüft werden: { $technical-details }
        [sidecar-cataloged-as-photo] Die Begleitdatei { $problem-path } ist auch als Foto { $problem-other } im Katalog
        [check-sidecar-cataloged-failed] Es konnte nicht geprüft werden, ob die Begleitdatei { $problem-path } im Katalog ist: { $technical-details }
        [check-sidecar-ownership-failed] Die Zugehörigkeit der Begleitdatei { $problem-path } konnte nicht geprüft werden: { $technical-details }
        [sidecar-shared] Die Begleitdatei { $problem-path } wird auch von { $problem-other } verwendet. Wählen Sie jedes Foto aus, das sie verwendet
        [file-shared] { $problem-path } wird auch von { $problem-other } verwendet (Katalog-ID { $problem-catalog-id }). Wählen Sie jede virtuelle Kopie und jeden Verweis aus, bevor Sie die Datei in den Papierkorb verschieben
        [not-regular-file] { $problem-path } ist keine normale Datei
        [file-missing] { $problem-path } fehlt
        [file-inaccessible] Auf { $problem-path } kann nicht zugegriffen werden: { $technical-details }
        [check-shared-failed] Es konnte nicht geprüft werden, ob { $problem-path } mehrfach verwendet wird: { $technical-details }
        [duplicate-path-in-plan] { $problem-path } kommt im Löschplan mit mehreren Pfaden vor. Für die betroffenen Fotos wurde keine Datei verschoben
        [same-file-check-failed] Es konnte nicht geprüft werden, ob { $problem-path } und { $problem-other } dieselbe Datei sind: { $technical-details }. Für die betroffenen Fotos wurde keine Datei verschoben
       *[raw] { $technical-details }
    }{ $moved-kind ->
        [zero] { "" }
       *[nonzero] { "\u000A" }Bereits in den Papierkorb verschoben:{ $moved }
    }
library-trash-see-report = Siehe Bericht

# problem-kind is a stable TrashProblem key; problem-path, problem-other, and
# problem-catalog-id are raw payloads; technical-details is the raw OS or
# service diagnostic. The "Technical details: " prefix matches the previous
# TechnicalDetails wrapper used at the refresh-error display site.
trash-problem-text =
    Technische Details: { $problem-kind ->
        [refresh-failed] Die Dateien wurden verschoben, aber die Bibliothek konnte nicht aktualisiert werden: { $technical-details }
        [recheck-photo-failed] Das Foto konnte vor der Verarbeitung nicht erneut geprüft werden: { $technical-details }
        [changed-before-processing] Katalog oder Dateien haben sich vor der Verarbeitung geändert. Die Einträge blieben erhalten. Versuchen Sie es erneut
        [catalog-changed-during-move] Der Katalog hat sich beim Verschieben der Dateien geändert. Die Einträge blieben erhalten, und es wurden keine weiteren Dateien verschoben
        [recheck-catalog-failed] Der Katalog konnte beim Verschieben der Dateien nicht erneut geprüft werden: { $technical-details }. Die Einträge blieben erhalten, und es wurden keine weiteren Dateien verschoben
        [move-failed] { $problem-path } konnte nicht in den Papierkorb verschoben werden: { $technical-details }
        [catalog-changed-retry] Der Katalog hat sich beim Verschieben der Dateien geändert. Die Einträge blieben erhalten. Versuchen Sie es erneut
        [catalog-remove-failed] Die Dateien wurden in den Papierkorb verschoben, aber die Einträge konnten nicht aus dem Katalog entfernt werden: { $technical-details }
        [same-file-as-companion] Das Original und die zugehörige Datei sind dieselbe Datei
        [compare-companion-failed] Das Original und die zugehörige Datei konnten nicht verglichen werden: { $technical-details }
        [inspect-sidecars-failed] Die Begleitdateien von { $problem-path } konnten nicht geprüft werden: { $technical-details }
        [sidecar-cataloged-as-photo] Die Begleitdatei { $problem-path } ist auch als Foto { $problem-other } im Katalog
        [check-sidecar-cataloged-failed] Es konnte nicht geprüft werden, ob die Begleitdatei { $problem-path } im Katalog ist: { $technical-details }
        [check-sidecar-ownership-failed] Die Zugehörigkeit der Begleitdatei { $problem-path } konnte nicht geprüft werden: { $technical-details }
        [sidecar-shared] Die Begleitdatei { $problem-path } wird auch von { $problem-other } verwendet. Wählen Sie jedes Foto aus, das sie verwendet
        [file-shared] { $problem-path } wird auch von { $problem-other } verwendet (Katalog-ID { $problem-catalog-id }). Wählen Sie jede virtuelle Kopie und jeden Verweis aus, bevor Sie die Datei in den Papierkorb verschieben
        [not-regular-file] { $problem-path } ist keine normale Datei
        [file-missing] { $problem-path } fehlt
        [file-inaccessible] Auf { $problem-path } kann nicht zugegriffen werden: { $technical-details }
        [check-shared-failed] Es konnte nicht geprüft werden, ob { $problem-path } mehrfach verwendet wird: { $technical-details }
        [duplicate-path-in-plan] { $problem-path } kommt im Löschplan mit mehreren Pfaden vor. Für die betroffenen Fotos wurde keine Datei verschoben
        [same-file-check-failed] Es konnte nicht geprüft werden, ob { $problem-path } und { $problem-other } dieselbe Datei sind: { $technical-details }. Für die betroffenen Fotos wurde keine Datei verschoben
       *[raw] { $technical-details }
    }

# Library sidecar writing and re-import. Paths, property names, values, and
# reasons are raw. The *-kind arguments are "zero" or "nonzero".
library-save-sidecars = Bearbeitungen und Metadaten in Begleitdatei speichern
library-save-sidecars-hint = Erstellt oder aktualisiert eine XMP-Datei neben jedem Foto. Andere Anwendungen können daraus Bewertungen, Stichwörter, Titel und mehr lesen. Bearbeitungen sind enthalten, aber nur Lumenark versteht sie
library-reimport-sidecars = Metadaten erneut aus Begleitdatei importieren…
library-error-find-sidecar-changes = Änderungen für Begleitdateien konnten nicht gesucht werden: { $technical-details }
library-error-write-sidecars = Begleitdateien konnten nicht geschrieben werden: { $technical-details }
library-status-sidecars-not-written =
    { $count ->
        [one] { $count } Begleitdatei nicht geschrieben, siehe Einstellungen
       *[other] { $count } Begleitdateien nicht geschrieben, siehe Einstellungen
    }{ $details-kind ->
        [zero] { "" }
       *[nonzero] { ": " }{ $technical-details }
    }
library-status-sidecars-unread =
    { $count ->
        [one] { $count } Begleitdatei mit anderen Metadaten nicht überschrieben, siehe Einstellungen
       *[other] { $count } Begleitdateien mit anderen Metadaten nicht überschrieben, siehe Einstellungen
    }
library-error-sidecars-save-edits = Begleitdateien nicht gespeichert, weil die Bearbeitungen nicht gespeichert werden konnten: { $technical-details }
library-status-saving-sidecars = Begleitdateien werden gespeichert…
library-error-save-sidecars = Begleitdateien konnten nicht gespeichert werden: { $technical-details }
library-status-sidecars-saved =
    Begleitdateien: { $saved } gespeichert{ $empty-kind ->
        [zero] { "" }
       *[nonzero] { ", " }{ $empty } ohne speicherbaren Inhalt
    }{ $copies-kind ->
        [zero] { "" }
       *[nonzero] { ", " }{ $copies } nicht gespeichert, weil virtuelle Kopien keine Begleitdatei haben
    }{ $unread-kind ->
        [zero] { "" }
       *[nonzero] { ", " }{ $unread } mit anderen Metadaten nicht überschrieben
    }{ $failed-kind ->
        [zero] { "" }
       *[nonzero] { ", " }{ $failed } fehlgeschlagen
    }{ $details-kind ->
        [zero] { "" }
       *[nonzero] { ": " }{ $technical-details }
    }
library-overwrite-question =
    Begleitdateien von { $count ->
        [one] { $count } Foto
       *[other] { $count } Fotos
    } überschreiben?
library-overwrite-text = Diese Dateien enthalten Bewertungen, Stichwörter, Titel oder Bearbeitungen, die nicht in der Bibliothek sind. Diese Standardwerte können beim Überschreiben verloren gehen. Um sie zu behalten, brechen Sie ab und importieren Sie die Metadaten zuerst erneut. Bearbeitungen anderer Anwendungen bleiben in den Dateien. Unbekannte oder neuere Kommentare verhindern das Überschreiben weiterhin. Importieren Sie sie ausdrücklich erneut, damit die Kommentare zusammengeführt werden können.
action-overwrite = Überschreiben
library-error-overwrite-sidecars = Die Begleitdateien konnten nicht überschrieben werden: { $technical-details }
library-overwrite-sidecars-question = Begleitdateien überschreiben?
library-overwrite-sidecars-text = Bewertungen, Stichwörter, Titel und andere Standardwerte, die es nur in diesen Dateien gibt, können verloren gehen. Bearbeitungen anderer Anwendungen bleiben in den Dateien. Unbekannte oder neuere Kommentare verhindern das Überschreiben weiterhin und müssen ausdrücklich erneut importiert werden, damit die Kommentare zusammengeführt werden können.
library-reimport-question = Metadaten erneut aus Begleitdateien importieren?
library-reimport-text = Standardmetadaten der Bibliothek, etwa Bewertungen und Stichwörter, werden durch die in den XMP-Begleitdateien ersetzt. Das lässt sich nicht rückgängig machen. Bearbeitungen werden nur ersetzt, wenn Lumenark sie geschrieben hat, und bleiben im Verlauf. Kommentare werden anhand ihrer Kennung und Revision zusammengeführt statt ersetzt. Unlesbare Kommentare werden gemeldet und nicht teilweise importiert.
action-reimport = Erneut importieren
library-reimport-preview-question =
    { $count ->
        [one] { $count } Foto
       *[other] { $count } Fotos
    } erneut importieren?
library-reimport-preview-text = Der erneute Import ersetzt Standard- und eigene Metadaten. Kommentare werden anhand ihrer Kennung und Revision zusammengeführt, sodass Einträge erhalten bleiben, die es nur auf einer Seite gibt. Ein unlesbarer Kommentarblock wird gemeldet, ohne ihn teilweise zu importieren. Prüfen Sie die Zuordnung fremder Bearbeitungen und alle Kompatibilitätsprobleme. Bestätigte Zuordnungen ändern nur die entsprechenden globalen Regler. Andere Bearbeitungen und fremde XMP-Daten bleiben erhalten.
library-error-preview-reimport = Die Vorschau des erneuten Imports ist fehlgeschlagen: { $technical-details }
library-error-reimport = Die Metadaten konnten nicht erneut importiert werden: { $technical-details }
library-status-reimport =
    Metadaten: { $replaced } erneut importiert{ $without-kind ->
        [zero] { "" }
       *[nonzero] { ", " }{ $without } ohne Begleitdatei
    }{ $orphaned-kind ->
        [zero] { "" }
       *[nonzero] { ", " }{ $orphaned } ohne Bearbeitungen, weil diese zu einer entfernten Kopie gehören
    }{ $developed-kind ->
        [zero] { "" }
       *[nonzero] { ", " }{ $developed } Zuordnungen fremder Bearbeitungen
    }{ $comments-kind ->
        [zero] { "" }
       *[nonzero] { ", " }{ $comments } mit nicht importierten Kommentaren
    }{ $failed-kind ->
        [zero] { "" }
       *[nonzero] { ", " }{ $failed } fehlgeschlagen
    }{ $details-kind ->
        [zero] { "" }
       *[nonzero] { ": " }{ $technical-details }
    }
library-sidecar-native-graph = Die eigenen Bearbeitungen von Lumenark haben Vorrang vor fremden Einstellungen.
library-sidecar-custom-metadata = Eigene Metadaten
library-sidecar-custom-metadata-issue =
    { $field }: { $kind ->
        [invalid-envelope] Ungültiger Block mit eigenen Metadaten
        [unsupported-version] Nicht unterstützte Version der eigenen Metadaten
        [invalid-definition] Ungültige Definition eines eigenen Feldes
        [unsupported-definition] Nicht unterstützte Definition eines eigenen Feldes
        [definition-conflict] Widersprüchliche Definition eines eigenen Feldes
        [duplicate-field] Doppeltes eigenes Feld
       *[invalid-value] Ungültiger Wert eines eigenen Feldes
    }
library-sidecar-comments-not-imported = Kommentare nicht importiert: { $reason }
library-sidecar-assumed-process = vermutlich Prozess 2012
library-sidecar-unknown-process = unbekannt
library-sidecar-mapping-summary = { $source } — Zuordnung v{ $mapping-version }, Prozess { $process }. Zugeordnete Werte garantieren kein pixelgleiches Ergebnis.
library-sidecar-not-read = Nicht gelesene Begleitdateien
library-sidecar-settings-text = XMP-Begleitdateien neben die Fotos schreiben
library-sidecar-settings-hint = Andere Anwendungen können daraus Bewertungen, Stichwörter, Titel und mehr lesen. Bearbeitungen sind enthalten, aber nur Lumenark versteht sie. Dateien werden auch für Fotos erstellt, die schon in der Bibliothek sind.
library-sidecar-naming = Namen neuer Dateien
library-sidecar-naming-with-extension = foto.cr3.xmp (darktable, digiKam)
library-sidecar-naming-without-extension = foto.xmp (Lightroom, Capture One)
library-sidecar-writing = Begleitdateien werden geschrieben…
library-sidecar-missing-photos =
    { $count ->
        [one] { $count } Foto nicht gefunden. Verbinden Sie sein Laufwerk, um die Begleitdatei zu schreiben.
       *[other] { $count } Fotos nicht gefunden. Verbinden Sie ihr Laufwerk, um die Begleitdateien zu schreiben.
    }
library-sidecar-not-written = Nicht geschrieben
library-sidecar-unread-title = Enthalten Metadaten, die nicht in der Bibliothek sind
library-sidecar-unread-hint = Um sie zu behalten, wählen Sie die Fotos in der Bibliothek aus und importieren Sie ihre Metadaten erneut.
action-try-again = Erneut versuchen
library-sidecar-overwrite = Überschreiben…

# Library gallery feedback. Author and gallery names are user content.
library-feedback-new =
    Neue Rückmeldungen aus Galerien: { $count ->
        [one] { $count } Foto
       *[other] { $count } Fotos
    }
library-error-feedback-ask = Die Rückmeldungen aus Galerien konnten nicht abgefragt werden: { $technical-details }
library-error-feedback-store = Eine Änderung konnte nicht gespeichert werden: { $technical-details }
library-status-feedback-hidden = Besucher sehen es nicht mehr
library-status-feedback-shown = Besucher sehen es wieder
library-error-feedback-change-visible = Die Sichtbarkeit für Besucher konnte nicht geändert werden: { $technical-details }
library-error-feedback-change-visible-not-found = Die Sichtbarkeit für Besucher konnte nicht geändert werden: Der Hub kennt den Eintrag nicht
library-status-feedback-one-new = Ein neuer Kommentar oder eine neue Bewertung in Ihren Galerien
library-status-feedback-new = { $count } neue Kommentare oder Bewertungen in Ihren Galerien
library-error-feedback-store-gallery = Die Rückmeldungen einer Galerie konnten nicht gespeichert werden: { $technical-details }
library-error-feedback-read = Die Rückmeldungen aus Galerien konnten nicht gelesen werden: { $technical-details }
library-error-feedback-store-seen = Es konnte nicht gespeichert werden, was Sie gesehen haben: { $technical-details }
library-status-feedback-busy = Lumenark fragt gerade den Hub ab. Versuchen Sie es gleich noch einmal
library-status-feedback-connect-hub = Verbinden Sie sich zuerst mit dem Hub, in den Einstellungen unter „Zusammenarbeit“
library-feedback-from-galleries = Aus Galerien
library-feedback-average = ★ { $average } von { $count } Besuchern
action-use = Übernehmen
library-feedback-use-hint = Dem Foto selbst dasselbe geben
library-feedback-used-hint = Das Foto hat dasselbe schon von Ihnen
library-feedback-visitor = Besucher
library-feedback-author-hint = „{ $author }“, zu Besuch in der Galerie „{ $gallery }“, { $time }
library-feedback-new-badge = Neu
library-feedback-gallery = Galerie „{ $gallery }“
library-feedback-hidden = Ausgeblendet
action-show-again = Wieder anzeigen
library-feedback-show-again-hint = Alle Besucher der Galerie sehen es wieder
action-hide = Ausblenden
library-feedback-hide-hint = Kein Besucher der Galerie sieht es mehr

# Library shared projects. Project, member, and author names are user content;
# { $problem } and { $reason } are raw service diagnostics. { $rights } is a
# stable app-side key; the *-kind arguments are stable app-side keys.
library-status-shared-no-access = Sie haben keinen Zugriff mehr auf „{ $name }“. Es bleibt auf diesem Computer, bis Sie es löschen
library-status-received-changes =
    Änderungen an { $count ->
        [one] { $count } Foto
       *[other] { $count } Fotos
    } in „{ $name }“ empfangen
library-status-removed-for-everyone =
    Jemand hat { $count ->
        [one] { $count } Foto
       *[other] { $count } Fotos
    } für alle entfernt. Die Dateien liegen im Papierkorb
library-error-read-shared-projects = Die geteilten Projekte konnten nicht gelesen werden: { $technical-details }
library-error-shared-not-synced = Geteilte Projekte werden nicht synchronisiert: { $technical-details }
library-shared-removed-by = { $by } hat dieses Foto aus dem geteilten Projekt entfernt
library-shared-removed-note = Es ist noch auf diesem Computer. Was Sie damit tun, wird nicht an andere gesendet.
library-shared-removed-hint = Seine geteilten Bearbeitungen, Bewertungen und Beschreibungen wurden zurückgesetzt
library-shared-bring-back = Bearbeitungen zurückholen
library-shared-remove-here = Hier auch entfernen…
library-shared-newer-edits = Jemand hat dieses Foto mit einer neueren Version von Lumenark bearbeitet. Aktualisieren Sie Lumenark, um das zu sehen. Bis dahin bleiben Ihre Bearbeitungen auf diesem Computer.
library-error-bring-edits-back = Die Bearbeitungen konnten nicht zurückgeholt werden: { $technical-details }
library-status-edits-back = Die Bearbeitungen sind zurück. Sie können sie im Verlauf rückgängig machen
library-shared-limits-view = Sie können dieses Foto eines geteilten Projekts nur ansehen. Um es zu bearbeiten, erstellen Sie eine virtuelle Kopie, die andere nicht sehen, oder bitten Sie den Eigentümer des Projekts um die Berechtigung.
library-shared-limits-comment = Sie können dieses Foto eines geteilten Projekts kommentieren und bewerten. Um es zu bearbeiten, erstellen Sie eine virtuelle Kopie, die andere nicht sehen, oder bitten Sie den Eigentümer des Projekts um die Berechtigung.
library-note-for-others-delete = Andere Mitglieder des geteilten Projekts werden informiert, und die Dateien, die sie erhalten haben, kommen in ihren Papierkorb.
library-note-for-others-keep = Andere Mitglieder eines geteilten Projekts werden informiert, und ihre Dateien bleiben erhalten.
library-error-retry-sync = Der neue Versuch ist fehlgeschlagen: { $technical-details }
library-sign-synced = Geteilt, synchronisiert
library-sign-busy = Geteilt, wird synchronisiert
library-sign-off = Geteilt, offline
library-sign-attention = Geteilt, braucht Aufmerksamkeit
library-sign-ended = Sie haben keinen Zugriff mehr auf dieses Projekt. Es bleibt auf diesem Computer, bis Sie es löschen
library-sign-conflict-one = Sie und jemand anderes haben denselben Wert geändert. Klicken Sie, um zu entscheiden
library-sign-conflicts = Sie und andere haben dieselben { $count } Werte geändert. Klicken Sie, um zu entscheiden
library-sign-refused =
    { $count ->
        [one] Der Hub hat eine Änderung nicht angenommen
       *[other] Der Hub hat { $count } Änderungen nicht angenommen
    }
library-sign-too-new = Jemand hat Fotos mit einer neueren Version von Lumenark bearbeitet. Aktualisieren Sie es, um sie zu sehen
library-sign-hub-off =
    Der Lumenark Hub ist ausgeschaltet, oder dieses Projekt liegt auf einem anderen{ $waiting-kind ->
        [zero] { "" }
        [one] { ". " }Ein Foto oder Ordner wartet auf das Senden
       *[many] { ". " }{ $waiting } Fotos oder Ordner warten auf das Senden
    }
library-sign-problem =
    { $problem }{ $waiting-kind ->
        [zero] { "" }
        [one] { ". " }Ein Foto oder Ordner wartet auf das Senden
       *[many] { ". " }{ $waiting } Fotos oder Ordner warten auf das Senden
    }
library-sign-trash-problem =
    Jemand hat Fotos für alle entfernt, dabei gab es ein Problem: { $problem-kind ->
        [refresh-failed] Die Dateien wurden verschoben, aber die Bibliothek konnte nicht aktualisiert werden: { $technical-details }
        [recheck-photo-failed] Das Foto konnte vor der Verarbeitung nicht erneut geprüft werden: { $technical-details }
        [changed-before-processing] Katalog oder Dateien haben sich vor der Verarbeitung geändert. Die Einträge blieben erhalten. Versuchen Sie es erneut
        [catalog-changed-during-move] Der Katalog hat sich beim Verschieben der Dateien geändert. Die Einträge blieben erhalten, und es wurden keine weiteren Dateien verschoben
        [recheck-catalog-failed] Der Katalog konnte beim Verschieben der Dateien nicht erneut geprüft werden: { $technical-details }. Die Einträge blieben erhalten, und es wurden keine weiteren Dateien verschoben
        [move-failed] { $problem-path } konnte nicht in den Papierkorb verschoben werden: { $technical-details }
        [catalog-changed-retry] Der Katalog hat sich beim Verschieben der Dateien geändert. Die Einträge blieben erhalten. Versuchen Sie es erneut
        [catalog-remove-failed] Die Dateien wurden in den Papierkorb verschoben, aber die Einträge konnten nicht aus dem Katalog entfernt werden: { $technical-details }
        [same-file-as-companion] Das Original und die zugehörige Datei sind dieselbe Datei
        [compare-companion-failed] Das Original und die zugehörige Datei konnten nicht verglichen werden: { $technical-details }
        [inspect-sidecars-failed] Die Begleitdateien von { $problem-path } konnten nicht geprüft werden: { $technical-details }
        [sidecar-cataloged-as-photo] Die Begleitdatei { $problem-path } ist auch als Foto { $problem-other } im Katalog
        [check-sidecar-cataloged-failed] Es konnte nicht geprüft werden, ob die Begleitdatei { $problem-path } im Katalog ist: { $technical-details }
        [check-sidecar-ownership-failed] Die Zugehörigkeit der Begleitdatei { $problem-path } konnte nicht geprüft werden: { $technical-details }
        [sidecar-shared] Die Begleitdatei { $problem-path } wird auch von { $problem-other } verwendet. Wählen Sie jedes Foto aus, das sie verwendet
        [file-shared] { $problem-path } wird auch von { $problem-other } verwendet (Katalog-ID { $problem-catalog-id }). Wählen Sie jede virtuelle Kopie und jeden Verweis aus, bevor Sie die Datei in den Papierkorb verschieben
        [not-regular-file] { $problem-path } ist keine normale Datei
        [file-missing] { $problem-path } fehlt
        [file-inaccessible] Auf { $problem-path } kann nicht zugegriffen werden: { $technical-details }
        [check-shared-failed] Es konnte nicht geprüft werden, ob { $problem-path } mehrfach verwendet wird: { $technical-details }
        [duplicate-path-in-plan] { $problem-path } kommt im Löschplan mit mehreren Pfaden vor. Für die betroffenen Fotos wurde keine Datei verschoben
        [same-file-check-failed] Es konnte nicht geprüft werden, ob { $problem-path } und { $problem-other } dieselbe Datei sind: { $technical-details }. Für die betroffenen Fotos wurde keine Datei verschoben
       *[raw] { $technical-details }
    }
library-sign-waiting-files =
    Geteilt. Es fehlen noch die Dateien von { $count ->
        [one] { $count } Foto
       *[other] { $count } Fotos
    } von einem anderen Computer
library-sign-synced-time =
    Geteilt. Alles ist synchronisiert{ $time-kind ->
        [zero] { "" }
       *[nonzero] { ", zuletzt um " }{ $time }
    }
library-sign-syncing =
    Geteilt. Wird synchronisiert{ $waiting-kind ->
        [zero] { "" }
        [one] { ". " }Ein Foto oder Ordner wartet auf das Senden
       *[many] { ". " }{ $waiting } Fotos oder Ordner warten auf das Senden
    }

# Library awaited-photo previews.
library-awaited-video-short = Nicht auf diesem Computer
library-awaited-video-long = Dieses Video liegt auf einem anderen Computer. In diesem Projekt werden nur Vorschaubilder von Fotos geteilt
library-awaited-no-file-short = Datei noch nicht hier
library-awaited-no-file-long = Die Datei liegt auf einem anderen Computer. Sie kommt an, wenn Lumenark dort geöffnet ist
library-awaited-outdated-short = Wartet auf neue Vorschau
library-awaited-outdated-long = Jemand hat dieses Foto nach dem Erstellen der Vorschau bearbeitet. Eine neue kommt an, wenn Lumenark auf einem Computer mit dem Original geöffnet ist
library-awaited-preview-short = Vorschau
library-awaited-preview-original-long = Das Original ist unterwegs. Sie können das Foto bearbeiten, sobald es hier ist
library-awaited-preview-only-long = In diesem Projekt werden nur Vorschaubilder geteilt. Sie können das Foto bewerten und beschreiben, aber nicht bearbeiten

# Library shared-projects window. { $rights } and { $field } are stable
# app-side keys.
library-rights-name =
    { $rights ->
        [owner] Ihr eigenes
        [edit] Sie können bearbeiten
        [comment-and-rate] Sie können kommentieren und bewerten
       *[view] Sie können ansehen
    }
library-connect-hub = Verbinden Sie sich zuerst mit dem Hub, in den Einstellungen unter „Zusammenarbeit“
library-connect-hub-page = Verbinden Sie sich zuerst mit dem Hub, in den Einstellungen unter „Zusammenarbeit“.
library-shared-projects-title = Geteilte Projekte
library-shared-on-this-computer = Auf diesem Computer
library-shared-none-can-share = Keine. Um ein Projekt zu teilen, wählen Sie „Teilen…“ in seinem Menü.
library-shared-none-cannot-share = Keine. Um an einem Projekt teilzunehmen, geben Sie den Code einer Einladung ein.
library-waiting-for-hub = Warten auf den Hub…
library-shared-too-large =
    { $count ->
        [one] { $count } Foto kann
       *[other] { $count } Fotos können
    } nicht gesendet werden, weil der Hub keine Dateien dieser Größe annimmt
library-shared-show-photos = Fotos anzeigen
library-shared-decide = Entscheiden…
library-shared-delete-received = Empfangene Dateien löschen…
library-shared-keep-normal = Als normales Projekt behalten…
library-shared-keep-only-here = Nur hier behalten
library-shared-keep-only-here-hint = Die Änderungen nicht senden, die der Hub nicht angenommen hat. Andere sehen sie nicht
library-shared-only-in-hub = Nur im Hub
library-shared-none-other = Keine. Projekte, die Sie auf einem anderen Computer teilen oder denen Sie dort beitreten, erscheinen hier.
library-shared-add-to-computer = Zu diesem Computer hinzufügen
library-shared-join-with-code = Mit einem Code beitreten
library-shared-code-hint = Code einer Einladung
library-shared-join = Beitreten
library-share-question = „{ $name }“ teilen?
library-share-question-text =
    { $count ->
        [one] { $count } Foto wird
       *[other] { $count } Fotos werden
    } mit Bearbeitungen, Bewertungen, Stichwörtern, Beschreibungen, Standorten und Kommentaren an { $server } gesendet, spätere Änderungen ebenfalls. Wer diesen Hub betreibt, kann sie sehen.
library-share-send-originals = Originaldateien senden
library-share-originals-hint = Andere können die Fotos bearbeiten und sehen alle Bearbeitungen sofort.
library-share-previews-hint = Andere erhalten nur kleinere Bilder, die sie bewerten und beschreiben können.
library-share-files-hint = Dateien werden gesendet, solange Lumenark auf diesem Computer geöffnet ist.
action-share = Teilen
library-stop-sharing-question = Nicht mehr teilen?
library-stop-sharing-text =
    Es wird auf diesem Computer ein normales Projekt mit allen Fotos und Bearbeitungen. Noch nicht gesendete Änderungen bleiben nur hier.{ $without-kind ->
        [zero] { "" }
       *[nonzero]
            { "\u000A\u000A" }{ $without ->
                [one] Das Original von { $without } Foto liegt
               *[other] Die Originale von { $without } Fotos liegen
            } nicht auf diesem Computer. Es kommt nichts mehr an, und danach gibt es auch keine Vorschau mehr.
    }
library-stop-sharing-accept = Nicht mehr teilen
library-stop-for-everybody = Für alle
library-stop-for-everybody-hint = Andere behalten, was sie haben, erhalten aber keine Änderungen mehr.
library-leave-question = Projekt verlassen?
library-leave-text = Sie erhalten auf keinem Ihrer Computer mehr Änderungen. Der Eigentümer kann Sie wieder einladen. Ihre noch nicht gesendeten Änderungen bleiben nur hier.
action-leave = Verlassen
library-leave-delete-received = Empfangenes löschen
library-leave-delete-hint = Die Dateien der anderen kommen in den Papierkorb. Ihre Fotos und Ihre Bearbeitungen daran werden aus der Bibliothek entfernt. In Lumenark lässt sich das nicht rückgängig machen. Von Ihnen hinzugefügte Fotos bleiben.
library-leave-keep-hint = Es wird auf diesem Computer ein normales Projekt mit allen Fotos und Bearbeitungen.
library-delete-received-question = Empfangene Dateien löschen?
library-delete-received-text =
    Die Dateien von { $count ->
        [one] { $count } Foto
       *[other] { $count } Fotos
    } anderer kommen in den Papierkorb. Die Fotos und Ihre Bearbeitungen daran werden aus der Bibliothek entfernt. In Lumenark lässt sich das nicht rückgängig machen. Von Ihnen hinzugefügte Fotos bleiben.
library-keep-normal-question = Als normales Projekt behalten?
library-keep-normal-text = Alle Fotos und Bearbeitungen bleiben. Die Verbindung zum geteilten Projekt endet.
action-keep = Behalten
library-status-project-shared = „{ $name }“ ist geteilt
library-error-share-project = Das Projekt konnte nicht geteilt werden: { $technical-details }
library-status-project-not-shared = Das Projekt ist auf diesem Computer nicht mehr geteilt
library-error-stop-sharing = Das Teilen konnte nicht beendet werden: { $technical-details }
library-status-project-already-here = Dieses Projekt ist schon auf diesem Computer
library-status-receiving-project = „{ $name }“ wird empfangen
library-error-add-project = Das Projekt konnte nicht hinzugefügt werden: { $technical-details }
library-error-leave-project = Das Projekt konnte nicht verlassen werden: { $technical-details }
library-status-moving-received-files = Empfangene Dateien werden in den Papierkorb verschoben…
library-error-delete-received-files = Die empfangenen Dateien konnten nicht gelöscht werden: { $technical-details }
library-error-received-not-deleted =
    { $count ->
        [one] { $count } Foto konnte nicht gelöscht werden und bleibt
       *[other] { $count } Fotos konnten nicht gelöscht werden und bleiben
    } in der Bibliothek: { $problem-kind ->
        [refresh-failed] Die Dateien wurden verschoben, aber die Bibliothek konnte nicht aktualisiert werden: { $technical-details }
        [recheck-photo-failed] Das Foto konnte vor der Verarbeitung nicht erneut geprüft werden: { $technical-details }
        [changed-before-processing] Katalog oder Dateien haben sich vor der Verarbeitung geändert. Die Einträge blieben erhalten. Versuchen Sie es erneut
        [catalog-changed-during-move] Der Katalog hat sich beim Verschieben der Dateien geändert. Die Einträge blieben erhalten, und es wurden keine weiteren Dateien verschoben
        [recheck-catalog-failed] Der Katalog konnte beim Verschieben der Dateien nicht erneut geprüft werden: { $technical-details }. Die Einträge blieben erhalten, und es wurden keine weiteren Dateien verschoben
        [move-failed] { $problem-path } konnte nicht in den Papierkorb verschoben werden: { $technical-details }
        [catalog-changed-retry] Der Katalog hat sich beim Verschieben der Dateien geändert. Die Einträge blieben erhalten. Versuchen Sie es erneut
        [catalog-remove-failed] Die Dateien wurden in den Papierkorb verschoben, aber die Einträge konnten nicht aus dem Katalog entfernt werden: { $technical-details }
        [same-file-as-companion] Das Original und die zugehörige Datei sind dieselbe Datei
        [compare-companion-failed] Das Original und die zugehörige Datei konnten nicht verglichen werden: { $technical-details }
        [inspect-sidecars-failed] Die Begleitdateien von { $problem-path } konnten nicht geprüft werden: { $technical-details }
        [sidecar-cataloged-as-photo] Die Begleitdatei { $problem-path } ist auch als Foto { $problem-other } im Katalog
        [check-sidecar-cataloged-failed] Es konnte nicht geprüft werden, ob die Begleitdatei { $problem-path } im Katalog ist: { $technical-details }
        [check-sidecar-ownership-failed] Die Zugehörigkeit der Begleitdatei { $problem-path } konnte nicht geprüft werden: { $technical-details }
        [sidecar-shared] Die Begleitdatei { $problem-path } wird auch von { $problem-other } verwendet. Wählen Sie jedes Foto aus, das sie verwendet
        [file-shared] { $problem-path } wird auch von { $problem-other } verwendet (Katalog-ID { $problem-catalog-id }). Wählen Sie jede virtuelle Kopie und jeden Verweis aus, bevor Sie die Datei in den Papierkorb verschieben
        [not-regular-file] { $problem-path } ist keine normale Datei
        [file-missing] { $problem-path } fehlt
        [file-inaccessible] Auf { $problem-path } kann nicht zugegriffen werden: { $technical-details }
        [check-shared-failed] Es konnte nicht geprüft werden, ob { $problem-path } mehrfach verwendet wird: { $technical-details }
        [duplicate-path-in-plan] { $problem-path } kommt im Löschplan mit mehreren Pfaden vor. Für die betroffenen Fotos wurde keine Datei verschoben
        [same-file-check-failed] Es konnte nicht geprüft werden, ob { $problem-path } und { $problem-other } dieselbe Datei sind: { $technical-details }. Für die betroffenen Fotos wurde keine Datei verschoben
       *[raw] { $technical-details }
    }
library-status-removed-others =
    { $count ->
        [one] { $count } Foto
       *[other] { $count } Fotos
    } anderer von diesem Computer entfernt
library-status-changes-stay-here = Diese Änderungen bleiben nur auf diesem Computer
library-error-keep-changes = Die Änderungen konnten nicht behalten werden: { $technical-details }
library-error-store-project-settings = Die Einstellungen des Projekts konnten nicht gespeichert werden: { $technical-details }
library-member-rights =
    { $rights ->
        [view] Ansehen
        [comment-and-rate] Kommentieren und bewerten
        [edit] Bearbeiten
       *[owner] Eigentümer
    }
library-member-rights-hint =
    { $rights ->
        [view] Sie sehen die Fotos mit allen Bearbeitungen und erhalten die Dateien.
        [comment-and-rate] Sie können auch Kommentare schreiben, Sterne vergeben und Farben setzen.
       *[edit] Sie können alles ändern und auch Fotos hinzufügen und entfernen.
    }
library-members-owner-only = Nur der Eigentümer des Projekts kann Personen einladen und entfernen.
library-members-delete-files = Dateien für alle löschen
library-members-delete-files-hint = Entfernt jemand ein Foto aus dem Projekt, kommt die Datei, die andere erhalten haben, in deren Papierkorb. Selbst hinzugefügte Dateien bleiben immer, ebenso Fotos mit noch nicht gesendeten Änderungen. Ohne diese Option werden empfangene Dateien nie gelöscht.
library-members-header = Mitglieder
action-refresh = Aktualisieren
library-members-nobody = Sonst hat niemand Zugriff.
library-members-since = seit { $date }
library-members-remove = Entfernen…
library-members-invite = Jemanden einladen
library-members-no-permissions = Diese Version des Hubs kennt keine Berechtigungen, daher können alle Eingeladenen alles ändern. Aktualisieren Sie den Hub, um auszuwählen, was sie dürfen.
library-members-they-can = Darf
library-members-create-code = Code erstellen
library-members-invitation-text = Für eine Person, mit der Berechtigung „{ $rights }“. Er gilt noch { $minutes } Minuten.
library-members-invitation-hint = Sie braucht auch die Adresse des Hubs. Beides gibt sie in den Einstellungen unter „Zusammenarbeit“ ein, oder nur den Code unter „Geteilte Projekte“, wenn sie diesen Hub schon verwendet.
library-members-title = Personen in „{ $name }“
library-members-remove-question = { $name } aus dem Projekt entfernen?
library-members-remove-text = Die Person erhält auf keinem ihrer Computer mehr Änderungen. Bereits empfangene Dateien und Bearbeitungen bleiben bei ihr, und niemand kann sie zurückholen.
library-conflict-field =
    { $field ->
        [edits] Bearbeitungen
        [rating] Bewertung
        [color] Farbe
        [flag] Markierung
        [title] Titel
        [caption] Beschreibung
        [creator] Urheber
        [copyright] Copyright
        [location] Standort
        [capture-time] Aufnahmezeit
        [custom] Eigenes Feld
        [name] Name
       *[value] Wert
    }
library-conflict-value-none = Kein Wert
library-conflict-value-rating = { $value } von 5 Sternen
library-conflict-value-rejected = Abgelehnt
library-conflict-value-picked = Favorit
library-conflict-value-removed = Entfernt
library-conflicts-title = Von Ihnen und anderen geändert
library-conflicts-text = Sie und jemand anderes haben diese Werte gleichzeitig geändert. Ihre Fotos behalten Ihre Werte, bis Sie entscheiden, und die anderen behalten ihre.
library-conflicts-keep-mine = Alle eigenen behalten…
library-conflicts-use-theirs = Alle fremden übernehmen…
library-conflicts-field-of = { $field } von { $name }
library-conflicts-you = Sie
library-conflicts-keep-mine-button = Eigenen behalten
library-conflicts-use-theirs-button = Fremden übernehmen
library-conflicts-use-all-question = { $count } Werte von anderen übernehmen?
library-conflicts-keep-all-question = { $count } eigene Werte behalten?
library-conflicts-use-all-text = Ihre werden ersetzt. Ihre Bearbeitungen bleiben im Verlauf der Fotos, aber Ihre Bewertungen, Farben und Beschreibungen lassen sich nicht zurückholen.
library-conflicts-keep-all-text = Sie ersetzen die der anderen auf allen Computern. Bearbeitungen bleiben im Verlauf der Fotos.
library-conflicts-use-for-all = Für alle verwenden
library-error-read-conflicts = Die offenen Entscheidungen konnten nicht gelesen werden: { $technical-details }
library-error-store-decision = Ihre Entscheidung konnte nicht gespeichert werden: { $technical-details }

# Import progress, reports, views, and history merged from the parent branch.
import-summary =
    { $state ->
        [pending] Import nicht gestartet
        [running] Import läuft
        [interrupted] Import unterbrochen
        [failed] Import fehlgeschlagen
        [cancelled] Import gestoppt
       *[completed] Import beendet
    }: { $added } hinzugefügt{ $combined-kind ->
        [zero] { "" }
       *[nonzero] { ", " }{ $combined } JPEG mit RAW verbunden
    }{ $duplicates-kind ->
        [zero] { "" }
       *[nonzero] { ", " }{ $duplicates } schon in der Bibliothek
    }{ $found-again-kind ->
        [zero] { "" }
       *[nonzero] { ", " }{ $found-again } wiedergefunden
    }{ $replaced-kind ->
        [zero] { "" }
       *[nonzero] { ", " }{ $replaced } ersetzt
    }{ $with-sidecar-kind ->
        [zero] { "" }
       *[nonzero] { ", " }{ $with-sidecar } mit XMP-Begleitdatei
    }{ $unsupported-kind ->
        [zero] { "" }
       *[nonzero] { ", " }{ $unsupported } in anderen Formaten übersprungen
    }{ $failed-kind ->
        [zero] { "" }
       *[nonzero] { ", " }{ $failed } fehlgeschlagen
    }{ $not-removed-kind ->
        [zero] { "" }
       *[nonzero] { ", " }{ $not-removed } nicht aus der Quelle entfernt
    }{ $developed-kind ->
        [zero] { "" }
       *[nonzero] { ", " }{ $developed } mit Bearbeitungen anderer Programme
    }{ $left-kind ->
        [zero] { "" }
       *[nonzero] { ", " }{ $left } übrig
    }
import-summary-with-card =
    { $problem-kind ->
        [none] { "" }
       *[present] { $problem }.{ " " }
    }{ $card ->
        [ejected] Sie können die Speicherkarte jetzt entfernen
       *[not-ejected] Die Speicherkarte wurde nicht ausgeworfen
    }
import-report-title = Importbericht
import-report-not-imported = Nicht importiert
import-report-not-removed = Importiert, aber noch auf der Kamera oder Karte
import-report-not-ejected = Nicht ausgeworfen. Schließen Sie Programme, die die Karte verwenden, auch Fenster des Dateimanagers, die sie zeigen. Werfen Sie sie dann im Dateimanager aus, bevor Sie sie entfernen
import-report-failed-sidecars = Ohne XMP-Begleitdatei importiert
import-report-comment-issues = Ohne Kommentare importiert (Standardmetadaten blieben erhalten)
import-report-foreign-edits-title = Bearbeitungen anderer Programme gefunden
import-report-foreign-edits-description = Unterstützte globale Felder werden importiert, wenn möglich. Fremde XMP-Daten bleiben in den Dateien.
import-report-foreign-edit-count =
    { $name }: { $count ->
        [one] { $count } Foto
       *[other] { $count } Fotos
    }
import-report-develop-title = Kompatibilität fremder Bearbeitungen
import-report-develop-summary =
    { $image } — { $source } (Zuordnung v{ $mapping-version }, Prozess { $process-kind ->
        [version] { $process }
        [assumed-2012] vermutlich 2012
       *[unknown] unbekannt
    })
import-report-develop-counts =
    { $mapped } zugeordnet, { $changed } geändert; { $applied ->
        [applied] angewendet
       *[not-applied] nicht angewendet
    }
status-importing-photos = Fotos werden importiert…
status-import-stopping = Wird gestoppt…
import-action-stop = Import stoppen
import-stop-question = Diesen Import stoppen?
import-stop-text = { $done } von { $total } Dateien sind fertig. Bereits importierte Fotos bleiben in der Bibliothek, und Sie können später mit den übrigen fortfahren. Der Import läuft weiter, bis Sie entscheiden.
import-stop-decline = Weiter importieren
import-progress = { $done } von { $total }
import-job-problem =
    { $state ->
        [pending] Import nicht gestartet
        [running] Import läuft
        [interrupted] Import unterbrochen
        [failed] Import fehlgeschlagen
        [cancelled] Import gestoppt
       *[completed] Import beendet
    }: { $technical-details }
error-import-not-finished = Der Import ist nicht abgeschlossen: { $technical-details }
error-import-history-read = Die letzten Importe konnten nicht gelesen werden: { $technical-details }
error-import-history = Der Importverlauf konnte nicht aktualisiert werden: { $technical-details }
import-interrupted = Ein Import wurde unterbrochen
import-left-to-import =
    Noch { $count ->
        [one] { $count } Foto
       *[other] { $count } Fotos
    } zu importieren
import-action-show = Anzeigen
import-action-continue = Fortfahren
import-action-continue-import = Import fortsetzen
import-continue-hint = Den Rest mit denselben Optionen importieren
import-interrupted-count =
    { $count ->
        [one] { $count } Import wurde unterbrochen
       *[other] { $count } Importe wurden unterbrochen
    }
import-history-title = Importverlauf
import-history-preserved = Fotos bleiben in der Bibliothek, wenn Sie einen Import aus dieser Liste entfernen.
import-history-empty = Noch keine Importe
import-history-running = Der Import läuft. Die Statusleiste zeigt den Fortschritt
import-history-unreadable = Diese können nicht gelesen werden
import-action-retry-failed = Fehlgeschlagene erneut versuchen
import-retry-hint = Die fehlgeschlagenen Dateien erneut importieren, zum Beispiel wenn wieder Platz auf dem Datenträger ist
import-action-show-report = Bericht anzeigen
import-report-hint = Die Dateien mit Problemen auflisten
import-action-remove = Entfernen
import-remove-hint = Diesen Import vergessen. Fotos bleiben in der Bibliothek
import-wait-finished = Warten Sie, bis der laufende Import beendet ist

import-dropped-files = { $count ->
    [one] 1 abgelegte Datei
   *[other] { $count } abgelegte Dateien
}

import-drop-mixed = Legen Sie entweder Dateien oder einen einzelnen Ordner ab, um sie zu importieren
import-none = Ohne
import-button =
    { $files-kind ->
        [photos]
            { $photos ->
                [one] { $photos } Foto
               *[other] { $photos } Fotos
            }
        [videos]
            { $videos ->
                [one] { $videos } Video
               *[other] { $videos } Videos
            }
       *[both]
            { $photos ->
                [one] { $photos } Foto
               *[other] { $photos } Fotos
            } und { $videos ->
                [one] { $videos } Video
               *[other] { $videos } Videos
            }
    } importieren{ $skipped-kind ->
        [zero] { "" }
       *[nonzero] { ", " }{ $skipped } überspringen
    }
import-folder-in-library = Ordner in der Bibliothek
import-create-folder-inside = Darin einen neuen Ordner erstellen
import-create-folder = Neuen Ordner erstellen
import-folder-name-hint = Name des Ordners
import-missing-select-photos = Wählen Sie zuerst die Fotos für den Import aus
import-missing-destination = Wählen Sie zuerst den Ordner für die Fotos
import-missing-folder-name = Geben Sie zuerst einen Namen für den neuen Ordner ein
import-from = Von
import-folder-with-photos = Ordner mit Fotos
import-memory-card = Speicherkarte: { $name }
import-camera = Kamera: { $name }
import-looking-for-devices = Kameras und Speicherkarten werden gesucht…
import-no-devices = Es ist keine Kamera oder Speicherkarte verbunden.
import-search-again = Erneut suchen
import-include-subfolders = Unterordner einschließen
import-create-source-folders = Die Ordner der Quelle erstellen
import-only-new-photos = Nur neue Fotos
import-only-show-new-photos = Nur neue Fotos anzeigen
import-all-formats = Alle Formate
import-select-all = Alle auswählen
import-select-none = Auswahl aufheben
import-photo-size-hint = Größe der Fotos
import-compare-library =
    { $count ->
        [one] { $count } Foto
       *[other] { $count } Fotos
    } mit der Bibliothek vergleichen…
import-compare-library-hint = Die Bibliothek enthält diese Fotos vielleicht schon. Wählen Sie, ob sie übersprungen werden, das Foto in der Bibliothek ersetzen oder beide bleiben
import-filter-shown = { $shown } von { $all } angezeigt, { $selected } ausgewählt
import-comparing-library = Vergleich mit der Bibliothek: { $checked } von { $all }
import-looking-similar = Ähnliche Fotos werden gesucht: noch { $count }
import-library-not-compared =
    { $count ->
        [one] { $count } Foto
       *[other] { $count } Fotos
    } der Bibliothek noch nicht verglichen
import-unsupported-count = In anderen Formaten: { $count }
import-exports-left-out = Ordner mit Exporten, nicht angezeigt: { $count }
import-exports-left-out-hint = Exporte von Projekten sind keine Fotos zum Importieren. Wählen Sie einen solchen Ordner selbst als Quelle, um sie zu importieren.
import-unreadable-folders = Nicht lesbare Ordner: { $count }
import-not-read = Nicht gelesen
import-looking-for-photos = Fotos werden gesucht…
import-choose-source = Wählen Sie eine Kamera oder einen Ordner mit Fotos.
import-no-photos = Hier sind keine Fotos.
import-no-filter-match = Kein Foto entspricht dem Filter.
import-compare-with-library = Mit der Bibliothek vergleichen
import-compare-with-similar-new = Mit ähnlichen neuen Fotos vergleichen
import-compare-with-similar-new-ellipsis = Mit ähnlichen neuen Fotos vergleichen…
import-compare-with-library-ellipsis = Mit der Bibliothek vergleichen…
import-choose = Wählen…
import-combine-raw-jpeg = RAW und JPEG verbinden
import-combine-raw-jpeg-hint = Eine RAW- und eine JPEG- oder HEIC-Datei mit demselben Namen im selben Ordner werden zu einem Foto. Lumenark bearbeitet die RAW-Datei und behält die andere dabei
import-include-videos = Videos einschließen
import-include-videos-hint = Videos erhalten Bewertungen, Stichwörter und Ordner wie Fotos. Sie öffnen sich im Standardplayer des Systems
import-look-for-similar = Ähnliche Fotos suchen
import-find-similar-hint = Zeigt neue Fotos, die ähnlich aussehen, als einen Stapel und markiert Fotos, die denen der Bibliothek ähneln. Dafür wird jedes Foto gelesen, was länger dauert. Ähnliche Fotos werden importiert, wenn Sie nichts anderes entscheiden
import-similar-library-hint = Ähnliche Fotos werden nur gefunden, wenn die Bibliothek schon verglichen wurde. Verwenden Sie dafür „Ähnliche Fotos suchen…“ in der Bibliothek
import-leave-files = An ihrem Platz lassen
import-camera-copy-disabled-hint = Fotos auf einer Kamera oder Speicherkarte müssen kopiert werden, weil sie nicht immer verbunden ist
import-copy-to-folder = In einen Ordner kopieren
import-source-stays = Die Quelle bleibt unverändert
import-move-to-folder = In einen Ordner verschieben
import-move-hint = Jedes Foto wird nach dem Prüfen seiner Kopie aus der Quelle gelöscht
import-destination-folder = Ordner für die Fotos
import-by-date = Unterordner für Jahr, Monat und Tag verwenden
import-eject-card = Speicherkarte nach dem Import auswerfen
import-eject-card-hint = Danach können Sie die Karte entfernen, und das Lesegerät bleibt für die nächste bereit. Bei Kameras am USB-Anschluss gibt es nichts auszuwerfen
import-back-to-library-hint = Zurück zur Bibliothek (Esc)
import-folder-missing = Diesen Ordner gibt es nicht: { $path }
import-project-folder = Im Ordner des Projekts auf dem Datenträger
import-project-folder-hint = Vorgeschlagen, weil die Fotos für dieses Projekt sind. Dateien, die schon in seinem Ordner liegen, bleiben dort. Eine andere Wahl gilt nur für dieses Mal.
import-new-photos = Neue Fotos
import-preset = Vorgabe
import-edits = Bearbeitungen
import-keywords = Stichwörter
import-keywords-example-hint = Kunde X, Orte/Italien
import-keywords-separator-hint = Durch Kommas getrennt. Ein / ordnet ein Stichwort einem anderen unter
import-metadata = Metadaten
import-template-deleted = Eine gelöschte Vorlage
import-custom-template-hint = Füllt eigene Felder aus, für die die Fotos keinen Wert haben
import-same-as-previous = Wie beim vorherigen Foto
import-previous-edits-hint = Seine Anpassungen, ohne Ebenen, Reparaturen und Zuschnitt
import-no-develop-presets = Speichern Sie Vorgaben unter „Entwickeln“, um sie hier zu wählen
import-only-watched-folder = Nur für einen überwachten Ordner
import-delete = Löschen
import-delete-preset-hint = Die Bibliothek ändert sich nicht
import-save-ellipsis = Speichern…
import-save-preset-hint = Die Auswahl unten speichern, um sie wieder zu verwenden
import-preset-name-hint = Name der Vorgabe
import-action-save = Speichern
import-action-replace = Ersetzen
import-save-presets-error = Die Vorgaben konnten nicht gespeichert werden: { $technical-details }
import-edits-as-imported = Wie importiert
import-edits-from-library = Die des Fotos in der Bibliothek
import-choice-name =
    { $choice ->
        [skip] Überspringen
        [replace] Ersetzen
        [keep-both] Beide behalten
       *[undecided] Offen
    }
import-choice-description =
    { $choice ->
        [skip] Nur das Foto in der Bibliothek behalten
        [replace] Die neue Datei verwenden, mit Bearbeitungen und Bewertung der Bibliothek
       *[keep-both] Die neue Datei als weiteres Foto importieren
    }
import-badge =
    { $kind ->
        [replaces] Ersetzt
        [keep-both] Beide behalten
        [keep] Behalten
        [in-library] In Bibliothek
        [same-shot] Aufnahme in Bibliothek
        [similar-in-library] Ähnlich in Bibliothek
        [similar-new] Ähnliches neues Foto
        [sharpest] Schärfer
        [stays] Bleibt
       *[similar] Ähnlich
    }
import-review-title =
    { $side ->
        [new-file] Neue Datei
        [in-library] In der Bibliothek
        [stays] Bleibt
       *[similar] Ähnlich
    }
import-facts-label =
    { $field ->
        [name] Name
        [pixels] Pixel
        [file-size] Dateigröße
        [taken] Aufgenommen
        [folder] Ordner
       *[edits] Bearbeitungen
    }
import-edits-text =
    { $state ->
        [edited] Bearbeitet
       *[not-edited] Nicht bearbeitet
    }{ $rating-kind ->
        [zero] { "" }
       *[nonzero] { ", " }{ $rating }
    }{ $variant-kind ->
        [zero] { "" }
       *[nonzero] { ", " }virtuelle Kopie { $variant }
    }
import-loading = Wird geladen…
import-only-small-preview = Nur die kleine Vorschau, bis es importiert ist
import-all-photos = Alle Fotos
import-back-to-all-photos-hint = Zurück zu allen Fotos (Esc)
import-previous-photo-hint = Vorheriges Foto (Pfeiltaste links)
import-next-photo-hint = Nächstes Foto (Pfeiltaste rechts)
import-review-similar-look = Sieht ähnlich aus. Es kann eine Kopie sein oder ein anderes Foto desselben Motivs
import-review-same-shot = Gleicher Name und gleiche Zeit, aber eine andere Datei
import-review-camera-same = Gleicher Name, gleiche Größe und Zeit
import-review-identical = Die Dateien sind identisch
import-copy-number = Kopie { $number }
import-choice-shortcut-hint =
    { $choice ->
        [skip] Taste { $number }
        [replace] Die bisherige Datei wird nicht gelöscht. Virtuelle Kopien verwenden ebenfalls die neue Datei. Taste { $number }
       *[keep-both] Das Foto in der Bibliothek ändert sich nicht. Taste { $number }
    }
import-choice-disabled-hint = Die Bibliothek hat diese Datei als JPEG eines RAW-Fotos, oder nur eine von beiden ist eine RAW-Datei. Dieselben Bearbeitungen würden nicht passen
import-use-choice-for-all =
    „{ $choice ->
        [skip] Überspringen
        [replace] Ersetzen
       *[keep-both] Beide behalten
    }“ für alle { $count } { $kind ->
        [identical] identischen
       *[matching] passenden
    } Fotos verwenden
import-duplicate-counts =
    { $skip-kind ->
        [zero] { "" }
       *[nonzero] Überspringen: { $skip }
    }{ $replace-kind ->
        [zero] { "" }
       *[nonzero]
            { $skip-kind ->
                [zero] { "" }
               *[nonzero] { " · " }
            }Ersetzen: { $replace }
    }{ $keep-both-kind ->
        [zero] { "" }
       *[nonzero]
            { $skip-kind ->
                [zero]
                    { $replace-kind ->
                        [zero] { "" }
                       *[nonzero] { " · " }
                    }
               *[nonzero] { " · " }
            }Beide behalten: { $keep-both }
    }
import-watch-folder-with-new-photos = Ordner mit neuen Fotos
import-watch-combine-hint = Die RAW- und die JPEG-Datei einer Aufnahme werden zu einem Foto
import-watch-show-each-large = Jedes neue Foto groß anzeigen
import-watch-description = Neue Fotos in diesem Ordner werden sofort importiert. Wählen Sie den Ordner, in dem die Software Ihrer Kamera die Fotos speichert.
import-watch-folder-to-watch = Zu überwachender Ordner
import-watch-import-existing = Bereits vorhandene Fotos importieren
import-watch-missing-folder = Wählen Sie zuerst den zu überwachenden Ordner
import-watch-title = Ordner überwachen
import-watch-start = Überwachung starten
import-watching = { $folder } wird überwacht
import-watching-without-exports = { $folder } wird überwacht, ohne die Exporte von Projekten
import-watch-session-ended =
    Die Sitzung ist beendet: { $count ->
        [one] { $count } Foto
       *[other] { $count } Fotos
    } hinzugefügt
import-watch-stopped =
    Überwachung des Ordners beendet: { $count ->
        [one] { $count } Foto
       *[other] { $count } Fotos
    } hinzugefügt
import-watch-internal-error = Überwachung des Ordners beendet: Es gab einen internen Fehler
import-watch-new-photos =
    Neue Fotos: { $count ->
        [one] { $count } Foto
       *[other] { $count } Fotos
    }
import-watch-stop = Überwachung beenden
import-watch-show-new-photos = Neue Fotos anzeigen
import-watch-show-new-photos-hint = Jedes neue Foto groß anzeigen, solange die Bibliothek geöffnet ist
import-watch-not-imported = { $count } nicht importiert
import-watch-retry-hint = Wird automatisch erneut versucht
import-watch-unavailable = Überwachter Ordner nicht verfügbar
import-watch-session-count = { $name }: { $count } neu
import-watch-folder-count = { $name } wird überwacht: { $count } neu

# Tethered sessions. Session names, camera models, firmware versions, setting
# values of the camera, and raw diagnostics are values and remain verbatim.
# Select keys are stable app values, not English text. The storage keys match
# the stable capturetarget values of the camera contract.
import-tether-folder-hint = Ordner für alle Sitzungen
import-tether-subfolders =
    { $subfolders ->
        [none] Keine Unterordner
        [by-hour] Ein Unterordner pro Stunde
       *[by-shot-number] Ein Unterordner für je 100 Aufnahmen
    }
import-tether-missing-library = Installieren Sie zuerst libgphoto2
import-tether-missing-session-name = Geben Sie zuerst einen Namen für die Sitzung ein
import-tether-missing-folder = Wählen Sie zuerst, wo die Fotos gespeichert werden
import-tether-install-macos = Installieren Sie es mit Homebrew: brew install libgphoto2
import-tether-install-linux = Installieren Sie das Paket libgphoto2 (Fedora) oder libgphoto2-6 (Debian und Ubuntu)
import-tether-library-missing = Zum Steuern von Kameras wird die freie Bibliothek libgphoto2 benötigt. Sie wurde nicht gefunden.
import-tether-error-library-missing = libgphoto2 ist nicht installiert: { $technical-details }
import-tether-error-in-use = Ein anderes Programm verwendet die Kamera. Schließen Sie Programme, die ihre Fotos anzeigen
import-tether-error-disconnected = Die Verbindung zur Kamera wurde unterbrochen
import-tether-error-busy = Die Kamera ist beschäftigt
import-tether-error-not-supported = Die Kamera unterstützt das nicht
import-tether-check-again = Erneut prüfen
import-tether-watch-works = „Ordner überwachen…“ funktioniert auch ohne sie.
import-tether-description = Die Fotos einer Sitzung werden in einem eigenen Ordner gespeichert und importiert.
import-tether-session-label = Sitzung
import-tether-session-name-hint = Name der Sitzung
import-tether-save-folder-in = Ordner speichern in
import-tether-session-exists = Diese Sitzung gibt es schon. Sie wird fortgesetzt.
import-tether-session-title = Sitzung mit verbundener Kamera
import-tether-start-session = Sitzung starten
import-tether-next-photos-title = Nächste Fotos
import-tether-next-photos-description = Was die nächsten Fotos dieser Sitzung beim Import erhalten.
import-tether-use-for-next = Für nächste Fotos verwenden
import-tether-setting-name =
    { $kind ->
        [shutter-speed] Belichtungszeit
        [aperture] Blende
        [iso] ISO
        [exposure-compensation] Belichtungskorrektur
        [white-balance] Weißabgleich
        [focus-mode] Fokusmodus
       *[storage] Fotos speichern auf
    }
import-tether-setting-short-name =
    { $kind ->
        [iso] ISO
        [exposure-compensation] ±
        [white-balance] WA
        [focus-mode] Fokus
       *[storage] Speichern
    }
import-tether-setting-fixed-hint = { $name }, von der Kamera gewählt
import-tether-storage-choice =
    { $storage ->
        [internal-ram] Nur dieser Computer
       *[memory-card] Auch die Speicherkarte
    }
import-tether-capturing = Aufnahme läuft…
import-tether-capture = Auslösen
import-tether-take-photo = Ein Foto aufnehmen
import-tether-firmware = Firmware { $version }
import-tether-firmware-unknown = Firmware unbekannt
import-tether-live-view = Live-View
import-tether-connecting = Wird verbunden…
import-tether-disconnect = Trennen
import-tether-session-ellipsis = Kamera verbinden…
import-tether-button-hint = Eine per USB verbundene Kamera steuern und ihre Fotos sofort importieren
import-tether-session-started = „{ $name }“ gestartet
import-tether-camera-lost = { $model }: { $technical-details }
import-tether-saving = Die letzten Fotos werden gespeichert…
import-tether-connect-hint = Verbinden Sie eine Kamera mit einem USB-Kabel, und schalten Sie sie ein.
import-tether-connect-camera = { $model } verbinden
import-tether-next-photos-hint = Bearbeitungen und Stichwörter für die nächsten Fotos wählen
import-tether-next-photos-ellipsis = Nächste Fotos…
import-tether-end-session = Sitzung beenden
import-tether-live-view-of = Live-View von { $model }
import-tether-close-live-view = Live-View schließen

# Stacks in the import view: new photos that look similar are shown as one photo
# until the user opens them. "Decided" groups have a choice for each photo.
import-stacks-toggle = Ähnliche Fotos stapeln
import-stacks-toggle-hint = Neue Fotos, die ähnlich aussehen, als eines anzeigen. Alle werden importiert, wenn Sie nichts anderes entscheiden
import-groups-decided =
    { $groups ->
        [one] { $groups } Gruppe
       *[other] { $groups } Gruppen
    }, { $decided } entschieden
import-groups-review = Gruppen durchsehen…
import-groups-review-hint = Ähnliche neue Fotos nebeneinander vergleichen und auswählen, welche importiert werden

# Short labels on a small photo.
import-stack-identical = Identische Dateien
import-stack-burst = Serie · { $seconds } s
import-stack-same-time = Gleiche Zeit
import-stack-similar = Ähnlich

# The same for the title of an open stack.
import-stack-title-identical =
    { $count ->
        [one] { $count } identische Datei
       *[other] { $count } identische Dateien
    }
import-stack-title-burst =
    Serie · { $count ->
        [one] { $count } Foto
       *[other] { $count } Fotos
    } in { $seconds } s
import-stack-title-same-time =
    { $count ->
        [one] { $count } ähnliches Foto
       *[other] { $count } ähnliche Fotos
    } mit gleicher Zeit
import-stack-title-similar =
    { $count ->
        [one] { $count } ähnliches Foto
       *[other] { $count } ähnliche Fotos
    }

# How many photos of a stack are imported.
import-stack-imported = { $imported } von { $count }
import-stack-library = { $count } ähnliche in der Bibliothek
import-stack-open-hint = Klicken, um alle anzuzeigen
import-stack-close-hint = Klicken, um sie wieder auszublenden
import-stack-compare = Vergleichen…
import-stack-compare-hint = Diese Fotos nebeneinander vergleichen (Leertaste)
import-stack-keep-all = Alle behalten
import-stack-keep-all-hint = Alle importieren, auch identische Dateien, und nicht mehr zusammen finden
import-stack-collapse = Zuklappen
import-stack-collapse-hint = Wieder als einen Stapel anzeigen (Esc)

import-open-large = Groß öffnen
import-open-large-hint = Dieses Foto groß ansehen (Doppelklick)
import-open-large-tip = Doppelklicken Sie auf ein Foto, um es groß zu sehen
import-large-import = Importieren
import-large-import-text = Dieses Foto importieren
import-large-skip-text = Dieses Foto nicht importieren
import-large-in-library-hint = Die Bibliothek verwendet diese Datei bereits
import-large-copying = Wird von der Kamera kopiert, um es groß zu zeigen…
import-large-video = Videos können nach dem Import abgespielt werden

# Comparing the photos of a group with the best one so far. The best photo is on
# the left, and the photo to decide about is on the right.
import-group-best = Bisher bestes
import-group-number = Gruppe { $number } von { $total }
import-group-counts = { $kept } behalten · { $skipped } übersprungen · { $undecided } offen
import-group-previous-hint = Vorherige Gruppe (Pfeiltaste nach oben)
import-group-next-hint = Nächste Gruppe (Pfeiltaste nach unten)
import-group-skip = Überspringen
import-group-skip-text = Das rechte Foto nicht importieren
import-group-skip-hint = Die Datei bleibt, wo sie ist
import-group-keep = Behalten
import-group-keep-text = Beide importieren und nicht mehr zusammen finden
import-group-keep-hint = Fotos ohne Entscheidung werden auch importiert, aber die Bibliothek findet sie wieder
import-group-better = Besser
import-group-better-text = Die übrigen mit dem rechten Foto vergleichen
import-group-better-hint = Es wird das bisher beste Foto. Über das vorherige entscheiden Sie später
import-group-undecided = Offen
import-group-skip-rest = Übrige überspringen
import-group-skip-rest-hint = Nur das beste Foto dieser Gruppe importieren und die, die Sie behalten haben
import-group-keep-rest = Übrige behalten
import-group-keep-rest-hint = Alle Fotos dieser Gruppe behalten, über die Sie nicht entschieden haben
import-group-undo = Rückgängig
import-group-undo-hint = Die letzte Entscheidung zurücknehmen (Strg+Z, oder Cmd+Z auf einem Mac)

# A button with the key that does the same, like "Skip (X)".
import-group-with-key = { $action } ({ $key })

# The title of a photo that is clearly sharper than others of its group.
import-group-sharpest = { $title } · Schärfer
import-sharpest-hint = Deutlich schärfer als andere Fotos dieser Gruppe. Prüfen Sie Gesichter selbst, weil auch ein scharfer Hintergrund zählt
# Faces in similar photos. These are only guesses, so the texts say "seem".
faces-sharper = Gesicht schärfer
faces-sharper-hint = Die Gesichter sind deutlich schärfer als in anderen Fotos dieser Gruppe
faces-closed-eyes = Augen zu: { $count }
faces-closed-eyes-hint =
    { $count ->
        [one] Eine Person scheint die Augen geschlossen zu haben
       *[other] { $count } Personen scheinen die Augen geschlossen zu haben
    }
# The title of a photo, and something that is known about it.
faces-title = { $title } · { $hint }
# On the face of somebody who seems to have closed eyes.
faces-closed = Augen zu?
faces-large = Gesichter
faces-large-hint = Gesichter groß statt der Fotos zeigen, oder wieder die Fotos
faces-measuring = Schärfe und Gesichter werden verglichen…
import-find-faces = Gesichter ähnlicher Fotos vergleichen
import-find-faces-hint = Markiert Fotos mit schärferen Gesichtern oder geschlossenen Augen, auch in der Bibliothek. Das geschieht auf Ihrem Computer, und niemand wird erkannt
import-group-identical-hint = Nur eine dieser Dateien wird importiert, wenn Sie nicht mehr behalten
import-groups-all-decided = Sie haben über alle Gruppen entschieden

# Develop shell: the tool tabs beside the photo. Widget and scroll identities
# use the stable DevelopTab key, never these labels.
develop-tab-looks = Looks
develop-tab-light = Licht
develop-tab-color = Farbe
develop-tab-detail = Detail
develop-tab-mask = Maske
develop-tab-lens = Optik
develop-tab-crop = Schnitt
develop-tab-history = Verlauf
develop-tab-looks-help = Kameraprofil, Looks und Vorgaben
develop-tab-light-help = Belichtung, Kontrast und Kurven
develop-tab-color-help = Weißabgleich, Sättigung, Schwarzweiß, einzelne Farben und Color Grading
develop-tab-detail-help = Schärfen, Rauschminderung, glatte Haut, Vignette und Körnung
develop-tab-mask-help = Deckkraft, Füllmethode und Bereich der ausgewählten Ebene
develop-tab-lens-help = Verzeichnung, Farbsäume und dunkle Ecken korrigieren
develop-tab-crop-help = Foto zuschneiden, gerade richten, drehen oder spiegeln und die Perspektive korrigieren
develop-tab-history-photo-help = Schnappschüsse, Bearbeitungsschritte und Infos zum Foto

# Develop photo info, in the History tab. The values are raw data: filenames, camera and lens
# metadata, coordinates, and dimensions stay verbatim.
develop-info-title = Info
develop-info-file = Datei
develop-info-format = Format
develop-info-size = Größe
develop-info-cropped = Zugeschnitten
develop-info-enlarged = Vergrößert
develop-info-hdr = HDR

# { $stops } is the raw number of stops, formatted by the app.
develop-info-hdr-value = Lichter bis zu { $stops } Blendenstufen über Weiß
develop-info-taken = Aufgenommen
develop-info-camera = Kamera
develop-info-lens = Objektiv
develop-info-focal-length = Brennweite
develop-info-aperture = Blende
develop-info-iso = ISO
develop-info-shutter = Belichtung
develop-info-location = Standort
develop-info-focus-area = Fokusbereich
develop-info-focus-distance = Fokusabstand

# Develop history panel chrome.
develop-history-snapshot-name-hint = Name des Schnappschusses
develop-history-new-snapshot = Neuer Schnappschuss
develop-history-rename-snapshot = Schnappschuss umbenennen
develop-history-snapshots-section = Schnappschüsse
develop-history-steps-section = Schritte

# Develop history step descriptors. Services deliver presentation-neutral
# descriptors, and these complete messages format them. Snapshot names, author
# names, look names, and layer names are raw values and stay verbatim in their
# arguments. Summaries take each part as a complete message in a named
# argument, so translations can reorder them.
develop-history-unedited = Unbearbeitet
develop-history-first-edits = Erste Bearbeitungen
develop-history-back = Zurück zu einem früheren Schritt
develop-history-one-part = { $part }
develop-history-two-parts = { $first }, { $second }
develop-history-count =
    { $count ->
        [one] { $count } Änderung
       *[other] { $count } Änderungen
    }
develop-history-author = { $author }: { $step }
develop-history-part-camera-profile = Kameraprofil
develop-history-part-ai-noise-removal = KI-Entrauschen
develop-history-part-ai-enlargement = KI-Vergrößerung
develop-history-part-repair = Reparatur
develop-history-part-lens-correction = Objektivkorrektur
develop-history-part-crop = Zuschnitt

# { $kind } is a stable select key of the adjustment group, not display text.
# Shared with the adjustments panels through the same stable mapping.
develop-adjustment-name =
    { $kind ->
        [noise-reduction] Rauschminderung
        [skin] Haut
        [white-balance] Weißabgleich
        [light] Licht
        [curves] Kurven
        [mixer] Farbmischer
        [black-white] Schwarzweiß
        [color] Farbe
        [grading] Color Grading
        [sharpening] Schärfen
        [vignette] Vignette
       *[grain] Körnung
    }

# { $slider } is a stable select key of the light slider, not display text.
develop-light-slider-name =
    { $slider ->
        [exposure] Belichtung
        [brightness] Helligkeit
        [contrast] Kontrast
        [highlights] Lichter
        [shadows] Tiefen
        [whites] Weiß
       *[blacks] Schwarz
    }

# { $name } is the raw look name.
develop-history-part-look = Look „{ $name }“
develop-history-part-no-look = Kein Look

# { $name } is the raw layer name.
develop-history-part-layer-added-one = „{ $name }“ hinzufügen
develop-history-part-layer-added-count =
    { $count ->
        [one] { $count } Ebene
       *[other] { $count } Ebenen
    } hinzufügen
develop-history-part-layer-removed-one = „{ $name }“ löschen
develop-history-part-layer-removed-count =
    { $count ->
        [one] { $count } Ebene
       *[other] { $count } Ebenen
    } löschen
develop-history-part-layers-changed = Ebenen
# { $change } is what changed about the layer, such as "Color" or "3 changes". The five texts below can be there.
develop-history-part-layer-changed = „{ $name }“: { $change }
develop-history-part-layer-shown = Eingeblendet
develop-history-part-layer-hidden = Ausgeblendet
develop-history-part-layer-name = Name
develop-history-part-layer-color-tag = Farbmarkierung
develop-history-part-layer-effect = Effekt
develop-history-part-layer-order = Reihenfolge der Ebenen

# Develop editor shell: dock titles, the variant selector, and statuses.
# Variant numbers, missing add-on names, and diagnostics are raw values and
# stay verbatim in their arguments. Mixer colors use stable select keys.
develop-dock-layers = Ebenen
develop-variant-original = Original
develop-variant-copy = Kopie { $number }
develop-variant-new-copy = Neue virtuelle Kopie
develop-variant-new-copy-hint = Dasselbe Foto auf andere Weise bearbeiten. Die Datei wird nicht kopiert
develop-status-variant-created = Virtuelle Kopie { $number } erstellt
develop-error-variant-create = Die virtuelle Kopie konnte nicht erstellt werden: { $technical-details }

# { $kind } is a stable select key, not display text; { $number } is the raw
# variant number, supplied for both branches. The status keeps only these
# stable values, so it rerenders after a language change.
develop-status-variant-shown =
    { $kind ->
        [original] Angezeigt: Original
       *[copy] Angezeigt: Kopie { $number }
    }
develop-error-variant-open = Die Kopie konnte nicht geöffnet werden: { $technical-details }
develop-error-histogram = Das Histogramm konnte nicht berechnet werden: { $technical-details }
develop-no-photo-open = Kein Foto geöffnet
develop-background-title = Hintergrund
develop-background-hint = Ändert das ganze Foto. Fügen Sie eine Ebene hinzu, um einen Teil zu ändern.
develop-dust-repair-count =
    { $count ->
        [one] { $count } Reparatur
       *[other] { $count } Reparaturen
    }
develop-error-preview-update = Die Vorschau konnte nicht aktualisiert werden: { $technical-details }
develop-error-preview-before-update = Die Vorher-Vorschau konnte nicht aktualisiert werden: { $technical-details }
develop-error-mask-edit = Die Maske konnte nicht bearbeitet werden: { $technical-details }
develop-status-no-mixer-color = Hier gibt es keine Farbe zum Ändern. Klicken Sie auf etwas weniger Graues
develop-error-mixer-color-pick = Die Farbe für den Farbmischer konnte nicht gewählt werden: { $technical-details }

# { $color } is a stable select key of the mixer color, not display text, so
# the whole status is localized.
develop-status-mixer-color-chosen =
    { $color ->
        [red] Rot
        [orange] Orange
        [yellow] Gelb
        [green] Grün
        [aqua] Aquamarin
        [blue] Blau
        [purple] Violett
       *[magenta] Magenta
    } im Farbmischer gewählt

# { $names } are the raw missing add-on names, joined only at render.
develop-missing-add-ons-warning = Dieses Foto sieht dort anders aus, wo es bearbeitet wurde. Nicht auf diesem Computer: { $names }

# Adjustments panel. Section titles reuse develop-adjustment-name and the seven
# light sliders reuse develop-light-slider-name. Kelvin values, pixel and degree
# units, and the numeric curve readout are raw values and stay verbatim.
develop-wb-pick-gray = Grau wählen
develop-wb-pick-gray-hint = Klicken Sie im Foto auf etwas, das grau sein soll
develop-wb-kelvin = Kelvin
develop-wb-presets = Vorgaben:

# { $preset } is a stable select key of a white-balance preset, not display
# text. { $name } is the raw preset name, shown verbatim by the `other` branch
# so an unknown future preset is never mislabeled as a known one.
develop-wb-preset-name =
    { $preset ->
        [daylight] Tageslicht
        [cloudy] Bewölkt
        [shade] Schatten
        [tungsten] Glühlampe
        [fluorescent] Leuchtstoff
        [flash] Blitz
       *[other] { $name }
    }
develop-wb-temperature = Temperatur
develop-wb-tint = Tönung

# { $channel } is a stable select key of a curve channel. RGB is a technical
# token and stays unchanged in every catalog.
develop-channel-name =
    { $channel ->
        [rgb] RGB
        [red] Rot
        [green] Grün
       *[blue] Blau
    }

# { $name } is a complete channel-name message.
develop-channel-edited = { $name } •
develop-curve-remove-point = Punkt entfernen
develop-curve-remove-point-hint = Klicken Sie auf die Kurve, um einen Punkt hinzuzufügen oder auszuwählen
# { $region } is a stable select key of a range of tones that a slider below the
# curve makes brighter or darker, not display text. From bright to dark.
develop-curve-region-name =
    { $region ->
        [highlights] Lichter
        [lights] Helle Töne
        [darks] Dunkle Töne
       *[shadows] Tiefen
    }
develop-mixer-not-used-bw = In Schwarzweiß nicht verwendet
develop-sharpening-amount = Betrag
develop-sharpening-radius = Radius
develop-sharpening-threshold = Schwelle
develop-sharpening-hint = Radius: Größe der Details. Schwelle: lässt Rauschen und glatte Bereiche aus.
develop-noise-luminance = Luminanz
develop-noise-keep-detail = Details
develop-noise-color = Farbe
develop-skin-smoothness = Glätte
develop-skin-even-color = Farbausgleich
develop-skin-keep-pores = Poren
develop-skin-size = Größe
develop-skin-hint = Für eine Ebene, die Haut auswählt. Farbausgleich: schwächt gerötete Stellen ab. Poren: behält sie bei. Größe: der größten Unebenheit im Foto, etwa die Breite eines Pickels.
develop-vignette-amount = Betrag
develop-vignette-midpoint = Mittelpunkt
develop-vignette-roundness = Rundheit
develop-vignette-feather = Weichheit
develop-vignette-hint = Mittelpunkt: Abstand von der Mitte. Rundheit: links ein Rechteck, rechts ein Kreis. Weichheit: wie weich der Rand ist.
develop-grain-amount = Betrag
develop-grain-size = Größe
develop-grain-roughness = Rauheit
develop-grain-hint = Beurteilen Sie sie bei 100 %. Kleine Bilder zeigen weniger davon.
develop-color-vibrance = Dynamik
develop-color-saturation = Sättigung
develop-slider-reset-hint = Zum Zurücksetzen doppelklicken

# Color tools: the color mixer, color grading, and black and white.
# { $color } is a stable select key of a mixer color, not display text.
develop-mixer-color-name =
    { $color ->
        [red] Rot
        [orange] Orange
        [yellow] Gelb
        [green] Grün
        [aqua] Aquamarin
        [blue] Blau
        [purple] Violett
       *[magenta] Magenta
    }
develop-pick-from-photo = Aus Foto wählen
develop-mixer-pick-hint = Klicken Sie im Foto auf eine Farbe, um sie hier zu wählen
develop-mixer-hue = Farbton

# { $before } and { $after } are stable select keys of the neighboring mixer
# colors. English lowercases the color names here, unlike the standalone labels.
develop-mixer-hue-hint =
    Links: mehr { $before ->
        [red] Rot
        [orange] Orange
        [yellow] Gelb
        [green] Grün
        [aqua] Aquamarin
        [blue] Blau
        [purple] Violett
       *[magenta] Magenta
    }. Rechts: mehr { $after ->
        [red] Rot
        [orange] Orange
        [yellow] Gelb
        [green] Grün
        [aqua] Aquamarin
        [blue] Blau
        [purple] Violett
       *[magenta] Magenta
    }.
develop-mixer-saturation = Sättigung
develop-mixer-luminance = Luminanz

# { $tone } is a stable select key of a grading tone, not display text.
develop-tone-name =
    { $tone ->
        [shadows] Tiefen
        [midtones] Mitteltöne
       *[highlights] Lichter
    }
develop-grading-wheel-hint = Ziehen Sie im Rad, um eine Farbe hinzuzufügen. Ein Doppelklick entfernt sie
develop-grading-hue = Farbton
develop-grading-saturation = Sättigung
develop-grading-luminance = Luminanz
develop-grading-blending = Übergang
develop-grading-balance = Balance
develop-grading-hint = Übergang: wie weit sich die Tonwerte überlappen. Balance: links zählen mehr Töne als Tiefen, rechts als Lichter.
develop-bw-remove-color = Farbe entfernen
develop-bw-remove-color-hint = Color Grading funktioniert weiterhin, zum Beispiel für Sepia
develop-bw-filter = Filter

# { $filter } is a stable select key of a black-and-white filter, not display
# text. { $name } is the raw filter name, shown verbatim by the `other` branch
# so an unknown value is never mislabeled as a known filter.
develop-bw-filter-name =
    { $filter ->
        [none] Keiner
        [yellow] Gelb
        [orange] Orange
        [red] Rot
        [green] Grün
        [blue] Blau
       *[other] { $name }
    }
develop-bw-filter-custom = Eigener
develop-bw-filter-hint = Wie ein Farbfilter vor dem Objektiv

# Hue-range wheel for masks. The degree unit and the color readout are raw.
develop-hue-pick-hint = Klicken Sie im Foto auf eine Farbe, um den Bereich dorthin zu verschieben
develop-hue-wheel-hint = Ziehen Sie den Bereich auf andere Farben, seine Seiten, um ihn zu verbreitern, und seine Bögen, um die Sättigung der Farben zu wählen.{ "\u000A" }In der Mitte ist Grau. Klicken Sie außerhalb, um den Bereich dorthin zu verschieben
develop-hue-hue = Farbton
develop-hue-width = Breite
develop-hue-least-saturated = Min. Sättigung
develop-hue-most-saturated = Max. Sättigung
develop-hue-smoothness = Weichheit
develop-error-hue-pick = Die Farbe konnte nicht gewählt werden: { $technical-details }
develop-status-hue-gray = Das ist grau. Klicken Sie auf etwas mit einer Farbe

# Grey picker for the white balance. The RGB percent readout is a raw technical
# value and stays verbatim.
develop-error-grey-pick = Der Weißabgleich konnte nicht gewählt werden: { $technical-details }
develop-status-grey-too-dark = Dort ist es zu dunkel, um eine Farbe zu erkennen. Klicken Sie auf ein helleres Grau
develop-status-grey-too-bright = Dort ist es zu hell, die Farbe ist verloren. Klicken Sie auf ein dunkleres Grau
develop-status-grey-out-of-range = Diese Farbe ist zu kräftig, um grau zu werden. Der Weißabgleich ist an seiner Grenze
develop-status-grey-set = Weißabgleich eingestellt
develop-grey-hint-too-dark = Zu dunkel
develop-grey-hint-too-bright = Zu hell
develop-grey-hint-gray = Schon grau
develop-grey-hint-colorful = Zu farbig
develop-grey-hint-click = Klicken macht es grau

# Histogram. The style choices reuse histogram-brightness and the raw RGB token.
develop-histogram-hint = Klicken, um zwischen Farben und Helligkeit zu wechseln

# { $stops } is the raw number of stops above white.
develop-histogram-hint-hdr =
    Klicken, um zwischen Farben und Helligkeit zu wechseln{ "\u000A" }Rechts der hellen Linie: Lichter heller als Weiß, bis zu { $stops ->
        [one] { $stops } Blendenstufe
       *[other] { $stops } Blendenstufen
    }

# { $kind } is a stable select key (shadows/highlights); { $percent } is the raw
# formatted percentage or dash.
develop-histogram-clipping =
    { $kind ->
        [shadows] Tiefen
       *[highlights] Lichter
    } { $percent }
develop-histogram-clipping-shadows-hint = Tiefen: Anteil des Fotos, in dem mindestens ein Farbkanal keine Details mehr hat
develop-histogram-clipping-highlights-hint = Lichter: Anteil des Fotos, in dem mindestens ein Farbkanal keine Details mehr hat
develop-histogram-clipping-highlights-hdr-hint = Lichter: Anteil des Fotos, der heller ist, als dieser Bildschirm anzeigen kann

# AI noise removal. The raw fallback problem text goes only through
# technical-details in the localized wrapper.
develop-denoise-toggle = KI-Entrauschen
develop-denoise-toggle-hint = Für Fotos, die bei wenig Licht aufgenommen wurden. Ein neuronales Netz auf diesem Computer entfernt das Rauschen und behält die Details. Das Foto wird nirgendwohin gesendet
develop-denoise-amount = Betrag

# { $percent } is the raw formatted progress percentage.
develop-denoise-progress = Rauschen wird entfernt… { $percent } %
develop-error-denoise = Das Rauschen konnte nicht entfernt werden: { $technical-details }
develop-status-denoise-fallback = Rauschen ohne Grafikkarte entfernt, was langsamer ist ({ $technical-details })

# AI enlargement as an edit. { $times } is how many times larger the width and height become.
develop-enlarge-toggle = KI-Vergrößerung
develop-enlarge-toggle-hint = Für große Drucke und starke Ausschnitte. Ein neuronales Netz auf diesem Computer fügt nach allen anderen Bearbeitungen Pixel mit neuen Details hinzu. Auch Exporte und Drucke verwenden es, was ohne Grafikkarte Minuten pro Foto dauert. Das Foto wird nirgendwohin gesendet
develop-enlarge-times = { $times }×
develop-enlarge-size = { $width } × { $height } Pixel
develop-enlarge-too-large = Zu groß, um in voller Größe exportiert zu werden. Wählen Sie hier oder beim Export eine kleinere Größe
develop-enlarge-zoom-in = Zoomen Sie hinein, um die neuen Details zu sehen

# { $percent } is the raw formatted progress percentage.
develop-enlarge-progress = Wird vergrößert… { $percent } %
develop-status-enlarge-fallback = Ohne Grafikkarte vergrößert, was langsamer ist ({ $technical-details })

# Dodge and burn choices. The stored layer names are raw persisted values and
# are never localized; only the choice labels are.
develop-dodge-burn-title = Abwedeln und Nachbelichten

# { $change } is a stable select key (dodge/burn), not display text.
develop-dodge-burn-change =
    { $change ->
        [dodge] Abwedeln
       *[burn] Nachbelichten
    }
develop-dodge-burn-dodge-hint = Teile des Fotos aufhellen
develop-dodge-burn-burn-hint = Teile des Fotos abdunkeln
develop-dodge-burn-change-label = Änderung

# { $tones } is a stable select key of the reacting brightness range.
develop-dodge-burn-tones =
    { $tones ->
        [all] Alle Tonwerte
        [shadows] Tiefen
        [midtones] Mitteltöne
       *[highlights] Lichter
    }
develop-dodge-burn-tones-hint = Welche Teile reagieren, nach ihrer Helligkeit im unbearbeiteten Foto
develop-dodge-burn-hint = Malen Sie erneut über eine Stelle, um sie zu verstärken. Mit Alt nehmen Sie etwas davon weg.

# Color chart camera profiles. The editable default profile name and the made
# profile's name are raw persisted values and stay verbatim. Unknown chart
# diagnostics appear only as technical details.
develop-chart-new-profile = Neues Profil aus einer Farbkarte…
develop-chart-new-profile-hint = Ein Profil für Ihre Kamera aus dem Foto einer Farbkarte mit 24 Feldern erstellen, etwa dem Calibrite ColorChecker Passport Photo 2
develop-chart-not-found = Es wurde keine Farbkarte gefunden. Ziehen Sie die Ecken auf ihre Felder
develop-error-chart-search = Die Farbkarte konnte nicht gesucht werden: { $technical-details }
develop-chart-title = Profil aus einer Farbkarte
develop-chart-searching = Farbkarte wird gesucht…

# { $before } and { $after } are the raw formatted average color differences.
develop-chart-difference = Mittlerer Farbabstand in diesem Foto: { $before } ohne und { $after } mit dem Profil
develop-chart-difference-hint = Gemessen an den 24 Feldern mit korrigiertem Weißabgleich (CIEDE2000). Etwa 1 ist kaum sichtbar

# { $best } is the raw formatted achievable difference.
develop-chart-cast-warning = ⚠ Der Weißabgleich der Kamera passt nicht zu diesem Licht. Stellen Sie ihn in der Kamera ein und nehmen Sie die Fotos erneut auf, kann der Farbabstand { $best } betragen

# { $kind } is a stable select key of the chart problem, not display text. The
# four domain branches keep the exact warning messages; `other` is for
# unstructured errors and shows the raw diagnostic as technical details.
develop-chart-problem =
    { $kind ->
        [not-found] ⚠ Die Farbkarte ist nicht an dieser Stelle. Ziehen Sie die Ecken auf die der 24 Farbfelder
        [too-bright] ⚠ Das weiße Feld ist zu hell zum Messen. Nehmen Sie das Foto mit weniger Belichtung auf
        [too-dark] ⚠ Die Farbkarte ist zu dunkel. Nehmen Sie das Foto mit mehr Belichtung auf
        [unusable] ⚠ Kein Profil passt zu diesen Farben. Nehmen Sie das Foto in gleichmäßigem Licht ohne Reflexionen auf
       *[other] ⚠ { $technical-details }
    }
develop-chart-move-corners = Ziehen Sie die Ecken auf die der 24 Farbfelder
develop-chart-name = Name
develop-chart-set-wb = Weißabgleich einstellen
develop-chart-set-wb-hint = Macht die grauen Felder in diesem Foto grau
develop-chart-set-exposure = Belichtung einstellen
develop-chart-set-exposure-hint = Gibt den grauen Feldern das Licht, das sie reflektieren, 18 % für mittleres Grau
develop-chart-make-profile = Profil erstellen
develop-chart-find-again = Erneut suchen

# { $name } is the raw made-profile name.
develop-chart-profile-made = Profil „{ $name }“ erstellt. Sie können es auf die anderen Fotos in diesem Licht kopieren

# { $kind } is a stable select key of the chart problem, not display text. The
# four domain branches keep "Failed to make the profile: <problem>" exactly;
# `other` shows the raw diagnostic as technical details. This is the status-bar
# operation error, distinct from the canvas warning develop-chart-problem.
develop-error-chart-profile =
    { $kind ->
        [not-found] Das Profil konnte nicht erstellt werden: Die Farbkarte ist nicht an dieser Stelle. Ziehen Sie die Ecken auf die der 24 Farbfelder
        [too-bright] Das Profil konnte nicht erstellt werden: Das weiße Feld ist zu hell zum Messen. Nehmen Sie das Foto mit weniger Belichtung auf
        [too-dark] Das Profil konnte nicht erstellt werden: Die Farbkarte ist zu dunkel. Nehmen Sie das Foto mit mehr Belichtung auf
        [unusable] Das Profil konnte nicht erstellt werden: Kein Profil passt zu diesen Farben. Nehmen Sie das Foto in gleichmäßigem Licht ohne Reflexionen auf
       *[other] Das Profil konnte nicht erstellt werden: { $technical-details }
    }

# Raw fallback when a non-chart ServiceError has no shared structured mapping.
develop-error-chart-profile-fallback = Das Profil konnte nicht erstellt werden: { $technical-details }

# Develop presets, layer templates, and shared camera-profile text. Preset,
# template, and profile names, camera names, paths, and diagnostics are raw
# values and stay verbatim. The *-kind arguments are stable select keys
# ("zero"/"nonzero"), so each status is one complete message whose clauses a
# translation can reorder; no preformatted count or translated clause is
# embedded in a cached status.

# Shared camera-profile presentation (develop/profile_text.rs). { $profile } is
# a stable select key; { $name } is the raw stored name, shown verbatim by the
# file branch so an imported profile is never mislabeled as a built-in one.
develop-profile-name =
    { $profile ->
        [standard] Standard
        [neutral] Neutral
        [flat] Flach
        [linear] Linear
        [embedded] Aus dem Foto
       *[file] { $name }
    }
develop-profile-hint =
    { $profile ->
        [standard] Farben und Kontrast, die zur Kamera passen
        [neutral] Weniger Kontrast, mit mehr Details in dunklen und hellen Bereichen
        [flat] Wenig Kontrast, als Ausgangspunkt für eigene Bearbeitungen
        [linear] Das Licht, wie es gemessen wurde. Es wirkt dunkel
        [embedded] Das von der Kamera oder einer anderen Anwendung gespeicherte Profil
       *[file] Ein importiertes Profil
    }

# { $camera-kind } is "known" with the raw camera name in { $camera }, or "any".
develop-profile-imported-hint =
    { $camera-kind ->
        [known] Ein importiertes Profil für { $camera }
       *[any] Ein importiertes Profil für jede Kamera
    }

# Copy, paste, reset, and profile choice in the Develop toolbar and the Library
# edits menu. RAW is a technical token.
develop-copy-edits = Bearbeitungen kopieren
develop-copy-edits-hint = Anpassungen, Look und Kameraprofil dieses Fotos kopieren. Nicht Ebenen, Zuschnitt, Objektivkorrektur und Reparaturen
develop-paste-edits = Bearbeitungen einfügen
develop-paste-edits-hint = Die kopierten Anpassungen für dieses Foto verwenden
develop-paste-edits-disabled-hint = Kopieren Sie zuerst die Bearbeitungen eines anderen Fotos
develop-paste-edits-hint-selection = Die kopierten Bearbeitungen für alle ausgewählten Fotos verwenden
develop-paste-edits-disabled-hint-selection = Kopieren Sie zuerst die Bearbeitungen eines Fotos
develop-paste-repairs = Reparaturen einfügen
develop-use-preset-menu = Vorgabe verwenden
develop-reset-edits = Bearbeitungen zurücksetzen…
develop-camera-profile-menu = Kameraprofil
develop-camera-profile-disabled-hint = Nur RAW-Fotos haben ein Kameraprofil

# { $count } is the numeric number of copied settings.
develop-status-copied-settings =
    { $count ->
        [one] { $count } Einstellung
       *[other] { $count } Einstellungen
    } kopiert
develop-status-nothing-to-copy = Dieses Foto hat keine Anpassungen zum Kopieren
develop-error-copy-edits = Die Anpassungen konnten nicht kopiert werden: { $technical-details }
develop-status-nothing-to-paste = Es gibt nichts einzufügen. Kopieren Sie zuerst die Bearbeitungen eines Fotos
develop-error-change-edits = Die Bearbeitungen konnten nicht geändert werden: { $technical-details }

# { $count } is the numeric number of photos being checked.
develop-status-checking-profile =
    Das Kameraprofil wird für { $count ->
        [one] { $count } Foto
       *[other] { $count } Fotos
    } geprüft…
develop-error-check-profile = Das Kameraprofil konnte nicht geprüft werden: { $technical-details }

# The result of a change of edits, mapped from the owned PendingOperation
# descriptor in edit_presets.rs. { $changed }, { $unfit }, and { $failed } are
# numeric arguments with their own plurals; { $unfit-kind } and { $failed-kind }
# are stable select keys ("zero"/"nonzero") that include or omit the complete
# clauses. { $settings } is the numeric number of pasted settings; { $name } is
# the raw camera-profile or preset name.
develop-status-pasted =
    { $settings ->
        [one] { $settings } Einstellung
       *[other] { $settings } Einstellungen
    } in { $changed ->
        [one] { $changed } Foto
       *[other] { $changed } Fotos
    } eingefügt{ $unfit-kind ->
        [zero] { "" }
       *[nonzero]
            { ". " }{ $unfit ->
                [one] { $unfit } Foto kann
               *[other] { $unfit } Fotos können
            } das Kameraprofil nicht verwenden
    }{ $failed-kind ->
        [zero] { "" }
       *[nonzero]
            { ". " }{ $failed ->
                [one] { $failed } Foto
               *[other] { $failed } Fotos
            } fehlgeschlagen
    }
develop-status-profile-used =
    Kameraprofil „{ $name }“ für { $changed ->
        [one] { $changed } Foto
       *[other] { $changed } Fotos
    } verwendet{ $unfit-kind ->
        [zero] { "" }
       *[nonzero]
            { ". " }{ $unfit ->
                [one] { $unfit } Foto kann
               *[other] { $unfit } Fotos können
            } das Kameraprofil nicht verwenden
    }{ $failed-kind ->
        [zero] { "" }
       *[nonzero]
            { ". " }{ $failed ->
                [one] { $failed } Foto
               *[other] { $failed } Fotos
            } fehlgeschlagen
    }
develop-status-preset-used =
    „{ $name }“ für { $changed ->
        [one] { $changed } Foto
       *[other] { $changed } Fotos
    } verwendet{ $unfit-kind ->
        [zero] { "" }
       *[nonzero]
            { ". " }{ $unfit ->
                [one] { $unfit } Foto kann
               *[other] { $unfit } Fotos können
            } das Kameraprofil nicht verwenden
    }{ $failed-kind ->
        [zero] { "" }
       *[nonzero]
            { ". " }{ $failed ->
                [one] { $failed } Foto
               *[other] { $failed } Fotos
            } fehlgeschlagen
    }
develop-status-reset =
    { $changed ->
        [one] { $changed } Foto
       *[other] { $changed } Fotos
    } zurückgesetzt{ $unfit-kind ->
        [zero] { "" }
       *[nonzero]
            { ". " }{ $unfit ->
                [one] { $unfit } Foto kann
               *[other] { $unfit } Fotos können
            } das Kameraprofil nicht verwenden
    }{ $failed-kind ->
        [zero] { "" }
       *[nonzero]
            { ". " }{ $failed ->
                [one] { $failed } Foto
               *[other] { $failed } Fotos
            } fehlgeschlagen
    }

# When nothing changed, the operation does not appear. { $unfit-kind } chooses
# between the two bases; the failed clause follows either.
develop-status-nothing-changed =
    { $unfit-kind ->
        [zero] Nichts geändert. Die Fotos sehen schon so aus
       *[nonzero]
            Nichts geändert. { $unfit ->
                [one] { $unfit } Foto kann
               *[other] { $unfit } Fotos können
            } das Kameraprofil nicht verwenden
    }{ $failed-kind ->
        [zero] { "" }
       *[nonzero]
            { ". " }{ $failed ->
                [one] { $failed } Foto
               *[other] { $failed } Fotos
            } fehlgeschlagen
    }

# The reset confirmation, with complete title, text, and accept messages.
# { $count } is the numeric number of photos to reset.
develop-reset-question =
    Bearbeitungen von { $count ->
        [one] { $count } Foto
       *[other] { $count } Fotos
    } zurücksetzen?
develop-reset-text = Anpassungen, Ebenen, Zuschnitt und Reparaturen werden entfernt. Der Verlauf jedes Fotos unter „Entwickeln“ behält die früheren Bearbeitungen.
develop-reset-accept = Zurücksetzen

# The presets panel and its save and manage dialogs. DialogCancel is shared;
# the action labels are scoped to the Develop dialogs.
develop-presets-title = Vorgaben
develop-save-as-preset = Als Vorgabe speichern…
develop-save-as-preset-hint = Anpassungen und Look für andere Fotos speichern
develop-save-as-preset-disabled-hint = Dieses Foto hat keine Anpassungen zum Speichern
develop-rename-or-delete = Umbenennen oder löschen…
develop-no-presets = Keine gespeicherten Vorgaben
develop-save-preset-title = Als Vorgabe speichern
develop-preset-name-hint = Name
develop-preset-replace-warning = Das ersetzt die Vorgabe mit demselben Namen
develop-action-save = Speichern
develop-action-replace = Ersetzen
develop-action-rename = Umbenennen
develop-action-delete = Löschen
develop-action-close = Schließen
develop-action-import = Importieren…
develop-action-export = Exportieren…
develop-action-export-all = Alle exportieren…

# { $name } is the raw preset name.
develop-status-preset-saved = Vorgabe „{ $name }“ gespeichert

# { $name } is the raw new preset name.
develop-status-preset-renamed = Vorgabe in „{ $name }“ umbenannt
develop-status-preset-name-taken = Es gibt schon eine Vorgabe mit diesem Namen
develop-error-preset-rename = Die Vorgabe konnte nicht umbenannt werden: { $technical-details }

# { $name } is the raw deleted preset name.
develop-status-preset-deleted = Vorgabe „{ $name }“ gelöscht
develop-error-import-presets-save = Die Importvorgaben konnten nicht gespeichert werden: { $technical-details }
develop-error-presets-save = Die Vorgaben konnten nicht gespeichert werden: { $technical-details }

# A standalone count label beside a preset name in the manage list, formatted
# immediately for that widget, never embedded in a status sentence.
develop-setting-count =
    { $count ->
        [one] { $count } Einstellung
       *[other] { $count } Einstellungen
    }

# The shared manage list of preset_dialog.rs.
develop-manage-empty = Es ist nichts gespeichert
develop-rename-disabled-hint = Geben Sie einen noch nicht verwendeten Namen ein

# Layer templates: the toolbar menu, the dialogs, the reports, and the
# mask-doubt signs. Template names and paths are raw values; raw name lists are
# joined only as raw list values when the status is rendered.
develop-add-layer-template-menu = Ebenenvorlage hinzufügen
develop-templates-menu = Vorlagen
develop-templates-menu-hint = Dieselben Ebenen in mehreren Fotos verwenden
develop-no-templates = Noch keine Vorlagen
develop-save-as-template = Als Vorlage speichern…
develop-save-as-template-hint = Die Ebenen mit ihren Masken speichern, um sie in anderen Fotos zu verwenden
develop-save-as-template-disabled-hint = Dieses Foto hat keine Ebenen
develop-manage-templates = Vorlagen verwalten…

# { $count } is the numeric number of layers the template adds.
develop-template-add-hint =
    { $count ->
        [one] { $count } Ebene
       *[other] { $count } Ebenen
    } hinzufügen

# A standalone count label beside a template name in the manage list, formatted
# immediately for that widget, never embedded in a status sentence.
develop-layer-count =
    { $count ->
        [one] { $count } Ebene
       *[other] { $count } Ebenen
    }

# { $doubt } is a stable select key of the mask doubt; the click instruction is
# part of the complete hint message, after the line break.
develop-mask-doubt-hint =
    { $doubt ->
        [painted] Diese Maske wurde für ein anderes Foto gemalt. Prüfen Sie, ob sie passt
        [found-subject] Dieser Bereich wurde in diesem Foto neu gesucht. Prüfen Sie, ob er stimmt
       *[missing-subject] In diesem Foto wurde nichts Passendes gefunden, daher ist die Ebene ausgeblendet. Wählen Sie ihren Bereich, und blenden Sie die Ebene dann ein
    }.{ "\u000A" }Klicken Sie, um dieses Zeichen zu entfernen.

# { $added } and { $missing } are numeric; { $missing-kind } and { $check-kind }
# are stable select keys ("zero"/"nonzero") for the complete clauses.
develop-status-layers-added =
    { $added ->
        [one] { $added } Ebene
       *[other] { $added } Ebenen
    } hinzugefügt{ $missing-kind ->
        [zero] { "" }
       *[nonzero]
            { ". " }{ $missing ->
                [one] { $missing } Ebene ohne passenden Bereich ist
               *[other] { $missing } Ebenen ohne passenden Bereich sind
            } ausgeblendet
    }{ $check-kind ->
        [zero] { "" }
       *[nonzero] { ". " }Prüfen Sie die mit ⚠ markierten Masken
    }
develop-layer-templates-title = Ebenenvorlagen

# { $name } is the raw template name.
develop-status-template-saved = Vorlage „{ $name }“ gespeichert

# { $name } is the raw new template name.
develop-status-template-renamed = Vorlage in „{ $name }“ umbenannt

# { $name } is the raw deleted template name.
develop-status-template-deleted = Vorlage „{ $name }“ gelöscht
develop-status-no-layers-to-save = Es gibt keine Ebenen zum Speichern
develop-error-template-save = Die Vorlage konnte nicht gespeichert werden: { $technical-details }
develop-error-templates-save = Die Vorlagen konnten nicht gespeichert werden: { $technical-details }
develop-error-templates-import = Die Ebenenvorlagen konnten nicht importiert werden: { $technical-details }

# { $count } is the numeric number of imported templates; { $path } is the raw
# path; { $renamed-kind } and { $mask-check-kind } are stable select keys;
# { $names } are the raw final template names, joined only at render.
develop-status-templates-imported =
    { $count ->
        [one] { $count } Vorlage
       *[other] { $count } Vorlagen
    } aus { $path } importiert{ $renamed-kind ->
        [zero] { "" }
       *[nonzero] { ". " }Doppelte Namen geändert. Neue Namen: { $names }
    }{ $mask-check-kind ->
        [zero] { "" }
       *[nonzero] { ". " }Prüfen Sie nach dem Anwenden die mit ⚠ markierten Masken
    }
develop-status-template-gone = Eine Vorlage ist nicht mehr gespeichert

# { $count } is the numeric number of exported templates; { $path } is raw.
develop-status-templates-exported =
    { $count ->
        [one] { $count } Vorlage
       *[other] { $count } Vorlagen
    } nach { $path } exportiert
develop-error-templates-export = Die Ebenenvorlagen konnten nicht exportiert werden: { $technical-details }

# { $name } is the raw template name.
develop-status-adding-template = „{ $name }“ wird hinzugefügt…

# { $name } is the raw template name; { $count } is the numeric photo count.
develop-status-adding-template-to =
    „{ $name }“ wird zu { $count ->
        [one] { $count } Foto
       *[other] { $count } Fotos
    } hinzugefügt…
develop-error-add-layers = Die Ebenen konnten nicht hinzugefügt werden: { $technical-details }

# { $changed }, { $check }, and { $failed } are numeric; { $check-kind } and
# { $failed-kind } are stable select keys ("zero"/"nonzero").
develop-status-templates-added =
    Ebenen zu { $changed ->
        [one] { $changed } Foto
       *[other] { $changed } Fotos
    } hinzugefügt{ $check-kind ->
        [zero] { "" }
       *[nonzero]
            { ". " }Prüfen Sie unter „Entwickeln“ die mit ⚠ markierten Masken von { $check ->
                [one] { $check } Foto
               *[other] { $check } Fotos
            }
    }{ $failed-kind ->
        [zero] { "" }
       *[nonzero]
            { ". " }{ $failed ->
                [one] { $failed } Foto
               *[other] { $failed } Fotos
            } fehlgeschlagen
    }

# The app-supplied filter name of the native template file dialogs. The default
# filename payloads stay unchanged raw values.
develop-template-file-filter = Ebenenvorlagen
develop-save-template-title = Ebenen als Vorlage speichern
develop-template-name-hint = Name, etwa Porträt

# { $count } is the raw numeric number of selected layers.
develop-template-only-selected = Nur die ausgewählten ({ $count })

# { $count } is the raw numeric number of all layers.
develop-template-whole-stack = Alle Ebenen ({ $count })
develop-template-masks-note = Masken werden mitgespeichert. Motive, Personen, der Himmel und die Kanten für den kantenbewussten Pinsel werden in jedem Foto neu gesucht.
develop-template-replace-warning = Das ersetzt die Vorlage mit demselben Namen

# The lens panel. Lens names, camera names, and diagnostics are raw values and
# stay verbatim. Unit suffixes (" mm", "f/…") and the numeric slider formats
# stay raw, like the other Develop units. The *-kind arguments are stable
# select keys, so each text is one complete message whose branches a
# translation can reword.
develop-lens-correct = Objektiv korrigieren
develop-lens-correct-hint = Zum Vergleichen ausschalten. Die Einstellungen bleiben erhalten.
develop-lens-profile-title = Profil
develop-lens-manual-title = Manuell
develop-lens-reset = Zurücksetzen
develop-lens-fringes-title = Säume an hellen Kanten
develop-lens-zoom-hint = Beurteilen Sie es bei 100 %.
develop-lens-applies-hint = Gilt für das ganze Foto, vor allen Ebenen.

# Slider labels shared by the manual group and the profile amounts.
develop-lens-distortion = Verzeichnung
develop-lens-corners = Ecken
develop-lens-red-cyan = Rot / Cyan
develop-lens-blue-yellow = Blau / Gelb
develop-lens-purple = Violett
develop-lens-green = Grün
develop-lens-use-profile = Objektivprofil verwenden
develop-lens-use-profile-hint = Aus Lensfun, einem importierten XML-Profil oder dem Foto selbst
develop-lens-choose = Objektiv wählen…

# The hover text of the Import… button (develop-action-import).
develop-lens-import-hint = Lensfun-Objektivprofile (XML oder XML.GZ) importieren
develop-lens-source-database = Datenbank
develop-lens-source-database-hint = Aus Lensfun oder aus einem von Ihnen importierten Profil
develop-lens-source-embedded = Aus dem Foto

# Also the weak text below an embedded profile; same words, one message.
develop-lens-source-embedded-hint = Von der Kamera im Foto gespeichert

# { $name } is the raw detected lens name.
develop-lens-found = Gefunden: { $name }
develop-lens-photo-contains-profile = Das Foto enthält ein Profil.

# { $stored-kind } is "known" with the raw stored lens name in { $lens }, or
# "unknown" without one.
develop-lens-not-found =
    { $stored-kind ->
        [known] Nicht sicher gefunden: { $lens }
       *[unknown] Das Foto enthält den Namen des Objektivs nicht.
    }
develop-lens-finished-photo-hint = Viele Kameras korrigieren fertige Fotos bereits. Prüfen Sie zuerst gerade Linien.
develop-lens-search-hint = Suchen, zum Beispiel: 24-70 2.8

# { $source } is a stable select key ("imported"/"lensfun"); { $name } is the
# raw lens name, shown verbatim by both branches.
develop-lens-choice-name =
    { $source ->
        [imported] { $name } (importiert)
       *[lensfun] { $name }
    }

# { $found-kind } is a stable select key ("none"/"some"/"capped"); { $count }
# and { $shown } are numeric.
develop-lens-search-count =
    { $found-kind ->
        [none] Kein Objektiv gefunden
        [some] { $count } gefunden
       *[capped] { $shown } von { $count } angezeigt
    }
develop-lens-focal-length-hint = Brennweite
develop-lens-aperture-hint = Blende. Wird zum Korrigieren dunkler Ecken benötigt

# { $profile-kind } is a stable select key ("embedded"/"database").
develop-lens-amount-missing-hint =
    { $profile-kind ->
        [embedded] Das Foto enthält das nicht, oder nicht in bekannter Form
       *[database] Für dieses Objektiv nicht gemessen
    }
develop-lens-remove-fringes = Farbsäume entfernen
develop-error-lens-correction = Diese Objektivkorrektur kann nicht verwendet werden: { $technical-details }
develop-status-lens-profile-unusable = Dieses Objektivprofil kann für dieses Foto nicht verwendet werden
develop-error-lens-profiles-import = Die Objektivprofile konnten nicht importiert werden: { $technical-details }

# The app-supplied filter name of the native lens-profile file dialog.
develop-lens-file-filter = Lensfun-XML-Profile
develop-status-lens-profile-already-imported = Diese Objektivprofildatei ist schon importiert

# The structured import report. { $added } and { $more } are numeric;
# { $renamed-shape } is a stable select key ("none"/"one"/"two"/"three"/
# "more") that selects how many raw old/new name pairs the message shows, so
# no renamed list is flattened into an English string. The string literals
# keep the exact spaces and punctuation of the previous status.
develop-status-lens-profiles-imported =
    { $added ->
        [one] { $added } Objektivprofil
       *[other] { $added } Objektivprofile
    } importiert{ $renamed-shape ->
        [none] { "" }
        [one] { "; umbenannt: " }„{ $old-1 }“ → „{ $new-1 }“
        [two] { "; umbenannt: " }„{ $old-1 }“ → „{ $new-1 }“, „{ $old-2 }“ → „{ $new-2 }“
        [three] { "; umbenannt: " }„{ $old-1 }“ → „{ $new-1 }“, „{ $old-2 }“ → „{ $new-2 }“, „{ $old-3 }“ → „{ $new-3 }“
       *[more] { "; umbenannt: " }„{ $old-1 }“ → „{ $new-1 }“, „{ $old-2 }“ → „{ $new-2 }“, „{ $old-3 }“ → „{ $new-3 }“ und { $more } weitere
    }

# The look panel. Look and profile names, camera names, and diagnostics are
# raw values and stay verbatim. Camera-profile presentation reuses the shared
# develop-profile-* messages through develop::profile_text.
develop-look-profile-label = Kameraprofil
develop-look-profile-label-hint = Wie aus dem Licht, das die Kamera gemessen hat, Farben werden

# The raw file diagnostic is identified as technical details.
develop-look-profile-not-used = ⚠ Das Profil wird nicht verwendet: { $technical-details }

# { $camera } is the raw camera name.
develop-look-default-for-camera = Für neue Fotos von { $camera } verwenden

# { $group } is a stable select key ("color"/"film"/"cinema"/"black-white"/
# "imported") of the look group, never the translated label.
develop-look-group =
    { $group ->
        [color] Farbe
        [film] Film
        [cinema] Kino
        [black-white] S/W
       *[imported] Importiert
    }
develop-look-empty-hint = Importieren Sie Farbtabellen (.cube), um sie hier zu verwenden.

# The hover text of the Import… button (develop-action-import).
develop-look-import-button-hint = Farbtabellen (.cube) und Kameraprofile (.dcp)

# { $name } is the raw look name; the raw file diagnostic is identified as
# technical details.
develop-look-not-used = ⚠ „{ $name }“ wird nicht verwendet: { $technical-details }
develop-look-amount = Betrag

# The display name of the tile that stands for the photo without a look. The
# functional name of that synthetic look stays unchanged.
develop-look-none = Keiner

# { $look-kind } is "none" or "some" with the raw look name in { $name }.
develop-look-section-title =
    { $look-kind ->
        [none] Looks
       *[some] Looks: { $name }
    }
develop-look-remove-from-list = Aus der Liste entfernen

# { $name } is the raw shown name of the imported file. This text came from a
# Rust line-continuation literal; the whitespace is byte-identical.
develop-look-remove-hint = „{ $name }“ aus der Liste entfernen. Fotos, die ihn verwenden, bleiben unverändert, und Sie können ihn wieder importieren
develop-error-look-previews = Die Looks konnten nicht angezeigt werden: { $technical-details }
develop-error-look-list-store = Die Liste der Looks konnte nicht gespeichert werden: { $technical-details }
develop-error-look-import = Der Look konnte nicht importiert werden: { $technical-details }

# The structured import status. { $kind } is a stable select key
# ("look"/"profile-camera"/"profile"); { $name } and { $camera } are raw
# values shown verbatim by the branches that use them.
develop-status-look-imported =
    { $kind ->
        [look] Look „{ $name }“ importiert
        [profile-camera] Profil „{ $name }“ für { $camera } importiert
       *[profile] Profil „{ $name }“ importiert
    }

# The app-supplied filter name of the native look file dialog.
develop-look-file-filter = Looks und Kameraprofile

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
develop-layers-add-menu = + Ebene
develop-layers-add-question = Welchen Bereich soll sie ändern?
develop-layers-whole-photo = Ganzes Foto
develop-layers-add-menu-hint = Eine Ebene mit allen Anpassungen hinzufügen, für das ganze Foto oder einen Teil davon
develop-layers-action-group = Gruppieren
develop-layers-action-duplicate = Duplizieren
develop-layers-action-ungroup = Gruppierung aufheben
develop-layers-save-as-template = Als Vorlage speichern…

# The toolbar button hints, combined with their shortcut by shortcut-hint.
develop-layers-group-hint = Die ausgewählten Ebenen gruppieren
develop-layers-duplicate-hint = Die ausgewählten Ebenen duplizieren
develop-layers-delete-hint = Die ausgewählten Ebenen löschen
develop-layers-select-first-hint = Wählen Sie zuerst eine Ebene aus
develop-layers-nodes-toggle = Knoten
develop-layers-nodes-toggle-hint = Ebenen und Masken als verbundene Knoten anzeigen, um Masken zwischen Ebenen zu verschieben

# Also the hover text of the background node in the node view.
develop-layers-background-hint = Das ganze Foto anpassen

# Also the plain hover text of the eye button in the node view.
develop-layers-show-hide = Ein- oder ausblenden

# { $collapsed-kind } is a stable select key ("collapsed"/"expanded").
develop-layers-group-visibility-hint =
    { $collapsed-kind ->
        [collapsed] Die Ebenen dieser Gruppe anzeigen
       *[expanded] Die Ebenen dieser Gruppe zuklappen
    }
develop-layers-color-tag-hint = Farbe ändern
develop-layers-move-down-hint = Nach unten
develop-layers-move-up-hint = Nach oben

# { $modifiers } is the raw formatted command modifier of the platform. The
# newline is byte-identical to the previous literal.
develop-layers-name-hint = Doppelklicken zum Umbenennen, Rechtsklick für mehr.{ "\u000A" }{ $modifiers }+Klick und Umschalt+Klick wählen mehrere Ebenen aus.
develop-layers-opacity = Deckkraft
develop-layers-blend-mode = Füllmethode

# { $count } is the numeric number of layers in the group.
develop-layers-group-count =
    Gruppe mit { $count ->
        [one] { $count } Ebene
       *[other] { $count } Ebenen
    }
develop-layers-add-for = Ebene hinzufügen für

# The mask section, the mask shape settings, and the brush settings.
develop-layers-add-area-menu = + Bereich
develop-layers-add-area-hint = Der Maske dieser Ebene einen Bereich hinzufügen
develop-layers-show-mask = Maske anzeigen
develop-layers-show-mask-hint = Den maskierten Bereich rot färben. Ebenen ohne Änderungen zeigen ihn immer
develop-layers-whole-photo-mask-note = Die Ebene ändert das ganze Foto.
develop-layers-edit-mask-hint = Diese Maske bearbeiten
develop-layers-remove-hint = Entfernen
develop-layers-feather = Weiche Kante
develop-layers-edge-smoothness = Kantenglättung
develop-layers-edge-smoothness-hint = Rauschen und feine Struktur in Helligkeits- und Farbbereichen ignorieren
develop-layers-density = Dichte
develop-layers-invert = Umkehren
develop-layers-linear-gradient-note = Ziehen Sie die Griffe auf dem Foto. Die volle Wirkung beginnt bei Grün.
develop-layers-radial-gradient-note = Ziehen Sie die Griffe auf dem Foto: Grün verschiebt, Rot ändert die Größe, Blau dreht.
develop-layers-brush-round = Rund
develop-layers-brush-round-hint = Alles unter dem Pinsel malen
develop-layers-brush-edge-aware = Kantenbewusst
develop-layers-brush-edge-aware-hint = An Kanten anhalten, etwa bei einem Dach vor dem Himmel. Beginnen Sie einen Strich mit dem Kreuz auf dem, was Sie auswählen möchten.
develop-layers-brush-similarity = Ähnlichkeit
develop-layers-brush-similarity-hint = Unter dem Pinsel nur ähnliche Farben auswählen, etwa eine rote Jacke. Beginnen Sie einen Strich mit dem Kreuz auf der Farbe, die Sie auswählen möchten.
develop-layers-brush-edge-strength = Kantenstärke
develop-layers-brush-edge-strength-hint = Wie stark eine Kante sein muss, um den Pinsel anzuhalten. Verringern Sie den Wert, wenn der Pinsel über eine Kante malt, und erhöhen Sie ihn, wenn er zu früh anhält.
develop-layers-brush-edge-softness = Kantenweichheit
develop-layers-brush-edge-softness-hint = Wie allmählich die Maske an Kanten endet
develop-layers-brush-paint = Malen
develop-layers-brush-paint-hint = Zur Maske hinzufügen
develop-layers-brush-erase = Radieren
develop-layers-brush-erase-hint = Aus der Maske entfernen (oder beim Malen Alt halten)
develop-layers-brush-clear = Leeren
develop-layers-darkest = Dunkelste
develop-layers-brightest = Hellste

# Also the smoothness slider of the color range in the area tools.
develop-layers-smoothness = Weichheit

# Also the pick label of the color range in the area tools.
develop-layers-pick-from-photo = Aus Foto wählen
develop-layers-pick-luminance-hint = Klicken Sie auf das Foto, um die Helligkeit dort auszuwählen

# This text came from a Rust line-continuation literal; the whitespace is
# byte-identical to the previous text.
develop-layers-subject-note = Nach Farbe ausgewählt. Fehlt etwas, ziehen Sie mit dem Motivwerkzeug einen weiteren Rahmen, oder malen Sie mit dem Pinsel.

# Also the weak note of the people mask in the people tool.
develop-layers-sky-note = Fehlt etwas oder ist etwas zu viel, fügen Sie einen Pinsel hinzu.
develop-layers-brush-size = Größe
develop-layers-brush-hardness = Härte
develop-layers-brush-strength = Stärke
develop-layers-pen-pressure = Stiftdruck
develop-layers-brush-note = Ziehen Sie auf dem Foto, um zu malen. [ und ] ändern die Größe.

# The area tools: the color range and the canvas note of the active tool.
develop-areas-remove-color-hint = Zum Entfernen klicken
develop-areas-pick-color-hint = Klicken Sie im Foto auf eine Farbe. Umschalt+Klick fügt eine weitere hinzu
develop-areas-tolerance = Toleranz

# { $note } is a stable select key of the canvas note.
develop-canvas-note =
    { $note ->
        [camera-jpeg] JPEG der Kamera
        [before] Vorher
        [guides] Zeichnen Sie Linien entlang von Kanten, die senkrecht oder waagerecht sein sollen
        [repair] Klicken Sie auf einen Fleck oder ein rotes Auge, oder malen Sie darüber
        [brush-dodge] Malen Sie, um aufzuhellen. Alt nimmt es zurück
        [brush-burn] Malen Sie, um abzudunkeln. Alt nimmt es zurück
        [brush] Malen. Alt radiert
        [linear] Ziehen Sie von der vollen Wirkung bis dorthin, wo sie endet
        [radial] Ziehen Sie von der Mitte zum Rand
        [luminance] Klicken Sie auf die gewünschte Helligkeit
        [range-color] Klicken Sie auf die gewünschte Farbe. Umschalt+Klick fügt eine weitere hinzu
        [hue] Klicken Sie auf eine Farbe, oder wählen Sie sie im Farbrad
        [subject] Ziehen Sie einen Rahmen um das ganze Motiv
        [mixer-color] Klicken Sie auf die Farbe, die Sie ändern möchten
        [grey] Klicken Sie auf etwas, das grau sein soll
       *[color-chart] Ziehen Sie die Ecken auf die der 24 Farbfelder
    }
develop-canvas-note-edge-brush = Beginnen Sie auf dem, was Sie auswählen möchten. Alt radiert
develop-canvas-note-color-brush = Beginnen Sie auf der Farbe, die Sie auswählen möchten. Alt radiert

# The people tool and the retouch menu. The part and retouch names that are
# stored as layer names stay raw through parts_name and Step::name; these
# selects are the display mapping with stable keys.
# { $part } is a stable select key of a person part.
develop-person-part-name =
    { $part ->
        [person] Ganze Person
        [head] Kopf
        [hair] Haare
        [clothes] Kleidung
        [face-skin] Gesichtshaut
        [body-skin] Körperhaut
        [eyes] Augen
        [irises] Iris
        [eyebrows] Augenbrauen
        [lips] Lippen
       *[teeth] Zähne
    }

# { $part } is a stable select key of a person part.
develop-person-part-hint =
    { $part ->
        [person] Mit Kleidung und dem, was sie hält
        [head] Haare, Gesicht, Hüte und Brillen, ohne den Hals
        [hair] Auch Bärte, wenn sie lang sind
        [clothes] Alles, was sie trägt
        [face-skin] Ohne Augen, Augenbrauen und Mund, zum Beispiel zum Glätten
        [body-skin] Hals, Arme, Hände und Beine
        [eyes] Alles zwischen den Lidern beider Augen
        [irises] Der farbige Teil beider Augen, mit den Pupillen
        [eyebrows] Beide Augenbrauen
        [lips] Ohne das Innere des Mundes
       *[teeth] Das Innere eines offenen Mundes
    }
develop-person-part-under-eyes = Unter den Augen
develop-person-part-under-eyes-hint = Die Haut, auf der Augenringe sind, ohne die Lider
develop-person-part-face-highlights = Lichter im Gesicht
develop-person-part-face-highlights-hint = Was hervortritt: Stirn, Wangenknochen, Nase und Kinn
develop-person-part-face-shadows = Schatten im Gesicht
develop-person-part-face-shadows-hint = Was zurückliegt: Schläfen, Wangenmulden, Seiten der Nase und Kiefer

# Also the "People" menu button of the layers panel.
develop-people-name = Personen
develop-people-retouch-label = Retusche
develop-people-remove-blemishes = Unreinheiten entfernen
develop-people-remove-blemishes-hint = Pickel und kleine Flecken in Gesichtern reparieren. Danach können Sie jede Reparatur ändern
develop-people-remove-red-eyes = Rote Augen entfernen
develop-people-remove-red-eyes-hint = Durch Blitzlicht rote Pupillen abdunkeln
develop-people-remove-stray-hairs = Abstehende Haare entfernen
develop-people-remove-stray-hairs-hint = Einzelne Haare reparieren, die von der Frisur abstehen. Danach können Sie jede Reparatur ändern

# { $retouch } is a stable select key. The English branches are
# byte-identical to Step::name, which stays the stored layer name.
develop-retouch-name =
    { $retouch ->
        [smooth-skin] Haut glätten
        [brighten-eyes] Augen aufhellen
       *[whiten-teeth] Zähne aufhellen
    }

# { $retouch } is a stable select key, shared with develop-retouch-name. The
# smooth-skin text came from a Rust line-continuation literal; the whitespace
# is byte-identical.
develop-retouch-hint =
    { $retouch ->
        [smooth-skin] Eine Ebene hinzufügen, die Haut ebenmäßiger macht und die Poren behält. Ändern Sie sie im Reiter „Detail“
        [brighten-eyes] Eine Ebene hinzufügen, die alle Augen heller und klarer macht
       *[whiten-teeth] Eine Ebene hinzufügen, die Zähne heller und weniger gelb macht
    }
develop-retouch-dark-circles = Augenringe entfernen
develop-retouch-dark-circles-hint = Eine Ebene hinzufügen, die die Haut unter allen Augen heller und ebenmäßiger macht
develop-retouch-contour = Gesichter konturieren
develop-retouch-contour-hint = Zwei Ebenen hinzufügen, eine mit Licht und eine mit Schatten, die die Form der Gesichter betonen. Nichts wird verschoben
develop-people-choose = Personen wählen…
develop-people-choose-hint = Die Personen in diesem Foto erneut suchen, um nur einige davon auszuwählen
develop-people-everyone = Alle
develop-people-everyone-hint = Diese Teile bei allen Personen auswählen
develop-people-person-hint = Nur diese Person auswählen. Klicken Sie auf andere, um sie hinzuzufügen

# { $number } is the numeric 1-based index of the portrait.
develop-people-person-number = Person { $number }

# The node view. The window title is display-only; the window keeps the
# stable identity salt "Nodes" in node_view.rs.
develop-nodes-title = Knoten
develop-nodes-photo = Foto
develop-nodes-look = Look
develop-nodes-result = Ergebnis
develop-nodes-mask = Maske
develop-nodes-drag-layer-hint = Ziehen Sie sie auf eine andere Ebene, um die Reihenfolge zu ändern
develop-nodes-drag-mask-hint = Ziehen Sie sie auf eine andere Ebene, um sie dort zu verwenden. Hat diese eine Maske, werden beide getauscht

# The node summary wrappers take each part as a complete message or raw value
# in a named argument, so translations reorder the parts instead of
# assembling fragments; a single part needs no wrapper.
develop-nodes-summary-two = { $first } · { $second }
develop-nodes-summary-three = { $first } · { $second } · { $third }

# { $count } is the numeric number of layers in the group.
develop-nodes-layer-count =
    { $count ->
        [one] { $count } Ebene
       *[other] { $count } Ebenen
    }
develop-nodes-mask-empty = Leer

# { $shape } is the display name of the first mask component, formatted as a
# complete message; { $count } is the numeric number of the other ones.
develop-nodes-mask-summary = { $shape } + { $count }

# Shared selects of the layers and mask UI. The English branches are
# byte-identical to the previous Debug and literal texts.
# { $mode } is a stable select key of a blend mode.
develop-blend-mode-name =
    { $mode ->
        [normal] Normal
        [multiply] Multiplizieren
        [screen] Negativ multiplizieren
        [overlay] Ineinanderkopieren
        [soft-light] Weiches Licht
        [hard-light] Hartes Licht
        [color] Farbe
        [luminosity] Luminanz
        [hue] Farbton
        [saturation] Sättigung
        [difference] Differenz
        [lighter-color] Hellere Farbe
       *[darker-color] Dunklere Farbe
    }

# { $combine } is a stable select key of a mask combine mode.
develop-mask-combine-name =
    { $combine ->
        [add] Hinzufügen
        [subtract] Abziehen
       *[intersect] Schnittmenge
    }

# { $shape } is a stable select key of a mask shape or area tool; { $parts }
# is the display name of the people parts, formatted as a complete message
# and used only by the people branch. The English branches are byte-identical
# to shape_name, which stays the stored functional name.
develop-mask-shape-name =
    { $shape ->
        [linear-gradient] Linearer Verlauf
        [radial-gradient] Radialer Verlauf
        [brightness-range] Helligkeitsbereich
        [color-range] Farbbereich
        [color-wheel] Farbrad
        [brush] Pinsel
        [subject] Motiv
        [people] { $parts }
        [sky] Himmel
        [ai-subject] KI-Motiv
       *[ai-sky] KI-Himmel
    }
develop-mask-shape-edge-brush = Kantenbewusster Pinsel
develop-mask-shape-color-brush = Ähnlichkeitspinsel

# Statuses of the layers, areas, people, and nodes. Counts are numeric
# arguments with plurals or stable select keys; names are raw values.
# { $count } is the numeric number of deleted layers.
develop-status-layers-deleted =
    { $count ->
        [one] { $count } Ebene
       *[other] { $count } Ebenen
    } gelöscht

# { $count } is the numeric number of duplicated layers.
develop-status-layers-duplicated =
    { $count ->
        [one] { $count } Ebene
       *[other] { $count } Ebenen
    } dupliziert

# { $count } is the numeric number of grouped layers.
develop-status-layers-grouped =
    { $count ->
        [one] { $count } Ebene
       *[other] { $count } Ebenen
    } gruppiert
develop-status-group-dissolved = Gruppierung aufgehoben

# { $name } is the raw name of the added layer.
develop-status-layer-added = Ebene hinzugefügt: { $name }
develop-status-looking-for-subject = Motiv wird gesucht…
develop-status-subject-selected = Motiv ausgewählt. Verbessern Sie es mit weiteren Rahmen oder dem Pinsel
develop-status-looking-for-sky = Himmel wird gesucht…
develop-status-sky-selected = Himmel ausgewählt. Verbessern Sie ihn mit dem Pinsel

# Also the label while the people mask searches in the people tool.
develop-status-looking-for-people = Personen werden gesucht…

# { $found-kind } is a stable select key ("none"/"one"/"many"); { $count } is
# the numeric number of faces and is used only by the many branch.
develop-status-faces-found =
    { $found-kind ->
        [none] Keine Gesichter gefunden
        [one] Ein Gesicht gefunden
       *[many] { $count } Gesichter gefunden
    }
develop-status-no-face-found = Es wurde kein Gesicht gefunden. Prüfen Sie, ob das Richtige ausgewählt ist

# { $name } is the raw stored name of the selected parts.
develop-status-parts-selected = Ausgewählt: { $name }. Weitere Teile wählen Sie rechts

# { $moved-kind } is a stable select key ("exchanged"/"moved").
develop-status-mask-moved =
    { $moved-kind ->
        [exchanged] Die Masken beider Ebenen wurden getauscht
       *[moved] Die Maske wurde auf die andere Ebene verschoben
    }

# Errors of the layers, areas, people, and nodes. Structured service and task
# errors map at the app boundary; unmapped diagnostics stay raw technical
# details after the colon, byte-identical to the old contexts.
develop-error-layers-delete = Die Ebenen konnten nicht gelöscht werden: { $technical-details }
develop-error-layers-duplicate = Die Ebenen konnten nicht dupliziert werden: { $technical-details }
develop-error-layers-toggle = Die Ebenen konnten nicht ein- oder ausgeblendet werden: { $technical-details }
develop-error-layers-group = Die Ebenen konnten nicht gruppiert werden: { $technical-details }
develop-error-layers-ungroup = Die Gruppierung konnte nicht aufgehoben werden: { $technical-details }

# Shared by the layers panel and the node view.
develop-error-layer-toggle = Die Ebene konnte nicht ein- oder ausgeblendet werden: { $technical-details }

# Shared by the layers panel and the node view.
develop-error-layer-move = Die Ebene konnte nicht verschoben werden: { $technical-details }
develop-error-layer-color-tag = Die Farbe der Ebene konnte nicht geändert werden: { $technical-details }
develop-error-layer-thumbnail = Die Miniatur der Ebene konnte nicht erstellt werden: { $technical-details }
develop-error-layer-rename = Die Ebene konnte nicht umbenannt werden: { $technical-details }
develop-error-layer-opacity = Die Deckkraft konnte nicht geändert werden: { $technical-details }
develop-error-layer-blend-mode = Die Füllmethode konnte nicht geändert werden: { $technical-details }
develop-error-layer-adjustments = Die Anpassungen konnten nicht geändert werden: { $technical-details }
develop-error-mask-combine = Die Verknüpfung der Maske konnte nicht geändert werden: { $technical-details }
develop-error-mask-remove = Die Maske konnte nicht entfernt werden: { $technical-details }
develop-error-mask-feather = Die weiche Kante konnte nicht geändert werden: { $technical-details }
develop-error-mask-edge-smoothness = Die Kantenglättung konnte nicht geändert werden: { $technical-details }
develop-error-mask-density = Die Dichte konnte nicht geändert werden: { $technical-details }
develop-error-mask-invert = Die Maske konnte nicht umgekehrt werden: { $technical-details }

# Shared by the layers panel, the area tools, and the people tool.
develop-error-mask-change = Die Maske konnte nicht geändert werden: { $technical-details }
develop-error-mask-clear-strokes = Die Pinselstriche konnten nicht gelöscht werden: { $technical-details }
develop-error-mask-add = Die Maske konnte nicht hinzugefügt werden: { $technical-details }
develop-error-layer-add = Die Ebene konnte nicht hinzugefügt werden: { $technical-details }
develop-error-range-color-pick = Die Farbe für den Bereich konnte nicht gewählt werden: { $technical-details }

# Shared by the area tools and the people tool.
develop-error-nothing-selected = Nichts ausgewählt: { $technical-details }
develop-error-nothing-changed = Nichts geändert: { $technical-details }
develop-error-mask-move = Die Maske konnte nicht verschoben werden: { $technical-details }

# The crop tool. Fixed ratio names are raw numeric readouts in Rust
# ("{long} : {short}"), so only the worded ones are catalog messages.
develop-crop-ratio-label = Format
develop-crop-ratio-free = Frei
develop-crop-ratio-free-hint = Halten Sie beim Ziehen die Umschalttaste gedrückt, um das Format des Ausschnitts beizubehalten
develop-crop-ratio-original = Original
develop-crop-swap = Tauschen
develop-crop-swap-hint = Breite und Höhe tauschen
develop-crop-straighten = Ausrichten
develop-crop-perspective-vertical = Vertikal
develop-crop-perspective-horizontal = Horizontal

# The turn buttons keep their icons in the catalog message, so Rust does not
# assemble the icon and the word from fragments.
develop-crop-turn-left = ⟲ Links
develop-crop-turn-left-hint = Um 90° gegen den Uhrzeigersinn drehen
develop-crop-turn-right = ⟳ Rechts
develop-crop-turn-right-hint = Um 90° im Uhrzeigersinn drehen
develop-crop-flip = Spiegeln
develop-crop-flip-hint = Links und rechts tauschen
develop-crop-reset = Zurücksetzen
develop-crop-reset-hint = Das ganze Foto zeigen, wie es aufgenommen wurde

# Shared by the crop and the repair tool.
develop-done = Fertig
develop-crop-done-hint = Zuschneiden beenden (Eingabe)
develop-crop-straighten-by-lines = Nach Linien ausrichten

# { $upright } is a stable select key ("level"/"vertical"/"full"). The hints
# are complete messages: the previous ", by lines that are found in it" suffix
# is part of each branch, not assembled in Rust.
develop-crop-upright-name =
    { $upright ->
        [level] Gerade
        [vertical] Vertikal
       *[full] Voll
    }
develop-crop-upright-hint =
    { $upright ->
        [level] Das Foto nur drehen, anhand von Linien, die darin gefunden werden
        [vertical] Wände und andere senkrechte Linien parallel machen, anhand von Linien, die im Foto gefunden werden
       *[full] Senkrechte und waagerechte Linien parallel machen, anhand von Linien, die im Foto gefunden werden
    }
develop-crop-draw-lines = Linien zeichnen

# The previous Rust line-continuation literal is byte-identical here.
develop-crop-draw-lines-hint = Zeichnen Sie entlang von Kanten, die senkrecht oder waagerecht sein sollen. Eine Linie dreht das Foto. Zwei derselben Art korrigieren auch die Perspektive
develop-crop-remove-lines = Linien entfernen
develop-crop-remove-lines-hint = Das Foto bleibt, wie es ist
develop-status-crop-line-too-strong = Diese Linie würde eine zu starke Korrektur erfordern
develop-status-looking-for-lines = Linien werden gesucht…
develop-status-photo-straightened = Foto ausgerichtet

# The repair tool.
develop-error-repairs-place = Die Reparaturen konnten nicht gesetzt werden: { $technical-details }
develop-error-repair-move = Die Reparatur konnte nicht verschoben werden: { $technical-details }
develop-error-repair-source-move = Die Quelle konnte nicht verschoben werden: { $technical-details }
develop-error-nothing-repaired = Nichts repariert: { $technical-details }
develop-error-repair-delete = Die Reparatur konnte nicht gelöscht werden: { $technical-details }
develop-status-repair-deleted = Reparatur gelöscht
develop-error-repair-change = Die Reparatur konnte nicht geändert werden: { $technical-details }

# { $number } is the raw 1-based index of the selected repair, { $count } the
# raw total number of repairs.
develop-repair-selected = Reparatur { $number } von { $count }
develop-repair-new = Neue Reparaturen

# { $kind } is a stable select key ("heal"/"clone"/"red-eye").
develop-repair-kind-name =
    { $kind ->
        [heal] Reparieren
        [clone] Klonen
       *[red-eye] Rotes Auge
    }
develop-repair-kind-hint =
    { $kind ->
        [heal] Die Struktur einer anderen Stelle verwenden, mit Farbe und Helligkeit der Umgebung
        [clone] Eine andere Stelle unverändert kopieren
       *[red-eye] Eine rote Pupille abdunkeln. Alles andere im Kreis bleibt
    }
develop-repair-size = Größe
develop-repair-softness = Weichheit
develop-repair-other-source = Andere Quelle
develop-repair-other-source-hint = Eine andere Stelle des Fotos verwenden. Sie können auch den weißen Kreis ziehen

# Combined with its shortcut by shortcut-hint, like the toolbar hints.
develop-repair-delete-hint = Diese Reparatur löschen
develop-repair-delete-all = Alle löschen
develop-error-repairs-delete = Die Reparaturen konnten nicht gelöscht werden: { $technical-details }

# { $count } is the raw number of deleted repairs. The previous English used
# the plural for every count, also for one; that output stays byte-identical.
develop-status-repairs-deleted = { $count } Reparaturen gelöscht
develop-repair-note = Reparaturen ändern das Foto unter allen Ebenen und Anpassungen.

# The repair search.
develop-repair-search-dust = Staub
develop-repair-search-sensitivity = Empfindlichkeit
develop-repair-search-dust-hint = Kleine dunkle Flecken auf glatten Flächen reparieren, zum Beispiel am Himmel
develop-repair-search-find-dust = Staub suchen
develop-repair-search-skin = Haut

# The previous Rust line-continuation literal is byte-identical here.
develop-repair-search-blemishes-hint = Pickel und kleine Flecken in Gesichtern reparieren. Dunkle Muttermale bleiben. Klicken Sie auf einen Kreis, um eine Reparatur zu ändern oder zu löschen
develop-repair-search-find-blemishes = Unreinheiten suchen
develop-repair-search-eyes = Augen
develop-repair-search-red-eyes-hint = Durch Blitzlicht rote Pupillen abdunkeln. Um eine von Hand zu korrigieren, wählen Sie oben „Rotes Auge“ und klicken darauf
develop-repair-search-find-red-eyes = Rote Augen suchen
develop-repair-search-hair = Haare
develop-repair-search-stray-hairs-hint = Einzelne Haare vor dem Hintergrund um Köpfe reparieren. Klicken Sie auf eine Linie, um eine Reparatur zu ändern oder zu löschen
develop-repair-search-find-stray-hairs = Abstehende Haare suchen
develop-repair-search-all = Alle Reparaturen
develop-repair-search-copy = Kopieren
develop-repair-search-copy-hint = Für andere Fotos mit demselben Staub. Um sie in mehrere Fotos einzufügen, wählen Sie diese in der Bibliothek aus und klicken mit der rechten Maustaste auf eines davon
develop-repair-search-paste = Einfügen
develop-repair-search-paste-hint = Dieselben Stellen des Kamerasensors in diesem Foto reparieren
develop-status-looking-for-dust = Staub wird gesucht…
develop-status-looking-for-blemishes = Unreinheiten werden gesucht…
develop-status-looking-for-red-eyes = Rote Augen werden gesucht…
develop-status-looking-for-stray-hairs = Abstehende Haare werden gesucht…
develop-status-pasting-repairs = Reparaturen werden eingefügt…
develop-status-no-repairs-to-copy = Es gibt nichts zu kopieren. Rote Augen sind in anderen Fotos an anderer Stelle

# { $count } is the raw number of copied repairs.
develop-status-repairs-copied =
    { $count ->
        [one] { $count } Reparatur
       *[other] { $count } Reparaturen
    } kopiert
develop-error-repairs-find = Es konnte nicht nach Reparaturen gesucht werden: { $technical-details }

# The search results are complete messages with raw numeric arguments, so a
# cached status renders again in another catalog. { $outside } is the raw
# number of found repairs without a source; the previous English used no noun
# for it, and that stays byte-identical.
develop-status-no-red-eyes-found = Keine roten Augen gefunden
develop-status-no-red-eyes-found-with-outside = Keine roten Augen gefunden. { $outside } passten nicht in dieses Foto
develop-status-nothing-new-to-repair = Nichts Neues zu reparieren
develop-status-nothing-new-to-repair-with-outside = Nichts Neues zu reparieren. { $outside } passten nicht in dieses Foto
develop-status-repairs-added =
    { $count ->
        [one] { $count } Reparatur
       *[other] { $count } Reparaturen
    } hinzugefügt
develop-status-repairs-added-with-outside =
    { $count ->
        [one] { $count } Reparatur
       *[other] { $count } Reparaturen
    } hinzugefügt. { $outside } passten nicht in dieses Foto

# { $count } is the raw number of photos to repair.
develop-status-repairing-photos =
    { $count ->
        [one] { $count } Foto wird
       *[other] { $count } Fotos werden
    } repariert…

# Shared by pasting into the open photo and into library photos.
develop-error-repairs-paste = Die Reparaturen konnten nicht eingefügt werden: { $technical-details }

# The copy report for library photos. { $changed } is the raw number of
# changed photos, { $outside } of repairs without a source, { $failed } of
# failed photos. Each combination is a complete message; the previous English
# assembled them from fragments.
develop-status-repairs-pasted =
    { $changed ->
        [one] { $changed } Foto
       *[other] { $changed } Fotos
    } repariert
develop-status-repairs-pasted-with-outside =
    { $changed ->
        [one] { $changed } Foto
       *[other] { $changed } Fotos
    } repariert. { $outside ->
        [one] { $outside } Reparatur passte
       *[other] { $outside } Reparaturen passten
    } nicht
develop-status-repairs-pasted-with-failed =
    { $changed ->
        [one] { $changed } Foto
       *[other] { $changed } Fotos
    } repariert. { $failed ->
        [one] { $failed } Foto
       *[other] { $failed } Fotos
    } fehlgeschlagen
develop-status-repairs-pasted-with-outside-and-failed =
    { $changed ->
        [one] { $changed } Foto
       *[other] { $changed } Fotos
    } repariert. { $outside ->
        [one] { $outside } Reparatur passte
       *[other] { $outside } Reparaturen passten
    } nicht. { $failed ->
        [one] { $failed } Foto
       *[other] { $failed } Fotos
    } fehlgeschlagen

# The canvas and its zoom. { $kind } is a stable select key ("fit"/"scale");
# { $percent } is the raw numeric readout, formatted in Rust ("{:.0}") so it
# stays byte-identical; the catalog supplies the wording around it.
develop-canvas-zoom =
    { $kind ->
        [fit] Ganz { $percent } %
       *[scale] { $percent } %
    }
develop-canvas-zoom-in-hint = Vergrößern (Mausrad)
develop-canvas-fit-hint = An Fenster anpassen (Doppelklick auf das Foto)
develop-canvas-zoom-out-hint = Verkleinern (Mausrad)

# The empty canvas reuses develop-no-photo-open for its label.
develop-canvas-choose-in-library = Wählen Sie eines in der Bibliothek

# The focus mode. { $name } is the raw stored filename of the shown photo.
# The separator and wording come from the catalog, not from Rust fragments.
develop-focus-opening = { $name }  ·  Wird geöffnet…

# { $zoom } is the complete zoom message, formatted as a named argument.
develop-focus-zoom = { $name }  ·  { $zoom }
develop-focus-before = Vorher
develop-focus-before-hint = Das Foto ohne Bearbeitungen anzeigen
develop-focus-compare-hint = Links unbearbeitet, rechts bearbeitet

# Combined with its shortcut by shortcut-hint, like the toolbar hints.
develop-focus-show-panels = Die Bereiche wieder anzeigen

# { $hint } is the complete shortcut hint, formatted as a named argument; the
# previous Rust concatenation appended " or Esc" to it.
develop-focus-exit = Beenden
develop-focus-exit-hint = { $hint } oder Esc

# The focus points.
develop-focus-points-name = Fokuspunkte
develop-focus-points-hint = Anzeigen, worauf die Kamera fokussiert hat
develop-focus-points-unavailable = Die Kamera hat in diesem Foto keine Fokuspunkte gespeichert

# The camera JPEG.
develop-camera-jpeg-name = Kamera-JPEG
develop-camera-jpeg-hint = Das JPEG der Kamera anzeigen, ohne Ihre Bearbeitungen
develop-camera-jpeg-opening = Das JPEG wird geöffnet…
develop-error-camera-jpeg-cannot-show = Das JPEG kann nicht angezeigt werden: { $technical-details }
develop-error-camera-jpeg-show = Das JPEG konnte nicht angezeigt werden: { $technical-details }

# The loupe. The "100%" corner label is a pure numeric readout and stays raw.
develop-loupe-hint = Ziehen Sie, um eine andere Stelle zu sehen, oder klicken Sie auf das Foto
develop-error-loupe-update = Die 100-%-Ansicht konnte nicht aktualisiert werden: { $technical-details }

# The filmstrip. All counts and dimensions are raw numbers.
develop-filmstrip-empty = Die Bibliothek zeigt keine Fotos

# { $position } is the raw 1-based position, { $count } the raw number of photos.
develop-filmstrip-position = { $position } von { $count }

# { $name } is the raw filename, { $variant } the raw copy number.
develop-filmstrip-variant = { $name }, Kopie { $variant }

# { $cropped } is a stable select key ("cropped"/"neutral"); { $width } and
# { $height } are the raw pixel dimensions.
develop-filmstrip-size =
    { $cropped ->
        [cropped] { $width } × { $height }, zugeschnitten
       *[neutral] { $width } × { $height }
    }

# The Develop tool bar. { $tool } is a stable select key of the button name.
# Names with their own messages reuse them: People (develop-people-name),
# Before (develop-focus-before), Compare (library-compare), Undo and Redo
# (library-undo, library-redo).
develop-tool-name =
    { $tool ->
        [cursor] Zeiger
        [repair] Reparatur
        [gray] Grau
        [brush] Pinsel
        [linear] Linear
        [radial] Radial
        [brightness] Helligkeit
        [color] Farbe
        [wheel] Farbrad
        [subject] Motiv
        [dodge] Abwedeln
        [sky] Himmel
       *[filmstrip] Filmstreifen
    }

# Plain help messages, combined with their shortcut by shortcut-hint.
develop-tool-cursor-help = Ebenen auswählen und Griffe von Masken ziehen
develop-tool-repair-help = Staub, Unreinheiten und dünne Linien entfernen
develop-tool-grey-help = Auf etwas klicken, das neutral grau sein soll, um den Weißabgleich einzustellen
develop-tool-dodge-help = Abwedeln und Nachbelichten: Teile des Fotos nach und nach heller oder dunkler malen
develop-tool-compare-hint = Geteilte Ansicht: links unbearbeitet, rechts bearbeitet. Ziehen Sie die Trennlinie
develop-tool-filmstrip-hint = Die Fotos der Bibliothek unten anzeigen
develop-tool-export-hint = Das geöffnete Foto zur Exportliste hinzufügen
develop-tool-export-name = Exportieren
develop-tool-mask-name = Maske
develop-tool-people-select-label = Auswählen

# Help messages with the mask suffix. { $command } is the raw formatted COMMAND
# modifier; { $shortcut } is the raw formatted key of the action. The bound and
# unbound variants are separate complete messages, so no prelocalized fragment
# is passed into another sentence. The line break after the first line is part
# of the message, byte-identical to the previous Rust "\n".
develop-tool-brush-help =
    Den Bereich malen, den eine Ebene ändert ({ $shortcut }).
    Ergänzt die Maske der ausgewählten Ebene. Ist der Hintergrund ausgewählt, entsteht eine Ebene ({ $command }+Z entfernt sie).
develop-tool-brush-help-no-shortcut =
    Den Bereich malen, den eine Ebene ändert.
    Ergänzt die Maske der ausgewählten Ebene. Ist der Hintergrund ausgewählt, entsteht eine Ebene ({ $command }+Z entfernt sie).
develop-tool-linear-help =
    Auf dem Foto ziehen, um einen Verlauf von einer Seite zur anderen zu erstellen.
    Ergänzt die Maske der ausgewählten Ebene. Ist der Hintergrund ausgewählt, entsteht eine Ebene ({ $command }+Z entfernt sie).
develop-tool-radial-help =
    Auf dem Foto ziehen, um einen runden Verlauf zu erstellen.
    Ergänzt die Maske der ausgewählten Ebene. Ist der Hintergrund ausgewählt, entsteht eine Ebene ({ $command }+Z entfernt sie).
develop-tool-brightness-help =
    Auf das Foto klicken, um alles mit dieser Helligkeit auszuwählen.
    Ergänzt die Maske der ausgewählten Ebene. Ist der Hintergrund ausgewählt, entsteht eine Ebene ({ $command }+Z entfernt sie).
develop-tool-color-help =
    Auf das Foto klicken, um alles mit dieser Farbe auszuwählen.
    Ergänzt die Maske der ausgewählten Ebene. Ist der Hintergrund ausgewählt, entsteht eine Ebene ({ $command }+Z entfernt sie).
develop-tool-wheel-help =
    Einen Farbbereich in einem Farbrad auswählen.
    Ergänzt die Maske der ausgewählten Ebene. Ist der Hintergrund ausgewählt, entsteht eine Ebene ({ $command }+Z entfernt sie).
develop-tool-subject-help =
    Einen Rahmen um etwas ziehen, um es auszuwählen.
    Ergänzt die Maske der ausgewählten Ebene. Ist der Hintergrund ausgewählt, entsteht eine Ebene ({ $command }+Z entfernt sie).
develop-tool-sky-help =
    Den Himmel auswählen, ohne seine Spiegelungen.
    Ergänzt die Maske der ausgewählten Ebene. Ist der Hintergrund ausgewählt, entsteht eine Ebene ({ $command }+Z entfernt sie).
develop-tool-people-help =
    Personen retuschieren oder ihre Haare, Haut, Augen oder andere Teile auswählen.
    Das Auswählen ergänzt die Maske der ausgewählten Ebene. Ist der Hintergrund ausgewählt, entsteht eine Ebene ({ $command }+Z entfernt sie).
develop-tool-mask-help =
    Die Maske der ausgewählten Ebene rot färben ({ $shortcut }).
    Ebenen ohne Änderungen zeigen sie immer.
develop-tool-mask-help-no-shortcut =
    Die Maske der ausgewählten Ebene rot färben.
    Ebenen ohne Änderungen zeigen sie immer.

# Print module. Product names, printer names, paper and photo size names,
# units, and symbolic glyphs are not translated.
print-no-photos = Wählen Sie zum Drucken Fotos in der Bibliothek aus, oder öffnen Sie eines unter „Entwickeln“.
print-photos-not-loaded = Die ausgewählten Fotos konnten nicht geladen werden.
print-photos-to-print = Zu druckende Fotos:
print-photos-missing =
    { $count ->
        [one] { $count } Foto konnte nicht geladen werden und wird nicht gedruckt
       *[other] { $count } Fotos konnten nicht geladen werden und werden nicht gedruckt
    }
print-photo-number = Foto { $number }
print-save-as-pdf = Als PDF speichern…
print-print = Drucken
print-presets-title = Vorgaben
print-my-presets = Eigene Vorgaben
print-save-as-preset = Als Vorgabe speichern…
print-save-as-preset-hint = Die aktuellen Einstellungen speichern, um sie wieder zu verwenden

# { $name } is the raw preset name.
status-print-preset-deleted = Druckvorgabe „{ $name }“ gelöscht
error-print-presets-save = Die Vorgaben konnten nicht gespeichert werden: { $technical-details }
status-print-preset-saved = Druckvorgabe „{ $name }“ gespeichert
print-preset-new-name = Neuer Name von „{ $name }“
print-preset-name-label = Name der Vorgabe
print-preset-name-taken = Eine andere Vorgabe hat diesen Namen
status-print-preset-renamed = Druckvorgabe in „{ $name }“ umbenannt
print-printer = Drucker
print-no-printers = Keine Drucker gefunden. Speichern Sie stattdessen als PDF.
print-choose-printer = Drucker wählen
print-printer-default = { $name } (Standard)
print-copies = Kopien:
print-layout = Layout
print-template = Vorlage
print-layout-template =
    { $template ->
        [single-image] Einzelbild
        [contact-sheet] Kontaktabzug
       *[picture-package] Bildpaket
    }
print-rotate-to-fit = Passend drehen
# Was unter jedem Foto gedruckt wird.
print-caption = Text darunter
print-caption-value =
    { $text ->
       *[none] Keiner
        [title] Titel
        [caption] Beschreibung
        [file-name] Dateiname
    }
print-caption-size-prefix = { "Größe: " }
print-caption-missing =
    { $count ->
        [one] { $count } Foto hat diesen Text nicht
       *[other] { $count } Fotos haben diesen Text nicht
    }
print-caption-no-room =
    { $count ->
        [one] Der Text von { $count } Foto ist zu groß für die Seite und fehlt im Druck
       *[other] Die Texte von { $count } Fotos sind zu groß für die Seite und fehlen im Druck
    }
print-caption-unknown-characters =
    { $count ->
        [one] Der Text von { $count } Foto enthält Zeichen, die nicht gedruckt werden können. Sie fehlen im Druck.
       *[other] Die Texte von { $count } Fotos enthalten Zeichen, die nicht gedruckt werden können. Sie fehlen im Druck.
    }
print-alignment = Ausrichtung
print-alignment-value =
    { $alignment ->
       *[center] Mitte
        [top-left] Oben links
    }

# Widget prefixes keep their trailing space inside a string literal.
print-rows-prefix = { "Zeilen: " }
print-columns-prefix = { "Spalten: " }
print-spacing-prefix = { "Abstand: " }
print-cells = Zellen:
print-cell-size = { $width }×{ $height } mm
print-add-cell = + Zelle hinzufügen
print-page = Seite
print-paper = Papier
print-paper-custom = Eigenes
print-paper-width-prefix = { "Breite: " }
print-paper-height-prefix = { "Höhe: " }
print-orientation = Seitenformat
print-orientation-value =
    { $orientation ->
       *[portrait] Hochformat
        [landscape] Querformat
    }
print-margins = Ränder (mm):
print-margin-side =
    { $side ->
        [top] { "O " }
        [right] { "R " }
        [bottom] { "U " }
       *[left] { "L " }
    }
print-output = Ausgabe
print-dpi-prefix = { "DPI: " }
print-colors = Farben
print-colors-hint = Behalten Sie sRGB, wenn sich der Drucker um die Farben kümmert. Schalten Sie mit einem Profil die Farbkorrektur des Druckers aus.
print-profile-hint = Eine ICC-Datei für Ihren Drucker und Ihr Papier verwenden
error-print-cmyk-profile = Dieses Profil ist für CMYK. Zum Drucken ist eines für RGB nötig
print-sharpening = Schärfung
print-sharpening-value =
    { $preset ->
        [none] Keine
        [print-glossy] Druck glänzend
        [print-matte] Druck matt
       *[screen] Bildschirm
    }
print-sharpening-amount = Betrag
print-nothing-to-preview = Keine Vorschau vorhanden.
print-page-of = Seite { $current } von { $total }
print-guides = Hilfslinien
print-choose-printer-first = Wählen Sie zuerst einen Drucker.
print-printer-gone = Der Drucker ist nicht mehr da. Wählen Sie einen anderen.
print-file-filter-pdf = PDF
print-preset-changed-label = { "* " }{ $name }
print-preset-update = Mit aktuellen Einstellungen aktualisieren
print-preset-rename-menu = Umbenennen…
print-preset-changed-hint = Die Einstellungen wurden seitdem geändert. Klicken Sie, um die Vorgabe wieder zu verwenden.
print-preset-apply-hint = Klicken, um diese Vorgabe anzuwenden

# Export module. Format and color space names, paths, and units are not translated.
export-format-dng = DNG (Original kopieren)
export-format-unknown = Unbekannt
export-overwrite-policy =
    { $policy ->
       *[ask] Fragen
        [rename] Umbenennen
        [skip] Überspringen
        [overwrite] Überschreiben
    }
export-status-wait-finished = Warten Sie, bis der laufende Export beendet ist, oder stoppen Sie ihn
export-status-dropped =
    { $count ->
        [one] { $count } früheres Foto noch ohne Datei: nicht mehr in der Liste
       *[other] { $count } frühere Fotos noch ohne Datei: nicht mehr in der Liste
    }
export-status-preset-missing = Die Exportvorgabe „{ $name }“ des Projekts gibt es nicht mehr

# { $filename } is raw. { $copy-kind } is zero or nonzero and gates the raw
# { $copy } variant number. { $project-kind } is same or different.
export-status-queued =
    { $filename }{ $copy-kind ->
        [zero] { "" }
       *[nonzero] { ", " }Kopie { $copy }
    } zur Exportliste hinzugefügt: { $count ->
        [one] { $count } Foto
       *[other] { $count } Fotos
    }{ $project-kind ->
        [same] { "" }
        [folder] { ". " }Das Projekt des ersten Fotos bestimmt den Ordner und das Wasserzeichen
       *[different] { ". " }Das Projekt des ersten Fotos bestimmt das Wasserzeichen
    }
export-status-queued-already =
    { $filename }{ $copy-kind ->
        [zero] { "" }
       *[nonzero] { ", " }Kopie { $copy }
    } ist schon in der Exportliste
export-status-left-over =
    { $count ->
        [one] { $count } Foto
       *[other] { $count } Fotos
    } vom letzten Export übrig. Leeren Sie die Liste, um andere zu exportieren
export-queue-header =
    { $count ->
        [one] { $count } Foto
       *[other] { $count } Fotos
    } in der Liste
export-queue-clear = Leeren
export-queue-empty = Keine Fotos in der Liste. Wählen Sie „Exportieren“ unter „Entwickeln“ oder in der Bibliothek.
export-queue-remove-hint = Aus der Liste entfernen. Das Foto bleibt in der Bibliothek
export-queue-photo-label-copy = { $filename }, Kopie { $number }
export-action-publish = Veröffentlichen…
export-action-export-and-publish = Exportieren und veröffentlichen…
export-action-publish-hint = Fragt zuerst nach der Galerie und danach, was Besucher dürfen
export-action-not-ready-hint = Fügen Sie zuerst Fotos hinzu, und wählen Sie, wo sie gespeichert werden
export-action-export = Exportieren
export-action-export-hint = Die Fotos in der Liste exportieren
# { $count } is how many queued photos have Content Credentials.
# DNG exports are copies and keep them, so they get no warning.
export-credentials-lost = { $count ->
    [one] Dieser Export behält die Inhaltsnachweise eines Fotos nicht
   *[other] Dieser Export behält die Inhaltsnachweise von { $count } Fotos nicht
}
export-camera-jpeg = Kamera-JPEG von RAW+JPEG-Paaren
export-camera-jpeg-publish-hint = Veröffentlicht das JPEG der Kamera, ohne Ihre Bearbeitungen
export-camera-jpeg-hint = Exportiert das JPEG der Kamera, ohne Ihre Bearbeitungen, aber mit allen Einstellungen unten. Andere Fotos werden wie üblich exportiert.
export-camera-jpeg-disabled-hint = Kopien des Originals sind immer die RAW-Datei
export-watermark = Wasserzeichen
export-file = Datei
export-format = Format
export-quality = Qualität
export-lossless = Verlustfrei
export-lossless-hint = Behält jedes Pixel unverändert. Die Dateien sind viel größer
export-bit-depth = Bittiefe
export-bit-depth-value =
    { $depth ->
        [bits-8] 8 Bit
       *[bits-16] 16 Bit
    }
export-hdr-color-space-hint = Farbraum: Rec. 2020, 10 Bit
export-hdr-jpeg-hint = Die Datei enthält auch das gewöhnliche Foto und sieht daher überall richtig aus. Apps und Bildschirme mit HDR zeigen die helleren Lichter (Ultra HDR, ISO 21496-1).
export-hdr-avif-hint = Die Datei enthält nur das hellere Foto (HDR10). Apps ohne HDR können es zu dunkel oder zu hell anzeigen. JPEG-Dateien sehen überall richtig aus.
export-hdr = HDR: Lichter heller als Weiß
export-hdr-disabled-hint = Wählen Sie zuerst einen Farbraum statt Ihres eigenen Profils
export-color-space = Farbraum
export-profile = Profil…
export-profile-hint = Eine ICC-Datei für RGB oder CMYK verwenden, zum Beispiel die Ihres Druckdienstleisters.
export-intent = Priorität
export-intent-hint = Was mit Farben geschieht, die nicht gedruckt werden können. „Perzeptiv“ staucht alle Farben, um Platz für sie zu schaffen, „Relativ farbmetrisch“ schneidet sie nur ab. Profile ohne Tabellen tun immer Letzteres.
export-status-cmyk-profile = Dieses Profil ist für CMYK. Es funktioniert mit JPEG- und TIFF-Dateien
error-export-profile = Das Profil kann nicht verwendet werden: { $technical-details }
export-size = Größe
export-resize = Größe ändern
export-enlarge-hint = Fotos, die kleiner als die gewählte Größe sind, erhalten neue Details von einem Netz auf diesem Computer, bis zur vierfachen Breite. Dauert mit Grafikkarte Sekunden pro Foto, ohne sie Minuten
export-enlarge-no-size = Wählen Sie eine Größe, um Fotos zu vergrößern
export-sharpen-for = Schärfen für
export-sharpen-preset =
    { $preset ->
        [off] Aus
        [screen] Bildschirm
        [print-glossy] Druck glänzend
       *[print-matte] Druck matt
    }
export-amount = Betrag
export-metadata = Metadaten
export-metadata-copy-hint = Eine Kopie des Originals behält alle seine Metadaten, einschließlich eigener Felder und Standort. Die Auswahl der Metadaten für den Export wird nicht angewendet.
error-export-metadata-fields = Die eigenen Metadatenfelder konnten nicht aufgelistet werden: { $technical-details }
export-metadata-include = Einschließen
export-metadata-choice =
    { $choice ->
       *[all] Alle
        [none] Keine
        [custom] Auswahl
    }
export-metadata-camera = Kamera, Belichtung und Datum
export-metadata-location = Standort (GPS)
export-metadata-description = Titel und Beschreibung
export-metadata-comments = Kommentare
export-metadata-copyright = Copyright und Urheber
export-metadata-keywords = Stichwörter
export-metadata-rating = Bewertung und Farbe
export-metadata-edits = Bearbeitungen von Lumenark
export-metadata-edits-hint = Andere könnten sehen, wie Sie das Foto bearbeitet haben
export-metadata-custom-fields = Eigene Metadatenfelder
export-metadata-no-custom-fields = Es gibt noch keine eigenen Felder. Sie können sie in den Einstellungen unter „Metadaten“ hinzufügen.
export-metadata-select-all = Alle auswählen
export-metadata-select-none = Auswahl aufheben
export-watermark-copy-hint = Eine Kopie des Originals hat kein Wasserzeichen.
export-watermark-project-hint = Das Projekt dieser Fotos hat ein eigenes Wasserzeichen, das stattdessen verwendet wird.
export-save-to = Speichern in
export-destination =
    { $destination ->
        [folder] Ein Ordner
        [library-folders] Ordner wie in der Bibliothek
       *[originals] Neben den Originalen
    }
export-destination-library-folders-hint = Jedes Foto kommt im gewählten Ordner in einen Ordner wie seinen virtuellen. Ein Foto in mehreren virtuellen Ordnern wird einmal exportiert.
export-destination-originals-hint = Jedes Foto kommt in den Ordner seines Originals. Dateien dort werden nie ersetzt.
export-if-file-exists = Datei vorhanden
export-folder = Ordner
export-choose-folder = Wählen…
export-no-folder-chosen = Kein Ordner gewählt
export-only-for-project = Nur für diese Fotos, weil ihr Projekt einen eigenen Ordner auf dem Datenträger hat.

# { $kind } is full, long-edge, width, height, or percent. { $pixels } and
# { $percent } are raw numbers; the unused one is 0.
export-resize-label =
    { $kind ->
        [full] Volle Auflösung
        [long-edge] Lange Seite { $pixels } px
        [width] Breite { $pixels } px
        [height] Höhe { $pixels } px
       *[percent] { $percent } % der Größe
    }
export-resize-megapixels = { $megapixels } MP
export-own-size-long-edge = Lange Seite…
export-own-size-width = Breite…
export-own-size-height = Höhe…
export-own-size-megapixels = Megapixel…
export-own-size-percent = Prozent…
export-resize-drag-hint-enlarged = Klicken Sie, um eine Zahl einzugeben, oder ziehen Sie. Kleinere Fotos werden mit KI vergrößert
export-resize-drag-hint-not-enlarged = Klicken Sie, um eine Zahl einzugeben, oder ziehen Sie. Kleinere Fotos werden nicht vergrößert

# Export run: photo states, progress, summaries, and errors. Paths and stored
# failure reasons are raw data and are not translated.
export-state-waiting = Wartet
export-state-not-exported = Nicht exportiert
export-state-stopped-hint = Der Export wurde gestoppt
export-state-exporting = Wird exportiert…
export-state-exported = Exportiert
export-state-skipped-hint = Die Datei ist vorhanden: { $path }
export-state-skipped = Übersprungen
export-state-failed = Fehlgeschlagen
export-status-exported-file = Exportiert: { $path }
export-status-skipped-file = Nicht exportiert, Datei vorhanden: { $path }

# { $start } is stopped or finished. Each *-kind is zero or nonzero and gates
# its raw count argument.
export-status-summary =
    { $start ->
        [stopped] Export gestoppt
       *[finished] Export beendet
    }: { $written } exportiert{ $skipped-kind ->
        [zero] { "" }
       *[nonzero] { ", " }{ $skipped } übersprungen
    }{ $failed-kind ->
        [zero] { "" }
       *[nonzero] { ", " }{ $failed } fehlgeschlagen
    }{ $remaining-kind ->
        [zero] { "" }
       *[nonzero] { ", " }{ $remaining } nicht exportiert
    }
# Like export-status-summary, repeated with the Content Credentials that the
# export did not keep. { $credentials } is how many photos had them; the
# parenthetical count needs no plural.
# { $credentials-kind } is zero or nonzero and gates the clause.
export-status-summary-credentials-lost =
    { $start ->
        [stopped] Export gestoppt
       *[finished] Export beendet
    }: { $written } exportiert{ $skipped-kind ->
        [zero] { "" }
       *[nonzero] { ", " }{ $skipped } übersprungen
    }{ $failed-kind ->
        [zero] { "" }
       *[nonzero] { ", " }{ $failed } fehlgeschlagen
    }{ $remaining-kind ->
        [zero] { "" }
       *[nonzero] { ", " }{ $remaining } nicht exportiert
    }{ $credentials-kind ->
        [zero] { "" }
       *[nonzero] { ", " }Inhaltsnachweise nicht behalten ({ $credentials })
    }
export-progress-photos = { $done } von { $total }
export-progress-enlarging = { $done } von { $total }, Vergrößern { $percent } %
error-export-failed = Der Export ist fehlgeschlagen: { $technical-details }
error-export-folder-missing = Der Export ist fehlgeschlagen: Der Ordner { $path } wurde nicht gefunden. Verbinden Sie sein Laufwerk, oder wählen Sie einen anderen
export-status-exporting =
    { $count ->
        [one] { $count } Foto wird
       *[other] { $count } Fotos werden
    } exportiert…
export-stopping = Wird gestoppt…
export-stop = Export stoppen
export-show = Anzeigen
export-continue = Export fortsetzen
export-continue-hint = Den Rest mit denselben Einstellungen und Namen exportieren
export-left-to-export =
    Noch { $count ->
        [one] { $count } Foto
       *[other] { $count } Fotos
    } zu exportieren
error-export-queue-save = Die Exportliste konnte nicht gespeichert werden: { $technical-details }
export-stopping-after-current = Wird nach dem aktuellen Foto gestoppt…
export-cancel-hint = Nach dem aktuellen Foto stoppen, oder während es vergrößert wird. Bereits exportierte Dateien bleiben
export-retry-failed = { $count } Fehlgeschlagene erneut versuchen
export-retry-remaining = Übrige { $count } exportieren
export-retry-hint = Lässt fertige Fotos aus. Verwendet die Einstellungen oben

# Export presets. Preset names, watermark text, and folder paths are raw data.
export-preset-summary-camera-jpeg = JPEG von RAW+JPEG-Paaren
export-preset-summary-enlarges = Kleinere Fotos werden mit KI vergrößert
export-preset-summary-watermark = Wasserzeichen: { $text }
export-preset-summary-destination =
    { $destination ->
        [folder] Speichern in: Ein Ordner
        [library-folders] Speichern in: Ordner wie in der Bibliothek
       *[originals] Speichern in: Neben den Originalen
    }
export-preset-summary-folder = Ordner: { $folder }

# Service-owned built-in Export presets use stable owner-side kinds. The raw
# persisted names and descriptions are not these display messages.
export-builtin-preset-name =
    { $preset ->
        [original] Original
        [instagram] Instagram
        [web] Web
        [web-webp] Web (WebP)
        [print] Druck
        [print-jpeg] Druck (JPEG)
        [email] E-Mail
       *[dng-archive] DNG (Archiv)
    }
export-builtin-preset-description =
    { $preset ->
        [original] Volle Auflösung, minimale Komprimierung
        [instagram] JPEG mit 1080 px, optimiert für soziale Medien
        [web] JPEG mit 2048 px für Webgalerien
        [web-webp] WebP mit 2048 px für moderne Browser
        [print] TIFF mit 16 Bit in voller Auflösung, Adobe RGB
        [print-jpeg] JPEG mit Qualität 95 in voller Auflösung, Adobe RGB
        [email] JPEG mit 1024 px zum Teilen
       *[dng-archive] Die ursprüngliche RAW-Datei als DNG kopieren
    }
export-presets-title = Vorgaben
export-my-presets = Eigene Vorgaben
export-no-presets = Noch keine. Wählen Sie rechts die Einstellungen, und speichern Sie sie.
export-save-as-preset = Als Vorgabe speichern…
export-save-as-preset-hint = Die Einstellungen rechts speichern, um sie wieder zu verwenden
status-export-preset-deleted = Exportvorgabe „{ $name }“ gelöscht
error-export-presets-save = Die Vorgaben konnten nicht gespeichert werden: { $technical-details }
status-export-preset-saved = Exportvorgabe „{ $name }“ gespeichert
export-preset-new-name = Neuer Name von „{ $name }“
export-preset-name-label = Name der Vorgabe
export-preset-destination-hover =
    { $destination ->
        [folder] Ein Ordner
        [library-folders] Ordner wie in der Bibliothek
       *[originals] Neben den Originalen
    }: { $folder }
export-preset-include-destination = Speicherort einschließen
export-preset-name-taken = Eine andere Vorgabe hat diesen Namen
status-export-preset-renamed = Exportvorgabe in „{ $name }“ umbenannt
error-export-preset-rename = Die Vorgabe konnte nicht umbenannt werden: { $technical-details }
export-preset-update = Mit aktuellen Einstellungen aktualisieren
export-preset-rename-menu = Umbenennen…
export-preset-changed-label = { "* " }{ $name }
export-preset-changed-hint = Die Einstellungen wurden seitdem geändert. Klicken Sie, um die Vorgabe wieder zu verwenden.

# Galleries and publishing. Gallery names, Hub addresses, links, dates, and
# watermark text are raw data and are not translated.
gallery-link-end =
    { $end ->
        [week] In 7 Tagen
        [month] In 30 Tagen
        [three-months] In 90 Tagen
        [year] In einem Jahr
       *[date] An einem Datum
    }
gallery-visitors-may = Besucher dürfen
gallery-rights =
    { $rights ->
       *[view] Ansehen
        [comment] Kommentieren
        [comment-and-rate] Kommentieren und bewerten
    }
gallery-rights-view-hint = Die Fotos ansehen. Niemand kann sie bearbeiten.
gallery-rights-comment-hint = Die Fotos ansehen und Kommentare schreiben. Niemand kann sie bearbeiten.
gallery-rights-comment-and-rate-hint = Die Fotos ansehen, Kommentare schreiben und Sterne und Farben vergeben. Niemand kann sie bearbeiten.
gallery-bring-back = Nach Lumenark zurückholen
gallery-bring-back-comments = Kommentare
gallery-bring-back-comments-disabled = Besucher dürfen nicht kommentieren
gallery-bring-back-ratings = Sterne und Farben
gallery-bring-back-ratings-disabled = Besucher dürfen nicht bewerten
gallery-link-ends = Der Link endet

# The order of year, month, and day must stay.
gallery-date-hint = JJJJ-MM-TT
gallery-date-invalid = Geben Sie einen Tag in der Zukunft ein, etwa 2027-01-31
gallery-publish-heading =
    { $count ->
        [one] { $count } Foto
       *[other] { $count } Fotos
    } veröffentlichen
gallery-watermark-value = „{ $text }“
gallery-watermark-none = Keines. Besucher können die Bilder ohne Wasserzeichen herunterladen
gallery-publish = Veröffentlichen
gallery-publish-disabled-hint = Geben Sie zuerst einen Namen und das Ende des Links ein
gallery-section = Galerie
gallery-new-gallery = Neue Galerie
gallery-name = Name
gallery-name-hint = Besucher sehen ihn
gallery-send-with = Mit den Fotos senden
gallery-send-with-hint = Alles andere bleibt auf diesem Computer. Das lässt sich später nicht ändern.
gallery-metadata-title = Titel
gallery-metadata-caption = Beschreibung
gallery-metadata-capture-time = Aufnahmezeit
gallery-metadata-camera = Kamera und Belichtung
gallery-metadata-copyright = Urheber und Copyright
gallery-metadata-copyright-hint = In den Bildern enthalten. Die Galerie zeigt es nicht an
gallery-metadata-location = Standort
gallery-metadata-location-hint = Besucher können sehen, wo die Fotos aufgenommen wurden

# { $rights } is a stable key: view, comment, or comment-and-rate. { $end } is
# the raw formatted end date.
gallery-existing-terms =
    Besucher dürfen: { $rights ->
        [view] Ansehen
        [comment] Kommentieren
       *[comment-and-rate] Kommentieren und bewerten
    }. Der Link endet am { $end }.
gallery-existing-location-shown = Diese Galerie zeigt den Standort ihrer Fotos.
gallery-existing-location-not-shown = Diese Galerie zeigt den Standort ihrer Fotos nicht.
gallery-existing-photos-hint = Fotos, die schon in dieser Galerie sind, erhalten ihr neues Bild und behalten die Kommentare. Titel und andere Metadaten bleiben wie veröffentlicht.
gallery-estimate-now = Sie können weiterarbeiten, während die Fotos gesendet werden.
gallery-estimate-minutes =
    { $minutes ->
        [one] Das dauert etwa eine Minute
       *[other] Das dauert etwa { $minutes } Minuten
    }, wenn der Hub die übliche Anzahl von Anfragen zulässt. Sie können weiterarbeiten und Lumenark schließen. Es geht beim nächsten Start weiter.
gallery-export-to = Exportieren als
gallery-export-to-choice =
    { $choice ->
       *[files] Dateien
        [gallery] Galerie
        [both] Beides
    }
gallery-show-galleries = Galerien anzeigen
gallery-pictures = Bilder der Galerie
gallery-colors-hint = Die Farben sind sRGB. Originale werden nie an eine Galerie gesendet.
gallery-status-watermark-location = Das Wasserzeichen finden Sie unter „Exportieren“ rechts
error-gallery-edits-save = Die Fotos wurden nicht veröffentlicht, weil Bearbeitungen nicht gespeichert werden können: { $technical-details }
gallery-status-connect-hub = Verbinden Sie sich zuerst mit einem Lumenark Hub
error-gallery-publish = Die Fotos wurden nicht veröffentlicht: { $technical-details }
status-gallery-added =
    { $count ->
        [one] { $count } Foto
       *[other] { $count } Fotos
    } zur Galerie „{ $name }“ hinzugefügt

# Gallery window. Dates and server addresses are raw data.
gallery-state-publishing =
    Wird veröffentlicht, noch { $count ->
        [one] { $count } Foto
       *[other] { $count } Fotos
    }
gallery-state-not-finished = Nicht abgeschlossen
gallery-state-ended = Der Link wurde beendet
gallery-state-link-ended-on = Der Link endete am { $end }
gallery-state-link-works-until = Der Link gilt bis { $end }

# { $photos } and { $feedback } are raw counts. { $rights } is a stable key:
# view, comment, or comment-and-rate. { $feedback-kind } is zero or nonzero.
gallery-row-summary =
    { $photos ->
        [one] { $photos } Foto
       *[other] { $photos } Fotos
    } · Besucher dürfen: { $rights ->
        [view] Ansehen
        [comment] Kommentieren
       *[comment-and-rate] Kommentieren und bewerten
    }{ $feedback-kind ->
        [zero] { "" }
       *[nonzero]
            { " · " }{ $feedback ->
                [one] Ein Kommentar oder eine Bewertung
               *[other] { $feedback } Kommentare und Bewertungen
            }
    }
gallery-copy-link = Link kopieren
gallery-open = Öffnen
gallery-stop-publishing = Veröffentlichung stoppen
gallery-continue = Fortfahren
gallery-change-terms = Ändern…
gallery-change-terms-hint = Was Besucher dürfen, und wann der Link endet
gallery-change-terms-disabled-hint = Möglich, sobald es den Link gibt
gallery-end-link = Link beenden…
gallery-give-up = Aufgeben…
gallery-hide-photos = Fotos ausblenden
gallery-photos = Fotos
gallery-retry-failed = { $count } Fehlgeschlagene erneut versuchen
gallery-retry-hint = Verwendet die aktuellen Bearbeitungen
gallery-take-out = Herausnehmen…
gallery-take-out-disabled-hint = Stoppen Sie zuerst die Veröffentlichung
gallery-status-ended = Die Galerie wurde beendet. Besucher können sie nicht mehr öffnen
error-gallery-store-change = Die Änderung einer Galerie konnte nicht gespeichert werden: { $technical-details }
gallery-window-title = Galerien
gallery-no-galleries = Noch keine Galerien.
gallery-no-galleries-hint = Wählen Sie „Galerie“ unter „Exportieren“, um Fotos zu veröffentlichen.
gallery-on-server = Auf { $server }
gallery-other-computers = Von anderen Computern
gallery-other-computers-hint = Ihre Namen, Links und Fotos sind nur dort bekannt.
gallery-share-dates = Erstellt am { $created }, endet am { $ends }
gallery-question-end-title = „{ $name }“ beenden?
gallery-question-end-body = Besucher können die Galerie nicht mehr öffnen. Das lässt sich nicht rückgängig machen, aber Sie können die Fotos mit einem neuen Link erneut veröffentlichen.
gallery-question-end-accept = Beenden
gallery-question-end-share-title = Diesen Link beenden?
gallery-question-end-share-body = Besucher können die Galerie nicht mehr öffnen. Das lässt sich nicht rückgängig machen.
gallery-question-end-share-accept = Link beenden
gallery-question-take-out-title = Dieses Foto aus der Galerie nehmen?
gallery-question-take-out-body = Besucher sehen es nicht mehr. Das Foto bleibt in Ihrer Bibliothek.
gallery-question-take-out-accept = Herausnehmen
gallery-change-title = Galerie ändern

# Publishing notices, progress, and errors. Gallery names and Hub reasons are
# raw data.
publishing-notice-published = „{ $name }“ ist veröffentlicht
publishing-notice-not-finished = „{ $name }“ ist nicht abgeschlossen
error-galleries-read = Die Galerien konnten nicht gelesen werden: { $technical-details }
error-gallery-read = Eine Galerie konnte nicht gelesen werden: { $technical-details }
error-publishing-failed = Das Veröffentlichen ist fehlgeschlagen: { $technical-details }
error-publishing-stop = Die Veröffentlichung konnte nicht gestoppt werden: { $technical-details }
error-publishing-pause-backup = Die Galerien der Sicherung konnten nicht angehalten werden: { $technical-details }
publishing-stop-hint = Sie können später fortfahren, unter „Galerien“ im Menü
publishing-progress = { $done } von { $total }
publishing-continues-in = Geht weiter in { $seconds } s
publishing-publishing = Wird veröffentlicht
publishing-hide-message = Diese Meldung ausblenden

# Shared shell controls and Settings child pages in this increment.
action-reset = Zurücksetzen
action-export = Exportieren…
action-import = Importieren…

# { $name } is the freshly rendered section title, not a cached fragment.
section-reset-hint = Die Änderungen in { $name } rückgängig machen
settings-name-label = Name

# Appearance and theme settings. Theme names, paths, and file values are raw data.
theme-title = Design
theme-save-as = Speichern unter…
theme-save-as-hint = Das aktuelle Aussehen unter einem Namen speichern

# { $name } is the raw built-in or user theme name.
theme-reset-hint = Zurück zu „{ $name }“
theme-update = Aktualisieren

# { $name } is the raw built-in or user theme name.
theme-update-hint = Das aktuelle Aussehen in „{ $name }“ speichern
theme-rename = Umbenennen…
theme-delete-hint = Das aktuelle Aussehen bleibt
theme-export-hint = Das aktuelle Aussehen als Datei für einen anderen Computer speichern
theme-import-hint = Ein Design aus einer Datei hinzufügen und verwenden
theme-name-hint = Name
theme-save-anyway = Trotzdem speichern
theme-name-disabled-hint = Wählen Sie einen Namen, den kein anderes Design hat
theme-faint-warning = ⚠ Mancher Text ist zu blass, um ihn leicht zu lesen. Siehe die Liste unten.

# { $name } is the raw built-in or user theme name.
status-theme-saved = Design „{ $name }“ gespeichert

# { $name } is the raw new theme name.
status-theme-renamed = Design in „{ $name }“ umbenannt

# { $name } is the raw deleted theme name.
status-theme-deleted = Design „{ $name }“ gelöscht
error-themes-save = Die Designs konnten nicht gespeichert werden: { $technical-details }

# { $path } is the raw export destination.
status-theme-exported = Nach { $path } exportiert
error-theme-export = Das Design konnte nicht exportiert werden: { $technical-details }
error-theme-import = Das Design konnte nicht importiert werden: { $technical-details }

# { $name } is the raw imported theme name.
status-theme-imported = Design „{ $name }“ importiert
theme-file-filter = Designs
theme-accent-color = Akzentfarbe
theme-choose-color-hint = Eine beliebige Farbe wählen
theme-other-color = Andere
theme-around-photo = Um das Foto
theme-around-photo-hint = Nur Grau, weil ein Farbstich ändern würde, wie Sie die Farben sehen
theme-spacing = Abstände

# { $density } is a stable select key, not display text.
theme-density =
    { $density ->
        [comfortable] Großzügig
       *[compact] Kompakt
    }
theme-text-size = Textgröße

# { $size } is the raw base-10 percentage, without locale-specific grouping.
theme-text-size-value = { $size } %

# { $key } is the technical platform modifier token.
theme-text-size-shortcut = Oder drücken Sie { $key } mit +, − oder 0
theme-legibility = Lesbarkeit

# { $ratio } is pre-rounded by the app to preserve the legacy display exactly.
theme-contrast-ratio = { $ratio } zu 1
theme-contrast-good = Gut
theme-contrast-too-faint = ⚠ Zu blass
theme-contrast-minimum = Der Kontrast sollte mindestens 4,5 zu 1 betragen.

# { $accent } is a stable service descriptor key, not display text.
theme-accent-name =
    { $accent ->
        [orange] Orange
        [yellow] Gelb
        [green] Grün
        [teal] Petrol
        [blue] Blau
        [violet] Violett
       *[pink] Rosa
    }

# { $gray } is a stable app descriptor key, not display text.
theme-gray-name =
    { $gray ->
        [black] Schwarz
        [near-black] Fast schwarz
        [dark-gray] Dunkelgrau
        [middle-gray] Mittelgrau
        [light-gray] Hellgrau
       *[white] Weiß
    }

# { $contrast } is a stable service descriptor key, not display text.
theme-contrast-name =
    { $contrast ->
        [text-on-panels] Text auf Bereichen
        [secondary-text-on-panels] Nebentext auf Bereichen
        [accent-on-panels] Akzentfarbe auf Bereichen
       *[text-on-accent] Text auf der Akzentfarbe
    }

# Custom metadata fields and templates. Names, namespaces, and values are raw data.
custom-fields-description = Felder für Angaben, die sonst keinen Platz haben, etwa ein Kunde oder eine Auftragsnummer. Füllen Sie sie neben den Fotos in der Bibliothek aus. Sie sind auch in XMP-Begleitdateien und in Exporten mit allen Metadaten enthalten.
custom-fields-library-unavailable = Die Bibliothek ist nicht verfügbar.
custom-field-new-name-hint = Name eines neuen Feldes
custom-field-delete-hint = Dieses Feld löschen
custom-field-delete-disabled-hint = Fotos oder Vorlagen verwenden dieses Feld oder haben es einmal verwendet. Sie können es nur umbenennen.
custom-field-not-used = Nicht verwendet

# { $source } is the raw field namespace.
custom-field-not-used-from-source = Nicht verwendet, aus { $source }

# { $count } is numeric and { $source } is the raw field namespace.
custom-field-used-from-source =
    { $count ->
        [one] { $count } Foto
       *[other] { $count } Fotos
    }, aus { $source }

# { $id } is the raw stable custom-field identifier in a diagnostic.
error-custom-field-not-found = Eigenes Feld nicht im Katalog gefunden: { $id }

# { $id } is the raw stable custom-field identifier in a diagnostic.
error-custom-field-in-use = Das eigene Feld wird noch von Werten oder Vorlagen verwendet: { $id }

# { $id } is the raw stable custom-template identifier in a diagnostic.
error-custom-template-not-found = Vorlage für eigene Metadaten nicht im Katalog gefunden: { $id }

# { $name } is the raw conflicting custom-metadata name.
error-custom-metadata-name-exists = Der Name { $name } wird hier schon verwendet

# Raw inner diagnostic from the structured invalid-metadata variant.
error-custom-metadata-invalid = Ungültige eigene Metadaten: { $technical-details }

# Compatibility for an unstructured error; the complete value is raw details.
error-custom-metadata-raw = { $technical-details }
custom-templates-description = Texte, die oft gleich sind, etwa die für einen Kunden. Verwenden Sie eine Vorlage neben den Fotos in der Bibliothek oder beim Importieren. Sie ersetzt nie einen Wert.
custom-templates-add-field-first = Fügen Sie zuerst ein eigenes Feld hinzu.
custom-template-name-hint = Kunde X
custom-template-value-hint = Nicht ausgefüllt
custom-template-save = Vorlage speichern
custom-template-save-disabled-hint = Geben Sie einen Namen und einen Text für mindestens ein Feld ein
custom-template-edit = Bearbeiten…
custom-template-edit-hint = Diese Vorlage ändern. Fotos behalten ihre Werte
custom-template-delete-hint = Diese Vorlage löschen. Fotos behalten ihre Werte
custom-template-new = Neue Vorlage…

# Collaboration name editing. The persisted fallback attribution stays raw.
collaboration-name-description = Der Anzeigename, mit dem neue Kommentare unterzeichnet werden. Eine Änderung ändert vorhandene Kommentare nicht. Der Name gehört zu diesem Benutzer und Computer. Einstellungsprofile und exportierte Profildateien enthalten ihn nicht. Wenn Sie sich mit einem Lumenark Hub verbinden, sehen andere dort diesen Namen.
collaboration-name-title = Name für neue Kommentare
collaboration-save-name = Name speichern
collaboration-reset-os-name = Auf Systemnamen zurücksetzen
collaboration-reset-os-name-hint = Wieder den Namen des Benutzerkontos dieses Computers verwenden
status-collaboration-name-os = Der Name ist wieder der des Benutzerkontos
status-collaboration-name-saved = Der Name für die Zusammenarbeit ist gespeichert
collaboration-name-error-empty = Ungültiger Kommentar: Der Name darf nicht leer sein

# { $max } is the raw Unicode-scalar limit from the core validation rule.
collaboration-name-error-too-long = Ungültiger Kommentar: Der Name darf nicht länger als { $max } Zeichen sein
collaboration-name-error-control = Ungültiger Kommentar: Der Name enthält ein nicht unterstütztes Steuerzeichen

# Shortcut settings. Action/category/context arguments are stable select keys.
# { $action } is a stable ShortcutAction key, never a translated label.
shortcut-action-name =
    { $action ->
        [undo] Rückgängig
        [redo] Wiederholen
        [copy-adjustments] Anpassungen kopieren
        [paste-adjustments] Anpassungen einfügen
        [new-layer] Neue Ebene
        [group-layers] Ebenen gruppieren
        [ungroup-layers] Gruppierung aufheben
        [duplicate-layer] Ebene duplizieren
        [toggle-layer] Ebene ein- oder ausblenden
        [brush-size-down] Pinsel kleiner
        [brush-size-up] Pinsel größer
        [previous-photo] Vorheriges Foto
        [next-photo] Nächstes Foto
        [show-before] Vorher anzeigen
        [toggle-compare] Vorher und Nachher vergleichen
        [toggle-filmstrip] Filmstreifen
        [toggle-mask-overlay] Maske anzeigen
        [toggle-focus-points] Fokuspunkte
        [show-camera-jpeg] Kamera-JPEG
        [toggle-focus-mode] Fokusmodus
        [toggle-second-window] Zweites Fenster
        [tool-cursor] Zeiger
        [tool-crop] Zuschneiden
        [tool-brush] Pinsel
        [tool-dodge-burn] Abwedeln und Nachbelichten
        [tool-repair] Reparatur
        [tool-grey] Neutrales Grau wählen
        [show-grid] Raster
        [show-loupe] Lupe
        [compare-photos] Zwei Fotos vergleichen
        [select-all] Alle Fotos auswählen
        [open-photo] Foto öffnen
        [rating-0] Bewertung: keine Sterne
        [rating-1] Bewertung: 1 Stern
        [rating-2] Bewertung: 2 Sterne
        [rating-3] Bewertung: 3 Sterne
        [rating-4] Bewertung: 4 Sterne
        [rating-5] Bewertung: 5 Sterne
        [flag-pick] Markierung: Favorit
        [flag-reject] Markierung: abgelehnt
        [flag-none] Markierung: keine
        [label-red] Farbe: Rot
        [label-orange] Farbe: Orange
        [label-yellow] Farbe: Gelb
        [label-green] Farbe: Grün
        [label-blue] Farbe: Blau
        [label-purple] Farbe: Violett
        [label-magenta] Farbe: Magenta
        [capture] Ein Foto mit der Kamera aufnehmen
        [delete] Löschen (Ebene, Reparatur oder Foto)
        [cancel] Abbrechen oder schließen
        [import] Fotos importieren
        [export] Fotos exportieren
       *[settings] Einstellungen
    }

# { $category } is a stable ShortcutCategory key, never a translated label.
shortcut-category-name =
    { $category ->
        [general] Allgemein
        [library] Bibliothek
        [rating-flags-labels] Bewertung, Markierungen und Farben
        [edit] Bearbeiten
        [tools] Werkzeuge
        [layers] Ebenen
       *[view] Ansicht
    }

# { $context } is a stable shortcut-context key.
shortcut-context =
    { $context ->
        [library] in der Bibliothek
        [develop] unter „Entwickeln“
       *[everywhere] { "" }
    }
shortcut-search = Suchen
shortcut-reset-all = Alle zurücksetzen
shortcut-export-hint = Die Tastenkürzel als Datei für einen anderen Computer speichern
shortcut-same-key-hint = Dieselbe Taste kann in der Bibliothek und unter „Entwickeln“ Verschiedenes tun.
shortcut-nothing-found = Nichts gefunden
shortcut-press-key = Taste drücken…
shortcut-no-key = Keine Taste
shortcut-no-binding = Keine
shortcut-choose-key-hint = Klicken, um eine andere Taste zu wählen

# { $names } is rendered on demand from neutral actions by complete list messages.
shortcut-conflict-also-used = Auch verwendet für { $names }

# { $binding } is a technical key token; { $names } is a freshly rendered list.
shortcut-conflict-description = { $binding } wird schon für { $names } verwendet.

# { $names } is rendered on demand from neutral actions by complete list messages.
shortcut-conflict-take-hint = Dann gibt es keine Taste für { $names }

# { $action } is the freshly rendered action label.
shortcut-conflict-take = Für „{ $action }“ verwenden
shortcut-choose-another-key = Andere Taste wählen

# One quoted action name; { $name } is freshly rendered, not cached.
shortcut-list-one = „{ $name }“

# Two quoted action names; both values are freshly rendered, not cached.
shortcut-list-two = „{ $first }“ und „{ $second }“

# A complete recursive list message; { $rest } is rendered on demand, not cached.
shortcut-list-many = „{ $first }“ und { $rest }
shortcut-file-filter = Tastenkürzel

# { $path } is the raw export destination.
status-shortcuts-exported = Nach { $path } exportiert
error-shortcuts-export = Die Tastenkürzel konnten nicht exportiert werden: { $technical-details }
status-shortcuts-imported = Tastenkürzel importiert
error-shortcuts-import = Die Tastenkürzel konnten nicht importiert werden: { $technical-details }

# Screen colors on the Settings Color page. Color-space names (sRGB, Display
# P3, Adobe RGB), ICC file names, physical screen names, and screen IDs are
# raw technical values and never translated. { $kind } is a stable app-side key.
settings-screen-colors-automatic = Automatisch
settings-screen-colors-hint = Die Farben, die Ihr Bildschirm anzeigen kann
settings-screen-colors-profile-button = Profil…
settings-screen-colors-profile-hint = Das Profil eines kalibrierten Bildschirms verwenden (ICC-Datei)
settings-screen-colors-each-screen = Jeder Bildschirm hat eine eigene Einstellung. Für einen anderen verschieben Sie zuerst das Fenster von Lumenark dorthin.
settings-screen-colors-note =
    { $kind ->
        [from-display-p3] macOS wandelt die Farben für jeden Ihrer Bildschirme um, daher gibt es nichts zu wählen. Es erhält sie in Display P3, das mehr Farben als sRGB enthält.
        [from-srgb-macos] macOS wandelt die Farben für jeden Ihrer Bildschirme um, daher gibt es nichts zu wählen.
        [from-srgb] HDR oder die automatische Farbverwaltung ist für diesen Bildschirm eingeschaltet, daher wandelt Windows die Farben um. Ihre eigene Wahl gilt wieder, wenn beides ausgeschaltet ist.
        [own-choice] Das ist Ihre eigene Wahl, egal was im System eingestellt ist.
        [probably-from-srgb] Ihr Desktop wandelt die Farben für den Bildschirm um und erwartet sRGB. Wählen Sie nur etwas anderes, wenn Sie wissen, dass Ihrer das nicht tut.
        [no-profile] Für diesen Bildschirm ist im System kein Farbprofil eingestellt, daher wird sRGB verwendet.
        [unusable] Das im System eingestellte Farbprofil kann nicht verwendet werden, daher wird sRGB verwendet.
       *[system-profile] Das Farbprofil, das im System für diesen Bildschirm eingestellt ist, wird verwendet.
    }

# High dynamic range of a window. "HDR", "nits", "DisplayHDR 600", and version
# numbers are technical tokens. { $kind } is a stable app-side key; { $peak }
# is the raw base-10 brightness in nits; { $headroom } is pre-rounded by the
# app to preserve the legacy display exactly.
screens-hdr-button-name = HDR
screens-hdr-show-highlights = Lichter heller als Weiß anzeigen
screens-hdr-problem =
    { $kind ->
        [no-brighter] Dieser Bildschirm zeigt nichts heller als Weiß an.
        [off-windows] Dieser Bildschirm hat kein HDR, oder es ist in den Einstellungen von Windows unter „System > Bildschirm“ ausgeschaltet.
        [needs-wayland] Unter Linux wird dafür ein Desktop mit Wayland benötigt, zum Beispiel GNOME 48 oder KDE Plasma 6.3 und neuer.
        [desktop-unsupported] Ihr Desktop unterstützt das nicht. Benötigt wird GNOME 48 oder KDE Plasma 6.3 und neuer.
        [driver-too-old] HDR ist für diesen Bildschirm ausgeschaltet, oder der Treiber der Grafikkarte ist zu alt. Benötigt wird Mesa 25.1 und neuer oder ein aktueller von NVIDIA.
       *[off-system] HDR ist in den Bildschirmeinstellungen des Systems ausgeschaltet, oder der Bildschirm hat keines.
    }
screens-hdr-peak-label = Hellste Lichter des Bildschirms
screens-hdr-peak-unknown = Unbekannt
screens-hdr-peak-nits = { $peak } Nits
screens-hdr-peak-hint = Ihr Desktop gibt das nicht an. Es steht in den technischen Daten des Bildschirms, zum Beispiel 600 bei DisplayHDR 600.
screens-hdr-headroom-note = Lichter sind bis zu { $headroom }-mal so hell wie Weiß. Softproofs, Miniaturen und Dateien für gewöhnliche Bildschirme haben keine helleren Lichter.

# The color profile of a screen. { $technical-details } is the raw, untranslated
# diagnostic of the image or operating-system library.
error-screen-color-profile = Das Farbprofil des Bildschirms kann nicht verwendet werden: { $technical-details }

# The screen of the second window. Screen names, connectors, and pixel sizes
# are raw values; the app owns only their presentation. { $screen } is the raw
# label of a screen, { $name } and { $connector } its raw name and connector,
# and { $width }/{ $height } raw pixel counts without locale grouping.
screens-second-screen-desktop = Wo der Desktop es platziert
screens-second-screen-missing = { $screen }, nicht verbunden
screens-second-screen-label = { $name } ({ $connector })
screens-second-screen-size = { $screen }, { $width } × { $height }
screens-second-screen-hint = Das Fenster füllt diesen Bildschirm, wenn es sich öffnet
status-second-screen-disconnected = Der Bildschirm des zweiten Fensters wurde getrennt

# The second window. The button label reuses library-second-window and the
# empty canvas reuses develop-no-photo-open. The product name in the titles is
# not translated; { $filename } is the raw file name of the open photo, and
# { $technical-details } a raw, untranslated diagnostic. The dash in the titles
# is an en dash with a space on each side, as before.
screens-second-window-button-hint = Das Foto in einem Fenster für einen anderen Bildschirm anzeigen
screens-second-window-title-photo = { $filename } – Lumenark
screens-second-window-title-no-photo = Zweites Fenster – Lumenark
error-second-window-update = Das zweite Fenster konnte nicht aktualisiert werden: { $technical-details }
screens-second-window-full-screen-hint = Ohne Rahmen
screens-second-window-full-screen = Vollbild
screens-second-window-leave-full-screen = Vollbild beenden
# What the second window shows: the selected photo, or each new photo of a
# tethered session or a watched folder.
screens-second-window-source = Foto
screens-second-window-source-selection = Ausgewähltes Foto
screens-second-window-source-latest = Letzte Aufnahme
screens-second-window-source-hint = „Letzte Aufnahme“ zeigt jedes neue Foto einer Tethering-Sitzung oder eines überwachten Ordners, egal was das Hauptfenster zeigt
screens-second-window-waiting = Warten auf ein neues Foto
screens-second-window-not-shown = { $filename } kann nicht angezeigt werden

# Pen pressure and the Settings Pen page. { $use } is a stable PressureUse
# key; the services crate keeps only its neutral English name, and the app
# maps the key to this message at its boundary. Device and tablet names stay
# raw.
pen-pressure-use =
    { $use ->
        [nothing] Nichts
        [size] Größe
        [strength] Stärke
       *[both] Größe und Stärke
    }
pen-pressure-use-hint = Was sich ändert, wenn Sie den Stift stärker drücken. Fertige Striche bleiben unverändert.
pen-settings-brush-title = Pinsel
pen-settings-pressure-changes = Druck ändert
pen-settings-feel = Gefühl
pen-settings-feel-soft = Weich
pen-settings-feel-firm = Fest
pen-settings-feel-hint = Wie stark Sie drücken müssen. Doppelklicken für die Mitte.
pen-settings-smallest-size = Kleinste Größe
pen-settings-smallest-size-hint = Größe des Pinsels bei sehr leichtem Druck
pen-settings-smallest-size-disabled = Der Druck ändert die Größe nicht
pen-settings-smallest-strength = Kleinste Stärke
pen-settings-smallest-strength-hint = Stärke des Pinsels bei sehr leichtem Druck
pen-settings-smallest-strength-disabled = Der Druck ändert die Stärke nicht
pen-settings-smooth-strokes = Striche glätten
pen-settings-smooth-strokes-hint = Gleicht eine zitternde Hand aus. Die Linie folgt dem Stift später.
pen-settings-try-title = Stift ausprobieren
pen-settings-second-window-title = Zweites Fenster
pen-settings-touch-title = Berührung
pen-settings-fingers-move = Finger bewegen und zoomen das Foto
pen-settings-fingers-move-hint = Sonst malen sie. Der Handballen wird ignoriert, während ein Stift verwendet wird.
pen-settings-found-tablets-title = Gefundene Tablets
pen-settings-tablet-keys-title = Tasten und Rad des Tablets

# The tablets and the current pen state. { $platform } is a stable key:
# windows, macos, or other. Device names are raw. { $capabilities } is a
# stable key of the reported capability set, in the fixed order pressure,
# tilt, eraser. { $button } is a stable PenButton key. The held-button
# messages are complete, so Rust never joins translated fragments; there are
# at most three buttons.
pen-no-tablets-help =
    { $platform ->
        [windows] Keine Tablets gefunden. Stifte funktionieren unter Windows wie eine Maus. Für den Druck wird „Windows Ink“ im Tablet-Treiber benötigt.
        [macos] Keine Tablets gefunden. Unter macOS kann Lumenark Stifte noch nicht lesen. Sie funktionieren wie eine Maus.
       *[other] Keine Tablets gefunden. Unter Wayland muss der Desktop das Tablet-Protokoll unterstützen. Unter X11 funktionieren Stifte wie eine Maus. Zeigt der Desktop kein Tablet in seinen Einstellungen, meldet der Treiber den Stift vielleicht als Maus.
    }
pen-device-capabilities =
    { $capabilities ->
        [none] keine Funktionen gemeldet
        [pressure] Druck
        [tilt] Neigung
        [eraser] Radierer
        [pressure-tilt] Druck, Neigung
        [pressure-eraser] Druck, Radierer
        [tilt-eraser] Neigung, Radierer
       *[pressure-tilt-eraser] Druck, Neigung, Radierer
    }
pen-now-label = Stift jetzt:
pen-now-away = entfernt
pen-now-tip = Spitze
pen-now-eraser = Radierer
pen-button-name =
    { $button ->
        [tip] Spitze
        [lower] Untere Taste
       *[upper] Obere Taste
    }
pen-now-buttons-one = ({ $first })
pen-now-buttons-two = ({ $first }, { $second })
pen-now-buttons-three = ({ $first }, { $second }, { $third })

# The field to try the pen. { $percent } is pre-formatted in Rust to preserve
# the legacy display exactly, without locale grouping. { $platform } is a
# stable key: windows, macos, or other.
pen-trial-draw-here = Zeichnen Sie hier. Kein Foto ändert sich.
pen-trial-clear = Leeren
pen-trial-pressure = Druck { $percent } %
pen-trial-no-pressure = Kein Druck erkannt
pen-no-pressure-help =
    { $platform ->
        [windows] Das war eine Maus oder ein Stift ohne Druck. Schalten Sie für einen Stift „Windows Ink“ in den Einstellungen des Tablet-Treibers ein.
        [macos] Unter macOS kann Lumenark den Druck von Stiften noch nicht lesen.
       *[other] Das war eine Maus oder ein Stift ohne Druck. Lumenark liest den Druck unter Wayland, unter X11 noch nicht. Zeigt der Desktop kein Tablet in seinen Einstellungen, meldet der Treiber den Stift vielleicht als Maus.
    }

# The tablet toolbar of the second window. { $tools } is a stable TabletTools
# key. The repair, undo, redo, and full-screen hints reuse
# develop-tool-repair-help, library-undo, library-redo, and
# screens-second-window-full-screen (same concept and exact English).
pen-tablet-tools =
    { $tools ->
        [with-pen] Wenn dort ein Stift verwendet wird
        [always] Immer
       *[never] Nie
    }
pen-tablet-move-photo-hint = Das Foto bewegen
pen-tablet-brush-hint = Die Maske der Ebene malen
pen-tablet-erase-hint = Aus der Maske radieren
pen-tablet-slider-size = Größe
pen-tablet-slider-strength = Stärke
pen-tablet-mask-hint = Die Maske der ausgewählten Ebene rot färben

# The second-window settings on the Pen page. Screen names stay raw.
pen-second-window-purpose = Zeigt ein Foto auf einem Tablet mit Bildschirm oder auf jedem anderen. Der Desktop muss den Hauptbildschirm erweitern, nicht spiegeln.
pen-second-window-screen = Bildschirm
pen-second-window-tools = Werkzeuge
pen-second-window-tools-hint = Pinsel, Radierer und Reparatur im zweiten Fenster
pen-second-window-side-label = Seite der Werkzeuge
pen-second-window-side-left = Links
pen-second-window-side-right = Rechts
pen-second-window-open-with-app = Mit der App öffnen, wenn der Bildschirm verbunden ist
pen-second-window-open-with-app-disabled = Wählen Sie zuerst einen Bildschirm
pen-second-window-show-pen = Den Stift auch im Hauptfenster anzeigen
pen-second-window-main-follows = Das Hauptfenster zeigt denselben Teil des Fotos
pen-second-window-main-follows-hint = Zoomen und Bewegen im zweiten Fenster wirkt auch im Hauptfenster
pen-second-window-close = Zweites Fenster schließen
pen-second-window-open = Zweites Fenster öffnen

# The keys and dials of a tablet. Tablet names are raw and stay the
# serialization keys; only their display labels are app-owned. { $use } is a
# stable DialUse key. { $platform } is a stable key: linux or other. { $kind }
# is a stable DialKind key: dial, ring, or strip. { $number } is pre-formatted
# in Rust to preserve the legacy display exactly.
pen-dial-use =
    { $use ->
        [nothing] Nichts
        [brush-size] Pinselgröße
        [brush-strength] Pinselstärke
        [zoom] Zoom
        [photos] Nächstes und vorheriges Foto
       *[history] Wiederholen und Rückgängig
    }
pen-no-keys-help =
    { $platform ->
        [linux] Der Desktop meldet keine Tasten und kein Rad. Unter Wayland tut er das für Tablets, die er kennt, solange sie in seinen Einstellungen nichts anderes tun. Sendet ein Treiber Tastenkürzel dafür, wählen Sie diese im Treiber, und sehen oder ändern Sie sie hier:
       *[other] Auf diesem System sendet der Treiber des Tablets Tastenkürzel für dessen Tasten und Rad. Wählen Sie diese im Treiber, und sehen oder ändern Sie sie hier:
    }
pen-tablet-keys-shortcuts-button = Tastenkürzel…
pen-tablet-keys-hint = Drücken Sie eine Taste oder drehen Sie das Rad, um sie hier zu finden. Währenddessen tun sie nichts anderes.
pen-tablet-fallback-name = Tablet
pen-dial-kind-name =
    { $kind ->
        [dial] Rad
        [ring] Ring
       *[strip] Streifen
    }
pen-dial-kind-name-numbered =
    { $kind ->
        [dial] Rad { $number }
        [ring] Ring { $number }
       *[strip] Streifen { $number }
    }
pen-key-name = Taste { $number }
pen-key-action-nothing = Nichts

# AI capabilities and provider settings. Display keys are stable app-side
# values and are deliberately different from routing/serde keys. Product names,
# endpoints, model names, and provider origins remain raw values.
ai-capability-name =
    { $capability ->
        [denoise] Entrauschen
        [sharpen] Schärfen
        [super-resolution] Hochskalieren
        [subject-masking] Motivmaske
        [sky-masking] Himmelsmaske
        [background-masking] Hintergrundmaske
        [auto-tagging] Automatische Stichwörter
        [culling-assist] Auswahlhilfe
        [content-aware-remove] Inhaltsbasiertes Entfernen
        [natural-language-edit] Bearbeiten in Worten
       *[other] { $capability }
    }
ai-feature-suggest-keywords = Stichwörter vorschlagen
ai-provider-choice =
    { $provider ->
        [ollama-local] Mit Ollama
        [mistral-cloud] Mit Mistral AI ☁
        [claude-cloud] Mit Anthropic Claude ☁
        [openai-compatible] Mit einem anderen Server (OpenAI-kompatibel) ☁
       *[other] { $provider }
    }
ai-provider-off = Aus
ai-settings-empty-hint = Vorgeschlagene Stichwörter fügen Sie mit „Stichwörter vorschlagen“ in der Bibliothek hinzu.
ai-introduction-ollama = Ollama ist eine kostenlose App, die KI-Modelle auf Ihrem Computer ausführt. Installieren Sie sie von ollama.com und danach ein Modell, das Fotos sehen kann, etwa llava.
ai-introduction-mistral = Sie brauchen ein Konto bei Mistral AI, einer Firma in Frankreich, und einen API-Schlüssel von console.mistral.ai. Mistral AI kann für jedes Foto Gebühren berechnen.
ai-introduction-anthropic = Sie brauchen ein Konto bei Anthropic, einer Firma in den USA, und einen API-Schlüssel von platform.claude.com. Anthropic berechnet für jedes Foto Gebühren. Das Modell claude-haiku-5-5 kostet viel weniger als das Standardmodell.
ai-introduction-openai-compatible = OpenAI und viele andere Anbieter, auch Programme für den eigenen Computer wie LM Studio. Die meisten Anbieter brauchen einen API-Schlüssel und berechnen für jedes Foto Gebühren.
ai-settings-address = Adresse
ai-settings-model = Modell
ai-settings-endpoint-hint = Etwa https://api.openai.com/v1
ai-settings-model-hint = Ein Modell, das Fotos sehen kann
ai-permission-local = Fotos bleiben auf diesem Computer.
ai-permission-remote = ☁ Fotos werden an { $server } gesendet
ai-permission-explanation = Nur wenn Sie nach Stichwörtern fragen, oder ein Assistent, dem Sie es unten erlauben. Es sind verkleinerte Kopien ohne Standort und andere Metadaten. Der Anbieter entscheidet, wie lange er sie behält.
ai-permission-allow = Senden von Fotos dorthin erlauben
ai-permission-assistants = Auch Assistenten dürfen Fotos dorthin senden
ai-permission-assistants-hint = Für Assistenten, die Sie unter „Assistenten“ verbunden haben. Sie wählen die Fotos aus, und der Anbieter kann für jedes Gebühren berechnen
ai-api-key-label = API-Schlüssel
ai-api-key-temporary = ✔ Gespeichert, bis Sie Lumenark schließen
ai-api-key-keychain = ✔ Im Schlüsselbund dieses Computers
ai-api-key-remove = Schlüssel entfernen
ai-api-key-save = Schlüssel speichern
ai-check-connection = Verbindung prüfen
ai-check-no-photo-hint = Sendet kein Foto

# Complete health presentation. App-owned health prose is selected by stable
# keys; raw fallback diagnostics, model names, statuses, and installed-model
# lists remain named raw values. The healthy branch owns the check and space.
ai-check-health =
    { $works-kind ->
        [healthy] { "✔ " }
       *[unavailable] { "" }
    }{ $health-kind ->
        [ready] Bereit mit dem Modell { $model }
        [reachable-unknown] { $provider } ist erreichbar, gibt aber nicht an, ob { $model } vorhanden ist
        [model-missing] { $provider } hat das Modell { $model } nicht
        [model-cannot-see] Das Modell { $model } kann keine Fotos sehen
        [ollama-status] Ollama hat mit Status { $status } geantwortet
        [ollama-missing]
            Ollama hat das Modell { $model } nicht. Installieren Sie es mit: ollama pull { $model }{ "\u000A" }Installierte Modelle: { $installed-kind ->
                [none] keine
               *[present] { $installed }
            }
       *[raw] { $technical-details }
    }
ai-choose-provider-first = Wählen Sie zuerst in den Einstellungen, wie Stichwörter vorgeschlagen werden
ai-allow-photos-first = Erlauben Sie zuerst in den Einstellungen, Fotos an den Anbieter zu senden
ai-no-catalog-open = Kein Katalog geöffnet

# The problem is rendered from its own stable source on every rebuild.
ai-keywords-provider-error =
    Es können keine Stichwörter vorgeschlagen werden: { $problem-kind ->
        [none] { "" }
       *[present] { $problem }
    }
ai-key-remove-failed =
    Der API-Schlüssel konnte nicht aus dem Schlüsselbund gelöscht werden: { $kind ->
        [missing] Der API-Schlüssel ist nicht auf diesem Computer. Geben Sie ihn in den Einstellungen erneut ein
        [locked] Der Schlüsselbund dieses Computers ist gesperrt oder nicht verfügbar
        [not-working] Der Schlüsselbund dieses Computers funktioniert nicht
       *[raw] { $technical-details }
    }

# Stable app-owned configuration and keychain failures.
ai-config-enter-address = Geben Sie zuerst die Adresse ein
ai-config-invalid-address = Das ist keine Adresse
ai-config-invalid-endpoint = { $endpoint } ist keine Adresse
ai-config-enter-model = Geben Sie den Namen eines Modells ein, das Fotos sehen kann
ai-config-invalid-model = Das ist kein Name eines Modells
ai-config-enter-api-key = Geben Sie zuerst Ihren API-Schlüssel ein
ai-config-insecure-api-key-address = Die Adresse muss mit https:// beginnen, weil andere den API-Schlüssel sonst mitlesen könnten
ai-config-invalid-api-key-characters = Der API-Schlüssel enthält ungültige Zeichen
ai-config-provider-not-set-up = Der Anbieter { $provider } ist nicht eingerichtet
ai-keychain-missing = Der API-Schlüssel ist nicht auf diesem Computer. Geben Sie ihn in den Einstellungen erneut ein
ai-keychain-locked = Der Schlüsselbund dieses Computers ist gesperrt oder nicht verfügbar
ai-keychain-not-working = Der Schlüsselbund dieses Computers funktioniert nicht
ai-keychain-raw = { $technical-details }
ai-error-no-photo = Es gibt kein Foto

# Complete hosted/Ollama operation errors. App-owned wrappers are selected by
# stable operation keys. Provider/reqwest payloads stay raw technical details;
# optional-detail punctuation and all other wording belong to this message.
ai-operation-error =
    { $kind ->
        [timeout] { $server } hat nicht rechtzeitig geantwortet
        [unreachable] { $server } ist nicht erreichbar. Prüfen Sie die Adresse und die Internetverbindung
        [too-much-data] { $server } hat zu viele Daten gesendet
        [no-usable-answer] { $provider } hat keine brauchbare Antwort gesendet
        [declined] { $provider } hat dieses Foto abgelehnt
        [key-required] { $provider } braucht einen API-Schlüssel. Geben Sie ihn in den Einstellungen ein
        [key-rejected] { $provider } akzeptiert den API-Schlüssel nicht. Prüfen Sie ihn in den Einstellungen
        [no-credit]
            Ihr Konto bei { $provider } hat kein Guthaben{ $detail-kind ->
                [none] { "" }
               *[present] { ": " }{ $technical-details }
            }
        [not-allowed]
            { $provider } erlaubt das mit Ihrem API-Schlüssel nicht{ $detail-kind ->
                [none] { "" }
               *[present] { ": " }{ $technical-details }
            }
        [model-or-address-wrong]
            { $provider } hat das Modell { $model } nicht, oder die Adresse ist falsch{ $detail-kind ->
                [none] { "" }
               *[present] { ": " }{ $technical-details }
            }
        [too-many-requests]
            { $provider } hat zu viele Anfragen erhalten, oder Ihr Guthaben ist aufgebraucht{ $detail-kind ->
                [none] { "" }
               *[present] { ": " }{ $technical-details }
            }
        [moved] { $provider } ist umgezogen. Geben Sie die neue Adresse in den Einstellungen ein
        [server-problem]
            { $provider } hat gerade ein Problem ({ $status }){ $detail-kind ->
                [none] { "" }
               *[present] { ": " }{ $technical-details }
            }
        [rejected-photo]
            { $provider } hat das Foto abgelehnt ({ $status }){ $detail-kind ->
                [none] { "" }
               *[present] { ": " }{ $technical-details }
            }
        [ollama-health-unreachable] Ollama ist unter { $endpoint } nicht erreichbar. Installieren Sie es von ollama.com, und starten Sie es
        [ollama-health-invalid-response] Ungültige Antwort von Ollama: { $technical-details }
        [ollama-generate-unreachable] Ollama ist unter { $endpoint } nicht erreichbar: { $technical-details }. Läuft `ollama serve`?
        [ollama-model-missing] Ollama-Fehler { $status }: { $technical-details }
        [ollama-provider-status] Ollama-Fehler { $status }: { $technical-details }
        [ollama-invalid-json] Ungültiges JSON von Ollama: { $technical-details }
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
ai-error-unsupported-capability =
    Der Anbieter „{ $provider }“ unterstützt diese Funktion nicht: { $capability ->
        [denoise] Entrauschen
        [sharpen] Schärfen
        [super-resolution] Hochskalieren
        [subject-masking] Motivmaske
        [sky-masking] Himmelsmaske
        [background-masking] Hintergrundmaske
        [auto-tagging] Automatische Stichwörter
        [culling-assist] Auswahlhilfe
        [content-aware-remove] Inhaltsbasiertes Entfernen
        [natural-language-edit] Bearbeiten in Worten
       *[other] { $capability }
    }
ai-error-no-keywords = Die Antwort enthält keine Stichwörter
ai-error-cancelled = Vorgang abgebrochen
ai-error-no-provider =
    Für diese Funktion ist kein Anbieter gewählt: { $capability ->
        [denoise] Entrauschen
        [sharpen] Schärfen
        [super-resolution] Hochskalieren
        [subject-masking] Motivmaske
        [sky-masking] Himmelsmaske
        [background-masking] Hintergrundmaske
        [auto-tagging] Automatische Stichwörter
        [culling-assist] Auswahlhilfe
        [content-aware-remove] Inhaltsbasiertes Entfernen
        [natural-language-edit] Bearbeiten in Worten
       *[other] { $capability }
    }

# AI auto-tagging. The summary is one complete message: Rust supplies stable
# presence keys and numeric operands, never translated fragments or punctuation.
ai-keyword-wait = Warten Sie auf die anderen Fotos, oder stoppen Sie die Suche nach Stichwörtern
ai-keyword-start =
    Stichwörter für { $count ->
        [one] { $count } Foto
       *[other] { $count } Fotos
    } werden mit { $provider } gesucht…
ai-tag-summary =
    { $tagged-kind ->
        [zero] Es wurden keine Stichwörter hinzugefügt
       *[nonzero]
            Stichwörter zu { $tagged ->
                [one] { $tagged } Foto
               *[other] { $tagged } Fotos
            } hinzugefügt
    }{ $stopped-kind ->
        [stopped] { ", " }und gestoppt, bevor alle { $total } fertig waren
       *[running] { "" }
    }{ $problem-kind ->
        [none] { "" }
       *[present]
            { ". " }{ $failed ->
                [one] { $failed } Foto
               *[other] { $failed } Fotos
            } fehlgeschlagen: { $problem }
    }
ai-keyword-progress-hint = Stichwörter werden mit { $provider } gesucht
ai-keyword-progress-count = { $done } von { $total }
ai-keyword-cloud-provider = ☁ { $provider }
ai-keyword-cloud-hint = Fotos werden an { $server } gesendet

# AI model downloads: curated catalog, explicit consent, verified storage.
ai-models-heading = KI-Modelle
ai-models-explanation = Laden Sie geprüfte KI-Modelle für lokale Funktionen herunter. Jedes Modell wird vor dem Angebot auf Lizenz und Sicherheit geprüft.
ai-model-downloaded = ✓ Heruntergeladen
ai-model-capability = Für:
ai-model-size = Größe:
ai-model-license = Lizenz:
ai-model-disabled = Noch nicht verfügbar
ai-model-download = Herunterladen…
ai-model-consent-title = KI-Modell herunterladen
ai-model-consent-source = Quelle:
ai-model-consent-redirects = Diese Adresse kann zu einer anderen weiterleiten, aber nur zu einer verschlüsselten.
ai-model-consent-license = Lizenz:
ai-model-consent-size = Downloadgröße:
ai-model-consent-verified = per Hash verifiziert
ai-model-consent-destination = Speichern in Ordner:
ai-model-consent-needs-folder = Geben Sie den vollständigen Pfad eines Ordners ein
ai-model-consent-privacy = Nur die Modelldatei wird heruntergeladen. Keine Fotos oder Katalogdaten verlassen diesen Computer.
ai-model-consent-confirm = Herunterladen
ai-model-consent-cancel = Abbrechen
ai-model-state-validating = Wird validiert…
ai-model-state-downloading = Wird heruntergeladen…
ai-model-state-verifying = Hash wird verifiziert…
ai-model-state-checking-health = Modell wird geprüft…
ai-model-state-finalizing = Wird abgeschlossen…
ai-model-state-complete = Download abgeschlossen
ai-model-state-failed = Download fehlgeschlagen
ai-model-state-cancelled = Download abgebrochen
ai-model-download-failed = Download fehlgeschlagen: { $technical-details }
ai-model-cancel-download = Abbrechen

# The assistant audit-log window. Known tool and outcome keys are app-owned;
# unknown tool names and detail payloads stay raw MCP/audit contract data.
assistant-log-window-title = Änderungen durch Assistenten
assistant-log-description = Was Assistenten in dieser Bibliothek getan haben, das Neueste zuerst. Bearbeitungen eines Fotos lassen sich unter „Entwickeln“ rückgängig machen.
assistant-log-read-error = Die Änderungen konnten nicht gelesen werden: { $technical-details }
assistant-log-empty = Assistenten haben noch nichts geändert
assistant-log-only-last = Nur die letzten { $count } werden angezeigt.
assistant-log-title =
    { $tool ->
        [rating] Bewertung
        [color-label] Farbe
        [flag] Markierung
        [keywords] Stichwörter
        [new-folder] Neuer Ordner
        [custom-fields] Eigene Felder
        [preset] Vorgabe
        [new-layer] Neue Ebene
        [layer] Ebene
        [import-started] Import gestartet
        [import-stopped] Import gestoppt
        [import-ended] Import beendet
        [asked-for-keywords] Nach Stichwörtern gefragt
        [ai-keywords] KI-Stichwörter
        [ai-denoise] KI-Entrauschen
        [server-settings] Einstellungen des Servers
       *[other] { $tool }
    }
assistant-log-title-value =
    { $tool ->
        [rating] Bewertung: { $value }
        [color-label] Farbe: { $value }
        [flag] Markierung: { $value }
        [keywords] Stichwörter: { $value }
        [new-folder] Neuer Ordner: { $value }
        [preset] Vorgabe: { $value }
        [new-layer] Neue Ebene: { $value }
        [layer] Ebene: { $value }
        [import-started] Import gestartet: { $value }
        [import-ended] Import beendet: { $value }
        [asked-for-keywords] Nach Stichwörtern gefragt: { $value }
        [ai-keywords] KI-Stichwörter: { $value }
        [ai-denoise] KI-Entrauschen: { $value }
       *[other] { $tool }: { $value }
    }
# { $times } is how many times larger the width and height are now.
assistant-log-enlargement = KI-Vergrößerung: { $times }
assistant-log-outcome =
    { $outcome ->
        [started] Noch nicht abgeschlossen
        [partial] Nur ein Teil davon hat funktioniert
        [error] Fehlgeschlagen
        [rejected] Abgelehnt, nichts geändert
        [unknown] Unterbrochen, vielleicht wurde etwas geändert
       *[other] { $outcome }
    }
assistant-log-photos-more =
    { $count ->
        [one] { $count } Foto
       *[other] { $count } Fotos
    } oder mehr
assistant-log-show = Anzeigen
assistant-log-show-hint = Diese Fotos in der Bibliothek auswählen
assistant-log-disabled-import = Beenden Sie zuerst den Import oder den Vergleich
assistant-log-disabled-missing = Die Bibliothek hat diese Fotos nicht mehr
assistant-log-no-photos = Keine Fotos
assistant-log-details = { $tool }{ "\u000A" }{ $detail }

# Lumenark Hub settings, connection, setup, and recovery. Raw server addresses,
# versions, computer names, dates, codes, and unstructured diagnostics stay raw
# named values. Stable select keys are app-side values, never English text.
hub-settings-title = Lumenark Hub
hub-settings-description = Ein Server, den Sie oder jemand, den Sie kennen, betreibt, für Galerien und geteilte Projekte. Lumenark funktioniert auch ohne ihn vollständig.
hub-settings-toggle = Einen Lumenark Hub verwenden
hub-status-waiting = Warten auf den Hub…
hub-field-server = Server
hub-field-port = Port
hub-address-https-hint = Lumenark verbindet sich mit HTTPS. Lassen Sie den Port leer, wenn Sie ihn nicht kennen.
hub-button-connect = Verbinden
hub-setup-found = ✔ Hub { $version } gefunden. Wie möchten Sie diesen Computer verbinden?
hub-setup-kind-first = Der Hub ist neu
hub-setup-kind-add = Ich habe einen weiteren Computer
hub-setup-kind-join = Ich wurde eingeladen
hub-setup-kind-recover = Ich habe meine Computer verloren
hub-setup-desc-first = Das wird der erste Computer des Hubs. Sie erhalten einen Wiederherstellungscode, den Sie sicher aufbewahren müssen.
hub-setup-desc-add = Öffnen Sie diese Seite auf einem bereits verbundenen Computer, wählen Sie „Computer hinzufügen“, und geben Sie den Code hier ein. Dieser Computer erhält dann alle Ihre Rechte.
hub-setup-desc-join = Geben Sie den Code ein, den Sie für ein Projekt erhalten haben. Codes gelten einmal und 15 Minuten lang.
hub-setup-desc-recover = Geben Sie Ihren Wiederherstellungscode ein. Alle Ihre anderen Computer verlieren den Zugriff. Der Code gilt nur einmal, und Sie erhalten einen neuen.
hub-field-recovery-code = Wiederherstellungscode
hub-field-code = Code
hub-field-computer-name = Name dieses Computers
hub-field-your-name = Ihr Name
hub-field-your-name-hint = Andere sehen ihn
hub-button-set-up = Hub einrichten
hub-button-connect-computer = Diesen Computer verbinden
hub-button-join-project = Projekt beitreten
hub-button-recover = Zugriff wiederherstellen
hub-connected-server = Server: { $server }
hub-button-change-server = Ändern…
hub-status-connected = ✔ Verbunden, Version { $version }
hub-guest-description = Dieser Hub gehört jemand anderem. Sie können an dessen Projekten teilnehmen, aber keine eigenen teilen und keine Galerien veröffentlichen.
hub-computers-guest = Ihre Computer mit Zugriff:
hub-computers-owner = Computer mit Zugriff:
hub-computer-since = seit { $date }
hub-computer-this = Dieser Computer
hub-warning-lost-code = Sie haben keinen gültigen Wiederherstellungscode, weil die Antwort des Hubs damit verloren ging. Erstellen Sie einen neuen, damit Sie Ihren Zugriff nicht verlieren.
hub-button-add-computer = Computer hinzufügen
hub-button-add-computer-hint = Für eine andere Person teilen Sie ein Projekt und laden sie dort ein
hub-button-new-recovery-code = Neuer Wiederherstellungscode…
hub-button-new-recovery-code-hint = Wenn Sie Ihren nicht finden oder jemand anderes ihn gesehen hat
hub-button-disconnect = Diesen Computer trennen
hub-button-disconnect-local = Trennen, ohne es dem Hub mitzuteilen
hub-button-disconnect-local-hint = Löscht den Schlüssel von diesem Computer. Der Hub führt den Computer weiter auf, bis Sie ihn auf einem anderen entfernen
hub-pairing-code-label = Geben Sie diesen Code auf dem anderen Computer ein:
hub-pairing-code-expiry = Er gilt einmal und noch { $minutes } Minuten.
hub-pairing-code-warning = Nur für Ihre eigenen Computer: Wer diesen Code hat, erhält alle Ihre Rechte.
hub-question-remove-title = „{ $name }“ entfernen?
hub-question-remove-text = Er verliert sofort den Zugriff auf den Hub. Seine Fotos und Bearbeitungen bleiben darauf.
hub-question-disconnect-title = Diesen Computer trennen?

# The only-kind select owns the conditional sentence and its leading space.
hub-question-disconnect-text =
    Dieser Computer verliert den Zugriff auf den Hub. Ihre Fotos und Bearbeitungen bleiben hier.{ $only-kind ->
        [only] { " " }Er ist der einzige Computer mit Zugriff. Sie kommen also nur mit dem Wiederherstellungscode zurück.
       *[other] { "" }
    }
hub-question-change-server-title = Den Server ändern?
hub-question-change-server-text = Ein anderer Server muss eigens eingerichtet werden, und geteilte Projekte werden nicht mehr synchronisiert. Dieser Computer behält den Zugriff auf den aktuellen. Wenn Sie das nicht möchten, trennen Sie ihn zuerst.
hub-question-new-recovery-code-title = Einen neuen Wiederherstellungscode erstellen?
hub-question-new-recovery-code-text = Der bisherige gilt sofort nicht mehr. Alle Computer behalten den Zugriff.
hub-button-disconnect-confirm = Trennen
hub-button-create-confirm = Erstellen
# Das Zertifikat, das ein Hub angeboten hat und dem dieser Computer nicht vertraut (ADR-070).
hub-certificate-title = Der Hub hat ein Zertifikat angeboten, dem dieser Computer nicht vertraut
hub-certificate-description = { $server } hat das unten stehende Zertifikat angeboten. Es wurde noch nichts gesendet. Prüfen Sie, ob es das Zertifikat Ihres Hubs ist, zum Beispiel indem Sie den Fingerabdruck mit dem auf dem Hub angezeigten oder mit dem der Person vergleichen, die ihn betreibt.
hub-certificate-subject = Ausgestellt für
hub-certificate-issuer = Ausgestellt von
hub-certificate-validity = Gültigkeit
hub-certificate-valid = Gültig von { $from } bis { $until }
hub-certificate-fingerprint = Fingerabdruck (SHA-256):
hub-certificate-changed = Dieses Zertifikat unterscheidet sich von dem, dem Sie zuvor für diesen Server vertraut haben.
hub-certificate-warning = Wenn Sie ihm vertrauen, speichert Lumenark den Fingerabdruck für diesen Server und akzeptiert dieses Zertifikat auch nach einem Neustart, bis es sich ändert. Wer das Zertifikat austauscht, könnte sonst mitlesen, was gesendet wird.
hub-button-trust-certificate = Zertifikat vertrauen
hub-recovery-code-title = Wiederherstellungscode aufbewahren
hub-recovery-code-description = Wenn Sie einmal alle Ihre Computer verlieren, ist dieser Code der einzige Weg zurück zu Ihrem Hub. Frühere gelten nicht mehr. Er wird nicht noch einmal angezeigt, und Lumenark speichert ihn nicht.
hub-recovery-code-saved-toggle = Ich habe den Code sicher aufbewahrt
hub-button-done = Fertig
hub-status-disconnected = Dieser Computer ist vom Hub getrennt
hub-status-disconnected-removal = Getrennt. Entfernen Sie diesen Computer auch auf einem anderen aus der Liste
hub-status-connected-success = Dieser Computer ist mit dem Hub verbunden

# Problem wrappers. The inner problem is rendered fresh from its own stable
# source on every display, never cached as a prelocalized fragment.
hub-problem-uncertain-setup = { $problem }. Vielleicht hat es trotzdem funktioniert. Versuchen Sie es erneut
hub-problem-name-not-saved = Der Hub hat Ihren Namen nicht erhalten. Speichern Sie ihn erneut. { $problem }
hub-problem-key-refused-access-lost = Der Hub akzeptiert den Schlüssel dieses Computers nicht mehr. Verbinden Sie ihn erneut. Ihre Fotos und Bearbeitungen sind noch hier

# Structured HubError variants mapped at the app boundary. String payloads are
# classified by their production origin, never by matching English display
# text. Raw payloads stay technical details.
# kind is a stable AddressProblem key; server and host are raw values.
hub-error-address =
    { $kind ->
        [empty] Geben Sie die Adresse des Servers ein
        [invalid] „{ $server }“ ist keine Adresse eines Servers
        [has-credentials] Die Adresse darf weder Benutzernamen noch Passwort enthalten
        [has-extra] Geben Sie nur den Server ein, etwa { $host }, ohne das, was danach kommt
        [needs-https] Lumenark verbindet sich nur mit HTTPS, weil andere im Netzwerk den Schlüssel sonst mitlesen könnten. Der Hub braucht ein Zertifikat
        [invalid-port] Der Port muss zwischen 1 und 65535 liegen
       *[other] { $kind }
    }

# kind is a stable ConnectionProblem key; server is the raw origin.
hub-error-connection =
    { $kind ->
        [disconnected] { $server } hat die Verbindung beendet
        [certificate] Dieser Computer vertraut dem Zertifikat von { $server } nicht. Installieren Sie das Zertifikat im Betriebssystem, oder prüfen Sie die Adresse
        [timeout] { $server } hat nicht rechtzeitig geantwortet
        [unreachable] { $server } ist nicht erreichbar. Prüfen Sie die Adresse und die Verbindung
       *[raw] { $technical-details }
    }
hub-error-not-a-hub = Unter { $server } gibt es keinen Lumenark Hub. Prüfen Sie die Adresse und den Port
hub-error-hub-is-newer = Dieser Hub ist zu neu für diese Version von Lumenark. Aktualisieren Sie Lumenark (Hub { $version })
hub-error-hub-is-older = Dieser Hub ist zu alt für diese Version von Lumenark. Aktualisieren Sie den Hub (Hub { $version })
hub-error-key-refused = Der Hub akzeptiert den Schlüssel dieses Computers nicht mehr. Verbinden Sie ihn erneut
hub-error-already-set-up = Dieser Hub ist schon eingerichtet. Fügen Sie diesen Computer mit einem Code von einem verbundenen hinzu
hub-error-invalid-code = Der Code ist falsch, wurde schon verwendet oder ist abgelaufen. Bitten Sie um einen neuen
hub-error-not-allowed = Sie haben dafür keine Berechtigung. Fragen Sie den Eigentümer des Hubs
hub-error-needs-https = Der Hub akzeptiert keine Verbindungen ohne HTTPS
hub-error-busy = Der Hub hat zu viele Anfragen erhalten. Versuchen Sie es in { $seconds } Sekunden erneut
hub-error-not-found = Der Hub hat das nicht mehr
hub-error-access-ended = Sie haben keinen Zugriff mehr auf dieses Projekt
hub-error-not-ready = Die Datei ist noch nicht im Hub
hub-error-too-large = Der Hub nimmt keine Dateien dieser Größe an
hub-error-refused = Der Hub konnte das nicht tun: { $technical-details }
hub-error-hub = Der Hub hat ein Problem: { $technical-details }
hub-error-local = { $technical-details }

# App-owned Plugin window and effect chrome. Plugin manifest and parameter
# values are raw named arguments, never text for the catalog to translate.
plugin-settings-hint = Plugins fügen Effekte hinzu, die Sie als Ebenen verwenden. Sie können weder Ihre Dateien lesen noch das Netzwerk verwenden.
plugin-install = Installieren…
plugin-install-hint = Eine .wasm-Datei wählen
plugin-none-installed = Es sind keine Plugins installiert.

# name is the raw file name; technical-details is the raw file diagnostic.
plugin-file-problem = { $name }: { $technical-details }

# name is the raw manifest name supplied by the plugin.
plugin-status-installed = Plugin „{ $name }“ installiert
plugin-status-updated = Plugin „{ $name }“ aktualisiert
plugin-effect-menu = Effekt
plugin-effect-menu-empty = Effekte kommen aus Plugins

# technical-details is the raw effect diagnostic, not a translated fragment.
plugin-effect-warning = Dieser Effekt funktioniert nicht: { $technical-details }. Das Foto wird ohne ihn angezeigt. Um das Foto zu exportieren, blenden Sie diese Ebene aus.

# name and id are the raw saved effect name and plugin ID.
plugin-effect-missing = { $name } ({ $id })
plugin-error-change-effect = Der Effekt konnte nicht geändert werden: { $technical-details }
plugin-enabled-hint = Ob das Plugin verwendet werden kann
plugin-remove-confirmation = Fotos mit diesem Effekt werden dann ohne ihn angezeigt. Sie können nur exportiert werden, wenn die Ebene ausgeblendet ist.
plugin-remove-confirm = Plugin entfernen

# kind is a stable presence key. Each branch is a complete list; Rust never
# joins translated fragments. author, license, and id remain raw plugin values.
plugin-details =
    { $kind ->
        [author-license-id] { $author } · { $license } · { $id }
        [author-license] { $author } · { $license }
        [author-id] { $author } · { $id }
        [author] { $author }
        [license-id] { $license } · { $id }
        [license] { $license }
        [id] { $id }
       *[none] { $id }
    }
plugin-file-filter = Plugins

# The raw parameter name passes through unchanged; the slider owns the hint.
plugin-parameter-name = { $name }

# Unstructured app, OS, and task diagnostics remain verbatim technical details.
plugin-error-raw = { $technical-details }

# Structured PluginError kinds. The English text includes the legacy
# ServiceError::Plugin wrapper; payloads remain raw technical details.
plugin-error-not-a-plugin = Das Plugin kann nicht verwendet werden: Es ist kein Plugin für Lumenark
plugin-error-manifest = Das Plugin kann nicht verwendet werden: Seine Beschreibung ist falsch: { $technical-details }
plugin-error-too-new = Das Plugin kann nicht verwendet werden: Es braucht eine neuere Version von Lumenark
plugin-error-too-large = Das Plugin kann nicht verwendet werden: Die Plugin-Datei ist zu groß
plugin-error-access = Das Plugin kann nicht verwendet werden: Es möchte auf etwas zugreifen, das Lumenark nicht erlaubt: { $technical-details }
plugin-error-incomplete = Das Plugin kann nicht verwendet werden: Es ist unvollständig: { $technical-details }
plugin-error-damaged = Das Plugin kann nicht verwendet werden: Es ist beschädigt: { $technical-details }
plugin-error-too-slow = Das Plugin kann nicht verwendet werden: Es hat zu lange gebraucht
plugin-error-stopped = Das Plugin kann nicht verwendet werden: Es wurde mit einem Fehler beendet: { $technical-details }
