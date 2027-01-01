# lumenark: tag = it
# lumenark: autonym = Italiano
# lumenark: script = Latn
# lumenark: direction = ltr
# lumenark: origin = ai-assisted
# lumenark: review = unreviewed
# lumenark: technical = validated

# The main window title. The product name is not translated.
main-window-title = Lumenark

# The main window title of a development build, which uses its own catalog and
# settings. The suffix tells development builds apart.
main-window-title-development = Lumenark (sviluppo)

# The title of the app-owned startup error dialog. Native buttons and window
# chrome follow the operating system, not this catalog.
startup-error-title = Lumenark

# The message wrapper of the app-owned startup error dialog.
# { $technical-details } is the raw, untranslated diagnostic of the operating
# system or a library. It is identified as technical details and is never
# claimed as translated.
startup-error-description = Lumenark deve chiudersi: { $technical-details }

# Application shell and status foundation. Product names, credit names,
# license identifiers, URLs, paths, and raw diagnostics are not translated.
status-ready = Pronto
# { $technical-details } is why the graphics card cannot be used.
status-uses-cpu = È in uso il renderer CPU più lento ({ $technical-details })
status-without-effect = L'effetto «{ $name }» non può essere usato: { $technical-details }
error-folder-open = Impossibile aprire la cartella: { $technical-details }
status-with-technical-details = { $status } — { $technical-details }
app-version = Versione { $version }
settings-label = Impostazioni
shortcut-hint = { $action } ({ $shortcut })
menu-settings = Impostazioni…
menu-plugins = Plugin…
menu-galleries = Gallerie…
menu-shared-projects = Progetti condivisi…
menu-import-history = Cronologia importazioni…
menu-assistant-changes = Modifiche degli assistenti…
menu-catalog-backup = Backup del catalogo…
menu-about = Info…
menu-exit = Esci
menu-tooltip = Menu
module-library = Libreria
module-develop = Sviluppo
module-export = Esporta
module-print = Stampa
module-export-hint-library = Seleziona prima le foto da esportare
module-export-hint-photo = Apri prima una foto
about-title = Informazioni su Lumenark
about-credits = Crediti
about-license = Licenza:
about-home-page = Pagina iniziale
device-lost-saved = La scheda grafica ha smesso di rispondere e Lumenark deve chiudersi. Le modifiche sono salvate. Riavvia Lumenark.
device-lost-unsaved = La scheda grafica ha smesso di rispondere e Lumenark deve chiudersi. Non è stato possibile salvare le ultime modifiche. Riavvia Lumenark.
exit-save-error = Non è stato possibile salvare le ultime modifiche: { $technical-details }
status-photo-count = { $count ->
    [one] { $count } foto
   *[other] { $count } foto
}
status-video-opened = Il video è aperto nel lettore predefinito
error-video-play = Impossibile riprodurre il video: { $technical-details }
error-thumbnail-create = Impossibile creare la miniatura: { $technical-details }
error-catalog-read = Impossibile leggere il catalogo: { $technical-details }
status-other-edits = { $author } ha modificato anche questa foto. Quelle modifiche sono nella cronologia
status-other-edits-assistant = Anche un assistente ha modificato questa foto. Quelle modifiche sono nella cronologia
status-edits-saved-again = Le modifiche sono di nuovo salvate
error-edits-save-retry = Impossibile salvare le modifiche, nuovo tentativo: { $technical-details }
status-shared-photo-read-only = Non puoi modificare questa foto di un progetto condiviso. Crea una copia virtuale per modificarla
error-edits-read = Impossibile leggere le modifiche: { $technical-details }
error-soft-proof = La prova colore è disattivata: { $technical-details }

# A damaged library. Paths and raw diagnostics are values.
recovery-checking = Controllo della libreria…
recovery-repairing = Riparazione della libreria. Potrebbe volerci qualche minuto…
recovery-replacing = Apertura della libreria…
# { $kind } is a stable structured-kind key from BackupErrorInfo. The raw
# branch is an unstructured diagnostic and remains verbatim technical details.
# Every branch keeps the legacy "Details: " wrapper byte-identical.
recovery-reason = { $kind ->
    [restore-from-itself] Details: Questo file è il catalogo stesso. Scegli un backup
    [backup-missing] Details: Il backup è scomparso: { $path }
    [damaged-copy] Details: La copia è diversa dal file originale
    [catalog-unsupported-version] Details: La versione dello schema del catalogo { $found } è più recente della versione supportata { $supported }
    [catalog-not-found] Details: Catalogo non trovato nel percorso: { $path }
    [catalog-in-use] Details: Il catalogo è in uso
    [catalog-damaged] Details: Il catalogo è danneggiato: { $technical-details }
   *[raw] Details: { $technical-details }
}
recovery-damaged-title = La libreria è danneggiata
recovery-damaged-text = Una parte del file con la libreria e le modifiche non può essere letta. Le foto non vengono intaccate. Lumenark può provare a ripararlo e conserva il file danneggiato.
recovery-damaged-open = Puoi continuare senza ripararlo, ma potrebbero mancare foto, il danno potrebbe peggiorare e ciò che modi ora potrebbe andare perso.
recovery-wait = Per ripararlo, attendi che importazioni, esportazioni e altre attività siano terminate.
recovery-repair = Prova a riparare
recovery-show-backups = Mostra backup…
recovery-not-now = Non ora
recovery-close = Chiudi Lumenark
recovery-try-again = Riprova
recovery-incomplete-title = La libreria può essere riparata solo in parte
recovery-saved-photos = { $count ->
    [one] { $count } foto può essere salvata.
   *[other] { $count } foto possono essere salvate.
}
recovery-lost-photos = { $count ->
    [one] Almeno { $count } foto è andata persa dalla libreria. Il suo file non viene intaccato e puoi importarlo di nuovo.
   *[other] Almeno { $count } foto sono andate perse dalla libreria. I loro file non vengono intaccati e puoi importarli di nuovo.
}
recovery-lost-edits = { $count ->
    [one] { $count } foto torna alle modifiche precedenti o non ne ha.
   *[other] { $count } foto tornano alle modifiche precedenti o non ne hanno.
}
recovery-lost-others = { $count ->
    [one] Almeno { $count } altra voce è andata persa, come un passaggio della cronologia, una cartella o una parola chiave.
   *[other] Almeno { $count } altre voci sono andate perse, come passaggi della cronologia, cartelle o parole chiave.
}
recovery-left-projects = I progetti condivisi sono scollegati, in modo che nulla venga rimosso per gli altri. Puoi unirti di nuovo.
recovery-lost-files = File delle foto perse
recovery-copy-files = Copia elenco
recovery-backup = L'ultimo backup valido è del { $time }, con { $count ->
    [one] { $count } foto.
   *[other] { $count } foto.
}
recovery-no-backup = Non ci sono backup validi nella cartella dei backup.
recovery-kept = Il file danneggiato viene conservato, qualsiasi cosa tu scelga.
recovery-use-repaired = Usa la libreria riparata
recovery-restore = Ripristina questo backup
recovery-failed-title = Impossibile riparare la libreria
recovery-empty = Inizia con una libreria vuota…
recovery-empty-title = Iniziare con una libreria vuota?
recovery-empty-text = Le foto restano dove sono e puoi importarle di nuovo. La nuova libreria non ha le tue modifiche, valutazioni, cartelle e parole chiave. Il file danneggiato viene conservato.
recovery-empty-accept = Inizia vuota
recovery-status-repaired = La libreria è riparata e non è stata rilevata alcuna perdita. Contiene { $count ->
    [one] { $count } foto.
   *[other] { $count } foto.
} Il file danneggiato è conservato come { $path }
recovery-status-replaced = La libreria è pronta. Il file danneggiato è conservato come { $path }

# Settings window, language selector, and literals owned by settings/window.rs.
# Text inside child settings pages is migrated with those pages.
settings-window-title = Impostazioni
settings-page-general = Generali
settings-page-appearance = Aspetto
settings-page-import = Importazione
settings-page-metadata = Metadati
settings-page-collaboration = Collaborazione
settings-page-color = Schermo e stampa
settings-page-pen = Penna e tablet
settings-page-export = Esportazione
settings-page-codecs = Codec

# Codec settings. Provider/library names and versions stay raw at call sites.
# Availability and operation use stable domain keys.
codec-availability = { $status ->
    [built-in] Integrato
    [installed] Installato
    [fallback] Fallback di compatibilità
    [not-offered] Non offerto
   *[missing] Mancante
}
codec-operation = { $operation ->
    [opening] Apertura
   *[exporting] Esportazione
}
codec-provider-built-in = Integrato
codec-provider-original-file-copy = Copia del file originale
# { $provider } is a raw technical library name, never translated.
codec-provider-bundled = { $provider } incluso
# This registry hint was historically the same bytes on every OS. Do not
# substitute the Library's intentionally OS-specific HEIC guidance.
codec-missing-heic-registry = Le foto HEIC richiedono libheif con un decoder per HEVC. Su Fedora, installa libheif-freeworld da RPM Fusion; su Ubuntu e Debian, libheif1 e libheif-plugin-libde265. Poi riavvia l'app
# Known non-missing capability details. Missing guidance reuses the shared
# LibraryMissingCodec messages and their stable MissingCodecKind mapping.
codec-detail = { $detail ->
    [always-available] Sempre disponibile
    [installed] Installato
    [jxl-installed] Installato. Animazioni, CMYK e colori spot non sono supportati
    [avif-installed] Installato. L'esportazione HDR a 10 bit usa l'encoder incluso
    [avif-fallback] Fallback di compatibilità: non è stato trovato un encoder AV1 di sistema. L'esportazione HDR a 10 bit usa sempre l'encoder incluso
    [dng-copy] L'esportazione DNG copia il file originale
    [not-offered] Questa operazione non è offerta
    [jxl-export-not-offered] L'esportazione JPEG XL non è offerta
    [heic-export-not-offered] L'esportazione HEIC non è offerta
    [raw-export-not-offered] L'esportazione RAW non è offerta; esporta in JPEG, PNG, TIFF, WebP o AVIF
    [video-opening-not-offered] I video sono conservati accanto alle foto; li riproducono altri programmi
   *[video-export-not-offered] L'esportazione video non è offerta
}
codec-format-video = Video
# The legacy English description contains literal backslash-n sequences, not
# newline characters. The Fluent string literals preserve those exact bytes.
codec-settings-description = Le foto JPEG, PNG, TIFF e RAW sono integrate. HEIC, AVIF, WebP e JPEG XL usano le librerie di codec installate su questo computer, quindi ciò che si apre dipende da ciò che è installato. Apple ProRAW ha un proprio decoder JPEG XL dentro Lumenark e non richiede libjxl. Dopo aver installato un codec, premi Nuova scansione.
codec-settings-rescan = Nuova scansione
codec-settings-rescan-hint = Ricarica le librerie di codec, ad esempio dopo averne installata una
codec-settings-rescan-status = Le librerie di codec sono state analizzate di nuovo
codec-settings-format-header = Formato
codec-settings-operation-header = Operazione
codec-settings-status-header = Stato
codec-settings-provider-header = Provider e indicazioni
settings-page-backup = Backup
settings-page-ai = IA
settings-page-plugins = Plugin
settings-page-shortcuts = Scorciatoie
settings-metadata-creator = Creatore e copyright
settings-metadata-custom-fields = Campi personalizzati
settings-metadata-custom-templates = Modelli per campi personalizzati
settings-metadata-sidecars = Sidecar XMP
settings-color-screen = Colori dello schermo
settings-color-hdr = Gamma dinamica elevata
settings-color-soft-proof = Prova colore
settings-export-defaults-hint = Sono le stesse scelte di Esporta. Vengono usate per ogni foto esportata senza un predefinito.
language-title = Lingua
language-system-default = Predefinita di sistema
catalog-label-source = { $autonym } · Origine
catalog-label-ai-draft = { $autonym } · Bozza IA
catalog-label-ai-assisted-reviewed = { $autonym } · Assistita da IA · revisionata
catalog-label-unreviewed = { $autonym } · Non revisionata
catalog-label-reviewed = { $autonym } · Revisionata
language-catalog-not-loaded = Impossibile caricare il catalogo «{ $requested }».
language-explicit-fallback = «{ $requested }» non è disponibile; uso { $active-name } ({ $active-tag }).
language-explicit-matched = «{ $requested }» corrisponde a { $active-name } ({ $active-tag }).
language-system-fallback = Nessuna lingua di sistema corrisponde a un catalogo installato; uso { $active-name } ({ $active-tag }).
# The button opens the folder where users put language files.
language-open-folder = Apri cartella delle lingue
language-open-folder-hint = Metti i file di lingua (.ftl) in questa cartella per aggiungere o correggere una lingua, poi scegli di nuovo la lingua
language-progress = { $translated } di { $total } testi sono tradotti. Per gli altri viene usato l'inglese.
# { $file } is the name of a language file, and { $technical-details } the untranslated reason.
language-file-broken = «{ $file }» non può essere usato: { $technical-details }
language-file-says-english = «{ $file }» dice ancora di essere in inglese. Cambia le righe in alto che iniziano con «# lumenark:»
language-file-right-to-left = «{ $file }» non può essere usato: Lumenark non può ancora mostrare testo da destra a sinistra
language-file-outdated = { $count ->
    [one] «{ $file }» ha 1 testo che non è adatto a questa versione di Lumenark. Per esso viene usato l'inglese.
   *[other] «{ $file }» ha { $count } testi che non sono adatti a questa versione di Lumenark. Per essi viene usato l'inglese.
}
language-system-effective = Lingua effettiva: { $active-name } ({ $active-tag }).
settings-profiles-title = Profilo impostazioni
settings-profiles-description = Insiemi diversi di impostazioni, ad esempio per casa e per uno studio.
settings-start-with = Avvia con
settings-show-filmstrip = Mostra la pellicola sotto la foto
settings-read-ahead = Leggi in anticipo la foto successiva e precedente
settings-read-ahead-hint = Si aprono più rapidamente, ma richiedono fino a 1 GB di memoria
settings-histogram = Istogramma
histogram-brightness = Luce
settings-show-photo-map = Mostra una mappa per le foto con una posizione
settings-map-privacy = La mappa proviene da OpenStreetMap, che può vedere quale area guardi. Senza la mappa, Lumenark non la contatta e mostra comunque le coordinate e il luogo.
settings-restore-panel-layout = Ripristina layout dei pannelli
settings-restore-panel-layout-hint = Riporta i pannelli accanto alla foto nella posizione iniziale
status-panels-restored = I pannelli sono di nuovo nelle posizioni iniziali
settings-interface-title = Interfaccia
settings-reset-interface = Reimposta interfaccia…
settings-reset-interface-hint = Torna a come appariva Lumenark quando l'hai avviato per la prima volta
settings-reset-confirmation = Questa operazione reimposta il tema, la dimensione del testo, i pannelli e le loro dimensioni, la pellicola, l'istogramma, la dimensione delle miniature, ciò con cui Lumenark si avvia e la lingua a Predefinita di sistema. Le modifiche al tema non salvate vanno perse.
settings-reset-preserved = Foto, modifiche, temi salvati, profili di impostazioni, scorciatoie e tutte le altre impostazioni restano.
settings-reset-confirm = Reimposta
dialog-cancel = Annulla
status-interface-reset = L'interfaccia è di nuovo come all'inizio
settings-import-description = Cosa viene suggerito quando importi foto. Puoi cambiarlo ogni volta.
settings-import-photos = Importa foto
settings-new-raw = Nuove foto RAW
settings-sharpen-new-raw = Inizia con nitidezza e riduzione del rumore
settings-sharpen-new-raw-hint = Le fotocamere fanno lo stesso con le loro foto JPEG. La riduzione del rumore dipende dal valore ISO. Le foto già presenti nella libreria non cambiano.
settings-correct-lens-new-raw = Inizia con obiettivo corretto
settings-correct-lens-new-raw-hint = Usa il database degli obiettivi o ciò che la fotocamera ha memorizzato nella foto. Le foto già presenti nella libreria non cambiano.
settings-watched-folder = Cartella sorvegliata
settings-files = File
settings-tethered-sessions = Sessioni tethering

# Settings profiles. Profile names, setting names, paths, and missing-item
# diagnostics are values, not translated fragments.
profile-save-as-menu = Salva come profilo…
profile-none = Nessuno
profile-selected-changed = { $name } (modificato)
profile-no-profiles = Nessun profilo
profile-save-as = Salva come…
profile-save-as-hint = Salva tutte le impostazioni e il layout dei pannelli con un nome
profile-import = Importa…
profile-import-hint = Aggiungi un profilo da un file e usalo
profile-undo-switch = Annulla cambio
profile-undo-switch-hint = Ripristina le impostazioni che avevi prima
profile-always-start = Avvia sempre con questo profilo
profile-always-start-hint = Le modifiche alle impostazioni vengono conservate solo se aggiorni il profilo
profile-name-hint = Nome
profile-rename = Rinomina
profile-rename-menu = Rinomina…
profile-replace = Sostituisci
profile-save = Salva
status-profile-previous-restored = Le impostazioni precedenti sono di nuovo attive
status-profile-renamed = Profilo rinominato in «{ $name }»
status-profile-deleted = Profilo «{ $name }» eliminato
status-profile-start-with = Lumenark si avvia con il profilo «{ $name }»
status-profile-start-last = Lumenark si avvia con le ultime impostazioni
error-profile-use = Impossibile usare il profilo: { $technical-details }
profile-rejected-settings = Questa versione di Lumenark non può usare: { $names }
error-profile-save = Impossibile salvare il profilo: { $technical-details }
status-profile-applied = Vengono usate le impostazioni di «{ $name }»
status-profile-saved = Profilo «{ $name }» salvato
error-profiles-save = Impossibile salvare i profili: { $technical-details }
status-profile-exported = Esportato in { $path }
error-profile-export = Impossibile esportare il profilo: { $technical-details }
error-profile-import = Impossibile importare il profilo: { $technical-details }
status-profile-imported = Profilo «{ $name }» importato
profile-import-missing-header = Non su questo computer, quindi la tua impostazione resta:
# Settings-profile import missing-path problems. { $kind } is the stable
# MissingPathKind key selecting the branch; { $path } is the raw user path,
# never translated. Each branch renders "{label}: { $path }" byte-identical
# to the previous services Display format.
profile-import-missing-path = { $kind ->
    [screen-profile] Profilo colore dello schermo: { $path }
    [soft-proof-profile] Profilo per la prova colore: { $path }
    [export-color-profile] Profilo colore per le esportazioni: { $path }
    [export-folder] Cartella per le esportazioni: { $path }
    [import-folder] Cartella per le importazioni: { $path }
    [watched-folder] Cartella sorvegliata: { $path }
    [watched-destination] Cartella per le foto della cartella sorvegliata: { $path }
    [tether-folder] Cartella per il tethering: { $path }
   *[profile-import-missing-path-raw] { $path }
}
profile-update = Aggiorna
profile-update-hint = Salva le impostazioni attuali in «{ $name }»
profile-update-disabled-hint = Le impostazioni sono uguali a quelle del profilo
profile-more = Altro
profile-export-menu = Esporta…
profile-export-hint = Salvalo come file per un altro computer. Contiene i tuoi testi di creatore e copyright e i nomi delle cartelle, ma non le impostazioni dei backup
profile-delete = Elimina
profile-delete-hint = Le impostazioni attuali restano invariate
profile-file-filter = Profili di impostazioni

# Common black-point, soft-proof, and watermark controls. ICC/RGB/CMYK and
# "version 4" are technical tokens. Enum keys are stable app-side values.
settings-black-point-compensation = Compensazione del punto di nero
settings-black-point-compensation-hint = Rende le ombre un po' più chiare, perché nessuna stampa è oscura quanto uno schermo. Senza, i dettagli nelle ombre molto scure vanno persi. Le tabelle percettive dei profili più recenti (versione 4) lo fanno sempre.
settings-soft-proof-enabled = Mostra la foto come apparirebbe stampata
settings-soft-proof-no-profile = Profilo: nessun profilo
settings-soft-proof-profile = Profilo: { $file-name }
settings-soft-proof-profile-hint = Il profilo ICC della stampante e della carta, per RGB o CMYK
file-filter-color-profiles = Profili colore
settings-soft-proof-intent = Intento
rendering-intent = { $intent ->
   *[perceptual] Percettivo
    [relative-colorimetric] Colorimetrico relativo
}
settings-gamut-warning = Avviso di gamma
settings-gamut-warning-hint = Evidenzia i colori che la stampante non può riprodurre.
settings-watermark-enabled = Filigrana in esportazione
settings-watermark-enabled-hint = Applicata a ogni esportazione. Una filigrana di progetto ha la precedenza.
settings-watermark-text = Testo
settings-watermark-position = Posizione
settings-watermark-size = Dimensione
settings-watermark-size-value = { $scale } della larghezza
settings-watermark-opacity = Opacità
settings-watermark-color = Colore
watermark-position = { $position ->
   *[top-center] In alto al centro
    [top-left] In alto a sinistra
    [top-right] In alto a destra
    [center-left] Al centro a sinistra
    [center] Al centro
    [center-right] Al centro a destra
    [bottom-left] In basso a sinistra
    [bottom-center] In basso al centro
    [bottom-right] In basso a destra
}
watermark-color = { $color ->
   *[white] Bianco
    [black] Nero
}

# Assistant and before/after compare feedback. Zero uses a separate complete
# message because English plural rules have no numeric zero category.
status-assistant-changed-library = Un assistente ha modificato la libreria
status-assistant-changed = { $count ->
    [one] Un assistente ha modificato una foto
   *[other] Un assistente ha modificato { $count } foto
}
status-assistant-edited-photo = { $author } ha modificato questa foto. Puoi annullarlo
status-assistant-edited-photo-default = Un assistente ha modificato questa foto. Puoi annullarlo
error-assistant-read-edits = Impossibile leggere le modifiche fatte altrove: { $technical-details }
error-edited-elsewhere = La foto è stata modificata altrove nello stesso momento
settings-assistants-title = Assistenti
settings-assistants-description = Gli assistenti con MCP, come Claude, possono importare foto, cercare nella tua libreria e valutare e modificare foto. Funziona anche mentre Lumenark è aperto.
settings-assistants-allow-changes = Consenti modifiche
settings-assistants-allow-changes-hint = Gli assistenti non possono mai eliminare foto né modificare i file originali
settings-assistants-install-instructions = Aggiungi questo alle impostazioni MCP del tuo assistente e riavvialo:
action-copy = Copia
status-assistant-settings-copied = Impostazioni del tuo assistente copiate
settings-assistants-privacy = Gli assistenti possono inviare al loro provider ciò che vedono, anche anteprime delle foto.
settings-assistants-show-changes-hint = Cosa hanno fatto gli assistenti in questa libreria
settings-assistants-show-changes = Mostra modifiche…
status-compare-on = Confronto prima/dopo attivo — trascina il divisore
status-compare-off = Confronto prima/dopo disattivo

# Opening photos and reports. Paths, filenames, preset names, author/field
# names, and raw diagnostics are values. Report keys are stable app values.
file-filter-photos = Foto
error-open-photo = Impossibile aprire la foto: { $technical-details }
status-opening-photo = Apertura di { $path }…
status-needs-original = Serve l'originale, che è su un altro computer e non è ancora qui
error-open-image = Impossibile aprire l'immagine: { $technical-details }
status-photo-loaded = Caricata: { $filename } ({ $width }x{ $height })
status-photo-loaded-foreign-edits = Caricata: { $filename } ({ $width }x{ $height }). Modifiche esterne trovate: { $fields }. I campi globali supportati vengono importati se compatibili
opening-report-title = { $report-kind ->
   *[develop] Compatibilità di Sviluppo per { $filename }
    [combined] Rapporti di importazione per { $filename }
    [comments] Problemi di importazione dei commenti per { $filename }
}
status-project-preset-applied = Applicato predefinito di progetto «{ $preset-name }»
error-open-compare-photo = Impossibile aprire la foto di confronto: { $technical-details }
dialog-edits-save-confirm = Non è stato possibile salvare le ultime modifiche: { $technical-details }{ "\u000A\u000A" }Continuare e perderle?
error-file-missing = Il file manca o il suo disco non è collegato: { $path }
error-photo-missing = La foto manca o il suo disco non è collegato
error-file-changed = Il file è stato modificato da un altro programma dopo l'importazione: { $path }
error-project-folder-not-found = La cartella su disco del progetto «{ $project }» non è stata trovata: { $path }. Collega il suo disco o scegli un'altra cartella nelle impostazioni del progetto
error-image-not-in-catalog = La foto non è nel catalogo: { $image }

# Structured service errors: file operations, backup, destination, camera, and
# import/job state. Paths, camera names, and version numbers are values.
error-backup-missing = Il backup è scomparso: { $path }
error-restore-from-itself = Questo file è il catalogo stesso. Scegli un backup
error-damaged-copy = La copia è diversa dal file originale
error-would-overwrite-original = Rifiuto di sovrascrivere un'immagine originale: { $path }
error-destination-exists = Il file di destinazione esiste già: { $path }
error-destination-required = Le foto su una fotocamera o scheda di memoria devono essere copiate in una cartella
error-folder-missing = Questa cartella non esiste: { $path }
error-source-missing = La cartella di origine manca o il suo disco non è collegato: { $path }
error-destination-missing = La cartella di destinazione manca o il suo disco non è collegato: { $path }
error-copy-changed = La libreria ha questa foto, ma il suo file manca o è stato modificato: { $path }
error-camera-locked = La fotocamera non mostra foto. Sbloccala e consenti l'accesso ai file se lo chiede
error-camera-in-use = Un altro programma usa la fotocamera. Chiudi i programmi che mostrano le sue foto, poi collegala di nuovo
error-camera-not-allowed = Il sistema non consente l'accesso alla fotocamera
error-camera-disconnected = La connessione alla fotocamera è andata persa
error-camera-missing = Questa fotocamera non è collegata: { $camera }. Collegala e accendila, poi continua
error-photo-not-on-camera = La foto non è più sulla fotocamera
error-job-missing = Questa importazione non esiste più
error-job-running = Questa importazione è già in esecuzione
error-job-not-startable = Questa importazione è completa
error-job-version = Questa importazione è stata salvata da un'altra versione dell'app (formato { $version })

# Remaining structured service errors. Paths, preset/camera names, and
# pre-formatted numbers are values. { $technical-details } is the raw,
# untranslated diagnostic payload of a mixed variant; it is identified as
# technical details and is never claimed as translated.
error-still-shared = Il progetto è ancora condiviso
error-no-camera-jpeg = Questa foto non ha un JPEG della fotocamera
error-destination-on-camera = La cartella di destinazione è su una fotocamera o scheda di memoria
error-camera-not-watchable = Si possono sorvegliare solo cartelle, non fotocamere
error-relative-destination = La cartella di destinazione richiede un percorso completo
error-nested-rule = Una cartella intelligente non può essere basata su un'altra cartella intelligente
error-no-repair-source = Non c'è un'altra parte della foto abbastanza grande. Usa una dimensione minore
error-repair-not-found = La riparazione non esiste più
error-unknown-denoise-network = Il rumore di questa foto è stato rimosso con una versione più recente dell'app
error-cancelled = Annullato
error-no-subject = Nessun soggetto si stacca lì. Disegna il riquadro più vicino ad esso o usa il pennello
error-no-people = Non è stato trovato nella foto. Le persone devono essere abbastanza grandi e visibili
error-no-faces = Non sono stati trovati volti nella foto. Devono essere abbastanza grandi e visibili
error-no-sky = Non è stato trovato cielo in questa foto. Usa invece il pennello o una sfumatura
error-lens-profile-library-full = La libreria dei profili obiettivo ha raggiunto il limite di file o di dimensione decodificata
error-no-lines = Non ci sono abbastanza linee nette. Disegnale lungo pareti o bordi
error-nothing-to-group = Nessun livello da raggruppare
error-reimport-changed = Il sidecar o lo stato del catalogo è cambiato dopo l'anteprima di reimportazione: { $path }. Fai di nuovo l'anteprima
error-file-of-other-photo = Questo file appartiene a un'altra foto della libreria: { $path }
error-different-file = Non è la stessa foto, perché il contenuto è diverso: { $path }
error-different-kind = Un file RAW e un altro formato non possono sostituirsi a vicenda: { $path }
error-preset-missing = Il predefinito di sviluppo «{ $preset }» non esiste più
error-camera-ambiguous = Sono collegate diverse fotocamere di questo modello: { $camera }. Collega solo quella giusta
error-not-a-brush = Il componente { $index } della maschera non è un pennello
error-mask-index-out-of-bounds = Indice { $index } del componente della maschera fuori dai limiti
error-layer-not-found = Livello non trovato: { $layer }
error-not-a-group = Il livello { $layer } non è un gruppo
error-merged-not-added = La foto unita è salvata, ma non è stato possibile aggiungerla alla libreria: { $technical-details } ({ $path })
error-camera-reported = La fotocamera ha segnalato un errore: { $technical-details }
error-job-store = Non è stato possibile salvare l'avanzamento dell'importazione: { $technical-details }
error-job-damaged = Il file di questa importazione è danneggiato: { $technical-details }
error-network = La rete IA ha avuto un errore: { $technical-details }
# Layer-template file problems. problem-kind selects the branch; problem-index,
# problem-name-debug (Rust {:?} format), problem-version, problem-expected,
# mask-kind, mask-width, and mask-height are raw payloads; technical-details is
# the raw wrapped diagnostic. The wrapper prefix "The template file cannot be
# used: " matches the previous ServiceError Display. The problem() prefix
# "template {index} {name:?}: " is baked into each applicable branch,
# byte-identical to the previous flattened strings.
error-template-file = Il file del modello non può essere usato: { $problem-kind ->
    [no-templates-to-export] non ci sono modelli da esportare
    [export-serialization] { $technical-details }
    [import-json-parse] { $technical-details }
    [import-deserialization] { $technical-details }
    [not-json-object] il file non è un oggetto JSON
    [no-valid-format] il file non ha un formato valido
    [wrong-file-kind] è un altro tipo di file
    [no-valid-version] il file non ha una versione valida
    [unsupported-version] versione { $problem-version } del file di modello non supportata; prevista { $problem-expected }
    [no-template-array] il file non ha un array di modelli
    [no-templates] il file non contiene modelli
    [template-not-object] modello { $problem-index } non è un oggetto JSON
    [template-unknown-fields] modello { $problem-index } ha campi sconosciuti o mancanti
    [name-empty-or-whitespace] modello { $problem-index } { $problem-name-debug }: il nome è vuoto o ha spazi intorno
    [source-size-invalid] modello { $problem-index } { $problem-name-debug }: la dimensione di origine deve essere finita e positiva
    [mask-image] modello { $problem-index } { $problem-name-debug }: { $mask-kind ->
        [no-image] una maschera di soggetto non ha un'immagine
        [not-an-object] l'immagine di una maschera di soggetto non è un oggetto
        [no-valid-width] una maschera di soggetto non ha una larghezza valida
        [no-valid-height] una maschera di soggetto non ha un'altezza valida
        [invalid-dimensions] dimensioni non valide della maschera di soggetto { $mask-width }×{ $mask-height }
        [no-valid-runs] una maschera di soggetto non ha tratte valide
        [incomplete-run] una maschera di soggetto ha una tratta incompleta
        [invalid-value] una maschera di soggetto ha un valore non valido
        [invalid-run-length] una maschera di soggetto ha una lunghezza di tratta non valida
        [too-large] una maschera di soggetto è troppo grande
        [runs-dont-match-dimensions] le tratte di una maschera di soggetto non corrispondono alle sue dimensioni
        [expanded-masks-too-large] le maschere espanse sono troppo grandi
        [expanded-masks-exceed-limit] le maschere di soggetto espanse superano 64 MiB
       *[mask-image-raw] { $technical-details }
    }
    [edit-graph-parse] modello { $problem-index } { $problem-name-debug }: { $technical-details }
    [settings-outside-layers] modello { $problem-index } { $problem-name-debug }: il grafo di modifica contiene impostazioni fuori dalla pila di livelli
    [no-layers] modello { $problem-index } { $problem-name-debug }: il modello non contiene livelli
    [layer-count-mismatch] modello { $problem-index } { $problem-name-debug }: il numero di livelli non corrisponde al suo grafo di modifica
    [edit-graph-validation] modello { $problem-index } { $problem-name-debug }: { $technical-details }
   *[template-file-raw] { $technical-details }
}
error-look-file = «{ $name }» non può essere usato: { $technical-details }
error-lens-profile-file = «{ $name }» non può essere usato come profilo obiettivo: { $technical-details }
error-invalid-parameter = Parametro non valido: { $technical-details }

# UI-displayed ImageError variants. Paths, format/operation names, and
# pre-formatted numbers are values. { $technical-details } is the raw,
# untranslated diagnostic payload of a mixed variant; it is identified as
# technical details and is never claimed as translated. Only variants with a
# verified mapper-routed UI display path are mapped; internal/log-only/MCP-only
# diagnostics keep the raw fallback. error-image-raw is displayed through the
# ServiceError::Merge delegation (MergeError::Image first-phase);
# ServiceError::Image does not display Raw directly today.
error-image-decode = Impossibile decodificare l'immagine in { $path }: { $technical-details }
error-image-heif = Impossibile aprire { $path }: { $technical-details }
error-image-codec = Impossibile { $operation } { $format } in { $path }: { $technical-details }
error-image-unsupported-format = Formato immagine non supportato: { $format }
error-image-lens-correction = La correzione obiettivo è fuori dall'intervallo numerico supportato
error-image-io = Errore IO: { $technical-details }
error-image-invalid-dimensions = Dimensioni immagine non valide: { $width }x{ $height }
error-image-raw = Impossibile leggere il file RAW { $path }: { $technical-details }

# UI-displayed MergeError variants. { $name } is the file name only, with the
# same file_name fallback as the previous Display (merge.rs:101-103), so the
# output stays byte-identical. { $technical-details } is the raw, untranslated
# diagnostic payload of a mixed variant. Only variants with a verified
# mapper-routed UI display path are mapped; Cancelled keeps the raw fallback
# because the app guard at merge_window.rs:210-212 discards the error when the
# same progress object is cancelled and shows library-status-merging-stopped
# instead. MergeError::Image delegates to the ImageError messages above.
error-merge-count = Scegli da 2 a { $count } foto
error-merge-not-raw = Solo le foto RAW possono essere unite. { $name } non lo è
error-merge-other-camera = { $name } proviene da un'altra fotocamera
error-merge-other-size = { $name } ha un'altra dimensione
error-merge-unknown-exposure = { $name } non indica come è stata esposta
error-merge-other-scene = { $name } mostra qualcosa di diverso dalle altre foto
error-merge-same-exposure = Le foto hanno la stessa esposizione
error-merge-other-focal-length = { $name } è stata scattata con un'altra lunghezza focale
error-merge-no-overlap = { $name } non si sovrappone abbastanza alle altre foto
error-merge-moved = Le foto non combaciano. La fotocamera potrebbe essersi spostata tra uno scatto e l'altro
error-merge-write = Impossibile salvare la foto unita: { $technical-details }

# UI-displayed CatalogError variants. { $path } and { $name } are raw values;
# { $found } and { $supported } are pre-formatted numbers; { $technical-details }
# is the raw, untranslated diagnostic payload of a mixed variant. Only variants
# with a verified mapper-routed UI display path are mapped; AlreadyExists,
# InUse, Io, and Audit keep the raw fallback. The five custom-metadata variants
# stay owned by the custom-metadata messages. CatalogError::Edits(CoreError)
# messages bake in the "Cannot read or write edits: " wrapper prefix.
error-catalog-database = Errore del database: { $technical-details }
error-catalog-not-found = Catalogo non trovato nel percorso: { $path }
error-catalog-unsupported-version = La versione { $found } dello schema del catalogo è più recente della versione supportata { $supported }
error-catalog-name-exists = Il nome { $name } è già usato qui
error-catalog-entry-not-found = Cartella o parola chiave non trovata nel catalogo
error-catalog-inside-itself = Niente può essere spostato in se stesso
error-catalog-smart-folder = Una cartella intelligente contiene le foto che corrispondono alla sua regola, nient'altro
error-catalog-project-nesting = Un progetto deve restare al livello principale, non può essere spostato in una cartella
error-catalog-rule = Impossibile leggere o scrivere la regola di una cartella intelligente: { $technical-details }
error-catalog-invalid-keyword = Una parola chiave richiede un nome senza /
error-catalog-damaged = Il catalogo è danneggiato: { $technical-details }
error-catalog-invalid-comment = Commento non valido: { $technical-details }
error-catalog-edits-serialization = Impossibile leggere o scrivere le modifiche: Errore di serializzazione: { $technical-details }
error-catalog-edits-unsupported-edit-version = Impossibile leggere o scrivere le modifiche: le modifiche usano la versione di formato { $found }, ma questa app supporta fino a { $supported }
error-catalog-edits-unsupported-capture-time-version = Impossibile leggere o scrivere le modifiche: i dettagli di data di scatto usano la versione { $found }, ma questa app supporta { $supported }
error-catalog-edits-invalid-capture-time-details = Impossibile leggere o scrivere le modifiche: dettagli di data di scatto non validi: { $technical-details }

# UI-displayed CoreError variants arriving through ServiceError::Template(CoreError).
# These messages bake in the "The template cannot be used: " wrapper prefix.
# Only Serialization and UnsupportedEditVersion have verified mapper-routed UI
# paths (layer_templates.rs:339, :429, :492); all other inner variants keep the
# raw fallback.
error-template-serialization = Il modello non può essere usato: Errore di serializzazione: { $technical-details }
error-template-unsupported-edit-version = Il modello non può essere usato: le modifiche usano la versione di formato { $found }, ma questa app supporta fino a { $supported }

