# lumenark: tag = uk
# lumenark: autonym = Українська
# lumenark: script = Cyrl
# lumenark: direction = ltr
# lumenark: origin = ai-assisted
# lumenark: review = unreviewed
# lumenark: technical = validated

# The main window title. The product name is not translated.
main-window-title = Lumenark

# The main window title of a development build, which uses its own catalog and
# settings. The suffix tells development builds apart.
main-window-title-development = Lumenark (розробка)

# The title of the app-owned startup error dialog. Native buttons and window
# chrome follow the operating system, not this catalog.
startup-error-title = Lumenark

# The message wrapper of the app-owned startup error dialog.
# { $technical-details } is the raw, untranslated diagnostic of the operating
# system or a library. It is identified as technical details and is never
# claimed as translated.
startup-error-description = Lumenark довелося закрити: { $technical-details }

# Application shell and status foundation. Product names, credit names,
# license identifiers, URLs, paths, and raw diagnostics are not translated.
status-ready = Готово
# { $technical-details } is why the graphics card cannot be used.
status-uses-cpu = Використовується повільніший процесорний рендеринг ({ $technical-details })
status-without-effect = Ефект «{ $name }» не можна використати: { $technical-details }
error-folder-open = Не вдалося відкрити теку: { $technical-details }
status-with-technical-details = { $status } — { $technical-details }
app-version = Версія { $version }
settings-label = Налаштування
shortcut-hint = { $action } ({ $shortcut })
menu-settings = Налаштування…
menu-plugins = Додатки…
menu-galleries = Галереї…
menu-shared-projects = Спільні проєкти…
menu-import-history = Історія імпорту…
menu-assistant-changes = Зміни від помічників…
menu-catalog-backup = Резервна копія каталогу…
menu-about = Про програму…
menu-exit = Вийти
menu-tooltip = Меню
module-library = Бібліотека
module-develop = Обробка
module-export = Експорт
module-print = Друк
module-export-hint-library = Спочатку виберіть фотографії для експорту
module-export-hint-photo = Спочатку відкрийте фотографію
about-title = Про Lumenark
about-credits = Автори
about-license = Ліцензія:
about-home-page = Домашня сторінка
device-lost-saved = Відеокарта перестала відповідати, і Lumenark потрібно закрити. Ваші редагування збережено. Запустіть Lumenark знову.
device-lost-unsaved = Відеокарта перестала відповідати, і Lumenark потрібно закрити. Ваші останні редагування не вдалося зберегти. Запустіть Lumenark знову.
exit-save-error = Не вдалося зберегти ваші останні редагування: { $technical-details }
status-photo-count = { $count ->
    [one] { $count } фотографія
    [few] { $count } фотографії
    [many] { $count } фотографій
   *[other] { $count } фотографії
}
status-video-opened = Відео відкрито в типовому програвачі
error-video-play = Не вдалося відтворити відео: { $technical-details }
error-thumbnail-create = Не вдалося створити мініатюру: { $technical-details }
error-catalog-read = Не вдалося прочитати каталог: { $technical-details }
status-other-edits = { $author } також редагував(ла) цю фотографію. Ці редагування є в історії
status-other-edits-assistant = Помічник також редагував(ла) цю фотографію. Ці редагування є в історії
status-edits-saved-again = Редагування знову збережено
error-edits-save-retry = Не вдалося зберегти редагування, повторна спроба: { $technical-details }
status-shared-photo-read-only = Ви не можете редагувати цю фотографію зі спільного проєкту. Створіть віртуальну копію, щоб редагувати її
error-edits-read = Не вдалося прочитати редагування: { $technical-details }
error-soft-proof = Кольоропроба вимкнена: { $technical-details }

# A damaged library. Paths and raw diagnostics are values.
recovery-checking = Перевірка бібліотеки…
recovery-repairing = Відновлення бібліотеки. Це може тривати кілька хвилин…
recovery-replacing = Відкриття бібліотеки…
# { $kind } is a stable structured-kind key from BackupErrorInfo. The raw
# branch is an unstructured diagnostic and remains verbatim technical details.
# Every branch keeps the legacy "Details: " wrapper byte-identical.
recovery-reason = { $kind ->
    [restore-from-itself] Подробиці: Цей файл — сам каталог. Виберіть резервну копію
    [backup-missing] Подробиці: Резервна копія зникла: { $path }
    [damaged-copy] Подробиці: Копія відрізняється від оригінального файлу
    [catalog-unsupported-version] Подробиці: Версія схеми каталогу { $found } новіша за підтримувану версію { $supported }
    [catalog-not-found] Подробиці: Каталог не знайдено за шляхом: { $path }
    [catalog-in-use] Подробиці: Каталог використовується
    [catalog-damaged] Подробиці: Каталог пошкоджено: { $technical-details }
   *[raw] Подробиці: { $technical-details }
}
recovery-damaged-title = Вашу бібліотеку пошкоджено
recovery-damaged-text = Частину файлу з вашою бібліотекою та редагуваннями не вдається прочитати. Ваші фотографії не постраждали. Lumenark може спробувати відновити її та зберігає пошкоджений файл.
recovery-damaged-open = Ви можете продовжити без відновлення, але фотографії можуть бути відсутні, пошкодження може погіршитися, а те, що ви зміните зараз, може бути втрачено.
recovery-wait = Щоб відновити її, дочекайтеся завершення імпорту, експорту та інших завдань.
recovery-repair = Спробувати відновити
recovery-show-backups = Показати резервні копії…
recovery-not-now = Не зараз
recovery-close = Закрити Lumenark
recovery-try-again = Спробувати знову
recovery-incomplete-title = Бібліотеку можна відновити лише частково
recovery-saved-photos = { $count ->
    [one] Можна зберегти { $count } фотографію.
    [few] Можна зберегти { $count } фотографії.
    [many] Можна зберегти { $count } фотографій.
   *[other] Можна зберегти { $count } фотографію.
}
recovery-lost-photos = { $count ->
    [one] Принаймні { $count } фотографію втрачено з бібліотеки. Її файл не постраждав, і ви можете імпортувати її знову.
    [few] Принаймні { $count } фотографії втрачено з бібліотеки. Їхні файли не постраждали, і ви можете імпортувати їх знову.
    [many] Принаймні { $count } фотографій втрачено з бібліотеки. Їхні файли не постраждали, і ви можете імпортувати їх знову.
   *[other] Принаймні { $count } фотографії втрачено з бібліотеки. Їхні файли не постраждали, і ви можете імпортувати їх знову.
}
recovery-lost-edits = { $count ->
    [one] { $count } фотографія повертається до попередніх редагувань або не має їх.
    [few] { $count } фотографії повертаються до попередніх редагувань або не мають їх.
    [many] { $count } фотографій повертаються до попередніх редагувань або не мають їх.
   *[other] { $count } фотографії повертаються до попередніх редагувань або не мають їх.
}
recovery-lost-others = { $count ->
    [one] Принаймні { $count } інший запис втрачено, наприклад крок історії, теку або ключове слово.
    [few] Принаймні { $count } інші записи втрачено, наприклад кроки історії, теки або ключові слова.
    [many] Принаймні { $count } інших записів втрачено, наприклад кроки історії, теки або ключові слова.
   *[other] Принаймні { $count } інші записи втрачено, наприклад кроки історії, теки або ключові слова.
}
recovery-left-projects = Спільні проєкти від’єднано, щоб нічого не було видалено в інших. Ви можете приєднатися до них знову.
recovery-lost-files = Файли втрачених фотографій
recovery-copy-files = Копіювати список
recovery-backup = Остання добра резервна копія від { $time }, з { $count ->
    [one] { $count } фотографією.
    [few] { $count } фотографіями.
    [many] { $count } фотографіями.
   *[other] { $count } фотографією.
}
recovery-no-backup = У теці резервних копій немає доброї резервної копії.
recovery-kept = Пошкоджений файл зберігається незалежно від вашого вибору.
recovery-use-repaired = Використати відновлену бібліотеку
recovery-restore = Відновити цю резервну копію
recovery-failed-title = Бібліотеку неможливо відновити
recovery-empty = Почати з порожньої бібліотеки…
recovery-empty-title = Почати з порожньої бібліотеки?
recovery-empty-text = Фотографії залишаються на своїх місцях, і ви можете імпортувати їх знову. Нова бібліотека не матиме ваших редагувань, оцінок, тек і ключових слів. Пошкоджений файл зберігається.
recovery-empty-accept = Почати з порожньої
recovery-status-repaired = Бібліотеку відновлено, втрат не виявлено. Вона має { $count ->
    [one] { $count } фотографію.
    [few] { $count } фотографії.
    [many] { $count } фотографій.
   *[other] { $count } фотографію.
} Пошкоджений файл збережено як { $path }
recovery-status-replaced = Бібліотека готова. Пошкоджений файл збережено як { $path }

# Settings window, language selector, and literals owned by settings/window.rs.
# Text inside child settings pages is migrated with those pages.
settings-window-title = Налаштування
settings-page-general = Загальні
settings-page-appearance = Вигляд
settings-page-import = Імпорт
settings-page-metadata = Метадані
settings-page-collaboration = Співпраця
settings-page-color = Екран і друк
settings-page-pen = Перо і планшет
settings-page-export = Експорт
settings-page-codecs = Кодеки

# Codec settings. Provider/library names and versions stay raw at call sites.
# Availability and operation use stable domain keys.
codec-availability = { $status ->
    [built-in] Вбудований
    [installed] Встановлений
    [fallback] Резервний варіант сумісності
    [not-offered] Не пропонується
   *[missing] Відсутній
}
codec-operation = { $operation ->
    [opening] Відкриття
   *[exporting] Експорт
}
codec-provider-built-in = Вбудований
codec-provider-original-file-copy = Копія оригінального файлу
# { $provider } is a raw technical library name, never translated.
codec-provider-bundled = У комплекті { $provider }
# This registry hint was historically the same bytes on every OS. Do not
# substitute the Library's intentionally OS-specific HEIC guidance.
codec-missing-heic-registry = Для фотографій HEIC потрібен libheif з декодером HEVC. У Fedora встановіть libheif-freeworld з RPM Fusion; в Ubuntu і Debian — libheif1 і libheif-plugin-libde265. Потім перезапустіть програму
# Known non-missing capability details. Missing guidance reuses the shared
# LibraryMissingCodec messages and their stable MissingCodecKind mapping.
codec-detail = { $detail ->
    [always-available] Завжди доступний
    [installed] Встановлений
    [jxl-installed] Встановлений. Анімація, CMYK і spot-кольори не підтримуються
    [avif-installed] Встановлений. 10-бітний експорт HDR використовує вбудований кодувальник
    [avif-fallback] Резервний варіант сумісності: системний кодувальник AV1 не знайдено. 10-бітний експорт HDR завжди використовує вбудований кодувальник
    [dng-copy] Експорт DNG копіює оригінальний файл
    [not-offered] Ця операція не пропонується
    [jxl-export-not-offered] Експорт JPEG XL не пропонується
    [heic-export-not-offered] Експорт HEIC не пропонується
    [raw-export-not-offered] Експорт RAW не пропонується; експортуйте у JPEG, PNG, TIFF, WebP або AVIF
    [video-opening-not-offered] Відео зберігаються поруч із фотографіями; їх відтворюють інші програми
   *[video-export-not-offered] Експорт відео не пропонується
}
codec-format-video = Відео
# The legacy English description contains literal backslash-n sequences, not
# newline characters. The Fluent string literals preserve those exact bytes.
codec-settings-description = Фотографії JPEG, PNG, TIFF і RAW вбудовані. HEIC, AVIF, WebP і JPEG XL використовують бібліотеки кодеків, встановлені на цьому комп’ютері, тому те, що відкривається, залежить від того, що встановлено. Apple ProRAW має власний декодер JPEG XL всередині Lumenark і не потребує libjxl. Після встановлення кодека натисніть «Сканувати знову».
codec-settings-rescan = Сканувати знову
codec-settings-rescan-hint = Завантажити бібліотеки кодеків знову, наприклад після встановлення однієї
codec-settings-rescan-status = Бібліотеки кодеків скановано знову
codec-settings-format-header = Формат
codec-settings-operation-header = Операція
codec-settings-status-header = Стан
codec-settings-provider-header = Постачальник і вказівки
settings-page-backup = Резервне копіювання
settings-page-ai = ШІ
settings-page-plugins = Додатки
settings-page-shortcuts = Сполучення клавіш
settings-metadata-creator = Творець і авторське право
settings-metadata-custom-fields = Користувацькі поля
settings-metadata-custom-templates = Шаблони для користувацьких полів
settings-metadata-sidecars = Супутні файли XMP
settings-color-screen = Кольори екрана
settings-color-hdr = Високий динамічний діапазон
settings-color-soft-proof = Кольоропроба
settings-export-defaults-hint = Це ті самі варіанти, що й в Експорті. Вони використовуються для кожної фотографії, що експортується без пресету.
language-title = Мова
language-system-default = Як у системі
catalog-label-source = { $autonym } · Джерело
catalog-label-ai-draft = { $autonym } · Чернетка ШІ
catalog-label-ai-assisted-reviewed = { $autonym } · За допомогою ШІ · перевірено
catalog-label-unreviewed = { $autonym } · Не перевірено
catalog-label-reviewed = { $autonym } · Перевірено
language-catalog-not-loaded = Каталог «{ $requested }» не вдалося завантажити.
language-explicit-fallback = «{ $requested }» недоступний; використовується { $active-name } ({ $active-tag }).
language-explicit-matched = «{ $requested }» відповідає { $active-name } ({ $active-tag }).
language-system-fallback = Жодна системна мова не відповідає встановленому каталогу; використовується { $active-name } ({ $active-tag }).
# The button opens the folder where users put language files.
language-open-folder = Відкрити теку мов
language-open-folder-hint = Помістіть файли мов (.ftl) у цю теку, щоб додати або виправити мову, потім виберіть мову знову
language-progress = Перекладено { $translated } з { $total } текстів. Для решти використовується англійська.
# { $file } is the name of a language file, and { $technical-details } the untranslated reason.
language-file-broken = «{ $file }» не можна використати: { $technical-details }
language-file-says-english = «{ $file }» все ще вказує, що це англійська. Змініть рядки на його початку, що починаються з «# lumenark:»
language-file-right-to-left = «{ $file }» не можна використати: Lumenark поки не може показувати текст справа наліво
language-file-outdated = { $count ->
    [one] «{ $file }» має 1 текст, який не підходить до цієї версії Lumenark. Для нього використовується англійська.
    [few] «{ $file }» має { $count } тексти, які не підходять до цієї версії Lumenark. Для них використовується англійська.
    [many] «{ $file }» має { $count } текстів, які не підходять до цієї версії Lumenark. Для них використовується англійська.
   *[other] «{ $file }» має { $count } тексти, які не підходять до цієї версії Lumenark. Для них використовується англійська.
}
language-system-effective = Використовувана мова: { $active-name } ({ $active-tag }).
settings-profiles-title = Профіль налаштувань
settings-profiles-description = Різні набори налаштувань, наприклад для дому і для студії.
settings-start-with = Починати з
settings-show-filmstrip = Показувати стрічку під фотографією
settings-read-ahead = Читати наступну й попередню фотографію заздалегідь
settings-read-ahead-hint = Вони відкриваються швидше, але потребують до 1 ГБ пам’яті
settings-histogram = Гістограма
histogram-brightness = Світло
settings-show-photo-map = Показувати карту для фотографій з місцезнаходженням
settings-map-privacy = Карту надає OpenStreetMap, який може бачити, яку ділянку ви переглядаєте. Без карти Lumenark не зв’язується з ним і все одно показує координати та місце.
settings-restore-panel-layout = Відновити розташування панелей
settings-restore-panel-layout-hint = Повернути панелі біля фотографії на їхні початкові місця
status-panels-restored = Панелі повернулися на свої початкові місця
settings-interface-title = Інтерфейс
settings-reset-interface = Скинути інтерфейс…
settings-reset-interface-hint = Повернути вигляд Lumenark таким, яким він був під час першого запуску
settings-reset-confirmation = Це скидає тему, розмір тексту, панелі та їхні розміри, стрічку, гістограму, розмір мініатюр, те, з чого починається Lumenark, і мову на системну типову. Незбережені зміни теми втрачаються.
settings-reset-preserved = Фотографії, редагування, збережені теми, профілі налаштувань, сполучення клавіш і всі інші налаштування зберігаються.
settings-reset-confirm = Скинути
dialog-cancel = Скасувати
status-interface-reset = Інтерфейс виглядає так, як спочатку
settings-import-description = Що пропонується під час імпорту фотографій. Ви можете змінювати це щоразу.
settings-import-photos = Імпорт фотографій
settings-new-raw = Нові RAW-фотографії
settings-sharpen-new-raw = Починати з підвищення різкості та зниження шуму
settings-sharpen-new-raw-hint = Камери роблять те саме зі своїми JPEG-фотографіями. Зниження шуму залежить від значення ISO. Фотографії, які вже є в бібліотеці, не змінюються.
settings-correct-lens-new-raw = Починати з виправленим об’єктивом
settings-correct-lens-new-raw-hint = Використовує базу об’єктивів або те, що камера зберегла у фотографії. Фотографії, які вже є в бібліотеці, не змінюються.
settings-watched-folder = Відстежувана тека
settings-files = Файли
settings-tethered-sessions = Прив’язані сеанси

# Settings profiles. Profile names, setting names, paths, and missing-item
# diagnostics are values, not translated fragments.
profile-save-as-menu = Зберегти як профіль…
profile-none = Немає
profile-selected-changed = { $name } (змінено)
profile-no-profiles = Поки немає профілів
profile-save-as = Зберегти як…
profile-save-as-hint = Зберегти всі налаштування та розташування панелей під назвою
profile-import = Імпорт…
profile-import-hint = Додати профіль з файлу і використати його
profile-undo-switch = Скасувати перемикання
profile-undo-switch-hint = Повернути налаштування, які були раніше
profile-always-start = Завжди починати з цього профілю
profile-always-start-hint = Зміни налаштувань тоді зберігаються, лише якщо ви оновите профіль
profile-name-hint = Назва
profile-rename = Перейменувати
profile-rename-menu = Перейменувати…
profile-replace = Замінити
profile-save = Зберегти
status-profile-previous-restored = Попередні налаштування повернуто
status-profile-renamed = Профіль перейменовано на «{ $name }»
status-profile-deleted = Профіль «{ $name }» видалено
status-profile-start-with = Lumenark починає з профілю «{ $name }»
status-profile-start-last = Lumenark починає з останніх налаштувань
error-profile-use = Не вдалося використати профіль: { $technical-details }
profile-rejected-settings = Ця версія Lumenark не може використати: { $names }
error-profile-save = Не вдалося зберегти профіль: { $technical-details }
status-profile-applied = Використовуються налаштування «{ $name }»
status-profile-saved = Профіль «{ $name }» збережено
error-profiles-save = Не вдалося зберегти профілі: { $technical-details }
status-profile-exported = Експортовано до { $path }
error-profile-export = Не вдалося експортувати профіль: { $technical-details }
error-profile-import = Не вдалося імпортувати профіль: { $technical-details }
status-profile-imported = Профіль «{ $name }» імпортовано
profile-import-missing-header = Немає на цьому комп’ютері, тому ваше налаштування зберігається:
# Settings-profile import missing-path problems. { $kind } is the stable
# MissingPathKind key selecting the branch; { $path } is the raw user path,
# never translated. Each branch renders "{label}: { $path }" byte-identical
# to the previous services Display format.
profile-import-missing-path = { $kind ->
    [screen-profile] Колірний профіль екрана: { $path }
    [soft-proof-profile] Профіль для кольоропроби: { $path }
    [export-color-profile] Колірний профіль для експорту: { $path }
    [export-folder] Тека для експорту: { $path }
    [import-folder] Тека для імпорту: { $path }
    [watched-folder] Відстежувана тека: { $path }
    [watched-destination] Тека для фотографій з відстежуваної теки: { $path }
    [tether-folder] Тека для прив’язки: { $path }
   *[profile-import-missing-path-raw] { $path }
}
profile-update = Оновити
profile-update-hint = Зберегти поточні налаштування в «{ $name }»
profile-update-disabled-hint = Налаштування такі самі, як у профілі
profile-more = Більше
profile-export-menu = Експорт…
profile-export-hint = Зберегти його як файл для іншого комп’ютера. Він містить ваші тексти творця та авторського права, а також назви тек, але не налаштування резервного копіювання
profile-delete = Видалити
profile-delete-hint = Поточні налаштування залишаються як є
profile-file-filter = Профілі налаштувань

# Common black-point, soft-proof, and watermark controls. ICC/RGB/CMYK and
# "version 4" are technical tokens. Enum keys are stable app-side values.
settings-black-point-compensation = Компенсація чорної точки
settings-black-point-compensation-hint = Робить тіні трохи світлішими, бо жоден друк не такий темний, як екран. Без цього деталі в дуже темних тінях втрачаються. Перцептивні таблиці новіших профілів (версія 4) завжди це роблять.
settings-soft-proof-enabled = Показувати фотографію такою, якою вона буде надрукованою
settings-soft-proof-no-profile = Профіль: Немає профілю
settings-soft-proof-profile = Профіль: { $file-name }
settings-soft-proof-profile-hint = ICC-профіль принтера і паперу, для RGB або CMYK
file-filter-color-profiles = Колірні профілі
settings-soft-proof-intent = Призначення
rendering-intent = { $intent ->
   *[perceptual] Перцептивне
    [relative-colorimetric] Відносне колориметричне
}
settings-gamut-warning = Попередження про колірне охоплення
settings-gamut-warning-hint = Виділяти кольори, які принтер не може відтворити.
settings-watermark-enabled = Водяний знак при експорті
settings-watermark-enabled-hint = Застосовується до кожного експорту. Водяний знак проєкту перевизначає це.
settings-watermark-text = Текст
settings-watermark-position = Позиція
settings-watermark-size = Розмір
settings-watermark-size-value = { $scale } від ширини
settings-watermark-opacity = Непрозорість
settings-watermark-color = Колір
watermark-position = { $position ->
   *[top-center] Зверху по центру
    [top-left] Зверху ліворуч
    [top-right] Зверху праворуч
    [center-left] По центру ліворуч
    [center] По центру
    [center-right] По центру праворуч
    [bottom-left] Знизу ліворуч
    [bottom-center] Знизу по центру
    [bottom-right] Знизу праворуч
}
watermark-color = { $color ->
   *[white] Білий
    [black] Чорний
}

# Assistant and before/after compare feedback. Zero uses a separate complete
# message because English plural rules have no numeric zero category.
status-assistant-changed-library = Помічник змінив бібліотеку
status-assistant-changed = { $count ->
    [one] Помічник змінив фотографію
    [few] Помічник змінив { $count } фотографії
    [many] Помічник змінив { $count } фотографій
   *[other] Помічник змінив { $count } фотографії
}
status-assistant-edited-photo = { $author } редагував(ла) цю фотографію. Ви можете це скасувати
status-assistant-edited-photo-default = Помічник редагував(ла) цю фотографію. Ви можете це скасувати
error-assistant-read-edits = Не вдалося прочитати редагування, зроблені в іншому місці: { $technical-details }
error-edited-elsewhere = Фотографію одночасно редагували в іншому місці
settings-assistants-title = Помічники
settings-assistants-description = Помічники з MCP, такі як Claude, можуть імпортувати фотографії, шукати у вашій бібліотеці, оцінювати та редагувати фотографії. Це також працює, поки Lumenark відкрито.
settings-assistants-allow-changes = Дозволити зміни
settings-assistants-allow-changes-hint = Помічники ніколи не можуть видаляти фотографії або змінювати оригінальні файли
settings-assistants-install-instructions = Додайте це до налаштувань MCP вашого помічника і запустіть його знову:
action-copy = Копіювати
status-assistant-settings-copied = Налаштування для вашого помічника скопійовано
settings-assistants-privacy = Помічники можуть надсилати те, що бачать, своєму постачальнику, включно з попередніми переглядами фотографій.
settings-assistants-show-changes-hint = Що помічники зробили в цій бібліотеці
settings-assistants-show-changes = Показати зміни…
status-compare-on = Порівняння до/після увімкнено — перетягніть розділювач
status-compare-off = Порівняння до/після вимкнено

# Opening photos and reports. Paths, filenames, preset names, author/field
# names, and raw diagnostics are values. Report keys are stable app values.
file-filter-photos = Фотографії
error-open-photo = Не вдалося відкрити фотографію: { $technical-details }
status-opening-photo = Відкриття { $path }…
status-needs-original = Для цього потрібен оригінал, який є на іншому комп’ютері й ще не тут
error-open-image = Не вдалося відкрити зображення: { $technical-details }
status-photo-loaded = Завантажено: { $filename } ({ $width }x{ $height })
status-photo-loaded-foreign-edits = Завантажено: { $filename } ({ $width }x{ $height }). Знайдено сторонні редагування: { $fields }. Підтримувані глобальні поля імпортуються за сумісності
opening-report-title = { $report-kind ->
   *[develop] Сумісність обробки для { $filename }
    [combined] Звіти імпорту для { $filename }
    [comments] Проблеми імпорту коментарів для { $filename }
}
status-project-preset-applied = Застосовано пресет проєкту «{ $preset-name }»
error-open-compare-photo = Не вдалося відкрити фотографію для порівняння: { $technical-details }
dialog-edits-save-confirm = Не вдалося зберегти ваші останні редагування: { $technical-details }{ "\u000A\u000A" }Продовжити й втратити їх?
error-file-missing = Файл відсутній або його диск не підключено: { $path }
error-photo-missing = Фотографія відсутня або її диск не підключено
error-file-changed = Файл було змінено іншою програмою після імпорту: { $path }
error-project-folder-not-found = Теку проєкту «{ $project }» на диску не знайдено: { $path }. Підключіть її диск або виберіть іншу теку в налаштуваннях проєкту
error-image-not-in-catalog = Фотографії немає в каталозі: { $image }

# Structured service errors: file operations, backup, destination, camera, and
# import/job state. Paths, camera names, and version numbers are values.
error-backup-missing = Резервна копія зникла: { $path }
error-restore-from-itself = Цей файл — сам каталог. Виберіть резервну копію
error-damaged-copy = Копія відрізняється від оригінального файлу
error-would-overwrite-original = Відмова перезаписати оригінальне зображення: { $path }
error-destination-exists = Цільовий файл уже існує: { $path }
error-destination-required = Фотографії на камері або карті пам’яті потрібно скопіювати до теки
error-folder-missing = Ця тека не існує: { $path }
error-source-missing = Вихідна тека відсутня або її диск не підключено: { $path }
error-destination-missing = Цільова тека відсутня або її диск не підключено: { $path }
error-copy-changed = У бібліотеці є ця фотографія, але її файл відсутній або його було змінено: { $path }
error-camera-locked = Камера не показує фотографій. Розблокуйте її та дозвольте доступ до файлів, якщо вона запитає
error-camera-in-use = Камеру використовує інша програма. Закрийте програми, що показують її фотографії, потім підключіть її знову
error-camera-not-allowed = Система не дозволяє доступ до камери
error-camera-disconnected = З’єднання з камерою втрачено
error-camera-missing = Цю камеру не підключено: { $camera }. Підключіть її й увімкніть, потім продовжте
error-photo-not-on-camera = Фотографії більше немає на камері
error-job-missing = Цей імпорт більше не існує
error-job-running = Цей імпорт уже виконується
error-job-not-startable = Цей імпорт завершено
error-job-version = Цей імпорт збережено іншою версією програми (формат { $version })

# Remaining structured service errors. Paths, preset/camera names, and
# pre-formatted numbers are values. { $technical-details } is the raw,
# untranslated diagnostic payload of a mixed variant; it is identified as
# technical details and is never claimed as translated.
error-still-shared = Проєкт все ще є спільним
error-no-camera-jpeg = Ця фотографія не має JPEG від камери
error-destination-on-camera = Цільова тека є на камері або карті пам’яті
error-camera-not-watchable = Відстежувати можна лише теки, а не камери
error-relative-destination = Цільовій теці потрібен повний шлях
error-nested-rule = Розумна тека не може базуватися на іншій розумній теці
error-no-repair-source = Немає іншої частини фотографії, яка достатньо велика. Використайте менший розмір
error-repair-not-found = Ретуш більше не існує
error-unknown-denoise-network = Шум цієї фотографії було видалено новішою версією програми
error-cancelled = Скасовано
error-no-subject = Там не виділяється об’єкт. Обведіть його рамкою ближче або використайте пензель
error-no-people = Цього не знайдено на фотографії. Люди мають бути достатньо великими та видимими
error-no-faces = Облич на фотографії не знайдено. Вони мають бути достатньо великими та видимими
error-no-sky = Неба на цій фотографії не знайдено. Використайте пензель або градієнт
error-lens-profile-library-full = Бібліотека профілів об’єктивів досягла ліміту розміру файлу або декодованого розміру
error-no-lines = Недостатньо чітких ліній. Намалюйте деякі вздовж стін або країв
error-nothing-to-group = Немає шарів для групування
error-reimport-changed = Стан супутнього файлу або каталогу змінився після попереднього перегляду повторного імпорту: { $path }. Перегляньте знову
error-file-of-other-photo = Цей файл належить іншій фотографії бібліотеки: { $path }
error-different-file = Це не та сама фотографія, бо її вміст відрізняється: { $path }
error-different-kind = RAW-файл і інший формат не можуть замінювати один одного: { $path }
error-preset-missing = Пресет обробки «{ $preset }» більше не існує
error-camera-ambiguous = Підключено кілька камер цієї моделі: { $camera }. Підключіть лише потрібну
error-not-a-brush = Компонент маски { $index } не є пензлем
error-mask-index-out-of-bounds = Індекс компонента маски { $index } поза межами
error-layer-not-found = Шар не знайдено: { $layer }
error-not-a-group = Шар { $layer } не є групою
error-merged-not-added = Об’єднану фотографію збережено, але не вдалося додати її до бібліотеки: { $technical-details } ({ $path })
error-camera-reported = Камера повідомила про помилку: { $technical-details }
error-job-store = Не вдалося зберегти хід імпорту: { $technical-details }
error-job-damaged = Файл цього імпорту пошкоджено: { $technical-details }
error-network = Мережа ШІ не спрацювала: { $technical-details }
# Layer-template file problems. problem-kind selects the branch; problem-index,
# problem-name-debug (Rust {:?} format), problem-version, problem-expected,
# mask-kind, mask-width, and mask-height are raw payloads; technical-details is
# the raw wrapped diagnostic. The wrapper prefix "The template file cannot be
# used: " matches the previous ServiceError Display. The problem() prefix
# "template {index} {name:?}: " is baked into each applicable branch,
# byte-identical to the previous flattened strings.
error-template-file = Файл шаблону не можна використати: { $problem-kind ->
    [no-templates-to-export] немає шаблонів для експорту
    [export-serialization] { $technical-details }
    [import-json-parse] { $technical-details }
    [import-deserialization] { $technical-details }
    [not-json-object] файл не є об’єктом JSON
    [no-valid-format] файл не має дійсного формату
    [wrong-file-kind] це інший вид файлу
    [no-valid-version] файл не має дійсної версії
    [unsupported-version] непідтримувана версія файлу шаблону шарів { $problem-version }; очікувалося { $problem-expected }
    [no-template-array] файл не має масиву шаблонів
    [no-templates] файл не містить шаблонів
    [template-not-object] шаблон { $problem-index } не є об’єктом JSON
    [template-unknown-fields] шаблон { $problem-index } має невідомі або відсутні поля
    [name-empty-or-whitespace] шаблон { $problem-index } { $problem-name-debug }: назва порожня або має пробіли по краях
    [source-size-invalid] шаблон { $problem-index } { $problem-name-debug }: вихідний розмір має бути скінченним і додатним
    [mask-image] шаблон { $problem-index } { $problem-name-debug }: { $mask-kind ->
        [no-image] маска об’єкта не має зображення
        [not-an-object] зображення маски об’єкта не є об’єктом
        [no-valid-width] маска об’єкта не має дійсної ширини
        [no-valid-height] маска об’єкта не має дійсної висоти
        [invalid-dimensions] недійсні розміри маски об’єкта { $mask-width }×{ $mask-height }
        [no-valid-runs] маска об’єкта не має дійсних послідовностей
        [incomplete-run] маска об’єкта має неповну послідовність
        [invalid-value] маска об’єкта має недійсне значення
        [invalid-run-length] маска об’єкта має недійсну довжину послідовності
        [too-large] маска об’єкта занадто велика
        [runs-dont-match-dimensions] послідовності маски об’єкта не відповідають її розмірам
        [expanded-masks-too-large] розгорнуті маски занадто великі
        [expanded-masks-exceed-limit] розгорнуті маски об’єктів перевищують 64 МіБ
       *[mask-image-raw] { $technical-details }
    }
    [edit-graph-parse] шаблон { $problem-index } { $problem-name-debug }: { $technical-details }
    [settings-outside-layers] шаблон { $problem-index } { $problem-name-debug }: граф редагування містить налаштування поза стеком шарів
    [no-layers] шаблон { $problem-index } { $problem-name-debug }: шаблон не містить шарів
    [layer-count-mismatch] шаблон { $problem-index } { $problem-name-debug }: кількість шарів не відповідає його графу редагування
    [edit-graph-validation] шаблон { $problem-index } { $problem-name-debug }: { $technical-details }
   *[template-file-raw] { $technical-details }
}
error-look-file = «{ $name }» не можна використати: { $technical-details }
error-lens-profile-file = «{ $name }» не можна використати як профіль об’єктива: { $technical-details }
error-invalid-parameter = Недійсний параметр: { $technical-details }

# UI-displayed ImageError variants. Paths, format/operation names, and
# pre-formatted numbers are values. { $technical-details } is the raw,
# untranslated diagnostic payload of a mixed variant; it is identified as
# technical details and is never claimed as translated. Only variants with a
# verified mapper-routed UI display path are mapped; internal/log-only/MCP-only
# diagnostics keep the raw fallback. error-image-raw is displayed through the
# ServiceError::Merge delegation (MergeError::Image first-phase);
# ServiceError::Image does not display Raw directly today.
error-image-decode = Не вдалося декодувати зображення за { $path }: { $technical-details }
error-image-heif = Не вдалося відкрити { $path }: { $technical-details }
error-image-codec = Не вдалося { $operation } { $format } за { $path }: { $technical-details }
error-image-unsupported-format = Непідтримуваний формат зображення: { $format }
error-image-lens-correction = Корекція об’єктива поза підтримуваним числовим діапазоном
error-image-io = Помилка вводу-виводу: { $technical-details }
error-image-invalid-dimensions = Недійсні розміри зображення: { $width }x{ $height }
error-image-raw = Не вдалося прочитати RAW-файл { $path }: { $technical-details }

# UI-displayed MergeError variants. { $name } is the file name only, with the
# same file_name fallback as the previous Display (merge.rs:101-103), so the
# output stays byte-identical. { $technical-details } is the raw, untranslated
# diagnostic payload of a mixed variant. Only variants with a verified
# mapper-routed UI display path are mapped; Cancelled keeps the raw fallback
# because the app guard at merge_window.rs:210-212 discards the error when the
# same progress object is cancelled and shows library-status-merging-stopped
# instead. MergeError::Image delegates to the ImageError messages above.
error-merge-count = Виберіть від 2 до { $count } фотографій
error-merge-not-raw = Об’єднувати можна лише RAW-фотографії. { $name } — не RAW
error-merge-other-camera = { $name } з іншої камери
error-merge-other-size = { $name } має інший розмір
error-merge-unknown-exposure = { $name } не вказує, як його експоновано
error-merge-other-scene = { $name } показує щось інше, ніж інші фотографії
error-merge-same-exposure = Фотографії мають однакову експозицію
error-merge-other-focal-length = { $name } знято з іншою фокусною відстанню
error-merge-no-overlap = { $name } недостатньо перекривається з іншими фотографіями
error-merge-moved = Фотографії не поєднуються. Камера могла переміститися в інше місце між ними
error-merge-write = Не вдалося зберегти об’єднану фотографію: { $technical-details }

# UI-displayed CatalogError variants. { $path } and { $name } are raw values;
# { $found } and { $supported } are pre-formatted numbers; { $technical-details }
# is the raw, untranslated diagnostic payload of a mixed variant. Only variants
# with a verified mapper-routed UI display path are mapped; AlreadyExists,
# InUse, Io, and Audit keep the raw fallback. The five custom-metadata variants
# stay owned by the custom-metadata messages. CatalogError::Edits(CoreError)
# messages bake in the "Cannot read or write edits: " wrapper prefix.
error-catalog-database = Помилка бази даних: { $technical-details }
error-catalog-not-found = Каталог не знайдено за шляхом: { $path }
error-catalog-unsupported-version = Версія схеми каталогу { $found } новіша за підтримувану версію { $supported }
error-catalog-name-exists = Назва { $name } уже використовується тут
error-catalog-entry-not-found = Теку або ключове слово не знайдено в каталозі
error-catalog-inside-itself = Нічого не можна перемістити в себе самого
error-catalog-smart-folder = Розумна тека містить фотографії, що відповідають її правилу, і нічого більше
error-catalog-project-nesting = Проєкт має залишатися на верхньому рівні, його не можна перемістити до теки
error-catalog-rule = Не вдалося прочитати або записати правило розумної теки: { $technical-details }
error-catalog-invalid-keyword = Ключове слово потребує назви без /
error-catalog-damaged = Каталог пошкоджено: { $technical-details }
error-catalog-invalid-comment = Недійсний коментар: { $technical-details }
error-catalog-edits-serialization = Не вдалося прочитати або записати редагування: Помилка серіалізації: { $technical-details }
error-catalog-edits-unsupported-edit-version = Не вдалося прочитати або записати редагування: Редагування використовують формат версії { $found }, але ця програма підтримує до { $supported }
error-catalog-edits-unsupported-capture-time-version = Не вдалося прочитати або записати редагування: Деталі часу зйомки використовують версію { $found }, але ця програма підтримує { $supported }
error-catalog-edits-invalid-capture-time-details = Не вдалося прочитати або записати редагування: Недійсні деталі часу зйомки: { $technical-details }

# UI-displayed CoreError variants arriving through ServiceError::Template(CoreError).
# These messages bake in the "The template cannot be used: " wrapper prefix.
# Only Serialization and UnsupportedEditVersion have verified mapper-routed UI
# paths (layer_templates.rs:339, :429, :492); all other inner variants keep the
# raw fallback.
error-template-serialization = Шаблон не можна використати: Помилка серіалізації: { $technical-details }
error-template-unsupported-edit-version = Шаблон не можна використати: Редагування використовують формат версії { $found }, але ця програма підтримує до { $supported }

# UI-displayed PeopleError variants. PeopleError has a single variant,
# Model(String): the outer structure maps here and { $technical-details } is
# the raw, untranslated payload string, identified as technical details and
# never claimed as translated. Only variants with a verified mapper-routed UI
# display path are mapped (develop/people_tool.rs:261,
# develop/repair_search.rs:332, develop/area_tools.rs:428,
# develop/layer_templates.rs:460, all via show_task_error); the services-side
# batch template path (develop/layer_template.rs:832-834) is log-only and
# stays raw.
error-people-model = Не вдалося виконати пошук на фотографії: { $technical-details }

