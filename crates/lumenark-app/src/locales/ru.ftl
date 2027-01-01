# lumenark: tag = ru
# lumenark: autonym = Русский
# lumenark: script = Cyrl
# lumenark: direction = ltr
# lumenark: origin = ai-assisted
# lumenark: review = unreviewed
# lumenark: technical = validated

# The main window title. The product name is not translated.
main-window-title = Lumenark

# The main window title of a development build, which uses its own catalog and
# settings. The suffix tells development builds apart.
main-window-title-development = Lumenark (разработка)

# The title of the app-owned startup error dialog. Native buttons and window
# chrome follow the operating system, not this catalog.
startup-error-title = Lumenark

# The message wrapper of the app-owned startup error dialog.
# { $technical-details } is the raw, untranslated diagnostic of the operating
# system or a library. It is identified as technical details and is never
# claimed as translated.
startup-error-description = Lumenark пришлось закрыть: { $technical-details }

# Application shell and status foundation. Product names, credit names,
# license identifiers, URLs, paths, and raw diagnostics are not translated.
status-ready = Готово
# { $technical-details } is why the graphics card cannot be used.
status-uses-cpu = Используется более медленный процессор ({ $technical-details })
status-without-effect = Эффект «{ $name }» нельзя использовать: { $technical-details }
error-folder-open = Не удалось открыть папку: { $technical-details }
status-with-technical-details = { $status } — { $technical-details }
app-version = Версия { $version }
settings-label = Настройки
shortcut-hint = { $action } ({ $shortcut })
menu-settings = Настройки…
menu-plugins = Плагины…
menu-galleries = Галереи…
menu-shared-projects = Общие проекты…
menu-import-history = История импорта…
menu-assistant-changes = Изменения помощников…
menu-catalog-backup = Резервная копия каталога…
menu-about = О программе…
menu-exit = Выход
menu-tooltip = Меню
module-library = Библиотека
module-develop = Проявка
module-export = Экспорт
module-print = Печать
module-export-hint-library = Сначала выберите фотографии для экспорта
module-export-hint-photo = Сначала откройте фотографию
about-title = О Lumenark
about-credits = Авторы
about-license = Лицензия:
about-home-page = Домашняя страница
device-lost-saved = Видеокарта перестала отвечать, и Lumenark должен закрыться. Ваши правки сохранены. Пожалуйста, запустите Lumenark снова.
device-lost-unsaved = Видеокарта перестала отвечать, и Lumenark должен закрыться. Ваши последние правки не удалось сохранить. Пожалуйста, запустите Lumenark снова.
exit-save-error = Не удалось сохранить последние правки: { $technical-details }
status-photo-count = { $count ->
    [one] { $count } фотография
    [few] { $count } фотографии
    [many] { $count } фотографий
   *[other] { $count } фотографии
}
status-video-opened = Видео открыто в проигрывателе по умолчанию
error-video-play = Не удалось воспроизвести видео: { $technical-details }
error-thumbnail-create = Не удалось создать миниатюру: { $technical-details }
error-catalog-read = Не удалось прочитать каталог: { $technical-details }
status-other-edits = { $author } также редактировал(а) эту фотографию. Эти правки в истории
status-other-edits-assistant = Помощник также редактировал(а) эту фотографию. Эти правки в истории
status-edits-saved-again = Правки снова сохранены
error-edits-save-retry = Не удалось сохранить правки, повторяем попытку: { $technical-details }
status-shared-photo-read-only = Вы не можете редактировать эту фотографию из общего проекта. Создайте виртуальную копию для редактирования
error-edits-read = Не удалось прочитать правки: { $technical-details }
error-soft-proof = Цветопроба выключена: { $technical-details }

# A damaged library. Paths and raw diagnostics are values.
recovery-checking = Проверка библиотеки…
recovery-repairing = Восстановление библиотеки. Это может занять несколько минут…
recovery-replacing = Открытие библиотеки…
# { $kind } is a stable structured-kind key from BackupErrorInfo. The raw
# branch is an unstructured diagnostic and remains verbatim technical details.
# Every branch keeps the legacy "Details: " wrapper byte-identical.
recovery-reason = { $kind ->
    [restore-from-itself] Подробности: Этот файл — сам каталог. Выберите резервную копию
    [backup-missing] Подробности: Резервная копия исчезла: { $path }
    [damaged-copy] Подробности: Копия отличается от исходного файла
    [catalog-unsupported-version] Подробности: Версия схемы каталога { $found } новее поддерживаемой версии { $supported }
    [catalog-not-found] Подробности: Каталог не найден по пути: { $path }
    [catalog-in-use] Подробности: Каталог используется
    [catalog-damaged] Подробности: Каталог повреждён: { $technical-details }
   *[raw] Подробности: { $technical-details }
}
recovery-damaged-title = Ваша библиотека повреждена
recovery-damaged-text = Часть файла с вашей библиотекой и правками не читается. Ваши фотографии не затронуты. Lumenark может попытаться восстановить её и сохранит повреждённый файл.
recovery-damaged-open = Вы можете продолжить без восстановления, но фотографии могут отсутствовать, повреждение может усугубиться, а то, что вы измените сейчас, может быть потеряно.
recovery-wait = Чтобы восстановить её, дождитесь завершения импорта, экспорта и других задач.
recovery-repair = Попытаться восстановить
recovery-show-backups = Показать резервные копии…
recovery-not-now = Не сейчас
recovery-close = Закрыть Lumenark
recovery-try-again = Повторить
recovery-incomplete-title = Библиотеку можно восстановить только частично
recovery-saved-photos = { $count ->
    [one] Можно спасти { $count } фотографию.
    [few] Можно спасти { $count } фотографии.
    [many] Можно спасти { $count } фотографий.
   *[other] Можно спасти { $count } фотографии.
}
recovery-lost-photos = { $count ->
    [one] По крайней мере { $count } фотография потеряна из библиотеки. Её файл не затронут, и вы можете импортировать её снова.
    [few] По крайней мере { $count } фотографии потеряны из библиотеки. Их файлы не затронуты, и вы можете импортировать их снова.
    [many] По крайней мере { $count } фотографий потеряно из библиотеки. Их файлы не затронуты, и вы можете импортировать их снова.
   *[other] По крайней мере { $count } фотографии потеряны из библиотеки. Их файлы не затронуты, и вы можете импортировать их снова.
}
recovery-lost-edits = { $count ->
    [one] { $count } фотография возвращается к более ранним правкам или не имеет их.
    [few] { $count } фотографии возвращаются к более ранним правкам или не имеют их.
    [many] { $count } фотографий возвращаются к более ранним правкам или не имеют их.
   *[other] { $count } фотографии возвращаются к более ранним правкам или не имеют их.
}
recovery-lost-others = { $count ->
    [one] По крайней мере { $count } другая запись потеряна, например шаг истории, папка или ключевое слово.
    [few] По крайней мере { $count } другие записи потеряны, например шаги истории, папки или ключевые слова.
    [many] По крайней мере { $count } других записей потеряно, например шаги истории, папки или ключевые слова.
   *[other] По крайней мере { $count } другие записи потеряны, например шаги истории, папки или ключевые слова.
}
recovery-left-projects = Общие проекты отключены, чтобы ничего не было удалено у других. Вы можете подключиться к ним снова.
recovery-lost-files = Файлы потерянных фотографий
recovery-copy-files = Копировать список
recovery-backup = Последняя хорошая резервная копия от { $time }, с { $count ->
    [one] { $count } фотографией.
    [few] { $count } фотографиями.
    [many] { $count } фотографиями.
   *[other] { $count } фотографиями.
}
recovery-no-backup = В папке резервных копий нет хорошей резервной копии.
recovery-kept = Повреждённый файл сохраняется в любом случае.
recovery-use-repaired = Использовать восстановленную библиотеку
recovery-restore = Восстановить эту резервную копию
recovery-failed-title = Библиотеку нельзя восстановить
recovery-empty = Начать с пустой библиотеки…
recovery-empty-title = Начать с пустой библиотеки?
recovery-empty-text = Фотографии остаются на своих местах, и вы можете импортировать их снова. В новой библиотеке не будет ваших правок, оценок, папок и ключевых слов. Повреждённый файл сохраняется.
recovery-empty-accept = Начать с пустой
recovery-status-repaired = Библиотека восстановлена, потерь не обнаружено. В ней { $count ->
    [one] { $count } фотография.
    [few] { $count } фотографии.
    [many] { $count } фотографий.
   *[other] { $count } фотографии.
} Повреждённый файл сохранён как { $path }
recovery-status-replaced = Библиотека готова. Повреждённый файл сохранён как { $path }

# Settings window, language selector, and literals owned by settings/window.rs.
# Text inside child settings pages is migrated with those pages.
settings-window-title = Настройки
settings-page-general = Общие
settings-page-appearance = Внешний вид
settings-page-import = Импорт
settings-page-metadata = Метаданные
settings-page-collaboration = Совместная работа
settings-page-color = Экран и печать
settings-page-pen = Перо и планшет
settings-page-export = Экспорт
settings-page-codecs = Кодеки

# Codec settings. Provider/library names and versions stay raw at call sites.
# Availability and operation use stable domain keys.
codec-availability = { $status ->
    [built-in] Встроенный
    [installed] Установлен
    [fallback] Резервный вариант совместимости
    [not-offered] Не предлагается
   *[missing] Отсутствует
}
codec-operation = { $operation ->
    [opening] Открытие
   *[exporting] Экспорт
}
codec-provider-built-in = Встроенный
codec-provider-original-file-copy = Копия исходного файла
# { $provider } is a raw technical library name, never translated.
codec-provider-bundled = В комплекте { $provider }
# This registry hint was historically the same bytes on every OS. Do not
# substitute the Library's intentionally OS-specific HEIC guidance.
codec-missing-heic-registry = Для фотографий HEIC нужен libheif с декодером HEVC. В Fedora установите libheif-freeworld из RPM Fusion; в Ubuntu и Debian — libheif1 и libheif-plugin-libde265. Затем перезапустите приложение
# Known non-missing capability details. Missing guidance reuses the shared
# LibraryMissingCodec messages and their stable MissingCodecKind mapping.
codec-detail = { $detail ->
    [always-available] Всегда доступен
    [installed] Установлен
    [jxl-installed] Установлен. Анимация, CMYK и spot-цвета не поддерживаются
    [avif-installed] Установлен. 10-битный HDR-экспорт использует встроенный кодировщик
    [avif-fallback] Резервный вариант совместимости: системный кодировщик AV1 не найден. 10-битный HDR-экспорт всегда использует встроенный кодировщик
    [dng-copy] Экспорт DNG копирует исходный файл
    [not-offered] Эта операция не предлагается
    [jxl-export-not-offered] Экспорт JPEG XL не предлагается
    [heic-export-not-offered] Экспорт HEIC не предлагается
    [raw-export-not-offered] Экспорт RAW не предлагается; экспортируйте в JPEG, PNG, TIFF, WebP или AVIF
    [video-opening-not-offered] Видео хранятся рядом с фотографиями; их воспроизводят другие программы
   *[video-export-not-offered] Экспорт видео не предлагается
}
codec-format-video = Видео
# The legacy English description contains literal backslash-n sequences, not
# newline characters. The Fluent string literals preserve those exact bytes.
codec-settings-description = Фотографии JPEG, PNG, TIFF и RAW встроены. HEIC, AVIF, WebP и JPEG XL используют библиотеки кодеков, установленные на этом компьютере, поэтому то, что открывается, зависит от того, что установлено. Apple ProRAW имеет собственный декодер JPEG XL внутри Lumenark и не требует libjxl. После установки кодека нажмите «Сканировать снова».
codec-settings-rescan = Сканировать снова
codec-settings-rescan-hint = Загрузить библиотеки кодеков снова, например после установки одного из них
codec-settings-rescan-status = Библиотеки кодеков сканированы снова
codec-settings-format-header = Формат
codec-settings-operation-header = Операция
codec-settings-status-header = Состояние
codec-settings-provider-header = Поставщик и руководство
settings-page-backup = Резервное копирование
settings-page-ai = ИИ
settings-page-plugins = Плагины
settings-page-shortcuts = Сочетания клавиш
settings-metadata-creator = Автор и авторские права
settings-metadata-custom-fields = Пользовательские поля
settings-metadata-custom-templates = Шаблоны для пользовательских полей
settings-metadata-sidecars = XMP-сайдкары
settings-color-screen = Цвета экрана
settings-color-hdr = Расширенный динамический диапазон
settings-color-soft-proof = Цветопроба
settings-export-defaults-hint = Это те же варианты, что и в Экспорте. Они используются для каждой фотографии, экспортируемой без пресета.
language-title = Язык
language-system-default = Системный по умолчанию
catalog-label-source = { $autonym } · Исходный
catalog-label-ai-draft = { $autonym } · Черновик ИИ
catalog-label-ai-assisted-reviewed = { $autonym } · С помощью ИИ · проверено
catalog-label-unreviewed = { $autonym } · Не проверено
catalog-label-reviewed = { $autonym } · Проверено
language-catalog-not-loaded = Каталог «{ $requested }» не удалось загрузить.
language-explicit-fallback = «{ $requested }» недоступен; используется { $active-name } ({ $active-tag }).
language-explicit-matched = «{ $requested }» соответствует { $active-name } ({ $active-tag }).
language-system-fallback = Ни один системный язык не соответствует установленному каталогу; используется { $active-name } ({ $active-tag }).
# The button opens the folder where users put language files.
language-open-folder = Открыть папку языков
language-open-folder-hint = Поместите файлы языков (.ftl) в эту папку, чтобы добавить или исправить язык, затем выберите язык снова
language-progress = Переведено { $translated } из { $total } текстов. Для остальных используется английский.
# { $file } is the name of a language file, and { $technical-details } the untranslated reason.
language-file-broken = «{ $file }» нельзя использовать: { $technical-details }
language-file-says-english = «{ $file }» всё ещё говорит, что это английский. Измените строки в его начале, начинающиеся с «# lumenark:»
language-file-right-to-left = «{ $file }» нельзя использовать: Lumenark пока не может отображать текст справа налево
language-file-outdated = { $count ->
    [one] «{ $file }» содержит 1 текст, который не подходит к этой версии Lumenark. Для него используется английский.
    [few] «{ $file }» содержит { $count } текста, которые не подходят к этой версии Lumenark. Для них используется английский.
    [many] «{ $file }» содержит { $count } текстов, которые не подходят к этой версии Lumenark. Для них используется английский.
   *[other] «{ $file }» содержит { $count } текста, которые не подходят к этой версии Lumenark. Для них используется английский.
}
language-system-effective = Используемый язык: { $active-name } ({ $active-tag }).
settings-profiles-title = Профиль настроек
settings-profiles-description = Разные наборы настроек, например для дома и для студии.
settings-start-with = Начинать с
settings-show-filmstrip = Показывать плёнку под фотографией
settings-read-ahead = Читать следующую и предыдущую фотографию заранее
settings-read-ahead-hint = Они открываются быстрее, но требуют до 1 ГБ памяти
settings-histogram = Гистограмма
histogram-brightness = Свет
settings-show-photo-map = Показывать карту для фотографий с местоположением
settings-map-privacy = Карта предоставляется OpenStreetMap, который может видеть, какой район вы просматриваете. Без карты Lumenark не связывается с ним и по-прежнему показывает координаты и место.
settings-restore-panel-layout = Восстановить расположение панелей
settings-restore-panel-layout-hint = Вернуть панели рядом с фотографией на их первоначальные места
status-panels-restored = Панели вернулись на свои первоначальные места
settings-interface-title = Интерфейс
settings-reset-interface = Сбросить интерфейс…
settings-reset-interface-hint = Вернуть вид Lumenark таким, каким он был при первом запуске
settings-reset-confirmation = Это сбрасывает тему, размер текста, панели и их размеры, плёнку, гистограмму, размер миниатюр, то, с чего начинается Lumenark, и язык на «Системный по умолчанию». Несохранённые изменения темы теряются.
settings-reset-preserved = Фотографии, правки, сохранённые темы, профили настроек, сочетания клавиш и все остальные настройки сохраняются.
settings-reset-confirm = Сбросить
dialog-cancel = Отмена
status-interface-reset = Интерфейс выглядит так, как в первый раз
settings-import-description = Что предлагается при импорте фотографий. Вы можете изменить это каждый раз.
settings-import-photos = Импорт фотографий
settings-new-raw = Новые RAW-фотографии
settings-sharpen-new-raw = Начинать с повышения резкости и шумоподавления
settings-sharpen-new-raw-hint = Камеры делают то же самое со своими JPEG-фотографиями. Шумоподавление зависит от значения ISO. Фотографии, которые уже есть в библиотеке, не изменяются.
settings-correct-lens-new-raw = Начинать с исправленного объектива
settings-correct-lens-new-raw-hint = Использует базу данных объективов или то, что камера сохранила в фотографии. Фотографии, которые уже есть в библиотеке, не изменяются.
settings-watched-folder = Отслеживаемая папка
settings-files = Файлы
settings-tethered-sessions = Привязанные сеансы

# Settings profiles. Profile names, setting names, paths, and missing-item
# diagnostics are values, not translated fragments.
profile-save-as-menu = Сохранить как профиль…
profile-none = Нет
profile-selected-changed = { $name } (изменено)
profile-no-profiles = Пока нет профилей
profile-save-as = Сохранить как…
profile-save-as-hint = Сохранить все настройки и расположение панелей под именем
profile-import = Импорт…
profile-import-hint = Добавить профиль из файла и использовать его
profile-undo-switch = Отменить переключение
profile-undo-switch-hint = Вернуть настройки, которые были до этого
profile-always-start = Всегда начинать с этого профиля
profile-always-start-hint = Изменения настроек тогда сохраняются, только если вы обновите профиль
profile-name-hint = Имя
profile-rename = Переименовать
profile-rename-menu = Переименовать…
profile-replace = Заменить
profile-save = Сохранить
status-profile-previous-restored = Предыдущие настройки вернулись
status-profile-renamed = Профиль переименован в «{ $name }»
status-profile-deleted = Профиль «{ $name }» удалён
status-profile-start-with = Lumenark запускается с профилем «{ $name }»
status-profile-start-last = Lumenark запускается с последними настройками
error-profile-use = Не удалось использовать профиль: { $technical-details }
profile-rejected-settings = Эта версия Lumenark не может использовать: { $names }
error-profile-save = Не удалось сохранить профиль: { $technical-details }
status-profile-applied = Используются настройки «{ $name }»
status-profile-saved = Профиль «{ $name }» сохранён
error-profiles-save = Не удалось сохранить профили: { $technical-details }
status-profile-exported = Экспортировано в { $path }
error-profile-export = Не удалось экспортировать профиль: { $technical-details }
error-profile-import = Не удалось импортировать профиль: { $technical-details }
status-profile-imported = Профиль «{ $name }» импортирован
profile-import-missing-header = Отсутствует на этом компьютере, поэтому ваша настройка сохраняется:
# Settings-profile import missing-path problems. { $kind } is the stable
# MissingPathKind key selecting the branch; { $path } is the raw user path,
# never translated. Each branch renders "{label}: { $path }" byte-identical
# to the previous services Display format.
profile-import-missing-path = { $kind ->
    [screen-profile] Цветовой профиль экрана: { $path }
    [soft-proof-profile] Профиль для цветопробы: { $path }
    [export-color-profile] Цветовой профиль для экспорта: { $path }
    [export-folder] Папка для экспорта: { $path }
    [import-folder] Папка для импорта: { $path }
    [watched-folder] Отслеживаемая папка: { $path }
    [watched-destination] Папка для фотографий из отслеживаемой папки: { $path }
    [tether-folder] Папка для привязки: { $path }
   *[profile-import-missing-path-raw] { $path }
}
profile-update = Обновить
profile-update-hint = Сохранить текущие настройки в «{ $name }»
profile-update-disabled-hint = Настройки такие же, как в профиле
profile-more = Ещё
profile-export-menu = Экспорт…
profile-export-hint = Сохранить его как файл для другого компьютера. Он содержит ваши тексты автора и авторских прав, а также имена папок, но не настройки резервного копирования
profile-delete = Удалить
profile-delete-hint = Текущие настройки остаются как есть
profile-file-filter = Профили настроек

# Common black-point, soft-proof, and watermark controls. ICC/RGB/CMYK and
# "version 4" are technical tokens. Enum keys are stable app-side values.
settings-black-point-compensation = Компенсация чёрной точки
settings-black-point-compensation-hint = Делает тени немного светлее, потому что ни одна печать не такая тёмная, как экран. Без неё детали в очень тёмных тенях теряются. Перцептивные таблицы новых профилей (версия 4) всегда делают это.
settings-soft-proof-enabled = Показывать фотографию такой, какой она будет при печати
settings-soft-proof-no-profile = Профиль: Нет профиля
settings-soft-proof-profile = Профиль: { $file-name }
settings-soft-proof-profile-hint = ICC-профиль принтера и бумаги, для RGB или CMYK
file-filter-color-profiles = Цветовые профили
settings-soft-proof-intent = Назначение
rendering-intent = { $intent ->
   *[perceptual] Перцептивное
    [relative-colorimetric] Относительное колориметрическое
}
settings-gamut-warning = Предупреждение о цветовом охвате
settings-gamut-warning-hint = Выделять цвета, которые принтер не может воспроизвести.
settings-watermark-enabled = Водяной знак при экспорте
settings-watermark-enabled-hint = Применяется к каждому экспорту. Водяной знак проекта переопределяет это.
settings-watermark-text = Текст
settings-watermark-position = Положение
settings-watermark-size = Размер
settings-watermark-size-value = { $scale } от ширины
settings-watermark-opacity = Непрозрачность
settings-watermark-color = Цвет
watermark-position = { $position ->
   *[top-center] Сверху по центру
    [top-left] Сверху слева
    [top-right] Сверху справа
    [center-left] По центру слева
    [center] По центру
    [center-right] По центру справа
    [bottom-left] Снизу слева
    [bottom-center] Снизу по центру
    [bottom-right] Снизу справа
}
watermark-color = { $color ->
   *[white] Белый
    [black] Чёрный
}

# Assistant and before/after compare feedback. Zero uses a separate complete
# message because English plural rules have no numeric zero category.
status-assistant-changed-library = Помощник изменил библиотеку
status-assistant-changed = { $count ->
    [one] Помощник изменил фотографию
    [few] Помощник изменил { $count } фотографии
    [many] Помощник изменил { $count } фотографий
   *[other] Помощник изменил { $count } фотографии
}
status-assistant-edited-photo = { $author } редактировал(а) эту фотографию. Вы можете отменить это
status-assistant-edited-photo-default = Помощник редактировал(а) эту фотографию. Вы можете отменить это
error-assistant-read-edits = Не удалось прочитать правки, сделанные в другом месте: { $technical-details }
error-edited-elsewhere = Фотография одновременно редактировалась в другом месте
settings-assistants-title = Помощники
settings-assistants-description = Помощники с MCP, такие как Claude, могут импортировать фотографии, искать в вашей библиотеке, оценивать и редактировать фотографии. Это также работает, пока Lumenark открыт.
settings-assistants-allow-changes = Разрешить изменения
settings-assistants-allow-changes-hint = Помощники никогда не могут удалять фотографии или изменять исходные файлы
settings-assistants-install-instructions = Добавьте это в настройки MCP вашего помощника и перезапустите его:
action-copy = Копировать
status-assistant-settings-copied = Настройки для вашего помощника скопированы
settings-assistants-privacy = Помощники могут отправлять то, что видят, своему поставщику, включая превью фотографий.
settings-assistants-show-changes-hint = Что помощники сделали в этой библиотеке
settings-assistants-show-changes = Показать изменения…
status-compare-on = Сравнение до/после включено — перетащите разделитель
status-compare-off = Сравнение до/после выключено

# Opening photos and reports. Paths, filenames, preset names, author/field
# names, and raw diagnostics are values. Report keys are stable app values.
file-filter-photos = Фотографии
error-open-photo = Не удалось открыть фотографию: { $technical-details }
status-opening-photo = Открытие { $path }…
status-needs-original = Для этого нужен оригинал, который находится на другом компьютере и ещё не здесь
error-open-image = Не удалось открыть изображение: { $technical-details }
status-photo-loaded = Загружено: { $filename } ({ $width }x{ $height })
status-photo-loaded-foreign-edits = Загружено: { $filename } ({ $width }x{ $height }). Найдены чужие правки: { $fields }. Поддерживаемые глобальные поля импортируются при совместимости
opening-report-title = { $report-kind ->
   *[develop] Совместимость проявки для { $filename }
    [combined] Отчёты импорта для { $filename }
    [comments] Проблемы импорта комментариев для { $filename }
}
status-project-preset-applied = Применён пресет проекта «{ $preset-name }»
error-open-compare-photo = Не удалось открыть фотографию для сравнения: { $technical-details }
dialog-edits-save-confirm = Не удалось сохранить последние правки: { $technical-details }{ "\u000A\u000A" }Продолжить и потерять их?
error-file-missing = Файл отсутствует или его диск не подключён: { $path }
error-photo-missing = Фотография отсутствует или её диск не подключён
error-file-changed = Файл был изменён другой программой после импорта: { $path }
error-project-folder-not-found = Папка проекта «{ $project }» на диске не найдена: { $path }. Подключите её диск или выберите другую папку в настройках проекта
error-image-not-in-catalog = Фотография отсутствует в каталоге: { $image }

# Structured service errors: file operations, backup, destination, camera, and
# import/job state. Paths, camera names, and version numbers are values.
error-backup-missing = Резервная копия исчезла: { $path }
error-restore-from-itself = Этот файл — сам каталог. Выберите резервную копию
error-damaged-copy = Копия отличается от исходного файла
error-would-overwrite-original = Отказ в перезаписи исходного изображения: { $path }
error-destination-exists = Целевой файл уже существует: { $path }
error-destination-required = Фотографии на камере или карте памяти должны быть скопированы в папку
error-folder-missing = Эта папка не существует: { $path }
error-source-missing = Исходная папка отсутствует или её диск не подключён: { $path }
error-destination-missing = Целевая папка отсутствует или её диск не подключён: { $path }
error-copy-changed = В библиотеке есть эта фотография, но её файл отсутствует или был изменён: { $path }
error-camera-locked = Камера не показывает фотографии. Разблокируйте её и разрешите доступ к файлам, если она спросит
error-camera-in-use = Другой программой используется камера. Закройте программы, показывающие её фотографии, затем подключите её снова
error-camera-not-allowed = Система не разрешает доступ к камере
error-camera-disconnected = Соединение с камерой потеряно
error-camera-missing = Эта камера не подключена: { $camera }. Подключите её и включите, затем продолжите
error-photo-not-on-camera = Фотографии больше нет на камере
error-job-missing = Этот импорт больше не существует
error-job-running = Этот импорт уже выполняется
error-job-not-startable = Этот импорт завершён
error-job-version = Этот импорт был сохранён другой версией приложения (формат { $version })

# Remaining structured service errors. Paths, preset/camera names, and
# pre-formatted numbers are values. { $technical-details } is the raw,
# untranslated diagnostic payload of a mixed variant; it is identified as
# technical details and is never claimed as translated.
error-still-shared = Проект всё ещё является общим
error-no-camera-jpeg = У этой фотографии нет JPEG от камеры
error-destination-on-camera = Целевая папка находится на камере или карте памяти
error-camera-not-watchable = Отслеживать можно только папки, а не камеры
error-relative-destination = Целевой папке нужен полный путь
error-nested-rule = Умная папка не может быть основана на другой умной папке
error-no-repair-source = Нет другой части фотографии, которая достаточно велика. Используйте меньший размер
error-repair-not-found = Исправление больше не существует
error-unknown-denoise-network = Шум этой фотографии был удалён более новой версией приложения
error-cancelled = Отменено
error-no-subject = Там не выделяется объект. Обведите его рамкой ближе или используйте кисть
error-no-people = Это не было найдено на фотографии. Люди должны быть достаточно крупными и видимыми
error-no-faces = Лица на фотографии не найдены. Они должны быть достаточно крупными и видимыми
error-no-sky = Небо на этой фотографии не найдено. Используйте кисть или градиент
error-lens-profile-library-full = Библиотека профилей объективов достигла предела размера файла или декодированного размера
error-no-lines = Недостаточно чётких линий. Нарисуйте некоторые вдоль стен или краёв
error-nothing-to-group = Нет слоёв для группировки
error-reimport-changed = Состояние сайдкара или каталога изменилось после предварительного просмотра повторного импорта: { $path }. Просмотрите снова
error-file-of-other-photo = Этот файл принадлежит другой фотографии библиотеки: { $path }
error-different-file = Это не та же фотография, потому что её содержимое отличается: { $path }
error-different-kind = RAW-файл и другой формат не могут заменять друг друга: { $path }
error-preset-missing = Пресет проявки «{ $preset }» больше не существует
error-camera-ambiguous = Подключено несколько камер этой модели: { $camera }. Подключите только нужную
error-not-a-brush = Компонент маски { $index } не является кистью
error-mask-index-out-of-bounds = Индекс компонента маски { $index } вне границ
error-layer-not-found = Слой не найден: { $layer }
error-not-a-group = Слой { $layer } не является группой
error-merged-not-added = Объединённая фотография сохранена, но не могла быть добавлена в библиотеку: { $technical-details } ({ $path })
error-camera-reported = Камера сообщила об ошибке: { $technical-details }
error-job-store = Ход импорта не удалось сохранить: { $technical-details }
error-job-damaged = Файл этого импорта повреждён: { $technical-details }
error-network = Сеть ИИ не сработала: { $technical-details }
# Layer-template file problems. problem-kind selects the branch; problem-index,
# problem-name-debug (Rust {:?} format), problem-version, problem-expected,
# mask-kind, mask-width, and mask-height are raw payloads; technical-details is
# the raw wrapped diagnostic. The wrapper prefix "The template file cannot be
# used: " matches the previous ServiceError Display. The problem() prefix
# "template {index} {name:?}: " is baked into each applicable branch,
# byte-identical to the previous flattened strings.
error-template-file = Файл шаблона нельзя использовать: { $problem-kind ->
    [no-templates-to-export] нет шаблонов для экспорта
    [export-serialization] { $technical-details }
    [import-json-parse] { $technical-details }
    [import-deserialization] { $technical-details }
    [not-json-object] файл не является объектом JSON
    [no-valid-format] файл имеет недопустимый формат
    [wrong-file-kind] это файл другого типа
    [no-valid-version] файл имеет недопустимую версию
    [unsupported-version] неподдерживаемая версия файла шаблонов слоёв { $problem-version }; ожидается { $problem-expected }
    [no-template-array] файл не содержит массива шаблонов
    [no-templates] файл не содержит шаблонов
    [template-not-object] шаблон { $problem-index } не является объектом JSON
    [template-unknown-fields] шаблон { $problem-index } имеет неизвестные или отсутствующие поля
    [name-empty-or-whitespace] шаблон { $problem-index } { $problem-name-debug }: имя пустое или окружено пробелами
    [source-size-invalid] шаблон { $problem-index } { $problem-name-debug }: исходный размер должен быть конечным и положительным
    [mask-image] шаблон { $problem-index } { $problem-name-debug }: { $mask-kind ->
        [no-image] маска объекта не имеет изображения
        [not-an-object] изображение маски объекта не является объектом
        [no-valid-width] маска объекта не имеет допустимой ширины
        [no-valid-height] маска объекта не имеет допустимой высоты
        [invalid-dimensions] недопустимые размеры маски объекта { $mask-width }×{ $mask-height }
        [no-valid-runs] маска объекта не имеет допустимых серий
        [incomplete-run] маска объекта имеет незавершённую серию
        [invalid-value] маска объекта имеет недопустимое значение
        [invalid-run-length] маска объекта имеет недопустимую длину серии
        [too-large] маска объекта слишком велика
        [runs-dont-match-dimensions] серии маски объекта не соответствуют её размерам
        [expanded-masks-too-large] развёрнутые маски слишком велики
        [expanded-masks-exceed-limit] развёрнутые маски объекта превышают 64 МиБ
       *[mask-image-raw] { $technical-details }
    }
    [edit-graph-parse] шаблон { $problem-index } { $problem-name-debug }: { $technical-details }
    [settings-outside-layers] шаблон { $problem-index } { $problem-name-debug }: граф правок содержит настройки вне стека слоёв
    [no-layers] шаблон { $problem-index } { $problem-name-debug }: шаблон не содержит слоёв
    [layer-count-mismatch] шаблон { $problem-index } { $problem-name-debug }: количество слоёв не соответствует его графу правок
    [edit-graph-validation] шаблон { $problem-index } { $problem-name-debug }: { $technical-details }
   *[template-file-raw] { $technical-details }
}
error-look-file = «{ $name }» нельзя использовать: { $technical-details }
error-lens-profile-file = «{ $name }» нельзя использовать как профиль объектива: { $technical-details }
error-invalid-parameter = Недопустимый параметр: { $technical-details }

# UI-displayed ImageError variants. Paths, format/operation names, and
# pre-formatted numbers are values. { $technical-details } is the raw,
# untranslated diagnostic payload of a mixed variant; it is identified as
# technical details and is never claimed as translated. Only variants with a
# verified mapper-routed UI display path are mapped; internal/log-only/MCP-only
# diagnostics keep the raw fallback. error-image-raw is displayed through the
# ServiceError::Merge delegation (MergeError::Image first-phase);
# ServiceError::Image does not display Raw directly today.
error-image-decode = Не удалось декодировать изображение по адресу { $path }: { $technical-details }
error-image-heif = Не удалось открыть { $path }: { $technical-details }
error-image-codec = Не удалось: { $operation } { $format } по адресу { $path }: { $technical-details }
error-image-unsupported-format = Неподдерживаемый формат изображения: { $format }
error-image-lens-correction = Коррекция объектива выходит за поддерживаемый числовой диапазон
error-image-io = Ошибка ввода-вывода: { $technical-details }
error-image-invalid-dimensions = Недопустимые размеры изображения: { $width }x{ $height }
error-image-raw = Не удалось прочитать RAW-файл { $path }: { $technical-details }

# UI-displayed MergeError variants. { $name } is the file name only, with the
# same file_name fallback as the previous Display (merge.rs:101-103), so the
# output stays byte-identical. { $technical-details } is the raw, untranslated
# diagnostic payload of a mixed variant. Only variants with a verified
# mapper-routed UI display path are mapped; Cancelled keeps the raw fallback
# because the app guard at merge_window.rs:210-212 discards the error when the
# same progress object is cancelled and shows library-status-merging-stopped
# instead. MergeError::Image delegates to the ImageError messages above.
error-merge-count = Выберите от 2 до { $count } фотографий
error-merge-not-raw = Объединять можно только RAW-фотографии. { $name } — не RAW
error-merge-other-camera = { $name } снята другой камерой
error-merge-other-size = { $name } имеет другой размер
error-merge-unknown-exposure = { $name } не говорит, как она была экспонирована
error-merge-other-scene = { $name } показывает другое, чем остальные фотографии
error-merge-same-exposure = Фотографии имеют одинаковую экспозицию
error-merge-other-focal-length = { $name } снята с другим фокусным расстоянием
error-merge-no-overlap = { $name } недостаточно перекрывается с остальными фотографиями
error-merge-moved = Фотографии не сходятся. Камера могла переместиться между снимками
error-merge-write = Объединённую фотографию не удалось сохранить: { $technical-details }

# UI-displayed CatalogError variants. { $path } and { $name } are raw values;
# { $found } and { $supported } are pre-formatted numbers; { $technical-details }
# is the raw, untranslated diagnostic payload of a mixed variant. Only variants
# with a verified mapper-routed UI display path are mapped; AlreadyExists,
# InUse, Io, and Audit keep the raw fallback. The five custom-metadata variants
# stay owned by the custom-metadata messages. CatalogError::Edits(CoreError)
# messages bake in the "Cannot read or write edits: " wrapper prefix.
error-catalog-database = Ошибка базы данных: { $technical-details }
error-catalog-not-found = Каталог не найден по пути: { $path }
error-catalog-unsupported-version = Версия схемы каталога { $found } новее поддерживаемой версии { $supported }
error-catalog-name-exists = Имя { $name } уже используется здесь
error-catalog-entry-not-found = Папка или ключевое слово не найдены в каталоге
error-catalog-inside-itself = Ничто не может быть перемещено внутрь себя
error-catalog-smart-folder = Умная папка содержит фотографии, соответствующие её правилу, и ничего больше
error-catalog-project-nesting = Проект должен оставаться на верхнем уровне, его нельзя переместить в папку
error-catalog-rule = Не удаётся прочитать или записать правило умной папки: { $technical-details }
error-catalog-invalid-keyword = У ключевого слова должно быть имя без /
error-catalog-damaged = Каталог повреждён: { $technical-details }
error-catalog-invalid-comment = Недопустимый комментарий: { $technical-details }
error-catalog-edits-serialization = Не удаётся прочитать или записать правки: Ошибка сериализации: { $technical-details }
error-catalog-edits-unsupported-edit-version = Не удаётся прочитать или записать правки: Правки используют формат версии { $found }, но это приложение поддерживает до { $supported }
error-catalog-edits-unsupported-capture-time-version = Не удаётся прочитать или записать правки: Сведения о времени съёмки используют версию { $found }, но это приложение поддерживает { $supported }
error-catalog-edits-invalid-capture-time-details = Не удаётся прочитать или записать правки: Недопустимые сведения о времени съёмки: { $technical-details }

# UI-displayed CoreError variants arriving through ServiceError::Template(CoreError).
# These messages bake in the "The template cannot be used: " wrapper prefix.
# Only Serialization and UnsupportedEditVersion have verified mapper-routed UI
# paths (layer_templates.rs:339, :429, :492); all other inner variants keep the
# raw fallback.
error-template-serialization = Шаблон нельзя использовать: Ошибка сериализации: { $technical-details }
error-template-unsupported-edit-version = Шаблон нельзя использовать: Правки используют формат версии { $found }, но это приложение поддерживает до { $supported }

# UI-displayed PeopleError variants. PeopleError has a single variant,
# Model(String): the outer structure maps here and { $technical-details } is
# the raw, untranslated payload string, identified as technical details and
# never claimed as translated. Only variants with a verified mapper-routed UI
# display path are mapped (develop/people_tool.rs:261,
# develop/repair_search.rs:332, develop/area_tools.rs:428,
# develop/layer_templates.rs:460, all via show_task_error); the services-side
# batch template path (develop/layer_template.rs:832-834) is log-only and
# stays raw.
error-people-model = Не удалось выполнить поиск по фотографии: { $technical-details }