# UI-displayed PeopleError variants. PeopleError has a single variant,
# Model(String): the outer structure maps here and { $technical-details } is
# the raw, untranslated payload string, identified as technical details and
# never claimed as translated. Only variants with a verified mapper-routed UI
# display path are mapped (develop/people_tool.rs:261,
# develop/repair_search.rs:332, develop/area_tools.rs:428,
# develop/layer_templates.rs:460, all via show_task_error); the services-side
# batch template path (develop/layer_template.rs:832-834) is log-only and
# stays raw.
error-people-model = Ricerca nella foto non riuscita: { $technical-details }

# Enlargement and progress of prints. "Print" is the module that puts photos on
# pages, for a printer or a PDF file. Paths and printer names are values.
print-enlarge = Ingrandisci con IA
print-enlarge-hint = Le foto con meno pixel della stampa ricevono nuovi dettagli da una rete su questo computer, fino a quattro volte la larghezza. Ci vogliono secondi per ogni foto con una scheda grafica e minuti senza. L'anteprima non lo mostra
print-enlarge-count = { $count ->
    [one] Ingrandisce { $count } foto
   *[other] Ingrandisce { $count } foto
}
print-enlarge-none = Tutte le foto hanno abbastanza pixel per questa stampa
print-progress-photo = Foto { $current } di { $total }
print-progress-photo-part = Foto { $current } di { $total }, { $percent }%
print-progress-pages = Preparazione delle pagine
print-cancel = Annulla
print-cancel-hint = Ferma senza stampare o scrivere un file
# A button in the status bar. It stops preparing the current print.
print-stop = Interrompi stampa
print-stopping = Interruzione…
status-print-saved = Salvato in { $path }
status-print-sent = Inviato a { $printer }
status-print-stopped = La stampa è stata interrotta
error-print = Stampa non riuscita: { $technical-details }
error-printer-list = Impossibile elencare le stampanti: { $technical-details }
# The question when the app is closed while a print is prepared.
closing-print-title = Una stampa è ancora in preparazione
closing-print-waiting = Lumenark si chiude dopo la stampa
closing-print-hint = Se ti fermi ora, niente viene stampato o salvato.

# Backup, restore, add-on reports, and Backup-owned closing dialogs. Paths,
# filenames, backup/add-on names, timestamps, and diagnostics are raw values.
backup-window-title = Backup del catalogo
backup-content = Un backup contiene la tua libreria, tutte le modifiche, i predefiniti e le impostazioni. Anche gli aspetti importati, i profili fotocamera e obiettivo, i plugin e i profili colore che hai scelto, ma non le foto stesse.
backup-file-filter-catalogs = Cataloghi
# { $interval } is a stable BackupInterval key.
backup-interval-name = { $interval ->
    [always] Ogni volta
    [daily] Una volta al giorno
    [weekly] Una volta a settimana
   *[never] Mai
}
backup-interval-hint = Solo se qualcosa è cambiato dall'ultimo backup
# { $kind } is a stable BackupKind key.
backup-kind-name = { $kind ->
    [on-exit] Alla chiusura
    [manual] Manuale
    [before-restore] Prima di un ripristino
   *[before-update] Prima di un aggiornamento
}
# { $kind } is a stable AddOnKind key.
backup-add-on-kind-name = { $kind ->
    [look] Aspetto
    [camera-profile] Profilo fotocamera
   *[plugin] Plugin
}
# { $size } is the raw numeric readout, formatted before localization.
backup-size-kilobytes = { $size } KB
backup-size-megabytes = { $size } MB
backup-ask-when-closing = Chiedi alla chiusura
backup-ask-me = Chiedimi
backup-and-keep = e conserva
backup-keep-hint = I più vecchi vengono eliminati, tranne quelli che crei qui
backup-folder-button = Cartella…
backup-folder-hint = Scegliene una su un altro disco, nel caso questo si guasti
backup-default-folder = Predefinita
backup-back-up-now = Esegui backup ora
backup-no-backups = Nessun backup in questa cartella.
backup-restore-button = Ripristina…
backup-restore-from-file = Ripristina da file…
backup-restore-from-file-hint = Ad esempio dopo il trasferimento a un altro computer
backup-restore-page-button = Ripristina un backup…
backup-progress = Backup del catalogo in corso…
backup-restoring-progress = Ripristino del catalogo…
backup-update-progress = Backup della libreria prima dell'aggiornamento…
backup-status-backed-up = Backup eseguito in { $path }
backup-status-updated = La libreria è stata aggiornata per questa versione. Un backup è in { $path }
backup-close-hub-recovery = Salva il codice di recupero dell'Hub prima di chiudere Lumenark
backup-catalog-restore-hint = Ripristina un backup per continuare. Un catalogo danneggiato viene conservato.
# Error messages use stable structured-kind keys. The raw branch is an
# unstructured diagnostic and remains verbatim technical details. Path,
# version, and diagnostic arguments are raw values, never translated prose.
backup-error-update = { $kind ->
    [restore-from-itself] Questo file è il catalogo stesso. Scegli un backup
    [backup-missing] Il backup è scomparso: { $path }
    [damaged-copy] La copia è diversa dal file originale
    [catalog-unsupported-version] La versione dello schema del catalogo { $found } è più recente della versione supportata { $supported }
    [catalog-not-found] Catalogo non trovato nel percorso: { $path }
    [catalog-in-use] Il catalogo è in uso
    [catalog-damaged] Il catalogo è danneggiato: { $technical-details }
   *[raw] { $technical-details }
}
backup-error-closing = { $kind ->
    [restore-from-itself] Questo file è il catalogo stesso. Scegli un backup
    [backup-missing] Il backup è scomparso: { $path }
    [damaged-copy] La copia è diversa dal file originale
    [catalog-unsupported-version] La versione dello schema del catalogo { $found } è più recente della versione supportata { $supported }
    [catalog-not-found] Catalogo non trovato nel percorso: { $path }
    [catalog-in-use] Il catalogo è in uso
    [catalog-damaged] Il catalogo è danneggiato: { $technical-details }
   *[raw] { $technical-details }
}
backup-error-create = { $kind ->
    [restore-from-itself] Impossibile eseguire il backup del catalogo: questo file è il catalogo stesso. Scegli un backup
    [backup-missing] Impossibile eseguire il backup del catalogo: il backup è scomparso: { $path }
    [damaged-copy] Impossibile eseguire il backup del catalogo: la copia è diversa dal file originale
    [catalog-unsupported-version] Impossibile eseguire il backup del catalogo: la versione dello schema del catalogo { $found } è più recente della versione supportata { $supported }
    [catalog-not-found] Impossibile eseguire il backup del catalogo: catalogo non trovato nel percorso: { $path }
    [catalog-in-use] Impossibile eseguire il backup del catalogo: il catalogo è in uso
    [catalog-damaged] Impossibile eseguire il backup del catalogo: il catalogo è danneggiato: { $technical-details }
   *[raw] Impossibile eseguire il backup del catalogo: { $technical-details }
}
backup-error-list = { $kind ->
    [restore-from-itself] Impossibile leggere la cartella dei backup: questo file è il catalogo stesso. Scegli un backup
    [backup-missing] Impossibile leggere la cartella dei backup: il backup è scomparso: { $path }
    [damaged-copy] Impossibile leggere la cartella dei backup: la copia è diversa dal file originale
    [catalog-unsupported-version] Impossibile leggere la cartella dei backup: la versione dello schema del catalogo { $found } è più recente della versione supportata { $supported }
    [catalog-not-found] Impossibile leggere la cartella dei backup: catalogo non trovato nel percorso: { $path }
    [catalog-in-use] Impossibile leggere la cartella dei backup: il catalogo è in uso
    [catalog-damaged] Impossibile leggere la cartella dei backup: il catalogo è danneggiato: { $technical-details }
   *[raw] Impossibile leggere la cartella dei backup: { $technical-details }
}
backup-error-restore = { $kind ->
    [restore-from-itself] Il catalogo non è stato ripristinato: questo file è il catalogo stesso. Scegli un backup
    [backup-missing] Il catalogo non è stato ripristinato: il backup è scomparso: { $path }
    [damaged-copy] Il catalogo non è stato ripristinato: la copia è diversa dal file originale
    [catalog-unsupported-version] Il catalogo non è stato ripristinato: la versione dello schema del catalogo { $found } è più recente della versione supportata { $supported }
    [catalog-not-found] Il catalogo non è stato ripristinato: catalogo non trovato nel percorso: { $path }
    [catalog-in-use] Il catalogo non è stato ripristinato: il catalogo è in uso
    [catalog-damaged] Il catalogo non è stato ripristinato: il catalogo è danneggiato: { $technical-details }
   *[raw] Il catalogo non è stato ripristinato: { $technical-details }
}
backup-catalog-open-status = { $kind ->
    [restore-from-itself] Catalogo non disponibile, le modifiche non verranno salvate: questo file è il catalogo stesso. Scegli un backup
    [backup-missing] Catalogo non disponibile, le modifiche non verranno salvate: il backup è scomparso: { $path }
    [damaged-copy] Catalogo non disponibile, le modifiche non verranno salvate: la copia è diversa dal file originale
    [catalog-unsupported-version] Catalogo non disponibile, le modifiche non verranno salvate: la versione dello schema del catalogo { $found } è più recente della versione supportata { $supported }
    [catalog-not-found] Catalogo non disponibile, le modifiche non verranno salvate: catalogo non trovato nel percorso: { $path }
    [catalog-in-use] Catalogo non disponibile, le modifiche non verranno salvate: il catalogo è in uso
    [catalog-damaged] Catalogo non disponibile, le modifiche non verranno salvate: il catalogo è danneggiato: { $technical-details }
   *[raw] Catalogo non disponibile, le modifiche non verranno salvate: { $technical-details }
}
backup-catalog-open-problem = { $kind ->
    [restore-from-itself] Impossibile aprire il catalogo: questo file è il catalogo stesso. Scegli un backup
    [backup-missing] Impossibile aprire il catalogo: il backup è scomparso: { $path }
    [damaged-copy] Impossibile aprire il catalogo: la copia è diversa dal file originale
    [catalog-unsupported-version] Impossibile aprire il catalogo: la versione dello schema del catalogo { $found } è più recente della versione supportata { $supported }
    [catalog-not-found] Impossibile aprire il catalogo: catalogo non trovato nel percorso: { $path }
    [catalog-in-use] Impossibile aprire il catalogo: il catalogo è in uso
    [catalog-damaged] Impossibile aprire il catalogo: il catalogo è danneggiato: { $technical-details }
   *[raw] Impossibile aprire il catalogo: { $technical-details }
}
closing-backup-question = Eseguire il backup del catalogo prima di chiudere?
closing-backup-accept = Esegui backup e chiudi
closing-backup-without = Chiudi senza backup
closing-backup-failed-title = Non è stato eseguito il backup del catalogo
closing-backup-close-anyway = Chiudi comunque
closing-export-title = Le foto sono ancora in esportazione
closing-export-waiting-current = Lumenark si chiude dopo la foto corrente
closing-export-waiting = Lumenark si chiude dopo l'esportazione
closing-export-hint = Se ti fermi ora, puoi continuare con il resto la prossima volta.
closing-work-finish = Termina e chiudi
closing-work-stop = Ferma e chiudi
closing-work-cancel-hint = Non chiudere
updating-failed-title = Non è stato eseguito il backup della libreria
updating-warning = Questa versione di Lumenark deve aggiornare la tua libreria. Le versioni più vecchie non la potranno aprire in seguito e, senza un backup, non potrai tornare indietro.
updating-continue = Aggiorna senza backup
updating-close = Chiudi Lumenark
# { $name } is a raw chosen filename; { $time } is a raw formatted timestamp.
backup-restore-file-question = Ripristinare { $name }?
backup-restore-list-question = Ripristinare il backup del { $time }?
backup-restore-question-text = La libreria e tutte le modifiche tornano a come erano allora. Le modifiche successive vanno perse, a meno che tu non ripristino il backup creato ora. I file delle foto non cambiano. La cronologia delle importazioni viene cancellata, anche delle importazioni non finite.
backup-restore-accept = Ripristina
backup-restore-with-settings = Ripristina anche impostazioni e predefiniti
backup-restore-with-settings-hint = Aggiunge anche i profili colore (ICC) mancanti. Le impostazioni dei backup restano invariate
backup-restore-missing-add-ons = Aspetti, profili fotocamera e plugin mancanti vengono sempre aggiunti.
# One complete message owns all restore-report punctuation and word order.
# Presence keys are stable: zero/nonzero, missing/other, and none/present.
# { $count } and { $added } are numeric plural operands. { $added } is only an
# aggregate count: these legacy aggregate branches do not claim per-kind counts.
# { $damaged } is a raw path; { $problem } is rendered from its own stable status.
backup-restore-summary = Catalogo ripristinato, con { $count ->
    [one] { $count } foto
   *[other] { $count } foto
}{ $damaged-kind ->
    [zero] { "" }
   *[nonzero] . Quello danneggiato è conservato come { $damaged }
}{ $settings-kind ->
    [missing] . Il backup non contiene impostazioni e predefiniti
   *[other] { "" }
}{ $problem-kind ->
    [none] { "" }
   *[present] . { $problem }
}{ $added-kind ->
    [zero] { "" }
   *[nonzero] . Aggiunta di { $added ->
        [one] { $added } aspetto, profilo o plugin
       *[other] { $added } aspetti, profili o plugin
    }
}
backup-settings-restore-failed = Impostazioni e predefiniti non sono stati ripristinati: { $technical-details }
backup-add-ons-title = Alcune foto potrebbero apparire diverse
backup-add-ons-missing-label = Le foto li usano, ma non sono su questo computer:
backup-add-ons-missing-help = Importa aspetti e profili fotocamera in «Aspetti» in Sviluppo e installa i plugin nelle impostazioni. Le foto conservano le loro modifiche e dopo appariranno come prima.
backup-add-ons-failed-label = Risultano danneggiati nel backup o non è stato possibile salvarli:
backup-add-ons-other-versions-label = Questi plugin sono installati in un'altra versione, che è stata conservata:
backup-add-on-failure-look-list = l'elenco degli aspetti
backup-add-on-failure-plugin-disabled-list = l'elenco dei plugin disattivati
# Raw names and freshly rendered stable failure descriptions use these complete
# list messages. The recursive `rest` value is never cached.
backup-add-on-list-one = { $name }
backup-add-on-list-two = { $first }, { $second }
backup-add-on-list-many = { $first }, { $rest }

# Shared with the parent Import session; integration keeps one copy of each.
# { $technical-details } is a raw, untranslated diagnostic, identified as
# technical details and never claimed as translated.
technical-details = Dettagli tecnici: { $technical-details }

# One foreign develop field issue. { $property } and { $value } are raw,
# untranslated values. { $kind } is a stable app-side key. { $value-kind } is
# "zero" without a value and "nonzero" with one; the punctuation is in
# placeables so no quotation marks render literally.
develop-field-issue = { $property }: { $kind ->
    [invalid-value] valore non valido
    [out-of-range] fuori dall'intervallo supportato
    [duplicate-property] proprietà duplicata
    [unsupported-process-version] versione del processo non supportata
    [missing-process-version] versione del processo mancante
    [conflicting-settings] impostazioni in conflitto
    [native-graph-present] il grafo di modifica nativo di Lumenark ha la precedenza
    [catalog-conflict] le modifiche del catalogo richiedono una conferma esplicita
   *[unsupported-field] campo di sviluppo non supportato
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
} e { $videos ->
    [one] { $videos } video
   *[other] { $videos } video
}

# Generic action labels shared by several Library dialogs.
action-save = Salva
action-add = Aggiungi
action-delete = Elimina
action-edit = Modifica
action-remove = Rimuovi
action-replace = Sostituisci
action-rename = Rinomina
action-change = Cambia
action-stop = Ferma
action-merge = Unisci
library-stopping = Interruzione…

# Library module: the view, grid, loupe, and compare. Filenames, paths, and
# raw diagnostics are values, not translated fragments.
library-error-read = Impossibile leggere la libreria: { $technical-details }
library-error-change = Impossibile modificare la libreria: { $technical-details }
library-status-opening-video = Apertura di { $filename } nel lettore video…
library-status-removed-from-folder = { $count ->
    [one] Rimossa dalla cartella: { $count } foto
   *[other] Rimosse dalla cartella: { $count } foto
}
library-status-keyword-removed = Parola chiave rimossa: { $count ->
    [one] { $count } foto
   *[other] { $count } foto
}
library-not-available = La libreria non è disponibile. Puoi comunque aprire singole foto.
library-open-photo = Apri foto…
library-no-match = Nessuna foto corrisponde al filtro.
library-no-photos-here = Nessuna foto qui. Trascina qualche foto su una cartella per aggiungerle.
library-empty = La tua libreria è vuota
library-import-photos = Importa foto…
library-copy-badge = Copia { $variant }
library-new-feedback-badge = 💬 { $count } nuovi
library-missing = Mancante
library-open = Apri
library-export = Esporta…
library-export-hint = Esporta le foto selezionate
library-edits-menu = Modifiche
library-edits-menu-hint = Copia e incolla modifiche, usa predefiniti o reimposta
library-folders-menu = Cartelle
library-change-capture-time = Cambia data di scatto…
library-change-capture-time-hint = Se l'orologio della fotocamera era sbagliato
library-remove-from-library = Rimuovi dalla libreria…
library-delete-from-disk = ⚠ Elimina dal disco…
library-delete-from-disk-hint = Sposta gli originali, i sidecar XMP e i file abbinati RAW+JPEG nel cestino del sistema operativo. Non è una rimozione solo dal catalogo
library-open-hint-video = Riproduci questo video nel lettore predefinito del sistema
library-open-hint-awaited = Mostra l'anteprima di questa foto
library-open-hint-edit = Modifica questa foto
library-no-preview = Nessuna anteprima
library-missing-codec-heic = { $os ->
    [linux] Le foto HEIC richiedono libheif con un decoder per HEVC. Su Fedora, installa libheif-freeworld da RPM Fusion; su Ubuntu e Debian, libheif1 e libheif-plugin-libde265. Poi riavvia l'app
    [windows] Le foto HEIC richiedono «HEIF Image Extensions» e «HEVC Video Extensions» dal Microsoft Store. Poi riavvia l'app
    [macos] Le foto HEIC richiedono un decoder HEVC di sistema. Poi riavvia l'app
   *[other] Le foto HEIC non possono essere aperte su questo sistema
}
library-missing-codec-avif = { $os ->
    [linux] Le foto AVIF richiedono libheif con un decoder AV1. Installa libheif e il suo plugin decoder AV1 (i nomi dei pacchetti variano a seconda della distribuzione). Poi riavvia l'app
    [windows] Le foto AVIF richiedono libheif con un decoder AV1 installato. Poi riavvia l'app
    [macos] Le foto AVIF richiedono libheif con un decoder AV1 installato. Poi riavvia l'app
   *[other] Le foto AVIF richiedono libheif con un decoder AV1 installato. Poi riavvia l'app
}
library-missing-codec-jxl = { $os ->
    [linux] Le foto JPEG XL richiedono libjxl. Su Fedora, installa libjxl; su Ubuntu e Debian, libjxl0.7 o libjxl0.11. Poi riavvia l'app
    [windows] Le foto JPEG XL richiedono libjxl. Installa la libreria JPEG XL per il tuo sistema operativo, ad esempio con Homebrew su macOS. Poi riavvia l'app
    [macos] Le foto JPEG XL richiedono libjxl. Installa la libreria JPEG XL per il tuo sistema operativo, ad esempio con Homebrew su macOS. Poi riavvia l'app
   *[other] Le foto JPEG XL richiedono libjxl. Installa la libreria JPEG XL per il tuo sistema operativo, ad esempio con Homebrew su macOS. Poi riavvia l'app
}
library-missing-codec-webp-decode = { $os ->
    [linux] Le foto WebP richiedono libwebp. Su Fedora, installa libwebp; su Ubuntu e Debian, libwebp7. Poi riavvia l'app
    [windows] Le foto WebP richiedono libwebp. Installa la libreria WebP per il tuo sistema operativo, ad esempio con Homebrew su macOS. Poi riavvia l'app
    [macos] Le foto WebP richiedono libwebp. Installa la libreria WebP per il tuo sistema operativo, ad esempio con Homebrew su macOS. Poi riavvia l'app
   *[other] Le foto WebP richiedono libwebp. Installa la libreria WebP per il tuo sistema operativo, ad esempio con Homebrew su macOS. Poi riavvia l'app
}
library-missing-codec-webp-export = { $os ->
    [linux] L'esportazione WebP richiede libwebp e libwebpmux. Su Fedora, installa libwebp; su Ubuntu e Debian, libwebp7 e libwebpmux3. Poi riavvia l'app
    [windows] L'esportazione WebP richiede libwebp e libwebpmux. Installa entrambe le librerie WebP per il tuo sistema operativo, ad esempio con Homebrew su macOS. Poi riavvia l'app
    [macos] L'esportazione WebP richiede libwebp e libwebpmux. Installa entrambe le librerie WebP per il tuo sistema operativo, ad esempio con Homebrew su macOS. Poi riavvia l'app
   *[other] L'esportazione WebP richiede libwebp e libwebpmux. Installa entrambe le librerie WebP per il tuo sistema operativo, ad esempio con Homebrew su macOS. Poi riavvia l'app
}
library-not-for-videos = Funziona solo con le foto. Fai doppio clic su un video per riprodurlo
library-back-to-grid = Torna alla griglia (Esc)
library-no-reference-photo = Nessuna foto di riferimento
library-loading = Caricamento…
library-reference = Riferimento
library-candidate = Candidata
library-previous-candidate = Candidata precedente (tasto freccia sinistra)
library-next-candidate = Candidata successiva (tasto freccia destra)
library-right-filename = Destra: { $filename }
library-no-photo-selected = Nessuna foto selezionata
library-back-to-grid-button = Torna alla griglia
library-previous-photo = Foto precedente (tasto freccia sinistra)
library-next-photo = Foto successiva (tasto freccia destra)
library-position-of = { $position } di { $total }
library-grid = Griglia
library-error-compare-preview = Impossibile aggiornare l'anteprima di confronto: { $technical-details }
library-error-preview-update = Impossibile aggiornare l'anteprima: { $technical-details }

# Library sidebar: places, folder and keyword trees, and their menus. Node
# names are user content and stay raw. { $shared } is "yes" or "no".
library-watch-folder = Sorveglia una cartella…
library-watch-folder-hint = Importa nuove foto appena compaiono in una cartella, ad esempio mentre scatti con una fotocamera collegata
library-find-similar = Trova foto simili…
library-find-similar-hint = Confronta l'aspetto delle foto mostrate ora, ad esempio per trovare copie più piccole. Legge ogni foto una volta, il che può richiedere molto tempo, ma niente cambia finché non decidi
library-all-photos = Tutte le foto
library-unsorted = In nessuna cartella
library-projects = Progetti
library-folders = Cartelle
library-keywords = Parole chiave
library-projects-empty = Crea un progetto per raggruppare un corpo di lavori.
library-folders-empty = Crea una cartella, poi trascinaci le foto.
library-keywords-empty = Seleziona foto per aggiungervi parole chiave.
library-project-settings-title = Impostazioni del progetto
library-default-develop-preset = Predefinito di sviluppo predefinito
library-default-develop-preset-hint = Applicato quando si apre una foto senza modifiche in questo progetto
library-export-preset = Predefinito di esportazione
library-export-preset-hint = Applicato quando si esportano foto di questo progetto
library-project-disk-folder = Cartella su disco
library-project-disk-folder-hint = Per i file di questo progetto, come nuove foto ed esportazioni. I file esistenti restano dove sono
library-project-disk-folder-none = Nessuna. Scegli una cartella o inseriscine il percorso
library-project-disk-folder-note = Contiene solo file. Modifiche, valutazioni e parole chiave restano nella libreria, quindi una copia della cartella non le contiene.
library-project-originals-name = Sottocartella per nuove foto
library-project-exports-name = Sottocartella per esportazioni
library-project-folder-used = Questa cartella appartiene al progetto «{ $project }», è dentro la sua cartella o la contiene. Scegliene un'altra.
library-project-folder-names = Le sottocartelle richiedono due nomi diversi senza caratteri come / o :
library-project-folder-missing = Questa cartella e quella che la contiene non esistono o il loro disco non è collegato.
library-project-folder-relative = Inserisci l'intero percorso della cartella.
library-project-folder-on-camera = Questa cartella è su una fotocamera o scheda di memoria. Scegliene una su questo computer o un altro disco.
library-project-folder-failed = Impossibile creare la cartella: { $technical-details }
library-project-folder-lost = La cartella di questo progetto non c'è. Il suo disco potrebbe non essere collegato. Se è stata spostata o rinominata, scegli il suo nuovo luogo e salva: le foto con lo stesso contenuto vengono ritrovate lì.
library-project-all-inside = Tutte le foto di questo progetto sono conservate al suo interno
library-project-elsewhere = { $count } di { $total } foto sono conservate altrove
library-show-them = Mostra
library-only-elsewhere = Sono mostrate solo le foto fuori dalla cartella su disco del progetto
library-show-all-again = Mostra tutte
library-status-already-in = Già in { $name }
library-status-added-to = { $count ->
    [one] { $count } foto aggiunta
   *[other] { $count } foto aggiunte
} a { $name }
library-delete-smart-folder-title = Eliminare la cartella intelligente { $name }?
library-delete-smart-folder-text = { $shared ->
    [yes] Tutte le foto restano nella libreria. Non viene più sincronizzata qui, ma resta nell'Hub e su altri computer. Puoi annullarlo finché non chiudi Lumenark.
   *[no] Tutte le foto restano nella libreria. Puoi annullarlo finché non chiudi Lumenark.
}
library-delete-folder-title = Eliminare la cartella { $name }?
library-delete-folder-text = { $shared ->
    [yes] Anche le sue sottocartelle vengono eliminate. Tutte le foto restano nella libreria. Non viene più sincronizzata qui, ma resta nell'Hub e su altri computer. Puoi annullarlo finché non chiudi Lumenark.
   *[no] Anche le sue sottocartelle vengono eliminate. Tutte le foto restano nella libreria. Puoi annullarlo finché non chiudi Lumenark.
}
library-delete-keyword-title = Eliminare la parola chiave { $name }?
library-delete-keyword-text = Viene rimossa da tutte le foto, insieme alle parole chiave al suo interno. Le foto restano nella libreria. Puoi annullarlo finché non chiudi Lumenark.
library-folders-hint = Le cartelle esistono solo in Lumenark. Una foto può trovarsi in più di una e il suo file non viene mai spostato
library-keywords-hint = Una foto con una parola chiave viene trovata anche dalle parole chiave intorno ad essa
library-header-menu-hint = Cambia ciò che è selezionato qui sotto
library-header-menu-disabled-hint = Seleziona prima qualcosa qui sotto
library-new-folder-hint = Nuova cartella
library-new-keyword-hint = Nuova parola chiave
library-shared-project-locked = Non puoi modificare questo progetto condiviso
library-shared-project-menu = Progetto condiviso…
library-invite-members = Invita e membri…
library-members = Membri…
library-sync-now = Sincronizza ora
library-stop-sharing = Interrompi condivisione…
library-leave = Abbandona…
library-share = Condividi…
library-edit-rule = Modifica regola
library-project-settings-menu = Impostazioni del progetto…
library-import-into-folder = Importa nella cartella…
library-new-subfolder = Nuova sottocartella
library-new-keyword-inside = Nuova parola chiave all'interno
library-move-to = Sposta in
library-top-level = Livello principale
library-merge-into = Unisci in
library-merge-into-hint = Sostituisci questa parola chiave con un'altra in tutte le foto
library-delete-menu = Elimina…
library-none-choice = — nessuno —

# Library filter bar and smart-folder rule editing. { $color } is a stable
# app-side key (the canonical catalog value), not translated data.
library-search-hint = Cerca
library-at-least = Almeno
library-flag-picks = Scelte
library-flag-none = Nessun contrassegno
library-flag-rejects = Scartate
library-flag-pick = Scegli
library-flag-reject = Scarta
library-date-from = Da
library-date-to = a
library-any-time = Qualsiasi data
library-last-days = Ultimi { $days } giorni
library-any-camera = Qualsiasi fotocamera
library-any-lens = Qualsiasi obiettivo
library-selected-cameras = { $count } fotocamere
library-selected-lenses = { $count } obiettivi
library-clear-filter = Cancella filtro
library-shown-selected = { $shown } di { $total } mostrate, { $selected } selezionate
library-select-all = Seleziona tutte
library-select-none = Deseleziona tutte
library-save-as-smart-folder = Salva come cartella intelligente
library-save-as-smart-folder-hint = Una cartella che contiene sempre le foto mostrate ora e le nuove che corrispondono
library-rule-of = Regola di { $name }:
library-rule-hint = Scegli una cartella o parola chiave a sinistra e un filtro qui sopra.
library-save-rule = Salva regola
library-save-rule-disabled-hint = Una cartella intelligente non può essere basata su un'altra cartella intelligente
library-match-all = Tutte
library-match-all-hint = Tutte le condizioni devono essere soddisfatte (AND)
library-match-any = Qualsiasi
library-match-any-hint = Basta che una condizione sia soddisfatta (OR)
library-photo-size-hint = Dimensione delle foto
library-second-window-hint = Mostra la foto selezionata in grande su un altro schermo
library-second-window = Seconda finestra
library-focus-mode-hint = Mostra solo la foto, senza pannelli
library-focus-mode = Modalità focus
library-select-photo-first = Seleziona prima una foto
library-compare = Confronta
library-compare-hint = Confronta due foto affiancate
library-loupe = Lente
library-loupe-hint = Mostra la foto selezionata in grande
library-grid-hint = Mostra foto piccole
library-date-hint = Anno-mese-giorno
library-color-label = { $color ->
    [red] Rosso
    [orange] Arancione
    [yellow] Giallo
    [green] Verde
    [blue] Blu
    [purple] Viola
   *[magenta] Magenta
}

# Library details panel. Keyword paths and file names are user content.
library-select-photo-hint = Seleziona una foto per valutarla o aggiungerla alle cartelle.
library-double-click-hint = Fai doppio clic su una foto per modificarla o su un video per riprodurlo.
library-edits-menu-button = Modifiche ⏷
library-folders-menu-button = Cartelle ⏷
library-shared-no-edit = Non puoi modificare alcune di queste foto di progetti condivisi.
library-suggest-keywords = Suggerisci parole chiave
library-suggest-keywords-hint = Lascia che l'IA trovi parole chiave per le foto selezionate
library-file-missing = Il file manca
library-file = File
library-jpeg = JPEG
library-taken = Scatto
library-size = Dimensione
# An example of a keyword below another one.
library-keyword-example-hint = Luoghi/Italia
library-keyword-remove-hint = { $path }{ "\u000A" }Clicca per rimuovere
library-keyword-removable = { $name } ✖
library-keyword-removable-count = { $name } ({ $count }) ✖
library-new-folder-button = + Nuova cartella
library-remove-from-folder = Rimuovi da questa cartella
library-remove-from-folder-hint = La foto resta nella libreria e nelle altre cartelle

# Library capture-time dialog. Dates, offsets, and zone names are raw values;
# EXIF and XMP are technical tokens.
library-capture-time-title = Cambia la data di scatto di { $count ->
    [one] { $count } foto
   *[other] { $count } foto
}
library-capture-time-originals-stay = I file originali restano invariati.
library-capture-time-local-unchanged = I valori locali di data e ora restano invariati.
library-unknown = Sconosciuto
library-new-utc-offset = Nuovo offset UTC: { $offset }
library-capture-time-restore-original = Ripristina il valore originale del file, compreso offset e fuso.
library-capture-time-offset-error = Inserisci un offset come +02:00 o -05:30, oppure lascialo vuoto
library-capture-time-exact-error = Inserisci data e ora come 2025-12-31 18:30:00
library-reset-to-original = Ripristina originale
library-move-by-amount = Sposta di una quantità
library-move-by-amount-hint = Ad esempio dopo un viaggio con il fuso orario sbagliato
library-later = Più tardi
library-earlier = Più presto
library-days = Giorni
library-hours = Ore
library-minutes = Minuti
library-seconds = Secondi
library-exact-time-of-photo = Inserisci l'ora esatta di una foto
library-exact-time-hint = Ad esempio di un orologio nella foto o da un'altra fotocamera
library-others-move-same = Le altre si spostano della stessa quantità.
library-year-month-day-hours-minutes = Anno-mese-giorno ore:minuti
library-change-utc-offset = Cambia l'offset UTC
library-change-utc-offset-hint = Ad esempio +02:00 o -05:30. I fusi con nome non vengono convertiti.
library-offset-empty-hint = Lascia vuoto quando l'offset è sconosciuto. Gli orari locali restano invariati.
library-same-offset-all = Lo stesso offset viene applicato a ogni foto selezionata.
library-previous-photo-hint = Foto precedente
library-next-photo-hint = Foto successiva
library-photo = Foto
library-now = Adesso
library-new = Nuovo
library-stays-as-it-is = Resta invariato
library-and-more = E altre { $count }
library-no-time-to-change = Senza un orario da cambiare, quindi restano invariate: { $count ->
    [one] { $count } foto
   *[other] { $count } foto
}
library-status-capture-time-changed = Data di scatto cambiata: { $count ->
    [one] { $count } foto
   *[other] { $count } foto
}
library-status-capture-time-offset-changed = Offset della data di scatto cambiato: { $count ->
    [one] { $count } foto
   *[other] { $count } foto
}
library-status-capture-time-reset = Data di scatto reimpostata: { $count ->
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
        [estimated] stimata dalla modifica del file
        [edited] modificata
       *[legacy] legacy
    }
    [offset-provenance] { $time } — { $offset }, { $provenance-kind ->
        [none] { "" }
        [exif] EXIF
        [xmp] XMP
        [estimated] stimata dalla modifica del file
        [edited] modificata
       *[legacy] legacy
    }
    [zone-provenance] { $time } — { $zone }, { $provenance-kind ->
        [none] { "" }
        [exif] EXIF
        [xmp] XMP
        [estimated] stimata dalla modifica del file
        [edited] modificata
       *[legacy] legacy
    }
   *[offset-zone-provenance] { $time } — { $offset }, { $zone }, { $provenance-kind ->
        [none] { "" }
        [exif] EXIF
        [xmp] XMP
        [estimated] stimata dalla modifica del file
        [edited] modificata
       *[legacy] legacy
    }
}

# Library comment thread. Author names and comment bodies are user content.
library-comments = Commenti
library-comments-multiple = I commenti si modificano una foto alla volta. Seleziona una foto per leggere e scrivere i suoi commenti.
library-comments-video = I video non hanno commenti in questa versione.
library-no-comments-yet = Nessun commento.
library-comment-signed-hint = I nuovi commenti sono firmati «{ $author }». Cambia il nome nelle impostazioni di Collaborazione.
library-write-comment = Scrivi un commento
library-delete-comment-question = Eliminare questo commento?
library-status-comment-added = Commento aggiunto
library-status-comment-saved = Commento salvato
library-status-comment-deleted = Commento eliminato

# Library description and custom-field editors. { $field } and { $name } are
# stable keys or raw user content; custom field labels are user content.
library-description-field = { $field ->
    [title] Titolo
    [caption] Didascalia
    [creator] Creatore
   *[copyright] Copyright
}
library-description-field-in-text = { $field ->
    [title] titolo
    [caption] didascalia
    [creator] creatore
   *[copyright] copyright
}
library-gps-location-in-text = posizione GPS
library-custom-field = Campo personalizzato
library-custom-field-in-text = «{ $name }»
library-remove-field-hint = Rimuovi { $field }
library-status-description-changed = { $field-kind ->
    [fixed] { $field ->
        [title] Titolo
        [caption] Didascalia
        [creator] Creatore
        [location] GPS
       *[copyright] Copyright
    }
    [custom] { $name }
   *[custom-missing] Campo personalizzato
} cambiato: { $count ->
    [one] { $count } foto
   *[other] { $count } foto
}
library-remove-field-question = Rimuovere { $field } di { $count ->
    [one] { $count } foto
   *[other] { $count } foto
}?
library-replace-field-question = Sostituire { $field } di { $count ->
    [one] { $count } foto
   *[other] { $count } foto
}?
library-description-question-text = Alcune ce l'hanno già.
library-fill-creator-copyright = Compila creatore e copyright
library-fill-creator-copyright-hint = Usa i testi delle impostazioni dove mancano
library-status-creator-copyright-changed = Creatore e copyright: { $count ->
    [one] { $count } foto modificata
   *[other] { $count } foto modificate
}
library-custom-fields-button = Campi personalizzati…
library-custom-fields-hint = Aggiungi campi per altre informazioni, come un cliente o un numero di lavoro
library-fill-in-menu = Compila ⏷
library-fill-in-hint = Usa un modello per i campi personalizzati senza valore
library-status-template-nothing = { $name }: non c'era nulla da compilare
library-status-template-changed = { $name }: { $count ->
    [one] { $count } foto modificata
   *[other] { $count } foto modificate
}
library-error-gps-location = Questa non è una posizione GPS: usa gradi come 48.505, 2.26
library-different-values = Valori diversi
library-location-hint = Come 48.505, 2.26
library-error-find-photos-without-metadata = Impossibile trovare foto senza metadati: { $technical-details }
library-error-read-photos-metadata = Impossibile leggere i metadati delle foto: { $technical-details }
library-template-added-hint = Aggiunto alle foto importate che non hanno creatore o copyright.
library-your-name-hint = Il tuo nome
library-copyright-hint = © { "{year}" } Il tuo nome
library-year-hint = { "{year}" } è l'anno in cui è stata scattata una foto.

