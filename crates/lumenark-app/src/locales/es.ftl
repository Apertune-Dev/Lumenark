# lumenark: tag = es
# lumenark: autonym = Español
# lumenark: script = Latn
# lumenark: direction = ltr
# lumenark: origin = ai-assisted
# lumenark: review = unreviewed
# lumenark: technical = validated

# The main window title. The product name is not translated.
main-window-title = Lumenark

# The main window title of a development build, which uses its own catalog and
# settings. The suffix tells development builds apart.
main-window-title-development = Lumenark (desarrollo)

# The title of the app-owned startup error dialog. Native buttons and window
# chrome follow the operating system, not this catalog.
startup-error-title = Lumenark

# The message wrapper of the app-owned startup error dialog.
# { $technical-details } is the raw, untranslated diagnostic of the operating
# system or a library. It is identified as technical details and is never
# claimed as translated.
startup-error-description = Lumenark tuvo que cerrarse: { $technical-details }

# Application shell and status foundation. Product names, credit names,
# license identifiers, URLs, paths, and raw diagnostics are not translated.
status-ready = Listo
# { $technical-details } is why the graphics card cannot be used.
status-uses-cpu = Usando el renderizador de CPU más lento ({ $technical-details })
status-without-effect = El efecto «{ $name }» no se puede usar: { $technical-details }
error-folder-open = No se pudo abrir la carpeta: { $technical-details }
status-with-technical-details = { $status } — { $technical-details }
app-version = Versión { $version }
settings-label = Ajustes
shortcut-hint = { $action } ({ $shortcut })
menu-settings = Ajustes…
menu-plugins = Complementos…
menu-galleries = Galerías…
menu-shared-projects = Proyectos compartidos…
menu-import-history = Historial de importación…
menu-assistant-changes = Cambios de asistentes…
menu-catalog-backup = Copia de seguridad del catálogo…
menu-about = Acerca de…
menu-exit = Salir
menu-tooltip = Menú
module-library = Biblioteca
module-develop = Revelar
module-export = Exportar
module-print = Imprimir
module-export-hint-library = Selecciona primero las fotos a exportar
module-export-hint-photo = Abre primero una foto
about-title = Acerca de Lumenark
about-credits = Créditos
about-license = Licencia:
about-home-page = Página principal
device-lost-saved = La tarjeta gráfica dejó de responder y Lumenark debe cerrarse. Tus ediciones están guardadas. Inicia Lumenark de nuevo.
device-lost-unsaved = La tarjeta gráfica dejó de responder y Lumenark debe cerrarse. Tus últimas ediciones no se pudieron guardar. Inicia Lumenark de nuevo.
exit-save-error = Tus últimas ediciones no se pudieron guardar: { $technical-details }
status-photo-count = { $count ->
    [one] { $count } foto
   *[other] { $count } fotos
}
status-video-opened = El video está abierto en el reproductor predeterminado
error-video-play = No se pudo reproducir el video: { $technical-details }
error-thumbnail-create = No se pudo crear la miniatura: { $technical-details }
error-catalog-read = No se pudo leer el catálogo: { $technical-details }
status-other-edits = { $author } también editó esta foto. Esas ediciones están en el historial
status-other-edits-assistant = Un asistente también editó esta foto. Esas ediciones están en el historial
status-edits-saved-again = Las ediciones se guardan de nuevo
error-edits-save-retry = No se pudieron guardar las ediciones, reintentando: { $technical-details }
status-shared-photo-read-only = No puedes editar esta foto de un proyecto compartido. Crea una copia virtual para editarla
error-edits-read = No se pudieron leer las ediciones: { $technical-details }
error-soft-proof = La prueba de color está desactivada: { $technical-details }

# A damaged library. Paths and raw diagnostics are values.
recovery-checking = Comprobando la biblioteca…
recovery-repairing = Reparando la biblioteca. Esto puede tardar unos minutos…
recovery-replacing = Abriendo la biblioteca…
# { $kind } is a stable structured-kind key from BackupErrorInfo. The raw
# branch is an unstructured diagnostic and remains verbatim technical details.
# Every branch keeps the legacy "Details: " wrapper byte-identical.
recovery-reason = { $kind ->
    [restore-from-itself] Details: Este archivo es el catálogo mismo. Elige una copia de seguridad
    [backup-missing] Details: La copia de seguridad desapareció: { $path }
    [damaged-copy] Details: La copia difiere del archivo original
    [catalog-unsupported-version] Details: La versión del esquema del catálogo { $found } es más reciente que la versión compatible { $supported }
    [catalog-not-found] Details: Catálogo no encontrado en la ruta: { $path }
    [catalog-in-use] Details: El catálogo está en uso
    [catalog-damaged] Details: El catálogo está dañado: { $technical-details }
   *[raw] Details: { $technical-details }
}
recovery-damaged-title = Tu biblioteca está dañada
recovery-damaged-text = Una parte del archivo con tu biblioteca y ediciones no se puede leer. Tus fotos no están afectadas. Lumenark puede intentar repararlo y conserva el archivo dañado.
recovery-damaged-open = Puedes continuar sin repararlo, pero pueden faltar fotos, el daño puede empeorar y lo que cambies ahora puede perderse.
recovery-wait = Para repararlo, espera a que terminen las importaciones, exportaciones y otras tareas.
recovery-repair = Intentar reparar
recovery-show-backups = Mostrar copias de seguridad…
recovery-not-now = Ahora no
recovery-close = Cerrar Lumenark
recovery-try-again = Reintentar
recovery-incomplete-title = La biblioteca solo se puede reparar parcialmente
recovery-saved-photos = { $count ->
    [one] Se puede salvar { $count } foto.
   *[other] Se pueden salvar { $count } fotos.
}
recovery-lost-photos = { $count ->
    [one] Al menos { $count } foto se pierde de la biblioteca. Su archivo no está afectado y puedes importarla de nuevo.
   *[other] Al menos { $count } fotos se pierden de la biblioteca. Sus archivos no están afectados y puedes importarlas de nuevo.
}
recovery-lost-edits = { $count ->
    [one] { $count } foto vuelve a ediciones anteriores o no tiene ninguna.
   *[other] { $count } fotos vuelven a ediciones anteriores o no tienen ninguna.
}
recovery-lost-others = { $count ->
    [one] Al menos { $count } otra entrada se pierde, como un paso del historial, una carpeta o una palabra clave.
   *[other] Al menos { $count } otras entradas se pierden, como pasos del historial, carpetas o palabras clave.
}
recovery-left-projects = Los proyectos compartidos se desconectan para que no se elimine nada para los demás. Puedes volver a unirte.
recovery-lost-files = Archivos de las fotos perdidas
recovery-copy-files = Copiar lista
recovery-backup = La última copia de seguridad buena es del { $time }, con { $count ->
    [one] { $count } foto.
   *[other] { $count } fotos.
}
recovery-no-backup = No hay ninguna copia de seguridad buena en la carpeta de copias.
recovery-kept = El archivo dañado se conserva, elijas lo que elijas.
recovery-use-repaired = Usar la biblioteca reparada
recovery-restore = Restaurar esta copia de seguridad
recovery-failed-title = La biblioteca no se puede reparar
recovery-empty = Empezar con una biblioteca vacía…
recovery-empty-title = ¿Empezar con una biblioteca vacía?
recovery-empty-text = Las fotos se quedan donde están y puedes importarlas de nuevo. La nueva biblioteca no tiene tus ediciones, valoraciones, carpetas y palabras clave. El archivo dañado se conserva.
recovery-empty-accept = Empezar vacía
recovery-status-repaired = La biblioteca está reparada y no se encontró ninguna pérdida. Tiene { $count ->
    [one] { $count } foto.
   *[other] { $count } fotos.
} El archivo dañado se conserva como { $path }
recovery-status-replaced = La biblioteca está lista. El archivo dañado se conserva como { $path }

# Settings window, language selector, and literals owned by settings/window.rs.
# Text inside child settings pages is migrated with those pages.
settings-window-title = Ajustes
settings-page-general = General
settings-page-appearance = Apariencia
settings-page-import = Importación
settings-page-metadata = Metadatos
settings-page-collaboration = Colaboración
settings-page-color = Pantalla e impresión
settings-page-pen = Pluma y tableta
settings-page-export = Exportación
settings-page-codecs = Códecs

# Codec settings. Provider/library names and versions stay raw at call sites.
# Availability and operation use stable domain keys.
codec-availability = { $status ->
    [built-in] Integrado
    [installed] Instalado
    [fallback] Alternativa de compatibilidad
    [not-offered] No ofrecido
   *[missing] Falta
}
codec-operation = { $operation ->
    [opening] Abriendo
   *[exporting] Exportando
}
codec-provider-built-in = Integrado
codec-provider-original-file-copy = Copia del archivo original
# { $provider } is a raw technical library name, never translated.
codec-provider-bundled = Incluido: { $provider }
# This registry hint was historically the same bytes on every OS. Do not
# substitute the Library's intentionally OS-specific HEIC guidance.
codec-missing-heic-registry = Las fotos HEIC necesitan libheif con un decodificador para HEVC. En Fedora, instala libheif-freeworld desde RPM Fusion; en Ubuntu y Debian, libheif1 y libheif-plugin-libde265. Luego reinicia la aplicación
# Known non-missing capability details. Missing guidance reuses the shared
# LibraryMissingCodec messages and their stable MissingCodecKind mapping.
codec-detail = { $detail ->
    [always-available] Siempre disponible
    [installed] Instalado
    [jxl-installed] Instalado. No se admiten animación, CMYK ni colores directos
    [avif-installed] Instalado. La exportación HDR de 10 bits usa el codificador incluido
    [avif-fallback] Alternativa de compatibilidad: no se encontró un codificador AV1 del sistema. La exportación HDR de 10 bits siempre usa el codificador incluido
    [dng-copy] La exportación DNG copia el archivo original
    [not-offered] Esta operación no se ofrece
    [jxl-export-not-offered] No se ofrece la exportación JPEG XL
    [heic-export-not-offered] No se ofrece la exportación HEIC
    [raw-export-not-offered] No se ofrece la exportación RAW; exporta a JPEG, PNG, TIFF, WebP o AVIF
    [video-opening-not-offered] Los videos se guardan junto a las fotos; otros programas los reproducen
   *[video-export-not-offered] No se ofrece la exportación de video
}
codec-format-video = Video
# The legacy English description contains literal backslash-n sequences, not
# newline characters. The Fluent string literals preserve those exact bytes.
codec-settings-description = Las fotos JPEG, PNG, TIFF y RAW están integradas. HEIC, AVIF, WebP y JPEG XL usan las bibliotecas de códecs instaladas en este equipo, así que lo que se abre depende de lo que esté instalado. Apple ProRAW tiene su propio decodificador JPEG XL dentro de Lumenark y no necesita libjxl. Después de instalar un códec, pulsa Reescanear.
codec-settings-rescan = Reescanear
codec-settings-rescan-hint = Volver a cargar las bibliotecas de códecs, por ejemplo después de instalar una
codec-settings-rescan-status = Las bibliotecas de códecs se escanearon de nuevo
codec-settings-format-header = Formato
codec-settings-operation-header = Operación
codec-settings-status-header = Estado
codec-settings-provider-header = Proveedor y guía
settings-page-backup = Copia de seguridad
settings-page-ai = IA
settings-page-plugins = Complementos
settings-page-shortcuts = Atajos
settings-metadata-creator = Creador y derechos de autor
settings-metadata-custom-fields = Campos personalizados
settings-metadata-custom-templates = Plantillas para campos personalizados
settings-metadata-sidecars = Archivos laterales XMP
settings-color-screen = Colores de la pantalla
settings-color-hdr = Alto rango dinámico
settings-color-soft-proof = Prueba de color
settings-export-defaults-hint = Son las mismas opciones que en Exportar. Se usan para cada foto que se exporta sin una preajuste.
language-title = Idioma
language-system-default = Predeterminado del sistema
catalog-label-source = { $autonym } · Fuente
catalog-label-ai-draft = { $autonym } · Borrador de IA
catalog-label-ai-assisted-reviewed = { $autonym } · Asistido por IA · revisado
catalog-label-unreviewed = { $autonym } · Sin revisar
catalog-label-reviewed = { $autonym } · Revisado
language-catalog-not-loaded = No se pudo cargar el catálogo «{ $requested }».
language-explicit-fallback = «{ $requested }» no está disponible; usando { $active-name } ({ $active-tag }).
language-explicit-matched = «{ $requested }» coincide con { $active-name } ({ $active-tag }).
language-system-fallback = Ningún idioma del sistema coincide con un catálogo instalado; usando { $active-name } ({ $active-tag }).
# The button opens the folder where users put language files.
language-open-folder = Abrir carpeta de idiomas
language-open-folder-hint = Pon los archivos de idioma (.ftl) en esta carpeta para añadir o corregir un idioma, y luego elige el idioma de nuevo
language-progress = { $translated } de { $total } textos están traducidos. Para los demás se usa el inglés.
# { $file } is the name of a language file, and { $technical-details } the untranslated reason.
language-file-broken = «{ $file }» no se puede usar: { $technical-details }
language-file-says-english = «{ $file }» todavía dice que es inglés. Cambia las líneas de su encabezado que empiezan con «# lumenark:»
language-file-right-to-left = «{ $file }» no se puede usar: Lumenark aún no puede mostrar texto de derecha a izquierda
language-file-outdated = { $count ->
    [one] «{ $file }» tiene 1 texto que no coincide con esta versión de Lumenark. Para él se usa el inglés.
   *[other] «{ $file }» tiene { $count } textos que no coinciden con esta versión de Lumenark. Para ellos se usa el inglés.
}
language-system-effective = Idioma efectivo: { $active-name } ({ $active-tag }).
settings-profiles-title = Perfil de ajustes
settings-profiles-description = Diferentes conjuntos de ajustes, por ejemplo para casa y para un estudio.
settings-start-with = Empezar con
settings-show-filmstrip = Mostrar la tira de película debajo de la foto
settings-read-ahead = Leer la foto siguiente y anterior por adelantado
settings-read-ahead-hint = Se abren más rápido, pero necesitan hasta 1 GB de memoria
settings-histogram = Histograma
histogram-brightness = Luz
settings-show-photo-map = Mostrar un mapa para fotos con ubicación
settings-map-privacy = El mapa viene de OpenStreetMap, que puede ver qué área miras. Sin el mapa, Lumenark no contacta con él y aun así muestra las coordenadas y el lugar.
settings-restore-panel-layout = Restaurar disposición de paneles
settings-restore-panel-layout-hint = Vuelve a poner los paneles junto a la foto donde estaban al principio
status-panels-restored = Los paneles volvieron a sus primeros lugares
settings-interface-title = Interfaz
settings-reset-interface = Restablecer interfaz…
settings-reset-interface-hint = Volver a como se veía Lumenark cuando lo iniciaste por primera vez
settings-reset-confirmation = Esto restablece el tema, el tamaño del texto, los paneles y sus tamaños, la tira de película, el histograma, el tamaño de las miniaturas, con qué empieza Lumenark y el idioma a Predeterminado del sistema. Los cambios del tema que no guardaste se pierden.
settings-reset-preserved = Las fotos, ediciones, temas guardados, perfiles de ajustes, atajos y todos los demás ajustes se conservan.
settings-reset-confirm = Restablecer
dialog-cancel = Cancelar
status-interface-reset = La interfaz se ve como al principio
settings-import-description = Lo que se sugiere al importar fotos. Puedes cambiarlo cada vez.
settings-import-photos = Importar fotos
settings-new-raw = Fotos RAW nuevas
settings-sharpen-new-raw = Empezar con enfoque y reducción de ruido
settings-sharpen-new-raw-hint = Las cámaras hacen lo mismo con sus fotos JPEG. La reducción de ruido depende del valor ISO. Las fotos que ya están en la biblioteca no cambian.
settings-correct-lens-new-raw = Empezar con un objetivo corregido
settings-correct-lens-new-raw-hint = Usa la base de datos de objetivos o lo que la cámara guardó en la foto. Las fotos que ya están en la biblioteca no cambian.
settings-watched-folder = Carpeta vigilada
settings-files = Archivos
settings-tethered-sessions = Sesiones conectadas

# Settings profiles. Profile names, setting names, paths, and missing-item
# diagnostics are values, not translated fragments.
profile-save-as-menu = Guardar como perfil…
profile-none = Ninguno
profile-selected-changed = { $name } (cambiado)
profile-no-profiles = Aún no hay perfiles
profile-save-as = Guardar como…
profile-save-as-hint = Guardar todos los ajustes y la disposición de los paneles bajo un nombre
profile-import = Importar…
profile-import-hint = Añadir un perfil desde un archivo y usarlo
profile-undo-switch = Deshacer cambio
profile-undo-switch-hint = Recuperar los ajustes que tenías antes
profile-always-start = Empezar siempre con este perfil
profile-always-start-hint = Los cambios de los ajustes solo se conservan si actualizas el perfil
profile-name-hint = Nombre
profile-rename = Renombrar
profile-rename-menu = Renombrar…
profile-replace = Reemplazar
profile-save = Guardar
status-profile-previous-restored = Los ajustes anteriores están de vuelta
status-profile-renamed = Perfil renombrado a «{ $name }»
status-profile-deleted = Perfil «{ $name }» eliminado
status-profile-start-with = Lumenark empieza con el perfil «{ $name }»
status-profile-start-last = Lumenark empieza con los últimos ajustes
error-profile-use = No se pudo usar el perfil: { $technical-details }
profile-rejected-settings = Esta versión de Lumenark no puede usar: { $names }
error-profile-save = No se pudo guardar el perfil: { $technical-details }
status-profile-applied = Se usan los ajustes de «{ $name }»
status-profile-saved = Perfil «{ $name }» guardado
error-profiles-save = No se pudieron guardar los perfiles: { $technical-details }
status-profile-exported = Exportado a { $path }
error-profile-export = No se pudo exportar el perfil: { $technical-details }
error-profile-import = No se pudo importar el perfil: { $technical-details }
status-profile-imported = Perfil «{ $name }» importado
profile-import-missing-header = No está en este equipo, así que tu propio ajuste se conserva:
# Settings-profile import missing-path problems. { $kind } is the stable
# MissingPathKind key selecting the branch; { $path } is the raw user path,
# never translated. Each branch renders "{label}: { $path }" byte-identical
# to the previous services Display format.
profile-import-missing-path = { $kind ->
    [screen-profile] Perfil de color de la pantalla: { $path }
    [soft-proof-profile] Perfil para prueba de color: { $path }
    [export-color-profile] Perfil de color para exportaciones: { $path }
    [export-folder] Carpeta para exportaciones: { $path }
    [import-folder] Carpeta para importaciones: { $path }
    [watched-folder] Carpeta vigilada: { $path }
    [watched-destination] Carpeta para fotos de la carpeta vigilada: { $path }
    [tether-folder] Carpeta para conexión: { $path }
   *[profile-import-missing-path-raw] { $path }
}
profile-update = Actualizar
profile-update-hint = Guardar los ajustes actuales en «{ $name }»
profile-update-disabled-hint = Los ajustes son los mismos que en el perfil
profile-more = Más
profile-export-menu = Exportar…
profile-export-hint = Guardarlo como archivo para otro equipo. Contiene tus textos de creador y derechos de autor y los nombres de carpetas, pero no los ajustes de las copias de seguridad
profile-delete = Eliminar
profile-delete-hint = Los ajustes actuales se quedan como están
profile-file-filter = Perfiles de ajustes

# Common black-point, soft-proof, and watermark controls. ICC/RGB/CMYK and
# "version 4" are technical tokens. Enum keys are stable app-side values.
settings-black-point-compensation = Compensación de punto negro
settings-black-point-compensation-hint = Aclara un poco las sombras, porque ninguna impresión es tan oscura como una pantalla. Sin ella, se pierden detalles en sombras muy oscuras. Las tablas perceptuales de perfiles nuevos (versión 4) siempre lo hacen.
settings-soft-proof-enabled = Mostrar la foto como se vería impresa
settings-soft-proof-no-profile = Perfil: Ningún perfil
settings-soft-proof-profile = Perfil: { $file-name }
settings-soft-proof-profile-hint = El perfil ICC de la impresora y el papel, para RGB o CMYK
file-filter-color-profiles = Perfiles de color
settings-soft-proof-intent = Intención
rendering-intent = { $intent ->
   *[perceptual] Perceptual
    [relative-colorimetric] Colorimétrico relativo
}
settings-gamut-warning = Aviso de gama
settings-gamut-warning-hint = Resalta los colores que la impresora no puede reproducir.
settings-watermark-enabled = Marca de agua al exportar
settings-watermark-enabled-hint = Se aplica a cada exportación. Una marca de agua de proyecto anula esta.
settings-watermark-text = Texto
settings-watermark-position = Posición
settings-watermark-size = Tamaño
settings-watermark-size-value = { $scale } del ancho
settings-watermark-opacity = Opacidad
settings-watermark-color = Color
watermark-position = { $position ->
   *[top-center] Arriba centro
    [top-left] Arriba izquierda
    [top-right] Arriba derecha
    [center-left] Centro izquierda
    [center] Centro
    [center-right] Centro derecha
    [bottom-left] Abajo izquierda
    [bottom-center] Abajo centro
    [bottom-right] Abajo derecha
}
watermark-color = { $color ->
   *[white] Blanco
    [black] Negro
}

# Assistant and before/after compare feedback. Zero uses a separate complete
# message because English plural rules have no numeric zero category.
status-assistant-changed-library = Un asistente cambió la biblioteca
status-assistant-changed = { $count ->
    [one] Un asistente cambió una foto
   *[other] Un asistente cambió { $count } fotos
}
status-assistant-edited-photo = { $author } editó esta foto. Puedes deshacerlo
status-assistant-edited-photo-default = Un asistente editó esta foto. Puedes deshacerlo
error-assistant-read-edits = No se pudieron leer las ediciones hechas en otra parte: { $technical-details }
error-edited-elsewhere = La foto se editó en otro lugar al mismo tiempo
settings-assistants-title = Asistentes
settings-assistants-description = Los asistentes con MCP, como Claude, pueden importar fotos, buscar en tu biblioteca, y valorar y editar fotos. También funciona mientras Lumenark está abierto.
settings-assistants-allow-changes = Permitir cambios
settings-assistants-allow-changes-hint = Los asistentes nunca pueden eliminar fotos ni cambiar los archivos originales
settings-assistants-install-instructions = Añade esto a los ajustes MCP de tu asistente y reinícialo:
action-copy = Copiar
status-assistant-settings-copied = Ajustes copiados para tu asistente
settings-assistants-privacy = Los asistentes pueden enviar lo que ven a su proveedor, también vistas previas de fotos.
settings-assistants-show-changes-hint = Lo que hicieron los asistentes en esta biblioteca
settings-assistants-show-changes = Mostrar cambios…
status-compare-on = Comparación antes/después activada — arrastra el divisor
status-compare-off = Comparación antes/después desactivada

# Opening photos and reports. Paths, filenames, preset names, author/field
# names, and raw diagnostics are values. Report keys are stable app values.
file-filter-photos = Fotos
error-open-photo = No se pudo abrir la foto: { $technical-details }
status-opening-photo = Abriendo { $path }…
status-needs-original = Esto necesita el original, que está en otro equipo y aún no está aquí
error-open-image = No se pudo abrir la imagen: { $technical-details }
status-photo-loaded = Cargado: { $filename } ({ $width }x{ $height })
status-photo-loaded-foreign-edits = Cargado: { $filename } ({ $width }x{ $height }). Se encontraron ediciones externas: { $fields }. Los campos globales compatibles se importan cuando son compatibles
opening-report-title = { $report-kind ->
   *[develop] Compatibilidad de revelado para { $filename }
    [combined] Informes de importación para { $filename }
    [comments] Problemas de importación de comentarios para { $filename }
}
status-project-preset-applied = Preajuste de proyecto «{ $preset-name }» aplicado
error-open-compare-photo = No se pudo abrir la foto de comparación: { $technical-details }
dialog-edits-save-confirm = Tus últimas ediciones no se pudieron guardar: { $technical-details }{ "\u000A\u000A" }¿Continuar y perderlas?
error-file-missing = Falta el archivo o su unidad no está conectada: { $path }
error-photo-missing = Falta la foto o su unidad no está conectada
error-file-changed = Otro programa cambió el archivo después de su importación: { $path }
error-project-folder-not-found = No se encontró en el disco la carpeta del proyecto «{ $project }»: { $path }. Conecta su unidad o elige otra carpeta en los ajustes del proyecto
error-image-not-in-catalog = La foto no está en el catálogo: { $image }

# Structured service errors: file operations, backup, destination, camera, and
# import/job state. Paths, camera names, and version numbers are values.
error-backup-missing = La copia de seguridad desapareció: { $path }
error-restore-from-itself = Este archivo es el catálogo mismo. Elige una copia de seguridad
error-damaged-copy = La copia difiere del archivo original
error-would-overwrite-original = Se rechaza sobrescribir una imagen original: { $path }
error-destination-exists = El archivo de destino ya existe: { $path }
error-destination-required = Las fotos en una cámara o tarjeta de memoria deben copiarse a una carpeta
error-folder-missing = Esta carpeta no existe: { $path }
error-source-missing = Falta la carpeta de origen o su unidad no está conectada: { $path }
error-destination-missing = Falta la carpeta de destino o su unidad no está conectada: { $path }
error-copy-changed = La biblioteca tiene esta foto, pero falta su archivo o fue cambiado: { $path }
error-camera-locked = La cámara no muestra fotos. Desbloquéala y permite el acceso a archivos si lo pide
error-camera-in-use = Otro programa usa la cámara. Cierra los programas que muestran sus fotos y conéctala de nuevo
error-camera-not-allowed = El sistema no permite el acceso a la cámara
error-camera-disconnected = Se perdió la conexión con la cámara
error-camera-missing = Esta cámara no está conectada: { $camera }. Conéctala y enciéndela, luego continúa
error-photo-not-on-camera = La foto ya no está en la cámara
error-job-missing = Esta importación ya no existe
error-job-running = Esta importación ya está en curso
error-job-not-startable = Esta importación está completa
error-job-version = Esta importación fue guardada por otra versión de la aplicación (formato { $version })

# Remaining structured service errors. Paths, preset/camera names, and
# pre-formatted numbers are values. { $technical-details } is the raw,
# untranslated diagnostic payload of a mixed variant; it is identified as
# technical details and is never claimed as translated.
error-still-shared = El proyecto todavía está compartido
error-no-camera-jpeg = Esta foto no tiene un JPEG de la cámara
error-destination-on-camera = La carpeta de destino está en una cámara o tarjeta de memoria
error-camera-not-watchable = Solo se pueden vigilar carpetas, no cámaras
error-relative-destination = La carpeta de destino necesita una ruta completa
error-nested-rule = Una carpeta inteligente no puede basarse en otra carpeta inteligente
error-no-repair-source = No hay otra parte de la foto que sea lo suficientemente grande. Usa un tamaño menor
error-repair-not-found = La reparación ya no existe
error-unknown-denoise-network = El ruido de esta foto se eliminó con una versión más reciente de la aplicación
error-cancelled = Cancelado
error-no-subject = Ningún sujeto destaca ahí. Dibuja el cuadro más cerca de él o usa el pincel
error-no-people = Esto no se encontró en la foto. Las personas deben ser lo suficientemente grandes y visibles
error-no-faces = No se encontraron caras en la foto. Deben ser lo suficientemente grandes y visibles
error-no-sky = No se encontró cielo en esta foto. Usa el pincel o un degradado en su lugar
error-lens-profile-library-full = La biblioteca de perfiles de objetivo llegó a su límite de archivo o tamaño decodificado
error-no-lines = No hay suficientes líneas claras. Dibuja algunas a lo largo de paredes o bordes
error-nothing-to-group = No hay capas que agrupar
error-reimport-changed = El archivo lateral o el estado del catálogo cambiaron después de la vista previa de reimportación: { $path }. Vista previa de nuevo
error-file-of-other-photo = Este archivo pertenece a otra foto de la biblioteca: { $path }
error-different-file = Esta no es la misma foto, porque su contenido es diferente: { $path }
error-different-kind = Un archivo RAW y otro formato no pueden reemplazarse entre sí: { $path }
error-preset-missing = El preajuste de revelado «{ $preset }» ya no existe
error-camera-ambiguous = Hay varias cámaras de este modelo conectadas: { $camera }. Conecta solo la correcta
error-not-a-brush = El componente de máscara { $index } no es un pincel
error-mask-index-out-of-bounds = Índice de componente de máscara { $index } fuera de límites
error-layer-not-found = Capa no encontrada: { $layer }
error-not-a-group = La capa { $layer } no es un grupo
error-merged-not-added = La foto fusionada se guardó, pero no se pudo añadir a la biblioteca: { $technical-details } ({ $path })
error-camera-reported = La cámara informó de un error: { $technical-details }
error-job-store = No se pudo guardar el progreso de la importación: { $technical-details }
error-job-damaged = El archivo de esta importación está dañado: { $technical-details }
error-network = La red de IA falló: { $technical-details }
# Layer-template file problems. problem-kind selects the branch; problem-index,
# problem-name-debug (Rust {:?} format), problem-version, problem-expected,
# mask-kind, mask-width, and mask-height are raw payloads; technical-details is
# the raw wrapped diagnostic. The wrapper prefix "The template file cannot be
# used: " matches the previous ServiceError Display. The problem() prefix
# "template {index} {name:?}: " is baked into each applicable branch,
# byte-identical to the previous flattened strings.
error-template-file = El archivo de plantilla no se puede usar: { $problem-kind ->
    [no-templates-to-export] no hay plantillas que exportar
    [export-serialization] { $technical-details }
    [import-json-parse] { $technical-details }
    [import-deserialization] { $technical-details }
    [not-json-object] el archivo no es un objeto JSON
    [no-valid-format] el archivo no tiene un formato válido
    [wrong-file-kind] es otro tipo de archivo
    [no-valid-version] el archivo no tiene una versión válida
    [unsupported-version] versión de archivo de plantilla de capas no compatible { $problem-version }; se esperaba { $problem-expected }
    [no-template-array] el archivo no tiene una matriz de plantillas
    [no-templates] el archivo no contiene plantillas
    [template-not-object] la plantilla { $problem-index } no es un objeto JSON
    [template-unknown-fields] la plantilla { $problem-index } tiene campos desconocidos o faltantes
    [name-empty-or-whitespace] plantilla { $problem-index } { $problem-name-debug }: el nombre está vacío o tiene espacios alrededor
    [source-size-invalid] plantilla { $problem-index } { $problem-name-debug }: el tamaño de origen debe ser finito y positivo
    [mask-image] plantilla { $problem-index } { $problem-name-debug }: { $mask-kind ->
        [no-image] una máscara de sujeto no tiene imagen
        [not-an-object] la imagen de una máscara de sujeto no es un objeto
        [no-valid-width] una máscara de sujeto no tiene un ancho válido
        [no-valid-height] una máscara de sujeto no tiene una altura válida
        [invalid-dimensions] dimensiones de máscara de sujeto no válidas { $mask-width }×{ $mask-height }
        [no-valid-runs] una máscara de sujeto no tiene recorridos válidos
        [incomplete-run] una máscara de sujeto tiene un recorrido incompleto
        [invalid-value] una máscara de sujeto tiene un valor no válido
        [invalid-run-length] una máscara de sujeto tiene una longitud de recorrido no válida
        [too-large] una máscara de sujeto es demasiado grande
        [runs-dont-match-dimensions] los recorridos de una máscara de sujeto no coinciden con sus dimensiones
        [expanded-masks-too-large] las máscaras expandidas son demasiado grandes
        [expanded-masks-exceed-limit] las máscaras de sujeto expandidas superan 64 MiB
       *[mask-image-raw] { $technical-details }
    }
    [edit-graph-parse] plantilla { $problem-index } { $problem-name-debug }: { $technical-details }
    [settings-outside-layers] plantilla { $problem-index } { $problem-name-debug }: el grafo de edición contiene ajustes fuera de la pila de capas
    [no-layers] plantilla { $problem-index } { $problem-name-debug }: la plantilla no contiene capas
    [layer-count-mismatch] plantilla { $problem-index } { $problem-name-debug }: el número de capas no coincide con su grafo de edición
    [edit-graph-validation] plantilla { $problem-index } { $problem-name-debug }: { $technical-details }
   *[template-file-raw] { $technical-details }
}
error-look-file = «{ $name }» no se puede usar: { $technical-details }
error-lens-profile-file = «{ $name }» no se puede usar como perfil de objetivo: { $technical-details }
error-invalid-parameter = Parámetro no válido: { $technical-details }

# UI-displayed ImageError variants. Paths, format/operation names, and
# pre-formatted numbers are values. { $technical-details } is the raw,
# untranslated diagnostic payload of a mixed variant; it is identified as
# technical details and is never claimed as translated. Only variants with a
# verified mapper-routed UI display path are mapped; internal/log-only/MCP-only
# diagnostics keep the raw fallback. error-image-raw is displayed through the
# ServiceError::Merge delegation (MergeError::Image first-phase);
# ServiceError::Image does not display Raw directly today.
error-image-decode = No se pudo decodificar la imagen en { $path }: { $technical-details }
error-image-heif = No se pudo abrir { $path }: { $technical-details }
error-image-codec = No se pudo { $operation } { $format } en { $path }: { $technical-details }
error-image-unsupported-format = Formato de imagen no compatible: { $format }
error-image-lens-correction = La corrección de objetivo está fuera del rango numérico compatible
error-image-io = Error de E/S: { $technical-details }
error-image-invalid-dimensions = Dimensiones de imagen no válidas: { $width }x{ $height }
error-image-raw = No se pudo leer el archivo RAW { $path }: { $technical-details }

# UI-displayed MergeError variants. { $name } is the file name only, with the
# same file_name fallback as the previous Display (merge.rs:101-103), so the
# output stays byte-identical. { $technical-details } is the raw, untranslated
# diagnostic payload of a mixed variant. Only variants with a verified
# mapper-routed UI display path are mapped; Cancelled keeps the raw fallback
# because the app guard at merge_window.rs:210-212 discards the error when the
# same progress object is cancelled and shows library-status-merging-stopped
# instead. MergeError::Image delegates to the ImageError messages above.
error-merge-count = Elige de 2 a { $count } fotos
error-merge-not-raw = Solo se pueden fusionar fotos RAW. { $name } no lo es
error-merge-other-camera = { $name } es de otra cámara
error-merge-other-size = { $name } tiene otro tamaño
error-merge-unknown-exposure = { $name } no indica cómo se expuso
error-merge-other-scene = { $name } muestra algo diferente a las otras fotos
error-merge-same-exposure = Las fotos tienen la misma exposición
error-merge-other-focal-length = { $name } se tomó con otra distancia focal
error-merge-no-overlap = { $name } no se superpone lo suficiente con las otras fotos
error-merge-moved = Las fotos no encajan entre sí. La cámara puede haberse movido a otro lugar entre ellas
error-merge-write = No se pudo guardar la foto fusionada: { $technical-details }

# UI-displayed CatalogError variants. { $path } and { $name } are raw values;
# { $found } and { $supported } are pre-formatted numbers; { $technical-details }
# is the raw, untranslated diagnostic payload of a mixed variant. Only variants
# with a verified mapper-routed UI display path are mapped; AlreadyExists,
# InUse, Io, and Audit keep the raw fallback. The five custom-metadata variants
# stay owned by the custom-metadata messages. CatalogError::Edits(CoreError)
# messages bake in the "Cannot read or write edits: " wrapper prefix.
error-catalog-database = Error de base de datos: { $technical-details }
error-catalog-not-found = Catálogo no encontrado en la ruta: { $path }
error-catalog-unsupported-version = La versión del esquema del catálogo { $found } es más reciente que la versión compatible { $supported }
error-catalog-name-exists = El nombre { $name } ya se usa aquí
error-catalog-entry-not-found = Carpeta o palabra clave no encontrada en el catálogo
error-catalog-inside-itself = Nada se puede mover dentro de sí mismo
error-catalog-smart-folder = Una carpeta inteligente contiene las fotos que coinciden con su regla, nada más
error-catalog-project-nesting = Un proyecto debe quedarse en el nivel superior, no se puede mover a una carpeta
error-catalog-rule = No se puede leer ni escribir la regla de una carpeta inteligente: { $technical-details }
error-catalog-invalid-keyword = Una palabra clave necesita un nombre sin /
error-catalog-damaged = El catálogo está dañado: { $technical-details }
error-catalog-invalid-comment = Comentario no válido: { $technical-details }
error-catalog-edits-serialization = No se pueden leer ni escribir las ediciones: Error de serialización: { $technical-details }
error-catalog-edits-unsupported-edit-version = No se pueden leer ni escribir las ediciones: Las ediciones usan la versión de formato { $found }, pero esta aplicación admite hasta { $supported }
error-catalog-edits-unsupported-capture-time-version = No se pueden leer ni escribir las ediciones: Los detalles de tiempo de captura usan la versión { $found }, pero esta aplicación admite { $supported }
error-catalog-edits-invalid-capture-time-details = No se pueden leer ni escribir las ediciones: Detalles de tiempo de captura no válidos: { $technical-details }

# UI-displayed CoreError variants arriving through ServiceError::Template(CoreError).
# These messages bake in the "The template cannot be used: " wrapper prefix.
# Only Serialization and UnsupportedEditVersion have verified mapper-routed UI
# paths (layer_templates.rs:339, :429, :492); all other inner variants keep the
# raw fallback.
error-template-serialization = La plantilla no se puede usar: Error de serialización: { $technical-details }
error-template-unsupported-edit-version = La plantilla no se puede usar: Las ediciones usan la versión de formato { $found }, pero esta aplicación admite hasta { $supported }