# Enlargement and progress of prints. "Print" is the module that puts photos on
# pages, for a printer or a PDF file. Paths and printer names are values.
print-enlarge = Увеличить с помощью ИИ
print-enlarge-hint = Фотографии с меньшим числом пикселей, чем у их отпечатка, получают новые детали от сети на этом компьютере, до четырёхкратной ширины. С видеокартой это занимает секунды на каждую фотографию, без неё — минуты. Предпросмотр этого не показывает
print-enlarge-count = { $count ->
    [one] Увеличивает { $count } фотографию
    [few] Увеличивает { $count } фотографии
    [many] Увеличивает { $count } фотографий
   *[other] Увеличивает { $count } фотографии
}
print-enlarge-none = Все фотографии имеют достаточно пикселей для этого отпечатка
print-progress-photo = Фотография { $current } из { $total }
print-progress-photo-part = Фотография { $current } из { $total }, { $percent }%
print-progress-pages = Подготовка страниц
print-cancel = Отмена
print-cancel-hint = Остановить без печати или записи файла
# A button in the status bar. It stops preparing the current print.
print-stop = Остановить печать
print-stopping = Остановка…
status-print-saved = Сохранено в { $path }
status-print-sent = Отправлено на { $printer }
status-print-stopped = Печать остановлена
error-print = Не удалось напечатать: { $technical-details }
error-printer-list = Не удалось получить список принтеров: { $technical-details }
# The question when the app is closed while a print is prepared.
closing-print-title = Печать ещё подготавливается
closing-print-waiting = Lumenark закроется после печати
closing-print-hint = Если вы остановитесь сейчас, ничего не будет напечатано или сохранено.

# Backup, restore, add-on reports, and Backup-owned closing dialogs. Paths,
# filenames, backup/add-on names, timestamps, and diagnostics are raw values.
backup-window-title = Резервные копии каталога
backup-content = Резервная копия содержит вашу библиотеку, все правки, пресеты и настройки. Также импортированные стили, профили камеры и объектива, плагины и выбранные вами цветовые профили, но не сами фотографии.
backup-file-filter-catalogs = Каталоги
# { $interval } is a stable BackupInterval key.
backup-interval-name = { $interval ->
    [always] Каждый раз
    [daily] Раз в день
    [weekly] Раз в неделю
   *[never] Никогда
}
backup-interval-hint = Только если что-то изменилось с последней резервной копии
# { $kind } is a stable BackupKind key.
backup-kind-name = { $kind ->
    [on-exit] При закрытии
    [manual] Вручную
    [before-restore] Перед восстановлением
   *[before-update] Перед обновлением
}
# { $kind } is a stable AddOnKind key.
backup-add-on-kind-name = { $kind ->
    [look] Стиль
    [camera-profile] Профиль камеры
   *[plugin] Плагин
}
# { $size } is the raw numeric readout, formatted before localization.
backup-size-kilobytes = { $size } КБ
backup-size-megabytes = { $size } МБ
backup-ask-when-closing = Спрашивать при закрытии
backup-ask-me = Спросить меня
backup-and-keep = и сохранить
backup-keep-hint = Старые удаляются, кроме тех, что вы создаёте здесь
backup-folder-button = Папка…
backup-folder-hint = Выберите на другом диске, на случай отказа этого
backup-default-folder = По умолчанию
backup-back-up-now = Создать копию сейчас
backup-no-backups = В этой папке нет резервных копий.
backup-restore-button = Восстановить…
backup-restore-from-file = Восстановить из файла…
backup-restore-from-file-hint = Например, после переезда на другой компьютер
backup-restore-page-button = Восстановить резервную копию…
backup-progress = Создание резервной копии каталога…
backup-restoring-progress = Восстановление каталога…
backup-update-progress = Резервное копирование библиотеки перед её обновлением…
backup-status-backed-up = Резервная копия создана в { $path }
backup-status-updated = Библиотека обновлена для этой версии. Резервная копия находится в { $path }
backup-close-hub-recovery = Сохраните код восстановления Hub перед закрытием Lumenark
backup-catalog-restore-hint = Восстановите резервную копию, чтобы продолжить. Повреждённый каталог сохраняется.
# Error messages use stable structured-kind keys. The raw branch is an
# unstructured diagnostic and remains verbatim technical details. Path,
# version, and diagnostic arguments are raw values, never translated prose.
backup-error-update = { $kind ->
    [restore-from-itself] Этот файл — сам каталог. Выберите резервную копию
    [backup-missing] Резервная копия исчезла: { $path }
    [damaged-copy] Копия отличается от исходного файла
    [catalog-unsupported-version] Версия схемы каталога { $found } новее поддерживаемой версии { $supported }
    [catalog-not-found] Каталог не найден по пути: { $path }
    [catalog-in-use] Каталог используется
    [catalog-damaged] Каталог повреждён: { $technical-details }
   *[raw] { $technical-details }
}
backup-error-closing = { $kind ->
    [restore-from-itself] Этот файл — сам каталог. Выберите резервную копию
    [backup-missing] Резервная копия исчезла: { $path }
    [damaged-copy] Копия отличается от исходного файла
    [catalog-unsupported-version] Версия схемы каталога { $found } новее поддерживаемой версии { $supported }
    [catalog-not-found] Каталог не найден по пути: { $path }
    [catalog-in-use] Каталог используется
    [catalog-damaged] Каталог повреждён: { $technical-details }
   *[raw] { $technical-details }
}
backup-error-create = { $kind ->
    [restore-from-itself] Не удалось создать резервную копию каталога: Этот файл — сам каталог. Выберите резервную копию
    [backup-missing] Не удалось создать резервную копию каталога: Резервная копия исчезла: { $path }
    [damaged-copy] Не удалось создать резервную копию каталога: Копия отличается от исходного файла
    [catalog-unsupported-version] Не удалось создать резервную копию каталога: Версия схемы каталога { $found } новее поддерживаемой версии { $supported }
    [catalog-not-found] Не удалось создать резервную копию каталога: Каталог не найден по пути: { $path }
    [catalog-in-use] Не удалось создать резервную копию каталога: Каталог используется
    [catalog-damaged] Не удалось создать резервную копию каталога: Каталог повреждён: { $technical-details }
   *[raw] Не удалось создать резервную копию каталога: { $technical-details }
}
backup-error-list = { $kind ->
    [restore-from-itself] Не удалось прочитать папку резервных копий: Этот файл — сам каталог. Выберите резервную копию
    [backup-missing] Не удалось прочитать папку резервных копий: Резервная копия исчезла: { $path }
    [damaged-copy] Не удалось прочитать папку резервных копий: Копия отличается от исходного файла
    [catalog-unsupported-version] Не удалось прочитать папку резервных копий: Версия схемы каталога { $found } новее поддерживаемой версии { $supported }
    [catalog-not-found] Не удалось прочитать папку резервных копий: Каталог не найден по пути: { $path }
    [catalog-in-use] Не удалось прочитать папку резервных копий: Каталог используется
    [catalog-damaged] Не удалось прочитать папку резервных копий: Каталог повреждён: { $technical-details }
   *[raw] Не удалось прочитать папку резервных копий: { $technical-details }
}
backup-error-restore = { $kind ->
    [restore-from-itself] Каталог не был восстановлен: Этот файл — сам каталог. Выберите резервную копию
    [backup-missing] Каталог не был восстановлен: Резервная копия исчезла: { $path }
    [damaged-copy] Каталог не был восстановлен: Копия отличается от исходного файла
    [catalog-unsupported-version] Каталог не был восстановлен: Версия схемы каталога { $found } новее поддерживаемой версии { $supported }
    [catalog-not-found] Каталог не был восстановлен: Каталог не найден по пути: { $path }
    [catalog-in-use] Каталог не был восстановлен: Каталог используется
    [catalog-damaged] Каталог не был восстановлен: Каталог повреждён: { $technical-details }
   *[raw] Каталог не был восстановлен: { $technical-details }
}
backup-catalog-open-status = { $kind ->
    [restore-from-itself] Каталог недоступен, правки не будут сохранены: Этот файл — сам каталог. Выберите резервную копию
    [backup-missing] Каталог недоступен, правки не будут сохранены: Резервная копия исчезла: { $path }
    [damaged-copy] Каталог недоступен, правки не будут сохранены: Копия отличается от исходного файла
    [catalog-unsupported-version] Каталог недоступен, правки не будут сохранены: Версия схемы каталога { $found } новее поддерживаемой версии { $supported }
    [catalog-not-found] Каталог недоступен, правки не будут сохранены: Каталог не найден по пути: { $path }
    [catalog-in-use] Каталог недоступен, правки не будут сохранены: Каталог используется
    [catalog-damaged] Каталог недоступен, правки не будут сохранены: Каталог повреждён: { $technical-details }
   *[raw] Каталог недоступен, правки не будут сохранены: { $technical-details }
}
backup-catalog-open-problem = { $kind ->
    [restore-from-itself] Каталог нельзя открыть: Этот файл — сам каталог. Выберите резервную копию
    [backup-missing] Каталог нельзя открыть: Резервная копия исчезла: { $path }
    [damaged-copy] Каталог нельзя открыть: Копия отличается от исходного файла
    [catalog-unsupported-version] Каталог нельзя открыть: Версия схемы каталога { $found } новее поддерживаемой версии { $supported }
    [catalog-not-found] Каталог нельзя открыть: Каталог не найден по пути: { $path }
    [catalog-in-use] Каталог нельзя открыть: Каталог используется
    [catalog-damaged] Каталог нельзя открыть: Каталог повреждён: { $technical-details }
   *[raw] Каталог нельзя открыть: { $technical-details }
}
closing-backup-question = Создать резервную копию каталога перед закрытием?
closing-backup-accept = Создать копию и закрыть
closing-backup-without = Закрыть без копии
closing-backup-failed-title = Резервная копия каталога не создана
closing-backup-close-anyway = Всё равно закрыть
closing-export-title = Фотографии ещё экспортируются
closing-export-waiting-current = Lumenark закроется после текущей фотографии
closing-export-waiting = Lumenark закроется после экспорта
closing-export-hint = Если вы остановитесь сейчас, вы сможете продолжить с остальными в следующий раз.
closing-work-finish = Завершить, затем закрыть
closing-work-stop = Остановить и закрыть
closing-work-cancel-hint = Не закрывать
updating-failed-title = Резервная копия библиотеки не создана
updating-warning = Эта версия Lumenark должна обновить вашу библиотеку. После этого старые версии не смогут её открыть, а без резервной копии вы не сможете вернуться назад.
updating-continue = Обновить без резервной копии
updating-close = Закрыть Lumenark
# { $name } is a raw chosen filename; { $time } is a raw formatted timestamp.
backup-restore-file-question = Восстановить { $name }?
backup-restore-list-question = Восстановить резервную копию от { $time }?
backup-restore-question-text = Библиотека и все правки вернутся к тому состоянию. Изменения с тех пор теряются, если вы не восстановите резервную копию, которая создаётся сейчас. Файлы фотографий не изменяются. История импорта очищается, включая незавершённые импорты.
backup-restore-accept = Восстановить
backup-restore-with-settings = Также восстановить настройки и пресеты
backup-restore-with-settings-hint = Также добавляет отсутствующие цветовые профили (ICC). Настройки резервных копий остаются как есть
backup-restore-missing-add-ons = Отсутствующие стили, профили камеры и плагины всегда добавляются.
# One complete message owns all restore-report punctuation and word order.
# Presence keys are stable: zero/nonzero, missing/other, and none/present.
# { $count } and { $added } are numeric plural operands. { $added } is only an
# aggregate count: these legacy aggregate branches do not claim per-kind counts.
# { $damaged } is a raw path; { $problem } is rendered from its own stable status.
backup-restore-summary = Каталог восстановлен, с { $count ->
    [one] { $count } фотографией
    [few] { $count } фотографиями
    [many] { $count } фотографиями
   *[other] { $count } фотографиями
}{ $damaged-kind ->
    [zero] { "" }
   *[nonzero] . Повреждённый сохраняется как { $damaged }
}{ $settings-kind ->
    [missing] . Резервная копия не содержит настроек и пресетов
   *[other] { "" }
}{ $problem-kind ->
    [none] { "" }
   *[present] . { $problem }
}{ $added-kind ->
    [zero] { "" }
   *[nonzero] . { $added ->
        [one] Добавлен { $added } стиль, профиль или плагин
        [few] Добавлено { $added } стиля, профиля или плагина
        [many] Добавлено { $added } стилей, профилей или плагинов
       *[other] Добавлено { $added } стиля, профиля или плагина
    }
}
backup-settings-restore-failed = Настройки и пресеты не были восстановлены: { $technical-details }
backup-add-ons-title = Некоторые фотографии могут выглядеть иначе
backup-add-ons-missing-label = Фотографии используют их, но их нет на этом компьютере:
backup-add-ons-missing-help = Импортируйте стили и профили камеры в разделе «Стили» в Проявке и установите плагины в настройках. Фотографии сохранят свои правки и после этого будут выглядеть как прежде.
backup-add-ons-failed-label = Они повреждены в резервной копии или не могли быть сохранены:
backup-add-ons-other-versions-label = Эти плагины установлены в другой версии, которая была сохранена:
backup-add-on-failure-look-list = список стилей
backup-add-on-failure-plugin-disabled-list = список отключённых плагинов
# Raw names and freshly rendered stable failure descriptions use these complete
# list messages. The recursive `rest` value is never cached.
backup-add-on-list-one = { $name }
backup-add-on-list-two = { $first }, { $second }
backup-add-on-list-many = { $first }, { $rest }
# Shared with the parent Import session; integration keeps one copy of each.
# { $technical-details } is a raw, untranslated diagnostic, identified as
# technical details and never claimed as translated.
technical-details = Технические подробности: { $technical-details }

# One foreign develop field issue. { $property } and { $value } are raw,
# untranslated values. { $kind } is a stable app-side key. { $value-kind } is
# "zero" without a value and "nonzero" with one; the punctuation is in
# placeables so no quotation marks render literally.
develop-field-issue = { $property }: { $kind ->
    [invalid-value] недопустимое значение
    [out-of-range] вне поддерживаемого диапазона
    [duplicate-property] повторяющееся свойство
    [unsupported-process-version] неподдерживаемая версия процесса
    [missing-process-version] отсутствует версия процесса
    [conflicting-settings] конфликтующие настройки
    [native-graph-present] собственный граф правок Lumenark имеет приоритет
    [catalog-conflict] правки каталога требуют явного подтверждения
   *[unsupported-field] неподдерживаемое поле проявки
}{ $value-kind ->
    [zero] { "" }
   *[nonzero] { " (" }{ $value }{ ")" }
}

# Shared count messages; integration keeps one copy of each. Photo-only counts
# use status-photo-count above.
status-video-count = { $count ->
    [one] { $count } видео
    [few] { $count } видео
    [many] { $count } видео
   *[other] { $count } видео
}
status-photo-and-video-count = { $photos ->
    [one] { $photos } фотография
    [few] { $photos } фотографии
    [many] { $photos } фотографий
   *[other] { $photos } фотографии
} и { $videos ->
    [one] { $videos } видео
    [few] { $videos } видео
    [many] { $videos } видео
   *[other] { $videos } видео
}

# Generic action labels shared by several Library dialogs.
action-save = Сохранить
action-add = Добавить
action-delete = Удалить
action-edit = Редактировать
action-remove = Убрать
action-replace = Заменить
action-rename = Переименовать
action-change = Изменить
action-stop = Остановить
action-merge = Объединить
library-stopping = Остановка…

# Library module: the view, grid, loupe, and compare. Filenames, paths, and
# raw diagnostics are values, not translated fragments.
library-error-read = Не удалось прочитать библиотеку: { $technical-details }
library-error-change = Не удалось изменить библиотеку: { $technical-details }
library-status-opening-video = Открытие { $filename } в видеоплеере…
library-status-removed-from-folder = Удалено из папки: { $count ->
    [one] { $count } фотография
    [few] { $count } фотографии
    [many] { $count } фотографий
   *[other] { $count } фотографии
}
library-status-keyword-removed = Ключевое слово удалено: { $count ->
    [one] { $count } фотография
    [few] { $count } фотографии
    [many] { $count } фотографий
   *[other] { $count } фотографии
}
library-not-available = Библиотека недоступна. Вы по-прежнему можете открывать отдельные фотографии.
library-open-photo = Открыть фотографию…
library-no-match = Ни одна фотография не соответствует фильтру.
library-no-photos-here = Здесь нет фотографий. Перетащите несколько на папку, чтобы добавить их.
library-empty = Ваша библиотека пуста
library-import-photos = Импортировать фотографии…
library-copy-badge = Копия { $variant }
library-new-feedback-badge = 💬 { $count } новых
library-missing = Отсутствует
library-open = Открыть
library-export = Экспорт…
library-export-hint = Экспортировать выбранные фотографии
library-edits-menu = Правки
library-edits-menu-hint = Копировать и вставлять правки, использовать пресеты или сбросить
library-folders-menu = Папки
library-change-capture-time = Изменить время съёмки…
library-change-capture-time-hint = Если часы камеры шли неправильно
library-remove-from-library = Убрать из библиотеки…
library-delete-from-disk = ⚠ Удалить с диска…
library-delete-from-disk-hint = Переместить оригиналы, XMP-сайдкары и сопутствующие файлы RAW+JPEG в корзину ОС. Это не удаление только из каталога
library-open-hint-video = Воспроизвести это видео в проигрывателе по умолчанию
library-open-hint-awaited = Показать превью этой фотографии
library-open-hint-edit = Редактировать эту фотографию
library-no-preview = Нет превью
library-missing-codec-heic = { $os ->
    [linux] Для фотографий HEIC нужен libheif с декодером HEVC. В Fedora установите libheif-freeworld из RPM Fusion; в Ubuntu и Debian — libheif1 и libheif-plugin-libde265. Затем перезапустите приложение
    [windows] Для фотографий HEIC нужны «HEIF Image Extensions» и «HEVC Video Extensions» из Microsoft Store. Затем перезапустите приложение
    [macos] Для фотографий HEIC нужен системный декодер HEVC. Затем перезапустите приложение
   *[other] Фотографии HEIC нельзя открыть в этой системе
}
library-missing-codec-avif = { $os ->
    [linux] Для фотографий AVIF нужен libheif с декодером AV1. Установите libheif и его плагин декодера AV1 (имена пакетов зависят от дистрибутива). Затем перезапустите приложение
    [windows] Для фотографий AVIF нужен установленный libheif с декодером AV1. Затем перезапустите приложение
    [macos] Для фотографий AVIF нужен установленный libheif с декодером AV1. Затем перезапустите приложение
   *[other] Для фотографий AVIF нужен установленный libheif с декодером AV1. Затем перезапустите приложение
}
library-missing-codec-jxl = { $os ->
    [linux] Для фотографий JPEG XL нужен libjxl. В Fedora установите libjxl; в Ubuntu и Debian — libjxl0.7 или libjxl0.11. Затем перезапустите приложение
    [windows] Для фотографий JPEG XL нужен libjxl. Установите библиотеку JPEG XL для вашей операционной системы, например с помощью Homebrew на macOS. Затем перезапустите приложение
    [macos] Для фотографий JPEG XL нужен libjxl. Установите библиотеку JPEG XL для вашей операционной системы, например с помощью Homebrew на macOS. Затем перезапустите приложение
   *[other] Для фотографий JPEG XL нужен libjxl. Установите библиотеку JPEG XL для вашей операционной системы, например с помощью Homebrew на macOS. Затем перезапустите приложение
}
library-missing-codec-webp-decode = { $os ->
    [linux] Для фотографий WebP нужен libwebp. В Fedora установите libwebp; в Ubuntu и Debian — libwebp7. Затем перезапустите приложение
    [windows] Для фотографий WebP нужен libwebp. Установите библиотеку WebP для вашей операционной системы, например с помощью Homebrew на macOS. Затем перезапустите приложение
    [macos] Для фотографий WebP нужен libwebp. Установите библиотеку WebP для вашей операционной системы, например с помощью Homebrew на macOS. Затем перезапустите приложение
   *[other] Для фотографий WebP нужен libwebp. Установите библиотеку WebP для вашей операционной системы, например с помощью Homebrew на macOS. Затем перезапустите приложение
}
library-missing-codec-webp-export = { $os ->
    [linux] Для экспорта WebP нужны libwebp и libwebpmux. В Fedora установите libwebp; в Ubuntu и Debian — libwebp7 и libwebpmux3. Затем перезапустите приложение
    [windows] Для экспорта WebP нужны libwebp и libwebpmux. Установите обе библиотеки WebP для вашей операционной системы, например с помощью Homebrew на macOS. Затем перезапустите приложение
    [macos] Для экспорта WebP нужны libwebp и libwebpmux. Установите обе библиотеки WebP для вашей операционной системы, например с помощью Homebrew на macOS. Затем перезапустите приложение
   *[other] Для экспорта WebP нужны libwebp и libwebpmux. Установите обе библиотеки WebP для вашей операционной системы, например с помощью Homebrew на macOS. Затем перезапустите приложение
}
library-not-for-videos = Это работает только с фотографиями. Дважды щёлкните по видео, чтобы воспроизвести его
library-back-to-grid = Назад к сетке (Esc)
library-no-reference-photo = Нет эталонной фотографии
library-loading = Загрузка…
library-reference = Эталон
library-candidate = Кандидат
library-previous-candidate = Предыдущий кандидат (стрелка влево)
library-next-candidate = Следующий кандидат (стрелка вправо)
library-right-filename = Справа: { $filename }
library-no-photo-selected = Фотография не выбрана
library-back-to-grid-button = Назад к сетке
library-previous-photo = Предыдущая фотография (стрелка влево)
library-next-photo = Следующая фотография (стрелка вправо)
library-position-of = { $position } из { $total }
library-grid = Сетка
library-error-compare-preview = Не удалось обновить превью сравнения: { $technical-details }
library-error-preview-update = Не удалось обновить превью: { $technical-details }
# Library sidebar: places, folder and keyword trees, and their menus. Node
# names are user content and stay raw. { $shared } is "yes" or "no".
library-watch-folder = Отслеживать папку…
library-watch-folder-hint = Импортировать новые фотографии, как только они появляются в папке, например во время съёмки на подключённую камеру
library-find-similar = Найти похожие фотографии…
library-find-similar-hint = Сравнивает, как выглядят показанные сейчас фотографии, например чтобы найти уменьшенные копии. Это читает каждую фотографию один раз, что может занять много времени, но ничего не изменится, пока вы не решите
library-all-photos = Все фотографии
library-unsorted = Без папки
library-projects = Проекты
library-folders = Папки
library-keywords = Ключевые слова
library-projects-empty = Создайте проект, чтобы объединить группу работ.
library-folders-empty = Создайте папку, затем перетащите на неё фотографии.
library-keywords-empty = Выберите фотографии, чтобы добавить к ним ключевые слова.
library-project-settings-title = Настройки проекта
library-default-develop-preset = Пресет проявки по умолчанию
library-default-develop-preset-hint = Применяется, когда внутри этого проекта открывается фотография без правок
library-export-preset = Пресет экспорта
library-export-preset-hint = Применяется при экспорте фотографий этого проекта
library-project-disk-folder = Папка на диске
library-project-disk-folder-hint = Для файлов этого проекта, таких как новые фотографии и экспорты. Существующие файлы остаются на своих местах
library-project-disk-folder-none = Нет. Выберите папку или введите её путь
library-project-disk-folder-note = Она содержит только файлы. Правки, оценки и ключевые слова остаются в библиотеке, поэтому копия папки не содержит их.
library-project-originals-name = Подпапка для новых фотографий
library-project-exports-name = Подпапка для экспорта
library-project-folder-used = Эта папка принадлежит проекту «{ $project }», находится внутри его папки или содержит её. Выберите другую.
library-project-folder-names = Подпапкам нужны два разных имени без таких символов, как / или :
library-project-folder-missing = Эта папка и папка вокруг неё не существуют, или их диск не подключён.
library-project-folder-relative = Введите полный путь папки.
library-project-folder-on-camera = Эта папка находится на камере или карте памяти. Выберите папку на этом компьютере или другом диске.
library-project-folder-failed = Не удалось создать папку: { $technical-details }
library-project-folder-lost = Папки этого проекта нет. Возможно, её диск не подключён. Если её переместили или переименовали, выберите её новое место и сохраните: фотографии с тем же содержимым будут снова найдены там.
library-project-all-inside = Все фотографии этого проекта хранятся в нём
library-project-elsewhere = Хранятся в другом месте: { $count } из { $total } фотографий
library-show-them = Показать их
library-only-elsewhere = Показаны только фотографии вне папки проекта на диске
library-show-all-again = Показать все
library-status-already-in = Уже в { $name }
library-status-added-to = Добавлено в { $name }: { $count ->
    [one] { $count } фотография
    [few] { $count } фотографии
    [many] { $count } фотографий
   *[other] { $count } фотографии
}
library-delete-smart-folder-title = Удалить умную папку { $name }?
library-delete-smart-folder-text = { $shared ->
    [yes] Все фотографии остаются в библиотеке. Она больше не синхронизируется здесь, но остаётся в Hub и на других компьютерах. Вы можете отменить это, пока не закроете Lumenark.
   *[no] Все фотографии остаются в библиотеке. Вы можете отменить это, пока не закроете Lumenark.
}
library-delete-folder-title = Удалить папку { $name }?
library-delete-folder-text = { $shared ->
    [yes] Её подпапки также удаляются. Все фотографии остаются в библиотеке. Она больше не синхронизируется здесь, но остаётся в Hub и на других компьютерах. Вы можете отменить это, пока не закроете Lumenark.
   *[no] Её подпапки также удаляются. Все фотографии остаются в библиотеке. Вы можете отменить это, пока не закроете Lumenark.
}
library-delete-keyword-title = Удалить ключевое слово { $name }?
library-delete-keyword-text = Оно удаляется со всех фотографий вместе с вложенными в него ключевыми словами. Фотографии остаются в библиотеке. Вы можете отменить это, пока не закроете Lumenark.
library-folders-hint = Папки существуют только в Lumenark. Фотография может быть в нескольких из них, и её файл никогда не перемещается
library-keywords-hint = Фотография с ключевым словом также находится по окружающим его ключевым словам
library-header-menu-hint = Изменить то, что выбрано ниже
library-header-menu-disabled-hint = Сначала выберите что-нибудь ниже
library-new-folder-hint = Новая папка
library-new-keyword-hint = Новое ключевое слово
library-shared-project-locked = Вы не можете изменять этот общий проект
library-shared-project-menu = Общий проект…
library-invite-members = Пригласить и участники…
library-members = Участники…
library-sync-now = Синхронизировать сейчас
library-stop-sharing = Прекратить доступ…
library-leave = Покинуть…
library-share = Поделиться…
library-edit-rule = Изменить правило
library-project-settings-menu = Настройки проекта…
library-import-into-folder = Импортировать в папку…
library-new-subfolder = Новая подпапка
library-new-keyword-inside = Новое ключевое слово внутри
library-move-to = Переместить в
library-top-level = Верхний уровень
library-merge-into = Объединить с
library-merge-into-hint = Заменить это ключевое слово другим на всех фотографиях
library-delete-menu = Удалить…
library-none-choice = — нет —

# Library filter bar and smart-folder rule editing. { $color } is a stable
# app-side key (the canonical catalog value), not translated data.
library-search-hint = Поиск
library-at-least = Не менее
library-flag-picks = Избранные
library-flag-none = Без флага
library-flag-rejects = Отклонённые
library-flag-pick = Избранное
library-flag-reject = Отклонено
library-date-from = С
library-date-to = по
library-any-time = За всё время
library-last-days = Последние { $days } дней
library-any-camera = Любая камера
library-any-lens = Любой объектив
library-selected-cameras = { $count ->
    [one] { $count } камера
    [few] { $count } камеры
    [many] { $count } камер
   *[other] { $count } камеры
}
library-selected-lenses = { $count ->
    [one] { $count } объектив
    [few] { $count } объектива
    [many] { $count } объективов
   *[other] { $count } объектива
}
library-clear-filter = Сбросить фильтр
library-shown-selected = Показано { $shown } из { $total }, выбрано { $selected }
library-select-all = Выбрать все
library-select-none = Снять выделение
library-save-as-smart-folder = Сохранить как умную папку
library-save-as-smart-folder-hint = Папка, которая всегда содержит показанные сейчас фотографии и новые подходящие
library-rule-of = Правило { $name }:
library-rule-hint = Выберите папку или ключевое слово слева и фильтр выше.
library-save-rule = Сохранить правило
library-save-rule-disabled-hint = Умная папка не может быть основана на другой умной папке
library-match-all = Все
library-match-all-hint = Должны выполняться все условия (И)
library-match-any = Любое
library-match-any-hint = Может выполняться любое условие (ИЛИ)
library-photo-size-hint = Размер фотографий
library-second-window-hint = Показать выбранную фотографию крупно на другом экране
library-second-window = Второе окно
library-focus-mode-hint = Показывать только фотографию, без панелей
library-focus-mode = Режим фокуса
library-select-photo-first = Сначала выберите фотографию
library-compare = Сравнить
library-compare-hint = Сравнить две фотографии бок о бок
library-loupe = Лупа
library-loupe-hint = Показать выбранную фотографию крупно
library-grid-hint = Показать маленькие фотографии
library-date-hint = Год-месяц-день
library-color-label = { $color ->
    [red] Красный
    [orange] Оранжевый
    [yellow] Жёлтый
    [green] Зелёный
    [blue] Синий
    [purple] Фиолетовый
   *[magenta] Пурпурный
}
# Library details panel. Keyword paths and file names are user content.
library-select-photo-hint = Выберите фотографию, чтобы оценить её или добавить в папки.
library-double-click-hint = Дважды щёлкните по фотографии, чтобы редактировать её, или по видео, чтобы воспроизвести его.
library-edits-menu-button = Правки ⏷
library-folders-menu-button = Папки ⏷
library-shared-no-edit = Вы не можете редактировать некоторые из этих фотографий общих проектов.
library-suggest-keywords = Предложить ключевые слова
library-suggest-keywords-hint = Позволить ИИ найти ключевые слова для выбранных фотографий
library-file-missing = Файл отсутствует
library-file = Файл
library-jpeg = JPEG
library-taken = Дата съёмки
library-size = Размер
# An example of a keyword below another one.
library-keyword-example-hint = Места/Италия
library-keyword-remove-hint = { $path }{ "\u000A" }Нажмите, чтобы убрать
library-keyword-removable = { $name } ✖
library-keyword-removable-count = { $name } ({ $count }) ✖
library-new-folder-button = + Новая папка
library-remove-from-folder = Убрать из этой папки
library-remove-from-folder-hint = Фотография остаётся в библиотеке и в её других папках

# Library capture-time dialog. Dates, offsets, and zone names are raw values;
# EXIF and XMP are technical tokens.
library-capture-time-title = Изменение времени съёмки: { $count ->
    [one] { $count } фотография
    [few] { $count } фотографии
    [many] { $count } фотографий
   *[other] { $count } фотографии
}
library-capture-time-originals-stay = Исходные файлы остаются как есть.
library-capture-time-local-unchanged = Локальные значения даты и времени остаются неизменными.
library-unknown = Неизвестно
library-new-utc-offset = Новое смещение UTC: { $offset }
library-capture-time-restore-original = Восстановить исходное значение файла, включая его смещение и зону.
library-capture-time-offset-error = Введите смещение вида +02:00 или -05:30 или оставьте поле пустым
library-capture-time-exact-error = Введите дату и время вида 2025-12-31 18:30:00
library-reset-to-original = Сбросить к исходному
library-move-by-amount = Сдвинуть на величину
library-move-by-amount-hint = Например, после поездки с неправильным часовым поясом
library-later = Позже
library-earlier = Раньше
library-days = Дни
library-hours = Часы
library-minutes = Минуты
library-seconds = Секунды
library-exact-time-of-photo = Введите точное время фотографии
library-exact-time-hint = Например, по часам на фотографии или с другой камеры
library-others-move-same = Остальные сдвигаются на ту же величину.
library-year-month-day-hours-minutes = Год-месяц-день часы:минуты
library-change-utc-offset = Изменить смещение UTC
library-change-utc-offset-hint = Например, +02:00 или -05:30. Именованные зоны не преобразуются.
library-offset-empty-hint = Оставьте пустым, если смещение неизвестно. Локальное время остаётся неизменным.
library-same-offset-all = Одинаковое смещение применяется к каждой выбранной фотографии.
library-previous-photo-hint = Предыдущая фотография
library-next-photo-hint = Следующая фотография
library-photo = Фото
library-now = Сейчас
library-new = Новое
library-stays-as-it-is = Остаётся как есть
library-and-more = И ещё { $count }
library-no-time-to-change = Без времени для изменения, поэтому они остаются как есть: { $count ->
    [one] { $count } фотография
    [few] { $count } фотографии
    [many] { $count } фотографий
   *[other] { $count } фотографии
}
library-status-capture-time-changed = Время съёмки изменено: { $count ->
    [one] { $count } фотография
    [few] { $count } фотографии
    [many] { $count } фотографий
   *[other] { $count } фотографии
}
library-status-capture-time-offset-changed = Смещение времени съёмки изменено: { $count ->
    [one] { $count } фотография
    [few] { $count } фотографии
    [many] { $count } фотографий
   *[other] { $count } фотографии
}
library-status-capture-time-reset = Время съёмки сброшено: { $count ->
    [one] { $count } фотография
    [few] { $count } фотографии
    [many] { $count } фотографий
   *[other] { $count } фотографии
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
        [estimated] оценено по изменению файла
        [edited] изменено
       *[legacy] устаревшее
    }
    [offset-provenance] { $time } — { $offset }, { $provenance-kind ->
        [none] { "" }
        [exif] EXIF
        [xmp] XMP
        [estimated] оценено по изменению файла
        [edited] изменено
       *[legacy] устаревшее
    }
    [zone-provenance] { $time } — { $zone }, { $provenance-kind ->
        [none] { "" }
        [exif] EXIF
        [xmp] XMP
        [estimated] оценено по изменению файла
        [edited] изменено
       *[legacy] устаревшее
    }
   *[offset-zone-provenance] { $time } — { $offset }, { $zone }, { $provenance-kind ->
        [none] { "" }
        [exif] EXIF
        [xmp] XMP
        [estimated] оценено по изменению файла
        [edited] изменено
       *[legacy] устаревшее
    }
}

# Library comment thread. Author names and comment bodies are user content.
library-comments = Комментарии
library-comments-multiple = Комментарии редактируются по одной фотографии за раз. Выберите одну фотографию, чтобы читать и писать её комментарии.
library-comments-video = У видео нет комментариев в этой версии.
library-no-comments-yet = Пока нет комментариев.
library-comment-signed-hint = Новые комментарии подписываются «{ $author }». Измените имя в настройках совместной работы.
library-write-comment = Написать комментарий
library-delete-comment-question = Удалить этот комментарий?
library-status-comment-added = Комментарий добавлен
library-status-comment-saved = Комментарий сохранён
library-status-comment-deleted = Комментарий удалён

# Library description and custom-field editors. { $field } and { $name } are
# stable keys or raw user content; custom field labels are user content.
library-description-field = { $field ->
    [title] Заголовок
    [caption] Подпись
    [creator] Автор
   *[copyright] Авторские права
}
library-description-field-in-text = { $field ->
    [title] заголовок
    [caption] подпись
    [creator] автор
   *[copyright] авторские права
}
library-gps-location-in-text = местоположение GPS
library-custom-field = Пользовательское поле
library-custom-field-in-text = «{ $name }»
library-remove-field-hint = Убрать поле: { $field }
library-status-description-changed = { $field-kind ->
    [fixed] { $field ->
        [title] Заголовок
        [caption] Подпись
        [creator] Автор
        [location] GPS
       *[copyright] Авторские права
    }
    [custom] { $name }
   *[custom-missing] Пользовательское поле
}: { $count ->
    [one] изменена { $count } фотография
    [few] изменены { $count } фотографии
    [many] изменено { $count } фотографий
   *[other] изменено { $count } фотографии
}
library-remove-field-question = Убрать поле «{ $field }» у { $count ->
    [one] { $count } фотографии
    [few] { $count } фотографий
    [many] { $count } фотографий
   *[other] { $count } фотографии
}?
library-replace-field-question = Заменить поле «{ $field }» у { $count ->
    [one] { $count } фотографии
    [few] { $count } фотографий
    [many] { $count } фотографий
   *[other] { $count } фотографии
}?
library-description-question-text = У некоторых из них оно уже есть.
library-fill-creator-copyright = Заполнить автора и авторские права
library-fill-creator-copyright-hint = Использовать тексты из настроек там, где их не хватает
library-status-creator-copyright-changed = Автор и авторские права: { $count ->
    [one] изменена { $count } фотография
    [few] изменены { $count } фотографии
    [many] изменено { $count } фотографий
   *[other] изменено { $count } фотографии
}
library-custom-fields-button = Пользовательские поля…
library-custom-fields-hint = Добавить поля для другой информации, такой как клиент или номер заказа
library-fill-in-menu = Заполнить ⏷
library-fill-in-hint = Использовать шаблон для пользовательских полей, у которых ещё нет значения
library-status-template-nothing = { $name }: нечего было заполнять
library-status-template-changed = { $name }: { $count ->
    [one] изменена { $count } фотография
    [few] изменены { $count } фотографии
    [many] изменено { $count } фотографий
   *[other] изменено { $count } фотографии
}
library-error-gps-location = Это не местоположение GPS: используйте градусы, например 48.505, 2.26
library-different-values = Разные значения
library-location-hint = Например, 48.505, 2.26
library-error-find-photos-without-metadata = Не удалось найти фотографии без метаданных: { $technical-details }
library-error-read-photos-metadata = Не удалось прочитать метаданные фотографий: { $technical-details }
library-template-added-hint = Добавляется к импортированным фотографиям, у которых нет автора или авторских прав.
library-your-name-hint = Ваше имя
library-copyright-hint = © { "{year}" } Ваше имя
library-year-hint = { "{year}" } — год, в котором была снята фотография.
# Library photo merging. { $kind } and { $projection } are stable app-side
# keys; file names are raw values.
library-merge-to-hdr = Объединить в HDR…
library-merge-to-hdr-hint = Создаёт одну фотографию из RAW-фотографий одной сцены с разной экспозицией. В ней есть детали в светлых и тёмных частях, и её можно редактировать как RAW-фотографию
library-merge-to-panorama = Объединить в панораму…
library-merge-to-panorama-hint = Создаёт одну широкую фотографию из перекрывающихся RAW-фотографий. Её можно редактировать как RAW-фотографию
library-status-merge-wait = Дождитесь объединения остальных фотографий
library-status-merge-select-two = Выберите хотя бы две разные фотографии
library-merge-title = Объединить { $count ->
    [one] { $count } фотографию
    [few] { $count } фотографии
    [many] { $count } фотографий
   *[other] { $count } фотографии
} в { $kind ->
    [hdr] HDR
   *[panorama] панораму
}
library-merge-saved-as = Она сохраняется как DNG-файл рядом с фотографиями. Они остаются как есть.
library-merge-problem-raw-only = Объединять можно только RAW-фотографии
library-merge-problem-too-many = Выберите не более { $max } фотографий
library-merge-problem-cameras = Фотографии сняты разными камерами
library-status-merging = Объединение фотографий…
library-status-merging-stopped = Объединение остановлено
library-error-merge = Не удалось объединить фотографии: { $technical-details }
library-merge-progress = Объединение фотографий
library-hdr-description = Новая фотография выглядит как та, что со средней экспозицией, но сохраняет детали в светлых и тёмных частях. В Проявке уменьшите Экспозицию и увеличьте Тени, чтобы показать их.
library-hdr-align = Выровнять фотографии
library-hdr-align-hint = Для фотографий, снятых без штатива
library-hdr-remove-movement = Убрать движение
library-hdr-remove-movement-hint = Использует только одну фотографию, где что-то двигалось, например люди или листья
library-panorama-description = Фотографии должны перекрываться, лучше всего на треть, и быть снятыми с одного места. Их порядок не важен.
library-projection = Проекция
library-projection-name = { $projection ->
    [automatic] Автоматически
    [perspective] Перспектива
    [cylinder] Цилиндр
   *[sphere] Сфера
}
library-projection-hint = { $projection ->
    [automatic] Выбирает проекцию по тому, сколько показывают фотографии
    [perspective] Все прямые линии остаются прямыми. Для узких видов
    [cylinder] Вертикальные линии остаются прямыми. Для широких видов
   *[sphere] Для видов, которые широкие и высокие, вплоть до круговых
}
library-panorama-crop = Обрезать пустые края
library-panorama-crop-hint = Края панорамы не прямые. Без этого области вокруг неё будут чёрными
library-status-merged = Объединено в { $name }{ $not-aligned-kind ->
    [zero] { "" }
   *[nonzero] { ". " }Не удалось выровнять: { $not-aligned ->
        [one] { $not-aligned } фотография
        [few] { $not-aligned } фотографии
        [many] { $not-aligned } фотографий
       *[other] { $not-aligned } фотографии
    }
}