# Library photo merging. { $kind } and { $projection } are stable app-side
# keys; file names are raw values.
library-merge-to-hdr = Unisci in HDR…
library-merge-to-hdr-hint = Crea una foto da foto RAW della stessa scena con esposizioni diverse. Ha dettagli nelle parti chiare e scure e può essere modificata come una foto RAW
library-merge-to-panorama = Unisci in panorama…
library-merge-to-panorama-hint = Crea un'ampia foto da foto RAW sovrapposte. Può essere modificata come una foto RAW
library-status-merge-wait = Attendi che le altre foto siano unite
library-status-merge-select-two = Seleziona almeno due foto diverse
library-merge-title = Unisci { $count ->
    [one] { $count } foto
   *[other] { $count } foto
} in { $kind ->
    [hdr] HDR
   *[panorama] un panorama
}
library-merge-saved-as = Viene salvata come file DNG accanto alle foto. Quelle restano invariate.
library-merge-problem-raw-only = Solo le foto RAW possono essere unite
library-merge-problem-too-many = Seleziona al massimo { $max } foto
library-merge-problem-cameras = Le foto provengono da fotocamere diverse
library-status-merging = Unione delle foto…
library-status-merging-stopped = L'unione è stata interrotta
library-error-merge = Impossibile unire le foto: { $technical-details }
library-merge-progress = Unione delle foto
library-hdr-description = La nuova foto assomiglia a quella con l'esposizione media, ma conserva dettagli nelle parti chiare e scure. In Sviluppo, abbassa Esposizione e aumenta Ombre per mostrarli.
library-hdr-align = Allinea foto
library-hdr-align-hint = Per foto scattate senza treppiede
library-hdr-remove-movement = Rimuovi movimento
library-hdr-remove-movement-hint = Usa solo una foto dove qualcosa si è mosso, ad esempio persone o foglie
library-panorama-description = Le foto devono sovrapporsi, meglio di un terzo, ed essere scattate dallo stesso punto. Il loro ordine non conta.
library-projection = Proiezione
library-projection-name = { $projection ->
    [automatic] Automatica
    [perspective] Prospettica
    [cylinder] Cilindrica
   *[sphere] Sferica
}
library-projection-hint = { $projection ->
    [automatic] Sceglie la proiezione in base a quanto mostrano le foto
    [perspective] Tutte le linee rette restano dritte. Per viste strette
    [cylinder] Le linee verticali restano dritte. Per viste ampie
   *[sphere] Per viste ampie e alte, fino a tutto intorno
}
library-panorama-crop = Ritaglia bordi vuoti
library-panorama-crop-hint = I bordi di un panorama non sono dritti. Senza questa opzione, le parti intorno sono nere
library-status-merged = Unione in { $name }{ $not-aligned-kind ->
    [zero] { "" }
   *[nonzero] { ". " }{ $not-aligned ->
        [one] { $not-aligned } foto non è stata allineata
       *[other] { $not-aligned } foto non sono state allineate
    }
}

# Library missing-file search. Paths and reasons are raw values. { $state } is
# "stopped" or "finished"; the *-kind arguments are "zero" or "nonzero".
library-find-missing-file = Trova file mancante…
library-find-missing-file-hint = Scegli dove si trova ora il file. Vengono trovate anche altre foto mancanti spostate nello stesso modo
library-search-folder-button = Cerca in una cartella i file mancanti…
library-search-folder-hint = Cerca tutti i file mancanti della libreria in una cartella e nelle sue sottocartelle, per nome e contenuto
library-missing-files = File mancanti: { $count }
library-missing-files-hint = I loro file sono stati spostati, rinominati o eliminati, oppure il disco non è collegato
library-show-only-these = Mostra solo queste
library-status-wait-search-import = Attendi che la ricerca o l'importazione corrente sia terminata
library-status-looking-for-missing = Ricerca di file mancanti…
library-error-check-files = Impossibile controllare i file: { $technical-details }
library-error-no-file-found = Nessun file è stato ritrovato: { $technical-details }
library-stop-search = Interrompi ricerca
library-progress-of = { $done } di { $total }
library-status-search-result = { $state ->
    [stopped] Ricerca interrotta
   *[finished] Ricerca terminata
}: { $found ->
    [one] { $found } foto ritrovata
   *[other] { $found } foto ritrovate
}{ $companions-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $companions } JPEG di foto RAW
}{ $missing-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $missing } ancora mancanti
}{ $failed-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $failed } non lette
}{ $details-kind ->
    [zero] { "" }
   *[nonzero] { ": " }{ $technical-details }
}
library-find-file-dialog-title = Trova { $name }
library-search-folder-dialog-title = Cerca in una cartella i file mancanti

# Library RAW+JPEG pairs.
library-combine-pairs = Combina RAW e JPEG
library-combine-pairs-hint = Le foto RAW e JPEG o HEIC selezionate con lo stesso nome diventano una sola foto, se sono nella stessa cartella o sono state scattate nello stesso momento. I file restano dove sono
library-separate-pairs = Separa RAW e JPEG
library-separate-pairs-hint = Il JPEG diventa una foto a sé, con gli stessi metadati ma senza modifiche
library-error-find-pairs = Impossibile trovare coppie RAW e JPEG: { $technical-details }
library-status-pairs-not-combined-copies = Non combinate, perché il JPEG ha copie virtuali. Rimuovile prima
library-status-pairs-none-selected = Nessuna foto RAW e JPEG con lo stesso nome è selezionata
library-status-pairs-combined = RAW e JPEG combinati: { $count ->
    [one] { $count } foto
   *[other] { $count } foto
}
library-error-combine-pairs = Impossibile combinare RAW e JPEG: { $technical-details }
library-pair-question-title = Combinare RAW e JPEG di { $count ->
    [one] { $count } foto
   *[other] { $count } foto
}?
library-pair-question-text = La foto RAW e quella JPEG hanno valutazioni, etichette, contrassegni o testi diversi, oppure il JPEG ha modifiche. Quali vuoi conservare? Parole chiave e cartelle di entrambe vengono conservate.
action-combine = Combina
library-pair-raw-choice = Quelle della foto RAW
library-pair-raw-hint = Le modifiche della foto JPEG vengono eliminate. Non si può annullare.
library-pair-jpeg-choice = Quelle della foto JPEG
library-pair-jpeg-hint = Se ha modifiche, queste sostituiscono quelle della foto RAW, che restano nella cronologia. Possono apparire diverse su una foto RAW.
library-error-separate-pairs = Impossibile separare RAW e JPEG: { $technical-details }
library-status-pairs-separated = RAW e JPEG separati: { $count ->
    [one] { $count } foto
   *[other] { $count } foto
}{ $failed-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $failed } non riuscite
}{ $details-kind ->
    [zero] { "" }
   *[nonzero] { ": " }{ $technical-details }
}

# Library similar-photo search and review. { $state } is "stopped", "no-new",
# "none", or "found"; { $choice } is "skip", "replace", or "keep-both"; the
# *-kind and sep-* arguments are stable app-side keys.
library-status-looking-for-similar = Ricerca di foto simili…
library-error-find-similar = Impossibile trovare foto simili: { $technical-details }
library-similar-photos-button = Foto simili: { $count ->
    [one] { $count } gruppo
   *[other] { $count } gruppi
}…
library-show-kept-button = Mostra { $count ->
    [one] { $count } foto conservata prima
   *[other] { $count } foto conservate prima
}…
library-show-kept-hint = Decidi di nuovo sulle foto simili che volevi conservare
library-similar-stop-hint = Le foto già confrontate non vengono lette di nuovo la prossima volta
library-similar-progress-hint = Ricerca di foto simili
library-status-similar-found = { $state ->
    [stopped] Ricerca di foto simili interrotta. La prossima continua da lì
    [no-new] Nessuna nuova foto simile tra { $count ->
        [one] { $count } foto
       *[other] { $count } foto
    }
    [none] Nessuna foto simile tra { $count ->
        [one] { $count } foto
       *[other] { $count } foto
    }
   *[found] { $groups ->
        [one] { $groups } gruppo
       *[other] { $groups } gruppi
    } di foto simili tra { $count ->
        [one] { $count } foto
       *[other] { $count } foto
    }
}{ $kept-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $kept } conservate prima
}{ $left-out-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $left-out } non confrontabili
}
library-similar-choice-name = { $choice ->
    [skip] Rimuovi
    [replace] Sostituisci
   *[keep-both] Conserva entrambe
}
library-similar-choice-description = { $choice ->
    [skip] Conserva solo la foto a sinistra
    [replace] File della foto a destra, modifiche di quella a sinistra
   *[keep-both] Entrambe restano e non vengono più trovate insieme
}
library-similar-choice-key-hint = { $choice ->
    [skip] La foto a destra viene rimossa dalla libreria quando la applichi.
    [replace] La foto a sinistra conserva tutto tranne il suo file. La voce a destra viene rimossa con le sue modifiche. Il file precedente resta su disco.
   *[keep-both] Finché una delle due non riceve un altro file.
} Anche il tasto { $number }
library-similar-choice-disabled-hint = Un file RAW e un altro formato non possono sostituirsi a vicenda, e nemmeno foto costituite da un file RAW e uno JPEG
library-similar-kept-before = Conservata prima
library-similar-undecided = Non decisa
library-similar-stays = Resta
library-similar-similar = Simile
library-similar-better-hint = Resta al posto della foto a sinistra e decidi più tardi su quella
library-similar-remove-rest = Rimuovi le restanti
library-similar-remove-rest-hint = Rimuove tutte le foto di questo gruppo su cui non hai deciso. Niente accade prima che applichi le tue scelte
library-similar-measuring = Confronto della nitidezza…
library-similar-undecided-count = { $count } non decise
library-similar-apply = Applica scelte
library-similar-apply-confirm = Applica scelte…
library-similar-apply-disabled-hint = Non ci sono ancora scelte. Le foto non decise restano
library-similar-decisions-summary = Rimuovi: { $removed } · Sostituisci: { $replaced } · Conserva: { $kept }
library-status-similar-applied = Foto simili: { $replaced-kind ->
    [zero] { "" }
   *[nonzero] { $replaced } sostituite
}{ $removed-kind ->
    [zero] { "" }
   *[nonzero] { $sep-removed ->
        [yes] { ", " }
       *[no] { "" }
    }{ $removed } rimosse
}{ $kept-kind ->
    [zero] { "" }
   *[nonzero] { $sep-kept ->
        [yes] { ", " }
       *[no] { "" }
    }{ $kept } conservate
}
library-similar-question-text = { $replaced-kind ->
    [zero] { "" }
   *[nonzero] { $replaced ->
        [one] { $replaced } foto userà un altro file e conserverà le modifiche.
       *[other] { $replaced } foto useranno un altro file e conserveranno le modifiche.
    }
}{ $removed-kind ->
    [zero] { "" }
   *[nonzero] { $sep-removed ->
        [yes] { " " }
       *[no] { "" }
    }{ $removed ->
        [one] { $removed } foto verrà rimossa, con copie virtuali, modifiche, valutazioni e parole chiave.
       *[other] { $removed } foto verranno rimosse, con copie virtuali, modifiche, valutazioni e parole chiave.
    }
}{ $kept-kind ->
    [zero] { "" }
   *[nonzero] { $sep-kept ->
        [yes] { " " }
       *[no] { "" }
    }{ $kept ->
        [one] { $kept } foto verrà conservata e non sarà più trovata come simile.
       *[other] { $kept } foto verranno conservate e non saranno più trovate come simili.
    }
}
library-similar-close-question = Chiudere senza applicare { $count ->
    [one] { $count } scelta
   *[other] { $count } scelte
}?
library-similar-close-text = Tutte le foto restano invariate.
action-close = Chiudi
library-similar-apply-question = Applicare { $count ->
    [one] { $count } scelta
   *[other] { $count } scelte
}?
action-apply = Applica
library-similar-undo-hint = Puoi annullarlo finché non chiudi Lumenark.
library-similar-undo-hover-hint = Puoi annullarlo finché non chiudi Lumenark
library-similar-show-kept-button = Mostra { $count } conservate prima…
library-similar-show-kept-hint = Cerca di nuovo, con le foto simili che volevi conservare
library-similar-keep-files = Conserva i file rimossi su disco
library-similar-trash-files = Sposta i file rimossi nel cestino
library-similar-trash-warning = ⚠ Originali, sidecar XMP e file JPEG delle foto RAW lasciano le loro cartelle. Non puoi annullarlo e nemmeno le modifiche precedenti della libreria potranno essere annulate dopo
library-status-similar-wait-loaded = Attendi che entrambe le foto siano caricate, poi riprova
library-error-similar-save-edits = Niente è cambiato, perché non è stato possibile salvare le modifiche: { $technical-details }
library-similar-all-photos = Tutte le foto
library-similar-all-photos-hint = Torna a tutte le foto (Esc)
library-similar-group-of = Gruppo { $group } di { $groups }, { $count ->
    [one] { $count } foto
   *[other] { $count } foto
}
library-similar-identical = I file sono identici
library-similar-look-alike = Sembrano simili. Può essere una copia o un'altra foto dello stesso soggetto
library-similar-not-compared = Non confrontate: { $count ->
    [one] { $count } foto
   *[other] { $count } foto
}
library-similar-missing-files = File mancanti: { $count }
library-similar-not-read = Non lette
library-similar-apply-first = Applica prima le tue scelte
library-similar-video = Video

# Library undo and redo. { $step } is the stable LibraryStepKind key; { $verb } and
# { $travel } are the stable keys "undo" or "redo".
library-undo = Annulla
library-redo = Ripeti
library-undo-hint = { $travel ->
    [undo] Annulla
   *[redo] Ripeti
}: { $step ->
    [add-to-folder] Aggiunta a una cartella
    [remove-from-folder] Rimozione da una cartella
    [create-folder] Creazione di una cartella
    [create-smart-folder] Creazione di una cartella intelligente
    [create-project] Creazione di un progetto
    [project-settings] Impostazioni del progetto
    [change-smart-folder] Modifica di una cartella intelligente
    [move-folder] Spostamento di una cartella
    [rename-folder] Rinomina di una cartella
    [delete-folder] Eliminazione di una cartella
    [add-keyword] Aggiunta di una parola chiave
    [create-keyword] Creazione di una parola chiave
    [remove-keyword] Rimozione di una parola chiave
    [rename-keyword] Rinomina di una parola chiave
    [move-keyword] Spostamento di una parola chiave
    [merge-keywords] Unione di parole chiave
    [delete-keyword] Eliminazione di una parola chiave
    [custom-field] Campo personalizzato
    [metadata-template] Modello di metadati
    [remove-from-library] Rimozione dalla libreria
    [resolve-similar] Decisione sulle foto simili
    [rating] Valutazione
    [label] Etichetta
    [flag] Contrassegno
    [title] Titolo
    [caption] Didascalia
    [creator] Creatore
    [copyright] Copyright
    [location] Posizione
    [creator-and-copyright] Creatore e copyright
    [capture-time] Data di scatto
    [capture-time-offset] Offset della data di scatto
    [import] Importazione
   *[reset-capture-time] Reimpostazione data di scatto
}
library-nothing-to-undo = { $travel ->
    [undo] Niente da annullare
   *[redo] Niente da ripetere
}
library-status-nothing-to-travel = { $travel ->
    [undo] Niente da annullare nella libreria
   *[redo] Niente da ripetere nella libreria
}
library-status-travel = { $verb ->
    [undo] Annullato
   *[redo] Ripetuto
}: { $step ->
    [add-to-folder] Aggiunta a una cartella
    [remove-from-folder] Rimozione da una cartella
    [create-folder] Creazione di una cartella
    [create-smart-folder] Creazione di una cartella intelligente
    [create-project] Creazione di un progetto
    [project-settings] Impostazioni del progetto
    [change-smart-folder] Modifica di una cartella intelligente
    [move-folder] Spostamento di una cartella
    [rename-folder] Rinomina di una cartella
    [delete-folder] Eliminazione di una cartella
    [add-keyword] Aggiunta di una parola chiave
    [create-keyword] Creazione di una parola chiave
    [remove-keyword] Rimozione di una parola chiave
    [rename-keyword] Rinomina di una parola chiave
    [move-keyword] Spostamento di una parola chiave
    [merge-keywords] Unione di parole chiave
    [delete-keyword] Eliminazione di una parola chiave
    [custom-field] Campo personalizzato
    [metadata-template] Modello di metadati
    [remove-from-library] Rimozione dalla libreria
    [resolve-similar] Decisione sulle foto simili
    [rating] Valutazione
    [label] Etichetta
    [flag] Contrassegno
    [title] Titolo
    [caption] Didascalia
    [creator] Creatore
    [copyright] Copyright
    [location] Posizione
    [creator-and-copyright] Creatore e copyright
    [capture-time] Data di scatto
    [capture-time-offset] Offset della data di scatto
    [import] Importazione
   *[reset-capture-time] Reimpostazione data di scatto
}{ $count-kind ->
    [nodes] { "" }
    [nothing] { ", " }niente altro da cambiare
   *[count] { ", " }{ $count ->
        [one] { $count } foto
       *[other] { $count } foto
    }
}

# Library removal and trash. Paths and reasons are raw values. { $note-kind } is
# "zero", "told", or "told-and-deleted".
library-undo-import-question = Annullare l'importazione di { $count ->
    [one] { $count } foto
   *[other] { $count } foto
}?
library-undo-import-text = Vengono rimosse dalla libreria, con tutto ciò che hai cambiato dall'importazione. I loro file restano su disco e le foto che la libreria aveva prima restano invariate. Ripeti riporta tutto indietro, finché non cambi altro nella libreria o chiudi Lumenark.{ $note-kind ->
    [zero] { "" }
    [told] { " " }Anche gli altri con un progetto condiviso vengono avvisati e i loro file restano.
   *[told-and-deleted] { " " }Anche gli altri con il progetto condiviso vengono avvisati e i file che hanno ricevuto vanno nel loro cestino.
}
library-undo-import-confirm = Annulla importazione
library-undo-import-decline = Conserva le foto
library-remove-question = Rimuovere { $count ->
    [one] { $count } foto
   *[other] { $count } foto
} dalla libreria?
library-remove-text = Le loro modifiche, valutazioni e parole chiave vengono eliminate. Puoi annullarlo finché non chiudi Lumenark. I file restano su disco. Per nascondere le foto solo qui, rimuovile invece dalla cartella.{ $note-kind ->
    [zero] { "" }
    [told] { " " }Anche gli altri con un progetto condiviso vengono avvisati e i loro file restano.
   *[told-and-deleted] { " " }Anche gli altri con il progetto condiviso vengono avvisati e i file che hanno ricevuto vanno nel loro cestino.
}
library-remove-confirm = Rimuovi dalla libreria
library-status-removed-from-library = { $count ->
    [one] Rimossa { $count } foto dalla libreria
   *[other] Rimosse { $count } foto dalla libreria
}
library-error-save-edits = Impossibile salvare le modifiche: { $technical-details }
library-trash-question = Spostare { $count ->
    [one] { $count } foto
   *[other] { $count } foto
} nel cestino?
library-trash-text = Le foto originali, i sidecar XMP esistenti (entrambe le convenzioni di denominazione) e i file abbinati RAW+JPEG con i loro sidecar verranno spostati nel cestino del sistema operativo, non cancellati definitivamente. Dopo lo spostamento riuscito di tutti i file di una foto, le sue voci di catalogo, modifiche, valutazioni e parole chiave vengono rimosse. Gli originali condivisi con copie virtuali non selezionate vengono saltati. Se importazioni, cartelle sorvegliate, esportazioni, scrittura di sidecar o caricamenti di foto sono attivi, Lumenark chiede di attendere e riprovare. Lumenark non può annullare questa azione e cancella la cronologia annulla/ripeti della libreria. Se un file non riesce, i file precedenti potrebbero essere già nel cestino; il rapporto li elenca. Recupera tramite il sistema operativo e reimporta{ $note-kind ->
    [zero] { "" }
    [told] { " " }Anche gli altri con un progetto condiviso vengono avvisati e i loro file restano.
   *[told-and-deleted] { " " }Anche gli altri con il progetto condiviso vengono avvisati e i file che hanno ricevuto vanno nel loro cestino.
}
action-move-to-trash = Sposta nel cestino
library-trash-warning = ⚠ I file lasciano le cartelle attuali. È separato dalla rimozione solo dal catalogo
library-error-trash-save-edits = I file non sono stati spostati perché non è stato possibile salvare le modifiche: { $technical-details }
library-error-files-not-moved-busy = I file non sono stati spostati: attendi che importazioni, cartelle sorvegliate, esportazioni, scrittura di sidecar e caricamenti di foto terminino, poi riprova
library-status-trash = { $removed-kind ->
    [zero] Nessuna foto rimossa dalla libreria
   *[nonzero] { $removed ->
        [one] Spostata { $removed } foto nel cestino
       *[other] Spostate { $removed } foto nel cestino
    }
}{ $failed-kind ->
    [zero] { " (" }{ $files } file{ ")" }
   *[nonzero] { "; " }{ $failed ->
        [one] { $failed } foto non riuscita
       *[other] { $failed } foto non riuscite
    }
}{ $details-kind ->
    [zero] { "" }
   *[nonzero] { ": " }{ $problem-kind ->
        [refresh-failed] File spostati, ma aggiornamento della libreria non riuscito: { $technical-details }
        [recheck-photo-failed] Impossibile ricontrollare la foto prima dell'elaborazione: { $technical-details }
        [changed-before-processing] Il catalogo o i file sono cambiati prima dell'elaborazione. Le sue voci sono state conservate; riprova l'azione del cestino
        [catalog-changed-during-move] Il catalogo è cambiato durante lo spostamento dei file. Le sue voci sono state conservate; nessun altro file è stato spostato
        [recheck-catalog-failed] Impossibile ricontrollare il catalogo durante lo spostamento dei file: { $technical-details }. Le sue voci sono state conservate; nessun altro file è stato spostato
        [move-failed] Impossibile spostare { $problem-path } nel cestino: { $technical-details }
        [catalog-changed-retry] Il catalogo è cambiato durante lo spostamento dei file. Le sue voci sono state conservate; riprova l'azione del cestino
        [catalog-remove-failed] File spostati nel cestino, ma rimozione delle voci del catalogo non riuscita: { $technical-details }
        [same-file-as-companion] L'originale e il suo file abbinato sono lo stesso file
        [compare-companion-failed] Impossibile confrontare l'originale e il suo file abbinato: { $technical-details }
        [inspect-sidecars-failed] Impossibile ispezionare i sidecar per { $problem-path }: { $technical-details }
        [sidecar-cataloged-as-photo] Il sidecar { $problem-path } è anche catalogato come foto { $problem-other }
        [check-sidecar-cataloged-failed] Impossibile verificare se il sidecar { $problem-path } è catalogato: { $technical-details }
        [check-sidecar-ownership-failed] Impossibile verificare l'appartenenza del sidecar per { $problem-path }: { $technical-details }
        [sidecar-shared] Il sidecar { $problem-path } è usato anche da { $problem-other }; seleziona ogni foto che lo condivide
        [file-shared] { $problem-path } è usato anche da { $problem-other } (ID catalogo { $problem-catalog-id }). Seleziona ogni copia virtuale e riferimento prima di spostarlo nel cestino
        [not-regular-file] { $problem-path } non è un file regolare
        [file-missing] { $problem-path } manca
        [file-inaccessible] Impossibile accedere a { $problem-path }: { $technical-details }
        [check-shared-failed] Impossibile verificare se { $problem-path } è condiviso: { $technical-details }
        [duplicate-path-in-plan] { $problem-path } ha più di un percorso nel piano di eliminazione; nessun file è stato spostato per le unità interessate
        [same-file-check-failed] Impossibile verificare se { $problem-path } e { $problem-other } sono lo stesso file: { $technical-details }; nessun file è stato spostato per le unità interessate
       *[raw] { $technical-details }
    }
}
library-trash-report-title = ⚠ L'azione del cestino richiede attenzione
library-trash-report-text = Le foto non riuscite restano nella libreria. I file già spostati sono nel cestino del sistema operativo e Lumenark non può annullarlo
library-trash-failure = { $path }{ "\u000A" }Dettagli tecnici: { $problem-kind ->
    [refresh-failed] File spostati, ma aggiornamento della libreria non riuscito: { $technical-details }
    [recheck-photo-failed] Impossibile ricontrollare la foto prima dell'elaborazione: { $technical-details }
    [changed-before-processing] Il catalogo o i file sono cambiati prima dell'elaborazione. Le sue voci sono state conservate; riprova l'azione del cestino
    [catalog-changed-during-move] Il catalogo è cambiato durante lo spostamento dei file. Le sue voci sono state conservate; nessun altro file è stato spostato
    [recheck-catalog-failed] Impossibile ricontrollare il catalogo durante lo spostamento dei file: { $technical-details }. Le sue voci sono state conservate; nessun altro file è stato spostato
    [move-failed] Impossibile spostare { $problem-path } nel cestino: { $technical-details }
    [catalog-changed-retry] Il catalogo è cambiato durante lo spostamento dei file. Le sue voci sono state conservate; riprova l'azione del cestino
    [catalog-remove-failed] File spostati nel cestino, ma rimozione delle voci del catalogo non riuscita: { $technical-details }
    [same-file-as-companion] L'originale e il suo file abbinato sono lo stesso file
    [compare-companion-failed] Impossibile confrontare l'originale e il suo file abbinato: { $technical-details }
    [inspect-sidecars-failed] Impossibile ispezionare i sidecar per { $problem-path }: { $technical-details }
    [sidecar-cataloged-as-photo] Il sidecar { $problem-path } è anche catalogato come foto { $problem-other }
    [check-sidecar-cataloged-failed] Impossibile verificare se il sidecar { $problem-path } è catalogato: { $technical-details }
    [check-sidecar-ownership-failed] Impossibile verificare l'appartenenza del sidecar per { $problem-path }: { $technical-details }
    [sidecar-shared] Il sidecar { $problem-path } è usato anche da { $problem-other }; seleziona ogni foto che lo condivide
    [file-shared] { $problem-path } è usato anche da { $problem-other } (ID catalogo { $problem-catalog-id }). Seleziona ogni copia virtuale e riferimento prima di spostarlo nel cestino
    [not-regular-file] { $problem-path } non è un file regolare
    [file-missing] { $problem-path } manca
    [file-inaccessible] Impossibile accedere a { $problem-path }: { $technical-details }
    [check-shared-failed] Impossibile verificare se { $problem-path } è condiviso: { $technical-details }
    [duplicate-path-in-plan] { $problem-path } ha più di un percorso nel piano di eliminazione; nessun file è stato spostato per le unità interessate
    [same-file-check-failed] Impossibile verificare se { $problem-path } e { $problem-other } sono lo stesso file: { $technical-details }; nessun file è stato spostato per le unità interessate
   *[raw] { $technical-details }
}{ $moved-kind ->
    [zero] { "" }
   *[nonzero] { "\u000A" }Già spostati nel cestino:{ $moved }
}
library-trash-see-report = Vedi il rapporto
# problem-kind is a stable TrashProblem key; problem-path, problem-other, and
# problem-catalog-id are raw payloads; technical-details is the raw OS or
# service diagnostic. The "Technical details: " prefix matches the previous
# TechnicalDetails wrapper used at the refresh-error display site.
trash-problem-text = Dettagli tecnici: { $problem-kind ->
    [refresh-failed] File spostati, ma aggiornamento della libreria non riuscito: { $technical-details }
    [recheck-photo-failed] Impossibile ricontrollare la foto prima dell'elaborazione: { $technical-details }
    [changed-before-processing] Il catalogo o i file sono cambiati prima dell'elaborazione. Le sue voci sono state conservate; riprova l'azione del cestino
    [catalog-changed-during-move] Il catalogo è cambiato durante lo spostamento dei file. Le sue voci sono state conservate; nessun altro file è stato spostato
    [recheck-catalog-failed] Impossibile ricontrollare il catalogo durante lo spostamento dei file: { $technical-details }. Le sue voci sono state conservate; nessun altro file è stato spostato
    [move-failed] Impossibile spostare { $problem-path } nel cestino: { $technical-details }
    [catalog-changed-retry] Il catalogo è cambiato durante lo spostamento dei file. Le sue voci sono state conservate; riprova l'azione del cestino
    [catalog-remove-failed] File spostati nel cestino, ma rimozione delle voci del catalogo non riuscita: { $technical-details }
    [same-file-as-companion] L'originale e il suo file abbinato sono lo stesso file
    [compare-companion-failed] Impossibile confrontare l'originale e il suo file abbinato: { $technical-details }
    [inspect-sidecars-failed] Impossibile ispezionare i sidecar per { $problem-path }: { $technical-details }
    [sidecar-cataloged-as-photo] Il sidecar { $problem-path } è anche catalogato come foto { $problem-other }
    [check-sidecar-cataloged-failed] Impossibile verificare se il sidecar { $problem-path } è catalogato: { $technical-details }
    [check-sidecar-ownership-failed] Impossibile verificare l'appartenenza del sidecar per { $problem-path }: { $technical-details }
    [sidecar-shared] Il sidecar { $problem-path } è usato anche da { $problem-other }; seleziona ogni foto che lo condivide
    [file-shared] { $problem-path } è usato anche da { $problem-other } (ID catalogo { $problem-catalog-id }). Seleziona ogni copia virtuale e riferimento prima di spostarlo nel cestino
    [not-regular-file] { $problem-path } non è un file regolare
    [file-missing] { $problem-path } manca
    [file-inaccessible] Impossibile accedere a { $problem-path }: { $technical-details }
    [check-shared-failed] Impossibile verificare se { $problem-path } è condiviso: { $technical-details }
    [duplicate-path-in-plan] { $problem-path } ha più di un percorso nel piano di eliminazione; nessun file è stato spostato per le unità interessate
    [same-file-check-failed] Impossibile verificare se { $problem-path } e { $problem-other } sono lo stesso file: { $technical-details }; nessun file è stato spostato per le unità interessate
   *[raw] { $technical-details }
}

# Library sidecar writing and re-import. Paths, property names, values, and
# reasons are raw. The *-kind arguments are "zero" or "nonzero".
library-save-sidecars = Salva modifiche e metadati nel sidecar
library-save-sidecars-hint = Crea o aggiorna un file XMP accanto a ogni foto. Altre applicazioni possono leggervi valutazioni, parole chiave, titoli e altro. Le modifiche sono incluse, ma solo Lumenark le comprende
library-reimport-sidecars = Reimporta metadati da sidecar…
library-error-find-sidecar-changes = Impossibile trovare modifiche per i sidecar: { $technical-details }
library-error-write-sidecars = Impossibile scrivere i sidecar: { $technical-details }
library-status-sidecars-not-written = { $count ->
    [one] { $count } sidecar non scritto, vedi le impostazioni
   *[other] { $count } sidecar non scritti, vedi le impostazioni
}{ $details-kind ->
    [zero] { "" }
   *[nonzero] { ": " }{ $technical-details }
}
library-status-sidecars-unread = { $count ->
    [one] { $count } sidecar con altri metadati non sovrascritto, vedi le impostazioni
   *[other] { $count } sidecar con altri metadati non sovrascritti, vedi le impostazioni
}
library-error-sidecars-save-edits = Sidecar non salvati, perché non è stato possibile salvare le modifiche: { $technical-details }
library-status-saving-sidecars = Salvataggio dei sidecar…
library-error-save-sidecars = Impossibile salvare i sidecar: { $technical-details }
library-status-sidecars-saved = Sidecar: { $saved } salvati{ $empty-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $empty } senza nulla da salvare
}{ $copies-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $copies } non salvati, perché le copie virtuali non hanno sidecar
}{ $unread-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $unread } con altri metadati non sovrascritti
}{ $failed-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $failed } non riusciti
}{ $details-kind ->
    [zero] { "" }
   *[nonzero] { ": " }{ $technical-details }
}
library-overwrite-question = Sovrascrivere i sidecar di { $count ->
    [one] { $count } foto
   *[other] { $count } foto
}?
library-overwrite-text = Questi file contengono valutazioni, parole chiave, titoli o modifiche che non sono nella libreria. Quei valori standard possono andare persi se sovrascrivi i file. Per conservarli, annulla e reimporta prima i metadati. Le modifiche di altre applicazioni restano nei file. Commenti sconosciuti o più recenti bloccano ancora la sovrascrittura; reimportali esplicitamente così le conversazioni possono essere unite.
action-overwrite = Sovrascrivi
library-error-overwrite-sidecars = Impossibile sovrascrivere i sidecar: { $technical-details }
library-overwrite-sidecars-question = Sovrascrivere i sidecar?
library-overwrite-sidecars-text = Valutazioni, parole chiave, titoli e altri valori standard che esistono solo in questi file possono andare persi. Le modifiche di altre applicazioni restano nei file. Commenti sconosciuti o più recenti bloccano ancora la sovrascrittura e richiedono una reimportazione esplicita così le conversazioni possono essere unite.
library-reimport-question = Reimportare i metadati dai sidecar?
library-reimport-text = I metadati standard nella libreria, come valutazioni e parole chiave, vengono sostituiti con quelli nei sidecar XMP. Non si può annullare. Le modifiche vengono sostituite solo se le ha scritte Lumenark e restano nella cronologia. I commenti vengono uniti per ID stabile e revisione invece di essere sostituiti; le buste di commenti illeggibili vengono segnalate e non importate parzialmente.
action-reimport = Reimporta
library-reimport-preview-question = Reimportare { $count ->
    [one] { $count } foto
   *[other] { $count } foto
}?
library-reimport-preview-text = Metadati standard e personalizzati vengono sostituiti da questa reimportazione. I commenti vengono uniti per ID stabile e revisione, quindi le voci uniche di ciascun lato sopravvivono; una busta illeggibile viene segnalata senza importare parzialmente le sue voci. Rivedi le mappature di sviluppo esterne e tutti i problemi di compatibilità. Le mappature esterne confermate cambiano solo i relativi controlli globali; le modifiche di sviluppo non correlate e gli XMP esterni vengono preservati.
library-error-preview-reimport = Impossibile visualizzare l'anteprima della reimportazione: { $technical-details }
library-error-reimport = Impossibile reimportare i metadati: { $technical-details }
library-status-reimport = Metadati: { $replaced } reimportati{ $without-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $without } senza sidecar
}{ $orphaned-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $orphaned } senza modifiche, che appartengono a una copia rimossa
}{ $developed-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $developed } mappature di sviluppo esterne
}{ $comments-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $comments } con commenti non importati
}{ $failed-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $failed } non riusciti
}{ $details-kind ->
    [zero] { "" }
   *[nonzero] { ": " }{ $technical-details }
}
library-sidecar-native-graph = Il grafo nativo di Lumenark ha la precedenza sulle impostazioni esterne.
library-sidecar-custom-metadata = Metadati personalizzati
library-sidecar-custom-metadata-issue = { $field }: { $kind ->
    [invalid-envelope] Busta di metadati personalizzati non valida
    [unsupported-version] Versione dei metadati personalizzati non supportata
    [invalid-definition] Definizione del campo personalizzato non valida
    [unsupported-definition] Definizione del campo personalizzato non supportata
    [definition-conflict] Definizione del campo personalizzato in conflitto
    [duplicate-field] Campo personalizzato duplicato
   *[invalid-value] Valore del campo personalizzato non valido
}
library-sidecar-comments-not-imported = Commenti non importati: { $reason }
library-sidecar-assumed-process = Process 2012 presunto
library-sidecar-unknown-process = sconosciuto
library-sidecar-mapping-summary = { $source } — mappatura v{ $mapping-version }, processo { $process }. Le mappature dei parametri non sono una garanzia di identità dei pixel.
library-sidecar-not-read = Sidecar non letti
library-sidecar-settings-text = Scrivi sidecar XMP accanto alle foto
library-sidecar-settings-hint = Altre applicazioni possono leggervi valutazioni, parole chiave, titoli e altro. Le modifiche sono incluse, ma solo Lumenark le comprende. Crea anche file per foto già presenti nella libreria.
library-sidecar-naming = Nomi dei nuovi file
library-sidecar-naming-with-extension = photo.cr3.xmp (darktable, digiKam)
library-sidecar-naming-without-extension = photo.xmp (Lightroom, Capture One)
library-sidecar-writing = Scrittura dei sidecar…
library-sidecar-missing-photos = { $count ->
    [one] { $count } foto non trovata. Collega il suo disco per scrivere i sidecar.
   *[other] { $count } foto non trovate. Collega il loro disco per scrivere i sidecar.
}
library-sidecar-not-written = Non scritto
library-sidecar-unread-title = Contengono metadati che non sono nella libreria
library-sidecar-unread-hint = Per conservarli, seleziona le foto nella libreria e reimporta i loro metadati.
action-try-again = Riprova
library-sidecar-overwrite = Sovrascrivi…

# Library gallery feedback. Author and gallery names are user content.
library-feedback-new = Nuovo feedback dalle gallerie: { $count ->
    [one] { $count } foto
   *[other] { $count } foto
}
library-error-feedback-ask = Impossibile richiedere il feedback delle gallerie: { $technical-details }
library-error-feedback-store = Impossibile salvare una modifica: { $technical-details }
library-status-feedback-hidden = I visitatori non la vedono più
library-status-feedback-shown = I visitatori la vedono di nuovo
library-error-feedback-change-visible = Impossibile cambiare ciò che vedono i visitatori: { $technical-details }
library-error-feedback-change-visible-not-found = Impossibile cambiare ciò che vedono i visitatori: l'Hub non ci è riuscito: l'Hub non lo conosce
library-status-feedback-one-new = Un nuovo commento o valutazione nelle tue gallerie
library-status-feedback-new = { $count } nuovi commenti o valutazioni nelle tue gallerie
library-error-feedback-store-gallery = Impossibile salvare il feedback di una galleria: { $technical-details }
library-error-feedback-read = Impossibile leggere il feedback delle gallerie: { $technical-details }
library-error-feedback-store-seen = Impossibile salvare ciò che hai visto: { $technical-details }
library-status-feedback-busy = Lumenark sta chiedendo all'Hub. Riprova tra un momento
library-status-feedback-connect-hub = Collega prima l'Hub, in Impostazioni alla pagina Collaborazione
library-feedback-from-galleries = Dalle gallerie
library-feedback-average = ★ { $average } da { $count } visitatori
action-use = Usa
library-feedback-use-hint = Assegna tu stesso lo stesso valore alla foto
library-feedback-used-hint = La foto ha lo stesso valore da te
library-feedback-visitor = Visitatore
library-feedback-author-hint = «{ $author }», visitatore della galleria «{ $gallery }», { $time }
library-feedback-new-badge = Nuovo
library-feedback-gallery = Galleria «{ $gallery }»
library-feedback-hidden = Nascosta
action-show-again = Mostra di nuovo
library-feedback-show-again-hint = Tutti i visitatori della galleria la vedono di nuovo
action-hide = Nascondi
library-feedback-hide-hint = Nessun visitatore della galleria la vede più