# Enlargement and progress of prints. "Print" is the module that puts photos on
# pages, for a printer or a PDF file. Paths and printer names are values.
print-enlarge = Збільшити за допомогою ШІ
print-enlarge-hint = Фотографії з меншою кількістю пікселів, ніж їхній друк, отримують нові деталі від мережі на цьому комп’ютері, до чотирьох разів ширини. Триває секунди для кожної фотографії з відеокартою і хвилини без неї. Попередній перегляд цього не показує
print-enlarge-count = { $count ->
    [one] Збільшує { $count } фотографію
    [few] Збільшує { $count } фотографії
    [many] Збільшує { $count } фотографій
   *[other] Збільшує { $count } фотографію
}
print-enlarge-none = Усі фотографії мають достатньо пікселів для цього друку
print-progress-photo = Фотографія { $current } з { $total }
print-progress-photo-part = Фотографія { $current } з { $total }, { $percent }%
print-progress-pages = Підготовка сторінок
print-cancel = Скасувати
print-cancel-hint = Зупинити без друку або запису файлу
# A button in the status bar. It stops preparing the current print.
print-stop = Зупинити друк
print-stopping = Зупинення…
status-print-saved = Збережено до { $path }
status-print-sent = Надіслано до { $printer }
status-print-stopped = Друк зупинено
error-print = Не вдалося надрукувати: { $technical-details }
error-printer-list = Не вдалося отримати список принтерів: { $technical-details }
# The question when the app is closed while a print is prepared.
closing-print-title = Друк все ще готується
closing-print-waiting = Lumenark закриється після друку
closing-print-hint = Якщо ви зупините зараз, нічого не буде надруковано або збережено.

# Backup, restore, add-on reports, and Backup-owned closing dialogs. Paths,
# filenames, backup/add-on names, timestamps, and diagnostics are raw values.
backup-window-title = Резервні копії каталогу
backup-content = Резервна копія містить вашу бібліотеку, усі редагування, пресети та налаштування. Також імпортовані вигляди, профілі камери й об’єктива, додатки та вибрані вами колірні профілі, але не самі фотографії.
backup-file-filter-catalogs = Каталоги
# { $interval } is a stable BackupInterval key.
backup-interval-name = { $interval ->
    [always] Щоразу
    [daily] Раз на день
    [weekly] Раз на тиждень
   *[never] Ніколи
}
backup-interval-hint = Лише якщо щось змінилося з останньої резервної копії
# { $kind } is a stable BackupKind key.
backup-kind-name = { $kind ->
    [on-exit] Під час закриття
    [manual] Вручну
    [before-restore] Перед відновленням
   *[before-update] Перед оновленням
}
# { $kind } is a stable AddOnKind key.
backup-add-on-kind-name = { $kind ->
    [look] Вигляд
    [camera-profile] Профіль камери
   *[plugin] Додаток
}
# { $size } is the raw numeric readout, formatted before localization.
backup-size-kilobytes = { $size } КБ
backup-size-megabytes = { $size } МБ
backup-ask-when-closing = Запитувати під час закриття
backup-ask-me = Запитувати мене
backup-and-keep = і зберегти
backup-keep-hint = Старіші видаляються, крім тих, які ви створюєте тут
backup-folder-button = Тека…
backup-folder-hint = Виберіть одну на іншому диску, на випадок відмови цього
backup-default-folder = Типова
backup-back-up-now = Створити резервну копію зараз
backup-no-backups = У цій теці немає резервних копій.
backup-restore-button = Відновити…
backup-restore-from-file = Відновити з файлу…
backup-restore-from-file-hint = Наприклад, після переходу на інший комп’ютер
backup-restore-page-button = Відновити резервну копію…
backup-progress = Створення резервної копії каталогу…
backup-restoring-progress = Відновлення каталогу…
backup-update-progress = Створення резервної копії бібліотеки перед її оновленням…
backup-status-backed-up = Резервну копію створено в { $path }
backup-status-updated = Бібліотеку оновлено для цієї версії. Резервна копія є в { $path }
backup-close-hub-recovery = Збережіть код відновлення Хаба перед закриттям Lumenark
backup-catalog-restore-hint = Відновіть резервну копію, щоб продовжити. Пошкоджений каталог зберігається.
# Error messages use stable structured-kind keys. The raw branch is an
# unstructured diagnostic and remains verbatim technical details. Path,
# version, and diagnostic arguments are raw values, never translated prose.
backup-error-update = { $kind ->
    [restore-from-itself] Цей файл — сам каталог. Виберіть резервну копію
    [backup-missing] Резервна копія зникла: { $path }
    [damaged-copy] Копія відрізняється від оригінального файлу
    [catalog-unsupported-version] Версія схеми каталогу { $found } новіша за підтримувану версію { $supported }
    [catalog-not-found] Каталог не знайдено за шляхом: { $path }
    [catalog-in-use] Каталог використовується
    [catalog-damaged] Каталог пошкоджено: { $technical-details }
   *[raw] { $technical-details }
}
backup-error-closing = { $kind ->
    [restore-from-itself] Цей файл — сам каталог. Виберіть резервну копію
    [backup-missing] Резервна копія зникла: { $path }
    [damaged-copy] Копія відрізняється від оригінального файлу
    [catalog-unsupported-version] Версія схеми каталогу { $found } новіша за підтримувану версію { $supported }
    [catalog-not-found] Каталог не знайдено за шляхом: { $path }
    [catalog-in-use] Каталог використовується
    [catalog-damaged] Каталог пошкоджено: { $technical-details }
   *[raw] { $technical-details }
}
backup-error-create = { $kind ->
    [restore-from-itself] Не вдалося створити резервну копію каталогу: Цей файл — сам каталог. Виберіть резервну копію
    [backup-missing] Не вдалося створити резервну копію каталогу: Резервна копія зникла: { $path }
    [damaged-copy] Не вдалося створити резервну копію каталогу: Копія відрізняється від оригінального файлу
    [catalog-unsupported-version] Не вдалося створити резервну копію каталогу: Версія схеми каталогу { $found } новіша за підтримувану версію { $supported }
    [catalog-not-found] Не вдалося створити резервну копію каталогу: Каталог не знайдено за шляхом: { $path }
    [catalog-in-use] Не вдалося створити резервну копію каталогу: Каталог використовується
    [catalog-damaged] Не вдалося створити резервну копію каталогу: Каталог пошкоджено: { $technical-details }
   *[raw] Не вдалося створити резервну копію каталогу: { $technical-details }
}
backup-error-list = { $kind ->
    [restore-from-itself] Не вдалося прочитати теку резервних копій: Цей файл — сам каталог. Виберіть резервну копію
    [backup-missing] Не вдалося прочитати теку резервних копій: Резервна копія зникла: { $path }
    [damaged-copy] Не вдалося прочитати теку резервних копій: Копія відрізняється від оригінального файлу
    [catalog-unsupported-version] Не вдалося прочитати теку резервних копій: Версія схеми каталогу { $found } новіша за підтримувану версію { $supported }
    [catalog-not-found] Не вдалося прочитати теку резервних копій: Каталог не знайдено за шляхом: { $path }
    [catalog-in-use] Не вдалося прочитати теку резервних копій: Каталог використовується
    [catalog-damaged] Не вдалося прочитати теку резервних копій: Каталог пошкоджено: { $technical-details }
   *[raw] Не вдалося прочитати теку резервних копій: { $technical-details }
}
backup-error-restore = { $kind ->
    [restore-from-itself] Каталог не відновлено: Цей файл — сам каталог. Виберіть резервну копію
    [backup-missing] Каталог не відновлено: Резервна копія зникла: { $path }
    [damaged-copy] Каталог не відновлено: Копія відрізняється від оригінального файлу
    [catalog-unsupported-version] Каталог не відновлено: Версія схеми каталогу { $found } новіша за підтримувану версію { $supported }
    [catalog-not-found] Каталог не відновлено: Каталог не знайдено за шляхом: { $path }
    [catalog-in-use] Каталог не відновлено: Каталог використовується
    [catalog-damaged] Каталог не відновлено: Каталог пошкоджено: { $technical-details }
   *[raw] Каталог не відновлено: { $technical-details }
}
backup-catalog-open-status = { $kind ->
    [restore-from-itself] Каталог недоступний, редагування не буде збережено: Цей файл — сам каталог. Виберіть резервну копію
    [backup-missing] Каталог недоступний, редагування не буде збережено: Резервна копія зникла: { $path }
    [damaged-copy] Каталог недоступний, редагування не буде збережено: Копія відрізняється від оригінального файлу
    [catalog-unsupported-version] Каталог недоступний, редагування не буде збережено: Версія схеми каталогу { $found } новіша за підтримувану версію { $supported }
    [catalog-not-found] Каталог недоступний, редагування не буде збережено: Каталог не знайдено за шляхом: { $path }
    [catalog-in-use] Каталог недоступний, редагування не буде збережено: Каталог використовується
    [catalog-damaged] Каталог недоступний, редагування не буде збережено: Каталог пошкоджено: { $technical-details }
   *[raw] Каталог недоступний, редагування не буде збережено: { $technical-details }
}
backup-catalog-open-problem = { $kind ->
    [restore-from-itself] Каталог не можна відкрити: Цей файл — сам каталог. Виберіть резервну копію
    [backup-missing] Каталог не можна відкрити: Резервна копія зникла: { $path }
    [damaged-copy] Каталог не можна відкрити: Копія відрізняється від оригінального файлу
    [catalog-unsupported-version] Каталог не можна відкрити: Версія схеми каталогу { $found } новіша за підтримувану версію { $supported }
    [catalog-not-found] Каталог не можна відкрити: Каталог не знайдено за шляхом: { $path }
    [catalog-in-use] Каталог не можна відкрити: Каталог використовується
    [catalog-damaged] Каталог не можна відкрити: Каталог пошкоджено: { $technical-details }
   *[raw] Каталог не можна відкрити: { $technical-details }
}
closing-backup-question = Створити резервну копію каталогу перед закриттям?
closing-backup-accept = Створити копію та закрити
closing-backup-without = Закрити без копії
closing-backup-failed-title = Резервну копію каталогу не створено
closing-backup-close-anyway = Все одно закрити
closing-export-title = Фотографії все ще експортуються
closing-export-waiting-current = Lumenark закриється після поточної фотографії
closing-export-waiting = Lumenark закриється після експорту
closing-export-hint = Якщо ви зупините зараз, ви зможете продовжити з рештою наступного разу.
closing-work-finish = Завершити, потім закрити
closing-work-stop = Зупинити й закрити
closing-work-cancel-hint = Не закривати
updating-failed-title = Резервну копію бібліотеки не створено
updating-warning = Ця версія Lumenark має оновити вашу бібліотеку. Старіші версії не зможуть відкрити її після цього, і без резервної копії ви не зможете повернутися.
updating-continue = Оновити без резервної копії
updating-close = Закрити Lumenark
# { $name } is a raw chosen filename; { $time } is a raw formatted timestamp.
backup-restore-file-question = Відновити { $name }?
backup-restore-list-question = Відновити резервну копію від { $time }?
backup-restore-question-text = Бібліотека та всі редагування повернуться до того стану. Зміни з того часу втрачаються, якщо ви не відновите резервну копію, створену зараз. Файли фотографій не змінюються. Історію імпорту очищено, також для незавершених імпортів.
backup-restore-accept = Відновити
backup-restore-with-settings = Також відновити налаштування та пресети
backup-restore-with-settings-hint = Також додає відсутні колірні профілі (ICC). Налаштування резервних копій залишаються як є
backup-restore-missing-add-ons = Відсутні вигляди, профілі камер і додатки завжди додаються.
# One complete message owns all restore-report punctuation and word order.
# Presence keys are stable: zero/nonzero, missing/other, and none/present.
# { $count } and { $added } are numeric plural operands. { $added } is only an
# aggregate count: these legacy aggregate branches do not claim per-kind counts.
# { $damaged } is a raw path; { $problem } is rendered from its own stable status.
backup-restore-summary = Каталог відновлено, з { $count ->
    [one] { $count } фотографією
    [few] { $count } фотографіями
    [many] { $count } фотографіями
   *[other] { $count } фотографією
}{ $damaged-kind ->
    [zero] { "" }
   *[nonzero] . Пошкоджений зберігається як { $damaged }
}{ $settings-kind ->
    [missing] . Резервна копія не містить налаштувань і пресетів
   *[other] { "" }
}{ $problem-kind ->
    [none] { "" }
   *[present] . { $problem }
}{ $added-kind ->
    [zero] { "" }
   *[nonzero] . Додано { $added ->
        [one] { $added } вигляд, профіль або додаток
        [few] { $added } вигляди, профілі або додатки
        [many] { $added } виглядів, профілів або додатків
       *[other] { $added } вигляду, профілю або додатка
    }
}
backup-settings-restore-failed = Налаштування та пресети не відновлено: { $technical-details }
backup-add-ons-title = Деякі фотографії можуть виглядати інакше
backup-add-ons-missing-label = Фотографії використовують це, але цього немає на цьому комп’ютері:
backup-add-ons-missing-help = Імпортуйте вигляди та профілі камер у розділі «Вигляди» в Обробці, а додатки встановіть у налаштуваннях. Фотографії зберігають свої редагування і після цього виглядають як раніше.
backup-add-ons-failed-label = Ці елементи пошкоджені в резервній копії або їх не вдалося зберегти:
backup-add-ons-other-versions-label = Ці додатки встановлені в іншій версії, яка була збережена:
backup-add-on-failure-look-list = список виглядів
backup-add-on-failure-plugin-disabled-list = список вимкнених додатків
# Raw names and freshly rendered stable failure descriptions use these complete
# list messages. The recursive `rest` value is never cached.
backup-add-on-list-one = { $name }
backup-add-on-list-two = { $first }, { $second }
backup-add-on-list-many = { $first }, { $rest }

# Shared with the parent Import session; integration keeps one copy of each.
# { $technical-details } is a raw, untranslated diagnostic, identified as
# technical details and never claimed as translated.
technical-details = Технічні подробиці: { $technical-details }

# One foreign develop field issue. { $property } and { $value } are raw,
# untranslated values. { $kind } is a stable app-side key. { $value-kind } is
# "zero" without a value and "nonzero" with one; the punctuation is in
# placeables so no quotation marks render literally.
develop-field-issue = { $property }: { $kind ->
    [invalid-value] недійсне значення
    [out-of-range] поза підтримуваним діапазоном
    [duplicate-property] повторювана властивість
    [unsupported-process-version] непідтримувана версія процесу
    [missing-process-version] версія процесу відсутня
    [conflicting-settings] суперечливі налаштування
    [native-graph-present] рідний граф редагування Lumenark має пріоритет
    [catalog-conflict] редагування каталогу потребують явного підтвердження
   *[unsupported-field] непідтримуване поле обробки
}{ $value-kind ->
    [zero] { "" }
   *[nonzero] { " (" }{ $value }{ ")" }
}

# Shared count messages; integration keeps one copy of each. Photo-only counts
# use status-photo-count above.
status-video-count = { $count ->
    [one] { $count } відео
    [few] { $count } відео
    [many] { $count } відео
   *[other] { $count } відео
}
status-photo-and-video-count = { $photos ->
    [one] { $photos } фотографія
    [few] { $photos } фотографії
    [many] { $photos } фотографій
   *[other] { $photos } фотографії
} і { $videos ->
    [one] { $videos } відео
    [few] { $videos } відео
    [many] { $videos } відео
   *[other] { $videos } відео
}

# Generic action labels shared by several Library dialogs.
action-save = Зберегти
action-add = Додати
action-delete = Видалити
action-edit = Редагувати
action-remove = Видалити
action-replace = Замінити
action-rename = Перейменувати
action-change = Змінити
action-stop = Зупинити
action-merge = Об’єднати
library-stopping = Зупинення…

# Library module: the view, grid, loupe, and compare. Filenames, paths, and
# raw diagnostics are values, not translated fragments.
library-error-read = Не вдалося прочитати бібліотеку: { $technical-details }
library-error-change = Не вдалося змінити бібліотеку: { $technical-details }
library-status-opening-video = Відкриття { $filename } у відеопрогравачі…
library-status-removed-from-folder = Вилучено з теки: { $count ->
    [one] { $count } фотографію
    [few] { $count } фотографії
    [many] { $count } фотографій
   *[other] { $count } фотографію
}
library-status-keyword-removed = Ключове слово вилучено: { $count ->
    [one] { $count } фотографію
    [few] { $count } фотографії
    [many] { $count } фотографій
   *[other] { $count } фотографію
}
library-not-available = Бібліотека недоступна. Ви все ще можете відкривати окремі фотографії.
library-open-photo = Відкрити фотографію…
library-no-match = Жодна фотографія не відповідає фільтру.
library-no-photos-here = Тут немає фотографій. Перетягніть деякі на теку, щоб додати їх.
library-empty = Ваша бібліотека порожня
library-import-photos = Імпортувати фотографії…
library-copy-badge = Копія { $variant }
library-new-feedback-badge = 💬 { $count } нових
library-missing = Відсутня
library-open = Відкрити
library-export = Експорт…
library-export-hint = Експортувати вибрані фотографії
library-edits-menu = Редагування
library-edits-menu-hint = Копіювати й вставити редагування, використати пресети або скинути
library-folders-menu = Теки
library-change-capture-time = Змінити час зйомки…
library-change-capture-time-hint = Якщо годинник камери був неправильний
library-remove-from-library = Вилучити з бібліотеки…
library-delete-from-disk = ⚠ Видалити з диска…
library-delete-from-disk-hint = Перемістити оригінали, супутні файли XMP і супутники RAW+JPEG до кошика ОС. Це не лише вилучення з каталогу
library-open-hint-video = Відтворити це відео в типовому програвачі системи
library-open-hint-awaited = Показати попередній перегляд цієї фотографії
library-open-hint-edit = Редагувати цю фотографію
library-no-preview = Немає попереднього перегляду
library-missing-codec-heic = { $os ->
    [linux] Для фотографій HEIC потрібен libheif з декодером HEVC. У Fedora встановіть libheif-freeworld з RPM Fusion; в Ubuntu і Debian — libheif1 і libheif-plugin-libde265. Потім перезапустіть програму
    [windows] Для фотографій HEIC потрібні «HEIF Image Extensions» і «HEVC Video Extensions» з Microsoft Store. Потім перезапустіть програму
    [macos] Для фотографій HEIC потрібен системний декодер HEVC. Потім перезапустіть програму
   *[other] Фотографії HEIC не можна відкрити в цій системі
}
library-missing-codec-avif = { $os ->
    [linux] Для фотографій AVIF потрібен libheif з декодером AV1. Встановіть libheif і його плагін декодера AV1 (назви пакунків залежать від дистрибутива). Потім перезапустіть програму
    [windows] Для фотографій AVIF потрібен встановлений libheif з декодером AV1. Потім перезапустіть програму
    [macos] Для фотографій AVIF потрібен встановлений libheif з декодером AV1. Потім перезапустіть програму
   *[other] Для фотографій AVIF потрібен встановлений libheif з декодером AV1. Потім перезапустіть програму
}
library-missing-codec-jxl = { $os ->
    [linux] Для фотографій JPEG XL потрібен libjxl. У Fedora встановіть libjxl; в Ubuntu і Debian — libjxl0.7 або libjxl0.11. Потім перезапустіть програму
    [windows] Для фотографій JPEG XL потрібен libjxl. Встановіть бібліотеку JPEG XL для вашої операційної системи, наприклад через Homebrew на macOS. Потім перезапустіть програму
    [macos] Для фотографій JPEG XL потрібен libjxl. Встановіть бібліотеку JPEG XL для вашої операційної системи, наприклад через Homebrew на macOS. Потім перезапустіть програму
   *[other] Для фотографій JPEG XL потрібен libjxl. Встановіть бібліотеку JPEG XL для вашої операційної системи, наприклад через Homebrew на macOS. Потім перезапустіть програму
}
library-missing-codec-webp-decode = { $os ->
    [linux] Для фотографій WebP потрібен libwebp. У Fedora встановіть libwebp; в Ubuntu і Debian — libwebp7. Потім перезапустіть програму
    [windows] Для фотографій WebP потрібен libwebp. Встановіть бібліотеку WebP для вашої операційної системи, наприклад через Homebrew на macOS. Потім перезапустіть програму
    [macos] Для фотографій WebP потрібен libwebp. Встановіть бібліотеку WebP для вашої операційної системи, наприклад через Homebrew на macOS. Потім перезапустіть програму
   *[other] Для фотографій WebP потрібен libwebp. Встановіть бібліотеку WebP для вашої операційної системи, наприклад через Homebrew на macOS. Потім перезапустіть програму
}
library-missing-codec-webp-export = { $os ->
    [linux] Для експорту WebP потрібні libwebp і libwebpmux. У Fedora встановіть libwebp; в Ubuntu і Debian — libwebp7 і libwebpmux3. Потім перезапустіть програму
    [windows] Для експорту WebP потрібні libwebp і libwebpmux. Встановіть обидві бібліотеки WebP для вашої операційної системи, наприклад через Homebrew на macOS. Потім перезапустіть програму
    [macos] Для експорту WebP потрібні libwebp і libwebpmux. Встановіть обидві бібліотеки WebP для вашої операційної системи, наприклад через Homebrew на macOS. Потім перезапустіть програму
   *[other] Для експорту WebP потрібні libwebp і libwebpmux. Встановіть обидві бібліотеки WebP для вашої операційної системи, наприклад через Homebrew на macOS. Потім перезапустіть програму
}
library-not-for-videos = Це працює лише з фотографіями. Двічі клацніть відео, щоб відтворити його
library-back-to-grid = Назад до сітки (Esc)
library-no-reference-photo = Немає еталонної фотографії
library-loading = Завантаження…
library-reference = Еталон
library-candidate = Кандидат
library-previous-candidate = Попередній кандидат (клавіша стрілки вліво)
library-next-candidate = Наступний кандидат (клавіша стрілки вправо)
library-right-filename = Праворуч: { $filename }
library-no-photo-selected = Фотографію не вибрано
library-back-to-grid-button = Назад до сітки
library-previous-photo = Попередня фотографія (клавіша стрілки вліво)
library-next-photo = Наступна фотографія (клавіша стрілки вправо)
library-position-of = { $position } з { $total }
library-grid = Сітка
library-error-compare-preview = Не вдалося оновити попередній перегляд порівняння: { $technical-details }
library-error-preview-update = Не вдалося оновити попередній перегляд: { $technical-details }

# Library sidebar: places, folder and keyword trees, and their menus. Node
# names are user content and stay raw. { $shared } is "yes" or "no".
library-watch-folder = Відстежувати теку…
library-watch-folder-hint = Імпортувати нові фотографії, щойно вони з’являються в теці, наприклад під час зйомки підключеною камерою
library-find-similar = Знайти схожі фотографії…
library-find-similar-hint = Порівнює вигляд фотографій, що показані зараз, наприклад щоб знайти менші копії. Це читає кожну фотографію один раз, що може тривати довго, але нічого не змінюється, доки ви не вирішите
library-all-photos = Усі фотографії
library-unsorted = Не в жодній теці
library-projects = Проєкти
library-folders = Теки
library-keywords = Ключові слова
library-projects-empty = Створіть проєкт, щоб згрупувати корпус робіт.
library-folders-empty = Створіть теку, потім перетягніть на неї фотографії.
library-keywords-empty = Виберіть фотографії, щоб додати до них ключові слова.
library-project-settings-title = Налаштування проєкту
library-default-develop-preset = Типовий пресет обробки
library-default-develop-preset-hint = Застосовується, коли в цьому проєкті відкривається фотографія без редагувань
library-export-preset = Пресет експорту
library-export-preset-hint = Застосовується, коли експортуються фотографії цього проєкту
library-project-disk-folder = Тека на диску
library-project-disk-folder-hint = Для файлів цього проєкту, таких як нові фотографії та експорт. Існуючі файли залишаються на місці
library-project-disk-folder-none = Немає. Виберіть теку або введіть її шлях
library-project-disk-folder-note = Вона містить лише файли. Редагування, оцінки та ключові слова залишаються в бібліотеці, тому копія теки їх не містить.
library-project-originals-name = Підтека для нових фотографій
library-project-exports-name = Підтека для експорту
library-project-folder-used = Ця тека належить проєкту «{ $project }», є всередині його теки або містить її. Виберіть іншу.
library-project-folder-names = Підтеки потребують двох різних назв без таких символів, як / або :
library-project-folder-missing = Ця тека та тека навколо неї не існують, або їхній диск не підключено.
library-project-folder-relative = Введіть повний шлях теки.
library-project-folder-on-camera = Ця тека є на камері або карті пам’яті. Виберіть одну на цьому комп’ютері або іншому диску.
library-project-folder-failed = Не вдалося створити теку: { $technical-details }
library-project-folder-lost = Теки цього проєкту немає. Її диск може бути не підключено. Якщо її було переміщено або перейменовано, виберіть її нове місце та збережіть: фотографії з тим самим вмістом буде знайдено там знову.
library-project-all-inside = Усі фотографії цього проєкту зберігаються в ньому
library-project-elsewhere = { $count } з { $total } фотографій зберігаються в іншому місці
library-show-them = Показати їх
library-only-elsewhere = Показано лише фотографії поза текою на диску проєкту
library-show-all-again = Показати всі
library-status-already-in = Вже в { $name }
library-status-added-to = Додано { $count ->
    [one] { $count } фотографію
    [few] { $count } фотографії
    [many] { $count } фотографій
   *[other] { $count } фотографію
} до { $name }
library-delete-smart-folder-title = Видалити розумну теку { $name }?
library-delete-smart-folder-text = { $shared ->
    [yes] Усі фотографії залишаються в бібліотеці. Вона більше не синхронізується тут, але залишається в Хабі та на інших комп’ютерах. Ви можете скасувати це, доки не закриєте Lumenark.
   *[no] Усі фотографії залишаються в бібліотеці. Ви можете скасувати це, доки не закриєте Lumenark.
}
library-delete-folder-title = Видалити теку { $name }?
library-delete-folder-text = { $shared ->
    [yes] Її підтеки також видаляються. Усі фотографії залишаються в бібліотеці. Вона більше не синхронізується тут, але залишається в Хабі та на інших комп’ютерах. Ви можете скасувати це, доки не закриєте Lumenark.
   *[no] Її підтеки також видаляються. Усі фотографії залишаються в бібліотеці. Ви можете скасувати це, доки не закриєте Lumenark.
}
library-delete-keyword-title = Видалити ключове слово { $name }?
library-delete-keyword-text = Його буде вилучено з усіх фотографій разом із вкладеними в нього ключовими словами. Фотографії залишаються в бібліотеці. Ви можете скасувати це, доки не закриєте Lumenark.
library-folders-hint = Теки існують лише в Lumenark. Фотографія може бути в кількох з них, і її файл ніколи не переміщується
library-keywords-hint = Фотографію з ключовим словом також знаходять за ключовими словами навколо нього
library-header-menu-hint = Змінити те, що вибрано нижче
library-header-menu-disabled-hint = Спочатку виберіть щось нижче
library-new-folder-hint = Нова тека
library-new-keyword-hint = Нове ключове слово
library-shared-project-locked = Ви не можете змінювати цей спільний проєкт
library-shared-project-menu = Спільний проєкт…
library-invite-members = Запросити й учасники…
library-members = Учасники…
library-sync-now = Синхронізувати зараз
library-stop-sharing = Зупинити спільний доступ…
library-leave = Вийти…
library-share = Надати спільний доступ…
library-edit-rule = Редагувати правило
library-project-settings-menu = Налаштування проєкту…
library-import-into-folder = Імпортувати до теки…
library-new-subfolder = Нова підтека
library-new-keyword-inside = Нове ключове слово всередині
library-move-to = Перемістити до
library-top-level = Верхній рівень
library-merge-into = Об’єднати в
library-merge-into-hint = Замінити це ключове слово іншим на всіх фотографіях
library-delete-menu = Видалити…
library-none-choice = — немає —

# Library filter bar and smart-folder rule editing. { $color } is a stable
# app-side key (the canonical catalog value), not translated data.
library-search-hint = Пошук
library-at-least = Принаймні
library-flag-picks = Вибрані
library-flag-none = Без позначки
library-flag-rejects = Відхилені
library-flag-pick = Вибрати
library-flag-reject = Відхилити
library-date-from = З
library-date-to = по
library-any-time = Будь-коли
library-last-days = За останні { $days } днів
library-any-camera = Будь-яка камера
library-any-lens = Будь-який об’єктив
library-selected-cameras = Камер: { $count }
library-selected-lenses = Об’єктивів: { $count }
library-clear-filter = Очистити фільтр
library-shown-selected = Показано { $shown } з { $total }, вибрано { $selected }
library-select-all = Вибрати все
library-select-none = Не вибирати
library-save-as-smart-folder = Зберегти як розумну теку
library-save-as-smart-folder-hint = Тека, яка завжди містить показані зараз фотографії та нові, що відповідають
library-rule-of = Правило { $name }:
library-rule-hint = Виберіть теку або ключове слово ліворуч і фільтр зверху.
library-save-rule = Зберегти правило
library-save-rule-disabled-hint = Розумна тека не може базуватися на іншій розумній теці
library-match-all = Усі
library-match-all-hint = Усі умови мають бути виконані (І)
library-match-any = Будь-яка
library-match-any-hint = Може бути виконана будь-яка умова (АБО)
library-photo-size-hint = Розмір фотографій
library-second-window-hint = Показати вибрану фотографію у великому розмірі на іншому екрані
library-second-window = Друге вікно
library-focus-mode-hint = Показати лише фотографію, без панелей
library-focus-mode = Режим фокусування
library-select-photo-first = Спочатку виберіть фотографію
library-compare = Порівняти
library-compare-hint = Порівняти дві фотографії пліч-о-пліч
library-loupe = Лупа
library-loupe-hint = Показати вибрану фотографію у великому розмірі
library-grid-hint = Показати малі фотографії
library-date-hint = Рік-місяць-день
library-color-label = { $color ->
    [red] Червоний
    [orange] Помаранчевий
    [yellow] Жовтий
    [green] Зелений
    [blue] Синій
    [purple] Фіолетовий
   *[magenta] Пурпурний
}

# Library details panel. Keyword paths and file names are user content.
library-select-photo-hint = Виберіть фотографію, щоб оцінити її або додати до тек.
library-double-click-hint = Двічі клацніть фотографію, щоб редагувати її, або відео, щоб відтворити його.
library-edits-menu-button = Редагування ⏷
library-folders-menu-button = Теки ⏷
library-shared-no-edit = Ви не можете редагувати деякі з цих фотографій зі спільних проєктів.
library-suggest-keywords = Запропонувати ключові слова
library-suggest-keywords-hint = Дозвольте ШІ знайти ключові слова для вибраних фотографій
library-file-missing = Файл відсутній
library-file = Файл
library-jpeg = JPEG
library-taken = Знято
library-size = Розмір
# An example of a keyword below another one.
library-keyword-example-hint = Місця/Італія
library-keyword-remove-hint = { $path }{ "\u000A" }Натисніть, щоб вилучити
library-keyword-removable = { $name } ✖
library-keyword-removable-count = { $name } ({ $count }) ✖
library-new-folder-button = + Нова тека
library-remove-from-folder = Вилучити з цієї теки
library-remove-from-folder-hint = Фотографія залишається в бібліотеці та в інших своїх теках

# Library capture-time dialog. Dates, offsets, and zone names are raw values;
# EXIF and XMP are technical tokens.
library-capture-time-title = Змінити час зйомки для { $count ->
    [one] { $count } фотографії
    [few] { $count } фотографій
    [many] { $count } фотографій
   *[other] { $count } фотографії
}
library-capture-time-originals-stay = Оригінальні файли залишаються як є.
library-capture-time-local-unchanged = Локальні значення дати й часу залишаються незмінними.
library-unknown = Невідомо
library-new-utc-offset = Новий зсув UTC: { $offset }
library-capture-time-restore-original = Відновити значення оригінального файлу, включно з його зсувом і зоною.
library-capture-time-offset-error = Введіть зсув, наприклад +02:00 або -05:30, або залиште порожнім
library-capture-time-exact-error = Введіть дату й час, наприклад 2025-12-31 18:30:00
library-reset-to-original = Скинути до оригіналу
library-move-by-amount = Перемістити на певну величину
library-move-by-amount-hint = Наприклад, після поїздки з неправильним часовим поясом
library-later = Пізніше
library-earlier = Раніше
library-days = Дні
library-hours = Години
library-minutes = Хвилини
library-seconds = Секунди
library-exact-time-of-photo = Введіть точний час фотографії
library-exact-time-hint = Наприклад, за годинником на фотографії або з іншої камери
library-others-move-same = Решта переміщуються на ту саму величину.
library-year-month-day-hours-minutes = Рік-місяць-день години:хвилини
library-change-utc-offset = Змінити зсув UTC
library-change-utc-offset-hint = Наприклад, +02:00 або -05:30. Іменовані зони не перетворюються.
library-offset-empty-hint = Залиште порожнім, якщо зсув невідомий. Локальний час залишається незмінним.
library-same-offset-all = Той самий зсув застосовується до кожної вибраної фотографії.
library-previous-photo-hint = Попередня фотографія
library-next-photo-hint = Наступна фотографія
library-photo = Фотографія
library-now = Зараз
library-new = Нова
library-stays-as-it-is = Залишається як є
library-and-more = І ще { $count }
library-no-time-to-change = Без часу для зміни, тому вони залишаються як є: { $count ->
    [one] { $count } фотографія
    [few] { $count } фотографії
    [many] { $count } фотографій
   *[other] { $count } фотографії
}
library-status-capture-time-changed = Час зйомки змінено: { $count ->
    [one] { $count } фотографія
    [few] { $count } фотографії
    [many] { $count } фотографій
   *[other] { $count } фотографії
}
library-status-capture-time-offset-changed = Зсув часу зйомки змінено: { $count ->
    [one] { $count } фотографія
    [few] { $count } фотографії
    [many] { $count } фотографій
   *[other] { $count } фотографії
}
library-status-capture-time-reset = Час зйомки скинуто: { $count ->
    [one] { $count } фотографія
    [few] { $count } фотографії
    [many] { $count } фотографій
   *[other] { $count } фотографії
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
        [estimated] оцінено з часу зміни файлу
        [edited] редаговано
       *[legacy] застаріле
    }
    [offset-provenance] { $time } — { $offset }, { $provenance-kind ->
        [none] { "" }
        [exif] EXIF
        [xmp] XMP
        [estimated] оцінено з часу зміни файлу
        [edited] редаговано
       *[legacy] застаріле
    }
    [zone-provenance] { $time } — { $zone }, { $provenance-kind ->
        [none] { "" }
        [exif] EXIF
        [xmp] XMP
        [estimated] оцінено з часу зміни файлу
        [edited] редаговано
       *[legacy] застаріле
    }
   *[offset-zone-provenance] { $time } — { $offset }, { $zone }, { $provenance-kind ->
        [none] { "" }
        [exif] EXIF
        [xmp] XMP
        [estimated] оцінено з часу зміни файлу
        [edited] редаговано
       *[legacy] застаріле
    }
}

# Library comment thread. Author names and comment bodies are user content.
library-comments = Коментарі
library-comments-multiple = Коментарі редагуються по одній фотографії за раз. Виберіть одну фотографію, щоб прочитати й написати її коментарі.
library-comments-video = Відео не мають коментарів у цій версії.
library-no-comments-yet = Поки немає коментарів.
library-comment-signed-hint = Нові коментарі підписуються «{ $author }». Змініть ім’я в налаштуваннях Співпраці.
library-write-comment = Написати коментар
library-delete-comment-question = Видалити цей коментар?
library-status-comment-added = Коментар додано
library-status-comment-saved = Коментар збережено
library-status-comment-deleted = Коментар видалено

# Library description and custom-field editors. { $field } and { $name } are
# stable keys or raw user content; custom field labels are user content.
library-description-field = { $field ->
    [title] Заголовок
    [caption] Підпис
    [creator] Творець
   *[copyright] Авторське право
}
library-description-field-in-text = { $field ->
    [title] заголовок
    [caption] підпис
    [creator] творець
   *[copyright] авторське право
}
library-gps-location-in-text = Місцезнаходження GPS
library-custom-field = Користувацьке поле
library-custom-field-in-text = «{ $name }»
library-remove-field-hint = Вилучити { $field }
library-status-description-changed = { $field-kind ->
    [fixed] { $field ->
        [title] Заголовок
        [caption] Підпис
        [creator] Творець
        [location] GPS
       *[copyright] Авторське право
    }
    [custom] { $name }
   *[custom-missing] Користувацьке поле
} змінено: { $count ->
    [one] { $count } фотографія
    [few] { $count } фотографії
    [many] { $count } фотографій
   *[other] { $count } фотографії
}
library-remove-field-question = Вилучити { $field } у { $count ->
    [one] { $count } фотографії
    [few] { $count } фотографій
    [many] { $count } фотографій
   *[other] { $count } фотографії
}?
library-replace-field-question = Замінити { $field } у { $count ->
    [one] { $count } фотографії
    [few] { $count } фотографій
    [many] { $count } фотографій
   *[other] { $count } фотографії
}?
library-description-question-text = Деякі з них уже мають його.
library-fill-creator-copyright = Заповнити творця та авторське право
library-fill-creator-copyright-hint = Використати тексти з налаштувань там, де їх бракує
library-status-creator-copyright-changed = Творець і авторське право: { $count ->
    [one] { $count } фотографія
    [few] { $count } фотографії
    [many] { $count } фотографій
   *[other] { $count } фотографії
} змінено
library-custom-fields-button = Користувацькі поля…
library-custom-fields-hint = Додати поля для іншої інформації, наприклад клієнта або номера замовлення
library-fill-in-menu = Заповнити ⏷
library-fill-in-hint = Використати шаблон для користувацьких полів, які ще не мають значення
library-status-template-nothing = { $name }: не було чого заповнювати
library-status-template-changed = { $name }: { $count ->
    [one] { $count } фотографія
    [few] { $count } фотографії
    [many] { $count } фотографій
   *[other] { $count } фотографії
} змінено
library-error-gps-location = Це не місцезнаходження GPS: використайте градуси, наприклад 48.505, 2.26
library-different-values = Різні значення
library-location-hint = Наприклад 48.505, 2.26
library-error-find-photos-without-metadata = Не вдалося знайти фотографії без метаданих: { $technical-details }
library-error-read-photos-metadata = Не вдалося прочитати метадані фотографій: { $technical-details }
library-template-added-hint = Додано до імпортованих фотографій, які не мають творця або авторського права.
library-your-name-hint = Ваше ім’я
library-copyright-hint = © { "{year}" } Ваше ім’я
library-year-hint = { "{year}" } — це рік, у який зроблено фотографію.