# UI-displayed PeopleError variants. PeopleError has a single variant,
# Model(String): the outer structure maps here and { $technical-details } is
# the raw, untranslated payload string, identified as technical details and
# never claimed as translated. Only variants with a verified mapper-routed UI
# display path are mapped (develop/people_tool.rs:261,
# develop/repair_search.rs:332, develop/area_tools.rs:428,
# develop/layer_templates.rs:460, all via show_task_error); the services-side
# batch template path (develop/layer_template.rs:832-834) is log-only and
# stays raw.
error-people-model = Error al buscar en la foto: { $technical-details }

# Enlargement and progress of prints. "Print" is the module that puts photos on
# pages, for a printer or a PDF file. Paths and printer names are values.
print-enlarge = Ampliar con IA
print-enlarge-hint = Las fotos con menos píxeles que su impresión obtienen nuevos detalles de una red en este equipo, hasta cuatro veces el ancho. Tarda segundos por foto con tarjeta gráfica y minutos sin ella. La vista previa no lo muestra
print-enlarge-count = { $count ->
    [one] Amplía { $count } foto
   *[other] Amplía { $count } fotos
}
print-enlarge-none = Todas las fotos tienen suficientes píxeles para esta impresión
print-progress-photo = Foto { $current } de { $total }
print-progress-photo-part = Foto { $current } de { $total }, { $percent }%
print-progress-pages = Preparando las páginas
print-cancel = Cancelar
print-cancel-hint = Detener sin imprimir ni escribir un archivo
# A button in the status bar. It stops preparing the current print.
print-stop = Detener impresión
print-stopping = Deteniendo…
status-print-saved = Guardado en { $path }
status-print-sent = Enviado a { $printer }
status-print-stopped = La impresión se detuvo
error-print = Error al imprimir: { $technical-details }
error-printer-list = No se pudieron listar las impresoras: { $technical-details }
# The question when the app is closed while a print is prepared.
closing-print-title = Todavía se está preparando una impresión
closing-print-waiting = Lumenark se cierra después de la impresión
closing-print-hint = Si detienes ahora, no se imprime ni se guarda nada.

# Backup, restore, add-on reports, and Backup-owned closing dialogs. Paths,
# filenames, backup/add-on names, timestamps, and diagnostics are raw values.
backup-window-title = Copias de seguridad del catálogo
backup-content = Una copia de seguridad contiene tu biblioteca, todas las ediciones, preajustes y ajustes. También los looks importados, perfiles de cámara y objetivo, complementos y los perfiles de color que elegiste, pero no las fotos mismas.
backup-file-filter-catalogs = Catálogos
# { $interval } is a stable BackupInterval key.
backup-interval-name = { $interval ->
    [always] Cada vez
    [daily] Una vez al día
    [weekly] Una vez a la semana
   *[never] Nunca
}
backup-interval-hint = Solo si algo cambió desde la última copia de seguridad
# { $kind } is a stable BackupKind key.
backup-kind-name = { $kind ->
    [on-exit] Al cerrar
    [manual] Manual
    [before-restore] Antes de restaurar
   *[before-update] Antes de una actualización
}
# { $kind } is a stable AddOnKind key.
backup-add-on-kind-name = { $kind ->
    [look] Look
    [camera-profile] Perfil de cámara
   *[plugin] Complemento
}
# { $size } is the raw numeric readout, formatted before localization.
backup-size-kilobytes = { $size } KB
backup-size-megabytes = { $size } MB
backup-ask-when-closing = Preguntar al cerrar
backup-ask-me = Preguntarme
backup-and-keep = y conservar
backup-keep-hint = Las más antiguas se eliminan, excepto las que creas aquí
backup-folder-button = Carpeta…
backup-folder-hint = Elige una en otra unidad, por si esta falla
backup-default-folder = Predeterminada
backup-back-up-now = Hacer copia ahora
backup-no-backups = No hay copias de seguridad en esta carpeta.
backup-restore-button = Restaurar…
backup-restore-from-file = Restaurar desde archivo…
backup-restore-from-file-hint = Por ejemplo después de mudarse a otro equipo
backup-restore-page-button = Restaurar una copia de seguridad…
backup-progress = Haciendo copia de seguridad del catálogo…
backup-restoring-progress = Restaurando el catálogo…
backup-update-progress = Haciendo copia de seguridad de la biblioteca antes de actualizarla…
backup-status-backed-up = Copia guardada en { $path }
backup-status-updated = La biblioteca se actualizó para esta versión. Hay una copia en { $path }
backup-close-hub-recovery = Guarda el código de recuperación del Hub antes de cerrar Lumenark
backup-catalog-restore-hint = Restaura una copia de seguridad para continuar. Un catálogo dañado se conserva.
# Error messages use stable structured-kind keys. The raw branch is an
# unstructured diagnostic and remains verbatim technical details. Path,
# version, and diagnostic arguments are raw values, never translated prose.
backup-error-update = { $kind ->
    [restore-from-itself] Este archivo es el catálogo mismo. Elige una copia de seguridad
    [backup-missing] La copia de seguridad desapareció: { $path }
    [damaged-copy] La copia difiere del archivo original
    [catalog-unsupported-version] La versión del esquema del catálogo { $found } es más reciente que la versión compatible { $supported }
    [catalog-not-found] Catálogo no encontrado en la ruta: { $path }
    [catalog-in-use] El catálogo está en uso
    [catalog-damaged] El catálogo está dañado: { $technical-details }
   *[raw] { $technical-details }
}
backup-error-closing = { $kind ->
    [restore-from-itself] Este archivo es el catálogo mismo. Elige una copia de seguridad
    [backup-missing] La copia de seguridad desapareció: { $path }
    [damaged-copy] La copia difiere del archivo original
    [catalog-unsupported-version] La versión del esquema del catálogo { $found } es más reciente que la versión compatible { $supported }
    [catalog-not-found] Catálogo no encontrado en la ruta: { $path }
    [catalog-in-use] El catálogo está en uso
    [catalog-damaged] El catálogo está dañado: { $technical-details }
   *[raw] { $technical-details }
}
backup-error-create = { $kind ->
    [restore-from-itself] No se pudo hacer la copia del catálogo: Este archivo es el catálogo mismo. Elige una copia de seguridad
    [backup-missing] No se pudo hacer la copia del catálogo: La copia de seguridad desapareció: { $path }
    [damaged-copy] No se pudo hacer la copia del catálogo: La copia difiere del archivo original
    [catalog-unsupported-version] No se pudo hacer la copia del catálogo: La versión del esquema del catálogo { $found } es más reciente que la versión compatible { $supported }
    [catalog-not-found] No se pudo hacer la copia del catálogo: Catálogo no encontrado en la ruta: { $path }
    [catalog-in-use] No se pudo hacer la copia del catálogo: El catálogo está en uso
    [catalog-damaged] No se pudo hacer la copia del catálogo: El catálogo está dañado: { $technical-details }
   *[raw] No se pudo hacer la copia del catálogo: { $technical-details }
}
backup-error-list = { $kind ->
    [restore-from-itself] No se pudo leer la carpeta de copias: Este archivo es el catálogo mismo. Elige una copia de seguridad
    [backup-missing] No se pudo leer la carpeta de copias: La copia de seguridad desapareció: { $path }
    [damaged-copy] No se pudo leer la carpeta de copias: La copia difiere del archivo original
    [catalog-unsupported-version] No se pudo leer la carpeta de copias: La versión del esquema del catálogo { $found } es más reciente que la versión compatible { $supported }
    [catalog-not-found] No se pudo leer la carpeta de copias: Catálogo no encontrado en la ruta: { $path }
    [catalog-in-use] No se pudo leer la carpeta de copias: El catálogo está en uso
    [catalog-damaged] No se pudo leer la carpeta de copias: El catálogo está dañado: { $technical-details }
   *[raw] No se pudo leer la carpeta de copias: { $technical-details }
}
backup-error-restore = { $kind ->
    [restore-from-itself] El catálogo no se restauró: Este archivo es el catálogo mismo. Elige una copia de seguridad
    [backup-missing] El catálogo no se restauró: La copia de seguridad desapareció: { $path }
    [damaged-copy] El catálogo no se restauró: La copia difiere del archivo original
    [catalog-unsupported-version] El catálogo no se restauró: La versión del esquema del catálogo { $found } es más reciente que la versión compatible { $supported }
    [catalog-not-found] El catálogo no se restauró: Catálogo no encontrado en la ruta: { $path }
    [catalog-in-use] El catálogo no se restauró: El catálogo está en uso
    [catalog-damaged] El catálogo no se restauró: El catálogo está dañado: { $technical-details }
   *[raw] El catálogo no se restauró: { $technical-details }
}
backup-catalog-open-status = { $kind ->
    [restore-from-itself] Catálogo no disponible, las ediciones no se guardarán: Este archivo es el catálogo mismo. Elige una copia de seguridad
    [backup-missing] Catálogo no disponible, las ediciones no se guardarán: La copia de seguridad desapareció: { $path }
    [damaged-copy] Catálogo no disponible, las ediciones no se guardarán: La copia difiere del archivo original
    [catalog-unsupported-version] Catálogo no disponible, las ediciones no se guardarán: La versión del esquema del catálogo { $found } es más reciente que la versión compatible { $supported }
    [catalog-not-found] Catálogo no disponible, las ediciones no se guardarán: Catálogo no encontrado en la ruta: { $path }
    [catalog-in-use] Catálogo no disponible, las ediciones no se guardarán: El catálogo está en uso
    [catalog-damaged] Catálogo no disponible, las ediciones no se guardarán: El catálogo está dañado: { $technical-details }
   *[raw] Catálogo no disponible, las ediciones no se guardarán: { $technical-details }
}
backup-catalog-open-problem = { $kind ->
    [restore-from-itself] El catálogo no se puede abrir: Este archivo es el catálogo mismo. Elige una copia de seguridad
    [backup-missing] El catálogo no se puede abrir: La copia de seguridad desapareció: { $path }
    [damaged-copy] El catálogo no se puede abrir: La copia difiere del archivo original
    [catalog-unsupported-version] El catálogo no se puede abrir: La versión del esquema del catálogo { $found } es más reciente que la versión compatible { $supported }
    [catalog-not-found] El catálogo no se puede abrir: Catálogo no encontrado en la ruta: { $path }
    [catalog-in-use] El catálogo no se puede abrir: El catálogo está en uso
    [catalog-damaged] El catálogo no se puede abrir: El catálogo está dañado: { $technical-details }
   *[raw] El catálogo no se puede abrir: { $technical-details }
}
closing-backup-question = ¿Hacer copia del catálogo antes de cerrar?
closing-backup-accept = Hacer copia y cerrar
closing-backup-without = Cerrar sin copia
closing-backup-failed-title = No se hizo la copia del catálogo
closing-backup-close-anyway = Cerrar de todos modos
closing-export-title = Todavía se están exportando fotos
closing-export-waiting-current = Lumenark se cierra después de la foto actual
closing-export-waiting = Lumenark se cierra después de la exportación
closing-export-hint = Si detienes ahora, puedes continuar con el resto la próxima vez.
closing-work-finish = Terminar y luego cerrar
closing-work-stop = Detener y cerrar
closing-work-cancel-hint = No cerrar
updating-failed-title = No se hizo la copia de la biblioteca
updating-warning = Esta versión de Lumenark tiene que actualizar tu biblioteca. Las versiones anteriores no podrán abrirla después y sin una copia no puedes volver atrás.
updating-continue = Actualizar sin copia
updating-close = Cerrar Lumenark
# { $name } is a raw chosen filename; { $time } is a raw formatted timestamp.
backup-restore-file-question = ¿Restaurar { $name }?
backup-restore-list-question = ¿Restaurar la copia de seguridad del { $time }?
backup-restore-question-text = La biblioteca y todas las ediciones vuelven a como eran entonces. Los cambios desde entonces se pierden, a menos que restaures la copia que se crea ahora. Los archivos de fotos no cambian. El historial de importación se borra, también el de importaciones no terminadas.
backup-restore-accept = Restaurar
backup-restore-with-settings = Restaurar también ajustes y preajustes
backup-restore-with-settings-hint = También añade perfiles de color (ICC) que falten. Los ajustes de las copias se quedan como están
backup-restore-missing-add-ons = Los looks, perfiles de cámara y complementos que falten siempre se añaden.
# One complete message owns all restore-report punctuation and word order.
# Presence keys are stable: zero/nonzero, missing/other, and none/present.
# { $count } and { $added } are numeric plural operands. { $added } is only an
# aggregate count: these legacy aggregate branches do not claim per-kind counts.
# { $damaged } is a raw path; { $problem } is rendered from its own stable status.
backup-restore-summary = Catálogo restaurado, con { $count ->
    [one] { $count } foto
   *[other] { $count } fotos
}{ $damaged-kind ->
    [zero] { "" }
   *[nonzero] . El dañado se conserva como { $damaged }
}{ $settings-kind ->
    [missing] . La copia no contiene ajustes ni preajustes
   *[other] { "" }
}{ $problem-kind ->
    [none] { "" }
   *[present] . { $problem }
}{ $added-kind ->
    [zero] { "" }
   *[nonzero] . Añadido { $added ->
        [one] { $added } look, perfil o complemento
       *[other] { $added } looks, perfiles o complementos
    }
}
backup-settings-restore-failed = Los ajustes y preajustes no se restauraron: { $technical-details }
backup-add-ons-title = Algunas fotos pueden verse diferentes
backup-add-ons-missing-label = Las fotos usan estos, pero no están en este equipo:
backup-add-ons-missing-help = Importa looks y perfiles de cámara en «Looks» en Revelar, e instala complementos en los ajustes. Las fotos conservan sus ediciones y después se ven como antes.
backup-add-ons-failed-label = Estos están dañados en la copia o no se pudieron guardar:
backup-add-ons-other-versions-label = Estos complementos están instalados en otra versión, que se conservó:
backup-add-on-failure-look-list = la lista de looks
backup-add-on-failure-plugin-disabled-list = la lista de complementos desactivados
# Raw names and freshly rendered stable failure descriptions use these complete
# list messages. The recursive `rest` value is never cached.
backup-add-on-list-one = { $name }
backup-add-on-list-two = { $first }, { $second }
backup-add-on-list-many = { $first }, { $rest }

# Shared with the parent Import session; integration keeps one copy of each.
# { $technical-details } is a raw, untranslated diagnostic, identified as
# technical details and never claimed as translated.
technical-details = Detalles técnicos: { $technical-details }

# One foreign develop field issue. { $property } and { $value } are raw,
# untranslated values. { $kind } is a stable app-side key. { $value-kind } is
# "zero" without a value and "nonzero" with one; the punctuation is in
# placeables so no quotation marks render literally.
develop-field-issue = { $property }: { $kind ->
    [invalid-value] valor no válido
    [out-of-range] fuera del rango compatible
    [duplicate-property] propiedad duplicada
    [unsupported-process-version] versión de proceso no compatible
    [missing-process-version] falta la versión de proceso
    [conflicting-settings] ajustes en conflicto
    [native-graph-present] el grafo de edición nativo de Lumenark tiene prioridad
    [catalog-conflict] las ediciones del catálogo requieren confirmación explícita
   *[unsupported-field] campo de revelado no compatible
}{ $value-kind ->
    [zero] { "" }
   *[nonzero] { " (" }{ $value }{ ")" }
}

# Shared count messages; integration keeps one copy of each. Photo-only counts
# use status-photo-count above.
status-video-count = { $count ->
    [one] { $count } video
   *[other] { $count } videos
}
status-photo-and-video-count = { $photos ->
    [one] { $photos } foto
   *[other] { $photos } fotos
} y { $videos ->
    [one] { $videos } video
   *[other] { $videos } videos
}

# Generic action labels shared by several Library dialogs.
action-save = Guardar
action-add = Añadir
action-delete = Eliminar
action-edit = Editar
action-remove = Quitar
action-replace = Reemplazar
action-rename = Renombrar
action-change = Cambiar
action-stop = Detener
action-merge = Fusionar
library-stopping = Deteniendo…

# Library module: the view, grid, loupe, and compare. Filenames, paths, and
# raw diagnostics are values, not translated fragments.
library-error-read = No se pudo leer la biblioteca: { $technical-details }
library-error-change = No se pudo cambiar la biblioteca: { $technical-details }
library-status-opening-video = Abriendo { $filename } en el reproductor de video…
library-status-removed-from-folder = Quitado de la carpeta: { $count ->
    [one] { $count } foto
   *[other] { $count } fotos
}
library-status-keyword-removed = Palabra clave quitada: { $count ->
    [one] { $count } foto
   *[other] { $count } fotos
}
library-not-available = La biblioteca no está disponible. Aún puedes abrir fotos individuales.
library-open-photo = Abrir foto…
library-no-match = Ninguna foto coincide con el filtro.
library-no-photos-here = No hay fotos aquí. Arrastra algunas a una carpeta para añadirlas.
library-empty = Tu biblioteca está vacía
library-import-photos = Importar fotos…
library-copy-badge = Copia { $variant }
library-new-feedback-badge = 💬 { $count } nuevos
library-missing = Falta
library-open = Abrir
library-export = Exportar…
library-export-hint = Exportar las fotos seleccionadas
library-edits-menu = Ediciones
library-edits-menu-hint = Copiar y pegar ediciones, usar preajustes o restablecer
library-folders-menu = Carpetas
library-change-capture-time = Cambiar hora de captura…
library-change-capture-time-hint = Si el reloj de la cámara estaba mal
library-remove-from-library = Quitar de la biblioteca…
library-delete-from-disk = ⚠ Eliminar del disco…
library-delete-from-disk-hint = Mover los originales, los archivos laterales XMP y los acompañantes RAW+JPEG a la papelera del sistema. No es solo quitarlos del catálogo
library-open-hint-video = Reproducir este video en el reproductor predeterminado del sistema
library-open-hint-awaited = Mostrar la vista previa de esta foto
library-open-hint-edit = Editar esta foto
library-no-preview = Sin vista previa
library-missing-codec-heic = { $os ->
    [linux] Las fotos HEIC necesitan libheif con un decodificador para HEVC. En Fedora, instala libheif-freeworld desde RPM Fusion; en Ubuntu y Debian, libheif1 y libheif-plugin-libde265. Luego reinicia la aplicación
    [windows] Las fotos HEIC necesitan «HEIF Image Extensions» y «HEVC Video Extensions» de Microsoft Store. Luego reinicia la aplicación
    [macos] Las fotos HEIC necesitan un decodificador HEVC del sistema. Luego reinicia la aplicación
   *[other] Las fotos HEIC no se pueden abrir en este sistema
}
library-missing-codec-avif = { $os ->
    [linux] Las fotos AVIF necesitan libheif con un decodificador AV1. Instala libheif y su complemento decodificador de AV1 (los nombres de los paquetes varían según la distribución). Luego reinicia la aplicación
    [windows] Las fotos AVIF necesitan libheif con un decodificador AV1 instalado. Luego reinicia la aplicación
    [macos] Las fotos AVIF necesitan libheif con un decodificador AV1 instalado. Luego reinicia la aplicación
   *[other] Las fotos AVIF necesitan libheif con un decodificador AV1 instalado. Luego reinicia la aplicación
}
library-missing-codec-jxl = { $os ->
    [linux] Las fotos JPEG XL necesitan libjxl. En Fedora, instala libjxl; en Ubuntu y Debian, libjxl0.7 o libjxl0.11. Luego reinicia la aplicación
    [windows] Las fotos JPEG XL necesitan libjxl. Instala la biblioteca JPEG XL para tu sistema operativo, por ejemplo con Homebrew en macOS. Luego reinicia la aplicación
    [macos] Las fotos JPEG XL necesitan libjxl. Instala la biblioteca JPEG XL para tu sistema operativo, por ejemplo con Homebrew en macOS. Luego reinicia la aplicación
   *[other] Las fotos JPEG XL necesitan libjxl. Instala la biblioteca JPEG XL para tu sistema operativo, por ejemplo con Homebrew en macOS. Luego reinicia la aplicación
}
library-missing-codec-webp-decode = { $os ->
    [linux] Las fotos WebP necesitan libwebp. En Fedora, instala libwebp; en Ubuntu y Debian, libwebp7. Luego reinicia la aplicación
    [windows] Las fotos WebP necesitan libwebp. Instala la biblioteca WebP para tu sistema operativo, por ejemplo con Homebrew en macOS. Luego reinicia la aplicación
    [macos] Las fotos WebP necesitan libwebp. Instala la biblioteca WebP para tu sistema operativo, por ejemplo con Homebrew en macOS. Luego reinicia la aplicación
   *[other] Las fotos WebP necesitan libwebp. Instala la biblioteca WebP para tu sistema operativo, por ejemplo con Homebrew en macOS. Luego reinicia la aplicación
}
library-missing-codec-webp-export = { $os ->
    [linux] La exportación WebP necesita libwebp y libwebpmux. En Fedora, instala libwebp; en Ubuntu y Debian, libwebp7 y libwebpmux3. Luego reinicia la aplicación
    [windows] La exportación WebP necesita libwebp y libwebpmux. Instala las dos bibliotecas WebP para tu sistema operativo, por ejemplo con Homebrew en macOS. Luego reinicia la aplicación
    [macos] La exportación WebP necesita libwebp y libwebpmux. Instala las dos bibliotecas WebP para tu sistema operativo, por ejemplo con Homebrew en macOS. Luego reinicia la aplicación
   *[other] La exportación WebP necesita libwebp y libwebpmux. Instala las dos bibliotecas WebP para tu sistema operativo, por ejemplo con Homebrew en macOS. Luego reinicia la aplicación
}
library-not-for-videos = Esto solo funciona con fotos. Haz doble clic en un video para reproducirlo
library-back-to-grid = Volver a la cuadrícula (Esc)
library-no-reference-photo = Sin foto de referencia
library-loading = Cargando…
library-reference = Referencia
library-candidate = Candidata
library-previous-candidate = Candidata anterior (tecla flecha izquierda)
library-next-candidate = Candidata siguiente (tecla flecha derecha)
library-right-filename = Derecha: { $filename }
library-no-photo-selected = Ninguna foto seleccionada
library-back-to-grid-button = Volver a la cuadrícula
library-previous-photo = Foto anterior (tecla flecha izquierda)
library-next-photo = Foto siguiente (tecla flecha derecha)
library-position-of = { $position } de { $total }
library-grid = Cuadrícula
library-error-compare-preview = No se pudo actualizar la vista previa de comparación: { $technical-details }
library-error-preview-update = No se pudo actualizar la vista previa: { $technical-details }

# Library sidebar: places, folder and keyword trees, and their menus. Node
# names are user content and stay raw. { $shared } is "yes" or "no".
library-watch-folder = Observar una carpeta…
library-watch-folder-hint = Importar fotos nuevas en cuanto aparezcan en una carpeta, por ejemplo al tomar fotos con una cámara conectada
library-find-similar = Buscar fotos similares…
library-find-similar-hint = Compara el aspecto de las fotos que se muestran ahora, por ejemplo para encontrar copias más pequeñas. Lee cada foto una vez, lo que puede llevar tiempo, pero nada cambia hasta que decidas
library-all-photos = Todas las fotos
library-unsorted = En ninguna carpeta
library-projects = Proyectos
library-folders = Carpetas
library-keywords = Palabras clave
library-projects-empty = Crea un proyecto para agrupar un cuerpo de trabajo.
library-folders-empty = Crea una carpeta y luego arrastra fotos sobre ella.
library-keywords-empty = Selecciona fotos para añadirles palabras clave.
library-project-settings-title = Ajustes del proyecto
library-default-develop-preset = Preajuste de revelado predeterminado
library-default-develop-preset-hint = Se aplica al abrir una foto sin ediciones dentro de este proyecto
library-export-preset = Preajuste de exportación
library-export-preset-hint = Se aplica al exportar fotos de este proyecto
library-project-disk-folder = Carpeta en el disco
library-project-disk-folder-hint = Para los archivos de este proyecto, como fotos nuevas y exportaciones. Los archivos que ya existen se quedan donde están
library-project-disk-folder-none = Ninguna. Elige una carpeta o escribe su ruta
library-project-disk-folder-note = Solo contiene archivos. Las ediciones, valoraciones y palabras clave se quedan en la biblioteca, así que una copia de la carpeta no las contiene.
library-project-originals-name = Subcarpeta para fotos nuevas
library-project-exports-name = Subcarpeta para exportaciones
library-project-folder-used = Esta carpeta pertenece al proyecto «{ $project }», está dentro de su carpeta o la contiene. Elige otra.
library-project-folder-names = Las subcarpetas necesitan dos nombres distintos sin caracteres como / o :
library-project-folder-missing = Esta carpeta y la que la contiene no existen, o su unidad no está conectada.
library-project-folder-relative = Escribe la ruta completa de la carpeta.
library-project-folder-on-camera = Esta carpeta está en una cámara o tarjeta de memoria. Elige una en este ordenador u otra unidad.
library-project-folder-failed = No se pudo crear la carpeta: { $technical-details }
library-project-folder-lost = La carpeta de este proyecto no está. Puede que su unidad no esté conectada. Si se movió o la renombraste, elige su nuevo lugar y guarda: las fotos con el mismo contenido se encuentran allí de nuevo.
library-project-all-inside = Todas las fotos de este proyecto están guardadas en ella
library-project-elsewhere = { $count } de { $total } fotos están guardadas en otro lugar
library-show-them = Mostrarlas
library-only-elsewhere = Solo se muestran las fotos fuera de la carpeta en disco del proyecto
library-show-all-again = Mostrar todas
library-status-already-in = Ya en { $name }
library-status-added-to = Añadido { $count ->
    [one] { $count } foto
   *[other] { $count } fotos
} a { $name }
library-delete-smart-folder-title = ¿Eliminar la carpeta inteligente { $name }?
library-delete-smart-folder-text = { $shared ->
    [yes] Todas las fotos se quedan en la biblioteca. Ya no se sincroniza aquí, pero sigue en el Hub y en otros ordenadores. Puedes deshacerlo hasta que cierres Lumenark.
   *[no] Todas las fotos se quedan en la biblioteca. Puedes deshacerlo hasta que cierres Lumenark.
}
library-delete-folder-title = ¿Eliminar la carpeta { $name }?
library-delete-folder-text = { $shared ->
    [yes] Sus subcarpetas también se eliminan. Todas las fotos se quedan en la biblioteca. Ya no se sincroniza aquí, pero sigue en el Hub y en otros ordenadores. Puedes deshacerlo hasta que cierres Lumenark.
   *[no] Sus subcarpetas también se eliminan. Todas las fotos se quedan en la biblioteca. Puedes deshacerlo hasta que cierres Lumenark.
}
library-delete-keyword-title = ¿Eliminar la palabra clave { $name }?
library-delete-keyword-text = Se quita de todas las fotos, junto con las palabras clave que contiene. Las fotos se quedan en la biblioteca. Puedes deshacerlo hasta que cierres Lumenark.
library-folders-hint = Las carpetas solo existen en Lumenark. Una foto puede estar en varias, y su archivo nunca se mueve
library-keywords-hint = Una foto con una palabra clave también se encuentra por las palabras clave de su alrededor
library-header-menu-hint = Cambiar lo seleccionado abajo
library-header-menu-disabled-hint = Selecciona primero algo de abajo
library-new-folder-hint = Nueva carpeta
library-new-keyword-hint = Nueva palabra clave
library-shared-project-locked = No puedes cambiar este proyecto compartido
library-shared-project-menu = Proyecto compartido…
library-invite-members = Invitar y miembros…
library-members = Miembros…
library-sync-now = Sincronizar ahora
library-stop-sharing = Dejar de compartir…
library-leave = Salir…
library-share = Compartir…
library-edit-rule = Editar regla
library-project-settings-menu = Ajustes del proyecto…
library-import-into-folder = Importar en una carpeta…
library-new-subfolder = Nueva subcarpeta
library-new-keyword-inside = Nueva palabra clave dentro
library-move-to = Mover a
library-top-level = Nivel superior
library-merge-into = Fusionar en
library-merge-into-hint = Reemplazar esta palabra clave por otra en todas las fotos
library-delete-menu = Eliminar…
library-none-choice = — ninguna —

# Library filter bar and smart-folder rule editing. { $color } is a stable
# app-side key (the canonical catalog value), not translated data.
library-search-hint = Buscar
library-at-least = Al menos
library-flag-picks = Favoritas
library-flag-none = Sin marca
library-flag-rejects = Rechazadas
library-flag-pick = Favorita
library-flag-reject = Rechazada
library-date-from = Desde
library-date-to = hasta
library-any-time = Cualquier fecha
library-last-days = Últimos { $days } días
library-any-camera = Cualquier cámara
library-any-lens = Cualquier objetivo
library-selected-cameras = { $count } cámaras
library-selected-lenses = { $count } objetivos
library-clear-filter = Borrar filtro
library-shown-selected = { $shown } de { $total } mostradas, { $selected } seleccionadas
library-select-all = Seleccionar todas
library-select-none = Seleccionar ninguna
library-save-as-smart-folder = Guardar como carpeta inteligente
library-save-as-smart-folder-hint = Una carpeta que siempre contiene las fotos que se muestran ahora, y las nuevas que coincidan
library-rule-of = Regla de { $name }:
library-rule-hint = Elige una carpeta o palabra clave a la izquierda, y un filtro arriba.
library-save-rule = Guardar regla
library-save-rule-disabled-hint = Una carpeta inteligente no puede basarse en otra carpeta inteligente
library-match-all = Todas
library-match-all-hint = Deben cumplirse todas las condiciones (Y)
library-match-any = Alguna
library-match-any-hint = Puede cumplirse cualquier condición (O)
library-photo-size-hint = Tamaño de las fotos
library-second-window-hint = Mostrar la foto seleccionada en grande en otra pantalla
library-second-window = Segunda ventana
library-focus-mode-hint = Mostrar solo la foto, sin paneles
library-focus-mode = Modo enfoque
library-select-photo-first = Selecciona primero una foto
library-compare = Comparar
library-compare-hint = Comparar dos fotos lado a lado
library-loupe = Lupa
library-loupe-hint = Mostrar la foto seleccionada en grande
library-grid-hint = Mostrar fotos pequeñas
library-date-hint = Año-mes-día
library-color-label = { $color ->
    [red] Rojo
    [orange] Naranja
    [yellow] Amarillo
    [green] Verde
    [blue] Azul
    [purple] Púrpura
   *[magenta] Magenta
}

# Library details panel. Keyword paths and file names are user content.
library-select-photo-hint = Selecciona una foto para valorarla o añadirla a carpetas.
library-double-click-hint = Haz doble clic en una foto para editarla, o en un video para reproducirlo.
library-edits-menu-button = Ediciones ⏷
library-folders-menu-button = Carpetas ⏷
library-shared-no-edit = No puedes editar algunas de estas fotos de proyectos compartidos.
library-suggest-keywords = Sugerir palabras clave
library-suggest-keywords-hint = Deja que AI encuentre palabras clave para las fotos seleccionadas
library-file-missing = Falta el archivo
library-file = Archivo
library-jpeg = JPEG
library-taken = Capturada
library-size = Tamaño
# An example of a keyword below another one.
library-keyword-example-hint = Lugares/Italia
library-keyword-remove-hint = { $path }{ "\u000A" }Clic para quitar
library-keyword-removable = { $name } ✖
library-keyword-removable-count = { $name } ({ $count }) ✖
library-new-folder-button = + Nueva carpeta
library-remove-from-folder = Quitar de esta carpeta
library-remove-from-folder-hint = La foto se queda en la biblioteca y en sus otras carpetas

# Library capture-time dialog. Dates, offsets, and zone names are raw values;
# EXIF and XMP are technical tokens.
library-capture-time-title = Cambiar la hora de captura de { $count ->
    [one] { $count } foto
   *[other] { $count } fotos
}
library-capture-time-originals-stay = Los archivos originales se quedan como están.
library-capture-time-local-unchanged = Los valores de fecha y hora local no cambian.
library-unknown = Desconocido
library-new-utc-offset = Nuevo desplazamiento UTC: { $offset }
library-capture-time-restore-original = Restablecer el valor del archivo original, incluido su desplazamiento y su zona.
library-capture-time-offset-error = Escribe un desplazamiento como +02:00 o -05:30, o déjalo vacío
library-capture-time-exact-error = Escribe una fecha y hora como 2025-12-31 18:30:00
library-reset-to-original = Restablecer al original
library-move-by-amount = Desplazar por una cantidad
library-move-by-amount-hint = Por ejemplo, tras un viaje con la zona horaria equivocada
library-later = Más tarde
library-earlier = Más temprano
library-days = Días
library-hours = Horas
library-minutes = Minutos
library-seconds = Segundos
library-exact-time-of-photo = Escribe la hora exacta de una foto
library-exact-time-hint = Por ejemplo, la de un reloj en la foto, o de otra cámara
library-others-move-same = Las demás se desplazan la misma cantidad.
library-year-month-day-hours-minutes = Año-mes-día horas:minutos
library-change-utc-offset = Cambiar el desplazamiento UTC
library-change-utc-offset-hint = Por ejemplo +02:00 o -05:30. Las zonas con nombre no se convierten.
library-offset-empty-hint = Déjalo vacío si el desplazamiento es desconocido. Las horas locales no cambian.
library-same-offset-all = El mismo desplazamiento se aplica a todas las fotos seleccionadas.
library-previous-photo-hint = Foto anterior
library-next-photo-hint = Foto siguiente
library-photo = Foto
library-now = Ahora
library-new = Nueva
library-stays-as-it-is = Se queda como está
library-and-more = Y { $count } más
library-no-time-to-change = Sin hora que cambiar, así que se quedan como están: { $count ->
    [one] { $count } foto
   *[other] { $count } fotos
}
library-status-capture-time-changed = Hora de captura cambiada: { $count ->
    [one] { $count } foto
   *[other] { $count } fotos
}
library-status-capture-time-offset-changed = Desplazamiento de la hora de captura cambiado: { $count ->
    [one] { $count } foto
   *[other] { $count } fotos
}
library-status-capture-time-reset = Hora de captura restablecida: { $count ->
    [one] { $count } foto
   *[other] { $count } fotos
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
        [estimated] estimada por la modificación del archivo
        [edited] editada
       *[legacy] de una versión anterior
    }
    [offset-provenance] { $time } — { $offset }, { $provenance-kind ->
        [none] { "" }
        [exif] EXIF
        [xmp] XMP
        [estimated] estimada por la modificación del archivo
        [edited] editada
       *[legacy] de una versión anterior
    }
    [zone-provenance] { $time } — { $zone }, { $provenance-kind ->
        [none] { "" }
        [exif] EXIF
        [xmp] XMP
        [estimated] estimada por la modificación del archivo
        [edited] editada
       *[legacy] de una versión anterior
    }
   *[offset-zone-provenance] { $time } — { $offset }, { $zone }, { $provenance-kind ->
        [none] { "" }
        [exif] EXIF
        [xmp] XMP
        [estimated] estimada por la modificación del archivo
        [edited] editada
       *[legacy] de una versión anterior
    }
}

# Library comment thread. Author names and comment bodies are user content.
library-comments = Comentarios
library-comments-multiple = Los comentarios se editan de una foto a la vez. Selecciona una foto para leer y escribir sus comentarios.
library-comments-video = Los videos no tienen comentarios en esta versión.
library-no-comments-yet = Todavía no hay comentarios.
library-comment-signed-hint = Los comentarios nuevos se firman «{ $author }». Cambia el nombre en los ajustes de Colaboración.
library-write-comment = Escribir un comentario
library-delete-comment-question = ¿Eliminar este comentario?
library-status-comment-added = Comentario añadido
library-status-comment-saved = Comentario guardado
library-status-comment-deleted = Comentario eliminado

# Library description and custom-field editors. { $field } and { $name } are
# stable keys or raw user content; custom field labels are user content.
library-description-field = { $field ->
    [title] Título
    [caption] Leyenda
    [creator] Creador
   *[copyright] Derechos de autor
}
library-description-field-in-text = { $field ->
    [title] título
    [caption] leyenda
    [creator] creador
   *[copyright] derechos de autor
}
library-gps-location-in-text = Ubicación GPS
library-custom-field = Campo personalizado
library-custom-field-in-text = «{ $name }»
library-remove-field-hint = Quitar { $field }
library-status-description-changed = { $field-kind ->
    [fixed] { $field ->
        [title] Título
        [caption] Leyenda
        [creator] Creador
        [location] GPS
       *[copyright] Derechos de autor
    }
    [custom] { $name }
   *[custom-missing] Campo personalizado
} con cambios en { $count ->
    [one] { $count } foto
   *[other] { $count } fotos
}
library-remove-field-question = ¿Quitar { $field } de { $count ->
    [one] { $count } foto
   *[other] { $count } fotos
}?
library-replace-field-question = ¿Reemplazar { $field } de { $count ->
    [one] { $count } foto
   *[other] { $count } fotos
}?
library-description-question-text = Algunas ya tienen.
library-fill-creator-copyright = Rellenar creador y derechos de autor
library-fill-creator-copyright-hint = Usar los textos de los ajustes donde falten
library-status-creator-copyright-changed = Creador y derechos de autor actualizados: { $count ->
    [one] { $count } foto
   *[other] { $count } fotos
}
library-custom-fields-button = Campos personalizados…
library-custom-fields-hint = Añadir campos para otra información, como un cliente o un número de trabajo
library-fill-in-menu = Rellenar ⏷
library-fill-in-hint = Usar una plantilla para los campos personalizados que aún no tienen valor
library-status-template-nothing = { $name }: no había nada que rellenar
library-status-template-changed = { $name }: { $count ->
    [one] { $count } foto modificada
   *[other] { $count } fotos modificadas
}
library-error-gps-location = Esto no es una ubicación GPS: usa grados como 48.505, 2.26
library-different-values = Valores distintos
library-location-hint = Como 48.505, 2.26
library-error-find-photos-without-metadata = No se pudieron encontrar fotos sin metadatos: { $technical-details }
library-error-read-photos-metadata = No se pudieron leer los metadatos de las fotos: { $technical-details }
library-template-added-hint = Se añade a las fotos importadas que no tienen creador ni derechos de autor.
library-your-name-hint = Tu nombre
library-copyright-hint = © { "{year}" } Tu nombre
library-year-hint = { "{year}" } es el año en que se tomó una foto.

