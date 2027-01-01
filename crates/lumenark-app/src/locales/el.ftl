# lumenark: tag = el
# lumenark: autonym = Ελληνικά
# lumenark: script = Grek
# lumenark: direction = ltr
# lumenark: origin = ai-assisted
# lumenark: review = unreviewed
# lumenark: technical = validated

# The main window title. The product name is not translated.
main-window-title = Lumenark

# The main window title of a development build, which uses its own catalog and
# settings. The suffix tells development builds apart.
main-window-title-development = Lumenark (ανάπτυξη)

# The title of the app-owned startup error dialog. Native buttons and window
# chrome follow the operating system, not this catalog.
startup-error-title = Lumenark

# The message wrapper of the app-owned startup error dialog.
# { $technical-details } is the raw, untranslated diagnostic of the operating
# system or a library. It is identified as technical details and is never
# claimed as translated.
startup-error-description = Το Lumenark έπρεπε να κλείσει: { $technical-details }

# Application shell and status foundation. Product names, credit names,
# license identifiers, URLs, paths, and raw diagnostics are not translated.
status-ready = Έτοιμο
# { $technical-details } is why the graphics card cannot be used.
status-uses-cpu = Χρήση του πιο αργού αποδότη CPU ({ $technical-details })
status-without-effect = Το εφέ «{ $name }» δεν μπορεί να χρησιμοποιηθεί: { $technical-details }
error-folder-open = Αποτυχία ανοίγματος του φακέλου: { $technical-details }
status-with-technical-details = { $status } — { $technical-details }
app-version = Έκδοση { $version }
settings-label = Ρυθμίσεις
shortcut-hint = { $action } ({ $shortcut })
menu-settings = Ρυθμίσεις…
menu-plugins = Πρόσθετα…
menu-galleries = Γκαλερί…
menu-shared-projects = Κοινόχρηστα έργα…
menu-import-history = Ιστορικό εισαγωγών…
menu-assistant-changes = Αλλαγές από βοηθούς…
menu-catalog-backup = Αντίγραφο ασφαλείας καταλόγου…
menu-about = Σχετικά…
menu-exit = Έξοδος
menu-tooltip = Μενού
module-library = Βιβλιοθήκη
module-develop = Επεξεργασία
module-export = Εξαγωγή
module-print = Εκτύπωση
module-export-hint-library = Επιλέξτε πρώτα τις φωτογραφίες για εξαγωγή
module-export-hint-photo = Ανοίξτε πρώτα μια φωτογραφία
about-title = Σχετικά με το Lumenark
about-credits = Συντελεστές
about-license = Άδεια:
about-home-page = Αρχική σελίδα
device-lost-saved = Η κάρτα γραφικών σταμάτησε να ανταποκρίνεται και το Lumenark πρέπει να κλείσει. Οι επεξεργασίες σας έχουν αποθηκευτεί. Παρακαλούμε ξεκινήστε ξανά το Lumenark.
device-lost-unsaved = Η κάρτα γραφικών σταμάτησε να ανταποκρίνεται και το Lumenark πρέπει να κλείσει. Οι τελευταίες σας επεξεργασίες δεν μπόρεσαν να αποθηκευτούν. Παρακαλούμε ξεκινήστε ξανά το Lumenark.
exit-save-error = Οι τελευταίες σας επεξεργασίες δεν μπόρεσαν να αποθηκευτούν: { $technical-details }
status-photo-count = { $count ->
    [one] { $count } φωτογραφία
   *[other] { $count } φωτογραφίες
}
status-video-opened = Το βίντεο είναι ανοιχτό στον προεπιλεγμένο αναπαραγωγό
error-video-play = Αποτυχία αναπαραγωγής του βίντεο: { $technical-details }
error-thumbnail-create = Αποτυχία δημιουργίας μικρογραφίας: { $technical-details }
error-catalog-read = Αποτυχία ανάγνωσης του καταλόγου: { $technical-details }
status-other-edits = Ο/η { $author } επεξεργάστηκε επίσης αυτή τη φωτογραφία. Αυτές οι επεξεργασίες είναι στο ιστορικό
status-other-edits-assistant = Ένας βοηθός επεξεργάστηκε επίσης αυτή τη φωτογραφία. Αυτές οι επεξεργασίες είναι στο ιστορικό
status-edits-saved-again = Οι επεξεργασίες αποθηκεύονται ξανά
error-edits-save-retry = Αποτυχία αποθήκευσης επεξεργασιών, νέα προσπάθεια: { $technical-details }
status-shared-photo-read-only = Δεν επιτρέπεται να επεξεργαστείτε αυτή τη φωτογραφία ενός κοινόχρηστου έργου. Δημιουργήστε ένα εικονικό αντίγραφο για να την επεξεργαστείτε
error-edits-read = Αποτυχία ανάγνωσης των επεξεργασιών: { $technical-details }
error-soft-proof = Η προεπισκόπηση εκτύπωσης είναι ανενεργή: { $technical-details }

# A damaged library. Paths and raw diagnostics are values.
recovery-checking = Έλεγχος της βιβλιοθήκης…
recovery-repairing = Επισκευή της βιβλιοθήκης. Μπορεί να διαρκέσει λίγα λεπτά…
recovery-replacing = Άνοιγμα της βιβλιοθήκης…
# { $kind } is a stable structured-kind key from BackupErrorInfo. The raw
# branch is an unstructured diagnostic and remains verbatim technical details.
# Every branch keeps the legacy "Details: " wrapper byte-identical.
recovery-reason = { $kind ->
    [restore-from-itself] Λεπτομέρειες: Αυτό το αρχείο είναι ο ίδιος ο κατάλογος. Επιλέξτε ένα αντίγραφο ασφαλείας
    [backup-missing] Λεπτομέρειες: Το αντίγραφο ασφαλείας εξαφανίστηκε: { $path }
    [damaged-copy] Λεπτομέρειες: Το αντίγραφο διαφέρει από το αρχικό αρχείο
    [catalog-unsupported-version] Λεπτομέρειες: Η έκδοση σχήματος καταλόγου { $found } είναι νεότερη από την υποστηριζόμενη έκδοση { $supported }
    [catalog-not-found] Λεπτομέρειες: Ο κατάλογος δεν βρέθηκε στη διαδρομή: { $path }
    [catalog-in-use] Λεπτομέρειες: Ο κατάλογος είναι σε χρήση
    [catalog-damaged] Λεπτομέρειες: Ο κατάλογος είναι κατεστραμμένος: { $technical-details }
   *[raw] Λεπτομέρειες: { $technical-details }
}
recovery-damaged-title = Η βιβλιοθήκη σας είναι κατεστραμμένη
recovery-damaged-text = Ένα μέρος του αρχείου με τη βιβλιοθήκη και τις επεξεργασίες σας δεν μπορεί να διαβαστεί. Οι φωτογραφίες σας δεν επηρεάζονται. Το Lumenark μπορεί να προσπαθήσει να το επισκευάσει και διατηρεί το κατεστραμμένο αρχείο.
recovery-damaged-open = Μπορείτε να συνεχίσετε χωρίς επισκευή, αλλά μπορεί να λείπουν φωτογραφίες, η ζημιά μπορεί να χειροτερέψει και ό,τι αλλάξετε τώρα μπορεί να χαθεί.
recovery-wait = Για να το επισκευάσετε, περιμένετε μέχρι να ολοκληρωθούν οι εισαγωγές, οι εξαγωγές και άλλες εργασίες.
recovery-repair = Προσπάθεια επισκευής
recovery-show-backups = Εμφάνιση αντιγράφων ασφαλείας…
recovery-not-now = Όχι τώρα
recovery-close = Κλείσιμο του Lumenark
recovery-try-again = Δοκιμή ξανά
recovery-incomplete-title = Η βιβλιοθήκη μπορεί να επισκευαστεί μόνο εν μέρει
recovery-saved-photos = { $count ->
    [one] { $count } φωτογραφία μπορεί να σωθεί.
   *[other] { $count } φωτογραφίες μπορούν να σωθούν.
}
recovery-lost-photos = { $count ->
    [one] Τουλάχιστον { $count } φωτογραφία χάνεται από τη βιβλιοθήκη. Το αρχείο της δεν επηρεάζεται και μπορείτε να την εισαγάγετε ξανά.
   *[other] Τουλάχιστον { $count } φωτογραφίες χάνονται από τη βιβλιοθήκη. Τα αρχεία τους δεν επηρεάζονται και μπορείτε να τις εισαγάγετε ξανά.
}
recovery-lost-edits = { $count ->
    [one] { $count } φωτογραφία επιστρέφει σε παλαιότερες επεξεργασίες ή δεν έχει καμία.
   *[other] { $count } φωτογραφίες επιστρέφουν σε παλαιότερες επεξεργασίες ή δεν έχουν καμία.
}
recovery-lost-others = { $count ->
    [one] Τουλάχιστον { $count } άλλη εγγραφή χάνεται, όπως ένα βήμα του ιστορικού, ένας φάκελος ή μια λέξη-κλειδί.
   *[other] Τουλάχιστον { $count } άλλες εγγραφές χάνονται, όπως βήματα του ιστορικού, φάκελοι ή λέξεις-κλειδιά.
}
recovery-left-projects = Τα κοινόχρηστα έργα αποσυνδέονται, ώστε να μην αφαιρεθεί τίποτα για τους άλλους. Μπορείτε να ξανασυνδεθείτε.
recovery-lost-files = Αρχεία των χαμένων φωτογραφιών
recovery-copy-files = Αντιγραφή λίστας
recovery-backup = Το τελευταίο καλό αντίγραφο ασφαλείας είναι από { $time }, με { $count ->
    [one] { $count } φωτογραφία.
   *[other] { $count } φωτογραφίες.
}
recovery-no-backup = Δεν υπάρχει καλό αντίγραφο ασφαλείας στον φάκελο αντιγράφων ασφαλείας.
recovery-kept = Το κατεστραμμένο αρχείο διατηρείται, ό,τι κι αν επιλέξετε.
recovery-use-repaired = Χρήση της επισκευασμένης βιβλιοθήκης
recovery-restore = Επαναφορά αυτού του αντιγράφου ασφαλείας
recovery-failed-title = Η βιβλιοθήκη δεν μπορεί να επισκευαστεί
recovery-empty = Έναρξη με άδεια βιβλιοθήκη…
recovery-empty-title = Έναρξη με άδεια βιβλιοθήκη;
recovery-empty-text = Οι φωτογραφίες παραμένουν εκεί που είναι και μπορείτε να τις εισαγάγετε ξανά. Η νέα βιβλιοθήκη δεν έχει τις επεξεργασίες, τις αξιολογήσεις, τους φακέλους και τις λέξεις-κλειδιά σας. Το κατεστραμμένο αρχείο διατηρείται.
recovery-empty-accept = Έναρξη κενού
recovery-status-repaired = Η βιβλιοθήκη επισκευάστηκε και δεν βρέθηκε απώλεια. Έχει { $count ->
    [one] { $count } φωτογραφία.
   *[other] { $count } φωτογραφίες.
} Το κατεστραμμένο αρχείο διατηρείται ως { $path }
recovery-status-replaced = Η βιβλιοθήκη είναι έτοιμη. Το κατεστραμμένο αρχείο διατηρείται ως { $path }

# Settings window, language selector, and literals owned by settings/window.rs.
# Text inside child settings pages is migrated with those pages.
settings-window-title = Ρυθμίσεις
settings-page-general = Γενικά
settings-page-appearance = Εμφάνιση
settings-page-import = Εισαγωγή
settings-page-metadata = Μεταδεδομένα
settings-page-collaboration = Συνεργασία
settings-page-color = Οθόνη και εκτύπωση
settings-page-pen = Πένα και tablet
settings-page-export = Εξαγωγή
settings-page-codecs = Κωδικοποιητές

# Codec settings. Provider/library names and versions stay raw at call sites.
# Availability and operation use stable domain keys.
codec-availability = { $status ->
    [built-in] Ενσωματωμένο
    [installed] Εγκατεστημένο
    [fallback] Εφεδρική συμβατότητα
    [not-offered] Δεν προσφέρεται
   *[missing] Λείπει
}
codec-operation = { $operation ->
    [opening] Άνοιγμα
   *[exporting] Εξαγωγή
}
codec-provider-built-in = Ενσωματωμένο
codec-provider-original-file-copy = Αντίγραφο αρχικού αρχείου
# { $provider } is a raw technical library name, never translated.
codec-provider-bundled = Συνοδευόμενο { $provider }
# This registry hint was historically the same bytes on every OS. Do not
# substitute the Library's intentionally OS-specific HEIC guidance.
codec-missing-heic-registry = Οι φωτογραφίες HEIC χρειάζονται libheif με αποκωδικοποιητή για HEVC. Στο Fedora, εγκαταστήστε το libheif-freeworld από το RPM Fusion· στο Ubuntu και Debian, τα libheif1 και libheif-plugin-libde265. Στη συνέχεια επανεκκινήστε την εφαρμογή
# Known non-missing capability details. Missing guidance reuses the shared
# LibraryMissingCodec messages and their stable MissingCodecKind mapping.
codec-detail = { $detail ->
    [always-available] Πάντα διαθέσιμο
    [installed] Εγκατεστημένο
    [jxl-installed] Εγκατεστημένο. Η κινούμενη εικόνα, το CMYK και τα spot χρώματα δεν υποστηρίζονται
    [avif-installed] Εγκατεστημένο. Η εξαγωγή HDR 10-bit χρησιμοποιεί τον συνοδευόμενο κωδικοποιητή
    [avif-fallback] Εφεδρική συμβατότητα: δεν βρέθηκε κωδικοποιητής AV1 συστήματος. Η εξαγωγή HDR 10-bit χρησιμοποιεί πάντα τον συνοδευόμενο κωδικοποιητή
    [dng-copy] Η εξαγωγή DNG αντιγράφει το αρχικό αρχείο
    [not-offered] Αυτή η λειτουργία δεν προσφέρεται
    [jxl-export-not-offered] Η εξαγωγή JPEG XL δεν προσφέρεται
    [heic-export-not-offered] Η εξαγωγή HEIC δεν προσφέρεται
    [raw-export-not-offered] Η εξαγωγή RAW δεν προσφέρεται· εξαγωγή σε JPEG, PNG, TIFF, WebP ή AVIF
    [video-opening-not-offered] Τα βίντεο διατηρούνται δίπλα στις φωτογραφίες· άλλα προγράμματα τα αναπαράγουν
   *[video-export-not-offered] Η εξαγωγή βίντεο δεν προσφέρεται
}
codec-format-video = Βίντεο
# The legacy English description contains literal backslash-n sequences, not
# newline characters. The Fluent string literals preserve those exact bytes.
codec-settings-description = Οι φωτογραφίες JPEG, PNG, TIFF και RAW είναι ενσωματωμένες. Τα HEIC, AVIF, WebP και JPEG XL χρησιμοποιούν τις βιβλιοθήκες κωδικοποιητών που είναι εγκατεστημένες σε αυτόν τον υπολογιστή, οπότε το τι ανοίγει εξαρτάται από το τι είναι εγκατεστημένο. Το Apple ProRAW έχει τον δικό του αποκωδικοποιητή JPEG XL μέσα στο Lumenark και δεν χρειάζεται libjxl. Μετά την εγκατάσταση ενός κωδικοποιητή, πατήστε Επανάληψη σάρωσης.
codec-settings-rescan = Επανάληψη σάρωσης
codec-settings-rescan-hint = Φορτώστε ξανά τις βιβλιοθήκες κωδικοποιητών, για παράδειγμα μετά την εγκατάσταση ενός
codec-settings-rescan-status = Οι βιβλιοθήκες κωδικοποιητών σαρώθηκαν ξανά
codec-settings-format-header = Μορφή
codec-settings-operation-header = Λειτουργία
codec-settings-status-header = Κατάσταση
codec-settings-provider-header = Πάροχος και οδηγίες
settings-page-backup = Αντίγραφο ασφαλείας
settings-page-ai = AI
settings-page-plugins = Πρόσθετα
settings-page-shortcuts = Συντομεύσεις
settings-metadata-creator = Δημιουργός και πνευματικά δικαιώματα
settings-metadata-custom-fields = Προσαρμοσμένα πεδία
settings-metadata-custom-templates = Πρότυπα για προσαρμοσμένα πεδία
settings-metadata-sidecars = Πλαϊνά αρχεία XMP
settings-color-screen = Χρώματα της οθόνης
settings-color-hdr = Υψηλό δυναμικό εύρος
settings-color-soft-proof = Προεπισκόπηση εκτύπωσης
settings-export-defaults-hint = Αυτές είναι οι ίδιες επιλογές με την Εξαγωγή. Χρησιμοποιούνται για κάθε φωτογραφία που εξάγεται χωρίς προεπιλογή.
language-title = Γλώσσα
language-system-default = Προεπιλογή συστήματος
catalog-label-source = { $autonym } · Πηγή
catalog-label-ai-draft = { $autonym } · Πρόχειρο AI
catalog-label-ai-assisted-reviewed = { $autonym } · Υποβοηθούμενο από AI · ελεγμένο
catalog-label-unreviewed = { $autonym } · Μη ελεγμένο
catalog-label-reviewed = { $autonym } · Ελεγμένο
language-catalog-not-loaded = Ο κατάλογος «{ $requested }» δεν μπόρεσε να φορτωθεί.
language-explicit-fallback = Το «{ $requested }» δεν είναι διαθέσιμο· χρησιμοποιείται { $active-name } ({ $active-tag }).
language-explicit-matched = Το «{ $requested }» αντιστοιχίζεται με { $active-name } ({ $active-tag }).
language-system-fallback = Καμία γλώσσα συστήματος δεν αντιστοιχεί σε εγκατεστημένο κατάλογο· χρησιμοποιείται { $active-name } ({ $active-tag }).
# The button opens the folder where users put language files.
language-open-folder = Άνοιγμα φακέλου γλωσσών
language-open-folder-hint = Τοποθετήστε αρχεία γλωσσών (.ftl) σε αυτόν τον φάκελο για να προσθέσετε ή να διορθώσετε μια γλώσσα και στη συνέχεια επιλέξτε ξανά τη γλώσσα
language-progress = { $translated } από { $total } κείμενα έχουν μεταφραστεί. Τα υπόλοιπα χρησιμοποιούν τα Αγγλικά.
# { $file } is the name of a language file, and { $technical-details } the untranslated reason.
language-file-broken = Το «{ $file }» δεν μπορεί να χρησιμοποιηθεί: { $technical-details }
language-file-says-english = Το «{ $file }» λέει ακόμα ότι είναι Αγγλικά. Αλλάξτε τις γραμμές στην κορυφή του που ξεκινούν με «# lumenark:»
language-file-right-to-left = Το «{ $file }» δεν μπορεί να χρησιμοποιηθεί: Το Lumenark δεν μπορεί να εμφανίσει κείμενο από δεξιά προς αριστερά ακόμα
language-file-outdated = { $count ->
    [one] Το «{ $file }» έχει 1 κείμενο που δεν ταιριάζει με αυτή την έκδοση του Lumenark. Χρησιμοποιούνται τα Αγγλικά για αυτό.
   *[other] Το «{ $file }» έχει { $count } κείμενα που δεν ταιριάζουν με αυτή την έκδοση του Lumenark. Χρησιμοποιούνται τα Αγγλικά για αυτά.
}
language-system-effective = Ενεργή γλώσσα: { $active-name } ({ $active-tag }).
settings-profiles-title = Προφίλ ρυθμίσεων
settings-profiles-description = Διαφορετικά σύνολα ρυθμίσεων, για παράδειγμα για το σπίτι και για ένα στούντιο.
settings-start-with = Έναρξη με
settings-show-filmstrip = Εμφάνιση της ταινίας κάτω από τη φωτογραφία
settings-read-ahead = Προανάγνωση της επόμενης και προηγούμενης φωτογραφίας
settings-read-ahead-hint = Ανοίγουν πιο γρήγορα, αλλά χρειάζονται έως 1 GB μνήμης
settings-histogram = Ιστόγραμμα
histogram-brightness = Φως
settings-show-photo-map = Εμφάνιση χάρτη για φωτογραφίες με τοποθεσία
settings-map-privacy = Ο χάρτης προέρχεται από το OpenStreetMap, το οποίο μπορεί να δει ποια περιοχή κοιτάζετε. Χωρίς τον χάρτη, το Lumenark δεν επικοινωνεί μαζί του και εξακολουθεί να εμφανίζει τις συντεταγμένες και την τοποθεσία.
settings-restore-panel-layout = Επαναφορά διάταξης πλαισίων
settings-restore-panel-layout-hint = Επαναφέρετε τα πλαίσια δίπλα στη φωτογραφία εκεί που ήταν αρχικά
status-panels-restored = Τα πλαίσια επέστρεψαν στις αρχικές τους θέσεις
settings-interface-title = Διεπαφή
settings-reset-interface = Επαναφορά διεπαφής…
settings-reset-interface-hint = Επιστροφή στην εμφάνιση του Lumenark όταν το ξεκινήσατε για πρώτη φορά
settings-reset-confirmation = Αυτό επαναφέρει το θέμα, το μέγεθος κειμένου, τα πλαίσια και τα μεγέθη τους, την ταινία, το ιστόγραμμα, το μέγεθος των μικρογραφιών, με τι ξεκινά το Lumenark και τη γλώσσα στην Προεπιλογή συστήματος. Αλλαγές του θέματος που δεν αποθηκεύσατε χάνονται.
settings-reset-preserved = Οι φωτογραφίες, οι επεξεργασίες, τα αποθηκευμένα θέματα, τα προφίλ ρυθμίσεων, οι συντομεύσεις και όλες οι άλλες ρυθμίσεις παραμένουν.
settings-reset-confirm = Επαναφορά
dialog-cancel = Άκυρο
status-interface-reset = Η διεπαφή φαίνεται όπως αρχικά
settings-import-description = Τι προτείνεται όταν εισάγετε φωτογραφίες. Μπορείτε να το αλλάξετε κάθε φορά.
settings-import-photos = Εισαγωγή φωτογραφιών
settings-new-raw = Νέες φωτογραφίες RAW
settings-sharpen-new-raw = Έναρξη με όξυνση και μείωση θορύβου
settings-sharpen-new-raw-hint = Οι κάμερες κάνουν το ίδιο στις φωτογραφίες JPEG τους. Η μείωση θορύβου εξαρτάται από την τιμή ISO. Οι φωτογραφίες που είναι ήδη στη βιβλιοθήκη δεν αλλάζουν.
settings-correct-lens-new-raw = Έναρξη με διορθωμένο φακό
settings-correct-lens-new-raw-hint = Χρησιμοποιεί τη βάση δεδομένων φακών ή ό,τι αποθήκευσε η κάμερα στη φωτογραφία. Οι φωτογραφίες που είναι ήδη στη βιβλιοθήκη δεν αλλάζουν.
settings-watched-folder = Φάκελος παρακολούθησης
settings-files = Αρχεία
settings-tethered-sessions = Συνδεδεμένες συνεδρίες

# Settings profiles. Profile names, setting names, paths, and missing-item
# diagnostics are values, not translated fragments.
profile-save-as-menu = Αποθήκευση ως προφίλ…
profile-none = Κανένα
profile-selected-changed = { $name } (αλλαγμένο)
profile-no-profiles = Δεν υπάρχουν προφίλ ακόμα
profile-save-as = Αποθήκευση ως…
profile-save-as-hint = Αποθηκεύστε όλες τις ρυθμίσεις και τη διάταξη των πλαισίων με ένα όνομα
profile-import = Εισαγωγή…
profile-import-hint = Προσθέστε ένα προφίλ από ένα αρχείο και χρησιμοποιήστε το
profile-undo-switch = Αναίρεση αλλαγής
profile-undo-switch-hint = Επαναφέρετε τις ρυθμίσεις που είχατε πριν
profile-always-start = Πάντα έναρξη με αυτό το προφίλ
profile-always-start-hint = Οι αλλαγές των ρυθμίσεων διατηρούνται μόνο αν ενημερώσετε το προφίλ
profile-name-hint = Όνομα
profile-rename = Μετονομασία
profile-rename-menu = Μετονομασία…
profile-replace = Αντικατάσταση
profile-save = Αποθήκευση
status-profile-previous-restored = Οι προηγούμενες ρυθμίσεις επέστρεψαν
status-profile-renamed = Μετονομάστηκε το προφίλ σε «{ $name }»
status-profile-deleted = Διαγράφηκε το προφίλ «{ $name }»
status-profile-start-with = Το Lumenark ξεκινά με το προφίλ «{ $name }»
status-profile-start-last = Το Lumenark ξεκινά με τις τελευταίες ρυθμίσεις
error-profile-use = Αποτυχία χρήσης του προφίλ: { $technical-details }
profile-rejected-settings = Αυτή η έκδοση του Lumenark δεν μπορεί να χρησιμοποιήσει: { $names }
error-profile-save = Αποτυχία αποθήκευσης του προφίλ: { $technical-details }
status-profile-applied = Χρησιμοποιούνται οι ρυθμίσεις του «{ $name }»
status-profile-saved = Αποθηκεύτηκε το προφίλ «{ $name }»
error-profiles-save = Αποτυχία αποθήκευσης των προφίλ: { $technical-details }
status-profile-exported = Εξήχθη στο { $path }
error-profile-export = Αποτυχία εξαγωγής του προφίλ: { $technical-details }
error-profile-import = Αποτυχία εισαγωγής του προφίλ: { $technical-details }
status-profile-imported = Εισήχθη το προφίλ «{ $name }»
profile-import-missing-header = Δεν υπάρχει σε αυτόν τον υπολογιστή, οπότε η δική σας ρύθμιση παραμένει:
# Settings-profile import missing-path problems. { $kind } is the stable
# MissingPathKind key selecting the branch; { $path } is the raw user path,
# never translated. Each branch renders "{label}: { $path }" byte-identical
# to the previous services Display format.
profile-import-missing-path = { $kind ->
    [screen-profile] Χρωματικό προφίλ οθόνης: { $path }
    [soft-proof-profile] Προφίλ για προεπισκόπηση εκτύπωσης: { $path }
    [export-color-profile] Χρωματικό προφίλ για εξαγωγές: { $path }
    [export-folder] Φάκελος για εξαγωγές: { $path }
    [import-folder] Φάκελος για εισαγωγές: { $path }
    [watched-folder] Φάκελος παρακολούθησης: { $path }
    [watched-destination] Φάκελος για φωτογραφίες του φακέλου παρακολούθησης: { $path }
    [tether-folder] Φάκελος για tethering: { $path }
   *[profile-import-missing-path-raw] { $path }
}
profile-update = Ενημέρωση
profile-update-hint = Αποθηκεύστε τις τρέχουσες ρυθμίσεις στο «{ $name }»
profile-update-disabled-hint = Οι ρυθμίσεις είναι ίδιες με αυτές του προφίλ
profile-more = Περισσότερα
profile-export-menu = Εξαγωγή…
profile-export-hint = Αποθηκεύστε το ως αρχείο για άλλον υπολογιστή. Περιέχει τα κείμενα δημιουργού και πνευματικών δικαιωμάτων σας και τα ονόματα φακέλων, αλλά όχι τις ρυθμίσεις για αντίγραφα ασφαλείας
profile-delete = Διαγραφή
profile-delete-hint = Οι τρέχουσες ρυθμίσεις παραμένουν ως έχουν
profile-file-filter = Προφίλ ρυθμίσεων

# Common black-point, soft-proof, and watermark controls. ICC/RGB/CMYK and
# "version 4" are technical tokens. Enum keys are stable app-side values.
settings-black-point-compensation = Αντιστάθμιση μαύρου σημείου
settings-black-point-compensation-hint = Κάνει τις σκιές λίγο πιο φωτεινές, επειδή καμία εκτύπωση δεν είναι τόσο σκούρα όσο μια οθόνη. Χωρίς αυτό, λεπτομέρειες σε πολύ σκούρες σκιές χάνονται. Οι αντιληπτικοί πίνακες νεότερων προφίλ (έκδοση 4) το κάνουν πάντα αυτό.
settings-soft-proof-enabled = Εμφάνιση της φωτογραφίας όπως θα φαινόταν εκτυπωμένη
settings-soft-proof-no-profile = Προφίλ: Κανένα προφίλ
settings-soft-proof-profile = Προφίλ: { $file-name }
settings-soft-proof-profile-hint = Το προφίλ ICC του εκτυπωτή και του χαρτιού, για RGB ή CMYK
file-filter-color-profiles = Χρωματικά προφίλ
settings-soft-proof-intent = Πρόθεση
rendering-intent = { $intent ->
   *[perceptual] Αντιληπτική
    [relative-colorimetric] Σχετική χρωματομετρική
}
settings-gamut-warning = Προειδοποίηση γκάμας
settings-gamut-warning-hint = Επισημάνετε χρώματα που ο εκτυπωτής δεν μπορεί να αναπαραγάγει.
settings-watermark-enabled = Υδατογράφημα στην εξαγωγή
settings-watermark-enabled-hint = Εφαρμόζεται σε κάθε εξαγωγή. Ένα υδατογράφημα έργου την παρακάμπτει.
settings-watermark-text = Κείμενο
settings-watermark-position = Θέση
settings-watermark-size = Μέγεθος
settings-watermark-size-value = { $scale } του πλάτους
settings-watermark-opacity = Αδιαφάνεια
settings-watermark-color = Χρώμα
watermark-position = { $position ->
   *[top-center] Πάνω κέντρο
    [top-left] Πάνω αριστερά
    [top-right] Πάνω δεξιά
    [center-left] Κέντρο αριστερά
    [center] Κέντρο
    [center-right] Κέντρο δεξιά
    [bottom-left] Κάτω αριστερά
    [bottom-center] Κάτω κέντρο
    [bottom-right] Κάτω δεξιά
}
watermark-color = { $color ->
   *[white] Λευκό
    [black] Μαύρο
}

# Assistant and before/after compare feedback. Zero uses a separate complete
# message because English plural rules have no numeric zero category.
status-assistant-changed-library = Ένας βοηθός άλλαξε τη βιβλιοθήκη
status-assistant-changed = { $count ->
    [one] Ένας βοηθός άλλαξε μια φωτογραφία
   *[other] Ένας βοηθός άλλαξε { $count } φωτογραφίες
}
status-assistant-edited-photo = Ο/η { $author } επεξεργάστηκε αυτή τη φωτογραφία. Μπορείτε να το αναιρέσετε
status-assistant-edited-photo-default = Ένας βοηθός επεξεργάστηκε αυτή τη φωτογραφία. Μπορείτε να το αναιρέσετε
error-assistant-read-edits = Αποτυχία ανάγνωσης επεξεργασιών που έγιναν αλλού: { $technical-details }
error-edited-elsewhere = Η φωτογραφία επεξεργάστηκε ταυτόχρονα κάπου αλλού
settings-assistants-title = Βοηθοί
settings-assistants-description = Βοηθοί με MCP, όπως το Claude, μπορούν να εισάγουν φωτογραφίες, να αναζητήσουν τη βιβλιοθήκη σας και να αξιολογήσουν και να επεξεργαστούν φωτογραφίες. Αυτό λειτουργεί επίσης ενώ το Lumenark είναι ανοιχτό.
settings-assistants-allow-changes = Να επιτρέπονται οι αλλαγές
settings-assistants-allow-changes-hint = Οι βοηθοί δεν μπορούν ποτέ να διαγράψουν φωτογραφίες ή να αλλάξουν τα αρχικά αρχεία
settings-assistants-install-instructions = Προσθέστε αυτό στις ρυθμίσεις MCP του βοηθού σας και ξεκινήστε τον ξανά:
action-copy = Αντιγραφή
status-assistant-settings-copied = Αντιγράφηκαν οι ρυθμίσεις για τον βοηθό σας
settings-assistants-privacy = Οι βοηθοί μπορούν να στείλουν ό,τι βλέπουν στον πάροχό τους, επίσης προεπισκοπήσεις φωτογραφιών.
settings-assistants-show-changes-hint = Τι έκαναν οι βοηθοί σε αυτή τη βιβλιοθήκη
settings-assistants-show-changes = Εμφάνιση αλλαγών…
status-compare-on = Σύγκριση πριν/μετά ενεργή — σύρετε τον διαχωριστή
status-compare-off = Σύγκριση πριν/μετά ανενεργή

# Opening photos and reports. Paths, filenames, preset names, author/field
# names, and raw diagnostics are values. Report keys are stable app values.
file-filter-photos = Φωτογραφίες
error-open-photo = Αποτυχία ανοίγματος της φωτογραφίας: { $technical-details }
status-opening-photo = Άνοιγμα { $path }…
status-needs-original = Αυτό χρειάζεται το πρωτότυπο, το οποίο είναι σε άλλον υπολογιστή και δεν είναι εδώ ακόμα
error-open-image = Αποτυχία ανοίγματος εικόνας: { $technical-details }
status-photo-loaded = Φορτώθηκε: { $filename } ({ $width }x{ $height })
status-photo-loaded-foreign-edits = Φορτώθηκε: { $filename } ({ $width }x{ $height }). Βρέθηκαν ξένες επεξεργασίες: { $fields }. Τα υποστηριζόμενα καθολικά πεδία εισάγονται όταν είναι συμβατά
opening-report-title = { $report-kind ->
   *[develop] Συμβατότητα επεξεργασίας για { $filename }
    [combined] Αναφορές εισαγωγής για { $filename }
    [comments] Προβλήματα εισαγωγής σχολίων για { $filename }
}
status-project-preset-applied = Εφαρμόστηκε η προεπιλογή έργου "{ $preset-name }"
error-open-compare-photo = Αποτυχία ανοίγματος φωτογραφίας σύγκρισης: { $technical-details }
dialog-edits-save-confirm = Οι τελευταίες σας επεξεργασίες δεν μπόρεσαν να αποθηκευτούν: { $technical-details }{"\u000A\u000A"}Συνέχεια και απώλειά τους;
error-file-missing = Το αρχείο λείπει ή ο δίσκος του δεν είναι συνδεδεμένος: { $path }
error-photo-missing = Η φωτογραφία λείπει ή ο δίσκος της δεν είναι συνδεδεμένος
error-file-changed = Το αρχείο άλλαξε από άλλο πρόγραμμα μετά την εισαγωγή του: { $path }
error-project-folder-not-found = Ο φάκελος στον δίσκο του έργου «{ $project }» δεν βρέθηκε: { $path }. Συνδέστε τον δίσκο του ή επιλέξτε άλλον φάκελο στις ρυθμίσεις του έργου
error-image-not-in-catalog = Η φωτογραφία δεν είναι στον κατάλογο: { $image }

# Structured service errors: file operations, backup, destination, camera, and
# import/job state. Paths, camera names, and version numbers are values.
error-backup-missing = Το αντίγραφο ασφαλείας εξαφανίστηκε: { $path }
error-restore-from-itself = Αυτό το αρχείο είναι ο ίδιος ο κατάλογος. Επιλέξτε ένα αντίγραφο ασφαλείας
error-damaged-copy = Το αντίγραφο διαφέρει από το αρχικό αρχείο
error-would-overwrite-original = Άρνηση αντικατάστασης πρωτότυπης εικόνας: { $path }
error-destination-exists = Το αρχείο προορισμού υπάρχει ήδη: { $path }
error-destination-required = Οι φωτογραφίες σε κάμερα ή κάρτα μνήμης πρέπει να αντιγραφούν σε φάκελο
error-folder-missing = Αυτός ο φάκελος δεν υπάρχει: { $path }
error-source-missing = Ο φάκελος πηγής λείπει ή ο δίσκος του δεν είναι συνδεδεμένος: { $path }
error-destination-missing = Ο φάκελος προορισμού λείπει ή ο δίσκος του δεν είναι συνδεδεμένος: { $path }
error-copy-changed = Η βιβλιοθήκη έχει αυτή τη φωτογραφία, αλλά το αρχείο της λείπει ή άλλαξε: { $path }
error-camera-locked = Η κάμερα δεν εμφανίζει φωτογραφίες. Ξεκλειδώστε την και επιτρέψτε την πρόσβαση στα αρχεία αν ζητηθεί
error-camera-in-use = Άλλο πρόγραμμα χρησιμοποιεί την κάμερα. Κλείστε προγράμματα που εμφανίζουν τις φωτογραφίες της και στη συνέχεια συνδέστε την ξανά
error-camera-not-allowed = Το σύστημα δεν επιτρέπει την πρόσβαση στην κάμερα
error-camera-disconnected = Η σύνδεση με την κάμερα χάθηκε
error-camera-missing = Αυτή η κάμερα δεν είναι συνδεδεμένη: { $camera }. Συνδέστε την και ενεργοποιήστε την και στη συνέχεια συνεχίστε
error-photo-not-on-camera = Η φωτογραφία δεν είναι πια στην κάμερα
error-job-missing = Αυτή η εισαγωγή δεν υπάρχει πια
error-job-running = Αυτή η εισαγωγή εκτελείται ήδη
error-job-not-startable = Αυτή η εισαγωγή έχει ολοκληρωθεί
error-job-version = Αυτή η εισαγωγή αποθηκεύτηκε από άλλη έκδοση της εφαρμογής (μορφή { $version })

# Remaining structured service errors. Paths, preset/camera names, and
# pre-formatted numbers are values. { $technical-details } is the raw,
# untranslated diagnostic payload of a mixed variant; it is identified as
# technical details and is never claimed as translated.
error-still-shared = Το έργο είναι ακόμα κοινόχρηστο
error-no-camera-jpeg = Αυτή η φωτογραφία δεν έχει JPEG της κάμερας
error-destination-on-camera = Ο φάκελος προορισμού είναι σε κάμερα ή κάρτα μνήμης
error-camera-not-watchable = Μόνο φάκελοι μπορούν να παρακολουθούνται, όχι κάμερες
error-relative-destination = Ο φάκελος προορισμού χρειάζεται πλήρη διαδρομή
error-nested-rule = Ένας έξυπνος φάκελος δεν μπορεί να βασίζεται σε άλλον έξυπνο φάκελο
error-no-repair-source = Δεν υπάρχει άλλο μέρος της φωτογραφίας που είναι αρκετά μεγάλο. Χρησιμοποιήστε μικρότερο μέγεθος
error-repair-not-found = Η επισκευή δεν υπάρχει πια
error-unknown-denoise-network = Ο θόρυβος αυτής της φωτογραφίας αφαιρέθηκε με νεότερη έκδοση της εφαρμογής
error-cancelled = Ακυρώθηκε
error-no-subject = Κανένα θέμα δεν ξεχωρίζει εκεί. Σχεδιάστε το πλαίσιο πιο κοντά γύρω του ή χρησιμοποιήστε το πινέλο
error-no-people = Αυτό δεν βρέθηκε στη φωτογραφία. Οι άνθρωποι πρέπει να είναι αρκετά μεγάλοι και ορατοί
error-no-faces = Δεν βρέθηκαν πρόσωπα στη φωτογραφία. Πρέπει να είναι αρκετά μεγάλα και ορατά
error-no-sky = Δεν βρέθηκε ουρανός σε αυτή τη φωτογραφία. Χρησιμοποιήστε το πινέλο ή μια διαβάθμιση
error-lens-profile-library-full = Η βιβλιοθήκη προφίλ φακών έφτασε το όριο αρχείου ή αποκωδικοποιημένου μεγέθους
error-no-lines = Δεν υπάρχουν αρκετές καθαρές γραμμές. Σχεδιάστε μερικές κατά μήκος τοίχων ή άκρων
error-nothing-to-group = Καμία στρώση για ομαδοποίηση
error-reimport-changed = Το πλαϊνό αρχείο ή η κατάσταση καταλόγου άλλαξε μετά την προεπισκόπηση επανεισαγωγής: { $path }. Κάντε ξανά προεπισκόπηση
error-file-of-other-photo = Αυτό το αρχείο ανήκει σε άλλη φωτογραφία της βιβλιοθήκης: { $path }
error-different-file = Δεν είναι η ίδια φωτογραφία, επειδή το περιεχόμενό της είναι διαφορετικό: { $path }
error-different-kind = Ένα αρχείο RAW και άλλη μορφή δεν μπορούν να αντικαταστήσουν το ένα το άλλο: { $path }
error-preset-missing = Η προεπιλογή επεξεργασίας "{ $preset }" δεν υπάρχει πια
error-camera-ambiguous = Πολλές κάμερες αυτού του μοντέλου είναι συνδεδεμένες: { $camera }. Συνδέστε μόνο τη σωστή
error-not-a-brush = Το στοιχείο μάσκας { $index } δεν είναι πινέλο
error-mask-index-out-of-bounds = Ο δείκτης στοιχείου μάσκας { $index } είναι εκτός ορίων
error-layer-not-found = Η στρώση δεν βρέθηκε: { $layer }
error-not-a-group = Η στρώση { $layer } δεν είναι ομάδα
error-merged-not-added = Η συγχωνευμένη φωτογραφία αποθηκεύτηκε, αλλά δεν μπόρεσε να προστεθεί στη βιβλιοθήκη: { $technical-details } ({ $path })
error-camera-reported = Η κάμερα ανέφερε σφάλμα: { $technical-details }
error-job-store = Η πρόοδος της εισαγωγής δεν μπόρεσε να αποθηκευτεί: { $technical-details }
error-job-damaged = Το αρχείο αυτής της εισαγωγής είναι κατεστραμμένο: { $technical-details }
error-network = Το δίκτυο AI απέτυχε: { $technical-details }
# Layer-template file problems. problem-kind selects the branch; problem-index,
# problem-name-debug (Rust {:?} format), problem-version, problem-expected,
# mask-kind, mask-width, and mask-height are raw payloads; technical-details is
# the raw wrapped diagnostic. The wrapper prefix "The template file cannot be
# used: " matches the previous ServiceError Display. The problem() prefix
# "template {index} {name:?}: " is baked into each applicable branch,
# byte-identical to the previous flattened strings.
error-template-file = Το αρχείο προτύπου δεν μπορεί να χρησιμοποιηθεί: { $problem-kind ->
    [no-templates-to-export] δεν υπάρχουν πρότυπα για εξαγωγή
    [export-serialization] { $technical-details }
    [import-json-parse] { $technical-details }
    [import-deserialization] { $technical-details }
    [not-json-object] το αρχείο δεν είναι αντικείμενο JSON
    [no-valid-format] το αρχείο δεν έχει έγκυρη μορφή
    [wrong-file-kind] είναι άλλο είδος αρχείου
    [no-valid-version] το αρχείο δεν έχει έγκυρη έκδοση
    [unsupported-version] μη υποστηριζόμενη έκδοση αρχείου προτύπου στρώσεων { $problem-version }· αναμενόταν { $problem-expected }
    [no-template-array] το αρχείο δεν έχει πίνακα προτύπων
    [no-templates] το αρχείο δεν περιέχει πρότυπα
    [template-not-object] το πρότυπο { $problem-index } δεν είναι αντικείμενο JSON
    [template-unknown-fields] το πρότυπο { $problem-index } έχει άγνωστα ή ελλιπή πεδία
    [name-empty-or-whitespace] πρότυπο { $problem-index } { $problem-name-debug }: το όνομα είναι κενό ή έχει κενά γύρω του
    [source-size-invalid] πρότυπο { $problem-index } { $problem-name-debug }: το μέγεθος πηγής πρέπει να είναι πεπερασμένο και θετικό
    [mask-image] πρότυπο { $problem-index } { $problem-name-debug }: { $mask-kind ->
        [no-image] μια μάσκα θέματος δεν έχει εικόνα
        [not-an-object] μια εικόνα μάσκας θέματος δεν είναι αντικείμενο
        [no-valid-width] μια μάσκα θέματος δεν έχει έγκυρο πλάτος
        [no-valid-height] μια μάσκα θέματος δεν έχει έγκυρο ύψος
        [invalid-dimensions] μη έγκυρες διαστάσεις μάσκας θέματος { $mask-width }×{ $mask-height }
        [no-valid-runs] μια μάσκα θέματος δεν έχει έγκυρες διαδρομές
        [incomplete-run] μια μάσκα θέματος έχει ημιτελή διαδρομή
        [invalid-value] μια μάσκα θέματος έχει μη έγκυρη τιμή
        [invalid-run-length] μια μάσκα θέματος έχει μη έγκυρο μήκος διαδρομής
        [too-large] μια μάσκα θέματος είναι πολύ μεγάλη
        [runs-dont-match-dimensions] οι διαδρομές μιας μάσκας θέματος δεν ταιριάζουν με τις διαστάσεις της
        [expanded-masks-too-large] οι αναπτυγμένες μάσκες είναι πολύ μεγάλες
        [expanded-masks-exceed-limit] οι αναπτυγμένες μάσκες θέματος υπερβαίνουν τα 64 MiB
       *[mask-image-raw] { $technical-details }
    }
    [edit-graph-parse] πρότυπο { $problem-index } { $problem-name-debug }: { $technical-details }
    [settings-outside-layers] πρότυπο { $problem-index } { $problem-name-debug }: το γράφημα επεξεργασίας περιέχει ρυθμίσεις εκτός της στοίβας στρώσεων
    [no-layers] πρότυπο { $problem-index } { $problem-name-debug }: το πρότυπο δεν περιέχει στρώσεις
    [layer-count-mismatch] πρότυπο { $problem-index } { $problem-name-debug }: ο αριθμός στρώσεων δεν ταιριάζει με το γράφημα επεξεργασίας του
    [edit-graph-validation] πρότυπο { $problem-index } { $problem-name-debug }: { $technical-details }
   *[template-file-raw] { $technical-details }
}
error-look-file = Το «{ $name }» δεν μπορεί να χρησιμοποιηθεί: { $technical-details }
error-lens-profile-file = Το «{ $name }» δεν μπορεί να χρησιμοποιηθεί ως προφίλ φακού: { $technical-details }
error-invalid-parameter = Μη έγκυρη παράμετρος: { $technical-details }

# UI-displayed ImageError variants. Paths, format/operation names, and
# pre-formatted numbers are values. { $technical-details } is the raw,
# untranslated diagnostic payload of a mixed variant; it is identified as
# technical details and is never claimed as translated. Only variants with a
# verified mapper-routed UI display path are mapped; internal/log-only/MCP-only
# diagnostics keep the raw fallback. error-image-raw is displayed through the
# ServiceError::Merge delegation (MergeError::Image first-phase);
# ServiceError::Image does not display Raw directly today.
error-image-decode = Αποτυχία αποκωδικοποίησης εικόνας στο { $path }: { $technical-details }
error-image-heif = Αποτυχία ανοίγματος { $path }: { $technical-details }
error-image-codec = Αποτυχία { $operation } { $format } στο { $path }: { $technical-details }
error-image-unsupported-format = Μη υποστηριζόμενη μορφή εικόνας: { $format }
error-image-lens-correction = Η διόρθωση φακού είναι εκτός του υποστηριζόμενου αριθμητικού εύρους
error-image-io = Σφάλμα IO: { $technical-details }
error-image-invalid-dimensions = Μη έγκυρες διαστάσεις εικόνας: { $width }x{ $height }
error-image-raw = Αποτυχία ανάγνωσης αρχείου RAW { $path }: { $technical-details }

# UI-displayed MergeError variants. { $name } is the file name only, with the
# same file_name fallback as the previous Display (merge.rs:101-103), so the
# output stays byte-identical. { $technical-details } is the raw, untranslated
# diagnostic payload of a mixed variant. Only variants with a verified
# mapper-routed UI display path are mapped; Cancelled keeps the raw fallback
# because the app guard at merge_window.rs:210-212 discards the error when the
# same progress object is cancelled and shows library-status-merging-stopped
# instead. MergeError::Image delegates to the ImageError messages above.
error-merge-count = Επιλέξτε από 2 έως { $count } φωτογραφίες
error-merge-not-raw = Μόνο φωτογραφίες RAW μπορούν να συγχωνευτούν. Το { $name } δεν είναι
error-merge-other-camera = Το { $name } είναι από άλλη κάμερα
error-merge-other-size = Το { $name } έχει άλλο μέγεθος
error-merge-unknown-exposure = Το { $name } δεν λέει πώς εκτέθηκε
error-merge-other-scene = Το { $name } δείχνει κάτι άλλο από τις άλλες φωτογραφίες
error-merge-same-exposure = Οι φωτογραφίες έχουν την ίδια έκθεση
error-merge-other-focal-length = Το { $name } τραβήχτηκε με άλλο εστιακό μήκος
error-merge-no-overlap = Το { $name } δεν επικαλύπτεται αρκετά με τις άλλες φωτογραφίες
error-merge-moved = Οι φωτογραφίες δεν ταιριάζουν μεταξύ τους. Η κάμερα μπορεί να μετακινήθηκε σε άλλο μέρος μεταξύ τους
error-merge-write = Η συγχωνευμένη φωτογραφία δεν μπόρεσε να αποθηκευτεί: { $technical-details }

# UI-displayed CatalogError variants. { $path } and { $name } are raw values;
# { $found } and { $supported } are pre-formatted numbers; { $technical-details }
# is the raw, untranslated diagnostic payload of a mixed variant. Only variants
# with a verified mapper-routed UI display path are mapped; AlreadyExists,
# InUse, Io, and Audit keep the raw fallback. The five custom-metadata variants
# stay owned by the custom-metadata messages. CatalogError::Edits(CoreError)
# messages bake in the "Cannot read or write edits: " wrapper prefix.
error-catalog-database = Σφάλμα βάσης δεδομένων: { $technical-details }
error-catalog-not-found = Ο κατάλογος δεν βρέθηκε στη διαδρομή: { $path }
error-catalog-unsupported-version = Η έκδοση σχήματος καταλόγου { $found } είναι νεότερη από την υποστηριζόμενη έκδοση { $supported }
error-catalog-name-exists = Το όνομα { $name } χρησιμοποιείται ήδη εδώ
error-catalog-entry-not-found = Ο φάκελος ή η λέξη-κλειδί δεν βρέθηκε στον κατάλογο
error-catalog-inside-itself = Τίποτα δεν μπορεί να μετακινηθεί μέσα στον εαυτό του
error-catalog-smart-folder = Ένας έξυπνος φάκελος περιέχει τις φωτογραφίες που ταιριάζουν με τον κανόνα του, τίποτα άλλο
error-catalog-project-nesting = Ένα έργο πρέπει να παραμένει στο ανώτερο επίπεδο, δεν μπορεί να μετακινηθεί σε φάκελο
error-catalog-rule = Δεν είναι δυνατή η ανάγνωση ή εγγραφή του κανόνα ενός έξυπνου φακέλου: { $technical-details }
error-catalog-invalid-keyword = Μια λέξη-κλειδί χρειάζεται όνομα χωρίς /
error-catalog-damaged = Ο κατάλογος είναι κατεστραμμένος: { $technical-details }
error-catalog-invalid-comment = Μη έγκυρο σχόλιο: { $technical-details }
error-catalog-edits-serialization = Δεν είναι δυνατή η ανάγνωση ή εγγραφή επεξεργασιών: Σφάλμα σειριοποίησης: { $technical-details }
error-catalog-edits-unsupported-edit-version = Δεν είναι δυνατή η ανάγνωση ή εγγραφή επεξεργασιών: Οι επεξεργασίες χρησιμοποιούν έκδοση μορφής { $found }, αλλά αυτή η εφαρμογή υποστηρίζει έως { $supported }
error-catalog-edits-unsupported-capture-time-version = Δεν είναι δυνατή η ανάγνωση ή εγγραφή επεξεργασιών: Οι λεπτομέρειες χρόνου λήψης χρησιμοποιούν έκδοση { $found }, αλλά αυτή η εφαρμογή υποστηρίζει { $supported }
error-catalog-edits-invalid-capture-time-details = Δεν είναι δυνατή η ανάγνωση ή εγγραφή επεξεργασιών: Μη έγκυρες λεπτομέρειες χρόνου λήψης: { $technical-details }

# UI-displayed CoreError variants arriving through ServiceError::Template(CoreError).
# These messages bake in the "The template cannot be used: " wrapper prefix.
# Only Serialization and UnsupportedEditVersion have verified mapper-routed UI
# paths (layer_templates.rs:339, :429, :492); all other inner variants keep the
# raw fallback.
error-template-serialization = Το πρότυπο δεν μπορεί να χρησιμοποιηθεί: Σφάλμα σειριοποίησης: { $technical-details }
error-template-unsupported-edit-version = Το πρότυπο δεν μπορεί να χρησιμοποιηθεί: Οι επεξεργασίες χρησιμοποιούν έκδοση μορφής { $found }, αλλά αυτή η εφαρμογή υποστηρίζει έως { $supported }

# UI-displayed PeopleError variants. PeopleError has a single variant,
# Model(String): the outer structure maps here and { $technical-details } is
# the raw, untranslated payload string, identified as technical details and
# never claimed as translated. Only variants with a verified mapper-routed UI
# display path are mapped (develop/people_tool.rs:261,
# develop/repair_search.rs:332, develop/area_tools.rs:428,
# develop/layer_templates.rs:460, all via show_task_error); the services-side
# batch template path (develop/layer_template.rs:832-834) is log-only and
# stays raw.
error-people-model = Αποτυχία αναζήτησης στη φωτογραφία: { $technical-details }

# Enlargement and progress of prints. "Print" is the module that puts photos on
# pages, for a printer or a PDF file. Paths and printer names are values.
print-enlarge = Μεγέθυνση με AI
print-enlarge-hint = Οι φωτογραφίες με λιγότερα pixel από την εκτύπωσή τους αποκτούν νέες λεπτομέρειες από ένα δίκτυο σε αυτόν τον υπολογιστή, έως τέσσερις φορές το πλάτος. Διαρκεί δευτερόλεπτα για κάθε φωτογραφία με κάρτα γραφικών και λεπτά χωρίς μία. Η προεπισκόπηση δεν το δείχνει
print-enlarge-count = { $count ->
    [one] Μεγενθύνει { $count } φωτογραφία
   *[other] Μεγενθύνει { $count } φωτογραφίες
}
print-enlarge-none = Όλες οι φωτογραφίες έχουν αρκετά pixel για αυτή την εκτύπωση
print-progress-photo = Φωτογραφία { $current } από { $total }
print-progress-photo-part = Φωτογραφία { $current } από { $total }, { $percent }%
print-progress-pages = Προετοιμασία των σελίδων
print-cancel = Άκυρο
print-cancel-hint = Διακοπή χωρίς εκτύπωση ή εγγραφή αρχείου
# A button in the status bar. It stops preparing the current print.
print-stop = Διακοπή εκτύπωσης
print-stopping = Διακοπή…
status-print-saved = Αποθηκεύτηκε στο { $path }
status-print-sent = Εστάλη στο { $printer }
status-print-stopped = Η εκτύπωση διακόπηκε
error-print = Η εκτύπωση απέτυχε: { $technical-details }
error-printer-list = Αποτυχία λίστας εκτυπωτών: { $technical-details }
# The question when the app is closed while a print is prepared.
closing-print-title = Μια εκτύπωση προετοιμάζεται ακόμα
closing-print-waiting = Το Lumenark κλείνει μετά την εκτύπωση
closing-print-hint = Αν σταματήσετε τώρα, τίποτα δεν εκτυπώνεται ή αποθηκεύεται.

# Backup, restore, add-on reports, and Backup-owned closing dialogs. Paths,
# filenames, backup/add-on names, timestamps, and diagnostics are raw values.
backup-window-title = Αντίγραφα ασφαλείας καταλόγου
backup-content = Ένα αντίγραφο ασφαλείας περιέχει τη βιβλιοθήκη σας, όλες τις επεξεργασίες, τις προεπιλογές και τις ρυθμίσεις. Επίσης εισαγόμενα look, προφίλ κάμερας και φακού, πρόσθετα και τα χρωματικά προφίλ που επιλέξατε, αλλά όχι τις ίδιες τις φωτογραφίες.
backup-file-filter-catalogs = Κατάλογοι
# { $interval } is a stable BackupInterval key.
backup-interval-name = { $interval ->
    [always] Κάθε φορά
    [daily] Μία φορά την ημέρα
    [weekly] Μία φορά την εβδομάδα
   *[never] Ποτέ
}
backup-interval-hint = Μόνο αν κάτι άλλαξε από το τελευταίο αντίγραφο ασφαλείας
# { $kind } is a stable BackupKind key.
backup-kind-name = { $kind ->
    [on-exit] Κατά το κλείσιμο
    [manual] Χειροκίνητα
    [before-restore] Πριν από την επαναφορά
   *[before-update] Πριν από μια ενημέρωση
}
# { $kind } is a stable AddOnKind key.
backup-add-on-kind-name = { $kind ->
    [look] Look
    [camera-profile] Προφίλ κάμερας
   *[plugin] Πρόσθετο
}
# { $size } is the raw numeric readout, formatted before localization.
backup-size-kilobytes = { $size } KB
backup-size-megabytes = { $size } MB
backup-ask-when-closing = Ερώτηση κατά το κλείσιμο
backup-ask-me = Ρώτα με
backup-and-keep = και διατήρηση
backup-keep-hint = Τα παλαιότερα διαγράφονται, εκτός από αυτά που δημιουργείτε εδώ
backup-folder-button = Φάκελος…
backup-folder-hint = Επιλέξτε έναν σε άλλο δίσκο, σε περίπτωση που αυτός αποτύχει
backup-default-folder = Προεπιλογή
backup-back-up-now = Δημιουργία αντιγράφου τώρα
backup-no-backups = Δεν υπάρχουν αντίγραφα ασφαλείας σε αυτόν τον φάκελο.
backup-restore-button = Επαναφορά…
backup-restore-from-file = Επαναφορά από αρχείο…
backup-restore-from-file-hint = Για παράδειγμα μετά από μεταφορά σε άλλον υπολογιστή
backup-restore-page-button = Επαναφορά αντιγράφου ασφαλείας…
backup-progress = Δημιουργία αντιγράφου ασφαλείας του καταλόγου…
backup-restoring-progress = Επαναφορά του καταλόγου…
backup-update-progress = Δημιουργία αντιγράφου ασφαλείας της βιβλιοθήκης πριν από την ενημέρωσή της…
backup-status-backed-up = Δημιουργήθηκε αντίγραφο στο { $path }
backup-status-updated = Η βιβλιοθήκη ενημερώθηκε για αυτή την έκδοση. Ένα αντίγραφο ασφαλείας είναι στο { $path }
backup-close-hub-recovery = Αποθηκεύστε τον κωδικό ανάκτησης του Hub πριν κλείσετε το Lumenark
backup-catalog-restore-hint = Επαναφέρετε ένα αντίγραφο ασφαλείας για να συνεχίσετε. Ένας κατεστραμμένος κατάλογος διατηρείται.
# Error messages use stable structured-kind keys. The raw branch is an
# unstructured diagnostic and remains verbatim technical details. Path,
# version, and diagnostic arguments are raw values, never translated prose.
backup-error-update = { $kind ->
    [restore-from-itself] Αυτό το αρχείο είναι ο ίδιος ο κατάλογος. Επιλέξτε ένα αντίγραφο ασφαλείας
    [backup-missing] Το αντίγραφο ασφαλείας εξαφανίστηκε: { $path }
    [damaged-copy] Το αντίγραφο διαφέρει από το αρχικό αρχείο
    [catalog-unsupported-version] Η έκδοση σχήματος καταλόγου { $found } είναι νεότερη από την υποστηριζόμενη έκδοση { $supported }
    [catalog-not-found] Ο κατάλογος δεν βρέθηκε στη διαδρομή: { $path }
    [catalog-in-use] Ο κατάλογος είναι σε χρήση
    [catalog-damaged] Ο κατάλογος είναι κατεστραμμένος: { $technical-details }
   *[raw] { $technical-details }
}
backup-error-closing = { $kind ->
    [restore-from-itself] Αυτό το αρχείο είναι ο ίδιος ο κατάλογος. Επιλέξτε ένα αντίγραφο ασφαλείας
    [backup-missing] Το αντίγραφο ασφαλείας εξαφανίστηκε: { $path }
    [damaged-copy] Το αντίγραφο διαφέρει από το αρχικό αρχείο
    [catalog-unsupported-version] Η έκδοση σχήματος καταλόγου { $found } είναι νεότερη από την υποστηριζόμενη έκδοση { $supported }
    [catalog-not-found] Ο κατάλογος δεν βρέθηκε στη διαδρομή: { $path }
    [catalog-in-use] Ο κατάλογος είναι σε χρήση
    [catalog-damaged] Ο κατάλογος είναι κατεστραμμένος: { $technical-details }
   *[raw] { $technical-details }
}
backup-error-create = { $kind ->
    [restore-from-itself] Αποτυχία δημιουργίας αντιγράφου ασφαλείας του καταλόγου: Αυτό το αρχείο είναι ο ίδιος ο κατάλογος. Επιλέξτε ένα αντίγραφο ασφαλείας
    [backup-missing] Αποτυχία δημιουργίας αντιγράφου ασφαλείας του καταλόγου: Το αντίγραφο ασφαλείας εξαφανίστηκε: { $path }
    [damaged-copy] Αποτυχία δημιουργίας αντιγράφου ασφαλείας του καταλόγου: Το αντίγραφο διαφέρει από το αρχικό αρχείο
    [catalog-unsupported-version] Αποτυχία δημιουργίας αντιγράφου ασφαλείας του καταλόγου: Η έκδοση σχήματος καταλόγου { $found } είναι νεότερη από την υποστηριζόμενη έκδοση { $supported }
    [catalog-not-found] Αποτυχία δημιουργίας αντιγράφου ασφαλείας του καταλόγου: Ο κατάλογος δεν βρέθηκε στη διαδρομή: { $path }
    [catalog-in-use] Αποτυχία δημιουργίας αντιγράφου ασφαλείας του καταλόγου: Ο κατάλογος είναι σε χρήση
    [catalog-damaged] Αποτυχία δημιουργίας αντιγράφου ασφαλείας του καταλόγου: Ο κατάλογος είναι κατεστραμμένος: { $technical-details }
   *[raw] Αποτυχία δημιουργίας αντιγράφου ασφαλείας του καταλόγου: { $technical-details }
}
backup-error-list = { $kind ->
    [restore-from-itself] Αποτυχία ανάγνωσης του φακέλου αντιγράφων ασφαλείας: Αυτό το αρχείο είναι ο ίδιος ο κατάλογος. Επιλέξτε ένα αντίγραφο ασφαλείας
    [backup-missing] Αποτυχία ανάγνωσης του φακέλου αντιγράφων ασφαλείας: Το αντίγραφο ασφαλείας εξαφανίστηκε: { $path }
    [damaged-copy] Αποτυχία ανάγνωσης του φακέλου αντιγράφων ασφαλείας: Το αντίγραφο διαφέρει από το αρχικό αρχείο
    [catalog-unsupported-version] Αποτυχία ανάγνωσης του φακέλου αντιγράφων ασφαλείας: Η έκδοση σχήματος καταλόγου { $found } είναι νεότερη από την υποστηριζόμενη έκδοση { $supported }
    [catalog-not-found] Αποτυχία ανάγνωσης του φακέλου αντιγράφων ασφαλείας: Ο κατάλογος δεν βρέθηκε στη διαδρομή: { $path }
    [catalog-in-use] Αποτυχία ανάγνωσης του φακέλου αντιγράφων ασφαλείας: Ο κατάλογος είναι σε χρήση
    [catalog-damaged] Αποτυχία ανάγνωσης του φακέλου αντιγράφων ασφαλείας: Ο κατάλογος είναι κατεστραμμένος: { $technical-details }
   *[raw] Αποτυχία ανάγνωσης του φακέλου αντιγράφων ασφαλείας: { $technical-details }
}
backup-error-restore = { $kind ->
    [restore-from-itself] Ο κατάλογος δεν επαναφέρθηκε: Αυτό το αρχείο είναι ο ίδιος ο κατάλογος. Επιλέξτε ένα αντίγραφο ασφαλείας
    [backup-missing] Ο κατάλογος δεν επαναφέρθηκε: Το αντίγραφο ασφαλείας εξαφανίστηκε: { $path }
    [damaged-copy] Ο κατάλογος δεν επαναφέρθηκε: Το αντίγραφο διαφέρει από το αρχικό αρχείο
    [catalog-unsupported-version] Ο κατάλογος δεν επαναφέρθηκε: Η έκδοση σχήματος καταλόγου { $found } είναι νεότερη από την υποστηριζόμενη έκδοση { $supported }
    [catalog-not-found] Ο κατάλογος δεν επαναφέρθηκε: Ο κατάλογος δεν βρέθηκε στη διαδρομή: { $path }
    [catalog-in-use] Ο κατάλογος δεν επαναφέρθηκε: Ο κατάλογος είναι σε χρήση
    [catalog-damaged] Ο κατάλογος δεν επαναφέρθηκε: Ο κατάλογος είναι κατεστραμμένος: { $technical-details }
   *[raw] Ο κατάλογος δεν επαναφέρθηκε: { $technical-details }
}
backup-catalog-open-status = { $kind ->
    [restore-from-itself] Ο κατάλογος δεν είναι διαθέσιμος, οι επεξεργασίες δεν θα αποθηκευτούν: Αυτό το αρχείο είναι ο ίδιος ο κατάλογος. Επιλέξτε ένα αντίγραφο ασφαλείας
    [backup-missing] Ο κατάλογος δεν είναι διαθέσιμος, οι επεξεργασίες δεν θα αποθηκευτούν: Το αντίγραφο ασφαλείας εξαφανίστηκε: { $path }
    [damaged-copy] Ο κατάλογος δεν είναι διαθέσιμος, οι επεξεργασίες δεν θα αποθηκευτούν: Το αντίγραφο διαφέρει από το αρχικό αρχείο
    [catalog-unsupported-version] Ο κατάλογος δεν είναι διαθέσιμος, οι επεξεργασίες δεν θα αποθηκευτούν: Η έκδοση σχήματος καταλόγου { $found } είναι νεότερη από την υποστηριζόμενη έκδοση { $supported }
    [catalog-not-found] Ο κατάλογος δεν είναι διαθέσιμος, οι επεξεργασίες δεν θα αποθηκευτούν: Ο κατάλογος δεν βρέθηκε στη διαδρομή: { $path }
    [catalog-in-use] Ο κατάλογος δεν είναι διαθέσιμος, οι επεξεργασίες δεν θα αποθηκευτούν: Ο κατάλογος είναι σε χρήση
    [catalog-damaged] Ο κατάλογος δεν είναι διαθέσιμος, οι επεξεργασίες δεν θα αποθηκευτούν: Ο κατάλογος είναι κατεστραμμένος: { $technical-details }
   *[raw] Ο κατάλογος δεν είναι διαθέσιμος, οι επεξεργασίες δεν θα αποθηκευτούν: { $technical-details }
}
backup-catalog-open-problem = { $kind ->
    [restore-from-itself] Ο κατάλογος δεν μπορεί να ανοίξει: Αυτό το αρχείο είναι ο ίδιος ο κατάλογος. Επιλέξτε ένα αντίγραφο ασφαλείας
    [backup-missing] Ο κατάλογος δεν μπορεί να ανοίξει: Το αντίγραφο ασφαλείας εξαφανίστηκε: { $path }
    [damaged-copy] Ο κατάλογος δεν μπορεί να ανοίξει: Το αντίγραφο διαφέρει από το αρχικό αρχείο
    [catalog-unsupported-version] Ο κατάλογος δεν μπορεί να ανοίξει: Η έκδοση σχήματος καταλόγου { $found } είναι νεότερη από την υποστηριζόμενη έκδοση { $supported }
    [catalog-not-found] Ο κατάλογος δεν μπορεί να ανοίξει: Ο κατάλογος δεν βρέθηκε στη διαδρομή: { $path }
    [catalog-in-use] Ο κατάλογος δεν μπορεί να ανοίξει: Ο κατάλογος είναι σε χρήση
    [catalog-damaged] Ο κατάλογος δεν μπορεί να ανοίξει: Ο κατάλογος είναι κατεστραμμένος: { $technical-details }
   *[raw] Ο κατάλογος δεν μπορεί να ανοίξει: { $technical-details }
}
closing-backup-question = Δημιουργία αντιγράφου ασφαλείας του καταλόγου πριν από το κλείσιμο;
closing-backup-accept = Δημιουργία αντιγράφου και κλείσιμο
closing-backup-without = Κλείσιμο χωρίς αντίγραφο ασφαλείας
closing-backup-failed-title = Ο κατάλογος δεν δημιουργήθηκε αντίγραφο ασφαλείας
closing-backup-close-anyway = Κλείσιμο οπωσδήποτε
closing-export-title = Οι φωτογραφίες εξακολουθούν να εξάγονται
closing-export-waiting-current = Το Lumenark κλείνει μετά την τρέχουσα φωτογραφία
closing-export-waiting = Το Lumenark κλείνει μετά την εξαγωγή
closing-export-hint = Αν σταματήσετε τώρα, μπορείτε να συνεχίσετε με τα υπόλοιπα την επόμενη φορά.
closing-work-finish = Ολοκλήρωση και μετά κλείσιμο
closing-work-stop = Διακοπή και κλείσιμο
closing-work-cancel-hint = Μην κλείσετε
updating-failed-title = Η βιβλιοθήκη δεν δημιουργήθηκε αντίγραφο ασφαλείας
updating-warning = Αυτή η έκδοση του Lumenark πρέπει να ενημερώσει τη βιβλιοθήκη σας. Οι παλαιότερες εκδόσεις δεν μπορούν να την ανοίξουν στη συνέχεια και χωρίς αντίγραφο ασφαλείας δεν μπορείτε να επιστρέψετε.
updating-continue = Ενημέρωση χωρίς αντίγραφο ασφαλείας
updating-close = Κλείσιμο του Lumenark
# { $name } is a raw chosen filename; { $time } is a raw formatted timestamp.
backup-restore-file-question = Επαναφορά { $name };
backup-restore-list-question = Επαναφορά του αντιγράφου ασφαλείας από { $time };
backup-restore-question-text = Η βιβλιοθήκη και όλες οι επεξεργασίες επιστρέφουν στο πώς ήταν τότε. Οι αλλαγές από τότε χάνονται, εκτός αν επαναφέρετε το αντίγραφο ασφαλείας που δημιουργείται τώρα. Τα αρχεία φωτογραφιών δεν αλλάζουν. Το ιστορικό εισαγωγών εκκαθαρίζεται, επίσης των εισαγωγών που δεν έχουν ολοκληρωθεί.
backup-restore-accept = Επαναφορά
backup-restore-with-settings = Επίσης επαναφορά ρυθμίσεων και προεπιλογών
backup-restore-with-settings-hint = Προσθέτει επίσης ελλιπή χρωματικά προφίλ (ICC). Οι ρυθμίσεις των αντιγράφων ασφαλείας παραμένουν ως έχουν
backup-restore-missing-add-ons = Τα ελλιπή look, προφίλ κάμερας και πρόσθετα προστίθενται πάντα.
# One complete message owns all restore-report punctuation and word order.
# Presence keys are stable: zero/nonzero, missing/other, and none/present.
# { $count } and { $added } are numeric plural operands. { $added } is only an
# aggregate count: these legacy aggregate branches do not claim per-kind counts.
# { $damaged } is a raw path; { $problem } is rendered from its own stable status.
backup-restore-summary = Ο κατάλογος επαναφέρθηκε, με { $count ->
    [one] { $count } φωτογραφία
   *[other] { $count } φωτογραφίες
}{ $damaged-kind ->
    [zero] { "" }
   *[nonzero] . Το κατεστραμμένο διατηρείται ως { $damaged }
}{ $settings-kind ->
    [missing] . Το αντίγραφο ασφαλείας δεν περιέχει ρυθμίσεις και προεπιλογές
   *[other] { "" }
}{ $problem-kind ->
    [none] { "" }
   *[present] . { $problem }
}{ $added-kind ->
    [zero] { "" }
   *[nonzero] . Προστέθηκαν { $added ->
        [one] { $added } look, προφίλ ή πρόσθετο
       *[other] { $added } look, προφίλ ή πρόσθετα
    }
}
backup-settings-restore-failed = Οι ρυθμίσεις και οι προεπιλογές δεν επαναφέρθηκαν: { $technical-details }
backup-add-ons-title = Ορισμένες φωτογραφίες μπορεί να φαίνονται διαφορετικές
backup-add-ons-missing-label = Οι φωτογραφίες χρησιμοποιούν αυτά, αλλά δεν είναι σε αυτόν τον υπολογιστή:
backup-add-ons-missing-help = Εισάγετε look και προφίλ κάμερας κάτω από τα «Look» στην Επεξεργασία και εγκαταστήστε πρόσθετα στις ρυθμίσεις. Οι φωτογραφίες διατηρούν τις επεξεργασίες τους και φαίνονται όπως πριν μετά.
backup-add-ons-failed-label = Αυτά είναι κατεστραμμένα στο αντίγραφο ασφαλείας ή δεν μπόρεσαν να αποθηκευτούν:
backup-add-ons-other-versions-label = Αυτά τα πρόσθετα είναι εγκατεστημένα σε άλλη έκδοση, η οποία διατηρήθηκε:
backup-add-on-failure-look-list = η λίστα των look
backup-add-on-failure-plugin-disabled-list = η λίστα των πρόσθετων που είναι απενεργοποιημένα
# Raw names and freshly rendered stable failure descriptions use these complete
# list messages. The recursive `rest` value is never cached.
backup-add-on-list-one = { $name }
backup-add-on-list-two = { $first }, { $second }
backup-add-on-list-many = { $first }, { $rest }

# Shared with the parent Import session; integration keeps one copy of each.
# { $technical-details } is a raw, untranslated diagnostic, identified as
# technical details and never claimed as translated.
technical-details = Τεχνικές λεπτομέρειες: { $technical-details }

# One foreign develop field issue. { $property } and { $value } are raw,
# untranslated values. { $kind } is a stable app-side key. { $value-kind } is
# "zero" without a value and "nonzero" with one; the punctuation is in
# placeables so no quotation marks render literally.
develop-field-issue = { $property }: { $kind ->
    [invalid-value] μη έγκυρη τιμή
    [out-of-range] εκτός του υποστηριζόμενου εύρους
    [duplicate-property] διπλότυπη ιδιότητα
    [unsupported-process-version] μη υποστηριζόμενη έκδοση διεργασίας
    [missing-process-version] λείπει η έκδοση διεργασίας
    [conflicting-settings] συγκρουόμενες ρυθμίσεις
    [native-graph-present] το εγγενές γράφημα επεξεργασίας Lumenark έχει προτεραιότητα
    [catalog-conflict] οι επεξεργασίες καταλόγου απαιτούν ρητή επιβεβαίωση
   *[unsupported-field] μη υποστηριζόμενο πεδίο επεξεργασίας
}{ $value-kind ->
    [zero] { "" }
   *[nonzero] { " (" }{ $value }{ ")" }
}

# Shared count messages; integration keeps one copy of each. Photo-only counts
# use status-photo-count above.
status-video-count = { $count ->
    [one] { $count } βίντεο
   *[other] { $count } βίντεο
}
status-photo-and-video-count = { $photos ->
    [one] { $photos } φωτογραφία
   *[other] { $photos } φωτογραφίες
} και { $videos ->
    [one] { $videos } βίντεο
   *[other] { $videos } βίντεο
}

# Generic action labels shared by several Library dialogs.
action-save = Αποθήκευση
action-add = Προσθήκη
action-delete = Διαγραφή
action-edit = Επεξεργασία
action-remove = Αφαίρεση
action-replace = Αντικατάσταση
action-rename = Μετονομασία
action-change = Αλλαγή
action-stop = Διακοπή
action-merge = Συγχώνευση
library-stopping = Διακοπή…

# Library module: the view, grid, loupe, and compare. Filenames, paths, and
# raw diagnostics are values, not translated fragments.
library-error-read = Αποτυχία ανάγνωσης της βιβλιοθήκης: { $technical-details }
library-error-change = Αποτυχία αλλαγής της βιβλιοθήκης: { $technical-details }
library-status-opening-video = Άνοιγμα { $filename } στον αναπαραγωγό βίντεο…
library-status-removed-from-folder = Αφαιρέθηκε από τον φάκελο: { $count ->
    [one] { $count } φωτογραφία
   *[other] { $count } φωτογραφίες
}
library-status-keyword-removed = Αφαιρέθηκε η λέξη-κλειδί: { $count ->
    [one] { $count } φωτογραφία
   *[other] { $count } φωτογραφίες
}
library-not-available = Η βιβλιοθήκη δεν είναι διαθέσιμη. Μπορείτε ακόμα να ανοίξετε μεμονωμένες φωτογραφίες.
library-open-photo = Άνοιγμα φωτογραφίας…
library-no-match = Καμία φωτογραφία δεν ταιριάζει με το φίλτρο.
library-no-photos-here = Δεν υπάρχουν φωτογραφίες εδώ. Σύρετε μερικές σε έναν φάκελο για να τις προσθέσετε.
library-empty = Η βιβλιοθήκη σας είναι άδεια
library-import-photos = Εισαγωγή φωτογραφιών…
library-copy-badge = Αντίγραφο { $variant }
library-new-feedback-badge = 💬 { $count } νέα
library-missing = Λείπει
library-open = Άνοιγμα
library-export = Εξαγωγή…
library-export-hint = Εξαγωγή των επιλεγμένων φωτογραφιών
library-edits-menu = Επεξεργασίες
library-edits-menu-hint = Αντιγραφή και επικόλληση επεξεργασιών, χρήση προεπιλογών ή επαναφορά
library-folders-menu = Φάκελοι
library-change-capture-time = Αλλαγή χρόνου λήψης…
library-change-capture-time-hint = Αν το ρολόι της κάμερας ήταν λάθος
library-remove-from-library = Αφαίρεση από τη βιβλιοθήκη…
library-delete-from-disk = ⚠ Διαγραφή από τον δίσκο…
library-delete-from-disk-hint = Μετακίνηση πρωτοτύπων, πλαϊνών αρχείων XMP και συνοδευτικών RAW+JPEG στον κάδο του OS. Αυτό δεν είναι αφαίρεση μόνο από τον κατάλογο
library-open-hint-video = Αναπαραγωγή αυτού του βίντεο στον προεπιλεγμένο αναπαραγωγό του συστήματος
library-open-hint-awaited = Εμφάνιση της προεπισκόπησης αυτής της φωτογραφίας
library-open-hint-edit = Επεξεργασία αυτής της φωτογραφίας
library-no-preview = Καμία προεπισκόπηση
library-missing-codec-heic = { $os ->
    [linux] Οι φωτογραφίες HEIC χρειάζονται libheif με αποκωδικοποιητή για HEVC. Στο Fedora, εγκαταστήστε το libheif-freeworld από το RPM Fusion· στο Ubuntu και Debian, τα libheif1 και libheif-plugin-libde265. Στη συνέχεια επανεκκινήστε την εφαρμογή
    [windows] Οι φωτογραφίες HEIC χρειάζονται τις «Επεκτάσεις εικόνας HEIF» και «Επεκτάσεις βίντεο HEVC» από το Microsoft Store. Στη συνέχεια επανεκκινήστε την εφαρμογή
    [macos] Οι φωτογραφίες HEIC χρειάζονται αποκωδικοποιητή HEVC συστήματος. Στη συνέχεια επανεκκινήστε την εφαρμογή
   *[other] Οι φωτογραφίες HEIC δεν μπορούν να ανοίξουν σε αυτό το σύστημα
}
library-missing-codec-avif = { $os ->
    [linux] Οι φωτογραφίες AVIF χρειάζονται libheif με αποκωδικοποιητή AV1. Εγκαταστήστε το libheif και το πρόσθετο αποκωδικοποιητή AV1 (τα ονόματα πακέτων διαφέρουν ανά διανομή). Στη συνέχεια επανεκκινήστε την εφαρμογή
    [windows] Οι φωτογραφίες AVIF χρειάζονται libheif με εγκατεστημένο αποκωδικοποιητή AV1. Στη συνέχεια επανεκκινήστε την εφαρμογή
    [macos] Οι φωτογραφίες AVIF χρειάζονται libheif με εγκατεστημένο αποκωδικοποιητή AV1. Στη συνέχεια επανεκκινήστε την εφαρμογή
   *[other] Οι φωτογραφίες AVIF χρειάζονται libheif με εγκατεστημένο αποκωδικοποιητή AV1. Στη συνέχεια επανεκκινήστε την εφαρμογή
}
library-missing-codec-jxl = { $os ->
    [linux] Οι φωτογραφίες JPEG XL χρειάζονται libjxl. Στο Fedora, εγκαταστήστε το libjxl· στο Ubuntu και Debian, το libjxl0.7 ή libjxl0.11. Στη συνέχεια επανεκκινήστε την εφαρμογή
    [windows] Οι φωτογραφίες JPEG XL χρειάζονται libjxl. Εγκαταστήστε τη βιβλιοθήκη JPEG XL για το λειτουργικό σας σύστημα, για παράδειγμα με Homebrew στο macOS. Στη συνέχεια επανεκκινήστε την εφαρμογή
    [macos] Οι φωτογραφίες JPEG XL χρειάζονται libjxl. Εγκαταστήστε τη βιβλιοθήκη JPEG XL για το λειτουργικό σας σύστημα, για παράδειγμα με Homebrew στο macOS. Στη συνέχεια επανεκκινήστε την εφαρμογή
   *[other] Οι φωτογραφίες JPEG XL χρειάζονται libjxl. Εγκαταστήστε τη βιβλιοθήκη JPEG XL για το λειτουργικό σας σύστημα, για παράδειγμα με Homebrew στο macOS. Στη συνέχεια επανεκκινήστε την εφαρμογή
}
library-missing-codec-webp-decode = { $os ->
    [linux] Οι φωτογραφίες WebP χρειάζονται libwebp. Στο Fedora, εγκαταστήστε το libwebp· στο Ubuntu και Debian, το libwebp7. Στη συνέχεια επανεκκινήστε την εφαρμογή
    [windows] Οι φωτογραφίες WebP χρειάζονται libwebp. Εγκαταστήστε τη βιβλιοθήκη WebP για το λειτουργικό σας σύστημα, για παράδειγμα με Homebrew στο macOS. Στη συνέχεια επανεκκινήστε την εφαρμογή
    [macos] Οι φωτογραφίες WebP χρειάζονται libwebp. Εγκαταστήστε τη βιβλιοθήκη WebP για το λειτουργικό σας σύστημα, για παράδειγμα με Homebrew στο macOS. Στη συνέχεια επανεκκινήστε την εφαρμογή
   *[other] Οι φωτογραφίες WebP χρειάζονται libwebp. Εγκαταστήστε τη βιβλιοθήκη WebP για το λειτουργικό σας σύστημα, για παράδειγμα με Homebrew στο macOS. Στη συνέχεια επανεκκινήστε την εφαρμογή
}
library-missing-codec-webp-export = { $os ->
    [linux] Η εξαγωγή WebP χρειάζεται libwebp και libwebpmux. Στο Fedora, εγκαταστήστε το libwebp· στο Ubuntu και Debian, τα libwebp7 και libwebpmux3. Στη συνέχεια επανεκκινήστε την εφαρμογή
    [windows] Η εξαγωγή WebP χρειάζεται libwebp και libwebpmux. Εγκαταστήστε και τις δύο βιβλιοθήκες WebP για το λειτουργικό σας σύστημα, για παράδειγμα με Homebrew στο macOS. Στη συνέχεια επανεκκινήστε την εφαρμογή
    [macos] Η εξαγωγή WebP χρειάζεται libwebp και libwebpmux. Εγκαταστήστε και τις δύο βιβλιοθήκες WebP για το λειτουργικό σας σύστημα, για παράδειγμα με Homebrew στο macOS. Στη συνέχεια επανεκκινήστε την εφαρμογή
   *[other] Η εξαγωγή WebP χρειάζεται libwebp και libwebpmux. Εγκαταστήστε και τις δύο βιβλιοθήκες WebP για το λειτουργικό σας σύστημα, για παράδειγμα με Homebrew στο macOS. Στη συνέχεια επανεκκινήστε την εφαρμογή
}
library-not-for-videos = Αυτό λειτουργεί μόνο με φωτογραφίες. Κάντε διπλό κλικ σε ένα βίντεο για να το αναπαραγάγετε
library-back-to-grid = Πίσω στο πλέγμα (Esc)
library-no-reference-photo = Καμία φωτογραφία αναφοράς
library-loading = Φόρτωση…
library-reference = Αναφορά
library-candidate = Υποψήφια
library-previous-candidate = Προηγούμενη υποψήφια (πλήκτρο αριστερού βέλους)
library-next-candidate = Επόμενη υποψήφια (πλήκτρο δεξιού βέλους)
library-right-filename = Δεξιά: { $filename }
library-no-photo-selected = Καμία φωτογραφία επιλεγμένη
library-back-to-grid-button = Πίσω στο πλέγμα
library-previous-photo = Προηγούμενη φωτογραφία (πλήκτρο αριστερού βέλους)
library-next-photo = Επόμενη φωτογραφία (πλήκτρο δεξιού βέλους)
library-position-of = { $position } από { $total }
library-grid = Πλέγμα
library-error-compare-preview = Αποτυχία ενημέρωσης προεπισκόπησης σύγκρισης: { $technical-details }
library-error-preview-update = Αποτυχία ενημέρωσης προεπισκόπησης: { $technical-details }

# Library sidebar: places, folder and keyword trees, and their menus. Node
# names are user content and stay raw. { $shared } is "yes" or "no".
library-watch-folder = Παρακολούθηση φακέλου…
library-watch-folder-hint = Εισαγωγή νέων φωτογραφιών μόλις εμφανιστούν σε έναν φάκελο, για παράδειγμα κατά τη λήψη φωτογραφιών με συνδεδεμένη κάμερα
library-find-similar = Εύρεση παρόμοιων φωτογραφιών…
library-find-similar-hint = Συγκρίνει πώς φαίνονται οι φωτογραφίες που εμφανίζονται τώρα, για παράδειγμα για να βρει μικρότερα αντίγραφα. Διαβάζει κάθε φωτογραφία μία φορά, κάτι που μπορεί να διαρκέσει πολύ, αλλά τίποτα δεν αλλάζει μέχρι να αποφασίσετε
library-all-photos = Όλες οι φωτογραφίες
library-unsorted = Σε κανέναν φάκελο
library-projects = Έργα
library-folders = Φάκελοι
library-keywords = Λέξεις-κλειδιά
library-projects-empty = Δημιουργήστε ένα έργο για να ομαδοποιήσετε ένα σύνολο εργασίας.
library-folders-empty = Δημιουργήστε έναν φάκελο και στη συνέχεια σύρετε φωτογραφίες πάνω του.
library-keywords-empty = Επιλέξτε φωτογραφίες για να προσθέσετε λέξεις-κλειδιά.
library-project-settings-title = Ρυθμίσεις έργου
library-default-develop-preset = Προεπιλεγμένη προεπιλογή επεξεργασίας
library-default-develop-preset-hint = Εφαρμόζεται όταν ανοίγει μια φωτογραφία χωρίς επεξεργασίες μέσα σε αυτό το έργο
library-export-preset = Προεπιλογή εξαγωγής
library-export-preset-hint = Εφαρμόζεται όταν εξάγονται φωτογραφίες αυτού του έργου
library-project-disk-folder = Φάκελος στον δίσκο
library-project-disk-folder-hint = Για τα αρχεία αυτού του έργου, όπως νέες φωτογραφίες και εξαγωγές. Τα αρχεία που υπάρχουν παραμένουν εκεί που είναι
library-project-disk-folder-none = Κανένας. Επιλέξτε έναν φάκελο ή εισάγετε τη διαδρομή του
library-project-disk-folder-note = Περιέχει μόνο αρχεία. Οι επεξεργασίες, οι αξιολογήσεις και οι λέξεις-κλειδιά παραμένουν στη βιβλιοθήκη, οπότε ένα αντίγραφο του φακέλου δεν τα περιέχει.
library-project-originals-name = Υποφάκελος για νέες φωτογραφίες
library-project-exports-name = Υποφάκελος για εξαγωγές
library-project-folder-used = Αυτός ο φάκελος ανήκει στο έργο «{ $project }», είναι μέσα στον φάκελό του ή τον περιέχει. Επιλέξτε άλλον.
library-project-folder-names = Οι υποφάκελοι χρειάζονται δύο διαφορετικά ονόματα χωρίς χαρακτήρες όπως / ή :
library-project-folder-missing = Αυτός ο φάκελος και ο γύρω του δεν υπάρχουν ή ο δίσκος τους δεν είναι συνδεδεμένος.
library-project-folder-relative = Εισάγετε ολόκληρη τη διαδρομή του φακέλου.
library-project-folder-on-camera = Αυτός ο φάκελος είναι σε κάμερα ή κάρτα μνήμης. Επιλέξτε έναν σε αυτόν τον υπολογιστή ή άλλο δίσκο.
library-project-folder-failed = Ο φάκελος δεν μπόρεσε να δημιουργηθεί: { $technical-details }
library-project-folder-lost = Ο φάκελος αυτού του έργου δεν είναι εκεί. Ο δίσκος του μπορεί να μην είναι συνδεδεμένος. Αν μετακινήθηκε ή μετονομάστηκε, επιλέξτε τη νέα του θέση και αποθηκεύστε: φωτογραφίες με το ίδιο περιεχόμενο βρίσκονται ξανά εκεί.
library-project-all-inside = Όλες οι φωτογραφίες αυτού του έργου είναι αποθηκευμένες σε αυτόν
library-project-elsewhere = { $count } από { $total } φωτογραφίες είναι αποθηκευμένες αλλού
library-show-them = Εμφάνισή τους
library-only-elsewhere = Εμφανίζονται μόνο φωτογραφίες έξω από τον φάκελο στον δίσκο του έργου
library-show-all-again = Εμφάνιση όλων
library-status-already-in = Ήδη στο { $name }
library-status-added-to = Προστέθηκαν { $count ->
    [one] { $count } φωτογραφία
   *[other] { $count } φωτογραφίες
} στο { $name }
library-delete-smart-folder-title = Διαγραφή του έξυπνου φακέλου { $name };
library-delete-smart-folder-text = { $shared ->
    [yes] Όλες οι φωτογραφίες παραμένουν στη βιβλιοθήκη. Δεν συγχρονίζεται εδώ πια, αλλά παραμένει στο Hub και σε άλλους υπολογιστές. Μπορείτε να το αναιρέσετε μέχρι να κλείσετε το Lumenark.
   *[no] Όλες οι φωτογραφίες παραμένουν στη βιβλιοθήκη. Μπορείτε να το αναιρέσετε μέχρι να κλείσετε το Lumenark.
}
library-delete-folder-title = Διαγραφή του φακέλου { $name };
library-delete-folder-text = { $shared ->
    [yes] Οι υποφάκελοί του διαγράφονται επίσης. Όλες οι φωτογραφίες παραμένουν στη βιβλιοθήκη. Δεν συγχρονίζεται εδώ πια, αλλά παραμένει στο Hub και σε άλλους υπολογιστές. Μπορείτε να το αναιρέσετε μέχρι να κλείσετε το Lumenark.
   *[no] Οι υποφάκελοί του διαγράφονται επίσης. Όλες οι φωτογραφίες παραμένουν στη βιβλιοθήκη. Μπορείτε να το αναιρέσετε μέχρι να κλείσετε το Lumenark.
}
library-delete-keyword-title = Διαγραφή της λέξης-κλειδιού { $name };
library-delete-keyword-text = Αφαιρείται από όλες τις φωτογραφίες, με τις λέξεις-κλειδιά μέσα της. Οι φωτογραφίες παραμένουν στη βιβλιοθήκη. Μπορείτε να το αναιρέσετε μέχρι να κλείσετε το Lumenark.
library-folders-hint = Οι φάκελοι υπάρχουν μόνο στο Lumenark. Μια φωτογραφία μπορεί να είναι σε πολλούς από αυτούς και το αρχείο της δεν μετακινείται ποτέ
library-keywords-hint = Μια φωτογραφία με λέξη-κλειδί βρίσκεται επίσης από τις λέξεις-κλειδιά γύρω της
library-header-menu-hint = Αλλάξτε τι είναι επιλεγμένο παρακάτω
library-header-menu-disabled-hint = Επιλέξτε πρώτα κάτι παρακάτω
library-new-folder-hint = Νέος φάκελος
library-new-keyword-hint = Νέα λέξη-κλειδί
library-shared-project-locked = Δεν επιτρέπεται να αλλάξετε αυτό το κοινόχρηστο έργο
library-shared-project-menu = Κοινόχρηστο έργο…
library-invite-members = Πρόσκληση και μέλη…
library-members = Μέλη…
library-sync-now = Συγχρονισμός τώρα
library-stop-sharing = Διακοπή κοινής χρήσης…
library-leave = Αποχώρηση…
library-share = Κοινή χρήση…
library-edit-rule = Επεξεργασία κανόνα
library-project-settings-menu = Ρυθμίσεις έργου…
library-import-into-folder = Εισαγωγή σε φάκελο…
library-new-subfolder = Νέος υποφάκελος
library-new-keyword-inside = Νέα λέξη-κλειδί μέσα
library-move-to = Μετακίνηση σε
library-top-level = Ανώτερο επίπεδο
library-merge-into = Συγχώνευση σε
library-merge-into-hint = Αντικαταστήστε αυτή τη λέξη-κλειδί με άλλη σε όλες τις φωτογραφίες
library-delete-menu = Διαγραφή…
library-none-choice = — κανένα —

# Library filter bar and smart-folder rule editing. { $color } is a stable
# app-side key (the canonical catalog value), not translated data.
library-search-hint = Αναζήτηση
library-at-least = Τουλάχιστον
library-flag-picks = Επιλογές
library-flag-none = Χωρίς σημαία
library-flag-rejects = Απορρίψεις
library-flag-pick = Επιλογή
library-flag-reject = Απόρριψη
library-date-from = Από
library-date-to = έως
library-any-time = Οποιαδήποτε στιγμή
library-last-days = Τελευταίες { $days } ημέρες
library-any-camera = Οποιαδήποτε κάμερα
library-any-lens = Οποιοσδήποτε φακός
library-selected-cameras = { $count } κάμερες
library-selected-lenses = { $count } φακοί
library-clear-filter = Εκκαθάριση φίλτρου
library-shown-selected = { $shown } από { $total } εμφανίζονται, { $selected } επιλεγμένα
library-select-all = Επιλογή όλων
library-select-none = Καμία επιλογή
library-save-as-smart-folder = Αποθήκευση ως έξυπνου φακέλου
library-save-as-smart-folder-hint = Ένας φάκελος που περιέχει πάντα τις φωτογραφίες που εμφανίζονται τώρα και νέες που ταιριάζουν
library-rule-of = Κανόνας του { $name }:
library-rule-hint = Επιλέξτε έναν φάκελο ή λέξη-κλειδί στα αριστερά και ένα φίλτρο παραπάνω.
library-save-rule = Αποθήκευση κανόνα
library-save-rule-disabled-hint = Ένας έξυπνος φάκελος δεν μπορεί να βασίζεται σε άλλον έξυπνο φάκελο
library-match-all = Όλα
library-match-all-hint = Πρέπει να πληρούνται όλες οι συνθήκες (AND)
library-match-any = Οποιοδήποτε
library-match-any-hint = Μπορεί να πληρούται οποιαδήποτε συνθήκη (OR)
library-photo-size-hint = Μέγεθος των φωτογραφιών
library-second-window-hint = Εμφάνιση της επιλεγμένης φωτογραφίας μεγάλα σε άλλη οθόνη
library-second-window = Δεύτερο παράθυρο
library-focus-mode-hint = Εμφάνιση μόνο της φωτογραφίας, χωρίς πλαίσια
library-focus-mode = Λειτουργία εστίασης
library-select-photo-first = Επιλέξτε πρώτα μια φωτογραφία
library-compare = Σύγκριση
library-compare-hint = Σύγκριση δύο φωτογραφιών δίπλα-δίπλα
library-loupe = Μεγεθυντικός φακός
library-loupe-hint = Εμφάνιση της επιλεγμένης φωτογραφίας μεγάλα
library-grid-hint = Εμφάνιση μικρών φωτογραφιών
library-date-hint = Έτος-μήνας-ημέρα
library-color-label = { $color ->
    [red] Κόκκινο
    [orange] Πορτοκαλί
    [yellow] Κίτρινο
    [green] Πράσινο
    [blue] Μπλε
    [purple] Μωβ
   *[magenta] Ματζέντα
}

# Library details panel. Keyword paths and file names are user content.
library-select-photo-hint = Επιλέξτε μια φωτογραφία για να την αξιολογήσετε ή να την προσθέσετε σε φακέλους.
library-double-click-hint = Κάντε διπλό κλικ σε μια φωτογραφία για να την επεξεργαστείτε ή σε ένα βίντεο για να το αναπαραγάγετε.
library-edits-menu-button = Επεξεργασίες ⏷
library-folders-menu-button = Φάκελοι ⏷
library-shared-no-edit = Δεν επιτρέπεται να επεξεργαστείτε μερικές από αυτές τις φωτογραφίες κοινόχρηστων έργων.
library-suggest-keywords = Πρόταση λέξεων-κλειδιών
library-suggest-keywords-hint = Αφήστε το AI να βρει λέξεις-κλειδιά για τις επιλεγμένες φωτογραφίες
library-file-missing = Το αρχείο λείπει
library-file = Αρχείο
library-jpeg = JPEG
library-taken = Λήψη
library-size = Μέγεθος
# An example of a keyword below another one.
library-keyword-example-hint = Μέρη/Ιταλία
library-keyword-remove-hint = { $path }{"\u000A"}Κάντε κλικ για αφαίρεση
library-keyword-removable = { $name } ✖
library-keyword-removable-count = { $name } ({ $count }) ✖
library-new-folder-button = + Νέος φάκελος
library-remove-from-folder = Αφαίρεση από αυτόν τον φάκελο
library-remove-from-folder-hint = Η φωτογραφία παραμένει στη βιβλιοθήκη και στους άλλους φακέλους της

# Library capture-time dialog. Dates, offsets, and zone names are raw values;
# EXIF and XMP are technical tokens.
library-capture-time-title = Αλλαγή του χρόνου λήψης { $count ->
    [one] { $count } φωτογραφίας
   *[other] { $count } φωτογραφιών
}
library-capture-time-originals-stay = Τα αρχικά αρχεία παραμένουν ως έχουν.
library-capture-time-local-unchanged = Οι τιμές τοπικής ημερομηνίας και ώρας παραμένουν αμετάβλητες.
library-unknown = Άγνωστο
library-new-utc-offset = Νέα απόκλιση UTC: { $offset }
library-capture-time-restore-original = Επαναφορά της αρχικής τιμής αρχείου, συμπεριλαμβανομένης της απόκλισής της και της ζώνης.
library-capture-time-offset-error = Εισάγετε μια απόκλιση όπως +02:00 ή -05:30 ή αφήστε την κενή
library-capture-time-exact-error = Εισάγετε ημερομηνία και ώρα όπως 2025-12-31 18:30:00
library-reset-to-original = Επαναφορά στο πρωτότυπο
library-move-by-amount = Μετακίνηση κατά ένα ποσό
library-move-by-amount-hint = Για παράδειγμα μετά από ένα ταξίδι με λάθος ζώνη ώρας
library-later = Αργότερα
library-earlier = Νωρίτερα
library-days = Ημέρες
library-hours = Ώρες
library-minutes = Λεπτά
library-seconds = Δευτερόλεπτα
library-exact-time-of-photo = Εισάγετε την ακριβή ώρα μιας φωτογραφίας
library-exact-time-hint = Για παράδειγμα ενός ρολογιού στη φωτογραφία ή από άλλη κάμερα
library-others-move-same = Οι υπόλοιπες μετακινούνται κατά το ίδιο ποσό.
library-year-month-day-hours-minutes = Έτος-μήνας-ημέρα ώρες:λεπτά
library-change-utc-offset = Αλλαγή της απόκλισης UTC
library-change-utc-offset-hint = Για παράδειγμα +02:00 ή -05:30. Οι ονομαστικές ζώνες δεν μετατρέπονται.
library-offset-empty-hint = Αφήστε κενό όταν η απόκλιση είναι άγνωστη. Οι τοπικές ώρες παραμένουν αμετάβλητες.
library-same-offset-all = Η ίδια απόκλιση εφαρμόζεται σε κάθε επιλεγμένη φωτογραφία.
library-previous-photo-hint = Προηγούμενη φωτογραφία
library-next-photo-hint = Επόμενη φωτογραφία
library-photo = Φωτογραφία
library-now = Τώρα
library-new = Νέα
library-stays-as-it-is = Παραμένει ως έχει
library-and-more = Και { $count } ακόμα
library-no-time-to-change = Χωρίς ώρα για αλλαγή, οπότε παραμένουν ως έχουν: { $count ->
    [one] { $count } φωτογραφία
   *[other] { $count } φωτογραφίες
}
library-status-capture-time-changed = Ο χρόνος λήψης άλλαξε: { $count ->
    [one] { $count } φωτογραφία
   *[other] { $count } φωτογραφίες
}
library-status-capture-time-offset-changed = Η απόκλιση χρόνου λήψης άλλαξε: { $count ->
    [one] { $count } φωτογραφία
   *[other] { $count } φωτογραφίες
}
library-status-capture-time-reset = Ο χρόνος λήψης επαναφέρθηκε: { $count ->
    [one] { $count } φωτογραφία
   *[other] { $count } φωτογραφίες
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
        [estimated] εκτιμώμενη από την τροποποίηση του αρχείου
        [edited] επεξεργασμένη
       *[legacy] παλαιού τύπου
    }
    [offset-provenance] { $time } — { $offset }, { $provenance-kind ->
        [none] { "" }
        [exif] EXIF
        [xmp] XMP
        [estimated] εκτιμώμενη από την τροποποίηση του αρχείου
        [edited] επεξεργασμένη
       *[legacy] παλαιού τύπου
    }
    [zone-provenance] { $time } — { $zone }, { $provenance-kind ->
        [none] { "" }
        [exif] EXIF
        [xmp] XMP
        [estimated] εκτιμώμενη από την τροποποίηση του αρχείου
        [edited] επεξεργασμένη
       *[legacy] παλαιού τύπου
    }
   *[offset-zone-provenance] { $time } — { $offset }, { $zone }, { $provenance-kind ->
        [none] { "" }
        [exif] EXIF
        [xmp] XMP
        [estimated] εκτιμώμενη από την τροποποίηση του αρχείου
        [edited] επεξεργασμένη
       *[legacy] παλαιού τύπου
    }
}

# Library comment thread. Author names and comment bodies are user content.
library-comments = Σχόλια
library-comments-multiple = Τα σχόλια επεξεργάζονται μία φωτογραφία κάθε φορά. Επιλέξτε μία φωτογραφία για να διαβάσετε και να γράψετε τα σχόλιά της.
library-comments-video = Τα βίντεο δεν έχουν σχόλια σε αυτή την έκδοση.
library-no-comments-yet = Δεν υπάρχουν σχόλια ακόμα.
library-comment-signed-hint = Τα νέα σχόλια υπογράφονται “{ $author }”. Αλλάξτε το όνομα στις ρυθμίσεις Συνεργασίας.
library-write-comment = Γράψτε ένα σχόλιο
library-delete-comment-question = Να διαγραφεί αυτό το σχόλιο;
library-status-comment-added = Το σχόλιο προστέθηκε
library-status-comment-saved = Το σχόλιο αποθηκεύτηκε
library-status-comment-deleted = Το σχόλιο διαγράφηκε

# Library description and custom-field editors. { $field } and { $name } are
# stable keys or raw user content; custom field labels are user content.
library-description-field = { $field ->
    [title] Τίτλος
    [caption] Λεζάντα
    [creator] Δημιουργός
   *[copyright] Πνευματικά δικαιώματα
}
library-description-field-in-text = { $field ->
    [title] τίτλος
    [caption] λεζάντα
    [creator] δημιουργός
   *[copyright] πνευματικά δικαιώματα
}
library-gps-location-in-text = Τοποθεσία GPS
library-custom-field = Προσαρμοσμένο πεδίο
library-custom-field-in-text = “{ $name }”
library-remove-field-hint = Αφαίρεση του πεδίου «{ $field }»
library-status-description-changed = { $field-kind ->
    [fixed] { $field ->
        [title] Τίτλος
        [caption] Λεζάντα
        [creator] Δημιουργός
        [location] GPS
       *[copyright] Πνευματικά δικαιώματα
    }
    [custom] { $name }
   *[custom-missing] Προσαρμοσμένο πεδίο
} άλλαξε: { $count ->
    [one] { $count } φωτογραφία
   *[other] { $count } φωτογραφίες
}
library-remove-field-question = Να αφαιρεθεί το πεδίο «{ $field }» από { $count ->
    [one] { $count } φωτογραφία
   *[other] { $count } φωτογραφίες
};
library-replace-field-question = Να αντικατασταθεί το πεδίο «{ $field }» σε { $count ->
    [one] { $count } φωτογραφία
   *[other] { $count } φωτογραφίες
};
library-description-question-text = Μερικές από αυτές έχουν ήδη τιμή.
library-fill-creator-copyright = Συμπληρώστε δημιουργό και πνευματικά δικαιώματα
library-fill-creator-copyright-hint = Χρησιμοποιήστε τα κείμενα των ρυθμίσεων όπου λείπουν
library-status-creator-copyright-changed = Δημιουργός και πνευματικά δικαιώματα: { $count ->
    [one] { $count } φωτογραφία άλλαξε
   *[other] { $count } φωτογραφίες άλλαξαν
}
library-custom-fields-button = Προσαρμοσμένα πεδία…
library-custom-fields-hint = Προσθέστε πεδία για άλλες πληροφορίες, όπως έναν πελάτη ή έναν αριθμό εργασίας
library-fill-in-menu = Συμπλήρωση ⏷
library-fill-in-hint = Χρησιμοποιήστε ένα πρότυπο για προσαρμοσμένα πεδία που δεν έχουν τιμή ακόμα
library-status-template-nothing = { $name }: δεν υπήρχε κάτι να συμπληρωθεί
library-status-template-changed = { $name }: { $count ->
    [one] { $count } φωτογραφία άλλαξε
   *[other] { $count } φωτογραφίες άλλαξαν
}
library-error-gps-location = Αυτή δεν είναι τοποθεσία GPS: χρησιμοποιήστε μοίρες όπως 48.505, 2.26
library-different-values = Διαφορετικές τιμές
library-location-hint = Όπως 48.505, 2.26
library-error-find-photos-without-metadata = Αποτυχία εύρεσης φωτογραφιών χωρίς μεταδεδομένα: { $technical-details }
library-error-read-photos-metadata = Αποτυχία ανάγνωσης μεταδεδομένων φωτογραφιών: { $technical-details }
library-template-added-hint = Προστέθηκε σε εισαγμένες φωτογραφίες που δεν έχουν δημιουργό ή πνευματικά δικαιώματα.
library-your-name-hint = Το όνομά σας
library-copyright-hint = © { "{year}" } Το όνομά σας
library-year-hint = { "{year}" } είναι το έτος στο οποίο τραβήχτηκε μια φωτογραφία.

# Library photo merging. { $kind } and { $projection } are stable app-side
# keys; file names are raw values.
library-merge-to-hdr = Συγχώνευση σε HDR…
library-merge-to-hdr-hint = Δημιουργεί μία φωτογραφία από RAW φωτογραφίες της ίδιας σκηνής με διαφορετικές εκθέσεις. Έχει λεπτομέρειες σε φωτεινά και σκοτεινά μέρη και μπορεί να επεξεργαστεί όπως μια RAW φωτογραφία
library-merge-to-panorama = Συγχώνευση σε πανοραμική…
library-merge-to-panorama-hint = Δημιουργεί μία ευρεία φωτογραφία από RAW φωτογραφίες που επικαλύπτονται. Μπορεί να επεξεργαστεί όπως μια RAW φωτογραφία
library-status-merge-wait = Περιμένετε μέχρι να συγχωνευτούν οι άλλες φωτογραφίες
library-status-merge-select-two = Επιλέξτε τουλάχιστον δύο διαφορετικές φωτογραφίες
library-merge-title = Συγχώνευση { $count ->
    [one] { $count } φωτογραφίας
   *[other] { $count } φωτογραφιών
} σε { $kind ->
    [hdr] HDR
   *[panorama] πανοραμική
}
library-merge-saved-as = Αποθηκεύεται ως αρχείο DNG δίπλα στις φωτογραφίες. Αυτές παραμένουν ως έχουν.
library-merge-problem-raw-only = Μόνο RAW φωτογραφίες μπορούν να συγχωνευτούν
library-merge-problem-too-many = Επιλέξτε το πολύ { $max } φωτογραφίες
library-merge-problem-cameras = Οι φωτογραφίες είναι από διαφορετικές κάμερες
library-status-merging = Συγχώνευση φωτογραφιών…
library-status-merging-stopped = Η συγχώνευση διακόπηκε
library-error-merge = Αποτυχία συγχώνευσης των φωτογραφιών: { $technical-details }
library-merge-progress = Συγχώνευση φωτογραφιών
library-hdr-description = Η νέα φωτογραφία μοιάζει με αυτή της μεσαίας έκθεσης, αλλά διατηρεί λεπτομέρειες σε φωτεινά και σκοτεινά μέρη. Στην ενότητα Develop, μειώστε την Έκθεση και αυξήστε τις Σκιές για να φανούν.
library-hdr-align = Ευθυγράμμιση φωτογραφιών
library-hdr-align-hint = Για φωτογραφίες που τραβήχτηκαν χωρίς τρίποδο
library-hdr-remove-movement = Αφαίρεση κίνησης
library-hdr-remove-movement-hint = Χρησιμοποιεί μόνο μία φωτογραφία όπου κάτι κινήθηκε, για παράδειγμα άνθρωποι ή φύλλα
library-panorama-description = Οι φωτογραφίες πρέπει να επικαλύπτονται, ιδανικά κατά το ένα τρίτο, και να έχουν τραβηχτεί από το ίδιο σημείο. Η σειρά τους δεν έχει σημασία.
library-projection = Προβολή
library-projection-name = { $projection ->
    [automatic] Αυτόματη
    [perspective] Προοπτική
    [cylinder] Κύλινδρος
   *[sphere] Σφαίρα
}
library-projection-hint = { $projection ->
    [automatic] Επιλέγει την προβολή ανάλογα με το πόσο δείχνουν οι φωτογραφίες
    [perspective] Όλες οι ευθείες γραμμές παραμένουν ευθείες. Για στενές όψεις
    [cylinder] Οι κατακόρυφες γραμμές παραμένουν ευθείες. Για ευρείες όψεις
   *[sphere] Για όψεις ευρείες και υψηλές, έως και περιμετρικά
}
library-panorama-crop = Περικοπή κενών άκρων
library-panorama-crop-hint = Τα άκρα μιας πανοραμικής δεν είναι ευθεία. Χωρίς αυτό, τα γύρω τμήματα είναι μαύρα
library-status-merged = Συγχωνεύτηκε σε { $name }{ $not-aligned-kind ->
    [zero] { "" }
   *[nonzero] { ". " }{ $not-aligned ->
        [one] { $not-aligned } φωτογραφία δεν ευθυγραμμίστηκε
       *[other] { $not-aligned } φωτογραφίες δεν ευθυγραμμίστηκαν
    }
}

# Library missing-file search. Paths and reasons are raw values. { $state } is
# "stopped" or "finished"; the *-kind arguments are "zero" or "nonzero".
library-find-missing-file = Εύρεση χαμένου αρχείου…
library-find-missing-file-hint = Επιλέξτε πού βρίσκεται τώρα το αρχείο. Θα βρεθούν και άλλες χαμένες φωτογραφίες που μετακινήθηκαν με τον ίδιο τρόπο
library-search-folder-button = Αναζήτηση φακέλου για χαμένα αρχεία…
library-search-folder-hint = Αναζητά όλα τα χαμένα αρχεία της συλλογής σε έναν φάκελο και τους υποφακέλους του, κατά όνομα και περιεχόμενο
library-missing-files = Χαμένα αρχεία: { $count }
library-missing-files-hint = Τα αρχεία τους μετακινήθηκαν, μετονομάστηκαν ή διαγράφηκαν, ή ο δίσκος τους δεν είναι συνδεδεμένος
library-show-only-these = Εμφάνιση μόνο αυτών
library-status-wait-search-import = Περιμένετε μέχρι να ολοκληρωθεί η τρέχουσα αναζήτηση ή εισαγωγή
library-status-looking-for-missing = Αναζήτηση χαμένων αρχείων…
library-error-check-files = Αποτυχία ελέγχου των αρχείων: { $technical-details }
library-error-no-file-found = Δεν βρέθηκε ξανά κανένα αρχείο: { $technical-details }
library-stop-search = Διακοπή αναζήτησης
library-progress-of = { $done } από { $total }
library-status-search-result = { $state ->
    [stopped] Η αναζήτηση διακόπηκε
   *[finished] Η αναζήτηση ολοκληρώθηκε
}: { $found ->
    [one] { $found } φωτογραφία βρέθηκε ξανά
   *[other] { $found } φωτογραφίες βρέθηκαν ξανά
}{ $companions-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $companions } JPEG RAW φωτογραφιών
}{ $missing-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $missing } λείπουν ακόμα
}{ $failed-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $failed } δεν διαβάστηκαν
}{ $details-kind ->
    [zero] { "" }
   *[nonzero] { ": " }{ $technical-details }
}
library-find-file-dialog-title = Εύρεση { $name }
library-search-folder-dialog-title = Αναζήτηση φακέλου για χαμένα αρχεία

# Library RAW+JPEG pairs.
library-combine-pairs = Συνδυασμός RAW και JPEG
library-combine-pairs-hint = Οι επιλεγμένες RAW και JPEG ή HEIC φωτογραφίες με το ίδιο όνομα γίνονται μία φωτογραφία, αν βρίσκονται στον ίδιο φάκελο ή τραβήχτηκαν την ίδια στιγμή. Τα αρχεία παραμένουν στη θέση τους
library-separate-pairs = Διαχωρισμός RAW και JPEG
library-separate-pairs-hint = Το JPEG γίνεται ξεχωριστή φωτογραφία, με τα ίδια μεταδεδομένα αλλά χωρίς επεξεργασίες
library-error-find-pairs = Αποτυχία εύρεσης ζευγών RAW και JPEG: { $technical-details }
library-status-pairs-not-combined-copies = Δεν συνδυάστηκαν, επειδή το JPEG έχει εικονικά αντίγραφα. Αφαιρέστε τα πρώτα
library-status-pairs-none-selected = Δεν είναι επιλεγμένες RAW και JPEG φωτογραφίες με το ίδιο όνομα
library-status-pairs-combined = RAW και JPEG συνδυάστηκαν: { $count ->
    [one] { $count } φωτογραφία
   *[other] { $count } φωτογραφίες
}
library-error-combine-pairs = Αποτυχία συνδυασμού RAW και JPEG: { $technical-details }
library-pair-question-title = Συνδυασμός RAW και JPEG { $count ->
    [one] { $count } φωτογραφίας
   *[other] { $count } φωτογραφιών
};
library-pair-question-text = Η RAW και η JPEG φωτογραφία έχουν διαφορετικές αξιολογήσεις, ετικέτες, σημαίες ή κείμενα, ή το JPEG έχει επεξεργασίες. Ποιες θέλετε να κρατήσετε; Οι λέξεις-κλειδιά και οι φάκελοι και των δύο διατηρούνται.
action-combine = Συνδυασμός
library-pair-raw-choice = Της RAW φωτογραφίας
library-pair-raw-hint = Οι επεξεργασίες της JPEG φωτογραφίας διαγράφονται. Αυτό δεν μπορεί να αναιρεθεί.
library-pair-jpeg-choice = Της JPEG φωτογραφίας
library-pair-jpeg-hint = Αν έχει επεξεργασίες, αυτές αντικαθιστούν εκείνες της RAW φωτογραφίας, οι οποίες παραμένουν στο ιστορικό. Μπορεί να φαίνονται διαφορετικές σε μια RAW φωτογραφία.
library-error-separate-pairs = Αποτυχία διαχωρισμού RAW και JPEG: { $technical-details }
library-status-pairs-separated = RAW και JPEG διαχωρίστηκαν: { $count ->
    [one] { $count } φωτογραφία
   *[other] { $count } φωτογραφίες
}{ $failed-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $failed } απέτυχαν
}{ $details-kind ->
    [zero] { "" }
   *[nonzero] { ": " }{ $technical-details }
}

# Library similar-photo search and review. { $state } is "stopped", "no-new",
# "none", or "found"; { $choice } is "skip", "replace", or "keep-both"; the
# *-kind and sep-* arguments are stable app-side keys.
library-status-looking-for-similar = Αναζήτηση παρόμοιων φωτογραφιών…
library-error-find-similar = Αποτυχία εύρεσης παρόμοιων φωτογραφιών: { $technical-details }
library-similar-photos-button = Παρόμοιες φωτογραφίες: { $count ->
    [one] { $count } ομάδα
   *[other] { $count } ομάδες
}…
library-show-kept-button = Εμφάνιση { $count ->
    [one] { $count } φωτογραφίας
   *[other] { $count } φωτογραφιών
} που κρατήθηκαν πριν…
library-show-kept-hint = Αποφασίστε ξανά για παρόμοιες φωτογραφίες που θέλατε να κρατήσετε
library-similar-stop-hint = Φωτογραφίες που συγκρίθηκαν ήδη δεν διαβάζονται ξανά την επόμενη φορά
library-similar-progress-hint = Αναζήτηση παρόμοιων φωτογραφιών
library-status-similar-found = { $state ->
    [stopped] Η αναζήτηση παρόμοιων φωτογραφιών διακόπηκε. Η επόμενη συνεχίζει από εκεί
    [no-new] Δεν υπάρχουν νέες παρόμοιες φωτογραφίες ανάμεσα σε { $count ->
        [one] { $count } φωτογραφία
       *[other] { $count } φωτογραφίες
    }
    [none] Δεν υπάρχουν παρόμοιες φωτογραφίες ανάμεσα σε { $count ->
        [one] { $count } φωτογραφία
       *[other] { $count } φωτογραφίες
    }
   *[found] { $groups ->
        [one] { $groups } ομάδα
       *[other] { $groups } ομάδες
    } παρόμοιων φωτογραφιών ανάμεσα σε { $count ->
        [one] { $count } φωτογραφία
       *[other] { $count } φωτογραφίες
    }
}{ $kept-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $kept } κρατήθηκαν πριν
}{ $left-out-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $left-out } δεν μπόρεσαν να συγκριθούν
}
library-similar-choice-name = { $choice ->
    [skip] Αφαίρεση
    [replace] Αντικατάσταση
   *[keep-both] Κράτημα και των δύο
}
library-similar-choice-description = { $choice ->
    [skip] Κρατείται μόνο η φωτογραφία στα αριστερά
    [replace] Αρχείο της δεξιάς φωτογραφίας, επεξεργασίες της αριστερής
   *[keep-both] Και οι δύο παραμένουν και δεν βρίσκονται ξανά μαζί
}
library-similar-choice-key-hint = { $choice ->
    [skip] Η φωτογραφία στα δεξιά αφαιρείται από τη συλλογή όταν το εφαρμόσετε.
    [replace] Η αριστερή φωτογραφία κρατά τα πάντα εκτός από το αρχείο της. Η εγγραφή στα δεξιά αφαιρείται με τις δικές της επεξεργασίες. Το προηγούμενο αρχείο παραμένει στον δίσκο.
   *[keep-both] Μέχρι να αποκτήσει μία από αυτές άλλο αρχείο.
} Επίσης το πλήκτρο { $number }
library-similar-choice-disabled-hint = Ένα αρχείο RAW και μια άλλη μορφή δεν μπορούν να αντικαταστήσουν το ένα το άλλο, ούτε φωτογραφίες που αποτελούνται από ένα RAW και ένα JPEG αρχείο
library-similar-kept-before = Κρατήθηκε πριν
library-similar-undecided = Αναποφάσιστο
library-similar-stays = Παραμένει
library-similar-similar = Παρόμοια
library-similar-better-hint = Παραμένει αντί της φωτογραφίας στα αριστερά και αποφασίζετε για εκείνη αργότερα
library-similar-remove-rest = Αφαίρεση των υπολοίπων
library-similar-remove-rest-hint = Αφαιρεί όλες τις φωτογραφίες αυτής της ομάδας για τις οποίες δεν αποφασίσατε. Τίποτα δεν συμβαίνει πριν εφαρμόσετε τις επιλογές σας
library-similar-measuring = Σύγκριση της ευκρίνειας…
library-similar-undecided-count = { $count } αναποφάσιστα
library-similar-apply = Εφαρμογή επιλογών
library-similar-apply-confirm = Εφαρμογή επιλογών…
library-similar-apply-disabled-hint = Δεν υπάρχουν επιλογές ακόμα. Οι αναποφάσιστες φωτογραφίες παραμένουν
library-similar-decisions-summary = Αφαίρεση: { $removed } · Αντικατάσταση: { $replaced } · Κράτημα: { $kept }
library-status-similar-applied = Παρόμοιες φωτογραφίες: { $replaced-kind ->
    [zero] { "" }
   *[nonzero] { $replaced } αντικαταστάθηκαν
}{ $removed-kind ->
    [zero] { "" }
   *[nonzero] { $sep-removed ->
        [yes] { ", " }
       *[no] { "" }
    }{ $removed } αφαιρέθηκαν
}{ $kept-kind ->
    [zero] { "" }
   *[nonzero] { $sep-kept ->
        [yes] { ", " }
       *[no] { "" }
    }{ $kept } κρατήθηκαν
}
library-similar-question-text = { $replaced-kind ->
    [zero] { "" }
   *[nonzero] { $replaced ->
        [one] { $replaced } φωτογραφία θα χρησιμοποιήσει άλλο αρχείο και θα κρατήσει τις επεξεργασίες.
       *[other] { $replaced } φωτογραφίες θα χρησιμοποιήσουν άλλο αρχείο και θα κρατήσουν τις επεξεργασίες.
    }
}{ $removed-kind ->
    [zero] { "" }
   *[nonzero] { $sep-removed ->
        [yes] { " " }
       *[no] { "" }
    }{ $removed ->
        [one] { $removed } φωτογραφία θα αφαιρεθεί, με εικονικά αντίγραφα, επεξεργασίες, αξιολογήσεις και λέξεις-κλειδιά.
       *[other] { $removed } φωτογραφίες θα αφαιρεθούν, με εικονικά αντίγραφα, επεξεργασίες, αξιολογήσεις και λέξεις-κλειδιά.
    }
}{ $kept-kind ->
    [zero] { "" }
   *[nonzero] { $sep-kept ->
        [yes] { " " }
       *[no] { "" }
    }{ $kept ->
        [one] { $kept } φωτογραφία θα κρατηθεί και δεν θα βρεθεί ξανά ως παρόμοια.
       *[other] { $kept } φωτογραφίες θα κρατηθούν και δεν θα βρεθούν ξανά ως παρόμοιες.
    }
}
library-similar-close-question = Κλείσιμο χωρίς εφαρμογή { $count ->
    [one] { $count } επιλογής
   *[other] { $count } επιλογών
};
library-similar-close-text = Όλες οι φωτογραφίες παραμένουν ως έχουν.
action-close = Κλείσιμο
library-similar-apply-question = Εφαρμογή { $count ->
    [one] { $count } επιλογής
   *[other] { $count } επιλογών
};
action-apply = Εφαρμογή
library-similar-undo-hint = Μπορείτε να το αναιρέσετε μέχρι να κλείσετε το Lumenark.
library-similar-undo-hover-hint = Μπορείτε να το αναιρέσετε μέχρι να κλείσετε το Lumenark
library-similar-show-kept-button = Εμφάνιση { $count } που κρατήθηκαν πριν…
library-similar-show-kept-hint = Αναζήτηση ξανά, με παρόμοιες φωτογραφίες που θέλατε να κρατήσετε
library-similar-keep-files = Κράτημα των αφαιρεμένων αρχείων στον δίσκο
library-similar-trash-files = Μετακίνηση των αφαιρεμένων αρχείων στα σκουπίδια
library-similar-trash-warning = ⚠ Τα πρωτότυπα, τα συνοδευτικά αρχεία XMP και τα αρχεία JPEG των RAW φωτογραφιών φεύγουν από τους φακέλους τους. Δεν μπορείτε να το αναιρέσετε, και οι προηγούμενες αλλαγές της συλλογής δεν μπορούν να αναιρεθούν ούτε μετά
library-status-similar-wait-loaded = Περιμένετε μέχρι να φορτωθούν και οι δύο φωτογραφίες και δοκιμάστε ξανά
library-error-similar-save-edits = Τίποτα δεν άλλαξε, επειδή η αποθήκευση των επεξεργασιών απέτυχε: { $technical-details }
library-similar-all-photos = Όλες οι φωτογραφίες
library-similar-all-photos-hint = Πίσω σε όλες τις φωτογραφίες (Esc)
library-similar-group-of = Ομάδα { $group } από { $groups }, { $count ->
    [one] { $count } φωτογραφία
   *[other] { $count } φωτογραφίες
}
library-similar-identical = Τα αρχεία είναι πανομοιότυπα
library-similar-look-alike = Μοιάζουν μεταξύ τους. Μπορεί να είναι αντίγραφο ή άλλη φωτογραφία του ίδιου θέματος
library-similar-not-compared = Δεν συγκρίθηκαν: { $count ->
    [one] { $count } φωτογραφία
   *[other] { $count } φωτογραφίες
}
library-similar-missing-files = Αρχεία που λείπουν: { $count }
library-similar-not-read = Δεν διαβάστηκε
library-similar-apply-first = Εφαρμόστε πρώτα τις επιλογές σας
library-similar-video = Βίντεο

# Library undo and redo. { $step } is the stable LibraryStepKind key; { $verb } and
# { $travel } are the stable keys "undo" or "redo".
library-undo = Αναίρεση
library-redo = Επανάληψη
library-undo-hint = { $travel ->
    [undo] Αναίρεση
   *[redo] Επανάληψη
}: { $step ->
    [add-to-folder] Προσθήκη σε φάκελο
    [remove-from-folder] Αφαίρεση από φάκελο
    [create-folder] Δημιουργία φακέλου
    [create-smart-folder] Δημιουργία έξυπνου φακέλου
    [create-project] Δημιουργία έργου
    [project-settings] Ρυθμίσεις έργου
    [change-smart-folder] Αλλαγή έξυπνου φακέλου
    [move-folder] Μετακίνηση φακέλου
    [rename-folder] Μετονομασία φακέλου
    [delete-folder] Διαγραφή φακέλου
    [add-keyword] Προσθήκη λέξης-κλειδιού
    [create-keyword] Δημιουργία λέξης-κλειδιού
    [remove-keyword] Αφαίρεση λέξης-κλειδιού
    [rename-keyword] Μετονομασία λέξης-κλειδιού
    [move-keyword] Μετακίνηση λέξης-κλειδιού
    [merge-keywords] Συγχώνευση λέξεων-κλειδιών
    [delete-keyword] Διαγραφή λέξης-κλειδιού
    [custom-field] Προσαρμοσμένο πεδίο
    [metadata-template] Πρότυπο μεταδεδομένων
    [remove-from-library] Αφαίρεση από τη συλλογή
    [resolve-similar] Απόφαση για παρόμοιες φωτογραφίες
    [rating] Αξιολόγηση
    [label] Ετικέτα
    [flag] Σημαία
    [title] Τίτλος
    [caption] Λεζάντα
    [creator] Δημιουργός
    [copyright] Πνευματικά δικαιώματα
    [location] Τοποθεσία
    [creator-and-copyright] Δημιουργός και πνευματικά δικαιώματα
    [capture-time] Ώρα λήψης
    [capture-time-offset] Μετατόπιση ώρας λήψης
    [import] Εισαγωγή
   *[reset-capture-time] Επαναφορά ώρας λήψης
}
library-nothing-to-undo = { $travel ->
    [undo] Δεν υπάρχει κάτι να αναιρέσετε
   *[redo] Δεν υπάρχει κάτι να επαναλάβετε
}
library-status-nothing-to-travel = { $travel ->
    [undo] Δεν υπάρχει κάτι για αναίρεση στη βιβλιοθήκη
   *[redo] Δεν υπάρχει κάτι για επανάληψη στη βιβλιοθήκη
}
library-status-travel = { $verb ->
    [undo] Αναιρέθηκε
   *[redo] Επαναλήφθηκε
}: { $step ->
    [add-to-folder] Προσθήκη σε φάκελο
    [remove-from-folder] Αφαίρεση από φάκελο
    [create-folder] Δημιουργία φακέλου
    [create-smart-folder] Δημιουργία έξυπνου φακέλου
    [create-project] Δημιουργία project
    [project-settings] Ρυθμίσεις project
    [change-smart-folder] Αλλαγή έξυπνου φακέλου
    [move-folder] Μετακίνηση φακέλου
    [rename-folder] Μετονομασία φακέλου
    [delete-folder] Διαγραφή φακέλου
    [add-keyword] Προσθήκη λέξης-κλειδιού
    [create-keyword] Δημιουργία λέξης-κλειδιού
    [remove-keyword] Αφαίρεση λέξης-κλειδιού
    [rename-keyword] Μετονομασία λέξης-κλειδιού
    [move-keyword] Μετακίνηση λέξης-κλειδιού
    [merge-keywords] Συγχώνευση λέξεων-κλειδιών
    [delete-keyword] Διαγραφή λέξης-κλειδιού
    [custom-field] Προσαρμοσμένο πεδίο
    [metadata-template] Πρότυπο μεταδεδομένων
    [remove-from-library] Αφαίρεση από τη βιβλιοθήκη
    [resolve-similar] Απόφαση για παρόμοιες φωτογραφίες
    [rating] Βαθμολογία
    [label] Ετικέτα
    [flag] Σημαία
    [title] Τίτλος
    [caption] Λεζάντα
    [creator] Δημιουργός
    [copyright] Πνευματικά δικαιώματα
    [location] Τοποθεσία
    [creator-and-copyright] Δημιουργός και πνευματικά δικαιώματα
    [capture-time] Χρόνος λήψης
    [capture-time-offset] Μετατόπιση χρόνου λήψης
    [import] Εισαγωγή
   *[reset-capture-time] Επαναφορά χρόνου λήψης
}{ $count-kind ->
    [nodes] { "" }
    [nothing] { ", " }τίποτα δεν απέμεινε για αλλαγή
   *[count] { ", " }{ $count ->
        [one] { $count } φωτογραφία
       *[other] { $count } φωτογραφίες
    }
}

# Library removal and trash. Paths and reasons are raw values. { $note-kind } is
# "zero", "told", or "told-and-deleted".
library-undo-import-question = Αναίρεση της εισαγωγής { $count ->
    [one] { $count } φωτογραφίας
   *[other] { $count } φωτογραφιών
}?
library-undo-import-text = Αφαιρούνται από τη βιβλιοθήκη, μαζί με ό,τι άλλαξες από την εισαγωγή. Τα αρχεία τους παραμένουν στον δίσκο, και οι φωτογραφίες που είχε πριν η βιβλιοθήκη παραμένουν ως έχουν. Η επανάληψη τα επαναφέρει όλα, μέχρι να αλλάξεις κάτι άλλο στη βιβλιοθήκη ή να κλείσεις το Lumenark.{ $note-kind ->
    [zero] { "" }
    [told] { " " }Ενημερώνονται και άλλοι με κοινόχρηστο project, και τα αρχεία τους επίσης παραμένουν.
   *[told-and-deleted] { " " }Ενημερώνονται και άλλοι με το κοινόχρηστο project, και τα αρχεία που έλαβαν πηγαίνουν στον κάδο τους.
}
library-undo-import-confirm = Αναίρεση εισαγωγής
library-undo-import-decline = Κράτα τις φωτογραφίες
library-remove-question = Αφαίρεση { $count ->
    [one] { $count } φωτογραφίας
   *[other] { $count } φωτογραφιών
} από τη βιβλιοθήκη;
library-remove-text = Οι επεξεργασίες, οι βαθμολογίες και οι λέξεις-κλειδιά τους διαγράφονται. Μπορείς να το αναιρέσεις μέχρι να κλείσεις το Lumenark. Τα αρχεία παραμένουν στον δίσκο. Για να κρύψεις φωτογραφίες μόνο εδώ, αφαίρεσέ τες από τον φάκελο.{ $note-kind ->
    [zero] { "" }
    [told] { " " }Ενημερώνονται και άλλοι με κοινόχρηστο project, και τα αρχεία τους επίσης παραμένουν.
   *[told-and-deleted] { " " }Ενημερώνονται και άλλοι με το κοινόχρηστο project, και τα αρχεία που έλαβαν πηγαίνουν στον κάδο τους.
}
library-remove-confirm = Αφαίρεση από τη βιβλιοθήκη
library-status-removed-from-library = Αφαιρέθηκαν { $count ->
    [one] { $count } φωτογραφία
   *[other] { $count } φωτογραφίες
} από τη βιβλιοθήκη
library-error-save-edits = Απέτυχε η αποθήκευση των επεξεργασιών: { $technical-details }
library-trash-question = Μετακίνηση { $count ->
    [one] { $count } φωτογραφίας
   *[other] { $count } φωτογραφιών
} στον κάδο;
library-trash-text = Οι πρωτότυπες φωτογραφίες, τα υπάρχοντα XMP sidecar (και οι δύο συμβάσεις ονομασίας), και τα συνοδευτικά RAW+JPEG με τα sidecar τους θα μετακινηθούν στον κάδο/κάδο ανακύκλωσης του λειτουργικού συστήματος, όχι σε οριστική διαγραφή. Αφού μετακινηθούν επιτυχώς όλα τα αρχεία μιας φωτογραφίας, αφαιρούνται οι καταχωρίσεις του καταλόγου, οι επεξεργασίες, οι βαθμολογίες και οι λέξεις-κλειδιά της. Κοινόχρηστα πρωτότυπα με μη επιλεγμένα εικονικά αντίγραφα παραλείπονται. Αν είναι ενεργές εισαγωγές, παρακολουθούμενοι φάκελοι, εξαγωγές, εγγραφή sidecar ή φορτώσεις φωτογραφιών, το Lumenark σε ζητά να περιμένεις και να δοκιμάσεις ξανά. Το Lumenark δεν μπορεί να αναιρέσει αυτή την ενέργεια και καθαρίζει το ιστορικό αναίρεσης/επανάληψης της βιβλιοθήκης. Αν ένα αρχείο αποτύχει, προηγούμενα αρχεία μπορεί ήδη να είναι στον κάδο· η αναφορά τα απαριθμεί. Ανάκτησέ τα μέσω του λειτουργικού συστήματος και κάνε ξανά εισαγωγή{ $note-kind ->
    [zero] { "" }
    [told] { " " }Ενημερώνονται και άλλοι με κοινόχρηστο project, και τα αρχεία τους επίσης παραμένουν.
   *[told-and-deleted] { " " }Ενημερώνονται και άλλοι με το κοινόχρηστο project, και τα αρχεία που έλαβαν πηγαίνουν στον κάδο τους.
}
action-move-to-trash = Μετακίνηση στον κάδο
library-trash-warning = ⚠ Τα αρχεία φεύγουν από τους τρέχοντες φακέλους τους. Είναι ξεχωριστό από την αφαίρεση μόνο από τον κατάλογο
library-error-trash-save-edits = Τα αρχεία δεν μετακινήθηκαν επειδή απέτυχε η αποθήκευση των επεξεργασιών: { $technical-details }
library-error-files-not-moved-busy = Τα αρχεία δεν μετακινήθηκαν: Περίμενε να ολοκληρωθούν οι εισαγωγές, οι παρακολουθούμενοι φάκελοι, οι εξαγωγές, η εγγραφή sidecar και οι φορτώσεις φωτογραφιών και δοκίμασε ξανά
library-status-trash = { $removed-kind ->
    [zero] Καμία φωτογραφία δεν αφαιρέθηκε από τη βιβλιοθήκη
   *[nonzero] Μετακινήθηκαν { $removed ->
        [one] { $removed } φωτογραφία
       *[other] { $removed } φωτογραφίες
    } στον κάδο
}{ $failed-kind ->
    [zero] { " (" }{ $files } αρχεία{ ")" }
   *[nonzero] { "; " }απέτυχαν { $failed ->
        [one] { $failed } φωτογραφία
       *[other] { $failed } φωτογραφίες
    }
}{ $details-kind ->
    [zero] { "" }
   *[nonzero] { ": " }{ $problem-kind ->
        [refresh-failed] Τα αρχεία μετακινήθηκαν, αλλά απέτυχε η ανανέωση της βιβλιοθήκης: { $technical-details }
        [recheck-photo-failed] Δεν ήταν δυνατός ο επανέλεγχος της φωτογραφίας πριν από την επεξεργασία: { $technical-details }
        [changed-before-processing] Ο κατάλογος ή τα αρχεία άλλαξαν πριν από την επεξεργασία. Οι καταχωρίσεις του διατηρήθηκαν· δοκίμασε ξανά την ενέργεια του κάδου
        [catalog-changed-during-move] Ο κατάλογος άλλαξε ενώ μετακινούνταν τα αρχεία. Οι καταχωρίσεις του διατηρήθηκαν· δεν μετακινήθηκαν άλλα αρχεία
        [recheck-catalog-failed] Δεν ήταν δυνατός ο επανέλεγχος του καταλόγου ενώ μετακινούνταν τα αρχεία: { $technical-details }. Οι καταχωρίσεις του διατηρήθηκαν· δεν μετακινήθηκαν άλλα αρχεία
        [move-failed] Δεν ήταν δυνατή η μετακίνηση του { $problem-path } στον κάδο: { $technical-details }
        [catalog-changed-retry] Ο κατάλογος άλλαξε ενώ μετακινούνταν τα αρχεία. Οι καταχωρίσεις του διατηρήθηκαν· δοκίμασε ξανά την ενέργεια του κάδου
        [catalog-remove-failed] Τα αρχεία μετακινήθηκαν στον κάδο, αλλά απέτυχε η αφαίρεση των καταχωρίσεων του καταλόγου: { $technical-details }
        [same-file-as-companion] Το πρωτότυπο και το συνοδευτικό του είναι το ίδιο αρχείο
        [compare-companion-failed] Δεν ήταν δυνατή η σύγκριση του πρωτοτύπου και του συνοδευτικού του: { $technical-details }
        [inspect-sidecars-failed] Δεν ήταν δυνατός ο έλεγχος των sidecar για το { $problem-path }: { $technical-details }
        [sidecar-cataloged-as-photo] Το sidecar { $problem-path } είναι επίσης καταχωρημένο ως φωτογραφία { $problem-other }
        [check-sidecar-cataloged-failed] Δεν ήταν δυνατό να ελεγχθεί αν το sidecar { $problem-path } είναι καταχωρημένο: { $technical-details }
        [check-sidecar-ownership-failed] Δεν ήταν δυνατός ο έλεγχος της ιδιοκτησίας του sidecar για το { $problem-path }: { $technical-details }
        [sidecar-shared] Το sidecar { $problem-path } χρησιμοποιείται επίσης από το { $problem-other }· επίλεξε κάθε φωτογραφία που το μοιράζεται
        [file-shared] Το { $problem-path } χρησιμοποιείται επίσης από το { $problem-other } (ID καταλόγου { $problem-catalog-id }). Επίλεξε κάθε εικονικό αντίγραφο και αναφορά πριν το μετακινήσεις στον κάδο
        [not-regular-file] Το { $problem-path } δεν είναι κανονικό αρχείο
        [file-missing] Το { $problem-path } λείπει
        [file-inaccessible] Δεν είναι δυνατή η πρόσβαση στο { $problem-path }: { $technical-details }
        [check-shared-failed] Δεν ήταν δυνατό να ελεγχθεί αν το { $problem-path } είναι κοινόχρηστο: { $technical-details }
        [duplicate-path-in-plan] Το { $problem-path } έχει περισσότερες από μία διαδρομές στο πλάνο διαγραφής· κανένα αρχείο δεν μετακινήθηκε για τις επηρεαζόμενες μονάδες
        [same-file-check-failed] Δεν ήταν δυνατό να ελεγχθεί αν τα { $problem-path } και { $problem-other } είναι το ίδιο αρχείο: { $technical-details }· κανένα αρχείο δεν μετακινήθηκε για τις επηρεαζόμενες μονάδες
       *[raw] { $technical-details }
    }
}
library-trash-report-title = ⚠ Η ενέργεια του κάδου χρειάζεται προσοχή
library-trash-report-text = Οι φωτογραφίες που απέτυχαν παραμένουν στη βιβλιοθήκη. Τα αρχεία που έχουν ήδη μετακινηθεί είναι στον κάδο του λειτουργικού συστήματος και δεν μπορούν να ανατραπούν από το Lumenark
library-trash-failure = { $path }{ "\u000A" }Τεχνικές λεπτομέρειες: { $problem-kind ->
    [refresh-failed] Τα αρχεία μετακινήθηκαν, αλλά απέτυχε η ανανέωση της βιβλιοθήκης: { $technical-details }
    [recheck-photo-failed] Δεν ήταν δυνατός ο επανέλεγχος της φωτογραφίας πριν από την επεξεργασία: { $technical-details }
    [changed-before-processing] Ο κατάλογος ή τα αρχεία άλλαξαν πριν από την επεξεργασία. Οι καταχωρίσεις του διατηρήθηκαν· δοκίμασε ξανά την ενέργεια του κάδου
    [catalog-changed-during-move] Ο κατάλογος άλλαξε ενώ μετακινούνταν τα αρχεία. Οι καταχωρίσεις του διατηρήθηκαν· δεν μετακινήθηκαν άλλα αρχεία
    [recheck-catalog-failed] Δεν ήταν δυνατός ο επανέλεγχος του καταλόγου ενώ μετακινούνταν τα αρχεία: { $technical-details }. Οι καταχωρίσεις του διατηρήθηκαν· δεν μετακινήθηκαν άλλα αρχεία
    [move-failed] Δεν ήταν δυνατή η μετακίνηση του { $problem-path } στον κάδο: { $technical-details }
    [catalog-changed-retry] Ο κατάλογος άλλαξε ενώ μετακινούνταν τα αρχεία. Οι καταχωρίσεις του διατηρήθηκαν· δοκίμασε ξανά την ενέργεια του κάδου
    [catalog-remove-failed] Τα αρχεία μετακινήθηκαν στον κάδο, αλλά απέτυχε η αφαίρεση των καταχωρίσεων του καταλόγου: { $technical-details }
    [same-file-as-companion] Το πρωτότυπο και το συνοδευτικό του είναι το ίδιο αρχείο
    [compare-companion-failed] Δεν ήταν δυνατή η σύγκριση του πρωτοτύπου και του συνοδευτικού του: { $technical-details }
    [inspect-sidecars-failed] Δεν ήταν δυνατός ο έλεγχος των sidecar για το { $problem-path }: { $technical-details }
    [sidecar-cataloged-as-photo] Το sidecar { $problem-path } είναι επίσης καταχωρημένο ως φωτογραφία { $problem-other }
    [check-sidecar-cataloged-failed] Δεν ήταν δυνατό να ελεγχθεί αν το sidecar { $problem-path } είναι καταχωρημένο: { $technical-details }
    [check-sidecar-ownership-failed] Δεν ήταν δυνατός ο έλεγχος της ιδιοκτησίας του sidecar για το { $problem-path }: { $technical-details }
    [sidecar-shared] Το sidecar { $problem-path } χρησιμοποιείται επίσης από το { $problem-other }· επίλεξε κάθε φωτογραφία που το μοιράζεται
    [file-shared] Το { $problem-path } χρησιμοποιείται επίσης από το { $problem-other } (ID καταλόγου { $problem-catalog-id }). Επίλεξε κάθε εικονικό αντίγραφο και αναφορά πριν το μετακινήσεις στον κάδο
    [not-regular-file] Το { $problem-path } δεν είναι κανονικό αρχείο
    [file-missing] Το { $problem-path } λείπει
    [file-inaccessible] Δεν είναι δυνατή η πρόσβαση στο { $problem-path }: { $technical-details }
    [check-shared-failed] Δεν ήταν δυνατό να ελεγχθεί αν το { $problem-path } είναι κοινόχρηστο: { $technical-details }
    [duplicate-path-in-plan] Το { $problem-path } έχει περισσότερες από μία διαδρομές στο πλάνο διαγραφής· κανένα αρχείο δεν μετακινήθηκε για τις επηρεαζόμενες μονάδες
    [same-file-check-failed] Δεν ήταν δυνατό να ελεγχθεί αν τα { $problem-path } και { $problem-other } είναι το ίδιο αρχείο: { $technical-details }· κανένα αρχείο δεν μετακινήθηκε για τις επηρεαζόμενες μονάδες
   *[raw] { $technical-details }
}{ $moved-kind ->
    [zero] { "" }
   *[nonzero] { "\u000A" }Έχουν ήδη μετακινηθεί στον κάδο:{ $moved }
}
library-trash-see-report = Δες την αναφορά
# problem-kind is a stable TrashProblem key; problem-path, problem-other, and
# problem-catalog-id are raw payloads; technical-details is the raw OS or
# service diagnostic. The "Technical details: " prefix matches the previous
# TechnicalDetails wrapper used at the refresh-error display site.
trash-problem-text = Τεχνικές λεπτομέρειες: { $problem-kind ->
    [refresh-failed] Τα αρχεία μετακινήθηκαν, αλλά απέτυχε η ανανέωση της βιβλιοθήκης: { $technical-details }
    [recheck-photo-failed] Δεν ήταν δυνατός ο επανέλεγχος της φωτογραφίας πριν από την επεξεργασία: { $technical-details }
    [changed-before-processing] Ο κατάλογος ή τα αρχεία άλλαξαν πριν από την επεξεργασία. Οι καταχωρίσεις του διατηρήθηκαν· δοκίμασε ξανά την ενέργεια του κάδου
    [catalog-changed-during-move] Ο κατάλογος άλλαξε ενώ μετακινούνταν τα αρχεία. Οι καταχωρίσεις του διατηρήθηκαν· δεν μετακινήθηκαν άλλα αρχεία
    [recheck-catalog-failed] Δεν ήταν δυνατός ο επανέλεγχος του καταλόγου ενώ μετακινούνταν τα αρχεία: { $technical-details }. Οι καταχωρίσεις του διατηρήθηκαν· δεν μετακινήθηκαν άλλα αρχεία
    [move-failed] Δεν ήταν δυνατή η μετακίνηση του { $problem-path } στον κάδο: { $technical-details }
    [catalog-changed-retry] Ο κατάλογος άλλαξε ενώ μετακινούνταν τα αρχεία. Οι καταχωρίσεις του διατηρήθηκαν· δοκίμασε ξανά την ενέργεια του κάδου
    [catalog-remove-failed] Τα αρχεία μετακινήθηκαν στον κάδο, αλλά απέτυχε η αφαίρεση των καταχωρίσεων του καταλόγου: { $technical-details }
    [same-file-as-companion] Το πρωτότυπο και το συνοδευτικό του είναι το ίδιο αρχείο
    [compare-companion-failed] Δεν ήταν δυνατή η σύγκριση του πρωτοτύπου και του συνοδευτικού του: { $technical-details }
    [inspect-sidecars-failed] Δεν ήταν δυνατός ο έλεγχος των sidecar για το { $problem-path }: { $technical-details }
    [sidecar-cataloged-as-photo] Το sidecar { $problem-path } είναι επίσης καταχωρημένο ως φωτογραφία { $problem-other }
    [check-sidecar-cataloged-failed] Δεν ήταν δυνατό να ελεγχθεί αν το sidecar { $problem-path } είναι καταχωρημένο: { $technical-details }
    [check-sidecar-ownership-failed] Δεν ήταν δυνατός ο έλεγχος της ιδιοκτησίας του sidecar για το { $problem-path }: { $technical-details }
    [sidecar-shared] Το sidecar { $problem-path } χρησιμοποιείται επίσης από το { $problem-other }· επίλεξε κάθε φωτογραφία που το μοιράζεται
    [file-shared] Το { $problem-path } χρησιμοποιείται επίσης από το { $problem-other } (ID καταλόγου { $problem-catalog-id }). Επίλεξε κάθε εικονικό αντίγραφο και αναφορά πριν το μετακινήσεις στον κάδο
    [not-regular-file] Το { $problem-path } δεν είναι κανονικό αρχείο
    [file-missing] Το { $problem-path } λείπει
    [file-inaccessible] Δεν είναι δυνατή η πρόσβαση στο { $problem-path }: { $technical-details }
    [check-shared-failed] Δεν ήταν δυνατό να ελεγχθεί αν το { $problem-path } είναι κοινόχρηστο: { $technical-details }
    [duplicate-path-in-plan] Το { $problem-path } έχει περισσότερες από μία διαδρομές στο πλάνο διαγραφής· κανένα αρχείο δεν μετακινήθηκε για τις επηρεαζόμενες μονάδες
    [same-file-check-failed] Δεν ήταν δυνατό να ελεγχθεί αν τα { $problem-path } και { $problem-other } είναι το ίδιο αρχείο: { $technical-details }· κανένα αρχείο δεν μετακινήθηκε για τις επηρεαζόμενες μονάδες
   *[raw] { $technical-details }
}

# Library sidecar writing and re-import. Paths, property names, values, and
# reasons are raw. The *-kind arguments are "zero" or "nonzero".
library-save-sidecars = Αποθήκευση επεξεργασιών και μεταδεδομένων σε sidecar
library-save-sidecars-hint = Δημιουργεί ή ενημερώνει ένα αρχείο XMP δίπλα σε κάθε φωτογραφία. Άλλες εφαρμογές μπορούν να διαβάσουν βαθμολογίες, λέξεις-κλειδιά, τίτλους και άλλα από αυτό. Οι επεξεργασίες περιλαμβάνονται, αλλά μόνο το Lumenark τις καταλαβαίνει
library-reimport-sidecars = Νέα εισαγωγή μεταδεδομένων από sidecar…
library-error-find-sidecar-changes = Απέτυχε η εύρεση αλλαγών για sidecar: { $technical-details }
library-error-write-sidecars = Απέτυχε η εγγραφή sidecar: { $technical-details }
library-status-sidecars-not-written = { $count ->
    [one] { $count } sidecar δεν γράφτηκε, δες τις ρυθμίσεις
   *[other] { $count } sidecar δεν γράφτηκαν, δες τις ρυθμίσεις
}{ $details-kind ->
    [zero] { "" }
   *[nonzero] { ": " }{ $technical-details }
}
library-status-sidecars-unread = { $count ->
    [one] { $count } sidecar με άλλα μεταδεδομένα δεν αντικαταστάθηκε, δες τις ρυθμίσεις
   *[other] { $count } sidecar με άλλα μεταδεδομένα δεν αντικαταστάθηκαν, δες τις ρυθμίσεις
}
library-error-sidecars-save-edits = Τα sidecar δεν αποθηκεύτηκαν, επειδή απέτυχε η αποθήκευση των επεξεργασιών: { $technical-details }
library-status-saving-sidecars = Αποθήκευση sidecar…
library-error-save-sidecars = Απέτυχε η αποθήκευση sidecar: { $technical-details }
library-status-sidecars-saved = Sidecar: { $saved } αποθηκεύτηκαν{ $empty-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $empty } χωρίς τίποτα για αποθήκευση
}{ $copies-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $copies } δεν αποθηκεύτηκαν, επειδή τα εικονικά αντίγραφα δεν έχουν sidecar
}{ $unread-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $unread } με άλλα μεταδεδομένα που δεν αντικαταστάθηκαν
}{ $failed-kind ->
    [zero] { "" }
   *[nonzero] { ", " }απέτυχαν { $failed }
}{ $details-kind ->
    [zero] { "" }
   *[nonzero] { ": " }{ $technical-details }
}
library-overwrite-question = Αντικατάσταση των sidecar { $count ->
    [one] { $count } φωτογραφίας
   *[other] { $count } φωτογραφιών
}?
library-overwrite-text = Αυτά τα αρχεία περιέχουν βαθμολογίες, λέξεις-κλειδιά, τίτλους ή επεξεργασίες που δεν είναι στη βιβλιοθήκη. Αυτές οι τυπικές τιμές μπορεί να χαθούν αν αντικαταστήσεις τα αρχεία. Για να τις κρατήσεις, ακύρωσε και κάνε πρώτα νέα εισαγωγή των μεταδεδομένων. Οι επεξεργασίες άλλων εφαρμογών παραμένουν στα αρχεία. Άγνωστα ή νεότερα σχόλια εξακολουθούν να εμποδίζουν την αντικατάσταση· κάνε ρητά νέα εισαγωγή τους ώστε να συγχωνευτούν τα νήματα.
action-overwrite = Αντικατάσταση
library-error-overwrite-sidecars = Απέτυχε η αντικατάσταση των sidecar: { $technical-details }
library-overwrite-sidecars-question = Να αντικατασταθούν τα sidecar;
library-overwrite-sidecars-text = Βαθμολογίες, λέξεις-κλειδιά, τίτλοι και άλλες τυπικές τιμές που υπάρχουν μόνο σε αυτά τα αρχεία μπορεί να χαθούν. Οι επεξεργασίες άλλων εφαρμογών παραμένουν στα αρχεία. Άγνωστα ή νεότερα σχόλια εξακολουθούν να εμποδίζουν την αντικατάσταση και απαιτούν ρητή νέα εισαγωγή ώστε να συγχωνευτούν τα νήματα.
library-reimport-question = Νέα εισαγωγή μεταδεδομένων από sidecar;
library-reimport-text = Τα τυπικά μεταδεδομένα στη βιβλιοθήκη, όπως βαθμολογίες και λέξεις-κλειδιά, αντικαθίστανται με αυτά στα XMP sidecar. Αυτό δεν μπορεί να αναιρεθεί. Οι επεξεργασίες αντικαθίστανται μόνο αν τις έγραψε το Lumenark, και παραμένουν στο ιστορικό. Τα σχόλια συγχωνεύονται με σταθερό ID και αναθεώρηση αντί να αντικαθίστανται· μη αναγνώσιμα περιβλήματα σχολίων αναφέρονται και δεν εισάγονται μερικώς.
action-reimport = Νέα εισαγωγή
library-reimport-preview-question = Νέα εισαγωγή { $count ->
    [one] { $count } φωτογραφίας
   *[other] { $count } φωτογραφιών
}?
library-reimport-preview-text = Τα τυπικά και προσαρμοσμένα μεταδεδομένα αντικαθίστανται από αυτή τη νέα εισαγωγή. Τα σχόλια συγχωνεύονται με σταθερό ID και αναθεώρηση, οπότε καταχωρίσεις μοναδικές στη μία ή την άλλη πλευρά επιβιώνουν· ένα μη αναγνώσιμο περίβλημα αναφέρεται χωρίς μερική εισαγωγή των καταχωρίσεών του. Έλεγξε τις αντιστοιχίσεις develop ξένων εφαρμογών και όλα τα ζητήματα συμβατότητας. Οι επιβεβαιωμένες ξένες αντιστοιχίσεις αλλάζουν μόνο τα αντίστοιχα καθολικά στοιχεία ελέγχου· άσχετες επεξεργασίες develop και ξένο XMP διατηρούνται.
library-error-preview-reimport = Απέτυχε η προεπισκόπηση νέας εισαγωγής: { $technical-details }
library-error-reimport = Απέτυχε η νέα εισαγωγή μεταδεδομένων: { $technical-details }
library-status-reimport = Μεταδεδομένα: { $replaced } με νέα εισαγωγή{ $without-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $without } χωρίς sidecar
}{ $orphaned-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $orphaned } χωρίς επεξεργασίες, που ανήκουν σε αφαιρεμένο αντίγραφο
}{ $developed-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $developed } ξένες αντιστοιχίσεις develop
}{ $comments-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $comments } με σχόλια που δεν εισήχθησαν
}{ $failed-kind ->
    [zero] { "" }
   *[nonzero] { ", " }απέτυχαν { $failed }
}{ $details-kind ->
    [zero] { "" }
   *[nonzero] { ": " }{ $technical-details }
}
library-sidecar-native-graph = Το εγγενές γράφημα του Lumenark υπερισχύει των ξένων ρυθμίσεων.
library-sidecar-custom-metadata = Προσαρμοσμένα μεταδεδομένα
library-sidecar-custom-metadata-issue = { $field }: { $kind ->
    [invalid-envelope] Μη έγκυρο περίβλημα προσαρμοσμένων μεταδεδομένων
    [unsupported-version] Μη υποστηριζόμενη έκδοση προσαρμοσμένων μεταδεδομένων
    [invalid-definition] Μη έγκυρος ορισμός προσαρμοσμένου πεδίου
    [unsupported-definition] Μη υποστηριζόμενος ορισμός προσαρμοσμένου πεδίου
    [definition-conflict] Αντικρουόμενος ορισμός προσαρμοσμένου πεδίου
    [duplicate-field] Διπλότυπο προσαρμοσμένο πεδίο
   *[invalid-value] Μη έγκυρη τιμή προσαρμοσμένου πεδίου
}
library-sidecar-comments-not-imported = Σχόλια που δεν εισήχθησαν: { $reason }
library-sidecar-assumed-process = θεωρήθηκε Process 2012
library-sidecar-unknown-process = άγνωστο
library-sidecar-mapping-summary = { $source } — αντιστοίχιση v{ $mapping-version }, process { $process }. Οι αντιστοιχίσεις παραμέτρων δεν εγγυώνται ταυτότητα pixel.
library-sidecar-not-read = Τα sidecar δεν διαβάστηκαν
library-sidecar-settings-text = Εγγραφή XMP sidecar δίπλα στις φωτογραφίες
library-sidecar-settings-hint = Άλλες εφαρμογές μπορούν να διαβάσουν βαθμολογίες, λέξεις-κλειδιά, τίτλους και άλλα από αυτά. Οι επεξεργασίες περιλαμβάνονται, αλλά μόνο το Lumenark τις καταλαβαίνει. Αυτό δημιουργεί επίσης αρχεία για φωτογραφίες που είναι ήδη στη βιβλιοθήκη.
library-sidecar-naming = Ονόματα νέων αρχείων
library-sidecar-naming-with-extension = photo.cr3.xmp (darktable, digiKam)
library-sidecar-naming-without-extension = photo.xmp (Lightroom, Capture One)
library-sidecar-writing = Εγγραφή sidecar…
library-sidecar-missing-photos = { $count ->
    [one] { $count } φωτογραφία δεν βρέθηκε. Σύνδεσε τον δίσκο τους για να γραφτούν τα sidecar.
   *[other] { $count } φωτογραφίες δεν βρέθηκαν. Σύνδεσε τον δίσκο τους για να γραφτούν τα sidecar.
}
library-sidecar-not-written = Δεν γράφτηκε
library-sidecar-unread-title = Περιέχουν μεταδεδομένα που δεν είναι στη βιβλιοθήκη
library-sidecar-unread-hint = Για να τα κρατήσεις, επίλεξε τις φωτογραφίες στη βιβλιοθήκη και κάνε νέα εισαγωγή των μεταδεδομένων τους.
action-try-again = Δοκίμασε ξανά
library-sidecar-overwrite = Αντικατάσταση…

# Library gallery feedback. Author and gallery names are user content.
library-feedback-new = Νέα ανατροφοδότηση από gallery: { $count ->
    [one] { $count } φωτογραφία
   *[other] { $count } φωτογραφίες
}
library-error-feedback-ask = Απέτυχε η αίτηση της ανατροφοδότησης των gallery: { $technical-details }
library-error-feedback-store = Απέτυχε η αποθήκευση μιας αλλαγής: { $technical-details }
library-status-feedback-hidden = Οι επισκέπτες δεν το βλέπουν πια
library-status-feedback-shown = Οι επισκέπτες το βλέπουν ξανά
library-error-feedback-change-visible = Απέτυχε η αλλαγή του τι βλέπουν οι επισκέπτες: { $technical-details }
library-error-feedback-change-visible-not-found = Απέτυχε η αλλαγή του τι βλέπουν οι επισκέπτες: Το Hub δεν μπόρεσε να το κάνει: Το Hub δεν το γνωρίζει
library-status-feedback-one-new = Ένα νέο σχόλιο ή βαθμολογία στα gallery σου
library-status-feedback-new = { $count } νέα σχόλια ή βαθμολογίες στα gallery σου
library-error-feedback-store-gallery = Απέτυχε η αποθήκευση της ανατροφοδότησης ενός gallery: { $technical-details }
library-error-feedback-read = Απέτυχε η ανάγνωση της ανατροφοδότησης των gallery: { $technical-details }
library-error-feedback-store-seen = Απέτυχε η αποθήκευση του τι έχεις δει: { $technical-details }
library-status-feedback-busy = Το Lumenark ρωτά το Hub. Δοκίμασε ξανά σε λίγο
library-status-feedback-connect-hub = Συνδέσου πρώτα στο Hub, στις Ρυθμίσεις στη σελίδα Collaboration
library-feedback-from-galleries = Από gallery
library-feedback-average = ★ { $average } από { $count } επισκέπτες
action-use = Χρήση
library-feedback-use-hint = Δώσε στη φωτογραφία το ίδιο μόνος σου
library-feedback-used-hint = Η φωτογραφία έχει το ίδιο από εσένα
library-feedback-visitor = Επισκέπτης
library-feedback-author-hint = “{ $author }”, επισκέπτης του gallery “{ $gallery }”, { $time }
library-feedback-new-badge = Νέο
library-feedback-gallery = Gallery “{ $gallery }”
library-feedback-hidden = Κρυμμένο
action-show-again = Εμφάνιση ξανά
library-feedback-show-again-hint = Όλοι οι επισκέπτες του gallery το βλέπουν ξανά
action-hide = Απόκρυψη
library-feedback-hide-hint = Κανένας επισκέπτης του gallery δεν το βλέπει πια

# Library shared projects. Project, member, and author names are user content;
# { $problem } and { $reason } are raw service diagnostics. { $rights } is a
# stable app-side key; the *-kind arguments are stable app-side keys.
library-status-shared-no-access = Δεν έχεις πια πρόσβαση στο “{ $name }”. Παραμένει σε αυτόν τον υπολογιστή μέχρι να το διαγράψεις
library-status-received-changes = Ελήφθησαν αλλαγές { $count ->
    [one] { $count } φωτογραφίας
   *[other] { $count } φωτογραφιών
} στο “{ $name }”
library-status-removed-for-everyone = Κάποιος αφαίρεσε { $count ->
    [one] { $count } φωτογραφία
   *[other] { $count } φωτογραφίες
} για όλους. Τα αρχεία είναι στον κάδο
library-error-read-shared-projects = Απέτυχε η ανάγνωση των κοινόχρηστων project: { $technical-details }
library-error-shared-not-synced = Τα κοινόχρηστα project δεν είναι συγχρονισμένα: { $technical-details }
library-shared-removed-by = Ο { $by } αφαίρεσε αυτή τη φωτογραφία από το κοινόχρηστο project
library-shared-removed-note = Είναι ακόμα σε αυτόν τον υπολογιστή. Το τι κάνεις με αυτό δεν στέλνεται στους άλλους.
library-shared-removed-hint = Οι κοινόχρηστες επεξεργασίες, βαθμολογίες και περιγραφές του μηδενίστηκαν
library-shared-bring-back = Επαναφορά επεξεργασιών
library-shared-remove-here = Αφαίρεση και εδώ…
library-shared-newer-edits = Κάποιος επεξεργάστηκε αυτή τη φωτογραφία με νεότερη έκδοση του Lumenark. Ενημέρωσε το Lumenark για να τη δεις. Μέχρι τότε, οι επεξεργασίες σου παραμένουν σε αυτόν τον υπολογιστή.
library-error-bring-edits-back = Απέτυχε η επαναφορά των επεξεργασιών: { $technical-details }
library-status-edits-back = Οι επεξεργασίες επέστρεψαν. Μπορείς να τις αναιρέσεις στο ιστορικό
library-shared-limits-view = Μπορείς μόνο να δεις αυτή τη φωτογραφία ενός κοινόχρηστου project. Για να την επεξεργαστείς, δημιούργησε ένα εικονικό αντίγραφο, που οι άλλοι δεν βλέπουν, ή ζήτα από τον ιδιοκτήτη του project το δικαίωμα.
library-shared-limits-comment = Μπορείς να σχολιάσεις αυτή τη φωτογραφία ενός κοινόχρηστου project και να τη βαθμολογήσεις. Για να την επεξεργαστείς, δημιούργησε ένα εικονικό αντίγραφο, που οι άλλοι δεν βλέπουν, ή ζήτα από τον ιδιοκτήτη του project το δικαίωμα.
library-note-for-others-delete =  Οι άλλοι με το κοινόχρηστο project ενημερώνονται, και τα αρχεία που έλαβαν πηγαίνουν στον κάδο τους.
library-note-for-others-keep =  Οι άλλοι με κοινόχρηστο project ενημερώνονται, και τα αρχεία τους επίσης παραμένουν.
library-error-retry-sync = Απέτυχε η νέα προσπάθεια: { $technical-details }
library-sign-synced = Κοινόχρηστο, συγχρονισμένο
library-sign-busy = Κοινόχρηστο, σε συγχρονισμό
library-sign-off = Κοινόχρηστο, εκτός σύνδεσης
library-sign-attention = Κοινόχρηστο, χρειάζεται προσοχή
library-sign-ended = Δεν έχεις πια πρόσβαση σε αυτό το project. Παραμένει σε αυτόν τον υπολογιστή μέχρι να το διαγράψεις
library-sign-conflict-one = Εσύ και κάποιος άλλος αλλάξατε την ίδια τιμή. Κάνε κλικ για να αποφασίσεις
library-sign-conflicts = Εσύ και άλλοι αλλάξατε τις ίδιες { $count } τιμές. Κάνε κλικ για να αποφασίσεις
library-sign-refused = { $count ->
    [one] Το Hub δεν δέχτηκε μία αλλαγή
   *[other] Το Hub δεν δέχτηκε { $count } αλλαγές
}
library-sign-too-new = Κάποιος επεξεργάστηκε φωτογραφίες με νεότερη έκδοση του Lumenark. Ενημέρωσέ το για να τις δεις
library-sign-hub-off = Το Lumenark Hub είναι απενεργοποιημένο, ή αυτό το project είναι σε άλλο{ $waiting-kind ->
    [zero] { "" }
    [one] { ". Μία φωτογραφία ή ένας φάκελος περιμένει να σταλεί" }
   *[many] { ". " }{ $waiting } φωτογραφίες ή φάκελοι περιμένουν να σταλούν
}
library-sign-problem = { $problem }{ $waiting-kind ->
    [zero] { "" }
    [one] { ". Μία φωτογραφία ή ένας φάκελος περιμένει να σταλεί" }
   *[many] { ". " }{ $waiting } φωτογραφίες ή φάκελοι περιμένουν να σταλούν
}
library-sign-trash-problem = Κάποιος αφαίρεσε φωτογραφίες για όλους, αλλά { $problem-kind ->
    [refresh-failed] Τα αρχεία μετακινήθηκαν, αλλά απέτυχε η ανανέωση της βιβλιοθήκης: { $technical-details }
    [recheck-photo-failed] Δεν ήταν δυνατός ο επανέλεγχος της φωτογραφίας πριν από την επεξεργασία: { $technical-details }
    [changed-before-processing] Ο κατάλογος ή τα αρχεία άλλαξαν πριν από την επεξεργασία. Οι καταχωρίσεις του διατηρήθηκαν· δοκίμασε ξανά την ενέργεια του κάδου
    [catalog-changed-during-move] Ο κατάλογος άλλαξε ενώ μετακινούνταν τα αρχεία. Οι καταχωρίσεις του διατηρήθηκαν· δεν μετακινήθηκαν άλλα αρχεία
    [recheck-catalog-failed] Δεν ήταν δυνατός ο επανέλεγχος του καταλόγου ενώ μετακινούνταν τα αρχεία: { $technical-details }. Οι καταχωρίσεις του διατηρήθηκαν· δεν μετακινήθηκαν άλλα αρχεία
    [move-failed] Δεν ήταν δυνατή η μετακίνηση του { $problem-path } στον κάδο: { $technical-details }
    [catalog-changed-retry] Ο κατάλογος άλλαξε ενώ μετακινούνταν τα αρχεία. Οι καταχωρίσεις του διατηρήθηκαν· δοκίμασε ξανά την ενέργεια του κάδου
    [catalog-remove-failed] Τα αρχεία μετακινήθηκαν στον κάδο, αλλά απέτυχε η αφαίρεση των καταχωρίσεων του καταλόγου: { $technical-details }
    [same-file-as-companion] Το πρωτότυπο και το συνοδευτικό του είναι το ίδιο αρχείο
    [compare-companion-failed] Δεν ήταν δυνατή η σύγκριση του πρωτοτύπου και του συνοδευτικού του: { $technical-details }
    [inspect-sidecars-failed] Δεν ήταν δυνατός ο έλεγχος των sidecar για το { $problem-path }: { $technical-details }
    [sidecar-cataloged-as-photo] Το sidecar { $problem-path } είναι επίσης καταχωρημένο ως φωτογραφία { $problem-other }
    [check-sidecar-cataloged-failed] Δεν ήταν δυνατό να ελεγχθεί αν το sidecar { $problem-path } είναι καταχωρημένο: { $technical-details }
    [check-sidecar-ownership-failed] Δεν ήταν δυνατός ο έλεγχος της ιδιοκτησίας του sidecar για το { $problem-path }: { $technical-details }
    [sidecar-shared] Το sidecar { $problem-path } χρησιμοποιείται επίσης από το { $problem-other }· επίλεξε κάθε φωτογραφία που το μοιράζεται
    [file-shared] Το { $problem-path } χρησιμοποιείται επίσης από το { $problem-other } (ID καταλόγου { $problem-catalog-id }). Επίλεξε κάθε εικονικό αντίγραφο και αναφορά πριν το μετακινήσεις στον κάδο
    [not-regular-file] Το { $problem-path } δεν είναι κανονικό αρχείο
    [file-missing] Το { $problem-path } λείπει
    [file-inaccessible] Δεν είναι δυνατή η πρόσβαση στο { $problem-path }: { $technical-details }
    [check-shared-failed] Δεν ήταν δυνατό να ελεγχθεί αν το { $problem-path } είναι κοινόχρηστο: { $technical-details }
    [duplicate-path-in-plan] Το { $problem-path } έχει περισσότερες από μία διαδρομές στο πλάνο διαγραφής· κανένα αρχείο δεν μετακινήθηκε για τις επηρεαζόμενες μονάδες
    [same-file-check-failed] Δεν ήταν δυνατό να ελεγχθεί αν τα { $problem-path } και { $problem-other } είναι το ίδιο αρχείο: { $technical-details }· κανένα αρχείο δεν μετακινήθηκε για τις επηρεαζόμενες μονάδες
   *[raw] { $technical-details }
}
library-sign-waiting-files = Κοινόχρηστο. Αναμονή για τα αρχεία { $count ->
    [one] { $count } φωτογραφίας
   *[other] { $count } φωτογραφιών
} από άλλον υπολογιστή
library-sign-synced-time = Κοινόχρηστο. Όλα είναι συγχρονισμένα{ $time-kind ->
    [zero] { "" }
   *[nonzero] { ", τελευταία στις " }{ $time }
}
library-sign-syncing = Κοινόχρηστο. Συγχρονισμός{ $waiting-kind ->
    [zero] { "" }
    [one] { ". Μία φωτογραφία ή ένας φάκελος περιμένει να σταλεί" }
   *[many] { ". " }{ $waiting } φωτογραφίες ή φάκελοι περιμένουν να σταλούν
}

# Library awaited-photo previews.
library-awaited-video-short = Όχι σε αυτόν τον υπολογιστή
library-awaited-video-long = Αυτό το βίντεο είναι σε άλλον υπολογιστή. Σε αυτό το project κοινόχρηστες είναι μόνο οι προεπισκοπήσεις των φωτογραφιών
library-awaited-no-file-short = Το αρχείο δεν είναι εδώ ακόμα
library-awaited-no-file-long = Το αρχείο είναι σε άλλον υπολογιστή. Φτάνει όταν το Lumenark είναι ανοιχτό εκεί
library-awaited-outdated-short = Αναμονή για νέα προεπισκόπηση
library-awaited-outdated-long = Κάποιος επεξεργάστηκε αυτή τη φωτογραφία αφού δημιουργήθηκε η προεπισκόπηση. Μία νέα φτάνει όταν το Lumenark είναι ανοιχτό σε υπολογιστή με το πρωτότυπο
library-awaited-preview-short = Προεπισκόπηση
library-awaited-preview-original-long = Το πρωτότυπο είναι καθ' οδόν. Μπορείς να επεξεργαστείς τη φωτογραφία όταν έρθει
library-awaited-preview-only-long = Σε αυτό το project κοινόχρηστες είναι μόνο προεπισκοπήσεις. Μπορείς να βαθμολογήσεις και να περιγράψεις τη φωτογραφία, αλλά όχι να την επεξεργαστείς

# Library shared-projects window. { $rights } and { $field } are stable
# app-side keys.
library-rights-name = { $rights ->
    [owner] Δικό σου
    [edit] Μπορείς να επεξεργαστείς
    [comment-and-rate] Μπορείς να σχολιάσεις και να βαθμολογήσεις
   *[view] Μπορείς να δεις
}
library-connect-hub = Συνδέσου πρώτα στο Hub, στις Ρυθμίσεις στη σελίδα Collaboration
library-connect-hub-page = Συνδέσου πρώτα στο Hub, στις Ρυθμίσεις στη σελίδα Collaboration.
library-shared-projects-title = Κοινόχρηστα project
library-shared-on-this-computer = Σε αυτόν τον υπολογιστή
library-shared-none-can-share = Κανένα. Για να κοινοποιήσεις ένα project, επίλεξε “Κοινή χρήση…” στο μενού του.
library-shared-none-cannot-share = Κανένα. Για να συμμετάσχεις σε ένα project, εισάγε τον κωδικό μιας πρόσκλησης.
library-waiting-for-hub = Αναμονή για το Hub…
library-shared-too-large = { $count ->
    [one] { $count } φωτογραφία δεν μπορεί να σταλεί, επειδή το Hub δεν δέχεται αρχεία αυτού του μεγέθους
   *[other] { $count } φωτογραφίες δεν μπορούν να σταλούν, επειδή το Hub δεν δέχεται αρχεία αυτού του μεγέθους
}
library-shared-show-photos = Εμφάνιση φωτογραφιών
library-shared-decide = Απόφαση…
library-shared-delete-received = Διαγραφή ληφθέντων αρχείων…
library-shared-keep-normal = Διατήρηση ως κανονικό project…
library-shared-keep-only-here = Διατήρηση μόνο εδώ
library-shared-keep-only-here-hint = Μην στείλεις τις αλλαγές που το Hub δεν δέχτηκε. Οι άλλοι δεν τις βλέπουν
library-shared-only-in-hub = Μόνο στο Hub
library-shared-none-other = Κανένα. Project που κοινοποιείς ή στα οποία συμμετέχεις σε άλλον υπολογιστή εμφανίζονται εδώ.
library-shared-add-to-computer = Προσθήκη σε αυτόν τον υπολογιστή
library-shared-join-with-code = Συμμετοχή με κωδικό
library-shared-code-hint = Κωδικός πρόσκλησης
library-shared-join = Συμμετοχή
library-share-question = Κοινή χρήση του “{ $name }”;
library-share-question-text = { $count ->
    [one] { $count } φωτογραφία
   *[other] { $count } φωτογραφίες
} με τις επεξεργασίες, βαθμολογίες, λέξεις-κλειδιά, περιγραφές, τοποθεσίες και σχόλιά τους στέλνονται στο { $server }, και αργότερα και οι αλλαγές. Όποιος διαχειρίζεται αυτό το Hub μπορεί να τα δει.
library-share-send-originals = Αποστολή πρωτότυπων αρχείων
library-share-originals-hint = Οι άλλοι μπορούν να επεξεργαστούν τις φωτογραφίες και να δουν όλες τις επεξεργασίες αμέσως.
library-share-previews-hint = Οι άλλοι λαμβάνουν μόνο μικρότερες εικόνες, που μπορούν να βαθμολογήσουν και να περιγράψουν.
library-share-files-hint = Τα αρχεία στέλνονται όσο το Lumenark είναι ανοιχτό σε αυτόν τον υπολογιστή.
action-share = Κοινή χρήση
library-stop-sharing-question = Διακοπή κοινής χρήσης;
library-stop-sharing-text = Γίνεται κανονικό project σε αυτόν τον υπολογιστή, με όλες τις φωτογραφίες και επεξεργασίες. Αλλαγές που δεν έχουν σταλεί ακόμα μένουν μόνο εδώ.{ $without-kind ->
    [zero] { "" }
   *[nonzero] { "\u000A\u000A" }Τα πρωτότυπα { $without ->
        [one] { $without } φωτογραφίας
       *[other] { $without } φωτογραφιών
    } δεν είναι σε αυτόν τον υπολογιστή. Δεν θα φτάσουν πια, και δεν θα υπάρχει προεπισκόπησή τους μετά από αυτό.
}
library-stop-sharing-accept = Διακοπή κοινής χρήσης
library-stop-for-everybody = Για όλους
library-stop-for-everybody-hint = Οι άλλοι κρατούν ό,τι έχουν, αλλά δεν λαμβάνουν άλλες αλλαγές.
library-leave-question = Αποχώρηση από το project;
library-leave-text = Δεν λαμβάνεις άλλες αλλαγές, σε κανέναν από τους υπολογιστές σου. Ο ιδιοκτήτης μπορεί να σε προσκαλέσει ξανά. Οι αλλαγές σου που δεν έχουν σταλεί ακόμα μένουν μόνο εδώ.
action-leave = Αποχώρηση
library-leave-delete-received = Διαγραφή όσων έλαβα
library-leave-delete-hint = Τα αρχεία των άλλων πηγαίνουν στον κάδο, και οι φωτογραφίες τους και οι επεξεργασίες σου σε αυτές αφαιρούνται από τη βιβλιοθήκη. Δεν μπορείς να το αναιρέσεις αυτό στο Lumenark. Φωτογραφίες που πρόσθεσες εσύ παραμένουν.
library-leave-keep-hint = Γίνεται κανονικό project σε αυτόν τον υπολογιστή, με όλες τις φωτογραφίες και επεξεργασίες.
library-delete-received-question = Διαγραφή ληφθέντων αρχείων;
library-delete-received-text = Τα αρχεία { $count ->
    [one] { $count } φωτογραφίας
   *[other] { $count } φωτογραφιών
} από άλλους πηγαίνουν στον κάδο. Οι φωτογραφίες και οι επεξεργασίες σου σε αυτές αφαιρούνται από τη βιβλιοθήκη. Δεν μπορείς να το αναιρέσεις αυτό στο Lumenark. Φωτογραφίες που πρόσθεσες εσύ παραμένουν.
library-keep-normal-question = Να διατηρηθεί ως κανονικό project;
library-keep-normal-text = Όλες οι φωτογραφίες και επεξεργασίες παραμένουν. Δεν είναι πια συνδεδεμένο με το κοινόχρηστο project.
action-keep = Διατήρηση
library-status-project-shared = Το “{ $name }” είναι κοινόχρηστο
library-error-share-project = Απέτυχε η κοινή χρήση του project: { $technical-details }
library-status-project-not-shared = Το project δεν είναι πια κοινόχρηστο σε αυτόν τον υπολογιστή
library-error-stop-sharing = Απέτυχε η διακοπή κοινής χρήσης: { $technical-details }
library-status-project-already-here = Αυτό το project είναι ήδη σε αυτόν τον υπολογιστή
library-status-receiving-project = Λήψη του “{ $name }”
library-error-add-project = Απέτυχε η προσθήκη του project: { $technical-details }
library-error-leave-project = Απέτυχε η αποχώρηση από το project: { $technical-details }
library-status-moving-received-files = Μετακίνηση ληφθέντων αρχείων στον κάδο…
library-error-delete-received-files = Απέτυχε η διαγραφή των ληφθέντων αρχείων: { $technical-details }
library-error-received-not-deleted = { $count ->
    [one] { $count } φωτογραφία δεν μπόρεσε να διαγραφεί και παραμένει στη βιβλιοθήκη
   *[other] { $count } φωτογραφίες δεν μπόρεσαν να διαγραφούν και παραμένουν στη βιβλιοθήκη
}: { $problem-kind ->
    [refresh-failed] Τα αρχεία μετακινήθηκαν, αλλά απέτυχε η ανανέωση της βιβλιοθήκης: { $technical-details }
    [recheck-photo-failed] Δεν ήταν δυνατός ο επανέλεγχος της φωτογραφίας πριν από την επεξεργασία: { $technical-details }
    [changed-before-processing] Ο κατάλογος ή τα αρχεία άλλαξαν πριν από την επεξεργασία. Οι καταχωρίσεις του διατηρήθηκαν· δοκίμασε ξανά την ενέργεια του κάδου
    [catalog-changed-during-move] Ο κατάλογος άλλαξε ενώ μετακινούνταν τα αρχεία. Οι καταχωρίσεις του διατηρήθηκαν· δεν μετακινήθηκαν άλλα αρχεία
    [recheck-catalog-failed] Δεν ήταν δυνατός ο επανέλεγχος του καταλόγου ενώ μετακινούνταν τα αρχεία: { $technical-details }. Οι καταχωρίσεις του διατηρήθηκαν· δεν μετακινήθηκαν άλλα αρχεία
    [move-failed] Δεν ήταν δυνατή η μετακίνηση του { $problem-path } στον κάδο: { $technical-details }
    [catalog-changed-retry] Ο κατάλογος άλλαξε ενώ μετακινούνταν τα αρχεία. Οι καταχωρίσεις του διατηρήθηκαν· δοκίμασε ξανά την ενέργεια του κάδου
    [catalog-remove-failed] Τα αρχεία μετακινήθηκαν στον κάδο, αλλά απέτυχε η αφαίρεση των καταχωρίσεων του καταλόγου: { $technical-details }
    [same-file-as-companion] Το πρωτότυπο και το συνοδευτικό του είναι το ίδιο αρχείο
    [compare-companion-failed] Δεν ήταν δυνατή η σύγκριση του πρωτοτύπου και του συνοδευτικού του: { $technical-details }
    [inspect-sidecars-failed] Δεν ήταν δυνατός ο έλεγχος των sidecar για το { $problem-path }: { $technical-details }
    [sidecar-cataloged-as-photo] Το sidecar { $problem-path } είναι επίσης καταχωρημένο ως φωτογραφία { $problem-other }
    [check-sidecar-cataloged-failed] Δεν ήταν δυνατό να ελεγχθεί αν το sidecar { $problem-path } είναι καταχωρημένο: { $technical-details }
    [check-sidecar-ownership-failed] Δεν ήταν δυνατός ο έλεγχος της ιδιοκτησίας του sidecar για το { $problem-path }: { $technical-details }
    [sidecar-shared] Το sidecar { $problem-path } χρησιμοποιείται επίσης από το { $problem-other }· επίλεξε κάθε φωτογραφία που το μοιράζεται
    [file-shared] Το { $problem-path } χρησιμοποιείται επίσης από το { $problem-other } (ID καταλόγου { $problem-catalog-id }). Επίλεξε κάθε εικονικό αντίγραφο και αναφορά πριν το μετακινήσεις στον κάδο
    [not-regular-file] Το { $problem-path } δεν είναι κανονικό αρχείο
    [file-missing] Το { $problem-path } λείπει
    [file-inaccessible] Δεν είναι δυνατή η πρόσβαση στο { $problem-path }: { $technical-details }
    [check-shared-failed] Δεν ήταν δυνατό να ελεγχθεί αν το { $problem-path } είναι κοινόχρηστο: { $technical-details }
    [duplicate-path-in-plan] Το { $problem-path } έχει περισσότερες από μία διαδρομές στο πλάνο διαγραφής· κανένα αρχείο δεν μετακινήθηκε για τις επηρεαζόμενες μονάδες
    [same-file-check-failed] Δεν ήταν δυνατό να ελεγχθεί αν τα { $problem-path } και { $problem-other } είναι το ίδιο αρχείο: { $technical-details }· κανένα αρχείο δεν μετακινήθηκε για τις επηρεαζόμενες μονάδες
   *[raw] { $technical-details }
}
library-status-removed-others = Αφαιρέθηκαν { $count ->
    [one] { $count } φωτογραφία
   *[other] { $count } φωτογραφίες
} άλλων από αυτόν τον υπολογιστή
library-status-changes-stay-here = Αυτές οι αλλαγές μένουν μόνο σε αυτόν τον υπολογιστή
library-error-keep-changes = Απέτυχε η διατήρηση των αλλαγών: { $technical-details }
library-error-store-project-settings = Απέτυχε η αποθήκευση των ρυθμίσεων του project: { $technical-details }
library-member-rights = { $rights ->
    [view] Προβολή
    [comment-and-rate] Σχόλιο και βαθμολογία
    [edit] Επεξεργασία
   *[owner] Ιδιοκτήτης
}
library-member-rights-hint = { $rights ->
    [view] Βλέπουν τις φωτογραφίες με όλες τις επεξεργασίες, και λαμβάνουν τα αρχεία.
    [comment-and-rate] Μπορούν επίσης να γράφουν σχόλια, να δίνουν αστέρια και να ορίζουν έγχρωμες ετικέτες.
   *[edit] Μπορούν να αλλάξουν τα πάντα, και επίσης να προσθέτουν και να αφαιρούν φωτογραφίες.
}
library-members-owner-only = Μόνο ο ιδιοκτήτης του project μπορεί να προσκαλεί και να αφαιρεί άτομα.
library-members-delete-files = Διαγραφή αρχείων για όλους
library-members-delete-files-hint = Αν κάποιος αφαιρέσει μια φωτογραφία από το project, το αρχείο που έλαβαν οι άλλοι πηγαίνει στον κάδο τους. Αρχεία που πρόσθεσαν οι ίδιοι πάντα παραμένουν, όπως και φωτογραφίες με αλλαγές που δεν έχουν σταλεί ακόμα. Χωρίς αυτό, τα ληφθέντα αρχεία δεν διαγράφονται ποτέ.
library-members-header = Μέλη
action-refresh = Ανανέωση
library-members-nobody = Κανένας άλλος δεν έχει πρόσβαση.
library-members-since = από { $date }
library-members-remove = Αφαίρεση…
library-members-invite = Πρόσκληση κάποιου
library-members-no-permissions = Αυτή η έκδοση του Hub δεν έχει δικαιώματα, οπότε όλοι όσους προσκαλείς μπορούν να αλλάξουν τα πάντα. Ενημέρωσε το Hub για να επιλέξεις τι επιτρέπεται να κάνουν.
library-members-they-can = Μπορούν
library-members-create-code = Δημιουργία κωδικού
library-members-invitation-text = Για ένα άτομο, με το δικαίωμα “{ $rights }”. Ισχύει για { $minutes } ακόμα λεπτά.
library-members-invitation-hint = Χρειάζονται επίσης τη διεύθυνση του Hub. Τα εισάγουν και τα δύο στις Ρυθμίσεις, στη σελίδα Collaboration, ή μόνο τον κωδικό στα “Κοινόχρηστα project” αν χρησιμοποιούν ήδη αυτό το Hub.
library-members-title = Άτομα στο “{ $name }”
library-members-remove-question = Αφαίρεση του { $name } από το project;
library-members-remove-text = Δεν λαμβάνουν άλλες αλλαγές, σε κανέναν από τους υπολογιστές τους. Τα αρχεία και οι επεξεργασίες που έχουν ήδη λάβει παραμένουν σε αυτούς, και κανείς δεν μπορεί να τα πάρει πίσω.
library-conflict-field = { $field ->
    [edits] Επεξεργασίες
    [rating] Βαθμολογία
    [color] Έγχρωμη ετικέτα
    [flag] Σημαία
    [title] Τίτλος
    [caption] Λεζάντα
    [creator] Δημιουργός
    [copyright] Πνευματικά δικαιώματα
    [location] Τοποθεσία
    [capture-time] Χρόνος λήψης
    [custom] Προσαρμοσμένο πεδίο
    [name] Όνομα
   *[value] Τιμή
}
library-conflict-value-none = Καμία
library-conflict-value-rating = { $value } από 5 αστέρια
library-conflict-value-rejected = Απορρίφθηκε
library-conflict-value-picked = Επιλέχθηκε
library-conflict-value-removed = Αφαιρέθηκε
library-conflicts-title = Άλλαξαν από εσένα και άλλους
library-conflicts-text = Εσύ και κάποιος άλλος αλλάξατε αυτές τις τιμές ταυτόχρονα. Οι φωτογραφίες σου κρατούν τις τιμές σου μέχρι να αποφασίσεις, και οι άλλοι κρατούν τις δικές τους.
library-conflicts-keep-mine = Κράτα όλες τις δικές μου…
library-conflicts-use-theirs = Χρησιμοποίησε όλες τις δικές τους…
library-conflicts-field-of = { $field } του { $name }
library-conflicts-you = Εσύ
library-conflicts-keep-mine-button = Κράτα τις δικές μου
library-conflicts-use-theirs-button = Χρησιμοποίησε τις δικές τους
library-conflicts-use-all-question = Χρήση { $count } τιμών των άλλων;
library-conflicts-keep-all-question = Να κρατηθούν { $count } από τις τιμές σου;
library-conflicts-use-all-text = Οι δικές σου αντικαθίστανται. Οι επεξεργασίες σου παραμένουν στο ιστορικό των φωτογραφιών, αλλά οι βαθμολογίες, ετικέτες και περιγραφές σου δεν μπορούν να επανέλθουν.
library-conflicts-keep-all-text = Αντικαθιστούν εκείνες των άλλων σε όλους τους υπολογιστές. Οι επεξεργασίες παραμένουν στο ιστορικό των φωτογραφιών.
library-conflicts-use-for-all = Χρήση για όλα
library-error-read-conflicts = Απέτυχε η ανάγνωση του τι πρέπει να αποφασίσεις: { $technical-details }
library-error-store-decision = Απέτυχε η αποθήκευση της απόφασής σου: { $technical-details }

# Import progress, reports, views, and history merged from the parent branch.
import-summary = { $state ->
    [pending] Η εισαγωγή δεν ξεκίνησε
    [running] Εισαγωγή σε εξέλιξη
    [interrupted] Η εισαγωγή διακόπηκε
    [failed] Η εισαγωγή απέτυχε
    [cancelled] Η εισαγωγή σταμάτησε
   *[completed] Η εισαγωγή ολοκληρώθηκε
}: { $added } προστέθηκαν{ $combined-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $combined } JPEG συνδυάστηκαν με RAW
}{ $duplicates-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $duplicates } ήδη στη βιβλιοθήκη
}{ $found-again-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $found-again } βρέθηκαν ξανά
}{ $replaced-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $replaced } αντικαταστάθηκαν
}{ $with-sidecar-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $with-sidecar } με XMP sidecar
}{ $unsupported-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $unsupported } σε άλλες μορφές παραλήφθηκαν
}{ $failed-kind ->
    [zero] { "" }
   *[nonzero] { ", " }απέτυχαν { $failed }
}{ $not-removed-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $not-removed } δεν αφαιρέθηκαν από την πηγή
}{ $developed-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $developed } με ξένες αντιστοιχίσεις develop
}{ $left-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $left } έμειναν
}

import-report-title = Αναφορά εισαγωγής

import-report-not-imported = Δεν εισήχθησαν

import-report-not-removed = Εισηγμένες, αλλά ακόμα στη μηχανή ή την κάρτα

import-report-failed-sidecars = Εισηγμένες χωρίς το XMP sidecar τους

import-report-comment-issues = Εισηγμένες χωρίς σχόλια (τα τυπικά μεταδεδομένα διατηρήθηκαν)

import-report-foreign-edits-title = Βρέθηκαν επεξεργασίες άλλων εφαρμογών

import-report-foreign-edits-description = Τα υποστηριζόμενα καθολικά πεδία εισάγονται όταν είναι δυνατό. Το ξένο XMP παραμένει στα αρχεία.

import-report-foreign-edit-count = { $name }: { $count ->
    [one] { $count } φωτογραφία
   *[other] { $count } φωτογραφίες
}

import-report-develop-title = Συμβατότητα develop ξένων εφαρμογών

import-report-develop-summary = { $image } — { $source } (αντιστοίχιση v{ $mapping-version }, process { $process-kind ->
    [version] { $process }
    [assumed-2012] θεωρήθηκε Process 2012
   *[unknown] άγνωστο
})

import-report-develop-counts = { $mapped } αντιστοιχίστηκαν, { $changed } άλλαξαν· { $applied ->
    [applied] εφαρμόστηκαν
   *[not-applied] δεν εφαρμόστηκαν
}

status-importing-photos = Εισαγωγή φωτογραφιών…

status-import-stopping = Διακοπή…

import-action-stop = Διακοπή εισαγωγής
import-stop-question = Διακοπή αυτής της εισαγωγής;
import-stop-text = { $done } από { $total } αρχεία ολοκληρώθηκαν. Φωτογραφίες που έχουν ήδη εισαχθεί παραμένουν στη βιβλιοθήκη, και μπορείς να συνεχίσεις με τις άλλες αργότερα. Η εισαγωγή συνεχίζεται μέχρι να αποφασίσεις.
import-stop-decline = Συνέχισε την εισαγωγή

import-progress = { $done } από { $total }

import-job-problem = { $state ->
    [pending] Η εισαγωγή δεν ξεκίνησε
    [running] Εισαγωγή σε εξέλιξη
    [interrupted] Η εισαγωγή διακόπηκε
    [failed] Η εισαγωγή απέτυχε
    [cancelled] Η εισαγωγή σταμάτησε
   *[completed] Η εισαγωγή ολοκληρώθηκε
}: { $technical-details }

error-import-not-finished = Η εισαγωγή δεν ολοκληρώθηκε: { $technical-details }

error-import-history-read = Απέτυχε η ανάγνωση των τελευταίων εισαγωγών: { $technical-details }

error-import-history = Απέτυχε η ενημέρωση του ιστορικού εισαγωγών: { $technical-details }

import-interrupted = Μια εισαγωγή διακόπηκε

import-left-to-import = { $count ->
    [one] { $count } φωτογραφία απομένει για εισαγωγή
   *[other] { $count } φωτογραφίες απομένουν για εισαγωγή
}

import-action-show = Εμφάνιση

import-action-continue = Συνέχεια

import-action-continue-import = Συνέχεια εισαγωγής

import-continue-hint = Εισαγωγή των υπολοίπων με τις ίδιες επιλογές

import-interrupted-count = { $count ->
    [one] { $count } εισαγωγή διακόπηκε
   *[other] { $count } εισαγωγές διακόπηκαν
}

import-history-title = Ιστορικό εισαγωγών

import-history-preserved = Οι φωτογραφίες παραμένουν στη βιβλιοθήκη αν αφαιρέσεις μια εισαγωγή από αυτή τη λίστα.

import-history-empty = Καμία εισαγωγή ακόμα

import-history-running = Εισαγωγή τώρα. Η γραμμή κατάστασης δείχνει την πρόοδο

import-history-unreadable = Αυτές δεν μπορούν να διαβαστούν

import-action-retry-failed = Δοκίμασε ξανά τα αρχεία που απέτυχαν

import-retry-hint = Εισάγε ξανά τα αρχεία που απέτυχαν, για παράδειγμα αφού ελευθερώσεις χώρο στον δίσκο

import-action-show-report = Εμφάνιση αναφοράς

import-report-hint = Λίστα των αρχείων με προβλήματα

import-action-remove = Αφαίρεση

import-remove-hint = Ξέχασε αυτή την εισαγωγή. Οι φωτογραφίες παραμένουν στη βιβλιοθήκη

import-wait-finished = Περίμενε μέχρι να ολοκληρωθεί η τρέχουσα εισαγωγή

import-dropped-files = { $count ->
    [one] 1 αρχείο απορρίφθηκε
   *[other] { $count } αρχεία απορρίφθηκαν
}

import-drop-mixed = Ρίξε είτε αρχεία είτε έναν μόνο φάκελο για να τα εισαγάγεις

import-none = Κανένα

import-button = Εισαγωγή { $files-kind ->
    [photos] { $photos ->
    [one] { $photos } φωτογραφίας
   *[other] { $photos } φωτογραφιών
}
    [videos] { $videos ->
    [one] { $videos } βίντεο
   *[other] { $videos } βίντεο
}
   *[both] { $photos ->
    [one] { $photos } φωτογραφίας
   *[other] { $photos } φωτογραφιών
} και { $videos ->
    [one] { $videos } βίντεο
   *[other] { $videos } βίντεο
}
}{ $skipped-kind ->
    [zero] { "" }
   *[nonzero] { ", " }παράλειψη { $skipped }
}

import-folder-in-library = Φάκελος στη βιβλιοθήκη

import-create-folder-inside = Δημιουργία νέου φακέλου μέσα του

import-create-folder = Δημιουργία νέου φακέλου

import-folder-name-hint = Όνομα του φακέλου

import-missing-select-photos = Επίλεξε πρώτα τις φωτογραφίες για εισαγωγή

import-missing-destination = Διάλεξε πρώτα τον φάκελο για τις φωτογραφίες

import-missing-folder-name = Εισάγε πρώτα ένα όνομα για τον νέο φάκελο

import-from = Από

import-folder-with-photos = Φάκελος με φωτογραφίες

import-memory-card = Κάρτα μνήμης: { $name }

import-camera = Μηχανή: { $name }

import-looking-for-devices = Αναζήτηση για μηχανές και κάρτες μνήμης…

import-no-devices = Καμία μηχανή ή κάρτα μνήμης δεν είναι συνδεδεμένη.

import-search-again = Αναζήτηση ξανά

import-include-subfolders = Συμπερίληψη υποφακέλων

import-create-source-folders = Δημιουργία των φακέλων της πηγής

import-only-new-photos = Μόνο νέες φωτογραφίες

import-only-show-new-photos = Εμφάνιση μόνο νέων φωτογραφιών

import-all-formats = Όλες οι μορφές

import-select-all = Επιλογή όλων

import-select-none = Καμία επιλογή

import-photo-size-hint = Μέγεθος των φωτογραφιών

import-compare-library = Σύγκριση { $count ->
    [one] { $count } φωτογραφίας
   *[other] { $count } φωτογραφιών
} με τη βιβλιοθήκη…

import-compare-library-hint = Η βιβλιοθήκη μπορεί να έχει ήδη αυτές τις φωτογραφίες. Διάλεξε αν θα τις παραλείψεις, θα αντικαταστήσεις τη φωτογραφία στη βιβλιοθήκη, ή θα κρατήσεις και τις δύο

import-filter-shown = { $shown } από { $all } εμφανίζονται, { $selected } επιλεγμένα

import-comparing-library = Σύγκριση με τη βιβλιοθήκη: { $checked } από { $all }

import-looking-similar = Αναζήτηση για παρόμοιες φωτογραφίες: απομένουν { $count }

import-library-not-compared = { $count ->
    [one] { $count } φωτογραφία της βιβλιοθήκης δεν συγκρίθηκε ακόμα
   *[other] { $count } φωτογραφίες της βιβλιοθήκης δεν συγκρίθηκαν ακόμα
}

import-unsupported-count = Σε άλλες μορφές: { $count }

import-exports-left-out = Φάκελοι με εξαγωγές, δεν εμφανίζονται: { $count }

import-exports-left-out-hint = Οι εξαγωγές project δεν είναι φωτογραφίες για εισαγωγή. Διάλεξε τέτοιον φάκελο αυτόν καθαυτό για να τις εισαγάγεις.

import-unreadable-folders = Φάκελοι που δεν μπόρεσαν να διαβαστούν: { $count }

import-not-read = Δεν διαβάστηκε

import-looking-for-photos = Αναζήτηση για φωτογραφίες…

import-choose-source = Διάλεξε μια μηχανή ή έναν φάκελο με φωτογραφίες.

import-no-photos = Δεν υπάρχουν φωτογραφίες εδώ.

import-no-filter-match = Καμία φωτογραφία δεν ταιριάζει με το φίλτρο.

import-compare-with-library = Σύγκριση με τη βιβλιοθήκη

import-compare-with-similar-new = Σύγκριση με παρόμοιες νέες φωτογραφίες

import-compare-with-similar-new-ellipsis = Σύγκριση με παρόμοιες νέες φωτογραφίες…

import-compare-with-library-ellipsis = Σύγκριση με τη βιβλιοθήκη…

import-choose = Διάλεξε…

import-combine-raw-jpeg = Συνδυασμός RAW και JPEG

import-combine-raw-jpeg-hint = Ένα RAW και ένα JPEG ή HEIC με το ίδιο όνομα στον ίδιο φάκελο γίνονται μία φωτογραφία. Το Lumenark επεξεργάζεται το RAW αρχείο και κρατά το άλλο μαζί του

import-include-videos = Συμπερίληψη βίντεο

import-include-videos-hint = Τα βίντεο αποκτούν βαθμολογίες, λέξεις-κλειδιά και φακέλους όπως οι φωτογραφίες. Ανοίγουν στον προεπιλεγμένο player του συστήματος

import-look-for-similar = Αναζήτηση για παρόμοιες φωτογραφίες

import-look-for-similar-hint = Συγκρίνει πώς δείχνουν οι νέες φωτογραφίες με εκείνες της βιβλιοθήκης, για παράδειγμα για να βρει μικρότερα αντίγραφα. Διαβάζει κάθε φωτογραφία ολόκληρη, οπότε παίρνει περισσότερο χρόνο. Παρόμοιες φωτογραφίες εισάγονται εκτός αν αποφασίσεις αλλιώς

import-similar-library-hint = Παρόμοιες φωτογραφίες βρίσκονται μόνο αν η βιβλιοθήκη συγκρίθηκε πριν. Χρησιμοποίησε το “Εύρεση παρόμοιων φωτογραφιών…” στη Βιβλιοθήκη για αυτό

import-similar-disabled-camera = Όχι για μηχανές, επειδή οι προεπισκοπήσεις τους είναι πολύ μικρές

import-leave-files = Άφησέ τα εκεί που είναι

import-camera-copy-disabled-hint = Οι φωτογραφίες σε μηχανή ή κάρτα μνήμης πρέπει να αντιγραφούν, επειδή δεν θα είναι πάντα συνδεδεμένη

import-copy-to-folder = Αντιγραφή τους σε φάκελο

import-source-stays = Η πηγή παραμένει ως έχει

import-move-to-folder = Μετακίνησή τους σε φάκελο

import-move-hint = Κάθε φωτογραφία διαγράφεται από την πηγή μετά τον έλεγχο του αντιγράφου της

import-destination-folder = Φάκελος για τις φωτογραφίες

import-by-date = Χρήση υποφακέλων για έτος, μήνα και ημέρα

import-back-to-library-hint = Πίσω στη βιβλιοθήκη (Esc)

import-folder-missing = Αυτός ο φάκελος δεν υπάρχει: { $path }

import-project-folder = Στον φάκελο στον δίσκο του project

import-project-folder-hint = Προτείνεται επειδή οι φωτογραφίες είναι για αυτό το project. Αρχεία που είναι ήδη στον φάκελό του μένουν εκεί που είναι. Μια άλλη επιλογή μετρά μόνο αυτή τη φορά.

import-new-photos = Νέες φωτογραφίες

import-preset = Προεπιλογή

import-edits = Επεξεργασίες

import-keywords = Λέξεις-κλειδιά

import-keywords-example-hint = Πελάτης X, Μέρη/Ιταλία

import-keywords-separator-hint = Χωρισμένες με κόμματα. Ένα / βάζει μια λέξη-κλειδί μέσα σε άλλη

import-metadata = Μεταδεδομένα

import-template-deleted = Ένα πρότυπο που διαγράφηκε

import-custom-template-hint = Συμπληρώνει προσαρμοσμένα πεδία για τα οποία οι φωτογραφίες δεν έχουν τιμή

import-same-as-previous = Ίδιο με την προηγούμενη φωτογραφία

import-previous-edits-hint = Οι προσαρμογές της, χωρίς επίπεδα, επιδιορθώσεις και την περικοπή

import-no-develop-presets = Αποθήκευσε προεπιλογές στο Develop για να τις επιλέξεις εδώ

import-only-watched-folder = Μόνο για παρακολουθούμενο φάκελο

import-delete = Διαγραφή

import-delete-preset-hint = Η βιβλιοθήκη δεν αλλάζει

import-save-ellipsis = Αποθήκευση…

import-save-preset-hint = Αποθήκευσε τις παρακάτω επιλογές για να τις χρησιμοποιήσεις ξανά

import-preset-name-hint = Όνομα προεπιλογής

import-action-save = Αποθήκευση

import-action-replace = Αντικατάσταση

import-save-presets-error = Απέτυχε η αποθήκευση προεπιλογών: { $technical-details }

import-edits-as-imported = Όπως εισάγεται

import-edits-from-library = Εκείνες της φωτογραφίας στη βιβλιοθήκη

import-choice-name = { $choice ->
    [skip] Παράλειψη
    [replace] Αντικατάσταση
    [keep-both] Κράτημα και των δύο
   *[undecided] Αναποφάσιστο
}

import-choice-description = { $choice ->
    [skip] Κράτα μόνο τη φωτογραφία στη βιβλιοθήκη
    [replace] Χρησιμοποίησε το νέο αρχείο, με τις επεξεργασίες και τη βαθμολογία της βιβλιοθήκης
   *[keep-both] Εισαγωγή του νέου αρχείου ως άλλη φωτογραφία
}

import-badge = { $kind ->
    [replaces] Αντικαθιστά
    [keep-both] Κράτημα και των δύο
    [keep] Κράτημα
    [in-library] Στη βιβλιοθήκη
    [same-shot] Ίδια λήψη στη βιβλιοθήκη
    [similar-in-library] Παρόμοια στη βιβλιοθήκη
    [similar-new] Παρόμοια νέα φωτογραφία
    [sharpest] Πιο ευκρινής
    [stays] Παραμένει
   *[similar] Παρόμοια
}

import-review-title = { $side ->
    [new-file] Νέο αρχείο
    [in-library] Στη βιβλιοθήκη
    [stays] Παραμένει
   *[similar] Παρόμοια
}

import-facts-label = { $field ->
    [name] Όνομα
    [pixels] Pixel
    [file-size] Μέγεθος αρχείου
    [taken] Λήψη
    [folder] Φάκελος
   *[edits] Επεξεργασίες
}

import-edits-text = { $state ->
    [edited] Επεξεργασμένη
   *[not-edited] Όχι επεξεργασμένη
}{ $rating-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $rating }
}{ $variant-kind ->
    [zero] { "" }
   *[nonzero] { ", " }εικονικό αντίγραφο { $variant }
}

import-loading = Φόρτωση…

import-only-small-preview = Μόνο η μικρή προεπισκόπηση, μέχρι να εισαχθεί

import-all-photos = Όλες οι φωτογραφίες

import-back-to-all-photos-hint = Πίσω σε όλες τις φωτογραφίες (Esc)

import-previous-photo-hint = Προηγούμενη φωτογραφία (πλήκτρο αριστερού βέλους)

import-next-photo-hint = Επόμενη φωτογραφία (πλήκτρο δεξιού βέλους)

import-review-similar-look = Δείχνει παρόμοια. Μπορεί να είναι αντίγραφο, ή άλλη φωτογραφία του ίδιου θέματος

import-review-same-shot = Ίδιο όνομα και ώρα, αλλά άλλο αρχείο

import-review-camera-same = Ίδιο όνομα, μέγεθος και ώρα

import-review-identical = Τα αρχεία είναι πανομοιότυπα

import-copy-number = Αντίγραφο { $number }

import-choice-shortcut-hint = { $choice ->
    [skip] Πλήκτρο { $number }
    [replace] Το προηγούμενο αρχείο δεν διαγράφεται. Τα εικονικά αντίγραφα χρησιμοποιούν και το νέο αρχείο. Πλήκτρο { $number }
   *[keep-both] Η φωτογραφία στη βιβλιοθήκη δεν αλλάζει. Πλήκτρο { $number }
}

import-choice-disabled-hint = Η βιβλιοθήκη έχει αυτό το αρχείο ως το JPEG μιας RAW φωτογραφίας, ή μόνο το ένα από τα δύο είναι RAW αρχείο. Οι ίδιες επεξεργασίες δεν θα ταίριαζαν

import-use-choice-for-all = Χρήση του “{ $choice ->
    [skip] Παράλειψη
    [replace] Αντικατάσταση
   *[keep-both] Κράτημα και των δύο
}” για όλες τις { $count } { $kind ->
    [identical] πανομοιότυπες
   *[matching] ταιριαστές
} φωτογραφίες

import-duplicate-counts = { $skip-kind ->
    [zero] { "" }
   *[nonzero] Παράλειψη: { $skip }
}{ $replace-kind ->
    [zero] { "" }
   *[nonzero] { $skip-kind ->
    [zero] { "" }
   *[nonzero] { " · " }
}Αντικατάσταση: { $replace }
}{ $keep-both-kind ->
    [zero] { "" }
   *[nonzero] { $skip-kind ->
    [zero] { $replace-kind ->
    [zero] { "" }
   *[nonzero] { " · " }
}
   *[nonzero] { " · " }
}Κράτημα και των δύο: { $keep-both }
}

import-watch-folder-with-new-photos = Φάκελος με νέες φωτογραφίες

import-watch-combine-hint = Το RAW και το JPEG αρχείο μιας λήψης γίνονται μία φωτογραφία

import-watch-show-each-large = Εμφάνιση κάθε νέας φωτογραφίας σε μεγάλο μέγεθος

import-watch-description = Νέες φωτογραφίες σε αυτόν τον φάκελο εισάγονται αμέσως. Διάλεξε τον φάκελο όπου το λογισμικό της μηχανής σου αποθηκεύει τις φωτογραφίες του.

import-watch-folder-to-watch = Φάκελος για παρακολούθηση

import-watch-import-existing = Εισαγωγή των φωτογραφιών που υπάρχουν ήδη εκεί

import-watch-missing-folder = Διάλεξε πρώτα τον φάκελο για παρακολούθηση

import-watch-title = Παρακολούθηση φακέλου

import-watch-start = Έναρξη παρακολούθησης

import-watching = Παρακολούθηση του { $folder }

import-watching-without-exports = Παρακολούθηση του { $folder }, χωρίς τις εξαγωγές project

import-watch-session-ended = Η συνεδρία έληξε: { $count ->
    [one] { $count } φωτογραφία
   *[other] { $count } φωτογραφίες
} προστέθηκαν

import-watch-stopped = Σταμάτησε η παρακολούθηση του φακέλου: { $count ->
    [one] { $count } φωτογραφία
   *[other] { $count } φωτογραφίες
} προστέθηκαν

import-watch-internal-error = Σταμάτησε η παρακολούθηση του φακέλου: παρουσιάστηκε εσωτερικό σφάλμα

import-watch-new-photos = Νέες φωτογραφίες: { $count ->
    [one] { $count } φωτογραφία
   *[other] { $count } φωτογραφίες
}

import-watch-stop = Διακοπή παρακολούθησης

import-watch-show-new-photos = Εμφάνιση νέων φωτογραφιών

import-watch-show-new-photos-hint = Εμφάνιση κάθε νέας φωτογραφίας σε μεγάλο μέγεθος όσο είναι ανοιχτή η Βιβλιοθήκη

import-watch-not-imported = { $count } δεν εισήχθησαν

import-watch-retry-hint = Δοκιμάστηκε ξανά αυτόματα

import-watch-unavailable = Ο παρακολουθούμενος φάκελος δεν είναι διαθέσιμος

import-watch-session-count = { $name }: { $count } νέα

import-watch-folder-count = Παρακολούθηση του { $name }: { $count } νέα

# Tethered sessions. Session names, camera models, firmware versions, setting
# values of the camera, and raw diagnostics are values and remain verbatim.
# Select keys are stable app values, not English text. The storage keys match
# the stable capturetarget values of the camera contract.
import-tether-folder-hint = Φάκελος για όλες τις συνεδρίες
import-tether-subfolders = { $subfolders ->
    [none] Χωρίς υποφακέλους
    [by-hour] Ένας υποφάκελος για κάθε ώρα
   *[by-shot-number] Ένας υποφάκελος για κάθε 100 λήψεις
}
import-tether-missing-library = Εγκατάστησε πρώτα το libgphoto2
import-tether-missing-session-name = Εισάγε πρώτα ένα όνομα για τη συνεδρία
import-tether-missing-folder = Διάλεξε πρώτα πού θα αποθηκευτούν οι φωτογραφίες
import-tether-install-macos = Εγκατάστησέ το με Homebrew: brew install libgphoto2
import-tether-install-linux = Εγκατάστησε το πακέτο libgphoto2 (Fedora) ή libgphoto2-6 (Debian και Ubuntu)
import-tether-library-missing = Ο έλεγχος μηχανών χρειάζεται την ελεύθερη βιβλιοθήκη libgphoto2, η οποία δεν βρέθηκε.
import-tether-error-library-missing = Το libgphoto2 δεν είναι εγκατεστημένο: { $technical-details }
import-tether-error-in-use = Άλλο πρόγραμμα χρησιμοποιεί τη μηχανή. Κλείσε προγράμματα που δείχνουν τις φωτογραφίες της
import-tether-error-disconnected = Η σύνδεση με τη μηχανή χάθηκε
import-tether-error-busy = Η μηχανή είναι απασχολημένη
import-tether-error-not-supported = Η μηχανή δεν το υποστηρίζει αυτό
import-tether-check-again = Έλεγξε ξανά
import-tether-watch-works = Το “Παρακολούθηση φακέλου…” λειτουργεί χωρίς αυτό.
import-tether-description = Οι φωτογραφίες μιας συνεδρίας αποθηκεύονται σε δικό τους φάκελο και εισάγονται.
import-tether-session-label = Συνεδρία
import-tether-session-name-hint = Όνομα της συνεδρίας
import-tether-save-folder-in = Αποθήκευση του φακέλου της σε
import-tether-session-exists = Αυτή η συνεδρία υπάρχει ήδη και συνεχίζεται.
import-tether-session-title = Συνδεδεμένη συνεδρία
import-tether-start-session = Έναρξη συνεδρίας
import-tether-next-photos-title = Επόμενες φωτογραφίες
import-tether-next-photos-description = Τι αποκτούν οι επόμενες φωτογραφίες αυτής της συνεδρίας όταν εισάγονται.
import-tether-use-for-next = Χρήση για τις επόμενες φωτογραφίες
import-tether-setting-name = { $kind ->
    [shutter-speed] Ταχύτητα κλείστρου
    [aperture] Διάφραγμα
    [iso] ISO
    [exposure-compensation] Αντιστάθμιση έκθεσης
    [white-balance] Ισορροπία λευκού
    [focus-mode] Λειτουργία εστίασης
   *[storage] Αποθήκευση φωτογραφιών σε
}
import-tether-setting-short-name = { $kind ->
    [iso] ISO
    [exposure-compensation] ±
    [white-balance] WB
    [focus-mode] Εστίαση
   *[storage] Αποθήκευση σε
}
import-tether-setting-fixed-hint = { $name }, επιλεγμένο από τη μηχανή
import-tether-storage-choice = { $storage ->
    [internal-ram] Μόνο αυτός ο υπολογιστής
   *[memory-card] Και η κάρτα μνήμης
}
import-tether-capturing = Λήψη…
import-tether-capture = Λήψη
import-tether-take-photo = Τράβηξε μια φωτογραφία
import-tether-firmware = Firmware { $version }
import-tether-firmware-unknown = Άγνωστο firmware
import-tether-live-view = Ζωντανή προβολή
import-tether-connecting = Σύνδεση…
import-tether-disconnect = Αποσύνδεση
import-tether-session-ellipsis = Συνδεδεμένη συνεδρία…
import-tether-button-hint = Έλεγξε μια μηχανή που είναι συνδεδεμένη μέσω USB και εισάγε τις φωτογραφίες της αμέσως
import-tether-session-started = Ξεκίνησε το “{ $name }”
import-tether-camera-lost = { $model }: { $technical-details }
import-tether-saving = Αποθήκευση των τελευταίων φωτογραφιών…
import-tether-connect-hint = Σύνδεσε μια μηχανή με καλώδιο USB και άνοιξέ την.
import-tether-connect-camera = Σύνδεση του { $model }
import-tether-next-photos-hint = Διάλεξε τις επεξεργασίες και λέξεις-κλειδιά που θα αποκτήσουν οι επόμενες φωτογραφίες
import-tether-next-photos-ellipsis = Επόμενες φωτογραφίες…
import-tether-end-session = Λήξη συνεδρίας
import-tether-live-view-of = Ζωντανή προβολή του { $model }
import-tether-close-live-view = Κλείσιμο ζωντανής προβολής

# Stacks in the import view: new photos that look similar are shown as one photo
# until the user opens them. "Decided" groups have a choice for each photo.
import-stacks-toggle = Ομαδοποίηση παρόμοιων φωτογραφιών
import-stacks-toggle-hint = Εμφάνιση νέων φωτογραφιών που δείχνουν παρόμοιες ως μία. Όλες εισάγονται εκτός αν αποφασίσεις αλλιώς
import-groups-decided = { $groups ->
    [one] { $groups } ομάδα, { $decided } αποφασισμένες
   *[other] { $groups } ομάδες, { $decided } αποφασισμένες
}
import-groups-review = Έλεγχος ομάδων…
import-groups-review-hint = Σύγκριση παρόμοιων νέων φωτογραφιών δίπλα-δίπλα και επιλογή ποιες θα εισαχθούν
# Short labels on a small photo.
import-stack-identical = Πανομοιότυπα αρχεία
import-stack-burst = Ριπή · { $seconds } s
import-stack-same-time = Ίδια ώρα
import-stack-similar = Παρόμοια
# The same for the title of an open stack.
import-stack-title-identical = { $count ->
    [one] { $count } πανομοιότυπο αρχείο
   *[other] { $count } πανομοιότυπα αρχεία
}
import-stack-title-burst = { $count ->
    [one] Ριπή · { $count } φωτογραφία σε { $seconds } s
   *[other] Ριπή · { $count } φωτογραφίες σε { $seconds } s
}
import-stack-title-same-time = { $count ->
    [one] { $count } παρόμοια φωτογραφία με την ίδια ώρα
   *[other] { $count } παρόμοιες φωτογραφίες με την ίδια ώρα
}
import-stack-title-similar = { $count ->
    [one] { $count } παρόμοια φωτογραφία
   *[other] { $count } παρόμοιες φωτογραφίες
}
# How many photos of a stack are imported.
import-stack-imported = { $imported } από { $count }
import-stack-library = { $count } παρόμοιες στη βιβλιοθήκη
import-stack-open-hint = Κάνε κλικ για να εμφανιστούν όλες
import-stack-close-hint = Κάνε κλικ για να κρυφτούν ξανά
import-stack-compare = Σύγκριση…
import-stack-compare-hint = Σύγκριση αυτών των φωτογραφιών δίπλα-δίπλα (πλήκτρο διαστήματος)
import-stack-keep-all = Κράτα όλες
import-stack-keep-all-hint = Εισαγωγή όλων, επίσης πανομοιότυπων αρχείων, και να μην ξαναβρεθούν μαζί
import-stack-collapse = Σύμπτυξη
import-stack-collapse-hint = Εμφάνισέ τις ξανά ως μία στοίβα (Esc)

# Comparing the photos of a group with the best one so far. The best photo is on
# the left, and the photo to decide about is on the right.
import-group-best = Καλύτερη μέχρι τώρα
import-group-number = Ομάδα { $number } από { $total }
import-group-counts = { $kept } κρατήθηκαν · { $skipped } παραλήφθηκαν · { $undecided } αναποφάσιστες
import-group-previous-hint = Προηγούμενη ομάδα (πλήκτρο πάνω βέλους)
import-group-next-hint = Επόμενη ομάδα (πλήκτρο κάτω βέλους)
import-group-skip = Παράλειψη
import-group-skip-text = Να μην εισαχθεί η φωτογραφία στα δεξιά
import-group-skip-hint = Το αρχείο παραμένει εκεί που είναι
import-group-keep = Διατήρηση
import-group-keep-text = Εισαγωγή και των δύο, και να μην ξαναβρεθούν μαζί
import-group-keep-hint = Οι φωτογραφίες χωρίς απόφαση εισάγονται επίσης, αλλά η Βιβλιοθήκη τις ξαναβρίσκει
import-group-better = Καλύτερη
import-group-better-text = Σύγκριση των άλλων με τη φωτογραφία στα δεξιά
import-group-better-hint = Γίνεται η καλύτερη φωτογραφία μέχρι τώρα. Αποφασίζετε για την προηγούμενη αργότερα
import-group-undecided = Χωρίς απόφαση
import-group-skip-rest = Παράλειψη των υπολοίπων
import-group-skip-rest-hint = Εισαγωγή μόνο της καλύτερης φωτογραφίας αυτής της ομάδας, και όσων διατηρήσατε
import-group-keep-rest = Διατήρηση των υπολοίπων
import-group-keep-rest-hint = Διατήρηση όλων των φωτογραφιών αυτής της ομάδας για τις οποίες δεν αποφασίσατε
import-group-undo = Αναίρεση
import-group-undo-hint = Ανάκληση της τελευταίας απόφασης (Ctrl+Z, ή Cmd+Z σε Mac)
# A button with the key that does the same, like "Skip (X)".
import-group-with-key = { $action } ({ $key })
# The title of a photo that is clearly sharper than others of its group.
import-group-sharpest = { $title } · Πιο ευκρινής
import-sharpest-hint = Σαφώς πιο ευκρινής από τις άλλες φωτογραφίες αυτής της ομάδας. Ελέγξτε τα πρόσωπα μόνοι σας, γιατί μετράει και ένα ευκρινές φόντο
import-group-identical-hint = Μόνο ένα από αυτά τα αρχεία εισάγεται, εκτός αν διατηρήσετε περισσότερα
import-groups-all-decided = Αποφασίσατε για όλες τις ομάδες
# Develop shell: the tool tabs beside the photo. Widget and scroll identities
# use the stable DevelopTab key, never these labels.
develop-tab-looks = Στυλ
develop-tab-light = Φως
develop-tab-color = Χρώμα
develop-tab-detail = Λεπτομέρεια
develop-tab-mask = Μάσκα
develop-tab-lens = Φακός
develop-tab-crop = Περικοπή
develop-tab-history = Ιστορικό
develop-tab-looks-help = Προφίλ κάμερας, στυλ και προεπιλογές
develop-tab-light-help = Έκθεση, αντίθεση και καμπύλες
develop-tab-color-help = Ισορροπία λευκού, κορεσμός, ασπρόμαυρο, μεμονωμένα χρώματα και διαβάθμιση χρώματος
develop-tab-detail-help = Όξυνση, μείωση θορύβου, λείο δέρμα, βινιέτα και κόκκος
develop-tab-mask-help = Αδιαφάνεια, τρόπος ανάμειξης και περιοχή του επιλεγμένου επιπέδου
develop-tab-lens-help = Διόρθωση παραμόρφωσης, χρωματικών αποκλίσεων και σκοτεινών γωνιών
develop-tab-crop-help = Περικοπή, ευθυγράμμιση, διόρθωση προοπτικής, περιστροφή ή αναστροφή της φωτογραφίας
develop-tab-history-photo-help = Στιγμιότυπα, βήματα επεξεργασίας και πληροφορίες φωτογραφίας

# Develop photo info, in the History tab. The values are raw data: filenames, camera and lens
# metadata, coordinates, and dimensions stay verbatim.
develop-info-title = Πληροφορίες
develop-info-file = Αρχείο
develop-info-format = Μορφή
develop-info-size = Μέγεθος
develop-info-cropped = Περικομμένη
develop-info-hdr = HDR
# { $stops } is the raw number of stops, formatted by the app.
develop-info-hdr-value = Φωτεινά σημεία έως { $stops } στοπ πάνω από το λευκό
develop-info-taken = Λήψη
develop-info-camera = Κάμερα
develop-info-lens = Φακός
develop-info-focal-length = Εστιακή απόσταση
develop-info-aperture = Διάφραγμα
develop-info-iso = ISO
develop-info-shutter = Κλείστρο
develop-info-location = Τοποθεσία
develop-info-focus-area = Περιοχή εστίασης
develop-info-focus-distance = Απόσταση εστίασης

# Develop history panel chrome.
develop-history-snapshot-name-hint = Όνομα στιγμιότυπου
develop-history-new-snapshot = Νέο στιγμιότυπο
develop-history-rename-snapshot = Μετονομασία στιγμιότυπου
develop-history-snapshots-section = Στιγμιότυπα
develop-history-steps-section = Βήματα

# Develop history step descriptors. Services deliver presentation-neutral
# descriptors, and these complete messages format them. Snapshot names, author
# names, look names, and layer names are raw values and stay verbatim in their
# arguments. Summaries take each part as a complete message in a named
# argument, so translations can reorder them.
develop-history-unedited = Χωρίς επεξεργασία
develop-history-first-edits = Πρώτες επεξεργασίες
develop-history-back = Επιστροφή σε προηγούμενο βήμα
develop-history-one-part = { $part }
develop-history-two-parts = { $first }, { $second }
develop-history-count = { $count ->
    [one] { $count } αλλαγή
   *[other] { $count } αλλαγές
}
develop-history-author = { $author }: { $step }
develop-history-part-camera-profile = Προφίλ κάμερας
develop-history-part-ai-noise-removal = Αφαίρεση θορύβου με AI
develop-history-part-repair = Διόρθωση
develop-history-part-lens-correction = Διόρθωση φακού
develop-history-part-crop = Περικοπή
# { $kind } is a stable select key of the adjustment group, not display text.
# Shared with the adjustments panels through the same stable mapping.
develop-adjustment-name = { $kind ->
    [noise-reduction] Μείωση θορύβου
    [skin] Δέρμα
    [white-balance] Ισορροπία λευκού
    [light] Φως
    [curves] Καμπύλες
    [mixer] Μίκτης χρωμάτων
    [black-white] Ασπρόμαυρο
    [color] Χρώμα
    [grading] Διαβάθμιση χρώματος
    [sharpening] Όξυνση
    [vignette] Βινιέτα
   *[grain] Κόκκος
}
# { $slider } is a stable select key of the light slider, not display text.
develop-light-slider-name = { $slider ->
    [exposure] Έκθεση
    [brightness] Φωτεινότητα
    [contrast] Αντίθεση
    [highlights] Φωτεινά σημεία
    [shadows] Σκιές
    [whites] Λευκά
   *[blacks] Μαύρα
}
# { $name } is the raw look name.
develop-history-part-look = Στυλ «{ $name }»
develop-history-part-no-look = Χωρίς στυλ
# { $name } is the raw layer name.
develop-history-part-layer-added-one = Προσθήκη «{ $name }»
develop-history-part-layer-added-count = { $count ->
    [one] Προσθήκη { $count } επιπέδου
   *[other] Προσθήκη { $count } επιπέδων
}
develop-history-part-layer-removed-one = Διαγραφή «{ $name }»
develop-history-part-layer-removed-count = { $count ->
    [one] Διαγραφή { $count } επιπέδου
   *[other] Διαγραφή { $count } επιπέδων
}
develop-history-part-layers-changed = Επίπεδα
develop-history-part-layer-one = Επίπεδο «{ $name }»
develop-history-part-layer-order = Σειρά επιπέδων

# Develop editor shell: dock titles, the variant selector, and statuses.
# Variant numbers, missing add-on names, and diagnostics are raw values and
# stay verbatim in their arguments. Mixer colors use stable select keys.
develop-dock-layers = Επίπεδα
develop-variant-original = Πρωτότυπο
develop-variant-copy = Αντίγραφο { $number }
develop-variant-new-copy = Νέο εικονικό αντίγραφο
develop-variant-new-copy-hint = Επεξεργαστείτε την ίδια φωτογραφία με άλλο τρόπο. Το αρχείο δεν αντιγράφεται
develop-status-variant-created = Δημιουργήθηκε εικονικό αντίγραφο { $number }
develop-error-variant-create = Αποτυχία δημιουργίας εικονικού αντιγράφου: { $technical-details }
# { $kind } is a stable select key, not display text; { $number } is the raw
# variant number, supplied for both branches. The status keeps only these
# stable values, so it rerenders after a language change.
develop-status-variant-shown = { $kind ->
    [original] Εμφανίζεται: Πρωτότυπο
   *[copy] Εμφανίζεται: Αντίγραφο { $number }
}
develop-error-variant-open = Αποτυχία ανοίγματος του αντιγράφου: { $technical-details }
develop-error-histogram = Αποτυχία υπολογισμού του ιστογράμματος: { $technical-details }
develop-no-photo-open = Δεν είναι ανοιχτή καμία φωτογραφία
develop-background-title = Φόντο
develop-background-hint = Αλλάζει ολόκληρη τη φωτογραφία. Προσθέστε ένα επίπεδο για να αλλάξετε ένα μέρος της.
develop-dust-repair-count = { $count ->
    [one] { $count } διόρθωση
   *[other] { $count } διορθώσεις
}
develop-error-preview-update = Αποτυχία ενημέρωσης της προεπισκόπησης: { $technical-details }
develop-error-preview-before-update = Αποτυχία ενημέρωσης της προηγούμενης προεπισκόπησης: { $technical-details }
develop-error-mask-edit = Αποτυχία επεξεργασίας της μάσκας: { $technical-details }
develop-status-no-mixer-color = Δεν υπάρχει χρώμα για αλλαγή. Κάντε κλικ σε κάτι λιγότερο γκρι
develop-error-mixer-color-pick = Αποτυχία επιλογής χρώματος μίκτη: { $technical-details }
# { $color } is a stable select key of the mixer color, not display text, so
# the whole status is localized.
develop-status-mixer-color-chosen = { $color ->
    [red] Επιλέχθηκε κόκκινο στον μίκτη χρωμάτων
    [orange] Επιλέχθηκε πορτοκαλί στον μίκτη χρωμάτων
    [yellow] Επιλέχθηκε κίτρινο στον μίκτη χρωμάτων
    [green] Επιλέχθηκε πράσινο στον μίκτη χρωμάτων
    [aqua] Επιλέχθηκε κυανό στον μίκτη χρωμάτων
    [blue] Επιλέχθηκε μπλε στον μίκτη χρωμάτων
    [purple] Επιλέχθηκε μωβ στον μίκτη χρωμάτων
   *[magenta] Επιλέχθηκε ματζέντα στον μίκτη χρωμάτων
}
# { $names } are the raw missing add-on names, joined only at render.
develop-missing-add-ons-warning = Αυτή η φωτογραφία φαίνεται διαφορετική εκεί όπου επεξεργάστηκε. Όχι σε αυτόν τον υπολογιστή: { $names }

# Adjustments panel. Section titles reuse develop-adjustment-name and the seven
# light sliders reuse develop-light-slider-name. Kelvin values, pixel and degree
# units, and the numeric curve readout are raw values and stay verbatim.
develop-wb-pick-gray = Επιλογή γκρι
develop-wb-pick-gray-hint = Κάντε κλικ σε κάτι στη φωτογραφία που θα έπρεπε να είναι γκρι
develop-wb-kelvin = Kelvin
develop-wb-presets = Προεπιλογές:
# { $preset } is a stable select key of a white-balance preset, not display
# text. { $name } is the raw preset name, shown verbatim by the `other` branch
# so an unknown future preset is never mislabeled as a known one.
develop-wb-preset-name = { $preset ->
    [daylight] Φως ημέρας
    [cloudy] Συννεφιά
    [shade] Σκιά
    [tungsten] Πυρακτώσεως
    [fluorescent] Φθορισμού
    [flash] Φλας
   *[other] { $name }
}
develop-wb-temperature = Θερμοκρασία
develop-wb-tint = Απόχρωση
# { $channel } is a stable select key of a curve channel. RGB is a technical
# token and stays unchanged in every catalog.
develop-channel-name = { $channel ->
    [rgb] RGB
    [red] Κόκκινο
    [green] Πράσινο
   *[blue] Μπλε
}
# { $name } is a complete channel-name message.
develop-channel-edited = { $name } •
develop-curve-remove-point = Αφαίρεση σημείου
develop-curve-remove-point-hint = Κάντε κλικ στην καμπύλη για να προσθέσετε ή να επιλέξετε ένα σημείο
develop-mixer-not-used-bw = Δεν χρησιμοποιείται στο ασπρόμαυρο
develop-sharpening-amount = Ποσότητα
develop-sharpening-radius = Ακτίνα
develop-sharpening-threshold = Κατώφλι
develop-sharpening-hint = Ακτίνα: μέγεθος των λεπτομερειών. Κατώφλι: αφήνει έξω τον θόρυβο και τις ομαλές περιοχές.
develop-noise-luminance = Φωτεινότητα
develop-noise-keep-detail = Διατήρηση λεπτομέρειας
develop-noise-color = Χρώμα
develop-skin-smoothness = Ομαλότητα
develop-skin-even-color = Ομοιόμορφο χρώμα
develop-skin-keep-pores = Διατήρηση πόρων
develop-skin-size = Μέγεθος
develop-skin-hint = Για ένα επίπεδο που επιλέγει δέρμα. Ομοιόμορφο χρώμα: εξασθενεί τις κόκκινες περιοχές. Μέγεθος: της μεγαλύτερης ανομοιομορφίας στη φωτογραφία, περίπου το πλάτος ενός σπυριού.
develop-vignette-amount = Ποσότητα
develop-vignette-midpoint = Μέσο σημείο
develop-vignette-roundness = Στρογγυλότητα
develop-vignette-feather = Απαλότητα
develop-vignette-hint = Μέσο σημείο: απόσταση από το κέντρο. Στρογγυλότητα: αριστερά είναι ένα ορθογώνιο, δεξιά ένας κύκλος. Απαλότητα: πόσο απαλό είναι το άκρο.
develop-grain-amount = Ποσότητα
develop-grain-size = Μέγεθος
develop-grain-roughness = Τραχύτητα
develop-grain-hint = Κάντε ζουμ στο 100% για να το κρίνετε. Οι μικρές εικόνες δείχνουν λιγότερο από αυτό.
develop-color-vibrance = Ένταση
develop-color-saturation = Κορεσμός
develop-slider-reset-hint = Διπλό κλικ για επαναφορά

# Color tools: the color mixer, color grading, and black and white.
# { $color } is a stable select key of a mixer color, not display text.
develop-mixer-color-name = { $color ->
    [red] Κόκκινο
    [orange] Πορτοκαλί
    [yellow] Κίτρινο
    [green] Πράσινο
    [aqua] Κυανό
    [blue] Μπλε
    [purple] Μωβ
   *[magenta] Ματζέντα
}
develop-pick-from-photo = Επιλογή από τη φωτογραφία
develop-mixer-pick-hint = Κάντε κλικ σε ένα χρώμα στη φωτογραφία για να το επιλέξετε εδώ
develop-mixer-hue = Απόχρωση
# { $before } and { $after } are stable select keys of the neighboring mixer
# colors. English lowercases the color names here, unlike the standalone labels.
develop-mixer-hue-hint = Αριστερά: περισσότερο { $before ->
    [red] κόκκινο
    [orange] πορτοκαλί
    [yellow] κίτρινο
    [green] πράσινο
    [aqua] κυανό
    [blue] μπλε
    [purple] μωβ
   *[magenta] ματζέντα
}. Δεξιά: περισσότερο { $after ->
    [red] κόκκινο
    [orange] πορτοκαλί
    [yellow] κίτρινο
    [green] πράσινο
    [aqua] κυανό
    [blue] μπλε
    [purple] μωβ
   *[magenta] ματζέντα
}.
develop-mixer-saturation = Κορεσμός
develop-mixer-luminance = Φωτεινότητα
# { $tone } is a stable select key of a grading tone, not display text.
develop-tone-name = { $tone ->
    [shadows] Σκιές
    [midtones] Μεσαίοι τόνοι
   *[highlights] Φωτεινά σημεία
}
develop-grading-wheel-hint = Σύρετε στον τροχό για να προσθέσετε ένα χρώμα. Το διπλό κλικ το αφαιρεί
develop-grading-hue = Απόχρωση
develop-grading-saturation = Κορεσμός
develop-grading-luminance = Φωτεινότητα
develop-grading-blending = Ανάμειξη
develop-grading-balance = Ισορροπία
develop-grading-hint = Ανάμειξη: πόσο επικαλύπτονται οι τόνοι. Ισορροπία: αριστερά μετράνε περισσότεροι τόνοι ως σκιές, δεξιά ως φωτεινά σημεία.
develop-bw-remove-color = Αφαίρεση χρώματος
develop-bw-remove-color-hint = Η διαβάθμιση χρώματος λειτουργεί ακόμα, για παράδειγμα για σέπια
develop-bw-filter = Φίλτρο
# { $filter } is a stable select key of a black-and-white filter, not display
# text. { $name } is the raw filter name, shown verbatim by the `other` branch
# so an unknown value is never mislabeled as a known filter.
develop-bw-filter-name = { $filter ->
    [none] Κανένα
    [yellow] Κίτρινο
    [orange] Πορτοκαλί
    [red] Κόκκινο
    [green] Πράσινο
    [blue] Μπλε
   *[other] { $name }
}
develop-bw-filter-custom = Προσαρμοσμένο
develop-bw-filter-hint = Σαν ένα έγχρωμο φίλτρο μπροστά από τον φακό

# Hue-range wheel for masks. The degree unit and the color readout are raw.
develop-hue-pick-hint = Κάντε κλικ σε ένα χρώμα στη φωτογραφία για να μετακινήσετε εκεί το εύρος
develop-hue-wheel-hint = Σύρετε το εύρος σε άλλα χρώματα, τις πλευρές του για να το κάνετε πιο πλατύ, και τις καμπύλες του για να επιλέξετε πόσο κορεσμένα είναι τα χρώματα.{ "\u000A" }Το γκρι είναι στη μέση. Κάντε κλικ έξω για να μετακινήσετε εκεί το εύρος
develop-hue-hue = Απόχρωση
develop-hue-width = Πλάτος
develop-hue-least-saturated = Λιγότερο κορεσμένο
develop-hue-most-saturated = Περισσότερο κορεσμένο
develop-hue-smoothness = Ομαλότητα
develop-error-hue-pick = Αποτυχία επιλογής χρώματος: { $technical-details }
develop-status-hue-gray = Αυτό είναι γκρι. Κάντε κλικ σε κάτι με χρώμα

# Grey picker for the white balance. The RGB percent readout is a raw technical
# value and stays verbatim.
develop-error-grey-pick = Αποτυχία επιλογής ισορροπίας λευκού: { $technical-details }
develop-status-grey-too-dark = Πολύ σκοτεινά για να φανεί ένα χρώμα εκεί. Κάντε κλικ σε ένα πιο φωτεινό γκρι
develop-status-grey-too-bright = Πολύ φωτεινά εκεί, οπότε χάνεται το χρώμα του. Κάντε κλικ σε ένα πιο σκούρο γκρι
develop-status-grey-out-of-range = Αυτό το χρώμα είναι πολύ έντονο για να γίνει γκρι. Η ισορροπία λευκού είναι στο όριό της
develop-status-grey-set = Ορίστηκε η ισορροπία λευκού
develop-grey-hint-too-dark = Πολύ σκοτεινό
develop-grey-hint-too-bright = Πολύ φωτεινό
develop-grey-hint-gray = Ήδη γκρι
develop-grey-hint-colorful = Πολύ πολύχρωμο
develop-grey-hint-click = Κάντε κλικ για να γίνει γκρι

# Histogram. The style choices reuse histogram-brightness and the raw RGB token.
develop-histogram-hint = Κάντε κλικ για εναλλαγή μεταξύ χρωμάτων και φωτεινότητας
# { $stops } is the raw number of stops above white.
develop-histogram-hint-hdr = Κάντε κλικ για εναλλαγή μεταξύ χρωμάτων και φωτεινότητας{ "\u000A" }Δεξιά από τη φωτεινή γραμμή: φωτεινά σημεία πιο φωτεινά από το λευκό, έως { $stops ->
    [one] { $stops } στοπ
   *[other] { $stops } στοπ
}
# { $kind } is a stable select key (shadows/highlights); { $percent } is the raw
# formatted percentage or dash.
develop-histogram-clipping = { $kind ->
    [shadows] Σκιές
   *[highlights] Φωτεινά σημεία
} { $percent }
develop-histogram-clipping-shadows-hint = Σκιές: μέρος της φωτογραφίας με χαμένη λεπτομέρεια σε τουλάχιστον ένα κανάλι χρώματος
develop-histogram-clipping-highlights-hint = Φωτεινά σημεία: μέρος της φωτογραφίας με χαμένη λεπτομέρεια σε τουλάχιστον ένα κανάλι χρώματος
develop-histogram-clipping-highlights-hdr-hint = Φωτεινά σημεία: μέρος της φωτογραφίας που είναι πιο φωτεινό από ό,τι μπορεί να δείξει αυτή η οθόνη

# AI noise removal. The raw fallback problem text goes only through
# technical-details in the localized wrapper.
develop-denoise-toggle = Αφαίρεση θορύβου με AI
develop-denoise-toggle-hint = Για φωτογραφίες που τραβήχτηκαν με λίγο φως. Ένα νευρωνικό δίκτυο σε αυτόν τον υπολογιστή αφαιρεί τον θόρυβο και διατηρεί τις λεπτομέρειες. Η φωτογραφία δεν στέλνεται πουθενά
develop-denoise-amount = Ποσότητα
# { $percent } is the raw formatted progress percentage.
develop-denoise-progress = Αφαίρεση θορύβου… { $percent }%
develop-error-denoise = Αποτυχία αφαίρεσης του θορύβου: { $technical-details }
develop-status-denoise-fallback = Αφαιρέθηκε ο θόρυβος χωρίς την κάρτα γραφικών, που είναι πιο αργή ({ $technical-details })

# Dodge and burn choices. The stored layer names are raw persisted values and
# are never localized; only the choice labels are.
develop-dodge-burn-title = Φώτιση και σκίαση
# { $change } is a stable select key (dodge/burn), not display text.
develop-dodge-burn-change = { $change ->
    [dodge] Φώτιση
   *[burn] Σκίαση
}
develop-dodge-burn-dodge-hint = Κάνει μέρη της φωτογραφίας πιο φωτεινά
develop-dodge-burn-burn-hint = Κάνει μέρη της φωτογραφίας πιο σκούρα
develop-dodge-burn-change-label = Αλλαγή
# { $tones } is a stable select key of the reacting brightness range.
develop-dodge-burn-tones = { $tones ->
    [all] Όλοι οι τόνοι
    [shadows] Σκιές
    [midtones] Μεσαίοι τόνοι
   *[highlights] Φωτεινά σημεία
}
develop-dodge-burn-tones-hint = Ποια μέρη αντιδρούν, ανάλογα με τη φωτεινότητά τους στην ανεπεξέργαστη φωτογραφία
develop-dodge-burn-hint = Περάστε ξανά πάνω από ένα σημείο για να το κάνετε πιο έντονο. Το Alt αφαιρεί μέρος του.

# Color chart camera profiles. The editable default profile name and the made
# profile's name are raw persisted values and stay verbatim. Unknown chart
# diagnostics appear only as technical details.
develop-chart-new-profile = Νέο προφίλ από χρωματικό πίνακα…
develop-chart-new-profile-hint = Δημιουργήστε ένα προφίλ για την κάμερά σας από μια φωτογραφία ενός χρωματικού πίνακα με 24 δείγματα, όπως το Calibrite ColorChecker Passport Photo 2
develop-chart-not-found = Δεν βρέθηκε χρωματικός πίνακας. Μετακινήστε τις γωνίες στα δείγματά του
develop-error-chart-search = Αποτυχία αναζήτησης χρωματικού πίνακα: { $technical-details }
develop-chart-title = Προφίλ από χρωματικό πίνακα
develop-chart-searching = Αναζήτηση του πίνακα…
# { $before } and { $after } are the raw formatted average color differences.
develop-chart-difference = Μέση χρωματική διαφορά σε αυτή τη φωτογραφία: { $before } χωρίς και { $after } με το προφίλ
develop-chart-difference-hint = Μετρήθηκε στα 24 δείγματα με διορθωμένη την ισορροπία λευκού (CIEDE2000). Το περίπου 1 δύσκολα φαίνεται
# { $best } is the raw formatted achievable difference.
develop-chart-cast-warning = ⚠ Η ισορροπία λευκού της κάμερας δεν ταιριάζει σε αυτό το φως. Αν την ορίσετε στην κάμερα και τραβήξετε ξανά τις φωτογραφίες, η διαφορά μπορεί να είναι { $best }
# { $kind } is a stable select key of the chart problem, not display text. The
# four domain branches keep the exact warning messages; `other` is for
# unstructured errors and shows the raw diagnostic as technical details.
develop-chart-problem = { $kind ->
    [not-found] ⚠ Ο πίνακας δεν βρίσκεται σε αυτό το σημείο. Μετακινήστε τις γωνίες σε εκείνες των 24 χρωματικών δειγμάτων
    [too-bright] ⚠ Το λευκό δείγμα είναι πολύ φωτεινό για να μετρηθεί. Τραβήξτε τη φωτογραφία με λιγότερη έκθεση
    [too-dark] ⚠ Ο πίνακας είναι πολύ σκοτεινός. Τραβήξτε τη φωτογραφία με περισσότερη έκθεση
    [unusable] ⚠ Κανένα προφίλ δεν ταιριάζει σε αυτά τα χρώματα. Τραβήξτε τη φωτογραφία σε ομοιόμορφο φως χωρίς ανακλάσεις
   *[other] ⚠ { $technical-details }
}
develop-chart-move-corners = Μετακινήστε τις γωνίες σε εκείνες των 24 χρωματικών δειγμάτων
develop-chart-name = Όνομα
develop-chart-set-wb = Ορίστε την ισορροπία λευκού
develop-chart-set-wb-hint = Κάνει τα γκρι δείγματα γκρι σε αυτή τη φωτογραφία
develop-chart-set-exposure = Ορίστε την έκθεση
develop-chart-set-exposure-hint = Δίνει στα γκρι δείγματα το φως που ανακλούν, 18% για το μεσαίο γκρι
develop-chart-make-profile = Δημιουργία προφίλ
develop-chart-find-again = Εύρεση ξανά
# { $name } is the raw made-profile name.
develop-chart-profile-made = Δημιουργήθηκε το προφίλ «{ $name }». Μπορείτε να το αντιγράψετε στις άλλες φωτογραφίες με αυτό το φως
# { $kind } is a stable select key of the chart problem, not display text. The
# four domain branches keep "Failed to make the profile: <problem>" exactly;
# `other` shows the raw diagnostic as technical details. This is the status-bar
# operation error, distinct from the canvas warning develop-chart-problem.
develop-error-chart-profile = { $kind ->
    [not-found] Αποτυχία δημιουργίας του προφίλ: Ο πίνακας δεν βρίσκεται σε αυτό το σημείο. Μετακινήστε τις γωνίες σε εκείνες των 24 χρωματικών δειγμάτων
    [too-bright] Αποτυχία δημιουργίας του προφίλ: Το λευκό δείγμα είναι πολύ φωτεινό για να μετρηθεί. Τραβήξτε τη φωτογραφία με λιγότερη έκθεση
    [too-dark] Αποτυχία δημιουργίας του προφίλ: Ο πίνακας είναι πολύ σκοτεινός. Τραβήξτε τη φωτογραφία με περισσότερη έκθεση
    [unusable] Αποτυχία δημιουργίας του προφίλ: Κανένα προφίλ δεν ταιριάζει σε αυτά τα χρώματα. Τραβήξτε τη φωτογραφία σε ομοιόμορφο φως χωρίς ανακλάσεις
   *[other] Αποτυχία δημιουργίας του προφίλ: { $technical-details }
}
# Raw fallback when a non-chart ServiceError has no shared structured mapping.
develop-error-chart-profile-fallback = Αποτυχία δημιουργίας του προφίλ: { $technical-details }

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
    [standard] Τυπικό
    [neutral] Ουδέτερο
    [flat] Επίπεδο
    [linear] Γραμμικό
    [embedded] Από τη φωτογραφία
   *[file] { $name }
}
develop-profile-hint = { $profile ->
    [standard] Τα χρώματα και η αντίθεση που ταιριάζουν στην κάμερα
    [neutral] Λιγότερη αντίθεση, με περισσότερες λεπτομέρειες σε σκοτεινές και φωτεινές περιοχές
    [flat] Λίγη αντίθεση, ως αρχή για τις δικές σας επεξεργασίες
    [linear] Το φως όπως μετρήθηκε, που φαίνεται σκοτεινό
    [embedded] Το προφίλ που αποθήκευσε η κάμερα ή μια άλλη εφαρμογή
   *[file] Ένα εισαγμένο προφίλ
}
# { $camera-kind } is "known" with the raw camera name in { $camera }, or "any".
develop-profile-imported-hint = { $camera-kind ->
    [known] Ένα εισαγμένο προφίλ για { $camera }
   *[any] Ένα εισαγμένο προφίλ για οποιαδήποτε κάμερα
}

# Copy, paste, reset, and profile choice in the Develop toolbar and the Library
# edits menu. RAW is a technical token.
develop-copy-edits = Αντιγραφή επεξεργασιών
develop-copy-edits-hint = Αντιγραφή των ρυθμίσεων, του στυλ και του προφίλ κάμερας αυτής της φωτογραφίας. Όχι τα επίπεδά της, την περικοπή, τη διόρθωση φακού και τις διορθώσεις
develop-paste-edits = Επικόλληση επεξεργασιών
develop-paste-edits-hint = Χρήση των αντιγραμμένων ρυθμίσεων για αυτή τη φωτογραφία
develop-paste-edits-disabled-hint = Αντιγράψτε πρώτα τις επεξεργασίες μιας άλλης φωτογραφίας
develop-paste-edits-hint-selection = Χρήση των αντιγραμμένων επεξεργασιών για όλες τις επιλεγμένες φωτογραφίες
develop-paste-edits-disabled-hint-selection = Αντιγράψτε πρώτα τις επεξεργασίες μιας φωτογραφίας
develop-paste-repairs = Επικόλληση διορθώσεων
develop-use-preset-menu = Χρήση προεπιλογής
develop-reset-edits = Επαναφορά επεξεργασιών…
develop-camera-profile-menu = Προφίλ κάμερας
develop-camera-profile-disabled-hint = Μόνο οι φωτογραφίες RAW έχουν προφίλ κάμερας
# { $count } is the numeric number of copied settings.
develop-status-copied-settings = Αντιγραφή { $count ->
    [one] { $count } ρύθμισης
   *[other] { $count } ρυθμίσεων
}
develop-status-nothing-to-copy = Αυτή η φωτογραφία δεν έχει ρυθμίσεις για αντιγραφή
develop-error-copy-edits = Αποτυχία αντιγραφής των ρυθμίσεων: { $technical-details }
develop-status-nothing-to-paste = Τίποτα για επικόλληση. Αντιγράψτε πρώτα τις επεξεργασίες μιας φωτογραφίας
develop-error-change-edits = Αποτυχία αλλαγής των επεξεργασιών: { $technical-details }
# { $count } is the numeric number of photos being checked.
develop-status-checking-profile = Έλεγχος του προφίλ κάμερας για { $count ->
    [one] { $count } φωτογραφία
   *[other] { $count } φωτογραφίες
}…
develop-error-check-profile = Αποτυχία ελέγχου του προφίλ κάμερας: { $technical-details }

# The result of a change of edits, mapped from the owned PendingOperation
# descriptor in edit_presets.rs. { $changed }, { $unfit }, and { $failed } are
# numeric arguments with their own plurals; { $unfit-kind } and { $failed-kind }
# are stable select keys ("zero"/"nonzero") that include or omit the complete
# clauses. { $settings } is the numeric number of pasted settings; { $name } is
# the raw camera-profile or preset name.
develop-status-pasted = Επικόλληση { $settings ->
    [one] { $settings } ρύθμισης
   *[other] { $settings } ρυθμίσεων
} σε { $changed ->
    [one] { $changed } φωτογραφία
   *[other] { $changed } φωτογραφίες
}{ $unfit-kind ->
    [zero] { "" }
   *[nonzero] { ". " }{ $unfit ->
        [one] { $unfit } φωτογραφία δεν μπορεί να χρησιμοποιήσει το προφίλ κάμερας
       *[other] { $unfit } φωτογραφίες δεν μπορούν να χρησιμοποιήσουν το προφίλ κάμερας
    }
}{ $failed-kind ->
    [zero] { "" }
   *[nonzero] { ". " }{ $failed ->
        [one] { $failed } φωτογραφία απέτυχε
       *[other] { $failed } φωτογραφίες απέτυχαν
    }
}
develop-status-profile-used = Χρήση του προφίλ κάμερας «{ $name }» για { $changed ->
    [one] { $changed } φωτογραφία
   *[other] { $changed } φωτογραφίες
}{ $unfit-kind ->
    [zero] { "" }
   *[nonzero] { ". " }{ $unfit ->
        [one] { $unfit } φωτογραφία δεν μπορεί να χρησιμοποιήσει το προφίλ κάμερας
       *[other] { $unfit } φωτογραφίες δεν μπορούν να χρησιμοποιήσουν το προφίλ κάμερας
    }
}{ $failed-kind ->
    [zero] { "" }
   *[nonzero] { ". " }{ $failed ->
        [one] { $failed } φωτογραφία απέτυχε
       *[other] { $failed } φωτογραφίες απέτυχαν
    }
}
develop-status-preset-used = Χρήση του «{ $name }» για { $changed ->
    [one] { $changed } φωτογραφία
   *[other] { $changed } φωτογραφίες
}{ $unfit-kind ->
    [zero] { "" }
   *[nonzero] { ". " }{ $unfit ->
        [one] { $unfit } φωτογραφία δεν μπορεί να χρησιμοποιήσει το προφίλ κάμερας
       *[other] { $unfit } φωτογραφίες δεν μπορούν να χρησιμοποιήσουν το προφίλ κάμερας
    }
}{ $failed-kind ->
    [zero] { "" }
   *[nonzero] { ". " }{ $failed ->
        [one] { $failed } φωτογραφία απέτυχε
       *[other] { $failed } φωτογραφίες απέτυχαν
    }
}
develop-status-reset = Επαναφορά { $changed ->
    [one] { $changed } φωτογραφίας
   *[other] { $changed } φωτογραφιών
}{ $unfit-kind ->
    [zero] { "" }
   *[nonzero] { ". " }{ $unfit ->
        [one] { $unfit } φωτογραφία δεν μπορεί να χρησιμοποιήσει το προφίλ κάμερας
       *[other] { $unfit } φωτογραφίες δεν μπορούν να χρησιμοποιήσουν το προφίλ κάμερας
    }
}{ $failed-kind ->
    [zero] { "" }
   *[nonzero] { ". " }{ $failed ->
        [one] { $failed } φωτογραφία απέτυχε
       *[other] { $failed } φωτογραφίες απέτυχαν
    }
}
# When nothing changed, the operation does not appear. { $unfit-kind } chooses
# between the two bases; the failed clause follows either.
develop-status-nothing-changed = { $unfit-kind ->
    [zero] Τίποτα δεν άλλαξε. Οι φωτογραφίες δείχνουν ήδη έτσι
   *[nonzero] Τίποτα δεν άλλαξε. { $unfit ->
        [one] { $unfit } φωτογραφία δεν μπορεί να χρησιμοποιήσει το προφίλ κάμερας
       *[other] { $unfit } φωτογραφίες δεν μπορούν να χρησιμοποιήσουν το προφίλ κάμερας
    }
}{ $failed-kind ->
    [zero] { "" }
   *[nonzero] { ". " }{ $failed ->
        [one] { $failed } φωτογραφία απέτυχε
       *[other] { $failed } φωτογραφίες απέτυχαν
    }
}

# The reset confirmation, with complete title, text, and accept messages.
# { $count } is the numeric number of photos to reset.
develop-reset-question = Επαναφορά των επεξεργασιών { $count ->
    [one] { $count } φωτογραφίας
   *[other] { $count } φωτογραφιών
}?
develop-reset-text = Οι ρυθμίσεις, τα επίπεδα, η περικοπή και οι διορθώσεις αφαιρούνται. Το ιστορικό κάθε φωτογραφίας στην Επεξεργασία διατηρεί τις προηγούμενες επεξεργασίες.
develop-reset-accept = Επαναφορά επεξεργασιών

# The presets panel and its save and manage dialogs. DialogCancel is shared;
# the action labels are scoped to the Develop dialogs.
develop-presets-title = Προεπιλογές
develop-save-as-preset = Αποθήκευση ως προεπιλογή…
develop-save-as-preset-hint = Αποθήκευση των ρυθμίσεων και του στυλ για άλλες φωτογραφίες
develop-save-as-preset-disabled-hint = Αυτή η φωτογραφία δεν έχει ρυθμίσεις για αποθήκευση
develop-rename-or-delete = Μετονομασία ή διαγραφή…
develop-no-presets = Δεν υπάρχουν αποθηκευμένες προεπιλογές
develop-save-preset-title = Αποθήκευση ως προεπιλογή
develop-preset-name-hint = Όνομα
develop-preset-replace-warning = Αυτό αντικαθιστά την προεπιλογή με το ίδιο όνομα
develop-action-save = Αποθήκευση
develop-action-replace = Αντικατάσταση
develop-action-rename = Μετονομασία
develop-action-delete = Διαγραφή
develop-action-close = Κλείσιμο
develop-action-import = Εισαγωγή…
develop-action-export = Εξαγωγή…
develop-action-export-all = Εξαγωγή όλων…
# { $name } is the raw preset name.
develop-status-preset-saved = Αποθηκεύτηκε η προεπιλογή «{ $name }»
# { $name } is the raw new preset name.
develop-status-preset-renamed = Η προεπιλογή μετονομάστηκε σε «{ $name }»
develop-status-preset-name-taken = Υπάρχει ήδη μια προεπιλογή με αυτό το όνομα
develop-error-preset-rename = Αποτυχία μετονομασίας της προεπιλογής: { $technical-details }
# { $name } is the raw deleted preset name.
develop-status-preset-deleted = Διαγράφηκε η προεπιλογή «{ $name }»
develop-error-import-presets-save = Αποτυχία αποθήκευσης των προεπιλογών εισαγωγής: { $technical-details }
develop-error-presets-save = Αποτυχία αποθήκευσης των προεπιλογών: { $technical-details }
# A standalone count label beside a preset name in the manage list, formatted
# immediately for that widget, never embedded in a status sentence.
develop-setting-count = { $count ->
    [one] { $count } ρύθμιση
   *[other] { $count } ρυθμίσεις
}

# The shared manage list of preset_dialog.rs.
develop-manage-empty = Τίποτα δεν είναι αποθηκευμένο
develop-rename-disabled-hint = Εισαγάγετε ένα όνομα που δεν χρησιμοποιείται ακόμα

# Layer templates: the toolbar menu, the dialogs, the reports, and the
# mask-doubt signs. Template names and paths are raw values; raw name lists are
# joined only as raw list values when the status is rendered.
develop-add-layer-template-menu = Προσθήκη προτύπου επιπέδου
develop-templates-menu = Πρότυπα
develop-templates-menu-hint = Χρησιμοποιήστε τα ίδια επίπεδα σε πολλές φωτογραφίες
develop-no-templates = Δεν υπάρχουν πρότυπα ακόμα
develop-save-as-template = Αποθήκευση ως πρότυπο…
develop-save-as-template-hint = Αποθήκευση των επιπέδων με τις μάσκες τους για χρήση σε άλλες φωτογραφίες
develop-save-as-template-disabled-hint = Αυτή η φωτογραφία δεν έχει επίπεδα
develop-manage-templates = Διαχείριση προτύπων…
# { $count } is the numeric number of layers the template adds.
develop-template-add-hint = Προσθήκη { $count ->
    [one] { $count } επιπέδου
   *[other] { $count } επιπέδων
}
# A standalone count label beside a template name in the manage list, formatted
# immediately for that widget, never embedded in a status sentence.
develop-layer-count = { $count ->
    [one] { $count } επίπεδο
   *[other] { $count } επίπεδα
}
# { $doubt } is a stable select key of the mask doubt; the click instruction is
# part of the complete hint message, after the line break.
develop-mask-doubt-hint = { $doubt ->
    [painted] Αυτή η μάσκα ζωγραφίστηκε για μια άλλη φωτογραφία. Ελέγξτε αν ταιριάζει
    [found-subject] Αυτό αναζητήθηκε ξανά σε αυτή τη φωτογραφία. Ελέγξτε αν είναι η σωστή περιοχή
   *[missing-subject] Δεν βρέθηκε τίποτα κατάλληλο σε αυτή τη φωτογραφία, οπότε το επίπεδο είναι κρυφό. Επιλέξτε την περιοχή του και μετά εμφανίστε το επίπεδο
}.{ "\u000A" }Κάντε κλικ για να αφαιρέσετε αυτό το σημάδι.
# { $added } and { $missing } are numeric; { $missing-kind } and { $check-kind }
# are stable select keys ("zero"/"nonzero") for the complete clauses.
develop-status-layers-added = Προσθήκη { $added ->
    [one] { $added } επιπέδου
   *[other] { $added } επιπέδων
}{ $missing-kind ->
    [zero] { "" }
   *[nonzero] { ". " }{ $missing ->
        [one] { $missing } επίπεδο χωρίς ταιριαστή περιοχή είναι κρυφό
       *[other] { $missing } επίπεδα χωρίς ταιριαστή περιοχή είναι κρυφά
    }
}{ $check-kind ->
    [zero] { "" }
   *[nonzero] { ". " }Ελέγξτε τις μάσκες που σημειώνονται με ⚠
}
develop-layer-templates-title = Πρότυπα επιπέδων
# { $name } is the raw template name.
develop-status-template-saved = Αποθηκεύτηκε το πρότυπο «{ $name }»
# { $name } is the raw new template name.
develop-status-template-renamed = Το πρότυπο μετονομάστηκε σε «{ $name }»
# { $name } is the raw deleted template name.
develop-status-template-deleted = Διαγράφηκε το πρότυπο «{ $name }»
develop-status-no-layers-to-save = Δεν υπάρχουν επίπεδα για αποθήκευση
develop-error-template-save = Αποτυχία αποθήκευσης του προτύπου: { $technical-details }
develop-error-templates-save = Αποτυχία αποθήκευσης των προτύπων: { $technical-details }
develop-error-templates-import = Αποτυχία εισαγωγής προτύπων επιπέδων: { $technical-details }
# { $count } is the numeric number of imported templates; { $path } is the raw
# path; { $renamed-kind } and { $mask-check-kind } are stable select keys;
# { $names } are the raw final template names, joined only at render.
develop-status-templates-imported = Εισαγωγή { $count ->
    [one] { $count } προτύπου
   *[other] { $count } προτύπων
} από το { $path }{ $renamed-kind ->
    [zero] { "" }
   *[nonzero] { ". " }Οι συγκρούσεις μετονομάστηκαν· τελικά ονόματα: { $names }
}{ $mask-check-kind ->
    [zero] { "" }
   *[nonzero] { ". " }Ελέγξτε τις μάσκες που σημειώνονται με ⚠ μετά την εφαρμογή τους
}
develop-status-template-gone = Ένα πρότυπο δεν είναι πλέον αποθηκευμένο
# { $count } is the numeric number of exported templates; { $path } is raw.
develop-status-templates-exported = Εξαγωγή { $count ->
    [one] { $count } προτύπου
   *[other] { $count } προτύπων
} στο { $path }
develop-error-templates-export = Αποτυχία εξαγωγής προτύπων επιπέδων: { $technical-details }
# { $name } is the raw template name.
develop-status-adding-template = Προσθήκη του «{ $name }»…
# { $name } is the raw template name; { $count } is the numeric photo count.
develop-status-adding-template-to = Προσθήκη του «{ $name }» σε { $count ->
    [one] { $count } φωτογραφία
   *[other] { $count } φωτογραφίες
}…
develop-error-add-layers = Αποτυχία προσθήκης των επιπέδων: { $technical-details }
# { $changed }, { $check }, and { $failed } are numeric; { $check-kind } and
# { $failed-kind } are stable select keys ("zero"/"nonzero").
develop-status-templates-added = Προσθήκη επιπέδων σε { $changed ->
    [one] { $changed } φωτογραφία
   *[other] { $changed } φωτογραφίες
}{ $check-kind ->
    [zero] { "" }
   *[nonzero] { ". " }Ελέγξτε τις μάσκες { $check ->
        [one] { $check } φωτογραφίας
       *[other] { $check } φωτογραφιών
    } στην Επεξεργασία, που σημειώνονται με ⚠
}{ $failed-kind ->
    [zero] { "" }
   *[nonzero] { ". " }{ $failed ->
        [one] { $failed } φωτογραφία απέτυχε
       *[other] { $failed } φωτογραφίες απέτυχαν
    }
}
# The app-supplied filter name of the native template file dialogs. The default
# filename payloads stay unchanged raw values.
develop-template-file-filter = Πρότυπα επιπέδων
develop-save-template-title = Αποθήκευση επιπέδων ως πρότυπο
develop-template-name-hint = Όνομα, όπως Πορτρέτο
# { $count } is the raw numeric number of selected layers.
develop-template-only-selected = Μόνο τα επιλεγμένα ({ $count })
# { $count } is the raw numeric number of all layers.
develop-template-whole-stack = Όλη η στοίβα ({ $count })
develop-template-masks-note = Οι μάσκες αποθηκεύονται επίσης. Τα θέματα, τα άτομα και ο ουρανός αναζητούνται ξανά σε κάθε φωτογραφία.
develop-template-replace-warning = Αυτό αντικαθιστά το πρότυπο με το ίδιο όνομα

# The lens panel. Lens names, camera names, and diagnostics are raw values and
# stay verbatim. Unit suffixes (" mm", "f/…") and the numeric slider formats
# stay raw, like the other Develop units. The *-kind arguments are stable
# select keys, so each text is one complete message whose branches a
# translation can reword.
develop-lens-correct = Διόρθωση του φακού
develop-lens-correct-hint = Απενεργοποιήστε για σύγκριση. Οι ρυθμίσεις διατηρούνται.
develop-lens-profile-title = Προφίλ
develop-lens-manual-title = Χειροκίνητα
develop-lens-reset = Επαναφορά
develop-lens-fringes-title = Χρωματικές αποκλίσεις στις φωτεινές άκρες
develop-lens-zoom-hint = Κάντε ζουμ στο 100% για να το κρίνετε.
develop-lens-applies-hint = Ισχύει για ολόκληρη τη φωτογραφία, πριν από όλα τα επίπεδα.
# Slider labels shared by the manual group and the profile amounts.
develop-lens-distortion = Παραμόρφωση
develop-lens-corners = Γωνίες
develop-lens-red-cyan = Κόκκινο / Κυανό
develop-lens-blue-yellow = Μπλε / Κίτρινο
develop-lens-purple = Μωβ
develop-lens-green = Πράσινο
develop-lens-use-profile = Χρήση προφίλ φακού
develop-lens-use-profile-hint = Από το Lensfun, ένα εισαγμένο προφίλ XML ή την ίδια τη φωτογραφία
develop-lens-choose = Επιλογή φακού…
# The hover text of the Import… button (develop-action-import).
develop-lens-import-hint = Εισαγωγή προφίλ φακών Lensfun XML ή XML.GZ
develop-lens-source-database = Βάση δεδομένων
develop-lens-source-database-hint = Από το Lensfun, ή από ένα προφίλ που εισαγάγατε
develop-lens-source-embedded = Από τη φωτογραφία
# Also the weak text below an embedded profile; same words, one message.
develop-lens-source-embedded-hint = Αποθηκεύτηκε στη φωτογραφία από την κάμερα
# { $name } is the raw detected lens name.
develop-lens-found = Βρέθηκε: { $name }
develop-lens-photo-contains-profile = Η φωτογραφία περιέχει ένα προφίλ.
# { $stored-kind } is "known" with the raw stored lens name in { $lens }, or
# "unknown" without one.
develop-lens-not-found = { $stored-kind ->
    [known] Δεν βρέθηκε με βεβαιότητα: { $lens }
   *[unknown] Η φωτογραφία δεν περιέχει το όνομα του φακού.
}
develop-lens-finished-photo-hint = Πολλές κάμερες διορθώνουν ήδη τις τελικές φωτογραφίες. Ελέγξτε πρώτα τις ευθείες γραμμές.
develop-lens-search-hint = Αναζήτηση, για παράδειγμα: 24-70 2.8
# { $source } is a stable select key ("imported"/"lensfun"); { $name } is the
# raw lens name, shown verbatim by both branches.
develop-lens-choice-name = { $source ->
    [imported] { $name } (εισαγμένο)
   *[lensfun] { $name }
}
# { $found-kind } is a stable select key ("none"/"some"/"capped"); { $count }
# and { $shown } are numeric.
develop-lens-search-count = { $found-kind ->
    [none] Δεν βρέθηκε φακός
    [some] Βρέθηκαν { $count }
   *[capped] Εμφανίζονται { $shown } από { $count }
}
develop-lens-focal-length-hint = Εστιακή απόσταση
develop-lens-aperture-hint = Διάφραγμα. Απαραίτητο για τη διόρθωση των σκοτεινών γωνιών
# { $profile-kind } is a stable select key ("embedded"/"database").
develop-lens-amount-missing-hint = { $profile-kind ->
    [embedded] Η φωτογραφία δεν το περιέχει, ή όχι σε γνωστή μορφή
   *[database] Δεν μετρήθηκε για αυτόν τον φακό
}
develop-lens-remove-fringes = Αφαίρεση χρωματικών αποκλίσεων
develop-error-lens-correction = Αυτή η διόρθωση φακού δεν μπορεί να χρησιμοποιηθεί: { $technical-details }
develop-status-lens-profile-unusable = Αυτό το προφίλ φακού δεν μπορεί να χρησιμοποιηθεί για αυτή τη φωτογραφία
develop-error-lens-profiles-import = Αποτυχία εισαγωγής προφίλ φακών: { $technical-details }
# The app-supplied filter name of the native lens-profile file dialog.
develop-lens-file-filter = Προφίλ Lensfun XML
develop-status-lens-profile-already-imported = Αυτό το αρχείο προφίλ φακού είναι ήδη εισαγμένο
# The structured import report. { $added } and { $more } are numeric;
# { $renamed-shape } is a stable select key ("none"/"one"/"two"/"three"/
# "more") that selects how many raw old/new name pairs the message shows, so
# no renamed list is flattened into an English string. The string literals
# keep the exact spaces and punctuation of the previous status.
develop-status-lens-profiles-imported = Εισαγωγή { $added ->
    [one] { $added } καταχώρισης προφίλ φακού
   *[other] { $added } καταχωρίσεων προφίλ φακού
}{ $renamed-shape ->
    [none] { "" }
    [one] { "; renamed " }«{ $old-1 }» → «{ $new-1 }»
    [two] { "; renamed " }«{ $old-1 }» → «{ $new-1 }», «{ $old-2 }» → «{ $new-2 }»
    [three] { "; renamed " }«{ $old-1 }» → «{ $new-1 }», «{ $old-2 }» → «{ $new-2 }», «{ $old-3 }» → «{ $new-3 }»
   *[more] { "; renamed " }«{ $old-1 }» → «{ $new-1 }», «{ $old-2 }» → «{ $new-2 }», «{ $old-3 }» → «{ $new-3 }», και { $more } ακόμα
}

# The look panel. Look and profile names, camera names, and diagnostics are
# raw values and stay verbatim. Camera-profile presentation reuses the shared
# develop-profile-* messages through develop::profile_text.
develop-look-profile-label = Προφίλ κάμερας
develop-look-profile-label-hint = Πώς το φως που μέτρησε η κάμερα γίνεται χρώματα
# The raw file diagnostic is identified as technical details.
develop-look-profile-not-used = ⚠ Το προφίλ δεν χρησιμοποιείται: { $technical-details }
# { $camera } is the raw camera name.
develop-look-default-for-camera = Χρήση για νέες φωτογραφίες από { $camera }
# { $group } is a stable select key ("color"/"film"/"cinema"/"black-white"/
# "imported") of the look group, never the translated label.
develop-look-group = { $group ->
    [color] Χρώμα
    [film] Φιλμ
    [cinema] Σινεμά
    [black-white] Α/Μ
   *[imported] Εισαγμένα
}
develop-look-empty-hint = Εισαγάγετε χρωματικούς πίνακες (.cube) για να τους χρησιμοποιήσετε εδώ.
# The hover text of the Import… button (develop-action-import).
develop-look-import-button-hint = Χρωματικοί πίνακες (.cube) και προφίλ καμερών (.dcp)
# { $name } is the raw look name; the raw file diagnostic is identified as
# technical details.
develop-look-not-used = ⚠ Το «{ $name }» δεν χρησιμοποιείται: { $technical-details }
develop-look-amount = Ποσότητα
# The display name of the tile that stands for the photo without a look. The
# functional name of that synthetic look stays unchanged.
develop-look-none = Κανένα
# { $look-kind } is "none" or "some" with the raw look name in { $name }.
develop-look-section-title = { $look-kind ->
    [none] Στυλ
   *[some] Στυλ: { $name }
}
develop-look-remove-from-list = Αφαίρεση από τη λίστα
# { $name } is the raw shown name of the imported file. This text came from a
# Rust line-continuation literal; the whitespace is byte-identical.
develop-look-remove-hint = Αφαίρεση του «{ $name }» από τη λίστα. Οι φωτογραφίες που το χρησιμοποιούν παραμένουν ως έχουν, και μπορείτε να το εισαγάγετε ξανά
develop-error-look-previews = Αποτυχία εμφάνισης των στυλ: { $technical-details }
develop-error-look-list-store = Αποτυχία αποθήκευσης της λίστας των στυλ: { $technical-details }
develop-error-look-import = Αποτυχία εισαγωγής του στυλ: { $technical-details }
# The structured import status. { $kind } is a stable select key
# ("look"/"profile-camera"/"profile"); { $name } and { $camera } are raw
# values shown verbatim by the branches that use them.
develop-status-look-imported = { $kind ->
    [look] Εισήχθη το στυλ «{ $name }»
    [profile-camera] Εισήχθη το προφίλ «{ $name }» για { $camera }
   *[profile] Εισήχθη το προφίλ «{ $name }»
}
# The app-supplied filter name of the native look file dialog.
develop-look-file-filter = Στυλ και προφίλ καμερών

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
develop-layers-add-menu = + Επίπεδο
develop-layers-add-question = Ποια περιοχή πρέπει να αλλάξει;
develop-layers-whole-photo = Ολόκληρη η φωτογραφία
develop-layers-add-menu-hint = Προσθήκη ενός επιπέδου με όλες τις ρυθμίσεις, για ολόκληρη τη φωτογραφία ή ένα μέρος της
develop-layers-action-group = Ομάδα
develop-layers-action-duplicate = Διπλότυπο
develop-layers-action-ungroup = Κατάργηση ομαδοποίησης
develop-layers-save-as-template = Αποθήκευση ως πρότυπο…
# The toolbar button hints, combined with their shortcut by shortcut-hint.
develop-layers-group-hint = Ομαδοποίηση των επιλεγμένων επιπέδων
develop-layers-duplicate-hint = Διπλασιασμός των επιλεγμένων επιπέδων
develop-layers-delete-hint = Διαγραφή των επιλεγμένων επιπέδων
develop-layers-select-first-hint = Επιλέξτε πρώτα ένα επίπεδο
develop-layers-nodes-toggle = Κόμβοι
develop-layers-nodes-toggle-hint = Εμφάνιση των επιπέδων και των μασκών ως συνδεδεμένων κόμβων, για να μετακινείτε μάσκες μεταξύ επιπέδων
# Also the hover text of the background node in the node view.
develop-layers-background-hint = Ρύθμιση ολόκληρης της φωτογραφίας
# Also the plain hover text of the eye button in the node view.
develop-layers-show-hide = Εμφάνιση ή απόκρυψη
# { $collapsed-kind } is a stable select key ("collapsed"/"expanded").
develop-layers-group-visibility-hint = { $collapsed-kind ->
    [collapsed] Εμφάνιση των επιπέδων αυτής της ομάδας
   *[expanded] Απόκρυψη των επιπέδων αυτής της ομάδας
}
develop-layers-color-tag-hint = Αλλαγή χρώματος
develop-layers-move-down-hint = Μετακίνηση κάτω
develop-layers-move-up-hint = Μετακίνηση πάνω
# { $modifiers } is the raw formatted command modifier of the platform. The
# newline is byte-identical to the previous literal.
develop-layers-name-hint = Διπλό κλικ για μετονομασία, δεξί κλικ για περισσότερα.{ "\u000A" }{ $modifiers }+κλικ και Shift+κλικ επιλέγουν πολλά επίπεδα.
develop-layers-opacity = Αδιαφάνεια
develop-layers-blend-mode = Τρόπος ανάμειξης
# { $count } is the numeric number of layers in the group.
develop-layers-group-count = Ομάδα με { $count ->
    [one] { $count } επίπεδο
   *[other] { $count } επίπεδα
}
develop-layers-add-for = Προσθήκη επιπέδου για

# The mask section, the mask shape settings, and the brush settings.
develop-layers-add-area-menu = + Περιοχή
develop-layers-add-area-hint = Προσθήκη μιας περιοχής στη μάσκα αυτού του επιπέδου
develop-layers-show-mask = Εμφάνιση μάσκας
develop-layers-show-mask-hint = Χρωματίζει την περιοχή της μάσκας με κόκκινο. Τα επίπεδα χωρίς καμία αλλαγή την εμφανίζουν πάντα
develop-layers-whole-photo-mask-note = Το επίπεδο αλλάζει ολόκληρη τη φωτογραφία.
develop-layers-edit-mask-hint = Επεξεργασία αυτής της μάσκας
develop-layers-remove-hint = Αφαίρεση
develop-layers-feather = Απαλότητα
develop-layers-edge-smoothness = Ομαλότητα άκρων
develop-layers-edge-smoothness-hint = Αγνοεί τον θόρυβο και τη λεπτή υφή στα εύρη φωτεινότητας και χρώματος
develop-layers-density = Πυκνότητα
develop-layers-invert = Αντιστροφή
develop-layers-linear-gradient-note = Σύρετε τις λαβές στη φωτογραφία. Το πλήρες αποτέλεσμα ξεκινά από το πράσινο.
develop-layers-radial-gradient-note = Σύρετε τις λαβές στη φωτογραφία: το πράσινο μετακινεί, το κόκκινο αλλάζει το μέγεθος, το μπλε περιστρέφει.
develop-layers-brush-paint = Ζωγραφική
develop-layers-brush-paint-hint = Προσθήκη στη μάσκα
develop-layers-brush-erase = Σβήσιμο
develop-layers-brush-erase-hint = Αφαίρεση από τη μάσκα (ή κρατήστε το Alt ενώ ζωγραφίζετε)
develop-layers-brush-clear = Εκκαθάριση
develop-layers-darkest = Πιο σκοτεινό
develop-layers-brightest = Πιο φωτεινό
# Also the smoothness slider of the color range in the area tools.
develop-layers-smoothness = Ομαλότητα
# Also the pick label of the color range in the area tools.
develop-layers-pick-from-photo = Επιλογή από τη φωτογραφία
develop-layers-pick-luminance-hint = Κάντε κλικ στη φωτογραφία για να επιλέξετε τη φωτεινότητα εκεί
# This text came from a Rust line-continuation literal; the whitespace is
# byte-identical to the previous text.
develop-layers-subject-note = Επιλέχθηκε με χρώμα. Αν λείπει κάτι, σχεδιάστε ένα άλλο πλαίσιο με το εργαλείο Θέμα, ή ζωγραφίστε με το πινέλο.
# Also the weak note of the people mask in the people tool.
develop-layers-sky-note = Αν λείπει κάτι ή είναι πολύ, προσθέστε ένα πινέλο.
develop-layers-brush-size = Μέγεθος
develop-layers-brush-hardness = Σκληρότητα
develop-layers-brush-strength = Ισχύς
develop-layers-pen-pressure = Πίεση πένας
develop-layers-brush-note = Σύρετε στη φωτογραφία για να ζωγραφίσετε. Τα [ και ] αλλάζουν το μέγεθος.

# The area tools: the color range and the canvas note of the active tool.
develop-areas-remove-color-hint = Κάντε κλικ για αφαίρεση
develop-areas-pick-color-hint = Κάντε κλικ σε ένα χρώμα στη φωτογραφία. Το Shift+κλικ προσθέτει ένα άλλο χρώμα
develop-areas-tolerance = Ανοχή
# { $note } is a stable select key of the canvas note.
develop-canvas-note = { $note ->
    [camera-jpeg] JPEG της κάμερας
    [before] Πριν
    [guides] Σχεδιάστε γραμμές κατά μήκος των ακμών που πρέπει να είναι κατακόρυφες ή οριζόντιες
    [repair] Κάντε κλικ σε ένα σημείο ή σε ένα κόκκινο μάτι, ή ζωγραφίστε πάνω του
    [brush-dodge] Ζωγραφίστε για να γίνει πιο φωτεινό. Το Alt το αναιρεί
    [brush-burn] Ζωγραφίστε για να γίνει πιο σκούρο. Το Alt το αναιρεί
    [brush] Ζωγραφίστε. Το Alt σβήνει
    [linear] Σύρετε από το πλήρες αποτέλεσμα έως εκεί που τελειώνει
    [radial] Σύρετε από το κέντρο στην άκρη
    [luminance] Κάντε κλικ στη φωτεινότητα για να την επιλέξετε
    [range-color] Κάντε κλικ στο χρώμα για να το επιλέξετε. Το Shift+κλικ προσθέτει ένα άλλο χρώμα
    [hue] Κάντε κλικ σε ένα χρώμα, ή επιλέξτε το στον τροχό χρωμάτων
    [subject] Σύρετε ένα πλαίσιο γύρω από ολόκληρο το θέμα
    [mixer-color] Κάντε κλικ στο χρώμα για να το αλλάξετε
    [grey] Κάντε κλικ σε κάτι που θα έπρεπε να είναι γκρι
   *[color-chart] Μετακινήστε τις γωνίες σε εκείνες των 24 χρωματικών δειγμάτων
}

# The people tool and the retouch menu. The part and retouch names that are
# stored as layer names stay raw through parts_name and Retouch::name; these
# selects are the display mapping with stable keys.
# { $part } is a stable select key of a person part.
develop-person-part-name = { $part ->
    [person] Ολόκληρο το άτομο
    [head] Κεφάλι
    [hair] Μαλλιά
    [clothes] Ρούχα
    [face-skin] Δέρμα προσώπου
    [body-skin] Δέρμα σώματος
    [eyes] Μάτια
    [irises] Ίριδες
    [eyebrows] Φρύδια
    [lips] Χείλη
   *[teeth] Δόντια
}
# { $part } is a stable select key of a person part.
develop-person-part-hint = { $part ->
    [person] Με τα ρούχα και ό,τι κρατά
    [head] Μαλλιά, πρόσωπο, καπέλα και γυαλιά, χωρίς τον λαιμό
    [hair] Και τα γένια, αν είναι μακριά
    [clothes] Ό,τι φοράει
    [face-skin] Χωρίς τα μάτια, τα φρύδια και το στόμα, για παράδειγμα για να το λειάνετε
    [body-skin] Λαιμός, μπράτσα, χέρια και πόδια
    [eyes] Ό,τι βρίσκεται ανάμεσα στα βλέφαρα των δύο ματιών
    [irises] Το χρωματιστό μέρος των δύο ματιών, με τις κόρες
    [eyebrows] Και τα δύο φρύδια
    [lips] Χωρίς το εσωτερικό του στόματος
   *[teeth] Το εσωτερικό ενός ανοιχτού στόματος
}
# Also the "People" menu button of the layers panel.
develop-people-name = Άτομα
develop-people-retouch-label = Ρετούς
develop-people-remove-blemishes = Αφαίρεση ατελειών
develop-people-remove-blemishes-hint = Διόρθωση σπυριών και μικρών κηλίδων στα πρόσωπα. Μετά μπορείτε να αλλάξετε κάθε διόρθωση
develop-people-remove-red-eyes = Αφαίρεση κόκκινων ματιών
develop-people-remove-red-eyes-hint = Κάνει σκοτεινές τις κόρες που είναι κόκκινες από το φλας
# { $retouch } is a stable select key. The English branches are
# byte-identical to Retouch::name, which stays the stored layer name.
develop-retouch-name = { $retouch ->
    [smooth-skin] Λείο δέρμα
    [brighten-eyes] Φωτεινότερα μάτια
   *[whiten-teeth] Λευκότερα δόντια
}
# { $retouch } is a stable select key, shared with develop-retouch-name. The
# smooth-skin text came from a Rust line-continuation literal; the whitespace
# is byte-identical.
develop-retouch-hint = { $retouch ->
    [smooth-skin] Προσθέτει ένα επίπεδο που κάνει το δέρμα πιο ομοιόμορφο και διατηρεί τους πόρους του. Αλλάξτε το στην καρτέλα Λεπτομέρεια
    [brighten-eyes] Προσθέτει ένα επίπεδο που κάνει όλα τα μάτια πιο φωτεινά και καθαρά
   *[whiten-teeth] Προσθέτει ένα επίπεδο που κάνει τα δόντια πιο λευκά και λιγότερο κίτρινα
}
develop-people-choose = Επιλογή ατόμων…
develop-people-choose-hint = Ξαναβρείτε τα άτομα σε αυτή τη φωτογραφία, για να επιλέξετε μόνο μερικά από αυτά
develop-people-everyone = Όλοι
develop-people-everyone-hint = Επιλογή αυτών των μερών όλων των ατόμων
develop-people-person-hint = Επιλογή μόνο αυτού του ατόμου. Κάντε κλικ σε άλλα για να τα προσθέσετε
# { $number } is the numeric 1-based index of the portrait.
develop-people-person-number = Άτομο { $number }

# The node view. The window title is display-only; the window keeps the
# stable identity salt "Nodes" in node_view.rs.
develop-nodes-title = Κόμβοι
develop-nodes-photo = Φωτογραφία
develop-nodes-look = Στυλ
develop-nodes-result = Αποτέλεσμα
develop-nodes-mask = Μάσκα
develop-nodes-drag-layer-hint = Σύρετέ το πάνω σε ένα άλλο επίπεδο για να αλλάξετε τη σειρά
develop-nodes-drag-mask-hint = Σύρετέ το πάνω σε ένα άλλο επίπεδο για να το χρησιμοποιήσετε εκεί. Αν αυτό έχει μάσκα, ανταλλάσσονται
# The node summary wrappers take each part as a complete message or raw value
# in a named argument, so translations reorder the parts instead of
# assembling fragments; a single part needs no wrapper.
develop-nodes-summary-two = { $first } · { $second }
develop-nodes-summary-three = { $first } · { $second } · { $third }
# { $count } is the numeric number of layers in the group.
develop-nodes-layer-count = { $count ->
    [one] { $count } επίπεδο
   *[other] { $count } επίπεδα
}
develop-nodes-mask-empty = Κενή
# { $shape } is the display name of the first mask component, formatted as a
# complete message; { $count } is the numeric number of the other ones.
develop-nodes-mask-summary = { $shape } + { $count }

# Shared selects of the layers and mask UI. The English branches are
# byte-identical to the previous Debug and literal texts.
# { $mode } is a stable select key of a blend mode.
develop-blend-mode-name = { $mode ->
    [normal] Κανονική
    [multiply] Πολλαπλασιασμός
    [screen] Προβολή
    [overlay] Επικάλυψη
    [soft-light] Απαλό φως
    [hard-light] Έντονο φως
    [color] Χρώμα
    [luminosity] Φωτεινότητα
    [hue] Απόχρωση
    [saturation] Κορεσμός
    [difference] Διαφορά
    [lighter-color] Ανοιχτότερο χρώμα
   *[darker-color] Σκοτεινότερο χρώμα
}
# { $combine } is a stable select key of a mask combine mode.
develop-mask-combine-name = { $combine ->
    [add] Προσθήκη
    [subtract] Αφαίρεση
   *[intersect] Τομή
}
# { $shape } is a stable select key of a mask shape or area tool; { $parts }
# is the display name of the people parts, formatted as a complete message
# and used only by the people branch. The English branches are byte-identical
# to shape_name, which stays the stored functional name.
develop-mask-shape-name = { $shape ->
    [linear-gradient] Γραμμική διαβάθμιση
    [radial-gradient] Ακτινική διαβάθμιση
    [brightness-range] Εύρος φωτεινότητας
    [color-range] Εύρος χρώματος
    [color-wheel] Τροχός χρωμάτων
    [brush] Πινέλο
    [subject] Θέμα
    [people] { $parts }
    [sky] Ουρανός
    [ai-subject] Θέμα AI
   *[ai-sky] Ουρανός AI
}

# Statuses of the layers, areas, people, and nodes. Counts are numeric
# arguments with plurals or stable select keys; names are raw values.
# { $count } is the numeric number of deleted layers.
develop-status-layers-deleted = Διαγραφή { $count ->
    [one] { $count } επιπέδου
   *[other] { $count } επιπέδων
}
# { $count } is the numeric number of duplicated layers.
develop-status-layers-duplicated = Διπλασιασμός { $count ->
    [one] { $count } επιπέδου
   *[other] { $count } επιπέδων
}
# { $count } is the numeric number of grouped layers.
develop-status-layers-grouped = Ομαδοποίηση { $count ->
    [one] { $count } επιπέδου
   *[other] { $count } επιπέδων
}
develop-status-group-dissolved = Η ομάδα διαλύθηκε
# { $name } is the raw name of the added layer.
develop-status-layer-added = Προστέθηκε επίπεδο: { $name }
develop-status-looking-for-subject = Αναζήτηση του θέματος…
develop-status-subject-selected = Το θέμα επιλέχθηκε. Βελτιώστε το με περισσότερα πλαίσια ή με το πινέλο
develop-status-looking-for-sky = Αναζήτηση του ουρανού…
develop-status-sky-selected = Ο ουρανός επιλέχθηκε. Βελτιώστε τον με το πινέλο
# Also the label while the people mask searches in the people tool.
develop-status-looking-for-people = Αναζήτηση ατόμων…
# { $found-kind } is a stable select key ("none"/"one"/"many"); { $count } is
# the numeric number of faces and is used only by the many branch.
develop-status-faces-found = { $found-kind ->
    [none] Δεν βρέθηκαν πρόσωπα
    [one] Βρέθηκε ένα πρόσωπο
   *[many] Βρέθηκαν { $count } πρόσωπα
}
develop-status-no-face-found = Δεν βρέθηκε κανένα πρόσωπο. Ελέγξτε αν είναι επιλεγμένα τα σωστά πράγματα
# { $name } is the raw stored name of the selected parts.
develop-status-parts-selected = Επιλέχθηκαν: { $name }. Επιλέξτε περισσότερα μέρη στα δεξιά
# { $moved-kind } is a stable select key ("exchanged"/"moved").
develop-status-mask-moved = { $moved-kind ->
    [exchanged] Ανταλλάχθηκαν οι μάσκες των δύο επιπέδων
   *[moved] Μετακινήθηκε η μάσκα στο άλλο επίπεδο
}

# Errors of the layers, areas, people, and nodes. Structured service and task
# errors map at the app boundary; unmapped diagnostics stay raw technical
# details after the colon, byte-identical to the old contexts.
develop-error-layers-delete = Αποτυχία διαγραφής των επιπέδων: { $technical-details }
develop-error-layers-duplicate = Αποτυχία διπλασιασμού των επιπέδων: { $technical-details }
develop-error-layers-toggle = Αποτυχία εναλλαγής των επιπέδων: { $technical-details }
develop-error-layers-group = Αποτυχία ομαδοποίησης των επιπέδων: { $technical-details }
develop-error-layers-ungroup = Αποτυχία κατάργησης της ομαδοποίησης: { $technical-details }
# Shared by the layers panel and the node view.
develop-error-layer-toggle = Αποτυχία εναλλαγής του επιπέδου: { $technical-details }
# Shared by the layers panel and the node view.
develop-error-layer-move = Αποτυχία μετακίνησης του επιπέδου: { $technical-details }
develop-error-layer-color-tag = Αποτυχία ορισμού της ετικέτας χρώματος: { $technical-details }
develop-error-layer-thumbnail = Αποτυχία απόδοσης της μικρογραφίας του επιπέδου: { $technical-details }
develop-error-layer-rename = Αποτυχία μετονομασίας του επιπέδου: { $technical-details }
develop-error-layer-opacity = Αποτυχία ορισμού της αδιαφάνειας: { $technical-details }
develop-error-layer-blend-mode = Αποτυχία ορισμού του τρόπου ανάμειξης: { $technical-details }
develop-error-layer-adjustments = Αποτυχία αλλαγής των ρυθμίσεων: { $technical-details }
develop-error-mask-combine = Αποτυχία ορισμού του τρόπου συνδυασμού: { $technical-details }
develop-error-mask-remove = Αποτυχία αφαίρεσης της μάσκας: { $technical-details }
develop-error-mask-feather = Αποτυχία ορισμού της απαλότητας: { $technical-details }
develop-error-mask-edge-smoothness = Αποτυχία ορισμού της ομαλότητας των άκρων: { $technical-details }
develop-error-mask-density = Αποτυχία ορισμού της πυκνότητας: { $technical-details }
develop-error-mask-invert = Αποτυχία αντιστροφής της μάσκας: { $technical-details }
# Shared by the layers panel, the area tools, and the people tool.
develop-error-mask-change = Αποτυχία αλλαγής της μάσκας: { $technical-details }
develop-error-mask-clear-strokes = Αποτυχία εκκαθάρισης των πινελιών: { $technical-details }
develop-error-mask-add = Αποτυχία προσθήκης της μάσκας: { $technical-details }
develop-error-layer-add = Αποτυχία προσθήκης του επιπέδου: { $technical-details }
develop-error-range-color-pick = Αποτυχία επιλογής του χρώματος εύρους: { $technical-details }
# Shared by the area tools and the people tool.
develop-error-nothing-selected = Τίποτα δεν επιλέχθηκε: { $technical-details }
develop-error-nothing-changed = Τίποτα δεν άλλαξε: { $technical-details }
develop-error-mask-move = Αποτυχία μετακίνησης της μάσκας: { $technical-details }

# The crop tool. Fixed ratio names are raw numeric readouts in Rust
# ("{long} : {short}"), so only the worded ones are catalog messages.
develop-crop-ratio-label = Αναλογία
develop-crop-ratio-free = Ελεύθερη
develop-crop-ratio-original = Πρωτότυπη
develop-crop-swap = Εναλλαγή
develop-crop-swap-hint = Εναλλαγή πλάτους και ύψους
develop-crop-straighten = Ευθυγράμμιση
develop-crop-perspective-vertical = Κατακόρυφη
develop-crop-perspective-horizontal = Οριζόντια
# The turn buttons keep their icons in the catalog message, so Rust does not
# assemble the icon and the word from fragments.
develop-crop-turn-left = ⟲ Αριστερά
develop-crop-turn-left-hint = Περιστροφή κατά 90° αριστερόστροφα
develop-crop-turn-right = ⟳ Δεξιά
develop-crop-turn-right-hint = Περιστροφή κατά 90° δεξιόστροφα
develop-crop-flip = Αναστροφή
develop-crop-flip-hint = Εναλλαγή αριστερού και δεξιού
develop-crop-reset = Επαναφορά
develop-crop-reset-hint = Εμφάνιση ολόκληρης της φωτογραφίας όπως τραβήχτηκε
# Shared by the crop and the repair tool.
develop-done = Τέλος
develop-crop-done-hint = Κλείσιμο του εργαλείου περικοπής (Enter)
develop-crop-straighten-by-lines = Ευθυγράμμιση με γραμμές
# { $upright } is a stable select key ("level"/"vertical"/"full"). The hints
# are complete messages: the previous ", by lines that are found in it" suffix
# is part of each branch, not assembled in Rust.
develop-crop-upright-name = { $upright ->
    [level] Οριζοντίωση
    [vertical] Κατακόρυφα
   *[full] Πλήρη
}
develop-crop-upright-hint = { $upright ->
    [level] Μόνο περιστροφή της φωτογραφίας, με βάση τις γραμμές που βρίσκονται σε αυτήν
    [vertical] Κάνει τους τοίχους και τις άλλες κατακόρυφες γραμμές παράλληλους, με βάση τις γραμμές που βρίσκονται σε αυτήν
   *[full] Κάνει τις κατακόρυφες και τις οριζόντιες γραμμές παράλληλες, με βάση τις γραμμές που βρίσκονται σε αυτήν
}
develop-crop-draw-lines = Σχεδίαση γραμμών
# The previous Rust line-continuation literal is byte-identical here.
develop-crop-draw-lines-hint = Σχεδιάστε κατά μήκος των ακμών που πρέπει να είναι κατακόρυφες ή οριζόντιες. Μια γραμμή περιστρέφει τη φωτογραφία. Δύο του ίδιου είδους διορθώνουν επίσης την προοπτική
develop-crop-remove-lines = Αφαίρεση γραμμών
develop-crop-remove-lines-hint = Η φωτογραφία παραμένει ως έχει
develop-status-crop-line-too-strong = Αυτή η γραμμή θα χρειαζόταν μια διόρθωση που είναι πολύ έντονη
develop-status-looking-for-lines = Αναζήτηση γραμμών…
develop-status-photo-straightened = Η φωτογραφία ευθυγραμμίστηκε

# The repair tool.
develop-error-repairs-place = Αποτυχία τοποθέτησης των διορθώσεων: { $technical-details }
develop-error-repair-move = Αποτυχία μετακίνησης της διόρθωσης: { $technical-details }
develop-error-repair-source-move = Αποτυχία μετακίνησης της πηγής: { $technical-details }
develop-error-nothing-repaired = Τίποτα δεν διορθώθηκε: { $technical-details }
develop-error-repair-delete = Αποτυχία διαγραφής της διόρθωσης: { $technical-details }
develop-status-repair-deleted = Διαγράφηκε η διόρθωση
develop-error-repair-change = Αποτυχία αλλαγής της διόρθωσης: { $technical-details }
# { $number } is the raw 1-based index of the selected repair, { $count } the
# raw total number of repairs.
develop-repair-selected = Διόρθωση { $number } από { $count }
develop-repair-new = Νέες διορθώσεις
# { $kind } is a stable select key ("heal"/"clone"/"red-eye").
develop-repair-kind-name = { $kind ->
    [heal] Επούλωση
    [clone] Κλωνοποίηση
   *[red-eye] Κόκκινο μάτι
}
develop-repair-kind-hint = { $kind ->
    [heal] Χρησιμοποιεί τη δομή ενός άλλου μέρους, με το χρώμα και τη φωτεινότητα γύρω από το σημείο
    [clone] Αντιγράφει ένα άλλο μέρος ως έχει
   *[red-eye] Κάνει σκοτεινή μια κόκκινη κόρη. Όλα τα άλλα στον κύκλο παραμένουν
}
develop-repair-size = Μέγεθος
develop-repair-softness = Απαλότητα
develop-repair-other-source = Άλλη πηγή
develop-repair-other-source-hint = Χρησιμοποιήστε ένα άλλο μέρος της φωτογραφίας. Μπορείτε επίσης να σύρετε τον λευκό κύκλο
# Combined with its shortcut by shortcut-hint, like the toolbar hints.
develop-repair-delete-hint = Διαγραφή αυτής της διόρθωσης
develop-repair-delete-all = Διαγραφή όλων
develop-error-repairs-delete = Αποτυχία διαγραφής των διορθώσεων: { $technical-details }
# { $count } is the raw number of deleted repairs. The previous English used
# the plural for every count, also for one; that output stays byte-identical.
develop-status-repairs-deleted = Διαγράφηκαν { $count } διορθώσεις
develop-repair-note = Οι διορθώσεις αλλάζουν τη φωτογραφία κάτω από όλα τα επίπεδα και τις ρυθμίσεις.

# The repair search.
develop-repair-search-dust = Σκόνη
develop-repair-search-sensitivity = Ευαισθησία
develop-repair-search-dust-hint = Διόρθωση μικρών σκοτεινών κηλίδων σε ομαλές περιοχές, για παράδειγμα στον ουρανό
develop-repair-search-find-dust = Εύρεση σκόνης
develop-repair-search-skin = Δέρμα
# The previous Rust line-continuation literal is byte-identical here.
develop-repair-search-blemishes-hint = Διόρθωση σπυριών και μικρών κηλίδων στα πρόσωπα. Οι σκούρες ελιές παραμένουν. Κάντε κλικ σε έναν κύκλο για να αλλάξετε ή να διαγράψετε μια διόρθωση
develop-repair-search-find-blemishes = Εύρεση ατελειών
develop-repair-search-eyes = Μάτια
develop-repair-search-red-eyes-hint = Κάνει σκοτεινές τις κόρες που είναι κόκκινες από το φλας. Για να διορθώσετε ένα με το χέρι, επιλέξτε Κόκκινο μάτι παραπάνω και κάντε κλικ σε αυτό
develop-repair-search-find-red-eyes = Εύρεση κόκκινων ματιών
develop-repair-search-all = Όλες οι διορθώσεις
develop-repair-search-copy = Αντιγραφή
develop-repair-search-copy-hint = Για άλλες φωτογραφίες με την ίδια σκόνη. Για να επικολλήσετε σε πολλές φωτογραφίες, επιλέξτε τις στη Βιβλιοθήκη και κάντε δεξί κλικ σε μία από αυτές
develop-repair-search-paste = Επικόλληση
develop-repair-search-paste-hint = Επισκευάστε τα ίδια σημεία του αισθητήρα της κάμερας σε αυτή τη φωτογραφία
develop-status-looking-for-dust = Αναζήτηση για σκόνη…
develop-status-looking-for-blemishes = Αναζήτηση για ατέλειες…
develop-status-looking-for-red-eyes = Αναζήτηση για κόκκινα μάτια…
develop-status-pasting-repairs = Επικόλληση επισκευών…
develop-status-no-repairs-to-copy = Τίποτα προς αντιγραφή. Τα κόκκινα μάτια βρίσκονται σε άλλο σημείο σε άλλες φωτογραφίες
# { $count } is the raw number of copied repairs.
develop-status-repairs-copied = { $count ->
    [one] Αντιγράφηκε { $count } επισκευή
   *[other] Αντιγράφηκαν { $count } επισκευές
}
develop-error-repairs-find = Αποτυχία εύρεσης επισκευών: { $technical-details }
# The search results are complete messages with raw numeric arguments, so a
# cached status renders again in another catalog. { $outside } is the raw
# number of found repairs without a source; the previous English used no noun
# for it, and that stays byte-identical.
develop-status-no-red-eyes-found = Δεν βρέθηκαν κόκκινα μάτια
develop-status-no-red-eyes-found-with-outside = Δεν βρέθηκαν κόκκινα μάτια. { $outside } δεν χώρεσαν σε αυτή τη φωτογραφία
develop-status-nothing-new-to-repair = Τίποτα νέο προς επισκευή
develop-status-nothing-new-to-repair-with-outside = Τίποτα νέο προς επισκευή. { $outside } δεν χώρεσαν σε αυτή τη φωτογραφία
develop-status-repairs-added = { $count ->
    [one] Προστέθηκε { $count } επισκευή
   *[other] Προστέθηκαν { $count } επισκευές
}
develop-status-repairs-added-with-outside = { $count ->
    [one] Προστέθηκε { $count } επισκευή. { $outside } δεν χώρεσαν σε αυτή τη φωτογραφία
   *[other] Προστέθηκαν { $count } επισκευές. { $outside } δεν χώρεσαν σε αυτή τη φωτογραφία
}
# { $count } is the raw number of photos to repair.
develop-status-repairing-photos = { $count ->
    [one] Επισκευή { $count } φωτογραφίας…
   *[other] Επισκευή { $count } φωτογραφιών…
}
# Shared by pasting into the open photo and into library photos.
develop-error-repairs-paste = Αποτυχία επικόλλησης επισκευών: { $technical-details }
# The copy report for library photos. { $changed } is the raw number of
# changed photos, { $outside } of repairs without a source, { $failed } of
# failed photos. Each combination is a complete message; the previous English
# assembled them from fragments.
develop-status-repairs-pasted = { $changed ->
    [one] Επισκευάστηκε { $changed } φωτογραφία
   *[other] Επισκευάστηκαν { $changed } φωτογραφίες
}
develop-status-repairs-pasted-with-outside = { $changed ->
    [one] Επισκευάστηκε { $changed } φωτογραφία
   *[other] Επισκευάστηκαν { $changed } φωτογραφίες
}. { $outside ->
    [one] { $outside } επισκευή δεν χώρεσε
   *[other] { $outside } επισκευές δεν χώρεσαν
}
develop-status-repairs-pasted-with-failed = { $changed ->
    [one] Επισκευάστηκε { $changed } φωτογραφία
   *[other] Επισκευάστηκαν { $changed } φωτογραφίες
}. { $failed ->
    [one] { $failed } φωτογραφία απέτυχε
   *[other] { $failed } φωτογραφίες απέτυχαν
}
develop-status-repairs-pasted-with-outside-and-failed = { $changed ->
    [one] Επισκευάστηκε { $changed } φωτογραφία
   *[other] Επισκευάστηκαν { $changed } φωτογραφίες
}. { $outside ->
    [one] { $outside } επισκευή δεν χώρεσε
   *[other] { $outside } επισκευές δεν χώρεσαν
}. { $failed ->
    [one] { $failed } φωτογραφία απέτυχε
   *[other] { $failed } φωτογραφίες απέτυχαν
}

# The canvas and its zoom. { $kind } is a stable select key ("fit"/"scale");
# { $percent } is the raw numeric readout, formatted in Rust ("{:.0}") so it
# stays byte-identical; the catalog supplies the wording around it.
develop-canvas-zoom = { $kind ->
    [fit] Προσαρμογή { $percent }%
   *[scale] { $percent }%
}
develop-canvas-zoom-in-hint = Μεγένθυνση (ροδέλα κύλισης)
develop-canvas-fit-hint = Προσαρμογή στο παράθυρο (διπλό κλικ στη φωτογραφία)
develop-canvas-zoom-out-hint = Σμίκρυνση (ροδέλα κύλισης)
# The empty canvas reuses develop-no-photo-open for its label.
develop-canvas-choose-in-library = Επιλέξτε μία στη βιβλιοθήκη

# The focus mode. { $name } is the raw stored filename of the shown photo.
# The separator and wording come from the catalog, not from Rust fragments.
develop-focus-opening = { $name }  ·  Άνοιγμα…
# { $zoom } is the complete zoom message, formatted as a named argument.
develop-focus-zoom = { $name }  ·  { $zoom }
develop-focus-before = Πριν
develop-focus-before-hint = Εμφάνιση της φωτογραφίας χωρίς επεξεργασίες
develop-focus-compare-hint = Αριστερά χωρίς επεξεργασία, δεξιά με επεξεργασία
# Combined with its shortcut by shortcut-hint, like the toolbar hints.
develop-focus-show-panels = Εμφάνιση των πινάκων ξανά
# { $hint } is the complete shortcut hint, formatted as a named argument; the
# previous Rust concatenation appended " or Esc" to it.
develop-focus-exit = Έξοδος
develop-focus-exit-hint = { $hint } ή Esc

# The focus points.
develop-focus-points-name = Σημεία εστίασης
develop-focus-points-hint = Εμφάνιση των σημείων όπου εστίασε η κάμερα
develop-focus-points-unavailable = Η κάμερα δεν αποθήκευσε σημεία εστίασης σε αυτή τη φωτογραφία

# The camera JPEG.
develop-camera-jpeg-name = JPEG κάμερας
develop-camera-jpeg-hint = Εμφάνιση του JPEG που δημιούργησε η κάμερα, χωρίς τις επεξεργασίες σας
develop-camera-jpeg-opening = Άνοιγμα του JPEG…
develop-error-camera-jpeg-cannot-show = Το JPEG δεν μπορεί να εμφανιστεί: { $technical-details }
develop-error-camera-jpeg-show = Αποτυχία εμφάνισης του JPEG: { $technical-details }

# The loupe. The "100%" corner label is a pure numeric readout and stays raw.
develop-loupe-hint = Σύρετε για να δείτε άλλο μέρος ή κάντε κλικ στη φωτογραφία
develop-error-loupe-update = Αποτυχία ενημέρωσης της προβολής 100%: { $technical-details }

# The filmstrip. All counts and dimensions are raw numbers.
develop-filmstrip-empty = Η βιβλιοθήκη δεν εμφανίζει φωτογραφίες
# { $position } is the raw 1-based position, { $count } the raw number of photos.
develop-filmstrip-position = { $position } από { $count }
# { $name } is the raw filename, { $variant } the raw copy number.
develop-filmstrip-variant = { $name }, αντίγραφο { $variant }
# { $cropped } is a stable select key ("cropped"/"neutral"); { $width } and
# { $height } are the raw pixel dimensions.
develop-filmstrip-size = { $cropped ->
    [cropped] { $width } × { $height }, περικομμένη
   *[neutral] { $width } × { $height }
}

# The Develop tool bar. { $tool } is a stable select key of the button name.
# Names with their own messages reuse them: People (develop-people-name),
# Before (develop-focus-before), Compare (library-compare), Undo and Redo
# (library-undo, library-redo).
develop-tool-name = { $tool ->
    [cursor] Δρομέας
    [repair] Επισκευή
    [gray] Γκρι
    [brush] Πινέλο
    [linear] Γραμμική
    [radial] Ακτινική
    [brightness] Φωτεινότητα
    [color] Χρώμα
    [wheel] Τροχός
    [subject] Θέμα
    [dodge] Dodge
    [sky] Ουρανός
   *[filmstrip] Ταινία
}
# Plain help messages, combined with their shortcut by shortcut-hint.
develop-tool-cursor-help = Επιλέξτε στρώσεις και σύρετε τις λαβές της μάσκας
develop-tool-repair-help = Αφαιρέστε σκόνη, ατέλειες και λεπτές γραμμές
develop-tool-grey-help = Κάντε κλικ σε κάτι που πρέπει να είναι ουδέτερο γκρι για να ορίσετε την ισορροπία λευκού
develop-tool-dodge-help = Dodge and burn: ζωγραφίστε τμήματα της φωτογραφίας πιο ανοιχτά ή πιο σκούρα, λίγο λίγο
develop-tool-compare-hint = Διπλή προβολή: αριστερά χωρίς επεξεργασία, δεξιά με επεξεργασία. Σύρετε τον διαχωριστή
develop-tool-filmstrip-hint = Εμφάνιση των φωτογραφιών της βιβλιοθήκης παρακάτω
develop-tool-export-hint = Προσθέστε την ανοιχτή φωτογραφία στην ουρά εξαγωγής
develop-tool-export-name = Εξαγωγή
develop-tool-mask-name = Μάσκα
develop-tool-people-select-label = Επιλογή
# Help messages with the mask suffix. { $command } is the raw formatted COMMAND
# modifier; { $shortcut } is the raw formatted key of the action. The bound and
# unbound variants are separate complete messages, so no prelocalized fragment
# is passed into another sentence. The line break after the first line is part
# of the message, byte-identical to the previous Rust "\n".
develop-tool-brush-help = Ζωγραφίστε την περιοχή που αλλάζει μια στρώση ({ $shortcut }).
    Προστίθεται στη μάσκα της επιλεγμένης στρώσης. Αν είναι επιλεγμένο το φόντο, δημιουργεί μια στρώση ({ $command }+Z την αφαιρεί).
develop-tool-brush-help-no-shortcut = Ζωγραφίστε την περιοχή που αλλάζει μια στρώση.
    Προστίθεται στη μάσκα της επιλεγμένης στρώσης. Αν είναι επιλεγμένο το φόντο, δημιουργεί μια στρώση ({ $command }+Z την αφαιρεί).
develop-tool-linear-help = Σύρετε πάνω στη φωτογραφία για μια διαβάθμιση από τη μία πλευρά στην άλλη.
    Προστίθεται στη μάσκα της επιλεγμένης στρώσης. Αν είναι επιλεγμένο το φόντο, δημιουργεί μια στρώση ({ $command }+Z την αφαιρεί).
develop-tool-radial-help = Σύρετε πάνω στη φωτογραφία για μια κυκλική διαβάθμιση.
    Προστίθεται στη μάσκα της επιλεγμένης στρώσης. Αν είναι επιλεγμένο το φόντο, δημιουργεί μια στρώση ({ $command }+Z την αφαιρεί).
develop-tool-brightness-help = Κάντε κλικ στη φωτογραφία για να επιλέξετε ό,τι έχει αυτή τη φωτεινότητα.
    Προστίθεται στη μάσκα της επιλεγμένης στρώσης. Αν είναι επιλεγμένο το φόντο, δημιουργεί μια στρώση ({ $command }+Z την αφαιρεί).
develop-tool-color-help = Κάντε κλικ στη φωτογραφία για να επιλέξετε ό,τι έχει αυτό το χρώμα.
    Προστίθεται στη μάσκα της επιλεγμένης στρώσης. Αν είναι επιλεγμένο το φόντο, δημιουργεί μια στρώση ({ $command }+Z την αφαιρεί).
develop-tool-wheel-help = Επιλέξτε μια περιοχή χρωμάτων σε έναν τροχό χρωμάτων.
    Προστίθεται στη μάσκα της επιλεγμένης στρώσης. Αν είναι επιλεγμένο το φόντο, δημιουργεί μια στρώση ({ $command }+Z την αφαιρεί).
develop-tool-subject-help = Σχεδιάστε ένα πλαίσιο γύρω από κάτι για να το επιλέξετε.
    Προστίθεται στη μάσκα της επιλεγμένης στρώσης. Αν είναι επιλεγμένο το φόντο, δημιουργεί μια στρώση ({ $command }+Z την αφαιρεί).
develop-tool-sky-help = Επιλέξτε τον ουρανό, χωρίς τις αντανακλάσεις του.
    Προστίθεται στη μάσκα της επιλεγμένης στρώσης. Αν είναι επιλεγμένο το φόντο, δημιουργεί μια στρώση ({ $command }+Z την αφαιρεί).
develop-tool-people-help = Ρτουσάρετε πρόσωπα ή επιλέξτε τα μαλλιά, το δέρμα, τα μάτια ή άλλα μέρη τους.
    Η επιλογή προστίθεται στη μάσκα της επιλεγμένης στρώσης. Αν είναι επιλεγμένο το φόντο, δημιουργεί μια στρώση ({ $command }+Z την αφαιρεί).
develop-tool-mask-help = Χρωματίστε τη μάσκα του επιλεγμένου επιπέδου κόκκινη ({ $shortcut }).
    Οι στρώσεις χωρίς καμία αλλαγή την εμφανίζουν πάντα.
develop-tool-mask-help-no-shortcut = Χρωματίστε τη μάσκα του επιλεγμένου επιπέδου κόκκινη.
    Οι στρώσεις χωρίς καμία αλλαγή την εμφανίζουν πάντα.

# Print module. Product names, printer names, paper and photo size names,
# units, and symbolic glyphs are not translated.
print-no-photos = Επιλέξτε φωτογραφίες στη Βιβλιοθήκη ή ανοίξτε μία στην Επεξεργασία για να εκτυπώσετε.
print-photos-not-loaded = Δεν ήταν δυνατή η φόρτωση των επιλεγμένων φωτογραφιών.
print-photos-to-print = Φωτογραφίες προς εκτύπωση:
print-photo-number = Φωτογραφία { $number }
print-save-as-pdf = Αποθήκευση ως PDF…
print-print = Εκτύπωση
print-presets-title = Προεπιλογές
print-my-presets = Οι προεπιλογές μου
print-save-as-preset = Αποθήκευση ως προεπιλογή…
print-save-as-preset-hint = Αποθηκεύστε τις τρέχουσες ρυθμίσεις για να τις χρησιμοποιήσετε ξανά
# { $name } is the raw preset name.
status-print-preset-deleted = Διαγράφηκε η προεπιλογή εκτύπωσης "{ $name }"
error-print-presets-save = Αποτυχία αποθήκευσης προεπιλογών: { $technical-details }
status-print-preset-saved = Αποθηκεύτηκε η προεπιλογή εκτύπωσης "{ $name }"
print-preset-new-name = Νέο όνομα του "{ $name }"
print-preset-name-label = Όνομα της προεπιλογής
print-preset-name-taken = Υπάρχει άλλη προεπιλογή με αυτό το όνομα
status-print-preset-renamed = Μετονομάστηκε η προεπιλογή εκτύπωσης σε "{ $name }"
print-printer = Εκτυπωτής
print-no-printers = Δεν βρέθηκαν εκτυπωτές. Αποθηκεύστε ως PDF.
print-choose-printer = Επιλέξτε έναν εκτυπωτή
print-printer-default = { $name } (προεπιλογή)
print-copies = Αντίτυπα:
print-layout = Διάταξη
print-template = Πρότυπο
print-layout-template = { $template ->
    [single-image] Μία εικόνα
    [contact-sheet] Φύλλο επαφών
   *[picture-package] Πακέτο εικόνων
}
print-rotate-to-fit = Περιστροφή για προσαρμογή
print-alignment = Στοίχιση
print-alignment-value = { $alignment ->
   *[center] Κέντρο
    [top-left] Πάνω αριστερά
}
# Widget prefixes keep their trailing space inside a string literal.
print-rows-prefix = { "Γραμμές: " }
print-columns-prefix = { "Στήλες: " }
print-spacing-prefix = { "Διάστημα: " }
print-cells = Κελιά:
print-cell-size = { $width }×{ $height } mm
print-add-cell = + Προσθήκη κελιού
print-page = Σελίδα
print-paper = Χαρτί
print-paper-custom = Προσαρμοσμένο
print-orientation = Προσανατολισμός
print-orientation-value = { $orientation ->
   *[portrait] Κατακόρυφος
    [landscape] Οριζόντιος
}
print-margins = Περιθώρια (mm):
print-margin-side = { $side ->
    [top] { "T " }
    [right] { "R " }
    [bottom] { "B " }
   *[left] { "L " }
}
print-output = Έξοδος
print-dpi-prefix = { "DPI: " }
print-sharpening = Όξυνση
print-sharpening-value = { $preset ->
    [none] Καμία
    [print-glossy] Γυαλιστερή εκτύπωση
    [print-matte] Ματ εκτύπωση
   *[screen] Οθόνη
}
print-sharpening-amount = Ποσότητα
print-nothing-to-preview = Τίποτα προς προεπισκόπηση.
print-page-of = Σελίδα { $current } από { $total }
print-guides = Οδηγοί
print-choose-printer-first = Επιλέξτε πρώτα έναν εκτυπωτή.
print-printer-gone = Ο εκτυπωτής δεν υπάρχει πια. Επιλέξτε άλλον.
print-file-filter-pdf = PDF
print-preset-changed-label = { "* " }{ $name }
print-preset-update = Ενημέρωση με τις τρέχουσες ρυθμίσεις
print-preset-rename-menu = Μετονομασία…
print-preset-changed-hint = Οι ρυθμίσεις άλλαξαν από τότε. Κάντε κλικ για να χρησιμοποιήσετε ξανά την προεπιλογή.
print-preset-apply-hint = Κάντε κλικ για να εφαρμόσετε αυτή την προεπιλογή

# Export module. Format and color space names, paths, and units are not translated.
export-format-dng = DNG (αντίγραφο του πρωτότυπου)
export-format-unknown = Άγνωστη
export-overwrite-policy = { $policy ->
   *[ask] Ερώτηση
    [rename] Μετονομασία
    [skip] Παράλειψη
    [overwrite] Αντικατάσταση
}
export-status-wait-finished = Περιμένετε μέχρι να ολοκληρωθεί η τρέχουσα εξαγωγή ή διακόψτε την
export-status-dropped = { $count ->
    [one] { $count } φωτογραφία από πριν, χωρίς αρχείο ακόμα: δεν είναι πια στην ουρά
   *[other] { $count } φωτογραφίες από πριν, χωρίς αρχείο ακόμα: δεν είναι πια στην ουρά
}
export-status-preset-missing = Η προεπιλογή εξαγωγής "{ $name }" του έργου δεν υπάρχει πια
# { $filename } is raw. { $copy-kind } is zero or nonzero and gates the raw
# { $copy } variant number. { $project-kind } is same or different.
export-status-queued = { $filename }{ $copy-kind ->
    [zero] { "" }
   *[nonzero] , αντίγραφο { $copy }
} προστέθηκε στην ουρά εξαγωγής: { $count ->
    [one] { $count } φωτογραφία
   *[other] { $count } φωτογραφίες
}{ $project-kind ->
    [same] { "" }
    [folder] . Το έργο της πρώτης φωτογραφίας καθορίζει τον φάκελο και το υδατογράφημα
   *[different] . Το έργο της πρώτης φωτογραφίας καθορίζει το υδατογράφημα
}
export-status-queued-already = { $filename }{ $copy-kind ->
    [zero] { "" }
   *[nonzero] , αντίγραφο { $copy }
} είναι ήδη στην ουρά εξαγωγής
export-status-left-over = { $count ->
    [one] { $count } φωτογραφία έμεινε από την τελευταία εξαγωγή. Αδειάστε την ουρά για να εξάγετε άλλες
   *[other] { $count } φωτογραφίες έμειναν από την τελευταία εξαγωγή. Αδειάστε την ουρά για να εξάγετε άλλες
}
export-queue-header = { $count ->
    [one] { $count } φωτογραφία στην ουρά
   *[other] { $count } φωτογραφίες στην ουρά
}
export-queue-clear = Εκκαθάριση
export-queue-empty = Δεν υπάρχουν φωτογραφίες στην ουρά. Επιλέξτε Εξαγωγή στην Επεξεργασία ή στη Βιβλιοθήκη.
export-queue-remove-hint = Αφαίρεση από την ουρά. Η φωτογραφία παραμένει στη βιβλιοθήκη
export-queue-photo-label-copy = { $filename }, αντίγραφο { $number }
export-action-publish = Δημοσίευση…
export-action-export-and-publish = Εξαγωγή και δημοσίευση…
export-action-publish-hint = Ζητά πρώτα την γκαλερί και τι μπορούν να κάνουν οι επισκέπτες
export-action-not-ready-hint = Βάλτε πρώτα φωτογραφίες στην ουρά και επιλέξτε πού θα αποθηκευτούν
export-action-export = Εξαγωγή
export-action-export-hint = Εξαγωγή των φωτογραφιών της ουράς
export-camera-jpeg = JPEG κάμερας από ζεύγη RAW+JPEG
export-camera-jpeg-publish-hint = Δημοσιεύει το JPEG που δημιούργησε η κάμερα, χωρίς τις επεξεργασίες σας
export-camera-jpeg-hint = Εξάγει το JPEG που δημιούργησε η κάμερα, χωρίς τις επεξεργασίες σας, αλλά με όλες τις παρακάτω ρυθμίσεις. Οι άλλες φωτογραφίες εξάγονται ως συνήθως.
export-camera-jpeg-disabled-hint = Τα αντίγραφα του πρωτότυπου είναι πάντα το αρχείο RAW
export-watermark = Υδατογράφημα
export-file = Αρχείο
export-format = Μορφή
export-quality = Ποιότητα
export-lossless = Χωρίς απώλειες
export-lossless-hint = Διατηρεί κάθε pixel ως έχει. Τα αρχεία είναι πολύ μεγαλύτερα
export-bit-depth = Βάθος bit
export-bit-depth-value = { $depth ->
    [bits-8] 8 bit
   *[bits-16] 16 bit
}
export-hdr-color-space-hint = Χρωματικός χώρος: Rec. 2020, 10 bit
export-hdr-jpeg-hint = Το αρχείο περιέχει επίσης τη συνηθισμένη φωτογραφία, ώστε να φαίνεται σωστά παντού. Οι εφαρμογές και οι οθόνες με HDR εμφανίζουν τα πιο φωτεινά σημεία (Ultra HDR, ISO 21496-1).
export-hdr-avif-hint = Το αρχείο περιέχει μόνο τη πιο φωτεινή φωτογραφία (HDR10). Οι εφαρμογές χωρίς HDR μπορεί να την εμφανίσουν πολύ σκοτεινή ή πολύ φωτεινή. Τα αρχεία JPEG φαίνονται σωστά παντού.
export-hdr = HDR: φωτεινά σημεία πιο φωτεινά από το λευκό
export-hdr-disabled-hint = Επιλέξτε πρώτα έναν χρωματικό χώρο αντί για το δικό σας προφίλ
export-color-space = Χρωματικός χώρος
export-profile = Προφίλ…
export-profile-hint = Χρησιμοποιήστε ένα αρχείο ICC για RGB ή CMYK, για παράδειγμα αυτό του εργαστηρίου εκτυπώσεών σας.
export-intent = Πρόθεση
export-intent-hint = Τι συμβαίνει στα χρώματα που δεν μπορούν να εκτυπωθούν. Η αντιληπτική συμπιέζει όλα τα χρώματα για να τους κάνει χώρο, και η σχετική χρωματομετρική απλώς τα αποκόπτει. Τα προφίλ χωρίς πίνακες κάνουν πάντα το δεύτερο.
export-status-cmyk-profile = Αυτό το προφίλ είναι για CMYK. Λειτουργεί με αρχεία JPEG και TIFF
error-export-profile = Το προφίλ δεν μπορεί να χρησιμοποιηθεί: { $technical-details }
export-size = Μέγεθος
export-resize = Αλλαγή μεγέθους
export-enlarge-hint = Οι φωτογραφίες που είναι μικρότερες από το επιλεγμένο μέγεθος αποκτούν νέες λεπτομέρειες από ένα νευρωνικό δίκτυο σε αυτόν τον υπολογιστή, έως και τέσσερις φορές το πλάτος. Διαρκεί δευτερόλεπτα για κάθε φωτογραφία με κάρτα γραφικών και λεπτά χωρίς μία
export-enlarge-no-size = Επιλέξτε ένα μέγεθος για να μεγεθύνετε φωτογραφίες
export-sharpen-for = Όξυνση για
export-sharpen-preset = { $preset ->
    [off] Ανενεργή
    [screen] Οθόνη
    [print-glossy] Γυαλιστερή εκτύπωση
   *[print-matte] Ματ εκτύπωση
}
export-amount = Ποσότητα
export-metadata = Μεταδεδομένα
export-metadata-copy-hint = Ένα αντίγραφο του πρωτότυπου διατηρεί όλα τα μεταδεδομένα του, συμπεριλαμβανομένων των προσαρμοσμένων πεδίων και της τοποθεσίας. Οι επιλογές μεταδεδομένων της εξαγωγής δεν εφαρμόζονται.
error-export-metadata-fields = Αποτυχία εμφάνισης των προσαρμοσμένων πεδίων μεταδεδομένων: { $technical-details }
export-metadata-include = Συμπερίληψη
export-metadata-choice = { $choice ->
   *[all] Όλα
    [none] Κανένα
    [custom] Προσαρμοσμένα
}
export-metadata-camera = Κάμερα, έκθεση και ημερομηνία
export-metadata-location = Τοποθεσία (GPS)
export-metadata-description = Τίτλος και λεζάντα
export-metadata-comments = Σχόλια
export-metadata-copyright = Πνευματικά δικαιώματα και δημιουργός
export-metadata-keywords = Λέξεις-κλειδιά
export-metadata-rating = Αξιολόγηση και έγχρωμη ετικέτα
export-metadata-edits = Επεξεργασίες του Lumenark
export-metadata-edits-hint = Άλλοι θα μπορούσαν να δουν πώς επεξεργαστήκατε τη φωτογραφία
export-metadata-custom-fields = Προσαρμοσμένα πεδία μεταδεδομένων
export-metadata-no-custom-fields = Δεν υπάρχουν ακόμα προσαρμοσμένα πεδία. Μπορείτε να τα προσθέσετε στις Ρυθμίσεις, στη σελίδα Μεταδεδομένα.
export-metadata-select-all = Επιλογή όλων
export-metadata-select-none = Καμία επιλογή
export-watermark-copy-hint = Ένα αντίγραφο του πρωτότυπου δεν έχει υδατογράφημα.
export-watermark-project-hint = Το έργο αυτών των φωτογραφιών έχει το δικό του υδατογράφημα, το οποίο χρησιμοποιείται αντί αυτού.
export-save-to = Αποθήκευση σε
export-destination = { $destination ->
    [folder] Ένας φάκελος
    [library-folders] Φάκελοι όπως στη Βιβλιοθήκη
   *[originals] Δίπλα στα πρωτότυπα
}
export-destination-library-folders-hint = Κάθε φωτογραφία πηγαίνει σε έναν φάκελο όπως ο εικονικός της, μέσα στον επιλεγμένο φάκελο. Μια φωτογραφία σε πολλούς εικονικούς φακέλους εξάγεται μία φορά.
export-destination-originals-hint = Κάθε φωτογραφία πηγαίνει στον φάκελο του πρωτότυπού της. Τα αρχεία εκεί δεν αντικαθίστανται ποτέ.
export-if-file-exists = Αν το αρχείο υπάρχει
export-folder = Φάκελος
export-choose-folder = Επιλογή…
export-no-folder-chosen = Δεν επιλέχθηκε φάκελος
export-only-for-project = Μόνο για αυτές τις φωτογραφίες, επειδή το έργο τους έχει τον δικό του φάκελο στον δίσκο.
# { $kind } is full, long-edge, width, height, or percent. { $pixels } and
# { $percent } are raw numbers; the unused one is 0.
export-resize-label = { $kind ->
    [full] Πλήρης ανάλυση
    [long-edge] Μεγάλη πλευρά { $pixels } px
    [width] Πλάτος { $pixels } px
    [height] Ύψος { $pixels } px
   *[percent] { $percent }% του μεγέθους
}
export-own-size-long-edge = Μεγάλη πλευρά…
export-own-size-width = Πλάτος…
export-own-size-height = Ύψος…
export-own-size-percent = Ποσοστό…
export-resize-drag-hint-enlarged = Κάντε κλικ για να εισαγάγετε έναν αριθμό ή σύρετε. Οι μικρότερες φωτογραφίες μεγεθύνονται με AI
export-resize-drag-hint-not-enlarged = Κάντε κλικ για να εισαγάγετε έναν αριθμό ή σύρετε. Οι μικρότερες φωτογραφίες δεν μεγεθύνονται

# Export run: photo states, progress, summaries, and errors. Paths and stored
# failure reasons are raw data and are not translated.
export-state-waiting = Σε αναμονή
export-state-not-exported = Δεν εξήχθη
export-state-stopped-hint = Η εξαγωγή διακόπηκε
export-state-exporting = Εξαγωγή…
export-state-exported = Εξήχθη
export-state-skipped-hint = Το αρχείο υπάρχει: { $path }
export-state-skipped = Παραλείφθηκε
export-state-failed = Απέτυχε
export-status-exported-file = Εξήχθη: { $path }
export-status-skipped-file = Δεν εξήχθη, το αρχείο υπάρχει: { $path }
# { $start } is stopped or finished. Each *-kind is zero or nonzero and gates
# its raw count argument.
export-status-summary = { $start ->
    [stopped] Η εξαγωγή διακόπηκε
   *[finished] Η εξαγωγή ολοκληρώθηκε
}: { $written } εξήχθησαν{ $skipped-kind ->
    [zero] { "" }
   *[nonzero] , { $skipped } παραλείφθηκαν
}{ $failed-kind ->
    [zero] { "" }
   *[nonzero] , { $failed } απέτυχαν
}{ $remaining-kind ->
    [zero] { "" }
   *[nonzero] , { $remaining } δεν εξήχθησαν
}
export-progress-photos = { $done } από { $total }
export-progress-enlarging = { $done } από { $total }, μεγέθυνση { $percent }%
error-export-failed = Η εξαγωγή απέτυχε: { $technical-details }
error-export-folder-missing = Η εξαγωγή απέτυχε: ο φάκελος { $path } δεν βρέθηκε. Συνδέστε τον δίσκο του ή επιλέξτε άλλον
export-status-exporting = { $count ->
    [one] Εξαγωγή { $count } φωτογραφίας…
   *[other] Εξαγωγή { $count } φωτογραφιών…
}
export-stopping = Διακοπή…
export-stop = Διακοπή εξαγωγής
export-show = Εμφάνιση
export-continue = Συνέχιση εξαγωγής
export-continue-hint = Εξαγωγή των υπολοίπων με τις ίδιες ρυθμίσεις και ονόματα
export-left-to-export = { $count ->
    [one] Απομένει { $count } φωτογραφία για εξαγωγή
   *[other] Απομένουν { $count } φωτογραφίες για εξαγωγή
}
error-export-queue-save = Αποτυχία διατήρησης της ουράς εξαγωγής: { $technical-details }
export-stopping-after-current = Διακοπή μετά την τρέχουσα φωτογραφία…
export-cancel-hint = Διακοπή μετά την τρέχουσα φωτογραφία ή όσο αυτή μεγεθύνεται. Τα αρχεία που έχουν ήδη εξαχθεί παραμένουν
export-retry-failed = Επανάληψη των { $count } αποτυχημένων
export-retry-remaining = Εξαγωγή των υπολοίπων { $count }
export-retry-hint = Αφήνει έξω τις φωτογραφίες που ολοκληρώθηκαν. Χρησιμοποιεί τις παραπάνω ρυθμίσεις

# Export presets. Preset names, watermark text, and folder paths are raw data.
export-preset-summary-camera-jpeg = JPEG από ζεύγη RAW+JPEG
export-preset-summary-enlarges = Οι μικρότερες φωτογραφίες μεγεθύνονται με AI
export-preset-summary-watermark = Υδατογράφημα: { $text }
export-preset-summary-destination = { $destination ->
    [folder] Αποθήκευση σε: Έναν φάκελο
    [library-folders] Αποθήκευση σε: Φακέλους όπως στη Βιβλιοθήκη
   *[originals] Αποθήκευση σε: Δίπλα στα πρωτότυπα
}
export-preset-summary-folder = Φάκελος: { $folder }
# Service-owned built-in Export presets use stable owner-side kinds. The raw
# persisted names and descriptions are not these display messages.
export-builtin-preset-name = { $preset ->
    [original] Πρωτότυπο
    [instagram] Instagram
    [web] Web
    [web-webp] Web (WebP)
    [print] Εκτύπωση
    [print-jpeg] Εκτύπωση (JPEG)
    [email] Email
   *[dng-archive] DNG (Αρχείο)
}
export-builtin-preset-description = { $preset ->
    [original] Πλήρης ανάλυση, ελάχιστη συμπίεση
    [instagram] JPEG 1080px, βελτιστοποιημένο για κοινωνικά δίκτυα
    [web] JPEG 2048px για γκαλερί web
    [web-webp] WebP 2048px για σύγχρονους περιηγητές
    [print] TIFF 16 bit πλήρους ανάλυσης σε Adobe RGB
    [print-jpeg] JPEG πλήρους ανάλυσης q95 σε Adobe RGB
    [email] JPEG 1024px για κοινή χρήση
   *[dng-archive] Αντιγραφή του πρωτότυπου αρχείου RAW ως DNG
}
export-presets-title = Προεπιλογές
export-my-presets = Οι προεπιλογές μου
export-no-presets = Καμία ακόμα. Επιλέξτε τις ρυθμίσεις στα δεξιά και αποθηκεύστε τις.
export-save-as-preset = Αποθήκευση ως προεπιλογή…
export-save-as-preset-hint = Αποθηκεύστε τις ρυθμίσεις στα δεξιά για να τις χρησιμοποιήσετε ξανά
status-export-preset-deleted = Διαγράφηκε η προεπιλογή εξαγωγής "{ $name }"
error-export-presets-save = Αποτυχία αποθήκευσης προεπιλογών: { $technical-details }
status-export-preset-saved = Αποθηκεύτηκε η προεπιλογή εξαγωγής "{ $name }"
export-preset-new-name = Νέο όνομα του "{ $name }"
export-preset-name-label = Όνομα της προεπιλογής
export-preset-destination-hover = { $destination ->
    [folder] Ένας φάκελος
    [library-folders] Φάκελοι όπως στη Βιβλιοθήκη
   *[originals] Δίπλα στα πρωτότυπα
}: { $folder }
export-preset-include-destination = Συμπερίληψη του πού θα αποθηκευτεί
export-preset-name-taken = Υπάρχει άλλη προεπιλογή με αυτό το όνομα
status-export-preset-renamed = Μετονομάστηκε η προεπιλογή εξαγωγής σε "{ $name }"
error-export-preset-rename = Αποτυχία μετονομασίας της προεπιλογής: { $technical-details }
export-preset-update = Ενημέρωση με τις τρέχουσες ρυθμίσεις
export-preset-rename-menu = Μετονομασία…
export-preset-changed-label = { "* " }{ $name }
export-preset-changed-hint = Οι ρυθμίσεις άλλαξαν από τότε. Κάντε κλικ για να χρησιμοποιήσετε ξανά την προεπιλογή.

# Galleries and publishing. Gallery names, Hub addresses, links, dates, and
# watermark text are raw data and are not translated.
gallery-link-end = { $end ->
    [week] Σε 7 ημέρες
    [month] Σε 30 ημέρες
    [three-months] Σε 90 ημέρες
    [year] Σε έναν χρόνο
   *[date] Σε ημερομηνία
}
gallery-visitors-may = Οι επισκέπτες μπορούν
gallery-rights = { $rights ->
   *[view] Προβολή
    [comment] Σχολιασμός
    [comment-and-rate] Σχολιασμός και αξιολόγηση
}
gallery-rights-view-hint = Βλέπουν τις φωτογραφίες. Κανείς δεν μπορεί να τις επεξεργαστεί.
gallery-rights-comment-hint = Βλέπουν τις φωτογραφίες και γράφουν σχόλια. Κανείς δεν μπορεί να τις επεξεργαστεί.
gallery-rights-comment-and-rate-hint = Βλέπουν τις φωτογραφίες, γράφουν σχόλια και δίνουν αστέρια και χρωματικές σημάνσεις. Κανείς δεν μπορεί να τις επεξεργαστεί.
gallery-bring-back = Επιστροφή στο Lumenark
gallery-bring-back-comments = Σχόλια
gallery-bring-back-comments-disabled = Οι επισκέπτες δεν μπορούν να σχολιάσουν
gallery-bring-back-ratings = Αστέρια και χρώματα
gallery-bring-back-ratings-disabled = Οι επισκέπτες δεν μπορούν να αξιολογήσουν
gallery-link-ends = Ο σύνδεσμος λήγει
# The order of year, month, and day must stay.
gallery-date-hint = YYYY-MM-DD
gallery-date-invalid = Εισαγάγετε μια μελλοντική ημερομηνία, όπως 2027-01-31
gallery-publish-heading = { $count ->
    [one] Δημοσίευση { $count } φωτογραφίας
   *[other] Δημοσίευση { $count } φωτογραφιών
}
gallery-watermark-value = “{ $text }”
gallery-watermark-none = Κανένα. Οι επισκέπτες μπορούν να κατεβάσουν τις εικόνες χωρίς υδατογράφημα
gallery-publish = Δημοσίευση
gallery-publish-disabled-hint = Εισαγάγετε πρώτα ένα όνομα και τη λήξη του συνδέσμου
gallery-section = Γκαλερί
gallery-new-gallery = Νέα γκαλερί
gallery-name = Όνομα
gallery-name-hint = Το βλέπουν οι επισκέπτες
gallery-send-with = Αποστολή μαζί με τις φωτογραφίες
gallery-send-with-hint = Όλα τα άλλα παραμένουν σε αυτόν τον υπολογιστή. Αυτό δεν μπορεί να αλλάξει αργότερα.
gallery-metadata-title = Τίτλος
gallery-metadata-caption = Λεζάντα
gallery-metadata-capture-time = Χρόνος λήψης
gallery-metadata-camera = Κάμερα και έκθεση
gallery-metadata-copyright = Δημιουργός και πνευματικά δικαιώματα
gallery-metadata-copyright-hint = Μέσα στις εικόνες. Η γκαλερί δεν το εμφανίζει
gallery-metadata-location = Τοποθεσία
gallery-metadata-location-hint = Οι επισκέπτες μπορούν να δουν πού τραβήχτηκαν οι φωτογραφίες
# { $rights } is a stable key: view, comment, or comment-and-rate. { $end } is
# the raw formatted end date.
gallery-existing-terms = Οι επισκέπτες μπορούν: { $rights ->
    [view] Προβολή
    [comment] Σχολιασμός
   *[comment-and-rate] Σχολιασμός και αξιολόγηση
}. Ο σύνδεσμος λήγει στις { $end }.
gallery-existing-location-shown = Αυτή η γκαλερί εμφανίζει την τοποθεσία των φωτογραφιών της.
gallery-existing-location-not-shown = Αυτή η γκαλερί δεν εμφανίζει την τοποθεσία των φωτογραφιών της.
gallery-existing-photos-hint = Οι φωτογραφίες που υπάρχουν ήδη σε αυτή την γκαλερί αποκτούν τη νέα τους εικόνα και διατηρούν τα σχόλια. Οι τίτλοι και τα άλλα μεταδεδομένα παραμένουν όπως δημοσιεύτηκαν.
gallery-estimate-now = Μπορείτε να συνεχίσετε να εργάζεστε ενώ οι φωτογραφίες αποστέλλονται.
gallery-estimate-minutes = { $minutes ->
    [one] Διαρκεί περίπου ένα λεπτό, αν το Hub έχει το συνηθισμένο όριο αιτημάτων. Μπορείτε να συνεχίσετε να εργάζεστε και να κλείσετε το Lumenark. Συνεχίζει στην επόμενη εκκίνηση.
   *[other] Διαρκεί περίπου { $minutes } λεπτά, αν το Hub έχει το συνηθισμένο όριο αιτημάτων. Μπορείτε να συνεχίσετε να εργάζεστε και να κλείσετε το Lumenark. Συνεχίζει στην επόμενη εκκίνηση.
}
gallery-export-to = Εξαγωγή σε
gallery-export-to-choice = { $choice ->
   *[files] Αρχεία
    [gallery] Γκαλερί
    [both] Και τα δύο
}
gallery-show-galleries = Εμφάνιση γκαλερί
gallery-pictures = Εικόνες γκαλερί
gallery-colors-hint = Τα χρώματα είναι sRGB. Τα πρωτότυπα δεν αποστέλλονται ποτέ σε μια γκαλερί.
gallery-status-watermark-location = Το υδατογράφημα βρίσκεται στη μονάδα Εξαγωγής, στα δεξιά
error-gallery-edits-save = Οι φωτογραφίες δεν δημοσιεύτηκαν, επειδή οι επεξεργασίες δεν μπορούν να αποθηκευτούν: { $technical-details }
gallery-status-connect-hub = Συνδεθείτε πρώτα σε ένα Lumenark Hub
error-gallery-publish = Οι φωτογραφίες δεν δημοσιεύτηκαν: { $technical-details }
status-gallery-added = { $count ->
    [one] { $count } φωτογραφία προστέθηκε
   *[other] { $count } φωτογραφίες προστέθηκαν
} στην γκαλερί “{ $name }”

# Gallery window. Dates and server addresses are raw data.
gallery-state-publishing = { $count ->
    [one] Δημοσίευση, απομένει { $count } φωτογραφία
   *[other] Δημοσίευση, απομένουν { $count } φωτογραφίες
}
gallery-state-not-finished = Δεν ολοκληρώθηκε
gallery-state-ended = Ο σύνδεσμος έληξε
gallery-state-link-ended-on = Ο σύνδεσμος έληξε στις { $end }
gallery-state-link-works-until = Ο σύνδεσμος λειτουργεί μέχρι τις { $end }
# { $photos } and { $feedback } are raw counts. { $rights } is a stable key:
# view, comment, or comment-and-rate. { $feedback-kind } is zero or nonzero.
gallery-row-summary = { $photos ->
    [one] { $photos } φωτογραφία
   *[other] { $photos } φωτογραφίες
} · Οι επισκέπτες μπορούν: { $rights ->
    [view] Προβολή
    [comment] Σχολιασμός
   *[comment-and-rate] Σχολιασμός και αξιολόγηση
}{ $feedback-kind ->
    [zero] { "" }
   *[nonzero] { " · " }{ $feedback ->
        [one] Ένα σχόλιο ή μία αξιολόγηση
       *[other] { $feedback } σχόλια και αξιολογήσεις
    }
}
gallery-copy-link = Αντιγραφή συνδέσμου
gallery-open = Άνοιγμα
gallery-stop-publishing = Διακοπή δημοσίευσης
gallery-continue = Συνέχεια
gallery-change-terms = Αλλαγή…
gallery-change-terms-hint = Τι μπορούν να κάνουν οι επισκέπτες και πότε λήγει ο σύνδεσμος
gallery-change-terms-disabled-hint = Δυνατό μόλις υπάρξει ο σύνδεσμος
gallery-end-link = Λήξη συνδέσμου…
gallery-give-up = Εγκατάλειψη…
gallery-hide-photos = Απόκρυψη φωτογραφιών
gallery-photos = Φωτογραφίες
gallery-retry-failed = Επανάληψη των { $count } αποτυχημένων
gallery-retry-hint = Χρησιμοποιεί τις τρέχουσες επεξεργασίες
gallery-take-out = Αφαίρεση…
gallery-take-out-disabled-hint = Διακόψτε πρώτα τη δημοσίευση
gallery-status-ended = Η γκαλερί έληξε. Οι επισκέπτες δεν μπορούν να την ανοίξουν πια
error-gallery-store-change = Αποτυχία αποθήκευσης μιας αλλαγής γκαλερί: { $technical-details }
gallery-window-title = Γκαλερί
gallery-no-galleries = Δεν υπάρχουν γκαλερί ακόμα.
gallery-no-galleries-hint = Επιλέξτε “Γκαλερί” στη μονάδα Εξαγωγής για να δημοσιεύσετε φωτογραφίες.
gallery-on-server = Σε { $server }
gallery-other-computers = Από άλλους υπολογιστές
gallery-other-computers-hint = Τα ονόματα, οι σύνδεσμοι και οι φωτογραφίες τους είναι γνωστά μόνο εκεί.
gallery-share-dates = Δημιουργήθηκε στις { $created }, λήγει στις { $ends }
gallery-question-end-title = Λήξη του “{ $name }”;
gallery-question-end-body = Οι επισκέπτες δεν μπορούν να ανοίξουν την γκαλερί πια. Αυτό δεν μπορεί να αναιρεθεί, αλλά μπορείτε να δημοσιεύσετε τις φωτογραφίες ξανά με νέο σύνδεσμο.
gallery-question-end-accept = Λήξη
gallery-question-end-share-title = Να λήξει αυτός ο σύνδεσμος;
gallery-question-end-share-body = Οι επισκέπτες δεν μπορούν να ανοίξουν την γκαλερί πια. Αυτό δεν μπορεί να αναιρεθεί.
gallery-question-end-share-accept = Λήξη συνδέσμου
gallery-question-take-out-title = Να αφαιρεθεί αυτή η φωτογραφία από την γκαλερί;
gallery-question-take-out-body = Οι επισκέπτες δεν τη βλέπουν πια. Η φωτογραφία παραμένει στη βιβλιοθήκη σας.
gallery-question-take-out-accept = Αφαίρεση
gallery-change-title = Αλλαγή της γκαλερί

# Publishing notices, progress, and errors. Gallery names and Hub reasons are
# raw data.
publishing-notice-published = Το “{ $name }” δημοσιεύτηκε
publishing-notice-not-finished = Το “{ $name }” δεν ολοκληρώθηκε
error-galleries-read = Αποτυχία ανάγνωσης των γκαλερί: { $technical-details }
error-gallery-read = Αποτυχία ανάγνωσης μιας γκαλερί: { $technical-details }
error-publishing-failed = Η δημοσίευση απέτυχε: { $technical-details }
error-publishing-stop = Αποτυχία διακοπής της δημοσίευσης: { $technical-details }
error-publishing-pause-backup = Αποτυχία παύσης των γκαλερί του αντιγράφου ασφαλείας: { $technical-details }
publishing-stop-hint = Μπορείτε να συνεχίσετε αργότερα, στην ενότητα “Γκαλερί” του μενού
publishing-progress = { $done } από { $total }
publishing-continues-in = Συνεχίζει σε { $seconds } s
publishing-publishing = Δημοσίευση
publishing-hide-message = Απόκρυψη αυτού του μηνύματος

# Shared shell controls and Settings child pages in this increment.
action-reset = Επαναφορά
action-export = Εξαγωγή…
action-import = Εισαγωγή…
# { $name } is the freshly rendered section title, not a cached fragment.
section-reset-hint = Αναίρεση των αλλαγών στο { $name }
settings-name-label = Όνομα

# Appearance and theme settings. Theme names, paths, and file values are raw data.
theme-title = Θέμα
theme-save-as = Αποθήκευση ως…
theme-save-as-hint = Αποθηκεύστε την τρέχουσα εμφάνιση με ένα όνομα
# { $name } is the raw built-in or user theme name.
theme-reset-hint = Επιστροφή στο “{ $name }”
theme-update = Ενημέρωση
# { $name } is the raw built-in or user theme name.
theme-update-hint = Αποθηκεύστε την τρέχουσα εμφάνιση στο “{ $name }”
theme-rename = Μετονομασία…
theme-delete-hint = Η τρέχουσα εμφάνιση παραμένει
theme-export-hint = Αποθηκεύστε την τρέχουσα εμφάνιση ως αρχείο για άλλον υπολογιστή
theme-import-hint = Προσθέστε ένα θέμα από ένα αρχείο και χρησιμοποιήστε το
theme-name-hint = Όνομα
theme-save-anyway = Αποθήκευση οπωσδήποτε
theme-name-disabled-hint = Επιλέξτε ένα όνομα που δεν έχει κανένα άλλο θέμα
theme-faint-warning = ⚠ Κάποιο κείμενο είναι πολύ αχνό για να διαβάζεται εύκολα. Δείτε την παρακάτω λίστα.
# { $name } is the raw built-in or user theme name.
status-theme-saved = Αποθηκεύτηκε το θέμα “{ $name }”
# { $name } is the raw new theme name.
status-theme-renamed = Μετονομάστηκε το θέμα σε “{ $name }”
# { $name } is the raw deleted theme name.
status-theme-deleted = Διαγράφηκε το θέμα “{ $name }”
error-themes-save = Αποτυχία αποθήκευσης των θεμάτων: { $technical-details }
# { $path } is the raw export destination.
status-theme-exported = Εξήχθη σε { $path }
error-theme-export = Αποτυχία εξαγωγής του θέματος: { $technical-details }
error-theme-import = Αποτυχία εισαγωγής του θέματος: { $technical-details }
# { $name } is the raw imported theme name.
status-theme-imported = Εισήχθη το θέμα “{ $name }”
theme-file-filter = Θέματα
theme-accent-color = Χρώμα έμφασης
theme-choose-color-hint = Επιλέξτε οποιοδήποτε χρώμα
theme-other-color = Άλλο
theme-around-photo = Γύρω από τη φωτογραφία
theme-around-photo-hint = Μόνο γκρι, επειδή μια απόχρωση θα άλλαζε τον τρόπο που βλέπετε τα χρώματα
theme-spacing = Διάστημα
# { $density } is a stable select key, not display text.
theme-density = { $density ->
    [comfortable] Άνετο
   *[compact] Συμπαγές
}
theme-text-size = Μέγεθος κειμένου
# { $size } is the raw base-10 percentage, without locale-specific grouping.
theme-text-size-value = { $size } %
# { $key } is the technical platform modifier token.
theme-text-size-shortcut = Ή πατήστε { $key } μαζί με +, −, ή 0
theme-legibility = Ευαναγνωσιμότητα
# { $ratio } is pre-rounded by the app to preserve the legacy display exactly.
theme-contrast-ratio = { $ratio } προς 1
theme-contrast-good = Καλή
theme-contrast-too-faint = ⚠ Πολύ αχνή
theme-contrast-minimum = Η αντίθεση πρέπει να είναι τουλάχιστον 4.5 προς 1.
# { $accent } is a stable service descriptor key, not display text.
theme-accent-name = { $accent ->
    [orange] Πορτοκαλί
    [yellow] Κίτρινο
    [green] Πράσινο
    [teal] Τυρκουάζ
    [blue] Μπλε
    [violet] Βιολετί
   *[pink] Ροζ
}
# { $gray } is a stable app descriptor key, not display text.
theme-gray-name = { $gray ->
    [black] Μαύρο
    [near-black] Σχεδόν μαύρο
    [dark-gray] Σκούρο γκρι
    [middle-gray] Μεσαίο γκρι
    [light-gray] Ανοιχτό γκρι
   *[white] Λευκό
}
# { $contrast } is a stable service descriptor key, not display text.
theme-contrast-name = { $contrast ->
    [text-on-panels] Κείμενο σε πίνακες
    [secondary-text-on-panels] Δευτερεύον κείμενο σε πίνακες
    [accent-on-panels] Χρώμα έμφασης σε πίνακες
   *[text-on-accent] Κείμενο στο χρώμα έμφασης
}

# Custom metadata fields and templates. Names, namespaces, and values are raw data.
custom-fields-description = Πεδία για πληροφορίες που δεν έχουν άλλη θέση, όπως ένας πελάτης ή ένας αριθμός εργασίας. Συμπληρώστε τα δίπλα στις φωτογραφίες στη Βιβλιοθήκη. Αποτελούν επίσης μέρος των συνοδευτικών αρχείων XMP και των εξαγωγών με όλα τα μεταδεδομένα.
custom-fields-library-unavailable = Η βιβλιοθήκη δεν είναι διαθέσιμη.
custom-field-new-name-hint = Όνομα ενός νέου πεδίου
custom-field-delete-hint = Διαγραφή αυτού του πεδίου
custom-field-delete-disabled-hint = Φωτογραφίες ή πρότυπα χρησιμοποιούν αυτό το πεδίο ή το χρησιμοποιούσαν παλιά. Μπορείτε μόνο να το μετονομάσετε.
custom-field-not-used = Δεν χρησιμοποιείται
# { $source } is the raw field namespace.
custom-field-not-used-from-source = Δεν χρησιμοποιείται, από { $source }
# { $count } is numeric and { $source } is the raw field namespace.
custom-field-used-from-source = { $count ->
    [one] { $count } φωτογραφία
   *[other] { $count } φωτογραφίες
}, από { $source }
# { $id } is the raw stable custom-field identifier in a diagnostic.
error-custom-field-not-found = Το προσαρμοσμένο πεδίο δεν βρέθηκε στον κατάλογο: { $id }
# { $id } is the raw stable custom-field identifier in a diagnostic.
error-custom-field-in-use = Το προσαρμοσμένο πεδίο χρησιμοποιείται ακόμα από τιμές ή πρότυπα: { $id }
# { $id } is the raw stable custom-template identifier in a diagnostic.
error-custom-template-not-found = Το προσαρμοσμένο πρότυπο μεταδεδομένων δεν βρέθηκε στον κατάλογο: { $id }
# { $name } is the raw conflicting custom-metadata name.
error-custom-metadata-name-exists = Το όνομα προσαρμοσμένων μεταδεδομένων { $name } χρησιμοποιείται ήδη εδώ
# Raw inner diagnostic from the structured invalid-metadata variant.
error-custom-metadata-invalid = Μη έγκυρα προσαρμοσμένα μεταδεδομένα: { $technical-details }
# Compatibility for an unstructured error; the complete value is raw details.
error-custom-metadata-raw = { $technical-details }
custom-templates-description = Κείμενα που είναι συχνά τα ίδια, όπως αυτά για έναν πελάτη. Χρησιμοποιήστε ένα πρότυπο δίπλα στις φωτογραφίες στη Βιβλιοθήκη ή όταν εισάγετε φωτογραφίες. Δεν αντικαθιστά ποτέ μια τιμή.
custom-templates-add-field-first = Προσθέστε πρώτα ένα προσαρμοσμένο πεδίο.
custom-template-name-hint = Πελάτης X
custom-template-value-hint = Δεν συμπληρώθηκε
custom-template-save = Αποθήκευση προτύπου
custom-template-save-disabled-hint = Εισαγάγετε ένα όνομα και ένα κείμενο για τουλάχιστον ένα πεδίο
custom-template-edit = Επεξεργασία…
custom-template-edit-hint = Αλλάξτε αυτό το πρότυπο. Οι φωτογραφίες διατηρούν τις τιμές τους
custom-template-delete-hint = Διαγράψτε αυτό το πρότυπο. Οι φωτογραφίες διατηρούν τις τιμές τους
custom-template-new = Νέο πρότυπο…

# Collaboration name editing. The persisted fallback attribution stays raw.
collaboration-name-description = Το όνομα εμφάνισης με το οποίο υπογράφονται τα νέα σχόλια. Η αλλαγή του δεν αλλάζει τα υπάρχοντα σχόλια. Το όνομα είναι τοπικό για αυτόν τον χρήστη και αυτόν τον υπολογιστή· τα προφίλ ρυθμίσεων και τα εξαγόμενα αρχεία προφίλ δεν το περιέχουν. Αν συνδεθείτε σε ένα Lumenark Hub, οι άλλοι βλέπουν αυτό το όνομα εκεί.
collaboration-name-title = Όνομα για νέα σχόλια
collaboration-save-name = Αποθήκευση ονόματος
collaboration-reset-os-name = Επαναφορά στο όνομα του OS
collaboration-reset-os-name-hint = Χρησιμοποιήστε ξανά το όνομα του λογαριασμού χρήστη αυτού του υπολογιστή
status-collaboration-name-os = Το όνομα είναι ξανά το όνομα λογαριασμού του OS
status-collaboration-name-saved = Το όνομα συνεργασίας αποθηκεύτηκε
collaboration-name-error-empty = Μη έγκυρο σχόλιο: ο συγγραφέας ενός σχολίου δεν μπορεί να είναι κενός
# { $max } is the raw Unicode-scalar limit from the core validation rule.
collaboration-name-error-too-long = Μη έγκυρο σχόλιο: ο συγγραφέας ενός σχολίου δεν μπορεί να υπερβαίνει τους { $max } χαρακτήρες
collaboration-name-error-control = Μη έγκυρο σχόλιο: ο συγγραφέας ενός σχολίου περιέχει έναν μη υποστηριζόμενο χαρακτήρα ελέγχου

# Shortcut settings. Action/category/context arguments are stable select keys.
# { $action } is a stable ShortcutAction key, never a translated label.
shortcut-action-name = { $action ->
    [undo] Αναίρεση
    [redo] Επανάληψη
    [copy-adjustments] Αντιγραφή προσαρμογών
    [paste-adjustments] Επικόλληση προσαρμογών
    [new-layer] Νέα στρώση
    [group-layers] Ομαδοποίηση στρώσεων
    [ungroup-layers] Κατάργηση ομαδοποίησης στρώσεων
    [duplicate-layer] Διπλότυπη στρώση
    [toggle-layer] Εμφάνιση ή απόκρυψη στρώσης
    [brush-size-down] Μείωση μεγέθους πινέλου
    [brush-size-up] Αύξηση μεγέθους πινέλου
    [previous-photo] Προηγούμενη φωτογραφία
    [next-photo] Επόμενη φωτογραφία
    [show-before] Εμφάνιση του πριν
    [toggle-compare] Σύγκριση πριν και μετά
    [toggle-filmstrip] Ταινία
    [toggle-mask-overlay] Επικάλυψη μάσκας
    [toggle-focus-points] Σημεία εστίασης
    [show-camera-jpeg] JPEG κάμερας
    [toggle-focus-mode] Λειτουργία εστίασης
    [toggle-second-window] Δεύτερο παράθυρο
    [tool-cursor] Εργαλείο δρομέα
    [tool-crop] Εργαλείο περικοπής
    [tool-brush] Εργαλείο πινέλου
    [tool-dodge-burn] Dodge and burn
    [tool-repair] Εργαλείο επισκευής
    [tool-grey] Επιλογή ουδέτερου γκρι
    [show-grid] Πλέγμα
    [show-loupe] Μεγεθυντικός φακός
    [compare-photos] Σύγκριση δύο φωτογραφιών
    [select-all] Επιλογή όλων των φωτογραφιών
    [open-photo] Άνοιγμα φωτογραφίας
    [rating-0] Αξιολόγηση: κανένα αστέρι
    [rating-1] Αξιολόγηση: 1 αστέρι
    [rating-2] Αξιολόγηση: 2 αστέρια
    [rating-3] Αξιολόγηση: 3 αστέρια
    [rating-4] Αξιολόγηση: 4 αστέρια
    [rating-5] Αξιολόγηση: 5 αστέρια
    [flag-pick] Σημαία: επιλογή
    [flag-reject] Σημαία: απόρριψη
    [flag-none] Σημαία: καμία
    [label-red] Ετικέτα: κόκκινο
    [label-orange] Ετικέτα: πορτοκαλί
    [label-yellow] Ετικέτα: κίτρινο
    [label-green] Ετικέτα: πράσινο
    [label-blue] Ετικέτα: μπλε
    [label-purple] Ετικέτα: μωβ
    [label-magenta] Ετικέτα: ματζέντα
    [capture] Λήψη φωτογραφίας με την κάμερα
    [delete] Διαγραφή (στρώσης, επισκευής ή φωτογραφίας)
    [cancel] Ακύρωση ή κλείσιμο
    [import] Εισαγωγή φωτογραφιών
    [export] Εξαγωγή φωτογραφιών
   *[settings] Ρυθμίσεις
}
# { $category } is a stable ShortcutCategory key, never a translated label.
shortcut-category-name = { $category ->
    [general] Γενικά
    [library] Βιβλιοθήκη
    [rating-flags-labels] Αξιολόγηση, σημαίες και ετικέτες
    [edit] Επεξεργασία
    [tools] Εργαλεία
    [layers] Στρώσεις
   *[view] Προβολή
}
# { $context } is a stable shortcut-context key.
shortcut-context = { $context ->
    [library] στη Βιβλιοθήκη
    [develop] στην Επεξεργασία
   *[everywhere] { "" }
}
shortcut-search = Αναζήτηση
shortcut-reset-all = Επαναφορά όλων
shortcut-export-hint = Αποθηκεύστε τις συντομεύσεις ως αρχείο για άλλον υπολογιστή
shortcut-same-key-hint = Το ίδιο πλήκτρο μπορεί να κάνει διαφορετικά πράγματα στη Βιβλιοθήκη και στην Επεξεργασία.
shortcut-nothing-found = Δεν βρέθηκε τίποτα
shortcut-press-key = Πατήστε ένα πλήκτρο…
shortcut-no-key = Κανένα πλήκτρο
shortcut-no-binding = Κανένα
shortcut-choose-key-hint = Κάντε κλικ για να επιλέξετε άλλο πλήκτρο
# { $names } is rendered on demand from neutral actions by complete list messages.
shortcut-conflict-also-used = Χρησιμοποιείται επίσης για { $names }
# { $binding } is a technical key token; { $names } is a freshly rendered list.
shortcut-conflict-description = Το { $binding } χρησιμοποιείται ήδη για { $names }.
# { $names } is rendered on demand from neutral actions by complete list messages.
shortcut-conflict-take-hint = Τότε δεν υπάρχει πλήκτρο για { $names }
# { $action } is the freshly rendered action label.
shortcut-conflict-take = Χρησιμοποιήστε το για “{ $action }”
shortcut-choose-another-key = Επιλέξτε άλλο πλήκτρο
# One quoted action name; { $name } is freshly rendered, not cached.
shortcut-list-one = “{ $name }”
# Two quoted action names; both values are freshly rendered, not cached.
shortcut-list-two = “{ $first }” και “{ $second }”
# A complete recursive list message; { $rest } is rendered on demand, not cached.
shortcut-list-many = “{ $first }” και { $rest }
shortcut-file-filter = Συντομεύσεις πληκτρολογίου
# { $path } is the raw export destination.
status-shortcuts-exported = Εξήχθησαν σε { $path }
error-shortcuts-export = Αποτυχία εξαγωγής των συντομεύσεων: { $technical-details }
status-shortcuts-imported = Εισήχθησαν οι συντομεύσεις
error-shortcuts-import = Αποτυχία εισαγωγής των συντομεύσεων: { $technical-details }

# Screen colors on the Settings Color page. Color-space names (sRGB, Display
# P3, Adobe RGB), ICC file names, physical screen names, and screen IDs are
# raw technical values and never translated. { $kind } is a stable app-side key.
settings-screen-colors-automatic = Αυτόματα
settings-screen-colors-hint = Τα χρώματα που μπορεί να εμφανίσει η οθόνη σας
settings-screen-colors-profile-button = Προφίλ…
settings-screen-colors-profile-hint = Χρησιμοποιήστε το προφίλ μιας βαθμονομημένης οθόνης (αρχείο ICC)
settings-screen-colors-each-screen = Κάθε οθόνη έχει τη δική της επιλογή. Για μια άλλη, μετακινήστε πρώτα εκεί το παράθυρο του Lumenark.
settings-screen-colors-note = { $kind ->
    [from-display-p3] Το macOS μετατρέπει τα χρώματα για καθεμία από τις οθόνες σας, οπότε δεν υπάρχει τίποτα να επιλέξετε. Τα λαμβάνει σε Display P3, που περιέχει περισσότερα χρώματα από το sRGB.
    [from-srgb-macos] Το macOS μετατρέπει τα χρώματα για καθεμία από τις οθόνες σας, οπότε δεν υπάρχει τίποτα να επιλέξετε.
    [from-srgb] Το HDR ή η αυτόματη διαχείριση χρώματος είναι ενεργά για αυτή την οθόνη, οπότε τα Windows μετατρέπουν τα χρώματα. Η δική σας επιλογή χρησιμοποιείται ξανά όταν και τα δύο είναι απενεργοποιημένα.
    [own-choice] Αυτή είναι η δική σας επιλογή, ό,τι κι αν έχει οριστεί στο σύστημα.
    [probably-from-srgb] Η επιφάνεια εργασίας σας μετατρέπει τα χρώματα για την οθόνη και αναμένει sRGB. Επιλέξτε κάτι άλλο μόνο αν γνωρίζετε ότι η δική σας δεν το κάνει.
    [no-profile] Δεν έχει οριστεί προφίλ χρώματος για αυτή την οθόνη στο σύστημα, οπότε χρησιμοποιείται το sRGB.
    [unusable] Το προφίλ χρώματος που έχει οριστεί στο σύστημα δεν μπορεί να χρησιμοποιηθεί, οπότε χρησιμοποιείται το sRGB.
   *[system-profile] Χρησιμοποιείται το προφίλ χρώματος που έχει οριστεί για αυτή την οθόνη στο σύστημα.
}

# High dynamic range of a window. "HDR", "nits", "DisplayHDR 600", and version
# numbers are technical tokens. { $kind } is a stable app-side key; { $peak }
# is the raw base-10 brightness in nits; { $headroom } is pre-rounded by the
# app to preserve the legacy display exactly.
screens-hdr-button-name = HDR
screens-hdr-show-highlights = Εμφάνιση φωτεινών σημείων πιο φωτεινών από το λευκό
screens-hdr-problem = { $kind ->
    [no-brighter] Αυτή η οθόνη δεν εμφανίζει τίποτα πιο φωτεινό από το λευκό.
    [off-windows] Αυτή η οθόνη δεν έχει HDR ή είναι απενεργοποιημένο στις ρυθμίσεις των Windows, στο Σύστημα > Οθόνη.
    [needs-wayland] Στο Linux αυτό απαιτεί μια επιφάνεια εργασίας με Wayland, για παράδειγμα GNOME 48 ή KDE Plasma 6.3 και νεότερα.
    [desktop-unsupported] Η επιφάνεια εργασίας σας δεν το υποστηρίζει. Απαιτεί GNOME 48 ή KDE Plasma 6.3 και νεότερα.
    [driver-too-old] Το HDR είναι απενεργοποιημένο για αυτή την οθόνη ή το πρόγραμμα οδήγησης της κάρτας γραφικών είναι πολύ παλιό. Απαιτεί Mesa 25.1 και νεότερα ή ένα πρόσφατο από την NVIDIA.
   *[off-system] Το HDR είναι απενεργοποιημένο στις ρυθμίσεις του συστήματος, στις Οθόνες, ή η οθόνη δεν διαθέτει.
}
screens-hdr-peak-label = Τα πιο φωτεινά σημεία της οθόνης
screens-hdr-peak-unknown = Άγνωστο
screens-hdr-peak-nits = { $peak } nits
screens-hdr-peak-hint = Η επιφάνεια εργασίας σας δεν το αναφέρει. Βρίσκεται στα τεχνικά δεδομένα της οθόνης, για παράδειγμα 600 για το DisplayHDR 600.
screens-hdr-headroom-note = Τα φωτεινά σημεία είναι έως και { $headroom } φορές πιο φωτεινά από το λευκό. Οι προεπισκοπήσεις εκτύπωσης, οι μικρογραφίες και τα αρχεία για απλές οθόνες δεν έχουν πιο φωτεινά σημεία.

# The color profile of a screen. { $technical-details } is the raw, untranslated
# diagnostic of the image or operating-system library.
error-screen-color-profile = Το προφίλ χρώματος της οθόνης δεν μπορεί να χρησιμοποιηθεί: { $technical-details }

# The screen of the second window. Screen names, connectors, and pixel sizes
# are raw values; the app owns only their presentation. { $screen } is the raw
# label of a screen, { $name } and { $connector } its raw name and connector,
# and { $width }/{ $height } raw pixel counts without locale grouping.
screens-second-screen-desktop = Εκεί που το τοποθετεί η επιφάνεια εργασίας
screens-second-screen-missing = { $screen }, μη συνδεδεμένη
screens-second-screen-label = { $name } ({ $connector })
screens-second-screen-size = { $screen }, { $width } × { $height }
screens-second-screen-hint = Το παράθυρο γεμίζει αυτή την οθόνη όταν ανοίγει
status-second-screen-disconnected = Η οθόνη του δεύτερου παραθύρου αποσυνδέθηκε

# The second window. The button label reuses library-second-window and the
# empty canvas reuses develop-no-photo-open. The product name in the titles is
# not translated; { $filename } is the raw file name of the open photo, and
# { $technical-details } a raw, untranslated diagnostic. The dash in the titles
# is an en dash with a space on each side, as before.
screens-second-window-button-hint = Εμφάνιση της φωτογραφίας σε ένα παράθυρο για άλλη οθόνη
screens-second-window-title-photo = { $filename } – Lumenark
screens-second-window-title-no-photo = Δεύτερο παράθυρο – Lumenark
error-second-window-update = Αποτυχία ενημέρωσης του δεύτερου παραθύρου: { $technical-details }
screens-second-window-full-screen-hint = Χωρίς πλαίσιο
screens-second-window-full-screen = Πλήρης οθόνη
screens-second-window-leave-full-screen = Έξοδος από την πλήρη οθόνη

# Pen pressure and the Settings Pen page. { $use } is a stable PressureUse
# key; the services crate keeps only its neutral English name, and the app
# maps the key to this message at its boundary. Device and tablet names stay
# raw.
pen-pressure-use = { $use ->
    [nothing] Τίποτα
    [size] Μέγεθος
    [strength] Ισχύς
   *[both] Μέγεθος και ισχύς
}
pen-pressure-use-hint = Τι αλλάζει όταν πατάτε την πένα πιο δυνατά. Οι ολοκληρωμένες πινελιές παραμένουν ως έχουν.
pen-settings-brush-title = Πινέλο
pen-settings-pressure-changes = Αλλαγές με την πίεση
pen-settings-feel = Αίσθηση
pen-settings-feel-soft = Μαλακή
pen-settings-feel-firm = Σταθερή
pen-settings-feel-hint = Πόσο δυνατά πρέπει να πατήσετε. Διπλό κλικ για το μέσο.
pen-settings-smallest-size = Μικρότερο μέγεθος
pen-settings-smallest-size-hint = Μέγεθος του πινέλου με πολύ ελαφριά πίεση
pen-settings-smallest-size-disabled = Η πίεση δεν αλλάζει το μέγεθος
pen-settings-smallest-strength = Μικρότερη ισχύς
pen-settings-smallest-strength-hint = Ισχύς του πινέλου με πολύ ελαφριά πίεση
pen-settings-smallest-strength-disabled = Η πίεση δεν αλλάζει την ισχύ
pen-settings-smooth-strokes = Ομαλές πινελιές
pen-settings-smooth-strokes-hint = Εξομαλύνει ένα τρεμάμενο χέρι. Η γραμμή ακολουθεί την πένα αργότερα.
pen-settings-try-title = Δοκιμάστε την πένα
pen-settings-second-window-title = Δεύτερο παράθυρο
pen-settings-touch-title = Αφή
pen-settings-fingers-move = Τα δάχτυλα μετακινούν και μεγεθύνουν τη φωτογραφία
pen-settings-fingers-move-hint = Διαφορετικά, ζωγραφίζουν. Η παλάμη αγνοείται όσο χρησιμοποιείται μια πένα.
pen-settings-found-tablets-title = Βρέθηκαν tablet
pen-settings-tablet-keys-title = Πλήκτρα και ροδέλα του tablet

# The tablets and the current pen state. { $platform } is a stable key:
# windows, macos, or other. Device names are raw. { $capabilities } is a
# stable key of the reported capability set, in the fixed order pressure,
# tilt, eraser. { $button } is a stable PenButton key. The held-button
# messages are complete, so Rust never joins translated fragments; there are
# at most three buttons.
pen-no-tablets-help = { $platform ->
    [windows] Δεν βρέθηκαν tablet. Οι πένες λειτουργούν όπως το ποντίκι στα Windows· η πίεση απαιτεί το "Windows Ink" στο πρόγραμμα οδήγησης του tablet.
    [macos] Δεν βρέθηκαν tablet. Στο macOS, το Lumenark δεν μπορεί να διαβάσει πένες ακόμα· λειτουργούν όπως το ποντίκι.
   *[other] Δεν βρέθηκαν tablet. Στο Wayland, η επιφάνεια εργασίας πρέπει να υποστηρίζει το πρωτόκολλο του tablet. Στο X11, οι πένες λειτουργούν όπως το ποντίκι. Αν η επιφάνεια εργασίας δεν εμφανίζει tablet στις ρυθμίσεις της, το πρόγραμμα οδήγησης μπορεί να παρουσιάζει την πένα ως ποντίκι.
}
pen-device-capabilities = { $capabilities ->
    [none] δεν αναφέρθηκαν δυνατότητες
    [pressure] πίεση
    [tilt] κλίση
    [eraser] γόμα
    [pressure-tilt] πίεση, κλίση
    [pressure-eraser] πίεση, γόμα
    [tilt-eraser] κλίση, γόμα
   *[pressure-tilt-eraser] πίεση, κλίση, γόμα
}
pen-now-label = Πένα τώρα:
pen-now-away = μακριά
pen-now-tip = μύτη
pen-now-eraser = γόμα
pen-button-name = { $button ->
    [tip] Μύτη
    [lower] Κάτω πλήκτρο
   *[upper] Πάνω πλήκτρο
}
pen-now-buttons-one = ({ $first })
pen-now-buttons-two = ({ $first }, { $second })
pen-now-buttons-three = ({ $first }, { $second }, { $third })

# The field to try the pen. { $percent } is pre-formatted in Rust to preserve
# the legacy display exactly, without locale grouping. { $platform } is a
# stable key: windows, macos, or other.
pen-trial-draw-here = Σχεδιάστε εδώ. Δεν αλλάζει καμία φωτογραφία.
pen-trial-clear = Εκκαθάριση
pen-trial-pressure = Πίεση { $percent } %
pen-trial-no-pressure = Δεν βρέθηκε πίεση
pen-no-pressure-help = { $platform ->
    [windows] Αυτό ήταν ένα ποντίκι ή μια πένα χωρίς πίεση. Για μια πένα, ενεργοποιήστε το "Windows Ink" στις ρυθμίσεις του προγράμματος οδήγησης του tablet.
    [macos] Στο macOS, το Lumenark δεν μπορεί να διαβάσει ακόμα την πίεση των πενών.
   *[other] Αυτό ήταν ένα ποντίκι ή μια πένα χωρίς πίεση. Το Lumenark διαβάζει την πίεση στο Wayland, όχι ακόμα στο X11. Αν η επιφάνεια εργασίας δεν εμφανίζει tablet στις ρυθμίσεις της, το πρόγραμμα οδήγησης μπορεί να παρουσιάζει την πένα ως ποντίκι.
}

# The tablet toolbar of the second window. { $tools } is a stable TabletTools
# key. The repair, undo, redo, and full-screen hints reuse
# develop-tool-repair-help, library-undo, library-redo, and
# screens-second-window-full-screen (same concept and exact English).
pen-tablet-tools = { $tools ->
    [with-pen] Όταν χρησιμοποιείται μια πένα εκεί
    [always] Πάντα
   *[never] Ποτέ
}
pen-tablet-move-photo-hint = Μετακίνηση της φωτογραφίας
pen-tablet-brush-hint = Ζωγραφίστε τη μάσκα της στρώσης
pen-tablet-erase-hint = Σβήσιμο από τη μάσκα
pen-tablet-slider-size = Μέγεθος
pen-tablet-slider-strength = Ισχύς
pen-tablet-mask-hint = Χρωματίστε τη μάσκα του επιλεγμένου επιπέδου κόκκινη

# The second-window settings on the Pen page. Screen names stay raw.
pen-second-window-description = Εμφανίζει την ίδια φωτογραφία, για ένα tablet με οθόνη ή οποιοδήποτε άλλο. Η επιφάνεια εργασίας πρέπει να επεκτείνει την κύρια οθόνη, όχι να την καθρεφτίζει.
pen-second-window-screen = Οθόνη
pen-second-window-tools = Εργαλεία
pen-second-window-tools-hint = Πινέλο, γόμα και επισκευή στο δεύτερο παράθυρο
pen-second-window-side-label = Πλευρά των εργαλείων
pen-second-window-side-left = Αριστερά
pen-second-window-side-right = Δεξιά
pen-second-window-open-with-app = Ανοίξτε το με την εφαρμογή, αν η οθόνη είναι συνδεδεμένη
pen-second-window-open-with-app-disabled = Επιλέξτε πρώτα μια οθόνη
pen-second-window-show-pen = Εμφάνιση της πένας και στο κύριο παράθυρο
pen-second-window-main-follows = Το κύριο παράθυρο δείχνει το ίδιο μέρος της φωτογραφίας
pen-second-window-main-follows-hint = Η μεγέθυνση και η μετακίνηση στο δεύτερο παράθυρο κάνουν το ίδιο και στο κύριο
pen-second-window-close = Κλείσιμο του δεύτερου παραθύρου
pen-second-window-open = Άνοιγμα του δεύτερου παραθύρου

# The keys and dials of a tablet. Tablet names are raw and stay the
# serialization keys; only their display labels are app-owned. { $use } is a
# stable DialUse key. { $platform } is a stable key: linux or other. { $kind }
# is a stable DialKind key: dial, ring, or strip. { $number } is pre-formatted
# in Rust to preserve the legacy display exactly.
pen-dial-use = { $use ->
    [nothing] Τίποτα
    [brush-size] Μέγεθος πινέλου
    [brush-strength] Ισχύς πινέλου
    [zoom] Μεγέθυνση
    [photos] Επόμενη και προηγούμενη φωτογραφία
   *[history] Επανάληψη και αναίρεση
}
pen-no-keys-help = { $platform ->
    [linux] Η επιφάνεια εργασίας δεν αναφέρει πλήκτρα ή ροδέλα. Το κάνει στο Wayland για tablet που γνωρίζει, εφόσον δεν έχουν άλλη χρήση στις ρυθμίσεις της. Αν ένα πρόγραμμα οδήγησης στέλνει συντομεύσεις πληκτρολογίου για αυτά, επιλέξτε τις στο πρόγραμμα οδήγησης και αναζητήστε τις ή αλλάξτε τις εδώ:
   *[other] Σε αυτό το σύστημα, το πρόγραμμα οδήγησης του tablet στέλνει συντομεύσεις πληκτρολογίου για τα πλήκτρα και τη ροδέλα του. Επιλέξτε τις στο πρόγραμμα οδήγησης και αναζητήστε τις ή αλλάξτε τις εδώ:
}
pen-tablet-keys-shortcuts-button = Συντομεύσεις…
pen-tablet-keys-hint = Πατήστε ένα πλήκτρο ή γυρίστε τη ροδέλα για να το βρείτε εδώ. Εν τω μεταξύ, δεν κάνουν τίποτα άλλο.
pen-tablet-fallback-name = Tablet
pen-dial-kind-name = { $kind ->
    [dial] Ροδέλα
    [ring] Δακτύλιος
   *[strip] Λωρίδα
}
pen-dial-kind-name-numbered = { $kind ->
    [dial] Ροδέλα { $number }
    [ring] Δακτύλιος { $number }
   *[strip] Λωρίδα { $number }
}
pen-key-name = Πλήκτρο { $number }
pen-key-action-nothing = Τίποτα

# AI capabilities and provider settings. Display keys are stable app-side
# values and are deliberately different from routing/serde keys. Product names,
# endpoints, model names, and provider origins remain raw values.
ai-capability-name = { $capability ->
    [denoise] Αφαίρεση θορύβου
    [sharpen] Όξυνση
    [super-resolution] Υπερανάλυση
    [subject-masking] Μάσκωση θέματος
    [sky-masking] Μάσκωση ουρανού
    [background-masking] Μάσκωση φόντου
    [auto-tagging] Αυτόματη ετικετοποίηση
    [culling-assist] Βοήθεια επιλογής
    [content-aware-remove] Αφαίρεση με επίγνωση περιεχομένου
    [natural-language-edit] Επεξεργασία φυσικής γλώσσας
   *[other] { $capability }
}
ai-feature-suggest-keywords = Πρόταση λέξεων-κλειδιών
ai-provider-choice = { $provider ->
    [ollama-local] Με το Ollama
    [mistral-cloud] Με το Mistral AI ☁
    [claude-cloud] Με το Anthropic Claude ☁
    [openai-compatible] Με άλλον διακομιστή (συμβατό με OpenAI) ☁
   *[other] { $provider }
}
ai-provider-off = Ανενεργό
ai-settings-empty-hint = Οι προτεινόμενες λέξεις-κλειδιά προστίθενται με το “Πρόταση λέξεων-κλειδιών” στη Βιβλιοθήκη.
ai-introduction-ollama = Το Ollama είναι μια δωρεάν εφαρμογή που εκτελεί μοντέλα AI στον υπολογιστή σας. Εγκαταστήστε το από το ollama.com και μετά ένα μοντέλο που μπορεί να δει φωτογραφίες, όπως το llava.
ai-introduction-mistral = Χρειάζεστε έναν λογαριασμό στο Mistral AI, μια εταιρεία στη Γαλλία, και ένα κλειδί API από το console.mistral.ai. Το Mistral AI μπορεί να σας χρεώσει για κάθε φωτογραφία.
ai-introduction-anthropic = Χρειάζεστε έναν λογαριασμό στην Anthropic, μια εταιρεία στις ΗΠΑ, και ένα κλειδί API από το platform.claude.com. Η Anthropic σας χρεώνει για κάθε φωτογραφία. Το μοντέλο claude-haiku-5-5 κοστίζει πολύ λιγότερο από το προεπιλεγμένο.
ai-introduction-openai-compatible = OpenAI και πολλοί άλλοι πάροχοι, αλλά και προγράμματα για τον δικό σας υπολογιστή, όπως το LM Studio. Οι περισσότεροι πάροχοι χρειάζονται ένα κλειδί API και σας χρεώνουν για κάθε φωτογραφία.
ai-settings-address = Διεύθυνση
ai-settings-model = Μοντέλο
ai-settings-endpoint-hint = Όπως https://api.openai.com/v1
ai-settings-model-hint = Ένα μοντέλο που μπορεί να δει φωτογραφίες
ai-permission-local = Οι φωτογραφίες παραμένουν σε αυτόν τον υπολογιστή.
ai-permission-remote = ☁ Οι φωτογραφίες αποστέλλονται στο { $server }
ai-permission-explanation = Μόνο όταν ζητάτε λέξεις-κλειδιά ή έναν βοηθό που επιτρέπετε παρακάτω. Πρόκειται για μειωμένα αντίγραφα χωρίς τοποθεσία και άλλα μεταδεδομένα. Ο πάροχος αποφασίζει πόσο καιρό τα διατηρεί.
ai-permission-allow = Επιτρέψτε την αποστολή φωτογραφιών εκεί
ai-permission-assistants = Οι βοηθοί μπορούν επίσης να στέλνουν φωτογραφίες εκεί
ai-permission-assistants-hint = Για βοηθούς που συνδέσατε στην ενότητα Βοηθοί. Αυτοί επιλέγουν τις φωτογραφίες και ο πάροχος μπορεί να σας χρεώσει για κάθε μία
ai-api-key-label = Κλειδί API
ai-api-key-temporary = ✔ Διατηρείται μέχρι να κλείσετε το Lumenark
ai-api-key-keychain = ✔ Στην αλυσίδα κλειδιών αυτού του υπολογιστή
ai-api-key-remove = Αφαίρεση κλειδιού
ai-api-key-save = Αποθήκευση κλειδιού
ai-check-connection = Έλεγχος σύνδεσης
ai-check-no-photo-hint = Δεν στέλνει φωτογραφία
# Complete health presentation. App-owned health prose is selected by stable
# keys; raw fallback diagnostics, model names, statuses, and installed-model
# lists remain named raw values. The healthy branch owns the check and space.
ai-check-health = { $works-kind ->
    [healthy] { "✔ " }
   *[unavailable] { "" }
}{ $health-kind ->
    [ready] Έτοιμο για χρήση με το μοντέλο { $model }
    [reachable-unknown] Το { $provider } είναι προσβάσιμο, αλλά δεν αναφέρει αν διαθέτει το { $model }
    [model-missing] Το { $provider } δεν διαθέτει το μοντέλο { $model }
    [model-cannot-see] Το μοντέλο { $model } δεν μπορεί να δει φωτογραφίες
    [ollama-status] Το Ollama επέστρεψε την κατάσταση { $status }
    [ollama-missing] Το Ollama δεν διαθέτει το μοντέλο { $model }. Εγκαταστήστε το με: ollama pull { $model }{"\u000A"}Εγκατεστημένα μοντέλα: { $installed-kind ->
        [none] κανένα
       *[present] { $installed }
    }
   *[raw] { $technical-details }
}
ai-choose-provider-first = Επιλέξτε πρώτα στις ρυθμίσεις πώς θα προτείνονται οι λέξεις-κλειδιά
ai-allow-photos-first = Επιτρέψτε πρώτα στις ρυθμίσεις την αποστολή φωτογραφιών στον πάροχο
ai-no-catalog-open = Δεν είναι ανοιχτός κανένας κατάλογος
# The problem is rendered from its own stable source on every rebuild.
ai-keywords-provider-error = Δεν είναι δυνατή η πρόταση λέξεων-κλειδιών: { $problem-kind ->
    [none] { "" }
   *[present] { $problem }
}
ai-key-remove-failed = Το κλειδί API δεν μπόρεσε να διαγραφεί από την αλυσίδα κλειδιών: { $kind ->
    [missing] Το κλειδί API δεν υπάρχει σε αυτόν τον υπολογιστή. Εισαγάγετε το ξανά στις ρυθμίσεις
    [locked] Η αλυσίδα κλειδιών αυτού του υπολογιστή είναι κλειδωμένη ή μη διαθέσιμη
    [not-working] Η αλυσίδα κλειδιών αυτού του υπολογιστή δεν λειτουργεί
   *[raw] { $technical-details }
}
# Stable app-owned configuration and keychain failures.
ai-config-enter-address = Εισαγάγετε πρώτα τη διεύθυνση
ai-config-invalid-address = Αυτό δεν είναι μια διεύθυνση
ai-config-invalid-endpoint = Το { $endpoint } δεν είναι μια διεύθυνση
ai-config-enter-model = Εισαγάγετε το όνομα ενός μοντέλου που μπορεί να δει φωτογραφίες
ai-config-invalid-model = Αυτό δεν είναι το όνομα ενός μοντέλου
ai-config-enter-api-key = Εισαγάγετε πρώτα το κλειδί API σας
ai-config-insecure-api-key-address = Η διεύθυνση πρέπει να ξεκινά με https://, γιατί αλλιώς άλλοι θα μπορούσαν να διαβάσουν το κλειδί API
ai-config-invalid-api-key-characters = Το κλειδί API περιέχει μη έγκυρους χαρακτήρες
ai-config-provider-not-set-up = Ο πάροχος { $provider } δεν έχει ρυθμιστεί
ai-keychain-missing = Το κλειδί API δεν υπάρχει σε αυτόν τον υπολογιστή. Εισαγάγετε το ξανά στις ρυθμίσεις
ai-keychain-locked = Η αλυσίδα κλειδιών αυτού του υπολογιστή είναι κλειδωμένη ή μη διαθέσιμη
ai-keychain-not-working = Η αλυσίδα κλειδιών αυτού του υπολογιστή δεν λειτουργεί
ai-keychain-raw = { $technical-details }
ai-error-no-photo = Δεν υπάρχει φωτογραφία
# Complete hosted/Ollama operation errors. App-owned wrappers are selected by
# stable operation keys. Provider/reqwest payloads stay raw technical details;
# optional-detail punctuation and all other wording belong to this message.
ai-operation-error = { $kind ->
    [timeout] Το { $server } δεν απάντησε έγκαιρα
    [unreachable] Το { $server } δεν είναι προσβάσιμο. Ελέγξτε τη διεύθυνση και τη σύνδεση στο διαδίκτυο
    [too-much-data] Το { $server } έστειλε πάρα πολλά δεδομένα
    [no-usable-answer] Το { $provider } δεν έστειλε μια χρησιμοποιήσιμη απάντηση
    [declined] Το { $provider } αρνήθηκε αυτή τη φωτογραφία
    [key-required] Το { $provider } χρειάζεται ένα κλειδί API. Εισαγάγετε το στις ρυθμίσεις
    [key-rejected] Το { $provider } δεν δέχεται το κλειδί API. Ελέγξτε το στις ρυθμίσεις
    [no-credit] Ο λογαριασμός σας στο { $provider } δεν έχει υπόλοιπο{ $detail-kind ->
        [none] { "" }
       *[present] { ": " }{ $technical-details }
    }
    [not-allowed] Το { $provider } δεν το επιτρέπει αυτό με το κλειδί API σας{ $detail-kind ->
        [none] { "" }
       *[present] { ": " }{ $technical-details }
    }
    [model-or-address-wrong] Το { $provider } δεν διαθέτει το μοντέλο { $model } ή η διεύθυνση είναι λανθασμένη{ $detail-kind ->
        [none] { "" }
       *[present] { ": " }{ $technical-details }
    }
    [too-many-requests] Το { $provider } δέχτηκε πάρα πολλά αιτήματα ή το υπόλοιπό σας εξαντλήθηκε{ $detail-kind ->
        [none] { "" }
       *[present] { ": " }{ $technical-details }
    }
    [moved] Το { $provider } μεταφέρθηκε. Εισαγάγετε τη νέα του διεύθυνση στις ρυθμίσεις
    [server-problem] { $provider } αντιμετωπίζει πρόβλημα αυτή τη στιγμή ({ $status }){ $detail-kind ->
        [none] { "" }
       *[present] { ": " }{ $technical-details }
    }
    [rejected-photo] { $provider } απέρριψε τη φωτογραφία ({ $status }){ $detail-kind ->
        [none] { "" }
       *[present] { ": " }{ $technical-details }
    }
    [ollama-health-unreachable] Δεν είναι δυνατή η σύνδεση με το Ollama στη διεύθυνση { $endpoint }. Εγκαταστήστε το από το ollama.com και ξεκινήστε το
    [ollama-health-invalid-response] Μη έγκυρη απόκριση από το Ollama: { $technical-details }
    [ollama-generate-unreachable] Αποτυχία σύνδεσης με το Ollama στη διεύθυνση { $endpoint }: { $technical-details }. Εκτελείται το `ollama serve`;
    [ollama-model-missing] Σφάλμα Ollama { $status }: { $technical-details }
    [ollama-provider-status] Σφάλμα Ollama { $status }: { $technical-details }
    [ollama-invalid-json] Μη έγκυρο JSON από το Ollama: { $technical-details }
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
ai-error-unsupported-capability = ο πάροχος '{ $provider }' δεν υποστηρίζει τη δυνατότητα { $capability ->
    [denoise] Αφαίρεση θορύβου
    [sharpen] Όξυνση
    [super-resolution] Υπερανάλυση
    [subject-masking] Μάσκα θέματος
    [sky-masking] Μάσκα ουρανού
    [background-masking] Μάσκα φόντου
    [auto-tagging] Αυτόματη προσθήκη ετικετών
    [culling-assist] Βοήθεια επιλογής
    [content-aware-remove] Αφαίρεση με επίγνωση περιεχομένου
    [natural-language-edit] Επεξεργασία με φυσική γλώσσα
   *[other] { $capability }
}
ai-error-no-keywords = Η απάντηση δεν έχει λέξεις-κλειδιά
ai-error-cancelled = η λειτουργία ακυρώθηκε
ai-error-no-provider = δεν έχει ανατεθεί πάροχος για τη δυνατότητα { $capability ->
    [denoise] Αφαίρεση θορύβου
    [sharpen] Όξυνση
    [super-resolution] Υπερανάλυση
    [subject-masking] Μάσκα θέματος
    [sky-masking] Μάσκα ουρανού
    [background-masking] Μάσκα φόντου
    [auto-tagging] Αυτόματη προσθήκη ετικετών
    [culling-assist] Βοήθεια επιλογής
    [content-aware-remove] Αφαίρεση με επίγνωση περιεχομένου
    [natural-language-edit] Επεξεργασία με φυσική γλώσσα
   *[other] { $capability }
}

# AI auto-tagging. The summary is one complete message: Rust supplies stable
# presence keys and numeric operands, never translated fragments or punctuation.
ai-keyword-wait = Περιμένετε τις άλλες φωτογραφίες ή σταματήστε την αναζήτηση για λέξεις-κλειδιά
ai-keyword-start = Αναζήτηση για λέξεις-κλειδιά για { $count ->
    [one] { $count } φωτογραφία
   *[other] { $count } φωτογραφίες
} με τον πάροχο { $provider }…
ai-tag-summary = { $tagged-kind ->
    [zero] Δεν προστέθηκαν λέξεις-κλειδιά
   *[nonzero] Προστέθηκαν λέξεις-κλειδιά σε { $tagged ->
        [one] { $tagged } φωτογραφία
       *[other] { $tagged } φωτογραφίες
    }
}{ $stopped-kind ->
    [stopped] , και σταμάτησε πριν ολοκληρωθούν οι { $total }
   *[running] { "" }
}{ $problem-kind ->
    [none] { "" }
   *[present] . { $failed ->
        [one] Απέτυχε { $failed } φωτογραφία
       *[other] Απέτυχαν { $failed } φωτογραφίες
    }: { $problem }
}
ai-keyword-progress-hint = Αναζήτηση για λέξεις-κλειδιά με τον πάροχο { $provider }
ai-keyword-progress-count = { $done } από { $total }
ai-keyword-cloud-provider = ☁ { $provider }
ai-keyword-cloud-hint = Οι φωτογραφίες αποστέλλονται στον διακομιστή { $server }

# The assistant audit-log window. Known tool and outcome keys are app-owned;
# unknown tool names and detail payloads stay raw MCP/audit contract data.
assistant-log-window-title = Αλλαγές από βοηθούς
assistant-log-description = Τι έκαναν οι βοηθοί σε αυτή τη συλλογή, με τα πιο πρόσφατα πρώτα. Οι επεξεργασίες μιας φωτογραφίας μπορούν να αναιρεθούν στο Develop.
assistant-log-read-error = Αποτυχία ανάγνωσης των αλλαγών: { $technical-details }
assistant-log-empty = Οι βοηθοί δεν έχουν αλλάξει τίποτα ακόμα
assistant-log-only-last = Εμφανίζονται μόνο τα τελευταία { $count }.
assistant-log-title = { $tool ->
    [rating] Αξιολόγηση
    [color-label] Έγχρωμη ετικέτα
    [flag] Σημαία
    [keywords] Λέξεις-κλειδιά
    [new-folder] Νέος φάκελος
    [custom-fields] Προσαρμοσμένα πεδία
    [preset] Προρύθμιση
    [new-layer] Νέο επίπεδο
    [layer] Επίπεδο
    [import-started] Η εισαγωγή ξεκίνησε
    [import-stopped] Η εισαγωγή σταμάτησε
    [import-ended] Η εισαγωγή ολοκληρώθηκε
    [asked-for-keywords] Ζήτησε λέξεις-κλειδιά
    [ai-keywords] Λέξεις-κλειδιά AI
    [ai-denoise] Αφαίρεση θορύβου AI
    [server-settings] Ρυθμίσεις του διακομιστή
   *[other] { $tool }
}
assistant-log-title-value = { $tool ->
    [rating] Αξιολόγηση: { $value }
    [color-label] Έγχρωμη ετικέτα: { $value }
    [flag] Σημαία: { $value }
    [keywords] Λέξεις-κλειδιά: { $value }
    [new-folder] Νέος φάκελος: { $value }
    [preset] Προρύθμιση: { $value }
    [new-layer] Νέο επίπεδο: { $value }
    [layer] Επίπεδο: { $value }
    [import-started] Η εισαγωγή ξεκίνησε: { $value }
    [import-ended] Η εισαγωγή ολοκληρώθηκε: { $value }
    [asked-for-keywords] Ζήτησε λέξεις-κλειδιά: { $value }
    [ai-keywords] Λέξεις-κλειδιά AI: { $value }
    [ai-denoise] Αφαίρεση θορύβου AI: { $value }
   *[other] { $tool }: { $value }
}
assistant-log-outcome = { $outcome ->
    [started] Δεν ολοκληρώθηκε ακόμα
    [partial] Λειτούργησε μόνο ένα μέρος της
    [error] Απέτυχε
    [rejected] Απορρίφθηκε, δεν άλλαξε τίποτα
    [unknown] Διακόπηκε, μπορεί να έχει αλλάξει κάτι
   *[other] { $outcome }
}
assistant-log-photos-more = { $count ->
    [one] { $count } φωτογραφία ή περισσότερες
   *[other] { $count } φωτογραφίες ή περισσότερες
}
assistant-log-show = Εμφάνιση
assistant-log-show-hint = Επιλέξτε αυτές τις φωτογραφίες στο Library
assistant-log-disabled-import = Ολοκληρώστε πρώτα την εισαγωγή ή τη σύγκριση
assistant-log-disabled-missing = Η συλλογή δεν έχει αυτές τις φωτογραφίες πια
assistant-log-no-photos = Καμία φωτογραφία
assistant-log-details = { $tool}{ "\u000A" }{ $detail }

# Lumenark Hub settings, connection, setup, and recovery. Raw server addresses,
# versions, computer names, dates, codes, and unstructured diagnostics stay raw
# named values. Stable select keys are app-side values, never English text.
hub-settings-title = Lumenark Hub
hub-settings-description = Ένας διακομιστής που τον διαχειρίζεστε εσείς ή κάποιος που γνωρίζετε, για γκαλερί και κοινόχρηστα έργα. Το Lumenark λειτουργεί πλήρως και χωρίς αυτόν.
hub-settings-toggle = Χρήση Lumenark Hub
hub-status-waiting = Αναμονή για το Hub…
hub-field-server = Διακομιστής
hub-field-port = Θύρα
hub-address-https-hint = Το Lumenark συνδέεται με HTTPS. Αφήστε τη θύρα κενή αν δεν τη γνωρίζετε.
hub-button-connect = Σύνδεση
hub-setup-found = ✔ Βρέθηκε Hub { $version }. Πώς θέλετε να συνδέσετε αυτόν τον υπολογιστή;
hub-setup-kind-first = Το Hub είναι νέο
hub-setup-kind-add = Έχω άλλον υπολογιστή
hub-setup-kind-join = Με προσκάλεσαν
hub-setup-kind-recover = Έχασα τους υπολογιστές μου
hub-setup-desc-first = Αυτός γίνεται ο πρώτος υπολογιστής του Hub. Θα λάβετε έναν κωδικό ανάκτησης που πρέπει να φυλάξετε σε ασφαλές μέρος.
hub-setup-desc-add = Ανοίξτε αυτή τη σελίδα σε έναν υπολογιστή που είναι ήδη συνδεδεμένος, επιλέξτε «Προσθήκη υπολογιστή» και εισαγάγετε εδώ τον κωδικό. Αυτός ο υπολογιστής αποκτά τότε όλα τα δικαιώματά σας.
hub-setup-desc-join = Εισαγάγετε τον κωδικό που σας έδωσε κάποιος για το έργο του. Οι κωδικοί λειτουργούν μία φορά και για 15 λεπτά.
hub-setup-desc-recover = Εισαγάγετε τον κωδικό ανάκτησης. Όλοι οι άλλοι υπολογιστές σας χάνουν την πρόσβασή τους. Ο κωδικός λειτουργεί μόνο μία φορά και θα λάβετε νέον.
hub-field-recovery-code = Κωδικός ανάκτησης
hub-field-code = Κωδικός
hub-field-computer-name = Όνομα αυτού του υπολογιστή
hub-field-your-name = Το όνομά σας
hub-field-your-name-hint = Το βλέπουν οι άλλοι
hub-button-set-up = Ρύθμιση του Hub
hub-button-connect-computer = Σύνδεση αυτού του υπολογιστή
hub-button-join-project = Συμμετοχή στο έργο
hub-button-recover = Ανάκτηση πρόσβασης
hub-connected-server = Διακομιστής: { $server }
hub-button-change-server = Αλλαγή…
hub-status-connected = ✔ Συνδεδεμένο, έκδοση { $version }
hub-guest-description = Αυτό το Hub ανήκει σε κάποιον άλλον. Μπορείτε να συμμετέχετε στα έργα του, αλλά όχι να μοιραστείτε τα δικά σας ή να δημοσιεύσετε γκαλερί.
hub-computers-guest = Οι υπολογιστές σας με πρόσβαση:
hub-computers-owner = Υπολογιστές με πρόσβαση:
hub-computer-since = από { $date }
hub-computer-this = Αυτός ο υπολογιστής
hub-warning-lost-code = Δεν έχετε κωδικό ανάκτησης που να λειτουργεί, επειδή χάθηκε η απάντηση του Hub με αυτόν. Δημιουργήστε νέον, ώστε να μη χάσετε την πρόσβασή σας.
hub-button-add-computer = Προσθήκη υπολογιστή
hub-button-add-computer-hint = Για άλλο άτομο, μοιραστείτε ένα έργο και προσκαλέστε το εκεί
hub-button-new-recovery-code = Νέος κωδικός ανάκτησης…
hub-button-new-recovery-code-hint = Αν δεν τον βρίσκετε ή τον έχει δει κάποιος άλλος
hub-button-disconnect = Αποσύνδεση αυτού του υπολογιστή
hub-button-disconnect-local = Αποσύνδεση χωρίς ενημέρωση του Hub
hub-button-disconnect-local-hint = Διαγράφει το κλειδί από αυτόν τον υπολογιστή. Το Hub εξακολουθεί να τον εμφανίζει στη λίστα μέχρι να τον αφαιρέσετε από άλλον.
hub-pairing-code-label = Εισαγάγετε αυτόν τον κωδικό στον άλλο υπολογιστή:
hub-pairing-code-expiry = Λειτουργεί μία φορά και για ακόμη { $minutes } λεπτά.
hub-pairing-code-warning = Μόνο για τους δικούς σας υπολογιστές: όποιος έχει αυτόν τον κωδικό αποκτά όλα τα δικαιώματά σας.
hub-question-remove-title = Αφαίρεση του «{ $name }";
hub-question-remove-text = Χάνει αμέσως την πρόσβασή του στο Hub. Οι φωτογραφίες και οι επεξεργασίες του παραμένουν σε αυτόν.
hub-question-disconnect-title = Αποσύνδεση αυτού του υπολογιστή;
# The only-kind select owns the conditional sentence and its leading space.
hub-question-disconnect-text = Αυτός ο υπολογιστής χάνει την πρόσβασή του στο Hub. Οι φωτογραφίες και οι επεξεργασίες σας παραμένουν εδώ.{ $only-kind ->
    [only] { " " }Είναι ο μόνος υπολογιστής με πρόσβαση, οπότε μπορείτε να επανέλθετε μόνο με τον κωδικό ανάκτησης.
   *[other] { "" }
}
hub-question-change-server-title = Αλλαγή του διακομιστή;
hub-question-change-server-text = Ένας άλλος διακομιστής χρειάζεται τη δική του ρύθμιση και τα κοινόχρηστα έργα σταματούν τον συγχρονισμό. Αυτός ο υπολογιστής διατηρεί την πρόσβασή του στον τρέχοντα. Αν δεν το θέλετε αυτό, αποσυνδέστε τον πρώτα.
hub-question-new-recovery-code-title = Δημιουργία νέου κωδικού ανάκτησης;
hub-question-new-recovery-code-text = Ο τρέχων κωδικός σταματά να λειτουργεί αμέσως. Όλοι οι υπολογιστές διατηρούν την πρόσβασή τους.
hub-button-disconnect-confirm = Αποσύνδεση
hub-button-create-confirm = Δημιουργία
hub-recovery-code-title = Αποθηκεύστε τον κωδικό ανάκτησης
hub-recovery-code-description = Αν χάσετε ποτέ όλους τους υπολογιστές σας, αυτός ο κωδικός είναι ο μόνος τρόπος επιστροφής στο Hub σας. Οι προηγούμενοι δεν λειτουργούν πια. Δεν εμφανίζεται ξανά και το Lumenark δεν τον αποθηκεύει.
hub-recovery-code-saved-toggle = Αποθήκευσα τον κωδικό σε ασφαλές μέρος
hub-button-done = Τέλος
hub-status-disconnected = Αυτός ο υπολογιστής είναι αποσυνδεδεμένος από το Hub
hub-status-disconnected-removal = Αποσυνδέθηκε. Αφαιρέστε αυτόν τον υπολογιστή και από τη λίστα σε άλλον.
hub-status-connected-success = Αυτός ο υπολογιστής είναι συνδεδεμένος στο Hub
# Problem wrappers. The inner problem is rendered fresh from its own stable
# source on every display, never cached as a prelocalized fragment.
hub-problem-uncertain-setup = { $problem }. Μπορεί να λειτούργησε πάντως, οπότε δοκιμάστε ξανά
hub-problem-name-not-saved = Το Hub δεν έλαβε το όνομά σας. Αποθηκεύστε το ξανά. { $problem }
hub-problem-key-refused-access-lost = Το Hub δεν δέχεται πια το κλειδί αυτού του υπολογιστή. Συνδέστε τον ξανά. Οι φωτογραφίες και οι επεξεργασίες σας είναι ακόμα εδώ

# Structured HubError variants mapped at the app boundary. String payloads are
# classified by their production origin, never by matching English display
# text. Raw payloads stay technical details.
# kind is a stable AddressProblem key; server and host are raw values.
hub-error-address = { $kind ->
    [empty] Εισαγάγετε τη διεύθυνση του διακομιστή
    [invalid] Το «{ $server }» δεν είναι διεύθυνση διακομιστή
    [has-credentials] Η διεύθυνση δεν πρέπει να περιέχει όνομα χρήστη ή κωδικό πρόσβασης
    [has-extra] Εισαγάγετε μόνο τον διακομιστή, όπως { $host }, χωρίς ό,τι ακολουθεί
    [needs-https] Το Lumenark συνδέεται μόνο με HTTPS, επειδή διαφορετικά άλλοι στο δίκτυο θα μπορούσαν να διαβάσουν το κλειδί. Το Hub χρειάζεται πιστοποιητικό
    [invalid-port] Η θύρα πρέπει να είναι από 1 έως 65535
   *[other] { $kind }
}
# kind is a stable ConnectionProblem key; server is the raw origin.
hub-error-connection = { $kind ->
    [disconnected] Τερματίστηκε η σύνδεση με { $server }
    [certificate] Αυτός ο υπολογιστής δεν εμπιστεύεται το πιστοποιητικό του { $server }. Εγκαταστήστε το πιστοποιητικό στο λειτουργικό σύστημα ή ελέγξτε τη διεύθυνση
    [timeout] Δεν υπήρξε έγκαιρη απάντηση από { $server }
    [unreachable] Δεν είναι δυνατή η πρόσβαση σε { $server }. Ελέγξτε τη διεύθυνση και τη σύνδεση
   *[raw] { $technical-details }
}
hub-error-not-a-hub = Δεν υπάρχει Lumenark Hub στη διεύθυνση { $server }. Ελέγξτε τη διεύθυνση και τη θύρα
hub-error-hub-is-newer = Αυτό το Hub είναι πολύ νέο για αυτή την έκδοση του Lumenark. Ενημερώστε το Lumenark (Hub { $version })
hub-error-hub-is-older = Αυτό το Hub είναι πολύ παλιό για αυτή την έκδοση του Lumenark. Ενημερώστε το Hub (Hub { $version })
hub-error-key-refused = Το Hub δεν δέχεται πια το κλειδί αυτού του υπολογιστή. Συνδέστε τον ξανά
hub-error-already-set-up = Αυτό το Hub έχει ήδη ρυθμιστεί. Προσθέστε αυτόν τον υπολογιστή με κωδικό από έναν συνδεδεμένο.
hub-error-invalid-code = Ο κωδικός είναι λανθασμένος, χρησιμοποιήθηκε ή έληξε. Ζητήστε νέον.
hub-error-not-allowed = Δεν έχετε δικαίωμα να το κάνετε αυτό. Ρωτήστε τον κάτοχο του Hub
hub-error-needs-https = Το Hub δεν δέχεται συνδέσεις χωρίς HTTPS
hub-error-busy = Το Hub δέχτηκε πάρα πολλές αιτήσεις. Δοκιμάστε ξανά σε { $seconds } δευτερόλεπτα
hub-error-not-found = Το Hub δεν το έχει πια αυτό
hub-error-access-ended = Δεν έχετε πια πρόσβαση σε αυτό το έργο
hub-error-not-ready = Το αρχείο δεν είναι ακόμα στο Hub
hub-error-too-large = Το Hub δεν δέχεται αρχεία αυτού του μεγέθους
hub-error-refused = Το Hub δεν μπόρεσε να το κάνει αυτό: { $technical-details }
hub-error-hub = Το Hub αντιμετωπίζει πρόβλημα: { $technical-details }
hub-error-local = { $technical-details }

# App-owned Plugin window and effect chrome. Plugin manifest and parameter
# values are raw named arguments, never text for the catalog to translate.
plugin-settings-hint = Τα πρόσθετα προσθέτουν εφέ, τα οποία χρησιμοποιείτε ως επίπεδα. Δεν μπορούν να διαβάσουν τα αρχεία σας ή να χρησιμοποιήσουν το δίκτυο.
plugin-install = Εγκατάσταση…
plugin-install-hint = Επιλέξτε ένα αρχείο .wasm
plugin-none-installed = Δεν είναι εγκατεστημένα πρόσθετα.
# name is the raw file name; technical-details is the raw file diagnostic.
plugin-file-problem = { $name }: { $technical-details }
# name is the raw manifest name supplied by the plugin.
plugin-status-installed = Εγκαταστάθηκε το πρόσθετο «{ $name }»
plugin-status-updated = Ενημερώθηκε το πρόσθετο «{ $name }»
plugin-effect-menu = Εφέ
plugin-effect-menu-empty = Τα εφέ προέρχονται από πρόσθετα
# technical-details is the raw effect diagnostic, not a translated fragment.
plugin-effect-warning = Αυτό το εφέ δεν λειτουργεί: { $technical-details }. Η φωτογραφία εμφανίζεται χωρίς αυτό. Για να εξαγάγετε τη φωτογραφία, αποκρύψτε αυτό το επίπεδο.
# name and id are the raw saved effect name and plugin ID.
plugin-effect-missing = { $name } ({ $id })
plugin-error-change-effect = Αποτυχία αλλαγής του εφέ: { $technical-details }
plugin-enabled-hint = Αν το πρόσθετο μπορεί να χρησιμοποιηθεί
plugin-remove-confirmation = Οι φωτογραφίες με αυτό το εφέ εμφανίζονται τότε χωρίς αυτό. Μπορούν να εξαχθούν μόνο αν το επίπεδο είναι κρυφό.
plugin-remove-confirm = Αφαίρεση πρόσθετου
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
plugin-file-filter = Πρόσθετα
# The raw parameter name passes through unchanged; the slider owns the hint.
plugin-parameter-name = { $name }
# Unstructured app, OS, and task diagnostics remain verbatim technical details.
plugin-error-raw = { $technical-details }
# Structured PluginError kinds. The English text includes the legacy
# ServiceError::Plugin wrapper; payloads remain raw technical details.
plugin-error-not-a-plugin = Το πρόσθετο δεν μπορεί να χρησιμοποιηθεί: δεν είναι πρόσθετο για το Lumenark
plugin-error-manifest = Το πρόσθετο δεν μπορεί να χρησιμοποιηθεί: η περιγραφή του πρόσθετου είναι λανθασμένη: { $technical-details }
plugin-error-too-new = Το πρόσθετο δεν μπορεί να χρησιμοποιηθεί: το πρόσθετο χρειάζεται νεότερη έκδοση του Lumenark
plugin-error-access = Το πρόσθετο δεν μπορεί να χρησιμοποιηθεί: το πρόσθετο ζητά πρόσβαση σε κάτι που δεν επιτρέπει το Lumenark: { $technical-details }
plugin-error-incomplete = Το πρόσθετο δεν μπορεί να χρησιμοποιηθεί: το πρόσθετο είναι ελλιπές: { $technical-details }
plugin-error-damaged = Το πρόσθετο δεν μπορεί να χρησιμοποιηθεί: το πρόσθετο είναι κατεστραμμένο: { $technical-details }
plugin-error-too-slow = Το πρόσθετο δεν μπορεί να χρησιμοποιηθεί: το πρόσθετο άργησε υπερβολικά
plugin-error-stopped = Το πρόσθετο δεν μπορεί να χρησιμοποιηθεί: το πρόσθετο σταμάτησε με σφάλμα: { $technical-details }