# Library missing-file search. Paths and reasons are raw values. { $state } is
# "stopped" or "finished"; the *-kind arguments are "zero" or "nonzero".
library-find-missing-file = Найти отсутствующий файл…
library-find-missing-file-hint = Выберите, где файл находится сейчас. Другие отсутствующие фотографии, перемещённые так же, тоже будут найдены
library-search-folder-button = Искать в папке отсутствующие файлы…
library-search-folder-hint = Ищет все отсутствующие файлы библиотеки в папке и её подпапках по имени и содержимому
library-missing-files = Отсутствующие файлы: { $count }
library-missing-files-hint = Их файлы были перемещены, переименованы или удалены, или их диск не подключён
library-show-only-these = Показать только их
library-status-wait-search-import = Дождитесь завершения текущего поиска или импорта
library-status-looking-for-missing = Поиск отсутствующих файлов…
library-error-check-files = Не удалось проверить файлы: { $technical-details }
library-error-no-file-found = Файл не был найден снова: { $technical-details }
library-stop-search = Остановить поиск
library-progress-of = { $done } из { $total }
library-status-search-result = { $state ->
    [stopped] Поиск остановлен
   *[finished] Поиск завершён
}: { $found ->
    [one] найдена снова { $found } фотография
    [few] найдены снова { $found } фотографии
    [many] найдено снова { $found } фотографий
   *[other] найдено снова { $found } фотографии
}{ $companions-kind ->
    [zero] { "" }
   *[nonzero] { ", " }JPEG к RAW-фотографиям: { $companions }
}{ $missing-kind ->
    [zero] { "" }
   *[nonzero] { ", " }всё ещё отсутствуют: { $missing }
}{ $failed-kind ->
    [zero] { "" }
   *[nonzero] { ", " }не прочитано: { $failed }
}{ $details-kind ->
    [zero] { "" }
   *[nonzero] { ": " }{ $technical-details }
}
library-find-file-dialog-title = Найти { $name }
library-search-folder-dialog-title = Поиск в папке отсутствующих файлов

# Library RAW+JPEG pairs.
library-combine-pairs = Объединить RAW и JPEG
library-combine-pairs-hint = Выбранные RAW- и JPEG- или HEIC-фотографии с одинаковым именем становятся одной фотографией, если они в одной папке или сняты в одно время. Файлы остаются на своих местах
library-separate-pairs = Разделить RAW и JPEG
library-separate-pairs-hint = JPEG становится отдельной фотографией с теми же метаданными, но без правок
library-error-find-pairs = Не удалось найти пары RAW и JPEG: { $technical-details }
library-status-pairs-not-combined-copies = Не объединено, потому что у JPEG есть виртуальные копии. Сначала удалите их
library-status-pairs-none-selected = Не выбраны RAW- и JPEG-фотографии с одинаковым именем
library-status-pairs-combined = RAW и JPEG объединены: { $count ->
    [one] { $count } фотография
    [few] { $count } фотографии
    [many] { $count } фотографий
   *[other] { $count } фотографии
}
library-error-combine-pairs = Не удалось объединить RAW и JPEG: { $technical-details }
library-pair-question-title = Объединить RAW и JPEG: { $count ->
    [one] { $count } фотография
    [few] { $count } фотографии
    [many] { $count } фотографий
   *[other] { $count } фотографии
}?
library-pair-question-text = У RAW- и JPEG-фотографии разные оценки, метки, флаги или тексты, или у JPEG есть правки. Что вы хотите сохранить? Ключевые слова и папки обоих сохраняются.
action-combine = Объединить
library-pair-raw-choice = RAW-фотографии
library-pair-raw-hint = Правки JPEG-фотографии удаляются. Это нельзя отменить.
library-pair-jpeg-choice = JPEG-фотографии
library-pair-jpeg-hint = Если у неё есть правки, они заменяют правки RAW-фотографии, которые остаются в истории. На RAW-фотографии они могут выглядеть иначе.
library-error-separate-pairs = Не удалось разделить RAW и JPEG: { $technical-details }
library-status-pairs-separated = RAW и JPEG разделены: { $count ->
    [one] { $count } фотография
    [few] { $count } фотографии
    [many] { $count } фотографий
   *[other] { $count } фотографии
}{ $failed-kind ->
    [zero] { "" }
   *[nonzero] { ", " }не удалось: { $failed }
}{ $details-kind ->
    [zero] { "" }
   *[nonzero] { ": " }{ $technical-details }
}
# Library similar-photo search and review. { $state } is "stopped", "no-new",
# "none", or "found"; { $choice } is "skip", "replace", or "keep-both"; the
# *-kind and sep-* arguments are stable app-side keys.
library-status-looking-for-similar = Поиск похожих фотографий…
library-error-find-similar = Не удалось найти похожие фотографии: { $technical-details }
library-similar-photos-button = Похожие фотографии: { $count ->
    [one] { $count } группа
    [few] { $count } группы
    [many] { $count } групп
   *[other] { $count } группы
}…
library-show-kept-button = Показать ранее сохранённые: { $count ->
    [one] { $count } фотография
    [few] { $count } фотографии
    [many] { $count } фотографий
   *[other] { $count } фотографии
}…
library-show-kept-hint = Решить снова о похожих фотографиях, которые вы хотели сохранить
library-similar-stop-hint = Фотографии, которые уже сравнивались, не читаются снова в следующий раз
library-similar-progress-hint = Поиск похожих фотографий
library-status-similar-found = { $state ->
    [stopped] Поиск похожих фотографий остановлен. Следующий продолжит с того места
    [no-new] Нет новых похожих фотографий среди { $count ->
        [one] { $count } фотографии
        [few] { $count } фотографий
        [many] { $count } фотографий
       *[other] { $count } фотографии
    }
    [none] Нет похожих фотографий среди { $count ->
        [one] { $count } фотографии
        [few] { $count } фотографий
        [many] { $count } фотографий
       *[other] { $count } фотографии
    }
   *[found] { $groups ->
        [one] { $groups } группа
        [few] { $groups } группы
        [many] { $groups } групп
       *[other] { $groups } группы
    } похожих фотографий среди { $count ->
        [one] { $count } фотографии
        [few] { $count } фотографий
        [many] { $count } фотографий
       *[other] { $count } фотографии
    }
}{ $kept-kind ->
    [zero] { "" }
   *[nonzero] { ", " }сохранено ранее: { $kept }
}{ $left-out-kind ->
    [zero] { "" }
   *[nonzero] { ", " }не удалось сравнить: { $left-out }
}
library-similar-choice-name = { $choice ->
    [skip] Убрать
    [replace] Заменить
   *[keep-both] Оставить оба
}
library-similar-choice-description = { $choice ->
    [skip] Оставить только фотографию слева
    [replace] Файл правой фотографии, правки левой
   *[keep-both] Обе остаются и больше не находятся вместе
}
library-similar-choice-key-hint = { $choice ->
    [skip] Фотография справа удаляется из библиотеки, когда вы применяете это.
    [replace] Левая фотография сохраняет всё, кроме файла. Запись справа удаляется со своими правками. Прежний файл остаётся на диске.
   *[keep-both] Пока у одной из них не появится другой файл.
} Также клавиша { $number }
library-similar-choice-disabled-hint = RAW-файл и другой формат не могут заменять друг друга, как и фотографии, состоящие из RAW- и JPEG-файла
library-similar-kept-before = Сохранено ранее
library-similar-undecided = Без решения
library-similar-stays = Остаётся
library-similar-similar = Похожая
library-similar-better-hint = Она остаётся вместо фотографии слева, а вы решите о той позже
library-similar-remove-rest = Убрать остальные
library-similar-remove-rest-hint = Убрать все фотографии этой группы, о которых вы не решили. Ничего не произойдёт, пока вы не примените выбор
library-similar-measuring = Сравнение резкости…
library-similar-undecided-count = Без решения: { $count }
library-similar-apply = Применить выбор
library-similar-apply-confirm = Применить выбор…
library-similar-apply-disabled-hint = Пока нет выбора. Фотографии без решения остаются
library-similar-decisions-summary = Убрать: { $removed } · Заменить: { $replaced } · Оставить: { $kept }
library-status-similar-applied = Похожие фотографии: { $replaced-kind ->
    [zero] { "" }
   *[nonzero] заменено: { $replaced }
}{ $removed-kind ->
    [zero] { "" }
   *[nonzero] { $sep-removed ->
        [yes] { ", " }
       *[no] { "" }
    }убрано: { $removed }
}{ $kept-kind ->
    [zero] { "" }
   *[nonzero] { $sep-kept ->
        [yes] { ", " }
       *[no] { "" }
    }оставлено: { $kept }
}
library-similar-question-text = { $replaced-kind ->
    [zero] { "" }
   *[nonzero] { $replaced ->
        [one] { $replaced } фотография будет использовать другой файл и сохранит правки.
        [few] { $replaced } фотографии будут использовать другой файл и сохранят правки.
        [many] { $replaced } фотографий будет использовать другой файл и сохранит правки.
       *[other] { $replaced } фотографии будет использовать другой файл и сохранит правки.
    }
}{ $removed-kind ->
    [zero] { "" }
   *[nonzero] { $sep-removed ->
        [yes] { " " }
       *[no] { "" }
    }{ $removed ->
        [one] { $removed } фотография будет удалена
        [few] { $removed } фотографии будут удалены
        [many] { $removed } фотографий будет удалено
       *[other] { $removed } фотографии будет удалено
    }, вместе с виртуальными копиями, правками, оценками и ключевыми словами.
}{ $kept-kind ->
    [zero] { "" }
   *[nonzero] { $sep-kept ->
        [yes] { " " }
       *[no] { "" }
    }{ $kept ->
        [one] { $kept } фотография будет сохранена и больше не будет найдена как похожая.
        [few] { $kept } фотографии будут сохранены и больше не будут найдены как похожие.
        [many] { $kept } фотографий будет сохранено и больше не будет найдено как похожее.
       *[other] { $kept } фотографии будет сохранено и больше не будет найдено как похожее.
    }
}
library-similar-close-question = Закрыть без применения { $count ->
    [one] { $count } выбора
    [few] { $count } выборов
    [many] { $count } выборов
   *[other] { $count } выбора
}?
library-similar-close-text = Все фотографии остаются как есть.
action-close = Закрыть
library-similar-apply-question = Применить { $count ->
    [one] { $count } выбор
    [few] { $count } выбора
    [many] { $count } выборов
   *[other] { $count } выбора
}?
action-apply = Применить
library-similar-undo-hint = Вы можете отменить это, пока не закроете Lumenark.
library-similar-undo-hover-hint = Вы можете отменить это, пока не закроете Lumenark
library-similar-show-kept-button = Показать сохранённые ранее: { $count }…
library-similar-show-kept-hint = Искать снова среди похожих фотографий, которые вы хотели сохранить
library-similar-keep-files = Оставить удалённые файлы на диске
library-similar-trash-files = Переместить удалённые файлы в корзину
library-similar-trash-warning = ⚠ Оригиналы, XMP-сайдкары и JPEG-файлы RAW-фотографий покидают свои папки. Это нельзя отменить, и прежние изменения библиотеки тоже нельзя будет отменить
library-status-similar-wait-loaded = Дождитесь загрузки обеих фотографий, затем повторите
library-error-similar-save-edits = Ничего не изменилось, потому что не удалось сохранить правки: { $technical-details }
library-similar-all-photos = Все фотографии
library-similar-all-photos-hint = Назад ко всем фотографиям (Esc)
library-similar-group-of = Группа { $group } из { $groups }, { $count ->
    [one] { $count } фотография
    [few] { $count } фотографии
    [many] { $count } фотографий
   *[other] { $count } фотографии
}
library-similar-identical = Файлы идентичны
library-similar-look-alike = Они выглядят похоже. Это может быть копия или другая фотография того же объекта
library-similar-not-compared = Не сравнено: { $count ->
    [one] { $count } фотография
    [few] { $count } фотографии
    [many] { $count } фотографий
   *[other] { $count } фотографии
}
library-similar-missing-files = Отсутствующие файлы: { $count }
library-similar-not-read = Не прочитано
library-similar-apply-first = Сначала примените ваш выбор
library-similar-video = Видео

# Library undo and redo. { $step } is the stable LibraryStepKind key; { $verb } and
# { $travel } are the stable keys "undo" or "redo".
library-undo = Отменить
library-redo = Повторить
library-undo-hint = { $travel ->
    [undo] Отменить
   *[redo] Повторить
}: { $step ->
    [add-to-folder] Добавление в папку
    [remove-from-folder] Удаление из папки
    [create-folder] Создание папки
    [create-smart-folder] Создание умной папки
    [create-project] Создание проекта
    [project-settings] Настройки проекта
    [change-smart-folder] Изменение умной папки
    [move-folder] Перемещение папки
    [rename-folder] Переименование папки
    [delete-folder] Удаление папки
    [add-keyword] Добавление ключевого слова
    [create-keyword] Создание ключевого слова
    [remove-keyword] Удаление ключевого слова
    [rename-keyword] Переименование ключевого слова
    [move-keyword] Перемещение ключевого слова
    [merge-keywords] Объединение ключевых слов
    [delete-keyword] Удаление ключевого слова
    [custom-field] Пользовательское поле
    [metadata-template] Шаблон метаданных
    [remove-from-library] Удаление из библиотеки
    [resolve-similar] Решение о похожих фотографиях
    [rating] Оценка
    [label] Метка
    [flag] Флаг
    [title] Заголовок
    [caption] Подпись
    [creator] Автор
    [copyright] Авторские права
    [location] Местоположение
    [creator-and-copyright] Автор и авторские права
    [capture-time] Время съёмки
    [capture-time-offset] Смещение времени съёмки
    [import] Импорт
   *[reset-capture-time] Сброс времени съёмки
}
library-nothing-to-undo = { $travel ->
    [undo] Нечего отменять
   *[redo] Нечего повторять
}
library-status-nothing-to-travel = { $travel ->
    [undo] Нечего отменять в библиотеке
   *[redo] Нечего повторять в библиотеке
}
library-status-travel = { $verb ->
    [undo] Отменено
   *[redo] Повторено
}: { $step ->
    [add-to-folder] Добавление в папку
    [remove-from-folder] Удаление из папки
    [create-folder] Создание папки
    [create-smart-folder] Создание умной папки
    [create-project] Создание проекта
    [project-settings] Настройки проекта
    [change-smart-folder] Изменение умной папки
    [move-folder] Перемещение папки
    [rename-folder] Переименование папки
    [delete-folder] Удаление папки
    [add-keyword] Добавление ключевого слова
    [create-keyword] Создание ключевого слова
    [remove-keyword] Удаление ключевого слова
    [rename-keyword] Переименование ключевого слова
    [move-keyword] Перемещение ключевого слова
    [merge-keywords] Объединение ключевых слов
    [delete-keyword] Удаление ключевого слова
    [custom-field] Пользовательское поле
    [metadata-template] Шаблон метаданных
    [remove-from-library] Удаление из библиотеки
    [resolve-similar] Решение о похожих фотографиях
    [rating] Оценка
    [label] Метка
    [flag] Флаг
    [title] Заголовок
    [caption] Подпись
    [creator] Автор
    [copyright] Авторские права
    [location] Местоположение
    [creator-and-copyright] Автор и авторские права
    [capture-time] Время съёмки
    [capture-time-offset] Смещение времени съёмки
    [import] Импорт
   *[reset-capture-time] Сброс времени съёмки
}{ $count-kind ->
    [nodes] { "" }
    [nothing] { ", " }нечего больше изменять
   *[count] { ", " }{ $count ->
        [one] { $count } фотография
        [few] { $count } фотографии
        [many] { $count } фотографий
       *[other] { $count } фотографии
    }
}
# Library removal and trash. Paths and reasons are raw values. { $note-kind } is
# "zero", "told", or "told-and-deleted".
library-undo-import-question = Отменить импорт: { $count ->
    [one] { $count } фотография
    [few] { $count } фотографии
    [many] { $count } фотографий
   *[other] { $count } фотографии
}?
library-undo-import-text = Они удаляются из библиотеки вместе со всем, что вы изменили с момента импорта. Их файлы остаются на диске, а фотографии, которые были в библиотеке раньше, остаются как есть. Повтор возвращает всё назад, пока вы не измените что-то ещё в библиотеке или не закроете Lumenark.{ $note-kind ->
    [zero] { "" }
    [told] { " " }Другим участникам общего проекта сообщается, и их файлы также остаются.
   *[told-and-deleted] { " " }Другим участникам общего проекта сообщается, и полученные ими файлы попадают в их корзину.
}
library-undo-import-confirm = Отменить импорт
library-undo-import-decline = Оставить фотографии
library-remove-question = Убрать из библиотеки: { $count ->
    [one] { $count } фотография
    [few] { $count } фотографии
    [many] { $count } фотографий
   *[other] { $count } фотографии
}?
library-remove-text = Их правки, оценки и ключевые слова удаляются. Вы можете отменить это, пока не закроете Lumenark. Файлы остаются на диске. Чтобы скрыть фотографии только здесь, уберите их из папки.{ $note-kind ->
    [zero] { "" }
    [told] { " " }Другим участникам общего проекта сообщается, и их файлы также остаются.
   *[told-and-deleted] { " " }Другим участникам общего проекта сообщается, и полученные ими файлы попадают в их корзину.
}
library-remove-confirm = Убрать из библиотеки
library-status-removed-from-library = Убрано из библиотеки: { $count ->
    [one] { $count } фотография
    [few] { $count } фотографии
    [many] { $count } фотографий
   *[other] { $count } фотографии
}
library-error-save-edits = Не удалось сохранить правки: { $technical-details }
library-trash-question = Переместить в корзину: { $count ->
    [one] { $count } фотография
    [few] { $count } фотографии
    [many] { $count } фотографий
   *[other] { $count } фотографии
}?
library-trash-text = Оригиналы фотографий, существующие XMP-сайдкары (оба соглашения об именовании) и сопутствующие файлы RAW+JPEG с их сайдкарами будут перемещены в корзину ОС, а не удалены безвозвратно. После успешного перемещения всех файлов фотографии её записи в каталоге, правки, оценки и ключевые слова удаляются. Общие оригиналы с невыбранными виртуальными копиями пропускаются. Если активны импорты, отслеживаемые папки, экспорты, запись сайдкаров или загрузка фотографий, Lumenark попросит подождать и повторить. Lumenark не может отменить это действие и очищает историю отмены и повтора библиотеки. Если операция с файлом не удалась, предыдущие файлы уже могут быть в корзине; отчёт перечисляет их. Восстановите через ОС и импортируйте снова{ $note-kind ->
    [zero] { "" }
    [told] { " " }Другим участникам общего проекта сообщается, и их файлы также остаются.
   *[told-and-deleted] { " " }Другим участникам общего проекта сообщается, и полученные ими файлы попадают в их корзину.
}
action-move-to-trash = Переместить в корзину
library-trash-warning = ⚠ Файлы покидают свои текущие папки. Это отдельно от удаления только из каталога
library-error-trash-save-edits = Файлы не были перемещены, потому что не удалось сохранить правки: { $technical-details }
library-error-files-not-moved-busy = Файлы не были перемещены: Дождитесь завершения импортов, отслеживаемых папок, экспортов, записи сайдкаров и загрузки фотографий, затем повторите
library-status-trash = { $removed-kind ->
    [zero] Из библиотеки не удалено фотографий
   *[nonzero] Перемещено в корзину: { $removed ->
        [one] { $removed } фотография
        [few] { $removed } фотографии
        [many] { $removed } фотографий
       *[other] { $removed } фотографии
    }
}{ $failed-kind ->
    [zero] { " (" }файлов: { $files }{ ")" }
   *[nonzero] { "; " }не удалось: { $failed ->
        [one] { $failed } фотография
        [few] { $failed } фотографии
        [many] { $failed } фотографий
       *[other] { $failed } фотографии
    }
}{ $details-kind ->
    [zero] { "" }
   *[nonzero] { ": " }{ $problem-kind ->
        [refresh-failed] Файлы перемещены, но не удалось обновить библиотеку: { $technical-details }
        [recheck-photo-failed] Не удалось перепроверить фотографию перед обработкой: { $technical-details }
        [changed-before-processing] Каталог или файлы изменились перед обработкой. Его записи сохранены; повторите действие с корзиной
        [catalog-changed-during-move] Каталог изменился во время перемещения файлов. Его записи сохранены; больше файлы не перемещались
        [recheck-catalog-failed] Не удалось перепроверить каталог во время перемещения файлов: { $technical-details }. Его записи сохранены; больше файлы не перемещались
        [move-failed] Не удалось переместить { $problem-path } в корзину: { $technical-details }
        [catalog-changed-retry] Каталог изменился во время перемещения файлов. Его записи сохранены; повторите действие с корзиной
        [catalog-remove-failed] Файлы перемещены в корзину, но не удалось удалить записи каталога: { $technical-details }
        [same-file-as-companion] Оригинал и его сопутствующий файл — один и тот же файл
        [compare-companion-failed] Не удалось сравнить оригинал и его сопутствующий файл: { $technical-details }
        [inspect-sidecars-failed] Не удалось проверить сайдкары для { $problem-path }: { $technical-details }
        [sidecar-cataloged-as-photo] Сайдкар { $problem-path } также добавлен в каталог как фотография { $problem-other }
        [check-sidecar-cataloged-failed] Не удалось проверить, добавлен ли сайдкар { $problem-path } в каталог: { $technical-details }
        [check-sidecar-ownership-failed] Не удалось проверить владельца сайдкара для { $problem-path }: { $technical-details }
        [sidecar-shared] Сайдкар { $problem-path } также используется { $problem-other }; выберите каждую фотографию, которая его использует
        [file-shared] { $problem-path } также используется { $problem-other } (ID каталога { $problem-catalog-id }). Выберите каждую виртуальную копию и ссылку перед перемещением в корзину
        [not-regular-file] { $problem-path } — не обычный файл
        [file-missing] { $problem-path } отсутствует
        [file-inaccessible] Нет доступа к { $problem-path }: { $technical-details }
        [check-shared-failed] Не удалось проверить, используется ли { $problem-path } совместно: { $technical-details }
        [duplicate-path-in-plan] У { $problem-path } более одного пути в плане удаления; для затронутых элементов файл не перемещался
        [same-file-check-failed] Не удалось проверить, являются ли { $problem-path } и { $problem-other } одним файлом: { $technical-details }; для затронутых элементов файл не перемещался
       *[raw] { $technical-details }
    }
}
library-trash-report-title = ⚠ Действие с корзиной требует внимания
library-trash-report-text = Фотографии с ошибками остаются в библиотеке. Уже перемещённые файлы находятся в корзине ОС, и Lumenark не может их вернуть
library-trash-failure = { $path }{ "\u000A" }Технические подробности: { $problem-kind ->
    [refresh-failed] Файлы перемещены, но не удалось обновить библиотеку: { $technical-details }
    [recheck-photo-failed] Не удалось перепроверить фотографию перед обработкой: { $technical-details }
    [changed-before-processing] Каталог или файлы изменились перед обработкой. Его записи сохранены; повторите действие с корзиной
    [catalog-changed-during-move] Каталог изменился во время перемещения файлов. Его записи сохранены; больше файлы не перемещались
    [recheck-catalog-failed] Не удалось перепроверить каталог во время перемещения файлов: { $technical-details }. Его записи сохранены; больше файлы не перемещались
    [move-failed] Не удалось переместить { $problem-path } в корзину: { $technical-details }
    [catalog-changed-retry] Каталог изменился во время перемещения файлов. Его записи сохранены; повторите действие с корзиной
    [catalog-remove-failed] Файлы перемещены в корзину, но не удалось удалить записи каталога: { $technical-details }
    [same-file-as-companion] Оригинал и его сопутствующий файл — один и тот же файл
    [compare-companion-failed] Не удалось сравнить оригинал и его сопутствующий файл: { $technical-details }
    [inspect-sidecars-failed] Не удалось проверить сайдкары для { $problem-path }: { $technical-details }
    [sidecar-cataloged-as-photo] Сайдкар { $problem-path } также добавлен в каталог как фотография { $problem-other }
    [check-sidecar-cataloged-failed] Не удалось проверить, добавлен ли сайдкар { $problem-path } в каталог: { $technical-details }
    [check-sidecar-ownership-failed] Не удалось проверить владельца сайдкара для { $problem-path }: { $technical-details }
    [sidecar-shared] Сайдкар { $problem-path } также используется { $problem-other }; выберите каждую фотографию, которая его использует
    [file-shared] { $problem-path } также используется { $problem-other } (ID каталога { $problem-catalog-id }). Выберите каждую виртуальную копию и ссылку перед перемещением в корзину
    [not-regular-file] { $problem-path } — не обычный файл
    [file-missing] { $problem-path } отсутствует
    [file-inaccessible] Нет доступа к { $problem-path }: { $technical-details }
    [check-shared-failed] Не удалось проверить, используется ли { $problem-path } совместно: { $technical-details }
    [duplicate-path-in-plan] У { $problem-path } более одного пути в плане удаления; для затронутых элементов файл не перемещался
    [same-file-check-failed] Не удалось проверить, являются ли { $problem-path } и { $problem-other } одним файлом: { $technical-details }; для затронутых элементов файл не перемещался
   *[raw] { $technical-details }
}{ $moved-kind ->
    [zero] { "" }
   *[nonzero] { "\u000A" }Уже перемещено в корзину:{ $moved }
}
library-trash-see-report = Смотреть отчёт
# problem-kind is a stable TrashProblem key; problem-path, problem-other, and
# problem-catalog-id are raw payloads; technical-details is the raw OS or
# service diagnostic. The "Technical details: " prefix matches the previous
# TechnicalDetails wrapper used at the refresh-error display site.
trash-problem-text = Технические подробности: { $problem-kind ->
    [refresh-failed] Файлы перемещены, но не удалось обновить библиотеку: { $technical-details }
    [recheck-photo-failed] Не удалось перепроверить фотографию перед обработкой: { $technical-details }
    [changed-before-processing] Каталог или файлы изменились перед обработкой. Его записи сохранены; повторите действие с корзиной
    [catalog-changed-during-move] Каталог изменился во время перемещения файлов. Его записи сохранены; больше файлы не перемещались
    [recheck-catalog-failed] Не удалось перепроверить каталог во время перемещения файлов: { $technical-details }. Его записи сохранены; больше файлы не перемещались
    [move-failed] Не удалось переместить { $problem-path } в корзину: { $technical-details }
    [catalog-changed-retry] Каталог изменился во время перемещения файлов. Его записи сохранены; повторите действие с корзиной
    [catalog-remove-failed] Файлы перемещены в корзину, но не удалось удалить записи каталога: { $technical-details }
    [same-file-as-companion] Оригинал и его сопутствующий файл — один и тот же файл
    [compare-companion-failed] Не удалось сравнить оригинал и его сопутствующий файл: { $technical-details }
    [inspect-sidecars-failed] Не удалось проверить сайдкары для { $problem-path }: { $technical-details }
    [sidecar-cataloged-as-photo] Сайдкар { $problem-path } также добавлен в каталог как фотография { $problem-other }
    [check-sidecar-cataloged-failed] Не удалось проверить, добавлен ли сайдкар { $problem-path } в каталог: { $technical-details }
    [check-sidecar-ownership-failed] Не удалось проверить владельца сайдкара для { $problem-path }: { $technical-details }
    [sidecar-shared] Сайдкар { $problem-path } также используется { $problem-other }; выберите каждую фотографию, которая его использует
    [file-shared] { $problem-path } также используется { $problem-other } (ID каталога { $problem-catalog-id }). Выберите каждую виртуальную копию и ссылку перед перемещением в корзину
    [not-regular-file] { $problem-path } — не обычный файл
    [file-missing] { $problem-path } отсутствует
    [file-inaccessible] Нет доступа к { $problem-path }: { $technical-details }
    [check-shared-failed] Не удалось проверить, используется ли { $problem-path } совместно: { $technical-details }
    [duplicate-path-in-plan] У { $problem-path } более одного пути в плане удаления; для затронутых элементов файл не перемещался
    [same-file-check-failed] Не удалось проверить, являются ли { $problem-path } и { $problem-other } одним файлом: { $technical-details }; для затронутых элементов файл не перемещался
   *[raw] { $technical-details }
}
# Library sidecar writing and re-import. Paths, property names, values, and
# reasons are raw. The *-kind arguments are "zero" or "nonzero".
library-save-sidecars = Сохранить правки и метаданные в сайдкар
library-save-sidecars-hint = Создаёт или обновляет XMP-файл рядом с каждой фотографией. Другие приложения могут читать из него оценки, ключевые слова, заголовки и многое другое. Правки включены, но их понимает только Lumenark
library-reimport-sidecars = Повторно импортировать метаданные из сайдкара…
library-error-find-sidecar-changes = Не удалось найти изменения для сайдкаров: { $technical-details }
library-error-write-sidecars = Не удалось записать сайдкары: { $technical-details }
library-status-sidecars-not-written = { $count ->
    [one] { $count } сайдкар не записан, см. настройки
    [few] { $count } сайдкара не записаны, см. настройки
    [many] { $count } сайдкаров не записано, см. настройки
   *[other] { $count } сайдкара не записано, см. настройки
}{ $details-kind ->
    [zero] { "" }
   *[nonzero] { ": " }{ $technical-details }
}
library-status-sidecars-unread = { $count ->
    [one] { $count } сайдкар с другими метаданными не перезаписан, см. настройки
    [few] { $count } сайдкара с другими метаданными не перезаписаны, см. настройки
    [many] { $count } сайдкаров с другими метаданными не перезаписано, см. настройки
   *[other] { $count } сайдкара с другими метаданными не перезаписано, см. настройки
}
library-error-sidecars-save-edits = Сайдкары не сохранены, потому что не удалось сохранить правки: { $technical-details }
library-status-saving-sidecars = Сохранение сайдкаров…
library-error-save-sidecars = Не удалось сохранить сайдкары: { $technical-details }
library-status-sidecars-saved = Сайдкары: сохранено { $saved }{ $empty-kind ->
    [zero] { "" }
   *[nonzero] { ", " }без чего сохранять: { $empty }
}{ $copies-kind ->
    [zero] { "" }
   *[nonzero] { ", " }не сохранено, потому что у виртуальных копий нет сайдкара: { $copies }
}{ $unread-kind ->
    [zero] { "" }
   *[nonzero] { ", " }с другими метаданными не перезаписано: { $unread }
}{ $failed-kind ->
    [zero] { "" }
   *[nonzero] { ", " }не удалось: { $failed }
}{ $details-kind ->
    [zero] { "" }
   *[nonzero] { ": " }{ $technical-details }
}
library-overwrite-question = Перезаписать сайдкары: { $count ->
    [one] { $count } фотография
    [few] { $count } фотографии
    [many] { $count } фотографий
   *[other] { $count } фотографии
}?
library-overwrite-text = Эти файлы содержат оценки, ключевые слова, заголовки или правки, которых нет в библиотеке. Эти стандартные значения могут быть потеряны, если вы перезапишете файлы. Чтобы сохранить их, отмените и сначала повторно импортируйте метаданные. Правки других приложений остаются в файлах. Неизвестные или более новые комментарии по-прежнему блокируют перезапись; импортируйте их явно повторно, чтобы ветки можно было объединить.
action-overwrite = Перезаписать
library-error-overwrite-sidecars = Не удалось перезаписать сайдкары: { $technical-details }
library-overwrite-sidecars-question = Перезаписать сайдкары?
library-overwrite-sidecars-text = Оценки, ключевые слова, заголовки и другие стандартные значения, которые существуют только в этих файлах, могут быть потеряны. Правки других приложений остаются в файлах. Неизвестные или более новые комментарии по-прежнему блокируют перезапись и требуют явного повторного импорта, чтобы ветки можно было объединить.
library-reimport-question = Повторно импортировать метаданные из сайдкаров?
library-reimport-text = Стандартные метаданные в библиотеке, такие как оценки и ключевые слова, заменяются теми, что в XMP-сайдкарах. Это нельзя отменить. Правки заменяются, только если их записал Lumenark, и остаются в истории. Комментарии объединяются по стабильному ID и ревизии, а не заменяются; нечитаемые конверты комментариев сообщаются и не импортируются частично.
action-reimport = Импортировать снова
library-reimport-preview-question = Повторный импорт: { $count ->
    [one] { $count } фотография
    [few] { $count } фотографии
    [many] { $count } фотографий
   *[other] { $count } фотографии
}?
library-reimport-preview-text = Стандартные и пользовательские метаданные заменяются этим повторным импортом. Комментарии объединяются по стабильному ID и ревизии, поэтому записи, уникальные для любой стороны, сохраняются; нечитаемый конверт сообщается без частичного импорта его записей. Проверьте сопоставления чужой проявки и все проблемы совместимости. Подтверждённые чужие сопоставления изменяют только соответствующие глобальные элементы управления; несвязанные правки проявки и чужой XMP сохраняются.
library-error-preview-reimport = Не удалось выполнить предпросмотр повторного импорта: { $technical-details }
library-error-reimport = Не удалось повторно импортировать метаданные: { $technical-details }
library-status-reimport = Метаданные: повторно импортировано { $replaced }{ $without-kind ->
    [zero] { "" }
   *[nonzero] { ", " }без сайдкара: { $without }
}{ $orphaned-kind ->
    [zero] { "" }
   *[nonzero] { ", " }без правок, которые принадлежат удалённой копии: { $orphaned }
}{ $developed-kind ->
    [zero] { "" }
   *[nonzero] { ", " }чужих сопоставлений проявки: { $developed }
}{ $comments-kind ->
    [zero] { "" }
   *[nonzero] { ", " }с не импортированными комментариями: { $comments }
}{ $failed-kind ->
    [zero] { "" }
   *[nonzero] { ", " }не удалось: { $failed }
}{ $details-kind ->
    [zero] { "" }
   *[nonzero] { ": " }{ $technical-details }
}
library-sidecar-native-graph = Собственный граф Lumenark имеет приоритет над чужими настройками.
library-sidecar-custom-metadata = Пользовательские метаданные
library-sidecar-custom-metadata-issue = { $field }: { $kind ->
    [invalid-envelope] Недопустимый конверт пользовательских метаданных
    [unsupported-version] Неподдерживаемая версия пользовательских метаданных
    [invalid-definition] Недопустимое определение пользовательского поля
    [unsupported-definition] Неподдерживаемое определение пользовательского поля
    [definition-conflict] Конфликтующее определение пользовательского поля
    [duplicate-field] Повторяющееся пользовательское поле
   *[invalid-value] Недопустимое значение пользовательского поля
}
library-sidecar-comments-not-imported = Комментарии не импортированы: { $reason }
library-sidecar-assumed-process = предполагается Process 2012
library-sidecar-unknown-process = неизвестен
library-sidecar-mapping-summary = { $source } — сопоставление v{ $mapping-version }, процесс { $process }. Сопоставления параметров не гарантируют совпадение пикселей.
library-sidecar-not-read = Сайдкары не прочитаны
library-sidecar-settings-text = Записывать XMP-сайдкары рядом с фотографиями
library-sidecar-settings-hint = Другие приложения могут читать из них оценки, ключевые слова, заголовки и многое другое. Правки включены, но их понимает только Lumenark. Это также создаёт файлы для фотографий, которые уже есть в библиотеке.
library-sidecar-naming = Имена новых файлов
library-sidecar-naming-with-extension = photo.cr3.xmp (darktable, digiKam)
library-sidecar-naming-without-extension = photo.xmp (Lightroom, Capture One)
library-sidecar-writing = Запись сайдкаров…
library-sidecar-missing-photos = { $count ->
    [one] { $count } фотография не найдена. Подключите их диск, чтобы записать сайдкары.
    [few] { $count } фотографии не найдены. Подключите их диск, чтобы записать сайдкары.
    [many] { $count } фотографий не найдено. Подключите их диск, чтобы записать сайдкары.
   *[other] { $count } фотографии не найдено. Подключите их диск, чтобы записать сайдкары.
}
library-sidecar-not-written = Не записан
library-sidecar-unread-title = Содержат метаданные, которых нет в библиотеке
library-sidecar-unread-hint = Чтобы сохранить их, выберите фотографии в библиотеке и повторно импортируйте их метаданные.
action-try-again = Повторить
library-sidecar-overwrite = Перезаписать…
# Library gallery feedback. Author and gallery names are user content.
library-feedback-new = Новый отзыв из галерей: { $count ->
    [one] { $count } фотография
    [few] { $count } фотографии
    [many] { $count } фотографий
   *[other] { $count } фотографии
}
library-error-feedback-ask = Не удалось запросить отзывы галерей: { $technical-details }
library-error-feedback-store = Не удалось сохранить изменение: { $technical-details }
library-status-feedback-hidden = Посетители больше его не видят
library-status-feedback-shown = Посетители снова его видят
library-error-feedback-change-visible = Не удалось изменить то, что видят посетители: { $technical-details }
library-error-feedback-change-visible-not-found = Не удалось изменить то, что видят посетители: Hub не смог это сделать: Hub этого не знает
library-status-feedback-one-new = Один новый комментарий или оценка в ваших галереях
library-status-feedback-new = Новых комментариев или оценок в ваших галереях: { $count }
library-error-feedback-store-gallery = Не удалось сохранить отзыв галереи: { $technical-details }
library-error-feedback-read = Не удалось прочитать отзывы галерей: { $technical-details }
library-error-feedback-store-seen = Не удалось сохранить то, что вы видели: { $technical-details }
library-status-feedback-busy = Lumenark обращается к Hub. Повторите через мгновение
library-status-feedback-connect-hub = Сначала подключитесь к Hub в Настройках на странице «Совместная работа»
library-feedback-from-galleries = Из галерей
library-feedback-average = ★ { $average } от посетителей: { $count }
action-use = Использовать
library-feedback-use-hint = Поставить фотографии то же самое самому
library-feedback-used-hint = Фотография имеет то же самое от вас
library-feedback-visitor = Посетитель
library-feedback-author-hint = «{ $author }», посетитель галереи «{ $gallery }», { $time }
library-feedback-new-badge = Новый
library-feedback-gallery = Галерея «{ $gallery }»
library-feedback-hidden = Скрыто
action-show-again = Показать снова
library-feedback-show-again-hint = Все посетители галереи снова его видят
action-hide = Скрыть
library-feedback-hide-hint = Ни один посетитель галереи больше его не видит