# Library photo merging. { $kind } and { $projection } are stable app-side
# keys; file names are raw values.
library-merge-to-hdr = Fusionar a HDR…
library-merge-to-hdr-hint = Crea una foto a partir de fotos RAW de la misma escena con distintas exposiciones. Tiene detalles en las partes claras y oscuras, y se puede editar como una foto RAW
library-merge-to-panorama = Fusionar a panorama…
library-merge-to-panorama-hint = Crea una foto ancha a partir de fotos RAW que se solapan. Se puede editar como una foto RAW
library-status-merge-wait = Espera a que las otras fotos terminen de fusionarse
library-status-merge-select-two = Selecciona al menos dos fotos distintas
library-merge-title = Fusionar { $count ->
    [one] { $count } foto
   *[other] { $count } fotos
} a { $kind ->
    [hdr] HDR
   *[panorama] un panorama
}
library-merge-saved-as = Se guarda como un archivo DNG junto a las fotos. Estas se quedan como están.
library-merge-problem-raw-only = Solo se pueden fusionar fotos RAW
library-merge-problem-too-many = Selecciona como máximo { $max } fotos
library-merge-problem-cameras = Las fotos son de cámaras distintas
library-status-merging = Fusionando fotos…
library-status-merging-stopped = La fusión se detuvo
library-error-merge = No se pudieron fusionar las fotos: { $technical-details }
library-merge-progress = Fusionando fotos
library-hdr-description = La foto nueva se parece a la de exposición media, pero conserva detalles en las partes claras y oscuras. En Revelar, baja Exposición y sube Sombras para mostrarlos.
library-hdr-align = Alinear fotos
library-hdr-align-hint = Para fotos tomadas sin trípode
library-hdr-remove-movement = Quitar movimiento
library-hdr-remove-movement-hint = Usa solo una foto donde algo se movió, por ejemplo personas u hojas
library-panorama-description = Las fotos deben solaparse, mejor en un tercio, y estar tomadas desde el mismo lugar. El orden no importa.
library-projection = Proyección
library-projection-name = { $projection ->
    [automatic] Automática
    [perspective] Perspectiva
    [cylinder] Cilíndrica
   *[sphere] Esférica
}
library-projection-hint = { $projection ->
    [automatic] Elige la proyección según cuánto muestran las fotos
    [perspective] Todas las líneas rectas se mantienen rectas. Para vistas estrechas
    [cylinder] Las líneas verticales se mantienen rectas. Para vistas anchas
   *[sphere] Para vistas anchas y altas, hasta la vuelta completa
}
library-panorama-crop = Recortar bordes vacíos
library-panorama-crop-hint = Los bordes de un panorama no son rectos. Sin esto, las partes de alrededor son negras
library-status-merged = Fusionado a { $name }{ $not-aligned-kind ->
    [zero] { "" }
   *[nonzero] { ". " }{ $not-aligned ->
        [one] { $not-aligned } foto
       *[other] { $not-aligned } fotos
    } sin alinear
}

# Library missing-file search. Paths and reasons are raw values. { $state } is
# "stopped" or "finished"; the *-kind arguments are "zero" or "nonzero".
library-find-missing-file = Buscar archivo faltante…
library-find-missing-file-hint = Elige dónde está el archivo ahora. También se encuentran otras fotos faltantes que se movieron de la misma forma
library-search-folder-button = Buscar archivos faltantes en una carpeta…
library-search-folder-hint = Busca todos los archivos faltantes de la biblioteca en una carpeta y sus subcarpetas, por nombre y contenido
library-missing-files = Archivos faltantes: { $count }
library-missing-files-hint = Sus archivos se movieron, se renombraron o se eliminaron, o su disco no está conectado
library-show-only-these = Mostrar solo estos
library-status-wait-search-import = Espera a que termine la búsqueda o importación actual
library-status-looking-for-missing = Buscando archivos faltantes…
library-error-check-files = No se pudieron comprobar los archivos: { $technical-details }
library-error-no-file-found = No se volvió a encontrar ningún archivo: { $technical-details }
library-stop-search = Detener búsqueda
library-progress-of = { $done } de { $total }
library-status-search-result = { $state ->
    [stopped] Búsqueda detenida
   *[finished] Búsqueda terminada
}: { $found ->
    [one] { $found } foto encontrada de nuevo
   *[other] { $found } fotos encontradas de nuevo
}{ $companions-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $companions } JPEG de fotos RAW
}{ $missing-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $missing } aún sin encontrar
}{ $failed-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $failed } sin leer
}{ $details-kind ->
    [zero] { "" }
   *[nonzero] { ": " }{ $technical-details }
}
library-find-file-dialog-title = Buscar { $name }
library-search-folder-dialog-title = Buscar archivos faltantes en una carpeta

# Library RAW+JPEG pairs.
library-combine-pairs = Combinar RAW y JPEG
library-combine-pairs-hint = Las fotos RAW y JPEG o HEIC seleccionadas con el mismo nombre pasan a ser una sola foto, si están en la misma carpeta o se tomaron a la misma hora. Los archivos se quedan donde están
library-separate-pairs = Separar RAW y JPEG
library-separate-pairs-hint = El JPEG pasa a ser una foto independiente, con los mismos metadatos pero sin ediciones
library-error-find-pairs = No se pudieron encontrar pares RAW y JPEG: { $technical-details }
library-status-pairs-not-combined-copies = No combinados, porque el JPEG tiene copias virtuales. Quítalas primero
library-status-pairs-none-selected = No hay fotos RAW y JPEG con el mismo nombre seleccionadas
library-status-pairs-combined = RAW y JPEG combinados: { $count ->
    [one] { $count } foto
   *[other] { $count } fotos
}
library-error-combine-pairs = No se pudieron combinar RAW y JPEG: { $technical-details }
library-pair-question-title = ¿Combinar RAW y JPEG de { $count ->
    [one] { $count } foto
   *[other] { $count } fotos
}?
library-pair-question-text = La foto RAW y la JPEG tienen valoraciones, etiquetas, marcas o textos distintos, o el JPEG tiene ediciones. ¿Cuáles quieres conservar? Se conservan las palabras clave y las carpetas de ambas.
action-combine = Combinar
library-pair-raw-choice = Las de la foto RAW
library-pair-raw-hint = Las ediciones de la foto JPEG se eliminan. No se puede deshacer.
library-pair-jpeg-choice = Las de la foto JPEG
library-pair-jpeg-hint = Si tiene ediciones, estas reemplazan a las de la foto RAW, que se quedan en el historial. Pueden verse distintas sobre una foto RAW.
library-error-separate-pairs = No se pudieron separar RAW y JPEG: { $technical-details }
library-status-pairs-separated = RAW y JPEG separados: { $count ->
    [one] { $count } foto
   *[other] { $count } fotos
}{ $failed-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $failed } con error
}{ $details-kind ->
    [zero] { "" }
   *[nonzero] { ": " }{ $technical-details }
}

# Library similar-photo search and review. { $state } is "stopped", "no-new",
# "none", or "found"; { $choice } is "skip", "replace", or "keep-both"; the
# *-kind and sep-* arguments are stable app-side keys.
library-status-looking-for-similar = Buscando fotos similares…
library-error-find-similar = No se pudieron encontrar fotos similares: { $technical-details }
library-similar-photos-button = Fotos similares: { $count ->
    [one] { $count } grupo
   *[other] { $count } grupos
}…
library-show-kept-button = Mostrar { $count ->
    [one] { $count } foto conservada antes
   *[other] { $count } fotos conservadas antes
}…
library-show-kept-hint = Decide de nuevo sobre las fotos similares que querías conservar
library-similar-stop-hint = Las fotos que ya se compararon no se leen de nuevo la próxima vez
library-similar-progress-hint = Buscando fotos similares
library-status-similar-found = { $state ->
    [stopped] Búsqueda de fotos similares detenida. La próxima continúa allí
    [no-new] No hay fotos similares nuevas entre { $count ->
        [one] { $count } foto
       *[other] { $count } fotos
    }
    [none] No hay fotos similares entre { $count ->
        [one] { $count } foto
       *[other] { $count } fotos
    }
   *[found] { $groups ->
        [one] { $groups } grupo
       *[other] { $groups } grupos
    } de fotos similares entre { $count ->
        [one] { $count } foto
       *[other] { $count } fotos
    }
}{ $kept-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $kept } que conservaste antes
}{ $left-out-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $left-out } sin comparar
}
library-similar-choice-name = { $choice ->
    [skip] Quitar
    [replace] Reemplazar
   *[keep-both] Conservar las dos
}
library-similar-choice-description = { $choice ->
    [skip] Conservar solo la foto de la izquierda
    [replace] Archivo de la foto de la derecha, ediciones de la de la izquierda
   *[keep-both] Las dos se quedan y no se vuelven a encontrar juntas
}
library-similar-choice-key-hint = { $choice ->
    [skip] La foto de la derecha se quita de la biblioteca al aplicarlo.
    [replace] La foto de la izquierda lo conserva todo menos su archivo. La entrada de la derecha se quita con sus propias ediciones. El archivo anterior se queda en el disco.
   *[keep-both] Hasta que una de las dos tenga otro archivo.
} También la tecla { $number }
library-similar-choice-disabled-hint = Un archivo RAW y otro formato no pueden reemplazarse entre sí, ni tampoco las fotos que constan de un archivo RAW y uno JPEG
library-similar-kept-before = Conservada antes
library-similar-undecided = Sin decidir
library-similar-stays = Se queda
library-similar-similar = Similar
library-similar-better-hint = Se queda en lugar de la foto de la izquierda, y sobre esa decides después
library-similar-remove-rest = Quitar el resto
library-similar-remove-rest-hint = Quita todas las fotos de este grupo sobre las que no decidiste. Nada ocurre antes de que apliques tus elecciones
library-similar-measuring = Comparando la nitidez…
library-similar-undecided-count = { $count } sin decidir
library-similar-apply = Aplicar elecciones
library-similar-apply-confirm = Aplicar elecciones…
library-similar-apply-disabled-hint = Aún no hay elecciones. Las fotos sin decidir se quedan
library-similar-decisions-summary = Quitar: { $removed } · Reemplazar: { $replaced } · Conservar: { $kept }
library-status-similar-applied = Fotos similares: { $replaced-kind ->
    [zero] { "" }
   *[nonzero] { $replaced } reemplazadas
}{ $removed-kind ->
    [zero] { "" }
   *[nonzero] { $sep-removed ->
        [yes] { ", " }
       *[no] { "" }
    }{ $removed } quitadas
}{ $kept-kind ->
    [zero] { "" }
   *[nonzero] { $sep-kept ->
        [yes] { ", " }
       *[no] { "" }
    }{ $kept } conservadas
}
library-similar-question-text = { $replaced-kind ->
    [zero] { "" }
   *[nonzero] { $replaced ->
        [one] { $replaced } foto usará otro archivo y conservará las ediciones.
       *[other] { $replaced } fotos usarán otro archivo y conservarán las ediciones.
    }
}{ $removed-kind ->
    [zero] { "" }
   *[nonzero] { $sep-removed ->
        [yes] { " " }
       *[no] { "" }
    }{ $removed ->
        [one] { $removed } foto se eliminará
       *[other] { $removed } fotos se eliminarán
    }, con copias virtuales, ediciones, valoraciones y palabras clave.
}{ $kept-kind ->
    [zero] { "" }
   *[nonzero] { $sep-kept ->
        [yes] { " " }
       *[no] { "" }
    }{ $kept ->
        [one] { $kept } foto se conservará y no se volverá a encontrar como similar
       *[other] { $kept } fotos se conservarán y no se volverán a encontrar como similares
    }
}
library-similar-close-question = Cerrar sin aplicar { $count ->
    [one] { $count } elección
   *[other] { $count } elecciones
}?
library-similar-close-text = Todas las fotos siguen como están.
action-close = Cerrar
library-similar-apply-question = Aplicar { $count ->
    [one] { $count } elección
   *[other] { $count } elecciones
}?
action-apply = Aplicar
library-similar-undo-hint = Puedes deshacer esto hasta que cierres Lumenark.
library-similar-undo-hover-hint = Puedes deshacer esto hasta que cierres Lumenark
library-similar-show-kept-button = Mostrar { $count } conservadas antes…
library-similar-show-kept-hint = Buscar de nuevo, con las fotos similares que querías conservar
library-similar-keep-files = Conservar en el disco los archivos eliminados
library-similar-trash-files = Mover los archivos eliminados a la papelera
library-similar-trash-warning = ⚠ Los originales, los archivos laterales XMP y los archivos JPEG de las fotos RAW salen de sus carpetas. No puedes deshacer esto, y los cambios anteriores de la biblioteca tampoco se podrán deshacer después
library-status-similar-wait-loaded = Espera a que las dos fotos estén cargadas y vuelve a intentarlo
library-error-similar-save-edits = No se cambió nada, porque falló el guardado de las ediciones: { $technical-details }
library-similar-all-photos = Todas las fotos
library-similar-all-photos-hint = Volver a todas las fotos (Esc)
library-similar-group-of = Grupo { $group } de { $groups }, { $count ->
    [one] { $count } foto
   *[other] { $count } fotos
}
library-similar-identical = Los archivos son idénticos
library-similar-look-alike = Tienen un aspecto similar. Puede ser una copia u otra foto del mismo sujeto
library-similar-not-compared = Sin comparar: { $count ->
    [one] { $count } foto
   *[other] { $count } fotos
}
library-similar-missing-files = Archivos que faltan: { $count }
library-similar-not-read = No leídas
library-similar-apply-first = Aplica primero tus elecciones
library-similar-video = Video

# Library undo and redo. { $step } is the stable LibraryStepKind key; { $verb } and
# { $travel } are the stable keys "undo" or "redo".
library-undo = Deshacer
library-redo = Rehacer
library-undo-hint = { $travel ->
    [undo] Deshacer
   *[redo] Rehacer
}: { $step ->
    [add-to-folder] Añadir a una carpeta
    [remove-from-folder] Quitar de una carpeta
    [create-folder] Crear una carpeta
    [create-smart-folder] Crear una carpeta inteligente
    [create-project] Crear un proyecto
    [project-settings] Ajustes del proyecto
    [change-smart-folder] Cambiar una carpeta inteligente
    [move-folder] Mover una carpeta
    [rename-folder] Renombrar una carpeta
    [delete-folder] Eliminar una carpeta
    [add-keyword] Añadir una palabra clave
    [create-keyword] Crear una palabra clave
    [remove-keyword] Quitar una palabra clave
    [rename-keyword] Renombrar una palabra clave
    [move-keyword] Mover una palabra clave
    [merge-keywords] Fusionar palabras clave
    [delete-keyword] Eliminar una palabra clave
    [custom-field] Campo personalizado
    [metadata-template] Plantilla de metadatos
    [remove-from-library] Quitar de la biblioteca
    [resolve-similar] Decidir sobre fotos similares
    [rating] Valoración
    [label] Etiqueta
    [flag] Marca
    [title] Título
    [caption] Leyenda
    [creator] Creador
    [copyright] Derechos de autor
    [location] Ubicación
    [creator-and-copyright] Creador y derechos de autor
    [capture-time] Hora de captura
    [capture-time-offset] Desfase de la hora de captura
    [import] Importación
   *[reset-capture-time] Restablecer la hora de captura
}
library-nothing-to-undo = { $travel ->
    [undo] Nada que deshacer
   *[redo] Nada que rehacer
}
library-status-nothing-to-travel = { $travel ->
    [undo] Nada que deshacer en la biblioteca
   *[redo] Nada que rehacer en la biblioteca
}
library-status-travel = { $verb ->
    [undo] Deshecho
   *[redo] Rehecho
}: { $step ->
    [add-to-folder] Añadir a una carpeta
    [remove-from-folder] Quitar de una carpeta
    [create-folder] Crear una carpeta
    [create-smart-folder] Crear una carpeta inteligente
    [create-project] Crear un proyecto
    [project-settings] Ajustes del proyecto
    [change-smart-folder] Cambiar una carpeta inteligente
    [move-folder] Mover una carpeta
    [rename-folder] Renombrar una carpeta
    [delete-folder] Eliminar una carpeta
    [add-keyword] Añadir una palabra clave
    [create-keyword] Crear una palabra clave
    [remove-keyword] Quitar una palabra clave
    [rename-keyword] Renombrar una palabra clave
    [move-keyword] Mover una palabra clave
    [merge-keywords] Fusionar palabras clave
    [delete-keyword] Eliminar una palabra clave
    [custom-field] Campo personalizado
    [metadata-template] Plantilla de metadatos
    [remove-from-library] Quitar de la biblioteca
    [resolve-similar] Decidir sobre fotos similares
    [rating] Valoración
    [label] Etiqueta
    [flag] Marca
    [title] Título
    [caption] Leyenda
    [creator] Creador
    [copyright] Derechos de autor
    [location] Ubicación
    [creator-and-copyright] Creador y derechos de autor
    [capture-time] Hora de captura
    [capture-time-offset] Desfase de la hora de captura
    [import] Importación
   *[reset-capture-time] Restablecer la hora de captura
}{ $count-kind ->
    [nodes] { "" }
    [nothing] { ", " }no queda nada que cambiar
   *[count] { ", " }{ $count ->
        [one] { $count } foto
       *[other] { $count } fotos
    }
}

# Library removal and trash. Paths and reasons are raw values. { $note-kind } is
# "zero", "told", or "told-and-deleted".
library-undo-import-question = ¿Deshacer la importación de { $count ->
    [one] { $count } foto
   *[other] { $count } fotos
}?
library-undo-import-text = Se quitan de la biblioteca, con todo lo que cambiaste desde la importación. Sus archivos permanecen en el disco, y las fotos que la biblioteca ya tenía siguen como están. Rehacer lo devuelve todo, hasta que cambies otra cosa en la biblioteca o cierres Lumenark.{ $note-kind ->
    [zero] { "" }
    [told] { " " }Se avisa a otros con un proyecto compartido, y sus archivos también permanecen.
   *[told-and-deleted] { " " }Se avisa a otros con el proyecto compartido, y los archivos que recibieron van a su papelera.
}
library-undo-import-confirm = Deshacer importación
library-undo-import-decline = Conservar las fotos
library-remove-question = ¿Quitar { $count ->
    [one] { $count } foto
   *[other] { $count } fotos
} de la biblioteca?
library-remove-text = Sus ediciones, valoraciones y palabras clave se eliminan. Puedes deshacer esto hasta que cierres Lumenark. Los archivos permanecen en el disco. Para ocultar fotos solo aquí, quítalas de la carpeta.{ $note-kind ->
    [zero] { "" }
    [told] { " " }Se avisa a otros con un proyecto compartido, y sus archivos también permanecen.
   *[told-and-deleted] { " " }Se avisa a otros con el proyecto compartido, y los archivos que recibieron van a su papelera.
}
library-remove-confirm = Quitar de la biblioteca
library-status-removed-from-library = { $count ->
    [one] Se quitó { $count } foto
   *[other] Se quitaron { $count } fotos
} de la biblioteca
library-error-save-edits = Error al guardar las ediciones: { $technical-details }
library-trash-question = ¿Mover { $count ->
    [one] { $count } foto
   *[other] { $count } fotos
} a la papelera?
library-trash-text = Las fotos originales, los archivos laterales XMP existentes (ambas convenciones de nombres) y los archivos compañeros RAW+JPEG con sus archivos laterales se moverán a la papelera del sistema, no se borrarán de forma permanente. Cuando todos los archivos de una foto se muevan correctamente, se quitan sus entradas del catálogo, sus ediciones, valoraciones y palabras clave. Los originales compartidos con copias virtuales no seleccionadas se omiten. Si hay importaciones, carpetas vigiladas, exportaciones, escritura de archivos laterales o cargas de fotos activas, Lumenark te pide que esperes y reintentes. Lumenark no puede deshacer esta acción y limpia el historial de deshacer y rehacer de la biblioteca. Si un archivo falla, puede que los archivos anteriores ya estén en la papelera; el informe los lista. Recupéralos desde el sistema y vuelve a importar{ $note-kind ->
    [zero] { "" }
    [told] { " " }Se avisa a otros con un proyecto compartido, y sus archivos también permanecen.
   *[told-and-deleted] { " " }Se avisa a otros con el proyecto compartido, y los archivos que recibieron van a su papelera.
}
action-move-to-trash = Mover a la papelera
library-trash-warning = ⚠ Los archivos salen de sus carpetas actuales. Esto es independiente de quitar solo del catálogo
library-error-trash-save-edits = No se movieron los archivos porque falló el guardado de las ediciones: { $technical-details }
library-error-files-not-moved-busy = No se movieron los archivos: espera a que terminen las importaciones, las carpetas vigiladas, las exportaciones, la escritura de archivos laterales y las cargas de fotos, y vuelve a intentarlo
library-status-trash = { $removed-kind ->
    [zero] Ninguna foto quitada de la biblioteca
   *[nonzero] { $removed ->
        [one] { $removed } foto movida
       *[other] { $removed } fotos movidas
    } a la papelera
}{ $failed-kind ->
    [zero] { " (" }{ $files } archivos{ ")" }
   *[nonzero] { "; " }{ $failed ->
        [one] { $failed } foto con error
       *[other] { $failed } fotos con error
    }
}{ $details-kind ->
    [zero] { "" }
   *[nonzero] { ": " }{ $problem-kind ->
        [refresh-failed] Los archivos se movieron, pero falló la actualización de la biblioteca: { $technical-details }
        [recheck-photo-failed] No se pudo volver a comprobar la foto antes de procesarla: { $technical-details }
        [changed-before-processing] El catálogo o los archivos cambiaron antes de procesar. Se conservaron sus entradas; reintenta la acción de papelera
        [catalog-changed-during-move] El catálogo cambió mientras se movían los archivos. Se conservaron sus entradas; no se movieron más archivos
        [recheck-catalog-failed] No se pudo volver a comprobar el catálogo mientras se movían los archivos: { $technical-details }. Se conservaron sus entradas; no se movieron más archivos
        [move-failed] No se pudo mover { $problem-path } a la papelera: { $technical-details }
        [catalog-changed-retry] El catálogo cambió mientras se movían los archivos. Se conservaron sus entradas; reintenta la acción de papelera
        [catalog-remove-failed] Los archivos se movieron a la papelera, pero falló la eliminación de las entradas del catálogo: { $technical-details }
        [same-file-as-companion] El original y su compañero son el mismo archivo
        [compare-companion-failed] No se pudo comparar el original con su compañero: { $technical-details }
        [inspect-sidecars-failed] No se pudieron inspeccionar los archivos laterales de { $problem-path }: { $technical-details }
        [sidecar-cataloged-as-photo] El archivo lateral { $problem-path } también está catalogado como la foto { $problem-other }
        [check-sidecar-cataloged-failed] No se pudo comprobar si el archivo lateral { $problem-path } está catalogado: { $technical-details }
        [check-sidecar-ownership-failed] No se pudo comprobar la propiedad del archivo lateral { $problem-path }: { $technical-details }
        [sidecar-shared] El archivo lateral { $problem-path } también lo usa { $problem-other }; selecciona cada foto que lo comparta
        [file-shared] { $problem-path } también lo usa { $problem-other } (ID de catálogo { $problem-catalog-id }). Selecciona cada copia virtual y referencia antes de moverlo a la papelera
        [not-regular-file] { $problem-path } no es un archivo regular
        [file-missing] Falta { $problem-path }
        [file-inaccessible] No se puede acceder a { $problem-path }: { $technical-details }
        [check-shared-failed] No se pudo comprobar si { $problem-path } está compartido: { $technical-details }
        [duplicate-path-in-plan] { $problem-path } tiene más de una ruta en el plan de eliminación; no se movió ningún archivo de las unidades afectadas
        [same-file-check-failed] No se pudo comprobar si { $problem-path } y { $problem-other } son el mismo archivo: { $technical-details }; no se movió ningún archivo de las unidades afectadas
       *[raw] { $technical-details }
    }
}
library-trash-report-title = ⚠ La acción de papelera necesita atención
library-trash-report-text = Las fotos con error permanecen en la biblioteca. Los archivos ya movidos están en la papelera del sistema y Lumenark no puede revertirlos
library-trash-failure = { $path }{ "\u000A" }Detalles técnicos: { $problem-kind ->
    [refresh-failed] Los archivos se movieron, pero falló la actualización de la biblioteca: { $technical-details }
    [recheck-photo-failed] No se pudo volver a comprobar la foto antes de procesarla: { $technical-details }
    [changed-before-processing] El catálogo o los archivos cambiaron antes de procesar. Se conservaron sus entradas; reintenta la acción de papelera
    [catalog-changed-during-move] El catálogo cambió mientras se movían los archivos. Se conservaron sus entradas; no se movieron más archivos
    [recheck-catalog-failed] No se pudo volver a comprobar el catálogo mientras se movían los archivos: { $technical-details }. Se conservaron sus entradas; no se movieron más archivos
    [move-failed] No se pudo mover { $problem-path } a la papelera: { $technical-details }
    [catalog-changed-retry] El catálogo cambió mientras se movían los archivos. Se conservaron sus entradas; reintenta la acción de papelera
    [catalog-remove-failed] Los archivos se movieron a la papelera, pero falló la eliminación de las entradas del catálogo: { $technical-details }
    [same-file-as-companion] El original y su compañero son el mismo archivo
    [compare-companion-failed] No se pudo comparar el original con su compañero: { $technical-details }
    [inspect-sidecars-failed] No se pudieron inspeccionar los archivos laterales de { $problem-path }: { $technical-details }
    [sidecar-cataloged-as-photo] El archivo lateral { $problem-path } también está catalogado como la foto { $problem-other }
    [check-sidecar-cataloged-failed] No se pudo comprobar si el archivo lateral { $problem-path } está catalogado: { $technical-details }
    [check-sidecar-ownership-failed] No se pudo comprobar la propiedad del archivo lateral { $problem-path }: { $technical-details }
    [sidecar-shared] El archivo lateral { $problem-path } también lo usa { $problem-other }; selecciona cada foto que lo comparta
    [file-shared] { $problem-path } también lo usa { $problem-other } (ID de catálogo { $problem-catalog-id }). Selecciona cada copia virtual y referencia antes de moverlo a la papelera
    [not-regular-file] { $problem-path } no es un archivo regular
    [file-missing] Falta { $problem-path }
    [file-inaccessible] No se puede acceder a { $problem-path }: { $technical-details }
    [check-shared-failed] No se pudo comprobar si { $problem-path } está compartido: { $technical-details }
    [duplicate-path-in-plan] { $problem-path } tiene más de una ruta en el plan de eliminación; no se movió ningún archivo de las unidades afectadas
    [same-file-check-failed] No se pudo comprobar si { $problem-path } y { $problem-other } son el mismo archivo: { $technical-details }; no se movió ningún archivo de las unidades afectadas
   *[raw] { $technical-details }
}{ $moved-kind ->
    [zero] { "" }
   *[nonzero] { "\u000A" }Ya movidos a la papelera:{ $moved }
}
library-trash-see-report = Ver el informe
# problem-kind is a stable TrashProblem key; problem-path, problem-other, and
# problem-catalog-id are raw payloads; technical-details is the raw OS or
# service diagnostic. The "Technical details: " prefix matches the previous
# TechnicalDetails wrapper used at the refresh-error display site.
trash-problem-text = Detalles técnicos: { $problem-kind ->
    [refresh-failed] Los archivos se movieron, pero falló la actualización de la biblioteca: { $technical-details }
    [recheck-photo-failed] No se pudo volver a comprobar la foto antes de procesarla: { $technical-details }
    [changed-before-processing] El catálogo o los archivos cambiaron antes de procesar. Se conservaron sus entradas; reintenta la acción de papelera
    [catalog-changed-during-move] El catálogo cambió mientras se movían los archivos. Se conservaron sus entradas; no se movieron más archivos
    [recheck-catalog-failed] No se pudo volver a comprobar el catálogo mientras se movían los archivos: { $technical-details }. Se conservaron sus entradas; no se movieron más archivos
    [move-failed] No se pudo mover { $problem-path } a la papelera: { $technical-details }
    [catalog-changed-retry] El catálogo cambió mientras se movían los archivos. Se conservaron sus entradas; reintenta la acción de papelera
    [catalog-remove-failed] Los archivos se movieron a la papelera, pero falló la eliminación de las entradas del catálogo: { $technical-details }
    [same-file-as-companion] El original y su compañero son el mismo archivo
    [compare-companion-failed] No se pudo comparar el original con su compañero: { $technical-details }
    [inspect-sidecars-failed] No se pudieron inspeccionar los archivos laterales de { $problem-path }: { $technical-details }
    [sidecar-cataloged-as-photo] El archivo lateral { $problem-path } también está catalogado como la foto { $problem-other }
    [check-sidecar-cataloged-failed] No se pudo comprobar si el archivo lateral { $problem-path } está catalogado: { $technical-details }
    [check-sidecar-ownership-failed] No se pudo comprobar la propiedad del archivo lateral { $problem-path }: { $technical-details }
    [sidecar-shared] El archivo lateral { $problem-path } también lo usa { $problem-other }; selecciona cada foto que lo comparta
    [file-shared] { $problem-path } también lo usa { $problem-other } (ID de catálogo { $problem-catalog-id }). Selecciona cada copia virtual y referencia antes de moverlo a la papelera
    [not-regular-file] { $problem-path } no es un archivo regular
    [file-missing] Falta { $problem-path }
    [file-inaccessible] No se puede acceder a { $problem-path }: { $technical-details }
    [check-shared-failed] No se pudo comprobar si { $problem-path } está compartido: { $technical-details }
    [duplicate-path-in-plan] { $problem-path } tiene más de una ruta en el plan de eliminación; no se movió ningún archivo de las unidades afectadas
    [same-file-check-failed] No se pudo comprobar si { $problem-path } y { $problem-other } son el mismo archivo: { $technical-details }; no se movió ningún archivo de las unidades afectadas
   *[raw] { $technical-details }
}

# Library sidecar writing and re-import. Paths, property names, values, and
# reasons are raw. The *-kind arguments are "zero" or "nonzero".
library-save-sidecars = Guardar ediciones y metadatos en el archivo lateral
library-save-sidecars-hint = Crea o actualiza un archivo XMP junto a cada foto. Otras aplicaciones pueden leer valoraciones, palabras clave, títulos y más desde él. Las ediciones están incluidas, pero solo Lumenark las entiende
library-reimport-sidecars = Reimportar metadatos desde el archivo lateral…
library-error-find-sidecar-changes = Error al buscar cambios para los archivos laterales: { $technical-details }
library-error-write-sidecars = Error al escribir los archivos laterales: { $technical-details }
library-status-sidecars-not-written = { $count ->
    [one] { $count } archivo lateral no escrito, ve los ajustes
   *[other] { $count } archivos laterales no escritos, ve los ajustes
}{ $details-kind ->
    [zero] { "" }
   *[nonzero] { ": " }{ $technical-details }
}
library-status-sidecars-unread = { $count ->
    [one] { $count } archivo lateral con otros metadatos no sobrescrito, ve los ajustes
   *[other] { $count } archivos laterales con otros metadatos no sobrescritos, ve los ajustes
}
library-error-sidecars-save-edits = Archivos laterales no guardados, porque falló el guardado de las ediciones: { $technical-details }
library-status-saving-sidecars = Guardando archivos laterales…
library-error-save-sidecars = Error al guardar los archivos laterales: { $technical-details }
library-status-sidecars-saved = Archivos laterales: { $saved } guardados{ $empty-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $empty } sin nada que guardar
}{ $copies-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $copies } no guardados, porque las copias virtuales no tienen archivo lateral
}{ $unread-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $unread } con otros metadatos no sobrescritos
}{ $failed-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $failed } con error
}{ $details-kind ->
    [zero] { "" }
   *[nonzero] { ": " }{ $technical-details }
}
library-overwrite-question = ¿Sobrescribir los archivos laterales de { $count ->
    [one] { $count } foto
   *[other] { $count } fotos
}?
library-overwrite-text = Estos archivos contienen valoraciones, palabras clave, títulos o ediciones que no están en la biblioteca. Esos valores estándar pueden perderse si sobrescribes los archivos. Para conservarlo, cancela y reimporta primero los metadatos. Las ediciones de otras aplicaciones permanecen en los archivos. Los comentarios desconocidos o más recientes siguen bloqueando la sobrescritura; reimpórtalos de forma explícita para que los hilos se puedan fusionar.
action-overwrite = Sobrescribir
library-error-overwrite-sidecars = Error al sobrescribir los archivos laterales: { $technical-details }
library-overwrite-sidecars-question = ¿Sobrescribir los archivos laterales?
library-overwrite-sidecars-text = Las valoraciones, palabras clave, títulos y otros valores estándar que solo existen en estos archivos pueden perderse. Las ediciones de otras aplicaciones permanecen en los archivos. Los comentarios desconocidos o más recientes siguen bloqueando la sobrescritura y requieren una reimportación explícita para que los hilos se puedan fusionar.
library-reimport-question = ¿Reimportar los metadatos desde los archivos laterales?
library-reimport-text = Los metadatos estándar de la biblioteca, como las valoraciones y las palabras clave, se reemplazan por los de los archivos laterales XMP. Esto no se puede deshacer. Las ediciones solo se reemplazan si Lumenark las escribió, y permanecen en el historial. Los comentarios se fusionan por ID estable y revisión en lugar de reemplazarse; los sobres de comentarios ilegibles se informan y no se importan parcialmente.
action-reimport = Reimportar
library-reimport-preview-question = ¿Reimportar { $count ->
    [one] { $count } foto
   *[other] { $count } fotos
}?
library-reimport-preview-text = Los metadatos estándar y personalizados se reemplazan con esta reimportación. Los comentarios se fusionan por ID estable y revisión, así que las entradas únicas de cada lado se conservan; un sobre ilegible se informa sin importar parcialmente sus entradas. Revisa las asignaciones de revelado externas y todos los problemas de compatibilidad. Las asignaciones externas confirmadas cambian solo sus controles globales correspondientes; las ediciones de revelado no relacionadas y el XMP externo se conservan.
library-error-preview-reimport = Error al obtener la vista previa de la reimportación: { $technical-details }
library-error-reimport = Error al reimportar los metadatos: { $technical-details }
library-status-reimport = Metadatos: { $replaced } reimportados{ $without-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $without } sin archivo lateral
}{ $orphaned-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $orphaned } sin ediciones, que pertenecen a una copia eliminada
}{ $developed-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $developed } asignaciones de revelado externas
}{ $comments-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $comments } con comentarios no importados
}{ $failed-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $failed } con error
}{ $details-kind ->
    [zero] { "" }
   *[nonzero] { ": " }{ $technical-details }
}
library-sidecar-native-graph = El grafo nativo de Lumenark tiene prioridad sobre los ajustes externos.
library-sidecar-custom-metadata = Metadatos personalizados
library-sidecar-custom-metadata-issue = { $field }: { $kind ->
    [invalid-envelope] Sobre de metadatos personalizados no válido
    [unsupported-version] Versión de metadatos personalizados no compatible
    [invalid-definition] Definición de campo personalizado no válida
    [unsupported-definition] Definición de campo personalizado no compatible
    [definition-conflict] Definición de campo personalizado en conflicto
    [duplicate-field] Campo personalizado duplicado
   *[invalid-value] Valor de campo personalizado no válido
}
library-sidecar-comments-not-imported = Comentarios no importados: { $reason }
library-sidecar-assumed-process = proceso 2012 asumido
library-sidecar-unknown-process = desconocido
library-sidecar-mapping-summary = { $source } — asignación v{ $mapping-version }, proceso { $process }. Las asignaciones de parámetros no garantizan la identidad de píxeles.
library-sidecar-not-read = Archivos laterales no leídos
library-sidecar-settings-text = Escribir archivos laterales XMP junto a las fotos
library-sidecar-settings-hint = Otras aplicaciones pueden leer valoraciones, palabras clave, títulos y más desde ellos. Las ediciones están incluidas, pero solo Lumenark las entiende. Esto también crea archivos para las fotos que ya están en la biblioteca.
library-sidecar-naming = Nombres de los archivos nuevos
library-sidecar-naming-with-extension = foto.cr3.xmp (darktable, digiKam)
library-sidecar-naming-without-extension = foto.xmp (Lightroom, Capture One)
library-sidecar-writing = Escribiendo archivos laterales…
library-sidecar-missing-photos = { $count ->
    [one] { $count } foto no encontrada. Conecta su unidad para escribir el archivo lateral.
   *[other] { $count } fotos no encontradas. Conecta su unidad para escribir los archivos laterales.
}
library-sidecar-not-written = No escrito
library-sidecar-unread-title = Contienen metadatos que no están en la biblioteca
library-sidecar-unread-hint = Para conservarlo, selecciona las fotos en la biblioteca y reimporta sus metadatos.
action-try-again = Reintentar
library-sidecar-overwrite = Sobrescribir…