# Library photo merging. { $kind } and { $projection } are stable app-side
# keys; file names are raw values.
library-merge-to-hdr = Об’єднати в HDR…
library-merge-to-hdr-hint = Створює одну фотографію з RAW-фотографій тієї самої сцени з різними експозиціями. Вона має деталі в світлих і темних частинах і може редагуватися як RAW-фотографія
library-merge-to-panorama = Об’єднати в панораму…
library-merge-to-panorama-hint = Створює одну широку фотографію з RAW-фотографій, що перекриваються. Її можна редагувати як RAW-фотографію
library-status-merge-wait = Зачекайте, доки інші фотографії буде об’єднано
library-status-merge-select-two = Виберіть принаймні дві різні фотографії
library-merge-title = Об’єднати { $count ->
    [one] { $count } фотографію
    [few] { $count } фотографії
    [many] { $count } фотографій
   *[other] { $count } фотографію
} у { $kind ->
    [hdr] HDR
   *[panorama] панораму
}
library-merge-saved-as = Її збережено як DNG-файл поруч із фотографіями. Вони залишаються як є.
library-merge-problem-raw-only = Об’єднувати можна лише RAW-фотографії
library-merge-problem-too-many = Виберіть не більше { $max } фотографій
library-merge-problem-cameras = Фотографії з різних камер
library-status-merging = Об’єднання фотографій…
library-status-merging-stopped = Об’єднання зупинено
library-error-merge = Не вдалося об’єднати фотографії: { $technical-details }
library-merge-progress = Об’єднання фотографій
library-hdr-description = Нова фотографія виглядає як та, що має середню експозицію, але зберігає деталі в світлих і темних частинах. В Обробці зменште Експозицію та збільште Тіні, щоб показати їх.
library-hdr-align = Вирівняти фотографії
library-hdr-align-hint = Для фотографій, знятих без штатива
library-hdr-remove-movement = Прибрати рух
library-hdr-remove-movement-hint = Використовує лише одну фотографію, де щось рухалося, наприклад люди або листя
library-panorama-description = Фотографії мають перекриватися, найкраще на третину, і бути знятими з одного місця. Їхній порядок не важливий.
library-projection = Проєкція
library-projection-name = { $projection ->
    [automatic] Автоматична
    [perspective] Перспектива
    [cylinder] Циліндр
   *[sphere] Сфера
}
library-projection-hint = { $projection ->
    [automatic] Вибирає проєкцію за тим, скільки показують фотографії
    [perspective] Усі прямі лінії залишаються прямими. Для вузьких видів
    [cylinder] Вертикальні лінії залишаються прямими. Для широких видів
   *[sphere] Для видів, що є широкими й високими, аж до кругових
}
library-panorama-crop = Обрізати порожні краї
library-panorama-crop-hint = Краї панорами не прямі. Без цього частини навколо неї будуть чорними
library-status-merged = Об’єднано в { $name }{ $not-aligned-kind ->
    [zero] { "" }
   *[nonzero] { ". " }{ $not-aligned ->
        [one] { $not-aligned } фотографію
        [few] { $not-aligned } фотографії
        [many] { $not-aligned } фотографій
       *[other] { $not-aligned } фотографію
    } не вдалося вирівняти
}

# Library missing-file search. Paths and reasons are raw values. { $state } is
# "stopped" or "finished"; the *-kind arguments are "zero" or "nonzero".
library-find-missing-file = Знайти відсутній файл…
library-find-missing-file-hint = Виберіть, де файл зараз. Інші відсутні фотографії, переміщені так само, також буде знайдено
library-search-folder-button = Шукати теку з відсутніми файлами…
library-search-folder-hint = Шукає всі відсутні файли бібліотеки в теці та її підтеках за назвою та вмістом
library-missing-files = Відсутні файли: { $count }
library-missing-files-hint = Їхні файли було переміщено, перейменовано або видалено, або їхній диск не підключено
library-show-only-these = Показати лише ці
library-status-wait-search-import = Зачекайте, доки поточний пошук або імпорт завершиться
library-status-looking-for-missing = Пошук відсутніх файлів…
library-error-check-files = Не вдалося перевірити файли: { $technical-details }
library-error-no-file-found = Жодного файлу не знайдено знову: { $technical-details }
library-stop-search = Зупинити пошук
library-progress-of = { $done } з { $total }
library-status-search-result = { $state ->
    [stopped] Пошук зупинено
   *[finished] Пошук завершено
}: знайдено знову { $found ->
    [one] { $found } фотографію
    [few] { $found } фотографії
    [many] { $found } фотографій
   *[other] { $found } фотографію
}{ $companions-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $companions } JPEG до RAW-фотографій
}{ $missing-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $missing } все ще відсутні
}{ $failed-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $failed } не прочитано
}{ $details-kind ->
    [zero] { "" }
   *[nonzero] { ": " }{ $technical-details }
}
library-find-file-dialog-title = Знайти { $name }
library-search-folder-dialog-title = Шукати теку з відсутніми файлами

# Library RAW+JPEG pairs.
library-combine-pairs = Об’єднати RAW і JPEG
library-combine-pairs-hint = Вибрані RAW і JPEG або HEIC фотографії з однаковою назвою стають однією фотографією, якщо вони в одній теці або зняті в один час. Файли залишаються на місці
library-separate-pairs = Розділити RAW і JPEG
library-separate-pairs-hint = JPEG стає окремою фотографією з тими самими метаданими, але без редагувань
library-error-find-pairs = Не вдалося знайти пари RAW і JPEG: { $technical-details }
library-status-pairs-not-combined-copies = Не об’єднано, бо JPEG має віртуальні копії. Спочатку вилучіть їх
library-status-pairs-none-selected = Не вибрано RAW і JPEG фотографій з однаковою назвою
library-status-pairs-combined = RAW і JPEG об’єднано: { $count ->
    [one] { $count } фотографія
    [few] { $count } фотографії
    [many] { $count } фотографій
   *[other] { $count } фотографії
}
library-error-combine-pairs = Не вдалося об’єднати RAW і JPEG: { $technical-details }
library-pair-question-title = Об’єднати RAW і JPEG для { $count ->
    [one] { $count } фотографії
    [few] { $count } фотографій
    [many] { $count } фотографій
   *[other] { $count } фотографії
}?
library-pair-question-text = RAW і JPEG фотографії мають різні оцінки, мітки, позначки або тексти, або JPEG має редагування. Які з них ви хочете зберегти? Ключові слова та теки обох зберігаються.
action-combine = Об’єднати
library-pair-raw-choice = Ті, що в RAW-фотографії
library-pair-raw-hint = Редагування JPEG-фотографії видаляються. Це неможливо скасувати.
library-pair-jpeg-choice = Ті, що в JPEG-фотографії
library-pair-jpeg-hint = Якщо вона має редагування, вони замінюють ті, що в RAW-фотографії, які залишаються в історії. На RAW-фотографії вони можуть виглядати інакше.
library-error-separate-pairs = Не вдалося розділити RAW і JPEG: { $technical-details }
library-status-pairs-separated = RAW і JPEG розділено: { $count ->
    [one] { $count } фотографія
    [few] { $count } фотографії
    [many] { $count } фотографій
   *[other] { $count } фотографії
}{ $failed-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $failed } не вдалося
}{ $details-kind ->
    [zero] { "" }
   *[nonzero] { ": " }{ $technical-details }
}

# Library similar-photo search and review. { $state } is "stopped", "no-new",
# "none", or "found"; { $choice } is "skip", "replace", or "keep-both"; the
# *-kind and sep-* arguments are stable app-side keys.
library-status-looking-for-similar = Пошук схожих фотографій…
library-error-find-similar = Не вдалося знайти схожі фотографії: { $technical-details }
library-similar-photos-button = Схожі фотографії: { $count ->
    [one] { $count } група
    [few] { $count } групи
    [many] { $count } груп
   *[other] { $count } групи
}…
library-show-kept-button = Показати { $count ->
    [one] { $count } фотографію
    [few] { $count } фотографії
    [many] { $count } фотографій
   *[other] { $count } фотографію
} збережених раніше…
library-show-kept-hint = Вирішити знову щодо схожих фотографій, які ви хотіли зберегти
library-similar-stop-hint = Фотографії, які вже порівняно, не читаються знову наступного разу
library-similar-progress-hint = Пошук схожих фотографій
library-status-similar-found = { $state ->
    [stopped] Пошук схожих фотографій зупинено. Наступний продовжить звідти
    [no-new] Немає нових схожих фотографій серед { $count ->
        [one] { $count } фотографії
        [few] { $count } фотографій
        [many] { $count } фотографій
       *[other] { $count } фотографії
    }
    [none] Немає схожих фотографій серед { $count ->
        [one] { $count } фотографії
        [few] { $count } фотографій
        [many] { $count } фотографій
       *[other] { $count } фотографії
    }
   *[found] { $groups ->
        [one] { $groups } група
        [few] { $groups } групи
        [many] { $groups } груп
       *[other] { $groups } групи
    } схожих фотографій серед { $count ->
        [one] { $count } фотографії
        [few] { $count } фотографій
        [many] { $count } фотографій
       *[other] { $count } фотографії
    }
}{ $kept-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $kept } збережених раніше
}{ $left-out-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $left-out } не вдалося порівняти
}
library-similar-choice-name = { $choice ->
    [skip] Вилучити
    [replace] Замінити
   *[keep-both] Зберегти обидві
}
library-similar-choice-description = { $choice ->
    [skip] Зберегти лише фотографію ліворуч
    [replace] Файл правої фотографії, редагування лівої
   *[keep-both] Обидві залишаються і більше не знаходяться разом
}
library-similar-choice-key-hint = { $choice ->
    [skip] Фотографію праворуч буде вилучено з бібліотеки, коли ви застосуєте це.
    [replace] Ліва фотографія зберігає все, крім свого файлу. Запис праворуч вилучається зі своїми редагуваннями. Попередній файл залишається на диску.
   *[keep-both] Доки одна з них не отримає інший файл.
} Також клавіша { $number }
library-similar-choice-disabled-hint = RAW-файл і інший формат не можуть замінювати один одного, і те саме стосується фотографій, що складаються з RAW і JPEG файлу
library-similar-kept-before = Збережені раніше
library-similar-undecided = Не вирішено
library-similar-stays = Залишається
library-similar-similar = Схожа
library-similar-better-hint = Вона залишається замість фотографії ліворуч, а щодо тієї ви вирішите пізніше
library-similar-remove-rest = Вилучити решту
library-similar-remove-rest-hint = Вилучити всі фотографії цієї групи, щодо яких ви не вирішили. Нічого не станеться, доки ви не застосуєте свій вибір
library-similar-measuring = Порівняння різкості…
library-similar-undecided-count = Не вирішено: { $count }
library-similar-apply = Застосувати вибір
library-similar-apply-confirm = Застосувати вибір…
library-similar-apply-disabled-hint = Поки немає варіантів вибору. Невирішені фотографії залишаються
library-similar-decisions-summary = Вилучити: { $removed } · Замінити: { $replaced } · Зберегти: { $kept }
library-status-similar-applied = Схожі фотографії: { $replaced-kind ->
    [zero] { "" }
   *[nonzero] { $replaced } замінено
}{ $removed-kind ->
    [zero] { "" }
   *[nonzero] { $sep-removed ->
        [yes] { ", " }
       *[no] { "" }
    }{ $removed } вилучено
}{ $kept-kind ->
    [zero] { "" }
   *[nonzero] { $sep-kept ->
        [yes] { ", " }
       *[no] { "" }
    }{ $kept } збережено
}
library-similar-question-text = { $replaced-kind ->
    [zero] { "" }
   *[nonzero] { $replaced ->
        [one] { $replaced } фотографія
        [few] { $replaced } фотографії
        [many] { $replaced } фотографій
       *[other] { $replaced } фотографії
    } — буде використано інший файл, а редагування збережено.
}{ $removed-kind ->
    [zero] { "" }
   *[nonzero] { $sep-removed ->
        [yes] { " " }
       *[no] { "" }
    }{ $removed ->
        [one] { $removed } фотографію
        [few] { $removed } фотографії
        [many] { $removed } фотографій
       *[other] { $removed } фотографію
    } буде вилучено разом із віртуальними копіями, редагуваннями, оцінками та ключовими словами.
}{ $kept-kind ->
    [zero] { "" }
   *[nonzero] { $sep-kept ->
        [yes] { " " }
       *[no] { "" }
    }{ $kept ->
        [one] { $kept } фотографію
        [few] { $kept } фотографії
        [many] { $kept } фотографій
       *[other] { $kept } фотографію
    } буде збережено, і більше не знайдено як схожі.
}
library-similar-close-question = Закрити без застосування { $count ->
    [one] { $count } вибору
    [few] { $count } виборів
    [many] { $count } виборів
   *[other] { $count } вибору
}?
library-similar-close-text = Усі фотографії залишаються як є.
action-close = Закрити
library-similar-apply-question = Застосувати { $count ->
    [one] { $count } вибір
    [few] { $count } вибори
    [many] { $count } виборів
   *[other] { $count } вибір
}?
action-apply = Застосувати
library-similar-undo-hint = Ви можете скасувати це, доки не закриєте Lumenark.
library-similar-undo-hover-hint = Ви можете скасувати це, доки не закриєте Lumenark
library-similar-show-kept-button = Показати збережених раніше: { $count }…
library-similar-show-kept-hint = Шукати знову серед схожих фотографій, які ви хотіли зберегти
library-similar-keep-files = Зберегти вилучені файли на диску
library-similar-trash-files = Перемістити вилучені файли до кошика
library-similar-trash-warning = ⚠ Оригінали, супутні файли XMP і JPEG-файли RAW-фотографій залишають свої теки. Ви не можете це скасувати, і попередні зміни бібліотеки також буде неможливо скасувати після цього
library-status-similar-wait-loaded = Зачекайте, доки обидві фотографії завантажаться, потім спробуйте знову
library-error-similar-save-edits = Нічого не змінено, бо збереження редагувань не вдалося: { $technical-details }
library-similar-all-photos = Усі фотографії
library-similar-all-photos-hint = Назад до всіх фотографій (Esc)
library-similar-group-of = Група { $group } з { $groups }, { $count ->
    [one] { $count } фотографія
    [few] { $count } фотографії
    [many] { $count } фотографій
   *[other] { $count } фотографії
}
library-similar-identical = Файли ідентичні
library-similar-look-alike = Вони виглядають схоже. Це може бути копія або інша фотографія того самого об’єкта
library-similar-not-compared = Не порівняно: { $count ->
    [one] { $count } фотографія
    [few] { $count } фотографії
    [many] { $count } фотографій
   *[other] { $count } фотографії
}
library-similar-missing-files = Відсутні файли: { $count }
library-similar-not-read = Не прочитано
library-similar-apply-first = Спочатку застосуйте свій вибір
library-similar-video = Відео

# Library undo and redo. { $step } is the stable LibraryStepKind key; { $verb } and
# { $travel } are the stable keys "undo" or "redo".
library-undo = Скасувати
library-redo = Повторити
library-undo-hint = { $travel ->
    [undo] Скасувати
   *[redo] Повторити
}: { $step ->
    [add-to-folder] Додавання до теки
    [remove-from-folder] Вилучення з теки
    [create-folder] Створення теки
    [create-smart-folder] Створення розумної теки
    [create-project] Створення проєкту
    [project-settings] Налаштування проєкту
    [change-smart-folder] Зміна розумної теки
    [move-folder] Переміщення теки
    [rename-folder] Перейменування теки
    [delete-folder] Видалення теки
    [add-keyword] Додавання ключового слова
    [create-keyword] Створення ключового слова
    [remove-keyword] Вилучення ключового слова
    [rename-keyword] Перейменування ключового слова
    [move-keyword] Переміщення ключового слова
    [merge-keywords] Об’єднання ключових слів
    [delete-keyword] Видалення ключового слова
    [custom-field] Користувацьке поле
    [metadata-template] Шаблон метаданих
    [remove-from-library] Вилучення з бібліотеки
    [resolve-similar] Вирішення щодо схожих фотографій
    [rating] Оцінка
    [label] Мітка
    [flag] Позначка
    [title] Заголовок
    [caption] Підпис
    [creator] Творець
    [copyright] Авторське право
    [location] Місцезнаходження
    [creator-and-copyright] Творець і авторське право
    [capture-time] Час зйомки
    [capture-time-offset] Зсув часу зйомки
    [import] Імпорт
   *[reset-capture-time] Скидання часу зйомки
}
library-nothing-to-undo = { $travel ->
    [undo] Немає чого скасувати
   *[redo] Немає чого повторити
}
library-status-nothing-to-travel = { $travel ->
    [undo] Немає чого скасувати в бібліотеці
   *[redo] Немає чого повторити в бібліотеці
}
library-status-travel = { $verb ->
    [undo] Скасовано
   *[redo] Повторено
}: { $step ->
    [add-to-folder] Додавання до теки
    [remove-from-folder] Вилучення з теки
    [create-folder] Створення теки
    [create-smart-folder] Створення розумної теки
    [create-project] Створення проєкту
    [project-settings] Налаштування проєкту
    [change-smart-folder] Зміна розумної теки
    [move-folder] Переміщення теки
    [rename-folder] Перейменування теки
    [delete-folder] Видалення теки
    [add-keyword] Додавання ключового слова
    [create-keyword] Створення ключового слова
    [remove-keyword] Вилучення ключового слова
    [rename-keyword] Перейменування ключового слова
    [move-keyword] Переміщення ключового слова
    [merge-keywords] Об’єднання ключових слів
    [delete-keyword] Видалення ключового слова
    [custom-field] Користувацьке поле
    [metadata-template] Шаблон метаданих
    [remove-from-library] Вилучення з бібліотеки
    [resolve-similar] Вирішення щодо схожих фотографій
    [rating] Оцінка
    [label] Мітка
    [flag] Позначка
    [title] Заголовок
    [caption] Підпис
    [creator] Творець
    [copyright] Авторське право
    [location] Місцезнаходження
    [creator-and-copyright] Творець і авторське право
    [capture-time] Час зйомки
    [capture-time-offset] Зсув часу зйомки
    [import] Імпорт
   *[reset-capture-time] Скидання часу зйомки
}{ $count-kind ->
    [nodes] { "" }
    [nothing] { ", " }немає чого змінювати
   *[count] { ", " }{ $count ->
        [one] { $count } фотографія
        [few] { $count } фотографії
        [many] { $count } фотографій
       *[other] { $count } фотографії
    }
}

# Library removal and trash. Paths and reasons are raw values. { $note-kind } is
# "zero", "told", or "told-and-deleted".
library-undo-import-question = Скасувати імпорт { $count ->
    [one] { $count } фотографії
    [few] { $count } фотографій
    [many] { $count } фотографій
   *[other] { $count } фотографії
}?
library-undo-import-text = Їх буде вилучено з бібліотеки разом із усім, що ви змінили з часу імпорту. Їхні файли залишаються на диску, а фотографії, які бібліотека мала раніше, залишаються як є. Повторення повертає все, доки ви не зміните щось інше в бібліотеці або не закриєте Lumenark.{ $note-kind ->
    [zero] { "" }
    [told] { " " }Інших учасників спільного проєкту буде повідомлено, і їхні файли також залишаються.
   *[told-and-deleted] { " " }Інших учасників спільного проєкту буде повідомлено, і отримані ними файли потраплять до їхнього кошика.
}
library-undo-import-confirm = Скасувати імпорт
library-undo-import-decline = Зберегти фотографії
library-remove-question = Вилучити { $count ->
    [one] { $count } фотографію
    [few] { $count } фотографії
    [many] { $count } фотографій
   *[other] { $count } фотографію
} з бібліотеки?
library-remove-text = Їхні редагування, оцінки та ключові слова видаляються. Ви можете скасувати це, доки не закриєте Lumenark. Файли залишаються на диску. Щоб приховати фотографії лише тут, вилучіть їх натомість з теки.{ $note-kind ->
    [zero] { "" }
    [told] { " " }Інших учасників спільного проєкту буде повідомлено, і їхні файли також залишаються.
   *[told-and-deleted] { " " }Інших учасників спільного проєкту буде повідомлено, і отримані ними файли потраплять до їхнього кошика.
}
library-remove-confirm = Вилучити з бібліотеки
library-status-removed-from-library = Вилучено { $count ->
    [one] { $count } фотографію
    [few] { $count } фотографії
    [many] { $count } фотографій
   *[other] { $count } фотографію
} з бібліотеки
library-error-save-edits = Не вдалося зберегти редагування: { $technical-details }
library-trash-question = Перемістити { $count ->
    [one] { $count } фотографію
    [few] { $count } фотографії
    [many] { $count } фотографій
   *[other] { $count } фотографію
} до кошика?
library-trash-text = Оригінальні фотографії, наявні супутні файли XMP (обох конвенцій назв) і супутники RAW+JPEG з їхніми супутніми файлами буде переміщено до кошика ОС, а не стерто назавжди. Після успішного переміщення всіх файлів фотографії її записи каталогу, редагування, оцінки та ключові слова вилучаються. Спільні оригінали з невибраними віртуальними копіями пропускаються. Якщо активні імпорти, відстежувані теки, експорт, запис супутніх файлів або завантаження фотографій, Lumenark попросить зачекати й повторити. Lumenark не може скасувати цю дію та очищає історію скасування/повторення бібліотеки. Якщо файл не вдався, попередні файли вже можуть бути в кошику; звіт перелічує їх. Відновіть через ОС і імпортуйте знову{ $note-kind ->
    [zero] { "" }
    [told] { " " }Інших учасників спільного проєкту буде повідомлено, і їхні файли також залишаються.
   *[told-and-deleted] { " " }Інших учасників спільного проєкту буде повідомлено, і отримані ними файли потраплять до їхнього кошика.
}
action-move-to-trash = Перемістити до кошика
library-trash-warning = ⚠ Файли залишають свої поточні теки. Це окремо від вилучення лише з каталогу
library-error-trash-save-edits = Файли не переміщено, бо збереження редагувань не вдалося: { $technical-details }
library-error-files-not-moved-busy = Файли не переміщено: Дочекайтеся завершення імпорту, відстежуваних тек, експорту, запису супутніх файлів і завантаження фотографій, потім спробуйте знову
library-status-trash = { $removed-kind ->
    [zero] Жодну фотографію не вилучено з бібліотеки
   *[nonzero] Переміщено { $removed ->
        [one] { $removed } фотографію
        [few] { $removed } фотографії
        [many] { $removed } фотографій
       *[other] { $removed } фотографію
    } до кошика
}{ $failed-kind ->
    [zero] { " (" }{ $files } файлів{ ")" }
   *[nonzero] { "; " }{ $failed ->
        [one] { $failed } фотографія
        [few] { $failed } фотографії
        [many] { $failed } фотографій
       *[other] { $failed } фотографії
    } — помилка
}{ $details-kind ->
    [zero] { "" }
   *[nonzero] { ": " }{ $problem-kind ->
        [refresh-failed] Файли переміщено, але оновлення бібліотеки не вдалося: { $technical-details }
        [recheck-photo-failed] Не вдалося повторно перевірити фотографію перед обробкою: { $technical-details }
        [changed-before-processing] Каталог або файли змінилися перед обробкою. Її записи збережено; повторіть дію з кошиком
        [catalog-changed-during-move] Каталог змінився під час переміщення файлів. Її записи збережено; жодні інші файли не переміщено
        [recheck-catalog-failed] Не вдалося повторно перевірити каталог під час переміщення файлів: { $technical-details }. Її записи збережено; жодні інші файли не переміщено
        [move-failed] Не вдалося перемістити { $problem-path } до кошика: { $technical-details }
        [catalog-changed-retry] Каталог змінився під час переміщення файлів. Її записи збережено; повторіть дію з кошиком
        [catalog-remove-failed] Файли переміщено до кошика, але вилучення записів каталогу не вдалося: { $technical-details }
        [same-file-as-companion] Оригінал і його супутник — це той самий файл
        [compare-companion-failed] Не вдалося порівняти оригінал і його супутника: { $technical-details }
        [inspect-sidecars-failed] Не вдалося перевірити супутні файли для { $problem-path }: { $technical-details }
        [sidecar-cataloged-as-photo] Супутній файл { $problem-path } також каталогізовано як фотографію { $problem-other }
        [check-sidecar-cataloged-failed] Не вдалося перевірити, чи супутній файл { $problem-path } каталогізовано: { $technical-details }
        [check-sidecar-ownership-failed] Не вдалося перевірити власника супутнього файлу для { $problem-path }: { $technical-details }
        [sidecar-shared] Супутній файл { $problem-path } також використовується { $problem-other }; виберіть кожну фотографію, яка його використовує
        [file-shared] { $problem-path } також використовується { $problem-other } (ID каталогу { $problem-catalog-id }). Виберіть кожну віртуальну копію та посилання перед переміщенням до кошика
        [not-regular-file] { $problem-path } не є звичайним файлом
        [file-missing] { $problem-path } відсутній
        [file-inaccessible] До { $problem-path } немає доступу: { $technical-details }
        [check-shared-failed] Не вдалося перевірити, чи { $problem-path } є спільним: { $technical-details }
        [duplicate-path-in-plan] { $problem-path } має більше одного шляху в плані видалення; жоден файл не переміщено для постраждалих одиниць
        [same-file-check-failed] Не вдалося перевірити, чи { $problem-path } і { $problem-other } — той самий файл: { $technical-details }; жоден файл не переміщено для постраждалих одиниць
       *[raw] { $technical-details }
    }
}
library-trash-report-title = ⚠ Дія з кошиком потребує уваги
library-trash-report-text = Фотографії, що не вдалися, залишаються в бібліотеці. Уже переміщені файли є в кошику ОС, і Lumenark не може їх повернути
library-trash-failure = { $path }{ "\u000A" }Технічні подробиці: { $problem-kind ->
    [refresh-failed] Файли переміщено, але оновлення бібліотеки не вдалося: { $technical-details }
    [recheck-photo-failed] Не вдалося повторно перевірити фотографію перед обробкою: { $technical-details }
    [changed-before-processing] Каталог або файли змінилися перед обробкою. Її записи збережено; повторіть дію з кошиком
    [catalog-changed-during-move] Каталог змінився під час переміщення файлів. Її записи збережено; жодні інші файли не переміщено
    [recheck-catalog-failed] Не вдалося повторно перевірити каталог під час переміщення файлів: { $technical-details }. Її записи збережено; жодні інші файли не переміщено
    [move-failed] Не вдалося перемістити { $problem-path } до кошика: { $technical-details }
    [catalog-changed-retry] Каталог змінився під час переміщення файлів. Її записи збережено; повторіть дію з кошиком
    [catalog-remove-failed] Файли переміщено до кошика, але вилучення записів каталогу не вдалося: { $technical-details }
    [same-file-as-companion] Оригінал і його супутник — це той самий файл
    [compare-companion-failed] Не вдалося порівняти оригінал і його супутника: { $technical-details }
    [inspect-sidecars-failed] Не вдалося перевірити супутні файли для { $problem-path }: { $technical-details }
    [sidecar-cataloged-as-photo] Супутній файл { $problem-path } також каталогізовано як фотографію { $problem-other }
    [check-sidecar-cataloged-failed] Не вдалося перевірити, чи супутній файл { $problem-path } каталогізовано: { $technical-details }
    [check-sidecar-ownership-failed] Не вдалося перевірити власника супутнього файлу для { $problem-path }: { $technical-details }
    [sidecar-shared] Супутній файл { $problem-path } також використовується { $problem-other }; виберіть кожну фотографію, яка його використовує
    [file-shared] { $problem-path } також використовується { $problem-other } (ID каталогу { $problem-catalog-id }). Виберіть кожну віртуальну копію та посилання перед переміщенням до кошика
    [not-regular-file] { $problem-path } не є звичайним файлом
    [file-missing] { $problem-path } відсутній
    [file-inaccessible] До { $problem-path } немає доступу: { $technical-details }
    [check-shared-failed] Не вдалося перевірити, чи { $problem-path } є спільним: { $technical-details }
    [duplicate-path-in-plan] { $problem-path } має більше одного шляху в плані видалення; жоден файл не переміщено для постраждалих одиниць
    [same-file-check-failed] Не вдалося перевірити, чи { $problem-path } і { $problem-other } — той самий файл: { $technical-details }; жоден файл не переміщено для постраждалих одиниць
   *[raw] { $technical-details }
}{ $moved-kind ->
    [zero] { "" }
   *[nonzero] { "\u000A" }Уже переміщено до кошика:{ $moved }
}
library-trash-see-report = Переглянути звіт
# problem-kind is a stable TrashProblem key; problem-path, problem-other, and
# problem-catalog-id are raw payloads; technical-details is the raw OS or
# service diagnostic. The "Technical details: " prefix matches the previous
# TechnicalDetails wrapper used at the refresh-error display site.
trash-problem-text = Технічні подробиці: { $problem-kind ->
    [refresh-failed] Файли переміщено, але оновлення бібліотеки не вдалося: { $technical-details }
    [recheck-photo-failed] Не вдалося повторно перевірити фотографію перед обробкою: { $technical-details }
    [changed-before-processing] Каталог або файли змінилися перед обробкою. Її записи збережено; повторіть дію з кошиком
    [catalog-changed-during-move] Каталог змінився під час переміщення файлів. Її записи збережено; жодні інші файли не переміщено
    [recheck-catalog-failed] Не вдалося повторно перевірити каталог під час переміщення файлів: { $technical-details }. Її записи збережено; жодні інші файли не переміщено
    [move-failed] Не вдалося перемістити { $problem-path } до кошика: { $technical-details }
    [catalog-changed-retry] Каталог змінився під час переміщення файлів. Її записи збережено; повторіть дію з кошиком
    [catalog-remove-failed] Файли переміщено до кошика, але вилучення записів каталогу не вдалося: { $technical-details }
    [same-file-as-companion] Оригінал і його супутник — це той самий файл
    [compare-companion-failed] Не вдалося порівняти оригінал і його супутника: { $technical-details }
    [inspect-sidecars-failed] Не вдалося перевірити супутні файли для { $problem-path }: { $technical-details }
    [sidecar-cataloged-as-photo] Супутній файл { $problem-path } також каталогізовано як фотографію { $problem-other }
    [check-sidecar-cataloged-failed] Не вдалося перевірити, чи супутній файл { $problem-path } каталогізовано: { $technical-details }
    [check-sidecar-ownership-failed] Не вдалося перевірити власника супутнього файлу для { $problem-path }: { $technical-details }
    [sidecar-shared] Супутній файл { $problem-path } також використовується { $problem-other }; виберіть кожну фотографію, яка його використовує
    [file-shared] { $problem-path } також використовується { $problem-other } (ID каталогу { $problem-catalog-id }). Виберіть кожну віртуальну копію та посилання перед переміщенням до кошика
    [not-regular-file] { $problem-path } не є звичайним файлом
    [file-missing] { $problem-path } відсутній
    [file-inaccessible] До { $problem-path } немає доступу: { $technical-details }
    [check-shared-failed] Не вдалося перевірити, чи { $problem-path } є спільним: { $technical-details }
    [duplicate-path-in-plan] { $problem-path } має більше одного шляху в плані видалення; жоден файл не переміщено для постраждалих одиниць
    [same-file-check-failed] Не вдалося перевірити, чи { $problem-path } і { $problem-other } — той самий файл: { $technical-details }; жоден файл не переміщено для постраждалих одиниць
   *[raw] { $technical-details }
}

# Library sidecar writing and re-import. Paths, property names, values, and
# reasons are raw. The *-kind arguments are "zero" or "nonzero".
library-save-sidecars = Зберегти редагування та метадані в супутній файл
library-save-sidecars-hint = Створює або оновлює XMP-файл поруч із кожною фотографією. Інші програми можуть читати з нього оцінки, ключові слова, заголовки тощо. Редагування включені, але їх розуміє лише Lumenark
library-reimport-sidecars = Імпортувати метадані з супутнього файлу знову…
library-error-find-sidecar-changes = Не вдалося знайти зміни для супутніх файлів: { $technical-details }
library-error-write-sidecars = Не вдалося записати супутні файли: { $technical-details }
library-status-sidecars-not-written = { $count ->
    [one] { $count } супутній файл не записано, дивіться налаштування
    [few] { $count } супутні файли не записано, дивіться налаштування
    [many] { $count } супутніх файлів не записано, дивіться налаштування
   *[other] { $count } супутнього файлу не записано, дивіться налаштування
}{ $details-kind ->
    [zero] { "" }
   *[nonzero] { ": " }{ $technical-details }
}
library-status-sidecars-unread = { $count ->
    [one] { $count } супутній файл з іншими метаданими не перезаписано, дивіться налаштування
    [few] { $count } супутні файли з іншими метаданими не перезаписано, дивіться налаштування
    [many] { $count } супутніх файлів з іншими метаданими не перезаписано, дивіться налаштування
   *[other] { $count } супутнього файлу з іншими метаданими не перезаписано, дивіться налаштування
}
library-error-sidecars-save-edits = Супутні файли не збережено, бо збереження редагувань не вдалося: { $technical-details }
library-status-saving-sidecars = Збереження супутніх файлів…
library-error-save-sidecars = Не вдалося зберегти супутні файли: { $technical-details }
library-status-sidecars-saved = Супутні файли: { $saved } збережено{ $empty-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $empty } без чого зберігати
}{ $copies-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $copies } не збережено, бо віртуальні копії не мають супутнього файлу
}{ $unread-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $unread } з іншими метаданими не перезаписано
}{ $failed-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $failed } — помилка
}{ $details-kind ->
    [zero] { "" }
   *[nonzero] { ": " }{ $technical-details }
}
library-overwrite-question = Перезаписати супутні файли { $count ->
    [one] { $count } фотографії
    [few] { $count } фотографій
    [many] { $count } фотографій
   *[other] { $count } фотографії
}?
library-overwrite-text = Ці файли містять оцінки, ключові слова, заголовки або редагування, яких немає в бібліотеці. Ці стандартні значення можуть бути втрачені, якщо ви перезапишете файли. Щоб зберегти їх, спочатку скасуйте та імпортуйте метадані знову. Редагування інших програм залишаються у файлах. Невідомі або новіші коментарі все ще блокують перезапис; імпортуйте їх явно знову, щоб гілки можна було об’єднати.
action-overwrite = Перезаписати
library-error-overwrite-sidecars = Не вдалося перезаписати супутні файли: { $technical-details }
library-overwrite-sidecars-question = Перезаписати супутні файли?
library-overwrite-sidecars-text = Оцінки, ключові слова, заголовки та інші стандартні значення, що існують лише в цих файлах, можуть бути втрачені. Редагування інших програм залишаються у файлах. Невідомі або новіші коментарі все ще блокують перезапис і потребують явного повторного імпорту, щоб гілки можна було об’єднати.
library-reimport-question = Імпортувати метадані з супутніх файлів знову?
library-reimport-text = Стандартні метадані в бібліотеці, такі як оцінки та ключові слова, замінюються тими, що в супутніх файлах XMP. Це неможливо скасувати. Редагування замінюються лише якщо їх записав Lumenark, і залишаються в історії. Коментарі об’єднуються за стабільним ID і ревізією, а не замінюються; нечітні конверти коментарів повідомляються і не імпортуються частково.
action-reimport = Імпортувати знову
library-reimport-preview-question = Імпортувати знову { $count ->
    [one] { $count } фотографію
    [few] { $count } фотографії
    [many] { $count } фотографій
   *[other] { $count } фотографію
}?
library-reimport-preview-text = Стандартні та користувацькі метадані замінюються цим повторним імпортом. Коментарі об’єднуються за стабільним ID і ревізією, тому записи, унікальні для будь-якої сторони, зберігаються; нечітний конверт повідомляється без часткового імпорту його записів. Перегляньте сторонні відображення обробки та всі проблеми сумісності. Підтверджені сторонні відображення змінюють лише відповідні глобальні елементи керування; непов’язані редагування обробки та сторонній XMP зберігаються.
library-error-preview-reimport = Не вдалося переглянути повторний імпорт: { $technical-details }
library-error-reimport = Не вдалося імпортувати метадані знову: { $technical-details }
library-status-reimport = Метадані: { $replaced } імпортовано знову{ $without-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $without } без супутнього файлу
}{ $orphaned-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $orphaned } без редагувань, які належать вилученій копії
}{ $developed-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $developed } сторонніх відображень обробки
}{ $comments-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $comments } з неімпортованими коментарями
}{ $failed-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $failed } — помилка
}{ $details-kind ->
    [zero] { "" }
   *[nonzero] { ": " }{ $technical-details }
}
library-sidecar-native-graph = Рідний граф Lumenark має пріоритет над сторонніми налаштуваннями.
library-sidecar-custom-metadata = Користувацькі метадані
library-sidecar-custom-metadata-issue = { $field }: { $kind ->
    [invalid-envelope] Недійсний конверт користувацьких метаданих
    [unsupported-version] Непідтримувана версія користувацьких метаданих
    [invalid-definition] Недійсне визначення користувацького поля
    [unsupported-definition] Непідтримуване визначення користувацького поля
    [definition-conflict] Суперечливе визначення користувацького поля
    [duplicate-field] Повторюване користувацьке поле
   *[invalid-value] Недійсне значення користувацького поля
}
library-sidecar-comments-not-imported = Коментарі не імпортовано: { $reason }
library-sidecar-assumed-process = передбачуваний Process 2012
library-sidecar-unknown-process = невідомий
library-sidecar-mapping-summary = { $source } — відображення v{ $mapping-version }, процес { $process }. Відображення параметрів не гарантує ідентичності пікселів.
library-sidecar-not-read = Супутні файли не прочитано
library-sidecar-settings-text = Записувати супутні файли XMP поруч із фотографіями
library-sidecar-settings-hint = Інші програми можуть читати з них оцінки, ключові слова, заголовки тощо. Редагування включені, але їх розуміє лише Lumenark. Це також створює файли для фотографій, які вже є в бібліотеці.
library-sidecar-naming = Назви нових файлів
library-sidecar-naming-with-extension = photo.cr3.xmp (darktable, digiKam)
library-sidecar-naming-without-extension = photo.xmp (Lightroom, Capture One)
library-sidecar-writing = Запис супутніх файлів…
library-sidecar-missing-photos = { $count ->
    [one] { $count } фотографію не знайдено. Підключіть їхній диск, щоб записати супутні файли.
    [few] { $count } фотографії не знайдено. Підключіть їхній диск, щоб записати супутні файли.
    [many] { $count } фотографій не знайдено. Підключіть їхній диск, щоб записати супутні файли.
   *[other] { $count } фотографію не знайдено. Підключіть їхній диск, щоб записати супутні файли.
}
library-sidecar-not-written = Не записано
library-sidecar-unread-title = Містять метадані, яких немає в бібліотеці
library-sidecar-unread-hint = Щоб зберегти їх, виберіть фотографії в бібліотеці та імпортуйте їхні метадані знову.
action-try-again = Спробувати знову
library-sidecar-overwrite = Перезаписати…

# Library gallery feedback. Author and gallery names are user content.
library-feedback-new = Нові відгуки з галерей: { $count ->
    [one] { $count } фотографія
    [few] { $count } фотографії
    [many] { $count } фотографій
   *[other] { $count } фотографії
}
library-error-feedback-ask = Не вдалося запитати відгуки галерей: { $technical-details }
library-error-feedback-store = Не вдалося зберегти зміну: { $technical-details }
library-status-feedback-hidden = Відвідувачі більше її не бачать
library-status-feedback-shown = Відвідувачі знову її бачать
library-error-feedback-change-visible = Не вдалося змінити те, що бачать відвідувачі: { $technical-details }
library-error-feedback-change-visible-not-found = Не вдалося змінити те, що бачать відвідувачі: Хаб не зміг цього зробити: Хаб цього не знає
library-status-feedback-one-new = Один новий коментар або оцінка у ваших галереях
library-status-feedback-new = Нових коментарів або оцінок у ваших галереях: { $count }
library-error-feedback-store-gallery = Не вдалося зберегти відгук галереї: { $technical-details }
library-error-feedback-read = Не вдалося прочитати відгуки галерей: { $technical-details }
library-error-feedback-store-seen = Не вдалося зберегти те, що ви переглянули: { $technical-details }
library-status-feedback-busy = Lumenark запитує Хаб. Спробуйте знову за мить
library-status-feedback-connect-hub = Спочатку підключіться до Хаба в Налаштуваннях на сторінці Співпраця
library-feedback-from-galleries = З галерей
library-feedback-average = ★ { $average } від { $count } відвідувачів
action-use = Використати
library-feedback-use-hint = Поставте фотографії те саме самостійно
library-feedback-used-hint = Фотографія має те саме від вас
library-feedback-visitor = Відвідувач
library-feedback-author-hint = «{ $author }», відвідувач галереї «{ $gallery }», { $time }
library-feedback-new-badge = Нове
library-feedback-gallery = Галерея «{ $gallery }»
library-feedback-hidden = Приховано
action-show-again = Показати знову
library-feedback-show-again-hint = Усі відвідувачі галереї знову її бачать
action-hide = Приховати
library-feedback-hide-hint = Жоден відвідувач галереї більше її не бачить