# Library shared projects. Project, member, and author names are user content;
# { $problem } and { $reason } are raw service diagnostics. { $rights } is a
# stable app-side key; the *-kind arguments are stable app-side keys.
library-status-shared-no-access = У вас больше нет доступа к «{ $name }». Он остаётся на этом компьютере, пока вы его не удалите
library-status-received-changes = Получены изменения в «{ $name }»: { $count ->
    [one] { $count } фотография
    [few] { $count } фотографии
    [many] { $count } фотографий
   *[other] { $count } фотографии
}
library-status-removed-for-everyone = Кто-то удалил для всех: { $count ->
    [one] { $count } фотография
    [few] { $count } фотографии
    [many] { $count } фотографий
   *[other] { $count } фотографии
}. Файлы в корзине
library-error-read-shared-projects = Не удалось прочитать общие проекты: { $technical-details }
library-error-shared-not-synced = Общие проекты не синхронизированы: { $technical-details }
library-shared-removed-by = { $by } удалил(а) эту фотографию из общего проекта
library-shared-removed-note = Она всё ещё на этом компьютере. То, что вы с ней сделаете, не отправляется другим.
library-shared-removed-hint = Её общие правки, оценки и описания были сброшены
library-shared-bring-back = Вернуть правки
library-shared-remove-here = Убрать и здесь…
library-shared-newer-edits = Кто-то отредактировал эту фотографию в более новой версии Lumenark. Обновите Lumenark, чтобы увидеть её. До тех пор ваши правки остаются на этом компьютере.
library-error-bring-edits-back = Не удалось вернуть правки: { $technical-details }
library-status-edits-back = Правки вернулись. Вы можете отменить их в истории
library-shared-limits-view = Вы можете только просматривать эту фотографию общего проекта. Чтобы редактировать её, создайте виртуальную копию, которую другие не видят, или попросите у владельца проекта разрешение.
library-shared-limits-comment = Вы можете комментировать эту фотографию общего проекта и оценивать её. Чтобы редактировать её, создайте виртуальную копию, которую другие не видят, или попросите у владельца проекта разрешение.
library-note-for-others-delete =  Другим участникам общего проекта сообщается, и полученные ими файлы попадают в их корзину.
library-note-for-others-keep =  Другим участникам общего проекта сообщается, и их файлы также остаются.
library-error-retry-sync = Не удалось повторить попытку: { $technical-details }
library-sign-synced = Общий, синхронизирован
library-sign-busy = Общий, синхронизация
library-sign-off = Общий, офлайн
library-sign-attention = Общий, требует внимания
library-sign-ended = У вас больше нет доступа к этому проекту. Он остаётся на этом компьютере, пока вы его не удалите
library-sign-conflict-one = Вы и кто-то ещё изменили одно и то же значение. Нажмите, чтобы решить
library-sign-conflicts = Вы и другие изменили одни и те же значения: { $count }. Нажмите, чтобы решить
library-sign-refused = { $count ->
    [one] Hub не принял одно изменение
    [few] Hub не принял { $count } изменения
    [many] Hub не принял { $count } изменений
   *[other] Hub не принял { $count } изменения
}
library-sign-too-new = Кто-то отредактировал фотографии в более новой версии Lumenark. Обновите её, чтобы увидеть их
library-sign-hub-off = Lumenark Hub выключен, или этот проект находится на другом{ $waiting-kind ->
    [zero] { "" }
    [one] { ". Одна фотография или папка ждёт отправки" }
   *[many] { ". " }Ждут отправки фотографий или папок: { $waiting }
}
library-sign-problem = { $problem }{ $waiting-kind ->
    [zero] { "" }
    [one] { ". Одна фотография или папка ждёт отправки" }
   *[many] { ". " }Ждут отправки фотографий или папок: { $waiting }
}
library-sign-trash-problem = Кто-то удалил фотографии для всех, но { $problem-kind ->
    [refresh-failed] Файлы перемещены, но не удалось обновить библиотеку: { $technical-details }
    [recheck-photo-failed] Не удалось перепроверить фотографию перед обработкой: { $technical-details }
    [changed-before-processing] Каталог или файлы изменились перед обработкой. Его записи сохранены; повторите действие с корзиной
    [catalog-changed-during-move] Каталог изменился во время перемещения файлов. Его записи сохранены; больше файлы не перемещались
    [recheck-catalog-failed] Не удалось перепроверить каталог во время перемещения файлов: { $technical-details }. Его записи сохранены; больше файлы не перемещались
    [move-failed] Не удалось переместить { $problem-path } в корзину: { $technical-details }
    [catalog-changed-retry] Каталог изменился во время перемещения файлов. Его записи сохранены; повторите действие с корзиной
    [catalog-remove-failed] Файлы перемещены в корзину, но не удалось удалить записи каталога: { $technical-details }
    [same-file-as-companion] Оригинал и его сопутствующий файл — один и тот же файл
    [compare-companion-failed] Не удалось сравнить оригинал и его сопутствующий файл: { $technical-details }
    [inspect-sidecars-failed] Не удалось проверить сайдкары для { $problem-path }: { $technical-details }
    [sidecar-cataloged-as-photo] Сайдкар { $problem-path } также добавлен в каталог как фотография { $problem-other }
    [check-sidecar-cataloged-failed] Не удалось проверить, добавлен ли сайдкар { $problem-path } в каталог: { $technical-details }
    [check-sidecar-ownership-failed] Не удалось проверить владельца сайдкара для { $problem-path }: { $technical-details }
    [sidecar-shared] Сайдкар { $problem-path } также используется { $problem-other }; выберите каждую фотографию, которая его использует
    [file-shared] { $problem-path } также используется { $problem-other } (ID каталога { $problem-catalog-id }). Выберите каждую виртуальную копию и ссылку перед перемещением в корзину
    [not-regular-file] { $problem-path } — не обычный файл
    [file-missing] { $problem-path } отсутствует
    [file-inaccessible] Нет доступа к { $problem-path }: { $technical-details }
    [check-shared-failed] Не удалось проверить, используется ли { $problem-path } совместно: { $technical-details }
    [duplicate-path-in-plan] У { $problem-path } более одного пути в плане удаления; для затронутых элементов файл не перемещался
    [same-file-check-failed] Не удалось проверить, являются ли { $problem-path } и { $problem-other } одним файлом: { $technical-details }; для затронутых элементов файл не перемещался
   *[raw] { $technical-details }
}
library-sign-waiting-files = Общий. Ожидание файлов { $count ->
    [one] { $count } фотографии
    [few] { $count } фотографий
    [many] { $count } фотографий
   *[other] { $count } фотографии
} с другого компьютера
library-sign-synced-time = Общий. Всё синхронизировано{ $time-kind ->
    [zero] { "" }
   *[nonzero] { ", последняя в " }{ $time }
}
library-sign-syncing = Общий. Синхронизация{ $waiting-kind ->
    [zero] { "" }
    [one] { ". Одна фотография или папка ждёт отправки" }
   *[many] { ". " }Ждут отправки фотографий или папок: { $waiting }
}

# Library awaited-photo previews.
library-awaited-video-short = Нет на этом компьютере
library-awaited-video-long = Это видео на другом компьютере. В этом проекте общими являются только превью фотографий
library-awaited-no-file-short = Файла здесь пока нет
library-awaited-no-file-long = Файл на другом компьютере. Он появится, когда там будет открыт Lumenark
library-awaited-outdated-short = Ожидание нового превью
library-awaited-outdated-long = Кто-то отредактировал эту фотографию после создания превью. Новое появится, когда Lumenark будет открыт на компьютере с оригиналом
library-awaited-preview-short = Превью
library-awaited-preview-original-long = Оригинал уже в пути. Вы сможете редактировать фотографию, когда он будет здесь
library-awaited-preview-only-long = В этом проекте общими являются только превью. Вы можете оценивать и описывать фотографию, но не редактировать её

# Library shared-projects window. { $rights } and { $field } are stable
# app-side keys.
library-rights-name = { $rights ->
    [owner] Ваш
    [edit] Вы можете редактировать
    [comment-and-rate] Вы можете комментировать и оценивать
   *[view] Вы можете просматривать
}
library-connect-hub = Сначала подключитесь к Hub в Настройках на странице «Совместная работа»
library-connect-hub-page = Сначала подключитесь к Hub в Настройках на странице «Совместная работа».
library-shared-projects-title = Общие проекты
library-shared-on-this-computer = На этом компьютере
library-shared-none-can-share = Нет. Чтобы поделиться проектом, выберите «Поделиться…» в его меню.
library-shared-none-cannot-share = Нет. Чтобы участвовать в проекте, введите код приглашения.
library-waiting-for-hub = Ожидание Hub…
library-shared-too-large = { $count ->
    [one] { $count } фотография
    [few] { $count } фотографии
    [many] { $count } фотографий
   *[other] { $count } фотографии
} нельзя отправить, потому что Hub не принимает файлы такого размера
library-shared-show-photos = Показать фотографии
library-shared-decide = Решить…
library-shared-delete-received = Удалить полученные файлы…
library-shared-keep-normal = Оставить как обычный проект…
library-shared-keep-only-here = Оставить только здесь
library-shared-keep-only-here-hint = Не отправлять изменения, которые Hub не принял. Другие их не видят
library-shared-only-in-hub = Только в Hub
library-shared-none-other = Нет. Здесь появляются проекты, которыми вы делитесь или к которым присоединяетесь на другом компьютере.
library-shared-add-to-computer = Добавить на этот компьютер
library-shared-join-with-code = Присоединиться по коду
library-shared-code-hint = Код приглашения
library-shared-join = Присоединиться
library-share-question = Поделиться «{ $name }»?
library-share-question-text = Отправка на { $server }: { $count ->
    [one] { $count } фотография
    [few] { $count } фотографии
    [many] { $count } фотографий
   *[other] { $count } фотографии
} — с их правками, оценками, ключевыми словами, описаниями, местоположениями и комментариями, а также поздние изменения. Тот, кто управляет этим Hub, может их видеть.
library-share-send-originals = Отправлять оригинальные файлы
library-share-originals-hint = Другие могут редактировать фотографии и сразу видеть все правки.
library-share-previews-hint = Другие получают только уменьшенные изображения, которые могут оценивать и описывать.
library-share-files-hint = Файлы отправляются, пока Lumenark открыт на этом компьютере.
action-share = Поделиться
library-stop-sharing-question = Прекратить доступ?
library-stop-sharing-text = Он становится обычным проектом на этом компьютере со всеми фотографиями и правками. Изменения, которые ещё не были отправлены, остаются только здесь.{ $without-kind ->
    [zero] { "" }
   *[nonzero] { "\u000A\u000A" }Оригиналов { $without ->
        [one] { $without } фотографии
        [few] { $without } фотографий
        [many] { $without } фотографий
       *[other] { $without } фотографии
    } нет на этом компьютере. Они больше не прибудут, и после этого не будет их превью.
}
library-stop-sharing-accept = Прекратить доступ
library-stop-for-everybody = Для всех
library-stop-for-everybody-hint = Другие сохраняют то, что имеют, но больше не получают изменений.
library-leave-question = Покинуть проект?
library-leave-text = Вы больше не получаете изменений ни на одном из своих компьютеров. Владелец может пригласить вас снова. Ваши изменения, которые ещё не были отправлены, остаются только здесь.
action-leave = Покинуть
library-leave-delete-received = Удалить полученное мной
library-leave-delete-hint = Файлы других попадают в корзину, а их фотографии и ваши правки к ним удаляются из библиотеки. Вы не можете отменить это в Lumenark. Фотографии, которые вы добавили, остаются.
library-leave-keep-hint = Он становится обычным проектом на этом компьютере со всеми фотографиями и правками.
library-delete-received-question = Удалить полученные файлы?
library-delete-received-text = Файлы { $count ->
    [one] { $count } фотографии
    [few] { $count } фотографий
    [many] { $count } фотографий
   *[other] { $count } фотографии
} от других попадают в корзину. Фотографии и ваши правки к ним удаляются из библиотеки. Вы не можете отменить это в Lumenark. Фотографии, которые вы добавили, остаются.
library-keep-normal-question = Оставить его как обычный проект?
library-keep-normal-text = Все фотографии и правки остаются. Он больше не связан с общим проектом.
action-keep = Оставить
library-status-project-shared = «{ $name }» — общий
library-error-share-project = Не удалось поделиться проектом: { $technical-details }
library-status-project-not-shared = Проект больше не является общим на этом компьютере
library-error-stop-sharing = Не удалось прекратить доступ: { $technical-details }
library-status-project-already-here = Этот проект уже есть на этом компьютере
library-status-receiving-project = Получение «{ $name }»
library-error-add-project = Не удалось добавить проект: { $technical-details }
library-error-leave-project = Не удалось покинуть проект: { $technical-details }
library-status-moving-received-files = Перемещение полученных файлов в корзину…
library-error-delete-received-files = Не удалось удалить полученные файлы: { $technical-details }
library-error-received-not-deleted = { $count ->
    [one] { $count } фотографию не удалось удалить, она остаётся в библиотеке:
    [few] { $count } фотографии не удалось удалить, они остаются в библиотеке:
    [many] { $count } фотографий не удалось удалить, они остаются в библиотеке:
   *[other] { $count } фотографии не удалось удалить, она остаётся в библиотеке:
}{ $problem-kind ->
    [refresh-failed] Файлы перемещены, но не удалось обновить библиотеку: { $technical-details }
    [recheck-photo-failed] Не удалось перепроверить фотографию перед обработкой: { $technical-details }
    [changed-before-processing] Каталог или файлы изменились перед обработкой. Его записи сохранены; повторите действие с корзиной
    [catalog-changed-during-move] Каталог изменился во время перемещения файлов. Его записи сохранены; больше файлы не перемещались
    [recheck-catalog-failed] Не удалось перепроверить каталог во время перемещения файлов: { $technical-details }. Его записи сохранены; больше файлы не перемещались
    [move-failed] Не удалось переместить { $problem-path } в корзину: { $technical-details }
    [catalog-changed-retry] Каталог изменился во время перемещения файлов. Его записи сохранены; повторите действие с корзиной
    [catalog-remove-failed] Файлы перемещены в корзину, но не удалось удалить записи каталога: { $technical-details }
    [same-file-as-companion] Оригинал и его сопутствующий файл — один и тот же файл
    [compare-companion-failed] Не удалось сравнить оригинал и его сопутствующий файл: { $technical-details }
    [inspect-sidecars-failed] Не удалось проверить сайдкары для { $problem-path }: { $technical-details }
    [sidecar-cataloged-as-photo] Сайдкар { $problem-path } также добавлен в каталог как фотография { $problem-other }
    [check-sidecar-cataloged-failed] Не удалось проверить, добавлен ли сайдкар { $problem-path } в каталог: { $technical-details }
    [check-sidecar-ownership-failed] Не удалось проверить владельца сайдкара для { $problem-path }: { $technical-details }
    [sidecar-shared] Сайдкар { $problem-path } также используется { $problem-other }; выберите каждую фотографию, которая его использует
    [file-shared] { $problem-path } также используется { $problem-other } (ID каталога { $problem-catalog-id }). Выберите каждую виртуальную копию и ссылку перед перемещением в корзину
    [not-regular-file] { $problem-path } — не обычный файл
    [file-missing] { $problem-path } отсутствует
    [file-inaccessible] Нет доступа к { $problem-path }: { $technical-details }
    [check-shared-failed] Не удалось проверить, используется ли { $problem-path } совместно: { $technical-details }
    [duplicate-path-in-plan] У { $problem-path } более одного пути в плане удаления; для затронутых элементов файл не перемещался
    [same-file-check-failed] Не удалось проверить, являются ли { $problem-path } и { $problem-other } одним файлом: { $technical-details }; для затронутых элементов файл не перемещался
   *[raw] { $technical-details }
}
library-status-removed-others = { $count ->
    [one] Убрана { $count } фотография других с этого компьютера
    [few] Убраны { $count } фотографии других с этого компьютера
    [many] Убрано { $count } фотографий других с этого компьютера
   *[other] Убрана { $count } фотографии других с этого компьютера
}
library-status-changes-stay-here = Эти изменения остаются только на этом компьютере
library-error-keep-changes = Не удалось сохранить изменения: { $technical-details }
library-error-store-project-settings = Не удалось сохранить настройки проекта: { $technical-details }
library-member-rights = { $rights ->
    [view] Просмотр
    [comment-and-rate] Комментарий и оценка
    [edit] Редактирование
   *[owner] Владелец
}
library-member-rights-hint = { $rights ->
    [view] Они видят фотографии со всеми правками и получают файлы.
    [comment-and-rate] Они также могут писать комментарии, ставить звёзды и задавать цветовые метки.
   *[edit] Они могут менять всё, а также добавлять и убирать фотографии.
}
library-members-owner-only = Только владелец проекта может приглашать и удалять людей.
library-members-delete-files = Удалять файлы для всех
library-members-delete-files-hint = Если кто-то убирает фотографию из проекта, файл, полученный другими, попадает в их корзину. Файлы, добавленные ими самими, всегда остаются, как и фотографии с изменениями, которые ещё не были отправлены. Без этого полученные файлы никогда не удаляются.
library-members-header = Участники
action-refresh = Обновить
library-members-nobody = Больше никто не имеет доступа.
library-members-since = с { $date }
library-members-remove = Убрать…
library-members-invite = Пригласить кого-нибудь
library-members-no-permissions = Эта версия Hub не имеет разрешений, поэтому все, кого вы пригласите, могут менять всё. Обновите Hub, чтобы выбрать, что они могут делать.
library-members-they-can = Они могут
library-members-create-code = Создать код
library-members-invitation-text = Для одного человека с разрешением «{ $rights }». Он действует ещё { $minutes } минут.
library-members-invitation-hint = Им также нужен адрес Hub. Они вводят оба в Настройках на странице «Совместная работа» или только код в «Общие проекты», если уже используют этот Hub.
library-members-title = Люди в «{ $name }»
library-members-remove-question = Убрать { $name } из проекта?
library-members-remove-text = Они больше не получают изменений ни на одном из своих компьютеров. Файлы и правки, которые они уже получили, остаются у них, и никто не может их забрать.
library-conflict-field = { $field ->
    [edits] Правки
    [rating] Оценка
    [color] Цветовая метка
    [flag] Флаг
    [title] Заголовок
    [caption] Подпись
    [creator] Автор
    [copyright] Авторские права
    [location] Местоположение
    [capture-time] Время съёмки
    [custom] Пользовательское поле
    [name] Имя
   *[value] Значение
}
library-conflict-value-none = Нет
library-conflict-value-rating = { $value } из 5 звёзд
library-conflict-value-rejected = Отклонено
library-conflict-value-picked = Избранное
library-conflict-value-removed = Удалено
library-conflicts-title = Изменено вами и другими
library-conflicts-text = Вы и кто-то ещё изменили эти значения одновременно. Ваши фотографии сохраняют ваши значения, пока вы не решите, а другие сохраняют свои.
library-conflicts-keep-mine = Оставить все мои…
library-conflicts-use-theirs = Использовать все их…
library-conflicts-field-of = { $field } — { $name }
library-conflicts-you = Вы
library-conflicts-keep-mine-button = Оставить мои
library-conflicts-use-theirs-button = Использовать их
library-conflicts-use-all-question = Использовать значения других: { $count }?
library-conflicts-keep-all-question = Оставить ваши значения: { $count }?
library-conflicts-use-all-text = Ваши заменяются. Ваши правки остаются в истории фотографий, но ваши оценки, метки и описания нельзя вернуть.
library-conflicts-keep-all-text = Они заменяют значения других на всех компьютерах. Правки остаются в истории фотографий.
library-conflicts-use-for-all = Использовать для всех
library-error-read-conflicts = Не удалось прочитать то, что вы должны решить: { $technical-details }
library-error-store-decision = Не удалось сохранить ваше решение: { $technical-details }
# Import progress, reports, views, and history merged from the parent branch.
import-summary = { $state ->
    [pending] Импорт не начат
    [running] Импорт выполняется
    [interrupted] Импорт прерван
    [failed] Импорт не удался
    [cancelled] Импорт остановлен
   *[completed] Импорт завершён
}: добавлено { $added }{ $combined-kind ->
    [zero] { "" }
   *[nonzero] { ", " }JPEG объединено с RAW: { $combined }
}{ $duplicates-kind ->
    [zero] { "" }
   *[nonzero] { ", " }уже в библиотеке: { $duplicates }
}{ $found-again-kind ->
    [zero] { "" }
   *[nonzero] { ", " }найдено снова: { $found-again }
}{ $replaced-kind ->
    [zero] { "" }
   *[nonzero] { ", " }заменено: { $replaced }
}{ $with-sidecar-kind ->
    [zero] { "" }
   *[nonzero] { ", " }с XMP-сайдкаром: { $with-sidecar }
}{ $unsupported-kind ->
    [zero] { "" }
   *[nonzero] { ", " }пропущено в других форматах: { $unsupported }
}{ $failed-kind ->
    [zero] { "" }
   *[nonzero] { ", " }не удалось: { $failed }
}{ $not-removed-kind ->
    [zero] { "" }
   *[nonzero] { ", " }не удалено из источника: { $not-removed }
}{ $developed-kind ->
    [zero] { "" }
   *[nonzero] { ", " }с чужими сопоставлениями проявки: { $developed }
}{ $left-kind ->
    [zero] { "" }
   *[nonzero] { ", " }осталось: { $left }
}

import-report-title = Отчёт об импорте

import-report-not-imported = Не импортировано

import-report-not-removed = Импортировано, но всё ещё на камере или карте

import-report-failed-sidecars = Импортировано без своего XMP-сайдкара

import-report-comment-issues = Импортировано без комментариев (стандартные метаданные сохранены)

import-report-foreign-edits-title = Найдены правки других приложений

import-report-foreign-edits-description = Поддерживаемые глобальные поля импортируются, когда возможно. Чужой XMP остаётся в файлах.

import-report-foreign-edit-count = { $name }: { $count ->
    [one] { $count } фотография
    [few] { $count } фотографии
    [many] { $count } фотографий
   *[other] { $count } фотографии
}

import-report-develop-title = Совместимость чужой проявки

import-report-develop-summary = { $image } — { $source } (сопоставление v{ $mapping-version }, процесс { $process-kind ->
    [version] { $process }
    [assumed-2012] предполагается Process 2012
   *[unknown] неизвестен
})

import-report-develop-counts = сопоставлено { $mapped }, изменено { $changed }; { $applied ->
    [applied] применено
   *[not-applied] не применено
}

status-importing-photos = Импорт фотографий…

status-import-stopping = Остановка…

import-action-stop = Остановить импорт
import-stop-question = Остановить этот импорт?
import-stop-text = Готово { $done } из { $total } файлов. Уже импортированные фотографии остаются в библиотеке, и вы можете продолжить с остальными позже. Импорт продолжается, пока вы не решите.
import-stop-decline = Продолжить импорт

import-progress = { $done } из { $total }

import-job-problem = { $state ->
    [pending] Импорт не начат
    [running] Импорт выполняется
    [interrupted] Импорт прерван
    [failed] Импорт не удался
    [cancelled] Импорт остановлен
   *[completed] Импорт завершён
}: { $technical-details }

error-import-not-finished = Импорт не завершён: { $technical-details }

error-import-history-read = Не удалось прочитать последние импорты: { $technical-details }

error-import-history = Не удалось обновить историю импорта: { $technical-details }

import-interrupted = Импорт был прерван

import-left-to-import = { $count ->
    [one] Осталась { $count } фотография для импорта
    [few] Остались { $count } фотографии для импорта
    [many] Осталось { $count } фотографий для импорта
   *[other] Осталось { $count } фотографии для импорта
}

import-action-show = Показать

import-action-continue = Продолжить

import-action-continue-import = Продолжить импорт

import-continue-hint = Импортировать остальные с тем же выбором

import-interrupted-count = { $count ->
    [one] { $count } импорт был прерван
    [few] { $count } импорта были прерваны
    [many] { $count } импортов было прервано
   *[other] { $count } импорта было прервано
}

import-history-title = История импорта

import-history-preserved = Фотографии остаются в библиотеке, если вы убираете импорт из этого списка.

import-history-empty = Пока нет импортов

import-history-running = Импортируется сейчас. Строка состояния показывает прогресс

import-history-unreadable = Эти нельзя прочитать

import-action-retry-failed = Повторить неудачные файлы

import-retry-hint = Импортировать неудачные файлы снова, например после того, как вы освободили место на диске

import-action-show-report = Показать отчёт

import-report-hint = Перечислить файлы с проблемами

import-action-remove = Убрать

import-remove-hint = Забыть этот импорт. Фотографии остаются в библиотеке

import-wait-finished = Дождитесь завершения текущего импорта

import-none = Нет

import-button = Импорт { $files-kind ->
    [photos] { $photos ->
    [one] { $photos } фотография
    [few] { $photos } фотографии
    [many] { $photos } фотографий
   *[other] { $photos } фотографии
}
    [videos] { $videos ->
    [one] { $videos } видео
    [few] { $videos } видео
    [many] { $videos } видео
   *[other] { $videos } видео
}
   *[both] { $photos ->
    [one] { $photos } фотография
    [few] { $photos } фотографии
    [many] { $photos } фотографий
   *[other] { $photos } фотографии
} и { $videos ->
    [one] { $videos } видео
    [few] { $videos } видео
    [many] { $videos } видео
   *[other] { $videos } видео
}
}{ $skipped-kind ->
    [zero] { "" }
   *[nonzero] { ", " }пропустить { $skipped }
}

import-folder-in-library = Папка в библиотеке

import-create-folder-inside = Создать в ней новую папку

import-create-folder = Создать новую папку

import-folder-name-hint = Имя папки

import-missing-select-photos = Сначала выберите фотографии для импорта

import-missing-destination = Сначала выберите папку для фотографий

import-missing-folder-name = Сначала введите имя новой папки

import-from = Из

import-folder-with-photos = Папка с фотографиями

import-memory-card = Карта памяти: { $name }

import-camera = Камера: { $name }

import-looking-for-devices = Поиск камер и карт памяти…

import-no-devices = Ни одна камера или карта памяти не подключена.

import-search-again = Искать снова

import-include-subfolders = Включая подпапки

import-create-source-folders = Создавать папки источника

import-only-new-photos = Только новые фотографии

import-only-show-new-photos = Показывать только новые фотографии

import-all-formats = Все форматы

import-select-all = Выбрать все

import-select-none = Снять выделение

import-photo-size-hint = Размер фотографий

import-compare-library = Сравнить { $count ->
    [one] { $count } фотографию
    [few] { $count } фотографии
    [many] { $count } фотографий
   *[other] { $count } фотографии
} с библиотекой…

import-compare-library-hint = В библиотеке уже могут быть эти фотографии. Выберите, пропускать ли их, заменять ли фотографию в библиотеке или оставлять обе

import-filter-shown = Показано { $shown } из { $all }, выбрано { $selected }

import-comparing-library = Сравнение с библиотекой: { $checked } из { $all }

import-looking-similar = Поиск похожих фотографий: осталось { $count }

import-library-not-compared = Из библиотеки ещё не сравнено: { $count ->
    [one] { $count } фотография
    [few] { $count } фотографии
    [many] { $count } фотографий
   *[other] { $count } фотографии
}

import-unsupported-count = В других форматах: { $count }

import-exports-left-out = Папки с экспортами, не показанные: { $count }

import-exports-left-out-hint = Экспорты проектов — не фотографии для импорта. Выберите такую папку саму, чтобы импортировать их.

import-unreadable-folders = Папки, которые не удалось прочитать: { $count }

import-not-read = Не прочитано

import-looking-for-photos = Поиск фотографий…

import-choose-source = Выберите камеру или папку с фотографиями.

import-no-photos = Здесь нет фотографий.

import-no-filter-match = Ни одна фотография не соответствует фильтру.

import-compare-with-library = Сравнить с библиотекой

import-compare-with-similar-new = Сравнить с похожими новыми фотографиями

import-compare-with-similar-new-ellipsis = Сравнить с похожими новыми фотографиями…

import-compare-with-library-ellipsis = Сравнить с библиотекой…

import-choose = Выбрать…

import-combine-raw-jpeg = Объединить RAW и JPEG

import-combine-raw-jpeg-hint = RAW- и JPEG- или HEIC-файл с одинаковым именем в одной папке становятся одной фотографией. Lumenark редактирует RAW-файл и сохраняет другой вместе с ним

import-include-videos = Включая видео

import-include-videos-hint = Видео получают оценки, ключевые слова и папки, как фотографии. Они открываются в проигрывателе по умолчанию

import-look-for-similar = Искать похожие фотографии

import-look-for-similar-hint = Сравнивает, как выглядят новые фотографии с фотографиями библиотеки, например чтобы найти уменьшенные копии. Это читает каждую фотографию полностью, поэтому занимает больше времени. Похожие фотографии импортируются, если вы не решите иначе

import-similar-library-hint = Похожие фотографии находятся, только если библиотека уже сравнивалась. Используйте для этого «Найти похожие фотографии…» в Библиотеке

import-similar-disabled-camera = Не для камер, потому что их превью слишком маленькие

import-leave-files = Оставить на их месте

import-camera-copy-disabled-hint = Фотографии на камере или карте памяти должны быть скопированы, потому что она не всегда будет подключена

import-copy-to-folder = Скопировать их в папку

import-source-stays = Источник остаётся как есть

import-move-to-folder = Переместить их в папку

import-move-hint = Каждая фотография удаляется из источника после проверки её копии

import-destination-folder = Папка для фотографий

import-by-date = Использовать подпапки для года, месяца и дня

import-back-to-library-hint = Назад к библиотеке (Esc)

import-folder-missing = Эта папка не существует: { $path }

import-project-folder = В папке проекта на диске

import-project-folder-hint = Предлагается, потому что фотографии для этого проекта. Файлы, которые уже в её папке, остаются на месте. Другой выбор учитывается только в этот раз.

import-new-photos = Новые фотографии

import-preset = Пресет

import-edits = Правки

import-keywords = Ключевые слова

import-keywords-example-hint = Клиент X, Места/Италия

import-keywords-separator-hint = Через запятую. / помещает ключевое слово внутрь другого

import-metadata = Метаданные

import-template-deleted = Шаблон, который был удалён

import-custom-template-hint = Заполняет пользовательские поля, для которых у фотографий нет значения

import-same-as-previous = Как у предыдущей фотографии

import-previous-edits-hint = Её настройки, без слоёв, исправлений и кадрирования

import-no-develop-presets = Сохраните пресеты в Проявке, чтобы выбирать их здесь

import-only-watched-folder = Только для отслеживаемой папки

import-delete = Удалить

import-delete-preset-hint = Библиотека не изменяется

import-save-ellipsis = Сохранить…

import-save-preset-hint = Сохранить выбор ниже, чтобы использовать его снова

import-preset-name-hint = Имя пресета

import-action-save = Сохранить

import-action-replace = Заменить

import-save-presets-error = Не удалось сохранить пресеты: { $technical-details }

import-edits-as-imported = Как импортируется

import-edits-from-library = Фотографии из библиотеки

import-choice-name = { $choice ->
    [skip] Пропустить
    [replace] Заменить
    [keep-both] Оставить оба
   *[undecided] Без решения
}

import-choice-description = { $choice ->
    [skip] Оставить только фотографию в библиотеке
    [replace] Использовать новый файл с правками и оценкой библиотеки
   *[keep-both] Импортировать новый файл как другую фотографию
}

import-badge = { $kind ->
    [replaces] Заменяет
    [keep-both] Оставить оба
    [keep] Оставить
    [in-library] В библиотеке
    [same-shot] Тот же кадр в библиотеке
    [similar-in-library] Похожая в библиотеке
    [similar-new] Похожая новая фотография
    [sharpest] Резче
    [stays] Остаётся
   *[similar] Похожая
}

import-review-title = { $side ->
    [new-file] Новый файл
    [in-library] В библиотеке
    [stays] Остаётся
   *[similar] Похожая
}

import-facts-label = { $field ->
    [name] Имя
    [pixels] Пиксели
    [file-size] Размер файла
    [taken] Дата съёмки
    [folder] Папка
   *[edits] Правки
}

import-edits-text = { $state ->
    [edited] Изменена
   *[not-edited] Не изменена
}{ $rating-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $rating }
}{ $variant-kind ->
    [zero] { "" }
   *[nonzero] { ", " }виртуальная копия { $variant }
}

import-loading = Загрузка…

import-only-small-preview = Только маленькое превью, пока оно не импортировано

import-all-photos = Все фотографии

import-back-to-all-photos-hint = Назад ко всем фотографиям (Esc)

import-previous-photo-hint = Предыдущая фотография (стрелка влево)

import-next-photo-hint = Следующая фотография (стрелка вправо)

import-review-similar-look = Выглядит похоже. Это может быть копия или другая фотография того же объекта

import-review-same-shot = То же имя и время, но другой файл

import-review-camera-same = То же имя, размер и время

import-review-identical = Файлы идентичны

import-copy-number = Копия { $number }

import-choice-shortcut-hint = { $choice ->
    [skip] Клавиша { $number }
    [replace] Предыдущий файл не удаляется. Виртуальные копии тоже используют новый файл. Клавиша { $number }
   *[keep-both] Фотография в библиотеке не изменяется. Клавиша { $number }
}

import-choice-disabled-hint = В библиотеке этот файл есть как JPEG RAW-фотографии, или только один из обоих — RAW. Те же правки не подошли бы

import-use-choice-for-all = Использовать «{ $choice ->
    [skip] Пропустить
    [replace] Заменить
   *[keep-both] Оставить оба
}» для всех { $count } { $kind ->
    [identical] идентичных
   *[matching] подходящих
} фотографий

import-duplicate-counts = { $skip-kind ->
    [zero] { "" }
   *[nonzero] Пропустить: { $skip }
}{ $replace-kind ->
    [zero] { "" }
   *[nonzero] { $skip-kind ->
    [zero] { "" }
   *[nonzero] { " · " }
}Заменить: { $replace }
}{ $keep-both-kind ->
    [zero] { "" }
   *[nonzero] { $skip-kind ->
    [zero] { $replace-kind ->
    [zero] { "" }
   *[nonzero] { " · " }
}
   *[nonzero] { " · " }
}Оставить оба: { $keep-both }
}

import-watch-folder-with-new-photos = Папка с новыми фотографиями

import-watch-combine-hint = RAW- и JPEG-файл одного кадра становятся одной фотографией

import-watch-show-each-large = Показывать каждую новую фотографию крупно

import-watch-description = Новые фотографии в этой папке импортируются сразу. Выберите папку, куда программа вашей камеры сохраняет фотографии.

import-watch-folder-to-watch = Папка для отслеживания

import-watch-import-existing = Импортировать фотографии, которые уже там есть

import-watch-missing-folder = Сначала выберите папку для отслеживания

import-watch-title = Отслеживать папку

import-watch-start = Начать отслеживание

import-watching = Отслеживание: { $folder }

import-watching-without-exports = Отслеживание: { $folder }, без экспортов проектов

import-watch-session-ended = Сеанс завершён: добавлено { $count ->
    [one] { $count } фотография
    [few] { $count } фотографии
    [many] { $count } фотографий
   *[other] { $count } фотографии
}

import-watch-stopped = Отслеживание папки остановлено: добавлено { $count ->
    [one] { $count } фотография
    [few] { $count } фотографии
    [many] { $count } фотографий
   *[other] { $count } фотографии
}

import-watch-internal-error = Отслеживание папки остановлено: внутренняя ошибка

import-watch-new-photos = Новые фотографии: { $count ->
    [one] { $count } фотография
    [few] { $count } фотографии
    [many] { $count } фотографий
   *[other] { $count } фотографии
}

import-watch-stop = Остановить отслеживание

import-watch-show-new-photos = Показать новые фотографии

import-watch-show-new-photos-hint = Показывать каждую новую фотографию крупно, пока открыта Библиотека

import-watch-not-imported = Не импортировано: { $count }

import-watch-retry-hint = Повторено автоматически

import-watch-unavailable = Отслеживаемая папка недоступна

import-watch-session-count = { $name }: новых { $count }

import-watch-folder-count = Отслеживание { $name }: новых { $count }