# Library gallery feedback. Author and gallery names are user content.
library-feedback-new = Nuevos comentarios y valoraciones de las galerías: { $count ->
    [one] { $count } foto
   *[other] { $count } fotos
}
library-error-feedback-ask = Error al solicitar los comentarios de las galerías: { $technical-details }
library-error-feedback-store = Error al guardar un cambio: { $technical-details }
library-status-feedback-hidden = Los visitantes ya no lo ven
library-status-feedback-shown = Los visitantes lo ven de nuevo
library-error-feedback-change-visible = Error al cambiar lo que ven los visitantes: { $technical-details }
library-error-feedback-change-visible-not-found = Error al cambiar lo que ven los visitantes: el Hub no pudo hacerlo: el Hub no lo conoce
library-status-feedback-one-new = Un nuevo comentario o valoración en tus galerías
library-status-feedback-new = { $count } comentarios o valoraciones nuevos en tus galerías
library-error-feedback-store-gallery = Error al guardar los comentarios de una galería: { $technical-details }
library-error-feedback-read = Error al leer los comentarios de las galerías: { $technical-details }
library-error-feedback-store-seen = Error al guardar lo que has visto: { $technical-details }
library-status-feedback-busy = Lumenark está consultando al Hub. Reintenta en un momento
library-status-feedback-connect-hub = Conéctate primero al Hub, en Ajustes, en la página Colaboración
library-feedback-from-galleries = De las galerías
library-feedback-average = ★ { $average } de { $count } visitantes
action-use = Usar
library-feedback-use-hint = Da tú mismo lo mismo a la foto
library-feedback-used-hint = La foto ya tiene lo mismo de ti
library-feedback-visitor = Visitante
library-feedback-author-hint = «{ $author }», visitante de la galería «{ $gallery }», { $time }
library-feedback-new-badge = Nuevo
library-feedback-gallery = Galería «{ $gallery }»
library-feedback-hidden = Oculto
action-show-again = Mostrar de nuevo
library-feedback-show-again-hint = Todos los visitantes de la galería lo ven de nuevo
action-hide = Ocultar
library-feedback-hide-hint = Ningún visitante de la galería lo ve ya

# Library shared projects. Project, member, and author names are user content;
# { $problem } and { $reason } are raw service diagnostics. { $rights } is a
# stable app-side key; the *-kind arguments are stable app-side keys.
library-status-shared-no-access = Ya no tienes acceso a «{ $name }». Permanece en este equipo hasta que lo elimines
library-status-received-changes = Cambios recibidos de { $count ->
    [one] { $count } foto
   *[other] { $count } fotos
} en «{ $name }»
library-status-removed-for-everyone = Alguien quitó { $count ->
    [one] { $count } foto
   *[other] { $count } fotos
} para todos. Los archivos están en la papelera
library-error-read-shared-projects = Error al leer los proyectos compartidos: { $technical-details }
library-error-shared-not-synced = Los proyectos compartidos no están sincronizados: { $technical-details }
library-shared-removed-by = { $by } quitó esta foto del proyecto compartido
library-shared-removed-note = Sigue en este equipo. Lo que hagas con ella no se envía a los demás.
library-shared-removed-hint = Sus ediciones, valoraciones y descripciones compartidas se restablecieron
library-shared-bring-back = Traer de vuelta las ediciones
library-shared-remove-here = Quitar aquí también…
library-shared-newer-edits = Alguien editó esta foto con una versión más reciente de Lumenark. Actualiza Lumenark para verla. Hasta entonces, tus ediciones permanecen en este equipo.
library-error-bring-edits-back = Error al traer de vuelta las ediciones: { $technical-details }
library-status-edits-back = Las ediciones están de vuelta. Puedes deshacerlas en el historial
library-shared-limits-view = Solo puedes ver esta foto de un proyecto compartido. Para editarla, crea una copia virtual, que los demás no ven, o pide el permiso al propietario del proyecto.
library-shared-limits-comment = Puedes comentar y valorar esta foto de un proyecto compartido. Para editarla, crea una copia virtual, que los demás no ven, o pide el permiso al propietario del proyecto.
library-note-for-others-delete =  Se avisa a los demás con el proyecto compartido, y los archivos que recibieron van a su papelera.
library-note-for-others-keep =  Se avisa a los demás con un proyecto compartido, y sus archivos también permanecen.
library-error-retry-sync = Error al reintentar: { $technical-details }
library-sign-synced = Compartido, sincronizado
library-sign-busy = Compartido, sincronizando
library-sign-off = Compartido, sin conexión
library-sign-attention = Compartido, necesita atención
library-sign-ended = Ya no tienes acceso a este proyecto. Permanece en este equipo hasta que lo elimines
library-sign-conflict-one = Tú y otra persona cambiaron el mismo valor. Haz clic para decidir
library-sign-conflicts = Tú y otros cambiaron los mismos { $count } valores. Haz clic para decidir
library-sign-refused = { $count ->
    [one] El Hub no aceptó un cambio
   *[other] El Hub no aceptó { $count } cambios
}
library-sign-too-new = Alguien editó fotos con una versión más reciente de Lumenark. Actualízala para verlas
library-sign-hub-off = El Hub de Lumenark está apagado, o este proyecto está en otro{ $waiting-kind ->
    [zero] { "" }
    [one] { ". Una foto o carpeta espera a ser enviada" }
   *[many] { ". " }{ $waiting } fotos o carpetas esperan a ser enviadas
}
library-sign-problem = { $problem }{ $waiting-kind ->
    [zero] { "" }
    [one] { ". Una foto o carpeta espera a ser enviada" }
   *[many] { ". " }{ $waiting } fotos o carpetas esperan a ser enviadas
}
library-sign-trash-problem = Alguien quitó fotos para todos, pero { $problem-kind ->
    [refresh-failed] Los archivos se movieron, pero falló la actualización de la biblioteca: { $technical-details }
    [recheck-photo-failed] No se pudo volver a comprobar la foto antes de procesarla: { $technical-details }
    [changed-before-processing] El catálogo o los archivos cambiaron antes de procesar. Se conservaron sus entradas; reintenta la acción de papelera
    [catalog-changed-during-move] El catálogo cambió mientras se movían los archivos. Se conservaron sus entradas; no se movieron más archivos
    [recheck-catalog-failed] No se pudo volver a comprobar el catálogo mientras se movían los archivos: { $technical-details }. Se conservaron sus entradas; no se movieron más archivos
    [move-failed] No se pudo mover { $problem-path } a la papelera: { $technical-details }
    [catalog-changed-retry] El catálogo cambió mientras se movían los archivos. Se conservaron sus entradas; reintenta la acción de papelera
    [catalog-remove-failed] Los archivos se movieron a la papelera, pero falló la eliminación de las entradas del catálogo: { $technical-details }
    [same-file-as-companion] El original y su compañero son el mismo archivo
    [compare-companion-failed] No se pudo comparar el original con su compañero: { $technical-details }
    [inspect-sidecars-failed] No se pudieron inspeccionar los archivos laterales de { $problem-path }: { $technical-details }
    [sidecar-cataloged-as-photo] El archivo lateral { $problem-path } también está catalogado como la foto { $problem-other }
    [check-sidecar-cataloged-failed] No se pudo comprobar si el archivo lateral { $problem-path } está catalogado: { $technical-details }
    [check-sidecar-ownership-failed] No se pudo comprobar la propiedad del archivo lateral { $problem-path }: { $technical-details }
    [sidecar-shared] El archivo lateral { $problem-path } también lo usa { $problem-other }; selecciona cada foto que lo comparta
    [file-shared] { $problem-path } también lo usa { $problem-other } (ID de catálogo { $problem-catalog-id }). Selecciona cada copia virtual y referencia antes de moverlo a la papelera
    [not-regular-file] { $problem-path } no es un archivo regular
    [file-missing] Falta { $problem-path }
    [file-inaccessible] No se puede acceder a { $problem-path }: { $technical-details }
    [check-shared-failed] No se pudo comprobar si { $problem-path } está compartido: { $technical-details }
    [duplicate-path-in-plan] { $problem-path } tiene más de una ruta en el plan de eliminación; no se movió ningún archivo de las unidades afectadas
    [same-file-check-failed] No se pudo comprobar si { $problem-path } y { $problem-other } son el mismo archivo: { $technical-details }; no se movió ningún archivo de las unidades afectadas
   *[raw] { $technical-details }
}
library-sign-waiting-files = Compartido. Esperando los archivos de { $count ->
    [one] { $count } foto
   *[other] { $count } fotos
} de otro equipo
library-sign-synced-time = Compartido. Todo está sincronizado{ $time-kind ->
    [zero] { "" }
   *[nonzero] { ", por última vez a las " }{ $time }
}
library-sign-syncing = Compartido. Sincronizando{ $waiting-kind ->
    [zero] { "" }
    [one] { ". Una foto o carpeta espera a ser enviada" }
   *[many] { ". " }{ $waiting } fotos o carpetas esperan a ser enviadas
}

# Library awaited-photo previews.
library-awaited-video-short = No está en este equipo
library-awaited-video-long = Este video está en otro equipo. En este proyecto solo se comparten vistas previas de las fotos
library-awaited-no-file-short = El archivo aún no está aquí
library-awaited-no-file-long = El archivo está en otro equipo. Llega cuando Lumenark está abierto allí
library-awaited-outdated-short = Esperando una vista previa nueva
library-awaited-outdated-long = Alguien editó esta foto después de crear la vista previa. Una nueva llega cuando Lumenark está abierto en un equipo con el original
library-awaited-preview-short = Vista previa
library-awaited-preview-original-long = El original está en camino. Puedes editar la foto cuando esté aquí
library-awaited-preview-only-long = En este proyecto solo se comparten vistas previas. Puedes valorar y describir la foto, pero no editarla

# Library shared-projects window. { $rights } and { $field } are stable
# app-side keys.
library-rights-name = { $rights ->
    [owner] Tuyo
    [edit] Puedes editar
    [comment-and-rate] Puedes comentar y valorar
   *[view] Puedes ver
}
library-connect-hub = Conéctate primero al Hub, en Ajustes, en la página Colaboración
library-connect-hub-page = Conéctate primero al Hub, en Ajustes, en la página Colaboración.
library-shared-projects-title = Proyectos compartidos
library-shared-on-this-computer = En este equipo
library-shared-none-can-share = Ninguno. Para compartir un proyecto, elige «Compartir…» en su menú.
library-shared-none-cannot-share = Ninguno. Para participar en un proyecto, introduce el código de una invitación.
library-waiting-for-hub = Esperando al Hub…
library-shared-too-large = { $count ->
    [one] { $count } foto no se puede enviar
   *[other] { $count } fotos no se pueden enviar
}, porque el Hub no acepta archivos de este tamaño
library-shared-show-photos = Mostrar fotos
library-shared-decide = Decidir…
library-shared-delete-received = Eliminar archivos recibidos…
library-shared-keep-normal = Conservar como proyecto normal…
library-shared-keep-only-here = Conservar solo aquí
library-shared-keep-only-here-hint = No enviar los cambios que el Hub no aceptó. Los demás no los ven
library-shared-only-in-hub = Solo en el Hub
library-shared-none-other = Ninguno. Los proyectos que compartes o en los que participas en otro equipo aparecen aquí.
library-shared-add-to-computer = Añadir a este equipo
library-shared-join-with-code = Unirse con un código
library-shared-code-hint = Código de una invitación
library-shared-join = Unirse
library-share-question = ¿Compartir «{ $name }»?
library-share-question-text = { $count ->
    [one] { $count } foto se envía
   *[other] { $count } fotos se envían
} con sus ediciones, valoraciones, palabras clave, descripciones, ubicaciones y comentarios a { $server }, y también los cambios posteriores. Quien gestione este Hub puede verlos.
library-share-send-originals = Enviar archivos originales
library-share-originals-hint = Los demás pueden editar las fotos y ver todas las ediciones de inmediato.
library-share-previews-hint = Los demás solo reciben imágenes más pequeñas, que pueden valorar y describir.
library-share-files-hint = Los archivos se envían mientras Lumenark está abierto en este equipo.
action-share = Compartir
library-stop-sharing-question = ¿Dejar de compartir?
library-stop-sharing-text = Se convierte en un proyecto normal en este equipo, con todas las fotos y ediciones. Los cambios que aún no se enviaron se quedan solo aquí.{ $without-kind ->
    [zero] { "" }
   *[nonzero] { "\u000A\u000A" }Los originales de { $without ->
        [one] { $without } foto
       *[other] { $without } fotos
    } no están en este equipo. Ya no llegarán, y después de esto no hay vista previa de ellos.
}
library-stop-sharing-accept = Dejar de compartir
library-stop-for-everybody = Para todos
library-stop-for-everybody-hint = Los demás conservan lo que tienen, pero no reciben más cambios.
library-leave-question = ¿Salir del proyecto?
library-leave-text = No recibes más cambios, en ninguno de tus equipos. El propietario puede invitarte de nuevo. Tus cambios que aún no se enviaron se quedan solo aquí.
action-leave = Salir
library-leave-delete-received = Eliminar lo que recibí
library-leave-delete-hint = Los archivos de los demás van a la papelera, y sus fotos y tus ediciones de ellas se quitan de la biblioteca. No puedes deshacer eso en Lumenark. Las fotos que añadas tú se conservan.
library-leave-keep-hint = Se convierte en un proyecto normal en este equipo, con todas las fotos y ediciones.
library-delete-received-question = ¿Eliminar los archivos recibidos?
library-delete-received-text = Los archivos de { $count ->
    [one] { $count } foto
   *[other] { $count } fotos
} de los demás van a la papelera. Las fotos y tus ediciones de ellas se quitan de la biblioteca. No puedes deshacer eso en Lumenark. Las fotos que añadas tú se conservan.
library-keep-normal-question = ¿Conservarlo como proyecto normal?
library-keep-normal-text = Todas las fotos y ediciones se conservan. Ya no está conectado con el proyecto compartido.
action-keep = Conservar
library-status-project-shared = «{ $name }» está compartido
library-error-share-project = Error al compartir el proyecto: { $technical-details }
library-status-project-not-shared = El proyecto ya no está compartido en este equipo
library-error-stop-sharing = Error al dejar de compartir: { $technical-details }
library-status-project-already-here = Este proyecto ya está en este equipo
library-status-receiving-project = Recibiendo «{ $name }»
library-error-add-project = Error al añadir el proyecto: { $technical-details }
library-error-leave-project = Error al salir del proyecto: { $technical-details }
library-status-moving-received-files = Moviendo los archivos recibidos a la papelera…
library-error-delete-received-files = Error al eliminar los archivos recibidos: { $technical-details }
library-error-received-not-deleted = { $count ->
    [one] { $count } foto no se pudo eliminar y permanece en la biblioteca
   *[other] { $count } fotos no se pudieron eliminar y permanecen en la biblioteca
}: { $problem-kind ->
    [refresh-failed] Los archivos se movieron, pero falló la actualización de la biblioteca: { $technical-details }
    [recheck-photo-failed] No se pudo volver a comprobar la foto antes de procesarla: { $technical-details }
    [changed-before-processing] El catálogo o los archivos cambiaron antes de procesar. Se conservaron sus entradas; reintenta la acción de papelera
    [catalog-changed-during-move] El catálogo cambió mientras se movían los archivos. Se conservaron sus entradas; no se movieron más archivos
    [recheck-catalog-failed] No se pudo volver a comprobar el catálogo mientras se movían los archivos: { $technical-details }. Se conservaron sus entradas; no se movieron más archivos
    [move-failed] No se pudo mover { $problem-path } a la papelera: { $technical-details }
    [catalog-changed-retry] El catálogo cambió mientras se movían los archivos. Se conservaron sus entradas; reintenta la acción de papelera
    [catalog-remove-failed] Los archivos se movieron a la papelera, pero falló la eliminación de las entradas del catálogo: { $technical-details }
    [same-file-as-companion] El original y su compañero son el mismo archivo
    [compare-companion-failed] No se pudo comparar el original con su compañero: { $technical-details }
    [inspect-sidecars-failed] No se pudieron inspeccionar los archivos laterales de { $problem-path }: { $technical-details }
    [sidecar-cataloged-as-photo] El archivo lateral { $problem-path } también está catalogado como la foto { $problem-other }
    [check-sidecar-cataloged-failed] No se pudo comprobar si el archivo lateral { $problem-path } está catalogado: { $technical-details }
    [check-sidecar-ownership-failed] No se pudo comprobar la propiedad del archivo lateral { $problem-path }: { $technical-details }
    [sidecar-shared] El archivo lateral { $problem-path } también lo usa { $problem-other }; selecciona cada foto que lo comparta
    [file-shared] { $problem-path } también lo usa { $problem-other } (ID de catálogo { $problem-catalog-id }). Selecciona cada copia virtual y referencia antes de moverlo a la papelera
    [not-regular-file] { $problem-path } no es un archivo regular
    [file-missing] Falta { $problem-path }
    [file-inaccessible] No se puede acceder a { $problem-path }: { $technical-details }
    [check-shared-failed] No se pudo comprobar si { $problem-path } está compartido: { $technical-details }
    [duplicate-path-in-plan] { $problem-path } tiene más de una ruta en el plan de eliminación; no se movió ningún archivo de las unidades afectadas
    [same-file-check-failed] No se pudo comprobar si { $problem-path } y { $problem-other } son el mismo archivo: { $technical-details }; no se movió ningún archivo de las unidades afectadas
   *[raw] { $technical-details }
}
library-status-removed-others = { $count ->
    [one] Se quitó { $count } foto de los demás
   *[other] Se quitaron { $count } fotos de los demás
} de este equipo
library-status-changes-stay-here = Estos cambios se quedan solo en este equipo
library-error-keep-changes = Error al conservar los cambios: { $technical-details }
library-error-store-project-settings = Error al guardar los ajustes del proyecto: { $technical-details }
library-member-rights = { $rights ->
    [view] Ver
    [comment-and-rate] Comentar y valorar
    [edit] Editar
   *[owner] Propietario
}
library-member-rights-hint = { $rights ->
    [view] Ven las fotos con todas las ediciones y reciben los archivos.
    [comment-and-rate] También pueden escribir comentarios, dar estrellas y poner etiquetas de color.
   *[edit] Pueden cambiarlo todo, y también añadir y quitar fotos.
}
library-members-owner-only = Solo el propietario del proyecto puede invitar y quitar personas.
library-members-delete-files = Eliminar archivos para todos
library-members-delete-files-hint = Si alguien quita una foto del proyecto, el archivo que los demás recibieron va a su papelera. Los archivos que añadieron ellos mismos siempre se conservan, y también las fotos con cambios que aún no se enviaron. Sin esto, los archivos recibidos nunca se eliminan.
library-members-header = Miembros
action-refresh = Actualizar
library-members-nobody = Nadie más tiene acceso.
library-members-since = desde { $date }
library-members-remove = Quitar…
library-members-invite = Invitar a alguien
library-members-no-permissions = Esta versión del Hub no tiene permisos, así que todos los que invites pueden cambiarlo todo. Actualiza el Hub para elegir qué pueden hacer.
library-members-they-can = Pueden
library-members-create-code = Crear un código
library-members-invitation-text = Para una persona, con el permiso «{ $rights }». Funciona durante { $minutes } minutos más.
library-members-invitation-hint = También necesitan la dirección del Hub. Introducen ambos en Ajustes, en la página Colaboración, o solo el código en «Proyectos compartidos» si ya usan este Hub.
library-members-title = Personas en «{ $name }»
library-members-remove-question = ¿Quitar a { $name } del proyecto?
library-members-remove-text = No recibe más cambios, en ninguno de sus equipos. Los archivos y las ediciones que ya recibió se conservan en su poder, y nadie puede quitárselos.
library-conflict-field = { $field ->
    [edits] Ediciones
    [rating] Valoración
    [color] Etiqueta de color
    [flag] Marca
    [title] Título
    [caption] Leyenda
    [creator] Creador
    [copyright] Derechos de autor
    [location] Ubicación
    [capture-time] Hora de captura
    [custom] Campo personalizado
    [name] Nombre
   *[value] Valor
}
library-conflict-value-none = Ninguno
library-conflict-value-rating = { $value } de 5 estrellas
library-conflict-value-rejected = Rechazada
library-conflict-value-picked = Destacada
library-conflict-value-removed = Eliminada
library-conflicts-title = Cambiados por ti y por otros
library-conflicts-text = Tú y otra persona cambiaron estos valores al mismo tiempo. Tus fotos conservan tus valores hasta que decidas, y los demás conservan los suyos.
library-conflicts-keep-mine = Conservar todos los míos…
library-conflicts-use-theirs = Usar todos los suyos…
library-conflicts-field-of = { $field } de { $name }
library-conflicts-you = Tú
library-conflicts-keep-mine-button = Conservar los míos
library-conflicts-use-theirs-button = Usar los suyos
library-conflicts-use-all-question = ¿Usar { $count } valores de los demás?
library-conflicts-keep-all-question = ¿Conservar { $count } de tus valores?
library-conflicts-use-all-text = Los tuyos se reemplazan. Tus ediciones permanecen en el historial de las fotos, pero tus valoraciones, etiquetas y descripciones no se pueden recuperar.
library-conflicts-keep-all-text = Sustituyen a los de los demás en todos los equipos. Las ediciones permanecen en el historial de las fotos.
library-conflicts-use-for-all = Usar para todos
library-error-read-conflicts = Error al leer lo que tienes que decidir: { $technical-details }
library-error-store-decision = Error al guardar tu decisión: { $technical-details }

# Import progress, reports, views, and history merged from the parent branch.
import-summary = { $state ->
    [pending] Importación no iniciada
    [running] Importación en curso
    [interrupted] Importación interrumpida
    [failed] Error en la importación
    [cancelled] Importación detenida
   *[completed] Importación finalizada
}: { $added } añadidas{ $combined-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $combined } JPEG combinados con RAW
}{ $duplicates-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $duplicates } ya en la biblioteca
}{ $found-again-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $found-again } encontradas de nuevo
}{ $replaced-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $replaced } reemplazadas
}{ $with-sidecar-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $with-sidecar } con archivo lateral XMP
}{ $unsupported-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $unsupported } en otros formatos omitidas
}{ $failed-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $failed } fallidas
}{ $not-removed-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $not-removed } no eliminadas del origen
}{ $developed-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $developed } con asignaciones de revelado ajenas
}{ $left-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $left } restantes
}

import-report-title = Informe de importación

import-report-not-imported = No importadas

import-report-not-removed = Importadas, pero aún en la cámara o la tarjeta

import-report-failed-sidecars = Importadas sin su archivo lateral XMP

import-report-comment-issues = Importadas sin comentarios (se conservaron los metadatos estándar)

import-report-foreign-edits-title = Se encontraron ediciones de otras aplicaciones

import-report-foreign-edits-description = Los campos globales compatibles se importan cuando es posible. El XMP ajeno permanece en los archivos.

import-report-foreign-edit-count = { $name }: { $count ->
    [one] { $count } foto
   *[other] { $count } fotos
}

import-report-develop-title = Compatibilidad de revelado ajeno

import-report-develop-summary = { $image } — { $source } (asignación v{ $mapping-version }, proceso { $process-kind ->
    [version] { $process }
    [assumed-2012] Proceso 2012 asumido
   *[unknown] desconocido
})

import-report-develop-counts = { $mapped } asignadas, { $changed } modificadas; { $applied ->
    [applied] aplicadas
   *[not-applied] no aplicadas
}

status-importing-photos = Importando fotos…

status-import-stopping = Deteniendo…

import-action-stop = Detener importación
import-stop-question = ¿Detener esta importación?
import-stop-text = { $done } de { $total } archivos están listos. Las fotos que ya están importadas permanecen en la biblioteca, y puedes continuar con las demás más tarde. La importación sigue hasta que decidas.
import-stop-decline = Seguir importando

import-progress = { $done } de { $total }

import-job-problem = { $state ->
    [pending] Importación no iniciada
    [running] Importación en curso
    [interrupted] Importación interrumpida
    [failed] Error en la importación
    [cancelled] Importación detenida
   *[completed] Importación finalizada
}: { $technical-details }

error-import-not-finished = La importación no ha finalizado: { $technical-details }

error-import-history-read = Error al leer las últimas importaciones: { $technical-details }

error-import-history = Error al actualizar el historial de importación: { $technical-details }

import-interrupted = Se interrumpió una importación

import-left-to-import = { $count ->
    [one] { $count } foto pendiente de importar
   *[other] { $count } fotos pendientes de importar
}

import-action-show = Mostrar

import-action-continue = Continuar

import-action-continue-import = Continuar importación

import-continue-hint = Importar el resto con las mismas opciones

import-interrupted-count = { $count ->
    [one] { $count } importación fue interrumpida
   *[other] { $count } importaciones fueron interrumpidas
}

import-history-title = Historial de importación

import-history-preserved = Las fotos permanecen en la biblioteca si quitas una importación de esta lista.

import-history-empty = Aún no hay importaciones

import-history-running = Importando ahora. La barra de estado muestra el progreso

import-history-unreadable = No se pueden leer

import-action-retry-failed = Reintentar archivos fallidos

import-retry-hint = Importar de nuevo los archivos fallidos, por ejemplo después de liberar espacio en el disco

import-action-show-report = Mostrar informe

import-report-hint = Listar los archivos con problemas

import-action-remove = Quitar

import-remove-hint = Olvidar esta importación. Las fotos permanecen en la biblioteca

import-wait-finished = Espera a que termine la importación actual

import-none = Ninguna

import-button = Importar { $files-kind ->
    [photos] { $photos ->
    [one] { $photos } foto
   *[other] { $photos } fotos
}
    [videos] { $videos ->
    [one] { $videos } video
   *[other] { $videos } videos
}
   *[both] { $photos ->
    [one] { $photos } foto
   *[other] { $photos } fotos
} y { $videos ->
    [one] { $videos } video
   *[other] { $videos } videos
}
}{ $skipped-kind ->
    [zero] { "" }
   *[nonzero] { ", " }omitir { $skipped }
}

import-folder-in-library = Carpeta en la biblioteca

import-create-folder-inside = Crear una carpeta nueva en ella

import-create-folder = Crear una carpeta nueva

import-folder-name-hint = Nombre de la carpeta

import-missing-select-photos = Selecciona primero las fotos a importar

import-missing-destination = Elige primero la carpeta para las fotos

import-missing-folder-name = Escribe primero un nombre para la carpeta nueva

import-from = Desde

import-folder-with-photos = Carpeta con fotos

import-memory-card = Tarjeta de memoria: { $name }

import-camera = Cámara: { $name }

import-looking-for-devices = Buscando cámaras y tarjetas de memoria…

import-no-devices = No hay ninguna cámara ni tarjeta de memoria conectada.

import-search-again = Buscar de nuevo

import-include-subfolders = Incluir subcarpetas

import-create-source-folders = Crear las carpetas del origen

import-only-new-photos = Solo fotos nuevas

import-only-show-new-photos = Mostrar solo fotos nuevas

import-all-formats = Todos los formatos

import-select-all = Seleccionar todo

import-select-none = Seleccionar ninguna

import-photo-size-hint = Tamaño de las fotos

import-compare-library = Comparar { $count ->
    [one] { $count } foto
   *[other] { $count } fotos
} con la biblioteca…

import-compare-library-hint = La biblioteca puede que ya tenga estas fotos. Elige si omitirlas, reemplazar la foto en la biblioteca o conservar ambas

import-filter-shown = { $shown } de { $all } mostradas, { $selected } seleccionadas

import-comparing-library = Comparando con la biblioteca: { $checked } de { $all }

import-looking-similar = Buscando fotos similares: { $count } restantes

import-library-not-compared = { $count ->
    [one] { $count } foto
   *[other] { $count } fotos
} de la biblioteca aún sin comparar

import-unsupported-count = En otros formatos: { $count }

import-exports-left-out = Carpetas con exportaciones, no mostradas: { $count }

import-exports-left-out-hint = Las exportaciones de proyectos no son fotos para importar. Elige una de esas carpetas para importarlas.

import-unreadable-folders = Carpetas que no se pudieron leer: { $count }

import-not-read = No leída

import-looking-for-photos = Buscando fotos…

import-choose-source = Elige una cámara o una carpeta con fotos.

import-no-photos = No hay fotos aquí.

import-no-filter-match = Ninguna foto coincide con el filtro.

import-compare-with-library = Comparar con la biblioteca

import-compare-with-similar-new = Comparar con fotos nuevas similares

import-compare-with-similar-new-ellipsis = Comparar con fotos nuevas similares…

import-compare-with-library-ellipsis = Comparar con la biblioteca…

import-choose = Elegir…

import-combine-raw-jpeg = Combinar RAW y JPEG

import-combine-raw-jpeg-hint = Un archivo RAW y uno JPEG o HEIC con el mismo nombre en la misma carpeta pasan a ser una foto. Lumenark edita el archivo RAW y conserva el otro con él

import-include-videos = Incluir videos

import-include-videos-hint = Los videos reciben valoraciones, palabras clave y carpetas como las fotos. Se abren en el reproductor predeterminado del sistema

import-look-for-similar = Buscar fotos similares

import-look-for-similar-hint = Compara el aspecto de las fotos nuevas con las de la biblioteca, por ejemplo para encontrar copias más pequeñas. Lee cada foto por completo, así que tarda más. Las fotos similares se importan salvo que decidas lo contrario

import-similar-library-hint = Las fotos similares solo se encuentran si la biblioteca ya se comparó. Usa «Buscar fotos similares…» en la Biblioteca para eso

import-similar-disabled-camera = No para cámaras, porque sus vistas previas son demasiado pequeñas

import-leave-files = Dejarlas donde están

import-camera-copy-disabled-hint = Las fotos de una cámara o tarjeta de memoria deben copiarse, porque no siempre estará conectada

import-copy-to-folder = Copiarlas a una carpeta

import-source-stays = El origen queda como está

import-move-to-folder = Moverlas a una carpeta

import-move-hint = Cada foto se elimina del origen después de comprobar su copia

import-destination-folder = Carpeta para las fotos

import-by-date = Usar subcarpetas para año, mes y día

import-back-to-library-hint = Volver a la biblioteca (Esc)

import-folder-missing = Esta carpeta no existe: { $path }

import-project-folder = En la carpeta del proyecto en el disco

import-project-folder-hint = Sugerida porque las fotos son para este proyecto. Los archivos que ya están en su carpeta se quedan donde están. Otra elección solo cuenta esta vez.

import-new-photos = Fotos nuevas

import-preset = Preajuste

import-edits = Ediciones

import-keywords = Palabras clave

import-keywords-example-hint = Cliente X, Lugares/Italia

import-keywords-separator-hint = Separadas por comas. Una / mete una palabra clave dentro de otra

import-metadata = Metadatos

import-template-deleted = Una plantilla que fue eliminada

import-custom-template-hint = Rellena campos personalizados para los que las fotos no tienen valor

import-same-as-previous = Igual que la foto anterior

import-previous-edits-hint = Sus ajustes, sin capas, reparaciones ni el recorte

import-no-develop-presets = Guarda preajustes en Revelar para elegirlos aquí

import-only-watched-folder = Solo para una carpeta vigilada

import-delete = Eliminar

import-delete-preset-hint = La biblioteca no cambia

import-save-ellipsis = Guardar…

import-save-preset-hint = Guarda las opciones de abajo para usarlas de nuevo

import-preset-name-hint = Nombre del preajuste

import-action-save = Guardar

import-action-replace = Reemplazar

import-save-presets-error = Error al guardar los preajustes: { $technical-details }

import-edits-as-imported = Tal como se importa

import-edits-from-library = Las de la foto en la biblioteca

import-choice-name = { $choice ->
    [skip] Omitir
    [replace] Reemplazar
    [keep-both] Conservar ambas
   *[undecided] Sin decidir
}

import-choice-description = { $choice ->
    [skip] Conservar solo la foto de la biblioteca
    [replace] Usar el archivo nuevo, con las ediciones y la valoración de la biblioteca
   *[keep-both] Importar el archivo nuevo como otra foto
}

import-badge = { $kind ->
    [replaces] Reemplaza
    [keep-both] Conservar ambas
    [keep] Conservar
    [in-library] En la biblioteca
    [same-shot] Misma toma en la biblioteca
    [similar-in-library] Similar en la biblioteca
    [similar-new] Foto nueva similar
    [sharpest] Más nítida
    [stays] Se queda
   *[similar] Similar
}

import-review-title = { $side ->
    [new-file] Archivo nuevo
    [in-library] En la biblioteca
    [stays] Se queda
   *[similar] Similar
}

import-facts-label = { $field ->
    [name] Nombre
    [pixels] Píxeles
    [file-size] Tamaño del archivo
    [taken] Capturada
    [folder] Carpeta
   *[edits] Ediciones
}

import-edits-text = { $state ->
    [edited] Editada
   *[not-edited] Sin editar
}{ $rating-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $rating }
}{ $variant-kind ->
    [zero] { "" }
   *[nonzero] { ", " }copia virtual { $variant }
}

import-loading = Cargando…

import-only-small-preview = Solo la vista previa pequeña, hasta que se importe

import-all-photos = Todas las fotos

import-back-to-all-photos-hint = Volver a todas las fotos (Esc)

import-previous-photo-hint = Foto anterior (tecla flecha izquierda)

import-next-photo-hint = Foto siguiente (tecla flecha derecha)

import-review-similar-look = Parece similar. Puede ser una copia u otra foto del mismo sujeto

import-review-same-shot = Mismo nombre y hora, pero otro archivo

import-review-camera-same = Mismo nombre, tamaño y hora

import-review-identical = Los archivos son idénticos

import-copy-number = Copia { $number }

import-choice-shortcut-hint = { $choice ->
    [skip] Tecla { $number }
    [replace] El archivo anterior no se elimina. Las copias virtuales también usan el archivo nuevo. Tecla { $number }
   *[keep-both] La foto de la biblioteca no cambia. Tecla { $number }
}

import-choice-disabled-hint = La biblioteca tiene este archivo como el JPEG de una foto RAW, o solo uno de los dos es un archivo RAW. Las mismas ediciones no encajarían

import-use-choice-for-all = Usar «{ $choice ->
    [skip] Omitir
    [replace] Reemplazar
   *[keep-both] Conservar ambas
}» para todas las { $count } { $kind ->
    [identical] idénticas
   *[matching] coincidentes
} fotos

import-duplicate-counts = { $skip-kind ->
    [zero] { "" }
   *[nonzero] Omitir: { $skip }
}{ $replace-kind ->
    [zero] { "" }
   *[nonzero] { $skip-kind ->
    [zero] { "" }
   *[nonzero] { " · " }
}Reemplazar: { $replace }
}{ $keep-both-kind ->
    [zero] { "" }
   *[nonzero] { $skip-kind ->
    [zero] { $replace-kind ->
    [zero] { "" }
   *[nonzero] { " · " }
}
   *[nonzero] { " · " }
}Conservar ambas: { $keep-both }
}

import-watch-folder-with-new-photos = Carpeta con fotos nuevas

import-watch-combine-hint = El archivo RAW y el JPEG de una toma pasan a ser una foto

import-watch-show-each-large = Mostrar cada foto nueva en grande

import-watch-description = Las fotos nuevas de esta carpeta se importan de inmediato. Elige la carpeta donde el software de tu cámara guarda sus fotos.

import-watch-folder-to-watch = Carpeta a vigilar

import-watch-import-existing = Importar las fotos que ya están ahí

import-watch-missing-folder = Elige primero la carpeta a vigilar

import-watch-title = Vigilar una carpeta

import-watch-start = Empezar a vigilar

import-watching = Vigilando { $folder }

import-watching-without-exports = Vigilando { $folder }, sin las exportaciones de proyectos

import-watch-session-ended = La sesión ha terminado: { $count ->
    [one] { $count } foto
   *[other] { $count } fotos
} añadidas

import-watch-stopped = Se dejó de vigilar la carpeta: { $count ->
    [one] { $count } foto
   *[other] { $count } fotos
} añadidas

import-watch-internal-error = Se dejó de vigilar la carpeta: hubo un error interno

import-watch-new-photos = Fotos nuevas: { $count ->
    [one] { $count } foto
   *[other] { $count } fotos
}

import-watch-stop = Dejar de vigilar

import-watch-show-new-photos = Mostrar fotos nuevas

import-watch-show-new-photos-hint = Mostrar cada foto nueva en grande mientras la Biblioteca esté abierta

import-watch-not-imported = { $count } no importadas

import-watch-retry-hint = Se reintentó automáticamente

import-watch-unavailable = Carpeta vigilada no disponible

import-watch-session-count = { $name }: { $count } nuevas

import-watch-folder-count = Vigilando { $name }: { $count } nuevas