# Library shared projects. Project, member, and author names are user content;
# { $problem } and { $reason } are raw service diagnostics. { $rights } is a
# stable app-side key; the *-kind arguments are stable app-side keys.
library-status-shared-no-access = Non hai più accesso a «{ $name }». Resta su questo computer finché non lo elimini
library-status-received-changes = Modifiche ricevute di { $count ->
    [one] { $count } foto
   *[other] { $count } foto
} in «{ $name }»
library-status-removed-for-everyone = Qualcuno ha rimosso { $count ->
    [one] { $count } foto
   *[other] { $count } foto
} per tutti. I file sono nel cestino
library-error-read-shared-projects = Impossibile leggere i progetti condivisi: { $technical-details }
library-error-shared-not-synced = I progetti condivisi non sono sincronizzati: { $technical-details }
library-shared-removed-by = { $by } ha rimosso questa foto dal progetto condiviso
library-shared-removed-note = È ancora su questo computer. Ciò che ne fai non viene inviato agli altri.
library-shared-removed-hint = Le sue modifiche condivise, valutazioni e descrizioni sono state reimpostate
library-shared-bring-back = Ripristina modifiche
library-shared-remove-here = Rimuovi anche qui…
library-shared-newer-edits = Qualcuno ha modificato questa foto con una versione più recente di Lumenark. Aggiorna Lumenark per vederla. Fino ad allora, le tue modifiche restano su questo computer.
library-error-bring-edits-back = Impossibile ripristinare le modifiche: { $technical-details }
library-status-edits-back = Le modifiche sono di nuovo presenti. Puoi annullarle nella cronologia
library-shared-limits-view = Puoi solo visualizzare questa foto di un progetto condiviso. Per modificarla, crea una copia virtuale, che gli altri non vedono, o chiedi al proprietario del progetto il permesso.
library-shared-limits-comment = Puoi commentare questa foto di un progetto condiviso e valutarla. Per modificarla, crea una copia virtuale, che gli altri non vedono, o chiedi al proprietario del progetto il permesso.
library-note-for-others-delete =  Anche gli altri con il progetto condiviso vengono avvisati e i file che hanno ricevuto vanno nel loro cestino.
library-note-for-others-keep =  Anche gli altri con un progetto condiviso vengono avvisati e i loro file restano.
library-error-retry-sync = Impossibile riprovare: { $technical-details }
library-sign-synced = Condiviso, sincronizzato
library-sign-busy = Condiviso, sincronizzazione in corso
library-sign-off = Condiviso, non in linea
library-sign-attention = Condiviso, richiede attenzione
library-sign-ended = Non hai più accesso a questo progetto. Resta su questo computer finché non lo elimini
library-sign-conflict-one = Tu e qualcun altro avete cambiato lo stesso valore. Clicca per decidere
library-sign-conflicts = Tu e altri avete cambiato gli stessi { $count } valori. Clicca per decidere
library-sign-refused = { $count ->
    [one] L'Hub non ha accettato una modifica
   *[other] L'Hub non ha accettato { $count } modifiche
}
library-sign-too-new = Qualcuno ha modificato foto con una versione più recente di Lumenark. Aggiornalo per vederle
library-sign-hub-off = Il Lumenark Hub è spento, o questo progetto è su un altro{ $waiting-kind ->
    [zero] { "" }
    [one] { ". Una foto o una cartella è in attesa di invio" }
   *[many] { ". " }{ $waiting } foto o cartelle sono in attesa di invio
}
library-sign-problem = { $problem }{ $waiting-kind ->
    [zero] { "" }
    [one] { ". Una foto o una cartella è in attesa di invio" }
   *[many] { ". " }{ $waiting } foto o cartelle sono in attesa di invio
}
library-sign-trash-problem = Qualcuno ha rimosso foto per tutti, ma { $problem-kind ->
    [refresh-failed] File spostati, ma aggiornamento della libreria non riuscito: { $technical-details }
    [recheck-photo-failed] Impossibile ricontrollare la foto prima dell'elaborazione: { $technical-details }
    [changed-before-processing] Il catalogo o i file sono cambiati prima dell'elaborazione. Le sue voci sono state conservate; riprova l'azione del cestino
    [catalog-changed-during-move] Il catalogo è cambiato durante lo spostamento dei file. Le sue voci sono state conservate; nessun altro file è stato spostato
    [recheck-catalog-failed] Impossibile ricontrollare il catalogo durante lo spostamento dei file: { $technical-details }. Le sue voci sono state conservate; nessun altro file è stato spostato
    [move-failed] Impossibile spostare { $problem-path } nel cestino: { $technical-details }
    [catalog-changed-retry] Il catalogo è cambiato durante lo spostamento dei file. Le sue voci sono state conservate; riprova l'azione del cestino
    [catalog-remove-failed] File spostati nel cestino, ma rimozione delle voci del catalogo non riuscita: { $technical-details }
    [same-file-as-companion] L'originale e il suo file abbinato sono lo stesso file
    [compare-companion-failed] Impossibile confrontare l'originale e il suo file abbinato: { $technical-details }
    [inspect-sidecars-failed] Impossibile ispezionare i sidecar per { $problem-path }: { $technical-details }
    [sidecar-cataloged-as-photo] Il sidecar { $problem-path } è anche catalogato come foto { $problem-other }
    [check-sidecar-cataloged-failed] Impossibile verificare se il sidecar { $problem-path } è catalogato: { $technical-details }
    [check-sidecar-ownership-failed] Impossibile verificare l'appartenenza del sidecar per { $problem-path }: { $technical-details }
    [sidecar-shared] Il sidecar { $problem-path } è usato anche da { $problem-other }; seleziona ogni foto che lo condivide
    [file-shared] { $problem-path } è usato anche da { $problem-other } (ID catalogo { $problem-catalog-id }). Seleziona ogni copia virtuale e riferimento prima di spostarlo nel cestino
    [not-regular-file] { $problem-path } non è un file regolare
    [file-missing] { $problem-path } manca
    [file-inaccessible] Impossibile accedere a { $problem-path }: { $technical-details }
    [check-shared-failed] Impossibile verificare se { $problem-path } è condiviso: { $technical-details }
    [duplicate-path-in-plan] { $problem-path } ha più di un percorso nel piano di eliminazione; nessun file è stato spostato per le unità interessate
    [same-file-check-failed] Impossibile verificare se { $problem-path } e { $problem-other } sono lo stesso file: { $technical-details }; nessun file è stato spostato per le unità interessate
   *[raw] { $technical-details }
}
library-sign-waiting-files = Condiviso. In attesa dei file di { $count ->
    [one] { $count } foto
   *[other] { $count } foto
} da un altro computer
library-sign-synced-time = Condiviso. Tutto sincronizzato{ $time-kind ->
    [zero] { "" }
   *[nonzero] { ", ultima alle " }{ $time }
}
library-sign-syncing = Condiviso. Sincronizzazione{ $waiting-kind ->
    [zero] { "" }
    [one] { ". Una foto o una cartella è in attesa di invio" }
   *[many] { ". " }{ $waiting } foto o cartelle sono in attesa di invio
}

# Library awaited-photo previews.
library-awaited-video-short = Non su questo computer
library-awaited-video-long = Questo video è su un altro computer. In questo progetto vengono condivise solo anteprime di foto
library-awaited-no-file-short = File non ancora qui
library-awaited-no-file-long = Il file è su un altro computer. Arriva quando Lumenark è aperto lì
library-awaited-outdated-short = In attesa di una nuova anteprima
library-awaited-outdated-long = Qualcuno ha modificato questa foto dopo la creazione dell'anteprima. Una nuova arriva quando Lumenark è aperto su un computer con l'originale
library-awaited-preview-short = Anteprima
library-awaited-preview-original-long = L'originale è in arrivo. Potrai modificare la foto quando sarà qui
library-awaited-preview-only-long = In questo progetto vengono condivise solo anteprime. Puoi valutare e descrivere la foto, ma non modificarla

# Library shared-projects window. { $rights } and { $field } are stable
# app-side keys.
library-rights-name = { $rights ->
    [owner] Tuo
    [edit] Puoi modificare
    [comment-and-rate] Puoi commentare e valutare
   *[view] Puoi visualizzare
}
library-connect-hub = Collega prima l'Hub, in Impostazioni alla pagina Collaborazione
library-connect-hub-page = Collega prima l'Hub, in Impostazioni alla pagina Collaborazione.
library-shared-projects-title = Progetti condivisi
library-shared-on-this-computer = Su questo computer
library-shared-none-can-share = Nessuno. Per condividere un progetto, scegli «Condividi…» nel suo menu.
library-shared-none-cannot-share = Nessuno. Per partecipare a un progetto, inserisci il codice di un invito.
library-waiting-for-hub = In attesa dell'Hub…
library-shared-too-large = { $count ->
    [one] { $count } foto non può essere inviata, perché l'Hub non accetta file di queste dimensioni
   *[other] { $count } foto non possono essere inviate, perché l'Hub non accetta file di queste dimensioni
}
library-shared-show-photos = Mostra foto
library-shared-decide = Decidi…
library-shared-delete-received = Elimina file ricevuti…
library-shared-keep-normal = Conserva come progetto normale…
library-shared-keep-only-here = Conserva solo qui
library-shared-keep-only-here-hint = Non invia le modifiche che l'Hub non ha accettato. Gli altri non le vedono
library-shared-only-in-hub = Solo nell'Hub
library-shared-none-other = Nessuno. I progetti che condividi o a cui partecipi su un altro computer compaiono qui.
library-shared-add-to-computer = Aggiungi a questo computer
library-shared-join-with-code = Partecipa con un codice
library-shared-code-hint = Codice di un invito
library-shared-join = Partecipa
library-share-question = Condividere «{ $name }»?
library-share-question-text = { $count ->
    [one] { $count } foto
   *[other] { $count } foto
} con le loro modifiche, valutazioni, parole chiave, descrizioni, posizioni e commenti vengono inviate a { $server }, e anche le modifiche successive. Chi gestisce questo Hub può vederle.
library-share-send-originals = Invia file originali
library-share-originals-hint = Gli altri possono modificare le foto e vedere subito tutte le modifiche.
library-share-previews-hint = Gli altri ricevono solo immagini più piccole, che possono valutare e descrivere.
library-share-files-hint = I file vengono inviati mentre Lumenark è aperto su questo computer.
action-share = Condividi
library-stop-sharing-question = Interrompere la condivisione?
library-stop-sharing-text = Diventa un progetto normale su questo computer, con tutte le foto e le modifiche. Le modifiche non ancora inviate restano solo qui.{ $without-kind ->
    [zero] { "" }
   *[nonzero] { "\u000A\u000A" }Gli originali di { $without ->
        [one] { $without } foto non sono su questo computer. Non arriverà più e dopo non ci sarà un'anteprima.
       *[other] { $without } foto non sono su questo computer. Non arriveranno più e dopo non ci saranno anteprime.
    }
}
library-stop-sharing-accept = Interrompi condivisione
library-stop-for-everybody = Per tutti
library-stop-for-everybody-hint = Gli altri conservano ciò che hanno, ma non ricevono più modifiche.
library-leave-question = Abbandonare il progetto?
library-leave-text = Non ricevi più modifiche, su nessuno dei tuoi computer. Il proprietario può invitarti di nuovo. Le tue modifiche non ancora inviate restano solo qui.
action-leave = Abbandona
library-leave-delete-received = Elimina ciò che ho ricevuto
library-leave-delete-hint = I file degli altri vanno nel cestino e le loro foto e le tue modifiche su di esse vengono rimosse dalla libreria. Non puoi annullarlo in Lumenark. Le foto che hai aggiunto restano.
library-leave-keep-hint = Diventa un progetto normale su questo computer, con tutte le foto e le modifiche.
library-delete-received-question = Eliminare i file ricevuti?
library-delete-received-text = { $count ->
    [one] I file di { $count } foto degli altri va nel cestino.
   *[other] I file di { $count } foto degli altri vanno nel cestino.
} Le foto e le tue modifiche su di esse vengono rimosse dalla libreria. Non puoi annullarlo in Lumenark. Le foto che hai aggiunto restano.
library-keep-normal-question = Conservarlo come progetto normale?
library-keep-normal-text = Tutte le foto e le modifiche restano. Non è più collegato al progetto condiviso.
action-keep = Conserva
library-status-project-shared = «{ $name }» è condiviso
library-error-share-project = Impossibile condividere il progetto: { $technical-details }
library-status-project-not-shared = Il progetto non è più condiviso su questo computer
library-error-stop-sharing = Impossibile interrompere la condivisione: { $technical-details }
library-status-project-already-here = Questo progetto è già su questo computer
library-status-receiving-project = Ricezione di «{ $name }»
library-error-add-project = Impossibile aggiungere il progetto: { $technical-details }
library-error-leave-project = Impossibile abbandonare il progetto: { $technical-details }
library-status-moving-received-files = Spostamento dei file ricevuti nel cestino…
library-error-delete-received-files = Impossibile eliminare i file ricevuti: { $technical-details }
library-error-received-not-deleted = Non è stato possibile eliminare questi elementi, che restano nella libreria: { $count ->
    [one] { $count } foto
   *[other] { $count } foto
}: { $problem-kind ->
    [refresh-failed] File spostati, ma aggiornamento della libreria non riuscito: { $technical-details }
    [recheck-photo-failed] Impossibile ricontrollare la foto prima dell'elaborazione: { $technical-details }
    [changed-before-processing] Il catalogo o i file sono cambiati prima dell'elaborazione. Le sue voci sono state conservate; riprova l'azione del cestino
    [catalog-changed-during-move] Il catalogo è cambiato durante lo spostamento dei file. Le sue voci sono state conservate; nessun altro file è stato spostato
    [recheck-catalog-failed] Impossibile ricontrollare il catalogo durante lo spostamento dei file: { $technical-details }. Le sue voci sono state conservate; nessun altro file è stato spostato
    [move-failed] Impossibile spostare { $problem-path } nel cestino: { $technical-details }
    [catalog-changed-retry] Il catalogo è cambiato durante lo spostamento dei file. Le sue voci sono state conservate; riprova l'azione del cestino
    [catalog-remove-failed] File spostati nel cestino, ma rimozione delle voci del catalogo non riuscita: { $technical-details }
    [same-file-as-companion] L'originale e il suo file abbinato sono lo stesso file
    [compare-companion-failed] Impossibile confrontare l'originale e il suo file abbinato: { $technical-details }
    [inspect-sidecars-failed] Impossibile ispezionare i sidecar per { $problem-path }: { $technical-details }
    [sidecar-cataloged-as-photo] Il sidecar { $problem-path } è anche catalogato come foto { $problem-other }
    [check-sidecar-cataloged-failed] Impossibile verificare se il sidecar { $problem-path } è catalogato: { $technical-details }
    [check-sidecar-ownership-failed] Impossibile verificare l'appartenenza del sidecar per { $problem-path }: { $technical-details }
    [sidecar-shared] Il sidecar { $problem-path } è usato anche da { $problem-other }; seleziona ogni foto che lo condivide
    [file-shared] { $problem-path } è usato anche da { $problem-other } (ID catalogo { $problem-catalog-id }). Seleziona ogni copia virtuale e riferimento prima di spostarlo nel cestino
    [not-regular-file] { $problem-path } non è un file regolare
    [file-missing] { $problem-path } manca
    [file-inaccessible] Impossibile accedere a { $problem-path }: { $technical-details }
    [check-shared-failed] Impossibile verificare se { $problem-path } è condiviso: { $technical-details }
    [duplicate-path-in-plan] { $problem-path } ha più di un percorso nel piano di eliminazione; nessun file è stato spostato per le unità interessate
    [same-file-check-failed] Impossibile verificare se { $problem-path } e { $problem-other } sono lo stesso file: { $technical-details }; nessun file è stato spostato per le unità interessate
   *[raw] { $technical-details }
}
library-status-removed-others = { $count ->
    [one] Rimossa { $count } foto degli altri da questo computer
   *[other] Rimosse { $count } foto degli altri da questo computer
}
library-status-changes-stay-here = Queste modifiche restano solo su questo computer
library-error-keep-changes = Impossibile conservare le modifiche: { $technical-details }
library-error-store-project-settings = Impossibile salvare le impostazioni del progetto: { $technical-details }
library-member-rights = { $rights ->
    [view] Visualizza
    [comment-and-rate] Commenta e valuta
    [edit] Modifica
   *[owner] Proprietario
}
library-member-rights-hint = { $rights ->
    [view] Vedono le foto con tutte le modifiche e ricevono i file.
    [comment-and-rate] Possono anche scrivere commenti, dare stelle e impostare etichette colore.
   *[edit] Possono cambiare tutto e anche aggiungere e rimuovere foto.
}
library-members-owner-only = Solo il proprietario del progetto può invitare e rimuovere persone.
library-members-delete-files = Elimina file per tutti
library-members-delete-files-hint = Se qualcuno rimuove una foto dal progetto, il file che gli altri hanno ricevuto va nel loro cestino. I file che hanno aggiunto loro stessi restano sempre, e così le foto con modifiche non ancora inviate. Senza questa opzione, i file ricevuti non vengono mai eliminati.
library-members-header = Membri
action-refresh = Aggiorna
library-members-nobody = Nessun altro ha accesso.
library-members-since = dal { $date }
library-members-remove = Rimuovi…
library-members-invite = Invita qualcuno
library-members-no-permissions = Questa versione dell'Hub non ha permessi, quindi tutti quelli che inviti possono cambiare tutto. Aggiorna l'Hub per scegliere cosa possono fare.
library-members-they-can = Possono
library-members-create-code = Crea un codice
library-members-invitation-text = Per una persona, con il permesso «{ $rights }». Funziona per altri { $minutes } minuti.
library-members-invitation-hint = Servono anche l'indirizzo dell'Hub. Inseriscono entrambi in Impostazioni, alla pagina Collaborazione, o solo il codice in «Progetti condivisi» se usano già questo Hub.
library-members-title = Persone in «{ $name }»
library-members-remove-question = Rimuovere { $name } dal progetto?
library-members-remove-text = Non ricevono più modifiche, su nessuno dei loro computer. I file e le modifiche che hanno già ricevuto restano a loro e nessuno può riprenderli.
library-conflict-field = { $field ->
    [edits] Modifiche
    [rating] Valutazione
    [color] Etichetta colore
    [flag] Contrassegno
    [title] Titolo
    [caption] Didascalia
    [creator] Creatore
    [copyright] Copyright
    [location] Posizione
    [capture-time] Data di scatto
    [custom] Campo personalizzato
    [name] Nome
   *[value] Valore
}
library-conflict-value-none = Nessuno
library-conflict-value-rating = { $value } di 5 stelle
library-conflict-value-rejected = Scartata
library-conflict-value-picked = Scelta
library-conflict-value-removed = Rimossa
library-conflicts-title = Modificato da te e dagli altri
library-conflicts-text = Tu e qualcun altro avete cambiato questi valori nello stesso momento. Le tue foto conservano i tuoi valori finché non decidi e gli altri conservano i loro.
library-conflicts-keep-mine = Conserva tutti i miei…
library-conflicts-use-theirs = Usa tutti i loro…
library-conflicts-field-of = { $field } di { $name }
library-conflicts-you = Tu
library-conflicts-keep-mine-button = Conserva i miei
library-conflicts-use-theirs-button = Usa i loro
library-conflicts-use-all-question = Usare { $count } valori degli altri?
library-conflicts-keep-all-question = Conservare { $count } dei tuoi valori?
library-conflicts-use-all-text = I tuoi vengono sostituiti. Le tue modifiche restano nella cronologia delle foto, ma le tue valutazioni, etichette e descrizioni non possono essere recuperate.
library-conflicts-keep-all-text = Sostituiscono quelli degli altri su tutti i computer. Le modifiche restano nella cronologia delle foto.
library-conflicts-use-for-all = Usa per tutti
library-error-read-conflicts = Impossibile leggere ciò che devi decidere: { $technical-details }
library-error-store-decision = Impossibile salvare la tua decisione: { $technical-details }

# Import progress, reports, views, and history merged from the parent branch.
import-summary = { $state ->
    [pending] Importazione non avviata
    [running] Importazione in corso
    [interrupted] Importazione interrotta
    [failed] Importazione non riuscita
    [cancelled] Importazione fermata
   *[completed] Importazione terminata
}: { $added } aggiunte{ $combined-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $combined } JPEG combinati con RAW
}{ $duplicates-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $duplicates } già nella libreria
}{ $found-again-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $found-again } ritrovate
}{ $replaced-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $replaced } sostituite
}{ $with-sidecar-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $with-sidecar } con sidecar XMP
}{ $unsupported-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $unsupported } in altri formati saltate
}{ $failed-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $failed } non riuscite
}{ $not-removed-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $not-removed } non rimosse dalla sorgente
}{ $developed-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $developed } con mappature di sviluppo esterne
}{ $left-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $left } rimanenti
}

import-report-title = Rapporto di importazione

import-report-not-imported = Non importate

import-report-not-removed = Importate, ma ancora sulla fotocamera o scheda

import-report-failed-sidecars = Importate senza il loro sidecar XMP

import-report-comment-issues = Importate senza commenti (i metadati standard sono stati conservati)

import-report-foreign-edits-title = Trovate modifiche di altre applicazioni

import-report-foreign-edits-description = I campi globali supportati vengono importati quando possibile. Gli XMP esterni restano nei file.

import-report-foreign-edit-count = { $name }: { $count ->
    [one] { $count } foto
   *[other] { $count } foto
}

import-report-develop-title = Compatibilità di sviluppo esterna

import-report-develop-summary = { $image } — { $source } (mappatura v{ $mapping-version }, processo { $process-kind ->
    [version] { $process }
    [assumed-2012] Process 2012 presunto
   *[unknown] sconosciuto
})

import-report-develop-counts = { $mapped } mappate, { $changed } modificate; { $applied ->
    [applied] applicate
   *[not-applied] non applicate
}

status-importing-photos = Importazione di foto…

status-import-stopping = Interruzione…

import-action-stop = Interrompi importazione
import-stop-question = Interrompere questa importazione?
import-stop-text = { $done } di { $total } file sono fatti. Le foto già importate restano nella libreria e puoi continuare con le altre più tardi. L'importazione continua finché non decidi.
import-stop-decline = Continua a importare

import-progress = { $done } di { $total }

import-job-problem = { $state ->
    [pending] Importazione non avviata
    [running] Importazione in corso
    [interrupted] Importazione interrotta
    [failed] Importazione non riuscita
    [cancelled] Importazione fermata
   *[completed] Importazione terminata
}: { $technical-details }

error-import-not-finished = L'importazione non è terminata: { $technical-details }

error-import-history-read = Impossibile leggere le ultime importazioni: { $technical-details }

error-import-history = Impossibile aggiornare la cronologia delle importazioni: { $technical-details }

import-interrupted = Un'importazione è stata interrotta

import-left-to-import = { $count ->
    [one] { $count } foto rimanente da importare
   *[other] { $count } foto rimanenti da importare
}

import-action-show = Mostra

import-action-continue = Continua

import-action-continue-import = Continua importazione

import-continue-hint = Importa il resto con le stesse scelte

import-interrupted-count = { $count ->
    [one] { $count } importazione è stata interrotta
   *[other] { $count } importazioni sono state interrotte
}

import-history-title = Cronologia importazioni

import-history-preserved = Le foto restano nella libreria se rimuovi un'importazione da questo elenco.

import-history-empty = Nessuna importazione

import-history-running = Importazione in corso. La barra di stato mostra l'avanzamento

import-history-unreadable = Questi non possono essere letti

import-action-retry-failed = Riprova i file non riusciti

import-retry-hint = Importa di nuovo i file non riusciti, ad esempio dopo aver liberato spazio sul disco

import-action-show-report = Mostra rapporto

import-report-hint = Elenca i file con problemi

import-action-remove = Rimuovi

import-remove-hint = Dimentica questa importazione. Le foto restano nella libreria

import-wait-finished = Attendi che l'importazione corrente sia terminata

import-dropped-files = { $count ->
    [one] 1 file rilasciato
   *[other] { $count } file rilasciati
}

import-drop-mixed = Rilascia file o una singola cartella per importarli

import-none = Nessuno

import-button = Importa { $files-kind ->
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
} e { $videos ->
    [one] { $videos } video
   *[other] { $videos } video
}
}{ $skipped-kind ->
    [zero] { "" }
   *[nonzero] { ", " }salta { $skipped }
}

import-folder-in-library = Cartella nella libreria

import-create-folder-inside = Crea una nuova cartella al suo interno

import-create-folder = Crea una nuova cartella

import-folder-name-hint = Nome della cartella

import-missing-select-photos = Seleziona prima le foto da importare

import-missing-destination = Scegli prima la cartella per le foto

import-missing-folder-name = Inserisci prima un nome per la nuova cartella

import-from = Da

import-folder-with-photos = Cartella con foto

import-memory-card = Scheda di memoria: { $name }

import-camera = Fotocamera: { $name }

import-looking-for-devices = Ricerca di fotocamere e schede di memoria…

import-no-devices = Nessuna fotocamera o scheda di memoria è collegata.

import-search-again = Cerca di nuovo

import-include-subfolders = Includi sottocartelle

import-create-source-folders = Crea le cartelle della sorgente

import-only-new-photos = Solo foto nuove

import-only-show-new-photos = Mostra solo foto nuove

import-all-formats = Tutti i formati

import-select-all = Seleziona tutto

import-select-none = Deseleziona tutto

import-photo-size-hint = Dimensione delle foto

import-compare-library = Confronta { $count ->
    [one] { $count } foto
   *[other] { $count } foto
} con la libreria…

import-compare-library-hint = La libreria potrebbe avere già queste foto. Scegli se saltarle, sostituire la foto nella libreria o conservarle entrambe

import-filter-shown = { $shown } di { $all } mostrate, { $selected } selezionate

import-comparing-library = Confronto con la libreria: { $checked } di { $all }

import-looking-similar = Ricerca di foto simili: { $count } rimanenti

import-library-not-compared = { $count ->
    [one] { $count } foto della libreria non ancora confrontata
   *[other] { $count } foto della libreria non ancora confrontate
}

import-unsupported-count = In altri formati: { $count }

import-exports-left-out = Cartelle con esportazioni, non mostrate: { $count }

import-exports-left-out-hint = Le esportazioni di progetti non sono foto da importare. Scegli una tale cartella stessa per importarle.

import-unreadable-folders = Cartelle che non è stato possibile leggere: { $count }

import-not-read = Non lette

import-looking-for-photos = Ricerca di foto…

import-choose-source = Scegli una fotocamera o una cartella con foto.

import-no-photos = Non ci sono foto qui.

import-no-filter-match = Nessuna foto corrisponde al filtro.

import-compare-with-library = Confronta con la libreria

import-compare-with-similar-new = Confronta con foto nuove simili

import-compare-with-similar-new-ellipsis = Confronta con foto nuove simili…

import-compare-with-library-ellipsis = Confronta con la libreria…

import-choose = Scegli…

import-combine-raw-jpeg = Combina RAW e JPEG

import-combine-raw-jpeg-hint = Un file RAW e uno JPEG o HEIC con lo stesso nome nella stessa cartella diventano una foto. Lumenark modifica il file RAW e conserva l'altro con esso

import-include-videos = Includi video

import-include-videos-hint = I video ricevono valutazioni, parole chiave e cartelle come le foto. Si aprono nel lettore predefinito del sistema

import-look-for-similar = Cerca foto simili

import-look-for-similar-hint = Confronta l'aspetto delle nuove foto con quelle della libreria, ad esempio per trovare copie più piccole. Legge ogni foto completamente, quindi richiede più tempo. Le foto simili vengono importate salvo tua diversa decisione

import-similar-library-hint = Le foto simili si trovano solo se la libreria è stata confrontata prima. Per questo usa «Trova foto simili…» in Libreria

import-similar-disabled-camera = Non per fotocamere, perché le loro anteprime sono troppo piccole

import-leave-files = Lasciale dove sono

import-camera-copy-disabled-hint = Le foto su una fotocamera o scheda di memoria devono essere copiate, perché non sarà sempre collegata

import-copy-to-folder = Copiale in una cartella

import-source-stays = La sorgente resta invariata

import-move-to-folder = Spostale in una cartella

import-move-hint = Ogni foto viene eliminata dalla sorgente dopo il controllo della sua copia

import-destination-folder = Cartella per le foto

import-by-date = Usa sottocartelle per anno, mese e giorno

import-back-to-library-hint = Torna alla libreria (Esc)

import-folder-missing = Questa cartella non esiste: { $path }

import-project-folder = Nella cartella su disco del progetto

import-project-folder-hint = Suggerita perché le foto sono per questo progetto. I file già nella sua cartella restano dove sono. Un'altra scelta vale solo questa volta.

import-new-photos = Nuove foto

import-preset = Predefinito

import-edits = Modifiche

import-keywords = Parole chiave

import-keywords-example-hint = Cliente X, Luoghi/Italia

import-keywords-separator-hint = Separate da virgole. Una / inserisce una parola chiave in un'altra

import-metadata = Metadati

import-template-deleted = Un modello che è stato eliminato

import-custom-template-hint = Compila i campi personalizzati per cui le foto non hanno valore

import-same-as-previous = Come la foto precedente

import-previous-edits-hint = Le sue regolazioni, senza livelli, riparazioni e ritaglio

import-no-develop-presets = Salva predefiniti in Sviluppo per sceglierli qui

import-only-watched-folder = Solo per una cartella sorvegliata

import-delete = Elimina

import-delete-preset-hint = La libreria non cambia

import-save-ellipsis = Salva…

import-save-preset-hint = Salva le scelte qui sotto per riutilizzarle

import-preset-name-hint = Nome del predefinito

import-action-save = Salva

import-action-replace = Sostituisci

import-save-presets-error = Impossibile salvare i predefiniti: { $technical-details }

import-edits-as-imported = Come viene importata

import-edits-from-library = Quelle della foto nella libreria

import-choice-name = { $choice ->
    [skip] Salta
    [replace] Sostituisci
    [keep-both] Conserva entrambe
   *[undecided] Non decisa
}

import-choice-description = { $choice ->
    [skip] Conserva solo la foto nella libreria
    [replace] Usa il nuovo file, con le modifiche e la valutazione della libreria
   *[keep-both] Importa il nuovo file come un'altra foto
}

import-badge = { $kind ->
    [replaces] Sostituisce
    [keep-both] Conserva entrambe
    [keep] Conserva
    [in-library] In libreria
    [same-shot] Stesso scatto in libreria
    [similar-in-library] Simile in libreria
    [similar-new] Nuova foto simile
    [sharpest] Più nitida
    [stays] Resta
   *[similar] Simile
}

import-review-title = { $side ->
    [new-file] Nuovo file
    [in-library] Nella libreria
    [stays] Resta
   *[similar] Simile
}

import-facts-label = { $field ->
    [name] Nome
    [pixels] Pixel
    [file-size] Dimensione file
    [taken] Scatto
    [folder] Cartella
   *[edits] Modifiche
}

import-edits-text = { $state ->
    [edited] Modificata
   *[not-edited] Non modificata
}{ $rating-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $rating }
}{ $variant-kind ->
    [zero] { "" }
   *[nonzero] { ", " }copia virtuale { $variant }
}

import-loading = Caricamento…

import-only-small-preview = Solo l'anteprima piccola, finché non viene importata

import-all-photos = Tutte le foto

import-back-to-all-photos-hint = Torna a tutte le foto (Esc)

import-previous-photo-hint = Foto precedente (tasto freccia sinistra)

import-next-photo-hint = Foto successiva (tasto freccia destra)

import-review-similar-look = Sembra simile. Può essere una copia o un'altra foto dello stesso soggetto

import-review-same-shot = Stesso nome e ora, ma un altro file

import-review-camera-same = Stesso nome, dimensione e ora

import-review-identical = I file sono identici

import-copy-number = Copia { $number }

import-choice-shortcut-hint = { $choice ->
    [skip] Tasto { $number }
    [replace] Il file precedente non viene eliminato. Anche le copie virtuali usano il nuovo file. Tasto { $number }
   *[keep-both] La foto nella libreria non cambia. Tasto { $number }
}

import-choice-disabled-hint = La libreria ha questo file come JPEG di una foto RAW, o solo uno dei due è un file RAW. Le stesse modifiche non andrebbero bene

import-use-choice-for-all = Usa «{ $choice ->
    [skip] Salta
    [replace] Sostituisci
   *[keep-both] Conserva entrambe
}» per tutte le { $count } { $kind ->
    [identical] identiche
   *[matching] corrispondenti
} foto

import-duplicate-counts = { $skip-kind ->
    [zero] { "" }
   *[nonzero] Salta: { $skip }
}{ $replace-kind ->
    [zero] { "" }
   *[nonzero] { $skip-kind ->
    [zero] { "" }
   *[nonzero] { " · " }
}Sostituisci: { $replace }
}{ $keep-both-kind ->
    [zero] { "" }
   *[nonzero] { $skip-kind ->
    [zero] { $replace-kind ->
    [zero] { "" }
   *[nonzero] { " · " }
}
   *[nonzero] { " · " }
}Conserva entrambe: { $keep-both }
}

import-watch-folder-with-new-photos = Cartella con nuove foto

import-watch-combine-hint = Il file RAW e quello JPEG di uno scatto diventano una foto

import-watch-show-each-large = Mostra ogni nuova foto in grande

import-watch-description = Le nuove foto in questa cartella vengono importate subito. Scegli la cartella in cui il software della tua fotocamera salva le foto.

import-watch-folder-to-watch = Cartella da sorvegliare

import-watch-import-existing = Importa le foto già presenti

import-watch-missing-folder = Scegli prima la cartella da sorvegliare

import-watch-title = Sorveglia una cartella

import-watch-start = Inizia a sorvegliare

import-watching = Sorveglianza di { $folder }

import-watching-without-exports = Sorveglianza di { $folder }, senza le esportazioni dei progetti

import-watch-session-ended = La sessione è terminata: { $count ->
    [one] { $count } foto aggiunta
   *[other] { $count } foto aggiunte
}

import-watch-stopped = Sorveglianza della cartella interrotta: { $count ->
    [one] { $count } foto aggiunta
   *[other] { $count } foto aggiunte
}

import-watch-internal-error = Sorveglianza della cartella interrotta: errore interno

import-watch-new-photos = Nuove foto: { $count ->
    [one] { $count } foto
   *[other] { $count } foto
}

import-watch-stop = Interrompi sorveglianza

import-watch-show-new-photos = Mostra nuove foto

import-watch-show-new-photos-hint = Mostra ogni nuova foto in grande mentre la Libreria è aperta

import-watch-not-imported = { $count } non importate

import-watch-retry-hint = Riprovato automaticamente

import-watch-unavailable = Cartella sorvegliata non disponibile

import-watch-session-count = { $name }: { $count } nuove

import-watch-folder-count = Sorveglianza di { $name }: { $count } nuove

# Tethered sessions. Session names, camera models, firmware versions, setting
# values of the camera, and raw diagnostics are values and remain verbatim.
# Select keys are stable app values, not English text. The storage keys match
# the stable capturetarget values of the camera contract.
import-tether-folder-hint = Cartella per tutte le sessioni
import-tether-subfolders = { $subfolders ->
    [none] Nessuna sottocartella
    [by-hour] Una sottocartella per ogni ora
   *[by-shot-number] Una sottocartella ogni 100 scatti
}
import-tether-missing-library = Installa prima libgphoto2
import-tether-missing-session-name = Inserisci prima un nome per la sessione
import-tether-missing-folder = Scegli prima dove salvare le foto
import-tether-install-macos = Installalo con Homebrew: brew install libgphoto2
import-tether-install-linux = Installa il pacchetto libgphoto2 (Fedora) o libgphoto2-6 (Debian e Ubuntu)
import-tether-library-missing = Il controllo delle fotocamere richiede la libreria libera libgphoto2, che non è stata trovata.
import-tether-error-library-missing = libgphoto2 non è installata: { $technical-details }
import-tether-error-in-use = Un altro programma usa la fotocamera. Chiudi i programmi che mostrano le sue foto
import-tether-error-disconnected = La connessione alla fotocamera è andata persa
import-tether-error-busy = La fotocamera è occupata
import-tether-error-not-supported = La fotocamera non lo supporta
import-tether-check-again = Controlla di nuovo
import-tether-watch-works = «Sorveglia una cartella…» funziona senza.
import-tether-description = Le foto di una sessione vengono salvate in una cartella tutta loro e importate.
import-tether-session-label = Sessione
import-tether-session-name-hint = Nome della sessione
import-tether-save-folder-in = Salva la sua cartella in
import-tether-session-exists = Questa sessione esiste già e viene continuata.
import-tether-session-title = Sessione tethering
import-tether-start-session = Avvia sessione
import-tether-next-photos-title = Prossime foto
import-tether-next-photos-description = Cosa ricevono le prossime foto di questa sessione quando vengono importate.
import-tether-use-for-next = Usa per le prossime foto
import-tether-setting-name = { $kind ->
    [shutter-speed] Tempo di scatto
    [aperture] Apertura
    [iso] ISO
    [exposure-compensation] Compensazione dell'esposizione
    [white-balance] Bilanciamento del bianco
    [focus-mode] Modalità di messa a fuoco
   *[storage] Salva foto su
}
import-tether-setting-short-name = { $kind ->
    [iso] ISO
    [exposure-compensation] ±
    [white-balance] WB
    [focus-mode] Focus
   *[storage] Salva su
}
import-tether-setting-fixed-hint = { $name }, scelto dalla fotocamera
import-tether-storage-choice = { $storage ->
    [internal-ram] Solo questo computer
   *[memory-card] Anche la scheda di memoria
}
import-tether-capturing = Acquisizione…
import-tether-capture = Acquisisci
import-tether-take-photo = Scatta una foto
import-tether-firmware = Firmware { $version }
import-tether-firmware-unknown = Firmware sconosciuto
import-tether-live-view = Live view
import-tether-connecting = Connessione…
import-tether-disconnect = Disconnetti
import-tether-session-ellipsis = Sessione tethering…
import-tether-button-hint = Controlla una fotocamera collegata via USB e importa subito le sue foto
import-tether-session-started = Avviata «{ $name }»
import-tether-camera-lost = { $model }: { $technical-details }
import-tether-saving = Salvataggio delle ultime foto…
import-tether-connect-hint = Collega una fotocamera con un cavo USB e accendila.
import-tether-connect-camera = Collega { $model }
import-tether-next-photos-hint = Scegli le modifiche e le parole chiave che ricevono le prossime foto
import-tether-next-photos-ellipsis = Prossime foto…
import-tether-end-session = Termina sessione
import-tether-live-view-of = Live view di { $model }
import-tether-close-live-view = Chiudi live view