# Tethered sessions. Session names, camera models, firmware versions, setting
# values of the camera, and raw diagnostics are values and remain verbatim.
# Select keys are stable app values, not English text. The storage keys match
# the stable capturetarget values of the camera contract.
import-tether-folder-hint = Папка для всех сеансов
import-tether-subfolders = { $subfolders ->
    [none] Без подпапок
    [by-hour] Подпапка для каждого часа
   *[by-shot-number] Подпапка для каждых 100 снимков
}
import-tether-missing-library = Сначала установите libgphoto2
import-tether-missing-session-name = Сначала введите имя сеанса
import-tether-missing-folder = Сначала выберите, куда сохранять фотографии
import-tether-install-macos = Установите с помощью Homebrew: brew install libgphoto2
import-tether-install-linux = Установите пакет libgphoto2 (Fedora) или libgphoto2-6 (Debian и Ubuntu)
import-tether-library-missing = Для управления камерами нужна свободная библиотека libgphoto2, которая не найдена.
import-tether-error-library-missing = libgphoto2 не установлена: { $technical-details }
import-tether-error-in-use = Другая программа использует камеру. Закройте программы, показывающие её фотографии
import-tether-error-disconnected = Соединение с камерой потеряно
import-tether-error-busy = Камера занята
import-tether-error-not-supported = Камера это не поддерживает
import-tether-check-again = Проверить снова
import-tether-watch-works = «Отслеживать папку…» работает без неё.
import-tether-description = Фотографии сеанса сохраняются в своей папке и импортируются.
import-tether-session-label = Сеанс
import-tether-session-name-hint = Имя сеанса
import-tether-save-folder-in = Сохранять её папку в
import-tether-session-exists = Этот сеанс уже существует и продолжается.
import-tether-session-title = Привязанный сеанс
import-tether-start-session = Начать сеанс
import-tether-next-photos-title = Следующие фотографии
import-tether-next-photos-description = Что получают следующие фотографии этого сеанса при импорте.
import-tether-use-for-next = Использовать для следующих фотографий
import-tether-setting-name = { $kind ->
    [shutter-speed] Выдержка
    [aperture] Диафрагма
    [iso] ISO
    [exposure-compensation] Экспокоррекция
    [white-balance] Баланс белого
    [focus-mode] Режим фокусировки
   *[storage] Сохранять фотографии на
}
import-tether-setting-short-name = { $kind ->
    [iso] ISO
    [exposure-compensation] ±
    [white-balance] ББ
    [focus-mode] Фокус
   *[storage] Сохранять на
}
import-tether-setting-fixed-hint = { $name }, выбрано камерой
import-tether-storage-choice = { $storage ->
    [internal-ram] Только этот компьютер
   *[memory-card] Также карта памяти
}
import-tether-capturing = Съёмка…
import-tether-capture = Снять
import-tether-take-photo = Сделать фотографию
import-tether-firmware = Прошивка { $version }
import-tether-firmware-unknown = Прошивка неизвестна
import-tether-live-view = Live View
import-tether-connecting = Подключение…
import-tether-disconnect = Отключить
import-tether-session-ellipsis = Привязанный сеанс…
import-tether-button-hint = Управлять камерой, подключённой по USB, и сразу импортировать её фотографии
import-tether-session-started = Начат «{ $name }»
import-tether-camera-lost = { $model }: { $technical-details }
import-tether-saving = Сохранение последних фотографий…
import-tether-connect-hint = Подключите камеру кабелем USB и включите её.
import-tether-connect-camera = Подключите { $model }
import-tether-next-photos-hint = Выберите правки и ключевые слова, которые получат следующие фотографии
import-tether-next-photos-ellipsis = Следующие фотографии…
import-tether-end-session = Завершить сеанс
import-tether-live-view-of = Live View: { $model }
import-tether-close-live-view = Закрыть Live View

# Stacks in the import view: new photos that look similar are shown as one photo
# until the user opens them. "Decided" groups have a choice for each photo.
import-stacks-toggle = Группировать похожие фотографии
import-stacks-toggle-hint = Показывать похожие новые фотографии как одну. Все они импортируются, если вы не решите иначе
import-groups-decided = { $groups ->
    [one] { $groups } группа, решено { $decided }
    [few] { $groups } группы, решено { $decided }
    [many] { $groups } групп, решено { $decided }
   *[other] { $groups } группы, решено { $decided }
}
import-groups-review = Проверить группы…
import-groups-review-hint = Сравнить похожие новые фотографии бок о бок и выбрать, какие импортировать
# Short labels on a small photo.
import-stack-identical = Идентичные файлы
import-stack-burst = Серия · { $seconds } с
import-stack-same-time = То же время
import-stack-similar = Похожая
# The same for the title of an open stack.
import-stack-title-identical = { $count ->
    [one] { $count } идентичный файл
    [few] { $count } идентичных файла
    [many] { $count } идентичных файлов
   *[other] { $count } идентичного файла
}
import-stack-title-burst = { $count ->
    [one] Серия · { $count } фотография за { $seconds } с
    [few] Серия · { $count } фотографии за { $seconds } с
    [many] Серия · { $count } фотографий за { $seconds } с
   *[other] Серия · { $count } фотографии за { $seconds } с
}
import-stack-title-same-time = { $count ->
    [one] { $count } похожая фотография с тем же временем
    [few] { $count } похожие фотографии с тем же временем
    [many] { $count } похожих фотографий с тем же временем
   *[other] { $count } похожей фотографии с тем же временем
}
import-stack-title-similar = { $count ->
    [one] { $count } похожая фотография
    [few] { $count } похожие фотографии
    [many] { $count } похожих фотографий
   *[other] { $count } похожей фотографии
}
# How many photos of a stack are imported.
import-stack-imported = { $imported } из { $count }
import-stack-library = Похожих в библиотеке: { $count }
import-stack-open-hint = Нажмите, чтобы показать все
import-stack-close-hint = Нажмите, чтобы снова скрыть
import-stack-compare = Сравнить…
import-stack-compare-hint = Сравнить эти фотографии бок о бок (пробел)
import-stack-keep-all = Оставить все
import-stack-keep-all-hint = Импортировать все, включая идентичные файлы, и больше не находить их вместе
import-stack-collapse = Свернуть
import-stack-collapse-hint = Снова показать их как одну стопку (Esc)

# Comparing the photos of a group with the best one so far. The best photo is on
# the left, and the photo to decide about is on the right.
import-group-best = Лучшая пока
import-group-number = Группа { $number } из { $total }
import-group-counts = оставлено { $kept } · пропущено { $skipped } · без решения { $undecided }
import-group-previous-hint = Предыдущая группа (стрелка вверх)
import-group-next-hint = Следующая группа (стрелка вниз)
import-group-skip = Пропустить
import-group-skip-text = Не импортировать фотографию справа
import-group-skip-hint = Файл остаётся на своём месте
import-group-keep = Оставить
import-group-keep-text = Импортировать обе и больше не находить их вместе
import-group-keep-hint = Фотографии без решения тоже импортируются, но Библиотека находит их снова
import-group-better = Лучше
import-group-better-text = Сравнить остальные с фотографией справа
import-group-better-hint = Она становится лучшей фотографией пока. Вы решите о предыдущей позже
import-group-undecided = Без решения
import-group-skip-rest = Пропустить остальные
import-group-skip-rest-hint = Импортировать только лучшую фотографию этой группы и те, что вы оставили
import-group-keep-rest = Оставить остальные
import-group-keep-rest-hint = Оставить все фотографии этой группы, о которых вы не решили
import-group-undo = Отменить
import-group-undo-hint = Вернуть последнее решение (Ctrl+Z или Cmd+Z на Mac)
# A button with the key that does the same, like "Skip (X)".
import-group-with-key = { $action } ({ $key })
# The title of a photo that is clearly sharper than others of its group.
import-group-sharpest = { $title } · Резче
import-sharpest-hint = Заметно резче других фотографий этой группы. Проверьте лица сами, потому что резкий фон тоже считается
import-group-identical-hint = Импортируется только один из этих файлов, если вы не оставите больше
import-groups-all-decided = Вы решили обо всех группах
# Develop shell: the tool tabs beside the photo. Widget and scroll identities
# use the stable DevelopTab key, never these labels.
develop-tab-looks = Стили
develop-tab-light = Свет
develop-tab-color = Цвет
develop-tab-detail = Детали
develop-tab-mask = Маска
develop-tab-lens = Объектив
develop-tab-crop = Кадрирование
develop-tab-history = История
develop-tab-looks-help = Профиль камеры, стили и пресеты
develop-tab-light-help = Экспозиция, контраст и кривые
develop-tab-color-help = Баланс белого, насыщенность, чёрно-белое, отдельные цвета и цветокоррекция
develop-tab-detail-help = Резкость, шумоподавление, гладкая кожа, виньетирование и зерно
develop-tab-mask-help = Непрозрачность, режим наложения и область выбранного слоя
develop-tab-lens-help = Исправление искажений, цветных кайм и тёмных углов
develop-tab-crop-help = Кадрирование, выпрямление, исправление перспективы, поворот или отражение фотографии
develop-tab-history-photo-help = Снимки, шаги правок и информация о фотографии

# Develop photo info, in the History tab. The values are raw data: filenames, camera and lens
# metadata, coordinates, and dimensions stay verbatim.
develop-info-title = Информация
develop-info-file = Файл
develop-info-format = Формат
develop-info-size = Размер
develop-info-cropped = Кадрировано
develop-info-hdr = HDR
# { $stops } is the raw number of stops, formatted by the app.
develop-info-hdr-value = Светлые участки до { $stops } стопов выше белого
develop-info-taken = Дата съёмки
develop-info-camera = Камера
develop-info-lens = Объектив
develop-info-focal-length = Фокусное расстояние
develop-info-aperture = Диафрагма
develop-info-iso = ISO
develop-info-shutter = Выдержка
develop-info-location = Местоположение
develop-info-focus-area = Область фокусировки
develop-info-focus-distance = Дистанция фокусировки

# Develop history panel chrome.
develop-history-snapshot-name-hint = Имя снимка
develop-history-new-snapshot = Новый снимок
develop-history-rename-snapshot = Переименовать снимок
develop-history-snapshots-section = Снимки
develop-history-steps-section = Шаги

# Develop history step descriptors. Services deliver presentation-neutral
# descriptors, and these complete messages format them. Snapshot names, author
# names, look names, and layer names are raw values and stay verbatim in their
# arguments. Summaries take each part as a complete message in a named
# argument, so translations can reorder them.
develop-history-unedited = Без правок
develop-history-first-edits = Первые правки
develop-history-back = Назад к более раннему шагу
develop-history-one-part = { $part }
develop-history-two-parts = { $first }, { $second }
develop-history-count = { $count ->
    [one] { $count } изменение
    [few] { $count } изменения
    [many] { $count } изменений
   *[other] { $count } изменения
}
develop-history-author = { $author }: { $step }
develop-history-part-camera-profile = Профиль камеры
develop-history-part-ai-noise-removal = Шумоподавление ИИ
develop-history-part-repair = Исправление
develop-history-part-lens-correction = Коррекция объектива
develop-history-part-crop = Кадрирование
# { $kind } is a stable select key of the adjustment group, not display text.
# Shared with the adjustments panels through the same stable mapping.
develop-adjustment-name = { $kind ->
    [noise-reduction] Шумоподавление
    [skin] Кожа
    [white-balance] Баланс белого
    [light] Свет
    [curves] Кривые
    [mixer] Микшер цветов
    [black-white] Чёрно-белое
    [color] Цвет
    [grading] Цветокоррекция
    [sharpening] Резкость
    [vignette] Виньетирование
   *[grain] Зерно
}
# { $slider } is a stable select key of the light slider, not display text.
develop-light-slider-name = { $slider ->
    [exposure] Экспозиция
    [brightness] Яркость
    [contrast] Контраст
    [highlights] Светлые участки
    [shadows] Тени
    [whites] Белые
   *[blacks] Чёрные
}
# { $name } is the raw look name.
develop-history-part-look = Стиль «{ $name }»
develop-history-part-no-look = Без стиля
# { $name } is the raw layer name.
develop-history-part-layer-added-one = Добавить «{ $name }»
develop-history-part-layer-added-count = { $count ->
    [one] Добавить { $count } слой
    [few] Добавить { $count } слоя
    [many] Добавить { $count } слоёв
   *[other] Добавить { $count } слоя
}
develop-history-part-layer-removed-one = Удалить «{ $name }»
develop-history-part-layer-removed-count = { $count ->
    [one] Удалить { $count } слой
    [few] Удалить { $count } слоя
    [many] Удалить { $count } слоёв
   *[other] Удалить { $count } слоя
}
develop-history-part-layers-changed = Слои
develop-history-part-layer-one = Слой «{ $name }»
develop-history-part-layer-order = Порядок слоёв

# Develop editor shell: dock titles, the variant selector, and statuses.
# Variant numbers, missing add-on names, and diagnostics are raw values and
# stay verbatim in their arguments. Mixer colors use stable select keys.
develop-dock-layers = Слои
develop-variant-original = Оригинал
develop-variant-copy = Копия { $number }
develop-variant-new-copy = Новая виртуальная копия
develop-variant-new-copy-hint = Редактировать ту же фотографию по-другому. Файл не копируется
develop-status-variant-created = Создана виртуальная копия { $number }
develop-error-variant-create = Не удалось создать виртуальную копию: { $technical-details }
# { $kind } is a stable select key, not display text; { $number } is the raw
# variant number, supplied for both branches. The status keeps only these
# stable values, so it rerenders after a language change.
develop-status-variant-shown = { $kind ->
    [original] Показан: Оригинал
   *[copy] Показан: Копия { $number }
}
develop-error-variant-open = Не удалось открыть копию: { $technical-details }
develop-error-histogram = Не удалось рассчитать гистограмму: { $technical-details }
develop-no-photo-open = Нет открытой фотографии
develop-background-title = Фон
develop-background-hint = Изменяет всю фотографию. Добавьте слой, чтобы изменить её часть.
develop-dust-repair-count = { $count ->
    [one] { $count } исправление
    [few] { $count } исправления
    [many] { $count } исправлений
   *[other] { $count } исправления
}
develop-error-preview-update = Не удалось обновить превью: { $technical-details }
develop-error-preview-before-update = Не удалось обновить превью «до»: { $technical-details }
develop-error-mask-edit = Не удалось изменить маску: { $technical-details }
develop-status-no-mixer-color = Нет цвета для изменения. Нажмите на что-нибудь менее серое
develop-error-mixer-color-pick = Не удалось выбрать цвет микшера: { $technical-details }
# { $color } is a stable select key of the mixer color, not display text, so
# the whole status is localized.
develop-status-mixer-color-chosen = { $color ->
    [red] Красный выбран в микшере цветов
    [orange] Оранжевый выбран в микшере цветов
    [yellow] Жёлтый выбран в микшере цветов
    [green] Зелёный выбран в микшере цветов
    [aqua] Голубой выбран в микшере цветов
    [blue] Синий выбран в микшере цветов
    [purple] Фиолетовый выбран в микшере цветов
   *[magenta] Пурпурный выбран в микшере цветов
}
# { $names } are the raw missing add-on names, joined only at render.
develop-missing-add-ons-warning = Эта фотография выглядит иначе там, где её редактировали. Нет на этом компьютере: { $names }

# Adjustments panel. Section titles reuse develop-adjustment-name and the seven
# light sliders reuse develop-light-slider-name. Kelvin values, pixel and degree
# units, and the numeric curve readout are raw values and stay verbatim.
develop-wb-pick-gray = Выбрать серый
develop-wb-pick-gray-hint = Нажмите на что-нибудь на фотографии, что должно быть серым
develop-wb-kelvin = Кельвин
develop-wb-presets = Пресеты:
# { $preset } is a stable select key of a white-balance preset, not display
# text. { $name } is the raw preset name, shown verbatim by the `other` branch
# so an unknown future preset is never mislabeled as a known one.
develop-wb-preset-name = { $preset ->
    [daylight] Дневной свет
    [cloudy] Облачно
    [shade] Тень
    [tungsten] Лампы накаливания
    [fluorescent] Люминесцентные лампы
    [flash] Вспышка
   *[other] { $name }
}
develop-wb-temperature = Температура
develop-wb-tint = Оттенок
# { $channel } is a stable select key of a curve channel. RGB is a technical
# token and stays unchanged in every catalog.
develop-channel-name = { $channel ->
    [rgb] RGB
    [red] Красный
    [green] Зелёный
   *[blue] Синий
}
# { $name } is a complete channel-name message.
develop-channel-edited = { $name } •
develop-curve-remove-point = Убрать точку
develop-curve-remove-point-hint = Нажмите на кривую, чтобы добавить или выбрать точку
develop-mixer-not-used-bw = Не используется в чёрно-белом
develop-sharpening-amount = Количество
develop-sharpening-radius = Радиус
develop-sharpening-threshold = Порог
develop-sharpening-hint = Радиус: размер деталей. Порог: оставляет за бортом шум и гладкие области.
develop-noise-luminance = Яркость
develop-noise-keep-detail = Сохранять детали
develop-noise-color = Цвет
develop-skin-smoothness = Гладкость
develop-skin-even-color = Ровный цвет
develop-skin-keep-pores = Сохранять поры
develop-skin-size = Размер
develop-skin-hint = Для слоя, который выбирает кожу. Ровный цвет: ослабляет красные области. Размер: самой большой неровности на фотографии, примерно ширина прыща.
develop-vignette-amount = Количество
develop-vignette-midpoint = Середина
develop-vignette-roundness = Круглость
develop-vignette-feather = Растушёвка
develop-vignette-hint = Середина: расстояние от центра. Круглость: слева прямоугольник, справа круг. Растушёвка: насколько мягкий край.
develop-grain-amount = Количество
develop-grain-size = Размер
develop-grain-roughness = Шероховатость
develop-grain-hint = Увеличьте до 100%, чтобы оценить. Маленькие изображения показывают его меньше.
develop-color-vibrance = Сочность
develop-color-saturation = Насыщенность
develop-slider-reset-hint = Двойной щелчок для сброса

# Color tools: the color mixer, color grading, and black and white.
# { $color } is a stable select key of a mixer color, not display text.
develop-mixer-color-name = { $color ->
    [red] Красный
    [orange] Оранжевый
    [yellow] Жёлтый
    [green] Зелёный
    [aqua] Голубой
    [blue] Синий
    [purple] Фиолетовый
   *[magenta] Пурпурный
}
develop-pick-from-photo = Выбрать из фотографии
develop-mixer-pick-hint = Нажмите на цвет на фотографии, чтобы выбрать его здесь
develop-mixer-hue = Оттенок
# { $before } and { $after } are stable select keys of the neighboring mixer
# colors. English lowercases the color names here, unlike the standalone labels.
develop-mixer-hue-hint = Слева: больше { $before ->
    [red] красного
    [orange] оранжевого
    [yellow] жёлтого
    [green] зелёного
    [aqua] голубого
    [blue] синего
    [purple] фиолетового
   *[magenta] пурпурного
}. Справа: больше { $after ->
    [red] красного
    [orange] оранжевого
    [yellow] жёлтого
    [green] зелёного
    [aqua] голубого
    [blue] синего
    [purple] фиолетового
   *[magenta] пурпурного
}.
develop-mixer-saturation = Насыщенность
develop-mixer-luminance = Яркость
# { $tone } is a stable select key of a grading tone, not display text.
develop-tone-name = { $tone ->
    [shadows] Тени
    [midtones] Средние тона
   *[highlights] Светлые участки
}
develop-grading-wheel-hint = Перетаскивайте в круге, чтобы добавить цвет. Двойной щелчок удаляет его
develop-grading-hue = Оттенок
develop-grading-saturation = Насыщенность
develop-grading-luminance = Яркость
develop-grading-blending = Смешивание
develop-grading-balance = Баланс
develop-grading-hint = Смешивание: насколько далеко тона перекрываются. Баланс: слева больше тонов считаются тенями, справа — светлыми участками.
develop-bw-remove-color = Убрать цвет
develop-bw-remove-color-hint = Цветокоррекция всё ещё работает, например для сепии
develop-bw-filter = Фильтр
# { $filter } is a stable select key of a black-and-white filter, not display
# text. { $name } is the raw filter name, shown verbatim by the `other` branch
# so an unknown value is never mislabeled as a known filter.
develop-bw-filter-name = { $filter ->
    [none] Нет
    [yellow] Жёлтый
    [orange] Оранжевый
    [red] Красный
    [green] Зелёный
    [blue] Синий
   *[other] { $name }
}
develop-bw-filter-custom = Пользовательский
develop-bw-filter-hint = Как цветной фильтр перед объективом

# Hue-range wheel for masks. The degree unit and the color readout are raw.
develop-hue-pick-hint = Нажмите на цвет на фотографии, чтобы переместить туда диапазон
develop-hue-wheel-hint = Перетащите диапазон на другие цвета, его стороны — чтобы сделать его шире, а его кривые — чтобы выбрать, насколько насыщенными являются цвета.{ "\u000A" }Серый в середине. Нажмите снаружи, чтобы переместить туда диапазон
develop-hue-hue = Оттенок
develop-hue-width = Ширина
develop-hue-least-saturated = Наименее насыщенный
develop-hue-most-saturated = Наиболее насыщенный
develop-hue-smoothness = Гладкость
develop-error-hue-pick = Не удалось выбрать цвет: { $technical-details }
develop-status-hue-gray = Это серый. Нажмите на что-нибудь с цветом

# Grey picker for the white balance. The RGB percent readout is a raw technical
# value and stays verbatim.
develop-error-grey-pick = Не удалось выбрать баланс белого: { $technical-details }
develop-status-grey-too-dark = Слишком темно, чтобы увидеть там цвет. Нажмите на более светлый серый
develop-status-grey-too-bright = Слишком светло, поэтому его цвет теряется. Нажмите на более тёмный серый
develop-status-grey-out-of-range = Этот цвет слишком сильный, чтобы стать серым. Баланс белого на пределе
develop-status-grey-set = Баланс белого установлен
develop-grey-hint-too-dark = Слишком темно
develop-grey-hint-too-bright = Слишком светло
develop-grey-hint-gray = Уже серый
develop-grey-hint-colorful = Слишком красочно
develop-grey-hint-click = Нажмите, чтобы сделать серым

# Histogram. The style choices reuse histogram-brightness and the raw RGB token.
develop-histogram-hint = Нажмите, чтобы переключаться между цветами и яркостью
# { $stops } is the raw number of stops above white.
develop-histogram-hint-hdr = Нажмите, чтобы переключаться между цветами и яркостью{ "\u000A" }Правее яркой линии: светлые участки ярче белого, до { $stops ->
    [one] { $stops } стопа
    [few] { $stops } стопов
    [many] { $stops } стопов
   *[other] { $stops } стопа
}
# { $kind } is a stable select key (shadows/highlights); { $percent } is the raw
# formatted percentage or dash.
develop-histogram-clipping = { $kind ->
    [shadows] Тени
   *[highlights] Светлые участки
} { $percent }
develop-histogram-clipping-shadows-hint = Тени: часть фотографии с потерянными деталями хотя бы в одном цветовом канале
develop-histogram-clipping-highlights-hint = Светлые участки: часть фотографии с потерянными деталями хотя бы в одном цветовом канале
develop-histogram-clipping-highlights-hdr-hint = Светлые участки: часть фотографии, которая ярче, чем может показать этот экран

# AI noise removal. The raw fallback problem text goes only through
# technical-details in the localized wrapper.
develop-denoise-toggle = Шумоподавление ИИ
develop-denoise-toggle-hint = Для фотографий, снятых при малом свете. Нейронная сеть на этом компьютере убирает шум и сохраняет детали. Фотография никуда не отправляется
develop-denoise-amount = Количество
# { $percent } is the raw formatted progress percentage.
develop-denoise-progress = Удаление шума… { $percent }%
develop-error-denoise = Не удалось убрать шум: { $technical-details }
develop-status-denoise-fallback = Шум убран без видеокарты, что медленнее ({ $technical-details })

# Dodge and burn choices. The stored layer names are raw persisted values and
# are never localized; only the choice labels are.
develop-dodge-burn-title = Осветление и затемнение
# { $change } is a stable select key (dodge/burn), not display text.
develop-dodge-burn-change = { $change ->
    [dodge] Осветление
   *[burn] Затемнение
}
develop-dodge-burn-dodge-hint = Делает части фотографии светлее
develop-dodge-burn-burn-hint = Делает части фотографии темнее
develop-dodge-burn-change-label = Изменение
# { $tones } is a stable select key of the reacting brightness range.
develop-dodge-burn-tones = { $tones ->
    [all] Все тона
    [shadows] Тени
    [midtones] Средние тона
   *[highlights] Светлые участки
}
develop-dodge-burn-tones-hint = Какие части реагируют, по их яркости на неотредактированной фотографии
develop-dodge-burn-hint = Закрасьте место снова, чтобы усилить. Alt убирает часть.

# Color chart camera profiles. The editable default profile name and the made
# profile's name are raw persisted values and stay verbatim. Unknown chart
# diagnostics appear only as technical details.
develop-chart-new-profile = Новый профиль из цветовой мишени…
develop-chart-new-profile-hint = Создать профиль для вашей камеры по фотографии цветовой мишени с 24 полями, такой как Calibrite ColorChecker Passport Photo 2
develop-chart-not-found = Цветовая мишень не найдена. Переместите углы к её полям
develop-error-chart-search = Не удалось найти цветовую мишень: { $technical-details }
develop-chart-title = Профиль из цветовой мишени
develop-chart-searching = Поиск мишени…
# { $before } and { $after } are the raw formatted average color differences.
develop-chart-difference = Средняя разница цветов на этой фотографии: { $before } без и { $after } с профилем
develop-chart-difference-hint = Измерено на 24 полях с исправленным балансом белого (CIEDE2000). Около 1 почти не видно
# { $best } is the raw formatted achievable difference.
develop-chart-cast-warning = ⚠ Баланс белого камеры не подходит к этому свету. Если вы установите его в камере и снимете фотографии снова, разница может быть { $best }
# { $kind } is a stable select key of the chart problem, not display text. The
# four domain branches keep the exact warning messages; `other` is for
# unstructured errors and shows the raw diagnostic as technical details.
develop-chart-problem = { $kind ->
    [not-found] ⚠ Мишени нет в этом месте. Переместите углы к углам 24 цветовых полей
    [too-bright] ⚠ Белое поле слишком яркое для измерения. Снимите с меньшей экспозицией
    [too-dark] ⚠ Мишень слишком тёмная. Снимите с большей экспозицией
    [unusable] ⚠ Ни один профиль не подходит к этим цветам. Снимите при ровном свете без отражений
   *[other] ⚠ { $technical-details }
}
develop-chart-move-corners = Переместите углы к углам 24 цветовых полей
develop-chart-name = Имя
develop-chart-set-wb = Установить баланс белого
develop-chart-set-wb-hint = Делает серые поля серыми на этой фотографии
develop-chart-set-exposure = Установить экспозицию
develop-chart-set-exposure-hint = Даёт серым полям свет, который они отражают, 18% для среднего серого
develop-chart-make-profile = Создать профиль
develop-chart-find-again = Найти снова
# { $name } is the raw made-profile name.
develop-chart-profile-made = Создан профиль «{ $name }». Вы можете скопировать его на другие фотографии при этом свете
# { $kind } is a stable select key of the chart problem, not display text. The
# four domain branches keep "Failed to make the profile: <problem>" exactly;
# `other` shows the raw diagnostic as technical details. This is the status-bar
# operation error, distinct from the canvas warning develop-chart-problem.
develop-error-chart-profile = { $kind ->
    [not-found] Не удалось создать профиль: Мишени нет в этом месте. Переместите углы к углам 24 цветовых полей
    [too-bright] Не удалось создать профиль: Белое поле слишком яркое для измерения. Снимите с меньшей экспозицией
    [too-dark] Не удалось создать профиль: Мишень слишком тёмная. Снимите с большей экспозицией
    [unusable] Не удалось создать профиль: Ни один профиль не подходит к этим цветам. Снимите при ровном свете без отражений
   *[other] Не удалось создать профиль: { $technical-details }
}
# Raw fallback when a non-chart ServiceError has no shared structured mapping.
develop-error-chart-profile-fallback = Не удалось создать профиль: { $technical-details }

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
    [standard] Стандартный
    [neutral] Нейтральный
    [flat] Плоский
    [linear] Линейный
    [embedded] Из фотографии
   *[file] { $name }
}
develop-profile-hint = { $profile ->
    [standard] Цвета и контраст, подходящие к камере
    [neutral] Меньше контраста, с большими деталями в тёмных и светлых областях
    [flat] Мало контраста, как начало для ваших правок
    [linear] Свет как он был измерен, что выглядит тёмным
    [embedded] Профиль, сохранённый камерой или другим приложением
   *[file] Импортированный профиль
}
# { $camera-kind } is "known" with the raw camera name in { $camera }, or "any".
develop-profile-imported-hint = { $camera-kind ->
    [known] Импортированный профиль для { $camera }
   *[any] Импортированный профиль для любой камеры
}
# Copy, paste, reset, and profile choice in the Develop toolbar and the Library
# edits menu. RAW is a technical token.
develop-copy-edits = Копировать правки
develop-copy-edits-hint = Копировать настройки, стиль и профиль камеры этой фотографии. Не её слои, кадрирование, коррекцию объектива и исправления
develop-paste-edits = Вставить правки
develop-paste-edits-hint = Использовать скопированные настройки для этой фотографии
develop-paste-edits-disabled-hint = Сначала скопируйте правки другой фотографии
develop-paste-edits-hint-selection = Использовать скопированные правки для всех выбранных фотографий
develop-paste-edits-disabled-hint-selection = Сначала скопируйте правки фотографии
develop-paste-repairs = Вставить исправления
develop-use-preset-menu = Использовать пресет
develop-reset-edits = Сбросить правки…
develop-camera-profile-menu = Профиль камеры
develop-camera-profile-disabled-hint = Только RAW-фотографии имеют профиль камеры
# { $count } is the numeric number of copied settings.
develop-status-copied-settings = { $count ->
    [one] Скопирована { $count } настройка
    [few] Скопированы { $count } настройки
    [many] Скопировано { $count } настроек
   *[other] Скопирована { $count } настройки
}
develop-status-nothing-to-copy = У этой фотографии нет настроек для копирования
develop-error-copy-edits = Не удалось скопировать настройки: { $technical-details }
develop-status-nothing-to-paste = Нечего вставлять. Сначала скопируйте правки фотографии
develop-error-change-edits = Не удалось изменить правки: { $technical-details }
# { $count } is the numeric number of photos being checked.
develop-status-checking-profile = Проверка профиля камеры для { $count ->
    [one] { $count } фотографии
    [few] { $count } фотографий
    [many] { $count } фотографий
   *[other] { $count } фотографии
}…
develop-error-check-profile = Не удалось проверить профиль камеры: { $technical-details }

# The result of a change of edits, mapped from the owned PendingOperation
# descriptor in edit_presets.rs. { $changed }, { $unfit }, and { $failed } are
# numeric arguments with their own plurals; { $unfit-kind } and { $failed-kind }
# are stable select keys ("zero"/"nonzero") that include or omit the complete
# clauses. { $settings } is the numeric number of pasted settings; { $name } is
# the raw camera-profile or preset name.
develop-status-pasted = Вставка настроек ({ $settings ->
    [one] { $settings } настройка
    [few] { $settings } настройки
    [many] { $settings } настроек
   *[other] { $settings } настройки
}) в { $changed ->
    [one] { $changed } фотографию
    [few] { $changed } фотографии
    [many] { $changed } фотографий
   *[other] { $changed } фотографии
}{ $unfit-kind ->
    [zero] { "" }
   *[nonzero] { ". " }Профиль камеры не подходит: { $unfit ->
        [one] { $unfit } фотография
        [few] { $unfit } фотографии
        [many] { $unfit } фотографий
       *[other] { $unfit } фотографии
    }
}{ $failed-kind ->
    [zero] { "" }
   *[nonzero] { ". " }С ошибкой: { $failed ->
        [one] { $failed } фотография
        [few] { $failed } фотографии
        [many] { $failed } фотографий
       *[other] { $failed } фотографии
    }
}
develop-status-profile-used = Профиль камеры «{ $name }» использован для { $changed ->
    [one] { $changed } фотографии
    [few] { $changed } фотографий
    [many] { $changed } фотографий
   *[other] { $changed } фотографии
}{ $unfit-kind ->
    [zero] { "" }
   *[nonzero] { ". " }Профиль камеры не подходит: { $unfit ->
        [one] { $unfit } фотография
        [few] { $unfit } фотографии
        [many] { $unfit } фотографий
       *[other] { $unfit } фотографии
    }
}{ $failed-kind ->
    [zero] { "" }
   *[nonzero] { ". " }С ошибкой: { $failed ->
        [one] { $failed } фотография
        [few] { $failed } фотографии
        [many] { $failed } фотографий
       *[other] { $failed } фотографии
    }
}
develop-status-preset-used = Пресет «{ $name }» использован для { $changed ->
    [one] { $changed } фотографии
    [few] { $changed } фотографий
    [many] { $changed } фотографий
   *[other] { $changed } фотографии
}{ $unfit-kind ->
    [zero] { "" }
   *[nonzero] { ". " }Профиль камеры не подходит: { $unfit ->
        [one] { $unfit } фотография
        [few] { $unfit } фотографии
        [many] { $unfit } фотографий
       *[other] { $unfit } фотографии
    }
}{ $failed-kind ->
    [zero] { "" }
   *[nonzero] { ". " }С ошибкой: { $failed ->
        [one] { $failed } фотография
        [few] { $failed } фотографии
        [many] { $failed } фотографий
       *[other] { $failed } фотографии
    }
}
develop-status-reset = { $changed ->
    [one] Сброшена { $changed } фотография
    [few] Сброшены { $changed } фотографии
    [many] Сброшено { $changed } фотографий
   *[other] Сброшена { $changed } фотографии
}{ $unfit-kind ->
    [zero] { "" }
   *[nonzero] { ". " }Профиль камеры не подходит: { $unfit ->
        [one] { $unfit } фотография
        [few] { $unfit } фотографии
        [many] { $unfit } фотографий
       *[other] { $unfit } фотографии
    }
}{ $failed-kind ->
    [zero] { "" }
   *[nonzero] { ". " }С ошибкой: { $failed ->
        [one] { $failed } фотография
        [few] { $failed } фотографии
        [many] { $failed } фотографий
       *[other] { $failed } фотографии
    }
}
# When nothing changed, the operation does not appear. { $unfit-kind } chooses
# between the two bases; the failed clause follows either.
develop-status-nothing-changed = { $unfit-kind ->
    [zero] Ничего не изменилось. Фотографии уже выглядят так
   *[nonzero] Ничего не изменилось. Профиль камеры не подходит: { $unfit ->
        [one] { $unfit } фотография
        [few] { $unfit } фотографии
        [many] { $unfit } фотографий
       *[other] { $unfit } фотографии
    }
}{ $failed-kind ->
    [zero] { "" }
   *[nonzero] { ". " }С ошибкой: { $failed ->
        [one] { $failed } фотография
        [few] { $failed } фотографии
        [many] { $failed } фотографий
       *[other] { $failed } фотографии
    }
}

# The reset confirmation, with complete title, text, and accept messages.
# { $count } is the numeric number of photos to reset.
develop-reset-question = Сбросить правки: { $count ->
    [one] { $count } фотография
    [few] { $count } фотографии
    [many] { $count } фотографий
   *[other] { $count } фотографии
}?
develop-reset-text = Настройки, слои, кадрирование и исправления удаляются. История каждой фотографии в Проявке сохраняет более ранние правки.
develop-reset-accept = Сбросить правки

# The presets panel and its save and manage dialogs. DialogCancel is shared;
# the action labels are scoped to the Develop dialogs.
develop-presets-title = Пресеты
develop-save-as-preset = Сохранить как пресет…
develop-save-as-preset-hint = Сохранить настройки и стиль для других фотографий
develop-save-as-preset-disabled-hint = У этой фотографии нет настроек для сохранения
develop-rename-or-delete = Переименовать или удалить…
develop-no-presets = Нет сохранённых пресетов
develop-save-preset-title = Сохранить как пресет
develop-preset-name-hint = Имя
develop-preset-replace-warning = Это заменяет пресет с тем же именем
develop-action-save = Сохранить
develop-action-replace = Заменить
develop-action-rename = Переименовать
develop-action-delete = Удалить
develop-action-close = Закрыть
develop-action-import = Импорт…
develop-action-export = Экспорт…
develop-action-export-all = Экспортировать все…
# { $name } is the raw preset name.
develop-status-preset-saved = Пресет «{ $name }» сохранён
# { $name } is the raw new preset name.
develop-status-preset-renamed = Пресет переименован в «{ $name }»
develop-status-preset-name-taken = Пресет с таким именем уже есть
develop-error-preset-rename = Не удалось переименовать пресет: { $technical-details }
# { $name } is the raw deleted preset name.
develop-status-preset-deleted = Пресет «{ $name }» удалён
develop-error-import-presets-save = Не удалось сохранить пресеты импорта: { $technical-details }
develop-error-presets-save = Не удалось сохранить пресеты: { $technical-details }
# A standalone count label beside a preset name in the manage list, formatted
# immediately for that widget, never embedded in a status sentence.
develop-setting-count = { $count ->
    [one] { $count } настройка
    [few] { $count } настройки
    [many] { $count } настроек
   *[other] { $count } настройки
}