# Tethered sessions. Session names, camera models, firmware versions, setting
# values of the camera, and raw diagnostics are values and remain verbatim.
# Select keys are stable app values, not English text. The storage keys match
# the stable capturetarget values of the camera contract.
import-tether-folder-hint = Carpeta para todas las sesiones
import-tether-subfolders = { $subfolders ->
    [none] Sin subcarpetas
    [by-hour] Una subcarpeta para cada hora
   *[by-shot-number] Una subcarpeta cada 100 tomas
}
import-tether-missing-library = Instala libgphoto2 primero
import-tether-missing-session-name = Escribe primero un nombre para la sesión
import-tether-missing-folder = Elige primero dónde guardar las fotos
import-tether-install-macos = Instálalo con Homebrew: brew install libgphoto2
import-tether-install-linux = Instala el paquete libgphoto2 (Fedora) o libgphoto2-6 (Debian y Ubuntu)
import-tether-library-missing = Controlar cámaras necesita la biblioteca libre libgphoto2, que no se encontró.
import-tether-error-library-missing = libgphoto2 no está instalado: { $technical-details }
import-tether-error-in-use = Otro programa usa la cámara. Cierra los programas que muestran sus fotos
import-tether-error-disconnected = Se perdió la conexión con la cámara
import-tether-error-busy = La cámara está ocupada
import-tether-error-not-supported = La cámara no admite esto
import-tether-check-again = Comprobar de nuevo
import-tether-watch-works = «Vigilar una carpeta…» funciona sin ella.
import-tether-description = Las fotos de una sesión se guardan en una carpeta propia y se importan.
import-tether-session-label = Sesión
import-tether-session-name-hint = Nombre de la sesión
import-tether-save-folder-in = Guardar su carpeta en
import-tether-session-exists = Esta sesión ya existe y se continúa.
import-tether-session-title = Sesión con cámara conectada
import-tether-start-session = Iniciar sesión
import-tether-next-photos-title = Próximas fotos
import-tether-next-photos-description = Lo que reciben las próximas fotos de esta sesión al importarse.
import-tether-use-for-next = Usar para las próximas fotos
import-tether-setting-name = { $kind ->
    [shutter-speed] Velocidad de obturación
    [aperture] Apertura
    [iso] ISO
    [exposure-compensation] Compensación de exposición
    [white-balance] Balance de blancos
    [focus-mode] Modo de enfoque
   *[storage] Guardar fotos en
}
import-tether-setting-short-name = { $kind ->
    [iso] ISO
    [exposure-compensation] ±
    [white-balance] WB
    [focus-mode] Enfoque
   *[storage] Guardar en
}
import-tether-setting-fixed-hint = { $name }, elegido por la cámara
import-tether-storage-choice = { $storage ->
    [internal-ram] Solo este ordenador
   *[memory-card] También la tarjeta de memoria
}
import-tether-capturing = Capturando…
import-tether-capture = Capturar
import-tether-take-photo = Tomar una foto
import-tether-firmware = Firmware { $version }
import-tether-firmware-unknown = Firmware desconocido
import-tether-live-view = Vista en vivo
import-tether-connecting = Conectando…
import-tether-disconnect = Desconectar
import-tether-session-ellipsis = Sesión con cámara conectada…
import-tether-button-hint = Controlar una cámara conectada por USB e importar sus fotos de inmediato
import-tether-session-started = «{ $name }» iniciada
import-tether-camera-lost = { $model }: { $technical-details }
import-tether-saving = Guardando las últimas fotos…
import-tether-connect-hint = Conecta una cámara con un cable USB y enciéndela.
import-tether-connect-camera = Conectar { $model }
import-tether-next-photos-hint = Elige las ediciones y palabras clave que reciben las próximas fotos
import-tether-next-photos-ellipsis = Próximas fotos…
import-tether-end-session = Finalizar sesión
import-tether-live-view-of = Vista en vivo de { $model }
import-tether-close-live-view = Cerrar vista en vivo

# Stacks in the import view: new photos that look similar are shown as one photo
# until the user opens them. "Decided" groups have a choice for each photo.
import-stacks-toggle = Apilar fotos similares
import-stacks-toggle-hint = Mostrar las fotos nuevas que parecen similares como una sola. Todas se importan salvo que decidas lo contrario
import-groups-decided = { $groups ->
    [one] { $groups } grupo, { $decided } decidido
   *[other] { $groups } grupos, { $decided } decididos
}
import-groups-review = Revisar grupos…
import-groups-review-hint = Comparar fotos nuevas similares lado a lado y elegir cuáles importar
# Short labels on a small photo.
import-stack-identical = Archivos idénticos
import-stack-burst = Ráfaga · { $seconds } s
import-stack-same-time = Misma hora
import-stack-similar = Similar
# The same for the title of an open stack.
import-stack-title-identical = { $count ->
    [one] { $count } archivo idéntico
   *[other] { $count } archivos idénticos
}
import-stack-title-burst = { $count ->
    [one] Ráfaga · { $count } foto en { $seconds } s
   *[other] Ráfaga · { $count } fotos en { $seconds } s
}
import-stack-title-same-time = { $count ->
    [one] { $count } foto similar con la misma hora
   *[other] { $count } fotos similares con la misma hora
}
import-stack-title-similar = { $count ->
    [one] { $count } foto similar
   *[other] { $count } fotos similares
}
# How many photos of a stack are imported.
import-stack-imported = { $imported } de { $count }
import-stack-library = { $count } similares en la biblioteca
import-stack-open-hint = Clic para mostrarlas todas
import-stack-close-hint = Clic para ocultarlas de nuevo
import-stack-compare = Comparar…
import-stack-compare-hint = Comparar estas fotos lado a lado (barra espaciadora)
import-stack-keep-all = Conservar todas
import-stack-keep-all-hint = Importarlas todas, también los archivos idénticos, y no volver a agruparlas
import-stack-collapse = Contraer
import-stack-collapse-hint = Mostrarlas de nuevo como una pila (Esc)

# Comparing the photos of a group with the best one so far. The best photo is on
# the left, and the photo to decide about is on the right.
import-group-best = La mejor hasta ahora
import-group-number = Grupo { $number } de { $total }
import-group-counts = { $kept } conservadas · { $skipped } omitidas · { $undecided } sin decidir
import-group-previous-hint = Grupo anterior (tecla flecha arriba)
import-group-next-hint = Grupo siguiente (tecla flecha abajo)
import-group-skip = Omitir
import-group-skip-text = No importar la foto de la derecha
import-group-skip-hint = El archivo se queda donde está
import-group-keep = Conservar
import-group-keep-text = Importar ambas y no volver a agruparlas
import-group-keep-hint = Las fotos sin decisión también se importan, pero la Biblioteca las vuelve a encontrar
import-group-better = Mejor
import-group-better-text = Comparar las otras con la foto de la derecha
import-group-better-hint = Pasa a ser la mejor foto hasta ahora. Decides sobre la anterior más tarde
import-group-undecided = Sin decidir
import-group-skip-rest = Omitir el resto
import-group-skip-rest-hint = Importar solo la mejor foto de este grupo y las que conservaste
import-group-keep-rest = Conservar el resto
import-group-keep-rest-hint = Conservar todas las fotos de este grupo sobre las que no decidiste
import-group-undo = Deshacer
import-group-undo-hint = Retirar la última decisión (Ctrl+Z, o Cmd+Z en un Mac)
# A button with the key that does the same, like "Skip (X)".
import-group-with-key = { $action } ({ $key })
# The title of a photo that is clearly sharper than others of its group.
import-group-sharpest = { $title } · Más nítida
import-sharpest-hint = Claramente más nítida que otras fotos de este grupo. Comprueba las caras tú mismo, porque un fondo nítido también cuenta
import-group-identical-hint = Solo uno de estos archivos se importa salvo que conserves más
import-groups-all-decided = Decidiste sobre todos los grupos
# Develop shell: the tool tabs beside the photo. Widget and scroll identities
# use the stable DevelopTab key, never these labels.
develop-tab-looks = Looks
develop-tab-light = Luz
develop-tab-color = Color
develop-tab-detail = Detalle
develop-tab-mask = Máscara
develop-tab-lens = Objetivo
develop-tab-crop = Recorte
develop-tab-history = Historial
develop-tab-looks-help = Perfil de cámara, looks y preajustes
develop-tab-light-help = Exposición, contraste y curvas
develop-tab-color-help = Balance de blancos, saturación, blanco y negro, colores individuales y gradación de color
develop-tab-detail-help = Enfoque, reducción de ruido, piel suave, viñeta y grano
develop-tab-mask-help = Opacidad, modo de fusión y área de la capa seleccionada
develop-tab-lens-help = Corrige la distorsión, los flecos de color y las esquinas oscuras
develop-tab-crop-help = Recorta, endereza, corrige la perspectiva, gira o voltea la foto
develop-tab-history-photo-help = Instantáneas, pasos de edición e información de la foto

# Develop photo info, in the History tab. The values are raw data: filenames, camera and lens
# metadata, coordinates, and dimensions stay verbatim.
develop-info-title = Información
develop-info-file = Archivo
develop-info-format = Formato
develop-info-size = Tamaño
develop-info-cropped = Recortada
develop-info-hdr = HDR
# { $stops } is the raw number of stops, formatted by the app.
develop-info-hdr-value = Luces hasta { $stops } pasos por encima del blanco
develop-info-taken = Fecha de captura
develop-info-camera = Cámara
develop-info-lens = Objetivo
develop-info-focal-length = Distancia focal
develop-info-aperture = Apertura
develop-info-iso = ISO
develop-info-shutter = Obturador
develop-info-location = Ubicación
develop-info-focus-area = Área de enfoque
develop-info-focus-distance = Distancia de enfoque

# Develop history panel chrome.
develop-history-snapshot-name-hint = Nombre de instantánea
develop-history-new-snapshot = Nueva instantánea
develop-history-rename-snapshot = Renombrar instantánea
develop-history-snapshots-section = Instantáneas
develop-history-steps-section = Pasos

# Develop history step descriptors. Services deliver presentation-neutral
# descriptors, and these complete messages format them. Snapshot names, author
# names, look names, and layer names are raw values and stay verbatim in their
# arguments. Summaries take each part as a complete message in a named
# argument, so translations can reorder them.
develop-history-unedited = Sin editar
develop-history-first-edits = Primeras ediciones
develop-history-back = Volver a un paso anterior
develop-history-one-part = { $part }
develop-history-two-parts = { $first }, { $second }
develop-history-count = { $count ->
    [one] { $count } cambio
   *[other] { $count } cambios
}
develop-history-author = { $author }: { $step }
develop-history-part-camera-profile = Perfil de cámara
develop-history-part-ai-noise-removal = Reducción de ruido con AI
develop-history-part-repair = Reparación
develop-history-part-lens-correction = Corrección de objetivo
develop-history-part-crop = Recorte
# { $kind } is a stable select key of the adjustment group, not display text.
# Shared with the adjustments panels through the same stable mapping.
develop-adjustment-name = { $kind ->
    [noise-reduction] Reducción de ruido
    [skin] Piel
    [white-balance] Balance de blancos
    [light] Luz
    [curves] Curvas
    [mixer] Mezclador de color
    [black-white] Blanco y negro
    [color] Color
    [grading] Gradación de color
    [sharpening] Enfoque
    [vignette] Viñeta
   *[grain] Grano
}
# { $slider } is a stable select key of the light slider, not display text.
develop-light-slider-name = { $slider ->
    [exposure] Exposición
    [brightness] Brillo
    [contrast] Contraste
    [highlights] Luces
    [shadows] Sombras
    [whites] Blancos
   *[blacks] Negros
}
# { $name } is the raw look name.
develop-history-part-look = Look «{ $name }»
develop-history-part-no-look = Sin look
# { $name } is the raw layer name.
develop-history-part-layer-added-one = Añadir «{ $name }»
develop-history-part-layer-added-count = { $count ->
    [one] Añadir { $count } capa
   *[other] Añadir { $count } capas
}
develop-history-part-layer-removed-one = Eliminar «{ $name }»
develop-history-part-layer-removed-count = { $count ->
    [one] Eliminar { $count } capa
   *[other] Eliminar { $count } capas
}
develop-history-part-layers-changed = Capas
develop-history-part-layer-one = Capa «{ $name }»
develop-history-part-layer-order = Orden de las capas

# Develop editor shell: dock titles, the variant selector, and statuses.
# Variant numbers, missing add-on names, and diagnostics are raw values and
# stay verbatim in their arguments. Mixer colors use stable select keys.
develop-dock-layers = Capas
develop-variant-original = Original
develop-variant-copy = Copia { $number }
develop-variant-new-copy = Nueva copia virtual
develop-variant-new-copy-hint = Edita la misma foto de otra forma. El archivo no se copia
develop-status-variant-created = Copia virtual { $number } creada
develop-error-variant-create = Error al crear una copia virtual: { $technical-details }
# { $kind } is a stable select key, not display text; { $number } is the raw
# variant number, supplied for both branches. The status keeps only these
# stable values, so it rerenders after a language change.
develop-status-variant-shown = { $kind ->
    [original] Se muestra: Original
   *[copy] Se muestra: Copia { $number }
}
develop-error-variant-open = Error al abrir la copia: { $technical-details }
develop-error-histogram = Error al calcular el histograma: { $technical-details }
develop-no-photo-open = No hay ninguna foto abierta
develop-background-title = Fondo
develop-background-hint = Cambia toda la foto. Añade una capa para cambiar una parte
develop-dust-repair-count = { $count ->
    [one] { $count } reparación
   *[other] { $count } reparaciones
}
develop-error-preview-update = Error al actualizar la vista previa: { $technical-details }
develop-error-preview-before-update = Error al actualizar la vista previa del antes: { $technical-details }
develop-error-mask-edit = Error al editar la máscara: { $technical-details }
develop-status-no-mixer-color = No hay ningún color que cambiar. Haz clic en algo menos gris
develop-error-mixer-color-pick = Error al elegir un color del mezclador: { $technical-details }
# { $color } is a stable select key of the mixer color, not display text, so
# the whole status is localized.
develop-status-mixer-color-chosen = { $color ->
    [red] Rojo elegido en el mezclador de color
    [orange] Naranja elegido en el mezclador de color
    [yellow] Amarillo elegido en el mezclador de color
    [green] Verde elegido en el mezclador de color
    [aqua] Aqua elegido en el mezclador de color
    [blue] Azul elegido en el mezclador de color
    [purple] Púrpura elegido en el mezclador de color
   *[magenta] Magenta elegido en el mezclador de color
}
# { $names } are the raw missing add-on names, joined only at render.
develop-missing-add-ons-warning = Esta foto se ve diferente donde se editó. En este ordenador no: { $names }

# Adjustments panel. Section titles reuse develop-adjustment-name and the seven
# light sliders reuse develop-light-slider-name. Kelvin values, pixel and degree
# units, and the numeric curve readout are raw values and stay verbatim.
develop-wb-pick-gray = Elegir gris
develop-wb-pick-gray-hint = Haz clic en algo de la foto que deba ser gris
develop-wb-kelvin = Kelvin
develop-wb-presets = Preajustes:
# { $preset } is a stable select key of a white-balance preset, not display
# text. { $name } is the raw preset name, shown verbatim by the `other` branch
# so an unknown future preset is never mislabeled as a known one.
develop-wb-preset-name = { $preset ->
    [daylight] Luz diurna
    [cloudy] Nublado
    [shade] Sombra
    [tungsten] Tungsteno
    [fluorescent] Fluorescente
    [flash] Flash
   *[other] { $name }
}
develop-wb-temperature = Temperatura
develop-wb-tint = Matiz
# { $channel } is a stable select key of a curve channel. RGB is a technical
# token and stays unchanged in every catalog.
develop-channel-name = { $channel ->
    [rgb] RGB
    [red] Rojo
    [green] Verde
   *[blue] Azul
}
# { $name } is a complete channel-name message.
develop-channel-edited = { $name } •
develop-curve-remove-point = Quitar punto
develop-curve-remove-point-hint = Haz clic en la curva para añadir o seleccionar un punto
develop-mixer-not-used-bw = No se usa en blanco y negro
develop-sharpening-amount = Cantidad
develop-sharpening-radius = Radio
develop-sharpening-threshold = Umbral
develop-sharpening-hint = Radio: tamaño de los detalles. Umbral: deja fuera el ruido y las zonas lisas.
develop-noise-luminance = Luminancia
develop-noise-keep-detail = Mantener detalle
develop-noise-color = Color
develop-skin-smoothness = Suavidad
develop-skin-even-color = Color uniforme
develop-skin-keep-pores = Mantener poros
develop-skin-size = Tamaño
develop-skin-hint = Para una capa que selecciona piel. Color uniforme: debilita las zonas rojas. Tamaño: de la mayor irregularidad de la foto, aproximadamente el ancho de una espinilla.
develop-vignette-amount = Cantidad
develop-vignette-midpoint = Punto medio
develop-vignette-roundness = Redondez
develop-vignette-feather = Difuminado
develop-vignette-hint = Punto medio: distancia desde el centro. Redondez: a la izquierda un rectángulo, a la derecha un círculo. Difuminado: lo suave que es el borde.
develop-grain-amount = Cantidad
develop-grain-size = Tamaño
develop-grain-roughness = Rugosidad
develop-grain-hint = Amplía al 100% para valorarlo. Las imágenes pequeñas muestran menos.
develop-color-vibrance = Intensidad
develop-color-saturation = Saturación
develop-slider-reset-hint = Haz doble clic para restablecer

# Color tools: the color mixer, color grading, and black and white.
# { $color } is a stable select key of a mixer color, not display text.
develop-mixer-color-name = { $color ->
    [red] Rojo
    [orange] Naranja
    [yellow] Amarillo
    [green] Verde
    [aqua] Aqua
    [blue] Azul
    [purple] Púrpura
   *[magenta] Magenta
}
develop-pick-from-photo = Elegir de la foto
develop-mixer-pick-hint = Haz clic en un color de la foto para elegirlo aquí
develop-mixer-hue = Tono
# { $before } and { $after } are stable select keys of the neighboring mixer
# colors. English lowercases the color names here, unlike the standalone labels.
develop-mixer-hue-hint = Izquierda: más { $before ->
    [red] rojo
    [orange] naranja
    [yellow] amarillo
    [green] verde
    [aqua] aqua
    [blue] azul
    [purple] púrpura
   *[magenta] magenta
}. Derecha: más { $after ->
    [red] rojo
    [orange] naranja
    [yellow] amarillo
    [green] verde
    [aqua] aqua
    [blue] azul
    [purple] púrpura
   *[magenta] magenta
}.
develop-mixer-saturation = Saturación
develop-mixer-luminance = Luminancia
# { $tone } is a stable select key of a grading tone, not display text.
develop-tone-name = { $tone ->
    [shadows] Sombras
    [midtones] Tonos medios
   *[highlights] Luces
}
develop-grading-wheel-hint = Arrastra en la rueda para añadir un color. Doble clic lo quita
develop-grading-hue = Tono
develop-grading-saturation = Saturación
develop-grading-luminance = Luminancia
develop-grading-blending = Fusión
develop-grading-balance = Equilibrio
develop-grading-hint = Fusión: cuánto se solapan los tonos. Equilibrio: a la izquierda cuentan más tonos como sombras, a la derecha como luces.
develop-bw-remove-color = Quitar color
develop-bw-remove-color-hint = La gradación de color sigue funcionando, por ejemplo para el sepia
develop-bw-filter = Filtro
# { $filter } is a stable select key of a black-and-white filter, not display
# text. { $name } is the raw filter name, shown verbatim by the `other` branch
# so an unknown value is never mislabeled as a known filter.
develop-bw-filter-name = { $filter ->
    [none] Ninguno
    [yellow] Amarillo
    [orange] Naranja
    [red] Rojo
    [green] Verde
    [blue] Azul
   *[other] { $name }
}
develop-bw-filter-custom = Personalizado
develop-bw-filter-hint = Como un filtro de color delante del objetivo

# Hue-range wheel for masks. The degree unit and the color readout are raw.
develop-hue-pick-hint = Haz clic en un color de la foto para mover el rango hasta allí
develop-hue-wheel-hint = Arrastra el rango a otros colores, sus lados para hacerlo más ancho y sus curvas para elegir cuán saturados sean los colores.{ "\u000A" }El gris está en el medio. Haz clic fuera para mover el rango allí
develop-hue-hue = Tono
develop-hue-width = Ancho
develop-hue-least-saturated = Menos saturado
develop-hue-most-saturated = Más saturado
develop-hue-smoothness = Suavidad
develop-error-hue-pick = Error al elegir un color: { $technical-details }
develop-status-hue-gray = Esto es gris. Haz clic en algo con color

# Grey picker for the white balance. The RGB percent readout is a raw technical
# value and stays verbatim.
develop-error-grey-pick = Error al elegir el balance de blancos: { $technical-details }
develop-status-grey-too-dark = Demasiado oscuro para ver un color ahí. Haz clic en un gris más claro
develop-status-grey-too-bright = Demasiado claro ahí, así que se pierde su color. Haz clic en un gris más oscuro
develop-status-grey-out-of-range = Este color es demasiado intenso para volverse gris. El balance de blancos está en su límite
develop-status-grey-set = Balance de blancos ajustado
develop-grey-hint-too-dark = Demasiado oscuro
develop-grey-hint-too-bright = Demasiado claro
develop-grey-hint-gray = Ya es gris
develop-grey-hint-colorful = Demasiado colorido
develop-grey-hint-click = Haz clic para hacerlo gris

# Histogram. The style choices reuse histogram-brightness and the raw RGB token.
develop-histogram-hint = Haz clic para cambiar entre colores y brillo
# { $stops } is the raw number of stops above white.
develop-histogram-hint-hdr = Haz clic para cambiar entre colores y brillo{ "\u000A" }A la derecha de la línea clara: luces más brillantes que el blanco, hasta { $stops ->
    [one] { $stops } paso
   *[other] { $stops } pasos
}
# { $kind } is a stable select key (shadows/highlights); { $percent } is the raw
# formatted percentage or dash.
develop-histogram-clipping = { $kind ->
    [shadows] Sombras
   *[highlights] Luces
} { $percent }
develop-histogram-clipping-shadows-hint = Sombras: parte de la foto con detalle perdido en al menos un canal de color
develop-histogram-clipping-highlights-hint = Luces: parte de la foto con detalle perdido en al menos un canal de color
develop-histogram-clipping-highlights-hdr-hint = Luces: parte de la foto más brillante de lo que esta pantalla puede mostrar

# AI noise removal. The raw fallback problem text goes only through
# technical-details in the localized wrapper.
develop-denoise-toggle = Reducción de ruido con AI
develop-denoise-toggle-hint = Para fotos tomadas con poca luz. Una red neuronal en este ordenador elimina el ruido y conserva los detalles. La foto no se envía a ninguna parte
develop-denoise-amount = Cantidad
# { $percent } is the raw formatted progress percentage.
develop-denoise-progress = Eliminando ruido… { $percent }%
develop-error-denoise = Error al eliminar el ruido: { $technical-details }
develop-status-denoise-fallback = Ruido eliminado sin la tarjeta gráfica, que es más lento ({ $technical-details })

# Dodge and burn choices. The stored layer names are raw persisted values and
# are never localized; only the choice labels are.
develop-dodge-burn-title = Sobreexponer y subexponer
# { $change } is a stable select key (dodge/burn), not display text.
develop-dodge-burn-change = { $change ->
    [dodge] Sobreexponer
   *[burn] Subexponer
}
develop-dodge-burn-dodge-hint = Aclara partes de la foto
develop-dodge-burn-burn-hint = Oscurece partes de la foto
develop-dodge-burn-change-label = Cambio
# { $tones } is a stable select key of the reacting brightness range.
develop-dodge-burn-tones = { $tones ->
    [all] Todos los tonos
    [shadows] Sombras
    [midtones] Tonos medios
   *[highlights] Luces
}
develop-dodge-burn-tones-hint = Qué partes reaccionan, según su brillo en la foto sin editar
develop-dodge-burn-hint = Pinta otra vez sobre un lugar para reforzarlo. Alt quita algo de eso.

# Color chart camera profiles. The editable default profile name and the made
# profile's name are raw persisted values and stay verbatim. Unknown chart
# diagnostics appear only as technical details.
develop-chart-new-profile = Nuevo perfil a partir de una carta de color…
develop-chart-new-profile-hint = Crea un perfil para tu cámara a partir de la foto de una carta de color de 24 muestras, como la Calibrite ColorChecker Passport Photo 2
develop-chart-not-found = No se encontró ninguna carta de color. Mueve las esquinas a sus muestras
develop-error-chart-search = Error al buscar una carta de color: { $technical-details }
develop-chart-title = Perfil a partir de una carta de color
develop-chart-searching = Buscando la carta…
# { $before } and { $after } are the raw formatted average color differences.
develop-chart-difference = Diferencia de color media en esta foto: { $before } sin y { $after } con el perfil
develop-chart-difference-hint = Medida en las 24 muestras con el balance de blancos corregido (CIEDE2000). Un valor de 1 apenas se nota
# { $best } is the raw formatted achievable difference.
develop-chart-cast-warning = ⚠ El balance de blancos de la cámara no se ajusta a esta luz. Si lo ajustas en la cámara y tomas las fotos otra vez, la diferencia puede ser de { $best }
# { $kind } is a stable select key of the chart problem, not display text. The
# four domain branches keep the exact warning messages; `other` is for
# unstructured errors and shows the raw diagnostic as technical details.
develop-chart-problem = { $kind ->
    [not-found] ⚠ La carta no está en este lugar. Mueve las esquinas a las de las 24 muestras de color
    [too-bright] ⚠ La muestra blanca es demasiado brillante para medirla. Haz la foto con menos exposición
    [too-dark] ⚠ La carta es demasiado oscura. Haz la foto con más exposición
    [unusable] ⚠ Ningún perfil se ajusta a estos colores. Haz la foto con luz uniforme y sin reflejos
   *[other] ⚠ { $technical-details }
}
develop-chart-move-corners = Mueve las esquinas a las de las 24 muestras de color
develop-chart-name = Nombre
develop-chart-set-wb = Ajustar el balance de blancos
develop-chart-set-wb-hint = Hace que las muestras grises se vean grises en esta foto
develop-chart-set-exposure = Ajustar la exposición
develop-chart-set-exposure-hint = Da a las muestras grises la luz que reflejan, 18% para el gris medio
develop-chart-make-profile = Crear perfil
develop-chart-find-again = Buscar de nuevo
# { $name } is the raw made-profile name.
develop-chart-profile-made = Perfil «{ $name }» creado. Puedes copiarlo a las demás fotos con esta luz
# { $kind } is a stable select key of the chart problem, not display text. The
# four domain branches keep "Failed to make the profile: <problem>" exactly;
# `other` shows the raw diagnostic as technical details. This is the status-bar
# operation error, distinct from the canvas warning develop-chart-problem.
develop-error-chart-profile = { $kind ->
    [not-found] Error al crear el perfil: La carta no está en este lugar. Mueve las esquinas a las de las 24 muestras de color
    [too-bright] Error al crear el perfil: La muestra blanca es demasiado brillante para medirla. Haz la foto con menos exposición
    [too-dark] Error al crear el perfil: La carta es demasiado oscura. Haz la foto con más exposición
    [unusable] Error al crear el perfil: Ningún perfil se ajusta a estos colores. Haz la foto con luz uniforme y sin reflejos
   *[other] Error al crear el perfil: { $technical-details }
}
# Raw fallback when a non-chart ServiceError has no shared structured mapping.
develop-error-chart-profile-fallback = Error al crear el perfil: { $technical-details }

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
    [standard] Estándar
    [neutral] Neutro
    [flat] Plano
    [linear] Lineal
    [embedded] De la foto
   *[file] { $name }
}
develop-profile-hint = { $profile ->
    [standard] Los colores y el contraste que se ajustan a la cámara
    [neutral] Menos contraste, con más detalles en las zonas oscuras y claras
    [flat] Poco contraste, como inicio para tus propias ediciones
    [linear] La luz tal como se midió, que se ve oscura
    [embedded] El perfil que guardó la cámara u otra aplicación
   *[file] Un perfil importado
}
# { $camera-kind } is "known" with the raw camera name in { $camera }, or "any".
develop-profile-imported-hint = { $camera-kind ->
    [known] Un perfil importado para { $camera }
   *[any] Un perfil importado para cualquier cámara
}

# Copy, paste, reset, and profile choice in the Develop toolbar and the Library
# edits menu. RAW is a technical token.
develop-copy-edits = Copiar ediciones
develop-copy-edits-hint = Copia los ajustes, el look y el perfil de cámara de esta foto. No sus capas, el recorte, la corrección de objetivo y las reparaciones
develop-paste-edits = Pegar ediciones
develop-paste-edits-hint = Usa los ajustes copiados para esta foto
develop-paste-edits-disabled-hint = Copia primero las ediciones de otra foto
develop-paste-edits-hint-selection = Usa las ediciones copiadas para todas las fotos seleccionadas
develop-paste-edits-disabled-hint-selection = Copia primero las ediciones de una foto
develop-paste-repairs = Pegar reparaciones
develop-use-preset-menu = Usar preajuste
develop-reset-edits = Restablecer ediciones…
develop-camera-profile-menu = Perfil de cámara
develop-camera-profile-disabled-hint = Solo las fotos RAW tienen perfil de cámara
# { $count } is the numeric number of copied settings.
develop-status-copied-settings = { $count ->
    [one] { $count } ajuste copiado
   *[other] { $count } ajustes copiados
}
develop-status-nothing-to-copy = Esta foto no tiene ajustes que copiar
develop-error-copy-edits = Error al copiar los ajustes: { $technical-details }
develop-status-nothing-to-paste = No hay nada que pegar. Copia primero las ediciones de una foto
develop-error-change-edits = Error al cambiar las ediciones: { $technical-details }
# { $count } is the numeric number of photos being checked.
develop-status-checking-profile = Comprobando el perfil de cámara de { $count ->
    [one] { $count } foto
   *[other] { $count } fotos
}…
develop-error-check-profile = Error al comprobar el perfil de cámara: { $technical-details }

# The result of a change of edits, mapped from the owned PendingOperation
# descriptor in edit_presets.rs. { $changed }, { $unfit }, and { $failed } are
# numeric arguments with their own plurals; { $unfit-kind } and { $failed-kind }
# are stable select keys ("zero"/"nonzero") that include or omit the complete
# clauses. { $settings } is the numeric number of pasted settings; { $name } is
# the raw camera-profile or preset name.
develop-status-pasted = { $settings ->
    [one] { $settings } ajuste pegado
   *[other] { $settings } ajustes pegados
} en { $changed ->
    [one] { $changed } foto
   *[other] { $changed } fotos
}{ $unfit-kind ->
    [zero] { "" }
   *[nonzero] { ". " }{ $unfit ->
        [one] { $unfit } foto no puede usar el perfil de cámara
       *[other] { $unfit } fotos no pueden usar el perfil de cámara
    }
}{ $failed-kind ->
    [zero] { "" }
   *[nonzero] { ". " }{ $failed ->
        [one] { $failed } foto falló
       *[other] { $failed } fotos fallaron
    }
}
develop-status-profile-used = Se usó el perfil de cámara «{ $name }» en { $changed ->
    [one] { $changed } foto
   *[other] { $changed } fotos
}{ $unfit-kind ->
    [zero] { "" }
   *[nonzero] { ". " }{ $unfit ->
        [one] { $unfit } foto no puede usar el perfil de cámara
       *[other] { $unfit } fotos no pueden usar el perfil de cámara
    }
}{ $failed-kind ->
    [zero] { "" }
   *[nonzero] { ". " }{ $failed ->
        [one] { $failed } foto falló
       *[other] { $failed } fotos fallaron
    }
}
develop-status-preset-used = Se usó «{ $name }» en { $changed ->
    [one] { $changed } foto
   *[other] { $changed } fotos
}{ $unfit-kind ->
    [zero] { "" }
   *[nonzero] { ". " }{ $unfit ->
        [one] { $unfit } foto no puede usar el perfil de cámara
       *[other] { $unfit } fotos no pueden usar el perfil de cámara
    }
}{ $failed-kind ->
    [zero] { "" }
   *[nonzero] { ". " }{ $failed ->
        [one] { $failed } foto falló
       *[other] { $failed } fotos fallaron
    }
}
develop-status-reset = { $changed ->
    [one] { $changed } foto restablecida
   *[other] { $changed } fotos restablecidas
}{ $unfit-kind ->
    [zero] { "" }
   *[nonzero] { ". " }{ $unfit ->
        [one] { $unfit } foto no puede usar el perfil de cámara
       *[other] { $unfit } fotos no pueden usar el perfil de cámara
    }
}{ $failed-kind ->
    [zero] { "" }
   *[nonzero] { ". " }{ $failed ->
        [one] { $failed } foto falló
       *[other] { $failed } fotos fallaron
    }
}
# When nothing changed, the operation does not appear. { $unfit-kind } chooses
# between the two bases; the failed clause follows either.
develop-status-nothing-changed = { $unfit-kind ->
    [zero] No cambió nada. Las fotos ya se ven así
   *[nonzero] No cambió nada. { $unfit ->
        [one] { $unfit } foto no puede usar el perfil de cámara
       *[other] { $unfit } fotos no pueden usar el perfil de cámara
    }
}{ $failed-kind ->
    [zero] { "" }
   *[nonzero] { ". " }{ $failed ->
        [one] { $failed } foto falló
       *[other] { $failed } fotos fallaron
    }
}

# The reset confirmation, with complete title, text, and accept messages.
# { $count } is the numeric number of photos to reset.
develop-reset-question = ¿Restablecer las ediciones de { $count ->
    [one] { $count } foto
   *[other] { $count } fotos
}?
develop-reset-text = Se quitan los ajustes, las capas, el recorte y las reparaciones. El historial de cada foto en Revelar conserva las ediciones anteriores.
develop-reset-accept = Restablecer ediciones

# The presets panel and its save and manage dialogs. DialogCancel is shared;
# the action labels are scoped to the Develop dialogs.
develop-presets-title = Preajustes
develop-save-as-preset = Guardar como preajuste…
develop-save-as-preset-hint = Guarda los ajustes y el look para otras fotos
develop-save-as-preset-disabled-hint = Esta foto no tiene ajustes que guardar
develop-rename-or-delete = Renombrar o eliminar…
develop-no-presets = No hay preajustes guardados
develop-save-preset-title = Guardar como preajuste
develop-preset-name-hint = Nombre
develop-preset-replace-warning = Esto reemplaza el preajuste con el mismo nombre
develop-action-save = Guardar
develop-action-replace = Reemplazar
develop-action-rename = Renombrar
develop-action-delete = Eliminar
develop-action-close = Cerrar
develop-action-import = Importar…
develop-action-export = Exportar…
develop-action-export-all = Exportar todo…
# { $name } is the raw preset name.
develop-status-preset-saved = Preajuste «{ $name }» guardado
# { $name } is the raw new preset name.
develop-status-preset-renamed = Preajuste renombrado a «{ $name }»
develop-status-preset-name-taken = Ya existe un preajuste con este nombre
develop-error-preset-rename = Error al renombrar el preajuste: { $technical-details }
# { $name } is the raw deleted preset name.
develop-status-preset-deleted = Preajuste «{ $name }» eliminado
develop-error-import-presets-save = Error al guardar los preajustes de importación: { $technical-details }
develop-error-presets-save = Error al guardar los preajustes: { $technical-details }
# A standalone count label beside a preset name in the manage list, formatted
# immediately for that widget, never embedded in a status sentence.
develop-setting-count = { $count ->
    [one] { $count } ajuste
   *[other] { $count } ajustes
}

# The shared manage list of preset_dialog.rs.
develop-manage-empty = No hay nada guardado
develop-rename-disabled-hint = Escribe un nombre que aún no esté usado

# Layer templates: the toolbar menu, the dialogs, the reports, and the
# mask-doubt signs. Template names and paths are raw values; raw name lists are
# joined only as raw list values when the status is rendered.
develop-add-layer-template-menu = Añadir plantilla de capas
develop-templates-menu = Plantillas
develop-templates-menu-hint = Usa las mismas capas en varias fotos
develop-no-templates = Aún no hay plantillas
develop-save-as-template = Guardar como plantilla…
develop-save-as-template-hint = Guarda las capas con sus máscaras para usarlas en otras fotos
develop-save-as-template-disabled-hint = Esta foto no tiene capas
develop-manage-templates = Gestionar plantillas…
# { $count } is the numeric number of layers the template adds.
develop-template-add-hint = Añadir { $count ->
    [one] { $count } capa
   *[other] { $count } capas
}
# A standalone count label beside a template name in the manage list, formatted
# immediately for that widget, never embedded in a status sentence.
develop-layer-count = { $count ->
    [one] { $count } capa
   *[other] { $count } capas
}
# { $doubt } is a stable select key of the mask doubt; the click instruction is
# part of the complete hint message, after the line break.
develop-mask-doubt-hint = { $doubt ->
    [painted] Esta máscara se pintó para otra foto. Comprueba si encaja
    [found-subject] Esto se buscó de nuevo en esta foto. Comprueba si es el área correcta
   *[missing-subject] No se encontró nada adecuado en esta foto, así que la capa está oculta. Elige su área y luego muestra la capa
}.{ "\u000A" }Haz clic para quitar este signo.
# { $added } and { $missing } are numeric; { $missing-kind } and { $check-kind }
# are stable select keys ("zero"/"nonzero") for the complete clauses.
develop-status-layers-added = { $added ->
    [one] { $added } capa añadida
   *[other] { $added } capas añadidas
}{ $missing-kind ->
    [zero] { "" }
   *[nonzero] { ". " }{ $missing ->
        [one] { $missing } capa sin área coincidente está oculta
       *[other] { $missing } capas sin área coincidente están ocultas
    }
}{ $check-kind ->
    [zero] { "" }
   *[nonzero] { ". " }Revisa las máscaras marcadas con ⚠
}
develop-layer-templates-title = Plantillas de capas
# { $name } is the raw template name.
develop-status-template-saved = Plantilla «{ $name }» guardada
# { $name } is the raw new template name.
develop-status-template-renamed = Plantilla renombrada a «{ $name }»
# { $name } is the raw deleted template name.
develop-status-template-deleted = Plantilla «{ $name }» eliminada
develop-status-no-layers-to-save = No hay capas que guardar
develop-error-template-save = Error al guardar la plantilla: { $technical-details }
develop-error-templates-save = Error al guardar las plantillas: { $technical-details }
develop-error-templates-import = Error al importar plantillas de capas: { $technical-details }
# { $count } is the numeric number of imported templates; { $path } is the raw
# path; { $renamed-kind } and { $mask-check-kind } are stable select keys;
# { $names } are the raw final template names, joined only at render.
develop-status-templates-imported = { $count ->
    [one] { $count } plantilla importada
   *[other] { $count } plantillas importadas
} de { $path }{ $renamed-kind ->
    [zero] { "" }
   *[nonzero] { ". " }Conflictos renombrados; nombres finales: { $names }
}{ $mask-check-kind ->
    [zero] { "" }
   *[nonzero] { ". " }Revisa las máscaras marcadas con ⚠ después de aplicarlas
}
develop-status-template-gone = Una plantilla ya no está guardada
# { $count } is the numeric number of exported templates; { $path } is raw.
develop-status-templates-exported = { $count ->
    [one] { $count } plantilla exportada
   *[other] { $count } plantillas exportadas
} a { $path }
develop-error-templates-export = Error al exportar plantillas de capas: { $technical-details }
# { $name } is the raw template name.
develop-status-adding-template = Añadiendo «{ $name }»…
# { $name } is the raw template name; { $count } is the numeric photo count.
develop-status-adding-template-to = Añadiendo «{ $name }» a { $count ->
    [one] { $count } foto
   *[other] { $count } fotos
}…
develop-error-add-layers = Error al añadir las capas: { $technical-details }
# { $changed }, { $check }, and { $failed } are numeric; { $check-kind } and
# { $failed-kind } are stable select keys ("zero"/"nonzero").
develop-status-templates-added = Capas añadidas a { $changed ->
    [one] { $changed } foto
   *[other] { $changed } fotos
}{ $check-kind ->
    [zero] { "" }
   *[nonzero] { ". " }Revisa las máscaras de { $check ->
        [one] { $check } foto
       *[other] { $check } fotos
    } en Revelar, marcadas con ⚠
}{ $failed-kind ->
    [zero] { "" }
   *[nonzero] { ". " }{ $failed ->
        [one] { $failed } foto falló
       *[other] { $failed } fotos fallaron
    }
}
# The app-supplied filter name of the native template file dialogs. The default
# filename payloads stay unchanged raw values.
develop-template-file-filter = Plantillas de capas
develop-save-template-title = Guardar capas como plantilla
develop-template-name-hint = Nombre, como Retrato
# { $count } is the raw numeric number of selected layers.
develop-template-only-selected = Solo las seleccionadas ({ $count })
# { $count } is the raw numeric number of all layers.
develop-template-whole-stack = Toda la pila ({ $count })
develop-template-masks-note = Las máscaras también se guardan. Los sujetos, las personas y el cielo se buscan de nuevo en cada foto.
develop-template-replace-warning = Esto reemplaza la plantilla con el mismo nombre

