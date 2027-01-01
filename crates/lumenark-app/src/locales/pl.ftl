# lumenark: tag = pl
# lumenark: autonym = Polski
# lumenark: script = Latn
# lumenark: direction = ltr
# lumenark: origin = ai-assisted
# lumenark: review = unreviewed
# lumenark: technical = validated

# The main window title. The product name is not translated.
main-window-title = Lumenark

# The main window title of a development build, which uses its own catalog and
# settings. The suffix tells development builds apart.
main-window-title-development = Lumenark (wersja deweloperska)

# The title of the app-owned startup error dialog. Native buttons and window
# chrome follow the operating system, not this catalog.
startup-error-title = Lumenark

# The message wrapper of the app-owned startup error dialog.
# { $technical-details } is the raw, untranslated diagnostic of the operating
# system or a library. It is identified as technical details and is never
# claimed as translated.
startup-error-description = Lumenark musiał zostać zamknięty: { $technical-details }

# Application shell and status foundation. Product names, credit names,
# license identifiers, URLs, paths, and raw diagnostics are not translated.
status-ready = Gotowy
# { $technical-details } is why the graphics card cannot be used.
status-uses-cpu = Używanie wolniejszego renderowania na procesorze ({ $technical-details })
status-without-effect = Efekt „{ $name }” nie może być użyty: { $technical-details }
error-folder-open = Nie udało się otworzyć folderu: { $technical-details }
status-with-technical-details = { $status } — { $technical-details }
app-version = Wersja { $version }
settings-label = Ustawienia
shortcut-hint = { $action } ({ $shortcut })
menu-settings = Ustawienia…
menu-plugins = Wtyczki…
menu-galleries = Galerie…
menu-shared-projects = Projekty udostępnione…
menu-import-history = Historia importu…
menu-assistant-changes = Zmiany przez asystentów…
menu-catalog-backup = Kopia zapasowa katalogu…
menu-about = O programie…
menu-exit = Zakończ
menu-tooltip = Menu
module-library = Biblioteka
module-develop = Wywoływanie
module-export = Eksport
module-print = Druk
module-export-hint-library = Najpierw wybierz zdjęcia do eksportu
module-export-hint-photo = Najpierw otwórz zdjęcie
about-title = O Lumenark
about-credits = Podziękowania
about-license = Licencja:
about-home-page = Strona domowa
device-lost-saved = Karta graficzna przestała odpowiadać i Lumenark musi zostać zamknięty. Twoje edycje są zapisane. Uruchom Lumenark ponownie.
device-lost-unsaved = Karta graficzna przestała odpowiadać i Lumenark musi zostać zamknięty. Twoje ostatnie edycje nie mogły zostać zapisane. Uruchom Lumenark ponownie.
exit-save-error = Twoje ostatnie edycje nie mogły zostać zapisane: { $technical-details }
status-photo-count = { $count ->
    [one] { $count } zdjęcie
    [few] { $count } zdjęcia
    [many] { $count } zdjęć
   *[other] { $count } zdjęcia
}
status-video-opened = Film jest otwarty w domyślnym odtwarzaczu
error-video-play = Nie udało się odtworzyć filmu: { $technical-details }
error-thumbnail-create = Nie udało się utworzyć miniatury: { $technical-details }
error-catalog-read = Nie udało się odczytać katalogu: { $technical-details }
status-other-edits = { $author } również edytował to zdjęcie. Te edycje są w historii
status-other-edits-assistant = Asystent również edytował to zdjęcie. Te edycje są w historii
status-edits-saved-again = Edycje są ponownie zapisywane
error-edits-save-retry = Nie udało się zapisać edycji, ponawianie próby: { $technical-details }
status-shared-photo-read-only = Nie możesz edytować tego zdjęcia z projektu udostępnionego. Utwórz kopię wirtualną, aby je edytować
error-edits-read = Nie udało się odczytać edycji: { $technical-details }
error-soft-proof = Proof ekranowy jest wyłączony: { $technical-details }

# A damaged library. Paths and raw diagnostics are values.
recovery-checking = Sprawdzanie biblioteki…
recovery-repairing = Naprawianie biblioteki. To może potrwać kilka minut…
recovery-replacing = Otwieranie biblioteki…
# { $kind } is a stable structured-kind key from BackupErrorInfo. The raw
# branch is an unstructured diagnostic and remains verbatim technical details.
# Every branch keeps the legacy "Details: " wrapper byte-identical.
recovery-reason = { $kind ->
    [restore-from-itself] Szczegóły: Ten plik to sam katalog. Wybierz kopię zapasową
    [backup-missing] Szczegóły: Kopia zapasowa zniknęła: { $path }
    [damaged-copy] Szczegóły: Kopia różni się od oryginalnego pliku
    [catalog-unsupported-version] Szczegóły: Wersja schematu katalogu { $found } jest nowsza niż obsługiwana wersja { $supported }
    [catalog-not-found] Szczegóły: Nie znaleziono katalogu w ścieżce: { $path }
    [catalog-in-use] Szczegóły: Katalog jest w użyciu
    [catalog-damaged] Szczegóły: Katalog jest uszkodzony: { $technical-details }
   *[raw] Szczegóły: { $technical-details }
}
recovery-damaged-title = Twoja biblioteka jest uszkodzona
recovery-damaged-text = Część pliku z Twoją biblioteką i edycjami nie może być odczytana. Twoje zdjęcia nie są dotknięte. Lumenark może spróbować to naprawić i zachowuje uszkodzony plik.
recovery-damaged-open = Możesz kontynuować bez naprawy, ale zdjęcia mogą brakować, uszkodzenie może się pogłębić, a to co teraz zmienisz może zostać utracone.
recovery-wait = Aby to naprawić, poczekaj aż importy, eksporty i inne zadania się zakończą.
recovery-repair = Spróbuj naprawić
recovery-show-backups = Pokaż kopie zapasowe…
recovery-not-now = Nie teraz
recovery-close = Zamknij Lumenark
recovery-try-again = Spróbuj ponownie
recovery-incomplete-title = Bibliotekę można naprawić tylko częściowo
recovery-saved-photos = { $count ->
    [one] Można uratować { $count } zdjęcie.
    [few] Można uratować { $count } zdjęcia.
    [many] Można uratować { $count } zdjęć.
   *[other] Można uratować { $count } zdjęcia.
}
recovery-lost-photos = { $count ->
    [one] Co najmniej { $count } zdjęcie zostało utracone z biblioteki. Jego plik nie jest dotknięty i możesz go ponownie zaimportować.
    [few] Co najmniej { $count } zdjęcia zostały utracone z biblioteki. Ich pliki nie są dotknięte i możesz je ponownie zaimportować.
    [many] Co najmniej { $count } zdjęć zostało utraconych z biblioteki. Ich pliki nie są dotknięte i możesz je ponownie zaimportować.
   *[other] Co najmniej { $count } zdjęcia zostały utracone z biblioteki. Ich pliki nie są dotknięte i możesz je ponownie zaimportować.
}
recovery-lost-edits = { $count ->
    [one] { $count } zdjęcie wraca do wcześniejszych edycji lub nie ma żadnych.
    [few] { $count } zdjęcia wracają do wcześniejszych edycji lub nie mają żadnych.
    [many] { $count } zdjęć wraca do wcześniejszych edycji lub nie ma żadnych.
   *[other] { $count } zdjęcia wracają do wcześniejszych edycji lub nie mają żadnych.
}
recovery-lost-others = { $count ->
    [one] Co najmniej { $count } inny wpis został utracony, np. krok historii, folder lub słowo kluczowe.
    [few] Co najmniej { $count } inne wpisy zostały utracone, np. kroki historii, foldery lub słowa kluczowe.
    [many] Co najmniej { $count } innych wpisów zostało utraconych, np. kroki historii, foldery lub słowa kluczowe.
   *[other] Co najmniej { $count } inne wpisy zostały utracone, np. kroki historii, foldery lub słowa kluczowe.
}
recovery-left-projects = Projekty udostępnione są odłączone, aby nic nie zostało usunięte u innych. Możesz do nich ponownie dołączyć.
recovery-lost-files = Pliki utraconych zdjęć
recovery-copy-files = Kopiuj listę
recovery-backup = Ostatnia dobra kopia zapasowa pochodzi z { $time }, z { $count ->
    [one] { $count } zdjęciem.
    [few] { $count } zdjęciami.
    [many] { $count } zdjęciami.
   *[other] { $count } zdjęciami.
}
recovery-no-backup = W folderze kopii zapasowych nie ma dobrej kopii zapasowej.
recovery-kept = Uszkodzony plik jest zachowywany, niezależnie od Twojego wyboru.
recovery-use-repaired = Użyj naprawionej biblioteki
recovery-restore = Przywróć tę kopię zapasową
recovery-failed-title = Biblioteki nie można naprawić
recovery-empty = Zacznij od pustej biblioteki…
recovery-empty-title = Zacząć od pustej biblioteki?
recovery-empty-text = Zdjęcia pozostają na swoim miejscu i możesz je ponownie zaimportować. Nowa biblioteka nie będzie miała Twoich edycji, ocen, folderów i słów kluczowych. Uszkodzony plik jest zachowywany.
recovery-empty-accept = Zacznij od pustej
recovery-status-repaired = Biblioteka jest naprawiona i nie znaleziono strat. Ma { $count ->
    [one] { $count } zdjęcie.
    [few] { $count } zdjęcia.
    [many] { $count } zdjęć.
   *[other] { $count } zdjęcia.
} Uszkodzony plik jest zachowany jako { $path }
recovery-status-replaced = Biblioteka jest gotowa. Uszkodzony plik jest zachowany jako { $path }

# Settings window, language selector, and literals owned by settings/window.rs.
# Text inside child settings pages is migrated with those pages.
settings-window-title = Ustawienia
settings-page-general = Ogólne
settings-page-appearance = Wygląd
settings-page-import = Import
settings-page-metadata = Metadane
settings-page-collaboration = Współpraca
settings-page-color = Ekran i druk
settings-page-pen = Pióro i tablet
settings-page-export = Eksport
settings-page-codecs = Kodeki

# Codec settings. Provider/library names and versions stay raw at call sites.
# Availability and operation use stable domain keys.
codec-availability = { $status ->
    [built-in] Wbudowany
    [installed] Zainstalowany
    [fallback] Awaryjny kompatybilności
    [not-offered] Nie oferowany
   *[missing] Brakujący
}
codec-operation = { $operation ->
    [opening] Otwieranie
   *[exporting] Eksportowanie
}
codec-provider-built-in = Wbudowany
codec-provider-original-file-copy = Kopia oryginalnego pliku
# { $provider } is a raw technical library name, never translated.
codec-provider-bundled = Dołączony { $provider }
# This registry hint was historically the same bytes on every OS. Do not
# substitute the Library's intentionally OS-specific HEIC guidance.
codec-missing-heic-registry = Zdjęcia HEIC potrzebują libheif z dekoderem HEVC. W Fedorze zainstaluj libheif-freeworld z RPM Fusion; w Ubuntu i Debianie libheif1 i libheif-plugin-libde265. Następnie uruchom aplikację ponownie
# Known non-missing capability details. Missing guidance reuses the shared
# LibraryMissingCodec messages and their stable MissingCodecKind mapping.
codec-detail = { $detail ->
    [always-available] Zawsze dostępny
    [installed] Zainstalowany
    [jxl-installed] Zainstalowany. Animacja, CMYK i kolory spot nie są obsługiwane
    [avif-installed] Zainstalowany. Eksport HDR 10-bitowy używa dołączonego enkodera
    [avif-fallback] Awaryjny kompatybilności: nie znaleziono systemowego enkodera AV1. Eksport HDR 10-bitowy zawsze używa dołączonego enkodera
    [dng-copy] Eksport DNG kopiuje oryginalny plik
    [not-offered] Ta operacja nie jest oferowana
    [jxl-export-not-offered] Eksport JPEG XL nie jest oferowany
    [heic-export-not-offered] Eksport HEIC nie jest oferowany
    [raw-export-not-offered] Eksport RAW nie jest oferowany; eksportuj do JPEG, PNG, TIFF, WebP lub AVIF
    [video-opening-not-offered] Filmy są przechowywane obok zdjęć; inne programy je odtwarzają
   *[video-export-not-offered] Eksport wideo nie jest oferowany
}
codec-format-video = Wideo
# The legacy English description contains literal backslash-n sequences, not
# newline characters. The Fluent string literals preserve those exact bytes.
codec-settings-description = Zdjęcia JPEG, PNG, TIFF i RAW są wbudowane. HEIC, AVIF, WebP i JPEG XL używają bibliotek kodeków zainstalowanych na tym komputerze, więc to co się otwiera zależy od tego co jest zainstalowane. Apple ProRAW ma własny dekoder JPEG XL wewnątrz Lumenark i nie potrzebuje libjxl. Po zainstalowaniu kodeka naciśnij Skanuj ponownie.
codec-settings-rescan = Skanuj ponownie
codec-settings-rescan-hint = Wczytaj ponownie biblioteki kodeków, na przykład po zainstalowaniu jednej
codec-settings-rescan-status = Biblioteki kodeków zostały ponownie przeskanowane
codec-settings-format-header = Format
codec-settings-operation-header = Operacja
codec-settings-status-header = Status
codec-settings-provider-header = Dostawca i wskazówki
settings-page-backup = Kopia zapasowa
settings-page-ai = AI
settings-page-plugins = Wtyczki
settings-page-shortcuts = Skróty
settings-metadata-creator = Twórca i prawa autorskie
settings-metadata-custom-fields = Pola niestandardowe
settings-metadata-custom-templates = Szablony pól niestandardowych
settings-metadata-sidecars = Pliki poboczne XMP
settings-color-screen = Kolory ekranu
settings-color-hdr = Wysoki zakres dynamiczny
settings-color-soft-proof = Proof ekranowy
settings-export-defaults-hint = To te same wybory co w Eksporcie. Są używane dla każdego zdjęcia eksportowanego bez presetu.
language-title = Język
language-system-default = Domyślny systemowy
catalog-label-source = { $autonym } · Źródło
catalog-label-ai-draft = { $autonym } · Wersja robocza AI
catalog-label-ai-assisted-reviewed = { $autonym } · Wspomagane AI · sprawdzone
catalog-label-unreviewed = { $autonym } · Niesprawdzone
catalog-label-reviewed = { $autonym } · Sprawdzone
language-catalog-not-loaded = Nie można załadować katalogu „{ $requested }”.
language-explicit-fallback = „{ $requested }” jest niedostępny; używany jest { $active-name } ({ $active-tag }).
language-explicit-matched = „{ $requested }” jest dopasowany przez { $active-name } ({ $active-tag }).
language-system-fallback = Żaden język systemowy nie pasuje do zainstalowanego katalogu; używany jest { $active-name } ({ $active-tag }).
# The button opens the folder where users put language files.
language-open-folder = Otwórz folder języków
language-open-folder-hint = Umieść pliki językowe (.ftl) w tym folderze, aby dodać lub poprawić język, a następnie wybierz język ponownie
language-progress = Przetłumaczono { $translated } z { $total } tekstów. Dla pozostałych używany jest angielski.
# { $file } is the name of a language file, and { $technical-details } the untranslated reason.
language-file-broken = „{ $file }” nie może być użyty: { $technical-details }
language-file-says-english = „{ $file }” nadal wskazuje, że jest angielski. Zmień linie na jego początku zaczynające się od „# lumenark:”
language-file-right-to-left = „{ $file }” nie może być użyty: Lumenark nie może jeszcze wyświetlać tekstu od prawej do lewej
language-file-outdated = { $count ->
    [one] „{ $file }” ma 1 tekst, który nie pasuje do tej wersji Lumenark. Używany jest dla niego angielski.
    [few] „{ $file }” ma { $count } teksty, które nie pasują do tej wersji Lumenark. Używany jest dla nich angielski.
    [many] „{ $file }” ma { $count } tekstów, które nie pasują do tej wersji Lumenark. Używany jest dla nich angielski.
   *[other] „{ $file }” ma { $count } teksty, które nie pasują do tej wersji Lumenark. Używany jest dla nich angielski.
}
language-system-effective = Efektywny język: { $active-name } ({ $active-tag }).
settings-profiles-title = Profil ustawień
settings-profiles-description = Różne zestawy ustawień, na przykład dla domu i dla studia.
settings-start-with = Zacznij od
settings-show-filmstrip = Pokaż pasek filmu poniżej zdjęcia
settings-read-ahead = Wczytaj z wyprzedzeniem następne i poprzednie zdjęcie
settings-read-ahead-hint = Otwierają się szybciej, ale potrzebują do 1 GB pamięci
settings-histogram = Histogram
histogram-brightness = Światło
settings-show-photo-map = Pokaż mapę dla zdjęć z lokalizacją
settings-map-privacy = Mapa pochodzi z OpenStreetMap, który widzi jaki obszar przeglądasz. Bez mapy Lumenark nie kontaktuje się z nim i nadal pokazuje współrzędne i miejsce.
settings-restore-panel-layout = Przywróć układ paneli
settings-restore-panel-layout-hint = Przywróć panele obok zdjęcia do ich pierwotnych miejsc
status-panels-restored = Panele wróciły na swoje pierwsze miejsca
settings-interface-title = Interfejs
settings-reset-interface = Resetuj interfejs…
settings-reset-interface-hint = Wróć do wyglądu Lumenark z pierwszego uruchomienia
settings-reset-confirmation = To resetuje motyw, rozmiar tekstu, panele i ich rozmiary, pasek filmu, histogram, rozmiar miniatur, to z czym Lumenark startuje oraz język na Domyślny systemowy. Niezapisane zmiany motywu są tracone.
settings-reset-preserved = Zdjęcia, edycje, zapisane motywy, profile ustawień, skróty i wszystkie inne ustawienia pozostają.
settings-reset-confirm = Resetuj
dialog-cancel = Anuluj
status-interface-reset = Interfejs wygląda jak na początku
settings-import-description = Co jest sugerowane przy imporcie zdjęć. Możesz to zmienić za każdym razem.
settings-import-photos = Importuj zdjęcia
settings-new-raw = Nowe zdjęcia RAW
settings-sharpen-new-raw = Zacznij od wyostrzania i redukcji szumów
settings-sharpen-new-raw-hint = Aparaty robią to samo ze swoimi zdjęciami JPEG. Redukcja szumów zależy od wartości ISO. Zdjęcia już w bibliotece nie zmieniają się.
settings-correct-lens-new-raw = Zacznij od skorygowanego obiektywu
settings-correct-lens-new-raw-hint = Używa bazy obiektywów lub tego co aparat zapisał w zdjęciu. Zdjęcia już w bibliotece nie zmieniają się.
settings-watched-folder = Obserwowany folder
settings-files = Pliki
settings-tethered-sessions = Sesje tethered

# Settings profiles. Profile names, setting names, paths, and missing-item
# diagnostics are values, not translated fragments.
profile-save-as-menu = Zapisz jako profil…
profile-none = Brak
profile-selected-changed = { $name } (zmieniono)
profile-no-profiles = Brak profili
profile-save-as = Zapisz jako…
profile-save-as-hint = Zapisz wszystkie ustawienia i układ paneli pod nazwą
profile-import = Importuj…
profile-import-hint = Dodaj profil z pliku i użyj go
profile-undo-switch = Cofnij przełączenie
profile-undo-switch-hint = Przywróć ustawienia, które miałeś wcześniej
profile-always-start = Zawsze zaczynaj od tego profilu
profile-always-start-hint = Zmiany ustawień są zachowywane tylko jeśli zaktualizujesz profil
profile-name-hint = Nazwa
profile-rename = Zmień nazwę
profile-rename-menu = Zmień nazwę…
profile-replace = Zastąp
profile-save = Zapisz
status-profile-previous-restored = Poprzednie ustawienia są przywrócone
status-profile-renamed = Zmieniono nazwę profilu na „{ $name }”
status-profile-deleted = Usunięto profil „{ $name }”
status-profile-start-with = Lumenark zaczyna od profilu „{ $name }”
status-profile-start-last = Lumenark zaczyna od ostatnich ustawień
error-profile-use = Nie udało się użyć profilu: { $technical-details }
profile-rejected-settings = Ta wersja Lumenark nie może użyć: { $names }
error-profile-save = Nie udało się zapisać profilu: { $technical-details }
status-profile-applied = Używane są ustawienia „{ $name }”
status-profile-saved = Zapisano profil „{ $name }”
error-profiles-save = Nie udało się zapisać profili: { $technical-details }
status-profile-exported = Wyeksportowano do { $path }
error-profile-export = Nie udało się wyeksportować profilu: { $technical-details }
error-profile-import = Nie udało się zaimportować profilu: { $technical-details }
status-profile-imported = Zaimportowano profil „{ $name }”
profile-import-missing-header = Nie ma na tym komputerze, więc Twoje ustawienie pozostaje:
# Settings-profile import missing-path problems. { $kind } is the stable
# MissingPathKind key selecting the branch; { $path } is the raw user path,
# never translated. Each branch renders "{label}: { $path }" byte-identical
# to the previous services Display format.
profile-import-missing-path = { $kind ->
    [screen-profile] Profil kolorów ekranu: { $path }
    [soft-proof-profile] Profil do proofa ekranowego: { $path }
    [export-color-profile] Profil kolorów do eksportu: { $path }
    [export-folder] Folder do eksportu: { $path }
    [import-folder] Folder do importu: { $path }
    [watched-folder] Obserwowany folder: { $path }
    [watched-destination] Folder na zdjęcia z obserwowanego folderu: { $path }
    [tether-folder] Folder do tetheringu: { $path }
   *[profile-import-missing-path-raw] { $path }
}
profile-update = Aktualizuj
profile-update-hint = Zapisz bieżące ustawienia w „{ $name }”
profile-update-disabled-hint = Ustawienia są takie same jak w profilu
profile-more = Więcej
profile-export-menu = Eksportuj…
profile-export-hint = Zapisz jako plik dla innego komputera. Zawiera Twoje teksty twórcy i praw autorskich oraz nazwy folderów, ale nie ustawienia kopii zapasowych
profile-delete = Usuń
profile-delete-hint = Bieżące ustawienia pozostają bez zmian
profile-file-filter = Profile ustawień

# Common black-point, soft-proof, and watermark controls. ICC/RGB/CMYK and
# "version 4" are technical tokens. Enum keys are stable app-side values.
settings-black-point-compensation = Kompensacja czarnego punktu
settings-black-point-compensation-hint = Rozjaśnia nieco cienie, ponieważ żaden wydruk nie jest tak ciemny jak ekran. Bez tego detale w bardzo ciemnych cieniach są tracone. Tablice percepcyjne nowszych profili (wersja 4) zawsze to robią.
settings-soft-proof-enabled = Pokaż zdjęcie tak jak wyglądałoby po wydruku
settings-soft-proof-no-profile = Profil: Brak profilu
settings-soft-proof-profile = Profil: { $file-name }
settings-soft-proof-profile-hint = Profil ICC drukarki i papieru, dla RGB lub CMYK
file-filter-color-profiles = Profile kolorów
settings-soft-proof-intent = Intencja
rendering-intent = { $intent ->
   *[perceptual] Percepcyjna
    [relative-colorimetric] Kolorymetryczna względna
}
settings-gamut-warning = Ostrzeżenie o gamucie
settings-gamut-warning-hint = Podświetl kolory, których drukarka nie może odwzorować.
settings-watermark-enabled = Znak wodny przy eksporcie
settings-watermark-enabled-hint = Stosowany do każdego eksportu. Znak wodny projektu zastępuje to.
settings-watermark-text = Tekst
settings-watermark-position = Pozycja
settings-watermark-size = Rozmiar
settings-watermark-size-value = { $scale } szerokości
settings-watermark-opacity = Krycie
settings-watermark-color = Kolor
watermark-position = { $position ->
   *[top-center] Góra środek
    [top-left] Góra lewo
    [top-right] Góra prawo
    [center-left] Środek lewo
    [center] Środek
    [center-right] Środek prawo
    [bottom-left] Dół lewo
    [bottom-center] Dół środek
    [bottom-right] Dół prawo
}
watermark-color = { $color ->
   *[white] Biały
    [black] Czarny
}

# Assistant and before/after compare feedback. Zero uses a separate complete
# message because English plural rules have no numeric zero category.
status-assistant-changed-library = Asystent zmienił bibliotekę
status-assistant-changed = { $count ->
    [one] Asystent zmienił zdjęcie
    [few] Asystent zmienił { $count } zdjęcia
    [many] Asystent zmienił { $count } zdjęć
   *[other] Asystent zmienił { $count } zdjęcia
}
status-assistant-edited-photo = { $author } edytował to zdjęcie. Możesz to cofnąć
status-assistant-edited-photo-default = Asystent edytował to zdjęcie. Możesz to cofnąć
error-assistant-read-edits = Nie udało się odczytać edycji wykonanych gdzie indziej: { $technical-details }
error-edited-elsewhere = Zdjęcie było edytowane gdzie indziej w tym samym czasie
settings-assistants-title = Asystenci
settings-assistants-description = Asystenci z MCP, tacy jak Claude, mogą importować zdjęcia, przeszukiwać Twoją bibliotekę oraz oceniać i edytować zdjęcia. To działa również gdy Lumenark jest otwarty.
settings-assistants-allow-changes = Zezwól na zmiany
settings-assistants-allow-changes-hint = Asystenci nigdy nie mogą usuwać zdjęć ani zmieniać oryginalnych plików
settings-assistants-install-instructions = Dodaj to do ustawień MCP swojego asystenta i uruchom go ponownie:
action-copy = Kopiuj
status-assistant-settings-copied = Skopiowano ustawienia dla Twojego asystenta
settings-assistants-privacy = Asystenci mogą wysyłać to co widzą do swojego dostawcy, również podglądy zdjęć.
settings-assistants-show-changes-hint = Co asystenci zrobili w tej bibliotece
settings-assistants-show-changes = Pokaż zmiany…
status-compare-on = Porównanie przed/po włączone — przeciągnij dzielnik
status-compare-off = Porównanie przed/po wyłączone

# Opening photos and reports. Paths, filenames, preset names, author/field
# names, and raw diagnostics are values. Report keys are stable app values.
file-filter-photos = Zdjęcia
error-open-photo = Nie udało się otworzyć zdjęcia: { $technical-details }
status-opening-photo = Otwieranie { $path }…
status-needs-original = To wymaga oryginału, który jest na innym komputerze i nie ma go jeszcze tutaj
error-open-image = Nie udało się otworzyć obrazu: { $technical-details }
status-photo-loaded = Wczytano: { $filename } ({ $width }x{ $height })
status-photo-loaded-foreign-edits = Wczytano: { $filename } ({ $width }x{ $height }). Znaleziono obce edycje: { $fields }. Obsługiwane pola globalne są importowane gdy są kompatybilne
opening-report-title = { $report-kind ->
   *[develop] Kompatybilność wywoływania dla { $filename }
    [combined] Raporty importu dla { $filename }
    [comments] Problemy importu komentarzy dla { $filename }
}
status-project-preset-applied = Zastosowano preset projektu "{ $preset-name }"
error-open-compare-photo = Nie udało się otworzyć zdjęcia do porównania: { $technical-details }
dialog-edits-save-confirm = Twoje ostatnie edycje nie mogły zostać zapisane: { $technical-details }{ "\u000A\u000A" }Kontynuować i je utracić?
error-file-missing = Plik brakuje lub jego dysk nie jest podłączony: { $path }
error-photo-missing = Zdjęcie brakuje lub jego dysk nie jest podłączony
error-file-changed = Plik został zmieniony przez inny program po imporcie: { $path }
error-project-folder-not-found = Folder na dysku projektu „{ $project }” nie został znaleziony: { $path }. Podłącz jego dysk lub wybierz inny folder w ustawieniach projektu
error-image-not-in-catalog = Zdjęcie nie ma w katalogu: { $image }

# Structured service errors: file operations, backup, destination, camera, and
# import/job state. Paths, camera names, and version numbers are values.
error-backup-missing = Kopia zapasowa zniknęła: { $path }
error-restore-from-itself = Ten plik to sam katalog. Wybierz kopię zapasową
error-damaged-copy = Kopia różni się od oryginalnego pliku
error-would-overwrite-original = Odmowa nadpisania oryginalnego obrazu: { $path }
error-destination-exists = Plik docelowy już istnieje: { $path }
error-destination-required = Zdjęcia na aparacie lub karcie pamięci muszą być skopiowane do folderu
error-folder-missing = Ten folder nie istnieje: { $path }
error-source-missing = Folder źródłowy brakuje lub jego dysk nie jest podłączony: { $path }
error-destination-missing = Folder docelowy brakuje lub jego dysk nie jest podłączony: { $path }
error-copy-changed = Biblioteka ma to zdjęcie, ale jego plik brakuje lub został zmieniony: { $path }
error-camera-locked = Aparat nie pokazuje zdjęć. Odblokuj go i zezwól na dostęp do plików jeśli o to poprosi
error-camera-in-use = Inny program używa aparatu. Zamknij programy pokazujące jego zdjęcia, a następnie podłącz go ponownie
error-camera-not-allowed = System nie zezwala na dostęp do aparatu
error-camera-disconnected = Połączenie z aparatem zostało utracone
error-camera-missing = Ten aparat nie jest podłączony: { $camera }. Podłącz go i włącz, a następnie kontynuuj
error-photo-not-on-camera = Zdjęcia nie ma już na aparacie
error-job-missing = Ten import już nie istnieje
error-job-running = Ten import już trwa
error-job-not-startable = Ten import jest zakończony
error-job-version = Ten import został zapisany przez inną wersję aplikacji (format { $version })

# Remaining structured service errors. Paths, preset/camera names, and
# pre-formatted numbers are values. { $technical-details } is the raw,
# untranslated diagnostic payload of a mixed variant; it is identified as
# technical details and is never claimed as translated.
error-still-shared = Projekt jest nadal udostępniony
error-no-camera-jpeg = To zdjęcie nie ma JPEG z aparatu
error-destination-on-camera = Folder docelowy jest na aparacie lub karcie pamięci
error-camera-not-watchable = Tylko foldery mogą być obserwowane, nie aparaty
error-relative-destination = Folder docelowy wymaga pełnej ścieżki
error-nested-rule = Inteligentny folder nie może być oparty na innym inteligentnym folderze
error-no-repair-source = Nie ma innej części zdjęcia, która jest wystarczająco duża. Użyj mniejszego rozmiaru
error-repair-not-found = Naprawa już nie istnieje
error-unknown-denoise-network = Szum tego zdjęcia został usunięty nowszą wersją aplikacji
error-cancelled = Anulowano
error-no-subject = Żaden obiekt się tam nie wyróżnia. Narysuj ramkę bliżej wokół niego lub użyj pędzla
error-no-people = To nie zostało znalezione na zdjęciu. Ludzie muszą być wystarczająco duzi i widoczni
error-no-faces = Nie znaleziono twarzy na zdjęciu. Muszą być wystarczająco duże i widoczne
error-no-sky = Nie znaleziono nieba na tym zdjęciu. Użyj pędzla lub gradientu
error-lens-profile-library-full = Biblioteka profili obiektywów osiągnęła limit plików lub rozmiaru po dekodowaniu
error-no-lines = Nie ma wystarczająco wyraźnych linii. Narysuj kilka wzdłuż ścian lub krawędzi
error-nothing-to-group = Brak warstw do grupowania
error-reimport-changed = Stan sidecara lub katalogu zmienił się po podglądzie ponownego importu: { $path }. Wyświetl podgląd ponownie
error-file-of-other-photo = Ten plik należy do innego zdjęcia w bibliotece: { $path }
error-different-file = To nie to samo zdjęcie, ponieważ jego zawartość jest inna: { $path }
error-different-kind = Plik RAW i inny format nie mogą się wzajemnie zastępować: { $path }
error-preset-missing = Preset wywoływania "{ $preset }" już nie istnieje
error-camera-ambiguous = Podłączono kilka aparatów tego modelu: { $camera }. Podłącz tylko właściwy
error-not-a-brush = Komponent maski { $index } nie jest pędzlem
error-mask-index-out-of-bounds = Indeks komponentu maski { $index } poza zakresem
error-layer-not-found = Nie znaleziono warstwy: { $layer }
error-not-a-group = Warstwa { $layer } nie jest grupą
error-merged-not-added = Scalone zdjęcie jest zapisane, ale nie mogło być dodane do biblioteki: { $technical-details } ({ $path })
error-camera-reported = Aparat zgłosił błąd: { $technical-details }
error-job-store = Postęp importu nie mógł być zapisany: { $technical-details }
error-job-damaged = Plik tego importu jest uszkodzony: { $technical-details }
error-network = Sieć AI zawiodła: { $technical-details }
# Layer-template file problems. problem-kind selects the branch; problem-index,
# problem-name-debug (Rust {:?} format), problem-version, problem-expected,
# mask-kind, mask-width, and mask-height are raw payloads; technical-details is
# the raw wrapped diagnostic. The wrapper prefix "The template file cannot be
# used: " matches the previous ServiceError Display. The problem() prefix
# "template {index} {name:?}: " is baked into each applicable branch,
# byte-identical to the previous flattened strings.
error-template-file = Pliku szablonu nie można użyć: { $problem-kind ->
    [no-templates-to-export] nie ma szablonów do wyeksportowania
    [export-serialization] { $technical-details }
    [import-json-parse] { $technical-details }
    [import-deserialization] { $technical-details }
    [not-json-object] plik nie jest obiektem JSON
    [no-valid-format] plik nie ma prawidłowego formatu
    [wrong-file-kind] to inny rodzaj pliku
    [no-valid-version] plik nie ma prawidłowej wersji
    [unsupported-version] nieobsługiwana wersja pliku szablonu warstw { $problem-version }; oczekiwano { $problem-expected }
    [no-template-array] plik nie ma tablicy szablonów
    [no-templates] plik nie zawiera szablonów
    [template-not-object] szablon { $problem-index } nie jest obiektem JSON
    [template-unknown-fields] szablon { $problem-index } ma nieznane lub brakujące pola
    [name-empty-or-whitespace] szablon { $problem-index } { $problem-name-debug }: nazwa jest pusta lub ma otaczające białe znaki
    [source-size-invalid] szablon { $problem-index } { $problem-name-debug }: rozmiar źródła musi być skończony i dodatni
    [mask-image] szablon { $problem-index } { $problem-name-debug }: { $mask-kind ->
        [no-image] maska obiektu nie ma obrazu
        [not-an-object] obraz maski obiektu nie jest obiektem
        [no-valid-width] maska obiektu nie ma prawidłowej szerokości
        [no-valid-height] maska obiektu nie ma prawidłowej wysokości
        [invalid-dimensions] nieprawidłowe wymiary maski obiektu { $mask-width }×{ $mask-height }
        [no-valid-runs] maska obiektu nie ma prawidłowych przebiegów
        [incomplete-run] maska obiektu ma niekompletny przebieg
        [invalid-value] maska obiektu ma nieprawidłową wartość
        [invalid-run-length] maska obiektu ma nieprawidłową długość przebiegu
        [too-large] maska obiektu jest za duża
        [runs-dont-match-dimensions] przebiegi maski obiektu nie pasują do jej wymiarów
        [expanded-masks-too-large] rozwinięte maski są za duże
        [expanded-masks-exceed-limit] rozwinięte maski obiektów przekraczają 64 MiB
       *[mask-image-raw] { $technical-details }
    }
    [edit-graph-parse] szablon { $problem-index } { $problem-name-debug }: { $technical-details }
    [settings-outside-layers] szablon { $problem-index } { $problem-name-debug }: graf edycji zawiera ustawienia poza stosem warstw
    [no-layers] szablon { $problem-index } { $problem-name-debug }: szablon nie zawiera warstw
    [layer-count-mismatch] szablon { $problem-index } { $problem-name-debug }: liczba warstw nie pasuje do jego grafu edycji
    [edit-graph-validation] szablon { $problem-index } { $problem-name-debug }: { $technical-details }
   *[template-file-raw] { $technical-details }
}
error-look-file = „{ $name }” nie może być użyty: { $technical-details }
error-lens-profile-file = „{ $name }” nie może być użyty jako profil obiektywu: { $technical-details }
error-invalid-parameter = Nieprawidłowy parametr: { $technical-details }

# UI-displayed ImageError variants. Paths, format/operation names, and
# pre-formatted numbers are values. { $technical-details } is the raw,
# untranslated diagnostic payload of a mixed variant; it is identified as
# technical details and is never claimed as translated. Only variants with a
# verified mapper-routed UI display path are mapped; internal/log-only/MCP-only
# diagnostics keep the raw fallback. error-image-raw is displayed through the
# ServiceError::Merge delegation (MergeError::Image first-phase);
# ServiceError::Image does not display Raw directly today.
error-image-decode = Nie udało się zdekodować obrazu w { $path }: { $technical-details }
error-image-heif = Nie udało się otworzyć { $path }: { $technical-details }
error-image-codec = Nie udało się { $operation } { $format } w { $path }: { $technical-details }
error-image-unsupported-format = Nieobsługiwany format obrazu: { $format }
error-image-lens-correction = Korekcja obiektywu jest poza obsługiwanym zakresem numerycznym
error-image-io = Błąd IO: { $technical-details }
error-image-invalid-dimensions = Nieprawidłowe wymiary obrazu: { $width }x{ $height }
error-image-raw = Nie udało się odczytać pliku RAW { $path }: { $technical-details }

# UI-displayed MergeError variants. { $name } is the file name only, with the
# same file_name fallback as the previous Display (merge.rs:101-103), so the
# output stays byte-identical. { $technical-details } is the raw, untranslated
# diagnostic payload of a mixed variant. Only variants with a verified
# mapper-routed UI display path are mapped; Cancelled keeps the raw fallback
# because the app guard at merge_window.rs:210-212 discards the error when the
# same progress object is cancelled and shows library-status-merging-stopped
# instead. MergeError::Image delegates to the ImageError messages above.
error-merge-count = Wybierz od 2 do { $count } zdjęć
error-merge-not-raw = Tylko zdjęcia RAW mogą być scalane. { $name } nie jest
error-merge-other-camera = { $name } pochodzi z innego aparatu
error-merge-other-size = { $name } ma inny rozmiar
error-merge-unknown-exposure = { $name } nie określa jak było naświetlone
error-merge-other-scene = { $name } pokazuje coś innego niż pozostałe zdjęcia
error-merge-same-exposure = Zdjęcia mają tę samą ekspozycję
error-merge-other-focal-length = { $name } zostało zrobione inną ogniskową
error-merge-no-overlap = { $name } nie nachodzi wystarczająco na pozostałe zdjęcia
error-merge-moved = Zdjęcia do siebie nie pasują. Aparat mógł się przemieścić między nimi
error-merge-write = Scalonego zdjęcia nie można zapisać: { $technical-details }

# UI-displayed CatalogError variants. { $path } and { $name } are raw values;
# { $found } and { $supported } are pre-formatted numbers; { $technical-details }
# is the raw, untranslated diagnostic payload of a mixed variant. Only variants
# with a verified mapper-routed UI display path are mapped; AlreadyExists,
# InUse, Io, and Audit keep the raw fallback. The five custom-metadata variants
# stay owned by the custom-metadata messages. CatalogError::Edits(CoreError)
# messages bake in the "Cannot read or write edits: " wrapper prefix.
error-catalog-database = Błąd bazy danych: { $technical-details }
error-catalog-not-found = Nie znaleziono katalogu w ścieżce: { $path }
error-catalog-unsupported-version = Wersja schematu katalogu { $found } jest nowsza niż obsługiwana wersja { $supported }
error-catalog-name-exists = Nazwa { $name } jest już używana tutaj
error-catalog-entry-not-found = Nie znaleziono folderu lub słowa kluczowego w katalogu
error-catalog-inside-itself = Nic nie może być przeniesione do samego siebie
error-catalog-smart-folder = Inteligentny folder zawiera zdjęcia pasujące do jego reguły i nic więcej
error-catalog-project-nesting = Projekt musi pozostać na najwyższym poziomie, nie może być przeniesiony do folderu
error-catalog-rule = Nie można odczytać ani zapisać reguły inteligentnego folderu: { $technical-details }
error-catalog-invalid-keyword = Słowo kluczowe potrzebuje nazwy bez /
error-catalog-damaged = Katalog jest uszkodzony: { $technical-details }
error-catalog-invalid-comment = Nieprawidłowy komentarz: { $technical-details }
error-catalog-edits-serialization = Nie można odczytać ani zapisać edycji: Błąd serializacji: { $technical-details }
error-catalog-edits-unsupported-edit-version = Nie można odczytać ani zapisać edycji: Edycje używają formatu wersji { $found }, ale ta aplikacja obsługuje do { $supported }
error-catalog-edits-unsupported-capture-time-version = Nie można odczytać ani zapisać edycji: Szczegóły czasu wykonania używają wersji { $found }, ale ta aplikacja obsługuje { $supported }
error-catalog-edits-invalid-capture-time-details = Nie można odczytać ani zapisać edycji: Nieprawidłowe szczegóły czasu wykonania: { $technical-details }

# UI-displayed CoreError variants arriving through ServiceError::Template(CoreError).
# These messages bake in the "The template cannot be used: " wrapper prefix.
# Only Serialization and UnsupportedEditVersion have verified mapper-routed UI
# paths (layer_templates.rs:339, :429, :492); all other inner variants keep the
# raw fallback.
error-template-serialization = Szablonu nie można użyć: Błąd serializacji: { $technical-details }
error-template-unsupported-edit-version = Szablonu nie można użyć: Edycje używają formatu wersji { $found }, ale ta aplikacja obsługuje do { $supported }

# UI-displayed PeopleError variants. PeopleError has a single variant,
# Model(String): the outer structure maps here and { $technical-details } is
# the raw, untranslated payload string, identified as technical details and
# never claimed as translated. Only variants with a verified mapper-routed UI
# display path are mapped (develop/people_tool.rs:261,
# develop/repair_search.rs:332, develop/area_tools.rs:428,
# develop/layer_templates.rs:460, all via show_task_error); the services-side
# batch template path (develop/layer_template.rs:832-834) is log-only and
# stays raw.
error-people-model = Wyszukiwanie na zdjęciu nie powiodło się: { $technical-details }

# Enlargement and progress of prints. "Print" is the module that puts photos on
# pages, for a printer or a PDF file. Paths and printer names are values.
print-enlarge = Powiększ z AI
print-enlarge-hint = Zdjęcia z mniejszą liczbą pikseli niż ich wydruk otrzymują nowe detale z sieci na tym komputerze, do czterokrotnej szerokości. Trwa sekundy dla każdego zdjęcia z kartą graficzną i minuty bez niej. Podgląd tego nie pokazuje
print-enlarge-count = { $count ->
    [one] Powiększa { $count } zdjęcie
    [few] Powiększa { $count } zdjęcia
    [many] Powiększa { $count } zdjęć
   *[other] Powiększa { $count } zdjęcia
}
print-enlarge-none = Wszystkie zdjęcia mają wystarczająco pikseli dla tego wydruku
print-progress-photo = Zdjęcie { $current } z { $total }
print-progress-photo-part = Zdjęcie { $current } z { $total }, { $percent }%
print-progress-pages = Przygotowywanie stron
print-cancel = Anuluj
print-cancel-hint = Zatrzymaj bez drukowania lub zapisywania pliku
# A button in the status bar. It stops preparing the current print.
print-stop = Zatrzymaj drukowanie
print-stopping = Zatrzymywanie…
status-print-saved = Zapisano do { $path }
status-print-sent = Wysłano do { $printer }
status-print-stopped = Drukowanie zostało zatrzymane
error-print = Drukowanie nie powiodło się: { $technical-details }
error-printer-list = Nie udało się wyświetlić listy drukarek: { $technical-details }
# The question when the app is closed while a print is prepared.
closing-print-title = Wydruk jest nadal przygotowywany
closing-print-waiting = Lumenark zamknie się po wydruku
closing-print-hint = Jeśli zatrzymasz teraz, nic nie zostanie wydrukowane ani zapisane.

# Backup, restore, add-on reports, and Backup-owned closing dialogs. Paths,
# filenames, backup/add-on names, timestamps, and diagnostics are raw values.
backup-window-title = Kopie zapasowe katalogu
backup-content = Kopia zapasowa zawiera Twoją bibliotekę, wszystkie edycje, presety i ustawienia. Również zaimportowane looki, profile aparatu i obiektywów, wtyczki oraz wybrane profile kolorów, ale nie same zdjęcia.
backup-file-filter-catalogs = Katalogi
# { $interval } is a stable BackupInterval key.
backup-interval-name = { $interval ->
    [always] Za każdym razem
    [daily] Raz dziennie
    [weekly] Raz w tygodniu
   *[never] Nigdy
}
backup-interval-hint = Tylko jeśli coś zmieniło się od ostatniej kopii zapasowej
# { $kind } is a stable BackupKind key.
backup-kind-name = { $kind ->
    [on-exit] Przy zamykaniu
    [manual] Ręczna
    [before-restore] Przed przywróceniem
   *[before-update] Przed aktualizacją
}
# { $kind } is a stable AddOnKind key.
backup-add-on-kind-name = { $kind ->
    [look] Look
    [camera-profile] Profil aparatu
   *[plugin] Wtyczka
}
# { $size } is the raw numeric readout, formatted before localization.
backup-size-kilobytes = { $size } KB
backup-size-megabytes = { $size } MB
backup-ask-when-closing = Pytaj przy zamykaniu
backup-ask-me = Pytaj mnie
backup-and-keep = i zachowaj
backup-keep-hint = Starsze są usuwane, z wyjątkiem tych które tutaj tworzysz
backup-folder-button = Folder…
backup-folder-hint = Wybierz jeden na innym dysku, na wypadek awarii tego
backup-default-folder = Domyślny
backup-back-up-now = Utwórz kopię teraz
backup-no-backups = Brak kopii zapasowych w tym folderze.
backup-restore-button = Przywróć…
backup-restore-from-file = Przywróć z pliku…
backup-restore-from-file-hint = Na przykład po przeniesieniu na inny komputer
backup-restore-page-button = Przywróć kopię zapasową…
backup-progress = Tworzenie kopii zapasowej katalogu…
backup-restoring-progress = Przywracanie katalogu…
backup-update-progress = Tworzenie kopii zapasowej biblioteki przed aktualizacją…
backup-status-backed-up = Utworzono kopię zapasową w { $path }
backup-status-updated = Biblioteka została zaktualizowana dla tej wersji. Kopia zapasowa jest w { $path }
backup-close-hub-recovery = Zapisz kod odzyskiwania Hub przed zamknięciem Lumenark
backup-catalog-restore-hint = Przywróć kopię zapasową aby kontynuować. Uszkodzony katalog jest zachowywany.
# Error messages use stable structured-kind keys. The raw branch is an
# unstructured diagnostic and remains verbatim technical details. Path,
# version, and diagnostic arguments are raw values, never translated prose.
backup-error-update = { $kind ->
    [restore-from-itself] Ten plik to sam katalog. Wybierz kopię zapasową
    [backup-missing] Kopia zapasowa zniknęła: { $path }
    [damaged-copy] Kopia różni się od oryginalnego pliku
    [catalog-unsupported-version] Wersja schematu katalogu { $found } jest nowsza niż obsługiwana wersja { $supported }
    [catalog-not-found] Nie znaleziono katalogu w ścieżce: { $path }
    [catalog-in-use] Katalog jest w użyciu
    [catalog-damaged] Katalog jest uszkodzony: { $technical-details }
   *[raw] { $technical-details }
}
backup-error-closing = { $kind ->
    [restore-from-itself] Ten plik to sam katalog. Wybierz kopię zapasową
    [backup-missing] Kopia zapasowa zniknęła: { $path }
    [damaged-copy] Kopia różni się od oryginalnego pliku
    [catalog-unsupported-version] Wersja schematu katalogu { $found } jest nowsza niż obsługiwana wersja { $supported }
    [catalog-not-found] Nie znaleziono katalogu w ścieżce: { $path }
    [catalog-in-use] Katalog jest w użyciu
    [catalog-damaged] Katalog jest uszkodzony: { $technical-details }
   *[raw] { $technical-details }
}
backup-error-create = { $kind ->
    [restore-from-itself] Nie udało się utworzyć kopii zapasowej katalogu: Ten plik to sam katalog. Wybierz kopię zapasową
    [backup-missing] Nie udało się utworzyć kopii zapasowej katalogu: Kopia zapasowa zniknęła: { $path }
    [damaged-copy] Nie udało się utworzyć kopii zapasowej katalogu: Kopia różni się od oryginalnego pliku
    [catalog-unsupported-version] Nie udało się utworzyć kopii zapasowej katalogu: Wersja schematu katalogu { $found } jest nowsza niż obsługiwana wersja { $supported }
    [catalog-not-found] Nie udało się utworzyć kopii zapasowej katalogu: Nie znaleziono katalogu w ścieżce: { $path }
    [catalog-in-use] Nie udało się utworzyć kopii zapasowej katalogu: Katalog jest w użyciu
    [catalog-damaged] Nie udało się utworzyć kopii zapasowej katalogu: Katalog jest uszkodzony: { $technical-details }
   *[raw] Nie udało się utworzyć kopii zapasowej katalogu: { $technical-details }
}
backup-error-list = { $kind ->
    [restore-from-itself] Nie udało się odczytać folderu kopii zapasowych: Ten plik to sam katalog. Wybierz kopię zapasową
    [backup-missing] Nie udało się odczytać folderu kopii zapasowych: Kopia zapasowa zniknęła: { $path }
    [damaged-copy] Nie udało się odczytać folderu kopii zapasowych: Kopia różni się od oryginalnego pliku
    [catalog-unsupported-version] Nie udało się odczytać folderu kopii zapasowych: Wersja schematu katalogu { $found } jest nowsza niż obsługiwana wersja { $supported }
    [catalog-not-found] Nie udało się odczytać folderu kopii zapasowych: Nie znaleziono katalogu w ścieżce: { $path }
    [catalog-in-use] Nie udało się odczytać folderu kopii zapasowych: Katalog jest w użyciu
    [catalog-damaged] Nie udało się odczytać folderu kopii zapasowych: Katalog jest uszkodzony: { $technical-details }
   *[raw] Nie udało się odczytać folderu kopii zapasowych: { $technical-details }
}
backup-error-restore = { $kind ->
    [restore-from-itself] Katalog nie został przywrócony: Ten plik to sam katalog. Wybierz kopię zapasową
    [backup-missing] Katalog nie został przywrócony: Kopia zapasowa zniknęła: { $path }
    [damaged-copy] Katalog nie został przywrócony: Kopia różni się od oryginalnego pliku
    [catalog-unsupported-version] Katalog nie został przywrócony: Wersja schematu katalogu { $found } jest nowsza niż obsługiwana wersja { $supported }
    [catalog-not-found] Katalog nie został przywrócony: Nie znaleziono katalogu w ścieżce: { $path }
    [catalog-in-use] Katalog nie został przywrócony: Katalog jest w użyciu
    [catalog-damaged] Katalog nie został przywrócony: Katalog jest uszkodzony: { $technical-details }
   *[raw] Katalog nie został przywrócony: { $technical-details }
}
backup-catalog-open-status = { $kind ->
    [restore-from-itself] Katalog niedostępny, edycje nie będą zapisywane: Ten plik to sam katalog. Wybierz kopię zapasową
    [backup-missing] Katalog niedostępny, edycje nie będą zapisywane: Kopia zapasowa zniknęła: { $path }
    [damaged-copy] Katalog niedostępny, edycje nie będą zapisywane: Kopia różni się od oryginalnego pliku
    [catalog-unsupported-version] Katalog niedostępny, edycje nie będą zapisywane: Wersja schematu katalogu { $found } jest nowsza niż obsługiwana wersja { $supported }
    [catalog-not-found] Katalog niedostępny, edycje nie będą zapisywane: Nie znaleziono katalogu w ścieżce: { $path }
    [catalog-in-use] Katalog niedostępny, edycje nie będą zapisywane: Katalog jest w użyciu
    [catalog-damaged] Katalog niedostępny, edycje nie będą zapisywane: Katalog jest uszkodzony: { $technical-details }
   *[raw] Katalog niedostępny, edycje nie będą zapisywane: { $technical-details }
}
backup-catalog-open-problem = { $kind ->
    [restore-from-itself] Nie można otworzyć katalogu: Ten plik to sam katalog. Wybierz kopię zapasową
    [backup-missing] Nie można otworzyć katalogu: Kopia zapasowa zniknęła: { $path }
    [damaged-copy] Nie można otworzyć katalogu: Kopia różni się od oryginalnego pliku
    [catalog-unsupported-version] Nie można otworzyć katalogu: Wersja schematu katalogu { $found } jest nowsza niż obsługiwana wersja { $supported }
    [catalog-not-found] Nie można otworzyć katalogu: Nie znaleziono katalogu w ścieżce: { $path }
    [catalog-in-use] Nie można otworzyć katalogu: Katalog jest w użyciu
    [catalog-damaged] Nie można otworzyć katalogu: Katalog jest uszkodzony: { $technical-details }
   *[raw] Nie można otworzyć katalogu: { $technical-details }
}
closing-backup-question = Utworzyć kopię zapasową katalogu przed zamknięciem?
closing-backup-accept = Utwórz kopię i zamknij
closing-backup-without = Zamknij bez kopii zapasowej
closing-backup-failed-title = Katalog nie został zarchiwizowany
closing-backup-close-anyway = Zamknij mimo to
closing-export-title = Zdjęcia są nadal eksportowane
closing-export-waiting-current = Lumenark zamknie się po bieżącym zdjęciu
closing-export-waiting = Lumenark zamknie się po eksporcie
closing-export-hint = Jeśli zatrzymasz teraz, możesz kontynuować z resztą następnym razem.
closing-work-finish = Zakończ, a potem zamknij
closing-work-stop = Zatrzymaj i zamknij
closing-work-cancel-hint = Nie zamykaj
updating-failed-title = Biblioteka nie została zarchiwizowana
updating-warning = Ta wersja Lumenark musi zaktualizować Twoją bibliotekę. Starsze wersje nie będą mogły jej później otworzyć, a bez kopii zapasowej nie możesz wrócić.
updating-continue = Aktualizuj bez kopii zapasowej
updating-close = Zamknij Lumenark
# { $name } is a raw chosen filename; { $time } is a raw formatted timestamp.
backup-restore-file-question = Przywrócić { $name }?
backup-restore-list-question = Przywrócić kopię zapasową z { $time }?
backup-restore-question-text = Biblioteka i wszystkie edycje wrócą do stanu sprzed tamtego czasu. Zmiany od tego czasu są tracone, chyba że przywrócisz kopię zapasową utworzoną teraz. Pliki zdjęć nie zmieniają się. Historia importu jest czyszczona, również importów które nie są zakończone.
backup-restore-accept = Przywróć
backup-restore-with-settings = Przywróć również ustawienia i presety
backup-restore-with-settings-hint = Dodaje również brakujące profile kolorów (ICC). Ustawienia kopii zapasowych pozostają bez zmian
backup-restore-missing-add-ons = Brakujące looki, profile aparatu i wtyczki są zawsze dodawane.
# One complete message owns all restore-report punctuation and word order.
# Presence keys are stable: zero/nonzero, missing/other, and none/present.
# { $count } and { $added } are numeric plural operands. { $added } is only an
# aggregate count: these legacy aggregate branches do not claim per-kind counts.
# { $damaged } is a raw path; { $problem } is rendered from its own stable status.
backup-restore-summary = Katalog przywrócony, z { $count ->
    [one] { $count } zdjęciem
    [few] { $count } zdjęciami
    [many] { $count } zdjęciami
   *[other] { $count } zdjęciami
}{ $damaged-kind ->
    [zero] { "" }
   *[nonzero] . Uszkodzony jest zachowany jako { $damaged }
}{ $settings-kind ->
    [missing] . Kopia zapasowa nie zawiera ustawień i presetów
   *[other] { "" }
}{ $problem-kind ->
    [none] { "" }
   *[present] . { $problem }
}{ $added-kind ->
    [zero] { "" }
   *[nonzero] . Dodano { $added ->
        [one] { $added } look, profil lub wtyczkę
        [few] { $added } looki, profile lub wtyczki
        [many] { $added } looków, profili lub wtyczek
       *[other] { $added } looki, profile lub wtyczki
    }
}
backup-settings-restore-failed = Ustawienia i presety nie zostały przywrócone: { $technical-details }
backup-add-ons-title = Niektóre zdjęcia mogą wyglądać inaczej
backup-add-ons-missing-label = Zdjęcia używają tych, ale nie ma ich na tym komputerze:
backup-add-ons-missing-help = Importuj looki i profile aparatu w „Lookach” w Wywoływaniu, a wtyczki zainstaluj w ustawieniach. Zdjęcia zachowują swoje edycje i później wyglądają jak wcześniej.
backup-add-ons-failed-label = Te są uszkodzone w kopii zapasowej lub nie mogły być zapisane:
backup-add-ons-other-versions-label = Te wtyczki są zainstalowane w innej wersji, która została zachowana:
backup-add-on-failure-look-list = lista looków
backup-add-on-failure-plugin-disabled-list = lista wtyczek które są wyłączone
# Raw names and freshly rendered stable failure descriptions use these complete
# list messages. The recursive `rest` value is never cached.
backup-add-on-list-one = { $name }
backup-add-on-list-two = { $first }, { $second }
backup-add-on-list-many = { $first }, { $rest }

# Shared with the parent Import session; integration keeps one copy of each.
# { $technical-details } is a raw, untranslated diagnostic, identified as
# technical details and never claimed as translated.
technical-details = Szczegóły techniczne: { $technical-details }

# One foreign develop field issue. { $property } and { $value } are raw,
# untranslated values. { $kind } is a stable app-side key. { $value-kind } is
# "zero" without a value and "nonzero" with one; the punctuation is in
# placeables so no quotation marks render literally.
develop-field-issue = { $property }: { $kind ->
    [invalid-value] nieprawidłowa wartość
    [out-of-range] poza obsługiwanym zakresem
    [duplicate-property] zduplikowana właściwość
    [unsupported-process-version] nieobsługiwana wersja procesu
    [missing-process-version] brakuje wersji procesu
    [conflicting-settings] konfliktowe ustawienia
    [native-graph-present] natywny graf edycji Lumenark ma pierwszeństwo
    [catalog-conflict] edycje katalogu wymagają jawnego potwierdzenia
   *[unsupported-field] nieobsługiwane pole wywoływania
}{ $value-kind ->
    [zero] { "" }
   *[nonzero] { " (" }{ $value }{ ")" }
}

# Shared count messages; integration keeps one copy of each. Photo-only counts
# use status-photo-count above.
status-video-count = { $count ->
    [one] { $count } film
    [few] { $count } filmy
    [many] { $count } filmów
   *[other] { $count } filmy
}
status-photo-and-video-count = { $photos ->
    [one] { $photos } zdjęcie
    [few] { $photos } zdjęcia
    [many] { $photos } zdjęć
   *[other] { $photos } zdjęcia
} i { $videos ->
    [one] { $videos } film
    [few] { $videos } filmy
    [many] { $videos } filmów
   *[other] { $videos } filmy
}

# Generic action labels shared by several Library dialogs.
action-save = Zapisz
action-add = Dodaj
action-delete = Usuń
action-edit = Edytuj
action-remove = Usuń
action-replace = Zastąp
action-rename = Zmień nazwę
action-change = Zmień
action-stop = Zatrzymaj
action-merge = Scal
library-stopping = Zatrzymywanie…

# Library module: the view, grid, loupe, and compare. Filenames, paths, and
# raw diagnostics are values, not translated fragments.
library-error-read = Nie udało się odczytać biblioteki: { $technical-details }
library-error-change = Nie udało się zmienić biblioteki: { $technical-details }
library-status-opening-video = Otwieranie { $filename } w odtwarzaczu wideo…
library-status-removed-from-folder = Usunięto z folderu: { $count ->
    [one] { $count } zdjęcie
    [few] { $count } zdjęcia
    [many] { $count } zdjęć
   *[other] { $count } zdjęcia
}
library-status-keyword-removed = Usunięto słowo kluczowe: { $count ->
    [one] { $count } zdjęcie
    [few] { $count } zdjęcia
    [many] { $count } zdjęć
   *[other] { $count } zdjęcia
}
library-not-available = Biblioteka jest niedostępna. Nadal możesz otwierać pojedyncze zdjęcia.
library-open-photo = Otwórz zdjęcie…
library-no-match = Żadne zdjęcie nie pasuje do filtra.
library-no-photos-here = Brak zdjęć. Przeciągnij kilka na folder, aby je dodać.
library-empty = Twoja biblioteka jest pusta
library-import-photos = Importuj zdjęcia…
library-copy-badge = Kopia { $variant }
library-new-feedback-badge = 💬 { $count } nowych
library-missing = Brakujące
library-open = Otwórz
library-export = Eksportuj…
library-export-hint = Eksportuj wybrane zdjęcia
library-edits-menu = Edycje
library-edits-menu-hint = Kopiuj i wklejaj edycje, używaj presetów lub resetuj
library-folders-menu = Foldery
library-change-capture-time = Zmień czas wykonania…
library-change-capture-time-hint = Jeśli zegar aparatu był błędny
library-remove-from-library = Usuń z biblioteki…
library-delete-from-disk = ⚠ Usuń z dysku…
library-delete-from-disk-hint = Przenieś oryginały, sidecary XMP i towarzyszy RAW+JPEG do kosza systemowego. To nie jest usunięcie tylko z katalogu
library-open-hint-video = Odtwórz ten film w domyślnym odtwarzaczu systemu
library-open-hint-awaited = Pokaż podgląd tego zdjęcia
library-open-hint-edit = Edytuj to zdjęcie
library-no-preview = Brak podglądu
library-missing-codec-heic = { $os ->
    [linux] Zdjęcia HEIC potrzebują libheif z dekoderem HEVC. W Fedorze zainstaluj libheif-freeworld z RPM Fusion; w Ubuntu i Debianie libheif1 i libheif-plugin-libde265. Następnie uruchom aplikację ponownie
    [windows] Zdjęcia HEIC potrzebują „HEIF Image Extensions” i „HEVC Video Extensions” ze Sklepu Microsoft. Następnie uruchom aplikację ponownie
    [macos] Zdjęcia HEIC potrzebują systemowego dekodera HEVC. Następnie uruchom aplikację ponownie
   *[other] Zdjęć HEIC nie można otworzyć w tym systemie
}
library-missing-codec-avif = { $os ->
    [linux] Zdjęcia AVIF potrzebują libheif z dekoderem AV1. Zainstaluj libheif i jego wtyczkę dekodera AV1 (nazwy pakietów różnią się zależnie od dystrybucji). Następnie uruchom aplikację ponownie
    [windows] Zdjęcia AVIF potrzebują zainstalowanego libheif z dekoderem AV1. Następnie uruchom aplikację ponownie
    [macos] Zdjęcia AVIF potrzebują zainstalowanego libheif z dekoderem AV1. Następnie uruchom aplikację ponownie
   *[other] Zdjęcia AVIF potrzebują zainstalowanego libheif z dekoderem AV1. Następnie uruchom aplikację ponownie
}
library-missing-codec-jxl = { $os ->
    [linux] Zdjęcia JPEG XL potrzebują libjxl. W Fedorze zainstaluj libjxl; w Ubuntu i Debianie libjxl0.7 lub libjxl0.11. Następnie uruchom aplikację ponownie
    [windows] Zdjęcia JPEG XL potrzebują libjxl. Zainstaluj bibliotekę JPEG XL dla swojego systemu operacyjnego, na przykład za pomocą Homebrew na macOS. Następnie uruchom aplikację ponownie
    [macos] Zdjęcia JPEG XL potrzebują libjxl. Zainstaluj bibliotekę JPEG XL dla swojego systemu operacyjnego, na przykład za pomocą Homebrew na macOS. Następnie uruchom aplikację ponownie
   *[other] Zdjęcia JPEG XL potrzebują libjxl. Zainstaluj bibliotekę JPEG XL dla swojego systemu operacyjnego, na przykład za pomocą Homebrew na macOS. Następnie uruchom aplikację ponownie
}
library-missing-codec-webp-decode = { $os ->
    [linux] Zdjęcia WebP potrzebują libwebp. W Fedorze zainstaluj libwebp; w Ubuntu i Debianie libwebp7. Następnie uruchom aplikację ponownie
    [windows] Zdjęcia WebP potrzebują libwebp. Zainstaluj bibliotekę WebP dla swojego systemu operacyjnego, na przykład za pomocą Homebrew na macOS. Następnie uruchom aplikację ponownie
    [macos] Zdjęcia WebP potrzebują libwebp. Zainstaluj bibliotekę WebP dla swojego systemu operacyjnego, na przykład za pomocą Homebrew na macOS. Następnie uruchom aplikację ponownie
   *[other] Zdjęcia WebP potrzebują libwebp. Zainstaluj bibliotekę WebP dla swojego systemu operacyjnego, na przykład za pomocą Homebrew na macOS. Następnie uruchom aplikację ponownie
}
library-missing-codec-webp-export = { $os ->
    [linux] Eksport WebP potrzebuje libwebp i libwebpmux. W Fedorze zainstaluj libwebp; w Ubuntu i Debianie libwebp7 i libwebpmux3. Następnie uruchom aplikację ponownie
    [windows] Eksport WebP potrzebuje libwebp i libwebpmux. Zainstaluj obie biblioteki WebP dla swojego systemu operacyjnego, na przykład za pomocą Homebrew na macOS. Następnie uruchom aplikację ponownie
    [macos] Eksport WebP potrzebuje libwebp i libwebpmux. Zainstaluj obie biblioteki WebP dla swojego systemu operacyjnego, na przykład za pomocą Homebrew na macOS. Następnie uruchom aplikację ponownie
   *[other] Eksport WebP potrzebuje libwebp i libwebpmux. Zainstaluj obie biblioteki WebP dla swojego systemu operacyjnego, na przykład za pomocą Homebrew na macOS. Następnie uruchom aplikację ponownie
}
library-not-for-videos = To działa tylko ze zdjęciami. Kliknij dwukrotnie film, aby go odtworzyć
library-back-to-grid = Wróć do siatki (Esc)
library-no-reference-photo = Brak zdjęcia referencyjnego
library-loading = Ładowanie…
library-reference = Referencja
library-candidate = Kandydat
library-previous-candidate = Poprzedni kandydat (klawisz strzałki w lewo)
library-next-candidate = Następny kandydat (klawisz strzałki w prawo)
library-right-filename = Prawo: { $filename }
library-no-photo-selected = Nie wybrano zdjęcia
library-back-to-grid-button = Wróć do siatki
library-previous-photo = Poprzednie zdjęcie (klawisz strzałki w lewo)
library-next-photo = Następne zdjęcie (klawisz strzałki w prawo)
library-position-of = { $position } z { $total }
library-grid = Siatka
library-error-compare-preview = Nie udało się zaktualizować podglądu porównania: { $technical-details }
library-error-preview-update = Nie udało się zaktualizować podglądu: { $technical-details }

# Library sidebar: places, folder and keyword trees, and their menus. Node
# names are user content and stay raw. { $shared } is "yes" or "no".
library-watch-folder = Obserwuj folder…
library-watch-folder-hint = Importuj nowe zdjęcia gdy tylko pojawią się w folderze, na przykład podczas robienia zdjęć podłączonym aparatem
library-find-similar = Znajdź podobne zdjęcia…
library-find-similar-hint = Porównuje jak wyglądają obecnie pokazane zdjęcia, na przykład aby znaleźć mniejsze kopie. Czyta każde zdjęcie raz, co może potrwać długo, ale nic się nie zmienia dopóki nie zdecydujesz
library-all-photos = Wszystkie zdjęcia
library-unsorted = Bez folderu
library-projects = Projekty
library-folders = Foldery
library-keywords = Słowa kluczowe
library-projects-empty = Utwórz projekt, aby zgrupować zbiór prac.
library-folders-empty = Utwórz folder, a następnie przeciągnij na niego zdjęcia.
library-keywords-empty = Wybierz zdjęcia, aby dodać do nich słowa kluczowe.
library-project-settings-title = Ustawienia projektu
library-default-develop-preset = Domyślny preset wywoływania
library-default-develop-preset-hint = Stosowany gdy zdjęcie bez edycji jest otwierane w tym projekcie
library-export-preset = Preset eksportu
library-export-preset-hint = Stosowany gdy zdjęcia tego projektu są eksportowane
library-project-disk-folder = Folder na dysku
library-project-disk-folder-hint = Dla plików tego projektu, takich jak nowe zdjęcia i eksporty. Istniejące pliki pozostają na swoim miejscu
library-project-disk-folder-none = Brak. Wybierz folder lub wpisz jego ścieżkę
library-project-disk-folder-note = Zawiera tylko pliki. Edycje, oceny i słowa kluczowe pozostają w bibliotece, więc kopia folderu ich nie zawiera.
library-project-originals-name = Podfolder na nowe zdjęcia
library-project-exports-name = Podfolder na eksporty
library-project-folder-used = Ten folder należy do projektu „{ $project }”, jest wewnątrz jego folderu lub go zawiera. Wybierz inny.
library-project-folder-names = Podfoldery potrzebują dwóch różnych nazw bez znaków takich jak / lub :
library-project-folder-missing = Ten folder i ten wokół niego nie istnieją lub ich dysk nie jest podłączony.
library-project-folder-relative = Wpisz pełną ścieżkę folderu.
library-project-folder-on-camera = Ten folder jest na aparacie lub karcie pamięci. Wybierz jeden na tym komputerze lub innym dysku.
library-project-folder-failed = Nie udało się utworzyć folderu: { $technical-details }
library-project-folder-lost = Folder tego projektu nie ma. Jego dysk może nie być podłączony. Jeśli został przeniesiony lub zmieniono nazwę, wybierz jego nowe miejsce i zapisz: zdjęcia o tej samej zawartości zostaną tam ponownie znalezione.
library-project-all-inside = Wszystkie zdjęcia tego projektu są w nim przechowywane
library-project-elsewhere = { $count } z { $total } zdjęć jest przechowywanych gdzie indziej
library-show-them = Pokaż je
library-only-elsewhere = Pokazywane są tylko zdjęcia poza folderem na dysku projektu
library-show-all-again = Pokaż wszystkie
library-status-already-in = Już w { $name }
library-status-added-to = Dodano { $count ->
    [one] { $count } zdjęcie
    [few] { $count } zdjęcia
    [many] { $count } zdjęć
   *[other] { $count } zdjęcia
} do { $name }
library-delete-smart-folder-title = Usunąć inteligentny folder { $name }?
library-delete-smart-folder-text = { $shared ->
    [yes] Wszystkie zdjęcia pozostają w bibliotece. Nie jest już tutaj synchronizowany, ale pozostaje w Hub i na innych komputerach. Możesz to cofnąć do zamknięcia Lumenark.
   *[no] Wszystkie zdjęcia pozostają w bibliotece. Możesz to cofnąć do zamknięcia Lumenark.
}
library-delete-folder-title = Usunąć folder { $name }?
library-delete-folder-text = { $shared ->
    [yes] Jego podfoldery również są usuwane. Wszystkie zdjęcia pozostają w bibliotece. Nie jest już tutaj synchronizowany, ale pozostaje w Hub i na innych komputerach. Możesz to cofnąć do zamknięcia Lumenark.
   *[no] Jego podfoldery również są usuwane. Wszystkie zdjęcia pozostają w bibliotece. Możesz to cofnąć do zamknięcia Lumenark.
}
library-delete-keyword-title = Usunąć słowo kluczowe { $name }?
library-delete-keyword-text = Jest usuwane ze wszystkich zdjęć, wraz ze słowami kluczowymi w środku. Zdjęcia pozostają w bibliotece. Możesz to cofnąć do zamknięcia Lumenark.
library-folders-hint = Foldery istnieją tylko w Lumenark. Zdjęcie może być w kilku z nich, a jego plik nigdy nie jest przenoszony
library-keywords-hint = Zdjęcie ze słowem kluczowym jest również znajdowane przez słowa kluczowe wokół niego
library-header-menu-hint = Zmień co jest wybrane poniżej
library-header-menu-disabled-hint = Najpierw wybierz coś poniżej
library-new-folder-hint = Nowy folder
library-new-keyword-hint = Nowe słowo kluczowe
library-shared-project-locked = Nie możesz zmienić tego udostępnionego projektu
library-shared-project-menu = Projekt udostępniony…
library-invite-members = Zaproś i członkowie…
library-members = Członkowie…
library-sync-now = Synchronizuj teraz
library-stop-sharing = Zatrzymaj udostępnianie…
library-leave = Opuść…
library-share = Udostępnij…
library-edit-rule = Edytuj regułę
library-project-settings-menu = Ustawienia projektu…
library-import-into-folder = Importuj do folderu…
library-new-subfolder = Nowy podfolder
library-new-keyword-inside = Nowe słowo kluczowe wewnątrz
library-move-to = Przenieś do
library-top-level = Najwyższy poziom
library-merge-into = Scal z
library-merge-into-hint = Zastąp to słowo kluczowe innym na wszystkich zdjęciach
library-delete-menu = Usuń…
library-none-choice = — brak —

# Library filter bar and smart-folder rule editing. { $color } is a stable
# app-side key (the canonical catalog value), not translated data.
library-search-hint = Szukaj
library-at-least = Co najmniej
library-flag-picks = Wybrane
library-flag-none = Bez flagi
library-flag-rejects = Odrzucone
library-flag-pick = Wybierz
library-flag-reject = Odrzuć
library-date-from = Od
library-date-to = do
library-any-time = Dowolny czas
library-last-days = Ostatnie { $days } dni
library-any-camera = Dowolny aparat
library-any-lens = Dowolny obiektyw
library-selected-cameras = { $count } aparatów
library-selected-lenses = { $count } obiektywów
library-clear-filter = Wyczyść filtr
library-shown-selected = Pokazano { $shown } z { $total }, wybrano { $selected }
library-select-all = Zaznacz wszystko
library-select-none = Nie zaznaczaj nic
library-save-as-smart-folder = Zapisz jako inteligentny folder
library-save-as-smart-folder-hint = Folder który zawsze zawiera obecnie pokazane zdjęcia i nowe które pasują
library-rule-of = Reguła { $name }:
library-rule-hint = Wybierz folder lub słowo kluczowe po lewej i filtr powyżej.
library-save-rule = Zapisz regułę
library-save-rule-disabled-hint = Inteligentny folder nie może być oparty na innym inteligentnym folderze
library-match-all = Wszystkie
library-match-all-hint = Wszystkie warunki muszą być spełnione (AND)
library-match-any = Dowolny
library-match-any-hint = Dowolny warunek może być spełniony (OR)
library-photo-size-hint = Rozmiar zdjęć
library-second-window-hint = Pokaż wybrane zdjęcie duże na innym ekranie
library-second-window = Drugie okno
library-focus-mode-hint = Pokaż tylko zdjęcie, bez paneli
library-focus-mode = Tryb skupienia
library-select-photo-first = Najpierw wybierz zdjęcie
library-compare = Porównaj
library-compare-hint = Porównaj dwa zdjęcia obok siebie
library-loupe = Lupa
library-loupe-hint = Pokaż wybrane zdjęcie duże
library-grid-hint = Pokaż małe zdjęcia
library-date-hint = Rok-miesiąc-dzień
library-color-label = { $color ->
    [red] Czerwony
    [orange] Pomarańczowy
    [yellow] Żółty
    [green] Zielony
    [blue] Niebieski
    [purple] Fioletowy
   *[magenta] Magenta
}

# Library details panel. Keyword paths and file names are user content.
library-select-photo-hint = Wybierz zdjęcie, aby je ocenić lub dodać do folderów.
library-double-click-hint = Kliknij dwukrotnie zdjęcie, aby je edytować, lub film, aby go odtworzyć.
library-edits-menu-button = Edycje ⏷
library-folders-menu-button = Foldery ⏷
library-shared-no-edit = Nie możesz edytować niektórych z tych zdjęć z projektów udostępnionych.
library-suggest-keywords = Sugeruj słowa kluczowe
library-suggest-keywords-hint = Pozwól AI znaleźć słowa kluczowe dla wybranych zdjęć
library-file-missing = Plik brakuje
library-file = Plik
library-jpeg = JPEG
library-taken = Wykonano
library-size = Rozmiar
# An example of a keyword below another one.
library-keyword-example-hint = Miejsca/Włochy
library-keyword-remove-hint = { $path }{ "\u000A" }Kliknij aby usunąć
library-keyword-removable = { $name } ✖
library-keyword-removable-count = { $name } ({ $count }) ✖
library-new-folder-button = + Nowy folder
library-remove-from-folder = Usuń z tego folderu
library-remove-from-folder-hint = Zdjęcie pozostaje w bibliotece i w swoich innych folderach

# Library capture-time dialog. Dates, offsets, and zone names are raw values;
# EXIF and XMP are technical tokens.
library-capture-time-title = Zmień czas wykonania { $count ->
    [one] { $count } zdjęcia
    [few] { $count } zdjęć
    [many] { $count } zdjęć
   *[other] { $count } zdjęć
}
library-capture-time-originals-stay = Oryginalne pliki pozostają bez zmian.
library-capture-time-local-unchanged = Lokalne wartości daty i czasu pozostają bez zmian.
library-unknown = Nieznany
library-new-utc-offset = Nowe przesunięcie UTC: { $offset }
library-capture-time-restore-original = Przywróć wartość oryginalnego pliku, wraz z jego przesunięciem i strefą.
library-capture-time-offset-error = Wpisz przesunięcie jak +02:00 lub -05:30, lub pozostaw puste
library-capture-time-exact-error = Wpisz datę i czas jak 2025-12-31 18:30:00
library-reset-to-original = Resetuj do oryginału
library-move-by-amount = Przesuń o wartość
library-move-by-amount-hint = Na przykład po podróży ze złą strefą czasową
library-later = Później
library-earlier = Wcześniej
library-days = Dni
library-hours = Godziny
library-minutes = Minuty
library-seconds = Sekundy
library-exact-time-of-photo = Wpisz dokładny czas zdjęcia
library-exact-time-hint = Na przykład z zegara na zdjęciu lub z innego aparatu
library-others-move-same = Pozostałe przesuwają się o tę samą wartość.
library-year-month-day-hours-minutes = Rok-miesiąc-dzień godziny:minuty
library-change-utc-offset = Zmień przesunięcie UTC
library-change-utc-offset-hint = Na przykład +02:00 lub -05:30. Nazwane strefy nie są konwertowane.
library-offset-empty-hint = Pozostaw puste gdy przesunięcie jest nieznane. Czasy lokalne pozostają bez zmian.
library-same-offset-all = To samo przesunięcie jest stosowane do każdego wybranego zdjęcia.
library-previous-photo-hint = Poprzednie zdjęcie
library-next-photo-hint = Następne zdjęcie
library-photo = Zdjęcie
library-now = Teraz
library-new = Nowe
library-stays-as-it-is = Pozostaje bez zmian
library-and-more = I { $count } więcej
library-no-time-to-change = Bez czasu do zmiany, więc pozostają bez zmian: { $count ->
    [one] { $count } zdjęcie
    [few] { $count } zdjęcia
    [many] { $count } zdjęć
   *[other] { $count } zdjęcia
}
library-status-capture-time-changed = Zmieniono czas wykonania: { $count ->
    [one] { $count } zdjęcie
    [few] { $count } zdjęcia
    [many] { $count } zdjęć
   *[other] { $count } zdjęcia
}
library-status-capture-time-offset-changed = Zmieniono przesunięcie czasu wykonania: { $count ->
    [one] { $count } zdjęcie
    [few] { $count } zdjęcia
    [many] { $count } zdjęć
   *[other] { $count } zdjęcia
}
library-status-capture-time-reset = Zresetowano czas wykonania: { $count ->
    [one] { $count } zdjęcie
    [few] { $count } zdjęcia
    [many] { $count } zdjęć
   *[other] { $count } zdjęcia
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
        [estimated] szacowane z modyfikacji pliku
        [edited] edytowane
       *[legacy] starsze
    }
    [offset-provenance] { $time } — { $offset }, { $provenance-kind ->
        [none] { "" }
        [exif] EXIF
        [xmp] XMP
        [estimated] szacowane z modyfikacji pliku
        [edited] edytowane
       *[legacy] starsze
    }
    [zone-provenance] { $time } — { $zone }, { $provenance-kind ->
        [none] { "" }
        [exif] EXIF
        [xmp] XMP
        [estimated] szacowane z modyfikacji pliku
        [edited] edytowane
       *[legacy] starsze
    }
   *[offset-zone-provenance] { $time } — { $offset }, { $zone }, { $provenance-kind ->
        [none] { "" }
        [exif] EXIF
        [xmp] XMP
        [estimated] szacowane z modyfikacji pliku
        [edited] edytowane
       *[legacy] starsze
    }
}

# Library comment thread. Author names and comment bodies are user content.
library-comments = Komentarze
library-comments-multiple = Komentarze są edytowane jedno zdjęcie na raz. Wybierz jedno zdjęcie, aby czytać i pisać jego komentarze.
library-comments-video = Filmy nie mają komentarzy w tej wersji.
library-no-comments-yet = Brak komentarzy.
library-comment-signed-hint = Nowe komentarze są podpisywane „{ $author }”. Zmień nazwę w ustawieniach Współpracy.
library-write-comment = Napisz komentarz
library-delete-comment-question = Usunąć ten komentarz?
library-status-comment-added = Dodano komentarz
library-status-comment-saved = Zapisano komentarz
library-status-comment-deleted = Usunięto komentarz

# Library description and custom-field editors. { $field } and { $name } are
# stable keys or raw user content; custom field labels are user content.
library-description-field = { $field ->
    [title] Tytuł
    [caption] Podpis
    [creator] Twórca
   *[copyright] Prawa autorskie
}
library-description-field-in-text = { $field ->
    [title] tytuł
    [caption] podpis
    [creator] twórca
   *[copyright] prawa autorskie
}
library-gps-location-in-text = Lokalizacja GPS
library-custom-field = Pole niestandardowe
library-custom-field-in-text = „{ $name }”
library-remove-field-hint = Usuń { $field }
library-status-description-changed = { $field-kind ->
    [fixed] { $field ->
        [title] Tytuł
        [caption] Podpis
        [creator] Twórca
        [location] GPS
       *[copyright] Prawa autorskie
    }
    [custom] { $name }
   *[custom-missing] Pole niestandardowe
} zmieniono: { $count ->
    [one] { $count } zdjęcie
    [few] { $count } zdjęcia
    [many] { $count } zdjęć
   *[other] { $count } zdjęcia
}
library-remove-field-question = Usunąć { $field } z { $count ->
    [one] { $count } zdjęcia
    [few] { $count } zdjęć
    [many] { $count } zdjęć
   *[other] { $count } zdjęć
}?
library-replace-field-question = Zastąpić { $field } w { $count ->
    [one] { $count } zdjęciu
    [few] { $count } zdjęciach
    [many] { $count } zdjęciach
   *[other] { $count } zdjęciach
}?
library-description-question-text = Niektóre już go mają.
library-fill-creator-copyright = Wypełnij twórcę i prawa autorskie
library-fill-creator-copyright-hint = Użyj tekstów z ustawień tam gdzie ich brakuje
library-status-creator-copyright-changed = Twórca i prawa autorskie: zmieniono { $count ->
    [one] { $count } zdjęcie
    [few] { $count } zdjęcia
    [many] { $count } zdjęć
   *[other] { $count } zdjęcia
}
library-custom-fields-button = Pola niestandardowe…
library-custom-fields-hint = Dodaj pola na inne informacje, takie jak klient lub numer zlecenia
library-fill-in-menu = Wypełnij ⏷
library-fill-in-hint = Użyj szablonu dla pól niestandardowych które nie mają jeszcze wartości
library-status-template-nothing = { $name }: nie było nic do wypełnienia
library-status-template-changed = { $name }: zmieniono { $count ->
    [one] { $count } zdjęcie
    [few] { $count } zdjęcia
    [many] { $count } zdjęć
   *[other] { $count } zdjęcia
}
library-error-gps-location = To nie jest lokalizacja GPS: użyj stopni jak 48.505, 2.26
library-different-values = Różne wartości
library-location-hint = Jak 48.505, 2.26
library-error-find-photos-without-metadata = Nie udało się znaleźć zdjęć bez metadanych: { $technical-details }
library-error-read-photos-metadata = Nie udało się odczytać metadanych zdjęć: { $technical-details }
library-template-added-hint = Dodano do zaimportowanych zdjęć które nie mają twórcy ani praw autorskich.
library-your-name-hint = Twoje imię
library-copyright-hint = © { "{year}" } Twoje imię
library-year-hint = { "{year}" } to rok w którym zdjęcie zostało zrobione.

# Library photo merging. { $kind } and { $projection } are stable app-side
# keys; file names are raw values.
library-merge-to-hdr = Scal do HDR…
library-merge-to-hdr-hint = Tworzy jedno zdjęcie ze zdjęć RAW tej samej sceny z różnymi ekspozycjami. Ma detale w jasnych i ciemnych partiach i można je edytować jak zdjęcie RAW
library-merge-to-panorama = Scal do Panoramy…
library-merge-to-panorama-hint = Tworzy jedno szerokie zdjęcie ze zdjęć RAW które się nakładają. Można je edytować jak zdjęcie RAW
library-status-merge-wait = Poczekaj aż pozostałe zdjęcia zostaną scalone
library-status-merge-select-two = Wybierz co najmniej dwa różne zdjęcia
library-merge-title = Scal { $count ->
    [one] { $count } zdjęcie
    [few] { $count } zdjęcia
    [many] { $count } zdjęć
   *[other] { $count } zdjęcia
} do { $kind ->
    [hdr] HDR
   *[panorama] panoramy
}
library-merge-saved-as = Jest zapisywane jako plik DNG obok zdjęć. One pozostają bez zmian.
library-merge-problem-raw-only = Tylko zdjęcia RAW mogą być scalane
library-merge-problem-too-many = Wybierz co najwyżej { $max } zdjęć
library-merge-problem-cameras = Zdjęcia pochodzą z różnych aparatów
library-status-merging = Scalanie zdjęć…
library-status-merging-stopped = Scalanie zostało zatrzymane
library-error-merge = Nie udało się scalić zdjęć: { $technical-details }
library-merge-progress = Scalanie zdjęć
library-hdr-description = Nowe zdjęcie wygląda jak to ze środkową ekspozycją, ale zachowuje detale w jasnych i ciemnych partiach. W Wywoływaniu obniż Ekspozycję i podnieś Cienie aby je pokazać.
library-hdr-align = Wyrównaj zdjęcia
library-hdr-align-hint = Dla zdjęć zrobionych bez statywu
library-hdr-remove-movement = Usuń ruch
library-hdr-remove-movement-hint = Używa tylko jednego zdjęcia gdzie coś się poruszyło, na przykład ludzie lub liście
library-panorama-description = Zdjęcia muszą się nakładać, najlepiej o jedną trzecią, i być zrobione z tego samego miejsca. Ich kolejność nie ma znaczenia.
library-projection = Projekcja
library-projection-name = { $projection ->
    [automatic] Automatyczna
    [perspective] Perspektywa
    [cylinder] Cylinder
   *[sphere] Sfera
}
library-projection-hint = { $projection ->
    [automatic] Wybiera projekcję na podstawie tego ile zdjęcia pokazują
    [perspective] Wszystkie proste linie pozostają proste. Dla wąskich widoków
    [cylinder] Pionowe linie pozostają proste. Dla szerokich widoków
   *[sphere] Dla widoków które są szerokie i wysokie, do wszystkiego dookoła
}
library-panorama-crop = Przytnij puste krawędzie
library-panorama-crop-hint = Krawędzie panoramy nie są proste. Bez tego części wokół niej są czarne
library-status-merged = Scalono do { $name }{ $not-aligned-kind ->
    [zero] { "" }
   *[nonzero] { ". " }{ $not-aligned ->
        [one] { $not-aligned } zdjęcie
        [few] { $not-aligned } zdjęcia
        [many] { $not-aligned } zdjęć
       *[other] { $not-aligned } zdjęcia
    } nie mogło być wyrównanych
}

# Library missing-file search. Paths and reasons are raw values. { $state } is
# "stopped" or "finished"; the *-kind arguments are "zero" or "nonzero".
library-find-missing-file = Znajdź brakujący plik…
library-find-missing-file-hint = Wybierz gdzie plik jest teraz. Inne brakujące zdjęcia które zostały przeniesione w ten sam sposób również zostaną znalezione
library-search-folder-button = Przeszukaj folder w poszukiwaniu brakujących plików…
library-search-folder-hint = Szuka wszystkich brakujących plików biblioteki w folderze i jego podfolderach, według nazwy i zawartości
library-missing-files = Brakujące pliki: { $count }
library-missing-files-hint = Ich pliki zostały przeniesione, zmieniono nazwę lub usunięto, lub ich dysk nie jest podłączony
library-show-only-these = Pokaż tylko te
library-status-wait-search-import = Poczekaj aż bieżące wyszukiwanie lub import się zakończy
library-status-looking-for-missing = Szukanie brakujących plików…
library-error-check-files = Nie udało się sprawdzić plików: { $technical-details }
library-error-no-file-found = Nie znaleziono ponownie pliku: { $technical-details }
library-stop-search = Zatrzymaj wyszukiwanie
library-progress-of = { $done } z { $total }
library-status-search-result = { $state ->
    [stopped] Wyszukiwanie zatrzymane
   *[finished] Wyszukiwanie zakończone
}: znaleziono ponownie { $found ->
    [one] { $found } zdjęcie
    [few] { $found } zdjęcia
    [many] { $found } zdjęć
   *[other] { $found } zdjęcia
}{ $companions-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $companions } JPEG zdjęć RAW
}{ $missing-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $missing } nadal brakuje
}{ $failed-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $failed } nie odczytano
}{ $details-kind ->
    [zero] { "" }
   *[nonzero] { ": " }{ $technical-details }
}
library-find-file-dialog-title = Znajdź { $name }
library-search-folder-dialog-title = Przeszukaj folder w poszukiwaniu brakujących plików

# Library RAW+JPEG pairs.
library-combine-pairs = Połącz RAW i JPEG
library-combine-pairs-hint = Wybrane zdjęcia RAW i JPEG lub HEIC o tej samej nazwie stają się jednym zdjęciem, jeśli są w tym samym folderze lub zostały zrobione w tym samym czasie. Pliki pozostają na swoim miejscu
library-separate-pairs = Rozdziel RAW i JPEG
library-separate-pairs-hint = JPEG staje się osobnym zdjęciem, z tymi samymi metadanymi ale bez edycji
library-error-find-pairs = Nie udało się znaleźć par RAW i JPEG: { $technical-details }
library-status-pairs-not-combined-copies = Nie połączono, ponieważ JPEG ma kopie wirtualne. Najpierw je usuń
library-status-pairs-none-selected = Nie wybrano zdjęć RAW i JPEG o tej samej nazwie
library-status-pairs-combined = Połączono RAW i JPEG: { $count ->
    [one] { $count } zdjęcie
    [few] { $count } zdjęcia
    [many] { $count } zdjęć
   *[other] { $count } zdjęcia
}
library-error-combine-pairs = Nie udało się połączyć RAW i JPEG: { $technical-details }
library-pair-question-title = Połączyć RAW i JPEG z { $count ->
    [one] { $count } zdjęcia
    [few] { $count } zdjęć
    [many] { $count } zdjęć
   *[other] { $count } zdjęć
}?
library-pair-question-text = Zdjęcie RAW i JPEG mają różne oceny, etykiety, flagi lub teksty, lub JPEG ma edycje. Które chcesz zachować? Słowa kluczowe i foldery obu są zachowywane.
action-combine = Połącz
library-pair-raw-choice = Te ze zdjęcia RAW
library-pair-raw-hint = Edycje zdjęcia JPEG są usuwane. Tej operacji nie można cofnąć.
library-pair-jpeg-choice = Te ze zdjęcia JPEG
library-pair-jpeg-hint = Jeśli ma edycje, zastępują one te ze zdjęcia RAW, które pozostają w historii. Mogą wyglądać inaczej na zdjęciu RAW.
library-error-separate-pairs = Nie udało się rozdzielić RAW i JPEG: { $technical-details }
library-status-pairs-separated = Rozdzielono RAW i JPEG: { $count ->
    [one] { $count } zdjęcie
    [few] { $count } zdjęcia
    [many] { $count } zdjęć
   *[other] { $count } zdjęcia
}{ $failed-kind ->
    [zero] { "" }
   *[nonzero] { ", " }nie powiodło się: { $failed }
}{ $details-kind ->
    [zero] { "" }
   *[nonzero] { ": " }{ $technical-details }
}

# Library similar-photo search and review. { $state } is "stopped", "no-new",
# "none", or "found"; { $choice } is "skip", "replace", or "keep-both"; the
# *-kind and sep-* arguments are stable app-side keys.
library-status-looking-for-similar = Szukanie podobnych zdjęć…
library-error-find-similar = Nie udało się znaleźć podobnych zdjęć: { $technical-details }
library-similar-photos-button = Podobne zdjęcia: { $count ->
    [one] { $count } grupa
    [few] { $count } grupy
    [many] { $count } grup
   *[other] { $count } grupy
}…
library-show-kept-button = Pokaż { $count ->
    [one] { $count } zdjęcie
    [few] { $count } zdjęcia
    [many] { $count } zdjęć
   *[other] { $count } zdjęcia
} zachowane wcześniej…
library-show-kept-hint = Zdecyduj ponownie o podobnych zdjęciach które chciałeś zachować
library-similar-stop-hint = Zdjęcia które już zostały porównane nie są czytane ponownie następnym razem
library-similar-progress-hint = Szukanie podobnych zdjęć
library-status-similar-found = { $state ->
    [stopped] Wyszukiwanie podobnych zdjęć zatrzymane. Następne kontynuuje stąd
    [no-new] Brak nowych podobnych zdjęć wśród { $count ->
        [one] { $count } zdjęcia
        [few] { $count } zdjęć
        [many] { $count } zdjęć
       *[other] { $count } zdjęć
    }
    [none] Brak podobnych zdjęć wśród { $count ->
        [one] { $count } zdjęcia
        [few] { $count } zdjęć
        [many] { $count } zdjęć
       *[other] { $count } zdjęć
    }
   *[found] { $groups ->
        [one] { $groups } grupa
        [few] { $groups } grupy
        [many] { $groups } grup
       *[other] { $groups } grupy
    } podobnych zdjęć wśród { $count ->
        [one] { $count } zdjęcia
        [few] { $count } zdjęć
        [many] { $count } zdjęć
       *[other] { $count } zdjęć
    }
}{ $kept-kind ->
    [zero] { "" }
   *[nonzero] { ", " }zachowano wcześniej: { $kept }
}{ $left-out-kind ->
    [zero] { "" }
   *[nonzero] { ", " }nie można porównać: { $left-out }
}
library-similar-choice-name = { $choice ->
    [skip] Usuń
    [replace] Zastąp
   *[keep-both] Zachowaj oba
}
library-similar-choice-description = { $choice ->
    [skip] Zachowaj tylko zdjęcie po lewej
    [replace] Plik prawego zdjęcia, edycje lewego
   *[keep-both] Oba pozostają i nie są znajdowane razem ponownie
}
library-similar-choice-key-hint = { $choice ->
    [skip] Zdjęcie po prawej jest usuwane z biblioteki gdy zastosujesz.
    [replace] Lewe zdjęcie zachowuje wszystko oprócz pliku. Wpis po prawej jest usuwany wraz ze swoimi edycjami. Poprzedni plik pozostaje na dysku.
   *[keep-both] Dopóki jedno z nich nie otrzyma innego pliku.
} Również klawisz { $number }
library-similar-choice-disabled-hint = Plik RAW i inny format nie mogą się wzajemnie zastępować, podobnie jak zdjęcia składające się z pliku RAW i JPEG
library-similar-kept-before = Zachowane wcześniej
library-similar-undecided = Nierozstrzygnięte
library-similar-stays = Pozostaje
library-similar-similar = Podobne
library-similar-better-hint = Pozostaje zamiast zdjęcia po lewej, a Ty decydujesz o tamtym później
library-similar-remove-rest = Usuń resztę
library-similar-remove-rest-hint = Usuń wszystkie zdjęcia tej grupy o których nie zdecydowałeś. Nic się nie dzieje zanim nie zastosujesz swoich wyborów
library-similar-measuring = Porównywanie ostrości…
library-similar-undecided-count = { $count } nierozstrzygniętych
library-similar-apply = Zastosuj wybory
library-similar-apply-confirm = Zastosuj wybory…
library-similar-apply-disabled-hint = Nie ma jeszcze wyborów. Nierozstrzygnięte zdjęcia pozostają
library-similar-decisions-summary = Usuń: { $removed } · Zastąp: { $replaced } · Zachowaj: { $kept }
library-status-similar-applied = Podobne zdjęcia: { $replaced-kind ->
    [zero] { "" }
   *[nonzero] zastąpiono: { $replaced }
}{ $removed-kind ->
    [zero] { "" }
   *[nonzero] { $sep-removed ->
        [yes] { ", " }
       *[no] { "" }
    }usunięto: { $removed }
}{ $kept-kind ->
    [zero] { "" }
   *[nonzero] { $sep-kept ->
        [yes] { ", " }
       *[no] { "" }
    }zachowano: { $kept }
}
library-similar-question-text = { $replaced-kind ->
    [zero] { "" }
   *[nonzero] { $replaced ->
        [one] { $replaced } zdjęcie
        [few] { $replaced } zdjęcia
        [many] { $replaced } zdjęć
       *[other] { $replaced } zdjęcia
    } użyje innego pliku i zachowa edycje.
}{ $removed-kind ->
    [zero] { "" }
   *[nonzero] { $sep-removed ->
        [yes] { " " }
       *[no] { "" }
    }{ $removed ->
        [one] { $removed } zdjęcie
        [few] { $removed } zdjęcia
        [many] { $removed } zdjęć
       *[other] { $removed } zdjęcia
    } zostanie usuniętych, wraz z kopiami wirtualnymi, edycjami, ocenami i słowami kluczowymi.
}{ $kept-kind ->
    [zero] { "" }
   *[nonzero] { $sep-kept ->
        [yes] { " " }
       *[no] { "" }
    }{ $kept ->
        [one] { $kept } zdjęcie
        [few] { $kept } zdjęcia
        [many] { $kept } zdjęć
       *[other] { $kept } zdjęcia
    } zostanie zachowanych i nie zostanie ponownie znalezionych jako podobne.
}
library-similar-close-question = Zamknąć bez stosowania { $count ->
    [one] { $count } wyboru
    [few] { $count } wyborów
    [many] { $count } wyborów
   *[other] { $count } wyborów
}?
library-similar-close-text = Wszystkie zdjęcia pozostają bez zmian.
action-close = Zamknij
library-similar-apply-question = Zastosować { $count ->
    [one] { $count } wybór
    [few] { $count } wybory
    [many] { $count } wyborów
   *[other] { $count } wybory
}?
action-apply = Zastosuj
library-similar-undo-hint = Możesz to cofnąć do zamknięcia Lumenark.
library-similar-undo-hover-hint = Możesz to cofnąć do zamknięcia Lumenark
library-similar-show-kept-button = Pokaż { $count } zachowanych wcześniej…
library-similar-show-kept-hint = Szukaj ponownie, z podobnymi zdjęciami które chciałeś zachować
library-similar-keep-files = Zachowaj usunięte pliki na dysku
library-similar-trash-files = Przenieś usunięte pliki do kosza
library-similar-trash-warning = ⚠ Oryginały, sidecary XMP i pliki JPEG zdjęć RAW opuszczają swoje foldery. Tej operacji nie można cofnąć, a wcześniejszych zmian biblioteki również nie będzie można cofnąć
library-status-similar-wait-loaded = Poczekaj aż oba zdjęcia zostaną wczytane, a następnie spróbuj ponownie
library-error-similar-save-edits = Nic się nie zmieniło, ponieważ zapisanie edycji nie powiodło się: { $technical-details }
library-similar-all-photos = Wszystkie zdjęcia
library-similar-all-photos-hint = Wróć do wszystkich zdjęć (Esc)
library-similar-group-of = Grupa { $group } z { $groups }, { $count ->
    [one] { $count } zdjęcie
    [few] { $count } zdjęcia
    [many] { $count } zdjęć
   *[other] { $count } zdjęcia
}
library-similar-identical = Pliki są identyczne
library-similar-look-alike = Wyglądają podobnie. To może być kopia lub inne zdjęcie tego samego obiektu
library-similar-not-compared = Nie porównano: { $count ->
    [one] { $count } zdjęcie
    [few] { $count } zdjęcia
    [many] { $count } zdjęć
   *[other] { $count } zdjęcia
}
library-similar-missing-files = Brakujące pliki: { $count }
library-similar-not-read = Nie odczytano
library-similar-apply-first = Najpierw zastosuj swoje wybory
library-similar-video = Film

# Library undo and redo. { $step } is the stable LibraryStepKind key; { $verb } and
# { $travel } are the stable keys "undo" or "redo".
library-undo = Cofnij
library-redo = Ponów
library-undo-hint = { $travel ->
    [undo] Cofnij
   *[redo] Ponów
}: { $step ->
    [add-to-folder] Dodawanie do folderu
    [remove-from-folder] Usuwanie z folderu
    [create-folder] Tworzenie folderu
    [create-smart-folder] Tworzenie inteligentnego folderu
    [create-project] Tworzenie projektu
    [project-settings] Ustawienia projektu
    [change-smart-folder] Zmiana inteligentnego folderu
    [move-folder] Przenoszenie folderu
    [rename-folder] Zmiana nazwy folderu
    [delete-folder] Usuwanie folderu
    [add-keyword] Dodawanie słowa kluczowego
    [create-keyword] Tworzenie słowa kluczowego
    [remove-keyword] Usuwanie słowa kluczowego
    [rename-keyword] Zmiana nazwy słowa kluczowego
    [move-keyword] Przenoszenie słowa kluczowego
    [merge-keywords] Scalanie słów kluczowych
    [delete-keyword] Usuwanie słowa kluczowego
    [custom-field] Pole niestandardowe
    [metadata-template] Szablon metadanych
    [remove-from-library] Usuwanie z biblioteki
    [resolve-similar] Decydowanie o podobnych zdjęciach
    [rating] Ocena
    [label] Etykieta
    [flag] Flaga
    [title] Tytuł
    [caption] Podpis
    [creator] Twórca
    [copyright] Prawa autorskie
    [location] Lokalizacja
    [creator-and-copyright] Twórca i prawa autorskie
    [capture-time] Czas wykonania
    [capture-time-offset] Przesunięcie czasu wykonania
    [import] Import
   *[reset-capture-time] Reset czasu wykonania
}
library-nothing-to-undo = { $travel ->
    [undo] Nie ma nic do cofnięcia
   *[redo] Nie ma nic do ponowienia
}
library-status-nothing-to-travel = { $travel ->
    [undo] Nie ma nic do cofnięcia w bibliotece
   *[redo] Nie ma nic do ponowienia w bibliotece
}
library-status-travel = { $verb ->
    [undo] Cofnięto
   *[redo] Ponowiono
}: { $step ->
    [add-to-folder] Dodawanie do folderu
    [remove-from-folder] Usuwanie z folderu
    [create-folder] Tworzenie folderu
    [create-smart-folder] Tworzenie inteligentnego folderu
    [create-project] Tworzenie projektu
    [project-settings] Ustawienia projektu
    [change-smart-folder] Zmiana inteligentnego folderu
    [move-folder] Przenoszenie folderu
    [rename-folder] Zmiana nazwy folderu
    [delete-folder] Usuwanie folderu
    [add-keyword] Dodawanie słowa kluczowego
    [create-keyword] Tworzenie słowa kluczowego
    [remove-keyword] Usuwanie słowa kluczowego
    [rename-keyword] Zmiana nazwy słowa kluczowego
    [move-keyword] Przenoszenie słowa kluczowego
    [merge-keywords] Scalanie słów kluczowych
    [delete-keyword] Usuwanie słowa kluczowego
    [custom-field] Pole niestandardowe
    [metadata-template] Szablon metadanych
    [remove-from-library] Usuwanie z biblioteki
    [resolve-similar] Decydowanie o podobnych zdjęciach
    [rating] Ocena
    [label] Etykieta
    [flag] Flaga
    [title] Tytuł
    [caption] Podpis
    [creator] Twórca
    [copyright] Prawa autorskie
    [location] Lokalizacja
    [creator-and-copyright] Twórca i prawa autorskie
    [capture-time] Czas wykonania
    [capture-time-offset] Przesunięcie czasu wykonania
    [import] Import
   *[reset-capture-time] Reset czasu wykonania
}{ $count-kind ->
    [nodes] { "" }
    [nothing] { ", " }nie ma już nic do zmiany
   *[count] { ", " }{ $count ->
        [one] { $count } zdjęcie
        [few] { $count } zdjęcia
        [many] { $count } zdjęć
       *[other] { $count } zdjęcia
    }
}

# Library removal and trash. Paths and reasons are raw values. { $note-kind } is
# "zero", "told", or "told-and-deleted".
library-undo-import-question = Cofnąć import { $count ->
    [one] { $count } zdjęcia
    [few] { $count } zdjęć
    [many] { $count } zdjęć
   *[other] { $count } zdjęć
}?
library-undo-import-text = Są usuwane z biblioteki wraz ze wszystkim co zmieniłeś od importu. Ich pliki pozostają na dysku, a zdjęcia które biblioteka miała wcześniej pozostają bez zmian. Ponowienie przywraca wszystko, dopóki nie zmienisz czegoś innego w bibliotece lub nie zamkniesz Lumenark.{ $note-kind ->
    [zero] { "" }
    [told] { " " }Inni z udostępnionym projektem są informowani, a ich pliki również pozostają.
   *[told-and-deleted] { " " }Inni z udostępnionym projektem są informowani, a pliki które otrzymali trafiają do ich kosza.
}
library-undo-import-confirm = Cofnij import
library-undo-import-decline = Zachowaj zdjęcia
library-remove-question = Usunąć { $count ->
    [one] { $count } zdjęcie
    [few] { $count } zdjęcia
    [many] { $count } zdjęć
   *[other] { $count } zdjęcia
} z biblioteki?
library-remove-text = Ich edycje, oceny i słowa kluczowe są usuwane. Możesz to cofnąć do zamknięcia Lumenark. Pliki pozostają na dysku. Aby ukryć zdjęcia tylko tutaj, usuń je z folderu.{ $note-kind ->
    [zero] { "" }
    [told] { " " }Inni z udostępnionym projektem są informowani, a ich pliki również pozostają.
   *[told-and-deleted] { " " }Inni z udostępnionym projektem są informowani, a pliki które otrzymali trafiają do ich kosza.
}
library-remove-confirm = Usuń z biblioteki
library-status-removed-from-library = Usunięto { $count ->
    [one] { $count } zdjęcie
    [few] { $count } zdjęcia
    [many] { $count } zdjęć
   *[other] { $count } zdjęcia
} z biblioteki
library-error-save-edits = Nie udało się zapisać edycji: { $technical-details }
library-trash-question = Przenieść { $count ->
    [one] { $count } zdjęcie
    [few] { $count } zdjęcia
    [many] { $count } zdjęć
   *[other] { $count } zdjęcia
} do kosza?
library-trash-text = Oryginalne zdjęcia, istniejące sidecary XMP (obie konwencje nazewnictwa) i towarzysze RAW+JPEG wraz ze swoimi sidecarami zostaną przeniesione do kosza systemowego, nie usunięte na stałe. Po pomyślnym przeniesieniu wszystkich plików zdjęcia jego wpisy w katalogu, edycje, oceny i słowa kluczowe są usuwane. Udostępnione oryginały z niewybranymi kopiami wirtualnymi są pomijane. Jeśli importy, obserwowane foldery, eksporty, zapisywanie sidecarów lub ładowanie zdjęć są aktywne, Lumenark prosi o poczekanie i ponowienie. Lumenark nie może cofnąć tej operacji i czyści historię cofania/ponawiania biblioteki. Jeśli plik się nie powiedzie, wcześniejsze pliki mogą już być w koszu; raport je wymienia. Odzyskaj przez system operacyjny i zaimportuj ponownie{ $note-kind ->
    [zero] { "" }
    [told] { " " }Inni z udostępnionym projektem są informowani, a ich pliki również pozostają.
   *[told-and-deleted] { " " }Inni z udostępnionym projektem są informowani, a pliki które otrzymali trafiają do ich kosza.
}
action-move-to-trash = Przenieś do kosza
library-trash-warning = ⚠ Pliki opuszczają swoje bieżące foldery. To jest oddzielne od usunięcia tylko z katalogu
library-error-trash-save-edits = Pliki nie zostały przeniesione, ponieważ zapisanie edycji nie powiodło się: { $technical-details }
library-error-files-not-moved-busy = Pliki nie zostały przeniesione: Poczekaj aż importy, obserwowane foldery, eksporty, zapisywanie sidecarów i ładowanie zdjęć się zakończą, a następnie spróbuj ponownie
library-status-trash = { $removed-kind ->
    [zero] Nie usunięto zdjęć z biblioteki
   *[nonzero] Przeniesiono { $removed ->
        [one] { $removed } zdjęcie
        [few] { $removed } zdjęcia
        [many] { $removed } zdjęć
       *[other] { $removed } zdjęcia
    } do kosza
}{ $failed-kind ->
    [zero] { " (" }pliki: { $files }{ ")" }
   *[nonzero] { "; " }{ $failed ->
        [one] nie powiodło się: { $failed } zdjęcie
        [few] nie powiodło się: { $failed } zdjęcia
        [many] nie powiodło się: { $failed } zdjęć
       *[other] nie powiodło się: { $failed } zdjęcia
    }
}{ $details-kind ->
    [zero] { "" }
   *[nonzero] { ": " }{ $problem-kind ->
        [refresh-failed] Pliki zostały przeniesione, ale odświeżenie biblioteki nie powiodło się: { $technical-details }
        [recheck-photo-failed] Nie można ponownie sprawdzić zdjęcia przed przetwarzaniem: { $technical-details }
        [changed-before-processing] Katalog lub pliki zmieniły się przed przetwarzaniem. Jego wpisy zostały zachowane; ponów operację kosza
        [catalog-changed-during-move] Katalog zmienił się podczas przenoszenia plików. Jego wpisy zostały zachowane; nie przeniesiono dalszych plików
        [recheck-catalog-failed] Nie można ponownie sprawdzić katalogu podczas przenoszenia plików: { $technical-details }. Jego wpisy zostały zachowane; nie przeniesiono dalszych plików
        [move-failed] Nie można przenieść { $problem-path } do kosza: { $technical-details }
        [catalog-changed-retry] Katalog zmienił się podczas przenoszenia plików. Jego wpisy zostały zachowane; ponów operację kosza
        [catalog-remove-failed] Pliki zostały przeniesione do kosza, ale usunięcie wpisów katalogu nie powiodło się: { $technical-details }
        [same-file-as-companion] Oryginał i jego towarzysz to ten sam plik
        [compare-companion-failed] Nie można porównać oryginału i jego towarzysza: { $technical-details }
        [inspect-sidecars-failed] Nie można sprawdzić sidecarów dla { $problem-path }: { $technical-details }
        [sidecar-cataloged-as-photo] Sidecar { $problem-path } jest również skatalogowany jako zdjęcie { $problem-other }
        [check-sidecar-cataloged-failed] Nie można sprawdzić czy sidecar { $problem-path } jest skatalogowany: { $technical-details }
        [check-sidecar-ownership-failed] Nie można sprawdzić własności sidecara dla { $problem-path }: { $technical-details }
        [sidecar-shared] Sidecar { $problem-path } jest również używany przez { $problem-other }; wybierz każde zdjęcie które go współdzieli
        [file-shared] { $problem-path } jest również używany przez { $problem-other } (ID katalogu { $problem-catalog-id }). Wybierz każdą kopię wirtualną i odniesienie przed przeniesieniem do kosza
        [not-regular-file] { $problem-path } nie jest zwykłym plikiem
        [file-missing] { $problem-path } brakuje
        [file-inaccessible] Nie można uzyskać dostępu do { $problem-path }: { $technical-details }
        [check-shared-failed] Nie można sprawdzić czy { $problem-path } jest współdzielony: { $technical-details }
        [duplicate-path-in-plan] { $problem-path } ma więcej niż jedną ścieżkę w planie usuwania; nie przeniesiono pliku dla dotkniętych jednostek
        [same-file-check-failed] Nie można sprawdzić czy { $problem-path } i { $problem-other } to ten sam plik: { $technical-details }; nie przeniesiono pliku dla dotkniętych jednostek
       *[raw] { $technical-details }
    }
}
library-trash-report-title = ⚠ Operacja kosza wymaga uwagi
library-trash-report-text = Zdjęcia które się nie powiodły pozostają w bibliotece. Już przeniesione pliki są w koszu systemowym i Lumenark nie może ich cofnąć
library-trash-failure = { $path }{ "\u000A" }Szczegóły techniczne: { $problem-kind ->
    [refresh-failed] Pliki zostały przeniesione, ale odświeżenie biblioteki nie powiodło się: { $technical-details }
    [recheck-photo-failed] Nie można ponownie sprawdzić zdjęcia przed przetwarzaniem: { $technical-details }
    [changed-before-processing] Katalog lub pliki zmieniły się przed przetwarzaniem. Jego wpisy zostały zachowane; ponów operację kosza
    [catalog-changed-during-move] Katalog zmienił się podczas przenoszenia plików. Jego wpisy zostały zachowane; nie przeniesiono dalszych plików
    [recheck-catalog-failed] Nie można ponownie sprawdzić katalogu podczas przenoszenia plików: { $technical-details }. Jego wpisy zostały zachowane; nie przeniesiono dalszych plików
    [move-failed] Nie można przenieść { $problem-path } do kosza: { $technical-details }
    [catalog-changed-retry] Katalog zmienił się podczas przenoszenia plików. Jego wpisy zostały zachowane; ponów operację kosza
    [catalog-remove-failed] Pliki zostały przeniesione do kosza, ale usunięcie wpisów katalogu nie powiodło się: { $technical-details }
    [same-file-as-companion] Oryginał i jego towarzysz to ten sam plik
    [compare-companion-failed] Nie można porównać oryginału i jego towarzysza: { $technical-details }
    [inspect-sidecars-failed] Nie można sprawdzić sidecarów dla { $problem-path }: { $technical-details }
    [sidecar-cataloged-as-photo] Sidecar { $problem-path } jest również skatalogowany jako zdjęcie { $problem-other }
    [check-sidecar-cataloged-failed] Nie można sprawdzić czy sidecar { $problem-path } jest skatalogowany: { $technical-details }
    [check-sidecar-ownership-failed] Nie można sprawdzić własności sidecara dla { $problem-path }: { $technical-details }
    [sidecar-shared] Sidecar { $problem-path } jest również używany przez { $problem-other }; wybierz każde zdjęcie które go współdzieli
    [file-shared] { $problem-path } jest również używany przez { $problem-other } (ID katalogu { $problem-catalog-id }). Wybierz każdą kopię wirtualną i odniesienie przed przeniesieniem do kosza
    [not-regular-file] { $problem-path } nie jest zwykłym plikiem
    [file-missing] { $problem-path } brakuje
    [file-inaccessible] Nie można uzyskać dostępu do { $problem-path }: { $technical-details }
    [check-shared-failed] Nie można sprawdzić czy { $problem-path } jest współdzielony: { $technical-details }
    [duplicate-path-in-plan] { $problem-path } ma więcej niż jedną ścieżkę w planie usuwania; nie przeniesiono pliku dla dotkniętych jednostek
    [same-file-check-failed] Nie można sprawdzić czy { $problem-path } i { $problem-other } to ten sam plik: { $technical-details }; nie przeniesiono pliku dla dotkniętych jednostek
   *[raw] { $technical-details }
}{ $moved-kind ->
    [zero] { "" }
   *[nonzero] { "\u000A" }Już przeniesiono do kosza:{ $moved }
}
library-trash-see-report = Zobacz raport
# problem-kind is a stable TrashProblem key; problem-path, problem-other, and
# problem-catalog-id are raw payloads; technical-details is the raw OS or
# service diagnostic. The "Technical details: " prefix matches the previous
# TechnicalDetails wrapper used at the refresh-error display site.
trash-problem-text = Szczegóły techniczne: { $problem-kind ->
    [refresh-failed] Pliki zostały przeniesione, ale odświeżenie biblioteki nie powiodło się: { $technical-details }
    [recheck-photo-failed] Nie można ponownie sprawdzić zdjęcia przed przetwarzaniem: { $technical-details }
    [changed-before-processing] Katalog lub pliki zmieniły się przed przetwarzaniem. Jego wpisy zostały zachowane; ponów operację kosza
    [catalog-changed-during-move] Katalog zmienił się podczas przenoszenia plików. Jego wpisy zostały zachowane; nie przeniesiono dalszych plików
    [recheck-catalog-failed] Nie można ponownie sprawdzić katalogu podczas przenoszenia plików: { $technical-details }. Jego wpisy zostały zachowane; nie przeniesiono dalszych plików
    [move-failed] Nie można przenieść { $problem-path } do kosza: { $technical-details }
    [catalog-changed-retry] Katalog zmienił się podczas przenoszenia plików. Jego wpisy zostały zachowane; ponów operację kosza
    [catalog-remove-failed] Pliki zostały przeniesione do kosza, ale usunięcie wpisów katalogu nie powiodło się: { $technical-details }
    [same-file-as-companion] Oryginał i jego towarzysz to ten sam plik
    [compare-companion-failed] Nie można porównać oryginału i jego towarzysza: { $technical-details }
    [inspect-sidecars-failed] Nie można sprawdzić sidecarów dla { $problem-path }: { $technical-details }
    [sidecar-cataloged-as-photo] Sidecar { $problem-path } jest również skatalogowany jako zdjęcie { $problem-other }
    [check-sidecar-cataloged-failed] Nie można sprawdzić czy sidecar { $problem-path } jest skatalogowany: { $technical-details }
    [check-sidecar-ownership-failed] Nie można sprawdzić własności sidecara dla { $problem-path }: { $technical-details }
    [sidecar-shared] Sidecar { $problem-path } jest również używany przez { $problem-other }; wybierz każde zdjęcie które go współdzieli
    [file-shared] { $problem-path } jest również używany przez { $problem-other } (ID katalogu { $problem-catalog-id }). Wybierz każdą kopię wirtualną i odniesienie przed przeniesieniem do kosza
    [not-regular-file] { $problem-path } nie jest zwykłym plikiem
    [file-missing] { $problem-path } brakuje
    [file-inaccessible] Nie można uzyskać dostępu do { $problem-path }: { $technical-details }
    [check-shared-failed] Nie można sprawdzić czy { $problem-path } jest współdzielony: { $technical-details }
    [duplicate-path-in-plan] { $problem-path } ma więcej niż jedną ścieżkę w planie usuwania; nie przeniesiono pliku dla dotkniętych jednostek
    [same-file-check-failed] Nie można sprawdzić czy { $problem-path } i { $problem-other } to ten sam plik: { $technical-details }; nie przeniesiono pliku dla dotkniętych jednostek
   *[raw] { $technical-details }
}

# Library sidecar writing and re-import. Paths, property names, values, and
# reasons are raw. The *-kind arguments are "zero" or "nonzero".
library-save-sidecars = Zapisz edycje i metadane do sidecara
library-save-sidecars-hint = Tworzy lub aktualizuje plik XMP obok każdego zdjęcia. Inne aplikacje mogą odczytywać z niego oceny, słowa kluczowe, tytuły i więcej. Edycje są dołączone, ale tylko Lumenark je rozumie
library-reimport-sidecars = Importuj ponownie metadane z sidecara…
library-error-find-sidecar-changes = Nie udało się znaleźć zmian dla sidecarów: { $technical-details }
library-error-write-sidecars = Nie udało się zapisać sidecarów: { $technical-details }
library-status-sidecars-not-written = { $count ->
    [one] { $count } sidecar nie zapisany, zobacz ustawienia
    [few] { $count } sidecary nie zapisane, zobacz ustawienia
    [many] { $count } sidecarów nie zapisanych, zobacz ustawienia
   *[other] { $count } sidecary nie zapisane, zobacz ustawienia
}{ $details-kind ->
    [zero] { "" }
   *[nonzero] { ": " }{ $technical-details }
}
library-status-sidecars-unread = { $count ->
    [one] { $count } sidecar z innymi metadanymi nie nadpisany, zobacz ustawienia
    [few] { $count } sidecary z innymi metadanymi nie nadpisane, zobacz ustawienia
    [many] { $count } sidecarów z innymi metadanymi nie nadpisanych, zobacz ustawienia
   *[other] { $count } sidecary z innymi metadanymi nie nadpisane, zobacz ustawienia
}
library-error-sidecars-save-edits = Sidecary nie zapisane, ponieważ zapisanie edycji nie powiodło się: { $technical-details }
library-status-saving-sidecars = Zapisywanie sidecarów…
library-error-save-sidecars = Nie udało się zapisać sidecarów: { $technical-details }
library-status-sidecars-saved = Sidecary: zapisano { $saved }{ $empty-kind ->
    [zero] { "" }
   *[nonzero] { ", " }bez niczego do zapisania: { $empty }
}{ $copies-kind ->
    [zero] { "" }
   *[nonzero] { ", " }nie zapisano, ponieważ kopie wirtualne nie mają sidecara: { $copies }
}{ $unread-kind ->
    [zero] { "" }
   *[nonzero] { ", " }z innymi metadanymi nie nadpisano: { $unread }
}{ $failed-kind ->
    [zero] { "" }
   *[nonzero] { ", " }nie powiodło się: { $failed }
}{ $details-kind ->
    [zero] { "" }
   *[nonzero] { ": " }{ $technical-details }
}
library-overwrite-question = Nadpisać sidecary { $count ->
    [one] { $count } zdjęcia
    [few] { $count } zdjęć
    [many] { $count } zdjęć
   *[other] { $count } zdjęć
}?
library-overwrite-text = Te pliki zawierają oceny, słowa kluczowe, tytuły lub edycje których nie ma w bibliotece. Te standardowe wartości mogą zostać utracone jeśli nadpiszesz pliki. Aby je zachować, anuluj i najpierw zaimportuj ponownie metadane. Edycje innych aplikacji pozostają w plikach. Nieznane lub nowsze komentarze nadal blokują nadpisywanie; zaimportuj je jawnie ponownie aby wątki mogły być scalone.
action-overwrite = Nadpisz
library-error-overwrite-sidecars = Nie udało się nadpisać sidecarów: { $technical-details }
library-overwrite-sidecars-question = Nadpisać sidecary?
library-overwrite-sidecars-text = Oceny, słowa kluczowe, tytuły i inne standardowe wartości które istnieją tylko w tych plikach mogą zostać utracone. Edycje innych aplikacji pozostają w plikach. Nieznane lub nowsze komentarze nadal blokują nadpisywanie i wymagają jawnego ponownego importu aby wątki mogły być scalone.
library-reimport-question = Importować ponownie metadane z sidecarów?
library-reimport-text = Standardowe metadane w bibliotece, takie jak oceny i słowa kluczowe, są zastępowane tymi z sidecarów XMP. Tej operacji nie można cofnąć. Edycje są zastępowane tylko jeśli Lumenark je zapisał i pozostają w historii. Komentarze są scalane według stabilnego ID i rewizji zamiast zastępowane; nieczytelne koperty komentarzy są raportowane i nie są częściowo importowane.
action-reimport = Importuj ponownie
library-reimport-preview-question = Importować ponownie { $count ->
    [one] { $count } zdjęcie
    [few] { $count } zdjęcia
    [many] { $count } zdjęć
   *[other] { $count } zdjęcia
}?
library-reimport-preview-text = Standardowe i niestandardowe metadane są zastępowane tym ponownym importem. Komentarze są scalane według stabilnego ID i rewizji, więc wpisy unikalne dla którejkolwiek strony przetrwają; nieczytelna koperta jest raportowana bez częściowego importowania jej wpisów. Przejrzyj mapowania obcego wywoływania i wszystkie problemy kompatybilności. Potwierdzone obce mapowania zmieniają tylko swoje odpowiadające kontrolki globalne; niepowiązane edycje wywoływania i obcy XMP są zachowywane.
library-error-preview-reimport = Nie udało się wyświetlić podglądu ponownego importu: { $technical-details }
library-error-reimport = Nie udało się zaimportować ponownie metadanych: { $technical-details }
library-status-reimport = Metadane: zaimportowano ponownie { $replaced }{ $without-kind ->
    [zero] { "" }
   *[nonzero] { ", " }bez sidecara: { $without }
}{ $orphaned-kind ->
    [zero] { "" }
   *[nonzero] { ", " }bez edycji, które należą do usuniętej kopii: { $orphaned }
}{ $developed-kind ->
    [zero] { "" }
   *[nonzero] { ", " }obce mapowania wywoływania: { $developed }
}{ $comments-kind ->
    [zero] { "" }
   *[nonzero] { ", " }z komentarzami nie zaimportowanymi: { $comments }
}{ $failed-kind ->
    [zero] { "" }
   *[nonzero] { ", " }nie powiodło się: { $failed }
}{ $details-kind ->
    [zero] { "" }
   *[nonzero] { ": " }{ $technical-details }
}
library-sidecar-native-graph = Natywny graf Lumenark ma pierwszeństwo nad obcymi ustawieniami.
library-sidecar-custom-metadata = Metadane niestandardowe
library-sidecar-custom-metadata-issue = { $field }: { $kind ->
    [invalid-envelope] Nieprawidłowa koperta metadanych niestandardowych
    [unsupported-version] Nieobsługiwana wersja metadanych niestandardowych
    [invalid-definition] Nieprawidłowa definicja pola niestandardowego
    [unsupported-definition] Nieobsługiwana definicja pola niestandardowego
    [definition-conflict] Konfliktowa definicja pola niestandardowego
    [duplicate-field] Zduplikowane pole niestandardowe
   *[invalid-value] Nieprawidłowa wartość pola niestandardowego
}
library-sidecar-comments-not-imported = Komentarze nie zaimportowane: { $reason }
library-sidecar-assumed-process = założono Proces 2012
library-sidecar-unknown-process = nieznany
library-sidecar-mapping-summary = { $source } — mapowanie w{ $mapping-version }, proces { $process }. Mapowania parametrów nie są gwarancją identyczności pikseli.
library-sidecar-not-read = Sidecary nie odczytane
library-sidecar-settings-text = Zapisuj sidecary XMP obok zdjęć
library-sidecar-settings-hint = Inne aplikacje mogą odczytywać z nich oceny, słowa kluczowe, tytuły i więcej. Edycje są dołączone, ale tylko Lumenark je rozumie. To również tworzy pliki dla zdjęć które już są w bibliotece.
library-sidecar-naming = Nazwy nowych plików
library-sidecar-naming-with-extension = photo.cr3.xmp (darktable, digiKam)
library-sidecar-naming-without-extension = photo.xmp (Lightroom, Capture One)
library-sidecar-writing = Zapisywanie sidecarów…
library-sidecar-missing-photos = { $count ->
    [one] Nie znaleziono { $count } zdjęcia. Podłącz ich dysk aby zapisać sidecary.
    [few] Nie znaleziono { $count } zdjęć. Podłącz ich dysk aby zapisać sidecary.
    [many] Nie znaleziono { $count } zdjęć. Podłącz ich dysk aby zapisać sidecary.
   *[other] Nie znaleziono { $count } zdjęć. Podłącz ich dysk aby zapisać sidecary.
}
library-sidecar-not-written = Nie zapisano
library-sidecar-unread-title = Zawierają metadane których nie ma w bibliotece
library-sidecar-unread-hint = Aby je zachować, wybierz zdjęcia w bibliotece i zaimportuj ponownie ich metadane.
action-try-again = Spróbuj ponownie
library-sidecar-overwrite = Nadpisz…

# Library gallery feedback. Author and gallery names are user content.
library-feedback-new = Nowe opinie z galerii: { $count ->
    [one] { $count } zdjęcie
    [few] { $count } zdjęcia
    [many] { $count } zdjęć
   *[other] { $count } zdjęcia
}
library-error-feedback-ask = Nie udało się zapytać o opinie galerii: { $technical-details }
library-error-feedback-store = Nie udało się zapisać zmiany: { $technical-details }
library-status-feedback-hidden = Odwiedzający już tego nie widzą
library-status-feedback-shown = Odwiedzający widzą to ponownie
library-error-feedback-change-visible = Nie udało się zmienić co widzą odwiedzający: { $technical-details }
library-error-feedback-change-visible-not-found = Nie udało się zmienić co widzą odwiedzający: Hub nie mógł tego zrobić: Hub tego nie zna
library-status-feedback-one-new = Jeden nowy komentarz lub ocena w Twoich galeriach
library-status-feedback-new = { $count } nowych komentarzy lub ocen w Twoich galeriach
library-error-feedback-store-gallery = Nie udało się zapisać opinii galerii: { $technical-details }
library-error-feedback-read = Nie udało się odczytać opinii galerii: { $technical-details }
library-error-feedback-store-seen = Nie udało się zapisać co widziałeś: { $technical-details }
library-status-feedback-busy = Lumenark pyta Hub. Spróbuj ponownie za chwilę
library-status-feedback-connect-hub = Najpierw połącz się z Hub, w Ustawieniach na stronie Współpraca
library-feedback-from-galleries = Z galerii
library-feedback-average = ★ { $average } od { $count } odwiedzających
action-use = Użyj
library-feedback-use-hint = Daj zdjęciu to samo sam
library-feedback-used-hint = Zdjęcie ma to samo od Ciebie
library-feedback-visitor = Odwiedzający
library-feedback-author-hint = „{ $author }”, odwiedzający galerii „{ $gallery }”, { $time }
library-feedback-new-badge = Nowe
library-feedback-gallery = Galeria „{ $gallery }”
library-feedback-hidden = Ukryte
action-show-again = Pokaż ponownie
library-feedback-show-again-hint = Wszyscy odwiedzający galerii widzą to ponownie
action-hide = Ukryj
library-feedback-hide-hint = Żaden odwiedzający galerii już tego nie widzi

# Library shared projects. Project, member, and author names are user content;
# { $problem } and { $reason } are raw service diagnostics. { $rights } is a
# stable app-side key; the *-kind arguments are stable app-side keys.
library-status-shared-no-access = Nie masz już dostępu do „{ $name }”. Pozostaje na tym komputerze dopóki go nie usuniesz
library-status-received-changes = Otrzymano zmiany { $count ->
    [one] { $count } zdjęcia
    [few] { $count } zdjęć
    [many] { $count } zdjęć
   *[other] { $count } zdjęć
} w „{ $name }”
library-status-removed-for-everyone = Ktoś usunął { $count ->
    [one] { $count } zdjęcie
    [few] { $count } zdjęcia
    [many] { $count } zdjęć
   *[other] { $count } zdjęcia
} dla wszystkich. Pliki są w koszu
library-error-read-shared-projects = Nie udało się odczytać projektów udostępnionych: { $technical-details }
library-error-shared-not-synced = Projekty udostępnione nie są synchronizowane: { $technical-details }
library-shared-removed-by = { $by } usunął to zdjęcie z projektu udostępnionego
library-shared-removed-note = Nadal jest na tym komputerze. To co z nim zrobisz nie jest wysyłane do innych.
library-shared-removed-hint = Jego udostępnione edycje, oceny i opisy zostały zresetowane
library-shared-bring-back = Przywróć edycje
library-shared-remove-here = Usuń również tutaj…
library-shared-newer-edits = Ktoś edytował to zdjęcie nowszą wersją Lumenark. Zaktualizuj Lumenark aby je zobaczyć. Do tego czasu Twoje edycje pozostają na tym komputerze.
library-error-bring-edits-back = Nie udało się przywrócić edycji: { $technical-details }
library-status-edits-back = Edycje są przywrócone. Możesz je cofnąć w historii
library-shared-limits-view = Możesz tylko przeglądać to zdjęcie z projektu udostępnionego. Aby je edytować, utwórz kopię wirtualną, której inni nie widzą, lub poproś właściciela projektu o uprawnienie.
library-shared-limits-comment = Możesz komentować to zdjęcie z projektu udostępnionego i je oceniać. Aby je edytować, utwórz kopię wirtualną, której inni nie widzą, lub poproś właściciela projektu o uprawnienie.
library-note-for-others-delete =  Inni z udostępnionym projektem są informowani, a pliki które otrzymali trafiają do ich kosza.
library-note-for-others-keep =  Inni z udostępnionym projektem są informowani, a ich pliki również pozostają.
library-error-retry-sync = Nie udało się spróbować ponownie: { $technical-details }
library-sign-synced = Udostępnione, zsynchronizowane
library-sign-busy = Udostępnione, synchronizowanie
library-sign-off = Udostępnione, offline
library-sign-attention = Udostępnione, wymaga uwagi
library-sign-ended = Nie masz już dostępu do tego projektu. Pozostaje na tym komputerze dopóki go nie usuniesz
library-sign-conflict-one = Ty i ktoś inny zmieniliście tę samą wartość. Kliknij aby zdecydować
library-sign-conflicts = Ty i inni zmieniliście te same wartości: { $count }. Kliknij aby zdecydować
library-sign-refused = { $count ->
    [one] Hub nie zaakceptował jednej zmiany
    [few] Hub nie zaakceptował { $count } zmian
    [many] Hub nie zaakceptował { $count } zmian
   *[other] Hub nie zaakceptował { $count } zmian
}
library-sign-too-new = Ktoś edytował zdjęcia nowszą wersją Lumenark. Zaktualizuj ją aby je zobaczyć
library-sign-hub-off = Lumenark Hub jest wyłączony lub ten projekt jest na innym{ $waiting-kind ->
    [zero] { "" }
    [one] { ". Jedno zdjęcie lub folder czeka na wysłanie" }
   *[many] { ". " }Czekają na wysłanie zdjęcia lub foldery: { $waiting }
}
library-sign-problem = { $problem }{ $waiting-kind ->
    [zero] { "" }
    [one] { ". Jedno zdjęcie lub folder czeka na wysłanie" }
   *[many] { ". " }Czekają na wysłanie zdjęcia lub foldery: { $waiting }
}
library-sign-trash-problem = Ktoś usunął zdjęcia dla wszystkich, ale { $problem-kind ->
    [refresh-failed] Pliki zostały przeniesione, ale odświeżenie biblioteki nie powiodło się: { $technical-details }
    [recheck-photo-failed] Nie można ponownie sprawdzić zdjęcia przed przetwarzaniem: { $technical-details }
    [changed-before-processing] Katalog lub pliki zmieniły się przed przetwarzaniem. Jego wpisy zostały zachowane; ponów operację kosza
    [catalog-changed-during-move] Katalog zmienił się podczas przenoszenia plików. Jego wpisy zostały zachowane; nie przeniesiono dalszych plików
    [recheck-catalog-failed] Nie można ponownie sprawdzić katalogu podczas przenoszenia plików: { $technical-details }. Jego wpisy zostały zachowane; nie przeniesiono dalszych plików
    [move-failed] Nie można przenieść { $problem-path } do kosza: { $technical-details }
    [catalog-changed-retry] Katalog zmienił się podczas przenoszenia plików. Jego wpisy zostały zachowane; ponów operację kosza
    [catalog-remove-failed] Pliki zostały przeniesione do kosza, ale usunięcie wpisów katalogu nie powiodło się: { $technical-details }
    [same-file-as-companion] Oryginał i jego towarzysz to ten sam plik
    [compare-companion-failed] Nie można porównać oryginału i jego towarzysza: { $technical-details }
    [inspect-sidecars-failed] Nie można sprawdzić sidecarów dla { $problem-path }: { $technical-details }
    [sidecar-cataloged-as-photo] Sidecar { $problem-path } jest również skatalogowany jako zdjęcie { $problem-other }
    [check-sidecar-cataloged-failed] Nie można sprawdzić czy sidecar { $problem-path } jest skatalogowany: { $technical-details }
    [check-sidecar-ownership-failed] Nie można sprawdzić własności sidecara dla { $problem-path }: { $technical-details }
    [sidecar-shared] Sidecar { $problem-path } jest również używany przez { $problem-other }; wybierz każde zdjęcie które go współdzieli
    [file-shared] { $problem-path } jest również używany przez { $problem-other } (ID katalogu { $problem-catalog-id }). Wybierz każdą kopię wirtualną i odniesienie przed przeniesieniem do kosza
    [not-regular-file] { $problem-path } nie jest zwykłym plikiem
    [file-missing] { $problem-path } brakuje
    [file-inaccessible] Nie można uzyskać dostępu do { $problem-path }: { $technical-details }
    [check-shared-failed] Nie można sprawdzić czy { $problem-path } jest współdzielony: { $technical-details }
    [duplicate-path-in-plan] { $problem-path } ma więcej niż jedną ścieżkę w planie usuwania; nie przeniesiono pliku dla dotkniętych jednostek
    [same-file-check-failed] Nie można sprawdzić czy { $problem-path } i { $problem-other } to ten sam plik: { $technical-details }; nie przeniesiono pliku dla dotkniętych jednostek
   *[raw] { $technical-details }
}
library-sign-waiting-files = Udostępnione. Czekanie na pliki { $count ->
    [one] { $count } zdjęcia
    [few] { $count } zdjęć
    [many] { $count } zdjęć
   *[other] { $count } zdjęć
} z innego komputera
library-sign-synced-time = Udostępnione. Wszystko jest zsynchronizowane{ $time-kind ->
    [zero] { "" }
   *[nonzero] { ", ostatnio o " }{ $time }
}
library-sign-syncing = Udostępnione. Synchronizowanie{ $waiting-kind ->
    [zero] { "" }
    [one] { ". Jedno zdjęcie lub folder czeka na wysłanie" }
   *[many] { ". " }Czekają na wysłanie zdjęcia lub foldery: { $waiting }
}

# Library awaited-photo previews.
library-awaited-video-short = Nie ma na tym komputerze
library-awaited-video-long = Ten film jest na innym komputerze. Tylko podglądy zdjęć są udostępniane w tym projekcie
library-awaited-no-file-short = Pliku jeszcze nie ma
library-awaited-no-file-long = Plik jest na innym komputerze. Pojawi się gdy Lumenark będzie tam otwarty
library-awaited-outdated-short = Czekanie na nowy podgląd
library-awaited-outdated-long = Ktoś edytował to zdjęcie po utworzeniu podglądu. Nowy pojawi się gdy Lumenark będzie otwarty na komputerze z oryginałem
library-awaited-preview-short = Podgląd
library-awaited-preview-original-long = Oryginał jest w drodze. Będziesz mógł edytować zdjęcie gdy tu będzie
library-awaited-preview-only-long = Tylko podglądy są udostępniane w tym projekcie. Możesz oceniać i opisywać zdjęcie, ale nie edytować

# Library shared-projects window. { $rights } and { $field } are stable
# app-side keys.
library-rights-name = { $rights ->
    [owner] Twoje
    [edit] Możesz edytować
    [comment-and-rate] Możesz komentować i oceniać
   *[view] Możesz przeglądać
}
library-connect-hub = Najpierw połącz się z Hub, w Ustawieniach na stronie Współpraca
library-connect-hub-page = Najpierw połącz się z Hub, w Ustawieniach na stronie Współpraca.
library-shared-projects-title = Projekty udostępnione
library-shared-on-this-computer = Na tym komputerze
library-shared-none-can-share = Brak. Aby udostępnić projekt, wybierz „Udostępnij…” w jego menu.
library-shared-none-cannot-share = Brak. Aby wziąć udział w projekcie, wpisz kod zaproszenia.
library-waiting-for-hub = Czekanie na Hub…
library-shared-too-large = { $count ->
    [one] { $count } zdjęcie
    [few] { $count } zdjęcia
    [many] { $count } zdjęć
   *[other] { $count } zdjęcia
} nie może być wysłanych, ponieważ Hub nie przyjmuje plików tego rozmiaru
library-shared-show-photos = Pokaż zdjęcia
library-shared-decide = Zdecyduj…
library-shared-delete-received = Usuń otrzymane pliki…
library-shared-keep-normal = Zachowaj jako zwykły projekt…
library-shared-keep-only-here = Zachowaj tylko tutaj
library-shared-keep-only-here-hint = Nie wysyłaj zmian których Hub nie zaakceptował. Inni ich nie widzą
library-shared-only-in-hub = Tylko w Hub
library-shared-none-other = Brak. Projekty które udostępniasz lub do których dołączasz na innym komputerze pojawiają się tutaj.
library-shared-add-to-computer = Dodaj do tego komputera
library-shared-join-with-code = Dołącz z kodem
library-shared-code-hint = Kod zaproszenia
library-shared-join = Dołącz
library-share-question = Udostępnić „{ $name }”?
library-share-question-text = { $count ->
    [one] { $count } zdjęcie
    [few] { $count } zdjęcia
    [many] { $count } zdjęć
   *[other] { $count } zdjęcia
} wraz z edycjami, ocenami, słowami kluczowymi, opisami, lokalizacjami i komentarzami są wysyłane do { $server }, a późniejsze zmiany również. Ktokolwiek prowadzi ten Hub może je zobaczyć.
library-share-send-originals = Wyślij oryginalne pliki
library-share-originals-hint = Inni mogą edytować zdjęcia i od razu widzieć wszystkie edycje.
library-share-previews-hint = Inni otrzymują tylko mniejsze obrazy, które mogą oceniać i opisywać.
library-share-files-hint = Pliki są wysyłane gdy Lumenark jest otwarty na tym komputerze.
action-share = Udostępnij
library-stop-sharing-question = Zatrzymać udostępnianie?
library-stop-sharing-text = Staje się zwykłym projektem na tym komputerze, ze wszystkimi zdjęciami i edycjami. Zmiany które nie zostały jeszcze wysłane pozostają tylko tutaj.{ $without-kind ->
    [zero] { "" }
   *[nonzero] { "\u000A\u000A" }Oryginały { $without ->
        [one] { $without } zdjęcia
        [few] { $without } zdjęć
        [many] { $without } zdjęć
       *[other] { $without } zdjęć
    } nie ma na tym komputerze. Już nie dotrą i nie będzie ich podglądu po tym.
}
library-stop-sharing-accept = Zatrzymaj udostępnianie
library-stop-for-everybody = Dla wszystkich
library-stop-for-everybody-hint = Inni zachowują to co mają, ale nie otrzymują więcej zmian.
library-leave-question = Opuścić projekt?
library-leave-text = Nie otrzymujesz więcej zmian, na żadnym ze swoich komputerów. Właściciel może Cię ponownie zaprosić. Twoje zmiany które nie zostały jeszcze wysłane pozostają tylko tutaj.
action-leave = Opuść
library-leave-delete-received = Usuń to co otrzymałem
library-leave-delete-hint = Pliki innych trafiają do kosza, a ich zdjęcia i Twoje edycje ich są usuwane z biblioteki. Nie możesz tego cofnąć w Lumenark. Zdjęcia które dodałeś pozostają.
library-leave-keep-hint = Staje się zwykłym projektem na tym komputerze, ze wszystkimi zdjęciami i edycjami.
library-delete-received-question = Usunąć otrzymane pliki?
library-delete-received-text = Pliki { $count ->
    [one] { $count } zdjęcia
    [few] { $count } zdjęć
    [many] { $count } zdjęć
   *[other] { $count } zdjęć
} od innych trafiają do kosza. Zdjęcia i Twoje edycje ich są usuwane z biblioteki. Nie możesz tego cofnąć w Lumenark. Zdjęcia które dodałeś pozostają.
library-keep-normal-question = Zachować jako zwykły projekt?
library-keep-normal-text = Wszystkie zdjęcia i edycje pozostają. Nie jest już połączony z projektem udostępnionym.
action-keep = Zachowaj
library-status-project-shared = „{ $name }” jest udostępniony
library-error-share-project = Nie udało się udostępnić projektu: { $technical-details }
library-status-project-not-shared = Projekt nie jest już udostępniony na tym komputerze
library-error-stop-sharing = Nie udało się zatrzymać udostępniania: { $technical-details }
library-status-project-already-here = Ten projekt już jest na tym komputerze
library-status-receiving-project = Otrzymywanie „{ $name }”
library-error-add-project = Nie udało się dodać projektu: { $technical-details }
library-error-leave-project = Nie udało się opuścić projektu: { $technical-details }
library-status-moving-received-files = Przenoszenie otrzymanych plików do kosza…
library-error-delete-received-files = Nie udało się usunąć otrzymanych plików: { $technical-details }
library-error-received-not-deleted = { $count ->
    [one] { $count } zdjęcie
    [few] { $count } zdjęcia
    [many] { $count } zdjęć
   *[other] { $count } zdjęcia
} nie mogło być usuniętych i pozostaje w bibliotece: { $problem-kind ->
    [refresh-failed] Pliki zostały przeniesione, ale odświeżenie biblioteki nie powiodło się: { $technical-details }
    [recheck-photo-failed] Nie można ponownie sprawdzić zdjęcia przed przetwarzaniem: { $technical-details }
    [changed-before-processing] Katalog lub pliki zmieniły się przed przetwarzaniem. Jego wpisy zostały zachowane; ponów operację kosza
    [catalog-changed-during-move] Katalog zmienił się podczas przenoszenia plików. Jego wpisy zostały zachowane; nie przeniesiono dalszych plików
    [recheck-catalog-failed] Nie można ponownie sprawdzić katalogu podczas przenoszenia plików: { $technical-details }. Jego wpisy zostały zachowane; nie przeniesiono dalszych plików
    [move-failed] Nie można przenieść { $problem-path } do kosza: { $technical-details }
    [catalog-changed-retry] Katalog zmienił się podczas przenoszenia plików. Jego wpisy zostały zachowane; ponów operację kosza
    [catalog-remove-failed] Pliki zostały przeniesione do kosza, ale usunięcie wpisów katalogu nie powiodło się: { $technical-details }
    [same-file-as-companion] Oryginał i jego towarzysz to ten sam plik
    [compare-companion-failed] Nie można porównać oryginału i jego towarzysza: { $technical-details }
    [inspect-sidecars-failed] Nie można sprawdzić sidecarów dla { $problem-path }: { $technical-details }
    [sidecar-cataloged-as-photo] Sidecar { $problem-path } jest również skatalogowany jako zdjęcie { $problem-other }
    [check-sidecar-cataloged-failed] Nie można sprawdzić czy sidecar { $problem-path } jest skatalogowany: { $technical-details }
    [check-sidecar-ownership-failed] Nie można sprawdzić własności sidecara dla { $problem-path }: { $technical-details }
    [sidecar-shared] Sidecar { $problem-path } jest również używany przez { $problem-other }; wybierz każde zdjęcie które go współdzieli
    [file-shared] { $problem-path } jest również używany przez { $problem-other } (ID katalogu { $problem-catalog-id }). Wybierz każdą kopię wirtualną i odniesienie przed przeniesieniem do kosza
    [not-regular-file] { $problem-path } nie jest zwykłym plikiem
    [file-missing] { $problem-path } brakuje
    [file-inaccessible] Nie można uzyskać dostępu do { $problem-path }: { $technical-details }
    [check-shared-failed] Nie można sprawdzić czy { $problem-path } jest współdzielony: { $technical-details }
    [duplicate-path-in-plan] { $problem-path } ma więcej niż jedną ścieżkę w planie usuwania; nie przeniesiono pliku dla dotkniętych jednostek
    [same-file-check-failed] Nie można sprawdzić czy { $problem-path } i { $problem-other } to ten sam plik: { $technical-details }; nie przeniesiono pliku dla dotkniętych jednostek
   *[raw] { $technical-details }
}
library-status-removed-others = Usunięto { $count ->
    [one] { $count } zdjęcie
    [few] { $count } zdjęcia
    [many] { $count } zdjęć
   *[other] { $count } zdjęcia
} innych z tego komputera
library-status-changes-stay-here = Te zmiany pozostają tylko na tym komputerze
library-error-keep-changes = Nie udało się zachować zmian: { $technical-details }
library-error-store-project-settings = Nie udało się zapisać ustawień projektu: { $technical-details }
library-member-rights = { $rights ->
    [view] Przeglądanie
    [comment-and-rate] Komentowanie i ocenianie
    [edit] Edycja
   *[owner] Właściciel
}
library-member-rights-hint = { $rights ->
    [view] Widzą zdjęcia ze wszystkimi edycjami i otrzymują pliki.
    [comment-and-rate] Mogą również pisać komentarze, dawać gwiazdki i ustawiać etykiety kolorów.
   *[edit] Mogą zmieniać wszystko, a także dodawać i usuwać zdjęcia.
}
library-members-owner-only = Tylko właściciel projektu może zapraszać i usuwać osoby.
library-members-delete-files = Usuń pliki dla wszystkich
library-members-delete-files-hint = Jeśli ktoś usunie zdjęcie z projektu, plik który inni otrzymali trafia do ich kosza. Pliki które dodali sami zawsze pozostają, podobnie jak zdjęcia ze zmianami które nie zostały jeszcze wysłane. Bez tego otrzymane pliki nigdy nie są usuwane.
library-members-header = Członkowie
action-refresh = Odśwież
library-members-nobody = Nikt inny nie ma dostępu.
library-members-since = od { $date }
library-members-remove = Usuń…
library-members-invite = Zaproś kogoś
library-members-no-permissions = Ta wersja Hub nie ma uprawnień, więc każdy kogo zaprosisz może zmieniać wszystko. Zaktualizuj Hub aby wybrać co mogą robić.
library-members-they-can = Mogą
library-members-create-code = Utwórz kod
library-members-invitation-text = Dla jednej osoby, z uprawnieniem „{ $rights }”. Działa przez jeszcze { $minutes } minut.
library-members-invitation-hint = Potrzebują również adresu Hub. Wpisują oba w Ustawieniach, na stronie Współpraca, lub tylko kod w „Projekty udostępnione” jeśli już używają tego Hub.
library-members-title = Osoby w „{ $name }”
library-members-remove-question = Usunąć { $name } z projektu?
library-members-remove-text = Nie otrzymują więcej zmian, na żadnym ze swoich komputerów. Pliki i edycje które już otrzymali pozostają u nich i nikt nie może ich odebrać.
library-conflict-field = { $field ->
    [edits] Edycje
    [rating] Ocena
    [color] Etykieta koloru
    [flag] Flaga
    [title] Tytuł
    [caption] Podpis
    [creator] Twórca
    [copyright] Prawa autorskie
    [location] Lokalizacja
    [capture-time] Czas wykonania
    [custom] Pole niestandardowe
    [name] Nazwa
   *[value] Wartość
}
library-conflict-value-none = Brak
library-conflict-value-rating = { $value } z 5 gwiazdek
library-conflict-value-rejected = Odrzucone
library-conflict-value-picked = Wybrane
library-conflict-value-removed = Usunięte
library-conflicts-title = Zmienione przez Ciebie i innych
library-conflicts-text = Ty i ktoś inny zmieniliście te wartości w tym samym czasie. Twoje zdjęcia zachowują Twoje wartości dopóki nie zdecydujesz, a inni zachowują swoje.
library-conflicts-keep-mine = Zachowaj wszystkie moje…
library-conflicts-use-theirs = Użyj wszystkich ich…
library-conflicts-field-of = { $field } z { $name }
library-conflicts-you = Ty
library-conflicts-keep-mine-button = Zachowaj moje
library-conflicts-use-theirs-button = Użyj ich
library-conflicts-use-all-question = Użyć { $count } wartości innych?
library-conflicts-keep-all-question = Zachować { $count } swoich wartości?
library-conflicts-use-all-text = Twoje są zastępowane. Twoje edycje pozostają w historii zdjęć, ale Twoje oceny, etykiety i opisy nie mogą być przywrócone.
library-conflicts-keep-all-text = Zastępują te innych na wszystkich komputerach. Edycje pozostają w historii zdjęć.
library-conflicts-use-for-all = Użyj dla wszystkich
library-error-read-conflicts = Nie udało się odczytać o czym musisz zdecydować: { $technical-details }
library-error-store-decision = Nie udało się zapisać Twojej decyzji: { $technical-details }

# Import progress, reports, views, and history merged from the parent branch.
import-summary = { $state ->
    [pending] Import nie rozpoczęty
    [running] Import trwa
    [interrupted] Import przerwany
    [failed] Import nie powiódł się
    [cancelled] Import zatrzymany
   *[completed] Import zakończony
}: dodano { $added }{ $combined-kind ->
    [zero] { "" }
   *[nonzero] { ", " }połączono JPEG z RAW: { $combined }
}{ $duplicates-kind ->
    [zero] { "" }
   *[nonzero] { ", " }już w bibliotece: { $duplicates }
}{ $found-again-kind ->
    [zero] { "" }
   *[nonzero] { ", " }znaleziono ponownie: { $found-again }
}{ $replaced-kind ->
    [zero] { "" }
   *[nonzero] { ", " }zastąpiono: { $replaced }
}{ $with-sidecar-kind ->
    [zero] { "" }
   *[nonzero] { ", " }z sidecarem XMP: { $with-sidecar }
}{ $unsupported-kind ->
    [zero] { "" }
   *[nonzero] { ", " }pominięto w innych formatach: { $unsupported }
}{ $failed-kind ->
    [zero] { "" }
   *[nonzero] { ", " }nie powiodło się: { $failed }
}{ $not-removed-kind ->
    [zero] { "" }
   *[nonzero] { ", " }nie usunięto ze źródła: { $not-removed }
}{ $developed-kind ->
    [zero] { "" }
   *[nonzero] { ", " }z obcymi mapowaniami wywoływania: { $developed }
}{ $left-kind ->
    [zero] { "" }
   *[nonzero] { ", " }pozostało: { $left }
}

import-report-title = Raport importu

import-report-not-imported = Nie zaimportowano

import-report-not-removed = Zaimportowano, ale nadal na aparacie lub karcie

import-report-failed-sidecars = Zaimportowano bez sidecara XMP

import-report-comment-issues = Zaimportowano bez komentarzy (zachowano standardowe metadane)

import-report-foreign-edits-title = Znaleziono edycje innych aplikacji

import-report-foreign-edits-description = Obsługiwane pola globalne są importowane gdy to możliwe. Obcy XMP pozostaje w plikach.

import-report-foreign-edit-count = { $name }: { $count ->
    [one] { $count } zdjęcie
    [few] { $count } zdjęcia
    [many] { $count } zdjęć
   *[other] { $count } zdjęcia
}

import-report-develop-title = Kompatybilność obcego wywoływania

import-report-develop-summary = { $image } — { $source } (mapowanie w{ $mapping-version }, proces { $process-kind ->
    [version] { $process }
    [assumed-2012] założono Proces 2012
   *[unknown] nieznany
})

import-report-develop-counts = { $mapped } zmapowanych, { $changed } zmienionych; { $applied ->
    [applied] zastosowano
   *[not-applied] nie zastosowano
}

status-importing-photos = Importowanie zdjęć…

status-import-stopping = Zatrzymywanie…

import-action-stop = Zatrzymaj import
import-stop-question = Zatrzymać ten import?
import-stop-text = { $done } z { $total } plików jest gotowych. Zdjęcia które już są zaimportowane pozostają w bibliotece i możesz kontynuować z pozostałymi później. Import trwa dopóki nie zdecydujesz.
import-stop-decline = Kontynuuj import

import-progress = { $done } z { $total }

import-job-problem = { $state ->
    [pending] Import nie rozpoczęty
    [running] Import trwa
    [interrupted] Import przerwany
    [failed] Import nie powiódł się
    [cancelled] Import zatrzymany
   *[completed] Import zakończony
}: { $technical-details }

error-import-not-finished = Import nie jest zakończony: { $technical-details }

error-import-history-read = Nie udało się odczytać ostatnich importów: { $technical-details }

error-import-history = Nie udało się zaktualizować historii importu: { $technical-details }

import-interrupted = Import został przerwany

import-left-to-import = { $count ->
    [one] Pozostało { $count } zdjęcie do zaimportowania
    [few] Pozostały { $count } zdjęcia do zaimportowania
    [many] Pozostało { $count } zdjęć do zaimportowania
   *[other] Pozostały { $count } zdjęcia do zaimportowania
}

import-action-show = Pokaż

import-action-continue = Kontynuuj

import-action-continue-import = Kontynuuj import

import-continue-hint = Importuj resztę z tymi samymi wyborami

import-interrupted-count = { $count ->
    [one] { $count } import został przerwany
    [few] { $count } importy zostały przerwane
    [many] { $count } importów zostało przerwanych
   *[other] { $count } importy zostały przerwane
}

import-history-title = Historia importu

import-history-preserved = Zdjęcia pozostają w bibliotece jeśli usuniesz import z tej listy.

import-history-empty = Brak importów

import-history-running = Importowanie teraz. Pasek stanu pokazuje postęp

import-history-unreadable = Tych nie można odczytać

import-action-retry-failed = Spróbuj ponownie nieudanych plików

import-retry-hint = Importuj ponownie nieudane pliki, na przykład po zwolnieniu miejsca na dysku

import-action-show-report = Pokaż raport

import-report-hint = Wymień pliki z problemami

import-action-remove = Usuń

import-remove-hint = Zapomnij ten import. Zdjęcia pozostają w bibliotece

import-wait-finished = Poczekaj aż bieżący import się zakończy

import-none = Brak

import-button = Importuj { $files-kind ->
    [photos] { $photos ->
    [one] { $photos } zdjęcie
    [few] { $photos } zdjęcia
    [many] { $photos } zdjęć
   *[other] { $photos } zdjęcia
}
    [videos] { $videos ->
    [one] { $videos } film
    [few] { $videos } filmy
    [many] { $videos } filmów
   *[other] { $videos } filmy
}
   *[both] { $photos ->
    [one] { $photos } zdjęcie
    [few] { $photos } zdjęcia
    [many] { $photos } zdjęć
   *[other] { $photos } zdjęcia
} i { $videos ->
    [one] { $videos } film
    [few] { $videos } filmy
    [many] { $videos } filmów
   *[other] { $videos } filmy
}
}{ $skipped-kind ->
    [zero] { "" }
   *[nonzero] { ", " }pomiń { $skipped }
}

import-folder-in-library = Folder w bibliotece

import-create-folder-inside = Utwórz w nim nowy folder

import-create-folder = Utwórz nowy folder

import-folder-name-hint = Nazwa folderu

import-missing-select-photos = Najpierw wybierz zdjęcia do importu

import-missing-destination = Najpierw wybierz folder dla zdjęć

import-missing-folder-name = Najpierw wpisz nazwę nowego folderu

import-from = Z

import-folder-with-photos = Folder ze zdjęciami

import-memory-card = Karta pamięci: { $name }

import-camera = Aparat: { $name }

import-looking-for-devices = Szukanie aparatów i kart pamięci…

import-no-devices = Nie podłączono aparatu ani karty pamięci.

import-search-again = Szukaj ponownie

import-include-subfolders = Uwzględnij podfoldery

import-create-source-folders = Utwórz foldery źródła

import-only-new-photos = Tylko nowe zdjęcia

import-only-show-new-photos = Pokaż tylko nowe zdjęcia

import-all-formats = Wszystkie formaty

import-select-all = Zaznacz wszystko

import-select-none = Nie zaznaczaj nic

import-photo-size-hint = Rozmiar zdjęć

import-compare-library = Porównaj { $count ->
    [one] { $count } zdjęcie
    [few] { $count } zdjęcia
    [many] { $count } zdjęć
   *[other] { $count } zdjęcia
} z biblioteką…

import-compare-library-hint = Biblioteka może już mieć te zdjęcia. Wybierz czy je pominąć, zastąpić zdjęcie w bibliotece, czy zachować oba

import-filter-shown = Pokazano { $shown } z { $all }, wybrano { $selected }

import-comparing-library = Porównywanie z biblioteką: { $checked } z { $all }

import-looking-similar = Szukanie podobnych zdjęć: pozostało { $count }

import-library-not-compared = { $count ->
    [one] { $count } zdjęcie
    [few] { $count } zdjęcia
    [many] { $count } zdjęć
   *[other] { $count } zdjęcia
} z biblioteki nie porównanych jeszcze

import-unsupported-count = W innych formatach: { $count }

import-exports-left-out = Foldery z eksportami, niepokazane: { $count }

import-exports-left-out-hint = Eksporty projektów nie są zdjęciami do importu. Wybierz taki folder sam aby je zaimportować.

import-unreadable-folders = Foldery które nie mogły być odczytane: { $count }

import-not-read = Nie odczytano

import-looking-for-photos = Szukanie zdjęć…

import-choose-source = Wybierz aparat lub folder ze zdjęciami.

import-no-photos = Nie ma tutaj zdjęć.

import-no-filter-match = Żadne zdjęcie nie pasuje do filtra.

import-compare-with-library = Porównaj z biblioteką

import-compare-with-similar-new = Porównaj z podobnymi nowymi zdjęciami

import-compare-with-similar-new-ellipsis = Porównaj z podobnymi nowymi zdjęciami…

import-compare-with-library-ellipsis = Porównaj z biblioteką…

import-choose = Wybierz…

import-combine-raw-jpeg = Połącz RAW i JPEG

import-combine-raw-jpeg-hint = Plik RAW i JPEG lub HEIC o tej samej nazwie w tym samym folderze stają się jednym zdjęciem. Lumenark edytuje plik RAW i zachowuje drugi z nim

import-include-videos = Uwzględnij filmy

import-include-videos-hint = Filmy otrzymują oceny, słowa kluczowe i foldery jak zdjęcia. Otwierają się w domyślnym odtwarzaczu systemu

import-look-for-similar = Szukaj podobnych zdjęć

import-look-for-similar-hint = Porównuje jak nowe zdjęcia wyglądają z tymi z biblioteki, na przykład aby znaleźć mniejsze kopie. Czyta każde zdjęcie całkowicie, więc trwa dłużej. Podobne zdjęcia są importowane chyba że zdecydujesz inaczej

import-similar-library-hint = Podobne zdjęcia są znajdowane tylko jeśli biblioteka była wcześniej porównana. Użyj „Znajdź podobne zdjęcia…” w Bibliotece do tego

import-similar-disabled-camera = Nie dla aparatów, ponieważ ich podglądy są za małe

import-leave-files = Zostaw je gdzie są

import-camera-copy-disabled-hint = Zdjęcia na aparacie lub karcie pamięci muszą być skopiowane, ponieważ nie zawsze będzie podłączony

import-copy-to-folder = Skopiuj je do folderu

import-source-stays = Źródło pozostaje bez zmian

import-move-to-folder = Przenieś je do folderu

import-move-hint = Każde zdjęcie jest usuwane ze źródła po sprawdzeniu jego kopii

import-destination-folder = Folder dla zdjęć

import-by-date = Użyj podfolderów dla roku, miesiąca i dnia

import-back-to-library-hint = Wróć do biblioteki (Esc)

import-folder-missing = Ten folder nie istnieje: { $path }

import-project-folder = W folderze na dysku projektu

import-project-folder-hint = Sugerowane ponieważ zdjęcia są dla tego projektu. Pliki które już są w jego folderze pozostają gdzie są. Inny wybór liczy się tylko tym razem.

import-new-photos = Nowe zdjęcia

import-preset = Preset

import-edits = Edycje

import-keywords = Słowa kluczowe

import-keywords-example-hint = Klient X, Miejsca/Włochy

import-keywords-separator-hint = Oddzielone przecinkami. / umieszcza słowo kluczowe w innym

import-metadata = Metadane

import-template-deleted = Szablon który został usunięty

import-custom-template-hint = Wypełnia pola niestandardowe dla których zdjęcia nie mają wartości

import-same-as-previous = Takie samo jak poprzednie zdjęcie

import-previous-edits-hint = Jego dostosowania, bez warstw, napraw i kadrowania

import-no-develop-presets = Zapisz presety w Wywoływaniu aby je tutaj wybrać

import-only-watched-folder = Tylko dla obserwowanego folderu

import-delete = Usuń

import-delete-preset-hint = Biblioteka się nie zmienia

import-save-ellipsis = Zapisz…

import-save-preset-hint = Zapisz wybory poniżej aby użyć ich ponownie

import-preset-name-hint = Nazwa presetu

import-action-save = Zapisz

import-action-replace = Zastąp

import-save-presets-error = Nie udało się zapisać presetów: { $technical-details }

import-edits-as-imported = Jak jest importowane

import-edits-from-library = Te ze zdjęcia w bibliotece

import-choice-name = { $choice ->
    [skip] Pomiń
    [replace] Zastąp
    [keep-both] Zachowaj oba
   *[undecided] Nierozstrzygnięte
}

import-choice-description = { $choice ->
    [skip] Zachowaj tylko zdjęcie w bibliotece
    [replace] Użyj nowego pliku, z edycjami i oceną z biblioteki
   *[keep-both] Importuj nowy plik jako inne zdjęcie
}

import-badge = { $kind ->
    [replaces] Zastępuje
    [keep-both] Zachowaj oba
    [keep] Zachowaj
    [in-library] W bibliotece
    [same-shot] To samo ujęcie w bibliotece
    [similar-in-library] Podobne w bibliotece
    [similar-new] Podobne nowe zdjęcie
    [sharpest] Ostrzejsze
    [stays] Pozostaje
   *[similar] Podobne
}

import-review-title = { $side ->
    [new-file] Nowy plik
    [in-library] W bibliotece
    [stays] Pozostaje
   *[similar] Podobne
}

import-facts-label = { $field ->
    [name] Nazwa
    [pixels] Piksele
    [file-size] Rozmiar pliku
    [taken] Wykonano
    [folder] Folder
   *[edits] Edycje
}

import-edits-text = { $state ->
    [edited] Edytowane
   *[not-edited] Nie edytowane
}{ $rating-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $rating }
}{ $variant-kind ->
    [zero] { "" }
   *[nonzero] { ", " }kopia wirtualna { $variant }
}

import-loading = Ładowanie…

import-only-small-preview = Tylko mały podgląd, dopóki nie zostanie zaimportowane

import-all-photos = Wszystkie zdjęcia

import-back-to-all-photos-hint = Wróć do wszystkich zdjęć (Esc)

import-previous-photo-hint = Poprzednie zdjęcie (klawisz strzałki w lewo)

import-next-photo-hint = Następne zdjęcie (klawisz strzałki w prawo)

import-review-similar-look = Wygląda podobnie. To może być kopia lub inne zdjęcie tego samego obiektu

import-review-same-shot = Ta sama nazwa i czas, ale inny plik

import-review-camera-same = Ta sama nazwa, rozmiar i czas

import-review-identical = Pliki są identyczne

import-copy-number = Kopia { $number }

import-choice-shortcut-hint = { $choice ->
    [skip] Klawisz { $number }
    [replace] Poprzedni plik nie jest usuwany. Kopie wirtualne również używają nowego pliku. Klawisz { $number }
   *[keep-both] Zdjęcie w bibliotece się nie zmienia. Klawisz { $number }
}

import-choice-disabled-hint = Biblioteka ma ten plik jako JPEG zdjęcia RAW, lub tylko jeden z obu jest plikiem RAW. Te same edycje nie pasowałyby

import-use-choice-for-all = Użyj „{ $choice ->
    [skip] Pomiń
    [replace] Zastąp
   *[keep-both] Zachowaj oba
}” dla wszystkich { $count } { $kind ->
    [identical] identycznych
   *[matching] pasujących
} zdjęć

import-duplicate-counts = { $skip-kind ->
    [zero] { "" }
   *[nonzero] Pomiń: { $skip }
}{ $replace-kind ->
    [zero] { "" }
   *[nonzero] { $skip-kind ->
    [zero] { "" }
   *[nonzero] { " · " }
}Zastąp: { $replace }
}{ $keep-both-kind ->
    [zero] { "" }
   *[nonzero] { $skip-kind ->
    [zero] { $replace-kind ->
    [zero] { "" }
   *[nonzero] { " · " }
}
   *[nonzero] { " · " }
}Zachowaj oba: { $keep-both }
}

import-watch-folder-with-new-photos = Folder z nowymi zdjęciami

import-watch-combine-hint = Plik RAW i JPEG ujęcia stają się jednym zdjęciem

import-watch-show-each-large = Pokaż każde nowe zdjęcie duże

import-watch-description = Nowe zdjęcia w tym folderze są importowane od razu. Wybierz folder gdzie oprogramowanie Twojego aparatu zapisuje zdjęcia.

import-watch-folder-to-watch = Folder do obserwowania

import-watch-import-existing = Importuj zdjęcia które już tam są

import-watch-missing-folder = Najpierw wybierz folder do obserwowania

import-watch-title = Obserwuj folder

import-watch-start = Rozpocznij obserwowanie

import-watching = Obserwowanie { $folder }

import-watching-without-exports = Obserwowanie { $folder }, bez eksportów projektów

import-watch-session-ended = Sesja zakończona: dodano { $count ->
    [one] { $count } zdjęcie
    [few] { $count } zdjęcia
    [many] { $count } zdjęć
   *[other] { $count } zdjęcia
}

import-watch-stopped = Zatrzymano obserwowanie folderu: dodano { $count ->
    [one] { $count } zdjęcie
    [few] { $count } zdjęcia
    [many] { $count } zdjęć
   *[other] { $count } zdjęcia
}

import-watch-internal-error = Zatrzymano obserwowanie folderu: wystąpił błąd wewnętrzny

import-watch-new-photos = Nowe zdjęcia: { $count ->
    [one] { $count } zdjęcie
    [few] { $count } zdjęcia
    [many] { $count } zdjęć
   *[other] { $count } zdjęcia
}

import-watch-stop = Zatrzymaj obserwowanie

import-watch-show-new-photos = Pokaż nowe zdjęcia

import-watch-show-new-photos-hint = Pokaż każde nowe zdjęcie duże gdy Biblioteka jest otwarta

import-watch-not-imported = { $count } nie zaimportowanych

import-watch-retry-hint = Ponowiono automatycznie

import-watch-unavailable = Obserwowany folder niedostępny

import-watch-session-count = { $name }: { $count } nowych

import-watch-folder-count = Obserwowanie { $name }: { $count } nowych

# Tethered sessions. Session names, camera models, firmware versions, setting
# values of the camera, and raw diagnostics are values and remain verbatim.
# Select keys are stable app values, not English text. The storage keys match
# the stable capturetarget values of the camera contract.
import-tether-folder-hint = Folder dla wszystkich sesji
import-tether-subfolders = { $subfolders ->
    [none] Bez podfolderów
    [by-hour] Podfolder dla każdej godziny
   *[by-shot-number] Podfolder na każde 100 ujęć
}
import-tether-missing-library = Najpierw zainstaluj libgphoto2
import-tether-missing-session-name = Najpierw wpisz nazwę sesji
import-tether-missing-folder = Najpierw wybierz gdzie zapisać zdjęcia
import-tether-install-macos = Zainstaluj za pomocą Homebrew: brew install libgphoto2
import-tether-install-linux = Zainstaluj pakiet libgphoto2 (Fedora) lub libgphoto2-6 (Debian i Ubuntu)
import-tether-library-missing = Sterowanie aparatami potrzebuje darmowej biblioteki libgphoto2, która nie została znaleziona.
import-tether-error-library-missing = libgphoto2 nie jest zainstalowany: { $technical-details }
import-tether-error-in-use = Inny program używa aparatu. Zamknij programy pokazujące jego zdjęcia
import-tether-error-disconnected = Połączenie z aparatem zostało utracone
import-tether-error-busy = Aparat jest zajęty
import-tether-error-not-supported = Aparat tego nie obsługuje
import-tether-check-again = Sprawdź ponownie
import-tether-watch-works = „Obserwuj folder…” działa bez tego.
import-tether-description = Zdjęcia sesji są zapisywane we własnym folderze i importowane.
import-tether-session-label = Sesja
import-tether-session-name-hint = Nazwa sesji
import-tether-save-folder-in = Zapisz jej folder w
import-tether-session-exists = Ta sesja już istnieje i jest kontynuowana.
import-tether-session-title = Sesja tethered
import-tether-start-session = Rozpocznij sesję
import-tether-next-photos-title = Następne zdjęcia
import-tether-next-photos-description = Co otrzymują następne zdjęcia tej sesji gdy są importowane.
import-tether-use-for-next = Użyj dla następnych zdjęć
import-tether-setting-name = { $kind ->
    [shutter-speed] Czas naświetlania
    [aperture] Przysłona
    [iso] ISO
    [exposure-compensation] Kompensacja ekspozycji
    [white-balance] Balans bieli
    [focus-mode] Tryb ostrości
   *[storage] Zapisz zdjęcia na
}
import-tether-setting-short-name = { $kind ->
    [iso] ISO
    [exposure-compensation] ±
    [white-balance] BB
    [focus-mode] Ostrość
   *[storage] Zapisz na
}
import-tether-setting-fixed-hint = { $name }, wybrane przez aparat
import-tether-storage-choice = { $storage ->
    [internal-ram] Tylko ten komputer
   *[memory-card] Również karta pamięci
}
import-tether-capturing = Przechwytywanie…
import-tether-capture = Przechwyć
import-tether-take-photo = Zrób zdjęcie
import-tether-firmware = Firmware { $version }
import-tether-firmware-unknown = Firmware nieznany
import-tether-live-view = Podgląd na żywo
import-tether-connecting = Łączenie…
import-tether-disconnect = Rozłącz
import-tether-session-ellipsis = Sesja tethered…
import-tether-button-hint = Steruj aparatem podłączonym przez USB i importuj jego zdjęcia od razu
import-tether-session-started = Rozpoczęto „{ $name }”
import-tether-camera-lost = { $model }: { $technical-details }
import-tether-saving = Zapisywanie ostatnich zdjęć…
import-tether-connect-hint = Podłącz aparat kablem USB i włącz go.
import-tether-connect-camera = Podłącz { $model }
import-tether-next-photos-hint = Wybierz edycje i słowa kluczowe które otrzymają następne zdjęcia
import-tether-next-photos-ellipsis = Następne zdjęcia…
import-tether-end-session = Zakończ sesję
import-tether-live-view-of = Podgląd na żywo z { $model }
import-tether-close-live-view = Zamknij podgląd na żywo

# Stacks in the import view: new photos that look similar are shown as one photo
# until the user opens them. "Decided" groups have a choice for each photo.
import-stacks-toggle = Grupuj podobne zdjęcia
import-stacks-toggle-hint = Pokaż nowe zdjęcia które wyglądają podobnie jako jedno. Wszystkie są importowane chyba że zdecydujesz inaczej
import-groups-decided = { $groups ->
    [one] { $groups } grupa, { $decided } rozstrzygniętych
    [few] { $groups } grupy, { $decided } rozstrzygniętych
    [many] { $groups } grup, { $decided } rozstrzygniętych
   *[other] { $groups } grupy, { $decided } rozstrzygniętych
}
import-groups-review = Przejrzyj grupy…
import-groups-review-hint = Porównaj podobne nowe zdjęcia obok siebie i wybierz które zaimportować
# Short labels on a small photo.
import-stack-identical = Identyczne pliki
import-stack-burst = Seria · { $seconds } s
import-stack-same-time = Ten sam czas
import-stack-similar = Podobne
# The same for the title of an open stack.
import-stack-title-identical = { $count ->
    [one] { $count } identyczny plik
    [few] { $count } identyczne pliki
    [many] { $count } identycznych plików
   *[other] { $count } identyczne pliki
}
import-stack-title-burst = { $count ->
    [one] Seria · { $count } zdjęcie w { $seconds } s
    [few] Seria · { $count } zdjęcia w { $seconds } s
    [many] Seria · { $count } zdjęć w { $seconds } s
   *[other] Seria · { $count } zdjęcia w { $seconds } s
}
import-stack-title-same-time = { $count ->
    [one] { $count } podobne zdjęcie z tym samym czasem
    [few] { $count } podobne zdjęcia z tym samym czasem
    [many] { $count } podobnych zdjęć z tym samym czasem
   *[other] { $count } podobne zdjęcia z tym samym czasem
}
import-stack-title-similar = { $count ->
    [one] { $count } podobne zdjęcie
    [few] { $count } podobne zdjęcia
    [many] { $count } podobnych zdjęć
   *[other] { $count } podobne zdjęcia
}
# How many photos of a stack are imported.
import-stack-imported = { $imported } z { $count }
import-stack-library = { $count } podobnych w bibliotece
import-stack-open-hint = Kliknij aby pokazać wszystkie
import-stack-close-hint = Kliknij aby je ponownie ukryć
import-stack-compare = Porównaj…
import-stack-compare-hint = Porównaj te zdjęcia obok siebie (spacja)
import-stack-keep-all = Zachowaj wszystkie
import-stack-keep-all-hint = Importuj wszystkie, również identyczne pliki, i nie znajduj ich razem ponownie
import-stack-collapse = Zwiń
import-stack-collapse-hint = Pokaż je ponownie jako jeden stos (Esc)

# Comparing the photos of a group with the best one so far. The best photo is on
# the left, and the photo to decide about is on the right.
import-group-best = Najlepsze dotychczas
import-group-number = Grupa { $number } z { $total }
import-group-counts = { $kept } zachowanych · { $skipped } pominiętych · { $undecided } nierozstrzygniętych
import-group-previous-hint = Poprzednia grupa (klawisz strzałki w górę)
import-group-next-hint = Następna grupa (klawisz strzałki w dół)
import-group-skip = Pomiń
import-group-skip-text = Nie importuj zdjęcia po prawej
import-group-skip-hint = Plik pozostaje gdzie jest
import-group-keep = Zachowaj
import-group-keep-text = Importuj oba i nie znajduj ich razem ponownie
import-group-keep-hint = Zdjęcia bez decyzji również są importowane, ale Biblioteka znajdzie je ponownie
import-group-better = Lepsze
import-group-better-text = Porównaj pozostałe ze zdjęciem po prawej
import-group-better-hint = Staje się najlepszym zdjęciem dotychczas. O poprzednim decydujesz później
import-group-undecided = Nierozstrzygnięte
import-group-skip-rest = Pomiń resztę
import-group-skip-rest-hint = Importuj tylko najlepsze zdjęcie tej grupy i te które zachowałeś
import-group-keep-rest = Zachowaj resztę
import-group-keep-rest-hint = Zachowaj wszystkie zdjęcia tej grupy o których nie zdecydowałeś
import-group-undo = Cofnij
import-group-undo-hint = Cofnij ostatnią decyzję (Ctrl+Z lub Cmd+Z na Macu)
# A button with the key that does the same, like "Skip (X)".
import-group-with-key = { $action } ({ $key })
# The title of a photo that is clearly sharper than others of its group.
import-group-sharpest = { $title } · Ostrzejsze
import-sharpest-hint = Wyraźnie ostrzejsze niż inne zdjęcia tej grupy. Sprawdź twarze sam, ponieważ ostry tył również się liczy
import-group-identical-hint = Tylko jeden z tych plików jest importowany chyba że zachowasz więcej
import-groups-all-decided = Zdecydowałeś o wszystkich grupach

# Develop shell: the tool tabs beside the photo. Widget and scroll identities
# use the stable DevelopTab key, never these labels.
develop-tab-looks = Looki
develop-tab-light = Światło
develop-tab-color = Kolor
develop-tab-detail = Detal
develop-tab-mask = Maska
develop-tab-lens = Obiektyw
develop-tab-crop = Kadrowanie
develop-tab-history = Historia
develop-tab-looks-help = Profil aparatu, looki i presety
develop-tab-light-help = Ekspozycja, kontrast i krzywe
develop-tab-color-help = Balans bieli, nasycenie, czerń i biel, pojedyncze kolory i grading kolorów
develop-tab-detail-help = Wyostrzanie, redukcja szumów, gładka skóra, winieta i ziarno
develop-tab-mask-help = Krycie, tryb mieszania i obszar wybranej warstwy
develop-tab-lens-help = Korekcja dystorsji, aberracji chromatycznej i ciemnych rogów
develop-tab-crop-help = Kadrowanie, prostowanie, korekcja perspektywy, obrót lub odbicie zdjęcia
develop-tab-history-photo-help = Migawki, kroki edycji i informacje o zdjęciu

# Develop photo info, in the History tab. The values are raw data: filenames, camera and lens
# metadata, coordinates, and dimensions stay verbatim.
develop-info-title = Informacje
develop-info-file = Plik
develop-info-format = Format
develop-info-size = Rozmiar
develop-info-cropped = Przycięte
develop-info-hdr = HDR
# { $stops } is the raw number of stops, formatted by the app.
develop-info-hdr-value = Światła do { $stops } EV powyżej bieli
develop-info-taken = Wykonano
develop-info-camera = Aparat
develop-info-lens = Obiektyw
develop-info-focal-length = Ogniskowa
develop-info-aperture = Przysłona
develop-info-iso = ISO
develop-info-shutter = Migawka
develop-info-location = Lokalizacja
develop-info-focus-area = Obszar ostrości
develop-info-focus-distance = Odległość ostrości

# Develop history panel chrome.
develop-history-snapshot-name-hint = Nazwa migawki
develop-history-new-snapshot = Nowa migawka
develop-history-rename-snapshot = Zmień nazwę migawki
develop-history-snapshots-section = Migawki
develop-history-steps-section = Kroki

# Develop history step descriptors. Services deliver presentation-neutral
# descriptors, and these complete messages format them. Snapshot names, author
# names, look names, and layer names are raw values and stay verbatim in their
# arguments. Summaries take each part as a complete message in a named
# argument, so translations can reorder them.
develop-history-unedited = Nieedytowane
develop-history-first-edits = Pierwsze edycje
develop-history-back = Powrót do wcześniejszego kroku
develop-history-one-part = { $part }
develop-history-two-parts = { $first }, { $second }
develop-history-count = { $count ->
    [one] { $count } zmiana
    [few] { $count } zmiany
    [many] { $count } zmian
   *[other] { $count } zmiany
}
develop-history-author = { $author }: { $step }
develop-history-part-camera-profile = Profil aparatu
develop-history-part-ai-noise-removal = Usuwanie szumów AI
develop-history-part-repair = Naprawa
develop-history-part-lens-correction = Korekcja obiektywu
develop-history-part-crop = Kadrowanie
# { $kind } is a stable select key of the adjustment group, not display text.
# Shared with the adjustments panels through the same stable mapping.
develop-adjustment-name = { $kind ->
    [noise-reduction] Redukcja szumów
    [skin] Skóra
    [white-balance] Balans bieli
    [light] Światło
    [curves] Krzywe
    [mixer] Mikser kolorów
    [black-white] Czerń i biel
    [color] Kolor
    [grading] Grading kolorów
    [sharpening] Wyostrzanie
    [vignette] Winieta
   *[grain] Ziarno
}
# { $slider } is a stable select key of the light slider, not display text.
develop-light-slider-name = { $slider ->
    [exposure] Ekspozycja
    [brightness] Jasność
    [contrast] Kontrast
    [highlights] Światła
    [shadows] Cienie
    [whites] Biel
   *[blacks] Czerń
}
# { $name } is the raw look name.
develop-history-part-look = Look „{ $name }”
develop-history-part-no-look = Bez looka
# { $name } is the raw layer name.
develop-history-part-layer-added-one = Dodaj „{ $name }”
develop-history-part-layer-added-count = { $count ->
    [one] Dodaj { $count } warstwę
    [few] Dodaj { $count } warstwy
    [many] Dodaj { $count } warstw
   *[other] Dodaj { $count } warstwy
}
develop-history-part-layer-removed-one = Usuń „{ $name }”
develop-history-part-layer-removed-count = { $count ->
    [one] Usuń { $count } warstwę
    [few] Usuń { $count } warstwy
    [many] Usuń { $count } warstw
   *[other] Usuń { $count } warstwy
}
develop-history-part-layers-changed = Warstwy
develop-history-part-layer-one = Warstwa „{ $name }”
develop-history-part-layer-order = Kolejność warstw

# Develop editor shell: dock titles, the variant selector, and statuses.
# Variant numbers, missing add-on names, and diagnostics are raw values and
# stay verbatim in their arguments. Mixer colors use stable select keys.
develop-dock-layers = Warstwy
develop-variant-original = Oryginał
develop-variant-copy = Kopia { $number }
develop-variant-new-copy = Nowa kopia wirtualna
develop-variant-new-copy-hint = Edytuj to samo zdjęcie w inny sposób. Plik nie jest kopiowany
develop-status-variant-created = Utworzono kopię wirtualną { $number }
develop-error-variant-create = Nie udało się utworzyć kopii wirtualnej: { $technical-details }
# { $kind } is a stable select key, not display text; { $number } is the raw
# variant number, supplied for both branches. The status keeps only these
# stable values, so it rerenders after a language change.
develop-status-variant-shown = { $kind ->
    [original] Pokazano: Oryginał
   *[copy] Pokazano: Kopia { $number }
}
develop-error-variant-open = Nie udało się otworzyć kopii: { $technical-details }
develop-error-histogram = Nie udało się obliczyć histogramu: { $technical-details }
develop-no-photo-open = Nie otwarto zdjęcia
develop-background-title = Tło
develop-background-hint = Zmienia całe zdjęcie. Dodaj warstwę aby zmienić jego część.
develop-dust-repair-count = { $count ->
    [one] { $count } naprawa
    [few] { $count } naprawy
    [many] { $count } napraw
   *[other] { $count } naprawy
}
develop-error-preview-update = Nie udało się zaktualizować podglądu: { $technical-details }
develop-error-preview-before-update = Nie udało się zaktualizować podglądu przed: { $technical-details }
develop-error-mask-edit = Nie udało się edytować maski: { $technical-details }
develop-status-no-mixer-color = Nie ma koloru do zmiany. Kliknij coś mniej szarego
develop-error-mixer-color-pick = Nie udało się wybrać koloru miksera: { $technical-details }
# { $color } is a stable select key of the mixer color, not display text, so
# the whole status is localized.
develop-status-mixer-color-chosen = { $color ->
    [red] Wybrano czerwony w mikserze kolorów
    [orange] Wybrano pomarańczowy w mikserze kolorów
    [yellow] Wybrano żółty w mikserze kolorów
    [green] Wybrano zielony w mikserze kolorów
    [aqua] Wybrano akwamaryna w mikserze kolorów
    [blue] Wybrano niebieski w mikserze kolorów
    [purple] Wybrano fioletowy w mikserze kolorów
   *[magenta] Wybrano magenta w mikserze kolorów
}
# { $names } are the raw missing add-on names, joined only at render.
develop-missing-add-ons-warning = To zdjęcie wygląda inaczej tam gdzie było edytowane. Nie ma na tym komputerze: { $names }

# Adjustments panel. Section titles reuse develop-adjustment-name and the seven
# light sliders reuse develop-light-slider-name. Kelvin values, pixel and degree
# units, and the numeric curve readout are raw values and stay verbatim.
develop-wb-pick-gray = Wybierz szary
develop-wb-pick-gray-hint = Kliknij coś na zdjęciu co powinno być szare
develop-wb-kelvin = Kelvin
develop-wb-presets = Presety:
# { $preset } is a stable select key of a white-balance preset, not display
# text. { $name } is the raw preset name, shown verbatim by the `other` branch
# so an unknown future preset is never mislabeled as a known one.
develop-wb-preset-name = { $preset ->
    [daylight] Światło dzienne
    [cloudy] Pochmurno
    [shade] Cień
    [tungsten] Żarówka
    [fluorescent] Świetlówka
    [flash] Lampa błyskowa
   *[other] { $name }
}
develop-wb-temperature = Temperatura
develop-wb-tint = Odcień
# { $channel } is a stable select key of a curve channel. RGB is a technical
# token and stays unchanged in every catalog.
develop-channel-name = { $channel ->
    [rgb] RGB
    [red] Czerwony
    [green] Zielony
   *[blue] Niebieski
}
# { $name } is a complete channel-name message.
develop-channel-edited = { $name } •
develop-curve-remove-point = Usuń punkt
develop-curve-remove-point-hint = Kliknij krzywą aby dodać lub wybrać punkt
develop-mixer-not-used-bw = Nie używane w czerni i bieli
develop-sharpening-amount = Ilość
develop-sharpening-radius = Promień
develop-sharpening-threshold = Próg
develop-sharpening-hint = Promień: rozmiar detali. Próg: pomija szumy i gładkie obszary.
develop-noise-luminance = Luminancja
develop-noise-keep-detail = Zachowaj detal
develop-noise-color = Kolor
develop-skin-smoothness = Gładkość
develop-skin-even-color = Równy kolor
develop-skin-keep-pores = Zachowaj pory
develop-skin-size = Rozmiar
develop-skin-hint = Dla warstwy która wybiera skórę. Równy kolor: osłabia czerwone obszary. Rozmiar: największej nierówności na zdjęciu, około szerokości pryszcza.
develop-vignette-amount = Ilość
develop-vignette-midpoint = Punkt środkowy
develop-vignette-roundness = Okrągłość
develop-vignette-feather = Piórkowanie
develop-vignette-hint = Punkt środkowy: odległość od środka. Okrągłość: lewo to prostokąt, prawo to koło. Piórkowanie: jak miękka jest krawędź.
develop-grain-amount = Ilość
develop-grain-size = Rozmiar
develop-grain-roughness = Szorstkość
develop-grain-hint = Powiększ do 100% aby to ocenić. Małe obrazki pokazują go mniej.
develop-color-vibrance = Żywość
develop-color-saturation = Nasycenie
develop-slider-reset-hint = Kliknij dwukrotnie aby zresetować

# Color tools: the color mixer, color grading, and black and white.
# { $color } is a stable select key of a mixer color, not display text.
develop-mixer-color-name = { $color ->
    [red] Czerwony
    [orange] Pomarańczowy
    [yellow] Żółty
    [green] Zielony
    [aqua] Akwamaryna
    [blue] Niebieski
    [purple] Fioletowy
   *[magenta] Magenta
}
develop-pick-from-photo = Wybierz ze zdjęcia
develop-mixer-pick-hint = Kliknij kolor na zdjęciu aby wybrać go tutaj
develop-mixer-hue = Barwa
# { $before } and { $after } are stable select keys of the neighboring mixer
# colors. English lowercases the color names here, unlike the standalone labels.
develop-mixer-hue-hint = Lewo: więcej { $before ->
    [red] czerwonego
    [orange] pomarańczowego
    [yellow] żółtego
    [green] zielonego
    [aqua] akwamaryny
    [blue] niebieskiego
    [purple] fioletowego
   *[magenta] magenty
}. Prawo: więcej { $after ->
    [red] czerwonego
    [orange] pomarańczowego
    [yellow] żółtego
    [green] zielonego
    [aqua] akwamaryny
    [blue] niebieskiego
    [purple] fioletowego
   *[magenta] magenty
}.
develop-mixer-saturation = Nasycenie
develop-mixer-luminance = Luminancja
# { $tone } is a stable select key of a grading tone, not display text.
develop-tone-name = { $tone ->
    [shadows] Cienie
    [midtones] Półtony
   *[highlights] Światła
}
develop-grading-wheel-hint = Przeciągnij w kole aby dodać kolor. Kliknij dwukrotnie aby usunąć
develop-grading-hue = Barwa
develop-grading-saturation = Nasycenie
develop-grading-luminance = Luminancja
develop-grading-blending = Mieszanie
develop-grading-balance = Balans
develop-grading-hint = Mieszanie: jak bardzo tony się nakładają. Balans: lewo liczy więcej tonów jako cienie, prawo jako światła.
develop-bw-remove-color = Usuń kolor
develop-bw-remove-color-hint = Grading kolorów nadal działa, na przykład dla sepii
develop-bw-filter = Filtr
# { $filter } is a stable select key of a black-and-white filter, not display
# text. { $name } is the raw filter name, shown verbatim by the `other` branch
# so an unknown value is never mislabeled as a known filter.
develop-bw-filter-name = { $filter ->
    [none] Brak
    [yellow] Żółty
    [orange] Pomarańczowy
    [red] Czerwony
    [green] Zielony
    [blue] Niebieski
   *[other] { $name }
}
develop-bw-filter-custom = Niestandardowy
develop-bw-filter-hint = Jak kolorowy filtr przed obiektywem

# Hue-range wheel for masks. The degree unit and the color readout are raw.
develop-hue-pick-hint = Kliknij kolor na zdjęciu aby przenieść tam zakres
develop-hue-wheel-hint = Przeciągnij zakres na inne kolory, jego boki aby go poszerzyć, a krzywe aby wybrać jak nasycone są kolory.{ "\u000A" }Szary jest w środku. Kliknij na zewnątrz aby przenieść tam zakres
develop-hue-hue = Barwa
develop-hue-width = Szerokość
develop-hue-least-saturated = Najmniej nasycony
develop-hue-most-saturated = Najbardziej nasycony
develop-hue-smoothness = Gładkość
develop-error-hue-pick = Nie udało się wybrać koloru: { $technical-details }
develop-status-hue-gray = To jest szare. Kliknij coś z kolorem

# Grey picker for the white balance. The RGB percent readout is a raw technical
# value and stays verbatim.
develop-error-grey-pick = Nie udało się wybrać balansu bieli: { $technical-details }
develop-status-grey-too-dark = Za ciemno aby zobaczyć tam kolor. Kliknij jaśniejszy szary
develop-status-grey-too-bright = Za jasno tam, więc jego kolor jest utracony. Kliknij ciemniejszy szary
develop-status-grey-out-of-range = Ten kolor jest za silny aby stać się szarym. Balans bieli jest na swoim limicie
develop-status-grey-set = Ustawiono balans bieli
develop-grey-hint-too-dark = Za ciemno
develop-grey-hint-too-bright = Za jasno
develop-grey-hint-gray = Już szare
develop-grey-hint-colorful = Za kolorowo
develop-grey-hint-click = Kliknij aby zrobić szare

# Histogram. The style choices reuse histogram-brightness and the raw RGB token.
develop-histogram-hint = Kliknij aby przełączyć między kolorami i jasnością
# { $stops } is the raw number of stops above white.
develop-histogram-hint-hdr = Kliknij aby przełączyć między kolorami i jasnością{ "\u000A" }Na prawo od jasnej linii: światła jaśniejsze niż biel, do { $stops ->
    [one] { $stops } EV
    [few] { $stops } EV
    [many] { $stops } EV
   *[other] { $stops } EV
}
# { $kind } is a stable select key (shadows/highlights); { $percent } is the raw
# formatted percentage or dash.
develop-histogram-clipping = { $kind ->
    [shadows] Cienie
   *[highlights] Światła
} { $percent }
develop-histogram-clipping-shadows-hint = Cienie: część zdjęcia z utraconym detalem w co najmniej jednym kanale koloru
develop-histogram-clipping-highlights-hint = Światła: część zdjęcia z utraconym detalem w co najmniej jednym kanale koloru
develop-histogram-clipping-highlights-hdr-hint = Światła: część zdjęcia która jest jaśniejsza niż ten ekran może pokazać

# AI noise removal. The raw fallback problem text goes only through
# technical-details in the localized wrapper.
develop-denoise-toggle = Usuwanie szumów AI
develop-denoise-toggle-hint = Dla zdjęć zrobionych przy małym świetle. Sieć neuronowa na tym komputerze usuwa szumy i zachowuje detale. Zdjęcie nie jest nigdzie wysyłane
develop-denoise-amount = Ilość
# { $percent } is the raw formatted progress percentage.
develop-denoise-progress = Usuwanie szumów… { $percent }%
develop-error-denoise = Nie udało się usunąć szumów: { $technical-details }
develop-status-denoise-fallback = Usunięto szumy bez karty graficznej, co jest wolniejsze ({ $technical-details })

# Dodge and burn choices. The stored layer names are raw persisted values and
# are never localized; only the choice labels are.
develop-dodge-burn-title = Rozjaśnianie i przyciemnianie
# { $change } is a stable select key (dodge/burn), not display text.
develop-dodge-burn-change = { $change ->
    [dodge] Rozjaśnianie
   *[burn] Przyciemnianie
}
develop-dodge-burn-dodge-hint = Rozjaśnij części zdjęcia
develop-dodge-burn-burn-hint = Przyciemnij części zdjęcia
develop-dodge-burn-change-label = Zmiana
# { $tones } is a stable select key of the reacting brightness range.
develop-dodge-burn-tones = { $tones ->
    [all] Wszystkie tony
    [shadows] Cienie
    [midtones] Półtony
   *[highlights] Światła
}
develop-dodge-burn-tones-hint = Które części reagują, według ich jasności w nieedytowanym zdjęciu
develop-dodge-burn-hint = Maluj ponownie miejsce aby je wzmocnić. Alt usuwa część.

# Color chart camera profiles. The editable default profile name and the made
# profile's name are raw persisted values and stay verbatim. Unknown chart
# diagnostics appear only as technical details.
develop-chart-new-profile = Nowy profil z karty kolorów…
develop-chart-new-profile-hint = Utwórz profil dla swojego aparatu ze zdjęcia karty kolorów z 24 polami, takiej jak Calibrite ColorChecker Passport Photo 2
develop-chart-not-found = Nie znaleziono karty kolorów. Przesuń rogi na jej pola
develop-error-chart-search = Nie udało się szukać karty kolorów: { $technical-details }
develop-chart-title = Profil z karty kolorów
develop-chart-searching = Szukanie karty…
# { $before } and { $after } are the raw formatted average color differences.
develop-chart-difference = Średnia różnica kolorów na tym zdjęciu: { $before } bez i { $after } z profilem
develop-chart-difference-hint = Mierzone na 24 polach ze skorygowanym balansem bieli (CIEDE2000). Około 1 jest ledwo widoczne
# { $best } is the raw formatted achievable difference.
develop-chart-cast-warning = ⚠ Balans bieli aparatu nie pasuje do tego światła. Jeśli ustawisz go w aparacie i zrobisz zdjęcia ponownie, różnica może wynosić { $best }
# { $kind } is a stable select key of the chart problem, not display text. The
# four domain branches keep the exact warning messages; `other` is for
# unstructured errors and shows the raw diagnostic as technical details.
develop-chart-problem = { $kind ->
    [not-found] ⚠ Karty nie ma w tym miejscu. Przesuń rogi na te z 24 pól kolorów
    [too-bright] ⚠ Białe pole jest za jasne aby je zmierzyć. Zrób zdjęcie z mniejszą ekspozycją
    [too-dark] ⚠ Karta jest za ciemna. Zrób zdjęcie z większą ekspozycją
    [unusable] ⚠ Żaden profil nie pasuje do tych kolorów. Zrób zdjęcie w równym świetle bez odbić
   *[other] ⚠ { $technical-details }
}
develop-chart-move-corners = Przesuń rogi na te z 24 pól kolorów
develop-chart-name = Nazwa
develop-chart-set-wb = Ustaw balans bieli
develop-chart-set-wb-hint = Sprawia że szare pola są szare na tym zdjęciu
develop-chart-set-exposure = Ustaw ekspozycję
develop-chart-set-exposure-hint = Daje szarym polom światło które odbijają, 18% dla średniej szarości
develop-chart-make-profile = Utwórz profil
develop-chart-find-again = Znajdź ponownie
# { $name } is the raw made-profile name.
develop-chart-profile-made = Utworzono profil „{ $name }”. Możesz go skopiować na inne zdjęcia w tym świetle
# { $kind } is a stable select key of the chart problem, not display text. The
# four domain branches keep "Failed to make the profile: <problem>" exactly;
# `other` shows the raw diagnostic as technical details. This is the status-bar
# operation error, distinct from the canvas warning develop-chart-problem.
develop-error-chart-profile = { $kind ->
    [not-found] Nie udało się utworzyć profilu: Karty nie ma w tym miejscu. Przesuń rogi na te z 24 pól kolorów
    [too-bright] Nie udało się utworzyć profilu: Białe pole jest za jasne aby je zmierzyć. Zrób zdjęcie z mniejszą ekspozycją
    [too-dark] Nie udało się utworzyć profilu: Karta jest za ciemna. Zrób zdjęcie z większą ekspozycją
    [unusable] Nie udało się utworzyć profilu: Żaden profil nie pasuje do tych kolorów. Zrób zdjęcie w równym świetle bez odbić
   *[other] Nie udało się utworzyć profilu: { $technical-details }
}
# Raw fallback when a non-chart ServiceError has no shared structured mapping.
develop-error-chart-profile-fallback = Nie udało się utworzyć profilu: { $technical-details }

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
    [standard] Standardowy
    [neutral] Neutralny
    [flat] Płaski
    [linear] Liniowy
    [embedded] Ze zdjęcia
   *[file] { $name }
}
develop-profile-hint = { $profile ->
    [standard] Kolory i kontrast które pasują do aparatu
    [neutral] Mniejszy kontrast, z większą ilością detali w ciemnych i jasnych obszarach
    [flat] Mały kontrast, jako punkt wyjścia dla własnych edycji
    [linear] Światło tak jak zostało zmierzone, co wygląda ciemno
    [embedded] Profil który aparat lub inna aplikacja zapisała
   *[file] Zaimportowany profil
}
# { $camera-kind } is "known" with the raw camera name in { $camera }, or "any".
develop-profile-imported-hint = { $camera-kind ->
    [known] Zaimportowany profil dla { $camera }
   *[any] Zaimportowany profil dla dowolnego aparatu
}

# Copy, paste, reset, and profile choice in the Develop toolbar and the Library
# edits menu. RAW is a technical token.
develop-copy-edits = Kopiuj edycje
develop-copy-edits-hint = Kopiuj dostosowania, look i profil aparatu tego zdjęcia. Nie jego warstwy, kadrowanie, korekcję obiektywu i naprawy
develop-paste-edits = Wklej edycje
develop-paste-edits-hint = Użyj skopiowanych dostosowań dla tego zdjęcia
develop-paste-edits-disabled-hint = Najpierw skopiuj edycje innego zdjęcia
develop-paste-edits-hint-selection = Użyj skopiowanych edycji dla wszystkich wybranych zdjęć
develop-paste-edits-disabled-hint-selection = Najpierw skopiuj edycje zdjęcia
develop-paste-repairs = Wklej naprawy
develop-use-preset-menu = Użyj presetu
develop-reset-edits = Resetuj edycje…
develop-camera-profile-menu = Profil aparatu
develop-camera-profile-disabled-hint = Tylko zdjęcia RAW mają profil aparatu
# { $count } is the numeric number of copied settings.
develop-status-copied-settings = Skopiowano { $count ->
    [one] { $count } ustawienie
    [few] { $count } ustawienia
    [many] { $count } ustawień
   *[other] { $count } ustawienia
}
develop-status-nothing-to-copy = To zdjęcie nie ma dostosowań do skopiowania
develop-error-copy-edits = Nie udało się skopiować dostosowań: { $technical-details }
develop-status-nothing-to-paste = Nie ma nic do wklejenia. Najpierw skopiuj edycje zdjęcia
develop-error-change-edits = Nie udało się zmienić edycji: { $technical-details }
# { $count } is the numeric number of photos being checked.
develop-status-checking-profile = Sprawdzanie profilu aparatu dla { $count ->
    [one] { $count } zdjęcia
    [few] { $count } zdjęć
    [many] { $count } zdjęć
   *[other] { $count } zdjęć
}…
develop-error-check-profile = Nie udało się sprawdzić profilu aparatu: { $technical-details }

# The result of a change of edits, mapped from the owned PendingOperation
# descriptor in edit_presets.rs. { $changed }, { $unfit }, and { $failed } are
# numeric arguments with their own plurals; { $unfit-kind } and { $failed-kind }
# are stable select keys ("zero"/"nonzero") that include or omit the complete
# clauses. { $settings } is the numeric number of pasted settings; { $name } is
# the raw camera-profile or preset name.
develop-status-pasted = Wklejono { $settings ->
    [one] { $settings } ustawienie
    [few] { $settings } ustawienia
    [many] { $settings } ustawień
   *[other] { $settings } ustawienia
} do { $changed ->
    [one] { $changed } zdjęcia
    [few] { $changed } zdjęć
    [many] { $changed } zdjęć
   *[other] { $changed } zdjęć
}{ $unfit-kind ->
    [zero] { "" }
   *[nonzero] { ". " }{ $unfit ->
        [one] { $unfit } zdjęcie
        [few] { $unfit } zdjęcia
        [many] { $unfit } zdjęć
       *[other] { $unfit } zdjęcia
    } nie może użyć profilu aparatu
}{ $failed-kind ->
    [zero] { "" }
   *[nonzero] { ". " }nie powiodło się: { $failed ->
        [one] { $failed } zdjęcie
        [few] { $failed } zdjęcia
        [many] { $failed } zdjęć
       *[other] { $failed } zdjęcia
    }
}
develop-status-profile-used = Użyto profilu aparatu „{ $name }” dla { $changed ->
    [one] { $changed } zdjęcia
    [few] { $changed } zdjęć
    [many] { $changed } zdjęć
   *[other] { $changed } zdjęć
}{ $unfit-kind ->
    [zero] { "" }
   *[nonzero] { ". " }{ $unfit ->
        [one] { $unfit } zdjęcie
        [few] { $unfit } zdjęcia
        [many] { $unfit } zdjęć
       *[other] { $unfit } zdjęcia
    } nie może użyć profilu aparatu
}{ $failed-kind ->
    [zero] { "" }
   *[nonzero] { ". " }nie powiodło się: { $failed ->
        [one] { $failed } zdjęcie
        [few] { $failed } zdjęcia
        [many] { $failed } zdjęć
       *[other] { $failed } zdjęcia
    }
}
develop-status-preset-used = Użyto „{ $name }” dla { $changed ->
    [one] { $changed } zdjęcia
    [few] { $changed } zdjęć
    [many] { $changed } zdjęć
   *[other] { $changed } zdjęć
}{ $unfit-kind ->
    [zero] { "" }
   *[nonzero] { ". " }{ $unfit ->
        [one] { $unfit } zdjęcie
        [few] { $unfit } zdjęcia
        [many] { $unfit } zdjęć
       *[other] { $unfit } zdjęcia
    } nie może użyć profilu aparatu
}{ $failed-kind ->
    [zero] { "" }
   *[nonzero] { ". " }nie powiodło się: { $failed ->
        [one] { $failed } zdjęcie
        [few] { $failed } zdjęcia
        [many] { $failed } zdjęć
       *[other] { $failed } zdjęcia
    }
}
develop-status-reset = Zresetowano { $changed ->
    [one] { $changed } zdjęcie
    [few] { $changed } zdjęcia
    [many] { $changed } zdjęć
   *[other] { $changed } zdjęcia
}{ $unfit-kind ->
    [zero] { "" }
   *[nonzero] { ". " }{ $unfit ->
        [one] { $unfit } zdjęcie
        [few] { $unfit } zdjęcia
        [many] { $unfit } zdjęć
       *[other] { $unfit } zdjęcia
    } nie może użyć profilu aparatu
}{ $failed-kind ->
    [zero] { "" }
   *[nonzero] { ". " }nie powiodło się: { $failed ->
        [one] { $failed } zdjęcie
        [few] { $failed } zdjęcia
        [many] { $failed } zdjęć
       *[other] { $failed } zdjęcia
    }
}
# When nothing changed, the operation does not appear. { $unfit-kind } chooses
# between the two bases; the failed clause follows either.
develop-status-nothing-changed = { $unfit-kind ->
    [zero] Nic się nie zmieniło. Zdjęcia już tak wyglądają
   *[nonzero] Nic się nie zmieniło. { $unfit ->
        [one] { $unfit } zdjęcie
        [few] { $unfit } zdjęcia
        [many] { $unfit } zdjęć
       *[other] { $unfit } zdjęcia
    } nie może użyć profilu aparatu
}{ $failed-kind ->
    [zero] { "" }
   *[nonzero] { ". " }nie powiodło się: { $failed ->
        [one] { $failed } zdjęcie
        [few] { $failed } zdjęcia
        [many] { $failed } zdjęć
       *[other] { $failed } zdjęcia
    }
}

# The reset confirmation, with complete title, text, and accept messages.
# { $count } is the numeric number of photos to reset.
develop-reset-question = Zresetować edycje { $count ->
    [one] { $count } zdjęcia
    [few] { $count } zdjęć
    [many] { $count } zdjęć
   *[other] { $count } zdjęć
}?
develop-reset-text = Dostosowania, warstwy, kadrowanie i naprawy są usuwane. Historia każdego zdjęcia w Wywoływaniu zachowuje wcześniejsze edycje.
develop-reset-accept = Resetuj edycje

# The presets panel and its save and manage dialogs. DialogCancel is shared;
# the action labels are scoped to the Develop dialogs.
develop-presets-title = Presety
develop-save-as-preset = Zapisz jako preset…
develop-save-as-preset-hint = Zapisz dostosowania i look dla innych zdjęć
develop-save-as-preset-disabled-hint = To zdjęcie nie ma dostosowań do zapisania
develop-rename-or-delete = Zmień nazwę lub usuń…
develop-no-presets = Brak zapisanych presetów
develop-save-preset-title = Zapisz jako preset
develop-preset-name-hint = Nazwa
develop-preset-replace-warning = To zastępuje preset o tej samej nazwie
develop-action-save = Zapisz
develop-action-replace = Zastąp
develop-action-rename = Zmień nazwę
develop-action-delete = Usuń
develop-action-close = Zamknij
develop-action-import = Importuj…
develop-action-export = Eksportuj…
develop-action-export-all = Eksportuj wszystko…
# { $name } is the raw preset name.
develop-status-preset-saved = Zapisano preset „{ $name }”
# { $name } is the raw new preset name.
develop-status-preset-renamed = Zmieniono nazwę presetu na „{ $name }”
develop-status-preset-name-taken = Preset o tej nazwie już istnieje
develop-error-preset-rename = Nie udało się zmienić nazwy presetu: { $technical-details }
# { $name } is the raw deleted preset name.
develop-status-preset-deleted = Usunięto preset „{ $name }”
develop-error-import-presets-save = Nie udało się zapisać presetów importu: { $technical-details }
develop-error-presets-save = Nie udało się zapisać presetów: { $technical-details }
# A standalone count label beside a preset name in the manage list, formatted
# immediately for that widget, never embedded in a status sentence.
develop-setting-count = { $count ->
    [one] { $count } ustawienie
    [few] { $count } ustawienia
    [many] { $count } ustawień
   *[other] { $count } ustawienia
}

# The shared manage list of preset_dialog.rs.
develop-manage-empty = Nic nie jest zapisane
develop-rename-disabled-hint = Wpisz nazwę która nie jest jeszcze używana

# Layer templates: the toolbar menu, the dialogs, the reports, and the
# mask-doubt signs. Template names and paths are raw values; raw name lists are
# joined only as raw list values when the status is rendered.
develop-add-layer-template-menu = Dodaj szablon warstwy
develop-templates-menu = Szablony
develop-templates-menu-hint = Użyj tych samych warstw w kilku zdjęciach
develop-no-templates = Brak szablonów
develop-save-as-template = Zapisz jako szablon…
develop-save-as-template-hint = Zapisz warstwy z ich maskami aby użyć ich w innych zdjęciach
develop-save-as-template-disabled-hint = To zdjęcie nie ma warstw
develop-manage-templates = Zarządzaj szablonami…
# { $count } is the numeric number of layers the template adds.
develop-template-add-hint = Dodaj { $count ->
    [one] { $count } warstwę
    [few] { $count } warstwy
    [many] { $count } warstw
   *[other] { $count } warstwy
}
# A standalone count label beside a template name in the manage list, formatted
# immediately for that widget, never embedded in a status sentence.
develop-layer-count = { $count ->
    [one] { $count } warstwa
    [few] { $count } warstwy
    [many] { $count } warstw
   *[other] { $count } warstwy
}
# { $doubt } is a stable select key of the mask doubt; the click instruction is
# part of the complete hint message, after the line break.
develop-mask-doubt-hint = { $doubt ->
    [painted] Ta maska była malowana dla innego zdjęcia. Sprawdź czy pasuje
    [found-subject] To było ponownie wyszukane na tym zdjęciu. Sprawdź czy to właściwy obszar
   *[missing-subject] Nie znaleziono nic odpowiedniego na tym zdjęciu, więc warstwa jest ukryta. Wybierz jej obszar, a następnie pokaż warstwę
}.{ "\u000A" }Kliknij aby usunąć ten znak.
# { $added } and { $missing } are numeric; { $missing-kind } and { $check-kind }
# are stable select keys ("zero"/"nonzero") for the complete clauses.
develop-status-layers-added = Dodano { $added ->
    [one] { $added } warstwę
    [few] { $added } warstwy
    [many] { $added } warstw
   *[other] { $added } warstwy
}{ $missing-kind ->
    [zero] { "" }
   *[nonzero] { ". " }{ $missing ->
        [one] { $missing } warstwa bez pasującego obszaru jest ukryta
        [few] { $missing } warstwy bez pasującego obszaru są ukryte
        [many] { $missing } warstw bez pasującego obszaru jest ukrytych
       *[other] { $missing } warstwy bez pasującego obszaru są ukryte
    }
}{ $check-kind ->
    [zero] { "" }
   *[nonzero] { ". " }Sprawdź maski oznaczone ⚠
}
develop-layer-templates-title = Szablony warstw
# { $name } is the raw template name.
develop-status-template-saved = Zapisano szablon „{ $name }”
# { $name } is the raw new template name.
develop-status-template-renamed = Zmieniono nazwę szablonu na „{ $name }”
# { $name } is the raw deleted template name.
develop-status-template-deleted = Usunięto szablon „{ $name }”
develop-status-no-layers-to-save = Nie ma warstw do zapisania
develop-error-template-save = Nie udało się zapisać szablonu: { $technical-details }
develop-error-templates-save = Nie udało się zapisać szablonów: { $technical-details }
develop-error-templates-import = Nie udało się zaimportować szablonów warstw: { $technical-details }
# { $count } is the numeric number of imported templates; { $path } is the raw
# path; { $renamed-kind } and { $mask-check-kind } are stable select keys;
# { $names } are the raw final template names, joined only at render.
develop-status-templates-imported = Zaimportowano { $count ->
    [one] { $count } szablon
    [few] { $count } szablony
    [many] { $count } szablonów
   *[other] { $count } szablony
} z { $path }{ $renamed-kind ->
    [zero] { "" }
   *[nonzero] { ". " }Zmieniono nazwy konfliktów; ostateczne nazwy: { $names }
}{ $mask-check-kind ->
    [zero] { "" }
   *[nonzero] { ". " }Sprawdź maski oznaczone ⚠ po ich zastosowaniu
}
develop-status-template-gone = Szablon nie jest już zapisany
# { $count } is the numeric number of exported templates; { $path } is raw.
develop-status-templates-exported = Wyeksportowano { $count ->
    [one] { $count } szablon
    [few] { $count } szablony
    [many] { $count } szablonów
   *[other] { $count } szablony
} do { $path }
develop-error-templates-export = Nie udało się wyeksportować szablonów warstw: { $technical-details }
# { $name } is the raw template name.
develop-status-adding-template = Dodawanie „{ $name }”…
# { $name } is the raw template name; { $count } is the numeric photo count.
develop-status-adding-template-to = Dodawanie „{ $name }” do { $count ->
    [one] { $count } zdjęcia
    [few] { $count } zdjęć
    [many] { $count } zdjęć
   *[other] { $count } zdjęć
}…
develop-error-add-layers = Nie udało się dodać warstw: { $technical-details }
# { $changed }, { $check }, and { $failed } are numeric; { $check-kind } and
# { $failed-kind } are stable select keys ("zero"/"nonzero").
develop-status-templates-added = Dodano warstwy do { $changed ->
    [one] { $changed } zdjęcia
    [few] { $changed } zdjęć
    [many] { $changed } zdjęć
   *[other] { $changed } zdjęć
}{ $check-kind ->
    [zero] { "" }
   *[nonzero] { ". " }Sprawdź maski { $check ->
        [one] { $check } zdjęcia
        [few] { $check } zdjęć
        [many] { $check } zdjęć
       *[other] { $check } zdjęć
    } w Wywoływaniu, oznaczone ⚠
}{ $failed-kind ->
    [zero] { "" }
   *[nonzero] { ". " }nie powiodło się: { $failed ->
        [one] { $failed } zdjęcie
        [few] { $failed } zdjęcia
        [many] { $failed } zdjęć
       *[other] { $failed } zdjęcia
    }
}
# The app-supplied filter name of the native template file dialogs. The default
# filename payloads stay unchanged raw values.
develop-template-file-filter = Szablony warstw
develop-save-template-title = Zapisz warstwy jako szablon
develop-template-name-hint = Nazwa, jak Portret
# { $count } is the raw numeric number of selected layers.
develop-template-only-selected = Tylko wybrane ({ $count })
# { $count } is the raw numeric number of all layers.
develop-template-whole-stack = Cały stos ({ $count })
develop-template-masks-note = Maski również są zapisywane. Obiekty, ludzie i niebo są ponownie wyszukiwane w każdym zdjęciu.
develop-template-replace-warning = To zastępuje szablon o tej samej nazwie

# The lens panel. Lens names, camera names, and diagnostics are raw values and
# stay verbatim. Unit suffixes (" mm", "f/…") and the numeric slider formats
# stay raw, like the other Develop units. The *-kind arguments are stable
# select keys, so each text is one complete message whose branches a
# translation can reword.
develop-lens-correct = Skoryguj obiektyw
develop-lens-correct-hint = Wyłącz aby porównać. Ustawienia są zachowywane.
develop-lens-profile-title = Profil
develop-lens-manual-title = Ręczny
develop-lens-reset = Resetuj
develop-lens-fringes-title = Obwódki na jasnych krawędziach
develop-lens-zoom-hint = Powiększ do 100% aby to ocenić.
develop-lens-applies-hint = Stosuje się do całego zdjęcia, przed wszystkimi warstwami.
# Slider labels shared by the manual group and the profile amounts.
develop-lens-distortion = Dystorsja
develop-lens-corners = Rogi
develop-lens-red-cyan = Czerwony / Cyjan
develop-lens-blue-yellow = Niebieski / Żółty
develop-lens-purple = Fioletowy
develop-lens-green = Zielony
develop-lens-use-profile = Użyj profilu obiektywu
develop-lens-use-profile-hint = Z Lensfun, zaimportowanego profilu XML lub samego zdjęcia
develop-lens-choose = Wybierz obiektyw…
# The hover text of the Import… button (develop-action-import).
develop-lens-import-hint = Importuj profile obiektywów Lensfun XML lub XML.GZ
develop-lens-source-database = Baza danych
develop-lens-source-database-hint = Z Lensfun lub z profilu który zaimportowałeś
develop-lens-source-embedded = Ze zdjęcia
# Also the weak text below an embedded profile; same words, one message.
develop-lens-source-embedded-hint = Zapisane w zdjęciu przez aparat
# { $name } is the raw detected lens name.
develop-lens-found = Znaleziono: { $name }
develop-lens-photo-contains-profile = Zdjęcie zawiera profil.
# { $stored-kind } is "known" with the raw stored lens name in { $lens }, or
# "unknown" without one.
develop-lens-not-found = { $stored-kind ->
    [known] Na pewno nie znaleziono: { $lens }
   *[unknown] Zdjęcie nie zawiera nazwy obiektywu.
}
develop-lens-finished-photo-hint = Wiele aparatów już koryguje gotowe zdjęcia. Najpierw sprawdź proste linie.
develop-lens-search-hint = Szukaj, na przykład: 24-70 2.8
# { $source } is a stable select key ("imported"/"lensfun"); { $name } is the
# raw lens name, shown verbatim by both branches.
develop-lens-choice-name = { $source ->
    [imported] { $name } (zaimportowany)
   *[lensfun] { $name }
}
# { $found-kind } is a stable select key ("none"/"some"/"capped"); { $count }
# and { $shown } are numeric.
develop-lens-search-count = { $found-kind ->
    [none] Nie znaleziono obiektywu
    [some] Znaleziono { $count }
   *[capped] Pokazano { $shown } z { $count }
}
develop-lens-focal-length-hint = Ogniskowa
develop-lens-aperture-hint = Przysłona. Potrzebna do korekcji ciemnych rogów
# { $profile-kind } is a stable select key ("embedded"/"database").
develop-lens-amount-missing-hint = { $profile-kind ->
    [embedded] Zdjęcie tego nie zawiera lub nie w znanej formie
   *[database] Nie zmierzone dla tego obiektywu
}
develop-lens-remove-fringes = Usuń obwódki kolorów
develop-error-lens-correction = Tej korekcji obiektywu nie można użyć: { $technical-details }
develop-status-lens-profile-unusable = Tego profilu obiektywu nie można użyć dla tego zdjęcia
develop-error-lens-profiles-import = Nie udało się zaimportować profili obiektywów: { $technical-details }
# The app-supplied filter name of the native lens-profile file dialog.
develop-lens-file-filter = Profile Lensfun XML
develop-status-lens-profile-already-imported = Ten plik profilu obiektywu jest już zaimportowany
# The structured import report. { $added } and { $more } are numeric;
# { $renamed-shape } is a stable select key ("none"/"one"/"two"/"three"/
# "more") that selects how many raw old/new name pairs the message shows, so
# no renamed list is flattened into an English string. The string literals
# keep the exact spaces and punctuation of the previous status.
develop-status-lens-profiles-imported = Zaimportowano { $added ->
    [one] { $added } wpis profilu obiektywu
    [few] { $added } wpisy profilu obiektywu
    [many] { $added } wpisów profilu obiektywu
   *[other] { $added } wpisy profilu obiektywu
}{ $renamed-shape ->
    [none] { "" }
    [one] { "; zmieniono nazwę " }„{ $old-1 }” → „{ $new-1 }”
    [two] { "; zmieniono nazwę " }„{ $old-1 }” → „{ $new-1 }”, „{ $old-2 }” → „{ $new-2 }”
    [three] { "; zmieniono nazwę " }„{ $old-1 }” → „{ $new-1 }”, „{ $old-2 }” → „{ $new-2 }”, „{ $old-3 }” → „{ $new-3 }”
   *[more] { "; zmieniono nazwę " }„{ $old-1 }” → „{ $new-1 }”, „{ $old-2 }” → „{ $new-2 }”, „{ $old-3 }” → „{ $new-3 }” i { $more } więcej
}

# The look panel. Look and profile names, camera names, and diagnostics are
# raw values and stay verbatim. Camera-profile presentation reuses the shared
# develop-profile-* messages through develop::profile_text.
develop-look-profile-label = Profil aparatu
develop-look-profile-label-hint = Jak światło zmierzone przez aparat staje się kolorami
# The raw file diagnostic is identified as technical details.
develop-look-profile-not-used = ⚠ Profil nie jest używany: { $technical-details }
# { $camera } is the raw camera name.
develop-look-default-for-camera = Użyj dla nowych zdjęć z { $camera }
# { $group } is a stable select key ("color"/"film"/"cinema"/"black-white"/
# "imported") of the look group, never the translated label.
develop-look-group = { $group ->
    [color] Kolor
    [film] Film
    [cinema] Kino
    [black-white] Cz-B
   *[imported] Zaimportowane
}
develop-look-empty-hint = Importuj tabele kolorów (.cube) aby użyć ich tutaj.
# The hover text of the Import… button (develop-action-import).
develop-look-import-button-hint = Tabele kolorów (.cube) i profile aparatu (.dcp)
# { $name } is the raw look name; the raw file diagnostic is identified as
# technical details.
develop-look-not-used = ⚠ „{ $name }” nie jest używany: { $technical-details }
develop-look-amount = Ilość
# The display name of the tile that stands for the photo without a look. The
# functional name of that synthetic look stays unchanged.
develop-look-none = Brak
# { $look-kind } is "none" or "some" with the raw look name in { $name }.
develop-look-section-title = { $look-kind ->
    [none] Looki
   *[some] Looki: { $name }
}
develop-look-remove-from-list = Usuń z listy
# { $name } is the raw shown name of the imported file. This text came from a
# Rust line-continuation literal; the whitespace is byte-identical.
develop-look-remove-hint = Usuń „{ $name }” z listy. Zdjęcia które go używają pozostają bez zmian i możesz go ponownie zaimportować
develop-error-look-previews = Nie udało się pokazać looków: { $technical-details }
develop-error-look-list-store = Nie udało się zapisać listy looków: { $technical-details }
develop-error-look-import = Nie udało się zaimportować looka: { $technical-details }
# The structured import status. { $kind } is a stable select key
# ("look"/"profile-camera"/"profile"); { $name } and { $camera } are raw
# values shown verbatim by the branches that use them.
develop-status-look-imported = { $kind ->
    [look] Zaimportowano look „{ $name }”
    [profile-camera] Zaimportowano profil „{ $name }” dla { $camera }
   *[profile] Zaimportowano profil „{ $name }”
}
# The app-supplied filter name of the native look file dialog.
develop-look-file-filter = Looki i profile aparatu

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
develop-layers-add-menu = + Warstwa
develop-layers-add-question = Który obszar ma zmienić?
develop-layers-whole-photo = Całe zdjęcie
develop-layers-add-menu-hint = Dodaj warstwę ze wszystkimi dostosowaniami, dla całego zdjęcia lub jego części
develop-layers-action-group = Grupa
develop-layers-action-duplicate = Duplikuj
develop-layers-action-ungroup = Rozgrupuj
develop-layers-save-as-template = Zapisz jako szablon…
# The toolbar button hints, combined with their shortcut by shortcut-hint.
develop-layers-group-hint = Grupuj wybrane warstwy
develop-layers-duplicate-hint = Duplikuj wybrane warstwy
develop-layers-delete-hint = Usuń wybrane warstwy
develop-layers-select-first-hint = Najpierw wybierz warstwę
develop-layers-nodes-toggle = Węzły
develop-layers-nodes-toggle-hint = Pokaż warstwy i maski jako połączone węzły, aby przenosić maski między warstwami
# Also the hover text of the background node in the node view.
develop-layers-background-hint = Dostosuj całe zdjęcie
# Also the plain hover text of the eye button in the node view.
develop-layers-show-hide = Pokaż lub ukryj
# { $collapsed-kind } is a stable select key ("collapsed"/"expanded").
develop-layers-group-visibility-hint = { $collapsed-kind ->
    [collapsed] Pokaż warstwy w tej grupie
   *[expanded] Ukryj warstwy w tej grupie
}
develop-layers-color-tag-hint = Zmień kolor
develop-layers-move-down-hint = Przenieś w dół
develop-layers-move-up-hint = Przenieś w górę
# { $modifiers } is the raw formatted command modifier of the platform. The
# newline is byte-identical to the previous literal.
develop-layers-name-hint = Kliknij dwukrotnie aby zmienić nazwę, kliknij prawym dla więcej.{ "\u000A" }{ $modifiers }+klik i Shift+klik wybierają kilka warstw.
develop-layers-opacity = Krycie
develop-layers-blend-mode = Tryb mieszania
# { $count } is the numeric number of layers in the group.
develop-layers-group-count = Grupa z { $count ->
    [one] { $count } warstwą
    [few] { $count } warstwami
    [many] { $count } warstwami
   *[other] { $count } warstwami
}
develop-layers-add-for = Dodaj warstwę dla

# The mask section, the mask shape settings, and the brush settings.
develop-layers-add-area-menu = + Obszar
develop-layers-add-area-hint = Dodaj obszar do maski tej warstwy
develop-layers-show-mask = Pokaż maskę
develop-layers-show-mask-hint = Pokoloruj maskowany obszar na czerwono. Warstwy bez żadnych zmian zawsze ją pokazują
develop-layers-whole-photo-mask-note = Warstwa zmienia całe zdjęcie.
develop-layers-edit-mask-hint = Edytuj tę maskę
develop-layers-remove-hint = Usuń
develop-layers-feather = Piórkowanie
develop-layers-edge-smoothness = Gładkość krawędzi
develop-layers-edge-smoothness-hint = Ignoruj szumy i drobną teksturę w zakresach jasności i koloru
develop-layers-density = Gęstość
develop-layers-invert = Odwróć
develop-layers-linear-gradient-note = Przeciągnij uchwyty na zdjęciu. Pełny efekt zaczyna się od zielonego.
develop-layers-radial-gradient-note = Przeciągnij uchwyty na zdjęciu: zielony przenosi, czerwony zmienia rozmiar, niebieski obraca.
develop-layers-brush-paint = Maluj
develop-layers-brush-paint-hint = Dodaj do maski
develop-layers-brush-erase = Gumka
develop-layers-brush-erase-hint = Usuń z maski (lub przytrzymaj Alt podczas malowania)
develop-layers-brush-clear = Wyczyść
develop-layers-darkest = Najciemniejsze
develop-layers-brightest = Najjaśniejsze
# Also the smoothness slider of the color range in the area tools.
develop-layers-smoothness = Gładkość
# Also the pick label of the color range in the area tools.
develop-layers-pick-from-photo = Wybierz ze zdjęcia
develop-layers-pick-luminance-hint = Kliknij zdjęcie aby wybrać jego jasność tam
# This text came from a Rust line-continuation literal; the whitespace is
# byte-identical to the previous text.
develop-layers-subject-note = Wybrane według koloru. Jeśli czegoś brakuje, narysuj inną ramkę narzędziem Obiekt lub maluj pędzlem.
# Also the weak note of the people mask in the people tool.
develop-layers-sky-note = Jeśli czegoś brakuje lub jest za dużo, dodaj pędzel.
develop-layers-brush-size = Rozmiar
develop-layers-brush-hardness = Twardość
develop-layers-brush-strength = Siła
develop-layers-pen-pressure = Nacisk pióra
develop-layers-brush-note = Przeciągnij na zdjęciu aby malować. [ i ] zmieniają rozmiar.

# The area tools: the color range and the canvas note of the active tool.
develop-areas-remove-color-hint = Kliknij aby usunąć
develop-areas-pick-color-hint = Kliknij kolor na zdjęciu. Shift+klik dodaje inny kolor
develop-areas-tolerance = Tolerancja
# { $note } is a stable select key of the canvas note.
develop-canvas-note = { $note ->
    [camera-jpeg] JPEG z aparatu
    [before] Przed
    [guides] Rysuj linie wzdłuż krawędzi które powinny być pionowe lub poziome
    [repair] Kliknij plamę lub czerwone oko, lub maluj nad nią
    [brush-dodge] Maluj aby rozjaśnić. Alt cofa
    [brush-burn] Maluj aby przyciemnić. Alt cofa
    [brush] Maluj. Alt gumkuje
    [linear] Przeciągnij od pełnego efektu do miejsca gdzie się kończy
    [radial] Przeciągnij od środka do krawędzi
    [luminance] Kliknij jasność aby wybrać
    [range-color] Kliknij kolor aby wybrać. Shift+klik dodaje inny kolor
    [hue] Kliknij kolor lub wybierz go w kole kolorów
    [subject] Narysuj ramkę wokół całego obiektu
    [mixer-color] Kliknij kolor aby zmienić
    [grey] Kliknij coś co powinno być szare
   *[color-chart] Przesuń rogi na te z 24 pól kolorów
}

# The people tool and the retouch menu. The part and retouch names that are
# stored as layer names stay raw through parts_name and Retouch::name; these
# selects are the display mapping with stable keys.
# { $part } is a stable select key of a person part.
develop-person-part-name = { $part ->
    [person] Cała osoba
    [head] Głowa
    [hair] Włosy
    [clothes] Ubranie
    [face-skin] Skóra twarzy
    [body-skin] Skóra ciała
    [eyes] Oczy
    [irises] Tęczówki
    [eyebrows] Brwi
    [lips] Usta
   *[teeth] Zęby
}
# { $part } is a stable select key of a person part.
develop-person-part-hint = { $part ->
    [person] Z ubraniem i tym co trzyma
    [head] Włosy, twarz, czapki i okulary, bez szyi
    [hair] Również brody, jeśli są długie
    [clothes] Wszystko co nosi
    [face-skin] Bez oczu, brwi i ust, na przykład aby je wygładzić
    [body-skin] Szyja, ramiona, dłonie i nogi
    [eyes] Wszystko między powiekami obu oczu
    [irises] Kolorowa część obu oczu, ze źrenicami
    [eyebrows] Obie brwi
    [lips] Bez wnętrza ust
   *[teeth] Wnętrze otwartych ust
}
# Also the "People" menu button of the layers panel.
develop-people-name = Ludzie
develop-people-retouch-label = Retusz
develop-people-remove-blemishes = Usuń niedoskonałości
develop-people-remove-blemishes-hint = Napraw pryszcze i małe plamy na twarzach. Następnie możesz zmienić każdą naprawę
develop-people-remove-red-eyes = Usuń czerwone oczy
develop-people-remove-red-eyes-hint = Przyciemnij źrenice które są czerwone od lampy błyskowej
# { $retouch } is a stable select key. The English branches are
# byte-identical to Retouch::name, which stays the stored layer name.
develop-retouch-name = { $retouch ->
    [smooth-skin] Gładka skóra
    [brighten-eyes] Rozjaśnij oczy
   *[whiten-teeth] Wybiel zęby
}
# { $retouch } is a stable select key, shared with develop-retouch-name. The
# smooth-skin text came from a Rust line-continuation literal; the whitespace
# is byte-identical.
develop-retouch-hint = { $retouch ->
    [smooth-skin] Dodaj warstwę która wyrównuje skórę i zachowuje jej pory. Zmień ją w karcie Detal
    [brighten-eyes] Dodaj warstwę która rozjaśnia i wyostrza wszystkie oczy
   *[whiten-teeth] Dodaj warstwę która rozjaśnia zęby i zmniejsza ich żółć
}
develop-people-choose = Wybierz ludzi…
develop-people-choose-hint = Znajdź ludzi na tym zdjęciu ponownie, aby wybrać tylko niektórych
develop-people-everyone = Wszyscy
develop-people-everyone-hint = Wybierz te części wszystkich ludzi
develop-people-person-hint = Wybierz tylko tę osobę. Kliknij inne aby je dodać
# { $number } is the numeric 1-based index of the portrait.
develop-people-person-number = Osoba { $number }

# The node view. The window title is display-only; the window keeps the
# stable identity salt "Nodes" in node_view.rs.
develop-nodes-title = Węzły
develop-nodes-photo = Zdjęcie
develop-nodes-look = Look
develop-nodes-result = Wynik
develop-nodes-mask = Maska
develop-nodes-drag-layer-hint = Przeciągnij na inną warstwę aby zmienić kolejność
develop-nodes-drag-mask-hint = Przeciągnij na inną warstwę aby użyć jej tam. Jeśli ma maskę, są zamieniane
# The node summary wrappers take each part as a complete message or raw value
# in a named argument, so translations reorder the parts instead of
# assembling fragments; a single part needs no wrapper.
develop-nodes-summary-two = { $first } · { $second }
develop-nodes-summary-three = { $first } · { $second } · { $third }
# { $count } is the numeric number of layers in the group.
develop-nodes-layer-count = { $count ->
    [one] { $count } warstwa
    [few] { $count } warstwy
    [many] { $count } warstw
   *[other] { $count } warstwy
}
develop-nodes-mask-empty = Pusta
# { $shape } is the display name of the first mask component, formatted as a
# complete message; { $count } is the numeric number of the other ones.
develop-nodes-mask-summary = { $shape } + { $count }

# Shared selects of the layers and mask UI. The English branches are
# byte-identical to the previous Debug and literal texts.
# { $mode } is a stable select key of a blend mode.
develop-blend-mode-name = { $mode ->
    [normal] Normalny
    [multiply] Mnożenie
    [screen] Ekran
    [overlay] Nakładka
    [soft-light] Miękkie światło
    [hard-light] Twarde światło
    [color] Kolor
    [luminosity] Luminancja
    [hue] Barwa
    [saturation] Nasycenie
    [difference] Różnica
    [lighter-color] Jaśniejszy kolor
   *[darker-color] Ciemniejszy kolor
}
# { $combine } is a stable select key of a mask combine mode.
develop-mask-combine-name = { $combine ->
    [add] Dodaj
    [subtract] Odejmij
   *[intersect] Przetnij
}
# { $shape } is a stable select key of a mask shape or area tool; { $parts }
# is the display name of the people parts, formatted as a complete message
# and used only by the people branch. The English branches are byte-identical
# to shape_name, which stays the stored functional name.
develop-mask-shape-name = { $shape ->
    [linear-gradient] Gradient liniowy
    [radial-gradient] Gradient radialny
    [brightness-range] Zakres jasności
    [color-range] Zakres koloru
    [color-wheel] Koło kolorów
    [brush] Pędzel
    [subject] Obiekt
    [people] { $parts }
    [sky] Niebo
    [ai-subject] Obiekt AI
   *[ai-sky] Niebo AI
}

# Statuses of the layers, areas, people, and nodes. Counts are numeric
# arguments with plurals or stable select keys; names are raw values.
# { $count } is the numeric number of deleted layers.
develop-status-layers-deleted = Usunięto { $count ->
    [one] { $count } warstwę
    [few] { $count } warstwy
    [many] { $count } warstw
   *[other] { $count } warstwy
}
# { $count } is the numeric number of duplicated layers.
develop-status-layers-duplicated = Zduplikowano { $count ->
    [one] { $count } warstwę
    [few] { $count } warstwy
    [many] { $count } warstw
   *[other] { $count } warstwy
}
# { $count } is the numeric number of grouped layers.
develop-status-layers-grouped = Zgrupowano { $count ->
    [one] { $count } warstwę
    [few] { $count } warstwy
    [many] { $count } warstw
   *[other] { $count } warstwy
}
develop-status-group-dissolved = Grupa rozwiązana
# { $name } is the raw name of the added layer.
develop-status-layer-added = Dodano warstwę: { $name }
develop-status-looking-for-subject = Szukanie obiektu…
develop-status-subject-selected = Obiekt wybrany. Popraw go większą liczbą ramek lub pędzlem
develop-status-looking-for-sky = Szukanie nieba…
develop-status-sky-selected = Niebo wybrane. Popraw je pędzlem
# Also the label while the people mask searches in the people tool.
develop-status-looking-for-people = Szukanie ludzi…
# { $found-kind } is a stable select key ("none"/"one"/"many"); { $count } is
# the numeric number of faces and is used only by the many branch.
develop-status-faces-found = { $found-kind ->
    [none] Nie znaleziono twarzy
    [one] Znaleziono jedną twarz
   *[many] Znaleziono twarzy: { $count }
}
develop-status-no-face-found = Nie znaleziono twarzy. Sprawdź czy wybrano właściwe rzeczy
# { $name } is the raw stored name of the selected parts.
develop-status-parts-selected = Wybrano: { $name }. Wybierz więcej części po prawej
# { $moved-kind } is a stable select key ("exchanged"/"moved").
develop-status-mask-moved = { $moved-kind ->
    [exchanged] Zamieniono maski obu warstw
   *[moved] Przeniesiono maskę na inną warstwę
}

# Errors of the layers, areas, people, and nodes. Structured service and task
# errors map at the app boundary; unmapped diagnostics stay raw technical
# details after the colon, byte-identical to the old contexts.
develop-error-layers-delete = Nie udało się usunąć warstw: { $technical-details }
develop-error-layers-duplicate = Nie udało się zduplikować warstw: { $technical-details }
develop-error-layers-toggle = Nie udało się przełączyć warstw: { $technical-details }
develop-error-layers-group = Nie udało się zgrupować warstw: { $technical-details }
develop-error-layers-ungroup = Nie udało się rozgrupować: { $technical-details }
# Shared by the layers panel and the node view.
develop-error-layer-toggle = Nie udało się przełączyć warstwy: { $technical-details }
# Shared by the layers panel and the node view.
develop-error-layer-move = Nie udało się przenieść warstwy: { $technical-details }
develop-error-layer-color-tag = Nie udało się ustawić tagu koloru: { $technical-details }
develop-error-layer-thumbnail = Nie udało się renderować miniatury warstwy: { $technical-details }
develop-error-layer-rename = Nie udało się zmienić nazwy warstwy: { $technical-details }
develop-error-layer-opacity = Nie udało się ustawić krycia: { $technical-details }
develop-error-layer-blend-mode = Nie udało się ustawić trybu mieszania: { $technical-details }
develop-error-layer-adjustments = Nie udało się zmienić dostosowań: { $technical-details }
develop-error-mask-combine = Nie udało się ustawić trybu łączenia: { $technical-details }
develop-error-mask-remove = Nie udało się usunąć maski: { $technical-details }
develop-error-mask-feather = Nie udało się ustawić piórkowania: { $technical-details }
develop-error-mask-edge-smoothness = Nie udało się ustawić gładkości krawędzi: { $technical-details }
develop-error-mask-density = Nie udało się ustawić gęstości: { $technical-details }
develop-error-mask-invert = Nie udało się odwrócić maski: { $technical-details }
# Shared by the layers panel, the area tools, and the people tool.
develop-error-mask-change = Nie udało się zmienić maski: { $technical-details }
develop-error-mask-clear-strokes = Nie udało się wyczyścić pociągnięć: { $technical-details }
develop-error-mask-add = Nie udało się dodać maski: { $technical-details }
develop-error-layer-add = Nie udało się dodać warstwy: { $technical-details }
develop-error-range-color-pick = Nie udało się wybrać koloru zakresu: { $technical-details }
# Shared by the area tools and the people tool.
develop-error-nothing-selected = Nic nie wybrano: { $technical-details }
develop-error-nothing-changed = Nic się nie zmieniło: { $technical-details }
develop-error-mask-move = Nie udało się przenieść maski: { $technical-details }

# The crop tool. Fixed ratio names are raw numeric readouts in Rust
# ("{long} : {short}"), so only the worded ones are catalog messages.
develop-crop-ratio-label = Proporcje
develop-crop-ratio-free = Dowolne
develop-crop-ratio-original = Oryginalne
develop-crop-swap = Zamień
develop-crop-swap-hint = Zamień szerokość i wysokość
develop-crop-straighten = Wyprostuj
develop-crop-perspective-vertical = Pionowo
develop-crop-perspective-horizontal = Poziomo
# The turn buttons keep their icons in the catalog message, so Rust does not
# assemble the icon and the word from fragments.
develop-crop-turn-left = ⟲ Lewo
develop-crop-turn-left-hint = Obróć o 90° przeciwnie do ruchu wskazówek zegara
develop-crop-turn-right = ⟳ Prawo
develop-crop-turn-right-hint = Obróć o 90° zgodnie z ruchem wskazówek zegara
develop-crop-flip = Odbij
develop-crop-flip-hint = Zamień lewo i prawo
develop-crop-reset = Resetuj
develop-crop-reset-hint = Pokaż całe zdjęcie tak jak zostało zrobione
# Shared by the crop and the repair tool.
develop-done = Gotowe
develop-crop-done-hint = Zamknij narzędzie kadrowania (Enter)
develop-crop-straighten-by-lines = Wyprostuj według linii
# { $upright } is a stable select key ("level"/"vertical"/"full"). The hints
# are complete messages: the previous ", by lines that are found in it" suffix
# is part of each branch, not assembled in Rust.
develop-crop-upright-name = { $upright ->
    [level] Poziom
    [vertical] Pionowo
   *[full] Pełne
}
develop-crop-upright-hint = { $upright ->
    [level] Tylko obróć zdjęcie, według linii które w nim znaleziono
    [vertical] Uczyń ściany i inne pionowe linie równoległymi, według linii które w nim znaleziono
   *[full] Uczyń pionowe i poziome linie równoległymi, według linii które w nim znaleziono
}
develop-crop-draw-lines = Rysuj linie
# The previous Rust line-continuation literal is byte-identical here.
develop-crop-draw-lines-hint = Rysuj wzdłuż krawędzi które powinny być pionowe lub poziome. Jedna linia obraca zdjęcie. Dwie tego samego rodzaju również korygują perspektywę
develop-crop-remove-lines = Usuń linie
develop-crop-remove-lines-hint = Zdjęcie pozostaje bez zmian
develop-status-crop-line-too-strong = Ta linia wymagałaby zbyt silnej korekcji
develop-status-looking-for-lines = Szukanie linii…
develop-status-photo-straightened = Zdjęcie wyprostowane

# The repair tool.
develop-error-repairs-place = Nie udało się umieścić napraw: { $technical-details }
develop-error-repair-move = Nie udało się przenieść naprawy: { $technical-details }
develop-error-repair-source-move = Nie udało się przenieść źródła: { $technical-details }
develop-error-nothing-repaired = Nic nie naprawiono: { $technical-details }
develop-error-repair-delete = Nie udało się usunąć naprawy: { $technical-details }
develop-status-repair-deleted = Usunięto naprawę
develop-error-repair-change = Nie udało się zmienić naprawy: { $technical-details }
# { $number } is the raw 1-based index of the selected repair, { $count } the
# raw total number of repairs.
develop-repair-selected = Naprawa { $number } z { $count }
develop-repair-new = Nowe naprawy
# { $kind } is a stable select key ("heal"/"clone"/"red-eye").
develop-repair-kind-name = { $kind ->
    [heal] Gojenie
    [clone] Klonowanie
   *[red-eye] Czerwone oko
}
develop-repair-kind-hint = { $kind ->
    [heal] Użyj struktury innej części, z kolorem i jasnością wokół plamy
    [clone] Skopiuj inną część taką jaka jest
   *[red-eye] Przyciemnij czerwoną źrenicę. Wszystko inne w kole pozostaje
}
develop-repair-size = Rozmiar
develop-repair-softness = Miękkość
develop-repair-other-source = Inne źródło
develop-repair-other-source-hint = Użyj innej części zdjęcia. Możesz również przeciągnąć białe koło
# Combined with its shortcut by shortcut-hint, like the toolbar hints.
develop-repair-delete-hint = Usuń tę naprawę
develop-repair-delete-all = Usuń wszystkie
develop-error-repairs-delete = Nie udało się usunąć napraw: { $technical-details }
# { $count } is the raw number of deleted repairs. The previous English used
# the plural for every count, also for one; that output stays byte-identical.
develop-status-repairs-deleted = Usunięto napraw: { $count }
develop-repair-note = Naprawy zmieniają zdjęcie poniżej wszystkich warstw i dostosowań.

# The repair search.
develop-repair-search-dust = Kurz
develop-repair-search-sensitivity = Czułość
develop-repair-search-dust-hint = Napraw małe ciemne plamy na gładkich obszarach, na przykład na niebie
develop-repair-search-find-dust = Znajdź kurz
develop-repair-search-skin = Skóra
# The previous Rust line-continuation literal is byte-identical here.
develop-repair-search-blemishes-hint = Napraw pryszcze i małe plamy na twarzach. Ciemne pieprzyki pozostają. Kliknij koło aby zmienić lub usunąć naprawę
develop-repair-search-find-blemishes = Znajdź niedoskonałości
develop-repair-search-eyes = Oczy
develop-repair-search-red-eyes-hint = Przyciemnij źrenice które są czerwone od lampy błyskowej. Aby poprawić jedno ręcznie, wybierz Czerwone oko powyżej i kliknij je
develop-repair-search-find-red-eyes = Znajdź czerwone oczy
develop-repair-search-all = Wszystkie naprawy
develop-repair-search-copy = Kopiuj
develop-repair-search-copy-hint = Dla innych zdjęć z tym samym kurzem. Aby wkleić do kilku zdjęć, wybierz je w Bibliotece i kliknij prawym jedno z nich
develop-repair-search-paste = Wklej
develop-repair-search-paste-hint = Napraw te same miejsca matrycy aparatu na tym zdjęciu
develop-status-looking-for-dust = Szukanie kurzu…
develop-status-looking-for-blemishes = Szukanie niedoskonałości…
develop-status-looking-for-red-eyes = Szukanie czerwonych oczu…
develop-status-pasting-repairs = Wklejanie napraw…
develop-status-no-repairs-to-copy = Nie ma nic do skopiowania. Czerwone oczy są w innym miejscu na innych zdjęciach
# { $count } is the raw number of copied repairs.
develop-status-repairs-copied = { $count ->
    [one] Skopiowano { $count } naprawę
    [few] Skopiowano { $count } naprawy
    [many] Skopiowano { $count } napraw
   *[other] Skopiowano { $count } naprawy
}
develop-error-repairs-find = Nie udało się znaleźć napraw: { $technical-details }
# The search results are complete messages with raw numeric arguments, so a
# cached status renders again in another catalog. { $outside } is the raw
# number of found repairs without a source; the previous English used no noun
# for it, and that stays byte-identical.
develop-status-no-red-eyes-found = Nie znaleziono czerwonych oczu
develop-status-no-red-eyes-found-with-outside = Nie znaleziono czerwonych oczu. { $outside } nie pasowało do tego zdjęcia
develop-status-nothing-new-to-repair = Nic nowego do naprawy
develop-status-nothing-new-to-repair-with-outside = Nic nowego do naprawy. { $outside } nie pasowało do tego zdjęcia
develop-status-repairs-added = { $count ->
    [one] Dodano { $count } naprawę
    [few] Dodano { $count } naprawy
    [many] Dodano { $count } napraw
   *[other] Dodano { $count } naprawy
}
develop-status-repairs-added-with-outside = { $count ->
    [one] Dodano { $count } naprawę. { $outside } nie pasowało do tego zdjęcia
    [few] Dodano { $count } naprawy. { $outside } nie pasowało do tego zdjęcia
    [many] Dodano { $count } napraw. { $outside } nie pasowało do tego zdjęcia
   *[other] Dodano { $count } naprawy. { $outside } nie pasowało do tego zdjęcia
}
# { $count } is the raw number of photos to repair.
develop-status-repairing-photos = { $count ->
    [one] Naprawianie { $count } zdjęcia…
    [few] Naprawianie { $count } zdjęć…
    [many] Naprawianie { $count } zdjęć…
   *[other] Naprawianie { $count } zdjęć…
}
# Shared by pasting into the open photo and into library photos.
develop-error-repairs-paste = Nie udało się wkleić napraw: { $technical-details }
# The copy report for library photos. { $changed } is the raw number of
# changed photos, { $outside } of repairs without a source, { $failed } of
# failed photos. Each combination is a complete message; the previous English
# assembled them from fragments.
develop-status-repairs-pasted = { $changed ->
    [one] Naprawiono { $changed } zdjęcie
    [few] Naprawiono { $changed } zdjęcia
    [many] Naprawiono { $changed } zdjęć
   *[other] Naprawiono { $changed } zdjęcia
}
develop-status-repairs-pasted-with-outside = { $changed ->
    [one] Naprawiono { $changed } zdjęcie
    [few] Naprawiono { $changed } zdjęcia
    [many] Naprawiono { $changed } zdjęć
   *[other] Naprawiono { $changed } zdjęcia
}. { $outside ->
    [one] { $outside } naprawa
    [few] { $outside } naprawy
    [many] { $outside } napraw
   *[other] { $outside } naprawy
} nie pasowało
develop-status-repairs-pasted-with-failed = { $changed ->
    [one] Naprawiono { $changed } zdjęcie
    [few] Naprawiono { $changed } zdjęcia
    [many] Naprawiono { $changed } zdjęć
   *[other] Naprawiono { $changed } zdjęcia
}. Nie powiodło się: { $failed ->
    [one] { $failed } zdjęcie
    [few] { $failed } zdjęcia
    [many] { $failed } zdjęć
   *[other] { $failed } zdjęcia
}
develop-status-repairs-pasted-with-outside-and-failed = { $changed ->
    [one] Naprawiono { $changed } zdjęcie
    [few] Naprawiono { $changed } zdjęcia
    [many] Naprawiono { $changed } zdjęć
   *[other] Naprawiono { $changed } zdjęcia
}. { $outside ->
    [one] { $outside } naprawa
    [few] { $outside } naprawy
    [many] { $outside } napraw
   *[other] { $outside } naprawy
} nie pasowało. Nie powiodło się: { $failed ->
    [one] { $failed } zdjęcie
    [few] { $failed } zdjęcia
    [many] { $failed } zdjęć
   *[other] { $failed } zdjęcia
}

# The canvas and its zoom. { $kind } is a stable select key ("fit"/"scale");
# { $percent } is the raw numeric readout, formatted in Rust ("{:.0}") so it
# stays byte-identical; the catalog supplies the wording around it.
develop-canvas-zoom = { $kind ->
    [fit] Dopasuj { $percent }%
   *[scale] { $percent }%
}
develop-canvas-zoom-in-hint = Powiększ (kółko myszy)
develop-canvas-fit-hint = Dopasuj do okna (kliknij dwukrotnie zdjęcie)
develop-canvas-zoom-out-hint = Pomniejsz (kółko myszy)
# The empty canvas reuses develop-no-photo-open for its label.
develop-canvas-choose-in-library = Wybierz jedną w bibliotece

# The focus mode. { $name } is the raw stored filename of the shown photo.
# The separator and wording come from the catalog, not from Rust fragments.
develop-focus-opening = { $name }  ·  Otwieranie…
# { $zoom } is the complete zoom message, formatted as a named argument.
develop-focus-zoom = { $name }  ·  { $zoom }
develop-focus-before = Przed
develop-focus-before-hint = Pokaż zdjęcie bez edycji
develop-focus-compare-hint = Nieedytowane po lewej, edytowane po prawej
# Combined with its shortcut by shortcut-hint, like the toolbar hints.
develop-focus-show-panels = Pokaż panele ponownie
# { $hint } is the complete shortcut hint, formatted as a named argument; the
# previous Rust concatenation appended " or Esc" to it.
develop-focus-exit = Wyjdź
develop-focus-exit-hint = { $hint } lub Esc

# The focus points.
develop-focus-points-name = Punkty ostrości
develop-focus-points-hint = Pokaż gdzie aparat ustawił ostrość
develop-focus-points-unavailable = Aparat nie zapisał punktów ostrości na tym zdjęciu

# The camera JPEG.
develop-camera-jpeg-name = JPEG z aparatu
develop-camera-jpeg-hint = Pokaż JPEG który zrobił aparat, bez Twoich edycji
develop-camera-jpeg-opening = Otwieranie JPEG…
develop-error-camera-jpeg-cannot-show = Nie można pokazać JPEG: { $technical-details }
develop-error-camera-jpeg-show = Nie udało się pokazać JPEG: { $technical-details }

# The loupe. The "100%" corner label is a pure numeric readout and stays raw.
develop-loupe-hint = Przeciągnij aby zobaczyć inną część lub kliknij zdjęcie
develop-error-loupe-update = Nie udało się zaktualizować widoku 100%: { $technical-details }

# The filmstrip. All counts and dimensions are raw numbers.
develop-filmstrip-empty = Biblioteka nie pokazuje zdjęć
# { $position } is the raw 1-based position, { $count } the raw number of photos.
develop-filmstrip-position = { $position } z { $count }
# { $name } is the raw filename, { $variant } the raw copy number.
develop-filmstrip-variant = { $name }, kopia { $variant }
# { $cropped } is a stable select key ("cropped"/"neutral"); { $width } and
# { $height } are the raw pixel dimensions.
develop-filmstrip-size = { $cropped ->
    [cropped] { $width } × { $height }, przycięte
   *[neutral] { $width } × { $height }
}

# The Develop tool bar. { $tool } is a stable select key of the button name.
# Names with their own messages reuse them: People (develop-people-name),
# Before (develop-focus-before), Compare (library-compare), Undo and Redo
# (library-undo, library-redo).
develop-tool-name = { $tool ->
    [cursor] Kursor
    [repair] Naprawa
    [gray] Szary
    [brush] Pędzel
    [linear] Liniowy
    [radial] Radialny
    [brightness] Jasność
    [color] Kolor
    [wheel] Koło
    [subject] Obiekt
    [dodge] Rozjaśnianie
    [sky] Niebo
   *[filmstrip] Pasek filmu
}
# Plain help messages, combined with their shortcut by shortcut-hint.
develop-tool-cursor-help = Wybierz warstwy i przeciągaj uchwyty maski
develop-tool-repair-help = Usuń kurz, niedoskonałości i cienkie linie
develop-tool-grey-help = Kliknij coś co powinno być neutralnie szare aby ustawić balans bieli
develop-tool-dodge-help = Rozjaśnianie i przyciemnianie: maluj części zdjęcia jaśniej lub ciemniej, stopniowo
develop-tool-compare-hint = Widok podzielony: nieedytowane po lewej, edytowane po prawej. Przeciągnij dzielnik
develop-tool-filmstrip-hint = Pokaż zdjęcia biblioteki poniżej
develop-tool-export-hint = Dodaj otwarte zdjęcie do kolejki eksportu
develop-tool-export-name = Eksport
develop-tool-mask-name = Maska
develop-tool-people-select-label = Wybierz
# Help messages with the mask suffix. { $command } is the raw formatted COMMAND
# modifier; { $shortcut } is the raw formatted key of the action. The bound and
# unbound variants are separate complete messages, so no prelocalized fragment
# is passed into another sentence. The line break after the first line is part
# of the message, byte-identical to the previous Rust "\n".
develop-tool-brush-help = Maluj obszar który zmienia warstwa ({ $shortcut }).
    Dodaje do maski wybranej warstwy. Jeśli wybrano tło, tworzy warstwę ({ $command }+Z usuwa ją).
develop-tool-brush-help-no-shortcut = Maluj obszar który zmienia warstwa.
    Dodaje do maski wybranej warstwy. Jeśli wybrano tło, tworzy warstwę ({ $command }+Z usuwa ją).
develop-tool-linear-help = Przeciągnij na zdjęciu dla gradientu z jednej strony na drugą.
    Dodaje do maski wybranej warstwy. Jeśli wybrano tło, tworzy warstwę ({ $command }+Z usuwa ją).
develop-tool-radial-help = Przeciągnij na zdjęciu dla okrągłego gradientu.
    Dodaje do maski wybranej warstwy. Jeśli wybrano tło, tworzy warstwę ({ $command }+Z usuwa ją).
develop-tool-brightness-help = Kliknij zdjęcie aby wybrać wszystko z tą jasnością.
    Dodaje do maski wybranej warstwy. Jeśli wybrano tło, tworzy warstwę ({ $command }+Z usuwa ją).
develop-tool-color-help = Kliknij zdjęcie aby wybrać wszystko z tym kolorem.
    Dodaje do maski wybranej warstwy. Jeśli wybrano tło, tworzy warstwę ({ $command }+Z usuwa ją).
develop-tool-wheel-help = Wybierz zakres kolorów w kole kolorów.
    Dodaje do maski wybranej warstwy. Jeśli wybrano tło, tworzy warstwę ({ $command }+Z usuwa ją).
develop-tool-subject-help = Narysuj ramkę wokół czegoś aby to wybrać.
    Dodaje do maski wybranej warstwy. Jeśli wybrano tło, tworzy warstwę ({ $command }+Z usuwa ją).
develop-tool-sky-help = Wybierz niebo, bez jego odbić.
    Dodaje do maski wybranej warstwy. Jeśli wybrano tło, tworzy warstwę ({ $command }+Z usuwa ją).
develop-tool-people-help = Retuszuj ludzi lub wybierz ich włosy, skórę, oczy lub inne części.
    Wybieranie dodaje do maski wybranej warstwy. Jeśli wybrano tło, tworzy warstwę ({ $command }+Z usuwa ją).
develop-tool-mask-help = Pokoloruj maskę wybranej warstwy na czerwono ({ $shortcut }).
    Warstwy bez żadnych zmian zawsze ją pokazują.
develop-tool-mask-help-no-shortcut = Pokoloruj maskę wybranej warstwy na czerwono.
    Warstwy bez żadnych zmian zawsze ją pokazują.

# Print module. Product names, printer names, paper and photo size names,
# units, and symbolic glyphs are not translated.
print-no-photos = Wybierz zdjęcia w Bibliotece lub otwórz jedno w Wywoływaniu aby drukować.
print-photos-not-loaded = Nie można wczytać wybranych zdjęć.
print-photos-to-print = Zdjęcia do druku:
print-photo-number = Zdjęcie { $number }
print-save-as-pdf = Zapisz jako PDF…
print-print = Drukuj
print-presets-title = Presety
print-my-presets = Moje presety
print-save-as-preset = Zapisz jako preset…
print-save-as-preset-hint = Zapisz bieżące ustawienia aby użyć ich ponownie
# { $name } is the raw preset name.
status-print-preset-deleted = Usunięto preset druku "{ $name }"
error-print-presets-save = Nie udało się zapisać presetów: { $technical-details }
status-print-preset-saved = Zapisano preset druku "{ $name }"
print-preset-new-name = Nowa nazwa dla "{ $name }"
print-preset-name-label = Nazwa presetu
print-preset-name-taken = Inny preset ma tę nazwę
status-print-preset-renamed = Zmieniono nazwę presetu druku na "{ $name }"
print-printer = Drukarka
print-no-printers = Nie znaleziono drukarek. Zapisz jako PDF.
print-choose-printer = Wybierz drukarkę
print-printer-default = { $name } (domyślna)
print-copies = Kopie:
print-layout = Układ
print-template = Szablon
print-layout-template = { $template ->
    [single-image] Pojedynczy obraz
    [contact-sheet] Arkusz kontaktowy
   *[picture-package] Pakiet zdjęć
}
print-rotate-to-fit = Obróć aby dopasować
print-alignment = Wyrównanie
print-alignment-value = { $alignment ->
   *[center] Środek
    [top-left] Góra lewo
}
# Widget prefixes keep their trailing space inside a string literal.
print-rows-prefix = { "Wiersze: " }
print-columns-prefix = { "Kolumny: " }
print-spacing-prefix = { "Odstępy: " }
print-cells = Komórki:
print-cell-size = { $width }×{ $height } mm
print-add-cell = + Dodaj komórkę
print-page = Strona
print-paper = Papier
print-paper-custom = Niestandardowy
print-orientation = Orientacja
print-orientation-value = { $orientation ->
   *[portrait] Pionowa
    [landscape] Pozioma
}
print-margins = Marginesy (mm):
print-margin-side = { $side ->
    [top] { "G " }
    [right] { "P " }
    [bottom] { "D " }
   *[left] { "L " }
}
print-output = Wyjście
print-dpi-prefix = { "DPI: " }
print-sharpening = Wyostrzanie
print-sharpening-value = { $preset ->
    [none] Brak
    [print-glossy] Druk błyszczący
    [print-matte] Druk matowy
   *[screen] Ekran
}
print-sharpening-amount = Ilość
print-nothing-to-preview = Nic do podglądu.
print-page-of = Strona { $current } z { $total }
print-guides = Prowadnice
print-choose-printer-first = Najpierw wybierz drukarkę.
print-printer-gone = Drukarki nie ma. Wybierz inną.
print-file-filter-pdf = PDF
print-preset-changed-label = { "* " }{ $name }
print-preset-update = Aktualizuj bieżącymi ustawieniami
print-preset-rename-menu = Zmień nazwę…
print-preset-changed-hint = Ustawienia zmieniły się od tego czasu. Kliknij aby użyć presetu ponownie.
print-preset-apply-hint = Kliknij aby zastosować ten preset

# Export module. Format and color space names, paths, and units are not translated.
export-format-dng = DNG (kopia oryginału)
export-format-unknown = Nieznany
export-overwrite-policy = { $policy ->
   *[ask] Pytaj
    [rename] Zmień nazwę
    [skip] Pomiń
    [overwrite] Nadpisz
}
export-status-wait-finished = Poczekaj aż bieżący eksport się zakończy lub go zatrzymaj
export-status-dropped = { $count ->
    [one] { $count } zdjęcie z wcześniej, bez pliku jeszcze: nie w kolejce
    [few] { $count } zdjęcia z wcześniej, bez pliku jeszcze: nie w kolejce
    [many] { $count } zdjęć z wcześniej, bez pliku jeszcze: nie w kolejce
   *[other] { $count } zdjęcia z wcześniej, bez pliku jeszcze: nie w kolejce
}
export-status-preset-missing = Preset eksportu "{ $name }" projektu już nie istnieje
# { $filename } is raw. { $copy-kind } is zero or nonzero and gates the raw
# { $copy } variant number. { $project-kind } is same or different.
export-status-queued = { $filename }{ $copy-kind ->
    [zero] { "" }
   *[nonzero] , kopia { $copy }
} dodano do kolejki eksportu: { $count ->
    [one] { $count } zdjęcie
    [few] { $count } zdjęcia
    [many] { $count } zdjęć
   *[other] { $count } zdjęcia
}{ $project-kind ->
    [same] { "" }
    [folder] . Projekt pierwszego zdjęcia decyduje o folderze i znaku wodnym
   *[different] . Projekt pierwszego zdjęcia decyduje o znaku wodnym
}
export-status-queued-already = { $filename }{ $copy-kind ->
    [zero] { "" }
   *[nonzero] , kopia { $copy }
} jest już w kolejce eksportu
export-status-left-over = { $count ->
    [one] Pozostało { $count } zdjęcie z ostatniego eksportu. Wyczyść kolejkę aby eksportować inne
    [few] Pozostały { $count } zdjęcia z ostatniego eksportu. Wyczyść kolejkę aby eksportować inne
    [many] Pozostało { $count } zdjęć z ostatniego eksportu. Wyczyść kolejkę aby eksportować inne
   *[other] Pozostały { $count } zdjęcia z ostatniego eksportu. Wyczyść kolejkę aby eksportować inne
}
export-queue-header = { $count ->
    [one] { $count } zdjęcie w kolejce
    [few] { $count } zdjęcia w kolejce
    [many] { $count } zdjęć w kolejce
   *[other] { $count } zdjęcia w kolejce
}
export-queue-clear = Wyczyść
export-queue-empty = Brak zdjęć w kolejce. Wybierz Eksport w Wywoływaniu lub Bibliotece.
export-queue-remove-hint = Usuń z kolejki. Zdjęcie pozostaje w bibliotece
export-queue-photo-label-copy = { $filename }, kopia { $number }
export-action-publish = Opublikuj…
export-action-export-and-publish = Eksportuj i opublikuj…
export-action-publish-hint = Najpierw pyta o galerię i co odwiedzający mogą robić
export-action-not-ready-hint = Najpierw ustaw zdjęcia w kolejce i wybierz gdzie je zapisać
export-action-export = Eksportuj
export-action-export-hint = Eksportuj zdjęcia z kolejki
export-camera-jpeg = JPEG z aparatu par RAW+JPEG
export-camera-jpeg-publish-hint = Publikuje JPEG który zrobił aparat, bez Twoich edycji
export-camera-jpeg-hint = Eksportuje JPEG który zrobił aparat, bez Twoich edycji, ale ze wszystkimi ustawieniami poniżej. Inne zdjęcia są eksportowane jak zwykle.
export-camera-jpeg-disabled-hint = Kopie oryginału to zawsze plik RAW
export-watermark = Znak wodny
export-file = Plik
export-format = Format
export-quality = Jakość
export-lossless = Bezstratny
export-lossless-hint = Zachowuje każdy piksel takim jakim jest. Pliki są znacznie większe
export-bit-depth = Głębia bitowa
export-bit-depth-value = { $depth ->
    [bits-8] 8 bitów
   *[bits-16] 16 bitów
}
export-hdr-color-space-hint = Przestrzeń kolorów: Rec. 2020, 10 bitów
export-hdr-jpeg-hint = Plik zawiera również zwykłe zdjęcie, więc wygląda dobrze wszędzie. Aplikacje i ekrany z HDR pokazują jaśniejsze światła (Ultra HDR, ISO 21496-1).
export-hdr-avif-hint = Plik zawiera tylko jaśniejsze zdjęcie (HDR10). Aplikacje bez HDR mogą pokazywać je za ciemno lub za jasno. Pliki JPEG wyglądają dobrze wszędzie.
export-hdr = HDR: światła jaśniejsze niż biel
export-hdr-disabled-hint = Najpierw wybierz przestrzeń kolorów zamiast własnego profilu
export-color-space = Przestrzeń kolorów
export-profile = Profil…
export-profile-hint = Użyj pliku ICC dla RGB lub CMYK, na przykład tego z Twojego laboratorium druku.
export-intent = Intencja
export-intent-hint = Co dzieje się z kolorami których nie można wydrukować. Percepcyjna kompresuje wszystkie kolory aby zrobić dla nich miejsce, a kolorymetryczna względna tylko je odcina. Profile bez tablic zawsze robią to drugie.
export-status-cmyk-profile = Ten profil jest dla CMYK. Działa z plikami JPEG i TIFF
error-export-profile = Nie można użyć profilu: { $technical-details }
export-size = Rozmiar
export-resize = Zmień rozmiar
export-enlarge-hint = Zdjęcia które są mniejsze niż wybrany rozmiar otrzymują nowe detale z sieci na tym komputerze, do czterokrotnej szerokości. Trwa sekundy dla każdego zdjęcia z kartą graficzną i minuty bez niej
export-enlarge-no-size = Wybierz rozmiar aby powiększyć zdjęcia
export-sharpen-for = Wyostrz dla
export-sharpen-preset = { $preset ->
    [off] Wył
    [screen] Ekran
    [print-glossy] Druk błyszczący
   *[print-matte] Druk matowy
}
export-amount = Ilość
export-metadata = Metadane
export-metadata-copy-hint = Kopia oryginału zachowuje wszystkie swoje metadane, w tym pola niestandardowe i lokalizację. Wybory metadanych eksportu nie są stosowane.
error-export-metadata-fields = Nie udało się wyświetlić pól metadanych niestandardowych: { $technical-details }
export-metadata-include = Uwzględnij
export-metadata-choice = { $choice ->
   *[all] Wszystkie
    [none] Brak
    [custom] Niestandardowe
}
export-metadata-camera = Aparat, ekspozycja i data
export-metadata-location = Lokalizacja (GPS)
export-metadata-description = Tytuł i podpis
export-metadata-comments = Komentarze
export-metadata-copyright = Prawa autorskie i twórca
export-metadata-keywords = Słowa kluczowe
export-metadata-rating = Ocena i etykieta koloru
export-metadata-edits = Edycje Lumenark
export-metadata-edits-hint = Inni mogą zobaczyć jak edytowałeś zdjęcie
export-metadata-custom-fields = Pola metadanych niestandardowych
export-metadata-no-custom-fields = Nie ma jeszcze pól niestandardowych. Możesz je dodać w Ustawieniach, na stronie Metadane.
export-metadata-select-all = Zaznacz wszystko
export-metadata-select-none = Nie zaznaczaj nic
export-watermark-copy-hint = Kopia oryginału nie ma znaku wodnego.
export-watermark-project-hint = Projekt tych zdjęć ma własny znak wodny, który jest używany zamiast.
export-save-to = Zapisz do
export-destination = { $destination ->
    [folder] Jeden folder
    [library-folders] Foldery jak w Bibliotece
   *[originals] Obok oryginałów
}
export-destination-library-folders-hint = Każde zdjęcie trafia do folderu jak jego wirtualny, wewnątrz wybranego folderu. Zdjęcie w kilku wirtualnych folderach jest eksportowane raz.
export-destination-originals-hint = Każde zdjęcie trafia do folderu swojego oryginału. Pliki tam nigdy nie są zastępowane.
export-if-file-exists = Jeśli plik istnieje
export-folder = Folder
export-choose-folder = Wybierz…
export-no-folder-chosen = Nie wybrano folderu
export-only-for-project = Tylko dla tych zdjęć, ponieważ ich projekt ma własny folder na dysku.
# { $kind } is full, long-edge, width, height, or percent. { $pixels } and
# { $percent } are raw numbers; the unused one is 0.
export-resize-label = { $kind ->
    [full] Pełna rozdzielczość
    [long-edge] Dłuższa krawędź { $pixels } px
    [width] Szerokość { $pixels } px
    [height] Wysokość { $pixels } px
   *[percent] { $percent }% rozmiaru
}
export-own-size-long-edge = Dłuższa krawędź…
export-own-size-width = Szerokość…
export-own-size-height = Wysokość…
export-own-size-percent = Procent…
export-resize-drag-hint-enlarged = Kliknij aby wpisać liczbę lub przeciągnij. Mniejsze zdjęcia są powiększane z AI
export-resize-drag-hint-not-enlarged = Kliknij aby wpisać liczbę lub przeciągnij. Mniejsze zdjęcia nie są powiększane

# Export run: photo states, progress, summaries, and errors. Paths and stored
# failure reasons are raw data and are not translated.
export-state-waiting = Oczekiwanie
export-state-not-exported = Nie wyeksportowano
export-state-stopped-hint = Eksport został zatrzymany
export-state-exporting = Eksportowanie…
export-state-exported = Wyeksportowano
export-state-skipped-hint = Plik istnieje: { $path }
export-state-skipped = Pominięto
export-state-failed = Nie powiodło się
export-status-exported-file = Wyeksportowano: { $path }
export-status-skipped-file = Nie wyeksportowano, plik istnieje: { $path }
# { $start } is stopped or finished. Each *-kind is zero or nonzero and gates
# its raw count argument.
export-status-summary = { $start ->
    [stopped] Eksport zatrzymany
   *[finished] Eksport zakończony
}: wyeksportowano { $written }{ $skipped-kind ->
    [zero] { "" }
   *[nonzero] , pominięto: { $skipped }
}{ $failed-kind ->
    [zero] { "" }
   *[nonzero] , nie powiodło się: { $failed }
}{ $remaining-kind ->
    [zero] { "" }
   *[nonzero] , nie wyeksportowano: { $remaining }
}
export-progress-photos = { $done } z { $total }
export-progress-enlarging = { $done } z { $total }, powiększanie { $percent }%
error-export-failed = Eksport nie powiódł się: { $technical-details }
error-export-folder-missing = Eksport nie powiódł się: nie znaleziono folderu { $path }. Podłącz jego dysk lub wybierz inny
export-status-exporting = { $count ->
    [one] Eksportowanie { $count } zdjęcia…
    [few] Eksportowanie { $count } zdjęć…
    [many] Eksportowanie { $count } zdjęć…
   *[other] Eksportowanie { $count } zdjęć…
}
export-stopping = Zatrzymywanie…
export-stop = Zatrzymaj eksport
export-show = Pokaż
export-continue = Kontynuuj eksport
export-continue-hint = Eksportuj resztę z tymi samymi ustawieniami i nazwami
export-left-to-export = { $count ->
    [one] Pozostało { $count } zdjęcie do wyeksportowania
    [few] Pozostały { $count } zdjęcia do wyeksportowania
    [many] Pozostało { $count } zdjęć do wyeksportowania
   *[other] Pozostały { $count } zdjęcia do wyeksportowania
}
error-export-queue-save = Nie udało się zachować kolejki eksportu: { $technical-details }
export-stopping-after-current = Zatrzymywanie po bieżącym zdjęciu…
export-cancel-hint = Zatrzymaj po bieżącym zdjęciu lub podczas jego powiększania. Pliki które już są wyeksportowane pozostają
export-retry-failed = Ponów { $count } nieudanych
export-retry-remaining = Eksportuj pozostałe { $count }
export-retry-hint = Pomija zdjęcia które są zakończone. Używa ustawień powyżej

# Export presets. Preset names, watermark text, and folder paths are raw data.
export-preset-summary-camera-jpeg = JPEG par RAW+JPEG
export-preset-summary-enlarges = Mniejsze zdjęcia są powiększane z AI
export-preset-summary-watermark = Znak wodny: { $text }
export-preset-summary-destination = { $destination ->
    [folder] Zapisz do: Jeden folder
    [library-folders] Zapisz do: Foldery jak w Bibliotece
   *[originals] Zapisz do: Obok oryginałów
}
export-preset-summary-folder = Folder: { $folder }
# Service-owned built-in Export presets use stable owner-side kinds. The raw
# persisted names and descriptions are not these display messages.
export-builtin-preset-name = { $preset ->
    [original] Oryginał
    [instagram] Instagram
    [web] Sieć
    [web-webp] Sieć (WebP)
    [print] Druk
    [print-jpeg] Druk (JPEG)
    [email] E-mail
   *[dng-archive] DNG (Archiwum)
}
export-builtin-preset-description = { $preset ->
    [original] Pełna rozdzielczość, minimalna kompresja
    [instagram] 1080px JPEG, zoptymalizowany dla mediów społecznościowych
    [web] 2048px JPEG dla galerii internetowych
    [web-webp] 2048px WebP dla nowoczesnych przeglądarek
    [print] Pełna rozdzielczość 16-bitowy TIFF w Adobe RGB
    [print-jpeg] Pełna rozdzielczość JPEG q95 w Adobe RGB
    [email] 1024px JPEG do udostępniania
   *[dng-archive] Kopiuj oryginalny plik RAW jako DNG
}
export-presets-title = Presety
export-my-presets = Moje presety
export-no-presets = Jeszcze brak. Wybierz ustawienia po prawej i zapisz je.
export-save-as-preset = Zapisz jako preset…
export-save-as-preset-hint = Zapisz ustawienia po prawej aby użyć ich ponownie
status-export-preset-deleted = Usunięto preset eksportu "{ $name }"
error-export-presets-save = Nie udało się zapisać presetów: { $technical-details }
status-export-preset-saved = Zapisano preset eksportu "{ $name }"
export-preset-new-name = Nowa nazwa dla "{ $name }"
export-preset-name-label = Nazwa presetu
export-preset-destination-hover = { $destination ->
    [folder] Jeden folder
    [library-folders] Foldery jak w Bibliotece
   *[originals] Obok oryginałów
}: { $folder }
export-preset-include-destination = Uwzględnij gdzie zapisać
export-preset-name-taken = Inny preset ma tę nazwę
status-export-preset-renamed = Zmieniono nazwę presetu eksportu na "{ $name }"
error-export-preset-rename = Nie udało się zmienić nazwy presetu: { $technical-details }
export-preset-update = Aktualizuj bieżącymi ustawieniami
export-preset-rename-menu = Zmień nazwę…
export-preset-changed-label = { "* " }{ $name }
export-preset-changed-hint = Ustawienia zmieniły się od tego czasu. Kliknij aby użyć presetu ponownie.

# Galleries and publishing. Gallery names, Hub addresses, links, dates, and
# watermark text are raw data and are not translated.
gallery-link-end = { $end ->
    [week] Za 7 dni
    [month] Za 30 dni
    [three-months] Za 90 dni
    [year] Za rok
   *[date] W dniu
}
gallery-visitors-may = Odwiedzający mogą
gallery-rights = { $rights ->
   *[view] Przeglądać
    [comment] Komentować
    [comment-and-rate] Komentować i oceniać
}
gallery-rights-view-hint = Zobaczyć zdjęcia. Nikt nie może ich edytować.
gallery-rights-comment-hint = Zobaczyć zdjęcia i pisać komentarze. Nikt nie może ich edytować.
gallery-rights-comment-and-rate-hint = Zobaczyć zdjęcia, pisać komentarze i dawać gwiazdki oraz znaczniki kolorów. Nikt nie może ich edytować.
gallery-bring-back = Przywróć do Lumenark
gallery-bring-back-comments = Komentarze
gallery-bring-back-comments-disabled = Odwiedzający nie mogą komentować
gallery-bring-back-ratings = Gwiazdki i kolory
gallery-bring-back-ratings-disabled = Odwiedzający nie mogą oceniać
gallery-link-ends = Link kończy się
# The order of year, month, and day must stay.
gallery-date-hint = RRRR-MM-DD
gallery-date-invalid = Wpisz dzień w przyszłości, jak 2027-01-31
gallery-publish-heading = { $count ->
    [one] Opublikuj { $count } zdjęcie
    [few] Opublikuj { $count } zdjęcia
    [many] Opublikuj { $count } zdjęć
   *[other] Opublikuj { $count } zdjęcia
}
gallery-watermark-value = „{ $text }”
gallery-watermark-none = Brak. Odwiedzający mogą pobierać obrazy bez niego
gallery-publish = Opublikuj
gallery-publish-disabled-hint = Najpierw wpisz nazwę i koniec linku
gallery-section = Galeria
gallery-new-gallery = Nowa galeria
gallery-name = Nazwa
gallery-name-hint = Odwiedzający ją widzą
gallery-send-with = Wyślij ze zdjęciami
gallery-send-with-hint = Wszystko inne pozostaje na tym komputerze. Nie można tego później zmienić.
gallery-metadata-title = Tytuł
gallery-metadata-caption = Podpis
gallery-metadata-capture-time = Czas wykonania
gallery-metadata-camera = Aparat i ekspozycja
gallery-metadata-copyright = Twórca i prawa autorskie
gallery-metadata-copyright-hint = Wewnątrz obrazów. Galeria tego nie pokazuje
gallery-metadata-location = Lokalizacja
gallery-metadata-location-hint = Odwiedzający mogą zobaczyć gdzie zdjęcia zostały zrobione
# { $rights } is a stable key: view, comment, or comment-and-rate. { $end } is
# the raw formatted end date.
gallery-existing-terms = Odwiedzający mogą: { $rights ->
    [view] Przeglądać
    [comment] Komentować
   *[comment-and-rate] Komentować i oceniać
}. Link kończy się { $end }.
gallery-existing-location-shown = Ta galeria pokazuje lokalizację swoich zdjęć.
gallery-existing-location-not-shown = Ta galeria nie pokazuje lokalizacji swoich zdjęć.
gallery-existing-photos-hint = Zdjęcia które już są w tej galerii otrzymują nowy obraz i zachowują komentarze. Tytuły i inne metadane pozostają tak jak zostały opublikowane.
gallery-estimate-now = Możesz kontynuować pracę podczas wysyłania zdjęć.
gallery-estimate-minutes = { $minutes ->
    [one] To zajmie około minuty jeśli Hub ma zwykły limit żądań. Możesz kontynuować pracę i zamknąć Lumenark. Kontynuuje przy następnym starcie.
   *[other] To zajmie około { $minutes } minut jeśli Hub ma zwykły limit żądań. Możesz kontynuować pracę i zamknąć Lumenark. Kontynuuje przy następnym starcie.
}
gallery-export-to = Eksportuj do
gallery-export-to-choice = { $choice ->
   *[files] Pliki
    [gallery] Galeria
    [both] Oba
}
gallery-show-galleries = Pokaż galerie
gallery-pictures = Obrazy galerii
gallery-colors-hint = Kolory to sRGB. Oryginały nigdy nie są wysyłane do galerii.
gallery-status-watermark-location = Znak wodny jest w module Eksport po prawej
error-gallery-edits-save = Zdjęcia nie zostały opublikowane, ponieważ nie można zapisać edycji: { $technical-details }
gallery-status-connect-hub = Najpierw połącz się z Lumenark Hub
error-gallery-publish = Zdjęcia nie zostały opublikowane: { $technical-details }
status-gallery-added = { $count ->
    [one] { $count } zdjęcie
    [few] { $count } zdjęcia
    [many] { $count } zdjęć
   *[other] { $count } zdjęcia
} dodano do galerii „{ $name }”

# Gallery window. Dates and server addresses are raw data.
gallery-state-publishing = { $count ->
    [one] Publikowanie, pozostało { $count } zdjęcie
    [few] Publikowanie, pozostały { $count } zdjęcia
    [many] Publikowanie, pozostało { $count } zdjęć
   *[other] Publikowanie, pozostały { $count } zdjęcia
}
gallery-state-not-finished = Nie zakończono
gallery-state-ended = Link został zakończony
gallery-state-link-ended-on = Link zakończył się { $end }
gallery-state-link-works-until = Link działa do { $end }
# { $photos } and { $feedback } are raw counts. { $rights } is a stable key:
# view, comment, or comment-and-rate. { $feedback-kind } is zero or nonzero.
gallery-row-summary = { $photos ->
    [one] { $photos } zdjęcie
    [few] { $photos } zdjęcia
    [many] { $photos } zdjęć
   *[other] { $photos } zdjęcia
} · Odwiedzający mogą: { $rights ->
    [view] Przeglądać
    [comment] Komentować
   *[comment-and-rate] Komentować i oceniać
}{ $feedback-kind ->
    [zero] { "" }
   *[nonzero] { " · " }{ $feedback ->
        [one] Jeden komentarz lub ocena
       *[other] { $feedback } komentarzy i ocen
    }
}
gallery-copy-link = Kopiuj link
gallery-open = Otwórz
gallery-stop-publishing = Zatrzymaj publikowanie
gallery-continue = Kontynuuj
gallery-change-terms = Zmień…
gallery-change-terms-hint = Co odwiedzający mogą robić i kiedy link się kończy
gallery-change-terms-disabled-hint = Możliwe gdy link istnieje
gallery-end-link = Zakończ link…
gallery-give-up = Zrezygnuj…
gallery-hide-photos = Ukryj zdjęcia
gallery-photos = Zdjęcia
gallery-retry-failed = Ponów { $count } nieudanych
gallery-retry-hint = Używa bieżących edycji
gallery-take-out = Wyjmij…
gallery-take-out-disabled-hint = Najpierw zatrzymaj publikowanie
gallery-status-ended = Galeria została zakończona. Odwiedzający nie mogą jej już otworzyć
error-gallery-store-change = Nie udało się zapisać zmiany galerii: { $technical-details }
gallery-window-title = Galerie
gallery-no-galleries = Jeszcze brak galerii.
gallery-no-galleries-hint = Wybierz „Galeria” w module Eksport aby opublikować zdjęcia.
gallery-on-server = Na { $server }
gallery-other-computers = Z innych komputerów
gallery-other-computers-hint = Ich nazwy, linki i zdjęcia są znane tylko tam.
gallery-share-dates = Utworzono { $created }, kończy się { $ends }
gallery-question-end-title = Zakończyć „{ $name }”?
gallery-question-end-body = Odwiedzający nie mogą już otworzyć galerii. Tej operacji nie można cofnąć, ale możesz ponownie opublikować zdjęcia z nowym linkiem.
gallery-question-end-accept = Zakończ
gallery-question-end-share-title = Zakończyć ten link?
gallery-question-end-share-body = Odwiedzający nie mogą już otworzyć galerii. Tej operacji nie można cofnąć.
gallery-question-end-share-accept = Zakończ link
gallery-question-take-out-title = Wyjąć to zdjęcie z galerii?
gallery-question-take-out-body = Odwiedzający już go nie widzą. Zdjęcie pozostaje w Twojej bibliotece.
gallery-question-take-out-accept = Wyjmij
gallery-change-title = Zmień galerię

# Publishing notices, progress, and errors. Gallery names and Hub reasons are
# raw data.
publishing-notice-published = „{ $name }” jest opublikowana
publishing-notice-not-finished = „{ $name }” nie jest zakończona
error-galleries-read = Nie udało się odczytać galerii: { $technical-details }
error-gallery-read = Nie udało się odczytać galerii: { $technical-details }
error-publishing-failed = Publikowanie nie powiodło się: { $technical-details }
error-publishing-stop = Nie udało się zatrzymać publikowania: { $technical-details }
error-publishing-pause-backup = Nie udało się wstrzymać galerii kopii zapasowej: { $technical-details }
publishing-stop-hint = Możesz kontynuować później, pod „Galeriami” w menu
publishing-progress = { $done } z { $total }
publishing-continues-in = Kontynuuje za { $seconds } s
publishing-publishing = Publikowanie
publishing-hide-message = Ukryj tę wiadomość

# Shared shell controls and Settings child pages in this increment.
action-reset = Resetuj
action-export = Eksportuj…
action-import = Importuj…
# { $name } is the freshly rendered section title, not a cached fragment.
section-reset-hint = Cofnij zmiany w { $name }
settings-name-label = Nazwa

# Appearance and theme settings. Theme names, paths, and file values are raw data.
theme-title = Motyw
theme-save-as = Zapisz jako…
theme-save-as-hint = Zapisz bieżący wygląd pod nazwą
# { $name } is the raw built-in or user theme name.
theme-reset-hint = Wróć do „{ $name }”
theme-update = Aktualizuj
# { $name } is the raw built-in or user theme name.
theme-update-hint = Zapisz bieżący wygląd w „{ $name }”
theme-rename = Zmień nazwę…
theme-delete-hint = Bieżący wygląd pozostaje
theme-export-hint = Zapisz bieżący wygląd jako plik dla innego komputera
theme-import-hint = Dodaj motyw z pliku i użyj go
theme-name-hint = Nazwa
theme-save-anyway = Zapisz mimo to
theme-name-disabled-hint = Wybierz nazwę której nie ma inny motyw
theme-faint-warning = ⚠ Niektóry tekst jest zbyt blady aby łatwo go czytać. Zobacz listę poniżej.
# { $name } is the raw built-in or user theme name.
status-theme-saved = Zapisano motyw „{ $name }”
# { $name } is the raw new theme name.
status-theme-renamed = Zmieniono nazwę motywu na „{ $name }”
# { $name } is the raw deleted theme name.
status-theme-deleted = Usunięto motyw „{ $name }”
error-themes-save = Nie udało się zapisać motywów: { $technical-details }
# { $path } is the raw export destination.
status-theme-exported = Wyeksportowano do { $path }
error-theme-export = Nie udało się wyeksportować motywu: { $technical-details }
error-theme-import = Nie udało się zaimportować motywu: { $technical-details }
# { $name } is the raw imported theme name.
status-theme-imported = Zaimportowano motyw „{ $name }”
theme-file-filter = Motywy
theme-accent-color = Kolor akcentu
theme-choose-color-hint = Wybierz dowolny kolor
theme-other-color = Inny
theme-around-photo = Wokół zdjęcia
theme-around-photo-hint = Tylko szary, ponieważ odcień zmieniłby jak widzisz kolory
theme-spacing = Odstępy
# { $density } is a stable select key, not display text.
theme-density = { $density ->
    [comfortable] Wygodny
   *[compact] Kompaktowy
}
theme-text-size = Rozmiar tekstu
# { $size } is the raw base-10 percentage, without locale-specific grouping.
theme-text-size-value = { $size } %
# { $key } is the technical platform modifier token.
theme-text-size-shortcut = Lub naciśnij { $key } z +, − lub 0
theme-legibility = Czytelność
# { $ratio } is pre-rounded by the app to preserve the legacy display exactly.
theme-contrast-ratio = { $ratio } do 1
theme-contrast-good = Dobry
theme-contrast-too-faint = ⚠ Za blady
theme-contrast-minimum = Kontrast powinien wynosić co najmniej 4.5 do 1.
# { $accent } is a stable service descriptor key, not display text.
theme-accent-name = { $accent ->
    [orange] Pomarańczowy
    [yellow] Żółty
    [green] Zielony
    [teal] Turkusowy
    [blue] Niebieski
    [violet] Fioletowy
   *[pink] Różowy
}
# { $gray } is a stable app descriptor key, not display text.
theme-gray-name = { $gray ->
    [black] Czarny
    [near-black] Prawie czarny
    [dark-gray] Ciemnoszary
    [middle-gray] Średnioszary
    [light-gray] Jasnoszary
   *[white] Biały
}
# { $contrast } is a stable service descriptor key, not display text.
theme-contrast-name = { $contrast ->
    [text-on-panels] Tekst na panelach
    [secondary-text-on-panels] Tekst drugorzędny na panelach
    [accent-on-panels] Kolor akcentu na panelach
   *[text-on-accent] Tekst na kolorze akcentu
}

# Custom metadata fields and templates. Names, namespaces, and values are raw data.
custom-fields-description = Pola na informacje które nie mają innego miejsca, takie jak klient lub numer zlecenia. Wypełnij je obok zdjęć w Bibliotece. Są również częścią sidecarów XMP i eksportów ze wszystkimi metadanymi.
custom-fields-library-unavailable = Biblioteka jest niedostępna.
custom-field-new-name-hint = Nazwa nowego pola
custom-field-delete-hint = Usuń to pole
custom-field-delete-disabled-hint = Zdjęcia lub szablony używają tego pola lub używały. Możesz je tylko zmienić nazwę.
custom-field-not-used = Nie używane
# { $source } is the raw field namespace.
custom-field-not-used-from-source = Nie używane, z { $source }
# { $count } is numeric and { $source } is the raw field namespace.
custom-field-used-from-source = { $count ->
    [one] { $count } zdjęcie
    [few] { $count } zdjęcia
    [many] { $count } zdjęć
   *[other] { $count } zdjęcia
}, z { $source }
# { $id } is the raw stable custom-field identifier in a diagnostic.
error-custom-field-not-found = Nie znaleziono pola niestandardowego w katalogu: { $id }
# { $id } is the raw stable custom-field identifier in a diagnostic.
error-custom-field-in-use = Pole niestandardowe jest nadal używane przez wartości lub szablony: { $id }
# { $id } is the raw stable custom-template identifier in a diagnostic.
error-custom-template-not-found = Nie znaleziono szablonu metadanych niestandardowych w katalogu: { $id }
# { $name } is the raw conflicting custom-metadata name.
error-custom-metadata-name-exists = Nazwa metadanych niestandardowych { $name } jest już używana tutaj
# Raw inner diagnostic from the structured invalid-metadata variant.
error-custom-metadata-invalid = Nieprawidłowe metadane niestandardowe: { $technical-details }
# Compatibility for an unstructured error; the complete value is raw details.
error-custom-metadata-raw = { $technical-details }
custom-templates-description = Teksty które często są takie same, jak te dla jednego klienta. Użyj szablonu obok zdjęć w Bibliotece lub podczas importu zdjęć. Nigdy nie zastępuje wartości.
custom-templates-add-field-first = Najpierw dodaj pole niestandardowe.
custom-template-name-hint = Klient X
custom-template-value-hint = Nie wypełniono
custom-template-save = Zapisz szablon
custom-template-save-disabled-hint = Wpisz nazwę i tekst dla co najmniej jednego pola
custom-template-edit = Edytuj…
custom-template-edit-hint = Zmień ten szablon. Zdjęcia zachowują swoje wartości
custom-template-delete-hint = Usuń ten szablon. Zdjęcia zachowują swoje wartości
custom-template-new = Nowy szablon…

# Collaboration name editing. The persisted fallback attribution stays raw.
collaboration-name-description = Nazwa wyświetlana którą podpisywane są nowe komentarze. Zmiana jej nie zmienia istniejących komentarzy. Nazwa jest lokalna dla tego użytkownika i komputera; profile ustawień i wyeksportowane pliki profili jej nie zawierają. Jeśli połączysz się z Lumenark Hub, inni widzą tę nazwę tam.
collaboration-name-title = Nazwa dla nowych komentarzy
collaboration-save-name = Zapisz nazwę
collaboration-reset-os-name = Resetuj do nazwy systemu
collaboration-reset-os-name-hint = Użyj ponownie nazwy konta użytkownika tego komputera
status-collaboration-name-os = Nazwa to ponownie nazwa konta systemu
status-collaboration-name-saved = Nazwa współpracy jest zapisana
collaboration-name-error-empty = Nieprawidłowy komentarz: autor komentarza nie może być pusty
# { $max } is the raw Unicode-scalar limit from the core validation rule.
collaboration-name-error-too-long = Nieprawidłowy komentarz: autor komentarza nie może przekraczać { $max } znaków
collaboration-name-error-control = Nieprawidłowy komentarz: autor komentarza zawiera nieobsługiwany znak kontrolny

# Shortcut settings. Action/category/context arguments are stable select keys.
# { $action } is a stable ShortcutAction key, never a translated label.
shortcut-action-name = { $action ->
    [undo] Cofnij
    [redo] Ponów
    [copy-adjustments] Kopiuj dostosowania
    [paste-adjustments] Wklej dostosowania
    [new-layer] Nowa warstwa
    [group-layers] Grupuj warstwy
    [ungroup-layers] Rozgrupuj warstwy
    [duplicate-layer] Duplikuj warstwę
    [toggle-layer] Pokaż lub ukryj warstwę
    [brush-size-down] Rozmiar pędzla w dół
    [brush-size-up] Rozmiar pędzla w górę
    [previous-photo] Poprzednie zdjęcie
    [next-photo] Następne zdjęcie
    [show-before] Pokaż przed
    [toggle-compare] Porównaj przed i po
    [toggle-filmstrip] Pasek filmu
    [toggle-mask-overlay] Nakładka maski
    [toggle-focus-points] Punkty ostrości
    [show-camera-jpeg] JPEG z aparatu
    [toggle-focus-mode] Tryb skupienia
    [toggle-second-window] Drugie okno
    [tool-cursor] Narzędzie kursora
    [tool-crop] Narzędzie kadrowania
    [tool-brush] Narzędzie pędzla
    [tool-dodge-burn] Rozjaśnianie i przyciemnianie
    [tool-repair] Narzędzie naprawy
    [tool-grey] Wybierz neutralny szary
    [show-grid] Siatka
    [show-loupe] Lupa
    [compare-photos] Porównaj dwa zdjęcia
    [select-all] Zaznacz wszystkie zdjęcia
    [open-photo] Otwórz zdjęcie
    [rating-0] Ocena: bez gwiazdek
    [rating-1] Ocena: 1 gwiazdka
    [rating-2] Ocena: 2 gwiazdki
    [rating-3] Ocena: 3 gwiazdki
    [rating-4] Ocena: 4 gwiazdki
    [rating-5] Ocena: 5 gwiazdek
    [flag-pick] Flaga: wybierz
    [flag-reject] Flaga: odrzuć
    [flag-none] Flaga: brak
    [label-red] Etykieta: czerwony
    [label-orange] Etykieta: pomarańczowy
    [label-yellow] Etykieta: żółty
    [label-green] Etykieta: zielony
    [label-blue] Etykieta: niebieski
    [label-purple] Etykieta: fioletowy
    [label-magenta] Etykieta: magenta
    [capture] Zrób zdjęcie aparatem
    [delete] Usuń (warstwę, naprawę lub zdjęcie)
    [cancel] Anuluj lub zamknij
    [import] Importuj zdjęcia
    [export] Eksportuj zdjęcia
   *[settings] Ustawienia
}
# { $category } is a stable ShortcutCategory key, never a translated label.
shortcut-category-name = { $category ->
    [general] Ogólne
    [library] Biblioteka
    [rating-flags-labels] Oceny, flagi i etykiety
    [edit] Edycja
    [tools] Narzędzia
    [layers] Warstwy
   *[view] Widok
}
# { $context } is a stable shortcut-context key.
shortcut-context = { $context ->
    [library] w Bibliotece
    [develop] w Wywoływaniu
   *[everywhere] { "" }
}
shortcut-search = Szukaj
shortcut-reset-all = Resetuj wszystko
shortcut-export-hint = Zapisz skróty jako plik dla innego komputera
shortcut-same-key-hint = Ten sam klawisz może robić różne rzeczy w Bibliotece i w Wywoływaniu.
shortcut-nothing-found = Nic nie znaleziono
shortcut-press-key = Naciśnij klawisz…
shortcut-no-key = Brak klawisza
shortcut-no-binding = Brak
shortcut-choose-key-hint = Kliknij aby wybrać inny klawisz
# { $names } is rendered on demand from neutral actions by complete list messages.
shortcut-conflict-also-used = Używane również dla { $names }
# { $binding } is a technical key token; { $names } is a freshly rendered list.
shortcut-conflict-description = { $binding } jest już używane dla { $names }.
# { $names } is rendered on demand from neutral actions by complete list messages.
shortcut-conflict-take-hint = Wtedy nie ma klawisza dla { $names }
# { $action } is the freshly rendered action label.
shortcut-conflict-take = Użyj go dla „{ $action }”
shortcut-choose-another-key = Wybierz inny klawisz
# One quoted action name; { $name } is freshly rendered, not cached.
shortcut-list-one = „{ $name }”
# Two quoted action names; both values are freshly rendered, not cached.
shortcut-list-two = „{ $first }” i „{ $second }”
# A complete recursive list message; { $rest } is rendered on demand, not cached.
shortcut-list-many = „{ $first }” i { $rest }
shortcut-file-filter = Skróty klawiaturowe
# { $path } is the raw export destination.
status-shortcuts-exported = Wyeksportowano do { $path }
error-shortcuts-export = Nie udało się wyeksportować skrótów: { $technical-details }
status-shortcuts-imported = Zaimportowano skróty
error-shortcuts-import = Nie udało się zaimportować skrótów: { $technical-details }

# Screen colors on the Settings Color page. Color-space names (sRGB, Display
# P3, Adobe RGB), ICC file names, physical screen names, and screen IDs are
# raw technical values and never translated. { $kind } is a stable app-side key.
settings-screen-colors-automatic = Automatyczne
settings-screen-colors-hint = Kolory które Twój ekran może pokazać
settings-screen-colors-profile-button = Profil…
settings-screen-colors-profile-hint = Użyj profilu skalibrowanego ekranu (plik ICC)
settings-screen-colors-each-screen = Każdy ekran ma własny wybór. Dla innego, najpierw przenieś tam okno Lumenark.
settings-screen-colors-note = { $kind ->
    [from-display-p3] macOS konwertuje kolory dla każdego z Twoich ekranów, więc nie ma nic do wyboru. Otrzymuje je w Display P3, który zawiera więcej kolorów niż sRGB.
    [from-srgb-macos] macOS konwertuje kolory dla każdego z Twoich ekranów, więc nie ma nic do wyboru.
    [from-srgb] HDR lub automatyczne zarządzanie kolorami jest włączone dla tego ekranu, więc Windows konwertuje kolory. Twój własny wybór jest używany ponownie gdy oba są wyłączone.
    [own-choice] To Twój własny wybór, niezależnie od tego co jest ustawione w systemie.
    [probably-from-srgb] Twój pulpit konwertuje kolory dla ekranu i oczekuje sRGB. Wybierz coś innego tylko jeśli wiesz że Twój tego nie robi.
    [no-profile] W systemie nie ustawiono profilu kolorów dla tego ekranu, więc używany jest sRGB.
    [unusable] Profil kolorów ustawiony w systemie nie może być użyty, więc używany jest sRGB.
   *[system-profile] Używany jest profil kolorów ustawiony dla tego ekranu w systemie.
}

# High dynamic range of a window. "HDR", "nits", "DisplayHDR 600", and version
# numbers are technical tokens. { $kind } is a stable app-side key; { $peak }
# is the raw base-10 brightness in nits; { $headroom } is pre-rounded by the
# app to preserve the legacy display exactly.
screens-hdr-button-name = HDR
screens-hdr-show-highlights = Pokaż światła jaśniejsze niż biel
screens-hdr-problem = { $kind ->
    [no-brighter] Ten ekran nie pokazuje nic jaśniejszego niż biel.
    [off-windows] Ten ekran nie ma HDR lub jest wyłączony w ustawieniach Windows, pod System > Ekran.
    [needs-wayland] W Linuksie to wymaga pulpitu z Wayland, na przykład GNOME 48 lub KDE Plasma 6.3 i nowszych.
    [desktop-unsupported] Twój pulpit tego nie obsługuje. Wymaga GNOME 48 lub KDE Plasma 6.3 i nowszych.
    [driver-too-old] HDR jest wyłączony dla tego ekranu lub sterownik karty graficznej jest za stary. Wymaga Mesa 25.1 i nowszych lub nowszego od NVIDIA.
   *[off-system] HDR jest wyłączony w ustawieniach systemu, pod Ekrany, lub ekran go nie ma.
}
screens-hdr-peak-label = Najjaśniejsze światła ekranu
screens-hdr-peak-unknown = Nieznane
screens-hdr-peak-nits = { $peak } nitów
screens-hdr-peak-hint = Twój pulpit tego nie podaje. Jest to w danych technicznych ekranu, na przykład 600 dla DisplayHDR 600.
screens-hdr-headroom-note = Światła są do { $headroom } razy jaśniejsze niż biel. Proofy ekranowe, miniatury i pliki dla zwykłych ekranów nie mają jaśniejszych świateł.

# The color profile of a screen. { $technical-details } is the raw, untranslated
# diagnostic of the image or operating-system library.
error-screen-color-profile = Nie można użyć profilu kolorów ekranu: { $technical-details }

# The screen of the second window. Screen names, connectors, and pixel sizes
# are raw values; the app owns only their presentation. { $screen } is the raw
# label of a screen, { $name } and { $connector } its raw name and connector,
# and { $width }/{ $height } raw pixel counts without locale grouping.
screens-second-screen-desktop = Gdzie pulpit je umieszcza
screens-second-screen-missing = { $screen }, niepodłączony
screens-second-screen-label = { $name } ({ $connector })
screens-second-screen-size = { $screen }, { $width } × { $height }
screens-second-screen-hint = Okno wypełnia ten ekran gdy się otwiera
status-second-screen-disconnected = Ekran drugiego okna został odłączony

# The second window. The button label reuses library-second-window and the
# empty canvas reuses develop-no-photo-open. The product name in the titles is
# not translated; { $filename } is the raw file name of the open photo, and
# { $technical-details } a raw, untranslated diagnostic. The dash in the titles
# is an en dash with a space on each side, as before.
screens-second-window-button-hint = Pokaż zdjęcie w oknie dla innego ekranu
screens-second-window-title-photo = { $filename } – Lumenark
screens-second-window-title-no-photo = Drugie okno – Lumenark
error-second-window-update = Nie udało się zaktualizować drugiego okna: { $technical-details }
screens-second-window-full-screen-hint = Bez ramki
screens-second-window-full-screen = Pełny ekran
screens-second-window-leave-full-screen = Opuść pełny ekran

# Pen pressure and the Settings Pen page. { $use } is a stable PressureUse
# key; the services crate keeps only its neutral English name, and the app
# maps the key to this message at its boundary. Device and tablet names stay
# raw.
pen-pressure-use = { $use ->
    [nothing] Nic
    [size] Rozmiar
    [strength] Siła
   *[both] Rozmiar i siła
}
pen-pressure-use-hint = Co zmienia mocniejsze naciśnięcie pióra. Zakończone pociągnięcia pozostają bez zmian.
pen-settings-brush-title = Pędzel
pen-settings-pressure-changes = Nacisk zmienia
pen-settings-feel = Odczucie
pen-settings-feel-soft = Miękkie
pen-settings-feel-firm = Twarde
pen-settings-feel-hint = Jak mocno musisz nacisnąć. Kliknij dwukrotnie dla środka.
pen-settings-smallest-size = Najmniejszy rozmiar
pen-settings-smallest-size-hint = Rozmiar pędzla przy bardzo lekkim nacisku
pen-settings-smallest-size-disabled = Nacisk nie zmienia rozmiaru
pen-settings-smallest-strength = Najmniejsza siła
pen-settings-smallest-strength-hint = Siła pędzla przy bardzo lekkim nacisku
pen-settings-smallest-strength-disabled = Nacisk nie zmienia siły
pen-settings-smooth-strokes = Wygładź pociągnięcia
pen-settings-smooth-strokes-hint = Wyrównuje drżącą rękę. Linia podąża za piórem później.
pen-settings-try-title = Wypróbuj pióro
pen-settings-second-window-title = Drugie okno
pen-settings-touch-title = Dotyk
pen-settings-fingers-move = Palce przenoszą i powiększają zdjęcie
pen-settings-fingers-move-hint = W przeciwnym razie malują. Dłoń jest ignorowana gdy używane jest pióro.
pen-settings-found-tablets-title = Znalezione tablety
pen-settings-tablet-keys-title = Klawisze i pokrętło tabletu

# The tablets and the current pen state. { $platform } is a stable key:
# windows, macos, or other. Device names are raw. { $capabilities } is a
# stable key of the reported capability set, in the fixed order pressure,
# tilt, eraser. { $button } is a stable PenButton key. The held-button
# messages are complete, so Rust never joins translated fragments; there are
# at most three buttons.
pen-no-tablets-help = { $platform ->
    [windows] Nie znaleziono tabletów. Pióra działają jak mysz w Windows; nacisk wymaga "Windows Ink" w sterowniku tabletu.
    [macos] Nie znaleziono tabletów. W macOS Lumenark nie może jeszcze czytać piór; działają jak mysz.
   *[other] Nie znaleziono tabletów. W Wayland pulpit musi obsługiwać protokół tabletu. W X11 pióra działają jak mysz. Jeśli pulpit nie pokazuje tabletu w swoich ustawieniach, sterownik może przedstawiać pióro jako mysz.
}
pen-device-capabilities = { $capabilities ->
    [none] brak zgłoszonych możliwości
    [pressure] nacisk
    [tilt] pochylenie
    [eraser] gumka
    [pressure-tilt] nacisk, pochylenie
    [pressure-eraser] nacisk, gumka
    [tilt-eraser] pochylenie, gumka
   *[pressure-tilt-eraser] nacisk, pochylenie, gumka
}
pen-now-label = Pióro teraz:
pen-now-away = z dala
pen-now-tip = końcówka
pen-now-eraser = gumka
pen-button-name = { $button ->
    [tip] Końcówka
    [lower] Dolny przycisk
   *[upper] Górny przycisk
}
pen-now-buttons-one = ({ $first })
pen-now-buttons-two = ({ $first }, { $second })
pen-now-buttons-three = ({ $first }, { $second }, { $third })

# The field to try the pen. { $percent } is pre-formatted in Rust to preserve
# the legacy display exactly, without locale grouping. { $platform } is a
# stable key: windows, macos, or other.
pen-trial-draw-here = Rysuj tutaj. Zdjęcie się nie zmienia.
pen-trial-clear = Wyczyść
pen-trial-pressure = Nacisk { $percent } %
pen-trial-no-pressure = Nie znaleziono nacisku
pen-no-pressure-help = { $platform ->
    [windows] To była mysz lub pióro bez nacisku. Dla pióra włącz "Windows Ink" w ustawieniach sterownika tabletu.
    [macos] W macOS Lumenark nie może jeszcze czytać nacisku piór.
   *[other] To była mysz lub pióro bez nacisku. Lumenark czyta nacisk w Wayland, nie jeszcze w X11. Jeśli pulpit nie pokazuje tabletu w swoich ustawieniach, sterownik może przedstawiać pióro jako mysz.
}

# The tablet toolbar of the second window. { $tools } is a stable TabletTools
# key. The repair, undo, redo, and full-screen hints reuse
# develop-tool-repair-help, library-undo, library-redo, and
# screens-second-window-full-screen (same concept and exact English).
pen-tablet-tools = { $tools ->
    [with-pen] Gdy używane jest tam pióro
    [always] Zawsze
   *[never] Nigdy
}
pen-tablet-move-photo-hint = Przenieś zdjęcie
pen-tablet-brush-hint = Maluj maskę warstwy
pen-tablet-erase-hint = Gumkuj z maski
pen-tablet-slider-size = Rozmiar
pen-tablet-slider-strength = Siła
pen-tablet-mask-hint = Pokoloruj maskę wybranej warstwy na czerwono

# The second-window settings on the Pen page. Screen names stay raw.
pen-second-window-description = Pokazuje to samo zdjęcie, dla tabletu z ekranem lub dowolnego innego. Pulpit musi rozszerzać główny ekran, nie dublować go.
pen-second-window-screen = Ekran
pen-second-window-tools = Narzędzia
pen-second-window-tools-hint = Pędzel, gumka i naprawa w drugim oknie
pen-second-window-side-label = Strona narzędzi
pen-second-window-side-left = Lewo
pen-second-window-side-right = Prawo
pen-second-window-open-with-app = Otwórz z aplikacją jeśli ekran jest podłączony
pen-second-window-open-with-app-disabled = Najpierw wybierz ekran
pen-second-window-show-pen = Pokaż pióro również w głównym oknie
pen-second-window-main-follows = Główne okno pokazuje tę samą część zdjęcia
pen-second-window-main-follows-hint = Powiększanie i przenoszenie w drugim oknie robi to samo w głównym
pen-second-window-close = Zamknij drugie okno
pen-second-window-open = Otwórz drugie okno

# The keys and dials of a tablet. Tablet names are raw and stay the
# serialization keys; only their display labels are app-owned. { $use } is a
# stable DialUse key. { $platform } is a stable key: linux or other. { $kind }
# is a stable DialKind key: dial, ring, or strip. { $number } is pre-formatted
# in Rust to preserve the legacy display exactly.
pen-dial-use = { $use ->
    [nothing] Nic
    [brush-size] Rozmiar pędzla
    [brush-strength] Siła pędzla
    [zoom] Powiększenie
    [photos] Następne i poprzednie zdjęcie
   *[history] Ponów i cofnij
}
pen-no-keys-help = { $platform ->
    [linux] Pulpit nie zgłasza klawiszy ani pokrętła. Robi tak w Wayland dla tabletów które zna, dopóki nie mają innego zastosowania w jego ustawieniach. Jeśli sterownik wysyła skróty klawiaturowe dla nich, wybierz je w sterowniku i znajdź lub zmień tutaj:
   *[other] W tym systemie sterownik tabletu wysyła skróty klawiaturowe dla jego klawiszy i pokrętła. Wybierz je w sterowniku i znajdź lub zmień tutaj:
}
pen-tablet-keys-shortcuts-button = Skróty…
pen-tablet-keys-hint = Naciśnij klawisz lub obróć pokrętło aby znaleźć je tutaj. W międzyczasie nie robią nic innego.
pen-tablet-fallback-name = Tablet
pen-dial-kind-name = { $kind ->
    [dial] Pokrętło
    [ring] Pierścień
   *[strip] Pasek
}
pen-dial-kind-name-numbered = { $kind ->
    [dial] Pokrętło { $number }
    [ring] Pierścień { $number }
   *[strip] Pasek { $number }
}
pen-key-name = Klawisz { $number }
pen-key-action-nothing = Nic

# AI capabilities and provider settings. Display keys are stable app-side
# values and are deliberately different from routing/serde keys. Product names,
# endpoints, model names, and provider origins remain raw values.
ai-capability-name = { $capability ->
    [denoise] Redukcja szumów
    [sharpen] Wyostrzanie
    [super-resolution] Superrozdzielczość
    [subject-masking] Maskowanie obiektu
    [sky-masking] Maskowanie nieba
    [background-masking] Maskowanie tła
    [auto-tagging] Automatyczne tagowanie
    [culling-assist] Asysta selekcji
    [content-aware-remove] Usuwanie świadome treści
    [natural-language-edit] Edycja językiem naturalnym
   *[other] { $capability }
}
ai-feature-suggest-keywords = Sugeruj słowa kluczowe
ai-provider-choice = { $provider ->
    [ollama-local] Z Ollama
    [mistral-cloud] Z Mistral AI ☁
    [claude-cloud] Z Anthropic Claude ☁
    [openai-compatible] Z innym serwerem (kompatybilnym z OpenAI) ☁
   *[other] { $provider }
}
ai-provider-off = Wył
ai-settings-empty-hint = Sugerowane słowa kluczowe są dodawane przez „Sugeruj słowa kluczowe” w Bibliotece.
ai-introduction-ollama = Ollama to darmowa aplikacja która uruchamia modele AI na Twoim komputerze. Zainstaluj ją z ollama.com, a następnie model który widzi zdjęcia, taki jak llava.
ai-introduction-mistral = Potrzebujesz konta w Mistral AI, firmie we Francji, i klucza API z console.mistral.ai. Mistral AI może Cię obciążyć za każde zdjęcie.
ai-introduction-anthropic = Potrzebujesz konta w Anthropic, firmie w USA, i klucza API z platform.claude.com. Anthropic obciąża Cię za każde zdjęcie. Model claude-haiku-5-5 kosztuje znacznie mniej niż domyślny.
ai-introduction-openai-compatible = OpenAI i wielu innych dostawców, a także programy dla Twojego własnego komputera jak LM Studio. Większość dostawców potrzebuje klucza API i obciąża Cię za każde zdjęcie.
ai-settings-address = Adres
ai-settings-model = Model
ai-settings-endpoint-hint = Jak https://api.openai.com/v1
ai-settings-model-hint = Model który widzi zdjęcia
ai-permission-local = Zdjęcia pozostają na tym komputerze.
ai-permission-remote = ☁ Zdjęcia są wysyłane do { $server }
ai-permission-explanation = Tylko gdy prosisz o słowa kluczowe lub asystenta którego zezwalasz poniżej. Są to zmniejszone kopie bez lokalizacji i innych metadanych. Dostawca decyduje jak długo je przechowuje.
ai-permission-allow = Zezwól na wysyłanie zdjęć tam
ai-permission-assistants = Asystenci również mogą wysyłać zdjęcia tam
ai-permission-assistants-hint = Dla asystentów których połączyłeś pod Asystentami. Wybierają zdjęcia, a dostawca może Cię obciążyć za każde
ai-api-key-label = Klucz API
ai-api-key-temporary = ✔ Zachowany do zamknięcia Lumenark
ai-api-key-keychain = ✔ W pęku kluczy tego komputera
ai-api-key-remove = Usuń klucz
ai-api-key-save = Zapisz klucz
ai-check-connection = Sprawdź połączenie
ai-check-no-photo-hint = Nie wysyła zdjęcia
# Complete health presentation. App-owned health prose is selected by stable
# keys; raw fallback diagnostics, model names, statuses, and installed-model
# lists remain named raw values. The healthy branch owns the check and space.
ai-check-health = { $works-kind ->
    [healthy] { "✔ " }
   *[unavailable] { "" }
}{ $health-kind ->
    [ready] Gotowy do użycia modelu { $model }
    [reachable-unknown] { $provider } jest osiągalny, ale nie mówi czy ma { $model }
    [model-missing] { $provider } nie ma modelu { $model }
    [model-cannot-see] Model { $model } nie widzi zdjęć
    [ollama-status] Ollama zwróciła status { $status }
    [ollama-missing] Ollama nie ma modelu { $model }. Zainstaluj go przez: ollama pull { $model }{ "\u000A" }Zainstalowane modele: { $installed-kind ->
        [none] brak
       *[present] { $installed }
    }
   *[raw] { $technical-details }
}
ai-choose-provider-first = Najpierw wybierz jak sugerować słowa kluczowe w ustawieniach
ai-allow-photos-first = Najpierw zezwól na wysyłanie zdjęć do dostawcy w ustawieniach
ai-no-catalog-open = Nie otwarto katalogu
# The problem is rendered from its own stable source on every rebuild.
ai-keywords-provider-error = Nie można sugerować słów kluczowych: { $problem-kind ->
    [none] { "" }
   *[present] { $problem }
}
ai-key-remove-failed = Nie można usunąć klucza API z pęku kluczy: { $kind ->
    [missing] Klucza API nie ma na tym komputerze. Wpisz go ponownie w ustawieniach
    [locked] Pęk kluczy tego komputera jest zablokowany lub niedostępny
    [not-working] Pęk kluczy tego komputera nie działa
   *[raw] { $technical-details }
}
# Stable app-owned configuration and keychain failures.
ai-config-enter-address = Najpierw wpisz adres
ai-config-invalid-address = To nie jest adres
ai-config-invalid-endpoint = { $endpoint } nie jest adresem
ai-config-enter-model = Wpisz nazwę modelu który widzi zdjęcia
ai-config-invalid-model = To nie jest nazwa modelu
ai-config-enter-api-key = Najpierw wpisz swój klucz API
ai-config-insecure-api-key-address = Adres musi zaczynać się od https://, ponieważ inni mogliby inaczej odczytać klucz API
ai-config-invalid-api-key-characters = Klucz API zawiera nieprawidłowe znaki
ai-config-provider-not-set-up = Dostawca { $provider } nie jest skonfigurowany
ai-keychain-missing = Klucza API nie ma na tym komputerze. Wpisz go ponownie w ustawieniach
ai-keychain-locked = Pęk kluczy tego komputera jest zablokowany lub niedostępny
ai-keychain-not-working = Pęk kluczy tego komputera nie działa
ai-keychain-raw = { $technical-details }
ai-error-no-photo = Nie ma zdjęcia
# Complete hosted/Ollama operation errors. App-owned wrappers are selected by
# stable operation keys. Provider/reqwest payloads stay raw technical details;
# optional-detail punctuation and all other wording belong to this message.
ai-operation-error = { $kind ->
    [timeout] { $server } nie odpowiedział na czas
    [unreachable] Nie można osiągnąć { $server }. Sprawdź adres i połączenie internetowe
    [too-much-data] { $server } wysłał za dużo danych
    [no-usable-answer] { $provider } nie wysłał użytecznej odpowiedzi
    [declined] { $provider } odrzucił to zdjęcie
    [key-required] { $provider } potrzebuje klucza API. Wpisz go w ustawieniach
    [key-rejected] { $provider } nie akceptuje klucza API. Sprawdź go w ustawieniach
    [no-credit] Twoje konto w { $provider } nie ma kredytu{ $detail-kind ->
        [none] { "" }
       *[present] { ": " }{ $technical-details }
    }
    [not-allowed] { $provider } nie zezwala na to z Twoim kluczem API{ $detail-kind ->
        [none] { "" }
       *[present] { ": " }{ $technical-details }
    }
    [model-or-address-wrong] { $provider } nie ma modelu { $model } lub adres jest błędny{ $detail-kind ->
        [none] { "" }
       *[present] { ": " }{ $technical-details }
    }
    [too-many-requests] { $provider } otrzymał za dużo żądań lub Twój kredyt się wyczerpał{ $detail-kind ->
        [none] { "" }
       *[present] { ": " }{ $technical-details }
    }
    [moved] { $provider } się przeniósł. Wpisz jego nowy adres w ustawieniach
    [server-problem] { $provider } ma teraz problem ({ $status }){ $detail-kind ->
        [none] { "" }
       *[present] { ": " }{ $technical-details }
    }
    [rejected-photo] { $provider } odrzucił zdjęcie ({ $status }){ $detail-kind ->
        [none] { "" }
       *[present] { ": " }{ $technical-details }
    }
    [ollama-health-unreachable] Nie można osiągnąć Ollama w { $endpoint }. Zainstaluj ją z ollama.com i uruchom
    [ollama-health-invalid-response] Nieprawidłowa odpowiedź od Ollama: { $technical-details }
    [ollama-generate-unreachable] Nie udało się osiągnąć Ollama w { $endpoint }: { $technical-details }. Czy `ollama serve` działa?
    [ollama-model-missing] Błąd Ollama { $status }: { $technical-details }
    [ollama-provider-status] Błąd Ollama { $status }: { $technical-details }
    [ollama-invalid-json] Nieprawidłowy JSON od Ollama: { $technical-details }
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
ai-error-unsupported-capability = dostawca '{ $provider }' nie obsługuje możliwości { $capability ->
    [denoise] Redukcja szumów
    [sharpen] Wyostrzanie
    [super-resolution] Superrozdzielczość
    [subject-masking] Maskowanie obiektu
    [sky-masking] Maskowanie nieba
    [background-masking] Maskowanie tła
    [auto-tagging] Automatyczne tagowanie
    [culling-assist] Asysta selekcji
    [content-aware-remove] Usuwanie świadome treści
    [natural-language-edit] Edycja językiem naturalnym
   *[other] { $capability }
}
ai-error-no-keywords = Odpowiedź nie ma słów kluczowych
ai-error-cancelled = operacja anulowana
ai-error-no-provider = brak dostawcy przypisanego do możliwości { $capability ->
    [denoise] Redukcja szumów
    [sharpen] Wyostrzanie
    [super-resolution] Superrozdzielczość
    [subject-masking] Maskowanie obiektu
    [sky-masking] Maskowanie nieba
    [background-masking] Maskowanie tła
    [auto-tagging] Automatyczne tagowanie
    [culling-assist] Asysta selekcji
    [content-aware-remove] Usuwanie świadome treści
    [natural-language-edit] Edycja językiem naturalnym
   *[other] { $capability }
}

# AI auto-tagging. The summary is one complete message: Rust supplies stable
# presence keys and numeric operands, never translated fragments or punctuation.
ai-keyword-wait = Poczekaj na pozostałe zdjęcia lub zatrzymaj szukanie słów kluczowych
ai-keyword-start = Szukanie słów kluczowych dla { $count ->
    [one] { $count } zdjęcia
    [few] { $count } zdjęć
    [many] { $count } zdjęć
   *[other] { $count } zdjęć
} z { $provider }…
ai-tag-summary = { $tagged-kind ->
    [zero] Nie dodano słów kluczowych
   *[nonzero] Dodano słowa kluczowe do { $tagged ->
        [one] { $tagged } zdjęcia
        [few] { $tagged } zdjęć
        [many] { $tagged } zdjęć
       *[other] { $tagged } zdjęć
    }
}{ $stopped-kind ->
    [stopped] , i zatrzymano przed zakończeniem wszystkich { $total }
   *[running] { "" }
}{ $problem-kind ->
    [none] { "" }
   *[present] . Nie powiodło się: { $failed ->
        [one] { $failed } zdjęcie
        [few] { $failed } zdjęcia
        [many] { $failed } zdjęć
       *[other] { $failed } zdjęcia
    }: { $problem }
}
ai-keyword-progress-hint = Szukanie słów kluczowych z { $provider }
ai-keyword-progress-count = { $done } z { $total }
ai-keyword-cloud-provider = ☁ { $provider }
ai-keyword-cloud-hint = Zdjęcia są wysyłane do { $server }

# The assistant audit-log window. Known tool and outcome keys are app-owned;
# unknown tool names and detail payloads stay raw MCP/audit contract data.
assistant-log-window-title = Zmiany przez asystentów
assistant-log-description = Co asystenci zrobili w tej bibliotece, najnowsze pierwsze. Edycje zdjęcia można cofnąć w Wywoływaniu.
assistant-log-read-error = Nie udało się odczytać zmian: { $technical-details }
assistant-log-empty = Asystenci jeszcze nic nie zmienili
assistant-log-only-last = Pokazano tylko ostatnie { $count }.
assistant-log-title = { $tool ->
    [rating] Ocena
    [color-label] Etykieta koloru
    [flag] Flaga
    [keywords] Słowa kluczowe
    [new-folder] Nowy folder
    [custom-fields] Pola niestandardowe
    [preset] Preset
    [new-layer] Nowa warstwa
    [layer] Warstwa
    [import-started] Import rozpoczęty
    [import-stopped] Import zatrzymany
    [import-ended] Import zakończony
    [asked-for-keywords] Poproszono o słowa kluczowe
    [ai-keywords] Słowa kluczowe AI
    [ai-denoise] Usuwanie szumów AI
    [server-settings] Ustawienia serwera
   *[other] { $tool }
}
assistant-log-title-value = { $tool ->
    [rating] Ocena: { $value }
    [color-label] Etykieta koloru: { $value }
    [flag] Flaga: { $value }
    [keywords] Słowa kluczowe: { $value }
    [new-folder] Nowy folder: { $value }
    [preset] Preset: { $value }
    [new-layer] Nowa warstwa: { $value }
    [layer] Warstwa: { $value }
    [import-started] Import rozpoczęty: { $value }
    [import-ended] Import zakończony: { $value }
    [asked-for-keywords] Poproszono o słowa kluczowe: { $value }
    [ai-keywords] Słowa kluczowe AI: { $value }
    [ai-denoise] Usuwanie szumów AI: { $value }
   *[other] { $tool }: { $value }
}
assistant-log-outcome = { $outcome ->
    [started] Jeszcze nie zakończono
    [partial] Działała tylko część
    [error] Nie powiodło się
    [rejected] Odmówiono, nic się nie zmieniło
    [unknown] Przerwano, mogło coś zmienić
   *[other] { $outcome }
}
assistant-log-photos-more = { $count ->
    [one] { $count } zdjęcie lub więcej
    [few] { $count } zdjęcia lub więcej
    [many] { $count } zdjęć lub więcej
   *[other] { $count } zdjęcia lub więcej
}
assistant-log-show = Pokaż
assistant-log-show-hint = Wybierz te zdjęcia w Bibliotece
assistant-log-disabled-import = Najpierw zakończ import lub porównanie
assistant-log-disabled-missing = Biblioteka nie ma już tych zdjęć
assistant-log-no-photos = Brak zdjęć
assistant-log-details = { $tool}{ "\u000A" }{ $detail }

# Lumenark Hub settings, connection, setup, and recovery. Raw server addresses,
# versions, computer names, dates, codes, and unstructured diagnostics stay raw
# named values. Stable select keys are app-side values, never English text.
hub-settings-title = Lumenark Hub
hub-settings-description = Serwer który Ty lub ktoś kogo znasz prowadzi, dla galerii i projektów udostępnionych. Lumenark działa w pełni bez niego.
hub-settings-toggle = Użyj Lumenark Hub
hub-status-waiting = Czekanie na Hub…
hub-field-server = Serwer
hub-field-port = Port
hub-address-https-hint = Lumenark łączy się przez HTTPS. Pozostaw port pusty jeśli go nie znasz.
hub-button-connect = Połącz
hub-setup-found = ✔ Znaleziono Hub { $version }. Jak chcesz połączyć ten komputer?
hub-setup-kind-first = Hub jest nowy
hub-setup-kind-add = Mam inny komputer
hub-setup-kind-join = Zostałem zaproszony
hub-setup-kind-recover = Straciłem swoje komputery
hub-setup-desc-first = To staje się pierwszym komputerem Hub. Otrzymujesz kod odzyskiwania który musisz zachować w bezpiecznym miejscu.
hub-setup-desc-add = Otwórz tę stronę na komputerze który jest już połączony, wybierz „Dodaj komputer” i wpisz kod tutaj. Ten komputer otrzymuje wtedy wszystkie Twoje uprawnienia.
hub-setup-desc-join = Wpisz kod który ktoś dał Ci dla swojego projektu. Kody działają raz i przez 15 minut.
hub-setup-desc-recover = Wpisz swój kod odzyskiwania. Wszystkie Twoje inne komputery tracą dostęp. Kod działa tylko raz i otrzymujesz nowy.
hub-field-recovery-code = Kod odzyskiwania
hub-field-code = Kod
hub-field-computer-name = Nazwa tego komputera
hub-field-your-name = Twoje imię
hub-field-your-name-hint = Inni je widzą
hub-button-set-up = Skonfiguruj Hub
hub-button-connect-computer = Połącz ten komputer
hub-button-join-project = Dołącz do projektu
hub-button-recover = Odzyskaj dostęp
hub-connected-server = Serwer: { $server }
hub-button-change-server = Zmień…
hub-status-connected = ✔ Połączono, wersja { $version }
hub-guest-description = Ten Hub należy do kogoś innego. Możesz brać udział w ich projektach, ale nie udostępniać własnych ani publikować galerii.
hub-computers-guest = Twoje komputery z dostępem:
hub-computers-owner = Komputery z dostępem:
hub-computer-since = od { $date }
hub-computer-this = Ten komputer
hub-warning-lost-code = Nie masz działającego kodu odzyskiwania, ponieważ odpowiedź Hub z nim została utracona. Utwórz nowy, aby nie stracić dostępu.
hub-button-add-computer = Dodaj komputer
hub-button-add-computer-hint = Dla innej osoby, udostępnij projekt i zaproś ją tam
hub-button-new-recovery-code = Nowy kod odzyskiwania…
hub-button-new-recovery-code-hint = Jeśli nie znajdziesz swojego lub ktoś inny go widział
hub-button-disconnect = Odłącz ten komputer
hub-button-disconnect-local = Odłącz bez informowania Hub
hub-button-disconnect-local-hint = Usuwa klucz z tego komputera. Hub nadal wymienia komputer dopóki nie usuniesz go na innym
hub-pairing-code-label = Wpisz ten kod na drugim komputerze:
hub-pairing-code-expiry = Działa raz i przez jeszcze { $minutes } minut.
hub-pairing-code-warning = Tylko dla Twoich własnych komputerów: ktokolwiek ma ten kod otrzymuje wszystkie Twoje uprawnienia.
hub-question-remove-title = Usunąć „{ $name }”?
hub-question-remove-text = Natychmiast traci dostęp do Hub. Jego zdjęcia i edycje pozostają na nim.
hub-question-disconnect-title = Odłączyć ten komputer?
# The only-kind select owns the conditional sentence and its leading space.
hub-question-disconnect-text = Ten komputer traci dostęp do Hub. Twoje zdjęcia i edycje pozostają tutaj.{ $only-kind ->
    [only] { " " }To jedyny komputer z dostępem, więc możesz wrócić tylko kodem odzyskiwania.
   *[other] { "" }
}
hub-question-change-server-title = Zmienić serwer?
hub-question-change-server-text = Inny serwer wymaga własnej konfiguracji, a projekty udostępnione przestają się synchronizować. Ten komputer zachowuje dostęp do bieżącego. Jeśli tego nie chcesz, najpierw go odłącz.
hub-question-new-recovery-code-title = Utworzyć nowy kod odzyskiwania?
hub-question-new-recovery-code-text = Ten który masz teraz natychmiast przestaje działać. Wszystkie komputery zachowują dostęp.
hub-button-disconnect-confirm = Odłącz
hub-button-create-confirm = Utwórz
hub-recovery-code-title = Zapisz swój kod odzyskiwania
hub-recovery-code-description = Jeśli kiedykolwiek stracisz wszystkie swoje komputery, ten kod to jedyna droga powrotu do Twojego Hub. Wcześniejsze już nie działają. Nie jest pokazywany ponownie i Lumenark go nie przechowuje.
hub-recovery-code-saved-toggle = Zapisałem kod w bezpiecznym miejscu
hub-button-done = Gotowe
hub-status-disconnected = Ten komputer jest odłączony od Hub
hub-status-disconnected-removal = Odłączono. Usuń ten komputer z listy również na innym
hub-status-connected-success = Ten komputer jest połączony z Hub
# Problem wrappers. The inner problem is rendered fresh from its own stable
# source on every display, never cached as a prelocalized fragment.
hub-problem-uncertain-setup = { $problem }. Mogło jednak zadziałać, więc spróbuj ponownie
hub-problem-name-not-saved = Hub nie otrzymał Twojego imienia. Zapisz je ponownie. { $problem }
hub-problem-key-refused-access-lost = Hub nie akceptuje już klucza tego komputera. Połącz go ponownie. Twoje zdjęcia i edycje nadal tu są

# Structured HubError variants mapped at the app boundary. String payloads are
# classified by their production origin, never by matching English display
# text. Raw payloads stay technical details.
# kind is a stable AddressProblem key; server and host are raw values.
hub-error-address = { $kind ->
    [empty] Wpisz adres serwera
    [invalid] „{ $server }” nie jest adresem serwera
    [has-credentials] Adres nie może zawierać nazwy użytkownika ani hasła
    [has-extra] Wpisz tylko serwer, jak { $host }, bez tego co po nim
    [needs-https] Lumenark łączy się tylko przez HTTPS, ponieważ inni w sieci mogliby inaczej odczytać klucz. Hub potrzebuje certyfikatu
    [invalid-port] Port musi być od 1 do 65535
   *[other] { $kind }
}
# kind is a stable ConnectionProblem key; server is the raw origin.
hub-error-connection = { $kind ->
    [disconnected] { $server } zakończył połączenie
    [certificate] Ten komputer nie ufa certyfikatowi { $server }. Zainstaluj certyfikat w systemie operacyjnym lub sprawdź adres
    [timeout] { $server } nie odpowiedział na czas
    [unreachable] Nie można osiągnąć { $server }. Sprawdź adres i połączenie
   *[raw] { $technical-details }
}
hub-error-not-a-hub = Nie ma Lumenark Hub w { $server }. Sprawdź adres i port
hub-error-hub-is-newer = Ten Hub jest za nowy dla tej wersji Lumenark. Zaktualizuj Lumenark (Hub { $version })
hub-error-hub-is-older = Ten Hub jest za stary dla tej wersji Lumenark. Zaktualizuj Hub (Hub { $version })
hub-error-key-refused = Hub nie akceptuje już klucza tego komputera. Połącz go ponownie
hub-error-already-set-up = Ten Hub jest już skonfigurowany. Dodaj ten komputer kodem z połączonego
hub-error-invalid-code = Kod jest błędny, został użyty lub wygasł. Poproś o nowy
hub-error-not-allowed = Nie masz uprawnienia aby to zrobić. Zapytaj właściciela Hub
hub-error-needs-https = Hub nie akceptuje połączeń bez HTTPS
hub-error-busy = Hub otrzymał za dużo żądań. Spróbuj ponownie za { $seconds } sekund
hub-error-not-found = Hub już tego nie ma
hub-error-access-ended = Nie masz już dostępu do tego projektu
hub-error-not-ready = Pliku jeszcze nie ma w Hub
hub-error-too-large = Hub nie przyjmuje plików tego rozmiaru
hub-error-refused = Hub nie mógł tego zrobić: { $technical-details }
hub-error-hub = Hub ma problem: { $technical-details }
hub-error-local = { $technical-details }

# App-owned Plugin window and effect chrome. Plugin manifest and parameter
# values are raw named arguments, never text for the catalog to translate.
plugin-settings-hint = Wtyczki dodają efekty, których używasz jako warstw. Nie mogą czytać Twoich plików ani używać sieci.
plugin-install = Zainstaluj…
plugin-install-hint = Wybierz plik .wasm
plugin-none-installed = Nie zainstalowano wtyczek.
# name is the raw file name; technical-details is the raw file diagnostic.
plugin-file-problem = { $name }: { $technical-details }
# name is the raw manifest name supplied by the plugin.
plugin-status-installed = Zainstalowano wtyczkę „{ $name }”
plugin-status-updated = Zaktualizowano wtyczkę „{ $name }”
plugin-effect-menu = Efekt
plugin-effect-menu-empty = Efekty pochodzą z wtyczek
# technical-details is the raw effect diagnostic, not a translated fragment.
plugin-effect-warning = Ten efekt nie działa: { $technical-details }. Zdjęcie jest pokazywane bez niego. Aby wyeksportować zdjęcie, ukryj tę warstwę.
# name and id are the raw saved effect name and plugin ID.
plugin-effect-missing = { $name } ({ $id })
plugin-error-change-effect = Nie udało się zmienić efektu: { $technical-details }
plugin-enabled-hint = Czy wtyczka może być używana
plugin-remove-confirmation = Zdjęcia z tym efektem są wtedy pokazywane bez niego. Można je eksportować tylko jeśli warstwa jest ukryta.
plugin-remove-confirm = Usuń wtyczkę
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
plugin-file-filter = Wtyczki
# The raw parameter name passes through unchanged; the slider owns the hint.
plugin-parameter-name = { $name }
# Unstructured app, OS, and task diagnostics remain verbatim technical details.
plugin-error-raw = { $technical-details }
# Structured PluginError kinds. The English text includes the legacy
# ServiceError::Plugin wrapper; payloads remain raw technical details.
plugin-error-not-a-plugin = Nie można użyć wtyczki: to nie jest wtyczka dla Lumenark
plugin-error-manifest = Nie można użyć wtyczki: opis wtyczki jest błędny: { $technical-details }
plugin-error-too-new = Nie można użyć wtyczki: wtyczka potrzebuje nowszej wersji Lumenark
plugin-error-access = Nie można użyć wtyczki: wtyczka chce dostępu do czegoś czego Lumenark nie zezwala: { $technical-details }
plugin-error-incomplete = Nie można użyć wtyczki: wtyczka jest niekompletna: { $technical-details }
plugin-error-damaged = Nie można użyć wtyczki: wtyczka jest uszkodzona: { $technical-details }
plugin-error-too-slow = Nie można użyć wtyczki: wtyczka trwała za długo
plugin-error-stopped = Nie można użyć wtyczki: wtyczka zatrzymała się z błędem: { $technical-details }