# The shared manage list of preset_dialog.rs.
develop-manage-empty = Ничего не сохранено
develop-rename-disabled-hint = Введите ещё не используемое имя
# Layer templates: the toolbar menu, the dialogs, the reports, and the
# mask-doubt signs. Template names and paths are raw values; raw name lists are
# joined only as raw list values when the status is rendered.
develop-add-layer-template-menu = Добавить шаблон слоя
develop-templates-menu = Шаблоны
develop-templates-menu-hint = Использовать одни и те же слои в нескольких фотографиях
develop-no-templates = Пока нет шаблонов
develop-save-as-template = Сохранить как шаблон…
develop-save-as-template-hint = Сохранить слои с их масками, чтобы использовать в других фотографиях
develop-save-as-template-disabled-hint = У этой фотографии нет слоёв
develop-manage-templates = Управление шаблонами…
# { $count } is the numeric number of layers the template adds.
develop-template-add-hint = Добавить { $count ->
    [one] { $count } слой
    [few] { $count } слоя
    [many] { $count } слоёв
   *[other] { $count } слоя
}
# A standalone count label beside a template name in the manage list, formatted
# immediately for that widget, never embedded in a status sentence.
develop-layer-count = { $count ->
    [one] { $count } слой
    [few] { $count } слоя
    [many] { $count } слоёв
   *[other] { $count } слоя
}
# { $doubt } is a stable select key of the mask doubt; the click instruction is
# part of the complete hint message, after the line break.
develop-mask-doubt-hint = { $doubt ->
    [painted] Эта маска была нарисована для другой фотографии. Проверьте, подходит ли она
    [found-subject] Это было снова найдено на этой фотографии. Проверьте, та ли это область
   *[missing-subject] Ничего подходящего не найдено на этой фотографии, поэтому слой скрыт. Выберите его область, затем покажите слой
}.{ "\u000A" }Нажмите, чтобы убрать этот знак.
# { $added } and { $missing } are numeric; { $missing-kind } and { $check-kind }
# are stable select keys ("zero"/"nonzero") for the complete clauses.
develop-status-layers-added = { $added ->
    [one] Добавлен { $added } слой
    [few] Добавлено { $added } слоя
    [many] Добавлено { $added } слоёв
   *[other] Добавлен { $added } слоя
}{ $missing-kind ->
    [zero] { "" }
   *[nonzero] { ". " }{ $missing ->
        [one] { $missing } слой без подходящей области скрыт
        [few] { $missing } слоя без подходящей области скрыты
        [many] { $missing } слоёв без подходящей области скрыто
       *[other] { $missing } слоя без подходящей области скрыт
    }
}{ $check-kind ->
    [zero] { "" }
   *[nonzero] { ". " }Проверьте маски, отмеченные ⚠
}
develop-layer-templates-title = Шаблоны слоёв
# { $name } is the raw template name.
develop-status-template-saved = Шаблон «{ $name }» сохранён
# { $name } is the raw new template name.
develop-status-template-renamed = Шаблон переименован в «{ $name }»
# { $name } is the raw deleted template name.
develop-status-template-deleted = Шаблон «{ $name }» удалён
develop-status-no-layers-to-save = Нет слоёв для сохранения
develop-error-template-save = Не удалось сохранить шаблон: { $technical-details }
develop-error-templates-save = Не удалось сохранить шаблоны: { $technical-details }
develop-error-templates-import = Не удалось импортировать шаблоны слоёв: { $technical-details }
# { $count } is the numeric number of imported templates; { $path } is the raw
# path; { $renamed-kind } and { $mask-check-kind } are stable select keys;
# { $names } are the raw final template names, joined only at render.
develop-status-templates-imported = { $count ->
    [one] Импортирован { $count } шаблон из { $path }
    [few] Импортировано { $count } шаблона из { $path }
    [many] Импортировано { $count } шаблонов из { $path }
   *[other] Импортирован { $count } шаблона из { $path }
}{ $renamed-kind ->
    [zero] { "" }
   *[nonzero] { ". " }Конфликты переименованы; итоговые имена: { $names }
}{ $mask-check-kind ->
    [zero] { "" }
   *[nonzero] { ". " }Проверьте маски, отмеченные ⚠, после применения
}
develop-status-template-gone = Шаблон больше не сохранён
# { $count } is the numeric number of exported templates; { $path } is raw.
develop-status-templates-exported = { $count ->
    [one] Экспортирован { $count } шаблон в { $path }
    [few] Экспортировано { $count } шаблона в { $path }
    [many] Экспортировано { $count } шаблонов в { $path }
   *[other] Экспортирован { $count } шаблона в { $path }
}
develop-error-templates-export = Не удалось экспортировать шаблоны слоёв: { $technical-details }
# { $name } is the raw template name.
develop-status-adding-template = Добавление «{ $name }»…
# { $name } is the raw template name; { $count } is the numeric photo count.
develop-status-adding-template-to = Добавление «{ $name }» к { $count ->
    [one] { $count } фотографии
    [few] { $count } фотографиям
    [many] { $count } фотографиям
   *[other] { $count } фотографии
}…
develop-error-add-layers = Не удалось добавить слои: { $technical-details }
# { $changed }, { $check }, and { $failed } are numeric; { $check-kind } and
# { $failed-kind } are stable select keys ("zero"/"nonzero").
develop-status-templates-added = Слои добавлены к { $changed ->
    [one] { $changed } фотографии
    [few] { $changed } фотографиям
    [many] { $changed } фотографиям
   *[other] { $changed } фотографии
}{ $check-kind ->
    [zero] { "" }
   *[nonzero] { ". " }Проверьте маски { $check ->
        [one] { $check } фотографии
        [few] { $check } фотографий
        [many] { $check } фотографий
       *[other] { $check } фотографии
    } в Проявке, отмеченные ⚠
}{ $failed-kind ->
    [zero] { "" }
   *[nonzero] { ". " }С ошибкой: { $failed ->
        [one] { $failed } фотография
        [few] { $failed } фотографии
        [many] { $failed } фотографий
       *[other] { $failed } фотографии
    }
}
# The app-supplied filter name of the native template file dialogs. The default
# filename payloads stay unchanged raw values.
develop-template-file-filter = Шаблоны слоёв
develop-save-template-title = Сохранить слои как шаблон
develop-template-name-hint = Имя, например «Портрет»
# { $count } is the raw numeric number of selected layers.
develop-template-only-selected = Только выбранные ({ $count })
# { $count } is the raw numeric number of all layers.
develop-template-whole-stack = Вся стопка ({ $count })
develop-template-masks-note = Маски тоже сохраняются. Объекты, люди и небо ищутся снова на каждой фотографии.
develop-template-replace-warning = Это заменяет шаблон с тем же именем

# The lens panel. Lens names, camera names, and diagnostics are raw values and
# stay verbatim. Unit suffixes (" mm", "f/…") and the numeric slider formats
# stay raw, like the other Develop units. The *-kind arguments are stable
# select keys, so each text is one complete message whose branches a
# translation can reword.
develop-lens-correct = Исправить объектив
develop-lens-correct-hint = Выключите для сравнения. Настройки сохраняются.
develop-lens-profile-title = Профиль
develop-lens-manual-title = Вручную
develop-lens-reset = Сбросить
develop-lens-fringes-title = Каймы на ярких краях
develop-lens-zoom-hint = Увеличьте до 100%, чтобы оценить.
develop-lens-applies-hint = Применяется ко всей фотографии, перед всеми слоями.
# Slider labels shared by the manual group and the profile amounts.
develop-lens-distortion = Искажение
develop-lens-corners = Углы
develop-lens-red-cyan = Красный / Голубой
develop-lens-blue-yellow = Синий / Жёлтый
develop-lens-purple = Фиолетовый
develop-lens-green = Зелёный
develop-lens-use-profile = Использовать профиль объектива
develop-lens-use-profile-hint = Из Lensfun, импортированного XML-профиля или самой фотографии
develop-lens-choose = Выбрать объектив…
# The hover text of the Import… button (develop-action-import).
develop-lens-import-hint = Импортировать XML- или XML.GZ-профили объектива Lensfun
develop-lens-source-database = База данных
develop-lens-source-database-hint = Из Lensfun или из импортированного вами профиля
develop-lens-source-embedded = Из фотографии
# Also the weak text below an embedded profile; same words, one message.
develop-lens-source-embedded-hint = Сохранено в фотографии камерой
# { $name } is the raw detected lens name.
develop-lens-found = Найден: { $name }
develop-lens-photo-contains-profile = Фотография содержит профиль.
# { $stored-kind } is "known" with the raw stored lens name in { $lens }, or
# "unknown" without one.
develop-lens-not-found = { $stored-kind ->
    [known] Точно не найден для: { $lens }
   *[unknown] Фотография не содержит имени объектива.
}
develop-lens-finished-photo-hint = Многие камеры уже исправляют готовые фотографии. Сначала проверьте прямые линии.
develop-lens-search-hint = Поиск, например: 24-70 2.8
# { $source } is a stable select key ("imported"/"lensfun"); { $name } is the
# raw lens name, shown verbatim by both branches.
develop-lens-choice-name = { $source ->
    [imported] { $name } (импортирован)
   *[lensfun] { $name }
}
# { $found-kind } is a stable select key ("none"/"some"/"capped"); { $count }
# and { $shown } are numeric.
develop-lens-search-count = { $found-kind ->
    [none] Объектив не найден
    [some] Найдено: { $count }
   *[capped] Показано { $shown } из { $count }
}
develop-lens-focal-length-hint = Фокусное расстояние
develop-lens-aperture-hint = Диафрагма. Нужна для исправления тёмных углов
# { $profile-kind } is a stable select key ("embedded"/"database").
develop-lens-amount-missing-hint = { $profile-kind ->
    [embedded] Фотография этого не содержит или не в известной форме
   *[database] Не измерено для этого объектива
}
develop-lens-remove-fringes = Убрать цветные каймы
develop-error-lens-correction = Эта коррекция объектива не может быть использована: { $technical-details }
develop-status-lens-profile-unusable = Этот профиль объектива нельзя использовать для данной фотографии
develop-error-lens-profiles-import = Не удалось импортировать профили объектива: { $technical-details }
# The app-supplied filter name of the native lens-profile file dialog.
develop-lens-file-filter = XML-профили Lensfun
develop-status-lens-profile-already-imported = Этот файл профиля объектива уже импортирован
# The structured import report. { $added } and { $more } are numeric;
# { $renamed-shape } is a stable select key ("none"/"one"/"two"/"three"/
# "more") that selects how many raw old/new name pairs the message shows, so
# no renamed list is flattened into an English string. The string literals
# keep the exact spaces and punctuation of the previous status.
develop-status-lens-profiles-imported = { $added ->
    [one] Импортирована { $added } запись профиля объектива
    [few] Импортировано { $added } записи профиля объектива
    [many] Импортировано { $added } записей профиля объектива
   *[other] Импортировано { $added } записи профиля объектива
}{ $renamed-shape ->
    [none] { "" }
    [one] { "; переименовано " }«{ $old-1 }» → «{ $new-1 }»
    [two] { "; переименовано " }«{ $old-1 }» → «{ $new-1 }», «{ $old-2 }» → «{ $new-2 }»
    [three] { "; переименовано " }«{ $old-1 }» → «{ $new-1 }», «{ $old-2 }» → «{ $new-2 }», «{ $old-3 }» → «{ $new-3 }»
   *[more] { "; переименовано " }«{ $old-1 }» → «{ $new-1 }», «{ $old-2 }» → «{ $new-2 }», «{ $old-3 }» → «{ $new-3 }» и ещё { $more }
}

# The look panel. Look and profile names, camera names, and diagnostics are
# raw values and stay verbatim. Camera-profile presentation reuses the shared
# develop-profile-* messages through develop::profile_text.
develop-look-profile-label = Профиль камеры
develop-look-profile-label-hint = Как свет, измеренный камерой, становится цветами
# The raw file diagnostic is identified as technical details.
develop-look-profile-not-used = ⚠ Профиль не используется: { $technical-details }
# { $camera } is the raw camera name.
develop-look-default-for-camera = Использовать для новых фотографий с { $camera }
# { $group } is a stable select key ("color"/"film"/"cinema"/"black-white"/
# "imported") of the look group, never the translated label.
develop-look-group = { $group ->
    [color] Цвет
    [film] Плёнка
    [cinema] Кино
    [black-white] Ч/Б
   *[imported] Импортированные
}
develop-look-empty-hint = Импортируйте цветовые таблицы (.cube), чтобы использовать их здесь.
# The hover text of the Import… button (develop-action-import).
develop-look-import-button-hint = Цветовые таблицы (.cube) и профили камеры (.dcp)
# { $name } is the raw look name; the raw file diagnostic is identified as
# technical details.
develop-look-not-used = ⚠ «{ $name }» не используется: { $technical-details }
develop-look-amount = Количество
# The display name of the tile that stands for the photo without a look. The
# functional name of that synthetic look stays unchanged.
develop-look-none = Нет
# { $look-kind } is "none" or "some" with the raw look name in { $name }.
develop-look-section-title = { $look-kind ->
    [none] Стили
   *[some] Стили: { $name }
}
develop-look-remove-from-list = Убрать из списка
# { $name } is the raw shown name of the imported file. This text came from a
# Rust line-continuation literal; the whitespace is byte-identical.
develop-look-remove-hint = Убрать «{ $name }» из списка. Фотографии, которые его используют, остаются как есть, и вы можете импортировать его снова
develop-error-look-previews = Не удалось показать стили: { $technical-details }
develop-error-look-list-store = Не удалось сохранить список стилей: { $technical-details }
develop-error-look-import = Не удалось импортировать стиль: { $technical-details }
# The structured import status. { $kind } is a stable select key
# ("look"/"profile-camera"/"profile"); { $name } and { $camera } are raw
# values shown verbatim by the branches that use them.
develop-status-look-imported = { $kind ->
    [look] Импортирован стиль «{ $name }»
    [profile-camera] Импортирован профиль «{ $name }» для { $camera }
   *[profile] Импортирован профиль «{ $name }»
}
# The app-supplied filter name of the native look file dialog.
develop-look-file-filter = Стили и профили камеры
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
develop-layers-add-menu = + Слой
develop-layers-add-question = Какую область он должен изменять?
develop-layers-whole-photo = Вся фотография
develop-layers-add-menu-hint = Добавить слой со всеми настройками для всей фотографии или её части
develop-layers-action-group = Группировать
develop-layers-action-duplicate = Дублировать
develop-layers-action-ungroup = Разгруппировать
develop-layers-save-as-template = Сохранить как шаблон…
# The toolbar button hints, combined with their shortcut by shortcut-hint.
develop-layers-group-hint = Сгруппировать выбранные слои
develop-layers-duplicate-hint = Дублировать выбранные слои
develop-layers-delete-hint = Удалить выбранные слои
develop-layers-select-first-hint = Сначала выберите слой
develop-layers-nodes-toggle = Узлы
develop-layers-nodes-toggle-hint = Показать слои и маски как связанные узлы, чтобы перемещать маски между слоями
# Also the hover text of the background node in the node view.
develop-layers-background-hint = Настроить всю фотографию
# Also the plain hover text of the eye button in the node view.
develop-layers-show-hide = Показать или скрыть
# { $collapsed-kind } is a stable select key ("collapsed"/"expanded").
develop-layers-group-visibility-hint = { $collapsed-kind ->
    [collapsed] Показать слои в этой группе
   *[expanded] Скрыть слои в этой группе
}
develop-layers-color-tag-hint = Изменить цвет
develop-layers-move-down-hint = Переместить вниз
develop-layers-move-up-hint = Переместить вверх
# { $modifiers } is the raw formatted command modifier of the platform. The
# newline is byte-identical to the previous literal.
develop-layers-name-hint = Двойной щелчок для переименования, правый щелчок для другого.{ "\u000A" }{ $modifiers }+щелчок и Shift+щелчок выбирают несколько слоёв.
develop-layers-opacity = Непрозрачность
develop-layers-blend-mode = Режим наложения
# { $count } is the numeric number of layers in the group.
develop-layers-group-count = Группа с { $count ->
    [one] { $count } слоем
    [few] { $count } слоями
    [many] { $count } слоями
   *[other] { $count } слоем
}
develop-layers-add-for = Добавить слой для

# The mask section, the mask shape settings, and the brush settings.
develop-layers-add-area-menu = + Область
develop-layers-add-area-hint = Добавить область к маске этого слоя
develop-layers-show-mask = Показать маску
develop-layers-show-mask-hint = Закрасить замаскированную область красным. Слои без изменений всегда показывают её
develop-layers-whole-photo-mask-note = Слой изменяет всю фотографию.
develop-layers-edit-mask-hint = Изменить эту маску
develop-layers-remove-hint = Убрать
develop-layers-feather = Растушёвка
develop-layers-edge-smoothness = Гладкость краёв
develop-layers-edge-smoothness-hint = Игнорировать шум и мелкую текстуру в диапазонах яркости и цвета
develop-layers-density = Плотность
develop-layers-invert = Инвертировать
develop-layers-linear-gradient-note = Перетащите маркеры на фотографии. Полный эффект начинается с зелёного.
develop-layers-radial-gradient-note = Перетащите маркеры на фотографии: зелёный двигает, красный меняет размер, синий вращает.
develop-layers-brush-paint = Рисовать
develop-layers-brush-paint-hint = Добавить к маске
develop-layers-brush-erase = Стирать
develop-layers-brush-erase-hint = Убрать из маски (или держите Alt при рисовании)
develop-layers-brush-clear = Очистить
develop-layers-darkest = Самый тёмный
develop-layers-brightest = Самый светлый
# Also the smoothness slider of the color range in the area tools.
develop-layers-smoothness = Гладкость
# Also the pick label of the color range in the area tools.
develop-layers-pick-from-photo = Выбрать из фотографии
develop-layers-pick-luminance-hint = Нажмите на фотографию, чтобы выбрать её яркость там
# This text came from a Rust line-continuation literal; the whitespace is
# byte-identical to the previous text.
develop-layers-subject-note = Выбрано по цвету. Если чего-то не хватает, нарисуйте другую рамку инструментом «Объект» или закрасьте кистью.
# Also the weak note of the people mask in the people tool.
develop-layers-sky-note = Если чего-то не хватает или слишком много, добавьте кисть.
develop-layers-brush-size = Размер
develop-layers-brush-hardness = Жёсткость
develop-layers-brush-strength = Сила
develop-layers-pen-pressure = Нажим пера
develop-layers-brush-note = Перетаскивайте по фотографии, чтобы рисовать. [ и ] меняют размер.

# The area tools: the color range and the canvas note of the active tool.
develop-areas-remove-color-hint = Нажмите, чтобы убрать
develop-areas-pick-color-hint = Нажмите на цвет на фотографии. Shift+щелчок добавляет другой цвет
develop-areas-tolerance = Допуск
# { $note } is a stable select key of the canvas note.
develop-canvas-note = { $note ->
    [camera-jpeg] JPEG камеры
    [before] До
    [guides] Рисуйте линии вдоль краёв, которые должны быть вертикальными или горизонтальными
    [repair] Нажмите на пятно или красный глаз или закрасьте его
    [brush-dodge] Рисуйте, чтобы осветлить. Alt отменяет
    [brush-burn] Рисуйте, чтобы затемнить. Alt отменяет
    [brush] Рисуйте. Alt стирает
    [linear] Перетащите от полного эффекта до его конца
    [radial] Перетащите от центра к краю
    [luminance] Нажмите на яркость, чтобы выбрать
    [range-color] Нажмите на цвет, чтобы выбрать. Shift+щелчок добавляет другой цвет
    [hue] Нажмите на цвет или выберите его в цветовом круге
    [subject] Обведите рамкой весь объект
    [mixer-color] Нажмите на цвет, чтобы изменить
    [grey] Нажмите на что-то, что должно быть серым
   *[color-chart] Переместите углы к углам 24 цветовых полей
}

# The people tool and the retouch menu. The part and retouch names that are
# stored as layer names stay raw through parts_name and Retouch::name; these
# selects are the display mapping with stable keys.
# { $part } is a stable select key of a person part.
develop-person-part-name = { $part ->
    [person] Весь человек
    [head] Голова
    [hair] Волосы
    [clothes] Одежда
    [face-skin] Кожа лица
    [body-skin] Кожа тела
    [eyes] Глаза
    [irises] Радужки
    [eyebrows] Брови
    [lips] Губы
   *[teeth] Зубы
}
# { $part } is a stable select key of a person part.
develop-person-part-hint = { $part ->
    [person] С одеждой и тем, что они держат
    [head] Волосы, лицо, головные уборы и очки, без шеи
    [hair] Также бороды, если они длинные
    [clothes] Всё, что они носят
    [face-skin] Без глаз, бровей и рта, например чтобы разгладить
    [body-skin] Шея, руки, кисти и ноги
    [eyes] Всё между веками обоих глаз
    [irises] Цветная часть обоих глаз с зрачками
    [eyebrows] Обе брови
    [lips] Без внутренней части рта
   *[teeth] Внутренняя часть открытого рта
}
# Also the "People" menu button of the layers panel.
develop-people-name = Люди
develop-people-retouch-label = Ретушь
develop-people-remove-blemishes = Убрать несовершенства
develop-people-remove-blemishes-hint = Исправляет прыщи и маленькие пятна на лицах. Затем вы можете изменить каждое исправление
develop-people-remove-red-eyes = Убрать красные глаза
develop-people-remove-red-eyes-hint = Делает тёмными зрачки, покрасневшие от вспышки
# { $retouch } is a stable select key. The English branches are
# byte-identical to Retouch::name, which stays the stored layer name.
develop-retouch-name = { $retouch ->
    [smooth-skin] Гладкая кожа
    [brighten-eyes] Осветлить глаза
   *[whiten-teeth] Отбелить зубы
}
# { $retouch } is a stable select key, shared with develop-retouch-name. The
# smooth-skin text came from a Rust line-continuation literal; the whitespace
# is byte-identical.
develop-retouch-hint = { $retouch ->
    [smooth-skin] Добавить слой, который делает кожу ровнее и сохраняет её поры. Измените его на вкладке «Детали»
    [brighten-eyes] Добавить слой, который делает все глаза светлее и чётче
   *[whiten-teeth] Добавить слой, который делает зубы светлее и менее жёлтыми
}
develop-people-choose = Выбрать людей…
develop-people-choose-hint = Найти людей на этой фотографии снова, чтобы выбрать только некоторых из них
develop-people-everyone = Все
develop-people-everyone-hint = Выбрать эти части у всех людей
develop-people-person-hint = Выбрать только этого человека. Нажимайте на других, чтобы добавить их
# { $number } is the numeric 1-based index of the portrait.
develop-people-person-number = Человек { $number }

# The node view. The window title is display-only; the window keeps the
# stable identity salt "Nodes" in node_view.rs.
develop-nodes-title = Узлы
develop-nodes-photo = Фото
develop-nodes-look = Стиль
develop-nodes-result = Результат
develop-nodes-mask = Маска
develop-nodes-drag-layer-hint = Перетащите на другой слой, чтобы изменить порядок
develop-nodes-drag-mask-hint = Перетащите на другой слой, чтобы использовать её там. Если у того есть маска, они обменяются
# The node summary wrappers take each part as a complete message or raw value
# in a named argument, so translations reorder the parts instead of
# assembling fragments; a single part needs no wrapper.
develop-nodes-summary-two = { $first } · { $second }
develop-nodes-summary-three = { $first } · { $second } · { $third }
# { $count } is the numeric number of layers in the group.
develop-nodes-layer-count = { $count ->
    [one] { $count } слой
    [few] { $count } слоя
    [many] { $count } слоёв
   *[other] { $count } слоя
}
develop-nodes-mask-empty = Пусто
# { $shape } is the display name of the first mask component, formatted as a
# complete message; { $count } is the numeric number of the other ones.
develop-nodes-mask-summary = { $shape } + { $count }

# Shared selects of the layers and mask UI. The English branches are
# byte-identical to the previous Debug and literal texts.
# { $mode } is a stable select key of a blend mode.
develop-blend-mode-name = { $mode ->
    [normal] Обычные
    [multiply] Умножение
    [screen] Экран
    [overlay] Перекрытие
    [soft-light] Мягкий свет
    [hard-light] Жёсткий свет
    [color] Цветность
    [luminosity] Светимость
    [hue] Тон
    [saturation] Насыщенность
    [difference] Разница
    [lighter-color] Замена светлым
   *[darker-color] Замена тёмным
}
# { $combine } is a stable select key of a mask combine mode.
develop-mask-combine-name = { $combine ->
    [add] Добавить
    [subtract] Вычесть
   *[intersect] Пересечь
}
# { $shape } is a stable select key of a mask shape or area tool; { $parts }
# is the display name of the people parts, formatted as a complete message
# and used only by the people branch. The English branches are byte-identical
# to shape_name, which stays the stored functional name.
develop-mask-shape-name = { $shape ->
    [linear-gradient] Линейный градиент
    [radial-gradient] Радиальный градиент
    [brightness-range] Диапазон яркости
    [color-range] Цветовой диапазон
    [color-wheel] Цветовой круг
    [brush] Кисть
    [subject] Объект
    [people] { $parts }
    [sky] Небо
    [ai-subject] Объект ИИ
   *[ai-sky] Небо ИИ
}

# Statuses of the layers, areas, people, and nodes. Counts are numeric
# arguments with plurals or stable select keys; names are raw values.
# { $count } is the numeric number of deleted layers.
develop-status-layers-deleted = { $count ->
    [one] Удалён { $count } слой
    [few] Удалено { $count } слоя
    [many] Удалено { $count } слоёв
   *[other] Удалён { $count } слоя
}
# { $count } is the numeric number of duplicated layers.
develop-status-layers-duplicated = { $count ->
    [one] Дублирован { $count } слой
    [few] Дублировано { $count } слоя
    [many] Дублировано { $count } слоёв
   *[other] Дублирован { $count } слоя
}
# { $count } is the numeric number of grouped layers.
develop-status-layers-grouped = { $count ->
    [one] Сгруппирован { $count } слой
    [few] Сгруппировано { $count } слоя
    [many] Сгруппировано { $count } слоёв
   *[other] Сгруппирован { $count } слоя
}
develop-status-group-dissolved = Группа расформирована
# { $name } is the raw name of the added layer.
develop-status-layer-added = Добавлен слой: { $name }
develop-status-looking-for-subject = Поиск объекта…
develop-status-subject-selected = Объект выбран. Улучшите его дополнительными рамками или кистью
develop-status-looking-for-sky = Поиск неба…
develop-status-sky-selected = Небо выбрано. Улучшите его кистью
# Also the label while the people mask searches in the people tool.
develop-status-looking-for-people = Поиск людей…
# { $found-kind } is a stable select key ("none"/"one"/"many"); { $count } is
# the numeric number of faces and is used only by the many branch.
develop-status-faces-found = { $found-kind ->
    [none] Лица не найдены
    [one] Найдено одно лицо
   *[many] Найдено лиц: { $count }
}
develop-status-no-face-found = Лицо не найдено. Проверьте, выбрано ли нужное
# { $name } is the raw stored name of the selected parts.
develop-status-parts-selected = Выбрано: { $name }. Выберите больше частей справа
# { $moved-kind } is a stable select key ("exchanged"/"moved").
develop-status-mask-moved = { $moved-kind ->
    [exchanged] Маски обоих слоёв обменяны
   *[moved] Маска перемещена на другой слой
}

# Errors of the layers, areas, people, and nodes. Structured service and task
# errors map at the app boundary; unmapped diagnostics stay raw technical
# details after the colon, byte-identical to the old contexts.
develop-error-layers-delete = Не удалось удалить слои: { $technical-details }
develop-error-layers-duplicate = Не удалось дублировать слои: { $technical-details }
develop-error-layers-toggle = Не удалось переключить слои: { $technical-details }
develop-error-layers-group = Не удалось сгруппировать слои: { $technical-details }
develop-error-layers-ungroup = Не удалось разгруппировать: { $technical-details }
# Shared by the layers panel and the node view.
develop-error-layer-toggle = Не удалось переключить слой: { $technical-details }
# Shared by the layers panel and the node view.
develop-error-layer-move = Не удалось переместить слой: { $technical-details }
develop-error-layer-color-tag = Не удалось задать цветовую метку: { $technical-details }
develop-error-layer-thumbnail = Не удалось отрисовать миниатюру слоя: { $technical-details }
develop-error-layer-rename = Не удалось переименовать слой: { $technical-details }
develop-error-layer-opacity = Не удалось задать непрозрачность: { $technical-details }
develop-error-layer-blend-mode = Не удалось задать режим наложения: { $technical-details }
develop-error-layer-adjustments = Не удалось изменить настройки: { $technical-details }
develop-error-mask-combine = Не удалось задать режим объединения: { $technical-details }
develop-error-mask-remove = Не удалось убрать маску: { $technical-details }
develop-error-mask-feather = Не удалось задать растушёвку: { $technical-details }
develop-error-mask-edge-smoothness = Не удалось задать гладкость краёв: { $technical-details }
develop-error-mask-density = Не удалось задать плотность: { $technical-details }
develop-error-mask-invert = Не удалось инвертировать маску: { $technical-details }
# Shared by the layers panel, the area tools, and the people tool.
develop-error-mask-change = Не удалось изменить маску: { $technical-details }
develop-error-mask-clear-strokes = Не удалось очистить штрихи: { $technical-details }
develop-error-mask-add = Не удалось добавить маску: { $technical-details }
develop-error-layer-add = Не удалось добавить слой: { $technical-details }
develop-error-range-color-pick = Не удалось выбрать цвет диапазона: { $technical-details }
# Shared by the area tools and the people tool.
develop-error-nothing-selected = Ничего не выбрано: { $technical-details }
develop-error-nothing-changed = Ничего не изменилось: { $technical-details }
develop-error-mask-move = Не удалось переместить маску: { $technical-details }
# The crop tool. Fixed ratio names are raw numeric readouts in Rust
# ("{long} : {short}"), so only the worded ones are catalog messages.
develop-crop-ratio-label = Пропорции
develop-crop-ratio-free = Свободные
develop-crop-ratio-original = Оригинал
develop-crop-swap = Поменять
develop-crop-swap-hint = Поменять ширину и высоту
develop-crop-straighten = Выпрямить
develop-crop-perspective-vertical = Вертикально
develop-crop-perspective-horizontal = Горизонтально
# The turn buttons keep their icons in the catalog message, so Rust does not
# assemble the icon and the word from fragments.
develop-crop-turn-left = ⟲ Влево
develop-crop-turn-left-hint = Повернуть на 90° против часовой стрелки
develop-crop-turn-right = ⟳ Вправо
develop-crop-turn-right-hint = Повернуть на 90° по часовой стрелке
develop-crop-flip = Отразить
develop-crop-flip-hint = Поменять лево и право
develop-crop-reset = Сбросить
develop-crop-reset-hint = Показать всю фотографию, как она была снята
# Shared by the crop and the repair tool.
develop-done = Готово
develop-crop-done-hint = Закрыть инструмент кадрирования (Enter)
develop-crop-straighten-by-lines = Выпрямить по линиям
# { $upright } is a stable select key ("level"/"vertical"/"full"). The hints
# are complete messages: the previous ", by lines that are found in it" suffix
# is part of each branch, not assembled in Rust.
develop-crop-upright-name = { $upright ->
    [level] Уровень
    [vertical] Вертикаль
   *[full] Полное
}
develop-crop-upright-hint = { $upright ->
    [level] Только повернуть фотографию по найденным в ней линиям
    [vertical] Сделать стены и другие вертикальные линии параллельными по найденным в ней линиям
   *[full] Сделать вертикальные и горизонтальные линии параллельными по найденным в ней линиям
}
develop-crop-draw-lines = Рисовать линии
# The previous Rust line-continuation literal is byte-identical here.
develop-crop-draw-lines-hint = Рисуйте вдоль краёв, которые должны быть вертикальными или горизонтальными. Одна линия поворачивает фотографию. Две одного вида также исправляют перспективу
develop-crop-remove-lines = Убрать линии
develop-crop-remove-lines-hint = Фотография остаётся как есть
develop-status-crop-line-too-strong = Эта линия требует слишком сильной коррекции
develop-status-looking-for-lines = Поиск линий…
develop-status-photo-straightened = Фотография выпрямлена

# The repair tool.
develop-error-repairs-place = Не удалось разместить исправления: { $technical-details }
develop-error-repair-move = Не удалось переместить исправление: { $technical-details }
develop-error-repair-source-move = Не удалось переместить источник: { $technical-details }
develop-error-nothing-repaired = Ничего не исправлено: { $technical-details }
develop-error-repair-delete = Не удалось удалить исправление: { $technical-details }
develop-status-repair-deleted = Исправление удалено
develop-error-repair-change = Не удалось изменить исправление: { $technical-details }
# { $number } is the raw 1-based index of the selected repair, { $count } the
# raw total number of repairs.
develop-repair-selected = Исправление { $number } из { $count }
develop-repair-new = Новые исправления
# { $kind } is a stable select key ("heal"/"clone"/"red-eye").
develop-repair-kind-name = { $kind ->
    [heal] Восстановление
    [clone] Клонирование
   *[red-eye] Красные глаза
}
develop-repair-kind-hint = { $kind ->
    [heal] Использовать структуру другой части с цветом и яркостью вокруг пятна
    [clone] Скопировать другую часть как есть
   *[red-eye] Сделать красный зрачок тёмным. Всё остальное в круге остаётся
}
develop-repair-size = Размер
develop-repair-softness = Мягкость
develop-repair-other-source = Другой источник
develop-repair-other-source-hint = Использовать другую часть фотографии. Вы также можете перетащить белый круг
# Combined with its shortcut by shortcut-hint, like the toolbar hints.
develop-repair-delete-hint = Удалить это исправление
develop-repair-delete-all = Удалить все
develop-error-repairs-delete = Не удалось удалить исправления: { $technical-details }
# { $count } is the raw number of deleted repairs. The previous English used
# the plural for every count, also for one; that output stays byte-identical.
develop-status-repairs-deleted = Удалено исправлений: { $count }
develop-repair-note = Исправления изменяют фотографию ниже всех слоёв и настроек.

# The repair search.
develop-repair-search-dust = Пыль
develop-repair-search-sensitivity = Чувствительность
develop-repair-search-dust-hint = Исправляет маленькие тёмные пятна на гладких областях, например на небе
develop-repair-search-find-dust = Найти пыль
develop-repair-search-skin = Кожа
# The previous Rust line-continuation literal is byte-identical here.
develop-repair-search-blemishes-hint = Исправляет прыщи и маленькие пятна на лицах. Тёмные родинки остаются. Нажмите на круг, чтобы изменить или удалить исправление
develop-repair-search-find-blemishes = Найти несовершенства
develop-repair-search-eyes = Глаза
develop-repair-search-red-eyes-hint = Делает тёмными зрачки, покрасневшие от вспышки. Чтобы исправить один вручную, выберите «Красные глаза» выше и нажмите на него
develop-repair-search-find-red-eyes = Найти красные глаза
develop-repair-search-all = Все исправления
develop-repair-search-copy = Копировать
develop-repair-search-copy-hint = Для других фотографий с той же пылью. Чтобы вставить в несколько фотографий, выберите их в Библиотеке и щёлкните правой кнопкой по одной из них
develop-repair-search-paste = Вставить
develop-repair-search-paste-hint = Исправить те же места матрицы камеры на этой фотографии
develop-status-looking-for-dust = Поиск пыли…
develop-status-looking-for-blemishes = Поиск несовершенств…
develop-status-looking-for-red-eyes = Поиск красных глаз…
develop-status-pasting-repairs = Вставка исправлений…
develop-status-no-repairs-to-copy = Нечего копировать. Красные глаза на других фотографиях находятся в другом месте
# { $count } is the raw number of copied repairs.
develop-status-repairs-copied = { $count ->
    [one] Скопировано { $count } исправление
    [few] Скопировано { $count } исправления
    [many] Скопировано { $count } исправлений
   *[other] Скопировано { $count } исправления
}
develop-error-repairs-find = Не удалось найти исправления: { $technical-details }
# The search results are complete messages with raw numeric arguments, so a
# cached status renders again in another catalog. { $outside } is the raw
# number of found repairs without a source; the previous English used no noun
# for it, and that stays byte-identical.
develop-status-no-red-eyes-found = Красные глаза не найдены
develop-status-no-red-eyes-found-with-outside = Красные глаза не найдены. Не подошло к этой фотографии: { $outside }
develop-status-nothing-new-to-repair = Нечего нового исправлять
develop-status-nothing-new-to-repair-with-outside = Нечего нового исправлять. Не подошло к этой фотографии: { $outside }
develop-status-repairs-added = { $count ->
    [one] Добавлено { $count } исправление
    [few] Добавлено { $count } исправления
    [many] Добавлено { $count } исправлений
   *[other] Добавлено { $count } исправления
}
develop-status-repairs-added-with-outside = { $count ->
    [one] Добавлено { $count } исправление
    [few] Добавлено { $count } исправления
    [many] Добавлено { $count } исправлений
   *[other] Добавлено { $count } исправления
}. Не подошло к этой фотографии: { $outside }
# { $count } is the raw number of photos to repair.
develop-status-repairing-photos = { $count ->
    [one] Исправление { $count } фотографии…
    [few] Исправление { $count } фотографий…
    [many] Исправление { $count } фотографий…
   *[other] Исправление { $count } фотографии…
}
# Shared by pasting into the open photo and into library photos.
develop-error-repairs-paste = Не удалось вставить исправления: { $technical-details }
# The copy report for library photos. { $changed } is the raw number of
# changed photos, { $outside } of repairs without a source, { $failed } of
# failed photos. Each combination is a complete message; the previous English
# assembled them from fragments.
develop-status-repairs-pasted = { $changed ->
    [one] Исправлена { $changed } фотография
    [few] Исправлены { $changed } фотографии
    [many] Исправлено { $changed } фотографий
   *[other] Исправлена { $changed } фотографии
}
develop-status-repairs-pasted-with-outside = { $changed ->
    [one] Исправлена { $changed } фотография
    [few] Исправлены { $changed } фотографии
    [many] Исправлено { $changed } фотографий
   *[other] Исправлена { $changed } фотографии
}. Не подошло к фотографии исправлений: { $outside ->
    [one] { $outside } исправление
    [few] { $outside } исправления
    [many] { $outside } исправлений
   *[other] { $outside } исправления
}
develop-status-repairs-pasted-with-failed = { $changed ->
    [one] Исправлена { $changed } фотография
    [few] Исправлены { $changed } фотографии
    [many] Исправлено { $changed } фотографий
   *[other] Исправлена { $changed } фотографии
}. С ошибкой: { $failed ->
    [one] { $failed } фотография
    [few] { $failed } фотографии
    [many] { $failed } фотографий
   *[other] { $failed } фотографии
}
develop-status-repairs-pasted-with-outside-and-failed = { $changed ->
    [one] Исправлена { $changed } фотография
    [few] Исправлены { $changed } фотографии
    [many] Исправлено { $changed } фотографий
   *[other] Исправлена { $changed } фотографии
}. Не подошло к фотографии исправлений: { $outside ->
    [one] { $outside } исправление
    [few] { $outside } исправления
    [many] { $outside } исправлений
   *[other] { $outside } исправления
}. С ошибкой: { $failed ->
    [one] { $failed } фотография
    [few] { $failed } фотографии
    [many] { $failed } фотографий
   *[other] { $failed } фотографии
}
# The canvas and its zoom. { $kind } is a stable select key ("fit"/"scale");
# { $percent } is the raw numeric readout, formatted in Rust ("{:.0}") so it
# stays byte-identical; the catalog supplies the wording around it.
develop-canvas-zoom = { $kind ->
    [fit] По размеру { $percent }%
   *[scale] { $percent }%
}
develop-canvas-zoom-in-hint = Увеличить (колесо прокрутки)
develop-canvas-fit-hint = По размеру окна (двойной щелчок по фотографии)
develop-canvas-zoom-out-hint = Уменьшить (колесо прокрутки)
# The empty canvas reuses develop-no-photo-open for its label.
develop-canvas-choose-in-library = Выберите одну в библиотеке

# The focus mode. { $name } is the raw stored filename of the shown photo.
# The separator and wording come from the catalog, not from Rust fragments.
develop-focus-opening = { $name }  ·  Открытие…
# { $zoom } is the complete zoom message, formatted as a named argument.
develop-focus-zoom = { $name }  ·  { $zoom }
develop-focus-before = До
develop-focus-before-hint = Показать фотографию без правок
develop-focus-compare-hint = Слева без правок, справа с правками
# Combined with its shortcut by shortcut-hint, like the toolbar hints.
develop-focus-show-panels = Снова показать панели
# { $hint } is the complete shortcut hint, formatted as a named argument; the
# previous Rust concatenation appended " or Esc" to it.
develop-focus-exit = Выход
develop-focus-exit-hint = { $hint } или Esc

# The focus points.
develop-focus-points-name = Точки фокусировки
develop-focus-points-hint = Показать, где сфокусировалась камера
develop-focus-points-unavailable = Камера не сохранила точки фокусировки в этой фотографии

# The camera JPEG.
develop-camera-jpeg-name = JPEG камеры
develop-camera-jpeg-hint = Показать JPEG, созданный камерой, без ваших правок
develop-camera-jpeg-opening = Открытие JPEG…
develop-error-camera-jpeg-cannot-show = JPEG нельзя показать: { $technical-details }
develop-error-camera-jpeg-show = Не удалось показать JPEG: { $technical-details }

# The loupe. The "100%" corner label is a pure numeric readout and stays raw.
develop-loupe-hint = Перетащите, чтобы увидеть другую часть, или нажмите на фотографию
develop-error-loupe-update = Не удалось обновить вид 100%: { $technical-details }