# The lens panel. Lens names, camera names, and diagnostics are raw values and
# stay verbatim. Unit suffixes (" mm", "f/…") and the numeric slider formats
# stay raw, like the other Develop units. The *-kind arguments are stable
# select keys, so each text is one complete message whose branches a
# translation can reword.
develop-lens-correct = Corregir el objetivo
develop-lens-correct-hint = Desactívalo para comparar. Los ajustes se conservan.
develop-lens-profile-title = Perfil
develop-lens-manual-title = Manual
develop-lens-reset = Restablecer
develop-lens-fringes-title = Flecos en los bordes claros
develop-lens-zoom-hint = Amplía al 100% para valorarlo.
develop-lens-applies-hint = Se aplica a toda la foto, antes de todas las capas.
# Slider labels shared by the manual group and the profile amounts.
develop-lens-distortion = Distorsión
develop-lens-corners = Esquinas
develop-lens-red-cyan = Rojo / Cian
develop-lens-blue-yellow = Azul / Amarillo
develop-lens-purple = Púrpura
develop-lens-green = Verde
develop-lens-use-profile = Usar perfil de objetivo
develop-lens-use-profile-hint = De Lensfun, de un perfil XML importado o de la propia foto
develop-lens-choose = Elegir objetivo…
# The hover text of the Import… button (develop-action-import).
develop-lens-import-hint = Importa perfiles de objetivo Lensfun XML o XML.GZ
develop-lens-source-database = Base de datos
develop-lens-source-database-hint = De Lensfun o de un perfil que hayas importado
develop-lens-source-embedded = De la foto
# Also the weak text below an embedded profile; same words, one message.
develop-lens-source-embedded-hint = Guardado en la foto por la cámara
# { $name } is the raw detected lens name.
develop-lens-found = Encontrado: { $name }
develop-lens-photo-contains-profile = La foto contiene un perfil.
# { $stored-kind } is "known" with the raw stored lens name in { $lens }, or
# "unknown" without one.
develop-lens-not-found = { $stored-kind ->
    [known] No encontrado con certeza: { $lens }
   *[unknown] La foto no contiene el nombre del objetivo.
}
develop-lens-finished-photo-hint = Muchas cámaras ya corrigen las fotos acabadas. Comprueba primero las líneas rectas.
develop-lens-search-hint = Busca, por ejemplo: 24-70 2.8
# { $source } is a stable select key ("imported"/"lensfun"); { $name } is the
# raw lens name, shown verbatim by both branches.
develop-lens-choice-name = { $source ->
    [imported] { $name } (importado)
   *[lensfun] { $name }
}
# { $found-kind } is a stable select key ("none"/"some"/"capped"); { $count }
# and { $shown } are numeric.
develop-lens-search-count = { $found-kind ->
    [none] Ningún objetivo encontrado
    [some] { $count } encontrados
   *[capped] { $shown } de { $count } mostrados
}
develop-lens-focal-length-hint = Distancia focal
develop-lens-aperture-hint = Apertura. Necesaria para corregir las esquinas oscuras
# { $profile-kind } is a stable select key ("embedded"/"database").
develop-lens-amount-missing-hint = { $profile-kind ->
    [embedded] La foto no contiene esto, o no en una forma conocida
   *[database] No medido para este objetivo
}
develop-lens-remove-fringes = Quitar franjas de color
develop-error-lens-correction = Esta corrección de objetivo no se puede usar: { $technical-details }
develop-status-lens-profile-unusable = Este perfil de objetivo no se puede usar con esta foto
develop-error-lens-profiles-import = Error al importar los perfiles de objetivo: { $technical-details }
# The app-supplied filter name of the native lens-profile file dialog.
develop-lens-file-filter = Perfiles XML de Lensfun
develop-status-lens-profile-already-imported = Este archivo de perfil de objetivo ya está importado
# The structured import report. { $added } and { $more } are numeric;
# { $renamed-shape } is a stable select key ("none"/"one"/"two"/"three"/
# "more") that selects how many raw old/new name pairs the message shows, so
# no renamed list is flattened into an English string. The string literals
# keep the exact spaces and punctuation of the previous status.
develop-status-lens-profiles-imported = { $added ->
    [one] { $added } entrada de perfil de objetivo importada
   *[other] { $added } entradas de perfil de objetivo importadas
}{ $renamed-shape ->
    [none] { "" }
    [one] { "; renombrado " }«{ $old-1 }» → «{ $new-1 }»
    [two] { "; renombrado " }«{ $old-1 }» → «{ $new-1 }», «{ $old-2 }» → «{ $new-2 }»
    [three] { "; renombrado " }«{ $old-1 }» → «{ $new-1 }», «{ $old-2 }» → «{ $new-2 }», «{ $old-3 }» → «{ $new-3 }»
   *[more] { "; renombrado " }«{ $old-1 }» → «{ $new-1 }», «{ $old-2 }» → «{ $new-2 }», «{ $old-3 }» → «{ $new-3 }», y { $more } más
}

# The look panel. Look and profile names, camera names, and diagnostics are
# raw values and stay verbatim. Camera-profile presentation reuses the shared
# develop-profile-* messages through develop::profile_text.
develop-look-profile-label = Perfil de cámara
develop-look-profile-label-hint = Cómo la luz medida por la cámara se convierte en colores
# The raw file diagnostic is identified as technical details.
develop-look-profile-not-used = ⚠ El perfil no se usa: { $technical-details }
# { $camera } is the raw camera name.
develop-look-default-for-camera = Usar para fotos nuevas de { $camera }
# { $group } is a stable select key ("color"/"film"/"cinema"/"black-white"/
# "imported") of the look group, never the translated label.
develop-look-group = { $group ->
    [color] Color
    [film] Película
    [cinema] Cine
    [black-white] B/N
   *[imported] Importado
}
develop-look-empty-hint = Importa tablas de color (.cube) para usarlas aquí.
# The hover text of the Import… button (develop-action-import).
develop-look-import-button-hint = Tablas de color (.cube) y perfiles de cámara (.dcp)
# { $name } is the raw look name; the raw file diagnostic is identified as
# technical details.
develop-look-not-used = ⚠ «{ $name }» no se usa: { $technical-details }
develop-look-amount = Cantidad
# The display name of the tile that stands for the photo without a look. The
# functional name of that synthetic look stays unchanged.
develop-look-none = Ninguno
# { $look-kind } is "none" or "some" with the raw look name in { $name }.
develop-look-section-title = { $look-kind ->
    [none] Looks
   *[some] Looks: { $name }
}
develop-look-remove-from-list = Quitar de la lista
# { $name } is the raw shown name of the imported file. This text came from a
# Rust line-continuation literal; the whitespace is byte-identical.
develop-look-remove-hint = Quita «{ $name }» de la lista. Las fotos que lo usan quedan igual, y puedes volver a importarlo
develop-error-look-previews = Error al mostrar los looks: { $technical-details }
develop-error-look-list-store = Error al guardar la lista de looks: { $technical-details }
develop-error-look-import = Error al importar el look: { $technical-details }
# The structured import status. { $kind } is a stable select key
# ("look"/"profile-camera"/"profile"); { $name } and { $camera } are raw
# values shown verbatim by the branches that use them.
develop-status-look-imported = { $kind ->
    [look] Look «{ $name }» importado
    [profile-camera] Perfil «{ $name }» importado para { $camera }
   *[profile] Perfil «{ $name }» importado
}
# The app-supplied filter name of the native look file dialog.
develop-look-file-filter = Looks y perfiles de cámara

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
develop-layers-add-menu = + Capa
develop-layers-add-question = ¿Qué área debe cambiar?
develop-layers-whole-photo = Foto completa
develop-layers-add-menu-hint = Añade una capa con todos los ajustes, para toda la foto o una parte de ella
develop-layers-action-group = Agrupar
develop-layers-action-duplicate = Duplicar
develop-layers-action-ungroup = Desagrupar
develop-layers-save-as-template = Guardar como plantilla…
# The toolbar button hints, combined with their shortcut by shortcut-hint.
develop-layers-group-hint = Agrupa las capas seleccionadas
develop-layers-duplicate-hint = Duplica las capas seleccionadas
develop-layers-delete-hint = Elimina las capas seleccionadas
develop-layers-select-first-hint = Selecciona primero una capa
develop-layers-nodes-toggle = Nodos
develop-layers-nodes-toggle-hint = Muestra las capas y las máscaras como nodos conectados, para mover máscaras entre capas
# Also the hover text of the background node in the node view.
develop-layers-background-hint = Ajusta toda la foto
# Also the plain hover text of the eye button in the node view.
develop-layers-show-hide = Mostrar u ocultar
# { $collapsed-kind } is a stable select key ("collapsed"/"expanded").
develop-layers-group-visibility-hint = { $collapsed-kind ->
    [collapsed] Muestra las capas de este grupo
   *[expanded] Oculta las capas de este grupo
}
develop-layers-color-tag-hint = Cambiar color
develop-layers-move-down-hint = Bajar
develop-layers-move-up-hint = Subir
# { $modifiers } is the raw formatted command modifier of the platform. The
# newline is byte-identical to the previous literal.
develop-layers-name-hint = Doble clic para renombrar, clic derecho para más.{ "\u000A" }{ $modifiers }+clic y Shift+clic seleccionan varias capas.
develop-layers-opacity = Opacidad
develop-layers-blend-mode = Modo de fusión
# { $count } is the numeric number of layers in the group.
develop-layers-group-count = Grupo con { $count ->
    [one] { $count } capa
   *[other] { $count } capas
}
develop-layers-add-for = Añadir una capa para

# The mask section, the mask shape settings, and the brush settings.
develop-layers-add-area-menu = + Área
develop-layers-add-area-hint = Añade un área a la máscara de esta capa
develop-layers-show-mask = Mostrar máscara
develop-layers-show-mask-hint = Colorea de rojo el área enmascarada. Las capas sin cambios siempre la muestran
develop-layers-whole-photo-mask-note = La capa cambia toda la foto.
develop-layers-edit-mask-hint = Editar esta máscara
develop-layers-remove-hint = Quitar
develop-layers-feather = Difuminado
develop-layers-edge-smoothness = Suavidad de borde
develop-layers-edge-smoothness-hint = Ignora el ruido y la textura fina en los rangos de brillo y color
develop-layers-density = Densidad
develop-layers-invert = Invertir
develop-layers-linear-gradient-note = Arrastra los controles en la foto. El efecto completo empieza en verde.
develop-layers-radial-gradient-note = Arrastra los controles en la foto: verde mueve, rojo cambia el tamaño, azul gira.
develop-layers-brush-paint = Pintar
develop-layers-brush-paint-hint = Añade a la máscara
develop-layers-brush-erase = Borrar
develop-layers-brush-erase-hint = Quita de la máscara (o mantén Alt mientras pintas)
develop-layers-brush-clear = Limpiar
develop-layers-darkest = Más oscuro
develop-layers-brightest = Más claro
# Also the smoothness slider of the color range in the area tools.
develop-layers-smoothness = Suavidad
# Also the pick label of the color range in the area tools.
develop-layers-pick-from-photo = Tomar de la foto
develop-layers-pick-luminance-hint = Haz clic en la foto para seleccionar el brillo de esa zona
# This text came from a Rust line-continuation literal; the whitespace is
# byte-identical to the previous text.
develop-layers-subject-note = Seleccionado por color. Si falta algo, dibuja otro recuadro con la herramienta Sujeto, o pinta con el pincel.
# Also the weak note of the people mask in the people tool.
develop-layers-sky-note = Si falta algo o sobra algo, añade un pincel.
develop-layers-brush-size = Tamaño
develop-layers-brush-hardness = Dureza
develop-layers-brush-strength = Intensidad
develop-layers-pen-pressure = Presión de la pluma
develop-layers-brush-note = Arrastra en la foto para pintar. [ y ] cambian el tamaño.

# The area tools: the color range and the canvas note of the active tool.
develop-areas-remove-color-hint = Haz clic para quitar
develop-areas-pick-color-hint = Haz clic en un color de la foto. Shift+clic añade otro color
develop-areas-tolerance = Tolerancia
# { $note } is a stable select key of the canvas note.
develop-canvas-note = { $note ->
    [camera-jpeg] JPEG de la cámara
    [before] Antes
    [guides] Dibuja líneas junto a bordes que deben ser verticales u horizontales
    [repair] Haz clic en una mancha o un ojo rojo, o pinta encima
    [brush-dodge] Pinta para aclararlo. Alt lo revierte
    [brush-burn] Pinta para oscurecerlo. Alt lo revierte
    [brush] Pinta. Alt borra
    [linear] Arrastra desde el efecto completo hasta donde termina
    [radial] Arrastra del centro al borde
    [luminance] Haz clic en el brillo para seleccionarlo
    [range-color] Haz clic en el color para seleccionarlo. Shift+clic añade otro color
    [hue] Haz clic en un color, o elígelo en la rueda de color
    [subject] Arrastra un recuadro alrededor de todo el sujeto
    [mixer-color] Haz clic en el color que quieras cambiar
    [grey] Haz clic en algo que deba ser gris
   *[color-chart] Mueve las esquinas a las de las 24 muestras de color
}

# The people tool and the retouch menu. The part and retouch names that are
# stored as layer names stay raw through parts_name and Retouch::name; these
# selects are the display mapping with stable keys.
# { $part } is a stable select key of a person part.
develop-person-part-name = { $part ->
    [person] Persona completa
    [head] Cabeza
    [hair] Cabello
    [clothes] Ropa
    [face-skin] Piel de la cara
    [body-skin] Piel del cuerpo
    [eyes] Ojos
    [irises] Iris
    [eyebrows] Cejas
    [lips] Labios
   *[teeth] Dientes
}
# { $part } is a stable select key of a person part.
develop-person-part-hint = { $part ->
    [person] Con ropa y lo que lleve
    [head] Cabello, cara, sombreros y gafas, sin el cuello
    [hair] También barbas, si son largas
    [clothes] Todo lo que lleve puesto
    [face-skin] Sin ojos, cejas ni boca, por ejemplo para suavizarla
    [body-skin] Cuello, brazos, manos y piernas
    [eyes] Todo lo que hay entre los párpados de ambos ojos
    [irises] La parte de color de ambos ojos, con las pupilas
    [eyebrows] Las dos cejas
    [lips] Sin el interior de la boca
   *[teeth] El interior de una boca abierta
}
# Also the "People" menu button of the layers panel.
develop-people-name = Personas
develop-people-retouch-label = Retoque
develop-people-remove-blemishes = Quitar imperfecciones
develop-people-remove-blemishes-hint = Repara granos y manchas pequeñas en las caras. Después puedes cambiar cada reparación
develop-people-remove-red-eyes = Quitar ojos rojos
develop-people-remove-red-eyes-hint = Oscurece las pupilas que el flash puso rojas
# { $retouch } is a stable select key. The English branches are
# byte-identical to Retouch::name, which stays the stored layer name.
develop-retouch-name = { $retouch ->
    [smooth-skin] Suavizar piel
    [brighten-eyes] Iluminar ojos
   *[whiten-teeth] Blanquear dientes
}
# { $retouch } is a stable select key, shared with develop-retouch-name. The
# smooth-skin text came from a Rust line-continuation literal; the whitespace
# is byte-identical.
develop-retouch-hint = { $retouch ->
    [smooth-skin] Añade una capa que hace la piel más uniforme y conserva los poros. Cámbiala en la pestaña Detalle
    [brighten-eyes] Añade una capa que hace que todos los ojos se vean más brillantes y claros
   *[whiten-teeth] Añade una capa que hace los dientes más blancos y menos amarillos
}
develop-people-choose = Elegir personas…
develop-people-choose-hint = Vuelve a buscar las personas de esta foto para seleccionar solo algunas
develop-people-everyone = Todos
develop-people-everyone-hint = Selecciona estas partes de todas las personas
develop-people-person-hint = Selecciona solo esta persona. Haz clic en otras para añadirlas
# { $number } is the numeric 1-based index of the portrait.
develop-people-person-number = Persona { $number }

# The node view. The window title is display-only; the window keeps the
# stable identity salt "Nodes" in node_view.rs.
develop-nodes-title = Nodos
develop-nodes-photo = Foto
develop-nodes-look = Look
develop-nodes-result = Resultado
develop-nodes-mask = Máscara
develop-nodes-drag-layer-hint = Arástrala sobre otra capa para cambiar el orden
develop-nodes-drag-mask-hint = Arástrala sobre otra capa para usarla allí. Si esta tiene máscara, se intercambian
# The node summary wrappers take each part as a complete message or raw value
# in a named argument, so translations reorder the parts instead of
# assembling fragments; a single part needs no wrapper.
develop-nodes-summary-two = { $first } · { $second }
develop-nodes-summary-three = { $first } · { $second } · { $third }
# { $count } is the numeric number of layers in the group.
develop-nodes-layer-count = { $count ->
    [one] { $count } capa
   *[other] { $count } capas
}
develop-nodes-mask-empty = Vacía
# { $shape } is the display name of the first mask component, formatted as a
# complete message; { $count } is the numeric number of the other ones.
develop-nodes-mask-summary = { $shape } + { $count }

# Shared selects of the layers and mask UI. The English branches are
# byte-identical to the previous Debug and literal texts.
# { $mode } is a stable select key of a blend mode.
develop-blend-mode-name = { $mode ->
    [normal] Normal
    [multiply] Multiplicar
    [screen] Trama
    [overlay] Superponer
    [soft-light] Luz suave
    [hard-light] Luz intensa
    [color] Color
    [luminosity] Luminosidad
    [hue] Tono
    [saturation] Saturación
    [difference] Diferencia
    [lighter-color] Color más claro
   *[darker-color] Color más oscuro
}
# { $combine } is a stable select key of a mask combine mode.
develop-mask-combine-name = { $combine ->
    [add] Añadir
    [subtract] Restar
   *[intersect] Intersectar
}
# { $shape } is a stable select key of a mask shape or area tool; { $parts }
# is the display name of the people parts, formatted as a complete message
# and used only by the people branch. The English branches are byte-identical
# to shape_name, which stays the stored functional name.
develop-mask-shape-name = { $shape ->
    [linear-gradient] Degradado lineal
    [radial-gradient] Degradado radial
    [brightness-range] Rango de brillo
    [color-range] Rango de color
    [color-wheel] Rueda de color
    [brush] Pincel
    [subject] Sujeto
    [people] { $parts }
    [sky] Cielo
    [ai-subject] Sujeto IA
   *[ai-sky] Cielo IA
}

# Statuses of the layers, areas, people, and nodes. Counts are numeric
# arguments with plurals or stable select keys; names are raw values.
# { $count } is the numeric number of deleted layers.
develop-status-layers-deleted = { $count ->
    [one] { $count } capa eliminada
   *[other] { $count } capas eliminadas
}
# { $count } is the numeric number of duplicated layers.
develop-status-layers-duplicated = { $count ->
    [one] { $count } capa duplicada
   *[other] { $count } capas duplicadas
}
# { $count } is the numeric number of grouped layers.
develop-status-layers-grouped = { $count ->
    [one] { $count } capa agrupada
   *[other] { $count } capas agrupadas
}
develop-status-group-dissolved = Grupo disuelto
# { $name } is the raw name of the added layer.
develop-status-layer-added = Capa añadida: { $name }
develop-status-looking-for-subject = Buscando el sujeto…
develop-status-subject-selected = Sujeto seleccionado. Mejóralo con más recuadros o con el pincel
develop-status-looking-for-sky = Buscando el cielo…
develop-status-sky-selected = Cielo seleccionado. Mejóralo con el pincel
# Also the label while the people mask searches in the people tool.
develop-status-looking-for-people = Buscando personas…
# { $found-kind } is a stable select key ("none"/"one"/"many"); { $count } is
# the numeric number of faces and is used only by the many branch.
develop-status-faces-found = { $found-kind ->
    [none] No se encontraron caras
    [one] Una cara encontrada
   *[many] { $count } caras encontradas
}
develop-status-no-face-found = No se encontró ninguna cara. Comprueba que esté seleccionado lo correcto
# { $name } is the raw stored name of the selected parts.
develop-status-parts-selected = Seleccionado: { $name }. Elige más partes a la derecha
# { $moved-kind } is a stable select key ("exchanged"/"moved").
develop-status-mask-moved = { $moved-kind ->
    [exchanged] Se intercambiaron las máscaras de ambas capas
   *[moved] Se movió la máscara a la otra capa
}

# Errors of the layers, areas, people, and nodes. Structured service and task
# errors map at the app boundary; unmapped diagnostics stay raw technical
# details after the colon, byte-identical to the old contexts.
develop-error-layers-delete = Error al eliminar las capas: { $technical-details }
develop-error-layers-duplicate = Error al duplicar las capas: { $technical-details }
develop-error-layers-toggle = Error al mostrar u ocultar las capas: { $technical-details }
develop-error-layers-group = Error al agrupar las capas: { $technical-details }
develop-error-layers-ungroup = Error al desagrupar las capas: { $technical-details }
# Shared by the layers panel and the node view.
develop-error-layer-toggle = Error al mostrar u ocultar la capa: { $technical-details }
# Shared by the layers panel and the node view.
develop-error-layer-move = Error al mover la capa: { $technical-details }
develop-error-layer-color-tag = Error al cambiar la etiqueta de color: { $technical-details }
develop-error-layer-thumbnail = Error al generar la miniatura de la capa: { $technical-details }
develop-error-layer-rename = Error al renombrar la capa: { $technical-details }
develop-error-layer-opacity = Error al establecer la opacidad: { $technical-details }
develop-error-layer-blend-mode = Error al establecer el modo de fusión: { $technical-details }
develop-error-layer-adjustments = Error al cambiar los ajustes: { $technical-details }
develop-error-mask-combine = Error al establecer el modo de combinación: { $technical-details }
develop-error-mask-remove = Error al quitar la máscara: { $technical-details }
develop-error-mask-feather = Error al establecer el difuminado: { $technical-details }
develop-error-mask-edge-smoothness = Error al establecer la suavidad de borde: { $technical-details }
develop-error-mask-density = Error al establecer la densidad: { $technical-details }
develop-error-mask-invert = Error al invertir la máscara: { $technical-details }
# Shared by the layers panel, the area tools, and the people tool.
develop-error-mask-change = Error al cambiar la máscara: { $technical-details }
develop-error-mask-clear-strokes = Error al borrar los trazos: { $technical-details }
develop-error-mask-add = Error al añadir la máscara: { $technical-details }
develop-error-layer-add = Error al añadir la capa: { $technical-details }
develop-error-range-color-pick = Error al tomar el color del rango: { $technical-details }
# Shared by the area tools and the people tool.
develop-error-nothing-selected = Nada seleccionado: { $technical-details }
develop-error-nothing-changed = Nada modificado: { $technical-details }
develop-error-mask-move = Error al mover la máscara: { $technical-details }

# The crop tool. Fixed ratio names are raw numeric readouts in Rust
# ("{long} : {short}"), so only the worded ones are catalog messages.
develop-crop-ratio-label = Proporción
develop-crop-ratio-free = Libre
develop-crop-ratio-original = Original
develop-crop-swap = Intercambiar
develop-crop-swap-hint = Intercambia ancho y alto
develop-crop-straighten = Enderezar
develop-crop-perspective-vertical = Vertical
develop-crop-perspective-horizontal = Horizontal
# The turn buttons keep their icons in the catalog message, so Rust does not
# assemble the icon and the word from fragments.
develop-crop-turn-left = ⟲ Izquierda
develop-crop-turn-left-hint = Gira 90° en sentido antihorario
develop-crop-turn-right = ⟳ Derecha
develop-crop-turn-right-hint = Gira 90° en sentido horario
develop-crop-flip = Voltear
develop-crop-flip-hint = Intercambia izquierda y derecha
develop-crop-reset = Restablecer
develop-crop-reset-hint = Muestra la foto completa tal como se tomó
# Shared by the crop and the repair tool.
develop-done = Listo
develop-crop-done-hint = Cierra la herramienta de recorte (Enter)
develop-crop-straighten-by-lines = Enderezar por líneas
# { $upright } is a stable select key ("level"/"vertical"/"full"). The hints
# are complete messages: the previous ", by lines that are found in it" suffix
# is part of each branch, not assembled in Rust.
develop-crop-upright-name = { $upright ->
    [level] Nivel
    [vertical] Vertical
   *[full] Completo
}
develop-crop-upright-hint = { $upright ->
    [level] Solo gira la foto, según las líneas que encuentre en ella
    [vertical] Haz paralelas las paredes y otras líneas verticales, según las líneas que encuentre en ella
   *[full] Haz paralelas las líneas verticales y horizontales, según las líneas que encuentre en ella
}
develop-crop-draw-lines = Dibujar líneas
# The previous Rust line-continuation literal is byte-identical here.
develop-crop-draw-lines-hint = Dibuja junto a bordes que deben ser verticales u horizontales. Una línea gira la foto. Dos del mismo tipo también corrigen la perspectiva
develop-crop-remove-lines = Quitar líneas
develop-crop-remove-lines-hint = La foto queda como está
develop-status-crop-line-too-strong = Esta línea requeriría una corrección demasiado fuerte
develop-status-looking-for-lines = Buscando líneas…
develop-status-photo-straightened = Foto enderezada

# The repair tool.
develop-error-repairs-place = Error al colocar las reparaciones: { $technical-details }
develop-error-repair-move = Error al mover la reparación: { $technical-details }
develop-error-repair-source-move = Error al mover la fuente: { $technical-details }
develop-error-nothing-repaired = Nada reparado: { $technical-details }
develop-error-repair-delete = Error al eliminar la reparación: { $technical-details }
develop-status-repair-deleted = Reparación eliminada
develop-error-repair-change = Error al cambiar la reparación: { $technical-details }
# { $number } is the raw 1-based index of the selected repair, { $count } the
# raw total number of repairs.
develop-repair-selected = Reparación { $number } de { $count }
develop-repair-new = Nuevas reparaciones
# { $kind } is a stable select key ("heal"/"clone"/"red-eye").
develop-repair-kind-name = { $kind ->
    [heal] Curar
    [clone] Clonar
   *[red-eye] Ojos rojos
}
develop-repair-kind-hint = { $kind ->
    [heal] Usa la estructura de otra zona, con el color y el brillo de alrededor de la mancha
    [clone] Copia otra zona tal cual
   *[red-eye] Oscurece una pupila roja. Todo lo demás del círculo se mantiene
}
develop-repair-size = Tamaño
develop-repair-softness = Suavidad
develop-repair-other-source = Otra fuente
develop-repair-other-source-hint = Usa otra parte de la foto. También puedes arrastrar el círculo blanco
# Combined with its shortcut by shortcut-hint, like the toolbar hints.
develop-repair-delete-hint = Elimina esta reparación
develop-repair-delete-all = Eliminar todas
develop-error-repairs-delete = Error al eliminar las reparaciones: { $technical-details }
# { $count } is the raw number of deleted repairs. The previous English used
# the plural for every count, also for one; that output stays byte-identical.
develop-status-repairs-deleted = Eliminadas { $count } reparaciones
develop-repair-note = Las reparaciones cambian la foto debajo de todas las capas y los ajustes.

# The repair search.
develop-repair-search-dust = Polvo
develop-repair-search-sensitivity = Sensibilidad
develop-repair-search-dust-hint = Repara manchas oscuras pequeñas en zonas lisas, por ejemplo en el cielo
develop-repair-search-find-dust = Buscar polvo
develop-repair-search-skin = Piel
# The previous Rust line-continuation literal is byte-identical here.
develop-repair-search-blemishes-hint = Repara granos y manchas pequeñas en las caras. Los lunares oscuros se conservan. Haz clic en un círculo para cambiar o eliminar una reparación
develop-repair-search-find-blemishes = Buscar imperfecciones
develop-repair-search-eyes = Ojos
develop-repair-search-red-eyes-hint = Oscurece las pupilas que el flash puso rojas. Para corregir uno a mano, elige «Ojos rojos» arriba y haz clic en él
develop-repair-search-find-red-eyes = Buscar ojos rojos
develop-repair-search-all = Todas las reparaciones
develop-repair-search-copy = Copiar
develop-repair-search-copy-hint = Para otras fotos con el mismo polvo. Para pegar en varias fotos, selecciónalas en la Biblioteca y haz clic derecho en una de ellas
develop-repair-search-paste = Pegar
develop-repair-search-paste-hint = Repara en esta foto los mismos puntos del sensor de la cámara
develop-status-looking-for-dust = Buscando polvo…
develop-status-looking-for-blemishes = Buscando imperfecciones…
develop-status-looking-for-red-eyes = Buscando ojos rojos…
develop-status-pasting-repairs = Pegando reparaciones…
develop-status-no-repairs-to-copy = Nada que copiar. Los ojos rojos están en otro lugar en otras fotos
# { $count } is the raw number of copied repairs.
develop-status-repairs-copied = { $count ->
    [one] { $count } reparación copiada
   *[other] { $count } reparaciones copiadas
}
develop-error-repairs-find = Error al buscar reparaciones: { $technical-details }
# The search results are complete messages with raw numeric arguments, so a
# cached status renders again in another catalog. { $outside } is the raw
# number of found repairs without a source; the previous English used no noun
# for it, and that stays byte-identical.
develop-status-no-red-eyes-found = No se encontraron ojos rojos
develop-status-no-red-eyes-found-with-outside = No se encontraron ojos rojos. { $outside } no encajaron en esta foto
develop-status-nothing-new-to-repair = Nada nuevo que reparar
develop-status-nothing-new-to-repair-with-outside = Nada nuevo que reparar. { $outside } no encajaron en esta foto
develop-status-repairs-added = { $count ->
    [one] { $count } reparación añadida
   *[other] { $count } reparaciones añadidas
}
develop-status-repairs-added-with-outside = { $count ->
    [one] { $count } reparación añadida. { $outside } no encajaron en esta foto
   *[other] { $count } reparaciones añadidas. { $outside } no encajaron en esta foto
}
# { $count } is the raw number of photos to repair.
develop-status-repairing-photos = { $count ->
    [one] Reparando { $count } foto…
   *[other] Reparando { $count } fotos…
}
# Shared by pasting into the open photo and into library photos.
develop-error-repairs-paste = Error al pegar las reparaciones: { $technical-details }
# The copy report for library photos. { $changed } is the raw number of
# changed photos, { $outside } of repairs without a source, { $failed } of
# failed photos. Each combination is a complete message; the previous English
# assembled them from fragments.
develop-status-repairs-pasted = { $changed ->
    [one] { $changed } foto reparada
   *[other] { $changed } fotos reparadas
}
develop-status-repairs-pasted-with-outside = { $changed ->
    [one] { $changed } foto reparada
   *[other] { $changed } fotos reparadas
}. { $outside ->
    [one] { $outside } reparación
   *[other] { $outside } reparaciones
} fuera de esta foto
develop-status-repairs-pasted-with-failed = { $changed ->
    [one] { $changed } foto reparada
   *[other] { $changed } fotos reparadas
}. { $failed ->
    [one] { $failed } foto
   *[other] { $failed } fotos
} con errores
develop-status-repairs-pasted-with-outside-and-failed = { $changed ->
    [one] { $changed } foto reparada
   *[other] { $changed } fotos reparadas
}. { $outside ->
    [one] { $outside } reparación
   *[other] { $outside } reparaciones
} fuera de esta foto. { $failed ->
    [one] { $failed } foto
   *[other] { $failed } fotos
} con errores

# The canvas and its zoom. { $kind } is a stable select key ("fit"/"scale");
# { $percent } is the raw numeric readout, formatted in Rust ("{:.0}") so it
# stays byte-identical; the catalog supplies the wording around it.
develop-canvas-zoom = { $kind ->
    [fit] Ajustar { $percent }%
   *[scale] { $percent }%
}
develop-canvas-zoom-in-hint = Acercar (rueda de desplazamiento)
develop-canvas-fit-hint = Ajustar a la ventana (doble clic en la foto)
develop-canvas-zoom-out-hint = Alejar (rueda de desplazamiento)
# The empty canvas reuses develop-no-photo-open for its label.
develop-canvas-choose-in-library = Elige una en la biblioteca

# The focus mode. { $name } is the raw stored filename of the shown photo.
# The separator and wording come from the catalog, not from Rust fragments.
develop-focus-opening = { $name }  ·  Abriendo…
# { $zoom } is the complete zoom message, formatted as a named argument.
develop-focus-zoom = { $name }  ·  { $zoom }
develop-focus-before = Antes
develop-focus-before-hint = Muestra la foto sin ediciones
develop-focus-compare-hint = Sin editar a la izquierda, editada a la derecha
# Combined with its shortcut by shortcut-hint, like the toolbar hints.
develop-focus-show-panels = Muestra los paneles de nuevo
# { $hint } is the complete shortcut hint, formatted as a named argument; the
# previous Rust concatenation appended " or Esc" to it.
develop-focus-exit = Salir
develop-focus-exit-hint = { $hint } o Esc

# The focus points.
develop-focus-points-name = Puntos de enfoque
develop-focus-points-hint = Muestra dónde enfocó la cámara
develop-focus-points-unavailable = La cámara no guardó puntos de enfoque en esta foto

# The camera JPEG.
develop-camera-jpeg-name = JPEG de la cámara
develop-camera-jpeg-hint = Muestra el JPEG que hizo la cámara, sin tus ediciones
develop-camera-jpeg-opening = Abriendo el JPEG…
develop-error-camera-jpeg-cannot-show = El JPEG no se puede mostrar: { $technical-details }
develop-error-camera-jpeg-show = Error al mostrar el JPEG: { $technical-details }

# The loupe. The "100%" corner label is a pure numeric readout and stays raw.
develop-loupe-hint = Arrastra para ver otra parte, o haz clic en la foto
develop-error-loupe-update = Error al actualizar la vista al 100%: { $technical-details }

# The filmstrip. All counts and dimensions are raw numbers.
develop-filmstrip-empty = La biblioteca no muestra fotos
# { $position } is the raw 1-based position, { $count } the raw number of photos.
develop-filmstrip-position = { $position } de { $count }
# { $name } is the raw filename, { $variant } the raw copy number.
develop-filmstrip-variant = { $name }, copia { $variant }
# { $cropped } is a stable select key ("cropped"/"neutral"); { $width } and
# { $height } are the raw pixel dimensions.
develop-filmstrip-size = { $cropped ->
    [cropped] { $width } × { $height }, recortada
   *[neutral] { $width } × { $height }
}

# The Develop tool bar. { $tool } is a stable select key of the button name.
# Names with their own messages reuse them: People (develop-people-name),
# Before (develop-focus-before), Compare (library-compare), Undo and Redo
# (library-undo, library-redo).
develop-tool-name = { $tool ->
    [cursor] Cursor
    [repair] Reparación
    [gray] Gris
    [brush] Pincel
    [linear] Lineal
    [radial] Radial
    [brightness] Brillo
    [color] Color
    [wheel] Rueda
    [subject] Sujeto
    [dodge] Sobreexponer
    [sky] Cielo
   *[filmstrip] Tira de película
}
# Plain help messages, combined with their shortcut by shortcut-hint.
develop-tool-cursor-help = Selecciona capas y arrastra los controles de las máscaras
develop-tool-repair-help = Quita polvo, imperfecciones y líneas finas
develop-tool-grey-help = Haz clic en algo que deba ser gris neutro para ajustar el balance de blancos
develop-tool-dodge-help = Sobreexponer y subexponer: pinta zonas de la foto más claras u oscuras, poco a poco
develop-tool-compare-hint = Vista dividida: sin editar a la izquierda, editada a la derecha. Arrastra el separador
develop-tool-filmstrip-hint = Muestra abajo las fotos de la biblioteca
develop-tool-export-hint = Añade la foto abierta a la cola de exportación
develop-tool-export-name = Exportar
develop-tool-mask-name = Máscara
develop-tool-people-select-label = Seleccionar
# Help messages with the mask suffix. { $command } is the raw formatted COMMAND
# modifier; { $shortcut } is the raw formatted key of the action. The bound and
# unbound variants are separate complete messages, so no prelocalized fragment
# is passed into another sentence. The line break after the first line is part
# of the message, byte-identical to the previous Rust "\n".
develop-tool-brush-help = Pinta el área que cambia una capa ({ $shortcut }).
    Añade a la máscara de la capa seleccionada. Si se selecciona el fondo, crea una capa ({ $command }+Z la quita).