# Library shared projects. Project, member, and author names are user content;
# { $problem } and { $reason } are raw service diagnostics. { $rights } is a
# stable app-side key; the *-kind arguments are stable app-side keys.
library-status-shared-no-access = Ви більше не маєте доступу до «{ $name }». Вона залишається на цьому комп’ютері, доки ви її не видалите
library-status-received-changes = Отримано зміни { $count ->
    [one] { $count } фотографії
    [few] { $count } фотографій
    [many] { $count } фотографій
   *[other] { $count } фотографії
} у «{ $name }»
library-status-removed-for-everyone = Хтось вилучив { $count ->
    [one] { $count } фотографію
    [few] { $count } фотографії
    [many] { $count } фотографій
   *[other] { $count } фотографію
} для всіх. Файли в кошику
library-error-read-shared-projects = Не вдалося прочитати спільні проєкти: { $technical-details }
library-error-shared-not-synced = Спільні проєкти не синхронізовано: { $technical-details }
library-shared-removed-by = { $by } вилучив(ла) цю фотографію зі спільного проєкту
library-shared-removed-note = Вона все ще на цьому комп’ютері. Те, що ви з нею робите, не надсилається іншим.
library-shared-removed-hint = Її спільні редагування, оцінки та описи було скинуто
library-shared-bring-back = Повернути редагування
library-shared-remove-here = Вилучити також тут…
library-shared-newer-edits = Хтось редагував цю фотографію новішою версією Lumenark. Оновіть Lumenark, щоб побачити її. Доки що ваші редагування залишаються на цьому комп’ютері.
library-error-bring-edits-back = Не вдалося повернути редагування: { $technical-details }
library-status-edits-back = Редагування повернуто. Ви можете скасувати їх в історії
library-shared-limits-view = Ви можете лише переглядати цю фотографію зі спільного проєкту. Щоб редагувати її, створіть віртуальну копію, яку інші не бачать, або попросіть власника проєкту про дозвіл.
library-shared-limits-comment = Ви можете коментувати цю фотографію зі спільного проєкту та оцінювати її. Щоб редагувати її, створіть віртуальну копію, яку інші не бачать, або попросіть власника проєкту про дозвіл.
library-note-for-others-delete =  Інших учасників спільного проєкту буде повідомлено, і отримані ними файли потраплять до їхнього кошика.
library-note-for-others-keep =  Інших учасників спільного проєкту буде повідомлено, і їхні файли також залишаються.
library-error-retry-sync = Не вдалося повторити спробу: { $technical-details }
library-sign-synced = Спільний, синхронізовано
library-sign-busy = Спільний, синхронізація
library-sign-off = Спільний, офлайн
library-sign-attention = Спільний, потребує уваги
library-sign-ended = Ви більше не маєте доступу до цього проєкту. Він залишається на цьому комп’ютері, доки ви його не видалите
library-sign-conflict-one = Ви і хтось інший змінили те саме значення. Натисніть, щоб вирішити
library-sign-conflicts = Ви та інші змінили ті самі значення: { $count }. Натисніть, щоб вирішити
library-sign-refused = { $count ->
    [one] Хаб не прийняв одну зміну
    [few] Хаб не прийняв { $count } зміни
    [many] Хаб не прийняв { $count } змін
   *[other] Хаб не прийняв { $count } зміни
}
library-sign-too-new = Хтось редагував фотографії новішою версією Lumenark. Оновіть її, щоб побачити їх
library-sign-hub-off = Хаб Lumenark вимкнено, або цей проєкт на іншому{ $waiting-kind ->
    [zero] { "" }
    [one] { ". Одна фотографія або тека чекає на надсилання" }
   *[many] { ". " }{ $waiting } фотографій або тек чекають на надсилання
}
library-sign-problem = { $problem }{ $waiting-kind ->
    [zero] { "" }
    [one] { ". Одна фотографія або тека чекає на надсилання" }
   *[many] { ". " }{ $waiting } фотографій або тек чекають на надсилання
}
library-sign-trash-problem = Хтось вилучив фотографії для всіх, але { $problem-kind ->
    [refresh-failed] Файли переміщено, але оновлення бібліотеки не вдалося: { $technical-details }
    [recheck-photo-failed] Не вдалося повторно перевірити фотографію перед обробкою: { $technical-details }
    [changed-before-processing] Каталог або файли змінилися перед обробкою. Її записи збережено; повторіть дію з кошиком
    [catalog-changed-during-move] Каталог змінився під час переміщення файлів. Її записи збережено; жодні інші файли не переміщено
    [recheck-catalog-failed] Не вдалося повторно перевірити каталог під час переміщення файлів: { $technical-details }. Її записи збережено; жодні інші файли не переміщено
    [move-failed] Не вдалося перемістити { $problem-path } до кошика: { $technical-details }
    [catalog-changed-retry] Каталог змінився під час переміщення файлів. Її записи збережено; повторіть дію з кошиком
    [catalog-remove-failed] Файли переміщено до кошика, але вилучення записів каталогу не вдалося: { $technical-details }
    [same-file-as-companion] Оригінал і його супутник — це той самий файл
    [compare-companion-failed] Не вдалося порівняти оригінал і його супутника: { $technical-details }
    [inspect-sidecars-failed] Не вдалося перевірити супутні файли для { $problem-path }: { $technical-details }
    [sidecar-cataloged-as-photo] Супутній файл { $problem-path } також каталогізовано як фотографію { $problem-other }
    [check-sidecar-cataloged-failed] Не вдалося перевірити, чи супутній файл { $problem-path } каталогізовано: { $technical-details }
    [check-sidecar-ownership-failed] Не вдалося перевірити власника супутнього файлу для { $problem-path }: { $technical-details }
    [sidecar-shared] Супутній файл { $problem-path } також використовується { $problem-other }; виберіть кожну фотографію, яка його використовує
    [file-shared] { $problem-path } також використовується { $problem-other } (ID каталогу { $problem-catalog-id }). Виберіть кожну віртуальну копію та посилання перед переміщенням до кошика
    [not-regular-file] { $problem-path } не є звичайним файлом
    [file-missing] { $problem-path } відсутній
    [file-inaccessible] До { $problem-path } немає доступу: { $technical-details }
    [check-shared-failed] Не вдалося перевірити, чи { $problem-path } є спільним: { $technical-details }
    [duplicate-path-in-plan] { $problem-path } має більше одного шляху в плані видалення; жоден файл не переміщено для постраждалих одиниць
    [same-file-check-failed] Не вдалося перевірити, чи { $problem-path } і { $problem-other } — той самий файл: { $technical-details }; жоден файл не переміщено для постраждалих одиниць
   *[raw] { $technical-details }
}
library-sign-waiting-files = Спільний. Очікування файлів { $count ->
    [one] { $count } фотографії
    [few] { $count } фотографій
    [many] { $count } фотографій
   *[other] { $count } фотографії
} з іншого комп’ютера
library-sign-synced-time = Спільний. Усе синхронізовано{ $time-kind ->
    [zero] { "" }
   *[nonzero] { ", останнє о " }{ $time }
}
library-sign-syncing = Спільний. Синхронізація{ $waiting-kind ->
    [zero] { "" }
    [one] { ". Одна фотографія або тека чекає на надсилання" }
   *[many] { ". " }{ $waiting } фотографій або тек чекають на надсилання
}

# Library awaited-photo previews.
library-awaited-video-short = Немає на цьому комп’ютері
library-awaited-video-long = Це відео на іншому комп’ютері. У цьому проєкті спільні лише попередні перегляди фотографій
library-awaited-no-file-short = Файлу ще немає тут
library-awaited-no-file-long = Файл на іншому комп’ютері. Він надійде, коли там буде відкрито Lumenark
library-awaited-outdated-short = Очікування нового попереднього перегляду
library-awaited-outdated-long = Хтось редагував цю фотографію після створення попереднього перегляду. Новий надійде, коли Lumenark буде відкрито на комп’ютері з оригіналом
library-awaited-preview-short = Попередній перегляд
library-awaited-preview-original-long = Оригінал уже в дорозі. Ви зможете редагувати фотографію, коли він буде тут
library-awaited-preview-only-long = У цьому проєкті спільні лише попередні перегляди. Ви можете оцінювати та описувати фотографію, але не редагувати її

# Library shared-projects window. { $rights } and { $field } are stable
# app-side keys.
library-rights-name = { $rights ->
    [owner] Ваш
    [edit] Ви можете редагувати
    [comment-and-rate] Ви можете коментувати й оцінювати
   *[view] Ви можете переглядати
}
library-connect-hub = Спочатку підключіться до Хаба в Налаштуваннях на сторінці Співпраця
library-connect-hub-page = Спочатку підключіться до Хаба в Налаштуваннях на сторінці Співпраця.
library-shared-projects-title = Спільні проєкти
library-shared-on-this-computer = На цьому комп’ютері
library-shared-none-can-share = Немає. Щоб надати спільний доступ до проєкту, виберіть «Надати спільний доступ…» у його меню.
library-shared-none-cannot-share = Немає. Щоб взяти участь у проєкті, введіть код запрошення.
library-waiting-for-hub = Очікування Хаба…
library-shared-too-large = { $count ->
    [one] { $count } фотографію
    [few] { $count } фотографії
    [many] { $count } фотографій
   *[other] { $count } фотографію
} не можна надіслати, бо Хаб не приймає файлів такого розміру
library-shared-show-photos = Показати фотографії
library-shared-decide = Вирішити…
library-shared-delete-received = Видалити отримані файли…
library-shared-keep-normal = Зберегти як звичайний проєкт…
library-shared-keep-only-here = Зберегти лише тут
library-shared-keep-only-here-hint = Не надсилати зміни, які Хаб не прийняв. Інші їх не бачать
library-shared-only-in-hub = Лише в Хабі
library-shared-none-other = Немає. Проєкти, до яких ви надаєте спільний доступ або приєднуєтеся на іншому комп’ютері, з’являються тут.
library-shared-add-to-computer = Додати до цього комп’ютера
library-shared-join-with-code = Приєднатися за кодом
library-shared-code-hint = Код запрошення
library-shared-join = Приєднатися
library-share-question = Надати спільний доступ до «{ $name }»?
library-share-question-text = { $count ->
    [one] { $count } фотографія
    [few] { $count } фотографії
    [many] { $count } фотографій
   *[other] { $count } фотографії
} з їхніми редагуваннями, оцінками, ключовими словами, описами, місцезнаходженнями та коментарями надсилаються до { $server }, і пізніші зміни також. Хто керує цим Хабом, може їх бачити.
library-share-send-originals = Надіслати оригінальні файли
library-share-originals-hint = Інші можуть редагувати фотографії та одразу бачити всі редагування.
library-share-previews-hint = Інші отримують лише менші зображення, які можуть оцінювати та описувати.
library-share-files-hint = Файли надсилаються, поки Lumenark відкрито на цьому комп’ютері.
action-share = Надати спільний доступ
library-stop-sharing-question = Зупинити спільний доступ?
library-stop-sharing-text = Він стає звичайним проєктом на цьому комп’ютері з усіма фотографіями та редагуваннями. Зміни, які ще не надіслано, залишаються лише тут.{ $without-kind ->
    [zero] { "" }
   *[nonzero] { "\u000A\u000A" }Оригіналів { $without ->
        [one] { $without } фотографії
        [few] { $without } фотографій
        [many] { $without } фотографій
       *[other] { $without } фотографії
    } немає на цьому комп’ютері. Вони більше не надійдуть, і після цього не буде їхнього попереднього перегляду.
}
library-stop-sharing-accept = Зупинити спільний доступ
library-stop-for-everybody = Для всіх
library-stop-for-everybody-hint = Інші зберігають те, що мають, але більше не отримують змін.
library-leave-question = Вийти з проєкту?
library-leave-text = Ви більше не отримуєте змін на жодному зі своїх комп’ютерів. Власник може запросити вас знову. Ваші зміни, які ще не надіслано, залишаються лише тут.
action-leave = Вийти
library-leave-delete-received = Видалити те, що я отримав(ла)
library-leave-delete-hint = Файли інших потрапляють до кошика, і їхні фотографії та ваші редагування їх вилучаються з бібліотеки. Ви не можете це скасувати в Lumenark. Фотографії, які ви додали, залишаються.
library-leave-keep-hint = Він стає звичайним проєктом на цьому комп’ютері з усіма фотографіями та редагуваннями.
library-delete-received-question = Видалити отримані файли?
library-delete-received-text = Файли { $count ->
    [one] { $count } фотографії
    [few] { $count } фотографій
    [many] { $count } фотографій
   *[other] { $count } фотографії
} від інших потрапляють до кошика. Фотографії та ваші редагування їх вилучаються з бібліотеки. Ви не можете це скасувати в Lumenark. Фотографії, які ви додали, залишаються.
library-keep-normal-question = Зберегти його як звичайний проєкт?
library-keep-normal-text = Усі фотографії та редагування залишаються. Він більше не пов’язаний зі спільним проєктом.
action-keep = Зберегти
library-status-project-shared = «{ $name }» є спільним
library-error-share-project = Не вдалося надати спільний доступ до проєкту: { $technical-details }
library-status-project-not-shared = Проєкт більше не є спільним на цьому комп’ютері
library-error-stop-sharing = Не вдалося зупинити спільний доступ: { $technical-details }
library-status-project-already-here = Цей проєкт уже є на цьому комп’ютері
library-status-receiving-project = Отримання «{ $name }»
library-error-add-project = Не вдалося додати проєкт: { $technical-details }
library-error-leave-project = Не вдалося вийти з проєкту: { $technical-details }
library-status-moving-received-files = Переміщення отриманих файлів до кошика…
library-error-delete-received-files = Не вдалося видалити отримані файли: { $technical-details }
library-error-received-not-deleted = { $count ->
    [one] { $count } фотографію
    [few] { $count } фотографії
    [many] { $count } фотографій
   *[other] { $count } фотографію
} не вдалося видалити, і вони залишаються в бібліотеці: { $problem-kind ->
    [refresh-failed] Файли переміщено, але оновлення бібліотеки не вдалося: { $technical-details }
    [recheck-photo-failed] Не вдалося повторно перевірити фотографію перед обробкою: { $technical-details }
    [changed-before-processing] Каталог або файли змінилися перед обробкою. Її записи збережено; повторіть дію з кошиком
    [catalog-changed-during-move] Каталог змінився під час переміщення файлів. Її записи збережено; жодні інші файли не переміщено
    [recheck-catalog-failed] Не вдалося повторно перевірити каталог під час переміщення файлів: { $technical-details }. Її записи збережено; жодні інші файли не переміщено
    [move-failed] Не вдалося перемістити { $problem-path } до кошика: { $technical-details }
    [catalog-changed-retry] Каталог змінився під час переміщення файлів. Її записи збережено; повторіть дію з кошиком
    [catalog-remove-failed] Файли переміщено до кошика, але вилучення записів каталогу не вдалося: { $technical-details }
    [same-file-as-companion] Оригінал і його супутник — це той самий файл
    [compare-companion-failed] Не вдалося порівняти оригінал і його супутника: { $technical-details }
    [inspect-sidecars-failed] Не вдалося перевірити супутні файли для { $problem-path }: { $technical-details }
    [sidecar-cataloged-as-photo] Супутній файл { $problem-path } також каталогізовано як фотографію { $problem-other }
    [check-sidecar-cataloged-failed] Не вдалося перевірити, чи супутній файл { $problem-path } каталогізовано: { $technical-details }
    [check-sidecar-ownership-failed] Не вдалося перевірити власника супутнього файлу для { $problem-path }: { $technical-details }
    [sidecar-shared] Супутній файл { $problem-path } також використовується { $problem-other }; виберіть кожну фотографію, яка його використовує
    [file-shared] { $problem-path } також використовується { $problem-other } (ID каталогу { $problem-catalog-id }). Виберіть кожну віртуальну копію та посилання перед переміщенням до кошика
    [not-regular-file] { $problem-path } не є звичайним файлом
    [file-missing] { $problem-path } відсутній
    [file-inaccessible] До { $problem-path } немає доступу: { $technical-details }
    [check-shared-failed] Не вдалося перевірити, чи { $problem-path } є спільним: { $technical-details }
    [duplicate-path-in-plan] { $problem-path } має більше одного шляху в плані видалення; жоден файл не переміщено для постраждалих одиниць
    [same-file-check-failed] Не вдалося перевірити, чи { $problem-path } і { $problem-other } — той самий файл: { $technical-details }; жоден файл не переміщено для постраждалих одиниць
   *[raw] { $technical-details }
}
library-status-removed-others = Вилучено { $count ->
    [one] { $count } фотографію
    [few] { $count } фотографії
    [many] { $count } фотографій
   *[other] { $count } фотографію
} інших з цього комп’ютера
library-status-changes-stay-here = Ці зміни залишаються лише на цьому комп’ютері
library-error-keep-changes = Не вдалося зберегти зміни: { $technical-details }
library-error-store-project-settings = Не вдалося зберегти налаштування проєкту: { $technical-details }
library-member-rights = { $rights ->
    [view] Перегляд
    [comment-and-rate] Коментування й оцінювання
    [edit] Редагування
   *[owner] Власник
}
library-member-rights-hint = { $rights ->
    [view] Вони бачать фотографії з усіма редагуваннями та отримують файли.
    [comment-and-rate] Вони також можуть писати коментарі, ставити зірки та встановлювати кольорові мітки.
   *[edit] Вони можуть змінювати все, а також додавати й вилучати фотографії.
}
library-members-owner-only = Лише власник проєкту може запрошувати та вилучати людей.
library-members-delete-files = Видалити файли для всіх
library-members-delete-files-hint = Якщо хтось вилучає фотографію з проєкту, файл, який отримали інші, потрапляє до їхнього кошика. Файли, які вони додали самі, завжди залишаються, і так само фотографії зі змінами, які ще не надіслано. Без цього отримані файли ніколи не видаляються.
library-members-header = Учасники
action-refresh = Оновити
library-members-nobody = Ніхто інший не має доступу.
library-members-since = з { $date }
library-members-remove = Вилучити…
library-members-invite = Запросити когось
library-members-no-permissions = Ця версія Хаба не має дозволів, тому кожен, кого ви запросите, може змінювати все. Оновіть Хаб, щоб вибрати, що вони можуть робити.
library-members-they-can = Вони можуть
library-members-create-code = Створити код
library-members-invitation-text = Для однієї особи з дозволом «{ $rights }». Він діє ще { $minutes } хвилин.
library-members-invitation-hint = Їм також потрібна адреса Хаба. Вони вводять обидва в Налаштуваннях на сторінці Співпраця, або лише код у «Спільних проєктах», якщо вже використовують цей Хаб.
library-members-title = Люди в «{ $name }»
library-members-remove-question = Вилучити { $name } з проєкту?
library-members-remove-text = Вони більше не отримують змін на жодному зі своїх комп’ютерів. Файли та редагування, які вони вже отримали, залишаються в них, і ніхто не може їх забрати.
library-conflict-field = { $field ->
    [edits] Редагування
    [rating] Оцінка
    [color] Кольорова мітка
    [flag] Позначка
    [title] Заголовок
    [caption] Підпис
    [creator] Творець
    [copyright] Авторське право
    [location] Місцезнаходження
    [capture-time] Час зйомки
    [custom] Користувацьке поле
    [name] Назва
   *[value] Значення
}
library-conflict-value-none = Немає
library-conflict-value-rating = { $value } з 5 зірок
library-conflict-value-rejected = Відхилено
library-conflict-value-picked = Вибрано
library-conflict-value-removed = Вилучено
library-conflicts-title = Змінено вами та іншими
library-conflicts-text = Ви та хтось інший змінили ці значення одночасно. Ваші фотографії зберігають ваші значення, доки ви не вирішите, а інші зберігають свої.
library-conflicts-keep-mine = Зберегти всі мої…
library-conflicts-use-theirs = Використати всі їхні…
library-conflicts-field-of = { $field } — { $name }
library-conflicts-you = Ви
library-conflicts-keep-mine-button = Зберегти мої
library-conflicts-use-theirs-button = Використати їхні
library-conflicts-use-all-question = Використати значення інших: { $count }?
library-conflicts-keep-all-question = Зберегти ваші значення: { $count }?
library-conflicts-use-all-text = Ваші замінюються. Ваші редагування залишаються в історії фотографій, але ваші оцінки, мітки та описи не можна повернути.
library-conflicts-keep-all-text = Вони замінюють значення інших на всіх комп’ютерах. Редагування залишаються в історії фотографій.
library-conflicts-use-for-all = Використати для всіх
library-error-read-conflicts = Не вдалося прочитати те, щодо чого ви маєте вирішити: { $technical-details }
library-error-store-decision = Не вдалося зберегти ваше рішення: { $technical-details }

# Import progress, reports, views, and history merged from the parent branch.
import-summary = { $state ->
    [pending] Імпорт не розпочато
    [running] Імпорт виконується
    [interrupted] Імпорт перервано
    [failed] Імпорт не вдався
    [cancelled] Імпорт зупинено
   *[completed] Імпорт завершено
}: додано { $added }{ $combined-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $combined } JPEG об’єднано з RAW
}{ $duplicates-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $duplicates } вже в бібліотеці
}{ $found-again-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $found-again } знайдено знову
}{ $replaced-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $replaced } замінено
}{ $with-sidecar-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $with-sidecar } з супутнім файлом XMP
}{ $unsupported-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $unsupported } в інших форматах пропущено
}{ $failed-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $failed } — помилка
}{ $not-removed-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $not-removed } не вилучено з джерела
}{ $developed-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $developed } зі сторонніми відображеннями обробки
}{ $left-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $left } залишено
}

import-report-title = Звіт імпорту

import-report-not-imported = Не імпортовано

import-report-not-removed = Імпортовано, але все ще на камері або картці

import-report-failed-sidecars = Імпортовано без їхнього супутнього файлу XMP

import-report-comment-issues = Імпортовано без коментарів (стандартні метадані збережено)

import-report-foreign-edits-title = Знайдено редагування інших програм

import-report-foreign-edits-description = Підтримувані глобальні поля імпортуються, коли можливо. Сторонній XMP залишається у файлах.

import-report-foreign-edit-count = { $name }: { $count ->
    [one] { $count } фотографія
    [few] { $count } фотографії
    [many] { $count } фотографій
   *[other] { $count } фотографії
}

import-report-develop-title = Сумісність сторонньої обробки

import-report-develop-summary = { $image } — { $source } (відображення v{ $mapping-version }, процес { $process-kind ->
    [version] { $process }
    [assumed-2012] передбачуваний Process 2012
   *[unknown] невідомий
})

import-report-develop-counts = { $mapped } відображено, { $changed } змінено; { $applied ->
    [applied] застосовано
   *[not-applied] не застосовано
}

status-importing-photos = Імпорт фотографій…

status-import-stopping = Зупинення…

import-action-stop = Зупинити імпорт
import-stop-question = Зупинити цей імпорт?
import-stop-text = Виконано { $done } з { $total } файлів. Фотографії, які вже імпортовано, залишаються в бібліотеці, і ви можете продовжити з іншими пізніше. Імпорт триває, доки ви не вирішите.
import-stop-decline = Продовжити імпорт

import-progress = { $done } з { $total }

import-job-problem = { $state ->
    [pending] Імпорт не розпочато
    [running] Імпорт виконується
    [interrupted] Імпорт перервано
    [failed] Імпорт не вдався
    [cancelled] Імпорт зупинено
   *[completed] Імпорт завершено
}: { $technical-details }

error-import-not-finished = Імпорт не завершено: { $technical-details }

error-import-history-read = Не вдалося прочитати останні імпорти: { $technical-details }

error-import-history = Не вдалося оновити історію імпорту: { $technical-details }

import-interrupted = Імпорт було перервано

import-left-to-import = Залишилося імпортувати: { $count ->
    [one] { $count } фотографія
    [few] { $count } фотографії
    [many] { $count } фотографій
   *[other] { $count } фотографії
}

import-action-show = Показати

import-action-continue = Продовжити

import-action-continue-import = Продовжити імпорт

import-continue-hint = Імпортувати решту з тим самим вибором

import-interrupted-count = { $count ->
    [one] { $count } імпорт було перервано
    [few] { $count } імпорти було перервано
    [many] { $count } імпортів було перервано
   *[other] { $count } імпорту було перервано
}

import-history-title = Історія імпорту

import-history-preserved = Фотографії залишаються в бібліотеці, якщо ви вилучаєте імпорт зі цього списку.

import-history-empty = Поки немає імпортів

import-history-running = Імпорт зараз. Рядок стану показує прогрес

import-history-unreadable = Ці неможливо прочитати

import-action-retry-failed = Спробувати невдалі файли знову

import-retry-hint = Імпортувати невдалі файли знову, наприклад після звільнення місця на диску

import-action-show-report = Показати звіт

import-report-hint = Перелічити файли з проблемами

import-action-remove = Вилучити

import-remove-hint = Забути цей імпорт. Фотографії залишаються в бібліотеці

import-wait-finished = Зачекайте, доки поточний імпорт завершиться

import-none = Немає

import-button = Імпорт { $files-kind ->
    [photos] { $photos ->
        [one] { $photos } фотографію
        [few] { $photos } фотографії
        [many] { $photos } фотографій
       *[other] { $photos } фотографію
    }
    [videos] { $videos ->
        [one] { $videos } відео
        [few] { $videos } відео
        [many] { $videos } відео
       *[other] { $videos } відео
    }
   *[both] { $photos ->
        [one] { $photos } фотографію
        [few] { $photos } фотографії
        [many] { $photos } фотографій
       *[other] { $photos } фотографію
    } і { $videos ->
        [one] { $videos } відео
        [few] { $videos } відео
        [many] { $videos } відео
       *[other] { $videos } відео
    }
}{ $skipped-kind ->
    [zero] { "" }
   *[nonzero] { ", " }пропустити { $skipped }
}

import-folder-in-library = Тека в бібліотеці

import-create-folder-inside = Створити в ній нову теку

import-create-folder = Створити нову теку

import-folder-name-hint = Назва теки

import-missing-select-photos = Спочатку виберіть фотографії для імпорту

import-missing-destination = Спочатку виберіть теку для фотографій

import-missing-folder-name = Спочатку введіть назву нової теки

import-from = З

import-folder-with-photos = Тека з фотографіями

import-memory-card = Карта пам’яті: { $name }

import-camera = Камера: { $name }

import-looking-for-devices = Пошук камер і карт пам’яті…

import-no-devices = Жодна камера або карта пам’яті не підключена.

import-search-again = Шукати знову

import-include-subfolders = Включити підтеки

import-create-source-folders = Створити теки джерела

import-only-new-photos = Лише нові фотографії

import-only-show-new-photos = Показувати лише нові фотографії

import-all-formats = Усі формати

import-select-all = Вибрати все

import-select-none = Не вибирати

import-photo-size-hint = Розмір фотографій

import-compare-library = Порівняти { $count ->
    [one] { $count } фотографію
    [few] { $count } фотографії
    [many] { $count } фотографій
   *[other] { $count } фотографію
} з бібліотекою…

import-compare-library-hint = Бібліотека може вже мати ці фотографії. Виберіть, чи пропустити їх, замінити фотографію в бібліотеці або зберегти обидві

import-filter-shown = Показано { $shown } з { $all }, вибрано { $selected }

import-comparing-library = Порівняння з бібліотекою: { $checked } з { $all }

import-looking-similar = Пошук схожих фотографій: залишилося { $count }

import-library-not-compared = { $count ->
    [one] { $count } фотографія
    [few] { $count } фотографії
    [many] { $count } фотографій
   *[other] { $count } фотографії
} бібліотеки ще не порівняно

import-unsupported-count = В інших форматах: { $count }

import-exports-left-out = Теки з експортом, не показані: { $count }

import-exports-left-out-hint = Експорт проєктів — це не фотографії для імпорту. Виберіть таку теку саму, щоб імпортувати їх.

import-unreadable-folders = Теки, які не вдалося прочитати: { $count }

import-not-read = Не прочитано

import-looking-for-photos = Пошук фотографій…

import-choose-source = Виберіть камеру або теку з фотографіями.

import-no-photos = Тут немає фотографій.

import-no-filter-match = Жодна фотографія не відповідає фільтру.

import-compare-with-library = Порівняти з бібліотекою

import-compare-with-similar-new = Порівняти зі схожими новими фотографіями

import-compare-with-similar-new-ellipsis = Порівняти зі схожими новими фотографіями…

import-compare-with-library-ellipsis = Порівняти з бібліотекою…

import-choose = Вибрати…

import-combine-raw-jpeg = Об’єднати RAW і JPEG

import-combine-raw-jpeg-hint = RAW і JPEG або HEIC файл з однаковою назвою в одній теці стають однією фотографією. Lumenark редагує RAW-файл і зберігає інший разом із ним

import-include-videos = Включити відео

import-include-videos-hint = Відео отримують оцінки, ключові слова та теки, як фотографії. Вони відкриваються в типовому програвачі системи

import-look-for-similar = Шукати схожі фотографії

import-look-for-similar-hint = Порівнює вигляд нових фотографій з тими, що в бібліотеці, наприклад щоб знайти менші копії. Це читає кожну фотографію повністю, тому триває довше. Схожі фотографії імпортуються, якщо ви не вирішите інакше

import-similar-library-hint = Схожі фотографії знаходяться лише якщо бібліотеку вже порівняно. Використайте для цього «Знайти схожі фотографії…» у Бібліотеці

import-similar-disabled-camera = Не для камер, бо їхні попередні перегляди занадто малі

import-leave-files = Залишити їх на місці

import-camera-copy-disabled-hint = Фотографії на камері або карті пам’яті потрібно копіювати, бо вона не завжди буде підключена

import-copy-to-folder = Копіювати їх до теки

import-source-stays = Джерело залишається як є

import-move-to-folder = Перемістити їх до теки

import-move-hint = Кожна фотографія видаляється з джерела після перевірки її копії

import-destination-folder = Тека для фотографій

import-by-date = Використовувати підтеки для року, місяця та дня

import-back-to-library-hint = Назад до бібліотеки (Esc)

import-folder-missing = Ця тека не існує: { $path }

import-project-folder = У теці на диску проєкту

import-project-folder-hint = Пропонується, бо фотографії для цього проєкту. Файли, які вже є в його теці, залишаються на місці. Інший вибір враховується лише цього разу.

import-new-photos = Нові фотографії

import-preset = Пресет

import-edits = Редагування

import-keywords = Ключові слова

import-keywords-example-hint = Клієнт X, Місця/Італія

import-keywords-separator-hint = Розділені комами. / поміщає ключове слово в інше

import-metadata = Метадані

import-template-deleted = Шаблон, який було видалено

import-custom-template-hint = Заповнює користувацькі поля, для яких фотографії не мають значення

import-same-as-previous = Як у попередньої фотографії

import-previous-edits-hint = Її налаштування, без шарів, ретуші та кадрування

import-no-develop-presets = Збережіть пресети в Обробці, щоб вибрати їх тут

import-only-watched-folder = Лише для відстежуваної теки

import-delete = Видалити

import-delete-preset-hint = Бібліотека не змінюється

import-save-ellipsis = Зберегти…

import-save-preset-hint = Зберегти вибір нижче, щоб використати його знову

import-preset-name-hint = Назва пресету

import-action-save = Зберегти

import-action-replace = Замінити

import-save-presets-error = Не вдалося зберегти пресети: { $technical-details }

import-edits-as-imported = Як імпортується

import-edits-from-library = Ті, що в фотографії в бібліотеці

import-choice-name = { $choice ->
    [skip] Пропустити
    [replace] Замінити
    [keep-both] Зберегти обидві
   *[undecided] Не вирішено
}

import-choice-description = { $choice ->
    [skip] Зберегти лише фотографію в бібліотеці
    [replace] Використати новий файл з редагуваннями та оцінкою бібліотеки
   *[keep-both] Імпортувати новий файл як іншу фотографію
}

import-badge = { $kind ->
    [replaces] Замінює
    [keep-both] Зберегти обидві
    [keep] Зберегти
    [in-library] У бібліотеці
    [same-shot] Той самий кадр у бібліотеці
    [similar-in-library] Схожа в бібліотеці
    [similar-new] Схожа нова фотографія
    [sharpest] Різкіша
    [stays] Залишається
   *[similar] Схожа
}

import-review-title = { $side ->
    [new-file] Новий файл
    [in-library] У бібліотеці
    [stays] Залишається
   *[similar] Схожа
}

import-facts-label = { $field ->
    [name] Назва
    [pixels] Пікселі
    [file-size] Розмір файлу
    [taken] Знято
    [folder] Тека
   *[edits] Редагування
}

import-edits-text = { $state ->
    [edited] Редаговано
   *[not-edited] Не редаговано
}{ $rating-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $rating }
}{ $variant-kind ->
    [zero] { "" }
   *[nonzero] { ", " }віртуальна копія { $variant }
}

import-loading = Завантаження…

import-only-small-preview = Лише малий попередній перегляд, доки її не імпортовано

import-all-photos = Усі фотографії

import-back-to-all-photos-hint = Назад до всіх фотографій (Esc)

import-previous-photo-hint = Попередня фотографія (клавіша стрілки вліво)

import-next-photo-hint = Наступна фотографія (клавіша стрілки вправо)

import-review-similar-look = Виглядає схоже. Це може бути копія або інша фотографія того самого об’єкта

import-review-same-shot = Те саме ім’я й час, але інший файл

import-review-camera-same = Те саме ім’я, розмір і час

import-review-identical = Файли ідентичні

import-copy-number = Копія { $number }

import-choice-shortcut-hint = { $choice ->
    [skip] Клавіша { $number }
    [replace] Попередній файл не видаляється. Віртуальні копії також використовують новий файл. Клавіша { $number }
   *[keep-both] Фотографія в бібліотеці не змінюється. Клавіша { $number }
}

import-choice-disabled-hint = Бібліотека має цей файл як JPEG RAW-фотографії, або лише один з обох є RAW-файлом. Ті самі редагування не підійшли б

import-use-choice-for-all = Використати «{ $choice ->
    [skip] Пропустити
    [replace] Замінити
   *[keep-both] Зберегти обидві
}» для всіх { $count } { $kind ->
    [identical] ідентичних
   *[matching] відповідних
} фотографій

import-duplicate-counts = { $skip-kind ->
    [zero] { "" }
   *[nonzero] Пропустити: { $skip }
}{ $replace-kind ->
    [zero] { "" }
   *[nonzero] { $skip-kind ->
    [zero] { "" }
   *[nonzero] { " · " }
}Замінити: { $replace }
}{ $keep-both-kind ->
    [zero] { "" }
   *[nonzero] { $skip-kind ->
    [zero] { $replace-kind ->
    [zero] { "" }
   *[nonzero] { " · " }
}
   *[nonzero] { " · " }
}Зберегти обидві: { $keep-both }
}

import-watch-folder-with-new-photos = Тека з новими фотографіями

import-watch-combine-hint = RAW і JPEG файл одного кадру стають однією фотографією

import-watch-show-each-large = Показувати кожну нову фотографію у великому розмірі

import-watch-description = Нові фотографії в цій теці імпортуються одразу. Виберіть теку, куди програмне забезпечення вашої камери зберігає фотографії.

import-watch-folder-to-watch = Тека для відстеження

import-watch-import-existing = Імпортувати фотографії, які вже там є

import-watch-missing-folder = Спочатку виберіть теку для відстеження

import-watch-title = Відстежувати теку

import-watch-start = Почати відстеження

import-watching = Відстеження { $folder }

import-watching-without-exports = Відстеження { $folder }, без експорту проєктів

import-watch-session-ended = Сеанс завершено: додано { $count ->
    [one] { $count } фотографію
    [few] { $count } фотографії
    [many] { $count } фотографій
   *[other] { $count } фотографію
}

import-watch-stopped = Зупинено відстеження теки: додано { $count ->
    [one] { $count } фотографію
    [few] { $count } фотографії
    [many] { $count } фотографій
   *[other] { $count } фотографію
}

import-watch-internal-error = Зупинено відстеження теки: сталася внутрішня помилка

import-watch-new-photos = Нові фотографії: { $count ->
    [one] { $count } фотографія
    [few] { $count } фотографії
    [many] { $count } фотографій
   *[other] { $count } фотографії
}

import-watch-stop = Зупинити відстеження

import-watch-show-new-photos = Показати нові фотографії

import-watch-show-new-photos-hint = Показувати кожну нову фотографію у великому розмірі, поки Бібліотека відкрита

import-watch-not-imported = Не імпортовано: { $count }

import-watch-retry-hint = Повторено автоматично

import-watch-unavailable = Відстежувана тека недоступна

import-watch-session-count = { $name }: нових { $count }

import-watch-folder-count = Відстеження { $name }: нових { $count }

# Tethered sessions. Session names, camera models, firmware versions, setting
# values of the camera, and raw diagnostics are values and remain verbatim.
# Select keys are stable app values, not English text. The storage keys match
# the stable capturetarget values of the camera contract.
import-tether-folder-hint = Тека для всіх сеансів
import-tether-subfolders = { $subfolders ->
    [none] Без підтек
    [by-hour] Підтека для кожної години
   *[by-shot-number] Підтека для кожних 100 кадрів
}
import-tether-missing-library = Спочатку встановіть libgphoto2
import-tether-missing-session-name = Спочатку введіть назву сеансу
import-tether-missing-folder = Спочатку виберіть, куди зберігати фотографії
import-tether-install-macos = Встановіть його через Homebrew: brew install libgphoto2
import-tether-install-linux = Встановіть пакунок libgphoto2 (Fedora) або libgphoto2-6 (Debian і Ubuntu)
import-tether-library-missing = Керування камерами потребує вільної бібліотеки libgphoto2, яку не знайдено.
import-tether-error-library-missing = libgphoto2 не встановлено: { $technical-details }
import-tether-error-in-use = Камеру використовує інша програма. Закрийте програми, що показують її фотографії
import-tether-error-disconnected = З’єднання з камерою втрачено
import-tether-error-busy = Камера зайнята
import-tether-error-not-supported = Камера цього не підтримує
import-tether-check-again = Перевірити знову
import-tether-watch-works = «Відстежувати теку…» працює без неї.
import-tether-description = Фотографії сеансу зберігаються у власній теці та імпортуються.
import-tether-session-label = Сеанс
import-tether-session-name-hint = Назва сеансу
import-tether-save-folder-in = Зберегти його теку в
import-tether-session-exists = Цей сеанс уже існує і продовжується.
import-tether-session-title = Прив’язаний сеанс
import-tether-start-session = Почати сеанс
import-tether-next-photos-title = Наступні фотографії
import-tether-next-photos-description = Що отримують наступні фотографії цього сеансу під час імпорту.
import-tether-use-for-next = Використати для наступних фотографій
import-tether-setting-name = { $kind ->
    [shutter-speed] Витримка
    [aperture] Діафрагма
    [iso] ISO
    [exposure-compensation] Компенсація експозиції
    [white-balance] Баланс білого
    [focus-mode] Режим фокусування
   *[storage] Зберігати фотографії на
}
import-tether-setting-short-name = { $kind ->
    [iso] ISO
    [exposure-compensation] ±
    [white-balance]ББ
    [focus-mode] Фокус
   *[storage] Зберігати на
}
import-tether-setting-fixed-hint = { $name }, вибрано камерою
import-tether-storage-choice = { $storage ->
    [internal-ram] Лише цей комп’ютер
   *[memory-card] Також карта пам’яті
}
import-tether-capturing = Зйомка…
import-tether-capture = Зняти
import-tether-take-photo = Зробити фотографію
import-tether-firmware = Прошивка { $version }
import-tether-firmware-unknown = Прошивка невідома
import-tether-live-view = Живий перегляд
import-tether-connecting = Підключення…
import-tether-disconnect = Відключити
import-tether-session-ellipsis = Прив’язаний сеанс…
import-tether-button-hint = Керувати камерою, підключеною через USB, і одразу імпортувати її фотографії
import-tether-session-started = Розпочато «{ $name }»
import-tether-camera-lost = { $model }: { $technical-details }
import-tether-saving = Збереження останніх фотографій…
import-tether-connect-hint = Підключіть камеру кабелем USB і увімкніть її.
import-tether-connect-camera = Підключити { $model }
import-tether-next-photos-hint = Виберіть редагування та ключові слова, які отримують наступні фотографії
import-tether-next-photos-ellipsis = Наступні фотографії…
import-tether-end-session = Завершити сеанс
import-tether-live-view-of = Живий перегляд { $model }
import-tether-close-live-view = Закрити живий перегляд