# Stacks in the import view: new photos that look similar are shown as one photo
# until the user opens them. "Decided" groups have a choice for each photo.
import-stacks-toggle = Raggruppa foto simili
import-stacks-toggle-hint = Mostra le nuove foto simili come una sola. Vengono tutte importate salvo tua diversa decisione
import-groups-decided = { $groups ->
    [one] { $groups } gruppo, { $decided } decise
   *[other] { $groups } gruppi, { $decided } decise
}
import-groups-review = Rivedi gruppi…
import-groups-review-hint = Confronta le nuove foto simili affiancate e scegli quali importare
# Short labels on a small photo.
import-stack-identical = File identici
import-stack-burst = Raffica · { $seconds } s
import-stack-same-time = Stesso orario
import-stack-similar = Simili
# The same for the title of an open stack.
import-stack-title-identical = { $count ->
    [one] { $count } file identico
   *[other] { $count } file identici
}
import-stack-title-burst = { $count ->
    [one] Raffica · { $count } foto in { $seconds } s
   *[other] Raffica · { $count } foto in { $seconds } s
}
import-stack-title-same-time = { $count ->
    [one] { $count } foto simile con lo stesso orario
   *[other] { $count } foto simili con lo stesso orario
}
import-stack-title-similar = { $count ->
    [one] { $count } foto simile
   *[other] { $count } foto simili
}
# How many photos of a stack are imported.
import-stack-imported = { $imported } di { $count }
import-stack-library = { $count } simili in libreria
import-stack-open-hint = Clicca per mostrarle tutte
import-stack-close-hint = Clicca per nasconderle di nuovo
import-stack-compare = Confronta…
import-stack-compare-hint = Confronta queste foto affiancate (barra spaziatrice)
import-stack-keep-all = Conserva tutte
import-stack-keep-all-hint = Importale tutte, anche i file identici, e non trovarle più insieme
import-stack-collapse = Comprimi
import-stack-collapse-hint = Mostrale di nuovo come un unico gruppo (Esc)

# Comparing the photos of a group with the best one so far. The best photo is on
# the left, and the photo to decide about is on the right.
import-group-best = Migliore finora
import-group-number = Gruppo { $number } di { $total }
import-group-counts = { $kept } conservate · { $skipped } saltate · { $undecided } non decise
import-group-previous-hint = Gruppo precedente (tasto freccia su)
import-group-next-hint = Gruppo successivo (tasto freccia giù)
import-group-skip = Salta
import-group-skip-text = Non importare la foto a destra
import-group-skip-hint = Il file resta dove è
import-group-keep = Conserva
import-group-keep-text = Importa entrambe e non trovarle più insieme
import-group-keep-hint = Anche le foto senza decisione vengono importate, ma la Libreria le ritrova
import-group-better = Migliore
import-group-better-text = Confronta le altre con la foto a destra
import-group-better-hint = Diventa la foto migliore finora. Decidi più tardi sulla precedente
import-group-undecided = Non decisa
import-group-skip-rest = Salta le restanti
import-group-skip-rest-hint = Importa solo la foto migliore di questo gruppo e quelle che hai conservato
import-group-keep-rest = Conserva le restanti
import-group-keep-rest-hint = Conserva tutte le foto di questo gruppo su cui non hai deciso
import-group-undo = Annulla
import-group-undo-hint = Riprendi l'ultima decisione (Ctrl+Z, o Cmd+Z su Mac)
# A button with the key that does the same, like "Skip (X)".
import-group-with-key = { $action } ({ $key })
# The title of a photo that is clearly sharper than others of its group.
import-group-sharpest = { $title } · Più nitida
import-sharpest-hint = Chiaramente più nitida delle altre foto di questo gruppo. Controlla tu i volti, perché conta anche uno sfondo nitido
import-group-identical-hint = Solo uno di questi file viene importato, a meno che tu non ne conservi altri
import-groups-all-decided = Hai deciso su tutti i gruppi
# Develop shell: the tool tabs beside the photo. Widget and scroll identities
# use the stable DevelopTab key, never these labels.
develop-tab-looks = Aspetti
develop-tab-light = Luce
develop-tab-color = Colore
develop-tab-detail = Dettaglio
develop-tab-mask = Maschera
develop-tab-lens = Obiettivo
develop-tab-crop = Ritaglio
develop-tab-history = Cronologia
develop-tab-looks-help = Profilo fotocamera, aspetti e predefiniti
develop-tab-light-help = Esposizione, contrasto e curve
develop-tab-color-help = Bilanciamento del bianco, saturazione, bianco e nero, singoli colori e gradazione colore
develop-tab-detail-help = Nitidezza, riduzione del rumore, pelle levigata, vignettatura e grana
develop-tab-mask-help = Opacità, modalità di fusione e area del livello selezionato
develop-tab-lens-help = Correggi distorsione, aberrazioni cromatiche e angoli scuri
develop-tab-crop-help = Ritaglia, raddrizza, correggi la prospettiva, ruota o ribalta la foto
develop-tab-history-photo-help = Istantanee, passaggi di modifica e info sulla foto

# Develop photo info, in the History tab. The values are raw data: filenames, camera and lens
# metadata, coordinates, and dimensions stay verbatim.
develop-info-title = Info
develop-info-file = File
develop-info-format = Formato
develop-info-size = Dimensione
develop-info-cropped = Ritagliata
develop-info-hdr = HDR
# { $stops } is the raw number of stops, formatted by the app.
develop-info-hdr-value = Alte luci fino a { $stops } stop sopra il bianco
develop-info-taken = Scatto
develop-info-camera = Fotocamera
develop-info-lens = Obiettivo
develop-info-focal-length = Lunghezza focale
develop-info-aperture = Apertura
develop-info-iso = ISO
develop-info-shutter = Tempo di scatto
develop-info-location = Posizione
develop-info-focus-area = Area di messa a fuoco
develop-info-focus-distance = Distanza di messa a fuoco

# Develop history panel chrome.
develop-history-snapshot-name-hint = Nome istantanea
develop-history-new-snapshot = Nuova istantanea
develop-history-rename-snapshot = Rinomina istantanea
develop-history-snapshots-section = Istantanee
develop-history-steps-section = Passaggi

# Develop history step descriptors. Services deliver presentation-neutral
# descriptors, and these complete messages format them. Snapshot names, author
# names, look names, and layer names are raw values and stay verbatim in their
# arguments. Summaries take each part as a complete message in a named
# argument, so translations can reorder them.
develop-history-unedited = Non modificata
develop-history-first-edits = Prime modifiche
develop-history-back = Torna a un passaggio precedente
develop-history-one-part = { $part }
develop-history-two-parts = { $first }, { $second }
develop-history-count = { $count ->
    [one] { $count } modifica
   *[other] { $count } modifiche
}
develop-history-author = { $author }: { $step }
develop-history-part-camera-profile = Profilo fotocamera
develop-history-part-ai-noise-removal = Rimozione rumore IA
develop-history-part-repair = Riparazione
develop-history-part-lens-correction = Correzione obiettivo
develop-history-part-crop = Ritaglio
# { $kind } is a stable select key of the adjustment group, not display text.
# Shared with the adjustments panels through the same stable mapping.
develop-adjustment-name = { $kind ->
    [noise-reduction] Riduzione del rumore
    [skin] Pelle
    [white-balance] Bilanciamento del bianco
    [light] Luce
    [curves] Curve
    [mixer] Mixer colori
    [black-white] Bianco e nero
    [color] Colore
    [grading] Gradazione colore
    [sharpening] Nitidezza
    [vignette] Vignettatura
   *[grain] Grana
}
# { $slider } is a stable select key of the light slider, not display text.
develop-light-slider-name = { $slider ->
    [exposure] Esposizione
    [brightness] Luminosità
    [contrast] Contrasto
    [highlights] Alte luci
    [shadows] Ombre
    [whites] Bianchi
   *[blacks] Neri
}
# { $name } is the raw look name.
develop-history-part-look = Aspetto «{ $name }»
develop-history-part-no-look = Nessun aspetto
# { $name } is the raw layer name.
develop-history-part-layer-added-one = Aggiungi «{ $name }»
develop-history-part-layer-added-count = { $count ->
    [one] Aggiungi { $count } livello
   *[other] Aggiungi { $count } livelli
}
develop-history-part-layer-removed-one = Elimina «{ $name }»
develop-history-part-layer-removed-count = { $count ->
    [one] Elimina { $count } livello
   *[other] Elimina { $count } livelli
}
develop-history-part-layers-changed = Livelli
develop-history-part-layer-one = Livello «{ $name }»
develop-history-part-layer-order = Ordine dei livelli

# Develop editor shell: dock titles, the variant selector, and statuses.
# Variant numbers, missing add-on names, and diagnostics are raw values and
# stay verbatim in their arguments. Mixer colors use stable select keys.
develop-dock-layers = Livelli
develop-variant-original = Originale
develop-variant-copy = Copia { $number }
develop-variant-new-copy = Nuova copia virtuale
develop-variant-new-copy-hint = Modifica la stessa foto in un altro modo. Il file non viene copiato
develop-status-variant-created = Creata copia virtuale { $number }
develop-error-variant-create = Impossibile creare una copia virtuale: { $technical-details }
# { $kind } is a stable select key, not display text; { $number } is the raw
# variant number, supplied for both branches. The status keeps only these
# stable values, so it rerenders after a language change.
develop-status-variant-shown = { $kind ->
    [original] Mostrata: Originale
   *[copy] Mostrata: Copia { $number }
}
develop-error-variant-open = Impossibile aprire la copia: { $technical-details }
develop-error-histogram = Impossibile calcolare l'istogramma: { $technical-details }
develop-no-photo-open = Nessuna foto aperta
develop-background-title = Sfondo
develop-background-hint = Modifica tutta la foto. Aggiungi un livello per modificarne una parte.
develop-dust-repair-count = { $count ->
    [one] { $count } riparazione
   *[other] { $count } riparazioni
}
develop-error-preview-update = Impossibile aggiornare l'anteprima: { $technical-details }
develop-error-preview-before-update = Impossibile aggiornare prima dell'anteprima: { $technical-details }
develop-error-mask-edit = Impossibile modificare la maschera: { $technical-details }
develop-status-no-mixer-color = Non c'è un colore da cambiare. Clicca su qualcosa di meno grigio
develop-error-mixer-color-pick = Impossibile scegliere un colore del mixer: { $technical-details }
# { $color } is a stable select key of the mixer color, not display text, so
# the whole status is localized.
develop-status-mixer-color-chosen = { $color ->
    [red] Rosso scelto nel mixer colori
    [orange] Arancione scelto nel mixer colori
    [yellow] Giallo scelto nel mixer colori
    [green] Verde scelto nel mixer colori
    [aqua] Azzurro scelto nel mixer colori
    [blue] Blu scelto nel mixer colori
    [purple] Viola scelto nel mixer colori
   *[magenta] Magenta scelto nel mixer colori
}
# { $names } are the raw missing add-on names, joined only at render.
develop-missing-add-ons-warning = Questa foto appare diversa dove è stata modificata. Non su questo computer: { $names }

# Adjustments panel. Section titles reuse develop-adjustment-name and the seven
# light sliders reuse develop-light-slider-name. Kelvin values, pixel and degree
# units, and the numeric curve readout are raw values and stay verbatim.
develop-wb-pick-gray = Campiona grigio
develop-wb-pick-gray-hint = Clicca su qualcosa nella foto che dovrebbe essere grigio
develop-wb-kelvin = Kelvin
develop-wb-presets = Predefiniti:
# { $preset } is a stable select key of a white-balance preset, not display
# text. { $name } is the raw preset name, shown verbatim by the `other` branch
# so an unknown future preset is never mislabeled as a known one.
develop-wb-preset-name = { $preset ->
    [daylight] Luce diurna
    [cloudy] Nuvoloso
    [shade] Ombra
    [tungsten] Tungsteno
    [fluorescent] Fluorescente
    [flash] Flash
   *[other] { $name }
}
develop-wb-temperature = Temperatura
develop-wb-tint = Tinta
# { $channel } is a stable select key of a curve channel. RGB is a technical
# token and stays unchanged in every catalog.
develop-channel-name = { $channel ->
    [rgb] RGB
    [red] Rosso
    [green] Verde
   *[blue] Blu
}
# { $name } is a complete channel-name message.
develop-channel-edited = { $name } •
develop-curve-remove-point = Rimuovi punto
develop-curve-remove-point-hint = Clicca la curva per aggiungere o selezionare un punto
develop-mixer-not-used-bw = Non usato in bianco e nero
develop-sharpening-amount = Intensità
develop-sharpening-radius = Raggio
develop-sharpening-threshold = Soglia
develop-sharpening-hint = Raggio: dimensione dei dettagli. Soglia: esclude rumore e aree lisce.
develop-noise-luminance = Luminanza
develop-noise-keep-detail = Mantieni dettaglio
develop-noise-color = Colore
develop-skin-smoothness = Levigatezza
develop-skin-even-color = Colore uniforme
develop-skin-keep-pores = Mantieni pori
develop-skin-size = Dimensione
develop-skin-hint = Per un livello che seleziona la pelle. Colore uniforme: attenua le aree rosse. Dimensione: della più grande irregolarità nella foto, circa la larghezza di un brufolo.
develop-vignette-amount = Intensità
develop-vignette-midpoint = Punto medio
develop-vignette-roundness = Rotondità
develop-vignette-feather = Sfumatura
develop-vignette-hint = Punto medio: distanza dal centro. Rotondità: a sinistra un rettangolo, a destra un cerchio. Sfumatura: quanto è morbido il bordo.
develop-grain-amount = Intensità
develop-grain-size = Dimensione
develop-grain-roughness = Ruvidità
develop-grain-hint = Ingrandisci al 100% per valutarla. Le immagini piccole ne mostrano meno.
develop-color-vibrance = Vividezza
develop-color-saturation = Saturazione
develop-slider-reset-hint = Doppio clic per reimpostare

# Color tools: the color mixer, color grading, and black and white.
# { $color } is a stable select key of a mixer color, not display text.
develop-mixer-color-name = { $color ->
    [red] Rosso
    [orange] Arancione
    [yellow] Giallo
    [green] Verde
    [aqua] Azzurro
    [blue] Blu
    [purple] Viola
   *[magenta] Magenta
}
develop-pick-from-photo = Campiona dalla foto
develop-mixer-pick-hint = Clicca un colore nella foto per sceglierlo qui
develop-mixer-hue = Tonalità
# { $before } and { $after } are stable select keys of the neighboring mixer
# colors. English lowercases the color names here, unlike the standalone labels.
develop-mixer-hue-hint = Sinistra: più { $before ->
    [red] rosso
    [orange] arancione
    [yellow] giallo
    [green] verde
    [aqua] azzurro
    [blue] blu
    [purple] viola
   *[magenta] magenta
}. Destra: più { $after ->
    [red] rosso
    [orange] arancione
    [yellow] giallo
    [green] verde
    [aqua] azzurro
    [blue] blu
    [purple] viola
   *[magenta] magenta
}.
develop-mixer-saturation = Saturazione
develop-mixer-luminance = Luminanza
# { $tone } is a stable select key of a grading tone, not display text.
develop-tone-name = { $tone ->
    [shadows] Ombre
    [midtones] Mezzi toni
   *[highlights] Alte luci
}
develop-grading-wheel-hint = Trascina nella ruota per aggiungere un colore. Il doppio clic lo rimuove
develop-grading-hue = Tonalità
develop-grading-saturation = Saturazione
develop-grading-luminance = Luminanza
develop-grading-blending = Miscelatura
develop-grading-balance = Bilanciamento
develop-grading-hint = Miscelatura: quanto si sovrappongono i toni. Bilanciamento: a sinistra contano più toni come ombre, a destra come alte luci.
develop-bw-remove-color = Rimuovi colore
develop-bw-remove-color-hint = La gradazione colore funziona ancora, ad esempio per il seppia
develop-bw-filter = Filtro
# { $filter } is a stable select key of a black-and-white filter, not display
# text. { $name } is the raw filter name, shown verbatim by the `other` branch
# so an unknown value is never mislabeled as a known filter.
develop-bw-filter-name = { $filter ->
    [none] Nessuno
    [yellow] Giallo
    [orange] Arancione
    [red] Rosso
    [green] Verde
    [blue] Blu
   *[other] { $name }
}
develop-bw-filter-custom = Personalizzato
develop-bw-filter-hint = Come un filtro colorato davanti all'obiettivo

# Hue-range wheel for masks. The degree unit and the color readout are raw.
develop-hue-pick-hint = Clicca un colore nella foto per spostare lì l'intervallo
develop-hue-wheel-hint = Trascina l'intervallo su altri colori, i suoi lati per allargarlo e le sue curve per scegliere quanto sono saturi i colori.{ "\u000A" }Il grigio è al centro. Clicca fuori per spostare lì l'intervallo
develop-hue-hue = Tonalità
develop-hue-width = Larghezza
develop-hue-least-saturated = Meno satura
develop-hue-most-saturated = Più satura
develop-hue-smoothness = Levigatezza
develop-error-hue-pick = Impossibile campionare un colore: { $technical-details }
develop-status-hue-gray = Questo è grigio. Clicca su qualcosa con un colore

# Grey picker for the white balance. The RGB percent readout is a raw technical
# value and stays verbatim.
develop-error-grey-pick = Impossibile campionare il bilanciamento del bianco: { $technical-details }
develop-status-grey-too-dark = Troppo scuro per vedere un colore lì. Clicca su un grigio più chiaro
develop-status-grey-too-bright = Troppo chiaro lì, quindi il suo colore va perso. Clicca su un grigio più scuro
develop-status-grey-out-of-range = Questo colore è troppo intenso per diventare grigio. Il bilanciamento del bianco è al limite
develop-status-grey-set = Bilanciamento del bianco impostato
develop-grey-hint-too-dark = Troppo scuro
develop-grey-hint-too-bright = Troppo chiaro
develop-grey-hint-gray = Già grigio
develop-grey-hint-colorful = Troppo colorato
develop-grey-hint-click = Clicca per renderlo grigio

# Histogram. The style choices reuse histogram-brightness and the raw RGB token.
develop-histogram-hint = Clicca per alternare tra colori e luminosità
# { $stops } is the raw number of stops above white.
develop-histogram-hint-hdr = Clicca per alternare tra colori e luminosità{ "\u000A" }A destra della linea chiara: alte luci più luminose del bianco, fino a { $stops ->
    [one] { $stops } stop
   *[other] { $stops } stop
}
# { $kind } is a stable select key (shadows/highlights); { $percent } is the raw
# formatted percentage or dash.
develop-histogram-clipping = { $kind ->
    [shadows] Ombre
   *[highlights] Alte luci
} { $percent }
develop-histogram-clipping-shadows-hint = Ombre: parte della foto con dettagli persi in almeno un canale colore
develop-histogram-clipping-highlights-hint = Alte luci: parte della foto con dettagli persi in almeno un canale colore
develop-histogram-clipping-highlights-hdr-hint = Alte luci: parte della foto più luminosa di quanto questo schermo possa mostrare

# AI noise removal. The raw fallback problem text goes only through
# technical-details in the localized wrapper.
develop-denoise-toggle = Rimozione rumore IA
develop-denoise-toggle-hint = Per foto scattate con poca luce. Una rete neurale su questo computer rimuove il rumore e conserva i dettagli. La foto non viene inviata da nessuna parte
develop-denoise-amount = Intensità
# { $percent } is the raw formatted progress percentage.
develop-denoise-progress = Rimozione del rumore… { $percent }%
develop-error-denoise = Impossibile rimuovere il rumore: { $technical-details }
develop-status-denoise-fallback = Rumore rimosso senza la scheda grafica, più lento ({ $technical-details })

# Dodge and burn choices. The stored layer names are raw persisted values and
# are never localized; only the choice labels are.
develop-dodge-burn-title = Schiarisci e brucia
# { $change } is a stable select key (dodge/burn), not display text.
develop-dodge-burn-change = { $change ->
    [dodge] Schiarisci
   *[burn] Brucia
}
develop-dodge-burn-dodge-hint = Rende parti della foto più chiare
develop-dodge-burn-burn-hint = Rende parti della foto più scure
develop-dodge-burn-change-label = Cambia
# { $tones } is a stable select key of the reacting brightness range.
develop-dodge-burn-tones = { $tones ->
    [all] Tutti i toni
    [shadows] Ombre
    [midtones] Mezzi toni
   *[highlights] Alte luci
}
develop-dodge-burn-tones-hint = Quali parti reagiscono, in base alla loro luminosità nella foto non modificata
develop-dodge-burn-hint = Ripassa su un punto per renderlo più intenso. Alt ne rimuove un po'.

# Color chart camera profiles. The editable default profile name and the made
# profile's name are raw persisted values and stay verbatim. Unknown chart
# diagnostics appear only as technical details.
develop-chart-new-profile = Nuovo profilo da una carta colore…
develop-chart-new-profile-hint = Crea un profilo per la tua fotocamera da una foto di una carta colore con 24 campioni, come la Calibrite ColorChecker Passport Photo 2
develop-chart-not-found = Nessuna carta colore trovata. Sposta gli angoli sui suoi campioni
develop-error-chart-search = Impossibile cercare una carta colore: { $technical-details }
develop-chart-title = Profilo da una carta colore
develop-chart-searching = Ricerca della carta…
# { $before } and { $after } are the raw formatted average color differences.
develop-chart-difference = Differenza colore media in questa foto: { $before } senza e { $after } con il profilo
develop-chart-difference-hint = Misurata sui 24 campioni con il bilanciamento del bianco corretto (CIEDE2000). Circa 1 è appena visibile
# { $best } is the raw formatted achievable difference.
develop-chart-cast-warning = ⚠ Il bilanciamento del bianco della fotocamera non è adatto a questa luce. Se lo imposti nella fotocamera e scatti di nuovo le foto, la differenza può essere { $best }
# { $kind } is a stable select key of the chart problem, not display text. The
# four domain branches keep the exact warning messages; `other` is for
# unstructured errors and shows the raw diagnostic as technical details.
develop-chart-problem = { $kind ->
    [not-found] ⚠ La carta non è in questo punto. Sposta gli angoli su quelli dei 24 campioni colore
    [too-bright] ⚠ Il campione bianco è troppo luminoso per essere misurato. Scatta la foto con meno esposizione
    [too-dark] ⚠ La carta è troppo scura. Scatta la foto con più esposizione
    [unusable] ⚠ Nessun profilo è adatto a questi colori. Scatta la foto con luce uniforme senza riflessi
   *[other] ⚠ { $technical-details }
}
develop-chart-move-corners = Sposta gli angoli su quelli dei 24 campioni colore
develop-chart-name = Nome
develop-chart-set-wb = Imposta il bilanciamento del bianco
develop-chart-set-wb-hint = Rende grigi i campioni grigi in questa foto
develop-chart-set-exposure = Imposta l'esposizione
develop-chart-set-exposure-hint = Dà ai campioni grigi la luce che riflettono, 18% per il grigio medio
develop-chart-make-profile = Crea profilo
develop-chart-find-again = Trova di nuovo
# { $name } is the raw made-profile name.
develop-chart-profile-made = Creato il profilo «{ $name }». Puoi copiarlo sulle altre foto con questa luce
# { $kind } is a stable select key of the chart problem, not display text. The
# four domain branches keep "Failed to make the profile: <problem>" exactly;
# `other` shows the raw diagnostic as technical details. This is the status-bar
# operation error, distinct from the canvas warning develop-chart-problem.
develop-error-chart-profile = { $kind ->
    [not-found] Impossibile creare il profilo: la carta non è in questo punto. Sposta gli angoli su quelli dei 24 campioni colore
    [too-bright] Impossibile creare il profilo: il campione bianco è troppo luminoso per essere misurato. Scatta la foto con meno esposizione
    [too-dark] Impossibile creare il profilo: la carta è troppo scura. Scatta la foto con più esposizione
    [unusable] Impossibile creare il profilo: nessun profilo è adatto a questi colori. Scatta la foto con luce uniforme senza riflessi
   *[other] Impossibile creare il profilo: { $technical-details }
}
# Raw fallback when a non-chart ServiceError has no shared structured mapping.
develop-error-chart-profile-fallback = Impossibile creare il profilo: { $technical-details }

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
    [standard] Standard
    [neutral] Neutro
    [flat] Piatto
    [linear] Lineare
    [embedded] Dalla foto
   *[file] { $name }
}
develop-profile-hint = { $profile ->
    [standard] I colori e il contrasto adatti alla fotocamera
    [neutral] Meno contrasto, con più dettagli nelle aree scure e chiare
    [flat] Poco contrasto, come inizio per le tue modifiche
    [linear] La luce come è stata misurata, che appare scura
    [embedded] Il profilo che la fotocamera o un'altra applicazione ha memorizzato
   *[file] Un profilo importato
}
# { $camera-kind } is "known" with the raw camera name in { $camera }, or "any".
develop-profile-imported-hint = { $camera-kind ->
    [known] Un profilo importato per { $camera }
   *[any] Un profilo importato per qualsiasi fotocamera
}

# Copy, paste, reset, and profile choice in the Develop toolbar and the Library
# edits menu. RAW is a technical token.
develop-copy-edits = Copia modifiche
develop-copy-edits-hint = Copia le regolazioni, l'aspetto e il profilo fotocamera di questa foto. Non i suoi livelli, ritaglio, correzione obiettivo e riparazioni
develop-paste-edits = Incolla modifiche
develop-paste-edits-hint = Usa le regolazioni copiate per questa foto
develop-paste-edits-disabled-hint = Copia prima le modifiche di un'altra foto
develop-paste-edits-hint-selection = Usa le modifiche copiate per tutte le foto selezionate
develop-paste-edits-disabled-hint-selection = Copia prima le modifiche di una foto
develop-paste-repairs = Incolla riparazioni
develop-use-preset-menu = Usa predefinito
develop-reset-edits = Reimposta modifiche…
develop-camera-profile-menu = Profilo fotocamera
develop-camera-profile-disabled-hint = Solo le foto RAW hanno un profilo fotocamera
# { $count } is the numeric number of copied settings.
develop-status-copied-settings = { $count ->
    [one] Copiata { $count } impostazione
   *[other] Copiate { $count } impostazioni
}
develop-status-nothing-to-copy = Questa foto non ha regolazioni da copiare
develop-error-copy-edits = Impossibile copiare le regolazioni: { $technical-details }
develop-status-nothing-to-paste = Niente da incollare. Copia prima le modifiche di una foto
develop-error-change-edits = Impossibile modificare le modifiche: { $technical-details }
# { $count } is the numeric number of photos being checked.
develop-status-checking-profile = Controllo del profilo fotocamera per { $count ->
    [one] { $count } foto
   *[other] { $count } foto
}…
develop-error-check-profile = Impossibile controllare il profilo fotocamera: { $technical-details }

# The result of a change of edits, mapped from the owned PendingOperation
# descriptor in edit_presets.rs. { $changed }, { $unfit }, and { $failed } are
# numeric arguments with their own plurals; { $unfit-kind } and { $failed-kind }
# are stable select keys ("zero"/"nonzero") that include or omit the complete
# clauses. { $settings } is the numeric number of pasted settings; { $name } is
# the raw camera-profile or preset name.
develop-status-pasted = { $settings ->
    [one] Incollata { $settings } impostazione
   *[other] Incollate { $settings } impostazioni
} in { $changed ->
    [one] { $changed } foto
   *[other] { $changed } foto
}{ $unfit-kind ->
    [zero] { "" }
   *[nonzero] { ". " }{ $unfit ->
        [one] { $unfit } foto non può usare il profilo fotocamera
       *[other] { $unfit } foto non possono usare il profilo fotocamera
    }
}{ $failed-kind ->
    [zero] { "" }
   *[nonzero] { ". " }{ $failed ->
        [one] { $failed } foto non riuscita
       *[other] { $failed } foto non riuscite
    }
}
develop-status-profile-used = Usato il profilo fotocamera «{ $name }» per { $changed ->
    [one] { $changed } foto
   *[other] { $changed } foto
}{ $unfit-kind ->
    [zero] { "" }
   *[nonzero] { ". " }{ $unfit ->
        [one] { $unfit } foto non può usare il profilo fotocamera
       *[other] { $unfit } foto non possono usare il profilo fotocamera
    }
}{ $failed-kind ->
    [zero] { "" }
   *[nonzero] { ". " }{ $failed ->
        [one] { $failed } foto non riuscita
       *[other] { $failed } foto non riuscite
    }
}
develop-status-preset-used = Usato «{ $name }» per { $changed ->
    [one] { $changed } foto
   *[other] { $changed } foto
}{ $unfit-kind ->
    [zero] { "" }
   *[nonzero] { ". " }{ $unfit ->
        [one] { $unfit } foto non può usare il profilo fotocamera
       *[other] { $unfit } foto non possono usare il profilo fotocamera
    }
}{ $failed-kind ->
    [zero] { "" }
   *[nonzero] { ". " }{ $failed ->
        [one] { $failed } foto non riuscita
       *[other] { $failed } foto non riuscite
    }
}
develop-status-reset = { $changed ->
    [one] Reimpostata { $changed } foto
   *[other] Reimpostate { $changed } foto
}{ $unfit-kind ->
    [zero] { "" }
   *[nonzero] { ". " }{ $unfit ->
        [one] { $unfit } foto non può usare il profilo fotocamera
       *[other] { $unfit } foto non possono usare il profilo fotocamera
    }
}{ $failed-kind ->
    [zero] { "" }
   *[nonzero] { ". " }{ $failed ->
        [one] { $failed } foto non riuscita
       *[other] { $failed } foto non riuscite
    }
}
# When nothing changed, the operation does not appear. { $unfit-kind } chooses
# between the two bases; the failed clause follows either.
develop-status-nothing-changed = { $unfit-kind ->
    [zero] Niente è cambiato. Le foto sono già così
   *[nonzero] Niente è cambiato. { $unfit ->
        [one] { $unfit } foto non può usare il profilo fotocamera
       *[other] { $unfit } foto non possono usare il profilo fotocamera
    }
}{ $failed-kind ->
    [zero] { "" }
   *[nonzero] { ". " }{ $failed ->
        [one] { $failed } foto non riuscita
       *[other] { $failed } foto non riuscite
    }
}

# The reset confirmation, with complete title, text, and accept messages.
# { $count } is the numeric number of photos to reset.
develop-reset-question = Reimpostare le modifiche di { $count ->
    [one] { $count } foto
   *[other] { $count } foto
}?
develop-reset-text = Regolazioni, livelli, ritaglio e riparazioni vengono rimossi. La cronologia di ogni foto in Sviluppo conserva le modifiche precedenti.
develop-reset-accept = Reimposta modifiche

# The presets panel and its save and manage dialogs. DialogCancel is shared;
# the action labels are scoped to the Develop dialogs.
develop-presets-title = Predefiniti
develop-save-as-preset = Salva come predefinito…
develop-save-as-preset-hint = Salva le regolazioni e l'aspetto per altre foto
develop-save-as-preset-disabled-hint = Questa foto non ha regolazioni da salvare
develop-rename-or-delete = Rinomina o elimina…
develop-no-presets = Nessun predefinito salvato
develop-save-preset-title = Salva come predefinito
develop-preset-name-hint = Nome
develop-preset-replace-warning = Questo sostituisce il predefinito con lo stesso nome
develop-action-save = Salva
develop-action-replace = Sostituisci
develop-action-rename = Rinomina
develop-action-delete = Elimina
develop-action-close = Chiudi
develop-action-import = Importa…
develop-action-export = Esporta…
develop-action-export-all = Esporta tutto…
# { $name } is the raw preset name.
develop-status-preset-saved = Predefinito «{ $name }» salvato
# { $name } is the raw new preset name.
develop-status-preset-renamed = Predefinito rinominato in «{ $name }»
develop-status-preset-name-taken = Esiste già un predefinito con questo nome
develop-error-preset-rename = Impossibile rinominare il predefinito: { $technical-details }
# { $name } is the raw deleted preset name.
develop-status-preset-deleted = Predefinito «{ $name }» eliminato
develop-error-import-presets-save = Impossibile salvare i predefiniti di importazione: { $technical-details }
develop-error-presets-save = Impossibile salvare i predefiniti: { $technical-details }
# A standalone count label beside a preset name in the manage list, formatted
# immediately for that widget, never embedded in a status sentence.
develop-setting-count = { $count ->
    [one] { $count } impostazione
   *[other] { $count } impostazioni
}

# The shared manage list of preset_dialog.rs.
develop-manage-empty = Niente è salvato
develop-rename-disabled-hint = Inserisci un nome non ancora usato

# Layer templates: the toolbar menu, the dialogs, the reports, and the
# mask-doubt signs. Template names and paths are raw values; raw name lists are
# joined only as raw list values when the status is rendered.
develop-add-layer-template-menu = Aggiungi modello di livello
develop-templates-menu = Modelli
develop-templates-menu-hint = Usa gli stessi livelli in più foto
develop-no-templates = Nessun modello
develop-save-as-template = Salva come modello…
develop-save-as-template-hint = Salva i livelli con le loro maschere per usarli in altre foto
develop-save-as-template-disabled-hint = Questa foto non ha livelli
develop-manage-templates = Gestisci modelli…
# { $count } is the numeric number of layers the template adds.
develop-template-add-hint = Aggiungi { $count ->
    [one] { $count } livello
   *[other] { $count } livelli
}
# A standalone count label beside a template name in the manage list, formatted
# immediately for that widget, never embedded in a status sentence.
develop-layer-count = { $count ->
    [one] { $count } livello
   *[other] { $count } livelli
}
# { $doubt } is a stable select key of the mask doubt; the click instruction is
# part of the complete hint message, after the line break.
develop-mask-doubt-hint = { $doubt ->
    [painted] Questa maschera è stata dipinta per un'altra foto. Controlla se è adatto
    [found-subject] Questo è stato cercato di nuovo in questa foto. Controlla se è l'area giusta
   *[missing-subject] Non è stato trovato niente di adatto in questa foto, quindi il livello è nascosto. Scegli la sua area, poi mostra il livello
}.{ "\u000A" }Clicca per rimuovere questo segno.
# { $added } and { $missing } are numeric; { $missing-kind } and { $check-kind }
# are stable select keys ("zero"/"nonzero") for the complete clauses.
develop-status-layers-added = { $added ->
    [one] Aggiunto { $added } livello
   *[other] Aggiunti { $added } livelli
}{ $missing-kind ->
    [zero] { "" }
   *[nonzero] { ". " }{ $missing ->
        [one] { $missing } livello senza un'area corrispondente è nascosto
       *[other] { $missing } livelli senza un'area corrispondente sono nascosti
    }
}{ $check-kind ->
    [zero] { "" }
   *[nonzero] { ". " }Controlla le maschere contrassegnate con ⚠
}
develop-layer-templates-title = Modelli di livelli
# { $name } is the raw template name.
develop-status-template-saved = Modello «{ $name }» salvato
# { $name } is the raw new template name.
develop-status-template-renamed = Modello rinominato in «{ $name }»
# { $name } is the raw deleted template name.
develop-status-template-deleted = Modello «{ $name }» eliminato
develop-status-no-layers-to-save = Non ci sono livelli da salvare
develop-error-template-save = Impossibile salvare il modello: { $technical-details }
develop-error-templates-save = Impossibile salvare i modelli: { $technical-details }
develop-error-templates-import = Impossibile importare i modelli di livelli: { $technical-details }
# { $count } is the numeric number of imported templates; { $path } is the raw
# path; { $renamed-kind } and { $mask-check-kind } are stable select keys;
# { $names } are the raw final template names, joined only at render.
develop-status-templates-imported = { $count ->
    [one] Importato { $count } modello
   *[other] Importati { $count } modelli
} da { $path }{ $renamed-kind ->
    [zero] { "" }
   *[nonzero] { ". " }Conflitti rinominati; nomi finali: { $names }
}{ $mask-check-kind ->
    [zero] { "" }
   *[nonzero] { ". " }Controlla le maschere contrassegnate ⚠ dopo averle applicate
}
develop-status-template-gone = Un modello non è più salvato
# { $count } is the numeric number of exported templates; { $path } is raw.
develop-status-templates-exported = { $count ->
    [one] Esportato { $count } modello
   *[other] Esportati { $count } modelli
} in { $path }
develop-error-templates-export = Impossibile esportare i modelli di livelli: { $technical-details }
# { $name } is the raw template name.
develop-status-adding-template = Aggiunta di «{ $name }»…
# { $name } is the raw template name; { $count } is the numeric photo count.
develop-status-adding-template-to = Aggiunta di «{ $name }» a { $count ->
    [one] { $count } foto
   *[other] { $count } foto
}…
develop-error-add-layers = Impossibile aggiungere i livelli: { $technical-details }
# { $changed }, { $check }, and { $failed } are numeric; { $check-kind } and
# { $failed-kind } are stable select keys ("zero"/"nonzero").
develop-status-templates-added = Aggiunti livelli a { $changed ->
    [one] { $changed } foto
   *[other] { $changed } foto
}{ $check-kind ->
    [zero] { "" }
   *[nonzero] { ". " }Controlla le maschere di { $check ->
        [one] { $check } foto
       *[other] { $check } foto
    } in Sviluppo, contrassegnate con ⚠
}{ $failed-kind ->
    [zero] { "" }
   *[nonzero] { ". " }{ $failed ->
        [one] { $failed } foto non riuscita
       *[other] { $failed } foto non riuscite
    }
}
# The app-supplied filter name of the native template file dialogs. The default
# filename payloads stay unchanged raw values.
develop-template-file-filter = Modelli di livelli
develop-save-template-title = Salva livelli come modello
develop-template-name-hint = Nome, come Ritratto
# { $count } is the raw numeric number of selected layers.
develop-template-only-selected = Solo quelli selezionati ({ $count })
# { $count } is the raw numeric number of all layers.
develop-template-whole-stack = L'intero gruppo ({ $count })
develop-template-masks-note = Anche le maschere vengono salvate. Soggetti, persone e cielo vengono cercati di nuovo in ogni foto.
develop-template-replace-warning = Questo sostituisce il modello con lo stesso nome

