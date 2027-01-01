# lumenark: tag = ro
# lumenark: autonym = Română
# lumenark: script = Latn
# lumenark: direction = ltr
# lumenark: origin = ai-assisted
# lumenark: review = unreviewed
# lumenark: technical = validated

# The main window title. The product name is not translated.
main-window-title = Lumenark

# The main window title of a development build, which uses its own catalog and
# settings. The suffix tells development builds apart.
main-window-title-development = Lumenark (dezvoltare)

# The title of the app-owned startup error dialog. Native buttons and window
# chrome follow the operating system, not this catalog.
startup-error-title = Lumenark

# The message wrapper of the app-owned startup error dialog.
# { $technical-details } is the raw, untranslated diagnostic of the operating
# system or a library. It is identified as technical details and is never
# claimed as translated.
startup-error-description = Lumenark a trebuit să se închidă: { $technical-details }

# Application shell and status foundation. Product names, credit names,
# license identifiers, URLs, paths, and raw diagnostics are not translated.
status-ready = Gata
# { $technical-details } is why the graphics card cannot be used.
status-uses-cpu = Se folosește randarea CPU mai lentă ({ $technical-details })
status-without-effect = Efectul „{ $name }” nu poate fi folosit: { $technical-details }
error-folder-open = Nu s-a putut deschide folderul: { $technical-details }
status-with-technical-details = { $status } — { $technical-details }
app-version = Versiunea { $version }
settings-label = Setări
shortcut-hint = { $action } ({ $shortcut })
menu-settings = Setări…
menu-plugins = Pluginuri…
menu-galleries = Galerii…
menu-shared-projects = Proiecte partajate…
menu-import-history = Istoric importuri…
menu-assistant-changes = Modificări ale asistenților…
menu-catalog-backup = Copie de rezervă a catalogului…
menu-about = Despre…
menu-exit = Ieșire
menu-tooltip = Meniu
module-library = Bibliotecă
module-develop = Editare
module-export = Export
module-print = Imprimare
module-export-hint-library = Selectează mai întâi fotografiile de exportat
module-export-hint-photo = Deschide mai întâi o fotografie
about-title = Despre Lumenark
about-credits = Credite
about-license = Licență:
about-home-page = Pagină principală
device-lost-saved = Placa grafică a încetat să răspundă, iar Lumenark trebuie să se închidă. Editările tale sunt salvate. Pornește din nou Lumenark.
device-lost-unsaved = Placa grafică a încetat să răspundă, iar Lumenark trebuie să se închidă. Ultimele tale editări nu au putut fi salvate. Pornește din nou Lumenark.
exit-save-error = Ultimele tale editări nu au putut fi salvate: { $technical-details }
status-photo-count = { $count ->
    [one] { $count } fotografie
    [few] { $count } fotografii
   *[other] { $count } de fotografii
}
status-video-opened = Videoclipul este deschis în playerul implicit
error-video-play = Nu s-a putut reda videoclipul: { $technical-details }
error-thumbnail-create = Nu s-a putut crea miniatura: { $technical-details }
error-catalog-read = Nu s-a putut citi catalogul: { $technical-details }
status-other-edits = { $author } a editat de asemenea această fotografie. Acele editări sunt în istoric
status-other-edits-assistant = Un asistent a editat de asemenea această fotografie. Acele editări sunt în istoric
status-edits-saved-again = Editările sunt din nou salvate
error-edits-save-retry = Nu s-au putut salva editările, se încearcă din nou: { $technical-details }
status-shared-photo-read-only = Nu poți edita această fotografie dintr-un proiect partajat. Creează o copie virtuală pentru a o edita
error-edits-read = Nu s-au putut citi editările: { $technical-details }
error-soft-proof = Soft proof este dezactivat: { $technical-details }

# A damaged library. Paths and raw diagnostics are values.
recovery-checking = Se verifică biblioteca…
recovery-repairing = Se repară biblioteca. Poate dura câteva minute…
recovery-replacing = Se deschide biblioteca…
# { $kind } is a stable structured-kind key from BackupErrorInfo. The raw
# branch is an unstructured diagnostic and remains verbatim technical details.
# Every branch keeps the legacy "Details: " wrapper byte-identical.
recovery-reason = { $kind ->
    [restore-from-itself] Details: Acest fișier este chiar catalogul. Alege o copie de rezervă
    [backup-missing] Details: Copia de rezervă a dispărut: { $path }
    [damaged-copy] Details: Copia diferă de fișierul original
    [catalog-unsupported-version] Details: Versiunea de schemă a catalogului { $found } este mai nouă decât versiunea acceptată { $supported }
    [catalog-not-found] Details: Catalogul nu a fost găsit la calea: { $path }
    [catalog-in-use] Details: Catalogul este în uz
    [catalog-damaged] Details: Catalogul este deteriorat: { $technical-details }
   *[raw] Details: { $technical-details }
}
recovery-damaged-title = Biblioteca ta este deteriorată
recovery-damaged-text = O parte din fișierul cu biblioteca și editările tale nu poate fi citită. Fotografiile tale nu sunt afectate. Lumenark poate încerca să o repare și păstrează fișierul deteriorat.
recovery-damaged-open = Poți continua fără să o repari, dar pot lipsi fotografii, deteriorarea se poate agrava, iar ce modifici acum se poate pierde.
recovery-wait = Pentru a o repara, așteaptă până se termină importurile, exporturile și celelalte sarcini.
recovery-repair = Încearcă repararea
recovery-show-backups = Arată copiile de rezervă…
recovery-not-now = Nu acum
recovery-close = Închide Lumenark
recovery-try-again = Încearcă din nou
recovery-incomplete-title = Biblioteca poate fi reparată doar parțial
recovery-saved-photos = { $count ->
    [one] { $count } fotografie poate fi salvată.
    [few] { $count } fotografii pot fi salvate.
   *[other] { $count } de fotografii pot fi salvate.
}
recovery-lost-photos = { $count ->
    [one] Cel puțin { $count } fotografie s-a pierdut din bibliotecă. Fișierul ei nu este afectat și o poți importa din nou.
    [few] Cel puțin { $count } fotografii s-au pierdut din bibliotecă. Fișierele lor nu sunt afectate și le poți importa din nou.
   *[other] Cel puțin { $count } de fotografii s-au pierdut din bibliotecă. Fișierele lor nu sunt afectate și le poți importa din nou.
}
recovery-lost-edits = { $count ->
    [one] { $count } fotografie revine la editări anterioare sau nu are niciuna.
    [few] { $count } fotografii revin la editări anterioare sau nu au niciuna.
   *[other] { $count } de fotografii revin la editări anterioare sau nu au niciuna.
}
recovery-lost-others = { $count ->
    [one] Cel puțin { $count } altă intrare s-a pierdut, precum un pas din istoric, un folder sau un cuvânt cheie.
    [few] Cel puțin { $count } alte intrări s-au pierdut, precum pași din istoric, foldere sau cuvinte cheie.
   *[other] Cel puțin { $count } de alte intrări s-au pierdut, precum pași din istoric, foldere sau cuvinte cheie.
}
recovery-left-projects = Proiectele partajate sunt deconectate, ca să nu se șteargă nimic pentru ceilalți. Te poți alătura din nou.
recovery-lost-files = Fișierele fotografiilor pierdute
recovery-copy-files = Copiază lista
recovery-backup = Ultima copie de rezervă bună este din { $time }, cu { $count ->
    [one] { $count } fotografie.
    [few] { $count } fotografii.
   *[other] { $count } de fotografii.
}
recovery-no-backup = Nu există nicio copie de rezervă bună în folderul de copii de rezervă.
recovery-kept = Fișierul deteriorat este păstrat, orice ai alege.
recovery-use-repaired = Folosește biblioteca reparată
recovery-restore = Restaurează această copie de rezervă
recovery-failed-title = Biblioteca nu poate fi reparată
recovery-empty = Începe cu o bibliotecă goală…
recovery-empty-title = Începi cu o bibliotecă goală?
recovery-empty-text = Fotografiile rămân unde sunt și le poți importa din nou. Noua bibliotecă nu are editările, evaluările, folderele și cuvintele tale cheie. Fișierul deteriorat este păstrat.
recovery-empty-accept = Începe goală
recovery-status-repaired = Biblioteca este reparată și nu s-a găsit nicio pierdere. Are { $count ->
    [one] { $count } fotografie.
    [few] { $count } fotografii.
   *[other] { $count } de fotografii.
} Fișierul deteriorat este păstrat ca { $path }
recovery-status-replaced = Biblioteca este gata. Fișierul deteriorat este păstrat ca { $path }

# Settings window, language selector, and literals owned by settings/window.rs.
# Text inside child settings pages is migrated with those pages.
settings-window-title = Setări
settings-page-general = General
settings-page-appearance = Aspect
settings-page-import = Import
settings-page-metadata = Metadate
settings-page-collaboration = Colaborare
settings-page-color = Ecran și imprimare
settings-page-pen = Pen și tabletă
settings-page-export = Export
settings-page-codecs = Codecuri

# Codec settings. Provider/library names and versions stay raw at call sites.
# Availability and operation use stable domain keys.
codec-availability = { $status ->
    [built-in] Integrat
    [installed] Instalat
    [fallback] Variantă de compatibilitate
    [not-offered] Nu este oferit
   *[missing] Lipsă
}
codec-operation = { $operation ->
    [opening] Deschidere
   *[exporting] Exportare
}
codec-provider-built-in = Integrat
codec-provider-original-file-copy = Copie a fișierului original
# { $provider } is a raw technical library name, never translated.
codec-provider-bundled = { $provider } inclus
# This registry hint was historically the same bytes on every OS. Do not
# substitute the Library's intentionally OS-specific HEIC guidance.
codec-missing-heic-registry = Fotografiile HEIC au nevoie de libheif cu un decodor pentru HEVC. Pe Fedora, instalează libheif-freeworld din RPM Fusion; pe Ubuntu și Debian, libheif1 și libheif-plugin-libde265. Apoi repornește aplicația
# Known non-missing capability details. Missing guidance reuses the shared
# LibraryMissingCodec messages and their stable MissingCodecKind mapping.
codec-detail = { $detail ->
    [always-available] Întotdeauna disponibil
    [installed] Instalat
    [jxl-installed] Instalat. Animația, CMYK și culorile spot nu sunt acceptate
    [avif-installed] Instalat. Exportul HDR 10-bit folosește encoderul inclus
    [avif-fallback] Variantă de compatibilitate: nu s-a găsit un encoder AV1 de sistem. Exportul HDR 10-bit folosește întotdeauna encoderul inclus
    [dng-copy] Exportul DNG copiază fișierul original
    [not-offered] Această operație nu este oferită
    [jxl-export-not-offered] Exportul JPEG XL nu este oferit
    [heic-export-not-offered] Exportul HEIC nu este oferit
    [raw-export-not-offered] Exportul RAW nu este oferit; exportă în JPEG, PNG, TIFF, WebP sau AVIF
    [video-opening-not-offered] Videoclipurile sunt păstrate lângă fotografii; alte programe le redau
   *[video-export-not-offered] Exportul video nu este oferit
}
codec-format-video = Video
# The legacy English description contains literal backslash-n sequences, not
# newline characters. The Fluent string literals preserve those exact bytes.
codec-settings-description = Fotografiile JPEG, PNG, TIFF și RAW sunt integrate. HEIC, AVIF, WebP și JPEG XL folosesc bibliotecile de codecuri instalate pe acest computer, așa că ceea ce se deschide depinde de ce este instalat. Apple ProRAW are propriul decodor JPEG XL în Lumenark și nu are nevoie de libjxl. După instalarea unui codec, apasă „Rescanare”.
codec-settings-rescan = Rescanare
codec-settings-rescan-hint = Încarcă din nou bibliotecile de codecuri, de exemplu după instalarea unuia
codec-settings-rescan-status = Bibliotecile de codecuri au fost scanate din nou
codec-settings-format-header = Format
codec-settings-operation-header = Operație
codec-settings-status-header = Stare
codec-settings-provider-header = Furnizor și îndrumări
settings-page-backup = Copie de rezervă
settings-page-ai = AI
settings-page-plugins = Pluginuri
settings-page-shortcuts = Comenzi rapide
settings-metadata-creator = Creator și drepturi de autor
settings-metadata-custom-fields = Câmpuri personalizate
settings-metadata-custom-templates = Șabloane pentru câmpuri personalizate
settings-metadata-sidecars = Fișiere sidecar XMP
settings-color-screen = Culorile ecranului
settings-color-hdr = Interval dinamic înalt
settings-color-soft-proof = Soft proof
settings-export-defaults-hint = Acestea sunt aceleași alegeri ca în Export. Se folosesc pentru fiecare fotografie exportată fără un preset.
language-title = Limbă
language-system-default = Implicit de sistem
catalog-label-source = { $autonym } · Sursă
catalog-label-ai-draft = { $autonym } · Schiță AI
catalog-label-ai-assisted-reviewed = { $autonym } · Asistat de AI · revizuit
catalog-label-unreviewed = { $autonym } · Neverificat
catalog-label-reviewed = { $autonym } · Revizuit
language-catalog-not-loaded = Catalogul „{ $requested }” nu a putut fi încărcat.
language-explicit-fallback = „{ $requested }” este indisponibil; se folosește { $active-name } ({ $active-tag }).
language-explicit-matched = „{ $requested }” corespunde cu { $active-name } ({ $active-tag }).
language-system-fallback = Nicio limbă a sistemului nu corespunde unui catalog instalat; se folosește { $active-name } ({ $active-tag }).
# The button opens the folder where users put language files.
language-open-folder = Deschide folderul de limbi
language-open-folder-hint = Pune fișierele de limbă (.ftl) în acest folder pentru a adăuga sau corecta o limbă, apoi alege din nou limba
language-progress = { $translated } din { $total } texte sunt traduse. Pentru celelalte se folosește engleza.
# { $file } is the name of a language file, and { $technical-details } the untranslated reason.
language-file-broken = „{ $file }” nu poate fi folosit: { $technical-details }
language-file-says-english = „{ $file }” spune încă că este engleză. Modifică liniile de la începutul lui care încep cu „# lumenark:”
language-file-right-to-left = „{ $file }” nu poate fi folosit: Lumenark nu poate afișa încă text de la dreapta la stânga
language-file-outdated = { $count ->
    [one] „{ $file }” are 1 text care nu se potrivește acestei versiuni de Lumenark. Pentru el se folosește engleza.
    [few] „{ $file }” are { $count } texte care nu se potrivesc acestei versiuni de Lumenark. Pentru ele se folosește engleza.
   *[other] „{ $file }” are { $count } de texte care nu se potrivesc acestei versiuni de Lumenark. Pentru ele se folosește engleza.
}
language-system-effective = Limba efectivă: { $active-name } ({ $active-tag }).
settings-profiles-title = Profil de setări
settings-profiles-description = Seturi diferite de setări, de exemplu pentru acasă și pentru un studio.
settings-start-with = Începe cu
settings-show-filmstrip = Arată pelicula sub fotografie
settings-read-ahead = Citește dinainte fotografia următoare și pe cea anterioară
settings-read-ahead-hint = Se deschid mai repede, dar au nevoie de până la 1 GB de memorie
settings-histogram = Histogramă
histogram-brightness = Lumină
settings-show-photo-map = Arată o hartă pentru fotografiile cu o locație
settings-map-privacy = Harta provine de la OpenStreetMap, care poate vedea ce zonă privești. Fără hartă, Lumenark nu o contactează și totuși arată coordonatele și locul.
settings-restore-panel-layout = Restaurează aspectul panourilor
settings-restore-panel-layout-hint = Adu panourile de lângă fotografie înapoi unde erau la început
status-panels-restored = Panourile sunt din nou la locurile lor inițiale
settings-interface-title = Interfață
settings-reset-interface = Resetează interfața…
settings-reset-interface-hint = Revino la cum arăta Lumenark când l-ai pornit prima dată
settings-reset-confirmation = Aceasta resetează tema, dimensiunea textului, panourile și dimensiunile lor, pelicula, histograma, dimensiunea miniaturilor, cu ce pornește Lumenark și limba la Implicit de sistem. Modificările temei pe care nu le-ai salvat se pierd.
settings-reset-preserved = Fotografiile, editările, temele salvate, profilurile de setări, comenzile rapide și toate celelalte setări rămân.
settings-reset-confirm = Resetează
dialog-cancel = Anulează
status-interface-reset = Interfața arată ca la început
settings-import-description = Ce se sugerează când imporți fotografii. Poți schimba de fiecare dată.
settings-import-photos = Importă fotografii
settings-new-raw = Fotografii RAW noi
settings-sharpen-new-raw = Începe cu ascuțire și reducerea zgomotului
settings-sharpen-new-raw-hint = Camerele fac la fel cu fotografiile lor JPEG. Reducerea zgomotului depinde de valoarea ISO. Fotografiile care sunt deja în bibliotecă nu se schimbă.
settings-correct-lens-new-raw = Începe cu obiectiv corectat
settings-correct-lens-new-raw-hint = Folosește baza de date de obiective sau ce a stocat camera în fotografie. Fotografiile care sunt deja în bibliotecă nu se schimbă.
settings-watched-folder = Folder monitorizat
settings-files = Fișiere
settings-tethered-sessions = Sesiuni tethered

# Settings profiles. Profile names, setting names, paths, and missing-item
# diagnostics are values, not translated fragments.
profile-save-as-menu = Salvează ca profil…
profile-none = Niciunul
profile-selected-changed = { $name } (modificat)
profile-no-profiles = Niciun profil încă
profile-save-as = Salvează ca…
profile-save-as-hint = Salvează toate setările și aspectul panourilor sub un nume
profile-import = Importă…
profile-import-hint = Adaugă un profil dintr-un fișier și folosește-l
profile-undo-switch = Anulează comutarea
profile-undo-switch-hint = Recuperează setările pe care le aveai înainte
profile-always-start = Pornește întotdeauna cu acest profil
profile-always-start-hint = Modificările setărilor sunt păstrate atunci doar dacă actualizezi profilul
profile-name-hint = Nume
profile-rename = Redenumește
profile-rename-menu = Redenumește…
profile-replace = Înlocuiește
profile-save = Salvează
status-profile-previous-restored = Setările anterioare au revenit
status-profile-renamed = Profilul a fost redenumit în „{ $name }”
status-profile-deleted = Profilul „{ $name }” a fost șters
status-profile-start-with = Lumenark pornește cu profilul „{ $name }”
status-profile-start-last = Lumenark pornește cu ultimele setări
error-profile-use = Nu s-a putut folosi profilul: { $technical-details }
profile-rejected-settings = Această versiune de Lumenark nu poate folosi: { $names }
error-profile-save = Nu s-a putut salva profilul: { $technical-details }
status-profile-applied = Se folosesc setările din „{ $name }”
status-profile-saved = Profilul „{ $name }” a fost salvat
error-profiles-save = Nu s-au putut salva profilurile: { $technical-details }
status-profile-exported = Exportat în { $path }
error-profile-export = Nu s-a putut exporta profilul: { $technical-details }
error-profile-import = Nu s-a putut importa profilul: { $technical-details }
status-profile-imported = Profilul „{ $name }” a fost importat
profile-import-missing-header = Nu există pe acest computer, așa că setarea ta rămâne:
# Settings-profile import missing-path problems. { $kind } is the stable
# MissingPathKind key selecting the branch; { $path } is the raw user path,
# never translated. Each branch renders "{label}: { $path }" byte-identical
# to the previous services Display format.
profile-import-missing-path = { $kind ->
    [screen-profile] Profilul de culoare al ecranului: { $path }
    [soft-proof-profile] Profil pentru soft proof: { $path }
    [export-color-profile] Profil de culoare pentru exporturi: { $path }
    [export-folder] Folder pentru exporturi: { $path }
    [import-folder] Folder pentru importuri: { $path }
    [watched-folder] Folder monitorizat: { $path }
    [watched-destination] Folder pentru fotografiile folderului monitorizat: { $path }
    [tether-folder] Folder pentru tethering: { $path }
   *[profile-import-missing-path-raw] { $path }
}
profile-update = Actualizează
profile-update-hint = Salvează setările curente în „{ $name }”
profile-update-disabled-hint = Setările sunt la fel ca în profil
profile-more = Mai multe
profile-export-menu = Exportă…
profile-export-hint = Salvează-l ca fișier pentru alt computer. Conține textele tale de creator și drepturi de autor și numele folderelor, dar nu setările pentru copii de rezervă
profile-delete = Șterge
profile-delete-hint = Setările curente rămân neschimbate
profile-file-filter = Profiluri de setări

# Common black-point, soft-proof, and watermark controls. ICC/RGB/CMYK and
# "version 4" are technical tokens. Enum keys are stable app-side values.
settings-black-point-compensation = Compensare a punctului de negru
settings-black-point-compensation-hint = Face umbrele puțin mai luminoase, pentru că nicio imprimare nu este la fel de întunecată ca un ecran. Fără ea, detaliile din umbrele foarte întunecate se pierd. Tabelele percepțuale ale profilurilor mai noi (versiunea 4) fac mereu acest lucru.
settings-soft-proof-enabled = Arată fotografia cum ar arăta imprimată
settings-soft-proof-no-profile = Profil: Niciun profil
settings-soft-proof-profile = Profil: { $file-name }
settings-soft-proof-profile-hint = Profilul ICC al imprimantei și hârtiei, pentru RGB sau CMYK
file-filter-color-profiles = Profiluri de culoare
settings-soft-proof-intent = Intenție de randare
rendering-intent = { $intent ->
   *[perceptual] Perceptuală
    [relative-colorimetric] Colorimetrică relativă
}
settings-gamut-warning = Avertisment de gamut
settings-gamut-warning-hint = Evidențiază culorile pe care imprimanta nu le poate reproduce.
settings-watermark-enabled = Filigran la export
settings-watermark-enabled-hint = Se aplică la fiecare export. Un filigran de proiect are prioritate.
settings-watermark-text = Text
settings-watermark-position = Poziție
settings-watermark-size = Dimensiune
settings-watermark-size-value = { $scale } din lățime
settings-watermark-opacity = Opacitate
settings-watermark-color = Culoare
watermark-position = { $position ->
   *[top-center] Sus centru
    [top-left] Stânga sus
    [top-right] Dreapta sus
    [center-left] Stânga centru
    [center] Centru
    [center-right] Dreapta centru
    [bottom-left] Stânga jos
    [bottom-center] Jos centru
    [bottom-right] Dreapta jos
}
watermark-color = { $color ->
   *[white] Alb
    [black] Negru
}

# Assistant and before/after compare feedback. Zero uses a separate complete
# message because English plural rules have no numeric zero category.
status-assistant-changed-library = Un asistent a modificat biblioteca
status-assistant-changed = { $count ->
    [one] Un asistent a modificat o fotografie
    [few] Un asistent a modificat { $count } fotografii
   *[other] Un asistent a modificat { $count } de fotografii
}
status-assistant-edited-photo = { $author } a editat această fotografie. O poți anula
status-assistant-edited-photo-default = Un asistent a editat această fotografie. O poți anula
error-assistant-read-edits = Nu s-au putut citi editările făcute în altă parte: { $technical-details }
error-edited-elsewhere = Fotografia a fost editată în altă parte în același timp
settings-assistants-title = Asistenți
settings-assistants-description = Asistenții cu MCP, precum Claude, pot importa fotografii, căuta în biblioteca ta și evalua și edita fotografii. Aceasta funcționează și cât timp Lumenark este deschis.
settings-assistants-allow-changes = Permite modificări
settings-assistants-allow-changes-hint = Asistenții nu pot șterge niciodată fotografii sau modifica fișierele originale
settings-assistants-install-instructions = Adaugă aceasta la setările MCP ale asistentului tău și pornește-l din nou:
action-copy = Copiere
status-assistant-settings-copied = Setările pentru asistentul tău au fost copiate
settings-assistants-privacy = Asistenții pot trimite furnizorului lor ceea ce văd, inclusiv previzualizări ale fotografiilor.
settings-assistants-show-changes-hint = Ce au făcut asistenții în această bibliotecă
settings-assistants-show-changes = Arată modificările…
status-compare-on = Comparație înainte/după activată — trage de separator
status-compare-off = Comparație înainte/după dezactivată

# Opening photos and reports. Paths, filenames, preset names, author/field
# names, and raw diagnostics are values. Report keys are stable app values.
file-filter-photos = Fotografii
error-open-photo = Nu s-a putut deschide fotografia: { $technical-details }
status-opening-photo = Se deschide { $path }…
status-needs-original = Aceasta are nevoie de original, care este pe alt computer și nu este încă aici
error-open-image = Nu s-a putut deschide imaginea: { $technical-details }
status-photo-loaded = Încărcat: { $filename } ({ $width }x{ $height })
status-photo-loaded-foreign-edits = Încărcat: { $filename } ({ $width }x{ $height }). S-au găsit editări străine: { $fields }. Câmpurile globale acceptate sunt importate când sunt compatibile
opening-report-title = { $report-kind ->
   *[develop] Compatibilitate Editare pentru { $filename }
    [combined] Rapoarte de import pentru { $filename }
    [comments] Probleme la importul comentariilor pentru { $filename }
}
status-project-preset-applied = Preset de proiect aplicat: „{ $preset-name }”
error-open-compare-photo = Nu s-a putut deschide fotografia de comparat: { $technical-details }
dialog-edits-save-confirm = Ultimele tale editări nu au putut fi salvate: { $technical-details }{ "\u000A\u000A" }Continui și le pierzi?
error-file-missing = Fișierul lipsește sau unitatea lui nu este conectată: { $path }
error-photo-missing = Fotografia lipsește sau unitatea ei nu este conectată
error-file-changed = Fișierul a fost modificat de alt program după importul lui: { $path }
error-project-folder-not-found = Folderul de pe disc al proiectului „{ $project }” nu a fost găsit: { $path }. Conectează unitatea lui sau alege alt folder în setările proiectului
error-image-not-in-catalog = Fotografia nu este în catalog: { $image }

# Structured service errors: file operations, backup, destination, camera, and
# import/job state. Paths, camera names, and version numbers are values.
error-backup-missing = Copia de rezervă a dispărut: { $path }
error-restore-from-itself = Acest fișier este chiar catalogul. Alege o copie de rezervă
error-damaged-copy = Copia diferă de fișierul original
error-would-overwrite-original = Se refuză suprascrierea unei imagini originale: { $path }
error-destination-exists = Fișierul destinație există deja: { $path }
error-destination-required = Fotografiile de pe o cameră sau un card de memorie trebuie copiate într-un folder
error-folder-missing = Acest folder nu există: { $path }
error-source-missing = Folderul sursă lipsește sau unitatea lui nu este conectată: { $path }
error-destination-missing = Folderul destinație lipsește sau unitatea lui nu este conectată: { $path }
error-copy-changed = Biblioteca are această fotografie, dar fișierul ei lipsește sau a fost modificat: { $path }
error-camera-locked = Camera nu arată nicio fotografie. Deblocheaz-o și permite accesul la fișiere dacă cere
error-camera-in-use = Alt program folosește camera. Închide programele care îi arată fotografiile, apoi conecteaz-o din nou
error-camera-not-allowed = Sistemul nu permite accesul la cameră
error-camera-disconnected = Conexiunea la cameră s-a pierdut
error-camera-missing = Această cameră nu este conectată: { $camera }. Conecteaz-o și pornește-o, apoi continuă
error-photo-not-on-camera = Fotografia nu mai este pe cameră
error-job-missing = Acest import nu mai există
error-job-running = Acest import rulează deja
error-job-not-startable = Acest import este finalizat
error-job-version = Acest import a fost stocat de altă versiune a aplicației (format { $version })

# Remaining structured service errors. Paths, preset/camera names, and
# pre-formatted numbers are values. { $technical-details } is the raw,
# untranslated diagnostic payload of a mixed variant; it is identified as
# technical details and is never claimed as translated.
error-still-shared = Proiectul este încă partajat
error-no-camera-jpeg = Această fotografie nu are JPEG de la cameră
error-destination-on-camera = Folderul destinație este pe o cameră sau un card de memorie
error-camera-not-watchable = Doar folderele pot fi monitorizate, nu și camerele
error-relative-destination = Folderul destinație are nevoie de o cale completă
error-nested-rule = Un folder inteligent nu poate fi bazat pe alt folder inteligent
error-no-repair-source = Nu există altă parte a fotografiei suficient de mare. Folosește o dimensiune mai mică
error-repair-not-found = Repararea nu mai există
error-unknown-denoise-network = Zgomotul acestei fotografii a fost eliminat cu o versiune mai nouă a aplicației
error-cancelled = Anulat
error-no-subject = Niciun subiect nu iese în evidență acolo. Desenează chenarul mai aproape în jurul lui sau folosește pensula
error-no-people = Aceasta nu a fost găsită în fotografie. Persoanele trebuie să fie suficient de mari și vizibile
error-no-faces = Nu s-au găsit fețe în fotografie. Trebuie să fie suficient de mari și vizibile
error-no-sky = Nu s-a găsit cer în această fotografie. Folosește în schimb pensula sau un gradient
error-lens-profile-library-full = Biblioteca de profiluri de obiective a atins limita de fișiere sau de dimensiune decodat
error-no-lines = Nu sunt suficiente linii clare. Desenează unele de-a lungul pereților sau muchiilor
error-nothing-to-group = Niciun strat de grupat
error-reimport-changed = Fișierul sidecar sau starea catalogului s-a schimbat după previzualizarea reimportării: { $path }. Previzualizează din nou
error-file-of-other-photo = Acest fișier aparține altei fotografii din bibliotecă: { $path }
error-different-file = Nu este aceeași fotografie, pentru că conținutul este diferit: { $path }
error-different-kind = Un fișier RAW și alt format nu se pot înlocui reciproc: { $path }
error-preset-missing = Presetul de editare „{ $preset }” nu mai există
error-camera-ambiguous = Sunt conectate mai multe camere de acest model: { $camera }. Conectează doar pe cea potrivită
error-not-a-brush = Componenta de mască { $index } nu este o pensulă
error-mask-index-out-of-bounds = Indexul componentei de mască { $index } în afara limitelor
error-layer-not-found = Strat negăsit: { $layer }
error-not-a-group = Stratul { $layer } nu este un grup
error-merged-not-added = Fotografia îmbinată este salvată, dar nu a putut fi adăugată în bibliotecă: { $technical-details } ({ $path })
error-camera-reported = Camera a raportat o eroare: { $technical-details }
error-job-store = Progresul importului nu a putut fi stocat: { $technical-details }
error-job-damaged = Fișierul acestui import este deteriorat: { $technical-details }
error-network = Rețeaua AI a eșuat: { $technical-details }
# Layer-template file problems. problem-kind selects the branch; problem-index,
# problem-name-debug (Rust {:?} format), problem-version, problem-expected,
# mask-kind, mask-width, and mask-height are raw payloads; technical-details is
# the raw wrapped diagnostic. The wrapper prefix "The template file cannot be
# used: " matches the previous ServiceError Display. The problem() prefix
# "template {index} {name:?}: " is baked into each applicable branch,
# byte-identical to the previous flattened strings.
error-template-file = Fișierul de șablon nu poate fi folosit: { $problem-kind ->
    [no-templates-to-export] nu există șabloane de exportat
    [export-serialization] { $technical-details }
    [import-json-parse] { $technical-details }
    [import-deserialization] { $technical-details }
    [not-json-object] fișierul nu este un obiect JSON
    [no-valid-format] fișierul nu are un format valid
    [wrong-file-kind] este alt tip de fișier
    [no-valid-version] fișierul nu are o versiune validă
    [unsupported-version] versiune neacceptată de fișier șablon de straturi { $problem-version }; se aștepta { $problem-expected }
    [no-template-array] fișierul nu are un tablou de șabloane
    [no-templates] fișierul nu conține șabloane
    [template-not-object] șablonul { $problem-index } nu este un obiect JSON
    [template-unknown-fields] șablonul { $problem-index } are câmpuri necunoscute sau lipsă
    [name-empty-or-whitespace] șablonul { $problem-index } { $problem-name-debug }: numele este gol sau are spații la margini
    [source-size-invalid] șablonul { $problem-index } { $problem-name-debug }: dimensiunea sursei trebuie să fie finită și pozitivă
    [mask-image] șablonul { $problem-index } { $problem-name-debug }: { $mask-kind ->
        [no-image] o mască de subiect nu are imagine
        [not-an-object] imaginea unei măști de subiect nu este un obiect
        [no-valid-width] o mască de subiect nu are o lățime validă
        [no-valid-height] o mască de subiect nu are o înălțime validă
        [invalid-dimensions] dimensiuni nevalide ale măștii de subiect { $mask-width }×{ $mask-height }
        [no-valid-runs] o mască de subiect nu are segmenți valizi
        [incomplete-run] o mască de subiect are un segment incomplet
        [invalid-value] o mască de subiect are o valoare nevalidă
        [invalid-run-length] o mască de subiect are o lungime de segment nevalidă
        [too-large] o mască de subiect este prea mare
        [runs-dont-match-dimensions] segmenții unei măști de subiect nu corespund dimensiunilor ei
        [expanded-masks-too-large] măștile extinse sunt prea mari
        [expanded-masks-exceed-limit] măștile de subiect extinse depășesc 64 MiB
       *[mask-image-raw] { $technical-details }
    }
    [edit-graph-parse] șablonul { $problem-index } { $problem-name-debug }: { $technical-details }
    [settings-outside-layers] șablonul { $problem-index } { $problem-name-debug }: graful de editare conține setări în afara stivei de straturi
    [no-layers] șablonul { $problem-index } { $problem-name-debug }: șablonul nu conține straturi
    [layer-count-mismatch] șablonul { $problem-index } { $problem-name-debug }: numărul de straturi nu corespunde grafului său de editare
    [edit-graph-validation] șablonul { $problem-index } { $problem-name-debug }: { $technical-details }
   *[template-file-raw] { $technical-details }
}
error-look-file = „{ $name }” nu poate fi folosit: { $technical-details }
error-lens-profile-file = „{ $name }” nu poate fi folosit ca profil de obiectiv: { $technical-details }
error-invalid-parameter = Parametru nevalid: { $technical-details }

# UI-displayed ImageError variants. Paths, format/operation names, and
# pre-formatted numbers are values. { $technical-details } is the raw,
# untranslated diagnostic payload of a mixed variant; it is identified as
# technical details and is never claimed as translated. Only variants with a
# verified mapper-routed UI display path are mapped; internal/log-only/MCP-only
# diagnostics keep the raw fallback. error-image-raw is displayed through the
# ServiceError::Merge delegation (MergeError::Image first-phase);
# ServiceError::Image does not display Raw directly today.
error-image-decode = Nu s-a putut decoda imaginea de la { $path }: { $technical-details }
error-image-heif = Nu s-a putut deschide { $path }: { $technical-details }
error-image-codec = Nu s-a putut efectua operația { $operation } pe { $format } la { $path }: { $technical-details }
error-image-unsupported-format = Format de imagine neacceptat: { $format }
error-image-lens-correction = Corecția de obiectiv este în afara intervalului numeric acceptat
error-image-io = Eroare IO: { $technical-details }
error-image-invalid-dimensions = Dimensiuni de imagine nevalide: { $width }x{ $height }
error-image-raw = Nu s-a putut citi fișierul RAW { $path }: { $technical-details }

# UI-displayed MergeError variants. { $name } is the file name only, with the
# same file_name fallback as the previous Display (merge.rs:101-103), so the
# output stays byte-identical. { $technical-details } is the raw, untranslated
# diagnostic payload of a mixed variant. Only variants with a verified
# mapper-routed UI display path are mapped; Cancelled keeps the raw fallback
# because the app guard at merge_window.rs:210-212 discards the error when the
# same progress object is cancelled and shows library-status-merging-stopped
# instead. MergeError::Image delegates to the ImageError messages above.
error-merge-count = Alege de la 2 la { $count } fotografii
error-merge-not-raw = Doar fotografiile RAW pot fi îmbinate. { $name } nu este
error-merge-other-camera = { $name } este de la altă cameră
error-merge-other-size = { $name } are altă dimensiune
error-merge-unknown-exposure = { $name } nu indică cum a fost expus
error-merge-other-scene = { $name } arată altceva decât celelalte fotografii
error-merge-same-exposure = Fotografiile au aceeași expunere
error-merge-other-focal-length = { $name } a fost făcută cu altă distanță focală
error-merge-no-overlap = { $name } nu se suprapune suficient cu celelalte fotografii
error-merge-moved = Fotografiile nu se potrivesc între ele. Camera poate fi fost mutată în alt loc între ele
error-merge-write = Fotografia îmbinată nu a putut fi salvată: { $technical-details }

# UI-displayed CatalogError variants. { $path } and { $name } are raw values;
# { $found } and { $supported } are pre-formatted numbers; { $technical-details }
# is the raw, untranslated diagnostic payload of a mixed variant. Only variants
# with a verified mapper-routed UI display path are mapped; AlreadyExists,
# InUse, Io, and Audit keep the raw fallback. The five custom-metadata variants
# stay owned by the custom-metadata messages. CatalogError::Edits(CoreError)
# messages bake in the "Cannot read or write edits: " wrapper prefix.
error-catalog-database = Eroare de bază de date: { $technical-details }
error-catalog-not-found = Catalog negăsit la calea: { $path }
error-catalog-unsupported-version = Versiunea de schemă a catalogului { $found } este mai nouă decât versiunea acceptată { $supported }
error-catalog-name-exists = Numele { $name } este deja folosit aici
error-catalog-entry-not-found = Folder sau cuvânt cheie negăsit în catalog
error-catalog-inside-itself = Nimic nu poate fi mutat în sine
error-catalog-smart-folder = Un folder inteligent conține fotografiile care corespund regulii sale, nimic altceva
error-catalog-project-nesting = Un proiect trebuie să rămână la nivelul de sus, nu poate fi mutat într-un folder
error-catalog-rule = Nu se poate citi sau scrie regula unui folder inteligent: { $technical-details }
error-catalog-invalid-keyword = Un cuvânt cheie are nevoie de un nume fără /
error-catalog-damaged = Catalogul este deteriorat: { $technical-details }
error-catalog-invalid-comment = Comentariu nevalid: { $technical-details }
error-catalog-edits-serialization = Nu se pot citi sau scrie editările: Eroare de serializare: { $technical-details }
error-catalog-edits-unsupported-edit-version = Nu se pot citi sau scrie editările: Editările folosesc versiunea de format { $found }, dar această aplicație acceptă până la { $supported }
error-catalog-edits-unsupported-capture-time-version = Nu se pot citi sau scrie editările: Detaliile de la momentul capturii folosesc versiunea { $found }, dar această aplicație acceptă { $supported }
error-catalog-edits-invalid-capture-time-details = Nu se pot citi sau scrie editările: Detalii de la momentul capturii nevalide: { $technical-details }
# UI-displayed CoreError variants arriving through ServiceError::Template(CoreError).
# These messages bake in the "The template cannot be used: " wrapper prefix.
# Only Serialization and UnsupportedEditVersion have verified mapper-routed UI
# paths (layer_templates.rs:339, :429, :492); all other inner variants keep the
# raw fallback.
error-template-serialization = Șablonul nu poate fi folosit: Eroare de serializare: { $technical-details }
error-template-unsupported-edit-version = Șablonul nu poate fi folosit: Editările folosesc versiunea de format { $found }, dar aplicația acceptă cel mult versiunea { $supported }

# UI-displayed PeopleError variants. PeopleError has a single variant,
# Model(String): the outer structure maps here and { $technical-details } is
# the raw, untranslated payload string, identified as technical details and
# never claimed as translated. Only variants with a verified mapper-routed UI
# display path are mapped (develop/people_tool.rs:261,
# develop/repair_search.rs:332, develop/area_tools.rs:428,
# develop/layer_templates.rs:460, all via show_task_error); the services-side
# batch template path (develop/layer_template.rs:832-834) is log-only and
# stays raw.
error-people-model = Nu s-a putut căuta fotografia: { $technical-details }

# Enlargement and progress of prints. "Print" is the module that puts photos on
# pages, for a printer or a PDF file. Paths and printer names are values.
print-enlarge = Mărește cu AI
print-enlarge-hint = Fotografiile cu mai puțini pixeli decât imprimarea primesc detalii noi de la o rețea neurală de pe acest computer, până la de patru ori lățimea. Durează secunde pentru fiecare fotografie cu placă grafică și minute fără una. Previzualizarea nu o arată
print-enlarge-count = { $count ->
    [one] Mărește { $count } fotografie
    [few] Măresc { $count } fotografii
   *[other] Măresc { $count } de fotografii
}
print-enlarge-none = Toate fotografiile au suficienți pixeli pentru această imprimare
print-progress-photo = Fotografia { $current } din { $total }
print-progress-photo-part = Fotografia { $current } din { $total }, { $percent }%
print-progress-pages = Se pregătesc paginile
print-cancel = Anulează
print-cancel-hint = Oprește fără să imprime sau să scrie un fișier
# A button in the status bar. It stops preparing the current print.
print-stop = Oprește imprimarea
print-stopping = Se oprește…
status-print-saved = Salvat în { $path }
status-print-sent = Trimis la { $printer }
status-print-stopped = Imprimarea a fost oprită
error-print = Nu s-a putut imprima: { $technical-details }
error-printer-list = Nu s-a putut obține lista imprimantelor: { $technical-details }
# The question when the app is closed while a print is prepared.
closing-print-title = O imprimare este încă în pregătire
closing-print-waiting = Lumenark se închide după imprimare
closing-print-hint = Dacă te oprești acum, nimic nu este imprimat sau salvat.

# Backup, restore, add-on reports, and Backup-owned closing dialogs. Paths,
# filenames, backup/add-on names, timestamps, and diagnostics are raw values.
backup-window-title = Copii de rezervă ale catalogului
backup-content = O copie de rezervă conține biblioteca ta, toate editările, preseturile și setările. De asemenea, look-urile importate, profilurile de cameră și de obiectiv, pluginurile și profilurile de culoare pe care le-ai ales, dar nu și fotografiile în sine.
backup-file-filter-catalogs = Cataloage
# { $interval } is a stable BackupInterval key.
backup-interval-name = { $interval ->
    [always] De fiecare dată
    [daily] O dată pe zi
    [weekly] O dată pe săptămână
   *[never] Niciodată
}
backup-interval-hint = Doar dacă ceva s-a schimbat de la ultima copie de rezervă
# { $kind } is a stable BackupKind key.
backup-kind-name = { $kind ->
    [on-exit] La închidere
    [manual] Manual
    [before-restore] Înainte de restaurare
   *[before-update] Înainte de o actualizare
}
# { $kind } is a stable AddOnKind key.
backup-add-on-kind-name = { $kind ->
    [look] Look
    [camera-profile] Profil de cameră
   *[plugin] Plugin
}
# { $size } is the raw numeric readout, formatted before localization.
backup-size-kilobytes = { $size } KB
backup-size-megabytes = { $size } MB
backup-ask-when-closing = Întreabă la închidere
backup-ask-me = Întreabă-mă
backup-and-keep = și păstrează
backup-keep-hint = Cele mai vechi sunt șterse, cu excepția celor pe care le creezi aici
backup-folder-button = Folder…
backup-folder-hint = Alege unul de pe alt disc, în caz că acesta cedează
backup-default-folder = Implicit
backup-back-up-now = Fă copie de rezervă acum
backup-no-backups = Nicio copie de rezervă în acest folder.
backup-restore-button = Restaurează…
backup-restore-from-file = Restaurează din fișier…
backup-restore-from-file-hint = De exemplu, după mutarea pe alt computer
backup-restore-page-button = Restaurează o copie de rezervă…
backup-progress = Se creează copia de rezervă a catalogului…
backup-restoring-progress = Se restaurează catalogul…
backup-update-progress = Se creează copia de rezervă a bibliotecii înainte de actualizare…
backup-status-backed-up = Copie de rezervă creată în { $path }
backup-status-updated = Biblioteca a fost actualizată pentru această versiune. O copie de rezervă se află în { $path }
backup-close-hub-recovery = Salvează codul de recuperare al Hub-ului înainte să închizi Lumenark
backup-catalog-restore-hint = Restaurează o copie de rezervă pentru a continua. Un catalog deteriorat este păstrat.
# Error messages use stable structured-kind keys. The raw branch is an
# unstructured diagnostic and remains verbatim technical details. Path,
# version, and diagnostic arguments are raw values, never translated prose.
backup-error-update = { $kind ->
    [restore-from-itself] Acest fișier este chiar catalogul. Alege o copie de rezervă
    [backup-missing] Copia de rezervă a dispărut: { $path }
    [damaged-copy] Copia diferă de fișierul original
    [catalog-unsupported-version] Versiunea de schemă a catalogului { $found } este mai nouă decât versiunea acceptată { $supported }
    [catalog-not-found] Catalogul nu a fost găsit la calea: { $path }
    [catalog-in-use] Catalogul este în uz
    [catalog-damaged] Catalogul este deteriorat: { $technical-details }
   *[raw] { $technical-details }
}
backup-error-closing = { $kind ->
    [restore-from-itself] Acest fișier este chiar catalogul. Alege o copie de rezervă
    [backup-missing] Copia de rezervă a dispărut: { $path }
    [damaged-copy] Copia diferă de fișierul original
    [catalog-unsupported-version] Versiunea de schemă a catalogului { $found } este mai nouă decât versiunea acceptată { $supported }
    [catalog-not-found] Catalogul nu a fost găsit la calea: { $path }
    [catalog-in-use] Catalogul este în uz
    [catalog-damaged] Catalogul este deteriorat: { $technical-details }
   *[raw] { $technical-details }
}
backup-error-create = { $kind ->
    [restore-from-itself] Nu s-a putut crea copia de rezervă a catalogului: Acest fișier este chiar catalogul. Alege o copie de rezervă
    [backup-missing] Nu s-a putut crea copia de rezervă a catalogului: Copia de rezervă a dispărut: { $path }
    [damaged-copy] Nu s-a putut crea copia de rezervă a catalogului: Copia diferă de fișierul original
    [catalog-unsupported-version] Nu s-a putut crea copia de rezervă a catalogului: Versiunea de schemă a catalogului { $found } este mai nouă decât versiunea acceptată { $supported }
    [catalog-not-found] Nu s-a putut crea copia de rezervă a catalogului: Catalogul nu a fost găsit la calea: { $path }
    [catalog-in-use] Nu s-a putut crea copia de rezervă a catalogului: Catalogul este în uz
    [catalog-damaged] Nu s-a putut crea copia de rezervă a catalogului: Catalogul este deteriorat: { $technical-details }
   *[raw] Nu s-a putut crea copia de rezervă a catalogului: { $technical-details }
}
backup-error-list = { $kind ->
    [restore-from-itself] Nu s-a putut citi folderul copiilor de rezervă: Acest fișier este chiar catalogul. Alege o copie de rezervă
    [backup-missing] Nu s-a putut citi folderul copiilor de rezervă: Copia de rezervă a dispărut: { $path }
    [damaged-copy] Nu s-a putut citi folderul copiilor de rezervă: Copia diferă de fișierul original
    [catalog-unsupported-version] Nu s-a putut citi folderul copiilor de rezervă: Versiunea de schemă a catalogului { $found } este mai nouă decât versiunea acceptată { $supported }
    [catalog-not-found] Nu s-a putut citi folderul copiilor de rezervă: Catalogul nu a fost găsit la calea: { $path }
    [catalog-in-use] Nu s-a putut citi folderul copiilor de rezervă: Catalogul este în uz
    [catalog-damaged] Nu s-a putut citi folderul copiilor de rezervă: Catalogul este deteriorat: { $technical-details }
   *[raw] Nu s-a putut citi folderul copiilor de rezervă: { $technical-details }
}
backup-error-restore = { $kind ->
    [restore-from-itself] Catalogul nu a fost restaurat: Acest fișier este chiar catalogul. Alege o copie de rezervă
    [backup-missing] Catalogul nu a fost restaurat: Copia de rezervă a dispărut: { $path }
    [damaged-copy] Catalogul nu a fost restaurat: Copia diferă de fișierul original
    [catalog-unsupported-version] Catalogul nu a fost restaurat: Versiunea de schemă a catalogului { $found } este mai nouă decât versiunea acceptată { $supported }
    [catalog-not-found] Catalogul nu a fost restaurat: Catalogul nu a fost găsit la calea: { $path }
    [catalog-in-use] Catalogul nu a fost restaurat: Catalogul este în uz
    [catalog-damaged] Catalogul nu a fost restaurat: Catalogul este deteriorat: { $technical-details }
   *[raw] Catalogul nu a fost restaurat: { $technical-details }
}
backup-catalog-open-status = { $kind ->
    [restore-from-itself] Catalog indisponibil, editările nu vor fi salvate: Acest fișier este chiar catalogul. Alege o copie de rezervă
    [backup-missing] Catalog indisponibil, editările nu vor fi salvate: Copia de rezervă a dispărut: { $path }
    [damaged-copy] Catalog indisponibil, editările nu vor fi salvate: Copia diferă de fișierul original
    [catalog-unsupported-version] Catalog indisponibil, editările nu vor fi salvate: Versiunea de schemă a catalogului { $found } este mai nouă decât versiunea acceptată { $supported }
    [catalog-not-found] Catalog indisponibil, editările nu vor fi salvate: Catalogul nu a fost găsit la calea: { $path }
    [catalog-in-use] Catalog indisponibil, editările nu vor fi salvate: Catalogul este în uz
    [catalog-damaged] Catalog indisponibil, editările nu vor fi salvate: Catalogul este deteriorat: { $technical-details }
   *[raw] Catalog indisponibil, editările nu vor fi salvate: { $technical-details }
}
backup-catalog-open-problem = { $kind ->
    [restore-from-itself] Catalogul nu poate fi deschis: Acest fișier este chiar catalogul. Alege o copie de rezervă
    [backup-missing] Catalogul nu poate fi deschis: Copia de rezervă a dispărut: { $path }
    [damaged-copy] Catalogul nu poate fi deschis: Copia diferă de fișierul original
    [catalog-unsupported-version] Catalogul nu poate fi deschis: Versiunea de schemă a catalogului { $found } este mai nouă decât versiunea acceptată { $supported }
    [catalog-not-found] Catalogul nu poate fi deschis: Catalogul nu a fost găsit la calea: { $path }
    [catalog-in-use] Catalogul nu poate fi deschis: Catalogul este în uz
    [catalog-damaged] Catalogul nu poate fi deschis: Catalogul este deteriorat: { $technical-details }
   *[raw] Catalogul nu poate fi deschis: { $technical-details }
}
closing-backup-question = Faci o copie de rezervă a catalogului înainte de închidere?
closing-backup-accept = Fă copie și închide
closing-backup-without = Închide fără copie de rezervă
closing-backup-failed-title = Nu s-a putut crea copia de rezervă a catalogului
closing-backup-close-anyway = Închide oricum
closing-export-title = Fotografiile sunt încă în curs de export
closing-export-waiting-current = Lumenark se închide după fotografia curentă
closing-export-waiting = Lumenark se închide după export
closing-export-hint = Dacă te oprești acum, poți continua cu restul data viitoare.
closing-work-finish = Termină, apoi închide
closing-work-stop = Oprește și închide
closing-work-cancel-hint = Nu închide
updating-failed-title = Nu s-a putut crea copia de rezervă a bibliotecii
updating-warning = Această versiune de Lumenark trebuie să îți actualizeze biblioteca. Versiunile mai vechi nu o vor mai putea deschide, iar fără copie de rezervă nu poți reveni.
updating-continue = Actualizează fără copie de rezervă
updating-close = Închide Lumenark
# { $name } is a raw chosen filename; { $time } is a raw formatted timestamp.
backup-restore-file-question = Restaurezi { $name }?
backup-restore-list-question = Restaurezi copia de rezervă din { $time }?
backup-restore-question-text = Biblioteca și toate editările revin la starea de atunci. Schimbările de atunci încoace se pierd, dacă nu restaurezi copia de rezervă creată acum. Fișierele foto nu se schimbă. Istoricul importurilor se golește, inclusiv cel al importurilor nefinalizate.
backup-restore-accept = Restaurează
backup-restore-with-settings = Restaurează și setările și preseturile
backup-restore-with-settings-hint = Adaugă și profilurile de culoare (ICC) lipsă. Setările copiilor de rezervă rămân cum sunt
backup-restore-missing-add-ons = Look-urile, profilurile de cameră și pluginurile lipsă sunt adăugate întotdeauna.
# One complete message owns all restore-report punctuation and word order.
# Presence keys are stable: zero/nonzero, missing/other, and none/present.
# { $count } and { $added } are numeric plural operands. { $added } is only an
# aggregate count: these legacy aggregate branches do not claim per-kind counts.
# { $damaged } is a raw path; { $problem } is rendered from its own stable status.
backup-restore-summary = Catalog restaurat, cu { $count ->
    [one] { $count } fotografie
    [few] { $count } fotografii
   *[other] { $count } de fotografii
}{ $damaged-kind ->
    [zero] { "" }
   *[nonzero] . Cea deteriorată este păstrată ca { $damaged }
}{ $settings-kind ->
    [missing] . Copia de rezervă nu conține setări și preseturi
   *[other] { "" }
}{ $problem-kind ->
    [none] { "" }
   *[present] . { $problem }
}{ $added-kind ->
    [zero] { "" }
   *[nonzero] . { $added ->
        [one] Adăugat { $added } look, profil sau plugin
        [few] Adăugate { $added } look-uri, profiluri sau pluginuri
       *[other] Adăugate { $added } de look-uri, profiluri sau pluginuri
    }
}
backup-settings-restore-failed = Nu s-au putut restaura setările și preseturile: { $technical-details }
backup-add-ons-title = Unele fotografii pot arăta diferit
backup-add-ons-missing-label = Fotografiile le folosesc, dar nu se află pe acest computer:
backup-add-ons-missing-help = Importă look-uri și profiluri de cameră în secțiunea „Look-uri” din Editare și instalează pluginuri în setări. Fotografiile își păstrează editările și arată ca înainte.
backup-add-ons-failed-label = Acestea sunt deteriorate în copia de rezervă sau nu au putut fi salvate:
backup-add-ons-other-versions-label = Aceste pluginuri sunt instalate în altă versiune, care a fost păstrată:
backup-add-on-failure-look-list = lista de look-uri
backup-add-on-failure-plugin-disabled-list = lista pluginurilor dezactivate
# Raw names and freshly rendered stable failure descriptions use these complete
# list messages. The recursive `rest` value is never cached.
backup-add-on-list-one = { $name }
backup-add-on-list-two = { $first }, { $second }
backup-add-on-list-many = { $first }, { $rest }

# Shared with the parent Import session; integration keeps one copy of each.
# { $technical-details } is a raw, untranslated diagnostic, identified as
# technical details and never claimed as translated.
technical-details = Detalii tehnice: { $technical-details }

# One foreign develop field issue. { $property } and { $value } are raw,
# untranslated values. { $kind } is a stable app-side key. { $value-kind } is
# "zero" without a value and "nonzero" with one; the punctuation is in
# placeables so no quotation marks render literally.
develop-field-issue = { $property }: { $kind ->
    [invalid-value] valoare invalidă
    [out-of-range] în afara intervalului acceptat
    [duplicate-property] proprietate duplicat
    [unsupported-process-version] versiune de proces neacceptată
    [missing-process-version] versiunea de proces lipsește
    [conflicting-settings] setări în conflict
    [native-graph-present] graful de editare nativ Lumenark are prioritate
    [catalog-conflict] editările din catalog necesită confirmare explicită
   *[unsupported-field] câmp de editare neacceptat
}{ $value-kind ->
    [zero] { "" }
   *[nonzero] { " (" }{ $value }{ ")" }
}

# Shared count messages; integration keeps one copy of each. Photo-only counts
# use status-photo-count above.
status-video-count = { $count ->
    [one] { $count } videoclip
    [few] { $count } videoclipuri
   *[other] { $count } de videoclipuri
}
status-photo-and-video-count = { $photos ->
    [one] { $photos } fotografie
    [few] { $photos } fotografii
   *[other] { $photos } de fotografii
} și { $videos ->
    [one] { $videos } videoclip
    [few] { $videos } videoclipuri
   *[other] { $videos } de videoclipuri
}

# Generic action labels shared by several Library dialogs.
action-save = Salvează
action-add = Adaugă
action-delete = Șterge
action-edit = Editează
action-remove = Elimină
action-replace = Înlocuiește
action-rename = Redenumește
action-change = Schimbă
action-stop = Oprește
action-merge = Îmbină
library-stopping = Se oprește…

# Library module: the view, grid, loupe, and compare. Filenames, paths, and
# raw diagnostics are values, not translated fragments.
library-error-read = Nu s-a putut citi biblioteca: { $technical-details }
library-error-change = Nu s-a putut schimba biblioteca: { $technical-details }
library-status-opening-video = Se deschide { $filename } în playerul video…
library-status-removed-from-folder = { $count ->
    [one] { $count } fotografie eliminată din folder
    [few] { $count } fotografii eliminate din folder
   *[other] { $count } de fotografii eliminate din folder
}
library-status-keyword-removed = S-a eliminat cuvântul cheie de la { $count ->
    [one] { $count } fotografie
    [few] { $count } fotografii
   *[other] { $count } de fotografii
}
library-not-available = Biblioteca nu este disponibilă. Poți deschide în continuare fotografii individuale.
library-open-photo = Deschide fotografie…
library-no-match = Nicio fotografie nu corespunde filtrului.
library-no-photos-here = Nicio fotografie aici. Trage câteva peste un folder pentru a le adăuga.
library-empty = Biblioteca ta este goală
library-import-photos = Importă fotografii…
library-copy-badge = Copie { $variant }
library-new-feedback-badge = 💬 { $count } noi
library-missing = Lipsă
library-open = Deschide
library-export = Exportă…
library-export-hint = Exportă fotografiile selectate
library-edits-menu = Editări
library-edits-menu-hint = Copiază și lipește editări, folosește preseturi sau resetează
library-folders-menu = Foldere
library-change-capture-time = Schimbă ora capturii…
library-change-capture-time-hint = Dacă ceasul camerei era greșit
library-remove-from-library = Elimină din bibliotecă…
library-delete-from-disk = ⚠ Șterge de pe disc…
library-delete-from-disk-hint = Mută originalele, fișierele sidecar XMP și fișierele însoțitoare RAW+JPEG în coșul de gunoi al sistemului. Aceasta nu este o eliminare doar din catalog
library-open-hint-video = Redă acest videoclip în playerul implicit al sistemului
library-open-hint-awaited = Arată previzualizarea acestei fotografii
library-open-hint-edit = Editează această fotografie
library-no-preview = Fără previzualizare
library-missing-codec-heic = { $os ->
    [linux] Fotografiile HEIC necesită libheif cu un decodor pentru HEVC. Pe Fedora, instalează libheif-freeworld din RPM Fusion; pe Ubuntu și Debian, libheif1 și libheif-plugin-libde265. Apoi repornește aplicația
    [windows] Fotografiile HEIC necesită „HEIF Image Extensions” și „HEVC Video Extensions” din Microsoft Store. Apoi repornește aplicația
    [macos] Fotografiile HEIC necesită un decodor HEVC de sistem. Apoi repornește aplicația
   *[other] Fotografiile HEIC nu pot fi deschise pe acest sistem
}
library-missing-codec-avif = { $os ->
    [linux] Fotografiile AVIF necesită libheif cu un decodor AV1. Instalează libheif și pluginul de decodor AV1 (numele pachetelor diferă în funcție de distribuție). Apoi repornește aplicația
    [windows] Fotografiile AVIF necesită libheif cu un decodor AV1 instalat. Apoi repornește aplicația
    [macos] Fotografiile AVIF necesită libheif cu un decodor AV1 instalat. Apoi repornește aplicația
   *[other] Fotografiile AVIF necesită libheif cu un decodor AV1 instalat. Apoi repornește aplicația
}
library-missing-codec-jxl = { $os ->
    [linux] Fotografiile JPEG XL necesită libjxl. Pe Fedora, instalează libjxl; pe Ubuntu și Debian, libjxl0.7 sau libjxl0.11. Apoi repornește aplicația
    [windows] Fotografiile JPEG XL necesită libjxl. Instalează biblioteca JPEG XL pentru sistemul tău de operare, de exemplu cu Homebrew pe macOS. Apoi repornește aplicația
    [macos] Fotografiile JPEG XL necesită libjxl. Instalează biblioteca JPEG XL pentru sistemul tău de operare, de exemplu cu Homebrew pe macOS. Apoi repornește aplicația
   *[other] Fotografiile JPEG XL necesită libjxl. Instalează biblioteca JPEG XL pentru sistemul tău de operare, de exemplu cu Homebrew pe macOS. Apoi repornește aplicația
}
library-missing-codec-webp-decode = { $os ->
    [linux] Fotografiile WebP necesită libwebp. Pe Fedora, instalează libwebp; pe Ubuntu și Debian, libwebp7. Apoi repornește aplicația
    [windows] Fotografiile WebP necesită libwebp. Instalează biblioteca WebP pentru sistemul tău de operare, de exemplu cu Homebrew pe macOS. Apoi repornește aplicația
    [macos] Fotografiile WebP necesită libwebp. Instalează biblioteca WebP pentru sistemul tău de operare, de exemplu cu Homebrew pe macOS. Apoi repornește aplicația
   *[other] Fotografiile WebP necesită libwebp. Instalează biblioteca WebP pentru sistemul tău de operare, de exemplu cu Homebrew pe macOS. Apoi repornește aplicația
}
library-missing-codec-webp-export = { $os ->
    [linux] Exportul WebP necesită libwebp și libwebpmux. Pe Fedora, instalează libwebp; pe Ubuntu și Debian, libwebp7 și libwebpmux3. Apoi repornește aplicația
    [windows] Exportul WebP necesită libwebp și libwebpmux. Instalează ambele biblioteci WebP pentru sistemul tău de operare, de exemplu cu Homebrew pe macOS. Apoi repornește aplicația
    [macos] Exportul WebP necesită libwebp și libwebpmux. Instalează ambele biblioteci WebP pentru sistemul tău de operare, de exemplu cu Homebrew pe macOS. Apoi repornește aplicația
   *[other] Exportul WebP necesită libwebp și libwebpmux. Instalează ambele biblioteci WebP pentru sistemul tău de operare, de exemplu cu Homebrew pe macOS. Apoi repornește aplicația
}
library-not-for-videos = Aceasta funcționează doar cu fotografii. Fă dublu clic pe un videoclip pentru a-l reda
library-back-to-grid = Înapoi la grilă (Esc)
library-no-reference-photo = Nicio fotografie de referință
library-loading = Se încarcă…
library-reference = Referință
library-candidate = Candidat
library-previous-candidate = Candidatul anterior (tasta săgeată stânga)
library-next-candidate = Candidatul următor (tasta săgeată dreapta)
library-right-filename = Dreapta: { $filename }
library-no-photo-selected = Nicio fotografie selectată
library-back-to-grid-button = Înapoi la grilă
library-previous-photo = Fotografia anterioară (tasta săgeată stânga)
library-next-photo = Fotografia următoare (tasta săgeată dreapta)
library-position-of = { $position } din { $total }
library-grid = Grilă
library-error-compare-preview = Nu s-a putut actualiza previzualizarea comparației: { $technical-details }
library-error-preview-update = Nu s-a putut actualiza previzualizarea: { $technical-details }

# Library sidebar: places, folder and keyword trees, and their menus. Node
# names are user content and stay raw. { $shared } is "yes" or "no".
library-watch-folder = Monitorizează un folder…
library-watch-folder-hint = Importă fotografiile noi imediat ce apar într-un folder, de exemplu în timp ce fotografiezi cu o cameră conectată
library-find-similar = Găsește fotografii similare…
library-find-similar-hint = Compară aspectul fotografiilor afișate acum, de exemplu pentru a găsi copii mai mici. Citește fiecare fotografie o dată, ceea ce poate dura mult, dar nimic nu se schimbă până nu decizi
library-all-photos = Toate fotografiile
library-unsorted = În niciun folder
library-projects = Proiecte
library-folders = Foldere
library-keywords = Cuvinte cheie
library-projects-empty = Creează un proiect pentru a grupa un corp de lucrări.
library-folders-empty = Creează un folder, apoi trage fotografii peste el.
library-keywords-empty = Selectează fotografii cărora să le adaugi cuvinte cheie.
library-project-settings-title = Setările proiectului
library-default-develop-preset = Preset de editare implicit
library-default-develop-preset-hint = Aplicat când se deschide o fotografie fără editări în cadrul acestui proiect
library-export-preset = Preset de export
library-export-preset-hint = Aplicat când se exportă fotografiile acestui proiect
library-project-disk-folder = Folder pe disc
library-project-disk-folder-hint = Pentru fișierele acestui proiect, cum ar fi fotografii noi și exporturi. Fișierele existente rămân unde sunt
library-project-disk-folder-none = Niciunul. Alege un folder sau introdu calea lui
library-project-disk-folder-note = Conține doar fișiere. Editările, evaluările și cuvintele cheie rămân în bibliotecă, deci o copie a folderului nu le conține.
library-project-originals-name = Subfolder pentru fotografii noi
library-project-exports-name = Subfolder pentru exporturi
library-project-folder-used = Acest folder aparține proiectului „{ $project }”, se află în interiorul folderului acestuia sau îl conține. Alege altul.
library-project-folder-names = Subfolderele au nevoie de două nume diferite, fără caractere precum / sau :
library-project-folder-missing = Acest folder și cel care îl înconjoară nu există sau unitatea lor nu este conectată.
library-project-folder-relative = Introdu calea completă a folderului.
library-project-folder-on-camera = Acest folder se află pe o cameră sau pe un card de memorie. Alege unul de pe acest computer sau de pe alt disc.
library-project-folder-failed = Nu s-a putut crea folderul: { $technical-details }
library-project-folder-lost = Folderul acestui proiect nu este acolo. Este posibil ca unitatea lui să nu fie conectată. Dacă a fost mutat sau redenumit, alege-i noul loc și salvează: fotografiile cu același conținut sunt găsite din nou acolo.
library-project-all-inside = Toate fotografiile acestui proiect sunt stocate în el
library-project-elsewhere = { $count } din { $total } fotografii sunt stocate în altă parte
library-show-them = Arată-le
library-only-elsewhere = Sunt afișate doar fotografiile din afara folderului de pe disc al proiectului
library-show-all-again = Arată toate
library-status-already-in = Deja în { $name }
library-status-added-to = { $count ->
    [one] { $count } fotografie adăugată la { $name }
    [few] { $count } fotografii adăugate la { $name }
   *[other] { $count } de fotografii adăugate la { $name }
}
library-delete-smart-folder-title = Ștergi folderul inteligent { $name }?
library-delete-smart-folder-text = { $shared ->
    [yes] Toate fotografiile rămân în bibliotecă. Nu se mai sincronizează aici, dar rămâne în Hub și pe alte computere. Poți anula aceasta până închizi Lumenark.
   *[no] Toate fotografiile rămân în bibliotecă. Poți anula aceasta până închizi Lumenark.
}
library-delete-folder-title = Ștergi folderul { $name }?
library-delete-folder-text = { $shared ->
    [yes] Subfolderele lui sunt șterse și ele. Toate fotografiile rămân în bibliotecă. Nu se mai sincronizează aici, dar rămâne în Hub și pe alte computere. Poți anula aceasta până închizi Lumenark.
   *[no] Subfolderele lui sunt șterse și ele. Toate fotografiile rămân în bibliotecă. Poți anula aceasta până închizi Lumenark.
}
library-delete-keyword-title = Ștergi cuvântul cheie { $name }?
library-delete-keyword-text = Este eliminat din toate fotografiile, împreună cu cuvintele cheie din interiorul lui. Fotografiile rămân în bibliotecă. Poți anula aceasta până închizi Lumenark.
library-folders-hint = Folderele există doar în Lumenark. O fotografie poate fi în mai multe, iar fișierul ei nu este mutat niciodată
library-keywords-hint = O fotografie cu un cuvânt cheie este găsită și după cuvintele cheie din jurul lui
library-header-menu-hint = Schimbă ce este selectat mai jos
library-header-menu-disabled-hint = Selectează mai întâi ceva mai jos
library-new-folder-hint = Folder nou
library-new-keyword-hint = Cuvânt cheie nou
library-shared-project-locked = Nu ai voie să schimbi acest proiect partajat
library-shared-project-menu = Proiect partajat…
library-invite-members = Invită și membri…
library-members = Membri…
library-sync-now = Sincronizează acum
library-stop-sharing = Oprește partajarea…
library-leave = Părăsește…
library-share = Partajează…
library-edit-rule = Editează regula
library-project-settings-menu = Setările proiectului…
library-import-into-folder = Importă în folder…
library-new-subfolder = Subfolder nou
library-new-keyword-inside = Cuvânt cheie nou în interior
library-move-to = Mută la
library-top-level = Nivel superior
library-merge-into = Îmbină în
library-merge-into-hint = Înlocuiește acest cuvânt cheie cu altul pe toate fotografiile
library-delete-menu = Șterge…
library-none-choice = — niciunul —

# Library filter bar and smart-folder rule editing. { $color } is a stable
# app-side key (the canonical catalog value), not translated data.
library-search-hint = Căutare
library-at-least = Cel puțin
library-flag-picks = Alese
library-flag-none = Fără steguleț
library-flag-rejects = Respinse
library-flag-pick = Alege
library-flag-reject = Respinge
library-date-from = De la
library-date-to = până la
library-any-time = Oricând
library-last-days = Ultimele { $days } zile
library-any-camera = Orice cameră
library-any-lens = Orice obiectiv
library-selected-cameras = { $count } camere
library-selected-lenses = { $count } obiective
library-clear-filter = Golește filtrul
library-shown-selected = { $shown } din { $total } afișate, { $selected } selectate
library-select-all = Selectează toate
library-select-none = Deselectează tot
library-save-as-smart-folder = Salvează ca folder inteligent
library-save-as-smart-folder-hint = Un folder care conține mereu fotografiile afișate acum și pe cele noi care se potrivesc
library-rule-of = Regula lui { $name }:
library-rule-hint = Alege un folder sau un cuvânt cheie în stânga și un filtru mai sus.
library-save-rule = Salvează regula
library-save-rule-disabled-hint = Un folder inteligent nu poate fi bazat pe alt folder inteligent
library-match-all = Toate
library-match-all-hint = Toate condițiile trebuie îndeplinite (ȘI)
library-match-any = Oricare
library-match-any-hint = Orice condiție poate fi îndeplinită (SAU)
library-photo-size-hint = Dimensiunea fotografiilor
library-second-window-hint = Arată fotografia selectată mare pe alt ecran
library-second-window = A doua fereastră
library-focus-mode-hint = Arată doar fotografia, fără panouri
library-focus-mode = Mod concentrare
library-select-photo-first = Selectează mai întâi o fotografie
library-compare = Compară
library-compare-hint = Compară două fotografii una lângă alta
library-loupe = Lupă
library-loupe-hint = Arată fotografia selectată mare
library-grid-hint = Arată fotografii mici
library-date-hint = An-lună-zi
library-color-label = { $color ->
    [red] Roșu
    [orange] Portocaliu
    [yellow] Galben
    [green] Verde
    [blue] Albastru
    [purple] Violet
   *[magenta] Magenta
}

# Library details panel. Keyword paths and file names are user content.
library-select-photo-hint = Selectează o fotografie pentru a o evalua sau a o adăuga la foldere.
library-double-click-hint = Fă dublu clic pe o fotografie pentru a o edita sau pe un videoclip pentru a-l reda.
library-edits-menu-button = Editări ⏷
library-folders-menu-button = Foldere ⏷
library-shared-no-edit = Nu ai voie să editezi unele dintre aceste fotografii din proiecte partajate.
library-suggest-keywords = Sugerează cuvinte cheie
library-suggest-keywords-hint = Lasă AI să găsească cuvinte cheie pentru fotografiile selectate
library-file-missing = Fișierul lipsește
library-file = Fișier
library-jpeg = JPEG
library-taken = Capturată
library-size = Dimensiune
# An example of a keyword below another one.
library-keyword-example-hint = Locuri/Italia
library-keyword-remove-hint = { $path }{ "\u000A" }Clic pentru a elimina
library-keyword-removable = { $name } ✖
library-keyword-removable-count = { $name } ({ $count }) ✖
library-new-folder-button = + Folder nou
library-remove-from-folder = Elimină din acest folder
library-remove-from-folder-hint = Fotografia rămâne în bibliotecă și în celelalte foldere ale ei

# Library capture-time dialog. Dates, offsets, and zone names are raw values;
# EXIF and XMP are technical tokens.
library-capture-time-title = Schimbă ora capturii la { $count ->
    [one] { $count } fotografie
    [few] { $count } fotografii
   *[other] { $count } de fotografii
}
library-capture-time-originals-stay = Fișierele originale rămân cum sunt.
library-capture-time-local-unchanged = Valorile locale de dată și oră rămân neschimbate.
library-unknown = Necunoscut
library-new-utc-offset = Decalaj UTC nou: { $offset }
library-capture-time-restore-original = Restaurează valoarea originală a fișierului, inclusiv decalajul și zona lui.
library-capture-time-offset-error = Introdu un decalaj precum +02:00 sau -05:30 sau lasă-l gol
library-capture-time-exact-error = Introdu o dată și o oră precum 2025-12-31 18:30:00
library-reset-to-original = Resetează la original
library-move-by-amount = Mută cu o anumită cantitate
library-move-by-amount-hint = De exemplu, după o călătorie cu fus orar greșit
library-later = Mai târziu
library-earlier = Mai devreme
library-days = Zile
library-hours = Ore
library-minutes = Minute
library-seconds = Secunde
library-exact-time-of-photo = Introdu ora exactă a unei fotografii
library-exact-time-hint = De exemplu, a unui ceas din fotografie sau de la altă cameră
library-others-move-same = Celelalte se mută cu aceeași cantitate.
library-year-month-day-hours-minutes = An-lună-zi ore:minute
library-change-utc-offset = Schimbă decalajul UTC
library-change-utc-offset-hint = De exemplu, +02:00 sau -05:30. Zonele numite nu sunt convertite.
library-offset-empty-hint = Lasă gol când decalajul este necunoscut. Oriele locale rămân neschimbate.
library-same-offset-all = Același decalaj este aplicat fiecărei fotografii selectate.
library-previous-photo-hint = Fotografia anterioară
library-next-photo-hint = Fotografia următoare
library-photo = Fotografie
library-now = Acum
library-new = Nou
library-stays-as-it-is = Rămâne cum este
library-and-more = Și încă { $count }
library-no-time-to-change = Fără oră de schimbat: { $count ->
    [one] { $count } fotografie rămâne cum este
    [few] { $count } fotografii rămân cum sunt
   *[other] { $count } de fotografii rămân cum sunt
}
library-status-capture-time-changed = S-a schimbat ora capturii la { $count ->
    [one] { $count } fotografie
    [few] { $count } fotografii
   *[other] { $count } de fotografii
}
library-status-capture-time-offset-changed = S-a schimbat decalajul orei capturii la { $count ->
    [one] { $count } fotografie
    [few] { $count } fotografii
   *[other] { $count } de fotografii
}
library-status-capture-time-reset = S-a resetat ora capturii la { $count ->
    [one] { $count } fotografie
    [few] { $count } fotografii
   *[other] { $count } de fotografii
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
        [estimated] estimat din modificarea fișierului
        [edited] editat
       *[legacy] moștenit
    }
    [offset-provenance] { $time } — { $offset }, { $provenance-kind ->
        [none] { "" }
        [exif] EXIF
        [xmp] XMP
        [estimated] estimat din modificarea fișierului
        [edited] editat
       *[legacy] moștenit
    }
    [zone-provenance] { $time } — { $zone }, { $provenance-kind ->
        [none] { "" }
        [exif] EXIF
        [xmp] XMP
        [estimated] estimat din modificarea fișierului
        [edited] editat
       *[legacy] moștenit
    }
   *[offset-zone-provenance] { $time } — { $offset }, { $zone }, { $provenance-kind ->
        [none] { "" }
        [exif] EXIF
        [xmp] XMP
        [estimated] estimat din modificarea fișierului
        [edited] editat
       *[legacy] moștenit
    }
}

# Library comment thread. Author names and comment bodies are user content.
library-comments = Comentarii
library-comments-multiple = Comentariile se editează câte o fotografie pe rând. Selectează o fotografie pentru a-i citi și scrie comentariile.
library-comments-video = Videoclipurile nu au comentarii în această versiune.
library-no-comments-yet = Niciun comentariu încă.
library-comment-signed-hint = Comentariile noi sunt semnate „{ $author }”. Schimbă numele în setările de colaborare.
library-write-comment = Scrie un comentariu
library-delete-comment-question = Ștergi acest comentariu?
library-status-comment-added = Comentariu adăugat
library-status-comment-saved = Comentariu salvat
library-status-comment-deleted = Comentariu șters

# Library description and custom-field editors. { $field } and { $name } are
# stable keys or raw user content; custom field labels are user content.
library-description-field = { $field ->
    [title] Titlu
    [caption] Legendă
    [creator] Creator
   *[copyright] Drepturi de autor
}
library-description-field-in-text = { $field ->
    [title] titlul
    [caption] legenda
    [creator] creatorul
   *[copyright] drepturile de autor
}
library-gps-location-in-text = locația GPS
library-custom-field = Câmp personalizat
library-custom-field-in-text = câmpul „{ $name }”
library-remove-field-hint = Elimină { $field }
library-status-description-changed = { $field-kind ->
    [fixed] { $field ->
        [title] Titlu schimbat
        [caption] Legendă schimbată
        [creator] Creator schimbat
        [location] GPS schimbat
       *[copyright] Drepturi de autor schimbate
    }
    [custom] Câmpul „{ $name }” schimbat
   *[custom-missing] Câmp personalizat schimbat
}: { $count ->
    [one] { $count } fotografie
    [few] { $count } fotografii
   *[other] { $count } de fotografii
}
library-remove-field-question = Elimini { $field } de la { $count ->
    [one] { $count } fotografie
    [few] { $count } fotografii
   *[other] { $count } de fotografii
}?
library-replace-field-question = Înlocuiești { $field } la { $count ->
    [one] { $count } fotografie
    [few] { $count } fotografii
   *[other] { $count } de fotografii
}?
library-description-question-text = Unele dintre ele au deja una.
library-fill-creator-copyright = Completează creatorul și drepturile de autor
library-fill-creator-copyright-hint = Folosește textele din setări acolo unde lipsesc
library-status-creator-copyright-changed = S-au schimbat creatorul și drepturile de autor la { $count ->
    [one] { $count } fotografie
    [few] { $count } fotografii
   *[other] { $count } de fotografii
}
library-custom-fields-button = Câmpuri personalizate…
library-custom-fields-hint = Adaugă câmpuri pentru alte informații, cum ar fi un client sau un număr de lucrare
library-fill-in-menu = Completează ⏷
library-fill-in-hint = Folosește un șablon pentru câmpurile personalizate care nu au încă o valoare
library-status-template-nothing = { $name }: nu a fost nimic de completat
library-status-template-changed = { $name }: { $count ->
    [one] { $count } fotografie schimbată
    [few] { $count } fotografii schimbate
   *[other] { $count } de fotografii schimbate
}
library-error-gps-location = Aceasta nu este o locație GPS: folosește grade precum 48.505, 2.26
library-different-values = Valori diferite
library-location-hint = Ca 48.505, 2.26
library-error-find-photos-without-metadata = Nu s-au putut găsi fotografii fără metadate: { $technical-details }
library-error-read-photos-metadata = Nu s-au putut citi metadatele fotografiilor: { $technical-details }
library-template-added-hint = Adăugat la fotografiile importate care nu au creator sau drepturi de autor.
library-your-name-hint = Numele tău
library-copyright-hint = © { "{year}" } Numele tău
library-year-hint = { "{year}" } este anul în care a fost făcută o fotografie.
# Library photo merging. { $kind } and { $projection } are stable app-side
# keys; file names are raw values.
library-merge-to-hdr = Îmbină în HDR…
library-merge-to-hdr-hint = Creează o fotografie din fotografii RAW ale aceleiași scenei, cu expuneri diferite. Are detalii în lumini și în umbre și poate fi editată ca o fotografie RAW
library-merge-to-panorama = Îmbină în panoramă…
library-merge-to-panorama-hint = Creează o fotografie largă din fotografii RAW care se suprapun. Poate fi editată ca o fotografie RAW
library-status-merge-wait = Așteaptă până se îmbină celelalte fotografii
library-status-merge-select-two = Selectează cel puțin două fotografii diferite
library-merge-title = Îmbină { $count ->
    [one] { $count } fotografie
    [few] { $count } fotografii
   *[other] { $count } de fotografii
} { $kind ->
    [hdr] în HDR
   *[panorama] într-o panoramă
}
library-merge-saved-as = Se salvează ca fișier DNG lângă fotografii. Originalele rămân neschimbate.
library-merge-problem-raw-only = Doar fotografiile RAW pot fi îmbinate
library-merge-problem-too-many = Selectează cel mult { $max } fotografii
library-merge-problem-cameras = Fotografiile provin de la camere diferite
library-status-merging = Se îmbină fotografiile…
library-status-merging-stopped = Îmbinarea a fost oprită
library-error-merge = Nu s-au putut îmbina fotografiile: { $technical-details }
library-merge-progress = Îmbinare fotografii
library-hdr-description = Noua fotografie arată ca cea cu expunerea din mijloc, dar păstrează detalii în lumini și în umbre. În Editare, scade Expunerea și crește Umbrele ca să le vezi.
library-hdr-align = Aliniază fotografiile
library-hdr-align-hint = Pentru fotografii făcute fără trepied
library-hdr-remove-movement = Elimină mișcarea
library-hdr-remove-movement-hint = Folosește o singură fotografie pentru zonele în care ceva s-a mișcat, de exemplu persoane sau frunze
library-panorama-description = Fotografiile trebuie să se suprapună, ideal pe o treime, și să fie făcute din același loc. Ordinea lor nu contează.
library-projection = Proiecție
library-projection-name = { $projection ->
    [automatic] Automată
    [perspective] Perspectivă
    [cylinder] Cilindrică
   *[sphere] Sferică
}
library-projection-hint = { $projection ->
    [automatic] Alege proiecția în funcție de cât cuprind fotografiile
    [perspective] Toate liniile drepte rămân drepte. Pentru cadre înguste
    [cylinder] Liniile verticale rămân drepte. Pentru cadre largi
   *[sphere] Pentru cadre late și înalte, până la 360°
}
library-panorama-crop = Decupează marginile goale
library-panorama-crop-hint = Marginile unei panorame nu sunt drepte. Fără aceasta, zonele din jurul ei sunt negre
library-status-merged = Îmbinat în { $name }{ $not-aligned-kind ->
    [zero] { "" }
   *[nonzero] { ". " }{ $not-aligned ->
        [one] { $not-aligned } fotografie
        [few] { $not-aligned } fotografii
       *[other] { $not-aligned } de fotografii
    } cu aliniere eșuată
}

# Library missing-file search. Paths and reasons are raw values. { $state } is
# "stopped" or "finished"; the *-kind arguments are "zero" or "nonzero".
library-find-missing-file = Găsește fișierul lipsă…
library-find-missing-file-hint = Alege unde se află fișierul acum. Sunt găsite și celelalte fotografii lipsă care au fost mutate la fel
library-search-folder-button = Caută fișiere lipsă într-un folder…
library-search-folder-hint = Caută toate fișierele lipsă ale bibliotecii într-un folder și în subfolderele lui, după nume și conținut
library-missing-files = Fișiere lipsă: { $count }
library-missing-files-hint = Fișierele lor au fost mutate, redenumite sau șterse, sau discul lor nu este conectat
library-show-only-these = Arată doar acestea
library-status-wait-search-import = Așteaptă până se termină căutarea sau importul curent
library-status-looking-for-missing = Se caută fișierele lipsă…
library-error-check-files = Nu s-au putut verifica fișierele: { $technical-details }
library-error-no-file-found = Nu a fost regăsit niciun fișier: { $technical-details }
library-stop-search = Oprește căutarea
library-progress-of = { $done } din { $total }
library-status-search-result = { $state ->
    [stopped] Căutare oprită
   *[finished] Căutare terminată
}: { $found ->
    [one] { $found } fotografie regăsită
    [few] { $found } fotografii regăsite
   *[other] { $found } de fotografii regăsite
}{ $companions-kind ->
    [zero] { "" }
   *[nonzero] { ", " }JPEG-uri ale fotografiilor RAW: { $companions }
}{ $missing-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $missing } încă lipsă
}{ $failed-kind ->
    [zero] { "" }
   *[nonzero] { ", " }necitite: { $failed }
}{ $details-kind ->
    [zero] { "" }
   *[nonzero] { ": " }{ $technical-details }
}
library-find-file-dialog-title = Găsește { $name }
library-search-folder-dialog-title = Caută fișiere lipsă într-un folder

# Library RAW+JPEG pairs.
library-combine-pairs = Combină RAW și JPEG
library-combine-pairs-hint = Fotografiile RAW și JPEG sau HEIC selectate, cu același nume, devin o singură fotografie, dacă sunt în același folder sau au fost făcute în același timp. Fișierele rămân unde sunt
library-separate-pairs = Separă RAW și JPEG
library-separate-pairs-hint = JPEG-ul devine o fotografie proprie, cu aceleași metadate, dar fără editări
library-error-find-pairs = Nu s-au putut găsi perechile RAW și JPEG: { $technical-details }
library-status-pairs-not-combined-copies = Necombinate, deoarece JPEG-ul are copii virtuale. Elimină-le mai întâi
library-status-pairs-none-selected = Nu sunt selectate fotografii RAW și JPEG cu același nume
library-status-pairs-combined = RAW și JPEG combinate: { $count ->
    [one] { $count } fotografie
    [few] { $count } fotografii
   *[other] { $count } de fotografii
}
library-error-combine-pairs = Nu s-au putut combina RAW și JPEG: { $technical-details }
library-pair-question-title = Combini RAW și JPEG pentru { $count ->
    [one] { $count } fotografie
    [few] { $count } fotografii
   *[other] { $count } de fotografii
}?
library-pair-question-text = Fotografia RAW și cea JPEG au evaluări, etichete, stegulețe sau texte diferite, sau JPEG-ul are editări. Pe care vrei să le păstrezi? Cuvintele cheie și folderele ambelor sunt păstrate.
action-combine = Combină
library-pair-raw-choice = Cele ale fotografiei RAW
library-pair-raw-hint = Editările fotografiei JPEG sunt șterse. Nu se poate anula.
library-pair-jpeg-choice = Cele ale fotografiei JPEG
library-pair-jpeg-hint = Dacă are editări, acestea le înlocuiesc pe cele ale fotografiei RAW, care rămân în istoric. Pot arăta diferit pe o fotografie RAW.
library-error-separate-pairs = Nu s-au putut separa RAW și JPEG: { $technical-details }
library-status-pairs-separated = RAW și JPEG separate: { $count ->
    [one] { $count } fotografie
    [few] { $count } fotografii
   *[other] { $count } de fotografii
}{ $failed-kind ->
    [zero] { "" }
   *[nonzero] { ", " }eșuate: { $failed }
}{ $details-kind ->
    [zero] { "" }
   *[nonzero] { ": " }{ $technical-details }
}

# Library similar-photo search and review. { $state } is "stopped", "no-new",
# "none", or "found"; { $choice } is "skip", "replace", or "keep-both"; the
# *-kind and sep-* arguments are stable app-side keys.
library-status-looking-for-similar = Se caută fotografii similare…
library-error-find-similar = Nu s-au putut găsi fotografii similare: { $technical-details }
library-similar-photos-button = Fotografii similare: { $count ->
    [one] { $count } grup
    [few] { $count } grupuri
   *[other] { $count } de grupuri
}…
library-show-kept-button = Arată { $count ->
    [one] { $count } fotografie păstrată anterior
    [few] { $count } fotografii păstrate anterior
   *[other] { $count } de fotografii păstrate anterior
}…
library-show-kept-hint = Decide din nou despre fotografiile similare pe care ai vrut să le păstrezi
library-similar-stop-hint = Fotografiile deja comparate nu sunt citite din nou data viitoare
library-similar-progress-hint = Se caută fotografii similare
library-status-similar-found = { $state ->
    [stopped] Căutarea de fotografii similare s-a oprit. Următoarea continuă de acolo
    [no-new] Nicio fotografie similară nouă dintre { $count ->
        [one] { $count } fotografie
        [few] { $count } fotografii
       *[other] { $count } de fotografii
    }
    [none] Nicio fotografie similară dintre { $count ->
        [one] { $count } fotografie
        [few] { $count } fotografii
       *[other] { $count } de fotografii
    }
   *[found] { $groups ->
        [one] { $groups } grup
        [few] { $groups } grupuri
       *[other] { $groups } de grupuri
    } de fotografii similare dintre { $count ->
        [one] { $count } fotografie
        [few] { $count } fotografii
       *[other] { $count } de fotografii
    }
}{ $kept-kind ->
    [zero] { "" }
   *[nonzero] { ", " }păstrate anterior: { $kept }
}{ $left-out-kind ->
    [zero] { "" }
   *[nonzero] { ", " }necomparate: { $left-out }
}
library-similar-choice-name = { $choice ->
    [skip] Elimină
    [replace] Înlocuiește
   *[keep-both] Păstrează ambele
}
library-similar-choice-description = { $choice ->
    [skip] Păstrează doar fotografia din stânga
    [replace] Fișierul fotografiei din dreapta, editările celei din stânga
   *[keep-both] Ambele rămân și nu sunt găsite din nou împreună
}
library-similar-choice-key-hint = { $choice ->
    [skip] Fotografia din dreapta este eliminată din bibliotecă atunci când aplici.
    [replace] Fotografia din stânga păstrează totul, mai puțin fișierul. Intrarea din dreapta este eliminată împreună cu editările ei. Fișierul anterior rămâne pe disc.
   *[keep-both] Până când una dintre ele primește un alt fișier.
} și tasta { $number }
library-similar-choice-disabled-hint = Un fișier RAW și un alt format nu se pot înlocui reciproc, la fel nici fotografiile formate dintr-un fișier RAW și unul JPEG
library-similar-kept-before = Păstrate anterior
library-similar-undecided = Nedecise
library-similar-stays = Rămâne
library-similar-similar = Similară
library-similar-better-hint = Rămâne în locul fotografiei din stânga, iar despre aceea decizi mai târziu
library-similar-remove-rest = Elimină restul
library-similar-remove-rest-hint = Elimină toate fotografiile din acest grup despre care nu ai decis. Nimic nu se întâmplă înainte să aplici alegerile
library-similar-measuring = Se compară ascuțirea…
library-similar-undecided-count = Nedecise: { $count }
library-similar-apply = Aplică alegerile
library-similar-apply-confirm = Aplică alegerile…
library-similar-apply-disabled-hint = Nu există alegeri încă. Fotografiile nedecise rămân
library-similar-decisions-summary = Eliminate: { $removed } · Înlocuite: { $replaced } · Păstrate: { $kept }
library-status-similar-applied = Fotografii similare — { $replaced-kind ->
    [zero] { "" }
   *[nonzero] înlocuite: { $replaced }
}{ $removed-kind ->
    [zero] { "" }
   *[nonzero] { $sep-removed ->
        [yes] { ", " }
       *[no] { "" }
    }eliminate: { $removed }
}{ $kept-kind ->
    [zero] { "" }
   *[nonzero] { $sep-kept ->
        [yes] { ", " }
       *[no] { "" }
    }păstrate: { $kept }
}
library-similar-question-text = { $replaced-kind ->
    [zero] { "" }
   *[nonzero] { $replaced ->
        [one] { $replaced } fotografie va folosi alt fișier și își păstrează editările.
        [few] { $replaced } fotografii vor folosi alt fișier și își păstrează editările.
       *[other] { $replaced } de fotografii vor folosi alt fișier și își păstrează editările.
    }
}{ $removed-kind ->
    [zero] { "" }
   *[nonzero] { $sep-removed ->
        [yes] { " " }
       *[no] { "" }
    }{ $removed ->
        [one] { $removed } fotografie va fi eliminată, cu copii virtuale, editări, evaluări și cuvinte cheie.
        [few] { $removed } fotografii vor fi eliminate, cu copii virtuale, editări, evaluări și cuvinte cheie.
       *[other] { $removed } de fotografii vor fi eliminate, cu copii virtuale, editări, evaluări și cuvinte cheie.
    }
}{ $kept-kind ->
    [zero] { "" }
   *[nonzero] { $sep-kept ->
        [yes] { " " }
       *[no] { "" }
    }{ $kept ->
        [one] { $kept } fotografie va fi păstrată și nu va fi găsită din nou ca similară.
        [few] { $kept } fotografii vor fi păstrate și nu vor fi găsite din nou ca similare.
       *[other] { $kept } de fotografii vor fi păstrate și nu vor fi găsite din nou ca similare.
    }
}
library-similar-close-question = Închizi fără să aplici { $count ->
    [one] { $count } alegere
    [few] { $count } alegeri
   *[other] { $count } de alegeri
}?
library-similar-close-text = Toate fotografiile rămân neschimbate.
action-close = Închide
library-similar-apply-question = Aplici { $count ->
    [one] { $count } alegere
    [few] { $count } alegeri
   *[other] { $count } de alegeri
}?
action-apply = Aplică
library-similar-undo-hint = Poți anula asta până închizi Lumenark.
library-similar-undo-hover-hint = Poți anula asta până închizi Lumenark
library-similar-show-kept-button = Arată fotografiile păstrate anterior: { $count }…
library-similar-show-kept-hint = Caută din nou, cu fotografiile similare pe care ai vrut să le păstrezi
library-similar-keep-files = Păstrează fișierele eliminate pe disc
library-similar-trash-files = Mută fișierele eliminate la coșul de gunoi
library-similar-trash-warning = ⚠ Originalele, fișierele sidecar XMP și fișierele JPEG ale fotografiilor RAW ies din folderele lor. Nu poți anula asta, iar modificările anterioare ale bibliotecii nu vor mai putea fi anulate nici ele
library-status-similar-wait-loaded = Așteaptă până se încarcă ambele fotografii, apoi încearcă din nou
library-error-similar-save-edits = Nimic nu s-a schimbat, deoarece salvarea editărilor a eșuat: { $technical-details }
library-similar-all-photos = Toate fotografiile
library-similar-all-photos-hint = Înapoi la toate fotografiile (Esc)
library-similar-group-of = Grup { $group } din { $groups }, { $count ->
    [one] { $count } fotografie
    [few] { $count } fotografii
   *[other] { $count } de fotografii
}
library-similar-identical = Fișierele sunt identice
library-similar-look-alike = Arată la fel. Poate fi o copie sau o altă fotografie a aceluiași subiect
library-similar-not-compared = Necomparate: { $count ->
    [one] { $count } fotografie
    [few] { $count } fotografii
   *[other] { $count } de fotografii
}
library-similar-missing-files = Fișiere lipsă: { $count }
library-similar-not-read = Necitite
library-similar-apply-first = Aplică mai întâi alegerile
library-similar-video = Video

# Library undo and redo. { $step } is the stable LibraryStepKind key; { $verb } and
# { $travel } are the stable keys "undo" or "redo".
library-undo = Anulare
library-redo = Reface
library-undo-hint = { $travel ->
    [undo] Anulare
   *[redo] Reface
}: { $step ->
    [add-to-folder] Adăugare în folder
    [remove-from-folder] Eliminare din folder
    [create-folder] Creare folder
    [create-smart-folder] Creare folder inteligent
    [create-project] Creare proiect
    [project-settings] Setări proiect
    [change-smart-folder] Modificare folder inteligent
    [move-folder] Mutare folder
    [rename-folder] Redenumire folder
    [delete-folder] Ștergere folder
    [add-keyword] Adăugare cuvânt cheie
    [create-keyword] Creare cuvânt cheie
    [remove-keyword] Eliminare cuvânt cheie
    [rename-keyword] Redenumire cuvânt cheie
    [move-keyword] Mutare cuvânt cheie
    [merge-keywords] Îmbinare cuvinte cheie
    [delete-keyword] Ștergere cuvânt cheie
    [custom-field] Câmp personalizat
    [metadata-template] Șablon metadate
    [remove-from-library] Eliminare din bibliotecă
    [resolve-similar] Decizie privind fotografiile similare
    [rating] Evaluare
    [label] Etichetă
    [flag] Steguleț
    [title] Titlu
    [caption] Legendă
    [creator] Autor
    [copyright] Drepturi de autor
    [location] Locație
    [creator-and-copyright] Autor și drepturi de autor
    [capture-time] Data și ora capturii
    [capture-time-offset] Decalajul datei și orei capturii
    [import] Import
   *[reset-capture-time] Resetare dată și oră captură
}
library-nothing-to-undo = { $travel ->
    [undo] Nimic de anulat
   *[redo] Nimic de refăcut
}
library-status-nothing-to-travel = { $travel ->
    [undo] Nimic de anulat în bibliotecă
   *[redo] Nimic de refăcut în bibliotecă
}
library-status-travel = { $verb ->
    [undo] Anulat
   *[redo] Refăcut
}: { $step ->
    [add-to-folder] Adăugare în folder
    [remove-from-folder] Eliminare din folder
    [create-folder] Creare folder
    [create-smart-folder] Creare folder inteligent
    [create-project] Creare proiect
    [project-settings] Setări proiect
    [change-smart-folder] Modificare folder inteligent
    [move-folder] Mutare folder
    [rename-folder] Redenumire folder
    [delete-folder] Ștergere folder
    [add-keyword] Adăugare cuvânt cheie
    [create-keyword] Creare cuvânt cheie
    [remove-keyword] Eliminare cuvânt cheie
    [rename-keyword] Redenumire cuvânt cheie
    [move-keyword] Mutare cuvânt cheie
    [merge-keywords] Îmbinare cuvinte cheie
    [delete-keyword] Ștergere cuvânt cheie
    [custom-field] Câmp personalizat
    [metadata-template] Șablon metadate
    [remove-from-library] Eliminare din bibliotecă
    [resolve-similar] Decizie privind fotografiile similare
    [rating] Evaluare
    [label] Etichetă
    [flag] Steguleț
    [title] Titlu
    [caption] Legendă
    [creator] Autor
    [copyright] Drepturi de autor
    [location] Locație
    [creator-and-copyright] Autor și drepturi de autor
    [capture-time] Data și ora capturii
    [capture-time-offset] Decalajul datei și orei capturii
    [import] Import
   *[reset-capture-time] Resetare dată și oră captură
}{ $count-kind ->
    [nodes] { "" }
    [nothing] { ", " }nu a mai rămas nimic de schimbat
   *[count] { ", " }{ $count ->
        [one] { $count } fotografie
        [few] { $count } fotografii
       *[other] { $count } de fotografii
    }
}

# Library removal and trash. Paths and reasons are raw values. { $note-kind } is
# "zero", "told", or "told-and-deleted".
library-undo-import-question = Anulezi importul: { $count ->
    [one] { $count } fotografie
    [few] { $count } fotografii
   *[other] { $count } de fotografii
}?
library-undo-import-text = Sunt eliminate din bibliotecă, împreună cu tot ce ai schimbat de la import. Fișierele lor rămân pe disc, iar fotografiile pe care biblioteca le avea înainte rămân neschimbate. Reface aduce totul înapoi, până când schimbi altceva în bibliotecă sau închizi Lumenark.{ $note-kind ->
    [zero] { "" }
    [told] { " " }Alți utilizatori dintr-un proiect partajat sunt anunțați, iar fișierele lor rămân și ele.
   *[told-and-deleted] { " " }Alți utilizatori din proiectul partajat sunt anunțați, iar fișierele pe care le-au primit ajung la coșul lor de gunoi.
}
library-undo-import-confirm = Anulează importul
library-undo-import-decline = Păstrează fotografiile
library-remove-question = Elimini { $count ->
    [one] { $count } fotografie
    [few] { $count } fotografii
   *[other] { $count } de fotografii
} din bibliotecă?
library-remove-text = Editările, evaluările și cuvintele cheie sunt șterse. Poți anula asta până închizi Lumenark. Fișierele rămân pe disc. Ca să ascunzi fotografiile doar aici, elimină-le mai bine din folder.{ $note-kind ->
    [zero] { "" }
    [told] { " " }Alți utilizatori dintr-un proiect partajat sunt anunțați, iar fișierele lor rămân și ele.
   *[told-and-deleted] { " " }Alți utilizatori din proiectul partajat sunt anunțați, iar fișierele pe care le-au primit ajung la coșul lor de gunoi.
}
library-remove-confirm = Elimină din bibliotecă
library-status-removed-from-library = { $count ->
    [one] { $count } fotografie eliminată
    [few] { $count } fotografii eliminate
   *[other] { $count } de fotografii eliminate
} din bibliotecă
library-error-save-edits = Nu s-au putut salva editările: { $technical-details }
library-trash-question = Muți { $count ->
    [one] { $count } fotografie
    [few] { $count } fotografii
   *[other] { $count } de fotografii
} la coșul de gunoi?
library-trash-text = Fotografiile originale, fișierele sidecar XMP existente (ambele convenții de denumire) și fișierele asociate RAW+JPEG, împreună cu fișierele lor sidecar, vor fi mutate în coșul de gunoi al sistemului de operare, nu șterse definitiv. După ce toate fișierele unei fotografii sunt mutate cu succes, intrările ei din catalog, editările, evaluările și cuvintele cheie sunt eliminate. Originalele partajate cu copii virtuale neselectate sunt omise. Dacă importuri, foldere monitorizate, exporturi, scrierea de fișiere sidecar sau încărcări de fotografii sunt active, Lumenark îți cere să aștepți și să reîncerci. Lumenark nu poate anula această acțiune și golește istoricul de anulare și refacere al bibliotecii. Dacă un fișier eșuează, fișierele anterioare pot fi deja în coș; raportul le listează. Recuperează prin sistemul de operare și reimportă{ $note-kind ->
    [zero] { "" }
    [told] { " " }Alți utilizatori dintr-un proiect partajat sunt anunțați, iar fișierele lor rămân și ele.
   *[told-and-deleted] { " " }Alți utilizatori din proiectul partajat sunt anunțați, iar fișierele pe care le-au primit ajung la coșul lor de gunoi.
}
action-move-to-trash = Mută la coșul de gunoi
library-trash-warning = ⚠ Fișierele ies din folderele curente. Aceasta este separat de eliminarea doar din catalog
library-error-trash-save-edits = Fișierele nu au fost mutate, deoarece salvarea editărilor a eșuat: { $technical-details }
library-error-files-not-moved-busy = Fișierele nu au fost mutate: așteaptă să se termine importurile, folderele monitorizate, exporturile, scrierea fișierelor sidecar și încărcarea fotografiilor, apoi încearcă din nou
library-status-trash = { $removed-kind ->
    [zero] Nicio fotografie eliminată din bibliotecă
   *[nonzero] { $removed ->
        [one] { $removed } fotografie mutată
        [few] { $removed } fotografii mutate
       *[other] { $removed } de fotografii mutate
    } la coșul de gunoi
}{ $failed-kind ->
    [zero] { " (" }fișiere: { $files }{ ")" }
   *[nonzero] { "; " }{ $failed ->
        [one] { $failed } fotografie eșuată
        [few] { $failed } fotografii eșuate
       *[other] { $failed } de fotografii eșuate
    }
}{ $details-kind ->
    [zero] { "" }
   *[nonzero] { ": " }{ $problem-kind ->
        [refresh-failed] Fișierele au fost mutate, dar reîmprospătarea bibliotecii a eșuat: { $technical-details }
        [recheck-photo-failed] Nu s-a putut reverifica fotografia înainte de procesare: { $technical-details }
        [changed-before-processing] Catalogul sau fișierele s-au schimbat înainte de procesare. Intrările au fost păstrate; reîncearcă acțiunea de mutare la coș
        [catalog-changed-during-move] Catalogul s-a schimbat în timp ce fișierele erau mutate. Intrările au fost păstrate; nu au mai fost mutate alte fișiere
        [recheck-catalog-failed] Nu s-a putut reverifica catalogul în timp ce fișierele erau mutate: { $technical-details }. Intrările au fost păstrate; nu au mai fost mutate alte fișiere
        [move-failed] Nu s-a putut muta { $problem-path } la coșul de gunoi: { $technical-details }
        [catalog-changed-retry] Catalogul s-a schimbat în timp ce fișierele erau mutate. Intrările au fost păstrate; reîncearcă acțiunea de mutare la coș
        [catalog-remove-failed] Fișierele au fost mutate la coșul de gunoi, dar eliminarea intrărilor din catalog a eșuat: { $technical-details }
        [same-file-as-companion] Originalul și fișierul asociat sunt același fișier
        [compare-companion-failed] Nu s-au putut compara originalul și fișierul asociat: { $technical-details }
        [inspect-sidecars-failed] Nu s-au putut inspecta fișierele sidecar pentru { $problem-path }: { $technical-details }
        [sidecar-cataloged-as-photo] Fișierul sidecar { $problem-path } este catalogat și ca fotografia { $problem-other }
        [check-sidecar-cataloged-failed] Nu s-a putut verifica dacă fișierul sidecar { $problem-path } este catalogat: { $technical-details }
        [check-sidecar-ownership-failed] Nu s-a putut verifica apartenența fișierului sidecar pentru { $problem-path }: { $technical-details }
        [sidecar-shared] Fișierul sidecar { $problem-path } este folosit și de { $problem-other }; selectează fiecare fotografie care îl folosește
        [file-shared] { $problem-path } este folosit și de { $problem-other } (ID catalog { $problem-catalog-id }). Selectează fiecare copie virtuală și referință înainte de a-l muta la coșul de gunoi
        [not-regular-file] { $problem-path } nu este un fișier obișnuit
        [file-missing] { $problem-path } lipsește
        [file-inaccessible] { $problem-path } nu poate fi accesat: { $technical-details }
        [check-shared-failed] Nu s-a putut verifica dacă { $problem-path } este partajat: { $technical-details }
        [duplicate-path-in-plan] { $problem-path } are mai multe căi în planul de ștergere; niciun fișier nu a fost mutat pentru unitățile afectate
        [same-file-check-failed] Nu s-a putut verifica dacă { $problem-path } și { $problem-other } sunt același fișier: { $technical-details }; niciun fișier nu a fost mutat pentru unitățile afectate
       *[raw] { $technical-details }
    }
}
library-trash-report-title = ⚠ Acțiunea de mutare la coș necesită atenție
library-trash-report-text = Fotografiile eșuate rămân în bibliotecă. Fișierele deja mutate sunt în coșul de gunoi al sistemului de operare și nu pot fi restaurate de Lumenark
library-trash-failure = { $path }{ "\u000A" }Detalii tehnice: { $problem-kind ->
    [refresh-failed] Fișierele au fost mutate, dar reîmprospătarea bibliotecii a eșuat: { $technical-details }
    [recheck-photo-failed] Nu s-a putut reverifica fotografia înainte de procesare: { $technical-details }
    [changed-before-processing] Catalogul sau fișierele s-au schimbat înainte de procesare. Intrările au fost păstrate; reîncearcă acțiunea de mutare la coș
    [catalog-changed-during-move] Catalogul s-a schimbat în timp ce fișierele erau mutate. Intrările au fost păstrate; nu au mai fost mutate alte fișiere
    [recheck-catalog-failed] Nu s-a putut reverifica catalogul în timp ce fișierele erau mutate: { $technical-details }. Intrările au fost păstrate; nu au mai fost mutate alte fișiere
    [move-failed] Nu s-a putut muta { $problem-path } la coșul de gunoi: { $technical-details }
    [catalog-changed-retry] Catalogul s-a schimbat în timp ce fișierele erau mutate. Intrările au fost păstrate; reîncearcă acțiunea de mutare la coș
    [catalog-remove-failed] Fișierele au fost mutate la coșul de gunoi, dar eliminarea intrărilor din catalog a eșuat: { $technical-details }
    [same-file-as-companion] Originalul și fișierul asociat sunt același fișier
    [compare-companion-failed] Nu s-au putut compara originalul și fișierul asociat: { $technical-details }
    [inspect-sidecars-failed] Nu s-au putut inspecta fișierele sidecar pentru { $problem-path }: { $technical-details }
    [sidecar-cataloged-as-photo] Fișierul sidecar { $problem-path } este catalogat și ca fotografia { $problem-other }
    [check-sidecar-cataloged-failed] Nu s-a putut verifica dacă fișierul sidecar { $problem-path } este catalogat: { $technical-details }
    [check-sidecar-ownership-failed] Nu s-a putut verifica apartenența fișierului sidecar pentru { $problem-path }: { $technical-details }
    [sidecar-shared] Fișierul sidecar { $problem-path } este folosit și de { $problem-other }; selectează fiecare fotografie care îl folosește
    [file-shared] { $problem-path } este folosit și de { $problem-other } (ID catalog { $problem-catalog-id }). Selectează fiecare copie virtuală și referință înainte de a-l muta la coșul de gunoi
    [not-regular-file] { $problem-path } nu este un fișier obișnuit
    [file-missing] { $problem-path } lipsește
    [file-inaccessible] { $problem-path } nu poate fi accesat: { $technical-details }
    [check-shared-failed] Nu s-a putut verifica dacă { $problem-path } este partajat: { $technical-details }
    [duplicate-path-in-plan] { $problem-path } are mai multe căi în planul de ștergere; niciun fișier nu a fost mutat pentru unitățile afectate
    [same-file-check-failed] Nu s-a putut verifica dacă { $problem-path } și { $problem-other } sunt același fișier: { $technical-details }; niciun fișier nu a fost mutat pentru unitățile afectate
   *[raw] { $technical-details }
}{ $moved-kind ->
    [zero] { "" }
   *[nonzero] { "\u000A" }Deja mutate la coș:{ $moved }
}
library-trash-see-report = Vezi raportul
# problem-kind is a stable TrashProblem key; problem-path, problem-other, and
# problem-catalog-id are raw payloads; technical-details is the raw OS or
# service diagnostic. The "Technical details: " prefix matches the previous
# TechnicalDetails wrapper used at the refresh-error display site.
trash-problem-text = Detalii tehnice: { $problem-kind ->
    [refresh-failed] Fișierele au fost mutate, dar reîmprospătarea bibliotecii a eșuat: { $technical-details }
    [recheck-photo-failed] Nu s-a putut reverifica fotografia înainte de procesare: { $technical-details }
    [changed-before-processing] Catalogul sau fișierele s-au schimbat înainte de procesare. Intrările au fost păstrate; reîncearcă acțiunea de mutare la coș
    [catalog-changed-during-move] Catalogul s-a schimbat în timp ce fișierele erau mutate. Intrările au fost păstrate; nu au mai fost mutate alte fișiere
    [recheck-catalog-failed] Nu s-a putut reverifica catalogul în timp ce fișierele erau mutate: { $technical-details }. Intrările au fost păstrate; nu au mai fost mutate alte fișiere
    [move-failed] Nu s-a putut muta { $problem-path } la coșul de gunoi: { $technical-details }
    [catalog-changed-retry] Catalogul s-a schimbat în timp ce fișierele erau mutate. Intrările au fost păstrate; reîncearcă acțiunea de mutare la coș
    [catalog-remove-failed] Fișierele au fost mutate la coșul de gunoi, dar eliminarea intrărilor din catalog a eșuat: { $technical-details }
    [same-file-as-companion] Originalul și fișierul asociat sunt același fișier
    [compare-companion-failed] Nu s-au putut compara originalul și fișierul asociat: { $technical-details }
    [inspect-sidecars-failed] Nu s-au putut inspecta fișierele sidecar pentru { $problem-path }: { $technical-details }
    [sidecar-cataloged-as-photo] Fișierul sidecar { $problem-path } este catalogat și ca fotografia { $problem-other }
    [check-sidecar-cataloged-failed] Nu s-a putut verifica dacă fișierul sidecar { $problem-path } este catalogat: { $technical-details }
    [check-sidecar-ownership-failed] Nu s-a putut verifica apartenența fișierului sidecar pentru { $problem-path }: { $technical-details }
    [sidecar-shared] Fișierul sidecar { $problem-path } este folosit și de { $problem-other }; selectează fiecare fotografie care îl folosește
    [file-shared] { $problem-path } este folosit și de { $problem-other } (ID catalog { $problem-catalog-id }). Selectează fiecare copie virtuală și referință înainte de a-l muta la coșul de gunoi
    [not-regular-file] { $problem-path } nu este un fișier obișnuit
    [file-missing] { $problem-path } lipsește
    [file-inaccessible] { $problem-path } nu poate fi accesat: { $technical-details }
    [check-shared-failed] Nu s-a putut verifica dacă { $problem-path } este partajat: { $technical-details }
    [duplicate-path-in-plan] { $problem-path } are mai multe căi în planul de ștergere; niciun fișier nu a fost mutat pentru unitățile afectate
    [same-file-check-failed] Nu s-a putut verifica dacă { $problem-path } și { $problem-other } sunt același fișier: { $technical-details }; niciun fișier nu a fost mutat pentru unitățile afectate
   *[raw] { $technical-details }
}

# Library sidecar writing and re-import. Paths, property names, values, and
# reasons are raw. The *-kind arguments are "zero" or "nonzero".
library-save-sidecars = Salvează editările și metadatele în fișierul sidecar
library-save-sidecars-hint = Creează sau actualizează un fișier XMP lângă fiecare fotografie. Alte aplicații pot citi din el evaluări, cuvinte cheie, titluri și altele. Editările sunt incluse, dar doar Lumenark le înțelege
library-reimport-sidecars = Reimportă metadatele din fișierul sidecar…
library-error-find-sidecar-changes = Nu s-au putut găsi modificări pentru fișierele sidecar: { $technical-details }
library-error-write-sidecars = Nu s-au putut scrie fișierele sidecar: { $technical-details }
library-status-sidecars-not-written = { $count ->
    [one] { $count } fișier sidecar nescris, vezi setările
    [few] { $count } fișiere sidecar nescrise, vezi setările
   *[other] { $count } de fișiere sidecar nescrise, vezi setările
}{ $details-kind ->
    [zero] { "" }
   *[nonzero] { ": " }{ $technical-details }
}
library-status-sidecars-unread = { $count ->
    [one] { $count } fișier sidecar cu alte metadate nu a fost suprascris, vezi setările
    [few] { $count } fișiere sidecar cu alte metadate nu au fost suprascrise, vezi setările
   *[other] { $count } de fișiere sidecar cu alte metadate nu au fost suprascrise, vezi setările
}
library-error-sidecars-save-edits = Fișierele sidecar nu au fost salvate, deoarece salvarea editărilor a eșuat: { $technical-details }
library-status-saving-sidecars = Se salvează fișierele sidecar…
library-error-save-sidecars = Nu s-au putut salva fișierele sidecar: { $technical-details }
library-status-sidecars-saved = Fișiere sidecar salvate: { $saved }{ $empty-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $empty } fără nimic de salvat
}{ $copies-kind ->
    [zero] { "" }
   *[nonzero] { ", " }nesalvate, copii virtuale fără sidecar: { $copies }
}{ $unread-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $unread } cu alte metadate nesuprascrise
}{ $failed-kind ->
    [zero] { "" }
   *[nonzero] { ", " }eșuate: { $failed }
}{ $details-kind ->
    [zero] { "" }
   *[nonzero] { ": " }{ $technical-details }
}
library-overwrite-question = Suprascrii fișierele sidecar pentru { $count ->
    [one] { $count } fotografie
    [few] { $count } fotografii
   *[other] { $count } de fotografii
}?
library-overwrite-text = Aceste fișiere conțin evaluări, cuvinte cheie, titluri sau editări care nu sunt în bibliotecă. Acele valori standard se pot pierde dacă suprascrii fișierele. Ca să le păstrezi, anulează și reimportă mai întâi metadatele. Editările altor aplicații rămân în fișiere. Comentariile necunoscute sau mai noi încă blochează suprascrierea; reimportă-le explicit, ca firele de discuție să poată fi îmbinate.
action-overwrite = Suprascrie
library-error-overwrite-sidecars = Nu s-au putut suprascrie fișierele sidecar: { $technical-details }
library-overwrite-sidecars-question = Suprascrii fișierele sidecar?
library-overwrite-sidecars-text = Evaluările, cuvintele cheie, titlurile și alte valori standard care există doar în aceste fișiere se pot pierde. Editările altor aplicații rămân în fișiere. Comentariile necunoscute sau mai noi încă blochează suprascrierea și cer o reimportare explicită, ca firele de discuție să poată fi îmbinate.
library-reimport-question = Reimporti metadatele din fișierele sidecar?
library-reimport-text = Metadatele standard din bibliotecă, cum sunt evaluările și cuvintele cheie, sunt înlocuite cu cele din fișierele sidecar XMP. Nu se poate anula. Editările sunt înlocuite doar dacă Lumenark le-a scris și rămân în istoric. Comentariile sunt îmbinate după ID stabil și revizie, nu înlocuite; plicurile de comentarii ilizibile sunt raportate și nu sunt importate parțial.
action-reimport = Reimportă
library-reimport-preview-question = Reimporti { $count ->
    [one] { $count } fotografie
    [few] { $count } fotografii
   *[other] { $count } de fotografii
}?
library-reimport-preview-text = Metadatele standard și cele personalizate sunt înlocuite de această reimportare. Comentariile sunt îmbinate după ID stabil și revizie, astfel încât intrările unice de oricare parte supraviețuiesc; un plic ilizibil este raportat fără a-i importa parțial intrările. Verifică mapările de editare străine și toate problemele de compatibilitate. Mapările străine confirmate schimbă doar controalele globale corespunzătoare; editările nelegate din Editare și XMP-ul străin sunt păstrate.
library-error-preview-reimport = Nu s-a putut previzualiza reimportarea: { $technical-details }
library-error-reimport = Nu s-au putut reimporta metadatele: { $technical-details }
library-status-reimport = Metadate reimportate: { $replaced }{ $without-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $without } fără sidecar
}{ $orphaned-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $orphaned } fără editări, care aparțin unei copii eliminate
}{ $developed-kind ->
    [zero] { "" }
   *[nonzero] { ", " }mapări de editare străine: { $developed }
}{ $comments-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $comments } cu comentarii neimportate
}{ $failed-kind ->
    [zero] { "" }
   *[nonzero] { ", " }eșuate: { $failed }
}{ $details-kind ->
    [zero] { "" }
   *[nonzero] { ": " }{ $technical-details }
}
library-sidecar-native-graph = Graful nativ Lumenark are prioritate față de setările străine.
library-sidecar-custom-metadata = Metadate personalizate
library-sidecar-custom-metadata-issue = { $field }: { $kind ->
    [invalid-envelope] Plic invalid de metadate personalizate
    [unsupported-version] Versiune neacceptată de metadate personalizate
    [invalid-definition] Definiție invalidă de câmp personalizat
    [unsupported-definition] Definiție neacceptată de câmp personalizat
    [definition-conflict] Definiție de câmp personalizat în conflict
    [duplicate-field] Câmp personalizat duplicat
   *[invalid-value] Valoare invalidă de câmp personalizat
}
library-sidecar-comments-not-imported = Comentarii neimportate: { $reason }
library-sidecar-assumed-process = Process 2012 presupus
library-sidecar-unknown-process = necunoscut
library-sidecar-mapping-summary = { $source } — mapare v{ $mapping-version }, proces { $process }. Mapările parametrilor nu garantează identitatea la nivel de pixel.
library-sidecar-not-read = Fișiere sidecar necitite
library-sidecar-settings-text = Scrie fișiere sidecar XMP lângă fotografii
library-sidecar-settings-hint = Alte aplicații pot citi din ele evaluări, cuvinte cheie, titluri și altele. Editările sunt incluse, dar doar Lumenark le înțelege. Se creează și fișiere pentru fotografiile care sunt deja în bibliotecă.
library-sidecar-naming = Numele fișierelor noi
library-sidecar-naming-with-extension = photo.cr3.xmp (darktable, digiKam)
library-sidecar-naming-without-extension = photo.xmp (Lightroom, Capture One)
library-sidecar-writing = Se scriu fișierele sidecar…
library-sidecar-missing-photos = { $count ->
    [one] { $count } fotografie negăsită. Conectează unitatea ei ca să scrii fișierele sidecar.
    [few] { $count } fotografii negăsite. Conectează unitatea lor ca să scrii fișierele sidecar.
   *[other] { $count } de fotografii negăsite. Conectează unitatea lor ca să scrii fișierele sidecar.
}
library-sidecar-not-written = Nescrise
library-sidecar-unread-title = Conțin metadate care nu sunt în bibliotecă
library-sidecar-unread-hint = Ca să le păstrezi, selectează fotografiile din bibliotecă și reimportă-le metadatele.
action-try-again = Încearcă din nou
library-sidecar-overwrite = Suprascrie…

# Library gallery feedback. Author and gallery names are user content.
library-feedback-new = Feedback nou din galerii: { $count ->
    [one] { $count } fotografie
    [few] { $count } fotografii
   *[other] { $count } de fotografii
}
library-error-feedback-ask = Nu s-a putut cere feedbackul galeriilor: { $technical-details }
library-error-feedback-store = Nu s-a putut stoca o modificare: { $technical-details }
library-status-feedback-hidden = Nu mai este vizibil pentru vizitatori
library-status-feedback-shown = Este din nou vizibil pentru vizitatori
library-error-feedback-change-visible = Nu s-a putut schimba ce văd vizitatorii: { $technical-details }
library-error-feedback-change-visible-not-found = Nu s-a putut schimba ce văd vizitatorii: Hub-ul nu a putut face asta: Hub-ul nu îl recunoaște
library-status-feedback-one-new = Un comentariu sau o evaluare nouă în galeriile tale
library-status-feedback-new = Comentarii sau evaluări noi în galeriile tale: { $count }
library-error-feedback-store-gallery = Nu s-a putut stoca feedbackul unei galerii: { $technical-details }
library-error-feedback-read = Nu s-a putut citi feedbackul galeriilor: { $technical-details }
library-error-feedback-store-seen = Nu s-a putut stoca ce ai văzut: { $technical-details }
library-status-feedback-busy = Lumenark întreabă Hub-ul. Încearcă din nou peste un moment
library-status-feedback-connect-hub = Conectează-te mai întâi la Hub, în Setări, la pagina Colaborare
library-feedback-from-galleries = Din galerii
library-feedback-average = ★ { $average } · vizitatori: { $count }
action-use = Folosește
library-feedback-use-hint = Dă-i și tu același lucru
library-feedback-used-hint = Ai dat fotografiei același lucru
library-feedback-visitor = Vizitator
library-feedback-author-hint = „{ $author }”, vizitator al galeriei „{ $gallery }”, { $time }
library-feedback-new-badge = Nou
library-feedback-gallery = Galeria „{ $gallery }”
library-feedback-hidden = Ascuns
action-show-again = Arată din nou
library-feedback-show-again-hint = Devine din nou vizibil pentru toți vizitatorii galeriei
action-hide = Ascunde
library-feedback-hide-hint = Nu mai este vizibil pentru niciun vizitator al galeriei
# Library shared projects. Project, member, and author names are user content;
# { $problem } and { $reason } are raw service diagnostics. { $rights } is a
# stable app-side key; the *-kind arguments are stable app-side keys.
library-status-shared-no-access = Nu mai ai acces la „{ $name }”. Rămâne pe acest computer până îl ștergi
library-status-received-changes = Modificări primite pentru { $count ->
    [one] { $count } fotografie
    [few] { $count } fotografii
   *[other] { $count } de fotografii
} în „{ $name }”
library-status-removed-for-everyone = Cineva a eliminat { $count ->
    [one] { $count } fotografie
    [few] { $count } fotografii
   *[other] { $count } de fotografii
} pentru toți. Fișierele sunt în coșul de gunoi
library-error-read-shared-projects = Nu s-au putut citi proiectele partajate: { $technical-details }
library-error-shared-not-synced = Proiectele partajate nu sunt sincronizate: { $technical-details }
library-shared-removed-by = { $by } a eliminat această fotografie din proiectul partajat
library-shared-removed-note = Există în continuare pe acest computer. Ce faci cu ea nu se trimite altora.
library-shared-removed-hint = Editările, evaluările și descrierile partajate au fost resetate
library-shared-bring-back = Readu editările
library-shared-remove-here = Elimină și aici…
library-shared-newer-edits = Cineva a editat această fotografie cu o versiune mai nouă de Lumenark. Actualizează Lumenark ca să o vezi. Până atunci, editările tale rămân pe acest computer.
library-error-bring-edits-back = Nu s-au putut readuce editările: { $technical-details }
library-status-edits-back = Editările au revenit. Le poți anula din istoric
library-shared-limits-view = Poți doar vizualiza această fotografie dintr-un proiect partajat. Ca s-o editezi, creează o copie virtuală, pe care ceilalți nu o văd, sau cere proprietarului proiectului permisiunea.
library-shared-limits-comment = Poți comenta și evalua această fotografie dintr-un proiect partajat. Ca s-o editezi, creează o copie virtuală, pe care ceilalți nu o văd, sau cere proprietarului proiectului permisiunea.
library-note-for-others-delete =  Ceilalți care au proiectul partajat sunt anunțați, iar fișierele pe care le-au primit ajung în coșul lor de gunoi.
library-note-for-others-keep =  Ceilalți care au un proiect partajat sunt anunțați, iar fișierele lor rămân și ele.
library-error-retry-sync = Nu s-a putut încerca din nou: { $technical-details }
library-sign-synced = Partajat, sincronizat
library-sign-busy = Partajat, se sincronizează
library-sign-off = Partajat, offline
library-sign-attention = Partajat, necesită atenție
library-sign-ended = Nu mai ai acces la acest proiect. Rămâne pe acest computer până îl ștergi
library-sign-conflict-one = Tu și altcineva ați modificat aceeași valoare. Apasă pentru a decide
library-sign-conflicts = Tu și alții ați modificat aceleași { $count } valori. Apasă pentru a decide
library-sign-refused = { $count ->
    [one] Hub-ul nu a acceptat o modificare
    [few] Hub-ul nu a acceptat { $count } modificări
   *[other] Hub-ul nu a acceptat { $count } de modificări
}
library-sign-too-new = Cineva a editat fotografii cu o versiune mai nouă de Lumenark. Actualizeaz-o ca să le vezi
library-sign-hub-off = Hub-ul Lumenark este oprit sau acest proiect este pe altul{ $waiting-kind ->
    [zero] { "" }
    [one] { ". O fotografie sau un folder așteaptă trimiterea" }
   *[many] { ". " }Fotografii sau foldere care așteaptă trimiterea: { $waiting }
}
library-sign-problem = { $problem }{ $waiting-kind ->
    [zero] { "" }
    [one] { ". O fotografie sau un folder așteaptă trimiterea" }
   *[many] { ". " }Fotografii sau foldere care așteaptă trimiterea: { $waiting }
}
library-sign-trash-problem = Cineva a eliminat fotografii pentru toți, dar { $problem-kind ->
    [refresh-failed] Fișierele au fost mutate, dar reîmprospătarea bibliotecii a eșuat: { $technical-details }
    [recheck-photo-failed] Nu s-a putut reverifica fotografia înainte de procesare: { $technical-details }
    [changed-before-processing] Catalogul sau fișierele s-au modificat înainte de procesare. Intrările lui au fost păstrate; reia acțiunea de mutare în coș
    [catalog-changed-during-move] Catalogul s-a modificat în timp ce fișierele erau mutate. Intrările lui au fost păstrate; niciun alt fișier nu a fost mutat
    [recheck-catalog-failed] Nu s-a putut reverifica catalogul în timp ce fișierele erau mutate: { $technical-details }. Intrările lui au fost păstrate; niciun alt fișier nu a fost mutat
    [move-failed] Nu s-a putut muta { $problem-path } în coșul de gunoi: { $technical-details }
    [catalog-changed-retry] Catalogul s-a modificat în timp ce fișierele erau mutate. Intrările lui au fost păstrate; reia acțiunea de mutare în coș
    [catalog-remove-failed] Fișierele au fost mutate în coșul de gunoi, dar eliminarea intrărilor din catalog a eșuat: { $technical-details }
    [same-file-as-companion] Originalul și fișierul însoțitor sunt același fișier
    [compare-companion-failed] Nu s-au putut compara originalul și fișierul însoțitor: { $technical-details }
    [inspect-sidecars-failed] Nu s-au putut inspecta fișierele sidecar pentru { $problem-path }: { $technical-details }
    [sidecar-cataloged-as-photo] Fișierul sidecar { $problem-path } este catalogat și ca fotografia { $problem-other }
    [check-sidecar-cataloged-failed] Nu s-a putut verifica dacă fișierul sidecar { $problem-path } este catalogat: { $technical-details }
    [check-sidecar-ownership-failed] Nu s-a putut verifica apartenența fișierului sidecar pentru { $problem-path }: { $technical-details }
    [sidecar-shared] Fișierul sidecar { $problem-path } este folosit și de { $problem-other }; selectează fiecare fotografie care îl folosește
    [file-shared] { $problem-path } este folosit și de { $problem-other } (ID catalog { $problem-catalog-id }). Selectează fiecare copie virtuală și referință înainte de a-l muta în coș
    [not-regular-file] { $problem-path } nu este un fișier obișnuit
    [file-missing] { $problem-path } lipsește
    [file-inaccessible] { $problem-path } nu poate fi accesat: { $technical-details }
    [check-shared-failed] Nu s-a putut verifica dacă { $problem-path } este partajat: { $technical-details }
    [duplicate-path-in-plan] { $problem-path } are mai mult de o cale în planul de ștergere; niciun fișier nu a fost mutat pentru unitățile afectate
    [same-file-check-failed] Nu s-a putut verifica dacă { $problem-path } și { $problem-other } sunt același fișier: { $technical-details }; niciun fișier nu a fost mutat pentru unitățile afectate
   *[raw] { $technical-details }
}
library-sign-waiting-files = Partajat. Se așteaptă fișierele pentru { $count ->
    [one] { $count } fotografie
    [few] { $count } fotografii
   *[other] { $count } de fotografii
} de pe alt computer
library-sign-synced-time = Partajat. Totul este sincronizat{ $time-kind ->
    [zero] { "" }
   *[nonzero] { ", ultima dată la " }{ $time }
}
library-sign-syncing = Partajat. Se sincronizează{ $waiting-kind ->
    [zero] { "" }
    [one] { ". O fotografie sau un folder așteaptă trimiterea" }
   *[many] { ". " }Fotografii sau foldere care așteaptă trimiterea: { $waiting }
}

# Library awaited-photo previews.
library-awaited-video-short = Nu este pe acest computer
library-awaited-video-long = Acest videoclip este pe alt computer. În acest proiect se partajează doar previzualizări ale fotografiilor
library-awaited-no-file-short = Fișierul nu este aici încă
library-awaited-no-file-long = Fișierul este pe alt computer. Ajunge când Lumenark este deschis acolo
library-awaited-outdated-short = Se așteaptă o previzualizare nouă
library-awaited-outdated-long = Cineva a editat această fotografie după ce previzualizarea a fost creată. Una nouă ajunge când Lumenark este deschis pe un computer cu originalul
library-awaited-preview-short = Previzualizare
library-awaited-preview-original-long = Originalul este pe drum. Poți edita fotografia când ajunge
library-awaited-preview-only-long = În acest proiect se partajează doar previzualizări. Poți evalua și descrie fotografia, dar nu o poți edita

# Library shared-projects window. { $rights } and { $field } are stable
# app-side keys.
library-rights-name = { $rights ->
    [owner] Al tău
    [edit] Poți edita
    [comment-and-rate] Poți comenta și evalua
   *[view] Poți vizualiza
}
library-connect-hub = Conectează-te mai întâi la Hub, în Setări, pagina Colaborare
library-connect-hub-page = Conectează-te mai întâi la Hub, în Setări, pagina Colaborare.
library-shared-projects-title = Proiecte partajate
library-shared-on-this-computer = Pe acest computer
library-shared-none-can-share = Niciunul. Ca să partajezi un proiect, alege „Partajează…” din meniul lui.
library-shared-none-cannot-share = Niciunul. Ca să iei parte la un proiect, introdu codul unei invitații.
library-waiting-for-hub = Se așteaptă Hub-ul…
library-shared-too-large = Nu poți trimite { $count ->
    [one] { $count } fotografie
    [few] { $count } fotografii
   *[other] { $count } de fotografii
}, deoarece Hub-ul nu acceptă fișiere de această dimensiune
library-shared-show-photos = Arată fotografiile
library-shared-decide = Decide…
library-shared-delete-received = Șterge fișierele primite…
library-shared-keep-normal = Păstrează ca proiect normal…
library-shared-keep-only-here = Păstrează doar aici
library-shared-keep-only-here-hint = Nu trimite modificările pe care Hub-ul nu le-a acceptat. Ceilalți nu le văd
library-shared-only-in-hub = Doar în Hub
library-shared-none-other = Niciunul. Proiectele pe care le partajezi sau la care te alături pe alt computer apar aici.
library-shared-add-to-computer = Adaugă pe acest computer
library-shared-join-with-code = Alătură-te cu un cod
library-shared-code-hint = Codul unei invitații
library-shared-join = Alătură-te
library-share-question = Partajezi „{ $name }”?
library-share-question-text = Trimiți la { $server } { $count ->
    [one] { $count } fotografie
    [few] { $count } fotografii
   *[other] { $count } de fotografii
} cu editările, evaluările, cuvintele cheie, descrierile, locațiile și comentariile lor, precum și modificările ulterioare. Cine rulează acest Hub le poate vedea.
library-share-send-originals = Trimite fișierele originale
library-share-originals-hint = Ceilalți pot edita fotografiile și văd toate editările imediat.
library-share-previews-hint = Ceilalți primesc doar imagini mai mici, pe care le pot evalua și descrie.
library-share-files-hint = Fișierele se trimit cât timp Lumenark este deschis pe acest computer.
action-share = Partajează
library-stop-sharing-question = Oprești partajarea?
library-stop-sharing-text = Devine un proiect normal pe acest computer, cu toate fotografiile și editările. Modificările netrimise încă rămân doar aici.{ $without-kind ->
    [zero] { "" }
   *[nonzero] { "\u000A\u000A" }Originalele pentru { $without ->
        [one] { $without } fotografie
        [few] { $without } fotografii
       *[other] { $without } de fotografii
    } nu sunt pe acest computer. Nu vor mai ajunge și nu va mai exista previzualizare pentru ele.
}
library-stop-sharing-accept = Oprește partajarea
library-stop-for-everybody = Pentru toată lumea
library-stop-for-everybody-hint = Ceilalți păstrează ce au, dar nu mai primesc modificări.
library-leave-question = Părăsești proiectul?
library-leave-text = Nu mai primești modificări, pe niciunul dintre computerele tale. Proprietarul te poate invita din nou. Modificările tale netrimise încă rămân doar aici.
action-leave = Părăsește
library-leave-delete-received = Șterge ce am primit
library-leave-delete-hint = Fișierele celorlalți ajung în coșul de gunoi, iar fotografiile lor și editările tale asupra lor sunt eliminate din bibliotecă. Nu poți anula asta în Lumenark. Fotografiile adăugate de tine rămân.
library-leave-keep-hint = Devine un proiect normal pe acest computer, cu toate fotografiile și editările.
library-delete-received-question = Ștergi fișierele primite?
library-delete-received-text = Fișierele pentru { $count ->
    [one] { $count } fotografie
    [few] { $count } fotografii
   *[other] { $count } de fotografii
} de la ceilalți ajung în coșul de gunoi. Fotografiile și editările tale asupra lor sunt eliminate din bibliotecă. Nu poți anula asta în Lumenark. Fotografiile adăugate de tine rămân.
library-keep-normal-question = Îl păstrezi ca proiect normal?
library-keep-normal-text = Toate fotografiile și editările rămân. Nu mai este conectat cu proiectul partajat.
action-keep = Păstrează
library-status-project-shared = „{ $name }” este partajat
library-error-share-project = Nu s-a putut partaja proiectul: { $technical-details }
library-status-project-not-shared = Proiectul nu mai este partajat pe acest computer
library-error-stop-sharing = Nu s-a putut opri partajarea: { $technical-details }
library-status-project-already-here = Acest proiect există deja pe acest computer
library-status-receiving-project = Se primește „{ $name }”
library-error-add-project = Nu s-a putut adăuga proiectul: { $technical-details }
library-error-leave-project = Nu s-a putut părăsi proiectul: { $technical-details }
library-status-moving-received-files = Se mută fișierele primite în coșul de gunoi…
library-error-delete-received-files = Nu s-au putut șterge fișierele primite: { $technical-details }
library-error-received-not-deleted = { $count ->
    [one] { $count } fotografie nu a putut fi ștearsă și rămâne în bibliotecă
    [few] { $count } fotografii nu au putut fi șterse și rămân în bibliotecă
   *[other] { $count } de fotografii nu au putut fi șterse și rămân în bibliotecă
}: { $problem-kind ->
    [refresh-failed] Fișierele au fost mutate, dar reîmprospătarea bibliotecii a eșuat: { $technical-details }
    [recheck-photo-failed] Nu s-a putut reverifica fotografia înainte de procesare: { $technical-details }
    [changed-before-processing] Catalogul sau fișierele s-au modificat înainte de procesare. Intrările lui au fost păstrate; reia acțiunea de mutare în coș
    [catalog-changed-during-move] Catalogul s-a modificat în timp ce fișierele erau mutate. Intrările lui au fost păstrate; niciun alt fișier nu a fost mutat
    [recheck-catalog-failed] Nu s-a putut reverifica catalogul în timp ce fișierele erau mutate: { $technical-details }. Intrările lui au fost păstrate; niciun alt fișier nu a fost mutat
    [move-failed] Nu s-a putut muta { $problem-path } în coșul de gunoi: { $technical-details }
    [catalog-changed-retry] Catalogul s-a modificat în timp ce fișierele erau mutate. Intrările lui au fost păstrate; reia acțiunea de mutare în coș
    [catalog-remove-failed] Fișierele au fost mutate în coșul de gunoi, dar eliminarea intrărilor din catalog a eșuat: { $technical-details }
    [same-file-as-companion] Originalul și fișierul însoțitor sunt același fișier
    [compare-companion-failed] Nu s-au putut compara originalul și fișierul însoțitor: { $technical-details }
    [inspect-sidecars-failed] Nu s-au putut inspecta fișierele sidecar pentru { $problem-path }: { $technical-details }
    [sidecar-cataloged-as-photo] Fișierul sidecar { $problem-path } este catalogat și ca fotografia { $problem-other }
    [check-sidecar-cataloged-failed] Nu s-a putut verifica dacă fișierul sidecar { $problem-path } este catalogat: { $technical-details }
    [check-sidecar-ownership-failed] Nu s-a putut verifica apartenența fișierului sidecar pentru { $problem-path }: { $technical-details }
    [sidecar-shared] Fișierul sidecar { $problem-path } este folosit și de { $problem-other }; selectează fiecare fotografie care îl folosește
    [file-shared] { $problem-path } este folosit și de { $problem-other } (ID catalog { $problem-catalog-id }). Selectează fiecare copie virtuală și referință înainte de a-l muta în coș
    [not-regular-file] { $problem-path } nu este un fișier obișnuit
    [file-missing] { $problem-path } lipsește
    [file-inaccessible] { $problem-path } nu poate fi accesat: { $technical-details }
    [check-shared-failed] Nu s-a putut verifica dacă { $problem-path } este partajat: { $technical-details }
    [duplicate-path-in-plan] { $problem-path } are mai mult de o cale în planul de ștergere; niciun fișier nu a fost mutat pentru unitățile afectate
    [same-file-check-failed] Nu s-a putut verifica dacă { $problem-path } și { $problem-other } sunt același fișier: { $technical-details }; niciun fișier nu a fost mutat pentru unitățile afectate
   *[raw] { $technical-details }
}
library-status-removed-others = Eliminat de pe acest computer: { $count ->
    [one] { $count } fotografie
    [few] { $count } fotografii
   *[other] { $count } de fotografii
} de la ceilalți
library-status-changes-stay-here = Aceste modificări rămân doar pe acest computer
library-error-keep-changes = Nu s-au putut păstra modificările: { $technical-details }
library-error-store-project-settings = Nu s-au putut salva setările proiectului: { $technical-details }
library-member-rights = { $rights ->
    [view] Vizualizare
    [comment-and-rate] Comentare și evaluare
    [edit] Editare
   *[owner] Proprietar
}
library-member-rights-hint = { $rights ->
    [view] Văd fotografiile cu toate editările și primesc fișierele.
    [comment-and-rate] Pot și scrie comentarii, da stele și seta etichete de culoare.
   *[edit] Pot modifica totul și, de asemenea, adăuga și elimina fotografii.
}
library-members-owner-only = Doar proprietarul proiectului poate invita și elimina persoane.
library-members-delete-files = Șterge fișierele pentru toți
library-members-delete-files-hint = Dacă cineva elimină o fotografie din proiect, fișierul pe care ceilalți l-au primit ajunge în coșul lor de gunoi. Fișierele adăugate de ei înșiși rămân întotdeauna, la fel și fotografiile cu modificări netrimise încă. Fără aceasta, fișierele primite nu sunt niciodată șterse.
library-members-header = Membri
action-refresh = Reîmprospătează
library-members-nobody = Nimeni altcineva nu are acces.
library-members-since = din { $date }
library-members-remove = Elimină…
library-members-invite = Invită pe cineva
library-members-no-permissions = Această versiune a Hub-ului nu are permisiuni, așa că toți cei pe care îi inviți pot modifica totul. Actualizează Hub-ul ca să alegi ce pot face.
library-members-they-can = Pot
library-members-create-code = Creează un cod
library-members-invitation-text = Pentru o persoană, cu permisiunea „{ $rights }”. Funcționează încă { $minutes } minute.
library-members-invitation-hint = Au nevoie și de adresa Hub-ului. Le introduc pe ambele în Setări, pagina Colaborare, sau doar codul în „Proiecte partajate”, dacă folosesc deja acest Hub.
library-members-title = Persoane din „{ $name }”
library-members-remove-question = Elimini pe { $name } din proiect?
library-members-remove-text = Nu mai primesc modificări, pe niciunul dintre computerele lor. Fișierele și editările pe care le-au primit deja rămân la ei, și nimeni nu le poate lua înapoi.
library-conflict-field = { $field ->
    [edits] Editări
    [rating] Evaluare
    [color] Etichetă de culoare
    [flag] Steguleț
    [title] Titlu
    [caption] Legendă
    [creator] Creator
    [copyright] Copyright
    [location] Locație
    [capture-time] Ora capturii
    [custom] Câmp personalizat
    [name] Nume
   *[value] Valoare
}
library-conflict-value-none = Niciuna
library-conflict-value-rating = { $value } din 5 stele
library-conflict-value-rejected = Respins
library-conflict-value-picked = Ales
library-conflict-value-removed = Eliminat
library-conflicts-title = Modificate de tine și de alții
library-conflicts-text = Tu și altcineva ați modificat aceste valori în același timp. Fotografiile tale își păstrează valorile tale până decizi, iar ceilalți pe ale lor.
library-conflicts-keep-mine = Păstrează-le pe toate ale mele…
library-conflicts-use-theirs = Folosește-le pe toate ale lor…
library-conflicts-field-of = { $field } pentru { $name }
library-conflicts-you = Tu
library-conflicts-keep-mine-button = Păstrează ale mele
library-conflicts-use-theirs-button = Folosește ale lor
library-conflicts-use-all-question = Folosești { $count } valori ale celorlalți?
library-conflicts-keep-all-question = Păstrezi { $count } dintre valorile tale?
library-conflicts-use-all-text = Ale tale sunt înlocuite. Editările tale rămân în istoricul fotografiilor, dar evaluările, etichetele și descrierile tale nu pot fi readuse.
library-conflicts-keep-all-text = Ele înlocuiesc pe ale celorlalți pe toate computerele. Editările rămân în istoricul fotografiilor.
library-conflicts-use-for-all = Folosește pentru toate
library-error-read-conflicts = Nu s-a putut citi ce ai de decis: { $technical-details }
library-error-store-decision = Nu s-a putut salva decizia ta: { $technical-details }

# Import progress, reports, views, and history merged from the parent branch.
import-summary = { $state ->
    [pending] Import neînceput
    [running] Import în curs
    [interrupted] Import întrerupt
    [failed] Import eșuat
    [cancelled] Import oprit
   *[completed] Import finalizat
}: { $added } adăugate{ $combined-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $combined } fișiere JPEG combinate cu RAW
}{ $duplicates-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $duplicates } deja în bibliotecă
}{ $found-again-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $found-again } găsite din nou
}{ $replaced-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $replaced } înlocuite
}{ $with-sidecar-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $with-sidecar } cu sidecar XMP
}{ $unsupported-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $unsupported } în alte formate, omise
}{ $failed-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $failed } eșuate
}{ $not-removed-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $not-removed } neeliminate din sursă
}{ $developed-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $developed } cu mapări de editare străine
}{ $left-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $left } rămase
}

import-report-title = Raport de import

import-report-not-imported = Neimportate

import-report-not-removed = Importate, dar încă pe cameră sau pe card

import-report-failed-sidecars = Importate fără fișierele sidecar XMP

import-report-comment-issues = Importate fără comentarii (metadatele standard au fost păstrate)

import-report-foreign-edits-title = S-au găsit editări ale altor aplicații

import-report-foreign-edits-description = Câmpurile globale acceptate sunt importate când este posibil. XMP-ul străin rămâne în fișiere.

import-report-foreign-edit-count = { $name }: { $count ->
    [one] { $count } fotografie
    [few] { $count } fotografii
   *[other] { $count } de fotografii
}

import-report-develop-title = Compatibilitate cu editări străine

import-report-develop-summary = { $image } — { $source } (mapare v{ $mapping-version }, proces { $process-kind ->
    [version] { $process }
    [assumed-2012] prezumat Process 2012
   *[unknown] necunoscut
})

import-report-develop-counts = { $mapped } mapate, { $changed } modificate; { $applied ->
    [applied] aplicate
   *[not-applied] neaplicate
}

status-importing-photos = Se importă fotografii…

status-import-stopping = Se oprește…

import-action-stop = Oprește importul
import-stop-question = Oprești acest import?
import-stop-text = { $done } din { $total } fișiere sunt gata. Fotografiile deja importate rămân în bibliotecă, și poți continua cu celelalte mai târziu. Importul continuă până decizi.
import-stop-decline = Continuă importarea

import-progress = { $done } din { $total }

import-job-problem = { $state ->
    [pending] Import neînceput
    [running] Import în curs
    [interrupted] Import întrerupt
    [failed] Import eșuat
    [cancelled] Import oprit
   *[completed] Import finalizat
}: { $technical-details }

error-import-not-finished = Importul nu este finalizat: { $technical-details }

error-import-history-read = Nu s-au putut citi ultimele importuri: { $technical-details }

error-import-history = Nu s-a putut actualiza istoricul importurilor: { $technical-details }

import-interrupted = Un import a fost întrerupt

import-left-to-import = { $count ->
    [one] { $count } fotografie rămasă de importat
    [few] { $count } fotografii rămase de importat
   *[other] { $count } de fotografii rămase de importat
}

import-action-show = Afișează

import-action-continue = Continuă

import-action-continue-import = Continuă importul

import-continue-hint = Importă restul cu aceleași alegeri

import-interrupted-count = { $count ->
    [one] { $count } import a fost întrerupt
    [few] { $count } importuri au fost întrerupte
   *[other] { $count } de importuri au fost întrerupte
}

import-history-title = Istoricul importurilor

import-history-preserved = Fotografiile rămân în bibliotecă dacă elimini un import din această listă.

import-history-empty = Niciun import încă

import-history-running = Se importă acum. Bara de stare arată progresul

import-history-unreadable = Acestea nu pot fi citite

import-action-retry-failed = Încearcă din nou fișierele eșuate

import-retry-hint = Importă din nou fișierele eșuate, de exemplu după ce ai eliberat spațiu pe disc

import-action-show-report = Afișează raportul

import-report-hint = Listează fișierele cu probleme

import-action-remove = Elimină

import-remove-hint = Uită acest import. Fotografiile rămân în bibliotecă

import-wait-finished = Așteaptă până se termină importul curent

import-dropped-files = { $count ->
    [one] 1 fișier plasat
    [few] { $count } fișiere plasate
   *[other] { $count } de fișiere plasate
}

import-drop-mixed = Plasează fișiere sau un singur folder ca să le imporți

import-none = Niciunul

import-button = Importă { $files-kind ->
    [photos] { $photos ->
    [one] { $photos } fotografie
    [few] { $photos } fotografii
   *[other] { $photos } de fotografii
}
    [videos] { $videos ->
    [one] { $videos } videoclip
    [few] { $videos } videoclipuri
   *[other] { $videos } de videoclipuri
}
   *[both] { $photos ->
    [one] { $photos } fotografie
    [few] { $photos } fotografii
   *[other] { $photos } de fotografii
} și { $videos ->
    [one] { $videos } videoclip
    [few] { $videos } videoclipuri
   *[other] { $videos } de videoclipuri
}
}{ $skipped-kind ->
    [zero] { "" }
   *[nonzero] { ", " }omite { $skipped }
}

import-folder-in-library = Folder în bibliotecă

import-create-folder-inside = Creează un folder nou în el

import-create-folder = Creează un folder nou

import-folder-name-hint = Numele folderului

import-missing-select-photos = Selectează mai întâi fotografiile de importat

import-missing-destination = Alege mai întâi folderul pentru fotografii

import-missing-folder-name = Introdu mai întâi un nume pentru folderul nou

import-from = De la

import-folder-with-photos = Folder cu fotografii

import-memory-card = Card de memorie: { $name }

import-camera = Cameră: { $name }

import-looking-for-devices = Se caută camere și carduri de memorie…

import-no-devices = Nicio cameră sau card de memorie nu este conectat.

import-search-again = Caută din nou

import-include-subfolders = Include subfoldere

import-create-source-folders = Creează folderele sursei

import-only-new-photos = Doar fotografii noi

import-only-show-new-photos = Arată doar fotografiile noi

import-all-formats = Toate formatele

import-select-all = Selectează tot

import-select-none = Deselectează tot

import-photo-size-hint = Dimensiunea fotografiilor

import-compare-library = Compară { $count ->
    [one] { $count } fotografie
    [few] { $count } fotografii
   *[other] { $count } de fotografii
} cu biblioteca…

import-compare-library-hint = Biblioteca poate avea deja aceste fotografii. Alege dacă să le omiți, să înlocuiești fotografia din bibliotecă sau să le păstrezi pe ambele

import-filter-shown = { $shown } din { $all } afișate, { $selected } selectate

import-comparing-library = Se compară cu biblioteca: { $checked } din { $all }

import-looking-similar = Se caută fotografii similare: { $count } rămase

import-library-not-compared = Nu am comparat încă { $count ->
    [one] { $count } fotografie
    [few] { $count } fotografii
   *[other] { $count } de fotografii
} din bibliotecă

import-unsupported-count = În alte formate: { $count }

import-exports-left-out = Foldere cu exporturi, neafișate: { $count }

import-exports-left-out-hint = Exporturile proiectelor nu sunt fotografii de importat. Alege un astfel de folder ca să le imporți.

import-unreadable-folders = Foldere care nu au putut fi citite: { $count }

import-not-read = Necitite

import-looking-for-photos = Se caută fotografii…

import-choose-source = Alege o cameră sau un folder cu fotografii.

import-no-photos = Nu există fotografii aici.

import-no-filter-match = Nicio fotografie nu corespunde filtrului.

import-compare-with-library = Compară cu biblioteca

import-compare-with-similar-new = Compară cu fotografiile noi similare

import-compare-with-similar-new-ellipsis = Compară cu fotografiile noi similare…

import-compare-with-library-ellipsis = Compară cu biblioteca…

import-choose = Alege…

import-combine-raw-jpeg = Combină RAW și JPEG

import-combine-raw-jpeg-hint = Un fișier RAW și unul JPEG sau HEIC cu același nume în același folder devin o singură fotografie. Lumenark editează fișierul RAW și îl păstrează pe celălalt împreună cu el

import-include-videos = Include videoclipuri

import-include-videos-hint = Videoclipurile primesc evaluări, cuvinte cheie și foldere ca fotografiile. Se deschid în playerul implicit al sistemului

import-look-for-similar = Caută fotografii similare

import-look-for-similar-hint = Compară aspectul fotografiilor noi cu cele din bibliotecă, de exemplu pentru a găsi copii mai mici. Citește fiecare fotografie complet, așa că durează mai mult. Fotografiile similare sunt importate dacă nu decizi altfel

import-similar-library-hint = Fotografiile similare se găsesc doar dacă biblioteca a fost comparată înainte. Folosește „Găsește fotografii similare…” din Bibliotecă pentru asta

import-similar-disabled-camera = Nu pentru camere, deoarece previzualizările lor sunt prea mici

import-leave-files = Lasă-le unde sunt

import-camera-copy-disabled-hint = Fotografiile de pe o cameră sau un card de memorie trebuie copiate, deoarece aceasta nu va fi conectată mereu

import-copy-to-folder = Copiază-le într-un folder

import-source-stays = Sursa rămâne neschimbată

import-move-to-folder = Mută-le într-un folder

import-move-hint = Fiecare fotografie este ștearsă din sursă după verificarea copiei

import-destination-folder = Folder pentru fotografii

import-by-date = Folosește subfoldere pentru an, lună și zi

import-back-to-library-hint = Înapoi la bibliotecă (Esc)

import-folder-missing = Acest folder nu există: { $path }

import-project-folder = În folderul de pe disc al proiectului

import-project-folder-hint = Sugerat deoarece fotografiile sunt pentru acest proiect. Fișierele aflate deja în folderul lui rămân unde sunt. O altă alegere contează doar de data aceasta.

import-new-photos = Fotografii noi

import-preset = Preset

import-edits = Editări

import-keywords = Cuvinte cheie

import-keywords-example-hint = Client X, Locuri/Italia

import-keywords-separator-hint = Separate prin virgule. Un / introduce un cuvânt cheie în altul

import-metadata = Metadate

import-template-deleted = Un șablon care a fost șters

import-custom-template-hint = Completează câmpurile personalizate pentru care fotografiile nu au valoare

import-same-as-previous = La fel ca fotografia anterioară

import-previous-edits-hint = Ajustările ei, fără straturi, reparări și decupare

import-no-develop-presets = Salvează preseturi în Editare ca să le poți alege aici

import-only-watched-folder = Doar pentru un folder monitorizat

import-delete = Șterge

import-delete-preset-hint = Biblioteca nu se modifică

import-save-ellipsis = Salvează…

import-save-preset-hint = Salvează alegerile de mai jos ca să le folosești din nou

import-preset-name-hint = Nume preset

import-action-save = Salvează

import-action-replace = Înlocuiește

import-save-presets-error = Nu s-au putut salva preseturile: { $technical-details }

import-edits-as-imported = Cum se importă

import-edits-from-library = Cele ale fotografiei din bibliotecă

import-choice-name = { $choice ->
    [skip] Omite
    [replace] Înlocuiește
    [keep-both] Păstrează ambele
   *[undecided] Nehotărât
}

import-choice-description = { $choice ->
    [skip] Păstrează doar fotografia din bibliotecă
    [replace] Folosește fișierul nou, cu editările și evaluarea din bibliotecă
   *[keep-both] Importă fișierul nou ca altă fotografie
}

import-badge = { $kind ->
    [replaces] Înlocuiește
    [keep-both] Păstrează ambele
    [keep] Păstrează
    [in-library] În bibliotecă
    [same-shot] Același cadru în bibliotecă
    [similar-in-library] Similară în bibliotecă
    [similar-new] Fotografie nouă similară
    [sharpest] Mai clară
    [stays] Rămâne
   *[similar] Similară
}

import-review-title = { $side ->
    [new-file] Fișier nou
    [in-library] În bibliotecă
    [stays] Rămâne
   *[similar] Similară
}

import-facts-label = { $field ->
    [name] Nume
    [pixels] Pixeli
    [file-size] Dimensiune fișier
    [taken] Capturată
    [folder] Folder
   *[edits] Editări
}

import-edits-text = { $state ->
    [edited] Editată
   *[not-edited] Needitată
}{ $rating-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $rating }
}{ $variant-kind ->
    [zero] { "" }
   *[nonzero] { ", " }copie virtuală { $variant }
}

import-loading = Se încarcă…

import-only-small-preview = Doar previzualizarea mică, până la importare

import-all-photos = Toate fotografiile

import-back-to-all-photos-hint = Înapoi la toate fotografiile (Esc)

import-previous-photo-hint = Fotografia anterioară (tasta săgeată stânga)

import-next-photo-hint = Fotografia următoare (tasta săgeată dreapta)

import-review-similar-look = Arată similar. Poate fi o copie sau altă fotografie a aceluiași subiect

import-review-same-shot = Același nume și aceeași oră, dar alt fișier

import-review-camera-same = Același nume, dimensiune și oră

import-review-identical = Fișierele sunt identice

import-copy-number = Copia { $number }

import-choice-shortcut-hint = { $choice ->
    [skip] Tasta { $number }
    [replace] Fișierul anterior nu se șterge. Copiile virtuale folosesc și ele fișierul nou. Tasta { $number }
   *[keep-both] Fotografia din bibliotecă nu se modifică. Tasta { $number }
}

import-choice-disabled-hint = Biblioteca are acest fișier ca JPEG al unei fotografii RAW sau doar unul dintre cele două este fișier RAW. Aceleași editări nu s-ar potrivi

import-use-choice-for-all = Folosește „{ $choice ->
    [skip] Omite
    [replace] Înlocuiește
   *[keep-both] Păstrează ambele
}” pentru toate { $count } fotografii { $kind ->
    [identical] identice
   *[matching] potrivite
}

import-duplicate-counts = { $skip-kind ->
    [zero] { "" }
   *[nonzero] Omite: { $skip }
}{ $replace-kind ->
    [zero] { "" }
   *[nonzero] { $skip-kind ->
    [zero] { "" }
   *[nonzero] { " · " }
}Înlocuiește: { $replace }
}{ $keep-both-kind ->
    [zero] { "" }
   *[nonzero] { $skip-kind ->
    [zero] { $replace-kind ->
    [zero] { "" }
   *[nonzero] { " · " }
}
   *[nonzero] { " · " }
}Păstrează ambele: { $keep-both }
}

import-watch-folder-with-new-photos = Folder cu fotografii noi

import-watch-combine-hint = Fișierul RAW și cel JPEG ale unui cadru devin o singură fotografie

import-watch-show-each-large = Arată fiecare fotografie nouă mare

import-watch-description = Fotografiile noi din acest folder se importă automat. Alege folderul în care software-ul camerei tale salvează fotografiile.

import-watch-folder-to-watch = Folder de monitorizat

import-watch-import-existing = Importă fotografiile care există deja

import-watch-missing-folder = Alege mai întâi folderul de monitorizat

import-watch-title = Monitorizează un folder

import-watch-start = Începe monitorizarea

import-watching = Se monitorizează { $folder }

import-watching-without-exports = Se monitorizează { $folder }, fără exporturile proiectelor

import-watch-session-ended = Sesiunea s-a încheiat: { $count ->
    [one] { $count } fotografie adăugată
    [few] { $count } fotografii adăugate
   *[other] { $count } de fotografii adăugate
}

import-watch-stopped = S-a oprit monitorizarea folderului: { $count ->
    [one] { $count } fotografie adăugată
    [few] { $count } fotografii adăugate
   *[other] { $count } de fotografii adăugate
}

import-watch-internal-error = S-a oprit monitorizarea folderului: a apărut o eroare internă

import-watch-new-photos = Fotografii noi: { $count ->
    [one] { $count } fotografie
    [few] { $count } fotografii
   *[other] { $count } de fotografii
}

import-watch-stop = Oprește monitorizarea

import-watch-show-new-photos = Arată fotografiile noi

import-watch-show-new-photos-hint = Arată fiecare fotografie nouă mare cât timp Biblioteca este deschisă

import-watch-not-imported = { $count } neimportate

import-watch-retry-hint = S-a încercat din nou automat

import-watch-unavailable = Folderul monitorizat nu este disponibil

import-watch-session-count = { $name }: { $count } noi

import-watch-folder-count = Se monitorizează { $name }: { $count } noi
# Tethered sessions. Session names, camera models, firmware versions, setting
# values of the camera, and raw diagnostics are values and remain verbatim.
# Select keys are stable app values, not English text. The storage keys match
# the stable capturetarget values of the camera contract.
import-tether-folder-hint = Folder pentru toate sesiunile
import-tether-subfolders = { $subfolders ->
    [none] Fără subfoldere
    [by-hour] Câte un subfolder pentru fiecare oră
   *[by-shot-number] Câte un subfolder pentru fiecare 100 de fotografii
}
import-tether-missing-library = Instalează mai întâi libgphoto2
import-tether-missing-session-name = Introdu mai întâi un nume pentru sesiune
import-tether-missing-folder = Alege mai întâi unde se salvează fotografiile
import-tether-install-macos = Instalează-l cu Homebrew: brew install libgphoto2
import-tether-install-linux = Instalează pachetul libgphoto2 (Fedora) sau libgphoto2-6 (Debian și Ubuntu)
import-tether-library-missing = Controlul camerelor necesită biblioteca liberă libgphoto2, care nu a fost găsită.
import-tether-error-library-missing = libgphoto2 nu este instalat: { $technical-details }
import-tether-error-in-use = Alt program folosește camera. Închide programele care îi afișează fotografiile
import-tether-error-disconnected = Conexiunea cu camera s-a pierdut
import-tether-error-busy = Camera este ocupată
import-tether-error-not-supported = Camera nu acceptă acest lucru
import-tether-check-again = Verifică din nou
import-tether-watch-works = „Monitorizează un folder…” funcționează și fără ea.
import-tether-description = Fotografiile unei sesiuni se salvează într-un folder propriu și sunt importate.
import-tether-session-label = Sesiune
import-tether-session-name-hint = Numele sesiunii
import-tether-save-folder-in = Salvează-i folderul în
import-tether-session-exists = Această sesiune există deja și este continuată.
import-tether-session-title = Sesiune tethered
import-tether-start-session = Pornește sesiunea
import-tether-next-photos-title = Fotografii următoare
import-tether-next-photos-description = Ce primesc următoarele fotografii ale acestei sesiuni la importare.
import-tether-use-for-next = Folosește pentru fotografiile următoare
import-tether-setting-name = { $kind ->
    [shutter-speed] Timp de expunere
    [aperture] Diafragmă
    [iso] ISO
    [exposure-compensation] Compensarea expunerii
    [white-balance] Balans de alb
    [focus-mode] Mod de focalizare
   *[storage] Salvează fotografiile pe
}
import-tether-setting-short-name = { $kind ->
    [iso] ISO
    [exposure-compensation] ±
    [white-balance] WB
    [focus-mode] Focalizare
   *[storage] Salvează pe
}
import-tether-setting-fixed-hint = { $name }, valoare aleasă de cameră
import-tether-storage-choice = { $storage ->
    [internal-ram] Doar acest computer
   *[memory-card] Și cardul de memorie
}
import-tether-capturing = Se capturează…
import-tether-capture = Capturează
import-tether-take-photo = Fă o fotografie
import-tether-firmware = Firmware { $version }
import-tether-firmware-unknown = Firmware necunoscut
import-tether-live-view = Vizualizare live
import-tether-connecting = Se conectează…
import-tether-disconnect = Deconectează
import-tether-session-ellipsis = Sesiune tethered…
import-tether-button-hint = Controlează o cameră conectată prin USB și importă-i fotografiile imediat
import-tether-session-started = S-a pornit „{ $name }”
import-tether-camera-lost = { $model }: { $technical-details }
import-tether-saving = Se salvează ultimele fotografii…
import-tether-connect-hint = Conectează o cameră cu un cablu USB și pornește-o.
import-tether-connect-camera = Conectează { $model }
import-tether-next-photos-hint = Alege editările și cuvintele cheie pe care le primesc următoarele fotografii
import-tether-next-photos-ellipsis = Fotografii următoare…
import-tether-end-session = Încheie sesiunea
import-tether-live-view-of = Vizualizare live de la { $model }
import-tether-close-live-view = Închide vizualizarea live

# Stacks in the import view: new photos that look similar are shown as one photo
# until the user opens them. "Decided" groups have a choice for each photo.
import-stacks-toggle = Grupează fotografii similare
import-stacks-toggle-hint = Afișează fotografiile noi care arată la fel ca una singură. Toate se importă, dacă nu decizi altfel
import-groups-decided = { $groups ->
    [one] { $groups } grup, { $decided } decis
    [few] { $groups } grupuri, { $decided } decise
   *[other] { $groups } de grupuri, { $decided } decise
}
import-groups-review = Verifică grupurile…
import-groups-review-hint = Compară fotografiile noi similare una lângă alta și alege pe care să le imporți
# Short labels on a small photo.
import-stack-identical = Fișiere identice
import-stack-burst = Rafală · { $seconds } s
import-stack-same-time = Aceeași oră
import-stack-similar = Similare
# The same for the title of an open stack.
import-stack-title-identical = { $count ->
    [one] { $count } fișier identic
    [few] { $count } fișiere identice
   *[other] { $count } de fișiere identice
}
import-stack-title-burst = { $count ->
    [one] Rafală · { $count } fotografie în { $seconds } s
    [few] Rafală · { $count } fotografii în { $seconds } s
   *[other] Rafală · { $count } de fotografii în { $seconds } s
}
import-stack-title-same-time = { $count ->
    [one] { $count } fotografie similară cu aceeași oră
    [few] { $count } fotografii similare cu aceeași oră
   *[other] { $count } de fotografii similare cu aceeași oră
}
import-stack-title-similar = { $count ->
    [one] { $count } fotografie similară
    [few] { $count } fotografii similare
   *[other] { $count } de fotografii similare
}
# How many photos of a stack are imported.
import-stack-imported = { $imported } din { $count }
import-stack-library = { $count } similare în bibliotecă
import-stack-open-hint = Fă clic pentru a le afișa pe toate
import-stack-close-hint = Fă clic pentru a le ascunde din nou
import-stack-compare = Compară…
import-stack-compare-hint = Compară aceste fotografii una lângă alta (bara de spațiu)
import-stack-keep-all = Păstrează toate
import-stack-keep-all-hint = Importă-le pe toate, inclusiv fișierele identice, și nu le mai găsi grupate din nou
import-stack-collapse = Restrânge
import-stack-collapse-hint = Afișează-le din nou ca o singură stivă (Esc)

# Comparing the photos of a group with the best one so far. The best photo is on
# the left, and the photo to decide about is on the right.
import-group-best = Cea mai bună până acum
import-group-number = Grupul { $number } din { $total }
import-group-counts = { $kept } păstrate · { $skipped } omise · { $undecided } nedecise
import-group-previous-hint = Grupul anterior (tasta săgeată sus)
import-group-next-hint = Grupul următor (tasta săgeată jos)
import-group-skip = Omite
import-group-skip-text = Nu importa fotografia din dreapta
import-group-skip-hint = Fișierul rămâne unde este
import-group-keep = Păstrează
import-group-keep-text = Importă ambele și nu le mai găsi grupate din nou
import-group-keep-hint = Fotografiile fără decizie se importă și ele, dar Biblioteca le găsește din nou
import-group-better = Mai bună
import-group-better-text = Compară celelalte cu fotografia din dreapta
import-group-better-hint = Devine cea mai bună fotografie până acum. Tu decizi mai târziu despre cea anterioară
import-group-undecided = Nedecisă
import-group-skip-rest = Omite restul
import-group-skip-rest-hint = Importă doar cea mai bună fotografie din acest grup și pe cele pe care le-ai păstrat
import-group-keep-rest = Păstrează restul
import-group-keep-rest-hint = Păstrează toate fotografiile acestui grup despre care nu ai decis
import-group-undo = Anulează
import-group-undo-hint = Revino asupra ultimei decizii (Ctrl+Z sau Cmd+Z pe Mac)
# A button with the key that does the same, like "Skip (X)".
import-group-with-key = { $action } ({ $key })
# The title of a photo that is clearly sharper than others of its group.
import-group-sharpest = { $title } · Mai clară
import-sharpest-hint = Mult mai clară decât alte fotografii din acest grup. Verifică tu fețele, pentru că și un fundal clar contează
import-group-identical-hint = Doar unul dintre aceste fișiere se importă, dacă nu păstrezi mai multe
import-groups-all-decided = Ai decis despre toate grupurile

# Develop shell: the tool tabs beside the photo. Widget and scroll identities
# use the stable DevelopTab key, never these labels.
develop-tab-looks = Look-uri
develop-tab-light = Lumină
develop-tab-color = Culoare
develop-tab-detail = Detalii
develop-tab-mask = Mască
develop-tab-lens = Obiectiv
develop-tab-crop = Decupare
develop-tab-history = Istoric
develop-tab-looks-help = Profil de cameră, look-uri și preseturi
develop-tab-light-help = Expunere, contrast și curbe
develop-tab-color-help = Balans de alb, saturație, alb și negru, culori individuale și etalonare de culoare
develop-tab-detail-help = Ascuțire, reducerea zgomotului, piele netedă, vignetă și granulație
develop-tab-mask-help = Opacitate, mod de îmbinare și zona stratului selectat
develop-tab-lens-help = Corectează distorsiunea, franjurile de culoare și colțurile întunecate
develop-tab-crop-help = Decupează, îndreaptă, corectează perspectiva, rotește sau oglindește fotografia
develop-tab-history-photo-help = Instantanee, pași de editare și informații despre fotografie

# Develop photo info, in the History tab. The values are raw data: filenames, camera and lens
# metadata, coordinates, and dimensions stay verbatim.
develop-info-title = Info
develop-info-file = Fișier
develop-info-format = Format
develop-info-size = Dimensiune
develop-info-cropped = Decupată
develop-info-hdr = HDR
# { $stops } is the raw number of stops, formatted by the app.
develop-info-hdr-value = Lumini cu până la { $stops } trepte peste alb
develop-info-taken = Capturată
develop-info-camera = Cameră
develop-info-lens = Obiectiv
develop-info-focal-length = Distanță focală
develop-info-aperture = Diafragmă
develop-info-iso = ISO
develop-info-shutter = Obturator
develop-info-location = Locație
develop-info-focus-area = Zonă de focalizare
develop-info-focus-distance = Distanță de focalizare

# Develop history panel chrome.
develop-history-snapshot-name-hint = Numele instantaneului
develop-history-new-snapshot = Instantaneu nou
develop-history-rename-snapshot = Redenumește instantaneul
develop-history-snapshots-section = Instantanee
develop-history-steps-section = Pași

# Develop history step descriptors. Services deliver presentation-neutral
# descriptors, and these complete messages format them. Snapshot names, author
# names, look names, and layer names are raw values and stay verbatim in their
# arguments. Summaries take each part as a complete message in a named
# argument, so translations can reorder them.
develop-history-unedited = Needitată
develop-history-first-edits = Primele editări
develop-history-back = Înapoi la un pas anterior
develop-history-one-part = { $part }
develop-history-two-parts = { $first }, { $second }
develop-history-count = { $count ->
    [one] { $count } schimbare
    [few] { $count } schimbări
   *[other] { $count } de schimbări
}
develop-history-author = { $author }: { $step }
develop-history-part-camera-profile = Profil de cameră
develop-history-part-ai-noise-removal = Reducere a zgomotului cu AI
develop-history-part-repair = Reparare
develop-history-part-lens-correction = Corecție de obiectiv
develop-history-part-crop = Decupare
# { $kind } is a stable select key of the adjustment group, not display text.
# Shared with the adjustments panels through the same stable mapping.
develop-adjustment-name = { $kind ->
    [noise-reduction] Reducere a zgomotului
    [skin] Piele
    [white-balance] Balans de alb
    [light] Lumină
    [curves] Curbe
    [mixer] Mixer de culori
    [black-white] Alb și negru
    [color] Culoare
    [grading] Etalonare de culoare
    [sharpening] Ascuțire
    [vignette] Vignetă
   *[grain] Granulație
}
# { $slider } is a stable select key of the light slider, not display text.
develop-light-slider-name = { $slider ->
    [exposure] Expunere
    [brightness] Luminozitate
    [contrast] Contrast
    [highlights] Lumini
    [shadows] Umbre
    [whites] Albi
   *[blacks] Negri
}
# { $name } is the raw look name.
develop-history-part-look = Look „{ $name }”
develop-history-part-no-look = Fără look
# { $name } is the raw layer name.
develop-history-part-layer-added-one = Adaugă „{ $name }”
develop-history-part-layer-added-count = { $count ->
    [one] Adaugă { $count } strat
    [few] Adaugă { $count } straturi
   *[other] Adaugă { $count } de straturi
}
develop-history-part-layer-removed-one = Șterge „{ $name }”
develop-history-part-layer-removed-count = { $count ->
    [one] Șterge { $count } strat
    [few] Șterge { $count } straturi
   *[other] Șterge { $count } de straturi
}
develop-history-part-layers-changed = Straturi
develop-history-part-layer-one = Strat „{ $name }”
develop-history-part-layer-order = Ordinea straturilor

# Develop editor shell: dock titles, the variant selector, and statuses.
# Variant numbers, missing add-on names, and diagnostics are raw values and
# stay verbatim in their arguments. Mixer colors use stable select keys.
develop-dock-layers = Straturi
develop-variant-original = Original
develop-variant-copy = Copie { $number }
develop-variant-new-copy = Copie virtuală nouă
develop-variant-new-copy-hint = Editează aceeași fotografie în alt mod. Fișierul nu se copiază
develop-status-variant-created = S-a creat copia virtuală { $number }
develop-error-variant-create = Nu s-a putut crea copia virtuală: { $technical-details }
# { $kind } is a stable select key, not display text; { $number } is the raw
# variant number, supplied for both branches. The status keeps only these
# stable values, so it rerenders after a language change.
develop-status-variant-shown = { $kind ->
    [original] Afișat: Original
   *[copy] Afișat: Copie { $number }
}
develop-error-variant-open = Nu s-a putut deschide copia: { $technical-details }
develop-error-histogram = Nu s-a putut calcula histograma: { $technical-details }
develop-no-photo-open = Nicio fotografie nu este deschisă
develop-background-title = Fundal
develop-background-hint = Modifică întreaga fotografie. Adaugă un strat pentru a modifica o parte din ea.
develop-dust-repair-count = { $count ->
    [one] { $count } reparație
    [few] { $count } reparații
   *[other] { $count } de reparații
}
develop-error-preview-update = Nu s-a putut actualiza previzualizarea: { $technical-details }
develop-error-preview-before-update = Nu s-a putut actualiza previzualizarea „înainte”: { $technical-details }
develop-error-mask-edit = Nu s-a putut edita masca: { $technical-details }
develop-status-no-mixer-color = Nu există nicio culoare de modificat. Fă clic pe ceva mai puțin gri
develop-error-mixer-color-pick = Nu s-a putut alege o culoare din mixer: { $technical-details }
# { $color } is a stable select key of the mixer color, not display text, so
# the whole status is localized.
develop-status-mixer-color-chosen = { $color ->
    [red] Roșu ales în mixerul de culori
    [orange] Portocaliu ales în mixerul de culori
    [yellow] Galben ales în mixerul de culori
    [green] Verde ales în mixerul de culori
    [aqua] Azuriu ales în mixerul de culori
    [blue] Albastru ales în mixerul de culori
    [purple] Violet ales în mixerul de culori
   *[magenta] Magenta ales în mixerul de culori
}
# { $names } are the raw missing add-on names, joined only at render.
develop-missing-add-ons-warning = Această fotografie arată diferit acolo unde a fost editată. Nu pe acest computer: { $names }

# Adjustments panel. Section titles reuse develop-adjustment-name and the seven
# light sliders reuse develop-light-slider-name. Kelvin values, pixel and degree
# units, and the numeric curve readout are raw values and stay verbatim.
develop-wb-pick-gray = Alege gri
develop-wb-pick-gray-hint = Fă clic pe ceva din fotografie care ar trebui să fie gri
develop-wb-kelvin = Kelvin
develop-wb-presets = Preseturi:
# { $preset } is a stable select key of a white-balance preset, not display
# text. { $name } is the raw preset name, shown verbatim by the `other` branch
# so an unknown future preset is never mislabeled as a known one.
develop-wb-preset-name = { $preset ->
    [daylight] Lumina zilei
    [cloudy] Înnorat
    [shade] Umbră
    [tungsten] Tungsten
    [fluorescent] Fluorescent
    [flash] Bliț
   *[other] { $name }
}
develop-wb-temperature = Temperatură
develop-wb-tint = Tentă
# { $channel } is a stable select key of a curve channel. RGB is a technical
# token and stays unchanged in every catalog.
develop-channel-name = { $channel ->
    [rgb] RGB
    [red] Roșu
    [green] Verde
   *[blue] Albastru
}
# { $name } is a complete channel-name message.
develop-channel-edited = { $name } •
develop-curve-remove-point = Elimină punctul
develop-curve-remove-point-hint = Fă clic pe curbă pentru a adăuga sau selecta un punct
develop-mixer-not-used-bw = Nu se folosește la alb și negru
develop-sharpening-amount = Cantitate
develop-sharpening-radius = Rază
develop-sharpening-threshold = Prag
develop-sharpening-hint = Rază: dimensiunea detaliilor. Prag: lasă deoparte zgomotul și zonele netede.
develop-noise-luminance = Luminanță
develop-noise-keep-detail = Păstrează detaliile
develop-noise-color = Culoare
develop-skin-smoothness = Netezime
develop-skin-even-color = Culoare uniformă
develop-skin-keep-pores = Păstrează porii
develop-skin-size = Dimensiune
develop-skin-hint = Pentru un strat care selectează pielea. Culoare uniformă: slăbește zonele roșii. Dimensiune: a celei mai mari neuniformități din fotografie, cam lățimea unui coș.
develop-vignette-amount = Cantitate
develop-vignette-midpoint = Punct median
develop-vignette-roundness = Rotunjime
develop-vignette-feather = Estompare
develop-vignette-hint = Punct median: distanța față de centru. Rotunjime: la stânga e un dreptunghi, la dreapta un cerc. Estompare: cât de moale este marginea.
develop-grain-amount = Cantitate
develop-grain-size = Dimensiune
develop-grain-roughness = Rugozitate
develop-grain-hint = Mărește la 100% ca să o judeci. Imaginile mici o arată mai puțin.
develop-color-vibrance = Vibranță
develop-color-saturation = Saturație
develop-slider-reset-hint = Dublu clic pentru resetare

# Color tools: the color mixer, color grading, and black and white.
# { $color } is a stable select key of a mixer color, not display text.
develop-mixer-color-name = { $color ->
    [red] Roșu
    [orange] Portocaliu
    [yellow] Galben
    [green] Verde
    [aqua] Azuriu
    [blue] Albastru
    [purple] Violet
   *[magenta] Magenta
}
develop-pick-from-photo = Alege din fotografie
develop-mixer-pick-hint = Fă clic pe o culoare din fotografie pentru a o alege aici
develop-mixer-hue = Nuanță
# { $before } and { $after } are stable select keys of the neighboring mixer
# colors. English lowercases the color names here, unlike the standalone labels.
develop-mixer-hue-hint = Stânga: mai mult { $before ->
    [red] roșu
    [orange] portocaliu
    [yellow] galben
    [green] verde
    [aqua] azuriu
    [blue] albastru
    [purple] violet
   *[magenta] magenta
}. Dreapta: mai mult { $after ->
    [red] roșu
    [orange] portocaliu
    [yellow] galben
    [green] verde
    [aqua] azuriu
    [blue] albastru
    [purple] violet
   *[magenta] magenta
}.
develop-mixer-saturation = Saturație
develop-mixer-luminance = Luminanță
# { $tone } is a stable select key of a grading tone, not display text.
develop-tone-name = { $tone ->
    [shadows] Umbre
    [midtones] Tonuri medii
   *[highlights] Lumini
}
develop-grading-wheel-hint = Trage în roată pentru a adăuga o culoare. Dublu clic o elimină
develop-grading-hue = Nuanță
develop-grading-saturation = Saturație
develop-grading-luminance = Luminanță
develop-grading-blending = Îmbinare
develop-grading-balance = Echilibru
develop-grading-hint = Îmbinare: cât de mult se suprapun tonurile. Echilibru: la stânga contează mai multe tonuri ca umbre, la dreapta ca lumini.
develop-bw-remove-color = Elimină culoarea
develop-bw-remove-color-hint = Etalonarea de culoare funcționează în continuare, de exemplu pentru sepia
develop-bw-filter = Filtru
# { $filter } is a stable select key of a black-and-white filter, not display
# text. { $name } is the raw filter name, shown verbatim by the `other` branch
# so an unknown value is never mislabeled as a known filter.
develop-bw-filter-name = { $filter ->
    [none] Niciunul
    [yellow] Galben
    [orange] Portocaliu
    [red] Roșu
    [green] Verde
    [blue] Albastru
   *[other] { $name }
}
develop-bw-filter-custom = Personalizat
develop-bw-filter-hint = Ca un filtru colorat în fața obiectivului

# Hue-range wheel for masks. The degree unit and the color readout are raw.
develop-hue-pick-hint = Fă clic pe o culoare din fotografie pentru a muta intervalul acolo
develop-hue-wheel-hint = Trage intervalul spre alte culori, de marginile lui ca să-l lărgești și de curbele lui ca să alegi cât de saturate sunt culorile.{ "\u000A" }Griul este la mijloc. Fă clic în afară pentru a muta intervalul acolo
develop-hue-hue = Nuanță
develop-hue-width = Lățime
develop-hue-least-saturated = Cel mai puțin saturat
develop-hue-most-saturated = Cel mai saturat
develop-hue-smoothness = Netezime
develop-error-hue-pick = Nu s-a putut alege culoarea: { $technical-details }
develop-status-hue-gray = Acesta este gri. Fă clic pe ceva cu culoare

# Grey picker for the white balance. The RGB percent readout is a raw technical
# value and stays verbatim.
develop-error-grey-pick = Nu s-a putut alege balansul de alb: { $technical-details }
develop-status-grey-too-dark = Prea întunecat ca să se vadă o culoare acolo. Fă clic pe un gri mai deschis
develop-status-grey-too-bright = Prea luminos acolo, așa că culoarea se pierde. Fă clic pe un gri mai închis
develop-status-grey-out-of-range = Această culoare este prea puternică pentru a deveni gri. Balansul de alb este la limită
develop-status-grey-set = Balans de alb setat
develop-grey-hint-too-dark = Prea întunecat
develop-grey-hint-too-bright = Prea luminos
develop-grey-hint-gray = Deja gri
develop-grey-hint-colorful = Prea colorat
develop-grey-hint-click = Fă clic pentru a face gri

# Histogram. The style choices reuse histogram-brightness and the raw RGB token.
develop-histogram-hint = Fă clic pentru a comuta între culori și luminozitate
# { $stops } is the raw number of stops above white.
develop-histogram-hint-hdr = Fă clic pentru a comuta între culori și luminozitate{ "\u000A" }La dreapta liniei luminoase: lumini mai strălucitoare decât albul, până la { $stops ->
    [one] { $stops } treaptă
    [few] { $stops } trepte
   *[other] { $stops } de trepte
}
# { $kind } is a stable select key (shadows/highlights); { $percent } is the raw
# formatted percentage or dash.
develop-histogram-clipping = { $kind ->
    [shadows] Umbre
   *[highlights] Lumini
} { $percent }
develop-histogram-clipping-shadows-hint = Umbre: parte a fotografiei cu detalii pierdute în cel puțin un canal de culoare
develop-histogram-clipping-highlights-hint = Lumini: parte a fotografiei cu detalii pierdute în cel puțin un canal de culoare
develop-histogram-clipping-highlights-hdr-hint = Lumini: parte a fotografiei mai luminoasă decât poate afișa acest ecran

# AI noise removal. The raw fallback problem text goes only through
# technical-details in the localized wrapper.
develop-denoise-toggle = Reducere a zgomotului cu AI
develop-denoise-toggle-hint = Pentru fotografii făcute cu puțină lumină. O rețea neuronală de pe acest computer elimină zgomotul și păstrează detaliile. Fotografia nu este trimisă nicăieri
develop-denoise-amount = Cantitate
# { $percent } is the raw formatted progress percentage.
develop-denoise-progress = Se elimină zgomotul… { $percent }%
develop-error-denoise = Nu s-a putut elimina zgomotul: { $technical-details }
develop-status-denoise-fallback = Zgomot eliminat fără placa grafică, ceea ce este mai lent ({ $technical-details })

# Dodge and burn choices. The stored layer names are raw persisted values and
# are never localized; only the choice labels are.
develop-dodge-burn-title = Dodge and burn
# { $change } is a stable select key (dodge/burn), not display text.
develop-dodge-burn-change = { $change ->
    [dodge] Dodge
   *[burn] Burn
}
develop-dodge-burn-dodge-hint = Face părți ale fotografiei mai luminoase
develop-dodge-burn-burn-hint = Face părți ale fotografiei mai întunecate
develop-dodge-burn-change-label = Schimbare
# { $tones } is a stable select key of the reacting brightness range.
develop-dodge-burn-tones = { $tones ->
    [all] Toate tonurile
    [shadows] Umbre
    [midtones] Tonuri medii
   *[highlights] Lumini
}
develop-dodge-burn-tones-hint = Ce părți reacționează, după luminozitatea lor în fotografia needitată
develop-dodge-burn-hint = Trecu din nou cu pensula peste un loc pentru a-l întări. Alt elimină o parte din efect.

# Color chart camera profiles. The editable default profile name and the made
# profile's name are raw persisted values and stay verbatim. Unknown chart
# diagnostics appear only as technical details.
develop-chart-new-profile = Profil nou dintr-o diagramă de culori…
develop-chart-new-profile-hint = Creează un profil pentru camera ta dintr-o fotografie a unei diagrame de culori cu 24 de patch-uri, precum Calibrite ColorChecker Passport Photo 2
develop-chart-not-found = Nu s-a găsit nicio diagramă de culori. Mută colțurile pe patch-urile ei
develop-error-chart-search = Nu s-a putut căuta diagrama de culori: { $technical-details }
develop-chart-title = Profil dintr-o diagramă de culori
develop-chart-searching = Se caută diagrama…
# { $before } and { $after } are the raw formatted average color differences.
develop-chart-difference = Diferența medie de culoare în această fotografie: { $before } fără și { $after } cu profilul
develop-chart-difference-hint = Măsurată pe cele 24 de patch-uri cu balansul de alb corectat (CIEDE2000). O valoare de aproximativ 1 abia se vede
# { $best } is the raw formatted achievable difference.
develop-chart-cast-warning = ⚠ Balansul de alb al camerei nu se potrivește cu această lumină. Dacă îl setezi în cameră și faci din nou fotografiile, diferența poate fi { $best }
# { $kind } is a stable select key of the chart problem, not display text. The
# four domain branches keep the exact warning messages; `other` is for
# unstructured errors and shows the raw diagnostic as technical details.
develop-chart-problem = { $kind ->
    [not-found] ⚠ Diagrama nu este în acest loc. Mută colțurile pe cele ale celor 24 de patch-uri colorate
    [too-bright] ⚠ Patch-ul alb este prea luminos pentru a fi măsurat. Fă fotografia cu mai puțină expunere
    [too-dark] ⚠ Diagrama este prea întunecată. Fă fotografia cu mai multă expunere
    [unusable] ⚠ Niciun profil nu se potrivește acestor culori. Fă fotografia în lumină uniformă, fără reflexii
   *[other] ⚠ { $technical-details }
}
develop-chart-move-corners = Mută colțurile pe cele ale celor 24 de patch-uri colorate
develop-chart-name = Nume
develop-chart-set-wb = Setează balansul de alb
develop-chart-set-wb-hint = Face patch-urile gri să fie gri în această fotografie
develop-chart-set-exposure = Setează expunerea
develop-chart-set-exposure-hint = Dă patch-urilor gri lumina pe care o reflectă, 18% pentru griul mediu
develop-chart-make-profile = Creează profilul
develop-chart-find-again = Caută din nou
# { $name } is the raw made-profile name.
develop-chart-profile-made = S-a creat profilul „{ $name }”. Îl poți copia la celelalte fotografii în această lumină
# { $kind } is a stable select key of the chart problem, not display text. The
# four domain branches keep "Failed to make the profile: <problem>" exactly;
# `other` shows the raw diagnostic as technical details. This is the status-bar
# operation error, distinct from the canvas warning develop-chart-problem.
develop-error-chart-profile = { $kind ->
    [not-found] Nu s-a putut crea profilul: Diagrama nu este în acest loc. Mută colțurile pe cele ale celor 24 de patch-uri colorate
    [too-bright] Nu s-a putut crea profilul: Patch-ul alb este prea luminos pentru a fi măsurat. Fă fotografia cu mai puțină expunere
    [too-dark] Nu s-a putut crea profilul: Diagrama este prea întunecată. Fă fotografia cu mai multă expunere
    [unusable] Nu s-a putut crea profilul: Niciun profil nu se potrivește acestor culori. Fă fotografia în lumină uniformă, fără reflexii
   *[other] Nu s-a putut crea profilul: { $technical-details }
}
# Raw fallback when a non-chart ServiceError has no shared structured mapping.
develop-error-chart-profile-fallback = Nu s-a putut crea profilul: { $technical-details }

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
    [neutral] Neutru
    [flat] Plat
    [linear] Liniar
    [embedded] Din fotografie
   *[file] { $name }
}
develop-profile-hint = { $profile ->
    [standard] Culorile și contrastul care se potrivesc camerei
    [neutral] Mai puțin contrast, cu mai multe detalii în zonele întunecate și luminoase
    [flat] Puțin contrast, ca punct de plecare pentru editările tale
    [linear] Lumina așa cum a fost măsurată, care pare întunecată
    [embedded] Profilul pe care l-a stocat camera sau altă aplicație
   *[file] Un profil importat
}
# { $camera-kind } is "known" with the raw camera name in { $camera }, or "any".
develop-profile-imported-hint = { $camera-kind ->
    [known] Un profil importat pentru { $camera }
   *[any] Un profil importat pentru orice cameră
}

# Copy, paste, reset, and profile choice in the Develop toolbar and the Library
# edits menu. RAW is a technical token.
develop-copy-edits = Copiază editările
develop-copy-edits-hint = Copiază ajustările, look-ul și profilul de cameră al acestei fotografii. Nu straturile, decuparea, corecția de obiectiv și reparațiile ei
develop-paste-edits = Lipește editările
develop-paste-edits-hint = Folosește ajustările copiate pentru această fotografie
develop-paste-edits-disabled-hint = Copiază mai întâi editările altei fotografii
develop-paste-edits-hint-selection = Folosește editările copiate pentru toate fotografiile selectate
develop-paste-edits-disabled-hint-selection = Copiază mai întâi editările unei fotografii
develop-paste-repairs = Lipește reparațiile
develop-use-preset-menu = Folosește preset
develop-reset-edits = Resetează editările…
develop-camera-profile-menu = Profil de cameră
develop-camera-profile-disabled-hint = Doar fotografiile RAW au profil de cameră
# { $count } is the numeric number of copied settings.
develop-status-copied-settings = { $count ->
    [one] S-a copiat { $count } setare
    [few] S-au copiat { $count } setări
   *[other] S-au copiat { $count } de setări
}
develop-status-nothing-to-copy = Această fotografie nu are ajustări de copiat
develop-error-copy-edits = Nu s-au putut copia ajustările: { $technical-details }
develop-status-nothing-to-paste = Nimic de lipit. Copiază mai întâi editările unei fotografii
develop-error-change-edits = Nu s-au putut modifica editările: { $technical-details }
# { $count } is the numeric number of photos being checked.
develop-status-checking-profile = Se verifică profilul de cameră pentru { $count ->
    [one] { $count } fotografie
    [few] { $count } fotografii
   *[other] { $count } de fotografii
}…
develop-error-check-profile = Nu s-a putut verifica profilul de cameră: { $technical-details }

# The result of a change of edits, mapped from the owned PendingOperation
# descriptor in edit_presets.rs. { $changed }, { $unfit }, and { $failed } are
# numeric arguments with their own plurals; { $unfit-kind } and { $failed-kind }
# are stable select keys ("zero"/"nonzero") that include or omit the complete
# clauses. { $settings } is the numeric number of pasted settings; { $name } is
# the raw camera-profile or preset name.
develop-status-pasted = { $settings ->
    [one] S-a lipit { $settings } setare
    [few] S-au lipit { $settings } setări
   *[other] S-au lipit { $settings } de setări
} în { $changed ->
    [one] { $changed } fotografie
    [few] { $changed } fotografii
   *[other] { $changed } de fotografii
}{ $unfit-kind ->
    [zero] { "" }
   *[nonzero] { ". " }{ $unfit ->
        [one] { $unfit } fotografie nu poate folosi profilul de cameră
        [few] { $unfit } fotografii nu pot folosi profilul de cameră
       *[other] { $unfit } de fotografii nu pot folosi profilul de cameră
    }
}{ $failed-kind ->
    [zero] { "" }
   *[nonzero] { ". " }{ $failed ->
        [one] { $failed } fotografie a eșuat
        [few] { $failed } fotografii au eșuat
       *[other] { $failed } de fotografii au eșuat
    }
}
develop-status-profile-used = S-a folosit profilul de cameră „{ $name }” pentru { $changed ->
    [one] { $changed } fotografie
    [few] { $changed } fotografii
   *[other] { $changed } de fotografii
}{ $unfit-kind ->
    [zero] { "" }
   *[nonzero] { ". " }{ $unfit ->
        [one] { $unfit } fotografie nu poate folosi profilul de cameră
        [few] { $unfit } fotografii nu pot folosi profilul de cameră
       *[other] { $unfit } de fotografii nu pot folosi profilul de cameră
    }
}{ $failed-kind ->
    [zero] { "" }
   *[nonzero] { ". " }{ $failed ->
        [one] { $failed } fotografie a eșuat
        [few] { $failed } fotografii au eșuat
       *[other] { $failed } de fotografii au eșuat
    }
}
develop-status-preset-used = S-a folosit „{ $name }” pentru { $changed ->
    [one] { $changed } fotografie
    [few] { $changed } fotografii
   *[other] { $changed } de fotografii
}{ $unfit-kind ->
    [zero] { "" }
   *[nonzero] { ". " }{ $unfit ->
        [one] { $unfit } fotografie nu poate folosi profilul de cameră
        [few] { $unfit } fotografii nu pot folosi profilul de cameră
       *[other] { $unfit } de fotografii nu pot folosi profilul de cameră
    }
}{ $failed-kind ->
    [zero] { "" }
   *[nonzero] { ". " }{ $failed ->
        [one] { $failed } fotografie a eșuat
        [few] { $failed } fotografii au eșuat
       *[other] { $failed } de fotografii au eșuat
    }
}
develop-status-reset = { $changed ->
    [one] S-a resetat { $changed } fotografie
    [few] S-au resetat { $changed } fotografii
   *[other] S-au resetat { $changed } de fotografii
}{ $unfit-kind ->
    [zero] { "" }
   *[nonzero] { ". " }{ $unfit ->
        [one] { $unfit } fotografie nu poate folosi profilul de cameră
        [few] { $unfit } fotografii nu pot folosi profilul de cameră
       *[other] { $unfit } de fotografii nu pot folosi profilul de cameră
    }
}{ $failed-kind ->
    [zero] { "" }
   *[nonzero] { ". " }{ $failed ->
        [one] { $failed } fotografie a eșuat
        [few] { $failed } fotografii au eșuat
       *[other] { $failed } de fotografii au eșuat
    }
}
# When nothing changed, the operation does not appear. { $unfit-kind } chooses
# between the two bases; the failed clause follows either.
develop-status-nothing-changed = { $unfit-kind ->
    [zero] Nu s-a schimbat nimic. Fotografiile arată deja așa
   *[nonzero] Nu s-a schimbat nimic. { $unfit ->
        [one] { $unfit } fotografie nu poate folosi profilul de cameră
        [few] { $unfit } fotografii nu pot folosi profilul de cameră
       *[other] { $unfit } de fotografii nu pot folosi profilul de cameră
    }
}{ $failed-kind ->
    [zero] { "" }
   *[nonzero] { ". " }{ $failed ->
        [one] { $failed } fotografie a eșuat
        [few] { $failed } fotografii au eșuat
       *[other] { $failed } de fotografii au eșuat
    }
}

# The reset confirmation, with complete title, text, and accept messages.
# { $count } is the numeric number of photos to reset.
develop-reset-question = Resetezi editările pentru { $count ->
    [one] { $count } fotografie
    [few] { $count } fotografii
   *[other] { $count } de fotografii
}?
develop-reset-text = Ajustările, straturile, decuparea și reparațiile sunt eliminate. Istoricul fiecărei fotografii din Editare păstrează editările anterioare.
develop-reset-accept = Resetează editările

# The presets panel and its save and manage dialogs. DialogCancel is shared;
# the action labels are scoped to the Develop dialogs.
develop-presets-title = Preseturi
develop-save-as-preset = Salvează ca preset…
develop-save-as-preset-hint = Salvează ajustările și look-ul pentru alte fotografii
develop-save-as-preset-disabled-hint = Această fotografie nu are ajustări de salvat
develop-rename-or-delete = Redenumește sau șterge…
develop-no-presets = Niciun preset salvat
develop-save-preset-title = Salvează ca preset
develop-preset-name-hint = Nume
develop-preset-replace-warning = Acesta înlocuiește presetul cu același nume
develop-action-save = Salvează
develop-action-replace = Înlocuiește
develop-action-rename = Redenumește
develop-action-delete = Șterge
develop-action-close = Închide
develop-action-import = Importă…
develop-action-export = Exportă…
develop-action-export-all = Exportă tot…
# { $name } is the raw preset name.
develop-status-preset-saved = S-a salvat presetul „{ $name }”
# { $name } is the raw new preset name.
develop-status-preset-renamed = Presetul a fost redenumit în „{ $name }”
develop-status-preset-name-taken = Există deja un preset cu acest nume
develop-error-preset-rename = Nu s-a putut redenumi presetul: { $technical-details }
# { $name } is the raw deleted preset name.
develop-status-preset-deleted = S-a șters presetul „{ $name }”
develop-error-import-presets-save = Nu s-au putut salva preseturile de import: { $technical-details }
develop-error-presets-save = Nu s-au putut salva preseturile: { $technical-details }
# A standalone count label beside a preset name in the manage list, formatted
# immediately for that widget, never embedded in a status sentence.
develop-setting-count = { $count ->
    [one] { $count } setare
    [few] { $count } setări
   *[other] { $count } de setări
}

# The shared manage list of preset_dialog.rs.
develop-manage-empty = Nimic nu este salvat
develop-rename-disabled-hint = Introdu un nume care nu este folosit încă

# Layer templates: the toolbar menu, the dialogs, the reports, and the
# mask-doubt signs. Template names and paths are raw values; raw name lists are
# joined only as raw list values when the status is rendered.
develop-add-layer-template-menu = Adaugă șablon de straturi
develop-templates-menu = Șabloane
develop-templates-menu-hint = Folosește aceleași straturi în mai multe fotografii
develop-no-templates = Niciun șablon încă
develop-save-as-template = Salvează ca șablon…
develop-save-as-template-hint = Salvează straturile cu măștile lor pentru a le folosi în alte fotografii
develop-save-as-template-disabled-hint = Această fotografie nu are straturi
develop-manage-templates = Gestionează șabloanele…
# { $count } is the numeric number of layers the template adds.
develop-template-add-hint = Adaugă { $count ->
    [one] { $count } strat
    [few] { $count } straturi
   *[other] { $count } de straturi
}
# A standalone count label beside a template name in the manage list, formatted
# immediately for that widget, never embedded in a status sentence.
develop-layer-count = { $count ->
    [one] { $count } strat
    [few] { $count } straturi
   *[other] { $count } de straturi
}
# { $doubt } is a stable select key of the mask doubt; the click instruction is
# part of the complete hint message, after the line break.
develop-mask-doubt-hint = { $doubt ->
    [painted] Această mască a fost pictată pentru altă fotografie. Verifică dacă se potrivește
    [found-subject] Acest subiect a fost căutat din nou în fotografie. Verifică dacă este zona potrivită
   *[missing-subject] Nu s-a găsit nimic potrivit în această fotografie, așa că stratul este ascuns. Alege-i zona, apoi afișează stratul
}.{ "\u000A" }Fă clic pentru a elimina acest semn.
# { $added } and { $missing } are numeric; { $missing-kind } and { $check-kind }
# are stable select keys ("zero"/"nonzero") for the complete clauses.
develop-status-layers-added = { $added ->
    [one] S-a adăugat { $added } strat
    [few] S-au adăugat { $added } straturi
   *[other] S-au adăugat { $added } de straturi
}{ $missing-kind ->
    [zero] { "" }
   *[nonzero] { ". " }{ $missing ->
        [one] { $missing } strat fără o zonă potrivită este ascuns
        [few] { $missing } straturi fără o zonă potrivită sunt ascunse
       *[other] { $missing } de straturi fără o zonă potrivită sunt ascunse
    }
}{ $check-kind ->
    [zero] { "" }
   *[nonzero] { ". " }Verifică măștile marcate cu ⚠
}
develop-layer-templates-title = Șabloane de straturi
# { $name } is the raw template name.
develop-status-template-saved = S-a salvat șablonul „{ $name }”
# { $name } is the raw new template name.
develop-status-template-renamed = Șablonul a fost redenumit în „{ $name }”
# { $name } is the raw deleted template name.
develop-status-template-deleted = S-a șters șablonul „{ $name }”
develop-status-no-layers-to-save = Nu există straturi de salvat
develop-error-template-save = Nu s-a putut salva șablonul: { $technical-details }
develop-error-templates-save = Nu s-au putut salva șabloanele: { $technical-details }
develop-error-templates-import = Nu s-au putut importa șabloanele de straturi: { $technical-details }
# { $count } is the numeric number of imported templates; { $path } is the raw
# path; { $renamed-kind } and { $mask-check-kind } are stable select keys;
# { $names } are the raw final template names, joined only at render.
develop-status-templates-imported = { $count ->
    [one] S-a importat { $count } șablon
    [few] S-au importat { $count } șabloane
   *[other] S-au importat { $count } de șabloane
} din { $path }{ $renamed-kind ->
    [zero] { "" }
   *[nonzero] { ". " }Conflictele au fost redenumite; numele finale: { $names }
}{ $mask-check-kind ->
    [zero] { "" }
   *[nonzero] { ". " }Verifică măștile marcate cu ⚠ după aplicare
}
develop-status-template-gone = Un șablon nu mai este salvat
# { $count } is the numeric number of exported templates; { $path } is raw.
develop-status-templates-exported = { $count ->
    [one] S-a exportat { $count } șablon
    [few] S-au exportat { $count } șabloane
   *[other] S-au exportat { $count } de șabloane
} în { $path }
develop-error-templates-export = Nu s-au putut exporta șabloanele de straturi: { $technical-details }
# { $name } is the raw template name.
develop-status-adding-template = Se adaugă „{ $name }”…
# { $name } is the raw template name; { $count } is the numeric photo count.
develop-status-adding-template-to = Se adaugă „{ $name }” la { $count ->
    [one] { $count } fotografie
    [few] { $count } fotografii
   *[other] { $count } de fotografii
}…
develop-error-add-layers = Nu s-au putut adăuga straturile: { $technical-details }
# { $changed }, { $check }, and { $failed } are numeric; { $check-kind } and
# { $failed-kind } are stable select keys ("zero"/"nonzero").
develop-status-templates-added = S-au adăugat straturi la { $changed ->
    [one] { $changed } fotografie
    [few] { $changed } fotografii
   *[other] { $changed } de fotografii
}{ $check-kind ->
    [zero] { "" }
   *[nonzero] { ". " }Verifică măștile pentru { $check ->
        [one] { $check } fotografie
        [few] { $check } fotografii
       *[other] { $check } de fotografii
    } din Editare, marcate cu ⚠
}{ $failed-kind ->
    [zero] { "" }
   *[nonzero] { ". " }{ $failed ->
        [one] { $failed } fotografie a eșuat
        [few] { $failed } fotografii au eșuat
       *[other] { $failed } de fotografii au eșuat
    }
}
# The app-supplied filter name of the native template file dialogs. The default
# filename payloads stay unchanged raw values.
develop-template-file-filter = Șabloane de straturi
develop-save-template-title = Salvează straturile ca șablon
develop-template-name-hint = Nume, de exemplu Portrait
# { $count } is the raw numeric number of selected layers.
develop-template-only-selected = Doar cele selectate ({ $count })
# { $count } is the raw numeric number of all layers.
develop-template-whole-stack = Toată stiva ({ $count })
develop-template-masks-note = Măștile se salvează și ele. Subiectele, persoanele și cerul sunt căutate din nou în fiecare fotografie.
develop-template-replace-warning = Acesta înlocuiește șablonul cu același nume
# The lens panel. Lens names, camera names, and diagnostics are raw values and
# stay verbatim. Unit suffixes (" mm", "f/…") and the numeric slider formats
# stay raw, like the other Develop units. The *-kind arguments are stable
# select keys, so each text is one complete message whose branches a
# translation can reword.
develop-lens-correct = Corectează obiectivul
develop-lens-correct-hint = Dezactivează pentru a compara. Setările se păstrează.
develop-lens-profile-title = Profil
develop-lens-manual-title = Manual
develop-lens-reset = Resetează
develop-lens-fringes-title = Franjuri la margini luminoase
develop-lens-zoom-hint = Mărește la 100% pentru a evalua corectura.
develop-lens-applies-hint = Se aplică pe toată fotografia, înainte de toate straturile.
# Slider labels shared by the manual group and the profile amounts.
develop-lens-distortion = Distorsiune
develop-lens-corners = Colțuri
develop-lens-red-cyan = Roșu / Cyan
develop-lens-blue-yellow = Albastru / Galben
develop-lens-purple = Mov
develop-lens-green = Verde
develop-lens-use-profile = Folosește profilul de obiectiv
develop-lens-use-profile-hint = Din Lensfun, dintr-un profil XML importat sau din fotografie
develop-lens-choose = Alege obiectivul…
# The hover text of the Import… button (develop-action-import).
develop-lens-import-hint = Importă profiluri de obiectiv Lensfun XML sau XML.GZ
develop-lens-source-database = Bază de date
develop-lens-source-database-hint = Din Lensfun sau dintr-un profil importat de tine
develop-lens-source-embedded = Din fotografie
# Also the weak text below an embedded profile; same words, one message.
develop-lens-source-embedded-hint = Stocat în fotografie de către cameră
# { $name } is the raw detected lens name.
develop-lens-found = Găsit: { $name }
develop-lens-photo-contains-profile = Fotografia conține un profil.
# { $stored-kind } is "known" with the raw stored lens name in { $lens }, or
# "unknown" without one.
develop-lens-not-found = { $stored-kind ->
    [known] Negăsit cu siguranță: { $lens }
   *[unknown] Fotografia nu conține numele obiectivului.
}
develop-lens-finished-photo-hint = Multe camere corectează deja fotografiile finite. Verifică mai întâi liniile drepte.
develop-lens-search-hint = Caută, de exemplu: 24-70 2.8
# { $source } is a stable select key ("imported"/"lensfun"); { $name } is the
# raw lens name, shown verbatim by both branches.
develop-lens-choice-name = { $source ->
    [imported] { $name } (importat)
   *[lensfun] { $name }
}
# { $found-kind } is a stable select key ("none"/"some"/"capped"); { $count }
# and { $shown } are numeric.
develop-lens-search-count = { $found-kind ->
    [none] Niciun obiectiv găsit
    [some] { $count } găsite
   *[capped] { $shown } din { $count } afișate
}
develop-lens-focal-length-hint = Distanță focală
develop-lens-aperture-hint = Diafragmă. Necesară pentru corectarea colțurilor întunecate
# { $profile-kind } is a stable select key ("embedded"/"database").
develop-lens-amount-missing-hint = { $profile-kind ->
    [embedded] Fotografia nu conține asta sau nu într-o formă cunoscută
   *[database] Nemăsurat pentru acest obiectiv
}
develop-lens-remove-fringes = Elimină franjurile de culoare
develop-error-lens-correction = Această corecție de obiectiv nu poate fi folosită: { $technical-details }
develop-status-lens-profile-unusable = Acest profil de obiectiv nu poate fi folosit pentru această fotografie
develop-error-lens-profiles-import = Nu s-au putut importa profilurile de obiectiv: { $technical-details }
# The app-supplied filter name of the native lens-profile file dialog.
develop-lens-file-filter = Profiluri Lensfun XML
develop-status-lens-profile-already-imported = Acest fișier de profil de obiectiv este deja importat
# The structured import report. { $added } and { $more } are numeric;
# { $renamed-shape } is a stable select key ("none"/"one"/"two"/"three"/
# "more") that selects how many raw old/new name pairs the message shows, so
# no renamed list is flattened into an English string. The string literals
# keep the exact spaces and punctuation of the previous status.
develop-status-lens-profiles-imported = Import finalizat: { $added ->
    [one] { $added } intrare de profil de obiectiv
    [few] { $added } intrări de profil de obiectiv
   *[other] { $added } de intrări de profil de obiectiv
}{ $renamed-shape ->
    [none] { "" }
    [one] { "; redenumire: " }„{ $old-1 }” → „{ $new-1 }”
    [two] { "; redenumire: " }„{ $old-1 }” → „{ $new-1 }”, „{ $old-2 }” → „{ $new-2 }”
    [three] { "; redenumire: " }„{ $old-1 }” → „{ $new-1 }”, „{ $old-2 }” → „{ $new-2 }”, „{ $old-3 }” → „{ $new-3 }”
   *[more] { "; redenumire: " }„{ $old-1 }” → „{ $new-1 }”, „{ $old-2 }” → „{ $new-2 }”, „{ $old-3 }” → „{ $new-3 }”, și încă { $more }
}

# The look panel. Look and profile names, camera names, and diagnostics are
# raw values and stay verbatim. Camera-profile presentation reuses the shared
# develop-profile-* messages through develop::profile_text.
develop-look-profile-label = Profil de cameră
develop-look-profile-label-hint = Cum lumina măsurată de cameră devine culori
# The raw file diagnostic is identified as technical details.
develop-look-profile-not-used = ⚠ Profilul nu este folosit: { $technical-details }
# { $camera } is the raw camera name.
develop-look-default-for-camera = Folosește pentru fotografii noi de la { $camera }
# { $group } is a stable select key ("color"/"film"/"cinema"/"black-white"/
# "imported") of the look group, never the translated label.
develop-look-group = { $group ->
    [color] Culoare
    [film] Film
    [cinema] Cinema
    [black-white] A/N
   *[imported] Importat
}
develop-look-empty-hint = Importă tabele de culori (.cube) pentru a le folosi aici.
# The hover text of the Import… button (develop-action-import).
develop-look-import-button-hint = Tabele de culori (.cube) și profiluri de cameră (.dcp)
# { $name } is the raw look name; the raw file diagnostic is identified as
# technical details.
develop-look-not-used = ⚠ „{ $name }” nu este folosit: { $technical-details }
develop-look-amount = Intensitate
# The display name of the tile that stands for the photo without a look. The
# functional name of that synthetic look stays unchanged.
develop-look-none = Fără look
# { $look-kind } is "none" or "some" with the raw look name in { $name }.
develop-look-section-title = { $look-kind ->
    [none] Look-uri
   *[some] Look-uri: { $name }
}
develop-look-remove-from-list = Elimină din listă
# { $name } is the raw shown name of the imported file. This text came from a
# Rust line-continuation literal; the whitespace is byte-identical.
develop-look-remove-hint = Elimină „{ $name }” din listă. Fotografiile care îl folosesc rămân la fel, și îl poți importa din nou
develop-error-look-previews = Nu s-au putut afișa look-urile: { $technical-details }
develop-error-look-list-store = Nu s-a putut salva lista de look-uri: { $technical-details }
develop-error-look-import = Nu s-a putut importa look-ul: { $technical-details }
# The structured import status. { $kind } is a stable select key
# ("look"/"profile-camera"/"profile"); { $name } and { $camera } are raw
# values shown verbatim by the branches that use them.
develop-status-look-imported = { $kind ->
    [look] S-a importat look-ul „{ $name }”
    [profile-camera] S-a importat profilul „{ $name }” pentru { $camera }
   *[profile] S-a importat profilul „{ $name }”
}
# The app-supplied filter name of the native look file dialog.
develop-look-file-filter = Look-uri și profiluri de cameră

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
develop-layers-add-menu = + Strat
develop-layers-add-question = Ce zonă ar trebui să modifice?
develop-layers-whole-photo = Toată fotografia
develop-layers-add-menu-hint = Adaugă un strat cu toate ajustările, pentru toată fotografia sau pentru o parte din ea
develop-layers-action-group = Grup
develop-layers-action-duplicate = Duplică
develop-layers-action-ungroup = Desparte
develop-layers-save-as-template = Salvează ca șablon…
# The toolbar button hints, combined with their shortcut by shortcut-hint.
develop-layers-group-hint = Grupează straturile selectate
develop-layers-duplicate-hint = Duplică straturile selectate
develop-layers-delete-hint = Șterge straturile selectate
develop-layers-select-first-hint = Selectează mai întâi un strat
develop-layers-nodes-toggle = Noduri
develop-layers-nodes-toggle-hint = Arată straturile și măștile ca noduri conectate, pentru a muta măști între straturi
# Also the hover text of the background node in the node view.
develop-layers-background-hint = Ajustează toată fotografia
# Also the plain hover text of the eye button in the node view.
develop-layers-show-hide = Arată sau ascunde
# { $collapsed-kind } is a stable select key ("collapsed"/"expanded").
develop-layers-group-visibility-hint = { $collapsed-kind ->
    [collapsed] Arată straturile din acest grup
   *[expanded] Ascunde straturile din acest grup
}
develop-layers-color-tag-hint = Schimbă culoarea
develop-layers-move-down-hint = Mută mai jos
develop-layers-move-up-hint = Mută mai sus
# { $modifiers } is the raw formatted command modifier of the platform. The
# newline is byte-identical to the previous literal.
develop-layers-name-hint = Dublu-clic pentru a redenumi, clic dreapta pentru mai multe.{ "\u000A" }{ $modifiers }+clic și Shift+clic selectează mai multe straturi.
develop-layers-opacity = Opacitate
develop-layers-blend-mode = Mod de îmbinare
# { $count } is the numeric number of layers in the group.
develop-layers-group-count = Grup cu { $count ->
    [one] { $count } strat
    [few] { $count } straturi
   *[other] { $count } de straturi
}
develop-layers-add-for = Adaugă un strat pentru

# The mask section, the mask shape settings, and the brush settings.
develop-layers-add-area-menu = + Zonă
develop-layers-add-area-hint = Adaugă o zonă la masca acestui strat
develop-layers-show-mask = Arată masca
develop-layers-show-mask-hint = Colorează zona mascată în roșu. Straturile fără nicio modificare o arată mereu
develop-layers-whole-photo-mask-note = Stratul modifică toată fotografia.
develop-layers-edit-mask-hint = Editează această mască
develop-layers-remove-hint = Elimină
develop-layers-feather = Estompare
develop-layers-edge-smoothness = Netezimea marginilor
develop-layers-edge-smoothness-hint = Ignoră zgomotul și textura fină din intervalele de luminozitate și culoare
develop-layers-density = Densitate
develop-layers-invert = Inversează
develop-layers-linear-gradient-note = Trage de mânere pe fotografie. Efectul maxim începe de la verde.
develop-layers-radial-gradient-note = Trage de mânere pe fotografie: verde mută, roșu redimensionează, albastru rotește.
develop-layers-brush-paint = Pictează
develop-layers-brush-paint-hint = Adaugă la mască
develop-layers-brush-erase = Șterge
develop-layers-brush-erase-hint = Elimină din mască (sau ține Alt apăsat în timp ce pictezi)
develop-layers-brush-clear = Golește
develop-layers-darkest = Cel mai întunecat
develop-layers-brightest = Cel mai luminos
# Also the smoothness slider of the color range in the area tools.
develop-layers-smoothness = Netezime
# Also the pick label of the color range in the area tools.
develop-layers-pick-from-photo = Alege din fotografie
develop-layers-pick-luminance-hint = Clic pe fotografie pentru a selecta luminozitatea de acolo
# This text came from a Rust line-continuation literal; the whitespace is
# byte-identical to the previous text.
develop-layers-subject-note = Selectat după culoare. Dacă lipsește ceva, desenează alt dreptunghi cu instrumentul Subiect sau pictează cu pensula.
# Also the weak note of the people mask in the people tool.
develop-layers-sky-note = Dacă lipsește ceva sau e prea mult, adaugă o pensulă.
develop-layers-brush-size = Dimensiune
develop-layers-brush-hardness = Duritate
develop-layers-brush-strength = Intensitate
develop-layers-pen-pressure = Presiunea peniței
develop-layers-brush-note = Trage pe fotografie pentru a picta. [ și ] schimbă dimensiunea.

# The area tools: the color range and the canvas note of the active tool.
develop-areas-remove-color-hint = Clic pentru a elimina
develop-areas-pick-color-hint = Clic pe o culoare din fotografie. Shift+clic adaugă altă culoare
develop-areas-tolerance = Toleranță
# { $note } is a stable select key of the canvas note.
develop-canvas-note = { $note ->
    [camera-jpeg] JPEG din cameră
    [before] Înainte
    [guides] Desenează linii de-a lungul marginilor care ar trebui să fie verticale sau orizontale
    [repair] Clic pe o pată sau pe un ochi roșu, sau pictează peste el
    [brush-dodge] Pictează pentru a ilumina. Alt anulează
    [brush-burn] Pictează pentru a întuneca. Alt anulează
    [brush] Pictează. Alt șterge
    [linear] Trage de la efectul maxim până unde se termină
    [radial] Trage de la centru spre margine
    [luminance] Clic pe luminozitate pentru a selecta
    [range-color] Clic pe culoare pentru a selecta. Shift+clic adaugă altă culoare
    [hue] Clic pe o culoare sau alege-o din roata culorilor
    [subject] Desenează un dreptunghi în jurul întregului subiect
    [mixer-color] Clic pe culoarea de schimbat
    [grey] Clic pe ceva care ar trebui să fie gri
   *[color-chart] Mută colțurile pe cele ale celor 24 de eșantioane de culoare
}

# The people tool and the retouch menu. The part and retouch names that are
# stored as layer names stay raw through parts_name and Retouch::name; these
# selects are the display mapping with stable keys.
# { $part } is a stable select key of a person part.
develop-person-part-name = { $part ->
    [person] Persoană întreagă
    [head] Cap
    [hair] Păr
    [clothes] Haine
    [face-skin] Pielea feței
    [body-skin] Pielea corpului
    [eyes] Ochi
    [irises] Irisuri
    [eyebrows] Sprâncene
    [lips] Buze
   *[teeth] Dinți
}
# { $part } is a stable select key of a person part.
develop-person-part-hint = { $part ->
    [person] Cu haine și cu ce ține în mâini
    [head] Păr, față, pălării și ochelari, fără gât
    [hair] și bărbi, dacă sunt lungi
    [clothes] Tot ce poartă
    [face-skin] Fără ochi, sprâncene și gură, de exemplu pentru a o netezi
    [body-skin] Gât, brațe, mâini și picioare
    [eyes] Tot ce este între pleoapele ambilor ochi
    [irises] Partea colorată a ambilor ochi, cu pupilele
    [eyebrows] Ambele sprâncene
    [lips] Fără interiorul gurii
   *[teeth] Interiorul unei guri deschise
}
# Also the "People" menu button of the layers panel.
develop-people-name = Persoane
develop-people-retouch-label = Retuș
develop-people-remove-blemishes = Elimină imperfecțiunile
develop-people-remove-blemishes-hint = Repară coșuri și pete mici pe fețe. Apoi poți schimba fiecare reparație
develop-people-remove-red-eyes = Elimină ochii roșii
develop-people-remove-red-eyes-hint = Închide pupilele care sunt roșii din cauza blitzului
# { $retouch } is a stable select key. The English branches are
# byte-identical to Retouch::name, which stays the stored layer name.
develop-retouch-name = { $retouch ->
    [smooth-skin] Netezește pielea
    [brighten-eyes] Iluminează ochii
   *[whiten-teeth] Albește dinții
}
# { $retouch } is a stable select key, shared with develop-retouch-name. The
# smooth-skin text came from a Rust line-continuation literal; the whitespace
# is byte-identical.
develop-retouch-hint = { $retouch ->
    [smooth-skin] Adaugă un strat care face pielea mai uniformă și îi păstrează porii. Modifică-l în fila Detalii
    [brighten-eyes] Adaugă un strat care face toți ochii mai luminoși și mai clari
   *[whiten-teeth] Adaugă un strat care face dinții mai albi și mai puțin galbeni
}
develop-people-choose = Alege persoane…
develop-people-choose-hint = Găsește din nou persoanele din această fotografie, pentru a selecta doar unele dintre ele
develop-people-everyone = Toată lumea
develop-people-everyone-hint = Selectează aceste părți ale tuturor persoanelor
develop-people-person-hint = Selectează doar această persoană. Clic pe altele pentru a le adăuga
# { $number } is the numeric 1-based index of the portrait.
develop-people-person-number = Persoana { $number }

# The node view. The window title is display-only; the window keeps the
# stable identity salt "Nodes" in node_view.rs.
develop-nodes-title = Noduri
develop-nodes-photo = Fotografie
develop-nodes-look = Look
develop-nodes-result = Rezultat
develop-nodes-mask = Mască
develop-nodes-drag-layer-hint = Trage-l peste alt strat pentru a schimba ordinea
develop-nodes-drag-mask-hint = Trage-o peste alt strat pentru a o folosi acolo. Dacă acela are o mască, se schimbă între ele
# The node summary wrappers take each part as a complete message or raw value
# in a named argument, so translations reorder the parts instead of
# assembling fragments; a single part needs no wrapper.
develop-nodes-summary-two = { $first } · { $second }
develop-nodes-summary-three = { $first } · { $second } · { $third }
# { $count } is the numeric number of layers in the group.
develop-nodes-layer-count = { $count ->
    [one] { $count } strat
    [few] { $count } straturi
   *[other] { $count } de straturi
}
develop-nodes-mask-empty = Goală
# { $shape } is the display name of the first mask component, formatted as a
# complete message; { $count } is the numeric number of the other ones.
develop-nodes-mask-summary = { $shape } + { $count }

# Shared selects of the layers and mask UI. The English branches are
# byte-identical to the previous Debug and literal texts.
# { $mode } is a stable select key of a blend mode.
develop-blend-mode-name = { $mode ->
    [normal] Normal
    [multiply] Înmulțire
    [screen] Ecran
    [overlay] Suprapunere
    [soft-light] Lumină soft
    [hard-light] Lumină puternică
    [color] Culoare
    [luminosity] Luminozitate
    [hue] Nuanță
    [saturation] Saturație
    [difference] Diferență
    [lighter-color] Culoare mai deschisă
   *[darker-color] Culoare mai închisă
}
# { $combine } is a stable select key of a mask combine mode.
develop-mask-combine-name = { $combine ->
    [add] Adaugă
    [subtract] Scade
   *[intersect] Intersectează
}
# { $shape } is a stable select key of a mask shape or area tool; { $parts }
# is the display name of the people parts, formatted as a complete message
# and used only by the people branch. The English branches are byte-identical
# to shape_name, which stays the stored functional name.
develop-mask-shape-name = { $shape ->
    [linear-gradient] Gradient liniar
    [radial-gradient] Gradient radial
    [brightness-range] Interval de luminozitate
    [color-range] Interval de culoare
    [color-wheel] Roata culorilor
    [brush] Pensulă
    [subject] Subiect
    [people] { $parts }
    [sky] Cer
    [ai-subject] Subiect AI
   *[ai-sky] Cer AI
}

# Statuses of the layers, areas, people, and nodes. Counts are numeric
# arguments with plurals or stable select keys; names are raw values.
# { $count } is the numeric number of deleted layers.
develop-status-layers-deleted = Ștergere: { $count ->
    [one] { $count } strat
    [few] { $count } straturi
   *[other] { $count } de straturi
}
# { $count } is the numeric number of duplicated layers.
develop-status-layers-duplicated = Duplicare: { $count ->
    [one] { $count } strat
    [few] { $count } straturi
   *[other] { $count } de straturi
}
# { $count } is the numeric number of grouped layers.
develop-status-layers-grouped = Grupare: { $count ->
    [one] { $count } strat
    [few] { $count } straturi
   *[other] { $count } de straturi
}
develop-status-group-dissolved = Grup dizolvat
# { $name } is the raw name of the added layer.
develop-status-layer-added = Strat adăugat: { $name }
develop-status-looking-for-subject = Se caută subiectul…
develop-status-subject-selected = Subiect selectat. Îmbunătățește-l cu mai multe dreptunghiuri sau cu pensula
develop-status-looking-for-sky = Se caută cerul…
develop-status-sky-selected = Cer selectat. Îmbunătățește-l cu pensula
# Also the label while the people mask searches in the people tool.
develop-status-looking-for-people = Se caută persoane…
# { $found-kind } is a stable select key ("none"/"one"/"many"); { $count } is
# the numeric number of faces and is used only by the many branch.
develop-status-faces-found = { $found-kind ->
    [none] Nu s-a găsit nicio față
    [one] S-a găsit o față
   *[many] Fețe găsite: { $count }
}
develop-status-no-face-found = Nu s-a găsit nicio față. Verifică dacă sunt selectate lucrurile potrivite
# { $name } is the raw stored name of the selected parts.
develop-status-parts-selected = Selectate: { $name }. Alege mai multe părți în dreapta
# { $moved-kind } is a stable select key ("exchanged"/"moved").
develop-status-mask-moved = { $moved-kind ->
    [exchanged] S-au schimbat măștile ambelor straturi
   *[moved] Masca a fost mutată la celălalt strat
}

# Errors of the layers, areas, people, and nodes. Structured service and task
# errors map at the app boundary; unmapped diagnostics stay raw technical
# details after the colon, byte-identical to the old contexts.
develop-error-layers-delete = Nu s-au putut șterge straturile: { $technical-details }
develop-error-layers-duplicate = Nu s-au putut duplica straturile: { $technical-details }
develop-error-layers-toggle = Nu s-a putut schimba vizibilitatea straturilor: { $technical-details }
develop-error-layers-group = Nu s-au putut grupa straturile: { $technical-details }
develop-error-layers-ungroup = Nu s-a putut anula gruparea: { $technical-details }
# Shared by the layers panel and the node view.
develop-error-layer-toggle = Nu s-a putut schimba vizibilitatea stratului: { $technical-details }
# Shared by the layers panel and the node view.
develop-error-layer-move = Nu s-a putut muta stratul: { $technical-details }
develop-error-layer-color-tag = Nu s-a putut seta eticheta de culoare: { $technical-details }
develop-error-layer-thumbnail = Nu s-a putut genera miniatura stratului: { $technical-details }
develop-error-layer-rename = Nu s-a putut redenumi stratul: { $technical-details }
develop-error-layer-opacity = Nu s-a putut seta opacitatea: { $technical-details }
develop-error-layer-blend-mode = Nu s-a putut seta modul de îmbinare: { $technical-details }
develop-error-layer-adjustments = Nu s-au putut schimba ajustările: { $technical-details }
develop-error-mask-combine = Nu s-a putut seta modul de combinare: { $technical-details }
develop-error-mask-remove = Nu s-a putut elimina masca: { $technical-details }
develop-error-mask-feather = Nu s-a putut seta estomparea: { $technical-details }
develop-error-mask-edge-smoothness = Nu s-a putut seta netezimea marginilor: { $technical-details }
develop-error-mask-density = Nu s-a putut seta densitatea: { $technical-details }
develop-error-mask-invert = Nu s-a putut inversa masca: { $technical-details }
# Shared by the layers panel, the area tools, and the people tool.
develop-error-mask-change = Nu s-a putut modifica masca: { $technical-details }
develop-error-mask-clear-strokes = Nu s-au putut șterge trăsăturile de pensulă: { $technical-details }
develop-error-mask-add = Nu s-a putut adăuga masca: { $technical-details }
develop-error-layer-add = Nu s-a putut adăuga stratul: { $technical-details }
develop-error-range-color-pick = Nu s-a putut alege o culoare de interval: { $technical-details }
# Shared by the area tools and the people tool.
develop-error-nothing-selected = Nimic selectat: { $technical-details }
develop-error-nothing-changed = Nimic schimbat: { $technical-details }
develop-error-mask-move = Nu s-a putut muta masca: { $technical-details }

# The crop tool. Fixed ratio names are raw numeric readouts in Rust
# ("{long} : {short}"), so only the worded ones are catalog messages.
develop-crop-ratio-label = Raport
develop-crop-ratio-free = Liber
develop-crop-ratio-original = Original
develop-crop-swap = Schimbă
develop-crop-swap-hint = Schimbă lățimea cu înălțimea
develop-crop-straighten = Îndreaptă
develop-crop-perspective-vertical = Vertical
develop-crop-perspective-horizontal = Orizontal
# The turn buttons keep their icons in the catalog message, so Rust does not
# assemble the icon and the word from fragments.
develop-crop-turn-left = ⟲ Stânga
develop-crop-turn-left-hint = Rotește cu 90° în sens antiorar
develop-crop-turn-right = ⟳ Dreapta
develop-crop-turn-right-hint = Rotește cu 90° în sens orar
develop-crop-flip = Oglindă
develop-crop-flip-hint = Schimbă stânga cu dreapta
develop-crop-reset = Resetează
develop-crop-reset-hint = Arată toată fotografia așa cum a fost făcută
# Shared by the crop and the repair tool.
develop-done = Gata
develop-crop-done-hint = Închide instrumentul de decupare (Enter)
develop-crop-straighten-by-lines = Îndreaptă după linii
# { $upright } is a stable select key ("level"/"vertical"/"full"). The hints
# are complete messages: the previous ", by lines that are found in it" suffix
# is part of each branch, not assembled in Rust.
develop-crop-upright-name = { $upright ->
    [level] Nivelare
    [vertical] Vertical
   *[full] Complet
}
develop-crop-upright-hint = { $upright ->
    [level] Doar rotește fotografia, după liniile găsite în ea
    [vertical] Fă pereții și alte linii verticale paralele, după liniile găsite în ea
   *[full] Fă liniile verticale și orizontale paralele, după liniile găsite în ea
}
develop-crop-draw-lines = Desenează linii
# The previous Rust line-continuation literal is byte-identical here.
develop-crop-draw-lines-hint = Desenează de-a lungul marginilor care ar trebui să fie verticale sau orizontale. O linie rotește fotografia. Două de același fel corectează și perspectiva
develop-crop-remove-lines = Elimină liniile
develop-crop-remove-lines-hint = Fotografia rămâne la fel
develop-status-crop-line-too-strong = Această linie ar necesita o corecție prea puternică
develop-status-looking-for-lines = Se caută linii…
develop-status-photo-straightened = Fotografie îndreptată

# The repair tool.
develop-error-repairs-place = Nu s-au putut plasa reparațiile: { $technical-details }
develop-error-repair-move = Nu s-a putut muta reparația: { $technical-details }
develop-error-repair-source-move = Nu s-a putut muta sursa: { $technical-details }
develop-error-nothing-repaired = Nimic reparat: { $technical-details }
develop-error-repair-delete = Nu s-a putut șterge reparația: { $technical-details }
develop-status-repair-deleted = Reparație ștearsă
develop-error-repair-change = Nu s-a putut modifica reparația: { $technical-details }
# { $number } is the raw 1-based index of the selected repair, { $count } the
# raw total number of repairs.
develop-repair-selected = Reparația { $number } din { $count }
develop-repair-new = Reparații noi
# { $kind } is a stable select key ("heal"/"clone"/"red-eye").
develop-repair-kind-name = { $kind ->
    [heal] Vindecare
    [clone] Clonare
   *[red-eye] Ochi roșu
}
develop-repair-kind-hint = { $kind ->
    [heal] Folosește structura altei părți, cu culoarea și luminozitatea din jurul petei
    [clone] Copiază altă parte așa cum este
   *[red-eye] Închide o pupilă roșie. Restul din cerc rămâne neschimbat
}
develop-repair-size = Dimensiune
develop-repair-softness = Finețe
develop-repair-other-source = Altă sursă
develop-repair-other-source-hint = Folosește altă parte a fotografiei. Poți și trage de cercul alb
# Combined with its shortcut by shortcut-hint, like the toolbar hints.
develop-repair-delete-hint = Șterge această reparație
develop-repair-delete-all = Șterge tot
develop-error-repairs-delete = Nu s-au putut șterge reparațiile: { $technical-details }
# { $count } is the raw number of deleted repairs. The previous English used
# the plural for every count, also for one; that output stays byte-identical.
develop-status-repairs-deleted = Reparații șterse: { $count }
develop-repair-note = Reparațiile modifică fotografia sub toate straturile și ajustările.

# The repair search.
develop-repair-search-dust = Praf
develop-repair-search-sensitivity = Sensibilitate
develop-repair-search-dust-hint = Repară pete mici și întunecate pe zone netede, de exemplu pe cer
develop-repair-search-find-dust = Găsește praf
develop-repair-search-skin = Piele
# The previous Rust line-continuation literal is byte-identical here.
develop-repair-search-blemishes-hint = Repară coșuri și pete mici pe fețe. Alunițele închise rămân. Clic pe un cerc pentru a schimba sau a șterge o reparație
develop-repair-search-find-blemishes = Găsește imperfecțiuni
develop-repair-search-eyes = Ochi
develop-repair-search-red-eyes-hint = Închide pupilele care sunt roșii din cauza blitzului. Pentru a corecta manual una, alege Ochi roșu mai sus și clic pe ea
develop-repair-search-find-red-eyes = Găsește ochi roșii
develop-repair-search-all = Toate reparațiile
develop-repair-search-copy = Copiază
develop-repair-search-copy-hint = Pentru alte fotografii cu același praf. Pentru a lipi în mai multe fotografii, selectează-le în Bibliotecă și clic dreapta pe una dintre ele
develop-repair-search-paste = Lipește
develop-repair-search-paste-hint = Repară aceleași locuri ale senzorului camerei în această fotografie
develop-status-looking-for-dust = Se caută praf…
develop-status-looking-for-blemishes = Se caută imperfecțiuni…
develop-status-looking-for-red-eyes = Se caută ochi roșii…
develop-status-pasting-repairs = Se lipesc reparațiile…
develop-status-no-repairs-to-copy = Nimic de copiat. Ochii roșii sunt în alt loc în alte fotografii
# { $count } is the raw number of copied repairs.
develop-status-repairs-copied = { $count ->
    [one] Copiată { $count } reparație
    [few] Copiate { $count } reparații
   *[other] Copiate { $count } de reparații
}
develop-error-repairs-find = Nu s-au putut găsi reparațiile: { $technical-details }
# The search results are complete messages with raw numeric arguments, so a
# cached status renders again in another catalog. { $outside } is the raw
# number of found repairs without a source; the previous English used no noun
# for it, and that stays byte-identical.
develop-status-no-red-eyes-found = Nu s-au găsit ochi roșii
develop-status-no-red-eyes-found-with-outside = Nu s-au găsit ochi roșii. { $outside } cu sursa în afara fotografiei
develop-status-nothing-new-to-repair = Nimic nou de reparat
develop-status-nothing-new-to-repair-with-outside = Nimic nou de reparat. { $outside } cu sursa în afara fotografiei
develop-status-repairs-added = { $count ->
    [one] Adăugată { $count } reparație
    [few] Adăugate { $count } reparații
   *[other] Adăugate { $count } de reparații
}
develop-status-repairs-added-with-outside = { $count ->
    [one] Adăugată { $count } reparație. { $outside } cu sursa în afara fotografiei
    [few] Adăugate { $count } reparații. { $outside } cu sursa în afara fotografiei
   *[other] Adăugate { $count } de reparații. { $outside } cu sursa în afara fotografiei
}
# { $count } is the raw number of photos to repair.
develop-status-repairing-photos = { $count ->
    [one] Se repară { $count } fotografie…
    [few] Se repară { $count } fotografii…
   *[other] Se repară { $count } de fotografii…
}
# Shared by pasting into the open photo and into library photos.
develop-error-repairs-paste = Nu s-au putut lipi reparațiile: { $technical-details }
# The copy report for library photos. { $changed } is the raw number of
# changed photos, { $outside } of repairs without a source, { $failed } of
# failed photos. Each combination is a complete message; the previous English
# assembled them from fragments.
develop-status-repairs-pasted = { $changed ->
    [one] Reparată { $changed } fotografie
    [few] Reparate { $changed } fotografii
   *[other] Reparate { $changed } de fotografii
}
develop-status-repairs-pasted-with-outside = { $changed ->
    [one] Reparată { $changed } fotografie
    [few] Reparate { $changed } fotografii
   *[other] Reparate { $changed } de fotografii
}. { $outside ->
    [one] { $outside } reparație
    [few] { $outside } reparații
   *[other] { $outside } de reparații
} cu sursa în afara fotografiei
develop-status-repairs-pasted-with-failed = { $changed ->
    [one] Reparată { $changed } fotografie
    [few] Reparate { $changed } fotografii
   *[other] Reparate { $changed } de fotografii
}. { $failed ->
    [one] { $failed } fotografie
    [few] { $failed } fotografii
   *[other] { $failed } de fotografii
} cu eroare
develop-status-repairs-pasted-with-outside-and-failed = { $changed ->
    [one] Reparată { $changed } fotografie
    [few] Reparate { $changed } fotografii
   *[other] Reparate { $changed } de fotografii
}. { $outside ->
    [one] { $outside } reparație
    [few] { $outside } reparații
   *[other] { $outside } de reparații
} cu sursa în afara fotografiei. { $failed ->
    [one] { $failed } fotografie
    [few] { $failed } fotografii
   *[other] { $failed } de fotografii
} cu eroare

# The canvas and its zoom. { $kind } is a stable select key ("fit"/"scale");
# { $percent } is the raw numeric readout, formatted in Rust ("{:.0}") so it
# stays byte-identical; the catalog supplies the wording around it.
develop-canvas-zoom = { $kind ->
    [fit] Potrivire { $percent }%
   *[scale] { $percent }%
}
develop-canvas-zoom-in-hint = Apropie (rotița mouse-ului)
develop-canvas-fit-hint = Potrivește în fereastră (dublu-clic pe fotografie)
develop-canvas-zoom-out-hint = Departează (rotița mouse-ului)
# The empty canvas reuses develop-no-photo-open for its label.
develop-canvas-choose-in-library = Alege una din bibliotecă

# The focus mode. { $name } is the raw stored filename of the shown photo.
# The separator and wording come from the catalog, not from Rust fragments.
develop-focus-opening = { $name }  ·  Se deschide…
# { $zoom } is the complete zoom message, formatted as a named argument.
develop-focus-zoom = { $name }  ·  { $zoom }
develop-focus-before = Înainte
develop-focus-before-hint = Arată fotografia fără editări
develop-focus-compare-hint = Stânga needitată, dreapta editată
# Combined with its shortcut by shortcut-hint, like the toolbar hints.
develop-focus-show-panels = Arată din nou panourile
# { $hint } is the complete shortcut hint, formatted as a named argument; the
# previous Rust concatenation appended " or Esc" to it.
develop-focus-exit = Ieși
develop-focus-exit-hint = { $hint } sau Esc

# The focus points.
develop-focus-points-name = Puncte de focalizare
develop-focus-points-hint = Arată unde a focalizat camera
develop-focus-points-unavailable = Camera nu a stocat puncte de focalizare în această fotografie

# The camera JPEG.
develop-camera-jpeg-name = JPEG din cameră
develop-camera-jpeg-hint = Arată JPEG-ul făcut de cameră, fără editările tale
develop-camera-jpeg-opening = Se deschide JPEG-ul…
develop-error-camera-jpeg-cannot-show = JPEG-ul nu poate fi afișat: { $technical-details }
develop-error-camera-jpeg-show = Nu s-a putut afișa JPEG-ul: { $technical-details }

# The loupe. The "100%" corner label is a pure numeric readout and stays raw.
develop-loupe-hint = Trage pentru a vedea altă parte, sau clic pe fotografie
develop-error-loupe-update = Nu s-a putut actualiza vizualizarea de 100%: { $technical-details }

# The filmstrip. All counts and dimensions are raw numbers.
develop-filmstrip-empty = Biblioteca nu arată nicio fotografie
# { $position } is the raw 1-based position, { $count } the raw number of photos.
develop-filmstrip-position = { $position } din { $count }
# { $name } is the raw filename, { $variant } the raw copy number.
develop-filmstrip-variant = { $name }, copia { $variant }
# { $cropped } is a stable select key ("cropped"/"neutral"); { $width } and
# { $height } are the raw pixel dimensions.
develop-filmstrip-size = { $cropped ->
    [cropped] { $width } × { $height }, decupată
   *[neutral] { $width } × { $height }
}
# The Develop tool bar. { $tool } is a stable select key of the button name.
# Names with their own messages reuse them: People (develop-people-name),
# Before (develop-focus-before), Compare (library-compare), Undo and Redo
# (library-undo, library-redo).
develop-tool-name = { $tool ->
    [cursor] Cursor
    [repair] Reparare
    [gray] Gri
    [brush] Pensulă
    [linear] Liniar
    [radial] Radial
    [brightness] Luminozitate
    [color] Culoare
    [wheel] Roată
    [subject] Subiect
    [dodge] Dodge
    [sky] Cer
   *[filmstrip] Peliculă
}
# Plain help messages, combined with their shortcut by shortcut-hint.
develop-tool-cursor-help = Selectează straturi și trage de mânerele măștii
develop-tool-repair-help = Elimină praful, petele și liniile subțiri
develop-tool-grey-help = Apasă pe ceva care ar trebui să fie gri neutru pentru a seta balansul de alb
develop-tool-dodge-help = Dodge and burn: pictează părți ale fotografiei mai deschise sau mai închise, puțin câte puțin
develop-tool-compare-hint = Vizualizare divizată: needitat la stânga, editat la dreapta. Trage de separator
develop-tool-filmstrip-hint = Afișează dedesubt fotografiile din bibliotecă
develop-tool-export-hint = Adaugă fotografia deschisă la coada de export
develop-tool-export-name = Export
develop-tool-mask-name = Mască
develop-tool-people-select-label = Selectează
# Help messages with the mask suffix. { $command } is the raw formatted COMMAND
# modifier; { $shortcut } is the raw formatted key of the action. The bound and
# unbound variants are separate complete messages, so no prelocalized fragment
# is passed into another sentence. The line break after the first line is part
# of the message, byte-identical to the previous Rust "\n".
develop-tool-brush-help = Pictrează zona pe care o modifică un strat ({ $shortcut }).
    Se adaugă la masca stratului selectat. Dacă fundalul este selectat, creează un strat ({ $command }+Z îl elimină).
develop-tool-brush-help-no-shortcut = Pictrează zona pe care o modifică un strat.
    Se adaugă la masca stratului selectat. Dacă fundalul este selectat, creează un strat ({ $command }+Z îl elimină).
develop-tool-linear-help = Trage pe fotografie pentru un gradient de la o margine la alta.
    Se adaugă la masca stratului selectat. Dacă fundalul este selectat, creează un strat ({ $command }+Z îl elimină).
develop-tool-radial-help = Trage pe fotografie pentru un gradient circular.
    Se adaugă la masca stratului selectat. Dacă fundalul este selectat, creează un strat ({ $command }+Z îl elimină).
develop-tool-brightness-help = Apasă pe fotografie pentru a selecta tot ce are acea luminozitate.
    Se adaugă la masca stratului selectat. Dacă fundalul este selectat, creează un strat ({ $command }+Z îl elimină).
develop-tool-color-help = Apasă pe fotografie pentru a selecta tot ce are acea culoare.
    Se adaugă la masca stratului selectat. Dacă fundalul este selectat, creează un strat ({ $command }+Z îl elimină).
develop-tool-wheel-help = Selectează o gamă de culori într-o roată de culori.
    Se adaugă la masca stratului selectat. Dacă fundalul este selectat, creează un strat ({ $command }+Z îl elimină).
develop-tool-subject-help = Desenează un dreptunghi în jurul a ceva pentru a-l selecta.
    Se adaugă la masca stratului selectat. Dacă fundalul este selectat, creează un strat ({ $command }+Z îl elimină).
develop-tool-sky-help = Selectează cerul, fără reflexiile lui.
    Se adaugă la masca stratului selectat. Dacă fundalul este selectat, creează un strat ({ $command }+Z îl elimină).
develop-tool-people-help = Retușează persoane sau selectează-le părul, pielea, ochii sau alte părți.
    Selectarea se adaugă la masca stratului selectat. Dacă fundalul este selectat, creează un strat ({ $command }+Z îl elimină).
develop-tool-mask-help = Colorează în roșu masca stratului selectat ({ $shortcut }).
    Straturile fără nicio modificare o afișează întotdeauna.
develop-tool-mask-help-no-shortcut = Colorează în roșu masca stratului selectat.
    Straturile fără nicio modificare o afișează întotdeauna.

# Print module. Product names, printer names, paper and photo size names,
# units, and symbolic glyphs are not translated.
print-no-photos = Selectează fotografii în Bibliotecă sau deschide una în Editare pentru a imprima.
print-photos-not-loaded = Nu s-au putut încărca fotografiile selectate.
print-photos-to-print = Fotografii de imprimat:
print-photo-number = Fotografia { $number }
print-save-as-pdf = Salvează ca PDF…
print-print = Imprimă
print-presets-title = Preseturi
print-my-presets = Preseturile mele
print-save-as-preset = Salvează ca preset…
print-save-as-preset-hint = Salvează setările curente pentru a le folosi din nou
# { $name } is the raw preset name.
status-print-preset-deleted = Presetul de imprimare "{ $name }" a fost șters
error-print-presets-save = Nu s-au putut salva preseturile: { $technical-details }
status-print-preset-saved = Presetul de imprimare "{ $name }" a fost salvat
print-preset-new-name = Nume nou pentru "{ $name }"
print-preset-name-label = Numele presetului
print-preset-name-taken = Alt preset are deja acest nume
status-print-preset-renamed = Presetul de imprimare a fost redenumit în "{ $name }"
print-printer = Imprimantă
print-no-printers = Nu s-a găsit nicio imprimantă. Salvează ca PDF în schimb.
print-choose-printer = Alege o imprimantă
print-printer-default = { $name } (implicit)
print-copies = Copii:
print-layout = Aspect
print-template = Șablon
print-layout-template = { $template ->
    [single-image] Imagine unică
    [contact-sheet] Planșă de contact
   *[picture-package] Pachet de imagini
}
print-rotate-to-fit = Rotire pentru potrivire
print-alignment = Aliniere
print-alignment-value = { $alignment ->
   *[center] Centru
    [top-left] Stânga sus
}
# Widget prefixes keep their trailing space inside a string literal.
print-rows-prefix = { "Rânduri: " }
print-columns-prefix = { "Coloane: " }
print-spacing-prefix = { "Spațiere: " }
print-cells = Celule:
print-cell-size = { $width }×{ $height } mm
print-add-cell = + Adaugă celulă
print-page = Pagină
print-paper = Hârtie
print-paper-custom = Personalizat
print-orientation = Orientare
print-orientation-value = { $orientation ->
   *[portrait] Portret
    [landscape] Peisaj
}
print-margins = Margini (mm):
print-margin-side = { $side ->
    [top] { "T " }
    [right] { "R " }
    [bottom] { "B " }
   *[left] { "L " }
}
print-output = Ieșire
print-dpi-prefix = { "DPI: " }
print-sharpening = Ascuțire
print-sharpening-value = { $preset ->
    [none] Fără
    [print-glossy] Imprimare lucioasă
    [print-matte] Imprimare mată
   *[screen] Ecran
}
print-sharpening-amount = Cantitate
print-nothing-to-preview = Nimic de previzualizat.
print-page-of = Pagina { $current } din { $total }
print-guides = Ghiduri
print-choose-printer-first = Alege mai întâi o imprimantă.
print-printer-gone = Imprimanta nu mai există. Alege alta.
print-file-filter-pdf = PDF
print-preset-changed-label = { "* " }{ $name }
print-preset-update = Actualizează cu setările curente
print-preset-rename-menu = Redenumește…
print-preset-changed-hint = Setările s-au schimbat între timp. Apasă pentru a folosi din nou presetul.
print-preset-apply-hint = Apasă pentru a aplica acest preset

# Export module. Format and color space names, paths, and units are not translated.
export-format-dng = DNG (copie a originalului)
export-format-unknown = Necunoscut
export-overwrite-policy = { $policy ->
   *[ask] Întreabă
    [rename] Redenumește
    [skip] Sari peste
    [overwrite] Suprascrie
}
export-status-wait-finished = Așteaptă până se termină exportul curent sau oprește-l
export-status-dropped = { $count ->
    [one] { $count } fotografie de mai înainte, încă fără fișier: nu mai este în coadă
    [few] { $count } fotografii de mai înainte, încă fără fișier: nu mai sunt în coadă
   *[other] { $count } de fotografii de mai înainte, încă fără fișier: nu mai sunt în coadă
}
export-status-preset-missing = Presetul de export "{ $name }" al proiectului nu mai există
# { $filename } is raw. { $copy-kind } is zero or nonzero and gates the raw
# { $copy } variant number. { $project-kind } is same or different.
export-status-queued = { $filename }{ $copy-kind ->
    [zero] { "" }
   *[nonzero] , copie { $copy }
} adăugat la coada de export: { $count ->
    [one] { $count } fotografie
    [few] { $count } fotografii
   *[other] { $count } de fotografii
}{ $project-kind ->
    [same] { "" }
    [folder] . Proiectul primei fotografii decide folderul și filigranul
   *[different] . Proiectul primei fotografii decide filigranul
}
export-status-queued-already = { $filename }{ $copy-kind ->
    [zero] { "" }
   *[nonzero] , copie { $copy }
} se află deja în coada de export
export-status-left-over = { $count ->
    [one] { $count } fotografie rămasă de la ultimul export. Golește coada pentru a exporta altele
    [few] { $count } fotografii rămase de la ultimul export. Golește coada pentru a exporta altele
   *[other] { $count } de fotografii rămase de la ultimul export. Golește coada pentru a exporta altele
}
export-queue-header = { $count ->
    [one] { $count } fotografie în coadă
    [few] { $count } fotografii în coadă
   *[other] { $count } de fotografii în coadă
}
export-queue-clear = Golește
export-queue-empty = Nicio fotografie în coadă. Alege Export în Editare sau în Bibliotecă.
export-queue-remove-hint = Elimină din coadă. Fotografia rămâne în bibliotecă
export-queue-photo-label-copy = { $filename }, copie { $number }
export-action-publish = Publică…
export-action-export-and-publish = Exportă și publică…
export-action-publish-hint = Cere mai întâi galeria și ce pot face vizitatorii
export-action-not-ready-hint = Pune fotografii în coadă și alege mai întâi unde să le salvezi
export-action-export = Exportă
export-action-export-hint = Exportă fotografiile din coadă
export-camera-jpeg = JPEG de cameră pentru perechile RAW+JPEG
export-camera-jpeg-publish-hint = Publică JPEG-ul făcut de cameră, fără editările tale
export-camera-jpeg-hint = Exportă JPEG-ul făcut de cameră, fără editările tale, dar cu toate setările de mai jos. Celelalte fotografii se exportă ca de obicei.
export-camera-jpeg-disabled-hint = Copiile originalului sunt întotdeauna fișierul RAW
export-watermark = Filigran
export-file = Fișier
export-format = Format
export-quality = Calitate
export-lossless = Fără pierderi
export-lossless-hint = Păstrează fiecare pixel așa cum este. Fișierele sunt mult mai mari
export-bit-depth = Adâncime de biți
export-bit-depth-value = { $depth ->
    [bits-8] 8 biți
   *[bits-16] 16 biți
}
export-hdr-color-space-hint = Spațiu de culoare: Rec. 2020, 10 biți
export-hdr-jpeg-hint = Fișierul conține și fotografia obișnuită, deci arată corect peste tot. Aplicațiile și ecranele cu HDR afișează lumini mai strălucitoare (Ultra HDR, ISO 21496-1).
export-hdr-avif-hint = Fișierul conține doar fotografia mai luminoasă (HDR10). Aplicațiile fără HDR o pot afișa prea întunecată sau prea luminoasă. Fișierele JPEG arată corect peste tot.
export-hdr = HDR: lumini mai strălucitoare decât albul
export-hdr-disabled-hint = Alege mai întâi un spațiu de culoare în locul profilului tău
export-color-space = Spațiu de culoare
export-profile = Profil…
export-profile-hint = Folosește un fișier ICC pentru RGB sau CMYK, de exemplu cel al laboratorului tău de imprimare.
export-intent = Intenție
export-intent-hint = Ce se întâmplă cu culorile care nu pot fi imprimate. Perceptual comprimă toate culorile pentru a le face loc, iar colorimetric relativ doar le elimină. Profilurile fără tabele fac întotdeauna ultimul lucru.
export-status-cmyk-profile = Acest profil este pentru CMYK. Funcționează cu fișiere JPEG și TIFF
error-export-profile = Profilul nu poate fi folosit: { $technical-details }
export-size = Dimensiune
export-resize = Redimensionează
export-enlarge-hint = Fotografiile mai mici decât dimensiunea aleasă primesc detalii noi de la o rețea de pe acest computer, până la de patru ori lățimea. Durează secunde pentru fiecare fotografie cu o placă grafică și minute fără una
export-enlarge-no-size = Alege o dimensiune pentru a mări fotografiile
export-sharpen-for = Ascuțire pentru
export-sharpen-preset = { $preset ->
    [off] Oprit
    [screen] Ecran
    [print-glossy] Imprimare lucioasă
   *[print-matte] Imprimare mată
}
export-amount = Cantitate
export-metadata = Metadate
export-metadata-copy-hint = O copie a originalului păstrează toate metadatele, inclusiv câmpurile personalizate și locația. Alegerile de metadate la export nu se aplică.
error-export-metadata-fields = Nu s-au putut lista câmpurile de metadate personalizate: { $technical-details }
export-metadata-include = Include
export-metadata-choice = { $choice ->
   *[all] Toate
    [none] Niciuna
    [custom] Personalizat
}
export-metadata-camera = Cameră, expunere și dată
export-metadata-location = Locație (GPS)
export-metadata-description = Titlu și legendă
export-metadata-comments = Comentarii
export-metadata-copyright = Drepturi de autor și creator
export-metadata-keywords = Cuvinte cheie
export-metadata-rating = Evaluare și etichetă de culoare
export-metadata-edits = Editări Lumenark
export-metadata-edits-hint = Alții ar putea vedea cum ai editat fotografia
export-metadata-custom-fields = Câmpuri de metadate personalizate
export-metadata-no-custom-fields = Nu există încă câmpuri personalizate. Le poți adăuga în Setări, pe pagina Metadate.
export-metadata-select-all = Selectează tot
export-metadata-select-none = Nu selecta nimic
export-watermark-copy-hint = O copie a originalului nu are filigran.
export-watermark-project-hint = Proiectul acestor fotografii are propriul filigran, care se folosește în schimb.
export-save-to = Salvează în
export-destination = { $destination ->
    [folder] Un folder
    [library-folders] Foldere ca în Bibliotecă
   *[originals] Lângă originale
}
export-destination-library-folders-hint = Fiecare fotografie ajunge într-un folder ca al ei virtual, în interiorul folderului ales. O fotografie din mai multe foldere virtuale se exportă o singură dată.
export-destination-originals-hint = Fiecare fotografie ajunge în folderul originalului ei. Fișierele de acolo nu sunt niciodată înlocuite.
export-if-file-exists = Dacă fișierul există
export-folder = Folder
export-choose-folder = Alege…
export-no-folder-chosen = Niciun folder ales
export-only-for-project = Doar pentru aceste fotografii, deoarece proiectul lor are propriul folder pe disc.
# { $kind } is full, long-edge, width, height, or percent. { $pixels } and
# { $percent } are raw numbers; the unused one is 0.
export-resize-label = { $kind ->
    [full] Rezoluție completă
    [long-edge] Latura lungă { $pixels } px
    [width] Lățime { $pixels } px
    [height] Înălțime { $pixels } px
   *[percent] { $percent }% din dimensiune
}
export-own-size-long-edge = Latura lungă…
export-own-size-width = Lățime…
export-own-size-height = Înălțime…
export-own-size-percent = Procent…
export-resize-drag-hint-enlarged = Apasă pentru a introduce un număr sau trage. Fotografiile mai mici sunt mărite cu AI
export-resize-drag-hint-not-enlarged = Apasă pentru a introduce un număr sau trage. Fotografiile mai mici nu sunt mărite

# Export run: photo states, progress, summaries, and errors. Paths and stored
# failure reasons are raw data and are not translated.
export-state-waiting = În așteptare
export-state-not-exported = Neexportat
export-state-stopped-hint = Exportul a fost oprit
export-state-exporting = Se exportă…
export-state-exported = Exportat
export-state-skipped-hint = Fișierul există: { $path }
export-state-skipped = Sărit peste
export-state-failed = Eșuat
export-status-exported-file = Exportat: { $path }
export-status-skipped-file = Neexportat, fișierul există: { $path }
# { $start } is stopped or finished. Each *-kind is zero or nonzero and gates
# its raw count argument.
export-status-summary = { $start ->
    [stopped] Export oprit
   *[finished] Export terminat
}: { $written } exportate{ $skipped-kind ->
    [zero] { "" }
   *[nonzero] , { $skipped } sărite
}{ $failed-kind ->
    [zero] { "" }
   *[nonzero] , { $failed } eșuate
}{ $remaining-kind ->
    [zero] { "" }
   *[nonzero] , { $remaining } neexportate
}
export-progress-photos = { $done } din { $total }
export-progress-enlarging = { $done } din { $total }, mărire { $percent }%
error-export-failed = Export eșuat: { $technical-details }
error-export-folder-missing = Export eșuat: folderul { $path } nu a fost găsit. Conectează unitatea lui sau alege altul
export-status-exporting = { $count ->
    [one] Se exportă { $count } fotografie…
    [few] Se exportă { $count } fotografii…
   *[other] Se exportă { $count } de fotografii…
}
export-stopping = Se oprește…
export-stop = Oprește exportul
export-show = Afișează
export-continue = Continuă exportul
export-continue-hint = Exportă restul cu aceleași setări și nume
export-left-to-export = { $count ->
    [one] { $count } fotografie rămasă de exportat
    [few] { $count } fotografii rămase de exportat
   *[other] { $count } de fotografii rămase de exportat
}
error-export-queue-save = Nu s-a putut păstra coada de export: { $technical-details }
export-stopping-after-current = Se oprește după fotografia curentă…
export-cancel-hint = Oprește după fotografia curentă sau în timp ce este mărită. Fișierele deja exportate rămân
export-retry-failed = Reîncearcă { $count } eșuate
export-retry-remaining = Exportă cele { $count } rămase
export-retry-hint = Lasă deoparte fotografiile terminate. Folosește setările de mai sus

# Export presets. Preset names, watermark text, and folder paths are raw data.
export-preset-summary-camera-jpeg = JPEG pentru perechile RAW+JPEG
export-preset-summary-enlarges = Fotografiile mai mici sunt mărite cu AI
export-preset-summary-watermark = Filigran: { $text }
export-preset-summary-destination = { $destination ->
    [folder] Salvează în: Un folder
    [library-folders] Salvează în: Foldere ca în Bibliotecă
   *[originals] Salvează în: Lângă originale
}
export-preset-summary-folder = Folder: { $folder }
# Service-owned built-in Export presets use stable owner-side kinds. The raw
# persisted names and descriptions are not these display messages.
export-builtin-preset-name = { $preset ->
    [original] Original
    [instagram] Instagram
    [web] Web
    [web-webp] Web (WebP)
    [print] Imprimare
    [print-jpeg] Imprimare (JPEG)
    [email] E-mail
   *[dng-archive] DNG (Arhivă)
}
export-builtin-preset-description = { $preset ->
    [original] Rezoluție completă, compresie minimă
    [instagram] JPEG 1080px, optimizat pentru rețele sociale
    [web] JPEG 2048px pentru galerii web
    [web-webp] WebP 2048px pentru browsere moderne
    [print] TIFF 16 biți la rezoluție completă în Adobe RGB
    [print-jpeg] JPEG q95 la rezoluție completă în Adobe RGB
    [email] JPEG 1024px pentru partajare
   *[dng-archive] Copiază fișierul RAW original ca DNG
}
export-presets-title = Preseturi
export-my-presets = Preseturile mele
export-no-presets = Niciunul încă. Alege setările din dreapta și salvează-le.
export-save-as-preset = Salvează ca preset…
export-save-as-preset-hint = Salvează setările din dreapta pentru a le folosi din nou
status-export-preset-deleted = Presetul de export "{ $name }" a fost șters
error-export-presets-save = Nu s-au putut salva preseturile: { $technical-details }
status-export-preset-saved = Presetul de export "{ $name }" a fost salvat
export-preset-new-name = Nume nou pentru "{ $name }"
export-preset-name-label = Numele presetului
export-preset-destination-hover = { $destination ->
    [folder] Un folder
    [library-folders] Foldere ca în Bibliotecă
   *[originals] Lângă originale
}: { $folder }
export-preset-include-destination = Include unde se salvează
export-preset-name-taken = Alt preset are deja acest nume
status-export-preset-renamed = Presetul de export a fost redenumit în "{ $name }"
error-export-preset-rename = Nu s-a putut redenumi presetul: { $technical-details }
export-preset-update = Actualizează cu setările curente
export-preset-rename-menu = Redenumește…
export-preset-changed-label = { "* " }{ $name }
export-preset-changed-hint = Setările s-au schimbat între timp. Apasă pentru a folosi din nou presetul.

# Galleries and publishing. Gallery names, Hub addresses, links, dates, and
# watermark text are raw data and are not translated.
gallery-link-end = { $end ->
    [week] Peste 7 zile
    [month] Peste 30 de zile
    [three-months] Peste 90 de zile
    [year] Peste un an
   *[date] La o dată
}
gallery-visitors-may = Vizitatorii pot
gallery-rights = { $rights ->
   *[view] Vizualizare
    [comment] Comentare
    [comment-and-rate] Comentare și evaluare
}
gallery-rights-view-hint = Vezi fotografiile. Nimeni nu le poate edita.
gallery-rights-comment-hint = Vezi fotografiile și scrie comentarii. Nimeni nu le poate edita.
gallery-rights-comment-and-rate-hint = Vezi fotografiile, scrie comentarii și dă stele și marcaje de culoare. Nimeni nu le poate edita.
gallery-bring-back = Adu înapoi în Lumenark
gallery-bring-back-comments = Comentarii
gallery-bring-back-comments-disabled = Vizitatorii nu pot comenta
gallery-bring-back-ratings = Stele și culori
gallery-bring-back-ratings-disabled = Vizitatorii nu pot evalua
gallery-link-ends = Linkul se termină
# The order of year, month, and day must stay.
gallery-date-hint = YYYY-MM-DD
gallery-date-invalid = Introdu o zi din viitor, de exemplu 2027-01-31
gallery-publish-heading = { $count ->
    [one] Publică { $count } fotografie
    [few] Publică { $count } fotografii
   *[other] Publică { $count } de fotografii
}
gallery-watermark-value = “{ $text }”
gallery-watermark-none = Niciunul. Vizitatorii pot descărca imaginile fără el
gallery-publish = Publică
gallery-publish-disabled-hint = Introdu mai întâi un nume și sfârșitul linkului
gallery-section = Galerie
gallery-new-gallery = Galerie nouă
gallery-name = Nume
gallery-name-hint = Vizitatorii îl văd
gallery-send-with = Trimite cu fotografiile
gallery-send-with-hint = Tot restul rămâne pe acest computer. Nu se poate schimba mai târziu.
gallery-metadata-title = Titlu
gallery-metadata-caption = Legendă
gallery-metadata-capture-time = Ora capturii
gallery-metadata-camera = Cameră și expunere
gallery-metadata-copyright = Creator și drepturi de autor
gallery-metadata-copyright-hint = În interiorul imaginilor. Galeria nu o afișează
gallery-metadata-location = Locație
gallery-metadata-location-hint = Vizitatorii pot vedea unde au fost făcute fotografiile
# { $rights } is a stable key: view, comment, or comment-and-rate. { $end } is
# the raw formatted end date.
gallery-existing-terms = Vizitatorii pot: { $rights ->
    [view] Vizualizare
    [comment] Comentare
   *[comment-and-rate] Comentare și evaluare
}. Linkul se termină la { $end }.
gallery-existing-location-shown = Această galerie afișează locația fotografiilor ei.
gallery-existing-location-not-shown = Această galerie nu afișează locația fotografiilor ei.
gallery-existing-photos-hint = Fotografiile care sunt deja în această galerie primesc noua imagine și păstrează comentariile. Titlurile și celelalte metadate rămân așa cum au fost publicate.
gallery-estimate-now = Poți continua să lucrezi în timp ce fotografiile sunt trimise.
gallery-estimate-minutes = { $minutes ->
    [one] Durează aproximativ un minut dacă Hub are limita obișnuită de cereri. Poți continua să lucrezi și să închizi Lumenark. Continuă la următoarea pornire.
    [few] Durează aproximativ { $minutes } minute dacă Hub are limita obișnuită de cereri. Poți continua să lucrezi și să închizi Lumenark. Continuă la următoarea pornire.
   *[other] Durează aproximativ { $minutes } de minute dacă Hub are limita obișnuită de cereri. Poți continua să lucrezi și să închizi Lumenark. Continuă la următoarea pornire.
}
gallery-export-to = Exportă în
gallery-export-to-choice = { $choice ->
   *[files] Fișiere
    [gallery] Galerie
    [both] Ambele
}
gallery-show-galleries = Afișează galeriile
gallery-pictures = Imaginile galeriei
gallery-colors-hint = Culorile sunt sRGB. Originalele nu sunt trimise niciodată într-o galerie.
gallery-status-watermark-location = Filigranul este în modulul Export, în dreapta
error-gallery-edits-save = Fotografiile nu au fost publicate, deoarece editările nu pot fi salvate: { $technical-details }
gallery-status-connect-hub = Conectează-te mai întâi la un Lumenark Hub
error-gallery-publish = Fotografiile nu au fost publicate: { $technical-details }
status-gallery-added = { $count ->
    [one] { $count } fotografie adăugată
    [few] { $count } fotografii adăugate
   *[other] { $count } de fotografii adăugate
} la galeria “{ $name }”

# Gallery window. Dates and server addresses are raw data.
gallery-state-publishing = { $count ->
    [one] Se publică, a mai rămas { $count } fotografie
    [few] Se publică, au mai rămas { $count } fotografii
   *[other] Se publică, au mai rămas { $count } de fotografii
}
gallery-state-not-finished = Neterminată
gallery-state-ended = Linkul a fost încheiat
gallery-state-link-ended-on = Linkul s-a încheiat la { $end }
gallery-state-link-works-until = Linkul funcționează până la { $end }
# { $photos } and { $feedback } are raw counts. { $rights } is a stable key:
# view, comment, or comment-and-rate. { $feedback-kind } is zero or nonzero.
gallery-row-summary = { $photos ->
    [one] { $photos } fotografie
    [few] { $photos } fotografii
   *[other] { $photos } de fotografii
} · Vizitatorii pot: { $rights ->
    [view] Vizualizare
    [comment] Comentare
   *[comment-and-rate] Comentare și evaluare
}{ $feedback-kind ->
    [zero] { "" }
   *[nonzero] { " · " }{ $feedback ->
        [one] Un comentariu sau o evaluare
        [few] { $feedback } comentarii și evaluări
       *[other] { $feedback } de comentarii și evaluări
    }
}
gallery-copy-link = Copiază linkul
gallery-open = Deschide
gallery-stop-publishing = Oprește publicarea
gallery-continue = Continuă
gallery-change-terms = Schimbă…
gallery-change-terms-hint = Ce pot face vizitatorii și când se termină linkul
gallery-change-terms-disabled-hint = Posibil după ce linkul există
gallery-end-link = Termină linkul…
gallery-give-up = Renunță…
gallery-hide-photos = Ascunde fotografiile
gallery-photos = Fotografii
gallery-retry-failed = Reîncearcă { $count } eșuate
gallery-retry-hint = Folosește editările curente
gallery-take-out = Scoate…
gallery-take-out-disabled-hint = Oprește mai întâi publicarea
gallery-status-ended = Galeria a fost încheiată. Vizitatorii nu o mai pot deschide
error-gallery-store-change = Nu s-a putut salva o modificare a galeriei: { $technical-details }
gallery-window-title = Galerii
gallery-no-galleries = Nicio galerie încă.
gallery-no-galleries-hint = Alege “Galerie” în modulul Export pentru a publica fotografii.
gallery-on-server = Pe { $server }
gallery-other-computers = De pe alte computere
gallery-other-computers-hint = Numele, linkurile și fotografiile lor sunt cunoscute doar acolo.
gallery-share-dates = Creată la { $created }, se termină la { $ends }
gallery-question-end-title = Termină “{ $name }”?
gallery-question-end-body = Vizitatorii nu mai pot deschide galeria. Nu se poate anula, dar poți publica din nou fotografiile cu un link nou.
gallery-question-end-accept = Termină
gallery-question-end-share-title = Termină acest link?
gallery-question-end-share-body = Vizitatorii nu mai pot deschide galeria. Nu se poate anula.
gallery-question-end-share-accept = Termină linkul
gallery-question-take-out-title = Scoți această fotografie din galerie?
gallery-question-take-out-body = Vizitatorii nu o mai văd. Fotografia rămâne în biblioteca ta.
gallery-question-take-out-accept = Scoate
gallery-change-title = Schimbă galeria

# Publishing notices, progress, and errors. Gallery names and Hub reasons are
# raw data.
publishing-notice-published = “{ $name }” este publicată
publishing-notice-not-finished = “{ $name }” nu este terminată
error-galleries-read = Nu s-au putut citi galeriile: { $technical-details }
error-gallery-read = Nu s-a putut citi o galerie: { $technical-details }
error-publishing-failed = Publicare eșuată: { $technical-details }
error-publishing-stop = Nu s-a putut opri publicarea: { $technical-details }
error-publishing-pause-backup = Nu s-au putut suspenda galeriile copiei de rezervă: { $technical-details }
publishing-stop-hint = Poți continua mai târziu, la “Galerii” în meniu
publishing-progress = { $done } din { $total }
publishing-continues-in = Continuă peste { $seconds } s
publishing-publishing = Se publică
publishing-hide-message = Ascunde acest mesaj

# Shared shell controls and Settings child pages in this increment.
action-reset = Resetează
action-export = Exportă…
action-import = Importă…
# { $name } is the freshly rendered section title, not a cached fragment.
section-reset-hint = Anulează modificările din { $name }
settings-name-label = Nume

# Appearance and theme settings. Theme names, paths, and file values are raw data.
theme-title = Temă
theme-save-as = Salvează ca…
theme-save-as-hint = Salvează aspectul curent sub un nume
# { $name } is the raw built-in or user theme name.
theme-reset-hint = Revino la “{ $name }”
theme-update = Actualizează
# { $name } is the raw built-in or user theme name.
theme-update-hint = Salvează aspectul curent în “{ $name }”
theme-rename = Redenumește…
theme-delete-hint = Aspectul curent rămâne
theme-export-hint = Salvează aspectul curent ca fișier pentru alt computer
theme-import-hint = Adaugă o temă dintr-un fișier și folosește-o
theme-name-hint = Nume
theme-save-anyway = Salvează oricum
theme-name-disabled-hint = Alege un nume pe care nu-l are nicio altă temă
theme-faint-warning = ⚠ Unele texte sunt prea șterse pentru a fi citite ușor. Vezi lista de mai jos.
# { $name } is the raw built-in or user theme name.
status-theme-saved = Tema “{ $name }” a fost salvată
# { $name } is the raw new theme name.
status-theme-renamed = Tema a fost redenumită în “{ $name }”
# { $name } is the raw deleted theme name.
status-theme-deleted = Tema “{ $name }” a fost ștearsă
error-themes-save = Nu s-au putut salva temele: { $technical-details }
# { $path } is the raw export destination.
status-theme-exported = Exportat în { $path }
error-theme-export = Nu s-a putut exporta tema: { $technical-details }
error-theme-import = Nu s-a putut importa tema: { $technical-details }
# { $name } is the raw imported theme name.
status-theme-imported = Tema “{ $name }” a fost importată
theme-file-filter = Teme
theme-accent-color = Culoare de accent
theme-choose-color-hint = Alege orice culoare
theme-other-color = Alta
theme-around-photo = În jurul fotografiei
theme-around-photo-hint = Doar gri, deoarece o nuanță ar schimba felul în care vezi culorile
theme-spacing = Spațiere
# { $density } is a stable select key, not display text.
theme-density = { $density ->
    [comfortable] Confortabil
   *[compact] Compact
}
theme-text-size = Dimensiunea textului
# { $size } is the raw base-10 percentage, without locale-specific grouping.
theme-text-size-value = { $size } %
# { $key } is the technical platform modifier token.
theme-text-size-shortcut = Sau apasă { $key } cu +, − sau 0
theme-legibility = Lizibilitate
# { $ratio } is pre-rounded by the app to preserve the legacy display exactly.
theme-contrast-ratio = { $ratio } la 1
theme-contrast-good = Bun
theme-contrast-too-faint = ⚠ Prea șters
theme-contrast-minimum = Contrastul trebuie să fie de cel puțin 4,5 la 1.
# { $accent } is a stable service descriptor key, not display text.
theme-accent-name = { $accent ->
    [orange] Portocaliu
    [yellow] Galben
    [green] Verde
    [teal] Turcoaz
    [blue] Albastru
    [violet] Violet
   *[pink] Roz
}
# { $gray } is a stable app descriptor key, not display text.
theme-gray-name = { $gray ->
    [black] Negru
    [near-black] Aproape negru
    [dark-gray] Gri închis
    [middle-gray] Gri mediu
    [light-gray] Gri deschis
   *[white] Alb
}
# { $contrast } is a stable service descriptor key, not display text.
theme-contrast-name = { $contrast ->
    [text-on-panels] Text pe panouri
    [secondary-text-on-panels] Text secundar pe panouri
    [accent-on-panels] Culoare de accent pe panouri
   *[text-on-accent] Text pe culoarea de accent
}

# Custom metadata fields and templates. Names, namespaces, and values are raw data.
custom-fields-description = Câmpuri pentru informații care nu au alt loc, cum ar fi un client sau un număr de comandă. Completează-le lângă fotografii în Bibliotecă. Fac parte și din fișierele sidecar XMP și din exporturile cu toate metadatele.
custom-fields-library-unavailable = Biblioteca nu este disponibilă.
custom-field-new-name-hint = Numele unui câmp nou
custom-field-delete-hint = Șterge acest câmp
custom-field-delete-disabled-hint = Fotografiile sau șabloanele folosesc acest câmp sau l-au folosit cândva. Îl poți doar redenumi.
custom-field-not-used = Nefolosit
# { $source } is the raw field namespace.
custom-field-not-used-from-source = Nefolosit, din { $source }
# { $count } is numeric and { $source } is the raw field namespace.
custom-field-used-from-source = { $count ->
    [one] { $count } fotografie
    [few] { $count } fotografii
   *[other] { $count } de fotografii
}, din { $source }
# { $id } is the raw stable custom-field identifier in a diagnostic.
error-custom-field-not-found = Câmp personalizat negăsit în catalog: { $id }
# { $id } is the raw stable custom-field identifier in a diagnostic.
error-custom-field-in-use = Câmpul personalizat este încă folosit de valori sau șabloane: { $id }
# { $id } is the raw stable custom-template identifier in a diagnostic.
error-custom-template-not-found = Șablon de metadate personalizat negăsit în catalog: { $id }
# { $name } is the raw conflicting custom-metadata name.
error-custom-metadata-name-exists = Numele de metadate personalizate { $name } este deja folosit aici
# Raw inner diagnostic from the structured invalid-metadata variant.
error-custom-metadata-invalid = Metadate personalizate invalide: { $technical-details }
# Compatibility for an unstructured error; the complete value is raw details.
error-custom-metadata-raw = { $technical-details }
custom-templates-description = Texte care sunt adesea la fel, cum ar fi cele pentru un client. Folosește un șablon lângă fotografii în Bibliotecă sau când imporți fotografii. Nu înlocuiește niciodată o valoare.
custom-templates-add-field-first = Adaugă mai întâi un câmp personalizat.
custom-template-name-hint = Client X
custom-template-value-hint = Necompletat
custom-template-save = Salvează șablonul
custom-template-save-disabled-hint = Introdu un nume și un text pentru cel puțin un câmp
custom-template-edit = Editează…
custom-template-edit-hint = Schimbă acest șablon. Fotografiile își păstrează valorile
custom-template-delete-hint = Șterge acest șablon. Fotografiile își păstrează valorile
custom-template-new = Șablon nou…

# Collaboration name editing. The persisted fallback attribution stays raw.
collaboration-name-description = Numele afișat cu care se semnează comentariile noi. Schimbarea lui nu modifică comentariile existente. Numele este local pentru acest utilizator și computer; profilurile de setări și fișierele de profil exportate nu îl conțin. Dacă te conectezi la un Lumenark Hub, alții văd acest nume acolo.
collaboration-name-title = Nume pentru comentarii noi
collaboration-save-name = Salvează numele
collaboration-reset-os-name = Resetează la numele SO
collaboration-reset-os-name-hint = Folosește din nou numele contului de utilizator al acestui computer
status-collaboration-name-os = Numele este din nou numele contului SO
status-collaboration-name-saved = Numele de colaborare a fost salvat
collaboration-name-error-empty = Comentariu invalid: autorul unui comentariu nu poate fi gol
# { $max } is the raw Unicode-scalar limit from the core validation rule.
collaboration-name-error-too-long = Comentariu invalid: autorul unui comentariu nu poate depăși { $max } caractere
collaboration-name-error-control = Comentariu invalid: autorul unui comentariu conține un caracter de control nesuportat

# Shortcut settings. Action/category/context arguments are stable select keys.
# { $action } is a stable ShortcutAction key, never a translated label.
shortcut-action-name = { $action ->
    [undo] Anulare
    [redo] Reface
    [copy-adjustments] Copiază ajustările
    [paste-adjustments] Lipește ajustările
    [new-layer] Strat nou
    [group-layers] Grupează straturile
    [ungroup-layers] Degrupează straturile
    [duplicate-layer] Duplică stratul
    [toggle-layer] Arată sau ascunde stratul
    [brush-size-down] Micșorează pensula
    [brush-size-up] Mărește pensula
    [previous-photo] Fotografia anterioară
    [next-photo] Fotografia următoare
    [show-before] Arată înainte
    [toggle-compare] Compară înainte și după
    [toggle-filmstrip] Peliculă
    [toggle-mask-overlay] Suprapunere mască
    [toggle-focus-points] Puncte de focalizare
    [show-camera-jpeg] JPEG de cameră
    [toggle-focus-mode] Mod focalizare
    [toggle-second-window] A doua fereastră
    [tool-cursor] Instrument cursor
    [tool-crop] Instrument decupare
    [tool-brush] Instrument pensulă
    [tool-dodge-burn] Dodge and burn
    [tool-repair] Instrument reparare
    [tool-grey] Alege gri neutru
    [show-grid] Grilă
    [show-loupe] Lupă
    [compare-photos] Compară două fotografii
    [select-all] Selectează toate fotografiile
    [open-photo] Deschide fotografia
    [rating-0] Evaluare: fără stele
    [rating-1] Evaluare: 1 stea
    [rating-2] Evaluare: 2 stele
    [rating-3] Evaluare: 3 stele
    [rating-4] Evaluare: 4 stele
    [rating-5] Evaluare: 5 stele
    [flag-pick] Steguleț: ales
    [flag-reject] Steguleț: respins
    [flag-none] Steguleț: niciunul
    [label-red] Etichetă: roșu
    [label-orange] Etichetă: portocaliu
    [label-yellow] Etichetă: galben
    [label-green] Etichetă: verde
    [label-blue] Etichetă: albastru
    [label-purple] Etichetă: violet
    [label-magenta] Etichetă: magenta
    [capture] Fă o fotografie cu camera
    [delete] Șterge (strat, reparare sau fotografie)
    [cancel] Anulează sau închide
    [import] Importă fotografii
    [export] Exportă fotografii
   *[settings] Setări
}
# { $category } is a stable ShortcutCategory key, never a translated label.
shortcut-category-name = { $category ->
    [general] General
    [library] Bibliotecă
    [rating-flags-labels] Evaluare, stegulețe și etichete
    [edit] Editare
    [tools] Instrumente
    [layers] Straturi
   *[view] Vizualizare
}
# { $context } is a stable shortcut-context key.
shortcut-context = { $context ->
    [library] în Bibliotecă
    [develop] în Editare
   *[everywhere] { "" }
}
shortcut-search = Căutare
shortcut-reset-all = Resetează tot
shortcut-export-hint = Salvează scurtăturile ca fișier pentru alt computer
shortcut-same-key-hint = Aceeași tastă poate face lucruri diferite în Bibliotecă și în Editare.
shortcut-nothing-found = Nimic găsit
shortcut-press-key = Apasă o tastă…
shortcut-no-key = Nicio tastă
shortcut-no-binding = Niciuna
shortcut-choose-key-hint = Apasă pentru a alege altă tastă
# { $names } is rendered on demand from neutral actions by complete list messages.
shortcut-conflict-also-used = Folosită și pentru { $names }
# { $binding } is a technical key token; { $names } is a freshly rendered list.
shortcut-conflict-description = { $binding } este deja folosită pentru { $names }.
# { $names } is rendered on demand from neutral actions by complete list messages.
shortcut-conflict-take-hint = Atunci nu există nicio tastă pentru { $names }
# { $action } is the freshly rendered action label.
shortcut-conflict-take = Folosește-o pentru “{ $action }”
shortcut-choose-another-key = Alege altă tastă
# One quoted action name; { $name } is freshly rendered, not cached.
shortcut-list-one = “{ $name }”
# Two quoted action names; both values are freshly rendered, not cached.
shortcut-list-two = “{ $first }” și “{ $second }”
# A complete recursive list message; { $rest } is rendered on demand, not cached.
shortcut-list-many = “{ $first }” și { $rest }
shortcut-file-filter = Scurtături de tastatură
# { $path } is the raw export destination.
status-shortcuts-exported = Exportat în { $path }
error-shortcuts-export = Nu s-au putut exporta scurtăturile: { $technical-details }
status-shortcuts-imported = Scurtăturile au fost importate
error-shortcuts-import = Nu s-au putut importa scurtăturile: { $technical-details }
# Screen colors on the Settings Color page. Color-space names (sRGB, Display
# P3, Adobe RGB), ICC file names, physical screen names, and screen IDs are
# raw technical values and never translated. { $kind } is a stable app-side key.
settings-screen-colors-automatic = Automat
settings-screen-colors-hint = Culorile pe care le poate afișa ecranul tău
settings-screen-colors-profile-button = Profil…
settings-screen-colors-profile-hint = Folosește profilul unui ecran calibrat (fișier ICC)
settings-screen-colors-each-screen = Fiecare ecran are propria alegere. Pentru altul, mută mai întâi fereastra Lumenark acolo.
settings-screen-colors-note = { $kind ->
    [from-display-p3] macOS convertește culorile pentru fiecare ecran al tău, așa că nu ai nimic de ales. Le primește în Display P3, care conține mai multe culori decât sRGB.
    [from-srgb-macos] macOS convertește culorile pentru fiecare ecran al tău, așa că nu ai nimic de ales.
    [from-srgb] HDR sau gestionarea automată a culorilor este activă pentru acest ecran, așa că Windows convertește culorile. Alegerea ta se folosește din nou când ambele sunt oprite.
    [own-choice] Aceasta este alegerea ta, indiferent ce este setat în sistem.
    [probably-from-srgb] Desktopul tău convertește culorile pentru ecran și așteaptă sRGB. Alege altceva doar dacă știi că al tău nu face asta.
    [no-profile] Niciun profil de culoare nu este setat pentru acest ecran în sistem, așa că se folosește sRGB.
    [unusable] Profilul de culoare setat în sistem nu poate fi folosit, așa că se folosește sRGB.
   *[system-profile] Se folosește profilul de culoare setat pentru acest ecran în sistem.
}

# High dynamic range of a window. "HDR", "nits", "DisplayHDR 600", and version
# numbers are technical tokens. { $kind } is a stable app-side key; { $peak }
# is the raw base-10 brightness in nits; { $headroom } is pre-rounded by the
# app to preserve the legacy display exactly.
screens-hdr-button-name = HDR
screens-hdr-show-highlights = Arată lumini mai strălucitoare decât albul
screens-hdr-problem = { $kind ->
    [no-brighter] Acest ecran nu afișează nimic mai strălucitor decât albul.
    [off-windows] Acest ecran nu are HDR sau acesta este oprit în setările Windows, la Sistem > Afișare.
    [needs-wayland] Pe Linux, asta necesită un desktop cu Wayland, de exemplu GNOME 48 sau KDE Plasma 6.3 și mai nou.
    [desktop-unsupported] Desktopul tău nu acceptă asta. Necesită GNOME 48 sau KDE Plasma 6.3 și mai nou.
    [driver-too-old] HDR este oprit pentru acest ecran sau driverul plăcii grafice este prea vechi. Necesită Mesa 25.1 și mai nou sau unul recent de la NVIDIA.
   *[off-system] HDR este oprit în setările sistemului, la Ecrane, sau ecranul nu are deloc.
}
screens-hdr-peak-label = Cele mai strălucitoare lumini ale ecranului
screens-hdr-peak-unknown = Necunoscut
screens-hdr-peak-nits = { $peak } nits
screens-hdr-peak-hint = Desktopul tău nu spune asta. Este în datele tehnice ale ecranului, de exemplu 600 pentru DisplayHDR 600.
screens-hdr-headroom-note = Luminile sunt de până la { $headroom } ori mai strălucitoare decât albul. Soft proof-urile, miniaturile și fișierele pentru ecrane obișnuite nu au lumini mai strălucitoare.

# The color profile of a screen. { $technical-details } is the raw, untranslated
# diagnostic of the image or operating-system library.
error-screen-color-profile = Profilul de culoare al ecranului nu poate fi folosit: { $technical-details }

# The screen of the second window. Screen names, connectors, and pixel sizes
# are raw values; the app owns only their presentation. { $screen } is the raw
# label of a screen, { $name } and { $connector } its raw name and connector,
# and { $width }/{ $height } raw pixel counts without locale grouping.
screens-second-screen-desktop = Unde o pune desktopul
screens-second-screen-missing = { $screen }, neconectat
screens-second-screen-label = { $name } ({ $connector })
screens-second-screen-size = { $screen }, { $width } × { $height }
screens-second-screen-hint = Fereastra umple acest ecran când se deschide
status-second-screen-disconnected = Ecranul ferestrei secundare a fost deconectat

# The second window. The button label reuses library-second-window and the
# empty canvas reuses develop-no-photo-open. The product name in the titles is
# not translated; { $filename } is the raw file name of the open photo, and
# { $technical-details } a raw, untranslated diagnostic. The dash in the titles
# is an en dash with a space on each side, as before.
screens-second-window-button-hint = Arată fotografia într-o fereastră pentru alt ecran
screens-second-window-title-photo = { $filename } – Lumenark
screens-second-window-title-no-photo = Fereastră secundară – Lumenark
error-second-window-update = Nu s-a putut actualiza fereastra secundară: { $technical-details }
screens-second-window-full-screen-hint = Fără cadru
screens-second-window-full-screen = Ecran complet
screens-second-window-leave-full-screen = Ieși din ecran complet

# Pen pressure and the Settings Pen page. { $use } is a stable PressureUse
# key; the services crate keeps only its neutral English name, and the app
# maps the key to this message at its boundary. Device and tablet names stay
# raw.
pen-pressure-use = { $use ->
    [nothing] Nimic
    [size] Dimensiune
    [strength] Intensitate
   *[both] Dimensiune și intensitate
}
pen-pressure-use-hint = Ce se schimbă când apeși mai tare cu penița. Trăsăturile terminate rămân la fel.
pen-settings-brush-title = Pensulă
pen-settings-pressure-changes = Ce schimbă presiunea
pen-settings-feel = Senzație
pen-settings-feel-soft = Moale
pen-settings-feel-firm = Fermă
pen-settings-feel-hint = Cât de tare trebuie să apeși. Dublu clic pentru mijloc.
pen-settings-smallest-size = Cea mai mică dimensiune
pen-settings-smallest-size-hint = Dimensiunea pensulei la presiune foarte ușoară
pen-settings-smallest-size-disabled = Presiunea nu schimbă dimensiunea
pen-settings-smallest-strength = Cea mai mică intensitate
pen-settings-smallest-strength-hint = Intensitatea pensulei la presiune foarte ușoară
pen-settings-smallest-strength-disabled = Presiunea nu schimbă intensitatea
pen-settings-smooth-strokes = Trăsături netezite
pen-settings-smooth-strokes-hint = Netezește o mână care tremură. Linia urmează penița mai târziu.
pen-settings-try-title = Încearcă penița
pen-settings-second-window-title = Fereastră secundară
pen-settings-touch-title = Atingere
pen-settings-fingers-move = Degetele mișcă și măresc fotografia
pen-settings-fingers-move-hint = Altfel, ele pictează. Palma este ignorată cât timp se folosește o peniță.
pen-settings-found-tablets-title = Tablete găsite
pen-settings-tablet-keys-title = Taste și rotiță ale tabletei

# The tablets and the current pen state. { $platform } is a stable key:
# windows, macos, or other. Device names are raw. { $capabilities } is a
# stable key of the reported capability set, in the fixed order pressure,
# tilt, eraser. { $button } is a stable PenButton key. The held-button
# messages are complete, so Rust never joins translated fragments; there are
# at most three buttons.
pen-no-tablets-help = { $platform ->
    [windows] Nicio tabletă găsită. Pe Windows, penițele funcționează ca un mouse; presiunea necesită „Windows Ink” în driverul tabletei.
    [macos] Nicio tabletă găsită. Pe macOS, Lumenark nu poate citi penițele încă; funcționează ca un mouse.
   *[other] Nicio tabletă găsită. Pe Wayland, desktopul trebuie să accepte protocolul tabletei. Pe X11, penițele funcționează ca un mouse. Dacă desktopul nu arată nicio tabletă în setările sale, driverul poate prezenta penița ca un mouse.
}
pen-device-capabilities = { $capabilities ->
    [none] nicio capabilitate raportată
    [pressure] presiune
    [tilt] înclinare
    [eraser] radieră
    [pressure-tilt] presiune, înclinare
    [pressure-eraser] presiune, radieră
    [tilt-eraser] înclinare, radieră
   *[pressure-tilt-eraser] presiune, înclinare, radieră
}
pen-now-label = Penița acum:
pen-now-away = departe
pen-now-tip = vârf
pen-now-eraser = radieră
pen-button-name = { $button ->
    [tip] Vârf
    [lower] Butonul inferior
   *[upper] Butonul superior
}
pen-now-buttons-one = ({ $first })
pen-now-buttons-two = ({ $first }, { $second })
pen-now-buttons-three = ({ $first }, { $second }, { $third })

# The field to try the pen. { $percent } is pre-formatted in Rust to preserve
# the legacy display exactly, without locale grouping. { $platform } is a
# stable key: windows, macos, or other.
pen-trial-draw-here = Desenează aici. Fotografia nu se schimbă.
pen-trial-clear = Șterge
pen-trial-pressure = Presiune { $percent } %
pen-trial-no-pressure = Nu s-a găsit presiune
pen-no-pressure-help = { $platform ->
    [windows] Acesta a fost un mouse sau o peniță fără presiune. Pentru o peniță, activează „Windows Ink” în setările driverului tabletei.
    [macos] Pe macOS, Lumenark nu poate citi încă presiunea penițelor.
   *[other] Acesta a fost un mouse sau o peniță fără presiune. Lumenark citește presiunea pe Wayland, nu încă pe X11. Dacă desktopul nu arată nicio tabletă în setările sale, driverul poate prezenta penița ca un mouse.
}

# The tablet toolbar of the second window. { $tools } is a stable TabletTools
# key. The repair, undo, redo, and full-screen hints reuse
# develop-tool-repair-help, library-undo, library-redo, and
# screens-second-window-full-screen (same concept and exact English).
pen-tablet-tools = { $tools ->
    [with-pen] Când se folosește o peniță acolo
    [always] Întotdeauna
   *[never] Niciodată
}
pen-tablet-move-photo-hint = Mută fotografia
pen-tablet-brush-hint = Pictează masca stratului
pen-tablet-erase-hint = Șterge din mască
pen-tablet-slider-size = Dimensiune
pen-tablet-slider-strength = Intensitate
pen-tablet-mask-hint = Colorează în roșu masca stratului selectat

# The second-window settings on the Pen page. Screen names stay raw.
pen-second-window-description = Arată aceeași fotografie, pentru o tabletă cu ecran sau oricare alta. Desktopul trebuie să extindă ecranul principal, nu să îl oglindească.
pen-second-window-screen = Ecran
pen-second-window-tools = Instrumente
pen-second-window-tools-hint = Pensulă, radieră și reparare în fereastra secundară
pen-second-window-side-label = Partea instrumentelor
pen-second-window-side-left = Stânga
pen-second-window-side-right = Dreapta
pen-second-window-open-with-app = Deschide-o cu aplicația dacă ecranul este conectat
pen-second-window-open-with-app-disabled = Alege mai întâi un ecran
pen-second-window-show-pen = Arată penița și în fereastra principală
pen-second-window-main-follows = Fereastra principală arată aceeași parte a fotografiei
pen-second-window-main-follows-hint = Mărirea și mutarea în fereastra secundară fac la fel în cea principală
pen-second-window-close = Închide fereastra secundară
pen-second-window-open = Deschide fereastra secundară

# The keys and dials of a tablet. Tablet names are raw and stay the
# serialization keys; only their display labels are app-owned. { $use } is a
# stable DialUse key. { $platform } is a stable key: linux or other. { $kind }
# is a stable DialKind key: dial, ring, or strip. { $number } is pre-formatted
# in Rust to preserve the legacy display exactly.
pen-dial-use = { $use ->
    [nothing] Nimic
    [brush-size] Dimensiunea pensulei
    [brush-strength] Intensitatea pensulei
    [zoom] Zoom
    [photos] Fotografia următoare și cea anterioară
   *[history] Reface și anulează
}
pen-no-keys-help = { $platform ->
    [linux] Desktopul nu raportează taste sau rotiță. Face asta pe Wayland pentru tabletele pe care le cunoaște, cât timp acestea nu au altă utilizare în setările sale. Dacă un driver trimite comenzi rapide de tastatură pentru ele, alege-le în driver și caută-le sau schimbă-le aici:
   *[other] Pe acest sistem, driverul tabletei trimite comenzi rapide de tastatură pentru tastele și rotița sa. Alege-le în driver și caută-le sau schimbă-le aici:
}
pen-tablet-keys-shortcuts-button = Comenzi rapide…
pen-tablet-keys-hint = Apasă o tastă sau rotește rotița ca să o găsești aici. Între timp, nu fac nimic altceva.
pen-tablet-fallback-name = Tabletă
pen-dial-kind-name = { $kind ->
    [dial] Rotită
    [ring] Inel
   *[strip] Bandă
}
pen-dial-kind-name-numbered = { $kind ->
    [dial] Rotită { $number }
    [ring] Inel { $number }
   *[strip] Bandă { $number }
}
pen-key-name = Tastă { $number }
pen-key-action-nothing = Nimic

# AI capabilities and provider settings. Display keys are stable app-side
# values and are deliberately different from routing/serde keys. Product names,
# endpoints, model names, and provider origins remain raw values.
ai-capability-name = { $capability ->
    [denoise] Reducere zgomot
    [sharpen] Ascuțire
    [super-resolution] Super rezoluție
    [subject-masking] Mascare subiect
    [sky-masking] Mascare cer
    [background-masking] Mascare fundal
    [auto-tagging] Etichetare automată
    [culling-assist] Asistență la selectare
    [content-aware-remove] Eliminare după conținut
    [natural-language-edit] Editare în limbaj natural
   *[other] { $capability }
}
ai-feature-suggest-keywords = Sugerează cuvinte cheie
ai-provider-choice = { $provider ->
    [ollama-local] Cu Ollama
    [mistral-cloud] Cu Mistral AI ☁
    [claude-cloud] Cu Anthropic Claude ☁
    [openai-compatible] Cu alt server (compatibil OpenAI) ☁
   *[other] { $provider }
}
ai-provider-off = Dezactivat
ai-settings-empty-hint = Cuvintele cheie sugerate se adaugă cu „Sugerează cuvinte cheie” în Bibliotecă.
ai-introduction-ollama = Ollama este o aplicație gratuită care rulează modele AI pe computerul tău. Instaleaz-o de pe ollama.com și apoi un model care poate vedea fotografii, cum ar fi llava.
ai-introduction-mistral = Ai nevoie de un cont la Mistral AI, o companie din Franța, și de o cheie API de la console.mistral.ai. Mistral AI te poate taxa pentru fiecare fotografie.
ai-introduction-anthropic = Ai nevoie de un cont la Anthropic, o companie din SUA, și de o cheie API de la platform.claude.com. Anthropic te taxează pentru fiecare fotografie. Modelul claude-haiku-5-5 costă mult mai puțin decât cel implicit.
ai-introduction-openai-compatible = OpenAI și mulți alți furnizori, precum și programe pentru computerul tău, cum ar fi LM Studio. Majoritatea furnizorilor au nevoie de o cheie API și te taxează pentru fiecare fotografie.
ai-settings-address = Adresă
ai-settings-model = Model
ai-settings-endpoint-hint = Ca https://api.openai.com/v1
ai-settings-model-hint = Un model care poate vedea fotografii
ai-permission-local = Fotografiile rămân pe acest computer.
ai-permission-remote = ☁ Fotografiile sunt trimise la { $server }
ai-permission-explanation = Doar când ceri cuvinte cheie sau un asistent pe care îl permiți mai jos. Sunt copii reduse, fără locație și alte metadate. Furnizorul decide cât timp le păstrează.
ai-permission-allow = Permite trimiterea fotografiilor acolo
ai-permission-assistants = Asistenții pot trimite și ei fotografii acolo
ai-permission-assistants-hint = Pentru asistenții pe care i-ai conectat la Asistenți. Ei aleg fotografiile, iar furnizorul te poate taxa pentru fiecare
ai-api-key-label = Cheie API
ai-api-key-temporary = ✔ Păstrată până închizi Lumenark
ai-api-key-keychain = ✔ În brelocul de chei al acestui computer
ai-api-key-remove = Elimină cheia
ai-api-key-save = Salvează cheia
ai-check-connection = Verifică conexiunea
ai-check-no-photo-hint = Nu trimite nicio fotografie
# Complete health presentation. App-owned health prose is selected by stable
# keys; raw fallback diagnostics, model names, statuses, and installed-model
# lists remain named raw values. The healthy branch owns the check and space.
ai-check-health = { $works-kind ->
    [healthy] { "✔ " }
   *[unavailable] { "" }
}{ $health-kind ->
    [ready] Gata să folosești modelul { $model }
    [reachable-unknown] { $provider } poate fi contactat, dar nu spune dacă are { $model }
    [model-missing] { $provider } nu are modelul { $model }
    [model-cannot-see] Modelul { $model } nu poate vedea fotografii
    [ollama-status] Ollama a returnat starea { $status }
    [ollama-missing] Ollama nu are modelul { $model }. Instalează-l cu: ollama pull { $model }{"\u000A"}Modele instalate: { $installed-kind ->
        [none] niciunul
       *[present] { $installed }
    }
   *[raw] { $technical-details }
}
ai-choose-provider-first = Alege mai întâi în setări cum să sugerezi cuvinte cheie
ai-allow-photos-first = Permite mai întâi în setări trimiterea fotografiilor la furnizor
ai-no-catalog-open = Niciun catalog deschis
# The problem is rendered from its own stable source on every rebuild.
ai-keywords-provider-error = Nu se pot sugera cuvinte cheie: { $problem-kind ->
    [none] { "" }
   *[present] { $problem }
}
ai-key-remove-failed = Cheia API nu a putut fi ștearsă din brelocul de chei: { $kind ->
    [missing] Cheia API nu este pe acest computer. Introdu-o din nou în setări
    [locked] Brelocul de chei al acestui computer este blocat sau indisponibil
    [not-working] Brelocul de chei al acestui computer nu funcționează
   *[raw] { $technical-details }
}
# Stable app-owned configuration and keychain failures.
ai-config-enter-address = Introdu mai întâi adresa
ai-config-invalid-address = Aceasta nu este o adresă
ai-config-invalid-endpoint = { $endpoint } nu este o adresă
ai-config-enter-model = Introdu numele unui model care poate vedea fotografii
ai-config-invalid-model = Acesta nu este numele unui model
ai-config-enter-api-key = Introdu mai întâi cheia ta API
ai-config-insecure-api-key-address = Adresa trebuie să înceapă cu https://, altfel alții ar putea citi cheia API
ai-config-invalid-api-key-characters = Cheia API conține caractere invalide
ai-config-provider-not-set-up = Furnizorul { $provider } nu este configurat
ai-keychain-missing = Cheia API nu este pe acest computer. Introdu-o din nou în setări
ai-keychain-locked = Brelocul de chei al acestui computer este blocat sau indisponibil
ai-keychain-not-working = Brelocul de chei al acestui computer nu funcționează
ai-keychain-raw = { $technical-details }
ai-error-no-photo = Nu există nicio fotografie
# Complete hosted/Ollama operation errors. App-owned wrappers are selected by
# stable operation keys. Provider/reqwest payloads stay raw technical details;
# optional-detail punctuation and all other wording belong to this message.
ai-operation-error = { $kind ->
    [timeout] { $server } nu a răspuns la timp
    [unreachable] { $server } nu poate fi contactat. Verifică adresa și conexiunea la internet
    [too-much-data] { $server } a trimis prea multe date
    [no-usable-answer] { $provider } nu a trimis un răspuns utilizabil
    [declined] { $provider } a refuzat această fotografie
    [key-required] { $provider } are nevoie de o cheie API. Introdu-o în setări
    [key-rejected] { $provider } nu acceptă cheia API. Verific-o în setări
    [no-credit] Contul tău la { $provider } nu are credit{ $detail-kind ->
        [none] { "" }
       *[present] { ": " }{ $technical-details }
    }
    [not-allowed] { $provider } nu permite asta cu cheia ta API{ $detail-kind ->
        [none] { "" }
       *[present] { ": " }{ $technical-details }
    }
    [model-or-address-wrong] { $provider } nu are modelul { $model } sau adresa este greșită{ $detail-kind ->
        [none] { "" }
       *[present] { ": " }{ $technical-details }
    }
    [too-many-requests] { $provider } a primit prea multe cereri sau creditul tău s-a terminat{ $detail-kind ->
        [none] { "" }
       *[present] { ": " }{ $technical-details }
    }
    [moved] { $provider } s-a mutat. Introdu noua sa adresă în setări
    [server-problem] { $provider } are o problemă în acest moment ({ $status }){ $detail-kind ->
        [none] { "" }
       *[present] { ": " }{ $technical-details }
    }
    [rejected-photo] { $provider } a respins fotografia ({ $status }){ $detail-kind ->
        [none] { "" }
       *[present] { ": " }{ $technical-details }
    }
    [ollama-health-unreachable] Nu se poate contacta Ollama la { $endpoint }. Instalează-l de pe ollama.com și pornește-l
    [ollama-health-invalid-response] Răspuns invalid de la Ollama: { $technical-details }
    [ollama-generate-unreachable] Nu s-a putut contacta Ollama la { $endpoint }: { $technical-details }. Rulează `ollama serve`?
    [ollama-model-missing] Eroare Ollama { $status }: { $technical-details }
    [ollama-provider-status] Eroare Ollama { $status }: { $technical-details }
    [ollama-invalid-json] JSON invalid de la Ollama: { $technical-details }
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
ai-error-unsupported-capability = Furnizorul „{ $provider }” nu acceptă capabilitatea { $capability ->
    [denoise] Reducere zgomot
    [sharpen] Ascuțire
    [super-resolution] Super rezoluție
    [subject-masking] Mascare subiect
    [sky-masking] Mascare cer
    [background-masking] Mascare fundal
    [auto-tagging] Etichetare automată
    [culling-assist] Asistență la selectare
    [content-aware-remove] Eliminare după conținut
    [natural-language-edit] Editare în limbaj natural
   *[other] { $capability }
}
ai-error-no-keywords = Răspunsul nu are cuvinte cheie
ai-error-cancelled = operație anulată
ai-error-no-provider = niciun furnizor atribuit pentru capabilitatea { $capability ->
    [denoise] Reducere zgomot
    [sharpen] Ascuțire
    [super-resolution] Super rezoluție
    [subject-masking] Mascare subiect
    [sky-masking] Mascare cer
    [background-masking] Mascare fundal
    [auto-tagging] Etichetare automată
    [culling-assist] Asistență la selectare
    [content-aware-remove] Eliminare după conținut
    [natural-language-edit] Editare în limbaj natural
   *[other] { $capability }
}

# AI auto-tagging. The summary is one complete message: Rust supplies stable
# presence keys and numeric operands, never translated fragments or punctuation.
ai-keyword-wait = Așteaptă celelalte fotografii sau oprește căutarea de cuvinte cheie
ai-keyword-start = Se caută cuvinte cheie pentru { $count ->
    [one] { $count } fotografie
    [few] { $count } fotografii
   *[other] { $count } de fotografii
} cu { $provider }…
ai-tag-summary = { $tagged-kind ->
    [zero] Nu s-au adăugat cuvinte cheie
   *[nonzero] S-au adăugat cuvinte cheie la { $tagged ->
        [one] { $tagged } fotografie
        [few] { $tagged } fotografii
       *[other] { $tagged } de fotografii
    }
}{ $stopped-kind ->
    [stopped] , și s-a oprit înainte de a termina toate cele { $total }
   *[running] { "" }
}{ $problem-kind ->
    [none] { "" }
   *[present] . { $failed ->
        [one] { $failed } fotografie a eșuat
        [few] { $failed } fotografii au eșuat
       *[other] { $failed } de fotografii au eșuat
    }: { $problem }
}
ai-keyword-progress-hint = Se caută cuvinte cheie cu { $provider }
ai-keyword-progress-count = { $done } din { $total }
ai-keyword-cloud-provider = ☁ { $provider }
ai-keyword-cloud-hint = Fotografiile sunt trimise la { $server }

# The assistant audit-log window. Known tool and outcome keys are app-owned;
# unknown tool names and detail payloads stay raw MCP/audit contract data.
assistant-log-window-title = Modificări făcute de asistenți
assistant-log-description = Ce au făcut asistenții în această bibliotecă, cele mai recente primele. Editările unei fotografii pot fi anulate în Editare.
assistant-log-read-error = Nu s-au putut citi modificările: { $technical-details }
assistant-log-empty = Asistenții nu au modificat nimic încă
assistant-log-only-last = Sunt afișate doar ultimele { $count }.
assistant-log-title = { $tool ->
    [rating] Evaluare
    [color-label] Etichetă de culoare
    [flag] Steguleț
    [keywords] Cuvinte cheie
    [new-folder] Folder nou
    [custom-fields] Câmpuri personalizate
    [preset] Preset
    [new-layer] Strat nou
    [layer] Strat
    [import-started] Import început
    [import-stopped] Import oprit
    [import-ended] Import încheiat
    [asked-for-keywords] A cerut cuvinte cheie
    [ai-keywords] Cuvinte cheie AI
    [ai-denoise] Eliminare zgomot AI
    [server-settings] Setările serverului
   *[other] { $tool }
}
assistant-log-title-value = { $tool ->
    [rating] Evaluare: { $value }
    [color-label] Etichetă de culoare: { $value }
    [flag] Steguleț: { $value }
    [keywords] Cuvinte cheie: { $value }
    [new-folder] Folder nou: { $value }
    [preset] Preset: { $value }
    [new-layer] Strat nou: { $value }
    [layer] Strat: { $value }
    [import-started] Import început: { $value }
    [import-ended] Import încheiat: { $value }
    [asked-for-keywords] A cerut cuvinte cheie: { $value }
    [ai-keywords] Cuvinte cheie AI: { $value }
    [ai-denoise] Eliminare zgomot AI: { $value }
   *[other] { $tool }: { $value }
}
assistant-log-outcome = { $outcome ->
    [started] Nu s-a terminat încă
    [partial] Doar o parte a funcționat
    [error] Eșuat
    [rejected] Refuzat, nimic nu s-a schimbat
    [unknown] Întrerupt, poate a modificat ceva
   *[other] { $outcome }
}
assistant-log-photos-more = { $count ->
    [one] { $count } fotografie sau mai multe
    [few] { $count } fotografii sau mai multe
   *[other] { $count } de fotografii sau mai multe
}
assistant-log-show = Arată
assistant-log-show-hint = Selectează aceste fotografii în Bibliotecă
assistant-log-disabled-import = Termină mai întâi importul sau comparația
assistant-log-disabled-missing = Biblioteca nu mai are aceste fotografii
assistant-log-no-photos = Nicio fotografie
assistant-log-details = { $tool}{ "\u000A" }{ $detail }

# Lumenark Hub settings, connection, setup, and recovery. Raw server addresses,
# versions, computer names, dates, codes, and unstructured diagnostics stay raw
# named values. Stable select keys are app-side values, never English text.
hub-settings-title = Lumenark Hub
hub-settings-description = Un server administrat de tine sau de cineva cunoscut, pentru galerii și proiecte partajate. Lumenark funcționează complet și fără el.
hub-settings-toggle = Folosește un Lumenark Hub
hub-status-waiting = Se așteaptă Hub-ul…
hub-field-server = Server
hub-field-port = Port
hub-address-https-hint = Lumenark se conectează prin HTTPS. Lasă portul gol dacă nu îl știi.
hub-button-connect = Conectează
hub-setup-found = ✔ S-a găsit Hub { $version }. Cum vrei să conectezi acest computer?
hub-setup-kind-first = Hub-ul este nou
hub-setup-kind-add = Am alt computer
hub-setup-kind-join = Am fost invitat
hub-setup-kind-recover = Mi-am pierdut computerele
hub-setup-desc-first = Acesta devine primul computer al Hub-ului. Primești un cod de recuperare pe care trebuie să îl păstrezi într-un loc sigur.
hub-setup-desc-add = Deschide această pagină pe un computer deja conectat, alege „Adaugă un computer” și introdu codul aici. Acest computer primește apoi toate drepturile tale.
hub-setup-desc-join = Introdu codul pe care ți l-a dat cineva pentru proiectul său. Codurile funcționează o singură dată, timp de 15 minute.
hub-setup-desc-recover = Introdu codul tău de recuperare. Toate celelalte computere ale tale își pierd accesul. Codul funcționează o singură dată și primești unul nou.
hub-field-recovery-code = Cod de recuperare
hub-field-code = Cod
hub-field-computer-name = Numele acestui computer
hub-field-your-name = Numele tău
hub-field-your-name-hint = Alții îl văd
hub-button-set-up = Configurează Hub-ul
hub-button-connect-computer = Conectează acest computer
hub-button-join-project = Alătură-te proiectului
hub-button-recover = Recuperează accesul
hub-connected-server = Server: { $server }
hub-button-change-server = Schimbă…
hub-status-connected = ✔ Conectat, versiunea { $version }
hub-guest-description = Acest Hub aparține altcuiva. Poți participa la proiectele lui, dar nu îți poți partaja propriile proiecte sau publica galerii.
hub-computers-guest = Computerele tale cu acces:
hub-computers-owner = Computere cu acces:
hub-computer-since = din { $date }
hub-computer-this = Acest computer
hub-warning-lost-code = Nu ai un cod de recuperare care funcționează, pentru că răspunsul Hub-ului cu acesta s-a pierdut. Creează unul nou, ca să nu îți pierzi accesul.
hub-button-add-computer = Adaugă un computer
hub-button-add-computer-hint = Pentru altă persoană, partajează un proiect și invit-o acolo
hub-button-new-recovery-code = Cod de recuperare nou…
hub-button-new-recovery-code-hint = Dacă nu îl găsești pe al tău sau altcineva l-a văzut
hub-button-disconnect = Deconectează acest computer
hub-button-disconnect-local = Deconectează fără a anunța Hub-ul
hub-button-disconnect-local-hint = Șterge cheia de pe acest computer. Hub-ul încă listează computerul până îl elimini de pe altul
hub-pairing-code-label = Introdu acest cod pe celălalt computer:
hub-pairing-code-expiry = Funcționează o singură dată, timp de încă { $minutes } minute.
hub-pairing-code-warning = Doar pentru computerele tale: oricine are acest cod primește toate drepturile tale.
hub-question-remove-title = Elimină „{ $name }”?
hub-question-remove-text = Își pierde imediat accesul la Hub. Fotografiile și editările lui rămân pe el.
hub-question-disconnect-title = Deconectezi acest computer?
# The only-kind select owns the conditional sentence and its leading space.
hub-question-disconnect-text = Acest computer își pierde accesul la Hub. Fotografiile și editările tale rămân aici.{ $only-kind ->
    [only] { " " }Este singurul computer cu acces, așa că te poți întoarce doar cu codul de recuperare.
   *[other] { "" }
}
hub-question-change-server-title = Schimbi serverul?
hub-question-change-server-text = Alt server necesită propria configurare, iar proiectele partajate nu se mai sincronizează. Acest computer își păstrează accesul la cel curent. Dacă nu vrei asta, deconectează-l mai întâi.
hub-question-new-recovery-code-title = Creezi un cod de recuperare nou?
hub-question-new-recovery-code-text = Cel pe care îl ai acum nu mai funcționează imediat. Toate computerele își păstrează accesul.
hub-button-disconnect-confirm = Deconectează
hub-button-create-confirm = Creează
hub-recovery-code-title = Salvează codul tău de recuperare
hub-recovery-code-description = Dacă îți pierzi vreodată toate computerele, acest cod este singura cale înapoi la Hub-ul tău. Cele anterioare nu mai funcționează. Nu este afișat din nou, iar Lumenark nu îl stochează.
hub-recovery-code-saved-toggle = Am salvat codul într-un loc sigur
hub-button-done = Gata
hub-status-disconnected = Acest computer este deconectat de la Hub
hub-status-disconnected-removal = Deconectat. Elimină acest computer și de pe lista de pe altul
hub-status-connected-success = Acest computer este conectat la Hub
# Problem wrappers. The inner problem is rendered fresh from its own stable
# source on every display, never cached as a prelocalized fragment.
hub-problem-uncertain-setup = { $problem }. Poate a funcționat oricum, așa că încearcă din nou
hub-problem-name-not-saved = Hub-ul nu a primit numele tău. Salvează-l din nou. { $problem }
hub-problem-key-refused-access-lost = Hub-ul nu mai acceptă cheia acestui computer. Conectează-l din nou. Fotografiile și editările tale sunt încă aici

# Structured HubError variants mapped at the app boundary. String payloads are
# classified by their production origin, never by matching English display
# text. Raw payloads stay technical details.
# kind is a stable AddressProblem key; server and host are raw values.
hub-error-address = { $kind ->
    [empty] Introdu adresa serverului
    [invalid] „{ $server }” nu este adresa unui server
    [has-credentials] Adresa nu trebuie să conțină nume de utilizator sau parolă
    [has-extra] Introdu doar serverul, ca { $host }, fără ce vine după el
    [needs-https] Lumenark se conectează doar prin HTTPS, altfel alții din rețea ar putea citi cheia. Hub-ul are nevoie de un certificat
    [invalid-port] Portul trebuie să fie între 1 și 65535
   *[other] { $kind }
}
# kind is a stable ConnectionProblem key; server is the raw origin.
hub-error-connection = { $kind ->
    [disconnected] { $server } a încheiat conexiunea
    [certificate] Acest computer nu are încredere în certificatul lui { $server }. Instalează certificatul în sistemul de operare sau verifică adresa
    [timeout] { $server } nu a răspuns la timp
    [unreachable] { $server } nu poate fi contactat. Verifică adresa și conexiunea
   *[raw] { $technical-details }
}
hub-error-not-a-hub = Nu există niciun Lumenark Hub la { $server }. Verifică adresa și portul
hub-error-hub-is-newer = Acest Hub este prea nou pentru această versiune de Lumenark. Actualizează Lumenark (Hub { $version })
hub-error-hub-is-older = Acest Hub este prea vechi pentru această versiune de Lumenark. Actualizează Hub-ul (Hub { $version })
hub-error-key-refused = Hub-ul nu mai acceptă cheia acestui computer. Conectează-l din nou
hub-error-already-set-up = Acest Hub este deja configurat. Adaugă acest computer cu un cod de la unul conectat
hub-error-invalid-code = Codul este greșit, a fost folosit sau a expirat. Cere unul nou
hub-error-not-allowed = Nu ai permisiunea să faci asta. Întreabă proprietarul Hub-ului
hub-error-needs-https = Hub-ul nu acceptă conexiuni fără HTTPS
hub-error-busy = Hub-ul a primit prea multe cereri. Încearcă din nou peste { $seconds } secunde
hub-error-not-found = Hub-ul nu mai are asta
hub-error-access-ended = Nu mai ai acces la acest proiect
hub-error-not-ready = Fișierul nu este încă în Hub
hub-error-too-large = Hub-ul nu acceptă fișiere de această dimensiune
hub-error-refused = Hub-ul nu a putut face asta: { $technical-details }
hub-error-hub = Hub-ul are o problemă: { $technical-details }
hub-error-local = { $technical-details }

# App-owned Plugin window and effect chrome. Plugin manifest and parameter
# values are raw named arguments, never text for the catalog to translate.
plugin-settings-hint = Pluginurile adaugă efecte, pe care le folosești ca straturi. Nu îți pot citi fișierele și nu pot folosi rețeaua.
plugin-install = Instalează…
plugin-install-hint = Alege un fișier .wasm
plugin-none-installed = Nu este instalat niciun plugin.
# name is the raw file name; technical-details is the raw file diagnostic.
plugin-file-problem = { $name }: { $technical-details }
# name is the raw manifest name supplied by the plugin.
plugin-status-installed = S-a instalat pluginul „{ $name }”
plugin-status-updated = S-a actualizat pluginul „{ $name }”
plugin-effect-menu = Efect
plugin-effect-menu-empty = Efectele provin din pluginuri
# technical-details is the raw effect diagnostic, not a translated fragment.
plugin-effect-warning = Acest efect nu funcționează: { $technical-details }. Fotografia este afișată fără el. Ca să exporți fotografia, ascunde acest strat.
# name and id are the raw saved effect name and plugin ID.
plugin-effect-missing = { $name } ({ $id })
plugin-error-change-effect = Nu s-a putut schimba efectul: { $technical-details }
plugin-enabled-hint = Dacă pluginul poate fi folosit
plugin-remove-confirmation = Fotografiile cu acest efect sunt apoi afișate fără el. Pot fi exportate doar dacă stratul este ascuns.
plugin-remove-confirm = Elimină pluginul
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
plugin-file-filter = Pluginuri
# The raw parameter name passes through unchanged; the slider owns the hint.
plugin-parameter-name = { $name }
# Unstructured app, OS, and task diagnostics remain verbatim technical details.
plugin-error-raw = { $technical-details }
# Structured PluginError kinds. The English text includes the legacy
# ServiceError::Plugin wrapper; payloads remain raw technical details.
plugin-error-not-a-plugin = Pluginul nu poate fi folosit: acesta nu este un plugin pentru Lumenark
plugin-error-manifest = Pluginul nu poate fi folosit: descrierea pluginului este greșită: { $technical-details }
plugin-error-too-new = Pluginul nu poate fi folosit: pluginul are nevoie de o versiune mai nouă de Lumenark
plugin-error-access = Pluginul nu poate fi folosit: pluginul cere acces la ceva ce Lumenark nu permite: { $technical-details }
plugin-error-incomplete = Pluginul nu poate fi folosit: pluginul este incomplet: { $technical-details }
plugin-error-damaged = Pluginul nu poate fi folosit: pluginul este deteriorat: { $technical-details }
plugin-error-too-slow = Pluginul nu poate fi folosit: pluginul a durat prea mult
plugin-error-stopped = Pluginul nu poate fi folosit: pluginul s-a oprit cu o eroare: { $technical-details }