# Stacks in the import view: new photos that look similar are shown as one photo
# until the user opens them. "Decided" groups have a choice for each photo.
import-stacks-toggle = Групувати схожі фотографії
import-stacks-toggle-hint = Показувати нові схожі фотографії як одну. Усі вони імпортуються, якщо ви не вирішите інакше
import-groups-decided = { $groups ->
    [one] { $groups } група, { $decided } вирішено
    [few] { $groups } групи, { $decided } вирішено
    [many] { $groups } груп, { $decided } вирішено
   *[other] { $groups } групи, { $decided } вирішено
}
import-groups-review = Переглянути групи…
import-groups-review-hint = Порівняти схожі нові фотографії пліч-о-пліч і вибрати, які імпортувати
# Short labels on a small photo.
import-stack-identical = Ідентичні файли
import-stack-burst = Серія · { $seconds } с
import-stack-same-time = Той самий час
import-stack-similar = Схожа
# The same for the title of an open stack.
import-stack-title-identical = { $count ->
    [one] { $count } ідентичний файл
    [few] { $count } ідентичні файли
    [many] { $count } ідентичних файлів
   *[other] { $count } ідентичного файлу
}
import-stack-title-burst = { $count ->
    [one] Серія · { $count } фотографія за { $seconds } с
    [few] Серія · { $count } фотографії за { $seconds } с
    [many] Серія · { $count } фотографій за { $seconds } с
   *[other] Серія · { $count } фотографії за { $seconds } с
}
import-stack-title-same-time = { $count ->
    [one] { $count } схожа фотографія з тим самим часом
    [few] { $count } схожі фотографії з тим самим часом
    [many] { $count } схожих фотографій з тим самим часом
   *[other] { $count } схожої фотографії з тим самим часом
}
import-stack-title-similar = { $count ->
    [one] { $count } схожа фотографія
    [few] { $count } схожі фотографії
    [many] { $count } схожих фотографій
   *[other] { $count } схожої фотографії
}
# How many photos of a stack are imported.
import-stack-imported = { $imported } з { $count }
import-stack-library = Схожих у бібліотеці: { $count }
import-stack-open-hint = Натисніть, щоб показати всі
import-stack-close-hint = Натисніть, щоб знову приховати їх
import-stack-compare = Порівняти…
import-stack-compare-hint = Порівняти ці фотографії пліч-о-пліч (пробіл)
import-stack-keep-all = Зберегти всі
import-stack-keep-all-hint = Імпортувати всі, також ідентичні файли, і більше не знаходити їх разом
import-stack-collapse = Згорнути
import-stack-collapse-hint = Показати їх знову як один стек (Esc)

# Comparing the photos of a group with the best one so far. The best photo is on
# the left, and the photo to decide about is on the right.
import-group-best = Найкраща наразі
import-group-number = Група { $number } з { $total }
import-group-counts = Збережено: { $kept } · Пропущено: { $skipped } · Не вирішено: { $undecided }
import-group-previous-hint = Попередня група (клавіша стрілки вгору)
import-group-next-hint = Наступна група (клавіша стрілки вниз)
import-group-skip = Пропустити
import-group-skip-text = Не імпортувати фотографію праворуч
import-group-skip-hint = Файл залишається на місці
import-group-keep = Зберегти
import-group-keep-text = Імпортувати обидві і більше не знаходити їх разом
import-group-keep-hint = Фотографії без рішення також імпортуються, але Бібліотека знайде їх знову
import-group-better = Краща
import-group-better-text = Порівняти решту з фотографією праворуч
import-group-better-hint = Вона стає найкращою фотографією наразі. Щодо попередньої ви вирішите пізніше
import-group-undecided = Не вирішено
import-group-skip-rest = Пропустити решту
import-group-skip-rest-hint = Імпортувати лише найкращу фотографію цієї групи та ті, що ви зберегли
import-group-keep-rest = Зберегти решту
import-group-keep-rest-hint = Зберегти всі фотографії цієї групи, щодо яких ви не вирішили
import-group-undo = Скасувати
import-group-undo-hint = Повернути останнє рішення (Ctrl+Z або Cmd+Z на Mac)
# A button with the key that does the same, like "Skip (X)".
import-group-with-key = { $action } ({ $key })
# The title of a photo that is clearly sharper than others of its group.
import-group-sharpest = { $title } · Різкіша
import-sharpest-hint = Явно різкіша за інші фотографії цієї групи. Перевірте обличчя самостійно, бо різкий фон також враховується
import-group-identical-hint = Лише один з цих файлів імпортується, якщо ви не збережете більше
import-groups-all-decided = Ви вирішили щодо всіх груп
# Develop shell: the tool tabs beside the photo. Widget and scroll identities
# use the stable DevelopTab key, never these labels.
develop-tab-looks = Вигляди
develop-tab-light = Світло
develop-tab-color = Колір
develop-tab-detail = Деталі
develop-tab-mask = Маска
develop-tab-lens = Об’єктив
develop-tab-crop = Кадрування
develop-tab-history = Історія
develop-tab-looks-help = Профіль камери, вигляди та пресети
develop-tab-light-help = Експозиція, контраст і криві
develop-tab-color-help = Баланс білого, насиченість, чорно-біле, окремі кольори та градуювання кольору
develop-tab-detail-help = Різкість, зниження шуму, гладка шкіра, віньєтка та зерно
develop-tab-mask-help = Непрозорість, режим накладання та область вибраного шару
develop-tab-lens-help = Виправити спотворення, кольорові окантовки та темні кути
develop-tab-crop-help = Кадрувати, вирівняти, виправити перспективу, повернути або віддзеркалити фотографію
develop-tab-history-photo-help = Знімки, кроки редагування та інформація про фотографію

# Develop photo info, in the History tab. The values are raw data: filenames, camera and lens
# metadata, coordinates, and dimensions stay verbatim.
develop-info-title = Інфо
develop-info-file = Файл
develop-info-format = Формат
develop-info-size = Розмір
develop-info-cropped = Кадровано
develop-info-hdr = HDR
# { $stops } is the raw number of stops, formatted by the app.
develop-info-hdr-value = Світлі ділянки до { $stops } стопів вище білого
develop-info-taken = Знято
develop-info-camera = Камера
develop-info-lens = Об’єктив
develop-info-focal-length = Фокусна відстань
develop-info-aperture = Діафрагма
develop-info-iso = ISO
develop-info-shutter = Затвор
develop-info-location = Місцезнаходження
develop-info-focus-area = Область фокусування
develop-info-focus-distance = Відстань фокусування

# Develop history panel chrome.
develop-history-snapshot-name-hint = Назва знімка
develop-history-new-snapshot = Новий знімок
develop-history-rename-snapshot = Перейменувати знімок
develop-history-snapshots-section = Знімки
develop-history-steps-section = Кроки

# Develop history step descriptors. Services deliver presentation-neutral
# descriptors, and these complete messages format them. Snapshot names, author
# names, look names, and layer names are raw values and stay verbatim in their
# arguments. Summaries take each part as a complete message in a named
# argument, so translations can reorder them.
develop-history-unedited = Без редагувань
develop-history-first-edits = Перші редагування
develop-history-back = Назад до попереднього кроку
develop-history-one-part = { $part }
develop-history-two-parts = { $first }, { $second }
develop-history-count = { $count ->
    [one] { $count } зміна
    [few] { $count } зміни
    [many] { $count } змін
   *[other] { $count } зміни
}
develop-history-author = { $author }: { $step }
develop-history-part-camera-profile = Профіль камери
develop-history-part-ai-noise-removal = Зниження шуму ШІ
develop-history-part-repair = Ретуш
develop-history-part-lens-correction = Корекція об’єктива
develop-history-part-crop = Кадрування
# { $kind } is a stable select key of the adjustment group, not display text.
# Shared with the adjustments panels through the same stable mapping.
develop-adjustment-name = { $kind ->
    [noise-reduction] Зниження шуму
    [skin] Шкіра
    [white-balance] Баланс білого
    [light] Світло
    [curves] Криві
    [mixer] Мікшер кольорів
    [black-white] Чорно-біле
    [color] Колір
    [grading] Градуювання кольору
    [sharpening] Різкість
    [vignette] Віньєтка
   *[grain] Зерно
}
# { $slider } is a stable select key of the light slider, not display text.
develop-light-slider-name = { $slider ->
    [exposure] Експозиція
    [brightness] Яскравість
    [contrast] Контраст
    [highlights] Світлі ділянки
    [shadows] Тіні
    [whites] Білі
   *[blacks] Чорні
}
# { $name } is the raw look name.
develop-history-part-look = Вигляд «{ $name }»
develop-history-part-no-look = Без вигляду
# { $name } is the raw layer name.
develop-history-part-layer-added-one = Додати «{ $name }»
develop-history-part-layer-added-count = { $count ->
    [one] Додати { $count } шар
    [few] Додати { $count } шари
    [many] Додати { $count } шарів
   *[other] Додати { $count } шару
}
develop-history-part-layer-removed-one = Видалити «{ $name }»
develop-history-part-layer-removed-count = { $count ->
    [one] Видалити { $count } шар
    [few] Видалити { $count } шари
    [many] Видалити { $count } шарів
   *[other] Видалити { $count } шару
}
develop-history-part-layers-changed = Шари
develop-history-part-layer-one = Шар «{ $name }»
develop-history-part-layer-order = Порядок шарів

# Develop editor shell: dock titles, the variant selector, and statuses.
# Variant numbers, missing add-on names, and diagnostics are raw values and
# stay verbatim in their arguments. Mixer colors use stable select keys.
develop-dock-layers = Шари
develop-variant-original = Оригінал
develop-variant-copy = Копія { $number }
develop-variant-new-copy = Нова віртуальна копія
develop-variant-new-copy-hint = Редагувати ту саму фотографію іншим способом. Файл не копіюється
develop-status-variant-created = Створено віртуальну копію { $number }
develop-error-variant-create = Не вдалося створити віртуальну копію: { $technical-details }
# { $kind } is a stable select key, not display text; { $number } is the raw
# variant number, supplied for both branches. The status keeps only these
# stable values, so it rerenders after a language change.
develop-status-variant-shown = { $kind ->
    [original] Показано: Оригінал
   *[copy] Показано: Копія { $number }
}
develop-error-variant-open = Не вдалося відкрити копію: { $technical-details }
develop-error-histogram = Не вдалося обчислити гістограму: { $technical-details }
develop-no-photo-open = Жодна фотографія не відкрита
develop-background-title = Тло
develop-background-hint = Змінює всю фотографію. Додайте шар, щоб змінити її частину.
develop-dust-repair-count = { $count ->
    [one] { $count } виправлення
    [few] { $count } виправлення
    [many] { $count } виправлень
   *[other] { $count } виправлення
}
develop-error-preview-update = Не вдалося оновити попередній перегляд: { $technical-details }
develop-error-preview-before-update = Не вдалося оновити попередній перегляд «до»: { $technical-details }
develop-error-mask-edit = Не вдалося редагувати маску: { $technical-details }
develop-status-no-mixer-color = Немає кольору для зміни. Натисніть на щось менш сіре
develop-error-mixer-color-pick = Не вдалося вибрати колір мікшера: { $technical-details }
# { $color } is a stable select key of the mixer color, not display text, so
# the whole status is localized.
develop-status-mixer-color-chosen = { $color ->
    [red] Червоний вибрано в мікшері кольорів
    [orange] Помаранчевий вибрано в мікшері кольорів
    [yellow] Жовтий вибрано в мікшері кольорів
    [green] Зелений вибрано в мікшері кольорів
    [aqua] Бірюзовий вибрано в мікшері кольорів
    [blue] Синій вибрано в мікшері кольорів
    [purple] Фіолетовий вибрано в мікшері кольорів
   *[magenta] Пурпурний вибрано в мікшері кольорів
}
# { $names } are the raw missing add-on names, joined only at render.
develop-missing-add-ons-warning = Ця фотографія виглядає інакше там, де її редагували. Немає на цьому комп’ютері: { $names }

# Adjustments panel. Section titles reuse develop-adjustment-name and the seven
# light sliders reuse develop-light-slider-name. Kelvin values, pixel and degree
# units, and the numeric curve readout are raw values and stay verbatim.
develop-wb-pick-gray = Вибрати сірий
develop-wb-pick-gray-hint = Натисніть на щось на фотографії, що має бути сірим
develop-wb-kelvin = Кельвін
develop-wb-presets = Пресети:
# { $preset } is a stable select key of a white-balance preset, not display
# text. { $name } is the raw preset name, shown verbatim by the `other` branch
# so an unknown future preset is never mislabeled as a known one.
develop-wb-preset-name = { $preset ->
    [daylight] Денне світло
    [cloudy] Хмарно
    [shade] Тінь
    [tungsten] Лампи розжарювання
    [fluorescent] Флуоресцентне
    [flash] Спалах
   *[other] { $name }
}
develop-wb-temperature = Температура
develop-wb-tint = Відтінок
# { $channel } is a stable select key of a curve channel. RGB is a technical
# token and stays unchanged in every catalog.
develop-channel-name = { $channel ->
    [rgb] RGB
    [red] Червоний
    [green] Зелений
   *[blue] Синій
}
# { $name } is a complete channel-name message.
develop-channel-edited = { $name } •
develop-curve-remove-point = Вилучити точку
develop-curve-remove-point-hint = Натисніть криву, щоб додати або вибрати точку
develop-mixer-not-used-bw = Не використовується в чорно-білому
develop-sharpening-amount = Кількість
develop-sharpening-radius = Радіус
develop-sharpening-threshold = Поріг
develop-sharpening-hint = Радіус: розмір деталей. Поріг: залишає осторонь шум і гладкі ділянки.
develop-noise-luminance = Світність
develop-noise-keep-detail = Зберігати деталі
develop-noise-color = Колір
develop-skin-smoothness = Гладкість
develop-skin-even-color = Рівний колір
develop-skin-keep-pores = Зберігати пори
develop-skin-size = Розмір
develop-skin-hint = Для шару, що вибирає шкіру. Рівний колір: послаблює червоні ділянки. Розмір: найбільшої нерівності на фотографії, приблизно ширина прища.
develop-vignette-amount = Кількість
develop-vignette-midpoint = Середина
develop-vignette-roundness = Округлість
develop-vignette-feather = Розмиття
develop-vignette-hint = Середина: відстань від центру. Округлість: ліворуч прямокутник, праворуч коло. Розмиття: наскільки м’який край.
develop-grain-amount = Кількість
develop-grain-size = Розмір
develop-grain-roughness = Шорсткість
develop-grain-hint = Збільште до 100%, щоб оцінити. Малі зображення показують менше цього.
develop-color-vibrance = Соковитість
develop-color-saturation = Насиченість
develop-slider-reset-hint = Двічі клацніть, щоб скинути

# Color tools: the color mixer, color grading, and black and white.
# { $color } is a stable select key of a mixer color, not display text.
develop-mixer-color-name = { $color ->
    [red] Червоний
    [orange] Помаранчевий
    [yellow] Жовтий
    [green] Зелений
    [aqua] Бірюзовий
    [blue] Синій
    [purple] Фіолетовий
   *[magenta] Пурпурний
}
develop-pick-from-photo = Вибрати з фотографії
develop-mixer-pick-hint = Натисніть на колір на фотографії, щоб вибрати його тут
develop-mixer-hue = Тон
# { $before } and { $after } are stable select keys of the neighboring mixer
# colors. English lowercases the color names here, unlike the standalone labels.
develop-mixer-hue-hint = Ліворуч: більше { $before ->
    [red] червоного
    [orange] помаранчевого
    [yellow] жовтого
    [green] зеленого
    [aqua] бірюзового
    [blue] синього
    [purple] фіолетового
   *[magenta] пурпурного
}. Праворуч: більше { $after ->
    [red] червоного
    [orange] помаранчевого
    [yellow] жовтого
    [green] зеленого
    [aqua] бірюзового
    [blue] синього
    [purple] фіолетового
   *[magenta] пурпурного
}.
develop-mixer-saturation = Насиченість
develop-mixer-luminance = Світність
# { $tone } is a stable select key of a grading tone, not display text.
develop-tone-name = { $tone ->
    [shadows] Тіні
    [midtones] Півтони
   *[highlights] Світлі ділянки
}
develop-grading-wheel-hint = Перетягніть у колі, щоб додати колір. Двічі клацніть, щоб вилучити його
develop-grading-hue = Тон
develop-grading-saturation = Насиченість
develop-grading-luminance = Світність
develop-grading-blending = Змішування
develop-grading-balance = Баланс
develop-grading-hint = Змішування: наскільки далеко перекриваються тони. Баланс: ліворуч більше тонів вважається тінями, праворуч — світлими ділянками.
develop-bw-remove-color = Вилучити колір
develop-bw-remove-color-hint = Градуювання кольору все ще працює, наприклад для сепії
develop-bw-filter = Фільтр
# { $filter } is a stable select key of a black-and-white filter, not display
# text. { $name } is the raw filter name, shown verbatim by the `other` branch
# so an unknown value is never mislabeled as a known filter.
develop-bw-filter-name = { $filter ->
    [none] Немає
    [yellow] Жовтий
    [orange] Помаранчевий
    [red] Червоний
    [green] Зелений
    [blue] Синій
   *[other] { $name }
}
develop-bw-filter-custom = Власний
develop-bw-filter-hint = Як кольоровий фільтр перед об’єктивом

# Hue-range wheel for masks. The degree unit and the color readout are raw.
develop-hue-pick-hint = Натисніть на колір на фотографії, щоб перемістити туди діапазон
develop-hue-wheel-hint = Перетягніть діапазон до інших кольорів, його сторони — щоб зробити його ширшим, а його криві — щоб вибрати насиченість кольорів.{ "\u000A" }Сірий посередині. Натисніть зовні, щоб перемістити туди діапазон
develop-hue-hue = Тон
develop-hue-width = Ширина
develop-hue-least-saturated = Найменш насичений
develop-hue-most-saturated = Найбільш насичений
develop-hue-smoothness = Гладкість
develop-error-hue-pick = Не вдалося вибрати колір: { $technical-details }
develop-status-hue-gray = Це сірий. Натисніть на щось із кольором

# Grey picker for the white balance. The RGB percent readout is a raw technical
# value and stays verbatim.
develop-error-grey-pick = Не вдалося вибрати баланс білого: { $technical-details }
develop-status-grey-too-dark = Занадто темно, щоб побачити там колір. Натисніть на світліший сірий
develop-status-grey-too-bright = Там занадто світло, тому його колір втрачено. Натисніть на темніший сірий
develop-status-grey-out-of-range = Цей колір занадто сильний, щоб стати сірим. Баланс білого на межі
develop-status-grey-set = Баланс білого встановлено
develop-grey-hint-too-dark = Занадто темно
develop-grey-hint-too-bright = Занадто світло
develop-grey-hint-gray = Вже сірий
develop-grey-hint-colorful = Занадто кольоровий
develop-grey-hint-click = Натисніть, щоб зробити сірим

# Histogram. The style choices reuse histogram-brightness and the raw RGB token.
develop-histogram-hint = Натисніть, щоб перемикатися між кольорами та яскравістю
# { $stops } is the raw number of stops above white.
develop-histogram-hint-hdr = Натисніть, щоб перемикатися між кольорами та яскравістю{ "\u000A" }Праворуч від світлової лінії: світлі ділянки яскравіші за білий, до { $stops ->
    [one] { $stops } стопа
    [few] { $stops } стопів
    [many] { $stops } стопів
   *[other] { $stops } стопа
}
# { $kind } is a stable select key (shadows/highlights); { $percent } is the raw
# formatted percentage or dash.
develop-histogram-clipping = { $kind ->
    [shadows] Тіні
   *[highlights] Світлі ділянки
} { $percent }
develop-histogram-clipping-shadows-hint = Тіні: частина фотографії з втраченими деталями принаймні в одному колірному каналі
develop-histogram-clipping-highlights-hint = Світлі ділянки: частина фотографії з втраченими деталями принаймні в одному колірному каналі
develop-histogram-clipping-highlights-hdr-hint = Світлі ділянки: частина фотографії, яка яскравіша, ніж цей екран може показати

# AI noise removal. The raw fallback problem text goes only through
# technical-details in the localized wrapper.
develop-denoise-toggle = Зниження шуму ШІ
develop-denoise-toggle-hint = Для фотографій, знятих за малого освітлення. Нейронна мережа на цьому комп’ютері видаляє шум і зберігає деталі. Фотографія нікуди не надсилається
develop-denoise-amount = Кількість
# { $percent } is the raw formatted progress percentage.
develop-denoise-progress = Видалення шуму… { $percent }%
develop-error-denoise = Не вдалося видалити шум: { $technical-details }
develop-status-denoise-fallback = Шум видалено без відеокарти, що повільніше ({ $technical-details })

# Dodge and burn choices. The stored layer names are raw persisted values and
# are never localized; only the choice labels are.
develop-dodge-burn-title = Освітлення та затемнення
# { $change } is a stable select key (dodge/burn), not display text.
develop-dodge-burn-change = { $change ->
    [dodge] Освітлити
   *[burn] Затемнити
}
develop-dodge-burn-dodge-hint = Зробити частини фотографії світлішими
develop-dodge-burn-burn-hint = Зробити частини фотографії темнішими
develop-dodge-burn-change-label = Зміна
# { $tones } is a stable select key of the reacting brightness range.
develop-dodge-burn-tones = { $tones ->
    [all] Усі тони
    [shadows] Тіні
    [midtones] Півтони
   *[highlights] Світлі ділянки
}
develop-dodge-burn-tones-hint = Які частини реагують за їхньою яскравістю в нередагованій фотографії
develop-dodge-burn-hint = Зафарбуйте місце знову, щоб посилити. Alt забирає частину цього.

# Color chart camera profiles. The editable default profile name and the made
# profile's name are raw persisted values and stay verbatim. Unknown chart
# diagnostics appear only as technical details.
develop-chart-new-profile = Новий профіль з колірної карти…
develop-chart-new-profile-hint = Створіть профіль для вашої камери з фотографії колірної карти з 24 полями, наприклад Calibrite ColorChecker Passport Photo 2
develop-chart-not-found = Колірну карту не знайдено. Перемістіть кути до її полів
develop-error-chart-search = Не вдалося шукати колірну карту: { $technical-details }
develop-chart-title = Профіль з колірної карти
develop-chart-searching = Пошук карти…
# { $before } and { $after } are the raw formatted average color differences.
develop-chart-difference = Середня різниця кольорів на цій фотографії: { $before } без і { $after } з профілем
develop-chart-difference-hint = Виміряно на 24 полях із виправленим балансом білого (CIEDE2000). Близько 1 ледве помітно
# { $best } is the raw formatted achievable difference.
develop-chart-cast-warning = ⚠ Баланс білого камери не підходить до цього освітлення. Якщо ви встановите його в камері та знімете фотографії знову, різниця може бути { $best }
# { $kind } is a stable select key of the chart problem, not display text. The
# four domain branches keep the exact warning messages; `other` is for
# unstructured errors and shows the raw diagnostic as technical details.
develop-chart-problem = { $kind ->
    [not-found] ⚠ Карти немає в цьому місці. Перемістіть кути до кутів 24 колірних полів
    [too-bright] ⚠ Біле поле занадто яскраве для вимірювання. Зніміть з меншою експозицією
    [too-dark] ⚠ Карта занадто темна. Зніміть з більшою експозицією
    [unusable] ⚠ Жоден профіль не підходить до цих кольорів. Зніміть за рівного освітлення без відблисків
   *[other] ⚠ { $technical-details }
}
develop-chart-move-corners = Перемістіть кути до кутів 24 колірних полів
develop-chart-name = Назва
develop-chart-set-wb = Встановити баланс білого
develop-chart-set-wb-hint = Робить сірі поля сірими на цій фотографії
develop-chart-set-exposure = Встановити експозицію
develop-chart-set-exposure-hint = Дає сірим полям світло, яке вони відбивають, 18% для середнього сірого
develop-chart-make-profile = Створити профіль
develop-chart-find-again = Знайти знову
# { $name } is the raw made-profile name.
develop-chart-profile-made = Створено профіль «{ $name }». Ви можете скопіювати його на інші фотографії за цього освітлення
# { $kind } is a stable select key of the chart problem, not display text. The
# four domain branches keep "Failed to make the profile: <problem>" exactly;
# `other` shows the raw diagnostic as technical details. This is the status-bar
# operation error, distinct from the canvas warning develop-chart-problem.
develop-error-chart-profile = { $kind ->
    [not-found] Не вдалося створити профіль: Карти немає в цьому місці. Перемістіть кути до кутів 24 колірних полів
    [too-bright] Не вдалося створити профіль: Біле поле занадто яскраве для вимірювання. Зніміть з меншою експозицією
    [too-dark] Не вдалося створити профіль: Карта занадто темна. Зніміть з більшою експозицією
    [unusable] Не вдалося створити профіль: Жоден профіль не підходить до цих кольорів. Зніміть за рівного освітлення без відблисків
   *[other] Не вдалося створити профіль: { $technical-details }
}
# Raw fallback when a non-chart ServiceError has no shared structured mapping.
develop-error-chart-profile-fallback = Не вдалося створити профіль: { $technical-details }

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
    [standard] Стандартний
    [neutral] Нейтральний
    [flat] Плоский
    [linear] Лінійний
    [embedded] З фотографії
   *[file] { $name }
}
develop-profile-hint = { $profile ->
    [standard] Кольори та контраст, що підходять до камери
    [neutral] Менше контрасту, з більшою кількістю деталей у темних і світлих ділянках
    [flat] Мало контрасту, як початок для ваших власних редагувань
    [linear] Світло так, як його виміряно, що виглядає темним
    [embedded] Профіль, який зберегла камера або інша програма
   *[file] Імпортований профіль
}
# { $camera-kind } is "known" with the raw camera name in { $camera }, or "any".
develop-profile-imported-hint = { $camera-kind ->
    [known] Імпортований профіль для { $camera }
   *[any] Імпортований профіль для будь-якої камери
}

# Copy, paste, reset, and profile choice in the Develop toolbar and the Library
# edits menu. RAW is a technical token.
develop-copy-edits = Копіювати редагування
develop-copy-edits-hint = Копіювати налаштування, вигляд і профіль камери цієї фотографії. Не її шари, кадрування, корекцію об’єктива та ретуш
develop-paste-edits = Вставити редагування
develop-paste-edits-hint = Використати скопійовані налаштування для цієї фотографії
develop-paste-edits-disabled-hint = Спочатку скопіюйте редагування іншої фотографії
develop-paste-edits-hint-selection = Використати скопійовані редагування для всіх вибраних фотографій
develop-paste-edits-disabled-hint-selection = Спочатку скопіюйте редагування фотографії
develop-paste-repairs = Вставити ретуш
develop-use-preset-menu = Використати пресет
develop-reset-edits = Скинути редагування…
develop-camera-profile-menu = Профіль камери
develop-camera-profile-disabled-hint = Лише RAW-фотографії мають профіль камери
# { $count } is the numeric number of copied settings.
develop-status-copied-settings = Скопійовано { $count ->
    [one] { $count } налаштування
    [few] { $count } налаштування
    [many] { $count } налаштувань
   *[other] { $count } налаштування
}
develop-status-nothing-to-copy = Ця фотографія не має налаштувань для копіювання
develop-error-copy-edits = Не вдалося скопіювати налаштування: { $technical-details }
develop-status-nothing-to-paste = Немає чого вставити. Спочатку скопіюйте редагування фотографії
develop-error-change-edits = Не вдалося змінити редагування: { $technical-details }
# { $count } is the numeric number of photos being checked.
develop-status-checking-profile = Перевірка профілю камери для { $count ->
    [one] { $count } фотографії
    [few] { $count } фотографій
    [many] { $count } фотографій
   *[other] { $count } фотографії
}…
develop-error-check-profile = Не вдалося перевірити профіль камери: { $technical-details }

# The result of a change of edits, mapped from the owned PendingOperation
# descriptor in edit_presets.rs. { $changed }, { $unfit }, and { $failed } are
# numeric arguments with their own plurals; { $unfit-kind } and { $failed-kind }
# are stable select keys ("zero"/"nonzero") that include or omit the complete
# clauses. { $settings } is the numeric number of pasted settings; { $name } is
# the raw camera-profile or preset name.
develop-status-pasted = Вставлено { $settings ->
    [one] { $settings } налаштування
    [few] { $settings } налаштування
    [many] { $settings } налаштувань
   *[other] { $settings } налаштування
} у { $changed ->
    [one] { $changed } фотографію
    [few] { $changed } фотографії
    [many] { $changed } фотографій
   *[other] { $changed } фотографію
}{ $unfit-kind ->
    [zero] { "" }
   *[nonzero] { ". " }профіль камери не підходить для: { $unfit ->
        [one] { $unfit } фотографії
        [few] { $unfit } фотографій
        [many] { $unfit } фотографій
       *[other] { $unfit } фотографії
    }
}{ $failed-kind ->
    [zero] { "" }
   *[nonzero] { ". " }помилка: { $failed ->
        [one] { $failed } фотографія
        [few] { $failed } фотографії
        [many] { $failed } фотографій
       *[other] { $failed } фотографії
    }
}
develop-status-profile-used = Використано профіль камери «{ $name }» для { $changed ->
    [one] { $changed } фотографії
    [few] { $changed } фотографій
    [many] { $changed } фотографій
   *[other] { $changed } фотографії
}{ $unfit-kind ->
    [zero] { "" }
   *[nonzero] { ". " }профіль камери не підходить для: { $unfit ->
        [one] { $unfit } фотографії
        [few] { $unfit } фотографій
        [many] { $unfit } фотографій
       *[other] { $unfit } фотографії
    }
}{ $failed-kind ->
    [zero] { "" }
   *[nonzero] { ". " }помилка: { $failed ->
        [one] { $failed } фотографія
        [few] { $failed } фотографії
        [many] { $failed } фотографій
       *[other] { $failed } фотографії
    }
}
develop-status-preset-used = Використано «{ $name }» для { $changed ->
    [one] { $changed } фотографії
    [few] { $changed } фотографій
    [many] { $changed } фотографій
   *[other] { $changed } фотографії
}{ $unfit-kind ->
    [zero] { "" }
   *[nonzero] { ". " }профіль камери не підходить для: { $unfit ->
        [one] { $unfit } фотографії
        [few] { $unfit } фотографій
        [many] { $unfit } фотографій
       *[other] { $unfit } фотографії
    }
}{ $failed-kind ->
    [zero] { "" }
   *[nonzero] { ". " }помилка: { $failed ->
        [one] { $failed } фотографія
        [few] { $failed } фотографії
        [many] { $failed } фотографій
       *[other] { $failed } фотографії
    }
}
develop-status-reset = Скинуто { $changed ->
    [one] { $changed } фотографію
    [few] { $changed } фотографії
    [many] { $changed } фотографій
   *[other] { $changed } фотографію
}{ $unfit-kind ->
    [zero] { "" }
   *[nonzero] { ". " }профіль камери не підходить для: { $unfit ->
        [one] { $unfit } фотографії
        [few] { $unfit } фотографій
        [many] { $unfit } фотографій
       *[other] { $unfit } фотографії
    }
}{ $failed-kind ->
    [zero] { "" }
   *[nonzero] { ". " }помилка: { $failed ->
        [one] { $failed } фотографія
        [few] { $failed } фотографії
        [many] { $failed } фотографій
       *[other] { $failed } фотографії
    }
}
# When nothing changed, the operation does not appear. { $unfit-kind } chooses
# between the two bases; the failed clause follows either.
develop-status-nothing-changed = { $unfit-kind ->
    [zero] Нічого не змінилося. Фотографії вже виглядають так
   *[nonzero] Нічого не змінилося. Профіль камери не підходить для: { $unfit ->
        [one] { $unfit } фотографії
        [few] { $unfit } фотографій
        [many] { $unfit } фотографій
       *[other] { $unfit } фотографії
    }
}{ $failed-kind ->
    [zero] { "" }
   *[nonzero] { ". " }помилка: { $failed ->
        [one] { $failed } фотографія
        [few] { $failed } фотографії
        [many] { $failed } фотографій
       *[other] { $failed } фотографії
    }
}

# The reset confirmation, with complete title, text, and accept messages.
# { $count } is the numeric number of photos to reset.
develop-reset-question = Скинути редагування { $count ->
    [one] { $count } фотографії
    [few] { $count } фотографій
    [many] { $count } фотографій
   *[other] { $count } фотографії
}?
develop-reset-text = Налаштування, шари, кадрування та ретуш вилучаються. Історія кожної фотографії в Обробці зберігає попередні редагування.
develop-reset-accept = Скинути редагування

# The presets panel and its save and manage dialogs. DialogCancel is shared;
# the action labels are scoped to the Develop dialogs.
develop-presets-title = Пресети
develop-save-as-preset = Зберегти як пресет…
develop-save-as-preset-hint = Зберегти налаштування та вигляд для інших фотографій
develop-save-as-preset-disabled-hint = Ця фотографія не має налаштувань для збереження
develop-rename-or-delete = Перейменувати або видалити…
develop-no-presets = Немає збережених пресетів
develop-save-preset-title = Зберегти як пресет
develop-preset-name-hint = Назва
develop-preset-replace-warning = Це замінює пресет з тим самим ім’ям
develop-action-save = Зберегти
develop-action-replace = Замінити
develop-action-rename = Перейменувати
develop-action-delete = Видалити
develop-action-close = Закрити
develop-action-import = Імпорт…
develop-action-export = Експорт…
develop-action-export-all = Експортувати все…
# { $name } is the raw preset name.
develop-status-preset-saved = Збережено пресет «{ $name }»
# { $name } is the raw new preset name.
develop-status-preset-renamed = Пресет перейменовано на «{ $name }»
develop-status-preset-name-taken = Пресет з таким ім’ям уже існує
develop-error-preset-rename = Не вдалося перейменувати пресет: { $technical-details }
# { $name } is the raw deleted preset name.
develop-status-preset-deleted = Пресет «{ $name }» видалено
develop-error-import-presets-save = Не вдалося зберегти пресети імпорту: { $technical-details }
develop-error-presets-save = Не вдалося зберегти пресети: { $technical-details }
# A standalone count label beside a preset name in the manage list, formatted
# immediately for that widget, never embedded in a status sentence.
develop-setting-count = { $count ->
    [one] { $count } налаштування
    [few] { $count } налаштування
    [many] { $count } налаштувань
   *[other] { $count } налаштування
}

# The shared manage list of preset_dialog.rs.
develop-manage-empty = Нічого не збережено
develop-rename-disabled-hint = Введіть ім’я, яке ще не використовується

# Layer templates: the toolbar menu, the dialogs, the reports, and the
# mask-doubt signs. Template names and paths are raw values; raw name lists are
# joined only as raw list values when the status is rendered.
develop-add-layer-template-menu = Додати шаблон шару
develop-templates-menu = Шаблони
develop-templates-menu-hint = Використовувати ті самі шари в кількох фотографіях
develop-no-templates = Поки немає шаблонів
develop-save-as-template = Зберегти як шаблон…
develop-save-as-template-hint = Зберегти шари з їхніми масками для використання в інших фотографіях
develop-save-as-template-disabled-hint = Ця фотографія не має шарів
develop-manage-templates = Керувати шаблонами…
# { $count } is the numeric number of layers the template adds.
develop-template-add-hint = Додати { $count ->
    [one] { $count } шар
    [few] { $count } шари
    [many] { $count } шарів
   *[other] { $count } шару
}
# A standalone count label beside a template name in the manage list, formatted
# immediately for that widget, never embedded in a status sentence.
develop-layer-count = { $count ->
    [one] { $count } шар
    [few] { $count } шари
    [many] { $count } шарів
   *[other] { $count } шару
}
# { $doubt } is a stable select key of the mask doubt; the click instruction is
# part of the complete hint message, after the line break.
develop-mask-doubt-hint = { $doubt ->
    [painted] Цю маску намальовано для іншої фотографії. Перевірте, чи вона підходить
    [found-subject] Це шукали знову на цій фотографії. Перевірте, чи це правильна область
   *[missing-subject] Нічого подходящого не знайдено на цій фотографії, тому шар приховано. Виберіть його область, потім покажіть шар
}.{ "\u000A" }Натисніть, щоб вилучити цей знак.
# { $added } and { $missing } are numeric; { $missing-kind } and { $check-kind }
# are stable select keys ("zero"/"nonzero") for the complete clauses.
develop-status-layers-added = Додано { $added ->
    [one] { $added } шар
    [few] { $added } шари
    [many] { $added } шарів
   *[other] { $added } шару
}{ $missing-kind ->
    [zero] { "" }
   *[nonzero] { ". " }приховано без відповідної області: { $missing ->
        [one] { $missing } шар
        [few] { $missing } шари
        [many] { $missing } шарів
       *[other] { $missing } шару
    }
}{ $check-kind ->
    [zero] { "" }
   *[nonzero] { ". " }Перевірте маски, позначені ⚠
}
develop-layer-templates-title = Шаблони шарів
# { $name } is the raw template name.
develop-status-template-saved = Збережено шаблон «{ $name }»
# { $name } is the raw new template name.
develop-status-template-renamed = Шаблон перейменовано на «{ $name }»
# { $name } is the raw deleted template name.
develop-status-template-deleted = Шаблон «{ $name }» видалено
develop-status-no-layers-to-save = Немає шарів для збереження
develop-error-template-save = Не вдалося зберегти шаблон: { $technical-details }
develop-error-templates-save = Не вдалося зберегти шаблони: { $technical-details }
develop-error-templates-import = Не вдалося імпортувати шаблони шарів: { $technical-details }
# { $count } is the numeric number of imported templates; { $path } is the raw
# path; { $renamed-kind } and { $mask-check-kind } are stable select keys;
# { $names } are the raw final template names, joined only at render.
develop-status-templates-imported = Імпортовано { $count ->
    [one] { $count } шаблон
    [few] { $count } шаблони
    [many] { $count } шаблонів
   *[other] { $count } шаблону
} з { $path }{ $renamed-kind ->
    [zero] { "" }
   *[nonzero] { ". " }Конфлікти перейменовано; остаточні назви: { $names }
}{ $mask-check-kind ->
    [zero] { "" }
   *[nonzero] { ". " }Перевірте маски, позначені ⚠, після застосування
}
develop-status-template-gone = Шаблон більше не збережено
# { $count } is the numeric number of exported templates; { $path } is raw.
develop-status-templates-exported = Експортовано { $count ->
    [one] { $count } шаблон
    [few] { $count } шаблони
    [many] { $count } шаблонів
   *[other] { $count } шаблону
} до { $path }
develop-error-templates-export = Не вдалося експортувати шаблони шарів: { $technical-details }
# { $name } is the raw template name.
develop-status-adding-template = Додавання «{ $name }»…
# { $name } is the raw template name; { $count } is the numeric photo count.
develop-status-adding-template-to = Додавання «{ $name }» до { $count ->
    [one] { $count } фотографії
    [few] { $count } фотографій
    [many] { $count } фотографій
   *[other] { $count } фотографії
}…
develop-error-add-layers = Не вдалося додати шари: { $technical-details }
# { $changed }, { $check }, and { $failed } are numeric; { $check-kind } and
# { $failed-kind } are stable select keys ("zero"/"nonzero").
develop-status-templates-added = Додано шари до { $changed ->
    [one] { $changed } фотографії
    [few] { $changed } фотографій
    [many] { $changed } фотографій
   *[other] { $changed } фотографії
}{ $check-kind ->
    [zero] { "" }
   *[nonzero] { ". " }Перевірте маски { $check ->
        [one] { $check } фотографії
        [few] { $check } фотографій
        [many] { $check } фотографій
       *[other] { $check } фотографії
    } в Обробці, позначені ⚠
}{ $failed-kind ->
    [zero] { "" }
   *[nonzero] { ". " }помилка: { $failed ->
        [one] { $failed } фотографія
        [few] { $failed } фотографії
        [many] { $failed } фотографій
       *[other] { $failed } фотографії
    }
}
# The app-supplied filter name of the native template file dialogs. The default
# filename payloads stay unchanged raw values.
develop-template-file-filter = Шаблони шарів
develop-save-template-title = Зберегти шари як шаблон
develop-template-name-hint = Назва, наприклад Портрет
# { $count } is the raw numeric number of selected layers.
develop-template-only-selected = Лише вибрані ({ $count })
# { $count } is the raw numeric number of all layers.
develop-template-whole-stack = Весь стек ({ $count })
develop-template-masks-note = Маски також зберігаються. Об’єкти, люди та небо шукаються знову в кожній фотографії.
develop-template-replace-warning = Це замінює шаблон з тим самим ім’ям