develop-tool-brush-help-no-shortcut = Pinta el área que cambia una capa.
    Añade a la máscara de la capa seleccionada. Si se selecciona el fondo, crea una capa ({ $command }+Z la quita).
develop-tool-linear-help = Arrastra en la foto para crear un degradado de un lado a otro.
    Añade a la máscara de la capa seleccionada. Si se selecciona el fondo, crea una capa ({ $command }+Z la quita).
develop-tool-radial-help = Arrastra en la foto para crear un degradado circular.
    Añade a la máscara de la capa seleccionada. Si se selecciona el fondo, crea una capa ({ $command }+Z la quita).
develop-tool-brightness-help = Haz clic en la foto para seleccionar todo lo que tenga ese brillo.
    Añade a la máscara de la capa seleccionada. Si se selecciona el fondo, crea una capa ({ $command }+Z la quita).
develop-tool-color-help = Haz clic en la foto para seleccionar todo lo que tenga ese color.
    Añade a la máscara de la capa seleccionada. Si se selecciona el fondo, crea una capa ({ $command }+Z la quita).
develop-tool-wheel-help = Selecciona un rango de colores en una rueda de color.
    Añade a la máscara de la capa seleccionada. Si se selecciona el fondo, crea una capa ({ $command }+Z la quita).
develop-tool-subject-help = Dibuja un recuadro alrededor de algo para seleccionarlo.
    Añade a la máscara de la capa seleccionada. Si se selecciona el fondo, crea una capa ({ $command }+Z la quita).
develop-tool-sky-help = Selecciona el cielo, sin sus reflejos.
    Añade a la máscara de la capa seleccionada. Si se selecciona el fondo, crea una capa ({ $command }+Z la quita).
develop-tool-people-help = Retoca personas o selecciona su cabello, piel, ojos u otras partes.
    La selección añade a la máscara de la capa seleccionada. Si se selecciona el fondo, crea una capa ({ $command }+Z la quita).
develop-tool-mask-help = Colorea de rojo la máscara de la capa seleccionada ({ $shortcut }).
    Las capas sin cambios siempre la muestran.
develop-tool-mask-help-no-shortcut = Colorea de rojo la máscara de la capa seleccionada.
    Las capas sin cambios siempre la muestran.

# Print module. Product names, printer names, paper and photo size names,
# units, and symbolic glyphs are not translated.
print-no-photos = Selecciona fotos en la Biblioteca o abre una en Revelar para imprimir.
print-photos-not-loaded = No se pudieron cargar las fotos seleccionadas.
print-photos-to-print = Fotos para imprimir:
print-photo-number = Foto { $number }
print-save-as-pdf = Guardar como PDF…
print-print = Imprimir
print-presets-title = Preajustes
print-my-presets = Mis preajustes
print-save-as-preset = Guardar como preajuste…
print-save-as-preset-hint = Guarda los ajustes actuales para volver a usarlos
# { $name } is the raw preset name.
status-print-preset-deleted = Se eliminó el preajuste de impresión «{ $name }»
error-print-presets-save = Error al guardar los preajustes: { $technical-details }
status-print-preset-saved = Se guardó el preajuste de impresión «{ $name }»
print-preset-new-name = Nuevo nombre de «{ $name }»
print-preset-name-label = Nombre del preajuste
print-preset-name-taken = Otro preajuste ya tiene este nombre
status-print-preset-renamed = Se renombró el preajuste de impresión a «{ $name }»
print-printer = Impresora
print-no-printers = No se encontraron impresoras. Guarda como PDF en su lugar.
print-choose-printer = Elige una impresora
print-printer-default = { $name } (predeterminada)
print-copies = Copias:
print-layout = Diseño
print-template = Plantilla
print-layout-template = { $template ->
    [single-image] Imagen individual
    [contact-sheet] Hoja de contactos
   *[picture-package] Paquete de imágenes
}
print-rotate-to-fit = Rotar para ajustar
print-alignment = Alineación
print-alignment-value = { $alignment ->
   *[center] Centro
    [top-left] Superior izquierda
}
# Widget prefixes keep their trailing space inside a string literal.
print-rows-prefix = { "Filas: " }
print-columns-prefix = { "Columnas: " }
print-spacing-prefix = { "Espaciado: " }
print-cells = Celdas:
print-cell-size = { $width }×{ $height } mm
print-add-cell = + Añadir celda
print-page = Página
print-paper = Papel
print-paper-custom = Personalizado
print-orientation = Orientación
print-orientation-value = { $orientation ->
   *[portrait] Vertical
    [landscape] Horizontal
}
print-margins = Márgenes (mm):
print-margin-side = { $side ->
    [top] { "T " }
    [right] { "R " }
    [bottom] { "B " }
   *[left] { "L " }
}
print-output = Salida
print-dpi-prefix = { "DPI: " }
print-sharpening = Enfoque
print-sharpening-value = { $preset ->
    [none] Ninguno
    [print-glossy] Impresión brillante
    [print-matte] Impresión mate
   *[screen] Pantalla
}
print-sharpening-amount = Cantidad
print-nothing-to-preview = No hay nada que previsualizar.
print-page-of = Página { $current } de { $total }
print-guides = Guías
print-choose-printer-first = Elige primero una impresora.
print-printer-gone = La impresora ya no está. Elige otra.
print-file-filter-pdf = PDF
print-preset-changed-label = { "* " }{ $name }
print-preset-update = Actualizar con los ajustes actuales
print-preset-rename-menu = Renombrar…
print-preset-changed-hint = Los ajustes cambiaron desde entonces. Haz clic para volver a usar el preajuste.
print-preset-apply-hint = Haz clic para aplicar este preajuste

# Export module. Format and color space names, paths, and units are not translated.
export-format-dng = DNG (copia del original)
export-format-unknown = Desconocido
export-overwrite-policy = { $policy ->
   *[ask] Preguntar
    [rename] Renombrar
    [skip] Omitir
    [overwrite] Sobrescribir
}
export-status-wait-finished = Espera a que termine la exportación actual, o deténla
export-status-dropped = { $count ->
    [one] { $count } foto de antes, aún sin archivo: ya no está en cola
   *[other] { $count } fotos de antes, aún sin archivo: ya no están en cola
}
export-status-preset-missing = El preajuste de exportación «{ $name }» del proyecto ya no existe
# { $filename } is raw. { $copy-kind } is zero or nonzero and gates the raw
# { $copy } variant number. { $project-kind } is same or different.
export-status-queued = { $filename }{ $copy-kind ->
    [zero] { "" }
   *[nonzero] , copia { $copy }
} añadido a la cola de exportación: { $count ->
    [one] { $count } foto
   *[other] { $count } fotos
}{ $project-kind ->
    [same] { "" }
    [folder] . El proyecto de la primera foto decide la carpeta y la marca de agua
   *[different] . El proyecto de la primera foto decide la marca de agua
}
export-status-queued-already = { $filename }{ $copy-kind ->
    [zero] { "" }
   *[nonzero] , copia { $copy }
} ya está en la cola de exportación
export-status-left-over = { $count ->
    [one] { $count } foto pendiente de la última exportación. Vacía la cola para exportar otras
   *[other] { $count } fotos pendientes de la última exportación. Vacía la cola para exportar otras
}
export-queue-header = { $count ->
    [one] { $count } foto en cola
   *[other] { $count } fotos en cola
}
export-queue-clear = Vaciar
export-queue-empty = No hay fotos en cola. Elige Exportar en Revelar o en la Biblioteca.
export-queue-remove-hint = Quitar de la cola. La foto permanece en la biblioteca
export-queue-photo-label-copy = { $filename }, copia { $number }
export-action-publish = Publicar…
export-action-export-and-publish = Exportar y publicar…
export-action-publish-hint = Primero pregunta por la galería y lo que los visitantes pueden hacer
export-action-not-ready-hint = Pon fotos en cola y elige primero dónde guardarlas
export-action-export = Exportar
export-action-export-hint = Exporta las fotos en cola
export-camera-jpeg = JPEG de cámara de pares RAW+JPEG
export-camera-jpeg-publish-hint = Publica el JPEG que hizo la cámara, sin tus ediciones
export-camera-jpeg-hint = Exporta el JPEG que hizo la cámara, sin tus ediciones, pero con todos los ajustes de abajo. Las demás fotos se exportan como siempre.
export-camera-jpeg-disabled-hint = Las copias del original son siempre el archivo RAW
export-watermark = Marca de agua
export-file = Archivo
export-format = Formato
export-quality = Calidad
export-lossless = Sin pérdida
export-lossless-hint = Conserva cada píxel tal cual. Los archivos son mucho más grandes
export-bit-depth = Profundidad de bits
export-bit-depth-value = { $depth ->
    [bits-8] 8 bits
   *[bits-16] 16 bits
}
export-hdr-color-space-hint = Espacio de color: Rec. 2020, 10 bits
export-hdr-jpeg-hint = El archivo también contiene la foto normal, así que se ve bien en todas partes. Las apps y pantallas con HDR muestran las luces más brillantes (Ultra HDR, ISO 21496-1).
export-hdr-avif-hint = El archivo solo contiene la foto más brillante (HDR10). Las apps sin HDR pueden mostrarla demasiado oscura o demasiado clara. Los archivos JPEG se ven bien en todas partes.
export-hdr = HDR: luces más brillantes que el blanco
export-hdr-disabled-hint = Elige primero un espacio de color en lugar de tu propio perfil
export-color-space = Espacio de color
export-profile = Perfil…
export-profile-hint = Usa un archivo ICC para RGB o CMYK, por ejemplo el de tu laboratorio de impresión.
export-intent = Intención
export-intent-hint = Qué sucede con los colores que no se pueden imprimir. «Perceptual» comprime todos los colores para hacerles sitio, y «colorimétrico relativo» solo los recorta. Los perfiles sin tablas siempre hacen lo segundo.
export-status-cmyk-profile = Este perfil es para CMYK. Funciona con archivos JPEG y TIFF
error-export-profile = El perfil no se puede usar: { $technical-details }
export-size = Tamaño
export-resize = Redimensionar
export-enlarge-hint = Las fotos más pequeñas que el tamaño elegido obtienen detalles nuevos de una red en este ordenador, hasta cuatro veces el ancho. Tarda segundos por foto con tarjeta gráfica, y minutos sin ella
export-enlarge-no-size = Elige un tamaño para ampliar las fotos
export-sharpen-for = Enfocar para
export-sharpen-preset = { $preset ->
    [off] Desactivado
    [screen] Pantalla
    [print-glossy] Impresión brillante
   *[print-matte] Impresión mate
}
export-amount = Cantidad
export-metadata = Metadatos
export-metadata-copy-hint = Una copia del original conserva todos sus metadatos, incluidos los campos personalizados y la ubicación. Las opciones de metadatos de exportación no se aplican.
error-export-metadata-fields = Error al listar los campos de metadatos personalizados: { $technical-details }
export-metadata-include = Incluir
export-metadata-choice = { $choice ->
   *[all] Todos
    [none] Ninguno
    [custom] Personalizado
}
export-metadata-camera = Cámara, exposición y fecha
export-metadata-location = Ubicación (GPS)
export-metadata-description = Título y leyenda
export-metadata-comments = Comentarios
export-metadata-copyright = Derechos de autor y creador
export-metadata-keywords = Palabras clave
export-metadata-rating = Valoración y etiqueta de color
export-metadata-edits = Ediciones de Lumenark
export-metadata-edits-hint = Otros podrían ver cómo editaste la foto
export-metadata-custom-fields = Campos de metadatos personalizados
export-metadata-no-custom-fields = Aún no hay campos personalizados. Puedes añadirlos en Ajustes, en la página Metadatos.
export-metadata-select-all = Seleccionar todo
export-metadata-select-none = Seleccionar ninguno
export-watermark-copy-hint = Una copia del original no tiene marca de agua.
export-watermark-project-hint = El proyecto de estas fotos tiene su propia marca de agua, que se usa en su lugar.
export-save-to = Guardar en
export-destination = { $destination ->
    [folder] Una carpeta
    [library-folders] Carpetas como en la Biblioteca
   *[originals] Junto a los originales
}
export-destination-library-folders-hint = Cada foto va a una carpeta como su virtual, dentro de la carpeta elegida. Una foto en varias carpetas virtuales se exporta una vez.
export-destination-originals-hint = Cada foto va a la carpeta de su original. Los archivos de ahí nunca se reemplazan.
export-if-file-exists = Si el archivo existe
export-folder = Carpeta
export-choose-folder = Elegir…
export-no-folder-chosen = Ninguna carpeta elegida
export-only-for-project = Solo para estas fotos, porque su proyecto tiene su propia carpeta en el disco.
# { $kind } is full, long-edge, width, height, or percent. { $pixels } and
# { $percent } are raw numbers; the unused one is 0.
export-resize-label = { $kind ->
    [full] Resolución completa
    [long-edge] Lado largo { $pixels } px
    [width] Ancho { $pixels } px
    [height] Alto { $pixels } px
   *[percent] { $percent }% del tamaño
}
export-own-size-long-edge = Lado largo…
export-own-size-width = Ancho…
export-own-size-height = Alto…
export-own-size-percent = Porcentaje…
export-resize-drag-hint-enlarged = Haz clic para escribir un número, o arrastra. Las fotos más pequeñas se amplían con AI
export-resize-drag-hint-not-enlarged = Haz clic para escribir un número, o arrastra. Las fotos más pequeñas no se amplían

# Export run: photo states, progress, summaries, and errors. Paths and stored
# failure reasons are raw data and are not translated.
export-state-waiting = En espera
export-state-not-exported = No exportada
export-state-stopped-hint = La exportación se detuvo
export-state-exporting = Exportando…
export-state-exported = Exportada
export-state-skipped-hint = El archivo existe: { $path }
export-state-skipped = Omitida
export-state-failed = Error
export-status-exported-file = Exportada: { $path }
export-status-skipped-file = No exportada, el archivo existe: { $path }
# { $start } is stopped or finished. Each *-kind is zero or nonzero and gates
# its raw count argument.
export-status-summary = { $start ->
    [stopped] Exportación detenida
   *[finished] Exportación terminada
}: { $written } exportadas{ $skipped-kind ->
    [zero] { "" }
   *[nonzero] , { $skipped } omitidas
}{ $failed-kind ->
    [zero] { "" }
   *[nonzero] , { $failed } fallidas
}{ $remaining-kind ->
    [zero] { "" }
   *[nonzero] , { $remaining } sin exportar
}
export-progress-photos = { $done } de { $total }
export-progress-enlarging = { $done } de { $total }, ampliando { $percent }%
error-export-failed = Error en la exportación: { $technical-details }
error-export-folder-missing = Error en la exportación: no se encontró la carpeta { $path }. Conecta su unidad o elige otra
export-status-exporting = { $count ->
    [one] Exportando { $count } foto…
   *[other] Exportando { $count } fotos…
}
export-stopping = Deteniendo…
export-stop = Detener exportación
export-show = Mostrar
export-continue = Continuar exportación
export-continue-hint = Exporta el resto con los mismos ajustes y nombres
export-left-to-export = { $count ->
    [one] { $count } foto pendiente de exportar
   *[other] { $count } fotos pendientes de exportar
}
error-export-queue-save = Error al guardar la cola de exportación: { $technical-details }
export-stopping-after-current = Deteniendo después de la foto actual…
export-cancel-hint = Detener después de la foto actual, o mientras se amplía. Los archivos ya exportados se conservan
export-retry-failed = Reintentar { $count } fallidas
export-retry-remaining = Exportar las { $count } restantes
export-retry-hint = Deja fuera las fotos terminadas. Usa los ajustes de arriba

# Export presets. Preset names, watermark text, and folder paths are raw data.
export-preset-summary-camera-jpeg = JPEG de pares RAW+JPEG
export-preset-summary-enlarges = Las fotos más pequeñas se amplían con AI
export-preset-summary-watermark = Marca de agua: { $text }
export-preset-summary-destination = { $destination ->
    [folder] Guardar en: una carpeta
    [library-folders] Guardar en: carpetas como en la Biblioteca
   *[originals] Guardar en: junto a los originales
}
export-preset-summary-folder = Carpeta: { $folder }
# Service-owned built-in Export presets use stable owner-side kinds. The raw
# persisted names and descriptions are not these display messages.
export-builtin-preset-name = { $preset ->
    [original] Original
    [instagram] Instagram
    [web] Web
    [web-webp] Web (WebP)
    [print] Imprimir
    [print-jpeg] Imprimir (JPEG)
    [email] Correo
   *[dng-archive] DNG (Archivo)
}
export-builtin-preset-description = { $preset ->
    [original] Resolución completa, compresión mínima
    [instagram] JPEG de 1080px, optimizado para redes sociales
    [web] JPEG de 2048px para galerías web
    [web-webp] WebP de 2048px para navegadores modernos
    [print] TIFF de 16 bits a resolución completa en Adobe RGB
    [print-jpeg] JPEG q95 a resolución completa en Adobe RGB
    [email] JPEG de 1024px para compartir
   *[dng-archive] Copia el archivo RAW original como DNG
}
export-presets-title = Preajustes
export-my-presets = Mis preajustes
export-no-presets = Aún ninguno. Elige los ajustes de la derecha y guárdalos.
export-save-as-preset = Guardar como preajuste…
export-save-as-preset-hint = Guarda los ajustes de la derecha para volver a usarlos
status-export-preset-deleted = Se eliminó el preajuste de exportación «{ $name }»
error-export-presets-save = Error al guardar los preajustes: { $technical-details }
status-export-preset-saved = Se guardó el preajuste de exportación «{ $name }»
export-preset-new-name = Nuevo nombre de «{ $name }»
export-preset-name-label = Nombre del preajuste
export-preset-destination-hover = { $destination ->
    [folder] Una carpeta
    [library-folders] Carpetas como en la Biblioteca
   *[originals] Junto a los originales
}: { $folder }
export-preset-include-destination = Incluir dónde guardar
export-preset-name-taken = Otro preajuste ya tiene este nombre
status-export-preset-renamed = Se renombró el preajuste de exportación a «{ $name }»
error-export-preset-rename = Error al renombrar el preajuste: { $technical-details }
export-preset-update = Actualizar con los ajustes actuales
export-preset-rename-menu = Renombrar…
export-preset-changed-label = { "* " }{ $name }
export-preset-changed-hint = Los ajustes cambiaron desde entonces. Haz clic para volver a usar el preajuste.

# Galleries and publishing. Gallery names, Hub addresses, links, dates, and
# watermark text are raw data and are not translated.
gallery-link-end = { $end ->
    [week] En 7 días
    [month] En 30 días
    [three-months] En 90 días
    [year] En un año
   *[date] En una fecha
}
gallery-visitors-may = Los visitantes pueden
gallery-rights = { $rights ->
   *[view] Ver
    [comment] Comentar
    [comment-and-rate] Comentar y valorar
}
gallery-rights-view-hint = Ver las fotos. Nadie puede editarlas.
gallery-rights-comment-hint = Ver las fotos y escribir comentarios. Nadie puede editarlas.
gallery-rights-comment-and-rate-hint = Ver las fotos, escribir comentarios y dar estrellas y marcas de color. Nadie puede editarlas.
gallery-bring-back = Traer de vuelta a Lumenark
gallery-bring-back-comments = Comentarios
gallery-bring-back-comments-disabled = Los visitantes no pueden comentar
gallery-bring-back-ratings = Estrellas y colores
gallery-bring-back-ratings-disabled = Los visitantes no pueden valorar
gallery-link-ends = El enlace termina
# The order of year, month, and day must stay.
gallery-date-hint = YYYY-MM-DD
gallery-date-invalid = Introduce un día en el futuro, como 2027-01-31
gallery-publish-heading = { $count ->
    [one] Publicar { $count } foto
   *[other] Publicar { $count } fotos
}
gallery-watermark-value = «{ $text }»
gallery-watermark-none = Ninguna. Los visitantes pueden descargar las imágenes sin ella
gallery-publish = Publicar
gallery-publish-disabled-hint = Escribe primero un nombre y el final del enlace
gallery-section = Galería
gallery-new-gallery = Nueva galería
gallery-name = Nombre
gallery-name-hint = Los visitantes lo ven
gallery-send-with = Enviar con las fotos
gallery-send-with-hint = Todo lo demás se queda en este ordenador. Esto no se puede cambiar más tarde.
gallery-metadata-title = Título
gallery-metadata-caption = Leyenda
gallery-metadata-capture-time = Hora de captura
gallery-metadata-camera = Cámara y exposición
gallery-metadata-copyright = Creador y derechos de autor
gallery-metadata-copyright-hint = Dentro de las imágenes. La galería no lo muestra
gallery-metadata-location = Ubicación
gallery-metadata-location-hint = Los visitantes pueden ver dónde se tomaron las fotos
# { $rights } is a stable key: view, comment, or comment-and-rate. { $end } is
# the raw formatted end date.
gallery-existing-terms = Los visitantes pueden: { $rights ->
    [view] Ver
    [comment] Comentar
   *[comment-and-rate] Comentar y valorar
}. El enlace termina el { $end }.
gallery-existing-location-shown = Esta galería muestra la ubicación de sus fotos.
gallery-existing-location-not-shown = Esta galería no muestra la ubicación de sus fotos.
gallery-existing-photos-hint = Las fotos que ya están en esta galería reciben su nueva imagen y conservan los comentarios. Los títulos y otros metadatos se quedan como se publicaron.
gallery-estimate-now = Puedes seguir trabajando mientras se envían las fotos.
gallery-estimate-minutes = { $minutes ->
    [one] Esto tarda aproximadamente un minuto si el Hub tiene el límite habitual de solicitudes. Puedes seguir trabajando y cerrar Lumenark. Continúa en el próximo inicio.
   *[other] Esto tarda aproximadamente { $minutes } minutos si el Hub tiene el límite habitual de solicitudes. Puedes seguir trabajando y cerrar Lumenark. Continúa en el próximo inicio.
}
gallery-export-to = Exportar a
gallery-export-to-choice = { $choice ->
   *[files] Archivos
    [gallery] Galería
    [both] Ambos
}
gallery-show-galleries = Mostrar galerías
gallery-pictures = Imágenes de la galería
gallery-colors-hint = Los colores son sRGB. Los originales nunca se envían a una galería.
gallery-status-watermark-location = La marca de agua está en el módulo Exportar, a la derecha
error-gallery-edits-save = Las fotos no se publicaron porque no se pueden guardar las ediciones: { $technical-details }
gallery-status-connect-hub = Conéctate primero a un Hub de Lumenark
error-gallery-publish = Las fotos no se publicaron: { $technical-details }
status-gallery-added = { $count ->
    [one] { $count } foto añadida
   *[other] { $count } fotos añadidas
} a la galería «{ $name }»

# Gallery window. Dates and server addresses are raw data.
gallery-state-publishing = { $count ->
    [one] Publicando, queda { $count } foto
   *[other] Publicando, quedan { $count } fotos
}
gallery-state-not-finished = No terminada
gallery-state-ended = El enlace terminó
gallery-state-link-ended-on = El enlace terminó el { $end }
gallery-state-link-works-until = El enlace funciona hasta { $end }
# { $photos } and { $feedback } are raw counts. { $rights } is a stable key:
# view, comment, or comment-and-rate. { $feedback-kind } is zero or nonzero.
gallery-row-summary = { $photos ->
    [one] { $photos } foto
   *[other] { $photos } fotos
} · Los visitantes pueden: { $rights ->
    [view] Ver
    [comment] Comentar
   *[comment-and-rate] Comentar y valorar
}{ $feedback-kind ->
    [zero] { "" }
   *[nonzero] { " · " }{ $feedback ->
        [one] Un comentario o valoración
       *[other] { $feedback } comentarios y valoraciones
    }
}
gallery-copy-link = Copiar enlace
gallery-open = Abrir
gallery-stop-publishing = Detener publicación
gallery-continue = Continuar
gallery-change-terms = Cambiar…
gallery-change-terms-hint = Lo que los visitantes pueden hacer y cuándo termina el enlace
gallery-change-terms-disabled-hint = Posible una vez que existe el enlace
gallery-end-link = Terminar enlace…
gallery-give-up = Renunciar…
gallery-hide-photos = Ocultar fotos
gallery-photos = Fotos
gallery-retry-failed = Reintentar { $count } fallidas
gallery-retry-hint = Usa las ediciones actuales
gallery-take-out = Quitar…
gallery-take-out-disabled-hint = Detén primero la publicación
gallery-status-ended = La galería terminó. Los visitantes ya no pueden abrirla
error-gallery-store-change = Error al guardar un cambio de una galería: { $technical-details }
gallery-window-title = Galerías
gallery-no-galleries = Aún no hay galerías.
gallery-no-galleries-hint = Elige «Galería» en el módulo Exportar para publicar fotos.
gallery-on-server = En { $server }
gallery-other-computers = De otros ordenadores
gallery-other-computers-hint = Sus nombres, enlaces y fotos solo se conocen ahí.
gallery-share-dates = Creada el { $created }, termina el { $ends }
gallery-question-end-title = ¿Terminar «{ $name }»?
gallery-question-end-body = Los visitantes ya no pueden abrir la galería. Esto no se puede deshacer, pero puedes volver a publicar las fotos con un nuevo enlace.
gallery-question-end-accept = Terminar
gallery-question-end-share-title = ¿Terminar este enlace?
gallery-question-end-share-body = Los visitantes ya no pueden abrir la galería. Esto no se puede deshacer.
gallery-question-end-share-accept = Terminar enlace
gallery-question-take-out-title = ¿Quitar esta foto de la galería?
gallery-question-take-out-body = Los visitantes ya no la ven. La foto se queda en tu biblioteca.
gallery-question-take-out-accept = Quitar
gallery-change-title = Cambiar la galería

# Publishing notices, progress, and errors. Gallery names and Hub reasons are
# raw data.
publishing-notice-published = «{ $name }» está publicada
publishing-notice-not-finished = «{ $name }» no está terminada
error-galleries-read = Error al leer las galerías: { $technical-details }
error-gallery-read = Error al leer una galería: { $technical-details }
error-publishing-failed = Error al publicar: { $technical-details }
error-publishing-stop = Error al detener la publicación: { $technical-details }
error-publishing-pause-backup = Error al pausar las galerías de la copia de seguridad: { $technical-details }
publishing-stop-hint = Puedes continuar más tarde, en «Galerías» del menú
publishing-progress = { $done } de { $total }
publishing-continues-in = Continúa en { $seconds } s
publishing-publishing = Publicando
publishing-hide-message = Ocultar este mensaje

# Shared shell controls and Settings child pages in this increment.
action-reset = Restablecer
action-export = Exportar…
action-import = Importar…
# { $name } is the freshly rendered section title, not a cached fragment.
section-reset-hint = Deshacer los cambios en { $name }
settings-name-label = Nombre

# Appearance and theme settings. Theme names, paths, and file values are raw data.
theme-title = Tema
theme-save-as = Guardar como…
theme-save-as-hint = Guardar el look actual con un nombre
# { $name } is the raw built-in or user theme name.
theme-reset-hint = Volver a «{ $name }»
theme-update = Actualizar
# { $name } is the raw built-in or user theme name.
theme-update-hint = Guardar el look actual en «{ $name }»
theme-rename = Renombrar…
theme-delete-hint = El look actual se mantiene
theme-export-hint = Guardar el look actual como archivo para otro equipo
theme-import-hint = Añadir un tema desde un archivo y usarlo
theme-name-hint = Nombre
theme-save-anyway = Guardar de todos modos
theme-name-disabled-hint = Elige un nombre que ningún otro tema tenga
theme-faint-warning = ⚠ Algo de texto es demasiado tenue para leerlo fácilmente. Mira la lista de abajo.
# { $name } is the raw built-in or user theme name.
status-theme-saved = Tema «{ $name }» guardado
# { $name } is the raw new theme name.
status-theme-renamed = Tema renombrado a «{ $name }»
# { $name } is the raw deleted theme name.
status-theme-deleted = Tema «{ $name }» eliminado
error-themes-save = No se pudieron guardar los temas: { $technical-details }
# { $path } is the raw export destination.
status-theme-exported = Exportado a { $path }
error-theme-export = No se pudo exportar el tema: { $technical-details }
error-theme-import = No se pudo importar el tema: { $technical-details }
# { $name } is the raw imported theme name.
status-theme-imported = Tema «{ $name }» importado
theme-file-filter = Temas
theme-accent-color = Color de acento
theme-choose-color-hint = Elige cualquier color
theme-other-color = Otro
theme-around-photo = Alrededor de la foto
theme-around-photo-hint = Solo gris, porque un matiz cambiaría cómo ves los colores
theme-spacing = Espaciado
# { $density } is a stable select key, not display text.
theme-density = { $density ->
    [comfortable] Cómodo
   *[compact] Compacto
}
theme-text-size = Tamaño del texto
# { $size } is the raw base-10 percentage, without locale-specific grouping.
theme-text-size-value = { $size } %
# { $key } is the technical platform modifier token.
theme-text-size-shortcut = O pulsa { $key } con +, − o 0
theme-legibility = Legibilidad
# { $ratio } is pre-rounded by the app to preserve the legacy display exactly.
theme-contrast-ratio = { $ratio } a 1
theme-contrast-good = Bueno
theme-contrast-too-faint = ⚠ Demasiado tenue
theme-contrast-minimum = El contraste debe ser de al menos 4,5 a 1.
# { $accent } is a stable service descriptor key, not display text.
theme-accent-name = { $accent ->
    [orange] Naranja
    [yellow] Amarillo
    [green] Verde
    [teal] Turquesa
    [blue] Azul
    [violet] Violeta
   *[pink] Rosa
}
# { $gray } is a stable app descriptor key, not display text.
theme-gray-name = { $gray ->
    [black] Negro
    [near-black] Casi negro
    [dark-gray] Gris oscuro
    [middle-gray] Gris medio
    [light-gray] Gris claro
   *[white] Blanco
}
# { $contrast } is a stable service descriptor key, not display text.
theme-contrast-name = { $contrast ->
    [text-on-panels] Texto en los paneles
    [secondary-text-on-panels] Texto secundario en los paneles
    [accent-on-panels] Color de acento en los paneles
   *[text-on-accent] Texto sobre el color de acento
}

# Custom metadata fields and templates. Names, namespaces, and values are raw data.
custom-fields-description = Campos para información que no tiene otro lugar, como un cliente o un número de trabajo. Rellénalos junto a las fotos en la Biblioteca. También forman parte de los archivos laterales XMP y de las exportaciones con todos los metadatos.
custom-fields-library-unavailable = La biblioteca no está disponible.
custom-field-new-name-hint = Nombre de un campo nuevo
custom-field-delete-hint = Eliminar este campo
custom-field-delete-disabled-hint = Las fotos o las plantillas usan este campo, o lo usaron antes. Solo puedes renombrarlo.
custom-field-not-used = No usado
# { $source } is the raw field namespace.
custom-field-not-used-from-source = No usado, de { $source }
# { $count } is numeric and { $source } is the raw field namespace.
custom-field-used-from-source = { $count ->
    [one] { $count } foto
   *[other] { $count } fotos
}, de { $source }
# { $id } is the raw stable custom-field identifier in a diagnostic.
error-custom-field-not-found = Campo personalizado no encontrado en el catálogo: { $id }
# { $id } is the raw stable custom-field identifier in a diagnostic.
error-custom-field-in-use = El campo personalizado aún está en uso por valores o plantillas: { $id }
# { $id } is the raw stable custom-template identifier in a diagnostic.
error-custom-template-not-found = Plantilla de metadatos personalizada no encontrada en el catálogo: { $id }
# { $name } is the raw conflicting custom-metadata name.
error-custom-metadata-name-exists = El nombre de metadatos personalizados { $name } ya se usa aquí
# Raw inner diagnostic from the structured invalid-metadata variant.
error-custom-metadata-invalid = Metadatos personalizados no válidos: { $technical-details }
# Compatibility for an unstructured error; the complete value is raw details.
error-custom-metadata-raw = { $technical-details }
custom-templates-description = Textos que a menudo son iguales, como los de un cliente. Usa una plantilla junto a las fotos en la Biblioteca, o al importar fotos. Nunca reemplaza un valor.
custom-templates-add-field-first = Añade primero un campo personalizado.
custom-template-name-hint = Cliente X
custom-template-value-hint = Sin rellenar
custom-template-save = Guardar plantilla
custom-template-save-disabled-hint = Escribe un nombre y un texto para al menos un campo
custom-template-edit = Editar…
custom-template-edit-hint = Cambiar esta plantilla. Las fotos conservan sus valores
custom-template-delete-hint = Eliminar esta plantilla. Las fotos conservan sus valores
custom-template-new = Nueva plantilla…

# Collaboration name editing. The persisted fallback attribution stays raw.
collaboration-name-description = El nombre visible con el que se firman los comentarios nuevos. Cambiarlo no cambia los comentarios existentes. El nombre es local de este usuario y equipo; los perfiles de ajustes y los archivos de perfil exportados no lo contienen. Si conectas un Lumenark Hub, otros ven este nombre allí.
collaboration-name-title = Nombre para comentarios nuevos
collaboration-save-name = Guardar nombre
collaboration-reset-os-name = Restablecer al nombre del sistema
collaboration-reset-os-name-hint = Volver a usar el nombre de la cuenta de usuario de este equipo
status-collaboration-name-os = El nombre es de nuevo el de la cuenta del sistema
status-collaboration-name-saved = El nombre de colaboración está guardado
collaboration-name-error-empty = Comentario no válido: el autor de un comentario no puede estar vacío
# { $max } is the raw Unicode-scalar limit from the core validation rule.
collaboration-name-error-too-long = Comentario no válido: el autor de un comentario no puede superar los { $max } caracteres
collaboration-name-error-control = Comentario no válido: el autor de un comentario contiene un carácter de control no admitido

# Shortcut settings. Action/category/context arguments are stable select keys.
# { $action } is a stable ShortcutAction key, never a translated label.
shortcut-action-name = { $action ->
    [undo] Deshacer
    [redo] Rehacer
    [copy-adjustments] Copiar ajustes
    [paste-adjustments] Pegar ajustes
    [new-layer] Nueva capa
    [group-layers] Agrupar capas
    [ungroup-layers] Desagrupar capas
    [duplicate-layer] Duplicar capa
    [toggle-layer] Mostrar u ocultar capa
    [brush-size-down] Reducir tamaño del pincel
    [brush-size-up] Aumentar tamaño del pincel
    [previous-photo] Foto anterior
    [next-photo] Foto siguiente
    [show-before] Mostrar antes
    [toggle-compare] Comparar antes y después
    [toggle-filmstrip] Tira de película
    [toggle-mask-overlay] Superposición de máscara
    [toggle-focus-points] Puntos de enfoque
    [show-camera-jpeg] JPEG de la cámara
    [toggle-focus-mode] Modo de enfoque
    [toggle-second-window] Segunda ventana
    [tool-cursor] Herramienta cursor
    [tool-crop] Herramienta recortar
    [tool-brush] Herramienta pincel
    [tool-dodge-burn] Sobreexponer y subexponer
    [tool-repair] Herramienta reparación
    [tool-grey] Elegir gris neutro
    [show-grid] Cuadrícula
    [show-loupe] Lupa
    [compare-photos] Comparar dos fotos
    [select-all] Seleccionar todas las fotos
    [open-photo] Abrir foto
    [rating-0] Valoración: sin estrellas
    [rating-1] Valoración: 1 estrella
    [rating-2] Valoración: 2 estrellas
    [rating-3] Valoración: 3 estrellas
    [rating-4] Valoración: 4 estrellas
    [rating-5] Valoración: 5 estrellas
    [flag-pick] Marca: seleccionada
    [flag-reject] Marca: rechazada
    [flag-none] Marca: ninguna
    [label-red] Etiqueta: roja
    [label-orange] Etiqueta: naranja
    [label-yellow] Etiqueta: amarilla
    [label-green] Etiqueta: verde
    [label-blue] Etiqueta: azul
    [label-purple] Etiqueta: púrpura
    [label-magenta] Etiqueta: magenta
    [capture] Hacer una foto con la cámara
    [delete] Eliminar (capa, reparación o foto)
    [cancel] Cancelar o cerrar
    [import] Importar fotos
    [export] Exportar fotos
   *[settings] Ajustes
}
# { $category } is a stable ShortcutCategory key, never a translated label.
shortcut-category-name = { $category ->
    [general] General
    [library] Biblioteca
    [rating-flags-labels] Valoración, marcas y etiquetas
    [edit] Edición
    [tools] Herramientas
    [layers] Capas
   *[view] Ver
}
# { $context } is a stable shortcut-context key.
shortcut-context = { $context ->
    [library] en Biblioteca
    [develop] en Revelar
   *[everywhere] { "" }
}
shortcut-search = Buscar
shortcut-reset-all = Restablecer todo
shortcut-export-hint = Guardar los atajos como archivo para otro equipo
shortcut-same-key-hint = La misma tecla puede hacer cosas diferentes en Biblioteca y en Revelar.
shortcut-nothing-found = No se encontró nada
shortcut-press-key = Pulsa una tecla…
shortcut-no-key = Sin tecla
shortcut-no-binding = Ninguna
shortcut-choose-key-hint = Haz clic para elegir otra tecla
# { $names } is rendered on demand from neutral actions by complete list messages.
shortcut-conflict-also-used = También se usa para { $names }
# { $binding } is a technical key token; { $names } is a freshly rendered list.
shortcut-conflict-description = { $binding } ya se usa para { $names }.
# { $names } is rendered on demand from neutral actions by complete list messages.
shortcut-conflict-take-hint = Entonces no hay tecla para { $names }
# { $action } is the freshly rendered action label.
shortcut-conflict-take = Usarla para «{ $action }»
shortcut-choose-another-key = Elegir otra tecla
# One quoted action name; { $name } is freshly rendered, not cached.
shortcut-list-one = «{ $name }»
# Two quoted action names; both values are freshly rendered, not cached.
shortcut-list-two = «{ $first }» y «{ $second }»
# A complete recursive list message; { $rest } is rendered on demand, not cached.
shortcut-list-many = «{ $first }» y { $rest }
shortcut-file-filter = Atajos de teclado
# { $path } is the raw export destination.
status-shortcuts-exported = Exportado a { $path }
error-shortcuts-export = No se pudieron exportar los atajos: { $technical-details }
status-shortcuts-imported = Atajos importados
error-shortcuts-import = No se pudieron importar los atajos: { $technical-details }