# The filmstrip. All counts and dimensions are raw numbers.
develop-filmstrip-empty = Библиотека не показывает фотографий
# { $position } is the raw 1-based position, { $count } the raw number of photos.
develop-filmstrip-position = { $position } из { $count }
# { $name } is the raw filename, { $variant } the raw copy number.
develop-filmstrip-variant = { $name }, копия { $variant }
# { $cropped } is a stable select key ("cropped"/"neutral"); { $width } and
# { $height } are the raw pixel dimensions.
develop-filmstrip-size = { $cropped ->
    [cropped] { $width } × { $height }, кадрировано
   *[neutral] { $width } × { $height }
}

# The Develop tool bar. { $tool } is a stable select key of the button name.
# Names with their own messages reuse them: People (develop-people-name),
# Before (develop-focus-before), Compare (library-compare), Undo and Redo
# (library-undo, library-redo).
develop-tool-name = { $tool ->
    [cursor] Курсор
    [repair] Исправление
    [gray] Серый
    [brush] Кисть
    [linear] Линейный
    [radial] Радиальный
    [brightness] Яркость
    [color] Цвет
    [wheel] Круг
    [subject] Объект
    [dodge] Осветление
    [sky] Небо
   *[filmstrip] Плёнка
}
# Plain help messages, combined with their shortcut by shortcut-hint.
develop-tool-cursor-help = Выбирать слои и перетаскивать маркеры маски
develop-tool-repair-help = Убирать пыль, несовершенства и тонкие линии
develop-tool-grey-help = Нажмите на что-то, что должно быть нейтрально-серым, чтобы задать баланс белого
develop-tool-dodge-help = Осветление и затемнение: закрашивайте части фотографии светлее или темнее, понемногу
develop-tool-compare-hint = Разделённый вид: слева без правок, справа с правками. Перетащите разделитель
develop-tool-filmstrip-hint = Показать фотографии библиотеки снизу
develop-tool-export-hint = Добавить открытую фотографию в очередь экспорта
develop-tool-export-name = Экспорт
develop-tool-mask-name = Маска
develop-tool-people-select-label = Выбрать
# Help messages with the mask suffix. { $command } is the raw formatted COMMAND
# modifier; { $shortcut } is the raw formatted key of the action. The bound and
# unbound variants are separate complete messages, so no prelocalized fragment
# is passed into another sentence. The line break after the first line is part
# of the message, byte-identical to the previous Rust "\n".
develop-tool-brush-help = Рисуйте область, которую изменяет слой ({ $shortcut }).
    Добавляет к маске выбранного слоя. Если выбран фон, создаётся слой ({ $command }+Z убирает его).
develop-tool-brush-help-no-shortcut = Рисуйте область, которую изменяет слой.
    Добавляет к маске выбранного слоя. Если выбран фон, создаётся слой ({ $command }+Z убирает его).
develop-tool-linear-help = Перетащите по фотографии для градиента от одной стороны к другой.
    Добавляет к маске выбранного слоя. Если выбран фон, создаётся слой ({ $command }+Z убирает его).
develop-tool-radial-help = Перетащите по фотографии для круглого градиента.
    Добавляет к маске выбранного слоя. Если выбран фон, создаётся слой ({ $command }+Z убирает его).
develop-tool-brightness-help = Нажмите на фотографию, чтобы выбрать всё с такой яркостью.
    Добавляет к маске выбранного слоя. Если выбран фон, создаётся слой ({ $command }+Z убирает его).
develop-tool-color-help = Нажмите на фотографию, чтобы выбрать всё с таким цветом.
    Добавляет к маске выбранного слоя. Если выбран фон, создаётся слой ({ $command }+Z убирает его).
develop-tool-wheel-help = Выберите диапазон цветов в цветовом круге.
    Добавляет к маске выбранного слоя. Если выбран фон, создаётся слой ({ $command }+Z убирает его).
develop-tool-subject-help = Обведите рамкой что-нибудь, чтобы выбрать это.
    Добавляет к маске выбранного слоя. Если выбран фон, создаётся слой ({ $command }+Z убирает его).
develop-tool-sky-help = Выберите небо без его отражений.
    Добавляет к маске выбранного слоя. Если выбран фон, создаётся слой ({ $command }+Z убирает его).
develop-tool-people-help = Ретушируйте людей или выберите их волосы, кожу, глаза или другие части.
    Выбор добавляет к маске выбранного слоя. Если выбран фон, создаётся слой ({ $command }+Z убирает его).
develop-tool-mask-help = Закрасьте маску выбранного слоя красным ({ $shortcut }).
    Слои без изменений всегда показывают её.
develop-tool-mask-help-no-shortcut = Закрасьте маску выбранного слоя красным.
    Слои без изменений всегда показывают её.

# Print module. Product names, printer names, paper and photo size names,
# units, and symbolic glyphs are not translated.
print-no-photos = Выберите фотографии в Библиотеке или откройте одну в Проявке для печати.
print-photos-not-loaded = Не удалось загрузить выбранные фотографии.
print-photos-to-print = Фотографии для печати:
print-photo-number = Фотография { $number }
print-save-as-pdf = Сохранить как PDF…
print-print = Печать
print-presets-title = Пресеты
print-my-presets = Мои пресеты
print-save-as-preset = Сохранить как пресет…
print-save-as-preset-hint = Сохранить текущие настройки, чтобы использовать их снова
# { $name } is the raw preset name.
status-print-preset-deleted = Пресет печати «{ $name }» удалён
error-print-presets-save = Не удалось сохранить пресеты: { $technical-details }
status-print-preset-saved = Пресет печати «{ $name }» сохранён
print-preset-new-name = Новое имя для «{ $name }»
print-preset-name-label = Имя пресета
print-preset-name-taken = Другой пресет имеет это имя
status-print-preset-renamed = Пресет печати переименован в «{ $name }»
print-printer = Принтер
print-no-printers = Принтеры не найдены. Вместо этого сохраните как PDF.
print-choose-printer = Выберите принтер
print-printer-default = { $name } (по умолчанию)
print-copies = Копии:
print-layout = Макет
print-template = Шаблон
print-layout-template = { $template ->
    [single-image] Одно изображение
    [contact-sheet] Контактный лист
   *[picture-package] Пакет изображений
}
print-rotate-to-fit = Повернуть для заполнения
print-alignment = Выравнивание
print-alignment-value = { $alignment ->
   *[center] По центру
    [top-left] Сверху слева
}
# Widget prefixes keep their trailing space inside a string literal.
print-rows-prefix = { "Строки: " }
print-columns-prefix = { "Столбцы: " }
print-spacing-prefix = { "Интервал: " }
print-cells = Ячейки:
print-cell-size = { $width }×{ $height } мм
print-add-cell = + Добавить ячейку
print-page = Страница
print-paper = Бумага
print-paper-custom = Другая
print-orientation = Ориентация
print-orientation-value = { $orientation ->
   *[portrait] Книжная
    [landscape] Альбомная
}
print-margins = Поля (мм):
print-margin-side = { $side ->
    [top] { "В " }
    [right] { "П " }
    [bottom] { "Н " }
   *[left] { "Л " }
}
print-output = Вывод
print-dpi-prefix = { "DPI: " }
print-sharpening = Резкость
print-sharpening-value = { $preset ->
    [none] Нет
    [print-glossy] Печать глянцевая
    [print-matte] Печать матовая
   *[screen] Экран
}
print-sharpening-amount = Количество
print-nothing-to-preview = Нечего показать в предпросмотре.
print-page-of = Страница { $current } из { $total }
print-guides = Направляющие
print-choose-printer-first = Сначала выберите принтер.
print-printer-gone = Принтер пропал. Выберите другой.
print-file-filter-pdf = PDF
print-preset-changed-label = { "* " }{ $name }
print-preset-update = Обновить текущими настройками
print-preset-rename-menu = Переименовать…
print-preset-changed-hint = Настройки с тех пор изменились. Нажмите, чтобы снова использовать пресет.
print-preset-apply-hint = Нажмите, чтобы применить этот пресет
# Export module. Format and color space names, paths, and units are not translated.
export-format-dng = DNG (копия оригинала)
export-format-unknown = Неизвестный
export-overwrite-policy = { $policy ->
   *[ask] Спросить
    [rename] Переименовать
    [skip] Пропустить
    [overwrite] Перезаписать
}
export-status-wait-finished = Дождитесь завершения текущего экспорта или остановите его
export-status-dropped = { $count ->
    [one] { $count } фотография от прежнего, ещё без файла: больше не в очереди
    [few] { $count } фотографии от прежнего, ещё без файла: больше не в очереди
    [many] { $count } фотографий от прежнего, ещё без файла: больше не в очереди
   *[other] { $count } фотографии от прежнего, ещё без файла: больше не в очереди
}
export-status-preset-missing = Пресет экспорта «{ $name }» проекта больше не существует
# { $filename } is raw. { $copy-kind } is zero or nonzero and gates the raw
# { $copy } variant number. { $project-kind } is same or different.
export-status-queued = { $filename }{ $copy-kind ->
    [zero] { "" }
   *[nonzero] , копия { $copy }
} добавлен в очередь экспорта: { $count ->
    [one] { $count } фотография
    [few] { $count } фотографии
    [many] { $count } фотографий
   *[other] { $count } фотографии
}{ $project-kind ->
    [same] { "" }
    [folder] . Папка и водяной знак определяются проектом первой фотографии
   *[different] . Водяной знак определяется проектом первой фотографии
}
export-status-queued-already = { $filename }{ $copy-kind ->
    [zero] { "" }
   *[nonzero] , копия { $copy }
} уже в очереди экспорта
export-status-left-over = { $count ->
    [one] Осталась { $count } фотография с последнего экспорта. Очистите очередь, чтобы экспортировать другие
    [few] Остались { $count } фотографии с последнего экспорта. Очистите очередь, чтобы экспортировать другие
    [many] Осталось { $count } фотографий с последнего экспорта. Очистите очередь, чтобы экспортировать другие
   *[other] Осталось { $count } фотографии с последнего экспорта. Очистите очередь, чтобы экспортировать другие
}
export-queue-header = { $count ->
    [one] В очереди { $count } фотография
    [few] В очереди { $count } фотографии
    [many] В очереди { $count } фотографий
   *[other] В очереди { $count } фотографии
}
export-queue-clear = Очистить
export-queue-empty = Нет фотографий в очереди. Выберите «Экспорт» в Проявке или Библиотеке.
export-queue-remove-hint = Убрать из очереди. Фотография остаётся в библиотеке
export-queue-photo-label-copy = { $filename }, копия { $number }
export-action-publish = Опубликовать…
export-action-export-and-publish = Экспортировать и опубликовать…
export-action-publish-hint = Сначала спрашивает галерею и что посетители могут делать
export-action-not-ready-hint = Сначала поставьте фотографии в очередь и выберите, куда сохранять
export-action-export = Экспорт
export-action-export-hint = Экспортировать фотографии из очереди
export-camera-jpeg = JPEG камеры для пар RAW+JPEG
export-camera-jpeg-publish-hint = Публикует JPEG, созданный камерой, без ваших правок
export-camera-jpeg-hint = Экспортирует JPEG, созданный камерой, без ваших правок, но со всеми настройками ниже. Другие фотографии экспортируются как обычно.
export-camera-jpeg-disabled-hint = Копии оригинала — всегда RAW-файл
export-watermark = Водяной знак
export-file = Файл
export-format = Формат
export-quality = Качество
export-lossless = Без потерь
export-lossless-hint = Сохраняет каждый пиксель как есть. Файлы намного больше
export-bit-depth = Глубина цвета
export-bit-depth-value = { $depth ->
    [bits-8] 8 бит
   *[bits-16] 16 бит
}
export-hdr-color-space-hint = Цветовое пространство: Rec. 2020, 10 бит
export-hdr-jpeg-hint = Файл также содержит обычную фотографию, поэтому выглядит правильно везде. Приложения и экраны с HDR показывают более яркие светлые участки (Ultra HDR, ISO 21496-1).
export-hdr-avif-hint = Файл содержит только более яркую фотографию (HDR10). Приложения без HDR могут показать её слишком тёмной или слишком яркой. JPEG-файлы выглядят правильно везде.
export-hdr = HDR: светлые участки ярче белого
export-hdr-disabled-hint = Сначала выберите цветовое пространство вместо своего профиля
export-color-space = Цветовое пространство
export-profile = Профиль…
export-profile-hint = Используйте ICC-файл для RGB или CMYK, например профиль вашей печатной лаборатории.
export-intent = Назначение
export-intent-hint = Что происходит с цветами, которые нельзя напечатать. Перцептивное сжимает все цвета, чтобы освободить для них место, а относительное колориметрическое только обрезает их. Профили без таблиц всегда делают второе.
export-status-cmyk-profile = Этот профиль для CMYK. Он работает с JPEG- и TIFF-файлами
error-export-profile = Профиль нельзя использовать: { $technical-details }
export-size = Размер
export-resize = Изменить размер
export-enlarge-hint = Фотографии меньше выбранного размера получают новые детали от сети на этом компьютере, до четырёхкратной ширины. С видеокартой это занимает секунды на каждую фотографию, без неё — минуты
export-enlarge-no-size = Выберите размер для увеличения фотографий
export-sharpen-for = Резкость для
export-sharpen-preset = { $preset ->
    [off] Выкл
    [screen] Экран
    [print-glossy] Печать глянцевая
   *[print-matte] Печать матовая
}
export-amount = Количество
export-metadata = Метаданные
export-metadata-copy-hint = Копия оригинала сохраняет все его метаданные, включая пользовательские поля и местоположение. Выбор метаданных экспорта не применяется.
error-export-metadata-fields = Не удалось перечислить поля пользовательских метаданных: { $technical-details }
export-metadata-include = Включать
export-metadata-choice = { $choice ->
   *[all] Все
    [none] Ничего
    [custom] Выборочно
}
export-metadata-camera = Камера, экспозиция и дата
export-metadata-location = Местоположение (GPS)
export-metadata-description = Заголовок и подпись
export-metadata-comments = Комментарии
export-metadata-copyright = Авторские права и автор
export-metadata-keywords = Ключевые слова
export-metadata-rating = Оценка и цветовая метка
export-metadata-edits = Правки Lumenark
export-metadata-edits-hint = Другие могли бы увидеть, как вы редактировали фотографию
export-metadata-custom-fields = Поля пользовательских метаданных
export-metadata-no-custom-fields = Пока нет пользовательских полей. Вы можете добавить их в Настройках на странице «Метаданные».
export-metadata-select-all = Выбрать все
export-metadata-select-none = Снять выделение
export-watermark-copy-hint = У копии оригинала нет водяного знака.
export-watermark-project-hint = У проекта этих фотографий есть свой водяной знак, который используется вместо этого.
export-save-to = Сохранить в
export-destination = { $destination ->
    [folder] Одна папка
    [library-folders] Папки как в Библиотеке
   *[originals] Рядом с оригиналами
}
export-destination-library-folders-hint = Каждая фотография попадает в папку, как её виртуальная, внутри выбранной папки. Фотография в нескольких виртуальных папках экспортируется один раз.
export-destination-originals-hint = Каждая фотография попадает в папку своего оригинала. Файлы там никогда не заменяются.
export-if-file-exists = Если файл существует
export-folder = Папка
export-choose-folder = Выбрать…
export-no-folder-chosen = Папка не выбрана
export-only-for-project = Только для этих фотографий, потому что у их проекта есть своя папка на диске.
# { $kind } is full, long-edge, width, height, or percent. { $pixels } and
# { $percent } are raw numbers; the unused one is 0.
export-resize-label = { $kind ->
    [full] Полное разрешение
    [long-edge] Длинная сторона { $pixels } px
    [width] Ширина { $pixels } px
    [height] Высота { $pixels } px
   *[percent] { $percent }% от размера
}
export-own-size-long-edge = Длинная сторона…
export-own-size-width = Ширина…
export-own-size-height = Высота…
export-own-size-percent = Процент…
export-resize-drag-hint-enlarged = Нажмите, чтобы ввести число, или перетащите. Меньшие фотографии увеличиваются с ИИ
export-resize-drag-hint-not-enlarged = Нажмите, чтобы ввести число, или перетащите. Меньшие фотографии не увеличиваются

# Export run: photo states, progress, summaries, and errors. Paths and stored
# failure reasons are raw data and are not translated.
export-state-waiting = Ожидание
export-state-not-exported = Не экспортировано
export-state-stopped-hint = Экспорт был остановлен
export-state-exporting = Экспорт…
export-state-exported = Экспортировано
export-state-skipped-hint = Файл существует: { $path }
export-state-skipped = Пропущено
export-state-failed = Ошибка
export-status-exported-file = Экспортировано: { $path }
export-status-skipped-file = Не экспортировано, файл существует: { $path }
# { $start } is stopped or finished. Each *-kind is zero or nonzero and gates
# its raw count argument.
export-status-summary = { $start ->
    [stopped] Экспорт остановлен
   *[finished] Экспорт завершён
}: экспортировано { $written }{ $skipped-kind ->
    [zero] { "" }
   *[nonzero] , пропущено { $skipped }
}{ $failed-kind ->
    [zero] { "" }
   *[nonzero] , с ошибкой { $failed }
}{ $remaining-kind ->
    [zero] { "" }
   *[nonzero] , не экспортировано { $remaining }
}
export-progress-photos = { $done } из { $total }
export-progress-enlarging = { $done } из { $total }, увеличение { $percent }%
error-export-failed = Экспорт не удался: { $technical-details }
error-export-folder-missing = Экспорт не удался: папка { $path } не найдена. Подключите её диск или выберите другую
export-status-exporting = { $count ->
    [one] Экспорт { $count } фотографии…
    [few] Экспорт { $count } фотографий…
    [many] Экспорт { $count } фотографий…
   *[other] Экспорт { $count } фотографии…
}
export-stopping = Остановка…
export-stop = Остановить экспорт
export-show = Показать
export-continue = Продолжить экспорт
export-continue-hint = Экспортировать остальные с теми же настройками и именами
export-left-to-export = { $count ->
    [one] Осталась { $count } фотография для экспорта
    [few] Остались { $count } фотографии для экспорта
    [many] Осталось { $count } фотографий для экспорта
   *[other] Осталось { $count } фотографии для экспорта
}
error-export-queue-save = Не удалось сохранить очередь экспорта: { $technical-details }
export-stopping-after-current = Остановка после текущей фотографии…
export-cancel-hint = Остановить после текущей фотографии или во время её увеличения. Уже экспортированные файлы остаются
export-retry-failed = Повторить неудачные: { $count }
export-retry-remaining = Экспортировать оставшиеся: { $count }
export-retry-hint = Пропускает готовые фотографии. Использует настройки выше
# Export presets. Preset names, watermark text, and folder paths are raw data.
export-preset-summary-camera-jpeg = JPEG для пар RAW+JPEG
export-preset-summary-enlarges = Меньшие фотографии увеличиваются с ИИ
export-preset-summary-watermark = Водяной знак: { $text }
export-preset-summary-destination = { $destination ->
    [folder] Сохранить в: Одна папка
    [library-folders] Сохранить в: Папки как в Библиотеке
   *[originals] Сохранить в: Рядом с оригиналами
}
export-preset-summary-folder = Папка: { $folder }
# Service-owned built-in Export presets use stable owner-side kinds. The raw
# persisted names and descriptions are not these display messages.
export-builtin-preset-name = { $preset ->
    [original] Оригинал
    [instagram] Instagram
    [web] Web
    [web-webp] Web (WebP)
    [print] Печать
    [print-jpeg] Печать (JPEG)
    [email] Эл. почта
   *[dng-archive] DNG (архив)
}
export-builtin-preset-description = { $preset ->
    [original] Полное разрешение, минимальное сжатие
    [instagram] JPEG 1080px, оптимизирован для соцсетей
    [web] JPEG 2048px для веб-галерей
    [web-webp] WebP 2048px для современных браузеров
    [print] TIFF 16 бит полного разрешения в Adobe RGB
    [print-jpeg] JPEG q95 полного разрешения в Adobe RGB
    [email] JPEG 1024px для отправки
   *[dng-archive] Копировать исходный RAW-файл как DNG
}
export-presets-title = Пресеты
export-my-presets = Мои пресеты
export-no-presets = Пока нет. Выберите настройки справа и сохраните их.
export-save-as-preset = Сохранить как пресет…
export-save-as-preset-hint = Сохранить настройки справа, чтобы использовать их снова
status-export-preset-deleted = Пресет экспорта «{ $name }» удалён
error-export-presets-save = Не удалось сохранить пресеты: { $technical-details }
status-export-preset-saved = Пресет экспорта «{ $name }» сохранён
export-preset-new-name = Новое имя для «{ $name }»
export-preset-name-label = Имя пресета
export-preset-destination-hover = { $destination ->
    [folder] Одна папка
    [library-folders] Папки как в Библиотеке
   *[originals] Рядом с оригиналами
}: { $folder }
export-preset-include-destination = Включать место сохранения
export-preset-name-taken = Другой пресет имеет это имя
status-export-preset-renamed = Пресет экспорта переименован в «{ $name }»
error-export-preset-rename = Не удалось переименовать пресет: { $technical-details }
export-preset-update = Обновить текущими настройками
export-preset-rename-menu = Переименовать…
export-preset-changed-label = { "* " }{ $name }
export-preset-changed-hint = Настройки с тех пор изменились. Нажмите, чтобы снова использовать пресет.

# Galleries and publishing. Gallery names, Hub addresses, links, dates, and
# watermark text are raw data and are not translated.
gallery-link-end = { $end ->
    [week] Через 7 дней
    [month] Через 30 дней
    [three-months] Через 90 дней
    [year] Через год
   *[date] В дату
}
gallery-visitors-may = Посетители могут
gallery-rights = { $rights ->
   *[view] Просматривать
    [comment] Комментировать
    [comment-and-rate] Комментировать и оценивать
}
gallery-rights-view-hint = Видеть фотографии. Никто не может их редактировать.
gallery-rights-comment-hint = Видеть фотографии и писать комментарии. Никто не может их редактировать.
gallery-rights-comment-and-rate-hint = Видеть фотографии, писать комментарии, ставить звёзды и цветовые метки. Никто не может их редактировать.
gallery-bring-back = Вернуть в Lumenark
gallery-bring-back-comments = Комментарии
gallery-bring-back-comments-disabled = Посетители не могут комментировать
gallery-bring-back-ratings = Звёзды и цвета
gallery-bring-back-ratings-disabled = Посетители не могут оценивать
gallery-link-ends = Ссылка заканчивается
# The order of year, month, and day must stay.
gallery-date-hint = YYYY-MM-DD
gallery-date-invalid = Введите день в будущем, например 2027-01-31
gallery-publish-heading = { $count ->
    [one] Опубликовать { $count } фотографию
    [few] Опубликовать { $count } фотографии
    [many] Опубликовать { $count } фотографий
   *[other] Опубликовать { $count } фотографии
}
gallery-watermark-value = «{ $text }»
gallery-watermark-none = Нет. Посетители могут скачивать изображения без него
gallery-publish = Опубликовать
gallery-publish-disabled-hint = Сначала введите имя и конец ссылки
gallery-section = Галерея
gallery-new-gallery = Новая галерея
gallery-name = Имя
gallery-name-hint = Его видят посетители
gallery-send-with = Отправлять с фотографиями
gallery-send-with-hint = Всё остальное остаётся на этом компьютере. Это нельзя изменить позже.
gallery-metadata-title = Заголовок
gallery-metadata-caption = Подпись
gallery-metadata-capture-time = Время съёмки
gallery-metadata-camera = Камера и экспозиция
gallery-metadata-copyright = Автор и авторские права
gallery-metadata-copyright-hint = Внутри изображений. Галерея его не показывает
gallery-metadata-location = Местоположение
gallery-metadata-location-hint = Посетители могут видеть, где были сняты фотографии
# { $rights } is a stable key: view, comment, or comment-and-rate. { $end } is
# the raw formatted end date.
gallery-existing-terms = Посетители могут: { $rights ->
    [view] просматривать
    [comment] комментировать
   *[comment-and-rate] комментировать и оценивать
}. Ссылка заканчивается { $end }.
gallery-existing-location-shown = Эта галерея показывает местоположение своих фотографий.
gallery-existing-location-not-shown = Эта галерея не показывает местоположение своих фотографий.
gallery-existing-photos-hint = Фотографии, которые уже в этой галерее, получают новое изображение и сохраняют комментарии. Заголовки и другие метаданные остаются как были опубликованы.
gallery-estimate-now = Вы можете продолжать работать, пока фотографии отправляются.
gallery-estimate-minutes = { $minutes ->
    [one] Это занимает около минуты, если у Hub обычный предел запросов. Вы можете продолжать работать и закрыть Lumenark. Оно продолжится при следующем запуске.
    [few] Это занимает около { $minutes } минут, если у Hub обычный предел запросов. Вы можете продолжать работать и закрыть Lumenark. Оно продолжится при следующем запуске.
    [many] Это занимает около { $minutes } минут, если у Hub обычный предел запросов. Вы можете продолжать работать и закрыть Lumenark. Оно продолжится при следующем запуске.
   *[other] Это занимает около { $minutes } минуты, если у Hub обычный предел запросов. Вы можете продолжать работать и закрыть Lumenark. Оно продолжится при следующем запуске.
}
gallery-export-to = Экспорт в
gallery-export-to-choice = { $choice ->
   *[files] Файлы
    [gallery] Галерея
    [both] Оба
}
gallery-show-galleries = Показать галереи
gallery-pictures = Изображения галереи
gallery-colors-hint = Цвета — sRGB. Оригиналы никогда не отправляются в галерею.
gallery-status-watermark-location = Водяной знак находится в модуле «Экспорт» справа
error-gallery-edits-save = Фотографии не были опубликованы, потому что правки нельзя сохранить: { $technical-details }
gallery-status-connect-hub = Сначала подключитесь к Lumenark Hub
error-gallery-publish = Фотографии не были опубликованы: { $technical-details }
status-gallery-added = { $count ->
    [one] { $count } фотография добавлена в галерею «{ $name }»
    [few] { $count } фотографии добавлены в галерею «{ $name }»
    [many] { $count } фотографий добавлено в галерею «{ $name }»
   *[other] { $count } фотографии добавлено в галерею «{ $name }»
}

# Gallery window. Dates and server addresses are raw data.
gallery-state-publishing = { $count ->
    [one] Публикация, осталась { $count } фотография
    [few] Публикация, осталось { $count } фотографии
    [many] Публикация, осталось { $count } фотографий
   *[other] Публикация, осталось { $count } фотографии
}
gallery-state-not-finished = Не завершено
gallery-state-ended = Ссылка была завершена
gallery-state-link-ended-on = Ссылка закончилась { $end }
gallery-state-link-works-until = Ссылка работает до { $end }
# { $photos } and { $feedback } are raw counts. { $rights } is a stable key:
# view, comment, or comment-and-rate. { $feedback-kind } is zero or nonzero.
gallery-row-summary = { $photos ->
    [one] { $photos } фотография
    [few] { $photos } фотографии
    [many] { $photos } фотографий
   *[other] { $photos } фотографии
} · Посетители могут: { $rights ->
    [view] просматривать
    [comment] комментировать
   *[comment-and-rate] комментировать и оценивать
}{ $feedback-kind ->
    [zero] { "" }
   *[nonzero] { " · " }{ $feedback ->
        [one] Один комментарий или оценка
       *[other] комментариев и оценок: { $feedback }
    }
}
gallery-copy-link = Копировать ссылку
gallery-open = Открыть
gallery-stop-publishing = Прекратить публикацию
gallery-continue = Продолжить
gallery-change-terms = Изменить…
gallery-change-terms-hint = Что посетители могут делать и когда заканчивается ссылка
gallery-change-terms-disabled-hint = Возможно, когда ссылка существует
gallery-end-link = Завершить ссылку…
gallery-give-up = Отказаться…
gallery-hide-photos = Скрыть фотографии
gallery-photos = Фотографии
gallery-retry-failed = Повторить неудачные: { $count }
gallery-retry-hint = Использует текущие правки
gallery-take-out = Вынуть…
gallery-take-out-disabled-hint = Сначала прекратите публикацию
gallery-status-ended = Галерея была завершена. Посетители больше не могут её открыть
error-gallery-store-change = Не удалось сохранить изменение галереи: { $technical-details }
gallery-window-title = Галереи
gallery-no-galleries = Пока нет галерей.
gallery-no-galleries-hint = Выберите «Галерея» в модуле «Экспорт», чтобы опубликовать фотографии.
gallery-on-server = На { $server }
gallery-other-computers = С других компьютеров
gallery-other-computers-hint = Их имена, ссылки и фотографии известны только там.
gallery-share-dates = Создана { $created }, заканчивается { $ends }
gallery-question-end-title = Завершить «{ $name }»?
gallery-question-end-body = Посетители больше не могут открыть галерею. Это нельзя отменить, но вы можете опубликовать фотографии снова с новой ссылкой.
gallery-question-end-accept = Завершить
gallery-question-end-share-title = Завершить эту ссылку?
gallery-question-end-share-body = Посетители больше не могут открыть галерею. Это нельзя отменить.
gallery-question-end-share-accept = Завершить ссылку
gallery-question-take-out-title = Вынуть эту фотографию из галереи?
gallery-question-take-out-body = Посетители больше её не видят. Фотография остаётся в вашей библиотеке.
gallery-question-take-out-accept = Вынуть
gallery-change-title = Изменить галерею

# Publishing notices, progress, and errors. Gallery names and Hub reasons are
# raw data.
publishing-notice-published = «{ $name }» опубликована
publishing-notice-not-finished = «{ $name }» не завершена
error-galleries-read = Не удалось прочитать галереи: { $technical-details }
error-gallery-read = Не удалось прочитать галерею: { $technical-details }
error-publishing-failed = Публикация не удалась: { $technical-details }
error-publishing-stop = Не удалось прекратить публикацию: { $technical-details }
error-publishing-pause-backup = Не удалось приостановить галереи резервной копии: { $technical-details }
publishing-stop-hint = Вы можете продолжить позже в разделе «Галереи» меню
publishing-progress = { $done } из { $total }
publishing-continues-in = Продолжится через { $seconds } с
publishing-publishing = Публикация
publishing-hide-message = Скрыть это сообщение
# Shared shell controls and Settings child pages in this increment.
action-reset = Сбросить
action-export = Экспорт…
action-import = Импорт…
# { $name } is the freshly rendered section title, not a cached fragment.
section-reset-hint = Отменить изменения в { $name }
settings-name-label = Имя

# Appearance and theme settings. Theme names, paths, and file values are raw data.
theme-title = Тема
theme-save-as = Сохранить как…
theme-save-as-hint = Сохранить текущий вид под именем
# { $name } is the raw built-in or user theme name.
theme-reset-hint = Вернуться к «{ $name }»
theme-update = Обновить
# { $name } is the raw built-in or user theme name.
theme-update-hint = Сохранить текущий вид в «{ $name }»
theme-rename = Переименовать…
theme-delete-hint = Текущий вид остаётся
theme-export-hint = Сохранить текущий вид как файл для другого компьютера
theme-import-hint = Добавить тему из файла и использовать её
theme-name-hint = Имя
theme-save-anyway = Всё равно сохранить
theme-name-disabled-hint = Выберите имя, которого нет у других тем
theme-faint-warning = ⚠ Некоторый текст слишком бледный для лёгкого чтения. См. список ниже.
# { $name } is the raw built-in or user theme name.
status-theme-saved = Тема «{ $name }» сохранена
# { $name } is the raw new theme name.
status-theme-renamed = Тема переименована в «{ $name }»
# { $name } is the raw deleted theme name.
status-theme-deleted = Тема «{ $name }» удалена
error-themes-save = Не удалось сохранить темы: { $technical-details }
# { $path } is the raw export destination.
status-theme-exported = Экспортировано в { $path }
error-theme-export = Не удалось экспортировать тему: { $technical-details }
error-theme-import = Не удалось импортировать тему: { $technical-details }
# { $name } is the raw imported theme name.
status-theme-imported = Тема «{ $name }» импортирована
theme-file-filter = Темы
theme-accent-color = Акцентный цвет
theme-choose-color-hint = Выберите любой цвет
theme-other-color = Другой
theme-around-photo = Вокруг фотографии
theme-around-photo-hint = Только серый, потому что оттенок изменил бы то, как вы видите цвета
theme-spacing = Интервал
# { $density } is a stable select key, not display text.
theme-density = { $density ->
    [comfortable] Комфортная
   *[compact] Компактная
}
theme-text-size = Размер текста
# { $size } is the raw base-10 percentage, without locale-specific grouping.
theme-text-size-value = { $size } %
# { $key } is the technical platform modifier token.
theme-text-size-shortcut = Или нажмите { $key } с +, − или 0
theme-legibility = Разборчивость
# { $ratio } is pre-rounded by the app to preserve the legacy display exactly.
theme-contrast-ratio = { $ratio } к 1
theme-contrast-good = Хорошо
theme-contrast-too-faint = ⚠ Слишком бледно
theme-contrast-minimum = Контраст должен быть не менее 4.5 к 1.
# { $accent } is a stable service descriptor key, not display text.
theme-accent-name = { $accent ->
    [orange] Оранжевый
    [yellow] Жёлтый
    [green] Зелёный
    [teal] Бирюзовый
    [blue] Синий
    [violet] Фиолетовый
   *[pink] Розовый
}
# { $gray } is a stable app descriptor key, not display text.
theme-gray-name = { $gray ->
    [black] Чёрный
    [near-black] Почти чёрный
    [dark-gray] Тёмно-серый
    [middle-gray] Средне-серый
    [light-gray] Светло-серый
   *[white] Белый
}
# { $contrast } is a stable service descriptor key, not display text.
theme-contrast-name = { $contrast ->
    [text-on-panels] Текст на панелях
    [secondary-text-on-panels] Вторичный текст на панелях
    [accent-on-panels] Акцентный цвет на панелях
   *[text-on-accent] Текст на акцентном цвете
}

# Custom metadata fields and templates. Names, namespaces, and values are raw data.
custom-fields-description = Поля для информации, которой нет другого места, такой как клиент или номер заказа. Заполняйте их рядом с фотографиями в Библиотеке. Они также входят в XMP-сайдкары и в экспорты со всеми метаданными.
custom-fields-library-unavailable = Библиотека недоступна.
custom-field-new-name-hint = Имя нового поля
custom-field-delete-hint = Удалить это поле
custom-field-delete-disabled-hint = Фотографии или шаблоны используют это поле или использовали когда-то. Вы можете только переименовать его.
custom-field-not-used = Не используется
# { $source } is the raw field namespace.
custom-field-not-used-from-source = Не используется, из { $source }
# { $count } is numeric and { $source } is the raw field namespace.
custom-field-used-from-source = { $count ->
    [one] { $count } фотография
    [few] { $count } фотографии
    [many] { $count } фотографий
   *[other] { $count } фотографии
}, из { $source }
# { $id } is the raw stable custom-field identifier in a diagnostic.
error-custom-field-not-found = Пользовательское поле не найдено в каталоге: { $id }
# { $id } is the raw stable custom-field identifier in a diagnostic.
error-custom-field-in-use = Пользовательское поле всё ещё используется значениями или шаблонами: { $id }
# { $id } is the raw stable custom-template identifier in a diagnostic.
error-custom-template-not-found = Шаблон пользовательских метаданных не найден в каталоге: { $id }
# { $name } is the raw conflicting custom-metadata name.
error-custom-metadata-name-exists = Имя пользовательских метаданных { $name } уже используется здесь
# Raw inner diagnostic from the structured invalid-metadata variant.
error-custom-metadata-invalid = Недопустимые пользовательские метаданные: { $technical-details }
# Compatibility for an unstructured error; the complete value is raw details.
error-custom-metadata-raw = { $technical-details }
custom-templates-description = Тексты, которые часто одинаковы, например для одного клиента. Используйте шаблон рядом с фотографиями в Библиотеке или при импорте фотографий. Он никогда не заменяет значение.
custom-templates-add-field-first = Сначала добавьте пользовательское поле.
custom-template-name-hint = Клиент X
custom-template-value-hint = Не заполнено
custom-template-save = Сохранить шаблон
custom-template-save-disabled-hint = Введите имя и текст хотя бы для одного поля
custom-template-edit = Изменить…
custom-template-edit-hint = Изменить этот шаблон. Фотографии сохраняют свои значения
custom-template-delete-hint = Удалить этот шаблон. Фотографии сохраняют свои значения
custom-template-new = Новый шаблон…

# Collaboration name editing. The persisted fallback attribution stays raw.
collaboration-name-description = Отображаемое имя, которым подписываются новые комментарии. Его изменение не меняет существующие комментарии. Имя локально для этого пользователя и компьютера; профили настроек и экспортированные файлы профилей его не содержат. Если вы подключите Lumenark Hub, другие увидят это имя там.
collaboration-name-title = Имя для новых комментариев
collaboration-save-name = Сохранить имя
collaboration-reset-os-name = Сбросить к имени ОС
collaboration-reset-os-name-hint = Снова использовать имя учётной записи этого компьютера
status-collaboration-name-os = Имя снова является именем учётной записи ОС
status-collaboration-name-saved = Имя для совместной работы сохранено
collaboration-name-error-empty = Недопустимый комментарий: автор комментария не может быть пустым
# { $max } is the raw Unicode-scalar limit from the core validation rule.
collaboration-name-error-too-long = Недопустимый комментарий: автор комментария не может превышать { $max } символов
collaboration-name-error-control = Недопустимый комментарий: автор комментария содержит неподдерживаемый управляющий символ