# The lens panel. Lens names, camera names, and diagnostics are raw values and
# stay verbatim. Unit suffixes (" mm", "f/…") and the numeric slider formats
# stay raw, like the other Develop units. The *-kind arguments are stable
# select keys, so each text is one complete message whose branches a
# translation can reword.
develop-lens-correct = Correggi l'obiettivo
develop-lens-correct-hint = Disattiva per confrontare. Le impostazioni vengono conservate.
develop-lens-profile-title = Profilo
develop-lens-manual-title = Manuale
develop-lens-reset = Reimposta
develop-lens-fringes-title = Aberrazioni ai bordi luminosi
develop-lens-zoom-hint = Ingrandisci al 100% per valutarle.
develop-lens-applies-hint = Si applica a tutta la foto, prima di tutti i livelli.
# Slider labels shared by the manual group and the profile amounts.
develop-lens-distortion = Distorsione
develop-lens-corners = Angoli
develop-lens-red-cyan = Rosso / Ciano
develop-lens-blue-yellow = Blu / Giallo
develop-lens-purple = Viola
develop-lens-green = Verde
develop-lens-use-profile = Usa profilo obiettivo
develop-lens-use-profile-hint = Da Lensfun, da un profilo XML importato o dalla foto stessa
develop-lens-choose = Scegli obiettivo…
# The hover text of the Import… button (develop-action-import).
develop-lens-import-hint = Importa profili obiettivo Lensfun XML o XML.GZ
develop-lens-source-database = Database
develop-lens-source-database-hint = Da Lensfun o da un profilo che hai importato
develop-lens-source-embedded = Dalla foto
# Also the weak text below an embedded profile; same words, one message.
develop-lens-source-embedded-hint = Memorizzato nella foto dalla fotocamera
# { $name } is the raw detected lens name.
develop-lens-found = Trovato: { $name }
develop-lens-photo-contains-profile = La foto contiene un profilo.
# { $stored-kind } is "known" with the raw stored lens name in { $lens }, or
# "unknown" without one.
develop-lens-not-found = { $stored-kind ->
    [known] Non trovato con certezza: { $lens }
   *[unknown] La foto non contiene il nome dell'obiettivo.
}
develop-lens-finished-photo-hint = Molte fotocamere correggono già le foto finite. Controlla prima le linee dritte.
develop-lens-search-hint = Cerca, ad esempio: 24-70 2.8
# { $source } is a stable select key ("imported"/"lensfun"); { $name } is the
# raw lens name, shown verbatim by both branches.
develop-lens-choice-name = { $source ->
    [imported] { $name } (importato)
   *[lensfun] { $name }
}
# { $found-kind } is a stable select key ("none"/"some"/"capped"); { $count }
# and { $shown } are numeric.
develop-lens-search-count = { $found-kind ->
    [none] Nessun obiettivo trovato
    [some] { $count } trovati
   *[capped] { $shown } di { $count } mostrati
}
develop-lens-focal-length-hint = Lunghezza focale
develop-lens-aperture-hint = Apertura. Necessaria per correggere gli angoli scuri
# { $profile-kind } is a stable select key ("embedded"/"database").
develop-lens-amount-missing-hint = { $profile-kind ->
    [embedded] La foto non lo contiene o non in una forma nota
   *[database] Non misurato per questo obiettivo
}
develop-lens-remove-fringes = Rimuovi aberrazioni cromatiche
develop-error-lens-correction = Questa correzione obiettivo non può essere usata: { $technical-details }
develop-status-lens-profile-unusable = Questo profilo obiettivo non può essere usato per questa foto
develop-error-lens-profiles-import = Impossibile importare i profili obiettivo: { $technical-details }
# The app-supplied filter name of the native lens-profile file dialog.
develop-lens-file-filter = Profili XML Lensfun
develop-status-lens-profile-already-imported = Questo file di profilo obiettivo è già importato
# The structured import report. { $added } and { $more } are numeric;
# { $renamed-shape } is a stable select key ("none"/"one"/"two"/"three"/
# "more") that selects how many raw old/new name pairs the message shows, so
# no renamed list is flattened into an English string. The string literals
# keep the exact spaces and punctuation of the previous status.
develop-status-lens-profiles-imported = { $added ->
    [one] Importata { $added } voce di profilo obiettivo
   *[other] Importate { $added } voci di profilo obiettivo
}{ $renamed-shape ->
    [none] { "" }
    [one] { "; rinominate " }«{ $old-1 }» → «{ $new-1 }»
    [two] { "; rinominate " }«{ $old-1 }» → «{ $new-1 }», «{ $old-2 }» → «{ $new-2 }»
    [three] { "; rinominate " }«{ $old-1 }» → «{ $new-1 }», «{ $old-2 }» → «{ $new-2 }», «{ $old-3 }» → «{ $new-3 }»
   *[more] { "; rinominate " }«{ $old-1 }» → «{ $new-1 }», «{ $old-2 }» → «{ $new-2 }», «{ $old-3 }» → «{ $new-3 }» e altre { $more }
}

# The look panel. Look and profile names, camera names, and diagnostics are
# raw values and stay verbatim. Camera-profile presentation reuses the shared
# develop-profile-* messages through develop::profile_text.
develop-look-profile-label = Profilo fotocamera
develop-look-profile-label-hint = Come la luce misurata dalla fotocamera diventa colori
# The raw file diagnostic is identified as technical details.
develop-look-profile-not-used = ⚠ Il profilo non è usato: { $technical-details }
# { $camera } is the raw camera name.
develop-look-default-for-camera = Usa per nuove foto da { $camera }
# { $group } is a stable select key ("color"/"film"/"cinema"/"black-white"/
# "imported") of the look group, never the translated label.
develop-look-group = { $group ->
    [color] Colore
    [film] Film
    [cinema] Cinema
    [black-white] B&N
   *[imported] Importati
}
develop-look-empty-hint = Importa tabelle colore (.cube) per usarle qui.
# The hover text of the Import… button (develop-action-import).
develop-look-import-button-hint = Tabelle colore (.cube) e profili fotocamera (.dcp)
# { $name } is the raw look name; the raw file diagnostic is identified as
# technical details.
develop-look-not-used = ⚠ «{ $name }» non è usato: { $technical-details }
develop-look-amount = Intensità
# The display name of the tile that stands for the photo without a look. The
# functional name of that synthetic look stays unchanged.
develop-look-none = Nessuno
# { $look-kind } is "none" or "some" with the raw look name in { $name }.
develop-look-section-title = { $look-kind ->
    [none] Aspetti
   *[some] Aspetti: { $name }
}
develop-look-remove-from-list = Rimuovi dall'elenco
# { $name } is the raw shown name of the imported file. This text came from a
# Rust line-continuation literal; the whitespace is byte-identical.
develop-look-remove-hint = Rimuovi «{ $name }» dall'elenco. Le foto che lo usano restano invariate e puoi importarlo di nuovo
develop-error-look-previews = Impossibile mostrare gli aspetti: { $technical-details }
develop-error-look-list-store = Impossibile salvare l'elenco degli aspetti: { $technical-details }
develop-error-look-import = Impossibile importare l'aspetto: { $technical-details }
# The structured import status. { $kind } is a stable select key
# ("look"/"profile-camera"/"profile"); { $name } and { $camera } are raw
# values shown verbatim by the branches that use them.
develop-status-look-imported = { $kind ->
    [look] Importato l'aspetto «{ $name }»
    [profile-camera] Importato il profilo «{ $name }» per { $camera }
   *[profile] Importato il profilo «{ $name }»
}
# The app-supplied filter name of the native look file dialog.
develop-look-file-filter = Aspetti e profili fotocamera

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
develop-layers-add-menu = + Livello
develop-layers-add-question = Quale area deve modificare?
develop-layers-whole-photo = Tutta la foto
develop-layers-add-menu-hint = Aggiungi un livello con tutte le regolazioni, per tutta la foto o una parte di essa
develop-layers-action-group = Raggruppa
develop-layers-action-duplicate = Duplica
develop-layers-action-ungroup = Separa
develop-layers-save-as-template = Salva come modello…
# The toolbar button hints, combined with their shortcut by shortcut-hint.
develop-layers-group-hint = Raggruppa i livelli selezionati
develop-layers-duplicate-hint = Duplica i livelli selezionati
develop-layers-delete-hint = Elimina i livelli selezionati
develop-layers-select-first-hint = Seleziona prima un livello
develop-layers-nodes-toggle = Nodi
develop-layers-nodes-toggle-hint = Mostra livelli e maschere come nodi collegati, per spostare maschere tra livelli
# Also the hover text of the background node in the node view.
develop-layers-background-hint = Regola tutta la foto
# Also the plain hover text of the eye button in the node view.
develop-layers-show-hide = Mostra o nascondi
# { $collapsed-kind } is a stable select key ("collapsed"/"expanded").
develop-layers-group-visibility-hint = { $collapsed-kind ->
    [collapsed] Mostra i livelli di questo gruppo
   *[expanded] Nascondi i livelli di questo gruppo
}
develop-layers-color-tag-hint = Cambia colore
develop-layers-move-down-hint = Sposta giù
develop-layers-move-up-hint = Sposta su
# { $modifiers } is the raw formatted command modifier of the platform. The
# newline is byte-identical to the previous literal.
develop-layers-name-hint = Doppio clic per rinominare, clic destro per altro.{ "\u000A" }{ $modifiers }+clic e Shift+clic selezionano più livelli.
develop-layers-opacity = Opacità
develop-layers-blend-mode = Modalità di fusione
# { $count } is the numeric number of layers in the group.
develop-layers-group-count = Gruppo con { $count ->
    [one] { $count } livello
   *[other] { $count } livelli
}
develop-layers-add-for = Aggiungi un livello per

# The mask section, the mask shape settings, and the brush settings.
develop-layers-add-area-menu = + Area
develop-layers-add-area-hint = Aggiungi un'area alla maschera di questo livello
develop-layers-show-mask = Mostra maschera
develop-layers-show-mask-hint = Colora di rosso l'area mascherata. I livelli senza modifiche la mostrano sempre
develop-layers-whole-photo-mask-note = Il livello modifica tutta la foto.
develop-layers-edit-mask-hint = Modifica questa maschera
develop-layers-remove-hint = Rimuovi
develop-layers-feather = Sfumatura
develop-layers-edge-smoothness = Levigatezza dei bordi
develop-layers-edge-smoothness-hint = Ignora rumore e tessitura fine negli intervalli di luminosità e colore
develop-layers-density = Densità
develop-layers-invert = Inverti
develop-layers-linear-gradient-note = Trascina le maniglie sulla foto. L'effetto pieno inizia dal verde.
develop-layers-radial-gradient-note = Trascina le maniglie sulla foto: il verde sposta, il rosso ridimensiona, il blu ruota.
develop-layers-brush-paint = Dipingi
develop-layers-brush-paint-hint = Aggiungi alla maschera
develop-layers-brush-erase = Cancella
develop-layers-brush-erase-hint = Rimuovi dalla maschera (o tieni Alt mentre dipingi)
develop-layers-brush-clear = Pulisci
develop-layers-darkest = Più scuro
develop-layers-brightest = Più chiaro
# Also the smoothness slider of the color range in the area tools.
develop-layers-smoothness = Levigatezza
# Also the pick label of the color range in the area tools.
develop-layers-pick-from-photo = Campiona dalla foto
develop-layers-pick-luminance-hint = Clicca la foto per selezionarne la luminosità in quel punto
# This text came from a Rust line-continuation literal; the whitespace is
# byte-identical to the previous text.
develop-layers-subject-note = Selezionato per colore. Se manca qualcosa, disegna un altro riquadro con lo strumento Soggetto o dipingi con il pennello.
# Also the weak note of the people mask in the people tool.
develop-layers-sky-note = Se manca qualcosa o è troppo, aggiungi un pennello.
develop-layers-brush-size = Dimensione
develop-layers-brush-hardness = Durezza
develop-layers-brush-strength = Intensità
develop-layers-pen-pressure = Pressione della penna
develop-layers-brush-note = Trascina sulla foto per dipingere. [ e ] cambiano la dimensione.

# The area tools: the color range and the canvas note of the active tool.
develop-areas-remove-color-hint = Clicca per rimuovere
develop-areas-pick-color-hint = Clicca un colore nella foto. Shift+clic aggiunge un altro colore
develop-areas-tolerance = Tolleranza
# { $note } is a stable select key of the canvas note.
develop-canvas-note = { $note ->
    [camera-jpeg] JPEG della fotocamera
    [before] Prima
    [guides] Disegna linee lungo i bordi che devono essere verticali o orizzontali
    [repair] Clicca su una macchia o un occhio rosso, o dipingici sopra
    [brush-dodge] Dipingi per renderlo più chiaro. Alt lo annulla
    [brush-burn] Dipingi per renderlo più scuro. Alt lo annulla
    [brush] Dipingi. Alt cancella
    [linear] Trascina dall'effetto pieno a dove termina
    [radial] Trascina dal centro al bordo
    [luminance] Clicca la luminosità per selezionarla
    [range-color] Clicca il colore per selezionarlo. Shift+clic aggiunge un altro colore
    [hue] Clicca un colore o sceglilo nella ruota dei colori
    [subject] Trascina un riquadro intorno a tutto il soggetto
    [mixer-color] Clicca il colore da cambiare
    [grey] Clicca qualcosa che dovrebbe essere grigio
   *[color-chart] Sposta gli angoli su quelli dei 24 campioni colore
}

# The people tool and the retouch menu. The part and retouch names that are
# stored as layer names stay raw through parts_name and Retouch::name; these
# selects are the display mapping with stable keys.
# { $part } is a stable select key of a person part.
develop-person-part-name = { $part ->
    [person] Persona intera
    [head] Testa
    [hair] Capelli
    [clothes] Vestiti
    [face-skin] Pelle del viso
    [body-skin] Pelle del corpo
    [eyes] Occhi
    [irises] Iridi
    [eyebrows] Sopracciglia
    [lips] Labbra
   *[teeth] Denti
}
# { $part } is a stable select key of a person part.
develop-person-part-hint = { $part ->
    [person] Con vestiti e ciò che tengono
    [head] Capelli, viso, cappelli e occhiali, senza il collo
    [hair] Anche barbe, se sono lunghe
    [clothes] Tutto ciò che indossano
    [face-skin] Senza occhi, sopracciglia e bocca, ad esempio per levigarla
    [body-skin] Collo, braccia, mani e gambe
    [eyes] Tutto tra le palpebre di entrambi gli occhi
    [irises] La parte colorata di entrambi gli occhi, con le pupille
    [eyebrows] Entrambe le sopracciglia
    [lips] Senza l'interno della bocca
   *[teeth] L'interno di una bocca aperta
}
# Also the "People" menu button of the layers panel.
develop-people-name = Persone
develop-people-retouch-label = Ritocco
develop-people-remove-blemishes = Rimuovi imperfezioni
develop-people-remove-blemishes-hint = Ripara brufoli e piccole macchie sui volti. Poi puoi modificare ogni riparazione
develop-people-remove-red-eyes = Rimuovi occhi rossi
develop-people-remove-red-eyes-hint = Rendi scure le pupille che sono rosse per il flash
# { $retouch } is a stable select key. The English branches are
# byte-identical to Retouch::name, which stays the stored layer name.
develop-retouch-name = { $retouch ->
    [smooth-skin] Leviga pelle
    [brighten-eyes] Schiarisce occhi
   *[whiten-teeth] Sbianca denti
}
# { $retouch } is a stable select key, shared with develop-retouch-name. The
# smooth-skin text came from a Rust line-continuation literal; the whitespace
# is byte-identical.
develop-retouch-hint = { $retouch ->
    [smooth-skin] Aggiungi un livello che rende la pelle più uniforme e ne conserva i pori. Modificalo nella scheda Dettaglio
    [brighten-eyes] Aggiungi un livello che rende tutti gli occhi più luminosi e nitidi
   *[whiten-teeth] Aggiungi un livello che rende i denti più bianchi e meno gialli
}
develop-people-choose = Scegli persone…
develop-people-choose-hint = Trova di nuovo le persone in questa foto, per selezionarne solo alcune
develop-people-everyone = Tutti
develop-people-everyone-hint = Seleziona queste parti di tutte le persone
develop-people-person-hint = Seleziona solo questa persona. Clicca sulle altre per aggiungerle
# { $number } is the numeric 1-based index of the portrait.
develop-people-person-number = Persona { $number }

# The node view. The window title is display-only; the window keeps the
# stable identity salt "Nodes" in node_view.rs.
develop-nodes-title = Nodi
develop-nodes-photo = Foto
develop-nodes-look = Aspetto
develop-nodes-result = Risultato
develop-nodes-mask = Maschera
develop-nodes-drag-layer-hint = Trascinalo su un altro livello per cambiare l'ordine
develop-nodes-drag-mask-hint = Trascinala su un altro livello per usarla lì. Se quello ha una maschera, vengono scambiate
# The node summary wrappers take each part as a complete message or raw value
# in a named argument, so translations reorder the parts instead of
# assembling fragments; a single part needs no wrapper.
develop-nodes-summary-two = { $first } · { $second }
develop-nodes-summary-three = { $first } · { $second } · { $third }
# { $count } is the numeric number of layers in the group.
develop-nodes-layer-count = { $count ->
    [one] { $count } livello
   *[other] { $count } livelli
}
develop-nodes-mask-empty = Vuota
# { $shape } is the display name of the first mask component, formatted as a
# complete message; { $count } is the numeric number of the other ones.
develop-nodes-mask-summary = { $shape } + { $count }

# Shared selects of the layers and mask UI. The English branches are
# byte-identical to the previous Debug and literal texts.
# { $mode } is a stable select key of a blend mode.
develop-blend-mode-name = { $mode ->
    [normal] Normale
    [multiply] Moltiplica
    [screen] Schermo
    [overlay] Sovrapponi
    [soft-light] Luce soffusa
    [hard-light] Luce intensa
    [color] Colore
    [luminosity] Luminosità
    [hue] Tonalità
    [saturation] Saturazione
    [difference] Differenza
    [lighter-color] Colore più chiaro
   *[darker-color] Colore più scuro
}
# { $combine } is a stable select key of a mask combine mode.
develop-mask-combine-name = { $combine ->
    [add] Aggiungi
    [subtract] Sottrai
   *[intersect] Interseca
}
# { $shape } is a stable select key of a mask shape or area tool; { $parts }
# is the display name of the people parts, formatted as a complete message
# and used only by the people branch. The English branches are byte-identical
# to shape_name, which stays the stored functional name.
develop-mask-shape-name = { $shape ->
    [linear-gradient] Sfumatura lineare
    [radial-gradient] Sfumatura radiale
    [brightness-range] Intervallo di luminosità
    [color-range] Intervallo di colore
    [color-wheel] Ruota dei colori
    [brush] Pennello
    [subject] Soggetto
    [people] { $parts }
    [sky] Cielo
    [ai-subject] Soggetto IA
   *[ai-sky] Cielo IA
}

# Statuses of the layers, areas, people, and nodes. Counts are numeric
# arguments with plurals or stable select keys; names are raw values.
# { $count } is the numeric number of deleted layers.
develop-status-layers-deleted = { $count ->
    [one] Eliminato { $count } livello
   *[other] Eliminati { $count } livelli
}
# { $count } is the numeric number of duplicated layers.
develop-status-layers-duplicated = { $count ->
    [one] Duplicato { $count } livello
   *[other] Duplicati { $count } livelli
}
# { $count } is the numeric number of grouped layers.
develop-status-layers-grouped = { $count ->
    [one] Raggruppato { $count } livello
   *[other] Raggruppati { $count } livelli
}
develop-status-group-dissolved = Gruppo sciolto
# { $name } is the raw name of the added layer.
develop-status-layer-added = Livello aggiunto: { $name }
develop-status-looking-for-subject = Ricerca del soggetto…
develop-status-subject-selected = Soggetto selezionato. Miglioralo con altri riquadri o il pennello
develop-status-looking-for-sky = Ricerca del cielo…
develop-status-sky-selected = Cielo selezionato. Miglioralo con il pennello
# Also the label while the people mask searches in the people tool.
develop-status-looking-for-people = Ricerca di persone…
# { $found-kind } is a stable select key ("none"/"one"/"many"); { $count } is
# the numeric number of faces and is used only by the many branch.
develop-status-faces-found = { $found-kind ->
    [none] Nessun volto trovato
    [one] Un volto trovato
   *[many] { $count } volti trovati
}
develop-status-no-face-found = Nessun volto trovato. Controlla se sono selezionate le cose giuste
# { $name } is the raw stored name of the selected parts.
develop-status-parts-selected = Selezionati: { $name }. Scegli altre parti a destra
# { $moved-kind } is a stable select key ("exchanged"/"moved").
develop-status-mask-moved = { $moved-kind ->
    [exchanged] Scambiate le maschere di entrambi i livelli
   *[moved] Spostata la maschera sull'altro livello
}

# Errors of the layers, areas, people, and nodes. Structured service and task
# errors map at the app boundary; unmapped diagnostics stay raw technical
# details after the colon, byte-identical to the old contexts.
develop-error-layers-delete = Impossibile eliminare i livelli: { $technical-details }
develop-error-layers-duplicate = Impossibile duplicare i livelli: { $technical-details }
develop-error-layers-toggle = Impossibile cambiare la visibilità dei livelli: { $technical-details }
develop-error-layers-group = Impossibile raggruppare i livelli: { $technical-details }
develop-error-layers-ungroup = Impossibile separare il gruppo: { $technical-details }
# Shared by the layers panel and the node view.
develop-error-layer-toggle = Impossibile cambiare la visibilità del livello: { $technical-details }
# Shared by the layers panel and the node view.
develop-error-layer-move = Impossibile spostare il livello: { $technical-details }
develop-error-layer-color-tag = Impossibile impostare l'etichetta colore: { $technical-details }
develop-error-layer-thumbnail = Impossibile generare la miniatura del livello: { $technical-details }
develop-error-layer-rename = Impossibile rinominare il livello: { $technical-details }
develop-error-layer-opacity = Impossibile impostare l'opacità: { $technical-details }
develop-error-layer-blend-mode = Impossibile impostare la modalità di fusione: { $technical-details }
develop-error-layer-adjustments = Impossibile modificare le regolazioni: { $technical-details }
develop-error-mask-combine = Impossibile impostare la modalità di combinazione: { $technical-details }
develop-error-mask-remove = Impossibile rimuovere la maschera: { $technical-details }
develop-error-mask-feather = Impossibile impostare la sfumatura: { $technical-details }
develop-error-mask-edge-smoothness = Impossibile impostare la levigatezza dei bordi: { $technical-details }
develop-error-mask-density = Impossibile impostare la densità: { $technical-details }
develop-error-mask-invert = Impossibile invertire la maschera: { $technical-details }
# Shared by the layers panel, the area tools, and the people tool.
develop-error-mask-change = Impossibile modificare la maschera: { $technical-details }
develop-error-mask-clear-strokes = Impossibile cancellare i tratti: { $technical-details }
develop-error-mask-add = Impossibile aggiungere la maschera: { $technical-details }
develop-error-layer-add = Impossibile aggiungere il livello: { $technical-details }
develop-error-range-color-pick = Impossibile campionare un colore dell'intervallo: { $technical-details }
# Shared by the area tools and the people tool.
develop-error-nothing-selected = Niente selezionato: { $technical-details }
develop-error-nothing-changed = Niente è cambiato: { $technical-details }
develop-error-mask-move = Impossibile spostare la maschera: { $technical-details }

# The crop tool. Fixed ratio names are raw numeric readouts in Rust
# ("{long} : {short}"), so only the worded ones are catalog messages.
develop-crop-ratio-label = Rapporto
develop-crop-ratio-free = Libero
develop-crop-ratio-original = Originale
develop-crop-swap = Scambia
develop-crop-swap-hint = Scambia larghezza e altezza
develop-crop-straighten = Raddrizza
develop-crop-perspective-vertical = Verticale
develop-crop-perspective-horizontal = Orizzontale
# The turn buttons keep their icons in the catalog message, so Rust does not
# assemble the icon and the word from fragments.
develop-crop-turn-left = ⟲ Sinistra
develop-crop-turn-left-hint = Ruota di 90° in senso antiorario
develop-crop-turn-right = ⟳ Destra
develop-crop-turn-right-hint = Ruota di 90° in senso orario
develop-crop-flip = Ribalta
develop-crop-flip-hint = Scambia sinistra e destra
develop-crop-reset = Reimposta
develop-crop-reset-hint = Mostra tutta la foto come è stata scattata
# Shared by the crop and the repair tool.
develop-done = Fatto
develop-crop-done-hint = Chiudi lo strumento ritaglio (Invio)
develop-crop-straighten-by-lines = Raddrizza con linee
# { $upright } is a stable select key ("level"/"vertical"/"full"). The hints
# are complete messages: the previous ", by lines that are found in it" suffix
# is part of each branch, not assembled in Rust.
develop-crop-upright-name = { $upright ->
    [level] Livello
    [vertical] Verticale
   *[full] Completo
}
develop-crop-upright-hint = { $upright ->
    [level] Ruota solo la foto, in base alle linee che vi trova
    [vertical] Rendi paralleli muri e altre linee verticali, in base alle linee che vi trova
   *[full] Rendi parallele le linee verticali e orizzontali, in base alle linee che vi trova
}
develop-crop-draw-lines = Disegna linee
# The previous Rust line-continuation literal is byte-identical here.
develop-crop-draw-lines-hint = Disegna lungo i bordi che devono essere verticali o orizzontali. Una linea ruota la foto. Due dello stesso tipo correggono anche la prospettiva
develop-crop-remove-lines = Rimuovi linee
develop-crop-remove-lines-hint = La foto resta invariata
develop-status-crop-line-too-strong = Questa linea richiederebbe una correzione troppo forte
develop-status-looking-for-lines = Ricerca di linee…
develop-status-photo-straightened = Foto raddrizzata

# The repair tool.
develop-error-repairs-place = Impossibile posizionare le riparazioni: { $technical-details }
develop-error-repair-move = Impossibile spostare la riparazione: { $technical-details }
develop-error-repair-source-move = Impossibile spostare la sorgente: { $technical-details }
develop-error-nothing-repaired = Niente riparato: { $technical-details }
develop-error-repair-delete = Impossibile eliminare la riparazione: { $technical-details }
develop-status-repair-deleted = Riparazione eliminata
develop-error-repair-change = Impossibile modificare la riparazione: { $technical-details }
# { $number } is the raw 1-based index of the selected repair, { $count } the
# raw total number of repairs.
develop-repair-selected = Riparazione { $number } di { $count }
develop-repair-new = Nuove riparazioni
# { $kind } is a stable select key ("heal"/"clone"/"red-eye").
develop-repair-kind-name = { $kind ->
    [heal] Ripara
    [clone] Clona
   *[red-eye] Occhio rosso
}
develop-repair-kind-hint = { $kind ->
    [heal] Usa la struttura di un'altra parte, con il colore e la luminosità intorno alla macchia
    [clone] Copia un'altra parte così com'è
   *[red-eye] Rendi scura una pupilla rossa. Tutto il resto nel cerchio resta
}
develop-repair-size = Dimensione
develop-repair-softness = Morbidezza
develop-repair-other-source = Altra sorgente
develop-repair-other-source-hint = Usa un'altra parte della foto. Puoi anche trascinare il cerchio bianco
# Combined with its shortcut by shortcut-hint, like the toolbar hints.
develop-repair-delete-hint = Elimina questa riparazione
develop-repair-delete-all = Elimina tutto
develop-error-repairs-delete = Impossibile eliminare le riparazioni: { $technical-details }
# { $count } is the raw number of deleted repairs. The previous English used
# the plural for every count, also for one; that output stays byte-identical.
develop-status-repairs-deleted = Eliminate { $count } riparazioni
develop-repair-note = Le riparazioni modificano la foto sotto tutti i livelli e le regolazioni.

# The repair search.
develop-repair-search-dust = Polvere
develop-repair-search-sensitivity = Sensibilità
develop-repair-search-dust-hint = Ripara piccole macchie scure su aree lisce, ad esempio nel cielo
develop-repair-search-find-dust = Trova polvere
develop-repair-search-skin = Pelle
# The previous Rust line-continuation literal is byte-identical here.
develop-repair-search-blemishes-hint = Ripara brufoli e piccole macchie sui volti. Le talpe scure restano. Clicca un cerchio per modificare o eliminare una riparazione
develop-repair-search-find-blemishes = Trova imperfezioni
develop-repair-search-eyes = Occhi
develop-repair-search-red-eyes-hint = Rendi scure le pupille rosse per il flash. Per correggerne una a mano, scegli Occhio rosso qui sopra e cliccaci sopra
develop-repair-search-find-red-eyes = Trova occhi rossi
develop-repair-search-all = Tutte le riparazioni
develop-repair-search-copy = Copia
develop-repair-search-copy-hint = Per altre foto con la stessa polvere. Per incollare in più foto, selezionale nella Libreria e fai clic destro su una di esse
develop-repair-search-paste = Incolla
develop-repair-search-paste-hint = Ripara gli stessi punti del sensore della fotocamera in questa foto
develop-status-looking-for-dust = Ricerca di polvere…
develop-status-looking-for-blemishes = Ricerca di imperfezioni…
develop-status-looking-for-red-eyes = Ricerca di occhi rossi…
develop-status-pasting-repairs = Incollaggio delle riparazioni…
develop-status-no-repairs-to-copy = Niente da copiare. Gli occhi rossi sono in un altro punto nelle altre foto
# { $count } is the raw number of copied repairs.
develop-status-repairs-copied = { $count ->
    [one] Copiata { $count } riparazione
   *[other] Copiate { $count } riparazioni
}
develop-error-repairs-find = Impossibile trovare le riparazioni: { $technical-details }
# The search results are complete messages with raw numeric arguments, so a
# cached status renders again in another catalog. { $outside } is the raw
# number of found repairs without a source; the previous English used no noun
# for it, and that stays byte-identical.
develop-status-no-red-eyes-found = Nessun occhio rosso trovato
develop-status-no-red-eyes-found-with-outside = Nessun occhio rosso trovato. { $outside } non sono adatti a questa foto
develop-status-nothing-new-to-repair = Niente di nuovo da riparare
develop-status-nothing-new-to-repair-with-outside = Niente di nuovo da riparare. { $outside } non sono adatti a questa foto
develop-status-repairs-added = { $count ->
    [one] Aggiunta { $count } riparazione
   *[other] Aggiunte { $count } riparazioni
}
develop-status-repairs-added-with-outside = { $count ->
    [one] Aggiunta { $count } riparazione. { $outside } non sono adatti a questa foto
   *[other] Aggiunte { $count } riparazioni. { $outside } non sono adatti a questa foto
}
# { $count } is the raw number of photos to repair.
develop-status-repairing-photos = { $count ->
    [one] Riparazione di { $count } foto…
   *[other] Riparazione di { $count } foto…
}
# Shared by pasting into the open photo and into library photos.
develop-error-repairs-paste = Impossibile incollare le riparazioni: { $technical-details }
# The copy report for library photos. { $changed } is the raw number of
# changed photos, { $outside } of repairs without a source, { $failed } of
# failed photos. Each combination is a complete message; the previous English
# assembled them from fragments.
develop-status-repairs-pasted = { $changed ->
    [one] Riparata { $changed } foto
   *[other] Riparate { $changed } foto
}
develop-status-repairs-pasted-with-outside = { $changed ->
    [one] Riparata { $changed } foto
   *[other] Riparate { $changed } foto
}. { $outside ->
    [one] { $outside } riparazione non è adatta
   *[other] { $outside } riparazioni non sono adatte
}
develop-status-repairs-pasted-with-failed = { $changed ->
    [one] Riparata { $changed } foto
   *[other] Riparate { $changed } foto
}. { $failed ->
    [one] { $failed } foto non riuscita
   *[other] { $failed } foto non riuscite
}
develop-status-repairs-pasted-with-outside-and-failed = { $changed ->
    [one] Riparata { $changed } foto
   *[other] Riparate { $changed } foto
}. { $outside ->
    [one] { $outside } riparazione non è adatta
   *[other] { $outside } riparazioni non sono adatte
}. { $failed ->
    [one] { $failed } foto non riuscita
   *[other] { $failed } foto non riuscite
}

# The canvas and its zoom. { $kind } is a stable select key ("fit"/"scale");
# { $percent } is the raw numeric readout, formatted in Rust ("{:.0}") so it
# stays byte-identical; the catalog supplies the wording around it.
develop-canvas-zoom = { $kind ->
    [fit] Adatta { $percent }%
   *[scale] { $percent }%
}
develop-canvas-zoom-in-hint = Ingrandisci (rotellina)
develop-canvas-fit-hint = Adatta alla finestra (doppio clic sulla foto)
develop-canvas-zoom-out-hint = Riduci (rotellina)
# The empty canvas reuses develop-no-photo-open for its label.
develop-canvas-choose-in-library = Scegline una nella libreria

# The focus mode. { $name } is the raw stored filename of the shown photo.
# The separator and wording come from the catalog, not from Rust fragments.
develop-focus-opening = { $name }  ·  Apertura…
# { $zoom } is the complete zoom message, formatted as a named argument.
develop-focus-zoom = { $name }  ·  { $zoom }
develop-focus-before = Prima
develop-focus-before-hint = Mostra la foto senza modifiche
develop-focus-compare-hint = Non modificata a sinistra, modificata a destra
# Combined with its shortcut by shortcut-hint, like the toolbar hints.
develop-focus-show-panels = Mostra di nuovo i pannelli
# { $hint } is the complete shortcut hint, formatted as a named argument; the
# previous Rust concatenation appended " or Esc" to it.
develop-focus-exit = Esci
develop-focus-exit-hint = { $hint } o Esc

# The focus points.
develop-focus-points-name = Punti di messa a fuoco
develop-focus-points-hint = Mostra i punti di messa a fuoco della fotocamera
develop-focus-points-unavailable = La fotocamera non ha memorizzato punti di messa a fuoco in questa foto

# The camera JPEG.
develop-camera-jpeg-name = JPEG della fotocamera
develop-camera-jpeg-hint = Mostra il JPEG creato dalla fotocamera, senza le tue modifiche
develop-camera-jpeg-opening = Apertura del JPEG…
develop-error-camera-jpeg-cannot-show = Il JPEG non può essere mostrato: { $technical-details }
develop-error-camera-jpeg-show = Impossibile mostrare il JPEG: { $technical-details }

# The loupe. The "100%" corner label is a pure numeric readout and stays raw.
develop-loupe-hint = Trascina per vedere un'altra parte o clicca la foto
develop-error-loupe-update = Impossibile aggiornare la vista al 100%: { $technical-details }

# The filmstrip. All counts and dimensions are raw numbers.
develop-filmstrip-empty = La libreria non mostra foto
# { $position } is the raw 1-based position, { $count } the raw number of photos.
develop-filmstrip-position = { $position } di { $count }
# { $name } is the raw filename, { $variant } the raw copy number.
develop-filmstrip-variant = { $name }, copia { $variant }
# { $cropped } is a stable select key ("cropped"/"neutral"); { $width } and
# { $height } are the raw pixel dimensions.
develop-filmstrip-size = { $cropped ->
    [cropped] { $width } × { $height }, ritagliata
   *[neutral] { $width } × { $height }
}

# The Develop tool bar. { $tool } is a stable select key of the button name.
# Names with their own messages reuse them: People (develop-people-name),
# Before (develop-focus-before), Compare (library-compare), Undo and Redo
# (library-undo, library-redo).
develop-tool-name = { $tool ->
    [cursor] Cursore
    [repair] Riparazione
    [gray] Grigio
    [brush] Pennello
    [linear] Lineare
    [radial] Radiale
    [brightness] Luminosità
    [color] Colore
    [wheel] Ruota
    [subject] Soggetto
    [dodge] Schiarisci
    [sky] Cielo
   *[filmstrip] Pellicola
}
# Plain help messages, combined with their shortcut by shortcut-hint.
develop-tool-cursor-help = Seleziona livelli e trascina le maniglie delle maschere
develop-tool-repair-help = Rimuovi polvere, imperfezioni e linee sottili
develop-tool-grey-help = Clicca qualcosa che dovrebbe essere grigio neutro per impostare il bilanciamento del bianco
develop-tool-dodge-help = Schiarisci e brucia: dipingi parti della foto più chiare o più scure, poco alla volta
develop-tool-compare-hint = Vista divisa: non modificata a sinistra, modificata a destra. Trascina il divisore
develop-tool-filmstrip-hint = Mostra le foto della libreria qui sotto
develop-tool-export-hint = Aggiungi la foto aperta alla coda di esportazione
develop-tool-export-name = Esporta
develop-tool-mask-name = Maschera
develop-tool-people-select-label = Seleziona
# Help messages with the mask suffix. { $command } is the raw formatted COMMAND
# modifier; { $shortcut } is the raw formatted key of the action. The bound and
# unbound variants are separate complete messages, so no prelocalized fragment
# is passed into another sentence. The line break after the first line is part
# of the message, byte-identical to the previous Rust "\n".
develop-tool-brush-help = Dipingi l'area che un livello modifica ({ $shortcut }).
    Aggiunge alla maschera del livello selezionato. Se è selezionato lo sfondo, crea un livello ({ $command }+Z lo rimuove).