# The lens panel. Lens names, camera names, and diagnostics are raw values and
# stay verbatim. Unit suffixes (" mm", "f/…") and the numeric slider formats
# stay raw, like the other Develop units. The *-kind arguments are stable
# select keys, so each text is one complete message whose branches a
# translation can reword.
develop-lens-correct = Виправити об’єктив
develop-lens-correct-hint = Вимкніть для порівняння. Налаштування зберігаються.
develop-lens-profile-title = Профіль
develop-lens-manual-title = Вручну
develop-lens-reset = Скинути
develop-lens-fringes-title = Окантовки на світлих краях
develop-lens-zoom-hint = Збільште до 100%, щоб оцінити.
develop-lens-applies-hint = Застосовується до всієї фотографії перед усіма шарами.
# Slider labels shared by the manual group and the profile amounts.
develop-lens-distortion = Спотворення
develop-lens-corners = Кути
develop-lens-red-cyan = Червоний / Бірюзовий
develop-lens-blue-yellow = Синій / Жовтий
develop-lens-purple = Фіолетовий
develop-lens-green = Зелений
develop-lens-use-profile = Використати профіль об’єктива
develop-lens-use-profile-hint = З Lensfun, імпортованого XML-профілю або самої фотографії
develop-lens-choose = Вибрати об’єктив…
# The hover text of the Import… button (develop-action-import).
develop-lens-import-hint = Імпортувати профілі об’єктивів Lensfun XML або XML.GZ
develop-lens-source-database = База даних
develop-lens-source-database-hint = З Lensfun або з профілю, який ви імпортували
develop-lens-source-embedded = З фотографії
# Also the weak text below an embedded profile; same words, one message.
develop-lens-source-embedded-hint = Збережено у фотографії камерою
# { $name } is the raw detected lens name.
develop-lens-found = Знайдено: { $name }
develop-lens-photo-contains-profile = Фотографія містить профіль.
# { $stored-kind } is "known" with the raw stored lens name in { $lens }, or
# "unknown" without one.
develop-lens-not-found = { $stored-kind ->
    [known] Точно не знайдено: { $lens }
   *[unknown] Фотографія не містить назви об’єктива.
}
develop-lens-finished-photo-hint = Багато камер уже виправляють готові фотографії. Спочатку перевірте прямі лінії.
develop-lens-search-hint = Пошук, наприклад: 24-70 2.8
# { $source } is a stable select key ("imported"/"lensfun"); { $name } is the
# raw lens name, shown verbatim by both branches.
develop-lens-choice-name = { $source ->
    [imported] { $name } (імпортований)
   *[lensfun] { $name }
}
# { $found-kind } is a stable select key ("none"/"some"/"capped"); { $count }
# and { $shown } are numeric.
develop-lens-search-count = { $found-kind ->
    [none] Об’єктив не знайдено
    [some] Знайдено: { $count }
   *[capped] Показано { $shown } з { $count }
}
develop-lens-focal-length-hint = Фокусна відстань
develop-lens-aperture-hint = Діафрагма. Потрібна для виправлення темних кутів
# { $profile-kind } is a stable select key ("embedded"/"database").
develop-lens-amount-missing-hint = { $profile-kind ->
    [embedded] Фотографія цього не містить або не в відомій формі
   *[database] Не виміряно для цього об’єктива
}
develop-lens-remove-fringes = Прибрати кольорові окантовки
develop-error-lens-correction = Цю корекцію об’єктива не можна використати: { $technical-details }
develop-status-lens-profile-unusable = Цей профіль об’єктива не можна використати для цієї фотографії
develop-error-lens-profiles-import = Не вдалося імпортувати профілі об’єктивів: { $technical-details }
# The app-supplied filter name of the native lens-profile file dialog.
develop-lens-file-filter = Профілі Lensfun XML
develop-status-lens-profile-already-imported = Цей файл профілю об’єктива вже імпортовано
# The structured import report. { $added } and { $more } are numeric;
# { $renamed-shape } is a stable select key ("none"/"one"/"two"/"three"/
# "more") that selects how many raw old/new name pairs the message shows, so
# no renamed list is flattened into an English string. The string literals
# keep the exact spaces and punctuation of the previous status.
develop-status-lens-profiles-imported = Імпортовано { $added ->
    [one] { $added } запис профілю об’єктива
    [few] { $added } записи профілю об’єктива
    [many] { $added } записів профілю об’єктива
   *[other] { $added } запису профілю об’єктива
}{ $renamed-shape ->
    [none] { "" }
    [one] { "; перейменовано " }«{ $old-1 }» → «{ $new-1 }»
    [two] { "; перейменовано " }«{ $old-1 }» → «{ $new-1 }», «{ $old-2 }» → «{ $new-2 }»
    [three] { "; перейменовано " }«{ $old-1 }» → «{ $new-1 }», «{ $old-2 }» → «{ $new-2 }», «{ $old-3 }» → «{ $new-3 }»
   *[more] { "; перейменовано " }«{ $old-1 }» → «{ $new-1 }», «{ $old-2 }» → «{ $new-2 }», «{ $old-3 }» → «{ $new-3 }» і ще { $more }
}

# The look panel. Look and profile names, camera names, and diagnostics are
# raw values and stay verbatim. Camera-profile presentation reuses the shared
# develop-profile-* messages through develop::profile_text.
develop-look-profile-label = Профіль камери
develop-look-profile-label-hint = Як світло, виміряне камерою, стає кольорами
# The raw file diagnostic is identified as technical details.
develop-look-profile-not-used = ⚠ Профіль не використовується: { $technical-details }
# { $camera } is the raw camera name.
develop-look-default-for-camera = Використовувати для нових фотографій з { $camera }
# { $group } is a stable select key ("color"/"film"/"cinema"/"black-white"/
# "imported") of the look group, never the translated label.
develop-look-group = { $group ->
    [color] Колір
    [film] Плівка
    [cinema] Кіно
    [black-white] ЧБ
   *[imported] Імпортовані
}
develop-look-empty-hint = Імпортуйте колірні таблиці (.cube), щоб використовувати їх тут.
# The hover text of the Import… button (develop-action-import).
develop-look-import-button-hint = Колірні таблиці (.cube) та профілі камери (.dcp)
# { $name } is the raw look name; the raw file diagnostic is identified as
# technical details.
develop-look-not-used = ⚠ «{ $name }» не використовується: { $technical-details }
develop-look-amount = Кількість
# The display name of the tile that stands for the photo without a look. The
# functional name of that synthetic look stays unchanged.
develop-look-none = Немає
# { $look-kind } is "none" or "some" with the raw look name in { $name }.
develop-look-section-title = { $look-kind ->
    [none] Вигляди
   *[some] Вигляди: { $name }
}
develop-look-remove-from-list = Вилучити зі списку
# { $name } is the raw shown name of the imported file. This text came from a
# Rust line-continuation literal; the whitespace is byte-identical.
develop-look-remove-hint = Вилучити «{ $name }» зі списку. Фотографії, що його використовують, залишаються як є, і ви можете імпортувати його знову
develop-error-look-previews = Не вдалося показати вигляди: { $technical-details }
develop-error-look-list-store = Не вдалося зберегти список виглядів: { $technical-details }
develop-error-look-import = Не вдалося імпортувати вигляд: { $technical-details }
# The structured import status. { $kind } is a stable select key
# ("look"/"profile-camera"/"profile"); { $name } and { $camera } are raw
# values shown verbatim by the branches that use them.
develop-status-look-imported = { $kind ->
    [look] Імпортовано вигляд «{ $name }»
    [profile-camera] Імпортовано профіль «{ $name }» для { $camera }
   *[profile] Імпортовано профіль «{ $name }»
}
# The app-supplied filter name of the native look file dialog.
develop-look-file-filter = Вигляди та профілі камери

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
develop-layers-add-menu = + Шар
develop-layers-add-question = Яку область він має змінювати?
develop-layers-whole-photo = Вся фотографія
develop-layers-add-menu-hint = Додати шар з усіма налаштуваннями для всієї фотографії або її частини
develop-layers-action-group = Група
develop-layers-action-duplicate = Дублювати
develop-layers-action-ungroup = Розгрупувати
develop-layers-save-as-template = Зберегти як шаблон…
# The toolbar button hints, combined with their shortcut by shortcut-hint.
develop-layers-group-hint = Згрупувати вибрані шари
develop-layers-duplicate-hint = Дублювати вибрані шари
develop-layers-delete-hint = Видалити вибрані шари
develop-layers-select-first-hint = Спочатку виберіть шар
develop-layers-nodes-toggle = Вузли
develop-layers-nodes-toggle-hint = Показати шари та маски як з’єднані вузли, щоб переміщувати маски між шарами
# Also the hover text of the background node in the node view.
develop-layers-background-hint = Налаштувати всю фотографію
# Also the plain hover text of the eye button in the node view.
develop-layers-show-hide = Показати або приховати
# { $collapsed-kind } is a stable select key ("collapsed"/"expanded").
develop-layers-group-visibility-hint = { $collapsed-kind ->
    [collapsed] Показати шари в цій групі
   *[expanded] Приховати шари в цій групі
}
develop-layers-color-tag-hint = Змінити колір
develop-layers-move-down-hint = Перемістити вниз
develop-layers-move-up-hint = Перемістити вгору
# { $modifiers } is the raw formatted command modifier of the platform. The
# newline is byte-identical to the previous literal.
develop-layers-name-hint = Двічі клацніть, щоб перейменувати, правий клік для більшого.{ "\u000A" }{ $modifiers }+клік і Shift+клік вибирають кілька шарів.
develop-layers-opacity = Непрозорість
develop-layers-blend-mode = Режим накладання
# { $count } is the numeric number of layers in the group.
develop-layers-group-count = Група з { $count ->
    [one] { $count } шаром
    [few] { $count } шарами
    [many] { $count } шарами
   *[other] { $count } шаром
}
develop-layers-add-for = Додати шар для

# The mask section, the mask shape settings, and the brush settings.
develop-layers-add-area-menu = + Область
develop-layers-add-area-hint = Додати область до маски цього шару
develop-layers-show-mask = Показати маску
develop-layers-show-mask-hint = Зафарбувати масковану область червоним. Шари без будь-яких змін завжди її показують
develop-layers-whole-photo-mask-note = Шар змінює всю фотографію.
develop-layers-edit-mask-hint = Редагувати цю маску
develop-layers-remove-hint = Вилучити
develop-layers-feather = Розмиття
develop-layers-edge-smoothness = Гладкість краю
develop-layers-edge-smoothness-hint = Ігнорувати шум і дрібну текстуру в діапазонах яскравості та кольору
develop-layers-density = Щільність
develop-layers-invert = Інвертувати
develop-layers-linear-gradient-note = Перетягніть маркери на фотографії. Повна дія починається із зеленого.
develop-layers-radial-gradient-note = Перетягніть маркери на фотографії: зелений переміщує, червоний змінює розмір, синій обертає.
develop-layers-brush-paint = Малювати
develop-layers-brush-paint-hint = Додати до маски
develop-layers-brush-erase = Стирати
develop-layers-brush-erase-hint = Вилучити з маски (або утримуйте Alt під час малювання)
develop-layers-brush-clear = Очистити
develop-layers-darkest = Найтемніший
develop-layers-brightest = Найсвітліший
# Also the smoothness slider of the color range in the area tools.
develop-layers-smoothness = Гладкість
# Also the pick label of the color range in the area tools.
develop-layers-pick-from-photo = Вибрати з фотографії
develop-layers-pick-luminance-hint = Натисніть на фотографію, щоб вибрати її яскравість там
# This text came from a Rust line-continuation literal; the whitespace is
# byte-identical to the previous text.
develop-layers-subject-note = Вибрано за кольором. Якщо чогось бракує, намалюйте іншу рамку інструментом «Об’єкт» або зафарбуйте пензлем.
# Also the weak note of the people mask in the people tool.
develop-layers-sky-note = Якщо чогось бракує або забагато, додайте пензель.
develop-layers-brush-size = Розмір
develop-layers-brush-hardness = Твердість
develop-layers-brush-strength = Сила
develop-layers-pen-pressure = Натиск пера
develop-layers-brush-note = Перетягніть на фотографії, щоб малювати. [ та ] змінюють розмір.

# The area tools: the color range and the canvas note of the active tool.
develop-areas-remove-color-hint = Натисніть, щоб вилучити
develop-areas-pick-color-hint = Натисніть на колір на фотографії. Shift+клік додає інший колір
develop-areas-tolerance = Допуск
# { $note } is a stable select key of the canvas note.
develop-canvas-note = { $note ->
    [camera-jpeg] JPEG камери
    [before] До
    [guides] Намалюйте лінії вздовж країв, які мають бути вертикальними або горизонтальними
    [repair] Натисніть на пляму або червоне око або зафарбуйте його
    [brush-dodge] Малюйте, щоб зробити світліше. Alt забирає це
    [brush-burn] Малюйте, щоб зробити темніше. Alt забирає це
    [brush] Малюйте. Alt стирає
    [linear] Перетягніть від повної дії до місця, де вона закінчується
    [radial] Перетягніть від центру до краю
    [luminance] Натисніть на яскравість, щоб вибрати
    [range-color] Натисніть на колір, щоб вибрати. Shift+клік додає інший колір
    [hue] Натисніть на колір або виберіть його в колірному колі
    [subject] Обведіть рамкою весь об’єкт
    [mixer-color] Натисніть на колір, щоб змінити
    [grey] Натисніть на щось, що має бути сірим
   *[color-chart] Перемістіть кути до кутів 24 колірних полів
}

# The people tool and the retouch menu. The part and retouch names that are
# stored as layer names stay raw through parts_name and Retouch::name; these
# selects are the display mapping with stable keys.
# { $part } is a stable select key of a person part.
develop-person-part-name = { $part ->
    [person] Вся людина
    [head] Голова
    [hair] Волосся
    [clothes] Одяг
    [face-skin] Шкіра обличчя
    [body-skin] Шкіра тіла
    [eyes] Очі
    [irises] Райдужки
    [eyebrows] Брови
    [lips] Губи
   *[teeth] Зуби
}
# { $part } is a stable select key of a person part.
develop-person-part-hint = { $part ->
    [person] З одягом і тим, що вони тримають
    [head] Волосся, обличчя, капелюхи та окуляри, без шиї
    [hair] Також бороди, якщо вони довгі
    [clothes] Усе, що вони носять
    [face-skin] Без очей, брів і рота, наприклад щоб згладити її
    [body-skin] Шия, руки, кисті та ноги
    [eyes] Усе між повіками обох очей
    [irises] Кольорова частина обох очей із зіницями
    [eyebrows] Обидві брови
    [lips] Без внутрішньої частини рота
   *[teeth] Внутрішня частина відкритого рота
}
# Also the "People" menu button of the layers panel.
develop-people-name = Люди
develop-people-retouch-label = Ретуш
develop-people-remove-blemishes = Прибрати недоліки
develop-people-remove-blemishes-hint = Виправити прищі та маленькі плями на обличчях. Потім ви можете змінити кожне виправлення
develop-people-remove-red-eyes = Прибрати червоні очі
develop-people-remove-red-eyes-hint = Зробити темними зіниці, які червоні від спалаху
# { $retouch } is a stable select key. The English branches are
# byte-identical to Retouch::name, which stays the stored layer name.
develop-retouch-name = { $retouch ->
    [smooth-skin] Згладити шкіру
    [brighten-eyes] Освітлити очі
   *[whiten-teeth] Відбілити зуби
}
# { $retouch } is a stable select key, shared with develop-retouch-name. The
# smooth-skin text came from a Rust line-continuation literal; the whitespace
# is byte-identical.
develop-retouch-hint = { $retouch ->
    [smooth-skin] Додати шар, який робить шкіру рівнішою та зберігає її пори. Змініть його на вкладці «Деталі»
    [brighten-eyes] Додати шар, який робить усі очі світлішими та чіткішими
   *[whiten-teeth] Додати шар, який робить зуби світлішими та менш жовтими
}
develop-people-choose = Вибрати людей…
develop-people-choose-hint = Знайти людей на цій фотографії знову, щоб вибрати лише деяких
develop-people-everyone = Усі
develop-people-everyone-hint = Вибрати ці частини всіх людей
develop-people-person-hint = Вибрати лише цю людину. Натисніть на інших, щоб додати їх
# { $number } is the numeric 1-based index of the portrait.
develop-people-person-number = Людина { $number }

# The node view. The window title is display-only; the window keeps the
# stable identity salt "Nodes" in node_view.rs.
develop-nodes-title = Вузли
develop-nodes-photo = Фотографія
develop-nodes-look = Вигляд
develop-nodes-result = Результат
develop-nodes-mask = Маска
develop-nodes-drag-layer-hint = Перетягніть його на інший шар, щоб змінити порядок
develop-nodes-drag-mask-hint = Перетягніть його на інший шар, щоб використати там. Якщо той має маску, вони обмінюються
# The node summary wrappers take each part as a complete message or raw value
# in a named argument, so translations reorder the parts instead of
# assembling fragments; a single part needs no wrapper.
develop-nodes-summary-two = { $first } · { $second }
develop-nodes-summary-three = { $first } · { $second } · { $third }
# { $count } is the numeric number of layers in the group.
develop-nodes-layer-count = { $count ->
    [one] { $count } шар
    [few] { $count } шари
    [many] { $count } шарів
   *[other] { $count } шару
}
develop-nodes-mask-empty = Порожня
# { $shape } is the display name of the first mask component, formatted as a
# complete message; { $count } is the numeric number of the other ones.
develop-nodes-mask-summary = { $shape } + { $count }

# Shared selects of the layers and mask UI. The English branches are
# byte-identical to the previous Debug and literal texts.
# { $mode } is a stable select key of a blend mode.
develop-blend-mode-name = { $mode ->
    [normal] Нормальний
    [multiply] Множення
    [screen] Екран
    [overlay] Накладення
    [soft-light] М’яке світло
    [hard-light] Жорстке світло
    [color] Колір
    [luminosity] Світність
    [hue] Тон
    [saturation] Насиченість
    [difference] Різниця
    [lighter-color] Світліший колір
   *[darker-color] Темніший колір
}
# { $combine } is a stable select key of a mask combine mode.
develop-mask-combine-name = { $combine ->
    [add] Додати
    [subtract] Відняти
   *[intersect] Перетнути
}
# { $shape } is a stable select key of a mask shape or area tool; { $parts }
# is the display name of the people parts, formatted as a complete message
# and used only by the people branch. The English branches are byte-identical
# to shape_name, which stays the stored functional name.
develop-mask-shape-name = { $shape ->
    [linear-gradient] Лінійний градієнт
    [radial-gradient] Радіальний градієнт
    [brightness-range] Діапазон яскравості
    [color-range] Діапазон кольору
    [color-wheel] Колірне коло
    [brush] Пензель
    [subject] Об’єкт
    [people] { $parts }
    [sky] Небо
    [ai-subject] Об’єкт ШІ
   *[ai-sky] Небо ШІ
}

# Statuses of the layers, areas, people, and nodes. Counts are numeric
# arguments with plurals or stable select keys; names are raw values.
# { $count } is the numeric number of deleted layers.
develop-status-layers-deleted = Видалено { $count ->
    [one] { $count } шар
    [few] { $count } шари
    [many] { $count } шарів
   *[other] { $count } шару
}
# { $count } is the numeric number of duplicated layers.
develop-status-layers-duplicated = Дубльовано { $count ->
    [one] { $count } шар
    [few] { $count } шари
    [many] { $count } шарів
   *[other] { $count } шару
}
# { $count } is the numeric number of grouped layers.
develop-status-layers-grouped = Згруповано { $count ->
    [one] { $count } шар
    [few] { $count } шари
    [many] { $count } шарів
   *[other] { $count } шару
}
develop-status-group-dissolved = Групу розформовано
# { $name } is the raw name of the added layer.
develop-status-layer-added = Додано шар: { $name }
develop-status-looking-for-subject = Пошук об’єкта…
develop-status-subject-selected = Об’єкт вибрано. Покращте його більшою кількістю рамок або пензлем
develop-status-looking-for-sky = Пошук неба…
develop-status-sky-selected = Небо вибрано. Покращте його пензлем
# Also the label while the people mask searches in the people tool.
develop-status-looking-for-people = Пошук людей…
# { $found-kind } is a stable select key ("none"/"one"/"many"); { $count } is
# the numeric number of faces and is used only by the many branch.
develop-status-faces-found = { $found-kind ->
    [none] Облич не знайдено
    [one] Знайдено одне обличчя
   *[many] Знайдено облич: { $count }
}
develop-status-no-face-found = Обличчя не знайдено. Перевірте, чи вибрано правильні елементи
# { $name } is the raw stored name of the selected parts.
develop-status-parts-selected = Вибрано: { $name }. Виберіть більше частин праворуч
# { $moved-kind } is a stable select key ("exchanged"/"moved").
develop-status-mask-moved = { $moved-kind ->
    [exchanged] Обміняно маски обох шарів
   *[moved] Переміщено маску до іншого шару
}

# Errors of the layers, areas, people, and nodes. Structured service and task
# errors map at the app boundary; unmapped diagnostics stay raw technical
# details after the colon, byte-identical to the old contexts.
develop-error-layers-delete = Не вдалося видалити шари: { $technical-details }
develop-error-layers-duplicate = Не вдалося дублювати шари: { $technical-details }
develop-error-layers-toggle = Не вдалося перемкнути шари: { $technical-details }
develop-error-layers-group = Не вдалося згрупувати шари: { $technical-details }
develop-error-layers-ungroup = Не вдалося розгрупувати: { $technical-details }
# Shared by the layers panel and the node view.
develop-error-layer-toggle = Не вдалося перемкнути шар: { $technical-details }
# Shared by the layers panel and the node view.
develop-error-layer-move = Не вдалося перемістити шар: { $technical-details }
develop-error-layer-color-tag = Не вдалося встановити кольорову мітку: { $technical-details }
develop-error-layer-thumbnail = Не вдалося відобразити мініатюру шару: { $technical-details }
develop-error-layer-rename = Не вдалося перейменувати шар: { $technical-details }
develop-error-layer-opacity = Не вдалося встановити непрозорість: { $technical-details }
develop-error-layer-blend-mode = Не вдалося встановити режим накладання: { $technical-details }
develop-error-layer-adjustments = Не вдалося змінити налаштування: { $technical-details }
develop-error-mask-combine = Не вдалося встановити режим поєднання: { $technical-details }
develop-error-mask-remove = Не вдалося вилучити маску: { $technical-details }
develop-error-mask-feather = Не вдалося встановити розмиття: { $technical-details }
develop-error-mask-edge-smoothness = Не вдалося встановити гладкість краю: { $technical-details }
develop-error-mask-density = Не вдалося встановити щільність: { $technical-details }
develop-error-mask-invert = Не вдалося інвертувати маску: { $technical-details }
# Shared by the layers panel, the area tools, and the people tool.
develop-error-mask-change = Не вдалося змінити маску: { $technical-details }
develop-error-mask-clear-strokes = Не вдалося очистити штрихи: { $technical-details }
develop-error-mask-add = Не вдалося додати маску: { $technical-details }
develop-error-layer-add = Не вдалося додати шар: { $technical-details }
develop-error-range-color-pick = Не вдалося вибрати колір діапазону: { $technical-details }
# Shared by the area tools and the people tool.
develop-error-nothing-selected = Нічого не вибрано: { $technical-details }
develop-error-nothing-changed = Нічого не змінено: { $technical-details }
develop-error-mask-move = Не вдалося перемістити маску: { $technical-details }

# The crop tool. Fixed ratio names are raw numeric readouts in Rust
# ("{long} : {short}"), so only the worded ones are catalog messages.
develop-crop-ratio-label = Співвідношення
develop-crop-ratio-free = Вільне
develop-crop-ratio-original = Оригінальне
develop-crop-swap = Поміняти
develop-crop-swap-hint = Поміняти ширину та висоту
develop-crop-straighten = Вирівняти
develop-crop-perspective-vertical = Вертикальна
develop-crop-perspective-horizontal = Горизонтальна
# The turn buttons keep their icons in the catalog message, so Rust does not
# assemble the icon and the word from fragments.
develop-crop-turn-left = ⟲ Ліворуч
develop-crop-turn-left-hint = Повернути на 90° проти годинникової стрілки
develop-crop-turn-right = ⟳ Праворуч
develop-crop-turn-right-hint = Повернути на 90° за годинниковою стрілкою
develop-crop-flip = Віддзеркалити
develop-crop-flip-hint = Поміняти ліворуч і праворуч
develop-crop-reset = Скинути
develop-crop-reset-hint = Показати всю фотографію такою, якою її знято
# Shared by the crop and the repair tool.
develop-done = Готово
develop-crop-done-hint = Закрити інструмент кадрування (Enter)
develop-crop-straighten-by-lines = Вирівняти за лініями
# { $upright } is a stable select key ("level"/"vertical"/"full"). The hints
# are complete messages: the previous ", by lines that are found in it" suffix
# is part of each branch, not assembled in Rust.
develop-crop-upright-name = { $upright ->
    [level] Рівень
    [vertical] Вертикаль
   *[full] Повна
}
develop-crop-upright-hint = { $upright ->
    [level] Лише повернути фотографію за лініями, знайденими в ній
    [vertical] Зробити стіни та інші вертикальні лінії паралельними за лініями, знайденими в ній
   *[full] Зробити вертикальні та горизонтальні лінії паралельними за лініями, знайденими в ній
}
develop-crop-draw-lines = Намалювати лінії
# The previous Rust line-continuation literal is byte-identical here.
develop-crop-draw-lines-hint = Малюйте вздовж країв, які мають бути вертикальними або горизонтальними. Одна лінія повертає фотографію. Дві одного виду також виправляють перспективу
develop-crop-remove-lines = Вилучити лінії
develop-crop-remove-lines-hint = Фотографія залишається як є
develop-status-crop-line-too-strong = Ця лінія потребувала б надто сильної корекції
develop-status-looking-for-lines = Пошук ліній…
develop-status-photo-straightened = Фотографію вирівняно

# The repair tool.
develop-error-repairs-place = Не вдалося розмістити виправлення: { $technical-details }
develop-error-repair-move = Не вдалося перемістити виправлення: { $technical-details }
develop-error-repair-source-move = Не вдалося перемістити джерело: { $technical-details }
develop-error-nothing-repaired = Нічого не виправлено: { $technical-details }
develop-error-repair-delete = Не вдалося видалити виправлення: { $technical-details }
develop-status-repair-deleted = Виправлення видалено
develop-error-repair-change = Не вдалося змінити виправлення: { $technical-details }
# { $number } is the raw 1-based index of the selected repair, { $count } the
# raw total number of repairs.
develop-repair-selected = Виправлення { $number } з { $count }
develop-repair-new = Нові виправлення
# { $kind } is a stable select key ("heal"/"clone"/"red-eye").
develop-repair-kind-name = { $kind ->
    [heal] Загоїти
    [clone] Клонувати
   *[red-eye] Червоне око
}
develop-repair-kind-hint = { $kind ->
    [heal] Використати структуру іншої частини з кольором і яскравістю навколо плями
    [clone] Скопіювати іншу частину як є
   *[red-eye] Зробити червону зіницю темною. Усе інше в колі залишається
}
develop-repair-size = Розмір
develop-repair-softness = М’якість
develop-repair-other-source = Інше джерело
develop-repair-other-source-hint = Використати іншу частину фотографії. Ви також можете перетягнути біле коло
# Combined with its shortcut by shortcut-hint, like the toolbar hints.
develop-repair-delete-hint = Видалити це виправлення
develop-repair-delete-all = Видалити все
develop-error-repairs-delete = Не вдалося видалити виправлення: { $technical-details }
# { $count } is the raw number of deleted repairs. The previous English used
# the plural for every count, also for one; that output stays byte-identical.
develop-status-repairs-deleted = Видалено виправлень: { $count }
develop-repair-note = Виправлення змінюють фотографію під усіма шарами та налаштуваннями.

# The repair search.
develop-repair-search-dust = Пил
develop-repair-search-sensitivity = Чутливість
develop-repair-search-dust-hint = Виправити маленькі темні плями на гладких ділянках, наприклад на небі
develop-repair-search-find-dust = Знайти пил
develop-repair-search-skin = Шкіра
# The previous Rust line-continuation literal is byte-identical here.
develop-repair-search-blemishes-hint = Виправити прищі та маленькі плями на обличчях. Темні родимки залишаються. Натисніть на коло, щоб змінити або видалити виправлення
develop-repair-search-find-blemishes = Знайти недоліки
develop-repair-search-eyes = Очі
develop-repair-search-red-eyes-hint = Зробити темними зіниці, які червоні від спалаху. Щоб виправити одне вручну, виберіть «Червоне око» вище та натисніть на нього
develop-repair-search-find-red-eyes = Знайти червоні очі
develop-repair-search-all = Усі виправлення
develop-repair-search-copy = Копіювати
develop-repair-search-copy-hint = Для інших фотографій з тим самим пилом. Щоб вставити в кілька фотографій, виберіть їх у Бібліотеці та клацніть правою кнопкою одну з них
develop-repair-search-paste = Вставити
develop-repair-search-paste-hint = Виправити ті самі місця матриці камери на цій фотографії
develop-status-looking-for-dust = Пошук пилу…
develop-status-looking-for-blemishes = Пошук недоліків…
develop-status-looking-for-red-eyes = Пошук червоних очей…
develop-status-pasting-repairs = Вставлення виправлень…
develop-status-no-repairs-to-copy = Нічого копіювати. Червоні очі на інших фотографіях в іншому місці
# { $count } is the raw number of copied repairs.
develop-status-repairs-copied = { $count ->
    [one] Скопійовано { $count } виправлення
    [few] Скопійовано { $count } виправлення
    [many] Скопійовано { $count } виправлень
   *[other] Скопійовано { $count } виправлення
}
develop-error-repairs-find = Не вдалося знайти виправлення: { $technical-details }
# The search results are complete messages with raw numeric arguments, so a
# cached status renders again in another catalog. { $outside } is the raw
# number of found repairs without a source; the previous English used no noun
# for it, and that stays byte-identical.
develop-status-no-red-eyes-found = Червоних очей не знайдено
develop-status-no-red-eyes-found-with-outside = Червоних очей не знайдено. Не помістилося на цій фотографії: { $outside }
develop-status-nothing-new-to-repair = Нічого нового виправляти
develop-status-nothing-new-to-repair-with-outside = Нічого нового виправляти. Не помістилося на цій фотографії: { $outside }
develop-status-repairs-added = { $count ->
    [one] Додано { $count } виправлення
    [few] Додано { $count } виправлення
    [many] Додано { $count } виправлень
   *[other] Додано { $count } виправлення
}
develop-status-repairs-added-with-outside = { $count ->
    [one] Додано { $count } виправлення. Не помістилося на фотографії: { $outside }
    [few] Додано { $count } виправлення. Не помістилося на фотографії: { $outside }
    [many] Додано { $count } виправлень. Не помістилося на фотографії: { $outside }
   *[other] Додано { $count } виправлення. Не помістилося на фотографії: { $outside }
}
# { $count } is the raw number of photos to repair.
develop-status-repairing-photos = { $count ->
    [one] Виправляється { $count } фотографія…
    [few] Виправляються { $count } фотографії…
    [many] Виправляється { $count } фотографій…
   *[other] Виправляється { $count } фотографії…
}
# Shared by pasting into the open photo and into library photos.
develop-error-repairs-paste = Не вдалося вставити виправлення: { $technical-details }
# The copy report for library photos. { $changed } is the raw number of
# changed photos, { $outside } of repairs without a source, { $failed } of
# failed photos. Each combination is a complete message; the previous English
# assembled them from fragments.
develop-status-repairs-pasted = { $changed ->
    [one] Виправлено { $changed } фотографію
    [few] Виправлено { $changed } фотографії
    [many] Виправлено { $changed } фотографій
   *[other] Виправлено { $changed } фотографію
}
develop-status-repairs-pasted-with-outside = { $changed ->
    [one] Виправлено { $changed } фотографію
    [few] Виправлено { $changed } фотографії
    [many] Виправлено { $changed } фотографій
   *[other] Виправлено { $changed } фотографію
}. Не помістилося на фотографії: { $outside ->
    [one] { $outside } виправлення
    [few] { $outside } виправлення
    [many] { $outside } виправлень
   *[other] { $outside } виправлення
}
develop-status-repairs-pasted-with-failed = { $changed ->
    [one] Виправлено { $changed } фотографію
    [few] Виправлено { $changed } фотографії
    [many] Виправлено { $changed } фотографій
   *[other] Виправлено { $changed } фотографію
}. З помилкою: { $failed ->
    [one] { $failed } фотографія
    [few] { $failed } фотографії
    [many] { $failed } фотографій
   *[other] { $failed } фотографії
}
develop-status-repairs-pasted-with-outside-and-failed = { $changed ->
    [one] Виправлено { $changed } фотографію
    [few] Виправлено { $changed } фотографії
    [many] Виправлено { $changed } фотографій
   *[other] Виправлено { $changed } фотографію
}. Не помістилося на фотографії: { $outside ->
    [one] { $outside } виправлення
    [few] { $outside } виправлення
    [many] { $outside } виправлень
   *[other] { $outside } виправлення
}. З помилкою: { $failed ->
    [one] { $failed } фотографія
    [few] { $failed } фотографії
    [many] { $failed } фотографій
   *[other] { $failed } фотографії
}

# The canvas and its zoom. { $kind } is a stable select key ("fit"/"scale");
# { $percent } is the raw numeric readout, formatted in Rust ("{:.0}") so it
# stays byte-identical; the catalog supplies the wording around it.
develop-canvas-zoom = { $kind ->
    [fit] Вписати { $percent }%
   *[scale] { $percent }%
}
develop-canvas-zoom-in-hint = Збільшити (коліщатко прокрутки)
develop-canvas-fit-hint = Вписати у вікно (двічі клацніть фотографію)
develop-canvas-zoom-out-hint = Зменшити (коліщатко прокрутки)
# The empty canvas reuses develop-no-photo-open for its label.
develop-canvas-choose-in-library = Виберіть одну в Бібліотеці

# The focus mode. { $name } is the raw stored filename of the shown photo.
# The separator and wording come from the catalog, not from Rust fragments.
develop-focus-opening = { $name }  ·  Відкриття…
# { $zoom } is the complete zoom message, formatted as a named argument.
develop-focus-zoom = { $name }  ·  { $zoom }
develop-focus-before = До
develop-focus-before-hint = Показати фотографію без редагувань
develop-focus-compare-hint = Ліворуч без редагувань, праворуч із редагуваннями
# Combined with its shortcut by shortcut-hint, like the toolbar hints.
develop-focus-show-panels = Показати панелі знову
# { $hint } is the complete shortcut hint, formatted as a named argument; the
# previous Rust concatenation appended " or Esc" to it.
develop-focus-exit = Вийти
develop-focus-exit-hint = { $hint } або Esc

# The focus points.
develop-focus-points-name = Точки фокусування
develop-focus-points-hint = Показати, на чому сфокусувалася камера
develop-focus-points-unavailable = Камера не зберегла точок фокусування в цій фотографії

# The camera JPEG.
develop-camera-jpeg-name = JPEG камери
develop-camera-jpeg-hint = Показати JPEG, який зробила камера, без ваших редагувань
develop-camera-jpeg-opening = Відкриття JPEG…
develop-error-camera-jpeg-cannot-show = JPEG неможливо показати: { $technical-details }
develop-error-camera-jpeg-show = Не вдалося показати JPEG: { $technical-details }

# The loupe. The "100%" corner label is a pure numeric readout and stays raw.
develop-loupe-hint = Перетягніть, щоб побачити іншу частину, або натисніть на фотографію
develop-error-loupe-update = Не вдалося оновити вигляд 100%: { $technical-details }

# The filmstrip. All counts and dimensions are raw numbers.
develop-filmstrip-empty = Бібліотека не показує фотографій
# { $position } is the raw 1-based position, { $count } the raw number of photos.
develop-filmstrip-position = { $position } з { $count }
# { $name } is the raw filename, { $variant } the raw copy number.
develop-filmstrip-variant = { $name }, копія { $variant }
# { $cropped } is a stable select key ("cropped"/"neutral"); { $width } and
# { $height } are the raw pixel dimensions.
develop-filmstrip-size = { $cropped ->
    [cropped] { $width } × { $height }, кадрувано
   *[neutral] { $width } × { $height }
}