# Screen colors on the Settings Color page. Color-space names (sRGB, Display
# P3, Adobe RGB), ICC file names, physical screen names, and screen IDs are
# raw technical values and never translated. { $kind } is a stable app-side key.
settings-screen-colors-automatic = Automático
settings-screen-colors-hint = Los colores que puede mostrar tu pantalla
settings-screen-colors-profile-button = Perfil…
settings-screen-colors-profile-hint = Usar el perfil de una pantalla calibrada (archivo ICC)
settings-screen-colors-each-screen = Cada pantalla tiene su propia elección. Para otra, mueve primero la ventana de Lumenark allí.
settings-screen-colors-note = { $kind ->
    [from-display-p3] macOS convierte los colores para cada una de tus pantallas, así que no hay nada que elegir. Las recibe en Display P3, que contiene más colores que sRGB.
    [from-srgb-macos] macOS convierte los colores para cada una de tus pantallas, así que no hay nada que elegir.
    [from-srgb] El HDR o la gestión automática del color están activados para esta pantalla, así que Windows convierte los colores. Tu propia elección se vuelve a usar cuando ambos están desactivados.
    [own-choice] Esta es tu propia elección, sea lo que sea lo definido en el sistema.
    [probably-from-srgb] Tu escritorio convierte los colores para la pantalla y espera sRGB. Elige otra cosa solo si sabes que el tuyo no lo hace así.
    [no-profile] No hay ningún perfil de color definido para esta pantalla en el sistema, así que se usa sRGB.
    [unusable] El perfil de color definido en el sistema no se puede usar, así que se usa sRGB.
   *[system-profile] Se usa el perfil de color definido para esta pantalla en el sistema.
}

# High dynamic range of a window. "HDR", "nits", "DisplayHDR 600", and version
# numbers are technical tokens. { $kind } is a stable app-side key; { $peak }
# is the raw base-10 brightness in nits; { $headroom } is pre-rounded by the
# app to preserve the legacy display exactly.
screens-hdr-button-name = HDR
screens-hdr-show-highlights = Mostrar luces más brillantes que el blanco
screens-hdr-problem = { $kind ->
    [no-brighter] Esta pantalla no muestra nada más brillante que el blanco.
    [off-windows] Esta pantalla no tiene HDR, o está desactivado en los ajustes de Windows, en Sistema > Pantalla.
    [needs-wayland] En Linux esto necesita un escritorio con Wayland, por ejemplo GNOME 48 o KDE Plasma 6.3 y posterior.
    [desktop-unsupported] Tu escritorio no lo admite. Necesita GNOME 48 o KDE Plasma 6.3 y posterior.
    [driver-too-old] El HDR está desactivado para esta pantalla, o el controlador de la tarjeta gráfica es demasiado antiguo. Necesita Mesa 25.1 y posterior, o uno reciente de NVIDIA.
   *[off-system] El HDR está desactivado en los ajustes del sistema, en Pantallas, o la pantalla no tiene.
}
screens-hdr-peak-label = Luces más brillantes de la pantalla
screens-hdr-peak-unknown = Desconocido
screens-hdr-peak-nits = { $peak } nits
screens-hdr-peak-hint = Tu escritorio no lo indica. Está en los datos técnicos de la pantalla, por ejemplo 600 para DisplayHDR 600.
screens-hdr-headroom-note = Las luces son hasta { $headroom } veces más brillantes que el blanco. Las pruebas de color, las miniaturas y los archivos para pantallas normales no tienen luces más brillantes.

# The color profile of a screen. { $technical-details } is the raw, untranslated
# diagnostic of the image or operating-system library.
error-screen-color-profile = El perfil de color de la pantalla no se puede usar: { $technical-details }

# The screen of the second window. Screen names, connectors, and pixel sizes
# are raw values; the app owns only their presentation. { $screen } is the raw
# label of a screen, { $name } and { $connector } its raw name and connector,
# and { $width }/{ $height } raw pixel counts without locale grouping.
screens-second-screen-desktop = Donde lo ponga el escritorio
screens-second-screen-missing = { $screen }, no conectada
screens-second-screen-label = { $name } ({ $connector })
screens-second-screen-size = { $screen }, { $width } × { $height }
screens-second-screen-hint = La ventana llena esta pantalla al abrirse
status-second-screen-disconnected = La pantalla de la segunda ventana se desconectó

# The second window. The button label reuses library-second-window and the
# empty canvas reuses develop-no-photo-open. The product name in the titles is
# not translated; { $filename } is the raw file name of the open photo, and
# { $technical-details } a raw, untranslated diagnostic. The dash in the titles
# is an en dash with a space on each side, as before.
screens-second-window-button-hint = Mostrar la foto en una ventana para otra pantalla
screens-second-window-title-photo = { $filename } – Lumenark
screens-second-window-title-no-photo = Segunda ventana – Lumenark
error-second-window-update = No se pudo actualizar la segunda ventana: { $technical-details }
screens-second-window-full-screen-hint = Sin marco
screens-second-window-full-screen = Pantalla completa
screens-second-window-leave-full-screen = Salir de pantalla completa

# Pen pressure and the Settings Pen page. { $use } is a stable PressureUse
# key; the services crate keeps only its neutral English name, and the app
# maps the key to this message at its boundary. Device and tablet names stay
# raw.
pen-pressure-use = { $use ->
    [nothing] Nada
    [size] Tamaño
    [strength] Intensidad
   *[both] Tamaño e intensidad
}
pen-pressure-use-hint = Qué cambia al presionar más fuerte la pluma. Los trazos terminados se quedan como están.
pen-settings-brush-title = Pincel
pen-settings-pressure-changes = La presión cambia
pen-settings-feel = Sensación
pen-settings-feel-soft = Suave
pen-settings-feel-firm = Firme
pen-settings-feel-hint = Cuánto tienes que presionar. Haz doble clic para el punto medio.
pen-settings-smallest-size = Tamaño mínimo
pen-settings-smallest-size-hint = Tamaño del pincel con presión muy ligera
pen-settings-smallest-size-disabled = La presión no cambia el tamaño
pen-settings-smallest-strength = Intensidad mínima
pen-settings-smallest-strength-hint = Intensidad del pincel con presión muy ligera
pen-settings-smallest-strength-disabled = La presión no cambia la intensidad
pen-settings-smooth-strokes = Suavizar trazos
pen-settings-smooth-strokes-hint = Compensa el temblor de la mano. La línea sigue a la pluma más tarde.
pen-settings-try-title = Probar la pluma
pen-settings-second-window-title = Segunda ventana
pen-settings-touch-title = Toque
pen-settings-fingers-move = Los dedos mueven y hacen zoom en la foto
pen-settings-fingers-move-hint = Si no, pintan. La palma se ignora mientras se usa una pluma.
pen-settings-found-tablets-title = Tabletas encontradas
pen-settings-tablet-keys-title = Teclas y rueda de la tableta

# The tablets and the current pen state. { $platform } is a stable key:
# windows, macos, or other. Device names are raw. { $capabilities } is a
# stable key of the reported capability set, in the fixed order pressure,
# tilt, eraser. { $button } is a stable PenButton key. The held-button
# messages are complete, so Rust never joins translated fragments; there are
# at most three buttons.
pen-no-tablets-help = { $platform ->
    [windows] No se encontraron tabletas. En Windows, las plumas funcionan como un ratón; la presión necesita «Windows Ink» en el controlador de la tableta.
    [macos] No se encontraron tabletas. En macOS, Lumenark aún no puede leer las plumas; funcionan como un ratón.
   *[other] No se encontraron tabletas. En Wayland, el escritorio debe admitir el protocolo de tableta. En X11, las plumas funcionan como un ratón. Si el escritorio no muestra ninguna tableta en sus ajustes, el controlador puede presentar la pluma como un ratón.
}
pen-device-capabilities = { $capabilities ->
    [none] sin capacidades informadas
    [pressure] presión
    [tilt] inclinación
    [eraser] borrador
    [pressure-tilt] presión, inclinación
    [pressure-eraser] presión, borrador
    [tilt-eraser] inclinación, borrador
   *[pressure-tilt-eraser] presión, inclinación, borrador
}
pen-now-label = Pluma ahora:
pen-now-away = lejos
pen-now-tip = punta
pen-now-eraser = borrador
pen-button-name = { $button ->
    [tip] Punta
    [lower] Botón inferior
   *[upper] Botón superior
}
pen-now-buttons-one = ({ $first })
pen-now-buttons-two = ({ $first }, { $second })
pen-now-buttons-three = ({ $first }, { $second }, { $third })

# The field to try the pen. { $percent } is pre-formatted in Rust to preserve
# the legacy display exactly, without locale grouping. { $platform } is a
# stable key: windows, macos, or other.
pen-trial-draw-here = Dibuja aquí. No cambia ninguna foto.
pen-trial-clear = Limpiar
pen-trial-pressure = Presión { $percent } %
pen-trial-no-pressure = No se detectó presión
pen-no-pressure-help = { $platform ->
    [windows] Esto fue un ratón, o una pluma sin presión. Para una pluma, activa «Windows Ink» en los ajustes del controlador de la tableta.
    [macos] En macOS, Lumenark aún no puede leer la presión de las plumas.
   *[other] Esto fue un ratón, o una pluma sin presión. Lumenark lee la presión en Wayland, aún no en X11. Si el escritorio no muestra ninguna tableta en sus ajustes, el controlador puede presentar la pluma como un ratón.
}

# The tablet toolbar of the second window. { $tools } is a stable TabletTools
# key. The repair, undo, redo, and full-screen hints reuse
# develop-tool-repair-help, library-undo, library-redo, and
# screens-second-window-full-screen (same concept and exact English).
pen-tablet-tools = { $tools ->
    [with-pen] Cuando se usa una pluma allí
    [always] Siempre
   *[never] Nunca
}
pen-tablet-move-photo-hint = Mover la foto
pen-tablet-brush-hint = Pintar la máscara de la capa
pen-tablet-erase-hint = Borrar de la máscara
pen-tablet-slider-size = Tamaño
pen-tablet-slider-strength = Intensidad
pen-tablet-mask-hint = Colorear de rojo la máscara de la capa seleccionada

# The second-window settings on the Pen page. Screen names stay raw.
pen-second-window-description = Muestra la misma foto, para una tableta con pantalla o cualquier otra. El escritorio tiene que extender la pantalla principal, no duplicarla.
pen-second-window-screen = Pantalla
pen-second-window-tools = Herramientas
pen-second-window-tools-hint = Pincel, borrador y reparación en la segunda ventana
pen-second-window-side-label = Lado de las herramientas
pen-second-window-side-left = Izquierdo
pen-second-window-side-right = Derecho
pen-second-window-open-with-app = Ábrela con la aplicación si la pantalla está conectada
pen-second-window-open-with-app-disabled = Elige primero una pantalla
pen-second-window-show-pen = Mostrar también la pluma en la ventana principal
pen-second-window-main-follows = La ventana principal muestra la misma parte de la foto
pen-second-window-main-follows-hint = Ampliar y mover en la segunda ventana hace lo mismo en la principal
pen-second-window-close = Cerrar la segunda ventana
pen-second-window-open = Abrir la segunda ventana

# The keys and dials of a tablet. Tablet names are raw and stay the
# serialization keys; only their display labels are app-owned. { $use } is a
# stable DialUse key. { $platform } is a stable key: linux or other. { $kind }
# is a stable DialKind key: dial, ring, or strip. { $number } is pre-formatted
# in Rust to preserve the legacy display exactly.
pen-dial-use = { $use ->
    [nothing] Nada
    [brush-size] Tamaño del pincel
    [brush-strength] Intensidad del pincel
    [zoom] Zoom
    [photos] Foto siguiente y anterior
   *[history] Rehacer y deshacer
}
pen-no-keys-help = { $platform ->
    [linux] El escritorio no informa de ninguna tecla ni rueda. Lo hace en Wayland para las tabletas que conoce, siempre que no tengan otro uso en sus ajustes. Si un controlador envía atajos de teclado para ellas, elígelos en el controlador y consúltalos o cámbialos aquí:
   *[other] En este sistema, el controlador de la tableta envía atajos de teclado para sus teclas y rueda. Elígelos en el controlador y consúltalos o cámbialos aquí:
}
pen-tablet-keys-shortcuts-button = Atajos…
pen-tablet-keys-hint = Pulsa una tecla o gira la rueda para encontrarla aquí. Mientras tanto, no hacen nada más.
pen-tablet-fallback-name = Tableta
pen-dial-kind-name = { $kind ->
    [dial] Rueda
    [ring] Anillo
   *[strip] Tira
}
pen-dial-kind-name-numbered = { $kind ->
    [dial] Rueda { $number }
    [ring] Anillo { $number }
   *[strip] Tira { $number }
}
pen-key-name = Tecla { $number }
pen-key-action-nothing = Nada

# AI capabilities and provider settings. Display keys are stable app-side
# values and are deliberately different from routing/serde keys. Product names,
# endpoints, model names, and provider origins remain raw values.
ai-capability-name = { $capability ->
    [denoise] Reducción de ruido
    [sharpen] Enfoque
    [super-resolution] Superresolución
    [subject-masking] Máscara de sujeto
    [sky-masking] Máscara de cielo
    [background-masking] Máscara de fondo
    [auto-tagging] Etiquetado automático
    [culling-assist] Ayuda de selección
    [content-aware-remove] Eliminación según el contenido
    [natural-language-edit] Edición en lenguaje natural
   *[other] { $capability }
}
ai-feature-suggest-keywords = Sugerir palabras clave
ai-provider-choice = { $provider ->
    [ollama-local] Con Ollama
    [mistral-cloud] Con Mistral AI ☁
    [claude-cloud] Con Anthropic Claude ☁
    [openai-compatible] Con otro servidor (compatible con OpenAI) ☁
   *[other] { $provider }
}
ai-provider-off = Desactivado
ai-settings-empty-hint = Las palabras clave sugeridas se añaden con «Sugerir palabras clave» en la Biblioteca.
ai-introduction-ollama = Ollama es una aplicación gratuita que ejecuta modelos de IA en tu equipo. Instálala desde ollama.com y luego un modelo que pueda ver fotos, como llava.
ai-introduction-mistral = Necesitas una cuenta en Mistral AI, una empresa de Francia, y una clave de API de console.mistral.ai. Mistral AI puede cobrarte por cada foto.
ai-introduction-anthropic = Necesitas una cuenta en Anthropic, una empresa de Estados Unidos, y una clave de API de platform.claude.com. Anthropic te cobra por cada foto. El modelo claude-haiku-5-5 cuesta mucho menos que el predeterminado.
ai-introduction-openai-compatible = OpenAI y muchos otros proveedores, y también programas para tu propio equipo como LM Studio. La mayoría de los proveedores necesita una clave de API y te cobra por cada foto.
ai-settings-address = Dirección
ai-settings-model = Modelo
ai-settings-endpoint-hint = Como https://api.openai.com/v1
ai-settings-model-hint = Un modelo que pueda ver fotos
ai-permission-local = Las fotos se quedan en este equipo.
ai-permission-remote = ☁ Las fotos se envían a { $server }
ai-permission-explanation = Solo cuando pides palabras clave, o a un asistente que permitas abajo. Son copias reducidas sin ubicación ni otros metadatos. El proveedor decide cuánto tiempo las conserva.
ai-permission-allow = Permitir enviar fotos allí
ai-permission-assistants = Los asistentes también pueden enviar fotos allí
ai-permission-assistants-hint = Para los asistentes que conectaste en Asistentes. Eligen las fotos y el proveedor puede cobrarte por cada una
ai-api-key-label = Clave de API
ai-api-key-temporary = ✔ Guardada hasta que cierres Lumenark
ai-api-key-keychain = ✔ En el llavero de este equipo
ai-api-key-remove = Quitar clave
ai-api-key-save = Guardar clave
ai-check-connection = Comprobar conexión
ai-check-no-photo-hint = No envía ninguna foto
# Complete health presentation. App-owned health prose is selected by stable
# keys; raw fallback diagnostics, model names, statuses, and installed-model
# lists remain named raw values. The healthy branch owns the check and space.
ai-check-health = { $works-kind ->
    [healthy] { "✔ " }
   *[unavailable] { "" }
}{ $health-kind ->
    [ready] Listo para usar el modelo { $model }
    [reachable-unknown] Se puede acceder a { $provider }, pero no indica si tiene { $model }
    [model-missing] { $provider } no tiene el modelo { $model }
    [model-cannot-see] El modelo { $model } no puede ver fotos
    [ollama-status] Ollama devolvió el estado { $status }
    [ollama-missing] Ollama no tiene el modelo { $model }. Instálalo con: ollama pull { $model }{"\u000A"}Modelos instalados: { $installed-kind ->
        [none] ninguno
       *[present] { $installed }
    }
   *[raw] { $technical-details }
}
ai-choose-provider-first = Elige primero en los ajustes cómo sugerir palabras clave
ai-allow-photos-first = Permite primero en los ajustes enviar fotos al proveedor
ai-no-catalog-open = Ningún catálogo abierto
# The problem is rendered from its own stable source on every rebuild.
ai-keywords-provider-error = No se pueden sugerir palabras clave: { $problem-kind ->
    [none] { "" }
   *[present] { $problem }
}
ai-key-remove-failed = No se pudo eliminar la clave de API del llavero: { $kind ->
    [missing] La clave de API no está en este equipo. Escríbela de nuevo en los ajustes
    [locked] El llavero de este equipo está bloqueado o no está disponible
    [not-working] El llavero de este equipo no funciona
   *[raw] { $technical-details }
}
# Stable app-owned configuration and keychain failures.
ai-config-enter-address = Escribe primero la dirección
ai-config-invalid-address = Esto no es una dirección
ai-config-invalid-endpoint = { $endpoint } no es una dirección
ai-config-enter-model = Escribe el nombre de un modelo que pueda ver fotos
ai-config-invalid-model = Este no es el nombre de un modelo
ai-config-enter-api-key = Escribe primero tu clave de API
ai-config-insecure-api-key-address = La dirección debe empezar con https://, porque de lo contrario otros podrían leer la clave de API
ai-config-invalid-api-key-characters = La clave de API contiene caracteres no válidos
ai-config-provider-not-set-up = El proveedor { $provider } no está configurado
ai-keychain-missing = La clave de API no está en este equipo. Escríbela de nuevo en los ajustes
ai-keychain-locked = El llavero de este equipo está bloqueado o no está disponible
ai-keychain-not-working = El llavero de este equipo no funciona
ai-keychain-raw = { $technical-details }
ai-error-no-photo = No hay ninguna foto
# Complete hosted/Ollama operation errors. App-owned wrappers are selected by
# stable operation keys. Provider/reqwest payloads stay raw technical details;
# optional-detail punctuation and all other wording belong to this message.
ai-operation-error = { $kind ->
    [timeout] { $server } no respondió a tiempo
    [unreachable] No se puede acceder a { $server }. Comprueba la dirección y la conexión a internet
    [too-much-data] { $server } envió demasiados datos
    [no-usable-answer] { $provider } no envió una respuesta utilizable
    [declined] { $provider } rechazó esta foto
    [key-required] { $provider } necesita una clave de API. Escríbela en los ajustes
    [key-rejected] { $provider } no acepta la clave de API. Compruébala en los ajustes
    [no-credit] Tu cuenta en { $provider } no tiene crédito{ $detail-kind ->
        [none] { "" }
       *[present] { ": " }{ $technical-details }
    }
    [not-allowed] { $provider } no permite esto con tu clave de API{ $detail-kind ->
        [none] { "" }
       *[present] { ": " }{ $technical-details }
    }
    [model-or-address-wrong] { $provider } no tiene el modelo { $model }, o la dirección es incorrecta{ $detail-kind ->
        [none] { "" }
       *[present] { ": " }{ $technical-details }
    }
    [too-many-requests] { $provider } recibió demasiadas solicitudes, o se agotó tu crédito{ $detail-kind ->
        [none] { "" }
       *[present] { ": " }{ $technical-details }
    }
    [moved] { $provider } se ha mudado. Escribe su nueva dirección en los ajustes
    [server-problem] { $provider } tiene un problema en este momento ({ $status }){ $detail-kind ->
        [none] { "" }
       *[present] { ": " }{ $technical-details }
    }
    [rejected-photo] { $provider } rechazó la foto ({ $status }){ $detail-kind ->
        [none] { "" }
       *[present] { ": " }{ $technical-details }
    }
    [ollama-health-unreachable] No se puede acceder a Ollama en { $endpoint }. Instálalo desde ollama.com e inícialo
    [ollama-health-invalid-response] Respuesta no válida de Ollama: { $technical-details }
    [ollama-generate-unreachable] No se pudo acceder a Ollama en { $endpoint }: { $technical-details }. ¿Está en ejecución `ollama serve`?
    [ollama-model-missing] Error de Ollama { $status }: { $technical-details }
    [ollama-provider-status] Error de Ollama { $status }: { $technical-details }
    [ollama-invalid-json] JSON no válido de Ollama: { $technical-details }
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
ai-error-unsupported-capability = el proveedor «{ $provider }» no admite la capacidad { $capability ->
    [denoise] Reducción de ruido
    [sharpen] Enfoque
    [super-resolution] Superresolución
    [subject-masking] Máscara de sujeto
    [sky-masking] Máscara de cielo
    [background-masking] Máscara de fondo
    [auto-tagging] Etiquetado automático
    [culling-assist] Ayuda de selección
    [content-aware-remove] Eliminación según el contenido
    [natural-language-edit] Edición en lenguaje natural
   *[other] { $capability }
}
ai-error-no-keywords = La respuesta no tiene palabras clave
ai-error-cancelled = operación cancelada
ai-error-no-provider = ningún proveedor asignado para la capacidad { $capability ->
    [denoise] Reducción de ruido
    [sharpen] Enfoque
    [super-resolution] Superresolución
    [subject-masking] Máscara de sujeto
    [sky-masking] Máscara de cielo
    [background-masking] Máscara de fondo
    [auto-tagging] Etiquetado automático
    [culling-assist] Ayuda de selección
    [content-aware-remove] Eliminación según el contenido
    [natural-language-edit] Edición en lenguaje natural
   *[other] { $capability }
}

# AI auto-tagging. The summary is one complete message: Rust supplies stable
# presence keys and numeric operands, never translated fragments or punctuation.
ai-keyword-wait = Espera a las demás fotos, o detén la búsqueda de palabras clave
ai-keyword-start = Buscando palabras clave para { $count ->
    [one] { $count } foto
   *[other] { $count } fotos
} con { $provider }…
ai-tag-summary = { $tagged-kind ->
    [zero] No se añadieron palabras clave
   *[nonzero] Se añadieron palabras clave a { $tagged ->
        [one] { $tagged } foto
       *[other] { $tagged } fotos
    }
}{ $stopped-kind ->
    [stopped] , y se detuvo antes de terminar las { $total } fotos
   *[running] { "" }
}{ $problem-kind ->
    [none] { "" }
   *[present] . Error en { $failed ->
        [one] { $failed } foto
       *[other] { $failed } fotos
    }: { $problem }
}
ai-keyword-progress-hint = Buscando palabras clave con { $provider }
ai-keyword-progress-count = { $done } de { $total }
ai-keyword-cloud-provider = ☁ { $provider }
ai-keyword-cloud-hint = Las fotos se envían a { $server }

# The assistant audit-log window. Known tool and outcome keys are app-owned;
# unknown tool names and detail payloads stay raw MCP/audit contract data.
assistant-log-window-title = Cambios de los asistentes
assistant-log-description = Lo que hicieron los asistentes en esta biblioteca, lo más reciente primero. Las ediciones de una foto se pueden deshacer en Revelar.
assistant-log-read-error = No se pudieron leer los cambios: { $technical-details }
assistant-log-empty = Los asistentes aún no cambiaron nada
assistant-log-only-last = Solo se muestran los últimos { $count }.
assistant-log-title = { $tool ->
    [rating] Valoración
    [color-label] Etiqueta de color
    [flag] Marca
    [keywords] Palabras clave
    [new-folder] Nueva carpeta
    [custom-fields] Campos personalizados
    [preset] Preajuste
    [new-layer] Nueva capa
    [layer] Capa
    [import-started] Importación iniciada
    [import-stopped] Importación detenida
    [import-ended] Importación terminada
    [asked-for-keywords] Pidió palabras clave
    [ai-keywords] Palabras clave de IA
    [ai-denoise] Eliminación de ruido con IA
    [server-settings] Ajustes del servidor
   *[other] { $tool }
}
assistant-log-title-value = { $tool ->
    [rating] Valoración: { $value }
    [color-label] Etiqueta de color: { $value }
    [flag] Marca: { $value }
    [keywords] Palabras clave: { $value }
    [new-folder] Nueva carpeta: { $value }
    [preset] Preajuste: { $value }
    [new-layer] Nueva capa: { $value }
    [layer] Capa: { $value }
    [import-started] Importación iniciada: { $value }
    [import-ended] Importación terminada: { $value }
    [asked-for-keywords] Pidió palabras clave: { $value }
    [ai-keywords] Palabras clave de IA: { $value }
    [ai-denoise] Eliminación de ruido con IA: { $value }
   *[other] { $tool }: { $value }
}
assistant-log-outcome = { $outcome ->
    [started] Aún no ha terminado
    [partial] Solo funcionó una parte
    [error] Error
    [rejected] Rechazado, no cambió nada
    [unknown] Interrumpido, puede que haya cambiado algo
   *[other] { $outcome }
}
assistant-log-photos-more = { $count ->
    [one] { $count } foto o más
   *[other] { $count } fotos o más
}
assistant-log-show = Mostrar
assistant-log-show-hint = Selecciona estas fotos en la Biblioteca
assistant-log-disabled-import = Termina primero la importación o la comparación
assistant-log-disabled-missing = La biblioteca ya no tiene estas fotos
assistant-log-no-photos = Ninguna foto
assistant-log-details = { $tool}{ "\u000A" }{ $detail }

# Lumenark Hub settings, connection, setup, and recovery. Raw server addresses,
# versions, computer names, dates, codes, and unstructured diagnostics stay raw
# named values. Stable select keys are app-side values, never English text.
hub-settings-title = Lumenark Hub
hub-settings-description = Un servidor que tú o alguien que conoces ejecuta, para galerías y proyectos compartidos. Lumenark funciona por completo sin él.
hub-settings-toggle = Usar un Lumenark Hub
hub-status-waiting = Esperando al Hub…
hub-field-server = Servidor
hub-field-port = Puerto
hub-address-https-hint = Lumenark se conecta con HTTPS. Deja el puerto vacío si no lo conoces.
hub-button-connect = Conectar
hub-setup-found = ✔ Hub { $version } encontrado. ¿Cómo quieres conectar este equipo?
hub-setup-kind-first = El Hub es nuevo
hub-setup-kind-add = Tengo otro equipo
hub-setup-kind-join = Me invitaron
hub-setup-kind-recover = Perdí mis equipos
hub-setup-desc-first = Este se convierte en el primer equipo del Hub. Recibes un código de recuperación que debes guardar en un lugar seguro.
hub-setup-desc-add = Abre esta página en un equipo que ya esté conectado, elige «Añadir un equipo» y escribe el código aquí. Este equipo recibe entonces todos tus derechos.
hub-setup-desc-join = Escribe el código que alguien te dio para su proyecto. Los códigos funcionan una vez y durante 15 minutos.
hub-setup-desc-recover = Escribe tu código de recuperación. Todos tus otros equipos pierden su acceso. El código solo funciona una vez y recibes uno nuevo.
hub-field-recovery-code = Código de recuperación
hub-field-code = Código
hub-field-computer-name = Nombre de este equipo
hub-field-your-name = Tu nombre
hub-field-your-name-hint = Otros lo ven
hub-button-set-up = Configurar el Hub
hub-button-connect-computer = Conectar este equipo
hub-button-join-project = Unirse al proyecto
hub-button-recover = Recuperar acceso
hub-connected-server = Servidor: { $server }
hub-button-change-server = Cambiar…
hub-status-connected = ✔ Conectado, versión { $version }
hub-guest-description = Este Hub pertenece a otra persona. Puedes participar en sus proyectos, pero no compartir los tuyos ni publicar galerías.
hub-computers-guest = Tus equipos con acceso:
hub-computers-owner = Equipos con acceso:
hub-computer-since = desde { $date }
hub-computer-this = Este equipo
hub-warning-lost-code = No tienes ningún código de recuperación que funcione, porque se perdió la respuesta del Hub con él. Crea uno nuevo para no perder tu acceso.
hub-button-add-computer = Añadir un equipo
hub-button-add-computer-hint = Para otra persona, comparte un proyecto e invítala allí
hub-button-new-recovery-code = Nuevo código de recuperación…
hub-button-new-recovery-code-hint = Si no encuentras el tuyo o alguien más lo vio
hub-button-disconnect = Desconectar este equipo
hub-button-disconnect-local = Desconectar sin avisar al Hub
hub-button-disconnect-local-hint = Elimina la clave de este equipo. El Hub sigue listando el equipo hasta que lo quites en otro
hub-pairing-code-label = Escribe este código en el otro equipo:
hub-pairing-code-expiry = Funciona una vez y durante { $minutes } minutos más.
hub-pairing-code-warning = Solo para tus propios equipos: quien tenga este código recibe todos tus derechos.
hub-question-remove-title = ¿Quitar «{ $name }»?
hub-question-remove-text = Pierde su acceso al Hub de inmediato. Sus fotos y ediciones se quedan en él.
hub-question-disconnect-title = ¿Desconectar este equipo?
# The only-kind select owns the conditional sentence and its leading space.
hub-question-disconnect-text = Este equipo pierde su acceso al Hub. Tus fotos y ediciones se quedan aquí.{ $only-kind ->
    [only] { " " }Es el único equipo con acceso, así que solo puedes recuperar el acceso con el código de recuperación.
   *[other] { "" }
}
hub-question-change-server-title = ¿Cambiar el servidor?
hub-question-change-server-text = Otro servidor necesita su propia configuración y los proyectos compartidos dejan de sincronizarse. Este equipo conserva su acceso al actual. Si no quieres eso, desconéctalo primero.
hub-question-new-recovery-code-title = ¿Crear un código de recuperación nuevo?
hub-question-new-recovery-code-text = El que tienes ahora deja de funcionar de inmediato. Todos los equipos conservan su acceso.
hub-button-disconnect-confirm = Desconectar
hub-button-create-confirm = Crear
hub-recovery-code-title = Guarda tu código de recuperación
hub-recovery-code-description = Si alguna vez pierdes todos tus equipos, este código es la única forma de volver a tu Hub. Los anteriores ya no funcionan. No se vuelve a mostrar y Lumenark no lo guarda.
hub-recovery-code-saved-toggle = Guardé el código en un lugar seguro
hub-button-done = Listo
hub-status-disconnected = Este equipo está desconectado del Hub
hub-status-disconnected-removal = Desconectado. Quita también este equipo de la lista en otro
hub-status-connected-success = Este equipo está conectado al Hub
# Problem wrappers. The inner problem is rendered fresh from its own stable
# source on every display, never cached as a prelocalized fragment.
hub-problem-uncertain-setup = { $problem }. Puede que haya funcionado de todos modos, así que inténtalo de nuevo
hub-problem-name-not-saved = El Hub no recibió tu nombre. Guárdalo de nuevo. { $problem }
hub-problem-key-refused-access-lost = El Hub ya no acepta la clave de este equipo. Conéctalo de nuevo. Tus fotos y ediciones siguen aquí

# Structured HubError variants mapped at the app boundary. String payloads are
# classified by their production origin, never by matching English display
# text. Raw payloads stay technical details.
# kind is a stable AddressProblem key; server and host are raw values.
hub-error-address = { $kind ->
    [empty] Escribe la dirección del servidor
    [invalid] «{ $server }» no es la dirección de un servidor
    [has-credentials] La dirección no debe contener un nombre de usuario ni una contraseña
    [has-extra] Escribe solo el servidor, como { $host }, sin lo que venga después
    [needs-https] Lumenark solo se conecta con HTTPS, porque de lo contrario otros en la red podrían leer la clave. El Hub necesita un certificado
    [invalid-port] El puerto debe ser de 1 a 65535
   *[other] { $kind }
}
# kind is a stable ConnectionProblem key; server is the raw origin.
hub-error-connection = { $kind ->
    [disconnected] { $server } terminó la conexión
    [certificate] Este equipo no confía en el certificado de { $server }. Instala el certificado en el sistema operativo o comprueba la dirección
    [timeout] { $server } no respondió a tiempo
    [unreachable] No se puede acceder a { $server }. Comprueba la dirección y la conexión
   *[raw] { $technical-details }
}
hub-error-not-a-hub = No hay ningún Lumenark Hub en { $server }. Comprueba la dirección y el puerto
hub-error-hub-is-newer = Este Hub es demasiado nuevo para esta versión de Lumenark. Actualiza Lumenark (Hub { $version })
hub-error-hub-is-older = Este Hub es demasiado antiguo para esta versión de Lumenark. Actualiza el Hub (Hub { $version })
hub-error-key-refused = El Hub ya no acepta la clave de este equipo. Conéctalo de nuevo
hub-error-already-set-up = Este Hub ya está configurado. Añade este equipo con un código de uno conectado
hub-error-invalid-code = El código es incorrecto, ya se usó o caducó. Pide uno nuevo
hub-error-not-allowed = No tienes permiso para hacer esto. Pregunta al propietario del Hub
hub-error-needs-https = El Hub no acepta conexiones sin HTTPS
hub-error-busy = El Hub recibió demasiadas solicitudes. Inténtalo de nuevo en { $seconds } segundos
hub-error-not-found = El Hub ya no tiene esto
hub-error-access-ended = Ya no tienes acceso a este proyecto
hub-error-not-ready = El archivo aún no está en el Hub
hub-error-too-large = El Hub no acepta archivos de este tamaño
hub-error-refused = El Hub no pudo hacer esto: { $technical-details }
hub-error-hub = El Hub tiene un problema: { $technical-details }
hub-error-local = { $technical-details }

# App-owned Plugin window and effect chrome. Plugin manifest and parameter
# values are raw named arguments, never text for the catalog to translate.
plugin-settings-hint = Los complementos añaden efectos, que usas como capas. No pueden leer tus archivos ni usar la red.
plugin-install = Instalar…
plugin-install-hint = Elige un archivo .wasm
plugin-none-installed = No hay complementos instalados.
# name is the raw file name; technical-details is the raw file diagnostic.
plugin-file-problem = { $name }: { $technical-details }
# name is the raw manifest name supplied by the plugin.
plugin-status-installed = Complemento «{ $name }» instalado
plugin-status-updated = Complemento «{ $name }» actualizado
plugin-effect-menu = Efecto
plugin-effect-menu-empty = Los efectos vienen de los complementos
# technical-details is the raw effect diagnostic, not a translated fragment.
plugin-effect-warning = Este efecto no funciona: { $technical-details }. La foto se muestra sin él. Para exportar la foto, oculta esta capa.
# name and id are the raw saved effect name and plugin ID.
plugin-effect-missing = { $name } ({ $id })
plugin-error-change-effect = No se pudo cambiar el efecto: { $technical-details }
plugin-enabled-hint = Si el complemento se puede usar
plugin-remove-confirmation = Las fotos con este efecto se muestran entonces sin él. Solo se pueden exportar si la capa está oculta.
plugin-remove-confirm = Quitar complemento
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
plugin-file-filter = Complementos
# The raw parameter name passes through unchanged; the slider owns the hint.
plugin-parameter-name = { $name }
# Unstructured app, OS, and task diagnostics remain verbatim technical details.
plugin-error-raw = { $technical-details }
# Structured PluginError kinds. The English text includes the legacy
# ServiceError::Plugin wrapper; payloads remain raw technical details.
plugin-error-not-a-plugin = El complemento no se puede usar: no es un complemento para Lumenark
plugin-error-manifest = El complemento no se puede usar: la descripción del complemento es incorrecta: { $technical-details }
plugin-error-too-new = El complemento no se puede usar: necesita una versión más reciente de Lumenark
plugin-error-access = El complemento no se puede usar: quiere acceso a algo que Lumenark no permite: { $technical-details }
plugin-error-incomplete = El complemento no se puede usar: el complemento está incompleto: { $technical-details }
plugin-error-damaged = El complemento no se puede usar: el complemento está dañado: { $technical-details }
plugin-error-too-slow = El complemento no se puede usar: tardó demasiado
plugin-error-stopped = El complemento no se puede usar: se detuvo con un error: { $technical-details }