develop-tool-brush-help-no-shortcut = Dipingi l'area che un livello modifica.
    Aggiunge alla maschera del livello selezionato. Se è selezionato lo sfondo, crea un livello ({ $command }+Z lo rimuove).
develop-tool-linear-help = Trascina sulla foto per una sfumatura da un lato all'altro.
    Aggiunge alla maschera del livello selezionato. Se è selezionato lo sfondo, crea un livello ({ $command }+Z lo rimuove).
develop-tool-radial-help = Trascina sulla foto per una sfumatura rotonda.
    Aggiunge alla maschera del livello selezionato. Se è selezionato lo sfondo, crea un livello ({ $command }+Z lo rimuove).
develop-tool-brightness-help = Clicca la foto per selezionare tutto ciò che ha quella luminosità.
    Aggiunge alla maschera del livello selezionato. Se è selezionato lo sfondo, crea un livello ({ $command }+Z lo rimuove).
develop-tool-color-help = Clicca la foto per selezionare tutto ciò che ha quel colore.
    Aggiunge alla maschera del livello selezionato. Se è selezionato lo sfondo, crea un livello ({ $command }+Z lo rimuove).
develop-tool-wheel-help = Seleziona un intervallo di colori in una ruota dei colori.
    Aggiunge alla maschera del livello selezionato. Se è selezionato lo sfondo, crea un livello ({ $command }+Z lo rimuove).
develop-tool-subject-help = Disegna un riquadro intorno a qualcosa per selezionarlo.
    Aggiunge alla maschera del livello selezionato. Se è selezionato lo sfondo, crea un livello ({ $command }+Z lo rimuove).
develop-tool-sky-help = Seleziona il cielo, senza i suoi riflessi.
    Aggiunge alla maschera del livello selezionato. Se è selezionato lo sfondo, crea un livello ({ $command }+Z lo rimuove).
develop-tool-people-help = Ritocca le persone o seleziona capelli, pelle, occhi o altre parti.
    La selezione aggiunge alla maschera del livello selezionato. Se è selezionato lo sfondo, crea un livello ({ $command }+Z lo rimuove).
develop-tool-mask-help = Colora di rosso la maschera del livello selezionato ({ $shortcut }).
    I livelli senza modifiche la mostrano sempre.
develop-tool-mask-help-no-shortcut = Colora di rosso la maschera del livello selezionato.
    I livelli senza modifiche la mostrano sempre.

# Print module. Product names, printer names, paper and photo size names,
# units, and symbolic glyphs are not translated.
print-no-photos = Seleziona foto nella Libreria o apri una in Sviluppo per stampare.
print-photos-not-loaded = Impossibile caricare le foto selezionate.
print-photos-to-print = Foto da stampare:
print-photo-number = Foto { $number }
print-save-as-pdf = Salva come PDF…
print-print = Stampa
print-presets-title = Predefiniti
print-my-presets = I miei predefiniti
print-save-as-preset = Salva come predefinito…
print-save-as-preset-hint = Salva le impostazioni attuali per riutilizzarle
# { $name } is the raw preset name.
status-print-preset-deleted = Predefinito di stampa «{ $name }» eliminato
error-print-presets-save = Impossibile salvare i predefiniti: { $technical-details }
status-print-preset-saved = Predefinito di stampa «{ $name }» salvato
print-preset-new-name = Nuovo nome di «{ $name }»
print-preset-name-label = Nome del predefinito
print-preset-name-taken = Un altro predefinito ha questo nome
status-print-preset-renamed = Predefinito di stampa rinominato in «{ $name }»
print-printer = Stampante
print-no-printers = Nessuna stampante trovata. Salva invece come PDF.
print-choose-printer = Scegli una stampante
print-printer-default = { $name } (predefinita)
print-copies = Copie:
print-layout = Layout
print-template = Modello
print-layout-template = { $template ->
    [single-image] Immagine singola
    [contact-sheet] Foglio contatti
   *[picture-package] Pacchetto immagini
}
print-rotate-to-fit = Ruota per adattare
print-alignment = Allineamento
print-alignment-value = { $alignment ->
   *[center] Centro
    [top-left] In alto a sinistra
}
# Widget prefixes keep their trailing space inside a string literal.
print-rows-prefix = { "Righe: " }
print-columns-prefix = { "Colonne: " }
print-spacing-prefix = { "Spaziatura: " }
print-cells = Celle:
print-cell-size = { $width }×{ $height } mm
print-add-cell = + Aggiungi cella
print-page = Pagina
print-paper = Carta
print-paper-custom = Personalizzata
print-orientation = Orientamento
print-orientation-value = { $orientation ->
   *[portrait] Verticale
    [landscape] Orizzontale
}
print-margins = Margini (mm):
print-margin-side = { $side ->
    [top] { "A " }
    [right] { "D " }
    [bottom] { "B " }
   *[left] { "S " }
}
print-output = Uscita
print-dpi-prefix = { "DPI: " }
print-sharpening = Nitidezza
print-sharpening-value = { $preset ->
    [none] Nessuna
    [print-glossy] Stampa lucida
    [print-matte] Stampa opaca
   *[screen] Schermo
}
print-sharpening-amount = Intensità
print-nothing-to-preview = Niente da visualizzare in anteprima.
print-page-of = Pagina { $current } di { $total }
print-guides = Guide
print-choose-printer-first = Scegli prima una stampante.
print-printer-gone = La stampante non c'è più. Scegline un'altra.
print-file-filter-pdf = PDF
print-preset-changed-label = { "* " }{ $name }
print-preset-update = Aggiorna con impostazioni attuali
print-preset-rename-menu = Rinomina…
print-preset-changed-hint = Le impostazioni sono cambiate da allora. Clicca per usare di nuovo il predefinito.
print-preset-apply-hint = Clicca per applicare questo predefinito

# Export module. Format and color space names, paths, and units are not translated.
export-format-dng = DNG (copia originale)
export-format-unknown = Sconosciuto
export-overwrite-policy = { $policy ->
   *[ask] Chiedi
    [rename] Rinomina
    [skip] Salta
    [overwrite] Sovrascrivi
}
export-status-wait-finished = Attendi che l'esportazione corrente termini o interrupila
export-status-dropped = { $count ->
    [one] { $count } foto di prima, senza ancora un file: non più in coda
   *[other] { $count } foto di prima, senza ancora un file: non più in coda
}
export-status-preset-missing = Il predefinito di esportazione «{ $name }» del progetto non esiste più
# { $filename } is raw. { $copy-kind } is zero or nonzero and gates the raw
# { $copy } variant number. { $project-kind } is same or different.
export-status-queued = { $filename }{ $copy-kind ->
    [zero] { "" }
   *[nonzero] , copia { $copy }
} aggiunto alla coda di esportazione: { $count ->
    [one] { $count } foto
   *[other] { $count } foto
}{ $project-kind ->
    [same] { "" }
    [folder] . Il progetto della prima foto decide la cartella e la filigrana
   *[different] . Il progetto della prima foto decide la filigrana
}
export-status-queued-already = { $filename }{ $copy-kind ->
    [zero] { "" }
   *[nonzero] , copia { $copy }
} è già nella coda di esportazione
export-status-left-over = { $count ->
    [one] { $count } foto rimasta dall'ultima esportazione. Svuota la coda per esportare altre
   *[other] { $count } foto rimaste dall'ultima esportazione. Svuota la coda per esportare altre
}
export-queue-header = { $count ->
    [one] { $count } foto in coda
   *[other] { $count } foto in coda
}
export-queue-clear = Svuota
export-queue-empty = Nessuna foto in coda. Scegli Esporta in Sviluppo o nella Libreria.
export-queue-remove-hint = Rimuovi dalla coda. La foto resta nella libreria
export-queue-photo-label-copy = { $filename }, copia { $number }
export-action-publish = Pubblica…
export-action-export-and-publish = Esporta e pubblica…
export-action-publish-hint = Chiede prima la galleria e cosa possono fare i visitatori
export-action-not-ready-hint = Metti in coda le foto e scegli prima dove salvarle
export-action-export = Esporta
export-action-export-hint = Esporta le foto in coda
export-camera-jpeg = JPEG della fotocamera delle coppie RAW+JPEG
export-camera-jpeg-publish-hint = Pubblica il JPEG creato dalla fotocamera, senza le tue modifiche
export-camera-jpeg-hint = Esporta il JPEG creato dalla fotocamera, senza le tue modifiche ma con tutte le impostazioni qui sotto. Le altre foto vengono esportate come al solito.
export-camera-jpeg-disabled-hint = Le copie dell'originale sono sempre il file RAW
export-watermark = Filigrana
export-file = File
export-format = Formato
export-quality = Qualità
export-lossless = Senza perdita
export-lossless-hint = Conserva ogni pixel com'è. I file sono molto più grandi
export-bit-depth = Profondità di bit
export-bit-depth-value = { $depth ->
    [bits-8] 8 bit
   *[bits-16] 16 bit
}
export-hdr-color-space-hint = Spazio colore: Rec. 2020, 10 bit
export-hdr-jpeg-hint = Il file contiene anche la foto normale, quindi appare corretta ovunque. App e schermi con HDR mostrano le alte luci più luminose (Ultra HDR, ISO 21496-1).
export-hdr-avif-hint = Il file contiene solo la foto più luminosa (HDR10). Le app senza HDR possono mostrarla troppo scura o troppo chiara. I file JPEG appaiono corretti ovunque.
export-hdr = HDR: alte luci più luminose del bianco
export-hdr-disabled-hint = Scegli prima uno spazio colore invece del tuo profilo
export-color-space = Spazio colore
export-profile = Profilo…
export-profile-hint = Usa un file ICC per RGB o CMYK, ad esempio quello del tuo laboratorio di stampa.
export-intent = Intento
export-intent-hint = Cosa succede ai colori che non possono essere stampati. Percettivo comprime tutti i colori per far loro spazio, e colorimetrico relativo li taglia solo. I profili senza tabelle fanno sempre quest'ultimo.
export-status-cmyk-profile = Questo profilo è per CMYK. Funziona con file JPEG e TIFF
error-export-profile = Il profilo non può essere usato: { $technical-details }
export-size = Dimensione
export-resize = Ridimensiona
export-enlarge-hint = Le foto più piccole della dimensione scelta ricevono nuovi dettagli da una rete su questo computer, fino a quattro volte la larghezza. Ci vogliono secondi per ogni foto con una scheda grafica e minuti senza
export-enlarge-no-size = Scegli una dimensione per ingrandire le foto
export-sharpen-for = Nitidezza per
export-sharpen-preset = { $preset ->
    [off] Disattivata
    [screen] Schermo
    [print-glossy] Stampa lucida
   *[print-matte] Stampa opaca
}
export-amount = Intensità
export-metadata = Metadati
export-metadata-copy-hint = Una copia dell'originale conserva tutti i suoi metadati, inclusi campi personalizzati e posizione. Le scelte di metadati dell'esportazione non vengono applicate.
error-export-metadata-fields = Impossibile elencare i campi di metadati personalizzati: { $technical-details }
export-metadata-include = Includi
export-metadata-choice = { $choice ->
   *[all] Tutti
    [none] Nessuno
    [custom] Personalizzati
}
export-metadata-camera = Fotocamera, esposizione e data
export-metadata-location = Posizione (GPS)
export-metadata-description = Titolo e didascalia
export-metadata-comments = Commenti
export-metadata-copyright = Copyright e creatore
export-metadata-keywords = Parole chiave
export-metadata-rating = Valutazione ed etichetta colore
export-metadata-edits = Modifiche di Lumenark
export-metadata-edits-hint = Gli altri potrebbero vedere come hai modificato la foto
export-metadata-custom-fields = Campi di metadati personalizzati
export-metadata-no-custom-fields = Non ci sono ancora campi personalizzati. Puoi aggiungerli in Impostazioni, alla pagina Metadati.
export-metadata-select-all = Seleziona tutto
export-metadata-select-none = Deseleziona tutto
export-watermark-copy-hint = Una copia dell'originale non ha filigrana.
export-watermark-project-hint = Il progetto di queste foto ha una sua filigrana, che viene usata al suo posto.
export-save-to = Salva in
export-destination = { $destination ->
    [folder] Una cartella
    [library-folders] Cartelle come nella Libreria
   *[originals] Accanto agli originali
}
export-destination-library-folders-hint = Ogni foto va in una cartella come la sua virtuale, dentro la cartella scelta. Una foto in più cartelle virtuali viene esportata una volta.
export-destination-originals-hint = Ogni foto va nella cartella del suo originale. I file lì non vengono mai sostituiti.
export-if-file-exists = Se il file esiste
export-folder = Cartella
export-choose-folder = Scegli…
export-no-folder-chosen = Nessuna cartella scelta
export-only-for-project = Solo per queste foto, perché il loro progetto ha una sua cartella su disco.
# { $kind } is full, long-edge, width, height, or percent. { $pixels } and
# { $percent } are raw numbers; the unused one is 0.
export-resize-label = { $kind ->
    [full] Risoluzione piena
    [long-edge] Lato lungo { $pixels } px
    [width] Larghezza { $pixels } px
    [height] Altezza { $pixels } px
   *[percent] { $percent }% della dimensione
}
export-own-size-long-edge = Lato lungo…
export-own-size-width = Larghezza…
export-own-size-height = Altezza…
export-own-size-percent = Percentuale…
export-resize-drag-hint-enlarged = Clicca per inserire un numero o trascina. Le foto più piccole vengono ingrandite con IA
export-resize-drag-hint-not-enlarged = Clicca per inserire un numero o trascina. Le foto più piccole non vengono ingrandite

# Export run: photo states, progress, summaries, and errors. Paths and stored
# failure reasons are raw data and are not translated.
export-state-waiting = In attesa
export-state-not-exported = Non esportata
export-state-stopped-hint = L'esportazione è stata interrotta
export-state-exporting = Esportazione…
export-state-exported = Esportata
export-state-skipped-hint = Il file esiste: { $path }
export-state-skipped = Saltata
export-state-failed = Non riuscita
export-status-exported-file = Esportata: { $path }
export-status-skipped-file = Non esportata, il file esiste: { $path }
# { $start } is stopped or finished. Each *-kind is zero or nonzero and gates
# its raw count argument.
export-status-summary = { $start ->
    [stopped] Esportazione interrotta
   *[finished] Esportazione terminata
}: { $written } esportate{ $skipped-kind ->
    [zero] { "" }
   *[nonzero] , { $skipped } saltate
}{ $failed-kind ->
    [zero] { "" }
   *[nonzero] , { $failed } non riuscite
}{ $remaining-kind ->
    [zero] { "" }
   *[nonzero] , { $remaining } non esportate
}
export-progress-photos = { $done } di { $total }
export-progress-enlarging = { $done } di { $total }, ingrandimento { $percent }%
error-export-failed = Esportazione non riuscita: { $technical-details }
error-export-folder-missing = Esportazione non riuscita: la cartella { $path } non è stata trovata. Collega il suo disco o scegline un'altra
export-status-exporting = { $count ->
    [one] Esportazione di { $count } foto…
   *[other] Esportazione di { $count } foto…
}
export-stopping = Interruzione…
export-stop = Interrompi esportazione
export-show = Mostra
export-continue = Continua esportazione
export-continue-hint = Esporta il resto con le stesse impostazioni e gli stessi nomi
export-left-to-export = { $count ->
    [one] { $count } foto rimanente da esportare
   *[other] { $count } foto rimanenti da esportare
}
error-export-queue-save = Impossibile conservare la coda di esportazione: { $technical-details }
export-stopping-after-current = Interruzione dopo la foto corrente…
export-cancel-hint = Ferma dopo la foto corrente o mentre viene ingrandita. I file già esportati restano
export-retry-failed = Riprova { $count } non riuscite
export-retry-remaining = Esporta le rimanenti { $count }
export-retry-hint = Esclude le foto terminate. Usa le impostazioni qui sopra

# Export presets. Preset names, watermark text, and folder paths are raw data.
export-preset-summary-camera-jpeg = JPEG delle coppie RAW+JPEG
export-preset-summary-enlarges = Le foto più piccole vengono ingrandite con IA
export-preset-summary-watermark = Filigrana: { $text }
export-preset-summary-destination = { $destination ->
    [folder] Salva in: Una cartella
    [library-folders] Salva in: Cartelle come nella Libreria
   *[originals] Salva in: Accanto agli originali
}
export-preset-summary-folder = Cartella: { $folder }
# Service-owned built-in Export presets use stable owner-side kinds. The raw
# persisted names and descriptions are not these display messages.
export-builtin-preset-name = { $preset ->
    [original] Originale
    [instagram] Instagram
    [web] Web
    [web-webp] Web (WebP)
    [print] Stampa
    [print-jpeg] Stampa (JPEG)
    [email] Email
   *[dng-archive] DNG (Archivio)
}
export-builtin-preset-description = { $preset ->
    [original] Risoluzione piena, compressione minima
    [instagram] JPEG 1080px, ottimizzato per i social media
    [web] JPEG 2048px per gallerie web
    [web-webp] WebP 2048px per browser moderni
    [print] TIFF 16 bit a risoluzione piena in Adobe RGB
    [print-jpeg] JPEG q95 a risoluzione piena in Adobe RGB
    [email] JPEG 1024px per condividerlo
   *[dng-archive] Copia il file RAW originale come DNG
}
export-presets-title = Predefiniti
export-my-presets = I miei predefiniti
export-no-presets = Nessuno. Scegli le impostazioni a destra e salvale.
export-save-as-preset = Salva come predefinito…
export-save-as-preset-hint = Salva le impostazioni a destra per riutilizzarle
status-export-preset-deleted = Predefinito di esportazione «{ $name }» eliminato
error-export-presets-save = Impossibile salvare i predefiniti: { $technical-details }
status-export-preset-saved = Predefinito di esportazione «{ $name }» salvato
export-preset-new-name = Nuovo nome di «{ $name }»
export-preset-name-label = Nome del predefinito
export-preset-destination-hover = { $destination ->
    [folder] Una cartella
    [library-folders] Cartelle come nella Libreria
   *[originals] Accanto agli originali
}: { $folder }
export-preset-include-destination = Includi dove salvare
export-preset-name-taken = Un altro predefinito ha questo nome
status-export-preset-renamed = Predefinito di esportazione rinominato in «{ $name }»
error-export-preset-rename = Impossibile rinominare il predefinito: { $technical-details }
export-preset-update = Aggiorna con impostazioni attuali
export-preset-rename-menu = Rinomina…
export-preset-changed-label = { "* " }{ $name }
export-preset-changed-hint = Le impostazioni sono cambiate da allora. Clicca per usare di nuovo il predefinito.

# Galleries and publishing. Gallery names, Hub addresses, links, dates, and
# watermark text are raw data and are not translated.
gallery-link-end = { $end ->
    [week] Tra 7 giorni
    [month] Tra 30 giorni
    [three-months] Tra 90 giorni
    [year] Tra un anno
   *[date] In una data
}
gallery-visitors-may = I visitatori possono
gallery-rights = { $rights ->
   *[view] Visualizzare
    [comment] Commentare
    [comment-and-rate] Commentare e valutare
}
gallery-rights-view-hint = Vedere le foto. Nessuno può modificarle.
gallery-rights-comment-hint = Vedere le foto e scrivere commenti. Nessuno può modificarle.
gallery-rights-comment-and-rate-hint = Vedere le foto, scrivere commenti e dare stelle e contrassegni colore. Nessuno può modificarle.
gallery-bring-back = Riporta in Lumenark
gallery-bring-back-comments = Commenti
gallery-bring-back-comments-disabled = I visitatori non possono commentare
gallery-bring-back-ratings = Stelle e colori
gallery-bring-back-ratings-disabled = I visitatori non possono valutare
gallery-link-ends = Il link scade
# The order of year, month, and day must stay.
gallery-date-hint = YYYY-MM-DD
gallery-date-invalid = Inserisci un giorno futuro, come 2027-01-31
gallery-publish-heading = { $count ->
    [one] Pubblica { $count } foto
   *[other] Pubblica { $count } foto
}
gallery-watermark-value = «{ $text }»
gallery-watermark-none = Nessuna. I visitatori possono scaricare le immagini senza.
gallery-publish = Pubblica
gallery-publish-disabled-hint = Inserisci prima un nome e la scadenza del link
gallery-section = Galleria
gallery-new-gallery = Nuova galleria
gallery-name = Nome
gallery-name-hint = Lo vedono i visitatori
gallery-send-with = Invia con le foto
gallery-send-with-hint = Tutto il resto resta su questo computer. Non si può cambiare dopo.
gallery-metadata-title = Titolo
gallery-metadata-caption = Didascalia
gallery-metadata-capture-time = Data di scatto
gallery-metadata-camera = Fotocamera ed esposizione
gallery-metadata-copyright = Creatore e copyright
gallery-metadata-copyright-hint = Dentro le immagini. La galleria non lo mostra
gallery-metadata-location = Posizione
gallery-metadata-location-hint = I visitatori possono vedere dove sono state scattate le foto
# { $rights } is a stable key: view, comment, or comment-and-rate. { $end } is
# the raw formatted end date.
gallery-existing-terms = I visitatori possono: { $rights ->
    [view] Visualizzare
    [comment] Commentare
   *[comment-and-rate] Commentare e valutare
}. Il link scade il { $end }.
gallery-existing-location-shown = Questa galleria mostra la posizione delle sue foto.
gallery-existing-location-not-shown = Questa galleria non mostra la posizione delle sue foto.
gallery-existing-photos-hint = Le foto già in questa galleria ricevono la loro nuova immagine e conservano i commenti. Titoli e altri metadati restano come sono stati pubblicati.
gallery-estimate-now = Puoi continuare a lavorare mentre le foto vengono inviate.
gallery-estimate-minutes = { $minutes ->
    [one] Ci vuole circa un minuto se l'Hub ha il solito limite di richieste. Puoi continuare a lavorare e chiudere Lumenark. Continua al prossimo avvio.
   *[other] Ci vogliono circa { $minutes } minuti se l'Hub ha il solito limite di richieste. Puoi continuare a lavorare e chiudere Lumenark. Continua al prossimo avvio.
}
gallery-export-to = Esporta in
gallery-export-to-choice = { $choice ->
   *[files] File
    [gallery] Galleria
    [both] Entrambi
}
gallery-show-galleries = Mostra gallerie
gallery-pictures = Immagini della galleria
gallery-colors-hint = I colori sono sRGB. Gli originali non vengono mai inviati a una galleria.
gallery-status-watermark-location = La filigrana è nel modulo Esporta a destra
error-gallery-edits-save = Le foto non sono state pubblicate, perché non è stato possibile salvare le modifiche: { $technical-details }
gallery-status-connect-hub = Collega prima un Lumenark Hub
error-gallery-publish = Le foto non sono state pubblicate: { $technical-details }
status-gallery-added = { $count ->
    [one] { $count } foto aggiunta
   *[other] { $count } foto aggiunte
} alla galleria «{ $name }»

# Gallery window. Dates and server addresses are raw data.
gallery-state-publishing = { $count ->
    [one] Pubblicazione, { $count } foto rimanente
   *[other] Pubblicazione, { $count } foto rimanenti
}
gallery-state-not-finished = Non terminata
gallery-state-ended = Il link è stato terminato
gallery-state-link-ended-on = Il link è scaduto il { $end }
gallery-state-link-works-until = Il link funziona fino al { $end }
# { $photos } and { $feedback } are raw counts. { $rights } is a stable key:
# view, comment, or comment-and-rate. { $feedback-kind } is zero or nonzero.
gallery-row-summary = { $photos ->
    [one] { $photos } foto
   *[other] { $photos } foto
} · I visitatori possono: { $rights ->
    [view] Visualizzare
    [comment] Commentare
   *[comment-and-rate] Commentare e valutare
}{ $feedback-kind ->
    [zero] { "" }
   *[nonzero] { " · " }{ $feedback ->
        [one] Un commento o valutazione
       *[other] { $feedback } commenti e valutazioni
    }
}
gallery-copy-link = Copia link
gallery-open = Apri
gallery-stop-publishing = Interrompi pubblicazione
gallery-continue = Continua
gallery-change-terms = Cambia…
gallery-change-terms-hint = Cosa possono fare i visitatori e quando scade il link
gallery-change-terms-disabled-hint = Possibile quando il link esiste
gallery-end-link = Termina link…
gallery-give-up = Rinuncia…
gallery-hide-photos = Nascondi foto
gallery-photos = Foto
gallery-retry-failed = Riprova { $count } non riuscite
gallery-retry-hint = Usa le modifiche attuali
gallery-take-out = Togli…
gallery-take-out-disabled-hint = Interrompi prima la pubblicazione
gallery-status-ended = La galleria è stata terminata. I visitatori non possono più aprirla
error-gallery-store-change = Impossibile salvare una modifica della galleria: { $technical-details }
gallery-window-title = Gallerie
gallery-no-galleries = Nessuna galleria.
gallery-no-galleries-hint = Scegli «Galleria» nel modulo Esporta per pubblicare foto.
gallery-on-server = Su { $server }
gallery-other-computers = Da altri computer
gallery-other-computers-hint = I loro nomi, link e foto sono noti solo lì.
gallery-share-dates = Creata il { $created }, scade il { $ends }
gallery-question-end-title = Terminare «{ $name }»?
gallery-question-end-body = I visitatori non possono più aprire la galleria. Non si può annullare, ma puoi pubblicare di nuovo le foto con un nuovo link.
gallery-question-end-accept = Termina
gallery-question-end-share-title = Terminare questo link?
gallery-question-end-share-body = I visitatori non possono più aprire la galleria. Non si può annullare.
gallery-question-end-share-accept = Termina link
gallery-question-take-out-title = Togliere questa foto dalla galleria?
gallery-question-take-out-body = I visitatori non la vedono più. La foto resta nella tua libreria.
gallery-question-take-out-accept = Togli
gallery-change-title = Cambia la galleria

# Publishing notices, progress, and errors. Gallery names and Hub reasons are
# raw data.
publishing-notice-published = «{ $name }» è pubblicata
publishing-notice-not-finished = «{ $name }» non è terminata
error-galleries-read = Impossibile leggere le gallerie: { $technical-details }
error-gallery-read = Impossibile leggere una galleria: { $technical-details }
error-publishing-failed = Pubblicazione non riuscita: { $technical-details }
error-publishing-stop = Impossibile interrompere la pubblicazione: { $technical-details }
error-publishing-pause-backup = Impossibile mettere in pausa le gallerie del backup: { $technical-details }
publishing-stop-hint = Puoi continuare più tardi, in «Gallerie» nel menu
publishing-progress = { $done } di { $total }
publishing-continues-in = Continua tra { $seconds } s
publishing-publishing = Pubblicazione
publishing-hide-message = Nascondi questo messaggio

# Shared shell controls and Settings child pages in this increment.
action-reset = Reimposta
action-export = Esporta…
action-import = Importa…
# { $name } is the freshly rendered section title, not a cached fragment.
section-reset-hint = Annulla le modifiche in { $name }
settings-name-label = Nome

# Appearance and theme settings. Theme names, paths, and file values are raw data.
theme-title = Tema
theme-save-as = Salva come…
theme-save-as-hint = Salva l'aspetto attuale con un nome
# { $name } is the raw built-in or user theme name.
theme-reset-hint = Torna a «{ $name }»
theme-update = Aggiorna
# { $name } is the raw built-in or user theme name.
theme-update-hint = Salva l'aspetto attuale in «{ $name }»
theme-rename = Rinomina…
theme-delete-hint = L'aspetto attuale resta
theme-export-hint = Salva l'aspetto attuale come file per un altro computer
theme-import-hint = Aggiungi un tema da un file e usalo
theme-name-hint = Nome
theme-save-anyway = Salva comunque
theme-name-disabled-hint = Scegli un nome che nessun altro tema ha
theme-faint-warning = ⚠ Alcuni testi sono troppo tenui per essere letti facilmente. Vedi l'elenco qui sotto.
# { $name } is the raw built-in or user theme name.
status-theme-saved = Tema «{ $name }» salvato
# { $name } is the raw new theme name.
status-theme-renamed = Tema rinominato in «{ $name }»
# { $name } is the raw deleted theme name.
status-theme-deleted = Tema «{ $name }» eliminato
error-themes-save = Impossibile salvare i temi: { $technical-details }
# { $path } is the raw export destination.
status-theme-exported = Esportato in { $path }
error-theme-export = Impossibile esportare il tema: { $technical-details }
error-theme-import = Impossibile importare il tema: { $technical-details }
# { $name } is the raw imported theme name.
status-theme-imported = Tema «{ $name }» importato
theme-file-filter = Temi
theme-accent-color = Colore di accento
theme-choose-color-hint = Scegli un colore qualsiasi
theme-other-color = Altro
theme-around-photo = Intorno alla foto
theme-around-photo-hint = Solo grigio, perché una tinta cambierebbe come vedi i colori
theme-spacing = Spaziatura
# { $density } is a stable select key, not display text.
theme-density = { $density ->
    [comfortable] Comodo
   *[compact] Compatto
}
theme-text-size = Dimensione del testo
# { $size } is the raw base-10 percentage, without locale-specific grouping.
theme-text-size-value = { $size } %
# { $key } is the technical platform modifier token.
theme-text-size-shortcut = O premi { $key } con +, − o 0
theme-legibility = Leggibilità
# { $ratio } is pre-rounded by the app to preserve the legacy display exactly.
theme-contrast-ratio = { $ratio } a 1
theme-contrast-good = Buono
theme-contrast-too-faint = ⚠ Troppo tenue
theme-contrast-minimum = Il contrasto dovrebbe essere almeno 4,5 a 1.
# { $accent } is a stable service descriptor key, not display text.
theme-accent-name = { $accent ->
    [orange] Arancione
    [yellow] Giallo
    [green] Verde
    [teal] Turchese
    [blue] Blu
    [violet] Viola
   *[pink] Rosa
}
# { $gray } is a stable app descriptor key, not display text.
theme-gray-name = { $gray ->
    [black] Nero
    [near-black] Quasi nero
    [dark-gray] Grigio scuro
    [middle-gray] Grigio medio
    [light-gray] Grigio chiaro
   *[white] Bianco
}
# { $contrast } is a stable service descriptor key, not display text.
theme-contrast-name = { $contrast ->
    [text-on-panels] Testo sui pannelli
    [secondary-text-on-panels] Testo secondario sui pannelli
    [accent-on-panels] Colore di accento sui pannelli
   *[text-on-accent] Testo sul colore di accento
}

# Custom metadata fields and templates. Names, namespaces, and values are raw data.
custom-fields-description = Campi per informazioni che non hanno altro posto, come un cliente o un numero di lavoro. Compilali accanto alle foto nella Libreria. Fanno anche parte dei sidecar XMP e delle esportazioni con tutti i metadati.
custom-fields-library-unavailable = La libreria non è disponibile.
custom-field-new-name-hint = Nome di un nuovo campo
custom-field-delete-hint = Elimina questo campo
custom-field-delete-disabled-hint = Foto o modelli usano questo campo, o lo hanno usato. Puoi solo rinominarlo.
custom-field-not-used = Non usato
# { $source } is the raw field namespace.
custom-field-not-used-from-source = Non usato, da { $source }
# { $count } is numeric and { $source } is the raw field namespace.
custom-field-used-from-source = { $count ->
    [one] { $count } foto
   *[other] { $count } foto
}, da { $source }
# { $id } is the raw stable custom-field identifier in a diagnostic.
error-custom-field-not-found = Campo personalizzato non trovato nel catalogo: { $id }
# { $id } is the raw stable custom-field identifier in a diagnostic.
error-custom-field-in-use = Il campo personalizzato è ancora usato da valori o modelli: { $id }
# { $id } is the raw stable custom-template identifier in a diagnostic.
error-custom-template-not-found = Modello di metadati personalizzati non trovato nel catalogo: { $id }
# { $name } is the raw conflicting custom-metadata name.
error-custom-metadata-name-exists = Il nome di metadati personalizzati { $name } è già usato qui
# Raw inner diagnostic from the structured invalid-metadata variant.
error-custom-metadata-invalid = Metadati personalizzati non validi: { $technical-details }
# Compatibility for an unstructured error; the complete value is raw details.
error-custom-metadata-raw = { $technical-details }
custom-templates-description = Testi spesso uguali, come quelli per un cliente. Usa un modello accanto alle foto nella Libreria o quando importi foto. Non sostituisce mai un valore.
custom-templates-add-field-first = Aggiungi prima un campo personalizzato.
custom-template-name-hint = Cliente X
custom-template-value-hint = Non compilato
custom-template-save = Salva modello
custom-template-save-disabled-hint = Inserisci un nome e un testo per almeno un campo
custom-template-edit = Modifica…
custom-template-edit-hint = Modifica questo modello. Le foto conservano i loro valori
custom-template-delete-hint = Elimina questo modello. Le foto conservano i loro valori
custom-template-new = Nuovo modello…

# Collaboration name editing. The persisted fallback attribution stays raw.
collaboration-name-description = Il nome visualizzato con cui vengono firmati i nuovi commenti. Cambiarlo non cambia i commenti esistenti. Il nome è locale a questo utente e computer; i profili di impostazioni e i file di profilo esportati non lo contengono. Se colleghi un Lumenark Hub, gli altri vedono questo nome lì.
collaboration-name-title = Nome per i nuovi commenti
collaboration-save-name = Salva nome
collaboration-reset-os-name = Reimposta al nome del SO
collaboration-reset-os-name-hint = Usa di nuovo il nome dell'account utente di questo computer
status-collaboration-name-os = Il nome è di nuovo il nome dell'account del SO
status-collaboration-name-saved = Il nome di collaborazione è salvato
collaboration-name-error-empty = Commento non valido: l'autore di un commento non può essere vuoto
# { $max } is the raw Unicode-scalar limit from the core validation rule.
collaboration-name-error-too-long = Commento non valido: l'autore di un commento non può superare { $max } caratteri
collaboration-name-error-control = Commento non valido: l'autore di un commento contiene un carattere di controllo non supportato

# Shortcut settings. Action/category/context arguments are stable select keys.
# { $action } is a stable ShortcutAction key, never a translated label.
shortcut-action-name = { $action ->
    [undo] Annulla
    [redo] Ripeti
    [copy-adjustments] Copia regolazioni
    [paste-adjustments] Incolla regolazioni
    [new-layer] Nuovo livello
    [group-layers] Raggruppa livelli
    [ungroup-layers] Separa livelli
    [duplicate-layer] Duplica livello
    [toggle-layer] Mostra o nascondi livello
    [brush-size-down] Riduci dimensione pennello
    [brush-size-up] Aumenta dimensione pennello
    [previous-photo] Foto precedente
    [next-photo] Foto successiva
    [show-before] Mostra prima
    [toggle-compare] Confronta prima e dopo
    [toggle-filmstrip] Pellicola
    [toggle-mask-overlay] Sovrapposizione maschera
    [toggle-focus-points] Punti di messa a fuoco
    [show-camera-jpeg] JPEG fotocamera
    [toggle-focus-mode] Modalità focus
    [toggle-second-window] Seconda finestra
    [tool-cursor] Strumento cursore
    [tool-crop] Strumento ritaglio
    [tool-brush] Strumento pennello
    [tool-dodge-burn] Schiarisci e brucia
    [tool-repair] Strumento riparazione
    [tool-grey] Campiona grigio neutro
    [show-grid] Griglia
    [show-loupe] Lente
    [compare-photos] Confronta due foto
    [select-all] Seleziona tutte le foto
    [open-photo] Apri foto
    [rating-0] Valutazione: nessuna stella
    [rating-1] Valutazione: 1 stella
    [rating-2] Valutazione: 2 stelle
    [rating-3] Valutazione: 3 stelle
    [rating-4] Valutazione: 4 stelle
    [rating-5] Valutazione: 5 stelle
    [flag-pick] Contrassegno: scegli
    [flag-reject] Contrassegno: scarta
    [flag-none] Contrassegno: nessuno
    [label-red] Etichetta: rosso
    [label-orange] Etichetta: arancione
    [label-yellow] Etichetta: giallo
    [label-green] Etichetta: verde
    [label-blue] Etichetta: blu
    [label-purple] Etichetta: viola
    [label-magenta] Etichetta: magenta
    [capture] Scatta una foto con la fotocamera
    [delete] Elimina (livello, riparazione o foto)
    [cancel] Annulla o chiudi
    [import] Importa foto
    [export] Esporta foto
   *[settings] Impostazioni
}
# { $category } is a stable ShortcutCategory key, never a translated label.
shortcut-category-name = { $category ->
    [general] Generali
    [library] Libreria
    [rating-flags-labels] Valutazioni, contrassegni ed etichette
    [edit] Modifica
    [tools] Strumenti
    [layers] Livelli
   *[view] Vista
}
# { $context } is a stable shortcut-context key.
shortcut-context = { $context ->
    [library] in Libreria
    [develop] in Sviluppo
   *[everywhere] { "" }
}
shortcut-search = Cerca
shortcut-reset-all = Reimposta tutto
shortcut-export-hint = Salva le scorciatoie come file per un altro computer
shortcut-same-key-hint = Lo stesso tasto può fare cose diverse in Libreria e in Sviluppo.
shortcut-nothing-found = Niente trovato
shortcut-press-key = Premi un tasto…
shortcut-no-key = Nessun tasto
shortcut-no-binding = Nessuno
shortcut-choose-key-hint = Clicca per scegliere un altro tasto
# { $names } is rendered on demand from neutral actions by complete list messages.
shortcut-conflict-also-used = Usato anche per { $names }
# { $binding } is a technical key token; { $names } is a freshly rendered list.
shortcut-conflict-description = { $binding } è già usato per { $names }.
# { $names } is rendered on demand from neutral actions by complete list messages.
shortcut-conflict-take-hint = Allora non c'è un tasto per { $names }
# { $action } is the freshly rendered action label.
shortcut-conflict-take = Usalo per «{ $action }»
shortcut-choose-another-key = Scegli un altro tasto
# One quoted action name; { $name } is freshly rendered, not cached.
shortcut-list-one = «{ $name }»
# Two quoted action names; both values are freshly rendered, not cached.
shortcut-list-two = «{ $first }» e «{ $second }»
# A complete recursive list message; { $rest } is rendered on demand, not cached.
shortcut-list-many = «{ $first }» e { $rest }
shortcut-file-filter = Scorciatoie da tastiera
# { $path } is the raw export destination.
status-shortcuts-exported = Esportate in { $path }
error-shortcuts-export = Impossibile esportare le scorciatoie: { $technical-details }
status-shortcuts-imported = Scorciatoie importate
error-shortcuts-import = Impossibile importare le scorciatoie: { $technical-details }