# The Develop tool bar. { $tool } is a stable select key of the button name.
# Names with their own messages reuse them: People (develop-people-name),
# Before (develop-focus-before), Compare (library-compare), Undo and Redo
# (library-undo, library-redo).
develop-tool-name = { $tool ->
    [cursor] Курсор
    [repair] Ретуш
    [gray] Сірий
    [brush] Пензель
    [linear] Лінійний
    [radial] Радіальний
    [brightness] Яскравість
    [color] Колір
    [wheel] Коло
    [subject] Об’єкт
    [dodge] Освітлення
    [sky] Небо
   *[filmstrip] Стрічка
}
# Plain help messages, combined with their shortcut by shortcut-hint.
develop-tool-cursor-help = Вибирайте шари та перетягуйте маркери маски
develop-tool-repair-help = Прибрати пил, недоліки та тонкі лінії
develop-tool-grey-help = Натисніть на щось, що має бути нейтрально сірим, щоб встановити баланс білого
develop-tool-dodge-help = Освітлення та затемнення: малюйте частини фотографії світлішими або темнішими, потроху
develop-tool-compare-hint = Розділений вигляд: ліворуч без редагувань, праворуч із редагуваннями. Перетягніть розділювач
develop-tool-filmstrip-hint = Показати фотографії Бібліотеки знизу
develop-tool-export-hint = Додати відкриту фотографію до черги експорту
develop-tool-export-name = Експорт
develop-tool-mask-name = Маска
develop-tool-people-select-label = Вибрати
# Help messages with the mask suffix. { $command } is the raw formatted COMMAND
# modifier; { $shortcut } is the raw formatted key of the action. The bound and
# unbound variants are separate complete messages, so no prelocalized fragment
# is passed into another sentence. The line break after the first line is part
# of the message, byte-identical to the previous Rust "\n".
develop-tool-brush-help = Малюйте область, яку змінює шар ({ $shortcut }).
    Додає до маски вибраного шару. Якщо вибрано тло, вона створює шар ({ $command }+Z вилучає його).
develop-tool-brush-help-no-shortcut = Малюйте область, яку змінює шар.
    Додає до маски вибраного шару. Якщо вибрано тло, вона створює шар ({ $command }+Z вилучає його).
develop-tool-linear-help = Перетягніть на фотографії для градієнта від одного боку до іншого.
    Додає до маски вибраного шару. Якщо вибрано тло, вона створює шар ({ $command }+Z вилучає його).
develop-tool-radial-help = Перетягніть на фотографії для круглого градієнта.
    Додає до маски вибраного шару. Якщо вибрано тло, вона створює шар ({ $command }+Z вилучає його).
develop-tool-brightness-help = Натисніть на фотографію, щоб вибрати все з такою яскравістю.
    Додає до маски вибраного шару. Якщо вибрано тло, вона створює шар ({ $command }+Z вилучає його).
develop-tool-color-help = Натисніть на фотографію, щоб вибрати все з таким кольором.
    Додає до маски вибраного шару. Якщо вибрано тло, вона створює шар ({ $command }+Z вилучає його).
develop-tool-wheel-help = Виберіть діапазон кольорів у колірному колі.
    Додає до маски вибраного шару. Якщо вибрано тло, вона створює шар ({ $command }+Z вилучає його).
develop-tool-subject-help = Намалюйте рамку навколо чогось, щоб вибрати це.
    Додає до маски вибраного шару. Якщо вибрано тло, вона створює шар ({ $command }+Z вилучає його).
develop-tool-sky-help = Виберіть небо без його відблисків.
    Додає до маски вибраного шару. Якщо вибрано тло, вона створює шар ({ $command }+Z вилучає його).
develop-tool-people-help = Ретушуйте людей або вибирайте їхнє волосся, шкіру, очі чи інші частини.
    Вибір додає до маски вибраного шару. Якщо вибрано тло, він створює шар ({ $command }+Z вилучає його).
develop-tool-mask-help = Зафарбуйте маску вибраного шару червоним ({ $shortcut }).
    Шари без будь-яких змін завжди її показують.
develop-tool-mask-help-no-shortcut = Зафарбуйте маску вибраного шару червоним.
    Шари без будь-яких змін завжди її показують.

# Print module. Product names, printer names, paper and photo size names,
# units, and symbolic glyphs are not translated.
print-no-photos = Виберіть фотографії в Бібліотеці або відкрийте одну в Обробці, щоб надрукувати.
print-photos-not-loaded = Не вдалося завантажити вибрані фотографії.
print-photos-to-print = Фотографії для друку:
print-photo-number = Фотографія { $number }
print-save-as-pdf = Зберегти як PDF…
print-print = Друк
print-presets-title = Пресети
print-my-presets = Мої пресети
print-save-as-preset = Зберегти як пресет…
print-save-as-preset-hint = Зберегти поточні налаштування, щоб використати їх знову
# { $name } is the raw preset name.
status-print-preset-deleted = Видалено пресет друку «{ $name }»
error-print-presets-save = Не вдалося зберегти пресети: { $technical-details }
status-print-preset-saved = Збережено пресет друку «{ $name }»
print-preset-new-name = Нова назва для «{ $name }»
print-preset-name-label = Назва пресету
print-preset-name-taken = Інший пресет має таку назву
status-print-preset-renamed = Перейменовано пресет друку на «{ $name }»
print-printer = Принтер
print-no-printers = Принтерів не знайдено. Натомість збережіть як PDF.
print-choose-printer = Виберіть принтер
print-printer-default = { $name } (типовий)
print-copies = Копії:
print-layout = Макет
print-template = Шаблон
print-layout-template = { $template ->
    [single-image] Одне зображення
    [contact-sheet] Контактний аркуш
   *[picture-package] Пакет зображень
}
print-rotate-to-fit = Повернути, щоб вмістити
print-alignment = Вирівнювання
print-alignment-value = { $alignment ->
   *[center] По центру
    [top-left] Ліворуч угорі
}
# Widget prefixes keep their trailing space inside a string literal.
print-rows-prefix = { "Рядки: " }
print-columns-prefix = { "Стовпці: " }
print-spacing-prefix = { "Інтервал: " }
print-cells = Комірки:
print-cell-size = { $width }×{ $height } mm
print-add-cell = + Додати комірку
print-page = Сторінка
print-paper = Папір
print-paper-custom = Власний
print-orientation = Орієнтація
print-orientation-value = { $orientation ->
   *[portrait] Книжкова
    [landscape] Альбомна
}
print-margins = Поля (mm):
print-margin-side = { $side ->
    [top] { "В " }
    [right] { "П " }
    [bottom] { "Н " }
   *[left] { "Л " }
}
print-output = Вивід
print-dpi-prefix = { "DPI: " }
print-sharpening = Різкість
print-sharpening-value = { $preset ->
    [none] Немає
    [print-glossy] Друк на глянці
    [print-matte] Друк на матовому
   *[screen] Екран
}
print-sharpening-amount = Сила
print-nothing-to-preview = Немає чого показати в попередньому перегляді.
print-page-of = Сторінка { $current } з { $total }
print-guides = Напрямні
print-choose-printer-first = Спочатку виберіть принтер.
print-printer-gone = Принтер зник. Виберіть інший.
print-file-filter-pdf = PDF
print-preset-changed-label = { "* " }{ $name }
print-preset-update = Оновити поточними налаштуваннями
print-preset-rename-menu = Перейменувати…
print-preset-changed-hint = Налаштування відтоді змінилися. Натисніть, щоб знову використати пресет.
print-preset-apply-hint = Натисніть, щоб застосувати цей пресет

# Export module. Format and color space names, paths, and units are not translated.
export-format-dng = DNG (копія оригіналу)
export-format-unknown = Невідомий
export-overwrite-policy = { $policy ->
   *[ask] Запитати
    [rename] Перейменувати
    [skip] Пропустити
    [overwrite] Перезаписати
}
export-status-wait-finished = Зачекайте, доки поточний експорт завершиться, або зупиніть його
export-status-dropped = { $count ->
    [one] { $count } фотографія звідси, ще без файла: більше не в черзі
    [few] { $count } фотографії звідси, ще без файла: більше не в черзі
    [many] { $count } фотографій звідси, ще без файла: більше не в черзі
   *[other] { $count } фотографії звідси, ще без файла: більше не в черзі
}
export-status-preset-missing = Пресет експорту «{ $name }» проєкту більше не існує
# { $filename } is raw. { $copy-kind } is zero or nonzero and gates the raw
# { $copy } variant number. { $project-kind } is same or different.
export-status-queued = { $filename }{ $copy-kind ->
    [zero] { "" }
   *[nonzero] , копія { $copy }
} додано до черги експорту: { $count ->
    [one] { $count } фотографія
    [few] { $count } фотографії
    [many] { $count } фотографій
   *[other] { $count } фотографії
}{ $project-kind ->
    [same] { "" }
    [folder] . Проєкт першої фотографії визначає теку та водяний знак
   *[different] . Проєкт першої фотографії визначає водяний знак
}
export-status-queued-already = { $filename }{ $copy-kind ->
    [zero] { "" }
   *[nonzero] , копія { $copy }
} вже в черзі експорту
export-status-left-over = { $count ->
    [one] { $count } фотографія лишилася від попереднього експорту. Очистьте чергу, щоб експортувати інші
    [few] { $count } фотографії лишилися від попереднього експорту. Очистьте чергу, щоб експортувати інші
    [many] { $count } фотографій лишилося від попереднього експорту. Очистьте чергу, щоб експортувати інші
   *[other] { $count } фотографії лишилося від попереднього експорту. Очистьте чергу, щоб експортувати інші
}
export-queue-header = { $count ->
    [one] { $count } фотографія в черзі
    [few] { $count } фотографії в черзі
    [many] { $count } фотографій у черзі
   *[other] { $count } фотографії в черзі
}
export-queue-clear = Очистити
export-queue-empty = Немає фотографій у черзі. Виберіть «Експорт» в Обробці або в Бібліотеці.
export-queue-remove-hint = Вилучити з черги. Фотографія лишається в бібліотеці
export-queue-photo-label-copy = { $filename }, копія { $number }
export-action-publish = Опублікувати…
export-action-export-and-publish = Експортувати й опублікувати…
export-action-publish-hint = Спочатку запитує галерею та те, що можуть відвідувачі
export-action-not-ready-hint = Спочатку поставте фотографії в чергу та виберіть, куди їх зберегти
export-action-export = Експорт
export-action-export-hint = Експортувати фотографії з черги
export-camera-jpeg = JPEG камери для пар RAW+JPEG
export-camera-jpeg-publish-hint = Публікує JPEG, який зробила камера, без ваших редагувань
export-camera-jpeg-hint = Експортує JPEG, який зробила камера, без ваших редагувань, але з усіма налаштуваннями нижче. Інші фотографії експортуються як завжди.
export-camera-jpeg-disabled-hint = Копії оригіналу — це завжди файл RAW
export-watermark = Водяний знак
export-file = Файл
export-format = Формат
export-quality = Якість
export-lossless = Без втрат
export-lossless-hint = Зберігає кожен піксель як є. Файли значно більші
export-bit-depth = Глибина кольору
export-bit-depth-value = { $depth ->
    [bits-8] 8 біт
   *[bits-16] 16 біт
}
export-hdr-color-space-hint = Колірний простір: Rec. 2020, 10 біт
export-hdr-jpeg-hint = Файл також містить звичайну фотографію, тож виглядає правильно всюди. Програми та екрани з HDR показують яскравіші світлі ділянки (Ultra HDR, ISO 21496-1).
export-hdr-avif-hint = Файл містить лише яскравішу фотографію (HDR10). Програми без HDR можуть показувати її занадто темною або занадто світлою. Файли JPEG виглядають правильно всюди.
export-hdr = HDR: світлі ділянки яскравіші за білий
export-hdr-disabled-hint = Спочатку виберіть колірний простір замість власного профілю
export-color-space = Колірний простір
export-profile = Профіль…
export-profile-hint = Використати файл ICC для RGB або CMYK, наприклад профіль вашої друкарні.
export-intent = Призначення
export-intent-hint = Що відбувається з кольорами, які неможливо надрукувати. Перцептивне стискає всі кольори, щоб звільнити для них місце, а відносне колориметричне лише обрізає їх. Профілі без таблиць завжди роблять останнє.
export-status-cmyk-profile = Цей профіль призначений для CMYK. Він працює з файлами JPEG і TIFF
error-export-profile = Профіль неможливо використати: { $technical-details }
export-size = Розмір
export-resize = Змінити розмір
export-enlarge-hint = Фотографії, менші за вибраний розмір, отримують нові деталі від мережі на цьому комп’ютері, до чотирьох ширин. Із графічним процесором це триває секунди для кожної фотографії, без нього — хвилини
export-enlarge-no-size = Виберіть розмір, щоб збільшувати фотографії
export-sharpen-for = Різкість для
export-sharpen-preset = { $preset ->
    [off] Вимкнено
    [screen] Екран
    [print-glossy] Друк на глянці
   *[print-matte] Друк на матовому
}
export-amount = Сила
export-metadata = Метадані
export-metadata-copy-hint = Копія оригіналу зберігає всі свої метадані, включно з власними полями та місцем розташування. Вибір метаданих експорту не застосовується.
error-export-metadata-fields = Не вдалося перелічити власні поля метаданих: { $technical-details }
export-metadata-include = Включити
export-metadata-choice = { $choice ->
   *[all] Усі
    [none] Нічого
    [custom] Власний
}
export-metadata-camera = Камера, експозиція та дата
export-metadata-location = Місце розташування (GPS)
export-metadata-description = Заголовок і підпис
export-metadata-comments = Коментарі
export-metadata-copyright = Авторські права та автор
export-metadata-keywords = Ключові слова
export-metadata-rating = Рейтинг і кольорова мітка
export-metadata-edits = Редагування Lumenark
export-metadata-edits-hint = Інші можуть побачити, як ви редагували фотографію
export-metadata-custom-fields = Власні поля метаданих
export-metadata-no-custom-fields = Власних полів поки немає. Ви можете додати їх у Налаштуваннях, на сторінці «Метадані».
export-metadata-select-all = Вибрати все
export-metadata-select-none = Не вибирати нічого
export-watermark-copy-hint = Копія оригіналу не має водяного знака.
export-watermark-project-hint = Проєкт цих фотографій має власний водяний знак, який використовується натомість.
export-save-to = Зберегти в
export-destination = { $destination ->
    [folder] Одна тека
    [library-folders] Теки, як у Бібліотеці
   *[originals] Поруч з оригіналами
}
export-destination-library-folders-hint = Кожна фотографія потрапляє в теку, як її віртуальна, всередині вибраної теки. Фотографія в кількох віртуальних теках експортується один раз.
export-destination-originals-hint = Кожна фотографія потрапляє в теку свого оригіналу. Файли там ніколи не замінюються.
export-if-file-exists = Якщо файл існує
export-folder = Тека
export-choose-folder = Вибрати…
export-no-folder-chosen = Теку не вибрано
export-only-for-project = Лише для цих фотографій, бо їхній проєкт має власну теку на диску.
# { $kind } is full, long-edge, width, height, or percent. { $pixels } and
# { $percent } are raw numbers; the unused one is 0.
export-resize-label = { $kind ->
    [full] Повна роздільність
    [long-edge] Довгий край { $pixels } px
    [width] Ширина { $pixels } px
    [height] Висота { $pixels } px
   *[percent] { $percent }% від розміру
}
export-own-size-long-edge = Довгий край…
export-own-size-width = Ширина…
export-own-size-height = Висота…
export-own-size-percent = Відсоток…
export-resize-drag-hint-enlarged = Натисніть, щоб ввести число, або перетягніть. Менші фотографії збільшуються за допомогою ШІ
export-resize-drag-hint-not-enlarged = Натисніть, щоб ввести число, або перетягніть. Менші фотографії не збільшуються

# Export run: photo states, progress, summaries, and errors. Paths and stored
# failure reasons are raw data and are not translated.
export-state-waiting = Очікування
export-state-not-exported = Не експортовано
export-state-stopped-hint = Експорт зупинено
export-state-exporting = Експортування…
export-state-exported = Експортовано
export-state-skipped-hint = Файл існує: { $path }
export-state-skipped = Пропущено
export-state-failed = Помилка
export-status-exported-file = Експортовано: { $path }
export-status-skipped-file = Не експортовано, файл існує: { $path }
# { $start } is stopped or finished. Each *-kind is zero or nonzero and gates
# its raw count argument.
export-status-summary = { $start ->
    [stopped] Експорт зупинено
   *[finished] Експорт завершено
}: { $written } експортовано{ $skipped-kind ->
    [zero] { "" }
   *[nonzero] , пропущено: { $skipped }
}{ $failed-kind ->
    [zero] { "" }
   *[nonzero] , з помилкою: { $failed }
}{ $remaining-kind ->
    [zero] { "" }
   *[nonzero] , не експортовано: { $remaining }
}
export-progress-photos = { $done } з { $total }
export-progress-enlarging = { $done } з { $total }, збільшення { $percent }%
error-export-failed = Експорт не вдався: { $technical-details }
error-export-folder-missing = Експорт не вдався: теку { $path } не знайдено. Підключіть її диск або виберіть іншу
export-status-exporting = { $count ->
    [one] Експортується { $count } фотографія…
    [few] Експортуються { $count } фотографії…
    [many] Експортується { $count } фотографій…
   *[other] Експортується { $count } фотографії…
}
export-stopping = Зупинка…
export-stop = Зупинити експорт
export-show = Показати
export-continue = Продовжити експорт
export-continue-hint = Експортувати решту з тими самими налаштуваннями та назвами
export-left-to-export = { $count ->
    [one] Залишилося експортувати { $count } фотографію
    [few] Залишилося експортувати { $count } фотографії
    [many] Залишилося експортувати { $count } фотографій
   *[other] Залишилося експортувати { $count } фотографію
}
error-export-queue-save = Не вдалося зберегти чергу експорту: { $technical-details }
export-stopping-after-current = Зупинка після поточної фотографії…
export-cancel-hint = Зупинитися після поточної фотографії або під час її збільшення. Вже експортовані файли лишаються
export-retry-failed = Повторити невдалі: { $count }
export-retry-remaining = Експортувати решту: { $count }
export-retry-hint = Не включає фотографії, які завершені. Використовує налаштування вище

# Export presets. Preset names, watermark text, and folder paths are raw data.
export-preset-summary-camera-jpeg = JPEG для пар RAW+JPEG
export-preset-summary-enlarges = Менші фотографії збільшуються за допомогою ШІ
export-preset-summary-watermark = Водяний знак: { $text }
export-preset-summary-destination = { $destination ->
    [folder] Зберегти в: одна тека
    [library-folders] Зберегти в: теки, як у Бібліотеці
   *[originals] Зберегти в: поруч з оригіналами
}
export-preset-summary-folder = Тека: { $folder }
# Service-owned built-in Export presets use stable owner-side kinds. The raw
# persisted names and descriptions are not these display messages.
export-builtin-preset-name = { $preset ->
    [original] Оригінал
    [instagram] Instagram
    [web] Web
    [web-webp] Web (WebP)
    [print] Друк
    [print-jpeg] Друк (JPEG)
    [email] Email
   *[dng-archive] DNG (архів)
}
export-builtin-preset-description = { $preset ->
    [original] Повна роздільність, мінімальне стиснення
    [instagram] JPEG 1080 px, оптимізований для соцмереж
    [web] JPEG 2048 px для вебгалерей
    [web-webp] WebP 2048 px для сучасних браузерів
    [print] TIFF повної роздільності, 16 біт, у Adobe RGB
    [print-jpeg] JPEG повної роздільності, якість q95, у Adobe RGB
    [email] JPEG 1024 px для надсилання
   *[dng-archive] Копіювати оригінальний файл RAW як DNG
}
export-presets-title = Пресети
export-my-presets = Мої пресети
export-no-presets = Поки немає. Виберіть налаштування праворуч і збережіть їх.
export-save-as-preset = Зберегти як пресет…
export-save-as-preset-hint = Зберегти налаштування праворуч, щоб використати їх знову
status-export-preset-deleted = Видалено пресет експорту «{ $name }»
error-export-presets-save = Не вдалося зберегти пресети: { $technical-details }
status-export-preset-saved = Збережено пресет експорту «{ $name }»
export-preset-new-name = Нова назва для «{ $name }»
export-preset-name-label = Назва пресету
export-preset-destination-hover = { $destination ->
    [folder] Одна тека
    [library-folders] Теки, як у Бібліотеці
   *[originals] Поруч з оригіналами
}: { $folder }
export-preset-include-destination = Включити місце збереження
export-preset-name-taken = Інший пресет має таку назву
status-export-preset-renamed = Перейменовано пресет експорту на «{ $name }»
error-export-preset-rename = Не вдалося перейменувати пресет: { $technical-details }
export-preset-update = Оновити поточними налаштуваннями
export-preset-rename-menu = Перейменувати…
export-preset-changed-label = { "* " }{ $name }
export-preset-changed-hint = Налаштування відтоді змінилися. Натисніть, щоб знову використати пресет.

# Galleries and publishing. Gallery names, Hub addresses, links, dates, and
# watermark text are raw data and are not translated.
gallery-link-end = { $end ->
    [week] За 7 днів
    [month] За 30 днів
    [three-months] За 90 днів
    [year] За рік
   *[date] У певну дату
}
gallery-visitors-may = Відвідувачі можуть
gallery-rights = { $rights ->
   *[view] Переглядати
    [comment] Коментувати
    [comment-and-rate] Коментувати й оцінювати
}
gallery-rights-view-hint = Бачити фотографії. Ніхто не може їх редагувати.
gallery-rights-comment-hint = Бачити фотографії та писати коментарі. Ніхто не може їх редагувати.
gallery-rights-comment-and-rate-hint = Бачити фотографії, писати коментарі та ставити зірки й кольорові мітки. Ніхто не може їх редагувати.
gallery-bring-back = Повернути в Lumenark
gallery-bring-back-comments = Коментарі
gallery-bring-back-comments-disabled = Відвідувачі не можуть коментувати
gallery-bring-back-ratings = Зірки та кольори
gallery-bring-back-ratings-disabled = Відвідувачі не можуть оцінювати
gallery-link-ends = Посилання закінчується
# The order of year, month, and day must stay.
gallery-date-hint = YYYY-MM-DD
gallery-date-invalid = Введіть день у майбутньому, наприклад 2027-01-31
gallery-publish-heading = { $count ->
    [one] Опублікувати { $count } фотографію
    [few] Опублікувати { $count } фотографії
    [many] Опублікувати { $count } фотографій
   *[other] Опублікувати { $count } фотографію
}
gallery-watermark-value = «{ $text }»
gallery-watermark-none = Немає. Відвідувачі можуть завантажувати зображення без нього
gallery-publish = Опублікувати
gallery-publish-disabled-hint = Спочатку введіть назву та закінчення посилання
gallery-section = Галерея
gallery-new-gallery = Нова галерея
gallery-name = Назва
gallery-name-hint = Її бачать відвідувачі
gallery-send-with = Надіслати разом із фотографіями
gallery-send-with-hint = Усе інше лишається на цьому комп’ютері. Пізніше це змінити не можна.
gallery-metadata-title = Заголовок
gallery-metadata-caption = Підпис
gallery-metadata-capture-time = Час зйомки
gallery-metadata-camera = Камера та експозиція
gallery-metadata-copyright = Автор і авторські права
gallery-metadata-copyright-hint = Усередині зображень. Галерея його не показує
gallery-metadata-location = Місце розташування
gallery-metadata-location-hint = Відвідувачі можуть бачити, де знято фотографії
# { $rights } is a stable key: view, comment, or comment-and-rate. { $end } is
# the raw formatted end date.
gallery-existing-terms = Відвідувачі можуть: { $rights ->
    [view] переглядати
    [comment] коментувати
   *[comment-and-rate] коментувати й оцінювати
}. Посилання закінчується { $end }.
gallery-existing-location-shown = Ця галерея показує місце розташування своїх фотографій.
gallery-existing-location-not-shown = Ця галерея не показує місце розташування своїх фотографій.
gallery-existing-photos-hint = Фотографії, які вже є в цій галереї, отримують нове зображення та зберігають коментарі. Заголовки та інші метадані лишаються такими, якими їх опубліковано.
gallery-estimate-now = Ви можете продовжувати працювати, поки фотографії надсилаються.
gallery-estimate-minutes = { $minutes ->
    [one] Це триває приблизно хвилину, якщо Hub має звичайне обмеження запитів. Ви можете продовжувати працювати та закрити Lumenark. Продовжиться під час наступного запуску.
    [few] Це триває приблизно { $minutes } хвилини, якщо Hub має звичайне обмеження запитів. Ви можете продовжувати працювати та закрити Lumenark. Продовжиться під час наступного запуску.
    [many] Це триває приблизно { $minutes } хвилин, якщо Hub має звичайне обмеження запитів. Ви можете продовжувати працювати та закрити Lumenark. Продовжиться під час наступного запуску.
   *[other] Це триває приблизно { $minutes } хвилини, якщо Hub має звичайне обмеження запитів. Ви можете продовжувати працювати та закрити Lumenark. Продовжиться під час наступного запуску.
}
gallery-export-to = Експортувати в
gallery-export-to-choice = { $choice ->
   *[files] Файли
    [gallery] Галерея
    [both] Обидва
}
gallery-show-galleries = Показати галереї
gallery-pictures = Зображення галереї
gallery-colors-hint = Кольори — sRGB. Оригінали ніколи не надсилаються в галерею.
gallery-status-watermark-location = Водяний знак — у модулі «Експорт» праворуч
error-gallery-edits-save = Фотографії не опубліковано, бо не вдалося зберегти редагування: { $technical-details }
gallery-status-connect-hub = Спочатку підключіться до Lumenark Hub
error-gallery-publish = Фотографії не опубліковано: { $technical-details }
status-gallery-added = { $count ->
    [one] { $count } фотографія
    [few] { $count } фотографії
    [many] { $count } фотографій
   *[other] { $count } фотографії
} додано до галереї «{ $name }»

# Gallery window. Dates and server addresses are raw data.
gallery-state-publishing = { $count ->
    [one] Публікація, залишилася { $count } фотографія
    [few] Публікація, залишилося { $count } фотографії
    [many] Публікація, залишилося { $count } фотографій
   *[other] Публікація, залишилася { $count } фотографія
}
gallery-state-not-finished = Не завершено
gallery-state-ended = Посилання завершено
gallery-state-link-ended-on = Посилання завершилося { $end }
gallery-state-link-works-until = Посилання працює до { $end }
# { $photos } and { $feedback } are raw counts. { $rights } is a stable key:
# view, comment, or comment-and-rate. { $feedback-kind } is zero or nonzero.
gallery-row-summary = { $photos ->
    [one] { $photos } фотографія
    [few] { $photos } фотографії
    [many] { $photos } фотографій
   *[other] { $photos } фотографії
} · Відвідувачі можуть: { $rights ->
    [view] переглядати
    [comment] коментувати
   *[comment-and-rate] коментувати й оцінювати
}{ $feedback-kind ->
    [zero] { "" }
   *[nonzero] { " · " }{ $feedback ->
        [one] Один коментар або оцінка
        [few] { $feedback } коментарі й оцінки
        [many] { $feedback } коментарів і оцінок
       *[other] { $feedback } коментаря й оцінки
    }
}
gallery-copy-link = Копіювати посилання
gallery-open = Відкрити
gallery-stop-publishing = Зупинити публікацію
gallery-continue = Продовжити
gallery-change-terms = Змінити…
gallery-change-terms-hint = Що можуть відвідувачі та коли закінчується посилання
gallery-change-terms-disabled-hint = Можливо, коли посилання існує
gallery-end-link = Завершити посилання…
gallery-give-up = Відмовитися…
gallery-hide-photos = Сховати фотографії
gallery-photos = Фотографії
gallery-retry-failed = Повторити невдалі: { $count }
gallery-retry-hint = Використовує поточні редагування
gallery-take-out = Вилучити…
gallery-take-out-disabled-hint = Спочатку зупиніть публікацію
gallery-status-ended = Галерею завершено. Відвідувачі більше не можуть її відкрити
error-gallery-store-change = Не вдалося зберегти зміну галереї: { $technical-details }
gallery-window-title = Галереї
gallery-no-galleries = Поки немає галерей.
gallery-no-galleries-hint = Виберіть «Галерея» в модулі «Експорт», щоб опублікувати фотографії.
gallery-on-server = На { $server }
gallery-other-computers = З інших комп’ютерів
gallery-other-computers-hint = Їхні назви, посилання та фотографії відомі лише там.
gallery-share-dates = Створено { $created }, закінчується { $ends }
gallery-question-end-title = Завершити «{ $name }»?
gallery-question-end-body = Відвідувачі більше не можуть відкрити галерею. Це неможливо скасувати, але ви можете опублікувати фотографії знову з новим посиланням.
gallery-question-end-accept = Завершити
gallery-question-end-share-title = Завершити це посилання?
gallery-question-end-share-body = Відвідувачі більше не можуть відкрити галерею. Це неможливо скасувати.
gallery-question-end-share-accept = Завершити посилання
gallery-question-take-out-title = Вилучити цю фотографію з галереї?
gallery-question-take-out-body = Відвідувачі більше її не бачать. Фотографія лишається у вашій бібліотеці.
gallery-question-take-out-accept = Вилучити
gallery-change-title = Змінити галерею

# Publishing notices, progress, and errors. Gallery names and Hub reasons are
# raw data.
publishing-notice-published = «{ $name }» опубліковано
publishing-notice-not-finished = «{ $name }» не завершено
error-galleries-read = Не вдалося прочитати галереї: { $technical-details }
error-gallery-read = Не вдалося прочитати галерею: { $technical-details }
error-publishing-failed = Публікація не вдалася: { $technical-details }
error-publishing-stop = Не вдалося зупинити публікацію: { $technical-details }
error-publishing-pause-backup = Не вдалося призупинити галереї резервної копії: { $technical-details }
publishing-stop-hint = Ви можете продовжити пізніше, у розділі «Галереї» в меню
publishing-progress = { $done } з { $total }
publishing-continues-in = Продовження через { $seconds } с
publishing-publishing = Публікація
publishing-hide-message = Сховати це повідомлення

# Shared shell controls and Settings child pages in this increment.
action-reset = Скинути
action-export = Експорт…
action-import = Імпорт…
# { $name } is the freshly rendered section title, not a cached fragment.
section-reset-hint = Скасувати зміни в { $name }
settings-name-label = Назва

# Appearance and theme settings. Theme names, paths, and file values are raw data.
theme-title = Тема
theme-save-as = Зберегти як…
theme-save-as-hint = Зберегти поточний вигляд під назвою
# { $name } is the raw built-in or user theme name.
theme-reset-hint = Повернутися до «{ $name }»
theme-update = Оновити
# { $name } is the raw built-in or user theme name.
theme-update-hint = Зберегти поточний вигляд у «{ $name }»
theme-rename = Перейменувати…
theme-delete-hint = Поточний вигляд лишається
theme-export-hint = Зберегти поточний вигляд як файл для іншого комп’ютера
theme-import-hint = Додати тему з файла та використати її
theme-name-hint = Назва
theme-save-anyway = Все одно зберегти
theme-name-disabled-hint = Виберіть назву, якої не має жодна інша тема
theme-faint-warning = ⚠ Деякий текст занадто блідий, щоб його легко читати. Дивіться список нижче.
# { $name } is the raw built-in or user theme name.
status-theme-saved = Збережено тему «{ $name }»
# { $name } is the raw new theme name.
status-theme-renamed = Перейменовано тему на «{ $name }»
# { $name } is the raw deleted theme name.
status-theme-deleted = Видалено тему «{ $name }»
error-themes-save = Не вдалося зберегти теми: { $technical-details }
# { $path } is the raw export destination.
status-theme-exported = Експортовано в { $path }
error-theme-export = Не вдалося експортувати тему: { $technical-details }
error-theme-import = Не вдалося імпортувати тему: { $technical-details }
# { $name } is the raw imported theme name.
status-theme-imported = Імпортовано тему «{ $name }»
theme-file-filter = Теми
theme-accent-color = Акцентний колір
theme-choose-color-hint = Виберіть будь-який колір
theme-other-color = Інший
theme-around-photo = Навколо фотографії
theme-around-photo-hint = Лише сірий, бо відтінок змінив би те, як ви бачите кольори
theme-spacing = Відстань
# { $density } is a stable select key, not display text.
theme-density = { $density ->
    [comfortable] Комфортна
   *[compact] Компактна
}
theme-text-size = Розмір тексту
# { $size } is the raw base-10 percentage, without locale-specific grouping.
theme-text-size-value = { $size } %
# { $key } is the technical platform modifier token.
theme-text-size-shortcut = Або натисніть { $key } разом із +, − або 0
theme-legibility = Читабельність
# { $ratio } is pre-rounded by the app to preserve the legacy display exactly.
theme-contrast-ratio = { $ratio } до 1
theme-contrast-good = Добре
theme-contrast-too-faint = ⚠ Занадто блідо
theme-contrast-minimum = Контраст має бути щонайменше 4.5 до 1.
# { $accent } is a stable service descriptor key, not display text.
theme-accent-name = { $accent ->
    [orange] Оранжевий
    [yellow] Жовтий
    [green] Зелений
    [teal] Бірюзовий
    [blue] Синій
    [violet] Фіолетовий
   *[pink] Рожевий
}
# { $gray } is a stable app descriptor key, not display text.
theme-gray-name = { $gray ->
    [black] Чорний
    [near-black] Майже чорний
    [dark-gray] Темно-сірий
    [middle-gray] Середньо-сірий
    [light-gray] Світло-сірий
   *[white] Білий
}
# { $contrast } is a stable service descriptor key, not display text.
theme-contrast-name = { $contrast ->
    [text-on-panels] Текст на панелях
    [secondary-text-on-panels] Другорядний текст на панелях
    [accent-on-panels] Акцентний колір на панелях
   *[text-on-accent] Текст на акцентному кольорі
}

# Custom metadata fields and templates. Names, namespaces, and values are raw data.
custom-fields-description = Поля для інформації, якій немає іншого місця, наприклад клієнт або номер замовлення. Заповнюйте їх поруч із фотографіями в Бібліотеці. Вони також є частиною бічних файлів XMP і експорту з усіма метаданими.
custom-fields-library-unavailable = Бібліотека недоступна.
custom-field-new-name-hint = Назва нового поля
custom-field-delete-hint = Видалити це поле
custom-field-delete-disabled-hint = Фотографії або шаблони використовують це поле або використовували колись. Ви можете лише перейменувати його.
custom-field-not-used = Не використовується
# { $source } is the raw field namespace.
custom-field-not-used-from-source = Не використовується, з { $source }
# { $count } is numeric and { $source } is the raw field namespace.
custom-field-used-from-source = { $count ->
    [one] { $count } фотографія
    [few] { $count } фотографії
    [many] { $count } фотографій
   *[other] { $count } фотографії
}, з { $source }
# { $id } is the raw stable custom-field identifier in a diagnostic.
error-custom-field-not-found = Власне поле не знайдено в каталозі: { $id }
# { $id } is the raw stable custom-field identifier in a diagnostic.
error-custom-field-in-use = Власне поле ще використовується значеннями або шаблонами: { $id }
# { $id } is the raw stable custom-template identifier in a diagnostic.
error-custom-template-not-found = Власний шаблон метаданих не знайдено в каталозі: { $id }
# { $name } is the raw conflicting custom-metadata name.
error-custom-metadata-name-exists = Назва власних метаданих { $name } уже використовується тут
# Raw inner diagnostic from the structured invalid-metadata variant.
error-custom-metadata-invalid = Недійсні власні метадані: { $technical-details }
# Compatibility for an unstructured error; the complete value is raw details.
error-custom-metadata-raw = { $technical-details }
custom-templates-description = Тексти, які часто однакові, наприклад для одного клієнта. Використовуйте шаблон поруч із фотографіями в Бібліотеці або під час імпорту фотографій. Він ніколи не замінює значення.
custom-templates-add-field-first = Спочатку додайте власне поле.
custom-template-name-hint = Клієнт X
custom-template-value-hint = Не заповнено
custom-template-save = Зберегти шаблон
custom-template-save-disabled-hint = Введіть назву та текст принаймні для одного поля
custom-template-edit = Редагувати…
custom-template-edit-hint = Змінити цей шаблон. Фотографії зберігають свої значення
custom-template-delete-hint = Видалити цей шаблон. Фотографії зберігають свої значення
custom-template-new = Новий шаблон…

# Collaboration name editing. The persisted fallback attribution stays raw.
collaboration-name-description = Відображуване ім’я, яким підписуються нові коментарі. Його зміна не змінює наявні коментарі. Ім’я локальне для цього користувача й комп’ютера; профілі налаштувань і експортовані файли профілів його не містять. Якщо ви підключите Lumenark Hub, інші бачитимуть це ім’я там.
collaboration-name-title = Ім’я для нових коментарів
collaboration-save-name = Зберегти ім’я
collaboration-reset-os-name = Скинути до імені ОС
collaboration-reset-os-name-hint = Знову використати ім’я облікового запису користувача цього комп’ютера
status-collaboration-name-os = Ім’я знову є іменем облікового запису ОС
status-collaboration-name-saved = Ім’я для співпраці збережено
collaboration-name-error-empty = Недійсний коментар: автор коментаря не може бути порожнім
# { $max } is the raw Unicode-scalar limit from the core validation rule.
collaboration-name-error-too-long = Недійсний коментар: автор коментаря не може перевищувати { $max } символів
collaboration-name-error-control = Недійсний коментар: автор коментаря містить непідтримуваний керівний символ