# Shortcut settings. Action/category/context arguments are stable select keys.
# { $action } is a stable ShortcutAction key, never a translated label.
shortcut-action-name = { $action ->
    [undo] Отменить
    [redo] Повторить
    [copy-adjustments] Копировать настройки
    [paste-adjustments] Вставить настройки
    [new-layer] Новый слой
    [group-layers] Группировать слои
    [ungroup-layers] Разгруппировать слои
    [duplicate-layer] Дублировать слой
    [toggle-layer] Показать или скрыть слой
    [brush-size-down] Уменьшить размер кисти
    [brush-size-up] Увеличить размер кисти
    [previous-photo] Предыдущая фотография
    [next-photo] Следующая фотография
    [show-before] Показать «до»
    [toggle-compare] Сравнить до и после
    [toggle-filmstrip] Плёнка
    [toggle-mask-overlay] Наложение маски
    [toggle-focus-points] Точки фокусировки
    [show-camera-jpeg] JPEG камеры
    [toggle-focus-mode] Режим фокуса
    [toggle-second-window] Второе окно
    [tool-cursor] Инструмент «Курсор»
    [tool-crop] Инструмент «Кадрирование»
    [tool-brush] Инструмент «Кисть»
    [tool-dodge-burn] Осветление и затемнение
    [tool-repair] Инструмент «Исправление»
    [tool-grey] Выбрать нейтральный серый
    [show-grid] Сетка
    [show-loupe] Лупа
    [compare-photos] Сравнить две фотографии
    [select-all] Выбрать все фотографии
    [open-photo] Открыть фотографию
    [rating-0] Оценка: без звёзд
    [rating-1] Оценка: 1 звезда
    [rating-2] Оценка: 2 звезды
    [rating-3] Оценка: 3 звезды
    [rating-4] Оценка: 4 звезды
    [rating-5] Оценка: 5 звёзд
    [flag-pick] Флаг: избранное
    [flag-reject] Флаг: отклонено
    [flag-none] Флаг: нет
    [label-red] Метка: красная
    [label-orange] Метка: оранжевая
    [label-yellow] Метка: жёлтая
    [label-green] Метка: зелёная
    [label-blue] Метка: синяя
    [label-purple] Метка: фиолетовая
    [label-magenta] Метка: пурпурная
    [capture] Сделать фотографию камерой
    [delete] Удалить (слой, исправление или фотографию)
    [cancel] Отменить или закрыть
    [import] Импортировать фотографии
    [export] Экспортировать фотографии
   *[settings] Настройки
}
# { $category } is a stable ShortcutCategory key, never a translated label.
shortcut-category-name = { $category ->
    [general] Общие
    [library] Библиотека
    [rating-flags-labels] Оценки, флаги и метки
    [edit] Правка
    [tools] Инструменты
    [layers] Слои
   *[view] Вид
}
# { $context } is a stable shortcut-context key.
shortcut-context = { $context ->
    [library] в Библиотеке
    [develop] в Проявке
   *[everywhere] { "" }
}
shortcut-search = Поиск
shortcut-reset-all = Сбросить все
shortcut-export-hint = Сохранить сочетания клавиш как файл для другого компьютера
shortcut-same-key-hint = Одна и та же клавиша может делать разное в Библиотеке и в Проявке.
shortcut-nothing-found = Ничего не найдено
shortcut-press-key = Нажмите клавишу…
shortcut-no-key = Нет клавиши
shortcut-no-binding = Нет
shortcut-choose-key-hint = Нажмите, чтобы выбрать другую клавишу
# { $names } is rendered on demand from neutral actions by complete list messages.
shortcut-conflict-also-used = Также используется для { $names }
# { $binding } is a technical key token; { $names } is a freshly rendered list.
shortcut-conflict-description = { $binding } уже используется для { $names }.
# { $names } is rendered on demand from neutral actions by complete list messages.
shortcut-conflict-take-hint = Тогда для { $names } не будет клавиши
# { $action } is the freshly rendered action label.
shortcut-conflict-take = Использовать её для «{ $action }»
shortcut-choose-another-key = Выбрать другую клавишу
# One quoted action name; { $name } is freshly rendered, not cached.
shortcut-list-one = «{ $name }»
# Two quoted action names; both values are freshly rendered, not cached.
shortcut-list-two = «{ $first }» и «{ $second }»
# A complete recursive list message; { $rest } is rendered on demand, not cached.
shortcut-list-many = «{ $first }» и { $rest }
shortcut-file-filter = Сочетания клавиш
# { $path } is the raw export destination.
status-shortcuts-exported = Экспортировано в { $path }
error-shortcuts-export = Не удалось экспортировать сочетания клавиш: { $technical-details }
status-shortcuts-imported = Сочетания клавиш импортированы
error-shortcuts-import = Не удалось импортировать сочетания клавиш: { $technical-details }
# Screen colors on the Settings Color page. Color-space names (sRGB, Display
# P3, Adobe RGB), ICC file names, physical screen names, and screen IDs are
# raw technical values and never translated. { $kind } is a stable app-side key.
settings-screen-colors-automatic = Автоматически
settings-screen-colors-hint = Цвета, которые может показать ваш экран
settings-screen-colors-profile-button = Профиль…
settings-screen-colors-profile-hint = Использовать профиль откалиброванного экрана (ICC-файл)
settings-screen-colors-each-screen = У каждого экрана свой выбор. Для другого сначала переместите туда окно Lumenark.
settings-screen-colors-note = { $kind ->
    [from-display-p3] macOS преобразует цвета для каждого из ваших экранов, поэтому выбирать нечего. Она получает их в Display P3, который содержит больше цветов, чем sRGB.
    [from-srgb-macos] macOS преобразует цвета для каждого из ваших экранов, поэтому выбирать нечего.
    [from-srgb] Для этого экрана включены HDR или автоматическое управление цветом, поэтому Windows преобразует цвета. Ваш собственный выбор снова используется, когда оба выключены.
    [own-choice] Это ваш собственный выбор, что бы ни было задано в системе.
    [probably-from-srgb] Ваш рабочий стол преобразует цвета для экрана и ожидает sRGB. Выбирайте что-то другое, только если знаете, что ваш этого не делает.
    [no-profile] Для этого экрана в системе не задан цветовой профиль, поэтому используется sRGB.
    [unusable] Цветовой профиль, заданный в системе, нельзя использовать, поэтому используется sRGB.
   *[system-profile] Используется цветовой профиль, заданный для этого экрана в системе.
}

# High dynamic range of a window. "HDR", "nits", "DisplayHDR 600", and version
# numbers are technical tokens. { $kind } is a stable app-side key; { $peak }
# is the raw base-10 brightness in nits; { $headroom } is pre-rounded by the
# app to preserve the legacy display exactly.
screens-hdr-button-name = HDR
screens-hdr-show-highlights = Показывать светлые участки ярче белого
screens-hdr-problem = { $kind ->
    [no-brighter] Этот экран не показывает ничего ярче белого.
    [off-windows] У этого экрана нет HDR или он выключен в настройках Windows в разделе «Система > Дисплей».
    [needs-wayland] В Linux для этого нужен рабочий стол с Wayland, например GNOME 48 или KDE Plasma 6.3 и новее.
    [desktop-unsupported] Ваш рабочий стол это не поддерживает. Нужны GNOME 48 или KDE Plasma 6.3 и новее.
    [driver-too-old] HDR выключен для этого экрана или драйвер видеокарты слишком старый. Нужны Mesa 25.1 и новее или свежий от NVIDIA.
   *[off-system] HDR выключен в настройках системы в разделе «Дисплеи» или у экрана его нет.
}
screens-hdr-peak-label = Самые яркие светлые участки экрана
screens-hdr-peak-unknown = Неизвестно
screens-hdr-peak-nits = { $peak } nits
screens-hdr-peak-hint = Ваш рабочий стол этого не сообщает. Это есть в технических данных экрана, например 600 для DisplayHDR 600.
screens-hdr-headroom-note = Светлые участки до { $headroom } раз ярче белого. Цветопробы, миниатюры и файлы для обычных экранов не имеют более ярких светлых участков.

# The color profile of a screen. { $technical-details } is the raw, untranslated
# diagnostic of the image or operating-system library.
error-screen-color-profile = Цветовой профиль экрана нельзя использовать: { $technical-details }

# The screen of the second window. Screen names, connectors, and pixel sizes
# are raw values; the app owns only their presentation. { $screen } is the raw
# label of a screen, { $name } and { $connector } its raw name and connector,
# and { $width }/{ $height } raw pixel counts without locale grouping.
screens-second-screen-desktop = Туда, куда его помещает рабочий стол
screens-second-screen-missing = { $screen }, не подключён
screens-second-screen-label = { $name } ({ $connector })
screens-second-screen-size = { $screen }, { $width } × { $height }
screens-second-screen-hint = Окно заполняет этот экран при открытии
status-second-screen-disconnected = Экран второго окна был отключён

# The second window. The button label reuses library-second-window and the
# empty canvas reuses develop-no-photo-open. The product name in the titles is
# not translated; { $filename } is the raw file name of the open photo, and
# { $technical-details } a raw, untranslated diagnostic. The dash in the titles
# is an en dash with a space on each side, as before.
screens-second-window-button-hint = Показать фотографию в окне для другого экрана
screens-second-window-title-photo = { $filename } – Lumenark
screens-second-window-title-no-photo = Второе окно – Lumenark
error-second-window-update = Не удалось обновить второе окно: { $technical-details }
screens-second-window-full-screen-hint = Без рамки
screens-second-window-full-screen = Полный экран
screens-second-window-leave-full-screen = Выйти из полного экрана

# Pen pressure and the Settings Pen page. { $use } is a stable PressureUse
# key; the services crate keeps only its neutral English name, and the app
# maps the key to this message at its boundary. Device and tablet names stay
# raw.
pen-pressure-use = { $use ->
    [nothing] Ничего
    [size] Размер
    [strength] Сила
   *[both] Размер и сила
}
pen-pressure-use-hint = Что меняет более сильное нажатие пера. Завершённые штрихи остаются как есть.
pen-settings-brush-title = Кисть
pen-settings-pressure-changes = Нажим меняет
pen-settings-feel = Ощущение
pen-settings-feel-soft = Мягкое
pen-settings-feel-firm = Твёрдое
pen-settings-feel-hint = Насколько сильно нужно нажимать. Двойной щелчок для середины.
pen-settings-smallest-size = Наименьший размер
pen-settings-smallest-size-hint = Размер кисти при очень лёгком нажатии
pen-settings-smallest-size-disabled = Нажим не меняет размер
pen-settings-smallest-strength = Наименьшая сила
pen-settings-smallest-strength-hint = Сила кисти при очень лёгком нажатии
pen-settings-smallest-strength-disabled = Нажим не меняет силу
pen-settings-smooth-strokes = Сглаживать штрихи
pen-settings-smooth-strokes-hint = Выравнивает дрожащую руку. Линия следует за пером позже.
pen-settings-try-title = Попробуйте перо
pen-settings-second-window-title = Второе окно
pen-settings-touch-title = Касание
pen-settings-fingers-move = Пальцы двигают и масштабируют фотографию
pen-settings-fingers-move-hint = Иначе они рисуют. Ладонь игнорируется, пока используется перо.
pen-settings-found-tablets-title = Найденные планшеты
pen-settings-tablet-keys-title = Клавиши и колесо планшета

# The tablets and the current pen state. { $platform } is a stable key:
# windows, macos, or other. Device names are raw. { $capabilities } is a
# stable key of the reported capability set, in the fixed order pressure,
# tilt, eraser. { $button } is a stable PenButton key. The held-button
# messages are complete, so Rust never joins translated fragments; there are
# at most three buttons.
pen-no-tablets-help = { $platform ->
    [windows] Планшеты не найдены. На Windows перья работают как мышь; для нажима нужен «Windows Ink» в драйвере планшета.
    [macos] Планшеты не найдены. На macOS Lumenark пока не может читать перья; они работают как мышь.
   *[other] Планшеты не найдены. На Wayland рабочий стол должен поддерживать протокол планшета. На X11 перья работают как мышь. Если рабочий стол не показывает планшет в своих настройках, драйвер может представлять перо как мышь.
}
pen-device-capabilities = { $capabilities ->
    [none] возможности не сообщены
    [pressure] нажим
    [tilt] наклон
    [eraser] ластик
    [pressure-tilt] нажим, наклон
    [pressure-eraser] нажим, ластик
    [tilt-eraser] наклон, ластик
   *[pressure-tilt-eraser] нажим, наклон, ластик
}
pen-now-label = Перо сейчас:
pen-now-away = вне
pen-now-tip = кончик
pen-now-eraser = ластик
pen-button-name = { $button ->
    [tip] Кончик
    [lower] Нижняя кнопка
   *[upper] Верхняя кнопка
}
pen-now-buttons-one = ({ $first })
pen-now-buttons-two = ({ $first }, { $second })
pen-now-buttons-three = ({ $first }, { $second }, { $third })

# The field to try the pen. { $percent } is pre-formatted in Rust to preserve
# the legacy display exactly, without locale grouping. { $platform } is a
# stable key: windows, macos, or other.
pen-trial-draw-here = Рисуйте здесь. Фотография не меняется.
pen-trial-clear = Очистить
pen-trial-pressure = Нажим { $percent } %
pen-trial-no-pressure = Нажим не найден
pen-no-pressure-help = { $platform ->
    [windows] Это была мышь или перо без нажима. Для пера включите «Windows Ink» в настройках драйвера планшета.
    [macos] На macOS Lumenark пока не может читать нажим перьев.
   *[other] Это была мышь или перо без нажима. Lumenark читает нажим на Wayland, но пока не на X11. Если рабочий стол не показывает планшет в своих настройках, драйвер может представлять перо как мышь.
}

# The tablet toolbar of the second window. { $tools } is a stable TabletTools
# key. The repair, undo, redo, and full-screen hints reuse
# develop-tool-repair-help, library-undo, library-redo, and
# screens-second-window-full-screen (same concept and exact English).
pen-tablet-tools = { $tools ->
    [with-pen] Когда там используется перо
    [always] Всегда
   *[never] Никогда
}
pen-tablet-move-photo-hint = Двигать фотографию
pen-tablet-brush-hint = Рисовать маску слоя
pen-tablet-erase-hint = Стирать из маски
pen-tablet-slider-size = Размер
pen-tablet-slider-strength = Сила
pen-tablet-mask-hint = Закрасить маску выбранного слоя красным

# The second-window settings on the Pen page. Screen names stay raw.
pen-second-window-description = Показывает ту же фотографию для планшета с экраном или любого другого. Рабочий стол должен расширять основной экран, а не зеркалировать его.
pen-second-window-screen = Экран
pen-second-window-tools = Инструменты
pen-second-window-tools-hint = Кисть, ластик и исправление во втором окне
pen-second-window-side-label = Сторона инструментов
pen-second-window-side-left = Слева
pen-second-window-side-right = Справа
pen-second-window-open-with-app = Открывать его с приложением, если экран подключён
pen-second-window-open-with-app-disabled = Сначала выберите экран
pen-second-window-show-pen = Показывать перо и в главном окне
pen-second-window-main-follows = Главное окно показывает ту же часть фотографии
pen-second-window-main-follows-hint = Масштабирование и движение во втором окне делают то же в главном
pen-second-window-close = Закрыть второе окно
pen-second-window-open = Открыть второе окно

# The keys and dials of a tablet. Tablet names are raw and stay the
# serialization keys; only their display labels are app-owned. { $use } is a
# stable DialUse key. { $platform } is a stable key: linux or other. { $kind }
# is a stable DialKind key: dial, ring, or strip. { $number } is pre-formatted
# in Rust to preserve the legacy display exactly.
pen-dial-use = { $use ->
    [nothing] Ничего
    [brush-size] Размер кисти
    [brush-strength] Сила кисти
    [zoom] Масштаб
    [photos] Следующая и предыдущая фотография
   *[history] Повторить и отменить
}
pen-no-keys-help = { $platform ->
    [linux] Рабочий стол не сообщает клавиши или колесо. Так бывает на Wayland для известных ему планшетов, пока у них нет другого применения в его настройках. Если драйвер отправляет для них сочетания клавиш, выберите их в драйвере, а здесь найдите или измените их:
   *[other] В этой системе драйвер планшета отправляет сочетания клавиш для его клавиш и колеса. Выберите их в драйвере, а здесь найдите или измените их:
}
pen-tablet-keys-shortcuts-button = Сочетания клавиш…
pen-tablet-keys-hint = Нажмите клавишу или поверните колесо, чтобы найти его здесь. Пока они ничего другого не делают.
pen-tablet-fallback-name = Планшет
pen-dial-kind-name = { $kind ->
    [dial] Колесо
    [ring] Кольцо
   *[strip] Полоса
}
pen-dial-kind-name-numbered = { $kind ->
    [dial] Колесо { $number }
    [ring] Кольцо { $number }
   *[strip] Полоса { $number }
}
pen-key-name = Клавиша { $number }
pen-key-action-nothing = Ничего
# AI capabilities and provider settings. Display keys are stable app-side
# values and are deliberately different from routing/serde keys. Product names,
# endpoints, model names, and provider origins remain raw values.
ai-capability-name = { $capability ->
    [denoise] Шумоподавление
    [sharpen] Повышение резкости
    [super-resolution] Суперразрешение
    [subject-masking] Маскирование объекта
    [sky-masking] Маскирование неба
    [background-masking] Маскирование фона
    [auto-tagging] Автотегирование
    [culling-assist] Помощь при отборе
    [content-aware-remove] Удаление с учётом содержимого
    [natural-language-edit] Правка на естественном языке
   *[other] { $capability }
}
ai-feature-suggest-keywords = Предложить ключевые слова
ai-provider-choice = { $provider ->
    [ollama-local] С Ollama
    [mistral-cloud] С Mistral AI ☁
    [claude-cloud] С Anthropic Claude ☁
    [openai-compatible] С другим сервером (совместимым с OpenAI) ☁
   *[other] { $provider }
}
ai-provider-off = Выкл
ai-settings-empty-hint = Предложенные ключевые слова добавляются через «Предложить ключевые слова» в Библиотеке.
ai-introduction-ollama = Ollama — бесплатное приложение, которое запускает модели ИИ на вашем компьютере. Установите его с ollama.com, а затем модель, которая видит фотографии, например llava.
ai-introduction-mistral = Вам нужен аккаунт в Mistral AI, компании во Франции, и ключ API с console.mistral.ai. Mistral AI может взимать плату за каждую фотографию.
ai-introduction-anthropic = Вам нужен аккаунт в Anthropic, компании в США, и ключ API с platform.claude.com. Anthropic взимает плату за каждую фотографию. Модель claude-haiku-5-5 стоит намного меньше, чем модель по умолчанию.
ai-introduction-openai-compatible = OpenAI и многие другие поставщики, а также программы для вашего компьютера, такие как LM Studio. Большинству поставщиков нужен ключ API, и они взимают плату за каждую фотографию.
ai-settings-address = Адрес
ai-settings-model = Модель
ai-settings-endpoint-hint = Например, https://api.openai.com/v1
ai-settings-model-hint = Модель, которая видит фотографии
ai-permission-local = Фотографии остаются на этом компьютере.
ai-permission-remote = ☁ Фотографии отправляются на { $server }
ai-permission-explanation = Только когда вы просите ключевые слова или помощника, которого разрешаете ниже. Это уменьшенные копии без местоположения и других метаданных. Поставщик решает, как долго их хранить.
ai-permission-allow = Разрешить отправку туда фотографий
ai-permission-assistants = Помощники также могут отправлять туда фотографии
ai-permission-assistants-hint = Для помощников, которых вы подключили в разделе «Помощники». Они выбирают фотографии, и поставщик может взимать плату за каждую
ai-api-key-label = Ключ API
ai-api-key-temporary = ✔ Хранится, пока вы не закроете Lumenark
ai-api-key-keychain = ✔ В связке ключей этого компьютера
ai-api-key-remove = Удалить ключ
ai-api-key-save = Сохранить ключ
ai-check-connection = Проверить соединение
ai-check-no-photo-hint = Не отправляет фотографию
# Complete health presentation. App-owned health prose is selected by stable
# keys; raw fallback diagnostics, model names, statuses, and installed-model
# lists remain named raw values. The healthy branch owns the check and space.
ai-check-health = { $works-kind ->
    [healthy] { "✔ " }
   *[unavailable] { "" }
}{ $health-kind ->
    [ready] Готова к использованию модель { $model }
    [reachable-unknown] { $provider } доступен, но не говорит, есть ли у него { $model }
    [model-missing] У { $provider } нет модели { $model }
    [model-cannot-see] Модель { $model } не видит фотографии
    [ollama-status] Ollama вернула статус { $status }
    [ollama-missing] У Ollama нет модели { $model }. Установите её: ollama pull { $model}{"\u000A"}Установленные модели: { $installed-kind ->
        [none] нет
       *[present] { $installed }
    }
   *[raw] { $technical-details }
}
ai-choose-provider-first = Сначала выберите в настройках, как предлагать ключевые слова
ai-allow-photos-first = Сначала разрешите в настройках отправку фотографий поставщику
ai-no-catalog-open = Нет открытого каталога
# The problem is rendered from its own stable source on every rebuild.
ai-keywords-provider-error = Ключевые слова нельзя предложить: { $problem-kind ->
    [none] { "" }
   *[present] { $problem }
}
ai-key-remove-failed = Ключ API не удалось удалить из связки ключей: { $kind ->
    [missing] Ключа API нет на этом компьютере. Введите его снова в настройках
    [locked] Связка ключей этого компьютера заблокирована или недоступна
    [not-working] Связка ключей этого компьютера не работает
   *[raw] { $technical-details }
}
# Stable app-owned configuration and keychain failures.
ai-config-enter-address = Сначала введите адрес
ai-config-invalid-address = Это не адрес
ai-config-invalid-endpoint = { $endpoint } — не адрес
ai-config-enter-model = Введите имя модели, которая видит фотографии
ai-config-invalid-model = Это не имя модели
ai-config-enter-api-key = Сначала введите ваш ключ API
ai-config-insecure-api-key-address = Адрес должен начинаться с https://, иначе другие могли бы прочитать ключ API
ai-config-invalid-api-key-characters = Ключ API содержит недопустимые символы
ai-config-provider-not-set-up = Поставщик { $provider } не настроен
ai-keychain-missing = Ключа API нет на этом компьютере. Введите его снова в настройках
ai-keychain-locked = Связка ключей этого компьютера заблокирована или недоступна
ai-keychain-not-working = Связка ключей этого компьютера не работает
ai-keychain-raw = { $technical-details }
ai-error-no-photo = Нет фотографии
# Complete hosted/Ollama operation errors. App-owned wrappers are selected by
# stable operation keys. Provider/reqwest payloads stay raw technical details;
# optional-detail punctuation and all other wording belong to this message.
ai-operation-error = { $kind ->
    [timeout] { $server } не ответил вовремя
    [unreachable] { $server } недоступен. Проверьте адрес и подключение к интернету
    [too-much-data] { $server } отправил слишком много данных
    [no-usable-answer] { $provider } не отправил пригодного ответа
    [declined] { $provider } отклонил эту фотографию
    [key-required] { $provider } нужен ключ API. Введите его в настройках
    [key-rejected] { $provider } не принимает ключ API. Проверьте его в настройках
    [no-credit] На вашем аккаунте в { $provider } нет кредита{ $detail-kind ->
        [none] { "" }
       *[present] { ": " }{ $technical-details }
    }
    [not-allowed] { $provider } не позволяет это с вашим ключом API{ $detail-kind ->
        [none] { "" }
       *[present] { ": " }{ $technical-details }
    }
    [model-or-address-wrong] У { $provider } нет модели { $model } или адрес неверный{ $detail-kind ->
        [none] { "" }
       *[present] { ": " }{ $technical-details }
    }
    [too-many-requests] { $provider } получил слишком много запросов или ваш кредит израсходован{ $detail-kind ->
        [none] { "" }
       *[present] { ": " }{ $technical-details }
    }
    [moved] { $provider } переехал. Введите его новый адрес в настройках
    [server-problem] У { $provider } сейчас проблема ({ $status }){ $detail-kind ->
        [none] { "" }
       *[present] { ": " }{ $technical-details }
    }
    [rejected-photo] { $provider } отклонил фотографию ({ $status }){ $detail-kind ->
        [none] { "" }
       *[present] { ": " }{ $technical-details }
    }
    [ollama-health-unreachable] Не удаётся связаться с Ollama по адресу { $endpoint }. Установите её с ollama.com и запустите
    [ollama-health-invalid-response] Недопустимый ответ от Ollama: { $technical-details }
    [ollama-generate-unreachable] Не удалось связаться с Ollama по адресу { $endpoint }: { $technical-details }. Запущен ли `ollama serve`?
    [ollama-model-missing] Ошибка Ollama { $status }: { $technical-details }
    [ollama-provider-status] Ошибка Ollama { $status }: { $technical-details }
    [ollama-invalid-json] Недопустимый JSON от Ollama: { $technical-details }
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
ai-error-unsupported-capability = провайдер «{ $provider }» не поддерживает возможность { $capability ->
    [denoise] Шумоподавление
    [sharpen] Повышение резкости
    [super-resolution] Суперразрешение
    [subject-masking] Маскирование объекта
    [sky-masking] Маскирование неба
    [background-masking] Маскирование фона
    [auto-tagging] Автотегирование
    [culling-assist] Помощь при отборе
    [content-aware-remove] Удаление с учётом содержимого
    [natural-language-edit] Правка на естественном языке
   *[other] { $capability }
}
ai-error-no-keywords = В ответе нет ключевых слов
ai-error-cancelled = операция отменена
ai-error-no-provider = для возможности { $capability ->
    [denoise] Шумоподавление
    [sharpen] Повышение резкости
    [super-resolution] Суперразрешение
    [subject-masking] Маскирование объекта
    [sky-masking] Маскирование неба
    [background-masking] Маскирование фона
    [auto-tagging] Автотегирование
    [culling-assist] Помощь при отборе
    [content-aware-remove] Удаление с учётом содержимого
    [natural-language-edit] Правка на естественном языке
   *[other] { $capability }
} не назначен провайдер

# AI auto-tagging. The summary is one complete message: Rust supplies stable
# presence keys and numeric operands, never translated fragments or punctuation.
ai-keyword-wait = Дождитесь остальных фотографий или остановите поиск ключевых слов
ai-keyword-start = Поиск ключевых слов для { $count ->
    [one] { $count } фотографии
    [few] { $count } фотографий
    [many] { $count } фотографий
   *[other] { $count } фотографии
} с { $provider }…
ai-tag-summary = { $tagged-kind ->
    [zero] Ключевые слова не были добавлены
   *[nonzero] Ключевые слова добавлены к { $tagged ->
        [one] { $tagged } фотографии
        [few] { $tagged } фотографиям
        [many] { $tagged } фотографиям
       *[other] { $tagged } фотографии
    }
}{ $stopped-kind ->
    [stopped] , и остановлено до завершения всех { $total }
   *[running] { "" }
}{ $problem-kind ->
    [none] { "" }
   *[present] . С ошибкой: { $failed ->
        [one] { $failed } фотография
        [few] { $failed } фотографии
        [many] { $failed } фотографий
       *[other] { $failed } фотографии
    }: { $problem }
}
ai-keyword-progress-hint = Поиск ключевых слов с { $provider }
ai-keyword-progress-count = { $done } из { $total }
ai-keyword-cloud-provider = ☁ { $provider }
ai-keyword-cloud-hint = Фотографии отправляются на { $server }
# The assistant audit-log window. Known tool and outcome keys are app-owned;
# unknown tool names and detail payloads stay raw MCP/audit contract data.
assistant-log-window-title = Изменения помощниками
assistant-log-description = Что помощники делали в этой библиотеке, сначала последние. Правки фотографии можно отменить в Проявке.
assistant-log-read-error = Не удалось прочитать изменения: { $technical-details }
assistant-log-empty = Помощники ещё ничего не меняли
assistant-log-only-last = Показаны только последние: { $count }.
assistant-log-title = { $tool ->
    [rating] Оценка
    [color-label] Цветовая метка
    [flag] Флаг
    [keywords] Ключевые слова
    [new-folder] Новая папка
    [custom-fields] Пользовательские поля
    [preset] Пресет
    [new-layer] Новый слой
    [layer] Слой
    [import-started] Импорт начат
    [import-stopped] Импорт остановлен
    [import-ended] Импорт завершён
    [asked-for-keywords] Запрошены ключевые слова
    [ai-keywords] Ключевые слова ИИ
    [ai-denoise] Шумоподавление ИИ
    [server-settings] Настройки сервера
   *[other] { $tool }
}
assistant-log-title-value = { $tool ->
    [rating] Оценка: { $value }
    [color-label] Цветовая метка: { $value }
    [flag] Флаг: { $value }
    [keywords] Ключевые слова: { $value }
    [new-folder] Новая папка: { $value }
    [preset] Пресет: { $value }
    [new-layer] Новый слой: { $value }
    [layer] Слой: { $value }
    [import-started] Импорт начат: { $value }
    [import-ended] Импорт завершён: { $value }
    [asked-for-keywords] Запрошены ключевые слова: { $value }
    [ai-keywords] Ключевые слова ИИ: { $value }
    [ai-denoise] Шумоподавление ИИ: { $value }
   *[other] { $tool }: { $value }
}
assistant-log-outcome = { $outcome ->
    [started] Ещё не завершено
    [partial] Сработала только часть
    [error] Не удалось
    [rejected] Отклонено, ничего не изменилось
    [unknown] Прервано, могло что-то изменить
   *[other] { $outcome }
}
assistant-log-photos-more = { $count ->
    [one] { $count } фотография или больше
    [few] { $count } фотографии или больше
    [many] { $count } фотографий или больше
   *[other] { $count } фотографии или больше
}
assistant-log-show = Показать
assistant-log-show-hint = Выбрать эти фотографии в Библиотеке
assistant-log-disabled-import = Сначала завершите импорт или сравнение
assistant-log-disabled-missing = Этих фотографий больше нет в библиотеке
assistant-log-no-photos = Нет фотографий
assistant-log-details = { $tool}{ "\u000A" }{ $detail }

# Lumenark Hub settings, connection, setup, and recovery. Raw server addresses,
# versions, computer names, dates, codes, and unstructured diagnostics stay raw
# named values. Stable select keys are app-side values, never English text.
hub-settings-title = Lumenark Hub
hub-settings-description = Сервер, который запускаете вы или кто-то из ваших знакомых, для галерей и общих проектов. Lumenark полностью работает и без него.
hub-settings-toggle = Использовать Lumenark Hub
hub-status-waiting = Ожидание Hub…
hub-field-server = Сервер
hub-field-port = Порт
hub-address-https-hint = Lumenark подключается по HTTPS. Оставьте порт пустым, если не знаете его.
hub-button-connect = Подключить
hub-setup-found = ✔ Найден Hub { $version }. Как вы хотите подключить этот компьютер?
hub-setup-kind-first = Hub новый
hub-setup-kind-add = У меня есть другой компьютер
hub-setup-kind-join = Меня пригласили
hub-setup-kind-recover = Я потерял свои компьютеры
hub-setup-desc-first = Он становится первым компьютером Hub. Вы получите код восстановления, который нужно хранить в безопасном месте.
hub-setup-desc-add = Откройте эту страницу на уже подключённом компьютере, выберите «Добавить компьютер» и введите код здесь. Этот компьютер тогда получит все ваши права.
hub-setup-desc-join = Введите код, который кто-то дал вам для своего проекта. Коды действуют один раз и 15 минут.
hub-setup-desc-recover = Введите ваш код восстановления. Все ваши другие компьютеры теряют доступ. Код действует только один раз, и вы получаете новый.
hub-field-recovery-code = Код восстановления
hub-field-code = Код
hub-field-computer-name = Имя этого компьютера
hub-field-your-name = Ваше имя
hub-field-your-name-hint = Его видят другие
hub-button-set-up = Настроить Hub
hub-button-connect-computer = Подключить этот компьютер
hub-button-join-project = Присоединиться к проекту
hub-button-recover = Восстановить доступ
hub-connected-server = Сервер: { $server }
hub-button-change-server = Изменить…
hub-status-connected = ✔ Подключено, версия { $version }
hub-guest-description = Этот Hub принадлежит кому-то другому. Вы можете участвовать в их проектах, но не делиться своими или публиковать галереи.
hub-computers-guest = Ваши компьютеры с доступом:
hub-computers-owner = Компьютеры с доступом:
hub-computer-since = с { $date }
hub-computer-this = Этот компьютер
hub-warning-lost-code = У вас нет рабочего кода восстановления, потому что ответ Hub с ним был потерян. Создайте новый, чтобы не потерять доступ.
hub-button-add-computer = Добавить компьютер
hub-button-add-computer-hint = Для другого человека поделитесь проектом и пригласите его там
hub-button-new-recovery-code = Новый код восстановления…
hub-button-new-recovery-code-hint = Если вы не находите свой или его видел кто-то другой
hub-button-disconnect = Отключить этот компьютер
hub-button-disconnect-local = Отключить, не сообщая Hub
hub-button-disconnect-local-hint = Удаляет ключ с этого компьютера. Hub всё ещё перечисляет компьютер, пока вы не удалите его на другом
hub-pairing-code-label = Введите этот код на другом компьютере:
hub-pairing-code-expiry = Он действует один раз и ещё { $minutes } минут.
hub-pairing-code-warning = Только для ваших компьютеров: тот, у кого есть этот код, получает все ваши права.
hub-question-remove-title = Убрать «{ $name }»?
hub-question-remove-text = Он сразу теряет доступ к Hub. Его фотографии и правки остаются на нём.
hub-question-disconnect-title = Отключить этот компьютер?
# The only-kind select owns the conditional sentence and its leading space.
hub-question-disconnect-text = Этот компьютер теряет доступ к Hub. Ваши фотографии и правки остаются здесь.{ $only-kind ->
    [only] { " " }Это единственный компьютер с доступом, поэтому вернуться можно только с кодом восстановления.
   *[other] { "" }
}
hub-question-change-server-title = Изменить сервер?
hub-question-change-server-text = Другому серверу нужна своя настройка, и общие проекты перестают синхронизироваться. Этот компьютер сохраняет доступ к текущему. Если вы этого не хотите, сначала отключите его.
hub-question-new-recovery-code-title = Создать новый код восстановления?
hub-question-new-recovery-code-text = Тот, что у вас сейчас, сразу перестаёт работать. Все компьютеры сохраняют доступ.
hub-button-disconnect-confirm = Отключить
hub-button-create-confirm = Создать
hub-recovery-code-title = Сохраните ваш код восстановления
hub-recovery-code-description = Если вы когда-нибудь потеряете все свои компьютеры, этот код — единственный путь назад к вашему Hub. Более ранние больше не работают. Он больше не показывается, и Lumenark его не хранит.
hub-recovery-code-saved-toggle = Я сохранил код в безопасном месте
hub-button-done = Готово
hub-status-disconnected = Этот компьютер отключён от Hub
hub-status-disconnected-removal = Отключено. Удалите этот компьютер из списка и на другом
hub-status-connected-success = Этот компьютер подключён к Hub
# Problem wrappers. The inner problem is rendered fresh from its own stable
# source on every display, never cached as a prelocalized fragment.
hub-problem-uncertain-setup = { $problem }. Возможно, это всё же сработало, поэтому попробуйте снова
hub-problem-name-not-saved = Hub не получил ваше имя. Сохраните его снова. { $problem }
hub-problem-key-refused-access-lost = Hub больше не принимает ключ этого компьютера. Подключите его снова. Ваши фотографии и правки всё ещё здесь

# Structured HubError variants mapped at the app boundary. String payloads are
# classified by their production origin, never by matching English display
# text. Raw payloads stay technical details.
# kind is a stable AddressProblem key; server and host are raw values.
hub-error-address = { $kind ->
    [empty] Введите адрес сервера
    [invalid] «{ $server }» — не адрес сервера
    [has-credentials] Адрес не должен содержать имя пользователя или пароль
    [has-extra] Введите только сервер, например { $host }, без того, что идёт после него
    [needs-https] Lumenark подключается только по HTTPS, иначе другие в сети могли бы прочитать ключ. Hub нужен сертификат
    [invalid-port] Порт должен быть от 1 до 65535
   *[other] { $kind }
}
# kind is a stable ConnectionProblem key; server is the raw origin.
hub-error-connection = { $kind ->
    [disconnected] { $server } завершил соединение
    [certificate] Этот компьютер не доверяет сертификату { $server }. Установите сертификат в операционной системе или проверьте адрес
    [timeout] { $server } не ответил вовремя
    [unreachable] { $server } недоступен. Проверьте адрес и соединение
   *[raw] { $technical-details }
}
hub-error-not-a-hub = По адресу { $server } нет Lumenark Hub. Проверьте адрес и порт
hub-error-hub-is-newer = Этот Hub слишком новый для этой версии Lumenark. Обновите Lumenark (Hub { $version })
hub-error-hub-is-older = Этот Hub слишком старый для этой версии Lumenark. Обновите Hub (Hub { $version })
hub-error-key-refused = Hub больше не принимает ключ этого компьютера. Подключите его снова
hub-error-already-set-up = Этот Hub уже настроен. Добавьте этот компьютер кодом с подключённого
hub-error-invalid-code = Код неверный, был использован или истёк. Попросите новый
hub-error-not-allowed = У вас нет разрешения на это. Спросите владельца Hub
hub-error-needs-https = Hub не принимает соединения без HTTPS
hub-error-busy = Hub получил слишком много запросов. Повторите через { $seconds } секунд
hub-error-not-found = Hub больше этого не имеет
hub-error-access-ended = У вас больше нет доступа к этому проекту
hub-error-not-ready = Файла ещё нет в Hub
hub-error-too-large = Hub не принимает файлы такого размера
hub-error-refused = Hub не смог это сделать: { $technical-details }
hub-error-hub = У Hub проблема: { $technical-details }
hub-error-local = { $technical-details }

# App-owned Plugin window and effect chrome. Plugin manifest and parameter
# values are raw named arguments, never text for the catalog to translate.
plugin-settings-hint = Плагины добавляют эффекты, которые вы используете как слои. Они не могут читать ваши файлы или использовать сеть.
plugin-install = Установить…
plugin-install-hint = Выберите .wasm-файл
plugin-none-installed = Плагины не установлены.
# name is the raw file name; technical-details is the raw file diagnostic.
plugin-file-problem = { $name }: { $technical-details }
# name is the raw manifest name supplied by the plugin.
plugin-status-installed = Плагин «{ $name }» установлен
plugin-status-updated = Плагин «{ $name }» обновлён
plugin-effect-menu = Эффект
plugin-effect-menu-empty = Эффекты поступают от плагинов
# technical-details is the raw effect diagnostic, not a translated fragment.
plugin-effect-warning = Этот эффект не работает: { $technical-details }. Фотография показана без него. Чтобы экспортировать фотографию, скройте этот слой.
# name and id are the raw saved effect name and plugin ID.
plugin-effect-missing = { $name } ({ $id })
plugin-error-change-effect = Не удалось изменить эффект: { $technical-details }
plugin-enabled-hint = Может ли плагин использоваться
plugin-remove-confirmation = Фотографии с этим эффектом тогда показываются без него. Их можно экспортировать, только если слой скрыт.
plugin-remove-confirm = Удалить плагин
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
plugin-file-filter = Плагины
# The raw parameter name passes through unchanged; the slider owns the hint.
plugin-parameter-name = { $name }
# Unstructured app, OS, and task diagnostics remain verbatim technical details.
plugin-error-raw = { $technical-details }
# Structured PluginError kinds. The English text includes the legacy
# ServiceError::Plugin wrapper; payloads remain raw technical details.
plugin-error-not-a-plugin = Плагин нельзя использовать: это не плагин для Lumenark
plugin-error-manifest = Плагин нельзя использовать: описание плагина неверное: { $technical-details }
plugin-error-too-new = Плагин нельзя использовать: плагину нужна более новая версия Lumenark
plugin-error-access = Плагин нельзя использовать: плагин запрашивает доступ к тому, что Lumenark не позволяет: { $technical-details }
plugin-error-incomplete = Плагин нельзя использовать: плагин неполный: { $technical-details }
plugin-error-damaged = Плагин нельзя использовать: плагин повреждён: { $technical-details }
plugin-error-too-slow = Плагин нельзя использовать: плагин работал слишком долго
plugin-error-stopped = Плагин нельзя использовать: плагин остановился с ошибкой: { $technical-details }