# Screen colors on the Settings Color page. Color-space names (sRGB, Display
# P3, Adobe RGB), ICC file names, physical screen names, and screen IDs are
# raw technical values and never translated. { $kind } is a stable app-side key.
settings-screen-colors-automatic = Automatico
settings-screen-colors-hint = I colori che il tuo schermo può mostrare
settings-screen-colors-profile-button = Profilo…
settings-screen-colors-profile-hint = Usa il profilo di uno schermo calibrato (file ICC)
settings-screen-colors-each-screen = Ogni schermo ha la sua scelta. Per un altro, sposta prima lì la finestra di Lumenark.
settings-screen-colors-note = { $kind ->
    [from-display-p3] macOS converte i colori per ciascuno dei tuoi schermi, quindi non c'è niente da scegliere. Li riceve in Display P3, che contiene più colori di sRGB.
    [from-srgb-macos] macOS converte i colori per ciascuno dei tuoi schermi, quindi non c'è niente da scegliere.
    [from-srgb] HDR o la gestione automatica del colore è attiva per questo schermo, quindi Windows converte i colori. La tua scelta viene di nuovo usata quando entrambi sono disattivati.
    [own-choice] Questa è la tua scelta, qualsiasi cosa sia impostata nel sistema.
    [probably-from-srgb] Il tuo desktop converte i colori per lo schermo e si aspetta sRGB. Scegli altro solo se sai che il tuo non lo fa.
    [no-profile] Nessun profilo colore è impostato per questo schermo nel sistema, quindi viene usato sRGB.
    [unusable] Il profilo colore impostato nel sistema non può essere usato, quindi viene usato sRGB.
   *[system-profile] Viene usato il profilo colore impostato per questo schermo nel sistema.
}

# High dynamic range of a window. "HDR", "nits", "DisplayHDR 600", and version
# numbers are technical tokens. { $kind } is a stable app-side key; { $peak }
# is the raw base-10 brightness in nits; { $headroom } is pre-rounded by the
# app to preserve the legacy display exactly.
screens-hdr-button-name = HDR
screens-hdr-show-highlights = Mostra alte luci più luminose del bianco
screens-hdr-problem = { $kind ->
    [no-brighter] Questo schermo non mostra niente di più luminoso del bianco.
    [off-windows] Questo schermo non ha HDR, o è disattivato nelle impostazioni di Windows, in Sistema > Schermo.
    [needs-wayland] Su Linux serve un desktop con Wayland, ad esempio GNOME 48 o KDE Plasma 6.3 e successivi.
    [desktop-unsupported] Il tuo desktop non lo supporta. Serve GNOME 48 o KDE Plasma 6.3 e successivi.
    [driver-too-old] HDR è disattivato per questo schermo, o il driver della scheda grafica è troppo vecchio. Serve Mesa 25.1 e successivi, o uno recente di NVIDIA.
   *[off-system] HDR è disattivato nelle impostazioni di sistema, in Schermi, o lo schermo non ce l'ha.
}
screens-hdr-peak-label = Alte luci più luminose dello schermo
screens-hdr-peak-unknown = Sconosciuto
screens-hdr-peak-nits = { $peak } nit
screens-hdr-peak-hint = Il tuo desktop non lo dice. È nei dati tecnici dello schermo, ad esempio 600 per DisplayHDR 600.
screens-hdr-headroom-note = Le alte luci sono fino a { $headroom } volte più luminose del bianco. Prove colore, miniature e file per schermi normali non hanno alte luci più luminose.

# The color profile of a screen. { $technical-details } is the raw, untranslated
# diagnostic of the image or operating-system library.
error-screen-color-profile = Il profilo colore dello schermo non può essere usato: { $technical-details }

# The screen of the second window. Screen names, connectors, and pixel sizes
# are raw values; the app owns only their presentation. { $screen } is the raw
# label of a screen, { $name } and { $connector } its raw name and connector,
# and { $width }/{ $height } raw pixel counts without locale grouping.
screens-second-screen-desktop = Dove lo mette il desktop
screens-second-screen-missing = { $screen }, non collegato
screens-second-screen-label = { $name } ({ $connector })
screens-second-screen-size = { $screen }, { $width } × { $height }
screens-second-screen-hint = La finestra riempie questo schermo quando si apre
status-second-screen-disconnected = Lo schermo della seconda finestra è stato scollegato

# The second window. The button label reuses library-second-window and the
# empty canvas reuses develop-no-photo-open. The product name in the titles is
# not translated; { $filename } is the raw file name of the open photo, and
# { $technical-details } a raw, untranslated diagnostic. The dash in the titles
# is an en dash with a space on each side, as before.
screens-second-window-button-hint = Mostra la foto in una finestra per un altro schermo
screens-second-window-title-photo = { $filename } – Lumenark
screens-second-window-title-no-photo = Seconda finestra – Lumenark
error-second-window-update = Impossibile aggiornare la seconda finestra: { $technical-details }
screens-second-window-full-screen-hint = Senza cornice
screens-second-window-full-screen = Schermo intero
screens-second-window-leave-full-screen = Esci da schermo intero

# Pen pressure and the Settings Pen page. { $use } is a stable PressureUse
# key; the services crate keeps only its neutral English name, and the app
# maps the key to this message at its boundary. Device and tablet names stay
# raw.
pen-pressure-use = { $use ->
    [nothing] Niente
    [size] Dimensione
    [strength] Intensità
   *[both] Dimensione e intensità
}
pen-pressure-use-hint = Cosa cambia premendo più forte la penna. I tratti finiti restano invariati.
pen-settings-brush-title = Pennello
pen-settings-pressure-changes = La pressione cambia
pen-settings-feel = Sensazione
pen-settings-feel-soft = Morbida
pen-settings-feel-firm = Ferma
pen-settings-feel-hint = Quanto devi premere. Doppio clic per il centro.
pen-settings-smallest-size = Dimensione minima
pen-settings-smallest-size-hint = Dimensione del pennello con pressione leggerissima
pen-settings-smallest-size-disabled = La pressione non cambia la dimensione
pen-settings-smallest-strength = Intensità minima
pen-settings-smallest-strength-hint = Intensità del pennello con pressione leggerissima
pen-settings-smallest-strength-disabled = La pressione non cambia l'intensità
pen-settings-smooth-strokes = Tratti levigati
pen-settings-smooth-strokes-hint = Compensa una mano che trema. La linea segue la penna più tardi.
pen-settings-try-title = Prova la penna
pen-settings-second-window-title = Seconda finestra
pen-settings-touch-title = Tocco
pen-settings-fingers-move = Le dita spostano e ingrandiscono la foto
pen-settings-fingers-move-hint = Altrimenti dipingono. Il palmo viene ignorato mentre si usa una penna.
pen-settings-found-tablets-title = Tablet trovati
pen-settings-tablet-keys-title = Tasti e ghiera del tablet

# The tablets and the current pen state. { $platform } is a stable key:
# windows, macos, or other. Device names are raw. { $capabilities } is a
# stable key of the reported capability set, in the fixed order pressure,
# tilt, eraser. { $button } is a stable PenButton key. The held-button
# messages are complete, so Rust never joins translated fragments; there are
# at most three buttons.
pen-no-tablets-help = { $platform ->
    [windows] Nessun tablet trovato. Le penne funzionano come un mouse su Windows; la pressione richiede «Windows Ink» nel driver del tablet.
    [macos] Nessun tablet trovato. Su macOS, Lumenark non può ancora leggere le penne; funzionano come un mouse.
   *[other] Nessun tablet trovato. Su Wayland, il desktop deve supportare il protocollo tablet. Su X11, le penne funzionano come un mouse. Se il desktop non mostra alcun tablet nelle sue impostazioni, il driver potrebbe presentare la penna come un mouse.
}
pen-device-capabilities = { $capabilities ->
    [none] nessuna capacità segnalata
    [pressure] pressione
    [tilt] inclinazione
    [eraser] gomma
    [pressure-tilt] pressione, inclinazione
    [pressure-eraser] pressione, gomma
    [tilt-eraser] inclinazione, gomma
   *[pressure-tilt-eraser] pressione, inclinazione, gomma
}
pen-now-label = Penna ora:
pen-now-away = lontana
pen-now-tip = punta
pen-now-eraser = gomma
pen-button-name = { $button ->
    [tip] Punta
    [lower] Tasto inferiore
   *[upper] Tasto superiore
}
pen-now-buttons-one = ({ $first })
pen-now-buttons-two = ({ $first }, { $second })
pen-now-buttons-three = ({ $first }, { $second }, { $third })

# The field to try the pen. { $percent } is pre-formatted in Rust to preserve
# the legacy display exactly, without locale grouping. { $platform } is a
# stable key: windows, macos, or other.
pen-trial-draw-here = Disegna qui. Nessuna foto cambia.
pen-trial-clear = Pulisci
pen-trial-pressure = Pressione { $percent } %
pen-trial-no-pressure = Nessuna pressione rilevata
pen-no-pressure-help = { $platform ->
    [windows] Questo era un mouse o una penna senza pressione. Per una penna, attiva «Windows Ink» nelle impostazioni del driver del tablet.
    [macos] Su macOS, Lumenark non può ancora leggere la pressione delle penne.
   *[other] Questo era un mouse o una penna senza pressione. Lumenark legge la pressione su Wayland, non ancora su X11. Se il desktop non mostra alcun tablet nelle sue impostazioni, il driver potrebbe presentare la penna come un mouse.
}

# The tablet toolbar of the second window. { $tools } is a stable TabletTools
# key. The repair, undo, redo, and full-screen hints reuse
# develop-tool-repair-help, library-undo, library-redo, and
# screens-second-window-full-screen (same concept and exact English).
pen-tablet-tools = { $tools ->
    [with-pen] Quando lì si usa una penna
    [always] Sempre
   *[never] Mai
}
pen-tablet-move-photo-hint = Sposta la foto
pen-tablet-brush-hint = Dipingi la maschera del livello
pen-tablet-erase-hint = Cancella dalla maschera
pen-tablet-slider-size = Dimensione
pen-tablet-slider-strength = Intensità
pen-tablet-mask-hint = Colora di rosso la maschera del livello selezionato

# The second-window settings on the Pen page. Screen names stay raw.
pen-second-window-description = Mostra la stessa foto, per un tablet con schermo o qualsiasi altro. Il desktop deve estendere lo schermo principale, non duplicarlo.
pen-second-window-screen = Schermo
pen-second-window-tools = Strumenti
pen-second-window-tools-hint = Pennello, gomma e riparazione nella seconda finestra
pen-second-window-side-label = Lato degli strumenti
pen-second-window-side-left = Sinistra
pen-second-window-side-right = Destra
pen-second-window-open-with-app = Aprila con l'app se lo schermo è collegato
pen-second-window-open-with-app-disabled = Scegli prima uno schermo
pen-second-window-show-pen = Mostra la penna anche nella finestra principale
pen-second-window-main-follows = La finestra principale mostra la stessa parte della foto
pen-second-window-main-follows-hint = Ingrandire e spostare nella seconda finestra fa lo stesso nella principale
pen-second-window-close = Chiudi la seconda finestra
pen-second-window-open = Apri la seconda finestra

# The keys and dials of a tablet. Tablet names are raw and stay the
# serialization keys; only their display labels are app-owned. { $use } is a
# stable DialUse key. { $platform } is a stable key: linux or other. { $kind }
# is a stable DialKind key: dial, ring, or strip. { $number } is pre-formatted
# in Rust to preserve the legacy display exactly.
pen-dial-use = { $use ->
    [nothing] Niente
    [brush-size] Dimensione pennello
    [brush-strength] Intensità pennello
    [zoom] Zoom
    [photos] Foto successiva e precedente
   *[history] Ripeti e annulla
}
pen-no-keys-help = { $platform ->
    [linux] Il desktop non segnala tasti o ghiera. Lo fa su Wayland per i tablet che conosce, finché non hanno altro uso nelle sue impostazioni. Se un driver invia scorciatoie da tastiera per essi, scegli queste nel driver e cercale o cambiale qui:
   *[other] Su questo sistema, il driver del tablet invia scorciatoie da tastiera per i suoi tasti e la ghiera. Scegli queste nel driver e cercale o cambiale qui:
}
pen-tablet-keys-shortcuts-button = Scorciatoie…
pen-tablet-keys-hint = Premi un tasto o gira la ghiera per trovarlo qui. Nel frattempo non fanno altro.
pen-tablet-fallback-name = Tablet
pen-dial-kind-name = { $kind ->
    [dial] Ghiera
    [ring] Anello
   *[strip] Striscia
}
pen-dial-kind-name-numbered = { $kind ->
    [dial] Ghiera { $number }
    [ring] Anello { $number }
   *[strip] Striscia { $number }
}
pen-key-name = Tasto { $number }
pen-key-action-nothing = Niente

# AI capabilities and provider settings. Display keys are stable app-side
# values and are deliberately different from routing/serde keys. Product names,
# endpoints, model names, and provider origins remain raw values.
ai-capability-name = { $capability ->
    [denoise] Rimozione rumore
    [sharpen] Nitidezza
    [super-resolution] Super risoluzione
    [subject-masking] Mascheratura soggetto
    [sky-masking] Mascheratura cielo
    [background-masking] Mascheratura sfondo
    [auto-tagging] Tag automatici
    [culling-assist] Assistenza selezione
    [content-aware-remove] Rimozione consapevole del contenuto
    [natural-language-edit] Modifica in linguaggio naturale
   *[other] { $capability }
}
ai-feature-suggest-keywords = Suggerisci parole chiave
ai-provider-choice = { $provider ->
    [ollama-local] Con Ollama
    [mistral-cloud] Con Mistral AI ☁
    [claude-cloud] Con Anthropic Claude ☁
    [openai-compatible] Con un altro server (compatibile OpenAI) ☁
   *[other] { $provider }
}
ai-provider-off = Disattivato
ai-settings-empty-hint = Le parole chiave suggerite vengono aggiunte con «Suggerisci parole chiave» nella Libreria.
ai-introduction-ollama = Ollama è un'app gratuita che esegue modelli IA sul tuo computer. Installala da ollama.com e poi un modello che veda le foto, come llava.
ai-introduction-mistral = Serve un account presso Mistral AI, un'azienda in Francia, e una chiave API da console.mistral.ai. Mistral AI può addebitarti ogni foto.
ai-introduction-anthropic = Serve un account presso Anthropic, un'azienda negli USA, e una chiave API da platform.claude.com. Anthropic ti addebita ogni foto. Il modello claude-haiku-5-5 costa molto meno di quello predefinito.
ai-introduction-openai-compatible = OpenAI e molti altri provider, e anche programmi per il tuo computer come LM Studio. La maggior parte dei provider richiede una chiave API e ti addebita ogni foto.
ai-settings-address = Indirizzo
ai-settings-model = Modello
ai-settings-endpoint-hint = Come https://api.openai.com/v1
ai-settings-model-hint = Un modello che può vedere le foto
ai-permission-local = Le foto restano su questo computer.
ai-permission-remote = ☁ Le foto vengono inviate a { $server }
ai-permission-explanation = Solo quando chiedi parole chiave o a un assistente che consenti qui sotto. Sono copie ridotte senza posizione e altri metadati. Il provider decide quanto a lungo le conserva.
ai-permission-allow = Consenti l'invio di foto lì
ai-permission-assistants = Anche gli assistenti possono inviare foto lì
ai-permission-assistants-hint = Per gli assistenti che hai collegato in Assistenti. Scelgono le foto e il provider può addebitarti ognuna
ai-api-key-label = Chiave API
ai-api-key-temporary = ✔ Conservata finché non chiudi Lumenark
ai-api-key-keychain = ✔ Nel portachiavi di questo computer
ai-api-key-remove = Rimuovi chiave
ai-api-key-save = Salva chiave
ai-check-connection = Controlla connessione
ai-check-no-photo-hint = Non invia foto
# Complete health presentation. App-owned health prose is selected by stable
# keys; raw fallback diagnostics, model names, statuses, and installed-model
# lists remain named raw values. The healthy branch owns the check and space.
ai-check-health = { $works-kind ->
    [healthy] { "✔ " }
   *[unavailable] { "" }
}{ $health-kind ->
    [ready] Pronto a usare il modello { $model }
    [reachable-unknown] { $provider } è raggiungibile, ma non dice se ha { $model }
    [model-missing] { $provider } non ha il modello { $model }
    [model-cannot-see] Il modello { $model } non può vedere le foto
    [ollama-status] Ollama ha restituito lo stato { $status }
    [ollama-missing] Ollama non ha il modello { $model }. Installalo con: ollama pull { $model }{"\u000A"}Modelli installati: { $installed-kind ->
        [none] nessuno
       *[present] { $installed }
    }
   *[raw] { $technical-details }
}
ai-choose-provider-first = Scegli prima come suggerire le parole chiave nelle impostazioni
ai-allow-photos-first = Consenti prima l'invio di foto al provider nelle impostazioni
ai-no-catalog-open = Nessun catalogo aperto
# The problem is rendered from its own stable source on every rebuild.
ai-keywords-provider-error = Impossibile suggerire parole chiave: { $problem-kind ->
    [none] { "" }
   *[present] { $problem }
}
ai-key-remove-failed = Impossibile eliminare la chiave API dal portachiavi: { $kind ->
    [missing] La chiave API non è su questo computer. Inseriscila di nuovo nelle impostazioni
    [locked] Il portachiavi di questo computer è bloccato o non disponibile
    [not-working] Il portachiavi di questo computer non funziona
   *[raw] { $technical-details }
}
# Stable app-owned configuration and keychain failures.
ai-config-enter-address = Inserisci prima l'indirizzo
ai-config-invalid-address = Questo non è un indirizzo
ai-config-invalid-endpoint = { $endpoint } non è un indirizzo
ai-config-enter-model = Inserisci il nome di un modello che possa vedere le foto
ai-config-invalid-model = Questo non è il nome di un modello
ai-config-enter-api-key = Inserisci prima la tua chiave API
ai-config-insecure-api-key-address = L'indirizzo deve iniziare con https://, perché altrimenti altri potrebbero leggere la chiave API
ai-config-invalid-api-key-characters = La chiave API contiene caratteri non validi
ai-config-provider-not-set-up = Il provider { $provider } non è configurato
ai-keychain-missing = La chiave API non è su questo computer. Inseriscila di nuovo nelle impostazioni
ai-keychain-locked = Il portachiavi di questo computer è bloccato o non disponibile
ai-keychain-not-working = Il portachiavi di questo computer non funziona
ai-keychain-raw = { $technical-details }
ai-error-no-photo = Non c'è una foto
# Complete hosted/Ollama operation errors. App-owned wrappers are selected by
# stable operation keys. Provider/reqwest payloads stay raw technical details;
# optional-detail punctuation and all other wording belong to this message.
ai-operation-error = { $kind ->
    [timeout] { $server } non ha risposto in tempo
    [unreachable] { $server } non è raggiungibile. Controlla l'indirizzo e la connessione internet
    [too-much-data] { $server } ha inviato troppi dati
    [no-usable-answer] { $provider } non ha inviato una risposta utilizzabile
    [declined] { $provider } ha rifiutato questa foto
    [key-required] { $provider } richiede una chiave API. Inseriscila nelle impostazioni
    [key-rejected] { $provider } non accetta la chiave API. Controllala nelle impostazioni
    [no-credit] Il tuo account presso { $provider } non ha credito{ $detail-kind ->
        [none] { "" }
       *[present] { ": " }{ $technical-details }
    }
    [not-allowed] { $provider } non lo consente con la tua chiave API{ $detail-kind ->
        [none] { "" }
       *[present] { ": " }{ $technical-details }
    }
    [model-or-address-wrong] { $provider } non ha il modello { $model }, o l'indirizzo è sbagliato{ $detail-kind ->
        [none] { "" }
       *[present] { ": " }{ $technical-details }
    }
    [too-many-requests] { $provider } ha ricevuto troppe richieste, o il tuo credito è esaurito{ $detail-kind ->
        [none] { "" }
       *[present] { ": " }{ $technical-details }
    }
    [moved] { $provider } si è spostato. Inserisci il suo nuovo indirizzo nelle impostazioni
    [server-problem] { $provider } ha un problema al momento ({ $status }){ $detail-kind ->
        [none] { "" }
       *[present] { ": " }{ $technical-details }
    }
    [rejected-photo] { $provider } ha rifiutato la foto ({ $status }){ $detail-kind ->
        [none] { "" }
       *[present] { ": " }{ $technical-details }
    }
    [ollama-health-unreachable] Impossibile raggiungere Ollama a { $endpoint }. Installalo da ollama.com e avvialo
    [ollama-health-invalid-response] Risposta non valida da Ollama: { $technical-details }
    [ollama-generate-unreachable] Impossibile raggiungere Ollama a { $endpoint }: { $technical-details }. È in esecuzione `ollama serve`?
    [ollama-model-missing] Errore Ollama { $status }: { $technical-details }
    [ollama-provider-status] Errore Ollama { $status }: { $technical-details }
    [ollama-invalid-json] JSON non valido da Ollama: { $technical-details }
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
ai-error-unsupported-capability = il provider '{ $provider }' non supporta la capacità { $capability ->
    [denoise] Rimozione rumore
    [sharpen] Nitidezza
    [super-resolution] Super risoluzione
    [subject-masking] Mascheratura soggetto
    [sky-masking] Mascheratura cielo
    [background-masking] Mascheratura sfondo
    [auto-tagging] Tag automatici
    [culling-assist] Assistenza selezione
    [content-aware-remove] Rimozione consapevole del contenuto
    [natural-language-edit] Modifica in linguaggio naturale
   *[other] { $capability }
}
ai-error-no-keywords = La risposta non ha parole chiave
ai-error-cancelled = operazione annullata
ai-error-no-provider = nessun provider assegnato per la capacità { $capability ->
    [denoise] Rimozione rumore
    [sharpen] Nitidezza
    [super-resolution] Super risoluzione
    [subject-masking] Mascheratura soggetto
    [sky-masking] Mascheratura cielo
    [background-masking] Mascheratura sfondo
    [auto-tagging] Tag automatici
    [culling-assist] Assistenza selezione
    [content-aware-remove] Rimozione consapevole del contenuto
    [natural-language-edit] Modifica in linguaggio naturale
   *[other] { $capability }
}

# AI auto-tagging. The summary is one complete message: Rust supplies stable
# presence keys and numeric operands, never translated fragments or punctuation.
ai-keyword-wait = Attendi le altre foto o interrompi la ricerca di parole chiave
ai-keyword-start = Ricerca di parole chiave per { $count ->
    [one] { $count } foto
   *[other] { $count } foto
} con { $provider }…
ai-tag-summary = { $tagged-kind ->
    [zero] Non sono state aggiunte parole chiave
   *[nonzero] Aggiunte parole chiave a { $tagged ->
        [one] { $tagged } foto
       *[other] { $tagged } foto
    }
}{ $stopped-kind ->
    [stopped] , e interrotta prima che fossero fatte tutte le { $total }
   *[running] { "" }
}{ $problem-kind ->
    [none] { "" }
   *[present] . { $failed ->
        [one] { $failed } foto non riuscita
       *[other] { $failed } foto non riuscite
    }: { $problem }
}
ai-keyword-progress-hint = Ricerca di parole chiave con { $provider }
ai-keyword-progress-count = { $done } di { $total }
ai-keyword-cloud-provider = ☁ { $provider }
ai-keyword-cloud-hint = Le foto vengono inviate a { $server }

# The assistant audit-log window. Known tool and outcome keys are app-owned;
# unknown tool names and detail payloads stay raw MCP/audit contract data.
assistant-log-window-title = Modifiche degli assistenti
assistant-log-description = Cosa hanno fatto gli assistenti in questa libreria, le più recenti prima. Le modifiche di una foto possono essere annulate in Sviluppo.
assistant-log-read-error = Impossibile leggere le modifiche: { $technical-details }
assistant-log-empty = Gli assistenti non hanno ancora modificato nulla
assistant-log-only-last = Sono mostrate solo le ultime { $count }.
assistant-log-title = { $tool ->
    [rating] Valutazione
    [color-label] Etichetta colore
    [flag] Contrassegno
    [keywords] Parole chiave
    [new-folder] Nuova cartella
    [custom-fields] Campi personalizzati
    [preset] Predefinito
    [new-layer] Nuovo livello
    [layer] Livello
    [import-started] Importazione avviata
    [import-stopped] Importazione interrotta
    [import-ended] Importazione terminata
    [asked-for-keywords] Richiesta di parole chiave
    [ai-keywords] Parole chiave IA
    [ai-denoise] Rimozione rumore IA
    [server-settings] Impostazioni del server
   *[other] { $tool }
}
assistant-log-title-value = { $tool ->
    [rating] Valutazione: { $value }
    [color-label] Etichetta colore: { $value }
    [flag] Contrassegno: { $value }
    [keywords] Parole chiave: { $value }
    [new-folder] Nuova cartella: { $value }
    [preset] Predefinito: { $value }
    [new-layer] Nuovo livello: { $value }
    [layer] Livello: { $value }
    [import-started] Importazione avviata: { $value }
    [import-ended] Importazione terminata: { $value }
    [asked-for-keywords] Richiesta di parole chiave: { $value }
    [ai-keywords] Parole chiave IA: { $value }
    [ai-denoise] Rimozione rumore IA: { $value }
   *[other] { $tool }: { $value }
}
assistant-log-outcome = { $outcome ->
    [started] Non ancora terminata
    [partial] Ha funzionato solo in parte
    [error] Non riuscita
    [rejected] Rifiutata, niente è cambiato
    [unknown] Interrotta, potrebbe aver cambiato qualcosa
   *[other] { $outcome }
}
assistant-log-photos-more = { $count ->
    [one] { $count } foto o più
   *[other] { $count } foto o più
}
assistant-log-show = Mostra
assistant-log-show-hint = Seleziona queste foto nella Libreria
assistant-log-disabled-import = Termina prima l'importazione o il confronto
assistant-log-disabled-missing = La libreria non ha più queste foto
assistant-log-no-photos = Nessuna foto
assistant-log-details = { $tool}{ "\u000A" }{ $detail }

# Lumenark Hub settings, connection, setup, and recovery. Raw server addresses,
# versions, computer names, dates, codes, and unstructured diagnostics stay raw
# named values. Stable select keys are app-side values, never English text.
hub-settings-title = Lumenark Hub
hub-settings-description = Un server gestito da te o da qualcuno che conosci, per gallerie e progetti condivisi. Lumenark funziona completamente senza.
hub-settings-toggle = Usa un Lumenark Hub
hub-status-waiting = In attesa dell'Hub…
hub-field-server = Server
hub-field-port = Porta
hub-address-https-hint = Lumenark si collega con HTTPS. Lascia la porta vuota se non la conosci.
hub-button-connect = Collega
hub-setup-found = ✔ Trovato Hub { $version }. Come vuoi collegare questo computer?
hub-setup-kind-first = L'Hub è nuovo
hub-setup-kind-add = Ho un altro computer
hub-setup-kind-join = Sono stato invitato
hub-setup-kind-recover = Ho perso i miei computer
hub-setup-desc-first = Questo diventa il primo computer dell'Hub. Ricevi un codice di recupero che devi conservare in un posto sicuro.
hub-setup-desc-add = Apri questa pagina su un computer già collegato, scegli «Aggiungi un computer» e inserisci qui il codice. Questo computer riceve poi tutti i tuoi diritti.
hub-setup-desc-join = Inserisci il codice che qualcuno ti ha dato per il suo progetto. I codici funzionano una volta e per 15 minuti.
hub-setup-desc-recover = Inserisci il tuo codice di recupero. Tutti gli altri tuoi computer perdono l'accesso. Il codice funziona una sola volta e ne ricevi uno nuovo.
hub-field-recovery-code = Codice di recupero
hub-field-code = Codice
hub-field-computer-name = Nome di questo computer
hub-field-your-name = Il tuo nome
hub-field-your-name-hint = Lo vedono gli altri
hub-button-set-up = Configura l'Hub
hub-button-connect-computer = Collega questo computer
hub-button-join-project = Partecipa al progetto
hub-button-recover = Recupera accesso
hub-connected-server = Server: { $server }
hub-button-change-server = Cambia…
hub-status-connected = ✔ Collegato, versione { $version }
hub-guest-description = Questo Hub appartiene a qualcun altro. Puoi partecipare ai suoi progetti, ma non condividere i tuoi né pubblicare gallerie.
hub-computers-guest = I tuoi computer con accesso:
hub-computers-owner = Computer con accesso:
hub-computer-since = dal { $date }
hub-computer-this = Questo computer
hub-warning-lost-code = Non hai un codice di recupero che funzioni, perché la risposta dell'Hub con esso è andata persa. Creane uno nuovo, così non perdi l'accesso.
hub-button-add-computer = Aggiungi un computer
hub-button-add-computer-hint = Per un'altra persona, condividi un progetto e invitala lì
hub-button-new-recovery-code = Nuovo codice di recupero…
hub-button-new-recovery-code-hint = Se non trovi il tuo o qualcun altro lo ha visto
hub-button-disconnect = Scollega questo computer
hub-button-disconnect-local = Scollega senza avvisare l'Hub
hub-button-disconnect-local-hint = Elimina la chiave da questo computer. L'Hub elenca ancora il computer finché non lo rimuovi su un altro
hub-pairing-code-label = Inserisci questo codice sull'altro computer:
hub-pairing-code-expiry = Funziona una volta e per altri { $minutes } minuti.
hub-pairing-code-warning = Solo per i tuoi computer: chi ha questo codice riceve tutti i tuoi diritti.
hub-question-remove-title = Rimuovere «{ $name }»?
hub-question-remove-text = Perde subito l'accesso all'Hub. Le sue foto e modifiche restano su di esso.
hub-question-disconnect-title = Scollegare questo computer?
# The only-kind select owns the conditional sentence and its leading space.
hub-question-disconnect-text = Questo computer perde l'accesso all'Hub. Le tue foto e modifiche restano qui.{ $only-kind ->
    [only] { " " }È l'unico computer con accesso, quindi puoi rientrare solo con il codice di recupero.
   *[other] { "" }
}
hub-question-change-server-title = Cambiare il server?
hub-question-change-server-text = Un altro server richiede la sua configurazione e i progetti condivisi smettono di sincronizzarsi. Questo computer conserva l'accesso a quello attuale. Se non lo vuoi, scollegalo prima.
hub-question-new-recovery-code-title = Creare un nuovo codice di recupero?
hub-question-new-recovery-code-text = Quello che hai ora smette subito di funzionare. Tutti i computer conservano l'accesso.
hub-button-disconnect-confirm = Scollega
hub-button-create-confirm = Crea
hub-recovery-code-title = Salva il tuo codice di recupero
hub-recovery-code-description = Se perdi tutti i tuoi computer, questo codice è l'unico modo per tornare al tuo Hub. Quelli precedenti non funzionano più. Non viene mostrato di nuovo e Lumenark non lo memorizza.
hub-recovery-code-saved-toggle = Ho salvato il codice in un posto sicuro
hub-button-done = Fatto
hub-status-disconnected = Questo computer è scollegato dall'Hub
hub-status-disconnected-removal = Scollegato. Rimuovi questo computer anche dall'elenco su un altro
hub-status-connected-success = Questo computer è collegato all'Hub
# Problem wrappers. The inner problem is rendered fresh from its own stable
# source on every display, never cached as a prelocalized fragment.
hub-problem-uncertain-setup = { $problem }. Potrebbe aver funzionato comunque, quindi riprova
hub-problem-name-not-saved = L'Hub non ha ricevuto il tuo nome. Salvalo di nuovo. { $problem }
hub-problem-key-refused-access-lost = L'Hub non accetta più la chiave di questo computer. Collegalo di nuovo. Le tue foto e modifiche sono ancora qui

# Structured HubError variants mapped at the app boundary. String payloads are
# classified by their production origin, never by matching English display
# text. Raw payloads stay technical details.
# kind is a stable AddressProblem key; server and host are raw values.
hub-error-address = { $kind ->
    [empty] Inserisci l'indirizzo del server
    [invalid] «{ $server }» non è l'indirizzo di un server
    [has-credentials] L'indirizzo non deve contenere un nome utente o una password
    [has-extra] Inserisci solo il server, come { $host }, senza ciò che viene dopo
    [needs-https] Lumenark si collega solo con HTTPS, perché altrimenti altri nella rete potrebbero leggere la chiave. L'Hub richiede un certificato
    [invalid-port] La porta deve essere da 1 a 65535
   *[other] { $kind }
}
# kind is a stable ConnectionProblem key; server is the raw origin.
hub-error-connection = { $kind ->
    [disconnected] { $server } ha terminato la connessione
    [certificate] Questo computer non si fida del certificato di { $server }. Installa il certificato nel sistema operativo o controlla l'indirizzo
    [timeout] { $server } non ha risposto in tempo
    [unreachable] { $server } non è raggiungibile. Controlla l'indirizzo e la connessione
   *[raw] { $technical-details }
}
hub-error-not-a-hub = Non c'è un Lumenark Hub a { $server }. Controlla l'indirizzo e la porta
hub-error-hub-is-newer = Questo Hub è troppo recente per questa versione di Lumenark. Aggiorna Lumenark (Hub { $version })
hub-error-hub-is-older = Questo Hub è troppo vecchio per questa versione di Lumenark. Aggiorna l'Hub (Hub { $version })
hub-error-key-refused = L'Hub non accetta più la chiave di questo computer. Collegalo di nuovo
hub-error-already-set-up = Questo Hub è già configurato. Aggiungi questo computer con un codice da uno collegato
hub-error-invalid-code = Il codice è sbagliato, è stato usato o è scaduto. Chiedine uno nuovo
hub-error-not-allowed = Non hai il permesso di farlo. Chiedi al proprietario dell'Hub
hub-error-needs-https = L'Hub non accetta connessioni senza HTTPS
hub-error-busy = L'Hub ha ricevuto troppe richieste. Riprova tra { $seconds } secondi
hub-error-not-found = L'Hub non ha più questo
hub-error-access-ended = Non hai più accesso a questo progetto
hub-error-not-ready = Il file non è ancora nell'Hub
hub-error-too-large = L'Hub non accetta file di queste dimensioni
hub-error-refused = L'Hub non è riuscito: { $technical-details }
hub-error-hub = L'Hub ha un problema: { $technical-details }
hub-error-local = { $technical-details }

# App-owned Plugin window and effect chrome. Plugin manifest and parameter
# values are raw named arguments, never text for the catalog to translate.
plugin-settings-hint = I plugin aggiungono effetti, che usi come livelli. Non possono leggere i tuoi file né usare la rete.
plugin-install = Installa…
plugin-install-hint = Scegli un file .wasm
plugin-none-installed = Nessun plugin installato.
# name is the raw file name; technical-details is the raw file diagnostic.
plugin-file-problem = { $name }: { $technical-details }
# name is the raw manifest name supplied by the plugin.
plugin-status-installed = Plugin «{ $name }» installato
plugin-status-updated = Plugin «{ $name }» aggiornato
plugin-effect-menu = Effetto
plugin-effect-menu-empty = Gli effetti vengono dai plugin
# technical-details is the raw effect diagnostic, not a translated fragment.
plugin-effect-warning = Questo effetto non funziona: { $technical-details }. La foto viene mostrata senza. Per esportare la foto, nascondi questo livello.
# name and id are the raw saved effect name and plugin ID.
plugin-effect-missing = { $name } ({ $id })
plugin-error-change-effect = Impossibile modificare l'effetto: { $technical-details }
plugin-enabled-hint = Se il plugin può essere usato
plugin-remove-confirmation = Le foto con questo effetto vengono poi mostrate senza. Possono essere esportate solo se il livello è nascosto.
plugin-remove-confirm = Rimuovi plugin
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
plugin-error-not-a-plugin = Il plugin non può essere usato: non è un plugin per Lumenark
plugin-error-manifest = Il plugin non può essere usato: la descrizione del plugin è sbagliata: { $technical-details }
plugin-error-too-new = Il plugin non può essere usato: il plugin richiede una versione più recente di Lumenark
plugin-error-access = Il plugin non può essere usato: il plugin vuole accedere a qualcosa che Lumenark non consente: { $technical-details }
plugin-error-incomplete = Il plugin non può essere usato: il plugin è incompleto: { $technical-details }
plugin-error-damaged = Il plugin non può essere usato: il plugin è danneggiato: { $technical-details }
plugin-error-too-slow = Il plugin non può essere usato: il plugin ha impiegato troppo tempo
plugin-error-stopped = Il plugin non può essere usato: il plugin si è fermato con un errore: { $technical-details }