# Shortcut settings. Action/category/context arguments are stable select keys.
# { $action } is a stable ShortcutAction key, never a translated label.
shortcut-action-name = { $action ->
    [undo] Скасувати
    [redo] Повторити
    [copy-adjustments] Копіювати налаштування
    [paste-adjustments] Вставити налаштування
    [new-layer] Новий шар
    [group-layers] Згрупувати шари
    [ungroup-layers] Розгрупувати шари
    [duplicate-layer] Дублювати шар
    [toggle-layer] Показати або сховати шар
    [brush-size-down] Зменшити розмір пензля
    [brush-size-up] Збільшити розмір пензля
    [previous-photo] Попередня фотографія
    [next-photo] Наступна фотографія
    [show-before] Показати «до»
    [toggle-compare] Порівняти до і після
    [toggle-filmstrip] Стрічка
    [toggle-mask-overlay] Накладання маски
    [toggle-focus-points] Точки фокусування
    [show-camera-jpeg] JPEG камери
    [toggle-focus-mode] Режим фокусування
    [toggle-second-window] Друге вікно
    [tool-cursor] Інструмент «Курсор»
    [tool-crop] Інструмент «Кадрування»
    [tool-brush] Інструмент «Пензель»
    [tool-dodge-burn] Освітлення та затемнення
    [tool-repair] Інструмент «Ретуш»
    [tool-grey] Вибрати нейтральний сірий
    [show-grid] Сітка
    [show-loupe] Лупа
    [compare-photos] Порівняти дві фотографії
    [select-all] Вибрати всі фотографії
    [open-photo] Відкрити фотографію
    [rating-0] Рейтинг: без зірок
    [rating-1] Рейтинг: 1 зірка
    [rating-2] Рейтинг: 2 зірки
    [rating-3] Рейтинг: 3 зірки
    [rating-4] Рейтинг: 4 зірки
    [rating-5] Рейтинг: 5 зірок
    [flag-pick] Прапорець: вибрано
    [flag-reject] Прапорець: відхилено
    [flag-none] Прапорець: немає
    [label-red] Мітка: червоний
    [label-orange] Мітка: оранжевий
    [label-yellow] Мітка: жовтий
    [label-green] Мітка: зелений
    [label-blue] Мітка: синій
    [label-purple] Мітка: пурпурний
    [label-magenta] Мітка: маджента
    [capture] Зняти фотографію камерою
    [delete] Видалити (шар, виправлення або фотографію)
    [cancel] Скасувати або закрити
    [import] Імпортувати фотографії
    [export] Експортувати фотографії
   *[settings] Налаштування
}
# { $category } is a stable ShortcutCategory key, never a translated label.
shortcut-category-name = { $category ->
    [general] Загальне
    [library] Бібліотека
    [rating-flags-labels] Рейтинг, прапорці та мітки
    [edit] Редагування
    [tools] Інструменти
    [layers] Шари
   *[view] Вигляд
}
# { $context } is a stable shortcut-context key.
shortcut-context = { $context ->
    [library] у Бібліотеці
    [develop] в Обробці
   *[everywhere] { "" }
}
shortcut-search = Пошук
shortcut-reset-all = Скинути все
shortcut-export-hint = Зберегти сполучення клавіш як файл для іншого комп’ютера
shortcut-same-key-hint = Та сама клавіша може робити різне в Бібліотеці та в Обробці.
shortcut-nothing-found = Нічого не знайдено
shortcut-press-key = Натисніть клавішу…
shortcut-no-key = Немає клавіші
shortcut-no-binding = Немає
shortcut-choose-key-hint = Натисніть, щоб вибрати іншу клавішу
# { $names } is rendered on demand from neutral actions by complete list messages.
shortcut-conflict-also-used = Також використовується для { $names }
# { $binding } is a technical key token; { $names } is a freshly rendered list.
shortcut-conflict-description = { $binding } уже використовується для { $names }.
# { $names } is rendered on demand from neutral actions by complete list messages.
shortcut-conflict-take-hint = Тоді немає клавіші для { $names }
# { $action } is the freshly rendered action label.
shortcut-conflict-take = Використати для «{ $action }»
shortcut-choose-another-key = Вибрати іншу клавішу
# One quoted action name; { $name } is freshly rendered, not cached.
shortcut-list-one = «{ $name }»
# Two quoted action names; both values are freshly rendered, not cached.
shortcut-list-two = «{ $first }» і «{ $second }»
# A complete recursive list message; { $rest } is rendered on demand, not cached.
shortcut-list-many = «{ $first }» і { $rest }
shortcut-file-filter = Сполучення клавіш
# { $path } is the raw export destination.
status-shortcuts-exported = Експортовано в { $path }
error-shortcuts-export = Не вдалося експортувати сполучення клавіш: { $technical-details }
status-shortcuts-imported = Імпортовано сполучення клавіш
error-shortcuts-import = Не вдалося імпортувати сполучення клавіш: { $technical-details }

# Screen colors on the Settings Color page. Color-space names (sRGB, Display
# P3, Adobe RGB), ICC file names, physical screen names, and screen IDs are
# raw technical values and never translated. { $kind } is a stable app-side key.
settings-screen-colors-automatic = Автоматично
settings-screen-colors-hint = Кольори, які може показувати ваш екран
settings-screen-colors-profile-button = Профіль…
settings-screen-colors-profile-hint = Використати профіль відкаліброваного екрана (файл ICC)
settings-screen-colors-each-screen = Кожен екран має власний вибір. Для іншого спочатку перемістіть туди вікно Lumenark.
settings-screen-colors-note = { $kind ->
    [from-display-p3] macOS перетворює кольори для кожного вашого екрана, тож вибирати нічого. Вони отримуються в Display P3, який містить більше кольорів, ніж sRGB.
    [from-srgb-macos] macOS перетворює кольори для кожного вашого екрана, тож вибирати нічого.
    [from-srgb] Для цього екрана ввімкнено HDR або автоматичне керування кольором, тож Windows перетворює кольори. Власний вибір знову використовується, коли обидва вимкнені.
    [own-choice] Це ваш власний вибір, що б не було встановлено в системі.
    [probably-from-srgb] Ваш робочий стіл перетворює кольори для екрана й очікує sRGB. Вибирайте щось інше лише якщо знаєте, що ваш цього не робить.
    [no-profile] У системі для цього екрана не встановлено колірного профілю, тож використовується sRGB.
    [unusable] Колірний профіль, встановлений у системі, неможливо використати, тож використовується sRGB.
   *[system-profile] Використовується колірний профіль, встановлений для цього екрана в системі.
}

# High dynamic range of a window. "HDR", "nits", "DisplayHDR 600", and version
# numbers are technical tokens. { $kind } is a stable app-side key; { $peak }
# is the raw base-10 brightness in nits; { $headroom } is pre-rounded by the
# app to preserve the legacy display exactly.
screens-hdr-button-name = HDR
screens-hdr-show-highlights = Показати світлі ділянки яскравіші за білий
screens-hdr-problem = { $kind ->
    [no-brighter] Цей екран не показує нічого яскравішого за білий.
    [off-windows] Цей екран не має HDR або він вимкнений у налаштуваннях Windows, у розділі Система > Дисплей.
    [needs-wayland] На Linux для цього потрібен робочий стіл із Wayland, наприклад GNOME 48 або KDE Plasma 6.3 і новіші.
    [desktop-unsupported] Ваш робочий стіл цього не підтримує. Потрібні GNOME 48 або KDE Plasma 6.3 і новіші.
    [driver-too-old] HDR вимкнено для цього екрана або драйвер графічної карти занадто старий. Потрібні Mesa 25.1 і новіші або новий драйвер від NVIDIA.
   *[off-system] HDR вимкнено в налаштуваннях системи, у розділі Дисплеї, або екран його не має.
}
screens-hdr-peak-label = Найяскравіші світлі ділянки екрана
screens-hdr-peak-unknown = Невідомо
screens-hdr-peak-nits = { $peak } nits
screens-hdr-peak-hint = Ваш робочий стіл цього не повідомляє. Це є в технічних даних екрана, наприклад 600 для DisplayHDR 600.
screens-hdr-headroom-note = Світлі ділянки яскравіші за білий у { $headroom } разів. М’які відбитки, мініатюри та файли для звичайних екранів не мають яскравіших світлих ділянок.

# The color profile of a screen. { $technical-details } is the raw, untranslated
# diagnostic of the image or operating-system library.
error-screen-color-profile = Колірний профіль екрана неможливо використати: { $technical-details }

# The screen of the second window. Screen names, connectors, and pixel sizes
# are raw values; the app owns only their presentation. { $screen } is the raw
# label of a screen, { $name } and { $connector } its raw name and connector,
# and { $width }/{ $height } raw pixel counts without locale grouping.
screens-second-screen-desktop = Де його розміщує робочий стіл
screens-second-screen-missing = { $screen }, не підключено
screens-second-screen-label = { $name } ({ $connector })
screens-second-screen-size = { $screen }, { $width } × { $height }
screens-second-screen-hint = Вікно заповнює цей екран, коли відкривається
status-second-screen-disconnected = Екран другого вікна від’єднано

# The second window. The button label reuses library-second-window and the
# empty canvas reuses develop-no-photo-open. The product name in the titles is
# not translated; { $filename } is the raw file name of the open photo, and
# { $technical-details } a raw, untranslated diagnostic. The dash in the titles
# is an en dash with a space on each side, as before.
screens-second-window-button-hint = Показати фотографію у вікні для іншого екрана
screens-second-window-title-photo = { $filename } – Lumenark
screens-second-window-title-no-photo = Друге вікно – Lumenark
error-second-window-update = Не вдалося оновити друге вікно: { $technical-details }
screens-second-window-full-screen-hint = Без рамки
screens-second-window-full-screen = Повний екран
screens-second-window-leave-full-screen = Вийти з повного екрана

# Pen pressure and the Settings Pen page. { $use } is a stable PressureUse
# key; the services crate keeps only its neutral English name, and the app
# maps the key to this message at its boundary. Device and tablet names stay
# raw.
pen-pressure-use = { $use ->
    [nothing] Нічого
    [size] Розмір
    [strength] Сила
   *[both] Розмір і сила
}
pen-pressure-use-hint = Що змінює сильніший натиск пера. Завершені штрихи лишаються як є.
pen-settings-brush-title = Пензель
pen-settings-pressure-changes = Натиск змінює
pen-settings-feel = Відчуття
pen-settings-feel-soft = М’яке
pen-settings-feel-firm = Тверде
pen-settings-feel-hint = Наскільки сильно треба натискати. Двічі клацніть для середини.
pen-settings-smallest-size = Найменший розмір
pen-settings-smallest-size-hint = Розмір пензля за дуже легкого натиску
pen-settings-smallest-size-disabled = Натиск не змінює розмір
pen-settings-smallest-strength = Найменша сила
pen-settings-smallest-strength-hint = Сила пензля за дуже легкого натиску
pen-settings-smallest-strength-disabled = Натиск не змінює силу
pen-settings-smooth-strokes = Згладжування штрихів
pen-settings-smooth-strokes-hint = Вирівнює тремтячу руку. Лінія йде за пером із запізненням.
pen-settings-try-title = Спробуйте перо
pen-settings-second-window-title = Друге вікно
pen-settings-touch-title = Дотик
pen-settings-fingers-move = Пальці рухають і масштабують фотографію
pen-settings-fingers-move-hint = Інакше вони малюють. Долоня ігнорується, поки використовується перо.
pen-settings-found-tablets-title = Знайдені планшети
pen-settings-tablet-keys-title = Клавіші та регулятор планшета

# The tablets and the current pen state. { $platform } is a stable key:
# windows, macos, or other. Device names are raw. { $capabilities } is a
# stable key of the reported capability set, in the fixed order pressure,
# tilt, eraser. { $button } is a stable PenButton key. The held-button
# messages are complete, so Rust never joins translated fragments; there are
# at most three buttons.
pen-no-tablets-help = { $platform ->
    [windows] Планшетів не знайдено. На Windows пера працюють як миша; натиск потребує "Windows Ink" у драйвері планшета.
    [macos] Планшетів не знайдено. На macOS Lumenark поки не може читати пера; вони працюють як миша.
   *[other] Планшетів не знайдено. На Wayland робочий стіл має підтримувати протокол планшета. На X11 пера працюють як миша. Якщо робочий стіл не показує планшет у своїх налаштуваннях, драйвер може подавати перо як мишу.
}
pen-device-capabilities = { $capabilities ->
    [none] можливостей не повідомлено
    [pressure] натиск
    [tilt] нахил
    [eraser] гумка
    [pressure-tilt] натиск, нахил
    [pressure-eraser] натиск, гумка
    [tilt-eraser] нахил, гумка
   *[pressure-tilt-eraser] натиск, нахил, гумка
}
pen-now-label = Перо зараз:
pen-now-away = відірвано
pen-now-tip = наконечник
pen-now-eraser = гумка
pen-button-name = { $button ->
    [tip] Наконечник
    [lower] Нижня клавіша
   *[upper] Верхня клавіша
}
pen-now-buttons-one = ({ $first })
pen-now-buttons-two = ({ $first }, { $second })
pen-now-buttons-three = ({ $first }, { $second }, { $third })

# The field to try the pen. { $percent } is pre-formatted in Rust to preserve
# the legacy display exactly, without locale grouping. { $platform } is a
# stable key: windows, macos, or other.
pen-trial-draw-here = Малюйте тут. Фотографія не змінюється.
pen-trial-clear = Очистити
pen-trial-pressure = Натиск { $percent } %
pen-trial-no-pressure = Натиск не знайдено
pen-no-pressure-help = { $platform ->
    [windows] Це була миша або перо без натиску. Для пера ввімкніть "Windows Ink" у налаштуваннях драйвера планшета.
    [macos] На macOS Lumenark поки не може читати натиск пер.
   *[other] Це була миша або перо без натиску. Lumenark читає натиск на Wayland, поки не на X11. Якщо робочий стіл не показує планшет у своїх налаштуваннях, драйвер може подавати перо як мишу.
}

# The tablet toolbar of the second window. { $tools } is a stable TabletTools
# key. The repair, undo, redo, and full-screen hints reuse
# develop-tool-repair-help, library-undo, library-redo, and
# screens-second-window-full-screen (same concept and exact English).
pen-tablet-tools = { $tools ->
    [with-pen] Коли там використовується перо
    [always] Завжди
   *[never] Ніколи
}
pen-tablet-move-photo-hint = Рухати фотографію
pen-tablet-brush-hint = Малювати маску шару
pen-tablet-erase-hint = Стирати з маски
pen-tablet-slider-size = Розмір
pen-tablet-slider-strength = Сила
pen-tablet-mask-hint = Зафарбувати маску вибраного шару червоним

# The second-window settings on the Pen page. Screen names stay raw.
pen-second-window-description = Показує ту саму фотографію для планшета з екраном або будь-якого іншого. Робочий стіл має розширювати головний екран, а не дублювати його.
pen-second-window-screen = Екран
pen-second-window-tools = Інструменти
pen-second-window-tools-hint = Пензель, гумка та ретуш у другому вікні
pen-second-window-side-label = Сторона інструментів
pen-second-window-side-left = Ліворуч
pen-second-window-side-right = Праворуч
pen-second-window-open-with-app = Відкрити її в програмі, якщо екран підключено
pen-second-window-open-with-app-disabled = Спочатку виберіть екран
pen-second-window-show-pen = Показувати перо також у головному вікні
pen-second-window-main-follows = Головне вікно показує ту саму частину фотографії
pen-second-window-main-follows-hint = Масштабування та рух у другому вікні роблять те саме в головному
pen-second-window-close = Закрити друге вікно
pen-second-window-open = Відкрити друге вікно

# The keys and dials of a tablet. Tablet names are raw and stay the
# serialization keys; only their display labels are app-owned. { $use } is a
# stable DialUse key. { $platform } is a stable key: linux or other. { $kind }
# is a stable DialKind key: dial, ring, or strip. { $number } is pre-formatted
# in Rust to preserve the legacy display exactly.
pen-dial-use = { $use ->
    [nothing] Нічого
    [brush-size] Розмір пензля
    [brush-strength] Сила пензля
    [zoom] Масштаб
    [photos] Наступна та попередня фотографія
   *[history] Повторити та скасувати
}
pen-no-keys-help = { $platform ->
    [linux] Робочий стіл не повідомляє клавіш або регулятора. Так буває на Wayland для планшетів, які він знає, доки вони не мають іншого призначення в його налаштуваннях. Якщо драйвер надсилає для них сполучення клавіш, виберіть їх у драйвері та знайдіть або змініть їх тут:
   *[other] У цій системі драйвер планшета надсилає сполучення клавіш для його клавіш і регулятора. Виберіть їх у драйвері та знайдіть або змініть їх тут:
}
pen-tablet-keys-shortcuts-button = Сполучення…
pen-tablet-keys-hint = Натисніть клавішу або поверніть регулятор, щоб знайти його тут. Тим часом вони нічого іншого не роблять.
pen-tablet-fallback-name = Планшет
pen-dial-kind-name = { $kind ->
    [dial] Регулятор
    [ring] Кільце
   *[strip] Смужка
}
pen-dial-kind-name-numbered = { $kind ->
    [dial] Регулятор { $number }
    [ring] Кільце { $number }
   *[strip] Смужка { $number }
}
pen-key-name = Клавіша { $number }
pen-key-action-nothing = Нічого

# AI capabilities and provider settings. Display keys are stable app-side
# values and are deliberately different from routing/serde keys. Product names,
# endpoints, model names, and provider origins remain raw values.
ai-capability-name = { $capability ->
    [denoise] Зменшення шуму
    [sharpen] Різкість
    [super-resolution] Надроздільність
    [subject-masking] Маскування об’єкта
    [sky-masking] Маскування неба
    [background-masking] Маскування тла
    [auto-tagging] Автотегування
    [culling-assist] Помічник відбору
    [content-aware-remove] Вилучення з урахуванням вмісту
    [natural-language-edit] Редагування природною мовою
   *[other] { $capability }
}
ai-feature-suggest-keywords = Запропонувати ключові слова
ai-provider-choice = { $provider ->
    [ollama-local] З Ollama
    [mistral-cloud] З Mistral AI ☁
    [claude-cloud] З Anthropic Claude ☁
    [openai-compatible] З іншим сервером (сумісним з OpenAI) ☁
   *[other] { $provider }
}
ai-provider-off = Вимкнено
ai-settings-empty-hint = Запропоновані ключові слова додаються через «Запропонувати ключові слова» в Бібліотеці.
ai-introduction-ollama = Ollama — безкоштовна програма, яка запускає моделі ШІ на вашому комп’ютері. Встановіть її з ollama.com, а потім модель, яка бачить фотографії, наприклад llava.
ai-introduction-mistral = Вам потрібен обліковий запис у Mistral AI, компанії у Франції, та ключ API з console.mistral.ai. Mistral AI може стягувати плату за кожну фотографію.
ai-introduction-anthropic = Вам потрібен обліковий запис в Anthropic, компанії у США, та ключ API з platform.claude.com. Anthropic стягує плату за кожну фотографію. Модель claude-haiku-5-5 коштує значно менше, ніж типова.
ai-introduction-openai-compatible = OpenAI та багато інших постачальників, а також програми для вашого власного комп’ютера, як-от LM Studio. Більшості постачальників потрібен ключ API, і вони стягують плату за кожну фотографію.
ai-settings-address = Адреса
ai-settings-model = Модель
ai-settings-endpoint-hint = Наприклад https://api.openai.com/v1
ai-settings-model-hint = Модель, яка бачить фотографії
ai-permission-local = Фотографії лишаються на цьому комп’ютері.
ai-permission-remote = ☁ Фотографії надсилаються на { $server }
ai-permission-explanation = Лише коли ви просите ключові слова або помічника, якого дозволяєте нижче. Це зменшені копії без місця розташування та інших метаданих. Постачальник вирішує, як довго їх зберігати.
ai-permission-allow = Дозволити надсилати туди фотографії
ai-permission-assistants = Помічники також можуть надсилати туди фотографії
ai-permission-assistants-hint = Для помічників, яких ви підключили в розділі «Помічники». Вони вибирають фотографії, і постачальник може стягувати плату за кожну
ai-api-key-label = Ключ API
ai-api-key-temporary = ✔ Зберігається, доки ви не закриєте Lumenark
ai-api-key-keychain = ✔ У зв’язці ключів цього комп’ютера
ai-api-key-remove = Вилучити ключ
ai-api-key-save = Зберегти ключ
ai-check-connection = Перевірити з’єднання
ai-check-no-photo-hint = Не надсилає фотографію
# Complete health presentation. App-owned health prose is selected by stable
# keys; raw fallback diagnostics, model names, statuses, and installed-model
# lists remain named raw values. The healthy branch owns the check and space.
ai-check-health = { $works-kind ->
    [healthy] { "✔ " }
   *[unavailable] { "" }
}{ $health-kind ->
    [ready] Модель { $model } готова до використання
    [reachable-unknown] { $provider } доступний, але не повідомляє, чи має { $model }
    [model-missing] { $provider } не має моделі { $model }
    [model-cannot-see] Модель { $model } не бачить фотографій
    [ollama-status] Ollama повернула статус { $status }
    [ollama-missing] Ollama не має моделі { $model }. Встановіть її так: ollama pull { $model }{ "\u000A" }Встановлені моделі: { $installed-kind ->
        [none] немає
       *[present] { $installed }
    }
   *[raw] { $technical-details }
}
ai-choose-provider-first = Спочатку виберіть у налаштуваннях, як пропонувати ключові слова
ai-allow-photos-first = Спочатку дозвольте надсилати фотографії постачальнику в налаштуваннях
ai-no-catalog-open = Немає відкритого каталогу
# The problem is rendered from its own stable source on every rebuild.
ai-keywords-provider-error = Не вдалося запропонувати ключові слова: { $problem-kind ->
    [none] { "" }
   *[present] { $problem }
}
ai-key-remove-failed = Не вдалося видалити ключ API зі зв’язки ключів: { $kind ->
    [missing] Ключа API немає на цьому комп’ютері. Введіть його знову в налаштуваннях
    [locked] Зв’язка ключів цього комп’ютера замкнена або недоступна
    [not-working] Зв’язка ключів цього комп’ютера не працює
   *[raw] { $technical-details }
}
# Stable app-owned configuration and keychain failures.
ai-config-enter-address = Спочатку введіть адресу
ai-config-invalid-address = Це не адреса
ai-config-invalid-endpoint = { $endpoint } — не адреса
ai-config-enter-model = Введіть назву моделі, яка бачить фотографії
ai-config-invalid-model = Це не назва моделі
ai-config-enter-api-key = Спочатку введіть свій ключ API
ai-config-insecure-api-key-address = Адреса має починатися з https://, інакше інші можуть прочитати ключ API
ai-config-invalid-api-key-characters = Ключ API містить недійсні символи
ai-config-provider-not-set-up = Постачальника { $provider } не налаштовано
ai-keychain-missing = Ключа API немає на цьому комп’ютері. Введіть його знову в налаштуваннях
ai-keychain-locked = Зв’язка ключів цього комп’ютера замкнена або недоступна
ai-keychain-not-working = Зв’язка ключів цього комп’ютера не працює
ai-keychain-raw = { $technical-details }
ai-error-no-photo = Немає фотографії
# Complete hosted/Ollama operation errors. App-owned wrappers are selected by
# stable operation keys. Provider/reqwest payloads stay raw technical details;
# optional-detail punctuation and all other wording belong to this message.
ai-operation-error = { $kind ->
    [timeout] { $server } не відповів вчасно
    [unreachable] { $server } недоступний. Перевірте адресу та з’єднання з інтернетом
    [too-much-data] { $server } надіслав забагато даних
    [no-usable-answer] { $provider } не надіслав придатної відповіді
    [declined] { $provider } відхилив цю фотографію
    [key-required] { $provider } потребує ключа API. Введіть його в налаштуваннях
    [key-rejected] { $provider } не приймає ключ API. Перевірте його в налаштуваннях
    [no-credit] У вашому обліковому записі в { $provider } немає кредиту{ $detail-kind ->
        [none] { "" }
       *[present] { ": " }{ $technical-details }
    }
    [not-allowed] { $provider } не дозволяє цього з вашим ключем API{ $detail-kind ->
        [none] { "" }
       *[present] { ": " }{ $technical-details }
    }
    [model-or-address-wrong] { $provider } не має моделі { $model }, або адреса хибна{ $detail-kind ->
        [none] { "" }
       *[present] { ": " }{ $technical-details }
    }
    [too-many-requests] { $provider } отримав забагато запитів або ваш кредит вичерпано{ $detail-kind ->
        [none] { "" }
       *[present] { ": " }{ $technical-details }
    }
    [moved] { $provider } переїхав. Введіть його нову адресу в налаштуваннях
    [server-problem] { $provider } зараз має проблему ({ $status }){ $detail-kind ->
        [none] { "" }
       *[present] { ": " }{ $technical-details }
    }
    [rejected-photo] { $provider } відхилив фотографію ({ $status }){ $detail-kind ->
        [none] { "" }
       *[present] { ": " }{ $technical-details }
    }
    [ollama-health-unreachable] Неможливо зв’язатися з Ollama за адресою { $endpoint }. Встановіть його з ollama.com і запустіть
    [ollama-health-invalid-response] Недійсна відповідь від Ollama: { $technical-details }
    [ollama-generate-unreachable] Не вдалося зв’язатися з Ollama за адресою { $endpoint }: { $technical-details }. Чи запущено `ollama serve`?
    [ollama-model-missing] Помилка Ollama { $status }: { $technical-details }
    [ollama-provider-status] Помилка Ollama { $status }: { $technical-details }
    [ollama-invalid-json] Недійсний JSON від Ollama: { $technical-details }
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
ai-error-unsupported-capability = постачальник '{ $provider }' не підтримує можливість { $capability ->
    [denoise] Зменшення шуму
    [sharpen] Різкість
    [super-resolution] Надроздільність
    [subject-masking] Маскування об’єкта
    [sky-masking] Маскування неба
    [background-masking] Маскування тла
    [auto-tagging] Автотегування
    [culling-assist] Помічник відбору
    [content-aware-remove] Вилучення з урахуванням вмісту
    [natural-language-edit] Редагування природною мовою
   *[other] { $capability }
}
ai-error-no-keywords = У відповіді немає ключових слів
ai-error-cancelled = операцію скасовано
ai-error-no-provider = немає постачальника, призначеного для можливості { $capability ->
    [denoise] Зменшення шуму
    [sharpen] Різкість
    [super-resolution] Надроздільність
    [subject-masking] Маскування об’єкта
    [sky-masking] Маскування неба
    [background-masking] Маскування тла
    [auto-tagging] Автотегування
    [culling-assist] Помічник відбору
    [content-aware-remove] Вилучення з урахуванням вмісту
    [natural-language-edit] Редагування природною мовою
   *[other] { $capability }
}

# AI auto-tagging. The summary is one complete message: Rust supplies stable
# presence keys and numeric operands, never translated fragments or punctuation.
ai-keyword-wait = Зачекайте на інші фотографії або зупиніть пошук ключових слів
ai-keyword-start = Пошук ключових слів для { $count ->
    [one] { $count } фотографії
    [few] { $count } фотографій
    [many] { $count } фотографій
   *[other] { $count } фотографії
} з { $provider }…
ai-tag-summary = { $tagged-kind ->
    [zero] Ключових слів не додано
   *[nonzero] Додано ключові слова до { $tagged ->
        [one] { $tagged } фотографії
        [few] { $tagged } фотографій
        [many] { $tagged } фотографій
       *[other] { $tagged } фотографії
    }
}{ $stopped-kind ->
    [stopped] , і зупинено, перш ніж усі { $total } були готові
   *[running] { "" }
}{ $problem-kind ->
    [none] { "" }
   *[present] . Помилка: { $failed ->
        [one] { $failed } фотографія
        [few] { $failed } фотографії
        [many] { $failed } фотографій
       *[other] { $failed } фотографії
    }: { $problem }
}
ai-keyword-progress-hint = Пошук ключових слів з { $provider }
ai-keyword-progress-count = { $done } з { $total }
ai-keyword-cloud-provider = ☁ { $provider }
ai-keyword-cloud-hint = Фотографії надсилаються на { $server }

# The assistant audit-log window. Known tool and outcome keys are app-owned;
# unknown tool names and detail payloads stay raw MCP/audit contract data.
assistant-log-window-title = Зміни від помічників
assistant-log-description = Що помічники зробили в цій бібліотеці, спочатку найновіші. Редагування фотографії можна скасувати в Обробці.
assistant-log-read-error = Не вдалося прочитати зміни: { $technical-details }
assistant-log-empty = Помічники ще нічого не змінили
assistant-log-only-last = Показано лише останні { $count }.
assistant-log-title = { $tool ->
    [rating] Рейтинг
    [color-label] Кольорова мітка
    [flag] Прапорець
    [keywords] Ключові слова
    [new-folder] Нова тека
    [custom-fields] Власні поля
    [preset] Пресет
    [new-layer] Новий шар
    [layer] Шар
    [import-started] Імпорт розпочато
    [import-stopped] Імпорт зупинено
    [import-ended] Імпорт завершено
    [asked-for-keywords] Запитано ключові слова
    [ai-keywords] Ключові слова ШІ
    [ai-denoise] Зменшення шуму ШІ
    [server-settings] Налаштування сервера
   *[other] { $tool }
}
assistant-log-title-value = { $tool ->
    [rating] Рейтинг: { $value }
    [color-label] Кольорова мітка: { $value }
    [flag] Прапорець: { $value }
    [keywords] Ключові слова: { $value }
    [new-folder] Нова тека: { $value }
    [preset] Пресет: { $value }
    [new-layer] Новий шар: { $value }
    [layer] Шар: { $value }
    [import-started] Імпорт розпочато: { $value }
    [import-ended] Імпорт завершено: { $value }
    [asked-for-keywords] Запитано ключові слова: { $value }
    [ai-keywords] Ключові слова ШІ: { $value }
    [ai-denoise] Зменшення шуму ШІ: { $value }
   *[other] { $tool }: { $value }
}
assistant-log-outcome = { $outcome ->
    [started] Ще не завершено
    [partial] Спрацювала лише частина
    [error] Помилка
    [rejected] Відмовлено, нічого не змінено
    [unknown] Перервано, могло щось змінитися
   *[other] { $outcome }
}
assistant-log-photos-more = { $count ->
    [one] { $count } фотографія або більше
    [few] { $count } фотографії або більше
    [many] { $count } фотографій або більше
   *[other] { $count } фотографії або більше
}
assistant-log-show = Показати
assistant-log-show-hint = Вибрати ці фотографії в Бібліотеці
assistant-log-disabled-import = Спочатку завершіть імпорт або порівняння
assistant-log-disabled-missing = Бібліотека більше не має цих фотографій
assistant-log-no-photos = Немає фотографій
assistant-log-details = { $tool }{ "\u000A" }{ $detail }

# Lumenark Hub settings, connection, setup, and recovery. Raw server addresses,
# versions, computer names, dates, codes, and unstructured diagnostics stay raw
# named values. Stable select keys are app-side values, never English text.
hub-settings-title = Lumenark Hub
hub-settings-description = Сервер, який запускаєте ви або хтось знайомий, для галерей і спільних проєктів. Lumenark повністю працює й без нього.
hub-settings-toggle = Використовувати Lumenark Hub
hub-status-waiting = Очікування на Hub…
hub-field-server = Сервер
hub-field-port = Порт
hub-address-https-hint = Lumenark з’єднується через HTTPS. Залиште порт порожнім, якщо не знаєте його.
hub-button-connect = Підключити
hub-setup-found = ✔ Знайдено Hub { $version }. Як ви хочете підключити цей комп’ютер?
hub-setup-kind-first = Hub новий
hub-setup-kind-add = У мене є інший комп’ютер
hub-setup-kind-join = Мене запросили
hub-setup-kind-recover = Я втратив свої комп’ютери
hub-setup-desc-first = Це стане першим комп’ютером Hub. Ви отримаєте код відновлення, який треба зберегти в безпечному місці.
hub-setup-desc-add = Відкрийте цю сторінку на вже підключеному комп’ютері, виберіть «Додати комп’ютер» і введіть код тут. Цей комп’ютер тоді отримає всі ваші права.
hub-setup-desc-join = Введіть код, який хтось дав вам для свого проєкту. Коди діють один раз і протягом 15 хвилин.
hub-setup-desc-recover = Введіть свій код відновлення. Усі ваші інші комп’ютери втратять доступ. Код діє лише один раз, і ви отримаєте новий.
hub-field-recovery-code = Код відновлення
hub-field-code = Код
hub-field-computer-name = Назва цього комп’ютера
hub-field-your-name = Ваше ім’я
hub-field-your-name-hint = Його бачать інші
hub-button-set-up = Налаштувати Hub
hub-button-connect-computer = Підключити цей комп’ютер
hub-button-join-project = Долучитися до проєкту
hub-button-recover = Відновити доступ
hub-connected-server = Сервер: { $server }
hub-button-change-server = Змінити…
hub-status-connected = ✔ Підключено, версія { $version }
hub-guest-description = Цей Hub належить комусь іншому. Ви можете брати участь у його проєктах, але не ділитися власними чи публікувати галереї.
hub-computers-guest = Ваші комп’ютери з доступом:
hub-computers-owner = Комп’ютери з доступом:
hub-computer-since = з { $date }
hub-computer-this = Цей комп’ютер
hub-warning-lost-code = У вас немає дійсного коду відновлення, бо відповідь Hub із ним було втрачено. Створіть новий, щоб не втратити доступ.
hub-button-add-computer = Додати комп’ютер
hub-button-add-computer-hint = Для іншої людини поділіться проєктом і запросіть її там
hub-button-new-recovery-code = Новий код відновлення…
hub-button-new-recovery-code-hint = Якщо ви не знаходите свій або його бачив хтось інший
hub-button-disconnect = Відключити цей комп’ютер
hub-button-disconnect-local = Відключити, не повідомляючи Hub
hub-button-disconnect-local-hint = Видаляє ключ із цього комп’ютера. Hub все ще перелічує комп’ютер, доки ви не вилучите його на іншому
hub-pairing-code-label = Введіть цей код на іншому комп’ютері:
hub-pairing-code-expiry = Він діє один раз і ще { $minutes } хвилин.
hub-pairing-code-warning = Лише для ваших власних комп’ютерів: хто має цей код, отримує всі ваші права.
hub-question-remove-title = Вилучити «{ $name }»?
hub-question-remove-text = Він негайно втрачає доступ до Hub. Його фотографії та редагування лишаються на ньому.
hub-question-disconnect-title = Відключити цей комп’ютер?
# The only-kind select owns the conditional sentence and its leading space.
hub-question-disconnect-text = Цей комп’ютер втрачає доступ до Hub. Ваші фотографії та редагування лишаються тут.{ $only-kind ->
    [only] { " " }Він єдиний комп’ютер із доступом, тож повернутися можна лише за кодом відновлення.
   *[other] { "" }
}
hub-question-change-server-title = Змінити сервер?
hub-question-change-server-text = Інший сервер потребує власного налаштування, і спільні проєкти перестануть синхронізуватися. Цей комп’ютер зберігає доступ до поточного. Якщо ви цього не хочете, спочатку відключіть його.
hub-question-new-recovery-code-title = Створити новий код відновлення?
hub-question-new-recovery-code-text = Той, що у вас зараз, негайно перестає діяти. Усі комп’ютери зберігають доступ.
hub-button-disconnect-confirm = Відключити
hub-button-create-confirm = Створити
hub-recovery-code-title = Збережіть свій код відновлення
hub-recovery-code-description = Якщо ви колись втратите всі свої комп’ютери, цей код — єдиний шлях назад до вашого Hub. Попередні вже не діють. Його більше не буде показано, і Lumenark його не зберігає.
hub-recovery-code-saved-toggle = Я зберіг код у безпечному місці
hub-button-done = Готово
hub-status-disconnected = Цей комп’ютер відключено від Hub
hub-status-disconnected-removal = Відключено. Вилучіть цей комп’ютер зі списку також на іншому
hub-status-connected-success = Цей комп’ютер підключено до Hub
# Problem wrappers. The inner problem is rendered fresh from its own stable
# source on every display, never cached as a prelocalized fragment.
hub-problem-uncertain-setup = { $problem }. Можливо, все ж спрацювало, тож спробуйте ще раз
hub-problem-name-not-saved = Hub не отримав вашого імені. Збережіть його знову. { $problem }
hub-problem-key-refused-access-lost = Hub більше не приймає ключ цього комп’ютера. Підключіть його знову. Ваші фотографії та редагування все ще тут

# Structured HubError variants mapped at the app boundary. String payloads are
# classified by their production origin, never by matching English display
# text. Raw payloads stay technical details.
# kind is a stable AddressProblem key; server and host are raw values.
hub-error-address = { $kind ->
    [empty] Введіть адресу сервера
    [invalid] «{ $server }» — не адреса сервера
    [has-credentials] Адреса не може містити ім’я користувача або пароль
    [has-extra] Введіть лише сервер, наприклад { $host }, без того, що йде після нього
    [needs-https] Lumenark з’єднується лише через HTTPS, інакше інші в мережі могли б прочитати ключ. Hub потребує сертифіката
    [invalid-port] Порт має бути від 1 до 65535
   *[other] { $kind }
}
# kind is a stable ConnectionProblem key; server is the raw origin.
hub-error-connection = { $kind ->
    [disconnected] { $server } завершив з’єднання
    [certificate] Цей комп’ютер не довіряє сертифікату { $server }. Встановіть сертифікат в операційній системі або перевірте адресу
    [timeout] { $server } не відповів вчасно
    [unreachable] { $server } недоступний. Перевірте адресу та з’єднання
   *[raw] { $technical-details }
}
hub-error-not-a-hub = За адресою { $server } немає Lumenark Hub. Перевірте адресу та порт
hub-error-hub-is-newer = Цей Hub занадто новий для цієї версії Lumenark. Оновіть Lumenark (Hub { $version })
hub-error-hub-is-older = Цей Hub занадто старий для цієї версії Lumenark. Оновіть Hub (Hub { $version })
hub-error-key-refused = Hub більше не приймає ключ цього комп’ютера. Підключіть його знову
hub-error-already-set-up = Цей Hub уже налаштовано. Додайте цей комп’ютер кодом із підключеного
hub-error-invalid-code = Код хибний, уже використаний або прострочений. Попросіть новий
hub-error-not-allowed = У вас немає дозволу на це. Запитайте власника Hub
hub-error-needs-https = Hub не приймає з’єднань без HTTPS
hub-error-busy = Hub отримав забагато запитів. Спробуйте ще раз через { $seconds } секунд
hub-error-not-found = Hub більше цього не має
hub-error-access-ended = У вас більше немає доступу до цього проєкту
hub-error-not-ready = Файлу ще немає в Hub
hub-error-too-large = Hub не приймає файлів такого розміру
hub-error-refused = Hub не зміг цього зробити: { $technical-details }
hub-error-hub = Hub має проблему: { $technical-details }
hub-error-local = { $technical-details }

# App-owned Plugin window and effect chrome. Plugin manifest and parameter
# values are raw named arguments, never text for the catalog to translate.
plugin-settings-hint = Додатки додають ефекти, які ви використовуєте як шари. Вони не можуть читати ваші файли або використовувати мережу.
plugin-install = Встановити…
plugin-install-hint = Виберіть файл .wasm
plugin-none-installed = Додатків не встановлено.
# name is the raw file name; technical-details is the raw file diagnostic.
plugin-file-problem = { $name }: { $technical-details }
# name is the raw manifest name supplied by the plugin.
plugin-status-installed = Встановлено додаток «{ $name }»
plugin-status-updated = Оновлено додаток «{ $name }»
plugin-effect-menu = Ефект
plugin-effect-menu-empty = Ефекти походять від додатків
# technical-details is the raw effect diagnostic, not a translated fragment.
plugin-effect-warning = Цей ефект не працює: { $technical-details }. Фотографія показується без нього. Щоб експортувати фотографію, сховайте цей шар.
# name and id are the raw saved effect name and plugin ID.
plugin-effect-missing = { $name } ({ $id })
plugin-error-change-effect = Не вдалося змінити ефект: { $technical-details }
plugin-enabled-hint = Чи можна використовувати додаток
plugin-remove-confirmation = Фотографії з цим ефектом тоді показуються без нього. Їх можна експортувати лише якщо шар сховано.
plugin-remove-confirm = Вилучити додаток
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
plugin-file-filter = Додатки
# The raw parameter name passes through unchanged; the slider owns the hint.
plugin-parameter-name = { $name }
# Unstructured app, OS, and task diagnostics remain verbatim technical details.
plugin-error-raw = { $technical-details }
# Structured PluginError kinds. The English text includes the legacy
# ServiceError::Plugin wrapper; payloads remain raw technical details.
plugin-error-not-a-plugin = Додаток неможливо використати: це не додаток для Lumenark
plugin-error-manifest = Додаток неможливо використати: опис додатка хибний: { $technical-details }
plugin-error-too-new = Додаток неможливо використати: додатку потрібна новіша версія Lumenark
plugin-error-access = Додаток неможливо використати: додаток хоче доступу до чогось, чого Lumenark не дозволяє: { $technical-details }
plugin-error-incomplete = Додаток неможливо використати: додаток неповний: { $technical-details }
plugin-error-damaged = Додаток неможливо використати: додаток пошкоджено: { $technical-details }
plugin-error-too-slow = Додаток неможливо використати: додаток працював занадто довго
plugin-error-stopped = Додаток неможливо використати: додаток зупинився з помилкою: { $technical-details }
